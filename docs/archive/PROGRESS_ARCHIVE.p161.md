# PROGRESS_ARCHIVE.p161.md — Shard (Phase 161, append-only)

> Created 2026-12-17T21:28 — home for the detail block of Phase 161 on completion.
> Contains: Phase 161 — Screenshot update upload fix (K6). Header is write-once — never edited.

---

### Phase 161 — Screenshot update upload fix (K6)

**Scope (Steps):**

- **161.1 K6: fix the update-mode artifact upload condition in .github/workflows/screenshots.yml so update=true uploads the rendered PNGs (High gate: workflow file)**
- **161.2 K6: dispatch acceptance evidence (update=true uploads handbook-screenshots, plain push skips), docs_validate and phase gate**
**Verification:** K6 fixed: update-mode dispatch run 50142179372 uploaded handbook-screenshots (619650 bytes) with the Upload step green; plain push run 50142170830 skipped the Upload step; docs_validate clean, canonical verification set green. (checkpoint: 1aedce8)
