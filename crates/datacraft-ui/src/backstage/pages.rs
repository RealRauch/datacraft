//! The backstage page bodies (step 21.3/29; card grammar step 38.2, M41).
//!
//! Every flow dispatches the same single commands as before; the templates
//! and samples render as cards with a painted mini-preview (the Excel
//! backstage grammar) instead of text lists.

use eframe::egui;
use eframe::egui::{Rect, Sense, Stroke, StrokeKind};

use datacraft_core::command::{Command, SourceSpec};

use crate::app::App;
use crate::backstage::BackstagePage;
use crate::backstage::recent::recent_databases_ui;
use crate::i18n::t;
use crate::theme::{fonts, tokens};
use crate::tooltips;

/// Right column: the selected page. The body scrolls (phase 109, step
/// 109.3): a page taller than the window — the Save page gained the
/// conversion section — stays fully reachable instead of clipping its
/// tail controls out of reach.
pub(super) fn page_body(app: &mut App, ui: &mut egui::Ui) {
    ui.add_space(12.0);
    ui.heading(t(app.shell.backstage_page.label()));
    ui.add_space(10.0);
    egui::ScrollArea::vertical().show(ui, |ui| {
        let mut intents: Vec<Command> = Vec::new();
        match app.shell.backstage_page {
            BackstagePage::Home => home_page(app, ui, &mut intents),
            BackstagePage::New => super::new_database::new_database_page(app, ui, &mut intents),
            BackstagePage::Open => open_page(app, ui, &mut intents),
            BackstagePage::Samples => samples_page(app, ui, &mut intents),
            BackstagePage::Save => super::save::save_page(app, ui, &mut intents),
            BackstagePage::Info => super::info::info_page(app, ui),
            BackstagePage::Options => super::info::options_page(app, ui),
        }
        for command in intents {
            crate::busy::dispatch_maybe_blocking(app, command);
        }
    });
}

/// Home: the open database's context plus the main flows.
fn home_page(app: &mut App, ui: &mut egui::Ui, intents: &mut Vec<Command>) {
    let database = app.snapshot().database.as_ref().map(|db| {
        (
            db.name.clone(),
            db.path.display().to_string(),
            db.format.to_string(),
            db.tables.len(),
        )
    });
    let has_database = database.is_some();
    match database {
        Some((name, path, format, tables)) => {
            ui.label(
                egui::RichText::new(format!("{name} ({format})"))
                    .strong()
                    .size(fonts::BODY_SIZE),
            );
            ui.label(egui::RichText::new(path).size(fonts::SMALL_SIZE));
            ui.label(
                egui::RichText::new(format!("{}: {tables}", t("Tables"))).size(fonts::SMALL_SIZE),
            );
        }
        None => {
            ui.label(t("No database open"));
        }
    }
    ui.add_space(12.0);
    backstage_button(app, ui, "open_page", t("Open Database"), true, |app| {
        app.shell.backstage_page = BackstagePage::Open;
    });
    backstage_button(
        app,
        ui,
        "close_database",
        t("Close Database"),
        has_database,
        |app| {
            app.request_close(crate::app::close_guard::CloseScope::Database);
        },
    );
    backstage_button(
        app,
        ui,
        "new_table",
        t("New Table"),
        has_database,
        App::create_table_flow,
    );
    backstage_button(app, ui, "save_page", t("Save Design"), true, |app| {
        app.shell.backstage_page = BackstagePage::Save;
    });
    recent_databases_ui(app, ui, intents);
    status_line(app, ui);
}

/// Open: the path buffer and the single open command.
/// The open entry accepts a path or a `file://` URI (step 65.3, item L8):
/// URI-shaped entries travel as [`SourceSpec::Uri`]; anything else keeps
/// the plain path shape.
fn open_source(entry: &str) -> Option<SourceSpec> {
    entry
        .get(..7)
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case("file://"))
        .then(|| SourceSpec::Uri(entry.to_owned()))
}

/// The open picker's database filter (step 91.3, item M111).
const DATABASE_EXTENSIONS: &[&str] = &[
    "mdb", "accdb", "sqlite", "sqlite3", "db", "xlsx", "xlsm", "xls", "xlsb",
];

fn open_page(app: &mut App, ui: &mut egui::Ui, intents: &mut Vec<Command>) {
    let label = ui.label(t("Database path"));
    let field = ui.add(
        egui::TextEdit::singleline(&mut app.shell.open_path)
            .desired_width(480.0)
            .hint_text(t("path or file:// URI")),
    );
    field.labelled_by(label.id);
    // The chosen file's identity at the default size (step 91.3, L53).
    crate::labels::path_field_identity(ui, &app.shell.open_path);
    ui.horizontal(|ui| {
        let browse = ui
            .push_id("backstage.open.browse", |ui| ui.button(t("Browse…")))
            .inner;
        if tooltips::backstage_response(browse, "backstage.open.browse").clicked() {
            // The picked path lands on a later frame (step 81.2, M97).
            app.request_dialog(
                crate::dialogs::DialogRequest::OpenFile {
                    extensions: DATABASE_EXTENSIONS,
                },
                crate::app::dialog_flow::DialogIntent::FillOpenPath,
            );
        }
        let browse_folder = ui
            .push_id("backstage.open.browse_folder", |ui| {
                ui.button(t("Browse Folder…"))
            })
            .inner;
        if tooltips::backstage_response(browse_folder, "backstage.open.browse_folder").clicked() {
            app.request_dialog(
                crate::dialogs::DialogRequest::OpenFolder,
                crate::app::dialog_flow::DialogIntent::FillOpenPath,
            );
        }
    });
    ui.add_space(8.0);
    let path = app.shell.open_path.trim();
    let enabled = !path.is_empty();
    let open = ui
        .push_id("backstage.open.open_database", |ui| {
            ui.add_enabled(enabled, egui::Button::new(t("Open Database")))
        })
        .inner;
    if tooltips::backstage_response(open, "backstage.open.open_database").clicked() {
        // Server-source readiness (step 65.3, item L8): a `file://` entry
        // opens as a source spec — the URI travels as data and the core
        // resolves it; every other scheme answers the precise
        // no-server-driver boundary in the status line below.
        let source = open_source(app.shell.open_path.trim());
        intents.push(Command::OpenDatabase {
            path: if source.is_some() {
                std::path::PathBuf::new()
            } else {
                app.shell.open_path.clone().into()
            },
            password: None,
            source,
        });
    }
    recent_databases_ui(app, ui, intents);
    status_line(app, ui);
}

/// Samples: every database file of the resolved samples folder opens in
/// one click (phase 29, H44), rendered as cards.
fn samples_page(app: &mut App, ui: &mut egui::Ui, intents: &mut Vec<Command>) {
    let Some(dir) = samples_dir() else {
        ui.label(t("No samples found"));
        status_line(app, ui);
        return;
    };
    ui.label(format!("{}: {}", t("Samples folder"), dir.display()));
    ui.add_space(6.0);
    ui.horizontal_wrapped(|ui| {
        for path in sample_files(&dir) {
            let name = path
                .file_name()
                .map_or_else(|| "?".to_owned(), |n| n.to_string_lossy().into_owned());
            if card(
                ui,
                format!("backstage.samples.{}", path.display()),
                name,
                true,
                false,
            ) {
                intents.push(Command::OpenDatabase {
                    path,
                    password: None,
                    source: None,
                });
            }
        }
    });
    status_line(app, ui);
}

/// One card: painted mini-preview over the caption, the whole card clickable
/// (Excel backstage grammar, step 38.2). Returns whether it was clicked.
pub(super) fn card(
    ui: &mut egui::Ui,
    id_salt: String,
    caption: String,
    with_data: bool,
    selected: bool,
) -> bool {
    let tokens = tokens(ui.visuals());
    let size = egui::vec2(150.0, 106.0);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let id = ui.scope_id().with((id_salt.as_str(),));
    let response = ui.interact(rect, id, Sense::click());
    let clicked = response.clicked();
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, caption.clone()));
    let preview = Rect::from_min_size(
        rect.min + egui::vec2(8.0, 8.0),
        egui::vec2(size.x - 16.0, 62.0),
    );
    ui.painter().rect_filled(preview, 2.0, tokens.canvas);
    ui.painter().rect_stroke(
        preview,
        2.0,
        Stroke::new(
            if selected { 1.6 } else { 1.0 },
            if selected {
                tokens.accent
            } else {
                tokens.border_strong
            },
        ),
        StrokeKind::Inside,
    );
    let band = Rect::from_min_max(
        preview.min + egui::vec2(6.0, 6.0),
        egui::pos2(preview.max.x - 6.0, preview.min.y + 16.0),
    );
    ui.painter().rect_filled(band, 1.0, tokens.accent_faint);
    preview_content(ui, preview, with_data);
    ui.painter().text(
        egui::pos2(rect.center().x, rect.max.y - 13.0),
        egui::Align2::CENTER_CENTER,
        caption,
        egui::FontId::proportional(fonts::SMALL_SIZE),
        tokens.text,
    );
    clicked
}

/// The painted mini-preview content: hairline grid (blank) or accent bars
/// (a database with data), like the reference thumbnails.
fn preview_content(ui: &egui::Ui, preview: Rect, with_data: bool) {
    let tokens = tokens(ui.visuals());
    let body = Rect::from_min_max(
        egui::pos2(preview.min.x + 6.0, preview.min.y + 20.0),
        preview.max - egui::vec2(6.0, 6.0),
    );
    if with_data {
        for (index, (start, end)) in [(0.05, 0.55), (0.05, 0.8), (0.05, 0.4), (0.05, 0.65)]
            .into_iter()
            .enumerate()
        {
            let y = body.min.y + 6.0 + index as f32 * 9.0;
            ui.painter().rect_filled(
                Rect::from_min_max(
                    egui::pos2(body.min.x + (body.width() * start), y),
                    egui::pos2(body.min.x + (body.width() * end), y + 4.0),
                ),
                1.0,
                tokens.accent,
            );
        }
    } else {
        for fraction in [0.25, 0.5, 0.75] {
            let x = body.min.x + body.width() * fraction;
            ui.painter().line_segment(
                [egui::pos2(x, body.min.y), egui::pos2(x, body.max.y)],
                Stroke::new(1.0, tokens.border),
            );
        }
        for fraction in [0.33, 0.66] {
            let y = body.min.y + body.height() * fraction;
            ui.painter().line_segment(
                [egui::pos2(body.min.x, y), egui::pos2(body.max.x, y)],
                Stroke::new(1.0, tokens.border),
            );
        }
    }
}

/// The macOS bundle's samples: `Contents/MacOS/datacraft` resolves to
/// `Contents/Resources/samples` (M147).
fn bundled_samples_dir(exe: &std::path::Path) -> Option<std::path::PathBuf> {
    let contents = exe.parent()?.parent()?;
    let dir = contents.join("Resources/samples");
    dir.is_dir().then_some(dir)
}

/// Resolution order of the samples folder (L6): `DATACRAFT_SAMPLES_DIR`,
/// `samples/` next to the executable, the macOS bundle's resources, the dev
/// workspace.
fn samples_dir() -> Option<std::path::PathBuf> {
    if let Ok(dir) = std::env::var("DATACRAFT_SAMPLES_DIR") {
        let dir = std::path::PathBuf::from(dir);
        if dir.is_dir() {
            return Some(dir);
        }
    }
    if let Ok(exe) = std::env::current_exe()
        && let Some(parent) = exe.parent()
    {
        let dir = parent.join("samples");
        if dir.is_dir() {
            return Some(dir);
        }
        if let Some(dir) = bundled_samples_dir(&exe) {
            return Some(dir);
        }
    }
    let workspace = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("samples");
    workspace.is_dir().then_some(workspace)
}

/// The database files of the samples folder, sorted by name.
fn sample_files(dir: &std::path::Path) -> Vec<std::path::PathBuf> {
    let mut files: Vec<std::path::PathBuf> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| {
            matches!(
                path.extension().and_then(|ext| ext.to_str()),
                Some("mdb") | Some("accdb") | Some("sqlite")
            )
        })
        .collect();
    files.sort();
    files
}

/// One backstage flow button with its convention test id and the
/// registry tooltip (step 68.2, M74).
pub(super) fn backstage_button(
    app: &mut App,
    ui: &mut egui::Ui,
    control: &str,
    label: &str,
    enabled: bool,
    action: impl FnOnce(&mut App),
) {
    let full_id = format!("backstage.{}.{control}", app.shell.backstage_page.slug());
    let response = ui
        .push_id(&full_id, |ui| {
            ui.add_enabled(enabled, egui::Button::new(label))
        })
        .inner;
    if tooltips::backstage_response(response, &full_id).clicked() {
        action(app);
    }
}

/// Last command error/notice at the bottom of the page; a click opens the
/// message history (step 68.3, item M76). The inline text truncates like
/// the status bar's (step 91.4, item L52 — one shared helper).
pub(super) fn status_line(app: &mut App, ui: &mut egui::Ui) {
    let tokens = tokens(ui.visuals());
    ui.add_space(10.0);
    let error = app.last_error();
    let notice = app.last_notice();
    let clicked = if let Some(reason) = error {
        crate::shell::notice_label(ui, &reason, tokens.danger)
    } else if let Some(notice) = notice {
        crate::shell::notice_label(ui, &notice, tokens.accent)
    } else {
        false
    };
    if clicked {
        app.open_notices();
    }
}

#[cfg(test)]
mod tests {
    use super::{DATABASE_EXTENSIONS, bundled_samples_dir};

    #[test]
    fn the_mac_os_bundle_samples_resolve_from_contents_resources() {
        let root =
            std::env::temp_dir().join(format!("datacraft-bundle-samples-{}", std::process::id()));
        let exe = root.join("Contents/MacOS/datacraft");
        let samples = root.join("Contents/Resources/samples");
        std::fs::create_dir_all(exe.parent().expect("the executable parent"))
            .expect("create Contents/MacOS");
        std::fs::create_dir_all(&samples).expect("create Contents/Resources/samples");

        assert_eq!(
            bundled_samples_dir(&exe).as_deref(),
            Some(samples.as_path())
        );
        let _ = std::fs::remove_dir_all(root);
    }

    /// Every source family the open command accepts must be selectable in
    /// the native picker; the four workbook suffixes were missing (L72).
    #[test]
    fn the_open_picker_lists_every_supported_source_family() {
        for extension in ["mdb", "accdb", "sqlite", "sqlite3", "db"] {
            assert!(
                DATABASE_EXTENSIONS.contains(&extension),
                "database suffix {extension:?} is in the picker"
            );
        }
        for extension in ["xlsx", "xlsm", "xls", "xlsb"] {
            assert!(
                DATABASE_EXTENSIONS.contains(&extension),
                "workbook suffix {extension:?} is in the picker"
            );
        }
    }
}
