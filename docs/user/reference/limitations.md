# Limitations

This page names what DataCraft deliberately does not do, and why. It is
the short form: which formats, paths and limits are verified lives in the
[compatibility matrix](../../../README.md#compatibility-matrix-verified-2026-12-18),
with the evidence in [COMPATIBILITY.md](../../COMPATIBILITY.md).

Status: checked against the build of 2026-12-05.

## Programmability

- **No VBA or macro execution.** DataCraft extracts VBA source, lists
  macros and analyses both statically. It never runs them, and it does
  not interpret p-code.
- Jet3 macro and VBA definitions are not decoded; their names are still
  listed.
- Native queries are executed only when they stay inside the qualified
  dialect; the rest answer precisely instead of guessing.

## Links and servers

- **Linked tables are inventory, not connections.** The local name,
  target and flags are shown; nothing is resolved, dialled or checked,
  and connect-string credentials are redacted.
- **No server drivers ship.** Only local files and `file://` URIs open;
  `postgres://` and other schemes answer that no server driver exists.
  A PostgreSQL read path is planned, not shipped.
- No network access, telemetry or auto-update: the application works
  offline.

## Native Access designs

- Native Access forms and reports are listed read-only. Their definitions
  are neither decoded nor written, so they cannot be edited in DataCraft.
- DataCraft's own forms, reports, queries and views live in the
  `.datacraft` sidecar, never inside the Jet/ACE file.
- Opening a database never modifies it.

## Read-only sources

- **Jet3** is read-only.
- **Excel workbooks** (`.xlsx`, `.xlsm`, `.xls`, `.xlsb`) are always
  read-only; values only, formula cells as their saved cached value, and
  macros are never read.
- **Office-encrypted** Jet/ACE files and password-protected workbooks
  refuse to open.
- A database with an **Access lock file** opens read-only until the lock
  is gone.

## SQL

- The SQL window is read-only on every source: one `SELECT`/`WITH`, no
  writes, no DDL. Writes go through the command bus.
- SQLite runs the statement natively. Jet/ACE/CSV/Excel materialize into
  a throwaway SQLite database, so the dialect is SQLite's, not Access
  SQL: `%` wildcards, no `TOP`, no Access functions in SQL.

## CSV and Excel

- A **CSV directory** has no schema alteration, relationships, native
  queries, macros or engine-assigned AutoNumbers; values read as text.
- Detection covers UTF-8, UTF-16 with BOM and Windows-1252. A file with
  undecodable bytes refuses instead of decoding lossily.
- A multi-sheet workbook imports its first data sheet, one table per
  import.
- ODF workbooks are not read.

## Relationships

- A composite key enforces its **first declared pair**; the rest is
  documented as the current boundary.
- Declared write enforcement follows SQL semantics: `Null` child values
  pass, an orphan refuses, and a cascade follows the relationship's
  flags.
- SQLite enforces its native foreign keys; Jet/ACE enforcement lives in
  the writer and applies to writes DataCraft performs.
- The relationship canvas arranges the diagram but does not edit the
  schema behind it: boxes cannot be resized or hidden, and fields cannot
  be added, renamed or reordered there. An existing relationship is
  changed by delete and recreate.

## Datasheet and design view

- A table with more than 1 000 rows opens in the **windowed browse mode**:
  no editor or sort; the inline filter row is available, and confirming a
  criterion or choosing **Load all rows** upgrades to the full datasheet.
- Filters and sorts are session state and are never written into the
  database.
- Undo/redo covers the last 50 row writes; schema changes and applied
  batches clear the history.
- Find and replace works on text and memo columns of the visible rows
  only.
- The design view creates a new field with a chosen kind and edits its
  properties and index state on **Apply**. Changing the kind of an
  existing field stays out; a required field cannot be added to a
  non-empty table.

## Export and printing

- Table export always carries the **whole table in storage order**; there
  is no filtered, partial or styled export. CSV, JSON, XLSX and ODS are
  the formats.
- Dates stay text in spreadsheet exports, because the OLE and spreadsheet
  calendars disagree for early dates.
- `.xlsx` refuses a table beyond Excel's single-sheet row ceiling; `.ods`
  defines no ceiling.
- No table export to PDF. Reports have their own PDF export from the
  print preview.
- An existing target is never overwritten.

## Maintenance

- **Compact** works on Jet4/ACE only; Jet3, password-protected files and
  Access-locked sessions refuse.
- **Salvage** recovers into a new verified Jet4/ACE file; Jet3 is
  report-only, and SQLite/CSV have no salvage path.
- Neither repairs the original file in place.

## Packaging

- The release artifacts are unsigned. The exact first-run prompts and the
  one-time approval paths are documented in
  [Install](../getting-started/install.md) and in COMPATIBILITY; signing
  is a deliberate deferred decision, not a missing step.

## Next

- [Errors](errors.md) — the refusal text, its cause and the remedy.
- [Compatibility matrix](../../../README.md#compatibility-matrix-verified-2026-12-18) —
  what is verified, and with which evidence.
