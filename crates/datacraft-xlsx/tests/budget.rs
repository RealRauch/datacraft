//! The Excel driver's size-budget contracts (step 157.2, item L94): a
//! workbook above the budget refuses at open with the one locatable
//! reason (file, size, limit) before calamine materializes it, and a
//! workbook below the budget opens exactly as before. The pinned
//! fixtures stay read-only.

use std::path::{Path, PathBuf};

use datacraft_core::port::*;
use datacraft_xlsx::ExcelPort;

fn fixture(extension: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("fixtures")
        .join(format!("excelFixture.{extension}"))
}

/// A workbook above the (here: injected) budget refuses the open with
/// the budget reason - file, size and limit.
#[test]
fn a_workbook_above_the_budget_refuses_the_open_with_the_budget_reason() {
    let path = fixture("xlsx");
    let size = std::fs::metadata(&path).expect("metadata").len();
    let mut port = ExcelPort::new().with_budget(16);
    let error = port
        .open(&path, None)
        .expect_err("the oversized workbook refuses");
    let text = error.to_string();
    assert!(
        text.contains("excelFixture.xlsx"),
        "the reason names the file: {text}"
    );
    assert!(
        text.contains(&size.to_string()),
        "the reason names the size: {text}"
    );
    assert!(text.contains("16"), "the reason names the limit: {text}");
}

/// A workbook below the budget behaves byte-identically to before (L94).
#[test]
fn a_workbook_below_the_budget_opens_unchanged() {
    let mut port = ExcelPort::new().with_budget(u64::MAX);
    port.open(&fixture("xlsx"), None)
        .expect("open the workbook");
    assert_eq!(port.tables().len(), 2, "the sheets stay the catalog");
}

/// The default budget is the documented core constant (L94).
#[test]
fn the_default_budget_is_the_core_constant() {
    assert_eq!(
        ExcelPort::new().source_budget(),
        datacraft_core::budget::SOURCE_BUDGET_BYTES,
    );
}
