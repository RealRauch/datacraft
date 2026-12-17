//! The shared Access grid: teal header band, virtualized body, row
//! selector (step 6.1/6.2, items H22/H23; Access fidelity 12.5).
//! Paint-only glue over `datacraft_core::grid`; the header lives in
//! [`grid_header`], the filter row in [`filter_row`], the asterisk
//! new-record row in [`new_row`] and the post-pass in [`grid_intents`].

use eframe::egui;

use datacraft_core::grid::{
    DEFAULT_COLUMN_WIDTH, clamp_scroll_x, ensure_row_visible, frozen_column_x, scrolled_column_x,
    visible_scrolled_range,
};
use datacraft_core::selection::Selection;

use super::grid_keys::GridKeys;
use super::grid_model::{EditIntent, Grid, GridCallbacks};
use super::nav::nav_target;

use crate::theme::tokens;

/// Width of the row-selector column (Access's record selector).
pub(super) const SELECTOR_WIDTH: f32 = 48.0;

pub(crate) fn grid_ui<'a>(ui: &mut egui::Ui, grid: Grid<'a>, callbacks: GridCallbacks<'a>) {
    let GridCallbacks {
        on_select,
        mut on_selection,
        on_select_column,
        on_copy,
        on_paste,
        on_fill,
        on_clear,
        mut on_zoom,
        on_sort,
        on_freeze,
        on_delete,
        on_edit,
        on_filter_dialog,
        on_value_list,
        on_move_column,
        mut on_visible_rows,
        mut on_follow,
        mut on_follow_menu,
        filter_builder,
        on_field,
    } = callbacks;
    let Grid {
        metrics,
        columns,
        body,
        cursor,
        selection,
        widths,
        sort_orders,
        filters: grid_filters,
        follow_targets,
        follow_counts,
        id_salt,
        frozen,
        delete_reason,
        edit,
        edit_restricted,
        pending,
        locked,
        max_height,
        trailing_width,
        context_cell,
        context_header_col,
        keyboard_focus,
        filter_row,
        mut new_row,
    } = grid;
    let mut edit = edit;
    let frozen = frozen.min(widths.len());
    let filter_height = filter_row
        .as_ref()
        .map_or(0.0, |_| super::filter_row::FILTER_ROW_HEIGHT);
    // A submission in flight locks the grid (85.2, H61): cells keep their staged image.
    let edit_restricted = edit_restricted || locked;
    // Navigation gate and the frame's key intents (step 87.1, item M103).
    let (
        anchor_id,
        GridKeys {
            nav,
            select_all,
            copy,
            paste,
            fill,
            zoom_key,
            follow_key,
            clear_intent,
            delete_intent,
            keyboard_focus: anchor_focus,
        },
    ) = super::grid_keys::gated_keys(
        ui,
        &id_salt,
        body.len(),
        selection,
        edit_restricted,
        locked,
        delete_reason.is_none(),
    );
    if let Some(report) = keyboard_focus {
        *report = anchor_focus;
    }
    let focus_cell = selection.focus_cell();
    let viewport_height =
        (ui.available_height() - metrics.header_height - filter_height).max(metrics.row_height);
    let follow_target = nav
        .as_ref()
        .map(|(intent, _)| nav_target(*intent, cursor, body.len(), viewport_height, &metrics));

    // The header trails the body's live offset by one frame.
    let h_key = anchor_id.with("h-offset");
    let band_width = ui.available_width();
    let (total_width, frozen_total) = super::grid_header::header_band(
        ui,
        &metrics,
        columns,
        widths,
        sort_orders,
        h_key,
        super::grid_header::HeaderBand {
            frozen,
            band_width,
            sort: on_sort,
            freeze: on_freeze,
            filter_dialog: on_filter_dialog,
            value_list: on_value_list,
            move_column: on_move_column,
            filter_builder,
            select_column: on_select_column,
            filters: grid_filters,
            selection,
            field_op: on_field,
            trailing_width,
            context_header_col,
        },
    );
    let body_viewport = (ui.available_width() - SELECTOR_WIDTH).max(0.0);
    if let Some(mut row) = filter_row {
        let header_scroll_x = ui.ctx().data(|d| d.get_temp::<f32>(h_key)).unwrap_or(0.0);
        super::filter_row::filter_row_ui(
            ui,
            columns,
            widths,
            frozen,
            band_width,
            header_scroll_x,
            &mut row,
        );
    }
    let font = egui::TextStyle::Body.resolve(ui.style());
    let tokens = tokens(ui.visuals());
    // Loaded bounds for the selection's containment checks (step 86.1, M101).
    let body_row_total = body.len();
    let col_total = columns.len();
    let mut clicked_row = None;
    let mut delete_row: Option<usize> = delete_intent.then(|| cursor.min(body.len() - 1));
    let mut edit_intent: Option<EditIntent> = None;
    // Deterministic id of the body scroll area (the row pass reproduces it).
    let body_id = ui.make_persistent_id(egui::IdSalt::new(&id_salt));
    let focus_col = selection.focus_cell().col;
    let extend_nav = nav.map(|(_, extend)| extend).unwrap_or(false);
    // Height policy (91.2, M110): fill the host height or cap an embedder's bound.
    let mut scroll_area = match max_height {
        Some(bound) => egui::ScrollArea::both()
            .auto_shrink([false, true])
            .max_height(bound)
            .id_salt(&id_salt),
        None => egui::ScrollArea::both()
            .auto_shrink([false, false])
            .id_salt(&id_salt),
    };
    if let Some(target) = follow_target {
        let offset = ui
            .ctx()
            .data(|data| data.get_temp::<f32>(anchor_id.with("offset")))
            .unwrap_or(0.0);
        scroll_area = scroll_area.vertical_scroll_offset(ensure_row_visible(
            offset,
            viewport_height,
            target,
            body.len(),
            &metrics,
        ));
    }
    let visual_rows = body.len() + usize::from(new_row.is_some());
    let out = scroll_area.show_rows(ui, metrics.row_height, visual_rows, |ui, range| {
        // The visible row range, reported for a windowed row source (M132).
        if let Some(callback) = on_visible_rows.as_mut() {
            callback(range.start, range.end);
        }
        // Live horizontal offset of this frame (clamped, as egui applies it).
        let scroll_x = egui::scroll_area::State::load(ui.ctx(), body_id)
            .map(|state| clamp_scroll_x(state.clamped_offset().x, total_width, body_viewport))
            .unwrap_or(0.0);
        let widths_read: &[f32] = &*widths;
        for row_idx in range {
            if let Some(row) = new_row.as_mut()
                && row_idx == body_row_total
            {
                ui.push_id("newrow", |ui| {
                    super::new_row::new_row_slot(
                        ui,
                        total_width,
                        super::new_row::NewRowPaint {
                            columns,
                            widths: widths_read,
                            frozen,
                            frozen_total,
                            scroll_x,
                            body_viewport,
                            row_height: metrics.row_height,
                            tokens,
                            font: &font,
                        },
                        row,
                    );
                });
                continue;
            }
            let is_cursor = row_idx == cursor.min(body.len().saturating_sub(1));
            if row_idx % 2 == 1 {
                let band = egui::Rect::from_min_size(
                    ui.cursor().min,
                    egui::vec2(SELECTOR_WIDTH + total_width, metrics.row_height),
                );
                ui.painter().rect_filled(band, 0.0, tokens.chrome);
            }
            ui.push_id(format!("row{row_idx}"), |ui| {
                // One full-width row slot with computed cell positions.
                let (row_rect, _) = ui.allocate_exact_size(
                    egui::vec2(SELECTOR_WIDTH + total_width, metrics.row_height),
                    egui::Sense::hover(),
                );
                let origin = row_rect.left_top();
                let row_h = metrics.row_height;
                super::row_chrome::paint_row_chrome(
                    ui,
                    super::row_chrome::RowChrome {
                        row_rect,
                        row_idx,
                        is_cursor,
                        pending_row: pending.get(row_idx),
                        delete_reason: delete_reason.as_ref(),
                        locked,
                        tokens,
                        font: &font,
                        scroll_x,
                        row_h,
                    },
                    &mut clicked_row,
                    &mut delete_row,
                );
                // Painted cell: the AccessKit label for the headless suite (T5)
                // plus the ink separator. An editable source senses clicks:
                // select the record, then arm the editor (40.4, L23).
                let mut cell_ui = |ui: &mut egui::Ui, x: f32, col: usize, text: &str| {
                    let cell = egui::Rect::from_min_size(
                        origin + egui::vec2(x, 0.0),
                        egui::vec2(
                            widths_read
                                .get(col)
                                .copied()
                                .unwrap_or(DEFAULT_COLUMN_WIDTH),
                            row_h,
                        ),
                    );
                    let editing_here =
                        matches!(edit.as_ref(), Some(slot) if slot.row == row_idx && slot.col == col);
                    if editing_here {
                        let Some(slot) = edit.as_mut() else {
                            return;
                        };
                        let editor_id = ui.scope_id().with(("editor", row_idx, col));
                        let is_new = ui.ctx().read_response(editor_id).is_none();
                        let width = widths_read
                            .get(col)
                            .copied()
                            .unwrap_or(DEFAULT_COLUMN_WIDTH);
                        let response = ui.put(
                            cell,
                            egui::TextEdit::singleline(slot.buffer)
                                .id(editor_id)
                                .desired_width(width)
                                .font(egui::TextStyle::Body)
                                // The column name doubles as the editor's
                                // accessible name (the new-record row's
                                // pattern) — the suite asserts on it.
                                .hint_text(
                                    columns.get(col).map(String::as_str).unwrap_or_default(),
                                ),
                        );
                        if is_new {
                            response.request_focus();
                        }
                        let (enter, esc) = ui.input(|i| {
                            (
                                i.key_pressed(egui::Key::Enter),
                                i.key_pressed(egui::Key::Escape),
                            )
                        });
                        if response.has_focus() && (enter || esc) {
                            edit_intent = Some(if esc {
                                EditIntent::Cancel
                            } else {
                                EditIntent::Commit {
                                    row: row_idx,
                                    col,
                                }
                            });
                        } else if response.lost_focus() {
                            // Focus dropped without a key this frame
                            // (click-away): Escape drops focus in the
                            // same frame it is pressed, so `esc` still
                            // separates cancel from commit.
                            edit_intent = Some(if esc {
                                EditIntent::Cancel
                            } else {
                                EditIntent::Commit {
                                    row: row_idx,
                                    col,
                                }
                            });
                        }
                        return;
                    }
                    // Selected cells carry the faint accent wash under
                    // their text (step 86.1, item M101).
                    if selection.contains(row_idx, col, body_row_total, col_total) {
                        ui.painter()
                            .rect_filled(cell, 0.0, tokens.accent_faint);
                    }
                    ui.painter_at(cell).text(
                        cell.left_center() + egui::vec2(4.0, 0.0),
                        egui::Align2::LEFT_CENTER,
                        text,
                        font.clone(),
                        tokens.text,
                    );
                    // Staged cells carry the amber wash and outline (step
                    // 85.2, item H61) — a visual state only; the value is
                    // untouched until the batch applies.
                    if let Some(pending_row) = pending.get(row_idx)
                        && pending_row.changed.contains(&col)
                    {
                        ui.painter().rect_filled(
                            cell,
                            0.0,
                            tokens.pending.gamma_multiply(0.18),
                        );
                        ui.painter()
                            .rect_stroke(cell, 0.0, egui::Stroke::new(1.0, tokens.pending), egui::StrokeKind::Inside);
                    }
                    // Click sense on every grid: a read-only cell still
                    // offers zoom (step 86.4, item M102); the edit arm
                    // stays gated below.
                    let sense = egui::Sense::click();
                    let cell_id = ui.scope_id().with(("cell", row_idx, col));
                    let response = ui.interact(cell, cell_id, sense);
                    response.widget_info(|| {
                        egui::WidgetInfo::labeled(egui::Role::Label, true, text.to_owned())
                    });
                    ui.painter().line_segment(
                        [egui::pos2(cell.right(), cell.top()), cell.right_bottom()],
                        egui::Stroke::new(1.0, tokens.border),
                    );
                    // Zoom intents (step 86.4, item M102); see
                    // grid_cells — a zooming click never arms the editor.
                    // The keyboard's cell-menu request rides along
                    // (step 156.2, item M182): the focus cell's menu
                    // opens through the seam.
                    let keyboard_open =
                        context_cell && (focus_cell.row, focus_cell.col) == (row_idx, col);
                    let zoomed = super::grid_cells::cell_zoom_interactions(
                        ui,
                        &response,
                        row_idx,
                        col,
                        edit_restricted,
                        keyboard_open,
                        super::grid_cells::ZoomCallbacks {
                            on_zoom: &mut on_zoom,
                            follow_labels: follow_targets
                                .get(col)
                                .map(Vec::as_slice)
                                .unwrap_or(&[]),
                            follow_counts,
                            on_follow: &mut on_follow,
                            on_follow_menu: &mut on_follow_menu,
                        },
                    );
                    if zoomed {
                        return;
                    }
                    if response.clicked() {
                        // Selection intents (step 86.1, item M101): a plain
                        // click collapses onto the cell (the anchor),
                        // Shift+click extends; the editor arms only on a
                        // plain click into the cursor row.
                        let shift = ui.input(|i| i.modifiers.shift);
                        if let Some(callback) = on_selection.as_mut() {
                            let new_selection = if shift {
                                selection.extend_to_cell(row_idx, col)
                            } else {
                                Selection::collapse(row_idx, col)
                            };
                            callback(new_selection);
                        }
                        clicked_row = Some(row_idx);
                        if !shift
                            && is_cursor
                            && edit.is_none()
                            && !edit_restricted
                        {
                            edit_intent = Some(EditIntent::Start {
                                row: row_idx,
                                col,
                            });
                        }
                    }
                };
                let row = &body[row_idx];
                for col in 0..frozen {
                    let Some(text) = row.get(col) else { continue };
                    cell_ui(
                        ui,
                        SELECTOR_WIDTH + frozen_column_x(col, widths_read, scroll_x),
                        col,
                        text,
                    );
                }
                for col in visible_scrolled_range(scroll_x, body_viewport, widths_read, frozen) {
                    let Some(text) = row.get(col) else { continue };
                    cell_ui(
                        ui,
                        SELECTOR_WIDTH
                            + frozen_total
                            + scrolled_column_x(col, widths_read, frozen, scroll_x),
                        col,
                        text,
                    );
                }
                super::header::paint_row_chrome(
                    ui.painter(),
                    row_rect,
                    SELECTOR_WIDTH + frozen_total,
                    frozen > 0,
                    is_cursor,
                    tokens,
                );
            });
        }
    });
    ui.ctx().data_mut(|data| {
        let offset = out.state.clamped_offset();
        data.insert_temp(anchor_id.with("offset"), offset.y);
        data.insert_temp(h_key, offset.x);
    });
    super::grid_intents::finish_grid_pass(
        ui,
        out.inner_rect,
        anchor_id,
        super::grid_intents::GridFinish {
            selection,
            body_len: body.len(),
            columns_len: columns.len(),
            follow_targets,
            follow_target,
            extend_nav,
            focus_col,
            select_all,
            copy,
            paste,
            fill,
            clear_intent,
            zoom_key,
            follow_key,
            clicked_row,
            delete_row,
            edit_intent,
            on_selection,
            on_copy,
            on_paste,
            on_fill,
            on_clear,
            on_zoom,
            on_follow,
            on_select,
            on_delete,
            on_edit,
        },
    );
}
