# Project tracking: DataCraft

> Source method: `docs/PLAYBOOK.md` (project-adapted)
> Progress file — updated after every step.
> Legend: ⬜ open · 🔄 in progress · ✅ done · ⛔ blocked
> Method retrospective (PLAYBOOK §8): every 5 phases — checkpointed at
> phase 155 (AGENTS §11; the phase-153 slot was missed and caught up there)
> and phase 160 (AGENTS §11), next at phase 165.

> **Structure (archive pattern):** This file contains the **full progress table**
> and detail blocks **only for active/open phases**. Detail blocks of completed phases
> are moved to `docs/archive/PROGRESS_ARCHIVE.md` unchanged after completion.

## Active Phases
### Phase 111 — PostgreSQL read-only (roadmap §9 stage 1) *(accepted: PLAN_WITHOUT_WIP)*

**Decision (2026-12-06):** deferred indefinitely (M167); no server-driver crate, dependency or work is scheduled.

**Scope (Steps):**

- **111.1 Driver crate skeleton datacraft-pg (ADR-7; Medium gate: crate + postgres dependency) — deferred indefinitely (M167)**
- **111.2 Read path: catalog, schema mapping, row windows; credentials via UI prompt or headless env, never persisted — deferred indefinitely (M167)**
- **111.3 Composition, UI honesty, wire parity, documentation and phase gate — deferred indefinitely (M167)**







































































































































































### Phase 142 follow-up — macOS bundle (M147, released 2027-01-01)

**Scope (Steps):**

- **142.4 M147: universal2 macOS .app/.dmg packaging, read-only bundled samples with Save As, and bundle smoke coverage — ✅**
- **142.5 M147: packaging documentation, checksums, release/CI verification and phase gate — 🔄**

**Release (2027-01-01):** the maintainer explicitly released implementation and the High-class workflow edits, and approved unsigned artifacts. The Stepwell tools are unavailable in this session, so these status rows are maintained manually under that release.

**Local verification (2027-01-01):** both release targets built; the mounted-DMG smoke opened every sample, refused Jet/SQLite in-place writes, wrote separate writable Save As copies, verified both slices and signatures, and left the bundle byte- and mode-identical. Formatting, clippy, rustdoc, the full workspace suite, documentation links, 63 script tests, the i18n paint-site guard, the debt-marker scan and the file-size gate pass. `cargo-llvm-cov` is not installed locally, so coverage and the CI packaging jobs remain for CI. Intel-hardware execution and clean-Mac Gatekeeper behavior were not tested.

---

## Progress

| # | Step | Status |
|---|------|--------|
| 0.1 | Repository Bootstrap | ✅ |
| 1.1 | Architecture Blueprint | ✅ |
| 1.2 | Cargo Workspace & Dependencies | ✅ |
| 1.3 | CI Pipeline & Quality Gates | ✅ |
| 1.4 | Phase 1 Quality Gate Review | ✅ |
| 2.1 | StorageEngine Trait Boundary | ✅ |
| 2.2 | Jet Page Layer & File Header Decoder | ✅ |
| 2.3 | Table Definition & Data Decoder | ✅ |
| 2.4 | libmdb Test Oracle & Golden-File Tests | ✅ |
| 2.5 | Phase 2 Quality Gate Review | ✅ |
| 3.1 | Access Data Types & Field Properties | ✅ |
| 3.2 | Schema Persistence with Serde | ✅ |
| 3.3 | Phase 3 Quality Gate Review | ✅ |
| 4.1 | Command Dispatch Core | ✅ |
| 4.2 | State Query API & Test IDs | ✅ |
| 4.3 | JSON-RPC Transport Stub | ✅ |
| 4.4 | Phase 4 Quality Gate Review | ✅ |
| 5.1 | App Shell & Layout | ✅ |
| 5.2 | Ribbon Bar | ✅ |
| 5.3 | Navigation Pane | ✅ |
| 5.4 | Tabbed Document Workspace | ✅ |
| 5.5 | Phase 5 Quality Gate Review | ✅ |
| 6.1 | Shared Grid Core | ✅ |
| 6.2 | Datasheet View & Record Navigation | ✅ |
| 6.3 | Table Design View | ✅ |
| 6.4 | Phase 6 Quality Gate Review | ✅ |
| 7.1 | Relationship Mapper Pane | ✅ |
| 7.2 | QBE Grid | ✅ |
| 7.3 | Query Engine Integration | ✅ |
| 7.4 | Phase 7 Quality Gate Review | ✅ |
| 8.1 | WYSIWYG Canvas & Snap-to-Grid | ✅ |
| 8.2 | Access Control Types | ✅ |
| 8.3 | Form Runtime & Data Binding | ✅ |
| 8.4 | Phase 8 Quality Gate Review | ✅ |
| 9.1 | MCP/JSON-RPC Server Endpoint | ✅ |
| 9.2 | Headless E2E Test Harness | ✅ |
| 9.3 | Final Documentation & Release Prep | ✅ |
| 9.4 | CLI Client (Headless Transport) | ✅ |
| 10.1 | Jet4 Writer Core & Usage-Map Allocation (h9) | ✅ |
| 10.2 | Jet4 Create Tables & Write Rows (h9) | ✅ |
| 10.3 | Jet4 Writer Round-Trip Acceptance (h9) | ✅ |
| 10.4 | Report Canvas — Print Layout & Design (h31) | ✅ |
| 10.5 | Report Print Preview Runtime (h31) | ✅ |
| 10.6 | Jet 3 (Access 97) Read Support (l1) | ✅ |
| 10.7 | Jet4 Column Type 0x11 — Study & Mapping Decision (l2) | ✅ |
| 10.8 | Fixture Pin Integrity — Manifest & CI Hash Gate (t3) | ✅ |
| 10.9 | Final Documentation & Release Prep (h34) | ✅ |
| 10.10 | Phase 10 Quality Gate Review | ✅ |
| 11.1 | Port Write-Through (insert_row, Jet4Port, port_write.rs) | ✅ |
| 11.2 | Core: InsertRow-Command | ✅ |
| 11.3 | Ribbon + New-Table Flow | ✅ |
| 11.4 | Nav-Pane Delete Flows | ✅ |
| 11.5 | QBE: Run + Criteria Clear | ✅ |
| 11.6 | Designer Palettes + Source Choice | ✅ |
| 11.7 | Datasheet: New-Record Row | ✅ |
| 11.8 | Sidecar UI + Cleanup + access_gate Example | ✅ |
| 11.9 | Phase 11 Quality Gate Review | ✅ |
| 12.1 | Theme Module: Original Palette + egui Visuals | ✅ |
| 12.2 | Ribbon: Access Structure (Tab Row, Group Captions, Separators) | ✅ |
| 12.3 | Nav Pane: Access-Style Collapsing Groups | ✅ |
| 12.4 | Status Bar: Context + Record Navigation (core-side) | ✅ |
| 12.5 | Datasheet in the Icon Look (Teal Header, Row Selector) | ✅ |
| 12.6 | Phase 12 Quality Gate Review | ✅ |
| 11.10 | Jet4 Update/Delete-Writes (H40) | ✅ |
| 11.11 | Journaled Write-Profile (M2) | ✅ |
| 13.1 | SQLite Data Source & Detection (H35) | ✅ |
| 13.2 | SQLite Writes & InsertRow Command (H36) | ✅ |
| 13.3 | SQL Engine & UI Window (H37) | ✅ |
| 13.4 | Phase 13 Quality Gate Review | ✅ |
| 14.1 | Pin the ACCDB Fixtures (H38) | ✅ |
| 14.2 | ACCDB Read Path (H39) | ✅ |
| 14.3 | Phase 14 Quality Gate Review | ✅ |
| 15.1 | Expression Core: Evaluator & Functions (H41) | ✅ |
| 15.2 | Wiring: Default Values, Validation Rules, Calculated Fields (H41) | ✅ |
| 15.3 | Native Saved Queries: MSysQueries (M3) | ✅ |
| 15.4 | Phase 15 Quality Gate Review | ✅ |
| 16.1 | Complex Values/Multivalue (M4) | ✅ |
| 16.2 | Encryption/Password (M5) | ✅ |
| 16.3 | Jet3 Remainders: Jump Table & TDEF Chains (L3) | ✅ |
| 16.4 | Phase 16 Quality Gate Review | ✅ |
| 17.1 | Macro Inventory (L4) | ✅ |
| 17.2 | VBA-Extraction & Viewer (L5) | ✅ |
| 17.3 | Headless Static Analysis (L5) | ✅ |
| 17.4 | Documentation Accuracy: Compatibility Matrix (M6) | ✅ |
| 17.5 | Phase 17 Quality Gate Review | ✅ |
| 18.1 | i18n kernel in the UI crate (I1) | ✅ |
| 18.2 | All UI literals through t() (I2) | ✅ |
| 18.3 | German catalog complete (I3) | ✅ |
| 18.4 | Phase 18 Quality Gate Review | ✅ |
| 19.1 | App settings store ui.json (I4) | ✅ |
| 19.2 | Language switcher in the UI (I5) | ✅ |
| 19.3 | Phase 19 Quality Gate Review | ✅ |
| 20.1 | Theme rebase: neutral tokens, Teal accent (U1) | ✅ |
| 20.2 | Typography: Inter + type rungs (U2) | ✅ |
| 20.3 | Original vector iconography (U3) | ✅ |
| 20.4 | Dark mode: Appearance Light/Dark/System (U4) | ✅ |
| 20.5 | Phase 20 Quality Gate Review | ✅ |
| 21.1 | Contextual ribbon tabs + Views split-button (U5) | ✅ |
| 21.2 | Quick Access Toolbar (U6) | ✅ |
| 21.3 | File backstage page (U7) | ✅ |
| 21.4 | Datasheet UX: column resize, header sort, row shading (U8) | ✅ |
| 21.5 | Nav pane: category dropdown, context menu, group sort (U9) | ✅ |
| 21.6 | Tabs: middle-click close, context menu (U10) | ✅ |
| 21.7 | Window title & status-bar conventions (U11) | ✅ |
| 21.8 | Keyboard: shortcuts & ribbon key tips (U12) | ✅ |
| 21.9 | Phase 21 Quality Gate Review | ✅ |
| 22.1 | Atomic ui.json save (temp + rename) | ✅ |
| 22.2 | Window position, maximized state and off-screen rescue | ✅ |
| 22.3 | Phase 22 Quality Gate Review | ✅ |
| 23.1 | CLI binary E2E over a real subprocess (T4) | ✅ |
| 23.2 | egui headless UI tests with egui_kittest (T5) | ✅ |
| 23.3 | Native-query decode errors surface at open (M10) | ✅ |
| 23.4 | Phase 23 Quality Gate Review | ✅ |
| 24.1 | Jet AutoNumber counter maintenance on insert (M8) | ✅ |
| 24.2 | Jet table drops through the writer (M7) | ✅ |
| 24.3 | Design-time schema editing, ALTER TABLE (M9) | ✅ |
| 24.4 | Phase 24 Quality Gate Review | ✅ |
| 25.1 | ACCDB Write Contracts (H42) | ✅ |
| 25.2 | ACCDB-Port-Write-Through + Bus-E2E (H43) | ✅ |
| 25.3 | Phase 25 Quality Gate Review | ✅ |
| 26.1 | Release-Workflow: Matrix, Checksums, Notices (M13) | ✅ |
| 26.2 | Release-Smoke + Tag-Politik (M13) | ✅ |
| 26.3 | Phase 26 Quality Gate Review | ✅ |
| 27.1 | Native Query Execution (M12) | ✅ |
| 27.2 | Encrypted Save-As + Passwortwechsel (M14) | ✅ |
| 27.3 | Phase 27 Quality Gate Review | ✅ |
| 28.1 | Command-Historie: Undo/Redo (U14) | ✅ |
| 28.2 | Recent Databases im Backstage (U15) | ✅ |
| 28.3 | Phase 28 Quality Gate Review | ✅ |
| 29.1 | Create database files (Jet4 + SQLite) | ✅ |
| 29.2 | Create-from-template flow and determinism | ✅ |
| 29.3 | Sample content and generator | ✅ |
| 29.4 | Sidecar auto-load and backstage pages | ✅ |
| 29.5 | Phase 29 Quality Gate Review | ✅ |
| 30.1 | Packaging: ADR-7, backlog items M17-M19, phase plan | ✅ |
| 30.2 | Core driver-capability contracts (RED) | ✅ |
| 30.3 | Core capability plumbing and early dispatch rejection (GREEN) | ✅ |
| 30.4 | Jet4Port capability reporting + invariant contract | ✅ |
| 30.5 | SqlitePort capability reporting + invariant contract | ✅ |
| 30.6 | Driver registry in DetectingPort | ✅ |
| 30.7 | Data-driven format rendering | ✅ |
| 30.8 | UI affordances: core availability map + disabled rendering | ✅ |
| 30.9 | CSV directory driver (gated: workspace member + csv dependency) | ✅ |
| 30.10 | Documentation: README, ARCHITECTURE, ROADMAP, i18n | ✅ |
| 30.11 | Phase 30 Quality Gate Review | ✅ |
| 32.1 | Field properties persistence (H45) | ✅ |
| 32.2 | Index creation in the Jet writer (M15) | ✅ |
| 32.3 | Relationship and foreign-key creation (M16) | ✅ |
| 32.4 | Phase 32 Quality Gate Review | ✅ |
| 33.1 | Journal batches gate on the atomic_batch capability (M20) | ✅ |
| 33.2 | Phase 33 Quality Gate Review | ✅ |
| 31.1 | Retire the vestigial StorageEngine trait (M21, High gate: test suite ported) | ✅ |
| 31.2 | Crate split: datacraft-jet + datacraft-sqlite (M19) | ✅ |
| 31.3 | Standalone datacraft-mcp binary crate (M19) | ✅ |
| 31.4 | Publishing: Semver/MSRV/changelog policy, crates.io order (M19) | ✅ |
| 31.5 | Phase 31 Quality Gate Review | ✅ |
| 34.1 | Storage & drivers review: security self-review, error precision, clean-room (R1) | ✅ |
| 34.2 | Core review: dispatch/journal/capability gates, event & snapshot shapes (R1) | ✅ |
| 34.3 | UI review: paint-code discipline, i18n parity, affordance coverage (R1) | ✅ |
| 34.4 | Public API surface audit for Phase 31 (R1) | ✅ |
| 34.5 | Finding triage + fix window (R1) | ✅ |
| 34.6 | Phase 34 Quality Gate Review | ✅ |
| 35.1 | AGENTS.md + README architecture and diagrams (R2) | ✅ |
| 35.2 | ARCHITECTURE stale sections: §5 preview, §6 remaining work, §13 phase mapping (R2) | ✅ |
| 35.3 | FORMAT-JET CSV section, TESTING taxonomy, matrix re-verification (R2) | ✅ |
| 35.4 | Phase 35 Quality Gate Review | ✅ |
| 34.7 | Semantic-Conformance-Spot-Checks (T6) | ✅ |
| 36.1 | CSV behavioral edge suites (T7) | ✅ |
| 36.2 | Detecting registry edge suites + L9 (T7) | ✅ |
| 36.3 | MCP subprocess E2E + registry row (T7) — push checkpoint, green CI | ✅ |
| 36.4 | M23: registered drivers visible in the snapshot | ✅ |
| 36.5 | L7: CSV type inference | ✅ |
| 36.6 | M24: tri-state Boolean NULL decision | ✅ |
| 36.7 | Phase 36 Quality Gate Review | ✅ |
| 37.1 | Replacement fixture: object inventory and creation recipe (H50) | ✅ |
| 37.2 | Replacement fixture: create, hash-pin, port the suites, retire Northwind (H50) | ✅ |
| 37.3 | Fixture rebuild tooling: SaveAsText exports and COM builder (L21) | ✅ |
| 37.4 | Public-release readiness: licenses, fixture attribution, repo settings (H49) | ✅ |
| 37.5 | Pre-public history rewrite and verification (M34) | ✅ |
| 37.6 | Release checklist, macOS CI rerun and phase gate (L10) | ✅ |
| 38.1 | Crafting-Apps icon glyphs ported into the painter dispatcher (M40) | ✅ |
| 38.2 | Backstage restyle: full-height accent sidebar, cards, recent metadata (M41) | ✅ |
| 38.3 | Native file and message dialogs behind a UI seam (M43; rfd needs its own release) | ✅ |
| 38.4 | Window chrome polish pass: ribbon hierarchy, spacing, surfaces (M42) | ✅ |
| 38.5 | Phase 38 Quality Gate Review | ✅ |
| 39.1 | M35: named date pictures render corrupted text | ✅ |
| 39.2 | M36: SQL window dialect divergences are silent | ✅ |
| 39.3 | M37: QBE criteria silently misread unsupported Access forms | ✅ |
| 39.4 | M31: presentation cache loads swallow read errors | ✅ |
| 39.5 | Phase 39 Quality Gate Review | ✅ |
| 40.1 | Datasheet keyboard navigation: record cursor via arrow keys, Home/End, PgUp/PgDn (M38) | ✅ |
| 40.2 | Datasheet horizontal body scrolling + freeze columns (M39) | ✅ |
| 40.3 | Datasheet row deletion GUI path (M44) | ✅ |
| 40.4 | Datasheet in-place cell editing of existing rows (L23) | ✅ |
| 40.5 | Phase 40 Quality Gate Review | ✅ |
| 41.1 | Relationship mapper: create/delete affordances (M45) | ✅ |
| 41.2 | Expression window for RunExpression (M46) | ✅ |
| 41.3 | VBA static analysis viewer for AnalyzeVba (M47) | ✅ |
| 41.4 | Report designer grouping picker (M48) | ✅ |
| 41.5 | Ribbon truth pass: activate Table Design, honest Import File state (M49) | ✅ |
| 41.6 | Phase 41 Quality Gate Review | ✅ |
| 42.1 | SQLite affinity edge cases: AUTOINCREMENT scope and marker type suffixes (L13) | ✅ |
| 42.2 | Capability-gate design-time schema edits (L18) | ✅ |
| 42.3 | QBE projection resolves by name via the schema whitelist (L22) | ✅ |
| 42.4 | Phase 42 Quality Gate Review | ✅ |
| 43.1 | Coverage gap audit: contract tests for locally uncovered edge paths (T9) | ✅ |
| 43.2 | Pin cargo-llvm-cov@0.9.1 in the CI coverage job (M51, High gate: released) | ✅ |
| 43.3 | Phase 43 Quality Gate Review | ✅ |
| 44.1 | Ribbon group stretch fix + the layout/rect test seam (H52, T10) | ✅ |
| 44.2 | Status-bar panel overlap on the workspace content (H53) | ✅ |
| 44.3 | Close Database affordance on the backstage (M52) | ✅ |
| 44.4 | Contextual design view switches the open table (M53) | ✅ |
| 44.5 | Datasheet sort discoverability + first-class column filters (M54) | ✅ |
| 44.6 | Phase 44 Quality Gate Review | ✅ |
| 45.1 | Filter dialog window replaces the in-menu editor (user report: menu closes on field click) | ✅ |
| 45.2 | Record-navigation arrow order: prev left, next right (user report) | ✅ |
| 45.3 | Phase 45 Quality Gate Review (+ README datasheet row) | ✅ |
| 46.1 | Runtime paints stored control rects on the designer canvas (M57) | ✅ |
| 46.2 | Phase 46 Quality Gate Review | ✅ |
| 47.1 | Object activation surfaces the contextual ribbon tab (M58) | ✅ |
| 47.2 | Phase 47 Quality Gate Review | ✅ |
| 48.1 | Record navigation reads the cursor it writes (M60) | ✅ |
| 48.2 | Datasheet trailing elements stay above the status bar (M61) | ✅ |
| 48.3 | Filter dialog documents the criteria syntax (M62) | ✅ |
| 48.4 | Phase 48 Quality Gate Review | ✅ |
| 49.1 | Page-0 tail reverse-engineering: structure, semantics, maintenance (M63, DAO oracle) | ✅ |
| 49.2 | Writer: emit + maintain the tail and the remaining region fields (M63) | ✅ |
| 49.3 | Compatibility verification: DataCraft-created file opens in real Access (M63, user gate) | ✅ |
| 49.4 | User data recovery through the fixed writer + Phase 49 gate | ✅ |
| 50.1 | Re-admit macOS to the CI matrices (L25, High gate released 2026-11-07) and align the README matrix rows (H54) | ✅ |
| 50.2 | Phase 50 Quality Gate Review (a green CI run on main with the macOS jobs not cancelled) | ✅ |
| 51.1 | Changelog: per-phase cadence in policy and AGENTS, coarse Unreleased catch-up (L38) | ✅ |
| 51.2 | Phase 51 Quality Gate Review | ✅ |
| 52.1 | Test job: disk evidence and headroom before the build (H55, High gate released 2026-11-07) | ✅ |
| 52.2 | Phase 52 Quality Gate Review (Tests (ubuntu-latest) passes; root cause recorded) | ✅ |
| 53.1 | Jet/ACE open: a sibling .ldb forces a read-only session with the lock-file notice in the snapshot (M59) | ✅ |
| 53.2 | UI: status bar and Info backstage render the localized notice (M59) | ✅ |
| 53.3 | CLI/MCP wire surfacing + FORMAT-JET co-existence section + README matrix row (M59) | ✅ |
| 53.4 | Phase 53 Quality Gate Review | ✅ |
| 54.1 | Changelog next-version note + PUBLISHING policy wording (L39) | ✅ |
| 54.2 | Phase 54 Quality Gate Review | ✅ |
| 55.1 | Coverage-gate wording across the binding docs (M64) | ✅ |
| 55.2 | Save-as boundary + recovery vehicle in FORMAT-JET/README (M67) | ✅ |
| 55.3 | Journal batch commands documented headless-only (L26) | ✅ |
| 55.4 | Translate the German step titles in the PROGRESS permanent index (L29) | ✅ |
| 55.5 | Phase 55 Quality Gate Review | ✅ |
| 56.1 | Publish metadata: repository + readme fields on the six crates (L24, Medium gate: Cargo.toml touch — needs the human release) | ✅ |
| 56.2 | Lexer: drop the expect on the float parse path (M65) | ✅ |
| 56.3 | Phase 56 Quality Gate Review (cargo package --list clean, no warnings) | ✅ |
| 57.1 | Report designer grouping picker dispatching SetReportGrouping (M48) | ✅ |
| 57.2 | Phase 57 Quality Gate Review | ✅ |
| 58.1 | Import File flow: picker, preview, target name, write-path fill (M50) | ✅ |
| 58.2 | Capability-disabled rendering pin + source-file byte-identity (M50) | ✅ |
| 58.3 | Phase 58 Quality Gate Review | ✅ |
| 59.1 | Crate dependency-boundary guard script in CI (L32, High gate: needs the human release) | ✅ |
| 59.2 | Gate rustdoc warnings with -D warnings (L33, High gate) | ✅ |
| 59.3 | CLI smoke step on both matrix OSes (L34, High gate) | ✅ |
| 59.4 | Phase 59 Quality Gate Review | ✅ |
| 60.1 | Expression window: row-context picker dispatching RunExpression with Some(ExpressionContext) (L27) | ✅ |
| 60.2 | Oracle skip observable: #[ignore] + the CI oracle job runs --ignored (L31) | ✅ |
| 60.3 | Phase 60 Quality Gate Review | ✅ |
| 61.1 | Deterministic generator functions for canonical test databases, byte-deterministic, alongside the binary pins (L35) | ✅ |
| 61.2 | Phase 61 Quality Gate Review | ✅ |
| 62.1 | Core: stable machine-readable failure codes alongside the English text, capability rejections mapped onto the DisabledReason vocabulary (I6 step 1) | ✅ |
| 62.2 | UI: known codes render localized, unknown codes stay English (I6 step 2) | ✅ |
| 62.3 | Wire consumers switch to code assertions (command_errors, cli_contract, server_e2e, driver_caps) (I6) | ✅ |
| 62.4 | Phase 62 Quality Gate Review | ✅ |
| 63.1 | Core: SetFormControlContent/SetReportControlContent with precise validation (H56) | ✅ |
| 63.2 | UI: the selected-control content panel in both designers, kittest-pinned (H56) | ✅ |
| 63.3 | Phase 63 Quality Gate Review | ✅ |
| 64.1 | M69 decision record: Access-verified form runtime decisions in ARCHITECTURE §5 and the control matrix | ✅ |
| 64.2 | M68: bound text boxes edit through a per-record buffer (Esc field/record) with the Access ZLS rule | ✅ |
| 64.3 | M70: two-state checkbox toggle through the record edit buffer | ✅ |
| 64.4 | M70: combo row source (table/query) + display field, all rows, free entry, optional source | ✅ |
| 64.5 | M71: form-scoped WHERE filter with filtered record navigation | ✅ |
| 64.6 | M69: core ButtonAction model, control-data command and precise validation | ✅ |
| 64.7 | M69: designer action picker and runtime click dispatch (open form/report, run query, apply filter) | ✅ |
| 64.8 | Phase 64 Quality Gate Review | ✅ |
| 65.1 | Core: SourceSpec {Path, Uri} on the open/create commands — file:// resolution, precise no-server-driver boundary; carries the forced L30 command.rs split (L8) | ✅ |
| 65.2 | Core: snapshot source display; the sidecar applies to Path sources only (L8) | ✅ |
| 65.3 | UI: backstage Open accepts path or file:// URI and renders the source display, kittest pin (L8) | ✅ |
| 65.4 | Wire: URI sources flow through CLI and MCP with server_e2e pins — all four clients, file behavior byte-identical (L8) | ✅ |
| 65.5 | Phase 65 Quality Gate Review | ✅ |
| 66.1 | M72: the release draft step composes its notes from CHANGELOG's dated section (High gate released 2026-11-10) | ✅ |
| 66.2 | Phase 66 Quality Gate Review | ✅ |
| 67.1 | M72 fix 2: the publish job checks out before downloading the artifact — checkout's clean wipes dist otherwise (v0.1.1 live finding) | ✅ |
| 67.2 | Phase 67 Quality Gate Review | ✅ |
| 68.1 | Undo/Redo keyboard shortcuts: Ctrl+Z/Ctrl+Y dispatch through the bus (M73) | ✅ |
| 68.2 | Tooltip registry: spec-complete, localized tooltips for ribbon, QAT and backstage (M74) | ✅ |
| 68.3 | Notice and error history with the messages dialog (M76); carries the forced L30 app.rs/flows.rs splits | ✅ |
| 68.4 | Keyboard-shortcuts help page on F1 (M77) | ✅ |
| 68.5 | Busy overlay through the deferred-dispatch seam for blocking commands (M75); app/busy.rs split | ✅ |
| 68.6 | Window-chrome polish pass from the human's live review (M78) — blocked on the review | ✅ |
| 68.7 | Phase 68 Quality Gate Review | ✅ |
| 69.1 | Hide MSys* system relationships from the mapper and never offer their deletion (H57) | ✅ |
| 69.2 | Ribbon toggle actions render their open state from the snapshot (M79) | ✅ |
| 69.3 | The shell follows lifecycle actions: open -> Home, create -> the new document (M80) | ✅ |
| 69.4 | A help glyph in the ribbon tab row opens the shortcuts page (M82) | ✅ |
| 69.5 | The status filter chip lists and removes individual filters (M83) | ✅ |
| 69.6 | Column headers show filter and sort state (M84) | ✅ |
| 69.7 | Tool windows open centered instead of top-left (M85) | ✅ |
| 69.8 | Phase 69 Quality Gate Review | ✅ |
| 70.1 | Wildcard patterns become an implicit Like for text filters (H58) | ✅ |
| 70.2 | Notice and error history stores messages semantically and follows a live language switch (M86) | ✅ |
| 70.3 | Tool-window contrast and the accent frame in both palettes — tokens only (M78) | ✅ |
| 70.4 | Phase 70 Quality Gate Review | ✅ |
| 71.1 | Core: ViewDef in the sidecar, snapshot entries, create/delete/set-sql commands, SELECT-only validation, ObjectKind::View opens a tab (M93) | ✅ |
| 71.2 | UI: nav-pane Views group, create/edit/delete dialog, read-only datasheet from the view SQL, kittest (M93) | ✅ |
| 71.3 | SQLite: apply the view natively (CREATE VIEW / DROP VIEW), capability-gated, with contract pins (M93) | ✅ |
| 71.4 | Phase 71 Quality Gate Review | ✅ |
| 72.1 | Core rename command, name rules and reference follow-through (M81) | ✅ |
| 72.2 | Jet/ACE table rename through the writer (M81) | ✅ |
| 72.3 | SQLite native rename and CSV boundary (M81) | ✅ |
| 72.4 | Nav-pane rename surface: context menu, F2, dialog (M81) | ✅ |
| 72.5 | Documentation and phase gate (M81) | ✅ |
| 73.1 | Native SQLite views as read-only objects: catalog, snapshot, nav-pane group, datasheet and SQL path (M90) | ✅ |
| 73.2 | Read-only index/trigger inventory per table in the snapshot and a UI surface (M90) | ✅ |
| 73.3 | File facts and a bounded quick_check at open: port channel, snapshot, Info page, precise notice (M91) | ✅ |
| 73.4 | Robust open and honesty: busy_timeout, WAL fact/notice, WITHOUT ROWID and STRICT refusals (M92) | ✅ |
| 73.5 | Documentation and phase gate (M90–M92) | ✅ |
| 74.1 | Native Access forms and reports: read-only MSysObjects inventory in snapshot and nav pane, no definition decoding (M87) | ✅ |
| 74.2 | Time-boxed feasibility verdict on decoding native form/report definitions against the committed SaveAsText exports (M89) | ✅ |
| 74.3 | Documentation and phase gate (M87, M89) | ✅ |
| 75.1 | Empty shell lands on the backstage, close returns to it (L41) | ✅ |
| 75.2 | New database: choose what, then choose where (L42) | ✅ |
| 75.3 | Blank database format choice: .mdb (Jet4) or SQLite (L43) | ✅ |
| 75.4 | Documentation and phase gate (L41–L43) | ✅ |
| 76.1 | datacraft-types: move the value vocabulary and its pure helpers below core (L36) | ✅ |
| 76.2 | datacraft-expr: extract the expression engine onto the types crate (L36) | ✅ |
| 76.3 | datacraft-query: extract the QBE model, evaluation and native execution (L37) | ✅ |
| 76.4 | sql-engine: move the shadow SQL dialect behind the query crate's feature (L37) | ✅ |
| 76.5 | Documentation and phase gate (L36, L37) | ✅ |
| 77.1 | Feasibility: jetdb against the committed fixture and the SaveAsText exports | ✅ |
| 77.2 | Route decision: own decoder with jetdb as oracle, or a jetdb-linked migration tool | ✅ |
| 77.3 | Freeze the supported control/property subset and the fixture pair | ✅ |
| 77.4 | Documentation and phase gate | ✅ |
| 78.1 | Import library: mapping, defaults, unsupported report and the contract test | ✅ |
| 78.2 | CLI and sidecar merge: arguments, atomic save, exit codes, subprocess E2E | ✅ |
| 78.3 | Six-kind and defaults fixture via the Access COM generator | ✅ |
| 78.4 | Documentation, packaging and phase gate | ✅ |
| 79.1 | Audience contract, README outline and the growth-rule amendment (PLAYBOOK §2, AGENTS §7) | ✅ |
| 79.2 | docs/FEATURES.md — move the feature inventory; README keeps a short overview | ✅ |
| 79.3 | docs/COMPATIBILITY.md — move the full evidence matrix; README keeps the dated short matrix | ✅ |
| 79.4 | User entry — current screenshot plus a release-download and install path | ✅ |
| 79.5 | CONTRIBUTING.md — quality gates and workflow; README keeps a one-line gate statement | ✅ |
| 79.6 | Retire the README roadmap table; carry M95 into the ARCHITECTURE §13 mapping | ✅ |
| 79.7 | Final pass — links, word budget, policy pointers, docs_validate and the phase gate | ✅ |
| 80.1 | Atomic write: flush, unique staging, rename retry, symlink and mode handling (H60) | ✅ |
| 80.2 | CSV import: encoding detection and delimiter sniffing through one shared core path (H59) | ✅ |
| 80.3 | Native dialogs: macOS reproduction and, if confirmed, the queued request/answer model (M97) | ✅ |
| 81.1 | Dialog seam rework: DialogRequest/DialogAnswer queue, ScriptedDialogs through the same queue, native host on rfd's async API (M97, RED first) | ✅ |
| 81.2 | Call-site migration: parked intents for the ten sites, one-pending guard, per-frame answer poll (M97) | ✅ |
| 81.3 | Documentation and phase gate: COMPATIBILITY macOS-unverified note, kittest flows green, M97 archive | ✅ |
| 82.1 | WSL Ubuntu toolchain (rustup minimal + clippy) and scripts/unix-gate.sh with WSL-native target dir and auto-clean (M105) | ✅ |
| 82.2 | Gate run verified end-to-end, sparse VHDX, Windows-side CARGO_TARGET_DIR, documentation and phase gate (M105) | ✅ |
| 83.1 | scripts/clean-targets.ps1 with report/apply modes and the keep-only-last-build policy (M106, RED first: report run before any delete) | ✅ |
| 83.2 | Apply run against the 99 GB target, weekly scheduled task, CONTRIBUTING documentation and phase gate (M106) | ✅ |
| 84.1 | clean-targets.ps1: depth-2 cargo targets (src-tauri) plus node_modules/.venv classes with the stale rule (M107) | ✅ |
| 84.2 | Report pin of the four Tauri targets, apply run as the one-time clean, CONTRIBUTING documentation and phase gate (M107) | ✅ |
| 85.1 | Core: per-tab edit buffer vocabulary mapping datasheet updates/inserts/deletes onto the journal batch commands, RED first (H61) | ✅ |
| 85.2 | UI: pending markers, statement preview from the journal, Ctrl+S apply / Escape discard, grid lock during submission (H61) | ✅ |
| 85.3 | Capability gating without atomic_batch, read-only sources and the batch edge cases: cursor moves inside a batch, save-on-row-change decision (H61) | ✅ |
| 85.4 | Documentation and phase gate (H61) | ✅ |
| 86.1 | Core selection model: anchor rectangle, column selection, Ctrl+A, documented survival rule across scroll/sort/filter (M101) | ✅ |
| 86.2 | Clipboard TSV copy/paste with arity and size validation before any cell changes (M101) | ✅ |
| 86.3 | One-value fill as a single undo step and Delete-to-NULL with the driver NULL boundary (M101) | ✅ |
| 86.4 | Cell value viewer: read-only text/JSON/bounded hex, Shift+F2 and context menu, multiline editor through the 85 buffer (M102) | ✅ |
| 86.5 | Documentation and phase gate (M101, M102) | ✅ |
| 87.1 | FK follow on key cells: declared foreign keys, reverse keys and inferred references with composite-key pairing (M103) | ✅ |
| 87.2 | Per-tab back/forward history and capped, cancellable "referenced by" counts (M103) | ✅ |
| 87.3 | Core filter builder model: AND/OR groups with visible parentheses, ordered sort columns, criteria-string serialization (M104) | ✅ |
| 87.4 | Builder UI: draft/apply distinction, text mode as escape hatch, builder-to-criteria round-trip (M104) | ✅ |
| 87.5 | Documentation and phase gate (M103, M104) | ✅ |
| 88.1 | Ribbon overflow: group-overflow layout math in core and the overflow control with identical command dispatch (M98) | ✅ |
| 88.2 | Tab strip scroll-to-selected on activation and reachability by pointer and keyboard (L45) | ✅ |
| 88.3 | Close-to-side bus commands and the idle-tab reuse policy in the open-object path (L49) | ✅ |
| 88.4 | Glyph coverage test over both catalogs and hostile names with an explicit painted-glyph allowlist (T11) | ✅ |
| 88.5 | Documentation and phase gate (M98, L45, L49, T11) | ✅ |
| 89.1 | Tool windows as task panes — decision record in docs/ROADMAP.md with go/no-go and a scoped follow-up if yes (M100) | ✅ |
| 89.2 | Native menu bar on macOS — decision record; if yes, existing commands only and the M99 shortcut model (L46) | ✅ |
| 89.3 | Low-power/RDP rendering mode — detection decision and the mode's measurable effects (L50) | ✅ |
| 89.4 | Design pass: the human's live density/typography/spacing review with per-finding items (L47) | ✅ |
| 89.5 | Documentation and phase gate (M100, L46, L50, L47) | ✅ |
| 90.1 | Per-crate READMEs for the ten published crates with cargo package --list verification and the PUBLISHING checklist (L44, Medium gate) | ✅ |
| 90.2 | Ubuntu oracle job: bounded apt-get retry with backoff against transient DNS failures, persistent failures stay red (L40, High gate) | ✅ |
| 90.3 | Documentation and phase gate (L40, L44) | ✅ |
| 91.1 | Version display in UI, CLI and MCP (M109) | ✅ |
| 91.2 | SQL window height budget (M110) | ✅ |
| 91.3 | Import File honesty: wrong-surface rejection, single path, path display (M111, M112, L53) | ✅ |
| 91.4 | Status-line truncation contract (L52) | ✅ |
| 91.5 | Datasheet sort: total order with defined NULL placement and honest indicator (M113) | ✅ |
| 91.6 | Datasheet affordance clarity: AutoNumber hint, freeze tooltip and visible frozen state (M114, L54) | ✅ |
| 91.7 | Nav pane: sort-state honesty, whole-row click target, native-object chrome, category dropdown, New View placement (M115, L55–L58) | ✅ |
| 91.8 | Backstage: Save-page section hierarchy, Info fact-value column (M116, L59) | ✅ |
| 91.9 | Tool windows: Relationships scroll, Expression Close placement, VBA token errors, view-editor field labels, notices density, macro numbering (M117–M119, L60–L62) | ✅ |
| 91.10 | Form designer/runtime: visible selection ring, runtime combo caret, canvas scroll at the pinned minimum (M120–M122) | ✅ |
| 91.11 | Report preview: page geometry and text scale (M123, L63) | ✅ |
| 91.12 | Form record navigation: first/last/new-record (M124) | ✅ |
| 91.13 | Documentation and phase gate (M109–M124, L52–L63) | ✅ |
| 92.1 | Platform-aware shortcut matcher and labels — macOS ⌘, redo ⌘⇧Z, help/tooltip labels (M99) | ✅ |
| 92.2 | Docked task-pane host — dock right/bottom/float with the SQL window as pilot, per-surface geometry persistence (M108) | ✅ |
| 92.3 | Nav pane: search/filter across categories with a clear empty state (L48) | ✅ |
| 92.4 | Nav pane: multi-select with Shift/Ctrl, context menu acts on the selection (L48) | ✅ |
| 92.5 | Nav pane: list/grid overview, local groups and colours persisted per database in ui.json (L48) | ✅ |
| 92.6 | Low-power/RDP rendering mode — detection, override>setting>detection precedence, measurable effects, overlay (L51) | ✅ |
| 92.7 | Documentation and phase gate (M99, M108, L48, L51) | ✅ |
| 93.1 | The Relationships mapper docks through the pane host (M125, M108 follow-up) | ✅ |
| 93.2 | The Expression window docks through the pane host (M125) | ✅ |
| 93.3 | Object Details gains its Type column — the grid overview (L64, L48 follow-up) | ✅ |
| 93.4 | Documentation and phase gate (M125, L64) | ✅ |
| 94.1 | UI paint-site scan: t()-bypass guard over the UI crate, RED first (T12) | ✅ |
| 94.2 | CI hygiene job wiring for the guard (T12, High gate: needs the human release) | ✅ |
| 94.3 | Documentation and phase gate (T12) | ✅ |
| 95.1 | Core: pre-open health check — header/region/page sanity at open, read-only, health facts in the snapshot (roadmap §10 row 3) | ✅ |
| 95.2 | Core: compact — read everything, write a fresh verified Jet4/ACE file, atomic swap, the sidecar follows the path; Jet/ACE-scoped (roadmap §10 row 1) | ✅ |
| 95.3 | UI: health facts and the Compact affordance on the backstage/Info, capability-gated, localized | ✅ |
| 95.4 | Wire: compact and health through CLI and MCP with contract pins — all four clients | ✅ |
| 95.5 | Documentation and phase gate (roadmap §10 — README matrix, COMPATIBILITY evidence, CHANGELOG) | ✅ |
| 96.1 | Driver crate skeleton: datacraft-xlsx (ADR-7, core-only dependency), calamine pin in workspace deps, sniff, DatabaseFormat variant (Medium gate: new crate + dependency — needs the human release per occurrence) | ✅ |
| 96.2 | Read path: sheets as tables, typed cell values, the record's format-matrix boundaries (.xlsm values, .xls values, .xlsb values), fixtures pinned (Medium gate: fixtures) | ✅ |
| 96.3 | Composition + UI: registry registration, nav pane and datasheet through the snapshot, read-only capability honesty | ✅ |
| 96.4 | Import File: xlsx as an import source over the M50 chain (roadmap §7 downstream) | ✅ |
| 96.5 | Documentation and phase gate (README matrix, COMPATIBILITY evidence, FIXTURE-SOURCES provenance) | ✅ |
| 97.1 | Renderer decision + core feature: the pure-Rust PDF writer behind an optional core feature, the sql-engine precedent (Medium gate: dependency — needs the human release) | ✅ |
| 97.2 | Core: the export command over the paginated page model — deterministic (fixed metadata, stable order), text stays text, fonts reach the writer without depending on datacraft-ui | ✅ |
| 97.3 | UI + wire: the export affordance at the report preview, capability-gated, CLI and MCP parity | ✅ |
| 97.4 | Acceptance + documentation and phase gate: page count and breaks in a standard viewer, text extracts, byte-identical re-export, unwritable target answers precisely | ✅ |
| 98.1 | Core: read-only native SQL execution against a SQLite source — full dialect, index use, views, EXPLAIN QUERY PLAN; writes stay refused on the bus path | ✅ |
| 98.2 | UI: the SQL window names the dialect per source (SQLite native vs the shadow engine), EXPLAIN QUERY PLAN rendering | ✅ |
| 98.3 | Wire: CLI and MCP parity with contract pins; Jet/CSV sources stay on the shadow engine unchanged | ✅ |
| 98.4 | Documentation and phase gate (README SQL row, COMPATIBILITY evidence); the phase-98 method retrospective checkpoint (PLAYBOOK §8) rides the gate | ✅ |
| 99.1 | Core: ExportTable command — CSV and the JSON schema+rows document, deterministic new-file write, source untouched (roadmap §11) | ✅ |
| 99.2 | UI: export affordance at the datasheet/nav pane with format and path dialog | ✅ |
| 99.3 | Wire: CLI and MCP parity with contract pins and precise refusals | ✅ |
| 99.4 | Documentation and phase gate (README export row, COMPATIBILITY evidence, CHANGELOG) | ✅ |
| 100.1 | Jet: linked-table record decode — MSysObjects types 4/6, CONNECT/DATABASE, foreign name and flags, read-only (roadmap §9 stage 0) | ✅ |
| 100.2 | Core: link inventory in the snapshot, capability honesty — no execution, no network, never written | ✅ |
| 100.3 | UI: read-only linked-table surface with localized labels | ✅ |
| 100.4 | Wire pins, documentation and phase gate (README, COMPATIBILITY, FORMAT-JET, CHANGELOG) | ✅ |
| 101.1 | Core: filter-by-value model — bounded distinct values, deterministic order, applied through the existing criteria path | ✅ |
| 101.2 | UI: the filter-by-value dialog at the column header | ✅ |
| 101.3 | UI/core: find/replace over the visible rows, replacements staged through the edit buffer | ✅ |
| 101.4 | UI: column drag-reorder and the visual Null marker in both palettes | ✅ |
| 101.5 | Core/port: windowed row reads with bounded caches and scroll-follow — the invasive stage-1 item | ✅ |
| 101.6 | Documentation and phase gate (README datasheet row, COMPATIBILITY evidence, CHANGELOG) | ✅ |
| 102.1 | Core: control property model with sidecar persistence and one command per edit, precise validation | ✅ |
| 102.2 | Core/UI: resize handles through the shared geometry rules | ✅ |
| 102.3 | UI/core: z-order and tab-order surface in both designers | ✅ |
| 102.4 | UI: preview zoom control and drag-and-drop field binding | ✅ |
| 102.5 | Documentation and phase gate (README designer row, COMPATIBILITY evidence, CHANGELOG) | ✅ |
| 103.1 | Core: AnalyzeApp readiness report — ring coverage per object, VBA estimate, link inventory, unsupported list, effort summary | ✅ |
| 103.2 | UI and wire: read-only report surface with CLI/MCP parity | ✅ |
| 103.3 | Benchmarks: harness in tools/dao-oracle plus docs/BENCHMARKS.md (method, measurements, honest gaps) | ✅ |
| 103.4 | Documentation and phase gate; the phase-103 method retrospective checkpoint (PLAYBOOK §8) rides the gate | ✅ |
| 104.1 | Core: scale-aware decimal display across datasheet, CSV driver and exports (m135) | ✅ |
| 104.2 | Core: Jet orphan inserts/updates refuse against declared relationships (m137, roadmap §13a) | ✅ |
| 104.3 | Documentation and phase gate | ✅ |
| 105.1 | Core: report preview, grouping values and FK-follow labels through display_value_for (M138) | ✅ |
| 105.2 | Documentation and phase gate | ✅ |
| 106.1 | Index-page format research and the FORMAT-JET record (feasibility verdict first, time-boxed like M89) | ✅ |
| 106.2 | Reader: decode leaf/intermediate pages read-only against the pinned fixtures | ✅ |
| 106.3 | Writer: emit physical index pages on table/index creation | ✅ |
| 106.4 | Writer: maintain the B-trees on insert, update and delete | ✅ |
| 106.5 | Drops and rebuild paths with the mdb-tools oracle cross-check | ✅ |
| 106.6 | Benchmark re-measurement (the §18 target metrics), documentation and phase gate | ✅ |
| 107.1 | Jet honors the MSysRelationships cascade flags on delete/update; SQLite parity and precise refusals | ✅ |
| 107.2 | Relationships editor: cascade options (the §13 rider to (b)) | ✅ |
| 107.3 | Documentation and phase gate (FORMAT-JET, §13 status) | ✅ |
| 108.1 | alter_table natively: ADD/RENAME column, capability honesty | ✅ |
| 108.2 | atomic_batch over one transaction; index create/drop management | ✅ |
| 108.3 | Capability flags flip to an honest Yes + cross-driver contract pins | ✅ |
| 108.4 | Documentation and phase gate; the method retrospective checkpoint rides the gate (PLAYBOOK §8) | ✅ |
| 109.1 | Cross-format conversion Jet4/ACE and SQLite (schema, data, relationships; the sidecar follows the name) | ✅ |
| 109.2 | SQLite templates alongside the Jet4 registry | ✅ |
| 109.3 | Wire/UI surfaces, documentation and phase gate | ✅ |
| 110.1 | xlsx export via rust_xlsxwriter (deterministic-write rule; Medium gate: new dependency) | ✅ |
| 110.2 | .ods export via spreadsheet-ods (Medium gate: new dependency) | ✅ |
| 110.3 | Documentation and phase gate (README export row, COMPATIBILITY evidence) | ✅ |
| 111.1 | Driver crate skeleton datacraft-pg (ADR-7; Medium gate: crate + postgres dependency) — deferred indefinitely (M167) | ⛔ |
| 111.2 | Read path: catalog, schema mapping, row windows; credentials via UI prompt or headless env, never persisted — deferred indefinitely (M167) | ⛔ |
| 111.3 | Composition, UI honesty, wire parity, documentation and phase gate — deferred indefinitely (M167) | ⛔ |
| 112.1 | Damage-model fixture set from clean-room sources (Medium gate: fixtures) | ✅ |
| 112.2 | Salvage reader: recover readable rows, per-page damage report, never writes | ✅ |
| 112.3 | Command/UI/wire surface, documentation and phase gate | ✅ |
| 113.1 | Writer: the interior split generalizes — separators propagate upward, a new root level forms on demand; the overfull refusals are replaced; the two-level byte shapes stay pinned | ✅ |
| 113.2 | Deep-shape contracts: inserts crossing the interior capacity, compact of the ≈100k bench fixture, undo/restore and drops free every level, oracle cross-check on the deep shapes | ✅ |
| 113.3 | Bench re-measurement past the old ceiling, FORMAT-JET record of the multi-level interior rules, documentation and phase gate | ✅ |
| 114.1 | FORMAT-JET truth pass: index writer policy (first_dp/roots/split/drop), leaf capacity and 100k levels, Jet3 read, build/LANGID, alter/drop, collation and offset facts (M141) | ✅ |
| 114.2 | BENCHMARKS consolidation: 106.6 refusal marked historical, gap 2 closed, 10k compact contradiction resolved, title/status current (M141) | ✅ |
| 114.3 | ARCHITECTURE and ROADMAP mapping: xlsx crate/edges, §5 GUI batch path, §6 write inventory, §13 phases 79-113, ROADMAP stages 6/7/8/11/16/18/21-23, §17 counts (M141) | ✅ |
| 114.4 | README, COMPATIBILITY and FIXTURE-SOURCES: anchors, SQLite alter, ACE oracle, rows 103/104/107, dates, testV2000 labels, phantom pins (M142) | ✅ |
| 114.5 | Gates and publishing docs: TESTING/CONTRIBUTING rustdoc step and feature targets, PUBLISHING refs and Next-version, PLAYBOOK token list, NOTICES, all crate READMEs to 0.2.2 (M142) | ✅ |
| 114.6 | Living-doc status and dated UI records: PROGRESS header and 68.6, M140 archival and M15 tail, UI audit retire-or-banner, design-review banner (L68) | ✅ |
| 114.7 | Documentation and phase gate: docs_validate, link/anchor scan, canonical verification set, CHANGELOG/no-behaviour-change note | ✅ |
| 115.1 | English handbook skeleton and concept (docs/user/index.md, getting-started/first-steps.md, docs/USER-DOCS.md) (M143) | ✅ |
| 115.2 | German concept edition through WordCraft: DOCX, PDF and the checksummed package | ✅ |
| 115.3 | Gate: docs_validate, link/anchor scan and package checksum verification | ✅ |
| 116.1 | SQLite write-path coverage: alter, mapping, relationships, source_objects (H63) | ✅ |
| 116.2 | Jet index/compact coverage: writer_indexes tree/tree_path/split and port_adapter/compact (H63) | ✅ |
| 116.3 | Jet port and core form/view coverage: port_adapter/relationships, forms/controls, core/views (H63) | ✅ |
| 116.4 | Remainder coverage: export/ods, reports, fk_nav, port, expr/coerce, storage/detecting (H63) | ✅ |
| 116.5 | Binding gate: push, ubuntu CI coverage >= 95 % with all jobs green, documentation and phase gate (H63) | ✅ |
| 117.1 | Test-first: pin the 1500-row three-level delete of an interior's last leaf (rows = entries, child count stable) as RED evidence | ✅ |
| 117.2 | Writer: remove_child_up patches separators above the first level instead of unlinking a surviving interior; the sibling and middle-leaf contracts stay green | ✅ |
| 117.3 | Oracle cross-check on the deep tree, 100k compact re-measure, FORMAT-JET record, documentation and phase gate | ✅ |
| 118.1 | Publish preflight: cargo package --list for the eleven released crates (own README, licences, no stray files) and cargo publish --dry-run for the dependency-free head; the ordered chain is documented against the registry rule | ✅ |
| 118.2 | Release docs: changelog heading dated to the release, phase-115 handbook entry, README matrix and COMPATIBILITY re-verified and re-dated with every anchor follow-through | ✅ |
| 118.3 | Canonical verification set, docs_validate, CI green on main and the hand-off note for token, tag and draft; the phase-118 method retrospective checkpoint rides the gate | ✅ |
| 119.1 | scripts/publish-release.ps1: guards (version, changelog, tag, clean tree, green CI for HEAD), resumable ordered publish with index polling and rate-limit retry, MCP install/version verify, annotated tag and draft trigger, plus a -Plan mode | ✅ |
| 119.2 | PUBLISHING checklist points at the script, the -Plan acceptance run is recorded, docs_validate, commit and gate | ✅ |
| 120.1 | Workflow-level concurrency group on ci.yml: one live run per ref, cancel-in-progress replaces the queued superseded runs | ✅ |
| 120.2 | Verify the cancellation across two consecutive pushes with the recorded run ids, CONTRIBUTING note, docs_validate and gate | ✅ |
| 121.1 | scripts/git-hooks/pre-push: refuse a push while the previous push's CI run of the same branch is still in flight (fix-forward allowed after a finished run, tags never blocked, DATACRAFT_PUSH_FORCE=1 bypass); CONTRIBUTING install note and the AGENTS §7 rule | ✅ |
| 121.2 | Acceptance: two consecutive pushes prove the refusal and the one-shot bypass; docs_validate, commit and gate | ✅ |
| 122.1 | Release run list read element-wise (M149) | ✅ |
| 122.2 | Sidecar load prunes filters of removed forms (M144) | ✅ |
| 123.1 | Linux AppImage: desktop entry, build/smoke scripts, release leg, CI lane, docs (M145) | ✅ |
| 123.2 | Windows per-user installer: Inno Setup script, release leg, install/uninstall smoke, docs (M146) | ✅ |
| 124.1 | RunSql without sql-engine answers Unsupported (L70) | ✅ |
| 124.2 | Handbook M1: install page (M143) | ✅ |
| 124.3 | Handbook M1: concepts page (M143) | ✅ |
| 124.4 | Handbook M1: glossary page (M143) | ✅ |
| 124.5 | Unsigned artifacts and OS prompts in COMPATIBILITY (M148) | ✅ |
| 125.1 | M2 core-task how-tos: open-a-database, edit-rows, sort-filter-find, design-a-table, import-and-export-tables, compact-and-salvage (M143) | ✅ |
| 125.2 | M3 limit pages: errors, limitations, files-and-sidecar (M143) | ✅ |
| 125.3 | M4 completeness: five tutorials, the remaining how-tos and the five explanation pages (M143) | ✅ |
| 125.4 | M5 reference: generated pages behind the CI drift check, ui-map, dialogs, data-types, expressions, cli, mcp (M143) | ✅ |
| 125.5 | Package rebuild from the sources, German-edition decision, documentation and phase gate (M143) | ✅ |
| 126.1 | scripts/coverage-local.ps1: response-file lcov export, the ci.yml DA parse, 95 % verdict and the AGENTS/CONTRIBUTING note (L71) | ✅ |
| 126.2 | Split the three 499-line files (settings/tests.rs, ace_writer.rs, command.rs) and refresh the 455-499 band list; gate green (L30) | ✅ |
| 127.1 | Scope decision on the five audit candidates; the audit banner records packaged, filed or deliberate divergence (L69) | ✅ |
| 127.2 | Shortcut and chrome parity: F11 navigation-pane toggle, Ctrl+N/Ctrl+O, Import & Link group naming (L69) | ✅ |
| 127.3 | Datasheet parity: header double-click rename, Click-to-Add column, First/Last record buttons (L69) | ✅ |
| 127.4 | Expression window embedding into control sources and criteria (only when 127.1 accepts it) (L69) | ✅ |
| 127.5 | Documentation and phase gate (FEATURES, COMPATIBILITY, audit banner) (L69) | ✅ |
| 128.1 | Scope decision: read-only schema diagram versus editable canvas; recorded in roadmap and backlog, no code (L65) | ✅ |
| 128.2 | Minimum diagram: fields, key markers, crow's-foot cardinality, zoom/pan; layout math in core, paint stays glue (L65) | ✅ |
| 128.3 | Canvas editing: drag and persisted layout per database, create/delete through the existing relationship commands (only when 128.1 accepts editing) (L65) | ✅ |
| 128.4 | Documentation and phase gate (L65) | ✅ |
| 129.1 | Datasheet header plain click cycles the sort (Ascending → Descending → None) as one SetTableSort per click, pinned by a kittest (M150) | ✅ |
| 129.2 | Open page's Browse… filter lists Excel workbooks (.xlsx/.xlsm/.xls/.xlsb) and a UI test pins the extension list (L72) | ✅ |
| 129.3 | Documentation (handbook and FEATURES) and phase gate (M150, L72) | ✅ |
| 130.1 | Scope decision: GUI field-kind and property editing versus a documented headless-only divergence (M151) | ✅ |
| 130.2 | Field-kind picker in the design grid: add a field as Text, Number, Date/Time, Yes/No, Currency or Memo (M151) | ✅ |
| 130.3 | Editable property sheet and index state through one SetFieldProperties per edit, capability-gated and kittest-pinned (M151) | ✅ |
| 130.4 | Documentation (FEATURES, handbook) and phase gate (M151) | ✅ |
| 132.1 | Change-class selector with tests (docs-only vs code, fail-safe full) (M152) | ✅ |
| 132.2 | Markdown link/anchor/image checker with tests (M152) | ✅ |
| 132.3 | ci.yml job gating and the docs-check job (High: workflow) (M152) | ✅ |
| 132.4 | Required-check list, CONTRIBUTING/PUBLISHING policy notes (M152) | ✅ |
| 132.5 | Verification evidence (docs-only and code+docs push sets) and phase gate (M152) | ✅ |
| 131.1 | Feature-gated capture seam, scene catalogue and selector (M153) | ✅ |
| 131.2 | Eleven scenes rendered from the Bike Shop sample (M153) | ✅ |
| 131.3 | Embed in the handbook pages, README and the package (M153) | ✅ |
| 131.4 | Screenshots workflow with area scoping and full/update dispatch (High: workflow) (M153) | ✅ |
| 131.5 | Tolerance calibration and phase gate (M153) | ✅ |
| 133.1 | Pipeline split, preprocessor and formatting-script scaffold (M154) | ✅ |
| 133.2 | Cover, five parts, TOC, chapter breaks, headers and footers (M154) | ✅ |
| 133.3 | Callout boxes, figure insertion and deterministic captions (M154) | ✅ |
| 133.4 | FAQ page and per-how-to Tips sections (M154) | ✅ |
| 133.5 | Strict build gate, package checks and phase gate (M154) | ✅ |
| 134.1 | Name every designer and QBE grid input for AccessKit; drop the accessibility-check bypass in the handbook capture and the 127.4 parity test (L73) | ✅ |
| 134.2 | Handbook footer 'X of Y': explicit page/total fields, or record the plain number as accepted; the build asserts the footer (L74) | ✅ |
| 134.3 | Documentation, screenshots and phase gate (L73/L74) | ✅ |
| 134.4 | Release preparation 0.2.4: version bump, dated changelog, docs stamp, publish-release -Plan (tag and publication stay human) | ✅ |
| 135.1 | Scope decision and the command-to-surface matrix against the Access support documentation (M155-M157, L76); docs/UI-REFERENCE-AUDIT.md v2, the D1/D2 placement decisions recorded before any code | ✅ |
| 135.2 | Home tab: Sort & Filter, Find, Records and Clipboard groups over the existing command vocabulary (M155) | ✅ |
| 135.3 | Contextual tabs and designer surfaces: apply the recorded placement decision for palette, field catalog and property sheet (M156) | ✅ |
| 135.4 | External Data: the Export group over the existing ExportTable/ExportReportPdf commands and dialog intents (M157) | ✅ |
| 135.5 | Ribbon naming and catalog pass: the two Queries groups, the quick-access Save label, the Analyze name (L76) | ✅ |
| 135.6 | Documentation and phase gate | ✅ |
| 136.1 | Replace raw 0x00 NUL bytes in family.rs and jet_header.rs with \0 escapes (L81) | ✅ |
| 136.2 | Resolve stale blocked steps 68.6/80.3 and restore chronological PLAYBOOK §8 checkpoints 123/128/133 (M158, L77) | ✅ |
| 136.3 | Scope docs/LESSONS.md session entry for DataCraft and record the <500-line gate and refactoring-cadence decision (L80, L79) | ✅ |
| 136.4 | Verification, docs_validate and phase gate (High gate if ci.yml changes) | ✅ |
| 137.1 | Scope and ADR decision: StoragePort capability sub-trait split and Command/Event grouping (M160, L78) | ✅ |
| 137.2 | Split StoragePort into cohesive sub-traits and migrate all drivers (jet, sqlite, csv, xlsx, storage, mock) (M160) | ✅ |
| 137.3 | Consolidate flat datacraft-core root modules and bring core.rs comfortably below the file-size gate (L78, L30) | ✅ |
| 137.4 | Cross-driver contract parity, canonical verification set, docs and phase gate | ✅ |
| 138.1 | Audit datacraft-ui for non-rendering logic and move pure state/decision helpers back to datacraft-core (T13) | ✅ |
| 138.2 | Decompose App into cohesive sub-state structs and remove all #[allow(clippy::too_many_arguments)] in UI (M159) | ✅ |
| 138.3 | Reorganize flat datacraft-ui/src root modules into cohesive domain subdirectories (M159) | ✅ |
| 138.4 | Expand egui_kittest semantic snapshots and layout_probe contracts across major views and update docs/TESTING.md §3 (T13) | ✅ |
| 138.5 | Canonical verification set, docs_validate and phase gate | ✅ |
| 139.1 | Design index-lookup seam on StoragePort and datacraft-jet B-tree equality/range reader with full-scan equivalence tests (M161) | ✅ |
| 139.2 | Wire index-assisted lookups into native_exec equality filters/joins and datasheet single-column filters (M161) | ✅ |
| 139.3 | Implement sort-based bulk index build inside Jet4/ACE compact (L66) | ✅ |
| 139.4 | Re-measure tools/dao-oracle/bench.ps1 (10k/100k/1M filter, join, compact), update docs/BENCHMARKS.md and phase gate (M161, L66) | ✅ |
| 140.1 | Usage-map windowing for large tables: bounded map rows / start_page shift, unit tests, lift BULK_INDEX_ROWS_MAX (H65) | ✅ |
| 140.2 | 1M compact completion: engine acceptance, post-compact SELECT equivalence and the 1M benchmark cell (H65) | ✅ |
| 140.3 | Scope decision and ADR addendum: page-image compact mode, streaming and the verification rule (M162) | ✅ |
| 140.4 | Record-image compact path: unchanged live images, bulk page output, indexes from indexed column images only (M162) | ✅ |
| 140.5 | 10k/100k/1M re-measurement, docs/BENCHMARKS.md, canonical verification set and phase gate (H65, M162) | ✅ |
| 141.1 | Extract the display-body TSV build into an app-owned call shared by the datasheet paint and the ribbon (M155) | ✅ |
| 141.2 | Home Clipboard group: Copy and Paste over the shared call, availability gating with disabled reasons and a kittest pin (M155) | ✅ |
| 141.3 | Documentation, docs_validate and phase gate (M155) | ✅ |
| 142.1 | Final signing decision record and refreshed dated cost table; keep the unsigned first-run wording honest (M148) | ✅ |
| 142.2 | macOS .app/.dmg bundle (universal2) only if 142.1 enables notarisation; otherwise record M147 as a documented deferral (M147, conditional; High gate: workflows) | ✅ |
| 142.3 | Packaging docs, checksums, release/CI verification and phase gate (High gate: workflows) | ✅ |
| 142.4 | M147: universal2 macOS .app/.dmg packaging, read-only bundled samples with Save As, and bundle smoke coverage (released 2027-01-01) | ✅ |
| 142.5 | M147: packaging documentation, checksums, release/CI verification and phase gate | 🔄 |
| 143.1 | Replace the App Deref/DerefMut chain with five direct sub-state fields and migrate the call sites (M163) | ✅ |
| 143.2 | Delete the transition shims, prove the split borrows, run the kittest/layout suites and the canonical set (M163) | ✅ |
| 144.1 | Decode the engine's short interior entry form and descend index trees for equality/range lookups (M164) | ✅ |
| 144.2 | Probe equality joins through the index in native_exec instead of materializing both sides (M164) | ✅ |
| 144.3 | Re-measure 10k/100k/1M filter and join, update docs/BENCHMARKS.md and phase gate (M164) | ✅ |
| 145.1 | Shift start_page when a relocated usage-map row exceeds one page and pin the polarity rules in tests (M165) | ✅ |
| 145.2 | Engine acceptance above 29k pages, docs/FORMAT-JET.md, canonical set and phase gate (M165) | ✅ |
| 146.1 | Record the overdue PLAYBOOK §8 method retrospective checkpoint for phases 134–138 in the AGENTS log and refresh the PROGRESS cadence header (L82) | ✅ |
| 146.2 | Review the L30 455–499 band and the structural findings, file the follow-ups, run docs_validate and the phase gate (L82) | ✅ |
| 147.1 | Group the remaining flat datacraft-core root modules into cohesive subdirectories with preserved re-exports (L83) | ✅ |
| 147.2 | Move non-rendering stateful UI helpers into covered core and re-audit the UI coverage exception (L83) | ✅ |
| 147.3 | Documentation, docs_validate, canonical verification set and phase gate (L83) | ✅ |
| 148.1 | Cut test-profile debug info to line tables and strip dependency PDBs, measure one ui_kittest target (M166; Medium gate: Cargo.toml) | ✅ |
| 148.2 | Turn the oversized branch into a soft clean, run the cleanup task daily, update CONTRIBUTING (L84) | ✅ |
| 148.3 | Measurement record, docs, canonical verification set and phase gate (M166, L84) | ✅ |
| 145.3 | Fix the late usage-page allocation past 32k pages and finish the 2.6M-row engine acceptance (H66, M165) | ✅ |
| 149.1 | H67: duplicate keys spanning leaf boundaries — RED equality/range contracts and strict descent | ✅ |
| 149.2 | H68: composite index leading-column lookup — RED contract and prefix-safe matching | ✅ |
| 149.3 | H69: NULL-leading pages and zero-byte duplicate suffixes — RED contracts and expansion fix | ✅ |
| 149.4 | H70: multi-index row updates — RED contract and old/new key replacement | ✅ |
| 149.5 | Phase 149 quality gate review (canonical verification set, docs, archive) | ✅ |
| 150.1 | H71: table-level primary-key model — core types, sidecar persistence, Jet logical-index flag, SQLite PRAGMA/CREATE TABLE, conversion and compact (RED contracts) | ✅ |
| 150.2 | H71: designer property/index picker and relationships canvas surface plus the DAO re-read acceptance | ✅ |
| 150.3 | M177: query record sources for forms and reports — resolve, bind and read-only runtime | ✅ |
| 150.4 | M179: QBE-to-SQL renderer and the read-only SQL view in the query window | ✅ |
| 150.5 | M178: print seam decision record — platform port versus crate, no code | ✅ |
| 150.6 | M178: report print path over the paginated page model with UI, wire parity and docs rows | ✅ |
| 150.7 | L88: expenses starter template with the categories lookup and referential integrity | ✅ |
| 150.8 | Documentation, canonical verification set and phase gate | ✅ |
| 151.1 | M169: public range lookups answer Ok(None) for (None, None) instead of panicking — RED contract first | ✅ |
| 151.2 | M168: ASCII-safe slicing and whitespace tokenizing in where_equality() — RED with İ and multiline SQL | ✅ |
| 151.3 | M170: index lookup errors propagate instead of collapsing into full-scan fallbacks — RED corruption pin | ✅ |
| 151.4 | L86: binary-search descend(), referenced-table scoping in run_sql_shadow, drop_table on a shifted usage map | ✅ |
| 151.5 | Documentation, canonical verification set and phase gate | ✅ |
| 152.1 | M176: ephemeral cache ADR decision record — artifact classes, fingerprint, read-mirror go/no-go, no code | ✅ |
| 152.2 | M173: on-demand PageStore with a bounded page buffer and a deferred health scan | ✅ |
| 152.3 | M174: usage-map-guided table reads, true row windowing, cached per-page live-row prefix sums | ✅ |
| 152.4 | Benchmark re-measurement (10k/100k/1M open, scroll, filter) and the BENCHMARKS honest-gaps refresh (L87) | ✅ |
| 152.5 | Documentation, canonical verification set and phase gate | ✅ |
| 153.1 | M171: dirty-page tracking with a temporary rollback journal — crash-recovery, encryption and lock-file contracts | ✅ |
| 153.2 | M172: index-backed uniqueness/orphan validation and buffered batch writes | ✅ |
| 153.3 | DAO acceptance, benchmark re-measurement, documentation, canonical verification set and phase gate | ✅ |
| 154.1 | M175: probe-driven equality joins and range pushdown in the shadow SQL path | ✅ |
| 154.2 | L85: group the join operands into a spec struct and delete the too_many_arguments allow | ✅ |
| 154.3 | M176 implementation only if the phase-152 ADR enables it; otherwise the decision stays recorded | ✅ |
| 154.4 | Benchmark re-measurement, documentation, canonical verification set and phase gate | ✅ |
| 155.1 | M180: guidelines guard test first — rule ids, provenance tags, check/source lines, review cross-reference and the 40-rule cap (RED) | ✅ |
| 155.2 | M180: docs/UI-GUIDELINES.md — 36 rules in seven clusters, provenance tags, source list with read dates, traceability matrix skeleton (GREEN) | ✅ |
| 155.3 | M180: two-axis review protocol in UI-DESIGN-REVIEW.md — rule column, blocking severity, labelled aesthetic findings | ✅ |
| 155.4 | M180: desk pass over the seven surface groups; matrix filled with evidence or gap; every gap filed as its own item (no UI code) | ✅ |
| 155.5 | Documentation wiring (ARCHITECTURE §12, AGENTS §9, CHANGELOG), canonical verification set and phase gate | ✅ |
| 156.1 | M181: guard every close path for staged edits — confirm apply/discard/cancel, viewport close guard, kittest each path | ✅ |
| 156.2 | M182: keyboard path for every context menu — Shift+F10/Menu key at the focused anchor, shortcut where menu-only, kittest, F1 page | ✅ |
| 156.3 | L91: query-result empty state distinguishes no-match from empty source and names the next action — kittest both, German catalog | ✅ |
| 156.4 | Documentation (UI-GUIDELINES matrix, handbook/F1, CHANGELOG), canonical verification set and phase gate | ✅ |
| 157.1 | M187: keyless batch writes succeed — RED two-row keyless batch test, empty-key guard in KeySets, keyed contracts stay green | ✅ |
| 157.2 | L94: CSV/XLSX size budget — try_reserve, one preflight reason across bus/UI/CLI/MCP, below-budget behaviour byte-identical, fixtures untouched | ✅ |
| 157.3 | L93: backfill ARCHITECTURE §13 rows 114–155 and add the phase-gate row rule | ✅ |
| 157.4 | Documentation, canonical verification set and phase gate | ✅ |
| 158.1 | M185: windowed RowRange source seam and temp-file shadow engine with no open_in_memory in the shadow path (pinned semantics kept) | ✅ |
| 158.2 | M185: QBE and the remaining whole-table readers (distinct_values, filter/sort, export) move onto the windowed source | ✅ |
| 158.3 | M185: 1M SELECT memory benchmark (peak independent of table size), temp-file cleanup contracts and BENCHMARKS record | ✅ |
| 158.4 | Documentation, canonical verification set and phase gate | ✅ |
| 159.1 | M186: page provider and dirty-page overlay behind Jet4Writer (untouched pages never materialized; journal, encryption and tail unchanged) | ✅ |
| 159.2 | M186: changed-page diff from the overlay; journal/index/cascade contracts and DAO acceptance stay green | ✅ |
| 159.3 | M186: cli-insert-ram 10k/100k/1M bound measurement and BENCHMARKS record | ✅ |
| 159.4 | Documentation, canonical verification set and phase gate | ✅ |
| 160.1 | M183: ADR decision among lazy native-query load, ADR-12 page-directory addendum and per-session owner index (no code before the record) | ✅ |
| 160.2 | M183: implement the chosen owner-page load path with identical native-query and snapshot results | ✅ |
| 160.3 | M183: 1M open benchmark re-measurement (low single-digit work, end-to-end under 20 ms) and docs/BENCHMARKS.md record | ✅ |
| 160.4 | Documentation, canonical verification set, phase gate and the PLAYBOOK §8 retrospective checkpoint (phase 160, L30 band review) | ✅ |
| 161.1 | K6: fix the update-mode artifact upload condition in .github/workflows/screenshots.yml so update=true uploads the rendered PNGs (High gate: workflow file) | ✅ |
| 161.2 | K6: dispatch acceptance evidence (update=true uploads handbook-screenshots, plain push skips), docs_validate and phase gate | ✅ |
| 162.1 | M189: datasheet inline per-column filter row under the headers through SetTableFilter/ClearTableFilters, frozen/scroll placement and truthfulness of header funnel and status chip | ✅ |
| 162.2 | M189: windowed (>1000 rows) behaviour decision, kittest pin, i18n and handbook update | ✅ |
| 162.3 | M190: render the editable new-record entry as the last grid row (Access asterisk row) inside the viewport with existing pending/read-only/AutoNumber gating | ✅ |
| 162.4 | M190: update layout pins, snapshots/screenshots and handbook text; remove or shrink the trailing panel and reserve_height budget | ✅ |
| 162.5 | Documentation (FEATURES/COMPATIBILITY/CHANGELOG), canonical verification set and phase gate | ✅ |
| 163.1 | M188: route both backstage Close Database call sites through the staged-edit close guard (CloseScope variant) and keep a cancelled Save page in place | ✅ |
| 163.2 | M188: kittest the confirm/discard/cancel paths, documentation, canonical verification set and phase gate | ✅ |
| 164.1 | M191: make the AppImage AppDir root and all directories world-traversable (0755) with AppRun executable, extend the smoke to assert it, and restore the README H1 headline | ✅ |
| 164.2 | M191: documentation (PUBLISHING/COMPATIBILITY/CHANGELOG), canonical verification set and phase gate | ✅ |
| 165.1 | M192: bundle pinned libxkbcommon-X11 runtime libraries into the AppImage and extend AppRun and the packaging smoke | ✅ |
| 165.2 | Documentation, canonical verification set, phase gate and PLAYBOOK §8 retrospective checkpoint | ✅ |
