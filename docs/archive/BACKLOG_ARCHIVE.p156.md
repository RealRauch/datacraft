# BACKLOG_ARCHIVE.p156.md — Shard (Phase 156, append-only)

> Created 2026-12-16T23:39 — home for item blocks archived in the context of Phase 156 (rotation: last active phase, H14/34.2).
> Contains: items archived during Phase 156. Header is write-once — never edited.

---

### [x] M181 — Closing a tab or the window discards staged datasheet edits without asking (R16/R21) — 🟡
- **Location:** `crates/datacraft-ui/src/layout/workspace.rs` (`apply`, the five close intents), `crates/datacraft-ui/src/chrome/keys.rs` (`Shortcut::CloseTab`), `crates/datacraft-ui/src/app.rs` (no viewport close guard), `crates/datacraft-ui/src/app/edit_batch.rs` (`has_staged_edits`).
- **Problem:** Every close path — the tab's × button, its context menu, Ctrl+W, close others/left/right/all — dispatches `CloseTab` directly, and the process has no close-request handler. `has_staged_edits` is consulted only on save (`chrome/keys.rs`) and on tab switch (`app/nav_history.rs`), so closing a tab with pending cell edits silently drops the user's unsaved work. Access asks to save or discard at this point.
- **Approach:** Route every close intent through one guard: when the intent touches a tab with `has_staged_edits`, raise the existing `DialogRequest::Confirm` (apply or discard, with cancel that keeps the tab) before dispatching; add the same guard to the viewport close request so the application does not exit silently.
- **Acceptance:** Closing a tab with staged edits asks and a cancel keeps the tab and its batch; the same holds for close-others/left/right/all and the window close; kittest pins each path; no close path bypasses the guard.
- **Found:** Usability desk pass, phase 155.4 (rules R16/R21), 2026-12-09.
- **Packaged:** phase 156 (2026-12-16, step 156.1)
- **Done:** done in 9f74b14 (feat(ui): guard every close path over staged edits, 156.1); backstage Close Database filed onward as M188

---

### [x] M182 — Context menus are pointer-only — no keyboard path opens them (R11) — 🟡
- **Location:** `crates/datacraft-ui/src/nav/nav_pane.rs`, `crates/datacraft-ui/src/nav/nav_groups.rs`, `crates/datacraft-ui/src/datasheet/header.rs`, `crates/datacraft-ui/src/datasheet/grid_cells.rs`, `crates/datacraft-ui/src/datasheet/selector.rs`, `crates/datacraft-ui/src/layout/workspace.rs` (all `context_menu` call sites).
- **Problem:** Every context menu is an egui `context_menu` bound to a secondary click; no Shift+F10/Menu key opens one at the focused row, header or tab. Commands that exist only in those menus — freeze/hide column, group sort, close others/left/right — therefore have no keyboard path, contrary to R11.
- **Approach:** Add one `open_context_at_focus` seam that records the focused surface's anchor and opens the same menu on Shift+F10 or the Menu key; where a command has no other path, add a shortcut instead of keeping a menu-only affordance. The pointer path stays unchanged.
- **Acceptance:** With the keyboard only, every menu command is reachable at the focused navigation row, datasheet header/cell/row selector and tab; a kittest presses Shift+F10 and asserts the menu opens; the F1 page lists any new shortcut.
- **Found:** Usability desk pass, phase 155.4 (rule R11), 2026-12-09.
- **Packaged:** phase 156 (2026-12-16, step 156.2)
- **Done:** done in effc252 (feat(ui): open every context menu from the keyboard, 156.2)

---

### [x] L91 — Query-result empty state names the row count only, not the next action (R27/R29) — 🟢
- **Location:** `crates/datacraft-ui/src/datasheet/query_results.rs` (the `{count} result row(s)` label).
- **Problem:** An empty query result renders `0 result rows` and nothing else. The surface does not distinguish "no row matched the criteria" from "the source has no rows" and names no next step (R27/R29); the datasheet's Click-to-Add column gives an action, the query result has none.
- **Approach:** Render a sentence below the header when the result count is zero, naming the cause (criteria/filter vs empty source) and the next action (clear the criteria, edit the query, open the source table).
- **Acceptance:** An empty query result renders the sentence; a filtered-to-empty result and an empty source read are worded differently; kittest pins both; the German catalog is updated.
- **Found:** Usability desk pass, phase 155.4 (rules R27/R29), 2026-12-09.
- **Packaged:** phase 156 (2026-12-16, step 156.3)
- **Done:** done in 27af218 (feat(ui): the query-result empty state names cause and action, 156.3)

## ✅ Done Index

> One-liner per completed item (details above).

- M181 — Closing a tab or the window discards staged datasheet edits without asking (R16/R21) — done (done in 9f74b14 (feat(ui): guard every close path over staged edits, 156.1); backstage Close Database filed onward as M188)
- M182 — Context menus are pointer-only — no keyboard path opens them (R11) — done (done in effc252 (feat(ui): open every context menu from the keyboard, 156.2))
- L91 — Query-result empty state names the row count only, not the next action (R27/R29) — done (done in 27af218 (feat(ui): the query-result empty state names cause and action, 156.3))
