# DataCraft — Architecture Blueprint

> Step 1.1 (item K2). Living document — updated at every architectural change.
> Language: English (binding, see `docs/PLAYBOOK.md` §2).
> Clean-room project: no Microsoft code, no MDB Tools code; public
> specifications and own observation only (see §12).

## 1. Mission

DataCraft is an open-source, cross-platform alternative to Microsoft Access:
verified reading of `.mdb` (Jet 3/4) and `.accdb` (ACE) files with a verified
Jet 4 write path for tables and rows — every compatibility claim is bounded by
the matrix in `README.md` — the classic Access UX paradigm (Ribbon,
Navigation Pane, tabbed documents, Datasheet/Design views, QBE query builder,
Form/Report canvas) rendered in an original, minimal, hardware-accelerated
visual language of its own — and a headless core that AI agents can drive exactly like
the GUI does.

## 2. Principles → mechanisms

| # | Principle (binding) | Concrete mechanism | Enforced by |
|---|---------------------|--------------------|-------------|
| 1 | Clean-room reverse engineering | Format knowledge only from public specs + own black-box observation; `libmdb` used exclusively as test oracle | `docs/LESSONS.md` #12; storage decision §6; High content gate |
| 2 | Visual originality | No Microsoft assets of any kind; original egui vector iconography; Access UX paradigm, own styling | Review; no MS binary assets in repo |
| 3 | MCP & headless automation | Every GUI action = one `Command`; UI is a thin projection of the headless core; JSON-RPC/MCP transport over the same command bus | §5; crate graph rules §4 |
| 4 | Autonomous testability | Deterministic test IDs (`ui_test_id()`), state query API returning serializable snapshots, no pixel assertions | `datacraft-core::ObjectId`; Phases 4/9 |
| 5 | Cross-platform portability | No COM/OLE DB/ADO/winapi anywhere; pure Rust + portable FFI (test-time only) | CI matrix Linux/macOS/Windows; `unsafe_code = forbid` |

## 3. System overview

```text
┌─────────────────────────────────────────────────────────────────┐
│                            Clients                              │
│  ┌───────────────┐  ┌────────────────┐  ┌────────────────────┐  │
│  │  egui shell   │  │ JSON-RPC / MCP │  │  headless test     │  │
│  │ (datacraft-ui)│  │ server (Ph. 9) │  │  harness (Ph. 9)   │  │
│  └───────┬───────┘  └───────┬────────┘  └─────────┬──────────┘  │
│          │ Command          │ Command             │ Command     │
│          ▼                  ▼                     ▼             │
│  ┌───────────────────────────────────────────────────────────┐  │
│  │ datacraft-core — command bus, application state, pure     │  │
│  │ reducers, UI-state snapshots, deterministic test IDs      │  │
│  └───────────────────────────┬───────────────────────────────┘  │
│                              │ StoragePort seam (ADR-7)          │
│  ┌───────────────────────────▼───────────────────────────────┐  │
│  │ datacraft-storage (composite)                             │  │
│  │  ┌─────────────────────────────┐   ┌───────────────────┐  │  │
│  │  │ datacraft-jet (pure-Rust    │   │ datacraft-sqlite  │  │  │
│  │  │ Jet/ACE reader & writer)    │   │ (rusqlite,        │  │  │
│  │  │ libmdb oracle: test-time    │   │  statically       │  │  │
│  │  │ only, LGPL, cfg(test))      │   │  bundled)         │  │  │
│  │  └─────────────────────────────┘   └───────────────────┘  │  │
│  └───────────────────────────────────────────────────────────┘  │
└─────────────────────────────────────────────────────────────────┘
```

Alongside the built-in Jet and SQLite probes, the composition roots register
the out-of-tree CSV and Excel drivers as fallbacks (`DetectingPort::with_fallback`,
ADR-7), so the composite's box above is the built-in set, not the full driver list.

The GUI, the CLI, the MCP endpoint and the headless test harness speak the same
command language. The GUI is **not** privileged:
a ribbon button and an MCP tool call dispatch the identical `Command` and
produce identical state transitions. That is what makes the GUI verifiable
headlessly (Principle 4) and the tool agent-operable (Principle 3).

## 4. Workspace & crate graph

```text
crates/
├── datacraft-core/      domain model, command bus, app state, test IDs
├── datacraft-query/     QBE, criteria parsing, native execution (Ph. 76, L37)
├── datacraft-expr/      expression engine — parse/evaluate/format (Ph. 76, L36)
├── datacraft-types/     value and schema vocabulary below core (Ph. 76, L36)
├── datacraft-import/    optional Access form/report migration (Ph. 78, ADR-9)
├── datacraft-jet/       clean-room pure-Rust Jet/ACE backend (Ph. 2+, split 31.2)
├── datacraft-sqlite/    SQLite backend, rusqlite statically bundled (Ph. 13, split 31.2)
├── datacraft-storage/   driver composite: detection + samples (Ph. 30)
├── datacraft-csv/       CSV directory driver — ADR-7 out-of-tree proof (Ph. 30)
├── datacraft-xlsx/      Excel workbook read driver — ADR-7 (Ph. 96)
├── datacraft-mcp/       headless stdio JSON-RPC binary (Ph. 9; own crate since 31.3)
├── datacraft-cli/       headless CLI client binary (Ph. 9)
└── datacraft-ui/        eframe/egui desktop shell (lib + bin `datacraft`)
```

`datacraft-ui` builds as a library with a thin `main` so the headless
`egui_kittest` suite (`tests/ui_kittest.rs`, T5) can drive the same widgets
through AccessKit; the layer boundary is unchanged — paint code only, all
decisions in core.

Dependency direction rules (review-enforced, never cyclic):

```text
datacraft-ui      ──► datacraft-core, datacraft-storage, datacraft-csv, datacraft-xlsx
datacraft-cli     ──► datacraft-core, datacraft-storage, datacraft-csv, datacraft-xlsx
datacraft-mcp     ──► datacraft-core, datacraft-storage, datacraft-csv, datacraft-xlsx
datacraft-storage ──► datacraft-jet, datacraft-sqlite, datacraft-core
datacraft-jet     ──► datacraft-core   (clean-room Jet/ACE backend)
datacraft-sqlite  ──► datacraft-core   (rusqlite backend)
datacraft-csv     ──► datacraft-core   (out-of-tree driver, ADR-7)
datacraft-xlsx    ──► datacraft-core   (out-of-tree driver, ADR-7)
datacraft-import  ──► datacraft-core   (optional migration adapter; jetdb only here)
datacraft-core    ──► datacraft-query, datacraft-expr, datacraft-types
                                       (command bus; re-exports the paths)
datacraft-query   ──► datacraft-expr, datacraft-types
                                       (QBE, criteria, native execution)
datacraft-expr    ──► datacraft-types  (expression engine)
datacraft-types   ──► (nothing internal)  (value and schema vocabulary)
```

The three bottom crates are the phase-76 answer to the crate-split policy
(ROADMAP §17): `core → query → expr → types` is acyclic, and core keeps its
direct `expr`/`types` edges only for the public re-exports
(`datacraft_core::{expr, schema, qbe, query_engine, native_exec, sql_types}`
plus `port::NativeQuery*`). The shadow SQL engine is the only rusqlite
consumer and lives in `datacraft-query` behind that crate's `sql-engine`
feature; core's switch forwards to it and is **off by default**, so a
default-feature core is C-free by construction.

The optional `datacraft-import` tool is the one place that links the
third-party `jetdb` crate (ADR-9, §18). It writes `.datacraft` sidecars only,
never the database, and is not linked into the `datacraft`,
`datacraft-cli` or `datacraft-mcp` binaries.

Out-of-tree drivers depend only on `datacraft-core` and are composed at
the binary composition roots via `DetectingPort::with_fallback` (ADR-7,
§16) — the storage crate never names them.

- Library and UI code never touches a driver directly; storage access
  happens exclusively through core commands. Only the binary targets
  (`crates/*/src/main.rs`) name `datacraft-storage`, `datacraft-csv` and
  `datacraft-xlsx` as the composition roots (the guard checks all three,
  `.github/scripts/dependency_boundaries.py`).
- No async runtime (tokio & co.). The egui event loop drives the process;
  background work uses `std::thread` + channels behind core ports.
- `[workspace.dependencies]` pins every external version once;
  `[workspace.lints]` defines shared lints (`unsafe_code = "forbid"`).

## 5. Headless core & command API (Principles 3 + 4)

Implemented in Phase 4 and extended phase by phase since; this section
pins the shape, not the variant list. The authoritative command
vocabulary lives in `datacraft-core/src/command/mod.rs` (the enum is
`#[non_exhaustive]` per M22 — clients match with a wildcard arm), the
event vocabulary in `event.rs` and the serializable state surface in
`snapshot.rs`. Row writes, undo/redo, save-as/password, relationships,
templates/samples, capability-gated dispatch (ADR-7) and the UI-parity
commands of phases 38–42 all speak it.

**Journaled batches are the shared preview-then-commit path** (L26, H61):
`PreviewWrite`/`ApplyWrite`/`RollbackWrite`/`DiscardWrite` serve agents over
the wire and the datasheet's pending-edit buffer (phase 85): cell edits, new
records and deletions stage per tab, the Pending Changes window previews the
journal, Ctrl+S applies one batch and Escape discards the active record's
staged changes. Drivers without `atomic_batch` take single-operation batches
and read-only sources disable the affordance. The immediate row commands
(`InsertRow`/`UpdateRow`/`DeleteRow`) remain for one-off writes, and
`UndoWrite`/`RedoWrite` keep their separate bounded history in `undo.rs`
(U14). The form runtime's data-entry and button-action model is ADR-8
(§17).

**Disk commits are page-scoped and crash-safe** (phase 153, M171): a write
session no longer replaces the whole file. `Jet4Port` writes the pre-images of
the changed pages into `<database>.datacraft-journal` (fsync), rewrites only
those pages in place with their per-page encryption, advances the page-0 tail
counter and unlinks the journal as the commit point; `PageStore::open` restores
a matching journal before reading page 0 and refuses a foreign one. The
writer is page-backed since phase 159 (M186): `PageImage` reads untouched
pages from the open reader on demand and keeps only dirty pages in an
overlay, so the changed-page diff is the overlay itself and peak memory is
O(dirty pages), independent of file size; the journal and encryption stay
unchanged. Format details live in `docs/FORMAT-JET.md` ("In-place page
commit and rollback journal").

**Sources** (phase 65, item L8; ADR-7): `OpenDatabase` carries an additive `source: Option<SourceSpec>` — `None` (absent on the wire) keeps the plain `path` open byte-identically; `Some` is authoritative (`Path` must agree with the command path, `Uri` resolves `file://` URIs to their local path with RFC 8089 drive forms and `%HH` decoding, and every other scheme answers the precise no-server-driver boundary naming the scheme and ADR-7). The open session keeps its spec: the snapshot carries `source`, a core-side `Display` is the single render point, and the `.datacraft` sidecar stays file-bound (filesystem-backed sessions only — every session today). The backstage Open entry, the CLI `open` argument and the raw wire all accept the URI form; the first actual server driver decides credentials/SSL behind the no-async rule and gains the ADR-7 extension note at its planning.

```rust
/// Every user-visible action, GUI or agent, is exactly one command.
pub enum Command { /* the authoritative list is command.rs */ }

/// Observable outcome of a dispatch; the UI re-renders from state, agents assert on events.
pub enum Event { /* DatabaseOpened { .. }, TabOpened { .. }, .. */ }

impl Core {
    /// Pure reducer over application state; I/O happens behind ports (StoragePort, fs).
    pub fn dispatch(&mut self, command: Command) -> Vec<Event>;
    /// Serializable snapshot of everything the UI shows — the headless test seam.
    pub fn inspect(&self) -> UiStateSnapshot; // serde::Serialize
}
```

**Test-ID convention** (deterministic, dot-separated, stable across releases):

```text
ribbon.<tab>.<group>.<action>     e.g. ribbon.create.tables.table_design
qat.<action>                       e.g. qat.save_design
backstage.<page>.<control>         e.g. backstage.open.open_database
navpane.<state>.node.<kind>.<name> e.g. navpane.expanded.node.table.customers
workspace.tab.<object-id>          e.g. workspace.tab.table.customers
datasheet.<table>.cell.<row>.<col> e.g. datasheet.customers.cell.12.name
qbe.grid.<row>.<col>               e.g. qbe.grid.criteria.3
form.canvas.control.<name>         e.g. form.canvas.control.txt_name
```

Domain identifiers carry the scheme: `ObjectId::ui_test_id()` renders
`navpane.<state>.node.<kind>.<name>` so the navigation pane and the tab bar
derive their IDs, never invent them. Headless tests assert on
`UiStateSnapshot` JSON — never on pixels (Principle 4).

## 6. Storage engine — decision record

**Decision (2026-10-31, human-approved):** the Jet/ACE read **and** write paths
are implemented in pure Rust (clean-room). `libmdb` (MDB Tools) is used
**only as a test-time oracle** behind `#[cfg(test)]`/feature gates; release
builds never link it.

| Criterion | libmdb FFI (runtime) | Pure Rust engine |
|---|---|---|
| `.mdb`/`.accdb` read | mature | built by us, spec-based |
| **write** | practically absent — no accurate Access-compatible writer | **only viable route to Access-compatible writes** (verified claim set: README matrix) |
| license | LGPL-2.1, dynamic linking only | none (product code) |
| cross-platform build | GLib dependency, vcpkg/MSYS2 pain | `cargo build` everywhere |
| correctness confidence | battle-tested reader | oracle cross-check in CI replaces that |

**Alternatives considered:** (a) libmdb runtime backend — fastest read path,
but no write path and a second implementation of the same boundary later;
(b) pure Rust without oracle — loses a free, battle-tested correctness
reference. Rejected for the reasons above.

**Consequences:** Phase 2 is longer than an FFI shortcut; LGPL stays confined
to dev/CI; every Jet 4/ACE read milestone is proven by (1) golden-file
fixtures and (2) strict schema/row comparison against the oracle. Jet 3 has
fixture coverage only (no libmdb oracle). The verified claim set and its
limits live in the README compatibility matrix.

**Trait boundary** (implemented in Phase 2.1):

```rust
pub trait StorageEngine: Send {
    fn open(&mut self, path: &Path) -> Result<DatabaseMeta, StorageError>;
    fn schema(&self) -> &[TableSchema];
    fn read_rows(&self, table: &str, range: RowRange) -> Result<RowBatch, StorageError>;
    fn write_rows(&mut self, table: &str, ops: &[RowOp]) -> Result<WriteReport, StorageError>;
    fn flush(&mut self) -> Result<(), StorageError>;
}
```

No Jet/ACE-specific types leaked across that boundary — the core worked
against `TableSchema`/`RowBatch` domain types, and backend selection was
feature-gated (`jet-rs` product, `libmdb-oracle` test). Both mechanisms are
historical: today the oracle exists only behind `#[cfg(test)]` and product
composition is the driver registry below.

Since Phase 13 the same port also fronts a **SQLite** backend, and since
Phase 30 the **CSV** directory driver docks the same way (ADR-7):
`DetectingPort` sniffs the file magic (or the directory shape) at `open` and
delegates to the registered driver — Jet/ACE, SQLite or CSV — so all clients
keep one command vocabulary for every source family. `InsertRow`/`SqlRan`
are port-level writes and the shadow-SQL engine reads every source through
the port (see `docs/FORMAT-JET.md` §"SQLite backend").

The `StorageEngine` snippet above is the historical Phase-2 record; the
living boundary is the core-owned `StoragePort` trait. The Phase-2 trait —
with its in-memory reference backend and the `engine_boundary` suite — was
**retired in Phase 31 (M21)**: one seam only (`StoragePort`, ADR-7). The
contract assertions live on as the cross-driver
`crates/datacraft-storage/tests/port_contract.rs` suite (plus
`port_contract_parity.rs`) and the per-driver capability invariants
(`jet_capabilities`, `sqlite_capabilities`). Since Phase 30 the driver
model — declarative capabilities, registry detection, out-of-tree driver
crates — is governed by ADR-7 (§16). Since phase 137 (M160, L78) the seam is
a composition of capability sub-traits (`DriverPort`, `CatalogPort`,
`RowReadPort`, `RowWritePort`, `SchemaPort`, `MaintenancePort`,
`NativeSqlPort`) under the unchanged `StoragePort` name — see the ADR-7
addendum in §16 — while the report and VBA modules live in the `reporting/`
and `vba/` groups, re-exported at the crate root under their historical
names, and `core/dispatch.rs` carries the command match. The core root is grouped the same way since phase 147 (L83): the per-concern packages (`command/`, `core/`, `database/`, `export/`, `forms/`, `import/`, `port/`, `port_mock/`, `referential/`, `ribbon/`, `snapshot/`, `undo/`) and the `data/`, `presentation/` and `text/` groups keep 24 flat root files, all re-exported under their historical paths. Since phase 138
(M159, T13) the UI crate root groups its modules into `chrome/`, `design/`,
`dialogs/`, `layout/`, `nav/` and `windows/`; since phase 143 (M163) `App` owns the five
sub-states as direct sibling fields (no `Deref` shim); the pure row-window and
column-order arithmetic lives in core.

**Format milestones:** JET4 (`.mdb`) read → ACE (`.accdb`) read → JET4 write →
ACE write. Each milestone: spec → decoder/encoder → proptest round-trip →
golden files → oracle comparison. Landed so far: Jet4 read, Jet3 (Access 97)
read incl. chained TDEFs, >255-byte jump-table rows and overflow/LVAL pages,
embedded-OLE columns (fixed 0x11 long binary), ACE read and complex values
(attachments, multi-value, version history; Phase 16), Jet3/Jet4 RC4 database
passwords and page encryption (Phase 16; ACE Office encryption stays a precise
`Unsupported`), the Jet4 writer core incl. update/delete, drops, design-time
alter, index/relationship creation and journaled batches (tables + rows,
usage-map-consistent; Phases 10–11, 24, 32), the ACE write path (Phase 25),
the SQLite read/write backend (Phase 13; indexes/foreign keys in 32, native
depth in 73/108), the CSV directory driver (Phase 30), the Excel read driver
(Phase 96), the Phase 17 read-only programmability layer (named macros, VBA
extraction/viewer/static analysis), native saved-query decode and the
qualified-dialect execution (Phases 15, 27), encrypted Save-As with password
change (Phase 27), the maintenance layer (health facts, compact and salvage;
phases 95 and 112), physical Jet index B-trees maintained and split at any
depth (106, generalized in 113), referential enforcement and cascade writes
(104/107), the export targets (PDF 97, CSV/JSON 99, xlsx/.ods 110) and
cross-format conversion (109). Remaining write-path work:
LVAL-chain writes for complex values, the ReplicationId AutoNumber
flavor, Jet's tri-state Boolean NULL (documented rejection, M24) and the
manual Access-repair gate of the shipped samples. Native Access form/report
embedding stays a documented stop (M89). The README compatibility
matrix is the claim set.

## 7. Domain data model (delivered in Phase 3)

Access type mapping (native Jet/ACE types ↔ DataCraft domain types):

| Access UI type | Jet/ACE storage | DataCraft domain |
|---|---|---|
| Short Text | text, fixed/variable, UTF-16 | `Text { max_len }` |
| Long Text | memo pages (multi-page) | `Memo` |
| Number (Byte/Integer/Long/Single/Double/Decimal) | 1/2/4/4f/8f/16-byte numeric | `Number(NumericKind)` |
| Date/Time | OLE Automation DATE (f64 days since 1899-12-30) | `DateTime` |
| Currency | scaled 64-bit integer (10^-4) | `Currency` |
| AutoNumber | Long/Integer + counter or GUID | `AutoNumber(AutoKind)` |
| Yes/No | 1 byte bitfield | `Boolean { tri_state }` |
| OLE Object / Attachment | multi-page binary + header maps | `Binary { kind }` |

Field properties (Input Mask, Format, Default Value, Validation Rule/Text,
Required, Allow Zero Length, Indexed, Caption) are modeled as a typed property
map with Access-compatible semantics — validated per type in Phase 3.

**Decision record (ADR-1, 2026-10-31 — resolves BACKLOG item M1):** persistence
of the form/report design layer. Real `.accdb` files store forms/reports in
binary system tables; DataCraft persists its design layer (forms, reports,
control layouts, UI state) in an **own, versioned sidecar document** (serde
JSON, `.datacraft` next to the database file, schema version field,
forward-migration rule). The ACE writer landed in phase 25, but native
form/report embedding stayed a documented stop after the phase-74.2
feasibility verdict (M89); the sidecar format stays the portable design store
and is what MCP agents script against.

**ADR-1 addendum (2026-11-03 — resolves BACKLOG item H45):** the sidecar is
also the **authority for field properties**. The Jet/ACE writer leaves
`MSysObjects.LvProp` `NULL` (the file stays Access-readable); the full
`FieldProperties` sheet lives in the sidecar's `tables` list and is overlaid
onto the physical catalog on open and after design-time schema refreshes.
A stale table/field or a property that does not fit the live kind is a
precise error (explicit load) or `sidecar_error` (auto-load), never a silent
loss. Encoding the `MR2` property pack into `LvProp` so Access itself shows
defaults/captions is a separate, deferred storage-format item
(`docs/ROADMAP.md` §6).

**ADR-1 extension (ADR-12, §21):** ephemeral, deletable cache artifacts
(page directory, optional read mirror) live **outside** this sidecar and
are never a source of truth; see §21 for the artifact classes, the
fingerprint and the delete-safety invariants.

## 8. Rendering & performance

- egui immediate mode; **no layout or business logic in paint code** — layout
  computations are pure functions in core (unit-testable, Principle 4).
- Shared grid core (Phase 6): virtualized painting of visible cells only,
  zero-copy row slices, columnar value cache — the GridCraft philosophy.
- Read path (phase 152, M173/M174): a bounded page store (512 pages, page 0
  pinned, per-page RC4) replaces the whole-file buffer, so an open session's
  memory no longer scales with the file (idle open ≈5–7 MB at 10k–1M rows);
  rows are read windowed through cached per-page live-row prefix sums and
  only a table's own pages are walked. A shifted usage-map window marks
  owner pages only - it is not an implicit owned prefix (phase 160, M183);
  mapped row totals are validated against the TDEF count with a full-scan
  fallback, closing the 1M open cost without a cache artifact. Persisted
  accelerators stay ephemeral and deletable (ADR-12, §21).
- Shadow SQL and the whole-table readers (QBE, distinct values, export, the
  datasheet's documented upgrade) stream bounded `WINDOW_ROWS` windows
  through the `WindowRows` seam into a temp-file SQLite database with a
  bounded cache (`cache_size`, `temp_store = FILE`), removed on every
  outcome; no source is loaded whole into memory (phase 158, M185).
- Target: 60 FPS with million-row virtual scrolling; no per-frame allocations
  on the hot path (reuse `Vec`/`String` buffers).
- In-code iconography: egui `Painter` vector primitives; the backstage/chrome
  nav glyphs adapt the sibling Crafting Apps' in-code set (GridCraft/WordCraft,
  MIT OR Apache-2.0, attributed in `THIRD-PARTY-NOTICES.md`) — no Microsoft
  assets (Principle 2).

## 9. Test strategy

Details and the coverage-exception registry live in `docs/TESTING.md`.
Layers: colocated unit tests → crate integration tests → `proptest`
(property-based parser/round-trip tests) → golden-file tests against committed
fixture databases → libmdb oracle comparison (`cfg(test)`) → headless E2E over
the command bus (Phase 9). Mechanical gates in CI: coverage ≥ 95 % lines,
all `.rs` files < 500 lines, `clippy -D warnings`, `rustfmt --check`,
test matrix on Linux/macOS/Windows.

## 10. Module & file rules

- Every `.rs` file < 500 lines (CI gate; design target < 400).
- One module per concern; parser modules split by page type, UI modules by
  component (ribbon, nav pane, workspace, datasheet, design grid, QBE, canvas).
- Tests colocated (`#[cfg(test)] mod tests`) for units; cross-crate behavior
  in `crates/*/tests/`.
- `unsafe_code = "forbid"` workspace-wide; the eventual FFI oracle module is
  the only scoped exception, feature-gated and confined (LESSONS #11).

## 11. Repository layout

```text
datacraft/
├── Cargo.toml                  workspace manifest (single version source)
├── rust-toolchain.toml         pinned toolchain (H3)
├── crates/
│   ├── datacraft-core/         lib — domain, commands, state
│   ├── datacraft-query/        lib — QBE, criteria, native execution (L37)
│   ├── datacraft-expr/         lib — expression engine (L36)
│   ├── datacraft-types/        lib — value and schema vocabulary (L36)
│   ├── datacraft-import/       lib+bin — Access migration tool (ADR-9)
│   ├── datacraft-csv/          lib — CSV directory driver (ADR-7)
│   ├── datacraft-jet/          lib — clean-room Jet/ACE backend (pure Rust)
│   ├── datacraft-sqlite/       lib — SQLite backend (rusqlite bundled)
│   ├── datacraft-storage/      lib — driver composite (detection + samples)
│   ├── datacraft-cli/          bin — headless CLI client
│   ├── datacraft-mcp/          bin — headless stdio JSON-RPC endpoint
│   └── datacraft-ui/           lib+bin — eframe desktop shell
├── fixtures/                   reference .mdb/.accdb databases (Ph. 2)
├── docs/                       PLAYBOOK, LESSONS, ARCHITECTURE, TESTING
│   └── archive/                stepwell append-only archives
├── .github/workflows/ci.yml    quality gates (High-class file: changes need human release)
├── BACKLOG.md                  open items only
└── PROGRESS.md                 phase table + active phase blocks
```

## 12. Licensing & clean-room policy

- DataCraft code: MIT OR Apache-2.0 (dual-licensed; finalized with the skeleton).
- `libmdb` (MDB Tools): LGPL-2.1 — test-time only, never linked into release
  binaries, attributed in README/NOTICE.
- Clean-room rules (binding): sources of format knowledge are public
  specifications (Microsoft Open Specifications, e.g. the ACCDB binary format
  documents) and community format documentation — **never** MDB Tools source
  code, never decompiled Microsoft binaries. Review findings quoting internal
  upstream code are a High-class gate (LESSONS #12).
- **UI reference discipline (2026-11-08):** Microsoft's Access support
  documentation (`support.microsoft.com/access`) is the idea source for UI
  structure — flows, affordances and surface organization are studied there,
  nothing is copied: Microsoft graphics, icons, screenshots and other assets
  are never used; longer descriptive texts are written in our own words. The
  visual language stays the original token system (ADR-6).
- **Usability rulebook (2026-12-09, M180):** `docs/UI-GUIDELINES.md` carries
  36 checkable usability rules in seven clusters, each with a provenance tag
  (`[MS-OFFICE]`, `[MS-WINDOWS]`, `[ACCESS-DOC]`, `[OBSERVED]`, `[HOUSE]`), a
  check and a source or observation; the ids are stable and the catalog stays
  at or below 40 rules. The review protocol in `docs/UI-DESIGN-REVIEW.md`
  runs on two axes — aesthetic findings keep the three questions, usability
  findings cite a rule id and may be `blocking`. The shape (ids, tags, check
  and source lines, review cross-reference, seven-surface traceability
  matrix) is guarded by `crates/datacraft-ui/tests/guidelines.rs`; nothing
  Microsoft is quoted or copied.

## 13. Phase mapping

The live status of every step is `PROGRESS.md`; completed phase detail
blocks live in `docs/archive/PROGRESS_ARCHIVE.md`. This table maps each
phase to what it delivered:

| Phase | Delivers |
|---|---|
| 1 — Blueprint & Skeleton | this document, workspace, CI gates, testing policy |
| 2 — Storage Engine Core | Jet page layer, TDEF/TDAT decoder, libmdb oracle (the trait snippet of §6's historical record) |
| 3 — Data Model & Schema | Access data types, field properties, serde persistence |
| 4 — Headless Core & Command API | command bus, state query, test IDs, JSON-RPC stub |
| 5 — UI Skeleton (egui) | app shell, ribbon, navigation pane, tabbed workspace |
| 6 — Datasheet & Design View | shared grid core, datasheet, table design view |
| 7 — QBE Query Builder | relationship mapper, QBE grid, query engine |
| 8 — Form & Report Canvas | WYSIWYG canvas, Access control types, form runtime |
| 9 — MCP Endpoint & Automation | MCP/JSON-RPC server, headless E2E harness, CLI client, release prep |
| 10 — Jet4 Writer, Reports & Release | Jet4 writer workstream, Jet3 read, report designer + print preview, fixture pin integrity |
| 11 — Port Write-Through & Journal | insert/update/delete through the port, journaled write profiles |
| 12 — Access Look & Theme | Access ribbon/nav-pane/status/datasheet styling over the token system |
| 13 — SQLite & SQL | SQLite source backend, SQLite writes, SQL window |
| 14 — ACCDB Read | ACE fixtures and the ACE read path |
| 15 — Expressions & Saved Queries | expression service, field wiring, `MSysQueries` decode |
| 16 — Complex Values & Encryption | attachments/multi-value/version history, RC4 passwords, Jet3 remainders |
| 17 — Macros, VBA & Docs Accuracy | read-only macro inventory, VBA extraction/viewer/static analysis, verified compatibility matrix |
| 18–19 — UI Localization & Settings | i18n kernel, complete German catalog, `ui.json`, language switcher |
| 20 — Look & Typography | neutral tokens, Inter/JetBrains Mono typography, original vector iconography, Light/Dark/System appearance |
| 21 — Access UI Alignment | contextual ribbon tabs, quick access toolbar, backstage, datasheet/nav-pane/tab UX, keyboard |
| 22 — Settings Hardening | atomic `ui.json` save, window position/maximized state, off-screen rescue |
| 23 — Hardening & Test Gaps | CLI process E2E, headless kittest UI suite with AccessKit snapshots, native-query decode errors surfaced at open |
| 24 — Jet Writer Remainder | AutoNumber counter maintenance, table drops through the writer, design-time schema editing |
| 25 — ACCDB Write | ACE write contracts, port write-through and bus E2E on `.accdb` |
| 26–29 — Release, Queries, UI Rest, Samples | release engineering, native query execution + encrypted save-as, undo/redo + recent databases, create-database flow, templates and shipped samples |
| 30 — Driver Model | declarative per-session capabilities, registry detection, CSV directory driver, capability-disabled UI affordances (ADR-7, §16) |
| 31 — Publishing & Crate Split | jet/sqlite/mcp as standalone crates behind the composite, publish-ready vocabulary, Semver/MSRV/changelog policy |
| 32 — Schema Writing | persisted field properties, index creation, relationship/foreign-key creation |
| 33 — Journal Capability Gating | journaled batches gate on the declared atomic_batch capability |
| 34 — Cross-Cutting Review | storage/drivers, core, UI and public-API reviews with in-phase fixes |
| 35 — Documentation Sweep | entry-point docs, ARCHITECTURE stale sections, FORMAT-JET/TESTING, matrix re-verification |
| 36 — Driver Edge Suites | CSV/detecting/MCP coverage, driver inventory in the snapshot, CSV type inference, tri-state Boolean NULL decision |
| 37 — Release Readiness | self-created fixtures replace Northwind, fixture rebuild tooling, licenses/attribution, history hygiene |
| 38 — UI Restyle | icon glyph port, backstage restyle, native dialogs behind the seam, window chrome polish |
| 39 — Correctness Fences | named date pictures, SQL-dialect fence, QBE criteria fence, cache load errors surfaced |
| 40 — Datasheet UX | keyboard record navigation, horizontal scroll + freeze columns, row deletion, in-place cell editing |
| 41 — GUI Parity | relationship mapper affordances, expression window, VBA analysis viewer, report grouping picker, ribbon truth pass |
| 42 — Core Correctness | SQLite affinity edge cases, capability-gated design edits, by-name QBE projection |
| 43 — Coverage & CI Pinning | coverage gap audit, cargo-llvm-cov pinned in the CI coverage job |
| 44 — UI Layout & Affordance Audit | content-sized ribbon groups, panel-geometry pins, Close Database, German label semantics, datasheet sort/filter with the core view state, the layout-rect seam |
| 45 — Walkthrough Fixes | column filter dialog replaces the in-menu editor (menus cannot host text editing), record-navigation arrow order |
| 46 — Form Runtime Layout | the runtime renders the designed layout: the shared designer canvas, controls at their stored rects and sizes |
| 47 — Walkthrough Fixes II | activating an object surfaces its contextual ribbon tab (backstage and same-kind switches never yank) |
| 48 — Walkthrough Fixes III | record counter reads its cursor, datasheet trailing panels stay above the status bar, filter-dialog criteria syntax |
| 49 — Page-0 Tail & Access Compatibility | the writer emits and maintains the page-0 tail; DataCraft-created files open in real Access; the recovery example re-encodes engine-refused files |
| 50 — CI macOS Re-Admission | macOS back in the test and oracle matrices; README/AGENTS/TESTING aligned |
| 51 — Changelog Cadence | per-phase changelog maintenance with coarse entries and the Unreleased catch-up |
| 52 — CI Ubuntu Diagnosis | the ld SIGBUS root-caused to disk exhaustion on the migrated runner image; the headroom step keeps the job green |
| 53 — Access Co-existence | a sibling Access lock file opens the database read-only with the localized notice; DataCraft never creates or deletes lock files |
| 54 — Next-Version Note | the unreleased set names its target version at every phase close |
| 55 — Docs Truth Pass | coverage-gate wording, the save-as repair boundary, the headless-only journal batch, the German step titles |
| 56 — Release Readiness | publish metadata, workspace dependency versions and the lexer's last `expect` — the crates publish cleanly |
| 57 — Report Grouping Bookkeeping | the M48 grouping picker reconciled (delivered in 41.4) |
| 58 — Import File | external CSV files import as tables of the open Jet4/SQLite database over one bus chain (preview, inferred kinds, capability-gated) |
| 59 — CI Hardening | dependency-boundary guard, rustdoc `-D warnings` and the CLI smoke join the gates |
| 60 — Small Closes | the expression window's row context; the oracle skip is visible as `ignored` |
| 61 — Fixture Generators | deterministic canonical-database generators beside the pinned fixtures |
| 62 — Failure Codes | every dispatch failure carries a stable machine-readable code; the UI localizes known codes |
| 63 — Designer Control Content | the selected control's content property in both designers over one bus command |
| 64 — Form Runtime Completion | Access-verified runtime: per-record editing with Esc semantics, zero-length strings, two-state checkboxes, combo row sources, button actions, form-scoped filters |
| 65 — Server-Source Readiness | `SourceSpec {Path, Uri}` with `file://` resolution and the precise no-server-driver boundary across all four clients |
| 66 — Release Notes from the Changelog | the draft-release step composes its notes from the changelog's dated section |
| 67 — Release Draft Fix | the publish job checks out before downloading the artifact (v0.1.1 live finding) |
| 68 — Shell Completion | Ctrl+Z/Ctrl+Y, complete tooltip registry, notice/error history, shortcuts page, busy overlay, window-chrome polish |
| 69 — UI Follow-Ups | MSys relationship filter, toggle open-state, lifecycle navigation, help glyph, filter chip, header state, centered tool windows |
| 70 — Filter & Notice Fixes | wildcard patterns as an implicit Like for text filters; notice history follows a live language switch; tool-window contrast |
| 71 — Sidecar Views | `ViewDef` in the sidecar, nav-pane Views group, native SQLite views, SELECT-only validation |
| 72 — Object Renaming | rename command and rules, Jet/ACE and SQLite rename, nav-pane context menu/F2, reference follow-through |
| 73 — SQLite Honesty | native views read-only, index/trigger inventory, file facts plus `quick_check`, busy timeout, WAL, `WITHOUT ROWID`/`STRICT` |
| 74 — Native Access Objects | read-only `MSysObjects` inventory for forms/reports; the M89 feasibility verdict is a documented stop |
| 75 — Shell Lifecycle Polish | the empty shell lands on the backstage; the two-step new-database flow; the Jet4/SQLite format choice |
| 76 — Crate Split | `datacraft-types`, `-expr` and `-query` extracted; the `sql-engine` feature moves behind the query crate |
| 77 — Import Feasibility | jetdb evaluated against the fixture and the SaveAsText exports; Route B decided and the control/property subset frozen |
| 78 — Access Migration Tool | `datacraft-import` reads native Jet4/ACE form/report designs without Access and merges the supported subset into the `.datacraft` sidecar |
| 79 — Documentation Split | README keeps the overview; FEATURES, COMPATIBILITY, CONTRIBUTING and the roadmap prose move to their own documents (M96) |
| 80 — Write & Import Hardening | atomic file write (flush/staging/rename), CSV encoding and delimiter detection through one shared core path, the dialog queue rework planned |
| 81 — Dialog Seam | queued `DialogRequest`/`DialogAnswer` model: parked intents, one pending request, per-frame answer poll, scripted host for tests (M97) |
| 82 — WSL Gate | `scripts/unix-gate.sh` with a WSL-native target dir and auto-clean; the unix-only code paths verified before the push |
| 83–84 — Disk Hygiene | `scripts/clean-targets.ps1` (report/apply) with the keep-only-the-last-build policy, depth-2 cargo targets and the node_modules/.venv classes |
| 85 — Pending-Edit Batch | per-tab edit buffer over the journal commands: staged markers, Ctrl+S apply, Escape discard, capability gating (H61) |
| 86 — Datasheet Selection | anchor-rectangle selection, clipboard TSV copy/paste, one-value fill, Delete-to-NULL and the cell value viewer (M101/M102) |
| 87 — References & Filter Builder | FK follow/reverse counts and back-forward history (M103); the AND/OR filter builder with ordered sort columns (M104) |
| 88 — Ribbon & Tabs | group-overflow layout with identical dispatch (M98), tab-strip scrolling, close-to-side commands, glyph coverage guard (L45/L49/T11) |
| 89 — Decision Records | task panes, macOS menu bar and low-power mode decisions; the human's design review protocol (M100/L46/L50/L47) |
| 90 — Publishing Polish | per-crate READMEs for the published crates (L44); the oracle job's bounded apt retry (L40) |
| 91 — Walkthrough Fixes | version display, SQL window height, Import File honesty, status truncation, sort semantics, nav-pane and tool-window polish (M109–M124, L52–L63) |
| 92 — Shell Completion | platform shortcuts (M99), the docked task-pane host with the SQL window as pilot (M108), nav-pane search/multi-select/groups (L48), low-power mode (L51) |
| 93 — Pane Host Rollout | the Relationships mapper and Expression window dock through the pane host; Object Details gains its Type column (M125/L64) |
| 94 — i18n Guard | the paint-site `t()`-bypass scan over the UI crate, wired into CI (T12) |
| 95 — Health & Compact | pre-open health facts and the verified fresh-file compact with the atomic swap (M126) |
| 96 — Excel Read | `datacraft-xlsx` reads `.xlsx`/`.xlsm`/`.xls`/`.xlsb` as sheets/tables, typed cells, read-only (M127) |
| 97 — PDF Export | report print preview rendered to a deterministic PDF behind the optional `pdf-export` feature (M128) |
| 98 — Native SQL | read-only native SQL on SQLite with the full dialect, `EXPLAIN QUERY PLAN` and the dialect-named window (M129) |
| 99 — Table Export | `ExportTable` to CSV and the JSON schema+rows document (M130) |
| 100 — Linked Tables | Jet/ACE link records (`Type` 4/6) as a redacted read-only inventory (M131) |
| 101 — Datasheet Completeness | filter-by-value, find/replace, column order, Null marker and windowed reads (M132) |
| 102 — Designer Parity | control property sheet, resize handles, z-order/tab order and drag-drop binding (M133) |
| 103 — Readiness & Benchmarks | `AnalyzeApp` migration readiness, the DAO benchmark harness and record (M134) |
| 104 — Write Parity | scale-aware decimal display (M135) and Jet orphan-write enforcement (M137) |
| 105 — Display Uniformity | report preview, group keys and FK-follow labels through the shared display value (M138) |
| 106 — Physical Index B-Trees | index page decode, creation, incremental maintenance, drops and the oracle acceptance (M139) |
| 107 — Cascade Writes | `MSysRelationships` cascade flags on delete/update, SQLite `ON DELETE/UPDATE CASCADE` parity (M136) |
| 108 — SQLite Write Parity | native `ALTER TABLE` ADD/RENAME, index create/drop, `atomic_batch` over one transaction and honest capability flags |
| 109 — Cross-Format Conversion | `ConvertDatabase` Jet4/ACE ↔ SQLite with verified targets and the sidecar following the name; SQLite templates |
| 110 — Spreadsheet Export | xlsx via `rust_xlsxwriter` and .ods via `spreadsheet-ods`, deterministic bytes behind optional features |
| 111 - PostgreSQL Read-Only | **deferred indefinitely** (2026-12-06, M167): the first server driver is not scheduled; the phase-65 `SourceSpec` seam stays; credentials never persisted when it resumes (ADR-7) |
| 112 — Salvage | path-based page scan and verified rescue file for damaged Jet4/ACE databases, source untouched |
| 113 — Multilevel Index Split | the interior split generalizes to any depth; deep-shape contracts and the 100k compact acceptance |
| 114 — Documentation Truth Pass | FORMAT-JET index-writer/leaf-policy record, BENCHMARKS consolidation, ARCHITECTURE/ROADMAP mapping, README/COMPATIBILITY anchors, gates and publishing docs (M141/M142) |
| 115 — User Handbook Foundation | the English handbook skeleton and concept; the German concept edition as DOCX/PDF with the checksummed package (M143) |
| 116 — Coverage Gate Re-Green | SQLite/Jet/port/form/view/remainder coverage back over 95 % on the binding ubuntu gate (H63) |
| 117 — Index Book Correction | `remove_child_up` patches separators above the first level; the deep-tree delete pin, oracle cross-check and 100k compact re-measure (H64) |
| 118 — Release 0.2.3 Preparation | the publish preflight (`cargo package --list` over the eleven released crates), release docs and the hand-off note |
| 119 — Release Automation | `scripts/publish-release.ps1`: guarded, resumable ordered publish with rate-limit retry, tag/draft trigger and the `-Plan` mode |
| 120 — CI Concurrency | one live `ci.yml` run per ref; superseded runs cancel in progress |
| 121 — Push Discipline | the pre-push hook refuses a push while the branch's CI run is in flight (`DATACRAFT_PUSH_FORCE` bypass, tags never blocked) |
| 122 — Release Gate Fixes | the release-run list reads element-wise (M149); the sidecar prunes filters of removed forms (M144) |
| 123 — Packaging Artifacts | the Linux AppImage with desktop entry and smoke (M145) and the Windows per-user Inno installer (M146) |
| 124 — Handbook Basics & Leftovers | install/concepts/glossary pages (M143), `RunSql` without sql-engine answers `Unsupported` (L70), the unsigned-artifacts note (M148) |
| 125 — User Handbook Completion | the how-tos, limit pages, tutorials, explanations and the generated reference pages behind the CI drift check; package rebuild (M143) |
| 126 — Gate Headroom | the local coverage runner with the response-file lcov export (L71); the three 499-line files split (L30) |
| 127 — UI Parity Leftovers | the audit scope decision and banner; F11/Ctrl+N/Ctrl+O chords; header double-click rename, Click-to-Add column, First/Last record buttons (L69) |
| 128 — Relationship Canvas | the schema diagram: fields, key markers, crow's-foot cardinality, zoom/pan, persisted layout and editing through the existing commands (L65) |
| 129 — Surface Fixes | the header sort cycle as one `SetTableSort` per click (M150); the Browse filter lists Excel workbooks (L72) |
| 130 — Table Design Parity | the field-kind picker and the editable property sheet/index state over one `SetFieldProperties` per edit (M151) |
| 131 — Handbook Screenshots | the feature-gated capture seam, eleven sample scenes embedded in handbook and README, the update workflow with tolerance calibration |
| 132 — Change-class CI Scoping | the change-class selector, the Markdown link/anchor/image checker and the `ci.yml` job gating with the docs-check job |
| 133 — Handbook Typography | the handbook build pipeline split with cover/TOC/chapters, callout boxes, figures and the strict build gate |
| 134 — AccessKit Labels & 0.2.4 Prep | named designer/QBE inputs for AccessKit, the build-asserted handbook footer, the 0.2.4 release preparation |
| 135 — UI Clarity | the command-to-surface matrix over the Home tab groups (Sort & Filter, Find, Records, Clipboard), the External Data Export group and the ribbon naming pass (M155) |
| 136 — Repo Hygiene | NUL-byte escapes, restored checkpoint chronology, the LESSONS session-entry scope and the file-size gate decision record |
| 137 — Core & StoragePort Consolidation | the StoragePort sub-trait split with the Command/Event grouping decision (M160); the core root modules grouped (L78) |
| 138 — UI Architecture & Coverage | non-rendering logic moved to core, `App` decomposed into five sub-states (M159), the UI root re-grouped, semantic snapshots widened |
| 139 — Index-Accelerated Queries | the index-lookup seam on the port with equality/range readers, native-exec and datasheet wiring, sort-based bulk index build in compact |
| 140 — 1M Compact | usage-map windowing for large tables, the 1M-row compact acceptance and the record-image compact mode behind the ADR addendum |
| 141 — Home Clipboard Group | the app-owned display-body TSV build shared by datasheet and ribbon; Copy/Paste with availability gating (M155) |
| 142 — Signing Decision & macOS Bundle | the final signing/cost record; the macOS `.app`/`.dmg` bundle; packaging docs, checksums and release verification (M147/M148) |
| 143 — App State Without Deref | the five direct sub-state fields replace the `Deref` transition shims; split borrows proven (M163) |
| 144 — Index Descent & Probe Joins | the engine's short interior entry form decoded and descended; equality joins probe through the index instead of materializing both sides (M164/M175) |
| 145 — Usage-Map Window | start-page shifting past one map page, the >29k-page acceptance, the late usage-page fix and the 2.6M-row engine acceptance (M165/H66) |
| 146 — Method Checkpoint | the overdue PLAYBOOK §8 checkpoint for phases 134–138 recorded; the L30 band reviewed and follow-ups filed (L82) |
| 147 — Core Module Consolidation | the remaining flat core roots grouped with preserved re-exports; non-rendering UI helpers moved into covered core (L83) |
| 148 — Bounded Build Artifacts | line-tables-only test profile, stripped dependency PDBs, the daily cleanup task and its measurement record (M166/L84) |
| 149 — Jet Index Correctness | duplicate keys across leaf boundaries, composite leading-column prefix matching, NULL-leading pages and multi-index row updates (H67–H70) |
| 150 — Relational Brief Gaps | the table-level primary-key model (H71), query record sources for forms/reports (M177), the QBE-to-SQL view (M179), the print seam and `PrintReport` (M178), the expenses template (L88) |
| 151 — Jet Lookup Robustness | open range bounds answer `Ok`, ASCII-safe WHERE detection, corruption propagation instead of scan fallbacks, binary-search descent (M168–M170/L86) |
| 152 — Jet Read Performance | the ephemeral cache ADR (M176), the bounded on-demand PageStore (M173) and usage-map-guided row windowing (M174) |
| 153 — Jet Write Performance & Crash Safety | the dirty-page commit journal with restore-at-open (M171) and once-built key sets lifting batch throughput (M172) |
| 154 — Join Performance | probe-driven equality joins and range pushdown in the shadow SQL path; the join operands grouped into one spec struct (M175/L85) |
| 155 — Usability Rulebook | `docs/UI-GUIDELINES.md` with its 36 rules and traceability matrix, the two-axis review protocol, the desk pass and its filed gap items (M180) |
| 156 — UI Safety & Keyboard Follow-Through | the close guard over staged edits (M181), Shift+F10/Menu-key context menus (M182), the query-result empty state (L91) |
| 157 — Input Bounds & Correctness Close-Out | the keyless batch guard (M187), the CSV/XLSX source budget (L94), this §13 backfill with the phase-gate row rule (L93) |

The mapping is part of every phase gate: the documentation step appends
the phase's row here, so the table never falls behind the delivered
phases again (L93, 2026-12-17 — the same operational fix the phase-155
checkpoint recorded for the §8 checkpoint).

## 14. Compatibility scope & VBA — decision record

**Decision record (ADR-2, 2026-10-31):** compatibility is bought ring by ring —
expression service → query engine → macros → forms runtime — and DataCraft
implements **no VBA interpreter or runtime**. VBA is extracted, displayed and
statically analyzed only; byte-compatible VBA execution is out of scope with a
defined re-evaluation gate. Ring model, rationale and gate: `docs/ROADMAP.md`
§2–§5.

**Implemented scope (Phase 17, 2026-11-01):** the in-scope part of ADR-2 is
delivered — `MSysAccessStorage` is decoded into the ACE application tree,
named macros become a read-only inventory (name + coarse readable arguments),
the VBA project is extracted per `[MS-OVBA]` (`dir` records, compressed module
streams, project code page) with a read-only viewer, and `AnalyzeVba` returns
the call graph, embedded SQL literals, table/query references and unused
modules over the bus/MCP. Deliberately absent: macro/VBA execution, the
`_VBA_PROJECT` p-code cache, and Jet 3 project extraction
(`MSysAccessObjects` chunking — BACKLOG remainder).

**Decision record (ADR-3, 2026-10-31):** no own scripting language. Automation
is command-bus-first (headless JSON-RPC/MCP + CLI); an embedded *existing*
sandboxed language behind a reserved, unimplemented `ScriptEngine` trait is a
post-Ring-4 decision — never a custom DSL (`docs/ROADMAP.md` §4).

## 15. Localization, settings & look — decision record

**Upstream model reference (2026-11-01):** the WordCraft citations in this
section and in the backlog point at `storytold/wordcraft` @ `fd7f662`; the
named paths, colours, type rungs and mechanics were verified against that
revision.

**Decision record (ADR-4, 2026-11-01): UI localization lives entirely in the
UI layer.** UI settings — the display language first among them — never write
into other areas of the app: `datacraft-core`, the `.datacraft` sidecar and
the wire stay free of language state. Core remains locale-neutral and
English; snapshots and events are byte-identical regardless of the UI
language, so MCP/CLI agents see one stable contract. The translation layer
follows the WordCraft (`crates/ui-egui/src/i18n.rs`) pattern: `t()`/`tr()`
with the English source string as the lookup key, an embedded German catalog,
and a graceful fallback — a missing translation renders the English source.
Language selection: setting `"auto"` (default) → system detection via
`sys-locale` (`de*` → German, anything else → English), overridable by the
`DATACRAFT_LANGUAGE` environment variable. V1 scope is the UI surface
(ribbon, nav pane, views, status bar, toasts). `Event::Failed` carries a
stable machine-readable `code` (step 62.1, item I6) alongside the English
`reason`: the wire text stays English (agents key on the code), and the
UI localizes known codes while unknown reasons render English unchanged.

**Decision record (ADR-5, 2026-11-01): app settings live in a UI-owned
`ui.json`, strictly separate from the sidecar.** The `.datacraft` sidecar is
per-database design data (ADR-1) and must not absorb app preferences. The
settings file sits at `<platform config dir>/datacraft/ui.json` (serde JSON,
config dir resolved without a new dependency), stores language, appearance and
window geometry, and treats unknown values as defaults
instead of failing. Precedence: explicit setting > `DATACRAFT_LANGUAGE` >
system detection > auto. Writes are atomic — a sibling temporary file renamed
over the target, so an interrupted save can never truncate the file. The
stored geometry is the inner size plus the outer position and the maximized
state; a saved position that lands off-screen is rescued onto the visible
monitor on the first frame (step 22.2, U13). The language and appearance
switchers live on the backstage Info page (U7, phase 21), whereas the model
keeps the language under File ▸ Options ▸ Interface language.

**Decision record (ADR-6, 2026-11-01): the look rebase adopts the WordCraft
neutral system; the accent family stays DataCraft teal.** Neutral tokens,
geometry (corner radii 8/6/4, 1 px strokes, spacing) and typography (Inter
families, type rungs Chrome 12.5 / Control 11.5 / Caption 11.0 px) come from
the WordCraft `ui-egui` theme as the optical model. **No accent colour is
copied from the model** — its blue is explicitly rejected; every
accent-adjacent token (accent, accent_text, checked/selection, hover wash,
on_accent, and the dark-mode pendants) derives from the brand teal
`#0F8B7E`. Dark mode ships as `Appearance { Light, Dark, System }` (default
System) with WCAG contrast tests against the teal variants. Fonts are openly
licensed (OFL) and attributed. Verified @ `fd7f662`: the model keeps its
palette in a `Tokens` struct with `light()`/`dark()`, and its accent is
`#3B5BDB` (`accent_text` `#2B47B5`; dark `#7A93F0`/`#9CB0F5`) — the blue this
rule rejects. Its token set is larger (`tab_strip`, `status_bar`,
`input_border`, `nav`); DataCraft requires the neutral and accent-adjacent
tokens named above and adds a slot only when a region needs it. Typography:
the model registers Inter Regular/Medium/SemiBold, JetBrains Mono for
monospace and Source Sans 3 as a fallback behind Inter; DataCraft keeps
Inter + JetBrains Mono and lets egui's faces be the fallback. Both palettes
are installed into the light and dark styles, and the tokens are picked
per frame from `visuals.dark_mode`; on Linux, where `system_theme` is `None`,
the model polls the XDG desktop portal every 4 s.

**Implemented scope (Phase 18, 2026-11-01):** the UI surface is localized —
`crates/datacraft-ui/src/i18n.rs` provides `t()`/`tr()`/`plural()` over the
embedded German catalog, split into `i18n/de/ui_chrome.rs` and
`i18n/de/views.rs` to stay below the file-size gate. Every paint-code
literal and every data-dependent label (field kinds from
`FieldSnapshot.kind`, cell text from `FieldValue`, the status line from
snapshot counts) renders through it, while `inspect()` JSON stays
byte-identical in every language (wire-stability test). Parity tests scan
the UI sources in both directions — no untranslated key, no orphaned catalog
entry — and enforce identical placeholder sets; layout tests measure the
German strings against the ribbon and status-bar budgets with egui's real
font metrics. `sys-locale` (already in the dependency tree transitively) is
now a direct UI-only dependency. Deliberately absent at the time: the language switcher
and the `ui.json` settings store (Phase 19); `Event::Failed.reason`
localization followed with the failure codes (item I6, phase 62).

**Implemented scope (Phase 19, 2026-11-01):** the UI-owned settings store
lands in `crates/datacraft-ui/src/settings.rs`:
`<config>/datacraft/ui.json` (`%APPDATA%`, `$XDG_CONFIG_HOME`/`~/.config`,
`~/Library/Application Support`; resolved without a new dependency), parsed
per field so unknown or corrupt values fall back to defaults instead of
failing. It stores the language choice (`auto`/`de`/`en`) and the inner
window size; the File-tab switcher (Auto/Deutsch/English) applies live and
saves immediately, geometry is captured per frame and saved on exit.
Language resolution is an explicit startup step (setting >
`DATACRAFT_LANGUAGE` > detection) — `t()` renders English until it runs,
which keeps headless tests independent of the host locale. The sidecar,
core and wire remain untouched by the settings path. Two deltas from the
model are recorded rather than hidden: the write is a plain write (the model
writes a temporary file and renames it) and the stored geometry is the inner
size only (the model keeps position and maximized state and rescues
off-screen windows) — both under BACKLOG U13. The switcher sits in the File
ribbon group because no Options dialog exists yet; it moves into the
backstage with U7, while the model keeps it under
File ▸ Options ▸ Interface language.

**Implemented scope (Phase 20, 2026-11-01):** the look rebase is implemented
per ADR-6. `crates/datacraft-ui/src/theme.rs` holds `Tokens` with
`light()`/`dark()` and the `Geometry` rungs; `apply` installs both palettes
into the light and dark styles, and `tokens(visuals)` selects the set per
frame. All paint sites — ribbon, navigation pane, tab strip, status bar,
workspace canvas and windows — read tokens; `accent_fill` is the
contrast-checked variant for text-bearing accent surfaces (datasheet header).
WCAG contrast tests cover both palettes. `theme/fonts.rs` embeds Inter
Regular/Medium/SemiBold and JetBrains Mono (SIL OFL 1.1, unmodified,
attributed under `assets/fonts/`), registers the named families
`medium`/`semibold` and installs the type scale; the German layout budgets
are measured against the shipped fonts. `icons/` is one name-keyed painter
dispatcher (section painters `file`, `data`, `objects`) covering every ribbon
action id and `ObjectKind` slug; ribbon buttons, navigation rows and document
tabs paint them, and the AccessKit labels stay intact. `appearance.rs` owns
`Appearance { Light, Dark, System }`, persists it in `ui.json` and applies it
as the egui theme preference; on Linux a `gdbus` portal poll (4 s, tested
parser) makes System follow the OS live. Phase-gate screenshots
(before/after light, after dark) live in `docs/phase-20/`. One defect found
by the gate was fixed inline: the empty workspace now paints the canvas token
instead of showing the window clear colour (BACKLOG F3).

## 16. Driver model & engine packaging — decision record

**Decision record (ADR-7, 2026-11-02): data sources are pluggable drivers that
report their capabilities; the engine layer is the product, the clients are
applications.** Approved with the Phase 30 plan release.

**Decision:**

1. **One driver interface.** Every data source implements the core-owned
   `StoragePort` trait. There is no second, format-specific seam: Jet3/Jet4/ACE,
   SQLite and future sources differ only in their driver implementation and
   their reported capabilities.
2. **Declarative capabilities.** Every driver reports a stable `DriverId` and a
   `DriverCapabilities` value per *opened session* — capabilities depend on
   runtime state (a read-only file disables the write capabilities; an
   Office-encrypted ACE file opens read-only). The vocabulary covers the port
   surface (`read_tables`, `write_rows`, `create_table`, `drop_table`,
   `create_database`, `alter_table`, `rename_table`, `atomic_batch`,
   `passwords`, `autonumber`, plus `Support { No, ReadOnly, Yes }` for
   `compact`, `native_sql`, `relationships`, `native_queries`, `macros` and
   `vba`) and reserves `triggers`/`stored_procedures` (all current
   drivers report `No`). Growing the vocabulary is an additive, versioned
   change. A capability reported `No` is a contract: the matching port call
   answers a precise `Unsupported`.
3. **Registry instead of dispatch.** Format detection is an ordered registry of
   drivers with a `sniff(path, header) -> bool` probe; the composite answering
   port stays the composition-root default. Adding a driver must not require
   edits in core, the UI or the wire vocabulary.
4. **Engine as product, apps as consumers.** `datacraft-core` (command bus,
   port trait, state, snapshots, JSON-RPC transport) is the standalone headless
   engine. The GUI (`datacraft`), `datacraft-cli` and `datacraft-mcp` are
   applications that compose the engine with a driver set at their composition
   roots. Out-of-tree driver crates depend only on `datacraft-core`;
   `datacraft-jet` keeps the clean-room Jet/ACE implementation and its
   oracle. The target packaging (driver-per-crate split, standalone
   `datacraft-mcp` binary crate, Semver/MSRV policy) was decided here and
   realized in Phase 31 (steps 31.2–31.4, BACKLOG M19); it does not change
   this decision. The binding publishing policy is
   [`docs/PUBLISHING.md`](PUBLISHING.md).
5. **UI affordances are core-computed.** Core derives, per open source, an
   availability map (enabled + disabled reason) for command affordances into
   the snapshot; the UI only renders disabled controls with localized reasons
   (`t()`). UI code never matches on formats and never duplicates capability
   logic. Defense in depth: the dispatch consults the capabilities and answers
   the same `Unsupported` events if a stale client still dispatches.
6. **Publish-ready vocabulary (addendum, 2026-11-03, M22).** (a) `driver_id`
   and `capabilities` are **required** trait methods — the former optimistic
   `DriverCapabilities::full()` fallback made a forgetful driver lie about its
   surface at runtime; now the compiler asks for the declaration (rejected:
   a conservative runtime default that silently answers `Unsupported`
   everywhere — a compile error is honest and cheaper to diagnose).
   `DriverCapabilities::none()` is the conservative constructor a minimal
   driver starts from; `full()` stays the optimistic reference set for tests
   and the mock. (b) The wire-facing vocabulary `Support`, `PortError` and
   `Command` is `#[non_exhaustive]` — adding a variant is not a breaking
   change for out-of-tree drivers and clients; they match with wildcard arms.
   (c) `DriverCapabilities` deliberately keeps public, constructible fields
   (a `#[non_exhaustive]` struct would block field *reads* and break every
   out-of-tree driver, contradicting the csv-drives-unchanged proof);
   field additions are shielded by the `none()`/`full()` constructors and the
   Semver policy that both constructors carry a value for every new field
   (formalized in step 31.4).
7. **Capability sub-traits (addendum, 2026-12-06, M160).** The single
   42-method `StoragePort` trait is split into cohesive sub-traits —
   `DriverPort` (identity, capabilities, session lifecycle), `CatalogPort`
   (tables, views, indexes, triggers, native objects, links, relationships,
   queries, macros, VBA, source facts), `RowReadPort` (windowed rows and
   counts), `RowWritePort` (insert/restore/update/delete and batches),
   `SchemaPort` (table/view/relationship DDL) and `MaintenancePort`
   (create/save-as/password/compact/salvage/convert), plus `NativeSqlPort` —
   with `StoragePort` as the object-safe supertrait composition and a
   blanket implementation. Every driver implements only the surfaces it
   declares; the default `Unsupported` bodies stay exactly where they were,
   so `DriverCapabilities` honesty, the dispatch gates and the wire
   vocabulary do not change. A new driver (phase 111's server driver) then
   inherits a catalog/read base instead of the whole write/maintenance
   surface. The wire enums `Command` and `Event` stay flat: their JSON-RPC
   shape is the public contract, and nesting them would be a breaking rename
   for clients without a behavioural gain — the grouping decision (L78)
   applies to core-internal modules, not to the wire vocabulary.

**Consequences:** the snapshot gains additive `driver`/`capabilities` fields
(wire-compatible); batch atomicity becomes a declared property — the SQLite
default loop is visible instead of silent; `DatabaseFormat` grows one variant
per driver family (CSV in phase 30, Excel in phase 96); server-hosted sources
(`postgres://…`) are a documented future path that requires a `SourceSpec`
extension of the open commands — phase 111 is the first planned step there and
is out of scope for this record.

**Alternatives considered:** (a) runtime `Unsupported` only, no declarative
model — rejected: agents and the UI cannot adapt, and silently non-atomic
batches stay invisible; (b) an out-of-process plugin protocol — rejected for
now: it adds ABI/IPC surface against the no-async, pure-Rust constraints;
in-process out-of-tree crates give the same extension point without it.

## 17. Form runtime data entry & button actions — decision record

**Decision record (ADR-8, 2026-11-09, human-approved): the form runtime
follows Microsoft Access's bound-control semantics wherever the command
bus can express them; divergences are deliberate and named.** The decisions
were verified against the Microsoft Access documentation (links below) before
the Phase 64 release; the Phase 64 steps implement exactly this record.

**Decisions:**

1. **Record-level commit.** Typing edits a per-record buffer; exactly one
   `UpdateRow` is dispatched when the record is left (navigation, tab close,
   database close). `Esc` once reverts the current control, `Esc` twice
   reverts the whole record. Access updates a control on lost focus/Enter/Tab
   but saves the record when focus leaves the record; the buffer reproduces
   that two-level model. Per-field immediate writes are rejected — they would
   make the second `Esc` impossible and persist half-edited records.
2. **Empty input and zero-length strings.** An empty entry is `Null`; when
   `Required = Yes` **and** `AllowZeroLength = Yes`, an empty entry and the
   literal `""` both store a zero-length string. This mirrors Access's
   `AllowZeroLength`/`Required` table; fields that allow neither reject the
   entry precisely.
3. **Checkboxes are two-state on Boolean fields.** `Null` displays as No and
   a click toggles Yes/No — Access's default `TripleState = False`. A true
   third state requires a nullable Number field in Access; DataCraft's checkbox
   binds only to Boolean, so tri-state is out of scope (a future Number-field
   binding could add it).
4. **Combo boxes use the Access `Row Source Type = Table/Query` model in its
   single-column form.** The row source is a table or saved query plus a
   display field; the list shows **every row in source order, including
   duplicates** (Access sources are not implicitly `DISTINCT`). Free entry is
   allowed (`LimitToList = No`): the typed value is stored in the bound field,
   not in the row source. A bound combo may have an empty row source (empty
   list, free entry). The displayed value is the stored value — the
   single-visible-column case of `BoundColumn = 1`; multi-column combos,
   `BoundColumn` and `ColumnWidths` are out of scope.
5. **Button actions are a fixed bus vocabulary, not a macro engine.** The
   actions — open form, open report, run saved query, apply form filter — map
   onto Access's `OpenForm`/`OpenReport`/`OpenQuery` macro actions and the
   command-button wizard's tasks. A button without an action stays **enabled**
   (Access documents no auto-disable); a click answers precisely in the status
   bar. Deleting a target leaves the reference in place and a later click
   fails precisely — Access's Name AutoCorrect explicitly does not repair
   deleted objects. Macros and VBA remain out of scope (ADR-2).
6. **Filters belong to the form.** `ApplyFilter` sets the object's own `Filter`
   property; form filters and datasheet filters are independent. DataCraft
   stores a form-scoped WHERE predicate in core session state, validates its
   syntax when set and evaluates it per row through the expression service.
   It never writes into the datasheet's table view state (`SetTableFilter`).

**Consequences:** the sidecar gains additive fields for the button action and
the combo row source/display field (serde defaults keep existing sidecars
loadable); the command vocabulary gains one control-data command and one
form-filter command; `row_edit` gains a field-aware parse path so the
`Required`/`AllowZeroLength` rule is shared by the datasheet and the form
runtime; no reference cleanup runs on object deletion.

**Alternatives considered:** per-field immediate writes (rejected — breaks
Access's record-level `Esc`); always-`Null` empty entries (rejected — loses
Access's explicit zero-length distinction); driver-dependent checkbox
tri-state (rejected — Access Yes/No fields are never `Null`); implicit
`DISTINCT` combo lists (rejected — Access shows the source rows as they are);
a required combo row source (rejected — Access allows an empty source);
a shared table filter (rejected — Access separates form and datasheet
filters); disabled empty buttons (rejected — Access never disables them);
reference cleanup on delete (rejected — Access leaves the broken reference).

**Access sources (verified 2026-11-09):** [Ways to add, edit, and delete
records](https://support.microsoft.com/en-us/access/ways-to-add-edit-and-delete-records) ·
[TextBox.BeforeUpdate](https://learn.microsoft.com/en-us/office/vba/api/access.textbox.beforeupdate-event) ·
[Control.OldValue](https://learn.microsoft.com/en-us/office/vba/api/access.control.oldvalue) ·
[AllowZeroLength](https://learn.microsoft.com/en-us/office/vba/access/concepts/miscellaneous/allowzerolength-property) ·
[CheckBox.TripleState](https://learn.microsoft.com/en-us/office/vba/api/access.checkbox.triplestate) ·
[ComboBox.LimitToList](https://learn.microsoft.com/en-us/office/vba/api/access.combobox.limittolist) ·
[ComboBox.BoundColumn](https://learn.microsoft.com/en-us/office/vba/api/access.combobox.boundcolumn) ·
[ApplyFilter](https://support.microsoft.com/en-us/office/applyfilter-macro-action-10ffd4b3-a5c5-4f49-aa44-d2d4550095d1) ·
[Form.Filter](https://support.microsoft.com/en-us/access/filter-property) ·
[CommandButton.OnClick](https://learn.microsoft.com/en-us/office/vba/api/access.commandbutton.onclick) ·
[Name AutoCorrect](https://support.microsoft.com/en-us/access/set-name-autocorrect-options).

## 18. Access form/report migration — decision record

**Decision record (ADR-9, 2026-11-14, human-approved): Route B — an
optional, separate migration tool links `jetdb` 0.4 to read native
form/report designs and maps the supported subset into sidecar designs.**

**Context.** Native Access form/report definitions have no official
Microsoft specification. The M89 feasibility study (2026-11-12) stopped at
the property-id table; the 2026-11-14 research found `jetdb` (pure Rust,
MIT OR Apache-2.0), which reads Jet4/ACE designs without Access and
publishes the id/control tables it derived against SaveAsText. Step 77.1
verified it against our committed fixture: the object/control inventory
matches exactly, 61 of 75 compared control properties match exactly, the
14 omissions are all reconstructible Access defaults (Left/Top 0, TextBox
Width 1440), and the form-level Width/Caption/RecordSource and section
heights match (`docs/FORMAT-JET.md`, "M88 feasibility").

**Decision.** The migration path is a separate tool crate
(`datacraft-import`) that depends on `jetdb` 0.4 (pinned) and on the core
sidecar vocabulary. It is not part of the UI/CLI/MCP composition; its
third-party knowledge is declared in `THIRD-PARTY-NOTICES.md` and the
README. The engine stays clean-room: no jetdb code or format knowledge
enters `datacraft-jet`, `datacraft-query`, `datacraft-expr` or
`datacraft-core`.

**Boundaries.**

- Source formats: Jet4/ACE `.mdb`/`.accdb`; Access 97 (Jet3) form/report
  designs are out of scope (jetdb does not read them).
- Supported controls: label, text box, check box, combo box, command
  button, subform. Unsupported controls and properties are reported per
  object, never silently dropped. Events and VBA stay unbound (ADR-2).
- The tool writes or merges the `.datacraft` sidecar only; it never writes
  the database (ADR-1). Rect conversion is twips → points (÷20), the
  Access default table fills omitted properties, and 2-byte values are
  read unsigned.
- Combo row-source/display-field mapping and calculated controls are
  documented limitations of the first cut unless the mapping proves
  simple; they degrade to an explicit unsupported entry, not to a guess.
- The decision does not weaken the engine's clean-room claims; the tool is
  an explicitly declared adapter with its own dependency story.

**Fallback.** Route A — our own decoder from own black-box observation,
with jetdb only as a test-time oracle — is fully specified in
`docs/ROADMAP.md` §20. It becomes the replacement path if the dependency
becomes unacceptable (maintenance, license, security) or if the
clean-room claim must extend to the migration path itself.

## 19. Compact rewrite mode — decision record (ADR-10)

**Decision record (ADR-10, 2026-12-06): compact rewrites rows as value
images through a page-bulk writer and keeps the full read-back compare; it
does not copy raw source pages.**

**Context.** The phase-95 compact reads every table through the domain
port, re-encodes each row and inserts it one row at a time (page search,
page rewrite and usage-map update per row), then reads the whole fresh
file back for an exact compare. After the 139.3 bottom-up index build the
100k cell measured 2 406.89 ms against DAO's 141.26 ms (17x), and the 1M
class refused outright on the usage-map window (item H65: `usage map: map
page 20 is full`). The gap was architectural: per-row page/map work and an
O(n²) index-page packing probe, not the domain-value boundary.

**H65 resolution (step 140.1).** A table's page bitmap grows with its page
count, and several such rows sharing one 4 KB usage page eventually stop
fitting. The writer now relocates a map row onto its own data page owned
by page 0 once its bitmap passes 512 bytes, and patches the owning TDEF
dword (`used_pages` at block offset 47, `free_pages` at 51, an index usage
map at its block's `+34` u24). `start_page` stays 0, so the full page
history survives and drop/scan semantics do not change; the old shared
page keeps its stale row, so every earlier `(page, row)` reference stays
decodable. The first 1M compact completed and the DAO oracle accepted it
(7 TableDefs, `COUNT(*)` = 1 000 000, `idx = 42` = 10 000) and compacted it
again. The ceiling is one page record: ~3.6 KB bitmap ≈ 29k pages ≈ 118 MB
per map, far above the 1M bench table. A larger table would need a
`start_page` window shift (backlog item, not part of this decision).

**M162 decision (step 140.4).** Compact writes *value images* in bulk: the
source row is decoded once into `StorageValue`, encoded once, and pages are
filled in memory and written once (one map update per page); the bottom-up
index builder consumes the returned `(page, slot)` pointers. The 139.3
packing loops were also quadratic — they encoded a probe page for every
appended entry — and now size entries against `entry_capacity()` directly.
Copying live record bytes from source pages (the literal "record image"
variant) is rejected: an unchanged image keeps its 4-byte overflow pointer,
so memo/OLE rows would point into pages the fresh file does not carry, and
a correct byte copy would have to rewrite every overflow chain first. The
measured bottleneck was the per-row page/map work, which the bulk writer
removes without that risk.

**Verification rule.** The default path keeps the independent full
read-back compare of names, field counts, every row value and every
relationship before the atomic swap (73 ms at 100k, inside the target
corridor), so no `--verify` switch is introduced. The domain-level insert
path stays the reference for the writer's own tests; compact does not
weaken the atomic staging/swap or the deterministic-bytes rule (identical
input still produces identical output).

**Evidence (steps 140.2/140.5).** `bench.ps1 cli-compact`, N = 10, same
machine: 10k 64.01 ms (DAO 20.40, 3.1x), 100k 375.90 ms (DAO 141.26,
2.7x), 1M 3 855.85 ms (DAO 1 504.42, 2.6x) — inside the ≤ 3–5x corridor.
`oracle.ps1 open-test` accepts the 100k and 1M outputs and DAO
`CompactDatabase` rewrites both.

**Fallback.** Raw page streaming remains the next lever if an overflow-
heavy workload ever makes the encode cost dominate; it must land with
overflow-chain rewriting and an image-level verification rule, and it
would supersede this decision, not amend it silently.

## 20. Report printing seam - decision record (ADR-11)

**Decision record (ADR-11, 2026-12-07; item M178, phase 150 step 150.5):
the print path is a UI-owned seam over the existing paginated page model,
not a dependency crate and not a platform branch inside the core.**

The brief asks for printable reports; today the only output is the
deterministic PDF export (`ExportReportPdf`). Printing differs from
export in exactly one place: the finished page sequence must reach the
operating system's spooler. Three routes were weighed:

1. **Core-side `PrintPort` trait (rejected).** A trait in `datacraft-core`
   would force every composition root - including the headless CLI and the
   MCP server - to carry a platform implementation, and it would make the
   core depend on spooler semantics. The core stays platform-pure
   (`AGENTS.md` §6, ADR-7).
2. **Dedicated print crate (rejected).** The available crates either render
   their own document model (duplicating the delivered pagination and font
   path) or shell out to the same platform commands. Both add a Medium-gate
   dependency for no behaviour the seam below does not provide.
3. **UI-owned print seam over the existing PDF writer (accepted).** The
   core keeps rendering the paginated `PreviewPage` sequence and writes it
   with the existing deterministic PDF writer to a temporary file.
   `PrintReport` is one bus command: it renders, reports the preview's page
   count and the temporary path as its result, and writes nothing into the
   database or the sidecar. The UI owns a `PrintHost` seam that submits the
   temporary file to the platform spooler through the same request/answer
   queue pattern the native file dialogs use: `Start-Process -Verb Print`
   on Windows, `lp` on macOS and Linux. A composition without a host (the
   default headless MCP/CLI build) answers a precise `Unsupported`; the
   command itself remains executable and returns the same page count and
   path, so GUI, CLI and MCP produce identical state transitions and the
   headless client may print the file itself.

**Rules that follow.** No async runtime and no rendering in paint sites;
the seam runs on the UI thread with `std::process::Command` behind the
existing channel pattern. Cancelling omits the command and writes
nothing. Printer and page-setup dialogs are the platform's own; DataCraft
does not model paper trays. The report preview's page count is the single
number the print action, the PDF export and the preview agree on for the
same report and rows.

**Follow-through (phase 150, step 150.6).** `PrintReport`, the
capability flag, the UI action and the CLI/MCP parity pins implement this
record; `docs/FEATURES.md`, `docs/COMPATIBILITY.md`, the README matrix and
the CHANGELOG gain their rows there.

## 21. Ephemeral cache artifacts - decision record (ADR-12)

**Decision record (ADR-12, 2026-12-09 — resolves the M176 decision; extends
ADR-1):** DataCraft may keep a strictly ephemeral, deletable **derived**
cache beside a Jet/ACE database. The cache is never a source of truth, is
never written back into the database, and never lives inside the
`.datacraft` sidecar. Two artifact classes are defined: the page directory
is approved under the conditions below; the SQLite read mirror is not
approved.

**Context.** A cold session rebuilds per-table page inventories and row
counts from the file, and the shadow-SQL path materializes rows on every
complex query (M175). Both are candidates for cross-session acceleration,
but ADR-1 keeps the `.datacraft` sidecar human-readable, versioned and
git-candidate, which binary caches would destroy. The database must also
stay 100 % Access-compatible when it is modified externally, so any derived
state has to be detectable and disposable.

**Artifact classes.**

| Class | Path | Content | Status |
| --- | --- | --- | --- |
| Page directory | `<db>.datacraft-cache`, or a per-user cache directory keyed by the absolute database path when the database directory is read-only | per-table page inventory, per-page live-row counts and prefix sums, TDEF head fingerprints | approved for implementation in the conditional step 154.3; never row values |
| Read mirror | `<db>.datacraft-shadow.sqlite` | materialized rows for the shadow-SQL path | **not approved** — see the revisit trigger |

**Why a separate artifact and not the sidecar.** ADR-1's document is
human-readable JSON that a user may commit and diff; binary page
directories would break that contract and mix authored design data with
machine-local derived state. The cache is therefore a sibling artifact, and
the per-user cache directory is the documented fallback so a read-only
database directory still gets a cache.

**Fingerprint and validation.** At open the cache is validated in well
under 0.1 ms from four cheap facts: the file length, the modification time,
the SHA-256 of page 0's first 4 KB, and the TDEF head of every cached
table. Page 0's tail transaction counter (`docs/FORMAT-JET.md`) is read as
the cheap change signal where the format carries it. Any mismatch — a
touched mtime, a changed page-0 byte, a different TDEF head, an unknown
cache version — invalidates the whole artifact and rebuilds it silently.
There is no repair path and no partial trust.

**Invariants (binding, tested at the cache boundary).**

- The database is the sole source of truth; the cache never feeds a write
  path and is never consulted for a value that a write depends on.
- Deleting any cache file has zero data-loss and zero functional impact;
  the next open rebuilds it.
- An external Access/DAO session or a raw file edit invalidates by
  fingerprint — a stale row count or page directory is never served.
- The artifact carries derived directory metadata only, never row values
  and never decrypted page images; the encrypted-database path fingerprints
  the on-disk bytes.
- A cache of an older format version is discarded, not migrated.

**Read-mirror decision: no-go (for now).** Four reasons: (1) it duplicates
row data outside the database and outside the sidecar, which is exactly the
ADR-1 boundary the project deliberately keeps; (2) its staleness surface is
every row, while the directory cache carries only page and row-count
metadata; (3) the phase-152 windowing and usage-map work should remove most
of the windowed-read cost without a second store; (4) the shadow-SQL
materialization is being attacked at the query layer (M175) instead.
**Revisit trigger:** after the 152.4 and 154.4 measurements, if repeated
complex joins still materially trail DAO and the measured cost is row
materialization rather than directory rebuilds, 154.3 may implement the
mirror — under this record's fingerprint, ephemerality and delete-safety
rules and as a new ADR-12 addendum, never as a silent build.

**Consequences.** The page directory may be implemented in 154.3 only if
the 152.4 benchmarks still show a cold-session directory cost worth
persisting; otherwise the decision stays recorded with no code. The cache
format is versioned and kept out of the sidecar contract, the fixture pins
and the wire. A corruption/invalidation contract belongs to the cache
implementation's acceptance.

**154.3 decision (2026-12-16).** No implementation: the 152.4 record measures
cold-open work of ≈2.7 / 9.7 / 55 ms at 10k / 100k / 1M, and the 1M remainder
is one structural `MSysQueries` owner scan (~40 ms) plus the bounded health
probe — not a repeated per-session directory rebuild that a persisted page
directory would amortize, while the 10k/100k cells are already cheap. The 1M
scan stays tracked by M183, whose options include a lazy native-query load
without a cache artifact. The read mirror remains not approved: step 154.1
now probes equality-join partners through physical indexes instead of
materializing them, and the revisit trigger (a new ADR-12 addendum after the
154.4 measurements) still applies. No cache file, fingerprint or reader
change lands in phase 154.

## 22. 1M open owner-page resolution - decision record (ADR-13)

**Decision record (ADR-13, 2026-12-17; item M183, phase 160 step 160.1):
none of the three planned options is built - the `MSysQueries` owner-page
scan is removed by correcting the usage-map window interpretation.**

**Context.** The 152.4/154.4 records traced the ~40 ms 1M open cost to
`native_queries()` reading `MSysQueries`, whose engine-written usage-map row
is a 64-byte window at `start_page = 12424` marking the single real data
page `12429`. The reader treated every page below `start_page` as an
implicit owned prefix (`1..start_page`), so it walked ~12 400 pages to find
one. The three options weighed in M183 were:

1. **Lazy native-query load (rejected).** It changes the snapshot product
   contract (queries appear later) and still leaves the structural scan for
   the first snapshot/inspection; the error surface (`native_queries_error`)
   would become timing-dependent.
2. **ADR-12 page-directory addendum (rejected).** A persisted cache artifact
   is not justified for one first-open structural pass and contradicts the
   154.3 no-cache decision; delete-safety, fingerprint and invalidation cost
   would be added for a bug in the reader's map interpretation.
3. **Shared per-session owner index (rejected).** It amortizes repeat scans
   in one session but cannot lower the first cold open, which is the measured
   cell; the 1M process open is one session.

**Decision.** The table's own usage map is authoritative for its window:
pages below `start_page` are *not* implicitly owned. `count_pages` already
rejects an incomplete map when the mapped live-row total is below the TDEF
`num_rows` and falls back to the full scan, so dropping the synthetic prefix
keeps every row reachable while making the mapped window honest. The same
row-count validation covers shifted maps from large writer tables. No cache
artifact, no lazy snapshot change and no extra index are introduced.

**Verification (step 160.2/160.3).** The reader contract
`a_shifted_window_does_not_scan_pages_below_its_start` pins the bounded page
reads; `cli-open` on the 1M benchmark file drops from 61.06 ms to 15.37 ms
end-to-end (low single-digit open work, under the 20 ms target) with
identical native-query and snapshot results; see `docs/BENCHMARKS.md`
§160.3.
