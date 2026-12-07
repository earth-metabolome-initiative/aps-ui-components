"""Writes the svgoat scene that takes a fraction of the dried sample into the grinding vial, every pose and beat read from the rig of the motion proofs."""

import functools
import re

import replay
from replay import Pose, initial, turned

import export_assets as drawings
import motion_proof as proof
import replay_balance as weigh
import replay_wrap as wrap
import style_sheet as style
from replay_balance import slid
from replay_sample_photo import dropped

NAME = "fraction-weigh"
tweens = functools.partial(replay.tweens, fade=proof.FRACTION_FADE)


def gripped(seconds, values):
    """Returns the pose of tweezers that open across their length alone, as wide as a share of their width."""
    return Pose(size=values[0], span=1 / values[0])


def pressed(seconds, values):
    """Returns the pose of a piece that unfolds with the mouth of the filter, how far down the fold presses it and the share of its height it keeps. A pressed piece keeps a millionth of its height, since a tween multiplies the height it finds and nothing opens from zero."""
    return Pose(down=values[0], span=max(values[1], wrap.CLOSED))


def balance(tracks):
    """Returns the balance of the scene that weighs the packet, its pan as low as it rests under a load, and the steps that free the pan, load it again and give it under every piece."""
    shown, weighing = weigh.balance(tracks, tweens)
    shown[0]["at"] = [style.PAN_TOP[0], style.PAN_TOP[1] + style.PAN_RESTS]
    return shown, [*tweens("pan", tracks["unload"], dropped), *weighing]


def hold():
    """Returns the place the engine turns the filter about, the middle of the box that frames its drawing, since the filter names no pivot."""
    left, top, wide, tall = (float(value) for value in re.search(r'viewBox="([^"]+)"', drawings.folding_filter()).group(1).split())
    return (left + wide / 2, top + tall / 2)


def wrapper(tracks):
    """Returns the packet folded on the pan, every panel of the filter at the span it starts from, and the steps that lift it, carry it beside the balance, lean it on the way and unfold its panels."""
    if hold() != style.FILTER_HOLD:
        raise ValueError(f"the filter turns about {hold()}, and its rig leans it about {style.FILTER_HOLD}")
    layers = proof.fraction_layers()
    spans = {panel: initial(track, wrap.spanned(reading)).span for panel, (track, reading) in layers.items()}
    corner, size = style.fraction_corner(), style.packet_size()
    shown = {
        "id": "filter",
        "asset": "folding-filter",
        "at": [corner[axis] + size * drawings.FILTER_MOUTH[axis] for axis in (0, 1)],
        "scale": size,
        "role": "accent",
        "parts": {panel: {"scale_y": span} for panel, span in spans.items() if span != 1},
    }
    playing = [*tweens("filter", tracks["lift"], dropped), *tweens("filter", tracks["carry"], slid), *tweens("filter", tracks["lean"], turned)]
    for panel, (track, reading) in layers.items():
        playing += tweens("filter", track, wrap.spanned(reading), panel)
    return shown, playing


def tweezers(tracks):
    """Returns the tweezers where they wait outside the frame, leaning and open as their tracks start them, and the steps that move their tips, lean them and open and close them."""
    reach, dip, slant, grip = (tracks[told] for told in ("reach", "dip", "slant", "grip"))
    opened = initial(grip, gripped)
    shown = {
        "id": "tweezers",
        "asset": "tweezers",
        "at": [initial(reach, slid).across, initial(dip, dropped).down],
        "pose": {"rotate": initial(slant, turned).turn, "scale_x": opened.size, "scale_y": opened.size * opened.span},
    }
    return shown, [*tweens("tweezers", reach, slid), *tweens("tweezers", dip, dropped), *tweens("tweezers", slant, turned), *tweens("tweezers", grip, gripped)]


def load(tracks):
    """Returns the rack on the pan, the vial that hangs in it and the pieces of the dried sample inside the vial, each as far from its place as its tracks start it and pressed flat, and the steps that show the rack once the camera has left the balance, give it with the pan and bring every piece to its place. The rack is hidden until its step shows it, and what it holds with it."""
    stands, stood = proof.FRACTION_RACK
    rack = {"id": "rack", "asset": "pan-rack", "at": [style.PAN_TOP[0], style.PAN_TOP[1] + style.PAN_RESTS]}
    vial = {"id": "vial", "asset": "grinding-vial", "inside": "rack", "at": [0.0, -float(style.VIAL_HANGS)], "scale": style.VIAL_SIZE}
    reveal = {"animation": "fade", "targets": ["rack"], "start": stands, "end": stood, "params": {"to": 1.0, "easing": "linear"}}
    pieces, playing = [], [reveal, *tweens("rack", tracks["give"], dropped)]
    for index, (_, _, home) in enumerate(style.FRACTION_PIECES):
        name = f"piece-{index}"
        fetch, lower, unfold = (tracks[f"{told}{index}"] for told in ("fetch", "lower", "unfold"))
        folded = initial(unfold, pressed)
        pieces.append(
            {
                "id": name,
                "asset": f"sample-piece-{index}",
                "inside": "vial",
                "at": [home[axis] - style.VIAL_FOOT[axis] for axis in (0, 1)],
                "role": "sample",
                "pose": {"translate_x": initial(fetch, slid).across, "translate_y": initial(lower, dropped).down + folded.down, "scale_x": 1.0, "scale_y": folded.span},
            }
        )
        playing += [*tweens(name, fetch, slid), *tweens(name, lower, dropped), *tweens(name, unfold, pressed)]
    return [rack, vial, *pieces], playing


def camera():
    """Returns the steps that move the camera, from the balance to the packet beside it, closer while the packet unfolds until the filter shows at the size of its drawing, and back to the balance at the size the scene opens on."""
    _, back, over = proof.FRACTION_CARRY
    easing = replay.curve(proof.GLIDE)
    moves = (("filter", back, over, {}), ("filter", *proof.FRACTION_CLOSE, {"zoom": 1 / style.packet_size()}), ("balance", *proof.FRACTION_RETURN, {"zoom": 1.0}))
    return [{"animation": "camera", "targets": [target], "start": start, "end": end, "params": seen | {"easing": easing}} for target, start, end, seen in moves]


def scene():
    """Returns the scene, the pan drawn first, then the base, the lines of the display, the packet, the tweezers, the rack with the vial and the pieces inside it, the scanner and the check, under the camera that follows the packet off the pan and the first piece back to the vial."""
    tracks = {told: track for told, track, _ in proof.fraction_tracks()}
    base, weighing = balance(tracks)
    packet, unfolding = wrapper(tracks)
    tool, taking = tweezers(tracks)
    hung, dropping = load(tracks)
    finder, reading = weigh.scanner(tracks, style.vial_plate(), proof.FRACTION_FADE)
    check, popping = replay.confirmed(tracks["confirm"], proof.FRACTION_FADE, style.WEIGH_CHECK)
    instances = [*base, packet, tool, *hung, *finder, check]
    return replay.staged(NAME, proof.FRACTION_FADE, proof.FRACTION_RESET, instances, [*unfolding, *weighing, *taking, *dropping, *reading, *popping, *camera()])


if __name__ == "__main__":
    replay.write({NAME: scene()})
