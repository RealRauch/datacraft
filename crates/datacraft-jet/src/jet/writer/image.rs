//! Page-backed writer image with a dirty-page overlay (phase 159, step
//! 159.1; item M186).
//!
//! `Jet4Writer::new(Vec<u8>)` keeps the historical full-buffer backing
//! (templates, compact, tests). The port's write session constructs the
//! writer with [`PageImage::from_provider`]: untouched pages are read from
//! the open reader on demand, mutated pages live in the overlay, and only
//! overlay pages are ever materialised or diffed.

use std::collections::BTreeMap;
use std::fmt;
use std::rc::Rc;

use crate::error::StorageError;
use crate::jet::header::FileHeader;
use crate::jet::pages::PageSource;

use super::Jet4Writer;

/// One changed page of the writer overlay: `(page, before, after)` with
/// `before = None` for pages appended by the commit.
pub(crate) type ChangedPage = (u32, Option<Vec<u8>>, Vec<u8>);

/// One backing store of the writer image.
#[derive(Clone)]
enum Backing {
    /// The commit writes a fresh file from an in-memory buffer.
    Full { bytes: Vec<u8>, page_size: usize },
    /// Read-modify-write over a live page provider.
    Overlay {
        base: Rc<dyn PageSource>,
        base_pages: usize,
        page_size: usize,
        overlay: BTreeMap<u32, Box<[u8]>>,
    },
}

/// Page-granular image behind `Jet4Writer`.
#[derive(Clone)]
pub(crate) struct PageImage {
    backing: Backing,
}

impl fmt::Debug for PageImage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.backing {
            Backing::Full { bytes, page_size } => f
                .debug_struct("PageImage::Full")
                .field("bytes", &bytes.len())
                .field("page_size", page_size)
                .finish(),
            Backing::Overlay { overlay, .. } => f
                .debug_struct("PageImage::Overlay")
                .field("dirty_pages", &overlay.len())
                .finish(),
        }
    }
}

impl PageImage {
    /// Full in-memory image over already-decrypted bytes.
    pub(crate) fn from_bytes(bytes: Vec<u8>, page_size: usize) -> Self {
        Self {
            backing: Backing::Full { bytes, page_size },
        }
    }

    /// Overlay image over a read-only page provider (the open reader).
    pub(crate) fn from_provider(base: Rc<dyn PageSource>, header: &FileHeader) -> Self {
        Self {
            backing: Backing::Overlay {
                base,
                base_pages: header.page_count,
                page_size: header.page_size,
                overlay: BTreeMap::new(),
            },
        }
    }

    /// The contiguous buffer of a full image, if this writer has one.
    pub(crate) fn full_bytes(&self) -> Option<&[u8]> {
        match &self.backing {
            Backing::Full { bytes, .. } => Some(bytes),
            Backing::Overlay { .. } => None,
        }
    }

    /// Mutable contiguous buffer of a full image (test fixtures only).
    #[cfg(test)]
    pub(crate) fn full_bytes_mut(&mut self) -> Option<&mut [u8]> {
        match &mut self.backing {
            Backing::Full { bytes, .. } => Some(bytes),
            Backing::Overlay { .. } => None,
        }
    }

    fn page_size(&self) -> usize {
        match &self.backing {
            Backing::Full { page_size, .. } | Backing::Overlay { page_size, .. } => *page_size,
        }
    }

    /// Reads one decrypted page (overlay first, provider second).
    pub(crate) fn page(&self, page: u32, header: &FileHeader) -> Result<Rc<[u8]>, StorageError> {
        if page as usize >= header.page_count {
            return Err(StorageError::PageOutOfRange {
                page,
                page_count: header.page_count,
            });
        }
        match &self.backing {
            Backing::Full { bytes, page_size } => {
                let start = page as usize * page_size;
                Ok(Rc::from(
                    bytes[start..start + page_size].to_vec().into_boxed_slice(),
                ))
            }
            Backing::Overlay {
                base,
                base_pages,
                page_size,
                overlay,
            } => {
                if let Some(bytes) = overlay.get(&page) {
                    return Ok(Rc::from(bytes.to_vec().into_boxed_slice()));
                }
                if (page as usize) < *base_pages {
                    base.page(page)
                } else {
                    Ok(Rc::from(vec![0u8; *page_size].into_boxed_slice()))
                }
            }
        }
    }

    /// Returns the mutable page buffer, copying an untouched base page into
    /// the overlay on first write.
    pub(crate) fn page_mut(
        &mut self,
        page: u32,
        header: &FileHeader,
    ) -> Result<&mut [u8], StorageError> {
        if page as usize >= header.page_count {
            return Err(StorageError::PageOutOfRange {
                page,
                page_count: header.page_count,
            });
        }
        match &mut self.backing {
            Backing::Full { bytes, page_size } => {
                let start = page as usize * *page_size;
                Ok(&mut bytes[start..start + *page_size])
            }
            Backing::Overlay {
                base,
                base_pages,
                page_size,
                overlay,
            } => {
                if let std::collections::btree_map::Entry::Vacant(entry) = overlay.entry(page) {
                    let initial = if (page as usize) < *base_pages {
                        base.page(page)?.to_vec()
                    } else {
                        vec![0u8; *page_size]
                    };
                    entry.insert(initial.into_boxed_slice());
                }
                let slot = overlay.get_mut(&page).expect("inserted above");
                Ok(&mut slot[..])
            }
        }
    }

    /// Appends a zero page at EOF; the caller updates `header.page_count`.
    pub(crate) fn append_page(&mut self, header: &FileHeader) -> u32 {
        let page = header.page_count as u32;
        let size = self.page_size();
        match &mut self.backing {
            Backing::Full { bytes, .. } => bytes.resize(bytes.len() + size, 0),
            Backing::Overlay { overlay, .. } => {
                overlay.insert(page, vec![0u8; size].into_boxed_slice());
            }
        }
        page
    }

    /// Overlay pages whose content differs from the base provider, sorted
    /// by page number; `before` is `None` for pages appended by this commit.
    pub(crate) fn changed_pages(
        &self,
        _header: &FileHeader,
    ) -> Result<Vec<ChangedPage>, StorageError> {
        let Backing::Overlay { base, overlay, .. } = &self.backing else {
            return Ok(Vec::new());
        };
        let base_pages = match &self.backing {
            Backing::Overlay { base_pages, .. } => *base_pages,
            Backing::Full { .. } => 0,
        };
        let mut dirty = Vec::new();
        for (&page, after) in overlay {
            if (page as usize) < base_pages {
                let before = base.page(page)?;
                if before.as_ref() != &after[..] {
                    dirty.push((page, Some(before.to_vec()), after.to_vec()));
                }
            } else {
                dirty.push((page, None, after.to_vec()));
            }
        }
        Ok(dirty)
    }

    /// Materialises the whole image (only full-buffer callers and tests).
    pub(crate) fn to_vec(&self, header: &FileHeader) -> Result<Vec<u8>, StorageError> {
        match &self.backing {
            Backing::Full { bytes, .. } => Ok(bytes.clone()),
            Backing::Overlay { .. } => {
                let mut out = Vec::with_capacity(header.page_count * self.page_size());
                for page in 0..header.page_count as u32 {
                    out.extend_from_slice(&self.page(page, header)?);
                }
                Ok(out)
            }
        }
    }

    /// Consumes the image into its flat bytes (full backing moves its
    /// buffer; an overlay materialises every page).
    pub(crate) fn into_bytes(self, header: &FileHeader) -> Result<Vec<u8>, StorageError> {
        match self.backing {
            Backing::Full { bytes, .. } => Ok(bytes),
            backing => Self { backing }.to_vec(header),
        }
    }
}

impl Jet4Writer {
    /// Creates a page-backed writer over a live read-only page provider
    /// (phase 159, M186). The reader validated the header already.
    pub(crate) fn from_pages(provider: Rc<dyn PageSource>, header: FileHeader) -> Self {
        let map_bitmap_limit = header.page_size.saturating_sub(21);
        // A reader that already wraps a writer image hands its flat
        // snapshot over: overlays merge instead of stacking reader chains.
        let image = provider
            .snapshot_image()
            .unwrap_or_else(|| PageImage::from_provider(provider, &header));
        Self {
            header,
            image,
            catalog_date: crate::jet::encode::now_as_ole_date(),
            defer_indexes: false,
            last_insert: None,
            map_bitmap_limit,
            tdef_cache: std::cell::RefCell::new(std::collections::HashMap::new()),
            map_cache: std::cell::RefCell::new(std::collections::HashMap::new()),
        }
    }

    /// A trial clone sharing the immutable base provider and copying only
    /// the dirty overlay (schema edits run against the clone first).
    pub(crate) fn trial_clone(&self) -> Self {
        let map_bitmap_limit = self.map_bitmap_limit;
        Self {
            header: self.header.clone(),
            image: self.image.clone(),
            catalog_date: self.catalog_date,
            defer_indexes: self.defer_indexes,
            last_insert: None,
            map_bitmap_limit,
            tdef_cache: std::cell::RefCell::new(std::collections::HashMap::new()),
            map_cache: std::cell::RefCell::new(std::collections::HashMap::new()),
        }
    }

    /// Mutable contiguous buffer for in-crate test fixtures.
    #[cfg(test)]
    pub(crate) fn file_mut(&mut self) -> &mut [u8] {
        self.image
            .full_bytes_mut()
            .expect("a page-backed writer has no contiguous image")
    }

    /// Reads one decrypted page from the overlay or base provider.
    pub(crate) fn read_page(&self, page: u32) -> Result<Rc<[u8]>, StorageError> {
        self.image.page(page, &self.header)
    }

    /// Returns one mutable page buffer, materialising a base page into
    /// the dirty overlay on first write.
    pub(crate) fn edit_page(&mut self, page: u32) -> Result<&mut [u8], StorageError> {
        self.image.page_mut(page, &self.header)
    }

    /// The pages changed by this session, sorted by page number:
    /// `(page, before, after)`; `before` is `None` for appended pages.
    pub(crate) fn changed_pages(&self) -> Result<Vec<ChangedPage>, StorageError> {
        self.image.changed_pages(&self.header)
    }

    /// A fresh reader over the live image (no whole-file materialisation).
    pub(crate) fn reader_view(
        &self,
        encryption: Option<crate::jet::crypto::PageEncryption>,
        header_info: Option<crate::jet::crypto::HeaderInfo>,
    ) -> Result<crate::jet::reader::Jet4TableReader, StorageError> {
        let pages: Rc<dyn PageSource> =
            Rc::new(ImagePages::new(self.image.clone(), self.header.clone()));
        crate::jet::reader::Jet4TableReader::from_page_source(
            pages,
            self.header.clone(),
            encryption,
            header_info,
        )
    }
}

impl PageSource for Jet4Writer {
    fn header(&self) -> &FileHeader {
        &self.header
    }

    fn page(&self, page: u32) -> Result<Rc<[u8]>, StorageError> {
        self.read_page(page)
    }
}

/// Adapter exposing an image snapshot as a read-only [`PageSource`] (the
/// session reader and the port's post-commit reader).
pub(crate) struct ImagePages {
    image: PageImage,
    header: FileHeader,
}

impl ImagePages {
    pub(crate) fn new(image: PageImage, header: FileHeader) -> Self {
        Self { image, header }
    }
}

impl PageSource for ImagePages {
    fn header(&self) -> &FileHeader {
        &self.header
    }

    fn page(&self, page: u32) -> Result<Rc<[u8]>, StorageError> {
        self.image.page(page, &self.header)
    }

    fn snapshot_image(&self) -> Option<PageImage> {
        Some(self.image.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    struct CountingPages {
        header: FileHeader,
        reads: Cell<usize>,
    }

    impl PageSource for CountingPages {
        fn header(&self) -> &FileHeader {
            &self.header
        }

        fn page(&self, page: u32) -> Result<Rc<[u8]>, StorageError> {
            self.reads.set(self.reads.get() + 1);
            Ok(Rc::from(
                vec![page as u8; self.header.page_size].into_boxed_slice(),
            ))
        }
    }

    fn header(pages: usize) -> FileHeader {
        FileHeader {
            format: crate::types::FormatVersion::Jet4,
            version: crate::jet::header::JET4_VERSION,
            page_size: 4096,
            page_count: pages,
        }
    }

    /// Phase 159 (M186): only the mutated page is fetched from the base
    /// provider and only that page appears in the changed-page overlay diff.
    #[test]
    fn the_overlay_fetches_and_diffs_only_dirty_pages() {
        let header = header(100);
        let base = Rc::new(CountingPages {
            header: header.clone(),
            reads: Cell::new(0),
        });
        let mut writer = Jet4Writer::from_pages(base.clone(), header.clone());
        writer.edit_page(5).expect("dirty page 5")[0] = 0xAB;
        assert_eq!(base.reads.get(), 1, "only the touched page was fetched");
        let dirty = writer.changed_pages().expect("diff");
        assert_eq!(dirty.len(), 1);
        assert_eq!(dirty[0].0, 5);
        assert_eq!(dirty[0].1.as_ref().map(|before| before[0]), Some(5));
        assert_eq!(dirty[0].2[0], 0xAB);
        assert_eq!(
            writer.read_page(7).expect("untouched page")[0],
            7,
            "untouched pages still come from the base provider"
        );
    }

    /// Appended pages are part of the overlay with no pre-image.
    #[test]
    fn appended_pages_diff_without_a_preimage() {
        let initial = header(10);
        let base = Rc::new(CountingPages {
            header: initial.clone(),
            reads: Cell::new(0),
        });
        let mut image = PageImage::from_provider(base, &initial);
        let page = image.append_page(&initial);
        assert_eq!(page, 10);
        let current = header(11);
        image.page_mut(page, &current).expect("new page")[0] = 0xCD;
        let dirty = image.changed_pages(&current).expect("diff");
        assert_eq!(dirty.len(), 1);
        assert_eq!(dirty[0].0, 10);
        assert!(dirty[0].1.is_none());
        assert_eq!(dirty[0].2[0], 0xCD);
    }

    /// A trial clone (schema edit) rolls back without touching the writer.
    #[test]
    fn a_trial_clone_rolls_back_independently() {
        let header = header(10);
        let base = Rc::new(CountingPages {
            header: header.clone(),
            reads: Cell::new(0),
        });
        let mut writer = Jet4Writer::from_pages(base, header);
        let mut trial = writer.trial_clone();
        trial.edit_page(3).expect("trial page")[0] = 0x11;
        writer.edit_page(4).expect("writer page")[0] = 0x22;
        assert_eq!(writer.changed_pages().expect("diff").len(), 1);
        assert_eq!(trial.changed_pages().expect("diff").len(), 1);
    }
}
