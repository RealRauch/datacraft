# BACKLOG_ARCHIVE.p163.md — Shard (Phase 163, append-only)

> Created 2026-12-17T21:28 — home for item blocks archived in the context of Phase 163 (rotation: last active phase, H14/34.2).
> Contains: items archived during Phase 163. Header is write-once — never edited.

---

### [x] K6 — The screenshots update-mode artifact upload never runs - 'inputs.update == true' cannot match a typed boolean input (High gate: workflow file) — 🔴
- **Location:** `.github/workflows/screenshots.yml` (the 'Upload refreshed images' step's `if: steps.scope.outputs.run == 'true' && inputs.update == 'true'`).
- **Problem:** The update-mode dispatch rendered the full scene set (run 49930517593, 2026-12-16) but the artifact upload step was skipped: `inputs.update` is a typed boolean for `workflow_dispatch`, and GitHub's expression coercion compares `true == 'true'` as number-vs-number (1 vs NaN = false). The refreshed images therefore never reach an artifact; the 2026-12-16 drift refresh had to fall back to the failed run's `screenshot-diffs` evidence artifact (fb6a0ce).
- **Approach:** Compare without string coercion (`inputs.update` alone, or `inputs.update == true`), or read the input through an env passthrough like the render step does. High gate: the edit touches `.github/workflows/*`.
- **Acceptance:** A dispatch with `update: true` uploads the `handbook-screenshots` artifact containing all rendered PNGs; a plain push run still skips the upload step.
- **Found:** phase 157 phase-gate CI (the drift refresh), 2026-12-17.
- **Packaged:** phase 161 (2026-12-17, steps 161.1–161.2)
- **Done:** done (phase 161, commit 1aedce8; update dispatch run 50142179372 uploaded handbook-screenshots (619650 bytes), plain push run 50142170830 skipped the upload; canonical gates green)

---

### [x] M189 — Datasheet inline filter row under the column headers (per-column inputs, issue #2) — 🟡
- **Location:** `crates/datacraft-ui/src/datasheet/header.rs`, `grid.rs`, `mod.rs` (header band and grid), `filter_dialog.rs` / `filter_value.rs` / `filter_builder.rs` (current filter surfaces), `datacraft-core` table view state (`SetTableFilter` / `ClearTableFilters`), i18n catalogs, `docs/user/how-to/sort-filter-find.md`.
- **Problem:** GitHub issue #2 (fadi123go, 2026-12-09): DB Browser for SQLite shows an always-visible filter row directly under the column headers, one input per column. DataCraft offers only the column header menu's Filter…/Filter by Value… dialogs and the tab-wide Filter Builder, so narrowing several columns takes a dialog per column; there is no inline filter row in the datasheet.
- **Approach:** Render a filter row under the header band, aligned with the columns, using the same frozen-column and horizontal-scroll placement as the headers. One single-line input per column, bound to the existing per-column criteria map: confirming dispatches `SetTableFilter`, clearing the input removes that column's filter through the same command path. Keep the existing dialogs, value list and builder as the advanced path, and keep the header funnel and status-bar chip truthful. State stays session-only presentation state, no new backend semantics. Add i18n strings, a kittest pin and the handbook update; decide the windowed (>1000 rows) behaviour where sort and filter are currently disabled.
- **Acceptance:** A datasheet shows a filter input under every column header (frozen/scrolling with its column); typing a criterion and confirming filters the rows through the existing core path; clearing the input removes that column's filter; the header funnel and status-bar chip reflect the active filters; the header menu and dialogs keep working; kittest pin and canonical verification set green.
- **Found:** GitHub issue #2 (2026-12-09), triaged 2026-12-17.
- **Source:** https://github.com/RealRauch/datacraft/issues/2 (claimed there; close the issue when the item closes).
- **Packaged:** phase 162 (2026-12-17, steps 162.1–162.2)
- **Done:** done (phase 162, commits a33d22c/aeaff45/43aedb0/eb03e8a; inline per-column filter row under the headers through SetTableFilter/ClearTableFilters, frozen/scroll placement, truthful header funnel/status chip, windowed filter row upgrade, kittest pins, i18n, handbook; canonical gates green)

---

### [x] M190 — Datasheet new-record entry as the last grid row (Access asterisk row, issue #3) — 🟡
- **Location:** `crates/datacraft-ui/src/datasheet/trailing.rs` (`new_row_ui`, `trailing_ui`, `reserve_height`), `crates/datacraft-ui/src/datasheet/mod.rs` (grid height and trailing call), `grid.rs` row pass, `app/grid_state.rs` (`new_row_cells`), `flows_datasheet.rs` (`insert_new_row`), layout probe pins and handbook screenshots.
- **Problem:** GitHub issue #3 (fadi123go, 2026-12-09, clarified 2026-12-17): DataCraft renders the new-record entry as a separate strip below the grid, after the navigation/row-count row and the export buttons, while Access shows the asterisk new-record row as the last row of the table itself. The reporter wants the new-record entry as the last table row.
- **Approach:** Render the new-record entry as an additional trailing row inside the grid viewport, directly after the last displayed record (and directly under the header for an empty table), scrolling with the body and honouring frozen columns and column widths. Reuse the buffered `new_row_cells` and `insert_new_row` path, the AutoNumber disabled gate, the read-only and submission-in-flight gating and the pending-batch semantics; keep the entry non-record for cursor, selection and delete math over `row_count`. Remove or shrink the trailing panel and its `reserve_height` budget, update the M61/H61 layout pins, snapshots/screenshots and the handbook text.
- **Acceptance:** For a writable table the datasheet's last row is the editable asterisk new-record row (empty table: directly under the header); entering cells and confirming inserts through the existing command path; AutoNumber cells and the read-only/submission gates behave as before; the footer rows no longer carry the entry strip; kittest pins updated; canonical verification set green.
- **Found:** GitHub issue #3 (2026-12-09), triaged 2026-12-17.
- **Source:** https://github.com/RealRauch/datacraft/issues/3 (claimed there; close the issue when the item closes).
- **Packaged:** phase 162 (2026-12-17, steps 162.3–162.4)
- **Done:** done (phase 162, commits 8b53fd9/660f274/f93c949/eb03e8a; asterisk new-record row as last grid row inside the viewport, Enter/* selector insert, AutoNumber/read-only/submission gates, footer strip and budget removed, layout pins/snapshots/screenshots/handbook updated; canonical gates green)

---

### [x] M188 — The backstage Close Database still drops staged datasheet batches without asking — 🟡
- **Location:** `crates/datacraft-ui/src/backstage/pages.rs` (the Info page's Close Database button), `crates/datacraft-ui/src/backstage/save.rs` (`close_database_ui`), `crates/datacraft-ui/src/app/edit_batch.rs` (the `DatabaseClosed` buffer clear).
- **Problem:** Step 156.1 routed the five tab-close intents, Ctrl+W and the window close through the staged-edit guard (M181), but the backstage Close Database action still dispatches `Command::CloseDatabase` directly — `maintain_submissions` clears every edit buffer on `DatabaseClosed`, so staged datasheet edits are silently dropped on this path too. Found while implementing 156.1 (the same close-path audit), 2026-12-16.
- **Approach:** Route both backstage call sites through the close guard (a `CloseScope` variant ending in `CloseDatabase`); the save-page site must move its backstage-page reset behind the answer so a cancel stays on the Save page.
- **Acceptance:** Closing the database with staged datasheet edits asks; a cancel keeps the database open with the batch; a confirmation applies the batches first; a kittest pins the path.
- **Packaged:** phase 163 (2026-12-17, steps 163.1–163.2)
- **Done:** done (phase 163, commits b7c2bb7/32c08bd; CloseScope::Database routes both backstage Close Database call sites through the staged-edit close guard, Save page stays on cancel, kittest pins cover both pages confirm/cancel; canonical gates green)

## ✅ Done Index

> One-liner per completed item (details above).

- K6 — The screenshots update-mode artifact upload never runs - 'inputs.update == true' cannot match a typed boolean input (High gate: workflow file) — done (done (phase 161, commit 1aedce8; update dispatch run 50142179372 uploaded handbook-screenshots (619650 bytes), plain push run 50142170830 skipped the upload; canonical gates green))
- M189 — Datasheet inline filter row under the column headers (per-column inputs, issue #2) — done (done (phase 162, commits a33d22c/aeaff45/43aedb0/eb03e8a; inline per-column filter row under the headers through SetTableFilter/ClearTableFilters, frozen/scroll placement, truthful header funnel/status chip, windowed filter row upgrade, kittest pins, i18n, handbook; canonical gates green))
- M190 — Datasheet new-record entry as the last grid row (Access asterisk row, issue #3) — done (done (phase 162, commits 8b53fd9/660f274/f93c949/eb03e8a; asterisk new-record row as last grid row inside the viewport, Enter/* selector insert, AutoNumber/read-only/submission gates, footer strip and budget removed, layout pins/snapshots/screenshots/handbook updated; canonical gates green))
- M188 — The backstage Close Database still drops staged datasheet batches without asking — done (done (phase 163, commits b7c2bb7/32c08bd; CloseScope::Database routes both backstage Close Database call sites through the staged-edit close guard, Save page stays on cancel, kittest pins cover both pages confirm/cancel; canonical gates green))
