# PROGRESS_ARCHIVE.p158.md — Shard (Phase 158, append-only)

> Created 2026-12-17T20:26 — home for the detail block of Phase 158 on completion.
> Contains: Phase 158 — Shadow SQL and QBE windowed execution (M185). Header is write-once — never edited.

---

### Phase 158 — Shadow SQL and QBE windowed execution (M185)

**Scope (Steps):**

- **158.1 M185: windowed RowRange source seam and temp-file shadow engine with no open_in_memory in the shadow path (pinned semantics kept)**
- **158.2 M185: QBE and the remaining whole-table readers (distinct_values, filter/sort, export) move onto the windowed source**
- **158.3 M185: 1M SELECT memory benchmark (peak independent of table size), temp-file cleanup contracts and BENCHMARKS record**
- **158.4 Documentation, canonical verification set and phase gate**
**Verification:** windowed RowRange source seam and temp-file shadow engine; QBE/distinct/export/UI on the seam; 1M SELECT peak 10.8 MB; shadow_cleanup contracts; BENCHMARKS 158.3; canonical gates green (coverage 96.358 %) (checkpoint: d420477)
