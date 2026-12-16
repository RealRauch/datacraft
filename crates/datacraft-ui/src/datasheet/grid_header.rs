//! The grid's header band (phase 127 split, L30): builds the `HeaderPass`
//! from the frame's callbacks, paints the band and returns the total and
//! frozen widths the body shares. Kept out of `grid.rs` for the file-size
//! gate.

use eframe::egui;

use datacraft_core::grid::{GridMetrics, frozen_width};
use datacraft_core::qbe::SortOrder;
use datacraft_core::selection::Selection;

use super::header::{HeaderPass, header_ui};
use super::post_grid::FieldOp;

/// The header band's callbacks and state.
pub(super) struct HeaderBand<'a> {
    /// Frozen leading columns.
    pub frozen: usize,
    /// Band width in points (the ui's available width).
    pub band_width: f32,
    /// Sort intent.
    pub sort: Option<&'a mut dyn FnMut(usize, SortOrder)>,
    /// Freeze intent.
    pub freeze: Option<&'a mut dyn FnMut(usize)>,
    /// Column filter dialog intent.
    pub filter_dialog: Option<&'a mut dyn FnMut(usize)>,
    /// Value list intent.
    pub value_list: Option<&'a mut dyn FnMut(usize)>,
    /// Column move intent.
    pub move_column: Option<&'a mut dyn FnMut(usize, bool)>,
    /// Filter builder opener.
    pub filter_builder: Option<&'a mut dyn FnMut()>,
    /// Column selection intent.
    pub select_column: Option<&'a mut dyn FnMut(usize, bool)>,
    /// Active filters by field name.
    pub filters: &'a std::collections::BTreeMap<String, String>,
    /// The tab's current selection.
    pub selection: &'a Selection,
    /// The field operation (rename/add) intent.
    pub field_op: Option<&'a mut dyn FnMut(FieldOp)>,
    /// Width of the trailing "Click to Add" cell.
    pub trailing_width: Option<f32>,
    /// The keyboard's header-menu request (step 156.2, item M182): the
    /// named column's header menu opens this frame.
    pub context_header_col: Option<usize>,
}

/// Paints the header for `columns`; returns `(total_width, frozen_total)`.
/// The horizontal offset trails the body's by one frame (the body's scroll
/// area is the single source, the header only mirrors it).
pub(super) fn header_band(
    ui: &mut egui::Ui,
    metrics: &GridMetrics,
    columns: &[String],
    widths: &mut [f32],
    sort_orders: &[SortOrder],
    scroll_key: egui::Id,
    band: HeaderBand<'_>,
) -> (f32, f32) {
    let header_scroll_x = ui
        .ctx()
        .data(|data| data.get_temp::<f32>(scroll_key))
        .unwrap_or(0.0);
    let mut header = HeaderPass {
        scroll_x: header_scroll_x,
        frozen: band.frozen,
        band_width: band.band_width,
        sort: band.sort,
        freeze: band.freeze,
        filter_dialog: band.filter_dialog,
        value_list: band.value_list,
        move_column: band.move_column,
        filter_builder: band.filter_builder,
        select_column: band.select_column,
        filters: band.filters,
        selection: band.selection,
        field_op: band.field_op,
        trailing_width: band.trailing_width,
        context_header_col: band.context_header_col,
    };
    header_ui(ui, metrics, columns, widths, sort_orders, &mut header);
    let total_width: f32 = widths.iter().sum::<f32>() + band.trailing_width.unwrap_or(0.0);
    (total_width, frozen_width(widths, band.frozen))
}
