"""Forms of the recording for gaussian splatting, built from the classes and the constants of the style sheet. Each plant stands with its foot at the origin."""

import csv
import math
import re
from pathlib import Path

import style_sheet as style
from style_sheet import number, point

FERN_FROND = ((6, 2), (6, -26), (12, -54), (34, -64))
FERN_PAIRS = 7
FERN_LEAF = (20, 4.4)
FERN_FIRST = 0.86
FIDDLE = (-17, 25, 10.5)
HORSETAIL_BARREN = (10, 66, 14)
HORSETAIL_FERTILE = (-18, 44, 11)
HORSETAIL_WIDTHS = (6.4, 7.4)
HORSETAIL_REACH = 18
COLLAR = 1.0
SCALE_GAP = 1.7
CONE = (4.83, 9.2)
CLEARANCE = 4
DIRECTIONS = 12
DIRECTIONS_RADIUS = 17
DIRECTIONS_PLATE = 25
DIRECTION = 3.6
RECORDING = 6
CLOUD_AXIS = 120
CLOUD_STEM = (3.5, 95, 188)
CLOUD_STEP = 2.399
SPLAT = (6.2, 3.6)
SHEAF = 3
SPLATS = Path(__file__).parent / "plant-cloud.csv"

SHAPE = re.compile(r'<(path|circle|ellipse) class="(\w+)" ([^>]*)/>')


def along(samples, share):
    """Returns the place a share of the way along sampled points, and the heading there in radians."""
    reached = share * (len(samples) - 1)
    index = min(int(reached), len(samples) - 2)
    start, end = samples[index : index + 2]
    rest = reached - index
    return start[0] + (end[0] - start[0]) * rest, start[1] + (end[1] - start[1]) * rest, math.atan2(end[1] - start[1], end[0] - start[0])


def leaflet(base, heading, length, width):
    """Returns a small leaf that grows from a place in a heading in radians."""
    return style.leaf(base, (base[0] + length * math.cos(heading), base[1] + length * math.sin(heading)), width, "ink", midrib=None)


def fern():
    """Returns a fern, one open frond of leaflets in pairs that shorten towards its tip, and one still rolled up."""
    samples = style.cubic(*FERN_FROND, 80)
    drawing = style.swept(FERN_FROND, 3.6, 2.4, "ink")
    reach, width = FERN_LEAF
    for pair in range(FERN_PAIRS):
        share = pair / (FERN_PAIRS - 1)
        across, down, heading = along(samples, 0.24 + 0.62 * share**0.93)
        length = reach * (1 - 0.7 * share**1.1) * (1 if pair else FERN_FIRST)
        for side in (-1, 1):
            drawing += leaflet((across, down), heading + side * math.radians(66 - 10 * share), length, width * (0.6 + 0.4 * length / reach))
    across, down, heading = along(samples, 1)
    return drawing + leaflet((across - 4 * math.cos(heading), down - 4 * math.sin(heading)), heading, 11, 3.4) + fiddlehead()


def fiddlehead():
    """Returns a young frond rolled in a spiral of less than two turns."""
    across, height, radius = FIDDLE
    stalk = [(across - 2 * math.sin(step / 20 * math.pi), 2 - (height + 2) * step / 10) for step in range(11)]
    centre = (stalk[-1][0] - radius, stalk[-1][1])
    spiral = []
    for step in range(1, 61):
        turn, left = step / 60 * math.pi * 3.5, radius * (1 - 0.8 * step / 60)
        spiral.append((centre[0] + left * math.cos(turn), centre[1] - left * math.sin(turn)))
    tip = spiral[-1]
    return style.ribbon(stalk + spiral, 3.6, 2.4, "ink") + f'<circle class="ink" cx="{number(tip[0])}" cy="{number(tip[1])}" r="1.9"/>'


def jointed_stem(foot, height, joints, width):
    """Returns a stem of short segments with the joints it bears branches at. A toothed white line parts each segment from the next."""
    levels = [-2] + [height * (joint + 1) / (joints + 1) for joint in range(joints)] + [height]

    def half(level):
        return width * (1 - 0.22 * max(level, 0) / height) / 2

    drawing, teeth = "", []
    for index, (low, high) in enumerate(zip(levels, levels[1:])):
        narrow = half(low) - (0.35 if index else 0)
        wide = half(high) + (0.7 if index < joints else 0)
        drawing += f'<path class="ink" d="M{point((foot - narrow, 0.05 - low))}L{point((foot - wide, -high))}L{point((foot + wide, -high))}L{point((foot + narrow, 0.05 - low))}Z"/>'
        if index < joints:
            reach = wide + 0.8
            collar = ((-reach, -1), (-reach / 2, 0.7), (0, -0.9), (reach / 2, 0.7), (reach, -1))
            teeth.append("M" + "L".join(point((foot + across, down - high)) for across, down in collar))
    return drawing, f'<path class="limb-halo" stroke-width="{COLLAR}" d="{"".join(teeth)}"/>', levels[1:-1]


def horsetail():
    """Returns a horsetail, a barren stem with thin branches at every other joint beside a fertile one that ends in its cone."""
    foot, height, joints = HORSETAIL_BARREN
    width = HORSETAIL_WIDTHS[0]
    stem, collars, levels = jointed_stem(foot, height, joints, width)
    branches = ""
    for index, level in list(enumerate(levels))[::2]:
        share = index / (joints - 1)
        length = HORSETAIL_REACH * (1 - 0.5 * max(0, share - 0.35) / 0.65 if index else 0.82)
        down, rise = height / (joints + 1) * 0.45 - level, math.radians(18 + 18 * share)
        for side in (-1, 1):
            bends = tuple((foot + side * length * reach * math.cos(rise * bend), down - length * reach * math.sin(rise * bend)) for reach, bend in ((0.4, 0.5), (0.75, 0.8), (1, 1)))
            branches += style.swept(((foot + side * width * 0.3, down), *bends), 2.5, 1.3, "ink")
    tip = style.leaf((foot, 2 - height), (foot, -height - 8), 3.4, "ink", midrib=None)
    return stem + collars + branches + tip + fertile_stem()


def fertile_stem():
    """Returns the fertile stem of the horsetail, its cone parted into scales by white bows."""
    foot, height, joints = HORSETAIL_FERTILE
    stem, collars, _ = jointed_stem(foot, height, joints, HORSETAIL_WIDTHS[1])
    across, upright = CONE
    middle = -height - upright - 1
    neck = f'<path class="ink" d="M{point((foot - 1.5, 1 - height))}L{point((foot - 1.5, -3 - height))}L{point((foot + 1.5, -3 - height))}L{point((foot + 1.5, 1 - height))}Z"/>'
    bows = "".join(
        f'<path class="limb-halo" stroke-width="{SCALE_GAP}" d="M{point((foot - across - 1, middle + row * upright * 0.55))}Q{point((foot, middle + row * upright * 0.55 + 2.6))} {point((foot + across + 1, middle + row * upright * 0.55))}"/>'
        for row in (-1, 0, 1)
    )
    return stem + collars + neck + f'<ellipse class="ink" cx="{foot}" cy="{number(middle)}" rx="{across}" ry="{upright}"/>' + bows


def grasses():
    """Returns the tall grasses of the habitat, two in seed, about the middle of their foot."""
    middle, blades = style.HABITAT_TALL
    drawing = style.tuft(middle, blades) + "".join(style.ear(*told) for told in style.HABITAT_EARS)
    return style.group(drawing, f"translate({-middle} -150)")


def winding(outline):
    """Returns whether an outline of absolute line and curve commands runs clockwise, read off its corners."""
    values = [float(found) for found in re.findall(r"-?\d+(?:\.\d+)?", outline)]
    corners = list(zip(values[::2], values[1::2]))
    return sum(start[0] * end[1] - end[0] * start[1] for start, end in zip(corners, corners[1:] + corners[:1])) > 0


def joined(drawing):
    """Returns a drawing with the ink outlines that follow one another drawn as one shape for each way they run, so that a plant of many leaves is few shapes."""

    def run(found):
        outlines = re.findall(r' d="([^"]*)"', found[0])
        return "".join(f'<path class="ink" d="{"".join(kept)}"/>' for way in (True, False) if (kept := [outline for outline in outlines if winding(outline) == way]))

    return re.sub(r'(?:<path class="ink" d="[^"]*"/>)+', run, drawing)


def clear(drawing, room=CLEARANCE):
    """Returns the paper edge that parts a drawing from what stands behind it, drawn under the whole of it."""
    return SHAPE.sub(lambda shape: f'<{shape[1]} class="limb-halo" stroke-width="{room}" {shape[3]}/>' if shape[2] == "ink" else "", drawing)


def cleared(drawing):
    """Returns a drawing over the paper edge that parts it from what stands behind it."""
    shapes = joined(drawing)
    return clear(shapes) + shapes


def outlined_bracket():
    """Returns the top left bracket of a viewfinder over a paper edge, its corner at the origin."""
    return style.bracket().replace("shell", "shell-halo") + style.bracket()


def direction_places():
    """Returns the places of the marks of the filmed directions about the mark of the recording, clockwise from the top."""
    turns = (math.tau * index / DIRECTIONS for index in range(DIRECTIONS))
    return [(DIRECTIONS_RADIUS * math.sin(turn), -DIRECTIONS_RADIUS * math.cos(turn)) for turn in turns]


def direction_plate():
    """Returns the paper the directions stand on with the red mark of a recording in its middle."""
    return f'<circle class="hole" cx="0" cy="0" r="{DIRECTIONS_PLATE}"/><circle class="record" cx="0" cy="0" r="{RECORDING}"/>'


def direction(place):
    """Returns the mark of one direction."""
    return f'<circle class="ink" cx="{number(place[0])}" cy="{number(place[1])}" r="{DIRECTION}"/>'


def splats():
    """Returns the ellipses of the plant in sheaves that turn as one, each as its drawing, its middle, and how far to the right of the upright axis it stands after a quarter of a turn. The leaves lie in the plane of the drawing, the stem and the flower are round about the axis, and a sheaf holds what stands in one cell of the ground about it."""
    sheaves = {}
    with SPLATS.open() as rows:
        for index, row in enumerate(csv.DictReader(rows)):
            across, down, size = (float(row[name]) for name in ("across", "down", "size"))
            offset, near = across - CLOUD_AXIS, 0.0
            reach, top, bottom = CLOUD_STEM
            if abs(offset) <= reach or not top < down < bottom:
                turn = index * CLOUD_STEP
                offset, near = abs(offset) * math.cos(turn), abs(offset) * math.sin(turn)
            middle = (CLOUD_AXIS + offset, down)
            drawing = f'<ellipse class="{row["tone"]}-splat" cx="{number(middle[0])}" cy="{number(down)}" rx="{number(SPLAT[0] * size)}" ry="{number(SPLAT[1] * size)}" transform="rotate({row["turn"]} {point(middle)})"/>'
            sheaves.setdefault((round(offset / SHEAF), round(near / SHEAF), index % 2), []).append((drawing, offset, near, down))
    found = []
    for held in sheaves.values():
        offset, near, down = (sum(splat[place] for splat in held) / len(held) for place in (1, 2, 3))
        found.append(("".join(splat[0] for splat in held), (CLOUD_AXIS + offset, down), -near))
    return found
