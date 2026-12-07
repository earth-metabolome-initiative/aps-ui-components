"""Writes the svgoat scene of the tube and scan, every pose and beat read from the rig of the motion proofs."""

import functools

import replay
from replay import grown, initial

import motion_proof as proof
import replay_label_photo as label
import style_sheet as style
from replay_sample_photo import dropped, tossed

NAME = "tube-scan"
tweens = functools.partial(replay.tweens, fade=proof.TUBE_FADE)
REVEAL = 0.1


def tube(tracks):
    """Returns the tube where it stands with the packet inside it, as far above its place as it falls, and the steps that tip the packet, drop it and dip the tube under what lands on it."""
    shown = {"id": "tube", "asset": "tube", "at": [style.TUBE_MOUTH[0], style.TUBE_MOUTH[1] + style.TUBE_PLACE], "role": "second"}
    load = {"id": "packet", "asset": "packet", "inside": "tube", "at": [0.0, -float(style.TUBE_FALL)], "role": "accent"}
    playing = [*tweens("packet", tracks["aim"], tossed), *tweens("packet", tracks["drop"], dropped), *tweens("tube", tracks["catch"], dropped, "body")]
    return [shown, load], playing


def departure(track):
    """Returns the second at which a track first moves what it carries."""
    return next(before.seconds for before, after in zip(track.stops, track.stops[1:]) if before.values != after.values)


def cap(tracks):
    """Returns the cap where it waits turned outside the frame, hidden so that a closer framing ahead of the scene shows none of it, and the steps that show it, swing it in, lower it onto the mouth and dip it with the tube."""
    swing, lower = initial(tracks["swing"], tossed), initial(tracks["lower"], dropped)
    shown = {
        "id": "cap",
        "asset": "vented-cap",
        "at": [style.TUBE_MOUTH[0], style.TUBE_MOUTH[1] + style.TUBE_PLACE],
        "role": "second",
        "pose": {"translate_x": swing.across, "translate_y": lower.down, "rotate": swing.turn},
    }
    leaves = min(departure(tracks["swing"]), departure(tracks["lower"]))
    reveal = {"animation": "fade", "targets": ["cap"], "start": leaves - REVEAL, "end": leaves, "params": {"to": 1.0, "easing": "linear"}}
    return shown, [reveal, *tweens("cap", tracks["swing"], tossed), *tweens("cap", tracks["lower"], dropped), *tweens("cap", tracks["catch"], dropped)]


def scanner(tracks, away=(0.0, 0.0), fade=proof.TUBE_FADE):
    """Returns the brackets of the scanner and its line at the sizes they start from, and the steps that grow them, sweep the line down the code and shrink them, cut at the fade of their scene. They stand around the code of the tube unless they are given how far from it they stand, across and down."""
    across, down = away
    left, top, right, bottom = style.SCAN_VIEW
    stepped = functools.partial(replay.tweens, fade=fade)
    brackets, framing = label.viewfinder(tracks, (left + across, top + down, right + across, bottom + down), "scan-bracket", fade)
    size = initial(tracks["beam"], grown).size
    beam = {"id": "beam", "asset": "scan-line", "at": [style.TILE / 2 + across, float(style.SCAN_SWEEP[0]) + down], "pose": {"scale_x": size, "scale_y": size}}
    return [*brackets, beam], [*framing, *stepped("beam", tracks["beam"], grown), *stepped("beam", tracks["sweep"], dropped)]


def camera(track, opens="packet", ends="tube"):
    """Returns the framing a scene opens on, the point one of its instances gives a camera, and the step that brings the camera onto the point of another over the stretch of the rig that moves its camera. The scene of the tube and scan opens on the packet above the mouth of the tube and ends on the whole tube."""
    start, end = next((before, after) for before, after in zip(track.stops, track.stops[1:]) if before.values != after.values)
    travel = {"animation": "camera", "targets": [ends], "start": start.seconds, "end": end.seconds, "params": {"easing": replay.curve(start.easing)}}
    return {"target": opens, "zoom": 1.0}, travel


def scene():
    """Returns the scene, the tube drawn first with the packet inside it, then the cap, the scanner and the check, under the camera that travels down with the packet."""
    tracks = {told: track for told, track, _ in proof.tube_tracks()}
    standing, loading = tube(tracks)
    lid, closing = cap(tracks)
    finder, reading = scanner(tracks)
    check, popping = replay.confirmed(tracks["confirm"], proof.TUBE_FADE, style.SCAN_CHECK)
    opening, travel = camera(tracks["camera"])
    staged = replay.staged(NAME, proof.TUBE_FADE, proof.TUBE_RESET, [*standing, lid, *finder, check], [*loading, *closing, *reading, *popping, travel])
    return staged | {"camera": opening}


if __name__ == "__main__":
    replay.write({NAME: scene()})
