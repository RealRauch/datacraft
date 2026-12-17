//! The close guard (step 156.1, item M181).
//!
//! Every close path routes through [`App::request_close`]: when the
//! intent's scope carries staged datasheet edits, the existing
//! `DialogRequest::Confirm` parks (apply or keep, with cancel that keeps
//! the tab and its batch — step 81.2's queued seam) and the close
//! dispatches only on the answer. [`App::guard_viewport_close`] runs the
//! same decision for the OS window close: it answers the close request
//! with `ViewportCommand::CancelClose` while staged edits exist and
//! raises the same dialog; the confirmed answer applies the batches and
//! sends the real `ViewportCommand::Close`. A clean scope dispatches
//! exactly as before — the guard never adds a dialog without risk.

use datacraft_core::command::Command;
use datacraft_core::ids::TabId;

use crate::app::App;
use crate::app::dialog_flow::DialogIntent;
use crate::dialogs::DialogRequest;
use crate::i18n::{plural, t};

/// One close intent of the shell, addressed by the tabs it would close.
/// The scope is captured when the dialog parks, so a late answer runs
/// exactly the close the user asked for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CloseScope {
    /// The one tab (the strip's Close, its context menu, middle click).
    One(TabId),
    /// Every tab except the anchor.
    Others(TabId),
    /// The tabs left of the anchor (L49).
    Left(TabId),
    /// The tabs right of the anchor (L49).
    Right(TabId),
    /// Every open tab.
    AllTabs,
    /// The whole open database (the backstage Close Database call sites).
    Database,
}

impl CloseScope {
    /// The tabs whose staged buffers this intent would drop, in tab
    /// order. An unknown id still names itself (the close answers a
    /// precise failed-noop downstream).
    pub(crate) fn tab_ids(self, tabs: &[datacraft_core::snapshot::TabSnapshot]) -> Vec<TabId> {
        match self {
            CloseScope::One(id) => vec![id],
            CloseScope::Others(anchor) => tabs
                .iter()
                .filter(|tab| tab.id != anchor)
                .map(|tab| tab.id)
                .collect(),
            CloseScope::Left(anchor) => tabs
                .iter()
                .take_while(|tab| tab.id != anchor)
                .map(|tab| tab.id)
                .collect(),
            CloseScope::Right(anchor) => tabs
                .iter()
                .skip_while(|tab| tab.id != anchor)
                .skip(1)
                .map(|tab| tab.id)
                .collect(),
            CloseScope::AllTabs | CloseScope::Database => tabs.iter().map(|tab| tab.id).collect(),
        }
    }

    /// The command(s) this intent dispatches once approved.
    fn commands(self) -> Vec<Command> {
        match self {
            CloseScope::One(tab_id) => vec![Command::CloseTab { tab_id }],
            CloseScope::Others(tab_id) => vec![Command::CloseOtherTabs { tab_id }],
            CloseScope::Left(tab_id) => vec![Command::CloseTabsToLeft { tab_id }],
            CloseScope::Right(tab_id) => vec![Command::CloseTabsToRight { tab_id }],
            CloseScope::AllTabs => vec![Command::CloseAllTabs],
            CloseScope::Database => vec![Command::CloseDatabase],
        }
    }
}

impl App {
    /// The tabs of the scope, in tab order (the contracts read this).
    pub(crate) fn scope_tabs(&self, scope: CloseScope) -> Vec<TabId> {
        scope.tab_ids(&self.snapshot().tabs)
    }

    /// One guard for every close path (step 156.1, item M181): a scope
    /// without staged edits dispatches directly; a staged scope parks
    /// the confirm dialog and closes only on the answer — a cancel keeps
    /// the tab(s) and their batch.
    pub(crate) fn request_close(&mut self, scope: CloseScope) {
        let tabs = self.scope_tabs(scope);
        let staged: Vec<TabId> = tabs
            .iter()
            .copied()
            .filter(|id| self.has_staged_edits(*id))
            .collect();
        if staged.is_empty() {
            self.dispatch_close(scope);
            return;
        }
        let message = plural(
            staged.len(),
            "This document has staged edits that are not written yet. Apply them before closing? Cancel keeps the document and its pending edits.",
            "{count} documents have staged edits that are not written yet. Apply them before closing? Cancel keeps the documents and their pending edits.",
        );
        self.request_dialog(
            DialogRequest::Confirm {
                title: t("Apply staged edits?").to_owned(),
                message,
            },
            DialogIntent::ConfirmClose { scope },
        );
    }

    /// The window-close guard (step 156.1, item M181), called once per
    /// frame before anything paints: the OS close request is answered
    /// with `CancelClose` while any tab carries staged edits and the
    /// same confirmation decides the real exit. A clean close passes
    /// through untouched.
    pub(crate) fn guard_viewport_close(&mut self, ctx: &eframe::egui::Context) {
        if self.shell.exit_after_close {
            // The confirmed exit: the batches are applied and clean, the
            // close rides through as an ordinary close request. The flag
            // fires once — the OS close event takes over from here.
            self.shell.exit_after_close = false;
            ctx.send_viewport_cmd(eframe::egui::ViewportCommand::Close);
        }
        let close_requested = ctx.input(|input| input.viewport().close_requested());
        if !close_requested {
            return;
        }
        let staged: Vec<TabId> = self
            .snapshot()
            .tabs
            .iter()
            .map(|tab| tab.id)
            .filter(|id| self.has_staged_edits(*id))
            .collect();
        if staged.is_empty() {
            return;
        }
        ctx.send_viewport_cmd(eframe::egui::ViewportCommand::CancelClose);
        if self.dialogs.pending_dialog.is_some() {
            return;
        }
        self.request_dialog(
            DialogRequest::Confirm {
                title: t("Apply staged edits?").to_owned(),
                message: t(
                    "There are staged edits that are not written yet. Apply them before exiting? Cancel keeps the application open.",
                )
                .to_owned(),
            },
            DialogIntent::ConfirmExit,
        );
    }

    /// The confirmed close: applies every staged batch in the scope,
    /// then dispatches the close. A batch that fails to apply keeps its
    /// buffer, drops the parked journal so the grid unlocks, and
    /// cancels the close with a precise reason — never a silent drop.
    pub(crate) fn close_after_applying(&mut self, scope: CloseScope) {
        let tabs = self.scope_tabs(scope);
        if !self.apply_staged_tabs(&tabs) {
            self.record_error(
                t("The staged edits could not be applied — the close was cancelled.").to_owned(),
            );
            return;
        }
        self.dispatch_close(scope);
    }

    /// Dispatches the approved close; only a confirmed database close
    /// resets the backstage page, so a cancelled Save-page dialog keeps
    /// the page in place (item M188).
    fn dispatch_close(&mut self, scope: CloseScope) {
        for command in scope.commands() {
            self.dispatch(command);
        }
        if scope == CloseScope::Database {
            self.shell.backstage_page = crate::backstage::BackstagePage::Home;
        }
    }

    /// The confirmed exit: applies every staged batch of every tab and
    /// arms the real close for the next frame.
    pub(crate) fn exit_after_applying(&mut self) {
        let tabs: Vec<TabId> = self.snapshot().tabs.iter().map(|tab| tab.id).collect();
        if !self.apply_staged_tabs(&tabs) {
            self.record_error(
                t("The staged edits could not be applied — the exit was cancelled.").to_owned(),
            );
            return;
        }
        self.shell.exit_after_close = true;
    }

    /// Submits and applies each tab's batch in order; `false` when a
    /// buffer survives (the caller cancels the close).
    fn apply_staged_tabs(&mut self, tabs: &[TabId]) -> bool {
        for tab_id in tabs {
            self.submit_datasheet_batch(*tab_id);
            self.apply_submission();
            if self.has_staged_edits(*tab_id) {
                self.discard_submission();
                return false;
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    //! The batch-apply helper's cancellation contract: a failing apply
    //! keeps its buffer and cancels the close (the guard never closes
    //! over lost edits).

    use super::*;

    #[test]
    fn a_failing_apply_cancels_the_close_and_unlocks_the_grid() {
        use datacraft_core::port::DriverCapabilities;
        use datacraft_core::port::MockPort;
        use datacraft_core::schema::{FieldDef, FieldKind, FieldValue, NumericKind, TableDef};

        let mut port = MockPort::with_tables(vec![TableDef::new(
            "Orders",
            vec![FieldDef::new(
                "Id",
                FieldKind::Number(NumericKind::LongInteger),
            )],
        )]);
        port.with_row_data("Orders", vec![vec![FieldValue::Integer(1)]]);
        port.with_write_failure("disk on fire");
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
        app.dispatch(Command::OpenObject(datacraft_core::ObjectId::new(
            datacraft_core::ObjectKind::Table,
            "Orders",
        )));
        let tab = app.snapshot().tabs[0].id;
        app.stage_row_insert(tab, vec![FieldValue::Text("new".into())]);

        let tabs = app.scope_tabs(CloseScope::AllTabs);
        assert!(
            !app.apply_staged_tabs(&tabs),
            "the failed apply cancels the close"
        );
        assert!(
            app.has_staged_edits(tab),
            "the failed apply keeps its buffer"
        );
        assert!(
            app.snapshot().pending_write.is_none(),
            "the parked journal is dropped so the grid unlocks"
        );
    }
}
