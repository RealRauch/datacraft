//! The CSV driver's size-budget contracts (step 157.2, item L94): a
//! source above the budget refuses at open with the one locatable
//! reason (file, size, limit) before any byte is materialized, and a
//! source below the budget opens exactly as before.

use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use datacraft_core::port::*;
use datacraft_csv::CsvPort;

fn scratch_path(stem: &str) -> PathBuf {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    std::env::temp_dir().join(format!(
        "datacraft-csv-budget-{}-{n}-{stem}",
        std::process::id()
    ))
}

struct Scratch(PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn csv_database() -> Scratch {
    let dir = scratch_path("data");
    std::fs::create_dir_all(&dir).expect("create the directory");
    std::fs::write(
        dir.join("people.csv"),
        "name,city\nada,london\ngrace,berlin\n",
    )
    .expect("write the csv file");
    Scratch(dir)
}

/// A source above the (here: injected) budget refuses the open with the
/// budget reason - file, size and limit - instead of materializing it.
#[test]
fn a_source_above_the_budget_refuses_the_open_with_the_budget_reason() {
    let scratch = csv_database();
    let file = scratch.0.join("people.csv");
    let size = std::fs::metadata(&file).expect("metadata").len();
    let mut port = CsvPort::new().with_budget(16);
    let error = port
        .open(&scratch.0, None)
        .expect_err("the oversized source refuses");
    let text = error.to_string();
    assert!(
        text.contains("people.csv"),
        "the reason names the file: {text}"
    );
    assert!(
        text.contains(&size.to_string()),
        "the reason names the size: {text}"
    );
    assert!(text.contains("16"), "the reason names the limit: {text}");
}

/// A source below the budget behaves byte-identically to before (L94):
/// the catalog lists the table and the rows read.
#[test]
fn a_source_below_the_budget_opens_unchanged() {
    let scratch = csv_database();
    let mut port = CsvPort::new().with_budget(4096);
    port.open(&scratch.0, None).expect("open the directory");
    assert_eq!(port.tables().len(), 1, "the catalog lists the table");
    let rows = port
        .read_rows(
            "people",
            RowRange {
                start: 0,
                len: usize::MAX,
            },
        )
        .expect("read");
    assert_eq!(rows.len(), 2, "both data rows read");
}

/// The default budget is the documented core constant (L94).
#[test]
fn the_default_budget_is_the_core_constant() {
    assert_eq!(
        CsvPort::new().source_budget(),
        datacraft_core::budget::SOURCE_BUDGET_BYTES,
    );
}
