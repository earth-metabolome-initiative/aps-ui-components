"""Turns the tracks of the rig of the motion proofs into svgoat scenes, each track a chain of tween steps between its poses, and writes the scenes as TOML."""

import json
import sys
from dataclasses import dataclass
from pathlib import Path

PROJECT = Path(__file__).resolve().parent
sys.path[:0] = [str(PROJECT.parent / "style"), str(PROJECT.parent)]

import bead_milling as motion
import style_sheet as style

DRAWN_CHECK_RADIUS = 20
UNGROWN = 0.001


@dataclass(frozen=True)
class Pose:
    """Where a thing is, how far it has turned, how large it is and the share of its span it keeps, in the units of whatever carries it."""

    across: float = 0.0
    down: float = 0.0
    turn: float = 0.0
    size: float = 1.0
    span: float = 1.0


def placed(seconds, values):
    return Pose(*values)


def turned(seconds, values):
    return Pose(turn=values[0])


def grown(seconds, values):
    """Returns the size of a thing that pops, which starts a thousandth of its size, since a tween multiplies the size it finds and nothing grows from zero."""
    return Pose(size=max(values[0], UNGROWN))


def curve(easing):
    """Returns the name svgoat gives an easing of the rig."""
    return "linear" if easing == motion.LINEAR else f"bezier({','.join(f'{value:g}' for value in easing)})"


def shortened(easing, share):
    """Returns the easing that runs the first share of the time of another along the same course, with the share of the change it covers."""
    if easing == motion.LINEAR:
        return easing, share
    whole = ((0.0, 0.0), easing[:2], easing[2:], (1.0, 1.0))
    low, high = 0.0, 1.0
    for _ in range(50):
        middle = (low + high) / 2
        if style.split(whole, middle)[0][3][0] < share:
            low = middle
        else:
            high = middle
    _, early, late, (_, covered) = style.split(whole, low)[0]
    return (early[0] / share, early[1] / covered, late[0] / share, late[1] / covered), covered


def tweens(target, track, posed, part=None, *, fade):
    """Returns the tween steps that take a target or one of its parts through a track of the rig, each relative to the pose before it, with the last stretch cut where the scene starts to fade."""
    steps = []
    for before, after in zip(track.stops, track.stops[1:]):
        if before.easing == motion.STEP or before.seconds >= fade:
            continue
        start, end, easing = posed(before.seconds, before.values), posed(after.seconds, after.values), before.easing
        seconds = after.seconds
        if seconds > fade:
            easing, covered = shortened(easing, (fade - before.seconds) / (seconds - before.seconds))
            end = Pose(*(early + (late - early) * covered for early, late in zip(vars(start).values(), vars(end).values())))
            seconds = fade
        shift = [round(end.across - start.across, 9), round(end.down - start.down, 9)]
        spin, growth, fold = round(end.turn - start.turn, 9), round(end.size / start.size, 9), round(end.span / start.span, 9)
        moved = ({"translate": shift} if any(shift) else {}) | ({"rotate": spin} if spin else {}) | ({"scale": [growth, round(growth * fold, 9)]} if growth != 1 or fold != 1 else {})
        if moved:
            params = ({"part": part} if part else {}) | moved | {"easing": curve(easing)}
            steps.append({"animation": "tween", "targets": [target], "start": before.seconds, "end": seconds, "params": params})
    return steps


def initial(track, posed):
    return posed(0.0, track.stops[0].values)


def standing(taken):
    """Returns the plant in the ground where the cut of a leaf opens on it, with what a scene says of its leaf."""
    return {"id": "plant", "asset": "plant", "at": list(style.framed(style.PLANT_FOOT, style.STAGINGS["leaf"].corner)), "scale": style.CUT_SCALE} | taken


def confirmed(track, fade, place=style.CHECK_MARK):
    """Returns the check at the size it starts from and the steps that pop it, where every scene shows it unless its scene places it."""
    pop = initial(track, grown)
    shown = {"id": "check", "asset": "check", "at": list(place), "scale": style.CHECK_SIZE / DRAWN_CHECK_RADIUS, "pose": {"scale_x": pop.size, "scale_y": pop.size}}
    return shown, tweens("check", track, grown, fade=fade)


def snowing(tracks, places, fade):
    """Returns the snowflakes of a scene that ends in the cold at the size they start from, and the steps that grow each and drift it down."""
    flakes, playing = [], []
    for index, place in enumerate(places):
        name, size = f"flake-{index}", initial(tracks[f"bloom{index}"], grown).size
        flakes.append({"id": name, "asset": "snowflake", "at": list(place), "pose": {"scale_x": size, "scale_y": size}})
        playing += [*tweens(name, tracks[f"bloom{index}"], grown, fade=fade), *tweens(name, tracks[f"drift{index}"], placed, fade=fade)]
    return flakes, playing


def staged(name, fade, reset, instances, steps):
    """Returns a scene of the whole frame that lasts until its rig starts to fade, with a seam that fades for as long as the rig does."""
    return {
        "id": name,
        "view_box": {"x": 0.0, "y": 0.0, "width": float(style.TILE), "height": float(style.TILE)},
        "duration": fade,
        "seam": {"hold": 0.0, "fade": reset - fade},
        "instances": instances,
        "steps": steps,
    }


def written(value):
    """Returns a value as TOML, a table on one line."""
    if isinstance(value, bool):
        return str(value).lower()
    if isinstance(value, str):
        return json.dumps(value)
    if isinstance(value, (int, float)):
        return repr(round(float(value), 6))
    if isinstance(value, dict):
        return "{ " + ", ".join(f"{key} = {written(item)}" for key, item in value.items()) + " }"
    return "[" + ", ".join(written(item) for item in value) + "]"


def document(content):
    """Returns a scene as a TOML file, its instances and its steps as arrays of tables."""
    tables = ("instances", "steps")
    lines = [f"{key} = {written(value)}" for key, value in content.items() if key not in tables]
    for table in tables:
        for entry in content[table]:
            lines += ["", f"[[{table}]]", *(f"{key} = {written(item)}" for key, item in entry.items())]
    return "\n".join(lines) + "\n"


def write(scenes):
    """Writes scenes, given by name, into the project."""
    (PROJECT / "scenes").mkdir(exist_ok=True)
    for name, content in scenes.items():
        target = PROJECT / "scenes" / f"{name}.toml"
        target.write_text(document(content))
        print(target)
