# PROGRESS_ARCHIVE.p154.md — Shard (Phase 154, append-only)

> Created 2026-12-16T22:43 — home for the detail block of Phase 154 on completion.
> Contains: Phase 154 — Query join performance and the M176 follow-through (M175, L85). Header is write-once — never edited.

---

### Phase 154 — Query join performance and the M176 follow-through (M175, L85)

**Scope (Steps):**

- **154.1 M175: probe-driven equality joins and range pushdown in the shadow SQL path**
- **154.2 L85: group the join operands into a spec struct and delete the too_many_arguments allow**
- **154.3 M176 implementation only if the phase-152 ADR enables it; otherwise the decision stays recorded**
- **154.4 Benchmark re-measurement, documentation, canonical verification set and phase gate**
**Verification:** cargo fmt --all -- --check, cargo clippy --workspace --all-targets -- -D warnings, RUSTDOCFLAGS=-D warnings cargo doc --workspace --all-features --no-deps, cargo test --workspace and pwsh -File scripts/coverage-local.ps1 (96.414 % line coverage) green; file-size gate holds; docs_validate clean; 154.4 benchmarks re-measured in docs/BENCHMARKS.md (pre-154 binary cross-check 3.05/3.44/3.86 ms vs 3.00/3.70/3.71 ms join)
