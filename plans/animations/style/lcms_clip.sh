#!/usr/bin/env bash
# Writes the review clip of one scene of the collection project, three loops on white at 720 pixels and 30 frames a second.
# Usage: SVGOAT=<path of svgoat> lcms_clip.sh <scene>
set -euo pipefail

scene="$1"
engine="${SVGOAT:?set SVGOAT to the svgoat command}"
here="$(cd "$(dirname "$0")" && pwd)"
frames="${TMPDIR:-/tmp}/aps-lcms-clips/$scene"

rm -rf "$frames"
mkdir -p "$frames" "$here/options/lcms"
"$engine" frames "$here/../collection/project.toml" "$scene" "$frames" --fps 30 --width 720
ffmpeg -y -loglevel error -stream_loop 2 -framerate 30 -i "$frames/$scene-%05d.png" \
    -f lavfi -i color=white:s=720x720:r=30 -filter_complex '[1][0]overlay=shortest=1,format=yuv420p' \
    -c:v libx264 -crf 17 -movflags +faststart "$here/options/lcms/$scene.mp4"
echo "$here/options/lcms/$scene.mp4"
