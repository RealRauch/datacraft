# DataCraft user handbook

This handbook explains how to *use* DataCraft: open a database, work with
the datasheet, design a table, build a query, lay out a form or a report,
export, convert, maintain — and how to do all of it headlessly from the
CLI or an agent.

It is written task-first. Every page answers one question a user has at a
keyboard, and every page names the shipped sample it can be tried on.

## Who this is for

| Reader | Comes from | Starts at |
| --- | --- | --- |
| **Switching from Access** | Knows the ribbon, datasheet and QBE grid already | [Getting started](getting-started/first-steps.md), then the how-tos |
| **New to databases** | Has used spreadsheets, not a database tool | The tutorials, in order |
| **Automating** | Drives DataCraft from a script, an agent or another program | `reference/cli.md` and `reference/mcp.md`, then the how-tos for the commands involved |

DataCraft is pre-1.0. Anything this handbook describes can change between
minor versions; the compatibility claims it relies on are dated and live in
one place (see below).

## How the book is organised

The handbook follows four modes, each with its own job:

| Part | Job | Tone | When to read |
| --- | --- | --- | --- |
| **Getting started** | Get a database open and understand the shell | Guided | First |
| **Tutorials** | Learn by finishing one small, real task | Step by step | While learning |
| **How-to** | Reach a goal you already have in mind | Terse, numbered | While working |
| **Reference** | Look something up | Dense, complete | While checking |
| **Explanation** | Understand why DataCraft behaves as it does | Discursive | When surprised |

A page never mixes the modes: a tutorial does not turn into a reference
table, and a reference page does not teach.

## The map

```text
docs/user/
  index.md                          this page
  getting-started/
    install.md                      archives, checksums, building from source  ← written
    first-steps.md                  your first database and the shell  ← written
    concepts.md                     database, table, field, record, sidecar  ← written
    glossary.md                     everyday words, no code names  ← written
  tutorials/
    first-table.md                  design a table and type into it  ← written
    query-and-filter.md             narrow a table down, then save the query  ← written
    form-and-report.md              a form that edits, a report that prints  ← written
    import-and-export.md            CSV in, spreadsheet out  ← written
    convert-and-compact.md          change family, then tidy the file  ← written
  how-to/
    open-a-database.md              .mdb, .accdb, SQLite, CSV, Excel, passwords  ← written
    edit-rows.md                    staged edits, Ctrl+S, undo, discard  ← written
    sort-filter-find.md             sort, filter, filter by value, find/replace  ← written
    design-a-table.md               fields, properties, indexes, relationships  ← written
    build-a-query.md                the QBE grid, then the SQL window  ← written
    design-a-form.md                controls, binding, property sheet  ← written
    design-a-report.md              bands, grouping, print preview, PDF  ← written
    import-and-export-tables.md     New Data Source, Export CSV/JSON/XLSX/ODS  ← written
    relationships.md                create, delete, cascade behaviour  ← written
    compact-and-salvage.md          health facts, Compact, Salvage  ← written
    migrate-from-access.md          datacraft-import and migration readiness  ← written
    customize.md                    language, appearance, docking, recent files  ← written
  reference/
    ui-map.md                       one section per ribbon tab, every button  ← generated
    keyboard-shortcuts.md           generated from the key table  ← generated
    dialogs-and-windows.md          one entry per window  ← written
    data-types.md                   field kinds, decimals, NULL  ← written
    expressions-and-criteria.md     the expression and criteria language  ← written
    cli.md                          open, exec, repl, exit codes, --json  ← generated
    mcp.md                          JSON-RPC: inspect, dispatch, examples  ← generated
    files-and-sidecar.md            what sits next to the database  ← written
    limitations.md                  thin page, links to the verified matrix  ← written
    errors.md                       a refusal, its cause, its remedy  ← written
  explanation/
    clean-room-and-access.md         ← written
    sidecar-vs-native.md            what DataCraft writes and what it never writes  ← written
    no-vba-execution.md             extraction, display, analysis — never execution  ← written
    one-command-one-action.md       why a click and an agent call agree  ← written
    safety-and-privacy.md           no connections, no resolved links, passwords  ← written
    faq.md                          short answers to the recurring questions  written
```

Status: `written` marks a hand-written page, `generated` a page rebuilt from
the code and checked by `cargo test`; every page in the map exists. The
writing order lives in the [documentation concept](../USER-DOCS.md), not here.

## Conventions

- **UI labels** are quoted exactly as the interface shows them: the File
  tab, `Table Design`, `Pending Changes`, `Export XLSX…`. The German
  catalog resolves the same strings, so a page stays valid in both
  languages.
- **Samples.** Every exercise uses a shipped sample (Bike Shop, Contacts,
  Inventory) and names its starting point. No invented files.
- **Keyboard.** `Ctrl+S` on Windows and Linux, `⌘S` on macOS. The
  shortcuts page lists both through one platform-aware formatter.
- **Refusals** are part of the documentation. When DataCraft answers that
  something is unsupported, the page says so and why — it never implies a
  capability the matrix does not list.

## Where the truth lives

This handbook describes *how to work*. It never restates a compatibility
claim, a coverage number or a format guarantee. Those live in exactly one
place:

| Question | Document |
| --- | --- |
| Which formats, paths and limits are verified? | [README compatibility matrix](../../README.md#compatibility-matrix-verified-2026-12-18) |
| What is the evidence behind a row? | [docs/COMPATIBILITY.md](../COMPATIBILITY.md) |
| What exists in detail, with its limits? | [docs/FEATURES.md](../FEATURES.md) |
| What is planned, and in which order? | [docs/ROADMAP.md](../ROADMAP.md) |
| Why is it built this way? | [docs/ARCHITECTURE.md](../ARCHITECTURE.md) |

If a page here and a matrix row disagree, the matrix wins and the page is
a bug.

## What DataCraft is not

- It does not run VBA or macros. It extracts, displays and statically
  analyses them.
- It does not contact servers or resolve linked tables. Link records are
  listed read-only, with credentials redacted.
- It does not modify a database just by opening it, and it does not write
  native Access forms, reports or queries — designs live in a sidecar file.
- It is an independent clean-room project, not affiliated with Microsoft.

## Contributing to the book

Page rules, the writing order and the generated-reference plan are in the
[documentation concept](../USER-DOCS.md). In short: one topic per page, the shipped sample as
the example, no internal issue or phase numbers, and every claim that
touches a format points at the matrix instead of repeating it.
