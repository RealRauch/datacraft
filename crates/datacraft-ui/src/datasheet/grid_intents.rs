//! The grid's post-scroll intent pass (phase 162 split, L30): keyboard
//! navigation, selection, clipboard, zoom/follow and delete/edit callbacks
//! after the body scroll area painted. Moved out of `grid.rs` for the
//! file-size gate.

use eframe::egui;

use datacraft_core::selection::Selection;

use super::grid_model::EditIntent;

/// The frame's collected intents and callbacks for [`finish_grid_pass`].
pub(super) struct GridFinish<'a> {
    pub selection: &'a Selection,
    pub body_len: usize,
    pub columns_len: usize,
    pub follow_targets: &'a [Vec<String>],
    pub follow_target: Option<usize>,
    pub extend_nav: bool,
    pub focus_col: usize,
    pub select_all: bool,
    pub copy: bool,
    pub paste: bool,
    pub fill: bool,
    pub clear_intent: bool,
    pub zoom_key: bool,
    pub follow_key: bool,
    pub clicked_row: Option<usize>,
    pub delete_row: Option<usize>,
    pub edit_intent: Option<EditIntent>,
    pub on_selection: Option<&'a mut dyn FnMut(Selection)>,
    pub on_copy: Option<&'a mut dyn FnMut()>,
    pub on_paste: Option<&'a mut dyn FnMut()>,
    pub on_fill: Option<&'a mut dyn FnMut()>,
    pub on_clear: Option<&'a mut dyn FnMut()>,
    pub on_zoom: Option<&'a mut dyn FnMut(usize, usize)>,
    pub on_follow: Option<&'a mut dyn FnMut(usize, usize, usize)>,
    pub on_select: &'a mut dyn FnMut(usize),
    pub on_delete: Option<&'a mut dyn FnMut(usize)>,
    pub on_edit: Option<&'a mut dyn FnMut(EditIntent)>,
}

/// Applies the frame's navigation, selection and edit intents after the
/// body scroll area painted.
pub(super) fn finish_grid_pass(
    ui: &egui::Ui,
    inner_rect: egui::Rect,
    anchor_id: egui::Id,
    state: GridFinish<'_>,
) {
    let GridFinish {
        selection,
        body_len,
        columns_len,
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
        mut on_selection,
        mut on_copy,
        mut on_paste,
        mut on_fill,
        mut on_clear,
        mut on_zoom,
        mut on_follow,
        on_select,
        mut on_delete,
        mut on_edit,
    } = state;
    // Selection intents (step 86.1, item M101): a plain navigation key
    // collapses the selection onto the new cursor row, a Shift-modified
    // one extends from the current anchor (`All` stays all), Ctrl+A
    // selects everything loaded. Empty grids select nothing.
    if body_len > 0
        && let Some(target) = follow_target
        && let Some(callback) = on_selection.as_mut()
    {
        callback(crate::datasheet::nav::selection_after_nav(
            selection, target, extend_nav, focus_col,
        ));
    }
    if select_all && let Some(callback) = on_selection.as_mut() {
        callback(Selection::All);
    }
    if copy && let Some(callback) = on_copy.as_mut() {
        callback();
    }
    if paste && let Some(callback) = on_paste.as_mut() {
        callback();
    }
    if fill && let Some(callback) = on_fill.as_mut() {
        callback();
    }
    if clear_intent && let Some(callback) = on_clear.as_mut() {
        callback();
    }
    if zoom_key && let Some(callback) = on_zoom.as_mut() {
        let (row, col) = super::grid_cells::zoom_focus_target(selection, body_len, columns_len);
        callback(row, col);
    }
    if follow_key
        && let Some(callback) = on_follow.as_mut()
        && let Some((row, col)) =
            super::grid_cells::follow_key_target(selection, body_len, follow_targets)
    {
        callback(row, col, 0);
    }
    // The focus anchor covers the whole grid: focusable but not
    // interactive, so it never steals clicks from the rows it overlays.
    // A row-selector click arms keyboard navigation for the next frame.
    super::grid_keys::focus_anchor(ui, inner_rect, anchor_id, clicked_row.is_some());
    if let Some(row) = clicked_row.or(follow_target) {
        on_select(row);
    }
    if let Some(row) = delete_row
        && let Some(callback) = on_delete.as_mut()
    {
        callback(row);
    }
    if let Some(intent) = edit_intent
        && let Some(callback) = on_edit.as_mut()
    {
        callback(intent);
    }
}
