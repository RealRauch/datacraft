//! Index B-tree maintenance (phase 106, step 106.4; item M139):
//! descend to the leaf holding the key, split overflowing leaves (root
//! and second level), patch separators, and the stale-pointer sweep.
//! Free functions over [`Jet4Writer`]; the mutation entry points stay
//! on the main module's impl.

use super::distinct_keys;
use crate::error::StorageError;
use crate::jet::index_pages::{self, PhysicalIndex, RowPointer, entry_pointer};
use crate::jet::writer::Jet4Writer;

impl Jet4Writer {
    pub(crate) fn edit_index_leaf(
        &mut self,
        tdef_page: u32,
        index: &PhysicalIndex,
        key: Option<&[u8]>,
        edit: impl FnOnce(&mut Vec<Vec<u8>>) -> Result<(), StorageError>,
    ) -> Result<(), StorageError> {
        let page_size = self.header.page_size;
        let root_page = index.root_page;
        let page = self
            .read_page(root_page)
            .map_err(|_| StorageError::Corrupt {
                context: "index maintenance".into(),
                detail: format!("leaf page {} is beyond the file", root_page),
            })?;
        match page[0] {
            index_pages::PAGE_TYPE_LEAF => {
                self.edit_leaf_page(tdef_page, index, root_page, &[], page_size, edit)
            }
            other if other == index_pages::index_pages_interior_type() => {
                let Some(key) = key else {
                    return Err(StorageError::Unsupported {
                        reason: format!(
                            "index root page {} is interior — this maintenance pass needs the \
                             entry key to find the leaf (roadmap M15)",
                            root_page
                        ),
                    });
                };
                // Phase 113, step 113.1: the descent walks every level; the
                // path feeds the separator patches and the upward splits.
                let path = self.find_leaf_path(root_page, key, page_size)?;
                let leaf_page = *path.last().expect("the path ends at a leaf");
                self.edit_leaf_page(
                    tdef_page,
                    index,
                    leaf_page,
                    &path[..path.len() - 1],
                    page_size,
                    edit,
                )
            }
            other => Err(StorageError::Corrupt {
                context: "index maintenance".into(),
                detail: format!("index root page {} carries type 0x{other:02x}", root_page),
            }),
        }
    }

    /// The single-leaf edit path: edit, sort, encode, split on overflow and
    /// keep the separator chain (`parents`, root..immediate parent) honest.
    fn edit_leaf_page(
        &mut self,
        tdef_page: u32,
        index: &PhysicalIndex,
        leaf_page: u32,
        parents: &[u32],
        page_size: usize,
        edit: impl FnOnce(&mut Vec<Vec<u8>>) -> Result<(), StorageError>,
    ) -> Result<(), StorageError> {
        let mut leaf = self.decode_leaf_page(leaf_page, tdef_page, page_size)?;
        let before_last = leaf.entries.last().cloned();
        // The statistic dword tracks the index's distinct-key count. An
        // edit inside ONE leaf moves the whole-index distinct count by
        // exactly this leaf's delta (other leaves are untouched), so the
        // count is maintained incrementally — never a tree walk per edit
        // (phase 106, step 106.5; item M139).
        let distinct_before = distinct_keys(&leaf.entries);
        edit(&mut leaf.entries)?;
        leaf.entries.sort();
        let distinct_after = distinct_keys(&leaf.entries);
        let delta = distinct_after as i64 - distinct_before as i64;
        let can_split = !leaf.entries.is_empty();
        match index_pages::encode_leaf(&leaf, page_size) {
            Ok(encoded) => {
                self.edit_page(leaf_page)?[..page_size].copy_from_slice(&encoded);
            }
            // The leaf overflowed: split into two leaves. A full root leaf
            // grows the tree to two levels; any other leaf splits under its
            // parent, whose overfull book splits further up (113.1).
            Err(StorageError::Unsupported { .. }) if can_split => {
                if leaf_page == index.root_page {
                    self.split_leaf(tdef_page, index, leaf_page, leaf, page_size)?;
                } else {
                    self.split_leaf_under_interior(
                        tdef_page, index, leaf_page, leaf, parents, page_size,
                    )?;
                }
                return self.add_index_stat(tdef_page, index, delta);
            }
            Err(error) => return Err(error),
        }

        self.add_index_stat(tdef_page, index, delta)?;
        match leaf.entries.last() {
            None => self.remove_leaf_from_tree(tdef_page, parents, leaf_page, page_size),
            Some(new_last) if Some(new_last.clone()) != before_last && !parents.is_empty() => {
                self.patch_separator_up(parents, leaf_page, new_last, page_size)
            }
            Some(_) => Ok(()),
        }
    }

    /// Adds `delta` to the index's distinct-key statistic (the value real
    /// writers store; never negative).
    fn add_index_stat(
        &mut self,
        tdef_page: u32,
        index: &PhysicalIndex,
        delta: i64,
    ) -> Result<(), StorageError> {
        let at = 8 + index.stats_offset;
        let page = self.read_page(tdef_page)?;
        let current = u32::from_le_bytes(page[at..at + 4].try_into().expect("4 bytes")) as i64;
        let updated = (current + delta).max(0) as u32;
        self.edit_page(tdef_page)?[at..at + 4].copy_from_slice(&updated.to_le_bytes());
        Ok(())
    }

    /// Removes the entry carrying `pointer` from the leaf the `key`
    /// descends to; answers whether an entry was removed.
    pub(crate) fn edit_index_leaf_found(
        &mut self,
        tdef_page: u32,
        index: &PhysicalIndex,
        key: &[u8],
        pointer: &RowPointer,
    ) -> Result<bool, StorageError> {
        let mut removed = false;
        self.edit_index_leaf(tdef_page, index, Some(key), |entries| {
            let mut kept = Vec::with_capacity(entries.len());
            for entry in entries.drain(..) {
                if entry_pointer(&entry)? == *pointer {
                    removed = true;
                    continue;
                }
                kept.push(entry);
            }
            *entries = kept;
            Ok(())
        })?;
        Ok(removed)
    }

    /// Sweeps every leaf of the tree directly and removes the entry
    /// carrying `pointer` (the stale-row-image fallback). The tree walks at
    /// any depth, and every swept leaf's bookkeeping follows: a moved
    /// boundary key patches its separator chain, an emptied leaf leaves the
    /// book and the chain, and the distinct-key delta lands in the
    /// statistic (the same contract the descent path keeps).
    pub(crate) fn remove_entry_everywhere(
        &mut self,
        tdef_page: u32,
        index: &PhysicalIndex,
        pointer: &RowPointer,
    ) -> Result<(), StorageError> {
        let page_size = self.header.page_size;
        let leaves = self.walk_leaf_paths(index.root_page, page_size)?;
        let mut delta = 0i64;
        for (leaf_page, parents) in leaves {
            let page = self
                .read_page(leaf_page)
                .map_err(|_| StorageError::Corrupt {
                    context: "index maintenance".into(),
                    detail: format!("leaf page {} is beyond the file", leaf_page),
                })?;
            let mut leaf = index_pages::decode_leaf(leaf_page, &page[..])?;
            let before = leaf.entries.len();
            let before_last = leaf.entries.last().cloned();
            let before_distinct = distinct_keys(&leaf.entries);
            leaf.entries
                .retain(|entry| entry_pointer(entry).map(|p| p != *pointer).unwrap_or(true));
            if leaf.entries.len() == before {
                continue;
            }
            delta += distinct_keys(&leaf.entries) as i64 - before_distinct as i64;
            let emptied = leaf.entries.is_empty();
            let encoded = index_pages::encode_leaf(&leaf, page_size)?;
            self.edit_page(leaf_page)?[..page_size].copy_from_slice(&encoded);
            if index.root_page == leaf_page {
                continue;
            }
            if emptied {
                self.remove_leaf_from_tree(tdef_page, &parents, leaf_page, page_size)?;
            } else if leaf.entries.last() != before_last.as_ref() {
                let new_last = leaf.entries.last().cloned().expect("checked non-empty");
                self.patch_separator_up(&parents, leaf_page, &new_last, page_size)?;
            }
        }
        if delta != 0 {
            let at = 8 + index.stats_offset;
            let page = self.read_page(tdef_page)?;
            let current = u32::from_le_bytes(page[at..at + 4].try_into().expect("4 bytes")) as i64;
            let updated = (current + delta).max(0) as u32;
            self.edit_page(tdef_page)?[at..at + 4].copy_from_slice(&updated.to_le_bytes());
        }
        Ok(())
    }

    /// The next leaf's page number from a leaf header (0 = tail).
    pub(super) fn leaf_next_page(
        &self,
        leaf_page: u32,
        _page_size: usize,
    ) -> Result<u32, StorageError> {
        let page = self
            .read_page(leaf_page)
            .map_err(|_| StorageError::Corrupt {
                context: "index maintenance".into(),
                detail: format!("leaf page {} is beyond the file", leaf_page),
            })?;
        Ok(u32::from_le_bytes([page[16], page[17], page[18], page[19]]))
    }

    /// The previous leaf's page number from a leaf header (0 = head).
    pub(super) fn leaf_prev_page(
        &self,
        leaf_page: u32,
        _page_size: usize,
    ) -> Result<u32, StorageError> {
        let page = self
            .read_page(leaf_page)
            .map_err(|_| StorageError::Corrupt {
                context: "index maintenance".into(),
                detail: format!("leaf page {} is beyond the file", leaf_page),
            })?;
        Ok(u32::from_le_bytes([page[12], page[13], page[14], page[15]]))
    }

    /// Decodes a leaf page with its parent check.
    fn decode_leaf_page(
        &self,
        leaf_page: u32,
        tdef_page: u32,
        _page_size: usize,
    ) -> Result<index_pages::LeafPage, StorageError> {
        let page = self
            .read_page(leaf_page)
            .map_err(|_| StorageError::Corrupt {
                context: "index maintenance".into(),
                detail: format!("leaf page {} is beyond the file", leaf_page),
            })?;
        if page[0] != index_pages::PAGE_TYPE_LEAF {
            return Err(StorageError::Unsupported {
                reason: format!(
                    "index page {} is not a leaf — multi-page maintenance \
                     cannot descend through it",
                    leaf_page
                ),
            });
        }
        let leaf = index_pages::decode_leaf(leaf_page, &page)?;
        if leaf.parent != tdef_page {
            return Err(StorageError::Corrupt {
                context: "index maintenance".into(),
                detail: format!(
                    "leaf page {} belongs to table definition {} instead of {tdef_page}",
                    leaf_page, leaf.parent
                ),
            });
        }
        Ok(leaf)
    }

    /// Decodes an interior page from the file.
    pub(super) fn decode_interior_page(
        &self,
        page_no: u32,
        _page_size: usize,
    ) -> Result<index_pages::InteriorPage, StorageError> {
        let page = self.read_page(page_no).map_err(|_| StorageError::Corrupt {
            context: "index maintenance".into(),
            detail: format!("interior page {} is beyond the file", page_no),
        })?;
        index_pages::decode_interior(page_no, &page)
    }
}
