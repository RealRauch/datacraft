# PROGRESS_ARCHIVE.p162.md — Shard (Phase 162, append-only)

> Created 2026-12-17T21:28 — home for the detail block of Phase 162 on completion.
> Contains: Phase 162 — Datasheet inline filter row and asterisk record row (M189, M190). Header is write-once — never edited.

---

### Phase 162 — Datasheet inline filter row and asterisk record row (M189, M190)

**Scope (Steps):**

- **162.1 M189: datasheet inline per-column filter row under the headers through SetTableFilter/ClearTableFilters, frozen/scroll placement and truthfulness of header funnel and status chip**
- **162.2 M189: windowed (>1000 rows) behaviour decision, kittest pin, i18n and handbook update**
- **162.3 M190: render the editable new-record entry as the last grid row (Access asterisk row) inside the viewport with existing pending/read-only/AutoNumber gating**
- **162.4 M190: update layout pins, snapshots/screenshots and handbook text; remove or shrink the trailing panel and reserve_height budget**
- **162.5 Documentation (FEATURES/COMPATIBILITY/CHANGELOG), canonical verification set and phase gate**
**Verification:** M189/M190 implemented: inline per-column filter row through SetTableFilter/ClearTableFilters with frozen/scrolled placement and windowed upgrade (kittest + i18n + handbook); asterisk new-record row as last grid row inside the viewport with Enter/* selector insert, AutoNumber/read-only/in-flight gates, footer strip removed, layout pins/snapshots/screenshots regenerated; canonical verification set green (fmt, clippy, rustdoc, workspace tests, coverage 96.358 %, file-size gate, docs links, docs_validate). (checkpoint: eb03e8a)
