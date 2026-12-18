#!/usr/bin/env bash
# Boots the AppImage (phase 123, item M145): extract it without FUSE and open
# the pinned Jet fixture, the bundled samples and a throwaway CSV directory
# through the bundled CLI. An artifact nobody boots is unverified
# (LESSONS #27).
#
# Usage: packaging/linux/smoke-appimage.sh <path-to-AppImage>
set -euo pipefail

appimage=$(readlink -f "$1")
root=$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)
workdir=$(mktemp -d)
trap 'rm -rf "$workdir"' EXIT

# --appimage-extract needs no FUSE; the image is mounted only for the GUI.
(cd "$workdir" && "$appimage" --appimage-extract >/dev/null)
base="$workdir/squashfs-root"
cli="$base/usr/bin/datacraft-cli"

# Firejail mounts the SquashFS and drops privileges; the AppImage catalog test
# fails with "AppRun: Permission denied" when the image's root directory or
# AppRun is not world-traversable/executable (issue #13833). --appimage-extract
# creates squashfs-root itself with 0755, so inspect the SquashFS listing when
# unsquashfs is available, and always check the extracted AppRun mode.
if [ ! -x "$base/AppRun" ]; then
  echo "::error::AppRun is not executable after extraction" >&2
  exit 1
fi

# winit loads the X11 keyboard library with dlopen, so ldd on the binary does
# not show it: the AppImage must carry libxkbcommon-x11 and its companions
# (the catalog runner installs no libxkbcommon-x11-0 package; issue #13833,
# M192). AppRun points the loader at usr/lib.
for lib in libxkbcommon-x11.so.0 libxkbcommon.so.0 libxcb-xkb.so.1; do
  if [ ! -f "$base/usr/lib/$lib" ]; then
    echo "::error::AppImage is missing bundled runtime library usr/lib/$lib" >&2
    exit 1
  fi
done
if ! grep -q 'LD_LIBRARY_PATH="$here/usr/lib' "$base/AppRun"; then
  echo "::error::AppRun does not prepend usr/lib to LD_LIBRARY_PATH" >&2
  exit 1
fi
if ! xkb_ldd=$(LD_LIBRARY_PATH="$base/usr/lib" ldd "$base/usr/lib/libxkbcommon-x11.so.0" 2>&1); then
  echo "::error::bundled libxkbcommon-x11.so.0 cannot be resolved" >&2
  printf '%s\n' "$xkb_ldd" >&2
  exit 1
fi
if grep -q 'not found' <<<"$xkb_ldd" ||
  ! grep -q "libxkbcommon.so.0 => $base/usr/lib/libxkbcommon.so.0" <<<"$xkb_ldd"; then
  echo "::error::bundled libxkbcommon-x11.so.0 does not resolve against usr/lib" >&2
  printf '%s\n' "$xkb_ldd" >&2
  exit 1
fi
if command -v unsquashfs >/dev/null 2>&1; then
  offset=$("$appimage" --appimage-offset)
  if ! unsquashfs -o "$offset" -ll "$appimage" |
    awk '
      $1 ~ /^d/ && substr($1, 10, 1) != "x" {
        print "::error::AppImage directory is not world-traversable (0755 required): " $0
        bad = 1
      }
      END { exit bad }
    '; then
    exit 1
  fi
  if ! unsquashfs -o "$offset" -ll "$appimage" |
    awk '
      $NF == "squashfs-root/AppRun" {
        found = 1
        if (substr($1, 10, 1) != "x") {
          print "::error::AppRun is not world-executable in the AppImage (0755 required): " $0
          bad = 1
        }
      }
      END {
        if (!found) { print "::error::AppRun missing from the AppImage"; exit 1 }
        exit bad
      }
    '; then
    exit 1
  fi
fi

assert_open() {
  local label="$1" path="$2" out rc
  set +e
  out=$("$cli" open "$path" --json 2>"$workdir/stderr.txt")
  rc=$?
  set -e
  if [ "$rc" -ne 0 ] || ! grep -q 'DatabaseOpened' <<<"$out"; then
    echo "::error::AppImage smoke ${label} failed (rc=${rc})" >&2
    echo "--- stdout ---" >&2
    printf '%s\n' "$out" >&2
    echo "--- stderr ---" >&2
    cat "$workdir/stderr.txt" >&2
    exit 1
  fi
  echo "AppImage smoke ${label}: ok"
}

assert_open "jet-fixture" "$root/fixtures/testV2000.mdb"
assert_open "samples-demo" "$base/samples/bike_shop.mdb"
mkdir -p "$workdir/csvdb"
printf 'id,name\n1,Ada\n' >"$workdir/csvdb/people.csv"
printf 'person_id,city\n1,Berlin\n' >"$workdir/csvdb/cities.csv"
assert_open "csv-directory" "$workdir/csvdb"
