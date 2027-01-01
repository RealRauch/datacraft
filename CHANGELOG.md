# Changelog

All notable, user-visible changes of the DataCraft crate family. The family
versions in lockstep (see `docs/PUBLISHING.md`); entries are
crate-attributed. Format based on [Keep a Changelog](https://keepachangelog.com).

## [Unreleased]

*Next version: **0.2.7** — additions and fixes bump the patch version under
the pre-1.0 policy in `docs/PUBLISHING.md`.*

### Added
- packaging: macOS releases carry a universal2 `DataCraft.app` in a DMG,
  with Apple Silicon and Intel binaries, an application icon, notices and
  read-only bundled samples; CI and release smokes mount the DMG and verify
  the bundle (phase 142 follow-up, M147). The app remains ad-hoc signed and
  un-notarised; the Gatekeeper approval path is documented.
- core/jet/sqlite/ui: Save As is an independent `save_as` capability, so a
  read-only database or bundled sample refuses in-place writes but can be
  saved as a separate writable copy; password protection keeps its separate
  `passwords` gate (phase 142 follow-up, M147).

## [0.2.6] - 2026-12-18

### Fixed
- packaging: the Linux AppImage bundles the pinned Ubuntu 22.04
  `libxkbcommon.so.0`, `libxkbcommon-x11.so.0` and `libxcb-xkb.so.1` under
  `usr/lib` and `AppRun` prepends that directory to `LD_LIBRARY_PATH`, so
  the desktop shell starts on hosts without `libxkbcommon-x11-0` (the
  AppImage catalog test) instead of panicking; the packaging smoke asserts
  the bundled libraries exist and resolve (phase 165, M192).

## [0.2.5] - 2026-12-18

### Added
- ui: the datasheet carries an always-visible inline filter row under the
  column headers - one input per column aligned with the frozen/scrolled
  column placement, confirming a criterion through `SetTableFilter` on Enter
  or focus loss, clearing the input to remove that column's filter, with the
  header funnel and status chip staying truthful; the windowed grid shows
  the row too and a confirmed criterion upgrades the tab to the full
  datasheet (phase 162, M189).
- ui: the new-record entry is the Access-style asterisk row inside the grid
  viewport - the last row after the records (first body row when the table
  is empty), scrolling and freezing with the columns; Enter or the `*`
  selector inserts through the existing `insert_new_row` path while
  AutoNumber, read-only and in-flight submission gates disable the cells,
  and the old footer strip is gone (phase 162, M190).
- query/core: shadow SQL streams bounded `WINDOW_ROWS` windows into a
  throwaway temp-file SQLite database with a bounded cache and removes the
  file on every outcome; QBE, distinct values, export and the datasheet's
  explicit upgrade share the windowed seam, so a 1M-row `SELECT` stays at
  ~10.8 MB peak independent of table size (phase 158, M185).
- jet: `Jet4Writer` is page-backed with a dirty-page overlay - untouched
  pages are read on demand from the open reader, the changed-page diff is
  the overlay, and a 1000-row batch peaks at 18.3 MB on both the 100k and
  1M files (phase 159, M186).
- jet: a shifted table usage-map window is read as marked owner pages only;
  the TDEF row-count validation keeps the fallback, cutting the 1M open
  from 61 ms to 15.4 ms end-to-end with identical native queries and
  snapshot results (phase 160, M183; ADR-13).
- csv/xlsx: sources above the documented 512 MiB budget answer a locatable
  refusal at open naming the file, its size and the limit instead of
  aborting on allocation; sources at or below the budget read exactly as
  before (phase 157, L94).
- ui: Shift+F10 and the Menu key open the focused surface's context menu - the
  active tab's strip menu (close others/left/right/all), the navigation
  selection's row menu, and the datasheet's focus-cell and selected-column
  header menus while the grid holds the keyboard focus; the shortcut joins
  the F1 list (phase 156, M182).
- ui: the empty query result names its cause and the next action - criteria
  miss (clear or edit in the query design), empty source table (named, open
  it to add records) or native SQL (edit and run again); non-empty results
  stay count-only (phase 156, L91).
- jet: write sessions commit only the changed pages in place - the pre-images
  go into `<database>.datacraft-journal` (fsync, per-page re-encryption, page-0
  tail counter, unlink as the commit point) and a matching journal is restored
  at open before page 0 is read, so an interrupted commit never leaves a
  half-written file; batch writes build their uniqueness/orphan key sets once
  and reuse cached TDEF/usage-map state, lifting the measured 100k insert
  throughput from 504/1 367 to 1 666/6 612 rows/s (indexed/index-free)
  (phase 153, M171/M172; `docs/BENCHMARKS.md` §153.3).
- core: the primary key is a first-class table model - one ordered column set, persisted in the
  sidecar, emitted as the Jet logical `PrimaryKey` index and SQLite `PRIMARY KEY`, enforced on
  writes and carried through conversion, compact and rename; the table designer shows and toggles
  it, and the relationships canvas marks it (phase 150, H71).
- core: form and report record sources resolve against tables, sidecar QBE queries and native saved
  queries; query-sourced forms and reports render the projected rows and refuse every write with a
  precise read-only reason (phase 150, M177).
- ui: the QBE query window shows a read-only SQL view of the model with the source dialect named;
  the rendered statement executes to the same rows on Jet (shadow) and SQLite (native)
  (phase 150, M179).
- core: a new `expenses` starter template - an `Expenses` table (date, category lookup,
  vendor, currency amount, notes) plus the `Categories` lookup table, joined by one
  referential relationship with integrity in both Jet4 and SQLite files; the backstage New
  page, the shipped sample set and `make_samples --check` include it (phase 150, L88).
- core: reports print through one `PrintReport` command - the paginated preview renders to a
  temporary PDF with the preview's page count, and the desktop's print host submits it to the
  platform spooler; the CLI and MCP receive the same event and path, and a hostless build answers
  precisely (phase 150, M178; ADR-11).
- ui: the Home tab carries a Clipboard group - Copy and Paste work on the
  active table datasheet through the same rendered display body Ctrl+C and
  Ctrl+V use (one app-owned body build, so a ribbon copy cannot diverge from
  the keyboard path), and both actions stay disabled with a reason while the
  active tab is not a loaded table datasheet (phase 141, M155).
- ui: the Home tab carries the data work now, not only the view switch -
  Sort & Filter (Ascending, Descending and Filter over the focused datasheet
  column; removing a sort stays the header's own three-step cycle and clearing
  filters the status chip, so no action is duplicated), Records (Delete Record
  through the same confirmation the row menu uses) and Find (the find/replace
  window). Each action is disabled with a reason while the active tab is not a
  table datasheet, and the payload is derived from the focused cell through the
  same core view-order call the datasheet uses (phase 135, M155).
- ui: External Data carries an Export group — one action per table format
  (CSV, JSON, XLSX, ODS) plus the report PDF export, opening the same dialogs
  the datasheet and print-preview affordances use; the disabled reason names
  the surface to open first (phase 135, M157).
- ui: the form and report contextual tabs carry a Controls group with the
  six toolbox controls, which moved out of the designer's side column; the
  actions stay disabled outside Design view and carry their own tooltips
  (phase 135, M156).

### Fixed
- packaging: the Linux AppImage AppDir is normalized to world-traversable
  0755 directories and 0644 files (`AppRun` and the three binaries 0755)
  before `appimagetool` packs it, so Firejail and the AppImage catalog test
  can execute `AppRun` instead of answering `Permission denied`;
  `smoke-appimage.sh` now checks the SquashFS directory modes and AppRun
  executable bit. The README carries a visible `# DataCraft` headline so
  the catalog name check agrees with the repository and AppImage name
  (phase 164, M191).
- ui: the backstage Close Database paths (Home and Save pages) route
  through the staged-edit close guard: closing with pending datasheet edits
  asks first, a confirmation applies the batches before closing, and a
  cancel keeps the database, its batch and the Save page in place
  (phase 163, M188).
- ui: closing a tab, the tabs to one side, all tabs or the window with staged
  datasheet edits asks first - a confirmation applies the pending batches and
  then closes, a cancel keeps the tab(s) and their batch; no close path
  discards staged work silently any more (phase 156, M181; the backstage
  Close Database path follows in phase 163, M188).
- ci: the screenshots workflow compares the typed boolean `inputs.update`
  directly again, so an update dispatch uploads the rendered
  `handbook-screenshots` artifact while plain push runs skip the upload
  (phase 161, K6).
- jet: a write batch into a table without a primary key (but with a unique
  column) no longer refuses the second insert with an empty-tuple primary-key
  violation - every row of the batch persists (phase 157, M187).
- jet: index-range lookups answer `None` for two open bounds instead of panicking, WHERE detection is
  ASCII-safe and whitespace-aware, and a corrupt index read propagates instead of
  silently degrading to a full scan; the interior descent binary-searches its separators and the
  shadow SQL path reads only referenced tables (phase 151, M168-M170, L86).
- jet: the physical-index read path keeps duplicate keys that cross leaf
  boundaries, matches the leading column of a composite index by prefix, and
  reads NULL-leading pages and zero-byte duplicate suffixes instead of
  reporting corrupt data; a row update swaps each physical index's own old
  key image, so a multi-index table never loses the entry of an earlier
  index (phase 149, H67-H70).
- jet: usage maps past one page keep a sliding window (the used map drops low pages as allocated, the free map never claims a dropped page, the page-1 global map reserves its shared rows, and a new index usage map starts at its first index page) - a 2.6M-row DAO fixture (33,373 pages) compacts in 10.3 s and the oracle accepts it with COUNT(*) = 2 600 000 (phase 145, M165, H66).
- jet/query: the engine's prefix-compressed index entries are decoded
  before comparing (a 1M `idx = 42` datasheet lookup returned 29 of
  10 000 rows), the lookup descends the B-tree from the root instead of
  walking every leaf, live-row indices resolve in one page pass, the
  composite `DetectingPort` forwards the index read seam, and native
  criteria narrow the driving table through the index - 10k/100k/1M filter
  4.14/13.22/28.31 ms and join 3.72/3.24/9.27 ms, against DAO 1.17/7.44/
  109.96 and 1.31/1.51/1.45 ms (phase 144, M164).

### Changed
- core/query: native saved-query equality joins drive from the smaller or
  criteria-narrowed side and probe an indexed larger partner through its index
  instead of materializing the whole table (an equal-size partner is scanned
  once), shadow-SQL single-table range queries push their range through the
  index seam, and the last crate-library `too_many_arguments` suppression is
  gone; the Jet page-read contract proves the join follows the index path
  rather than the table's page count (phase 154, M175, L85; 
  `docs/BENCHMARKS.md` §154.4).
- jet: the read path holds a bounded 512-page store instead of the whole file - pages are
  read and RC4-decrypted on demand, the idle-open working set falls from 205 MB to 7 MB at
  1M rows and the 1M open from 73.4 to 64.1 ms; datasheet reads are windowed through cached
  per-page live-row counts, and damage is now localised: a damaged file still opens, the
  damaged table answers precisely, and the salvage scan reports the pages (phase 152,
  M173/M174).
- docs: the desktop shell gains a checkable usability rulebook (`docs/UI-GUIDELINES.md`, 36 rules
  in seven clusters with provenance tags, a check and a source each) and the design review runs on
  two axes - aesthetic findings stay visual, usability findings cite a rule id and the severity
  scale gains `blocking`; a structural guard test pins the rule catalog, the review cross-reference
  and the traceability matrix (phase 155, M180) - no behaviour change.
- core: the flat crate root is grouped into per-concern packages plus the data/, presentation/ and 	ext/ groups (45 -> 24 flat .rs files, public paths kept through re-exports), and the five grown files were split under the size gate; the UI coverage-exception re-audit found no new non-rendering logic (phase 147, L83).
- jet: compact now completes the 1M-row class inside the DAO corridor:
  grown usage-map rows move onto their own page instead of overfilling the
  shared 4 KB page, rows are written page-bulk (one encode, one page write,
  one map update per page) and the index packing sizes entries instead of
  re-encoding the page per appended entry - 10k/100k/1M compact
  64.01/375.90/3 855.85 ms against DAO 20.40/141.26/1 504.42 ms, and DAO
  accepts and re-compacts the 100k and 1M outputs (phase 140, H65, M162).
- jet: compact rebuilds the physical index trees bottom-up from the rows it
  already holds — sorted leaves first, then each interior level — cutting
  the 100k compact from 15 495.74 ms to 2 406.89 ms (engine-accepted,
  post-compact SELECT unchanged); larger tables keep the incremental path
  until the usage-map window grows (H65). Equality lookup now routes
  through the physical index for datasheet filters, native-query sources
  and the shadow SQL materialization (phase 139, M161, L66).
- ui: the `App` root delegates its presentation state to five cohesive
  sub-states, the flat crate root is grouped into `chrome/`, `design/`,
  `dialogs/`, `layout/`, `nav/` and `windows/`, every
  `too_many_arguments` suppression is gone, and the pure row-window and
  column-order arithmetic moved to `datacraft-core` (phase 138, M159,
  T13) — nine committed semantic snapshots cover the major views; no
  behaviour change.
- core: the storage seam is split into seven capability sub-traits
  (`DriverPort`, `CatalogPort`, `RowReadPort`, `RowWritePort`,
  `SchemaPort`, `MaintenancePort`, `NativeSqlPort`) behind the unchanged
  `StoragePort` name, the report and VBA modules moved into the
  `reporting/` and `vba/` groups, and the command dispatch left `core.rs`
  for `core/dispatch.rs` (phase 137, M160, L78) — no command, wire or
  behaviour change; the CLI/MCP suites pin the JSON-RPC shape.
- docs: the session checklist reads only the applicable `LESSONS.md` sections
  (tests, build and process) instead of web/API boilerplate; the method
  checkpoint chain 123/128/133 is restored in order; two stale blocked steps
  (68.6, 80.3) close with their delivered outcome; a source-hygiene test now
  rejects a raw NUL byte in a `.rs` file and a blocked step that cites no
  open backlog item; the raw-line file-size gate keeps its definition and
  gains a refactoring cadence at every checkpoint (phase 136) — no behaviour
  change.
- ui: the duplicate "Queries" caption is gone (the database-tools group is
  now "Query Tools"), the quick-access "Save" reads "Save Design" so it no
  longer implies a database write, and the Analyze entry reads "Migration
  Readiness" like its window title (phase 135, L76).
- ui: the delete-record confirmation's permanently-deletes sentence lost a
  stray run of spaces that pushed part of the message out of view.

## [0.2.4] - 2026-12-05

### Fixed
- ui: every editable QBE grid input now carries its row and one-based
  column as the accessible name ("Field, column 1"), so a screen reader
  announces it instead of an unnamed field; the handbook capture and the
  parity test run with the accessibility check enabled again (phase 134,
  L73).
- docs: the user handbook's footer reads "page X of Y" again — a PAGE
  field, the literal separator and a NUMPAGES field in one centered
  footer paragraph; the build fails if either field is missing, and the
  cover keeps no footer (phase 134, L74).
- core: loading a design document (sidecar) now drops form filters whose form
  is not part of the loaded document - a form re-created under the same name
  starts unfiltered instead of silently inheriting the stale criteria (phase
  122, M144). Filters of forms the document still carries are kept; no
  command or wire surface changed.
- core: a build without the optional `sql-engine` feature now answers
  `Unsupported` for `RunSql` instead of `Parse` — the reason names the
  missing build feature (phase 124, L70). Builds with the engine keep
  `Parse` for genuinely malformed statements.

### Changed
- ci: a push whose files are all documentation now runs only the new
  `Documentation gate` (guard self-tests, Markdown link/anchor/image check,
  generated-reference parity) instead of the three-OS matrix, coverage,
  oracle and AppImage lanes; every other push and any unmapped path keeps
  the full run, and `workflow_dispatch` forces one (phase 132, M152). Proven
  by the documentation-only run 47500567821 (two jobs, heavy checks skipped)
  and the mixed runs before it.
- docs: the user handbook is now typeset from five parts with a cover, a
  contents page with page numbers, chapter page breaks, running header and
  page-number footer, numbered figure captions and a Tips section per
  how-to (phase 133, M154). The Markdown tree stays the truth; the build
  preprocesses it, applies a committed WordCraft script, asserts the
  structure and fails on a missing glyph or picture.
- docs: the user handbook's foundation — install, concepts and glossary,
  with the index map and first steps refreshed for the Windows installer and
  the Linux AppImage (phase 124, M1 of M143); `COMPATIBILITY.md` now records
  every unsigned artifact and its exact first-run prompts, with the signing
  insertion points (M148 stays open as the decision record).

### Added
- ui: the Access parity leftovers land together (phase 127, L69) - F11
  toggles the navigation pane and Ctrl+N/Ctrl+O land on the backstage
  New/Open pages; the datasheet's status bar carries First/Last record
  buttons, a writable table's header opens the field rename dialog on a
  double click (or through its context item) and a trailing Click to Add
  cell appends a field; the External Data group and command now read
  Import & Link / New Data Source; and the Expression window embeds into a
  report source control's content panel and a QBE criteria cell's context
  menu, seeding the current value and writing it back through the ordinary
  commands. Every action is one bus command, identical to the GUI, CLI and
  MCP vocabulary.
- ui/core: the Relationships mapper is now a full ER canvas (phase 128,
  GitHub #1) - every table is a field box with PK/FK markers and crow's-foot
  cardinality (one-to-one when the child column carries a unique index),
  with 50-200 % zoom, scrolling in both axes and draggable boxes whose
  positions persist per database in `ui.json`. Selecting a box pre-fills
  the create form and an edge's context menu deletes that relationship;
  every intent still dispatches exactly one existing
  `CreateRelationship`/`DeleteRelationship`, the same commands the CLI and
  MCP endpoint use.
- docs: ten screenshots of the real shell (backstage, datasheet, table
  design, QBE query, sort/filter, form design and runtime, report design and
  preview, relationships) are rendered headlessly from the shipped Bike Shop
  sample and embedded in the handbook and the README (phase 131, M153). A
  dedicated `screenshots` workflow re-renders only the UI areas a pull
  request touched (full run on dispatch) and fails on drift beyond the
  calibrated four-pixel budget; the handbook build fails on a missing image.
- docs: a FAQ page answers the eleven recurring questions, and every how-to
  ends with a short Tips section (phase 133, M154).
- packaging: the Linux release now ships
  `datacraft-<version>-x86_64.AppImage`, a single-file image built on the
  ubuntu-22.04 glibc baseline (appimagetool 1.9.1 and type2-runtime, both
  sha256-pinned). A CI lane extracts it and opens the Jet fixture, the
  samples and a CSV directory through the bundled CLI; `libfuse2` is the
  runtime requirement, `--appimage-extract-and-run` the documented fallback
  (phase 123, M145).
- packaging: Windows ships `datacraft-<version>-setup.exe`, an unsigned
  per-user installer (no UAC; Start Menu, Apps & Features, clean uninstall,
  optional CLI/MCP PATH task, deliberately no file associations). The
  release leg builds it and proves install → CLI opens fixture/samples/CSV →
  PATH add/remove → uninstall → user database survives (phase 123, M146).

## [0.2.3] - 2026-12-03

### Fixed
- jet: deleting the last leaf of a non-root index interior no longer unlinks
  that interior from its book (phase 117, H64) — the surviving interior keeps
  its place and only its moved separator is patched upward; before the fix the
  delete orphaned every remaining entry below it (1,484 live rows against
  1,274 entries on the 1,500-row three-level probe). The DAO engine accepts
  the resulting tree and resolves the index end to end; the 100,000-row
  compact stays engine-accepted. No command, wire or UI surface changed.

### Changed
- docs: the compatibility matrix, format reference, architecture mapping,
  crate pages and gate docs re-verified against the shipped phases 96-113
  (phase 114) - no behaviour change.
- docs: the user-handbook concept with its English seed pages (`docs/user/`,
  entry page and first steps) and a German DOCX/PDF derivative built on
  demand (phase 115) - the full 35-page tree stays tracked as M143, and no
  application surface changed.

### Added
- jet: the index B-tree generalizes to N levels (phase 113, roadmap
  §6/M140) — interiors split at capacity, separators propagate upward and a
  new root level forms on demand; the two-level byte shapes stay pinned and
  emptied interiors leave the book at any depth. The old ≈97k-row ceiling is
  gone: a 100,000-row indexed database compacts into a three-level tree that
  the real Jet engine accepts (`SELECT COUNT(*)` = 100 000, 2026-12-01); the
  stale-pointer sweep follows the same paths, and the writer handoff keeps
  the page-0 facts so compact-after-write works (F21). No command, wire or
  UI surface changed — the split is writer-internal.
- core/ui/cli/mcp: read-only salvage of damaged Jet4/ACE files (phase
  112, roadmap §10) — `SalvageDatabase` is path-based and needs no open
  session (a damaged file usually refuses the ordinary open): a page-local
  scan reports every damaged page with its precise reason, catalog names
  attach where readable (`tdef_NNNN` otherwise), and every readable row is
  recovered into a new verified file of the same family — report-only
  without a target, the source stays byte-identical, and a failed
  verification creates no file. Jet3 is report-only (no Jet3 writer),
  password-protected sources refuse precisely. The Info backstage page
  carries the two-step Salvage Database… flow and a report window; CLI
  `exec` and MCP `dispatch` reach the same command. The LVAL chain walk is
  bounded (a self-referencing memo chain now answers `chain revisits
  record` instead of looping), and the phase's clean-room damage corpus
  (three derived fixtures plus the D1–D10 characterization matrix) is in
  `docs/FIXTURE-SOURCES.md` §10.
- core/ui/cli/mcp: spreadsheet table export (phase 110, roadmap §11) —
  `ExportTable` gains the xlsx and .ods targets: Excel workbooks
  (`rust_xlsxwriter`) and OpenDocument spreadsheets (`spreadsheet-ods`)
  with numbers and booleans as native cells and the datasheet's text
  for dates, binary, GUID and complex values; the sheet name is the
  table name clamped to Excel's rules, a table beyond Excel's
  single-sheet row ceiling refuses precisely on xlsx, and both writers
  live behind optional core features the shipped clients enable. Bytes
  stay deterministic per input state — the .ods writer normalizes the
  upstream library's `HashMap`-ordered namespaces/manifest and its
  wall-clock zip timestamps, so re-exporting the same input is
  byte-identical in both formats. The datasheet carries the Export
  XLSX… and Export ODS… entries; CLI and MCP dispatch the same
  command.
- storage/core/ui/cli/mcp: cross-format conversion (phase 109, roadmap
  §19 stage 3) — `ConvertDatabase` turns the open Jet4/ACE or SQLite
  database into a fresh verified file of the other family: schema,
  rows (AutoNumber identities preserved), relationships and declared
  single-column indexes move; the source stays byte-identical and
  open; the design sidecar follows the converted name. Refusals answer
  precisely before any storage work (same format → save a copy, Jet3/
  CSV sources, existing targets, suffix conflicts); a failed
  conversion removes the partial target; composite/automatic indexes
  stay inventory-only. The Save page carries the Convert Database
  section; CLI `exec` and MCP `dispatch` reach the same command.
- core/ui: every shipped template materializes into Jet4 or SQLite
  (phase 109) — `CreateDatabaseFromTemplate` carries an explicit
  target family (`None` keeps the Jet4 default for pre-109 wire
  callers), the snapshot registry lists both families per template and
  the New-database template flow picks the family.
- sqlite: write parity stage 2 (phase 108, roadmap §19) — field
  alterations run natively through the dialect's own `ALTER TABLE`
  (ADD/RENAME COLUMN), index management creates/drops the native index
  through index-only property changes with the duplicate guard, the
  alter capability reports the honest write-session state (the design
  view's edit affordances enable over SQLite), and the cross-driver
  port contract pins the parity against Jet. Atomic batches already
  applied in one transaction (85.3); stage 2 is now delivered.
- jet/core/sqlite/ui: cascade writes honor the relationship's cascade
  declarations (phase 107, roadmap §13b) — the `MSysRelationships`
  `grbit` bits and SQLite's `ON DELETE/UPDATE CASCADE` clauses carry
  the same flags; a parent delete or key change cascades into the
  referencing rows (transitively, one atomic session on Jet,
  engine-native on SQLite) or refuses precisely without the flag, the
  write journal's preview refuses an orphaning batch, cascading writes
  clear the undo history, and the relationships editor carries the two
  cascade options. Note the behavior change: deleting a referenced
  parent row without a cascade declaration now refuses instead of
  silently leaving orphan rows behind.
- jet: the physical Jet index B-tree write path (phase 106, M139;
  roadmap §6/M15) — table creation emits engine-valid index leaf
  roots, inserts/updates/deletes maintain the tree incrementally
  (descend by key, split at leaf capacity, one separator patch per
  moved boundary key — never a per-insert tree rebuild), drops free
  the whole tree, and the dao-oracle differential closed: the real
  engine opens, scans, seeks and aggregates through DataCraft-written
  single-leaf and twice-split trees, with the usage, leaf and data
  pages byte-identical to the engine's own at the 250-row shape.
  Family-A benchmarks gained the indexed-insert cells (indexed batch
  writes at ~0.4-2k rows/s through the B-tree, same order of magnitude
  as the engine); compact of ≈97k-row indexed tables answers a precise
  refusal until the third B-tree level (BACKLOG M140).
- core/types/query: scale-aware decimals in reports and FK labels
  (phase 105, M138) — a report preview's bound text boxes, the grouped
  header key and the FK-follow labels render the declared scale; the
  criteria parser accepts the declared-scale form alongside the raw
  scaled integer, and the datasheet row editor's parser moved into
  `datacraft-types` as the shared rule. A computed expression keeps the
  raw form deliberately.
- jet/core: referential write parity (phase 104, M137; roadmap §13a) —
  an orphan insert, update, restore or batch operation against a
  declared relationship refuses on Jet exactly where SQLite's engine
  refuses it (precise, locatable reason; `NULL` child values pass), and
  a journal batch containing an orphan is refused in preview. Deletes
  stay allowed — cascades are §13b.
- types/core/ui/csv: scale-aware decimal display (phase 104, M135) — a
  fixed-point decimal renders with its declared scale (`25.50`, not the
  raw scaled integer) in the datasheet, the windowed tabs, the form
  runtime, the value viewer, the batch preview, the CSV driver's
  rewrite and the CSV/JSON exports; scale 0 stays byte-identical and
  the phase-99 export workaround delegates to the shared helper.
- core/ui/cli/mcp/tools: migration readiness and the benchmark
  instrument (phase 103, M134; roadmap §14/§18) — one read-only
  `AnalyzeApp` command aggregates per-object ring coverage with precise
  unsupported reasons, a VBA transpilation estimate, the linked-table
  inventory and an effort summary; the Database Tools > Migration
  readiness window renders every section read-only, and CLI `exec` and
  MCP `dispatch` carry the same report over the additive wire. The
  family-A benchmark harness (`tools/dao-oracle/bench.ps1`) and
  `docs/BENCHMARKS.md` record the roadmap §18 methodology and the first
  measured matrix against DAO (10k/100k/1M, narrow/wide) with the honest
  gaps.
- core/ui: designer parity (phase 102, M133; roadmap §16 stage 2) — both
  designers gain the missing interaction vocabulary. A placed control's
  property sheet edits its name, visibility, enabled state, weight and
  alignment (one command per edit, precise validation that leaves the
  design unchanged on failure) and persists the set in the sidecar; older
  sidecars load the defaults. Eight resize handles resize through the
  shared core geometry (grid snap, one-grid minimum, canvas/page clamp,
  one rect command per gesture). Bring to Front/Send to Back and Move
  Up/Move Down edit the paint order and the persisted tab order
  independently, each one command. Dragging a field from the palette
  binds it at the drop point (the click keeps the next-free-slot rule),
  and the print preview's fixed 0.9 zoom became a per-surface setting
  (50–200 %, persisted in `ui.json`).
- core/ui: windowed datasheet reads (101.5, M132) — the port gains
  `row_count` (jet from the TDEF counter, sqlite via `COUNT(*)`, csv and
  xlsx from their parsed tables; a backend without a cheap count answers
  a precise `Unsupported`), and a table above 1000 rows opens from a
  bounded 200-row window cache: the count sizes the list, scrolling loads
  the next window, "Load all rows" upgrades explicitly, and a filter, a
  sort or a staged batch upgrades on its own. The wire is unchanged — the
  snapshot never carried row data.
- ui/core: datasheet completeness (101.1–101.4, M132) — filter by value
  from the column's own list (bounded, ordered, blank entry where blanks
  exist, refused precisely when the list changed), find and replace over
  the visible rows (text columns, staged into the batch on atomic drivers
  and one `UpdateCells` command otherwise), movable columns in the header
  menu with every render and edit path following the display order, and a
  visible `(NULL)` marker.
- jet/core/ui/cli/mcp: linked-table inventory (100, M131; roadmap §9 stage
  0) — a Jet/ACE file's `MSysObjects` link records (`Type` 4 ODBC, `Type`
  6 Access-file) decode into a read-only inventory: local name, kind,
  external database path or connect string, foreign name and flags. The
  port boundary redacts `PWD`/`PASSWORD` values, so no snapshot, CLI reply,
  log or suite output carries the secret. The nav pane gains a counted
  `Linked tables` group with the one-line target and a boundary hint, the
  search matches the target, and the snapshot (CLI `--json`, MCP `inspect`)
  carries the same records. Nothing resolves or dials: opening a link
  answers a precise `Unsupported`, a link never enters the table catalog,
  and the file stays byte-identical. Three fixtures pin the shape (two
  pristine jackcess files plus a self-built Access fixture); the storage
  composite now forwards the inventory like every other session surface.
- core/ui/cli/mcp: table export to CSV and JSON (99, M130) — one
  `ExportTable` command writes a whole table to a new file: CSV with a
  header row and the datasheet text (RFC 4180 quoting, LF terminators, a
  decimal keeps its field's declared scale), JSON with the field-kind
  schema plus typed rows (numbers, booleans, `null`, dates as text,
  binary as hex, multi-value as an array). Bytes are deterministic, the
  target is created exclusively (an existing file is refused and left
  alone), a value JSON cannot carry answers precisely before anything is
  written, and the source database stays byte-identical. The datasheet's
  trailing row carries one entry per format with the save dialog and a
  completion notice; CLI and MCP dispatch the same command.

## [0.2.2] — 2026-11-23

> Release note: 0.2.1 was published incompletely — `datacraft-mcp` could not
> build against the registry tarball because the PDF font lived outside the
> `datacraft-core` package. The 0.2.1 versions are yanked; use 0.2.2.

### Fixed
- core: the PDF export font now travels inside the `datacraft-core` crate
  (`assets/fonts/` with its OFL text), so a consumer enabling the
  `pdf-export` feature builds from the published tarball; the dependent
  `datacraft-mcp` release resolves again.

### Added
- core/sqlite/ui/cli/mcp: SQLite SQL pushdown (98, M129) — the SQL window
  now executes statements natively on a SQLite source: full dialect
  (window functions, CTEs), real indexes, native views, typed results and
  EXPLAIN QUERY PLAN. The port keeps it read-only through the engine's
  own statement flag, so every write form (including `WITH … DELETE` and
  PRAGMA writes) answers a precise capability refusal; Jet/ACE/CSV stay
  on the shadow engine unchanged. The snapshot names the dialect and the
  SQL window shows it plus a Query plan toggle that renders SQLite's
  plan in the result grid; CLI and MCP dispatch the same command.
- core/ui/cli/mcp: PDF report export (97, M128) — a report's print
  preview exports to a new PDF file as its second render target: one PDF
  page per preview page, the report's own page geometry, text kept as
  text through an embedded Type0 Inter font with a ToUnicode map, and
  byte-identical re-export (fixed metadata, stable object order). The
  pure-Rust writer sits behind the optional core `pdf-export` feature
  (the shipped clients enable it), the preview toolbar gains an Export
  PDF… button with the save dialog and a completion notice, and CLI/MCP
  dispatch the same command. An existing target is refused; the source
  database and sidecar stay untouched.
- xlsx/core/ui/cli/mcp: Excel workbooks as read-only sources (96, M127) —
  a new `datacraft-xlsx` driver (calamine, core-only dependency) opens
  `.xlsx`, `.xlsm`, `.xls` and `.xlsb` as a database of sheets: the first
  row names the columns, kinds are inferred conservatively and every cell
  maps onto the domain values (empty → Null, formulas → their cached
  value, macros never read); all four families deliver identical kinds
  and values. The composite registry now carries multiple out-of-tree
  fallbacks, the snapshot disables every write affordance with the
  localized reason, and the datasheet renders the sheets like tables.
  Import File accepts Excel workbooks through a core-owned reader seam
  (preview and the ordinary create/insert chain). ODF and
  password-protected workbooks refuse precisely; fixtures are built by
  the new `tools/xlsx-fixtures/build.ps1` and pinned.
- jet/ace/core/ui/cli/mcp: maintenance — health facts and Compact (95,
  M126) — every Jet/ACE open now carries page-0 facts (version, page
  size/count, byte size, code page, encryption, password) and a bounded
  page-type scan whose damage findings fill the snapshot's `health`
  without blocking the open; `CompactDatabase` rewrites the open Jet4/ACE
  database from the embedded engine-written template, restores rows with
  their AutoNumber identities and user relationships, verifies the fresh
  file against the source, swaps it atomically at the same path and
  refreshes the session (identical input → identical bytes; real Access
  opens both the compacted `.mdb` and `.accdb`). The Info page renders
  the facts and a capability-gated Compact button with a localized reason
  and a completion notice; CLI and MCP dispatch the same command. Jet3,
  password-protected, Office-encrypted and Access-locked sessions refuse
  precisely; SQLite/CSV declare the capability as unavailable. Also fixes
  the detecting composite dropping the session's file facts, view/index/
  trigger/native-object inventory, relationship groups and the native
  view path (F15).
- ui: the dock rollout and the details Type column (93, M125/L64) —
  the Relationships mapper and the Expression window dock through the
  pane host like the SQL window (dock right/bottom or float, per-surface
  geometry in ui.json, the workspace never overlaps a docked pane, the
  pane header localizes its title), and the Object Details list renders
  each row's localized kind as a trailing Type column while keeping the
  nav sort, the search narrowing and the multi-select semantics.
- ui: the open-items sweep (92, M99/M108/L48/L51) — platform-chord
  keyboard shortcuts (⌘S/⌘W/⌘Z/⌘⇧Z on macOS, Ctrl+S/W/Z/Y elsewhere,
  with the help page and tooltips rendering ⌘ through one
  platform-aware formatter), the docked task-pane host piloted by the
  SQL window (dock right/bottom with resizable bounds or float, per-
  surface geometry in ui.json, the workspace never overlaps a docked
  pane), a navigation-pane search across categories, multi-select with
  Ctrl/Shift clicks and a selection-aware context menu, the flat Object
  Details view beside the category tree with local groups and palette
  colours persisted per database, and the low-power/RDP rendering mode
  (an Options tri-state over the detection; zero animations, no blurred
  shadows, ~30 fps interaction repaints, idle repaint at zero).
- cli/core/ui: version reporting across all three clients (91, M109) —
  the CLI answers `--version`/`-V` with `datacraft-cli <version>` on
  stdout (exit 0, before any database work, flag position irrelevant),
  the JSON-RPC transport gains the additive `version` method answering
  name and version, and the backstage Info page shows the row above the
  database facts — with and without an open database. One shared source
  (`datacraft_core::VERSION`, the lockstep workspace version); the label
  is localized, the value stays locale-neutral.
- ui/core: the import surface is honest about wrong-surface files
  (91, M111/M112/L53) — a Jet/ACE or SQLite file chosen in the Import
  File window answers a format-naming rejection naming the right surface
  ("open it via File → Open") instead of a decoder byte error or a
  silently imported garbage table (Jet bytes decode as text); the
  open-file pickers filter to their surfaces' extensions (text import:
  csv/txt/tsv, database open: mdb/accdb/sqlite/sqlite3/db, localized
  "Supported files"); composed import errors carry the source path
  exactly once; every path field names the chosen file prominently with
  the full path on hover.
- ui/core: shell chrome keeps every action reachable at narrow widths
  (88, M98/L45/L49) - ribbon groups collapse whole trailing groups behind
  one localized overflow control when the row runs out of width (the fit
  math lives in core, the menu stacks the hidden groups' own buttons so
  dispatch, disabled states and tooltips stay identical; no command
  leaves the window silently), the tab strip scrolls horizontally and
  scrolls the selected tab back into view on every activation, and the
  tab context menu gains Close Tabs to the Left/Right as bus commands
  (`CloseTabsToLeft`/`CloseTabsToRight` over the wire, activation moves
  to the anchor only when it was on the closed side); activating an
  already-open object re-activates its tab, now matched case-insensitively,
  and never touches a tab with a staged batch; a headless glyph-coverage
  contract walks both catalog languages and hostile names against the
  shipped font stack (T11).
- ui/core: datasheet selection, clipboard, fill and the cell value viewer
  (86, M101/M102) - a multi-cell selection model (anchor rectangle,
  Shift+arrows/Shift+click extension, whole-column selection through the
  header, Ctrl+A; the selection survives scroll untouched and clamps into a
  smaller row set after sort/filter changes); Ctrl+C copies the selection as
  spreadsheet-compatible TSV and Ctrl+V validates the pasted matrix's fit and
  every value before any cell changes, then writes through the tab's normal
  path (the H61 batch on an atomic-batch driver, direct row writes
  otherwise); Ctrl+D fills the selection from its top row and Del over an
  extended selection clears the cells to NULL - both as one command and one
  undo step; Shift+F2, Alt+click and the cell context menu open a value
  viewer (JSON indents only when it parses, binary values show a bounded hex
  view naming the truncation) whose multiline editor writes editable long
  text through the same path.
- ui/core: datasheet foreign-key navigation and the structured filter
  builder (87, M103/M104) - a key cell's context menu and F4 follow the
  declared key (composite constraints stay paired over the port's
  constraint groupings), the inferred `<table>_id` reference or the
  reverse referenced-by target: the target opens or activates with the
  row's key values as exact-equality filters whose encoding the real
  criteria parser validates, empty keys and unencodable values answer
  precisely, and drivers without relationship support hide the
  affordance; the datasheet's trailing row carries Back/Forward over the
  per-tab navigation stacks (a closed source reopens with its stored
  filter, a source with pending edits only activates); the reverse menu
  entries carry capped referenced-by counts (window-capped separate
  reads, the truncation named, counts cleared with the tab); the Filter
  Builder window edits a per-tab draft that serializes onto the existing
  criteria map through the core model (OR groups and duplicate columns
  fence precisely), the text mode stays the raw-criteria escape hatch
  including the bare wildcard's implicit Like.

### Changed
- ui/core: the datasheet sort order is total (91, M113) — NULLs sort
  first ascending and last descending (the Access convention), mixed
  families follow the documented `FieldValue` declaration-order rank,
  non-finite floats tier after their family's comparable values, and a
  renamed-away sort field clears its state instead of claiming an order
  the rows do not follow; the semantics are documented in FEATURES and
  a COMPATIBILITY matrix row.
- ui: the L47 design-review fix sweep (91 — M110/M114, L52/L54,
  M116–M122, L56–L63, M124) — the SQL window's result area is
  height-budgeted (a small result no longer grows the window toward
  full screen; large results scroll inside the bound), status lines
  truncate with an ellipsis and carry the full text on hover, the
  AutoNumber new-record cell renders its gate before input and the
  rejection names the column, freeze carries tooltips and a visible
  frozen boundary, the navigation pane reads honestly (the sort menu
  names its pane-wide scope and marks the active order, a row opens from
  its whole rect, the native inventory renders in the pane's row
  language, the category header is a plain label, view creation lives in
  the Views group menu), the Save page names every section, the Info
  values align into one column, the tool windows gain scroll (the
  relationship mapper), token-clean errors (the VBA viewer), labelled
  fields (the view editor), window-chrome close (the expression window),
  painted severity glyphs (the notices dialog) and aligned macro
  numbering, the form canvases scroll both axes with an accent selection
  ring and a painted combo caret, the report preview follows the
  report's PageSetup with page-scaled text, and the form navigation row
  gains First, Last and New record (capability-gated, the edit buffer
  flushed, the form sits on the new record).
- ui: datasheet edits stage into a pending batch instead of writing
  immediately (85, H61) — on Jet4 and SQLite sources every cell edit,
  new record and deletion collects into a per-tab edit buffer with
  amber pending markers; Ctrl+S previews the journal's own diff and
  applies the batch as one atomic write (a failed apply keeps every
  edit and the database untouched; Discard keeps the buffer; Escape
  discards the active record's staged changes; the grid refuses input
  while a submission is in flight). Drivers without the atomic-batch
  capability and read-only sources keep the immediate per-cell path.
- core: the snapshot reports the pending write journal as a compact
  summary (85, H61) — table, token and per-kind operation counts — so
  every client observes the batch awaiting confirmation, and
  `PreviewWrite` refuses while a journal for another table is pending.
- sqlite: row-write batches apply atomically (85, H61) —
  `write_row_ops` wraps the batch in one transaction with rollback on
  the first failure; the capability reports `atomic_batch: true`,
  retiring the phase-33 one-operation-at-a-time refusal.
- ui: native file and message dialogs no longer block inside the event
  loop (81, M97) — every picker and confirmation parks a request and its
  follow-up, the native host answers on a helper thread through rfd's
  non-modal async panels, and the flow resumes on a later frame. This
  removes the documented macOS `runModal`-in-winit abort class; Cancel,
  an unavailable dialog host and a picked path stay distinguishable, and
  the queued model is pinned headlessly through the scripted test host.
  One dialog runs at a time; the queued model is unverified on macOS
  hardware (no Mac available) — `docs/COMPATIBILITY.md` names the
  follow-up reproduction pass.
- core: atomic file saves (databases, sidecars, settings) are durable and
  concurrency-safe (80, H60) — every replacement now stages into a unique
  per-writer file (process id + counter), flushes it to disk before the
  rename, syncs the parent directory best-effort on Unix, restores the
  replaced file's permissions, resolves symlinked targets through the link,
  and retries the Windows sharing/lock errors (antivirus scanners, search
  indexer) with a bounded backoff. A crash between staging and the rename
  leaves the live file byte-identical with at most one orphan staging file.
- core/csv: CSV sources open beyond UTF-8-comma (80, H59) — one shared decode
  path behind the Import File flow and the CSV driver accepts valid UTF-8
  (with or without BOM), UTF-16LE/BE byte-order-mark streams and
  Windows-1252, and sniffs the delimiter (comma, semicolon, tab) outside
  quotes; undecodable bytes still refuse precisely instead of decoding
  lossily, and the Import File preview names the detected encoding and
  delimiter (German and English). Existing UTF-8 comma files keep their
  byte-identical results.
- publish: every published crate packages its own crates.io README (90,
  L44) — a per-crate page (purpose, public surface, feature flags, MSRV,
  license, product-page link) replaces the inherited root product README,
  which stays the product entry; PUBLISHING's release checklist names the
  per-crate README verification (`cargo package --list`).

## [0.2.0] — 2026-11-14

### Added
- ui/core: the empty-shell landing and the two-step New-database flow (75,
  L41–L43) — a cold start and the close of the last database land on the File
  backstage; the workspace returns with the next open, and the Back row still
  reaches the ribbon. The New page asks what to create first (blank or a
  shipped template) and where second, keeping the choice across Back. A blank
  database chooses its family explicitly — Jet4 (`.mdb`, the default) or
  SQLite — through `CreateDatabase`; a path whose known extension contradicts
  the chosen format answers a precise `InvalidInput` before the port, for GUI,
  CLI and MCP alike.
- types/expr/query/core: the crate-family split (76, L36–L37) — three new
  published crates `datacraft-types`, `datacraft-expr` and `datacraft-query`
  now carry the value/schema vocabulary, the expression engine and the
  query layer beneath `datacraft-core`, which re-exports every existing path
  (`datacraft_core::{schema, expr, qbe, query_engine, native_exec,
  sql_types}` and the native-query port vocabulary) unchanged. The shadow
  SQL engine's rusqlite dependency moved behind `datacraft-query`'s
  `sql-engine` feature.
- import: the Access migration tool (78, M88) — `datacraft-import` reads
  native Jet4/ACE `.mdb`/`.accdb` form/report designs through the pinned
  pure-Rust `jetdb` crate, without Microsoft Access, and merges the supported
  subset (label, text box, check box, combo box, command button, subform)
  into the `.datacraft` sidecar. The database is never written; unsupported
  controls and properties are reported per object and `--strict` exits 1 on
  them. Access 97 form/report designs stay unsupported; combo row sources
  and controls whose geometry Access stored only as a default are first-cut
  limitations (reported, never guessed).

### Changed
- core: the `sql-engine` feature is **off by default** and forwards to
  `datacraft-query/sql-engine` (76, L37). Consumers that relied on the
  default build for `RunSql` must enable the feature explicitly; a
  default-feature core is now C-free (no rusqlite in its graph). This is a
  breaking change, hence the minor version.

## [0.1.3] — 2026-11-12

### Added
- sqlite/ui: SQLite depth stage 0 (73, M90–M92) — a foreign `.sqlite` file
  now shows what it contains and reports its state honestly. The file's own
  views open as read-only objects (nav-pane Views group, datasheet, SQL
  path; sidecar designs keep the writable authority), indexes and triggers
  get a read-only inventory in the table design view, and the Info page
  lists the driver facts (`sqlite_version`, page size, journal mode,
  encoding, `user_version`, busy timeout, `STRICT`/`WITHOUT ROWID` tables)
  plus a bounded `quick_check` verdict — a damaged file opens with a precise
  warning notice instead of a late, unrelated query error. The open sets an
  explicit 5000 ms `busy_timeout` so short writer contention is waited out;
  a WAL session reports its mode; `WITHOUT ROWID` row windows follow the
  declared primary key and rowid writes answer a precise `Unsupported`.

### Added
- core/jet/ui: native Access object inventory (74, M87) — the navigation
  pane lists the catalog's native forms and reports read-only (names and
  counts from the `MSysObjects` object types, a precise "definitions are
  not decoded" hint, no tab and no write path). The companion feasibility
  study (M89) established the `MSysAccessStorage` container and the
  blob/`TypeInfo` string layer against the committed SaveAsText exports,
  but the numeric property-id table has no public source; the verdict is a
  documented stop, recorded in `docs/FORMAT-JET.md`.

## [0.1.2] — 2026-11-12

### Added
- ui: the feedback & honesty sweep (ROADMAP §16 stage 0) — Ctrl+Z/Ctrl+Y
  reach the shipped undo/redo commands (an empty history stays a no-op), every
  ribbon/QAT/backstage control carries a localized tooltip from one
  spec-complete registry, the status bar keeps a bounded clickable message
  history (newest-first dialog with Clear), F1 opens the localized shortcuts
  page, and whole-file commands (open, create-from-template, save-a-copy)
  queue behind a painted busy overlay instead of freezing an unannounced
  window (68).

### Added
- core/ui/sqlite: sidecar views (71) — a named SELECT stored in the
  `.datacraft` sidecar, opened as a read-only result tab with an editor;
  Jet/ACE/CSV execute it through the shadow SQL engine, while SQLite applies
  it natively (`CREATE VIEW`/`DROP VIEW`) and rolls the sidecar change back
  on a native failure. Trigger designs are decided in ROADMAP §19 but
  deferred.

### Changed
- ui: the M42 live-review pass (69) — the relationship mapper lists user
  relationships only (Access's `MSys*` system rows are filtered at load and
  can no longer be deleted), the Relationships/SQL/Expression toggles paint
  their open state, an open returns to Home while a create activates the new
  document, a question-mark help glyph sits in the ribbon tab row, the status
  filter chip lists and removes individual filters, datasheet headers show
  their filter and sort state, and every tool window opens centered.

### Fixed
- core/ui: the second M42 review round (70) — bare wildcard filters on text
  columns (`*a*`) match through the Access matcher instead of comparing the
  literal, the message history stores messages semantically and follows a
  live language switch, and the tool windows carry an accent frame with
  stronger controls and legible secondary text in both palettes.

### Added
- core/jet/sqlite/ui: object renaming (72) — one additive `RenameObject` bus
  command renames tables, queries, forms and reports from the navigation
  pane's context menu or F2. Tables rename physically (Jet/ACE: the catalog
  row plus every `MSysRelationships` object column; SQLite: `ALTER TABLE …
  RENAME`), while open tabs, datasheet view state, form filters and the
  sidecar's structural references follow the new name. Collisions and
  invalid names answer precisely; stored view SQL text stays verbatim;
  SQLite refuses case-only renames with a precise reason; CSV reports its
  capability boundary. The vocabulary is wire-additive (`Command`/`Event`
  are `non_exhaustive`), so the CLI and MCP clients dispatch the command
  unchanged.

## [0.1.1] — 2026-11-10

### Added
- core/ui/cli: server-source readiness — `OpenDatabase` carries an additive
  `SourceSpec {Path, Uri}`: `file://` URIs open exactly like their path
  equivalent through every client (backstage Open entry, CLI argument, raw
  wire and the MCP endpoint), the snapshot reports the session's source with
  a single core-side display form (Info page row), the file-bound
  `.datacraft` sidecar rule is pinned, and every other scheme answers the
  precise no-server-driver boundary naming the scheme and ADR-7 — no server
  driver ships yet; the ADR-7 extension note lands with the first driver's
  planning (65).
- ui/core: the form runtime edits bound records the Access way — text boxes stage per record (exactly one `UpdateRow` when the record is left, Esc reverts the field then the record, the `Required`/`AllowZeroLength` zero-length rule), checkboxes toggle two-state, combos list every row of a table/query row source (duplicates included) and accept free text, command buttons dispatch one action (open form/report, run query, apply filter) and form-scoped WHERE filters narrow the record set without touching the datasheet (64).
- ui/core: the designers edit the selected control's content — the one
  property each kind carries (label text, button caption, bound source
  field or embedded form) with precise validation; `SetFormControlContent`
  / `SetReportControlContent` are ordinary bus commands and the
  runtime/preview re-renders from the refreshed snapshot (63).

## [0.1.0] — 2026-11-08

### Added
- core: `DriverCapabilities::none()` — the conservative declaration a minimal
  driver starts from; `StoragePort::driver_id`/`::capabilities` are required
  trait methods now (M22).
- core: `Support`, `PortError` and `Command` are `#[non_exhaustive]` — adding
  vocabulary variants no longer breaks out-of-tree drivers and clients (M22).
- release: tag-triggered `release.yml` — Windows/macOS/Linux archives with
  binaries, samples and third-party notices, per-artifact smoke (Jet fixture,
  samples demo, CSV directory), sha256 checksums, draft GitHub release
  reviewed by a human before publication (M13, steps 26.1–26.2).
- jet/sqlite: writes across every capable source — ACCDB update/delete/alter/
  drop with byte preservation (25); design-time schema editing, index creation
  and relationship/foreign-key creation (32).
- core: native saved-query execution over the fenced Access dialect (27);
  encrypted Save-As and password change (27); CreateDatabase and
  CreateDatabaseFromTemplate with the shipped sample registry and sidecar
  auto-load (29); undo/redo history and recent databases (28).
- core/ui: the driver model — declarative capabilities, registry and
  core-computed affordances with localized disabled reasons — proven
  out-of-tree by the CSV directory driver; registered drivers are visible in
  the snapshot (30/36).
- ui: datasheet workflow — keyboard record navigation, horizontal scrolling
  with frozen columns, row deletion, in-place cell editing (40); first-class
  column filters with a status chip and the filter dialog in a window (44/45);
  record navigation reads the cursor the arrows write and the new-record row
  stays above the status bar (48).
- ui: designer affordances — relationship create/delete, expression window,
  VBA static-analysis viewer, report grouping picker (41); runtime control
  rects on the designer canvas (46); the contextual ribbon tab follows object
  activation (47).
- ui: visual overhaul — original iconography, backstage restyle, native file
  and message dialogs, window chrome polish (38); honest failure surfacing for
  corrupted date pictures, SQL dialect divergence and unsupported QBE
  criteria (39).
- jet: page-0 tail emit/maintenance on the create path — DataCraft-created
  files open in real Access; the `recover_mdb` example re-encodes
  engine-refused files (49).
- jet: Access co-existence — a sibling Access lock file (`.ldb`/`.laccdb`)
  opens the database read-only, names the lock file in the snapshot (CLI/
  MCP data), the status bar and the Info page, and answers a precise
  refusal on every write; DataCraft never creates or deletes lock files
  (53).
- core/ui: the Import File flow — an external CSV file becomes a table in
  the open Jet4/SQLite database over one bus chain (`ImportFile`: parse,
  L7-inferred column kinds, create + row inserts over the ordinary write
  path, capability-gated); the window previews fields and leading rows and
  the source file stays byte-identical (58).
- core/ui: every dispatch failure carries a stable machine-readable code
  from the new `FailureCode` vocabulary alongside the English reason
  (wire-additive; capability refusals map onto the affordance vocabulary);
  the UI localizes known codes and keeps the English text otherwise (62).

### Changed
- workspace: `datacraft-storage` split into `datacraft-jet` (clean-room
  pure-Rust Jet/ACE backend) and `datacraft-sqlite` (rusqlite backend);
  `datacraft-storage` remains as the driver composite (detection + samples)
  (step 31.2, M19).
- core: `rusqlite` is optional behind the default-on `sql-engine` feature;
  `SqlResult`/`Source` moved to `datacraft_core::sql_types` — the state and
  wire vocabulary stay C-free, and `datacraft-jet` builds without rusqlite
  (step 31.2).
- mcp: the headless stdio JSON-RPC endpoint is the standalone
  `datacraft-mcp` binary crate (step 31.3).
- core: journal batches gate on the declared atomic_batch capability (33);
  design-time schema edits and QBE projection respect the capability gates
  and the schema whitelist (42); CSV drivers infer column types beyond text
  (36).
- jet: a crafted tri-state Boolean NULL write answers a precise boundary
  message naming column, consequence and alternative, while SQLite keeps
  tri-state NULL — the cross-driver difference is deliberate and documented
  (36).
- jet: the retired Northwind fixture is replaced by a self-created,
  hash-pinned inventory (37).

### Fixed
- jet: Jet3 fixture test renamed away from the retired engine-boundary name
  (step 31.1).
- ui: ribbon group stretch and the status-bar panel overlap (44); the
  datasheet's trailing panels — including the new-record row — stay above the
  footer (48); record-arrow reading order (45); the close-database affordance
  and the contextual design view (44).
