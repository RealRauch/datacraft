//! Keyboard context-menu pins (step 156.2, item M182).
//!
//! Shift+F10 and the Menu key open the focused surface's context menu
//! through the same popup the secondary click paints: the active tab's
//! strip menu, the navigation selection's row menu, and the datasheet's
//! focus-cell and selected-column header menus (the grid holds the
//! keyboard focus there). The pointer path stays unchanged.

use datacraft_core::command::Command;
use datacraft_core::port::{DriverCapabilities, MockPort};
use datacraft_core::schema::{FieldDef, FieldKind, FieldValue, NumericKind, TableDef};
use datacraft_ui::app::App;
use datacraft_ui::layout_probe;
use eframe::egui;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};

fn app_with_tables(names: &[&str]) -> App {
    let mut port = MockPort::with_tables(
        names
            .iter()
            .map(|name| {
                TableDef::new(
                    name.to_string(),
                    vec![
                        FieldDef::new("Id", FieldKind::Number(NumericKind::LongInteger)),
                        FieldDef::new("Name", FieldKind::Text { max_len: 50 }),
                    ],
                )
            })
            .collect(),
    );
    for name in names {
        port.with_row_data(
            *name,
            (0..3)
                .map(|index| {
                    vec![
                        FieldValue::Integer(index as i64),
                        FieldValue::Text(format!("row{index}")),
                    ]
                })
                .collect(),
        );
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

/// Labels of every node the frame exposed (menus render their items as
/// buttons/selectables, so the open menu shows up in the tree).
fn labels(harness: &Harness<'static, App>) -> Vec<String> {
    harness
        .root()
        .children_recursive()
        .filter_map(|node| {
            let n = node.accesskit_node();
            n.label()
                .map(|label| label.to_owned())
                .or_else(|| n.value().map(|value| value.to_owned()))
        })
        .collect()
}

/// Presses Shift+F10 — the Windows context-menu convention.
fn press_shift_f10(harness: &mut Harness<'static, App>) {
    harness.event_modifiers(
        egui::Event::Key {
            key: egui::Key::F10,
            pressed: true,
            modifiers: egui::Modifiers::SHIFT,
            repeat: false,
            physical_key: None,
        },
        egui::Modifiers::SHIFT,
    );
    harness.run();
    harness.run();
}

/// Shift+F10 with no row selection and a non-datasheet focus opens the
/// active tab's strip menu — close others/left/right/all gain their
/// keyboard path (M182).
#[test]
fn shift_f10_opens_the_active_tab_menu() {
    let mut harness = shell_harness(app_with_tables(&["Alpha", "Bravo"]));
    harness.run();
    harness.run();

    press_shift_f10(&mut harness);

    let tree = labels(&harness).join("|");
    assert!(
        tree.contains("Close Others"),
        "Shift+F10 opens the active tab's menu: {tree}"
    );
    assert!(
        tree.contains("Close Tabs to the Left") && tree.contains("Close Tabs to the Right"),
        "the side-close commands are reachable: {tree}"
    );
}

/// The Menu key opens the same menu (M182).
#[test]
fn the_menu_key_opens_the_active_tab_menu() {
    let mut harness = shell_harness(app_with_tables(&["Alpha"]));
    harness.run();
    harness.run();

    harness.key_press(egui::Key::Menu);
    harness.run();
    harness.run();

    let tree = labels(&harness).join("|");
    assert!(
        tree.contains("Close Others"),
        "the Menu key opens the focused tab's menu: {tree}"
    );
}

/// Shift+F10 over the navigation selection opens that row's menu —
/// rename and delete gain their keyboard path at the focused row (M182).
#[test]
fn shift_f10_opens_the_selected_navigation_row_menu() {
    let mut harness = shell_harness(app_with_tables(&["Alpha", "Bravo"]));
    harness.run();
    harness.run();

    // A plain click selects the row and makes it the range anchor — the
    // navigation pane's focus for the keyboard request.
    harness.get_by_label("Alpha").click();
    harness.run();
    press_shift_f10(&mut harness);

    let tree = labels(&harness).join("|");
    assert!(
        tree.contains("Rename"),
        "Shift+F10 opens the selected row's menu: {tree}"
    );
}

/// Clicking a header selects its column; Shift+F10 opens that column's
/// header menu — freeze/hide and the sort commands become reachable
/// (M182).
#[test]
fn shift_f10_opens_the_selected_column_header_menu() {
    let mut harness = shell_harness(app_with_tables(&["Orders"]));
    harness.run();
    harness.run();

    // A plain header click cycles the sort AND selects the column; the
    // column selection is the header menu's keyboard anchor.
    harness.get_by_label("Id").click();
    harness.run();
    harness.run();
    press_shift_f10(&mut harness);

    let tree = labels(&harness).join("|");
    assert!(
        tree.contains("Freeze Fields"),
        "Shift+F10 opens the selected column's header menu: {tree}"
    );
    assert!(
        tree.contains("Sort Descending"),
        "the sort commands are reachable from the keyboard: {tree}"
    );
}

/// A row-selector click arms the grid's keyboard focus; Shift+F10 then
/// opens the focus cell's menu (M182).
#[test]
fn shift_f10_opens_the_focus_cell_menu_of_the_armed_grid() {
    let mut harness = shell_harness(app_with_tables(&["Orders"]));
    harness.run();
    harness.run();

    // The row-selector click arms the grid's keyboard navigation (the
    // step 40.3 gate) — the datasheet owns the keyboard focus afterwards.
    harness.get_by_label("     1").click();
    harness.run();
    harness.run();
    press_shift_f10(&mut harness);

    let tree = labels(&harness).join("|");
    assert!(
        tree.contains("Zoom Value"),
        "Shift+F10 opens the focus cell's menu: {tree}"
    );
}

/// The pointer path is unchanged: a secondary click still opens the tab
/// menu (regression pin beside the new keyboard path).
#[test]
fn the_pointer_context_menu_still_opens() {
    let mut harness = shell_harness(app_with_tables(&["Alpha", "Bravo"]));
    harness.run();
    harness.run();

    let pos = layout_probe::drain()
        .iter()
        .find(|(id, _)| id == "workspace.tab.table.bravo")
        .map(|(_, rect)| rect.center())
        .expect("tab rect recorded");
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

    let tree = labels(&harness).join("|");
    assert!(
        tree.contains("Close Others"),
        "the secondary click still opens the tab menu: {tree}"
    );
}
