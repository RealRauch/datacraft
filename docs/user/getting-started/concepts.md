# Concepts

This page settles the vocabulary the rest of the handbook uses. It explains
how DataCraft thinks about a database; it does not teach a task yet. Read it
once, then use [first steps](first-steps.md) to try the ideas on the Bike Shop
sample.

## A database is a file

For DataCraft, a database is something on disk that it opens: a Jet/ACE file
(`.mdb`, `.accdb`), a SQLite file, a CSV directory, or an Excel workbook.
Which of these can be read, written or only looked at is the
[compatibility matrix](../../../README.md#compatibility-matrix-verified-2026-12-18)'s
job — this page never repeats it.

Opening a database reads its catalog and a bounded window of rows. It does
not write, repair or lock anything. Everything DataCraft changes is a command
you issued, and the source stays byte-identical until a write command runs.

## Tables, fields, records

- A **table** is one kind of thing: customers, orders, parts.
- A **field** (column) is one property of that thing. It has a name and a
  kind — text, number, date, yes/no, and so on.
- A **record** (row) is one instance: one customer, one order.

A field's **kind** decides what a cell can hold and how it is shown. The
descriptions are in `reference/data-types.md`; the short version: keep the
declared kind, and let DataCraft format the value.

Two values that look similar are not the same:

- **`(NULL)` is "no value".** It is not an empty string. Filters, exports and
  expressions keep the difference.
- **An AutoNumber is assigned by the database**, not typed by you. It is a
  number whose meaning is "this record's identity".

## Two views of the same table

A table has two surfaces and they change different things:

| View | You change | The effect |
| --- | --- | --- |
| **Datasheet** | rows | data, staged until you commit |
| **Design** | the table definition | fields, kinds, keys, indexes |

The design view is where schema lives; the datasheet never changes the schema.
Both act on the same table, so a field you add in design appears as a column
in the datasheet.

## Objects in the navigation pane

The navigation pane groups everything the open database carries:

- **Tables** — the data.
- **Queries** — saved query designs. A query can be built in the QBE grid or
  typed as SQL; it is design data, not rows.
- **Views** — SQL views that belong to the file itself. DataCraft shows them
  read-only; it does not create or edit them.
- **Forms** — interactive surfaces for entering and reading records.
- **Reports** — laid-out output, previewed and exported as PDF.
- **Macros** and **Modules** — Access programmability. DataCraft lists what
  it can read and analyses VBA statically; it never runs either.
- **Linked tables** — records that point at another database. The inventory
  is read-only; nothing is resolved or dialled.

## Design versus runtime

Most objects have two modes:

- **Design** is where you lay out and configure: the form canvas, the report
  bands, the table definition, the QBE grid.
- **Runtime** is where the object is used: a form that edits a record, a
  report preview, a datasheet.

Switching modes does not change data. A design is stored; the runtime reads
it and your rows.

## The design layer and the sidecar

Access keeps forms, reports and queries inside the database file. DataCraft
keeps the designs it owns in a **sidecar**: a file named after the database,
with the extension `.datacraft`, sitting next to it.

- The sidecar holds **forms, reports, queries and views** created in
  DataCraft. It is versioned JSON, and it is loaded automatically when the
  database opens.
- Native Access queries, forms and reports are **read-only**. DataCraft can
  list and execute what it understands; it never rewrites them.
- The sidecar is **not** part of the database. Moving or deleting it changes
  your designs, never your rows.

Bike Shop ships with its sidecar, so the sample already has forms and
reports to open.

## One command, three clients

Every action DataCraft performs is exactly one **command** on the same bus,
whether it came from a ribbon button, the CLI or an MCP agent. That is why a
how-to page ends with a "Same headless:" line: the command names what the
button did, and an agent can issue it directly.

The practical consequence: if something works in the window, it has a command
name; if a command is refused, the window shows the same refusal.

## Session state is not data

Some things you set belong to the current session and are never written into
the database:

- **Filters and sorts** on a datasheet.
- **The selected tab**, the open windows, the scroll position.
- **Pending edits** — on Jet4, ACE and SQLite, edits collect into one batch
  that `Ctrl+S` applies atomically; on sources without atomic batches each
  cell is written when you commit it.

Closing the database or the application drops the session state. The rows it
wrote stay.

## Relationships and safety

A relationship between two tables is part of the schema. DataCraft enforces
the declared relationships it can verify, so a write that would create an
orphan is refused instead of silently succeeding. Cascading behaviour follows
the relationship's flags.

This is a deliberate difference from "the tool always lets you": a refusal
here protects the data, and the page that covers relationships names the
limit.

## Read-only is a normal state

Some sources, or some sessions, are read-only, and the interface says so
rather than failing later:

- Excel workbooks are always read-only.
- Jet3 files are read-only for DataCraft.
- A password-protected file opens only after you supply the password; the
  password is not stored.
- A file that Access has open (its lock file exists) opens read-only until
  the lock is gone.

Read-only does not mean broken. You can look, query and export; commands
that would write are shown with their reason.

## Next

- [Glossary](glossary.md) — the same words, in a table, with the Access term
  beside the DataCraft term.
- [First steps](first-steps.md) — the shell and a first edit.
- `reference/files-and-sidecar.md` — what appears next to a database, and
  when.
