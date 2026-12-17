//! The datasheet's inline per-column filter row (phase 162, step 162.1;
//! item M189): one single-line input under every column header, aligned
//! with the frozen and scrolled column placement. Confirming a criterion
//! (Enter or focus loss) dispatches the existing `SetTableFilter` path;
//! clearing the input removes that column's filter. The row is
//! session-only presentation state.

use eframe::egui;

use datacraft_core::command::Command;
use datacraft_core::grid::{
    DEFAULT_COLUMN_WIDTH, frozen_column_x, frozen_width, scrolled_column_x, visible_scrolled_range,
};
use datacraft_core::snapshot::TabSnapshot;

use super::grid::SELECTOR_WIDTH;
use super::grid_model::FilterRow;
use crate::app::App;
use crate::i18n::tr;
use crate::theme::tokens;

/// Height of the filter band below the header.
pub(super) const FILTER_ROW_HEIGHT: f32 = 22.0;

/// Seeds the row from each field's unconfirmed draft or live criteria.
pub(super) fn seed_cells(app: &App, tab: &TabSnapshot, columns: &[String]) -> Vec<String> {
    columns
        .iter()
        .map(|field| {
            app.filter_row_draft(tab.id, field)
                .unwrap_or_else(|| tab.filters.get(field).cloned().unwrap_or_default())
        })
        .collect()
}

/// Applies one frame's confirmed filter intent and keeps the drafts of
/// the untouched inputs in sync with the live tab state.
pub(super) fn finish(
    app: &mut App,
    tab: &TabSnapshot,
    columns: &[String],
    cells: &[String],
    intent: Option<(usize, Option<String>)>,
) {
    let committed = intent.as_ref().map(|(column, _)| *column);
    if let Some((column, criteria)) = intent
        && let Some(field) = columns.get(column)
    {
        let criteria = criteria.filter(|text| !text.trim().is_empty());
        app.dispatch(Command::SetTableFilter {
            table: tab.object_name.clone(),
            field: field.clone(),
            criteria,
        });
        app.clear_filter_row_draft(tab.id, field);
    }
    for (column, field) in columns.iter().enumerate() {
        if committed == Some(column) {
            continue;
        }
        let Some(cell) = cells.get(column) else {
            continue;
        };
        let live = tab.filters.get(field).map(String::as_str).unwrap_or("");
        if cell == live {
            app.clear_filter_row_draft(tab.id, field);
        } else {
            app.set_filter_row_draft(tab.id, field, cell.clone());
        }
    }
}

/// Paints the filter row and reports one confirmed criterion per frame.
pub(super) fn filter_row_ui(
    ui: &mut egui::Ui,
    columns: &[String],
    widths: &[f32],
    frozen: usize,
    band_width: f32,
    scroll_x: f32,
    row: &mut FilterRow<'_>,
) {
    let band_h = FILTER_ROW_HEIGHT;
    let band_width = band_width.max(SELECTOR_WIDTH);
    let tokens = tokens(ui.visuals());
    let (band, _) = ui.allocate_exact_size(egui::vec2(band_width, band_h), egui::Sense::hover());
    let origin = band.left_top();
    ui.painter().rect_filled(band, 0.0, tokens.panel);
    ui.painter().line_segment(
        [band.left_bottom(), band.right_bottom()],
        egui::Stroke::new(1.0, tokens.border),
    );
    let frozen_total = frozen_width(widths, frozen.min(columns.len()));
    let body_viewport = (band_width - SELECTOR_WIDTH).max(0.0);
    let mut pending: Option<(usize, Option<String>)> = None;
    let scope = ui.scope_id();
    {
        let mut paint_cell = |ui: &mut egui::Ui, x: f32, col: usize| {
            let Some(name) = columns.get(col) else {
                return;
            };
            let width = widths.get(col).copied().unwrap_or(DEFAULT_COLUMN_WIDTH);
            let rect = egui::Rect::from_min_size(
                origin + egui::vec2(x + 1.0, 1.0),
                egui::vec2((width - 2.0).max(1.0), band_h - 2.0),
            );
            let live = row.live.get(name).cloned().unwrap_or_default();
            let Some(cell) = row.cells.get_mut(col) else {
                return;
            };
            let id = scope.with(("filter-row", col));
            let response = ui.put(
                rect,
                egui::TextEdit::singleline(cell)
                    .id(id)
                    .font(egui::TextStyle::Small)
                    .hint_text(tr("Filter {field}", &[("field", name)]))
                    .desired_width(rect.width()),
            );
            crate::layout_probe::record(&format!("datasheet.filter.{name}"), response.rect);
            let (enter, escape) = ui.input(|i| {
                (
                    i.key_pressed(egui::Key::Enter),
                    i.key_pressed(egui::Key::Escape),
                )
            });
            let commit = |cell: &str| {
                if cell.trim().is_empty() {
                    None
                } else {
                    Some(cell.to_owned())
                }
            };
            if (response.has_focus() && (enter || escape)) || response.lost_focus() {
                if escape {
                    *cell = live;
                } else {
                    pending = Some((col, commit(cell)));
                }
            }
        };

        let frozen_rect = egui::Rect::from_min_max(
            origin,
            egui::pos2(origin.x + SELECTOR_WIDTH + frozen_total, band.bottom()),
        );
        let mut frozen_ui = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(frozen_rect)
                .id_salt("datasheet.filter.frozen"),
        );
        frozen_ui.set_clip_rect(frozen_rect.intersect(ui.clip_rect()));
        for col in 0..frozen.min(columns.len()) {
            let x = SELECTOR_WIDTH + frozen_column_x(col, widths, 0.0);
            paint_cell(&mut frozen_ui, x, col);
        }

        let scrolled_rect = egui::Rect::from_min_max(
            egui::pos2(origin.x + SELECTOR_WIDTH + frozen_total, origin.y),
            band.right_bottom(),
        );
        if scrolled_rect.width() > 0.0 {
            let mut scrolled_ui = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(scrolled_rect)
                    .id_salt("datasheet.filter.scrolled"),
            );
            scrolled_ui.set_clip_rect(scrolled_rect.intersect(ui.clip_rect()));
            for col in visible_scrolled_range(scroll_x, body_viewport, widths, frozen) {
                if col >= columns.len() {
                    break;
                }
                let x = SELECTOR_WIDTH
                    + frozen_total
                    + scrolled_column_x(col, widths, frozen, scroll_x);
                paint_cell(&mut scrolled_ui, x, col);
            }
        }
    }
    if let Some((column, criteria)) = pending {
        (row.commit)(column, criteria);
    }
}

#[cfg(test)]
mod tests {
    /// The filter input's accessible hint names the field in both
    /// languages (phase 162, item M189).
    #[test]
    fn the_filter_hint_names_the_field_in_both_languages() {
        use crate::i18n::{Lang, lang_lock, set_lang, tr};
        let _guard = lang_lock();
        set_lang(Lang::English);
        assert_eq!(tr("Filter {field}", &[("field", "Id")]), "Filter Id");
        set_lang(Lang::German);
        assert_eq!(tr("Filter {field}", &[("field", "Id")]), "Filter Id");
        set_lang(Lang::English);
    }
}
