//! Shared helpers of the close-guard suites (step 156.1, item M181):
//! the app/harness builders, the tab addressing and the window-close
//! delivery. Included via `#[path]`; split from the suite binary for
//! the file-size gate (the binding raw-line count).

#![allow(dead_code)]

use datacraft_core::command::Command;
use datacraft_core::ids::TabId;
use datacraft_core::port::{DriverCapabilities, MockPort};
use datacraft_core::schema::{FieldDef, FieldKind, FieldValue, NumericKind, TableDef};
use datacraft_ui::app::App;
use datacraft_ui::layout_probe;
use eframe::egui;
use egui_kittest::Harness;

pub fn app_with_tables(names: &[&str]) -> App {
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

pub fn shell_harness(app: App) -> Harness<'static, App> {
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
pub fn right_click_rect(harness: &mut Harness<'static, App>, probe_id: &str) {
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
pub fn deliver_window_close_request(harness: &mut Harness<'static, App>) {
    harness
        .input_mut()
        .viewports
        .entry(egui::ViewportId::ROOT)
        .or_default()
        .events
        .push(egui::ViewportEvent::Close);
    harness.step();
}

pub fn tab_id(harness: &Harness<'static, App>, name: &str) -> TabId {
    harness
        .state()
        .snapshot()
        .tabs
        .iter()
        .find(|tab| tab.object_name == name)
        .map(|tab| tab.id)
        .unwrap_or_else(|| panic!("tab {name:?} is open"))
}

pub fn open_names(harness: &Harness<'static, App>) -> Vec<String> {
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
pub fn stage_insert(harness: &mut Harness<'static, App>, tab: TabId) {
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
pub fn click_tab_close(harness: &mut Harness<'static, App>, probe_id: &str) {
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
pub fn persisted_rows(harness: &mut Harness<'static, App>, name: &str) -> usize {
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

pub fn root_commands<'a>(harness: &'a Harness<'static, App>) -> &'a [egui::ViewportCommand] {
    &harness
        .output()
        .viewport_output
        .get(&egui::ViewportId::ROOT)
        .expect("root viewport output")
        .commands
}
