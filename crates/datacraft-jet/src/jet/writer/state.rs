//! Cached table definitions and usage-map rows (phase 153, step 153.2;
//! item M172; the L30 split of `writer.rs`).
//!
//! A write batch decodes the same TDEF and the same usage maps once per row
//! otherwise. The caches are writer-scoped: the port builds a fresh writer
//! per commit, and a schema edit calls [`Jet4Writer::invalidate_schema_cache`].

use crate::error::StorageError;
use crate::jet::tdef::JetTableDef;
use crate::jet::writer::Jet4Writer;

impl Jet4Writer {
    /// The decoded TDEF, cached across a write batch. The cached head's
    /// `num_rows`/`autonumber` fields are kept current by the writers that
    /// change them; a schema edit clears the cache.
    pub(crate) fn table_def_cached(&self, tdef_page: u32) -> Result<JetTableDef, StorageError> {
        if let Some(def) = self.tdef_cache.borrow().get(&tdef_page) {
            return Ok(def.clone());
        }
        let def = JetTableDef::decode_pages(self, tdef_page)?;
        self.tdef_cache.borrow_mut().insert(tdef_page, def.clone());
        Ok(def)
    }

    /// Drops every decoded TDEF and usage-map row (schema edits change both).
    pub(crate) fn invalidate_schema_cache(&self) {
        self.tdef_cache.borrow_mut().clear();
        self.map_cache.borrow_mut().clear();
    }

    /// Advances the page-0 tail counter word (`0xE02`) by one committing
    /// transaction (phase 153, step 153.1; item M171; shape and grammar in
    /// `docs/FORMAT-JET.md`). Values below `0x0100` are raised to the
    /// uniform writer base; the counter wraps back to that base instead of
    /// landing on a word the engine refuses (`0x0000`/`0x0001`).
    pub(crate) fn advance_tail_counter(&mut self) -> Result<(), StorageError> {
        const AT: usize = 0xE02;
        let page = self.read_page(0)?;
        let raw = page.get(AT..AT + 2).ok_or_else(|| StorageError::Corrupt {
            context: "page 0 tail".into(),
            detail: "the file is shorter than the tail counter word".to_owned(),
        })?;
        let current = u16::from_le_bytes([raw[0], raw[1]]);
        let next = if !(0x0100..u16::MAX).contains(&current) {
            0x0100
        } else {
            current + 1
        };
        self.edit_page(0)?[AT..AT + 2].copy_from_slice(&next.to_le_bytes());
        Ok(())
    }
}
