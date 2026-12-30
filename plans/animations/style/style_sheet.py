"""Draws the ink silhouette style sheet for the collection animations."""

import hashlib
import math
import itertools
import re
import sys
import tomllib
import xml.etree.ElementTree as ElementTree
from dataclasses import dataclass
from html import escape
from pathlib import Path

TILE = 240
STROKE = 8
LIGHT = 4
CUT = 2.5
GRAIN_EDGE = 1.6
BALL_EDGE = 2
SPLAT_EDGE = 0.9
ROUND = "stroke-linecap:round;stroke-linejoin:round"
USED_SCALES = set()

THEME = Path(__file__).resolve().parents[3] / "style" / "theme.css"
TOKENS = {
    "ink": "text", "paper": "surface", "sample": "role-produced", "accent": "accent", "second": "second", "third": "third",
    "bloom": "bloom", "berry": "berry", "bark": "bark", "record": "record", "note": "muted", "rule": "border",
}
PENDING_TOKENS = {
    "bloom": ((0.80, 0.17, 88), (0.87, 0.17, 95)),
    "berry": ((0.45, 0.21, 2), (0.74, 0.17, 358)),
    "bark": ((0.58, 0.11, 62), (0.72, 0.11, 68)),
    "second": ((0.50, 0.22, 293), (0.60, 0.22, 293)),
    "third": ((0.48, 0.09, 215), (0.58, 0.09, 215)),
}
ACCENTS = ("sample", "accent", "second", "third", "bloom", "berry", "bark", "record")
GRINDING_VIAL_TONE = "second"
EXTRACT_VIAL_TONE = "third"
FINE = 1.5
CAPTIONS = {"light": "Light scheme", "dark": "Dark scheme, tones swapped by the app theme"}


def srgb(lightness, chroma, hue):
    """Returns the hexadecimal sRGB colour of an OKLCH colour, clipped to the gamut."""
    green_red, blue_yellow = chroma * math.cos(math.radians(hue)), chroma * math.sin(math.radians(hue))
    long = (lightness + 0.3963377774 * green_red + 0.2158037573 * blue_yellow) ** 3
    medium = (lightness - 0.1055613458 * green_red - 0.0638541728 * blue_yellow) ** 3
    short = (lightness - 0.0894841775 * green_red - 1.2914855480 * blue_yellow) ** 3
    linear = (
        4.0767416621 * long - 3.3077115913 * medium + 0.2309699292 * short,
        -1.2684380046 * long + 2.6097574011 * medium - 0.3413193965 * short,
        -0.0041960863 * long - 0.7034186147 * medium + 1.7076147010 * short,
    )
    encoded = (1.055 * value ** (1 / 2.4) - 0.055 if value > 0.0031308 else 12.92 * max(value, 0) for value in linear)
    return "#" + "".join(f"{round(min(value, 1) * 255):02X}" for value in encoded)


def palettes():
    """Returns the light and the dark palette, read from the colour tokens of the app theme, a pending token standing in where the theme has none."""
    found = {}
    for name, lightness, chroma, hue in re.findall(r"--color-([a-z0-9-]+):\s*oklch\(([\d.]+)%\s+([\d.]+)\s+([\d.]+)\)", THEME.read_text()):
        found.setdefault(name, []).append(srgb(float(lightness) / 100, float(chroma), float(hue)))
    for name, schemes in PENDING_TOKENS.items():
        found.setdefault(name, [srgb(*scheme) for scheme in schemes])
    return {
        scheme: {role: found[token][index] for role, token in TOKENS.items()} | {"caption": caption}
        for index, (scheme, caption) in enumerate(CAPTIONS.items())
    }


PALETTES = palettes()


def stroked(palette):
    """Returns every stroked class as its declarations and its width."""
    ink, paper = palette["ink"], palette["paper"]
    halo = f"stroke:{paper};stroke-linejoin:round;paint-order:stroke fill"
    classes = {
        "mass": (f"fill:{ink};{halo}", 2 * CUT),
        "grain": (f"fill:{ink};{halo}", GRAIN_EDGE),
        "ball": (f"fill:{ink};{halo}", BALL_EDGE),
        "shell": (f"fill:none;stroke:{ink};{ROUND}", STROKE),
        "shell-halo": (f"fill:none;stroke:{paper};{ROUND}", STROKE + 2 * CUT),
        "light": (f"fill:none;stroke:{ink};{ROUND}", LIGHT),
        "cut": (f"fill:none;stroke:{paper};{ROUND}", CUT),
        "fine": (f"fill:none;stroke:{paper};{ROUND}", FINE),
        "ink-splat": (f"fill:{ink};stroke:{paper}", SPLAT_EDGE),
        "sample-splat": (f"fill:{palette['sample']};stroke:{paper}", SPLAT_EDGE),
    }
    for accent in ACCENTS:
        classes[f"{accent}-mass"] = (f"fill:{palette[accent]};{halo}", 2 * CUT)
        classes[f"{accent}-shell"] = (f"fill:none;stroke:{palette[accent]};{ROUND}", STROKE)
        classes[f"{accent}-light"] = (f"fill:none;stroke:{palette[accent]};{ROUND}", LIGHT)
    return classes


def stylesheet(palette):
    """Returns the rules of a palette, with the stroke widths of every scale drawn so far."""
    rules = (
        f".ink{{fill:{palette['ink']}}}"
        + "".join(f".{accent}{{fill:{palette[accent]}}}" for accent in ACCENTS)
        + f".hole{{fill:{palette['paper']}}}"
        f".limb{{fill:none;stroke:{palette['ink']};{ROUND}}}"
        f".limb-halo{{fill:none;stroke:{palette['paper']};{ROUND}}}"
        f".note{{fill:{palette['note']};font-family:Helvetica,Arial,sans-serif;font-size:11px}}"
        f".title{{fill:{palette['note']};font-family:Helvetica,Arial,sans-serif;font-size:15px;font-weight:bold}}"
        f".rule{{stroke:{palette['rule']};stroke-width:1}}"
    )
    for name, (declarations, width) in stroked(palette).items():
        rules += f".{name}{{{declarations};stroke-width:{number(width)}}}"
        for factor in sorted(USED_SCALES):
            rules += f".{scale_class(factor)} .{name}{{stroke-width:{number(width / factor)}}}"
    return rules


def number(value):
    return f"{value:.2f}".rstrip("0").rstrip(".")


def point(pair):
    return f"{number(pair[0])} {number(pair[1])}"


def group(content, transform=None):
    attribute = f' transform="{transform}"' if transform else ""
    return f"<g{attribute}>{content}</g>"


def scale_class(factor):
    return f"k{round(factor * 1000)}"


def scaled(content, factor, corner=(0, 0)):
    """Returns the content at another size with every stroke kept at its constant, never nested."""
    factor = round(factor, 3)
    USED_SCALES.add(factor)
    return f'<g class="{scale_class(factor)}" transform="translate({point(corner)}) scale({factor})">{content}</g>'


def resized(outline, factor):
    """Returns a path of absolute line and curve commands at another size."""
    return re.sub(r"-?\d+(?:\.\d+)?", lambda found: number(float(found.group()) * factor), outline)


def corners(outline):
    """Returns the points that a path of absolute line and curve commands runs through or bends towards, which enclose it."""
    values = [float(found) for found in re.findall(r"-?\d+(?:\.\d+)?", outline)]
    return list(zip(values[0::2], values[1::2]))


def haloed(tone):
    """Returns the class of a mass of this tone that sits in front of another."""
    return "mass" if tone == "ink" else f"{tone}-mass"


def outlined(tone):
    """Returns the class of a see-through shell of this tone."""
    return "shell" if tone == "ink" else f"{tone}-shell"


def lined(tone):
    """Returns the class of a light line of this tone."""
    return "light" if tone == "ink" else f"{tone}-light"


def natural(tone, colour):
    """Returns the colour of its own that a plant part shows as a subject, the given tone otherwise."""
    return colour if tone == "sample" else tone


def cubic(start, first, second, end, steps=12):
    """Returns points sampled along a cubic curve."""
    samples = []
    for index in range(steps + 1):
        share = index / steps
        rest = 1 - share
        weights = (rest**3, 3 * rest * rest * share, 3 * rest * share * share, share**3)
        samples.append(tuple(sum(weight * corner[axis] for weight, corner in zip(weights, (start, first, second, end))) for axis in (0, 1)))
    return samples


def split(curve, share):
    """Returns the two cubic curves on either side of a share of the curve."""
    def between(first, second):
        return tuple(before + (after - before) * share for before, after in zip(first, second))

    start, first, second, end = curve
    outer = (between(start, first), between(first, second), between(second, end))
    inner = (between(outer[0], outer[1]), between(outer[1], outer[2]))
    middle = between(*inner)
    return (start, outer[0], inner[0], middle), (middle, inner[1], outer[2], end)


CORNER = 4
SMOOTH = 20.0
POINTED = 110.0
THIN = ("light", "cut", "fine", "limb", "limb-halo", "rule")
SEGMENT_SIZES = {"M": 2, "L": 2, "H": 1, "V": 1, "Q": 4, "C": 6, "A": 7, "Z": 0}


def segments(outline):
    """Returns the subpaths of a path of absolute commands, each as its segments and whether it closes. A segment is its kind, its control points from where it starts, and for an arc its radii, its turn and its two flags."""
    tokens = re.findall(r"[MLHVQCAZ]|-?\d*\.?\d+(?:e-?\d+)?", outline)
    subpaths, current, place, start, index, command = [], [], (0.0, 0.0), (0.0, 0.0), 0, None
    while index < len(tokens):
        if tokens[index] in SEGMENT_SIZES:
            command = tokens[index]
            index += 1
        values = [float(token) for token in tokens[index : index + SEGMENT_SIZES[command]]]
        index += SEGMENT_SIZES[command]
        if command == "M":
            if current:
                subpaths.append((current, False))
            current, place, start, command = [], (values[0], values[1]), (values[0], values[1]), "L"
        elif command == "Z":
            if math.dist(place, start) > 1e-6:
                current.append(("L", [place, start], None))
            subpaths.append((current, True))
            current, place = [], start
        else:
            if command == "H":
                ends = [(values[0], place[1])]
            elif command == "V":
                ends = [(place[0], values[0])]
            elif command == "A":
                ends = [(values[5], values[6])]
            else:
                ends = list(zip(values[0::2], values[1::2]))
            current.append(("L" if command in "HV" else command, [place, *ends], tuple(values[:5]) if command == "A" else None))
            place = ends[-1]
    if current:
        subpaths.append((current, False))
    return subpaths


def arc_centre(segment):
    """Returns the centre of a round arc, or nothing for an arc that is not round."""
    _, (start, end), (across, upright, _, large, sweep) = segment
    if abs(across - upright) > 1e-6:
        return None
    half = ((start[0] - end[0]) / 2, (start[1] - end[1]) / 2)
    reach = half[0] ** 2 + half[1] ** 2
    lift = math.sqrt(max(across**2 - reach, 0.0) / reach) * (1 if large != sweep else -1)
    return (lift * half[1] + (start[0] + end[0]) / 2, -lift * half[0] + (start[1] + end[1]) / 2)


def arc_sweep(segment):
    """Returns the angles a round arc starts and ends at about its centre, the second after the first the way the arc runs."""
    centre, (start, end), sweep = arc_centre(segment), segment[1], segment[2][4]
    first, last = (math.atan2(place[1] - centre[1], place[0] - centre[0]) for place in (start, end))
    turn = (last - first) % math.tau if sweep else -((first - last) % math.tau)
    return first, first + turn


def bearings(segment):
    """Returns the directions a segment leaves its start and reaches its end along, or nothing where it is an arc that is not round or has no length."""
    kind, places, _ = segment
    if kind == "A":
        centre = arc_centre(segment)
        if centre is None:
            return None, None
        way = 1 if segment[2][4] else -1
        return tuple((-way * (place[1] - centre[1]), way * (place[0] - centre[0])) for place in places)
    distinct = [places[0]] + [place for before, place in zip(places, places[1:]) if math.dist(before, place) > 1e-6]
    if len(distinct) < 2:
        return None, None
    return (distinct[1][0] - distinct[0][0], distinct[1][1] - distinct[0][1]), (distinct[-1][0] - distinct[-2][0], distinct[-1][1] - distinct[-2][1])


def parted(places, share):
    """Returns the two parts of a curve of any degree cut at a share of its parameter."""
    left, right = [places[0]], [places[-1]]
    while len(places) > 1:
        places = [tuple(before + (after - before) * share for before, after in zip(first, second)) for first, second in zip(places, places[1:])]
        left.append(places[0])
        right.insert(0, places[-1])
    return left, right


def span(segment):
    """Returns the length of a segment, 0 for an arc that is not round."""
    kind, places, _ = segment
    if kind == "A":
        if arc_centre(segment) is None:
            return 0.0
        first, last = arc_sweep(segment)
        return abs(last - first) * segment[2][0]
    samples = [places[0], places[-1]] if kind == "L" else [parted(places, step / 24)[0][-1] for step in range(25)]
    return sum(math.dist(before, after) for before, after in zip(samples, samples[1:]))


def cropped(segment, from_start, from_end):
    """Returns a segment shortened by a length at its start and by another at its end."""
    kind, places, arc = segment
    whole = span(segment)
    if whole <= 0 or from_start + from_end <= 0:
        return segment
    first, last = from_start / whole, 1 - from_end / whole
    if kind == "A":
        centre, radius = arc_centre(segment), arc[0]
        opens, closes = arc_sweep(segment)
        angles = (opens + (closes - opens) * first, opens + (closes - opens) * last)
        ends = [(centre[0] + radius * math.cos(angle), centre[1] + radius * math.sin(angle)) for angle in angles]
        return kind, ends, (*arc[:3], float(abs(angles[1] - angles[0]) > math.pi), arc[4])
    kept = parted(places, last)[0]
    return kind, parted(kept, first / last if last > 0 else 0.0)[1], arc


def meeting(place, way, other, back, corner):
    """Returns where the line through a place along a direction meets the line through another along another, or the corner where the two lines run alongside or meet far from it."""
    cross = way[0] * back[1] - way[1] * back[0]
    if abs(cross) < 1e-9:
        return corner
    along = ((other[0] - place[0]) * back[1] - (other[1] - place[1]) * back[0]) / cross
    met = (place[0] + along * way[0], place[1] + along * way[1])
    return met if math.dist(met, corner) <= math.dist(place, corner) else corner


def rounded(outline, radius=CORNER, pointed=False):
    """Returns a path of absolute commands with every corner turned through a curve bent towards it, by F9. A corner is where the path turns at once by 20 degrees or more. The curve leaves each side the radius from a square corner, further from a sharper one, and at most half a side that two corners share or the whole of a side that one corner ends. A pointed thing keeps the corners sharper than 110 degrees, its points."""
    drawn = ""
    for subpath, closed in segments(outline):
        if not subpath:
            continue
        count = len(subpath)
        wanted = [0.0] * count
        for index in range(count if closed else count - 1):
            before, after = subpath[index], subpath[(index + 1) % count]
            reaches, leaves = bearings(before)[1], bearings(after)[0]
            if reaches is None or leaves is None:
                continue
            turn = abs(math.degrees(math.atan2(reaches[0] * leaves[1] - reaches[1] * leaves[0], reaches[0] * leaves[0] + reaches[1] * leaves[1])))
            if turn < SMOOTH or (pointed and turn > POINTED):
                continue
            wanted[index] = radius * min(3.0, math.tan(math.radians(min(turn, 179.0)) / 2))
        cuts = [0.0] * count
        for index, want in enumerate(wanted):
            following = (index + 1) % count
            before = span(subpath[index]) / (2 if wanted[index - 1] and (closed or index) else 1)
            after = span(subpath[following]) / (2 if wanted[following] else 1)
            cuts[index] = min(want, before, after)
        kept = [cropped(segment, cuts[index - 1] if closed or index else 0.0, cuts[index]) for index, segment in enumerate(subpath)]
        drawn += f"M{point(kept[0][1][0])}"
        for index, (kind, places, arc) in enumerate(kept):
            if span((kind, places, arc)) < 0.005:
                pass
            elif kind == "A":
                drawn += f"A{number(arc[0])} {number(arc[1])} {number(arc[2])} {int(arc[3])} {int(arc[4])} {point(places[-1])}"
            else:
                drawn += kind + " ".join(point(place) for place in places[1:])
            if cuts[index] > 0:
                following = kept[(index + 1) % count]
                reaches, leaves = bearings(kept[index])[1], bearings(following)[0]
                corner = subpath[index][1][-1]
                bend = meeting(places[-1], reaches, following[1][0], leaves, corner) if reaches and leaves else corner
                drawn += f"Q{point(bend)} {point(following[1][0])}"
        drawn += "Z" if closed else ""
    return drawn


def softened(markup, pointed=False):
    """Returns markup with the corners of its filled shapes and of its lines as wide as the stroke rounded, by F9. Such a line turns as far from its corner as leaves its inner side the radius of a shape. Thinner lines, clip paths, what a drawing only defines and a rectangle that a clip path cuts, the level of a liquid, are left as they are."""
    root = ElementTree.fromstring(f"<g>{markup}</g>")

    def turned(element, cut):
        if element.tag in ("clipPath", "defs", "mask"):
            return
        cut = cut or element.get("clip-path") is not None
        names = [name for name in (element.get("class") or "").split() if not re.fullmatch(r"k\d+", name)]
        wide = bool(names) and all(name == "shell-halo" or name.endswith("shell") for name in names)
        thin = element.get("fill") == "none" or (bool(names) and all(name in THIN for name in names))
        radius = STROKE / 2 + CORNER if wide else CORNER
        if element.tag == "path" and (wide or not thin):
            element.set("d", rounded(element.get("d"), radius, pointed))
        if element.tag == "rect" and (wide or not thin) and not cut and float(element.get("rx", 0)) == 0:
            across, upright = float(element.get("width")), float(element.get("height"))
            element.set("rx", number(min(radius, min(across, upright) / (3 if abs(across - upright) < 1e-6 else 2))))
        for child in element:
            turned(child, cut)

    turned(root, False)
    return "".join(ElementTree.tostring(child, encoding="unicode") for child in root)


def made(drawing=None, pointed=False):
    """Marks a function that draws a made thing, as one drawing or as the pieces that stand behind and in front of another thing, whose corners are rounded by F9. A pointed thing keeps its points."""

    def marked(function):
        def drawn(*arguments, **named):
            result = function(*arguments, **named)
            return tuple(softened(piece, pointed) for piece in result) if isinstance(result, tuple) else softened(result, pointed)

        drawn.__name__, drawn.__doc__ = function.__name__, function.__doc__
        return drawn

    return marked(drawing) if drawing else marked


def ribbon(samples, start_width, end_width, classes):
    """Returns a tapering solid drawn along the sampled points."""
    left, right = [], []
    for index, place in enumerate(samples):
        before, after = samples[max(index - 1, 0)], samples[min(index + 1, len(samples) - 1)]
        heading = (after[0] - before[0], after[1] - before[1])
        length = math.hypot(*heading)
        half = (start_width + (end_width - start_width) * index / (len(samples) - 1)) / 2
        across = (-heading[1] / length * half, heading[0] / length * half)
        left.append((place[0] + across[0], place[1] + across[1]))
        right.append((place[0] - across[0], place[1] - across[1]))
    outline = "M" + "L".join(point(place) for place in left + right[::-1]) + "Z"
    return f'<path class="{classes}" d="{outline}"/>'


# The curves each side of a solid drawn along a cubic curve is made of.
SWEEP_PIECES = 8


def swept(curve, start_width, end_width, classes):
    """Returns a tapering solid drawn along a cubic curve, each of its sides a run of curves that follow it."""
    def heading(start, *corners):
        along = next((corner[0] - start[0], corner[1] - start[1]) for corner in corners if corner != start)
        length = math.hypot(*along)
        return along[0] / length, along[1] / length

    def side(piece, sign, halves):
        start, first, second, end = piece
        leaves, back = heading(start, first, second, end), heading(end, second, first, start)
        arrives = (-back[0], -back[1])
        begun = (start[0] - sign * leaves[1] * halves[0], start[1] + sign * leaves[0] * halves[0])
        ended = (end[0] - sign * arrives[1] * halves[1], end[1] + sign * arrives[0] * halves[1])
        share = math.hypot(ended[0] - begun[0], ended[1] - begun[1]) / math.hypot(end[0] - start[0], end[1] - start[1])
        return begun, tuple(begun[axis] + (first[axis] - start[axis]) * share for axis in (0, 1)), tuple(ended[axis] + (second[axis] - end[axis]) * share for axis in (0, 1)), ended

    pieces, rest = [], curve
    for index in range(SWEEP_PIECES):
        piece, rest = split(rest, 1 / (SWEEP_PIECES - index))
        pieces.append((piece, tuple((start_width + (end_width - start_width) * (index + step) / SWEEP_PIECES) / 2 for step in (0, 1))))

    def run(sides):
        return point(sides[0][0]) + "".join(f"C{point(first)} {point(second)} {point(end)}" for _, first, second, end in sides)

    left = [side(piece, 1, halves) for piece, halves in pieces]
    right = [side(piece, -1, halves)[::-1] for piece, halves in pieces[::-1]]
    return f'<path class="{classes}" d="M{run(left)}L{run(right)}Z"/>'


# The bends of the outline of a leaf on each side of its midrib, each as its share of the way from the base to the tip and its share of the width.
LEAF_BENDS = ((0.18, 1.0), (0.68, 0.8))


def leaf(base, tip, width, classes, veins=False, midrib="cut"):
    """Returns an ovate leaf mass with its midrib as a cut, as a shorter fine cut on a small leaf, or with none."""
    span = (tip[0] - base[0], tip[1] - base[1])
    length = math.hypot(*span)
    along = (span[0] / length, span[1] / length)
    across = (-along[1], along[0])

    def at(forward, sideways):
        return (
            base[0] + along[0] * forward * length + across[0] * sideways * width,
            base[1] + along[1] * forward * length + across[1] * sideways * width,
        )

    outline = (
        f"M{point(base)}"
        f"C{point(at(*LEAF_BENDS[0]))} {point(at(*LEAF_BENDS[1]))} {point(tip)}"
        f"C{point(at(LEAF_BENDS[1][0], -LEAF_BENDS[1][1]))} {point(at(LEAF_BENDS[0][0], -LEAF_BENDS[0][1]))} {point(base)}Z"
    )
    reach = {"cut": (0.14, 0.8), "fine": (0.24, 0.62)}.get(midrib)
    cuts = f'<path class="{midrib}" d="M{point(at(reach[0], 0))}L{point(at(reach[1], 0))}"/>' if reach else ""
    if veins:
        for start, side in ((0.3, 1), (0.42, -1), (0.52, 1), (0.62, -1)):
            cuts += f'<path class="cut" d="M{point(at(start, 0))}L{point(at(start + 0.14, 0.42 * side))}"/>'
    return f'<path class="{classes}" d="{outline}"/>{cuts}'


def limb(path, width):
    return (
        f'<path class="limb-halo" stroke-width="{width + 2 * CUT}" d="{path}"/>'
        f'<path class="limb" stroke-width="{width}" d="{path}"/>'
    )


def heading(start, end):
    """Returns the direction from one place to another in degrees, 0 pointing right."""
    return math.degrees(math.atan2(end[1] - start[1], end[0] - start[0]))


def crossing(curve, level):
    """Returns the share of a rising curve at which it reaches a height."""
    low, high = 0.0, 1.0
    for _ in range(30):
        middle = (low + high) / 2
        if split(curve, middle)[0][3][1] > level:
            low = middle
        else:
            high = middle
    return (low + high) / 2


def band(left, right):
    """Returns the solid between two curves that run the same way."""
    there = f"C{point(left[1])} {point(left[2])} {point(left[3])}"
    back = f"C{point(right[2])} {point(right[1])} {point(right[0])}"
    return f"M{point(left[0])}{there}L{point(right[3])}{back}Z"


LEAF_BASE, LEAF_TIP, LEAF_WIDTH = (154, 147), (204, 176), 16
STALK = ((121, 152), (132, 145), (144, 144), (157, 148))
STALK_KEPT, STALK_TAKEN = split(STALK, 0.65)
STALK_WIDTHS = (6, 4.4, 3.5)
FLOWER = (120, 76)
FLOWER_CUT = 116
STEM_SIDES = (((115.5, 202), (111.5, 168), (122, 132), (117.5, 90)), ((124.5, 202), (120.5, 168), (127, 132), (122.5, 90)))
STEM_TAKEN = band(*(split(side, crossing(side, FLOWER_CUT))[1] for side in STEM_SIDES))
ROOT = ((122, 204), (138, 205), (154, 216), (168, 240))
ROOT_TAKEN = split(ROOT, 0.28)[1]
ROOT_WIDTHS = (7.5, 6.3, 3.5)
FRUIT_STALK = ((121, 152), (130, 114), (158, 100), (175, 130))
FRUIT_STALK_KEPT, FRUIT_STALK_TAKEN = split(FRUIT_STALK, 0.72)
FRUIT_STALK_STUMP = split(FRUIT_STALK, 0.75)[0]
FRUIT_STALK_WIDTHS = (6, 3.8, 3.2)
RACHIS = ((175, 130), (182, 142), (184, 158), (180, 186))
BERRIES = ((0.14, 1, 6.2), (0.32, -1, 6.8), (0.5, 1, 6.6), (0.68, -1, 6.2), (0.85, 1, 5.8), (1.0, 0, 5.4))
PEDICEL = 5
# A stump runs a little past its cut, under the part, so no seam shows between the two.
STALK_STUMP = split(STALK, 0.69)[0]
STEM_STUMP = band(*(split(side, crossing(side, FLOWER_CUT - 1.5))[0] for side in STEM_SIDES))
# Where the middle of the stem ends under the flower.
STEM_TOP = tuple(sum(split(side, crossing(side, FLOWER_CUT - 1.5))[0][3][axis] for side in STEM_SIDES) / 2 for axis in (0, 1))
ROOTS = (
    (split(ROOT, 0.32)[0], ROOT_WIDTHS[0], ROOT_WIDTHS[1]),
    (((120, 200), (122, 214), (116, 230), (119, 248)), 9, 4),
    (((118, 203), (102, 204), (88, 214), (74, 236)), 7.5, 3.5),
    (((118, 218), (108, 224), (102, 234), (100, 247)), 5.5, 3.5),
    (((121, 222), (129, 229), (134, 238), (135, 248)), 5.5, 3.5),
)
PLANT_FOOT = (120, 204)
CROWN = 5
HANGING = ("root",)
TREE_FLANK = 133
BARK_ENDS = (134, 168)
BARK_DEPTH = 8
SCAR_INSET = 1.2
TREE_CROWN = ((115, 72, 26), (92, 84, 19), (135, 72, 17), (98, 63, 17), (130, 62, 16), (79, 93, 12), (110, 92, 15))
TREE_BOUGH = ((113, 136), (106, 122), (97, 112), (87, 101))
TREE_MOUND = "M92 210C101 195 139 195 148 210Z"
TREE_FOOT = (120.5, 206)
MOUND = ((80, 210), (90, 188), (150, 188), (160, 210))


def mound(tone="ink"):
    return f'<path class="{tone}" d="M{point(MOUND[0])}C{" ".join(point(corner) for corner in MOUND[1:])}Z"/>'


def mound_top(across):
    """Returns how high the top of the mound of the plant stands at a place across it."""
    samples = cubic(*MOUND, 96)
    return next(low + (high - low) * (across - left) / (right - left) for (left, low), (right, high) in zip(samples, samples[1:]) if left <= across <= right)


def leaf_piece(tone):
    """Returns the leaf and the stalk beyond the cut, placed where they grow."""
    stub = swept(STALK_TAKEN, STALK_WIDTHS[1], STALK_WIDTHS[2], tone)
    return leaf(LEAF_BASE, LEAF_TIP, LEAF_WIDTH, haloed(tone)) + stub


FLOWER_EYE = 4.2


def flower_discs():
    """Returns the discs of the head of the flower as their middles and their radii, the heart first, then the six petals."""
    discs = [(FLOWER, 10)]
    for index in range(6):
        angle = math.radians(60 * index + 30)
        discs.append(((FLOWER[0] + 12.5 * math.cos(angle), FLOWER[1] + 12.5 * math.sin(angle)), 8.5))
    return discs


def flower_piece(tone, part=None):
    """Returns the flower and the stem above the cut, placed where they grow, the head in its own colour. The halo of the head and the head go through `part` as `halo` and `head`, each a part a scene colours, when it is given."""
    part = part or unmoved
    head = natural(tone, "bloom")

    def drawn(classes):
        return "".join(f'<circle class="{classes}" cx="{number(place[0])}" cy="{number(place[1])}" r="{radius}"/>' for place, radius in flower_discs())

    stub = f'<path class="{tone}" d="{STEM_TAKEN}"/>'
    eye = f'<circle class="hole" cx="{FLOWER[0]}" cy="{FLOWER[1]}" r="{FLOWER_EYE}"/>'
    return part("halo", drawn(haloed(head))) + stub + part("head", drawn(head)) + eye


def fruit_piece(tone, part=None):
    """Returns the hanging cluster of berries and the stalk beyond the cut, placed where they grow, every berry on a pedicel and in its own colour. The berries go through `part` as `berries`, a part a scene colours, when it is given."""
    part = part or unmoved
    stub = swept(FRUIT_STALK_TAKEN, FRUIT_STALK_WIDTHS[1], FRUIT_STALK_WIDTHS[2], tone)
    rachis = swept(RACHIS, FRUIT_STALK_WIDTHS[2], 2.5, tone)
    berries = pedicels = ""
    for share, side, radius in BERRIES:
        before = split(RACHIS, share)[0]
        along = (before[3][0] - before[2][0], before[3][1] - before[2][1])
        length = math.hypot(*along)
        along = (along[0] / length, along[1] / length)
        hang = (-side * along[1] + 0.55 * along[0], side * along[0] + 0.55 * along[1])
        length = math.hypot(*hang)
        hang = (hang[0] / length, hang[1] / length)
        center = (before[3][0] + hang[0] * (PEDICEL + radius), before[3][1] + hang[1] * (PEDICEL + radius))
        eye = (center[0] + hang[0] * (radius - 2.6), center[1] + hang[1] * (radius - 2.6))
        berries += f'<circle class="{haloed(natural(tone, "berry"))}" cx="{number(center[0])}" cy="{number(center[1])}" r="{radius}"/>'
        berries += f'<circle class="hole" cx="{number(eye[0])}" cy="{number(eye[1])}" r="1.3"/>'
        pedicels += ribbon([before[3], (center[0] - hang[0] * (radius - 1), center[1] - hang[1] * (radius - 1))], 2.6, 2.5, tone)
    return stub + rachis + part("berries", berries) + pedicels


def root_piece(tone):
    """Returns one root beyond its cut with its rootlet, placed where they grow."""
    fork = split(ROOT_TAKEN, 0.45)[0][3]
    rootlet = (fork, (fork[0] - 1.5, fork[1] + 8), (fork[0] + 2.5, fork[1] + 16), (fork[0] + 0.5, fork[1] + 24))
    return swept(ROOT_TAKEN, ROOT_WIDTHS[1], ROOT_WIDTHS[2], tone) + swept(rootlet, 4.5, 3.2, tone)


def scoop(top, bottom, depth):
    """Returns the arc a gouge cuts into the flank of the tree between two heights, as path commands that run downwards."""
    return f"Q{number(TREE_FLANK - 2 * depth)} {number((top + bottom) / 2)} {TREE_FLANK} {number(bottom)}"


def bark_piece(tone, outlined=False):
    """Returns the strip of bark a gouge lifts, placed where it grows on the flank of the tree, in its own colour and set off from the wood by a halo as a subject. An ink strip carries the halo as well when it is `outlined`, for a scene that gives it its colour."""
    top, bottom = BARK_ENDS
    shade = natural(tone, "bark")
    return f'<path class="{haloed(shade) if outlined or shade != "ink" else shade}" d="M{TREE_FLANK} {top}{scoop(top, bottom, BARK_DEPTH)}Z"/>'


@dataclass(frozen=True)
class Part:
    """A part that a cut takes, with its cut, the point it turns about, its heading, whether it grows on the tree, the tools that take it, and the far end of a cut that runs along it."""

    piece: object
    cut: tuple
    center: tuple
    slope: float
    on_tree: bool = False
    tools: tuple = ("scissors", "scalpel")
    end: tuple = None


PARTS = {
    "leaf": Part(leaf_piece, STALK_TAKEN[0], (179, 161.5), heading(LEAF_BASE, LEAF_TIP)),
    "flower": Part(flower_piece, (FLOWER[0], FLOWER_CUT), FLOWER, -90),
    "fruit": Part(fruit_piece, FRUIT_STALK_TAKEN[0], (182, 160), heading(RACHIS[0], RACHIS[3])),
    "root": Part(root_piece, ROOT_TAKEN[0], split(ROOT_TAKEN, 0.5)[0][3], heading(ROOT_TAKEN[0], ROOT_TAKEN[3])),
    "bark": Part(bark_piece, (TREE_FLANK, BARK_ENDS[0]), (TREE_FLANK - 3, sum(BARK_ENDS) / 2), 90, True, ("gouge",), (TREE_FLANK, BARK_ENDS[1])),
}


def pieces(names, sample, missing, tone):
    """Returns the named parts still on the plant, the sample in its tone."""
    return "".join(PARTS[name].piece(tone if sample in (name, "whole") else "ink") for name in names if name not in missing)


# The left leaf of the plant, which no cut takes, as its base, its tip and its width.
LEFT_LEAF = ((119, 150), (60, 110), 17)


def plant_top(sample=None, missing=(), tone="sample", part=None):
    """Returns everything that leans on the foot of the plant with the round crown it turns in, one part or the whole of it as the sample, the right stalk arching and bearing the berries when they are the sample. The left leaf and the right stalk up to its cut go through `part` as `left` and `stalk`, each a part that moves on its own, when it is given."""
    part = part or unmoved
    body = tone if sample == "whole" else "ink"
    stem = f'<path class="{body}" d="{STEM_STUMP}"/>'
    left = part("left", leaf(*LEFT_LEAF, body))
    borne = "fruit" if sample == "fruit" else "leaf"
    stalk, widths = (FRUIT_STALK_STUMP, FRUIT_STALK_WIDTHS) if borne == "fruit" else (STALK_STUMP, STALK_WIDTHS)
    stump = part("stalk", swept(stalk, widths[0], widths[1], body))
    crown = f'<circle class="{body}" cx="{PLANT_FOOT[0]}" cy="{PLANT_FOOT[1]}" r="{CROWN}"/>'
    return stem + crown + left + stump + pieces((borne, "flower"), sample, missing, tone)


def roots(sample=None, missing=(), tone="sample"):
    """Returns the roots of the lifted plant, which hang from its foot and never lean with the stem."""
    body = tone if sample == "whole" else "ink"
    kept = "".join(swept(curve, start, end, body) for curve, start, end in ROOTS)
    return kept + pieces(HANGING, sample, missing, tone)


def plant(sample=None, missing=(), lean=0, tone="sample", lifted=False):
    """Returns the plant in the ground or lifted with its roots, the missing parts cut away."""
    below = roots(sample, missing, tone) if lifted else mound(tone if sample == "whole" else "ink")
    return below + group(plant_top(sample, missing, tone), f"rotate({lean} {point(PLANT_FOOT)})" if lean else None)


def trunk(tone="ink"):
    """Returns the trunk with the scar a lifted strip leaves, a little smaller than the strip so no seam shows under it."""
    top, bottom = BARK_ENDS[0] + SCAR_INSET, BARK_ENDS[1] - SCAR_INSET
    scar = f"L{TREE_FLANK} {number(top)}{scoop(top, bottom, BARK_DEPTH - SCAR_INSET)}"
    return f'<path class="{tone}" d="M99 206C104.5 198 108 188 108 172L112 84L{TREE_FLANK} 84{scar}L{TREE_FLANK} 174C{TREE_FLANK} 190 135.5 199 142 206Z"/>'


def tree_mound(tone="ink"):
    return f'<path class="{tone}" d="{TREE_MOUND}"/>'


def tree_stem(sample=None, missing=(), tone="sample"):
    """Returns the trunk of the tree with its strip of bark, the strip or the whole of it as the sample, the missing strip cut away."""
    return trunk(tone if sample == "whole" else "ink") + pieces(("bark",), sample, missing, tone)


def tree_boughs(tone="ink"):
    """Returns what of the tree the wind moves, its bough and its crown."""
    crown = "".join(f'<circle class="{tone}" cx="{left}" cy="{top}" r="{radius}"/>' for left, top, radius in TREE_CROWN)
    return swept(TREE_BOUGH, 8, 6, tone) + crown


def tree_top(sample=None, missing=(), tone="sample"):
    """Returns everything of the tree that leans on its foot, its strip of bark or the whole of it as the sample, the missing strip cut away."""
    return tree_stem(sample, missing, tone) + tree_boughs(tone if sample == "whole" else "ink")


def tree(sample=None, missing=(), tone="sample"):
    """Returns the tree in its mound, its strip of bark or the whole of it as the sample, the missing strip cut away."""
    return tree_mound(tone if sample == "whole" else "ink") + tree_top(sample, missing, tone)


def bearer(part, missing=(), lean=0, lifted=False):
    """Returns the living thing a part is cut from with that part as the sample, the tree for a part that grows on it and the plant otherwise."""
    return tree(part, missing) if PARTS[part].on_tree else plant(part, missing, lean, lifted=lifted)


SAPLING_STEM = ((0, 2), (-2, -14), (3, -30), (0, -48))
SAPLING_LEAVES = (((0, -46), (-30, -66), 10), ((0, -47), (27, -72), 10), ((0, -22), (-22, -27), 6.5), ((0, -20), (21, -29), 6.5))
SAPLING_ROOTS = (
    (((0, 0), (2, 12), (-3, 24), (1, 38)), 5, 2.5),
    (((0, 8), (8, 12), (14, 18), (16, 28)), 3.5, 2.2),
    (((0, 14), (-7, 18), (-12, 24), (-13, 32)), 3.5, 2.2),
)
SAPLING_MOUND = '<path class="ink" d="M-30 5C-22 -10 22 -10 30 5Z"/>'


def sapling(tone="sample", lifted=False):
    """Returns a plant too small to cut, drawn about its foot, in the ground or lifted with its roots."""
    shoot = swept(SAPLING_STEM, 5, 3.5, tone) + "".join(leaf(base, tip, width, tone, midrib="fine" if width > 8 else None) for base, tip, width in SAPLING_LEAVES)
    if not lifted:
        return shoot + SAPLING_MOUND
    return "".join(swept(curve, start, end, tone) for curve, start, end in SAPLING_ROOTS) + shoot


def loose(part, center, turn, tone="sample"):
    """Returns a cut part turned about its own centre, 0 pointing right."""
    taken = PARTS[part]
    home = f"rotate({number(turn - taken.slope)}) translate({number(-taken.center[0])} {number(-taken.center[1])})"
    return group(taken.piece(tone), f"translate({point(center)}) {home}")


SCISSOR_HALF = resized("M-80 2C-60 -4 -34 -8.5 -10 -8.5C0 -8.5 8 -6.5 16 -2L34 9L28 17L8 6.5C4 5 0 4.5 -6 4.5L-80 4Z", 0.8)
SCISSOR_PIVOT = '<circle class="hole" cx="0" cy="0" r="2.2"/>'


@made(pointed=True)
def scissor_half():
    """Returns one blade with its finger ring, pointing left with the pivot at the origin."""
    ring = 'cx="34.4" cy="16" rx="12.8" ry="9.2" transform="rotate(31 34.4 16)"'
    return f'<ellipse class="shell-halo" {ring}/><path class="mass" d="{SCISSOR_HALF}"/><ellipse class="shell" {ring}/>'


def scissors(opening):
    """Returns scissors pointing left with the pivot at the origin."""
    lower = group(scissor_half(), f"rotate({-opening}) scale(1 -1)")
    upper = group(scissor_half(), f"rotate({opening})")
    return lower + upper + SCISSOR_PIVOT


SCALPEL_BLADE = "M0 0L42 0L42 9L30 9.5C18 9 8 4.5 0 0Z"
SCALPEL_HANDLE = "M40 2.5L52 2.5C57 2.5 58 -1 63 -1L112 -1Q118 -1 118 4.75Q118 10.5 112 10.5L63 10.5C58 10.5 57 7 52 7L40 7Z"


@made(pointed=True)
def scalpel():
    """Returns a scalpel pointing left, the tip of its blade at the origin and its edge below."""
    blade = f'<path class="mass" d="{SCALPEL_BLADE}"/><path class="cut" d="M21 4.4L32 4.4"/>'
    grip = "".join(f'<path class="cut" d="M{offset} 3.2L{offset} 6.3"/>' for offset in (68, 75, 82))
    return blade + f'<path class="mass" d="{SCALPEL_HANDLE}"/>' + grip


GOUGE_BLADE = "M0 0L8 -8.5L44 -8.5L44 0Z"
GOUGE_FERRULE = '<rect class="mass" x="41" y="-10.75" width="12" height="13" rx="1.5"/>'
GOUGE_HANDLE = "M53 -13.25L80 -13.25Q88.5 -13.25 88.5 -4.25Q88.5 4.75 80 4.75L53 4.75Q50 4.75 50 1.75L50 -10.25Q50 -13.25 53 -13.25Z"


@made(pointed=True)
def gouge():
    """Returns a gouge pointing left, the edge of its blade at the origin, its bevel above and its flute cut along the blade."""
    blade = f'<path class="mass" d="{GOUGE_BLADE}"/><path class="cut" d="M14 -4.25L36 -4.25"/>'
    return blade + GOUGE_FERRULE + f'<path class="mass" d="{GOUGE_HANDLE}"/>'


def held_tool(tool, opening):
    """Returns a tool pointing left, scissors at their opening."""
    return scissors(opening) if tool == "scissors" else {"scalpel": scalpel, "gouge": gouge}[tool]()


# The things that carry a code. Each has a code of its own, given by its place in the list, so a new one goes at the end.
CODE_BEARERS = ("tube", "box", "dewar", "freezer", "deep-freezer", "freeze-dryer", "balance", "grinding-vial", "extract-vial", "mill", "centrifuge", "ethanol-bottle", "aliquot-vial", "vial-box", "liquid-chromatograph", "asset-model")
# The marks of a code on a plate of 30 units. The squares of three corners stand at `CODE_SQUARES`, and the marks that tell one code from another stand on some of the nine cells of `CODE_CELLS`, each `CODE_CELL` wide.
CODE_SQUARES = ((3.5, 3.5), (17.5, 3.5), (3.5, 17.5))
CODE_CELL = 3.3
CODE_CELLS = tuple((14.2 + 4.5 * column, 14.2 + 4.5 * row) for row in range(3) for column in range(3))


def code_words():
    """Returns the cells that carry a mark on the code of each bearer, as the bits of a word. The words are taken in the order of their digests, which scatters the marks, and a word is kept when four or five of its cells carry a mark and it differs by three cells or more from every word kept before it."""
    scattered = sorted(range(1 << len(CODE_CELLS)), key=lambda word: hashlib.sha256(word.to_bytes(2, "big")).digest())
    kept = []
    for word in scattered:
        if word.bit_count() in (4, 5) and all((word ^ other).bit_count() >= 3 for other in kept):
            kept.append(word)
    return {bearer: kept[place] for place, bearer in enumerate(CODE_BEARERS)}


CODE_WORDS = code_words()


@made
def code_plate(left, top, size=30, tone="ink", *, bearer):
    """Returns a label plate carrying the code of its bearer, one of `CODE_BEARERS`."""
    unit = size / 30
    plate = f'<rect class="{haloed(tone)}" x="{left}" y="{top}" width="{size}" height="{size}" rx="{number(3 * unit)}"/>'
    marks = ""
    for column, row in CODE_SQUARES:
        marks += f'<rect class="hole" x="{number(left + column * unit)}" y="{number(top + row * unit)}" width="{number(9 * unit)}" height="{number(9 * unit)}"/>'
        marks += f'<rect class="{tone}" x="{number(left + (column + 2.9) * unit)}" y="{number(top + (row + 2.9) * unit)}" width="{number(3.2 * unit)}" height="{number(3.2 * unit)}"/>'
    for place, (column, row) in enumerate(CODE_CELLS):
        if CODE_WORDS[bearer] >> place & 1:
            marks += f'<rect class="hole" x="{number(left + column * unit)}" y="{number(top + row * unit)}" width="{number(CODE_CELL * unit)}" height="{number(CODE_CELL * unit)}"/>'
    return plate + marks


@made
def folded_pocket(tone="ink"):
    """Returns the coffee filter folded shut, in the units of the filter, its middle below the seal fold with its two sides turned over it, the right one last, and the seam that shows below them. The sides hide the seal."""
    left, right = SIDE_FOLDS.values()
    middle = f'<path class="{haloed(tone)}" d="M{left} {SEAL_FOLD}L{right} {SEAL_FOLD}{POCKET_SIDES}"/>'
    flaps = "".join(f'<path class="{haloed(tone)}" d="{side_flap(side)}"/>' for side in SIDE_FOLDS)
    return middle + pocket_seam(FOLDED_SEAM) + flaps


def packet_size():
    """Returns the share of its drawing the filter keeps once it is folded into a packet as tall as fits the tube."""
    return PACKET_HEIGHT / (POCKET_FLOOR - SEAL_FOLD)


def packet(tone="ink"):
    """Returns the folded filter around its own centre, as tall as fits the tube."""
    factor = packet_size()
    middle = (120 * factor, (SEAL_FOLD + POCKET_FLOOR) / 2 * factor)
    return group(enlarged(folded_pocket(tone), factor), f"translate({point((-middle[0], -middle[1]))})")


CAP_RADIUS = 35
# The turn of each ridge of the tube cap, in degrees round its band from the front.
CAP_TURNS = (-72, -36, 0, 36, 72)
# How far across from the middle of the band each ridge stands, on a cylinder as wide as the band.
CAP_RIDGES = tuple(CAP_RADIUS * math.sin(math.radians(turn)) for turn in CAP_TURNS)


def cap_band(tone="ink"):
    """Returns the band of the tube cap, which a hand grips, with its lower edge at the origin."""
    return f'<rect class="{haloed(tone)}" x="{-CAP_RADIUS}" y="-22" width="{2 * CAP_RADIUS}" height="22" rx="5"/>'


def cap_ridge(offset):
    """Returns one ridge of the band of the tube cap, an offset across from the middle of the band."""
    return f'<path class="cut" d="M{number(offset)} -16L{number(offset)} -6"/>'


def cap_vent(tone="ink"):
    """Returns the vent that stands on the band of the tube cap."""
    return f'<rect class="{haloed(tone)}" x="-15" y="-32" width="30" height="14" rx="4"/><circle class="hole" cx="0" cy="-26.5" r="2.4"/>'


def cap(vented=True, tone="ink"):
    """Returns the tube cap with its lower edge at the origin."""
    return (cap_vent(tone) if vented else "") + cap_band(tone) + "".join(cap_ridge(offset) for offset in CAP_RIDGES)


TUBE_OUTLINE = rounded("M94 54L94 172L113 199Q120 208 127 199L146 172L146 54", STROKE / 2 + CORNER)
TUBE_REST = (120, 154)


def tube(content="", capped=False, tone="ink", coded=True):
    """Returns the see-through tube as content, shell, cap and, where a scan is expected, code plate."""
    top = group(cap(True, tone), "translate(120 54)") if capped else ""
    plate = code_plate(105, 70, 30, tone, bearer="tube") if coded else ""
    return f'{content}<path class="{outlined(tone)}" d="{TUBE_OUTLINE}"/>{plate}{top}'


# The masses of the insect from the front to the back, each as its tone and its outline.
INSECT_FEELER = "M4.6 -21.8L8 -27.6Q11.8 -27.4 12.2 -23.6L6.8 -20Z"
INSECT_HEAD = "M-5 -15L-4.5 -21Q-4 -23.5 0 -23.5Q4 -23.5 4.5 -21L5 -15Z"
INSECT_NECK = "M-5.5 -18.5Q0 -20.5 5.5 -18.5C9.5 -16.5 11.6 -11 11.6 -7.5Q0 -4.5 -11.6 -7.5C-11.6 -11 -9.5 -16.5 -5.5 -18.5Z"
INSECT_CASES = "M-11.5 -7Q-13 -2 -12.6 5C-12 14 -8 21.5 -2.6 21.5L0 19L2.6 21.5C8 21.5 12 14 12.6 5Q13 -2 11.5 -7Z"
INSECT_TAIL = "M-6 15L0 26L6 15Z"
# The seam between the wing cases, a ridge of each and the edge of the neck over them.
INSECT_CUTS = "M0 -3L0 19M-6.3 -1.5L-5.2 15.5M6.3 -1.5L5.2 15.5"
INSECT_EDGE = "M-11.6 -7.5Q0 -4.5 11.6 -7.5"
# The legs of the right side from the front to the back, each as its hip, its knee and its foot.
INSECT_LEGS = (((9.5, -12), (15, -14), (16.5, -21)), ((11, 1), (17.3, 1), (18.8, 8)), ((10, 10.4), (15.8, 14), (15.6, 22)))
INSECT_LEG = 2.6


# The feeler of the right side of a dried insect, and its legs, folded against the body.
DRIED_FEELER = "M4.6 -20.5L10.2 -21.5Q13.4 -19.4 11.8 -16.6L6 -18Z"
DRIED_LEGS = (((9.5, -12), (15.5, -9), (12.5, -4)), ((11, 1), (17, 3), (13.5, 8)), ((10, 10.4), (15, 15), (9.5, 19.5)))
# The share of its width and of its length that an insect keeps as it dries.
DRIED_SIZE = (0.86, 0.94)


def resized_path(outline, across, down=1):
    """Returns a path of absolute line and curve commands resized about the origin, mirrored about the vertical by a negative share across."""
    shares = itertools.cycle((across, down))
    return re.sub(r"-?\d+(?:\.\d+)?", lambda found: number(next(shares) * float(found.group())), outline)


def insect_legs(legs=INSECT_LEGS, size=(1, 1)):
    """Returns the hip of every leg of the insect with the leg, the right legs from the front to the back and then the left ones."""
    placed = [[(side * across * size[0], down * size[1]) for across, down in leg] for side in (1, -1) for leg in legs]
    return [(leg[0], limb("M" + "L".join(point(joint) for joint in leg), INSECT_LEG)) for leg in placed]


def insect_drawing(feeler, legs, size, moving):
    """Returns an insect at a size with a feeler and the legs of its right side, mirrored on its left. The legs grow out from under the body, each through `moving` with its name."""
    masses = (("ink", feeler), ("ink", resized_path(feeler, -1)), ("ink", INSECT_HEAD), ("ink", INSECT_TAIL), ("bark", INSECT_CASES), ("ink", INSECT_NECK))
    masses = [(tone, resized_path(shape, *size)) for tone, shape in masses]
    outline = "".join(f'<path class="{haloed(tone)}" d="{shape}"/>' for tone, shape in masses)
    limbs = "".join(moving(f"leg-{index}", leg) for index, (_, leg) in enumerate(insect_legs(legs, size)))
    body = "".join(f'<path class="{tone}" d="{shape}"/>' for tone, shape in masses)
    return outline + limbs + body + f'<path class="cut" d="{resized_path(INSECT_EDGE, *size)}"/><path class="fine" d="{resized_path(INSECT_CUTS, *size)}"/>'


def insect(moving=lambda name, drawing: drawing):
    """Returns a cockchafer seen from above about the middle of its body, its head up and its wing cases in the colour of a collected insect. Each leg is a part that `moving` receives by its name."""
    return insect_drawing(INSECT_FEELER, INSECT_LEGS, (1, 1), moving)


def dried_insect():
    """Returns the cockchafer dried, about the point `insect` is about. Its body is shrunk, its feelers droop and its legs are folded against it."""
    return insect_drawing(DRIED_FEELER, DRIED_LEGS, DRIED_SIZE, lambda name, drawing: drawing)


# The leaf the insect walks on, from outside the frame to its tip at the origin, and its width.
PERCH = ((-172, -62.6), 46)


def perch():
    """Returns the leaf the insect walks on, its tip at the origin and its base up to the left."""
    base, width = PERCH
    return leaf(base, (0, 0), width, "ink", veins=True)


# What a tube holds, by the name of the content.
TUBE_CONTENTS = {"filter": lambda tone: packet(tone), "insect": lambda tone: insect(), "dried-insect": lambda tone: dried_insect()}


def tube_content(name="filter", tone="ink"):
    """Returns what a tube holds, one of `TUBE_CONTENTS`, where it rests in the tube."""
    return group(TUBE_CONTENTS[name](tone), f"translate({point(TUBE_REST)})")


def loaded_tube(capped=True, tone="ink", content="ink", coded=True):
    return tube(tube_content("filter", content), capped, tone, coded)


POCKET_SIDES = "L146 192Q144 198 138 198L102 198Q96 198 94 192Z"
POCKET_PER_PLANT = 0.73
LEAF_IN_POCKET = ((103, 98), 58)
FLOWER_IN_POCKET = ((118, 86), -72)
FRUIT_IN_POCKET = ((118, 110), 85)
ROOT_IN_POCKET = ((146, 80), 60)
BARK_IN_POCKET = ((118, 88), 35)


def pocket_seam(first):
    """Returns the crimped seam of the filter as cuts, from a share of the side downwards."""
    def side(share):
        return (179.6 - 42 * share, 80.7 + 108 * share)

    seam = f'<path class="cut" d="M{point(side(first))}L138.6 186.5Q137.8 188.5 135.5 188.5L104 188.5"/>'
    for share in (share for share in (0.37, 0.49, 0.61, 0.73, 0.85) if share >= first):
        start = side(share)
        seam += f'<path class="cut" d="M{point(start)}L{point((start[0] + 5.6, start[1] + 2.2))}"/>'
    for place in (110, 119, 128):
        seam += f'<path class="cut" d="M{place} 188.5L{place} 194.5"/>'
    return seam


POCKET_BACK = rounded(f"M52 84Q120 56 188 84{POCKET_SIDES}")
POCKET_FRONT = rounded(f"M52 84Q120 112 188 84{POCKET_SIDES}")


def pocket(tone="ink", before=False):
    """Returns the back and the front layer of the open coffee filter, the back outlined when it stands before another thing."""
    back = f'<path class="{haloed(tone) if before else tone}" d="{POCKET_BACK}"/>'
    front = f'<path class="{haloed(tone)}" d="{POCKET_FRONT}"/>' + pocket_seam(0.16)
    return back, front


def filled_pocket(factor, corner, tone="ink", content="sample", lying=LEAF_IN_POCKET, part="leaf"):
    """Returns the open filter at a size and place with a cut part lying between its layers."""
    back, front = pocket(tone)
    place = (corner[0] + factor * lying[0][0], corner[1] + factor * lying[0][1])
    inside = scaled(loose(part, (0, 0), lying[1], content), factor / POCKET_PER_PLANT, place)
    return scaled(back, factor, corner) + inside + scaled(front, factor, corner)


TOP_FOLD = 100
SEAL_FOLD = 118
SEAL_FOOT = 2 * SEAL_FOLD - TOP_FOLD
SIDE_FOLDS = {"left": 94, "right": 146}
SIDE_FOOT = 192
POCKET_FLOOR = 198
POCKET_LID = rounded("M58.2 100Q120 134 181.8 100Z")
FOLD_LAP = 2
FOLD_TRIM = 1
FOLD_REACH = 400
FOLDED_SEAM = 0.86
PACKET_HEIGHT = 51


def enlarged(drawing, factor):
    """Returns a drawing made of paths at another size, its strokes as wide as before."""
    if factor == 1:
        return drawing
    return re.sub(r' d="([^"]+)"', lambda found: f' d="{resized(found.group(1), factor)}"', drawing)


def pocket_side(side, down):
    """Returns how far across a side of the open filter stands at a height."""
    reach = 68 - (down - 84) * 42 / 108
    return 120 - reach if side == "left" else 120 + reach


def polygon(places):
    """Returns the closed outline through places."""
    return "M" + "L".join(point(place) for place in places) + "Z"


def seal_outline():
    """Returns the outline of the seal, the band between the two folds of the top once it is turned down over the seal fold."""
    upper = [(pocket_side(side, SEAL_FOLD), SEAL_FOLD) for side in SIDE_FOLDS]
    lower = [(pocket_side(side, TOP_FOLD), SEAL_FOOT) for side in SIDE_FOLDS]
    return rounded(polygon(upper + lower[::-1]))


def side_flap(side):
    """Returns the outline of a side of the filter, with its piece of the seal, once it is turned over its fold line onto the middle."""
    fold = SIDE_FOLDS[side]
    edge = [(SEAL_FOLD, SEAL_FOLD), (TOP_FOLD, SEAL_FOOT), (SEAL_FOOT, SEAL_FOOT)]
    return rounded(polygon([(fold, SEAL_FOLD), *((2 * fold - pocket_side(side, down), level) for down, level in edge), (fold, SIDE_FOOT)]))


def fold_hinges(size=1.0):
    """Returns the hinge of every panel of the filter that folds, by its name, at a size. The two layers of the mouth and the `lid` fold onto the top fold, the `band` and the three pieces of the `seal` onto the seal fold, and each side and its turned panel onto the fold line of that side, which runs downwards."""
    top, seal = ((120 * size, fold * size) for fold in (TOP_FOLD, SEAL_FOLD))
    hinges = {"mouth-back": Hinge(top), "mouth": Hinge(top), "lid": Hinge(top), "band": Hinge(seal), "seal": Hinge(seal)}
    for side, fold in SIDE_FOLDS.items():
        corner = (fold * size, SEAL_FOLD * size)
        hinges |= {side: Hinge(corner, 90), f"seal-{side}": Hinge(corner), f"{side}-over": Hinge(corner, 90)}
    return hinges


def fold_zones():
    """Returns the box of every panel the fold lines cut the filter into, by its name. A panel that folds laps over the one that stays, so no gap opens between them. The pieces of the seal are cut at the side folds alone, and an outer piece laps as far as a corner is round, so it covers the round corners of the middle piece and of the middle until its side folds."""
    left, right = SIDE_FOLDS.values()
    zones = {"mouth": (-FOLD_REACH, -FOLD_REACH, FOLD_REACH, TOP_FOLD + FOLD_LAP), "band": (-FOLD_REACH, TOP_FOLD, FOLD_REACH, SEAL_FOLD + FOLD_LAP)}
    columns = {"middle": (left, right, left, right), "left": (-FOLD_REACH, left + FOLD_LAP, -FOLD_REACH, left + CORNER), "right": (right - FOLD_LAP, FOLD_REACH, right - CORNER, FOLD_REACH)}
    for column, (start, end, first, last) in columns.items():
        zones[column] = (start, SEAL_FOLD, end, FOLD_REACH)
        zones["seal" if column == "middle" else f"seal-{column}"] = (first, -FOLD_REACH, last, FOLD_REACH)
    return zones


def folding_pocket(tone="ink", moving=None, layered=None, size=1.0, key=""):
    """Returns the coffee filter that folds, at a size, cut along its fold lines into panels that `moving` wraps by name. Everything above the top fold is the mouth, its back layer the panel `mouth-back` and its front layer the panel `mouth`, which `layered` draws with what the filter holds under it. The mouth once turned down is the `lid`, which lies on the `band` between the top fold and the seal fold and folds with it. The band once turned down is the `seal`, cut at the side folds into three pieces, the outer two inside their sides. Below the seal fold stand the middle, which never moves, and the `left` and the `right` side, and each side once turned over is a panel of its own, `left-over` and `right-over`. A panel that folds closes onto its fold line and the turned one opens from that line. Every panel holds the clip paths that cut it, named after the panel behind a key, which tells two filters of one document apart."""
    moving = moving or (lambda name, drawing: drawing)
    layered = layered or (lambda front: front)
    zones = fold_zones()
    seam = pocket_seam(0.16)

    def clipped(name, box, drawing, corner=0):
        """Returns a drawing in the units of the filter cut to a box whose corners turn on a radius, behind the clip path that cuts it."""
        across, down, far, low = (edge * size for edge in box)
        turn = f' rx="{number(corner * size)}"' if corner else ""
        outline = f'<clipPath id="{key}{name}"><rect x="{number(across)}" y="{number(down)}" width="{number(far - across)}" height="{number(low - down)}"{turn}/></clipPath>'
        return f'{outline}<g clip-path="url(#{key}{name})">{enlarged(drawing, size)}</g>'

    def cut(panel, outline, over="", cornered=False):
        """Returns an outlined shape of the filter cut to a panel, under what is drawn over it. Its halo is cut a little inside its fill, since a clip whose edge is smoothed lets a halo show through the fill along that edge. A cornered panel is one whose upper corners show once the filter is folded, on the seal fold, and it is cut there with round corners, by F9."""
        across, down, far, low = zones[panel]
        down, corner = (max(down, SEAL_FOLD), CORNER) if cornered else (down, 0)
        halo = clipped(f"halo-{panel}", (across + FOLD_TRIM, down + FOLD_TRIM, far - FOLD_TRIM, low - FOLD_TRIM), f'<path class="{haloed(tone)}" d="{outline}"/>', max(corner - FOLD_TRIM, 0))
        return halo + clipped(f"cut-{panel}", (across, down, far, low), f'<path class="{tone}" d="{outline}"/>{over}', corner)

    back = moving("mouth-back", clipped("cut-mouth-back", zones["mouth"], f'<path class="{tone}" d="{POCKET_BACK}"/>'))
    mouth = back + moving("mouth", layered(cut("mouth", POCKET_FRONT, seam)))
    lid = moving("lid", enlarged(f'<path class="{haloed(tone)}" d="{POCKET_LID}"/>', size))
    band = moving("band", cut("band", POCKET_FRONT, seam) + lid)
    sides = "".join(moving(side, cut(side, POCKET_FRONT, seam) + moving(f"seal-{side}", cut(f"seal-{side}", seal_outline()))) for side in SIDE_FOLDS)
    turned = "".join(moving(f"{side}-over", enlarged(f'<path class="{haloed(tone)}" d="{side_flap(side)}"/>', size)) for side in SIDE_FOLDS)
    return mouth + cut("middle", POCKET_FRONT, seam, True) + sides + band + moving("seal", cut("seal", seal_outline(), cornered=True)) + turned


BOX_OUTLINE = (
    "M50 111Q50 108 53 108L61 108Q64 108 64 111L64 180Q64 186 70 186L170 186Q176 186 176 180L176 111"
    "Q176 108 179 108L187 108Q190 108 190 111L190 190Q190 200 180 200L60 200Q50 200 50 190Z"
)
BOX_ROOM = "M64 108L64 180Q64 186 70 186L170 186Q176 186 176 180L176 108Z"
BOX_FLOOR = (120, 186)
LID_OUTLINE = rounded("M-74 -12Q-74 -18 -68 -18L68 -18Q74 -18 74 -12L74 -3Q74 0 71 0L56 0L56 5Q56 9 52 9L-52 9Q-56 9 -56 5L-56 0L-71 0Q-74 0 -74 -3Z")
BOX_FLAKES = ((34, 62, 15), (128, 48, 17), (214, 132, 13))
DEWAR_FLAKES = ((38, 67, 14), (92, 33, 14), (211, 97, 13))


GRAIN = 3
SCENES = Path(__file__).resolve().parent.parent / "collection" / "scenes"


def ice_grain(centre=(0, 0), size=1):
    """Returns a grain of dry ice about its centre, at a share of its size."""
    return f'<circle class="grain" cx="{number(centre[0])}" cy="{number(centre[1])}" r="{number(GRAIN * size)}"/>'


def dry_ice():
    """Returns the grains of dry ice at rest in the box, each where the scene that lays the tube on them states it from the middle of the floor."""
    scene = tomllib.loads((SCENES / "box-preserve.toml").read_text())
    heap = next(instance["heap"]["grains"] for instance in scene["instances"] if instance["id"] == "ice")
    return "".join(ice_grain((BOX_FLOOR[0] + grain["at"][0], BOX_FLOOR[1] + grain["at"][1]), grain["size"]) for grain in heap)


def box(content="", lid_pose="translate(120 108)", coded=True):
    """Returns the insulated box as a thick wall around its cavity, with its plug lid and, where a scan is expected, its code plate."""
    wall = f'<path class="ink" d="{BOX_OUTLINE}"/>'
    lid = group(f'<path class="mass" d="{LID_OUTLINE}"/>', lid_pose)
    return wall + content + (code_plate(70, 124, 24, bearer="box") if coded else "") + lid


DEWAR_OUTLINE = "M99 95Q99 91 103 91H109V111L96 120Q88 126 88 140V153H152V140Q152 126 144 120L131 111V91H137Q141 91 141 95V104L156 115Q166 124 166 142V182Q166 199 150 199H90Q74 199 74 182V142Q74 124 84 115L99 104Z"
DEWAR_CAP = '<path class="mass" d="M-27 -12Q-27 -19 -20 -19H20Q27 -19 27 -12V3Q27 6 24 6H-24Q-27 6 -27 3Z"/><path class="cut" d="M-24 0H24M-7 -12V-9H7V-12"/>'
DEWAR_PLUG = '<path class="ink" d="M-10 4H10V9Q10 13 6 13H-6Q-10 13 -10 9Z"/>'
DEWAR_SEEP = "M94 105Q82 104 80 114Q69 115 69 129Q61 136 65 146M64 162Q57 171 63 179Q51 181 49 191Q39 188 35 199H54M146 105Q158 104 160 114Q171 115 171 129Q179 136 175 146M177 164Q185 174 177 183Q189 182 192 192Q204 189 208 199H190"
DEWAR_OVERFLOW = "M117 99Q119 87 108 86Q98 78 91 91Q78 90 77 104Q65 107 69 121Q57 131 63 144M61 155Q51 167 60 179Q47 179 43 191Q28 187 26 200H52M125 99Q121 87 132 86Q142 80 149 92Q160 92 162 106Q174 110 170 124Q182 135 176 148M179 159Q188 170 178 183Q193 181 197 192Q213 188 216 200H191"
SUBSCRIPTS = dict(zip("₀₁₂₃₄₅₆₇₈₉", "0123456789"))


def dewar(cap_pose=None, opened=False, coded=False, symbol=None, fog=True):
    """Returns the dewar of a cryogenic liquid as a thick wall around its cavity, closed unless opened, with its fog, the symbol of its coolant and a code plate where asked."""
    placement = cap_pose if cap_pose is not None else ("translate(120 69)" if opened else "translate(120 96)")
    label = ""
    if symbol is not None:
        lettering = "".join(
            f'<tspan baseline-shift="sub" font-size="18">{SUBSCRIPTS[character]}</tspan>' if character in SUBSCRIPTS else escape(character)
            for character in symbol
        )
        label = f'<text class="hole" x="{134 if coded else 120}" y="185" text-anchor="middle" font-family="Helvetica,Arial,sans-serif" font-weight="bold" font-size="28">{lettering}</text>'
    plate = code_plate(80, 164, 25, bearer="dewar") if coded else ""
    vapour = f'<path class="light" d="{DEWAR_OVERFLOW if opened else DEWAR_SEEP}"/>' if fog else ""
    return f'<path class="ink" d="{DEWAR_OUTLINE}"/>' + label + plate + group((DEWAR_PLUG if opened else "") + DEWAR_CAP, placement) + vapour


def snowflake(center, radius):
    arms = ""
    for index in range(3):
        angle = math.radians(60 * index + 90)
        reach = (radius * math.cos(angle), radius * math.sin(angle))
        arms += f"M{point((center[0] - reach[0], center[1] - reach[1]))}L{point((center[0] + reach[0], center[1] + reach[1]))}"
    for index in range(6):
        angle = math.radians(60 * index + 90)
        knot = (center[0] + 0.62 * radius * math.cos(angle), center[1] + 0.62 * radius * math.sin(angle))
        for side in (-1, 1):
            twig = angle + side * math.radians(48)
            arms += f"M{point(knot)}L{point((knot[0] + 0.34 * radius * math.cos(twig), knot[1] + 0.34 * radius * math.sin(twig)))}"
    return f'<path class="light" d="{arms}"/>'


def flakes(places):
    """Returns the cold cue, snowflakes leaving a cold thing."""
    return "".join(snowflake((left, top), radius) for left, top, radius in places)


def dewar_frames():
    """Returns the dewar closed, with the symbols of two coolants, with a code, and opened."""
    return [
        ("closed, fog seeps from under the cap", dewar() + flakes(DEWAR_FLAKES)),
        ("liquid nitrogen, with a code", dewar(symbol="N₂", coded=True) + flakes(DEWAR_FLAKES)),
        ("liquid argon", dewar(symbol="Ar") + flakes(DEWAR_FLAKES)),
        ("opened to take a tube, the cap lifted", dewar(opened=True, symbol="N₂") + flakes(DEWAR_FLAKES)),
    ]


def check(center, radius=20):
    scale = radius / 20
    mark = f"M{point((center[0] - 8.5 * scale, center[1] + 0.5 * scale))}L{point((center[0] - 2.5 * scale, center[1] + 6.5 * scale))}L{point((center[0] + 9 * scale, center[1] - 6.5 * scale))}"
    return f'<circle class="mass" cx="{center[0]}" cy="{center[1]}" r="{radius}"/><path class="cut" d="{mark}"/>'


def brackets(left, top, right, bottom, arm=16):
    corners = (
        f"M{left} {top + arm}L{left} {top}L{left + arm} {top}"
        f"M{right - arm} {top}L{right} {top}L{right} {top + arm}"
        f"M{right} {bottom - arm}L{right} {bottom}L{right - arm} {bottom}"
        f"M{left + arm} {bottom}L{left} {bottom}L{left} {bottom - arm}"
    )
    return f'<path class="shell" d="{corners}"/>'


def pin(tone="ink"):
    rings = '<ellipse class="light" cx="120" cy="184" rx="20" ry="5.5"/><ellipse class="light" cx="120" cy="184" rx="42" ry="12"/>'
    body = f'<path class="{haloed(tone)}" d="M120 180C98 146 88 124 88 100A32 32 0 1 1 152 100C152 124 142 146 120 180Z"/>'
    return rings + body + '<circle class="hole" cx="120" cy="100" r="11.5"/>'


def person():
    head = '<circle class="ink" cx="126" cy="50" r="14"/>'
    far_arm = limb("M129 90L146 104L158 116", 11)
    far_leg = limb("M119 134L104 168L88 196", 15)
    torso = limb("M123 84L118 130", 26)
    near_leg = limb("M119 134L134 166L136 202", 15)
    near_arm = limb("M114 90L98 108L92 128", 11)
    return head + far_arm + far_leg + torso + near_leg + near_arm


def loop_arrow(center, radius):
    start = (center[0] + radius * math.cos(math.radians(-60)), center[1] + radius * math.sin(math.radians(-60)))
    end = (center[0] + radius * math.cos(math.radians(-150)), center[1] + radius * math.sin(math.radians(-150)))
    arc = f'<path class="light" d="M{point(start)}A{radius} {radius} 0 1 1 {point(end)}"/>'
    head = f'<path class="ink" d="M{point((end[0] - 8, end[1] + 3))}L{point((end[0] + 7, end[1] + 6))}L{point((end[0] + 3, end[1] - 9))}Z"/>'
    return arc + head


def cast():
    """Returns the twelve cast tiles as (label, markup) pairs, every thing in ink."""
    big_leaf = ribbon([(-76, 31), (-66, 26), (-56, 21)], 4, 6.5, "ink") + leaf((-58, 22), (62, -26), 31, "mass", True)
    indicators = check((66, 120), 22) + snowflake((122, 120), 21) + loop_arrow((178, 120), 18)
    return [
        ("plant", plant()),
        ("sample leaf", group(big_leaf, "translate(124 122)")),
        ("scissors, scalpel", group(scissors(15), "translate(132 88)") + group(scalpel(), "translate(62 166) rotate(-6)")),
        ("tube, vented cap, code", loaded_tube()),
        ("vented cap, folded filter", group(cap(), "translate(84 136)") + group(packet(), "translate(172 124)")),
        ("coffee filter with the sample", filled_pocket(1, (0, 0), content="ink")),
        ("transport box with dry ice, cold", box(dry_ice()) + flakes(BOX_FLAKES)),
        ("dewar with liquid nitrogen, cold", dewar(symbol="N₂") + flakes(DEWAR_FLAKES)),
        ("photograph", brackets(56, 52, 184, 200, 20) + scaled(plant(), 0.7, (36, 50))),
        ("position", pin()),
        ("collector", person()),
        ("done, cold, repeat", indicators),
    ]


def part_frames():
    """Returns the plant once for every part a cut takes, that part in its colour."""
    lifted = (12, -15)
    return [
        ("leaf", plant("leaf")),
        ("flower, head yellow and stem green", plant("flower")),
        ("fruit, a cluster of berries on the right stalk", plant("fruit")),
        ("root, the only part that shows the plant lifted", scaled(plant("root", lifted=True), 0.82, lifted)),
    ]


def tree_frames():
    """Returns the tree, its bark as the sample, the scar its strip leaves and the gouge that lifts the strip."""
    return [
        ("tree", tree()),
        ("bark, a brown strip on the flank", tree("bark")),
        ("scar the strip leaves", tree("bark", ("bark",))),
        ("gouge", group(gouge(), "translate(80 137) rotate(-20)")),
    ]


CUT_SCALE = 0.85
CUT_POCKET_SCALE = CUT_SCALE * POCKET_PER_PLANT
CUT_CATCH = (138 - 120 * CUT_POCKET_SCALE, 130 - 84 * CUT_POCKET_SCALE)
CUT_CARRY = (26, 8)
BLADE = 64
TOOL_BITES = {"scissors": (-0.8 * BLADE, 0), "scalpel": (12, 4.5), "gouge": (0, 0)}
TOOL_ACTS = {"scissors": "blades close on", "scalpel": "blade slices", "gouge": "gouge slides under"}


@dataclass(frozen=True)
class Staging:
    """How the cut of one part plays in the frame, with the words of its beats, on a plant in the ground or lifted with its stem held at an angle, with the room a tool finds past the cut along its heading, with the place in the frame where the foot of a plant that is carried into the staging rests upright when the scene opens, and with how far below its mark the filter waits for the part and catches it."""

    corner: tuple
    lean: float
    reach: float
    lying: tuple
    before: bool
    waits: str
    bends: str
    stalk: str
    lifted: bool = False
    held: float = 0
    room: float = math.inf
    opening: tuple = None
    lowered: float = 0


STAGINGS = {
    "leaf": Staging((-38, -22), 0, -40, LEAF_IN_POCKET, False, "filter waits under the leaf", "", "stalk", room=TOOL_BITES["scalpel"][0]),
    "flower": Staging((-38, -22), 26, -10, FLOWER_IN_POCKET, True, "filter waits beside the plant", "stem bends over, ", "stem"),
    "fruit": Staging((-30, -25), 0, -20, FRUIT_IN_POCKET, False, "filter waits under the berries", "", "stalk", room=TOOL_BITES["scalpel"][0], lowered=15),
    "root": Staging((18, -93.4), 0, -30, ROOT_IN_POCKET, False, "filter waits under the roots", "", "root", lifted=True, held=-60, room=CUT_SCALE * math.dist(PARTS["root"].cut, PLANT_FOOT), opening=(57, 135)),
    "bark": Staging((-23, -22), 0, -45, BARK_IN_POCKET, False, "filter waits beside the tree", "", "bark"),
}


def framed(place, corner):
    """Returns the place in the frame of a place on a plant of the cut scene."""
    return (corner[0] + CUT_SCALE * place[0], corner[1] + CUT_SCALE * place[1])


def planted(place, corner):
    """Returns the place on a plant of the cut scene of a place in the frame."""
    return ((place[0] - corner[0]) / CUT_SCALE, (place[1] - corner[1]) / CUT_SCALE)


def turned(place, about, degrees):
    """Returns a place once it has turned about another."""
    turn = math.radians(degrees)
    across, above = place[0] - about[0], place[1] - about[1]
    return (about[0] + across * math.cos(turn) - above * math.sin(turn), about[1] + across * math.sin(turn) + above * math.cos(turn))


def leaned(place, lean):
    """Returns a place on the plant once the plant leans about its foot."""
    return turned(place, PLANT_FOOT, lean)


def bite(part, tool):
    """Returns where the origin of a tool sits in the frame when the tool bites the cut of a part."""
    staging, taken = STAGINGS[part], PARTS[part]
    cut = framed(taken.cut if part in HANGING else leaned(taken.cut, staging.held + staging.lean), staging.corner)
    turn = math.radians(staging.reach)
    along, aside = TOOL_BITES[tool]
    return (cut[0] - along * math.cos(turn) + aside * math.sin(turn), cut[1] - along * math.sin(turn) - aside * math.cos(turn))


def stroke(part):
    """Returns how far in the frame a tool travels that cuts along a part, from the cut to the far end of the part."""
    taken = PARTS[part]
    return (CUT_SCALE * (taken.end[0] - taken.cut[0]), CUT_SCALE * (taken.end[1] - taken.cut[1]))


def catch(part):
    """Returns where in the frame the filter catches a part, as far below its mark as the staging lowers it."""
    return (CUT_CATCH[0], CUT_CATCH[1] + STAGINGS[part].lowered)


def carry(part):
    """Returns how far the filter travels from where it catches a part to the place where every cut ends."""
    return (CUT_CARRY[0], CUT_CARRY[1] - STAGINGS[part].lowered)


def lying(part):
    """Returns where a cut part lies in the frame, in the filter that waits for it."""
    place, caught = STAGINGS[part].lying[0], catch(part)
    return (caught[0] + CUT_POCKET_SCALE * place[0], caught[1] + CUT_POCKET_SCALE * place[1])


def cut_pose(part, tool, cut, lean, fallen, carried, withdrawn, opening=0, done=False):
    """Returns one pose of the cut scene composed for a part and a tool, the stem bent from where the staging holds it and the tool withdrawn along its own line. A strip that grows on the tree is drawn in front of the tool that slides under it, and a tool that cuts along a part stands at the far end of that part once the part is cut."""
    staging, taken = STAGINGS[part], PARTS[part]
    back, front = pocket("accent", staging.before)
    caught = catch(part)
    corner = (caught[0] + carried[0], caught[1] + carried[1])
    missing = (part,) if cut or taken.on_tree else ()
    growing = scaled(bearer(part, missing, staging.held + lean, staging.lifted), CUT_SCALE, staging.corner)
    strip = scaled(taken.piece("sample"), CUT_SCALE, staging.corner) if taken.on_tree and not cut else ""
    behind = scaled(back, CUT_POCKET_SCALE, corner)
    piece = scaled(loose(part, planted(fallen[0], staging.corner), fallen[1]), CUT_SCALE, staging.corner) if fallen else ""
    held = ""
    if withdrawn is not None:
        turn, origin = math.radians(staging.reach), bite(part, tool)
        if cut and taken.end:
            origin = tuple(start + travel for start, travel in zip(origin, stroke(part)))
        place = (origin[0] + withdrawn * math.cos(turn), origin[1] + withdrawn * math.sin(turn))
        held = group(held_tool(tool, opening), f"translate({point(place)}) rotate({staging.reach})")
    layers = growing + behind if staging.before else behind + growing
    under, over = (held, "") if taken.on_tree else ("", held)
    return layers + under + strip + piece + scaled(front, CUT_POCKET_SCALE, corner) + over + (check(CHECK_MARK, CHECK_SIZE) if done else "")


def cut_frames(part, tool):
    """Returns the four key poses of the cut scene composed for a part and a tool, a stem springing back only on the plant."""
    staging = STAGINGS[part]
    rest, turn, carried = lying(part), staging.lying[1], carry(part)
    falling = ((rest[0] - 4, rest[1] - 14), turn - 12)
    resting = ((rest[0] + carried[0], rest[1] + carried[1]), turn)
    recoil = "" if PARTS[part].on_tree else ", stem springs back"
    return [
        (staging.waits, cut_pose(part, tool, False, 0, None, (0, 0), 16, 16)),
        (f"{staging.bends}{TOOL_ACTS[tool]} the {staging.stalk}", cut_pose(part, tool, False, staging.lean, None, (0, 0), 0, 2)),
        (f"{part} drops in{recoil}", cut_pose(part, tool, True, -4, falling, (0, 0), 16, 12)),
        ("rest and confirm", cut_pose(part, tool, True, 0, resting, carried, None, 0, True)),
    ]


def slot_frames():
    """Returns the bite of the cut scene for every pairing of a staged part and a tool that takes it."""
    return [(f"{part}, {tool}", cut_pose(part, tool, False, STAGINGS[part].lean, None, (0, 0), 0, 2)) for part in STAGINGS for tool in PARTS[part].tools]


TUBE_PLACE = 4
TUBE_MOUTH = (120, 54)
TUBE_FALL = 160
TUBE_TRAVEL = 58
SCAN_ARM = 12
SCAN_REACH = 48


def scan_line(reach=SCAN_REACH):
    """Returns the line of light of a scanner about its middle, as long as the scanner of the tube draws it unless its reach to either side is given."""
    return f'<path class="light" d="M{number(-reach)} 0L{number(reach)} 0"/>'


BOX_SIZE = 1.2
BOX_TUBE = 0.4
BOX_BOTTOM = 200
BOX_STANDS = 232
BOX_MOUTH = (120, 108)
BOX_LAID = (134.75, BOX_FLOOR[1] - CAP_RADIUS * BOX_TUBE - CUT / BOX_SIZE)
BOX_PLATE = (70, 124, 24)
BOX_CORNER = (TILE / 2 - BOX_SIZE * BOX_LAID[0], BOX_STANDS - BOX_SIZE * BOX_BOTTOM)
BOX_VIEW_MARGIN = 9
BOX_SCAN_INSET = 4
TUBE_MIDDLE = (120, 115)
FLAKE_SIZE = 14


def boxed(place):
    """Returns where a place of the box lies in the frame of the scene that puts a tube into it."""
    return (BOX_CORNER[0] + BOX_SIZE * place[0], BOX_CORNER[1] + BOX_SIZE * place[1])


TUBE_FOCUS = (TILE / 2, TILE / 2 - TUBE_PLACE)


BOX_MIDDLE = (120, 145)
FREEZER = (26, 22, 124, 196)
FREEZER_SHELVES = ((38, 48, 100, 62), (38, 116, 100, 62))
FREEZER_PLATE = (38, 186, 24)
FREEZER_GRILLE = (100, 138, (190, 198, 206))
FREEZER_DOOR = (50, 126)
FREEZER_GRIP = (5, 42)
FREEZER_READING = ("−70°", (98, 28), 14)
FREEZE_SHELF = (88, 82.5)
READING_GAP = 0.36


def traced(course):
    """Returns the stroke of a sign whose course is a path with every point given as a share of its width and a share of its height."""

    def stroke(wide, height):
        outline = re.sub(r"(-?[\d.]+),(-?[\d.]+)", lambda pair: f"{number(float(pair[1]) * wide)} {number(float(pair[2]) * height)}", course)
        return f'<path class="cut" d="{outline}"/>'

    return stroke


SIGNS = {
    "−": (0.45, lambda wide, height: f'<path class="cut" d="M0 {number(height / 2)}H{number(wide)}"/>'),
    "7": (0.58, lambda wide, height: f'<path class="cut" d="M0 0H{number(wide)}L{number(0.38 * wide)} {number(height)}"/>'),
    "0": (0.58, lambda wide, height: f'<rect class="cut" width="{number(wide)}" height="{number(height)}" rx="{number(wide / 2)}"/>'),
    "°": (0.26, lambda wide, height: f'<circle class="cut" cx="{number(wide / 2)}" cy="{number(wide / 2)}" r="{number(wide / 2)}"/>'),
    "1": (0.34, traced("M0,0.24L1,0L1,1")),
    "2": (0.58, traced("M0,0.26Q0,0 0.5,0Q1,0 1,0.27Q1,0.5 0,1L1,1")),
    "3": (0.58, traced("M0,0L1,0L0.45,0.42Q1,0.42 1,0.71Q1,1 0.5,1Q0,1 0,0.8")),
    "4": (0.62, traced("M0.2,0L0,0.62L1,0.62M0.72,0.3L0.72,1")),
    "5": (0.58, traced("M1,0L0.1,0L0.1,0.42L0.5,0.42Q1,0.42 1,0.71Q1,1 0.5,1Q0,1 0,0.8")),
    "6": (0.58, traced("M0.85,0Q0,0.25 0,0.7Q0,1 0.5,1Q1,1 1,0.7Q1,0.42 0.5,0.42Q0,0.42 0,0.7")),
    "8": (0.58, traced("M0.5,0.44Q0.08,0.44 0.08,0.22Q0.08,0 0.5,0Q0.92,0 0.92,0.22Q0.92,0.44 0.5,0.44Q0,0.44 0,0.72Q0,1 0.5,1Q1,1 1,0.72Q1,0.44 0.5,0.44")),
    "9": (0.58, traced("M1,0.3Q1,0.58 0.5,0.58Q0,0.58 0,0.3Q0,0 0.5,0Q1,0 1,0.3Q1,0.75 0.15,1")),
    "h": (0.5, traced("M0,0L0,1M0,0.62Q0,0.42 0.5,0.42Q1,0.42 1,0.62L1,1")),
    "A": (0.58, traced("M0,1L0,0.3Q0,0 0.5,0Q1,0 1,0.3L1,1M0,0.6L1,0.6")),
    "B": (0.58, traced("M0,0L0,1M0,0L0.5,0Q1,0 1,0.23Q1,0.46 0.5,0.46L0,0.46M0.5,0.46Q1,0.46 1,0.73Q1,1 0.5,1L0,1")),
    "C": (0.58, traced("M1,0.24Q1,0 0.5,0Q0,0 0,0.3L0,0.7Q0,1 0.5,1Q1,1 1,0.76")),
    "D": (0.58, traced("M0,0L0.4,0Q1,0 1,0.4L1,0.6Q1,1 0.4,1L0,1Z")),
    "E": (0.52, traced("M1,0L0,0L0,1L1,1M0,0.48L0.8,0.48")),
    "F": (0.52, traced("M1,0L0,0L0,1M0,0.48L0.8,0.48")),
    "G": (0.6, traced("M1,0.24Q1,0 0.5,0Q0,0 0,0.3L0,0.7Q0,1 0.5,1Q1,1 1,0.7L1,0.56L0.55,0.56")),
    "H": (0.58, traced("M0,0L0,1M1,0L1,1M0,0.5L1,0.5")),
    "I": (0.42, traced("M0,0L1,0M0.5,0L0.5,1M0,1L1,1")),
}

SIGN_NAMES = {"−": "minus", "°": "degree", "h": "h"} | {digit: digit for digit in "0123456789"}


def sign_drawing(sign, height):
    """Returns one sign of a reading as a paper cut at a height, from its top left corner, and the point across where the next sign of the reading starts."""
    share, stroke = SIGNS[sign]
    return stroke(share * height, height), (share + READING_GAP) * height


def reading(text, corner, height):
    """Returns the reading of a display as paper cuts built from lines and arcs, from its top left corner, in the signs drawn so far. Each sign is as wide as its share of the height."""
    drawn, left = "", corner[0]
    for sign in text:
        stroke, advance = sign_drawing(sign, height)
        drawn += group(stroke, f"translate({point((left, corner[1]))})")
        left += advance
    return drawn


def freezer(tone="ink", *, temperature=FREEZER_READING[0], bearer="freezer"):
    """Returns the upright freezer seen from the front with its door away, a thick wall around two shelves, the reading of its display above them, and its code plate and its grille below. Its code is the one of `bearer`, which tells one freezer from another."""
    left, top, wide, tall = FREEZER
    feet = "".join(f'<rect class="{tone}" x="{left + inset}" y="{top + tall - 4}" width="16" height="10" rx="2"/>' for inset in (10, wide - 26))
    body = f'<rect class="{tone}" x="{left}" y="{top}" width="{wide}" height="{tall}" rx="8"/>'
    shelves = "".join(f'<rect class="hole" x="{across}" y="{down}" width="{broad}" height="{high}" rx="3"/>' for across, down, broad, high in FREEZER_SHELVES)
    start, end, heights = FREEZER_GRILLE
    grille = "".join(f'<path class="cut" d="M{start} {height}H{end}"/>' for height in heights)
    return feet + body + shelves + grille + code_plate(*FREEZER_PLATE, tone, bearer=bearer) + reading(temperature, *FREEZER_READING[1:])


def freezer_door(tone="ink"):
    """Returns the door of the upright freezer with its grip, from the top of its hinge. It is as wide as the freezer and covers both shelves."""
    _, _, wide, _ = FREEZER
    panel = f'<rect class="{haloed(tone)}" x="0" y="0" width="{wide}" height="{FREEZER_DOOR[1]}" rx="5"/>'
    broad, long = FREEZER_GRIP
    return panel + f'<rect class="hole" x="{wide - 17}" y="{number((FREEZER_DOOR[1] - long) / 2)}" width="{broad}" height="{long}" rx="{number(broad / 2)}"/>'


def scan_bar(reach):
    """Returns the line of light of a scanner that reads a code on ink, about its middle. It is a mass as thick as the light stroke with round ends, so a paper outline parts it from the ink it sweeps."""
    return f'<rect class="mass" x="{number(-reach)}" y="{number(-LIGHT / 2)}" width="{number(2 * reach)}" height="{LIGHT}" rx="{number(LIGHT / 2)}"/>'


BOX_CAVITY = (62, 106, 116, 82)


@made
def packed_box(content=tube_content("filter", "accent")):
    """Returns the shut box with no dry ice in it, the tube with its content lying on its floor under the seated lid, about the middle of the box and in the units of the scene that lays the tube in it. The tube is shrunk with its strokes, as the scenes draw it at that size. The code plate goes over the tube, since it sits on the face of the box. Its cavity is backed with paper, so nothing the box passes in front of shows through it."""
    middle = boxed(BOX_MIDDLE)
    left, top, wide, tall = BOX_CAVITY
    back = scaled(f'<rect class="hole" x="{left}" y="{top}" width="{wide}" height="{tall}"/>', BOX_SIZE, BOX_CORNER)
    wall = scaled(f'<path class="accent" d="{BOX_OUTLINE}"/>', BOX_SIZE, BOX_CORNER)
    drawn = group(tube(content, True, "second"), f"translate({point((-TUBE_MIDDLE[0], -TUBE_MIDDLE[1]))})")
    load = group(group(group(drawn, f"scale({number(BOX_SIZE * BOX_TUBE)})"), "rotate(90)"), f"translate({point(boxed(BOX_LAID))})")
    plate = scaled(code_plate(*BOX_PLATE, "accent", bearer="box"), BOX_SIZE, BOX_CORNER)
    lid = group(scaled(f'<path class="{haloed("accent")}" d="{LID_OUTLINE}"/>', BOX_SIZE), f"translate({point(boxed(BOX_MOUTH))})")
    return group(back + wall + load + plate + lid, f"translate({point((-middle[0], -middle[1]))})")


def freeze_view(plate=FREEZER_PLATE):
    """Returns the box the small viewfinder of a scanner closes on around the code plate of an instrument, the freezer unless the plate of another is given."""
    left, top, side = plate
    reach = side / 2 + BOX_VIEW_MARGIN
    return (left + side / 2 - reach, top + side / 2 - reach, left + side / 2 + reach, top + side / 2 + reach)


def freeze_reach():
    """Returns how far the line of the scanner of the freezer reaches to either side of its middle."""
    view = freeze_view()
    return (view[2] - view[0]) / 2 - BOX_SCAN_INSET


DRYER = (26, 152, 160, 66)
DRYER_PLATE = (40, 172, FREEZER_PLATE[2])
DRYER_COLD = ("−70°", (112, 163), 14)
DRYER_TIME = ((112, 188), 14)
BELL = (50, 112, 18)
RACK = (28, 54, 7, 30)
RACK_POSTS = (20, 5)


def freeze_dryer(tone="ink", cold=DRYER_COLD[0]):
    """Returns the base of the freeze dryer seen from the front with its chamber away, its feet, its code plate and the reading of the cold on its display, which leaves the lower line to the time."""
    left, top, wide, tall = DRYER
    feet = "".join(f'<rect class="{tone}" x="{left + inset}" y="{top + tall - 4}" width="16" height="10" rx="2"/>' for inset in (12, wide - 28))
    body = f'<rect class="{tone}" x="{left}" y="{top}" width="{wide}" height="{tall}" rx="8"/>'
    return feet + body + code_plate(*DRYER_PLATE, tone, bearer="freeze-dryer") + reading(cold, *DRYER_COLD[1:])


def dryer_chamber():
    """Returns the see-through chamber of the freeze dryer, a bell open below, about the middle of its mouth."""
    half, tall, corner = BELL
    return f'<path class="shell" d="M{-half} 0L{-half} {corner - tall}Q{-half} {-tall} {corner - half} {-tall}L{half - corner} {-tall}Q{half} {-tall} {half} {corner - tall}L{half} 0"/>'


@made
def tube_rack():
    """Returns the rack that holds a tube with a pointed foot upright, two plates on two posts, about the middle of its foot. A paper outline parts each plate from the tube it is drawn over."""
    half, tall, thick, gap = RACK
    inset, wide = RACK_POSTS
    posts = "".join(f'<rect class="ink" x="{left}" y="{-tall + 2}" width="{wide}" height="{tall - 2}"/>' for left in (-inset - wide, inset))
    plates = "".join(f'<rect class="mass" x="{-half}" y="{top}" width="{2 * half}" height="{thick}" rx="3"/>' for top in (-tall, gap - tall))
    return posts + plates


BALANCE = (44, 166, 152, 54)
BALANCE_KEYS = ((134, 193), (149, 193))
BALANCE_PLATE = (164, 180, 26)
BALANCE_LINE = ((60, 193), 60)
BALANCE_SWINGS = (7, 3)
BALANCE_BUMPS = 6
PAN_TOP = (120, 144)
PAN_PLATE = (62, 10, 5)
PAN_POST = (12, 16)
PAN_RESTS = 3


def balance(tone="ink"):
    """Returns the base of the balance seen from the front with its pan away, its feet, its two keys and its code plate. Its display is left to the line that tells whether the pan is still."""
    left, top, wide, tall = BALANCE
    feet = "".join(f'<rect class="{tone}" x="{left + inset}" y="{top + tall - 4}" width="16" height="10" rx="2"/>' for inset in (12, wide - 28))
    body = f'<rect class="{tone}" x="{left}" y="{top}" width="{wide}" height="{tall}" rx="10"/>'
    keys = "".join(f'<circle class="hole" cx="{across}" cy="{down}" r="5.5"/>' for across, down in BALANCE_KEYS)
    return feet + body + keys + code_plate(*BALANCE_PLATE, tone, bearer="balance")


@made
def balance_pan():
    """Returns the open pan of the balance on its post, about the middle of its top. A paper outline parts the pan from what stands on it, and the base hides the foot of the post."""
    half, thick, corner = PAN_PLATE
    wide, tall = PAN_POST
    post = f'<rect class="ink" x="{number(-wide / 2)}" y="{thick - 2}" width="{wide}" height="{tall}"/>'
    return post + f'<rect class="mass" x="{-half}" y="0" width="{2 * half}" height="{thick}" rx="{corner}"/>'


def balance_level():
    """Returns the line the display of the balance shows while its pan is still, from its left end."""
    return f'<path class="cut" d="M0 0H{BALANCE_LINE[1]}"/>'


def balance_wave():
    """Returns the line of the display of the balance as high as it swings when the pan gives, from its left end, about the level it comes back to."""
    wide, high = BALANCE_LINE[1] / BALANCE_BUMPS, 2 * BALANCE_SWINGS[0]
    bumps = "".join(f"Q{number(wide * (index + 0.5))} {number(high if index % 2 else -high)} {number(wide * (index + 1))} 0" for index in range(BALANCE_BUMPS))
    return f'<path class="cut" d="M0 0{bumps}"/>'


VIAL_OUTLINE = "M92 72L92 138L112 200Q120 212 128 200L148 138L148 72"
VIAL_FOOT = (120, 206)
VIAL_RIM = (86, 78, 68, 9, 3)
VIAL_CAP = (84, 54, 72, 14, 5)
VIAL_HINGE = (162, 70)
VIAL_STRAP = "M152 84Q167 86 170 68"
VIAL_STRAP_SHUT = "M156 61Q172 61 172 74Q172 84 152 84"
VIAL_SWING = 150
VIAL_CODE = (108, 108, 24)
VIAL_SIZE = 0.62
VIAL_FOCUS = (120, 120)
VIAL_HANGS = 12
VIAL_ROOM_MOUTH = (120, 68)
VIAL_DEPTH = (72, 204)
VIAL_WET_TOP = 67
ETHANOL_SHARE = 0.45


def vial_room(top):
    """Returns the inside of the wall of the vial, from a height down to its foot."""
    return f"M96 {top}L96 137.4L115.6 198.3L118.4 201.3L120 202L121.6 201.3L124.4 198.3L144 137.4L144 {top}Z"


VIAL_ROOM = vial_room(VIAL_ROOM_MOUTH[1])
POWDER_GRAIN = 1
PAN_RACK = (54, 84, 9, 8)
PAN_RACK_POSTS = (48, 8)
PAIR_RACK = (88, 80)
PAIR_SEATS = (-42, 42)
PAIR_RACK_FOCUS = (6, -102)
EXTRACT_OUTLINE = "M96 92L96 132L112.5 186Q120 196 127.5 186L144 132L144 92"
EXTRACT_FOOT = (120, 191)
EXTRACT_RIM = (90, 96, 60, 9, 3)
EXTRACT_CAP = (88, 74, 64, 13, 5)
EXTRACT_HINGE = (154, 92)
EXTRACT_STRAP_SHUT = "M152 80Q166 80 166 92Q166 102 148 102"
EXTRACT_SWING = 105
EXTRACT_CODE = (110, 126, 20)
EXTRACT_ROOM_MOUTH = (120, 88)
EXTRACT_DEPTH = (92, 189)
EXTRACT_WET_TOP = 87
PIPETTE_SIZE = 0.8
PIPETTE_TIP = (0, 210)
PIPETTE_BUTTON = ((-12, 0, 24, 12, 4), (-3, 10, 6, 18, 0))
PIPETTE_PRESS = 9
PIPETTE_GRIP = "M-20 26L20 26Q26 26 26 32L26 44L42 50Q46 52 46 56L46 60Q46 64 42 64L26 64L20 116L8 136L-8 136L-20 116Z"
PIPETTE_WINDOW = (-10, 52, 20, 30, 3)
PIPETTE_DIGITS = (60, 67, 74)
PIPETTE_SHAFT = "M-6 134L6 134L6 150L4 164L-4 164L-6 150Z"
PIPETTE_CONE = "M-10 152L-2 208Q0 212 2 208L10 152"
PIPETTE_ROOM = "M-10 152L-2 208L0 210L2 208L10 152Z"
PIPETTE_HOLDS = 44
TWEEZERS = (74, 2.6, 2.6)
FILTER_MIDDLE = (120, 134)
FRACTION_PIECES = (
    ("M0 0L10.2 5.1L6.8 17L-5.1 10.2Z", (123, 74.25), (118, 169.5)),
    ("M0 0L13.6 -5.1L20.4 5.1L8.5 11.9Z", (94, 79.25), (105, 155.5)),
    ("M0 0L15.3 1.7L10.2 13.6L0 10.2Z", (137, 75.75), (124, 140.5)),
)


@made
def vial_body():
    """Returns the grinding vial without its cap and its strap in its own units, drawn over what it holds, with its code on its side below where its rack holds it, and its rim."""
    left, top, wide, tall, corner = VIAL_RIM
    rim = f'<rect class="{haloed(GRINDING_VIAL_TONE)}" x="{left}" y="{top}" width="{wide}" height="{tall}" rx="{corner}"/>'
    return f'<path class="{outlined(GRINDING_VIAL_TONE)}" d="{VIAL_OUTLINE}"/>' + code_plate(*VIAL_CODE, GRINDING_VIAL_TONE, bearer="grinding-vial") + rim


def vial_cap():
    """Returns the snap cap of the grinding vial in the units of the vial, shut on its mouth."""
    left, top, wide, tall, corner = VIAL_CAP
    return f'<rect class="{haloed(GRINDING_VIAL_TONE)}" x="{left}" y="{top}" width="{wide}" height="{tall}" rx="{corner}"/>'


def vial_strap(shut=False):
    """Returns the strap that holds the cap of the grinding vial in the units of the vial, as it lies while the cap is swung back or as it bends while the cap is shut."""
    return f'<path class="{lined(GRINDING_VIAL_TONE)}" d="{VIAL_STRAP_SHUT if shut else VIAL_STRAP}"/>'


def grinding_vial():
    """Returns the open grinding vial in its own units, drawn over what it holds, with its code on its side below where its rack holds it, its rim and its snap cap swung back on its strap."""
    return vial_body() + vial_strap() + group(vial_cap(), f"rotate({VIAL_SWING} {point(VIAL_HINGE)})")


@made
def pan_rack(reach=PAN_RACK[1] - 4, half=PAN_RACK[0], away=PAN_RACK_POSTS[0]):
    """Returns the rack that hangs a vial over the pan of the balance, about the middle of its foot, as its two posts with its lower plate, which stand behind the vial, and its upper plate, which stands in front of the vial behind a paper outline. The posts reach up to a height above the foot, and stand a distance away from the middle of plates that reach half their width to either side."""
    _, tall, upper, lower = PAN_RACK
    _, wide = PAN_RACK_POSTS
    posts = "".join(f'<rect class="ink" x="{number(side * away - wide / 2)}" y="{number(-reach)}" width="{wide}" height="{number(reach - 2)}"/>' for side in (-1, 1))
    behind = posts + f'<rect class="ink" x="{-half}" y="{-lower}" width="{2 * half}" height="{lower}" rx="4"/>'
    return behind, f'<rect class="mass" x="{-half}" y="{-tall}" width="{2 * half}" height="{upper}" rx="4"/>'


def pair_rack():
    """Returns the rack that hangs two vials side by side on the bench, about the middle of its foot, as the pieces of `pan_rack`. Its seats lie where `PAIR_SEATS` states, across from its middle."""
    half, away = PAIR_RACK
    return pan_rack(half=half, away=away)


def extract_room(top):
    """Returns the inside of the wall of the extract vial, from a height down to its foot."""
    return f"M100 {top}L100 131.4L116.1 184.1L117.2 185.4L118.5 186.4L120 187L121.5 186.4L122.8 185.4L123.9 184.1L140 131.4L140 {top}Z"


@made
def extract_body():
    """Returns the extract vial without its cap and its strap in its own units, a short microtube drawn over what it holds, with its code on its side below where its rack holds it, and its rim."""
    left, top, wide, tall, corner = EXTRACT_RIM
    rim = f'<rect class="{haloed(EXTRACT_VIAL_TONE)}" x="{left}" y="{top}" width="{wide}" height="{tall}" rx="{corner}"/>'
    return f'<path class="{outlined(EXTRACT_VIAL_TONE)}" d="{EXTRACT_OUTLINE}"/>' + code_plate(*EXTRACT_CODE, EXTRACT_VIAL_TONE, bearer="extract-vial") + rim


def extract_cap():
    """Returns the snap cap of the extract vial in the units of the vial, shut on its mouth."""
    left, top, wide, tall, corner = EXTRACT_CAP
    return f'<rect class="{haloed(EXTRACT_VIAL_TONE)}" x="{left}" y="{top}" width="{wide}" height="{tall}" rx="{corner}"/>'


BEAKER = (54, 66)
WASTE_BEAKER = (90, 50)
BEAKER_LIP = (5, 4)
BEAKER_MARKS = (22, 14, 12)
REAGENT_BODY = (36, 52, 8)
REAGENT_NECK = (14, 12)
REAGENT_LABEL = (24, 18, -34)
TRAY = (104, 12, 6)
JAR = (40, 52)
JAR_LID = (38, 9, 3)
WAVES = (6, 16)
BUBBLES = ((-16, 4), (-6, 3), (6, 5), (16, 3))
AIR = (-20, 0, 20)
SONICATOR = (156, 60, 6, 10)
SONICATOR_UNIT = (176, 42, 6, 8)
SHIMMER = (16, 5)
DROPLET = 1.4
RISING_BUBBLE = 2


def beaker_room(top, size=BEAKER):
    """Returns the inside of the wall of a beaker of a size about the middle of its foot, from a height down to its floor."""
    half, floor = size[0] / 2 - STROKE / 2, -STROKE / 2
    return f"M{number(-half)} {number(top)}L{number(-half)} {number(floor - CORNER)}Q{number(-half)} {number(floor)} {number(-half + CORNER)} {number(floor)}L{number(half - CORNER)} {number(floor)}Q{number(half)} {number(floor)} {number(half)} {number(floor - CORNER)}L{number(half)} {number(top)}Z"


@made
def beaker(size=BEAKER):
    """Returns a glass beaker of a size about the middle of its foot, open at its top with its lip turned out on the left, and the marks of its graduation on the right of its wall, the lowest `BEAKER_MARKS[0]` above its foot, the next each `BEAKER_MARKS[1]` higher, up to `BEAKER_MARKS[2]` under its rim."""
    half, tall = size[0] / 2, size[1]
    out, up = BEAKER_LIP
    lowest, apart, clear = BEAKER_MARKS
    wall = f"M{number(-half - out)} {number(-tall - up)}L{number(-half)} {number(-tall)}L{number(-half)} 0L{number(half)} 0L{number(half)} {number(-tall)}"
    marks = "".join(f'<path class="light" d="M{number(half - 12)} {-height}H{number(half - 4)}"/>' for height in range(lowest, tall - clear + 1, apart))
    return f'<path class="shell" d="{wall}"/>' + marks


def reagent_room(top):
    """Returns the inside of the wall of the reagent bottle about the middle of its foot, from a height down its neck to its floor."""
    wide, tall, shoulder = REAGENT_BODY
    neck, _ = REAGENT_NECK
    half, throat, floor, body = wide / 2 - STROKE / 2, neck / 2 - STROKE / 2, -STROKE / 2, -tall + STROKE / 2
    return f"M{number(-throat)} {number(top)}L{number(-throat)} {number(body)}L{number(-half)} {number(body + shoulder)}L{number(-half)} {number(floor)}L{number(half)} {number(floor)}L{number(half)} {number(body + shoulder)}L{number(throat)} {number(body)}L{number(throat)} {number(top)}Z"


def reagent_mouth():
    """Returns the height of the mouth of the reagent bottle above the middle of its foot."""
    return -REAGENT_BODY[1] - REAGENT_NECK[1]


@made
def reagent_bottle():
    """Returns the glass reagent bottle about the middle of its foot, its body under a shoulder and a short open neck, with the label on its front."""
    wide, tall, shoulder = REAGENT_BODY
    half, throat, mouth = wide / 2, REAGENT_NECK[0] / 2, reagent_mouth()
    wall = f"M{number(-throat)} {number(mouth)}L{number(-throat)} {number(-tall)}L{number(-half)} {number(-tall + shoulder)}L{number(-half)} 0L{number(half)} 0L{number(half)} {number(-tall + shoulder)}L{number(throat)} {number(-tall)}L{number(throat)} {number(mouth)}"
    label_wide, label_tall, label_top = REAGENT_LABEL
    label = f'<rect class="mass" x="{number(-label_wide / 2)}" y="{label_top}" width="{label_wide}" height="{label_tall}" rx="2"/>'
    return f'<path class="shell" d="{wall}"/>' + label


def tray_room():
    """Returns the inside of the open steel tray about the middle of its foot, from high above its rim down to its floor."""
    wide, tall, slope = TRAY
    half, floor = wide / 2 - STROKE / 2, -STROKE / 2
    return f"M{number(-half)} {-4 * tall}L{number(-half)} {-tall}L{number(-half + slope)} {number(floor)}L{number(half - slope)} {number(floor)}L{number(half)} {-tall}L{number(half)} {-4 * tall}Z"


@made
def tray():
    """Returns the open steel tray about the middle of its foot, a shallow pan whose sides slope out to its rim."""
    wide, tall, slope = TRAY
    half = wide / 2
    return f'<path class="shell" d="M{number(-half)} {-tall}L{number(-half + slope)} 0L{number(half - slope)} 0L{number(half)} {-tall}"/>'


def jar_room():
    """Returns the inside of the jar of clean beads about the middle of its foot, from high above its mouth down to its floor."""
    wide, tall = JAR
    half, floor = wide / 2 - STROKE / 2, -STROKE / 2
    return f"M{number(-half + 4)} {-2 * tall}L{number(-half + 4)} {-tall + 4}L{number(-half)} {-tall + 14}L{number(-half)} {number(floor)}L{number(half)} {number(floor)}L{number(half)} {-tall + 14}L{number(half - 4)} {-tall + 4}L{number(half - 4)} {-2 * tall}Z"


@made
def jar():
    """Returns the glass jar of clean beads about the middle of its foot, a wide mouth over its shoulders."""
    wide, tall = JAR
    half = wide / 2
    wall = f"M{number(-half + 4)} {-tall}L{number(-half + 4)} {-tall + 4}L{number(-half)} {-tall + 14}L{number(-half)} 0L{number(half)} 0L{number(half)} {-tall + 14}L{number(half - 4)} {-tall + 4}L{number(half - 4)} {-tall}"
    return f'<path class="shell" d="{wall}"/>'


@made
def jar_lid():
    """Returns the lid of the jar of clean beads shut on its mouth, about the left end of its lower edge, where it hinges."""
    wide, tall, corner = JAR_LID
    return f'<rect class="mass" x="0" y="{-tall}" width="{wide}" height="{tall}" rx="{corner}"/>'


def soap_bubbles():
    """Returns the bubbles of the detergent about the middle of its surface, each sitting on it."""
    return "".join(f'<circle class="light" cx="{across}" cy="{-radius}" r="{radius}"/>' for across, radius in BUBBLES)


def water_waves():
    """Returns the two paper lines that mark clear water about the middle of its surface, each a row of waves under it."""
    half = BEAKER[0] / 2 - STROKE

    def row(below):
        step = half / 2
        crests = "".join(f"Q{number(-half + step * (index + 0.5))} {below + (-3 if index % 2 == 0 else 3)} {number(-half + step * (index + 1))} {below}" for index in range(4))
        return f'<path class="light" d="M{number(-half)} {below}{crests}"/>'

    return "".join(row(below) for below in WAVES)


def warm_air():
    """Returns the wavy lines of warm air that rise over the tray about the middle of its foot."""
    return "".join(f'<path class="light" d="M{across} -22Q{across - 4} -28 {across} -34Q{across + 4} -40 {across} -46"/>' for across in AIR)


def sonicator_room(top):
    """Returns the inside of the basin of the ultrasonic bath about the middle of its floor, from a height down to its floor."""
    wide, _, _, corner = SONICATOR
    half, floor, inner = wide / 2 - STROKE / 2, -STROKE / 2, corner - STROKE / 2
    return f"M{number(-half)} {number(top)}L{number(-half)} {number(floor - inner)}Q{number(-half)} {number(floor)} {number(-half + inner)} {number(floor)}L{number(half - inner)} {number(floor)}Q{number(half)} {number(floor)} {number(half)} {number(floor - inner)}L{number(half)} {number(top)}Z"


@made
def sonicator():
    """Returns the ultrasonic bath about the middle of the floor of its basin, an open steel basin with its rim turned out set on the unit under it, whose front holds the grille of its generator and its knob."""
    wide, deep, lip, corner = SONICATOR
    unit_wide, unit_tall, gap, unit_corner = SONICATOR_UNIT
    half, unit_half, unit_top = wide / 2, unit_wide / 2, gap
    basin = f"M{number(-half - lip)} {-deep - 4}L{number(-half)} {-deep}L{number(-half)} {-corner}Q{number(-half)} 0 {number(-half + corner)} 0L{number(half - corner)} 0Q{number(half)} 0 {number(half)} {-corner}L{number(half)} {-deep}L{number(half + lip)} {-deep - 4}"
    feet = "".join(f'<rect class="ink" x="{number(left)}" y="{unit_top + unit_tall - 4}" width="16" height="10" rx="2"/>' for left in (-unit_half + 14, unit_half - 30))
    unit = f'<rect class="ink" x="{number(-unit_half)}" y="{unit_top}" width="{unit_wide}" height="{unit_tall}" rx="{unit_corner}"/>'
    grille = "".join(f'<path class="cut" d="M{number(-unit_half + 18)} {height}H{number(-unit_half + 70)}"/>' for height in (unit_top + 16, unit_top + 24))
    knob = f'<circle class="hole" cx="{number(unit_half - 30)}" cy="{unit_top + 21}" r="8"/>'
    return feet + unit + grille + knob + f'<path class="shell" d="{basin}"/>'


def bath_ripples(rising):
    """Returns the outline of the rippled surface of the liquid of the ultrasonic bath about the middle of its surface, from wall to wall, the first crest rising or falling, the two alternating as the bath runs, and the half width it spans."""
    count, height = SHIMMER
    half = SONICATOR[0] / 2 - STROKE / 2
    step = 2 * half / count
    crests = "".join(f"Q{number(-half + step * (index + 0.5))} {number(-height if (index % 2 == 0) == rising else height)} {number(-half + step * (index + 1))} 0" for index in range(count))
    return f"M{number(-half)} 0{crests}", half


def rising_bubble():
    """Returns a bubble of cavitation about its middle, a paper ring that rises through the liquid."""
    return f'<circle class="fine" cx="0" cy="0" r="{RISING_BUBBLE}"/>'


def extract_strap():
    """Returns the strap that holds the cap of the extract vial in the units of the vial, as it bends while the cap is shut."""
    return f'<path class="{lined(EXTRACT_VIAL_TONE)}" d="{EXTRACT_STRAP_SHUT}"/>'


@made
def pipette_button():
    """Returns the button of the micropipette with its rod, up, about the middle of its top. The rod goes down into the grip."""
    return "".join(f'<rect class="ink" x="{left}" y="{top}" width="{wide}" height="{tall}" rx="{corner}"/>' for left, top, wide, tall, corner in PIPETTE_BUTTON)


@made
def pipette_grip():
    """Returns the grip of the micropipette with its finger rest and the window of its volume, in the units of its button."""
    left, top, wide, tall, corner = PIPETTE_WINDOW
    window = f'<rect class="hole" x="{left}" y="{top}" width="{wide}" height="{tall}" rx="{corner}"/>'
    digits = "".join(f'<path class="cut" d="M{left + 5} {height}H{left + wide - 5}"/>' for height in PIPETTE_DIGITS)
    return f'<path class="ink" d="{PIPETTE_GRIP}"/>' + window + digits


def pipette_tip():
    """Returns the see-through tip of the micropipette, in the units of its button, drawn over what it holds."""
    return f'<path class="light" d="{PIPETTE_CONE}"/>'


@made
def pipette_shaft():
    """Returns the shaft of the micropipette, which carries the tip, in the units of its button."""
    return f'<path class="ink" d="{PIPETTE_SHAFT}"/>'


def pipette_dose():
    """Returns the box of what a full tip of the micropipette holds, in the units of its button, as its left, its top, its width and its height."""
    across, down = PIPETTE_TIP
    return (across - 10, down - PIPETTE_HOLDS, 20, PIPETTE_HOLDS)


@made(pointed=True)
def tweezers():
    """Returns tweezers closed on a piece of the dried sample, their tips at the origin and their handle above."""
    long, gap, prong = TWEEZERS
    far = gap + prong
    return f'<path class="mass" d="M{-far} 0L-7.5 {16 - long}Q-8.5 {-long} 0 {-long}Q8.5 {-long} 7.5 {16 - long}L{far} 0L{gap} 0L1 {24 - long}Q0 {20 - long} -1 {24 - long}L{-gap} 0Z"/>'


def vial_foot():
    """Returns where the foot of the vial hangs in the frame, over the pan that rests under the rack."""
    return (PAN_TOP[0], PAN_TOP[1] + PAN_RESTS - VIAL_HANGS)


def hung(place):
    """Returns where a place of the drawing of the vial lies in the frame while the vial hangs in its rack."""
    return tuple(foot + VIAL_SIZE * (there - drawn) for foot, there, drawn in zip(vial_foot(), place, VIAL_FOOT))


BALL = 6
BALL_GLINT = "M-3 -0.9Q-2.4 -3.2 0 -3.3"


def steel_ball_disc():
    """Returns the ink disc of a steel ball about its middle, over a paper border half of `BALL_EDGE` wide."""
    return f'<circle class="ball" cx="0" cy="0" r="{BALL}"/>'


def steel_ball_glint():
    """Returns the short glint of a steel ball about the middle of the ball, where the daylight of the upper left falls on it."""
    return f'<path class="fine" d="{BALL_GLINT}"/>'


def steel_ball():
    """Returns a steel ball about its middle, an ink disc with one short glint."""
    return steel_ball_disc() + steel_ball_glint()


def powder_grain():
    """Returns a grain of the ground sample about its middle, with no outline, so that the grains of a heap show as one mass."""
    return f'<circle class="ink" cx="0" cy="0" r="{POWDER_GRAIN}"/>'


MILL = (44, 172, 152, 50)
MILL_KEY = ((66, 197), 7)
MILL_CODE = (88, 184, 26)
MILL_GRILLE = (146, 180, (189, 197, 205))
MILL_PLATE = (62, 10, 5)
MILL_POST = (16, 30)
MILL_HOOD = (74, 156, 40)
MILL_BAR = (54, 8, 4)


def mill(tone="ink"):
    """Returns the base of the mill seen from the front with its plate and its hood away, its feet, its key, its code plate and its grille."""
    left, top, wide, tall = MILL
    (across, down), radius = MILL_KEY
    start, end, heights = MILL_GRILLE
    feet = "".join(f'<rect class="{tone}" x="{left + inset}" y="{top + tall - 4}" width="16" height="10" rx="2"/>' for inset in (12, wide - 28))
    body = f'<rect class="{tone}" x="{left}" y="{top}" width="{wide}" height="{tall}" rx="10"/>'
    key = f'<circle class="hole" cx="{across}" cy="{down}" r="{radius}"/>'
    grille = "".join(f'<path class="cut" d="M{start} {height}H{end}"/>' for height in heights)
    return feet + body + key + grille + code_plate(*MILL_CODE, tone, bearer="mill")


@made
def mill_plate():
    """Returns the plate the mill shakes on its post, about the middle of its top. A paper outline parts the plate from what stands on it, and the base hides the foot of the post."""
    half, thick, corner = MILL_PLATE
    wide, tall = MILL_POST
    post = f'<rect class="ink" x="{number(-wide / 2)}" y="{thick - 2}" width="{wide}" height="{tall}"/>'
    return post + f'<rect class="mass" x="{-half}" y="0" width="{2 * half}" height="{thick}" rx="{corner}"/>'


def mill_hood():
    """Returns the see-through hood of the mill, open below, about the middle of its mouth."""
    half, tall, corner = MILL_HOOD
    return f'<path class="shell" d="M{-half} 0L{-half} {corner - tall}Q{-half} {-tall} {corner - half} {-tall}L{half - corner} {-tall}Q{half} {-tall} {half} {corner - tall}L{half} 0"/>'


def bar_rests():
    """Returns how high above the foot of its rack the bar of the mill lies on the cap of the vial that hangs there, one unit into the cap."""
    return VIAL_HANGS + VIAL_SIZE * (VIAL_FOOT[1] - VIAL_CAP[1]) - 1


@made
def mill_rack():
    """Returns the rack that hangs a vial over the plate of the mill, the rack of the balance with posts that reach up to the bar that rides down them, as what stands behind the vial and what stands in front of it."""
    return pan_rack(bar_rests() + MILL_BAR[1] - 2)


def mill_bar():
    """Returns the bar that clamps the cap of the vial in the mill, about the middle of its lower edge. A paper outline parts it from the cap and the posts it is drawn over."""
    half, thick, corner = MILL_BAR
    return f'<rect class="mass" x="{-half}" y="{-thick}" width="{2 * half}" height="{thick}" rx="{corner}"/>'


CENTRIFUGE_LEAN = 45
CENTRIFUGE_SEAT = (135, 24)
CENTRIFUGE_BORE = 23
CENTRIFUGE_ROTOR = 166
CENTRIFUGE_BOWL = (180, 192)
CENTRIFUGE_FLOOR = (14, 58)
CENTRIFUGE_RIM = 134
CENTRIFUGE_CUT_CODE = (-178, 23, 26)
CENTRIFUGE_GRILLE = (114, 174, (26, 36, 46))


def blunt(corners, radius):
    """Returns the closed outline through corners, each rounded off over a radius along both of its sides."""
    drawn = ""
    for index, corner in enumerate(corners):
        ends = []
        for other in (corners[index - 1], corners[(index + 1) % len(corners)]):
            away = (other[0] - corner[0], other[1] - corner[1])
            share = radius / math.hypot(*away)
            ends.append((corner[0] + share * away[0], corner[1] + share * away[1]))
        drawn += f"{'L' if index else 'M'}{point(ends[0])}Q{point(corner)} {point(ends[1])}"
    return drawn + "Z"


def slot(first, second, half):
    """Returns the outline of a slot with round ends, a half-width about the line between two places."""
    away = (second[0] - first[0], second[1] - first[1])
    share = half / math.hypot(*away)
    side = (-share * away[1], share * away[0])
    corners = [(first[0] + side[0], first[1] + side[1]), (first[0] - side[0], first[1] - side[1]), (second[0] - side[0], second[1] - side[1]), (second[0] + side[0], second[1] + side[1])]
    return f"M{point(corners[0])}A{half} {half} 0 0 1 {point(corners[1])}L{point(corners[2])}A{half} {half} 0 0 1 {point(corners[3])}Z"


def centrifuge_lean():
    """Returns the sine and the cosine of the lean of the bores of the centrifuge from the upright."""
    lean = math.radians(CENTRIFUGE_LEAN)
    return math.sin(lean), math.cos(lean)


def centrifuge_along(reach, side=1):
    """Returns the place a reach up the axis of a bore from the seat of its vial, right of the axis of the rotor or left of it, in the rotor cut open about the foot of its axis."""
    sine, cosine = centrifuge_lean()
    across, raised = CENTRIFUGE_SEAT
    return (side * (across - reach * sine), -raised - reach * cosine)


def centrifuge_place(reach):
    """Returns how far from the axis of the rotor seen from above the place lies that is a reach up the axis of a bore from the seat of its vial."""
    return centrifuge_along(reach)[0]


@made
def centrifuge_rotor():
    """Returns the rotor of the centrifuge cut open from the front about the foot of its axis, a block on its spindle with two bores that lean towards the axis, each round under the foot of the vial it holds."""
    sine, cosine = centrifuge_lean()
    across, raised = CENTRIFUGE_SEAT
    shoulder, edge = CENTRIFUGE_BORE + 12, CENTRIFUGE_ROTOR + 3
    flank = (across + shoulder * cosine, -raised - shoulder * sine)
    rim = (edge, flank[1] + (edge - flank[0]) * cosine / sine)
    crown = (flank[0] - 77 * sine, flank[1] - 77 * cosine)
    valley = (crown[0] - 2 * shoulder * cosine, crown[1] + 2 * shoulder * sine)
    half = [(edge, 3), rim, crown, valley]
    body = f'<path class="ink" d="{blunt(half + [(-place[0], place[1]) for place in reversed(half)], 3)}"/>'
    bores = "".join(f'<path class="hole" d="{slot(centrifuge_along(15, side), centrifuge_along(96, side), CENTRIFUGE_BORE)}"/>' for side in (1, -1))
    hub = f'<rect class="ink" x="-16" y="{number(valley[1] - 14)}" width="32" height="16" rx="5"/>'
    return f'<rect class="ink" x="-8" y="-2" width="16" height="{CENTRIFUGE_FLOOR[0] + 2}"/>' + body + bores + hub


@made
def centrifuge_bowl():
    """Returns the body of the centrifuge cut open from the front about the foot of the axis of its rotor, the walls and the floor of its bowl over its base, with its code plate and its grille."""
    inner, outer = CENTRIFUGE_BOWL
    floor, base = CENTRIFUGE_FLOOR
    top = -CENTRIFUGE_RIM
    wall = (
        f"M{-outer} {top}L{-outer} {base - 12}Q{-outer} {base} {-outer + 12} {base}L{outer - 12} {base}Q{outer} {base} {outer} {base - 12}L{outer} {top}"
        f"L{inner} {top}L{inner} {floor - 8}Q{inner} {floor} {inner - 8} {floor}L{-inner + 8} {floor}Q{-inner} {floor} {-inner} {floor - 8}L{-inner} {top}Z"
    )
    start, end, heights = CENTRIFUGE_GRILLE
    grille = "".join(f'<path class="cut" d="M{start} {height}H{end}"/>' for height in heights)
    return f'<path class="ink" d="{wall}"/>' + code_plate(*CENTRIFUGE_CUT_CODE, bearer="centrifuge") + grille


def centrifuge_lid():
    """Returns the lid of the centrifuge cut open from the front, shut on the rim of the bowl, about the foot of the axis of the rotor."""
    inner, outer = CENTRIFUGE_BOWL
    top = -CENTRIFUGE_RIM
    plate = f'<rect class="ink" x="{-outer - 8}" y="{top - 18}" width="{2 * outer + 16}" height="16" rx="6"/>'
    step = f'<rect class="ink" x="{-inner + 4}" y="{top - 4}" width="{2 * inner - 8}" height="8" rx="2"/>'
    return plate + step + f'<rect class="hole" x="-24" y="{top - 13}" width="48" height="5" rx="2.5"/>'


def centrifuge_top():
    """Returns the body of the centrifuge from above about the axis of its rotor, its bowl open."""
    inner, outer = CENTRIFUGE_BOWL
    body = f'<rect class="ink" x="{-outer - 6}" y="{-outer - 6}" width="{2 * outer + 12}" height="{2 * outer + 12}" rx="40"/>'
    return body + f'<circle class="hole" cx="0" cy="0" r="{inner}"/>'


def centrifuge_top_rotor():
    """Returns the rotor of the centrifuge from above about its axis, with the mouths of its eight bores."""
    mouth, across = centrifuge_place(70), CENTRIFUGE_BORE * centrifuge_lean()[0]
    mouths = ""
    for index in range(8):
        turn = math.radians(45 * index)
        ends = [(math.cos(turn) * (mouth + side * across), math.sin(turn) * (mouth + side * across)) for side in (1, -1)]
        radii = f"{number(across)} {CENTRIFUGE_BORE} {45 * index}"
        mouths += f'<path class="hole" d="M{point(ends[0])}A{radii} 1 0 {point(ends[1])}A{radii} 1 0 {point(ends[0])}Z"/>'
    hub = '<circle class="hole" cx="0" cy="0" r="20"/><circle class="ink" cx="0" cy="0" r="11"/>'
    return f'<circle class="ink" cx="0" cy="0" r="{CENTRIFUGE_ROTOR}"/>' + mouths + hub


def centrifuge_cover():
    """Returns the lid of the centrifuge from above about the axis of the rotor, shut and seen through, its edge inside the bowl and its handle."""
    edge = CENTRIFUGE_BOWL[0] - 6
    return f'<circle class="light" cx="0" cy="0" r="{edge}"/><rect class="mass" x="-30" y="{edge - 18}" width="60" height="14" rx="6"/>'


@made
def vial_top():
    """Returns the shut grinding vial from above about the middle of its cap, at the size of the vial, with the strap of the cap on its right. The strap runs on under the cap, which hides where it ends."""
    radius = VIAL_SIZE * VIAL_CAP[2] / 2
    reach = radius - 3
    strap = f'<path class="{haloed(GRINDING_VIAL_TONE)}" d="M{number(reach)} -9Q{number(radius + 13)} 0 {number(reach)} 9L{number(reach - 8)} 9L{number(reach - 8)} -9Z"/>'
    return strap + f'<circle class="{haloed(GRINDING_VIAL_TONE)}" cx="0" cy="0" r="{number(radius)}"/>'


DISPENSER_SIZE = 0.92
DISPENSER_FOOT = (98, 220)
DISPENSER_BOTTLE = "M52 134Q52 120 66 118L80 112L80 100L116 100L116 112L130 118Q144 120 144 134L144 210Q144 220 134 220L62 220Q52 220 52 210Z"
DISPENSER_LEVEL = "M60 166L136 166"
DISPENSER_CODE = (84, 176, 28)
DISPENSER_SPOUT = "M122 90L198 90Q206 90 206 98L206 112"
DISPENSER_TIP = (206, 112)
DISPENSER_INTAKE = (98, 208)
DISPENSER_HEAD = (74, 80, 48, 22, 5)
DISPENSER_GLASS = (78, 118, 84, 16)
DISPENSER_PISTON = (("ink", 82, -9, 32, 9, 2), ("ink", 95, -52, 6, 46, 0), ("mass", 80, -58, 36, 12, 5))
DISPENSER_FRAME = (150, 222)


def dispenser_place(place):
    """Returns where a place of the form of the dispenser lies in its drawing, about the middle of the foot of the bottle."""
    return tuple(DISPENSER_SIZE * (there - foot) for there, foot in zip(place, DISPENSER_FOOT))


def dispenser_outline(outline):
    """Returns a path of the form of the dispenser in the units of its drawing."""
    return re.sub(r"(-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?)", lambda found: point(dispenser_place((float(found.group(1)), float(found.group(2))))), outline)


def dispenser_focus():
    """Returns the middle of the frame that shows the dispenser with the vial under its spout, in the units of the drawing of the dispenser. The frame holds the tip of the spout across and the foot of the bottle down where `DISPENSER_FRAME` states."""
    across, down = DISPENSER_FRAME
    return (dispenser_place(DISPENSER_TIP)[0] - across + TILE / 2, TILE / 2 - down)


def vial_holds(share):
    """Returns the area in the square units of the vial that a liquid covers when it stands at a share of the depth of the vial."""
    mouth, foot = VIAL_DEPTH
    level = foot - share * (foot - mouth)
    room = corners(VIAL_ROOM)
    wet = []
    for here, there in zip(room, room[1:] + room[:1]):
        if here[1] >= level:
            wet.append(here)
        if (here[1] >= level) != (there[1] >= level):
            along = (level - here[1]) / (there[1] - here[1])
            wet.append((here[0] + along * (there[0] - here[0]), level))
    return abs(sum(here[0] * there[1] - there[0] * here[1] for here, there in zip(wet, wet[1:] + wet[:1]))) / 2


def dispenser_dose():
    """Returns the box of the dose in the cylinder of the dispenser, in the units of its drawing, as its left, its top, its width and its height. The dose covers what the ethanol covers in the vial at the size the vial is shown, between the walls of the cylinder and over the paper outline of the head."""
    left, right = (dispenser_place((wall, 0))[0] for wall in DISPENSER_GLASS[:2])
    floor = dispenser_place(DISPENSER_HEAD[:2])[1] - CUT
    wide = right - left - STROKE
    tall = VIAL_SIZE**2 * vial_holds(ETHANOL_SHARE) / wide
    return (left + STROKE / 2, floor - tall, wide, tall)


def dispenser_block(tone, left, top, wide, tall, corner):
    """Returns a rectangle of the form of the dispenser in the units of its drawing, its top at a height of the drawing."""
    wide, tall, corner = (number(DISPENSER_SIZE * side) for side in (wide, tall, corner))
    return f'<rect class="{tone}" x="{number(dispenser_place((left, 0))[0])}" y="{number(top)}" width="{wide}" height="{tall}" rx="{corner}"/>'


@made
def dispenser_bottle():
    """Returns the ethanol bottle of the dispenser about the middle of its foot."""
    return f'<path class="ink" d="{dispenser_outline(DISPENSER_BOTTLE)}"/>'


def dispenser_ethanol():
    """Returns the box of the ethanol in the bottle, from wall to wall and from its level down to the foot, as its left, its top, its width and its height."""
    walls = [across for across, _ in corners(DISPENSER_BOTTLE)]
    left, top = dispenser_place((min(walls), corners(DISPENSER_LEVEL)[0][1]))
    return (left, top, DISPENSER_SIZE * (max(walls) - min(walls)), -top)


def dispenser_level():
    """Returns the cut that shows the level of the ethanol in the bottle."""
    return f'<path class="cut" d="{dispenser_outline(DISPENSER_LEVEL)}"/>'


def dispenser_code():
    """Returns the code plate of the bottle."""
    left, top, size = DISPENSER_CODE
    left, top = (round(side, 2) for side in dispenser_place((left, top)))
    return code_plate(left, top, round(DISPENSER_SIZE * size, 2), bearer="ethanol-bottle")


def dispenser_spout():
    """Returns the spout of the dispenser, which reaches over the vial behind a paper outline."""
    spout = dispenser_outline(DISPENSER_SPOUT)
    return f'<path class="shell-halo" d="{spout}"/><path class="shell" d="{spout}"/>'


@made
def dispenser_glass():
    """Returns the see-through cylinder of the dispenser, open below where the head shuts it, with the room of the piston over the full dose."""
    left, right, ends, above = DISPENSER_GLASS
    top = number(dispenser_dose()[1] - DISPENSER_SIZE * above)
    (left, ends), right = (number(side) for side in dispenser_place((left, ends))), number(dispenser_place((right, 0))[0])
    return f'<path class="shell" d="M{left} {ends}L{left} {top}L{right} {top}L{right} {ends}"/>'


@made
def dispenser_plunger():
    """Returns the piston of the dispenser where it lies on the full dose, with its rod and its handle."""
    surface = dispenser_dose()[1]
    return "".join(dispenser_block(tone, left, surface + DISPENSER_SIZE * above, wide, tall, corner) for tone, left, above, wide, tall, corner in DISPENSER_PISTON)


def dispenser_head():
    """Returns the head of the dispenser, which shuts the cylinder from below and carries the spout, behind a paper outline."""
    left, top, wide, tall, corner = DISPENSER_HEAD
    return dispenser_block("mass", left, dispenser_place((0, top))[1], wide, tall, corner)


WIPE_BEND = STROKE / 2 + CORNER
WIPE_SHEET = rounded("M-10 -33L14 -33Q22 -33 22 -25L22 3Q22 11 14 11L-14 11Q-22 11 -22 3L-22 -21Z", WIPE_BEND)
# The ear ends where the rounded edge of the sheet passes the two corners it is folded from.
WIPE_EAR = "M-10 -32.37L-10 -21L-21.37 -21"
WIPE_FOLDED = (44, 22)
WIPE_LAP = WIPE_BEND + FOLD_LAP
WASH_BODY = "M-20 -25L-12 -37L12 -37L20 -25L20 31Q20 37 14 37L-14 37Q-20 37 -20 31Z"
WASH_SPOUT = "M0 -47L0 -53Q0 -63 -9.86 -61.36L-42 -56"
WASH_MOUTH = (-42, -56)
DROP = "M0 -7C3 -2 5 0 5 3C5 5.76 2.76 8 0 8C-2.76 8 -5 5.76 -5 3C-5 0 -3 -2 0 -7Z"


def wipe_fold():
    """Returns the middle of the line the piece of paper folds onto, the upper edge of the half that stays."""
    return (0, -WIPE_FOLDED[1] / 2)


@made
def wipe(moving=None, key=""):
    """Returns the piece of paper that cleans a blade, a sheet with one corner turned down, about the middle of its lower half. That half is drawn as the paper folded in two, with an outline of its own. The upper half is the `flap`, which `moving` wraps by that name and which closes onto the fold line. The flap is the whole sheet cut a little below the fold line, so it laps over the upper edge of the folded paper and the open sheet shows no line where it folds. Its fill and its halo are cut a little above its outline, since a clip whose edge is smoothed lets them show through the outline along that edge. Its clip paths are named after it behind a key, which tells two sheets of one document apart."""
    moving = moving or (lambda name, drawing: drawing)
    wide, tall = WIPE_FOLDED
    place = f'x="{number(-wide / 2)}" y="{number(-tall / 2)}" width="{wide}" height="{tall}" rx="{number(WIPE_BEND)}"'
    folded = f'<rect class="hole" {place}/><rect class="shell-halo" {place}/><rect class="shell" {place}/>'

    def clipped(name, lap, drawing):
        """Returns a drawing of the sheet cut a lap below the fold line, behind the clip path that cuts it."""
        outline = f'<clipPath id="{key}{name}"><rect x="{-FOLD_REACH}" y="{-FOLD_REACH}" width="{2 * FOLD_REACH}" height="{number(FOLD_REACH + wipe_fold()[1] + lap)}"/></clipPath>'
        return f'{outline}<g clip-path="url(#{key}{name})">{drawing}</g>'

    under = clipped("flap-under", WIPE_LAP - FOLD_TRIM, f'<path class="hole" d="{WIPE_SHEET}"/><path class="shell-halo" d="{WIPE_SHEET}"/>')
    over = clipped("flap", WIPE_LAP, f'<path class="shell" d="{WIPE_SHEET}"/><path class="shell" d="{WIPE_EAR}"/>')
    return folded + moving("flap", under + over)


@made
def wash_bottle():
    """Returns a wash bottle about the middle of its body, a squeezable body under a cap with a bent spout that points down to the left, and its level cut across the body."""
    spout = f'<path class="shell-halo" d="{WASH_SPOUT}"/><path class="shell" d="{WASH_SPOUT}"/>'
    body = f'<path class="mass" d="{WASH_BODY}"/><rect class="mass" x="-13" y="-47" width="26" height="12" rx="3"/>'
    return spout + body + '<path class="cut" d="M-13 -3H13"/>'


def drop():
    """Returns a drop of a liquid about its middle, its point above."""
    return f'<path class="mass" d="{DROP}"/>'


SAPLING_SCALE = 0.85
SAPLING_POCKET = (0.8, (54, 30))
SAPLING_HOME = (52, 176)


def sapling_frames():
    """Returns the four key poses of the scene that collects a whole sapling, which no tool cuts."""
    back, front = (scaled(layer, *SAPLING_POCKET) for layer in pocket("accent"))
    ground = scaled(SAPLING_MOUND, SAPLING_SCALE, SAPLING_HOME)
    crumbs = "".join(f'<circle class="ink" cx="{left}" cy="{top}" r="{radius}"/>' for left, top, radius in ((50, 150, 2.6), (62, 158, 2), (44, 162, 1.8)))

    def placed(foot, turn, lifted=True):
        return scaled(group(sapling(lifted=lifted), f"rotate({turn})"), SAPLING_SCALE, foot)

    return [
        ("filter waits beside the sapling", back + front + placed(SAPLING_HOME, 0, False)),
        ("sapling lifts out with its roots", back + front + ground + crumbs + placed((58, 118), 8)),
        ("sapling drops in whole", ground + back + placed((148, 100), -6) + front),
        ("rest and confirm", ground + back + placed((150, 126), 4) + front + check((214, 58), 15)),
    ]


# The box that the plant in the ground paints while it bears its right leaf, in its own units.
PLANT_BOX = (60, 55, 204, 210)
VIEW_MARGINS = (6, 8)
VIEW_ARM = 18
# Where the brackets of a viewfinder wait. Their ink stays outside the frame while a join draws the scene at half size with its strokes kept at their width.
VIEW_AWAY = (-10, -10, TILE + 10, TILE + 10)
GLINT_RADIUS = 13
GLINT_INSET = 23
PICTURE = 0.3
PICTURE_MARGIN = 5
CARD_CORNER = 6
CARD_GAP = 5
CARD_TILT = -6
CHECK_MARK = (214, 104)
CHECK_SIZE = 15


def bracket(arm=VIEW_ARM):
    """Returns the top left bracket of a viewfinder, its corner at the origin."""
    return f'<path class="shell" d="M0 {arm}L0 0L{arm} 0"/>'


def view_corners(box):
    """Returns the corners of a box from the top left one clockwise, the order in which a bracket turns by quarters."""
    left, top, right, bottom = box
    return ((left, top), (right, top), (right, bottom), (left, bottom))


def viewfinder(box, arm=VIEW_ARM):
    """Returns the four brackets of a viewfinder at the corners of a box."""
    return "".join(group(bracket(arm), f"translate({point(corner)}) rotate({90 * index})") for index, corner in enumerate(view_corners(box)))


def plant_view():
    """Returns the box a viewfinder closes on around the whole plant where the cut of a leaf opens on it, as the centre lines of its strokes."""
    corner = STAGINGS["leaf"].corner
    (left, top), (right, bottom) = framed(PLANT_BOX[:2], corner), framed(PLANT_BOX[2:], corner)
    return (left - VIEW_MARGINS[0], top - VIEW_MARGINS[1], right + VIEW_MARGINS[0], bottom + VIEW_MARGINS[1])


def glint_place(view, share=1):
    """Returns where the glint of a photograph pops, inside the top right corner of its viewfinder, as far in as its share of the full glint."""
    return (view[2] - GLINT_INSET * share, view[1] + GLINT_INSET * share)


def glint(radius=GLINT_RADIUS):
    """Returns the exposure burst of the Photographing icon about the origin, as a mass in front of what it covers."""
    corners = []
    for quarter in range(4):
        turn = math.radians(90 * quarter - 90)
        corners.append((radius * math.cos(turn), radius * math.sin(turn)))
        turn += math.radians(45)
        corners.append((radius / 4 * math.sqrt(2) * math.cos(turn), radius / 4 * math.sqrt(2) * math.sin(turn)))
    return f'<path class="mass" d="M{"L".join(point(corner) for corner in corners)}Z"/>'


def card_size():
    """Returns the size of the card of a photograph along the centre line of its stroke, the picture of the plant and its margin inside."""
    return tuple(PICTURE * (PLANT_BOX[axis + 2] - PLANT_BOX[axis]) + 2 * PICTURE_MARGIN + STROKE for axis in (0, 1))


def card():
    """Returns the card of a photograph about the origin as its paper and its frame, paper inside one ink stroke with round corners."""
    across, upright = (side / 2 for side in card_size())
    bend = CARD_CORNER * 0.4477
    outline = ""
    for near, far in (((across, -upright), (0, 1)), ((across, upright), (-1, 0)), ((-across, upright), (0, -1)), ((-across, -upright), (1, 0))):
        back = (-far[1], far[0])
        start = (near[0] + back[0] * CARD_CORNER, near[1] + back[1] * CARD_CORNER)
        first = (near[0] + back[0] * bend, near[1] + back[1] * bend)
        second = (near[0] + far[0] * bend, near[1] + far[1] * bend)
        end = (near[0] + far[0] * CARD_CORNER, near[1] + far[1] * CARD_CORNER)
        outline += f"{'L' if outline else 'M'}{point(start)}C{point(first)} {point(second)} {point(end)}"
    outline += "Z"
    return f'<path class="shell-halo" d="{outline}"/><path class="hole" d="{outline}"/>', f'<path class="shell" d="{outline}"/>'


def picture(labelled=False):
    """Returns the picture of a photograph about the origin, the plant as the viewfinder holds it, shrunk with its strokes, with the name plate behind it when the plant is labelled."""
    center = tuple(-PICTURE * (PLANT_BOX[axis] + PLANT_BOX[axis + 2]) / 2 for axis in (0, 1))
    corner = STAGINGS["leaf"].corner
    plate = group(name_plate(), f"translate({point((LABEL_FOOT[0] - corner[0], LABEL_FOOT[1] - corner[1]))})") if labelled else ""
    return group(plate + scaled(plant("leaf"), CUT_SCALE), f"translate({point(center)}) scale({PICTURE / CUT_SCALE:.5f})")


def photograph(held=None):
    """Returns a photograph about the origin, its picture between the paper and the frame of its card, the picture of the plant unless another is held."""
    paper, frame = card()
    return paper + (held or picture()) + frame


def photograph_rest(view):
    """Returns where a photograph rests, midway between its viewfinder and the right edge of the frame and under the check."""
    return ((view[2] + STROKE / 2 + TILE) / 2, CHECK_MARK[1] + CHECK_SIZE + CARD_GAP + (card_size()[1] + STROKE) / 2)


def photograph_frames(standing, held, subject):
    """Returns the four key poses of the photograph of a subject that stands in the box of the plant, given as it stands at each of the four, with the picture its photograph holds."""
    view = plant_view()
    rest = photograph_rest(view)
    coming = tuple(away + (closed - away) * 0.4 for away, closed in zip(VIEW_AWAY, view))
    spark = group(glint(), f"translate({point(glint_place(view))})")
    landing = group(photograph(held), f"translate({point(rest)}) rotate({CARD_TILT})")
    resting = group(photograph(held), f"translate({point(rest)})")
    return [
        ("brackets come in from the frame corners", standing[0] + viewfinder(coming)),
        (f"brackets close on the {subject}, flash", standing[1] + viewfinder(view) + spark),
        ("photograph comes out and lands", standing[2] + viewfinder(view) + landing),
        ("brackets leave, rest and confirm", standing[3] + resting + check(CHECK_MARK, CHECK_SIZE)),
    ]


def photo_frames():
    """Returns the four key poses of the sample photo."""
    return photograph_frames([scaled(plant("leaf"), CUT_SCALE, STAGINGS["leaf"].corner)] * 4, picture(), "plant")


# The name plate of a labelled plant, in frame units, behind the plant of the sample photo and left of its stem. Its post is given by its width and its height over the foot, its plate by its width, its height and the bend of its corners, and each written line by its depth under the top of the plate and its length.
LABEL_FOOT = (36, 154)
LABEL_POST = (4, 24)
LABEL_SUNK = 2
LABEL_TUCKED = 3
LABEL_PLATE = (24, 15, 2.5)
LABEL_WRITTEN = ((5, 13), (10, 8))
LABEL_INSET = 5
LABEL_CLEAR = 3
LABEL_ARM = 9
LABEL_SHARE = 0.5
LABEL_HEIGHT = LABEL_POST[1] + LABEL_PLATE[1] - 1 + LABEL_SUNK


@made
def name_plate(tone="accent"):
    """Returns the name plate of a labelled plant about the foot of its post, a plate with round corners that bears two written lines. The post is sunk below the foot, so the mound it stands in hides its end, and runs up under the plate far enough that the plate hides its round corners."""
    half, rise = LABEL_POST[0] / 2, LABEL_POST[1]
    across, upright, bend = LABEL_PLATE[0] / 2, LABEL_PLATE[1], LABEL_PLATE[2]
    bottom = 1 - rise
    top = bottom - upright
    flat, near, eased = number(across - bend), number(across - 0.4 * bend), 0.4 * bend
    post = f'<path class="{tone}" d="M{number(-half)} {number(bottom - LABEL_TUCKED)}H{number(half)}V{number(LABEL_SUNK)}H{number(-half)}Z"/>'
    plate = (
        f'<path class="{tone}" d="M-{flat} {number(top)}H{flat}C{near} {number(top)} {number(across)} {number(top + eased)} {number(across)} {number(top + bend)}'
        f"V{number(bottom - bend)}C{number(across)} {number(bottom - eased)} {near} {number(bottom)} {flat} {number(bottom)}"
        f"H-{flat}C-{near} {number(bottom)} {number(-across)} {number(bottom - eased)} {number(-across)} {number(bottom - bend)}"
        f'V{number(top + bend)}C{number(-across)} {number(top + eased)} -{near} {number(top)} -{flat} {number(top)}Z"/>'
    )
    start = LABEL_INSET - across
    written = "".join(f"M{number(start)} {number(top + depth)}H{number(start + length)}" for depth, length in LABEL_WRITTEN)
    return post + plate + f'<path class="cut" d="{written}"/>'


def label_stake():
    """Returns the name plate where it stands in the frame. It is drawn before the plant, whose mound hides the end of its post."""
    return group(name_plate(), f"translate({point(LABEL_FOOT)})")


def label_shown():
    """Returns the box of the name plate that shows over the mound of the plant of the sample photo, in frame units."""
    corner = STAGINGS["leaf"].corner
    half, across = LABEL_POST[0] / 2, LABEL_PLATE[0] / 2
    hidden = framed((0, mound_top((LABEL_FOOT[0] - half - corner[0]) / CUT_SCALE)), corner)[1]
    return (LABEL_FOOT[0] - across, LABEL_FOOT[1] + 1 - LABEL_POST[1] - LABEL_PLATE[1], LABEL_FOOT[0] + across, hidden)


def label_view():
    """Returns the box the small viewfinder of the label photo closes on around the name plate, as the centre lines of its brackets."""
    left, top, right, bottom = label_shown()
    margin = LABEL_CLEAR + LIGHT / 2
    return (left - margin, top - margin, right + margin, bottom + margin)


def quarter(center, start, end):
    """Returns the curve of a quarter circle about a center, from the place a path stands on to another."""
    first = (start[0] + 0.5523 * (end[0] - center[0]), start[1] + 0.5523 * (end[1] - center[1]))
    second = (end[0] + 0.5523 * (start[0] - center[0]), end[1] + 0.5523 * (start[1] - center[1]))
    return f"C{point(first)} {point(second)} {point(end)}"


def fine_bracket(arm=LABEL_ARM):
    """Returns the top left bracket of a small viewfinder, its corner at the origin. It is a mass as thick as the light stroke with round ends, so a paper outline parts it from the ink it stands in front of."""
    half = LIGHT / 2
    low, far, corner = (0, arm), (arm, 0), (0, 0)
    outline = (
        f"M{point((-half, arm))}{quarter(low, (-half, arm), (0, arm + half))}{quarter(low, (0, arm + half), (half, arm))}"
        f"L{point((half, half))}L{point((arm, half))}{quarter(far, (arm, half), (arm + half, 0))}{quarter(far, (arm + half, 0), (arm, -half))}"
        f"L{point((0, -half))}{quarter(corner, (0, -half), (-half, 0))}Z"
    )
    return f'<path class="mass" d="{outline}"/>'


def fine_viewfinder(box, size=1.0):
    """Returns the four brackets of a small viewfinder at the corners of a box, each at a share of its size about its corner."""
    grown = f" scale({number(size)})" if size != 1 else ""
    return "".join(group(fine_bracket(), f"translate({point(corner)}) rotate({90 * index}){grown}") for index, corner in enumerate(view_corners(box)))


def label_reduction():
    """Returns the size at which the photograph of the label photo holds the name plate, the largest that keeps the whole plate inside the picture."""
    return min(PICTURE * (PLANT_BOX[2] - PLANT_BOX[0]) / LABEL_PLATE[0], PICTURE * (PLANT_BOX[3] - PLANT_BOX[1]) / LABEL_HEIGHT)


def label_picture():
    """Returns the picture of the label photo about the origin, the name plate whole with its middle on the middle of the card."""
    return group(name_plate(), f"scale({label_reduction():.5f}) translate(0 {number(LABEL_HEIGHT / 2 - LABEL_SUNK)})")


def label_frames():
    """Returns the four key poses of the label photo. The small brackets grow where they stand, since a bracket that came in from a corner of the frame would cross the plant."""
    view, rest = label_view(), photograph_rest(plant_view())
    standing = label_stake() + scaled(plant("leaf"), CUT_SCALE, STAGINGS["leaf"].corner)
    spark = group(glint(GLINT_RADIUS * LABEL_SHARE), f"translate({point(glint_place(view, LABEL_SHARE))})")
    landing = group(photograph(label_picture()), f"translate({point(rest)}) rotate({CARD_TILT})")
    resting = group(photograph(label_picture()), f"translate({point(rest)})")
    return [
        ("small brackets grow around the name plate", standing + fine_viewfinder(view, 0.6)),
        ("brackets close on the plate, flash", standing + fine_viewfinder(view) + spark),
        ("photograph comes out and lands", standing + fine_viewfinder(view) + landing),
        ("brackets shrink away, rest and confirm", standing + resting + check(CHECK_MARK, CHECK_SIZE)),
    ]


def labelled_photo_frames():
    """Returns the four key poses of the sample photo of a labelled plant, whose photograph holds the plant and its name plate."""
    standing = label_stake() + scaled(plant("leaf"), CUT_SCALE, STAGINGS["leaf"].corner)
    return photograph_frames([standing] * 4, picture(labelled=True), "plant and its plate")


# The detail photos, each the plant of the sample photo under the small viewfinder of the label photo, closed on one feature given by its box in frame units as measured on its drawing. The caterpillar is given by the share of the left leaf at which its middle stands, its bites by their share of the leaf and their radius with the share of the radius their middles stand outside the edge, its body by the radius of its segments, the rim of ink around them, their spacing and the height of their middles over the edge, its head by its radius, its legs by their place along the body and their width with how far they sink into the leaf, and its filaments by their bends from the middle of the segment they grow on. The eggs are given by their half length and half width, by how far their middles stand out from under the leaf and by their shares of the leaf.
DETAILS = {
    "leaf": (85.5, 100, 135.5, 127.75),
    "flower": (46.15, 24.75, 81.85, 60.45),
    "herbivory": (17.25, 59.25, 63.75, 88.5),
    "refuge": (18.25, 79.75, 53.75, 110.5),
}
DETAIL_SUBJECTS = {"leaf": "leaf to collect", "flower": "flower", "herbivory": "caterpillar", "refuge": "clutch of eggs"}
EATER_SHARE = 0.47
BITES = ((0.76, 3.8), (0.84, 3.2), (0.91, 2.5))
BITE_OUT = 0.25
BODY_RADIUS, BODY_RIM, BODY_STEP, BODY_LIFT = 2.9, 0.9, 2.5, 5.6
BODY_BANDS = ("ink", "bloom", "hole")
HEAD_RADIUS = 3.2
HEAD_EYE = ((1.4, 0.8), 0.9)
LEGS = ((-11.2, 2.0), (-4.6, 2.0), (-1.9, 2.0), (0.8, 2.0), (3.5, 2.0), (7.4, 1.2), (9.2, 1.2), (11.0, 1.2))
LEG_SUNK = 0.4
HEAD_FILAMENTS = (((1, 3), (3, 7), (6, 8), (8, 6)), ((-0.5, 3.4), (0, 8), (2, 10), (4.5, 9.5)))
TAIL_FILAMENT = ((-1, 3), (-2, 6), (-4, 6.5), (-5.5, 5))
FILAMENT_WIDTHS = (1.6, 1.5, 1.0)
EGG = (3.3, 2.1)
EGG_SHOWN = 1.6
EGG_SHARES = tuple(0.26 + 0.073 * index for index in range(7))


def unmoved(name, drawing):
    """Returns a drawing as it is, for a part that nothing moves."""
    return drawing


def detail_view(name):
    """Returns the box the small viewfinder of a detail photo closes on around its feature, as the centre lines of its brackets."""
    left, top, right, bottom = DETAILS[name]
    margin = LABEL_CLEAR + LIGHT / 2
    return (left - margin, top - margin, right + margin, bottom + margin)


def leaf_edge(share, side=1):
    """Returns the place in the frame on the upper edge of the left leaf of the plant of the sample photo, or on its lower edge for a side of -1, at a share of the way from its base to its tip, with the heading of the leaf and the direction that points away from it there."""
    base, tip, width = LEFT_LEAF
    span = (tip[0] - base[0], tip[1] - base[1])
    length = math.hypot(*span)
    along = (span[0] / length, span[1] / length)
    away = (-along[1] * side, along[0] * side)
    (near, wide), (far, narrow) = LEAF_BENDS
    low, high = 0.0, 1.0
    for _ in range(40):
        middle = (low + high) / 2
        rest = 1 - middle
        if 3 * rest * rest * middle * near + 3 * rest * middle * middle * far + middle**3 < share:
            low = middle
        else:
            high = middle
    rest = 1 - low
    reach = (3 * rest * rest * low * wide + 3 * rest * low * low * narrow) * width
    place = (base[0] + along[0] * share * length + away[0] * reach, base[1] + along[1] * share * length + away[1] * reach)
    return framed(place, STAGINGS["leaf"].corner), along, away


def bite_places():
    """Returns the middle and the radius of every bite out of the upper edge of the left leaf, from the one nearest the caterpillar to the one nearest the tip."""
    places = []
    for share, radius in BITES:
        place, _, away = leaf_edge(share)
        places.append(((place[0] + away[0] * radius * BITE_OUT, place[1] + away[1] * radius * BITE_OUT), radius))
    return places


def bites(moving=unmoved):
    """Returns the bites out of the upper edge of the left leaf, round notches of paper that shrink towards its tip, each given under its name to what moves it."""
    notches = [f'<circle class="hole" cx="{number(middle[0])}" cy="{number(middle[1])}" r="{radius}"/>' for middle, radius in bite_places()]
    return "".join(moving(f"bite-{index}", notch) for index, notch in enumerate(notches))


def monarch_stand():
    """Returns what places a point of the monarch caterpillar in the frame, given how far it stands towards the head from the middle of the body and how far out from the edge of the leaf."""
    place, along, away = leaf_edge(EATER_SHARE)
    return lambda forward, out: (place[0] + along[0] * forward + away[0] * out, place[1] + along[1] * forward + away[1] * out)


def monarch(moving=unmoved):
    """Returns a monarch caterpillar on the upper edge of the left leaf, its head towards the tip and its back away from the leaf. Its body is banded in ink, yellow and paper inside an ink rim, it stands on stub legs, three thin ones behind the head, four prolegs under its middle and one at its end, and it bears two long filaments at the head and a short one at the tail. The head is given to what moves it as two layers, one under the body and one over it, so the segment behind it keeps its band while the head nods."""
    stood = monarch_stand()
    head, tail = BODY_STEP * 4.6, BODY_STEP * -4.5

    def disc(classes, forward, radius):
        middle = stood(forward, BODY_LIFT)
        return f'<circle class="{classes}" cx="{number(middle[0])}" cy="{number(middle[1])}" r="{number(radius)}"/>'

    def filament(root, bends, width):
        return swept(tuple(stood(root + forward, BODY_LIFT + out) for forward, out in bends), width, FILAMENT_WIDTHS[2], "ink")

    def leg(across, width):
        ends = ((across - width / 2, BODY_LIFT), (across + width / 2, BODY_LIFT), (across + width / 2, -LEG_SUNK), (across - width / 2, -LEG_SUNK))
        return f'<path class="ink" d="M{"L".join(point(stood(*end)) for end in ends)}Z"/>'

    segments = [(BODY_STEP * (index - 4.5), BODY_BANDS[index % 3]) for index in range(9)]
    rims = "".join(disc("mass", forward, BODY_RADIUS + BODY_RIM) for forward, _ in segments)
    inked = "".join(disc("ink", forward, BODY_RADIUS + BODY_RIM) for forward, _ in segments)
    banded = "".join(disc(tone, forward, BODY_RADIUS) for forward, tone in segments)
    legs = "".join(leg(across, width) for across, width in LEGS)
    under = disc("mass", head, HEAD_RADIUS + BODY_RIM) + "".join(filament(head, bends, FILAMENT_WIDTHS[0]) for bends in HEAD_FILAMENTS) + disc("ink", head, HEAD_RADIUS + BODY_RIM)
    eye = stood(head + HEAD_EYE[0][0], BODY_LIFT + HEAD_EYE[0][1])
    over = disc("ink", head, HEAD_RADIUS) + f'<circle class="hole" cx="{number(eye[0])}" cy="{number(eye[1])}" r="{HEAD_EYE[1]}"/>'
    return rims + moving("head-under", under) + legs + filament(tail, TAIL_FILAMENT, FILAMENT_WIDTHS[1]) + inked + banded + moving("head-over", over)


def feeding(moving=unmoved):
    """Returns the bites out of the left leaf and the monarch caterpillar that eats it, its head at the nearest bite."""
    return bites(moving) + monarch(moving)


def feeding_hinges():
    """Returns the place every moving part of the feeding caterpillar moves about, by its name, both layers of the head about the middle of the segment behind it and each bite about its own middle."""
    neck = monarch_stand()(BODY_STEP * 3.5, BODY_LIFT)
    return {"head-under": neck, "head-over": neck} | {f"bite-{index}": middle for index, (middle, _) in enumerate(bite_places())}


def eggs():
    """Returns a clutch of ladybird eggs laid under the left leaf, smooth ovoids packed side by side upright on its underside. They are drawn before the plant, so the leaf hides the end each is laid by and the rest shows from under its lower edge."""
    laid = ""
    for share in EGG_SHARES:
        place, _, away = leaf_edge(share, -1)
        middle = (place[0] + away[0] * EGG_SHOWN, place[1] + away[1] * EGG_SHOWN)
        turn = math.degrees(math.atan2(away[1], away[0]))
        laid += f'<ellipse class="bloom" cx="{number(middle[0])}" cy="{number(middle[1])}" rx="{EGG[0]}" ry="{EGG[1]}" transform="rotate({number(turn)} {point(middle)})"/>'
    return laid


def bloom_head():
    """Returns the head of the flower of the plant of the sample photo in its own colour, where it grows in the frame, to draw over the plant."""
    corner = STAGINGS["leaf"].corner

    def disc(classes, place, radius):
        middle = framed(place, corner)
        return f'<circle class="{classes}" cx="{middle[0]:g}" cy="{middle[1]:g}" r="{CUT_SCALE * radius:g}"/>'

    return "".join(disc("bloom", place, radius) for place, radius in flower_discs()) + disc("hole", FLOWER, FLOWER_EYE)


def detail_feature(name, moving=unmoved):
    """Returns what a detail photo adds to the plant of the sample photo, in frame units, as what stands behind the plant and what stands in front of it. The leaf to collect adds nothing, since it shows in its colour in every scene of the plant."""
    if name == "flower":
        return "", bloom_head()
    if name == "herbivory":
        return "", feeding(moving)
    if name == "refuge":
        return eggs(), ""
    return "", ""


def detail_standing(name):
    """Returns the scene of a detail photo as it stands when nothing moves, the plant of the sample photo with the feature of the photo."""
    behind, front = detail_feature(name)
    return behind + scaled(plant("leaf"), CUT_SCALE, STAGINGS["leaf"].corner) + front


def picture_room():
    """Returns the size of the room the card of a photograph leaves its picture."""
    return tuple(PICTURE * (PLANT_BOX[axis + 2] - PLANT_BOX[axis]) for axis in (0, 1))


def detail_reduction(name):
    """Returns the size at which the photograph of a detail photo holds its feature, the largest that keeps the whole box of the feature inside the picture."""
    box = DETAILS[name]
    return min(room / (box[axis + 2] - box[axis]) for axis, room in enumerate(picture_room()))


def detail_picture(name):
    """Returns the picture of a detail photo about the origin, the box of its feature as large as the room of the card takes it, with what stands around the feature cut at the edges of that room."""
    box, (across, upright) = DETAILS[name], picture_room()
    middle = ((box[0] + box[2]) / 2, (box[1] + box[3]) / 2)
    room = f'<clipPath id="held-{name}"><rect x="{number(-across / 2)}" y="{number(-upright / 2)}" width="{number(across)}" height="{number(upright)}"/></clipPath>'
    held = group(detail_standing(name), f"scale({detail_reduction(name):.4f}) translate({point((-middle[0], -middle[1]))})")
    return room + f'<g clip-path="url(#held-{name})">{held}</g>'


def detail_frames():
    """Returns the shot of every detail photo, the small brackets closed on its feature with the small glint inside their top right corner."""
    tiles = []
    for name, subject in DETAIL_SUBJECTS.items():
        view = detail_view(name)
        spark = group(glint(GLINT_RADIUS * LABEL_SHARE), f"translate({point(glint_place(view, LABEL_SHARE))})")
        tiles.append((f"brackets close on the {subject}, flash", detail_standing(name) + fine_viewfinder(view) + spark))
    return tiles


def detail_ends():
    """Returns the end pose of every detail photo, the photograph of its feature at rest under the check."""
    rest = f"translate({point(photograph_rest(plant_view()))})"
    return [
        (f"photograph of the {subject} at rest", detail_standing(name) + group(photograph(detail_picture(name)), rest) + check(CHECK_MARK, CHECK_SIZE))
        for name, subject in DETAIL_SUBJECTS.items()
    ]


# The habitat of the ecosystem photo, drawn in frame units for the box a viewfinder closes on around the plant, so a photograph of it keeps every place of the sample photo.
HABITAT_BOX = (*framed(PLANT_BOX[:2], STAGINGS["leaf"].corner), *framed(PLANT_BOX[2:], STAGINGS["leaf"].corner))
HABITAT_PLANT = 0.43
HABITAT_PLANT_SOLE = (96.4, HABITAT_BOX[3])
HABITAT_INSET = 3
HABITAT_TREE = (56, 0.8)
HABITAT_SUNK = 1.5
HABITAT_TALL = (28, ((-6, -6, 22), (-3, -3, 31), (4, 3, 25), (6, 3, 15)))
HABITAT_EARS = ((25, -3, 34), (31, 3, 27))
HABITAT_WEEDS = (107, ((-2.5, -2.5, 6), (0.5, -1, 11.5), (3.5, 2, 8), (6, 3.5, 4.5)))
HABITAT_BOLETES = ((76.7, True, 0), (84.3, False, 25))
BOLETES = {
    True: ("M-2.75 1.5C-3.2 -2 -2.2 -5 -2.1 -6.5L2.1 -6.5C2.2 -5 3.2 -2 2.75 1.5Z", "M-5.75 -6C-5.75 -9.5 -3 -11.5 0 -11.5C3 -11.5 5.75 -9.5 5.75 -6C5.75 -5.2 5 -5 4.2 -5L-4.2 -5C-5 -5 -5.75 -5.2 -5.75 -6Z"),
    False: ("M-2.4 3C-3 0.5 -2.9 -2.5 -1.9 -4.3L1.9 -4.3C2.9 -2.5 3 0.5 2.4 3Z", "M-3 -4.8C-3 -6.6 -1.7 -7.4 0 -7.4C1.7 -7.4 3 -6.6 3 -4.8C3 -4.3 2.6 -4 2.2 -4L-2.2 -4C-2.6 -4 -3 -4.3 -3 -4.8Z"),
}
HABITAT_RISE = 10.5
FEELER = 1.2
BODY_RIM = 1
INSECT_SIZE = 0.5


@dataclass(frozen=True)
class Flier:
    """An insect of the habitat, the place it flies about, the heading of its head with 0 pointing right, whether its drawing is mirrored to show its other side, and whether it bobs along its course. Its drawing is shrunk with its strokes to the size of the insects of the habitat."""

    place: tuple
    heading: float
    mirrored: bool = False
    bobs: bool = False

    @property
    def turned(self):
        """The transform that turns the drawing of the insect, drawn with its head to the right, the way it flies."""
        return f"rotate({number(self.heading)}) scale({number(-INSECT_SIZE if self.mirrored else INSECT_SIZE)} {number(INSECT_SIZE)})"

    def framed(self, spot):
        """Returns where a spot of the drawing of the insect lies in the frame."""
        along, aside = (-spot[0] if self.mirrored else spot[0]) * INSECT_SIZE, spot[1] * INSECT_SIZE
        turn = math.radians(self.heading)
        return (self.place[0] + along * math.cos(turn) - aside * math.sin(turn), self.place[1] + along * math.sin(turn) + aside * math.cos(turn))


@dataclass(frozen=True)
class Hinge:
    """Where a part of the habitat moves, the place it turns about and the heading of the line its span folds onto."""

    pivot: tuple
    axis: float = 0.0


HABITAT_INSECTS = {"bee": Flier((116, 81), -18, mirrored=True, bobs=True), "butterfly": Flier((124, 108), -150, bobs=True), "dragonfly": Flier((27, 66), -84)}
HABITAT_WOODPECKER = (46, 108)
WOODPECKER_SIZE = 1.25


def blade(foot, reach, height, width=4.2):
    """Returns one blade of grass that rises from its foot and bends towards its tip."""
    tip = (foot[0] + reach, foot[1] - height)
    curve = (foot, (foot[0] + 0.05 * reach, foot[1] - 0.5 * height), (foot[0] + 0.5 * reach, foot[1] - 0.92 * height), tip)
    return swept(curve, width, 0.6, "ink")


def mound_curve(left, right, floor, rise):
    """Returns the curve of the top of one long mound between two places of the floor."""
    top = floor - rise / 0.75
    return ((left, floor), (left + 9, top), (right - 9, top), (right, floor))


def long_mound(left, right, floor, rise):
    """Returns one long mound between two places of the floor."""
    start, first, second, end = mound_curve(left, right, floor, rise)
    return f'<path class="ink" d="M{number(start[0])} {number(start[1])}C{number(first[0])} {number(first[1])} {number(second[0])} {number(second[1])} {number(end[0])} {number(end[1])}Z"/>'


def habitat_floor(across):
    """Returns how high the top of the mound of the habitat lies at a place across the frame."""
    curve = mound_curve(HABITAT_BOX[0] + HABITAT_INSET, HABITAT_BOX[2] - HABITAT_INSET, HABITAT_BOX[3], HABITAT_RISE)
    low, high = 0.0, 1.0
    for _ in range(40):
        middle = (low + high) / 2
        if split(curve, middle)[0][3][0] < across:
            low = middle
        else:
            high = middle
    return split(curve, low)[0][3][1]


def rooted(across, width=0.0):
    """Returns the foot of something that grows at a place across the habitat, sunk in the mound so deep that neither side of a foot of some width shows paper under it."""
    return (across, max(habitat_floor(across - width / 2), habitat_floor(across + width / 2)) + HABITAT_SUNK)


def tuft(across, blades, width=4.2):
    """Returns a tuft of grass rooted in the mound of the habitat, every blade given as how far its foot stands from the middle, how far its tip reaches sideways and how high it rises."""
    return "".join(blade(rooted(across + offset, width), reach, height, width) for offset, reach, height in blades)


def ear(across, reach, height):
    """Returns a culm of grass rooted in the mound of the habitat that bears a seed head."""
    foot = rooted(across, 2.8)
    top = (foot[0] + reach, foot[1] - height)
    curve = (foot, (foot[0], foot[1] - 0.6 * height), (foot[0] + 0.5 * reach, foot[1] - 0.95 * height), top)
    samples = cubic(*curve, 12)
    before = samples[-3]
    span = math.hypot(top[0] - before[0], top[1] - before[1])
    along = ((top[0] - before[0]) / span, (top[1] - before[1]) / span)
    tip = (top[0] + 15 * along[0], top[1] + 15 * along[1])
    start = (top[0] - 2 * along[0], top[1] - 2 * along[1])
    return swept(curve, 2.8, 2.5, "ink") + leaf(start, tip, 3.6, "ink", midrib=None)


def bolete(spread):
    """Returns a bolete about the middle of its foot on the ground, its stem sunk below it. A spread one holds a wide cap over a stout stem, a young one a small closed cap tight on a short stem that bulges nearly as wide as the cap, sunk deep enough to lean."""
    stem, cap = BOLETES[spread]
    return f'<path class="ink" d="{stem}"/><path class="ink" d="{cap}"/>'


def heading_place(place, heading, distance):
    """Returns the place a distance away from another along a heading, 0 pointing right."""
    turn = math.radians(heading)
    return (place[0] + distance * math.cos(turn), place[1] + distance * math.sin(turn))


def wing(root, heading, length, width):
    """Returns one wing of an insect, pointed at its root and round at its far end."""
    return leaf(heading_place(root, heading, length), root, width, "ink", midrib=None)


def ovoid(center, length, width, classes="ink"):
    """Returns an egg-shaped body about a centre, its wide end to the right."""
    sides = []
    for step in range(17):
        share = step / 8 - 1
        sides.append((center[0] + share * length / 2, width / 2 * max(0.0, 1 - share * share) ** 0.5 * (1 + 0.3 * share)))
    outline = [(along, center[1] + half) for along, half in sides] + [(along, center[1] - half) for along, half in reversed(sides)]
    return f'<path class="{classes}" d="M{"L".join(point(place) for place in outline)}Z"/>'


def antenna(root, heading, length, club=0):
    """Returns one antenna of an insect, with a round club at its tip when given a radius. Luca set it under half the smallest feature of the frame."""
    tip = heading_place(root, heading, length)
    stalk = ribbon([root, heading_place(root, heading, length / 2), tip], FEELER, FEELER, "ink")
    return stalk + f'<circle class="ink" cx="{number(tip[0])}" cy="{number(tip[1])}" r="{club or FEELER / 2}"/>'


def butterfly():
    """Returns a butterfly seen from above about the origin, its head to the right, as its wings by the name of their set, each with its root, and its body. Its body is egg-shaped, set off from the wings by a thin rim of paper, and its two antennae end in clubs."""
    rim = ovoid((0.5, 0), 15.5 + 2 * BODY_RIM, 5 + 2 * BODY_RIM, "hole")
    body = ovoid((0.5, 0), 15.5, 5)
    feelers = "".join(antenna((7, 0), side * 28, 6, 1.1) for side in (-1, 1))
    wings = "".join(wing((0, 0), side * spread, length, width) for side in (-1, 1) for spread, length, width in ((62, 14.5, 5.6), (128, 10.5, 4.8)))
    return {"butterfly-wings": ((0, 0), wings)}, rim + body + feelers


def dragonfly():
    """Returns a dragonfly seen from above about the origin, its head to the right, as its wings by the name of their set, each with its root, and its body. It has a round head, an egg-shaped thorax, a long abdomen and two pairs of narrow wings."""
    skull = '<circle class="ink" cx="5.8" cy="0" r="3"/>'
    abdomen = ribbon([(-2, 0), (-11, 0), (-21, 0)], 3.2, CUT, "ink")
    front = "".join(wing((1.5, 0), side * 68, 13, 2.5) for side in (-1, 1))
    hind = "".join(wing((-2, 0), side * 104, 12, 2.8) for side in (-1, 1))
    return {"dragonfly-fore": ((1.5, 0), front), "dragonfly-hind": ((-2, 0), hind)}, abdomen + ovoid((0, 0), 8.5, 5.2) + skull


def bee_band(start, end):
    """Returns the slice of the abdomen of a bee between two places along its length."""
    center, radii = (-3.5, 0), (9, 5.2)
    upper = []
    for step in range(9):
        along = start + (end - start) * step / 8
        upper.append((along, max(0.0, 1 - ((along - center[0]) / radii[0]) ** 2) ** 0.5 * radii[1]))
    outline = [(along, center[1] - reach) for along, reach in upper] + [(along, center[1] + reach) for along, reach in reversed(upper)]
    return f'<path class="ink" d="M{"L".join(point(place) for place in outline)}Z"/>'


def bee():
    """Returns a bee seen from the side about the origin, its head to the right, as its wings by the name of their set, with their root, and its body. Its abdomen carries two stripes of paper as wide as the smallest feature of the frame and ends in a stinger, its two wings rise from its back and two antennae from its head."""
    abdomen = "".join(bee_band(start, end) for start, end in ((-12.5, -8.6), (-6.1, -3.3), (-0.8, 5.5)))
    stinger = '<path class="ink" d="M-11.5 -1.25L-16.5 0.2L-11.5 1.25Z"/>'
    head = '<circle class="ink" cx="8" cy="0.4" r="3.5"/>'
    feelers = antenna((9, -2.4), -72, 4) + antenna((10.6, -1.4), -28, 4)
    wings = leaf((-9, -12), (3, -3.5), 3.8, "ink", midrib=None) + leaf((-0.5, -15), (3.5, -3.5), 3.6, "ink", midrib=None)
    return {"bee-wings": ((3.25, -3.5), wings)}, stinger + abdomen + feelers + head


INSECT_DRAWINGS = {"bee": bee, "butterfly": butterfly, "dragonfly": dragonfly}


def woodpecker():
    """Returns a woodpecker seen from the side about the tip of its tail, clinging to bark that rises on its right, as its eye by the name of its part, with its middle, and its body. Its body leans back from the bark on a stiff tail braced against it, one foot grips the bark, and its head carries a long straight beak that stops short of the bark, a crest at the nape and a round eye of paper. Its beak, its crest, its foot, its eye and the tip of its tail are thinner than the smallest feature of the frame, as the insects are."""
    tail = ribbon([(-4.9, -7.6), (-2.6, -3.7), (0.4, 0)], 3.6, 1.4, "ink")
    body = group(ovoid((0, 0), 12.5, 7.0), "translate(-6.6 -10.4) rotate(-118)")
    head = '<circle class="ink" cx="-11" cy="-17.6" r="3.2"/>'
    beak = '<path class="ink" d="M-9.4 -19.5L-2 -17.5L-9 -15.6Z"/>'
    crest = '<path class="ink" d="M-12.2 -20.6L-16 -21.4L-14 -17.6Z"/>'
    foot = ribbon([(-4.4, -10.2), (0.5, -9.4)], 1.8, 1.8, "ink")
    eye = (-10.6, -18.1)
    return {"woodpecker-eye": (eye, f'<circle class="hole" cx="{eye[0]}" cy="{eye[1]}" r="0.71"/>')}, tail + body + head + beak + crest + foot


def perched(spot):
    """Returns where a spot of the drawing of the woodpecker lies in the frame."""
    return (HABITAT_WOODPECKER[0] + WOODPECKER_SIZE * spot[0], HABITAT_WOODPECKER[1] + WOODPECKER_SIZE * spot[1])


def perching(drawing):
    """Returns a piece of the drawing of the woodpecker where the woodpecker clings to the trunk of the habitat, at its size there."""
    return group(drawing, f"translate({point(HABITAT_WOODPECKER)}) scale({WOODPECKER_SIZE})")


def flying(flier, drawing):
    """Returns a piece of the drawing of an insect where the insect flies in the frame."""
    return group(group(drawing, flier.turned), f"translate({point(flier.place)})")


def small_stem(width):
    """Returns the width a stem takes on the plant of the habitat, the smallest feature of the frame at the least."""
    return max(width, CUT / HABITAT_PLANT)


def small_leaf_piece(tone="sample"):
    """Returns the leaf to collect of the plant of the habitat with the stalk beyond its cut, in the units of the plant. At that size the leaf is too narrow for a midrib."""
    stub = swept(STALK_TAKEN, small_stem(STALK_WIDTHS[1]), small_stem(STALK_WIDTHS[2]), tone)
    return stub + leaf(LEAF_BASE, LEAF_TIP, LEAF_WIDTH, tone, midrib=None)


def small_plant_stand():
    """Returns what the plant of the habitat keeps when its leaf is collected, in the units of the plant, drawn for its size with every stem as thick as the smallest feature of the frame at the least."""
    middle = tuple(((near[0] + far[0]) / 2, (near[1] + far[1]) / 2) for near, far in zip(*STEM_SIDES))
    stem = swept(middle, small_stem(9), small_stem(5), "ink")
    left = leaf((119, 150), (60, 110), 17, "ink", midrib=None)
    stalk = swept(split(STALK, 0.65)[0], small_stem(STALK_WIDTHS[0]), small_stem(STALK_WIDTHS[1]), "ink")
    discs = [(FLOWER, 10)]
    for index in range(6):
        turn = math.radians(60 * index + 30)
        discs.append(((FLOWER[0] + 12.5 * math.cos(turn), FLOWER[1] + 12.5 * math.sin(turn)), 8.5))
    head = "".join(f'<circle class="ink" cx="{number(place[0])}" cy="{number(place[1])}" r="{radius}"/>' for place, radius in discs)
    eye = f'<circle class="hole" cx="{FLOWER[0]}" cy="{FLOWER[1]}" r="{number(max(4.2, CUT / HABITAT_PLANT / 2))}"/>'
    return stem + left + stalk, head + eye


def habitat_plant_corner():
    """Returns where the origin of the plant of the habitat lies in the frame, its sole, the middle of the base of its mound, standing on the floor of the habitat."""
    return (HABITAT_PLANT_SOLE[0] - 120 * HABITAT_PLANT, HABITAT_PLANT_SOLE[1] - 210 * HABITAT_PLANT)


def habitat_plant_placing():
    """Returns the transform that stands the plant of the habitat on its sole."""
    return f"translate({point(habitat_plant_corner())}) scale({HABITAT_PLANT})"


def habitat_plant_foot():
    """Returns the foot of the plant of the habitat in the frame, about which it leans."""
    corner = habitat_plant_corner()
    return (corner[0] + HABITAT_PLANT * PLANT_FOOT[0], corner[1] + HABITAT_PLANT * PLANT_FOOT[1])


def habitat_bolete(across, spread, lean):
    """Returns a bolete where it grows on the mound of the habitat, leaning to the right by some degrees."""
    return group(bolete(spread), f"translate({point((across, habitat_floor(across)))})" + (f" rotate({lean})" if lean else ""))


def habitat_tree_spot(spot):
    """Returns where a spot of the tree lies in the frame, the tree mirrored so that its bough reaches right."""
    across, size = HABITAT_TREE
    return (across + (120.5 - spot[0]) * size, HABITAT_BOX[3] - (210 - spot[1]) * size)


def habitat_tree(drawing):
    """Returns a piece of the drawing of the tree where the tree stands in the habitat."""
    corner = habitat_tree_spot((0, 0))
    return group(drawing, f"translate({number(corner[0])} {number(corner[1])}) scale({-HABITAT_TREE[1]} {HABITAT_TREE[1]})")


def habitat_ground():
    """Returns the one mound everything of the habitat stands in, its ends drawn in from the box of the habitat so that the brackets of a viewfinder, which shut past their place at the shot, keep clear of them."""
    return long_mound(HABITAT_BOX[0] + HABITAT_INSET, HABITAT_BOX[2] - HABITAT_INSET, HABITAT_BOX[3], HABITAT_RISE)


def habitat_hinges():
    """Returns the hinge of every part of the habitat that moves, by its name. The plant leans about its foot, the bough and the crown of the tree about the foot of the bough, the grasses about the foot of their tuft, the woodpecker rocks about the tip of its tail on the bark and its eye shuts onto a level line through its middle, an insect flies about its place, where an insect that bobs has one more part for its wave, and a set of wings beats about its root and folds onto the line of the body."""
    hinges = {"top": Hinge(habitat_plant_foot()), "crown": Hinge(habitat_tree_spot(TREE_BOUGH[0])), "tall": Hinge(rooted(HABITAT_TALL[0])), "ears": Hinge(rooted(HABITAT_TALL[0])), "weeds": Hinge(rooted(HABITAT_WEEDS[0])), "woodpecker": Hinge(HABITAT_WOODPECKER)}
    hinges |= {part: Hinge(perched(middle)) for part, (middle, _) in woodpecker()[0].items()}
    for name, flier in HABITAT_INSECTS.items():
        hinges |= {told: Hinge(flier.place) for told in (name, *((f"{name}-wave",) if flier.bobs else ()))}
        for part, (root, _) in INSECT_DRAWINGS[name]()[0].items():
            hinges[part] = Hinge(flier.framed(root), flier.heading)
    return hinges


def habitat_things(tone="sample", moving=None):
    """Returns the things of the habitat by name, in the order they are drawn, a meadow under a tree. Tall grasses with two in seed stand left of the tree, a woodpecker clings to the left side of its trunk, two boletes grow at its foot, and the plant to collect stands under the bough with its leaf in a tone and low weeds beside it. A bee flies over the flower of the plant and a butterfly beside it, and a dragonfly flies over the grasses. `moving` gives the group that moves a part, from the name of the part and what it holds, and every part stays as drawn without it."""
    moving = moving or (lambda name, drawing: drawing)
    below, above = small_plant_stand()
    lids, bird = woodpecker()
    grasses = moving("tall", tuft(*HABITAT_TALL)) + moving("ears", "".join(ear(*told) for told in HABITAT_EARS)) + moving("weeds", tuft(*HABITAT_WEEDS))
    boletes = "".join(habitat_bolete(*told) for told in HABITAT_BOLETES)
    things = {
        "grasses": grasses,
        "tree": habitat_tree(tree_stem()) + moving("crown", habitat_tree(tree_boughs())),
        "woodpecker": moving("woodpecker", perching(bird) + "".join(moving(part, perching(drawing)) for part, (_, drawing) in lids.items())),
        "boletes": boletes,
        "plant": moving("top", group(below + moving("leaf", small_leaf_piece(tone)) + above, habitat_plant_placing())),
    }
    for name, flier in HABITAT_INSECTS.items():
        wings, body = INSECT_DRAWINGS[name]()
        whole = "".join(moving(part, flying(flier, drawing)) for part, (_, drawing) in wings.items()) + flying(flier, body)
        things[name] = moving(name, moving(f"{name}-wave", whole) if flier.bobs else whole)
    return things | {"ground": habitat_ground()}


