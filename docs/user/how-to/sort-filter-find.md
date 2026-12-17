# Sort, filter and find

This page narrows a datasheet down and locates values without changing
the stored data. It uses the **Bikes** table of the Bike Shop sample.

## Before you start

Open Bike Shop and double-click **Bikes**. Sorting and filtering change
the view, never the table: close the database or reopen the table and
the original order is back.

A table with more than 1 000 rows opens in the windowed browse mode.
The windowed grid carries the same inline filter row; confirming a
criterion or choosing **Load all rows** upgrades the tab to the full
editable datasheet.

## Sort a column

1. Click the column header. The first click sorts ascending, the second
   descending, the third clears the sort.
2. For an explicit choice, open the header's menu and choose **Sort
   Ascending**, **Sort Descending** or **Clear Sort**.

The header shows a caret in the sorted direction, and hovering it names
the state. The datasheet sorts on one column at a time; choosing a
different column replaces the order. `Null` values sort first ascending
and last descending, following the datasheet's total order.

## Filter a column

The datasheet shows an inline filter input directly under every column
header, aligned with its column.

1. Type a criterion in the input under the column and press `Enter` (or
   click another field) to apply it.
2. Clear the input and press `Enter` to remove that column's filter.

For the full criterion syntax and the advanced paths, open the column
header's menu and choose **Filter…**:

1. Enter a criterion in **Filter criteria**, for example `> 100` on a
   number column or `Like "A*"` on a text column.
2. Choose **Apply Filter**.

The header marks a filtered column, and the status bar counts the active
filters. Choose **Clear Filter** in the dialog, clear the inline input, or
open the status bar's filter chip to remove one filter or **Clear all
filters**.

![A datasheet sorted by price and filtered to one frame size, with the filter chip in the status bar](../images/sort-filter.png)

Criteria are combined with AND. The supported comparison forms are
`=`, `<>`, `<`, `<=`, `>`, `>=` and `Like`; `Like` uses `*` for any run,
`?` for one character and `#` for one digit. A form the dialect cannot
express answers precisely instead of matching silently.

## Pick values from the column

1. Open the column header's menu and choose **Filter by Value…**.
2. Pick one of the listed values, or **`(Blanks)`** where the column
   contains a `Null`.

The list holds the column's distinct rendered values, deduplicated and
ordered like the datasheet, bounded at 100 entries. A truncated list says
so; narrow the column with a criterion to reach a value beyond it. The
blank entry appears only when a `Null` cell exists.

## Build a filter

1. Open a column header's menu and choose **Filter Builder**.
2. In **Builder**, add conditions with **Add condition**; each row picks
   a column, an operator and a value.
3. Read the parenthesized preview, then choose **Apply**.

**Text** switches the same window to the raw criteria. The builder never
runs a draft: a criterion it cannot serialize keeps the window open with
the precise reason. The sort line at the bottom sets the same
single-column sort as the header menu.

## Find and replace

1. At the bottom of the datasheet choose **Find and Replace…**.
2. Enter the text to find and, for a replacement, **Replace with**.
3. Choose **Match case**, **Whole field** or a **Column** scope if you
   need them; the default searches every text and memo column.
4. Choose **Replace All**.

Only the visible rows are searched — filters and sort apply. A
replacement is a text edit, so it never coerces a rendered number back
into text. On a source with atomic batches the matches stage into the
tab's pending set: proof them, then `Ctrl+S` applies them as one batch.
On an immediate source the replacements run as one `UpdateCells` command.

## Tips

- Click a header to cycle ascending, descending and clear.
- Type in the inline filter row for quick per-column filters; `Enter`
  confirms, clearing the input removes that column's filter.
- `Null` sorts first ascending and last descending.
- Open the status-bar chip to remove one filter or all of them.
- Find and replace works on the visible rows; filters narrow the scope.

## Limits

- Filters and sorts are session state. They are never written into the
  database, and reopening the table starts unfiltered.
- The datasheet sorts one column at a time. Multi-key orders belong to a
  saved query (the later **Build a query** page).
- Filter by value lists rendered values, not raw storage values; the
  datasheet's display rules decide what a value looks like.
- Find and replace touches text and memo columns only.
- A filter never reduces the table for an export: exports always carry
  the whole table in storage order
  ([Import and export](import-and-export-tables.md)).

## Same headless

The header menu dispatches the same view commands:

```text
datacraft-cli exec '{"SetTableSort":{"table":"Bikes","field":"Price","order":"descending"}}' --db bike_shop.mdb
datacraft-cli exec '{"SetTableFilter":{"table":"Bikes","field":"Model","criteria":"Like \"A*\""}}' --db bike_shop.mdb
datacraft-cli exec '{"ClearTableFilters":{"table":"Bikes"}}' --db bike_shop.mdb
```

`FilterByValue` takes the rendered value (or `null` for blanks), and
`UpdateCells` carries a replacement set.

## Next

- [Edit rows](edit-rows.md) — commit staged changes.
- **Build a query** (a later page) — save a multi-key order and a
  reusable filter.
