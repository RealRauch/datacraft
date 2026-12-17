//! Datasheet inline filter row pins (phase 162, step 162.1; item M189).
//!
//! The filter row renders one input under every column header, aligned
//! with the grid columns; confirming a criterion dispatches the existing
//! `SetTableFilter` path, clearing removes that column's filter, and the
//! status chip stays truthful.

use datacraft_core::command::Command;
use datacraft_core::ids::TabId;
use datacraft_core::port::MockPort;
use datacraft_core::schema::{FieldDef, FieldKind, FieldValue, NumericKind, TableDef};
use datacraft_ui::app::App;
use datacraft_ui::layout_probe;
use eframe::egui;
use egui_kittest::Harness;
use egui_kittest::kittest::NodeT;

fn customers() -> TableDef {
    TableDef::new(
        "Customers",
        vec![
            FieldDef::new("Id", FieldKind::Number(NumericKind::LongInteger)),
            FieldDef::new("Name", FieldKind::Text { max_len: 50 }),
        ],
    )
}

fn app_with_rows() -> (App, TabId) {
    let mut port = MockPort::with_tables(vec![customers()]);
    port.with_row_data(
        "Customers",
        vec![
            vec![FieldValue::Integer(1), FieldValue::Text("Lena".into())],
            vec![FieldValue::Integer(2), FieldValue::Text("Mara".into())],
            vec![FieldValue::Integer(3), FieldValue::Text("Tom".into())],
        ],
    );
    let mut app = App::new(Box::new(port));
    app.dispatch(Command::OpenDatabase {
        path: "shop.mdb".into(),
        password: None,
        source: None,
    });
    app.dispatch(Command::OpenObject(datacraft_core::ObjectId::new(
        datacraft_core::ObjectKind::Table,
        "Customers",
    )));
    let tab = app.snapshot().tabs[0].id;
    (app, tab)
}

fn datasheet_harness(app: App) -> Harness<'static, App> {
    Harness::new_ui_state(
        move |ui, app| {
            datacraft_ui::theme::fonts::install(ui.ctx());
            datacraft_ui::theme::apply(ui.ctx());
            layout_probe::clear();
            let Some(tab) = app.snapshot().tabs.first().cloned() else {
                return;
            };
            datacraft_ui::datasheet::datasheet_ui(app, &tab, ui);
        },
        app,
    )
}

fn shell_harness(app: App) -> Harness<'static, App> {
    Harness::new_ui_state(
        move |ui, app| {
            datacraft_ui::theme::fonts::install(ui.ctx());
            datacraft_ui::theme::apply(ui.ctx());
            layout_probe::clear();
            let mut frame = eframe::Frame::_new_kittest();
            eframe::App::ui(app, ui, &mut frame);
        },
        app,
    )
}

fn tree_dump(harness: &Harness<'static, App>) -> String {
    let mut text = String::new();
    for node in harness.root().children_recursive() {
        let node = node.accesskit_node();
        let label = node.label().unwrap_or_default();
        if label.is_empty() {
            text.push_str(&node.value().unwrap_or_default());
        } else {
            text.push_str(&label);
        }
        text.push('|');
    }
    text
}

fn field_center(harness: &mut Harness<'static, App>, probe: &str) -> egui::Pos2 {
    harness.run();
    layout_probe::drain()
        .iter()
        .rev()
        .find(|(id, _)| id == probe)
        .map(|(_, rect)| rect.center())
        .unwrap_or_else(|| panic!("probe rect {probe:?} recorded"))
}

fn click_and_type(harness: &mut Harness<'static, App>, probe: &str, text: &str) {
    let pos = field_center(harness, probe);
    harness.hover_at(pos);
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
    if !text.is_empty() {
        harness.event(egui::Event::Text(text.to_owned()));
        harness.run();
    }
    harness.key_press(egui::Key::Enter);
    harness.run();
    harness.run();
}

fn filters(
    harness: &Harness<'static, App>,
    tab: TabId,
) -> std::collections::BTreeMap<String, String> {
    let _ = tab;
    harness
        .state()
        .snapshot()
        .tabs
        .iter()
        .find(|tab| tab.object_name == "Customers")
        .map(|tab| tab.filters.clone())
        .unwrap_or_default()
}

/// Every column gets a filter input under its header; confirming a
/// criterion narrows the rows and updates the status chip (M189).
#[test]
fn the_inline_filter_row_filters_a_column_through_the_core_path() {
    let (app, tab) = app_with_rows();
    let mut harness = shell_harness(app);
    harness.set_size(egui::vec2(1280.0, 800.0));
    harness.run();
    harness.run();
    let probes = layout_probe::drain();
    for field in ["Id", "Name"] {
        let probe = format!("datasheet.filter.{field}");
        assert!(
            probes.iter().any(|(id, _)| id == &probe),
            "the filter input for {field} renders: {probes:?}"
        );
    }

    click_and_type(&mut harness, "datasheet.filter.Id", "> 1");

    let live = filters(&harness, tab);
    assert_eq!(
        live.get("Id").map(String::as_str),
        Some("> 1"),
        "the confirmed filter reached the core tab state: {live:?}"
    );
    let dump = tree_dump(&harness);
    assert!(
        dump.contains("Filter (1)"),
        "the status chip counts the active filter: {dump}"
    );
    assert!(dump.contains("Mara") && dump.contains("Tom"), "{dump}");
    assert!(
        !dump.contains("Lena"),
        "the non-matching row is filtered out: {dump}"
    );
}

/// Clearing the filter input removes that column's filter through
/// `SetTableFilter` with no criteria (M189).
#[test]
fn clearing_the_inline_filter_removes_the_column_filter() {
    let (mut app, tab) = app_with_rows();
    app.dispatch(Command::SetTableFilter {
        table: "Customers".into(),
        field: "Name".into(),
        criteria: Some("*a*".into()),
    });
    let mut harness = datasheet_harness(app);
    harness.run();
    let dump = tree_dump(&harness);
    assert!(dump.contains("Lena") && dump.contains("Mara") && !dump.contains("Tom"));

    let pos = field_center(&mut harness, "datasheet.filter.Name");
    harness.hover_at(pos);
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
    harness.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    harness.run();
    harness.key_press(egui::Key::Backspace);
    harness.run();
    harness.key_press(egui::Key::Enter);
    harness.run();
    harness.run();

    let live = filters(&harness, tab);
    assert!(
        !live.contains_key("Name"),
        "clearing the input removed the filter: {live:?}"
    );
    let dump = tree_dump(&harness);
    assert!(
        dump.contains("Tom"),
        "the previously filtered rows return: {dump}"
    );
}

/// A large table's windowed grid shows the inline filter row too; a
/// confirmed criterion upgrades the tab to the full datasheet (M189).
#[test]
fn the_windowed_grid_filter_row_upgrades_the_tab_to_the_full_datasheet() {
    let total = datacraft_ui::row_window::WINDOW_THRESHOLD + 1;
    let mut port = MockPort::with_tables(vec![TableDef::new(
        "Many",
        vec![FieldDef::new(
            "Id",
            FieldKind::Number(NumericKind::LongInteger),
        )],
    )]);
    port.with_row_data(
        "Many",
        (0..total)
            .map(|id| vec![FieldValue::Integer(id as i64)])
            .collect(),
    );
    let mut app = App::new(Box::new(port));
    app.dispatch(Command::OpenDatabase {
        path: "many.mdb".into(),
        password: None,
        source: None,
    });
    app.dispatch(Command::OpenObject(datacraft_core::ObjectId::new(
        datacraft_core::ObjectKind::Table,
        "Many",
    )));
    let tab = app.snapshot().tabs[0].id;
    let mut harness = datasheet_harness(app);
    harness.run();
    assert!(
        harness.state().row_window(tab).is_some(),
        "the large table starts windowed"
    );
    let probes = layout_probe::drain();
    assert!(
        probes.iter().any(|(id, _)| id == "datasheet.filter.Id"),
        "the windowed grid still shows the inline filter row: {probes:?}"
    );

    click_and_type(&mut harness, "datasheet.filter.Id", "> 1000");
    harness.run();

    let live = harness
        .state()
        .snapshot()
        .tabs
        .iter()
        .find(|candidate| candidate.id == tab)
        .map(|candidate| candidate.filters.clone())
        .unwrap_or_default();
    assert_eq!(
        live.get("Id").map(String::as_str),
        Some("> 1000"),
        "the filter reached the tab state: {live:?}"
    );
    assert!(
        harness.state().row_window(tab).is_none(),
        "a confirmed filter upgrades the windowed tab"
    );
}
