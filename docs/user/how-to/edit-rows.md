# Edit rows

This page changes data in a datasheet and commits the changes as one
atomic write. It uses the **Bikes** table of the Bike Shop sample.

## Before you start

Open Bike Shop and double-click **Bikes** in the navigation pane. The
datasheet shows one row per bike and, as the last row of the grid, an
asterisk row for the next record.

Editing a row is not a spreadsheet edit: on a Jet/ACE or SQLite source
the changes collect in a pending batch until you commit them. A source
without atomic batches writes each cell as soon as you commit it.

## Change a cell

1. Click a row to make it the current record, then click the cell.
2. Type the new value.
3. Press `Enter` or click another cell to commit the cell. `Esc`
   abandons the edit.

A value the field cannot hold keeps the editor open with a message that
names the field and the reason. An AutoNumber cell is assigned by the
database, so leave it empty on a new record.

## Add a record

1. Click into the asterisk row at the bottom of the grid — the last row
   after the records; in an empty table it sits directly under the
   column headers and filter row.
2. Fill the cells you need; `Tab` moves through them. AutoNumber cells
   stay disabled — the engine assigns the value.
3. Press `Enter` in any cell (or click the `*` row selector) to add the
   record. A required field refuses a blank value instead of storing it;
   on a source with atomic batches the record stages into the pending
   set until you apply the batch.

A table with more than 1 000 rows opens from a bounded window and loads
more as you scroll. That windowed mode is browsing only — no editor or
sort; its inline filter row is available, and confirming a criterion or
choosing **Load all rows** upgrades the tab to the full editable
datasheet.

## Delete a record

1. Open the row selector's context menu (the margin left of the row) and
   choose **Delete**, or press `Del` while the record is selected.
2. Confirm the dialog.

A staged delete keeps the row visibly marked until the batch applies.
Read-only sources disable deletion and name the reason.

## Commit the batch

1. Press `Ctrl+S` (`⌘S` on macOS). When the tab has staged edits this
   opens **Pending Changes**, not the sidecar save.
2. The window lists every change as **Insert**, **Update** or **Delete**.
3. Choose **Apply Changes**.

The batch is one atomic write: either every change lands, or the
database stays as it was and the edits stay pending. A failed apply
keeps the tab unlocked and the pending set intact, so you can correct and
submit again.

**Discard** closes the window and keeps the staged edits — nothing is
lost, and you can submit later. To abandon the current record's staged
changes, press `Esc`; closing the tab drops its uncommitted buffer.

## Undo, redo and clipboard

- **Undo** and **Redo** on the quick access toolbar, or `Ctrl+Z` and
  `Ctrl+Y` (`⌘⇧Z` on macOS). The history covers the last 50 row writes
  of the open database; a schema change or an applied batch clears it.
- **Select** a rectangle with `Shift`+arrows or `Shift`+click; a whole
  column through the header menu; `Ctrl+A` selects everything loaded.
- `Ctrl+C` copies the selection as tab-separated text, ready for a
  spreadsheet. `Ctrl+V` checks the pasted matrix's fit and every value
  against the column kinds before anything changes.
- `Ctrl+D` fills the selection from its top row. `Del` over an extended
  selection clears the cells to `Null`.
- `Shift+F2`, `Alt`+click, a double-click on a read-only cell or the
  cell context menu opens the value viewer. Long text becomes a
  multiline editor; JSON is indented when it parses; binary values show
  a bounded hex view.

## Immediate sources

CSV directories and any driver that declares no atomic batch write each
cell when you commit it; there is nothing to apply with `Ctrl+S`. The
same rules for kinds, required fields and validation still apply, and a
refused cell keeps its editor.

## Tips

- Edits are staged: the toolbar shows pending changes and `Ctrl+S` applies them.
- `Esc` reverts the field first, the record on the second press.
- An empty cell is `Null`, never an empty string; type `""` only when you mean it.
- Undo and redo walk applied writes, not the staged buffer.

## Limits

- Read-only sessions keep the cells inert and name the reason; there is
  no force-edit.
- The history is bounded at 50 row writes and never crosses an applied
  batch or a schema change.
- Staged edits are session state. Closing the tab or the database drops
  them; only **Apply Changes** writes.
- Editing never changes the schema. Fields belong to the design view
  ([Design a table](design-a-table.md)).
- There is no save-on-row-change mode: a batch submits only through
  `Ctrl+S`.

## Same headless

A single-cell or multi-cell edit that should be one undo step uses
`UpdateCells`:

```text
datacraft-cli exec '{"UpdateCells":{"table":"Bikes","edits":[{"row":0,"col":1,"value":{"Text":"Alpine Trail 30"}}]}}' --db bike_shop.mdb
```

The GUI's staged batch is the pair `PreviewWrite` → `ApplyWrite` with the
token the preview returned; `DiscardWrite` drops the preview without
writing. `Undo` and `Redo` are ordinary commands too, so an agent shares
the same history as the window.

## Next

- [Sort, filter and find](sort-filter-find.md) — narrow the rows first.
- [Design a table](design-a-table.md) — change the fields behind the grid.
