"""Writes the svgoat scenes of the freezer, the box put into it and the box taken out of it, every pose and beat read from the rigs of the motion proofs."""

import functools

import replay
from replay import Pose, grown, initial, placed

import motion_proof as proof
import replay_label_photo as label
import style_sheet as style
from replay_sample_photo import dropped, tossed


def folded(seconds, values):
    """Returns the pose of a door seen at a share of its width, which keeps its height."""
    return Pose(size=values[0], span=1 / values[0])


PACKED = ("packed-box", style.FREEZE_SHELF, style.FREEZE_SHARE)


def cast(tracks, fade, freezer="freezer", load=PACKED):
    """Returns what the scenes of the freezer share, each thing where its tracks start it, and the steps that play them until the scene fades. The freezer is drawn first with its door away, then its load, the door hung at the top of its hinge, and the small brackets of the scanner with its bar. The load is a drawing, the place of its middle and its size, the packed box shrunk with its strokes unless another is given. The load and the door shake with the freezer."""
    tweens = functools.partial(replay.tweens, fade=fade)
    slide, lower = initial(tracks["slide"], tossed), initial(tracks["lower"], dropped)
    view = style.freeze_view()
    brackets, framing = label.viewfinder(tracks, view, "fine-bracket", fade)
    size = initial(tracks["beam"], grown).size
    cabinet = {"id": "freezer", "asset": freezer, "at": list(style.FREEZER[:2])}
    drawing, place, share = load
    crate = {
        "id": "box",
        "asset": drawing,
        "at": list(place),
        "pose": {"translate_x": slide.across, "translate_y": lower.down, "rotate": slide.turn, "scale_x": share, "scale_y": share},
    }
    front = {
        "id": "door",
        "asset": "freezer-door",
        "at": [style.FREEZER[0], style.FREEZER_DOOR[0]],
        "pose": {"scale_x": initial(tracks["swing"], folded).size, "scale_y": 1.0},
    }
    beam = {"id": "beam", "asset": "scan-bar", "at": [(view[0] + view[2]) / 2, style.freeze_sweep()[0]], "pose": {"scale_x": size, "scale_y": size}}
    steps = [
        *tweens("freezer", tracks["slam"], placed),
        *tweens("box", tracks["slide"], tossed),
        *tweens("box", tracks["lower"], dropped),
        *tweens("box", tracks["slam"], placed),
        *tweens("door", tracks["swing"], folded),
        *tweens("door", tracks["slam"], placed),
        *framing,
        *tweens("beam", tracks["beam"], grown),
        *tweens("beam", tracks["sweep"], dropped),
    ]
    return [cabinet, crate, front, *brackets, beam], steps


def freeze():
    """Returns the scene that puts the box into the freezer, the snowflakes and the check drawn over what the scenes of the freezer share."""
    tracks = {told: track for told, track, _ in proof.freeze_tracks()}
    instances, steps = cast(tracks, proof.FREEZE_FADE)
    flakes, drifting = replay.snowing(tracks, style.FREEZE_FLAKES, proof.FREEZE_FADE)
    check, popping = replay.confirmed(tracks["confirm"], proof.FREEZE_FADE, style.FREEZE_CHECK)
    return replay.staged("box-freeze", proof.FREEZE_FADE, proof.FREEZE_RESET, [*instances, *flakes, check], [*steps, *drifting, *popping])


def retrieve(name="box-retrieve", freezer="freezer", load=PACKED):
    """Returns the scene that takes a load out of a freezer, the packed box out of the freezer of the field unless others are given, the check drawn over what the scenes of the freezer share."""
    tracks = {told: track for told, track, _ in proof.retrieve_tracks()}
    instances, steps = cast(tracks, proof.RETRIEVE_FADE, freezer, load)
    check, popping = replay.confirmed(tracks["confirm"], proof.RETRIEVE_FADE, style.RETRIEVE_CHECK)
    return replay.staged(name, proof.RETRIEVE_FADE, proof.RETRIEVE_RESET, [*instances, check], [*steps, *popping])


if __name__ == "__main__":
    replay.write({"box-freeze": freeze(), "box-retrieve": retrieve()})
