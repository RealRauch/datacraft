//! Port row windows for the core's whole-table readers (phase 158, step
//! 158.2; item M185).
//!
//! Every whole-table reader (shadow SQL, QBE, distinct values, export,
//! file-owned views, the UI's explicit upgrade) pulls bounded windows
//! through the existing `RowRange` seam instead of asking the port for
//! `0..usize::MAX` in one call.

use datacraft_query::window_source::WindowRows;

use crate::core::Core;
use crate::schema::FieldValue;

/// Windowed row access over the core's open port; an optional narrowed
/// row set (physical index probe) is served from memory in windows.
pub(crate) struct PortWindows<'a> {
    core: &'a Core,
    table: String,
    narrowed: Option<Vec<Vec<FieldValue>>>,
}

impl<'a> PortWindows<'a> {
    pub(crate) fn new(core: &'a Core, table: impl Into<String>) -> Self {
        Self {
            core,
            table: table.into(),
            narrowed: None,
        }
    }

    #[allow(dead_code)]
    pub(crate) fn narrowed(
        core: &'a Core,
        table: impl Into<String>,
        rows: Vec<Vec<FieldValue>>,
    ) -> Self {
        Self {
            core,
            table: table.into(),
            narrowed: Some(rows),
        }
    }
}

impl WindowRows for PortWindows<'_> {
    fn read_window(&self, start: usize, len: usize) -> Result<Vec<Vec<FieldValue>>, String> {
        if let Some(rows) = &self.narrowed {
            if start >= rows.len() {
                return Ok(Vec::new());
            }
            let end = start.saturating_add(len).min(rows.len());
            return Ok(rows[start..end].to_vec());
        }
        self.core
            .port
            .read_rows(
                &self.table,
                crate::port::RowRange {
                    start,
                    len: len.max(1),
                },
            )
            .map_err(|error| error.to_string())
    }
}
