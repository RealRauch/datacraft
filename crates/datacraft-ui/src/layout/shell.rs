//! Application frame and status bar (steps 5.1/12.4, items H17/H14).
//!
//! The four-region frame (ribbon, navigation pane, workspace, status bar)
//! and the status bar's record-navigation box. Pure paint over the snapshot
//! and the per-tab cursors.

use eframe::egui;

use datacraft_core::command::Command;
use datacraft_core::snapshot::UiStateSnapshot;

use crate::app::App;
use crate::i18n::{t, tr};
use crate::theme::fonts;
use crate::theme::tokens;

/// Status-line keys with a table count (the catalog parity test enumerates
/// them).
pub(crate) const STATUS_TABLE: &str = "{database} ({format}) — {count} table";
pub(crate) const STATUS_TABLES: &str = "{database} ({format}) — {count} tables";

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        // The dialog poll leads the frame (step 81.2, item M97): an
        // answer from a previous frame runs its parked intent before
        // anything paints — including the backstage early-return below.
        self.poll_dialogs();
        // The window-close guard answers the OS close request while
        // staged edits exist (step 156.1, item M181) — before anything
        // paints, so a confirmed exit closes at this frame's end.
        self.guard_viewport_close(ui.ctx());
        self.rescue_window_position(ui.ctx());
        self.capture_window_geometry(ui.ctx());
        self.sync_window_title(ui.ctx());
        crate::keys::handle(self, ui.ctx());
        crate::appearance::apply(ui.ctx(), self.appearance_setting());
        crate::theme::apply(ui.ctx());
        // The low-power policy wins over the theme defaults (step 92.6,
        // item L51): zero animations, no blurred shadows, interaction
        // repaints capped, idle repaints zero.
        crate::render_mode::apply(ui.ctx(), self.shell.render_mode);
        // The messages dialog belongs to every surface (step 68.3, M76) —
        // including the full-page backstage, whose status line links here.
        crate::busy::busy_frame(self, ui);
        crate::notices_dialog::notices_dialog(self, ui);
        crate::shortcuts_help::shortcuts_help(self, ui);
        crate::views_window::view_editor(self, ui);
        crate::rename_dialog::rename_dialog(self, ui);
        crate::field_dialog::field_dialog(self, ui);
        crate::nav_groups::group_dialog(self, ui);
        let tokens = tokens(ui.visuals());

        // The File tab owns a full-page backstage (step 21.3, U7): it
        // replaces ribbon, navigation pane, workspace and status bar.
        if self.shell.active_ribbon_tab == "file" {
            crate::backstage::backstage_ui(self, ui);
            return;
        }

        egui::Panel::top("datacraft.ribbon")
            .frame(egui::Frame::side_top_panel(ui.style()).fill(tokens.ribbon))
            .show(ui, |ui| {
                crate::ribbon::ribbon_ui(self, ui);
                crate::layout_probe::record("shell.ribbon_panel", ui.max_rect());
            });

        if self.snapshot().nav_pane_visible {
            egui::Panel::left("datacraft.navpane")
                .resizable(true)
                .default_size(220.0)
                .frame(egui::Frame::side_top_panel(ui.style()).fill(tokens.panel))
                .show(ui, |ui| {
                    crate::nav_pane::nav_pane_ui(self, ui);
                    crate::layout_probe::record("shell.navpane_panel", ui.max_rect());
                });
        }

        egui::Panel::bottom("datacraft.status")
            .frame(egui::Frame::side_top_panel(ui.style()).fill(tokens.chrome))
            .show(ui, |ui| {
                crate::layout_probe::record("shell.status_panel", ui.max_rect());
                let mut filter_intent: Option<Command> = None;
                ui.horizontal(|ui| {
                    // Left: database context (Access convention — the active
                    // document's object replaces the generic count).
                    let active = self.snapshot().active_tab.and_then(|id| {
                        self.snapshot()
                            .tabs
                            .iter()
                            .find(|t| t.id == id)
                            .map(|t| (t.object_kind.clone(), t.object_name.clone()))
                    });
                    ui.label(
                        egui::RichText::new(status_label(
                            self.snapshot(),
                            active.as_ref().map(|(k, n)| (k.as_str(), n.as_str())),
                        ))
                        .size(fonts::CHROME.size)
                        .extra_letter_spacing(fonts::CHROME.tracking_points()),
                    );
                    let error = self.last_error();
                    let notice = self.last_notice();
                    if let Some(reason) = error
                        && notice_label(ui, &reason, tokens.danger)
                    {
                        self.open_notices();
                    } else if let Some(notice) = notice
                        && notice_label(ui, &notice, tokens.accent)
                    {
                        self.open_notices();
                    }
                    // Access co-existence (step 53.2, item M59): a detected
                    // lock file stands as a persistent muted notice — the
                    // session opened read-only and the remedy rides the
                    // hover text.
                    if let Some(file) = self
                        .snapshot()
                        .database
                        .as_ref()
                        .and_then(|db| db.lock_file.clone())
                    {
                        let notice = ui
                            .label(
                                egui::RichText::new(tr(LOCK_NOTICE_STATUS, &[("file", &file)]))
                                    .small(),
                            )
                            .on_hover_text(tr(LOCK_NOTICE_DETAIL, &[("file", &file)]));
                        // The full-shell semantic tree culls static text
                        // (buttons survive, labels do not — the M60/M61
                        // evidence), so presence pins through the rect
                        // seam; the text is pinned end-to-end by the Info
                        // page kittest and the i18n kernel tests.
                        crate::layout_probe::record("status.lock_notice", notice.rect);
                    }
                    // Filter chip (step 44.5, M54; per-filter removal step
                    // 69.5, M83): the label carries the count, the menu
                    // lists every active filter with a remove action, plus
                    // the clear-all entry; otherwise the placeholder
                    // (step 21.7, U11) stays muted.
                    if let Some((kind, table)) = active.as_ref()
                        && kind == "table"
                    {
                        let filters = self
                            .snapshot()
                            .tabs
                            .iter()
                            .find(|tab| tab.object_name == *table)
                            .map(|tab| tab.filters.clone())
                            .unwrap_or_default();
                        filter_intent = filter_chip_ui(ui, table, &filters);
                    } else {
                        ui.push_id("status.filter", |ui| {
                            ui.add_enabled(false, egui::Button::new(t("Filter")))
                                .on_hover_text(t("No filter is active."));
                        });
                    }
                    // Right: the record-navigation box over the active view's
                    // record domain (rows / results / form record / pages).
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        self.record_navigation_ui(ui);
                    });
                });
                if let Some(command) = filter_intent {
                    self.dispatch(command);
                }
            });

        // Docked task panes (step 92.2, item M108): declared before the
        // central workspace so egui reserves the edge — the workspace can
        // never overlap the docked pane. While the pane floats, the host
        // renders nothing and the window paints after the workspace
        // (unchanged behavior).
        let sql_open = self.snapshot().sql_window_open;
        crate::panes::pane_panel(
            self,
            ui,
            crate::panes::PaneSpec {
                surface: "sql",
                title: "SQL",
                probe: "panes.sql_panel",
            },
            sql_open,
            crate::sql_window::sql_pane_content,
            |app| {
                app.dispatch(Command::ToggleSqlWindow);
            },
        );

        // Dock rollout (step 93.1, item M125): the relationships mapper
        // is the second docked surface — same host, its own geometry.
        let relationships_open = self.snapshot().relationship_mapper_open;
        crate::panes::pane_panel(
            self,
            ui,
            crate::panes::PaneSpec {
                surface: "relationships",
                title: "Relationships",
                probe: "panes.relationships_panel",
            },
            relationships_open,
            crate::relationships::mapper_pane_content,
            crate::relationships::close_mapper,
        );

        // Dock rollout (step 93.2, item M125): the expression window is
        // the third docked surface — same host, its own geometry.
        let expression_open = self.snapshot().expression_window_open;
        crate::panes::pane_panel(
            self,
            ui,
            crate::panes::PaneSpec {
                surface: "expression",
                title: "Expression",
                probe: "panes.expression_panel",
            },
            expression_open,
            crate::expression_window::expression_pane_content,
            |app| {
                app.dispatch(Command::ToggleExpressionWindow);
            },
        );

        crate::workspace::workspace_ui(self, ui);

        crate::relationships::mapper_window(self, ui);
        crate::sql_window::sql_window(self, ui);
        crate::import_window::import_window_ui(self, ui);
        crate::expression_window::expression_window(self, ui);
        crate::readiness_window::readiness_window(self, ui);
        crate::salvage_window::salvage_window(self, ui);
        crate::password_prompt::password_prompt(self, ui);
        // The low-power overlay paints above every surface (step 92.6,
        // item L51).
        crate::render_mode::overlay(self, ui);
    }

    fn on_exit(&mut self) {
        // Settings are best-effort on shutdown: no surface is left to
        // report a failure.
        let _ = self.persist_settings();
    }
}

impl App {
    /// Keeps the viewport title on the Access convention without per-frame
    /// commands: only a changed title is sent (step 21.7, U11).
    fn sync_window_title(&mut self, ctx: &egui::Context) {
        let title = window_title(self.snapshot());
        if title != self.shell.window_title {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(title.clone()));
            self.shell.window_title = title;
        }
    }

    /// The status bar's record-navigation box (step 12.4): `◀ 3 of 12 ▶`
    /// over the active tab's record domain. Paint-only presentation state —
    /// each view kind maps to its own record cursor.
    fn record_navigation_ui(&mut self, ui: &mut egui::Ui) {
        let snapshot = self.snapshot().clone();
        let Some(active) = snapshot
            .active_tab
            .and_then(|id| snapshot.tabs.iter().find(|t| t.id == id).cloned())
        else {
            return;
        };
        let (current, len) = match active.object_kind.as_str() {
            // Queries walk their result set; forms navigate their source
            // rows (the maintain_caches pass loads them per form tab).
            "query" => (
                self.record_cursor(active.id),
                self.results_for(active.id).map_or(0, |r| r.rows.len()),
            ),
            "report" => (
                self.preview_page(active.id),
                self.preview_pages(active.id).len(),
            ),
            // Tables read the record cursor their own `step_record` writes
            // (step 48.1, item M60): the counter used to read the form
            // cursor, which never moves for tables, so every click
            // recomputed the same target and the arrows appeared dead.
            "form" => (
                self.form_record(active.id),
                self.rows_for(active.id).map_or(0, Vec::len),
            ),
            _ => (
                self.record_cursor(active.id),
                self.rows_for(active.id).map_or(0, Vec::len),
            ),
        };
        if len == 0 {
            return;
        }
        let current = current.min(len - 1);
        // The outer status layout is right-to-left; this box reads its
        // own order left-to-right (step 45.2): previous on the left of
        // the counter, next on the right.
        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
            self.record_navigation_row(ui, &active, current, len);
        });
    }

    /// The navigation row in reading order (step 45.2).
    fn record_navigation_row(
        &mut self,
        ui: &mut egui::Ui,
        tab: &datacraft_core::snapshot::TabSnapshot,
        current: usize,
        len: usize,
    ) {
        if ui
            .small_button("\u{25c0}\u{25c0}")
            .on_hover_text(t("First"))
            .clicked()
            && current > 0
        {
            self.step_record(tab, 0, len);
        }
        if ui.small_button("\u{25c0}").clicked() && current > 0 {
            self.step_record(tab, current - 1, len);
        }
        ui.label(
            egui::RichText::new(tr(
                "{current} of {total}",
                &[
                    ("current", &(current + 1).to_string()),
                    ("total", &len.to_string()),
                ],
            ))
            .small(),
        );
        if ui.small_button("\u{25b6}").clicked() && current + 1 < len {
            self.step_record(tab, current + 1, len);
        }
        if ui
            .small_button("\u{25b6}\u{25b6}")
            .on_hover_text(t("Last"))
            .clicked()
            && current + 1 < len
        {
            self.step_record(tab, len - 1, len);
        }
    }

    /// Writes the stepped record position into the active view's cursor.
    fn step_record(&mut self, tab: &datacraft_core::snapshot::TabSnapshot, to: usize, len: usize) {
        match tab.object_kind.as_str() {
            "table" | "query" => self.set_record_cursor(tab.id, to, len),
            "form" => self.set_form_record(tab.id, to),
            "report" => self.set_preview_page(tab.id, to),
            _ => {}
        }
    }
}

/// Localized viewport title (Access convention): `{db} : Database
/// ({format})`, the plain app name while nothing is open (step 21.7, U11).
pub(crate) fn window_title(snapshot: &UiStateSnapshot) -> String {
    let Some(db) = &snapshot.database else {
        return "DataCraft".to_owned();
    };
    tr(
        "{database} : Database ({format})",
        &[("database", &db.name), ("format", &db.format.to_string())],
    )
}

/// The Access lock-file notice keys (step 53.2, item M59): the status
/// line is short (the full remedy rides the hover text), the Info page
/// renders the detail verbatim — one const per key so the two sites and
/// the catalog cannot drift.
pub(crate) const LOCK_NOTICE_STATUS: &str = "Read-only — Access lock file {file}";
pub(crate) const LOCK_NOTICE_DETAIL: &str = "The database opens read-only because an Access lock file ({file}) exists — close it in Access and remove the lock file to edit it here.";

/// A status message that opens the message history on click (step 68.3,
/// item M76): the inline text clips to the available width with an
/// ellipsis (step 91.4, item L52) — the full text rides the hover, the
/// click contract is unchanged. Shared by the backstage pages; the label
/// rect rides the layout probe under the `status.notice` id.
pub(crate) fn notice_label(ui: &mut egui::Ui, text: &str, color: egui::Color32) -> bool {
    let shown = truncate_to_width(ui, text, ui.available_width());
    let truncated = shown != text;
    let response = ui
        .add(egui::Label::new(egui::RichText::new(shown).color(color)).sense(egui::Sense::click()));
    crate::layout_probe::record("status.notice", response.rect);
    let hint = t("Click to open the message history.");
    if truncated {
        response
            .on_hover_text(format!("{text}\n\n{hint}"))
            .clicked()
    } else {
        response.on_hover_text(hint).clicked()
    }
}

/// Pure width math over the label font (step 91.4, item L52): a fitting
/// text passes through unchanged, otherwise the longest head that still
/// fits with an ellipsis wins.
fn truncate_to_width(ui: &egui::Ui, text: &str, max_width: f32) -> String {
    let font = egui::TextStyle::Body.resolve(ui.style());
    let width_of = |candidate: &str| -> f32 {
        ui.ctx().fonts_mut(|fonts| {
            fonts
                .layout_no_wrap(candidate.to_owned(), font.clone(), egui::Color32::WHITE)
                .size()
                .x
        })
    };
    if width_of(text) <= max_width {
        return text.to_owned();
    }
    // Binary search for the longest head that fits with the ellipsis
    // (prefix widths grow monotonically); `low` only ever advances on a
    // width-verified candidate.
    let heads: Vec<char> = text.chars().collect();
    let mut low = 0usize;
    let mut high = heads.len();
    while low < high {
        let mid = (low + high).div_ceil(2);
        let candidate: String = heads[..mid].iter().collect::<String>() + "…";
        if width_of(&candidate) <= max_width {
            low = mid;
        } else {
            high = mid - 1;
        }
    }
    let mut shown: String = heads[..low].iter().collect();
    shown.push('…');
    shown
}

/// Localized status-bar line (Access convention): built UI-side from the
/// locale-neutral snapshot — core's `status_line` stays English for
/// headless clients (ADR-4).
fn status_label(snapshot: &UiStateSnapshot, active: Option<(&str, &str)>) -> String {
    let Some(db) = &snapshot.database else {
        return t("No database open").to_owned();
    };
    let format = db.format.to_string();
    match active {
        Some((_, name)) => tr(
            "{database} ({format}) — {name}",
            &[("database", &db.name), ("format", &format), ("name", name)],
        ),
        None => {
            let count = db.tables.len();
            let key = if count == 1 {
                STATUS_TABLE
            } else {
                STATUS_TABLES
            };
            tr(
                key,
                &[
                    ("database", &db.name),
                    ("format", &format),
                    ("count", &count.to_string()),
                ],
            )
        }
    }
}

/// The status-bar filter chip (step 44.5, item M54; per-filter removal
/// step 69.5, item M83): the label carries the count, the menu lists every
/// active filter with a remove action (`SetTableFilter` with `None`
/// criteria), plus the clear-all entry (`ClearTableFilters`). Returns the
/// single command a click collected.
pub fn filter_chip_ui(
    ui: &mut egui::Ui,
    table: &str,
    filters: &std::collections::BTreeMap<String, String>,
) -> Option<Command> {
    let mut intent = None;
    ui.push_id("status.filter", |ui| {
        if filters.is_empty() {
            ui.add_enabled(false, egui::Button::new(t("Filter")))
                .on_hover_text(t("No filter is active."));
            return;
        }
        ui.menu_button(format!("{} ({})", t("Filter"), filters.len()), |ui| {
            for (field, criteria) in filters {
                if ui.button(format!("{field}: {criteria}")).clicked() {
                    intent = Some(Command::SetTableFilter {
                        table: table.to_owned(),
                        field: field.clone(),
                        criteria: None,
                    });
                    ui.close();
                }
            }
            ui.separator();
            if ui.button(t("Clear all filters")).clicked() {
                intent = Some(Command::ClearTableFilters {
                    table: table.to_owned(),
                });
                ui.close();
            }
        })
        .response
        .on_hover_text(t("Click to inspect or remove the active filters."));
    });
    intent
}
