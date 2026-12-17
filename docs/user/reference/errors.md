# Errors and refusals

This page explains the refusals a user is most likely to meet: the text
DataCraft answers, the cause behind it, and the way out. It is a lookup
page, not a compatibility list — the verified boundary lives in the
[compatibility matrix](../../../README.md#compatibility-matrix-verified-2026-12-18).

Status: checked against the build of 2026-12-04.

## How to read a refusal

- A disabled button names its reason in a tooltip. DataCraft does not
  offer a control that cannot work.
- The cell editor keeps the precise reason and the field name, so a
  mistyped value is corrected in place.
- The status bar's message history keeps recent notices, including
  completed operations.
- The CLI prints the reason to stderr and exits with code `2` for a
  refused command (`1` is a usage error, `0` success).
- MCP returns a failed event with a stable machine code beside the
  English text.

A refusal is not a crash: it names the rule, and the operation either did
nothing or stayed pending.

## Opening a database

| What you see | Cause | Remedy |
| --- | --- | --- |
| **Database password** keeps asking | The password is wrong, or the file is not a readable database | Re-enter it; check the path. DataCraft never stores the password |
| `uri scheme "postgres" has no server driver` | A server address was entered | Only local files and `file://` URIs open today; server drivers are planned |
| `not a CSV directory - this driver opens directories of *.csv tables` | A single `.csv` file was opened | Open the folder that contains it, or import the file |
| An Office-encrypted file answers `Unsupported` | RC4 CryptoAPI or AES encryption is outside the reader | Save an unencrypted copy in the source application, then open that |
| `the sidecar belongs to "a", not to "b"` | A `.datacraft` file was copied beside a differently named database | Rename or remove the sidecar; the database still opens without designs |
| A read-only banner and an **Access lock file** fact | Access (or another engine) holds the file | Close Access; the lock file disappears and the next open is writable |
| Excel cells stay inert | Workbooks are read-only by design | Import a sheet into a writable database, or export from it |

A damaged Jet/ACE file still opens when its catalog is readable; the
finding appears under **Integrity check** on **File > Info**.

## Editing rows

| What you see | Cause | Remedy |
| --- | --- | --- |
| `field "Model" does not allow null: the field is required` | A required cell was left empty | Fill the cell or clear the field's **Required** property |
| `text value exceeds the maximum length of 60 characters (found 71)` | The value is longer than the field's size | Shorten it, or raise the field size in the design view or command |
| `autonumber field "Id" is engine-assigned; user-provided values are rejected` | A value was typed into an AutoNumber cell | Leave the cell empty; the database assigns the identity |
| `expected a number value, found a text value` | The cell holds a value of the wrong family | Type a value of the declared kind |
| `validation rule failed: ...` | The row breaks the field's own rule | Correct the value; the rule is shown in the message |
| `write into "ServiceOrders": column "BikeId" = 9 references "Bikes"."Id" — no parent row carries that value` | A declared relationship has no matching parent key | Use an existing key or create the parent row first; `Null` passes |
| `A submission is in flight - apply or discard it first` | A pending batch is still applying | Wait for **Apply Changes** to finish |
| `no database is open` | A command ran before an open | Open a database first |
| A database is already open | A second open was attempted | Close the current database, then open the other one |

A failed **Apply Changes** leaves the database untouched and every edit
pending, so nothing is lost and the batch can be corrected.

## Schema edits

| What you see | Cause | Remedy |
| --- | --- | --- |
| `duplicate table name "Customers"` / `duplicate field "Name"` | Object names are case-insensitive | Choose a name not in use |
| `adding required field "Code" to a table with rows is not supported - existing rows would need a default value` | A required field cannot be backfilled automatically | Add it as optional, fill the rows, then mark it required |
| A unique index refuses an insert or update | Another row already carries the value | Change the value, or use a duplicates-allowed index |
| `alter table ...` refuses a drop or rewrite | The driver supports only part of the schema surface | Use a driver that supports the operation; SQLite and Jet differ here |
| A design control is disabled with a reason | The source declares no schema alteration | Use a writable Jet/ACE or SQLite database, or the import path |

## Import and export

| What you see | Cause | Remedy |
| --- | --- | --- |
| `...: the target file already exists` | The export or copy target is taken | Choose a new file name; DataCraft never overwrites a target |
| `row N: M values for K fields` | A CSV row does not match the header's arity | Fix the row in the source, then import again |
| Undecodable bytes in a CSV | The file is not UTF-8, UTF-16 with BOM or Windows-1252 | Re-save it in one of those encodings |
| A workbook refuses because of the row ceiling | The table exceeds Excel's single-sheet capacity | Use `.ods`, which has no such ceiling |
| `row N, field "X": ...` on export | A value has no representation in the target format | Change the value, or choose another format |
| Import refuses the target name | Import creates a table; the name already exists | Choose a new table name |

## Queries and expressions

| What you see | Cause | Remedy |
| --- | --- | --- |
| `writes stay on the command bus` | A write statement was typed into the SQL window | Use the datasheet or an edit command; the SQL window is read-only |
| A criteria form answers `unsupported` | The dialect knows that form but does not execute it; it never degrades to equality | Rewrite with the supported comparisons, `Like` and AND |
| A multi-statement SQL entry refuses | The window runs exactly one `SELECT`/`WITH` | Run one statement at a time |
| An expression parse failure | The expression syntax or a function is outside the dialect | Check the field references and the quoted literals |

## Maintenance

| What you see | Cause | Remedy |
| --- | --- | --- |
| **Compact Database** is disabled | Jet3, a password-protected file, an Access lock or a non-Jet source | Close Access, remove the password, or use a Jet4/ACE file |
| `salvage ... unsupported` on SQLite or CSV | Those drivers have no salvage path | Use a Jet4/ACE source |
| Salvage refuses the rescued-copy target | The target already exists | Choose a new path; the source is never modified |
| A report or table export says the target exists | The chosen file is taken | Pick a new name |

## When a refusal looks wrong

Copy the exact text, note the source family and the action, and compare
it with the matrix row and its evidence in
[COMPATIBILITY.md](../../COMPATIBILITY.md). A refusal that contradicts a
verified row is a bug worth reporting; a refusal that contradicts a
handbook sentence means the sentence is wrong.

## Next

- [Limitations](limitations.md) — the deliberate boundaries, without
  the error text.
- [Files and the sidecar](files-and-sidecar.md) — what appears next to
  a database.
