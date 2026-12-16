//! The grid's header band (step 6.2; freeze actions step 40.2, item M39).
//!
//! Painted over one viewport-bounded band: the cells sit at computed
//! positions — frozen ones pinned, scrolled ones offset against the
//! body's mirrored offset. The context menu carries the sort and freeze
//! affordances. Split from `grid.rs` for the file-size gate.

use eframe::egui;

use datacraft_core::grid::{
    DEFAULT_COLUMN_WIDTH, GridMetrics, frozen_column_x, frozen_width, resize_column,
    scrolled_column_x,
};
use datacraft_core::qbe::SortOrder;
use datacraft_core::selection::Selection;

use super::grid::SELECTOR_WIDTH;
use crate::i18n::{t, tr};
use crate::theme::tokens;

/// Width of a column-separator drag handle.
const HANDLE_WIDTH: f32 = 5.0;

/// The header's scroll mirror and its callbacks (bundled to keep the
/// paint function's argument count at the lint limit): `scroll_x` is the
/// body's horizontal offset mirrored one frame later, `frozen` the
/// effective frozen-column count, `band_width` the viewport-bounded band
/// width (the band must never widen its container — that would defeat the
/// body's horizontal scroll); `sort` writes the QBE sort cell, `freeze`
/// sets the frozen count (0 = unfreeze all).
pub(super) struct HeaderPass<'a> {
    pub scroll_x: f32,
    pub frozen: usize,
    pub band_width: f32,
    pub sort: Option<&'a mut dyn FnMut(usize, SortOrder)>,
    pub freeze: Option<&'a mut dyn FnMut(usize)>,
    /// Column filter affordance (step 45.1, M55): opens the column's
    /// criteria dialog (the in-menu editor died on click — egui menus
    /// do not host text editing).
    pub filter_dialog: Option<&'a mut dyn FnMut(usize)>,
    /// Opens the column's value list (phase 101, step 101.2; item M132).
    pub value_list: Option<&'a mut dyn FnMut(usize)>,
    /// Moves a column one display position (phase 101, step 101.4; M132):
    /// `(column, right)` — the menu's accessible twin of the drag.
    pub move_column: Option<&'a mut dyn FnMut(usize, bool)>,
    /// The filter builder window (step 87.4, item M104): opens the
    /// tab-wide structured draft over the live criteria.
    pub filter_builder: Option<&'a mut dyn FnMut()>,
    /// Column selection through the header (step 86.1, item M101): the
    /// context menu's "Select Column" entry and a Shift+click extension
    /// report `(column, extend)`. A plain header click keeps sorting
    /// (step 21.4, U8).
    pub select_column: Option<&'a mut dyn FnMut(usize, bool)>,
    /// The tab's current selection - selected columns highlight their
    /// header (step 86.1, item M101).
    pub selection: &'a Selection,
    /// Active column filters by field name (step 69.6, item M84): the
    /// header paints a funnel glyph and names the criteria on hover.
    pub filters: &'a std::collections::BTreeMap<String, String>,
    /// Double-click (or the context item) on a column header, or the
    /// trailing "Click to Add" cell (phase 127, L69): the field operation
    /// the header reported.
    pub field_op: Option<&'a mut dyn FnMut(super::post_grid::FieldOp)>,
    /// Width of the trailing "Click to Add" cell (phase 127, L69).
    pub trailing_width: Option<f32>,
    /// The keyboard's header-menu request (step 156.2, item M182): the
    /// named column's header menu opens this frame.
    pub context_header_col: Option<usize>,
}

/// Header band: accent fill, column names with sort indicators, resize
/// handles on every right edge, the sort affordances and the freeze
/// actions (header context menu). Painted over one full-width band; the
/// cells sit at computed positions — frozen ones pinned, scrolled ones
/// offset against `pass.scroll_x` (the body's offset, mirrored one frame
/// later).
pub(super) fn header_ui(
    ui: &mut egui::Ui,
    metrics: &GridMetrics,
    columns: &[String],
    widths: &mut [f32],
    sort_orders: &[SortOrder],
    pass: &mut HeaderPass<'_>,
) {
    let tokens = tokens(ui.visuals());
    let font = egui::TextStyle::Body.resolve(ui.style());
    let scroll_x = pass.scroll_x;
    let frozen = pass.frozen;
    let sortable = pass.sort.is_some();
    let frozen_total = frozen_width(widths, frozen);
    let band_h = metrics.header_height;
    let mut pending_sort: Option<(usize, SortOrder)> = None;
    let mut pending_filter_builder = false;
    let mut pending_freeze: Option<usize> = None;
    let mut pending_filter_dialog: Option<usize> = None;
    let mut pending_value_list: Option<usize> = None;
    let mut pending_move: Option<(usize, bool)> = None;
    let mut pending_select_column: Option<(usize, bool)> = None;
    let mut pending_field: Option<super::post_grid::FieldOp> = None;
    // The band is viewport-bounded, never content-sized: a content-sized
    // band would widen the container ui and defeat the body's horizontal
    // scroll. Cells beyond the band are painted clipped.
    let band_width = pass.band_width.max(SELECTOR_WIDTH);
    let (band, _) = ui.allocate_exact_size(egui::vec2(band_width, band_h), egui::Sense::hover());
    let origin = band.left_top();
    let sel_rect = egui::Rect::from_min_size(
        origin + egui::vec2(scroll_x, 0.0),
        egui::vec2(SELECTOR_WIDTH, band_h),
    );
    ui.painter().rect_filled(sel_rect, 0.0, tokens.accent_fill);
    for (col, name) in columns.iter().enumerate() {
        let width = widths.get(col).copied().unwrap_or(DEFAULT_COLUMN_WIDTH);
        let x = if col < frozen {
            SELECTOR_WIDTH + frozen_column_x(col, widths, 0.0)
        } else {
            SELECTOR_WIDTH + frozen_total + scrolled_column_x(col, widths, frozen, scroll_x)
        };
        let cell_width = (width - HANDLE_WIDTH).max(1.0);
        let cell_rect =
            egui::Rect::from_min_size(origin + egui::vec2(x, 0.0), egui::vec2(cell_width, band_h));
        // Click sense so the context menu (freeze actions) opens on every
        // grid; on sortable grids the click also toggles the sort.
        let sense = egui::Sense::click();
        let cell_id = ui.scope_id().with(("header", col));
        let response = ui.interact(cell_rect, cell_id, sense);
        response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ColumnHeader, true, name));
        ui.painter().rect_filled(cell_rect, 0.0, tokens.accent_fill);
        // Selected columns highlight their header (step 86.1, item M101).
        if pass.selection.col_range(columns.len()).contains(&col) {
            ui.painter()
                .rect_filled(cell_rect, 0.0, tokens.accent_faint);
        }
        let order = sort_orders.get(col).copied().unwrap_or_default();
        ui.painter().text(
            cell_rect.left_center() + egui::vec2(4.0, 0.0),
            egui::Align2::LEFT_CENTER,
            name,
            font.clone(),
            tokens.on_accent,
        );
        // Sort caret: painted, not a font glyph (Inter has no U+25B2).
        if order != SortOrder::None {
            let cx = cell_rect.right() - 9.0;
            let cy = cell_rect.center().y;
            let points = if order == SortOrder::Ascending {
                vec![
                    egui::pos2(cx, cy - 3.5),
                    egui::pos2(cx - 4.0, cy + 2.5),
                    egui::pos2(cx + 4.0, cy + 2.5),
                ]
            } else {
                vec![
                    egui::pos2(cx, cy + 3.5),
                    egui::pos2(cx - 4.0, cy - 2.5),
                    egui::pos2(cx + 4.0, cy - 2.5),
                ]
            };
            ui.painter().add(egui::Shape::convex_polygon(
                points,
                tokens.on_accent,
                egui::Stroke::NONE,
            ));
        }
        // Filter indicator (step 69.6, item M84): a funnel glyph left of
        // the sort caret, plus the criteria in the hover text.
        if pass.filters.contains_key(name) {
            paint_filter_glyph(
                ui.painter(),
                cell_rect.right_center() + egui::vec2(-22.0, 0.0),
                tokens.on_accent,
            );
        }
        let response = match header_state(pass.filters, name, order) {
            Some(state) => response.on_hover_text(state),
            None => response,
        };
        // Two triggers (step 156.2, item M182): the secondary click and
        // the keyboard's Shift+F10/the Menu key at the selected column's
        // header open the same menu through the seam.
        let keyboard_open = pass.context_header_col == Some(col);
        crate::context_menu::context_menu(keyboard_open, &response, |ui| {
            if pass.select_column.is_some()
                && ui.selectable_label(false, t("Select Column")).clicked()
            {
                pending_select_column = Some((col, false));
                ui.close();
            }
            if pass.field_op.is_some() && ui.selectable_label(false, t("Rename Column…")).clicked()
            {
                pending_field = Some(super::post_grid::FieldOp::Rename(col));
                ui.close();
            }
            if sortable {
                for target in [SortOrder::Ascending, SortOrder::Descending, SortOrder::None] {
                    let text = match target {
                        SortOrder::Ascending => t("Sort Ascending"),
                        SortOrder::Descending => t("Sort Descending"),
                        SortOrder::None => t("Clear Sort"),
                    };
                    if ui.selectable_label(order == target, text).clicked() {
                        pending_sort = Some((col, target));
                        ui.close();
                    }
                }
            }
            if pass.filter_dialog.is_some() {
                ui.separator();
                if ui.selectable_label(false, t("Filter…")).clicked() {
                    pending_filter_dialog = Some(col);
                    ui.close();
                }
                // The value list (phase 101, step 101.2; item M132): the
                // column's distinct values, one click per pick.
                if pass.value_list.is_some()
                    && ui.selectable_label(false, t("Filter by Value…")).clicked()
                {
                    pending_value_list = Some(col);
                    ui.close();
                }
                // The structured builder (step 87.4, item M104): the
                // tab-wide draft over the live criteria.
                if pass.filter_builder.is_some()
                    && ui.selectable_label(false, t("Filter Builder")).clicked()
                {
                    pending_filter_builder = true;
                    ui.close();
                }
            }
            // Column order (phase 101, step 101.4; item M132): the drag
            // gesture's keyboard/agent twin.
            if pass.move_column.is_some() {
                ui.separator();
                if col > 0 && ui.selectable_label(false, t("Move Column Left")).clicked() {
                    pending_move = Some((col, false));
                    ui.close();
                }
                if col + 1 < columns.len()
                    && ui.selectable_label(false, t("Move Column Right")).clicked()
                {
                    pending_move = Some((col, true));
                    ui.close();
                }
            }
            if col >= frozen
                && ui
                    .selectable_label(false, t("Freeze Fields"))
                    .on_hover_text(t(
                        "Keep the leading columns pinned while the rest scrolls horizontally.",
                    ))
                    .clicked()
            {
                pending_freeze = Some(col + 1);
                ui.close();
            }
            if frozen > 0
                && ui
                    .selectable_label(false, t("Unfreeze All Fields"))
                    .on_hover_text(t("Release the pinned columns."))
                    .clicked()
            {
                pending_freeze = Some(0);
                ui.close();
            }
        });
        // Shift+click on a header extends the column selection from its
        // anchor (step 86.1, item M101); a plain click cycles the sort
        // (M150): ascending, descending, clear.
        if response.clicked() && !response.double_clicked() {
            if ui.input(|i| i.modifiers.shift) {
                pending_select_column = Some((col, true));
            } else if sortable {
                let next = match order {
                    SortOrder::None => SortOrder::Ascending,
                    SortOrder::Ascending => SortOrder::Descending,
                    SortOrder::Descending => SortOrder::None,
                };
                pending_sort = Some((col, next));
            }
        }
        if response.double_clicked() && pass.field_op.is_some() {
            pending_field = Some(super::post_grid::FieldOp::Rename(col));
        }
        let handle_rect = egui::Rect::from_min_size(
            origin + egui::vec2(x + cell_width, 0.0),
            egui::vec2(HANDLE_WIDTH, band_h),
        );
        let handle_id = ui.scope_id().with(("handle", col));
        let drag = ui.interact(handle_rect, handle_id, egui::Sense::drag());
        if drag.hovered() || drag.dragged() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
        }
        if drag.dragged()
            && let Some(width) = widths.get_mut(col)
        {
            *width = resize_column(*width, drag.drag_delta().x);
        }
        ui.painter().line_segment(
            [handle_rect.left_top(), handle_rect.left_bottom()],
            egui::Stroke::new(1.0, tokens.border),
        );
    }
    // The trailing "Click to Add" cell (phase 127, L69): a writable table's
    // datasheet offers the Access add-column affordance after the last
    // field. It scrolls with the columns and opens the add-field dialog.
    if let Some(width) = pass.trailing_width {
        let x = SELECTOR_WIDTH
            + frozen_total
            + scrolled_column_x(columns.len(), widths, frozen, scroll_x);
        let rect = egui::Rect::from_min_size(
            origin + egui::vec2(x, 0.0),
            egui::vec2((width - HANDLE_WIDTH).max(1.0), band_h),
        );
        let response = ui.interact(
            rect,
            ui.scope_id().with("header-add-field"),
            egui::Sense::click(),
        );
        response
            .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, t("Click to Add")));
        ui.painter().rect_filled(rect, 0.0, tokens.accent_faint);
        ui.painter().text(
            rect.left_center() + egui::vec2(6.0, 0.0),
            egui::Align2::LEFT_CENTER,
            t("Click to Add"),
            font.clone(),
            tokens.on_accent,
        );
        if response.clicked() {
            pending_field = Some(super::post_grid::FieldOp::Add);
        }
    }
    // The frozen boundary (step 91.6, item L54): a stronger separator
    // after the last frozen column, visible without opening the menu;
    // its rect rides the layout probe.
    if frozen > 0 {
        let rect = egui::Rect::from_min_size(
            origin + egui::vec2(SELECTOR_WIDTH + frozen_total, 0.0),
            egui::vec2(2.0, band_h),
        );
        ui.painter().rect_filled(rect, 0.0, tokens.accent);
        crate::layout_probe::record("datasheet.frozen_boundary", rect);
    }
    if let Some((col, order)) = pending_sort
        && let Some(callback) = pass.sort.as_mut()
    {
        callback(col, order);
    }
    if let Some((column, extend)) = pending_select_column
        && let Some(callback) = pass.select_column.as_mut()
    {
        callback(column, extend);
    }
    if let Some(count) = pending_freeze
        && let Some(callback) = pass.freeze.as_mut()
    {
        callback(count);
    }
    if let Some(column) = pending_filter_dialog
        && let Some(callback) = pass.filter_dialog.as_mut()
    {
        callback(column);
    }
    if let Some(column) = pending_value_list
        && let Some(callback) = pass.value_list.as_mut()
    {
        callback(column);
    }
    if let Some((column, right)) = pending_move
        && let Some(callback) = pass.move_column.as_mut()
    {
        callback(column, right);
    }
    if pending_filter_builder && let Some(callback) = pass.filter_builder.as_mut() {
        callback();
    }
    if let Some(op) = pending_field
        && let Some(callback) = pass.field_op.as_mut()
    {
        callback(op);
    }
}

/// The header's hover state text: the column's filter criteria and sort
/// direction, one per line (step 69.6, item M84). `None` for an untouched
/// column.
fn header_state(
    filters: &std::collections::BTreeMap<String, String>,
    name: &str,
    order: SortOrder,
) -> Option<String> {
    let filter = filters
        .get(name)
        .map(|criteria| tr("Filter: {criteria}", &[("criteria", criteria)]));
    let sort = match order {
        SortOrder::Ascending => Some(t("Sorted ascending")),
        SortOrder::Descending => Some(t("Sorted descending")),
        SortOrder::None => None,
    };
    match (filter, sort) {
        (Some(filter), Some(sort)) => Some(format!("{filter}\n{sort}")),
        (Some(filter), None) => Some(filter),
        (None, Some(sort)) => Some(sort.to_owned()),
        (None, None) => None,
    }
}

/// A small funnel glyph (painted, not a font glyph — the shipped font set
/// has no filter symbol; H53's tofu incident). Step 69.6, item M84.
fn paint_filter_glyph(painter: &egui::Painter, center: egui::Pos2, ink: egui::Color32) {
    for (index, dy) in [-3.0, 0.0, 3.0].iter().enumerate() {
        let half = 4.5 - index as f32 * 1.3;
        painter.line_segment(
            [
                egui::pos2(center.x - half, center.y + dy),
                egui::pos2(center.x + half, center.y + dy),
            ],
            egui::Stroke::new(1.5, ink),
        );
    }
}

/// Row chrome shared by the header and body paint passes (the frozen
/// boundary extracted for the L30 split): the stronger separator after
/// the last frozen column (step 91.6, item L54) and the cursor-row wash
/// with its accent marker.
pub(super) fn paint_row_chrome(
    painter: &egui::Painter,
    row_rect: egui::Rect,
    boundary_x: f32,
    boundary: bool,
    cursor: bool,
    tokens: &crate::theme::Tokens,
) {
    if boundary {
        painter.rect_filled(
            egui::Rect::from_min_size(
                row_rect.left_top() + egui::vec2(boundary_x, 0.0),
                egui::vec2(2.0, row_rect.height()),
            ),
            0.0,
            tokens.accent,
        );
    }
    if cursor {
        painter.rect_filled(row_rect, 0.0, tokens.accent_faint);
        let marker =
            egui::Rect::from_min_size(row_rect.left_top(), egui::vec2(3.0, row_rect.height()));
        painter.rect_filled(marker, 0.0, tokens.accent);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    /// Step 69.6 (item M84): the hover text names the column's filter
    /// criteria and sort direction; an untouched column names nothing.
    /// The assertion reads the process-wide language, so the test holds
    /// the language lock and pins English (F20 — a parallel language
    /// test flipped the global and the label rendered German on CI).
    #[test]
    fn the_header_names_its_filter_and_sort_state() {
        let _guard = crate::i18n::lang_lock();
        crate::i18n::set_lang(crate::i18n::Lang::English);
        let empty = BTreeMap::new();
        assert_eq!(header_state(&empty, "Id", SortOrder::None), None);
        assert_eq!(
            header_state(&empty, "Id", SortOrder::Ascending).as_deref(),
            Some("Sorted ascending")
        );

        let mut filters = BTreeMap::new();
        filters.insert("Id".to_owned(), "> 1".to_owned());
        assert_eq!(
            header_state(&filters, "Id", SortOrder::None).as_deref(),
            Some("Filter: > 1")
        );
        assert_eq!(
            header_state(&filters, "Id", SortOrder::Descending).as_deref(),
            Some("Filter: > 1\nSorted descending")
        );
        assert_eq!(header_state(&filters, "Name", SortOrder::None), None);
        crate::i18n::set_lang(crate::i18n::Lang::English);
    }
}
