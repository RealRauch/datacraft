# UI usability guidelines (M180)

> The checkable usability rulebook for the DataCraft desktop shell. The
> aesthetic review protocol in `docs/UI-DESIGN-REVIEW.md` judges density,
> typography and spacing; this file judges whether a surface can be used:
> keyboard paths, focus, edit safety, error honesty, empty states and
> accessibility.
>
> **Binding.** A usability finding cites a rule id (`R1`…`R36`). A rule is
> only `met` with evidence — a test name or a named code path. Every gap the
> traceability matrix records exists as its own open `BACKLOG.md` item.
>
> **Provenance.** Each rule carries one tag:
>
> | Tag | Meaning |
> | --- | --- |
> | `[MS-OFFICE]` | Distilled from Microsoft's Office add-in design guidance |
> | `[MS-WINDOWS]` | Distilled from the Windows app design, commanding, usability or accessibility guidance |
> | `[ACCESS-DOC]` | Distilled from Microsoft's Access support documentation (structure only) |
> | `[OBSERVED]` | Derived from our own code, tests or review findings |
> | `[HOUSE]` | A DataCraft decision (ADR, AGENTS rule, architecture constraint) |
>
> Structure facts are restated in our own words; no Microsoft text, graphic,
> icon or screenshot is copied (ARCHITECTURE §12). The rule ids are stable:
> an id is never reused or renumbered, new rules are appended, and the
> catalog stays at or below 40 rules (currently 36).

## 1. Task and navigation

### R1 — The document stays the focus

- **Provenance:** `[MS-OFFICE]`
- **Rule:** Chrome frames the open object; no chrome element takes the space or attention the document needs, and no tool window, dialog or overlay opens without a user action.
- **Check:** With a table open the grid is the largest area at 1280×800 and at the 960×600 minimum, and a fresh load opens no additional window.
- **Source:** Design the UI of Office Add-ins — content over chrome, https://learn.microsoft.com/en-us/office/dev/add-ins/design/add-in-design, read 2026-12-09.

### R2 — One object, one tab

- **Provenance:** `[OBSERVED]`
- **Rule:** Activating an object that is already open focuses its tab; a second tab for the same object is never created, whether the activation comes from the navigation pane, the ribbon, a key follow or the headless wire.
- **Check:** Open the same table twice from both surfaces and assert that the tab count stays one and the existing tab gains focus.
- **Observed:** Phase 88.3 tab-reuse policy, `crates/datacraft-ui/src/app/lifecycle.rs`, `crates/datacraft-ui/tests/ui_kittest_tab_close_sides.rs`.

### R3 — The pane shows the whole inventory

- **Provenance:** `[ACCESS-DOC]`
- **Rule:** Every object kind the snapshot reports appears in exactly one navigation-pane group; read-only inventory (native forms/reports, linked tables, indexes) is visible and marked read-only instead of hidden.
- **Check:** Compare the object kinds in the `UiStateSnapshot` with the group list in a kittest — no kind missing, none listed twice.
- **Source:** Use the Navigation Pane — Object Type category, https://support.microsoft.com/en-us/access/use-the-navigation-pane, read 2026-12-09.

### R4 — Navigation state is visible

- **Provenance:** `[MS-WINDOWS]`
- **Rule:** Category, group filter, sort order and the search text each render their current value; a control that changes one of them shows the result instead of a neutral label.
- **Check:** Set each of the four in turn and assert the rendered label or indicator, including an active marker on the chosen sort order.
- **Source:** Commanding basics — provide command feedback, https://learn.microsoft.com/en-us/windows/apps/design/basics/commanding-basics, read 2026-12-09.

### R5 — An empty workspace has a next step

- **Provenance:** `[HOUSE]`
- **Rule:** With no document open the shell lands on the backstage and offers open, create and recent entries; it never presents a blank canvas without an action.
- **Check:** Start without a database and close the last tab; both states show the backstage as the active page.
- **Observed:** Phase 75.1 (L41), `crates/datacraft-ui/tests/ui_kittest_backstage_flows.rs`.

## 2. Commanding

### R6 — A command names its effect

- **Provenance:** `[MS-WINDOWS]`
- **Rule:** Every ribbon, quick-access and context-menu command has a label and a tooltip that states what it does to which object; a disabled command states the reason instead of going silent.
- **Check:** The tooltip registry resolves every action id, and a `DisabledIn` state renders its reason text.
- **Source:** Commanding basics — choose the right command elements, https://learn.microsoft.com/en-us/windows/apps/design/basics/commanding-basics, read 2026-12-09.

### R7 — One command, one path

- **Provenance:** `[HOUSE]`
- **Rule:** Ribbon, context menu, keyboard and headless wire dispatch the same core command with the same arguments; no surface implements a private variant of a user-visible action.
- **Check:** The kittest and `server_e2e` pins for an action assert the same snapshot transition, and the call sites name one command.
- **Observed:** AGENTS §6 (GUI is not privileged), `crates/datacraft-core/src/command/`.

### R8 — Destructive actions confirm or undo

- **Provenance:** `[MS-WINDOWS]`
- **Rule:** Permanent deletion and overwrite ask before acting and name the object; reversible actions (row edit, rename, cell change) offer undo or discard instead of a prompt.
- **Check:** Deleting a table, database or relationship shows a confirmation with the object name; Escape reverses a staged row edit.
- **Source:** Commanding basics — when to confirm or undo actions, https://learn.microsoft.com/en-us/windows/apps/design/basics/commanding-basics, read 2026-12-09.

### R9 — Commands sit on the object they affect

- **Provenance:** `[MS-WINDOWS]`
- **Rule:** Column commands live on the column header, record commands on the row, object commands on the object's navigation row; a command is not duplicated on an unrelated surface.
- **Check:** The header menu holds only column actions and the navigation row menu only object actions.
- **Source:** Commanding basics — place commands on the right surface, https://learn.microsoft.com/en-us/windows/apps/design/basics/commanding-basics, read 2026-12-09.

### R10 — No dead affordance

- **Provenance:** `[OBSERVED]`
- **Rule:** A control that cannot act is disabled with a visible reason or absent; it never opens an empty menu or completes without an effect.
- **Check:** The category dropdown, the new-view affordance and every context menu have a non-empty effect; review findings L57 and L58 stay closed.
- **Observed:** Review findings 11–15, `crates/datacraft-ui/src/nav/nav_menu.rs`.

## 3. Keyboard and focus

### R11 — Every pointer action has a keyboard path

- **Provenance:** `[MS-WINDOWS]`
- **Rule:** Every command reachable by pointer is reachable by keyboard, through a shortcut or by focusing the control; the F1 page lists the shortcuts that exist.
- **Check:** The shortcut table and the F1 page agree, and every surface without a shortcut is reachable by tab alone.
- **Source:** Accessibility overview — keyboard support, https://learn.microsoft.com/en-us/windows/apps/design/accessibility/accessibility-overview, read 2026-12-09.
- **Observed:** M182 — Shift+F10/Menu key open the focused surface's context menu (`crates/datacraft-ui/src/context_menu.rs`, `crates/datacraft-ui/tests/ui_kittest_context_menu.rs`); the row selector's only command stays the Del key.

### R12 — Focus is visible and lands somewhere defined

- **Provenance:** `[MS-WINDOWS]`
- **Rule:** The focused control is visibly marked, and after every action focus moves to a named target (the edited cell, the first dialog field, the grid after a dialog closes).
- **Check:** Open and close each dialog and assert the focus target; tabbing never leaves the window without a visible marker.
- **Source:** Accessibility overview — basic accessibility information, https://learn.microsoft.com/en-us/windows/apps/design/accessibility/accessibility-overview, read 2026-12-09.

### R13 — Tab order follows reading order

- **Provenance:** `[MS-WINDOWS]`
- **Rule:** Keyboard order follows the visual order of a surface; no control is skipped and none is reached twice.
- **Check:** Tab through each dialog and tool window and compare the order with the painted order.
- **Source:** Accessibility overview — keyboard support, https://learn.microsoft.com/en-us/windows/apps/design/accessibility/accessibility-overview, read 2026-12-09.

### R14 — Escape cancels, Enter commits

- **Provenance:** `[OBSERVED]`
- **Rule:** Escape discards the pending edit or dialog and Enter commits it, uniformly across dialogs, datasheet cells, form fields and the filter builder.
- **Check:** The dialog and edit suites assert both keys on each surface.
- **Observed:** `crates/datacraft-ui/tests/ui_kittest_dialogs.rs`, `crates/datacraft-ui/tests/ui_kittest_edit.rs`.

### R15 — Shortcuts are discoverable and platform-correct

- **Provenance:** `[OBSERVED]`
- **Rule:** Every shortcut label comes from the platform-aware formatter (⌘ on macOS), and F1 opens the complete list.
- **Check:** The shortcut help page renders the same rows as the shortcut table for both platforms.
- **Observed:** M99, `crates/datacraft-ui/src/chrome/keys.rs`, `crates/datacraft-ui/tests/ui_kittest_shortcuts_help.rs`.

## 4. Data entry and edit safety

### R16 — Edits are staged, visible and reversible until saved

- **Provenance:** `[HOUSE]`
- **Rule:** A datasheet edit is a pending change marked in the row chrome and reaches the store only on save; Escape discards it, and closing the tab with pending edits asks first.
- **Check:** The batch and delete suites assert the pending marker, the discard path and the close prompt.
- **Observed:** H61 (`crates/datacraft-ui/src/app/edit_batch.rs`, `crates/datacraft-ui/tests/ui_kittest_batch.rs`); M181 — the close guard asks over every close path (`crates/datacraft-ui/src/app/close_guard.rs`, `crates/datacraft-ui/tests/ui_kittest_close_guard.rs`).

### R17 — Invalid input is refused before it reaches the store

- **Provenance:** `[HOUSE]`
- **Rule:** Type, length, required and relationship rules are checked at the edit boundary, and the message names the field and the rule; the store never rejects what the form could have caught.
- **Check:** Entering an invalid value answers with the field name and the violated rule, and no command reaches the core.
- **Observed:** M8, M137, `crates/datacraft-core/src/command/`.

### R18 — A read-only source looks read-only

- **Provenance:** `[HOUSE]`
- **Rule:** When the driver reports a capability as absent, the affordance is disabled with the driver's reason; read-only sources (CSV, workbook, linked table, lock-file session) never present edit controls as active.
- **Check:** The snapshot capability map drives the disabled state, and the read-only surfaces show the notice instead of an editable grid.
- **Observed:** ADR-7 capability map, `crates/datacraft-ui/src/availability.rs`, `crates/datacraft-ui/tests/ui_kittest_native_objects.rs`.

### R19 — Generated values are marked and not editable

- **Provenance:** `[OBSERVED]`
- **Rule:** AutoNumber and other generated columns explain why they are not editable and reject typed values before dispatch.
- **Check:** The AutoNumber suite asserts the hint and the pre-dispatch refusal.
- **Observed:** M114, `crates/datacraft-ui/tests/ui_kittest_autonumber.rs`.

### R20 — Bulk operations validate before they change anything

- **Provenance:** `[OBSERVED]`
- **Rule:** Paste and fill check arity, size and target before the first cell changes; a rejected bulk operation leaves the grid untouched.
- **Check:** An oversized or mismatched paste is refused and the grid state is compared before and after.
- **Observed:** M101, `crates/datacraft-ui/tests/ui_kittest_clipboard.rs`, `crates/datacraft-ui/tests/ui_kittest_fill_clear.rs`.

### R21 — Nothing is lost on close

- **Provenance:** `[MS-WINDOWS]`
- **Rule:** Closing a tab, window or the application with pending edits either saves, asks or refuses — it never discards silently.
- **Check:** Close with pending edits and assert the prompt; cancelling keeps the edit.
- **Source:** Commanding basics — when to confirm or undo actions, https://learn.microsoft.com/en-us/windows/apps/design/basics/commanding-basics, read 2026-12-09.
- **Observed:** M181 — every close path (the five tab-strip intents, Ctrl+W, the window close) routes through the guard; the backstage Close Database path is filed as M188.

## 5. Feedback and errors

### R22 — Failures are actionable

- **Provenance:** `[MS-WINDOWS]`
- **Rule:** An error states what failed, on which object, why, and what the user can do next; the wording is plain, and the machine-readable code stays available beside the text.
- **Check:** Every entry in the failure catalog names object, reason and next step, and known codes resolve to localized text.
- **Source:** Top 10 tips for Microsoft style and voice — write like you speak, https://learn.microsoft.com/en-us/style-guide/top-10-tips-style-voice, read 2026-12-09.

### R23 — A path appears exactly once

- **Provenance:** `[OBSERVED]`
- **Rule:** When a failure names a file, the path is rendered once; an outer layer does not repeat what an inner layer already carries.
- **Check:** A failing import shows one path followed by the reason, as pinned by the import suite.
- **Observed:** M112, `crates/datacraft-ui/tests/ui_kittest_import.rs`.

### R24 — Long messages truncate with a way to read them

- **Provenance:** `[OBSERVED]`
- **Rule:** Status-bar and backstage messages clip with an ellipsis and expose the full text on hover or in the messages dialog.
- **Check:** The truncation suite asserts the ellipsis and the full-text affordance for both call sites.
- **Observed:** L52, `crates/datacraft-ui/tests/ui_kittest_status_truncation.rs`.

### R25 — Busy work is visible

- **Provenance:** `[OBSERVED]`
- **Rule:** A blocking command shows a busy overlay naming the work; work that outlasts a moment reports progress or offers a cancel path.
- **Check:** The busy suite asserts the overlay for a deferred command and its removal on completion.
- **Observed:** M75, `crates/datacraft-ui/tests/ui_kittest_busy.rs`.

### R26 — Success is quiet

- **Provenance:** `[MS-WINDOWS]`
- **Rule:** A successful routine action changes the visible state and adds no modal; only information the user must carry forward is announced.
- **Check:** Saving, sorting, filtering and opening show no dialog and leave a visible state change.
- **Source:** Commanding basics — provide command feedback, https://learn.microsoft.com/en-us/windows/apps/design/basics/commanding-basics, read 2026-12-09.

### R27 — Empty, partial and degraded results say so

- **Provenance:** `[HOUSE]`
- **Rule:** Zero rows, a filtered-out view, a partial salvage result and a degraded read each render a statement that distinguishes "nothing matched" from "nothing was read".
- **Check:** The empty-result and load-error suites assert a sentence rather than a blank body.
- **Observed:** `crates/datacraft-ui/src/datasheet/query_results.rs`, `crates/datacraft-ui/tests/ui_kittest_load_errors.rs`; L91 — the empty query result names criteria miss, empty source or native SQL with the next action (`crates/datacraft-ui/tests/ui_kittest_query_empty.rs`).

## 6. Density and empty states

### R28 — Density comes from tokens

- **Provenance:** `[HOUSE]`
- **Rule:** Spacing, type rungs and line heights come from the token module; a paint site does not invent a numeric gap or font size.
- **Check:** The paint-site review finds no ad-hoc spacing or font literal outside the theme module.
- **Observed:** ADR-6, `crates/datacraft-ui/src/theme/`.

### R29 — Every list has a named empty state

- **Provenance:** `[HOUSE]`
- **Rule:** An empty list, pane or grid states why it is empty and what the next action is, instead of rendering blank space.
- **Check:** An empty search, an empty query result and an empty recent list each render a sentence.
- **Observed:** `crates/datacraft-ui/tests/ui_kittest_nav_search.rs`, `crates/datacraft-ui/tests/ui_kittest_recent.rs`; L91 — the query result joins them with one wording per cause (`crates/datacraft-ui/tests/ui_kittest_query_empty.rs`).

### R30 — Grids stay bounded

- **Provenance:** `[OBSERVED]`
- **Rule:** A grid paints and decodes only the visible window; scrolling or filtering never materializes the whole table to show one screen.
- **Check:** The row-window and view suites assert bounded reads for a large fixture.
- **Observed:** M174, `crates/datacraft-ui/src/datasheet/windowed.rs`, `crates/datacraft-ui/tests/ui_kittest_row_window.rs`.

### R31 — Labels and values align on one grid

- **Provenance:** `[OBSERVED]`
- **Rule:** A column of label/value pairs shares one label width so values start on the same line; a ragged left edge is a finding.
- **Check:** The backstage Info page and a property sheet render values at one x offset.
- **Observed:** L59, `crates/datacraft-ui/src/backstage/info.rs`.

### R32 — Tool windows are reachable

- **Provenance:** `[OBSERVED]`
- **Rule:** A tool window's content scrolls when it exceeds the window, and the window stays inside the screen at the pinned minimum size.
- **Check:** The tool-window and window-position suites assert scrolling and on-screen placement.
- **Observed:** M117, `crates/datacraft-ui/src/tool_window.rs`, `crates/datacraft-ui/tests/ui_kittest_tool_windows.rs`.

## 7. Accessibility

### R33 — Every interactive control has an accessible name

- **Provenance:** `[MS-WINDOWS]`
- **Rule:** Each control exposes a name (visible label or `labelled_by`) plus its role and state; a custom-painted control supplies the same through the accessibility tree.
- **Check:** The AccessKit label pins hold for every dialog field and ribbon control; a control without a name is a finding.
- **Source:** Accessibility overview — accessible names, https://learn.microsoft.com/en-us/windows/apps/design/accessibility/accessibility-overview, read 2026-12-09.

### R34 — State is never colour alone

- **Provenance:** `[MS-WINDOWS]`
- **Rule:** Selection, error, warning and filter state carry a second cue (glyph, text, shape or weight) besides colour.
- **Check:** Notices and column headers expose a glyph or text for each state in both palettes.
- **Source:** Accessibility overview — design for alternative UI, https://learn.microsoft.com/en-us/windows/apps/design/accessibility/accessibility-overview, read 2026-12-09.

### R35 — Contrast and scaling hold

- **Provenance:** `[MS-WINDOWS]`
- **Rule:** Text and icons keep their contrast in both palettes and at 150 % system scaling; no paint site hard-codes a palette colour.
- **Check:** The palette review finds only token lookups, and the layout suite re-runs at the scaled size.
- **Source:** Accessibility overview — accessible text and high contrast, https://learn.microsoft.com/en-us/windows/apps/design/accessibility/accessibility-overview, read 2026-12-09.

### R36 — Language is presentation

- **Provenance:** `[HOUSE]`
- **Rule:** UI strings resolve through the catalog and follow a live language switch; no user-visible literal bypasses `t()`, and no locale enters the core, the sidecar or the wire.
- **Check:** The paint-site scan reports no bypass, and the live-switch pins hold.
- **Observed:** T12, `crates/datacraft-ui/src/i18n/bypass.rs`.

## Sources

All pages were read on 2026-12-09 for this rulebook; only structure and
intent were used, restated in our own words.

- Design the UI of Office Add-ins — https://learn.microsoft.com/en-us/office/dev/add-ins/design/add-in-design
- Design Windows apps — https://learn.microsoft.com/en-us/windows/apps/design/
- Commanding basics — https://learn.microsoft.com/en-us/windows/apps/design/basics/commanding-basics
- Usability for Windows apps — https://learn.microsoft.com/en-us/windows/apps/design/usability/
- Accessibility overview — https://learn.microsoft.com/en-us/windows/apps/design/accessibility/accessibility-overview
- Top 10 tips for Microsoft style and voice — https://learn.microsoft.com/en-us/style-guide/top-10-tips-style-voice
- Microsoft Writing Style Guide — https://learn.microsoft.com/en-us/style-guide/welcome/
- Fluent 2 design principles — https://fluent2.microsoft.design/design-principles
- Use the Navigation Pane — https://support.microsoft.com/en-us/access/use-the-navigation-pane
- Basic tasks for an Access desktop database — https://support.microsoft.com/en-us/access/basic-tasks-for-an-access-desktop-database

## Traceability matrix

Desk pass: 2026-12-09, phase 155.4. Each of the 36 rules was checked
against the code, the tests and the layout probes for its surface group.
`met` means every applicable rule has desk evidence; rules that only a live
pass can judge (R12 focus target, R13 tab order) are named in the evidence
cell together with the live-pass item that will settle them. `gap` means
at least one rule has an open `BACKLOG.md` item, named in the evidence
cell. Every `gap` row and every delegated live rule has its own item.

| Surface group | UI module | Status | Evidence |
| --- | --- | --- | --- |
| Ribbon + Quick Access Toolbar | `crates/datacraft-ui/src/ribbon/` | met | R6 tooltip registry covers every action (`ui_kittest_tooltips.rs`); R10 disabled reasons (`availability.rs`); R11 Alt key tips (`chrome/keys.rs`); R33 label names; R36 catalog. R12/R13 -> L92. |
| Navigation pane | `crates/datacraft-ui/src/nav/` | met | R3 every object kind incl. links and read-only inventory (`nav_pane.rs`); R4 state visible (`ui_kittest_nav_groups.rs`); R29 empty states; R11 context menus open from Shift+F10/the Menu key at the selected row and the first group header (M182, `ui_kittest_context_menu.rs`). R12/R13 -> L92. |
| Datasheet | `crates/datacraft-ui/src/datasheet/` | met | R14 cell keys (`ui_kittest_edit.rs`); R17 boundary parse (`row_edit::parse_field_value`); R19 AutoNumber (`ui_kittest_autonumber.rs`); R20 bulk checks (`ui_kittest_clipboard.rs`); R24 truncation; R30 row windows (`ui_kittest_row_window.rs`, M174 closed in phase 155); R16/R21 close guard asks over staged edits (M181, `ui_kittest_close_guard.rs`); R27/R29 the empty query result names its cause (L91, `ui_kittest_query_empty.rs`). R12/R13 -> L90. |
| Backstage | `crates/datacraft-ui/src/backstage/` | met | R5 backstage landing (`ui_kittest_backstage_flows.rs`); R22 failure vocabulary (`failure_text.rs`); R24 truncation shared with the status bar; R26 quiet save; R29 recent empty state (`ui_kittest_recent.rs`); R31 fact alignment (`info.rs`). R12/R13 -> L92. |
| Tabbed workspace | `crates/datacraft-ui/src/layout/workspace.rs` | met | R21 the close guard asks over every tab-close intent and the window close (M181, `ui_kittest_close_guard.rs`); R11 the active tab's menu opens from Shift+F10/the Menu key (M182, `ui_kittest_context_menu.rs`); R6 strip tooltips (`ui_kittest_tooltips.rs`). R12/R13 -> L92. |
| Tool windows | `crates/datacraft-ui/src/windows/` | met | R8 delete confirmation (`ui_kittest_views.rs`); R14 dialog keys (`ui_kittest_dialogs.rs`); R29 notices empty state; R32 scroll and placement (`ui_kittest_tool_windows.rs`); R33 labelled fields. R12/R13 -> L90 (dialogs) and L92 (windows). |
| Form designer + form runtime | `crates/datacraft-ui/src/design/` | met | R14 field keys (`ui_kittest_form_edit.rs`); R17 boundary parse (`flows_cells.rs`); R28 tokens; R33 `labelled_by` on control fields; R34 selection ring (M120). R12/R13 -> L90. |
| Report designer + print preview | `crates/datacraft-ui/src/report_design/` | met | R1 preview stays in the document; R26 quiet preview; R29 empty report; R35 token geometry (`ui_kittest_report_preview.rs`). R12/R13 -> L92. |
