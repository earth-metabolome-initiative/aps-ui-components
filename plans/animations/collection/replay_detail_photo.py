"""Writes the svgoat scenes of the detail photos, every pose and beat read from the rigs of the motion proofs."""

import functools

import replay
from replay import grown, initial, turned

import export_assets as drawings
import motion_proof as proof
import replay_label_photo as label
import replay_sample_photo as sample
import style_sheet as style

FEATURES = {"flower": "flower-head", "herbivory": "monarch", "refuge": "eggs"}
BEHIND = ("refuge",)
tweens = functools.partial(replay.tweens, fade=proof.PHOTO_FADE)


def named(detail):
    """Returns the name of the scene of a detail photo."""
    return f"detail-photo-{detail}"


def feature(detail, tracks):
    """Returns what a detail photo adds to the plant, placed by the foot of the plant, as the instances that stand behind the plant and those that stand in front of it, with the steps that sway them with the plant. The caterpillar gets the steps that nod both layers of its head and those that open its bites, which start at the size they grow from."""
    if detail not in FEATURES:
        return [], [], []
    shown = {"id": "feature", "asset": FEATURES[detail], "at": list(drawings.foot())}
    playing = tweens("feature", tracks["lean"], turned)
    if detail == "herbivory":
        shown["parts"] = {}
        for part in style.feeding_hinges():
            if part in tracks:
                size = initial(tracks[part], grown).size
                shown["parts"][part] = {"scale_x": size, "scale_y": size}
                playing += tweens("feature", tracks[part], grown, part)
            else:
                playing += tweens("feature", tracks["nod"], turned, part)
    return ([shown], [], playing) if detail in BEHIND else ([], [shown], playing)


def photograph(detail, tracks):
    """Returns the card, the picture of the feature inside it, and the steps that toss the card to its place. The picture is a drawing of its own, cut at the edges of the room the card leaves it."""
    shown, playing = sample.card(tracks)
    return [shown, {"id": "picture", "asset": f"detail-{detail}", "inside": "photograph", "at": [0.0, 0.0]}], playing


def scene(detail):
    """Returns the scene of a detail photo, what stands behind the plant drawn first, then the plant, what stands in front of it, the small viewfinder, its glint, the photograph and the check."""
    tracks = {told: track for told, track, _ in proof.detail_tracks(detail)}
    view = style.detail_view(detail)
    behind, front, living = feature(detail, tracks)
    brackets, framing = label.viewfinder(tracks, view)
    glint, flashing = sample.flash(tracks["spark"], "fine-glint", style.glint_place(view, style.LABEL_SHARE))
    printed, tossing = photograph(detail, tracks)
    check, popping = replay.confirmed(tracks["confirm"], proof.PHOTO_FADE)
    instances = [*behind, replay.standing(sample.LEAF), *front, *brackets, glint, *printed, check]
    steps = [*tweens("plant", tracks["lean"], turned, "top"), *living, *framing, *flashing, *tossing, *popping]
    return replay.staged(named(detail), proof.PHOTO_FADE, proof.PHOTO_RESET, instances, steps)


if __name__ == "__main__":
    replay.write({named(detail): scene(detail) for detail in style.DETAILS})
