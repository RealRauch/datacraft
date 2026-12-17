//! Datasheet presentation state (steps 11.7 and 21.4).
//!
//! Row/result caches, the new-record buffer and the per-session column
//! widths belong to `App` but stay out of the shell plumbing: this module
//! only exposes the getters/setters the datasheet, the SQL window and the
//! report preview read.

use datacraft_core::ids::TabId;
use datacraft_core::query_engine::QueryResult;
use datacraft_core::schema::FieldValue;

use super::App;

impl App {
    /// Row data of one table tab (cached; `None` until loaded).
    pub fn rows_for(&self, tab_id: TabId) -> Option<&Vec<Vec<FieldValue>>> {
        self.datasheet.rows.get(&tab_id)
    }

    /// Query result of one query tab (cached; `None` until run).
    pub fn results_for(&self, tab_id: TabId) -> Option<&QueryResult> {
        self.datasheet.results.get(&tab_id)
    }

    /// One row's image (step 87.1, item M103): the staged edit-buffer
    /// image when the slot carries a pending row, the cache row
    /// otherwise. Owned by value, so follow dispatch borrows the app
    /// mutably afterwards.
    pub(crate) fn row_image(&self, tab_id: TabId, slot: usize) -> Option<Vec<FieldValue>> {
        self.staged_rows(tab_id)
            .and_then(|buffer| buffer.row_image(slot).map(|image| image.to_vec()))
            .or_else(|| {
                self.rows_for(tab_id)
                    .and_then(|rows| rows.get(slot).cloned())
            })
    }

    /// The localized load failure of one tab's presentation cache, if the
    /// last load attempt failed (step 39.4, item M31 — the reason renders
    /// in place of the endless loading state and clears on the next
    /// successful pass).
    pub(crate) fn load_error(&self, tab_id: TabId) -> Option<&str> {
        self.datasheet.load_errors.get(&tab_id).map(String::as_str)
    }

    /// Current record cursor of a table/query tab (defaults to the first).
    pub fn record_cursor(&self, tab_id: TabId) -> usize {
        self.datasheet
            .record_cursor
            .get(&tab_id)
            .copied()
            .unwrap_or(0)
    }

    /// Moves the record cursor of a table/query tab, clamped to `len`.
    pub fn set_record_cursor(&mut self, tab_id: TabId, row: usize, len: usize) {
        let clamped = len.saturating_sub(1).min(row);
        self.datasheet.record_cursor.insert(tab_id, clamped);
    }

    /// The datasheet selection of a tab (step 86.1, item M101), clamped
    /// against the currently loaded bounds — the survival rule (scroll
    /// keeps it untouched, a sort/filter change shrinks it into the new
    /// row set) applies at read time. Tabs without a selection start on
    /// the first cell.
    pub fn selection(
        &self,
        tab_id: TabId,
        rows: usize,
        cols: usize,
    ) -> datacraft_core::selection::Selection {
        self.datasheet
            .selections
            .get(&tab_id)
            .copied()
            .unwrap_or_else(|| datacraft_core::selection::Selection::collapse(0, 0))
            .clamped(rows, cols)
    }

    /// Stores the datasheet selection of a tab.
    pub fn set_selection(
        &mut self,
        tab_id: TabId,
        selection: datacraft_core::selection::Selection,
    ) {
        self.datasheet.selections.insert(tab_id, selection);
    }

    /// Swaps the clipboard port (the headless suite injects a scripted
    /// one; step 86.2, item M101).
    pub fn with_clipboard(mut self, clipboard: Box<dyn crate::clipboard::ClipboardPort>) -> Self {
        self.dialogs.clipboard = clipboard;
        self
    }

    /// The clipboard's text through the port, if any.
    pub fn clipboard_text(&self) -> Option<String> {
        self.dialogs.clipboard.get_text()
    }

    /// Writes text to the clipboard through the port; a failure reports
    /// precisely (the copy is lost otherwise, step 86.2, item M101).
    pub fn set_clipboard_text(&mut self, text: String) {
        if !self.dialogs.clipboard.set_text(text) {
            self.record_error("the clipboard is unavailable — the copy was not written".to_owned());
        }
    }

    /// The open cell value viewer of a tab (step 86.4, item M102): the
    /// displayed (row, col) the zoom window addresses, if any.
    pub fn value_viewer(&self, tab_id: TabId) -> Option<(usize, usize)> {
        self.tools.value_viewer.get(&tab_id).copied()
    }

    /// Opens the cell value viewer on one cell.
    pub fn open_value_viewer(&mut self, tab_id: TabId, row: usize, col: usize) {
        self.tools.value_viewer.insert(tab_id, (row, col));
        self.tools.value_editor.remove(&tab_id);
    }

    /// Closes the tab's cell value viewer.
    pub fn close_value_viewer(&mut self, tab_id: TabId) {
        self.tools.value_viewer.remove(&tab_id);
        self.tools.value_editor.remove(&tab_id);
    }

    /// The value viewer's multiline editor draft (step 86.4, item M102),
    /// seeded from the cell on open.
    pub fn value_editor_draft(&self, tab_id: TabId) -> Option<String> {
        self.tools.value_editor.get(&tab_id).cloned()
    }

    /// Stores the value viewer's multiline editor draft.
    pub fn set_value_editor_draft(&mut self, tab_id: TabId, text: String) {
        self.tools.value_editor.insert(tab_id, text);
    }

    /// One cell's current value: the staged image when the buffer row
    /// exists, the cache row otherwise (step 86.4, item M102 — the zoom
    /// window reads the real value, not the grid's display label).
    pub fn cell_value(&self, tab_id: TabId, slot: usize, col: usize) -> Option<&FieldValue> {
        self.staged_rows(tab_id)
            .and_then(|buffer| buffer.row_image(slot))
            .and_then(|values| values.get(col))
            .or_else(|| {
                self.datasheet
                    .rows
                    .get(&tab_id)
                    .and_then(|rows| rows.get(slot))
                    .and_then(|values| values.get(col))
            })
    }

    /// Buffered cells of a datasheet's new-record row, padded to the
    /// table's column count (step 11.7).
    pub fn new_row_cells(&self, tab_id: TabId, columns: usize) -> Vec<String> {
        let mut cells = self
            .datasheet
            .new_row
            .get(&tab_id)
            .cloned()
            .unwrap_or_default();
        cells.resize(columns, String::new());
        cells
    }

    /// Stores the edited new-record cells of a datasheet tab.
    pub fn set_new_row_cells(&mut self, tab_id: TabId, cells: Vec<String>) {
        self.datasheet.new_row.insert(tab_id, cells);
    }

    /// Clears the buffered new-record cells of a datasheet tab (after a
    /// successful insert).
    pub fn clear_new_row(&mut self, tab_id: TabId) {
        self.datasheet.new_row.remove(&tab_id);
    }

    /// The armed in-place cell editor of a datasheet tab: (row, col) and
    /// the editable buffer, or `None` while no cell is being edited (step
    /// 40.4, L23).
    pub fn cell_edit_parts(&mut self, tab_id: TabId) -> Option<(usize, usize, &mut String)> {
        let (row, col, buffer) = self.datasheet.cell_edit.get_mut(&tab_id)?;
        Some((*row, *col, buffer))
    }

    /// Arms the in-place editor on one cell with the given buffer.
    pub fn arm_cell_edit(&mut self, tab_id: TabId, row: usize, col: usize, buffer: String) {
        self.datasheet.cell_edit.insert(tab_id, (row, col, buffer));
    }

    /// Closes the in-place editor of a datasheet tab (commit or cancel).
    pub fn close_cell_edit(&mut self, tab_id: TabId) {
        self.datasheet.cell_edit.remove(&tab_id);
    }

    /// Effective column widths of a datasheet tab: the session's resized
    /// widths padded/truncated to the current column count (step 21.4).
    pub fn column_widths(&self, tab_id: TabId, columns: usize) -> Vec<f32> {
        let stored = self
            .datasheet
            .column_widths
            .get(&tab_id)
            .map(Vec::as_slice)
            .unwrap_or(&[]);
        datacraft_core::grid::effective_widths(
            stored,
            columns,
            datacraft_core::grid::DEFAULT_COLUMN_WIDTH,
        )
    }

    /// Stores the session widths of a datasheet tab after a resize.
    pub fn set_column_widths(&mut self, tab_id: TabId, widths: Vec<f32>) {
        self.datasheet.column_widths.insert(tab_id, widths);
    }

    /// Frozen leading columns of a datasheet tab (defaults to none; step
    /// 40.2, item M39).
    pub fn frozen_columns(&self, tab_id: TabId) -> usize {
        self.datasheet
            .frozen_columns
            .get(&tab_id)
            .copied()
            .unwrap_or(0)
    }

    /// Sets the frozen leading columns of a datasheet tab (0 = unfreeze).
    pub fn set_frozen_columns(&mut self, tab_id: TabId, count: usize) {
        self.datasheet.frozen_columns.insert(tab_id, count);
    }

    /// Effective column widths of the SQL window's result grid.
    pub fn sql_column_widths(&self, columns: usize) -> Vec<f32> {
        datacraft_core::grid::effective_widths(
            &self.tools.sql_column_widths,
            columns,
            datacraft_core::grid::DEFAULT_COLUMN_WIDTH,
        )
    }

    /// Stores the SQL window's result grid widths after a resize.
    pub fn set_sql_column_widths(&mut self, widths: Vec<f32>) {
        self.tools.sql_column_widths = widths;
    }

    /// The SQL window's result-grid selection (step 86.1, item M101),
    /// clamped against the current bounds — the survival rule at read
    /// time.
    pub fn sql_selection(&self, rows: usize, cols: usize) -> datacraft_core::selection::Selection {
        self.tools.sql_selection.clamped(rows, cols)
    }

    /// Stores the SQL window's result-grid selection.
    pub fn set_sql_selection(&mut self, selection: datacraft_core::selection::Selection) {
        self.tools.sql_selection = selection;
    }

    /// The open filter dialog of a tab (step 45.1, M55): the column
    /// whose criteria editor the window shows, if any.
    pub fn filter_dialog(&self, tab_id: TabId) -> Option<usize> {
        self.datasheet.filter_dialog.get(&tab_id).copied()
    }

    /// Opens the filter dialog for one column.
    pub fn open_filter_dialog(&mut self, tab_id: TabId, column: usize) {
        self.datasheet.filter_dialog.insert(tab_id, column);
    }

    /// Closes a tab's filter dialog.
    pub fn close_filter_dialog(&mut self, tab_id: TabId) {
        self.datasheet.filter_dialog.remove(&tab_id);
    }

    /// Buffered filter criteria of a datasheet header menu, keyed by
    /// tab and column index (step 44.5, M54): menus are immediate-mode,
    /// so the typed draft persists on the app between frames.
    pub fn filter_draft(&self, tab_id: TabId, column: usize) -> String {
        self.datasheet
            .filter_drafts
            .get(&(tab_id, column))
            .cloned()
            .unwrap_or_default()
    }

    /// Stores the buffered filter criteria of one datasheet column.
    pub fn set_filter_draft(&mut self, tab_id: TabId, column: usize, criteria: String) {
        self.datasheet
            .filter_drafts
            .insert((tab_id, column), criteria);
    }

    /// Typed, unconfirmed inline filter-row text of one field (phase 162,
    /// item M189); `None` seeds the row from the live column filter.
    pub(crate) fn filter_row_draft(&self, tab_id: TabId, field: &str) -> Option<String> {
        self.datasheet
            .filter_row_drafts
            .get(&(tab_id, field.to_owned()))
            .cloned()
    }

    /// Stores one inline filter-row draft.
    pub(crate) fn set_filter_row_draft(&mut self, tab_id: TabId, field: &str, text: String) {
        self.datasheet
            .filter_row_drafts
            .insert((tab_id, field.to_owned()), text);
    }

    /// Clears one inline filter-row draft (after confirmation or when the
    /// input matches the live filter again).
    pub(crate) fn clear_filter_row_draft(&mut self, tab_id: TabId, field: &str) {
        self.datasheet
            .filter_row_drafts
            .remove(&(tab_id, field.to_owned()));
    }

    /// Buffered new-field name of a design tab (step 24.3, M9).
    pub fn design_new_field(&self, tab_id: TabId) -> String {
        self.designer
            .design_new_field
            .get(&tab_id)
            .cloned()
            .unwrap_or_default()
    }

    /// Stores the buffered new-field name of a design tab.
    pub fn set_design_new_field(&mut self, tab_id: TabId, name: String) {
        self.designer.design_new_field.insert(tab_id, name);
    }

    /// Buffered rename text of a design tab (step 24.3, M9).
    pub fn design_rename(&self, tab_id: TabId) -> String {
        self.designer
            .design_rename
            .get(&tab_id)
            .cloned()
            .unwrap_or_default()
    }

    /// Stores the buffered rename text of a design tab.
    pub fn set_design_rename(&mut self, tab_id: TabId, name: String) {
        self.designer.design_rename.insert(tab_id, name);
    }

    /// Selected kind of the next new field (M151); short text by default.
    pub fn design_new_kind(&self, tab_id: TabId) -> datacraft_core::schema::FieldKind {
        self.designer
            .design_new_kind
            .get(&tab_id)
            .cloned()
            .unwrap_or(datacraft_core::schema::FieldKind::Text { max_len: 50 })
    }

    /// Stores the selected kind of the next new field.
    pub fn set_design_new_kind(&mut self, tab_id: TabId, kind: datacraft_core::schema::FieldKind) {
        self.designer.design_new_kind.insert(tab_id, kind);
    }

    /// The property sheet's draft of one field (M151): seeds from the
    /// field and re-seeds when the selection changes.
    pub fn design_field_draft(
        &mut self,
        tab_id: TabId,
        field: &datacraft_core::snapshot::FieldSnapshot,
    ) -> crate::design::FieldPropertyDraft {
        let entry = self
            .designer
            .design_field_drafts
            .entry(tab_id)
            .or_insert_with(|| crate::design::FieldPropertyDraft::from_field(field));
        if entry.field != field.name {
            *entry = crate::design::FieldPropertyDraft::from_field(field);
        }
        entry.clone()
    }

    /// Buffers one property-sheet edit.
    pub fn set_design_field_draft(
        &mut self,
        tab_id: TabId,
        draft: crate::design::FieldPropertyDraft,
    ) {
        self.designer.design_field_drafts.insert(tab_id, draft);
    }

    /// Drops the draft after a successful apply, so the next frame seeds
    /// from the new definition.
    pub fn clear_design_field_draft(&mut self, tab_id: TabId) {
        self.designer.design_field_drafts.remove(&tab_id);
    }

    /// Relationship-canvas positions of one database path (phase 128).
    pub fn relationship_positions(
        &self,
        key: &str,
    ) -> std::collections::BTreeMap<String, (f32, f32)> {
        self.shell
            .settings
            .relationship_positions
            .get(key)
            .cloned()
            .unwrap_or_default()
    }

    /// Replaces one database's relationship-canvas positions.
    pub fn set_relationship_positions(
        &mut self,
        key: String,
        positions: std::collections::BTreeMap<String, (f32, f32)>,
    ) {
        self.shell
            .settings
            .relationship_positions
            .insert(key, positions);
    }

    /// The relationship-canvas zoom, clamped to the supported range.
    pub fn relationship_zoom(&self) -> f32 {
        self.designer.relationship_zoom
    }

    /// Sets the relationship-canvas zoom.
    pub fn set_relationship_zoom(&mut self, zoom: f32) {
        self.designer.relationship_zoom = zoom.clamp(0.5, 2.0);
    }

    /// The table selected on the relationship canvas.
    pub fn relationship_selected(&self) -> Option<&str> {
        self.designer.relationship_selected.as_deref()
    }

    /// Selects a table on the relationship canvas.
    pub fn set_relationship_selected(&mut self, table: Option<String>) {
        self.designer.relationship_selected = table;
    }
}
