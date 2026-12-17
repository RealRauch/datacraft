//! Leaf and interior split paths (phase 106, step 106.4; item M139;
//! generalized to N levels in phase 113, step 113.1; item M140). The
//! edit/descent/book machinery lives in the sibling `tree` and `tree_path`
//! modules; the splits ride the same `Jet4Writer` impl.
//!
//! Shape rules (pinned for the two-level case by `index_split.rs`):
//! a full root leaf becomes an interior root on the same page; every other
//! split keeps the left half in place and moves the right half to a fresh
//! page. A full interior splits the same way; a full ROOT interior becomes
//! a new root on its own page with two fresh interior children (the root
//! page stays the TDEF's `first_dp`).

use crate::error::StorageError;
use crate::jet::index_pages::{self, InteriorEntry, InteriorPage, PhysicalIndex};
use crate::jet::writer::Jet4Writer;

use super::tree_path::separator_key;

impl Jet4Writer {
    /// Splits a full leaf root: half the entries move to a new sibling, and
    /// the root page itself becomes the interior (two levels; the pinned
    /// engine shape at this scale).
    pub(super) fn split_leaf(
        &mut self,
        tdef_page: u32,
        index: &PhysicalIndex,
        _leaf_page: u32,
        leaf: index_pages::LeafPage,
        page_size: usize,
    ) -> Result<(), StorageError> {
        let split_at = leaf.entries.len() / 2;
        let mut left = index_pages::LeafPage {
            parent: tdef_page,
            // The chain head: the old root leaf's links die with the split
            // (a two-leaf chain restarts here).
            next_leaf: 0,
            prev_leaf: 0,
            entries: leaf.entries[..split_at].to_vec(),
        };
        let mut right = index_pages::LeafPage {
            parent: tdef_page,
            next_leaf: 0,
            prev_leaf: 0,
            entries: leaf.entries[split_at..].to_vec(),
        };
        left.entries.sort();
        // The engine's interior book (verified on the dao-oracle trees):
        // entry[i] names leaf i with leaf i's OWN last key — the row is
        // the bookmark, and the descent picks the first entry whose key
        // is >= the sought key.
        let left_separator = left
            .entries
            .last()
            .cloned()
            .ok_or_else(|| empty_half("left"))?;
        let right_separator = right
            .entries
            .last()
            .cloned()
            .ok_or_else(|| empty_half("right"))?;
        // Both leaves move to fresh pages — the root page itself becomes
        // the interior, so reusing it for the left leaf would lose the
        // tree (the root write overwrites the leaf bytes). Index pages
        // join the index's own usage row (2026-11-28 differential).
        let left_page = self.allocate_index_page(tdef_page, index.root_page)?;
        let right_page = self.allocate_index_page(tdef_page, index.root_page)?;
        // The new chain: left -> right (the old root leaf's links die
        // with the split).
        left.next_leaf = right_page;
        right.prev_leaf = left_page;
        let left_encoded = index_pages::encode_leaf(&left, page_size)?;
        let right_encoded = index_pages::encode_leaf(&right, page_size)?;
        self.edit_page(left_page)?[..page_size].copy_from_slice(&left_encoded);
        self.edit_page(right_page)?[..page_size].copy_from_slice(&right_encoded);

        // The root becomes an interior page: one entry per leaf, each
        // naming its leaf with its own last key.
        let interior = InteriorPage {
            parent: tdef_page,
            entries: vec![
                leaf_separator(left_page, &left_separator)?,
                leaf_separator(right_page, &right_separator)?,
            ],
        };
        let encoded = index_pages::encode_interior(&interior, page_size)?;
        self.edit_page(index.root_page)?[..page_size].copy_from_slice(&encoded);
        Ok(())
    }

    /// Splits a full leaf under an interior at any depth: both halves move
    /// to fresh pages, the immediate parent's entry becomes two, and an
    /// overfull parent splits further up (a new root level on demand).
    pub(super) fn split_leaf_under_interior(
        &mut self,
        tdef_page: u32,
        index: &PhysicalIndex,
        leaf_page: u32,
        leaf: index_pages::LeafPage,
        parents: &[u32],
        page_size: usize,
    ) -> Result<(), StorageError> {
        let split_at = leaf.entries.len() / 2;
        let left = index_pages::LeafPage {
            parent: tdef_page,
            next_leaf: 0,
            prev_leaf: 0,
            entries: leaf.entries[..split_at].to_vec(),
        };
        let right = index_pages::LeafPage {
            parent: tdef_page,
            next_leaf: 0,
            prev_leaf: 0,
            entries: leaf.entries[split_at..].to_vec(),
        };
        // The sibling joins the index's own usage row (2026-11-28
        // differential: index pages are owned separately from the table's
        // data map).
        let right_page = self.allocate_index_page(tdef_page, index.root_page)?;
        // The sibling splices into the leaf chain between leaf_page and
        // its old successor (the links ride the leaf headers, phase 106,
        // step 106.5; item M139).
        let old_next = self.leaf_next_page(leaf_page, page_size)?;
        let mut left = left;
        let mut right = right;
        left.next_leaf = right_page;
        left.prev_leaf = self.leaf_prev_page(leaf_page, page_size)?;
        right.next_leaf = old_next;
        right.prev_leaf = leaf_page;
        // The old successor's prev pointer moves to the sibling.
        if old_next != 0 {
            self.edit_page(old_next)?[12..16].copy_from_slice(&right_page.to_le_bytes());
        }
        let left_encoded = index_pages::encode_leaf(&left, page_size)?;
        let right_encoded = index_pages::encode_leaf(&right, page_size)?;
        self.edit_page(leaf_page)?[..page_size].copy_from_slice(&left_encoded);
        self.edit_page(right_page)?[..page_size].copy_from_slice(&right_encoded);

        // The parent's book gains the sibling; an overfull parent splits.
        let Some(parent_page) = parents.last().copied() else {
            return Err(StorageError::Corrupt {
                context: "index maintenance".into(),
                detail: "a leaf under no interior cannot split into a book".to_owned(),
            });
        };
        let mut parent = self.decode_interior_page(parent_page, page_size)?;
        let left_separator = separator_of_leaf(&left).map_err(|_| empty_half("left"))?;
        let right_separator = separator_of_leaf(&right).map_err(|_| empty_half("right"))?;
        let mut grown: Vec<InteriorEntry> = Vec::with_capacity(parent.entries.len() + 1);
        for entry in parent.entries.drain(..) {
            if entry.child != leaf_page {
                grown.push(entry);
                continue;
            }
            grown.push(leaf_separator(leaf_page, &left_separator)?);
            grown.push(leaf_separator(right_page, &right_separator)?);
        }
        parent.entries = grown;
        self.write_interior_or_split(
            tdef_page,
            index,
            parent_page,
            parent,
            &parents[..parents.len() - 1],
            page_size,
        )
    }

    /// Writes an interior page, splitting it upward when its entry area is
    /// full (the encoder's overfull refusal is the split trigger).
    pub(super) fn write_interior_or_split(
        &mut self,
        tdef_page: u32,
        index: &PhysicalIndex,
        page_no: u32,
        interior: InteriorPage,
        parents: &[u32],
        page_size: usize,
    ) -> Result<(), StorageError> {
        match index_pages::encode_interior(&interior, page_size) {
            Ok(encoded) => {
                self.edit_page(page_no)?[..page_size].copy_from_slice(&encoded);
                Ok(())
            }
            Err(StorageError::Unsupported { reason }) if reason.contains("entry area holds") => {
                self.split_interior_up(tdef_page, index, page_no, interior, parents, page_size)
            }
            Err(error) => Err(error),
        }
    }

    /// Splits a full interior into two halves and propagates the new
    /// separator upward. A full root becomes a new root page with two fresh
    /// interior children — the TDEF's `first_dp` keeps addressing the root.
    fn split_interior_up(
        &mut self,
        tdef_page: u32,
        index: &PhysicalIndex,
        page_no: u32,
        interior: InteriorPage,
        parents: &[u32],
        page_size: usize,
    ) -> Result<(), StorageError> {
        let split_at = interior.entries.len() / 2;
        let left = InteriorPage {
            parent: tdef_page,
            entries: interior.entries[..split_at].to_vec(),
        };
        let right = InteriorPage {
            parent: tdef_page,
            entries: interior.entries[split_at..].to_vec(),
        };
        if parents.is_empty() {
            // Root split: the old root page becomes the new root over two
            // fresh interior children (the two-level leaf-root shape stays
            // untouched in `split_leaf`).
            let left_page = self.allocate_index_page(tdef_page, index.root_page)?;
            let right_page = self.allocate_index_page(tdef_page, index.root_page)?;
            self.write_page(
                left_page,
                &index_pages::encode_interior(&left, page_size)?,
                page_size,
            )?;
            self.write_page(
                right_page,
                &index_pages::encode_interior(&right, page_size)?,
                page_size,
            )?;
            let root = InteriorPage {
                parent: tdef_page,
                entries: vec![
                    interior_separator(left_page, &left)?,
                    interior_separator(right_page, &right)?,
                ],
            };
            self.write_page(
                page_no,
                &index_pages::encode_interior(&root, page_size)?,
                page_size,
            )
        } else {
            // Non-root split: the left half keeps the page, the right half
            // moves to a fresh page and enters the parent's book.
            let right_page = self.allocate_index_page(tdef_page, index.root_page)?;
            self.write_page(
                page_no,
                &index_pages::encode_interior(&left, page_size)?,
                page_size,
            )?;
            self.write_page(
                right_page,
                &index_pages::encode_interior(&right, page_size)?,
                page_size,
            )?;
            let parent_page = *parents.last().expect("non-empty");
            let mut parent = self.decode_interior_page(parent_page, page_size)?;
            let mut grown: Vec<InteriorEntry> = Vec::with_capacity(parent.entries.len() + 1);
            for entry in parent.entries.drain(..) {
                if entry.child != page_no {
                    grown.push(entry);
                    continue;
                }
                grown.push(interior_separator(page_no, &left)?);
                grown.push(interior_separator(right_page, &right)?);
            }
            parent.entries = grown;
            self.write_interior_or_split(
                tdef_page,
                index,
                parent_page,
                parent,
                &parents[..parents.len() - 1],
                page_size,
            )
        }
    }

    fn write_page(
        &mut self,
        page_no: u32,
        encoded: &[u8],
        page_size: usize,
    ) -> Result<(), StorageError> {
        self.edit_page(page_no)?[..page_size].copy_from_slice(encoded);
        Ok(())
    }
}

/// The separator entry naming a leaf, from the leaf's last entry image.
fn leaf_separator(child: u32, image: &[u8]) -> Result<InteriorEntry, StorageError> {
    Ok(InteriorEntry {
        flag: 0x7F,
        key: Some(separator_key(image)?),
        pointer: Some(index_pages::entry_pointer(image)?),
        child,
    })
}

/// The separator entry naming an interior child, from that child's last
/// entry (the engine's convention: the child's own last key + pointer).
fn interior_separator(child: u32, interior: &InteriorPage) -> Result<InteriorEntry, StorageError> {
    let last = interior
        .entries
        .last()
        .ok_or_else(|| empty_half("interior"))?;
    let Some(key) = last.key.clone() else {
        return Err(StorageError::Unsupported {
            reason: "splitting an interior with the engine's short entry form is not \
                     decoded — the short form carries no separator key"
                .to_owned(),
        });
    };
    Ok(InteriorEntry {
        flag: 0x7F,
        key: Some(key),
        pointer: last.pointer,
        child,
    })
}

fn separator_of_leaf(leaf: &index_pages::LeafPage) -> Result<Vec<u8>, StorageError> {
    leaf.entries
        .last()
        .cloned()
        .ok_or_else(|| empty_half("leaf"))
}

fn empty_half(side: &str) -> StorageError {
    StorageError::Corrupt {
        context: "index maintenance".into(),
        detail: format!("the split produced an empty {side} half"),
    }
}
