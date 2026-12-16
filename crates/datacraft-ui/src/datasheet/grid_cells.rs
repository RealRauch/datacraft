//! One cell's zoom and follow interactions (steps 86.4/87.1, items
//! M102/M103) — split from `grid.rs` for the file-size gate: Alt+click
//! and a double click on a read-only cell open the value viewer; the
//! context menu offers "Zoom Value" plus the column's follow targets.
//! Returns whether an interaction fired (such a click never arms the
//! in-place editor).

use eframe::egui;

use crate::i18n::t;

/// The zoom/follow seams of one rendered cell (phase 138, step 138.2;
/// item M159).
pub(super) struct ZoomCallbacks<'a, 'b> {
    pub on_zoom: &'a mut Option<&'b mut dyn FnMut(usize, usize)>,
    pub follow_labels: &'a [String],
    pub follow_counts: &'a dyn Fn(usize, usize, usize) -> Option<String>,
    pub on_follow: &'a mut Option<&'b mut dyn FnMut(usize, usize, usize)>,
    pub on_follow_menu: &'a mut Option<&'b mut dyn FnMut(usize, usize)>,
}

pub(super) fn cell_zoom_interactions(
    ui: &egui::Ui,
    response: &egui::Response,
    row: usize,
    col: usize,
    edit_restricted: bool,
    keyboard_open: bool,
    callbacks: ZoomCallbacks<'_, '_>,
) -> bool {
    let ZoomCallbacks {
        on_zoom,
        follow_labels,
        follow_counts,
        on_follow,
        on_follow_menu,
    } = callbacks;
    let alt_click = response.clicked() && ui.input(|i| i.modifiers.alt);
    let dbl_readonly = response.double_clicked() && edit_restricted;
    let mut fired = false;
    if (alt_click || dbl_readonly)
        && let Some(callback) = on_zoom.as_mut()
    {
        callback(row, col);
        fired = true;
    }
    let mut zoom_menu: Option<(usize, usize)> = None;
    let mut follow: Option<usize> = None;
    // Two triggers (step 156.2, item M182): the secondary click and the
    // keyboard's Shift+F10/the Menu key at the focus cell open the same
    // menu through the seam.
    crate::context_menu::context_menu(keyboard_open, response, |ui| {
        // The menu is open for this cell (step 87.2, item M103): the
        // caller deduplicates its count reads against the answered map.
        if let Some(callback) = on_follow_menu.as_mut() {
            callback(row, col);
        }
        if ui.selectable_label(false, t("Zoom Value")).clicked() {
            zoom_menu = Some((row, col));
            ui.close();
            return;
        }
        if follow_labels.is_empty() {
            return;
        }
        ui.separator();
        for (index, label) in follow_labels.iter().enumerate() {
            let suffix = follow_counts(row, col, index).unwrap_or_default();
            if ui
                .selectable_label(false, format!("{label}{suffix}"))
                .clicked()
            {
                follow = Some(index);
                ui.close();
                return;
            }
        }
    });
    if let Some(target) = zoom_menu
        && let Some(callback) = on_zoom.as_mut()
    {
        callback(target.0, target.1);
        fired = true;
    }
    if let Some(index) = follow
        && let Some(callback) = on_follow.as_mut()
    {
        callback(row, col, index);
        fired = true;
    }
    fired
}

/// The Shift+F2 zoom target: the selection's focus cell, clamped to the
/// loaded bounds (step 86.4, item M102).
pub(super) fn zoom_focus_target(
    selection: &datacraft_core::selection::Selection,
    body_len: usize,
    col_len: usize,
) -> (usize, usize) {
    let focus = selection.focus_cell();
    (
        focus.row.min(body_len.saturating_sub(1)),
        focus.col.min(col_len.saturating_sub(1)),
    )
}

/// The F4 follow target (step 87.1, item M103): the selection's focus
/// cell, only when its column carries follow targets.
pub(super) fn follow_key_target(
    selection: &datacraft_core::selection::Selection,
    body_len: usize,
    follow_targets: &[Vec<String>],
) -> Option<(usize, usize)> {
    let focus = selection.focus_cell();
    let col = focus.col.min(follow_targets.len().saturating_sub(1));
    (focus.row < body_len
        && follow_targets
            .get(col)
            .is_some_and(|labels| !labels.is_empty()))
    .then_some((focus.row, col))
}
