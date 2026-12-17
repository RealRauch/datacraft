//! The datasheet's bounded row window (phase 101, step 101.5; item M132).
//!
//! A large table is not read up front: the port's row count sizes the
//! virtual list, and only the windows around the visible rows are loaded
//! (each `WINDOW_ROWS` long). Filters, sorts, find/replace and staged
//! edits need the whole table, so they upgrade the tab through
//! `App::load_all_rows` — a documented boundary, not a silent fallback.

use std::collections::HashMap;

use datacraft_core::ids::TabId;

use crate::app::App;

pub use datacraft_core::row_window::{RowWindow, WINDOW_ROWS, WINDOW_THRESHOLD};

impl App {
    /// The tab's window cache, when it runs windowed.
    pub fn row_window(&self, tab_id: TabId) -> Option<&RowWindow> {
        self.datasheet.row_windows.get(&tab_id)
    }

    /// How many windows the tab currently holds (test seam and honest
    /// diagnostics).
    pub fn loaded_row_windows(&self, tab_id: TabId) -> Option<usize> {
        self.datasheet
            .row_windows
            .get(&tab_id)
            .map(|window| window.loaded.len())
    }

    /// Starts windowed mode for a table above the threshold: the row count
    /// sizes the list, the first window carries the top rows.
    pub(crate) fn start_row_windowing(&mut self, tab_id: TabId, table: &str) -> bool {
        let Ok(total) = self.core.row_count(table) else {
            return false;
        };
        if total <= WINDOW_THRESHOLD {
            return false;
        }
        let mut window = RowWindow {
            total,
            ..RowWindow::default()
        };
        match self.core.read_row_window(table, 0, WINDOW_ROWS) {
            Ok(rows) => {
                window.loaded.insert(0, rows);
            }
            Err(_) => return false,
        }
        self.datasheet.row_windows.insert(tab_id, window);
        self.datasheet.rows.remove(&tab_id);
        true
    }

    /// Loads the windows covering `first..=last` (and the one after), so a
    /// scroll paints without a second frame of placeholders.
    pub(crate) fn ensure_row_windows(
        &mut self,
        tab_id: TabId,
        table: &str,
        first: usize,
        last: usize,
    ) {
        let Some(window) = self.datasheet.row_windows.get(&tab_id) else {
            return;
        };
        let total = window.total;
        if total == 0 {
            return;
        }
        let last = last.min(total - 1);
        let first_window = RowWindow::window_of(first.min(last));
        let last_window = RowWindow::window_of(last);
        for index in first_window..=last_window.min(total / WINDOW_ROWS) {
            if self
                .datasheet
                .row_windows
                .get(&tab_id)
                .is_some_and(|window| window.loaded.contains_key(&index))
            {
                continue;
            }
            let start = index * WINDOW_ROWS;
            let rows = match self.core.read_row_window(table, start, WINDOW_ROWS) {
                Ok(rows) => rows,
                Err(_) => return,
            };
            if let Some(window) = self.datasheet.row_windows.get_mut(&tab_id) {
                window.loaded.insert(index, rows);
            }
        }
    }

    /// Drops the window cache and assembles the whole table from bounded
    /// windows — the documented upgrade for filters, sorts, find/replace
    /// and staged edits (phase 158, M185: no `0..usize::MAX` read).
    pub(crate) fn load_all_rows(&mut self, tab_id: TabId, table: &str) {
        if self.datasheet.row_windows.remove(&tab_id).is_none() {
            return;
        }
        let mut rows = Vec::new();
        let mut start = 0usize;
        loop {
            let window = match self.core.read_row_window(table, start, WINDOW_ROWS) {
                Ok(window) => window,
                Err(_) => return,
            };
            if window.is_empty() {
                break;
            }
            let count = window.len();
            rows.extend(window);
            start = start.saturating_add(count);
            if count < WINDOW_ROWS {
                break;
            }
        }
        self.datasheet.rows.insert(tab_id, rows);
    }
}

/// The `HashMap` type the cache uses (exported for the state field).
pub(crate) type RowWindows = HashMap<TabId, RowWindow>;
