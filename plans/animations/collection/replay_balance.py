"""Writes the svgoat scene of the balance, the packet taken out of its tube and weighed, every pose and beat read from the rig of the motion proofs."""

import functools

import replay
from replay import Pose, grown, initial, turned

import motion_proof as proof
import replay_label_photo as label
import replay_tube
import style_sheet as style
from replay_sample_photo import dropped, tossed

NAME = "packet-weigh"
tweens = functools.partial(replay.tweens, fade=proof.WEIGH_FADE)


def slid(seconds, values):
    return Pose(across=values[0])


def swollen(seconds, values):
    """Returns the pose of a line that keeps its length at a share of its height, which starts a thousandth of it, since a tween multiplies the height it finds."""
    return Pose(span=max(values[0], replay.UNGROWN))


def balance(tracks):
    """Returns the pan, the base of the balance drawn over the foot of its post, the level line of its display and the line that swings at the height it starts from, and the steps that give the pan, thin the level line to nothing and back, and swing the other."""
    pan = {"id": "pan", "asset": "balance-pan", "at": list(style.PAN_TOP)}
    base = {"id": "balance", "asset": "balance", "at": list(style.BALANCE[:2])}
    level = {"id": "level", "asset": "balance-level", "at": list(style.BALANCE_LINE[0])}
    wave = {"id": "wave", "asset": "balance-wave", "at": list(style.BALANCE_LINE[0]), "pose": {"scale_x": 1.0, "scale_y": initial(tracks["swell"], swollen).span}}
    return [pan, base, level, wave], [*tweens("pan", tracks["give"], dropped), *tweens("level", tracks["level"], swollen), *tweens("wave", tracks["swell"], swollen)]


def tube(tracks):
    """Returns the tube where it stands beside the balance with the packet at rest inside it, and the steps that give the tube under the pull of its cap, raise the packet, carry it to the balance, lean it, drop it and move it with the pan."""
    shown = {"id": "tube", "asset": "tube", "at": [style.TUBE_MOUTH[0] + style.WEIGH_TRAVEL, style.TUBE_MOUTH[1] + style.TUBE_PLACE], "role": "second"}
    load = {"id": "packet", "asset": "packet", "inside": "tube", "at": [0.0, 0.0], "role": "accent"}
    carrying = [*tweens("packet", tracks["rise"], dropped), *tweens("packet", tracks["carry"], slid), *tweens("packet", tracks["lean"], turned), *tweens("packet", tracks["give"], dropped)]
    return [shown, load], [*tweens("tube", tracks["pull"], dropped, "body"), *carrying]


def cap(tracks):
    """Returns the cap on the mouth of the tube and the steps that lift it off and take it away by the top right."""
    swing, lift = initial(tracks["swing"], tossed), initial(tracks["lift"], dropped)
    shown = {
        "id": "cap",
        "asset": "vented-cap",
        "at": [style.TUBE_MOUTH[0] + style.WEIGH_TRAVEL, style.TUBE_MOUTH[1] + style.TUBE_PLACE],
        "role": "second",
        "pose": {"translate_x": swing.across, "translate_y": lift.down, "rotate": swing.turn},
    }
    return shown, [*tweens("cap", tracks["swing"], tossed), *tweens("cap", tracks["lift"], dropped)]


def scanner(tracks):
    """Returns the small brackets of the scanner around the code plate of the balance and its bar at the sizes they start from, and the steps that grow them, sweep the bar down the plate and shrink them. The bar is the one of the freezer, as much longer as the plate of the balance is wider."""
    view = style.freeze_view(style.BALANCE_PLATE)
    brackets, framing = label.viewfinder(tracks, view, "fine-bracket", proof.WEIGH_FADE)
    size = initial(tracks["beam"], grown).size
    beam = {
        "id": "beam",
        "asset": "scan-bar",
        "at": [(view[0] + view[2]) / 2, style.freeze_sweep(style.BALANCE_PLATE)[0]],
        "scale": style.balance_reach() / style.freeze_reach(),
        "pose": {"scale_x": size, "scale_y": size},
    }
    return [*brackets, beam], [*framing, *tweens("beam", tracks["beam"], grown), *tweens("beam", tracks["sweep"], dropped)]


def scene():
    """Returns the scene, the pan drawn first, then the base, the lines of the display, the tube with the packet inside it, the cap, the scanner and the check, under the camera that travels from the tube to the balance with the packet."""
    tracks = {told: track for told, track, _ in proof.weigh_tracks()}
    scale, weighing = balance(tracks)
    standing, carrying = tube(tracks)
    lid, opening = cap(tracks)
    finder, reading = scanner(tracks)
    check, popping = replay.confirmed(tracks["confirm"], proof.WEIGH_FADE, style.WEIGH_CHECK)
    framing, travel = replay_tube.camera(tracks["camera"], "tube", "balance")
    staged = replay.staged(NAME, proof.WEIGH_FADE, proof.WEIGH_RESET, [*scale, *standing, lid, *finder, check], [*opening, *carrying, *reading, *weighing, *popping, travel])
    return staged | {"camera": framing}


if __name__ == "__main__":
    replay.write({NAME: scene()})
