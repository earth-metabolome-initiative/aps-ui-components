"""Writes the svgoat scenes of the freeze dryer, the tube put into it and the tube taken out of it, every pose and beat read from the rigs of the motion proofs."""

import functools

import replay
from replay import grown, initial, placed

import motion_proof as proof
import replay_label_photo as label
import style_sheet as style
from replay_box import close_scanner
from replay_sample_photo import dropped, tossed

NAME = "tube-dry"
TAKEN = "tube-dried"
tweens = functools.partial(replay.tweens, fade=proof.DRY_FADE)


def tube(tracks, stepped):
    """Returns the tube at the place it stands in its rack, as far from it and as far turned as its tracks start it, and the steps that carry it, written by what cuts them at the fade of their scene."""
    carry, lower = initial(tracks["carry"], tossed), initial(tracks["lower"], dropped)
    shown = {
        "id": "tube",
        "asset": "loaded-tube",
        "at": list(style.dryer_tube(style.DRYER_REST)),
        "scale": style.BOX_SIZE * style.BOX_TUBE,
        "role": "second",
        "part_roles": {"packet": "accent"},
        "pose": {"translate_x": carry.across, "translate_y": lower.down, "rotate": carry.turn},
    }
    return shown, [*stepped("tube", tracks["carry"], tossed), *stepped("tube", tracks["lower"], dropped)]


def dryer(tracks, stepped):
    """Returns the rack, the chamber and the base of the freeze dryer in the order they are drawn, and the steps that move the chamber, written by what cuts them at the fade of their scene."""
    rack = {"id": "rack", "asset": "tube-rack", "at": list(style.DRYER_MOUTH)}
    chamber = {"id": "chamber", "asset": "dryer-chamber", "at": list(style.DRYER_MOUTH)}
    base = {"id": "dryer", "asset": "freeze-dryer", "at": list(style.DRYER[:2])}
    return rack, chamber, base, stepped("chamber", tracks["raise"], dropped)


def dipped(tracks, names):
    """Returns the steps that dip the named instances of the scene that puts the tube in under the chamber as it comes down."""
    return [step for name in names for step in tweens(name, tracks["settle"], dropped)]


def water(tracks):
    """Returns every drop at the vent of the cap at the size it starts from, and the steps that grow it, send it to the wall of the chamber, let it fall and shrink it."""
    drops, leaving = [], []
    for index in range(style.DRYER_DROPS):
        name, size = f"drop-{index}", initial(tracks[f"seep{index}"], grown).size
        drops.append({"id": name, "asset": "drop", "at": list(style.DRYER_VENT), "scale": style.DROP_SIZE, "pose": {"scale_x": size, "scale_y": size}})
        leaving += [*tweens(name, tracks[f"seep{index}"], grown), *tweens(name, tracks[f"leave{index}"], placed)]
    return drops, leaving


def times(tracks):
    """Returns every reading of the time on the lower line of the display at the size it starts from, and the steps that grow each as the one before it shrinks."""
    readings, counting = [], []
    for index, text in enumerate(style.dry_times()):
        name, size = f"time-{index}", initial(tracks[f"time{index}"], grown).size
        readings.append({"id": name, "asset": f"time-{text}", "at": list(style.time_place(text)), "pose": {"scale_x": size, "scale_y": size}})
        counting += tweens(name, tracks[f"time{index}"], grown)
    return readings, counting


def scanner(tracks):
    """Returns the small brackets of the scanner around the code plate of the freeze dryer and its bar at the sizes they start from, and the steps that grow them, sweep the bar down the plate and shrink them."""
    view = style.freeze_view(style.DRYER_PLATE)
    brackets, framing = label.viewfinder(tracks, view, "fine-bracket", proof.DRY_FADE)
    size = initial(tracks["beam"], grown).size
    beam = {"id": "beam", "asset": "scan-bar", "at": [(view[0] + view[2]) / 2, style.freeze_sweep(style.DRYER_PLATE)[0]], "pose": {"scale_x": size, "scale_y": size}}
    return [*brackets, beam], [*framing, *tweens("beam", tracks["beam"], grown), *tweens("beam", tracks["sweep"], dropped)]


def scene():
    """Returns the scene that puts the tube in, the tube drawn first, then its rack, the water, the chamber, the base, the readings of the time, the scanner and the check. The tube dips with the freeze dryer, since it stands in it when the chamber comes down."""
    tracks = {told: track for told, track, _ in proof.dry_tracks()}
    load, carrying = tube(tracks, tweens)
    rack, chamber, base, shutting = dryer(tracks, tweens)
    drops, leaving = water(tracks)
    readings, counting = times(tracks)
    finder, reading = scanner(tracks)
    check, popping = replay.confirmed(tracks["confirm"], proof.DRY_FADE, style.DRYER_CHECK)
    instances = [load, rack, *drops, chamber, base, *readings, *finder, check]
    playing = [*reading, *shutting, *dipped(tracks, ("rack", "chamber", "dryer")), *carrying, *dipped(tracks, ("tube",)), *counting, *leaving, *popping]
    return replay.staged(NAME, proof.DRY_FADE, proof.DRY_RESET, instances, playing)


def taken():
    """Returns the scene that takes the tube out, the tube drawn first, then its rack, the chamber, the base and the reading of the whole duration, the scanner of the tube and the check drawn for the framing the camera closes in on, and the step that closes the camera in on the tube."""
    fade = proof.DRIED_FADE
    share = style.BOX_SIZE * style.BOX_TUBE
    tracks = {told: track for told, track, _ in proof.dried_tracks()}
    stepped = functools.partial(replay.tweens, fade=fade)
    load, carrying = tube(tracks, stepped)
    rack, chamber, base, opening = dryer(tracks, stepped)
    text = style.dry_times()[-1]
    time = {"id": "time", "asset": f"time-{text}", "at": list(style.time_place(text))}
    finder, reading = close_scanner(tracks, fade, share, style.dried_in)
    check, popping = replay.confirmed(tracks["confirm"], fade, style.dried_in(style.SCAN_CHECK))
    check["scale"] *= share
    start, end = proof.DRIED_CLOSE
    closing = {"animation": "camera", "targets": ["tube"], "start": start, "end": end, "params": {"zoom": style.dried_close()[1], "easing": replay.curve(proof.GLIDE)}}
    instances = [load, rack, chamber, base, time, *finder, check]
    return replay.staged(TAKEN, fade, proof.DRIED_RESET, instances, [*opening, *carrying, *reading, *popping, closing])


if __name__ == "__main__":
    replay.write({NAME: scene(), TAKEN: taken()})
