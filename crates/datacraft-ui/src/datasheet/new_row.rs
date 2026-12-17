//! The datasheet's Access-style asterisk new-record row inside the grid
//! viewport (phase 162, step 162.3; item M190).
//!
//! Rendered as the last grid row after the displayed records (first in an
//! empty body): the "*" selector confirms through the existing
//! `insert_new_row` path, Enter in any editable cell does the same, and
//! AutoNumber, read-only and submission-in-flight gates disable the cells
//! before input.

use eframe::egui;

use datacraft_core::grid::{
    DEFAULT_COLUMN_WIDTH, frozen_column_x, scrolled_column_x, visible_scrolled_range,
};
use datacraft_core::snapshot::TabSnapshot;

use super::grid::SELECTOR_WIDTH;
use super::grid_model::NewRow;
use crate::app::App;
use crate::i18n::t;
use crate::theme::Tokens;

/// AutoNumber flags per displayed column (phase 162, item M190).
pub(super) fn autonumber_columns(app: &App, tab: &TabSnapshot, columns: &[String]) -> Vec<bool> {
    app.snapshot()
        .database
        .as_ref()
        .and_then(|db| {
            db.tables
                .iter()
                .find(|table| table.name.eq_ignore_ascii_case(&tab.object_name))
        })
        .map(|table| {
            columns
                .iter()
                .map(|name| {
                    table
                        .fields
                        .iter()
                        .find(|field| field.name.eq_ignore_ascii_case(name))
                        .is_some_and(|field| {
                            matches!(field.kind, datacraft_core::schema::FieldKind::AutoNumber(_))
                        })
                })
                .collect()
        })
        .unwrap_or_else(|| vec![false; columns.len()])
}

/// The disabled hover reason of the new-record row, if any (M190): the
/// capability reason wins over the submission-in-flight note.
pub(super) fn disabled_hover(
    restriction: Option<&datacraft_core::availability::DisabledReason>,
    submission_open: bool,
) -> Option<String> {
    match (restriction, submission_open) {
        (Some(reason), _) => Some(crate::availability::reason_text(reason).to_owned()),
        (None, true) => {
            Some(t("A submission is in flight — apply or discard it first.").to_owned())
        }
        (None, false) => None,
    }
}

/// Paint inputs of one new-record row slot.
pub(super) struct NewRowPaint<'a> {
    pub columns: &'a [String],
    pub widths: &'a [f32],
    pub frozen: usize,
    pub frozen_total: f32,
    pub scroll_x: f32,
    pub body_viewport: f32,
    pub row_height: f32,
    pub tokens: &'a Tokens,
    pub font: &'a egui::FontId,
}

/// Allocates and paints one new-record row slot inside the body.
pub(super) fn new_row_slot(
    ui: &mut egui::Ui,
    total_width: f32,
    paint: NewRowPaint<'_>,
    row: &mut NewRow<'_>,
) {
    let (row_rect, _) = ui.allocate_exact_size(
        egui::vec2(SELECTOR_WIDTH + total_width, paint.row_height),
        egui::Sense::hover(),
    );
    new_row_ui(ui, row_rect, paint, row);
}

/// Paints the trailing asterisk row and reports the add intent.
pub(super) fn new_row_ui(
    ui: &mut egui::Ui,
    row_rect: egui::Rect,
    paint: NewRowPaint<'_>,
    row: &mut NewRow<'_>,
) {
    let NewRowPaint {
        columns,
        widths,
        frozen,
        frozen_total,
        scroll_x,
        body_viewport,
        row_height,
        tokens,
        font,
    } = paint;
    crate::layout_probe::record("datasheet.new_row_cells", row_rect);
    ui.painter().rect_filled(row_rect, 0.0, tokens.panel);
    ui.painter().line_segment(
        [row_rect.left_top(), row_rect.right_top()],
        egui::Stroke::new(1.0, tokens.border),
    );
    let origin = row_rect.left_top();
    let selector_rect = egui::Rect::from_min_size(
        origin + egui::vec2(scroll_x, 0.0),
        egui::vec2(SELECTOR_WIDTH, row_height),
    );
    let selector_id = ui.scope_id().with("newrow.selector");
    let sense = if row.disabled {
        egui::Sense::hover()
    } else {
        egui::Sense::click()
    };
    let selector = ui.interact(selector_rect, selector_id, sense);
    selector.widget_info(|| {
        egui::WidgetInfo::labeled(egui::Role::Button, !row.disabled, t("Add record"))
    });
    ui.painter()
        .rect_filled(selector_rect, 0.0, tokens.accent_faint);
    ui.painter().text(
        selector_rect.center(),
        egui::Align2::CENTER_CENTER,
        "*",
        font.clone(),
        if row.disabled {
            tokens.text_disabled
        } else {
            tokens.accent_text
        },
    );
    let selector = match row.disabled_hover.as_deref() {
        Some(hover) => selector.on_hover_text(hover),
        None => selector.on_hover_text(t(
            "Empty cells are Null; AutoNumber cells reject input — the engine assigns the value.",
        )),
    };
    let mut add = selector.clicked() && !row.disabled;

    let scope = ui.scope_id();
    {
        let mut paint_cell = |ui: &mut egui::Ui, x: f32, col: usize| {
            let Some(name) = columns.get(col) else {
                return;
            };
            let width = widths.get(col).copied().unwrap_or(DEFAULT_COLUMN_WIDTH);
            let cell_rect = egui::Rect::from_min_size(
                origin + egui::vec2(x, 0.0),
                egui::vec2(width, row_height),
            );
            let Some(cell) = row.cells.get_mut(col) else {
                return;
            };
            let autonumber = row.autonumber.get(col).copied().unwrap_or(false);
            let enabled = !row.disabled && !autonumber;
            let id = scope.with(("newrow.cell", col));
            let edit = egui::TextEdit::singleline(cell)
                .id(id)
                .font(egui::TextStyle::Body)
                .hint_text(name.as_str())
                .desired_width((width - 4.0).max(1.0));
            let edit_ui = egui::UiBuilder::new()
                .max_rect(cell_rect)
                .id_salt(("newrow.cell.slot", col))
                .layout(egui::Layout::left_to_right(egui::Align::Center));
            let response = ui
                .scope_builder(edit_ui, |ui| ui.add_enabled(enabled, edit))
                .inner;
            crate::layout_probe::record(&format!("datasheet.newrow.cell.{name}"), response.rect);
            if autonumber && !row.disabled {
                crate::layout_probe::record("datasheet.newrow.autonumber_gate", response.rect);
                let _ =
                    response.on_hover_text(t("Input is rejected — the engine assigns the value."));
            } else if let Some(hover) = row.disabled_hover.as_deref() {
                let _ = response.on_hover_text(hover);
            } else if (response.has_focus() || response.lost_focus())
                && ui.input(|i| i.key_pressed(egui::Key::Enter))
            {
                add = true;
            }
            ui.painter().line_segment(
                [cell_rect.right_top(), cell_rect.right_bottom()],
                egui::Stroke::new(1.0, tokens.border),
            );
        };
        for col in 0..frozen.min(columns.len()) {
            let x = SELECTOR_WIDTH + frozen_column_x(col, widths, scroll_x);
            paint_cell(ui, x, col);
        }
        for col in visible_scrolled_range(scroll_x, body_viewport, widths, frozen) {
            if col >= columns.len() {
                break;
            }
            let x =
                SELECTOR_WIDTH + frozen_total + scrolled_column_x(col, widths, frozen, scroll_x);
            paint_cell(ui, x, col);
        }
    }
    if add {
        (row.add)();
    }
}

#[cfg(test)]
mod tests {
    /// The AutoNumber hint names the contract (step 91.6, item M114): the
    /// English key resolves in both catalogs (kept with the new-record row
    /// after the M190 move into the grid).
    #[test]
    fn the_autonumber_hint_names_the_contract_in_both_languages() {
        use crate::i18n::{Lang, lang_lock, set_lang, t};
        let _guard = lang_lock();
        const KEY: &str =
            "Empty cells are Null; AutoNumber cells reject input — the engine assigns the value.";
        set_lang(Lang::English);
        assert!(t(KEY).contains("reject input"), "{}", t(KEY));
        set_lang(Lang::German);
        assert!(t(KEY).contains("lehnen Eingaben ab"), "{}", t(KEY));
        set_lang(Lang::English);
    }
}
