# DataCraft benchmarks - family A against DAO (phase 103, item M134; re-measured 106.6, 113.3, 117.3, 140.5, 144.3, 152.4, 154.4, 158.3, 159.3 and 160.3)

> Status: first measured delivery 2026-11-27 (phase 103, step 103.3), re-measured
> 2026-11-29 (106.6, indexed writes and compaction), 2026-12-01 (113.3, the
> multilevel index compact), 2026-12-02 (117.3, the compact after the delete
> correction), 2026-12-06 (140.5, the page-bulk compact and the 1M class),
> 2026-12-06 (144.3, index descent and probe joins), 2026-12-09 (152.4,
> the on-demand page store and the windowed reads; 153.3, the in-place page
> commits and batch validation), 2026-12-16 (154.4, equality-join probing
> and range pushdown) and 2026-12-17 (158.3, windowed shadow SQL and
> temp-file engine; 159.3, the page-backed writer overlay; 160.3, the 1M
> open after the shifted usage-map window correction) - the later sections
> say which record they replace.
> Instrument: `tools/dao-oracle/bench.ps1` (method + harness in one place;
> the DAO-oracle README documents the black-box ground rules — timing is
> own observation, clean-room discipline untouched).
> This is an honesty and target-metric instrument (roadmap §18), never a
> marketing surface. Every number carries its environment; a mixed
> scoreboard is the expected outcome.

## Method (roadmap §18 controls)

- **Family A, engine level:** DataCraft headless over the shipped
  `datacraft-cli` (release build) against `DAO.DBEngine.120` COM
  automation — the phase-49 oracle stack — on the same machine against
  the same generated Jet4 `.mdb` files. Both sides pay their client
  stack: DataCraft numbers include process start or the persistent
  `repl` JSON-RPC round-trip; DAO numbers include the PowerShell COM
  marshaling. Neither side is corrected.
- **Fixtures:** generated deterministically at bench time by
  `bench.ps1 gen` (never committed — only the recipe is tracked):
  table `a` (id LONG primary-indexed, idx LONG indexed, val TEXT(50);
  wide adds extra TEXT(255)), table `b` (100 join rows), the saved
  `QJoin` equality-join query, and the index-free insert table `c`.
- **Statistics:** N = 10 runs per point, median + p25/p75. Insert
  throughput is one timed block of 1000 rows (`rows_per_s`).
- **Warm file cache is the documented default** (not cleanly
  enforceable on Windows). No other load ran during the measurements.
- **Environment (captured by `bench.ps1 env`, travels with every
  number):** DAO/ACE engine version 16.0 · Windows 10.0.26200 · AMD
  Ryzen 5 3600X · 16 GB RAM · power plan **Energiesparmodus
  (Power Saver)** — recorded as-is; a re-run on the balanced plan is
  expected to move absolute numbers, not the ranking.
- **Benchmarks never run in CI** (runner variance); the harness is
  Windows-local, PowerShell 5.1-compatible, no dependencies.

## 139.4 re-measurement (2026-12-06) — index lookup, bottom-up compact, 1M boundary

Same machine/environment as above; N = 10 (the 1M compact cell is a measured
refusal, see below). The index-assisted equality narrowing (139.1/139.2) is
active for datasheet filters, native-query sources and the shadow-SQL
materialization. The 1M tree's lower interiors use the engine's short entry
form, so the lookup falls back to a correct full leaf walk: the filter cell
stays close to the earlier 2,377 ms and the join stays client-bound.

| Point | DAO median | DataCraft median |
| --- | --- | --- |
| 10k filter (`idx = 42`) | 1.17 ms | 21.79 ms |
| 10k join (`QJoin`) | 1.31 ms | 10.89 ms |
| 10k compact | 20.40 ms | 926.14 ms |
| 100k filter | 7.44 ms | 214.85 ms |
| 100k join | 1.51 ms | 136.78 ms |
| 100k compact | 141.26 ms | **2 406.89 ms** (bottom-up build; 15 495.74 ms incremental in 113.3) |
| 1M filter | 109.96 ms | 2 155.07 ms |
| 1M join | 1.45 ms | 1 216.98 ms |
| 1M compact | 1 504.42 ms | **refused** — `usage map: map page 20 is full` (H65) |

The bottom-up build (139.3) collects the `(values, page, slot)` tuples while
the compact writes each row, sorts the key entries once per index, emits the
leaves with their chain links, then builds each interior level from the
children's last-key separators until one root remains. At 100k it is
**6.4× faster** than the incremental path and the engine accepts the result
(`oracle.ps1 open-test`), and a post-compact `SELECT ... WHERE idx = 42`
returns the same 1 000 rows. The `BULK_INDEX_ROWS_MAX = 200 000` threshold
kept larger tables on the incremental path at that point; the 1M compact
itself was refused by the usage-map window, filed as H65.

## 140.5 re-measurement (2026-12-06) — page-bulk compact and the 1M class

Same machine/environment; N = 10. This record replaces the compact cells
(only) of 139.4; the 10k/100k/1M filter and join cells stand unchanged and
stay tracked by M164.

| Point | DAO median | DataCraft median | Ratio |
| --- | --- | --- | --- |
| 10k compact | 20.40 ms | 64.01 ms | 3.1x |
| 100k compact | 141.26 ms | 375.90 ms | 2.7x |
| 1M compact | 1 504.42 ms | 3 855.85 ms | 2.6x |

p25/p75 (DataCraft): 10k 63.09/64.87, 100k 367.95/385.73, 1M 3 781.76/3
875.81 ms. The 1M cell replaces the 139.4 refusal.

What changed (phase 140, items H65 + M162, ADR-10):

- **Usage maps (140.1).** A map row that grows past 512 bytes moves onto
  its own page owned by page 0; the TDEF dword follows it and `start_page`
  stays 0, so the full history survives. The 1M table's bitmaps now fit
  without a `start_page` window shift.
- **Page-bulk rows (140.4).** Each source row is decoded once into
  `StorageValue`, encoded once, and pages are filled in memory and written
  once (one map update per page) instead of one page search and rewrite per
  row. The bottom-up index builder consumes the returned row pointers.
- **Index packing (140.4).** The leaf/interior packing loops encoded a
  probe page after every appended entry (O(n²)); they now size entries
  against the page's entry capacity and encode each final page once.

The default verification stays the independent full read-back compare of
names, field counts, every row value and every relationship before the
atomic swap (73 ms of the 100k cell). `oracle.ps1 open-test` accepts the
100k and 1M outputs (7 TableDefs each); DAO reads `COUNT(*)` = 100 000 /
1 000 000, `WHERE idx = 42` = 1 000 / 10 000 rows (same as the sources),
and a DAO `CompactDatabase` rewrites both outputs successfully.

## 144.3 re-measurement (2026-12-06) — index descent, compressed entries and probe joins

Same machine/environment; N = 10. This record replaces the filter and join
cells of 139.4/140.5.

Root causes found (all verified against the engine-written 1M benchmark):

- The engine prefix-compresses every index entry after a page's first one.
  The reader compared those suffixes as full keys, so the datasheet seam on
  `idx = 42` returned 29 of the 10 000 rows (one per leaf that starts at the
  key).
- `DetectingPort` forwarded only `read_rows`/`row_count`, so the composed
  clients (UI, CLI, MCP) never reached the index at all.
- `live_row` rescanned the table per matching pointer (O(entries x pages):
  182 s for 10 000 rows on the 1M file).
- The native join materialized both full sides; the `a.id <= 100` criterion
  now narrows the driving table through the index.

| Point | DAO median | 139.4 median | 144.3 median |
| --- | --- | --- | --- |
| 10k filter (`idx = 42`) | 1.17 ms | 21.79 ms | 4.14 ms |
| 10k join (`QJoin`) | 1.31 ms | 10.89 ms | 3.72 ms |
| 100k filter | 7.44 ms | 214.85 ms | 13.22 ms |
| 100k join | 1.51 ms | 136.78 ms | 3.24 ms |
| 1M filter | 109.96 ms | 2 155.07 ms | **28.31 ms** |
| 1M join | 1.45 ms | 1 216.98 ms | 9.27 ms |

p25/p75 (144.3, DataCraft): 10k 3.92/4.35 filter, 3.40/4.30 join; 100k
12.98/13.51 and 3.05/3.73; 1M 27.81/28.80 and 9.20/9.58. Result counts were
checked against the source (`idx = 42` = 10 000 rows, `QJoin` = 100 rows).

## 152.4 re-measurement (2026-12-09) — on-demand page store, windowed reads and the open cost

Same machine/environment (DAO 16.0 · Windows 10.0.26200 · Ryzen 5 3600X ·
16 GB · Power Saver), N = 10. Phase 152 replaced the whole-file buffer with a
bounded 512-page store (per-page RC4, page 0 pinned) and made datasheet reads
windowed. The CLI start baseline is 9.26 ms (`cli-startup`), so the open column
shows the pure open work.

| Point | DAO median | prior record | 152.4 median |
| --- | --- | --- | --- |
| 10k open | 2.39 | 9.39 (103) | 11.91 |
| 100k open | 2.07 | 14.76 (103) | 18.93 |
| 1M open | 1.96 | 73.40 (103) | **64.13** |
| 10k filter (`idx = 42`) | 1.17 | 4.14 (144.3) | **2.37** |
| 100k filter | 7.44 | 13.22 (144.3) | **7.83** |
| 1M filter | 109.96 | 28.31 (144.3) | 65.90 |
| 10k join (`QJoin`) | 1.31 | 3.72 (144.3) | **2.53** |
| 100k join | 1.51 | 3.24 (144.3) | **2.57** |
| 1M join | 1.45 | 9.27 (144.3) | **2.95** |
| 10k full scan | 55.8 | 25.8 (103) | 25.00 |
| 100k full scan | 592.2 | 265.6 (103) | 250.43 |

p25/p75 (152.4, DataCraft): open 11.85/12.19, 18.57/19.03, 60.93/72.70;
filter 2.29/2.63, 7.20/8.35, 64.30/66.67; join 2.14/2.59, 2.44/2.75,
2.83/3.38. Result counts unchanged (`idx = 42` = 100/1 000/10 000,
`QJoin` = 100).

**Idle-open RAM** (the reader only: `repl --db`, 700 ms settle, no query):
**5.3 / 7.1 / 7.2 MB** at 10k/100k/1M. The 103 record's working set after
open + one scan was 8.6 / 26.8 / **205.1 MB**; the same cell now measures
8.9 / 24.1 / 157.4 MB, where the 1M number is the materialized 1M-row
result, not the reader.

**Reading the open cell.** The 1M open work dropped from ≈66 ms to ≈55 ms
(73.40 → 64.13 end-to-end) and the reader's memory no longer scales with the
file. The remaining 1M cost is one structural pass: `MSysQueries` has no
usable usage map in engine-written files, so its rows are found by a
page-owner scan (~40 ms of the 55 ms), plus the bounded 1024-page health
probe. The 10k/100k opens are ≈2.7/9.7 ms of work. A persisted page
directory (ADR-12) or a lazy native-query load is the recorded way to close
the rest (M183).

**Reading the filter cells.** The index path is unchanged, but the store no
longer keeps the file in RAM: `idx = 42` at 1M touches ~10 000 distinct data
pages, each now read on demand, so the cell moves 28.31 → 65.90 ms — still
faster than DAO's 109.96 ms and the price of the 205 → 7 MB footprint. The
10k/100k cells improved (2.37/7.83) because the lookup itself is unchanged
and the smaller tables fit the cache. The join improved at every size
(2.95 ms at 1M, 144.3: 9.27) because the driving side is narrowed before the
windowed read.

## 153.3 re-measurement (2026-12-09) — in-place page commits, batch validation

Same machine/environment (DAO 16.0 · Windows 10.0.26200 · Ryzen 5 3600X ·
16 GB · Power Saver), release build, 1000-row batches, three runs per cell
(the median is reported). Phase 153 commits only the changed pages through a
rollback journal (M171) and replaces the per-operation table scans with one
key-set build plus index probes and writer-scoped TDEF/map caches (M172).

| Point | DAO median (rows/s) | prior record (106.6) | 153.3 median (rows/s) |
| --- | --- | --- | --- |
| 10k index-free insert (`c`) | 10 955 | 2 578 | **5 964** |
| 10k indexed insert (`a`) | 8 758 | 1 931 | **4 223** |
| 100k index-free insert (`c`) | 11 438 | 1 367 | **6 612** |
| 100k indexed insert (`a`) | 8 358 | 504 | **1 666** |

The index-free cells improve 2.3–4.8× and the indexed cells 2.2–3.3×; the
remaining gap is the incremental per-row B-tree descent/split (the M172
"group leaf mutations per target page" remainder, M186).

**Write-session footprint** (`cli-insert-ram`, one 1000-row batch, peak
working set of the persistent CLI session): **16.6 MB** at 10k (1.25 MB file)
and **21.7 MB** at 100k (5.28 MB file). The ~4.2 MB larger file moves the peak
by ~5.1 MB — one decrypted working image, not the former two (reader
materialization plus a second writer clone). The journal pre-images and the
changed-page buffers are O(dirty pages); the writer's single read-modify-write
image stays file-sized until the page-backed writer lands (M186), so the
literal "peak = O(dirty pages)" target is not yet claimed.

The DAO oracle accepts the in-place output end to end: `oracle.ps1
open-test` returns `OK: accepted (9 TableDefs)` and `SELECT COUNT(*)` returns
the expected row count on a fixture copy written through the new commit path.
The focused contracts are `jet_journal_commit`, `jet_batch_unique`,
`jet/journal/tests.rs` and the existing indexed-write/cascade suites (all
green in the canonical set).

## 154.4 re-measurement (2026-12-16) — equality-join probing and range pushdown

Same machine/environment (DAO 16.0 · Windows 10.0.26200 · Ryzen 5 3600X ·
16 GB · Power Saver), N = 10, release build, the three generated fixtures
under `%TEMP%\datacraft-bench-152` and a fresh DAO pass in the same session.
The CLI start baseline is 8.70 ms (`cli-startup`). Phase 154 drives native
equality joins from the smaller or criteria-narrowed side and probes an
indexed larger partner through `read_matching_rows`; a partner no larger than
the driving rows is scanned once (the QJoin shape: 100 narrowed rows against
the 100-row partner). Shadow-SQL single-table range queries now narrow
through `read_range_rows`; the equality filter path is unchanged. The Jet
page-read contract (`a_native_join_probes_a_large_indexed_table_without_scanning_it`)
proves the 24,000-row join reads fewer than half the pages of a full scan.

| Point | DAO median (same session) | prior record (152.4) | 154.4 median |
| --- | --- | --- | --- |
| 10k open | 1.99 | 11.91 | 11.89 |
| 100k open | 2.32 | 18.93 | 18.70 |
| 1M open | 2.78 | 64.13 | 61.06 |
| 10k filter (`idx = 42`) | 1.21 | 2.37 | 3.01 |
| 100k filter | 8.77 | 7.83 | 8.02 |
| 1M filter | 127.29 | 65.90 | **62.12** |
| 10k join (`QJoin`) | 1.43 | 2.53 | 3.00 |
| 100k join | 1.65 | 2.57 | 3.70 |
| 1M join | 1.50 | 2.95 | 3.71 |

p25/p75 (154.4, DataCraft): open 10.31/12.23, 18.04/18.76, 60.54/62.05;
filter 2.85/3.14, 7.90/8.25, 62.05/62.53; join 2.92/3.09, 3.19/3.91,
3.50/3.90. Result counts unchanged (`idx = 42` = 100/1 000/10 000, `QJoin`
= 100). **Reading the join cells.** The absolute shift against the 152.4
record is environment drift, not a query-path regression: the pre-154 binary
rebuilt from `f8db46d` and measured on the same machine/time reads 3.05 /
3.44 / 3.86 ms for the same three join cells, so 154.4's 3.00 / 3.70 / 3.71
sit inside that noise band. The first post-154 measurement without the
equal-size scan decision (`4.79 ms` at 10k, parallel noise aside) showed why
that guard exists; the fixed driver choice keeps the 152.4 QJoin behaviour
while the large-partner probe removes the full materialization from the
unfiltered join shape. The remaining QJoin gap to DAO is the per-query
envelope plus the nested join loop over the two 100-row sets, not index or
page work. The other cells move within their earlier bands; the 1M filter
improves slightly on the 152.4 record while the filter/join paths stay small
on the narrowed sets. Idle-open memory, write throughput and compact numbers
are unchanged from the 153.3 record (phase 154 touches neither the reader
buffer nor the writer).

## 158.3 measurement (2026-12-17) - windowed shadow SQL and temp-file engine

Same machine/environment as above; release build; the generated fixtures
under `%TEMP%\datacraft-bench-152`. `cli-select-ram` runs
`SELECT COUNT(*) AS n FROM a` in one persistent CLI repl session and reports
the process peak working set; the shadow engine streams bounded
`WINDOW_ROWS` windows into a temp-file SQLite database with a bounded cache.

| Point | Peak working set |
| --- | --- |
| 10k rows | 7.0 MB |
| 100k rows | 10.5 MB |
| 1M rows | 10.8 MB |

The 100× table growth from 10k to 1M moves the transient peak by under 4 MB
(process baseline included), versus a whole-table materialization that
would scale with row count. The temp file is removed on success, on a failed
statement and on a failed source read (`shadow_cleanup` contract); QBE,
distinct values, export and the datasheet's explicit upgrade share the same
windowed seam (`query_engine::run_query_windows`, `distinct_values_windows`,
`export_table_windows`).

## 159.3 re-measurement (2026-12-17) - page-backed writer overlay

Same machine/environment; release build; `cli-insert-ram` one 1000-row batch
into table `c` on scratch copies of the generated fixtures. Phase 159 backs
`Jet4Writer` with a page provider and a dirty-page overlay: untouched pages
are never materialised, the changed-page diff is the overlay, and the
journal, per-page encryption and page-0 tail counter stay unchanged.

| Point | 153.3 peak | 159.3 peak |
| --- | --- | --- |
| 10k (0.61 MB file) | 16.6 MB | 15.8 MB |
| 100k (4.86 MB file) | 21.7 MB | 18.3 MB |
| 1M (51.22 MB file) | not measured | 18.3 MB |

The ~46 MB larger 1M file moves the peak by 0.0 MB against 100k: commit
memory is O(dirty pages), independent of file size. The overlay contract
pins that only the touched page is fetched and diffed
(`the_overlay_fetches_and_diffs_only_dirty_pages`,
`appended_pages_diff_without_a_preimage`), and the full Jet suite
(journal, index, cascade, ACE round-trips) stays green.

## 160.3 re-measurement (2026-12-17) - 1M open after the owner-page fix

Same machine/environment; N = 10; release build; `cli-open` on the generated
fixtures `%TEMP%\datacraft-bench-152`. ADR-13 §22: a shifted per-table
usage-map window marks the owner page only and is no longer treated as an
implicit owned prefix; the TDEF row-count validation keeps the full-scan
fallback for incomplete maps.

| Point | 154.4 median | 160.3 median |
| --- | --- | --- |
| 10k open | 11.89 ms | 9.85 ms |
| 100k open | 18.70 ms | 14.90 ms |
| 1M open | 61.06 ms | **15.37 ms** |

p25/p75 (160.3, DataCraft): 9.42/10.15, 14.29/14.99, 14.79/16.26 ms. The
CLI startup baseline is 8.70 ms, so the 1M open work drops from ~52 ms to
~6.7 ms end to end at 15.37 ms - under the 20 ms target with identical
native-query and snapshot results. The bounded caller contract
`a_shifted_window_does_not_scan_pages_below_its_start` pins fewer than 80
page reads on a shifted window where the old reader walked every page below
`start_page`.

## Results (medians in ms; p25/p75 in the harness output)

### Cold open (file → catalog; `*_open`)

| Class | DAO OpenDatabase | CLI end-to-end | CLI minus startup |
|---|---|---|---|
| 10k narrow | 2.26 | 9.39 | ≈ 2.2 (startup 7.20) |
| 10k wide | 2.25 | 9.61 | ≈ 2.4 |
| 100k narrow | 2.02 | 14.76 | ≈ 7.6 |
| 100k wide | 2.22 | 16.37 | ≈ 9.2 |
| 1M narrow | 2.57 | 73.40 | ≈ 66 |

Read: the pure open work is comparable at 10k and grows mildly to 100k
(catalog + health check + facts). The DAO column pays only COM
marshaling; the CLI column pays a full process start — the third
column is the honest comparison and shows parity at 10k.

### Full scan (`*_scan`, MoveNext loop vs one shadow-engine SELECT)

| Class | DAO | DataCraft CLI |
|---|---|---|
| 10k narrow | 55.8 | 25.8 |
| 10k wide | 54.6 | 30.9 |
| 100k narrow | 592.2 | 265.6 |
| 100k wide | 581.0 | 307.9 |
| 1M narrow | 5 883.6 | 2 715.5 |

Read: DataCraft decodes ~2× faster than the DAO COM loop at both sizes
— the row decode is in-process Rust against the same file.

### Filtered query on an indexed field (`idx = 42`; `*_filter`)

| Class | DAO OpenRecordset | DataCraft shadow SQL |
|---|---|---|
| 10k narrow | 1.59 | 23.6 |
| 10k wide | 1.52 | 26.5 |
| 100k narrow | 8.19 | 230.2 |
| 100k wide | 8.30 | 262.2 |
| 1M narrow | 173.5 | 2 377.4 |

Read (103 record): **Access wins, as the roadmap predicted** — the shadow
engine materializes the whole table before filtering while the engine uses
its B-tree. Windowed reads (phase 101) bound the datasheet path and phase
106 gave DataCraft real index trees, but these Jet4 filter/join cells still
measure the shadow engine's materialization; the native SQLite index path
(phase 98) is a different source family.

### Join query (`QJoin`, equality inner join + WHERE; `*_join`)

| Class | DAO | DataCraft native exec |
|---|---|---|
| 10k narrow | 2.22 | 14.3 |
| 10k wide | 2.27 | 17.1 |
| 100k narrow | 2.15 | 142.5 |
| 100k wide | 2.29 | 170.1 |
| 1M narrow | 2.19 | 1 419.3 |

Read: Access wins; the native-exec join materializes FROM tables
before the hash-free equality join, while the engine drives the
primary index. Same target metrics as the filtered row.

### Insert throughput (1000 rows, `rows_per_s`; index-free table `c`)

| Class | DAO AddNew (transaction) | DataCraft journal batch |
|---|---|---|
| 10k narrow | 8 551 | 5 330 |
| 10k wide | 7 131 | 4 718 |
| 100k narrow | 8 234 | 4 800 |
| 100k wide | 8 752 | 4 796 |
| 1M narrow | 9 311 | 3 633 |

Read: same order of magnitude; DAO is ~1.6–1.8× ahead. The DataCraft
number pays the wire round-trip, the preview materialization and the
verified atomic swap. **Boundary note (2026-11-27):** at phase 103 the
batch writes into a table whose Jet index B-tree grew multi-page were
refused by the M15 boundary — the insert points therefore ran on the
index-free table `c`. The indexed cells live in the 106.6 section
below; the note stays for the 103 record's context.

### Compact (`*_compact`; DAO rewrites to a fresh file, DataCraft swaps in place)

| Class | DAO CompactDatabase | DataCraft CLI |
|---|---|---|
| 10k narrow | 20.2 | 93.2 |
| 10k wide | 21.5 | 105.7 |
| 100k narrow | 143.3 | 636.8 |
| 100k wide | 167.8 | 744.9 |
| 1M narrow | 1 621.8 | 10 894.9 |

Read: DataCraft compact pays the full read-everything/write-verified
path plus a process start per run (the CLI number includes startup ≈
7–10 ms and the in-place swap; DAO rewrites to a separate file). All five
cells of this table were measured in the 103 run; the 106.6 section
re-measures the 10k/100k narrow cells after the index work.

### RAM footprint (host process working set after open + one scan)

| Class | DataCraft CLI working set |
|---|---|
| 10k narrow | 8.6 MB |
| 100k | 26.8 MB |
| 1M | 205.1 MB |

The DAO counterpart would be the COM host process (PowerShell +
accessibility of the engine in-proc) — not comparable as a process
number; recorded as an open cell with the caveat.

## 106.6 re-measurement (2026-11-29, m139) — the indexed-write cells

The M139 index B-tree landed (106.1–106.5), so the harness gained the
indexed-insert points (`dao-insert-indexed` / `cli-insert-indexed` — the
same 1000-row batch against table `a`, whose `id` carries the primary
index and `idx` a duplicates-allowed index). Ids are run-unique (epoch
band + pid-scoped band of 1000). Environment unchanged (DAO 16.0,
Windows 10.0.26200, Ryzen 5 3600X, 16 GB, Power Saver). Read-side
numbers re-measured on the same session where noted; the 103 record
stays the reference for the 1M full-scan cells (windowed reads in phase
101 changed the datasheet path, not the full-scan measurement).

### Indexed insert throughput (1000 rows, `rows_per_s`; NEW cells)

| Class | DAO AddNew (transaction) | DataCraft journal batch |
|---|---|---|
| 10k narrow | 5 575 | 1 931 |
| 10k wide | 5 771 | 1 986 |
| 100k narrow | 4 344 | 504 |
| 100k wide | 6 963 | 399 |

Read: **indexed batch writes work on both engines and stay in the same
order of magnitude** — the gap cell of phase 103 is filled. DataCraft
pays the wire round-trip, the preview materialization, the verified
atomic swap and the incremental B-tree book (descend, split,
separator patch per moved boundary key — no per-insert tree rebuild).
Against the index-free points below, indexing costs ≈ 25 % (10k) on the
DataCraft side and ≈ 9–13 % on the DAO side.

### Index-free insert (re-measured, same session)

| Class | DAO | DataCraft |
|---|---|---|
| 10k narrow | 6 095 | 2 578 |
| 100k narrow | 7 905 | 1 367 |

### Read-side re-measurement (10k/100k narrow; medians in ms)

| Point | DAO | DataCraft | 103 record (same cells) |
|---|---|---|---|
| 10k scan | 58.3 | 26.4 | 55.8 / 25.8 |
| 10k filter | 1.24 | 23.7 | 1.59 / 23.6 |
| 10k join | 1.89 | 12.9 | 2.22 / 14.3 |
| 100k scan | 582.8 | 268.2 | 592.2 / 265.6 |
| 100k filter | 9.12 | 220.2 | 8.19 / 230.2 |
| 100k join | 1.64 | 136.0 | 2.15 / 142.5 |
| wide 10k scan | 55.6 | 31.7 | 54.6 / 30.9 |
| wide 100k scan | 588.5 | 300.4 | 581.0 / 307.9 |

Read: within run-to-run variance of the 103 numbers — no read-path
regression from the write-path work (the row encoder change only
affects rows DataCraft writes; the fixtures are engine-written).

### Compact (106.6 re-measurement)

| Class | DAO CompactDatabase | DataCraft CLI |
|---|---|---|
| 10k narrow | 34.2 | 1 904.9 |
| 10k wide | 22.9 | 1 586.9 |
| 100k narrow | 151.0 | **refused** (M140) |

Read (106.6, 2026-11-29 — historical): the 100k narrow compact answered the
documented precise refusal — the two-level B-tree ceiling (≈241 interior
entries ≈97k rows per indexed column) was reached while the compact rebuilt
the `id`/`idx` trees; the file stayed untouched (the verified atomic swap
never replaces on failure). The 10k cells stayed functional but paid the new
incremental B-tree rebuild: 1 904.9 ms at 10k narrow against 93.2 ms in the
103 record (≈20×), the measured price of maintaining real index pages. M140
owned the third level; 113.3 below records the closure.

## 113.3 re-measurement (2026-12-01, M140) — compact past the old ceiling

The interior split generalized (113.1) and its deep contracts landed
(113.2), so the 100k compact that refused at the two-level ceiling now
succeeds. Same environment (DAO 16.0, Windows 10.0.26200, Ryzen 5 3600X,
16 GB, Power Saver); release build, one run (the point is the ceiling, not
a distribution).

| Cell | Result |
|---|---|
| `cli_compact` 100k narrow | 15 495.74 ms |
| Engine verdict on the compacted file | `open-test` OK (7 TableDefs) |
| Row count through the engine | `SELECT COUNT(*) FROM a` = 100 000 |
| Tree shape | three levels (root interior → interiors → leaves) |

Read: the ≈97k ceiling is gone — DataCraft compacts 100k indexed rows into a
three-level tree and the real Jet engine resolves the rows through it. Three
levels cover ≈241² × 401 ≈ 23M rows per indexed column. The 106.6 refusal
cell stays as the historical record; the compact's remaining cost is the
whole verified rewrite (every row re-encoded), not the tree depth.

## 117.3 re-measurement (2026-12-02, H64) — compact after the delete fix

The upward-removal correction (phase 117) touches delete bookkeeping only; the
compact path is re-measured to prove the same acceptance after the change.
Same environment (`bench.ps1 env`: DAO 16.0, Windows 10.0.26200, Ryzen 5
3600X, 16 GB, Power Saver plan); release build, one run.

| Cell | Result |
|---|---|
| `cli_compact` 100k narrow | 18 052.84 ms |
| Engine verdict on the compacted file | `open-test` OK (7 TableDefs) |
| Row count through the engine | `SELECT COUNT(*) FROM a` = 100 000 |

Read: same order as the 113.3 cell (15 495.74 ms) — a one-run spread, not a
regression signal; the compact's cost stays the whole verified rewrite. The
delete-side oracle check is recorded in `docs/FORMAT-JET.md` ("Upward removal
on delete").

## Honest gaps (the scoreboard's other half)

1. **M15 index pages (CLOSED, 106.5/m139):** the writer maintains the
   B-tree incrementally — descend, split, separator patch, drops free
   the tree, and the dao-oracle accepts the written trees end to end
   (the 106.5 acceptance). The indexed-insert cells above are the
   measurement of the closure.
2. **Third level (CLOSED, 113.1/113.2):** the interior split generalizes to
   any depth — separators propagate upward and a new root level forms on
   demand — so an indexed column no longer stops at ≈97k rows; the 100k
   compact above builds a three-level tree the engine accepts. The
   sort-based bulk index build for compact stays a possible optimization
   (L66), not activated without a profile.
3. **Index path and the remaining query gap (updated 152.4):** equality
   filters and WHERE-narrowed joins probe the physical index (144.2/144.3)
   and measure 2.4/7.8 ms at 10k/100k; the 1M filter is 65.9 ms because the
   on-demand store reads ~10 000 scattered data pages on demand (still below
   DAO's 109.96 ms) — the price of the 205 -> 7 MB footprint. Joins without a
   selective WHERE on the large side still materialize the full side, and the
   shadow SQL path does not push `simple_range` down yet (M175).
4. **Family B (UX/task level)** — app start to first row, datasheet
   scrolling against the 60 FPS design target, report preview
   rendering: not measured here; they need the interactive
   methodology from roadmap §18 and stay open.
5. **Compact at scale (updated 152.4):** the 140.5 page-bulk path closes the
   1M class at 2.6x the engine's compact (3 855.85 vs 1 504.42 ms). The
   earlier ~6.7x figure and the incremental path it measured are historical;
   the sort-based bulk index build (L66) stays a recorded option, not
   activated without a profile.
6. **Open growth (updated 152.4):** the reader's own open work is ~2.7 ms at
   10k and ~9.7 ms at 100k; at 1M ~55 ms remain, dominated by one structural
   page scan for `MSysQueries` (engine-written files carry no usable usage
   map for it), not by the page store. The idle-open working set is
   5.3/7.1/7.2 MB, down from 205.1 MB after open + scan at 1M in the 103
   record. Closing the rest is M183 (lazy native-query load or the ADR-12
   page directory).
7. **Power plan:** the recorded numbers ran on the Power Saver plan;
   the ranking is expected to hold, the absolutes will move.
8. **Name AutoCorrect:** an Access-application setting, not a DAO
   engine one — not applicable to this harness's engine-level numbers;
   it matters for future Access-app (family B) methodology only.

## Reproducing

```bash
# Build the CLI the harness times (release, once)
cargo build --release -p datacraft-cli

# Environment capture
powershell -NoProfile -ExecutionPolicy Bypass -File tools/dao-oracle/bench.ps1 env

# Generate a class (never committed)
powershell ... bench.ps1 gen -Path C:\temp\bench\n100k.mdb -Count 100000
powershell ... bench.ps1 gen -Path C:\temp\bench\w100k.mdb -Count 100000 -Wide

# One measurement point (median over 10 runs)
powershell ... bench.ps1 dao-scan -Runs 10 -Path C:\temp\bench\n100k.mdb
powershell ... bench.ps1 cli-scan -Runs 10 -Path C:\temp\bench\n100k.mdb
```
