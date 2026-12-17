//! The close-guard contract tests (step 156.1, item M181): the scopes
//! name exactly the tabs they would drop, a clean scope dispatches
//! without a dialog, and a staged scope parks exactly one confirmation.

use crate::app::App;
use crate::app::close_guard::CloseScope;
use crate::dialogs::ScriptedDialogs;

use datacraft_core::command::Command;
use datacraft_core::port::MockPort;
use datacraft_core::schema::{FieldDef, FieldKind, NumericKind, TableDef};

fn app_with_tables(names: &[&str]) -> App {
    let port = MockPort::with_tables(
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

fn tab_ids(app: &App) -> Vec<datacraft_core::ids::TabId> {
    app.snapshot().tabs.iter().map(|tab| tab.id).collect()
}

#[test]
fn the_close_scopes_name_exactly_the_tabs_they_would_drop() {
    let app = app_with_tables(&["Alpha", "Bravo", "Charlie"]);
    let ids = tab_ids(&app);
    let (alpha, bravo, charlie) = (ids[0], ids[1], ids[2]);
    assert_eq!(app.scope_tabs(CloseScope::One(bravo)), vec![bravo]);
    assert_eq!(
        app.scope_tabs(CloseScope::Others(alpha)),
        vec![bravo, charlie]
    );
    assert_eq!(app.scope_tabs(CloseScope::Left(bravo)), vec![alpha]);
    assert_eq!(
        app.scope_tabs(CloseScope::Right(alpha)),
        vec![bravo, charlie]
    );
    assert_eq!(
        app.scope_tabs(CloseScope::AllTabs),
        vec![alpha, bravo, charlie]
    );
    assert_eq!(
        app.scope_tabs(CloseScope::Database),
        vec![alpha, bravo, charlie],
        "closing the database drops every open tab's buffer"
    );
}

#[test]
fn a_clean_scope_dispatches_without_a_dialog() {
    let mut app = app_with_tables(&["Alpha", "Bravo"]);
    app.set_dialogs(Box::new(ScriptedDialogs::new()));
    let ids = tab_ids(&app);
    app.request_close(CloseScope::One(ids[0]));
    assert_eq!(tab_ids(&app), vec![ids[1]], "the clean close dispatched");
    assert!(
        !app.has_pending_dialog(),
        "no dialog was parked for a clean close"
    );
}

#[test]
fn a_staged_scope_parks_one_confirmation_and_closes_nothing() {
    use datacraft_core::schema::FieldValue;
    let mut app = app_with_tables(&["Alpha", "Bravo"]);
    app.set_dialogs(Box::new(ScriptedDialogs::new()));
    let ids = tab_ids(&app);
    let alpha = app.snapshot().tabs[0].id;
    app.stage_row_insert(alpha, vec![FieldValue::Text("new".into())]);

    app.request_close(CloseScope::AllTabs);

    assert_eq!(tab_ids(&app), ids, "the parked guard closed nothing");
    assert!(
        app.has_pending_dialog(),
        "the guard parked exactly one confirmation"
    );
}
