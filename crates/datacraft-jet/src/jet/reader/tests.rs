//! Reader contract tests (split from `reader.rs` for the L30 gate).

use super::*;

fn fixture(name: &str) -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures")
        .join(name)
}

/// Phase 160 (M183): a shifted usage-map window marks the high owner
/// page only; the pages below `start_page` are not an implicit owned
/// prefix and must not trigger a whole-file scan.
#[test]
fn a_shifted_window_does_not_scan_pages_below_its_start() {
    let template = crate::jet::create::fresh_bytes();
    let mut writer = crate::jet::writer::Jet4Writer::new(template).expect("writer");
    let tdef = writer
        .create_table(
            "Shifted",
            &[crate::jet::tdef::JetColumn::new(
                "id",
                crate::jet::tdef::JetType::LongInt,
                0x03,
                0,
                0,
                4,
            )],
        )
        .expect("table");
    for _ in 0..600 {
        writer.allocate_page(tdef).expect("filler page");
    }
    writer
        .insert_row(tdef, &[crate::types::StorageValue::Int(1)])
        .expect("row");
    let data_page = writer.last_insert.expect("row location").0;
    assert!(data_page >= 512, "data page sits past the first window");
    let (map_ref, mut map) = writer.table_used_map(tdef).expect("map");
    map.start_page = data_page & !511;
    map.bitmap = vec![0u8; 64];
    map.set(data_page).expect("mark the owner page");
    writer.rewrite_map_row(map_ref, &map).expect("rewrite map");
    let reader = Jet4TableReader::new(writer.into_file()).expect("reader");
    let data = reader.read_table(tdef).expect("read the table");
    assert_eq!(data.rows.len(), 1);
    assert!(
        reader.pages_read() < 80,
        "only the marked owner page is walked, not the pages below the window ({} reads)",
        reader.pages_read()
    );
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
