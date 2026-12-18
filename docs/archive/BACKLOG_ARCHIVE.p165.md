# BACKLOG_ARCHIVE.p165.md — Shard (Phase 165, append-only)

> Created 2026-12-18T02:23 — home for item blocks archived in the context of Phase 165 (rotation: last active phase, H14/34.2).
> Contains: items archived during Phase 165. Header is write-once — never edited.

---

### [x] M192 — Bundle libxkbcommon-X11 runtime libraries in the AppImage so the catalog test opens a window — 🟡
- **Location:** `packaging/linux/build-appimage.sh`, `packaging/linux/smoke-appimage.sh`, `.github/workflows/release.yml`, `docs/PUBLISHING.md`, `docs/COMPATIBILITY.md`.
- **Problem:** the AppImage catalog test (AppImage/appimage.github.io#13833) on v0.2.5 mounted and ran the AppImage, but the desktop shell panicked before opening a window: `Library libxkbcommon-x11.so could not be loaded` (`xkbcommon-dl` loads `libxkbcommon-x11.so.0` at runtime). The minimal catalog runner does not install `libxkbcommon-x11-0`, `libxkbcommon0` or `libxcb-xkb1`; the AppImage bundled only our binaries and the CLI smoke never started the GUI.
- **Approach:** bundle pinned Ubuntu 22.04 libraries (`libxkbcommon-x11.so.0`, `libxkbcommon.so.0`, `libxcb-xkb.so.1`) under `usr/lib` of the AppDir, extend `AppRun` to prepend that directory to `LD_LIBRARY_PATH`, and pin the packaging smoke to assert the bundled libraries exist and resolve. Retest AppImage/appimage.github.io#13833 after a new release.
- **Acceptance:** a released AppImage opens its window in the catalog Firejail test and the packaging smoke fails if the bundled runtime libraries disappear.
- **Found:** AppImage/appimage.github.io#13833 `/retest` run 50194297063 (2026-12-18) against v0.2.5.

## ✅ Done Index

> One-liner per completed item (details above).

- M192 — Bundle libxkbcommon-X11 runtime libraries in the AppImage so the catalog test opens a window — done
