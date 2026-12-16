//! Close-guard pins (step 156.1, item M181).
//!
//! Every close path — the tab strip's five intents, Ctrl+W and the
//! window close — asks when a tab in its scope carries staged datasheet
//! edits: a cancel keeps the tab(s) and their batch, a confirmation
//! applies the batches first, then closes. No close path bypasses the
//! guard. Assertions stay on the snapshot, the cached rows and the
//! semantic tree — never on pixels.

use datacraft_core::command::Command;
use datacraft_core::ids::TabId;
use datacraft_core::port::{DriverCapabilities, MockPort};
use datacraft_core::schema::{FieldDef, FieldKind, FieldValue, NumericKind, TableDef};
use datacraft_ui::app::App;
use datacraft_ui::dialogs::ScriptedDialogs;
use datacraft_ui::layout_probe;
use eframe::egui;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;

fn app_with_tables(names: &[&str]) -> App {
    let mut port = MockPort::with_tables(
        names
            .iter()
            .map(|name| {
                TableDef::new(
                    name.to_string(),
                    vec![FieldDef::new(
                        "Id",
                        FieldKind::Number(NumericKind::LongInteger),
                    )],
                )
            })
            .collect(),
    );
    for name in names {
        port.with_row_data(*name, vec![vec![FieldValue::Integer(1)]]);
    }
    port.with_capabilities(DriverCapabilities {
        atomic_batch: true,
        ..DriverCapabilities::full()
    });
    let mut app = App::new(Box::new(port));
    app.dispatch(Command::OpenDatabase {
        path: "database.mdb".into(),
        password: None,
        source: None,
    });
    for name in names {
        app.dispatch(Command::OpenObject(datacraft_core::ObjectId::new(
            datacraft_core::ObjectKind::Table,
            *name,
        )));
    }
    app
}

fn shell_harness(app: App) -> Harness<'static, App> {
    Harness::new_ui_state(
        move |ui, app: &mut App| {
            datacraft_ui::theme::fonts::install(ui.ctx());
            datacraft_ui::theme::apply(ui.ctx());
            layout_probe::clear();
            let mut frame = eframe::Frame::_new_kittest();
            eframe::App::ui(app, ui, &mut frame);
        },
        app,
    )
}

/// Right-clicks at the center of a recorded probe rect (the tab strip
/// paints one rect per tab block; a label query would collide with the
/// nav pane's row of the same object).
fn right_click_rect(harness: &mut Harness<'static, App>, probe_id: &str) {
    let pos = layout_probe::drain()
        .iter()
        .find(|(id, _)| id == probe_id)
        .map(|(_, rect)| rect.center())
        .unwrap_or_else(|| panic!("probe rect {probe_id:?} recorded"));
    harness.hover_at(pos);
    let press = |pressed| egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Secondary,
        pressed,
        modifiers: egui::Modifiers::default(),
    };
    harness.event(press(true));
    harness.run();
    harness.event(press(false));
    harness.run();
}

/// Delivers one OS window-close request in the next frame (the root
/// viewport's `CloseRequested`, the event eframe maps onto
/// `ViewportInfo::close_requested`) and runs exactly that one frame —
/// `run` would keep re-stepping while the guard's command repaints, and
/// the command assertions read the close frame's output.
fn deliver_window_close_request(harness: &mut Harness<'static, App>) {
    harness
        .input_mut()
        .viewports
        .entry(egui::ViewportId::ROOT)
        .or_default()
        .events
        .push(egui::ViewportEvent::Close);
    harness.step();
}

fn tab_id(harness: &Harness<'static, App>, name: &str) -> TabId {
    harness
        .state()
        .snapshot()
        .tabs
        .iter()
        .find(|tab| tab.object_name == name)
        .map(|tab| tab.id)
        .unwrap_or_else(|| panic!("tab {name:?} is open"))
}

fn open_names(harness: &Harness<'static, App>) -> Vec<String> {
    harness
        .state()
        .snapshot()
        .tabs
        .iter()
        .map(|tab| tab.object_name.clone())
        .collect()
}

/// Stages one pending insert on the tab (the datasheet must have run
/// once so its rows are loaded).
fn stage_insert(harness: &mut Harness<'static, App>, tab: TabId) {
    assert!(
        harness
            .state_mut()
            .stage_row_insert(tab, vec![FieldValue::Integer(7)]),
        "the pin needs a staged insert"
    );
    assert!(harness.state().has_staged_edits(tab), "batch staged");
}

/// Clicks the tab's ✕ close button (the rightmost 18 px of the probed
/// tab block) — the pointer path beside the context menu and Ctrl+W.
fn click_tab_close(harness: &mut Harness<'static, App>, probe_id: &str) {
    let probes = layout_probe::drain();
    let rect = probes
        .iter()
        .find(|(id, _)| id == probe_id)
        .map(|(_, rect)| *rect)
        .unwrap_or_else(|| panic!("probe rect {probe_id:?} recorded"));
    let pos = egui::pos2(rect.right() - 9.0, rect.center().y);
    harness.hover_at(pos);
    harness.run();
    let press = |pressed| egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::default(),
    };
    harness.event(press(true));
    harness.run();
    harness.event(press(false));
    harness.run();
}

/// Reopens a closed table and counts its cached rows — the write-path
/// proof that a confirmed close applied the batch before closing.
fn persisted_rows(harness: &mut Harness<'static, App>, name: &str) -> usize {
    harness
        .state_mut()
        .dispatch(Command::OpenObject(datacraft_core::ObjectId::new(
            datacraft_core::ObjectKind::Table,
            name,
        )));
    harness.run();
    let tab = tab_id(harness, name);
    harness
        .state()
        .rows_for(tab)
        .map(Vec::len)
        .unwrap_or_else(|| panic!("the reopened table {name:?} loaded its rows"))
}

fn root_commands<'a>(harness: &'a Harness<'static, App>) -> &'a [egui::ViewportCommand] {
    &harness
        .output()
        .viewport_output
        .get(&egui::ViewportId::ROOT)
        .expect("root viewport output")
        .commands
}

/// The tab strip's ✕ button on a staged tab asks; a cancel keeps the
/// tab and its batch (M181).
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
