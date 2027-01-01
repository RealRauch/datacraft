//! Driver capability invariants over the SQLite backend (phase 30, item
//! M17; ADR-7): the driver names itself, reports honest per-session
//! capabilities (a read-only file disables the write capabilities), and
//! every reported `No` answers on the matching port call. RED state:
//! `SqlitePort` does not override the capability reporting yet — it
//! answers the optimistic trait defaults.

use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use datacraft_core::port::*;
use datacraft_core::port::{DriverId, PortError, RowRange, SchemaChange, Support};
use datacraft_core::schema::FieldValue;
use datacraft_sqlite::SqlitePort;

fn scratch_path(stem: &str) -> PathBuf {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    std::env::temp_dir().join(format!(
        "datacraft-sqlite-caps-{}-{n}-{stem}",
        std::process::id()
    ))
}

struct Scratch(PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

fn writable_database() -> Scratch {
    let path = scratch_path("data.sqlite");
    let _ = std::fs::remove_file(&path);
    let conn = rusqlite::Connection::open(&path).expect("create scratch database");
    conn.execute_batch(
        "CREATE TABLE notes (id INTEGER PRIMARY KEY, body TEXT);
         INSERT INTO notes (body) VALUES ('hello');",
    )
    .expect("populate scratch database");
    Scratch(path)
}

/// The SQLite driver reports its identity and its honest writable set:
/// no schema alteration, no atomic batches, no passwords, no Jet-style
/// inventories — but engine-assigned AutoNumbers and relationship reads.
#[test]
fn the_sqlite_driver_reports_its_writable_capabilities() {
    let scratch = writable_database();
    let mut port = SqlitePort::new();
    port.open(&scratch.0, None).expect("open the database");
    assert_eq!(port.driver_id(), DriverId::new("sqlite"));
    let caps = port.capabilities();
    assert!(caps.read_tables);
    assert!(caps.write_rows);
    assert!(caps.create_table);
    assert!(caps.drop_table);
    assert!(caps.create_database);
    assert!(
        caps.alter_table,
        "ADD COLUMN / RENAME COLUMN run natively (phase 108, 108.1)"
    );
    assert!(caps.rename_table, "native ALTER TABLE RENAME");
    assert!(caps.atomic_batch, "batches apply in one transaction (H61)");
    assert!(caps.save_as, "an unencrypted separate copy is available");
    assert!(!caps.passwords, "SQLite has no database password");
    assert_eq!(caps.autonumber, Support::Yes);
    assert_eq!(caps.relationships, Support::Yes);
    assert_eq!(caps.native_queries, Support::No);
    assert_eq!(caps.macros, Support::No);
    assert_eq!(caps.vba, Support::No);
    // Triggers are exposed as a read-only inventory (phase 73, M90).
    assert_eq!(caps.triggers, Support::ReadOnly);
    assert_eq!(caps.stored_procedures, Support::No);
}

/// A read-only file opens fine and disables exactly the write
/// capabilities.
#[test]
fn a_read_only_sqlite_file_reports_read_only_capabilities() {
    let scratch = writable_database();
    let mut perms = std::fs::metadata(&scratch.0)
        .expect("metadata")
        .permissions();
    perms.set_readonly(true);
    std::fs::set_permissions(&scratch.0, perms).expect("mark read-only");

    let mut port = SqlitePort::new();
    port.open(&scratch.0, None).expect("open read-only");
    let caps = port.capabilities();
    assert!(caps.read_tables);
    assert!(caps.create_database, "creation is session-independent");
    assert!(caps.save_as, "a separate copy remains available");
    assert!(!caps.write_rows);
    assert!(!caps.create_table);
    assert!(!caps.drop_table);
    assert!(!caps.rename_table);
    assert!(!caps.atomic_batch);
    assert_eq!(caps.relationships, Support::ReadOnly);
    assert!(
        !caps.alter_table,
        "the alter capability rides the write session state (108.1)"
    );

    // The declared read-only state is a contract on the calls, too.
    let error = port
        .insert_row(
            "notes",
            &[FieldValue::Null, FieldValue::Text("x".to_owned())],
        )
        .expect_err("insert is refused on a read-only file");
    assert!(matches!(error, PortError::Unsupported { .. }), "{error:?}");
    let error = port
        .read_rows("notes", RowRange { start: 0, len: 10 })
        .expect("reads still work");
    assert_eq!(error.len(), 1);

    let before = std::fs::read(&scratch.0).expect("read the source");
    let encrypted = scratch_path("encrypted.sqlite");
    let error = port
        .save_as(&encrypted, Some("secret"))
        .expect_err("SQLite copies cannot be password-protected");
    assert!(matches!(error, PortError::Unsupported { .. }), "{error:?}");
    assert!(!encrypted.exists());

    let copy = scratch_path("copy.sqlite");
    let _ = std::fs::remove_file(&copy);
    port.save_as(&copy, None)
        .expect("save an unencrypted separate copy");
    assert_eq!(
        before,
        std::fs::read(&scratch.0).expect("re-read the source"),
        "save-as leaves the read-only source byte-identical"
    );
    let mut saved = SqlitePort::new();
    saved.open(&copy, None).expect("open the saved copy");
    assert!(saved.capabilities().write_rows);
    saved
        .insert_row(
            "notes",
            &[FieldValue::Null, FieldValue::Text("copy".to_owned())],
        )
        .expect("the separate copy is writable");
    saved.close();
    let _ = std::fs::remove_file(copy);

    let mut perms = std::fs::metadata(&scratch.0)
        .expect("metadata")
        .permissions();
    // Scratch cleanup needs a deletable file; restoring writability on a
    // throwaway temp file is exactly the intended effect here.
    #[allow(clippy::permissions_set_readonly_false)]
    perms.set_readonly(false);
    std::fs::set_permissions(&scratch.0, perms).expect("restore writable for cleanup");
}

/// Reported gaps answer precisely on the matching calls: a drop (the
/// one alter change the dialect cannot answer in DataCraft) refuses,
/// no native queries, no macros, no VBA.
#[test]
fn sqlite_capability_gaps_answer_precisely() {
    let scratch = writable_database();
    let mut port = SqlitePort::new();
    port.open(&scratch.0, None).expect("open the database");

    let error = port
        .alter_table(
            "notes",
            SchemaChange::DropField {
                field: "body".to_owned(),
            },
        )
        .expect_err("a drop is the alter gap on SQLite");
    assert!(matches!(error, PortError::Unsupported { .. }), "{error:?}");
    assert!(error.to_string().contains("drop"), "{error:?}");

    assert!(
        port.native_queries().expect("default").is_empty(),
        "no native-query inventory"
    );
    assert!(port.macros().expect("default").is_empty(), "no macros");
    assert!(port.vba_project().expect("default").is_none(), "no VBA");
}

/// A reported `Yes` is honoured: file creation works through the
/// reported capability.
#[test]
fn sqlite_create_database_capability_is_honoured() {
    let mut port = SqlitePort::new();
    assert!(port.capabilities().create_database);
    let path = scratch_path("created.sqlite");
    let _ = std::fs::remove_file(&path);
    port.create_database(&path, datacraft_core::port::DatabaseFormat::Sqlite)
        .expect("create the SQLite file");
    assert!(path.exists());
    let _ = std::fs::remove_file(&path);
}
