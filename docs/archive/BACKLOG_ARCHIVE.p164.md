# BACKLOG_ARCHIVE.p164.md — Shard (Phase 164, append-only)

> Created 2026-12-18T00:07 — home for item blocks archived in the context of Phase 164 (rotation: last active phase, H14/34.2).
> Contains: items archived during Phase 164. Header is write-once — never edited.

---

### [x] M191 — AppImage catalog test fails under Firejail - 0700 AppDir root blocks AppRun and the README has no H1 headline — 🟡
- **Location:** `packaging/linux/build-appimage.sh`, `packaging/linux/smoke-appimage.sh`, `README.md`; AppImage catalog PR AppImage/appimage.github.io#13833 test run 50156677689.
- **Problem:** The v0.2.4 AppImage test mounts the squashfs under Firejail and fails with `/run/firejail/appimage/AppRun: Permission denied`; `unsquashfs -ll` shows the squashfs root directory is `drwx------` because `build-appimage.sh` creates the AppDir with `mktemp -d` (mode 0700). Firejail drops privileges, so it cannot traverse the root. The catalog also reports the README headline as `Download and install` because `README.md` has no H1 title; the existing smoke only extracts and runs the CLI, so the 0700 root passed CI unnoticed. The glibc 2.35 note is the documented Ubuntu 22.04 baseline, not the failure.
- **Approach:** Set `umask 022`, normalize the AppDir root and every directory to 0755 and regular files to 0644, keep `AppRun` and the three binaries 0755; extend `smoke-appimage.sh` to fail on a non-world-traversable root/directory or non-executable AppRun; add a visible `<h1>DataCraft</h1>` to `README.md`.
- **Acceptance:** A rebuilt/extracted AppImage has root and all directories 0755 and AppRun 0755; `smoke-appimage.sh` rejects a 0700 root and passes the fixed image; the catalog name check extracts the README headline `DataCraft`; canonical verification set green.
- **Found:** AppImage catalog bot comment, PR AppImage/appimage.github.io#13833, 2026-12-17.
- **Done:** done (phase 164, commit 5c7930c; AppImage AppDir root/directories 0755 and AppRun/binaries 0755, smoke checks SquashFS dir modes/AppRun, README H1 DataCraft; old v0.2.4 image fails the new smoke check, repacked 0755 image passes; canonical gates green)

## ✅ Done Index

> One-liner per completed item (details above).

- M191 — AppImage catalog test fails under Firejail - 0700 AppDir root blocks AppRun and the README has no H1 headline — done (done (phase 164, commit 5c7930c; AppImage AppDir root/directories 0755 and AppRun/binaries 0755, smoke checks SquashFS dir modes/AppRun, README H1 DataCraft; old v0.2.4 image fails the new smoke check, repacked 0755 image passes; canonical gates green))
