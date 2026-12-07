"""Writes the svgoat scene of the ecosystem photo, every pose and beat read from the rig of the motion proofs."""

import functools

import replay
from replay import placed, turned

import export_assets as drawings
import motion_proof as proof
import replay_sample_photo as sample
import style_sheet as style

NAME = "ecosystem-photo"
LEAF = {"part_roles": {"leaf": "sample"}}
tweens = functools.partial(replay.tweens, fade=proof.PHOTO_FADE)


def layered(name, told):
    """Returns one instance of every layer of the habitat, back to front, named after its layer with `habitat` swapped for a name, each with what is told of its asset and its parts, the layer of the plant with the role of the leaf to collect."""
    return [
        {"id": layer.replace("habitat", name), "asset": layer} | told(parts) | (LEAF if "leaf" in parts else {})
        for layer, parts in drawings.habitat_parts().items()
    ]


def standing():
    """Returns the layers of the habitat where the viewfinder closes on them, each placed by the middle of the box of the habitat."""
    middle = [(style.HABITAT_BOX[axis] + style.HABITAT_BOX[axis + 2]) / 2 for axis in (0, 1)]
    return layered("habitat", lambda parts: {"at": middle})


def posed(reading):
    """Returns what tells the pose a track of the habitat gives its part, from the reading of its values."""

    def pose(seconds, values):
        held = reading(*values)
        return replay.Pose(held.across, held.down, held.turn, span=held.span)

    return pose


def living():
    """Returns the steps that move every part of the habitat about its hinge, each on the layer that holds it."""
    homes = {part: layer for layer, parts in drawings.habitat_parts().items() for part in parts}
    playing = []
    for part, (track, reading) in proof.habitat_layers().items():
        playing += tweens(homes[part], track, posed(reading), part)
    return playing


def shot():
    """Returns the pose every part of the habitat holds at the shot, by the name of the part, a part in its drawn pose left out."""
    poses = {}
    for part, held in proof.habitat_held(proof.SHOT).items():
        pose = {"translate_x": held.across, "translate_y": held.down, "rotate": held.turn}
        kept = {told: value for told, value in pose.items() if value} | ({"scale_y": held.span} if held.span != 1 else {})
        if kept:
            poses[part] = kept
    return poses


def photograph(tracks):
    """Returns the card, the layers of the habitat inside it as its picture, and the steps that toss the card to its place. The picture is the habitat of the scene as it is at the shot, shrunk with its strokes about the middle of its box, which sits on the middle of the card."""
    shown, playing = sample.card(tracks)
    reduction = style.PICTURE / style.CUT_SCALE
    poses = shot()

    def pictured(parts):
        held = {part: pose for part, pose in poses.items() if part in parts}
        return {"inside": "photograph", "at": [0.0, 0.0], "pose": {"scale_x": reduction, "scale_y": reduction}} | ({"parts": held} if held else {})

    return [shown, *layered("picture", pictured)], playing


def scene():
    """Returns the scene, the layers of the habitat drawn first, then the viewfinder, the glint, the photograph and the check."""
    tracks = {told: track for told, track, _ in proof.habitat_tracks()}
    brackets, framing = sample.viewfinder(tracks)
    glint, flashing = sample.flash(tracks["spark"])
    printed, tossing = photograph(tracks)
    check, popping = replay.confirmed(tracks["confirm"], proof.PHOTO_FADE)
    instances = [*standing(), *brackets, glint, *printed, check]
    steps = [*living(), *framing, *flashing, *tossing, *popping]
    return replay.staged(NAME, proof.PHOTO_FADE, proof.PHOTO_RESET, instances, steps)


if __name__ == "__main__":
    replay.write({NAME: scene()})
