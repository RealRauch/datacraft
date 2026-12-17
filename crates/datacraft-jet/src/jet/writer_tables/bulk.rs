//! Bulk row insertion (phase 140, step 140.4; item M162).
//!
//! The compact path rewrites whole tables into a fresh file, so the
//! per-row page search, page rewrite and map update of `insert_row` is
//! pure overhead: every page starts empty and rows land front to back.
//! This path encodes each row once, fills pages in memory, writes each
//! page once and touches the usage maps once per page. The returned
//! `(page, slot)` pointers feed the bottom-up index build unchanged.

use crate::StorageError;
use crate::jet::encode::encode_row;
use crate::jet::tdef::{JetTableDef, flags};
use crate::jet::writer::Jet4Writer;
use crate::types::StorageValue;

/// Slot ceiling of a Jet data page: the row pointer is `(page:24, row:8)`.
const MAX_ROWS_PER_PAGE: usize = 255;

impl Jet4Writer {
    /// Encodes `rows` into fresh data pages and answers each row's
    /// `(page, slot)` pointer in input order. AutoNumber values resolve
    /// in place (the assigned value replaces the `Null`), so index builds
    /// see the stored values.
    pub fn insert_rows_bulk(
        &mut self,
        tdef_page: u32,
        rows: &mut [Vec<StorageValue>],
    ) -> Result<Vec<(u32, usize)>, StorageError> {
        let def = JetTableDef::decode_pages(self, tdef_page)?;
        let page_size = self.header.page_size;
        let seed = self.autonumber_seed(tdef_page)?;
        let mut next_seed = seed;
        let mut pointers = Vec::with_capacity(rows.len());
        let mut pending: Option<(u32, Vec<Vec<u8>>, usize)> = None;
        for values in rows.iter_mut() {
            Self::resolve_autonumber(&def, values, &mut next_seed)?;
            let encoded = encode_row(values, &def)?;
            let full = pending.as_ref().is_some_and(|(_, page_rows, used)| {
                page_rows.len() >= MAX_ROWS_PER_PAGE
                    || 14 + 2 * (page_rows.len() + 1) + used + encoded.len() > page_size
            });
            if full {
                let (page, page_rows, _) = pending.take().expect("a pending page");
                self.flush_bulk_page(tdef_page, page, &page_rows)?;
            }
            if pending.is_none() {
                let page = self.allocate_page(tdef_page)?;
                pending = Some((page, Vec::new(), 0));
            }
            let (page, page_rows, used) = pending.as_mut().expect("a pending page");
            let slot = page_rows.len();
            *used += encoded.len();
            page_rows.push(encoded);
            pointers.push((*page, slot));
        }
        if let Some((page, page_rows, _)) = pending {
            self.flush_bulk_page(tdef_page, page, &page_rows)?;
        }
        if !rows.is_empty() {
            self.adjust_num_rows(tdef_page, rows.len() as i64)?;
        }
        if next_seed != seed {
            self.write_autonumber_seed(tdef_page, next_seed)?;
        }
        Ok(pointers)
    }

    /// Writes one filled page and updates the free-map hint once.
    fn flush_bulk_page(
        &mut self,
        tdef_page: u32,
        page: u32,
        rows: &[Vec<u8>],
    ) -> Result<(), StorageError> {
        self.write_fresh_data_page(page, tdef_page, rows)?;
        self.update_free_bit(tdef_page, page)
    }

    /// The table's stored AutoNumber seed (`+12` in the TDEF head).
    fn autonumber_seed(&self, tdef_page: u32) -> Result<u32, StorageError> {
        let at = 8 + 12;
        let page = self.read_page(tdef_page)?;
        let raw = page.get(at..at + 4).ok_or_else(|| StorageError::Corrupt {
            context: "row insert".into(),
            detail: format!("TDEF page {tdef_page} is truncated before its AutoNumber seed"),
        })?;
        Ok(u32::from_le_bytes([raw[0], raw[1], raw[2], raw[3]]))
    }

    /// Stores the last assigned AutoNumber value once for the whole batch.
    fn write_autonumber_seed(&mut self, tdef_page: u32, value: u32) -> Result<(), StorageError> {
        let at = 8 + 12;
        let page = self.edit_page(tdef_page)?;
        page.get_mut(at..at + 4)
            .ok_or_else(|| StorageError::Corrupt {
                context: "row insert".into(),
                detail: format!("TDEF page {tdef_page} is truncated before its AutoNumber seed"),
            })?
            .copy_from_slice(&value.to_le_bytes());
        if let Some(def) = self.tdef_cache.borrow_mut().get_mut(&tdef_page) {
            def.autonumber = value;
        }
        Ok(())
    }

    /// Applies the singular insert's AutoNumber rule in place: `Null` takes
    /// seed + 1, an explicit id raises the seed (never rewinds).
    fn resolve_autonumber(
        def: &JetTableDef,
        values: &mut [StorageValue],
        seed: &mut u32,
    ) -> Result<(), StorageError> {
        for (column, value) in def.columns.iter().zip(values.iter_mut()) {
            if column.flags & flags::AUTONUMBER == 0 {
                continue;
            }
            match value {
                StorageValue::Null => {
                    let next = i64::from(*seed) + 1;
                    let assigned = i32::try_from(next).map_err(|_| StorageError::Corrupt {
                        context: "row insert".into(),
                        detail: format!("autonumber seed {:#010x} exceeds LongInteger", *seed),
                    })?;
                    *seed = assigned as u32;
                    *value = StorageValue::Int(i64::from(assigned));
                }
                StorageValue::Int(v) => {
                    if let Ok(v) = i32::try_from(*v)
                        && v > 0
                        && v as u32 > *seed
                    {
                        *seed = v as u32;
                    }
                }
                _ => {}
            }
        }
        Ok(())
    }
}
