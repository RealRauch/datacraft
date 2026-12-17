# Data types

This page lists the field kinds a table can declare, what a cell holds,
and how the datasheet shows it. It is a reference page; the verified
per-format support lives in the
[compatibility matrix](../../../README.md#compatibility-matrix-verified-2026-12-18).

Status: checked against the build of 2026-12-04.

## Field kinds

| Access kind | Holds | Shown as |
| --- | --- | --- |
| **Short Text** | 1–255 characters | The text as typed |
| **Long Text** (Memo) | Long text on memo pages | The text; a viewer opens long values |
| **Byte** | 0–255 | An integer |
| **Integer** | −32 768–32 767 | An integer |
| **Long Integer** | 32-bit signed | An integer |
| **Single** | 32-bit float | A decimal number |
| **Double** | 64-bit float | A decimal number |
| **Decimal** | Fixed point, precision 1–28 and scale 0–precision | The value with its declared scale (a scale-2 value shows `25.50`) |
| **Date/Time** | An OLE date (days since 1899-12-30) | The datasheet's date/time text |
| **Currency** | A scaled 64-bit integer (factor 10⁴) | The amount with up to four decimals, trailing zeros trimmed |
| **AutoNumber** | A 32-bit identity or a replication ID, assigned by the database | The assigned value; never typed |
| **Yes/No** | A boolean, optionally tri-state in the interface | `Yes` or `No`; a `Null` stays distinguishable in the data |
| **OLE Object** | Binary data | `<binary: N bytes>` |
| **Attachment** | Ordered binary sub-records | Its file names, joined on read |
| **Multi-Value** | An ordered list of one scalar kind | The scalar values, joined on read |
| **Complex** | Version-history sub-records | The readable scalar values |
| **GUID** | A 16-byte replication identifier | Its hex form |

## Values

- **`Null` is not an empty string.** `Null` means "no value"; an empty
  text is a value of length zero. Filters, criteria, exports and
  expressions keep the difference, and the datasheet paints `(NULL)` for
  a null cell.
- **AutoNumber values are engine-assigned.** Typing one is refused with
  the field name; a new row leaves the cell empty and the database
  assigns the identity.
- **Kind mismatches are refused.** A text value in a number field answers
  `expected a number value, found a text value`; the cell keeps its
  editor.
- **Required and zero-length rules.** A required field refuses `Null`; a
  text field with zero-length disallowed refuses an empty string.
- **Validation rules and defaults** run on insert and update. A
  validation rule accepts only `True`; a default fills an empty cell on
  insert.

## Display and export

The datasheet's display form is the contract the exports follow:

- A decimal keeps its declared scale; a kind-less context (a computed
  expression, a combo value) keeps the raw form.
- Dates are text in CSV and spreadsheet exports, because the OLE and
  spreadsheet calendars disagree for early dates.
- JSON exports keep typed numbers and booleans, `null` for `Null`, dates
  as the datasheet text, binary as `{"binary": "<hex>"}` and a complex
  cell as an array of its scalars.
- A binary cell shows its byte count; a long text opens in the value
  viewer with a multiline editor where the field is editable.

## Limits

- Multi-value, attachment and complex cells are read-only in this
  release; writing them answers `Unsupported`.
- A `WITHOUT ROWID` SQLite table cannot take rowid-based updates or
  deletes.
- The design window chooses a kind for a **new** field. Changing the kind
  of an existing field is not supported; a full `TableDef`/`FieldDef`
  through the command vocabulary covers it.
- Rich formatting (fonts, colours in a memo), image rendering inside an
  OLE cell, and attachment previews are out of scope.

## Next

- [Expressions and criteria](expressions-and-criteria.md) — how values
  are compared and computed.
- [Design a table](../how-to/design-a-table.md) — the field surface.
