"""Forms of the video recordings, built from the classes and the constants of the style sheet. What stands near is solid ink, what lies far is drawn in line. Each stands with its foot at the origin."""

import math
import re

import style_sheet as style
from style_sheet import number, point

CLEARANCE = 4
OUTLINE = 2.5
SHAPE = re.compile(r'<(path|circle|ellipse) class="(ink|limb|record)"(?: stroke-width="([\d.]+)")? ([^>]*)/>')

CATTAILS = ((-3, 56, -2, 8.4, 24, 9), (8, 38, 5, 7.8, 21, 8), (-14, 32, -5, 7.4, 19, 7))
STRAPS = (((15, 2), (17, -24), (23, -46), (35, -66)), ((-22, 2), (-25, -20), (-31, -38), (-43, -52)))
OYSTERS = ((8, -24.2, 13, 13.5), (0.5, -23.8, 12, 23), (-3.5, -23.2, 8.6, 13, -1))
SAWN = (34, -12.3, 9.6, 13.8)
CLOCK = (3, -56)
SEEDS = 13
SEED = (3, 17, 5.6, 40, 1.8)
SPINES = (13, 5.4, 7)
SPINE_ROWS = ((0.76, 4, 64, 146), (0.38, 3, 78, 172))
SHELL = (-4.4, -19.4, 17.4)
WHORL = (14.2, 1.7, 0.17, 0.42)
LIZARD_SPINE = ((20, -18.6, 8.6), (13, -15, 9), (4, -11.6, 11.4), (-6, -9.6, 11.2), (-15, -8.2, 8.4), (-23, -6.4, 6), (-33, -3.6, 4.4), (-44, -1.6, 3.2), (-54, -2.6, 2.2), (-62, -6.6, 1))
LIZARD_HEAD = ((15, -20.4), (20, -23.8), (26, -25), (32, -23.2), (37, -19.6), (37.4, -17.2), (33, -15.8), (26, -14.8), (20, -12), (14, -11))
CROWN = ((-17, -25, 7.5), (-18, -36, 8.5), (-8, -46, 10), (8, -47, 9.5), (19, -37, 9), (17, -25.5, 7.5), (6, -23, 8), (-6, -23, 8))
NEAR_GRASS = ((-8, -10, 34, 4.5), (-2, -3, 46, 5), (5, 7, 40, 4.5), (11, 12, 26, 4))
FILM = (74, 64, 7)
FILM_WINDOW = (44, 52, 2.5)
FILM_HOLE = (6, 6.4, 1.5)
FILM_HOLES = (5, 11.2, 29.5)
RECORDING = 9


def ink(outline):
    """Returns an outline filled with ink."""
    return f'<path class="ink" d="{outline}"/>'


def line(outline, width, tone="limb"):
    """Returns a line of ink of some width, or of paper as `limb-halo`."""
    return f'<path class="{tone}" stroke-width="{number(width)}" d="{outline}"/>'


def pale(outline, width):
    """Returns a line of paper of some width."""
    return line(outline, width, "limb-halo")


def outlined(outline):
    """Returns a shape of paper inside the line far things are drawn in."""
    return f'<path class="hole" d="{outline}"/>' + line(outline, OUTLINE)


def dot(across, down, radius, tone="ink"):
    """Returns a disc."""
    return f'<circle class="{tone}" cx="{number(across)}" cy="{number(down)}" r="{number(radius)}"/>'


def cleared(drawing, room=CLEARANCE):
    """Returns a drawing over the paper edge that parts it from what stands behind it, `room` wide on both sides together."""

    def edge(shape):
        kind, tone, width, rest = shape.groups()
        wide = room + (float(width) if tone == "limb" else 0)
        filled = f'<{kind} class="hole" {rest}/>' if tone == "limb" and "Z" in rest else ""
        return f'{filled}<{kind} class="limb-halo" stroke-width="{number(wide)}" {rest}/>'

    under = "".join(edge(shape) if (shape := SHAPE.fullmatch(element)) else element if not element.endswith("/>") else "" for element in re.findall(r"<[^>]*>", drawing))
    return under + drawing


def smooth(places, closed=True):
    """Returns the outline of a curve through places. A place with a third value stays a corner."""
    count = len(places)

    def bend(index):
        if len(places[index]) > 2:
            return (0, 0)
        before, after = (index - 1) % count, (index + 1) % count
        if not closed and index in (0, count - 1):
            before, after = (0, 1) if index == 0 else (count - 2, count - 1)
        return tuple((places[after][axis] - places[before][axis]) * 0.65 / 3 for axis in (0, 1))

    outline = f"M{point(places[0])}"
    for index in range(count if closed else count - 1):
        start, end = places[index], places[(index + 1) % count]
        leaves, arrives = bend(index), bend((index + 1) % count)
        outline += f"C{point((start[0] + leaves[0], start[1] + leaves[1]))} {point((end[0] - arrives[0], end[1] - arrives[1]))} {point(end)}"
    return outline + ("Z" if closed else "")


def arc(start, end, radius):
    """Returns the curves of the shorter arc clockwise from one place to another."""
    across, down = end[0] - start[0], end[1] - start[1]
    span = math.hypot(across, down)
    rise = math.sqrt(max(radius * radius - span * span / 4, 0))
    middle = ((start[0] + end[0]) / 2 - down / span * rise, (start[1] + end[1]) / 2 + across / span * rise)
    begin = math.atan2(start[1] - middle[1], start[0] - middle[0])
    turn = 2 * math.asin(min(span / 2 / radius, 1))
    pieces = math.ceil(turn / (math.pi / 2) - 1e-9)
    step = turn / pieces
    pull = 4 / 3 * math.tan(step / 4) * radius
    drawn = ""
    for piece in range(pieces):
        low, high = begin + piece * step, begin + (piece + 1) * step
        near, far = ((middle[0] + radius * math.cos(angle), middle[1] + radius * math.sin(angle)) for angle in (low, high))
        first = (near[0] - pull * math.sin(low), near[1] + pull * math.cos(low))
        second = (far[0] + pull * math.sin(high), far[1] - pull * math.cos(high))
        drawn += f"C{point(first)} {point(second)} {point(far)}"
    return drawn


def lobes(circles):
    """Returns the one outline round circles that overlap in a ring."""
    crossings = []
    for index, (across, down, radius) in enumerate(circles):
        other = circles[(index + 1) % len(circles)]
        apart = math.hypot(other[0] - across, other[1] - down)
        reach = (radius * radius - other[2] * other[2] + apart * apart) / (2 * apart)
        rise = math.sqrt(radius * radius - reach * reach)
        ahead = ((other[0] - across) / apart, (other[1] - down) / apart)
        crossings.append((across + reach * ahead[0] + rise * ahead[1], down + reach * ahead[1] - rise * ahead[0]))
    arcs = "".join(arc(crossings[index - 1], crossing, circles[index][2]) for index, crossing in enumerate(crossings))
    return f"M{point(crossings[-1])}{arcs}Z"


def cattail(foot, height, lean, width, spike, spire):
    """Returns one cattail, its brown spike with the thin one above it."""
    stem = ((foot, 2), (foot, -height * 0.45), (foot + lean * 0.45, -height * 0.85), (foot + lean, -height))
    before, top = style.cubic(*stem, 40)[-2:]
    turn = math.degrees(math.atan2(top[1] - before[1], top[0] - before[0])) + 90
    spikes = line(f"M0 {number(-width / 2)}L0 {number(width / 2 - spike)}", width) + line(f"M0 -4L0 {number(1.4 - spike - spire)}", 2.8)
    return style.swept(stem, 3.8, 3.2, "ink") + f'<g transform="translate({point((foot + lean, 1 - height))}) rotate({number(turn)})">{spikes}</g>'


def reeds():
    """Returns three cattails between two tall leaves."""
    return "".join(cattail(*told) for told in CATTAILS) + "".join(style.swept(leaf, 4.6, 0.9, "ink") for leaf in STRAPS)


def oyster(across, down, wide, high, side=1):
    """Returns an oyster mushroom in profile, a flat shell that narrows into its stem, parted from those behind it by a seam of paper."""
    stem = 3.4
    corners = ((-0.7 * stem, 3), ((-0.7 * stem, -0.30 * high), (-0.22 * wide, -0.46 * high), (-0.30 * wide, -0.70 * high)), ((-0.34 * wide, -0.96 * high), (0.10 * wide, -1.06 * high), (0.42 * wide, -high)), ((0.80 * wide, -0.94 * high), (1.02 * wide, -0.74 * high), (0.94 * wide, -0.62 * high)), ((0.86 * wide, -0.52 * high), (0.62 * wide, -0.62 * high), (0.44 * wide, -0.50 * high)), ((0.26 * wide, -0.38 * high), (0.8 * stem, -0.22 * high), (0.8 * stem, 3)))
    outline = f"M{point(corners[0])}" + "".join("C" + " ".join(point(corner) for corner in curve) for curve in corners[1:]) + "Z"
    return f'<g transform="translate({point((across, down))}) scale({side} 1)">{pale(outline, 3)}{ink(outline)}</g>'


def ring(share, middle, uneven, phase):
    """Returns a growth ring of the sawn face of the log, a share of its pale wood across."""
    across, down, wide, high = SAWN
    places = []
    for step in range(24):
        turn = math.tau * step / 24
        reach = share * (1 + uneven * math.sin(2 * turn + phase) + uneven * 0.8 * math.sin(3 * turn + 2 * phase))
        places.append((across + (wide - 2.2) * (middle[0] + reach * math.cos(turn)), down + (high - 2.2) * (middle[1] + reach * math.sin(turn))))
    return smooth(places)


def log():
    """Returns a fallen log that bears tall oyster mushrooms, its sawn face to the right."""
    across, down, wide, high = SAWN
    trunk = ink("M34 -26C16 -25 -4 -25.6 -24 -23C-30 -22.4 -36 -22.6 -40 -20.6C-41.4 -18 -38.6 -15.6 -40.6 -12.6C-38 -10 -41.6 -7 -39.6 -4C-40.4 -1 -38 1.5 -34 1.5L34 1.5Z")
    bark = "M-31 -16C-18 -17.8 -4 -18.2 8 -18.6M-24 -9.6C-14 -10.6 -4 -10.8 4 -10.8M11 -11C14 -11.2 16 -11.2 18 -11.2M-32 -3.6C-18 -4.6 0 -4.8 16 -4.6"
    face = f'<ellipse class="ink" cx="{across}" cy="{down}" rx="{wide}" ry="{high}"/><ellipse class="hole" cx="{across}" cy="{down}" rx="{number(wide - 2.2)}" ry="{number(high - 2.2)}"/>'
    rings = line(ring(0.61, (-0.08, 0.10), 0.04, 0.9), 1.5) + ink(ring(0.18, (-0.16, 0.20), 0.07, 2.2))
    return "".join(oyster(*told) for told in OYSTERS) + trunk + pale(bark, 1.7) + face + rings


def dandelion():
    """Returns a dandelion clock, each of its seeds a thin stalk with a tuft, over two toothed leaves."""
    across, down = CLOCK
    near, far, tuft, spread, width = SEED
    rays = ""
    for index in range(SEEDS):
        turn = math.radians(index * 360 / SEEDS + 8)
        tip = (across + far * math.cos(turn), down - far * math.sin(turn))
        rays += f"M{point((across + near * math.cos(turn), down - near * math.sin(turn)))}L{point(tip)}"
        for side in (-1, 0, 1):
            open_to = turn + side * math.radians(spread)
            rays += f"M{point(tip)}L{point((tip[0] + tuft * math.cos(open_to), tip[1] - tuft * math.sin(open_to)))}"
    stem = style.swept(((0, 2), (-1.4, -52 * 0.36), (across + 1.4, -52 * 0.7), (across, -52)), 3.8, 3, "ink")
    return toothed_leaf(1, 25, -16) + toothed_leaf(-1, 22, 18) + stem + line(rays, width) + dot(across, down, 4.4)


def toothed_leaf(side, length, turn):
    """Returns a leaf of a dandelion, toothed along its upper edge."""
    outline = smooth(((0, 0, 1), (length * 0.18, -3.2), (length * 0.24, -1.8, 1), (length * 0.42, -5.4), (length * 0.48, -2.6, 1), (length * 0.70, -5.6), (length, -1.2, 1), (length * 0.74, 1.8), (length * 0.4, 1.8)))
    return f'<g transform="translate(0 1.2) rotate({turn}) scale({side} 1)">{ink(outline)}</g>'


def hedgehog():
    """Returns a hedgehog that walks to the right, its spines drawn on its coat and their edge parted from its face."""
    feet = "".join(ink(f"M{number(foot - 3.4)} -6L{number(foot + 3.2)} -6C{number(foot + 2.8)} -3 {number(foot + 2.4)} -2.2 {number(foot + 3.6)} -1.6C{number(foot + 6)} -0.8 {number(foot + 5.8)} 1.6 {number(foot + 3.6)} 1.6L{number(foot - 1.4)} 1.6C{number(foot - 3.4)} 1.6 {number(foot - 3)} -2 {number(foot - 3.4)} -6Z") for foot in (-16, -6.6, 6.6, 15))
    head = ink("M8 -23C14 -22.6 19 -19.6 22.6 -14.6C25.6 -11 29.6 -8.6 32.6 -7.4C34.6 -6.4 34 -3.6 31.6 -3.2C26 -2.2 18 -1.6 8 -2Z")
    count, long, sweep = SPINES
    outline = "M12 -3L17 -8"
    for index in range(count + 1):
        turn = 12 + index * 180 / count
        for out, on in ((0, 0), (long, 180 / count * 0.62 + sweep)) if index < count else ((0, 0),):
            angle = math.radians(turn + on)
            outline += f"L{point((-4 + (22 + out) * math.cos(angle), -13 - (17.5 + out) * math.sin(angle)))}"
    coat = ink(outline + "C-25.4 -6.4 -22.6 -3.4 -18 -2.6C-10 -1.6 6 -1.6 13 -3Z")
    ticks = ""
    for share, drawn, first, last in SPINE_ROWS:
        for index in range(drawn):
            turn = math.radians(first + (last - first) * index / (drawn - 1))
            across, down = -6 + share * 21 * math.cos(turn), -9 - share * 17 * math.sin(turn)
            lean = turn + math.radians(34)
            ticks += f"M{point((across, down))}L{point((across + 4.2 * math.cos(lean), down - 4.2 * math.sin(lean)))}"
    edge = pale("M9 -24.4C6.4 -20 6.6 -14 4.2 -10.4C1.4 -6.4 -6 -5.8 -13.4 -6.8", 2)
    ear = pale("M10.2 -11.6C9 -17 15.2 -17.8 15.2 -13", 1.7)
    return feet + head + coat + edge + pale(ticks, 1.7) + dot(21, -10.4, 1.7, "hole") + dot(33, -6, 2.3) + ear


def snail():
    """Returns a snail that crawls to the right, the whorl of its shell in paper."""
    foot = ink("M-36 1.5C-31 -1.6 -25 -4.6 -17 -5.4L8 -6C15 -6.6 17.4 -11 19.4 -16.4C21 -20.8 25 -22.8 28.6 -21.2C32.6 -19.4 33 -14.8 31 -10.4C29.4 -7 29.6 -5 32 -2.6C34 -0.6 33 1.5 30.4 1.5Z")
    stalks = "".join(line(f"M{start} -20Q{bend} {end}", 2.6) + dot(*tip, 2.1) for start, bend, end, tip in ((25, "23.9 -25.5", "21.6 -33", (21.6, -33)), (29, "31.3 -25", "32.4 -32", (32.4, -32))))
    across, down, radius = SHELL
    shell = f'cx="{across}" cy="{down}" rx="{radius}" ry="{number(radius * 0.94)}" transform="rotate(-14 {across} {down})"'
    lip = "M6 -30C13.8 -25 15.4 -13.6 10.8 -5.6C6 -3 -2 -2.8 -8 -4Z"
    start, turns, tightens, tilt = WHORL
    whorl = []
    for step in range(int(turns * 36) + 1):
        turn = math.tau * step / 36
        reach = start * math.exp(-tightens * turn)
        whorl.append((across - 0.4 + reach * math.cos(turn + tilt), down + 0.2 + 0.94 * reach * math.sin(turn + tilt)))
    seams = f'<ellipse class="limb-halo" stroke-width="4" {shell}/>' + pale(lip, 4)
    return foot + stalks + seams + f'<ellipse class="ink" {shell}/>' + ink(lip) + pale("M" + "L".join(point(place) for place in whorl), 2.2)


def splined(places, steps=14):
    """Returns places on a smooth curve through places of any number of values."""
    found, last = [], len(places) - 1
    for index in range(last):
        around = [places[min(max(index + offset, 0), last)] for offset in (-1, 0, 1, 2)]
        for step in range(steps):
            share = step / steps
            found.append(tuple(0.5 * (2 * near + (far - before) * share + (2 * before - 5 * near + 4 * far - after) * share**2 + (3 * near - before - 3 * far + after) * share**3) for before, near, far, after in zip(*around)))
    return [*found, places[last]]


def lizard():
    """Returns a wall lizard that basks, propped on its front legs, its thin tail trailing behind it."""

    def leg(hip, knee, foot, upper=4.6, lower=3.4):
        toes = "".join(f"M{point(foot)}L{point((foot[0] + across, foot[1] + down))}" for across, down in ((5.6, 0.1), (4.6, -2.4), (-2.6, 0.2)))
        return line(f"M{point(hip)}L{point(knee)}", upper) + line(f"M{point(knee)}L{point(foot)}", lower) + line(toes, 2)

    places = splined(LIZARD_SPINE)
    upper, lower = [], []
    for index, (across, down, width) in enumerate(places):
        before, after = places[max(index - 1, 0)], places[min(index + 1, len(places) - 1)]
        along = math.hypot(after[0] - before[0], after[1] - before[1])
        side = (-(after[1] - before[1]) / along * (width + 0.8) / 2, (after[0] - before[0]) / along * (width + 0.8) / 2)
        upper.append((across + side[0], down + side[1]))
        lower.append((across - side[0], down - side[1]))
    body = ink("M" + "L".join(point(place) for place in upper + lower[::-1]) + "Z")
    tip = dot(*LIZARD_SPINE[-1][:2], 0.9)
    far_legs = leg((-19, -6), (-23, -7.6), (-27, 0)) + leg((9, -11), (2.6, -6.6), (4.6, 0)) + leg((13, -11), (19.4, -7.4), (17, 0))
    stripe = pale(smooth(((-10, -11), (-2, -12), (6, -14), (13, -17.4)), False), 1.8)
    return '<g transform="translate(11 0)">' + far_legs + body + tip + ink(smooth(LIZARD_HEAD)) + leg((-14, -7), (-6.4, -5.4), (-10.6, 0), 5.6, 3.6) + dot(28.4, -20.6, 1.8, "hole") + stripe + "</g>"


def conifer(height=52, width=28):
    """Returns a far conifer of three tiers."""
    tiers = ((0, 1), (0.27, 0.68), (0.13, 0.65), (0.40, 0.42), (0.20, 0.38), (0.5, 0.13))
    right = [(across * width, -up * height) for across, up in tiers]
    outline = right + [(-across, down) for across, down in right[:0:-1]]
    return ink(f"M-1.7 {number(-height * 0.2)}L1.7 {number(-height * 0.2)}L1.7 1L-1.7 1Z") + outlined("M" + "L".join(point(place) for place in outline) + "Z")


def broad_tree():
    """Returns a far tree with a wide crown, its trunk forked inside it."""
    trunk = ink("M-4.4 1C-2.6 -5 -2.8 -12 -1.25 -25L1.25 -25C2.8 -12 2.6 -5 4.4 1Z")
    return outlined(lobes(CROWN)) + trunk + line("M0 -17L0 -29M0 -23L-8 -31M0 -26L7.6 -34", OUTLINE)


def hills():
    """Returns two far hills, a conifer on the nearer one."""
    tree = f'<g transform="translate(-22 -33)">{conifer(30, 19)}</g>' + ink("M-23.7 -36L-20.3 -36L-20.3 -29L-23.7 -29Z")
    return outlined("M4 0C10 -14 20 -22 32 -22C46 -22 57 -13 62 0Z") + tree + outlined("M-62 0C-57 -18 -40 -30 -20 -30C2 -30 20 -18 28 0Z")


def sky_cloud():
    """Returns a cloud of the sky."""
    places = (((-17, 0), (-16, -15), 7.5), ((-16, -15), (4, -19), 10.5), ((4, -19), (17, -13.6), 8.5), ((17, -13.6), (17, 0), 6.9))
    return outlined("M-17 0" + "".join(arc(*told) for told in places) + "Z")


def bird():
    """Returns a far bird in flight."""
    return line("M-9 -4.6C-5.4 -6.6 -1.8 -4 0 0C1.8 -4 5.4 -6.6 9 -4.6", OUTLINE)


def near_grass(blades):
    """Returns a tuft of grass that passes close to the camera, each blade its foot, how far its tip leans, its height and its width."""
    return "".join(style.swept(((foot, 3), (foot + 0.05 * lean, -height * 0.5), (foot + 0.5 * lean, -height * 0.92), (foot + lean, -height)), width, 0.6, "ink") for foot, lean, height, width in blades)


def wavy(left, right, floor, phase, sole):
    """Returns the uneven ground between two places across, its top about `floor` and its sole flat."""
    places = [(across, floor - 1.6 * math.sin(across * 0.045 + phase) - 0.8 * math.sin(across * 0.11 + phase * 2)) for across in range(left, right + 1, 20)]
    return ink(smooth(places, False) + f"L{right} {sole}L{left} {sole}Z")


def round_box(width, height, corner):
    """Returns the outline of a box about the origin with round corners."""
    across, down = width / 2, height / 2
    corners = (((across - corner, -down), (across, -down + corner)), ((across, down - corner), (across - corner, down)), ((-across + corner, down), (-across, down - corner)), ((-across, -down + corner), (-across + corner, -down)))
    return f"M{point((-across + corner, -down))}" + "".join(f"L{point(start)}{arc(start, end, corner)}" for start, end in corners) + "Z"


def film_card():
    """Returns the card of a taped video as its paper edge with the ink under the picture, the frame of film over the picture, and the outline of the window the picture shows in."""
    outer, window = round_box(*FILM), round_box(*FILM_WINDOW)
    count, step, aside = FILM_HOLES
    hole = round_box(*FILM_HOLE)
    holes = "".join(f'<g transform="translate({point((side * aside, (index - (count - 1) / 2) * step))})"><path class="hole" d="{hole}"/></g>' for index in range(count) for side in (-1, 1))
    return pale(outer, 6) + ink(outer) + f'<path class="hole" d="{window}"/>' + holes, window


def recording():
    """Returns the red mark of a running recording over its paper edge."""
    return cleared(dot(0, 0, RECORDING, "record"), 5)
