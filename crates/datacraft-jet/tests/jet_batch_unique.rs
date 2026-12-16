//! Batch uniqueness state (phase 153, step 153.2; item M172).
//!
//! The batch check builds its key sets once and then simulates every
//! operation in order; a key freed by an earlier update or delete may be
//! reused later in the same batch, while a duplicate introduced inside the
//! batch is refused before a byte is written.

use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use datacraft_core::port::*;
use datacraft_core::schema::{FieldDef, FieldKind, FieldValue, IndexMode, NumericKind, TableDef};
use datacraft_jet::port_adapter::Jet4Port;

fn scratch_path(stem: &str) -> PathBuf {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    std::env::temp_dir().join(format!(
        "datacraft-jet-batch-{}-{n}-{stem}.mdb",
        std::process::id()
    ))
}

struct Scratch(PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

fn table() -> TableDef {
    TableDef::new(
        "People",
        vec![
            FieldDef::new("id", FieldKind::Number(NumericKind::LongInteger)),
            FieldDef::new("name", FieldKind::Text { max_len: 20 }),
        ],
    )
    .with_primary_key(["id"])
}

fn opened() -> (Scratch, Jet4Port) {
    let path = scratch_path("db");
    let scratch = Scratch(path.clone());
    let mut port = Jet4Port::new();
    port.create_database(&path, DatabaseFormat::Jet4)
        .expect("create");
    port.open(&path, None).expect("open");
    port.create_table(&table()).expect("create table");
    port.insert_row(
        "People",
        &[FieldValue::Integer(1), FieldValue::Text("ada".into())],
    )
    .expect("first row");
    port.insert_row(
        "People",
        &[FieldValue::Integer(2), FieldValue::Text("grace".into())],
    )
    .expect("second row");
    (scratch, port)
}

fn row(id: i64, name: &str) -> Vec<FieldValue> {
    vec![FieldValue::Integer(id), FieldValue::Text(name.into())]
}

fn count(port: &Jet4Port) -> usize {
    port.row_count("People").expect("row count")
}

#[test]
fn a_duplicate_inside_the_batch_is_refused_atomically() {
    let (_scratch, mut port) = opened();
    let before = count(&port);
    let error = port
        .write_row_ops(
            "People",
            &[
                RowWriteOp::Insert(row(3, "linus")),
                RowWriteOp::Insert(row(3, "duplicate")),
            ],
        )
        .expect_err("the second insert duplicates the first");
    assert!(error.to_string().contains("unique index"), "{error}");
    assert_eq!(count(&port), before, "no byte of the batch was applied");
}

#[test]
fn a_key_freed_by_a_delete_is_reusable_later_in_the_batch() {
    let (_scratch, mut port) = opened();
    port.write_row_ops(
        "People",
        &[
            RowWriteOp::Delete { row: 1 },
            RowWriteOp::Insert(row(2, "grace again")),
        ],
    )
    .expect("the delete frees the key for the insert");
    let rows = port
        .read_rows("People", RowRange { start: 0, len: 10 })
        .expect("read");
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[1][1], FieldValue::Text("grace again".into()));
}

#[test]
fn an_updated_key_frees_the_old_value_for_a_later_insert() {
    let (_scratch, mut port) = opened();
    port.write_row_ops(
        "People",
        &[
            RowWriteOp::Update {
                row: 0,
                values: row(7, "ada moved"),
            },
            RowWriteOp::Insert(row(1, "ada successor")),
        ],
    )
    .expect("the update frees key 1");
    let rows = port
        .read_rows("People", RowRange { start: 0, len: 10 })
        .expect("read");
    assert_eq!(rows[0][0], FieldValue::Integer(7));
    assert_eq!(rows[2][0], FieldValue::Integer(1));
}

#[test]
fn a_batch_that_reuses_a_still_held_key_is_refused() {
    let (_scratch, mut port) = opened();
    let before = count(&port);
    let error = port
        .write_row_ops(
            "People",
            &[
                RowWriteOp::Insert(row(3, "linus")),
                RowWriteOp::Update {
                    row: 1,
                    values: row(3, "collision"),
                },
            ],
        )
        .expect_err("both operations target key 3");
    assert!(error.to_string().contains("unique index"), "{error}");
    assert_eq!(count(&port), before);
}

/// A table without a primary key takes a multi-insert batch (step 157.1,
/// item M187): the key-set guard must not fabricate an empty primary-key
/// tuple from the first insert — with a unique column present the batch
/// check skips its short-circuit, and the second insert used to answer
/// the empty-tuple uniqueness violation although the table has no key.
#[test]
fn a_keyless_table_takes_a_multi_insert_batch() {
    let mut keyless = TableDef::new(
        "Notes",
        vec![
            FieldDef::new("id", FieldKind::Number(NumericKind::LongInteger)),
            FieldDef::new("code", FieldKind::Text { max_len: 20 }),
        ],
    );
    keyless.fields[1].properties.indexed = IndexMode::NoDuplicates;
    let path = scratch_path("keyless");
    let scratch = Scratch(path.clone());
    let mut port = Jet4Port::new();
    port.create_database(&path, DatabaseFormat::Jet4)
        .expect("create");
    port.open(&path, None).expect("open");
    port.create_table(&keyless).expect("create table");
    port.write_row_ops(
        "Notes",
        &[
            RowWriteOp::Insert(vec![
                FieldValue::Integer(1),
                FieldValue::Text("first".into()),
            ]),
            RowWriteOp::Insert(vec![
                FieldValue::Integer(2),
                FieldValue::Text("second".into()),
            ]),
        ],
    )
    .expect("a table without a primary key accepts every insert");
    let rows = port
        .read_rows("Notes", RowRange { start: 0, len: 10 })
        .expect("read");
    assert_eq!(rows.len(), 2, "both rows persist");
    assert_eq!(rows[0][1], FieldValue::Text("first".into()));
    assert_eq!(rows[1][1], FieldValue::Text("second".into()));
    drop(scratch);
}
