"""Writes the svgoat scene that drops three steel balls into the grinding vial and shuts its cap, every pose and beat read from the rig of the motion proofs."""

import functools

import replay
from replay import initial, turned

import motion_proof as proof
import replay_balance as weigh
import style_sheet as style
from replay_balance import slid
from replay_sample_photo import dropped

NAME = "balls-drop"
tweens = functools.partial(replay.tweens, fade=proof.BALLS_FADE)


def balance(tracks):
    """Returns the balance, its pan as low as it rests under a load, and the steps that give the pan."""
    shown, weighing = weigh.balance(tracks, tweens)
    shown[0]["at"] = [style.PAN_TOP[0], style.PAN_TOP[1] + style.PAN_RESTS]
    return shown, weighing


def in_rack(place):
    """Returns where a place of the drawing of the vial lies in the rack that hangs the vial."""
    return [style.VIAL_SIZE * (place[0] - style.VIAL_FOOT[0]), style.VIAL_SIZE * (place[1] - style.VIAL_FOOT[1]) - style.VIAL_HANGS]


def held(name, drawing, place, across, lift, told=None):
    """Returns something inside the vial at a place of its drawing, as far from it as its tracks start it, with what else its scene says of it, and the steps that move it across and down."""
    start = {"translate_x": initial(across, slid).across, "translate_y": initial(lift, dropped).down}
    shown = {"id": name, "asset": drawing, "inside": "vial", "at": [place[axis] - style.VIAL_FOOT[axis] for axis in (0, 1)]} | (told or {}) | {"pose": start}
    return shown, [*tweens(name, across, slid), *tweens(name, lift, dropped)]


def load(tracks):
    """Returns the rack on the pan, the vial that hangs in it, the steel balls and the pieces of the dried sample inside the vial, the balls drawn first, then the strap as it lies and as it bends and the cap swung back, drawn over the vial, and the steps that give the rack with the pan, bring every ball to its place, toss every piece and shut the cap, one strap giving way to the other over the last stretch of the swing."""
    _, bends, shut = proof.BALLS_SHUT
    hangs = {"inside": "rack", "at": in_rack(style.VIAL_FOOT), "scale": style.VIAL_SIZE}
    rack = {"id": "rack", "asset": "pan-rack", "at": [style.PAN_TOP[0], style.PAN_TOP[1] + style.PAN_RESTS]}
    vial = {"id": "vial", "asset": "vial-body"} | hangs
    straps = [{"id": name, "asset": f"vial-{name}"} | hangs for name in ("strap-open", "strap-shut")]
    cap = {"id": "cap", "asset": "vial-cap"} | hangs | {"at": in_rack(style.VIAL_HINGE), "pose": {"rotate": initial(tracks["swing"], turned).turn}}
    bending = {"animation": "cross-fade", "targets": [strap["id"] for strap in straps], "start": bends, "end": shut, "params": {"easing": "linear"}}
    inside, playing = [], [*tweens("rack", tracks["give"], dropped), *tweens("cap", tracks["swing"], turned), bending]
    for index, place in enumerate(style.BALL_RESTS):
        ball, dropping = held(f"ball-{index}", "steel-ball", place, tracks[f"roll{index}"], tracks[f"fall{index}"])
        inside.append(ball)
        playing += dropping
    for index, (_, _, home) in enumerate(style.FRACTION_PIECES):
        piece, hopping = held(f"piece-{index}", f"sample-piece-{index}", home, tracks[f"shove{index}"], tracks[f"toss{index}"], {"role": "sample"})
        inside.append(piece)
        playing += hopping
    return [rack, vial, *inside, *straps, cap], playing


def camera():
    """Returns the step that closes the camera in on the vial until the frame shows it at the size of its drawing."""
    start, end = proof.BALLS_CLOSE
    return {"animation": "camera", "targets": ["vial"], "start": start, "end": end, "params": {"zoom": 1 / style.VIAL_SIZE, "easing": replay.curve(proof.GLIDE)}}


def scene():
    """Returns the scene, the pan drawn first, then the base, the lines of the display, the rack with the vial and what it holds, the strap, the cap and the check drawn for the framing the camera closes in on."""
    tracks = {told: track for told, track, _ in proof.balls_tracks()}
    base, weighing = balance(tracks)
    hung, dropping = load(tracks)
    check, popping = replay.confirmed(tracks["confirm"], proof.BALLS_FADE, style.hung(style.BALLS_CHECK))
    check["scale"] *= style.VIAL_SIZE
    return replay.staged(NAME, proof.BALLS_FADE, proof.BALLS_RESET, [*base, *hung, check], [*weighing, *dropping, *popping, camera()])


if __name__ == "__main__":
    replay.write({NAME: scene()})
