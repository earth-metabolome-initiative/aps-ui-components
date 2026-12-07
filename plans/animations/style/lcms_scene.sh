#!/usr/bin/env bash
# Builds one scene of the injection on the LC-MS for review. It writes the still of its key poses, the drawings and the scenes of the
# collection project, the diagnostics of the engine for the scene, its clip, and a strip of the frames named after the scene.
# Usage: SVGOAT=<path of svgoat> lcms_scene.sh <scene> [frame ...]
set -euo pipefail

scene="$1"
shift
engine="${SVGOAT:?set SVGOAT to the svgoat command}"
here="$(cd "$(dirname "$0")" && pwd)"
project="$here/../collection"
frames="${TMPDIR:-/tmp}/aps-lcms-clips/$scene"

(cd "$here" && python3 lcms_stills.py "$scene" >/dev/null)
(cd "$project" && python3 export_assets.py >/dev/null && python3 replay_injection.py >/dev/null)
"$engine" check "$project/project.toml" 2>&1 | grep -E "\] $scene |^done" || true
"$here/lcms_clip.sh" "$scene"
if [ "$#" -gt 0 ]; then
    inputs=()
    for frame in "$@"; do
        inputs+=("$frames/$scene-$(printf '%05d' "$frame").png")
    done
    python3 - "$frames-strip.png" "${inputs[@]}" <<'PY'
import sys

from PIL import Image

target, *sources = sys.argv[1:]
side, gap = 300, 6
strip = Image.new("RGB", ((side + gap) * len(sources) - gap, side), "white")
for index, source in enumerate(sources):
    frame = Image.open(source).convert("RGBA")
    ground = Image.new("RGBA", frame.size, "white")
    ground.alpha_composite(frame)
    strip.paste(ground.convert("RGB").resize((side, side), Image.LANCZOS), (index * (side + gap), 0))
strip.save(target)
print(target)
PY
fi
