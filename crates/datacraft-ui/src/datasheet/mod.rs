//! Datasheet view (step 6.2 H23; Access fidelity 12.5; UX 21.4/U8).
//!
//! Virtualized rendering over the per-tab row cache: egui's `show_rows`
//! paints only the visible window (the grid-core math of step 6.1 governs
//! the shared row/height metrics, column resize math and minimum widths).
//! The look is the app icon's grammar: a teal header band with paper text,
//! ink hairlines between columns, alternating row shading, a row-selector
//! column and an accent edit marker on the selected row. Column widths are
//! per-session presentation state on `App`; a header click sorts through
//! the QBE sort model — one `SetQbeCell` command per action. Cell ids
//! follow the `datasheet.<table>.cell.<row>.<col>` convention.

use eframe::egui;

use datacraft_core::command::Command;
use datacraft_core::grid::GridMetrics;
use datacraft_core::qbe::SortOrder;
use datacraft_core::selection::Selection;
use datacraft_core::snapshot::TabSnapshot;

use crate::app::App;
use crate::i18n::t;
use crate::theme::tokens;

mod body;
mod filter_builder;
pub(crate) mod filter_dialog;
mod filter_row;
pub(crate) mod filter_value;
pub(crate) mod follow;
mod grid;
mod grid_cells;
mod grid_header;
mod grid_intents;
mod grid_keys;
mod grid_model;
mod header;
mod nav;
mod new_row;
mod post_grid;
mod query_results;
mod ribbon_clipboard;
mod row_chrome;
mod selector;
mod submit;
mod trailing;
mod value_viewer;
pub(crate) mod windowed;

pub(crate) use grid::grid_ui;
pub(crate) use grid_model::{CellEditSlot, EditIntent, Grid, GridCallbacks};
pub(crate) use query_results::query_results_ui;
pub(crate) use trailing::request_table_export;

/// Renders the datasheet of one table tab.
pub fn datasheet_ui(app: &mut App, tab: &TabSnapshot, ui: &mut egui::Ui) {
    let Some((columns, kinds)) = app
        .snapshot()
        .database
        .as_ref()
        .and_then(|db| {
            db.tables
                .iter()
                .find(|table| table.name.eq_ignore_ascii_case(&tab.object_name))
        })
        .map(|t| {
            (
                t.fields.iter().map(|f| f.name.clone()).collect::<Vec<_>>(),
                t.fields.iter().map(|f| f.kind).collect::<Vec<_>>(),
            )
        })
    else {
        ui.label(t("Table no longer exists"));
        return;
    };
    // Windowed browsing of a large table (phase 101, step 101.5; M132).
    if app.row_window(tab.id).is_some() {
        windowed::windowed_ui(app, tab, ui);
        return;
    }
    if app.rows_for(tab.id).is_none() {
        // A failed load surfaces its reason (step 39.4, item M31); without
        // one the cache is still on its first pass.
        if let Some(reason) = app.load_error(tab.id) {
            ui.colored_label(tokens(ui.visuals()).danger, reason.to_owned());
        } else {
            ui.label(t("Loading rows…"));
        }
        return;
    }
    // The datasheet's view model (step 44.5, item M54; extracted for the
    // ribbon in phase 141, step 141.1; M155): order, staged images, display
    // rows and slots come from one app-owned call the paint and the
    // clipboard actions share, so a ribbon Copy cannot diverge from Ctrl+C.
    let Some(view) = body::tab_body(app, tab, &columns, &kinds) else {
        ui.label(t("Loading rows…"));
        return;
    };
    let body::DisplayBody {
        order,
        slots,
        body,
        sort_stale,
        staged,
    } = view;
    // Every consumer below works in display positions: the column names
    // are permuted here, once.
    let columns: Vec<String> = order
        .iter()
        .map(|&storage| columns[storage].clone())
        .collect();
    // Amber-marker positions per displayed row (step 85.2, item H61).
    let pending_rows: Vec<grid_model::PendingRow> = staged
        .map(|buffer| {
            slots
                .iter()
                .map(|&slot| grid_model::PendingRow {
                    state: buffer.row_state(slot),
                    changed: buffer.changed_cells(slot),
                })
                .collect()
        })
        .unwrap_or_default();
    let cursor = app.record_cursor(tab.id);
    let row_count = body.len();
    // The tab's selection (step 86.1, item M101): clamped against the
    // currently loaded bounds at read time — the survival rule.
    let selection = app.selection(tab.id, row_count, columns.len());
    // The keyboard's context-menu request for this grid (step 156.2,
    // item M182): the datasheet owns the request while its focus anchor
    // held the keyboard focus last frame. The grid reports the fresh
    // arming back below.
    let grid_armed = app.shell.grid_focus_armed;
    let request = app.shell.context_menu_request;
    let context_cell =
        grid_armed && request == Some(crate::context_menu::ContextSurface::DatasheetCell);
    let context_header_col = (grid_armed
        && request == Some(crate::context_menu::ContextSurface::DatasheetHeader))
    .then(|| selection.focus_cell().col);
    let mut grid_keyboard_focus = false;
    let sorts: Vec<SortOrder> = columns
        .iter()
        .map(|column| {
            if tab.sort_field.as_deref() == Some(column.as_str()) {
                tab.sort_order.unwrap_or(SortOrder::None)
            } else {
                SortOrder::None
            }
        })
        .collect();
    let stored_widths = app.column_widths(tab.id, order.len());
    let mut widths: Vec<f32> = order
        .iter()
        .map(|&storage| stored_widths[storage])
        .collect();
    let frozen = datacraft_core::grid::effective_frozen(app.frozen_columns(tab.id), columns.len());
    let delete_reason = crate::availability::restricted(
        app.snapshot(),
        datacraft_core::availability::ids::DELETE_RECORD,
    )
    .copied();
    let edit_restricted = crate::availability::restricted(
        app.snapshot(),
        datacraft_core::availability::ids::EDIT_RECORD,
    )
    .is_some();
    // A submission in flight locks this grid (step 85.2, item H61) —
    // read before the editor's mutable borrow.
    let locked = app.snapshot().pending_write.is_some();
    // The follow targets (step 87.1, item M103): per column, the grid
    // paints one menu entry each; empty hides the affordance.
    let follow_labels = follow::follow_labels(app, tab, &columns);
    // The count suffix of one menu entry (step 87.2, item M103): the
    // frame-local context clones only while a follow context menu is
    // open — the callback reads it without borrowing `App`.
    let counts_context = follow::counts_context(app, tab, &columns, &slots);
    let follow_counts = move |row: usize, col: usize, index: usize| {
        counts_context
            .as_ref()
            .and_then(|context| context.suffix(row, col, index))
    };
    // The armed editor's buffer is mutably borrowed for the grid pass;
    // its intents apply afterwards (the borrow ends with the call). The
    // editor's row is a display index; the grid pass paints the same
    // indices.
    // Phase 127 (L69): the writable table's datasheet offers the header
    // rename (double click) and the trailing "Click to Add" column. The
    // capability is read before the editor borrow below.
    let can_alter = post_grid::can_alter(app, tab);
    let mut filter_cells = filter_row::seed_cells(app, tab, &columns);
    let mut new_row_cells = app.new_row_cells(tab.id, columns.len());
    let new_row_autonumber = new_row::autonumber_columns(app, tab, &columns);
    let new_row_restriction = crate::availability::restricted(
        app.snapshot(),
        datacraft_core::availability::ids::NEW_RECORD,
    )
    .copied();
    let new_row_hover = new_row::disabled_hover(
        new_row_restriction.as_ref(),
        app.snapshot().pending_write.is_some(),
    );
    let new_row_disabled = new_row_hover.is_some();
    let editor = app.cell_edit_parts(tab.id);
    let edit = editor.map(|(row, col, buffer)| CellEditSlot { row, col, buffer });
    let mut selected = None;
    let mut selection_intent: Option<Selection> = None;
    let mut select_column_intent: Option<(usize, bool)> = None;
    let mut copy_intent = false;
    let mut paste_intent = false;
    let mut fill_intent = false;
    let mut clear_intent = false;
    let mut zoom_intent: Option<(usize, usize)> = None;
    let mut freeze_intent: Option<usize> = None;
    let mut delete_intent: Option<usize> = None;
    let mut pending_edit: Option<EditIntent> = None;
    let mut sort_intent: Option<(usize, SortOrder)> = None;
    let mut dialog_intent: Option<usize> = None;
    let mut value_list_intent: Option<usize> = None;
    let mut move_intent: Option<(usize, bool)> = None;
    let mut visible_rows_intent: Option<(usize, usize)> = None;
    let mut follow_intent: Option<(usize, usize, usize)> = None;
    let mut follow_menu_intent: Option<(usize, usize)> = None;
    let mut builder_open_intent = false;
    // Phase 127 (L69): the writable table's datasheet offers the header
    // rename (double click) and the trailing "Click to Add" column.
    let mut field_intents = post_grid::FieldIntents::default();
    let mut on_field = |op| field_intents.record(op);
    let field_callback: Option<&mut dyn FnMut(post_grid::FieldOp)> =
        if can_alter { Some(&mut on_field) } else { None };
    let mut filter_intent: Option<(usize, Option<String>)> = None;
    let mut add_intent = false;
    {
        let mut on_select = |row: usize| selected = Some(row);
        let mut on_selection = |new_selection: Selection| selection_intent = Some(new_selection);
        let mut on_select_column = |column: usize, extend: bool| {
            select_column_intent = Some((column, extend));
        };
        let mut on_copy = || copy_intent = true;
        let mut on_paste = || paste_intent = true;
        let mut on_fill = || fill_intent = true;
        let mut on_clear = || clear_intent = true;
        let mut on_zoom = |row: usize, col: usize| zoom_intent = Some((row, col));
        let mut on_freeze = |count: usize| freeze_intent = Some(count);
        let mut on_delete = |row: usize| delete_intent = Some(row);
        let mut on_edit = |intent: EditIntent| pending_edit = Some(intent);
        let mut on_sort = |column: usize, order: SortOrder| {
            sort_intent = Some((column, order));
        };
        let mut on_filter_dialog = |column: usize| {
            dialog_intent = Some(column);
        };
        // The column's value list (phase 101, step 101.2; item M132).
        let mut on_value_list = |column: usize| {
            value_list_intent = Some(column);
        };
        // The header menu's column moves (phase 101, step 101.4; M132).
        let mut on_move_column = |column: usize, right: bool| {
            move_intent = Some((column, right));
        };
        // Named (not inline temporaries): the callback bundle's lifetime
        // spans the grid call, and a temporary would be dropped too early
        // now that the rename callbacks extend the bundle.
        let mut on_visible_rows = |first: usize, last: usize| {
            visible_rows_intent = Some((first, last));
        };
        let mut on_follow = |row: usize, col: usize, index: usize| {
            follow_intent = Some((row, col, index));
        };
        let mut on_follow_menu = |row: usize, col: usize| {
            follow_menu_intent = Some((row, col));
        };
        let mut on_filter_builder = || builder_open_intent = true;
        let mut on_filter_commit = |column: usize, criteria: Option<String>| {
            filter_intent = Some((column, criteria));
        };
        let mut on_add = || add_intent = true;
        // The grid's row viewport reserves the trailing panels' height
        // budget (step 48.2, item M61): without it the grid consumes the
        // full workspace height and pushes the row-count label and the
        // new-record row behind the status bar.
        let metrics = GridMetrics::default();
        let grid_height = (ui.available_height() - trailing::reserve_height(ui))
            .max(metrics.header_height + metrics.row_height);
        ui.allocate_ui(egui::vec2(ui.available_width(), grid_height), |ui| {
            grid_ui(
                ui,
                Grid {
                    metrics,
                    columns: &columns,
                    body: &body,
                    cursor,
                    selection: &selection,
                    widths: &mut widths,
                    sort_orders: &sorts,
                    filters: &tab.filters,
                    follow_targets: &follow_labels,
                    follow_counts: &follow_counts,
                    id_salt: format!("datasheet.grid.{}", tab.ui_test_id),
                    frozen,
                    delete_reason,
                    edit,
                    edit_restricted,
                    pending: &pending_rows,
                    locked,
                    max_height: None,
                    trailing_width: can_alter.then_some(120.0),
                    context_cell,
                    context_header_col,
                    filter_row: Some(crate::datasheet::grid_model::FilterRow {
                        cells: &mut filter_cells,
                        live: &tab.filters,
                        commit: &mut on_filter_commit,
                    }),
                    new_row: Some(crate::datasheet::grid_model::NewRow {
                        cells: &mut new_row_cells,
                        autonumber: &new_row_autonumber,
                        disabled: new_row_disabled,
                        disabled_hover: new_row_hover.clone(),
                        add: &mut on_add,
                    }),
                    keyboard_focus: Some(&mut grid_keyboard_focus),
                },
                crate::datasheet::GridCallbacks {
                    on_select: &mut on_select,
                    on_selection: Some(&mut on_selection),
                    on_select_column: Some(&mut on_select_column),
                    on_copy: Some(&mut on_copy),
                    on_paste: Some(&mut on_paste),
                    on_fill: Some(&mut on_fill),
                    on_clear: Some(&mut on_clear),
                    on_zoom: Some(&mut on_zoom),
                    on_sort: Some(&mut on_sort),
                    on_freeze: Some(&mut on_freeze),
                    on_delete: Some(&mut on_delete),
                    on_edit: Some(&mut on_edit),
                    on_filter_dialog: Some(&mut on_filter_dialog),
                    on_value_list: Some(&mut on_value_list),
                    on_move_column: Some(&mut on_move_column),
                    on_visible_rows: Some(&mut on_visible_rows),
                    on_follow: Some(&mut on_follow),
                    on_follow_menu: Some(&mut on_follow_menu),
                    filter_builder: Some(&mut on_filter_builder),
                    on_field: field_callback,
                },
            );
        });
        // The fresh arming rides to the next frame's context-menu
        // resolution (step 156.2, item M182).
        app.shell.grid_focus_armed = grid_keyboard_focus;
    }
    filter_row::finish(app, tab, &columns, &filter_cells, filter_intent);
    app.set_new_row_cells(tab.id, new_row_cells);
    if add_intent {
        app.insert_new_row(tab.id, &tab.object_name);
    }
    post_grid::apply_fields(app, &tab.object_name, &columns, field_intents);
    post_grid::apply_freeze(app, tab.id, freeze_intent);
    post_grid::apply_selection(
        app,
        tab,
        row_count,
        &columns,
        selection_intent,
        select_column_intent,
    );
    // Clipboard intents (step 86.2, item M101): copy builds the TSV from
    // the displayed body; paste validates and writes through the edit
    // path (the rejection precedes every cell change).
    if copy_intent {
        match datacraft_core::clipboard::copy_tsv(&body, &selection, row_count, columns.len()) {
            Ok(text) => app.set_clipboard_text(text),
            Err(reason) => app.record_error(reason.to_string()),
        }
    }
    if paste_intent {
        app.paste_clipboard(tab.id, &tab.object_name, &slots);
    }
    if fill_intent {
        app.fill_selection(tab.id, &tab.object_name, &slots, selection);
    }
    if clear_intent {
        app.clear_selection(tab.id, &tab.object_name, &slots, selection);
    }
    if let Some((row, col)) = zoom_intent {
        app.open_value_viewer(tab.id, row, col);
    }
    // Indicator honesty (step 91.5, item M113): a view_order failure —
    // a stale sort field after a rename — clears the sort state, so the
    // header never claims an order the rows do not follow.
    post_grid::apply_sort(app, tab, &columns, sort_intent, sort_stale);
    if let Some(column) = dialog_intent {
        app.open_filter_dialog(tab.id, column);
    }
    // The column's value list (phase 101, step 101.2; item M132): one
    // list request per frame, the event fills the window.
    if let Some(column) = value_list_intent
        && let Some(name) = columns.get(column)
    {
        app.dispatch(Command::ListColumnValues {
            table: tab.object_name.clone(),
            field: name.clone(),
        });
    }
    // A column move (phase 101, step 101.4; M132): display positions.
    if let Some((column, right)) = move_intent {
        let target = if right {
            column + 1
        } else {
            column.saturating_sub(1)
        };
        app.move_column(tab.id, columns.len(), column, target);
    }
    // The menu is open (step 87.2, item M103): queue its count reads —
    // duplicates answer from the map, one bounded read runs per frame.
    // A closed menu clears the marker, so the context stops cloning.
    if let Some((row, col)) = follow_menu_intent {
        follow::request_counts(app, tab, &columns, &slots, row, col);
    } else {
        app.clear_count_menu_tab();
    }
    app.poll_referenced_counts();
    if builder_open_intent {
        app.open_filter_builder(tab);
    }
    if let Some((row, col, index)) = follow_intent {
        // The follow reads the row image (the slots map the display row
        // onto the cache row; staged rows carry their pending image).
        let slot = slots.get(row).copied().unwrap_or(row);
        let values = app.row_image(tab.id, slot).unwrap_or_default();
        follow::follow_ui(app, tab, &columns, values, col, index);
    }
    match pending_edit {
        Some(EditIntent::Start { row, col }) => {
            let slot = slots.get(row).copied().unwrap_or(row);
            // Arming the editor collapses the selection onto the edited
            // cell (step 86.1, item M101).
            app.set_selection(tab.id, Selection::collapse(row, col));
            app.start_cell_edit(tab.id, row, slot, col);
        }
        Some(EditIntent::Commit { row, col }) => {
            let slot = slots.get(row).copied().unwrap_or(row);
            app.commit_cell_edit(tab.id, &tab.object_name, slot, col);
        }
        Some(EditIntent::Cancel) => app.cancel_cell_edit(tab.id),
        None => {}
    }
    if let Some(row) = delete_intent {
        let slot = slots.get(row).copied().unwrap_or(row);
        // Destructive-action confirmation through the dialog seam (step
        // 38.3, item M43; parked on a later frame, step 81.2, M97);
        // native dialogs speak the OS language. On an atomic-batch
        // driver the deletion stages into the edit buffer (step 85.2,
        // item H61) and removes nothing until the batch applies. The
        // ribbon's Delete Record shares this path (phase 135, M155).
        app.request_row_delete(tab, slot);
    }
    // Widths live in storage order; the display pass hands them back in
    // its own order (phase 101, step 101.4; M132).
    let mut storage_widths = widths.clone();
    for (display, &storage) in order.iter().enumerate() {
        storage_widths[storage] = widths[display];
    }
    app.set_column_widths(tab.id, storage_widths);
    if let Some(row) = selected {
        app.set_record_cursor(tab.id, row, row_count);
    }
    // The Escape path discards the active record's staged changes — it
    // addresses the buffer slot, not the (sorted) display row.
    let cursor_row = app.record_cursor(tab.id);
    let cursor_slot = slots.get(cursor_row).copied().unwrap_or(cursor_row);
    app.set_cursor_slot(tab.id, cursor_slot);
    trailing::trailing_ui(app, tab, row_count, ui);
    filter_dialog::filter_dialog_ui(app, tab, &columns, ui);
    filter_value::value_list_ui(app, ui.ctx());
    crate::find_replace::find_replace_ui(app, ui.ctx());
    filter_builder::filter_builder_ui(app, tab, &columns, ui);
    submit::submission_ui(app, tab, &columns, &kinds, ui);
    // The cell value viewer (step 86.4, item M102) rides the trailing
    // windows — after the in-place editor's commit, so a viewer Apply is
    // the newer intent and stages over it.
    value_viewer::value_viewer_ui(app, tab, &columns, &slots, ui);
}
