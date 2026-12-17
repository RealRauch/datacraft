//! Bottom-up physical index build for the compact path (phase 139, step
//! 139.3; item L66).
//!
//! The incremental path descends root-to-leaf per entry. A compact already
//! holds every row and writes a fresh file, so it can do better: sort the
//! `(key, pointer)` entries once, emit the leaves back to back, then build
//! each interior level from the separators of the level below until one
//! root remains. The separator convention matches the engine and the
//! incremental split code: a child is named by its **last** entry (bare
//! key + row pointer).

use crate::error::StorageError;
use crate::jet::index_pages::{
    self, InteriorEntry, InteriorPage, LeafPage, PhysicalIndex, RowPointer, encode_interior,
    encode_leaf, entry_capacity, physical_indexes,
};
use crate::jet::tdef::JetTableDef;
use crate::jet::writer::Jet4Writer;
use crate::types::StorageValue;

use super::row_pointer;
use super::tree_path::separator_key;

/// The separator naming a child page in the level above.
#[derive(Clone)]
struct Separator {
    key: Vec<u8>,
    pointer: RowPointer,
}

impl Jet4Writer {
    /// Rebuilds every physical index of `tdef_page` bottom-up (phase 139,
    /// step 139.3; item L66). `rows` pairs the values already held by the
    /// compact with the `(page, slot)` each insert landed at, so the fresh
    /// file is never read back.
    pub fn bulk_build_indexes(
        &mut self,
        tdef_page: u32,
        rows: &[(Vec<StorageValue>, (u32, usize))],
    ) -> Result<(), StorageError> {
        let def = JetTableDef::decode_pages(self, tdef_page)?;
        let indexes = physical_indexes(&def)?;
        if indexes.is_empty() {
            return Ok(());
        }
        let page_size = self.header.page_size;
        for (ordinal, index) in indexes.iter().enumerate() {
            if index.root_page == 0 {
                continue;
            }
            let mut entries = Vec::with_capacity(rows.len());
            for (values, (page, slot)) in rows {
                let pointer = row_pointer(*page, *slot)?;
                let entry = Self::index_entry(&def, index, values, pointer)?;
                let key = entry[..entry.len() - 4].to_vec();
                entries.push((key, entry));
            }
            entries.sort_by(|left, right| left.0.cmp(&right.0));
            if entries.is_empty() {
                continue;
            }
            let root = self.build_tree(tdef_page, index, &entries, page_size)?;
            let block = def.index_section_at + ordinal * crate::jet::index::REAL_INDEX_BLOCK;
            let root_at = block + index_pages::root_field_at();
            self.write_tdef_block(tdef_page, root_at, &root.to_le_bytes())?;
        }
        Ok(())
    }

    /// Emits one index tree and answers its root page.
    fn build_tree(
        &mut self,
        tdef_page: u32,
        index: &PhysicalIndex,
        entries: &[(Vec<u8>, Vec<u8>)],
        page_size: usize,
    ) -> Result<u32, StorageError> {
        let batches = pack(entries, page_size)?;
        let mut pages = Vec::with_capacity(batches.len());
        for position in 0..batches.len() {
            let page = if position == 0 {
                index.root_page
            } else {
                self.allocate_index_page(tdef_page, index.root_page)?
            };
            pages.push(page);
        }
        let mut level = Vec::with_capacity(batches.len());
        for (position, batch) in batches.iter().enumerate() {
            let last = batch.last().expect("non-empty batch");
            let separator = Separator {
                key: separator_key(last)?,
                pointer: index_pages::entry_pointer(last)?,
            };
            let leaf = LeafPage {
                parent: tdef_page,
                next_leaf: pages.get(position + 1).copied().unwrap_or(0),
                prev_leaf: position
                    .checked_sub(1)
                    .map_or(0, |previous| pages[previous]),
                entries: batch.clone(),
            };
            let encoded = encode_leaf(&leaf, page_size)?;
            self.write_index_page(pages[position], &encoded)?;
            level.push((pages[position], separator));
        }
        while level.len() > 1 {
            let entries: Vec<InteriorEntry> = level
                .iter()
                .map(|(child, separator)| InteriorEntry {
                    flag: 0x7F,
                    key: Some(separator.key.clone()),
                    pointer: Some(separator.pointer),
                    child: *child,
                })
                .collect();
            let batches = pack_interiors(&entries, page_size)?;
            let mut next = Vec::with_capacity(batches.len());
            for batch in batches {
                let page = self.allocate_index_page(tdef_page, index.root_page)?;
                let last = batch.last().expect("non-empty interior");
                let separator = Separator {
                    key: last.key.clone().expect("full-form separator"),
                    pointer: last.pointer.expect("full-form pointer"),
                };
                let encoded = encode_interior(
                    &InteriorPage {
                        parent: tdef_page,
                        entries: batch,
                    },
                    page_size,
                )?;
                self.write_index_page(page, &encoded)?;
                next.push((page, separator));
            }
            level = next;
        }
        Ok(level[0].0)
    }

    fn write_index_page(&mut self, page: u32, encoded: &[u8]) -> Result<(), StorageError> {
        self.edit_page(page)?[..encoded.len()].copy_from_slice(encoded);
        Ok(())
    }
}

/// Packs leaf entry images into page-sized batches. Entries land back to
/// back in the entry area, so a running byte sum decides the split — no
/// probe page per candidate (phase 140, step 140.4).
fn pack(
    entries: &[(Vec<u8>, Vec<u8>)],
    page_size: usize,
) -> Result<Vec<Vec<Vec<u8>>>, StorageError> {
    let capacity = entry_capacity(page_size);
    let mut batches = Vec::new();
    let mut current: Vec<Vec<u8>> = Vec::new();
    let mut used = 0usize;
    for (_, entry) in entries {
        if !current.is_empty() && used + entry.len() > capacity {
            batches.push(std::mem::take(&mut current));
            used = 0;
        }
        used += entry.len();
        current.push(entry.clone());
    }
    if !current.is_empty() {
        batches.push(current);
    }
    Ok(batches)
}

/// Packs interior entries into page-sized batches (entry image = flag +
/// key + 4-byte pointer slot + 4-byte child page).
fn pack_interiors(
    entries: &[InteriorEntry],
    page_size: usize,
) -> Result<Vec<Vec<InteriorEntry>>, StorageError> {
    let capacity = entry_capacity(page_size);
    let mut batches = Vec::new();
    let mut current: Vec<InteriorEntry> = Vec::new();
    let mut used = 0usize;
    for entry in entries {
        let len = 1
            + entry.key.as_ref().map_or(0, Vec::len)
            + if entry.pointer.is_some() { 4 } else { 7 }
            + 4;
        if !current.is_empty() && used + len > capacity {
            batches.push(std::mem::take(&mut current));
            used = 0;
        }
        used += len;
        current.push(entry.clone());
    }
    if !current.is_empty() {
        batches.push(current);
    }
    Ok(batches)
}
