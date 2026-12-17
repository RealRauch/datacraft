//! Phase 158 (M185): the shadow SQL temp database is removed on success,
//! on a failed statement and on a failed source read.

use datacraft_core::command::Command;
use datacraft_core::core::Core;
use datacraft_core::port::MockPort;
use datacraft_core::schema::{FieldDef, FieldKind, FieldValue, NumericKind, TableDef};

fn shadow_files() -> Vec<std::path::PathBuf> {
    let prefix = format!("datacraft-shadow-{}-", std::process::id());
    std::fs::read_dir(std::env::temp_dir())
        .map(|entries| {
            entries
                .filter_map(Result::ok)
                .map(|entry| entry.path())
                .filter(|path| {
                    path.file_name()
                        .and_then(|name| name.to_str())
                        .is_some_and(|name| name.starts_with(&prefix))
                })
                .collect()
        })
        .unwrap_or_default()
}

fn core_with_table() -> Core {
    let table = TableDef::new(
        "People",
        vec![FieldDef::new(
            "id",
            FieldKind::Number(NumericKind::LongInteger),
        )],
    );
    let mut port = MockPort::with_tables(vec![table]);
    port.with_row_data("People", vec![vec![FieldValue::Integer(1)]]);
    let mut core = Core::new(Box::new(port));
    core.dispatch(Command::OpenDatabase {
        path: "shop.mdb".into(),
        password: None,
        source: None,
    });
    core
}

#[test]
fn the_shadow_temp_database_is_removed_on_every_outcome() {
    let core = core_with_table();
    let result = core
        .run_sql("SELECT COUNT(*) AS n FROM People")
        .expect("the select runs");
    assert_eq!(result.rows[0][0], FieldValue::Integer(1));
    assert!(
        shadow_files().is_empty(),
        "success leaks a temp file: {:?}",
        shadow_files()
    );

    let error = core
        .run_sql("SELECT FROM People")
        .expect_err("the syntax error fails");
    assert!(error.starts_with("SQL error:"), "{error}");
    assert!(
        shadow_files().is_empty(),
        "a failed statement leaks a temp file: {:?}",
        shadow_files()
    );

    let table = TableDef::new(
        "People",
        vec![FieldDef::new(
            "id",
            FieldKind::Number(NumericKind::LongInteger),
        )],
    );
    let mut port = MockPort::with_tables(vec![table]);
    port.with_read_failure("disk unavailable");
    let mut failing = Core::new(Box::new(port));
    failing.dispatch(Command::OpenDatabase {
        path: "shop.mdb".into(),
        password: None,
        source: None,
    });
    // The failing-port path is exercised through the mock's read failure.
    let _ = failing.run_sql("SELECT * FROM People");
    assert!(
        shadow_files().is_empty(),
        "a failed source read leaks a temp file: {:?}",
        shadow_files()
    );
}
