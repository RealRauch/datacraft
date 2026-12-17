# PROGRESS_ARCHIVE.p164.md — Shard (Phase 164, append-only)

> Created 2026-12-18T00:07 — home for the detail block of Phase 164 on completion.
> Contains: Phase 164 — AppImage catalog test readiness (M191). Header is write-once — never edited.

---

### Phase 164 — AppImage catalog test readiness (M191)

**Scope (Steps):**

- **164.1 M191: make the AppImage AppDir root and all directories world-traversable (0755) with AppRun executable, extend the smoke to assert it, and restore the README H1 headline**
- **164.2 M191: documentation (PUBLISHING/COMPATIBILITY/CHANGELOG), canonical verification set and phase gate**
**Verification:** M191: AppImage AppDir normalized to 0755 dirs/0644 files/0755 AppRun+binaries; smoke check fails the old v0.2.4 0700-root image and passes the repacked 0755 image (CLI fixture/sample/CSV ok); README # DataCraft headline restored; docs updated; canonical verification set green (fmt, clippy, rustdoc, workspace tests, coverage 96.358 %, file-size, docs links, docs_validate). (checkpoint: 5c7930c)
