#!/usr/bin/env bash
# Builds datacraft-<version>-x86_64.AppImage (phase 123, item M145).
#
# The AppImage carries the desktop shell plus the CLI and MCP binaries, the
# samples, the desktop entry and the icon; the renderer libraries (libGL,
# libEGL, libVulkan) are deliberately NOT bundled - they belong to the host
# driver (eframe renders through glow). The X11 keyboard library that winit
# loads with dlopen is bundled from the pinned Ubuntu 22.04 packages, because
# minimal hosts (the AppImage catalog test) do not install it (issue #13833,
# M192). Build on the oldest supported glibc base (ubuntu-22.04, glibc 2.35);
# the artifact inherits that baseline.
#
# Usage: packaging/linux/build-appimage.sh [version] [output-dir]
#   version     defaults to the workspace version (cargo metadata)
#   output-dir  defaults to dist
set -euo pipefail
# Keep the packed tree world-traversable: Firejail mounts the SquashFS and
# drops privileges, so a 0700 AppDir root (mktemp's default) makes the
# catalog test fail with "AppRun: Permission denied" (issue #13833).
umask 022

root=$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)
cd "$root"

version="${1:-}"
if [ -z "$version" ]; then
  if ! command -v jq >/dev/null 2>&1; then
    echo "jq is required to read the workspace version (or pass it as \$1)" >&2
    exit 1
  fi
  version=$(cargo metadata --no-deps --format-version 1 |
    jq -r '.packages[] | select(.name == "datacraft-core") | .version')
fi
outdir="${2:-dist}"
mkdir -p "$outdir"

for bin in datacraft datacraft-cli datacraft-mcp; do
  if [ ! -x "target/release/$bin" ]; then
    echo "missing target/release/$bin — run cargo build --release first" >&2
    exit 1
  fi
done

appdir=$(mktemp -d)
chmod 755 "$appdir"
tools=$(mktemp -d)
trap 'rm -rf "$appdir" "$tools"' EXIT

install -Dm755 target/release/datacraft "$appdir/usr/bin/datacraft"
install -Dm755 target/release/datacraft-cli "$appdir/usr/bin/datacraft-cli"
install -Dm755 target/release/datacraft-mcp "$appdir/usr/bin/datacraft-mcp"
install -Dm644 assets/datacraft.desktop "$appdir/usr/share/applications/datacraft.desktop"
install -Dm644 assets/app-icon/datacraft-256.png \
  "$appdir/usr/share/icons/hicolor/256x256/apps/datacraft.png"
install -Dm644 assets/app-icon/datacraft-256.png "$appdir/datacraft.png"
install -Dm644 assets/datacraft.desktop "$appdir/datacraft.desktop"
cp -r samples "$appdir/samples"
cp THIRD-PARTY-NOTICES.md "$appdir/"

# Runtime libraries winit/glutin dlopen (issue #13833, M192): the pinned
# Ubuntu 22.04 packages are extracted so the build does not depend on the
# runner image carrying libxkbcommon-x11-0. Checksums pin the exact bytes.
mkdir -p "$tools/sysroot" "$appdir/usr/lib"
while read -r url sum; do
  deb="$tools/$(basename "$url")"
  curl -fsSL -o "$deb" "$url"
  echo "$sum  $deb" | sha256sum -c -
  dpkg-deb -x "$deb" "$tools/sysroot"
done <<'DEBS'
http://archive.ubuntu.com/ubuntu/pool/main/libx/libxkbcommon/libxkbcommon0_1.4.0-1_amd64.deb a0470edb237d52b71ad41f755c043164abed01423585ed5ea19525b3baaf84f7
http://archive.ubuntu.com/ubuntu/pool/main/libx/libxkbcommon/libxkbcommon-x11-0_1.4.0-1_amd64.deb e29c40fab6e0f055218aee4c7e60cd61ea82283229d7ac7ac02e226e92a5b0d5
http://archive.ubuntu.com/ubuntu/pool/main/libx/libxcb/libxcb-xkb1_1.14-3ubuntu3_amd64.deb 4cf69af3ff6a60b63f9f6ea6e7d27471114c6bcbcf3f981f7b88f361029e5eb8
DEBS
for lib in libxkbcommon.so.0 libxkbcommon-x11.so.0 libxcb-xkb.so.1; do
  cp -L "$tools/sysroot/usr/lib/x86_64-linux-gnu/$lib" "$appdir/usr/lib/$lib"
done

cat >"$appdir/AppRun" <<'APPRUN'
#!/bin/sh
# AppImage entry point: the desktop shell; the CLI and MCP binaries sit next
# to it under usr/bin. usr/lib carries the dlopen'd keyboard libraries
# (libxkbcommon-X11); prepend it without discarding a caller's path.
set -e
here=$(dirname "$(readlink -f "$0")")
if [ -d "$here/usr/lib" ]; then
  export LD_LIBRARY_PATH="$here/usr/lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
fi
exec "$here/usr/bin/datacraft" "$@"
APPRUN
chmod 755 "$appdir/AppRun"

# Normalize the packed permissions before appimagetool stores them in the
# SquashFS: every directory world-traversable, every regular file readable,
# and the entry point plus the three binaries executable (issue #13833).
find "$appdir" -type d -exec chmod 755 {} +
find "$appdir" -type f -exec chmod 644 {} +
chmod 755 "$appdir/AppRun" \
  "$appdir/usr/bin/datacraft" \
  "$appdir/usr/bin/datacraft-cli" \
  "$appdir/usr/bin/datacraft-mcp"
if find "$appdir" -type d ! -perm -o+rx -print -quit | grep -q .; then
  echo "AppDir contains a directory that is not world-traversable (0755 required)" >&2
  exit 1
fi
if ! find "$appdir/AppRun" -type f -perm -o+x -print -quit | grep -q .; then
  echo "AppRun is not world-executable (0755 required)" >&2
  exit 1
fi

# Pinned tool and runtime (not @latest): a new release must not silently
# change the artifact, and both checksums make the downloads verifiable.
appimagetool="$tools/appimagetool-x86_64.AppImage"
curl -fsSL -o "$appimagetool" \
  https://github.com/AppImage/appimagetool/releases/download/1.9.1/appimagetool-x86_64.AppImage
echo "ed4ce84f0d9caff66f50bcca6ff6f35aae54ce8135408b3fa33abfc3cb384eb0  $appimagetool" |
  sha256sum -c -
chmod +x "$appimagetool"

# appimagetool otherwise downloads the runtime from the moving `continuous`
# tag; the dated release keeps the embedded runtime bytes fixed.
runtime="$tools/runtime-x86_64"
curl -fsSL -o "$runtime" \
  https://github.com/AppImage/type2-runtime/releases/download/20251108/runtime-x86_64
echo "2fca8b443c92510f1483a883f60061ad09b46b978b2631c807cd873a47ec260d  $runtime" |
  sha256sum -c -

output="$outdir/datacraft-$version-x86_64.AppImage"
rm -f "$output"
# APPIMAGE_EXTRACT_AND_RUN: run the tool itself without FUSE (the runner may
# carry no libfuse2); the produced AppImage is a normal FUSE2 image.
APPIMAGE_EXTRACT_AND_RUN=1 ARCH=x86_64 "$appimagetool" \
  --no-appstream --runtime-file "$runtime" "$appdir" "$output"
echo "built $output"
