//! Presentation-cache maintenance (steps 6.2, 28.1, 34.5; items H23/U14/M29).
//!
//! Row and preview caches are presentation state: they are loaded lazily per
//! tab and invalidated by the events that change the underlying rows.

use super::App;
use datacraft_core::event::Event;
use datacraft_core::ids::TabId;

impl App {
    /// Table whose rows a tab renders: its own name for table tabs, the
    /// bound source for form tabs; `None` for every other kind.
    pub(super) fn bound_table(
        &self,
        tab: &datacraft_core::snapshot::TabSnapshot,
    ) -> Option<String> {
        if tab.object_kind == "form" {
            return self
                .snapshot
                .database
                .as_ref()
                .and_then(|db| db.forms.iter().find(|form| form.name == tab.object_name))
                .map(|form| form.source.to_lowercase())
                .filter(|source| !source.is_empty());
        }
        (tab.object_kind == "table").then(|| tab.object_name.to_lowercase())
    }

    /// Loads rows for every open table tab and drops caches after
    /// database/table changes.
    pub(super) fn maintain_caches(&mut self, events: &[Event]) {
        // A closed tab's presentation caches are never addressable again.
        let closed: Vec<TabId> = events
            .iter()
            .filter_map(|event| match event {
                Event::TabClosed { tab_id } => Some(*tab_id),
                _ => None,
            })
            .collect();
        for tab_id in closed {
            self.datasheet.rows.remove(&tab_id);
            self.datasheet.results.remove(&tab_id);
            self.datasheet.view_results.remove(&tab_id);
            self.datasheet.load_errors.remove(&tab_id);
            self.datasheet.new_row.remove(&tab_id);
            self.datasheet.column_widths.remove(&tab_id);
            self.datasheet
                .filter_row_drafts
                .retain(|(id, _), _| *id != tab_id);
            self.designer.previews.remove(&tab_id);
            self.datasheet.record_cursor.remove(&tab_id);
            self.designer.design_selection.remove(&tab_id);
            self.designer.design_new_field.remove(&tab_id);
            self.designer.design_new_kind.remove(&tab_id);
            self.designer.design_field_drafts.remove(&tab_id);
            self.designer.design_rename.remove(&tab_id);
            self.designer.form_selection.remove(&tab_id);
            self.designer.form_record.remove(&tab_id);
            self.designer.preview_page.remove(&tab_id);
            self.designer.drags.retain(|(id, _), _| *id != tab_id);
            // FK navigation state travels with its tab (step 87.2, item
            // M103): the closed tab's chain drops and the answered
            // counts clear — a reopen starts fresh, a cancelled count
            // never renders.
            self.datasheet.fk_histories.remove(&tab_id);
            self.datasheet.count_pending.clear();
            self.datasheet.count_results.clear();
        }
        if events
            .iter()
            .any(|e| matches!(e, Event::DatabaseClosed | Event::TableDropped { .. }))
        {
            self.datasheet.rows.clear();
            self.designer.previews.clear();
            self.datasheet.new_row.clear();
            self.datasheet.column_widths.clear();
            self.datasheet.filter_row_drafts.clear();
        }
        if events.iter().any(|e| matches!(e, Event::DatabaseClosed)) {
            self.tools.vba_analysis = None;
            self.tools.vba_analysis_error = None;
            self.tools.readiness_report = None;
            self.tools.readiness_error = None;
            self.datasheet.fk_histories.clear();
            self.datasheet.count_pending.clear();
            self.datasheet.count_results.clear();
        }
        if events.iter().any(|e| {
            matches!(
                e,
                Event::DatabaseClosed
                    | Event::QbeCellSet { .. }
                    | Event::QueryCreated { .. }
                    | Event::QueryDropped { .. }
            )
        }) {
            self.datasheet.results.clear();
        }
        // View results follow the definitions (step 71.2, item M93).
        if events.iter().any(|e| {
            matches!(
                e,
                Event::DatabaseClosed | Event::ViewChanged { .. } | Event::ViewDeleted { .. }
            )
        }) {
            self.datasheet.view_results.clear();
        }
        // Every row-mutating event invalidates the caches of the tabs it
        // affects: table tabs by name, form tabs by their bound source
        // (M29). The reload loop below repopulates them from the port.
        let mutated: Vec<String> = events
            .iter()
            .filter_map(|event| match event {
                Event::RowInserted { table }
                | Event::RowUpdated { table, .. }
                | Event::RowDeleted { table, .. }
                | Event::Undone { table }
                | Event::Redone { table }
                | Event::TableAltered { table, .. }
                | Event::WriteApplied { table, .. }
                | Event::WriteRolledBack { table, .. } => Some(table.to_lowercase()),
                _ => None,
            })
            .collect();
        if !mutated.is_empty() {
            let stale: Vec<TabId> = self
                .snapshot
                .tabs
                .iter()
                .filter(|tab| {
                    self.bound_table(tab)
                        .is_some_and(|table| mutated.contains(&table))
                })
                .map(|tab| tab.id)
                .collect();
            for tab_id in stale {
                self.datasheet.rows.remove(&tab_id);
            }
        }
        let Some(db) = &self.snapshot.database else {
            self.datasheet.rows.clear();
            return;
        };
        // Candidates are gathered first: the windowed start needs
        // `&mut self`, which the snapshot borrow above forbids.
        let mut candidates: Vec<(TabId, String, bool)> = Vec::new();
        for tab in &self.snapshot.tabs {
            if self.datasheet.rows.contains_key(&tab.id)
                || self.datasheet.row_windows.contains_key(&tab.id)
            {
                continue;
            }
            // Table and form tabs resolve their record source through the
            // shared resolver (a form may be sourced by a query, M177).
            let source_name = if tab.object_kind == "form" {
                db.forms
                    .iter()
                    .find(|f| f.name == tab.object_name)
                    .map(|f| f.source.clone())
            } else {
                Some(tab.object_name.clone())
            };
            let Some(source_name) = source_name.filter(|n| !n.is_empty()) else {
                continue;
            };
            let Some(definition) = self.core.record_source_definition(&source_name) else {
                continue;
            };
            let is_table = db
                .tables
                .iter()
                .any(|table| table.name.eq_ignore_ascii_case(&definition.name));
            candidates.push((tab.id, definition.name.clone(), is_table));
        }
        for (tab_id, definition_name, is_table) in candidates {
            // A large table opens windowed (phase 101, step 101.5; M132):
            // the port's count sizes the list and only the top window
            // loads. A backend without a cheap count falls through to the
            // full read.
            if is_table && self.start_row_windowing(tab_id, &definition_name) {
                self.datasheet.load_errors.remove(&tab_id);
                continue;
            }
            match self.core.record_source_rows(&definition_name) {
                Ok(rows) => {
                    self.datasheet.rows.insert(tab_id, rows);
                    self.datasheet.load_errors.remove(&tab_id);
                }
                Err(error) => {
                    // Surfaced in place of the endless loading state
                    // (step 39.4, item M31); the next pass retries.
                    self.datasheet.load_errors.insert(
                        tab_id,
                        crate::i18n::tr(
                            "Rows could not be loaded: {reason}",
                            &[("reason", &error.to_string())],
                        ),
                    );
                }
            }
        }
        // Form filters (phase 64, M71; ADR-8): recomputed on every pass,
        // independent of the row cache. A form filter never touches the
        // datasheet's table view state.
        let filtered_tabs: Vec<(TabId, String)> = self
            .snapshot
            .tabs
            .iter()
            .filter(|tab| tab.object_kind == "form")
            .map(|tab| (tab.id, tab.object_name.clone()))
            .collect();
        for (tab_id, form) in filtered_tabs {
            if self.core.form_filter(&form).is_none() {
                self.clear_form_filter_rows(tab_id);
                continue;
            }
            let Some(rows) = self.datasheet.rows.get(&tab_id) else {
                continue;
            };
            match self.core.form_filter_rows(&form, rows) {
                Ok(indices) => self.set_form_filter_rows(tab_id, indices),
                Err(reason) => self.set_form_filter_error(tab_id, reason),
            }
        }
        // Report previews refresh with every mutation pass — design edits
        // and row changes both flow through dispatch.
        let report_tabs: Vec<(TabId, String)> = self
            .snapshot
            .tabs
            .iter()
            .filter(|tab| tab.object_kind == "report")
            .map(|tab| (tab.id, tab.object_name.clone()))
            .collect();
        for (tab_id, name) in report_tabs {
            if let Ok(pages) = self.core.report_preview(&name) {
                self.designer.previews.insert(tab_id, pages);
            }
        }
        // Query results refresh whenever the QBE model changed.
        let query_tabs: Vec<(TabId, String)> = self
            .snapshot
            .tabs
            .iter()
            .filter(|tab| tab.object_kind == "query")
            .map(|tab| (tab.id, tab.object_name.clone()))
            .collect();
        for (tab_id, name) in query_tabs {
            if self.datasheet.results.contains_key(&tab_id) {
                continue;
            }
            match self.core.run_query(&name) {
                Ok(result) => {
                    self.datasheet.results.insert(tab_id, result);
                    self.datasheet.load_errors.remove(&tab_id);
                }
                Err(error) => {
                    // Surfaced in place of the empty "no runnable result"
                    // state (step 39.4, item M31); the next pass retries.
                    self.datasheet.load_errors.insert(
                        tab_id,
                        crate::i18n::tr(
                            "The query could not be run: {reason}",
                            &[("reason", &error.to_string())],
                        ),
                    );
                }
            }
        }
        // View results run through the shadow engine on first appearance
        // (step 71.2, item M93); the cache drops on ViewChanged/Deleted.
        let view_tabs: Vec<(TabId, String)> = self
            .snapshot
            .tabs
            .iter()
            .filter(|tab| tab.object_kind == "view")
            .map(|tab| (tab.id, tab.object_name.clone()))
            .collect();
        for (tab_id, name) in view_tabs {
            if self.datasheet.view_results.contains_key(&tab_id) {
                continue;
            }
            let sidecar_sql = self.snapshot.database.as_ref().and_then(|db| {
                db.views
                    .iter()
                    .find(|view| view.name.eq_ignore_ascii_case(&name))
                    .map(|view| view.sql.clone())
            });
            if let Some(sql) = sidecar_sql {
                match self.core.run_sql(&sql) {
                    Ok(result) => {
                        self.datasheet.view_results.insert(tab_id, result);
                        self.datasheet.load_errors.remove(&tab_id);
                    }
                    Err(reason) => {
                        self.datasheet.load_errors.insert(
                            tab_id,
                            crate::i18n::tr(
                                "The view could not be run: {reason}",
                                &[("reason", &reason)],
                            ),
                        );
                    }
                }
                continue;
            }
            // File-owned views read their rows through the port (M90) —
            // never through the shadow engine, which knows only tables.
            let native = self.snapshot.database.as_ref().is_some_and(|db| {
                db.native_views
                    .iter()
                    .any(|view| view.name.eq_ignore_ascii_case(&name))
            });
            if !native {
                continue;
            }
            match self.core.native_view_result(&name) {
                Ok(result) => {
                    self.datasheet.view_results.insert(tab_id, result);
                    self.datasheet.load_errors.remove(&tab_id);
                }
                Err(reason) => {
                    self.datasheet.load_errors.insert(
                        tab_id,
                        crate::i18n::tr(
                            "The native view could not be read: {reason}",
                            &[("reason", &reason)],
                        ),
                    );
                }
            }
        }
    }
}
