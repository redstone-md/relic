#!/usr/bin/env bash
# Packs the launcher into Relic.app and a disk image to drag it from.
#
#   build.sh VERSION OUTPUT.dmg BINARY [BINARY...]
#
# Binaries for different processors are joined into one, so players do not
# have to know which Mac they have.
#
# CODESIGN_IDENTITY names a Developer ID certificate in the keychain. Without
# one the app is signed ad hoc: it runs, but macOS warns about it once.
set -euo pipefail

[ $# -ge 3 ] || { echo "usage: $0 VERSION OUTPUT.dmg BINARY..." >&2; exit 2; }
version=$1 output=$2
shift 2

here=$(cd "$(dirname "$0")" && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
app="$work/image/Relic.app"

mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
lipo -create "$@" -output "$app/Contents/MacOS/relic-launcher"
chmod 755 "$app/Contents/MacOS/relic-launcher"
cp "$here/../icons/relic.icns" "$app/Contents/Resources/relic.icns"
sed "s/@VERSION@/$version/g" "$here/Info.plist" >"$app/Contents/Info.plist"
plutil -lint "$app/Contents/Info.plist"

codesign --force --sign "${CODESIGN_IDENTITY:--}" "$app"
codesign --verify --strict "$app"

ln -s /Applications "$work/image/Applications"
hdiutil create -volname Relic -srcfolder "$work/image" -fs HFS+ -format UDZO -ov "$output"
