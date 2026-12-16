//! Unit tests for the Jet4 port adapter (step 16.1 split; the fixture-level
//! contracts live in `tests/port_adapter.rs`).

use super::*;
use crate::jet::JetType;
use crate::jet::tdef::{JetColumn, flags};
use crate::mapping::to_field_value;
use crate::port_schema::field_def;
use crate::types::StorageValue;
use datacraft_core::command::Command;
use datacraft_core::core::Core;
use datacraft_core::event::Event;
use datacraft_core::port::*;
use datacraft_core::schema::{BinaryKind, FieldDef, FieldKind, NumericKind, TableDef};

/// The physical -> domain mapping is 1:1 and total over the value
/// vocabulary (fixture rows do not exercise every family).
#[test]
fn every_storage_value_maps_to_its_domain_family() {
    let cases: Vec<(StorageValue, FieldValue)> = vec![
        (StorageValue::Null, FieldValue::Null),
        (StorageValue::Bit(true), FieldValue::Boolean(true)),
        (StorageValue::Int(7), FieldValue::Integer(7)),
        (StorageValue::Float(1.5), FieldValue::Float(1.5)),
        (StorageValue::Currency(2500), FieldValue::Currency(2500)),
        (
            StorageValue::DateTime(45_000.5),
            FieldValue::DateTime(45_000.5),
        ),
        (StorageValue::Text("x".into()), FieldValue::Text("x".into())),
        (
            StorageValue::Binary(vec![1, 2]),
            FieldValue::Binary(vec![1, 2]),
        ),
        (StorageValue::Guid([9; 16]), FieldValue::Guid([9; 16])),
        (StorageValue::Decimal(1234), FieldValue::Decimal(1234)),
    ];
    for (stored, expected) in cases {
        assert_eq!(to_field_value(&stored), expected);
    }
}

/// A complex column without a `MSysComplexColumns` mapping keeps the
/// documented attachment fallback (files without the catalog still read).
#[test]
fn an_unmapped_complex_column_falls_back_to_attachment() {
    let file = std::fs::read(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("..")
            .join("fixtures")
            .join("testV2000.mdb"),
    )
    .expect("fixture");
    let reader = Jet4TableReader::new(file).expect("reader");
    let complex = ComplexCatalog::default();
    let column = JetColumn::new("Attachments", JetType::Complex, flags::FIXED, 0, 0, 4);
    let field = field_def(&column, None, &complex, &reader).expect("field");
    assert_eq!(field.kind, FieldKind::Binary(BinaryKind::Attachment));
}

fn probe_scratch_path(stem: &str) -> std::path::PathBuf {
    static COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let serial = COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    std::env::temp_dir().join(format!(
        "datacraft-join-probe-{}-{serial}-{stem}.mdb",
        std::process::id()
    ))
}

struct ProbeScratch(std::path::PathBuf);

impl Drop for ProbeScratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

fn probe_column(expression: &str) -> datacraft_core::port::NativeQueryColumn {
    datacraft_core::port::NativeQueryColumn {
        table: None,
        field: None,
        expression: Some(expression.to_owned()),
        descending: false,
    }
}

/// The native join drives from the small table and probes the large indexed
/// partner: the page-read count follows the index path and the matching
/// rows, never the large table's page count (phase 154, M175).
#[test]
fn a_native_join_probes_a_large_indexed_table_without_scanning_it() {
    let path = probe_scratch_path("join");
    let _scratch = ProbeScratch(path.clone());
    {
        let mut port = Jet4Port::new();
        port.create_database(&path, DatabaseFormat::Jet4)
            .expect("create Jet4 database");
        port.open(&path, None).expect("open the created database");
        let large = TableDef::new(
            "Large",
            vec![
                FieldDef::new("id", FieldKind::Number(NumericKind::LongInteger)),
                FieldDef::new("note", FieldKind::Text { max_len: 60 }),
            ],
        )
        .with_primary_key(["id"]);
        let small = TableDef::new(
            "Small",
            vec![FieldDef::new(
                "id",
                FieldKind::Number(NumericKind::LongInteger),
            )],
        )
        .with_primary_key(["id"]);
        port.create_table(&large).expect("create Large");
        port.create_table(&small).expect("create Small");
        let large_ops: Vec<RowWriteOp> = (0..24000)
            .map(|index| {
                RowWriteOp::Insert(vec![
                    FieldValue::Integer(index),
                    FieldValue::Text(format!("row-{index:06}-padding-padding-padding-padding")),
                ])
            })
            .collect();
        port.write_row_ops("Large", &large_ops)
            .expect("insert the large table");
        let small_ops: Vec<RowWriteOp> = [0i64, 6000, 12000, 18000, 23999]
            .into_iter()
            .map(|id| RowWriteOp::Insert(vec![FieldValue::Integer(id)]))
            .collect();
        port.write_row_ops("Small", &small_ops)
            .expect("insert the small table");
    }

    let mut scan_port = Jet4Port::new();
    scan_port
        .open(&path, None)
        .expect("open for the scan baseline");
    let scan_reads = scan_port.page_reads_probe();
    let open_reads = scan_reads.get();
    let file_pages = std::fs::metadata(&path).expect("metadata").len() / 4096;
    scan_reads.set(0);
    let all = scan_port
        .read_rows(
            "Large",
            RowRange {
                start: 0,
                len: usize::MAX,
            },
        )
        .expect("full scan baseline");
    assert_eq!(all.len(), 24000);
    let full_scan_reads = scan_reads.get();
    drop(scan_port);

    let mut port = Jet4Port::new();
    let query = datacraft_core::port::NativeQuery {
        name: "QJoinNoWhere".to_owned(),
        kind: datacraft_core::port::NativeQueryKind::Select,
        tables: vec!["Large".to_owned(), "Small".to_owned()],
        columns: vec![probe_column("Large.id"), probe_column("Small.id")],
        criteria: Vec::new(),
        group_by: Vec::new(),
        having: Vec::new(),
        joins: vec![datacraft_core::port::NativeJoin {
            expression: "Large.id = Small.id".to_owned(),
            kind: datacraft_core::port::NativeJoinKind::Inner,
        }],
        order_by: Vec::new(),
        select_flags: 0,
        parameters: Vec::new(),
    };
    port.with_test_native_queries(vec![query]);
    let reads = port.page_reads_probe();
    let mut core = Core::new(Box::new(port));
    let events = core.dispatch(Command::OpenDatabase {
        path: path.clone(),
        password: None,
        source: None,
    });
    assert!(
        matches!(events.as_slice(), [Event::DatabaseOpened { .. }]),
        "{events:?}"
    );
    reads.set(0);
    let result = core
        .run_query("QJoinNoWhere")
        .expect("the probed join runs");
    let probe_reads = reads.get();
    assert_eq!(result.columns, ["id", "id"]);
    assert_eq!(
        result.rows,
        [0i64, 6000, 12000, 18000, 23999]
            .into_iter()
            .map(|id| vec![FieldValue::Integer(id), FieldValue::Integer(id)])
            .collect::<Vec<_>>()
    );
    assert!(
        file_pages > 512,
        "the fixture must exceed the page cache to measure reads: {file_pages}"
    );
    assert!(open_reads > 0);
    assert!(
        full_scan_reads > 0,
        "the full-scan baseline must read pages"
    );
    assert!(
        probe_reads * 2 < full_scan_reads,
        "the join read {probe_reads} pages; a full scan reads {full_scan_reads}"
    );
}
