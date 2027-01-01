# Publishing — crates.io order, Semver/MSRV policy, checklist

> Step 31.4 (M19). This file is the binding publishing policy for the
> DataCraft crate family. The tag/tagging side lives in
> `.github/workflows/release.yml` (the method file carries no tagging
> section); the release build is that workflow.

## Published crates and order

Dependency order defines the publish order — a crate is published only after
the versions it compiles against exist on the registry:

1. `datacraft-types` — the value and schema vocabulary below core
   (`FieldValue`, field kinds, table/field definitions, properties and the
   shared pure helpers). No internal dependencies (phase 76, L36).
2. `datacraft-expr` — the expression engine on top of `datacraft-types`
   (phase 76, L36).
3. `datacraft-query` — QBE model, criteria parsing, query evaluation and
   native execution on top of `datacraft-expr`/`datacraft-types`. Its own
   `sql-engine` feature carries the optional rusqlite dependency (phase 76,
   L37).
4. `datacraft-core` — the headless engine (command bus, port trait, state,
   snapshots, JSON-RPC transport). It re-exports the query/expression/type
   paths; `sql-engine`, `pdf-export`, `xlsx-export` and `ods-export` are all
   **off by default** (the first forwards to `datacraft-query/sql-engine`, the
   export writers sit behind their own features), so a default-feature core is
   C-free and free of the export stacks; the three client roots enable all
   four.
5. `datacraft-import` — the Access form/report migration tool (binary +
   library). It links `datacraft-core` and `jetdb` 0.4 (MIT OR Apache-2.0,
   pure Rust, no FFI/COM) and is the only family member with a third-party
   reverse-engineering dependency; the adapter is declared in
   `THIRD-PARTY-NOTICES.md` and never linked into the engine. Publish after
   core; `jetdb` 0.4 is already on the registry.
6. `datacraft-jet` — clean-room pure-Rust Jet/ACE backend. Declares
   `datacraft-core` with `default-features = false`: the crate is C-free by
   construction (no rusqlite in its dependency graph) — the declaration pins
   that guarantee independently of core's default set. Two surfaces are
   public and semver-covered: the port-facing API (`Jet4Port`,
   `StorageError`, the `types` vocabulary) and the raw format layer under
   `datacraft_jet::jet` (readers, writers, page/TDEF/row helpers), which
   exists for consumers that need format-level access and for the crate's
   integration tests. The raw layer follows the same semver rules; a
   refactor of its signatures is a minor bump pre-1.0.
7. `datacraft-sqlite` — SQLite backend (rusqlite, statically bundled).
8. `datacraft-csv` — CSV directory driver (ADR-7 out-of-tree proof).
9. `datacraft-xlsx` — Excel workbook read driver (ADR-7; calamine, values
   only, read-only).
10. `datacraft-storage` — driver composite (format-detecting registry plus the
    samples generator) for consumers that want the shipped backends bundled.
11. `datacraft-mcp` — headless stdio JSON-RPC 2.0 endpoint
    (`cargo install datacraft-mcp`).

**Testing surface:** `datacraft_core::port::MockPort` is public on purpose —
it lets out-of-crate clients drive `Core` over the command bus in their own
tests without a database file. Its behaviour is part of the supported API
(the same contract the real drivers implement where they overlap); it is not
a production backend. The modules that only host `impl Core` blocks are
private, so docs.rs shows no empty modules.

**UI layout seam:** `datacraft_ui::layout_probe` (`clear`/`record`/`drain`) is public on purpose — the kittest suites record paint rects through it, because a semantic tree is blind to pixel geometry (step 44.1, H52/T10); it carries no production behaviour.

**Not published:** `datacraft-ui` and `datacraft-cli`. The desktop shell ships
only through the release archives — its value is the application, its
dependency tree (eframe/wgpu/fonts) is large, and it has no library consumer.
The CLI is the fourth client binary, not a library surface: it ships in the
same archives and has no crates.io consumer. Both exclusions are decisions,
not oversights; revisit only if a library consumer appears. (Neither crate
declares `publish = false`; the release checklist stays the gate.)

## Versioning (Semver)

- **Pre-1.0 the family versions in lockstep:** the workspace
  `[workspace.package] version` is the single source of truth (currently
  `0.2.6`). A breaking change bumps the minor (`0.y` → `0.y+1.0`), additions
  and fixes bump the patch. From 1.0 on, standard Semver applies (breaking =
  major). Independent per-crate versions are deliberately postponed until
  after 1.0 — the family is small and releases are coordinated anyway.
- **MSRV:** the workspace `rust-version` (currently 1.98) is binding for
  every published crate. `rust-toolchain.toml` pins the *development*
  toolchain and is not the MSRV contract. An MSRV bump is a minor-version
  change (pre-1.0) and is called out in the changelog.
- **Vocabulary stability (M22/M32):** `Support`, `PortError`, `Command`,
  `Event`, `DisabledReason`, `DatabaseFormat` and `SchemaChange` are
  `#[non_exhaustive]` — adding variants is additive for out-of-tree drivers
  and clients (wildcard match arms). Snapshot structs (`UiStateSnapshot`,
  `DatabaseSnapshot` and the entry types) are **read-only**: field access is
  the contract; constructing or exhaustively destructuring them is not
  (adding a field is an additive change in practice).
- **`DriverCapabilities` field additions (M22 / ADR-7 item 6c):** a new
  capability field is additive **only if** both reference constructors
  (`DriverCapabilities::none()` and `::full()`) carry a value for it.
  Out-of-tree drivers must build their declaration from a reference
  constructor (struct literals re-compile against new fields by design —
  that is the honest price of naming your surface directly).

## Changelog policy

- The root [`CHANGELOG.md`](../CHANGELOG.md) follows the "Keep a Changelog"
  format with an `Unreleased` section between releases. Entries are
  crate-attributed (`core:`, `jet:`, …) because the family releases in
  lockstep.
- The changelog is maintained **per completed phase**: when a phase closes,
  its user-visible changes land in `Unreleased` in one maintenance pass —
  coarse level: grouped, crate-attributed bullets with phase references, no
  per-commit detail. Counts as user-visible: wire and snapshot changes,
  behavior changes, capability changes, compatibility-matrix claims, MSRV
  bumps. Internal work without observable surface gets no entry.
- The `Unreleased` section names its target version in a one-line note
  (`*Next version: …*`), reassessed at every phase close inside the same
  maintenance pass against the semver rule (breaking → minor, additions
  and fixes → patch) — the release-candidate status stays visible between
  releases. The release step replaces the note with the dated version
  heading.
- The release step turns `Unreleased` into the version heading with the
  release date; nothing ships without its changelog section.

## Release checklist (per release)

1. Canonical verification set green on CI `main` (fmt, clippy, tests,
   coverage ≥ 95 %, file-size, hygiene, oracle).
2. Bump the workspace version, date the changelog section — the
   next-version note becomes the dated heading.
3. `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --all-features --no-deps`
   is clean (docs.rs is part of the published surface).
4. `cargo publish --dry-run` per crate **in the order above**; every package
   must build cleanly (`cargo package --list` shows no stray files). The
   listing must also show the crate's **own** `README.md`
   (`crates/datacraft-<name>/README.md`, L44) beside the license files —
   the crates.io page is the per-crate README (purpose, public surface,
   features, MSRV, license, product-page link), never the root product
   README; the root README stays the product entry. A dependent crate's
   dry-run only passes once its path dependency's **version is on the
   registry**, so the chain is verified crate by crate immediately before
   that crate's upload (the v0.2.2 release did exactly that; pre-publish,
   `cargo package --list` is the check that works for all of them).
5. Publish in order; verify `cargo install datacraft-mcp` resolves.
   `scripts/publish-release.ps1` executes steps 4–6 hands-free: guards
   (version, changelog section, free tag, clean tree, green CI for HEAD),
   the ordered resumable publish with index polling and rate-limit retry,
   the `datacraft-mcp` install/version verify, and the annotated tag whose
   push triggers the draft. Run it with `-Plan` first; the upload and the
   draft's publication remain human decisions, and a run that stopped
   midway resumes by re-running the same command (published crates are
   skipped). Local prerequisite: pause the scheduled
   `DataCraft Clean Cargo Targets` task (`scripts/clean-targets.ps1`)
   during the upload - it can empty `target` while cargo verifies a
   tarball (L95, hit during 0.2.6).
6. Push the annotated `v<version>` tag — `release.yml` builds the Windows and
   Linux archives (binaries + samples + third-party notices), the universal2
   macOS `DataCraft.app` in `datacraft-<version>-universal2.dmg`, the Linux
   AppImage (`datacraft-<version>-x86_64.AppImage`, built on the ubuntu-22.04
   glibc baseline) and the Windows per-user installer
   (`datacraft-<version>-setup.exe`, Inno Setup, unsigned), runs the packaged,
   bundle and installer smokes, collects sha256 checksums and drafts the
   GitHub release; a human reviews and publishes the draft.
7. Re-verify the README compatibility matrix plus its evidence in
   `docs/COMPATIBILITY.md` and date-stamp both.

## Signing decision (2026-12-06, final for the 0.2.x line)

**Decision.** The artifacts ship **unsigned**. The maintainer recorded "die
Kosten für das Zertifikat werde ich erst einmal nicht ausgeben" on
2026-12-03 and confirmed that decision on 2026-12-06: no Apple Developer
Program membership and no Windows code-signing certificate for now. Every
artifact is accompanied by `checksums-sha256.txt`; the first-run prompts are
documented in README and COMPATIBILITY instead of being removed. Linux needs
no certificate (the AppImage plus checksums; a free Sigstore/cosign signature
or GitHub build attestation may attach later).

**Dated cost table (fetched 2026-12-03, list prices; re-check before
buying).**

| Option | List price | Notes |
| --- | --- | --- |
| Apple Developer Program | 99 USD/yr | the only path to notarisation; cheapest certificate of the set |
| Certum Open Source Code Signing in the Cloud | 49 €/yr | individual, non-commercial OSS, cloud HSM, CI via SimplySign plus a TOTP secret |
| Certum OSS set | 69 € | card + reader, local signing only, no CI |
| SSL.com IV | 129 USD/yr + eSigner 15 USD/month ≈ 310 USD/yr | or a 249–379 USD YubiKey one-time, no CI |
| SSL.com OV | 129 USD/yr + eSigner | requires a registered organization |
| Azure Artifact Signing | 9,99 USD/month = 119,88 USD/yr | organizations incl. the EU; individual developers only in the US/Canada |
| DigiCert / Sectigo / GoGetSSL EV | 314–568 €/yr | EV; no cheap CI path |
| SignPath Foundation | 0 € for OSS | publisher shows "SignPath Foundation"; their build-provenance gate applies |

**Revisit when** a certificate budget exists, the first-run prompts
demonstrably cost downloads, or a signed identity becomes part of the product
claim. Windows first pick: Certum OSS (49 €) or SignPath (0 €); macOS has no
alternative to the 99 USD membership. When the decision flips, wire the
Windows `signtool` call after the Inno compile and before the installer
smoke, and the macOS `codesign --options runtime` + `notarytool submit
--wait` + `stapler staple` leg on the bundle, then update README,
COMPATIBILITY and ROADMAP §15.

**macOS bundle (2027-01-01, M147).** macOS ships
`datacraft-<version>-universal2.dmg`, containing `DataCraft.app` with both
Apple Silicon and Intel slices, an `.icns`, the three binaries, notices and
read-only samples under `Contents/Resources/samples`. The Samples page finds
that directory; in-place writes are refused and Save As writes a separate
writable copy. `build-bundle.sh` combines the two release targets with `lipo`
and creates the DMG with `hdiutil`; `smoke-bundle.sh` mounts the actual DMG
read-only, opens every sample, checks both architectures and proves the bundle
stays byte- and mode-identical after refused writes and separate-file saves.
The maintainer explicitly approved shipping without a Developer ID signature
or notarisation on 2027-01-01. The app carries an ad-hoc runtime signature;
Gatekeeper approval is documented in README and COMPATIBILITY. Developer ID
signing, `notarytool` and `stapler` remain M148, not a bundle blocker.

**Packaging verification (updated 2027-01-01, M147).** `release.yml` builds
the Windows and Linux archives, the universal2 macOS DMG, the AppImage and the
Windows setup. It runs the packaged and installer smokes plus the macOS DMG
smoke, and collects the
`*.zip`/`*.tar.gz`/`*.dmg`/`*.AppImage`/`*.exe` sha256 sums into
`checksums-sha256.txt` on the draft release. `ci.yml` also builds and smokes
the macOS bundle on pull requests and uploads it as the `macos-bundle`
artifact, so packaging regressions do not wait for a tag.

**AppImage catalog permissions (2026-12-17, M191).** `build-appimage.sh`
normalizes the AppDir to 0755 directories, 0644 regular files and 0755
`AppRun` plus the three binaries - `mktemp -d` otherwise leaves the root
directory 0700 and sandboxed launchers such as the AppImage catalog's
Firejail test answer `AppRun: Permission denied`. `smoke-appimage.sh` checks
the SquashFS directory modes and `AppRun` executable bit (when `unsquashfs`
is available) in addition to extracting and running the bundled CLI. The
README keeps its visible `# DataCraft` headline so the catalog name check
agrees with the repository and AppImage name; the glibc 2.35 note is the
documented Ubuntu 22.04 baseline.

**AppImage runtime keyboard libraries (2026-12-18, M192).** The catalog
retest of v0.2.5 (run 50194297063 on AppImage/appimage.github.io#13833)
got past the permission check but the shell panicked at startup:
`Library libxkbcommon-x11.so could not be loaded`. The catalog runner does
not install `libxkbcommon-x11-0`; winit loads that library with `dlopen`, so
`ldd` on the binary does not show it. `build-appimage.sh` now extracts the
pinned Ubuntu 22.04 `libxkbcommon0`, `libxkbcommon-x11-0` and `libxcb-xkb1`
packages into `usr/lib` (checksum-verified) and `AppRun` prepends `usr/lib`
to `LD_LIBRARY_PATH`; `smoke-appimage.sh` asserts all three libraries exist
and resolve against the bundled directory.

## Repository settings (before the visibility switch)

Recorded decisions (H49, step 37.4). These are GitHub-side settings; they are
applied when the repository goes public — **after** the history rewrite
(M34, which needs force-push) and only on a green CI `main` including macOS
(L10):

| Setting | Decision | Notes |
| --- | --- | --- |
| Secret scanning | enable, with push protection | blocks committing credentials; no secrets exist in the rewritten history |
| Dependabot alerts | enable | dependency alerts for the Cargo/Actions ecosystems |
| Dependabot version updates | deferred | needs a `.github/dependabot.yml`; decide when the first dependency bump cadence is wanted (High-class CI change, separate release) |
| Branch protection on `main` | enable after M34: required checks = Formatting, Lints, Tests (matrix, incl. the CLI smoke), Documentation gate (links, guards, generated pages), Handbook screenshots, Fixture pin integrity, Dependency boundary guard, Rustdoc gate, Oracle, Coverage gate, Hygiene gates; require branches up to date; no force pushes afterwards | the CI job names come from `.github/workflows/ci.yml` and `.github/workflows/screenshots.yml` |
| Issue templates | deferred | plain issues suffice for the initial public phase; templates are a later, independent change |
| `GITHUB_TOKEN` permissions | leave the workflow-declared scopes (`release.yml` needs `contents: write` for the draft release) | no organization-level broad grants |
| Forks / releases / clones | verify zero before the switch | the history rewrite (M34) is only valid while nothing external references the old history |

Order of operations at release time: M34 rewrite → force-push → verify
canonical set + fixture hash gate → apply branch protection → flip
visibility → tag the first public release per the checklist above.

**Status (2026-11-08):** the visibility switch happened (repository is
public; the rewrite is final — never rewrite again). Branch protection
was applied the same day — 12 required checks (the list above, strict
"branches up to date", force-pushes and deletions blocked) — and the
security settings were enabled: secret scanning with push protection,
Dependabot alerts and security updates. The only remaining release
prerequisite is the maintainer's `cargo login` token.

**2026-12-05 (M152/M153):** the `Documentation gate` and `Handbook
screenshots` jobs joined the required set (14 checks). A documentation-only
push skips the heavy Rust jobs; a code push without a UI-area change skips
the screenshot renderer. The skipped checks keep reporting and count as
success, so the protected branch never waits for a check that a path
filter suppressed.

**v0.1.0 (2026-11-08):** all six crates published (each dry-run-verified
immediately before its publish, except core whose workspace dry-run
stood in); `cargo install datacraft-mcp` verified from the registry; the
tag run built and checksum-verified the three archives; the draft
release was recreated from the run's bundle after the draft job's
missing-repo bug (fixed in `5a22d82` for the next tag). The draft awaits
the maintainer's review and publication.

**v0.2.0 (2026-11-14):** the ten-crate family published in the order above
— the crate split (`datacraft-types`, `-expr`, `-query`) and
`datacraft-import` join, and the lockstep minor bump carries the breaking
`sql-engine` default change (off; forwards to the query crate). CI runs
43605443021 (phase 78 tree) and 43605596742 (release commit) were green;
`cargo package --list` was clean for all ten; `cargo install
datacraft-mcp --version 0.2.0` and `cargo install datacraft-import
--version 0.2.0` resolved and ran from the registry. The annotated
`v0.2.0` tag triggered release run 43607675085 (green, 7m52s): three
platform archives plus `checksums-sha256.txt` landed on the draft, which
was published after review at
<https://github.com/RealRauch/datacraft/releases/tag/v0.2.0>.

**v0.2.2 (2026-11-23):** the eleven-crate family published in the order
above, including the new `datacraft-xlsx` (first publication). 0.2.1 was
attempted first and aborted: `datacraft-mcp`'s verification failed because
the `pdf-export` feature embedded the Inter font from outside the
`datacraft-core` tarball; the ten already-uploaded 0.2.1 versions were
yanked, the font plus its OFL text moved into `crates/datacraft-core/assets/`,
and 0.2.2 shipped the fix. CI run 45228569850 (release commit `7562a34`) was
green on ubuntu, windows and macOS; the MCP preflight (`cargo publish
--dry-run -p datacraft-mcp`) passed before its upload; `cargo install
datacraft-mcp --version 0.2.2` resolved and its JSON-RPC `version` answered
`0.2.2`. The annotated `v0.2.2` tag triggered release run 45231742970
(green): three platform archives plus `checksums-sha256.txt` landed on the
draft at <https://github.com/RealRauch/datacraft/releases/tag/v0.2.2>;
published on 2026-11-24 after the maintainer's review (marked Latest).

**v0.2.3 (2026-12-03):** the eleven-crate family published through
`scripts/publish-release.ps1` (the phase-119 automation). Its guards
(workspace version, changelog section, free tag, clean tree, green `ci.yml`
run on the head) passed on CI run 47003722670 (`c580844`); every crate's
`--dry-run` ran against a registry that already carried its dependencies, and
`cargo install datacraft-mcp --version 0.2.3` answered `version: 0.2.3` from
the registry. The annotated `v0.2.3` tag triggered release run 47006526856
(green): three platform archives plus `checksums-sha256.txt` landed on the
draft at <https://github.com/RealRauch/datacraft/releases/tag/v0.2.3>, then
published on 2026-12-03 after the maintainer's review (marked Latest). The
macOS archive is `aarch64-apple-darwin`
as in 0.2.0 and 0.2.2 (the Intel/universal gap is item M147). A first script
run aborted **before any upload** because PowerShell treats a native tool's
stderr as an error (fixed in `c580844`); no crate version was burned.

**v0.2.5 (2026-12-18):** the eleven-crate family published through
`scripts/publish-release.ps1`. Its guards passed on CI run 50183916878
(`bed53a2`, after the macOS Oracle job was rerun), every crate was uploaded
in dependency order, and `cargo install datacraft-mcp --version 0.2.5`
answered `version: 0.2.5` from the registry. The annotated `v0.2.5` tag
triggered release run 50189226375: the first macOS packaging leg was
cancelled after 15 minutes with no runner assigned (infrastructure, not a
build failure), the rerun was green, and the draft at
<https://github.com/RealRauch/datacraft/releases/tag/v0.2.5> was published
on 2026-12-18 (marked Latest). The macOS archive stays
`aarch64-apple-darwin` (M147). The AppImage catalog retest
(AppImage/appimage.github.io#13833) then exposed the missing bundled
xkbcommon-X11 libraries fixed in phase 165 (M192).

**v0.2.6 (2026-12-18):** the eleven-crate family published through
`scripts/publish-release.ps1`; its guards passed on CI run 50201234048
(`56f5876`). The first run uploaded `types`, `expr`, `query`, `core` and
`import`, then the `datacraft-jet` verification failed with a missing
`target` path because this machine's scheduled `clean-targets.ps1` task
emptied the oversized `target` directory mid-run (infrastructure, not a
build failure; no version was burned). Resuming the same script skipped
the five published crates and uploaded `jet`, `sqlite`, `csv`, `xlsx`,
`storage` and `mcp`; `cargo install datacraft-mcp --version 0.2.6`
answered `version: 0.2.6` from the registry. The annotated `v0.2.6` tag
triggered release run 50206537381 (green on all packaging legs and
checksums); the draft at
<https://github.com/RealRauch/datacraft/releases/tag/v0.2.6> was published
on 2026-12-18 (marked Latest). The macOS archive stays
`aarch64-apple-darwin` (M147). The AppImage catalog retest (run
50207787902 on AppImage/appimage.github.io#13833) passed with v0.2.6 and
posted a window screenshot; the catalog still notes the lowercase file
name/desktop `Terminal=false` and suggests a light default theme.

## History rewrite (pre-public, M34)

Executed 2026-11-03 with `git filter-repo --invert-paths` (step 37.5) on the
still-private repository (0 forks, 0 releases, `main` the only branch):

- Removed paths: `fixtures/northwind2007.accdb` (added `cf63492`, the
  unlicensed Northwind 2007 sample retired by H50) and
  `.zcode/plans/plan-sess_0f91246f-6f07-484a-ae52-f5616fada1f1.md`.
- Head mapping: pre-rewrite `main` = `c5a62c8`; rewritten `main` tip =
  `e534c56` (453 commits preserved — the manifest and `.gitignore` edits
  keep the removal commits non-empty, only the blobs are gone).
- Verification on the rewritten tree: `git log --all --name-only` lists
  neither path; the fixture hash gate (`sha256sum -c fixtures/manifest`)
  passes; the canonical verification set is green; a pre-rewrite backup
  bundle was taken locally (contains the removed blob — keep it only as
  long as needed, then delete it so the unlicensed bytes leave the
  machine).
- Known consequence: commit-hash references in the Done Index, the
  archives and older commit messages point into the pre-rewrite history;
  they are historical records and were deliberately left untouched
  (append-only archives are never edited).

**The rewrite is only valid while the repository is private** — never
rewrite after the visibility switch. Force-pushing the rewritten `main`
replaces the remote history; GitHub may retain unreachable objects on its
side for a while, which is acceptable for a private repository with zero
forks and zero releases.
