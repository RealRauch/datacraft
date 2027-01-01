//! Backstage Save-page copy/password flows (step 27.2, item M14) — split
//! from `backstage.rs` to keep every file under the size gate.

use eframe::egui;

use datacraft_core::command::Command;

use crate::app::App;
use crate::i18n::t;
use crate::tooltips;

use super::pages::status_line;

/// Save-a-copy flow (step 27.2, item M14): capability-gated through the
/// core availability map, one `SaveDatabaseAs` command per click.
fn save_copy_ui(app: &mut App, ui: &mut egui::Ui, intents: &mut Vec<Command>) {
    ui.heading(t("Save a Copy"));
    let restriction =
        crate::availability::restricted(app.snapshot(), datacraft_core::availability::ids::SAVE_AS)
            .copied();
    if let Some(reason) = restriction {
        ui.weak(crate::availability::reason_text(&reason));
    }
    ui.add_enabled_ui(restriction.is_none(), |ui| {
        ui.label(t("path to the copy"));
        ui.add(
            egui::TextEdit::singleline(&mut app.shell.save_as_path)
                .desired_width(480.0)
                .hint_text(t("path to the copy")),
        );
        // The chosen file's identity at the default size (step 91.3, L53).
        crate::labels::path_field_identity(ui, &app.shell.save_as_path);
        let suggested = std::path::Path::new(app.shell.save_as_path.trim())
            .file_name()
            .map_or_else(
                || "database.mdb".to_owned(),
                |n| n.to_string_lossy().into_owned(),
            );
        let browse = ui
            .push_id("backstage.save.browse", |ui| ui.button(t("Browse…")))
            .inner;
        if tooltips::backstage_response(browse, "backstage.save.browse").clicked() {
            app.request_dialog(
                crate::dialogs::DialogRequest::SaveFile { suggested },
                crate::app::dialog_flow::DialogIntent::FillSaveCopyPath,
            );
        }
        let passwords = app
            .snapshot()
            .database
            .as_ref()
            .is_some_and(|database| database.capabilities.passwords);
        ui.add_enabled_ui(passwords || app.shell.save_as_encrypted, |ui| {
            ui.checkbox(
                &mut app.shell.save_as_encrypted,
                t("Protect with a password"),
            );
        });
        if app.shell.save_as_encrypted {
            ui.add_enabled_ui(passwords, |ui| {
                let label = ui.label(t("Password"));
                ui.add(
                    egui::TextEdit::singleline(&mut app.shell.save_as_password)
                        .password(true)
                        .desired_width(240.0),
                )
                .labelled_by(label.id);
            });
        }
        let enabled = app.snapshot().database.is_some()
            && !app.shell.save_as_path.trim().is_empty()
            && (!app.shell.save_as_encrypted
                || (passwords && !app.shell.save_as_password.is_empty()));
        let save_copy = ui
            .push_id("backstage.save.save_copy", |ui| {
                ui.add_enabled(enabled, egui::Button::new(t("Save Copy")))
            })
            .inner;
        if tooltips::backstage_response(save_copy, "backstage.save.save_copy").clicked() {
            save_copy_confirmed(app, intents);
        }
    });
}

/// The save-copy confirm path (step 38.3, item M43; parked, step 81.2,
/// item M97): a fresh target saves immediately; an existing one parks the
/// native overwrite confirmation — a declined dialog keeps the existing
/// file untouched, and everything the confirmation needs is captured at
/// park time so the late answer runs exactly this click's save.
fn save_copy_confirmed(app: &mut App, intents: &mut Vec<Command>) {
    let target = app.shell.save_as_path.trim().to_owned();
    let password = app
        .shell
        .save_as_encrypted
        .then(|| app.shell.save_as_password.clone());
    if !std::path::Path::new(&target).exists() {
        intents.push(Command::SaveDatabaseAs {
            path: target.into(),
            password,
        });
        return;
    }
    let message = crate::i18n::tr(
        "The file {path} already exists. Overwrite?",
        &[("path", &target)],
    );
    app.request_dialog(
        crate::dialogs::DialogRequest::Confirm {
            title: crate::i18n::t("Overwrite File").to_owned(),
            message,
        },
        crate::app::dialog_flow::DialogIntent::SaveCopy {
            path: target,
            password,
        },
    );
}

/// Cross-format conversion flow (phase 109, step 109.3): the open
/// family decides the single target (the same-family alternative is the
/// Save-a-copy above), one `ConvertDatabase` command per click. The
/// target must not exist — the core refuses precisely and the failure
/// surfaces in the status line, so no overwrite confirmation parks here.
fn convert_ui(app: &mut App, ui: &mut egui::Ui, intents: &mut Vec<Command>) {
    ui.heading(t("Convert Database"));
    ui.label(t("Conversion moves schema, rows and relationships into a new file of the other family. The source stays untouched; the design sidecar follows the new name."));
    let Some(database) = app.snapshot().database.as_ref() else {
        return;
    };
    // The snapshot's data copies out before the mutable buffer below.
    let (source_format, source_name) = (database.format, database.name.clone());
    let (target, button_label) = match source_format {
        datacraft_core::port::DatabaseFormat::Jet4 | datacraft_core::port::DatabaseFormat::Ace => (
            datacraft_core::port::DatabaseFormat::Sqlite,
            t("Convert to SQLite (.sqlite)"),
        ),
        datacraft_core::port::DatabaseFormat::Sqlite => (
            datacraft_core::port::DatabaseFormat::Jet4,
            t("Convert to Jet4 (.mdb)"),
        ),
        // Out of the conversion scope (roadmap §19 stage 3): the reason
        // renders where the button would sit — a dead control is a bug,
        // not a presentation choice (LESSONS #29).
        _ => {
            ui.label(t("Conversion covers Jet4/ACE and SQLite sources — this family stays outside the scope."));
            return;
        }
    };
    ui.label(t("path to the converted file"));
    ui.add(
        egui::TextEdit::singleline(&mut app.shell.convert_path)
            .desired_width(480.0)
            .hint_text(t("path to the converted file")),
    );
    // The chosen file's identity at the default size (step 91.3, L53).
    crate::labels::path_field_identity(ui, &app.shell.convert_path);
    let extension = match target {
        datacraft_core::port::DatabaseFormat::Sqlite => "sqlite",
        _ => "mdb",
    };
    let suggested = std::path::Path::new(source_name.as_str())
        .with_extension(extension)
        .to_string_lossy()
        .into_owned();
    let browse = ui
        .push_id("backstage.convert.browse", |ui| ui.button(t("Browse…")))
        .inner;
    if tooltips::backstage_response(browse, "backstage.convert.browse").clicked() {
        app.request_dialog(
            crate::dialogs::DialogRequest::SaveFile { suggested },
            crate::app::dialog_flow::DialogIntent::FillConvertPath,
        );
    }
    ui.add_space(4.0);
    let enabled = !app.shell.convert_path.trim().is_empty();
    let convert = ui
        .push_id("backstage.convert.run", |ui| {
            ui.add_enabled(enabled, egui::Button::new(button_label))
        })
        .inner;
    if tooltips::backstage_response(convert, "backstage.convert.run").clicked() {
        intents.push(Command::ConvertDatabase {
            path: app.shell.convert_path.trim().to_owned().into(),
            format: target,
        });
    }
}

/// Change/remove-password flow (step 27.2, item M14).
fn change_password_ui(app: &mut App, ui: &mut egui::Ui, intents: &mut Vec<Command>) {
    ui.heading(t("Database Password"));
    let restriction = crate::availability::restricted(
        app.snapshot(),
        datacraft_core::availability::ids::CHANGE_PASSWORD,
    )
    .copied();
    if let Some(reason) = restriction {
        ui.weak(crate::availability::reason_text(&reason));
    }
    ui.add_enabled_ui(restriction.is_none(), |ui| {
        let label = ui.label(t("New password"));
        ui.add(
            egui::TextEdit::singleline(&mut app.shell.change_password)
                .password(true)
                .desired_width(240.0),
        )
        .labelled_by(label.id);
        ui.horizontal(|ui| {
            let can_change =
                app.snapshot().database.is_some() && !app.shell.change_password.is_empty();
            let change = ui
                .push_id("backstage.save.change_password", |ui| {
                    ui.add_enabled(can_change, egui::Button::new(t("Change Password")))
                })
                .inner;
            if tooltips::backstage_response(change, "backstage.save.change_password").clicked() {
                intents.push(Command::ChangePassword {
                    new_password: Some(app.shell.change_password.clone()),
                });
            }
            let can_remove = app.snapshot().database.is_some();
            let remove = ui
                .push_id("backstage.save.remove_password", |ui| {
                    ui.add_enabled(can_remove, egui::Button::new(t("Remove Password")))
                })
                .inner;
            if tooltips::backstage_response(remove, "backstage.save.remove_password").clicked() {
                intents.push(Command::ChangePassword { new_password: None });
            }
        });
    });
}

/// Save: the sidecar path buffer and the save/load commands.
pub(super) fn save_page(app: &mut App, ui: &mut egui::Ui, intents: &mut Vec<Command>) {
    // The third section carries its heading like the other two (step
    // 91.8, item M116).
    ui.heading(t("Design Sidecar"));
    ui.label(t("path to .datacraft"));
    ui.add(
        egui::TextEdit::singleline(&mut app.shell.sidecar_path)
            .desired_width(480.0)
            .hint_text(t("path to .datacraft")),
    );
    // The chosen file's identity at the default size (step 91.3, L53).
    crate::labels::path_field_identity(ui, &app.shell.sidecar_path);
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        let enabled = !app.shell.sidecar_path.trim().is_empty();
        let save_design = ui
            .push_id("backstage.save.save_design", |ui| {
                ui.add_enabled(enabled, egui::Button::new(t("Save Design")))
            })
            .inner;
        if tooltips::backstage_response(save_design, "backstage.save.save_design").clicked() {
            intents.push(Command::SaveDesignDocument {
                path: app.shell.sidecar_path.clone().into(),
            });
        }
        let load_design = ui
            .push_id("backstage.save.load_design", |ui| {
                ui.add_enabled(enabled, egui::Button::new(t("Load Design")))
            })
            .inner;
        if tooltips::backstage_response(load_design, "backstage.save.load_design").clicked() {
            intents.push(Command::LoadDesignDocument {
                path: app.shell.sidecar_path.clone().into(),
            });
        }
    });
    ui.add_space(10.0);
    ui.separator();
    save_copy_ui(app, ui, intents);
    ui.add_space(10.0);
    ui.separator();
    convert_ui(app, ui, intents);
    ui.add_space(10.0);
    ui.separator();
    change_password_ui(app, ui, intents);
    ui.add_space(10.0);
    ui.separator();
    close_database_ui(app, ui);
}

/// Closes the open database over the bus (step 44.3, item M52): the
/// user's route back to the no-database state so another file can open.
/// Capability-independent — closing needs nothing from the driver; the
/// button gates only on a database actually being open (the dispatcher
/// answers a precise failed-noop otherwise). Routed through the staged-edit
/// close guard (step 163.1, item M188): a cancelled confirmation keeps the
/// Save page and its batch; the approved close resets the page to Home.
fn close_database_ui(app: &mut App, ui: &mut egui::Ui) {
    ui.label(t("Close the open database to open another one."));
    let enabled = app.snapshot().database.is_some();
    let close = ui
        .push_id("backstage.save.close_database", |ui| {
            ui.add_enabled(enabled, egui::Button::new(t("Close Database")))
        })
        .inner;
    if tooltips::backstage_response(close, "backstage.save.close_database").clicked() {
        app.request_close(crate::app::close_guard::CloseScope::Database);
    }
    status_line(app, ui);
}
