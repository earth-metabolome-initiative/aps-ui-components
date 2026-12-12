"""Writes bead-milling.svg, the looping illustration of the bead milling step."""

import math
import random
from dataclasses import dataclass
from pathlib import Path

LOOP = 14.4

LINEAR = "linear"
STEP = "step-end"
GRAVITY = (0.333, 0.0, 0.667, 0.333)
RISE = (0.333, 0.667, 0.667, 1.0)
GLIDE = (0.65, 0.0, 0.35, 1.0)
ARRIVE = (0.22, 1.0, 0.36, 1.0)
SWAY = (0.37, 0.0, 0.63, 1.0)
DRIFT = (0.5, 0.0, 0.3, 1.0)

HOME = 78
SHAKER = 216
BASELINE = 196
SEATED = -26.0
CARRIED = -96.0

FLAKES_ENTER = 0.35
FLAKES_FALL = 0.95
BEADS_ENTER = 1.75
BEADS_FALL = 2.40
CAP_ENTERS = 3.40
CAP_CLOSES = 3.90
CARRY = 4.55
SHAKE = 6.15

BEAD_WALL = 14.5
BEAD_FLOOR = -7.5
BEAD_CEILING = -58.0
FLAKE_WALL = 11.0
FLAKE_FLOOR = -10.5
FLAKE_CEILING = -46.0
DUST_WALL = 17.0
DUST_FLOOR = -4.5
DUST_CEILING = -61.0

BEAD_OUTLINE = (
    "M5,0A5,5 0 1,1 -5,0A5,5 0 1,1 5,0Z"
    "M-0.5,-2.2A1.25,1.25 0 1,0 -3,-2.2A1.25,1.25 0 1,0 -0.5,-2.2Z"
)
SHAKER_BLOCKS = [
    (-51.5, -79.5, -26.5, 1.5),
    (26.5, -79.5, 51.5, 1.5),
    (-51.5, -21.5, 51.5, 1.5),
]


def beat_times():
    """The instants the beads reach a wall, starting when the field turns on."""
    times = [SHAKE]
    for duration in [0.22, 0.17, 0.14] + [0.125] * 24 + [0.15, 0.19]:
        times.append(times[-1] + duration)
    return times


BEATS = beat_times()
STILL = BEATS[-1]
RETURN = STILL + 0.88
CHECK = RETURN + 1.40
RESET = LOOP - 0.35


@dataclass
class Stop:
    seconds: float
    values: tuple
    easing: object = LINEAR


class Track:
    """The keyframes of one animated property across the loop."""

    def __init__(self, *values):
        self.stops = [Stop(0.0, values)]

    @property
    def last(self):
        return self.stops[-1]

    def hold(self, until):
        if until > self.last.seconds:
            self.stops.append(Stop(until, self.last.values))
        return self

    def to(self, at, *values, easing=LINEAR):
        if at <= self.last.seconds:
            raise ValueError(f"stop at {at} does not follow {self.last.seconds}")
        self.last.easing = easing
        self.stops.append(Stop(at, values))
        return self

    def jump(self, at, *values):
        return self.to(at, *values, easing=STEP)

    def closed(self):
        self.hold(LOOP)
        if self.last.values != self.stops[0].values:
            raise ValueError(f"loop ends on {self.last.values}, starts on {self.stops[0].values}")
        return self

    def at(self, seconds):
        for start, end in zip(self.stops, self.stops[1:]):
            if seconds <= end.seconds:
                progress = (seconds - start.seconds) / (end.seconds - start.seconds)
                share = eased(start.easing, progress)
                return tuple(
                    before + (after - before) * share
                    for before, after in zip(start.values, end.values)
                )
        return self.last.values


def bezier(parameter, first, second):
    inverse = 1 - parameter
    return (
        3 * inverse * inverse * parameter * first
        + 3 * inverse * parameter * parameter * second
        + parameter**3
    )


def eased(easing, progress):
    if easing == LINEAR:
        return progress
    if easing == STEP:
        return 0.0 if progress < 1 else 1.0
    low, high = 0.0, 1.0
    for _ in range(40):
        middle = (low + high) / 2
        if bezier(middle, easing[0], easing[2]) < progress:
            low = middle
        else:
            high = middle
    return bezier((low + high) / 2, easing[1], easing[3])


def number(value):
    text = f"{value:.2f}".rstrip("0").rstrip(".")
    return "0" if text in ("-0", "") else text


def percent(seconds):
    return f"{seconds / LOOP * 100:.3f}".rstrip("0").rstrip(".") + "%"


def shift(horizontal, vertical):
    return f"transform:translate({number(horizontal)}px,{number(vertical)}px)"


def across(horizontal):
    return f"transform:translateX({number(horizontal)}px)"


def lift(vertical):
    return f"transform:translateY({number(vertical)}px)"


def pose(horizontal, vertical, degrees):
    return f"{shift(horizontal, vertical)} rotate({number(degrees)}deg)"


def size(scale):
    return f"transform:scale({number(scale)})"


def opacity(value):
    return f"opacity:{number(value)}"


def dash(offset):
    return f"stroke-dashoffset:{number(offset)}"


def keyframes(name, track, declaration):
    stops = track.closed().stops
    kept = [
        stop
        for index, stop in enumerate(stops)
        if index in (0, len(stops) - 1)
        or not stops[index - 1].values == stop.values == stops[index + 1].values
    ]
    rules = []
    for index, stop in enumerate(kept):
        rule = declaration(*stop.values)
        if index + 1 < len(kept) and stop.easing != LINEAR:
            easing = stop.easing
            if easing != STEP:
                easing = f"cubic-bezier({','.join(number(value) for value in easing)})"
            rule += f";animation-timing-function:{easing}"
        rules.append(f"{percent(stop.seconds)}{{{rule}}}")
    moments = [rule.split("{")[0] for rule in rules]
    if len(moments) != len(set(moments)):
        raise ValueError(f"{name} has two stops at one moment")
    return f"@keyframes {name}{{{''.join(rules)}}}"


class Sheet:
    """The animation rules of the illustration."""

    def __init__(self):
        self.names = []
        self.frames = []

    def animate(self, part, *tracks):
        animations = []
        for index, (track, declaration) in enumerate(tracks):
            animation = f"bead-milling-{part}" + (f"-{index + 1}" if index else "")
            self.frames.append(keyframes(animation, track, declaration))
            animations.append(animation)
        self.names.append(
            f".bead-milling .{part}{{animation-name:{','.join(animations)}}}"
        )


@dataclass(frozen=True)
class Pose:
    horizontal: float
    vertical: float
    degrees: float = 0.0


@dataclass(frozen=True)
class Flake:
    outline: str
    hover: Pose
    pile: Pose
    breaks: tuple


@dataclass(frozen=True)
class Bead:
    hover: Pose
    pile: Pose
    rest: Pose
    lag: float
    entry: float
    fall: float


@dataclass
class Burst:
    seconds: float
    horizontal: float
    vertical: float
    count: int


FLAKES = [
    Flake(
        "M-8,-1.5L-3,-7.5L5,-6L8,0.5L3.5,7L-5,5.5Z",
        Pose(-10.5, -101, -20),
        Pose(-9.5, -10.5, -8),
        (3, 9, 16),
    ),
    Flake(
        "M-6,-4L2.5,-6.5L7,0.5L1.5,6L-6,3Z",
        Pose(9.5, -102, 25),
        Pose(8.5, -9.5, 14),
        (5, 12, 20),
    ),
    Flake(
        "M-4.5,-4.5L3.5,-5L5.5,1.5L-0.5,5.5L-5.5,1Z",
        Pose(0, -110, 5),
        Pose(-0.5, -21.5, 33),
        (7, 14, 23),
    ),
]
FLAKE_SIZES = (1.0, 0.74, 0.46, 0.0)
BURST_COUNTS = (3, 3, 4)

BEADS = [
    Bead(Pose(-13, -104), Pose(-11.5, -23), Pose(-13, -24), 0.0, 0.0, 0.0),
    Bead(Pose(13, -104), Pose(11, -21), Pose(13.2, -24.5), 0.042, 0.12, 0.2),
    Bead(Pose(0, -104), Pose(0.5, -32), Pose(0.4, -28.5), 0.084, 0.06, 0.4),
]


def bed_rows():
    """The resting places of the powder, bottom row first."""
    rows = []
    for row in range(5):
        count = 4 if row == 4 else 6 + row % 2
        rows.append(
            [((index - (count - 1) / 2) * 5.2, -5 - 4.5 * row) for index in range(count)]
        )
    return rows


def flake_hops(chance):
    """Where each flake is knocked to on every beat, kept apart from the others."""
    places = [flake.pile for flake in FLAKES]
    hops = [[] for _ in FLAKES]
    for beat in range(1, max(flake.breaks[-1] for flake in FLAKES) + 1):
        for index, flake in enumerate(FLAKES):
            if beat > flake.breaks[-1]:
                continue
            others = [
                places[other]
                for other, peer in enumerate(FLAKES)
                if other != index and beat <= peer.breaks[-1]
            ]
            reach = (3, 8) if beat <= 2 else (7, 22)
            places[index] = hop(places[index], others, chance, *reach)
            hops[index].append(places[index])
    return hops


def hop(position, others, chance, shortest, longest):
    """A place a flake is knocked to, biased toward the bottom of the vial."""
    apart = 11.0
    while True:
        apart -= 0.02
        horizontal = chance.uniform(-FLAKE_WALL, FLAKE_WALL)
        vertical = FLAKE_FLOOR - abs(chance.gauss(0, 14))
        distance = math.hypot(horizontal - position.horizontal, vertical - position.vertical)
        crowded = any(
            math.hypot(horizontal - other.horizontal, vertical - other.vertical) < apart
            for other in others
        )
        if vertical >= FLAKE_CEILING and shortest <= distance <= longest and not crowded:
            turn = chance.choice((-1, 1)) * chance.uniform(35, 110)
            return Pose(horizontal, vertical, position.degrees + turn)


def flake_tracks(index, flake, hops, bursts):
    enter = FLAKES_ENTER + 0.05 * index
    drop = FLAKES_FALL + 0.07 * index
    hover, pile = flake.hover, flake.pile
    place = Track(hover.horizontal, hover.vertical - 6, hover.degrees)
    place.hold(enter).to(enter + 0.3, hover.horizontal, hover.vertical, hover.degrees, easing=ARRIVE)
    place.hold(drop).to(drop + 0.34, pile.horizontal, pile.vertical, pile.degrees, easing=GRAVITY)
    place.to(drop + 0.41, pile.horizontal, pile.vertical - 3.5, pile.degrees + 7, easing=RISE)
    place.to(drop + 0.48, pile.horizontal, pile.vertical, pile.degrees, easing=GRAVITY)
    place.hold(BEATS[0])
    scale = Track(0.7).hold(enter).to(enter + 0.3, 1.0, easing=ARRIVE)
    shown = Track(0.0).hold(enter).to(enter + 0.2, 1.0)

    for beat, position in enumerate(hops, start=1):
        place.to(BEATS[beat], position.horizontal, position.vertical, position.degrees)
        if beat in flake.breaks:
            step = flake.breaks.index(beat)
            scale.hold(BEATS[beat]).to(BEATS[beat] + 0.07, FLAKE_SIZES[step + 1])
            bursts.append(
                Burst(BEATS[beat], position.horizontal, position.vertical, BURST_COUNTS[step])
            )
    shown.jump(BEATS[flake.breaks[-1]] + 0.07, 0.0)
    place.jump(RESET, hover.horizontal, hover.vertical - 6, hover.degrees)
    scale.jump(RESET, 0.7)
    return place, scale, shown


def reflections(vertical, travel):
    """Splits one flight into the legs before and after it meets the floor or the ceiling."""
    target = vertical + travel
    if target > BEAD_FLOOR:
        return [((BEAD_FLOOR - vertical) / travel, BEAD_FLOOR), (1.0, 2 * BEAD_FLOOR - target)]
    if target < BEAD_CEILING:
        return [((BEAD_CEILING - vertical) / travel, BEAD_CEILING), (1.0, 2 * BEAD_CEILING - target)]
    return [(1.0, target)]


def bead_travel(vertical, beat, chance):
    """How far a bead rises or falls on its way to the opposite wall."""
    if beat == len(BEATS) - 1:
        return chance.uniform(-50, -36) - vertical
    reach = chance.uniform(14, 46) * (0.35, 0.7)[beat - 1] if beat <= 2 else chance.uniform(14, 46)
    middle = (BEAD_FLOOR + BEAD_CEILING) / 2
    if vertical > BEAD_FLOOR - 1:
        return -reach
    if vertical < BEAD_CEILING + 1:
        return reach
    upward = 0.8 if vertical > middle + 8 else 0.2 if vertical < middle - 8 else 0.5
    return -reach if chance.random() < upward else reach


def bead_tracks(bead, chance):
    enter = BEADS_ENTER + bead.entry
    drop = BEADS_FALL + bead.fall
    hover, pile, rest = bead.hover, bead.pile, bead.rest
    sideways = Track(hover.horizontal).hold(drop).to(drop + 0.32, pile.horizontal, easing=GLIDE)
    height = Track(hover.vertical - 6).hold(enter).to(enter + 0.28, hover.vertical, easing=ARRIVE)
    height.hold(drop).to(drop + 0.32, pile.vertical, easing=GRAVITY)
    bounce(height, pile.vertical, 5.0, 1.4)
    shown = Track(0.0).hold(enter).to(enter + 0.2, 1.0)

    sideways.hold(BEATS[0] + bead.lag)
    height.hold(BEATS[0] + bead.lag)
    vertical = pile.vertical
    for beat in range(1, len(BEATS)):
        departure = sideways.last.seconds
        arrival = BEATS[beat] + bead.lag
        sideways.to(arrival, BEAD_WALL if beat % 2 else -BEAD_WALL)
        for share, vertical in reflections(vertical, bead_travel(vertical, beat, chance)):
            height.to(departure + share * (arrival - departure), vertical)

    landing = sideways.last.seconds + 0.34
    sideways.to(landing, rest.horizontal)
    height.to(landing, rest.vertical, easing=GRAVITY)
    bounce(height, rest.vertical, 4.5, 1.2)
    sideways.jump(RESET, hover.horizontal)
    height.jump(RESET, hover.vertical - 6)
    shown.jump(RESET, 0.0)
    return sideways, height, shown


def bounce(height, ground, first, second):
    start = height.last.seconds
    height.to(start + 0.09, ground - first, easing=RISE).to(start + 0.18, ground, easing=GRAVITY)
    height.to(start + 0.23, ground - second, easing=RISE).to(start + 0.28, ground, easing=GRAVITY)


def billiard(horizontal, vertical, heading, speed, start, end):
    """The corners of a straight flight bouncing inside the vial from start to end."""
    velocity = [math.cos(heading) * speed, math.sin(heading) * speed]
    limits = ((-DUST_WALL, DUST_WALL), (DUST_CEILING, DUST_FLOOR))
    place = [horizontal, vertical]
    seconds = start
    corners = []
    while True:
        waits = [
            ((limits[axis][1] if velocity[axis] > 0 else limits[axis][0]) - place[axis]) / velocity[axis]
            for axis in (0, 1)
        ]
        wait = min(min(waits), end - seconds)
        place = [place[axis] + velocity[axis] * wait for axis in (0, 1)]
        seconds += wait
        corners.append((seconds, place[0], place[1]))
        if seconds >= end:
            return corners
        axis = waits.index(min(waits))
        velocity[axis] = -velocity[axis]


def dust_tracks(bursts, chance):
    motes = []
    for burst in bursts:
        for _ in range(burst.count):
            birth = burst.seconds + chance.uniform(0.0, 0.05)
            origin = (
                min(DUST_WALL - 1, max(1 - DUST_WALL, burst.horizontal + chance.uniform(-3, 3))),
                min(DUST_FLOOR - 1, max(DUST_CEILING + 1, burst.vertical + chance.uniform(-3, 3))),
            )
            corners = billiard(
                *origin,
                chance.uniform(0, 2 * math.pi),
                chance.uniform(70, 170),
                birth,
                STILL + chance.uniform(0.0, 0.09),
            )
            motes.append((birth, origin, corners))

    lowest_first = sorted(motes, key=lambda mote: -mote[2][-1][2])
    tracks = []
    taken = 0
    for row, places in enumerate(bed_rows()):
        members = sorted(lowest_first[taken : taken + len(places)], key=lambda mote: mote[2][-1][1])
        taken += len(places)
        for (birth, origin, corners), place in zip(members, places):
            path = Track(*origin).hold(birth)
            for seconds, horizontal, vertical in corners:
                if seconds - path.last.seconds > 0.004:
                    path.to(seconds, horizontal, vertical)
            distance = math.hypot(place[0] - path.last.values[0], place[1] - path.last.values[1])
            path.to(path.last.seconds + 0.26 + 0.006 * distance + 0.035 * row, *place, easing=DRIFT)
            path.jump(RESET, *origin)
            shown = Track(0.0).jump(birth, 1.0).jump(RESET, 0.0)
            tracks.append((path, shown))
    if taken != len(motes):
        raise ValueError(f"{len(motes)} motes for {taken} resting places")
    return tracks


def vial_tracks():
    reach = SHAKER - HOME
    travel = Track(0.0).hold(CARRY + 0.15).to(CARRY + 0.90, reach, easing=GLIDE)
    travel.hold(RETURN + 0.40).to(RETURN + 1.10, 0.0, easing=GLIDE)
    height = Track(0.0).hold(CARRY).to(CARRY + 0.55, CARRIED, easing=GLIDE)
    height.hold(CARRY + 0.75).to(CARRY + 1.30, SEATED, easing=GLIDE)
    height.hold(RETURN).to(RETURN + 0.50, CARRIED, easing=GLIDE)
    height.hold(RETURN + 0.70).to(RETURN + 1.30, 0.0, easing=GLIDE)

    seconds = 0.0
    while seconds < LOOP:
        horizontal = travel.at(seconds)[0] - reach
        vertical = height.at(seconds)[0]
        for left, top, right, bottom in SHAKER_BLOCKS:
            gap = max(
                left - (horizontal + 23.5),
                (horizontal - 23.5) - right,
                top - (vertical + 1.5),
                (vertical - 73.5) - bottom,
            )
            if gap < 2.9:
                raise ValueError(f"vial {gap:.2f} from the shaker at {seconds:.3f} s")
        seconds += 0.002
    return travel, height


def field_tracks():
    wobble = Track(0.0).hold(BEATS[0])
    slide = Track(0.0).hold(BEATS[0])
    for beat in range(1, len(BEATS)):
        side = 1 if beat % 2 else -1
        wobble.to(BEATS[beat], -side * min(1.0, 0.4 + 0.2 * beat), easing=SWAY)
        slide.to(BEATS[beat], -side * 6.5, easing=SWAY)
    wobble.to(STILL + 0.14, 0.0, easing=SWAY)
    slide.to(STILL + 0.2, 0.0, easing=SWAY)
    glow = Track(0.0).hold(SHAKE - 0.30).to(SHAKE - 0.04, 1.0).hold(STILL).to(STILL + 0.25, 0.0)
    return wobble, slide, glow


def illustration():
    chance = random.Random(7)
    sheet = Sheet()
    parts = {"dust": [], "flakes": [], "beads": []}

    bursts = []
    hops = flake_hops(chance)
    for index, flake in enumerate(FLAKES):
        place, scale, shown = flake_tracks(index, flake, hops[index], bursts)
        sheet.animate(f"flake-{index + 1}", (place, pose), (shown, opacity))
        sheet.animate(f"flake-{index + 1}-size", (scale, size))
        pile = flake.pile
        parts["flakes"].append(
            f'<g class="live flake-{index + 1}" transform="translate({number(pile.horizontal)} '
            f'{number(pile.vertical)}) rotate({number(pile.degrees)})">'
            f'<path class="live flake-{index + 1}-size" d="{flake.outline}"/></g>'
        )

    for index, (path, shown) in enumerate(dust_tracks(bursts, chance)):
        sheet.animate(f"mote-{index + 1}", (path, shift), (shown, opacity))
        parts["dust"].append(f'<circle class="live mote-{index + 1}" r="1.6" opacity="0"/>')

    for index, bead in enumerate(BEADS):
        sideways, height, shown = bead_tracks(bead, chance)
        sheet.animate(f"bead-{index + 1}", (sideways, across), (shown, opacity))
        sheet.animate(f"bead-{index + 1}-height", (height, lift))
        parts["beads"].append(
            f'<g class="live bead-{index + 1}" transform="translate({number(bead.pile.horizontal)} 0)">'
            f'<path class="live bead-{index + 1}-height" transform="translate(0 '
            f'{number(bead.pile.vertical)})" d="{BEAD_OUTLINE}"/></g>'
        )

    cap = Track(-40.0).hold(CAP_ENTERS).to(CAP_ENTERS + 0.3, -32.0, easing=ARRIVE)
    cap.hold(CAP_CLOSES).to(CAP_CLOSES + 0.26, 1.2, easing=GLIDE).to(CAP_CLOSES + 0.38, 0.0, easing=ARRIVE)
    cap.jump(RESET, -40.0)
    capped = Track(0.0).hold(CAP_ENTERS).to(CAP_ENTERS + 0.2, 1.0).jump(RESET, 0.0)
    sheet.animate("cap", (cap, lift), (capped, opacity))

    travel, height = vial_tracks()
    wobble, slide, glow = field_tracks()
    sheet.animate("vial-travel", (travel, across))
    sheet.animate("vial-height", (height, lift))
    sheet.animate("vial-wobble", (wobble, across))
    sheet.animate("field", (slide, dash), (glow, opacity))

    sheet.animate("stage", (Track(0.0), across))
    fade = Track(1.0).hold(RESET - 0.27).to(RESET - 0.03, 0.0).hold(RESET + 0.03).to(RESET + 0.3, 1.0)
    sheet.animate("vial", (fade, opacity))
    stroke = Track(24.2).hold(CHECK).to(CHECK + 0.32, 0.0, easing=ARRIVE).jump(RESET, 24.2)
    checked = Track(0.0).jump(CHECK, 1.0).jump(RESET, 0.0)
    sheet.animate("check", (stroke, dash), (checked, opacity))

    style = "\n".join(
        [
            ".bead-milling{color:var(--color-text,#0f172b);"
            "--bead-milling-accent:var(--color-accent,#0084d1)}",
            "@media (prefers-color-scheme:dark){.bead-milling{color:var(--color-text,#f1f5f9);"
            "--bead-milling-accent:var(--color-accent,#00bcff)}}",
            ".bead-milling .sample{fill:var(--bead-milling-accent)}",
            ".bead-milling .flakes,.bead-milling .signal{stroke:var(--bead-milling-accent)}",
            f".bead-milling .live{{animation-duration:{number(LOOP)}s;animation-iteration-count:infinite;"
            "animation-timing-function:linear;animation-fill-mode:both}",
            "@media (prefers-reduced-motion:reduce){.bead-milling .live{animation:none}}",
            *sheet.names,
            *sheet.frames,
        ]
    )
    return f"""<svg xmlns="http://www.w3.org/2000/svg" class="bead-milling" viewBox="28 12 264 198" width="320" height="240" role="img" aria-labelledby="bead-milling-title bead-milling-description" color="#62748e" fill="none" stroke-width="3" stroke-linecap="round" stroke-linejoin="round">
<title id="bead-milling-title">Bead milling</title>
<desc id="bead-milling-description">A dried sample and three metal beads go into a vial. The vial is closed and set in a magnetic shaker, which grinds the sample to powder. The vial is then taken out.</desc>
<style>
{style}
</style>
<g class="live stage" transform="translate({160 - SHAKER} 0)">
<g transform="translate({SHAKER} {BASELINE})">
<g class="signal" stroke="#00a6f4" stroke-dasharray="5 8">
<path class="live field" d="M-34,-85A34,50 0 0 1 34,-85"/>
<path class="live field" d="M-45,-85A45,64 0 0 1 45,-85"/>
</g>
<path stroke="currentColor" d="M-50,-78V-10A10,10 0 0 0 -40,0H40A10,10 0 0 0 50,-10V-78H28V-26A6,6 0 0 1 22,-20H-22A6,6 0 0 1 -28,-26V-78Z"/>
<path fill="currentColor" stroke="currentColor" d="M-50,-78H-28V-64H-50ZM28,-78H50V-64H28Z"/>
</g>
<g transform="translate({HOME} {BASELINE})">
<g class="live vial">
<g class="live vial-travel" transform="translate({SHAKER - HOME} 0)">
<g class="live vial-height" transform="translate(0 {number(SEATED)})">
<g class="live vial-wobble">
<g class="sample" fill="#00a6f4">
{"".join(parts["dust"])}
</g>
<g class="sample flakes" fill="#00a6f4" stroke="#00a6f4" stroke-width="1.6">
{"".join(parts["flakes"])}
</g>
<g fill="currentColor" fill-rule="evenodd">
{"".join(parts["beads"])}
</g>
<path stroke="currentColor" d="M-25,-72H-22V-10A10,10 0 0 0 -12,0H12A10,10 0 0 0 22,-10V-72H25"/>
<rect class="live cap" x="-27" y="-80" width="54" height="16" rx="4.5" fill="currentColor"/>
</g>
</g>
</g>
<path class="live check signal" stroke="#00a6f4" stroke-dasharray="24.2" opacity="0" d="M-8,-105l5.5,5.5l11,-12"/>
</g>
</g>
</g>
</svg>
"""


if __name__ == "__main__":
    target = Path(__file__).with_name("bead-milling.svg")
    target.write_text(illustration())
    print(target, target.stat().st_size, "bytes")
