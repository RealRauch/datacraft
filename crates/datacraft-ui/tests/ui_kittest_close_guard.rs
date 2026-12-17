//! Close-guard pins (step 156.1, item M181).
//!
//! Every close path — the tab strip's five intents, Ctrl+W and the
//! window close — asks when a tab in its scope carries staged datasheet
//! edits: a cancel keeps the tab(s) and their batch, a confirmation
//! applies the batches first, then closes. No close path bypasses the
//! guard. Assertions stay on the snapshot, the cached rows and the
//! semantic tree — never on pixels.

#[path = "close_guard_support.rs"]
mod support;

use support::*;

use datacraft_ui::dialogs::ScriptedDialogs;
use eframe::egui;
use egui_kittest::kittest::Queryable;

/// The tab strip's ✕ button on a staged tab asks; a cancel keeps the tab
/// and its batch (M181).
#[test]
fn closing_a_staged_tab_from_the_menu_asks_and_a_cancel_keeps_the_tab_and_batch() {
    let mut app = app_with_tables(&["Alpha", "Bravo"]);
    app.set_dialogs(Box::new(ScriptedDialogs::new().confirm(false)));
    let mut harness = shell_harness(app);
    harness.run();
    harness.run();
    let alpha = tab_id(&harness, "Alpha");
    stage_insert(&mut harness, alpha);

    click_tab_close(&mut harness, "workspace.tab.table.alpha");
    harness.run();
    harness.run();
    harness.run();

    assert_eq!(
        open_names(&harness),
        vec!["Alpha", "Bravo"],
        "a cancel keeps both tabs"
    );
    assert!(
        harness.state().has_staged_edits(alpha),
        "a cancel keeps the staged batch"
    );
}

/// A confirmed ✕ close applies the batch (the insert reaches the
/// database) and then closes the tab (M181).
#[test]
fn a_confirmed_menu_close_applies_the_batch_then_closes_the_tab() {
    let mut app = app_with_tables(&["Alpha", "Bravo"]);
    app.set_dialogs(Box::new(ScriptedDialogs::new().confirm(true)));
    let mut harness = shell_harness(app);
    harness.run();
    harness.run();
    let alpha = tab_id(&harness, "Alpha");
    stage_insert(&mut harness, alpha);

    click_tab_close(&mut harness, "workspace.tab.table.alpha");
    harness.run();
    harness.run();
    harness.run();

    assert_eq!(
        open_names(&harness),
        vec!["Bravo"],
        "the confirmed close removed exactly the addressed tab"
    );
    assert!(
        harness.state().snapshot().pending_write.is_none(),
        "the applied batch left no journal behind"
    );
    assert_eq!(
        persisted_rows(&mut harness, "Alpha"),
        2,
        "the staged insert applied before the tab closed"
    );
}

/// Close Others asks once when the closed side carries staged edits; a
/// cancel keeps every tab and every batch (M181).
#[test]
fn close_others_asks_once_and_a_cancel_keeps_every_staged_tab() {
    let mut app = app_with_tables(&["Alpha", "Bravo", "Charlie"]);
    app.set_dialogs(Box::new(ScriptedDialogs::new().confirm(false)));
    let mut harness = shell_harness(app);
    harness.run();
    harness.run();
    let bravo = tab_id(&harness, "Bravo");
    let charlie = tab_id(&harness, "Charlie");
    stage_insert(&mut harness, bravo);
    stage_insert(&mut harness, charlie);

    right_click_rect(&mut harness, "workspace.tab.table.alpha");
    harness.get_by_label("Close Others").click();
    harness.run();
    harness.run();
    harness.run();

    assert_eq!(
        open_names(&harness),
        vec!["Alpha", "Bravo", "Charlie"],
        "a cancel keeps every tab"
    );
    assert!(
        harness.state().has_staged_edits(bravo) && harness.state().has_staged_edits(charlie),
        "a cancel keeps both staged batches"
    );
}

/// A confirmed Close Others applies every batch on the closed side, then
/// closes exactly the others (M181).
#[test]
fn a_confirmed_close_others_applies_every_batch_then_closes_the_others() {
    let mut app = app_with_tables(&["Alpha", "Bravo", "Charlie"]);
    app.set_dialogs(Box::new(ScriptedDialogs::new().confirm(true)));
    let mut harness = shell_harness(app);
    harness.run();
    harness.run();
    let bravo = tab_id(&harness, "Bravo");
    let charlie = tab_id(&harness, "Charlie");
    stage_insert(&mut harness, bravo);
    stage_insert(&mut harness, charlie);

    right_click_rect(&mut harness, "workspace.tab.table.alpha");
    harness.get_by_label("Close Others").click();
    harness.run();
    harness.run();
    harness.run();

    assert_eq!(
        open_names(&harness),
        vec!["Alpha"],
        "the confirmed close others closed exactly the other tabs"
    );
    assert_eq!(
        persisted_rows(&mut harness, "Bravo"),
        2,
        "Bravo's staged insert applied before its tab closed"
    );
    assert_eq!(
        persisted_rows(&mut harness, "Charlie"),
        2,
        "Charlie's staged insert applied before its tab closed"
    );
}

/// Close Tabs to the Left with a staged tab asks; a cancel keeps the
/// side (M181).
#[test]
fn closing_the_tabs_to_the_left_asks_and_a_cancel_keeps_the_side() {
    let mut app = app_with_tables(&["Alpha", "Bravo", "Charlie"]);
    app.set_dialogs(Box::new(ScriptedDialogs::new().confirm(false)));
    let mut harness = shell_harness(app);
    harness.run();
    harness.run();
    let alpha = tab_id(&harness, "Alpha");
    stage_insert(&mut harness, alpha);

    right_click_rect(&mut harness, "workspace.tab.table.charlie");
    harness.get_by_label("Close Tabs to the Left").click();
    harness.run();
    harness.run();
    harness.run();

    assert_eq!(
        open_names(&harness),
        vec!["Alpha", "Bravo", "Charlie"],
        "a cancel keeps every tab"
    );
    assert!(
        harness.state().has_staged_edits(alpha),
        "a cancel keeps the staged batch"
    );
}

/// A confirmed Close Tabs to the Right applies the side's batch, then
/// closes the side (M181).
#[test]
fn a_confirmed_close_to_the_right_applies_then_closes_the_side() {
    let mut app = app_with_tables(&["Alpha", "Bravo", "Charlie"]);
    app.set_dialogs(Box::new(ScriptedDialogs::new().confirm(true)));
    let mut harness = shell_harness(app);
    harness.run();
    harness.run();
    let charlie = tab_id(&harness, "Charlie");
    stage_insert(&mut harness, charlie);

    right_click_rect(&mut harness, "workspace.tab.table.alpha");
    harness.get_by_label("Close Tabs to the Right").click();
    harness.run();
    harness.run();
    harness.run();

    assert_eq!(
        open_names(&harness),
        vec!["Alpha"],
        "the confirmed close closed exactly the right side (Bravo and Charlie)"
    );
    assert_eq!(
        persisted_rows(&mut harness, "Charlie"),
        2,
        "the staged insert applied before the side closed"
    );
}

/// Close All with staged tabs asks; a cancel keeps every tab and batch
/// (M181).
#[test]
fn closing_all_tabs_asks_and_a_cancel_keeps_every_tab_and_batch() {
    let mut app = app_with_tables(&["Alpha", "Bravo"]);
    app.set_dialogs(Box::new(ScriptedDialogs::new().confirm(false)));
    let mut harness = shell_harness(app);
    harness.run();
    harness.run();
    let alpha = tab_id(&harness, "Alpha");
    stage_insert(&mut harness, alpha);

    right_click_rect(&mut harness, "workspace.tab.table.bravo");
    harness.get_by_label("Close All").click();
    harness.run();
    harness.run();
    harness.run();

    assert_eq!(
        open_names(&harness),
        vec!["Alpha", "Bravo"],
        "a cancel keeps every tab"
    );
    assert!(
        harness.state().has_staged_edits(alpha),
        "a cancel keeps the staged batch"
    );
}

/// Ctrl+W on a staged tab asks; a cancel keeps the tab and its batch
/// (M181).
#[test]
fn ctrl_w_on_a_staged_tab_asks_and_a_cancel_keeps_it() {
    let mut app = app_with_tables(&["Alpha", "Bravo"]);
    app.set_dialogs(Box::new(ScriptedDialogs::new().confirm(false)));
    let mut harness = shell_harness(app);
    harness.run();
    harness.run();
    let bravo = tab_id(&harness, "Bravo");
    stage_insert(&mut harness, bravo);

    harness.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::W);
    harness.run();
    harness.run();
    harness.run();

    assert_eq!(
        open_names(&harness),
        vec!["Alpha", "Bravo"],
        "a cancelled Ctrl+W keeps both tabs"
    );
    assert!(
        harness.state().has_staged_edits(bravo),
        "a cancelled Ctrl+W keeps the staged batch"
    );
}

/// The window close with staged edits is cancelled — the app answers
/// the OS close request with `CancelClose` and the confirm dialog owns
/// the decision; a scripted cancel keeps everything (M181).
#[test]
fn the_window_close_with_staged_edits_is_cancelled_and_a_scripted_cancel_keeps_everything() {
    let mut app = app_with_tables(&["Alpha", "Bravo"]);
    app.set_dialogs(Box::new(ScriptedDialogs::new().confirm(false)));
    let mut harness = shell_harness(app);
    harness.run();
    harness.run();
    let alpha = tab_id(&harness, "Alpha");
    stage_insert(&mut harness, alpha);

    deliver_window_close_request(&mut harness);

    assert!(
        root_commands(&harness).contains(&egui::ViewportCommand::CancelClose),
        "the guard answers the close request with CancelClose: {:?}",
        root_commands(&harness)
    );
    harness.run();
    harness.run();
    assert_eq!(
        open_names(&harness),
        vec!["Alpha", "Bravo"],
        "the cancelled exit keeps every tab"
    );
    assert!(
        harness.state().has_staged_edits(alpha),
        "the cancelled exit keeps the staged batch"
    );
}

/// A confirmed window close applies every batch and then sends the real
/// `ViewportCommand::Close` (M181).
#[test]
fn a_confirmed_window_close_applies_the_batches_and_exits() {
    let mut app = app_with_tables(&["Alpha", "Bravo"]);
    app.set_dialogs(Box::new(ScriptedDialogs::new().confirm(true)));
    let mut harness = shell_harness(app);
    harness.run();
    harness.run();
    let alpha = tab_id(&harness, "Alpha");
    stage_insert(&mut harness, alpha);

    // The close frame cancels and parks the dialog; the next frame's
    // poll delivers the scripted confirmation, applies the batch and
    // sends the real close.
    deliver_window_close_request(&mut harness);
    harness.step();

    assert!(
        root_commands(&harness).contains(&egui::ViewportCommand::Close),
        "the confirmed exit sends the real close command: {:?}",
        root_commands(&harness)
    );
    assert_eq!(
        persisted_rows(&mut harness, "Alpha"),
        2,
        "the staged insert applied before the exit"
    );
}

/// Without staged edits the window close is not intercepted — no
/// `CancelClose` is sent and the app exits on the OS request as before.
#[test]
fn a_window_close_without_staged_edits_is_not_intercepted() {
    let mut app = app_with_tables(&["Alpha"]);
    app.set_dialogs(Box::new(ScriptedDialogs::new().confirm(false)));
    let mut harness = shell_harness(app);
    harness.run();
    harness.run();

    deliver_window_close_request(&mut harness);

    assert!(
        !root_commands(&harness).contains(&egui::ViewportCommand::CancelClose),
        "a clean close is never cancelled: {:?}",
        root_commands(&harness)
    );
    assert_eq!(open_names(&harness), vec!["Alpha"]);
}
