# Open a database

This page opens every source DataCraft reads: a Jet/ACE database, a SQLite
file, a directory of CSV files or an Excel workbook. It uses the shipped
Bike Shop sample, so nothing depends on a file you have to invent.

## Before you start

DataCraft opens a source read-only until you issue a write. Opening reads
the catalog and a bounded window of rows; it does not repair, lock or
change the file.

Which source families can be read, written or only looked at is the
[compatibility matrix](../../../README.md#compatibility-matrix-verified-2026-12-18)'s
job. This page only says how to open them.

## Open from the File tab

1. Choose **File**, then **Open**. When no database is open, the backstage
   is already showing.
2. Enter a path in the **Database path** field, or browse to one:
   - **Browse…** opens the file picker, filtered to database files and
     Excel workbooks (`.mdb`, `.accdb`, `.sqlite`, `.sqlite3`, `.db`,
     `.xlsx`, `.xlsm`, `.xls`, `.xlsb`).
   - **Browse Folder…** picks a directory of CSV files. A directory is
     the database; each `*.csv` file inside it is a table.
   - A `file://` URI opens exactly like its path equivalent.
3. Choose **Open Database**.
4. The window title changes to the database name and format, and the
   shell appears. Choose **Samples**, then **Bike Shop**, for the same
   result without a path.

The last databases you opened are listed on **Home**; a path that no
longer exists is dropped with a notice instead of failing.

## What opens

| Source | What DataCraft sees |
| --- | --- |
| **Jet/ACE** (`.mdb`, `.accdb`) | Tables, fields, rows and relationships; native queries execute when they stay inside the qualified dialect; native forms, reports, macros and VBA are listed read-only |
| **SQLite** (`.sqlite`, `.sqlite3`, `.db`) | Tables, the file's own views (read-only), foreign keys, indexes and triggers |
| **CSV directory** | One table per `*.csv` file; the header row names the columns; each write rewrites that one file |
| **Excel workbook** (`.xlsx`, `.xlsm`, `.xls`, `.xlsb`) | Every non-empty sheet as a table; the first row names the columns; values only, and always read-only |

A `.datacraft` sidecar next to the database loads automatically. It holds
the forms, reports, queries and views DataCraft owns; it is not part of
the database file.

## Passwords and read-only sessions

- **Password-protected Jet/ACE.** DataCraft asks for the password. It is
  used for the session and not stored. A wrong password answers precisely;
  cancelling leaves nothing open.
- **Jet3 files** open read-only.
- **Excel workbooks** are always read-only.
- **An Access lock file** (the `.ldb`/`.laccdb` beside the database)
  opens the database read-only until the lock is gone. **File > Info**
  names the lock file.
- **A damaged file** still opens when the catalog is readable; the health
  finding is carried as a fact instead of a late query error.

## Tips

- Opening never writes: keep the original and open it directly.
- The backstage's Samples page opens a shipped database in one click.
- A CSV directory imports with one delimiter and one encoding; the preview names both before anything is written.
- Recent databases reopen from the backstage's Home page.

## Limits

- A single `.csv` file is not a database. Open the folder that contains
  it, or import the file into an open database.
- Linked tables are listed read-only with their target; nothing is
  resolved, dialled or checked.
- Native Access form and report definitions are not decoded. They appear
  as names, not as editable designs.
- Office-encrypted Jet/ACE files (RC4 CryptoAPI or AES) and
  password-protected workbooks answer a precise refusal.
- Server sources do not ship yet. A `postgres://` or `http://` entry
  answers that no server driver exists; only local files open today.

## Same headless

The **Open Database** button dispatches the `OpenDatabase` command:

```text
datacraft-cli open "C:\samples\bike_shop.mdb" --json
datacraft-cli open "C:\db\shop.mdb" -p "secret" --json
```

An MCP client sends the same object through `dispatch`:

```json
{"OpenDatabase":{"path":"C:/samples/bike_shop.mdb","password":null}}
```

A `file://` entry travels as a source specification:
`{"OpenDatabase":{"path":"","source":{"Uri":"file:///C:/samples/bike_shop.mdb"}}}`.

## Next

- [First steps](../getting-started/first-steps.md) — the shell after an open.
- [Edit rows](edit-rows.md) — change data and commit it.
- [Compact and salvage](compact-and-salvage.md) — tidy or rescue a file.
