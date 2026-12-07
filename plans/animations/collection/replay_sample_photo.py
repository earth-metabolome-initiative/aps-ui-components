"""Writes the svgoat scene of the sample photo, every pose and beat read from the rig of the motion proofs."""

import functools
import re

import replay
from replay import Pose, grown, initial, placed, turned

import export_assets as drawings
import motion_proof as proof
import style_sheet as style

NAME = "sample-photo"
LABELLED = "labelled-sample-photo"
LEAF = {"part_roles": {"leaf": "sample"}}
PLATE = {"id": "plate", "asset": "name-plate", "at": list(style.LABEL_FOOT)}
tweens = functools.partial(replay.tweens, fade=proof.PHOTO_FADE)


def dropped(seconds, values):
    return Pose(down=values[0])


def tossed(seconds, values):
    return Pose(across=values[0], turn=values[1])


def viewfinder(tracks):
    """Returns the four brackets of the viewfinder where they wait outside the frame, one drawing turned by quarters about its corner, and the steps that play them."""
    brackets, playing = [], []
    for index, corner in enumerate(style.view_corners(style.plant_view())):
        name, track = f"bracket-{index}", tracks[f"corner{index}"]
        away = initial(track, placed)
        brackets.append({"id": name, "asset": "bracket", "at": list(corner), "pose": {"translate_x": away.across, "translate_y": away.down, "rotate": 90.0 * index}})
        playing += tweens(name, track, placed)
    return brackets, playing


def flash(track, asset="glint", place=None):
    """Returns a glint at the size it starts from and the steps that pop it, the glint of the sample photo unless another is named with its place."""
    pop = initial(track, grown)
    shown = {"id": "glint", "asset": asset, "at": list(place or style.glint_place(style.plant_view())), "pose": {"scale_x": pop.size, "scale_y": pop.size}}
    return shown, tweens("glint", track, grown)


def middle(drawn):
    """Returns the middle of the view box of an asset, about which the engine scales an instance of an asset that names no pivot."""
    left, top, width, height = (float(value) for value in re.search(r'viewBox="([^"]+)"', drawn).group(1).split())
    return (left + width / 2, top + height / 2)


def card(tracks):
    """Returns the card of a photograph as it leaves the place of the glint, and the steps that toss it to its place."""
    toss, drop, grow = initial(tracks["toss"], tossed), initial(tracks["drop"], dropped), initial(tracks["grow"], grown)
    shown = {
        "id": "photograph",
        "asset": "card",
        "at": list(style.photograph_rest(style.plant_view())),
        "pose": {"translate_x": toss.across, "translate_y": drop.down, "rotate": toss.turn, "scale_x": grow.size, "scale_y": grow.size},
    }
    playing = [*tweens("photograph", tracks["toss"], tossed), *tweens("photograph", tracks["drop"], dropped), *tweens("photograph", tracks["grow"], grown)]
    return shown, playing


def photograph(tracks, labelled=False):
    """Returns the card, the plant inside it as its picture, and the steps that toss the card to its place. The picture is the plant of the scene shrunk with its strokes about the middle of its drawing, placed so that the middle of what the plant paints sits on the middle of the card, which holds what is inside it about its own middle. The picture of a labelled plant holds the name plate behind the plant, shrunk about its foot."""
    shown, playing = card(tracks)
    about, foot = middle(drawings.plant()), style.PLANT_FOOT
    painted = [(style.PLANT_BOX[axis] + style.PLANT_BOX[axis + 2]) / 2 for axis in (0, 1)]
    reduction = style.PICTURE / style.CUT_SCALE
    picture = {
        "id": "picture",
        "asset": "plant",
        "inside": "photograph",
        "at": [style.PICTURE * (about[axis] - painted[axis]) - style.CUT_SCALE * (about[axis] - foot[axis]) for axis in (0, 1)],
        "scale": style.CUT_SCALE,
        "pose": {"scale_x": reduction, "scale_y": reduction},
    } | LEAF
    corner = style.STAGINGS["leaf"].corner
    plate = {
        "id": "picture-plate",
        "asset": "name-plate",
        "inside": "photograph",
        "at": [reduction * (style.LABEL_FOOT[axis] - corner[axis]) - style.PICTURE * painted[axis] for axis in (0, 1)],
        "pose": {"scale_x": reduction, "scale_y": reduction},
    }
    return [shown, *([plate] if labelled else []), picture], playing


def scene(labelled=False):
    """Returns the scene, the plant drawn first, behind it its name plate when it is labelled, then the viewfinder, the glint, the photograph and the check."""
    tracks = {told: track for told, track, _ in proof.photo_tracks()}
    brackets, framing = viewfinder(tracks)
    glint, flashing = flash(tracks["spark"])
    printed, tossing = photograph(tracks, labelled)
    check, popping = replay.confirmed(tracks["confirm"], proof.PHOTO_FADE)
    instances = [*([PLATE] if labelled else []), replay.standing(LEAF), *brackets, glint, *printed, check]
    steps = [*tweens("plant", tracks["lean"], turned, "top"), *framing, *flashing, *tossing, *popping]
    return replay.staged(LABELLED if labelled else NAME, proof.PHOTO_FADE, proof.PHOTO_RESET, instances, steps)


if __name__ == "__main__":
    replay.write({NAME: scene(), LABELLED: scene(labelled=True)})
