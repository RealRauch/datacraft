# BACKLOG_ARCHIVE.p155.md — Shard (Phase 155, append-only)

> Created 2026-12-09T20:53 — home for item blocks archived in the context of Phase 155 (rotation: last active phase, H14/34.2).
> Contains: items archived during Phase 155. Header is write-once — never edited.

---

### [x] M180 — No checkable usability rulebook: the design review is aesthetic-only, so usability gaps are found by accident and cannot be scheduled — 🟡
- **Location:** `docs/UI-GUIDELINES.md` (new), `docs/UI-DESIGN-REVIEW.md`, `crates/datacraft-ui/tests/guidelines.rs` (new structural guard), `docs/ARCHITECTURE.md` §12 and `AGENTS.md` §9 (one-line wiring each).
- **Problem:** The UI review protocol measures aesthetics only (density, typography, spacing) and the reference discipline names Microsoft's Access support documentation as the single idea source. Usability — keyboard paths, focus after an action, edit safety, error honesty, empty states, degraded results — has no rule set, so gaps are found by accident during a live pass, cannot be cited in a finding and cannot be scheduled. Microsoft publishes no Office design guideline for the core of a database application; the publicly usable sources are the Office Add-ins design guidance, the Windows/Win32 UX guidelines, the Microsoft Writing Style Guide and Fluent 2, which must be distilled into our own checkable rules instead of being quoted.
- **Approach:** Write `docs/UI-GUIDELINES.md` as a 36-rule distillate in seven clusters (task and navigation, commanding, keyboard and focus, data entry and edit safety, feedback and errors, density and empty states, accessibility) with a fixed provenance tag per rule (`[MS-OFFICE]`, `[MS-WINDOWS]`, `[ACCESS-DOC]`, `[OBSERVED]`, `[HOUSE]`), a mandatory `Check:` line and a source list with the date each page was read. Extend `UI-DESIGN-REVIEW.md` to two axes: aesthetic findings keep the three questions and are labelled aesthetic, usability findings cite a rule id, and the severity scale gains `blocking`. Guard the structure mechanically in `crates/datacraft-ui/tests/guidelines.rs` (unique and stable ids, tag from the fixed set, `Check:` plus `Source:`/`Observed:` present, every id cited in the review exists, every matrix surface maps to a UI module, at most 40 rules). A desk pass over the seven surface groups fills the matrix — `met` only with evidence (test name or code path), `gap` with `file:line` and a one-line reproduction — and files every gap as its own item. No pixel parity, no Microsoft assets, no token change, no new dependency.
- **Acceptance:** The guideline file carries 36 numbered rules, each with a provenance tag and a check; the guard test is RED before the file exists and green after it lands; `UI-DESIGN-REVIEW.md` carries no usability finding without a rule id; the traceability matrix covers all seven surface groups with evidence or a filed item; every gap the desk pass finds exists as an open backlog item; canonical verification set green; the phase changes no UI code.
- **Found:** Usability discussion with the maintainer, 2026-12-07 (no public Office core-UI guideline exists; the usable sources are add-in, Windows, writing and Fluent 2 guidance).
- **Packaged:** phase 155 (2026-12-07).
- **Order (2026-12-07):** phase 155 is worked directly after phase 150 and before phases 151–154 — documentation plus one test, no code collision with the storage stretch, and the usability matrix exists earlier. Phase and step numbers stay unchanged; only the working order moves.
- **Done:** delivered in phase 155 (close 48c5762): guard test 111654e, 36-rule rulebook 213574c, two-axis protocol 8a18c19, desk pass e783783; gaps filed as M181, M182, L91 and L92, R30 stays with M174

---

### [x] L87 — Refresh stale Honest gaps entries in docs/BENCHMARKS.md after phases 140 and 144 — 🟢
- **Location:** `docs/BENCHMARKS.md` ("Honest gaps", items 3 and 5, lines 369–381).
- **Problem:** Items 3 and 5 in the "Honest gaps" section still reflect pre-phase-140/144 state — citing compact at `~6.7x` with `L66` "not yet activated" and describing filter/join cells as un-indexed stage-1 shadow materialization — contradicting the 140.5 (2.6x compact) and 144.3 (28.3 ms 1M filter, 9.27 ms 1M join) benchmark records above.
- **Approach:** Update items 3 and 5 in `docs/BENCHMARKS.md` to match the 140.5 and 144.3 results and accurately name the remaining gaps (general probe joins without WHERE narrowing, write throughput, cold open/RAM).
- **Acceptance:** No contradiction remains between the top benchmark tables and the "Honest gaps" section of `docs/BENCHMARKS.md`.
- **Found:** Post-phase-144 review, 2026-12-06.
- **Packaged:** phase 152 (2026-12-07, step 152.4).
- **Done:** delivered in 152.4 (25ef5c8): honest-gap items 3, 5 and 6 rewritten to the 144.3/140.5/152.4 measurements

---

### [x] M184 — Inline fix: catalog() scanned every page for TDEFs after the store went on-demand (1M open 521 ms) — 🟡
- **Location:** `crates/datacraft-jet/src/jet/catalog.rs` (`catalog`, `scan_tdef_pages`).
- **Problem:** `catalog()` validated table entries by scanning every file page for the TDEF type. With the whole-file buffer that was cheap; with the phase-152 page store it re-read the file at open - the first 1M measurement was 521 ms end-to-end.
- **Fix:** A catalog table row's `Id` is its TDEF page, so each candidate is now validated on that one page (`is_tdef_page`). `scan_tdef_pages` stays for the salvage walk. 1M open fell to 89 ms before the health cap and to 59 ms after it.
- **Found:** 152.4 benchmark, inline-fix lane (released step, same code scope, ~10 lines, Low).
- **Verification:** `cargo test --workspace` green; benchmark 152.4 in `docs/BENCHMARKS.md`.
- **Done:** inline fix delivered in 152.4 (25ef5c8); see the step note

---

### [x] M173 — On-demand Jet PageStore with bounded buffer pool and deferred health scan — 🟡
- **Location:** `crates/datacraft-jet/src/jet/reader.rs` (`Jet4TableReader`), `crates/datacraft-jet/src/port_adapter.rs` (`open`), `crates/datacraft-jet/src/port_health.rs` (`inspect`), and `crates/datacraft-jet/src/jet/crypto.rs`.
- **Problem:** `Jet4Port::open` reads the entire `.mdb`/`.accdb` into a single `Vec<u8>` via `std::fs::read`, decrypts every page up front, and runs a full linear page-type scan in `port_health::inspect`. At 1M rows this causes ~66 ms pure open latency (vs. 2.6 ms in DAO) and ~205 MB working-set RAM.
- **Approach:** Introduce an on-demand random-access `PageStore` backed by a file handle and a bounded page buffer pool (e.g., LRU/Clock cache) with per-page RC4 decryption on cache miss (`db_key ^ page_no`). Keep header/catalog validation synchronous at open while making the full page-type health scan bounded/lazy or off-path (preserving snapshot honesty).
- **Acceptance:** 1M cold open latency approaches DAO parity (~2–5 ms excluding CLI startup) and idle open working-set RAM drops to a few megabytes; encrypted Jet3/Jet4/ACE reads, evil-input bounds, and health-fact contracts remain green.
- **Found:** Jet vs. DAO performance review, 2026-12-06.
- **Packaged:** phase 152 (2026-12-07).
- **Done:** delivered in phase 152 (close 964ba91): page store ce5278e, benchmark 25ef5c8; idle open 5.3/7.1/7.2 MB, 1M open 73.4 -> 64.1 ms; residual MSysQueries scan stays open as M183

---

### [x] M174 — Usage-map-guided Jet table reads, true row windowing, and cached per-page live-row prefix sums — 🟡
- **Location:** `crates/datacraft-jet/src/port_adapter/rows.rs` (`read_rows`), `crates/datacraft-jet/src/jet/reader.rs` (`read_table`), `crates/datacraft-jet/src/jet/index_lookup.rs` (`live_rows`), and `crates/datacraft-jet/src/jet/writer_rows.rs` (`row_location`).
- **Problem:** `read_rows(table, range)` decodes the entire table across all file pages `1..page_count` before slicing `data.rows[start..end]`, so datasheet windows pay O(N) decode cost. Similarly, `row_location` and `live_rows` scan all file pages linearly instead of following the table's used map or cached per-page live counts.
- **Approach:** Walk only pages owned by the table (via its used-page map with safe fallback when shifted/incomplete), count only live slot flags (`raw & 0x8000 == 0`) to skip pages before `range.start`, decode only slots inside `range`, and maintain a cached per-table `(page_no, cumulative_live_rows)` index invalidated on write for O(log P) `row_location` and `live_rows` resolution.
- **Acceptance:** Windowed `read_rows` decodes only the requested window (verified by tests and benchmarks); `row_location`, `live_rows`, complex columns, deleted slots, and shifted usage-map windows (`M165`) stay exact.
- **Found:** Jet vs. DAO performance review, 2026-12-06.
- **Packaged:** phase 152 (2026-12-07).
- **Done:** delivered in phase 152 (close 964ba91): usage-map page walk ce5278e, windowed reads 7ec7a16, benchmark 25ef5c8

---

### [x] M171 — Jet in-place dirty-page writes with temporary rollback journal instead of whole-file clone and rewrite — 🟡
- **Location:** `crates/datacraft-jet/src/port_adapter/writes.rs` (`with_writer`), `crates/datacraft-jet/src/jet/writer.rs` (`Jet4Writer`), `crates/datacraft-jet/src/jet/pages.rs` (`PageStore::materialize`, `Source::Decrypted`), `crates/datacraft-jet/src/jet/crypto.rs` (`encrypt_file` versus the per-page RC4 the read path already uses), `crates/datacraft-jet/src/jet/reader.rs` (`live_counts` cache), `crates/datacraft-jet/src/port_adapter.rs` (`open`), `crates/datacraft-jet/src/port_lock.rs` (M59 refusal), new `crates/datacraft-jet/src/jet/journal.rs`.
- **Problem:** Every write commit in `Jet4Port::with_writer` clones the entire database buffer twice in RAM (`reader.materialize()` plus the writer's own buffer), re-encrypts every page via `encrypt_file`, writes a complete copy via `atomic_write::write_replacing`, and reloads `ComplexCatalog` + `collect_tables`. Peak resident memory is therefore ~2x the file size plus the catalog: a 2 GB `.accdb` (Access's own ceiling) needs ~4 GB free per commit, and every commit rewrites tens to hundreds of megabytes. The read path has been page-bounded since phase 152; this is the last whole-file consumer in the Jet backend and the only path where a database larger than the free RAM aborts the process instead of answering.
- **Approach:** Track dirty pages in `Jet4Writer` and persist a commit in place with a crash-safe rollback journal (`<db>.datacraft-journal`): header with magic, version, page size, original file length and a page-0 fingerprint, plus the pre-images of the dirty pages, `sync_all()`; then encrypt only the dirty pages (`db_key ^ page_no`, the same transform `PageStore` already undoes) and write them at their page offsets, `sync_all()`; advance the page-0 tail counter word per `FORMAT-JET.md`; unlink the journal as the single commit point. On `open`, before reading page 0, restore a matching journal (pre-images plus truncate to the original length) and unlink it; a journal whose header or page-0 fingerprint does not match the file answers a precise refusal and is never applied. Invalidate the derived per-table caches (`live_counts`, page counts) instead of reloading the catalog for row-only writes, and keep the M59 lock-file refusal ahead of every write.
- **Acceptance:** Crash-recovery kill tests between the journal fsync, a partial page write and the final fsync leave a byte-identical (sha256) database after the next open; a clean commit leaves no journal file behind; the DAO oracle accepts files written this way; encrypted Jet4/ACE writes decrypt per page and stay DAO-readable; a 1 000-row batch on a 100k file peaks at O(dirty pages), measured and recorded in `docs/BENCHMARKS.md`, with 100k/1M insert throughput moving toward DAO; a foreign or mismatched journal never mutates the database.
- **Found:** Jet vs. DAO performance review, 2026-12-06; sharpened 2026-12-09 after the files-larger-than-RAM review - the peak is 2x the file size today, the read path is already page-bounded, and the per-page encryption the journal path needs already exists.
- **Gate:** High (bit-for-bit storage behaviour and crash safety) - the journal format and the recovery path need the human gate before implementation.
- **Packaged:** phase 153 (2026-12-07).
- **Done:** phase 153.1/153.3, commit 42e8305; journal recovery/encryption/lock contracts in `jet/journal/tests.rs` and `jet_journal_commit`, DAO open-test accepts the in-place output, `docs/BENCHMARKS.md` §153.3 records the footprint (page-backed writer remains M186)

---

### [x] M172 — Index-backed uniqueness/orphan validation and buffered batch writes in Jet4Port and Jet4Writer — 🟡
- **Location:** `crates/datacraft-jet/src/port_adapter/rows.rs` (`check_unique`, `check_batch_unique`, `check_orphans`, `write_row_ops`), `crates/datacraft-jet/src/jet/writer_tables.rs` (`insert_row`), and `crates/datacraft-jet/src/jet/writer_indexes.rs`.
- **Problem:** `check_batch_unique` reads the entire table via `read_rows(0..usize::MAX)` and scans all rows linearly for every batch op (`O(N * Batch)` — ~100M comparisons for 1k inserts into 100k rows). `check_orphans` re-reads the entire parent table per row in a batch. Inside `Jet4Writer`, `insert_row` re-decodes TDEF, free/used maps, and repacks usage-map and index leaf pages on every single row.
- **Approach:** Probe physical unique indexes in `O(log N)` plus a batch-local `HashSet` for uniqueness checks; validate parent references via parent index probes or a single cached parent key set per batch; keep decoded TDEF and usage maps in memory across `write_row_ops`, reuse page-bulk packing for pure insert batches, and group index leaf mutations per target leaf page so each affected leaf is decoded, sorted, and encoded once per batch.
- **Acceptance:** Uniqueness, orphan, and cascade contracts remain identical; `bench.ps1` 100k indexed and index-free batch insert throughput improves markedly (recorded in `docs/BENCHMARKS.md`) and DAO oracle accepts written trees.
- **Found:** Jet vs. DAO performance review, 2026-12-06.
- **Packaged:** phase 153 (2026-12-07).
- **Done:** phase 153.2/153.3, commit 42e8305; batch key sets, index probes, TDEF/map caches, `jet_batch_unique` plus the existing uniqueness/orphan/cascade suites; insert throughput recorded in `docs/BENCHMARKS.md` §153.3

---

### [x] F33 — Inline fix: writer.rs crossed the 500-line gate after phase 153 — 🟢
- **Location:** `crates/datacraft-jet/src/jet/writer.rs`, `crates/datacraft-jet/src/jet/writer/map_rows.rs`.
- **Problem:** the local PowerShell line count reported the file below 500, but the CI gate (`wc -l`, binding) counted 501 after rustfmt expanded the phase-153 additions; the hygiene job failed on the pushed phase commit.
- **Fix:** moved `map_row` into the existing `writer/map_rows.rs` impl (writer.rs 501 -> 464), re-ran fmt/clippy and the Jet suite.
- **Found:** phase-153 CI run 48421034644 (hygiene gate), 2026-12-09.
- **Done:** commit cf6d641 (phase-153 CI follow-up)

---

### [x] M175 — Index-probe equality joins in native_exec and range pushdown in run_sql_shadow — 🟡
- **Location:** `crates/datacraft-query/src/native_exec.rs`, `crates/datacraft-query/src/native_exec/join.rs`, `crates/datacraft-core/src/core.rs`, `crates/datacraft-core/src/core/sql.rs` (only `simple_equality` is pushed today), `crates/datacraft-core/src/core/index_narrow.rs`, and `crates/datacraft-jet/src/port_adapter/rows.rs` (`read_matching_rows`).
- **Problem:** Phase 144 (`M164`) accelerated `QJoin` via WHERE-clause range pushdown (`a.id <= 100`), but equality joins without a selective WHERE predicate on the large table (e.g. small table `b` joined to 1M table `a` on `b.id = a.id`) still materialize the full 1M table. `run_sql_shadow` pushes only `simple_equality`, never `simple_range` (complementary to `L86`'s unreferenced-table pruning), and `native_exec` materializes both join sides. The `MAX_JOINED_ROWS` guard caps the join result, never the source bytes that were read to build it.
- **Approach:** Allow `native_exec` (or core's native-query driver) to drive equality joins from the smaller/already-narrowed side and probe the indexed partner table via `read_matching_rows` instead of full materialization; wire `simple_range` narrowing into `run_sql_shadow` alongside `simple_equality`; reuse the existing `index_narrow` seam rather than a second predicate parser.
- **Acceptance:** An equality join between a small table and an indexed large table without a WHERE filter on the large table probes through the index without scanning the full large table - proven by the existing `PageStore::reads` test seam, where the read count follows the index path and the matching rows, not the table's page count; shadow-SQL single-table range queries use `read_range_rows`; all join/SQL contract tests and benchmarks stay green.
- **Found:** Post-phase-144 code review, 2026-12-06; sharpened 2026-12-09 after the files-larger-than-RAM review - pushdown narrows what is materialized, it does not yet remove materialization.
- **Packaged:** phase 154 (2026-12-07).
- **Done:** in 2aab6cb (step 154.1)

---

### [x] L85 — native_exec join helper still carries #[allow(clippy::too_many_arguments)] after the phase-138 UI cleanup — 🟢
- **Location:** `crates/datacraft-query/src/native_exec/join.rs:107` (the suppressed join helper).
- **Problem:** The phase-138 decomposition removed every `too_many_arguments` suppression from the UI, but the query crate still suppresses one: the join helper takes the left/right sources, key columns, selected columns and limits as loose parameters. It is the last library-side god-call signature named at the phase-138 checkpoint.
- **Approach:** Group the operands and join keys into a small `JoinInputs`/`JoinSpec` struct (or split the hash-build and probe phases), then delete the allow; the join contract tests stay the guard.
- **Acceptance:** No `#[allow(clippy::too_many_arguments)]` remains in crate library code (test helpers and examples excepted); `native_exec` join contracts and the benchmarks stay unchanged.
- **Found:** Phase 146.2 checkpoint review, 2026-12-06.
- **Packaged:** phase 154 (2026-12-07, step 154.2).
- **Done:** in 657130c (step 154.2)

## ✅ Done Index

> One-liner per completed item (details above).

- M180 — No checkable usability rulebook: the design review is aesthetic-only, so usability gaps are found by accident and cannot be scheduled — done (delivered in phase 155 (close 48c5762): guard test 111654e, 36-rule rulebook 213574c, two-axis protocol 8a18c19, desk pass e783783; gaps filed as M181, M182, L91 and L92, R30 stays with M174)
- L87 — Refresh stale Honest gaps entries in docs/BENCHMARKS.md after phases 140 and 144 — done (delivered in 152.4 (25ef5c8): honest-gap items 3, 5 and 6 rewritten to the 144.3/140.5/152.4 measurements)
- M184 — Inline fix: catalog() scanned every page for TDEFs after the store went on-demand (1M open 521 ms) — done (inline fix delivered in 152.4 (25ef5c8); see the step note)
- M173 — On-demand Jet PageStore with bounded buffer pool and deferred health scan — done (delivered in phase 152 (close 964ba91): page store ce5278e, benchmark 25ef5c8; idle open 5.3/7.1/7.2 MB, 1M open 73.4 -> 64.1 ms; residual MSysQueries scan stays open as M183)
- M174 — Usage-map-guided Jet table reads, true row windowing, and cached per-page live-row prefix sums — done (delivered in phase 152 (close 964ba91): usage-map page walk ce5278e, windowed reads 7ec7a16, benchmark 25ef5c8)
- M171 — Jet in-place dirty-page writes with temporary rollback journal instead of whole-file clone and rewrite — done (phase 153.1/153.3, commit 42e8305; journal recovery/encryption/lock contracts in `jet/journal/tests.rs` and `jet_journal_commit`, DAO open-test accepts the in-place output, `docs/BENCHMARKS.md` §153.3 records the footprint (page-backed writer remains M186))
- M172 — Index-backed uniqueness/orphan validation and buffered batch writes in Jet4Port and Jet4Writer — done (phase 153.2/153.3, commit 42e8305; batch key sets, index probes, TDEF/map caches, `jet_batch_unique` plus the existing uniqueness/orphan/cascade suites; insert throughput recorded in `docs/BENCHMARKS.md` §153.3)
- F33 — Inline fix: writer.rs crossed the 500-line gate after phase 153 — done (commit cf6d641 (phase-153 CI follow-up))
- M175 — Index-probe equality joins in native_exec and range pushdown in run_sql_shadow — done (in 2aab6cb (step 154.1))
- L85 — native_exec join helper still carries #[allow(clippy::too_many_arguments)] after the phase-138 UI cleanup — done (in 657130c (step 154.2))
