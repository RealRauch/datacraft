//! The context-menu seam (step 156.2, item M182).
//!
//! One helper paints every wired surface's context menu with two
//! triggers: the pointer's secondary click (exactly the old
//! `Response::context_menu` behavior) and the keyboard's Shift+F10 /
//! Menu key at the focused surface's anchor. The keyboard request is
//! one frame wide — the shortcut handler resolves the focused surface
//! ([`ContextSurface`]) into the shell state, the surface whose menu
//! matches opens its popup there, and the next key pass clears it.
//! While a keyboard-opened menu stays open the popup keeps its fixed
//! anchor (a marker beside the popup id), so it never snaps to a stale
//! pointer position.

use datacraft_core::selection::Selection;
use datacraft_core::state::TabMode;
use eframe::egui;
use egui::containers::{Popup, SetOpenCommand};

use crate::app::App;

/// The surfaces whose context menus the keyboard can open — the app's
/// own focus model (egui's focus system covers text inputs only).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ContextSurface {
    /// The navigation pane's selected row (the row menu).
    NavRow,
    /// The navigation pane's first group header (the group-sort menu —
    /// the sort commands live only there).
    NavGroup,
    /// The datasheet's selected column header (freeze/sort/filter).
    DatasheetHeader,
    /// The datasheet's focus cell (zoom/follow).
    DatasheetCell,
    /// The active workspace tab (close / close others / left / right /
    /// all).
    ActiveTab,
}

/// The per-frame marker beside a popup id: the menu was opened from the
/// keyboard and stays anchored to its widget until it closes.
const KEYBOARD_ANCHORED: &str = "context_menu_keyboard";

/// One context menu, two triggers (step 156.2, item M182): the pointer's
/// secondary click behaves exactly like `Response::context_menu`; when
/// `keyboard_open` fires, the same popup opens anchored to the widget.
/// While that menu stays open it keeps the keyboard anchor — a later
/// secondary click re-anchors it after it closes.
pub fn context_menu(
    keyboard_open: bool,
    response: &egui::Response,
    contents: impl FnOnce(&mut egui::Ui),
) -> Option<egui::InnerResponse<()>> {
    let popup_id = Popup::default_response_id(response);
    let open = Popup::is_id_open(&response.ctx, popup_id);
    let anchored = response
        .ctx
        .data_mut(|data| data.get_temp::<bool>(popup_id.with(KEYBOARD_ANCHORED)))
        .unwrap_or(false)
        && open;
    response.ctx.data_mut(|data| {
        if keyboard_open {
            data.insert_temp(popup_id.with(KEYBOARD_ANCHORED), true);
        } else if !open {
            data.remove::<bool>(popup_id.with(KEYBOARD_ANCHORED));
        }
    });
    if keyboard_open || anchored {
        // The keyboard branch: fixed widget anchor instead of the
        // pointer position (Access opens the menu at the element).
        let anchor = egui::pos2(response.rect.left() + 2.0, response.rect.bottom());
        return Popup::menu(response)
            .open_memory(if keyboard_open {
                Some(SetOpenCommand::Bool(true))
            } else {
                None
            })
            .at_position(anchor)
            .show(contents);
    }
    response.context_menu(contents)
}

impl App {
    /// The focused surface for the keyboard's context-menu request
    /// (step 156.2, item M182): the datasheet grid owns the keyboard
    /// focus while its anchor holds it (cell menu, or the header menu
    /// of a whole-column selection); the navigation selection is the
    /// pane's focus; the active tab is the shell's; with nothing open
    /// the first group header carries the pane-wide sort menu.
    pub(crate) fn context_menu_surface(&self) -> ContextSurface {
        let snapshot = self.snapshot();
        let active = snapshot
            .active_tab
            .and_then(|id| snapshot.tabs.iter().find(|tab| tab.id == id));
        let datasheet =
            active.is_some_and(|tab| tab.object_kind == "table" && tab.mode == TabMode::Datasheet);
        if datasheet && self.shell.grid_focus_armed {
            let tab = active.expect("checked above");
            let rows = self.rows_for(tab.id).map_or(0, Vec::len);
            let columns = snapshot
                .database
                .as_ref()
                .and_then(|db| db.tables.iter().find(|table| table.name == tab.object_name))
                .map_or(0, |table| table.fields.len());
            if matches!(
                self.selection(tab.id, rows, columns),
                Selection::Columns { .. }
            ) {
                return ContextSurface::DatasheetHeader;
            }
            return ContextSurface::DatasheetCell;
        }
        if !self.shell.nav_selection.is_empty() {
            return ContextSurface::NavRow;
        }
        if active.is_some() {
            ContextSurface::ActiveTab
        } else {
            ContextSurface::NavGroup
        }
    }
}
