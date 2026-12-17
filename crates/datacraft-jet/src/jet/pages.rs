//! On-demand page access for the Jet/ACE reader (phase 152, step 152.2;
//! item M173).
//!
//! The reader no longer holds the whole database in memory. A [`PageStore`]
//! reads one page at a time from the file handle, decrypts it with
//! `db_key XOR page_number` on a cache miss, and keeps a bounded set of
//! recently used pages (a direct-mapped 512-page cache: 2 MB at 4 KB pages,
//! 1 MB for Jet3). Page 0 is read once at open, its RC4 header region is
//! decrypted there, and it stays pinned in the cache.
//!
//! Decoders take a [`PageSource`] instead of a whole-file slice, so the same
//! code serves the file-backed reader, the already-decrypted writer handoff
//! and the tests.

use std::cell::{Cell, RefCell};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;
use std::rc::Rc;

use crate::error::StorageError;
use crate::jet::crypto::{self, HeaderInfo, PageEncryption};
use crate::jet::header::FileHeader;

/// Pages kept decrypted in memory (2 MB at 4 KB, 1 MB at Jet3's 2 KB).
const CACHE_PAGES: usize = 512;

/// One cache slot: the page number it holds plus its decrypted bytes.
type CacheSlot = Option<(u32, Rc<[u8]>)>;

/// Random-access page supply used by the decoders.
pub(crate) trait PageSource {
    /// The decoded file header (page size, page count, format).
    fn header(&self) -> &FileHeader;
    /// One page, decrypted when the source is encrypted.
    fn page(&self, page: u32) -> Result<Rc<[u8]>, StorageError>;
    /// The flat overlay snapshot behind this source, when it is a writer
    /// image (phase 159, M186): the next writer reuses it directly instead
    /// of stacking readers into a chain.
    fn snapshot_image(&self) -> Option<crate::jet::writer::image::PageImage> {
        None
    }
}

/// Whole-slice adapter for callers that already own the bytes (tests and
/// the writer handoff). Each page access copies its bytes into an `Rc`.
pub(crate) struct SlicePages<'a> {
    header: FileHeader,
    file: &'a [u8],
}

impl<'a> SlicePages<'a> {
    pub(crate) fn new(file: &'a [u8]) -> Result<Self, StorageError> {
        let header = FileHeader::decode(file.get(..0x18).unwrap_or(file), file.len() as u64)?;
        Ok(Self { header, file })
    }

    /// A slice adapter with a caller-known geometry (no header decode): the
    /// row/LVAL wrappers already carry the page size from a real header.
    pub(crate) fn with_page_size(file: &'a [u8], page_size: usize) -> Self {
        let header = FileHeader {
            format: crate::types::FormatVersion::Jet4,
            version: crate::jet::header::JET4_VERSION,
            page_size,
            page_count: file.len() / page_size,
        };
        Self { header, file }
    }
}

impl PageSource for SlicePages<'_> {
    fn header(&self) -> &FileHeader {
        &self.header
    }

    fn page(&self, page: u32) -> Result<Rc<[u8]>, StorageError> {
        let bytes = self.header.page_slice(self.file, page)?;
        Ok(Rc::from(bytes.to_vec().into_boxed_slice()))
    }
}

/// Where the page bytes come from.
enum Source {
    /// A file handle: pages are read on demand.
    File(File),
    /// An in-memory, already decrypted buffer (writer handoff).
    Decrypted(Vec<u8>),
    /// An already-decrypted page provider (writer overlay snapshot,
    /// phase 159, M186).
    Provided(Rc<dyn PageSource>),
}

impl std::fmt::Debug for Source {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::File(_) => f.write_str("Source::File"),
            Self::Decrypted(bytes) => f
                .debug_tuple("Source::Decrypted")
                .field(&bytes.len())
                .finish(),
            Self::Provided(_) => f.write_str("Source::Provided"),
        }
    }
}

/// Bounded, decrypting page cache over a file or a decrypted buffer.
#[derive(Debug)]
pub(crate) struct PageStore {
    header: FileHeader,
    encryption: Option<PageEncryption>,
    source: RefCell<Source>,
    cache: RefCell<Vec<CacheSlot>>,
    /// Pages read from the file or buffer (the open page 0 counts as one);
    /// the lazy-open contract asserts this stays small (step 152.2).
    reads: Rc<Cell<usize>>,
}

impl PageStore {
    /// Opens a database lazily: reads page 0, validates the header and the
    /// password, decrypts the page-0 header region and returns the page-0
    /// facts read before that decryption.
    pub(crate) fn open(
        path: &Path,
        password: Option<&str>,
    ) -> Result<(Self, Option<HeaderInfo>), StorageError> {
        // A matching rollback journal is restored before page 0 is read: an
        // interrupted in-place commit must never be observed half-applied
        // (phase 153, step 153.1; item M171).
        crate::jet::journal::recover(path)?;
        let mut file = File::open(path).map_err(StorageError::Io)?;
        let file_size = file.metadata().map_err(StorageError::Io)?.len();
        let mut head = [0u8; 0x18];
        file.read_exact(&mut head).map_err(StorageError::Io)?;
        let header = FileHeader::decode(&head, file_size)?;
        let mut page_zero = vec![0u8; header.page_size];
        file.seek(SeekFrom::Start(0)).map_err(StorageError::Io)?;
        file.read_exact(&mut page_zero).map_err(StorageError::Io)?;
        let header_info = crypto::decode_header_region_page(&page_zero, &header).ok();
        let office_len = crypto::office_descriptor_len(&page_zero);
        let encryption = crypto::decrypt_page_zero(&mut page_zero, &header, password, office_len)?;
        let page_zero: Rc<[u8]> = Rc::from(page_zero.into_boxed_slice());
        let mut cache = vec![None; CACHE_PAGES];
        cache[0] = Some((0, page_zero));
        Ok((
            Self {
                header,
                encryption,
                source: RefCell::new(Source::File(file)),
                cache: RefCell::new(cache),
                reads: Rc::new(Cell::new(1)),
            },
            header_info,
        ))
    }

    /// Wraps an already decrypted buffer (the writer handoff). No page is
    /// ever decrypted again.
    pub(crate) fn from_decrypted(
        bytes: Vec<u8>,
        header: FileHeader,
        encryption: Option<PageEncryption>,
    ) -> Self {
        Self {
            header,
            encryption,
            source: RefCell::new(Source::Decrypted(bytes)),
            cache: RefCell::new(vec![None; CACHE_PAGES]),
            reads: Rc::new(Cell::new(0)),
        }
    }

    /// Wraps an already-decrypted page provider (the page-backed writer's
    /// overlay snapshot); no page is decrypted again.
    pub(crate) fn from_pages(
        pages: Rc<dyn PageSource>,
        header: FileHeader,
        encryption: Option<PageEncryption>,
    ) -> Self {
        Self {
            header,
            encryption,
            source: RefCell::new(Source::Provided(pages)),
            cache: RefCell::new(vec![None; CACHE_PAGES]),
            reads: Rc::new(Cell::new(0)),
        }
    }

    /// Pages actually read from the underlying source so far.
    #[cfg(test)]
    pub(crate) fn reads(&self) -> usize {
        self.reads.get()
    }

    /// Shares this store's read counter with a test observer (phase 154,
    /// M175).
    #[cfg(test)]
    pub(crate) fn adopt_reads(&mut self, handle: Rc<Cell<usize>>) {
        handle.set(self.reads.get());
        self.reads = handle;
    }

    pub(crate) fn header(&self) -> &FileHeader {
        &self.header
    }

    /// The flat overlay snapshot when this store wraps a writer image.
    pub(crate) fn image_snapshot(&self) -> Option<crate::jet::writer::image::PageImage> {
        match &*self.source.borrow() {
            Source::Provided(pages) => pages.snapshot_image(),
            Source::File(_) | Source::Decrypted(_) => None,
        }
    }

    pub(crate) fn encryption(&self) -> Option<PageEncryption> {
        self.encryption
    }

    /// The decrypted whole file: a clone for the writer handoff, a page walk
    /// for a file-backed store. Only the write path needs this.
    pub(crate) fn materialize(&self) -> Result<Vec<u8>, StorageError> {
        let memory = match &*self.source.borrow() {
            Source::Decrypted(bytes) => Some(bytes.clone()),
            Source::File(_) | Source::Provided(_) => None,
        };
        if let Some(bytes) = memory {
            return Ok(bytes);
        }
        let mut out = Vec::with_capacity(self.header.page_count * self.header.page_size);
        for page in 0..self.header.page_count as u32 {
            out.extend_from_slice(&self.fetch(page)?);
        }
        Ok(out)
    }

    /// Reads, decrypts and caches one page.
    fn fetch(&self, page: u32) -> Result<Rc<[u8]>, StorageError> {
        // Slot 0 is reserved for page 0: the decrypted header region must
        // survive every other page's cache turnover.
        let slot = if page == 0 {
            0
        } else {
            1 + page as usize % (CACHE_PAGES - 1)
        };
        if let Some((cached, bytes)) = &self.cache.borrow()[slot]
            && *cached == page
        {
            return Ok(Rc::clone(bytes));
        }
        let provided = match &*self.source.borrow() {
            Source::Provided(pages) => Some(Rc::clone(pages)),
            Source::File(_) | Source::Decrypted(_) => None,
        };
        if let Some(pages) = provided {
            let bytes = pages.page(page)?;
            self.cache.borrow_mut()[slot] = Some((page, Rc::clone(&bytes)));
            return Ok(bytes);
        }
        let offset = self.header.page_offset(page)?;
        self.reads.set(self.reads.get() + 1);
        let mut buffer = vec![0u8; self.header.page_size];
        let from_file = match &mut *self.source.borrow_mut() {
            Source::File(file) => {
                file.seek(SeekFrom::Start(offset))
                    .map_err(StorageError::Io)?;
                file.read_exact(&mut buffer).map_err(StorageError::Io)?;
                true
            }
            Source::Decrypted(bytes) => {
                let end = offset as usize + self.header.page_size;
                let Some(slice) = bytes.get(offset as usize..end) else {
                    return Err(StorageError::Corrupt {
                        context: "page store".into(),
                        detail: format!(
                            "page {page} needs bytes {offset}..{end} of a {} byte buffer",
                            bytes.len()
                        ),
                    });
                };
                buffer.copy_from_slice(slice);
                false
            }
            Source::Provided(_) => unreachable!("handled above"),
        };
        if page == 0 && from_file {
            crypto::decrypt_header_region_only(&mut buffer, &self.header)?;
        }
        if page > 0
            && from_file
            && let Some(encryption) = self.encryption
        {
            crypto::rc4(&(encryption.db_key ^ page).to_le_bytes(), &mut buffer);
        }
        let bytes: Rc<[u8]> = Rc::from(buffer.into_boxed_slice());
        self.cache.borrow_mut()[slot] = Some((page, Rc::clone(&bytes)));
        Ok(bytes)
    }
}

impl PageSource for PageStore {
    fn header(&self) -> &FileHeader {
        &self.header
    }

    fn page(&self, page: u32) -> Result<Rc<[u8]>, StorageError> {
        self.fetch(page)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::jet::header::{JET_PRODUCT, JET4_VERSION, SIGNATURE};
    use crate::types::FormatVersion;

    /// A 600-page Jet4 file whose header region carries the password and
    /// whose pages are RC4-encrypted with a real key.
    fn encrypted_file(pages: usize) -> (Vec<u8>, Vec<u8>, PageEncryption) {
        const PAGE: usize = 4096;
        let header = FileHeader {
            format: FormatVersion::Jet4,
            version: JET4_VERSION,
            page_size: PAGE,
            page_count: pages,
        };
        let mut file = vec![0u8; pages * PAGE];
        file[..4].copy_from_slice(&SIGNATURE);
        file[4..4 + JET_PRODUCT.len()].copy_from_slice(JET_PRODUCT);
        file[0x14..0x18].copy_from_slice(&JET4_VERSION.to_le_bytes());
        for page in 1..pages {
            file[page * PAGE] = (page % 251) as u8;
        }
        let encryption =
            crypto::set_password(&mut file, &header, Some("secret")).expect("password");
        let plain_zero = file[..PAGE].to_vec();
        crypto::encrypt_file(&mut file, &header, encryption.as_ref()).expect("encrypt");
        (file, plain_zero, encryption.expect("a database key"))
    }

    fn temp_file(name: &str, bytes: &[u8]) -> std::path::PathBuf {
        let path =
            std::env::temp_dir().join(format!("datacraft-pages-{}-{name}", std::process::id()));
        std::fs::write(&path, bytes).expect("write the synthetic database");
        path
    }

    #[test]
    fn page_zero_stays_decrypted_after_the_cache_turns_over() {
        let (bytes, plain_zero, encryption) = encrypted_file(600);
        let path = temp_file("zero.mdb", &bytes);
        let (store, facts) = PageStore::open(&path, Some("secret")).expect("open");
        assert!(
            facts.is_some_and(|facts| facts.password_protected),
            "the page-0 facts name the password"
        );
        assert_eq!(
            store.fetch(0).expect("page 0").as_ref(),
            plain_zero.as_slice(),
            "the header region is decrypted at open"
        );
        let mut expected = bytes[7 * 4096..8 * 4096].to_vec();
        crypto::rc4(&(encryption.db_key ^ 7).to_le_bytes(), &mut expected);
        assert_eq!(
            store.fetch(7).expect("page 7").as_ref(),
            expected.as_slice(),
            "pages decrypt with db_key XOR page"
        );
        for page in 1..600 {
            store.fetch(page).expect("encrypted page");
        }
        assert_eq!(
            store.fetch(0).expect("page 0 again").as_ref(),
            plain_zero.as_slice(),
            "page 0 is pinned against cache turnover"
        );
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn the_cache_never_grows_past_its_capacity() {
        let (bytes, _, _) = encrypted_file(600);
        let path = temp_file("bound.mdb", &bytes);
        let (store, _) = PageStore::open(&path, Some("secret")).expect("open");
        let capacity = store.cache.borrow().len();
        assert_eq!(capacity, CACHE_PAGES);
        for page in 1..600 {
            store.fetch(page).expect("page");
        }
        assert_eq!(
            store.cache.borrow().len(),
            capacity,
            "a fixed slot vector never grows"
        );
        assert!(
            store.cache.borrow().iter().flatten().count() <= CACHE_PAGES,
            "no more pages than slots are held"
        );
        assert!(store.reads() <= 600, "a hit never re-reads");
        let _ = std::fs::remove_file(&path);
    }
}
