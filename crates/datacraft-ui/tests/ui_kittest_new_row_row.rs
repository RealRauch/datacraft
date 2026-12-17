//! Datasheet asterisk new-record row pins (phase 162, step 162.3; item
//! M190). The new-record entry is the last grid row inside the viewport,
//! directly after the records (or first in an empty body), and confirms
//! through the existing `insert_new_row` path on Enter.

use datacraft_core::command::Command;
use datacraft_core::ids::TabId;
use datacraft_core::port::{DriverCapabilities, MockPort};
use datacraft_core::schema::{FieldDef, FieldKind, FieldValue, NumericKind, TableDef};
use datacraft_ui::app::App;
use datacraft_ui::layout_probe;
use eframe::egui;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};

fn customers() -> TableDef {
    TableDef::new(
        "Customers",
        vec![
            FieldDef::new("Id", FieldKind::Number(NumericKind::LongInteger)),
            FieldDef::new("Name", FieldKind::Text { max_len: 50 }),
        ],
    )
}

fn app_with_rows(rows: Vec<Vec<FieldValue>>, capabilities: DriverCapabilities) -> (App, TabId) {
    let mut port = MockPort::with_tables(vec![customers()]);
    port.with_row_data("Customers", rows);
    port.with_capabilities(capabilities);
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

fn probe_rect(harness: &mut Harness<'static, App>, probe: &str) -> egui::Rect {
    harness.run();
    layout_probe::drain()
        .iter()
        .rev()
        .find(|(id, _)| id == probe)
        .map(|(_, rect)| *rect)
        .unwrap_or_else(|| panic!("probe rect {probe:?} recorded"))
}

fn click_probe(harness: &mut Harness<'static, App>, probe: &str) {
    let rect = probe_rect(harness, probe);
    let pos = rect.center();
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
}

/// The writable table's last grid row is the editable asterisk new-record
/// row; entering a value and pressing Enter inserts through the existing
/// path (M190).
#[test]
fn the_new_record_row_is_the_last_grid_row_and_inserts_on_enter() {
    let (app, tab) = app_with_rows(
        vec![vec![FieldValue::Integer(1), FieldValue::Text("Lena".into())]],
        DriverCapabilities::full(),
    );
    let mut harness = datasheet_harness(app);
    harness.run();
    let probes = layout_probe::drain();
    assert!(
        probes
            .iter()
            .any(|(id, _)| id == "datasheet.newrow.cell.Name"),
        "the new-record row renders editable cells: {probes:?}"
    );
    let dump = tree_dump(&harness);
    assert!(
        !dump.contains("Add record"),
        "the old footer Add record button is gone: {dump}"
    );

    let new_row = probe_rect(&mut harness, "datasheet.new_row_cells");
    let lena = harness.get_by_label("Lena").rect();
    assert!(
        new_row.top() > lena.top(),
        "the new-record row sits after the last record: row {new_row:?}, record {lena:?}"
    );

    click_probe(&mut harness, "datasheet.newrow.cell.Name");
    harness.event(egui::Event::Text("Grace".to_owned()));
    harness.run();
    harness.key_press(egui::Key::Enter);
    harness.run();
    harness.run();

    let rows = harness.state().rows_for(tab).expect("rows cached");
    assert!(
        rows.iter()
            .any(|row| row.get(1) == Some(&FieldValue::Text("Grace".into()))),
        "Enter inserted the new record: {rows:?}"
    );
    assert!(
        harness
            .state()
            .new_row_cells(tab, 2)
            .iter()
            .all(String::is_empty),
        "the inserted record cleared the entry cells"
    );
}

/// An empty table places the asterisk row as the first body row right
/// below the header/filter band (M190).
#[test]
fn an_empty_table_puts_the_asterisk_row_first_in_the_body() {
    let (app, _tab) = app_with_rows(vec![], DriverCapabilities::full());
    let mut harness = datasheet_harness(app);
    harness.run();
    let header = harness
        .root()
        .children_recursive()
        .find(|node| {
            let node = node.accesskit_node();
            format!("{:?}", node.role()) == "ColumnHeader"
                && node.label().as_deref() == Some("Id")
        })
        .map(|node| node.rect())
        .expect("the Id column header");
    let filter = probe_rect(&mut harness, "datasheet.filter.Id");
    let new_row = probe_rect(&mut harness, "datasheet.new_row_cells");
    assert!(
        new_row.top() >= header.top() && new_row.top() <= filter.bottom() + 2.0,
        "the empty body's new-record row follows the header/filter band: header {header:?}, filter {filter:?}, row {new_row:?}"
    );
}

/// A read-only source disables the new-record entry cells instead of
/// hiding the gate; the AutoNumber gate keeps its own probe (M190).
#[test]
fn a_read_only_source_disables_the_new_record_cells() {
    let capabilities = DriverCapabilities {
        write_rows: false,
        ..DriverCapabilities::full()
    };
    let (app, _tab) = app_with_rows(
        vec![vec![FieldValue::Integer(1), FieldValue::Text("Lena".into())]],
        capabilities,
    );
    let mut harness = datasheet_harness(app);
    harness.run();
    let inputs: Vec<_> = harness
        .root()
        .children_recursive()
        .filter(|node| format!("{:?}", node.accesskit_node().role()) == "TextInput")
        .collect();
    assert!(
        !inputs.is_empty(),
        "the read-only new-record row still renders disabled cells"
    );
    assert!(
        inputs
            .iter()
            .all(|node| node.accesskit_node().is_disabled()),
        "every new-record entry cell is disabled on a read-only source"
    );
}

/// Clicking into the asterisk row does not move the record cursor or
/// selection: the entry is not a record (M190).
#[test]
fn the_new_record_row_is_not_a_record_for_cursor_or_selection() {
    let (app, tab) = app_with_rows(
        vec![
            vec![FieldValue::Integer(1), FieldValue::Text("Lena".into())],
            vec![FieldValue::Integer(2), FieldValue::Text("Mara".into())],
        ],
        DriverCapabilities::full(),
    );
    let mut harness = datasheet_harness(app);
    harness.run();
    let cursor = harness.state().record_cursor(tab);
    click_probe(&mut harness, "datasheet.newrow.cell.Name");
    harness.run();
    assert_eq!(
        harness.state().record_cursor(tab),
        cursor,
        "focusing the new-record row never moves the record cursor"
    );
}
