#!/usr/bin/env bash
# Mounts the produced DMG and boots its bundled CLI (M147, LESSONS #27).
# Every sample opens read-only; in-place writes fail; Save As produces a
# separate writable copy; the mounted bundle stays byte- and mode-identical.
#
# Usage: packaging/macos/smoke-bundle.sh <path-to-dmg>
set -euo pipefail

if [ "$#" -ne 1 ] || [ ! -f "$1" ]; then
  echo "usage: packaging/macos/smoke-bundle.sh <path-to-dmg>" >&2
  exit 2
fi
root=$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)
dmg=$(cd "$(dirname "$1")" && pwd)/$(basename "$1")
workdir=$(mktemp -d)
mounted=0
cleanup() {
  if [ "$mounted" -eq 1 ] && ! hdiutil detach "$workdir/mnt" -quiet; then
    echo "warning: could not detach $workdir/mnt" >&2
  fi
  rm -rf "$workdir"
}
trap cleanup EXIT

mkdir -p "$workdir/mnt"
hdiutil attach -readonly -nobrowse -mountpoint "$workdir/mnt" "$dmg" >/dev/null
mounted=1
app="$workdir/mnt/DataCraft.app"
resources="$app/Contents/Resources"
cli="$app/Contents/MacOS/datacraft-cli"

fail() {
  echo "::error::macOS bundle smoke: $*" >&2
  exit 1
}

[ -d "$app" ] || fail "DataCraft.app is missing from the DMG"
[ -L "$workdir/mnt/Applications" ] || fail "the Applications drag link is missing"
[ "$(readlink "$workdir/mnt/Applications")" = "/Applications" ] ||
  fail "the Applications link does not point to /Applications"
plutil -lint "$app/Contents/Info.plist" >/dev/null
[ "$(plutil -extract CFBundleExecutable raw "$app/Contents/Info.plist")" = "datacraft" ] ||
  fail "CFBundleExecutable is not datacraft"
[ "$(plutil -extract CFBundleIdentifier raw "$app/Contents/Info.plist")" = "com.realrauch.datacraft" ] ||
  fail "unexpected CFBundleIdentifier"
[ -f "$resources/datacraft.icns" ] || fail "the application icon is missing"
[ -f "$resources/THIRD-PARTY-NOTICES.md" ] || fail "third-party notices are missing"

for bin in datacraft datacraft-cli datacraft-mcp; do
  executable="$app/Contents/MacOS/$bin"
  [ -x "$executable" ] || fail "$bin is not executable"
  arches=$(lipo -info "$executable")
  grep -q 'x86_64' <<<"$arches" || fail "$bin has no x86_64 slice"
  grep -q 'arm64' <<<"$arches" || fail "$bin has no arm64 slice"
  codesign --verify --verbose=2 "$executable" >/dev/null 2>&1 ||
    fail "$bin fails codesign verification"
done
codesign --verify --verbose=2 "$app" >/dev/null 2>&1 ||
  fail "the app bundle fails codesign verification"

expected=0
for source in "$root"/samples/*; do
  name=$(basename "$source")
  bundled="$resources/samples/$name"
  [ -f "$bundled" ] || fail "sample $name is missing"
  cmp -s "$source" "$bundled" || fail "sample $name differs from the source bytes"
  [ "$(stat -f '%A' "$bundled")" = "444" ] || fail "sample $name is not mode 0444"
  case "$name" in
    *.mdb|*.sqlite) expected=$((expected + 1)) ;;
  esac
done
[ "$(stat -f '%A' "$resources/samples")" = "555" ] ||
  fail "the samples directory is not mode 0555"

snapshot() {
  (
    cd "$app"
    find . -print | sort
    find . -type f -exec shasum -a 256 {} + | sort
    find . -exec stat -f '%A %N' {} + | sort
  )
}
snapshot >"$workdir/before.txt"

assert_open() {
  local label="$1" path="$2" out rc
  set +e
  out=$("$cli" open "$path" --json 2>"$workdir/stderr.txt")
  rc=$?
  set -e
  if [ "$rc" -ne 0 ] || ! grep -q 'DatabaseOpened' <<<"$out"; then
    echo "--- stdout ---" >&2
    printf '%s\n' "$out" >&2
    echo "--- stderr ---" >&2
    cat "$workdir/stderr.txt" >&2
    fail "open failed for $label (rc=$rc)"
  fi
  echo "macOS smoke open $label: ok"
}

opened=0
for sample in "$resources"/samples/*; do
  case "$sample" in
    *.mdb|*.sqlite)
      assert_open "$(basename "$sample")" "$sample"
      opened=$((opened + 1))
      ;;
  esac
done
[ "$opened" -eq "$expected" ] || fail "opened $opened samples, expected $expected"

create_command='{"CreateTable":{"definition":{"name":"SmokeProbe","fields":[{"name":"note","kind":{"type":"memo"},"properties":{"caption":null,"input_mask":null,"format":null,"default_value":null,"validation_rule":null,"validation_text":null,"calculated":null,"required":false,"allow_zero_length":false,"indexed":"none"}}]}}}'

for extension in mdb sqlite; do
  sample="$resources/samples/bike_shop.$extension"
  [ -f "$sample" ] || fail "bike_shop.$extension is required for the write smoke"
  set +e
  refusal=$("$cli" exec '{"DropTable":{"table":"Bikes"}}' --db "$sample" 2>&1)
  rc=$?
  set -e
  if [ "$rc" -eq 0 ] && ! grep -q 'Failed' <<<"$refusal"; then
    fail "an in-place write unexpectedly succeeded on bike_shop.$extension"
  fi
  grep -Eq 'read-only|drop.tables|DropTables' <<<"$refusal" ||
    fail "the bike_shop.$extension refusal does not name the read-only boundary: $refusal"

  copy="$workdir/bike_shop-copy.$extension"
  printf -v save_command '{"SaveDatabaseAs":{"path":"%s","password":null}}' "$copy"
  if ! saved=$("$cli" exec "$save_command" --db "$sample" 2>&1); then
    fail "Save As failed for bike_shop.$extension: $saved"
  fi
  grep -q 'DatabaseSavedAs' <<<"$saved" ||
    fail "Save As returned no DatabaseSavedAs event for bike_shop.$extension: $saved"
  assert_open "saved bike_shop.$extension copy" "$copy"
  if ! modified=$("$cli" exec "$create_command" --db "$copy" 2>&1); then
    fail "the separate bike_shop.$extension copy is not writable: $modified"
  fi
  if grep -q 'Failed' <<<"$modified"; then
    fail "the separate bike_shop.$extension copy refused a write: $modified"
  fi
  echo "macOS smoke read-only/save-as bike_shop.$extension: ok"
done

snapshot >"$workdir/after.txt"
if ! diff -u "$workdir/before.txt" "$workdir/after.txt"; then
  fail "the application bundle changed during the smoke run"
fi
codesign --verify --verbose=2 "$app" >/dev/null 2>&1 ||
  fail "the app bundle signature changed during the smoke run"
echo "macOS bundle smoke: all checks passed"
