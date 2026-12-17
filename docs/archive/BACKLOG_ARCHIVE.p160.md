# BACKLOG_ARCHIVE.p160.md — Shard (Phase 160, append-only)

> Created 2026-12-17T20:27 — home for item blocks archived in the context of Phase 160 (rotation: last active phase, H14/34.2).
> Contains: items archived during Phase 160. Header is write-once — never edited.

---

### [x] M185 — Shadow SQL and QBE load whole tables into memory - stream windows into a temp-file engine instead — 🟡
- **Location:** `crates/datacraft-core/src/core/sql.rs` (`run_sql_shadow`, the `sources` vector), `crates/datacraft-query/src/sql_engine.rs` (`Connection::open_in_memory`, `materialize`, `run_sql`), `crates/datacraft-query/src/sql_types.rs` (the materialized source shape), `crates/datacraft-core/src/core/mod.rs` (`run_query`), `crates/datacraft-query/src/query_engine.rs`.
- **Problem:** `run_sql_shadow` collects `Vec<(TableDef, Vec<Vec<FieldValue>>)>` for every referenced table and file-owned view and then copies it into a throwaway in-memory SQLite (`Connection::open_in_memory`). Peak resident memory is the sum of the referenced tables plus SQLite's own copy of them, so a statement over a table larger than the free heap aborts the process on allocation instead of answering. QBE takes the same shape (`run_query(&def, source, &rows)`), and `distinct_values`, filter/sort and export read `0..usize::MAX` for the same reason. The `MAX_JOINED_ROWS` guard caps the join result, never the source bytes.
- **Approach:** Replace the materialized-source argument with a source the engine fills window by window through the existing `RowRange` reads (`WINDOW_ROWS`, 200 rows), and open the shadow database as a temp file (temp dir, deleted on drop) with a bounded `cache_size` and `temp_store = FILE`. Keep every pinned semantic: M36 Currency unscaled, complex cells as display text, ragged rows refused, M170 index errors propagated, L86 unreferenced-table pruning. The native-SQLite path is untouched - that engine already works on disk.
- **Acceptance:** A 1M-row `SELECT` runs with a resident peak independent of the table size (measured, `docs/BENCHMARKS.md`); a table larger than a set heap budget still answers; the shadow-SQL and QBE contract suites stay green; the temp database is removed on drop and after a failed statement; `Connection::open_in_memory` no longer appears in the shadow path.
- **Distinct from M176:** M176 caches across sessions (persistent, fingerprinted mirror); this item changes only how a single statement is loaded.
- **Found:** files-larger-than-RAM review, 2026-12-09.
- **Packaged:** phase 158 (2026-12-16, steps 158.1–158.3)
- **Done:** done (phase 158, commit d420477; windowed `WindowRows` seam with 200-row windows, temp-file shadow database with bound cache and cleanup contracts, QBE/distinct/export/UI migrated, 1M SELECT peak 10.8 MB, BENCHMARKS 158.3, canonical gates green with coverage 96.358 %)

---

### [x] M186 — Page-backed Jet writer image so a commit's peak extra memory is O(dirty pages) — 🟡
- **Location:** `crates/datacraft-jet/src/jet/writer.rs` (the `Jet4Writer::file` Vec), `crates/datacraft-jet/src/port_adapter/writes.rs` (`write_session`, `changed_pages`), `docs/BENCHMARKS.md` §153.3.
- **Problem:** Phase 153 (M171) removed the reader's second full materialization and whole-file re-encryption, and the rollback journal holds only pre-images (O(dirty pages)). The writer session still owns one full decrypted read-modify-write image, so a 1000-row batch on the 5.28 MB 100k file peaks at ~21.7 MB (the ~4.2 MB larger file moves the peak by ~5.1 MB, one working image). The literal M171 target "peak = O(dirty pages)" is therefore not claimed yet.
- **Approach:** Back `Jet4Writer::file` with a page provider over the open reader (dirty-page overlay plus a bounded read cache), so untouched pages are never materialized; the changed-page diff then becomes the overlay itself. Keep the journal, the per-page encryption and the tail counter unchanged.
- **Acceptance:** A 1000-row batch on the 100k class peaks under a documented bound that does not grow with the file size (measured via `bench.ps1 cli-insert-ram` at 10k/100k/1M) while every existing journal/index/cascade contract and the DAO acceptance stay green.
- **Found:** phase 153.3 benchmark re-measurement, 2026-12-09 (`docs/BENCHMARKS.md` §153.3).
- **Packaged:** phase 159 (2026-12-16, steps 159.1–159.3)
- **Done:** done (phase 159, commit d420477; page-backed `PageImage` overlay with dirty-page diff, untouched pages never materialized, 1000-row batch peak 18.3 MB at 100k and 1M, journal/index/cascade/ACE contracts green, BENCHMARKS 159.3)

---

### [x] M183 — 1M open still pays a structural page scan for MSysQueries (no usage map) - ~40 ms of ~50 ms — 🟡
- **Location:** `crates/datacraft-jet/src/jet/catalog.rs` (native-query read), `crates/datacraft-jet/src/jet/reader.rs` (`page_counts` fallback), `crates/datacraft-jet/src/port_adapter.rs` (open).
- **Problem:** Phase 152 made the reader memory-bounded (idle open 5.3/7.1/7.2 MB at 10k/100k/1M), but the 1M open still takes ~50 ms of work: `MSysQueries` carries no usable used-pages map in engine-written files, so its rows are found by a page-owner scan over ~12 400 pages. The 10k/100k opens are ~0.6/8 ms.
- **Approach:** Decide between (a) a lazy native-query load (the snapshot names that queries materialise on first access - a product/snapshot change), (b) the ADR-12 page directory persisting the owner page lists with the fingerprint, so 154.3 closes it, or (c) a shared per-session owner index (fixes repeat scans, not the first). Record the choice in an ADR before building.
- **Acceptance:** 1M cold open work falls to the low single-digit milliseconds (end-to-end well under 20 ms) with identical native-query and snapshot results; benchmarks re-measured in `docs/BENCHMARKS.md`; the chosen option is recorded.
- **Found:** 152.4 benchmark re-measurement, 2026-12-09.
- **Packaged:** phase 160 (2026-12-16, steps 160.1–160.3)
- **Done:** done (phase 160, commit d420477; ADR-13 records correcting the shifted usage-map window interpretation instead of lazy load/cache/index, 1M open 15.37 ms end-to-end under 20 ms with identical native-query and snapshot results, bounded reader test, BENCHMARKS 160.3)

## ✅ Done Index

> One-liner per completed item (details above).

- M185 — Shadow SQL and QBE load whole tables into memory - stream windows into a temp-file engine instead — done (done (phase 158, commit d420477; windowed `WindowRows` seam with 200-row windows, temp-file shadow database with bound cache and cleanup contracts, QBE/distinct/export/UI migrated, 1M SELECT peak 10.8 MB, BENCHMARKS 158.3, canonical gates green with coverage 96.358 %))
- M186 — Page-backed Jet writer image so a commit's peak extra memory is O(dirty pages) — done (done (phase 159, commit d420477; page-backed `PageImage` overlay with dirty-page diff, untouched pages never materialized, 1000-row batch peak 18.3 MB at 100k and 1M, journal/index/cascade/ACE contracts green, BENCHMARKS 159.3))
- M183 — 1M open still pays a structural page scan for MSysQueries (no usage map) - ~40 ms of ~50 ms — done (done (phase 160, commit d420477; ADR-13 records correcting the shifted usage-map window interpretation instead of lazy load/cache/index, 1M open 15.37 ms end-to-end under 20 ms with identical native-query and snapshot results, bounded reader test, BENCHMARKS 160.3))
