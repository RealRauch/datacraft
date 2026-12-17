//! Windowed row source seam (phase 158, step 158.1; item M185).
//!
//! Whole-table readers no longer ask the port for `0..usize::MAX` in one
//! call: they pull the source one bounded window at a time through the
//! existing `RowRange` reads (`WINDOW_ROWS`, 200 rows). The no-rusqlite
//! types live here so the default-feature build carries the seam too.

use datacraft_types::FieldValue;

/// Rows requested per window (mirrors `datacraft_core::row_window`).
pub const WINDOW_ROWS: usize = 200;

/// A read-only source that answers bounded row windows.
pub trait WindowRows {
    /// Reads up to `len` rows starting at `start`; a start at or past the
    /// end answers an empty window.
    fn read_window(&self, start: usize, len: usize) -> Result<Vec<Vec<FieldValue>>, String>;
}

/// Adapter for callers that already hold the complete rows (tests and the
/// small in-memory sources).
pub struct SliceRows<'a>(pub &'a [Vec<FieldValue>]);

impl WindowRows for SliceRows<'_> {
    fn read_window(&self, start: usize, len: usize) -> Result<Vec<Vec<FieldValue>>, String> {
        if start >= self.0.len() {
            return Ok(Vec::new());
        }
        let end = start.saturating_add(len).min(self.0.len());
        Ok(self.0[start..end].to_vec())
    }
}

/// Streams every window of `source` to `visit` in order, stopping at the
/// first empty/short window. `visit` receives the window's first row index.
pub fn for_each_window(
    source: &dyn WindowRows,
    mut visit: impl FnMut(usize, Vec<Vec<FieldValue>>) -> Result<(), String>,
) -> Result<(), String> {
    let mut start = 0usize;
    loop {
        let rows = source.read_window(start, WINDOW_ROWS)?;
        if rows.is_empty() {
            return Ok(());
        }
        let count = rows.len();
        visit(start, rows)?;
        start = start.saturating_add(count);
        if count < WINDOW_ROWS {
            return Ok(());
        }
    }
}
