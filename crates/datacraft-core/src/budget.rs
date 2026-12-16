//! The source-size budget (step 157.2, item L94): the CSV and XLSX
//! drivers materialize their whole source at open — the row contract
//! reads `RowRange` over the fully parsed set (ADR-7) — so a source
//! above the budget refuses with a locatable reason before the read
//! instead of aborting on allocation failure. Below the budget the read
//! path is untouched (byte-identical behaviour).

use crate::port::PortError;

/// The largest source the materializing drivers (CSV directory, Excel
/// workbook) load fully at open, in bytes. The parsed image runs 2–4x
/// the file size (decoded text plus per-cell strings), so half a
/// gigabyte of source means roughly 1–2 GiB of working set — the honest
/// ceiling for a desktop shell. Larger sources answer the refusal
/// precisely; converting them to a Jet/SQLite database keeps them
/// readable through the windowed row path.
pub const SOURCE_BUDGET_BYTES: u64 = 512 * 1024 * 1024;

/// The one budget refusal (L94): names the file, its size and the
/// limit — the same string the bus, the UI, the CLI and MCP render.
pub fn budget_error(source: &str, size: u64, limit: u64) -> PortError {
    PortError::OpenFailed {
        detail: format!(
            "{source}: the source is {size} bytes, above the {limit} byte budget \
             for fully materialized sources - split the file or convert it to a \
             Jet/SQLite database first"
        ),
    }
}

/// The preflight: `Ok(())` at or below the limit, the precise refusal
/// above it. The drivers call this with their budget (the documented
/// constant by default) before they read a byte.
pub fn check_source_budget(source: &str, size: u64, limit: u64) -> Result<(), PortError> {
    if size > limit {
        return Err(budget_error(source, size, limit));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn at_or_below_the_limit_passes() {
        assert!(check_source_budget("a.csv", 0, 16).is_ok());
        assert!(check_source_budget("a.csv", 16, 16).is_ok());
    }

    #[test]
    fn above_the_limit_refuses_naming_file_size_and_limit() {
        let error =
            check_source_budget("C:/data/huge.csv", 4096, 1024).expect_err("oversized refuses");
        let text = error.to_string();
        assert!(text.contains("C:/data/huge.csv"));
        assert!(text.contains("4096"));
        assert!(text.contains("1024"));
    }

    #[test]
    fn the_default_is_the_documented_half_gigabyte() {
        assert_eq!(SOURCE_BUDGET_BYTES, 512 * 1024 * 1024);
    }
}
