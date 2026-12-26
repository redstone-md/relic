#!/usr/bin/env bash
# Redraws every icon from docs/assets/logo.svg. The results are committed, so
# this only has to run when the logo changes.
# Needs rsvg-convert (librsvg2-bin), ImageMagick and png2icns (icnsutils).
set -euo pipefail

here=$(cd "$(dirname "$0")" && pwd)
logo="$here/../../docs/assets/logo.svg"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

for size in 16 32 48 64 128 256 512 1024; do
  rsvg-convert -w "$size" -h "$size" "$logo" -o "$work/$size.png"
done

cp "$work/256.png" "$here/relic.png"
cp "$logo" "$here/relic.svg"
convert "$work"/{16,32,48,64,128,256}.png "$here/relic.ico"
png2icns "$here/relic.icns" "$work"/{16,32,48,128,256,512,1024}.png >/dev/null

# The installer's pictures: 24-bit BMP is the only thing NSIS draws.
# Whole-pixel scaling, because the logo is made of 4x4 blocks.
bmp() { # width height mark-size background output
  convert -size "$1x$2" "xc:$4" \
    \( "$work/1024.png" -filter point -resize "$3x$3" \) -gravity center -composite \
    -alpha off -depth 8 -type TrueColor "BMP3:$here/../windows/$5"
}
bmp 164 314 128 '#0d0d0f' welcome.bmp
bmp 150 57 48 '#ffffff' header.bmp
