//! The source-size budget contracts (step 157.2, item L94): one
//! documented core constant, one locatable refusal that names the file,
//! its size and the limit — the same string the bus, the UI, the CLI and
//! MCP render.

use datacraft_core::budget::{SOURCE_BUDGET_BYTES, budget_error, check_source_budget};

#[test]
fn the_budget_is_the_documented_half_gigabyte() {
    assert_eq!(
        SOURCE_BUDGET_BYTES,
        512 * 1024 * 1024,
        "the ceiling follows the documented 2-4x materialization multiplier"
    );
}

#[test]
fn a_source_at_or_below_the_budget_passes_the_preflight() {
    assert!(check_source_budget("shop.csv", 0, 1024).is_ok());
    assert!(check_source_budget("shop.csv", 1024, 1024).is_ok());
}

#[test]
fn a_source_above_the_budget_refuses_with_the_locatable_reason() {
    let error = check_source_budget("C:/data/huge.csv", 4096, 1024)
        .expect_err("the oversized source refuses");
    let text = error.to_string();
    assert!(
        text.contains("C:/data/huge.csv"),
        "the reason names the file: {text}"
    );
    assert!(text.contains("4096"), "the reason names the size: {text}");
    assert!(text.contains("1024"), "the reason names the limit: {text}");
    assert!(
        matches!(error, datacraft_core::port::PortError::OpenFailed { .. }),
        "the refusal is an open failure: {error:?}"
    );
}

#[test]
fn the_default_budget_builds_the_same_reason() {
    let error = budget_error("huge.csv", SOURCE_BUDGET_BYTES + 1, SOURCE_BUDGET_BYTES);
    let text = error.to_string();
    assert!(
        text.contains("huge.csv") && text.contains("budget"),
        "{text}"
    );
}
