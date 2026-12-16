# BACKLOG_ARCHIVE.p157.md — Shard (Phase 157, append-only)

> Created 2026-12-17T00:04 — home for item blocks archived in the context of Phase 157 (rotation: last active phase, H14/34.2).
> Contains: items archived during Phase 157. Header is write-once — never edited.

---

### [x] M187 — Batch writes to a table without a primary key fail on the second insert with an empty-key violation — 🟡
- **Location:** `crates/datacraft-jet/src/port_adapter/rows_validation/keys.rs` (`KeySets::key_tuple`, `KeySets::check`).
- **Problem:** `key_tuple` returns `Some(vec![])` when the table-level primary key is empty, so the first batch insert stores an empty tuple in `key_set` and the next insert reports `the primary key values [] violate the primary key (unique index)` even though the table has no key. Found while setting up the phase-154 Jet join probe test on keyless tables (switching the test tables to explicit primary keys sidestepped it).
- **Approach:** Return `None` from `key_tuple` when `self.key.is_empty()` (guard in `check`/`insert`/`remove`), matching the single-row `check_row_against_key` early return; pin a batch insert into a keyless table with two rows.
- **Acceptance:** A `write_row_ops` batch with multiple inserts into a table without a primary key succeeds and persists every row; keyed uniqueness and composite-key contracts stay unchanged.
- **Found:** Phase 154.1 test setup (`port_adapter_tests.rs`), 2026-12-16.
- **Packaged:** phase 157 (2026-12-16, step 157.1)
- **Done:** done in e1c6d84 (fix(jet): the key-set guard fabricates no empty tuple, 157.1); RED pin fcc9852

---

### [x] L94 — CSV and XLSX materialize the whole source at open with no size guard - an oversized file aborts instead of refusing precisely — 🟢
- **Location:** `crates/datacraft-csv/src/table_io.rs` (`read_table_text`, `parse_records`), `crates/datacraft-csv/src/lib.rs` (`rows_of`), `crates/datacraft-xlsx/src/lib.rs` and `crates/datacraft-xlsx/src/sheet.rs` (the sheet read at open).
- **Problem:** CSV reads the file with `std::fs::read`, decodes it to a `String` and parses every record into `Vec<Vec<String>>` (2-4x the file size); XLSX loads every sheet at open into `Vec<Vec<FieldValue>>`. Neither path has a budget, and a failed allocation aborts the process - the user sees a crash rather than a locatable reason, contrary to the precise-error rule.
- **Approach:** Grow the buffers through `try_reserve` so a failed reservation becomes a `PortError::OpenFailed` naming the file, the size and the budget; add a preflight on the file size against a documented core constant with one reason string all four clients render. No streaming rewrite: the port contract reads `RowRange` over a fully parsed set.
- **Acceptance:** A CSV/XLSX above the budget answers the same locatable refusal on the bus, in the UI, in the CLI and in MCP; files below the budget behave byte-identically to today; the reason names the file, its size and the limit; no fixture is touched.
- **Found:** files-larger-than-RAM review, 2026-12-09.
- **Packaged:** phase 157 (2026-12-16, step 157.2)
- **Done:** done in 3f31626 (feat(drivers): the source-size budget refuses oversized sources, 157.2); RED pin 9e9da15

---

### [x] L93 — ARCHITECTURE 13 phase mapping stops at phase 113 - 42 delivered phases have no row — 🟢
- **Location:** `docs/ARCHITECTURE.md` §13 (phase mapping table).
- **Problem:** The table's last row is `113 - Multilevel Index Split`; phases 114–155 (documentation truth pass, handbook, coverage, index/compact work, relational-database brief, lookups, the usability rulebook) are absent, although 114.3 recorded a mapping update for phases 79–113 only. A reader asking what a recent phase delivered finds nothing in the architecture map and must open the progress archive.
- **Approach:** Backfill the missing rows from the archived phase blocks, coarse one line per phase in the established `Phase - Name | delivers` shape, and add the boundary rule that each phase gate appends its row (the same operational fix the phase-155 checkpoint records for the §8 checkpoint).
- **Acceptance:** §13 carries one row per delivered phase through 155 (111 stays the deferred row with M167); every new row matches its archived block; the phase gate's documentation step names the §13 row as part of its scope.
- **Found:** ADR-12 write-up in phase 152.1, 2026-12-09.
- **Packaged:** phase 157 (2026-12-16, step 157.3)
- **Done:** done in 33a487d (docs: backfill the phase mapping through 155 and bind it to the gate, 157.3)

## ✅ Done Index

> One-liner per completed item (details above).

- M187 — Batch writes to a table without a primary key fail on the second insert with an empty-key violation — done (done in e1c6d84 (fix(jet): the key-set guard fabricates no empty tuple, 157.1); RED pin fcc9852)
- L94 — CSV and XLSX materialize the whole source at open with no size guard - an oversized file aborts instead of refusing precisely — done (done in 3f31626 (feat(drivers): the source-size budget refuses oversized sources, 157.2); RED pin 9e9da15)
- L93 — ARCHITECTURE 13 phase mapping stops at phase 113 - 42 delivered phases have no row — done (done in 33a487d (docs: backfill the phase mapping through 155 and bind it to the gate, 157.3))
