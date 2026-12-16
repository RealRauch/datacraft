//! Application shell (steps 5.1/6.2, items H17/H23; ARCHITECTURE §5/§8).
//!
//! Four regions: ribbon (top), navigation pane (left), tabbed document
//! workspace (center), status bar (bottom). All state lives in the headless
//! core; this crate only renders and dispatches. The snapshot is refreshed
//! after every dispatch — never per frame; row data is cached per tab
//! (the reader is a full-scan engine, so one read per tab is cheaper than
//! per-frame reads; true windowed reads arrive with usage-map discovery).

mod construct;

use datacraft_core::command::Command;
use datacraft_core::event::Event;
use datacraft_core::ids::TabId;
use datacraft_core::snapshot::UiStateSnapshot;

use crate::app::state::{
    DatasheetUiState, DesignerUiState, DialogUiState, ShellUiState, ToolWindowsUiState,
};

mod caches;
pub(crate) mod close_guard;
pub(crate) mod dialog_flow;
mod edit_batch;
mod editors;
pub(crate) mod filter_builder;
mod form_edit;
mod grid_state;
mod help;
mod lifecycle;
pub(crate) mod nav_history;
pub(crate) mod notices;
mod ribbon_context;
mod salvage;
mod state;

pub use nav_history::ReferencedCount;
pub use state::App;

impl App {
    /// Creates the app over the given storage backend (the binary's
    /// composition root injects the real Jet4 port, BACKLOG H21).
    /// Registers one out-of-tree import-source reader (phase 96, M127):
    /// the binary root owns the format crate, the core stays neutral.
    pub fn register_import_reader(
        &mut self,
        reader: Box<dyn datacraft_core::import::ImportReader>,
    ) {
        self.core.register_import_reader(reader);
    }

    /// Applies one command and refreshes the rendered snapshot and caches.
    pub fn dispatch(&mut self, command: Command) -> Vec<Event> {
        // A form record is written before its tab (or the database)
        // closes — Access saves the record on close (ADR-8). A failed
        // write keeps the tab open with the buffer intact.
        if !self.guard_close(&command) {
            return Vec::new();
        }
        self.invalidate_combo_cache();
        let events = self.core.dispatch(command);
        self.snapshot = self.core.inspect();
        // One bounded history feeds the status bar and the messages
        // dialog (step 68.3, item M76); messages are stored semantically
        // and rendered on demand (step 70.2, item M86): the newest entry
        // wins and follows a live language switch.
        match events.iter().find_map(|event| match event {
            Event::Failed { code, reason } => Some((*code, reason.clone())),
            _ => None,
        }) {
            Some((code, reason)) => self.shell.notices.push(
                notices::Severity::Error,
                notices::NoticeMessage::Failure { code, reason },
            ),
            None => {
                if let Some(message) = notices::notice_for(&events) {
                    self.shell.notices.push(notices::Severity::Notice, message);
                }
            }
        }
        // Password flow (step 16.2, M5) lives in `password_prompt.rs`.
        self.handle_password_events(&events);
        // The column value list (phase 101, step 101.2; item M132): the
        // event fills the window the header menu opened.
        self.capture_value_list(&events);
        // Lifecycle follow-through (step 69.3, M80; step 75.1, L41) lives
        // in `app/lifecycle.rs` (L30).
        self.follow_database_lifecycle(&events);
        self.maintain_caches(&events);
        // The pending-edit batch follows the journal events (step 85.2,
        // item H61); its state lives in `app/edit_batch.rs`.
        self.maintain_submissions(&events);
        events
    }

    /// Esc: drops the buffered new-record cells and the in-place cell
    /// editor of the active tab and closes the password prompt (step
    /// 21.8, U12; cell editor step 40.4, L23). With staged datasheet
    /// edits it discards the active record's staged changes (step 85.2,
    /// item H61) — never while a cell editor is armed, which Esc cancels
    /// first.
    pub fn cancel_edit(&mut self) {
        if let Some(tab_id) = self.snapshot.active_tab {
            self.datasheet.new_row.remove(&tab_id);
            self.datasheet.cell_edit.remove(&tab_id);
            self.discard_staged_record(tab_id);
        }
        self.dialogs.password_prompt = None;
        self.close_shortcuts_help();
    }

    /// Runs the editor's statement through the bus and caches the outcome.
    pub fn run_sql(&mut self) {
        // Dialect-aware statement (phase 98, step 98.2; M129): the plan
        // prefix only on a native source, never over an explicit EXPLAIN.
        let native = self
            .snapshot()
            .database
            .as_ref()
            .is_some_and(|db| db.sql_dialect == datacraft_core::port::SqlDialect::Native);
        let sql =
            crate::sql_window::sql_statement(&self.tools.sql_text, self.tools.sql_explain, native);
        let events = self.dispatch(Command::RunSql { sql });
        self.tools.sql_error = events.iter().find_map(|event| match event {
            Event::Failed { code, reason } => {
                Some(crate::failure_text::failure_text(*code, reason))
            }
            _ => None,
        });
    }

    /// Result of the last successful SQL run (rendered by the window).
    pub fn sql_result(&self) -> Option<&datacraft_core::sql_engine::SqlResult> {
        self.core.sql_result()
    }

    /// The rendered SQL of a saved QBE query plus its dialect label
    /// (phase 150, step 150.4; item M179).
    pub fn query_sql(&self, name: &str) -> Result<(String, String), String> {
        self.core.query_sql(name)
    }

    /// Whether a print host is registered (the button availability).
    pub fn print_host_available(&self) -> bool {
        self.print_host.is_some()
    }

    /// Registers the composition's print host (ADR-11; the binary does).
    pub fn set_print_host(&mut self, host: Box<dyn crate::print_host::PrintHost>) {
        self.print_host = Some(host);
    }

    /// Renders and prints one report (phase 150, step 150.6; ADR-11):
    /// exactly one `PrintReport` command, then the host submission. The
    /// outcome lands in the notice log; the events return unchanged.
    pub fn print_report(&mut self, report: &str) -> Vec<Event> {
        let events = self.dispatch(Command::PrintReport(report.to_owned()));
        let job = events.iter().find_map(|event| match event {
            Event::ReportPrinted(job) => Some(job.clone()),
            _ => None,
        });
        if let Some(job) = job {
            let (severity, message) = match self.print_host.as_ref() {
                Some(host) => match host.submit(&job) {
                    Ok(()) => (
                        notices::Severity::Notice,
                        notices::NoticeMessage::Key {
                            key: notices::NOTICE_REPORT_PRINTED,
                            args: vec![("pages".to_owned(), job.pages.to_string())],
                        },
                    ),
                    Err(reason) => (
                        notices::Severity::Error,
                        notices::NoticeMessage::Literal(crate::i18n::tr(
                            "Printing failed: {reason}",
                            &[("reason", &reason)],
                        )),
                    ),
                },
                None => (
                    notices::Severity::Error,
                    notices::NoticeMessage::Literal(
                        crate::i18n::t("This build has no print host.").to_owned(),
                    ),
                ),
            };
            self.shell.notices.push(severity, message);
        }
        events
    }

    /// Domain definition of a table (the new-record row needs field kinds).
    pub fn table_definition(&self, table: &str) -> Option<&datacraft_core::schema::TableDef> {
        self.core.table_definition(table)
    }

    /// Resolved record source (table or query) of a form/report (H71/M177).
    pub fn record_source_definition(&self, name: &str) -> Option<datacraft_core::schema::TableDef> {
        self.core.record_source_definition(name)
    }

    /// The rows behind a record source (table rows or the query result).
    pub fn record_source_rows(
        &self,
        name: &str,
    ) -> Result<Vec<Vec<datacraft_core::schema::FieldValue>>, String> {
        self.core.record_source_rows(name)
    }

    /// Whether the record source is a query (read-only runtime).
    pub fn record_source_read_only(&self, name: &str) -> bool {
        self.core.record_source_read_only(name)
    }

    /// Every assignable record-source name (designer palette).
    pub fn record_source_names(&self) -> Vec<String> {
        self.core.record_source_names()
    }

    /// Rendered snapshot (read-only; the panels never mutate it).
    /// A native saved query by name (step 15.3, M3; read-only).
    pub fn native_query(&self, name: &str) -> Option<&datacraft_core::port::NativeQuery> {
        self.core.native_query(name)
    }

    pub fn snapshot(&self) -> &UiStateSnapshot {
        &self.snapshot
    }

    /// Form design documents (ribbon auto-naming and the mapper).
    pub fn forms(&self) -> &[datacraft_core::form::FormDef] {
        self.snapshot
            .database
            .as_ref()
            .map(|db| &db.forms[..])
            .unwrap_or(&[])
    }

    /// Query definitions (ribbon auto-naming and the nav pane).
    pub fn queries(&self) -> &[datacraft_core::snapshot::QueryEntrySnapshot] {
        self.snapshot
            .database
            .as_ref()
            .map(|db| &db.queries[..])
            .unwrap_or(&[])
    }

    /// One extracted VBA module (the viewer's read-only data source,
    /// step 17.2).
    pub fn vba_module(&self, name: &str) -> Option<&datacraft_core::vba::VbaModule> {
        self.core.vba_module(name)
    }

    /// Runs the static VBA analysis through the bus (`AnalyzeVba`) and
    /// caches the outcome (step 41.3, item M47).
    pub fn run_vba_analysis(&mut self) {
        let events = self.dispatch(Command::AnalyzeVba);
        self.tools.vba_analysis = None;
        self.tools.vba_analysis_error = None;
        for event in events {
            match event {
                Event::VbaAnalyzed { analysis } => self.tools.vba_analysis = Some(analysis),
                Event::Failed { code, reason } => {
                    self.tools.vba_analysis_error =
                        Some(crate::failure_text::failure_text(code, &reason))
                }
                _ => {}
            }
        }
    }

    /// Cached static VBA analysis of the open project.
    pub fn vba_analysis(&self) -> Option<&datacraft_core::vba_analysis::VbaAnalysis> {
        self.tools.vba_analysis.as_ref()
    }

    /// Reason of the last failed analysis run (defensive: the bus may
    /// answer a failure for a stale snapshot).
    pub fn vba_analysis_error(&self) -> Option<&str> {
        self.tools.vba_analysis_error.as_deref()
    }

    /// Runs the readiness aggregation through the bus (`AnalyzeApp`) and
    /// caches the outcome (phase 103, step 103.2; item M134).
    pub fn run_readiness_analysis(&mut self) {
        let events = self.dispatch(Command::AnalyzeApp);
        self.tools.readiness_report = None;
        self.tools.readiness_error = None;
        for event in events {
            match event {
                Event::AppAnalyzed { report } => self.tools.readiness_report = Some(report),
                Event::Failed { code, reason } => {
                    self.tools.readiness_error =
                        Some(crate::failure_text::failure_text(code, &reason))
                }
                _ => {}
            }
        }
    }

    /// Cached readiness report of the open database.
    pub fn readiness_report(&self) -> Option<&datacraft_core::readiness::AppReadiness> {
        self.tools.readiness_report.as_ref()
    }

    /// Reason of the last failed readiness run (the window renders it).
    pub fn readiness_error(&self) -> Option<&str> {
        self.tools.readiness_error.as_deref()
    }

    /// Current runtime record of a form tab (defaults to the first).
    pub fn form_record(&self, tab_id: TabId) -> usize {
        self.designer.form_record.get(&tab_id).copied().unwrap_or(0)
    }

    /// Moves the runtime record cursor of a form tab.
    pub fn set_form_record(&mut self, tab_id: TabId, record: usize) {
        self.designer.form_record.insert(tab_id, record);
    }

    /// Selected control of a form-design tab (if any).
    pub fn form_selection(&self, tab_id: TabId) -> Option<String> {
        self.designer.form_selection.get(&tab_id).cloned()
    }

    /// Selects a form control.
    pub fn set_form_selection(&mut self, tab_id: TabId, control: String) {
        self.designer.form_selection.insert(tab_id, control);
    }

    /// Selected control of a report-design tab (shares the per-tab control
    /// selection map with forms — tab ids never collide).
    pub fn report_selection(&self, tab_id: TabId) -> Option<String> {
        self.designer.form_selection.get(&tab_id).cloned()
    }

    /// Selects a report control.
    pub fn set_report_selection(&mut self, tab_id: TabId, control: String) {
        self.designer.form_selection.insert(tab_id, control);
    }

    /// Current preview page of a report tab (defaults to the first).
    pub fn preview_page(&self, tab_id: TabId) -> usize {
        self.designer
            .preview_page
            .get(&tab_id)
            .copied()
            .unwrap_or(0)
    }

    /// Sets the current preview page of a report tab.
    pub fn set_preview_page(&mut self, tab_id: TabId, page: usize) {
        self.designer.preview_page.insert(tab_id, page);
    }

    /// Cached print-preview pages of a report tab (empty until refreshed).
    pub fn preview_pages(&self, tab_id: TabId) -> &[datacraft_core::report_preview::PreviewPage] {
        self.designer
            .previews
            .get(&tab_id)
            .map(Vec::as_slice)
            .unwrap_or(&[])
    }

    /// Report design documents (ribbon naming, report views).
    pub fn reports(&self) -> &[datacraft_core::report::ReportDef] {
        self.snapshot()
            .database
            .as_ref()
            .map(|db| db.reports.as_slice())
            .unwrap_or(&[])
    }

    /// The property sheet's name draft of one control (phase 102): seeds
    /// from the control and re-seeds when the selection changes.
    pub(crate) fn property_draft(
        &mut self,
        tab_id: TabId,
        control: &datacraft_core::form::ControlDef,
    ) -> crate::control_properties::PropertyDraft {
        let entry = self
            .designer
            .property_drafts
            .entry(tab_id)
            .or_insert_with(|| crate::control_properties::PropertyDraft {
                control: control.name.clone(),
                name: control.name.clone(),
            });
        if entry.control != control.name {
            entry.control = control.name.clone();
            entry.name = control.name.clone();
        }
        entry.clone()
    }

    /// Buffers the property sheet's name field.
    pub(crate) fn set_property_draft(
        &mut self,
        tab_id: TabId,
        control: &datacraft_core::form::ControlDef,
        name: String,
    ) {
        self.designer.property_drafts.insert(
            tab_id,
            crate::control_properties::PropertyDraft {
                control: control.name.clone(),
                name,
            },
        );
    }

    /// Clears the property sheet's name draft (after an apply).
    pub(crate) fn clear_property_draft(&mut self, tab_id: TabId) {
        self.designer.property_drafts.remove(&tab_id);
    }

    /// Starts a palette field drag toward a designer canvas (phase 102,
    /// step 102.4).
    pub(crate) fn begin_field_drag(
        &mut self,
        kind: datacraft_core::ObjectKind,
        object: &str,
        field: &str,
    ) {
        self.designer.field_drag = Some(crate::designer_palette::FieldDrag {
            kind,
            object: object.to_owned(),
            field: field.to_owned(),
        });
    }

    /// The palette field drag in flight, if any.
    pub(crate) fn pending_field_drag(&self) -> Option<&crate::designer_palette::FieldDrag> {
        self.designer.field_drag.as_ref()
    }

    /// Ends the palette field drag.
    pub(crate) fn clear_field_drag(&mut self) {
        self.designer.field_drag = None;
    }

    /// Accumulates drag motion for a control (starting a gesture lazily).
    pub fn accumulate_drag(&mut self, tab_id: TabId, control: &str, dx: f32, dy: f32) {
        let entry = self
            .designer
            .drags
            .entry((tab_id, control.to_owned()))
            .or_insert((0.0, 0.0));
        entry.0 += dx;
        entry.1 += dy;
    }

    /// Ends a drag and returns the accumulated delta.
    pub fn finish_drag(&mut self, tab_id: TabId, control: &str) -> Option<(f32, f32)> {
        self.designer.drags.remove(&(tab_id, control.to_owned()))
    }

    /// Selected design-grid field index of a tab (defaults to the first).
    pub fn design_selection(&self, tab_id: TabId) -> usize {
        self.designer
            .design_selection
            .get(&tab_id)
            .copied()
            .unwrap_or(0)
    }

    /// Selects a design-grid field.
    pub fn set_design_selection(&mut self, tab_id: TabId, field_index: usize) {
        self.designer.design_selection.insert(tab_id, field_index);
    }
}
