//! Jet4 table reader (step 2.3, item H6): TDEF + data-page scan + row decode.
//!
//! Data pages are discovered by scanning for type `0x01` pages owned by the
//! requested TDEF page (documented simplification, `docs/FORMAT-JET.md`
//! "Strategy notes"). Table names come from the catalog (step 2.4); until
//! then schemas carry a derived `tdef_NNNN` label.
//!
//! Since phase 152 (step 152.2, item M173) the reader holds a bounded
//! `PageStore` instead of the whole file: pages are read and decrypted on
//! demand, so an open session's memory no longer scales with the file size.

use std::cell::RefCell;
use std::collections::HashMap;
use std::ops::Range;
use std::path::Path;
use std::rc::Rc;

use crate::error::StorageError;
use crate::jet::crypto::{HeaderInfo, PageEncryption};
use crate::jet::data_page::DataPage;
use crate::jet::header::FileHeader;
use crate::jet::page::{PAGE_TYPE_DATA, PAGE_TYPE_TDEF, page_type};
use crate::jet::pages::{PageSource, PageStore};
use crate::jet::row::decode_row_pages;
use crate::jet::tdef::JetTableDef;
use crate::jet::usage_map::{MapRef, UsageMap};
use crate::types::{Row, TableSchema};

/// A decoded table: schema (catalog label) plus rows in page order.
#[derive(Debug)]
pub struct JetTableData {
    /// Table schema; the name is the derived `tdef_NNNN` label until the
    /// catalog supplies the real name (step 2.4).
    pub schema: TableSchema,
    /// Rows in page/record order.
    pub rows: Vec<Row>,
}

/// Read-only reader over a Jet/ACE database.
#[derive(Debug)]
pub struct Jet4TableReader {
    pub(crate) header: FileHeader,
    pages: PageStore,
    /// Page encryption of the file (non-zero database key).
    encryption: Option<PageEncryption>,
    /// Page-0 facts decoded from the raw (still encrypted) region before
    /// the in-place decryption (phase 95, step 95.1).
    header_info: Option<HeaderInfo>,
    /// Per-table cumulative live-row counts, keyed by TDEF page (phase 152,
    /// step 152.3). A write path builds a fresh reader, so no invalidation
    /// is needed.
    live_counts: RefCell<HashMap<u32, Vec<(u32, usize)>>>,
}

impl Jet4TableReader {
    /// Takes ownership of the raw file bytes and validates the header.
    /// Password-protected files answer `PasswordRequired`.
    pub fn new(file: Vec<u8>) -> Result<Self, StorageError> {
        Self::new_with_password(file, None)
    }

    /// Opens a database lazily from disk (phase 152, step 152.2): only page 0
    /// is read at open, every other page on demand.
    pub fn open(path: &Path) -> Result<Self, StorageError> {
        Self::open_with_password(path, None)
    }

    /// Opens a database lazily, validating the database password against
    /// page 0 (step 16.2, M5).
    pub fn open_with_password(path: &Path, password: Option<&str>) -> Result<Self, StorageError> {
        let (pages, header_info) = PageStore::open(path, password)?;
        let header = pages.header().clone();
        let encryption = pages.encryption();
        Ok(Self {
            header,
            pages,
            encryption,
            header_info,
            live_counts: RefCell::new(HashMap::new()),
        })
    }

    /// Wraps raw file bytes, decrypting the page-0 header region, validating
    /// the database password and decrypting every page when the database key
    /// is non-zero (step 16.2, M5). Used by tests and the create path.
    pub fn new_with_password(
        mut file: Vec<u8>,
        password: Option<&str>,
    ) -> Result<Self, StorageError> {
        let header = FileHeader::decode(&file, file.len() as u64)?;
        // Read the region facts before the in-place decryption consumes
        // the raw bytes (a second decode afterwards would double-decrypt).
        let header_info = crate::jet::crypto::decode_header_region(&file, &header).ok();
        let encryption = crate::jet::crypto::decrypt_file(&mut file, &header, password)?;
        let pages = PageStore::from_decrypted(file, header.clone(), encryption);
        Ok(Self {
            header,
            pages,
            encryption,
            header_info,
            live_counts: RefCell::new(HashMap::new()),
        })
    }

    /// Builds a reader over already-decrypted bytes (the writer handoff:
    /// avoids asking for the password again).
    pub(crate) fn from_decrypted(
        file: Vec<u8>,
        encryption: Option<PageEncryption>,
    ) -> Result<Self, StorageError> {
        Self::from_decrypted_keeping(file, encryption, None)
    }

    /// The writer handoff that keeps the source's page-0 facts (112/113:
    /// compact after writes reads them; the facts belong to the file, not
    /// to the reader instance).
    pub(crate) fn from_decrypted_keeping(
        file: Vec<u8>,
        encryption: Option<PageEncryption>,
        header_info: Option<HeaderInfo>,
    ) -> Result<Self, StorageError> {
        let header = FileHeader::decode(&file, file.len() as u64)?;
        let pages = PageStore::from_decrypted(file, header.clone(), encryption);
        Ok(Self {
            header,
            pages,
            encryption,
            header_info,
            live_counts: RefCell::new(HashMap::new()),
        })
    }

    /// Page-0 header facts read before decryption, when available.
    pub fn header_info(&self) -> Option<&HeaderInfo> {
        self.header_info.as_ref()
    }

    /// Page encryption state for the writer's re-encryption pass.
    pub fn encryption(&self) -> Option<&PageEncryption> {
        self.encryption.as_ref()
    }

    /// The decoded file header.
    pub fn header(&self) -> &FileHeader {
        &self.header
    }

    /// Consumes the reader and returns the decrypted whole file (writer
    /// handoff, step 10.1). A file-backed reader walks its pages once.
    pub fn into_raw_file(self) -> Result<Vec<u8>, StorageError> {
        self.pages.materialize()
    }

    /// The decrypted whole file (only the write and salvage paths need it).
    pub(crate) fn materialize(&self) -> Result<Vec<u8>, StorageError> {
        self.pages.materialize()
    }

    /// One decrypted page (phase 152, step 152.2).
    pub(crate) fn page(&self, page: u32) -> Result<Rc<[u8]>, StorageError> {
        PageSource::page(&self.pages, page)
    }

    /// Pages read from the file since open (the lazy-open contract).
    #[cfg(test)]
    pub(crate) fn pages_read(&self) -> usize {
        self.pages.reads()
    }

    /// Shares this reader's page-read counter with a test observer (phase
    /// 154, M175).
    #[cfg(test)]
    pub(crate) fn with_shared_page_reads(
        mut self,
        handle: std::rc::Rc<std::cell::Cell<usize>>,
    ) -> Self {
        self.pages.adopt_reads(handle);
        self
    }

    /// The TDEF rooted at `tdef_page`, read through the page store.
    pub(crate) fn table_def(&self, tdef_page: u32) -> Result<JetTableDef, StorageError> {
        JetTableDef::decode_pages(self, tdef_page)
    }

    /// Resolves a record slot, following overflow pointers (bounded depth).
    /// Returns the page the record lives on plus its byte range, so the
    /// caller can keep the page alive without copying the record.
    pub(crate) fn resolve_record(
        &self,
        page: &Rc<[u8]>,
        decoded: &DataPage,
        i: usize,
        depth: u8,
        jet3: bool,
    ) -> Result<(Rc<[u8]>, usize, usize), StorageError> {
        if !decoded.is_overflow(i) {
            let (start, end) = decoded.record(i);
            return Ok((Rc::clone(page), start, end));
        }
        if depth >= 4 {
            return Err(StorageError::Unsupported {
                reason: "overflow chain deeper than 4 levels".into(),
            });
        }
        let (pos, _, _) = decoded.records[i];
        let bytes = page
            .get(pos..pos + 4)
            .ok_or_else(|| StorageError::Corrupt {
                context: "data page".into(),
                detail: format!("overflow slot {i} points past the page"),
            })?;
        let pointer = u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
        let target_page = pointer >> 8;
        let row = (pointer & 0xFF) as usize;
        let target = self.page(target_page)?;
        if page_type(&target) != PAGE_TYPE_DATA {
            return Err(StorageError::Corrupt {
                context: "data page".into(),
                detail: format!("overflow target page {target_page} is not a data page"),
            });
        }
        let target_decoded = if jet3 {
            DataPage::decode_jet3(&target)?
        } else {
            DataPage::decode(&target)?
        };
        if target_decoded.records.get(row).is_none() {
            return Err(StorageError::Corrupt {
                context: "data page".into(),
                detail: format!(
                    "overflow target page {target_page} has no record {row} (holds {} slots)",
                    target_decoded.records.len()
                ),
            });
        }
        self.resolve_record(&target, &target_decoded, row, depth + 1, jet3)
    }

    /// The table's live row count (phase 152, step 152.3): the cached page
    /// prefix sums answer without decoding a row.
    pub(crate) fn table_row_count(&self, tdef_page: u32) -> Result<usize, StorageError> {
        Ok(self
            .table_page_counts(tdef_page)?
            .last()
            .map(|(_, through)| *through)
            .unwrap_or(0))
    }

    /// Cumulative `(page, live rows through that page)` over the table's own
    /// pages (phase 152, step 152.3; M174), cached per reader.
    pub(crate) fn table_page_counts(
        &self,
        tdef_page: u32,
    ) -> Result<Vec<(u32, usize)>, StorageError> {
        let def = self.table_def(tdef_page)?;
        let jet3 = self.header.format == crate::types::FormatVersion::Jet3;
        self.page_counts(tdef_page, &def, jet3)
    }

    /// Reads the table rooted at `tdef_page`: schema plus all rows.
    pub fn read_table(&self, tdef_page: u32) -> Result<JetTableData, StorageError> {
        self.read_table_window(tdef_page, 0..usize::MAX)
    }

    /// Reads only the rows of `range`, walking the table's own pages first
    /// (phase 152, step 152.3; M174). The usage-map window is trusted when
    /// it accounts for at least the TDEF row count; a shifted or incomplete
    /// map falls back to the full page scan, which stays correct.
    pub fn read_table_window(
        &self,
        tdef_page: u32,
        range: Range<usize>,
    ) -> Result<JetTableData, StorageError> {
        let def = self.table_def(tdef_page)?;
        let jet3 = self.header.format == crate::types::FormatVersion::Jet3;
        let counts = self.page_counts(tdef_page, &def, jet3)?;
        let total = counts.last().map(|(_, through)| *through).unwrap_or(0);
        let start = range.start.min(total);
        let end = range.end.min(total);
        let mut rows = Vec::with_capacity(end.saturating_sub(start));
        let mut seen = 0usize;
        'pages: for (page_no, through) in &counts {
            if *through <= start {
                seen = *through;
                continue;
            }
            let page = self.page(*page_no)?;
            let decoded = if jet3 {
                DataPage::decode_jet3(&page)?
            } else {
                DataPage::decode(&page)?
            };
            for i in 0..decoded.records.len() {
                // Skipped: deleted rows and overflow targets (both flagged
                // 0x8000); overflow sources (0x4000) resolve via pointer.
                if decoded.records[i].2 & 0x8000 != 0 {
                    continue;
                }
                if seen >= start && seen < end {
                    let (record_page, from, to) =
                        self.resolve_record(&page, &decoded, i, 0, jet3)?;
                    rows.push(decode_row_pages(&record_page[from..to], &def, self, jet3)?);
                }
                seen += 1;
                if seen >= end {
                    break 'pages;
                }
            }
        }
        Ok(JetTableData {
            schema: TableSchema::new(format!("tdef_{tdef_page:04}"), def.schema_columns()),
            rows,
        })
    }

    /// Cumulative `(page, live rows through that page)` for the table, cached
    /// per reader. A shifted/incomplete map is detected by the TDEF row count
    /// and replaced by the full scan.
    fn page_counts(
        &self,
        tdef_page: u32,
        def: &JetTableDef,
        jet3: bool,
    ) -> Result<Vec<(u32, usize)>, StorageError> {
        if let Some(cached) = self.live_counts.borrow().get(&tdef_page) {
            return Ok(cached.clone());
        }
        let mapped = if jet3 {
            None
        } else {
            self.table_pages(tdef_page).ok()
        };
        let counts = match &mapped {
            Some(pages) => {
                let counts = self.count_pages(tdef_page, pages, jet3)?;
                let total = counts.last().map(|(_, through)| *through).unwrap_or(0);
                if total >= def.num_rows as usize {
                    counts
                } else {
                    self.count_pages(tdef_page, &all_pages(self.header.page_count), jet3)?
                }
            }
            None => self.count_pages(tdef_page, &all_pages(self.header.page_count), jet3)?,
        };
        self.live_counts
            .borrow_mut()
            .insert(tdef_page, counts.clone());
        Ok(counts)
    }

    fn count_pages(
        &self,
        tdef_page: u32,
        pages: &[u32],
        jet3: bool,
    ) -> Result<Vec<(u32, usize)>, StorageError> {
        let mut counts = Vec::new();
        let mut total = 0usize;
        for page_no in pages {
            let page = self.page(*page_no)?;
            if page_type(&page) != PAGE_TYPE_DATA {
                continue;
            }
            let decoded = if jet3 {
                DataPage::decode_jet3(&page)?
            } else {
                DataPage::decode(&page)?
            };
            if decoded.owner != tdef_page {
                continue;
            }
            let live = decoded
                .records
                .iter()
                .filter(|record| record.2 & 0x8000 == 0)
                .count();
            if live == 0 {
                continue;
            }
            total += live;
            counts.push((*page_no, total));
        }
        Ok(counts)
    }

    /// Pages the table's own usage map marks, plus the implicit prefix below
    /// a shifted window. A read error or an unsupported map type is the
    /// caller's signal to scan every page instead.
    fn table_pages(&self, tdef_page: u32) -> Result<Vec<u32>, StorageError> {
        let page = self.page(tdef_page)?;
        if page_type(&page) != PAGE_TYPE_TDEF {
            return Err(StorageError::Corrupt {
                context: "table pages".into(),
                detail: format!("page {tdef_page} is not a TDEF page"),
            });
        }
        let head = page.get(8..60).ok_or_else(|| StorageError::Corrupt {
            context: "table pages".into(),
            detail: format!("TDEF page {tdef_page} is truncated before used_pages"),
        })?;
        let raw = u32::from_le_bytes([head[47], head[48], head[49], head[50]]);
        let (_, map_ref) = MapRef::split_tdef_u32(raw)?;
        let map_page = self.page(map_ref.page)?;
        let decoded = DataPage::decode(&map_page)?;
        let (from, to) = decoded
            .records
            .get(map_ref.row as usize)
            .map(|record| (record.0, record.1))
            .ok_or_else(|| StorageError::Corrupt {
                context: "table pages".into(),
                detail: format!("usage-map page {} has no row {}", map_ref.page, map_ref.row),
            })?;
        let map = UsageMap::decode_row(&map_page[from..to])?;
        let limit = self.header.page_count as u32;
        let mut pages: Vec<u32> = (1..map.start_page.min(limit)).collect();
        pages.extend(map.marked_pages().filter(|page| *page > 0 && *page < limit));
        pages.sort_unstable();
        pages.dedup();
        Ok(pages)
    }
}

fn all_pages(page_count: usize) -> Vec<u32> {
    (1..page_count as u32).collect()
}

impl PageSource for Jet4TableReader {
    fn header(&self) -> &FileHeader {
        &self.header
    }

    fn page(&self, page: u32) -> Result<Rc<[u8]>, StorageError> {
        PageSource::page(&self.pages, page)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(name: &str) -> std::path::PathBuf {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../fixtures")
            .join(name)
    }

    #[test]
    fn opening_a_database_reads_only_page_zero() {
        let reader = Jet4TableReader::open(&fixture("testV2000.mdb")).expect("open");
        assert_eq!(
            reader.pages_read(),
            1,
            "the lazy open must not scan the file"
        );
    }

    #[test]
    fn a_row_window_matches_the_full_read() {
        let reader = Jet4TableReader::open(&fixture("testV2000.mdb")).expect("open");
        for entry in reader.catalog().expect("catalog") {
            let Some(tdef) = entry.tdef_page else {
                continue;
            };
            if entry.name.starts_with("MSys") {
                continue;
            }
            let Ok(all) = reader.read_table(tdef) else {
                continue;
            };
            if all.rows.len() < 2 {
                continue;
            }
            let last = all.rows.len();
            let window = reader
                .read_table_window(tdef, 1..last)
                .expect("windowed read");
            assert_eq!(
                window.rows,
                all.rows[1..].to_vec(),
                "the window equals the matching full-read slice"
            );
            return;
        }
        panic!("the fixture carries a user table with rows");
    }
}
