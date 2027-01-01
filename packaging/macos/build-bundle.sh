#!/usr/bin/env bash
# Builds DataCraft.app and datacraft-<version>-universal2.dmg (M147).
# Expects release binaries for aarch64-apple-darwin and x86_64-apple-darwin.
# Ad-hoc signatures make the local bundle launchable; Developer ID signing and
# notarisation remain the separate M148 decision.
#
# Usage: packaging/macos/build-bundle.sh [version] [output-dir]
set -euo pipefail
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
outdir=$(cd "$outdir" && pwd)

for tool in lipo iconutil sips plutil codesign ditto hdiutil; do
  if ! command -v "$tool" >/dev/null 2>&1; then
    echo "required macOS tool not found: $tool" >&2
    exit 1
  fi
done

app="$outdir/DataCraft.app"
remove_tree() {
  chmod -R u+w "$1" 2>/dev/null || true
  rm -rf "$1"
}
workdir=$(mktemp -d)
trap 'remove_tree "$workdir"' EXIT
remove_tree "$app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
install -m 644 packaging/macos/Info.plist "$app/Contents/Info.plist"
plutil -replace CFBundleShortVersionString -string "$version" "$app/Contents/Info.plist"
plutil -replace CFBundleVersion -string "$version" "$app/Contents/Info.plist"
plutil -lint "$app/Contents/Info.plist"

for bin in datacraft datacraft-cli datacraft-mcp; do
  arm="target/aarch64-apple-darwin/release/$bin"
  intel="target/x86_64-apple-darwin/release/$bin"
  if [ ! -x "$arm" ] || [ ! -x "$intel" ]; then
    echo "missing universal2 input for $bin — build both release targets first" >&2
    exit 1
  fi
  lipo -create "$arm" "$intel" -output "$app/Contents/MacOS/$bin"
  chmod 755 "$app/Contents/MacOS/$bin"
  codesign --force --sign - --options runtime --timestamp=none \
    "$app/Contents/MacOS/$bin"
done

iconset="$workdir/datacraft.iconset"
mkdir -p "$iconset"
render_icon() {
  local size="$1" name="$2"
  sips -z "$size" "$size" assets/app-icon/datacraft-macos-512.png \
    --out "$iconset/$name" >/dev/null
}
render_icon 16 icon_16x16.png
render_icon 32 icon_16x16@2x.png
render_icon 32 icon_32x32.png
render_icon 64 icon_32x32@2x.png
render_icon 128 icon_128x128.png
render_icon 256 icon_128x128@2x.png
render_icon 256 icon_256x256.png
render_icon 512 icon_256x256@2x.png
render_icon 512 icon_512x512.png
render_icon 1024 icon_512x512@2x.png
iconutil -c icns "$iconset" -o "$app/Contents/Resources/datacraft.icns"

mkdir -p "$app/Contents/Resources/samples"
for sample in samples/*; do
  install -m 444 "$sample" "$app/Contents/Resources/samples/$(basename "$sample")"
done
chmod 555 "$app/Contents/Resources/samples"
install -m 444 THIRD-PARTY-NOTICES.md "$app/Contents/Resources/THIRD-PARTY-NOTICES.md"

codesign --force --sign - --options runtime --timestamp=none "$app"
codesign --verify --verbose=2 "$app"

dmg_root="$workdir/dmg"
mkdir -p "$dmg_root"
ditto "$app" "$dmg_root/DataCraft.app"
ln -s /Applications "$dmg_root/Applications"
dmg="$outdir/datacraft-$version-universal2.dmg"
rm -f "$dmg"
hdiutil create -ov -format UDZO -volname "DataCraft $version" \
  -srcfolder "$dmg_root" "$dmg"
hdiutil verify "$dmg"

echo "built $app"
echo "built $dmg"
