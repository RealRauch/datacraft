//! Index tree paths (phase 113, step 113.1; item M140): the generalized
//! descent to a leaf, the upward separator patches and the upward removal
//! of emptied nodes. The split paths live in the sibling `split` module;
//! the edit bookkeeping stays in `tree`.
//!
//! The engine's convention (unchanged by depth): every interior entry names
//! its child with that child's LAST key and the row pointer of that key, so
//! a separator change propagates exactly while the patched entry is its
//! parent's last one.

use crate::error::StorageError;
use crate::jet::index_pages::{self, RowPointer};
use crate::jet::writer::Jet4Writer;

/// The tree may not be deeper than this many interior levels (the decoder's
/// own walk uses the same bound).
const MAX_DEPTH: usize = 8;

impl Jet4Writer {
    /// Descends from `root` to the leaf that holds `key`; returns the path
    /// `[root, …, leaf]`. Every interior level picks the first entry whose
    /// separator is `>=` the sought key (the last child for a larger key).
    pub(super) fn find_leaf_path(
        &self,
        root: u32,
        key: &[u8],
        _page_size: usize,
    ) -> Result<Vec<u32>, StorageError> {
        let mut path = vec![root];
        let mut page_no = root;
        loop {
            if path.len() > MAX_DEPTH {
                return Err(StorageError::Unsupported {
                    reason: format!("the index tree under page {root} is deeper than {MAX_DEPTH}"),
                });
            }
            let page = self
                .read_page(page_no)
                .map_err(|_| corrupt(format!("page {page_no} is beyond the file")))?;
            match page[0] {
                index_pages::PAGE_TYPE_LEAF => return Ok(path),
                kind if kind == index_pages::index_pages_interior_type() => {
                    let interior = index_pages::decode_interior(page_no, &page)?;
                    let sought = if key.len() > 1 { &key[1..] } else { key };
                    let mut child = None;
                    for entry in &interior.entries {
                        let Some(separator) = entry.key.as_ref() else {
                            continue;
                        };
                        if separator.as_slice() >= sought {
                            child = Some(entry.child);
                            break;
                        }
                    }
                    let child = child
                        .or_else(|| interior.entries.last().map(|entry| entry.child))
                        .ok_or_else(|| {
                            corrupt(format!("interior page {page_no} carries no usable entries"))
                        })?;
                    path.push(child);
                    page_no = child;
                }
                other => {
                    return Err(corrupt(format!(
                        "page {page_no} in the index tree carries type 0x{other:02x}"
                    )));
                }
            }
        }
    }

    /// Patches the separator naming `child` in its parent and propagates the
    /// patch upward while the patched entry is the parent's last one.
    pub(super) fn patch_separator_up(
        &mut self,
        parents: &[u32],
        child: u32,
        last_image: &[u8],
        page_size: usize,
    ) -> Result<(), StorageError> {
        let key = separator_key(last_image)?;
        let pointer = index_pages::entry_pointer(last_image)?;
        self.patch_separator_key_up(parents, child, key, pointer, page_size)
    }

    /// The key/pointer form of [`Self::patch_separator_up`]: separates the
    /// separator data from the leaf image, so an interior whose last key
    /// moved can patch its ancestors through the same path.
    fn patch_separator_key_up(
        &mut self,
        parents: &[u32],
        child: u32,
        key: Vec<u8>,
        pointer: RowPointer,
        page_size: usize,
    ) -> Result<(), StorageError> {
        let mut child = child;
        let mut key = key;
        let mut pointer = pointer;
        for parent_page in parents.iter().rev() {
            let mut parent = self.decode_interior_page(*parent_page, page_size)?;
            let Some(position) = parent.entries.iter().position(|entry| entry.child == child)
            else {
                break;
            };
            parent.entries[position].flag = 0x7F;
            parent.entries[position].key = Some(key);
            parent.entries[position].pointer = Some(pointer);
            let was_last = position + 1 == parent.entries.len();
            let encoded = index_pages::encode_interior(&parent, page_size)?;
            self.edit_page(*parent_page)?[..page_size].copy_from_slice(&encoded);
            if !was_last {
                break;
            }
            let last = parent.entries.last().expect("checked non-empty");
            let (Some(last_key), Some(last_pointer)) = (last.key.clone(), last.pointer) else {
                break;
            };
            key = last_key;
            pointer = last_pointer;
            child = *parent_page;
        }
        Ok(())
    }

    /// Removes an emptied leaf from the book at every level and unlinks it
    /// from the leaf chain; an emptied root interior resets the root to the
    /// fresh single-empty-leaf shape.
    pub(super) fn remove_leaf_from_tree(
        &mut self,
        tdef_page: u32,
        parents: &[u32],
        leaf_page: u32,
        page_size: usize,
    ) -> Result<(), StorageError> {
        let prev = self.leaf_prev_page(leaf_page, page_size)?;
        let next = self.leaf_next_page(leaf_page, page_size)?;
        if prev != 0 {
            self.edit_page(prev)?[16..20].copy_from_slice(&next.to_le_bytes());
        }
        if next != 0 {
            self.edit_page(next)?[12..16].copy_from_slice(&prev.to_le_bytes());
        }
        if parents.is_empty() {
            // The root was a leaf and the edit emptied it: the empty leaf is
            // the fresh shape already — nothing to unlink.
            return Ok(());
        }
        self.remove_child_up(tdef_page, parents, leaf_page, page_size)
    }

    /// Removes `child` from the interior book, walking the ancestors until a
    /// node keeps entries; the last-entry propagation follows the engine's
    /// separator convention.
    ///
    /// Only a node that became empty leaves the book. An interior that keeps
    /// children after losing its last leaf stays where it is and only its
    /// separator is patched upward (item H64: unlinking the surviving
    /// interior orphaned every remaining entry below it).
    fn remove_child_up(
        &mut self,
        tdef_page: u32,
        parents: &[u32],
        leaf_page: u32,
        page_size: usize,
    ) -> Result<(), StorageError> {
        let mut child = leaf_page;
        for (depth, parent_page) in parents.iter().rev().enumerate() {
            let mut parent = self.decode_interior_page(*parent_page, page_size)?;
            let Some(position) = parent.entries.iter().position(|entry| entry.child == child)
            else {
                break;
            };
            if parent.entries.len() == 1 {
                // This interior loses its only child and leaves the book.
                if depth + 1 == parents.len() {
                    // It is the root: reset to the fresh empty leaf.
                    let fresh = index_pages::encode_leaf(
                        &index_pages::LeafPage {
                            parent: tdef_page,
                            next_leaf: 0,
                            prev_leaf: 0,
                            entries: Vec::new(),
                        },
                        page_size,
                    )?;
                    self.edit_page(*parent_page)?[..page_size].copy_from_slice(&fresh);
                    return Ok(());
                }
                child = *parent_page;
                continue;
            }
            parent.entries.remove(position);
            let encoded = index_pages::encode_interior(&parent, page_size)?;
            self.edit_page(*parent_page)?[..page_size].copy_from_slice(&encoded);
            if position < parent.entries.len() {
                // A sibling still ends the book here: nothing above changes.
                return Ok(());
            }
            // The parent survives and its own last key moved: only the
            // separators above are patched, the parent keeps its place.
            let last = parent.entries.last().expect("checked non-empty");
            let (Some(key), Some(pointer)) = (last.key.clone(), last.pointer) else {
                return Ok(());
            };
            let ancestors = &parents[..parents.len() - 1 - depth];
            return self.patch_separator_key_up(ancestors, *parent_page, key, pointer, page_size);
        }
        Ok(())
    }

    /// Every leaf with its ancestor path `[root, …, parent]` (the sweep's
    /// bookkeeping source; a cycle or an excessive depth refuses).
    pub(super) fn walk_leaf_paths(
        &self,
        root: u32,
        _page_size: usize,
    ) -> Result<Vec<(u32, Vec<u32>)>, StorageError> {
        let mut out = Vec::new();
        let mut parents = Vec::new();
        self.walk_leaf_paths_inner(root, &mut parents, &mut out)?;
        Ok(out)
    }

    fn walk_leaf_paths_inner(
        &self,
        page_no: u32,
        parents: &mut Vec<u32>,
        out: &mut Vec<(u32, Vec<u32>)>,
    ) -> Result<(), StorageError> {
        if parents.len() > MAX_DEPTH {
            return Err(StorageError::Unsupported {
                reason: format!("the index tree under page {page_no} is deeper than {MAX_DEPTH}"),
            });
        }
        let page = self
            .read_page(page_no)
            .map_err(|_| corrupt(format!("page {page_no} is beyond the file")))?;
        match page[0] {
            index_pages::PAGE_TYPE_LEAF => {
                out.push((page_no, parents.clone()));
                Ok(())
            }
            kind if kind == index_pages::index_pages_interior_type() => {
                let interior = index_pages::decode_interior(page_no, &page)?;
                parents.push(page_no);
                for entry in &interior.entries {
                    if parents.contains(&entry.child) {
                        return Err(corrupt(format!(
                            "the index tree revisits page {}",
                            entry.child
                        )));
                    }
                    self.walk_leaf_paths_inner(entry.child, parents, out)?;
                }
                parents.pop();
                Ok(())
            }
            other => Err(corrupt(format!(
                "page {page_no} in the index tree carries type 0x{other:02x}"
            ))),
        }
    }
}

/// The bare key bytes of a leaf entry image (flag + key + 4-byte pointer).
pub(super) fn separator_key(image: &[u8]) -> Result<Vec<u8>, StorageError> {
    if image.len() < 5 {
        return Err(corrupt(
            "a leaf entry is shorter than flag + pointer".to_owned(),
        ));
    }
    Ok(image[1..image.len() - 4].to_vec())
}

fn corrupt(detail: String) -> StorageError {
    StorageError::Corrupt {
        context: "index maintenance".into(),
        detail,
    }
}
