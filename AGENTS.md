# AGENTS.md — Working agreement for AI agents

> Binding for every agent that touches this repository. This file is the short
> entry point; the authoritative method lives in
> [`docs/PLAYBOOK.md`](docs/PLAYBOOK.md) and [`docs/LESSONS.md`](docs/LESSONS.md).
> Read those two first — they win over this summary when they disagree.
>
> All project artifacts are **English** (code, comments, docs, tests, commit
> messages). Conversation with the human may be German.

## 1. What this project is

DataCraft is a clean-room, pure-Rust reimplementation of the classic Microsoft
Access workflow: a desktop shell (`eframe`/`egui`), a headless command bus, a
JSON-RPC/MCP endpoint and a CLI — all speaking the same `Command` vocabulary.
It reads Jet3/Jet4 `.mdb`, ACE `.accdb`, SQLite databases and CSV directories,
and writes verified Jet4/ACE and SQLite table/row paths. No COM, no OLE DB,
no `winapi`, no async runtime.

Workspace crates (dependency direction is review- and CI-enforced — the
boundary guard `.github/scripts/dependency_boundaries.py` fails the push on a
violated direction or a cycle; never cyclic):

```text
datacraft-ui  ──► datacraft-core, datacraft-storage, datacraft-csv, datacraft-xlsx
                                          (egui shell, binary `datacraft`)
datacraft-cli ──► datacraft-core, datacraft-storage, datacraft-csv, datacraft-xlsx
                                          (headless CLI binary)
datacraft-mcp ──► datacraft-core, datacraft-storage, datacraft-csv, datacraft-xlsx
                                          (headless stdio JSON-RPC binary)
datacraft-storage ──► datacraft-jet, datacraft-sqlite
                                          (composite: detection + samples)
datacraft-jet ──► datacraft-core          (clean-room pure-Rust Jet/ACE backend)
datacraft-sqlite ──► datacraft-core       (SQLite backend, rusqlite bundled)
datacraft-csv ──► datacraft-core          (CSV directory driver, ADR-7)
datacraft-xlsx ──► datacraft-core         (Excel workbook read driver, ADR-7;
                                           .xlsx/.xlsm/.xls/.xlsb, values only)
datacraft-import ──► datacraft-core       (optional Access migration tool;
                                           the only jetdb consumer)
datacraft-core ──► datacraft-query, datacraft-expr, datacraft-types
                                          (command bus; re-exports the
                                           query/expression/type paths)
datacraft-query ──► datacraft-expr, datacraft-types
                                          (QBE, criteria, native execution;
                                           optional `sql-engine` → rusqlite)
datacraft-expr ──► datacraft-types        (expression engine)
datacraft-types ──► (nothing internal)    (value and schema vocabulary)
```

`datacraft-core`'s `sql-engine` feature is **off by default** and forwards to
`datacraft-query/sql-engine`; the three client roots (UI, CLI, MCP) enable it
explicitly, so a default-feature core (and the pure-Rust Jet crate) never
pulls rusqlite.

`datacraft-import` is the declared third-party adapter (ADR-9): it links
`jetdb` 0.4 (pure Rust, MIT/Apache, no COM/FFI) and writes sidecars only. It
is not part of the UI/CLI/MCP composition and is the only crate allowed to
depend on jetdb; the engine stays clean-room.

Binary targets are the only composition roots allowed to name
`datacraft-storage`, `datacraft-csv` and `datacraft-xlsx`
(`crates/*/src/main.rs`, `crates/datacraft-ui/src/bin/*`).
Library and UI code reaches storage exclusively through core commands.

## 2. Start every session in this order

1. Read `docs/PLAYBOOK.md` and the applicable `docs/LESSONS.md` sections —
   B (tests that find something) and D (build & process). Sections A and C
   are web/API/frontend lessons from another project class and do not apply
   here; the DataCraft-local rules live in §4 (gates) and §6
   (architecture) (L80).
2. Read `PROGRESS.md` — identify the next open step of the active phase and
   mark it 🔄 before starting.
3. Scan `BACKLOG.md` for open items and blockers.
4. Only then read the current step scope. Read files in parallel, never
   sequentially when independent.
5. Stepwell state is not optional context: before proposing any scope,
   backlog item or phase number, read it mechanically — `docs_status` (next
   step, planned-but-unstarted phases, running steps) and `backlog_list` —
   also in read-only or plan modes. A proposed phase number and a proposed
   item id come from that call, never from memory or arithmetic, and a
   blocked or stale step found there is reported before it is worked around
   (LESSONS #33).

Do not implement from chat intuition: **plan → package → implement**, and every
step derives from at least one open `BACKLOG.md` item.

## 3. Release gates (binding)

- Agents may **plan and package** freely; implementation starts only after the
  human explicitly releases the step/phase.
- Content risk classes:
  - **Low** — Rust source/test edits inside the released step scope: autonomous.
  - **Medium** — `Cargo.toml`/dependency changes, build scripts, new fixture
    databases: pause for per-occurrence release.
  - **High** — `.github/workflows/*`, deleting existing tests, license files,
    storage/clean-room decisions (bit-for-bit behaviour, FFI policy): explicit
    human gate.
- **Inline-fix lane** (only exception to the step boundary): a bug found inside
  the running step may be fixed immediately if it is within the step's code
  scope, ≤ ~10 lines, and Low-class only. Then add a retrospective `F` item to
  `BACKLOG.md` and archive it with the commit hash.

## 4. Quality gates — non-negotiable

Run the canonical verification set before calling anything done:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --all-features --no-deps
cargo test --workspace
cargo llvm-cov --workspace --exclude datacraft-ui \
  --lcov --output-path lcov.info
```

The rustdoc gate is part of the set: CI runs it with `-D warnings` (step
59.2, L33), and a broken intra-doc link passed the other local gates in
phase 87 because it was missing here (F14).

On Windows the direct `llvm-cov export` hits `CreateProcess` os error 206
once the workspace carries hundreds of instrumented binaries (L71). The
documented local runner is `pwsh -File scripts/coverage-local.ps1`: it runs
the instrumented suite, merges that run's raw profiles into the profdata,
writes the object list to a response file, exports once and prints the same
`DA:` verdict. `-SkipTests` reuses the merged profdata for a fast re-export.

The ≥ 95 % line gate is evaluated from the exported lcov — the same
explicit parse `ci.yml` runs — because the tool's embedded
`--fail-under-lines` check diverged from its own export (run
41727473021, M64). `datacraft-ui` is the registered coverage exception
#1 (`docs/TESTING.md` §3). A local `--fail-under-lines 95` run is an
approximation, not the gate.

plus the file-size gate:

```bash
find . -name '*.rs' -not -path './target/*' -not -path './.git/*' \
  -exec wc -l {} \; | awk '$1 >= 500 {print $2}'
```

Hard rules (CI-enforced):

- Line coverage ≥ 95 % (CI ubuntu-latest is the binding gate; a local Windows
  `llvm-cov` number is not comparable and never a license to lower the bar).
- Every `.rs` file stays **below 500 lines** — split modules instead. The
  binding definition is the raw line count shown above (comments and inline
  tests included); it is a split signal, not a complexity metric.
- No technical-debt markers anywhere in tracked files — the four banned
  markers are scanned by the CI hygiene job, which is the one place that
  names them (`.github/workflows/ci.yml`). Code
  is final or not committed; known gaps become `BACKLOG.md` items.
- Coverage exclusions are only valid when registered in `docs/TESTING.md` §3.
  Unregistered exclusions are a High-class review finding.
- Measure exit codes in the host language (`$?` in Git Bash). Never read `$?`
  after a pipe.

**File-size gate decision (L79, recorded 2026-12-05).** The raw-line gate
stays as the binding definition and `ci.yml` is not touched: it is
mechanical, cheap and catches the real risk (a module that keeps growing),
while a production-only count would need a parser and a High gate for no
proof of better structure. The known distortion — doc comments and inline
tests count, so files get trimmed at 499 — is accepted and answered by the
refactoring cadence instead of a different metric: every PLAYBOOK §8
checkpoint (§11) reviews the `L30` 455–499 band together with the
structural findings (god structs, 40-method traits, repeated
`too_many_arguments`) and files the follow-ups. A proactive split below the
gate stays the normal in-step move; there is no scheduled rewrite phase.

## 5. Test-first (RED → GREEN)

- Write the failing tests first (`test(scope): …` commit with failure
  evidence), then the implementation (`feat(scope): …`).
- Test names are snake_case behaviour descriptions.
- Assert on data/state, never on pixels. Headless UI checks assert on
  `UiStateSnapshot` JSON.
- Exercise the real read/write path against committed fixtures; mocks alone
  hide encoding/byte-order bugs.
- Fixtures are **immutable evidence** (`fixtures/manifest` pins sha256). Never
  open them in Access or any writer-capable tool; manual experiments happen on
  a copy.
- Parser tests include realistic/evil inputs: truncated files, flipped magic,
  self-referencing pages, hostile names, oversized values.

## 6. Architecture constraints

- Every user-visible action is exactly one `Command` dispatched through
  `datacraft-core`. The GUI is not privileged: ribbon click and MCP call must
  produce identical state transitions.
- `datacraft-ui` is rendering glue only. Layout math, state and decisions live
  in core (the coverage exception is crate-scoped, not line-scoped).
- UI strings go through `t()`/`tr()` in `crates/datacraft-ui/src/i18n.rs`; the
  English source string is the key, the German catalog resolves it, unknown
  keys fall back to English. Language stays UI-owned — never in core, sidecar
  or wire. The rule is mechanically guarded (T12): the paint-site scan
  (`i18n::bypass`) fails on a raw literal at an egui paint call; painted
  glyphs live in that scan's explicit allowlist.
- No async runtime. Background work uses `std::thread` + channels behind core
  ports.
- `unsafe_code = "forbid"` workspace-wide. libmdb/MDB Tools is a **test-time
  CLI oracle only** (`DATACRAFT_ORACLE_MDB`, `mdb-export`), never linked or
  shipped.
- Clean-room is binding: format knowledge only from public specifications and
  own black-box observation. Never copy or quote MDB Tools source.
- UI reference discipline: Microsoft's Access support documentation
  (`support.microsoft.com/access`) is the structural idea source for UI work —
  Microsoft graphics, icons, screenshots and other assets are never copied;
  the visual language stays original (ARCHITECTURE §12).
- Identifiers that reach the query engine pass the schema whitelist.
  Parameterized values do not protect identifiers.
- Errors on malformed input are precise and locatable. No `unwrap`/`expect` or
  ignored `Result` on parse paths.
- Values written into a database file are deterministic per input state or the
  operation fails loudly.
- Sidecar vs native (ADR-1): forms, sidecar queries and reports live in
  `<database>.datacraft`; native Access queries/macros/VBA are read-only.
  Opening a database must not modify it.
- No macro or VBA execution (ADR-2). Extraction, display and static analysis
  only.

## 7. Documentation and commit discipline

- `README.md`, `PROGRESS.md`, `BACKLOG.md` are living documents. Update the
  step status (🔄 before, ✅ after verification), the README only on
  user-visible surface changes (format path, client, platform, compatibility
  claim, shipped workflow) — feature detail goes to `docs/FEATURES.md`,
  evidence to `docs/COMPATIBILITY.md`, gates to `CONTRIBUTING.md` — and
  BACKLOG on every found bug/risk/gap. `CHANGELOG.md` is updated at every
  completed phase — coarse entries per the policy in
  `docs/PUBLISHING.md` (§Changelog policy).
- **No code without a step in `PROGRESS.md`; no known problem without an item
  in `BACKLOG.md`.**
- Completed items/phases move unchanged into
  `docs/archive/BACKLOG_ARCHIVE.md` / `docs/archive/PROGRESS_ARCHIVE.md`;
  archives are append-only. Use the stepwell tools for status tables, detail
  blocks, Done Index and archive moves — do not hand-edit those structures
  (LESSONS #9).
- Item IDs: `K/H/M/L` priority series, `T` test gaps, `F` inline-fix
  retrospectives; consecutive, never reused. Timestamps ISO 8601
  `YYYY-MM-DDTHH:mm`.
- Commit after every completed step, mandatory after a phase. Messages are
  imperative, lowercase English, conventional prefixes (`feat:`, `test:`,
  `fix:`, `docs:`). Never amend; fix forward.
- Before committing: inspect `git status`, `git diff`, `git log --oneline -10`;
  stage only intended files.
- **Push at the phase boundary, never while your own run is in flight.**
  Commits accumulate locally; the push happens when the phase gate (or a
  release checkpoint) needs the run, and one push carries the phase's
  commits. The optional `scripts/git-hooks/pre-push` refuses a branch push
  while the previous `ci.yml` run of that branch is still queued or running
  (tags are never blocked; a finished run, green or red, never blocks, so
  fix-forward stays possible). Install it once per clone:
  `git config core.hooksPath scripts/git-hooks`; deliberate single-shot
  override `DATACRAFT_PUSH_FORCE=1 git push …`. The `ci.yml` `concurrency`
  group replaces a superseded run if two pushes overlap anyway.

## 8. Environment notes

- Platform: Windows, shell is **Git Bash**.
- Toolchain is pinned in `rust-toolchain.toml` (Rust 1.98.1); MSRV is 1.98.
- Local Windows linking can hit transient `LNK1104` (a freshly built test
  exe or the ucrt lib locked under full parallelism); rerun with
  `cargo test --workspace -j 2` — CI ubuntu-latest stays the binding
  gate (retrospective checkpoint phase 93).
- Line endings are normalized to LF via `.gitattributes`; binaries
  (`*.png`, `*.mdb`, `*.accdb`, …) stay binary.
- `lcov.info` is generated and git-ignored; `.zcode/` holds local session
  artifacts and is never committed.
- The oracle suite needs `mdbtools` (available on Ubuntu/macOS CI, not on
  Windows) and is `#[ignore]` by default — a local skip reads as `ignored`
  (L31):
  `DATACRAFT_ORACLE_MDB=… cargo test -p datacraft-jet --test oracle -- --ignored`.

## 9. Where to look

| Question | Document |
| --- | --- |
| Contributing, verification set, gates | [`CONTRIBUTING.md`](CONTRIBUTING.md) |
| Working method, gates, archive rules | [`docs/PLAYBOOK.md`](docs/PLAYBOOK.md) |
| Review checklist and recurring traps | [`docs/LESSONS.md`](docs/LESSONS.md) |
| Feature inventory | [`docs/FEATURES.md`](docs/FEATURES.md) |
| Compatibility claims and their evidence | [`docs/COMPATIBILITY.md`](docs/COMPATIBILITY.md) |
| System design, crate graph, ADRs | [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) |
| Test strategy, coverage exceptions | [`docs/TESTING.md`](docs/TESTING.md) |
| Usability rules and the two-axis UI review | [`docs/UI-GUIDELINES.md`](docs/UI-GUIDELINES.md), [`docs/UI-DESIGN-REVIEW.md`](docs/UI-DESIGN-REVIEW.md) |
| Jet/ACE binary-format knowledge | [`docs/FORMAT-JET.md`](docs/FORMAT-JET.md) |
| Compatibility rings and scope decisions | [`docs/ROADMAP.md`](docs/ROADMAP.md) |
| Fixture provenance | [`docs/FIXTURE-SOURCES.md`](docs/FIXTURE-SOURCES.md) |
| Current work and next step | [`PROGRESS.md`](PROGRESS.md) |
| Open work items | [`BACKLOG.md`](BACKLOG.md) |

## 10. Never

- Never edit the append-only archives.
- Never modify or regenerate fixture files or their hashes.
- Never open fixtures in Microsoft Access or another writer-capable tool.
- Never weaken or skip a quality gate, delete tests, or add an unregistered
  coverage exclusion.
- Never add a dependency, change `Cargo.toml`, or touch CI workflows without
  the matching release gate.
- Never put UI logic, locale or filesystem paths into `datacraft-core`.
- Never claim compatibility beyond the verified matrix in `README.md` and
  its evidence rows in `docs/COMPATIBILITY.md`.

## 11. Method retrospective log (PLAYBOOK §8)

Each checkpoint also reviews the `L30` 455–499 band and the structural
god-struct findings (god structs, method-count god traits, repeated
`too_many_arguments`) and files follow-ups — the refactoring cadence
recorded in §4 (L79).

- **Phase 98 checkpoint (2026-11-22) — outcome: all rules stay.**
  Reviewed: release gates (the per-occurrence pauses caught the new
  crates, dependencies and fixtures before they entered the tree),
  test-first (the composite-inventory gap only surfaced because the tests
  ran through the real composition), the <500-line gate (forced six
  splits across phases 95–98 — caps/compact, core/sql, command doc trims,
  and the four xlsx modules — the cost stayed local and the gate stayed
  green), and the stepwell/archive discipline (no drift; docs_validate
  clean at every step). No rule was demoted or dropped; no new rule is
  proposed. Next checkpoint: phase 103.

- **Phase 103 checkpoint (2026-11-27) — outcome: all rules stay.**
  Reviewed: release gates (no Medium/High event fired in phases 99–103 —
  the stretch added no dependency, crate or fixture; the per-occurrence
  pauses stay cheap insurance), test-first (both phase-103 RED commits
  carried compile-fail evidence; the benchmark harness used the
  documented test-first exception — no Rust test seam outside the
  workspace, reason recorded in the commit), the <500-line gate (forced
  the readiness module split into mod/estimate/vocabulary and the
  command.rs doc trims — the cost stayed local and the gate stayed
  green), and the stepwell/archive discipline (docs_validate clean at
  every step). The gates caught one real drift: the T12 allowlist kept
  the pre-split `report_design.rs` keys after phase 102's preview split
  (F19) — the canonical set failed on main and the inline-fix lane
  carried the fix with its retrospective item. No rule was demoted or
  dropped; no new rule is proposed. Next checkpoint: phase 108.

- **Phase 108 checkpoint (2026-11-29) — outcome: all rules stay.**
  Reviewed: release gates (phases 104–108 added no dependency, crate
  or fixture — the per-occurrence Medium pauses stayed cheap
  insurance and never fired), test-first (all four RED commits in
  phases 107/108 carried failure evidence — two compile-fail
  (E0560/E0609 missing cascade fields), two behavioral (Unsupported
  refusals, missing precise reasons); the contract pins that arrived
  green documented their pass-on-arrival explicitly instead of
  claiming RED), the <500-line gate (forced the referential/batch.rs
  and cascades/planner.rs splits mid-step — both files would have
  slipped in at 526/578 lines, so the gate caught real drift; the
  cost stayed local), and the stepwell/archive discipline
  (docs_validate clean at every step, the phase-107 block moved into
  the p107 shard via the tool). The gates caught one process slip,
  not a rule gap: a commit landed before its clippy result (unused
  `mut`) and fix-forward carried it (242a6f8) — the rule did its job;
  no rule change follows. No rule was demoted or dropped; no new rule
  is proposed. Next checkpoint: phase 113.

- **Phase 113 checkpoint (2026-12-01) — outcome: all rules stay.**
  Reviewed: release gates (phase 113 added no crate, dependency or
  fixture; the 100k benchmark measurement is Windows-local and documented
  in `docs/BENCHMARKS.md`, never a CI gate), test-first (the deep RED at
  insert 1376 carried the old refusal as evidence; the new deep compact
  contract then found F21 — the inline-fix lane carried the page-0-facts
  fix with its retrospective item and archive entry), the <500-line gate
  (forced the `tree_path` split in 113.1 and the `app/salvage` split in
  112.3 — the cost stayed local and no file slipped over), and the
  stepwell/archive discipline (docs_validate clean at every step; the
  phase-112 block moved into its shard and F21 archived with its commit).
  The gates caught one real process gap: the deep compact contract had to
  exist before the writer-handoff bug surfaced — no rule change follows.
  No rule was demoted or dropped; no new rule is proposed. Next
  checkpoint: phase 118.

- **Phase 118 checkpoint (2026-12-03) — outcome: all rules stay.**
  Reviewed: release gates (phases 114–118 added no dependency, crate or
  fixture — the Medium pauses never fired; the 0.2.3 preflight proves the
  packaging side: eleven `cargo package --list` runs clean with their own
  README, licences and NOTICE, and only the dependency-free head can
  `--dry-run` before the registry carries the version), test-first (the
  phase-117 RED carried behavioural evidence — the root book dropping from
  eight to seven children — and the fix landed behind it; phase 118 changed
  documentation only and says so), the <500-line gate (the new deep-delete
  test plus its oracle probe ended at 398 lines, no split needed), and the
  stepwell/archive discipline (docs_validate clean at every step; two
  tool-usage slips, not rule gaps: a phase's detail block only archives when
  the completion call carries the step array, and 118.2 was reported ✅
  without a preceding 🔄, which validation flags as PHASE_MIDWAY). The gates
  caught one real drift: the 0.2.3 release was blocked by a red coverage gate
  (H63) that only surfaced at the release checkpoint — the phase-116 work
  closed it on CI run 46739312163. No rule was demoted or dropped; no new
  rule is proposed. Next checkpoint: phase 123.

- **Phase 123 checkpoint (2026-12-04) — outcome: all rules stay.**
  Reviewed: release gates (phases 119–123 fired the High gate three times —
  the ci.yml concurrency group in 120.1, the pre-push hook in 121.1 and the
  release-workflow legs with the AppImage in 123.1 and the Inno installer in
  123.2 — each pause named the file class before the edit; no Medium
  dependency pause occurred because the stretch added no crate or fixture),
  test-first (the phase-122 sidecar prune landed as a behavioural RED pin
  (38d53b8) before the fix (483ccd0); the publish/release scripts have no
  Rust test seam, the documented exception with the reason in the commit),
  the <500-line gate (no split was needed; the 41-file 455–499 band stayed
  as recorded in L30), and the stepwell/archive discipline (docs_validate
  clean at every step, each phase's block in its own pNNN shard). The gates
  caught one real drift the local suite could not: the publish script's
  release-run parsing bug (M149) appeared only on the first real release
  dispatch (46a6ed4, fixed in 631e7fc) — CI/release stayed the verification
  lane (LESSONS #28). No rule was demoted or dropped; no new rule is
  proposed. Next checkpoint: phase 128.

- **Phase 128 checkpoint (2026-12-05) — outcome: all rules stay.**
  Reviewed: release gates (phases 124–128 added no dependency, crate or
  fixture — the Medium pauses never fired; the only CI-adjacent change was
  the local coverage runner in 126.1, a script outside the workflows),
  test-first (124.1 landed as a RED pin (9bd3706) before the Unsupported
  answer (cb5d068); 127.2/127.3 pinned their shortcuts and First/Last
  navigation before the features; 128.2/128.3 carried core layout/hit-test
  contracts plus four canvas kittest pins, with abd743c pinning the position
  round-trip; the two handbook inline fixes F25/F26 followed the RED→GREEN
  chain), the <500-line gate (forced the 126.2 splits of the three 499-line
  files — settings/tests.rs, ace_writer.rs, command.rs — and F31's
  grid-header split during 127; every time the cost stayed local and the
  gate stayed green), and the stepwell/archive discipline (docs_validate
  clean at each step; the band list in L30 was refreshed rather than
  argued around). The gates caught one real drift: the local coverage
  export hit the Windows process limit only at scale, so 126.1 replaced
  the ad-hoc run with the response-file exporter (L71) — the documented
  runnable path, not a lowered gate. No rule was demoted or dropped; no
  new rule is proposed. Next checkpoint: phase 133.

- **Phase 133 checkpoint (2026-12-05) — outcome: all rules stay.**
  Reviewed: release gates (phases 129–133 fired the High gate twice — the
  screenshot drift workflow in 131.4 and the change-class ci.yml scoping in
  132.3 — both released and verified on green runs; no Medium dependency
  pause; the handbook tooling stayed outside the Rust workspace), test-first
  (129.1, 130.2/130.3, 131.1, 132.1/132.2 and 133.1 each landed their test
  or contract pin first — f12642c, dd4cfb8, 55f3757 and 8360787 are the
  visible units; the docs pipeline itself has the documented script
  exception), the <500-line gate (no file crossed it; L30's band stayed at
  41 and the 126.2 headroom held through the UI steps), and the
  stepwell/archive discipline (docs_validate clean at every step; the
  inline lane carried F28/F29/F30 with their retrospective items and
  archives). The gates caught two real drifts: the phase-130 property sheet
  was unreachable until F28 (row selection included), and the screenshot
  capture found the unnamed QBE inputs that became L73 and were fixed in
  134 — both via the existing review and test rules, not a new one.
  No rule was demoted or dropped; no new rule is proposed. Next checkpoint:
  phase 138.

- **Phase 138 checkpoint (2026-12-06) - outcome: all rules stay.**
  Reviewed: release gates (phases 134-138 fired no High gate — 134.4 prepared
  the 0.2.4 release with `publish-release.ps1 -Plan` while upload, tag and
  publication stayed human decisions, 136.4 explicitly changed no `ci.yml`,
  and the stretch added no dependency, crate or fixture, so the Medium pause
  never fired), test-first (134.1/134.2 landed their AccessKit label names and
  the build-asserted handbook footer, 135.x pinned its ribbon groups, and
  138.4 committed nine semantic snapshots that lock the reorganized views;
  134.3/134.4 were documentation and release preparation with the documented
  script exception), the <500-line gate (it forced 137.3's `core.rs`
  499 -> 289, `port.rs` 477 -> 214 and `port_mock.rs` 493 -> 372 splits and
  138.2/138.3's `datasheet/grid.rs` 501 -> 479; the L30 band stood at 41
  files at the phase gate, 44 at the 139 review and 45 today, with two files
  riding at 499), and the stepwell/archive discipline (docs_validate clean at
  every step, the five phase blocks in their own p134-p138 shards, and the
  M155 Clipboard remainder carried forward explicitly instead of being
  dropped). The gates caught one real drift: the phase-138 App decomposition
  left the five-level Deref/DerefMut transition shim without a termination
  item (LESSONS #25) — filed as M163 and packaged into phase 143. No rule was
  demoted or dropped; no new rule is proposed. Next checkpoint: phase 143.

- **Phase 143 checkpoint (2026-12-06) - outcome: all rules stay.**
  Reviewed: release gates (phases 142-147 fired neither pause - 142.3
  verified the existing `release.yml` packaging and checksum order without
  editing a workflow, so the High gate stayed untouched, and the stretch
  added no crate, dependency or fixture), test-first (143 landed the
  architecture and hygiene pins before the codemod removed both `Deref`
  chains, 144's prefix-compression test carried the behavioural evidence of
  the 29-of-10 000 rows bug, 145 pinned the 33k-page shift and the late
  table H66 before the fix; 146 was the L82 documentation checkpoint and 147
  a behaviour-preserving module move, both on the documented docs/refactor
  exception with the existing suite as the pin), the <500-line gate (it
  forced five splits in 147 - `jet/writer.rs` 532 -> 470,
  `index_lookup.rs` 520 -> 336, `detecting.rs` 546 -> 434, `ui/app.rs`
  517 -> 394, `app/form_edit.rs` 520 -> 423 - and the L30 band stayed as
  recorded), and the stepwell/archive discipline (docs_validate clean at
  every step, the six phase blocks in their own p142-p147 shards, and the
  deferred phase 111 recorded as `PLAN_WITHOUT_WIP` accepted with M167
  instead of a silent ⬜). The gates caught three real drifts, all through
  existing rules: the phase-138 `Deref` shim got its termination item
  (M163, LESSONS #25), the compressed-index reader was wrong for every
  non-first entry (M164), and the usage-map window silently dropped a late
  table until the 2.6M-DAO fixture exercised it (H66); a fourth, the
  feature-gated `doc-screenshots` example left naming `app.backstage_page`
  after M163, escaped the local `--all-targets` run and was carried by the
  screenshot CI job (18800d2) - LESSONS #28 again, no rule change. No rule
  was demoted or dropped; no new rule is proposed. Next checkpoint: phase
  148.

- **Phase 148 checkpoint (2026-12-07) — outcome: all rules stay.**
  Reviewed: release gates (phases 148–149 fired the Medium gate once — 148.1
  changed the test-profile debug info and was released per occurrence; the
  149 stretch added no crate, dependency or fixture), test-first (four RED
  commits carried recorded failure evidence — duplicate-key lookups returned
  `[604]` instead of the 300-name0 rows, composite leading-column equality
  returned an empty set, NULL-leading leaves answered a false `Corrupt`, and
  multi-index updates lost the earlier indexes' entries — each fix landed
  behind its RED commit), the <500-line gate (no split was needed; the
  largest touched file closed at 477 lines and the new contracts at 142/186),
  and the stepwell/archive discipline (docs_validate clean at every step; the
  H67–H70 blocks move into the p149 shard and the phase block into
  `PROGRESS_ARCHIVE.p149.md`). The gates caught one real drift: phase 149
  removed the stale-row-image sweep from the update path, so the cycle pin
  had to be re-aimed at a separator that misdirects the old key instead of
  keeping a premise the fix intentionally retired. No rule was demoted or
  dropped; no new rule is proposed. Next checkpoint: phase 153.

- **Phase 155 checkpoint (2026-12-09) — outcome: all rules stay.**
  Reviewed: release gates (phases 149–155 fired neither pause — the stretch
  added no crate, dependency, fixture or workflow change; 150.5 was the
  ADR-11 decision record, 150.7 a template over the existing writer, and 155
  documentation plus one test), test-first (149's four RED units were already
  recorded at the 148 checkpoint; this stretch added 150's four pins
  (040d86a primary key, 675873a record sources, 4fce60b QBE-to-SQL, 86b3a0f
  expenses template), 151's three pins and the L86 pin (72dd879, 702e08e,
  61338d7, 1c28c4a) and 155's guard RED (111654e, six of six failing on the
  missing file); one slip: 150.6 landed its print tests inside the feature
  commit b979376 without a RED unit — recorded here, not repeated), the
  <500-line gate (no split was needed; the largest touched file closed at 477
  and the new guard at 302; the L30 band stands at 41 files, with
  `command_enum.rs`, `layout/shell.rs` and `conversion.rs` at 499), and the
  stepwell/archive discipline (docs_validate clean at every step; the phase
  blocks and items went into their own p149/p150/p151/p155 shards). The
  stretch's findings are process-side, and two were real: the phase-153
  checkpoint named by the 148 entry was never run (this entry catches up
  149–155) and 155.3/155.4 were flipped to ✅ without a preceding 🔄. The
  rulebook paid for itself on its first desk pass, which found M181 (closing a
  tab drops staged edits), M182 (context menus are pointer-only) and L91
  (empty query result) — findings that six phases of aesthetic review had not
  produced. One operational fix follows, not a new rule: the §8 checkpoint is
  named in the five-phase boundary's gate step (as phases 98/103/108 did) so a
  stretch cannot skip it silently. No rule was demoted or dropped. Next
  checkpoint: phase 160.

- **Phase 160 checkpoint (2026-12-17) — outcome: all rules stay.**
  Reviewed: release gates (phases 158–160 added no crate, dependency,
  fixture or workflow change — no Medium/High pause fired; the bench harness
  and docs edits are ordinary tracked files), test-first (the stretch added
  pinned contracts for the windowed seam `materialization_pulls_bounded_windows`,
  temp cleanup `the_shadow_temp_database_is_removed_on_every_outcome`, the
  writer overlay `the_overlay_fetches_and_diffs_only_dirty_pages` /
  `appended_pages_diff_without_a_preimage` / `a_trial_clone_rolls_back_independently`,
  and the shifted-window reader `a_shifted_window_does_not_scan_pages_below_its_start`),
  the <500-line gate (the new `reader.rs` tests moved to `reader/tests.rs`
  470 + 94 after the test pushed the file to 561; the new `sql_engine.rs`
  closed at 492 and `writer/image.rs` at 477; the gate stayed green), and the
  stepwell/archive discipline (docs_validate clean at every phase; the three
  phase blocks moved to their p158/p159/p160 shards and M185/M186/M183 were
  archived with the commit hash d420477). Findings from the measurements:
  the 1M SELECT temp-file insert needed a single transaction to avoid
  autocommit stalls (fixed in-step), and the base-reader overlay initially
  stacked one reader per write until the 1600-insert test hit a drop stack
  overflow — the flat `snapshot_image` handover fixed it and is now pinned by
  the deep-index suite. The L30 band was reviewed: no file crossed 500 lines
  and the band refresh stays as recorded. No rule was demoted or dropped; no
  new rule is proposed. Next checkpoint: phase 165.
