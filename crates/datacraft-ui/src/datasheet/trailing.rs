//! The datasheet's trailing footer rows below the grid: Back/Forward,
//! row count, Find and Replace, and the table export entries (step 48.2,
//! item M61; the new-record row moved into the grid in phase 162, item
//! M190).
//!
//! The virtualized grid fills its viewport; the caller reserves
//! [`reserve_height`] first so these footer rows stay above the status bar
//! and never paint behind it.

use eframe::egui;

use datacraft_core::export::ExportFormat;
use datacraft_core::snapshot::TabSnapshot;

use crate::app::App;
use crate::i18n::{plural, t};

/// The vertical budget the footer panels need below the grid: the row
/// with Back/Forward, count and Find/Replace, plus the export row, each
/// with the live item spacing. Computed from the theme metrics so a
/// spacing or font change moves the budget with it; the M61 rect pins
/// arbitrate the exact numbers.
pub(super) fn reserve_height(ui: &egui::Ui) -> f32 {
    let spacing = ui.spacing().item_spacing.y;
    let button = ui.spacing().interact_size.y;
    let label = ui.text_style_height(&egui::TextStyle::Small);
    spacing + label + spacing + button
}

/// The footer rows rendered after the grid — the caller reserved their
/// height before laying the grid out. The foreign-key navigation's
/// Back/Forward buttons ride the same row (step 87.2, item M103):
/// disabled while the tab's stack is empty.
pub(super) fn trailing_ui(
    app: &mut App,
    tab: &TabSnapshot,
    row_count: usize,
    ui: &mut egui::Ui,
) {
    // Two deliberate footer rows (phase 110: the four export entries no
    // longer share the navigation row — five buttons wrap unpredictably
    // at the 960-column pin and pushed the trailing panels behind the
    // status bar, the M61 class again). Navigation, count and
    // find/replace ride the first row, the export entries the second;
    // `reserve_height` budgets both so the grid never paints under them.
    ui.horizontal(|ui| {
        let back = ui
            .add_enabled(app.fk_back_len(tab.id) > 0, egui::Button::new(t("Back")))
            .on_hover_text(t("Back to the previous table and filter"));
        let forward = ui
            .add_enabled(
                app.fk_forward_len(tab.id) > 0,
                egui::Button::new(t("Forward")),
            )
            .on_hover_text(t("Forward to the next table and filter"));
        let count =
            ui.label(egui::RichText::new(plural(row_count, "{count} row", "{count} rows")).small());
        crate::layout_probe::record("datasheet.row_count", count.rect);
        if back.clicked() {
            app.fk_back(tab.id);
        }
        if forward.clicked() {
            app.fk_forward(tab.id);
        }
        if ui
            .button(t("Find and Replace…"))
            .on_hover_text(t("Search the visible rows and stage replacements."))
            .clicked()
        {
            app.open_find_replace();
        }
    });
    ui.horizontal(|ui| {
        export_buttons(app, tab, ui);
    });
}

/// The table export entries (phase 99, step 99.2; item M130): one button
/// per format, each parking the save dialog with the table's suggested
/// file name. The command runs on the answer, so the flow never blocks
/// inside the frame that asked.
fn export_buttons(app: &mut App, tab: &TabSnapshot, ui: &mut egui::Ui) {
    let csv = ui
        .button(t("Export CSV…"))
        .on_hover_text(t("Export the table to a CSV file."));
    if csv.clicked() {
        request_table_export(app, tab, ExportFormat::Csv);
    }
    let json = ui
        .button(t("Export JSON…"))
        .on_hover_text(t("Export the table to a JSON document (schema and rows)."));
    if json.clicked() {
        request_table_export(app, tab, ExportFormat::Json);
    }
    let xlsx = ui
        .button(t("Export XLSX…"))
        .on_hover_text(t("Export the table to an Excel workbook (xlsx)."));
    if xlsx.clicked() {
        request_table_export(app, tab, ExportFormat::Xlsx);
    }
    let ods = ui
        .button(t("Export ODS…"))
        .on_hover_text(t("Export the table to an OpenDocument spreadsheet (ods)."));
    if ods.clicked() {
        request_table_export(app, tab, ExportFormat::Ods);
    }
}

/// Parks the save dialog for one table export.
pub(crate) fn request_table_export(app: &mut App, tab: &TabSnapshot, format: ExportFormat) {
    app.request_dialog(
        crate::dialogs::DialogRequest::SaveFile {
            suggested: format!("{}.{}", tab.object_name, format.extension()),
        },
        crate::app::dialog_flow::DialogIntent::ExportTable {
            table: tab.object_name.clone(),
            format,
        },
    );
}
