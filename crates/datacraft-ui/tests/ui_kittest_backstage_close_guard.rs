//! Backstage Close Database close-guard pins (step 163.1, item M188).
//!
//! Both backstage Close Database call sites route through the staged-edit
//! close guard: a cancel keeps the database, the tab and its batch — and
//! the Save page stays in place — while a confirmation applies the batch
//! first and then closes the database.

#[path = "close_guard_support.rs"]
mod support;

use support::*;

use datacraft_core::command::Command;
use datacraft_ui::backstage::BackstagePage;
use datacraft_ui::dialogs::ScriptedDialogs;
use egui_kittest::kittest::Queryable;

fn backstage_harness(
    page: BackstagePage,
    confirm: bool,
) -> egui_kittest::Harness<'static, datacraft_ui::app::App> {
    let mut app = app_with_tables(&["Alpha", "Bravo"]);
    app.set_dialogs(Box::new(ScriptedDialogs::new().confirm(confirm)));
    app.shell.active_ribbon_tab = "file";
    app.shell.backstage_page = page;
    let mut harness = shell_harness(app);
    harness.set_size(eframe::egui::vec2(1280.0, 1200.0));
    harness
}

fn click_close_database(harness: &mut egui_kittest::Harness<'static, datacraft_ui::app::App>) {
    harness.get_by_label("Close Database").click();
    harness.run();
    harness.run();
    harness.run();
}

/// The Home page's Close Database asks when a tab carries staged edits; a
/// cancel keeps the database, the tabs and the batch (M188).
#[test]
fn the_home_close_database_asks_and_a_cancel_keeps_the_database_and_batch() {
    let mut harness = backstage_harness(BackstagePage::Home, false);
    harness.run();
    harness.run();
    let alpha = tab_id(&harness, "Alpha");
    stage_insert(&mut harness, alpha);

    click_close_database(&mut harness);

    assert!(
        harness.state().snapshot().database.is_some(),
        "a cancel keeps the database open"
    );
    assert_eq!(
        open_names(&harness),
        vec!["Alpha", "Bravo"],
        "a cancel keeps every open tab"
    );
    assert!(
        harness.state().has_staged_edits(alpha),
        "a cancel keeps the staged batch"
    );
    assert_eq!(
        harness.state().shell.backstage_page,
        BackstagePage::Home,
        "the cancelled close stays on the Home page"
    );
}

/// The Home page's confirmed Close Database applies the batch first and
/// then closes the database (M188).
#[test]
fn the_home_close_database_confirm_applies_the_batch_then_closes() {
    let mut harness = backstage_harness(BackstagePage::Home, true);
    harness.run();
    harness.run();
    let alpha = tab_id(&harness, "Alpha");
    stage_insert(&mut harness, alpha);

    click_close_database(&mut harness);

    assert!(
        harness.state().snapshot().database.is_none(),
        "the confirmed close closed the database"
    );
    assert!(
        harness.state().snapshot().pending_write.is_none(),
        "the applied batch left no journal behind"
    );
    assert_eq!(
        reopen_rows(&mut harness, "Alpha"),
        2,
        "the staged insert applied before the database closed"
    );
}

/// The Save page's Close Database asks when staged edits exist; a cancel
/// keeps the Save page in place with the database and its batch (M188).
#[test]
fn the_save_page_close_database_asks_and_a_cancel_keeps_the_save_page() {
    let mut harness = backstage_harness(BackstagePage::Save, false);
    harness.run();
    harness.run();
    let alpha = tab_id(&harness, "Alpha");
    stage_insert(&mut harness, alpha);

    click_close_database(&mut harness);

    assert_eq!(
        harness.state().shell.backstage_page,
        BackstagePage::Save,
        "a cancelled Save-page close stays on the Save page"
    );
    assert!(
        harness.state().snapshot().database.is_some(),
        "a cancel keeps the database open"
    );
    assert!(
        harness.state().has_staged_edits(alpha),
        "a cancel keeps the staged batch"
    );
}

/// The Save page's confirmed Close Database applies the batch, closes the
/// database and resets the backstage to Home (M188).
#[test]
fn the_save_page_close_database_confirm_applies_then_returns_home() {
    let mut harness = backstage_harness(BackstagePage::Save, true);
    harness.run();
    harness.run();
    let alpha = tab_id(&harness, "Alpha");
    stage_insert(&mut harness, alpha);

    click_close_database(&mut harness);

    assert!(
        harness.state().snapshot().database.is_none(),
        "the confirmed close closed the database"
    );
    assert_eq!(
        harness.state().shell.backstage_page,
        BackstagePage::Home,
        "the confirmed Save-page close returns to Home"
    );
    assert_eq!(
        reopen_rows(&mut harness, "Alpha"),
        2,
        "the staged insert applied before the database closed"
    );
}

/// Reopens the database and table and counts the persisted rows.
fn reopen_rows(
    harness: &mut egui_kittest::Harness<'static, datacraft_ui::app::App>,
    name: &str,
) -> usize {
    harness.state_mut().dispatch(Command::OpenDatabase {
        path: "database.mdb".into(),
        password: None,
        source: None,
    });
    harness.run();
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
