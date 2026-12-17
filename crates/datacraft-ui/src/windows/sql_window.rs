//! SQL window (step 13.3, item H37; dock pilot step 92.2, item M108).
//!
//! Presence comes from the snapshot, the editor text is presentation
//! state, and running dispatches `RunSql` through the command bus — the
//! same command agents send. The result grid is the shared datasheet
//! grid. Since the dock host (M108) the pane renders inside the host's
//! panel when docked right/bottom and keeps the floating window while it
//! floats.

use eframe::egui;

use datacraft_core::command::Command;
use datacraft_core::grid::GridMetrics;
use datacraft_core::qbe::SortOrder;

use crate::app::App;
use crate::datasheet::Grid;
use crate::i18n::{plural, t};
use crate::labels::value_label;
use crate::panes::{DockMode, dock_menu};
use crate::theme::tokens;

/// Height bound of the embedded result area (step 91.2, item M110): ten
/// body rows at the shipped rung — small results keep the window at its
/// size, larger ones scroll inside the bound.
const RESULT_MAX_ROWS: f32 = 10.0;

/// The statement `Run` dispatches (phase 98, step 98.2; item M129): the
/// plan prefix applies only to a native source and only when the user did
/// not already write an explicit `EXPLAIN`.
pub fn sql_statement(text: &str, explain: bool, native: bool) -> String {
    let trimmed = text.trim();
    if explain && native && !trimmed.to_ascii_uppercase().starts_with("EXPLAIN") {
        format!("EXPLAIN QUERY PLAN {trimmed}")
    } else {
        text.to_owned()
    }
}

/// Renders the floating SQL window (when open and not docked).
pub fn sql_window(app: &mut App, ui: &mut egui::Ui) {
    if !app.snapshot().sql_window_open {
        return;
    }
    if app.pane_geometry("sql").mode != DockMode::Float {
        return; // the dock host's panel renders the content (M108)
    }
    let mut close = false;

    let response = egui::Window::new(t("SQL"))
        .id(egui::Id::unique("datacraft.sql"))
        .default_width(720.0)
        .resizable(true)
        .default_pos(crate::tool_window::centered_pos(
            ui.ctx(),
            egui::vec2(720.0, 420.0),
        ))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(t("Statement"));
                dock_menu(&mut *app, ui, "sql");
                if ui.small_button(t("Close")).clicked() {
                    close = true;
                }
            });
            sql_body(app, ui);
        });
    // Layout probe (the H52/T10 seam): the window's outer rect — the
    // height-budget contract (step 91.2, item M110) asserts on it.
    if let Some(response) = &response {
        crate::layout_probe::record("sql.window", response.response.rect);
    }

    if close {
        app.dispatch(Command::ToggleSqlWindow);
    }
}

/// The docked pane content (the host header carries title, dock menu and
/// close; step 92.2, item M108).
pub fn sql_pane_content(app: &mut App, ui: &mut egui::Ui) {
    sql_body(app, ui);
}

/// The shared body: editor, run row, fences, error and the result grid.
fn sql_body(app: &mut App, ui: &mut egui::Ui) {
    let tokens = tokens(ui.visuals());
    let metrics = GridMetrics::default();
    let mut run = false;
    let mut text = app.sql_text().to_owned();
    let error = app.sql_error().map(str::to_owned);
    let result = app.sql_result().cloned();
    let columns = result
        .as_ref()
        .map(|result| result.columns.len())
        .unwrap_or(0);
    let mut widths = app.sql_column_widths(columns);
    let sorts = vec![SortOrder::None; columns];

    ui.add(
        egui::TextEdit::multiline(&mut text)
            .font(egui::TextStyle::Monospace)
            .desired_rows(4)
            .desired_width(f32::INFINITY)
            .hint_text("SELECT … FROM …"),
    );
    let dialect = app
        .snapshot()
        .database
        .as_ref()
        .map(|database| database.sql_dialect);
    let native = dialect == Some(datacraft_core::port::SqlDialect::Native);
    ui.horizontal(|ui| {
        if ui.button(t("Run")).clicked() {
            run = true;
        }
        ui.weak(match dialect {
            Some(datacraft_core::port::SqlDialect::Native) => t("native SQLite · read-only"),
            _ => t("one SELECT/WITH statement · read-only"),
        });
        let mut explain = app.sql_explain();
        if ui
            .add_enabled(native, egui::Checkbox::new(&mut explain, t("Query plan")))
            .changed()
        {
            app.set_sql_explain(explain);
        }
    });
    if native {
        // The plan and the full dialect run on the file itself (phase 98).
        ui.weak(t(
            "Native SQLite dialect: indexes, views and EXPLAIN QUERY PLAN run on the file itself.",
        ));
    } else {
        ui.weak(t(
            "SQLite semantics: Currency materializes unscaled, LIKE uses % wildcards, text literals never match numeric columns, integer overflow promotes to REAL",
        ));
    }
    if let Some(reason) = &error {
        ui.colored_label(tokens.danger, reason);
    }
    if let Some(result) = &result {
        ui.separator();
        let body: Vec<Vec<String>> = result
            .rows
            .iter()
            .map(|row| row.iter().map(value_label).collect())
            .collect();
        // The result grid shares the selection model (step 86.1,
        // item M101); the window keeps one session selection.
        let selection = app.sql_selection(result.rows.len(), result.columns.len());
        let mut selection_intent = None;
        let mut select_column_intent = None;
        crate::datasheet::grid_ui(
            ui,
            Grid {
                metrics,
                columns: &result.columns,
                body: &body,
                cursor: 0,
                selection: &selection,
                widths: &mut widths,
                sort_orders: &sorts,
                filters: &std::collections::BTreeMap::new(),
                follow_targets: &[],
                follow_counts: &|_: usize, _: usize, _: usize| None,
                id_salt: "sql.grid".to_owned(),
                frozen: 0,
                delete_reason: None,
                edit: None,
                edit_restricted: true,
                pending: &[],
                locked: false,
                max_height: Some(metrics.row_height * RESULT_MAX_ROWS),
                trailing_width: None,
                context_cell: false,
                context_header_col: None,
                filter_row: None,
                new_row: None,
                keyboard_focus: None,
            },
            crate::datasheet::GridCallbacks {
                on_select: &mut |_row: usize| {},
                on_selection: Some(&mut |new_selection| selection_intent = Some(new_selection)),
                on_select_column: Some(&mut |column: usize, extend: bool| {
                    select_column_intent = Some((column, extend));
                }),
                on_copy: None,
                on_paste: None,
                on_fill: None,
                on_clear: None,
                on_zoom: None,
                on_sort: None,
                on_freeze: None,
                on_delete: None,
                on_edit: None,
                on_filter_dialog: None,
                on_value_list: None,
                on_move_column: None,
                on_visible_rows: None,
                on_follow: None,
                on_follow_menu: None,
                filter_builder: None,
                on_field: None,
            },
        );
        if let Some(new_selection) = selection_intent {
            app.set_sql_selection(new_selection);
        }
        if let Some((column, extend)) = select_column_intent {
            let current = app.sql_selection(result.rows.len(), result.columns.len());
            let new_selection = if extend {
                current.extend_columns(column)
            } else {
                datacraft_core::selection::Selection::select_column(column)
            };
            app.set_sql_selection(new_selection);
        }
        ui.label(
            egui::RichText::new(plural(
                result.rows.len(),
                "{count} result row",
                "{count} result rows",
            ))
            .small(),
        );
    }

    app.set_sql_column_widths(widths);
    app.set_sql_text(text);
    if run {
        app.run_sql();
    }
}

#[cfg(test)]
mod tests {
    use super::sql_statement;

    #[test]
    fn the_plan_prefix_applies_only_to_native_sources_and_plain_statements() {
        assert_eq!(
            sql_statement("SELECT * FROM items", true, true),
            "EXPLAIN QUERY PLAN SELECT * FROM items"
        );
        assert_eq!(
            sql_statement("SELECT * FROM items", true, false),
            "SELECT * FROM items",
            "the shadow engine has no plan surface"
        );
        assert_eq!(
            sql_statement("SELECT * FROM items", false, true),
            "SELECT * FROM items"
        );
        assert_eq!(
            sql_statement("EXPLAIN SELECT * FROM items", true, true),
            "EXPLAIN SELECT * FROM items",
            "an explicit EXPLAIN is never double-prefixed"
        );
    }
}
