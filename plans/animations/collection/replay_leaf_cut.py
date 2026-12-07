"""Writes the svgoat scenes of the cut of a leaf with scissors and with a scalpel, every pose and beat read from the rig of the motion proofs."""

import functools

import replay
from replay import Pose, initial, placed, turned

import export_assets as drawings
import motion_proof as proof
import style_sheet as style

PART = "leaf"
STAGING, TAKEN = style.STAGINGS[PART], style.PARTS[PART]
FILTER_SCALE = round(style.CUT_POCKET_SCALE, 3)
tweens = functools.partial(replay.tweens, fade=proof.FADE)


def mirrored(seconds, values):
    return Pose(turn=-values[0])


def carried(catch):
    """Returns how the free leaf is posed in the drawing of the filter that carries it along a track, from its pose on the plant. The leaf is hidden until the cut, so before the cut it holds the pose it has at the cut."""

    def posed(seconds, values):
        place, caught = style.framed(values[:2], STAGING.corner), catch.at(max(seconds, proof.SNIP))
        rest = style.catch(PART)
        return Pose(*((place[axis] - rest[axis] - caught[axis]) / FILTER_SCALE for axis in (0, 1)), values[2] - TAKEN.slope)

    return posed


def freed(seconds, values):
    """Returns the pose in the frame of the leaf that the plant releases, from its pose on the plant."""
    return Pose(*style.framed(values[:2], STAGING.corner), values[2] - TAKEN.slope)


def switch(target, shown):
    """Returns the fade step that shows or hides a target in one frame at the cut."""
    params = {"from": 1.0 - shown, "to": float(shown), "easing": "steps-1"}
    return {"animation": "fade", "targets": [target], "start": 0.0, "end": proof.SNIP, "params": params}


def stood_in(tracks):
    """Returns what the cut adds to the plant, to the cast and to the steps while a released part cannot land between the layers of a container. The plant has its leaf taken from the start, one leaf rides the plant until the cut and one lies inside the filter from the cut on."""
    lain = carried(tracks["catch"])
    drop = initial(tracks["fall"], lain)
    leaves = [
        {"id": "leaf-held", "asset": f"plant/{PART}", "attach": {"to": "plant", "anchor": PART}, "at": [0.0, 0.0], "role": "sample"},
        {
            "id": "leaf",
            "asset": f"plant/{PART}",
            "inside": "filter",
            "at": [drop.across - drawings.FILTER_INSIDE[0], drop.down - drawings.FILTER_INSIDE[1]],
            "scale": style.CUT_SCALE / FILTER_SCALE,
            "role": "sample",
        },
    ]
    return {"released": [PART]}, leaves, [switch("leaf-held", False), switch("leaf", True), *tweens("leaf", tracks["fall"], lain)]


def released(tracks):
    """Returns what the cut adds to the plant, to the cast and to the steps when the plant releases its leaf, which then travels as a free instance."""
    release = {"animation": "release", "targets": ["plant"], "start": proof.SNIP, "end": proof.SNIP, "params": {"part": PART, "as": "leaf"}}
    return {"part_roles": {PART: "sample"}}, [], [release, *tweens("leaf", tracks["fall"], freed)]


def scissors(tracks):
    """Returns the scissors at their first pose and the steps that play them, each blade a part that turns about the pivot."""
    tool = initial(tracks["reach"], placed)
    blades = {"upper": {"rotate": initial(tracks["upper"], turned).turn}, "lower": {"rotate": initial(tracks["lower"], mirrored).turn}}
    held = {"id": "scissors", "asset": "scissors", "at": [tool.across, tool.down], "pose": {"rotate": tool.turn}, "parts": blades}
    playing = [
        *tweens("scissors", tracks["reach"], placed),
        *tweens("scissors", tracks["upper"], turned, "upper"),
        *tweens("scissors", tracks["lower"], mirrored, "lower"),
    ]
    return held, playing


def scalpel(tracks):
    """Returns the scalpel at its first pose and the steps that play it, one rigid drawing placed by the tip of its blade."""
    tool = initial(tracks["reach"], placed)
    held = {"id": "scalpel", "asset": "scalpel", "at": [tool.across, tool.down], "pose": {"rotate": tool.turn}}
    return held, tweens("scalpel", tracks["reach"], placed)


TOOLS = {"scissors": scissors, "scalpel": scalpel}
SCENES = {"leaf-cut-scissors": ("scissors", stood_in), "leaf-cut-scissors-release": ("scissors", released), "leaf-cut-scalpel": ("scalpel", stood_in)}


def scene(name):
    """Returns a scene, the filter drawn first, then the plant, the tool and the check."""
    tool, freeing = SCENES[name]
    tracks = {told: track for told, track, _ in proof.cut_tracks(PART, tool)}
    catch = initial(tracks["catch"], placed)
    rest = style.catch(PART)
    taken, leaves, cut = freeing(tracks)
    held, playing = TOOLS[tool](tracks)
    check, popping = replay.confirmed(tracks["confirm"], proof.FADE)
    instances = [
        {
            "id": "filter",
            "asset": "filter",
            "at": [rest[axis] + FILTER_SCALE * drawings.FILTER_MOUTH[axis] for axis in (0, 1)],
            "scale": FILTER_SCALE,
            "role": "accent",
            "pose": {"translate_x": catch.across, "translate_y": catch.down},
        },
        replay.standing(taken),
        *leaves,
        held,
        check,
    ]
    steps = [
        *tweens("plant", tracks["lean"], turned, "top"),
        *tweens("filter", tracks["catch"], placed),
        *cut,
        *playing,
        *popping,
    ]
    return replay.staged(name, proof.FADE, proof.RESET, instances, steps)


if __name__ == "__main__":
    replay.write({name: scene(name) for name in SCENES})
