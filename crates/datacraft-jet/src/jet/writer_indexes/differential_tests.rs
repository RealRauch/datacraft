//! The differential guards (phase 106, step 106.5; the 2026-11-28
//! oracle acceptance): the split refusals, the index usage-row
//! bookkeeping and the chain-aware TDEF addressing that the acceptance
//! path does not reach.

use super::tests::{CATALOG, FRESH, writer};
use crate::jet::index_pages::{self, LeafPage, PhysicalIndex, RowPointer, encode_leaf};
use crate::jet::tdef::JetTableDef;
use crate::jet::usage_map::{MapRef, UsageMap};
use crate::jet::writer::Jet4Writer;

fn catalog_index(_writer: &Jet4Writer) -> PhysicalIndex {
    let def = JetTableDef::decode(FRESH, CATALOG).expect("catalog");
    index_pages::physical_indexes(&def).expect("physical indexes")[0].clone()
}

#[test]
fn a_split_refuses_an_undividable_leaf() {
    let mut writer = writer();
    let index = catalog_index(&writer);
    let page_size = writer.header.page_size;
    let entry = vec![0x7F, 0x80, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00];
    let leaf = LeafPage {
        parent: CATALOG,
        next_leaf: 0,
        prev_leaf: 0,
        entries: vec![entry],
    };
    // One entry cannot split: the left half would be empty.
    let error = writer
        .split_leaf(CATALOG, &index, index.root_page, leaf.clone(), page_size)
        .expect_err("one entry cannot split");
    assert!(error.to_string().contains("empty left half"), "{error:?}");
    // The under-interior path refuses the same way — over a real
    // interior root and a leaf page distinct from it (the split
    // rewrites the leaf before it decodes the interior).
    let leaf_page = writer.append_page().expect("append");
    let root_base = writer.header.page_offset(index.root_page).expect("offset") as usize;
    let interior = index_pages::InteriorPage {
        parent: CATALOG,
        entries: vec![index_pages::InteriorEntry {
            flag: 0x7F,
            key: Some(vec![0x80, 0x00, 0x00, 0x01]),
            pointer: Some(RowPointer { page: 1, row: 0 }),
            child: leaf_page,
        }],
    };
    let interior_encoded = index_pages::encode_interior(&interior, page_size).expect("encode");
    writer.file_mut()[root_base..root_base + page_size].copy_from_slice(&interior_encoded);
    let leaf_base = writer.header.page_offset(leaf_page).expect("offset") as usize;
    let leaf_encoded = encode_leaf(&leaf, page_size).expect("encode");
    writer.file_mut()[leaf_base..leaf_base + page_size].copy_from_slice(&leaf_encoded);
    let error = writer
        .split_leaf_under_interior(
            CATALOG,
            &index,
            leaf_page,
            leaf,
            &[index.root_page],
            page_size,
        )
        .expect_err("one entry cannot split under the interior");
    assert!(error.to_string().contains("empty left half"), "{error:?}");
}

#[test]
fn an_index_page_for_a_foreign_root_refuses() {
    let mut writer = writer();
    // No physical index roots at page 9_999.
    let error = writer
        .allocate_index_page(CATALOG, 9_999)
        .expect_err("no such root");
    assert!(error.to_string().contains("no physical index"), "{error:?}");
}

#[test]
fn a_fresh_index_owns_no_usage_row() {
    let mut writer = writer();
    // The template's catalog block carries the engine's own row
    // pointer (page 6 row 16); blanking it answers None and the next
    // mark allocates a fresh row on the table's usage page.
    let def = JetTableDef::decode(FRESH, CATALOG).expect("catalog");
    let ordinal = 0;
    let block = def.index_section_at + ordinal * crate::jet::index::REAL_INDEX_BLOCK;
    for at in [block + 34, block + 35, block + 36] {
        let (_, pos) = writer.tdef_block_location(CATALOG, at).expect("location");
        writer.file_mut()[pos] = 0;
    }
    assert!(
        writer
            .index_usage_map_ref(CATALOG, ordinal)
            .expect("read")
            .is_none()
    );
    // Marking allocates the row after the usage page's existing rows
    // and names it in the block.
    let (table_map_ref, _) = writer.table_used_map(CATALOG).expect("table map");
    let usage_base = writer
        .header
        .page_offset(table_map_ref.page)
        .expect("offset") as usize;
    let page_size = writer.header.page_size;
    let before =
        crate::jet::data_page::DataPage::decode(&writer.file()[usage_base..usage_base + page_size])
            .expect("decode")
            .records
            .len();
    writer.mark_index_page(CATALOG, ordinal, 30).expect("mark");
    let map_ref = writer
        .index_usage_map_ref(CATALOG, ordinal)
        .expect("read")
        .expect("the row is named now");
    assert_eq!(
        map_ref.page, table_map_ref.page,
        "the row lives on the usage page"
    );
    assert_eq!(
        map_ref.row as usize, before,
        "the row follows the existing ones"
    );
    let used = writer.map_row(map_ref).expect("read the row");
    assert!(used.owns(30), "the marked page is owned");
}

#[test]
fn a_stale_usage_pointer_answers_none() {
    let mut writer = writer();
    // The template's catalog index names page 6 row 16. Turning page 6
    // into a non-data page stales the pointer (compact relocation
    // behaves the same): the read answers None, never an error.
    let usage = MapRef { page: 6, row: 0 };
    let base = writer.header.page_offset(usage.page).expect("offset") as usize;
    writer.file_mut()[base] = 0x02; // was a data page
    let ordinal = 0;
    assert!(
        writer
            .index_usage_map_ref(CATALOG, ordinal)
            .expect("read")
            .is_none()
    );
}

#[test]
fn tdef_block_bytes_follow_the_page_chain() {
    let mut writer = writer();
    // Chain a continuation page off the catalog TDEF (the decoder
    // concatenates the blocks; the writer must address them the same
    // way). The parse stays bounded by tdef_len, so the def decodes
    // unchanged.
    let capacity = writer.header.page_size - 8;
    let continuation = writer.append_page().expect("append");
    let base = writer.header.page_offset(CATALOG).expect("offset") as usize;
    writer.file_mut()[base + 4..base + 8].copy_from_slice(&continuation.to_le_bytes());
    let cont_base = writer.header.page_offset(continuation).expect("offset") as usize;
    writer.file_mut()[cont_base] = crate::jet::page::PAGE_TYPE_TDEF;
    writer.file_mut()[cont_base + 1] = 0x01;

    // The first byte past the first page's capacity resolves onto the
    // continuation page.
    let at = capacity;
    let (page, pos) = writer.tdef_block_location(CATALOG, at).expect("location");
    assert_eq!(page, continuation, "the offset follows the chain");
    writer
        .write_tdef_block(CATALOG, at, &[0xAB, 0xCD])
        .expect("write");
    assert_eq!(writer.file()[pos], 0xAB);
    assert_eq!(writer.file()[pos + 1], 0xCD);
    assert_eq!(
        writer.read_tdef_block(CATALOG, at).expect("read"),
        0xAB,
        "the read walks the same chain"
    );

    // An offset past the whole chain refuses precisely.
    let error = writer
        .tdef_block_location(CATALOG, 2 * capacity)
        .expect_err("past the chain");
    assert!(error.to_string().contains("past the end"), "{error:?}");
}

#[test]
fn a_map_row_read_refuses_a_non_data_page() {
    let writer = writer();
    let error = writer
        .map_row(MapRef {
            page: 3, // MSysACEs' TDEF page
            row: 0,
        })
        .expect_err("a TDEF page holds no map rows");
    assert!(error.to_string().contains("not a data page"), "{error:?}");
}

#[test]
fn appending_a_map_row_extends_the_usage_page() {
    let mut writer = writer();
    let (table_map_ref, table_map) = writer.table_used_map(CATALOG).expect("table map");
    let usage_base = writer
        .header
        .page_offset(table_map_ref.page)
        .expect("offset") as usize;
    let page_size = writer.header.page_size;
    let before =
        crate::jet::data_page::DataPage::decode(&writer.file()[usage_base..usage_base + page_size])
            .expect("decode")
            .records
            .len();
    let fresh = UsageMap {
        start_page: 0,
        bitmap: vec![0u8; table_map.bitmap.len()],
    };
    let row = writer
        .append_map_row(table_map_ref.page, &fresh)
        .expect("append");
    assert_eq!(row as usize, before, "the row follows the existing ones");
    // The page decodes with the new slot count and the rows stay
    // back-to-front.
    let base = writer
        .header
        .page_offset(table_map_ref.page)
        .expect("offset") as usize;
    let page_size = writer.header.page_size;
    let page = &writer.file()[base..base + page_size];
    let decoded = crate::jet::data_page::DataPage::decode(page).expect("decodes");
    assert_eq!(
        decoded.records.len(),
        before + 1,
        "the appended row joins the existing ones"
    );
    let mut previous = page_size;
    for &(start, end, _) in &decoded.records {
        assert!(end == previous, "rows keep back-to-front packing");
        previous = start;
    }
}
