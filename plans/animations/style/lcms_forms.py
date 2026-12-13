"""Forms of the LC-MS injection procedure, built from the classes and the constants of the style sheet."""

import style_sheet as style
from style_sheet import number

ALIQUOT_GLASS = "M102 68L102 78Q102 86 97 90Q92 94 92 102L92 192Q92 200 100 200L140 200Q148 200 148 192L148 102Q148 94 143 90Q138 86 138 78L138 68"
ALIQUOT_EXTRACT = "M92 112L92 192Q92 200 100 200L140 200Q148 200 148 192L148 112Z"
ALIQUOT_NECK = (120, 68)
ALIQUOT_PLATE = (105, 126, 30)
SCREW_CAP = (35, 28, 5)
SCREW_CAP_RIDGES = ((-24, -12, 12, 24), -22, -6)
SCREW_CAP_OPENING = (7, 8, 3)
ROUNDING = 0.5523
PITCH = 22
PLACE = (7, 1.5)
EXTRACT_TOP_STRAP = (4, -2.2, 6.5, 4.4, 1.5)
COLUMNS = "123456789"
ROWS = "ABCDEFGHI"
SIGN = style.FREEZER_READING[2]
BOX_GRID = (9, 9)
VIAL_BOX = (6, 5, 228, 230, 10)
VIAL_BOX_FIRST = (39, 40)
VIAL_BOX_SIGNS = (17.5, 17.5)
CELL = (9.5, 3)
VIAL_BOX_BODY = (32, 98, 176, 66, 6)
VIAL_BOX_LID = (26, 76, 188, 34, 6)
VIAL_BOX_PLATE = (108, 126, 24)
VIAL_BOX_FOOT = (120, 164)
VIAL_BOX_MIDDLE = (VIAL_BOX_FOOT[0], (VIAL_BOX_LID[1] + VIAL_BOX_FOOT[1]) / 2)
COLD_READING = "−80°"
COLD_BOX = 0.18
HOLDER_GRID = (9, 6)
HOLDER = "M24 30L224 30Q234 30 234 40L234 184Q234 194 224 194L16 194Q6 194 6 184L6 48Z"
HOLDER_FIRST = (39, 65)
HOLDER_SIGNS = (17.5, 42.5)
HOLDER_GRIP = (90, 188, 60, 22, 8)
HOLDER_SLOT = (102, 198, 36, 6, 3)
WELL = 8
HOLDER_LOWERED = 18
PLACE_MARK = 4.5
FEET = ((8, 22), 14, 10, 2)
CHROMATOGRAPH = (16, 58, 96, 156, 6)
BOTTLE = "M6 0L12 0Q14 0 14 2L14 7Q18 8 18 13L18 30.5Q18 33.5 15 33.5L3 33.5Q0 33.5 0 30.5L0 13Q0 8 4 7L4 2Q4 0 6 0Z"
BOTTLE_SPACE = (4, 13, 10, 2)
BOTTLE_FOOT = 31.5
BOTTLE_LAP = 0.5
BOTTLE_CAP = 9
BOTTLE_TUBE = 8
FEED_ASIDE = 5
BOTTLES = (22, ((19, 10), (43, 6), (67, 13), (91, 8)))
CHROMATOGRAPH_WINDOW = (28, 72, 72, 66, 3)
CHROMATOGRAPH_GRIP = (57, 24, 5, 14, 2.5)
CHROMATOGRAPH_HINGE = 22
CHROMATOGRAPH_RAIL = "M38 84L90 84"
CHROMATOGRAPH_ARM = (40, 84)
ARM_CARRIAGE = (-5, -5, 10, 10, 2)
ARM_NEEDLE = (5, 16)
CHROMATOGRAPH_TRAY = (36, 121)
TRAY = (56, 10, 2)
TRAY_PLACES = (4, 6)
TRAY_VIAL = (3.5, 10, 1, 1.5)
CHROMATOGRAPH_SEAM = "M22 150H106"
CHROMATOGRAPH_PLATE = (26, 166, 24)
CHROMATOGRAPH_GRILLE = (62, 100, (172, 180, 188))
BLANK = "bloom"
ROWS_WINDOW = (28, 72, 72, 80, 3)
ROWS_GRIP = (57, 19.5, 5, 11, 2.5)
ROWS_HOLDER = (35, 106.6)
ROWS_BLOCK = (58, 38.4, 2)
ROWS_PLACES = ((5, 3.8), (6, 5.2))
ROWS_FRONT = (3.6, 2.4)
ROWS_WELL = (1.75, 1.4)
ROWS_VIAL = (3.2, 5, 1.2)
ROWS_BAR = (38, 90, 84)
ROWS_SHAFT = (5, 14, 16, 1.3)
ROWS_NEEDLE = (1, 9)
ROWS_OUTLINE = 1
ROWS_SEAM = "M22 164H106"
ROWS_PLATE = (26, 180, 24)
ROWS_GRILLE = (62, 100, (186, 194, 202))
SPECTROMETER = (122, 120, 108, 94, 6)
SPECTROMETER_WINDOW = (132, 132, 88, 44, 3)
SPECTROMETER_SOURCE = "M124 140.82L142 149Q150 154 142 159L124 167.18Z"
SPECTROMETER_RODS = ((156, 139, 36, 6, 3), (156, 163, 36, 6, 3))
SPECTROMETER_DETECTOR = "M227 140L208 140Q204 140 204 144L204 145Q215 147 215 154Q215 161 204 163L204 164Q204 168 208 168L227 168Z"
SPECTROMETER_GRILLE = (184, 220, (188, 196, 204))
TRANSFER = "M110 154L124 154"
ION = 6.5
ION_SIGNS = {"positive": "M-2.75 0L2.75 0M0 -2.75L0 2.75", "negative": "M-2.75 0L2.75 0"}
ION_WAY = ((154, 154), 52)
SPECTRUM_BASE = ((134, 218), 104)
SPECTRUM_STICKS = (140, 12)
SURVEY = (16, 34, 12, 48, 24, 10, 28)
PRECURSOR = 3
FRAGMENTS = (28, 10, 40, 14)
PEAK_STICKS = (140, 8)
PEAKS = (12, 26, 8, 18, 40, 10, 30, 14, 22, 9)
CLOUD_BASE = (19, 2, 16)
CLOUD_LOBES = (((-11, 0), 10), ((6, -4), 13))


def block(name, left, top, wide, tall, corner):
    """Returns a rounded rectangle of a class."""
    return f'<rect class="{name}" x="{number(left)}" y="{number(top)}" width="{number(wide)}" height="{number(tall)}" rx="{number(corner)}"/>'


def discs(centres, radius):
    """Returns the outline of a disc about every centre, as the data of one path."""
    bend = ROUNDING * radius
    data = ""
    for across, down in centres:
        left, right, high, low = number(across - radius), number(across + radius), number(down - radius), number(down + radius)
        west, east, north, south = number(across - bend), number(across + bend), number(down - bend), number(down + bend)
        data += (
            f"M{right} {number(down)}C{right} {south} {east} {low} {number(across)} {low}C{west} {low} {left} {south} {left} {number(down)}"
            f"C{left} {north} {west} {high} {number(across)} {high}C{east} {high} {right} {north} {right} {number(down)}Z"
        )
    return data


def squares(centres, half, corner):
    """Returns the outline of a rounded square about every centre, as the data of one path."""
    data = ""
    for across, down in centres:
        left, right, top, bottom = number(across - half), number(across + half), number(down - half), number(down + half)
        west, east, north, south = number(across - half + corner), number(across + half - corner), number(down - half + corner), number(down + half - corner)
        data += (
            f"M{west} {top}L{east} {top}Q{right} {top} {right} {north}L{right} {south}Q{right} {bottom} {east} {bottom}"
            f"L{west} {bottom}Q{left} {bottom} {left} {south}L{left} {north}Q{left} {top} {west} {top}Z"
        )
    return data


def places(columns, rows, first):
    """Returns the middle of every place of a grid by its column and its row, counted from the place at its upper left."""
    return {(column, row): (first[0] + PITCH * column, first[1] + PITCH * row) for row in range(rows) for column in range(columns)}


def sign(mark, middle):
    """Returns one sign of the style sheet about a middle, as tall as the reading of a display."""
    share = style.SIGNS[mark][0]
    return style.reading(mark, (middle[0] - share * SIGN / 2, middle[1] - SIGN / 2), SIGN)


def headings(columns, rows, first, edge):
    """Returns the numeral of every column above a grid and the letter of every row at its left, as paper cuts."""
    across, down = edge
    numerals = "".join(sign(COLUMNS[column], (first[0] + PITCH * column, down)) for column in range(columns))
    return numerals + "".join(sign(ROWS[row], (across, first[1] + PITCH * row)) for row in range(rows))


def feet(left, top, wide, tall, _corner):
    """Returns the two feet under the body of an instrument."""
    insets, broad, high, corner = FEET
    return "".join(block("ink", place, top + tall - 4, broad, high, corner) for place in (left + insets[0], left + wide - insets[1]))


def grille(start, end, heights):
    """Returns the grille of an instrument as paper cuts."""
    return "".join(f'<path class="cut" d="M{start} {height}H{end}"/>' for height in heights)


@style.made
def screw_cap(tone="ink"):
    """Returns the screw cap of the aliquot vial with its lower edge at the origin, as one outline that opens at the middle of its top where a needle reaches the septum, over the paper that shows in the opening."""
    half, tall, corner = SCREW_CAP
    offsets, start, end = SCREW_CAP_RIDGES
    reach, depth, bend = SCREW_CAP_OPENING
    floor = depth - tall
    ridges = "".join(f'<path class="cut" d="M{offset} {start}L{offset} {end}"/>' for offset in offsets)
    outline = (
        f"M{corner - half} {-tall}L{-reach - bend} {-tall}Q{-reach} {-tall} {-reach} {bend - tall}L{-reach} {floor - bend}Q{-reach} {floor} {bend - reach} {floor}"
        f"L{reach - bend} {floor}Q{reach} {floor} {reach} {floor - bend}L{reach} {bend - tall}Q{reach} {-tall} {reach + bend} {-tall}L{half - corner} {-tall}"
        f"Q{half} {-tall} {half} {corner - tall}L{half} {-corner}Q{half} 0 {half - corner} 0L{corner - half} 0Q{-half} 0 {-half} {-corner}L{-half} {corner - tall}Q{-half} {-tall} {corner - half} {-tall}Z"
    )
    behind = block("hole", -reach, -tall - style.CUT, 2 * reach, depth + style.CUT, bend)
    return behind + f'<path class="{style.haloed(tone)}" d="{outline}"/>' + ridges


@style.made
def aliquot_vial(content="sample", tone="second", coded=True, part=style.unmoved):
    """Returns the capped glass vial of an aliquot seen from the side as the extract it holds, its see-through shell, its code plate and its screw cap. The extract goes through `part` with its name, which returns it as what a scene colours on its own."""
    extract = part("extract", f'<path class="{content}" d="{ALIQUOT_EXTRACT}"/>') if content else ""
    plate = style.code_plate(*ALIQUOT_PLATE, tone, bearer="aliquot-vial") if coded else ""
    top = style.group(screw_cap(tone), f"translate({style.point(ALIQUOT_NECK)})")
    return extract + f'<path class="{style.outlined(tone)}" d="{ALIQUOT_GLASS}"/>' + plate + top


def caps(centres, tone="second"):
    """Returns the aliquot vials that stand at these places seen from above, each a cap open at its middle."""
    radius, opening = PLACE
    if not centres:
        return ""
    return f'<path class="{style.haloed(tone)}" d="{discs(centres, radius)}"/><path class="hole" d="{discs(centres, opening)}"/>'


def extract_top(tone="ink"):
    """Returns the shut extract vial seen from above about the middle of its cap, the cap as wide as the one of an aliquot vial over the strap of its hinge."""
    return block(style.haloed(tone), *EXTRACT_TOP_STRAP) + f'<path class="{style.haloed(tone)}" d="{discs([(0, 0)], PLACE[0])}"/>'


def place_mark(tone="second"):
    """Returns the mark of the place a vial is given, a dot of the colour of the vial about its middle."""
    return f'<circle class="{style.haloed(tone)}" cx="0" cy="0" r="{PLACE_MARK}"/>'


def vial_box(filled=None, tone="accent", vials="second"):
    """Returns the open vial box seen from above, a body with a square cell for every place under the numerals of its columns and beside the letters of its rows, and a vial in each cell unless the filled places are given by column and row."""
    spots = places(*BOX_GRID, VIAL_BOX_FIRST)
    cells = f'<path class="hole" d="{squares(spots.values(), *CELL)}"/>'
    standing = caps([spots[place] for place in sorted(spots if filled is None else filled)], vials)
    return block(tone, *VIAL_BOX) + cells + headings(*BOX_GRID, VIAL_BOX_FIRST, VIAL_BOX_SIGNS) + standing


def vial_box_body(tone="accent", coded=True):
    """Returns the body of the vial box seen from the front and, where a scan is expected, its code plate on its front."""
    plate = style.code_plate(*VIAL_BOX_PLATE, tone, bearer="vial-box") if coded else ""
    return block(style.haloed(tone), *VIAL_BOX_BODY) + plate


def vial_box_lid(tone="accent"):
    """Returns the lid of the vial box seen from the front, where it sits on the body."""
    return block(style.haloed(tone), *VIAL_BOX_LID)


def vial_box_shut(tone="accent", coded=True):
    """Returns the shut vial box seen from the front, its lid over its body and, where a scan is expected, its code plate on its front."""
    return vial_box_body(tone, coded) + vial_box_lid(tone)


@style.made
def vial_holder(filled=(), tone="ink", vials="second"):
    """Returns the vial holder of the sampler seen from above, a block with a round well for every place under the numerals of its columns and beside the letters of its rows, a cut corner beside its first place and a grip at its front, with a vial in each filled place given by column and row."""
    spots = places(*HOLDER_GRID, HOLDER_FIRST)
    body = f'<path class="{tone}" d="{HOLDER}"/>' + block(tone, *HOLDER_GRIP) + block("hole", *HOLDER_SLOT)
    wells = f'<path class="hole" d="{discs(spots.values(), WELL)}"/>'
    return body + wells + headings(*HOLDER_GRID, HOLDER_FIRST, HOLDER_SIGNS) + caps([spots[place] for place in sorted(filled)], vials)


@style.made
def solvent_bottle(space):
    """Returns a solvent bottle from the upper left of its drawing, its cap on its shoulders, with the space over its solvent as paper."""
    left, top, wide, corner = BOTTLE_SPACE
    return f'<path class="mass" d="{BOTTLE}"/>' + block("hole", left, top, wide, space, corner)


def tube(start, end):
    """Returns a tube as an ink bar of the smallest width with round ends, from one point to another on a level or on a plumb line."""
    reach = style.CUT / 2
    left, top = (min(start[axis], end[axis]) - reach for axis in (0, 1))
    wide, tall = (abs(start[axis] - end[axis]) + 2 * reach for axis in (0, 1))
    return block("ink", left, top, wide, tall, reach)


def bottle_tube():
    """Returns the tube that leaves the cap of a solvent bottle and rises over it, from the upper left of the drawing of the bottle."""
    return tube((BOTTLE_CAP, 1), (BOTTLE_CAP, -BOTTLE_TUBE))


def feed_line():
    """Returns the line that gathers the tubes of the four solvent bottles over them, goes down the left side of the stack and enters it under its top corner."""
    stood, bottles = BOTTLES
    left, top, _, _, corner = CHROMATOGRAPH
    over, side, enters = stood - BOTTLE_TUBE, left - FEED_ASIDE, top + corner
    return tube((bottles[-1][0] + BOTTLE_CAP, over), (side, over)) + tube((side, over), (side, enters)) + tube((side, enters), (left + 1, enters))


@style.made
def standing_bottle(part=style.unmoved):
    """Returns a solvent bottle that stands on its own, from the upper left of its drawing, full to the top of its inside, with the tube that leaves its cap. Its solvent goes through `part` as `liquid`, cut by the inside of the bottle, and a scene sets how full the bottle is by the height of that part from its foot. The cut laps under the walls and the foot, so that no paper shows between them and the solvent."""
    left, top, wide, corner = BOTTLE_SPACE
    right = left + wide
    inside = f"M{left} {top + corner}Q{left} {top} {left + corner} {top}H{right - corner}Q{right} {top} {right} {top + corner}V{number(BOTTLE_FOOT)}H{left}Z"
    room = (left - BOTTLE_LAP, top, wide + 2 * BOTTLE_LAP, BOTTLE_FOOT + BOTTLE_LAP - top)
    cut = '<clipPath id="solvent">{}</clipPath>'.format(block("ink", *room, 0))
    return f'<path class="mass" d="{BOTTLE}"/><path class="hole" d="{inside}"/>{cut}<g clip-path="url(#solvent)">' + part("liquid", block("ink", *room, 0)) + "</g>" + bottle_tube()


def holder_front(filled=(), vials="second"):
    """Returns the vial holder seen from the front as it stands in the sampler, from the left end of its top, with the cap of a vial over each filled column."""
    wide, tall, corner = TRAY
    first, step = TRAY_PLACES
    broad, high, sunk, bend = TRAY_VIAL
    standing = "".join(block(style.haloed(vials), first + step * column - broad / 2, -sunk - high, broad, high, bend) for column in filled)
    return block("ink", 0, 0, wide, tall, corner) + standing


def sampler_arm(part=style.unmoved):
    """Returns the arm of the sampler about the point where it rides its rail, a carriage over its needle, which goes through `part` as what a scene moves on its own."""
    top, tip = ARM_NEEDLE
    return block("mass", *ARM_CARRIAGE) + part("needle", f'<path class="light" d="M0 {top}L0 {tip}"/>')


def sampler_door(window=CHROMATOGRAPH_WINDOW, grip=CHROMATOGRAPH_GRIP):
    """Returns the see-through door of a sampler from the upper left corner of its window, a frame with a grip. The frame bends as far outside the corners of the window as leaves its inner side their radius."""
    _, _, wide, tall, corner = window
    return "".join(block(name, 0, 0, wide, tall, corner + style.STROKE / 2) for name in ("shell-halo", "shell")) + block("mass", *grip)


def sampler_pivots():
    """Returns the points the parts of the sampler turn or stretch about, in the drawing of the chromatograph. The door folds about a hinge on the left wall of the stack, so that the open door stands clear of it, the holder tilts about its middle where it stands in the sampler, and the needle stretches from its top under the carriage."""
    wide, tall, _ = TRAY
    return {"door": (CHROMATOGRAPH_HINGE, CHROMATOGRAPH_WINDOW[1]), "holder": (CHROMATOGRAPH_TRAY[0] + wide / 2, CHROMATOGRAPH_TRAY[1] + tall / 2), "needle": (CHROMATOGRAPH_ARM[0], CHROMATOGRAPH_ARM[1] + ARM_NEEDLE[0])}


def rows_pivots():
    """Returns the points the parts of the sampler with rows turn about, in the drawing of its chromatograph. The door folds about a hinge on the left wall of the stack, so that the open door stands clear of it, and the holder tilts about its middle where it stands in the sampler. The bar, the arm and the needle only slide."""
    wide, tall, _ = ROWS_BLOCK
    return {"door": (CHROMATOGRAPH_HINGE, ROWS_WINDOW[1]), "holder": (ROWS_HOLDER[0] + wide / 2, ROWS_HOLDER[1] + tall / 2)}


def place_name(column, row):
    """Returns the name of a place as its headings read it, the letter of its row before the numeral of its column, in lower case."""
    return f"{ROWS[row]}{COLUMNS[column]}".lower()


def rows_place(column, row):
    """Returns the middle of the well of a place of the holder with rows, from the upper left corner of its top."""
    (across, down), (wide, deep) = ROWS_PLACES
    return (across + wide * column, down + deep * row)


@style.made
def rows_vial(tone="second"):
    """Returns a vial that stands in a well of the holder with rows, about the middle of that well. It ends flat there, so that the near half of the well shows in front of it."""
    broad, high, bend = ROWS_VIAL
    half = broad / 2
    return f'<path class="{tone}" d="M{number(-half)} 0V{number(bend - high)}Q{number(-half)} {number(-high)} {number(bend - half)} {number(-high)}H{number(half - bend)}Q{number(half)} {number(-high)} {number(half)} {number(bend - high)}V0Z"/>'


@style.made
def rows_holder(samples=(), blanks=(), vials="second", part=style.unmoved):
    """Returns the vial holder as it stands in the sampler, seen from the front and a little from above, from the upper left corner of its top. Its rows lie one behind the other, the first at the back, over a line and its front face, with a well for every place. A vial stands in the place of each sample and a vial of the colour of the blanks in the place of each blank, both given by column and row. Each vial goes through `part` as `vial-` and the name of its place, which returns it as what a scene shows, hides and colours on its own."""
    wide, tall, corner = ROWS_BLOCK
    face, line = ROWS_FRONT
    reach, depth = ROWS_WELL
    columns, rows = HOLDER_GRID
    wells = "".join(f'<ellipse class="hole" cx="{number(across)}" cy="{number(down)}" rx="{reach}" ry="{depth}"/>' for across, down in (rows_place(column, row) for row in range(rows) for column in range(columns)))
    tones = {place: vials for place in samples} | {place: BLANK for place in blanks}
    standing = "".join(part(f"vial-{place_name(*place)}", style.group(rows_vial(tone), "translate({} {})".format(*map(number, rows_place(*place))))) for place, tone in sorted(tones.items(), key=lambda stood: stood[0][::-1]))
    return block("ink", 0, 0, wide, tall - face - line / 2, corner) + block("ink", 0, tall - face + line / 2, wide, face - line / 2, min(corner, (face - line / 2) / 2)) + wells + standing


@style.made
def rows_arm(dipped=False, part=style.unmoved):
    """Returns the arm of the sampler with rows about the point where it rides its bar, a carriage over a shaft that tapers, both over a paper outline that sets them apart from the holder. The needle goes through `part` as what a scene slides out of the shaft, and stands inside the shaft unless it is dipped."""
    top, straight, end, half = ROWS_SHAFT
    wide, reach = ROWS_NEEDLE
    thin = wide / 2
    around = block("hole", -half - ROWS_OUTLINE, top, 2 * (half + ROWS_OUTLINE), end - top + ROWS_OUTLINE, half + ROWS_OUTLINE)
    needle = part("needle", block("ink", -thin, end - (0 if dipped else reach), wide, reach, thin))
    shaft = f'<path class="ink" d="M{-half} {top}V{straight}L{-thin} {end}H{thin}L{half} {straight}V{top}Z"/>'
    left, upper, wide, tall, corner = ARM_CARRIAGE
    carriage = block("hole", left - ROWS_OUTLINE, upper - ROWS_OUTLINE, wide + 2 * ROWS_OUTLINE, tall + 2 * ROWS_OUTLINE, corner + ROWS_OUTLINE) + block("ink", *ARM_CARRIAGE)
    return around + needle + shaft + carriage


def rows_bar(place=(0, 0), dipped=False, part=style.unmoved):
    """Returns the bar of the sampler with rows over a place of the holder, given by column and row, over a paper outline that sets it apart from the holder, with the arm on it. The bar goes through `part` as what a scene brings down over a row, and the arm as what it slides over a column."""
    left, right, rest = ROWS_BAR
    reach = style.LIGHT / 2 + ROWS_OUTLINE
    across, down = rows_place(*place)
    around = block("hole", left - reach, -reach, right - left + 2 * reach, 2 * reach, reach)
    arm = part("arm", style.group(rows_arm(dipped, part), f"translate({number(ROWS_HOLDER[0] + across)} 0)"))
    return part("bar", style.group(around + f'<path class="light" d="M{left} 0L{right} 0"/>' + arm, f"translate(0 {number(rest + down - ROWS_PLACES[0][1])})"))


def ion(polarity="positive", tone="sample"):
    """Returns an ion about its middle, a disc of the colour of the extract with the sign of its charge as a paper cut."""
    return f'<circle class="{style.haloed(tone)}" cx="0" cy="0" r="{ION}"/><path class="cut" d="{ION_SIGNS[polarity]}"/>'


def spectrum_foot():
    """Returns the middle of the baseline of the spectrum, about which its sticks rise."""
    (left, right), floor = SPECTRUM_BASE
    return ((left + right) / 2, floor)


def spectrum_base():
    """Returns the baseline of the spectrum that stands over the mass spectrometer."""
    (left, right), floor = SPECTRUM_BASE
    return f'<path class="light" d="M{left} {floor}L{right} {floor}"/>'


def stick(across, height):
    """Returns one stick of a spectrum at a place across, as tall as a height. It stands on the upper edge of the baseline, so that its round foot stays inside that line however tall the stick is drawn."""
    _, floor = SPECTRUM_BASE
    return f'<path class="light" d="M{across} {number(floor - style.LIGHT / 2)}L{across} {floor - height}"/>'


def sticks(heights, kept=None):
    """Returns the sticks of a spectrum, one as tall as each height that is not nothing, all of them unless the ones to keep are given by their place."""
    first, step = SPECTRUM_STICKS
    places = range(len(heights)) if kept is None else kept
    return "".join(stick(first + step * place, heights[place]) for place in places if heights[place])


def peak_spectrum(part=style.unmoved):
    """Returns the sticks of the spectrum that gathers one peak for each ion that lands. Each goes through `part` as `peak-` and its count from the left, from 1, and a scene raises it from the baseline."""
    first, step = PEAK_STICKS
    return "".join(part(f"peak-{place + 1}", stick(first + step * place, height)) for place, height in enumerate(PEAKS))


def survey_spectrum():
    """Returns the sticks of the survey spectrum without the one of the precursor."""
    return sticks(SURVEY, [place for place in range(len(SURVEY)) if place != PRECURSOR])


def precursor_stick():
    """Returns the stick of the precursor in the survey spectrum."""
    return sticks(SURVEY, [PRECURSOR])


def fragment_spectrum():
    """Returns the sticks of the fragment spectrum, which stand at and below the place of the precursor."""
    return sticks(FRAGMENTS)


def cloud(tone="ink"):
    """Returns a cloud about its middle as one outline, two lobes over a flat base with round ends."""
    reach, top, bottom = CLOUD_BASE
    bend = (bottom - top) / 2
    middle, swell = top + bend, ROUNDING * bend
    far, near = number(reach + bend), number(reach + swell)
    high, low = number(middle - swell), number(middle + swell)
    base = (
        f"M{-reach} {top}L{reach} {top}C{near} {top} {far} {high} {far} {number(middle)}C{far} {low} {near} {bottom} {reach} {bottom}"
        f"L{-reach} {bottom}C-{near} {bottom} -{far} {low} -{far} {number(middle)}C-{far} {high} -{near} {top} {-reach} {top}Z"
    )
    return f'<path class="{style.haloed(tone)}" d="{base}{"".join(discs([centre], radius) for centre, radius in CLOUD_LOBES)}"/>'


def stack(sampler, shut, seam, plate, lines, bottled=True, fed=False):
    """Returns a liquid chromatograph seen from the front, a stack around its sampler and the door over it, with its seam, its code plate and its grille below. Four solvent bottles stand on it when `bottled`. When `fed`, a tube leaves the cap of each bottle that stands on it, and the line that gathers the tubes goes down its left side into it."""
    top, stood = BOTTLES
    bottles = "".join(style.group(solvent_bottle(space) + (bottle_tube() if fed else ""), f"translate({left} {top})") for left, space in stood) if bottled else ""
    below = f'<path class="cut" d="{seam}"/>' + style.code_plate(*plate, bearer="liquid-chromatograph") + grille(*lines)
    return (feed_line() if fed else "") + feet(*CHROMATOGRAPH) + block("ink", *CHROMATOGRAPH) + bottles + sampler + shut + below


def liquid_chromatograph(filled=(0,), arm=0, door=True, part=style.unmoved):
    """Returns the liquid chromatograph seen from the front, a stack under four solvent bottles. Its sampler shows behind a see-through door, the arm on its rail over a column of the holder and the holder with a vial in each filled column. Its code plate and its grille stand below. The arm, the holder and the door go through `part` with their names, which returns each as what a scene moves on its own."""
    carrier = part("arm", style.group(sampler_arm(part), f"translate({number(CHROMATOGRAPH_ARM[0] + TRAY_PLACES[1] * arm)} {CHROMATOGRAPH_ARM[1]})"))
    holder = part("holder", style.group(holder_front(filled), f"translate({style.point(CHROMATOGRAPH_TRAY)})"))
    sampler = block("hole", *CHROMATOGRAPH_WINDOW) + f'<path class="light" d="{CHROMATOGRAPH_RAIL}"/>' + carrier + holder
    shut = part("door", style.group(sampler_door(), f"translate({CHROMATOGRAPH_WINDOW[0]} {CHROMATOGRAPH_WINDOW[1]})")) if door else ""
    return stack(sampler, shut, CHROMATOGRAPH_SEAM, CHROMATOGRAPH_PLATE, CHROMATOGRAPH_GRILLE)


def rows_chromatograph(samples=((0, 0),), blanks=(), place=(0, 0), dipped=False, door=True, vials="second", part=style.unmoved, bottled=True):
    """Returns the liquid chromatograph whose sampler shows every place of its holder, seen from the front, under its four solvent bottles when `bottled`, with the line that feeds it from them. The holder stands behind a see-through door with its rows one behind the other, a vial in the place of each sample and of each blank, and the bar stands over a place with the arm on it, its needle in the vial when dipped. The holder, each vial in it, the bar, the arm, the needle and the door go through `part` with their names, which returns each as what a scene moves on its own."""
    holder = part("holder", style.group(rows_holder(samples, blanks, vials, part), "translate({} {})".format(*map(number, ROWS_HOLDER))))
    sampler = block("hole", *ROWS_WINDOW) + holder + rows_bar(place, dipped, part)
    shut = part("door", style.group(sampler_door(ROWS_WINDOW, ROWS_GRIP), f"translate({ROWS_WINDOW[0]} {ROWS_WINDOW[1]})")) if door else ""
    return stack(sampler, shut, ROWS_SEAM, ROWS_PLATE, ROWS_GRILLE, bottled, fed=True)


@style.made
def mass_spectrometer(inlet=False):
    """Returns the mass spectrometer seen from the front, a body cut open on the way of its ions, from the source at the left through the rods of the separator to the detector at the right, over its grille. Its inlet is the line that carries what leaves the chromatograph into its source."""
    way = f'<path class="ink" d="{SPECTROMETER_SOURCE}"/>' + "".join(block("ink", *rod) for rod in SPECTROMETER_RODS) + f'<path class="ink" d="{SPECTROMETER_DETECTOR}"/>'
    line = f'<path class="light" d="{TRANSFER}"/>' if inlet else ""
    return feet(*SPECTROMETER) + block("ink", *SPECTROMETER) + block("hole", *SPECTROMETER_WINDOW) + way + grille(*SPECTROMETER_GRILLE) + line


def unloaded(name, drawing):
    """Returns nothing for the holder of the sampler and every other part as it is, which draws the chromatograph before a holder is set in it."""
    return "" if name == "holder" else drawing


def lcms_system(part=style.unmoved):
    """Returns the liquid chromatograph and the mass spectrometer side by side, the inlet of the one against the side of the other. The parts of the chromatograph go through `part`."""
    return liquid_chromatograph(part=part) + mass_spectrometer(inlet=True)


def cold_box():
    """Returns the shut vial box small about its middle, every stroke at its constant, and the place where its middle stands when the box rests on the upper shelf of the freezer."""
    _, top, _, tall = style.FREEZER_SHELVES[0]
    across, middle = VIAL_BOX_MIDDLE
    drawing = style.scaled(vial_box_shut(coded=False), COLD_BOX, (-COLD_BOX * across, -COLD_BOX * middle))
    return drawing, (style.FREEZE_SHELF[0], top + tall - COLD_BOX * (VIAL_BOX_FOOT[1] - middle))


def deep_freezer():
    """Returns the upright freezer of the vial boxes with its door away, its display at their temperature, with a code of its own."""
    return style.freezer(temperature=COLD_READING, bearer="deep-freezer")


def cold_store():
    """Returns the upright freezer of the vial boxes, its display at their temperature, with the small vial box on its upper shelf."""
    drawing, place = cold_box()
    return deep_freezer() + style.group(drawing, f"translate({style.point(place)})")


FORMS = {
    "aliquot-vial": aliquot_vial,
    "vial-box": vial_box,
    "vial-box-empty": lambda: vial_box(filled=()),
    "vial-box-shut": vial_box_shut,
    "vial-holder": lambda: vial_holder([(0, 0)]),
    "liquid-chromatograph": liquid_chromatograph,
    "liquid-chromatograph-rows": rows_chromatograph,
    "mass-spectrometer": mass_spectrometer,
    "lcms-system": lcms_system,
    "ion-positive": lambda: mass_spectrometer(inlet=True) + style.group(ion("positive"), f"translate({number(ION_WAY[0][0] + ION_WAY[1] / 2)} {ION_WAY[0][1]})"),
    "ion-negative": lambda: mass_spectrometer(inlet=True) + style.group(ion("negative"), f"translate({number(ION_WAY[0][0] + ION_WAY[1] / 2)} {ION_WAY[0][1]})"),
    "survey-spectrum": lambda: spectrum_base() + survey_spectrum() + precursor_stick(),
    "fragment-spectrum": lambda: spectrum_base() + fragment_spectrum(),
    "peak-spectrum": lambda: spectrum_base() + peak_spectrum(),
    "cloud": lambda: style.group(cloud(), f"translate({style.TILE // 2} {style.TILE // 2})"),
    "place-mark": lambda: style.group(place_mark(), f"translate({style.TILE // 2} {style.TILE // 2})"),
    "vial-top": lambda: style.group(caps([(0, 0)]), f"translate({style.TILE // 2} {style.TILE // 2})"),
    "vial-top-blank": lambda: style.group(caps([(0, 0)], BLANK), f"translate({style.TILE // 2} {style.TILE // 2})"),
    "vial-standing": lambda: style.group(rows_vial(), f"translate({style.TILE // 2} {style.TILE // 2})"),
    "vial-standing-blank": lambda: style.group(rows_vial(BLANK), f"translate({style.TILE // 2} {style.TILE // 2})"),
    "cold-store": cold_store,
}
