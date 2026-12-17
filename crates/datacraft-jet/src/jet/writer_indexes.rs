//! Index-leaf maintenance on row mutations (step 49.2, item M63).
//!
//! The engine resolves the catalog and `MSysRelationships` through their
//! physical index B-trees — a row without a leaf entry is invisible (evidence
//! in `docs/FORMAT-JET.md`, "Fresh-create template and the engine's open
//! gates"). The writer therefore keeps every physical leaf of a mutated table
//! in sync: inserts add the row's entry, updates replace it, deletes remove it
//! (entries identify their row by the trailing `(page, row)` pointer, so
//! removals need no key re-encoding).
//!
//! Scope and honesty boundaries:
//!
//! - Every scalar key type is encoded (Byte/Int16/LongInt/Currency/Single/
//!   Double/DateTime/Bool/GUID/Text); Memo/OLE/Binary indexes answer a
//!   `Id`/`ParentId`/`Name` and the relationship names). Any other key type on
//!   an existing physical index answers a precise `Unsupported` instead of
//!   leaving the index silently stale.
//! - Leaves split at capacity; the interior splits generalize to any depth
//!   (phase 113, step 113.1; item M140): separators propagate upward, a new
//!   root level forms on demand, and the two-level shapes stay byte-pinned
//!   (phase 106, step 106.4; item M139).
//! - The index statistics' row-count dword tracks the distinct key count, the
//!   value real writers store (observed: `MSysACEs` holds 16 entries with 8
//!   distinct `ObjectId` keys and reports 8).

use crate::error::StorageError;
use crate::jet::index_pages::{self, KeyPart, PhysicalIndex, RowPointer};
use crate::jet::tdef::{JetColumn, JetTableDef, JetType};
use crate::jet::usage_map::{MapRef, UsageMap};
use crate::jet::writer::Jet4Writer;
use crate::types::StorageValue;

impl Jet4Writer {
    /// Grows the physical index leaves of `tdef_page` after the row that
    /// landed at `(page, row)`.
    pub(crate) fn maintain_indexes(
        &mut self,
        tdef_page: u32,
        def: &JetTableDef,
        values: &[StorageValue],
        page: u32,
        row: usize,
    ) -> Result<(), StorageError> {
        if index_pages::physical_indexes(def)?.is_empty() {
            return Ok(());
        }
        let pointer = row_pointer(page, row)?;
        for index in index_pages::physical_indexes(def)? {
            if index.root_page == 0 {
                continue;
            }
            let entry = Self::index_entry(def, &index, values, pointer)?;
            let key = entry[..entry.len() - 4].to_vec();
            self.edit_index_leaf(tdef_page, &index, Some(&key), move |entries| {
                entries.push(entry);
                Ok(())
            })?;
        }
        Ok(())
    }

    /// Drops the leaf entries that address `(page, row)` from every physical
    /// index of the table (a deleted row). Updates swap their images
    /// per index through [`Self::replace_index_entries`].
    pub(crate) fn remove_index_entries(
        &mut self,
        tdef_page: u32,
        def: &JetTableDef,
        page: u32,
        row: usize,
    ) -> Result<(), StorageError> {
        let indexes = index_pages::physical_indexes(def)?;
        if indexes.is_empty() {
            return Ok(());
        }
        let pointer = row_pointer(page, row)?;
        for index in indexes {
            if index.root_page == 0 {
                continue;
            }
            // The delete only flags the slot — the row bytes stay in
            // place, so the key comes from the still-readable row image.
            // BUT an update that already moved the row bytes has a stale
            // image: the entry is found by pointer inside the closure,
            // and the descent must reach EVERY leaf (the pointer may sit
            // under a different separator than the current row image
            // suggests). The two-level tree is small — sweep both leaves
            // by descending to the key when known and falling back to a
            // full sweep when the pointer was not found.
            let values = self.read_row_by_slot(page, row, def)?;
            let entry = Self::index_entry(def, &index, &values, pointer)?;
            let key = entry[..entry.len() - 4].to_vec();
            let removed = self.edit_index_leaf_found(tdef_page, &index, &key, &pointer)?;
            if !removed {
                // Stale image: sweep every leaf of the tree.
                self.remove_entry_everywhere(tdef_page, &index, &pointer)?;
            }
        }
        Ok(())
    }

    /// Swaps a row's leaf image after an update: each index drops its own
    /// old key image and inserts the new one under the same pointer. The
    /// caller passes the pre-update row image because the data page is
    /// already overwritten. An index whose key columns did not change stays
    /// untouched — the former per-index call to the all-index removal
    /// deleted the freshly written entry of the earlier index (H70).
    pub(crate) fn replace_index_entries(
        &mut self,
        tdef_page: u32,
        def: &JetTableDef,
        page: u32,
        row: usize,
        old_values: &[StorageValue],
        values: &[StorageValue],
    ) -> Result<(), StorageError> {
        let indexes = index_pages::physical_indexes(def)?;
        if indexes.is_empty() {
            return Ok(());
        }
        let pointer = row_pointer(page, row)?;
        for index in indexes {
            if index.root_page == 0 {
                continue;
            }
            let old_entry = Self::index_entry(def, &index, old_values, pointer)?;
            let new_entry = Self::index_entry(def, &index, values, pointer)?;
            if old_entry == new_entry {
                continue;
            }
            // Remove only this index's old entry. A duplicate group can
            // spread the row's entry into a later leaf than the descent
            // reaches, so a miss falls back to this index's full sweep —
            // never to the other indexes' leaves.
            let old_key = old_entry[..old_entry.len() - 4].to_vec();
            if !self.edit_index_leaf_found(tdef_page, &index, &old_key, &pointer)? {
                self.remove_entry_everywhere(tdef_page, &index, &pointer)?;
            }
            let new_key = new_entry[..new_entry.len() - 4].to_vec();
            self.edit_index_leaf(tdef_page, &index, Some(&new_key), move |entries| {
                entries.push(new_entry);
                Ok(())
            })?;
        }
        Ok(())
    }

    /// One key component for an indexed column. The casts mirror
    /// `encode_row`'s storage narrowing, so the key always describes the
    /// value actually written.
    fn key_part<'a>(
        column: &JetColumn,
        value: &'a StorageValue,
    ) -> Result<KeyPart<'a>, StorageError> {
        Ok(match (column.data_type, value) {
            (_, StorageValue::Null) => KeyPart::Null,
            (JetType::Bool, StorageValue::Bit(bit)) => KeyPart::Boolean(*bit),
            (JetType::Byte, StorageValue::Int(number)) => KeyPart::Byte(*number as u8),
            (JetType::Int, StorageValue::Int(number)) => KeyPart::SmallInteger(*number as i16),
            (JetType::LongInt, StorageValue::Int(number)) => KeyPart::Integer(*number),
            (JetType::Currency, StorageValue::Currency(scaled)) => KeyPart::Currency(*scaled),
            (JetType::Float, StorageValue::Float(number)) => KeyPart::Single(*number as f32),
            (JetType::Double, StorageValue::Float(number)) => KeyPart::Double(*number),
            (JetType::DateTime, StorageValue::DateTime(date)) => KeyPart::DateTime(*date),
            (JetType::Guid, StorageValue::Guid(bytes)) => KeyPart::Guid(*bytes),
            (JetType::Text, StorageValue::Text(text)) => KeyPart::Text(text),
            (data_type, other) => {
                return Err(StorageError::Unsupported {
                    reason: format!(
                        "index maintenance cannot encode the key of column {:?}                          ({data_type:?}); it carries {other:?}",
                        column.name
                    ),
                });
            }
        })
    }

    /// Builds one leaf entry for `values` according to the index's columns.
    fn index_entry(
        def: &JetTableDef,
        index: &PhysicalIndex,
        values: &[StorageValue],
        pointer: RowPointer,
    ) -> Result<Vec<u8>, StorageError> {
        let mut parts = Vec::with_capacity(index.columns.len());
        for column_id in &index.columns {
            let position = def
                .columns
                .iter()
                .position(|column| column.column_id == *column_id)
                .ok_or_else(|| StorageError::Corrupt {
                    context: "index maintenance".into(),
                    detail: format!("index references missing column id {column_id}"),
                })?;
            let column = &def.columns[position];
            let value = values.get(position).ok_or_else(|| StorageError::Corrupt {
                context: "index maintenance".into(),
                detail: format!("row carries no value for indexed column {:?}", column.name),
            })?;
            parts.push(Self::key_part(column, value)?);
        }
        index_pages::leaf_entry(&parts, pointer)
    }

    /// Allocates an empty leaf root for every physical index whose root
    /// page is still 0 and patches the TDEF's physical block (phase 106,
    /// step 106.3; item M139). An empty leaf is engine-blessed: the fresh
    /// template's page 12 is exactly that. Called after a table's TDEF
    /// page is written — create emits from zero, alter keeps surviving
    /// roots (preserved by name before this runs) and only fills new
    /// indexes.
    pub(crate) fn ensure_physical_index_roots(
        &mut self,
        tdef_page: u32,
    ) -> Result<(), StorageError> {
        let def = JetTableDef::decode_pages(self, tdef_page)?;
        let indexes = index_pages::physical_indexes(&def)?;
        if indexes.is_empty() {
            return Ok(());
        }
        // The TDEF block starts at page offset 8 (the stats offsets are
        // relative to it, so the section offset is too).
        let section_at = self.header.page_offset(tdef_page)? as usize + 8 + def.index_section_at;
        let page_size = self.header.page_size;
        for (ordinal, index) in indexes.iter().enumerate() {
            if index.root_page != 0 {
                continue;
            }
            let leaf = index_pages::encode_leaf(
                &index_pages::LeafPage {
                    parent: tdef_page,
                    next_leaf: 0,
                    prev_leaf: 0,
                    entries: Vec::new(),
                },
                page_size,
            )?;
            let leaf_page = self.append_page()?;
            self.edit_page(leaf_page)?[..page_size].copy_from_slice(&leaf);
            // The physical block's root-page dword (ROOT_AT within the
            // block, addressed through the page chain — a wide
            // definition's section lives on continuation pages) and the
            // statistics row-count dword in the TDEF's shared statistics
            // region (12 bytes per ordinal — never inside the 52-byte
            // block, always in the first page's header region).
            let block = def.index_section_at + ordinal * crate::jet::index::REAL_INDEX_BLOCK;
            let root_at = block + index_pages::root_field_at();
            self.write_tdef_block(tdef_page, root_at, &leaf_page.to_le_bytes())?;
            // The leaf joins the index's own usage row (which this call
            // also allocates and names in block bytes 34/36).
            self.mark_index_page(tdef_page, ordinal, leaf_page)?;
            let stats_at =
                section_at - def.index_section_at + index_pages::stats_field_at() + 12 * ordinal;
            let page_base = self.header.page_offset(tdef_page)? as usize;
            let at = stats_at - page_base;
            self.edit_page(tdef_page)?[at..at + 4].copy_from_slice(&0u32.to_le_bytes());
        }
        Ok(())
    }

    /// The index's own usage-map row pointer from real block bytes 34/36
    /// (a u24 little-endian `MapRef`). `None` while the index owns no row
    /// yet — the field is patched by the root emission (2026-11-28
    /// differential: the engine keeps index-page ownership in a separate
    /// usage row, not the table's data map).
    pub(crate) fn index_usage_map_ref(
        &self,
        tdef_page: u32,
        ordinal: usize,
    ) -> Result<Option<MapRef>, StorageError> {
        let def = JetTableDef::decode_pages(self, tdef_page)?;
        // The block bytes are addressed through the page chain — a wide
        // definition's section lives on continuation pages.
        let block = def.index_section_at + ordinal * crate::jet::index::REAL_INDEX_BLOCK;
        let raw = u32::from(self.read_tdef_block(tdef_page, block + 34)?)
            | u32::from(self.read_tdef_block(tdef_page, block + 35)?) << 8
            | u32::from(self.read_tdef_block(tdef_page, block + 36)?) << 16;
        if raw == 0 {
            return Ok(None);
        }
        let map_ref = MapRef {
            page: raw >> 8,
            row: (raw & 0xFF) as u8,
        };
        // A foreign or relocated file can carry a stale pointer (the
        // compact path re-encodes tables into a smaller page space). A
        // row that no longer resolves means "allocate fresh", never an
        // error — the field is only meaningful for pages this file still
        // has.
        let valid = self.header.page_offset(map_ref.page).is_ok() && self.map_row(map_ref).is_ok();
        if valid { Ok(Some(map_ref)) } else { Ok(None) }
    }

    /// The ordinal of the physical index whose root page is `root_page`
    /// (the map-row bookkeeping addresses indexes by position).
    fn ordinal_by_root(&self, tdef_page: u32, root_page: u32) -> Result<usize, StorageError> {
        let def = JetTableDef::decode_pages(self, tdef_page)?;
        index_pages::physical_indexes(&def)?
            .iter()
            .position(|index| index.root_page == root_page)
            .ok_or_else(|| StorageError::Corrupt {
                context: "index maintenance".into(),
                detail: format!("no physical index of {tdef_page} roots at {root_page}"),
            })
    }

    /// Allocates a page for an index tree: appended and globally mapped,
    /// then owned by the index's own usage row (never the table's data
    /// map — the engine resolves index-page ownership through the row the
    /// physical block names).
    pub(crate) fn allocate_index_page(
        &mut self,
        tdef_page: u32,
        root_page: u32,
    ) -> Result<u32, StorageError> {
        let page_no = self.append_page()?;
        let ordinal = self.ordinal_by_root(tdef_page, root_page)?;
        self.mark_index_page(tdef_page, ordinal, page_no)?;
        Ok(page_no)
    }

    /// Sets `page_no` in the index's usage row, allocating the row on the
    /// table's usage page (the slot after the table's own rows) and
    /// naming it in real block bytes 34/36 when it is new.
    fn mark_index_page(
        &mut self,
        tdef_page: u32,
        ordinal: usize,
        page_no: u32,
    ) -> Result<(), StorageError> {
        if let Some(map_ref) = self.index_usage_map_ref(tdef_page, ordinal)? {
            let mut used = self.map_row(map_ref)?;
            used.set(page_no)?;
            used.shift_to_fit(self.map_bitmap_limit);
            if used.bitmap.len() > Self::MAP_ROW_RELOCATE_BYTES
                && self.map_page_is_shared(map_ref)?
            {
                let fresh = self.relocate_map_row(&used)?;
                let def = JetTableDef::decode_pages(self, tdef_page)?;
                let block = def.index_section_at + ordinal * crate::jet::index::REAL_INDEX_BLOCK;
                let raw = fresh.pack();
                self.write_tdef_block(
                    tdef_page,
                    block + 34,
                    &[raw as u8, (raw >> 8) as u8, (raw >> 16) as u8],
                )?;
            } else {
                self.rewrite_map_row(map_ref, &used)?;
            }
            return Ok(());
        }
        // No row yet: allocate one on the table's usage page (the slot
        // after the table's own rows — the engine's observed shape) and
        // name it in real block bytes 34/36.
        let (table_map_ref, _) = self.table_used_map(tdef_page)?;
        let mut fresh = UsageMap {
            start_page: page_no & !511,
            bitmap: vec![0u8; 64],
        };
        fresh.set(page_no)?;
        fresh.shift_to_fit(self.map_bitmap_limit);
        let map_ref = MapRef {
            page: table_map_ref.page,
            row: self.append_map_row(table_map_ref.page, &fresh)?,
        };
        let def = JetTableDef::decode_pages(self, tdef_page)?;
        let block = def.index_section_at + ordinal * crate::jet::index::REAL_INDEX_BLOCK;
        let raw = map_ref.pack();
        self.write_tdef_block(
            tdef_page,
            block + 34,
            &[raw as u8, (raw >> 8) as u8, (raw >> 16) as u8],
        )?;
        Ok(())
    }

    /// Restores the old roots of every physical index that survives an
    /// alter's re-encode (matched by the indexed column set), then fills
    /// any remaining root-less index with a fresh leaf (phase 106, step
    /// 106.3; item M139). An index that was dropped leaves its old leaf
    /// page allocated — the page is reclaimed with the table (M66's
    /// drop scan); a per-index reclaim is the documented remainder.
    pub(crate) fn preserve_index_roots(
        &mut self,
        tdef_page: u32,
        old: &JetTableDef,
    ) -> Result<(), StorageError> {
        let def = JetTableDef::decode_pages(self, tdef_page)?;
        let indexes = index_pages::physical_indexes(&def)?;
        let old_roots: Vec<(Vec<u16>, u32)> = index_pages::physical_indexes(old)?
            .into_iter()
            .filter(|index| index.root_page != 0)
            .map(|index| {
                let mut columns = index.columns.clone();
                columns.sort_unstable();
                (columns, index.root_page)
            })
            .collect();
        if old_roots.is_empty() && indexes.is_empty() {
            return Ok(());
        }
        for (ordinal, index) in indexes.iter().enumerate() {
            if index.root_page != 0 {
                continue;
            }
            let mut columns = index.columns.clone();
            columns.sort_unstable();
            let Some((_, root)) = old_roots
                .iter()
                .find(|(old_columns, _)| *old_columns == columns)
            else {
                continue;
            };
            // Addressed through the page chain (a wide definition's
            // section lives on continuation pages).
            let block = def.index_section_at + ordinal * crate::jet::index::REAL_INDEX_BLOCK;
            let root_at = block + index_pages::root_field_at();
            self.write_tdef_block(tdef_page, root_at, &root.to_le_bytes())?;
        }
        self.ensure_physical_index_roots(tdef_page)
    }

    /// Decodes one row's values from its (possibly deleted-flagged)
    /// slot — the delete keeps the bytes, only the pointer flips.
    fn read_row_by_slot(
        &self,
        page_no: u32,
        slot: usize,
        def: &JetTableDef,
    ) -> Result<Vec<crate::types::StorageValue>, StorageError> {
        use crate::jet::data_page::DataPage;
        let page = self.read_page(page_no)?;
        let decoded = DataPage::decode(&page)?;
        let (start, end, _raw) =
            decoded
                .records
                .get(slot)
                .ok_or_else(|| StorageError::Corrupt {
                    context: "index maintenance".into(),
                    detail: format!("page {page_no} has no slot {slot}"),
                })?;
        let bytes = &page[*start..*end];
        crate::jet::row::decode_row_pages(bytes, def, self, false)
    }

    // The tree-walk maintenance (descend, split, sweep) lives in the
    // `tree` submodule (same impl block, split for the file-size gate).
}

/// Converts a data-page row slot into the one-byte index pointer form.
fn row_pointer(page: u32, row: usize) -> Result<RowPointer, StorageError> {
    let row = u8::try_from(row).map_err(|_| StorageError::Unsupported {
        reason: format!("index maintenance: row slot {row} does not fit the one-byte pointer"),
    })?;
    Ok(RowPointer { page, row })
}

/// Number of distinct keys in a leaf (entries minus their row pointers).
pub(crate) fn distinct_keys(entries: &[Vec<u8>]) -> usize {
    let mut keys: Vec<&[u8]> = entries
        .iter()
        .map(|entry| &entry[..entry.len().saturating_sub(4)])
        .collect();
    keys.sort_unstable();
    keys.dedup();
    keys.len()
}

mod bulk;
mod split;
mod tree;
mod tree_path;

#[cfg(test)]
mod differential_tests;
#[cfg(test)]
mod tests;
