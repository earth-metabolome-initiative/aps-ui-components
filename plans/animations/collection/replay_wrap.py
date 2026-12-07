"""Writes the svgoat scene of the wrap of a leaf, every pose and beat read from the rig of the motion proofs."""

import functools

import replay
from replay import Pose, initial, placed

import export_assets as drawings
import motion_proof as proof
import style_sheet as style

NAME = "leaf-wrap"
PART = "leaf"
CLOSED = 1e-6
tweens = functools.partial(replay.tweens, fade=proof.WRAP_FADE)


def slid(seconds, values):
    """Returns how far the leaf has slid in the units of the filter that holds it, from its slide in the frame."""
    return Pose(*(value / style.WRAP_SIZE for value in values))


def spanned(reading):
    """Returns what tells the pose a track of the fold gives its panel, from the reading of its values. A closed panel keeps a millionth of its span, too thin to leave a line where it closed, since a tween multiplies the span it finds and nothing opens from zero."""

    def pose(seconds, values):
        return Pose(span=max(reading(*values).span, CLOSED))

    return pose


def wrapper(tracks):
    """Returns the filter at the size of the wrap, every panel at the span it starts from, and the steps that tap it and fold its panels."""
    layers = proof.wrap_layers()
    spans = {panel: initial(track, spanned(reading)).span for panel, (track, reading) in layers.items()}
    shown = {
        "id": "filter",
        "asset": "folding-filter",
        "at": [style.WRAP_CORNER[axis] + style.WRAP_SIZE * drawings.FILTER_MOUTH[axis] for axis in (0, 1)],
        "scale": style.WRAP_SIZE,
        "role": "accent",
        "parts": {panel: {"scale_y": span} for panel, span in spans.items() if span != 1},
    }
    playing = tweens("filter", tracks["tap"], placed)
    for panel, (track, reading) in layers.items():
        playing += tweens("filter", track, spanned(reading), panel)
    return shown, playing


def item(tracks):
    """Returns the leaf between the layers of the mouth of the filter, where the cut left it, and the steps that slide it down."""
    (across, down), turn = style.LEAF_IN_POCKET
    shown = {
        "id": PART,
        "asset": f"plant/{PART}",
        "inside": "filter",
        "at": [across - drawings.FILTER_INSIDE[0], down - drawings.FILTER_INSIDE[1]],
        "scale": 1 / style.POCKET_PER_PLANT,
        "role": "sample",
        "pose": {"rotate": turn - style.PARTS[PART].slope},
    }
    return shown, tweens(PART, tracks["slide"], slid)


def scene():
    """Returns the scene, the filter drawn first with the leaf inside it, then the check."""
    tracks = {told: track for told, track, _ in proof.wrap_tracks()}
    shown, folding = wrapper(tracks)
    leaf, sliding = item(tracks)
    check, popping = replay.confirmed(tracks["confirm"], proof.WRAP_FADE)
    return replay.staged(NAME, proof.WRAP_FADE, proof.WRAP_RESET, [shown, leaf, check], [*folding, *sliding, *popping])


if __name__ == "__main__":
    replay.write({NAME: scene()})
