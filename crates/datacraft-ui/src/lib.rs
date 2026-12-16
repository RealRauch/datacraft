//! DataCraft desktop shell (eframe/egui) — library root.
//!
//! The four-region shell (ribbon, navigation pane, tabbed workspace,
//! status bar) driven by the headless core (`docs/ARCHITECTURE.md` §5):
//! datasheet with the new-record row, read-only design grid, QBE grid,
//! SQL window, form/report designers with palettes, relationship mapper
//! and the sidecar actions. The `datacraft` binary is a thin composition
//! root over this library; the headless kittest suite in `tests/` drives
//! the same widgets.
//!
//! Coverage policy: this crate is rendering glue only — logic lives in
//! `datacraft-core`; the crate is excluded from the coverage gate
//! (exception registry in `docs/TESTING.md`).

pub mod app;
pub mod availability;
pub mod backstage;
pub mod busy;
pub mod button_action;
pub mod clipboard;
pub mod column_order;
pub mod combo_source;
pub mod context_menu;
pub mod control_content;
pub mod datasheet;
pub mod design;
pub mod dialogs;
pub mod failure_text;
pub mod find_replace;
pub mod flows;
pub mod flows_cells;
pub mod flows_datasheet;
pub mod form_actions;
pub mod form_nav;
pub mod form_runtime;
pub mod i18n;
pub mod icons;
pub mod layout_probe;
pub mod macro_viewer;
pub mod notices_dialog;
pub mod print_host;
pub mod qbe;
pub mod relationships;
pub mod report_design;
pub mod ribbon;
pub mod row_window;
pub mod settings;
pub mod shortcuts_help;
pub mod theme;
pub mod tool_window;

// Grouped UI modules (phase 138, step 138.3; item M159). The historical
// root paths stay valid through the re-exports below.
pub mod chrome;
pub mod layout;
pub mod nav;
pub mod windows;
pub use chrome::{appearance, keys, labels, render_mode, tooltips};
pub use design::{control_properties, design_handles, designer_palette, field_dialog, form_design};
pub use dialogs::{password_prompt, rename_dialog};
pub use layout::{shell, window, workspace};
pub use nav::{nav_groups, nav_links, nav_menu, nav_pane, nav_row, nav_search, nav_sections};
pub use windows::{
    expression_window, import_window, panes, readiness_window, salvage_window, sql_window,
    vba_viewer, views_window,
};

#[cfg(test)]
mod app_tests;
#[cfg(test)]
mod close_guard_tests;
#[cfg(test)]
mod dialog_flow_tests;
#[cfg(test)]
mod keys_tests;
#[cfg(test)]
mod settings_tests;
