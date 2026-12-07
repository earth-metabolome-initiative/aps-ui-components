"""Draws the motion proofs of the style as animated SVG files."""

import math
import re
import sys
from dataclasses import dataclass
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))

import bead_milling as motion
import style_sheet as style
from bead_milling import ARRIVE, GLIDE, GRAVITY, LINEAR, SWAY, Track

CUT_LOOP = 5.0
REST = 0.5
POCKET_IN = 1.1
ENTER = 1.75
READY = 1.95
BITE = 2.12
SNIP = 2.24
LAND = 2.54
CARRY = 3.1
CARRIED = 3.55
CHECK = 3.65
FADE = 4.6
RESET = 4.8
SCISSOR_WINGS = (312, -84, -30)
DIP = 5
FIRST_SWING = 0.12
AWAY = 160
CLEAR = 1
SCALPEL_SET = 14
SLIDE = 0.8
CARRY_STEPS = 15
CARRY_SWINGS = ((0.2, 10.0), (0.62, -9.0), (0.84, 5.0), (1.06, -2.5), (1.26, 1.0), (1.42, 0.0))
CUT_SWINGS = ((0.24, -4.0), (0.48, 2.8), (0.72, -1.6), (0.9, 0.6), (1.06, 0.0))
TRUNK_GIVE = 0.25
PEEL = 14.0
GOUGE_HOVER = 9
GOUGE_PAST = 3.5

COLD_LOOP = 4.8
PHOTO_LOOP = 5.4
FRAMED = 1.1
WIDEN = 1.4
WIDE = 1.6
SHOT = 1.72
SETTLED = 2.02
GLINT_HELD = 2.14
GLINT_GONE = 2.32
PRINT = 2.4
PRINTED = 2.85
VIEW_OUT = 3.35
VIEW_GONE = 3.95
PHOTO_CHECK = 4.05
PHOTO_SWAY = 4.4
PHOTO_FADE = 5.0
PHOTO_RESET = 5.2
PINCH = 2
PRINT_TURN = -14.0
PRINT_DIP = 3
PRINT_SWING = 2.0
FOCUS_OPEN = 3.0
FOCUS_PINCH = 1.0
FOCUS_GONE = 0.25
WIND = ((0.6, 1.2), (1.3, -0.5), (2.0, 0.8), (2.7, -0.6), (3.4, 1.0), (4.2, -0.5), (PHOTO_FADE, 0.0))
WIND_GIVES = {"top": (1.0, 0.0), "crown": (0.9, 0.0), "tall": (2.0, 0.1), "ears": (1.6, 0.2), "weeds": (2.5, 0.15)}
BEE_FEED = (1.15, 3.0)
BEE_COURSE = ((0.35, 0.0, 1.5), (0.8, 2.21, 11.14), (BEE_FEED[0], -7.29, 14.23), (BEE_FEED[1], -7.29, 14.23), (3.35, 2.0, 11.0), (3.9, 7.0, 2.0), (4.4, 6.0, -8.0), (PHOTO_FADE, 0.0, 0.0))
BEE_BOB = (PHOTO_FADE / 16, -3.5, 6.0)
BEE_CALM = 0.2
BEE_BUZZ = 0.125
BEE_WING_TURN = 22.0
BUTTERFLY_COURSE = ((0.4, 16.0, -10.0), (0.8, 17.0, -30.0), (1.15, 0.0, -37.0))
BUTTERFLY_FLAP = PHOTO_FADE / 12
BUTTERFLY_SINK = (2.5, 6.0)
BUTTERFLY_FOLD = 0.35
DRAGONFLY_DRIFT = (0.2, 0.5, 4.0)
DRAGONFLY_HUM = 0.2
DRAGONFLY_FOLD = 0.6
HUNT_AIM = (0.8, 1.1)
HUNT_BACK = 1.5
HUNT_RUSH = (0.26, (0.4, 0.0, 0.8, 0.6))
HUNT_SPEED = 260.0
HUNT_LEFT = 9.4
HUNT_GRIP = 4.5
HUNT_AWAY = 24.0
PECK_BURSTS = (0.35, 2.05, 3.75)
PECK_COUNT = 4
PECK_BEAT = (0.07, 0.2)
PECK_TURN = 6.5
PECK_BLINK = 0.08
HABITAT_KEYS = (0.5, SHOT, PRINTED, PHOTO_CHECK + 0.5)
CHOMPS = (0.2, 0.65, 1.1)
CHOMP_DIP = 0.12
CHOMP_BACK = 0.3
CHOMP_TURN = -34.0
BITE_POP = (0.12, 0.26, 1.15)
WRAP_LOOP = 4.9
WRAP_TAP = 0.4
WRAP_SLIDE = (0.45, 0.85)
WRAP_FOLDS = {"mouth": ("lid", 1.0), "band": ("seal", 1.6), "left": ("left-over", 2.2), "right": ("right-over", 2.8)}
FOLD_CLOSE = 0.2
FOLD_OPEN = 0.16
FOLD_SETTLE = 0.14
FOLD_PAST = 1.07
WRAP_CHECK = 3.5
WRAP_FADE = 4.5
WRAP_RESET = 4.7
WRAP_KEYS = (0.2, 0.95, 2.15, WRAP_CHECK + 0.5)
TUBE_LOOP = 5.8
TUBE_AIM = (0.5, 0.75, 1.0)
TUBE_TIP = (-6.0, -8.0)
TUBE_LIFT = -5.0
TUBE_DROP = (0.75, 1.25)
TUBE_PAN = 1.35
TUBE_DIP = 3
CAP_AWAY = (95.0, -135.0)
CAP_HOVER = (7.0, -18.0)
CAP_TURN = -14.0
CAP_MOVES = (1.7, 2.1, 2.2, 2.4)
SCAN = 2.9
SCAN_BEAM = 0.25
SWEEP = (0.6, 1.1)
SCAN_OUT = 1.2
TUBE_CHECK = 4.4
TUBE_FADE = 5.4
TUBE_RESET = 5.6
TUBE_KEYS = (0.75, 2.15, 3.75, TUBE_CHECK + 0.5)
BOX_LOOP = 5.9
BOX_SCAN = 0.5
BOX_TIP = (2.1, 2.3, 2.8, 2.9, 3.1)
BOX_LEAN = -6.0
BOX_ROCK = 6.0
BOX_DIP = 2
LID_AWAY = (170.0, -170.0)
LID_HOVER = (14.4, -36.0)
LID_TURN = -12.0
LID_MOVES = (3.2, 3.6, 3.7, 3.9)
BOX_COLD = (4.0, 4.15, 4.3)
BOX_BLOOM = 0.5
BOX_DRIFTS = (
    ((0.6, 3.0, 5.0, 14.0), (1.15, -2.0, 11.0, 30.0)),
    ((0.6, -3.0, 4.0, -12.0), (1.15, 2.0, 10.0, -28.0)),
    ((0.6, 2.0, 5.0, 12.0), (1.15, 0.0, 10.0, 26.0)),
)
BOX_CHECK = 4.5
BOX_FADE = 5.5
BOX_RESET = 5.7
BOX_KEYS = (1.35, 2.6, 3.65, BOX_CHECK + 0.5)
UNBOX_LOOP = 5.8
UNBOX_LID = (0.5, 0.7, 0.8, 1.2)
UNBOX_RISE = (1.2, 1.35, 1.9, 2.1)
UNBOX_CLOSE = (2.15, 2.85)
UNBOX_SCAN = 2.9
UNBOX_CHECK = 4.4
UNBOX_FADE = 5.4
UNBOX_RESET = 5.6
UNBOX_KEYS = (0.75, 1.7, 3.75, UNBOX_CHECK + 0.5)
CAMERA_RATE = 30
FREEZE_LOOP = 5.9
FREEZE_SCAN = 0.5
FREEZE_SLIDE = (2.1, 2.3, 2.85, 3.05)
FREEZE_BACK = 4.0
FREEZE_TILT = 2.0
FREEZE_LOWER = (2.65, 2.85)
DOOR_OPEN = -0.11
DOOR_WIDER = -0.2
DOOR_MOVES = (3.1, 3.3, 3.75)
DOOR_SLAM = 2
FREEZE_CHECK = 4.5
FREEZE_FADE = 5.5
FREEZE_RESET = 5.7
FREEZE_KEYS = (1.35, 2.6, 3.62, FREEZE_CHECK + 0.5)
RETRIEVE_LOOP = 5.4
RETRIEVE_DOOR = (2.1, 2.55, 2.75)
RETRIEVE_SLIDE = (2.8, 3.0, 3.55, 3.75)
RETRIEVE_CHECK = 4.0
RETRIEVE_FADE = 5.0
RETRIEVE_RESET = 5.2
RETRIEVE_KEYS = (1.35, 2.35, 3.3, RETRIEVE_CHECK + 0.5)
CLEAN_LOOP = 5.85
CLEAN_AWAY = (150.0, -150.0)
CLEAN_ENTER = (0.5, 0.85)
CLEAN_DROPS = (0.95, 1.35)
CLEAN_FALL = (0.1, 0.3, 0.38)
CLEAN_DROP = 36.0
CLEAN_SQUEEZE = 0.88
CLEAN_DIP = 2.0
CLEAN_LEAVE = (1.75, 2.1)
CLEAN_CARRY = (2.0, 2.3)
CLEAN_FOLD = 2.35
CLEAN_WIPES = (2.65, 3.3)
CLEAN_WIPE = 0.35
CLEAN_HOP = -30.0
CLEAN_GIVE = -2.0
CLEAN_TOSS = (3.7, 3.82, 4.25)
CLEAN_THROW = ((6.0, -12.0, -10.0), (-24.0, 110.0, -150.0))
CLEAN_SPARKLE = (3.95, 0.14, 0.5, 0.5)
CLEAN_CHECK = 4.45
CLEAN_FADE = 5.45
CLEAN_RESET = 5.65
CLEAN_KEYS = (1.2, 2.85, 4.08, 5.1)
DRY_LOOP = 7.5
DRY_SCAN = 0.5
BELL_LIFT = (2.05, 2.2, 2.65)
BELL_GIVE = -12.0
BELL_AWAY = -165.0
DRY_CARRY = (2.5, 2.65, 3.15, 3.25)
DRY_BACK = 4.0
DRY_TILT = 3.0
DRY_HOVER = 6.0
DRY_DROP = (3.25, 3.55)
BELL_SHUT = (3.65, 4.05, 4.15, 4.4)
BELL_OVER = -30.0
BELL_DIP = 2
DRY_COUNT = (4.55, 0.32)
DRY_SWAP = 0.04
DRY_SEEPS = (4.65, 4.97, 5.29)
DRY_SEEP = (0.12, 0.3, 0.68, 0.72)
DRY_LANE = (37.0, 6.0, 110.0)
DRY_CHECK = 6.1
DRY_FADE = 7.1
DRY_RESET = 7.3
DRY_KEYS = (1.35, 2.95, 4.1, DRY_CHECK + 0.5)
DRIED_LOOP = 5.8
DRIED_LIFT = (0.5, 0.65, 1.1)
DRIED_RISE = (0.95, 1.3)
DRIED_CARRY = (1.3, 1.45, 1.95, 2.05)
DRIED_CLOSE = (2.15, 2.85)
DRIED_SCAN = 2.9
DRIED_CHECK = 4.4
DRIED_FADE = 5.4
DRIED_RESET = 5.6
DRIED_KEYS = (0.8, 1.3, 3.75, DRIED_CHECK + 0.5)
WEIGH_LOOP = 6.35
WEIGH_CAP = (0.5, 0.7, 0.8, 1.2)
WEIGH_RISE = (0.95, 1.4)
WEIGH_CARRY = (1.4, 1.55, 2.45)
WEIGH_TILT = 10.0
WEIGH_LOWER = 0.4
WEIGH_SCAN = 2.6
WEIGH_DROP = (4.1, 4.25)
WEIGH_GIVE = (0.08, 0.3, 0.55)
WEIGH_CHECK = 4.95
WEIGH_FADE = 5.95
WEIGH_RESET = 6.15
WEIGH_KEYS = (1.1, 2.0, 3.4, WEIGH_CHECK + 0.5)
FRACTION_LOOP = 12.4
FRACTION_LIFT = (0.4, 0.7)
FRACTION_FREED = 0.5
FRACTION_CARRY = (0.7, 0.85, 1.75)
FRACTION_RACK = (2.0, 2.1)
FRACTION_CLOSE = (1.85, 3.7)
FRACTION_FOLDS = {"right": ("right-over", 1.9), "left": ("left-over", 2.35), "band": ("seal", 2.8), "mouth": ("lid", 3.25)}
FRACTION_PICK = (3.5, 3.95, 4.07, 4.1, 4.3)
FRACTION_RETURN = (4.3, 5.3)
FRACTION_LEVEL = 4.8
FRACTION_RISE = 4.55
FRACTION_ARC = 5.15
FRACTION_OVER = 5.55
FRACTION_SCAN = 5.6
FRACTION_DROPS = (7.15, 8.6, 10.05)
FRACTION_FALL = (0.03, 0.31)
FRACTION_LEAVE = (0.1, 0.15, 0.6)
FRACTION_FETCH = (-0.85, -0.7, -0.6, -0.1)
FRACTION_CHECK = 11.0
FRACTION_FADE = 12.0
FRACTION_RESET = 12.2
FRACTION_KEYS = (4.0, 4.85, 6.45, FRACTION_CHECK + 0.5)
BALLS_LOOP = 6.6
BALLS_CLOSE = (0.4, 1.3)
BALLS_ENTER = (0.9, 1.4)
BALLS_DROPS = (1.7, 2.6, 3.5)
BALLS_FALL = 0.34
BALLS_HOP = (0.12, 0.34)
BALLS_SHUT = (4.5, 4.7, 4.85)
BALLS_SNAP = 2.0
BALLS_CHECK = 5.2
BALLS_FADE = 6.2
BALLS_RESET = 6.4
BALLS_KEYS = (1.55, 1.98, 3.8, BALLS_CHECK + 0.5)


@dataclass(frozen=True)
class Flake:
    """One snowflake of the cold cue, with the moment it appears and the stops of its sideways and of its downward travel."""

    start: float
    radius: float
    turn: float
    across: tuple
    down: tuple


BOX_FLURRY = (
    Flake(0.0, 13, -80, ((0.0, 84), (0.6, 66), (1.3, 30), (1.9, 18), (2.6, 28), (3.4, 16)), ((0.0, 74), (0.7, 52), (1.9, 100), (2.7, 140), (3.4, 176))),
    Flake(0.7, 17, 45, ((0.0, 132), (0.8, 112), (1.6, 130), (2.6, 120)), ((0.0, 22), (0.9, 44), (1.7, 58), (2.6, 68))),
    Flake(0.9, 13, -60, ((0.0, 212), (0.7, 222), (1.5, 210), (2.4, 220)), ((0.0, 92), (0.9, 126), (1.5, 150), (2.4, 186))),
    Flake(2.2, 13, 70, ((0.0, 170), (0.6, 188), (1.2, 214), (1.7, 224), (2.4, 212), (3.1, 222)), ((0.0, 76), (0.6, 56), (1.7, 104), (2.5, 146), (3.1, 180))),
    Flake(2.9, 13, 90, ((0.0, 26), (0.9, 14), (1.9, 26), (2.8, 16)), ((0.0, 100), (0.7, 122), (1.8, 160), (2.8, 192))),
    Flake(3.5, 15, -50, ((0.0, 118), (0.8, 134), (1.7, 118), (2.5, 128)), ((0.0, 18), (0.9, 36), (1.8, 54), (2.5, 66))),
)


def rotation(degrees):
    return f"transform:rotate({motion.number(degrees)}deg)"


def tumble(vertical, degrees):
    return f"transform:translateY({motion.number(vertical)}px) rotate({motion.number(degrees)}deg)"


def roll(horizontal, degrees):
    return f"transform:translateX({motion.number(horizontal)}px) rotate({motion.number(degrees)}deg)"


def fold(share):
    return f"transform:scaleX({motion.number(share)})"


def swell(share):
    return f"transform:scaleY({motion.number(share)})"


def attached(part, lean):
    """Returns the pose on the plant of a part while the stem leans by some degrees from where its staging holds it, a hanging part staying where it grows."""
    taken = style.PARTS[part]
    turn = 0 if part in style.HANGING else style.STAGINGS[part].held + lean
    return (*style.leaned(taken.center, turn), taken.slope + turn)


def lying(part, carried, tipped=0):
    """Returns the pose on the plant of a cut part lying in the filter, the filter moved from its catch."""
    staging, rest = style.STAGINGS[part], style.lying(part)
    return (*style.planted((rest[0] + carried[0], rest[1] + carried[1]), staging.corner), staging.lying[1] + tipped)


def peeled(part):
    """Returns the pose on the tree of a strip of bark that the gouge has tilted out about the far end of its cut."""
    taken = style.PARTS[part]
    return (*style.turned(taken.center, taken.end, PEEL), taken.slope + PEEL)


def scissor_tracks(bite, back):
    """Returns the tracks of scissors that enter open, close on the cut and leave."""
    reach = (
        Track(*SCISSOR_WINGS)
        .hold(POCKET_IN)
        .to(ENTER, bite[0] + 12 * back[0], bite[1] + 12 * back[1], bite[2] - 3, easing=ARRIVE)
        .to(READY, bite[0] + 18 * back[0], bite[1] + 18 * back[1], bite[2] - 5, easing=SWAY)
        .to(BITE, *bite, easing=GLIDE)
        .hold(SNIP + 0.1)
        .to(SNIP + 0.35, bite[0] + 16 * back[0], bite[1] + 16 * back[1], bite[2] - 2, easing=SWAY)
        .to(SNIP + 0.85, *SCISSOR_WINGS, easing=GLIDE)
    )
    opening = (
        Track(4.0)
        .hold(POCKET_IN)
        .to(ENTER, 17.0, easing=GLIDE)
        .to(READY, 21.0, easing=SWAY)
        .hold(BITE)
        .to(SNIP, 1.0, easing=GRAVITY)
        .hold(SNIP + 0.1)
        .to(SNIP + 0.35, 12.0, easing=ARRIVE)
        .to(SNIP + 0.85, 4.0, easing=GLIDE)
    )
    return [("reach", reach, motion.pose), ("upper", opening, rotation), ("lower", opening, lambda degrees: f"{rotation(-degrees)} scaleY(-1)")]


def retreat(outlines, pose, back):
    """Returns how far back along its line a tool waits, from the pose it holds at the cut with the turn it waits at. It waits AWAY back, or as far as the ink of its outlines needs to lie CLEAR past the edge of the frame that lets it out first, which is a pixel at the size the frame is drawn."""
    marks = [style.turned(mark, (0, 0), pose[2]) for outline in outlines for mark in style.corners(outline)]
    pulls = []
    for axis in (0, 1):
        if back[axis] > 0:
            pulls.append((style.TILE + CLEAR - pose[axis] - min(mark[axis] for mark in marks)) / back[axis])
        elif back[axis] < 0:
            pulls.append((pose[axis] + max(mark[axis] for mark in marks) + CLEAR) / -back[axis])
    return max(AWAY, min(pulls))


def scalpel_tracks(bite, back, room):
    """Returns the track of a scalpel that sets its edge on the cut and draws back through it in one stroke, clear of the falling part. The edge is set as far past the cut as the staging leaves room, and the blade hovers behind that pose by what the staging denies, so it slides in where it cannot be lowered."""
    def drawn(pull, lifted=0, turn=0):
        return (bite[0] + pull * back[0] + lifted * back[1], bite[1] + pull * back[1] - lifted * back[0], bite[2] + turn)

    ahead = min(SCALPEL_SET, max(0, room - style.TOOL_BITES["scalpel"][0]))
    away = drawn(retreat((style.SCALPEL_BLADE, style.SCALPEL_HANDLE), drawn(0, 0, 6), back), 0, 6)
    reach = (
        Track(*away)
        .hold(POCKET_IN)
        .to(ENTER, *drawn(SCALPEL_SET - 2 * ahead, 6, -3), easing=ARRIVE)
        .to(READY, *drawn(-ahead), easing=SWAY)
        .to(SNIP, *drawn(12, -1.5), easing=GRAVITY)
        .to(SNIP + 0.16, *drawn(70, 3, 2), easing=ARRIVE)
        .to(SNIP + 0.85, *away, easing=GLIDE)
    )
    return [("reach", reach, motion.pose)]


def gouge_tracks(bite, back, stroke):
    """Returns the tracks of a gouge that sets its edge on the cut, pushes it along the stroke to the far end of the strip while the strip tilts out, runs on a little and leaves along its own line."""
    def pushed(share=0, pull=0, turn=0):
        return (bite[0] + share * stroke[0] + pull * back[0], bite[1] + share * stroke[1] + pull * back[1], bite[2] + turn)

    away = pushed(0, retreat((style.GOUGE_BLADE, style.GOUGE_HANDLE), pushed(0, 0, 6), back), 6)
    reach = (
        Track(*away)
        .hold(POCKET_IN)
        .to(ENTER, *pushed(0, GOUGE_HOVER, 4), easing=ARRIVE)
        .to(READY, *pushed(), easing=SWAY)
        .to(SNIP, *pushed(1), easing=GRAVITY)
        .to(SNIP + 0.16, *pushed(1 + GOUGE_PAST / math.hypot(*stroke)), easing=ARRIVE)
        .to(SNIP + 0.85, *away, easing=GLIDE)
    )
    peel = Track(0.0).hold(READY).to(SNIP, PEEL, easing=GRAVITY).jump(RESET, 0.0)
    return [("reach", reach, motion.pose), ("peel", peel, rotation)]


def prelude(part):
    """Returns how long the plant of a part takes to be carried into its staging, which every later beat of its scene waits for."""
    return POCKET_IN - REST if style.STAGINGS[part].opening else 0


def delayed(track, wait):
    """Returns a track whose stops after the first come later."""
    later = Track(*track.stops[0].values)
    later.stops[0].easing = track.stops[0].easing
    later.stops += [motion.Stop(stop.seconds + wait, stop.values, stop.easing) for stop in track.stops[1:]]
    return later


def arced(fall):
    """Returns the fall of a part as two tracks that send it along an arc, its drop and its sideways travel with its turn, the second at an even pace while the part is in the air."""
    stops = fall.stops
    airborne = next(index for index, (before, after) in enumerate(zip(stops, stops[1:])) if before.values != after.values)
    toss, drop = Track(stops[0].values[0], stops[0].values[2]), Track(stops[0].values[1])
    for index, (before, after) in enumerate(zip(stops, stops[1:])):
        toss.to(after.seconds, after.values[0], after.values[2], easing=LINEAR if index == airborne else before.easing)
        drop.to(after.seconds, after.values[1], easing=before.easing)
    return [("toss", toss, roll), ("drop", drop, motion.lift)]


def carry_tracks(part, wait):
    """Returns the tracks of a plant that opens upright and is carried into its staging. The plant turns about its flower while the flower slides to its place over the first share of the turn, which keeps the top of the plant inside the frame. The roots turn back by the same angle, so they keep hanging, and swing about the foot as a loose bundle on the way and again after the cut."""
    staging = style.STAGINGS[part]
    cut, reset, upright = SNIP + wait, RESET + wait, -float(staging.held)
    tilt, level = (Track(side * upright).hold(REST).to(POCKET_IN, 0.0, easing=SWAY).jump(reset, side * upright) for side in (1, -1))
    home = style.framed(style.leaned(style.FLOWER, staging.held), staging.corner)
    away = tuple(staging.opening[axis] + style.CUT_SCALE * (style.FLOWER[axis] - style.PLANT_FOOT[axis]) - home[axis] for axis in (0, 1))
    carry = Track(*away).hold(REST)
    for step in range(1, CARRY_STEPS + 1):
        seconds = REST + (POCKET_IN - REST) * step / CARRY_STEPS
        turned = 1 - tilt.at(seconds)[0] / upright
        left = math.cos(math.pi / 2 * min(1, turned / SLIDE)) ** 2
        carry.to(seconds, away[0] * left, away[1] * left)
    carry.jump(reset, *away)
    swing = Track(0.0).hold(REST)
    for seconds, degrees in CARRY_SWINGS:
        swing.to(REST + seconds, degrees, easing=SWAY)
    swing.hold(cut)
    for seconds, degrees in CUT_SWINGS:
        swing.to(cut + seconds, degrees, easing=SWAY)
    return [("carry", carry, motion.shift), ("tilt", tilt, rotation), ("level", level, rotation), ("swing", swing, rotation)]


def cut_tracks(part, tool):
    """Returns every animated property of the cut scene of a part and a tool as (name, track, declaration). A tree gives a quarter as much as a stem when it sways and recoils, and its strip of bark leaves from where the gouge has tilted it and lands along an arc."""
    staging, taken = style.STAGINGS[part], style.PARTS[part]
    bend, swing = staging.lean, FIRST_SWING + staging.lean / 100
    give = TRUNK_GIVE if taken.on_tree else 1
    bite = (*style.bite(part, tool), staging.reach)
    back = (math.cos(math.radians(staging.reach)), math.sin(math.radians(staging.reach)))
    if tool == "scissors":
        tool_tracks = scissor_tracks(bite, back)
    elif tool == "gouge":
        tool_tracks = gouge_tracks(bite, back, style.stroke(part))
    else:
        tool_tracks = scalpel_tracks(bite, back, staging.room)
    lean = Track(0.0).to(0.55, 1.2 * give, easing=SWAY).to(POCKET_IN, 0.0, easing=SWAY)
    if bend:
        lean.to(ENTER - 0.1, bend, easing=SWAY)
    (
        lean.hold(SNIP)
        .to(SNIP + swing, -5.0 * give, easing=ARRIVE)
        .to(SNIP + swing + 0.22, 3.2 * give, easing=SWAY)
        .to(SNIP + swing + 0.44, -1.8 * give, easing=SWAY)
        .to(SNIP + swing + 0.66, 0.8 * give, easing=SWAY)
        .to(SNIP + swing + 0.88, 0.0, easing=SWAY)
        .hold(3.7)
        .to(4.2, -1.0 * give, easing=SWAY)
        .to(RESET, 0.0, easing=SWAY)
    )
    start = peeled(part) if taken.on_tree else attached(part, bend)
    fall = (
        Track(*start)
        .hold(SNIP)
        .to(LAND, *lying(part, (0, 0)), easing=GRAVITY)
        .to(LAND + 0.1, *lying(part, (0, DIP), 5), easing=ARRIVE)
        .to(LAND + 0.4, *lying(part, (0, 0)), easing=SWAY)
        .hold(CARRY)
        .to(CARRIED, *lying(part, style.carry(part)), easing=GLIDE)
        .jump(RESET, *start)
    )
    catch = (
        Track(*style.CUT_WAIT)
        .hold(REST)
        .to(POCKET_IN, 0, 0, easing=ARRIVE)
        .hold(LAND)
        .to(LAND + 0.1, 0, DIP, easing=ARRIVE)
        .to(LAND + 0.4, 0, 0, easing=SWAY)
        .hold(CARRY)
        .to(CARRIED, *style.carry(part), easing=GLIDE)
        .jump(RESET, *style.CUT_WAIT)
    )
    held = Track(1.0).jump(SNIP, 0.0).jump(RESET, 1.0)
    freed = Track(0.0).jump(SNIP, 1.0).jump(RESET, 0.0)
    confirm = Track(0.0).hold(CHECK).to(CHECK + 0.18, 1.18, easing=ARRIVE).to(CHECK + 0.32, 1.0, easing=SWAY).jump(RESET, 0.0)
    scene = Track(1.0).hold(FADE).to(RESET, 0.0, easing=SWAY).to(CUT_LOOP, 1.0, easing=SWAY)
    tracks = [
        ("lean", lean, rotation),
        ("held", held, motion.opacity),
        ("freed", freed, motion.opacity),
        *(arced(fall) if taken.on_tree else [("fall", fall, motion.pose)]),
        ("catch", catch, motion.shift),
        *tool_tracks,
        ("confirm", confirm, motion.size),
        ("scene", scene, motion.opacity),
    ]
    wait = prelude(part)
    if not wait:
        return tracks
    return [(name, delayed(track, wait), declaration) for name, track, declaration in tracks] + carry_tracks(part, wait)


def live(name, content):
    return f'<g class="live {name}">{content}</g>'


def turning(name, content, place, held=0):
    """Returns the content in a group that an animation turns about a place, inside a fixed turn about that place."""
    stood = f"translate({style.point(place)})" + (f" rotate({style.number(held)})" if held else "")
    return style.group(live(name, style.group(content, f"translate({style.point((-place[0], -place[1]))})")), stood)


def cut_drawing(part, tool):
    """Returns the rig of the cut scene of a part and a tool, the part drawn once where it grows and once free, on a plant in the ground or lifted, its stem leaning from where the staging holds it. A plant that is carried into its staging turns about its flower, and its roots turn back and swing about the foot. A strip of bark that grows tilts out about the far end of its cut, in front of the gouge that slides under it, and the free strip drops while it is tossed aside."""
    taken, staging, foot = style.PARTS[part], style.STAGINGS[part], style.PLANT_FOOT
    back, front = style.pocket("accent", staging.before)
    uncut = live("held", taken.piece("sample"))
    leaning_piece, hanging_piece = ("", uncut) if part in style.HANGING else (uncut, "")
    lifted, flight = "", ("fall",)
    if taken.on_tree:
        stem = turning("lean", style.tree_top(part, (part,)), style.TREE_FOOT)
        below = style.tree_mound()
        lifted = style.scaled(turning("lean", turning("peel", uncut, taken.end), style.TREE_FOOT), style.CUT_SCALE, staging.corner)
        flight = ("drop", "toss")
    else:
        stem = turning("lean", style.plant_top(part, (part,)) + leaning_piece, foot, staging.held)
        below = style.roots(part, (part,)) + hanging_piece if staging.lifted else style.mound()
    if staging.opening:
        hanging = turning("level", turning("swing", below, foot), foot)
        growing = live("carry", style.scaled(turning("tilt", hanging + stem, style.leaned(style.FLOWER, staging.held)), style.CUT_SCALE, staging.corner))
    else:
        growing = style.scaled(below + stem, style.CUT_SCALE, staging.corner)
    home = f"rotate({style.number(-taken.slope)}) translate({style.number(-taken.center[0])} {style.number(-taken.center[1])})"
    free = style.group(taken.piece("sample"), home)
    for name in reversed(flight):
        free = live(name, free)
    falling = style.scaled(live("freed", free), style.CUT_SCALE, staging.corner)
    behind = live("catch", style.scaled(back, style.CUT_POCKET_SCALE, style.catch(part)))
    ahead = live("catch", style.scaled(front, style.CUT_POCKET_SCALE, style.catch(part)))
    held = live("lower", style.scissor_half()) + live("upper", style.scissor_half()) + style.SCISSOR_PIVOT if tool == "scissors" else style.held_tool(tool, 0)
    done = style.group(live("confirm", style.check((0, 0), style.CHECK_SIZE)), f"translate({style.point(style.CHECK_MARK)})")
    layers = growing + behind if staging.before else behind + growing
    if taken.on_tree:
        return live("scene", layers + live("reach", held) + lifted + falling + ahead + done)
    return live("scene", layers + falling + ahead + live("reach", held) + done)


def cold_tracks(flurry):
    """Returns the sideways, the downward and the growing track of every snowflake."""
    tracks = []
    for index, flake in enumerate(flurry):
        life = flake.down[-1][0]
        sway = Track(flake.across[0][1])
        for seconds, horizontal in flake.across[1:]:
            sway.to(seconds, horizontal, easing=SWAY)
        fall = Track(flake.down[0][1], 0.0)
        for seconds, vertical in flake.down[1:]:
            fall.to(seconds, vertical, flake.turn * seconds / life, easing=ARRIVE if vertical < fall.last.values[0] else SWAY)
        bloom = Track(0.0).to(0.5, 1.0, easing=ARRIVE).hold(life - 1.0).to(life, 0.0, easing=GLIDE)
        tracks += [
            (f"sway{index}", sway.jump(COLD_LOOP, flake.across[0][1]), motion.across),
            (f"fall{index}", fall.jump(COLD_LOOP, flake.down[0][1], 0.0), tumble),
            (f"bloom{index}", bloom, motion.size),
        ]
    return tracks


def cold_drawing(thing, flurry):
    """Returns a cold thing with its snowflakes, each on its own path."""
    falling = ""
    for index, flake in enumerate(flurry):
        drawn = live(f"sway{index}", live(f"fall{index}", live(f"bloom{index}", style.snowflake((0, 0), flake.radius))))
        falling += f'<g class="flake{index}">{drawn}</g>'
    return thing + falling


def cold_starts(flurry):
    """Returns the rules that start every snowflake at its own moment of the loop."""
    return "".join(f".flake{index} .live{{animation-delay:{motion.number(flake.start - COLD_LOOP)}s}}" for index, flake in enumerate(flurry) if flake.start)


def document(loop, tracks, drawing, extra=""):
    """Returns an animated SVG clipped to its square frame, the drawing built before the rules so every scale has its strokes."""
    motion.LOOP = loop
    rules = f".live{{animation-duration:{motion.number(loop)}s;animation-iteration-count:infinite;animation-timing-function:linear}}"
    for name, track, declaration in tracks:
        rules += f".{name}{{{declaration(*track.stops[0].values)};animation-name:{name}}}"
        rules += motion.keyframes(name, track, declaration)
    rules += extra + "@media (prefers-reduced-motion:reduce){.live{animation:none}}"
    side = style.TILE
    return (
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {side} {side}" width="{side}" height="{side}">'
        f'<clipPath id="stage"><rect width="{side}" height="{side}"/></clipPath>'
        f'<style>{style.stylesheet(style.PALETTES["light"])}{rules}</style><g clip-path="url(#stage)">{drawing}</g></svg>'
    )


def cut_proof(part, tool):
    """Returns the animated cut scene of a part and a tool."""
    return document(CUT_LOOP + prelude(part), cut_tracks(part, tool), cut_drawing(part, tool))


def photo_sway():
    """Returns the sway of the plant of a photograph, before the brackets close and after the check."""
    return Track(0.0).to(0.55, 1.2, easing=SWAY).to(FRAMED, 0.0, easing=SWAY).hold(PHOTO_SWAY).to(PHOTO_SWAY + 0.3, -1.0, easing=SWAY).to(PHOTO_FADE, 0.0, easing=SWAY)


def framing_tracks(view):
    """Returns what moves the brackets of a viewfinder as (name, track, declaration). The brackets come in from outside the corners of the frame, open a little and shut past their place at the shot. They then leave upwards and downwards, every one as far as takes the lower ones out of the frame, since on the way back to the corners of the frame the lower right one passes behind the photograph."""
    tracks = []
    for index, (closed, away) in enumerate(zip(style.view_corners(view), style.view_corners(style.VIEW_AWAY))):
        out = (away[0] - closed[0], away[1] - closed[1])
        wider = tuple(math.copysign(PINCH, travel) for travel in out)
        leave = math.copysign(style.TILE + 1 + style.VIEW_ARM + style.STROKE / 2 - view[3], out[1])
        corner = (
            Track(*out)
            .hold(REST)
            .to(FRAMED, 0.0, 0.0, easing=ARRIVE)
            .hold(WIDEN)
            .to(WIDE, *wider, easing=SWAY)
            .to(SHOT, -wider[0], -wider[1], easing=GRAVITY)
            .to(SETTLED, 0.0, 0.0, easing=SWAY)
            .hold(VIEW_OUT)
            .to(VIEW_GONE, 0.0, leave, easing=GLIDE)
            .jump(PHOTO_RESET, *out)
        )
        tracks.append((f"corner{index}", corner, motion.shift))
    return tracks


def focus_tracks(view):
    """Returns what moves the brackets of a small viewfinder as (name, track, declaration). They grow where they stand, as the focus box of a phone camera does, so nothing of the viewfinder crosses what stands around its subject. Each grows from nothing about its corner a little outside its place while it closes on it, opens a little and shuts past its place at the shot, and shrinks to nothing once the photograph has landed."""
    tracks = []
    for index, (closed, away) in enumerate(zip(style.view_corners(view), style.view_corners(style.VIEW_AWAY))):
        outward = tuple(math.copysign(1.0, far - near) for near, far in zip(closed, away))
        opened, wider = (tuple(reach * side for side in outward) for reach in (FOCUS_OPEN, FOCUS_PINCH))
        corner = (
            Track(*opened)
            .hold(REST)
            .to(FRAMED, 0.0, 0.0, easing=ARRIVE)
            .hold(WIDEN)
            .to(WIDE, *wider, easing=SWAY)
            .to(SHOT, -wider[0], -wider[1], easing=GRAVITY)
            .to(SETTLED, 0.0, 0.0, easing=SWAY)
            .jump(PHOTO_RESET, *opened)
        )
        tracks.append((f"corner{index}", corner, motion.shift))
    focus = Track(0.0).hold(REST).to(REST + 0.18, 1.18, easing=ARRIVE).to(REST + 0.32, 1.0, easing=SWAY).hold(VIEW_OUT).to(VIEW_OUT + FOCUS_GONE, 0.0, easing=GLIDE)
    return tracks + [("focus", focus, motion.size)]


def print_tracks(flashed):
    """Returns what moves the glint, the photograph, the check and the fade of a photograph scene as (name, track, declaration). The glint pops as the brackets shut. The photograph grows from nothing where the glint was while it falls along an arc to its place, where it dips and settles."""
    rest = style.photograph_rest(style.plant_view())
    across, down = flashed[0] - rest[0], flashed[1] - rest[1]
    spark = Track(0.0).hold(SHOT).to(SHOT + 0.18, 1.18, easing=ARRIVE).to(SHOT + 0.32, 1.0, easing=SWAY).hold(GLINT_HELD).to(GLINT_GONE, 0.0, easing=GLIDE)
    drop = Track(down).hold(PRINT).to(PRINTED, 0.0, easing=GRAVITY).to(PRINTED + 0.1, PRINT_DIP, easing=ARRIVE).to(PRINTED + 0.4, 0.0, easing=SWAY).jump(PHOTO_RESET, down)
    toss = (
        Track(across, PRINT_TURN)
        .hold(PRINT)
        .to(PRINTED, 0.0, style.CARD_TILT, easing=GLIDE)
        .to(PRINTED + 0.22, 0.0, PRINT_SWING, easing=SWAY)
        .to(PRINTED + 0.4, 0.0, 0.0, easing=SWAY)
        .jump(PHOTO_RESET, across, PRINT_TURN)
    )
    grow = Track(0.0).hold(PRINT).to(PRINTED, 1.0, easing=GLIDE).jump(PHOTO_RESET, 0.0)
    confirm = Track(0.0).hold(PHOTO_CHECK).to(PHOTO_CHECK + 0.18, 1.18, easing=ARRIVE).to(PHOTO_CHECK + 0.32, 1.0, easing=SWAY).jump(PHOTO_RESET, 0.0)
    scene = Track(1.0).hold(PHOTO_FADE).to(PHOTO_RESET, 0.0, easing=SWAY).to(PHOTO_LOOP, 1.0, easing=SWAY)
    return [("spark", spark, motion.size), ("drop", drop, motion.lift), ("toss", toss, roll), ("grow", grow, motion.size), ("confirm", confirm, motion.size), ("scene", scene, motion.opacity)]


def photo_tracks():
    """Returns every animated property of the sample photo as (name, track, declaration), the sway of the plant, the brackets that close on it and the marks of its photograph."""
    view = style.plant_view()
    return [("lean", photo_sway(), rotation), *framing_tracks(view), *print_tracks(style.glint_place(view))]


def label_tracks():
    """Returns every animated property of the label photo as (name, track, declaration), the sway of the plant, the small brackets that grow around the name plate and the marks of its photograph."""
    view = style.label_view()
    return [("lean", photo_sway(), rotation), *focus_tracks(view), *print_tracks(style.glint_place(view, style.LABEL_SHARE))]


def framing_rig():
    """Returns the brackets of the viewfinder of the sample photo, each at its corner, and its glint."""
    view = style.plant_view()
    finder = "".join(
        style.group(live(f"corner{index}", style.group(style.bracket(), f"rotate({90 * index})")), f"translate({style.point(corner)})")
        for index, corner in enumerate(style.view_corners(view))
    )
    return finder + style.group(live("spark", style.glint()), f"translate({style.point(style.glint_place(view))})")


def focus_rig(view=None):
    """Returns the small brackets of a small viewfinder, each growing about its corner, and its small glint, those of the label photo unless the box of another is given."""
    view = view or style.label_view()
    finder = "".join(
        style.group(live(f"corner{index}", live("focus", style.group(style.fine_bracket(), f"rotate({90 * index})"))), f"translate({style.point(corner)})")
        for index, corner in enumerate(style.view_corners(view))
    )
    return finder + style.group(live("spark", style.glint(style.GLINT_RADIUS * style.LABEL_SHARE)), f"translate({style.point(style.glint_place(view, style.LABEL_SHARE))})")


def photograph_rig(standing, held=None, marks=None):
    """Returns the rig of a photograph of something that stands in the box of the plant, the brackets of its viewfinder and its glint, those of the sample photo unless others are given, the photograph about its place with the picture it holds and the check."""
    printed = style.group(live("drop", live("toss", live("grow", style.photograph(held)))), f"translate({style.point(style.photograph_rest(style.plant_view()))})")
    done = style.group(live("confirm", style.check((0, 0), style.CHECK_SIZE)), f"translate({style.point(style.CHECK_MARK)})")
    return live("scene", standing + (marks or framing_rig()) + printed + done)


def swaying_plant():
    """Returns the plant where the cut of a leaf opens on it, everything above its foot in the group that sways."""
    top = turning("lean", style.plant_top("leaf"), style.PLANT_FOOT)
    return style.scaled(style.mound() + top, style.CUT_SCALE, style.STAGINGS["leaf"].corner)


def photo_drawing():
    """Returns the rig of the sample photo, the plant where the cut of a leaf opens on it and the marks of its photograph."""
    return photograph_rig(swaying_plant())


def photo_proof():
    """Returns the animated sample photo."""
    return document(PHOTO_LOOP, photo_tracks(), photo_drawing())


def labelled_photo_proof():
    """Returns the animated sample photo of a labelled plant, the name plate behind the plant and in its photograph."""
    return document(PHOTO_LOOP, photo_tracks(), photograph_rig(style.label_stake() + swaying_plant(), style.picture(labelled=True)))


def label_proof():
    """Returns the animated label photo, the name plate behind the plant under the small viewfinder that grows around it."""
    return document(PHOTO_LOOP, label_tracks(), photograph_rig(style.label_stake() + swaying_plant(), style.label_picture(), focus_rig()))


def chomp_tracks():
    """Returns what moves the caterpillar of the herbivory photo as (name, track, declaration). Its head nods to the edge of the leaf once per bite, and each bite pops open as the head comes down, the nearest first, all before the brackets shut."""
    nod, bitten = Track(0.0), []
    for index, start in enumerate(CHOMPS):
        down = start + CHOMP_DIP
        nod = nod.hold(start).to(down, CHOMP_TURN, easing=GRAVITY).to(down + CHOMP_BACK, 0.0, easing=SWAY)
        bite = Track(0.0).hold(down).to(down + BITE_POP[0], BITE_POP[2], easing=ARRIVE).to(down + BITE_POP[1], 1.0, easing=SWAY).jump(PHOTO_RESET, 0.0)
        bitten.append((f"bite-{index}", bite, motion.size))
    return [("nod", nod, rotation), *bitten]


def detail_tracks(name):
    """Returns every animated property of a detail photo as (name, track, declaration), the sway of the plant, the small brackets that grow around its feature, the marks of its photograph and, for herbivory, the caterpillar that eats."""
    view = style.detail_view(name)
    eating = chomp_tracks() if name == "herbivory" else []
    return [("lean", photo_sway(), rotation), *focus_tracks(view), *print_tracks(style.glint_place(view, style.LABEL_SHARE)), *eating]


def chomping(part, drawing):
    """Returns what a part of the feeding caterpillar holds inside the group that moves it about its hinge, both layers of the head on the nod and a bite on its own pop."""
    return turning("nod" if part.startswith("head") else part, drawing, style.feeding_hinges()[part])


def detail_drawing(name):
    """Returns the rig of a detail photo, the plant of the sample photo with the feature of the photo swaying with it, the small viewfinder that grows around the feature and the marks of its photograph."""
    foot = style.framed(style.PLANT_FOOT, style.STAGINGS["leaf"].corner)
    behind, front = (turning("lean", layer, foot) if layer else "" for layer in style.detail_feature(name, chomping))
    return photograph_rig(behind + swaying_plant() + front, style.detail_picture(name), focus_rig(style.detail_view(name)))


def detail_proof(name):
    """Returns the animated detail photo of a feature."""
    return document(PHOTO_LOOP, detail_tracks(name), detail_drawing(name))


def shifted(across, down):
    return style.Held(across, down)


def flown(across, down, turn):
    return style.Held(across, down, turn)


def bobbed(down, turn):
    return style.Held(down=down, turn=turn)


def turned(turn):
    return style.Held(turn=turn)


def folded(span):
    return style.Held(span=span)


def posture(axis, reading):
    """Returns the declaration of the pose a track gives a part of the habitat, every function written at every stop so that each one runs between the stops on its own."""

    def declaration(*values):
        held = reading(*values)
        return f"transform:translate({motion.number(held.across)}px,{motion.number(held.down)}px) rotate({motion.number(held.turn)}deg) rotate({axis}deg) scale(1,{held.span:.4f}) rotate({-axis}deg)"

    return declaration


def beating(rest, far, period, wait=0.0, calm=None):
    """Returns the track of values that leave their rest for a far end and come back once every period, after a wait, for as many whole beats as fit before the scene fades. `calm` gives a start, an end and the share of the way to the far end that the beats between them keep."""
    track = Track(*rest).hold(wait)
    for beat in range(int((PHOTO_FADE - wait) / period + 1e-6)):
        middle = round(wait + (beat + 0.5) * period, 6)
        reached = tuple(still + (away - still) * calm[2] for still, away in zip(rest, far)) if calm and calm[0] <= middle <= calm[1] else far
        track.to(middle, *reached, easing=SWAY).to(round(wait + (beat + 1) * period, 6), *rest, easing=SWAY)
    return track


def course(legs):
    """Returns the track of a shift that sways from one place to the next, each given with the instant it is reached."""
    track = Track(0.0, 0.0)
    for seconds, across, down in legs:
        track.to(seconds, across, down, easing=SWAY)
    return track


def hunt():
    """Returns the hunt of the dragonfly as the track of its shift and turn and the track of the shift of the butterfly it takes. The butterfly flutters along its course to the place of the strike. The dragonfly drifts over the grasses, turns onto the straight lane to that place while it backs a little, gathers speed and flies the lane at one speed, behind the tree, through the butterfly and out of the right side of the frame. At the shot it is a few units short of the butterfly, which it carries off at its head from the instant it reaches it. Both come back while the scene is faded."""
    hunter, prey = style.HABITAT_INSECTS["dragonfly"], style.HABITAT_INSECTS["butterfly"]
    flutter = course(BUTTERFLY_COURSE)
    strike = tuple(place + shift for place, shift in zip(prey.place, flutter.last.values))
    reach = math.dist(hunter.place, strike)
    ahead = tuple((there - here) / reach for here, there in zip(hunter.place, strike))
    turn = math.degrees(math.atan2(ahead[1], ahead[0])) - hunter.heading

    def lane(distance):
        return (distance * ahead[0], distance * ahead[1], turn)

    seconds, easing = HUNT_RUSH
    gathered = HUNT_SPEED * seconds * (1 - easing[2]) / (1 - easing[3]) - HUNT_BACK
    grip = reach - HUNT_GRIP
    away = (style.TILE + HUNT_AWAY - hunter.place[0]) / ahead[0]
    caught = SHOT + HUNT_LEFT / HUNT_SPEED
    rushed = caught - (grip - gathered) / HUNT_SPEED
    gone = caught + (away - grip) / HUNT_SPEED
    start, end, drift = DRAGONFLY_DRIFT
    idle = math.radians(hunter.heading)
    chase = (
        Track(0.0, 0.0, 0.0)
        .hold(start)
        .to(end, drift * math.cos(idle), drift * math.sin(idle), 0.0, easing=SWAY)
        .hold(HUNT_AIM[0])
        .to(HUNT_AIM[1], *lane(-HUNT_BACK), easing=SWAY)
        .hold(rushed - seconds)
        .to(rushed, *lane(gathered), easing=easing)
        .to(gone, *lane(away), easing=LINEAR)
        .jump(PHOTO_RESET, 0.0, 0.0, 0.0)
    )
    carried = tuple(shift + HUNT_SPEED * (gone - caught) * way for shift, way in zip(flutter.last.values, ahead))
    flutter.hold(caught).to(gone, *carried, easing=LINEAR).jump(PHOTO_RESET, 0.0, 0.0)
    return chase, flutter


def gusts(reach, late=0.0):
    """Returns the track of the lean of something in the wind, in degrees, the gusts of the scene scaled by a reach and felt a little late, with the last one ending as the scene fades."""
    track = Track(0.0)
    for seconds, lean in WIND:
        track.to(seconds + late if seconds < PHOTO_FADE else seconds, lean * reach, easing=SWAY)
    return track


def pecking(rest, struck):
    """Returns the track of a value of the woodpecker that leaves its rest for another with every strike of its beak and comes back. In every burst it strikes the bark a few times, each strike quick and each way back slower, and it rests between the bursts."""
    strike, beat = PECK_BEAT
    track = Track(rest)
    for burst in PECK_BURSTS:
        track.hold(burst)
        for peck in range(PECK_COUNT):
            start = burst + peck * beat
            track.to(round(start + strike, 6), struck, easing=GRAVITY).to(round(start + beat, 6), rest, easing=SWAY)
    return track.hold(PHOTO_FADE)


def habitat_layers():
    """Returns what moves every part of the habitat, by the name of the part, as a track and a reading, which turns the values of the track into the pose it gives the part. Nothing stops for the photograph. The plant, the bough and the crown of the tree and the grasses sway in the wind, each as far and as late as it gives. The woodpecker pecks the bark in bursts. The bee flies a wave, a slow course with a quick bob on it, to the flower, feeds on it through the shot with its bob calmed, and flies back once the photograph has fallen. The butterfly flutters the same way, sinking as its wings rise, up to the place where the dragonfly takes it, and the two leave the frame as `hunt` tells. Every set of wings beats from its drawn pose and back."""
    bee = style.HABITAT_INSECTS["bee"]
    chase, flutter = hunt()
    return {part: (gusts(*given), turned) for part, given in WIND_GIVES.items()} | {
        "woodpecker": (pecking(0.0, PECK_TURN), turned),
        "woodpecker-eye": (pecking(1.0, PECK_BLINK), folded),
        "bee": (course(BEE_COURSE), shifted),
        "bee-wave": (beating((0.0, 0.0), BEE_BOB[1:], BEE_BOB[0], calm=(*BEE_FEED, BEE_CALM)), bobbed),
        "bee-wings": (beating((0.0,), (-BEE_WING_TURN if bee.mirrored else BEE_WING_TURN,), BEE_BUZZ), turned),
        "butterfly": (flutter, shifted),
        "butterfly-wave": (beating((0.0, 0.0), BUTTERFLY_SINK, BUTTERFLY_FLAP), bobbed),
        "butterfly-wings": (beating((1.0,), (BUTTERFLY_FOLD,), BUTTERFLY_FLAP), folded),
        "dragonfly": (chase, flown),
        "dragonfly-fore": (beating((1.0,), (DRAGONFLY_FOLD,), DRAGONFLY_HUM), folded),
        "dragonfly-hind": (beating((1.0,), (DRAGONFLY_FOLD,), DRAGONFLY_HUM, DRAGONFLY_HUM / 2), folded),
    }


def habitat_held(seconds):
    """Returns the pose every moving part of the habitat holds at an instant, by the name of the part."""
    return {part: reading(*track.at(seconds)) for part, (track, reading) in habitat_layers().items()}


def habitat_keys():
    """Returns the poses the parts of the habitat hold at the four key poses of the ecosystem photo, then at the shot, whose poses the picture keeps."""
    return [habitat_held(seconds) for seconds in (*HABITAT_KEYS, SHOT)]


def habitat_tracks():
    """Returns every animated property of the ecosystem photo as (name, track, declaration), the marks of the sample photo with what moves the parts of the habitat, each under the name of its part."""
    hinges = style.habitat_hinges()
    marks = [told for told in photo_tracks() if told[0] != "lean"]
    return marks + [(part, track, posture(hinges[part].axis, reading)) for part, (track, reading) in habitat_layers().items()]


def habitat_rig(part, drawing):
    """Returns what a part of the habitat holds inside the group that moves it about its hinge, as drawn when nothing moves it."""
    hinge = style.habitat_hinges().get(part)
    return turning(part, drawing, hinge.pivot) if hinge else drawing


def habitat_drawing():
    """Returns the rig of the ecosystem photo, the habitat with every moving part about its hinge, and the marks of its photograph, which holds the habitat as it is at the shot."""
    return photograph_rig(style.habitat(moving=habitat_rig), style.habitat_picture(moving=style.holding(habitat_held(SHOT))))


def habitat_proof():
    """Returns the animated ecosystem photo."""
    return document(PHOTO_LOOP, habitat_tracks(), habitat_drawing())


def fold_tracks(start, reset=WRAP_RESET):
    """Returns the track of the span of a panel that closes onto its fold line from an instant, and the track of the turned panel that then opens from the line, a little past its place before it settles. Both go back to where they start when their scene resets, the wrap unless the reset of another is given."""
    opened = start + FOLD_CLOSE
    closing = Track(1.0).hold(start).to(opened, 0.0, easing=GRAVITY).jump(reset, 1.0)
    opening = Track(0.0).hold(opened).to(opened + FOLD_OPEN, FOLD_PAST, easing=ARRIVE).to(opened + FOLD_OPEN + FOLD_SETTLE, 1.0, easing=SWAY).jump(reset, 0.0)
    return closing, opening


def wrap_layers():
    """Returns what folds every panel of the filter of the wrap, by the name of the panel, as a track and a reading, which turns the values of the track into the pose it gives the panel. The top folds down, then the band under it, then the left side, then the right side. The two layers of the mouth close on one track, and the three pieces of the seal open on one track."""
    layers = {}
    for panel, (turned, start) in WRAP_FOLDS.items():
        closing, opening = fold_tracks(start)
        layers |= {panel: (closing, folded), turned: (opening, folded)}
    return layers | {"mouth-back": layers["mouth"]} | {f"seal-{side}": layers["seal"] for side in style.SIDE_FOLDS}


def wrap_tracks():
    """Returns every animated property of the wrap as (name, track, declaration). A tap dips the filter and the leaf slides down between its layers, the panels fold, and the check pops."""
    hinges = style.fold_hinges()
    tap = Track(0.0, 0.0).hold(WRAP_TAP).to(WRAP_TAP + 0.1, 0.0, DIP, easing=ARRIVE).to(WRAP_TAP + 0.4, 0.0, 0.0, easing=SWAY)
    slide = Track(0.0, 0.0).hold(WRAP_SLIDE[0]).to(WRAP_SLIDE[1], *style.wrap_slide(), easing=GRAVITY).jump(WRAP_RESET, 0.0, 0.0)
    panels = [(panel, track, posture(hinges[panel].axis, reading)) for panel, (track, reading) in wrap_layers().items() if panel == style.fold_motion(panel)]
    confirm = Track(0.0).hold(WRAP_CHECK).to(WRAP_CHECK + 0.18, 1.18, easing=ARRIVE).to(WRAP_CHECK + 0.32, 1.0, easing=SWAY).jump(WRAP_RESET, 0.0)
    scene = Track(1.0).hold(WRAP_FADE).to(WRAP_RESET, 0.0, easing=SWAY).to(WRAP_LOOP, 1.0, easing=SWAY)
    return [("tap", tap, motion.shift), ("slide", slide, motion.shift), *panels, ("confirm", confirm, motion.size), ("scene", scene, motion.opacity)]


def wrap_keys():
    """Returns what the filter of the wrap holds at its four key poses, the pose of every panel by its name with how far the leaf has slid."""
    slide = next(track for name, track, _ in wrap_tracks() if name == "slide")
    return [({panel: reading(*track.at(seconds)) for panel, (track, reading) in wrap_layers().items()}, slide.at(seconds)) for seconds in WRAP_KEYS]


def wrap_rig(panel, drawing):
    """Returns what a panel of the filter holds inside the group that folds it about its hinge, under the name of its track."""
    return turning(style.fold_motion(panel), drawing, style.fold_hinges(style.WRAP_SIZE)[panel].pivot)


def wrap_drawing():
    """Returns the rig of the wrap, the filter with every panel about its hinge and the leaf of the cut between the layers of its mouth, and the check."""
    wrapper = live("tap", style.wrap_filter(wrap_rig, lambda leaf: live("slide", leaf)))
    done = style.group(live("confirm", style.check((0, 0), style.CHECK_SIZE)), f"translate({style.point(style.CHECK_MARK)})")
    return live("scene", wrapper + done)


def wrap_proof():
    """Returns the animated wrap of a leaf."""
    return document(WRAP_LOOP, wrap_tracks(), wrap_drawing())


def pop(start):
    """Returns the track of the size of a thing that pops at an instant, from nothing to a little past its size before it settles."""
    return Track(0.0).hold(start).to(start + 0.18, 1.18, easing=ARRIVE).to(start + 0.32, 1.0, easing=SWAY)


def scan_tracks(view, travel, start, reset):
    """Returns what moves the brackets and the line of a scanner as (name, track, declaration), from the instant it starts until the scene resets. The brackets grow where they stand, each from a little outside its place while it closes on it. The line pops at the top of the code, sweeps down over it as far as it travels and goes, and the brackets go after it."""
    tracks = []
    for index, (closed, away) in enumerate(zip(style.view_corners(view), style.view_corners(style.VIEW_AWAY))):
        opened = tuple(math.copysign(FOCUS_OPEN, far - near) for near, far in zip(closed, away))
        tracks.append((f"corner{index}", Track(*opened).hold(start).to(start + 0.32, 0.0, 0.0, easing=ARRIVE).jump(reset, *opened), motion.shift))
    swept = start + SWEEP[1]
    focus = pop(start).hold(start + SCAN_OUT).to(start + SCAN_OUT + FOCUS_GONE, 0.0, easing=GLIDE)
    beam = pop(start + SCAN_BEAM).hold(swept).to(swept + 0.15, 0.0, easing=GLIDE)
    sweep = Track(0.0).hold(start + SWEEP[0]).to(swept, travel, easing=GLIDE).jump(reset, 0.0)
    return tracks + [("focus", focus, motion.size), ("beam", beam, motion.size), ("sweep", sweep, motion.lift)]


def tube_tracks():
    """Returns every animated property of the tube and scan as (name, track, declaration). The camera opens on the packet above the mouth of the tube that waits below it. The packet tips and lifts a little, then drops in while it levels and the camera travels down with it, and the tube dips under it. The cap comes in from the top right, comes down level onto the mouth, and the tube dips under it too. The scanner reads the code and the check pops."""
    enter, hover, down, seated = CAP_MOVES
    camera = Track(style.TUBE_TRAVEL).hold(TUBE_DROP[0]).to(TUBE_PAN, 0.0, easing=GLIDE).jump(TUBE_RESET, style.TUBE_TRAVEL)
    aim = Track(0.0, 0.0).hold(TUBE_AIM[0]).to(TUBE_AIM[1], *TUBE_TIP, easing=SWAY).to(TUBE_AIM[2], 0.0, 0.0, easing=SWAY)
    drop = Track(0.0).hold(TUBE_AIM[0]).to(TUBE_DROP[0], TUBE_LIFT, easing=SWAY).to(TUBE_DROP[1], style.TUBE_FALL, easing=GRAVITY).jump(TUBE_RESET, 0.0)
    catch = Track(0.0)
    for struck in (TUBE_DROP[1], seated):
        catch = catch.hold(struck).to(struck + 0.08, TUBE_DIP, easing=ARRIVE).to(struck + 0.4, 0.0, easing=SWAY)
    swing = Track(CAP_AWAY[0], CAP_TURN).hold(enter).to(hover, CAP_HOVER[0], CAP_TURN, easing=GLIDE).hold(down).to(seated, 0.0, 0.0, easing=GLIDE).jump(TUBE_RESET, CAP_AWAY[0], CAP_TURN)
    lower = Track(CAP_AWAY[1]).hold(enter).to(hover, CAP_HOVER[1], easing=ARRIVE).hold(down).to(seated, 0.0, easing=GRAVITY).jump(TUBE_RESET, CAP_AWAY[1])
    confirm = pop(TUBE_CHECK).jump(TUBE_RESET, 0.0)
    scene = Track(1.0).hold(TUBE_FADE).to(TUBE_RESET, 0.0, easing=SWAY).to(TUBE_LOOP, 1.0, easing=SWAY)
    moves = [("camera", camera, motion.lift), ("aim", aim, roll), ("drop", drop, motion.lift), ("catch", catch, motion.lift), ("swing", swing, roll), ("lower", lower, motion.lift)]
    top, bottom = style.SCAN_SWEEP
    return [*moves, *scan_tracks(style.SCAN_VIEW, bottom - top, SCAN, TUBE_RESET), ("confirm", confirm, motion.size), ("scene", scene, motion.opacity)]


def still(declaration):
    """Returns the transform attribute that holds a drawing in the pose a declaration gives it."""
    pose = re.sub(r"translateX\(([^)]*)\)", r"translate(\1,0)", declaration.removeprefix("transform:"))
    pose = re.sub(r"scaleX\(([^)]*)\)", r"scale(\1,1)", pose)
    pose = re.sub(r"scaleY\(([^)]*)\)", r"scale(1,\1)", pose)
    return re.sub(r"translateY\(([^)]*)\)", r"translate(0,\1)", pose).replace("px", "").replace("deg", "")


def held(tracks, seconds):
    """Returns what holds a drawing in the pose that the track of a name gives it at an instant, as a function of the name and the drawing. A track of an opacity holds its drawing as see-through as it is at that instant."""
    poses = {name: still(declaration(*track.at(seconds))) for name, track, declaration in tracks if declaration is not motion.opacity}
    shown = {name: track.at(seconds)[0] for name, track, declaration in tracks if declaration is motion.opacity}

    def hold(name, drawing):
        if name in shown:
            return f'<g opacity="{motion.number(shown[name])}">{drawing}</g>'
        return style.group(drawing, poses[name])

    return hold


def tube_keys():
    """Returns what holds everything that moves in the tube and scan at each of its four key poses."""
    return [held(tube_tracks(), seconds) for seconds in TUBE_KEYS]


def tube_drawing():
    """Returns the rig of the tube and scan, everything that moves in the group of its motion."""
    return live("scene", style.tube_stage(live))


def tube_proof():
    """Returns the animated tube and scan."""
    return document(TUBE_LOOP, tube_tracks(), tube_drawing())


def flake_tracks(reset):
    """Returns what grows the three snowflakes of a scene that ends in the cold one after the other and drifts each down while it turns, as (name, track, declaration), until the scene resets."""
    cold = []
    for index, (start, legs) in enumerate(zip(BOX_COLD, BOX_DRIFTS)):
        bloom = Track(0.0).hold(start).to(start + BOX_BLOOM, 1.0, easing=ARRIVE).jump(reset, 0.0)
        drift = Track(0.0, 0.0, 0.0).hold(start)
        for seconds, *reached in legs:
            drift = drift.to(start + seconds, *reached, easing=SWAY)
        cold += [(f"bloom{index}", bloom, motion.size), (f"drift{index}", drift.jump(reset, 0.0, 0.0, 0.0), motion.pose)]
    return cold


def box_tracks():
    """Returns every animated property of the scene that lays the tube in the box as (name, track, declaration). The scanner reads the code of the box while the tube waits upright above it. The tube leans back and lifts a little, tips over as it falls and rocks once on the pile, and the box dips under it. The lid comes in from the top right, comes down level onto the mouth, and the box dips under it too. Three snowflakes then grow one after the other and drift down, and the check pops."""
    lean, drop, laid, rocked, lying = BOX_TIP
    enter, hover, down, seated = LID_MOVES
    height = style.box_wait()[1] - style.boxed(style.BOX_LAID)[1]
    top, bottom = style.box_sweep()
    fall = Track(height).hold(lean).to(drop, height + TUBE_LIFT, easing=SWAY).to(laid, 0.0, easing=GRAVITY).jump(BOX_RESET, height)
    tip = Track(0.0).hold(lean).to(drop, BOX_LEAN, easing=SWAY).to(laid, 90.0, easing=GLIDE).to(rocked, 90.0 + BOX_ROCK, easing=ARRIVE).to(lying, 90.0, easing=SWAY).jump(BOX_RESET, 0.0)
    catch = Track(0.0)
    for struck in (laid, seated):
        catch = catch.hold(struck).to(struck + 0.08, BOX_DIP, easing=ARRIVE).to(struck + 0.4, 0.0, easing=SWAY)
    swing = Track(LID_AWAY[0], LID_TURN).hold(enter).to(hover, LID_HOVER[0], LID_TURN, easing=GLIDE).hold(down).to(seated, 0.0, 0.0, easing=GLIDE).jump(BOX_RESET, LID_AWAY[0], LID_TURN)
    lower = Track(LID_AWAY[1]).hold(enter).to(hover, LID_HOVER[1], easing=ARRIVE).hold(down).to(seated, 0.0, easing=GRAVITY).jump(BOX_RESET, LID_AWAY[1])
    cold = flake_tracks(BOX_RESET)
    confirm = pop(BOX_CHECK).jump(BOX_RESET, 0.0)
    scene = Track(1.0).hold(BOX_FADE).to(BOX_RESET, 0.0, easing=SWAY).to(BOX_LOOP, 1.0, easing=SWAY)
    moves = [("fall", fall, motion.lift), ("tip", tip, rotation), ("catch", catch, motion.lift), ("swing", swing, roll), ("lower", lower, motion.lift)]
    return [*scan_tracks(style.box_view(), bottom - top, BOX_SCAN, BOX_RESET), *moves, *cold, ("confirm", confirm, motion.size), ("scene", scene, motion.opacity)]


def box_keys():
    """Returns what holds everything that moves in the scene of the box at each of its four key poses."""
    return [held(box_tracks(), seconds) for seconds in BOX_KEYS]


def box_drawing():
    """Returns the rig of the scene of the box, everything that moves in the group of its motion."""
    return live("scene", style.box_stage(live))


def box_proof():
    """Returns the animated laying of the tube in the box of dry ice."""
    return document(BOX_LOOP, box_tracks(), box_drawing())


def framing(across, down, zoom):
    """Returns the declaration of a camera that shows the world at a zoom, shifted in the frame, and tells the zoom to the rules that keep every stroke at its width."""
    return f"transform:translate({across:.3f}px,{down:.3f}px) scale({zoom:.4f});--zoom:{zoom:.4f}"


def camera_strokes():
    """Returns the rules that keep every stroke at its width under the camera, at every scale drawn so far."""
    rules = '@property --zoom{syntax:"&lt;number&gt;";inherits:true;initial-value:1}'
    for name, (_, width) in style.stroked(style.PALETTES["light"]).items():
        rules += f".camera .{name}{{stroke-width:calc({style.number(width)}px / var(--zoom))}}"
        for factor in sorted(style.USED_SCALES):
            rules += f".camera .{style.scale_class(factor)} .{name}{{stroke-width:calc({style.number(width / factor)}px / var(--zoom))}}"
    return rules


def framings(track, start, end, easing, opens, closes):
    """Returns the track of a camera once it has gone from one framing to another between two instants, each framing the place of the world in the middle of the frame and the zoom, as the shift and the zoom of the world. The engine moves its camera by framings sampled at a fixed rate, each at the eased share of the way to the place and to the zoom, and the track holds the same framings."""
    whole = (style.TILE / 2, style.TILE / 2)
    (left, wide), (middle, zoom) = opens, closes
    count = math.ceil((end - start) * CAMERA_RATE)
    for index in range(1, count + 1):
        share = motion.eased(easing, index / count)
        near = wide + (zoom - wide) * share
        seen = (far + (close - far) * share for far, close in zip(left, middle))
        track = track.to(start + (end - start) * index / count, *(half - near * place for half, place in zip(whole, seen)), near)
    return track


def closing_in(start, end, easing, middle, zoom):
    """Returns the track of a camera that goes from the whole frame to a place of the world seen closer, between two instants, as the shift and the zoom of the world."""
    whole = (style.TILE / 2, style.TILE / 2)
    return framings(Track(0.0, 0.0, 1.0).hold(start), start, end, easing, (whole, 1), (middle, zoom))


def unbox_tracks():
    """Returns every animated property of the scene that takes the tube out of the box as (name, track, declaration). The lid lifts off the mouth while the box gives under the pull, hovers and leaves by the top right. The tube rocks on the pile, rises as it turns upright, a little past its place above the box, and settles there. The camera closes in on the tube until the frame shows it as its own scan does, the scanner reads its code and the check pops."""
    lifted, hovering, leaving, gone = UNBOX_LID
    rocks, rises, risen, stands = UNBOX_RISE
    height = style.box_wait()[1] - style.boxed(style.BOX_LAID)[1]
    top, bottom = style.SCAN_SWEEP
    swing = Track(0.0, 0.0).hold(lifted).to(hovering, LID_HOVER[0], LID_TURN, easing=GLIDE).hold(leaving).to(gone, LID_AWAY[0], LID_TURN, easing=GLIDE).jump(UNBOX_RESET, 0.0, 0.0)
    lower = Track(0.0).hold(lifted).to(hovering, LID_HOVER[1], easing=ARRIVE).hold(leaving).to(gone, LID_AWAY[1], easing=GLIDE).jump(UNBOX_RESET, 0.0)
    catch = Track(0.0).hold(lifted).to(lifted + 0.08, -BOX_DIP, easing=ARRIVE).to(lifted + 0.4, 0.0, easing=SWAY)
    tip = Track(90.0).hold(rocks).to(rises, 90.0 + BOX_ROCK, easing=SWAY).to(risen, BOX_LEAN, easing=GLIDE).to(stands, 0.0, easing=SWAY).jump(UNBOX_RESET, 90.0)
    fall = Track(0.0).hold(rises).to(risen, height + TUBE_LIFT, easing=GLIDE).to(stands, height, easing=SWAY).jump(UNBOX_RESET, 0.0)
    camera = closing_in(*UNBOX_CLOSE, GLIDE, *style.box_close()).jump(UNBOX_RESET, 0.0, 0.0, 1.0)
    confirm = pop(UNBOX_CHECK).jump(UNBOX_RESET, 0.0)
    scene = Track(1.0).hold(UNBOX_FADE).to(UNBOX_RESET, 0.0, easing=SWAY).to(UNBOX_LOOP, 1.0, easing=SWAY)
    moves = [("swing", swing, roll), ("lower", lower, motion.lift), ("catch", catch, motion.lift), ("tip", tip, rotation), ("fall", fall, motion.lift), ("camera", camera, framing)]
    return [*moves, *scan_tracks(style.SCAN_VIEW, bottom - top, UNBOX_SCAN, UNBOX_RESET), ("confirm", confirm, motion.size), ("scene", scene, motion.opacity)]


def unbox_drawing():
    """Returns the rig of the scene that takes the tube out of the box, everything that moves in the group of its motion."""
    return live("scene", style.unbox_stage(live))


def unbox_keys():
    """Returns what holds everything that moves in the scene that takes the tube out of the box at each of its four key poses. The camera is held on the whole frame, since the sheet draws the poses it has closed in on in the frame it reaches."""
    whole = ("camera", Track(0.0, 0.0), motion.shift)
    tracks = [(name, track, declaration) for name, track, declaration in unbox_tracks() if name != "camera"]
    return [held([*tracks, whole], seconds) for seconds in UNBOX_KEYS]


def unbox_proof():
    """Returns the animated taking of the tube out of the box of dry ice."""
    return document(UNBOX_LOOP, unbox_tracks(), unbox_drawing(), camera_strokes())


def freeze_tracks():
    """Returns every animated property of the scene that puts the box into the freezer as (name, track, declaration). The scanner reads the code of the freezer while the box waits beside it. The box draws back and tilts a little, slides onto the upper shelf, comes down onto it and levels. The door opens a little wider, swings shut through the pose that shows it edge on, and the freezer shakes under it. Three snowflakes then grow one after the other and drift down, and the check pops."""
    lean, pull, home, level = FREEZE_SLIDE
    lifted, down = FREEZE_LOWER
    wider, swung, shut = DOOR_MOVES
    away, lift = (waits - rests for waits, rests in zip(style.FREEZE_WAIT, style.FREEZE_SHELF))
    top, bottom = style.freeze_sweep()
    slide = Track(away, 0.0).hold(lean).to(pull, away + FREEZE_BACK, FREEZE_TILT, easing=SWAY).to(home, 0.0, -FREEZE_TILT, easing=GLIDE).to(level, 0.0, 0.0, easing=SWAY).jump(FREEZE_RESET, away, 0.0)
    lower = Track(lift).hold(lifted).to(down, 0.0, easing=GRAVITY).jump(FREEZE_RESET, lift)
    swing = Track(DOOR_OPEN).hold(wider).to(swung, DOOR_WIDER, easing=SWAY).to(shut, 1.0, easing=GRAVITY).jump(FREEZE_RESET, DOOR_OPEN)
    slam = Track(0.0).hold(shut).to(shut + 0.08, DOOR_SLAM, easing=ARRIVE).to(shut + 0.4, 0.0, easing=SWAY)
    confirm = pop(FREEZE_CHECK).jump(FREEZE_RESET, 0.0)
    scene = Track(1.0).hold(FREEZE_FADE).to(FREEZE_RESET, 0.0, easing=SWAY).to(FREEZE_LOOP, 1.0, easing=SWAY)
    moves = [("slide", slide, roll), ("lower", lower, motion.lift), ("swing", swing, fold), ("slam", slam, motion.across)]
    scan = scan_tracks(style.freeze_view(), bottom - top, FREEZE_SCAN, FREEZE_RESET)
    return [*scan, *moves, *flake_tracks(FREEZE_RESET), ("confirm", confirm, motion.size), ("scene", scene, motion.opacity)]


def freeze_keys():
    """Returns what holds everything that moves in the scene of the freezer at each of its four key poses."""
    return [held(freeze_tracks(), seconds) for seconds in FREEZE_KEYS]


def freeze_drawing():
    """Returns the rig of the scene of the freezer, everything that moves in the group of its motion."""
    return live("scene", style.freeze_stage(live))


def freeze_proof():
    """Returns the animated putting of the box into the freezer."""
    return document(FREEZE_LOOP, freeze_tracks(), freeze_drawing())


def retrieve_tracks():
    """Returns every animated property of the scene that takes the box out of the freezer as (name, track, declaration). The scanner reads the code of the shut freezer. The door swings open through the pose that shows it edge on, a little wider than it rests, and the freezer gives under the pull. The box draws back, lifts off the shelf and tilts a little, slides out to the place it rests at beside the freezer and levels, and the check pops."""
    pulled, widest, settled = RETRIEVE_DOOR
    lean, pull, out, level = RETRIEVE_SLIDE
    away, lift = (waits - rests for waits, rests in zip(style.FREEZE_WAIT, style.FREEZE_SHELF))
    top, bottom = style.freeze_sweep()
    slide = Track(0.0, 0.0).hold(lean).to(pull, -FREEZE_BACK, -FREEZE_TILT, easing=SWAY).to(out, away, FREEZE_TILT, easing=GLIDE).to(level, away, 0.0, easing=SWAY).jump(RETRIEVE_RESET, 0.0, 0.0)
    lower = Track(0.0).hold(lean).to(pull, lift, easing=SWAY).jump(RETRIEVE_RESET, 0.0)
    swing = Track(1.0).hold(pulled).to(widest, DOOR_WIDER, easing=GLIDE).to(settled, DOOR_OPEN, easing=SWAY).jump(RETRIEVE_RESET, 1.0)
    slam = Track(0.0).hold(pulled).to(pulled + 0.08, -DOOR_SLAM, easing=ARRIVE).to(pulled + 0.4, 0.0, easing=SWAY)
    confirm = pop(RETRIEVE_CHECK).jump(RETRIEVE_RESET, 0.0)
    scene = Track(1.0).hold(RETRIEVE_FADE).to(RETRIEVE_RESET, 0.0, easing=SWAY).to(RETRIEVE_LOOP, 1.0, easing=SWAY)
    moves = [("slide", slide, roll), ("lower", lower, motion.lift), ("swing", swing, fold), ("slam", slam, motion.across)]
    scan = scan_tracks(style.freeze_view(), bottom - top, FREEZE_SCAN, RETRIEVE_RESET)
    return [*scan, *moves, ("confirm", confirm, motion.size), ("scene", scene, motion.opacity)]


def retrieve_keys():
    """Returns what holds everything that moves in the scene that empties the freezer at each of its four key poses."""
    return [held(retrieve_tracks(), seconds) for seconds in RETRIEVE_KEYS]


def retrieve_drawing():
    """Returns the rig of the scene that empties the freezer, everything that moves in the group of its motion."""
    return live("scene", style.retrieve_stage(live))


def retrieve_proof():
    """Returns the animated taking of the box out of the freezer."""
    return document(RETRIEVE_LOOP, retrieve_tracks(), retrieve_drawing())


def clean_tracks():
    """Returns every animated property of the scene that cleans the blade as (name, track, declaration). The wash bottle comes in from the top right and tilts over the sheet of paper, and each squeeze lets a drop grow at its spout, fall and sink into the sheet, which dips under it. The bottle leaves as it came. The sheet goes down to the blade until its fold line lies on the back of the blade, and its upper half folds down onto that line behind the blade. The folded paper wipes from the handle to the tip, hops back and wipes again, the scalpel giving a little each time. The paper is then tossed up and falls out of the frame, the sparkles pop around the blade one after the other, each twinkling once, and the check pops."""
    arrive, tilted = CLEAN_ENTER
    leave, gone = CLEAN_LEAVE
    lifted, lands = CLEAN_CARRY
    let, land, taken = CLEAN_FALL
    wind, thrown, out = CLEAN_TOSS
    (back, up, lean), (off, under, spun) = CLEAN_THROW
    tip, heel = style.CLEAN_REACH
    reach = tip - heel
    onto = tuple(blade - sheet for blade, sheet in zip(style.clean_heel(), style.CLEAN_SHEET))
    pour = Track(CLEAN_AWAY[0], 0.0).hold(arrive).to(tilted, 0.0, style.CLEAN_TILT, easing=GLIDE).hold(leave).to(gone, CLEAN_AWAY[0], 0.0, easing=GLIDE)
    rise = Track(CLEAN_AWAY[1]).hold(arrive).to(tilted, 0.0, easing=ARRIVE).hold(leave).to(gone, CLEAN_AWAY[1], easing=GLIDE)
    squeeze, dip, beads = Track(1.0), Track(0.0), []
    for index, pressed in enumerate(CLEAN_DROPS):
        squeeze = squeeze.hold(pressed).to(pressed + 0.08, CLEAN_SQUEEZE, easing=ARRIVE).to(pressed + 0.3, 1.0, easing=SWAY)
        dip = dip.hold(pressed + land).to(pressed + land + 0.08, CLEAN_DIP, easing=ARRIVE).to(pressed + land + 0.3, 0.0, easing=SWAY)
        bead = Track(0.0).hold(pressed).to(pressed + let, 1.0, easing=ARRIVE).hold(pressed + land).to(pressed + taken, 0.0, easing=GLIDE)
        fall = Track(0.0).hold(pressed + let).to(pressed + land, CLEAN_DROP, easing=GRAVITY).jump(CLEAN_RESET, 0.0)
        beads += [(f"bead{index}", bead, motion.size), (f"fall{index}", fall, motion.lift)]
    carry = Track(0.0, 0.0).hold(lifted).to(lands, *onto, easing=GLIDE).jump(CLEAN_RESET, 0.0, 0.0)
    flap = Track(1.0).hold(CLEAN_FOLD).to(CLEAN_FOLD + FOLD_CLOSE, 0.0, easing=GRAVITY).jump(CLEAN_RESET, 1.0)
    first, *later = CLEAN_WIPES
    ended = first + CLEAN_WIPE
    wipe, hop, give = Track(0.0, 0.0).hold(first).to(ended, reach, 0.0, easing=GLIDE), Track(0.0).hold(ended), Track(0.0)
    for start in later:
        wipe = wipe.to(start, 0.0, 0.0, easing=SWAY).to(start + CLEAN_WIPE, reach, 0.0, easing=GLIDE)
        hop = hop.to((ended + start) / 2, CLEAN_HOP, easing=SWAY).to(start, 0.0, easing=SWAY)
        ended = start + CLEAN_WIPE
    for start in CLEAN_WIPES:
        give = give.hold(start).to(start + CLEAN_WIPE, CLEAN_GIVE, easing=GLIDE).to(start + CLEAN_WIPE + 0.2, 0.0, easing=SWAY)
    wipe = wipe.hold(wind).to(thrown, reach + back, lean, easing=SWAY).to(out, reach + off, spun, easing=GRAVITY).jump(CLEAN_RESET, 0.0, 0.0)
    hop = hop.hold(wind).to(thrown, up, easing=SWAY).to(out, under, easing=GRAVITY).jump(CLEAN_RESET, 0.0)
    first, apart, steady, dimmed = CLEAN_SPARKLE
    shines = []
    for index in range(len(style.CLEAN_SPARKLES)):
        lit = first + index * apart
        twinkle = pop(lit).hold(lit + steady).to(lit + steady + 0.15, dimmed, easing=SWAY).to(lit + steady + 0.3, 1.0, easing=SWAY).jump(CLEAN_RESET, 0.0)
        shines.append((f"shine{index}", twinkle, motion.size))
    confirm = pop(CLEAN_CHECK).jump(CLEAN_RESET, 0.0)
    scene = Track(1.0).hold(CLEAN_FADE).to(CLEAN_RESET, 0.0, easing=SWAY).to(CLEAN_LOOP, 1.0, easing=SWAY)
    bottle = [("pour", pour, roll), ("rise", rise, motion.lift), ("squeeze", squeeze, fold)]
    sheet = [("carry", carry, motion.shift), ("dip", dip, motion.lift), ("flap", flap, posture(0, folded)), ("wipe", wipe, roll), ("hop", hop, motion.lift)]
    return [*bottle, *beads, *sheet, ("give", give, motion.across), *shines, ("confirm", confirm, motion.size), ("scene", scene, motion.opacity)]


def clean_keys():
    """Returns what holds everything that moves in the scene that cleans the blade at each of its four key poses."""
    return [held(clean_tracks(), seconds) for seconds in CLEAN_KEYS]


def clean_drawing():
    """Returns the rig of the scene that cleans the blade, everything that moves in the group of its motion."""
    return live("scene", style.clean_stage(live, len(CLEAN_DROPS)))


def clean_proof():
    """Returns the animated cleaning of the blade of the scalpel."""
    return document(CLEAN_LOOP, clean_tracks(), clean_drawing())


def dry_tracks():
    """Returns every animated property of the scene that puts the tube into the freeze dryer as (name, track, declaration). The scanner reads the code of the freeze dryer while the tube waits beside it. The chamber gives a little, lifts off and leaves by the top. The tube draws back and tilts a little, rises above its rack as it travels to it, levels and drops in. The chamber comes back down to a hover, comes down onto the base, and the freeze dryer dips under it. The readings of the time then follow each other on the display, each shrinking to nothing as the next grows, while one drop after the other grows at the vent of the cap, darts to the wall of the chamber on either side in turn, falls along it and shrinks behind the base. The check pops."""
    lifts, gives, gone = BELL_LIFT
    enter, hover, down, seated = BELL_SHUT
    leaves, back, above, level = DRY_CARRY
    drops, lands = DRY_DROP
    first, pace = DRY_COUNT
    lane, rise, fall = DRY_LANE
    away, wait = (waits - rests for waits, rests in zip(style.DRYER_WAIT, style.DRYER_REST))
    over = style.DRYER_MOUTH[1] - style.RACK[1] - DRY_HOVER - style.DRYER_REST[1]
    top, bottom = style.freeze_sweep(style.DRYER_PLATE)
    lift = Track(0.0).hold(lifts).to(gives, BELL_GIVE, easing=ARRIVE).to(gone, BELL_AWAY, easing=GRAVITY).hold(enter).to(hover, BELL_OVER, easing=ARRIVE).hold(down).to(seated, 0.0, easing=GRAVITY)
    carry = Track(away, 0.0).hold(leaves).to(back, away + DRY_BACK, DRY_TILT, easing=SWAY).to(above, 0.0, -DRY_TILT, easing=GLIDE).to(level, 0.0, 0.0, easing=SWAY).jump(DRY_RESET, away, 0.0)
    lower = Track(wait).hold(leaves).to(above, over, easing=ARRIVE).hold(drops).to(lands, 0.0, easing=GRAVITY).jump(DRY_RESET, wait)
    settle = Track(0.0).hold(seated).to(seated + 0.08, BELL_DIP, easing=ARRIVE).to(seated + 0.4, 0.0, easing=SWAY)
    times, last = [], len(style.DRYER_SHARES) - 1
    for index in range(last + 1):
        shown = first + index * pace
        size = Track(0.0).hold(shown).to(shown + DRY_SWAP, 1.0)
        size = size.hold(shown + pace - DRY_SWAP).to(shown + pace, 0.0) if index < last else size.jump(DRY_RESET, 0.0)
        times.append((f"time{index}", size, motion.size))
    water = []
    for index, start in enumerate(DRY_SEEPS):
        grown, turns, shrinks, sunk = (start + beat for beat in DRY_SEEP)
        side = lane if index % 2 else -lane
        seep = Track(0.0).hold(start).to(grown, 1.0, easing=ARRIVE).hold(shrinks).to(sunk, 0.0, easing=GLIDE)
        leave = Track(0.0, 0.0).hold(start).to(turns, side, rise, easing=ARRIVE).to(sunk, side, fall, easing=GRAVITY).jump(DRY_RESET, 0.0, 0.0)
        water += [(f"seep{index}", seep, motion.size), (f"leave{index}", leave, motion.shift)]
    confirm = pop(DRY_CHECK).jump(DRY_RESET, 0.0)
    scene = Track(1.0).hold(DRY_FADE).to(DRY_RESET, 0.0, easing=SWAY).to(DRY_LOOP, 1.0, easing=SWAY)
    moves = [("raise", lift, motion.lift), ("carry", carry, roll), ("lower", lower, motion.lift), ("settle", settle, motion.lift)]
    scan = scan_tracks(style.freeze_view(style.DRYER_PLATE), bottom - top, DRY_SCAN, DRY_RESET)
    return [*scan, *moves, *times, *water, ("confirm", confirm, motion.size), ("scene", scene, motion.opacity)]


def dry_keys():
    """Returns what holds everything that moves in the scene of the freeze dryer at each of its four key poses."""
    return [held(dry_tracks(), seconds) for seconds in DRY_KEYS]


def dry_drawing():
    """Returns the rig of the scene of the freeze dryer, everything that moves in the group of its motion."""
    return live("scene", style.dry_stage(live))


def dry_proof():
    """Returns the animated putting of the tube into the freeze dryer."""
    return document(DRY_LOOP, dry_tracks(), dry_drawing())


def dried_tracks():
    """Returns every animated property of the scene that takes the tube out of the freeze dryer as (name, track, declaration). The chamber gives a little, lifts off and leaves by the top. The tube rises out of its rack, draws back and tilts a little, travels to the place beside the freeze dryer where it waits in the scene that puts it in as it comes down to it, and levels. The camera closes in on the tube until the frame shows it as its own scan does, the scanner reads its code and the check pops."""
    lifts, gives, gone = DRIED_LIFT
    rises, risen = DRIED_RISE
    leaves, back, beside, level = DRIED_CARRY
    away, wait = (waits - rests for waits, rests in zip(style.DRYER_WAIT, style.DRYER_REST))
    over = style.DRYER_MOUTH[1] - style.RACK[1] - DRY_HOVER - style.DRYER_REST[1]
    top, bottom = style.SCAN_SWEEP
    lift = Track(0.0).hold(lifts).to(gives, BELL_GIVE, easing=ARRIVE).to(gone, BELL_AWAY, easing=GRAVITY).jump(DRIED_RESET, 0.0)
    carry = Track(0.0, 0.0).hold(leaves).to(back, -DRY_BACK, -DRY_TILT, easing=SWAY).to(beside, away, DRY_TILT, easing=GLIDE).to(level, away, 0.0, easing=SWAY).jump(DRIED_RESET, 0.0, 0.0)
    lower = Track(0.0).hold(rises).to(risen, over, easing=GLIDE).hold(back).to(beside, wait, easing=GLIDE).jump(DRIED_RESET, 0.0)
    camera = closing_in(*DRIED_CLOSE, GLIDE, *style.dried_close()).jump(DRIED_RESET, 0.0, 0.0, 1.0)
    confirm = pop(DRIED_CHECK).jump(DRIED_RESET, 0.0)
    scene = Track(1.0).hold(DRIED_FADE).to(DRIED_RESET, 0.0, easing=SWAY).to(DRIED_LOOP, 1.0, easing=SWAY)
    moves = [("raise", lift, motion.lift), ("carry", carry, roll), ("lower", lower, motion.lift), ("camera", camera, framing)]
    return [*moves, *scan_tracks(style.SCAN_VIEW, bottom - top, DRIED_SCAN, DRIED_RESET), ("confirm", confirm, motion.size), ("scene", scene, motion.opacity)]


def dried_keys():
    """Returns what holds everything that moves in the scene that takes the tube out of the freeze dryer at each of its four key poses. The camera is held on the whole frame, since the sheet draws the poses it has closed in on in the frame it reaches."""
    whole = ("camera", Track(0.0, 0.0), motion.shift)
    tracks = [(name, track, declaration) for name, track, declaration in dried_tracks() if name != "camera"]
    return [held([*tracks, whole], seconds) for seconds in DRIED_KEYS]


def dried_drawing():
    """Returns the rig of the scene that takes the tube out of the freeze dryer, everything that moves in the group of its motion."""
    return live("scene", style.dried_stage(live))


def dried_proof():
    """Returns the animated taking of the tube out of the freeze dryer."""
    return document(DRIED_LOOP, dried_tracks(), dried_drawing(), camera_strokes())


def settling(struck):
    """Returns the tracks of the display of the balance for the instants at which its pan is struck or freed, the line that swings and the level line. The line swings as high as the pan gives, lower as the pan comes back, and flattens once the pan holds, while the level line thins to nothing as the swing starts and comes back as it ends."""
    high, low = style.BALANCE_SWINGS
    wave, level = Track(0.0), Track(1.0)
    for instant in struck:
        gives, returns, holds = (instant + beat for beat in WEIGH_GIVE)
        wave = wave.hold(instant).to(gives, 1.0, easing=ARRIVE).to(returns, low / high, easing=SWAY).to(holds, 0.0, easing=SWAY)
        level = level.hold(instant).to(gives, 0.0, easing=ARRIVE).hold(returns).to(holds, 1.0, easing=SWAY)
    return wave, level


def giving(landings):
    """Returns the track of a loaded pan that gives under whatever lands on it at some instants, comes back past where it rests and holds, as how far down it stands from where it rests."""
    give = Track(0.0)
    for landed in landings:
        gives, returns, holds = (landed + beat for beat in WEIGH_GIVE)
        give = give.hold(landed).to(gives, style.PAN_GIVES - style.PAN_RESTS, easing=ARRIVE).to(returns, style.PAN_BACK - style.PAN_RESTS, easing=SWAY).to(holds, 0.0, easing=SWAY)
    return give


def weigh_tracks():
    """Returns every animated property of the scene that weighs the packet as (name, track, declaration). The camera opens on the capped tube, which stands beside the balance as far as the camera travels. The cap lifts off while the tube gives under the pull, hovers and leaves by the top right. The packet rises until its foot clears the mouth, draws back and leans a little, and travels to the balance while the camera travels with it. It keeps its height and leans little until it is clear of the tube, then leans into the way as it comes down to a hover above the pan, and levels as it arrives. The scanner reads the code of the balance. The packet drops onto the pan, which gives under it, comes back past where it rests and holds, and the packet goes with it. The line of the display swings as high as the pan gives, lower as the pan comes back, and flattens once the pan holds, while the level line thins to nothing as the swing starts and comes back as it ends. The check pops."""
    lifted, hovering, leaving, gone = WEIGH_CAP
    rises, risen = WEIGH_RISE
    leaves, back, over = WEIGH_CARRY
    drops, lands = WEIGH_DROP
    gives, returns, holds = (lands + beat for beat in WEIGH_GIVE)
    away, landed = style.weigh_landed()
    top, bottom = style.freeze_sweep(style.BALANCE_PLATE)
    swing = Track(0.0, 0.0).hold(lifted).to(hovering, CAP_HOVER[0], CAP_TURN, easing=GLIDE).hold(leaving).to(gone, CAP_AWAY[0], CAP_TURN, easing=GLIDE).jump(WEIGH_RESET, 0.0, 0.0)
    lift = Track(0.0).hold(lifted).to(hovering, CAP_HOVER[1], easing=ARRIVE).hold(leaving).to(gone, CAP_AWAY[1], easing=GLIDE).jump(WEIGH_RESET, 0.0)
    pull = Track(0.0).hold(lifted).to(lifted + 0.08, -TUBE_DIP, easing=ARRIVE).to(lifted + 0.4, 0.0, easing=SWAY)
    clear = back + WEIGH_LOWER * (over - back)
    rise = Track(0.0).hold(rises).to(risen, style.weigh_clear(), easing=GLIDE).hold(clear).to(over, landed - style.WEIGH_HOVER, easing=SWAY).hold(drops).to(lands, landed, easing=GRAVITY).jump(WEIGH_RESET, 0.0)
    carry = Track(0.0).hold(leaves).to(back, DRY_BACK, easing=SWAY).to(over, away, easing=GLIDE).jump(WEIGH_RESET, 0.0)
    lean = Track(0.0).hold(leaves).to(back, DRY_TILT, easing=SWAY).to(clear, -DRY_TILT, easing=SWAY).to((clear + over) / 2, -WEIGH_TILT, easing=SWAY).to(over, 0.0, easing=SWAY)
    camera = Track(-style.WEIGH_TRAVEL).hold(back).to(over, 0.0, easing=GLIDE).jump(WEIGH_RESET, -style.WEIGH_TRAVEL)
    give = Track(0.0).hold(lands).to(gives, style.PAN_GIVES, easing=ARRIVE).to(returns, style.PAN_BACK, easing=SWAY).to(holds, style.PAN_RESTS, easing=SWAY).jump(WEIGH_RESET, 0.0)
    wave, level = settling((lands,))
    confirm = pop(WEIGH_CHECK).jump(WEIGH_RESET, 0.0)
    scene = Track(1.0).hold(WEIGH_FADE).to(WEIGH_RESET, 0.0, easing=SWAY).to(WEIGH_LOOP, 1.0, easing=SWAY)
    cap = [("swing", swing, roll), ("lift", lift, motion.lift), ("pull", pull, motion.lift)]
    load = [("rise", rise, motion.lift), ("carry", carry, motion.across), ("lean", lean, rotation), ("camera", camera, motion.across)]
    pan = [("give", give, motion.lift), ("swell", wave, swell), ("level", level, swell)]
    scan = scan_tracks(style.freeze_view(style.BALANCE_PLATE), bottom - top, WEIGH_SCAN, WEIGH_RESET)
    return [*cap, *load, *scan, *pan, ("confirm", confirm, motion.size), ("scene", scene, motion.opacity)]


def weigh_keys():
    """Returns what holds everything that moves in the scene that weighs the packet at each of its four key poses."""
    return [held(weigh_tracks(), seconds) for seconds in WEIGH_KEYS]


def weigh_drawing():
    """Returns the rig of the scene that weighs the packet, everything that moves in the group of its motion."""
    return live("scene", style.weigh_stage(live))


def weigh_proof():
    """Returns the animated weighing of the packet on the balance."""
    return document(WEIGH_LOOP, weigh_tracks(), weigh_drawing())


def fraction_layers():
    """Returns what unfolds every panel of the packet, by the name of the panel, as a track and a reading, the wrap played backwards. The right side opens first, then the left side, the band and the top. A turned panel closes onto its fold line and the panel under it then opens from that line. The two layers of the mouth open on one track, and the three pieces of the seal close on one track."""
    layers = {}
    for panel, (turned, start) in FRACTION_FOLDS.items():
        closing, opening = fold_tracks(start, FRACTION_RESET)
        layers |= {turned: (closing, folded), panel: (opening, folded)}
    return layers | {"mouth-back": layers["mouth"]} | {f"seal-{side}": layers["seal"] for side in style.SIDE_FOLDS}


def pressed(down, span):
    return f"transform:translateY({motion.number(down)}px) scaleY({span:.4f})"


def tweezers_tracks():
    """Returns the tracks of the tweezers, how far across and how far down their tips stand in the world, how far they lean and how wide they open. They come down their own length onto the first piece in the mouth of the filter, close on it, lift it and carry it over the swung cap to the place above the mouth of the vial, level on the way and leaning once there. At every drop they open, leave over the cap by the right of the frame and, for the next piece, close outside the frame and come back the same way."""
    enters, takes, grips, lifts, leaves = FRACTION_PICK
    opens, goes, gone = FRACTION_LEAVE
    waits, away = style.TWEEZERS_WAITS
    pick, over = style.tweezers_pick(), style.tweezers_over()
    steep, level, leaning = style.TWEEZERS_TURNS
    reach = Track(waits[0]).hold(enters).to(takes, pick[0], easing=GLIDE).hold(leaves).to(FRACTION_OVER, over[0], easing=GLIDE)
    dip = Track(waits[1]).hold(enters).to(takes, pick[1], easing=GLIDE).hold(lifts).to(leaves, pick[1] - style.TWEEZERS_LIFT, easing=SWAY)
    dip = dip.hold(FRACTION_RISE).to(FRACTION_ARC, style.TWEEZERS_ARC, easing=SWAY).to(FRACTION_OVER, over[1], easing=SWAY)
    slant = Track(steep).hold(leaves).to(FRACTION_LEVEL, level, easing=SWAY).to(FRACTION_OVER, leaning, easing=SWAY)
    grip = Track(style.TWEEZERS_OPEN).hold(takes).to(grips, 1.0, easing=SWAY)
    for index, drop in enumerate(FRACTION_DROPS):
        if index:
            taken, shut, back, there = (drop + beat for beat in FRACTION_FETCH)
            grip = grip.hold(taken).to(shut, 1.0, easing=SWAY)
            reach = reach.hold(back).to(there, over[0], easing=GLIDE)
            dip = dip.hold(back).to((back + there) / 2, style.TWEEZERS_ARC, easing=SWAY).to(there, over[1], easing=SWAY)
            slant = slant.hold(back).to(there, leaning, easing=SWAY)
        grip = grip.hold(drop).to(drop + opens, style.TWEEZERS_OPEN, easing=ARRIVE)
        reach = reach.hold(drop + goes).to(drop + gone, away[0], easing=GLIDE)
        dip = dip.hold(drop + goes).to(drop + (goes + gone) / 2, style.TWEEZERS_ARC, easing=SWAY).to(drop + gone, away[1], easing=SWAY)
        slant = slant.hold(drop + goes).to(drop + gone, level, easing=SWAY)
    return reach.jump(FRACTION_RESET, waits[0]), dip.jump(FRACTION_RESET, waits[1]), slant.jump(FRACTION_RESET, steep), grip


def following(track, course, begins, ends, reading):
    """Returns a track once it has gone the way of another between two instants, every value of the other read through `reading` and every easing kept."""
    for before, after in zip(course.stops, course.stops[1:]):
        if before.seconds >= begins and after.seconds <= ends and before.values != after.values:
            track = track.hold(before.seconds).to(after.seconds, reading(after.values[0]), easing=before.easing)
    return track


def piece_tracks(index, reach, dip, opening):
    """Returns the tracks of one piece of the dried sample as (name, track, declaration), how far across and how far down it is from its place in the vial, in the units of the vial, and how it unfolds with the mouth of the filter, given the tracks of the tips of the tweezers and the track that opens the mouth. The piece lies pressed onto the top fold until the mouth opens. The first piece goes with the tweezers from the instant they lift it. Every other piece goes to the tweezers where they wait outside the frame. Each goes with the tweezers until its drop, then falls to its place."""
    waits, press = style.piece_waits(index), style.piece_folds(index)
    drop = FRACTION_DROPS[index]
    falls, lands = (drop + beat for beat in FRACTION_FALL)
    readings = [lambda value, base=base: base + value / style.VIAL_SIZE for base in style.piece_held(index, (0, 0))]
    courses, begins = [Track(waits[0]), Track(waits[1])], FRACTION_PICK[3]
    if index:
        taken, begins = drop + FRACTION_FETCH[0], drop + FRACTION_FETCH[1]
        courses = [track.hold(taken).to(begins, reading(away), easing=SWAY) for track, reading, away in zip(courses, readings, style.TWEEZERS_WAITS[1])]
    fetch, lower = (
        following(track, course, begins, drop, reading).hold(falls).to(lands, 0.0, easing=GRAVITY).jump(FRACTION_RESET, start)
        for track, course, reading, start in zip(courses, (reach, dip), readings, waits)
    )
    unfold = Track(press, 0.0)
    for before, after in zip(opening.stops, opening.stops[1:]):
        unfold = unfold.to(after.seconds, press * (1 - after.values[0]), after.values[0], easing=before.easing)
    return [(f"fetch{index}", fetch, motion.across), (f"lower{index}", lower, motion.lift), (f"unfold{index}", unfold, pressed)]


def fraction_tracks():
    """Returns every animated property of the scene that takes a fraction of the dried sample into the grinding vial as (name, track, declaration). The packet lifts off the pan, which comes up past its empty height and holds, draws back and leans a little, and travels to the place beside the balance while the camera travels with it. It unfolds there, the wrap played backwards, while the camera closes in on it, and the rack with the vial comes onto the pan outside the frame. The tweezers take a piece from the mouth of the filter and the camera follows it back to the balance as it pulls back. The scanner reads the code of the vial. The pieces drop in one by one, the pan gives under each, comes back past where it rests and holds, and the line of the display swings each time the pan moves. The check pops."""
    lifts, lifted = FRACTION_LIFT
    leaves, back, over = FRACTION_CARRY
    stands, stood = FRACTION_RACK
    gives, returns, holds = (FRACTION_FREED + beat for beat in WEIGH_GIVE)
    travel, plate = style.fraction_travel(), style.vial_plate()
    whole, beside, close = ((style.TILE / 2, style.TILE / 2), 1.0), (style.FILTER_PLACE, 1.0), (style.FILTER_PLACE, 1 / style.packet_size())
    hinges, layers = style.fold_hinges(), fraction_layers()
    landings = [drop + FRACTION_FALL[1] for drop in FRACTION_DROPS]
    top, bottom = style.freeze_sweep(plate)
    lift = Track(0.0).hold(lifts).to(lifted, -style.WEIGH_HOVER, easing=SWAY).hold(back).to(over, travel[1], easing=GLIDE).jump(FRACTION_RESET, 0.0)
    carry = Track(0.0).hold(leaves).to(back, -DRY_BACK, easing=SWAY).to(over, travel[0], easing=GLIDE).jump(FRACTION_RESET, 0.0)
    lean = Track(0.0).hold(leaves).to(back, -DRY_TILT, easing=SWAY).to((back + over) / 2, WEIGH_TILT, easing=SWAY).to(over, 0.0, easing=SWAY)
    panels = [(panel, track, posture(hinges[panel].axis, reading)) for panel, (track, reading) in layers.items() if panel == style.fold_motion(panel)]
    unload = Track(0.0).hold(FRACTION_FREED).to(gives, -style.PAN_RESTS - style.PAN_BACK, easing=ARRIVE).to(returns, style.PAN_BACK / 2 - style.PAN_RESTS, easing=SWAY)
    unload = unload.to(holds, -style.PAN_RESTS, easing=SWAY).hold(stands).to(stood, 0.0, easing=SWAY)
    give = giving(landings)
    wave, level = settling((FRACTION_FREED, *landings))
    show = Track(0.0).hold(stands).to(stood, 1.0).jump(FRACTION_RESET, 0.0)
    reach, dip, slant, grip = tweezers_tracks()
    pieces = [entry for index in range(len(style.FRACTION_PIECES)) for entry in piece_tracks(index, reach, dip, layers["mouth"][0])]
    camera = framings(Track(0.0, 0.0, 1.0).hold(back), back, over, GLIDE, whole, beside).hold(FRACTION_CLOSE[0])
    camera = framings(camera, *FRACTION_CLOSE, GLIDE, beside, close).hold(FRACTION_RETURN[0])
    camera = framings(camera, *FRACTION_RETURN, GLIDE, close, whole).jump(FRACTION_RESET, 0.0, 0.0, 1.0)
    confirm = pop(FRACTION_CHECK).jump(FRACTION_RESET, 0.0)
    scene = Track(1.0).hold(FRACTION_FADE).to(FRACTION_RESET, 0.0, easing=SWAY).to(FRACTION_LOOP, 1.0, easing=SWAY)
    load = [("lift", lift, motion.lift), ("carry", carry, motion.across), ("lean", lean, rotation), *panels]
    pan = [("unload", unload, motion.lift), ("give", give, motion.lift), ("swell", wave, swell), ("level", level, swell), ("show", show, motion.opacity)]
    tool = [("reach", reach, motion.across), ("dip", dip, motion.lift), ("slant", slant, rotation), ("grip", grip, fold)]
    scan = scan_tracks(style.freeze_view(plate), bottom - top, FRACTION_SCAN, FRACTION_RESET)
    return [*load, *pan, *tool, *pieces, ("camera", camera, framing), *scan, ("confirm", confirm, motion.size), ("scene", scene, motion.opacity)]


def shot_keys(tracks, instants):
    """Returns what holds everything that moves in a scene at some instants, the camera where it stands at each, given every animated property of the scene."""
    camera = next(track for name, track, _ in tracks if name == "camera")

    def key(seconds):
        hold = held([entry for entry in tracks if entry[0] != "camera"], seconds)
        across, down, zoom = camera.at(seconds)
        return lambda name, drawing: style.zoomed(drawing, zoom, (across, down)) if name == "camera" else hold(name, drawing)

    return [key(seconds) for seconds in instants]


def fraction_keys():
    """Returns what holds everything that moves in the scene that takes a fraction into the grinding vial at each of its four key poses, the camera where it stands at each."""
    return shot_keys(fraction_tracks(), FRACTION_KEYS)


def fraction_drawing():
    """Returns the rig of the scene that takes a fraction into the grinding vial, everything that moves in the group of its motion."""
    return live("scene", style.fraction_stage(live))


def fraction_proof():
    """Returns the animated taking of a fraction of the dried sample into the grinding vial."""
    return document(FRACTION_LOOP, fraction_tracks(), fraction_drawing(), camera_strokes())


def balls_tracks():
    """Returns every animated property of the scene that drops three steel balls into the grinding vial as (name, track, declaration). The camera closes in on the vial that hangs in its rack on the pan. The three balls come down from above the frame to a row above the mouth and wait there, still while the pan moves under them. They drop in one after the other, each once the pan holds again, straight to its place in the foot. The pan gives under each, comes back past where it rests and holds, and every landing tosses the pieces of the dried sample up, which come down over the balls. The cap swings shut about its hinge, over the last stretch of the swing the strap that lies gives way to the strap that bends, the pan dips under the snap, and the check pops. The lines of the display lie still."""
    enters, waits = BALLS_ENTER
    shuts, bends, shut = BALLS_SHUT
    tossed, settled = BALLS_HOP
    landings = [drop + BALLS_FALL for drop in BALLS_DROPS]
    give = giving(landings).hold(shut).to(shut + 0.08, BALLS_SNAP, easing=ARRIVE).to(shut + 0.4, 0.0, easing=SWAY)
    load = []
    for index, (drop, landed) in enumerate(zip(BALLS_DROPS, landings)):
        across, down = style.ball_waits(index)
        fall = Track(down - style.BALL_ENTERS).hold(enters).to(waits, down, easing=GLIDE)
        fall = following(fall, give, waits, drop, lambda value, down=down: down - value / style.VIAL_SIZE)
        fall = fall.hold(drop).to(landed, 0.0, easing=GRAVITY).jump(BALLS_RESET, down - style.BALL_ENTERS)
        roll = Track(across).hold(drop).to(landed, 0.0, easing=GRAVITY).jump(BALLS_RESET, across)
        load += [(f"roll{index}", roll, motion.across), (f"fall{index}", fall, motion.lift)]
    for index, hop in enumerate(style.BALL_HOPS):
        shove, toss = Track(0.0), Track(0.0)
        for count, landed in enumerate(landings, 1):
            across, down = style.piece_settles(index, count)
            apex = min(toss.last.values[0], down) - hop
            shove = shove.hold(landed).to(landed + settled, across, easing=SWAY)
            toss = toss.hold(landed).to(landed + tossed, apex, easing=ARRIVE).to(landed + settled, down, easing=GRAVITY)
        load += [(f"shove{index}", shove.jump(BALLS_RESET, 0.0), motion.across), (f"toss{index}", toss.jump(BALLS_RESET, 0.0), motion.lift)]
    swung = float(style.VIAL_SWING)
    swing = Track(swung).hold(shuts).to(shut, 0.0, easing=GRAVITY).jump(BALLS_RESET, swung)
    slack = Track(1.0).hold(bends).to(shut, 0.0).jump(BALLS_RESET, 1.0)
    bent = Track(0.0).hold(bends).to(shut, 1.0).jump(BALLS_RESET, 0.0)
    camera = closing_in(*BALLS_CLOSE, GLIDE, style.hung(style.VIAL_FOCUS), 1 / style.VIAL_SIZE).jump(BALLS_RESET, 0.0, 0.0, 1.0)
    confirm = pop(BALLS_CHECK).jump(BALLS_RESET, 0.0)
    scene = Track(1.0).hold(BALLS_FADE).to(BALLS_RESET, 0.0, easing=SWAY).to(BALLS_LOOP, 1.0, easing=SWAY)
    pan = [("give", give, motion.lift), ("swell", Track(0.0), swell), ("level", Track(1.0), swell)]
    cap = [("swing", swing, rotation), ("slack", slack, motion.opacity), ("bent", bent, motion.opacity)]
    return [*pan, *load, *cap, ("camera", camera, framing), ("confirm", confirm, motion.size), ("scene", scene, motion.opacity)]


def balls_keys():
    """Returns what holds everything that moves in the scene that drops three steel balls into the grinding vial at each of its four key poses, the camera where it stands at each."""
    return shot_keys(balls_tracks(), BALLS_KEYS)


def balls_drawing():
    """Returns the rig of the scene that drops three steel balls into the grinding vial, everything that moves in the group of its motion."""
    return live("scene", style.balls_stage(live))


def balls_proof():
    """Returns the animated dropping of three steel balls into the grinding vial."""
    return document(BALLS_LOOP, balls_tracks(), balls_drawing(), camera_strokes())


def proofs():
    """Returns every proof as (file name, document)."""
    box = cold_drawing(style.box(style.pellets()), BOX_FLURRY)
    return [
        ("cut-motion.svg", cut_proof("leaf", "scissors")),
        ("leaf-scalpel-cut-motion.svg", cut_proof("leaf", "scalpel")),
        ("flower-cut-motion.svg", cut_proof("flower", "scalpel")),
        ("root-cut-motion.svg", cut_proof("root", "scalpel")),
        ("root-scissors-cut-motion.svg", cut_proof("root", "scissors")),
        ("fruit-scissors-cut-motion.svg", cut_proof("fruit", "scissors")),
        ("fruit-scalpel-cut-motion.svg", cut_proof("fruit", "scalpel")),
        ("bark-cut-motion.svg", cut_proof("bark", "gouge")),
        ("cold-box-motion.svg", document(COLD_LOOP, cold_tracks(BOX_FLURRY), box, cold_starts(BOX_FLURRY))),
        ("sample-photo-motion.svg", photo_proof()),
        ("ecosystem-photo-motion.svg", habitat_proof()),
        ("labelled-sample-photo-motion.svg", labelled_photo_proof()),
        ("label-photo-motion.svg", label_proof()),
        *((f"detail-photo-{name}-motion.svg", detail_proof(name)) for name in style.DETAILS),
        ("leaf-wrap-motion.svg", wrap_proof()),
        ("tube-scan-motion.svg", tube_proof()),
        ("box-preserve-motion.svg", box_proof()),
        ("box-freeze-motion.svg", freeze_proof()),
        ("box-retrieve-motion.svg", retrieve_proof()),
        ("tube-retrieve-motion.svg", unbox_proof()),
        ("blade-clean-motion.svg", clean_proof()),
        ("tube-dry-motion.svg", dry_proof()),
        ("tube-dried-motion.svg", dried_proof()),
        ("packet-weigh-motion.svg", weigh_proof()),
        ("fraction-weigh-motion.svg", fraction_proof()),
        ("balls-drop-motion.svg", balls_proof()),
    ]


if __name__ == "__main__":
    target = Path(sys.argv[1])
    for name, content in proofs():
        (target / name).write_text(content)
        print(target / name)
