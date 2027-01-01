# Install DataCraft

This page gets DataCraft from a download to a running window, with the
sample database open. Pick the route for your system; the archive works
everywhere.

Allow about five minutes. You do not need a Rust toolchain unless you
choose the source build at the end.

## What you can download

Every release page carries these files:

| Your system | File | What it is |
| --- | --- | --- |
| Windows | `datacraft-<version>-x86_64-pc-windows-msvc.zip` | Portable folder; unpack and run |
| Windows | `datacraft-<version>-setup.exe` | Per-user installer with Start Menu and uninstall entry |
| Linux | `datacraft-<version>-x86_64-unknown-linux-gnu.tar.gz` | Portable folder; unpack and run |
| Linux | `datacraft-<version>-x86_64.AppImage` | One file; make it executable and run |
| macOS | `datacraft-<version>-universal2.dmg` | Apple Silicon and Intel app; drag it to Applications |
| All | `checksums-sha256.txt` | One SHA-256 line per file |

Every package contains the desktop shell (`datacraft`), the CLI
(`datacraft-cli`), the MCP endpoint (`datacraft-mcp`), the sample databases
and the third-party notices. Portable archives keep samples under `samples/`;
the macOS app keeps them under `Contents/Resources/samples`.

The current artifacts have no platform code-signing identity. The first-run
warnings are described per system below; they are a property of the download,
not of your machine.

## Windows

### The portable zip

1. Unpack the zip. Keep the folder together: the samples live beside the
   binaries.
2. Start `datacraft.exe`.

Nothing needs to be installed, and nothing is written into the folder.
Your preferences still live in the settings file described below.

### The installer

The installer is per-user: it asks for no administrator password and
installs under your own profile.

1. Start `datacraft-<version>-setup.exe`.
2. Leave **Create a desktop icon** unticked unless you want one.
3. Leave **Add the DataCraft CLI and MCP endpoint to the user PATH** unticked
   unless you plan to run `datacraft-cli` or `datacraft-mcp` from a terminal.
   The task only changes *your* `PATH`; a terminal that is already open does
   not see it until it is restarted.
4. Finish. **DataCraft** appears in the Start Menu and in **Apps & Features**.

The installer deliberately registers no file associations: the desktop
binary takes no path argument, so a double-clicked database would open an
empty window.

**SmartScreen.** Because the installer is unsigned, Windows may show
"Windows protected your PC". Choose **More info**, then **Run anyway**. The
checksum below lets you confirm the file you have is the one the release
page published.

### Verify the download (Windows)

In PowerShell, in the folder that holds both the archive and
`checksums-sha256.txt` (replace `<version>` with the version you
downloaded):

```powershell
Get-FileHash .\datacraft-<version>-setup.exe -Algorithm SHA256
Get-Content .\checksums-sha256.txt | Select-String 'setup'
```

The two hashes must match. The same pattern works for the zip.

## Linux

### The tarball

```bash
tar -xzf datacraft-<version>-x86_64-unknown-linux-gnu.tar.gz
cd datacraft-<version>-x86_64-unknown-linux-gnu
./datacraft
```

### The AppImage

```bash
chmod +x datacraft-<version>-x86_64.AppImage
./datacraft-<version>-x86_64.AppImage
```

The image is built on Ubuntu 22.04, so it needs a glibc 2.35 or newer. It
mounts itself through FUSE 2 (`libfuse2` on Debian/Ubuntu, `fuse2` on some
distributions). Without FUSE, start it in extract-and-run mode:

```bash
./datacraft-<version>-x86_64.AppImage --appimage-extract-and-run
```

The image carries a desktop entry and icon; desktops that integrate
AppImages register them, otherwise start the file from your file manager.
The bundled `datacraft-cli` and `datacraft-mcp` are inside the image — use
the tarball if you want them as plain files.

### Verify the download (Linux and macOS)

```bash
sha256sum -c checksums-sha256.txt
```

or, on macOS, `shasum -a 256 -c checksums-sha256.txt`. Run it in the folder
that holds the downloaded files; lines for files you did not download are
reported as missing, which is expected.

## macOS

Open `datacraft-<version>-universal2.dmg` and drag **DataCraft.app** to the
**Applications** link in the image, then eject the image. The universal binary
runs on Apple Silicon and Intel Macs with macOS 11 or newer. The app contains
the desktop shell, CLI, MCP endpoint, notices and samples; no separate folder
needs to stay beside it.

The app is ad-hoc signed but not Developer ID signed or notarised. If
Gatekeeper refuses it, first verify the checksum, then allow it once under
**System Settings → Privacy & Security → Open Anyway**. On macOS 15 the
right-click bypass is not reliable. You can instead remove the quarantine
attribute once:

```bash
xattr -dr com.apple.quarantine /Applications/DataCraft.app
```

Bundled samples are read-only, so opening one never changes the app. Use
**File > Save > Save a Copy** to write your changes to a separate writable
database file.

## Build from source

Rust 1.98 is required; `rust-toolchain.toml` pins the exact version and
`rustup` installs it on the first build. A newer toolchain is not needed.

```bash
git clone https://github.com/RealRauch/datacraft
cd datacraft
cargo run -p datacraft-ui        # the desktop shell
cargo build --release            # datacraft, datacraft-cli, datacraft-mcp
```

The release binaries land in `target/release/`. Building does not need any
database library on the system: the Jet/ACE and SQLite backends are Rust
code and a statically bundled SQLite.

## First launch

With no database open, DataCraft shows the **File** backstage. Choose
**Samples**, then **Bike Shop** — the shipped sample opens in the datasheet
and the window title names the database and its format.

From there, [first steps](first-steps.md) walks through the shell.

## Where your settings live

Preferences — language, appearance, window geometry, recent files — are
stored in `ui.json` in your platform's configuration folder:

| System | Folder |
| --- | --- |
| Windows | `%APPDATA%\datacraft\ui.json` |
| Linux | `~/.config/datacraft/ui.json` |
| macOS | `~/Library/Application Support/datacraft/ui.json` |

The settings file is separate from every database. Deleting it resets the
interface; it resets no data.

## Updating and uninstalling

To update, replace the portable folder or `DataCraft.app` with the new one,
or run the newer installer over the installed version — your databases and
`ui.json` are not touched. The project is pre-1.0; read the release notes
before a minor upgrade.

On Windows, uninstall through **Apps & Features** (or the Start Menu
entry's **Uninstall**). On macOS, delete `DataCraft.app` from Applications;
on Linux, delete the portable folder or AppImage. No route removes a database
you created; only the program files and, on Windows, the installer's Start
Menu and `PATH` entries go away.

## When something refuses

- **SmartScreen or antivirus blocks the download.** The artifacts are
  unsigned; compare the SHA-256 with `checksums-sha256.txt` and use the
  documented "Run anyway" path. Never continue with a hash mismatch.
- **The AppImage does not start.** Install `libfuse2`, or use
  `--appimage-extract-and-run`.
- **The macOS app is refused.** Verify its checksum, then use **Open Anyway**
  or the quarantine command above. The universal2 app already includes Intel
  Macs; no source build is needed.
- **The window opens but no sample appears.** The portable build needs its
  `samples/` folder beside the binary; the installer, AppImage and macOS app
  carry it already.

The verified set of formats and paths — and what DataCraft deliberately does
not do — is the
[compatibility matrix](../../../README.md#compatibility-matrix-verified-2026-12-18).
