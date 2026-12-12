#!/usr/bin/env bash
# Writes the review clip of one playlist of the collection project, played once on white at 720 pixels and 30 frames a second, and for the n-th span of frames `first-last` (counted from 0) the strip `join-<n>.png` of seven frames spread evenly over it.
# Usage: SVGOAT=<path of svgoat> [BROWSERS=<browsers drawing at once, 8 when unset>] lcms_playlist.sh <playlist> [<first>-<last> ...]
set -euo pipefail

playlist="$1"
shift
engine="${SVGOAT:?set SVGOAT to the svgoat command}"
browser="$(command -v chromium || command -v google-chrome || true)"
: "${browser:?install chromium or google-chrome to draw the frames}"
here="$(cd "$(dirname "$0")" && pwd)"
frames="${TMPDIR:-/tmp}/aps-lcms-clips/$playlist"

rm -rf "$frames"
mkdir -p "$frames/pages" "$here/options/lcms"
"$engine" build "$here/../collection/project.toml" "$frames/built"
drawing="$frames/built/playlists/$playlist.svg"
seconds="$(grep -o 'animation-duration:[0-9.]*s' "$drawing" | head -n 1 | tr -cd '0-9.')"
count="$(awk -v seconds="$seconds" 'BEGIN { printf "%d", seconds * 30 + 0.5 }')"

draw() {
    local page="$frames/pages/$1"
    {
        awk -v frame="$1" 'BEGIN { printf "<!doctype html><meta charset=\"utf-8\"><style>html,body{margin:0;background:#fff;overflow:hidden}svg{display:block;width:720px;height:720px}svg *{animation-delay:-%.6fs!important;animation-play-state:paused!important}</style>", frame / 30 }'
        cat "$drawing"
    } > "$page.html"
    # Headless Chromium gives the page less height than its window, so the window is taller than the frame.
    "$browser" --headless --disable-gpu --disable-dev-shm-usage --no-first-run --hide-scrollbars \
        "--user-data-dir=$page.browser" --window-size=720,1080 "--screenshot=$frames/$playlist-$1.png" "file://$page.html" 2> /dev/null
    rm -rf "$page.browser" "$page.html"
}
export -f draw
export frames playlist drawing browser

seq -f '%05.0f' 0 "$((count - 1))" | xargs -P "${BROWSERS:-8}" -I '{}' bash -c 'draw {}'
ffmpeg -y -loglevel error -framerate 30 -i "$frames/$playlist-%05d.png" \
    -vf crop=720:720:0:0,format=yuv420p -c:v libx264 -crf 17 -movflags +faststart "$here/options/lcms/$playlist.mp4"
echo "$here/options/lcms/$playlist.mp4"

number=0
for span in "$@"; do
    number=$((number + 1))
    first="${span%-*}"
    last="${span#*-}"
    inputs=()
    cells=""
    row=""
    for index in 0 1 2 3 4 5 6; do
        frame=$(((first * (6 - index) + last * index + 3) / 6))
        inputs+=(-i "$(printf '%s/%s-%05d.png' "$frames" "$playlist" "$frame")")
        cells+="[$index]crop=720:720:0:0,scale=360:360:flags=lanczos,pad=368:368:4:4:color=0xD0D0D0[cell$index];"
        row+="[cell$index]"
    done
    ffmpeg -y -loglevel error "${inputs[@]}" -filter_complex "$cells${row}hstack=inputs=7" -frames:v 1 "$here/options/lcms/join-$number.png"
    echo "$here/options/lcms/join-$number.png"
done
