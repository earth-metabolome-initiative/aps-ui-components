"""Writes the svgoat scene of the label photo, every pose and beat read from the rig of the motion proofs."""

import functools

import replay
from replay import grown, initial, placed, turned

import motion_proof as proof
import replay_sample_photo as sample
import style_sheet as style

NAME = "label-photo"
tweens = functools.partial(replay.tweens, fade=proof.PHOTO_FADE)


def viewfinder(tracks, view=None, drawing="fine-bracket", fade=proof.PHOTO_FADE):
    """Returns the four brackets of a viewfinder that grows where it stands, at the size they start from, one drawing turned by quarters about its corner, and the steps that grow them, close them on their subject and shrink them, cut where the scene starts to fade. The viewfinder is the small one of the name plate unless the box and the bracket of another are given."""
    brackets, playing = [], []
    size = initial(tracks["focus"], grown).size
    for index, corner in enumerate(style.view_corners(view or style.label_view())):
        name, track = f"bracket-{index}", tracks[f"corner{index}"]
        opened = initial(track, placed)
        pose = {"translate_x": opened.across, "translate_y": opened.down, "rotate": 90.0 * index, "scale_x": size, "scale_y": size}
        brackets.append({"id": name, "asset": drawing, "at": list(corner), "pose": pose})
        playing += [*replay.tweens(name, track, placed, fade=fade), *replay.tweens(name, tracks["focus"], grown, fade=fade)]
    return brackets, playing


def photograph(tracks):
    """Returns the card, the name plate inside it as its picture, and the steps that toss the card to its place. The picture is the whole plate at the largest size the card takes, its middle on the middle of the card."""
    shown, playing = sample.card(tracks)
    size = style.label_reduction()
    picture = {
        "id": "picture",
        "asset": "name-plate",
        "inside": "photograph",
        "at": [0.0, size * (style.LABEL_HEIGHT / 2 - style.LABEL_SUNK)],
        "pose": {"scale_x": size, "scale_y": size},
    }
    return [shown, picture], playing


def scene():
    """Returns the scene, the name plate drawn first, then the plant, the small viewfinder, its glint, the photograph and the check."""
    tracks = {told: track for told, track, _ in proof.label_tracks()}
    brackets, framing = viewfinder(tracks)
    glint, flashing = sample.flash(tracks["spark"], "fine-glint", style.glint_place(style.label_view(), style.LABEL_SHARE))
    printed, tossing = photograph(tracks)
    check, popping = replay.confirmed(tracks["confirm"], proof.PHOTO_FADE)
    instances = [sample.PLATE, replay.standing(sample.LEAF), *brackets, glint, *printed, check]
    steps = [*tweens("plant", tracks["lean"], turned, "top"), *framing, *flashing, *tossing, *popping]
    return replay.staged(NAME, proof.PHOTO_FADE, proof.PHOTO_RESET, instances, steps)


if __name__ == "__main__":
    replay.write({NAME: scene()})
