//! Jet4 writer core (step 10.1, item H9): read-modify-write over the raw
//! file bytes with usage-map-consistent page allocation.
//!
//! Allocation is **append-only**: a new page is taken at EOF, its bit is
//! cleared in the global free map (page 1, row 0) and set in the owning
//! table's used map. Interior free-page reclaim is a documented later
//! optimization — the fixtures carry no interior free pages. Map rows are
//! rewritten in place; growth keeps every `(page, row)` reference valid
//! because rows keep their slot indices (`docs/FORMAT-JET.md`
//! "Usage maps (writer)").

pub(crate) mod image;
mod map_rows;
mod state;

use std::cell::RefCell;
use std::collections::HashMap;

use crate::error::StorageError;
use crate::jet::data_page::DataPage;
use crate::jet::header::FileHeader;
use crate::jet::page::{PAGE_TYPE_DATA, PAGE_TYPE_TDEF, page_type};
use crate::jet::tdef::JetTableDef;
use crate::jet::usage_map::{MapRef, UsageMap};

use image::PageImage;

/// Phony TDEF page of the usage-map table itself (page 1 owns its own row).
pub const USAGE_TABLE_ROOT: u32 = 1;
/// TDEF block offset of the `used_pages` dword (`docs/FORMAT-JET.md`,
/// "Table definition pages").
const TDEF_USED_PAGES_AT: usize = 47;

/// Read-modify-write access to a Jet4/ACE file buffer.
#[derive(Debug)]
pub struct Jet4Writer {
    pub(crate) header: FileHeader,
    pub(crate) image: PageImage,
    /// Timestamp for new catalog rows (`DateCreate`/`DateUpdate`). Defaults
    /// to the construction time; the deterministic template materializer
    /// pins it (phase 29, step 29.2 — LESSONS #6).
    pub(crate) catalog_date: f64,
    /// Defer physical-index maintenance while a batch of rows lands
    /// (phase 139, step 139.3; item L66): compact writes every row first
    /// and then builds each index bottom-up in sorted key order.
    pub(crate) defer_indexes: bool,
    /// The `(page, slot)` of the most recent [`Jet4Writer::insert_row`],
    /// so a deferred compact can pair the values it already holds with the
    /// written location without re-reading the fresh file.
    pub(crate) last_insert: Option<(u32, usize)>,
    /// Largest bitmap (in bytes) one usage-map row can carry on a fresh
    /// page: the page minus the data header and the one-row offset table,
    /// minus the map row's 5-byte header (phase 145, item M165).
    pub(crate) map_bitmap_limit: usize,
    /// Decoded table definitions reused across a write batch (phase 153,
    /// step 153.2; item M172). Row-count and AutoNumber changes update the
    /// cached head; schema edits invalidate the whole cache.
    pub(crate) tdef_cache: RefCell<HashMap<u32, JetTableDef>>,
    /// Decoded usage-map rows reused across a write batch, keyed by
    /// `(page, row)`; every map rewrite updates its entry (M172).
    pub(crate) map_cache: RefCell<HashMap<(u32, u8), UsageMap>>,
}

impl Jet4Writer {
    /// Takes ownership of the raw file bytes and validates the header.
    /// Jet3 is rejected (BACKLOG L1), like the reader, and office-encrypted
    /// ACE files are rejected precisely (step 16.2, M5) — the writer must
    /// never operate on encrypted pages.
    pub fn new(file: Vec<u8>) -> Result<Self, StorageError> {
        let header = FileHeader::decode(&file, file.len() as u64)?;
        if header.format == crate::types::FormatVersion::Jet3 {
            return Err(StorageError::Unsupported {
                reason: "Jet3 (Access 97) databases are not supported yet (BACKLOG L1)".into(),
            });
        }
        // The descriptor length at 0x299 is outside the RC4 header region,
        // so this check holds for raw on-disk bytes and for the decrypted
        // writer handoff alike; db-key/password forms cannot reach here —
        // the reader boundary validates them at open.
        if header.format == crate::types::FormatVersion::Ace
            && crate::jet::crypto::office_descriptor_len(&file) != 0
        {
            return Err(StorageError::Unsupported {
                reason: "ACE Office encryption (RC4 CryptoAPI/AES) is not supported — \
                         DataCraft reads Jet3/Jet4 RC4 databases only"
                    .to_owned(),
            });
        }
        let map_bitmap_limit = header.page_size.saturating_sub(21);
        let image = PageImage::from_bytes(file, header.page_size);
        Ok(Self {
            header,
            image,
            catalog_date: crate::jet::encode::now_as_ole_date(),
            defer_indexes: false,
            last_insert: None,
            map_bitmap_limit,
            tdef_cache: RefCell::new(HashMap::new()),
            map_cache: RefCell::new(HashMap::new()),
        })
    }

    /// Defers or resumes physical-index maintenance (phase 139, step
    /// 139.3; item L66). While deferred, [`Jet4Writer::insert_row`] writes
    /// only the row; the caller runs [`Jet4Writer::bulk_build_indexes`]
    /// before the file is handed off.
    pub fn defer_indexes(&mut self, defer: bool) {
        self.defer_indexes = defer;
    }

    /// Pins the timestamp new catalog rows carry (deterministic
    /// materialization, phase 29 step 29.2 — LESSONS #6).
    pub fn set_catalog_date(&mut self, date: f64) {
        self.catalog_date = date;
    }

    /// The decoded file header (`page_count` tracks file growth).
    pub fn header(&self) -> &FileHeader {
        &self.header
    }

    /// Borrows the contiguous file bytes of a full-buffer writer (the
    /// templates, compact and test construction path). A page-backed
    /// writer has no contiguous buffer; use `into_file` only on full
    /// images or `changed_pages` on the port path.
    pub fn file(&self) -> &[u8] {
        self.image
            .full_bytes()
            .expect("a page-backed writer has no contiguous image")
    }

    /// Consumes the writer and returns the written file bytes.
    pub fn into_file(self) -> Vec<u8> {
        self.image
            .into_bytes(&self.header)
            .expect("materialising the writer image")
    }

    /// Decodes the global free map (page 1, row 0): bit set = page free or
    /// absent beyond EOF.
    pub fn global_free_map(&self) -> Result<UsageMap, StorageError> {
        self.map_row(MapRef { page: 1, row: 0 })
    }

    /// Decodes the table's used map from its TDEF `used_pages` dword.
    /// Returns the row pointer (for rewrite) plus the decoded map.
    ///
    /// The dword is read directly from the TDEF block head (offset 47,
    /// before the column descriptors) — allocation must not depend on the
    /// table's columns being decodable (type 0x11, BACKLOG L2).
    pub fn table_used_map(&self, tdef_page: u32) -> Result<(MapRef, UsageMap), StorageError> {
        let (_, map_ref) = MapRef::split_tdef_u32(self.tdef_used_pages(tdef_page)?)?;
        let map = self.map_row(map_ref)?;
        Ok((map_ref, map))
    }

    /// Reads the raw `used_pages` dword from the TDEF block head and
    /// validates the page as a plausible TDEF chain head.
    fn tdef_used_pages(&self, tdef_page: u32) -> Result<u32, StorageError> {
        self.ensure_plausible_tdef(tdef_page)?;
        let page = self.read_page(tdef_page)?;
        let at = 8 + TDEF_USED_PAGES_AT;
        let raw = page.get(at..at + 4).ok_or_else(|| StorageError::Corrupt {
            context: "usage map".into(),
            detail: format!("TDEF page {tdef_page} is truncated before used_pages"),
        })?;
        Ok(u32::from_le_bytes([raw[0], raw[1], raw[2], raw[3]]))
    }

    /// Pages (numbers, ascending) of type `0x01` owned by `tdef_page` — the
    /// reader's scan heuristic, used by tests to cross-check the maps.
    pub fn data_pages_of<'a>(&'a self, tdef_page: u32) -> impl Iterator<Item = u32> + 'a {
        (1..self.header.page_count as u32).filter(move |&n| {
            self.read_page(n).is_ok_and(|page| {
                page_type(&page) == PAGE_TYPE_DATA
                    && u32::from_le_bytes([page[4], page[5], page[6], page[7]]) == tdef_page
            })
        })
    }

    /// TDEF chain heads: plausible table definitions that no other TDEF
    /// points at via its next pointer. Chain members are excluded (a chained
    /// TDEF decodes to its head's table); freed TDEF pages re-filled with
    /// the writer's `ff`-pattern (observed on the fixture: pages 322, 707,
    /// 708) fail the `ensure_plausible_tdef` check.
    pub fn tdef_pages(&self) -> Vec<u32> {
        let mut heads: Vec<u32> = Vec::new();
        let mut linked: Vec<u32> = Vec::new();
        for n in 1..self.header.page_count as u32 {
            let Ok(page) = self.read_page(n) else {
                continue;
            };
            if page_type(&page) != PAGE_TYPE_TDEF {
                continue;
            }
            heads.push(n);
            let next = u32::from_le_bytes([page[4], page[5], page[6], page[7]]);
            if next != 0 {
                linked.push(next);
            }
        }
        heads.retain(|h| !linked.contains(h) && self.ensure_plausible_tdef(*h).is_ok());
        heads
    }

    /// Validates the fixed TDEF block header enough to trust `used_pages`:
    /// `table_type` must be `0x4E`/`0x53`, `num_cols <= max_cols`, and
    /// `tdef_len` at least the 55-byte fixed header. Freed TDEF pages
    /// (re-filled with `ff 00 ff ff …`) fail this precisely.
    pub(crate) fn ensure_plausible_tdef(&self, tdef_page: u32) -> Result<(), StorageError> {
        let page = self.read_page(tdef_page)?;
        if page_type(&page) != PAGE_TYPE_TDEF {
            return Err(StorageError::Corrupt {
                context: "usage map".into(),
                detail: format!("page {tdef_page} is not a table definition page"),
            });
        }
        let b = &page[8..];
        let tdef_len = u32::from_le_bytes([b[0], b[1], b[2], b[3]]);
        let table_type = b[32];
        let max_cols = u16::from_le_bytes([b[33], b[34]]);
        let num_cols = u16::from_le_bytes([b[37], b[38]]);
        if tdef_len < 55 || !matches!(table_type, 0x4E | 0x53) || num_cols > max_cols {
            return Err(StorageError::Corrupt {
                context: "usage map".into(),
                detail: format!(
                    "page {tdef_page} carries a TDEF page type but no plausible block \
                     (len {tdef_len}, table type 0x{table_type:02x})"
                ),
            });
        }
        Ok(())
    }

    /// Appends one page at EOF, marks it allocated in the global free map
    /// and in the table's used map, and returns its page number.
    pub fn allocate_page(&mut self, tdef_page: u32) -> Result<u32, StorageError> {
        // Guard: the table definition must exist (validated by the map read).
        let _ = self.tdef_used_pages(tdef_page)?;
        let page_no = self.append_page()?;
        let (map_ref, mut used) = self.table_used_map(tdef_page)?;
        used.set(page_no)?;
        used.shift_to_fit(self.map_bitmap_limit);
        if used.bitmap.len() > Self::MAP_ROW_RELOCATE_BYTES && self.map_page_is_shared(map_ref)? {
            let fresh = self.relocate_map_row(&used)?;
            self.write_used_pages_ref(tdef_page, fresh)?;
        } else {
            self.rewrite_map_row(map_ref, &used)?;
        }
        Ok(page_no)
    }

    /// Appends one page at EOF, marks it allocated in the global free map,
    /// and returns its page number. No table ownership — the table-map bit
    /// is [`Jet4Writer::allocate_page`]'s addition (TDEF and usage pages
    /// are globally allocated only).
    pub(crate) fn append_page(&mut self) -> Result<u32, StorageError> {
        let page_no = self.image.append_page(&self.header);
        self.header.page_count += 1;

        // Global free map: grow the window when EOF moves past it, then
        // clear the new page's free bit. Bits above EOF stay set (free).
        let mut global = self.global_free_map()?;
        if !global.covers(page_no) {
            let Some(offset) = page_no.checked_sub(global.start_page) else {
                return Err(StorageError::Corrupt {
                    context: "usage map".into(),
                    detail: format!(
                        "global free map starts at page {} but the file appends page {page_no}",
                        global.start_page
                    ),
                });
            };
            let needed = (offset as usize / 8) + 1;
            global.bitmap.resize(needed, 0xFF);
        }
        global.clear(page_no)?;
        // Page 1 shares its space with the usage table's own map rows; the
        // shift limit must leave their bytes and offsets untouched.
        let page_size = self.header.page_size;
        let decoded = DataPage::decode(&self.read_page(1)?)?;
        let others: usize = decoded
            .records
            .iter()
            .skip(1)
            .map(|record| record.1 - record.0)
            .sum();
        let shared_limit = page_size.saturating_sub(14 + 2 * decoded.records.len() + others + 5);
        global.shift_to_fit(shared_limit.min(self.map_bitmap_limit));
        self.rewrite_map_row(MapRef { page: 1, row: 0 }, &global)?;
        Ok(page_no)
    }

    /// A usage-map row larger than this is moved onto its own usage page
    /// (phase 140, step 140.1; item H65): a table's page bitmap grows with
    /// its page count, and several such rows sharing one 4 KB usage page
    /// eventually stop fitting. A dedicated page keeps the full history
    /// (start_page stays 0), so drop/scan semantics do not change.
    pub(crate) const MAP_ROW_RELOCATE_BYTES: usize = 512;

    /// Resolves a TDEF-block byte offset to its physical home — a wide
    /// definition chains its block across pages (the reader concatenates
    /// them via the next-page pointer at offset 4; the writer must address
    /// fields the same way, or section patches land past the TDEF page and
    /// corrupt whatever follows it). Answers `(page, file offset)`.
    pub(crate) fn tdef_block_location(
        &self,
        tdef_page: u32,
        at: usize,
    ) -> Result<(u32, usize), StorageError> {
        let capacity = self.header.page_size - 8;
        let mut page = tdef_page;
        let mut remaining = at;
        let mut visited = std::collections::HashSet::new();
        loop {
            if !visited.insert(page) {
                return Err(StorageError::Corrupt {
                    context: "table definition".into(),
                    detail: format!("TDEF page chain revisits page {page}"),
                });
            }
            let base = self.header.page_offset(page)? as usize;
            if remaining < capacity {
                return Ok((page, base + 8 + remaining));
            }
            let page_bytes = self.read_page(page)?;
            let next =
                u32::from_le_bytes([page_bytes[4], page_bytes[5], page_bytes[6], page_bytes[7]]);
            if next == 0 {
                return Err(StorageError::Corrupt {
                    context: "table definition".into(),
                    detail: format!(
                        "TDEF block offset {at} lies past the end of the page chain (page {page})"
                    ),
                });
            }
            remaining -= capacity;
            page = next;
        }
    }

    /// Writes `bytes` at a TDEF-block offset, following the page chain.
    pub(crate) fn write_tdef_block(
        &mut self,
        tdef_page: u32,
        at: usize,
        bytes: &[u8],
    ) -> Result<(), StorageError> {
        for (i, byte) in bytes.iter().enumerate() {
            let (page, pos) = self.tdef_block_location(tdef_page, at + i)?;
            let base = self.header.page_offset(page)? as usize;
            self.edit_page(page)?[pos - base] = *byte;
        }
        Ok(())
    }

    /// Reads one TDEF-block byte, following the page chain.
    pub(crate) fn read_tdef_block(&self, tdef_page: u32, at: usize) -> Result<u8, StorageError> {
        let (page, pos) = self.tdef_block_location(tdef_page, at)?;
        let base = self.header.page_offset(page)? as usize;
        Ok(self.read_page(page)?[pos - base])
    }

    /// Appends one map row to a usage data page and returns its slot.
    /// Rows keep back-to-front packing; existing `(page, row)` references
    /// stay valid because the new row takes the next slot index.
    pub(crate) fn append_map_row(
        &mut self,
        page_no: u32,
        map: &UsageMap,
    ) -> Result<u8, StorageError> {
        let page = self.read_page(page_no)?;
        let decoded = DataPage::decode(&page)?;
        let mut rows: Vec<Vec<u8>> = Vec::with_capacity(decoded.records.len() + 1);
        for &(start, end, _) in &decoded.records {
            let bytes = page.get(start..end).ok_or_else(|| StorageError::Corrupt {
                context: "usage map".into(),
                detail: format!(
                    "map page {page_no} carries a row spanning {start}..{end} beyond the page"
                ),
            })?;
            rows.push(bytes.to_vec());
        }
        if rows.len() >= u8::MAX as usize {
            return Err(StorageError::Unsupported {
                reason: format!("usage page {page_no} holds no free row slot"),
            });
        }
        rows.push(map.encode_row());
        self.repack_map_page(page_no, &rows)?;
        let slot = (rows.len() - 1) as u8;
        self.map_cache
            .borrow_mut()
            .insert((page_no, slot), map.clone());
        Ok(slot)
    }

    /// Packs `rows` back-to-front into the usage data page `page_no`,
    /// recomputing offsets, the row count and the free-space field.
    fn repack_map_page(&mut self, page_no: u32, rows: &[Vec<u8>]) -> Result<(), StorageError> {
        let page_size = self.header.page_size;
        let page = self.edit_page(page_no)?;
        let mut end = page_size;
        let mut offsets: Vec<u16> = Vec::with_capacity(rows.len());
        for bytes in rows {
            let start = end - bytes.len();
            let floor = 14 + 2 * rows.len();
            if start < floor {
                return Err(StorageError::Corrupt {
                    context: "usage map".into(),
                    detail: format!(
                        "map page {page_no} is full: the row set needs bytes below the offset table"
                    ),
                });
            }
            page[start..start + bytes.len()].copy_from_slice(bytes);
            offsets.push(start as u16);
            end = start;
        }
        let free = end - (14 + 2 * rows.len());
        page[2..4].copy_from_slice(&(free as u16).to_le_bytes());
        page[12..14].copy_from_slice(&(rows.len() as u16).to_le_bytes());
        for (i, offset) in offsets.iter().enumerate() {
            page[14 + i * 2..16 + i * 2].copy_from_slice(&offset.to_le_bytes());
        }
        Ok(())
    }

    /// Rewrites one row of a data page in place, re-packing all rows
    /// back-to-front. Row slot indices (and therefore `(page, row)` map
    /// references) are preserved; offsets and the free-space field are
    /// recomputed (verified formula: `lowest_row_start - (14 + 2*count)`).
    pub(crate) fn rewrite_map_row(
        &mut self,
        map_ref: MapRef,
        map: &UsageMap,
    ) -> Result<(), StorageError> {
        let page = self.read_page(map_ref.page)?;
        let decoded = DataPage::decode(&page)?;
        let mut rows: Vec<Vec<u8>> = Vec::with_capacity(decoded.records.len());
        for &(start, end, _) in &decoded.records {
            let bytes = page.get(start..end).ok_or_else(|| StorageError::Corrupt {
                context: "usage map".into(),
                detail: format!(
                    "map page {} carries a row spanning {start}..{end} beyond the page \
                     ({} bytes)",
                    map_ref.page,
                    page.len()
                ),
            })?;
            rows.push(bytes.to_vec());
        }
        let row = rows
            .get_mut(map_ref.row as usize)
            .ok_or_else(|| StorageError::Corrupt {
                context: "usage map".into(),
                detail: format!("map page {} holds no row {}", map_ref.page, map_ref.row),
            })?;
        *row = map.encode_row();
        self.repack_map_page(map_ref.page, &rows)?;
        self.map_cache
            .borrow_mut()
            .insert((map_ref.page, map_ref.row), map.clone());
        Ok(())
    }
}
