<div align="center">

<img src="assets/app-icon/datacraft-256.png" width="140" alt="DataCraft icon: a database cylinder whose front is a datasheet">

# DataCraft

**Databases and the classic Access workflow; an open-source, clean-room
reimplementation of the Microsoft Access experience, built in pure Rust.**

A fast, open-source database tool with a familiar workflow: the ribbon,
navigation pane, tabbed documents, datasheet and design views, the QBE query
builder and a form/report canvas. It reads Jet3/Jet4 `.mdb`, ACE `.accdb`,
SQLite databases and CSV directories, and writes Jet4/ACE, SQLite and CSV
directories on verified table/row paths (the
[compatibility matrix](#compatibility-matrix-verified-2026-12-18) states
exactly what is covered), runs natively on macOS, Windows and Linux, and is
designed to be operated by humans **and** AI agents through the same command
API.

The [user handbook](docs/user/index.md) explains the workflow task by task,
from the first table to the headless command.

[![Written in Rust](https://img.shields.io/badge/written%20in-Rust-0F8B7E?style=flat-square&logo=rust&logoColor=white)](https://www.rust-lang.org)
[![Runs on macOS, Windows and Linux](https://img.shields.io/badge/runs%20on-macOS%20%7C%20Windows%20%7C%20Linux-0F8B7E?style=flat-square)](#)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-0F8B7E?style=flat-square)](#license-and-credits)
[![CI](https://img.shields.io/github/actions/workflow/status/RealRauch/datacraft/ci.yml?style=flat-square&label=CI)](https://github.com/RealRauch/datacraft/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/actions/workflow/status/RealRauch/datacraft/release.yml?style=flat-square&label=release&event=workflow_dispatch)](https://github.com/RealRauch/datacraft/actions/workflows/release.yml)

[Download and install](#download-and-install) ·
[User handbook](docs/user/index.md) ·
[What works today](#what-works-today) ·
[Architecture](#architecture) ·
[Roadmap](#roadmap) ·
[Contributing](#contributing) ·
[Design](#design--branding) ·
[License and credits](#license-and-credits)

</div>

![The DataCraft desktop shell with the Bike Shop sample open in the datasheet view](https://raw.githubusercontent.com/RealRauch/datacraft/main/docs/user/images/shell.png)

*The Bike Shop sample in the datasheet view — the same shell on Windows,
macOS and Linux.*

> [!NOTE]
> **DataCraft is pre-1.0; expect breaking changes.** The verified
> compatibility claims are in the [matrix below](#compatibility-matrix-verified-2026-12-18);
> current work lives in [PROGRESS.md](PROGRESS.md) and
> [BACKLOG.md](BACKLOG.md). DataCraft is an independent clean-room
> project, not affiliated with Microsoft.

## Download and install

Prebuilt packages for Windows, macOS and Linux are on the
[releases page](https://github.com/RealRauch/datacraft/releases/latest).
Each package carries the desktop shell (`datacraft`), the CLI
(`datacraft-cli`), the MCP endpoint (`datacraft-mcp`), the sample
databases and the third-party notices. Unpack or install it and run
DataCraft - no Rust toolchain needed. The same page carries the
`checksums-sha256.txt`.

Linux also ships `datacraft-<version>-x86_64.AppImage`, a single-file
artifact built on the Ubuntu 22.04 glibc baseline: make it executable and
run it (it needs `libfuse2`; on systems without FUSE use
`--appimage-extract-and-run` or extract it with `--appimage-extract`). The
AppImage carries the same binaries, samples and notices as the archive.

Windows also ships `datacraft-<version>-setup.exe`, a per-user installer (no
administrator prompt): Start Menu shortcut, an Apps & Features entry, a clean
uninstall and an optional task that puts the CLI and MCP endpoint on the user
`PATH` (default off). It deliberately registers no file associations — the
desktop binary reads no path arguments. The installer is **unsigned**, like
every current DataCraft artifact: on first run Windows SmartScreen shows the
"unrecognized app" warning — choose *More info* → *Run anyway*.

macOS also ships `datacraft-<version>-universal2.dmg` for Apple Silicon and
Intel Macs: open the image and drag **DataCraft.app** to **Applications**.
The app carries the desktop shell, CLI, MCP endpoint, notices and read-only
samples; **Save a Copy** writes a modified sample as a separate writable file.
The app is ad-hoc signed but has no Developer ID signature or notarisation, so
Gatekeeper can refuse it. After verifying the checksum, allow it once under
System Settings → Privacy & Security → Open Anyway, or clear the quarantine
with `xattr -dr com.apple.quarantine /Applications/DataCraft.app`. The Linux
AppImage shows no such prompt.

From source (Rust 1.98+, pinned in `rust-toolchain.toml`; rustup installs
it automatically on build):

```bash
git clone https://github.com/RealRauch/datacraft
cd datacraft
cargo run -p datacraft-ui        # the desktop shell
cargo test --workspace           # unit, integration, proptest and golden-file tests
```

Headless clients of the same command bus:

```bash
echo '{"jsonrpc":"2.0","id":1,"method":"inspect"}' | cargo run -p datacraft-mcp
cargo run -p datacraft-cli -- open fixtures/testV2000.mdb --json
```

The libmdb oracle cross-check additionally runs in CI (ubuntu and macOS, with
`mdbtools` installed there); golden-file tests run everywhere.

## Why DataCraft

- **Familiar.** The Access workflow reimagined: ribbon, navigation pane,
  tabbed documents, datasheet and design views, the QBE grid, form and report
  canvas — in an original visual language of its own.
- **Your files.** Verified read paths for Jet3/Jet4 `.mdb`, ACE `.accdb`,
  SQLite and CSV, verified Jet4/ACE and SQLite writes, pure Rust. The
  [matrix](#compatibility-matrix-verified-2026-12-18) names every covered and
  unsupported path — no blanket "bit-for-bit" claim.
- **Clean-room.** Format knowledge comes from public specifications and our
  own black-box observation; MDB Tools is a test-time oracle, never linked
  into release builds.
- **Built for agents.** Every GUI action is exactly one command on a decoupled
  bus; the MCP/JSON-RPC endpoint and the CLI drive the same tool headlessly.
- **Fast.** egui on the GPU, virtualized painting of visible cells only, no
  per-frame allocations on the hot path — 60 FPS with million-row scrolling
  as the design target.
- **Verifiable.** Deterministic test IDs, serializable snapshots,
  property-based round-trips and golden files — tests assert on data, never
  on pixels.
## What works today

DataCraft reads Jet3/Jet4 `.mdb`, ACE `.accdb`, SQLite files, CSV
directories and Excel workbooks, and writes verified Jet4/ACE and SQLite
table and row paths.
Around that engine sit the Access-style shell (ribbon, navigation pane,
datasheet, design view, QBE grid, form/report canvas), the expression and
query engines, native-query execution, macro/VBA extraction with static
analysis, SQL over every source, MCP/JSON-RPC and a CLI — all over one
command bus.

- **Formats:** Jet3/Jet4 read; Jet4 and ACE write (tables, rows, schema,
  indexes, relationships — declared relationships refuse orphan
  writes, the same outcome as SQLite's enforced keys); SQLite
  read/write; CSV directories
  read/write; Excel workbooks read-only (`.xlsx`/`.xlsm`/`.xls`/`.xlsb`,
  sheets as tables, values only); ACE complex values; RC4 passwords;
  Access lock-file co-existence.
- **Workbench:** datasheet with in-cell editing (edits stage into a
  pending batch and apply as one atomic write on Ctrl+S on Jet4 and
  SQLite; read-only sources and drivers without atomic batches keep the
  immediate per-cell writes), sort/filter/freeze and undo/redo; filter by
  value from the column's own list (bounded, ordered, with the blank
  entry), find and replace over the visible rows, movable columns and a
  visible `(NULL)` marker, and large tables open from a bounded window
  cache (scrolling loads windows, "Load all rows" upgrades); table design
  with the property sheet; QBE
  builder; form and report designers with a runtime (control property sheet, resize handles, z-order and tab order, drag-and-drop field binding, preview zoom); relationship mapper;
  SQL window (names its dialect, query-plan view on SQLite).
- **Programmability:** native saved queries (qualified dialect), macro
  inventory, VBA extraction, viewer and static analysis — no execution.
- **Linked tables:** a Jet/ACE file's link records are listed read-only —
  ODBC and Access-file links with their target, foreign name and flags,
  connect strings with credentials redacted; nothing is resolved, dialled
  or written.
- **Migration readiness:** one read-only `AnalyzeApp` command (Database
  Tools > Migration readiness, CLI `exec`, MCP `dispatch`) aggregates the
  migration effort of the open database — per-object ring coverage with
  precise unsupported reasons, a VBA transpilation estimate, the
  linked-table inventory and an effort summary. Nothing is resolved,
  dialled or written.
- **Export:** a report's print preview exports to a new PDF file — the
  preview's page sequence, selectable text in the shipped Inter face,
  byte-identical re-export, an existing target refused. A table exports
  to CSV (the datasheet text behind a header row), to a JSON document
  carrying the field-kind schema and typed rows, or to a spreadsheet —
  an Excel workbook (`.xlsx`) or an OpenDocument sheet (`.ods`) with the
  numbers and booleans as native cells — deterministic and
  without touching the source.
- **Conversion:** the open Jet4/ACE or SQLite database converts into a
  fresh file of the other family — schema, rows (AutoNumber identities
  preserved), relationships and declared single-column indexes move;
  the source stays untouched and the design sidecar follows the new
  name. Composite or engine-automatic indexes stay inventory-only.
- **Automation:** the same commands through the GUI, `datacraft-cli` and
  the `datacraft-mcp` stdio endpoint; journaled writes and inspectable
  snapshots.
- **Data:** blank Jet4/SQLite databases, shipped templates (each
  materializes into Jet4 or SQLite), samples,
  CSV and Excel import, and the `datacraft-import` Access migration tool.
- **Maintenance:** a read-only health check at open (page-0 facts and a
  bounded page-type scan for Jet/ACE; the file's own `quick_check` for
  SQLite) and **Compact**, which rewrites the open Jet4/ACE database into
  a fresh verified file and swaps it atomically at the same path.
  **Salvage** takes a damaged file that refuses the ordinary open: it
  scans every page, reports the damage with page numbers, recovers every
  readable row into a new verified Jet4/ACE file, and never writes the
  source. SQLite/CSV, Jet3, password-protected and locked sessions answer
  a precise reason instead of pretending.

The full inventory — every capability with its phase provenance and known
limits — is in [docs/FEATURES.md](docs/FEATURES.md). The format claims are
in the [compatibility matrix](#compatibility-matrix-verified-2026-12-18);
the honest phase-by-phase picture is in
[docs/ROADMAP.md](docs/ROADMAP.md), and the format facts are catalogued in
[docs/FORMAT-JET.md](docs/FORMAT-JET.md).

## Compatibility matrix (verified 2026-12-18)

**Read** means decode through the `StoragePort`; **write** means the path
is exercised against a real file. Writes are verified as Access-readable
and usage-map-consistent — byte-identical output to Microsoft Access is
**not** claimed. The evidence behind every row — the test suites, oracle
lanes and CI runs — is in
[docs/COMPATIBILITY.md](docs/COMPATIBILITY.md).

| Format / path | Read | Write | Known limits |
| --- | --- | --- | --- |
| **Jet3 `.mdb`** | ✅ tables, TDEF chains, jump-table rows, overflow/LVAL, embedded OLE, RC4 password | ⬜ | fixture-tested only (no libmdb oracle); no write path; Jet3 VBA/macro definitions stay name-only |
| **Jet4 `.mdb`** | ✅ tables, catalog, rows, OLE/memo, relationships, native queries, index metadata, RC4 passwords | ✅ create/alter/drop table, table rename, insert/update/delete, indexes, relationships, journaled batches, AutoNumber; engine-accepted and user-verified in real Access (2026-11-07) | writer verified on Jet4 only; index B-trees are maintained incrementally and split at capacity at any depth (interior split, phase 113 - a 100k indexed compact was engine-accepted 2026-12-01 with `SELECT COUNT(*)` = 100 000), and an emptied leaf of a deep interior leaves the book without unlinking the surviving interior (phase 117, DAO-accepted 2026-12-02); engine-refused files recover through the create-path re-encode (49.4, M67); unsupported `MSysQueries` constructs surface as `native_queries_error` |
| **ACE `.accdb`** | ✅ 2007/2010/2016 tables, complex values, named macros, VBA project | ✅ create/alter/drop table, insert/update/delete, indexes, relationships on 2007/2010 | mdb-tools cross-checks the three template fixtures read-side in CI; the write reference is decode∘op∘decode against the pristine bytes; Office-encrypted files answer `Unsupported` |
| **Access co-existence** | ✅ a sibling lock file (`.ldb`/`.laccdb`) opens the session read-only and is named in the snapshot, the status bar and the Info page | ⬜ read-only while the lock file exists | DataCraft never creates or deletes lock files; detection is existence-only (M59) |
| **Linked-table inventory** | ✅ a Jet/ACE file's `MSysObjects` link records are listed read-only: ODBC (`Type` 4) and Access-file (`Type` 6) links with local name, external database or connect string, foreign name and flags; connect strings arrive with `PWD`/`PASSWORD` redacted, in the nav pane, the CLI and the MCP snapshot | ⬜ no resolution, no connection, nothing written — opening a link answers a precise refusal | the target is never dialled or checked, so a link whose target is gone still reports its record; the inventory is the whole of roadmap §9 stage 0 (server drivers are later stages) |
| **SQLite** | ✅ catalog, rows, foreign keys; native views read-only; index/trigger inventory; file facts and bounded `quick_check` | ✅ create/drop table, insert/update/delete, journaled batches as one transaction, `CREATE [UNIQUE] INDEX`, foreign-key create/delete, native `ALTER TABLE` ADD/RENAME COLUMN (drops and rewrites beyond the index refuse per-op) | `WITHOUT ROWID` rowid writes answer `Unsupported`; native view/trigger definitions are never created or executed; a table swap beyond the index stays refused |
| **CSV directories** | ✅ catalog, rows | ✅ create/drop table, insert/update/delete (one atomic rewrite per call) | column kinds inferred at open; values read as text; no schema alteration, relationships, native queries, macros or VBA; no engine-assigned AutoNumbers |
| **SQL window** | ✅ read-only SQL over every source: on SQLite the statement runs natively (full dialect including window functions, real indexes, native views, `EXPLAIN QUERY PLAN`); Jet/ACE/CSV/Excel materialize into the shadow engine | ⬜ writes stay on the command bus — a write statement answers a precise capability refusal on every source | the dialect is named in the snapshot and the window; the shadow engine has no plan surface; the QBE query window also shows its model as a read-only SQL statement with the dialect named (phase 150, M179) |
| **Excel workbooks** | ✅ `.xlsx`/`.xlsm`/`.xls`/`.xlsb` — sheets as tables, typed cells, formula cells as their saved cached value | ⬜ read-only | macros are never read, executed or modified; ODF and password-protected workbooks answer a precise refusal; multi-sheet import uses the first data sheet |
| **Report export (PDF) & print** | ✅ one command renders a report's print preview (page sequence, group bands and aggregates) to a new PDF; fixed metadata and stable order make re-export byte-identical; text stays selectable through an embedded Type0 font. ✅ `PrintReport` renders the same pages to a temporary PDF and the UI print host submits it to the platform spooler; the GUI and CLI/MCP report the same page count and path | ⬜ `pdf-export` core feature (enabled by the shipped clients); no interactive/scripted PDFs, PDF/A or PDF/UA claims or image embedding; no paper-tray model (the platform dialog owns it); a hostless build answers a precise `Unsupported` on the print action | an existing export target is refused; a build without the feature answers precisely; the source database and sidecar stay untouched; the temporary print file is the host's to remove |
| **Table export (CSV / JSON / xlsx / .ods)** | ✅ one command writes a whole table to a new file: CSV with a header row and the datasheet text (RFC 4180 quoting, declared decimal scale), a JSON document carrying the field-kind schema and typed rows (numbers, booleans, `null`, dates as text, binary as hex, multi-value as an array), or a spreadsheet — Excel `.xlsx` / OpenDocument `.ods` with numbers and booleans as native cells (currency and decimals under their scale) and the datasheet text for everything else; deterministic bytes | ⬜ no styling, formatting or filtered views — the export always carries the whole table in storage order; dates stay datasheet text (OLE and Excel serial calendars disagree below 1900-03-01) | an existing target is refused; a value no format can carry (a non-finite float) answers precisely with the row and field; a table beyond Excel's single-sheet row ceiling refuses on `.xlsx`; the source database stays byte-identical |
| **Conversion (Jet4/ACE ↔ SQLite)** | ✅ the open database converts into a fresh file of the other family: schema, rows (AutoNumber identities preserved), relationships and declared single-column indexes move; the fresh target is verified (structure and cardinality) before success; the design sidecar follows the converted name | ⬜ no password protection on the target (set it afterwards with ChangePassword), no overwrite — an existing target refuses | sources outside Jet4/ACE/SQLite (Jet3, CSV, Excel) answer a precise `unsupported`; composite or engine-automatic indexes stay inventory-only (documented first cut); a failed conversion removes the partial target |
| **Maintenance** | ✅ Jet/ACE health facts and a bounded page sanity scan at open; SQLite facts + `quick_check`; salvage of a damaged Jet4/ACE file reports every damaged page and recovers the readable rows | ✅ Compact rewrites the open Jet4/ACE database into a fresh verified file and swaps it atomically at the same path; Salvage writes a new verified rescued copy (source untouched, report-only without a target) | SQLite/CSV stay as-is (precise refusal); Jet3 is read-only and salvage is report-only; password-protected and Access-locked sessions refuse without touching the file |
| **Migration readiness** | ✅ one read-only `AnalyzeApp` command reports per-object ring coverage, a VBA estimate, the linked-table inventory and an effort summary | ⬜ nothing is resolved, dialled or written | the VBA estimate counts lines and blocker markers; it never executes code (ADR-2) |
| **Referential & cascade writes** | — | ✅ declared Jet/ACE relationships refuse orphan writes exactly like SQLite's enforced keys; the cascade flags decide parent deletes/key changes (transitive, cycle-guarded on Jet; engine-native on SQLite) | composite keys enforce their first declared pair; a table without relationships pays no parent read; a cascading write is an undo-history barrier |
| **Form runtime (ADR-8)** | ✅ bound text/checkbox/combo editing with per-record commit, button actions, form-scoped filters | ✅ row writes through the driver (capability-gated) | no macro/VBA actions (ADR-2); design data lives in the sidecar; filters are session state, never written into Jet/ACE |
| **Design layer (ADR-1)** | sidecar forms, queries, reports and views; native saved queries read-only; native Access forms/reports listed read-only; table-level primary keys are a first-class model (designer picker, sidecar, Jet logical flag, SQLite `PRIMARY KEY`, conversion/compact/rename); form and report record sources resolve against tables and queries — query-sourced records stay read-only (phase 150) | ✅ sidecar save/load; sibling auto-load; ⬜ native form/report writes | native form/report definitions are neither decoded nor written; the sidecar is versioned and database-name checked |
| **Samples & templates** | ✅ every shipped sample opens with its expected tables/rows | ✅ `CreateDatabase` (Jet4 + SQLite), `CreateDatabaseFromTemplate` | Jet3/ACE files are never created; the Jet engine accepts the shipped and template-created databases (DAO oracle + real-Access walkthrough); field properties persist in the sidecar |
| **Programmability** | ✅ macro names with coarse arguments; VBA modules, source and static analysis | ⬜ read-only | no macro/VBA execution (ADR-2), no p-code; Jet3 macro/VBA definitions are not decoded |

**Sidecar vs native (ADR-1).** DataCraft's form, sidecar-query and report
designs live in `<database>.datacraft`; they are never written into Jet/ACE.
Native Access objects — saved queries, macros, VBA — are read-only. Opening a
database does not modify it.

## Architecture

| Layer | Crate | Job |
| --- | --- | --- |
| core | `datacraft-core` | domain model, command bus, state, snapshots, JSON-RPC transport |
| query | `datacraft-query` | QBE model, criteria, evaluation, native saved queries, shadow SQL engine |
| expr | `datacraft-expr` | Access-style expression engine |
| types | `datacraft-types` | value and schema vocabulary |
| jet | `datacraft-jet` | clean-room Jet3/Jet4 read, Jet4/ACE write |
| sqlite | `datacraft-sqlite` | SQLite backend (bundled rusqlite) |
| csv | `datacraft-csv` | CSV directory driver (ADR-7) |
| xlsx | `datacraft-xlsx` | Excel workbook read driver (ADR-7) |
| storage | `datacraft-storage` | driver composite and sample generator |
| ui | `datacraft-ui` | eframe/egui desktop shell |
| cli | `datacraft-cli` | headless command-bus CLI |
| mcp | `datacraft-mcp` | stdio JSON-RPC 2.0 endpoint |
| import | `datacraft-import` | Access form/report migration (third-party `jetdb`) |

Dependency direction is one-way and CI-enforced; the three client binaries
(`datacraft-ui`, `datacraft-cli`, `datacraft-mcp`) are the only composition
roots that name storage and the drivers. Every client speaks the same
`Command` vocabulary — a ribbon click and an MCP call produce identical
state transitions. The full blueprint, command API and ADRs are in
[docs/ARCHITECTURE.md](docs/ARCHITECTURE.md); the crates.io order and the
Semver/MSRV policy are in [docs/PUBLISHING.md](docs/PUBLISHING.md).
## Migrating from Microsoft Access

`datacraft-import` reads native Jet4/ACE `.mdb`/`.accdb` files **without
Microsoft Access** and merges the supported form/report designs into the
`.datacraft` sidecar next to the database:

```bash
cargo install datacraft-import
datacraft-import "MyApp.accdb"             # writes MyApp.datacraft
datacraft-import "MyApp.accdb" --strict    # exit 1 on any unsupported entry
```

Supported: label, text box, check box, combo box, command button and
subform with their rects, captions and bound fields. The database is opened
read-only and never modified; the sidecar is written atomically. Controls or
properties outside the subset are reported per object, never guessed —
combo row sources and controls whose geometry Access stored only as a
default are first-cut limitations. Access 97 (Jet3) form/report designs are
not supported; tables, queries and rows are opened by DataCraft itself.
The binding mapping contract is
[docs/M88-IMPORT.md](docs/M88-IMPORT.md).

## Roadmap

Delivered phases and open work live in [docs/ROADMAP.md](docs/ROADMAP.md);
the step-by-step history is in [PROGRESS.md](PROGRESS.md) and the
changelog. Compatibility is bought ring by ring — expression service →
query engine → macros → forms runtime. DataCraft implements **no VBA
interpreter or runtime**; VBA is extracted, displayed and statically
analyzed only (ADR-2). The verified claim set is the
[compatibility matrix](#compatibility-matrix-verified-2026-12-18).
## Contributing

The working agreement is [`AGENTS.md`](AGENTS.md); the practical entry —
test-first, the canonical verification set, the gate table and where the
detail lives — is [`CONTRIBUTING.md`](CONTRIBUTING.md). CI enforces
coverage ≥ 95 % lines, every `.rs` file below 500 lines, no banned
technical-debt markers, `rustfmt` and `clippy -D warnings`, rustdoc, the
crate-boundary guard and a three-OS test matrix; the oracle suite
cross-checks the Jet/ACE decoders against libmdb.

## Design & branding

The icon follows the office-symbol grammar of the sibling Crafting Apps: a
rounded tile in exactly three colours — ink `#0B0B0C`, paper `#EFE9DC` and
DataCraft teal `#0F8B7E` — with a flat database cylinder whose front is a
datasheet. Construction and palette:
[docs/brand/DATACRAFT-ICON.md](docs/brand/DATACRAFT-ICON.md). The UI uses a
neutral token system with a teal accent family (ADR-6), Inter and
JetBrains Mono (SIL OFL 1.1, attributed in [`assets/fonts/`](assets/fonts/)),
and original vector iconography; the chrome glyphs adapt the in-code set of
GridCraft/WordCraft (MIT OR Apache-2.0, attributed in
[`THIRD-PARTY-NOTICES.md`](THIRD-PARTY-NOTICES.md)). Appearance is
Light/Dark/System, persisted in `ui.json`.
## License and credits

DataCraft code is dual-licensed **MIT OR Apache-2.0** — canonical texts in
[`LICENSE-MIT`](LICENSE-MIT) and [`LICENSE-APACHE`](LICENSE-APACHE), the
Apache-side notice in [`NOTICE`](NOTICE). The shipped third-party components
(egui stack, csv, bundled SQLite, the two SIL-OFL fonts) and the committed
fixtures are attributed in
[`THIRD-PARTY-NOTICES.md`](THIRD-PARTY-NOTICES.md); fixture provenance is
pinned in [`fixtures/manifest`](fixtures/manifest). MDB Tools (`libmdb`,
LGPL-2.1) is a test-time oracle only and never linked into release builds.

Clean-room is binding: format knowledge comes from public specifications and
community documentation — never MDB Tools source code, never decompiled
Microsoft binaries (see `docs/ARCHITECTURE.md` §12).
