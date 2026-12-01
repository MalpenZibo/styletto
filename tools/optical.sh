#!/bin/sh
# The optical factor an icon in icons/ takes in the icons! table of
# src/foundations/icons.rs: its ink measured on Lucide's 24 grid, stroke
# included, and where that ink starts on the left and the top. The four
# numbers are a device's in CHARGED, in the same file. A glyph 20 wide or more and 15 high or less takes `@ WIDEST`,
# up to 18 high `@ WIDE`, anything else none. Icons that take each other's
# place keep one factor, whatever a narrower one measures: the table says
# which, above the battery icons.
#   tools/optical.sh battery wifi mic        # files in icons/, without .svg
#   tools/optical.sh                         # every icon
# Needs ImageMagick (magick).
set -e
cd "$(dirname "$0")/../icons"
[ $# -gt 0 ] || set -- $(ls *.svg | sed 's/\.svg$//')
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
for name in "$@"; do
    # Drawn black on white ten times over: 240 pixels for the 24 grid.
    sed 's/currentColor/black/g' "$name.svg" > "$tmp/icon.svg"
    size=$(magick -density 960 -background white "$tmp/icon.svg" -flatten -trim \
        -format '%w %h %X %Y' info: 2>/dev/null) || {
        echo "$name: ImageMagick could not draw it" >&2
        exit 1
    }
    echo "$size" |
        awk -v name="$name" '{
            w = $1 / 10; h = $2 / 10; x = $3 / 10; y = $4 / 10
            factor = "none"
            if (w >= 20 && h <= 15) factor = "@ WIDEST"
            else if (w >= 20 && h <= 18) factor = "@ WIDE"
            printf "%-22s %4.1f x %4.1f  from %4.1f, %4.1f  %s\n", name, w, h, x, y, factor
        }'
done
