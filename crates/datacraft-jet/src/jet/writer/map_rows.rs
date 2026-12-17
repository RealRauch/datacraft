//! Usage-map relocation and TDEF pointer patches (phase 147 split; L30).

use crate::StorageError;
use crate::jet::data_page::DataPage;
use crate::jet::page::{PAGE_TYPE_DATA, page_type};
use crate::jet::usage_map::{MapRef, UsageMap};
use crate::jet::writer::Jet4Writer;

impl Jet4Writer {
    /// Fetches and decodes one usage-map row (cached across a write batch,
    /// phase 153, step 153.2; item M172).
    pub(crate) fn map_row(&self, map_ref: MapRef) -> Result<UsageMap, StorageError> {
        if let Some(map) = self.map_cache.borrow().get(&(map_ref.page, map_ref.row)) {
            return Ok(map.clone());
        }
        let page = self.read_page(map_ref.page)?;
        if page_type(&page) != PAGE_TYPE_DATA {
            return Err(StorageError::Corrupt {
                context: "usage map".into(),
                detail: format!("map page {} is not a data page", map_ref.page),
            });
        }
        let decoded = DataPage::decode(&page)?;
        let (start, end) = decoded
            .records
            .get(map_ref.row as usize)
            .map(|r| (r.0, r.1))
            .ok_or_else(|| StorageError::Corrupt {
                context: "usage map".into(),
                detail: format!("map page {} holds no row {}", map_ref.page, map_ref.row),
            })?;
        let row = page.get(start..end).ok_or_else(|| StorageError::Corrupt {
            context: "usage map".into(),
            detail: format!(
                "map row {} of page {} spans {start}..{end} beyond the page ({} bytes)",
                map_ref.row,
                map_ref.page,
                page.len()
            ),
        })?;
        let map = UsageMap::decode_row(row)?;
        self.map_cache
            .borrow_mut()
            .insert((map_ref.page, map_ref.row), map.clone());
        Ok(map)
    }

    /// Whether `map_ref` shares its data page with other rows (the table's
    /// usage page) — the condition for relocating a grown row.
    pub(crate) fn map_page_is_shared(&self, map_ref: MapRef) -> Result<bool, StorageError> {
        let page = self.read_page(map_ref.page)?;
        let decoded = DataPage::decode(&page)?;
        Ok(decoded.records.len() > 1)
    }

    /// Moves one grown usage-map row onto a fresh data page owned by page
    /// 0 (the usage-page convention) and answers its new reference.
    pub(crate) fn relocate_map_row(&mut self, map: &UsageMap) -> Result<MapRef, StorageError> {
        let mut map = map.clone();
        map.shift_to_fit(self.map_bitmap_limit);
        let page = self.append_page()?;
        self.write_fresh_data_page(page, 0, &[map.encode_row()])?;
        Ok(MapRef { page, row: 0 })
    }

    /// Patches the TDEF `used_pages` dword (block offset 47) to `map_ref`.
    pub(crate) fn write_used_pages_ref(
        &mut self,
        tdef_page: u32,
        map_ref: MapRef,
    ) -> Result<(), StorageError> {
        self.check_map_ref(tdef_page, map_ref, "used_pages")?;
        let raw = map_ref.pack().to_le_bytes();
        self.write_tdef_block(tdef_page, 47, &raw)
    }

    /// Patches the TDEF `free_pages` dword (block offset 51) to `map_ref`.
    pub(crate) fn write_free_pages_ref(
        &mut self,
        tdef_page: u32,
        map_ref: MapRef,
    ) -> Result<(), StorageError> {
        self.check_map_ref(tdef_page, map_ref, "free_pages")?;
        let raw = map_ref.pack().to_le_bytes();
        self.write_tdef_block(tdef_page, 51, &raw)
    }

    /// A map reference may never point past the file's last page (a stale
    /// or mis-decoded pointer otherwise fails much later with a misleading
    /// "not a data page").
    pub(crate) fn check_map_ref(
        &self,
        tdef_page: u32,
        map_ref: MapRef,
        field: &str,
    ) -> Result<(), StorageError> {
        if map_ref.page >= self.header.page_count as u32 {
            return Err(StorageError::Corrupt {
                context: "usage map".into(),
                detail: format!(
                    "TDEF page {tdef_page} {field} points at page {} (row {}) beyond the \
                     {}-page file",
                    map_ref.page, map_ref.row, self.header.page_count
                ),
            });
        }
        Ok(())
    }
}
