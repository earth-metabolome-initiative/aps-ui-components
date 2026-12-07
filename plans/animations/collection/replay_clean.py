"""Writes the svgoat scene that cleans the blade of the scalpel before a cut, every pose and beat read from the rig of the motion proofs."""

import functools

import replay
from replay import grown, initial, placed

import motion_proof as proof
import style_sheet as style
from replay_freezer import folded
from replay_sample_photo import dropped, tossed
from replay_wrap import spanned

NAME = "blade-clean"
FLAP = "flap"
tweens = functools.partial(replay.tweens, fade=proof.CLEAN_FADE)


def scalpel(tracks):
    """Returns the scalpel lying across the frame, placed by the tip of its blade, and the steps that let it give under each wipe."""
    return {"id": "scalpel", "asset": "scalpel", "at": list(style.CLEAN_TIP), "scale": style.CLEAN_SIZE}, tweens("scalpel", tracks["give"], placed)


def sheet(tracks):
    """Returns the sheet of paper where it waits open above the blade, and the steps that dip it under each drop, carry it down onto the back of the blade, fold its upper half down, wipe the blade with it, hop it back, wipe again and toss it out of the frame."""
    shown = {"id": "sheet", "asset": "wipe", "at": list(style.CLEAN_SHEET)}
    folding = [*tweens("sheet", tracks["dip"], dropped), *tweens("sheet", tracks["carry"], placed), *tweens("sheet", tracks[FLAP], spanned(proof.folded), FLAP)]
    return shown, [*folding, *tweens("sheet", tracks["wipe"], tossed), *tweens("sheet", tracks["hop"], dropped)]


def drops(tracks):
    """Returns every drop at the mouth of the spout at the size it starts from, and the steps that grow it, let it fall and shrink it into the sheet."""
    beads, falling = [], []
    for index in range(len(proof.CLEAN_DROPS)):
        name, size = f"drop-{index}", initial(tracks[f"bead{index}"], grown).size
        beads.append({"id": name, "asset": "drop", "at": list(style.clean_drop()), "pose": {"scale_x": size, "scale_y": size}})
        falling += [*tweens(name, tracks[f"bead{index}"], grown), *tweens(name, tracks[f"fall{index}"], dropped)]
    return beads, falling


def bottle(tracks):
    """Returns the wash bottle where it waits upright outside the frame, and the steps that bring it in tilted over the sheet, squeeze it once for each drop and take it away."""
    pour, rise = initial(tracks["pour"], tossed), initial(tracks["rise"], dropped)
    shown = {"id": "bottle", "asset": "wash-bottle", "at": list(style.clean_bottle()), "pose": {"translate_x": pour.across, "translate_y": rise.down, "rotate": pour.turn}}
    return shown, [*tweens("bottle", tracks["pour"], tossed), *tweens("bottle", tracks["rise"], dropped), *tweens("bottle", tracks["squeeze"], folded)]


def sparkles(tracks):
    """Returns the sparkles around the clean blade at the sizes they start from, and the steps that pop each and let it twinkle."""
    lit, twinkling = [], []
    for index, (across, down, radius) in enumerate(style.CLEAN_SPARKLES):
        name, size = f"sparkle-{index}", initial(tracks[f"shine{index}"], grown).size
        lit.append({"id": name, "asset": "glint", "at": [across, down], "scale": radius / style.GLINT_RADIUS, "pose": {"scale_x": size, "scale_y": size}})
        twinkling += tweens(name, tracks[f"shine{index}"], grown)
    return lit, twinkling


def scene():
    """Returns the scene, the scalpel drawn first, then the sheet, the drops, the bottle, the sparkles and the check."""
    tracks = {told: track for told, track, _ in proof.clean_tracks()}
    knife, giving = scalpel(tracks)
    paper, wiping = sheet(tracks)
    beads, falling = drops(tracks)
    vessel, pouring = bottle(tracks)
    shine, shining = sparkles(tracks)
    check, popping = replay.confirmed(tracks["confirm"], proof.CLEAN_FADE, style.CLEAN_CHECK)
    instances = [knife, paper, *beads, vessel, *shine, check]
    return replay.staged(NAME, proof.CLEAN_FADE, proof.CLEAN_RESET, instances, [*giving, *wiping, *falling, *pouring, *shining, *popping])


if __name__ == "__main__":
    replay.write({NAME: scene()})
