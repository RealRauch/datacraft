# First steps

This page takes you from an empty window to a database you can type into.
It uses a shipped sample, so nothing depends on files you have to invent.
Allow about fifteen minutes.

## Before you start

DataCraft runs on Windows, macOS and Linux from the same archive; unpack it
and start the `datacraft` binary. There is no runtime to install and no
network access at any point. Windows also offers a per-user installer, and
Linux a single-file AppImage — `getting-started/install.md` covers both, as
well as the source build.

The archive also carries two headless clients — `datacraft-cli` and
`datacraft-mcp` — and the sample databases. You do not need them for this
page.

## The window you start with

DataCraft opens on the **File** backstage, because no database is open yet.
The backstage is a full page, not a menu: a sidebar on the left lists the
places you can go, and the right side shows the one you picked.

| Page | What it is for |
| --- | --- |
| **Home** | Shortcuts into your recent databases |
| **New** | A blank database, or one built from a shipped template |
| **Open** | Open a database by path |
| **Samples** | The samples that came with the archive |
| **Save** | Save the design sidecar, save a copy, change a password |
| **Info** | Facts about the open database, health, Compact and Salvage |
| **Options** | Language and appearance |

**Options** sits at the bottom of the sidebar, apart from the rest.

![The File backstage on first launch, showing the New page and the shipped templates](../images/backstage.png)

## Open a sample

1. Choose **Samples**.
2. Pick **Bike Shop**.
3. Wait for the window title to change to the database name, its format and
   the word *Database*.

The shell appears: ribbon on top, navigation pane on the left, a document
tab in the middle, status bar at the bottom. Opening a database never
changes the file - DataCraft only writes when you ask it to.

![The shell with Bike Shop open: the ribbon, the navigation pane, the Bikes datasheet and the status bar](../images/shell.png)

## The shell at a glance

- **Ribbon.** Five tabs: **File**, **Home**, **Create**, **External Data**
  and **Database Tools**. When a table, query, form or report is active, a
  matching contextual tab appears after them (**Table Tools**, **Query
  Tools**, and so on). A group that no longer fits collapses into one
  overflow button carrying the same commands.
- **Quick access toolbar.** `Save`, `Undo` and `Redo`, next to the title.
  Undo and redo grey out when there is nothing to undo.
- **Navigation pane.** Every object in the database, grouped by kind:
  Tables, Queries, Views, Forms, Reports, Macros, Modules and Linked
  tables. A search field filters the groups; a category selector changes
  how they are grouped. Right-clicking an object offers `Open`, `Design`
  and `Delete`.
- **Document tabs.** One tab per open object. Middle-click closes a tab;
  the tab's context menu closes others, all, or the ones to a side.
- **Status bar.** The current record position, a chip naming the active
  filters, and a message area that keeps recent notices.

Press `F1` at any time for the keyboard shortcut list, or hold `Alt` to
have the ribbon show its key tips.

## Your first look at data

1. Double-click **Customers** in the navigation pane.

The table opens in the datasheet: a header row of field names, the inline
filter row, one row per record, and the asterisk row at the bottom where
the next record goes.

A few things behave differently from a spreadsheet, on purpose:

- **Rows load in windows.** A large table opens from a bounded read and
  loads more as you scroll; the line under the grid says how many rows are
  loaded. `Load all rows` upgrades the tab when you need every row at once.
- **`(NULL)` means no value.** It is not an empty string, and the two stay
  distinguishable everywhere — in filters, exports and expressions.
- **Sorting and filtering live on the column header.** Click a header to
  sort ascending, again for descending, a third time to clear; type in
  the inline filter row under the headers, or open the header menu to sort
  explicitly, freeze the column, filter by a value from that column's own
  list, or open the filter builder.
- **The status bar counts your filters** and removes them again with one
  click.

## Edit, then commit

Editing is staged, not instant:

1. Click a cell in a row and type. `Enter` commits the cell, `Esc`
   abandons it.
2. Edited rows are marked, so you can see what is still pending.
3. Press `Ctrl+S` (`⌘S` on macOS). The **Pending Changes** window shows the
   difference DataCraft is about to write.
4. Choose **Apply Changes**.

The batch is applied as one atomic write: either every change lands, or the
database stays as it was and the edits stay pending. `Discard` closes the
pending window and keeps the staged edits, so you can submit again; `Esc`
discards the current record's staged changes.

On a source that cannot apply a batch atomically — CSV, or a driver that
declares no batches — each cell writes immediately instead, and the same
`Ctrl+S` is not required. Read-only sources keep their cells inert and say
why.

## Close, and come back

`Ctrl+W` closes the document tab; the database stays open until you close
it from the File backstage. The next time you start DataCraft, the **Home**
page lists the databases you had open — paths that no longer exist are
dropped with a notice rather than failing.

## What to try next

- `concepts.md` — what a database, a table, a field and a record are in
  DataCraft's terms, and what the sidecar file is.
- `how-to/design-a-table.md` — fields, properties, indexes and
  relationships.
- `how-to/build-a-query.md` — the QBE grid, and when the SQL window is the
  better tool.
- `how-to/edit-rows.md` — the full editing, undo and clipboard story.

## When something refuses

DataCraft answers a refusal instead of guessing. A source that cannot do
something shows the command greyed out with a reason, and a command that
reaches a boundary reports precisely which one. The verified set of what
each format can do — and what it deliberately cannot — is the
[compatibility matrix](../../../README.md#compatibility-matrix-verified-2026-12-18);
`reference/errors.md` will explain individual messages.
