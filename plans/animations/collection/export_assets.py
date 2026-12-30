"""Writes the drawings of the style sheet as svgoat assets, with the theme of the project."""

import math
import re
import sys
import xml.etree.ElementTree as ElementTree
from pathlib import Path

PROJECT = Path(__file__).resolve().parent
sys.path[:0] = [str(PROJECT.parent / "style"), str(PROJECT.parent)]

import lcms_forms as forms
import orbit_forms as orbit
import site_forms as site
import style_sheet as style

THEME_ROLES = ("ink", "paper", "sample", "accent", "second", "third", "bloom", "berry", "bark", "record")
MIN_DELTA_E = 8.0
PAINTS = {role: f"role:{role}" for role in style.PALETTES["light"]}
RULES = dict(re.findall(r"(?:^|(?<=\}))\.([\w-]+)\{([^}]*)\}", style.stylesheet(PAINTS)))
COMMANDS = {"M": 2, "L": 2, "H": 1, "V": 1, "Q": 4, "C": 6, "Z": 0}
SCALE_CLASS = re.compile(r"k(\d+)")
ROUND_STEPS = 24
IDENTITY = (1.0, 0.0, 0.0, 1.0, 0.0, 0.0)
FILTER_MOUTH = (120, 84)
FILTER_INSIDE = (120, 141)
FILTER_ROOM = 164
AXIS_REACH = 10
HABITAT_LAYERS = {"habitat-back": ("grasses", "tree", "woodpecker", "boletes"), "habitat-plant": ("plant",), "habitat-front": ("bee", "butterfly", "dragonfly", "ground")}
PART_NAME = re.compile(r'id="part-([\w-]+)"')


def plain(drawing):
    """Returns a drawing as elements that carry the declarations of their classes, since an asset takes no style sheet. A stroke inside a group drawn at another size is as much wider as keeps it at its constant."""
    root = ElementTree.fromstring(f"<g>{drawing}</g>")

    def dressed(element, factor):
        for name in element.attrib.pop("class", "").split():
            sized = SCALE_CLASS.fullmatch(name)
            if sized:
                factor = int(sized.group(1)) / 1000
                continue
            for declaration in RULES[name].split(";"):
                declared, _, value = declaration.partition(":")
                element.set(declared, style.number(float(value) / factor) if declared == "stroke-width" and factor != 1 else value)
        for child in element:
            dressed(child, factor)

    dressed(root, 1.0)
    return root


def combined(outer, inner):
    """Returns the matrix that applies the inner one first."""
    return (
        outer[0] * inner[0] + outer[2] * inner[1],
        outer[1] * inner[0] + outer[3] * inner[1],
        outer[0] * inner[2] + outer[2] * inner[3],
        outer[1] * inner[2] + outer[3] * inner[3],
        outer[0] * inner[4] + outer[2] * inner[5] + outer[4],
        outer[1] * inner[4] + outer[3] * inner[5] + outer[5],
    )


def shifted(across, upright):
    return (1.0, 0.0, 0.0, 1.0, across, upright)


def matrix(transform):
    """Returns the matrix of a transform attribute made of translations, rotations and scales."""
    result = IDENTITY
    for name, body in re.findall(r"(\w+)\(([^)]*)\)", transform):
        values = [float(value) for value in body.replace(",", " ").split()]
        if name == "translate":
            step = shifted(values[0], values[1] if len(values) > 1 else 0.0)
        elif name == "scale":
            step = (values[0], 0.0, 0.0, values[-1], 0.0, 0.0)
        elif name == "rotate":
            turn = math.radians(values[0])
            about = values[1:] or [0.0, 0.0]
            spin = (math.cos(turn), math.sin(turn), -math.sin(turn), math.cos(turn), 0.0, 0.0)
            step = combined(combined(shifted(*about), spin), shifted(-about[0], -about[1]))
        else:
            raise ValueError(f"transform {name} is not measured")
        result = combined(result, step)
    return result


def toward(start, end, share):
    return tuple(before + (after - before) * share for before, after in zip(start, end))


def traced(outline):
    """Returns points along a path of absolute commands, its curves sampled."""
    if not re.fullmatch(r"(?:[MLHVQCZ][^A-Za-z]*)+", outline):
        raise ValueError(f"path {outline} holds a command that is not measured")
    points, place = [], (0.0, 0.0)
    for command, body in re.findall(r"([MLHVQCZ])([^A-Za-z]*)", outline):
        values = [float(value) for value in re.findall(r"-?\d+(?:\.\d+)?", body)]
        size = COMMANDS[command]
        for start in range(0, len(values), size or 1):
            chunk = values[start : start + size]
            if command == "H":
                corners = [(chunk[0], place[1])]
            elif command == "V":
                corners = [(place[0], chunk[0])]
            else:
                corners = list(zip(chunk[0::2], chunk[1::2]))
            if command == "Q":
                bend, end = corners
                corners = [toward(place, bend, 2 / 3), toward(end, bend, 2 / 3), end]
            points += style.cubic(place, *corners) if len(corners) == 3 else corners
            place = corners[-1]
    return points


def rounded(center, across, upright):
    """Returns points along an ellipse."""
    turns = [math.tau * step / ROUND_STEPS for step in range(ROUND_STEPS)]
    return [(center[0] + across * math.cos(turn), center[1] + upright * math.sin(turn)) for turn in turns]


def reach(element, frame=IDENTITY):
    """Returns the points an element and everything inside it reach, each with half the width of its stroke. A clip path and what a drawing only defines reach nothing, and what a clip path cuts counts whole."""
    if element.tag in ("clipPath", "defs"):
        return []
    frame = combined(frame, matrix(element.get("transform", "")))
    if element.tag == "path":
        points = traced(element.get("d"))
    elif element.tag == "rect":
        left, top, width, height = (float(element.get(name, 0)) for name in ("x", "y", "width", "height"))
        points = [(left, top), (left + width, top), (left + width, top + height), (left, top + height)]
    elif element.tag in ("circle", "ellipse"):
        across, upright = (float(element.get(name, element.get("r", 0))) for name in ("rx", "ry"))
        points = rounded((float(element.get("cx")), float(element.get("cy"))), across, upright)
    elif element.tag == "g":
        points = []
    else:
        raise ValueError(f"element {element.tag} is not measured")
    margin = float(element.get("stroke-width", 0)) / 2 if element.get("stroke", "none") != "none" else 0.0
    reached = [(frame[0] * across + frame[2] * upright + frame[4], frame[1] * across + frame[3] * upright + frame[5], margin) for across, upright in points]
    for child in element:
        reached += reach(child, frame)
    return reached


def mark(name, place):
    """Returns a named point, which moves with the part it is drawn in."""
    return f'<circle id="anchor-{name}" cx="{style.number(place[0])}" cy="{style.number(place[1])}" r="1"/>'


def part(name, drawing):
    """Returns a drawing as a part that a scene moves on its own."""
    return f'<g id="part-{name}">{drawing}</g>'


def reached_box(root):
    """Returns the box in whole units that holds everything the elements under a root reach."""
    reached = reach(root)
    return (*(math.floor(min(place[axis] - place[2] for place in reached)) for axis in (0, 1)), *(math.ceil(max(place[axis] + place[2] for place in reached)) for axis in (0, 1)))


def asset(drawing, anchors, box=None, tags=None):
    """Returns the asset of a drawing with its named points, framed by what it reaches unless the box that frames it is given."""
    root = plain(drawing)
    left, top, right, bottom = box or reached_box(root)
    shapes = "".join(ElementTree.tostring(child, encoding="unicode") for child in root)
    marks = "".join(mark(name, place) for name, place in anchors.items())
    tagged = f' data-tags="{tags}"' if tags else ""
    return f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="{left} {top} {right - left} {bottom - top}"{tagged}>{shapes}{marks}</svg>\n'


def spine(name, outline):
    """Returns the centre line a part bends along, which no scene draws."""
    return f'<path id="spine-{name}" d="{outline}" fill="none"/>'


def plant_top(borne="leaf"):
    """Returns everything above the foot of the plant as a part that leans about the foot and bends along the stem. In it the left leaf is a part that turns about its base, the right stalk a part that bends along its length up to its cut, and the flower and what the stalk bears, the leaf or the berries, each a part that a cut takes, with the points all of them turn about. The berries hang from the cut of their stalk. The halo of the head of the flower and the head are parts of the flower, and the berries a part of the fruit. A thing rides the flower at the point `bloom`, the left leaf in front of it at `left`, and behind it at `under`, which the part `under` holds below the leaf."""
    flower, taken = style.PARTS["flower"].center, style.PARTS[borne].center
    hung = style.PARTS[borne].cut if borne == "fruit" else taken
    bloom = part("flower", style.flower_piece("ink", part) + mark("bloom", flower)) + mark("flower", flower)
    piece = style.fruit_piece("ink", part) if borne == "fruit" else style.leaf_piece("ink")
    kept = style.FRUIT_STALK_KEPT if borne == "fruit" else style.STALK_KEPT
    along = spine("stalk", f"M{style.point(kept[0])}C{' '.join(style.point(corner) for corner in kept[1:])}")

    middle = tuple((base + tip) / 2 for base, tip in zip(*style.LEFT_LEAF[:2]))

    def rigged(name, drawing):
        if name == "left":
            return part(name, part("under", mark("under", middle)) + drawing + mark("left", middle))
        return part(name, drawing + along + part(borne, piece) + mark(borne, taken))

    stem = spine("top", f"M{style.point(style.PLANT_FOOT)}L{style.point(style.STEM_TOP)}")
    top = style.plant_top(borne, (borne, "flower"), part=rigged) + stem + bloom
    pivots = {"pivot-top": style.PLANT_FOOT, "pivot-left": style.LEFT_LEAF[0], "pivot-under": middle, "pivot-stalk": kept[0], f"pivot-{borne}": hung, "pivot-flower": flower, "pivot-halo": flower, "pivot-head": flower}
    return part("top", top), pivots | ({"pivot-berries": taken} if borne == "fruit" else {})


def plant():
    """Returns the plant in the ground, placed by its foot, under the top that leans about the foot."""
    top, pivots = plant_top()
    return asset(style.mound() + top, {"origin": style.PLANT_FOOT} | pivots)


def fruiting_plant():
    """Returns the plant in the ground whose right stalk bears the berries, placed by its foot. The ground is a part, which a scene stands behind a thing that the rest of the plant stands in front of."""
    top, pivots = plant_top("fruit")
    return asset(part("ground", style.mound()) + top, {"origin": style.PLANT_FOOT, "pivot-ground": style.PLANT_FOOT} | pivots)


def lifted_plant():
    """Returns the plant lifted out of the ground, placed by its foot, which turns as a whole about its flower. Its roots are a part that turns about the foot, in it they are a bundle that swings about the foot, and in the bundle the root a cut takes is a part."""
    top, pivots = plant_top()
    root = style.PARTS["root"].center
    roots = style.roots(missing=("root",)) + part("root", style.root_piece("ink")) + mark("root", root)
    feet = {"pivot-roots": style.PLANT_FOOT, "pivot-bundle": style.PLANT_FOOT, "pivot-root": root}
    return asset(part("roots", part("bundle", roots)) + top, {"origin": style.PLANT_FOOT, "pivot": style.FLOWER} | feet | pivots)


def filter_room():
    """Returns the room of the open filter, which a scene never draws. It reaches above the mouth, and what falls into the filter rests on its floor, level with the point `inside`."""
    mouth, floor = FILTER_MOUTH[1], FILTER_INSIDE[1]
    walls = [(style.pocket_side(side, mouth), level) for side, level in (("left", mouth), ("left", mouth - FILTER_ROOM), ("right", mouth - FILTER_ROOM), ("right", mouth))]
    return f'<defs><path id="inside" d="{style.polygon(walls + [(style.pocket_side("right", floor), floor), (style.pocket_side("left", floor), floor)])}"/></defs>'


TRUNK_TOP = (122.5, 84)


def tree():
    """Returns the tree in its mound, placed by its foot. Everything above the foot is a part that leans about the foot and bends along the trunk, up to the middle of its upper end. In it the bough and the crown are a part that rides that end, and the strip of bark a gouge lifts is a part that turns about the far end of its cut, with the point `cut` at its upper end, the point `end` at the far one and the point `bark` at its middle. The strip carries its halo, and the trunk the scar the strip leaves."""
    taken = style.PARTS["bark"]
    strip = part("bark", style.bark_piece("ink", outlined=True) + "".join(mark(name, place) for name, place in (("cut", taken.cut), ("end", taken.end), ("bark", taken.center))))
    trunk = spine("top", f"M{style.point(style.TREE_FOOT)}L{style.point(TRUNK_TOP)}")
    top = part("top", style.trunk() + part("crown", style.tree_boughs()) + trunk + strip)
    return asset(style.tree_mound() + top, {"origin": style.TREE_FOOT, "pivot-top": style.TREE_FOOT, "pivot-crown": TRUNK_TOP, "pivot-bark": taken.end})


def coffee_filter():
    """Returns the open coffee filter, its back outlined the way a thing that stands before another is, its front layer drawn over what it holds, placed by the middle of its mouth. What falls into its room is held between the two layers."""
    back, front = style.pocket(before=True)
    return asset(back + filter_room() + f'<g id="front">{front}</g>', {"origin": FILTER_MOUTH, "mouth": FILTER_MOUTH, "inside": FILTER_INSIDE})


def folding_filter():
    """Returns the coffee filter that folds, placed by the middle of its mouth. Every panel is a part that folds onto its fold line about its hinge, a side onto a line that runs downwards, and what the filter holds lies under the front layer of its mouth and folds with it. The point a camera centres on is the middle of the open filter."""
    hinges = style.fold_hinges()
    pivots = {f"pivot-{name}": hinge.pivot for name, hinge in hinges.items()}
    lines = {f"axis-{name}": style.heading_place(hinge.pivot, hinge.axis, AXIS_REACH) for name, hinge in hinges.items() if hinge.axis}
    panels = style.folding_pocket("ink", part, lambda front: f'<g id="front">{front}</g>' + mark("inside", FILTER_INSIDE))
    return asset(panels, {"origin": FILTER_MOUTH, "mouth": FILTER_MOUTH} | pivots | lines | {"focus": style.FILTER_MIDDLE})


def scissors():
    """Returns scissors pointing left, each blade a part that turns about the pivot, with the point of the blades that sits on a cut."""
    lower = part("lower", style.group(style.scissor_half(), "scale(1 -1)"))
    blades = lower + part("upper", style.scissor_half()) + style.SCISSOR_PIVOT
    pivot = (0, 0)
    return asset(blades, {"origin": pivot, "pivot": pivot, "pivot-lower": pivot, "pivot-upper": pivot, "bite": style.TOOL_BITES["scissors"]})


def scalpel():
    """Returns a scalpel pointing left, placed by the tip of its blade with its edge below, with the point of the edge that sits on a cut."""
    tip = (0, 0)
    return asset(style.scalpel(), {"origin": tip, "pivot": tip, "bite": style.TOOL_BITES["scalpel"]})


def gouge():
    """Returns a gouge pointing left, placed by the edge of its blade with its bevel above, with the point of the edge that sits on a cut."""
    edge = (0, 0)
    return asset(style.gouge(), {"origin": edge, "pivot": edge, "bite": style.TOOL_BITES["gouge"]})


def check():
    """Returns the check that confirms a step, about its centre."""
    return asset(style.check((0, 0)), {"origin": (0, 0), "pivot": (0, 0)})


def frame():
    """Returns the frame of a scene, which draws nothing, placed by its top left corner. A camera that closed in on a thing centres on its middle to show the whole scene again."""
    return asset("", {"origin": (0, 0)}, (0, 0, style.TILE, style.TILE))


def glint():
    """Returns the glint of a photograph, about its centre."""
    return asset(style.glint(), {"origin": (0, 0), "pivot": (0, 0)})


def card():
    """Returns the card of a photograph about its centre, its frame drawn over the picture it holds."""
    paper, frame = style.card()
    return asset(paper + f'<g id="front">{frame}</g>', {"origin": (0, 0), "pivot": (0, 0), "inside": (0, 0)})


def tube():
    """Returns the tube with its code plate, placed by the middle of its mouth. The tube is a part that dips, drawn over what it holds, and the point a camera centres on to show it whole where its scene stands it is outside that part, so a dip leaves the camera where it is."""
    held = part("body", f'<g id="front">{style.tube()}</g>' + mark("inside", style.TUBE_REST))
    return asset(held, {"origin": style.TUBE_MOUTH, "focus": (style.TILE / 2, style.TILE / 2 - style.TUBE_PLACE)})


def packet():
    """Returns the folded filter about its centre. The point a camera centres on lies below it, where the middle of the frame is while the packet waits above the mouth of the tube."""
    waits = style.TUBE_REST[1] - style.TUBE_FALL + style.TUBE_PLACE
    return asset(style.packet(), {"origin": (0, 0), "pivot": (0, 0), "focus": (0, style.TILE / 2 - style.TUBE_TRAVEL - waits)})


def insect():
    """Returns the insect about the middle of its body, each leg a part that turns about its hip."""
    hips = {f"pivot-leg-{index}": hip for index, (hip, _) in enumerate(style.insect_legs())}
    return asset(style.insect(part), {"origin": (0, 0), "pivot": (0, 0)} | hips)


def dried_insect():
    """Returns the dried insect about the point the insect is about."""
    return asset(style.dried_insect(), {"origin": (0, 0), "pivot": (0, 0)})


def perch():
    """Returns the leaf the insect walks on, placed by its tip and turned about its base."""
    return asset(style.perch(), {"origin": (0, 0), "pivot": style.PERCH[0]})


def turning_cap(place=None):
    """Returns the vented cap of the tube with the middle of its lower edge at a place, or at the origin. Its band is the part `grip` and every ridge is a part inside it, drawn where it stands on a cylinder as wide as the band at its turn in degrees from the front, so a scene screws the cap with its ridges going round it."""

    def put(drawing):
        """Returns a drawing of the cap moved to the place."""
        return style.group(drawing, f"translate({style.point(place)})") if place else drawing

    ridges = "".join(part(f"rib-{index}", put(style.cap_ridge(offset))) for index, offset in enumerate(style.CAP_RIDGES))
    return put(style.cap_vent()) + part("grip", put(style.cap_band()) + ridges)


def vented_cap():
    """Returns the vented cap of the tube, placed and turned by the middle of its lower edge."""
    return asset(turning_cap(), {"origin": (0, 0), "pivot": (0, 0)})


def scan_bracket():
    """Returns the top left bracket of a scanner, placed, turned and grown by its corner."""
    return asset(style.bracket(style.SCAN_ARM), {"origin": (0, 0), "pivot": (0, 0)})


def scan_line():
    """Returns the line of light of a scanner, about its middle."""
    return asset(style.scan_line(), {"origin": (0, 0), "pivot": (0, 0)})


def transport_box():
    """Returns the insulated box with no lid, placed by the middle of its mouth. The wall is a part, so a scene gives it a colour of its own. What a scene puts inside it lies in its room, on the floor at the point `inside`, in front of the wall."""
    room = f'<defs><path id="inside" d="{style.BOX_ROOM}"/></defs>'
    wall = part("wall", f'<path class="ink" d="{style.BOX_OUTLINE}"/>')
    return asset(wall + room + '<g id="front"></g>', {"origin": style.BOX_MOUTH, "mouth": style.BOX_MOUTH, "inside": style.BOX_FLOOR})


def ice_grain():
    """Returns a grain of dry ice about its centre."""
    return asset(style.ice_grain(), {"origin": (0, 0)})


def box_lid():
    """Returns the plug lid of the box, placed and turned by the middle of the edge that sits on the mouth."""
    return asset(f'<path class="mass" d="{style.LID_OUTLINE}"/>', {"origin": (0, 0), "pivot": (0, 0)})


def code_plate():
    """Returns the code plate of the box, placed by its top left corner."""
    return asset(style.code_plate(0, 0, style.BOX_PLATE[2], bearer="box"), {"origin": (0, 0)})


def tube_states(contents):
    """Returns what a tube holds as one state of the drawing per content, by the names of the contents."""
    return "".join(f'<g id="state-{name}">{drawing}</g>' for name, drawing in contents.items())


def loaded_tube():
    """Returns the capped tube with its code plate and what it holds, placed and turned by its middle. A state of the drawing names each content, the filter unless a scene states another, and each content is a part, so a scene gives it a colour of its own. Its cap is the cap of `vented_cap` on its mouth, with the same parts. The point a camera centres on is the one that shows the tube as the frame of its scan does."""
    load = tube_states({"filter": part("packet", style.tube_content()), "insect": part("insect", style.tube_content("insect")), "dried-insect": part("dried-insect", style.tube_content("dried-insect"))})
    return asset(style.tube(load) + turning_cap(style.TUBE_MOUTH), {"origin": style.TUBE_MIDDLE, "pivot": style.TUBE_MIDDLE, "focus": style.TUBE_FOCUS})


def snowflake():
    """Returns a snowflake of the cold cue, about its centre."""
    return asset(style.snowflake((0, 0), style.FLAKE_SIZE), {"origin": (0, 0), "pivot": (0, 0)})


def freezer():
    """Returns the upright freezer with its door away and its display blank, placed by its top left corner. A reading starts at `reading`."""
    return asset(style.freezer(temperature=""), {"origin": style.FREEZER[:2], "reading": style.FREEZER_READING[1]})


def freezer_door():
    """Returns the door of the upright freezer, placed and folded by the top of its hinge."""
    return asset(style.freezer_door(), {"origin": (0, 0), "pivot": (0, 0)})


def packed_box():
    """Returns the box as the scene that lays the tube in it leaves it, placed, turned and shrunk by its middle. Its strokes have the widths of that scene, those of the tube shrunk with the tube, so a scene that shows it smaller shrinks them with it."""
    load = tube_states({"filter": style.tube_content("filter", "accent"), "insect": style.tube_content("insect")})
    return asset(style.packed_box(load), {"origin": (0, 0), "pivot": (0, 0)})


def deep_freezer():
    """Returns the upright freezer of the vial boxes with its door away and its display blank, with a code of its own, placed by its top left corner. A reading starts at `reading`."""
    return asset(style.freezer(temperature="", bearer="deep-freezer"), {"origin": style.FREEZER[:2], "reading": style.FREEZER_READING[1]})


def shut_vial_box():
    """Returns the shut vial box at the size it has in the freezer, placed and turned by its middle."""
    return asset(forms.cold_box()[0], {"origin": (0, 0), "pivot": (0, 0)})


def vial_box_body():
    """Returns the body of the vial box seen from the front with its code plate, placed and flattened by the middle of the shut box."""
    return asset(forms.vial_box_body(), {"origin": forms.VIAL_BOX_MIDDLE, "pivot": forms.VIAL_BOX_MIDDLE})


def vial_box_lid():
    """Returns the lid of the vial box seen from the front as it sits on the body, placed by the middle of the shut box and turned by its own middle."""
    left, top, wide, tall, _ = forms.VIAL_BOX_LID
    return asset(forms.vial_box_lid(), {"origin": forms.VIAL_BOX_MIDDLE, "pivot": (left + wide / 2, top + tall / 2)})


def packed_vial_box():
    """Returns the shut vial box seen from the front with its code plate, as the scene that shuts it leaves it, placed, turned and shrunk by its middle, the point a camera centres on. Its strokes have the widths of that scene, so a scene that shows it smaller shrinks them with it."""
    return asset(forms.vial_box_shut(), {"origin": forms.VIAL_BOX_MIDDLE, "pivot": forms.VIAL_BOX_MIDDLE, "focus": forms.VIAL_BOX_MIDDLE})


def liquid_chromatograph():
    """Returns the liquid chromatograph, placed by the top left corner of its stack. The arm of its sampler with its needle, the holder and the door are parts. The door folds about its hinge, the holder tilts about its middle and the needle stretches from its top."""
    pivots = {f"pivot-{name}": place for name, place in forms.sampler_pivots().items()}
    return asset(forms.liquid_chromatograph(part=part), {"origin": forms.CHROMATOGRAPH[:2]} | pivots)


def liquid_chromatograph_rows():
    """Returns the liquid chromatograph whose sampler shows every place of its holder, placed by the top left corner of its stack, with a vial in ink at every place. Each vial is a part inside the holder, `vial-` and the name of its place as `vial-a1`, so a scene hides the places that stand empty and gives every other vial its colour. The bar, the arm on it with its needle, the holder and the door are parts as well. The bar comes down over a row, the arm slides over a column and the needle slides out of its shaft, while the door folds about its hinge and the holder tilts about its middle. The point a camera centres on is the middle of the window of the sampler. The drawing holds no solvent bottle, and the points `bottle-1` to `bottle-4` are where a scene stands one on the stack, from the left. The box that frames it holds those four bottles."""
    pivots = {f"pivot-{name}": place for name, place in forms.rows_pivots().items()}
    every = list(forms.places(*forms.HOLDER_GRID, (0, 0)))
    left, top, wide, tall, _ = forms.ROWS_WINDOW
    stood, bottles = forms.BOTTLES
    stands = {f"bottle-{number}": (across, stood) for number, (across, _) in enumerate(bottles, 1)}
    whole = reached_box(plain(forms.rows_chromatograph(samples=every, vials="ink")))
    return asset(forms.rows_chromatograph(samples=every, vials="ink", part=part, bottled=False), {"origin": forms.CHROMATOGRAPH[:2], "focus": (left + wide / 2, top + tall / 2)} | pivots | stands, whole)


def solvent_bottle():
    """Returns the solvent bottle that stands on the chromatograph, placed by the upper left of its drawing. Its solvent is the part `liquid`, full to the top of the inside of the bottle, which a scene sets to the height the bottle is filled to from the foot of that part."""
    left, _, wide, _ = forms.BOTTLE_SPACE
    return asset(forms.standing_bottle(part), {"origin": (0, 0), "pivot-liquid": (left + wide / 2, forms.BOTTLE_FOOT + forms.BOTTLE_LAP)})


def mass_spectrometer():
    """Returns the mass spectrometer with its inlet, placed by the top left corner of its body."""
    return asset(forms.mass_spectrometer(inlet=True), {"origin": forms.SPECTROMETER[:2]})


def open_vial_box():
    """Returns the open vial box seen from above with its first cell empty, placed by the corner of its frame. The point a camera centres on is the middle of that frame."""
    spots = forms.places(*forms.BOX_GRID, forms.VIAL_BOX_FIRST)
    return asset(forms.vial_box([place for place in spots if place != (0, 0)]), {"origin": (0, 0), "focus": (style.TILE / 2, style.TILE / 2)})


def vial_box_empty():
    """Returns the open vial box seen from above with every cell empty, placed by the corner of its frame. The point a camera centres on is the middle of that frame."""
    return asset(forms.vial_box(()), {"origin": (0, 0), "focus": (style.TILE / 2, style.TILE / 2)})


def vial_top():
    """Returns an aliquot vial seen from above in ink, placed, sized and turned about the middle of its cap. A scene gives it its colour."""
    return asset(forms.caps([(0, 0)], "ink"), {"origin": (0, 0), "pivot": (0, 0)})


def extract_top():
    """Returns the shut extract vial seen from above in its tone, placed, sized and turned about the middle of its cap."""
    return asset(forms.extract_top(style.EXTRACT_VIAL_TONE), {"origin": (0, 0), "pivot": (0, 0)})


def aliquot_vial():
    """Returns the aliquot vial seen from its side in ink, placed and turned about the middle of its cap. Its extract is a part, so a scene gives it a colour of its own. The point a camera centres on is the middle of its frame."""
    half = forms.SCREW_CAP[1] / 2
    middle = (forms.ALIQUOT_NECK[0], forms.ALIQUOT_NECK[1] - half)
    return asset(forms.aliquot_vial("ink", "ink", part=part), {"origin": middle, "pivot": middle, "focus": (style.TILE / 2, style.TILE / 2)})


def vial_holder():
    """Returns the empty vial holder seen from above, placed by the corner of its frame. The point a camera centres on is the middle of a frame that shows the holder as far down as leaves room for a check over it."""
    return asset(forms.vial_holder(), {"origin": (0, 0), "focus": (style.TILE / 2, style.TILE / 2 - forms.HOLDER_LOWERED)})


def place_mark():
    """Returns the mark of the place a vial is given in ink, about its middle. A scene gives it its colour."""
    return asset(forms.place_mark("ink"), {"origin": (0, 0), "pivot": (0, 0)})


def ion(polarity):
    """Returns what draws an ion in ink with the sign of a polarity, placed and sized about its middle. A scene gives it its colour."""

    def drawn():
        return asset(forms.ion(polarity, "ink"), {"origin": (0, 0), "pivot": (0, 0)})

    return drawn


def spectrum(drawing):
    """Returns what draws a part of the spectrum that stands over the mass spectrometer, placed, raised and spread about the middle of its baseline."""

    def drawn():
        foot = forms.spectrum_foot()
        return asset(drawing(), {"origin": foot, "pivot": foot})

    return drawn


def peak_spectrum():
    """Returns the spectrum that gathers one peak for each ion that lands, placed and sent about the middle of its baseline. Each stick is a part, `peak-1` from the left, that a scene raises from that line."""
    foot = forms.spectrum_foot()
    feet = {f"pivot-peak-{count}": foot for count in range(1, len(forms.PEAKS) + 1)}
    return asset(forms.peak_spectrum(part), {"origin": foot, "pivot": foot} | feet)


def cloud():
    """Returns the cloud that takes the data in, placed and sized about its middle."""
    return asset(forms.cloud(), {"origin": (0, 0), "pivot": (0, 0)})


def scan_bar():
    """Returns the line of light of the scanner that reads the code of the freezer, about its middle."""
    return asset(style.scan_bar(style.freeze_reach()), {"origin": (0, 0), "pivot": (0, 0)})


def wipe():
    """Returns the sheet of paper that cleans a blade, about the middle of its lower half. Its upper half is a part that folds onto the fold line about its hinge."""
    return asset(style.wipe(part), {"origin": (0, 0), "pivot": (0, 0), "pivot-flap": style.wipe_fold()})


def wash_bottle():
    """Returns the wash bottle, placed, turned and squeezed about the middle of its body, with the mouth of its spout."""
    return asset(style.wash_bottle(), {"origin": (0, 0), "pivot": (0, 0), "mouth": style.WASH_MOUTH})


def drop():
    """Returns a drop of a liquid, about its middle."""
    return asset(style.drop(), {"origin": (0, 0), "pivot": (0, 0)})


def freeze_dryer():
    """Returns the base of the freeze dryer with its chamber away and its display blank, placed by its top left corner. The reading of the cold starts at `cold` and the reading of the time under it at `time`."""
    return asset(style.freeze_dryer(cold=""), {"origin": style.DRYER[:2], "cold": style.DRYER_COLD[1], "time": style.DRYER_TIME[0]})


def dryer_chamber():
    """Returns the see-through chamber of the freeze dryer, placed by the middle of its mouth."""
    return asset(style.dryer_chamber(), {"origin": (0, 0), "pivot": (0, 0)})


def tube_rack():
    """Returns the rack that holds a tube upright, placed by the middle of its foot."""
    return asset(style.tube_rack(), {"origin": (0, 0), "pivot": (0, 0)})


def balance():
    """Returns the base of the balance with its pan away, placed by its top left corner. The point a camera centres on is the middle of the frame that shows the balance close."""
    return asset(style.balance(), {"origin": style.BALANCE[:2], "focus": (style.TILE / 2, style.TILE / 2)})


def balance_pan():
    """Returns the open pan of the balance on its post, placed by the middle of its top."""
    return asset(style.balance_pan(), {"origin": (0, 0), "pivot": (0, 0)})


def balance_level():
    """Returns the line the display of the balance shows while its pan is still, placed by its left end."""
    return asset(style.balance_level(), {"origin": (0, 0), "pivot": (0, 0)})


def balance_wave():
    """Returns the line of the display of the balance as high as it swings, placed by its left end and flattened about the level it comes back to."""
    return asset(style.balance_wave(), {"origin": (0, 0), "pivot": (0, 0)})


def pan_rack():
    """Returns the rack that hangs a vial over the pan of the balance, placed by the middle of its foot. Its upper plate is drawn over the vial it holds."""
    behind, front = style.pan_rack()
    return asset(behind + f'<g id="front">{front}</g>', {"origin": (0, 0), "inside": (0, 0)})


def pair_rack():
    """Returns the rack that hangs two vials side by side on the bench, placed by the middle of its foot. Its upper plate is drawn over what it holds. A camera on it shows the frame it stands in on the bench."""
    behind, front = style.pair_rack()
    return asset(behind + f'<g id="front">{front}</g>', {"origin": (0, 0), "inside": (0, 0), "focus": style.PAIR_RACK_FOCUS})


def extract_vial():
    """Returns the extract vial without its cap as the vessel a scene lets a liquid into, placed by its foot and drawn over what it holds. Its room is the inside of its wall, from the lower edge of its shut cap, where its mouth lies, down to its foot. Its liquid is the part `liquid`, which fills from the foot in the paint a scene gives it."""
    mouth, foot = style.EXTRACT_DEPTH
    room = f'<defs><path id="inside" d="{style.extract_room(style.EXTRACT_ROOM_MOUTH[1])}"/><clipPath id="inner"><path d="{style.extract_room(style.EXTRACT_WET_TOP)}"/></clipPath></defs>'
    liquid = f'<g clip-path="url(#inner)">{part("liquid", f"""<rect x="100" y="{mouth}" width="40" height="{foot - mouth}" fill="slot:liquid"/>""")}</g>'
    places = {"origin": style.EXTRACT_FOOT, "inside": style.EXTRACT_FOOT, "mouth": style.EXTRACT_ROOM_MOUTH, "pivot-liquid": (style.EXTRACT_FOOT[0], foot)}
    return asset(room + liquid + f'<g id="front">{style.extract_body()}</g>', places, tags="container")


def extract_cap():
    """Returns the snap cap of the extract vial shut on its mouth, placed and turned by its hinge."""
    return asset(style.extract_cap(), {"origin": style.EXTRACT_HINGE, "pivot": style.EXTRACT_HINGE})


def extract_strap():
    """Returns the strap of the cap of the extract vial as it bends while the cap is shut, placed by the foot of the vial."""
    return asset(style.extract_strap(), {"origin": style.EXTRACT_FOOT})


def held_liquid(room, mouth, wide):
    """Returns the liquid of a vessel that stands on its foot about the middle of it, the part `liquid` cut to the inside of its wall, which fills from the foot up to its mouth in the paint a scene gives it, with that inside as the room bodies and contents lie in."""
    inside = f'<defs><path id="inside" d="{room(mouth)}"/><clipPath id="inner"><path d="{room(mouth - 1)}"/></clipPath></defs>'
    return inside + f'<g clip-path="url(#inner)">{part("liquid", f"""<rect x="{style.number(-wide / 2)}" y="{mouth}" width="{wide}" height="{-mouth}" fill="slot:liquid"/>""")}</g>'


def beaker(size):
    """Returns a glass beaker of a size as a vessel liquids are poured into and out of, placed by the middle of its foot and drawn over what it holds. Its mouth spans its rim, and its liquid is the part `liquid`."""

    def drawn():
        mouth = -size[1]
        places = {"origin": (0, 0), "inside": (0, 0), "mouth": (0, mouth), "pivot-liquid": (0, 0), "pivot": (0, 0)}
        return asset(held_liquid(lambda top: style.beaker_room(top, size), mouth, size[0]) + f'<g id="front">{style.beaker(size)}</g>', places, tags="container")

    return drawn


def reagent_bottle():
    """Returns the glass reagent bottle as the vessel that pours a wash into the beaker, placed by the middle of its foot and drawn over what it holds. Its mouth is the top of its neck, and its liquid is the part `liquid`."""
    mouth = style.reagent_mouth()
    places = {"origin": (0, 0), "inside": (0, 0), "mouth": (0, mouth), "pivot-liquid": (0, 0), "pivot": (0, 0)}
    return asset(held_liquid(style.reagent_room, mouth, style.REAGENT_BODY[0]) + f'<g id="front">{style.reagent_bottle()}</g>', places, tags="container")


def bead_tray():
    """Returns the open steel tray the beads dry in, placed by the middle of its foot and drawn over what it holds. Its mouth spans its rim."""
    room = f'<defs><path id="inside" d="{style.tray_room()}"/></defs>'
    return asset(room + f'<g id="front">{style.tray()}</g>', {"origin": (0, 0), "inside": (0, 0), "mouth": (0, -style.TRAY[1]), "pivot": (0, 0)}, tags="container")


def bead_jar():
    """Returns the glass jar of clean beads, placed by the middle of its foot and drawn over what it holds. Its mouth spans its neck."""
    room = f'<defs><path id="inside" d="{style.jar_room()}"/></defs>'
    return asset(room + f'<g id="front">{style.jar()}</g>', {"origin": (0, 0), "inside": (0, 0), "mouth": (0, -style.JAR[1])}, tags="container")


def jar_lid():
    """Returns the lid of the jar of clean beads shut on its mouth, placed and turned by its hinge at the left end of its lower edge."""
    return asset(style.jar_lid(), {"origin": (0, 0), "pivot": (0, 0)})


def surface_mark(drawing):
    """Returns the asset of the marks of a liquid or of warm air, placed by the middle of the surface they lie on."""
    return lambda: asset(drawing(), {"origin": (0, 0), "pivot": (0, 0)})


def sonicator():
    """Returns the ultrasonic bath as the vessel a scene fills with a liquid and lays bodies in, placed by the middle of the floor of its basin and drawn over what it holds. Its mouth spans its rim, and its liquid is the part `liquid`."""
    mouth = -style.SONICATOR[1]
    places = {"origin": (0, 0), "inside": (0, 0), "mouth": (0, mouth), "pivot-liquid": (0, 0), "pivot": (0, 0)}
    return asset(held_liquid(style.sonicator_room, mouth, style.SONICATOR[0]) + f'<g id="front">{style.sonicator()}</g>', places, tags="container")


def droplet():
    """Returns a droplet the running ultrasonic bath throws up from its surface, placed by its middle, in the paint a scene gives it as the part `liquid`."""
    return asset(part("liquid", f'<circle cx="0" cy="0" r="{style.DROPLET}" fill="slot:liquid"/>'), {"origin": (0, 0), "pivot": (0, 0), "pivot-liquid": (0, 0)})


def ripples(rising):
    """Returns the rippled surface of the liquid of the ultrasonic bath, placed by the middle of its flat surface. Paper fills above the ripples and the liquid under them, in the paint a scene gives it as the part `liquid`, so that the ripples replace the flat surface they lie on."""

    def drawn():
        wave, half = style.bath_ripples(rising)
        reach = style.SHIMMER[1]
        above = f'<path class="hole" d="{wave}V{-reach}H{style.number(-half)}Z"/>'
        under = part("liquid", f'<path d="{wave}V{reach}H{style.number(-half)}Z" fill="slot:liquid"/>')
        return asset(above + under, {"origin": (0, 0), "pivot": (0, 0), "pivot-liquid": (0, 0)})

    return drawn


def pipette():
    """Returns the micropipette pointing down, placed by the end of its tip. What its tip holds is the part `liquid`, which fills from the end of the tip in the paint a scene gives it, and its button with its rod is the part `button`, drawn up. It draws a liquid and lets it out at the point `tip`, the end of its tip."""
    left, top, wide, tall = style.pipette_dose()
    held = f'<defs><clipPath id="inner"><path d="{style.PIPETTE_ROOM}"/></clipPath></defs><g clip-path="url(#inner)">{part("liquid", f"""<rect x="{left}" y="{top}" width="{wide}" height="{tall}" fill="slot:liquid"/>""")}</g>'
    drawing = part("button", style.pipette_button()) + style.pipette_grip() + held + style.pipette_tip() + style.pipette_shaft()
    places = {"origin": style.PIPETTE_TIP, "tip": style.PIPETTE_TIP, "pivot-liquid": style.PIPETTE_TIP}
    return asset(drawing, places, tags="tool")


def mill():
    """Returns the base of the mill with its plate and its hood away, placed by its top left corner. The point a camera centres on is the middle of the frame that shows the whole mill."""
    return asset(style.mill(), {"origin": style.MILL[:2], "focus": (style.TILE / 2, style.TILE / 2)})


def mill_plate():
    """Returns the plate the mill shakes on its post, placed by the middle of its top."""
    return asset(style.mill_plate(), {"origin": (0, 0), "pivot": (0, 0)})


def mill_hood():
    """Returns the see-through hood of the mill, placed by the middle of its mouth."""
    return asset(style.mill_hood(), {"origin": (0, 0), "pivot": (0, 0)})


def mill_rack():
    """Returns the rack that hangs a vial over the plate of the mill, placed by the middle of its foot. Its upper plate is drawn over the vial it holds."""
    behind, front = style.mill_rack()
    return asset(behind + f'<g id="front">{front}</g>', {"origin": (0, 0), "inside": (0, 0)})


def mill_bar():
    """Returns the bar that clamps the cap of the vial in the mill, placed by the middle of its lower edge."""
    return asset(style.mill_bar(), {"origin": (0, 0), "pivot": (0, 0)})


def centrifuge_top():
    """Returns the body of the centrifuge from above with its bowl open, placed by the axis of its rotor, which is also the point a camera centres on."""
    half = style.CENTRIFUGE_BOWL[1] + 8
    return asset(style.centrifuge_top(), {"origin": (0, 0), "focus": (0, 0)}, (-half, -half, half, half))


def centrifuge_top_rotor():
    """Returns the rotor of the centrifuge from above, placed by its axis. The whole of it is the part `rotor`, which a scene turns about the axis, and the points `sample` and `blank` are the two facing places where the cap of a vial shows that sits in its bore, right and left of the axis."""
    reach, half = style.centrifuge_place(94), style.CENTRIFUGE_ROTOR + 2
    places = mark("sample", (reach, 0)) + mark("blank", (-reach, 0))
    return asset(part("rotor", style.centrifuge_top_rotor() + places), {"origin": (0, 0), "pivot-rotor": (0, 0)}, (-half, -half, half, half))


def grinding_vial_top():
    """Returns the shut grinding vial from above, placed and sized about the middle of its cap."""
    return asset(style.vial_top(), {"origin": (0, 0), "pivot": (0, 0)})


def centrifuge_bowl():
    """Returns the body of the centrifuge cut open from the front, placed by the foot of the axis of its rotor. The point `lid` is the middle of the rim of the bowl, where the lid shuts. The point a camera centres on is the middle of the centrifuge with its lid shut, about which the body is also sized."""
    rim, base = -style.CENTRIFUGE_RIM, style.CENTRIFUGE_FLOOR[1]
    middle = (0, (rim - 18 + base) / 2)
    return asset(style.centrifuge_bowl(), {"origin": (0, 0), "lid": (0, rim), "focus": middle, "pivot": middle})


def centrifuge_rotor():
    """Returns the rotor of the centrifuge cut open from the front, placed by the foot of its axis. The whole of it is the part `rotor`, which a scene whirls about the axis, and the points `right` and `left` in it are the seats of the feet of the two vials it carries."""
    seats = "".join(mark(name, style.centrifuge_along(0, side)) for name, side in (("right", 1), ("left", -1)))
    return asset(part("rotor", style.centrifuge_rotor() + seats), {"origin": (0, 0), "pivot-rotor": (0, -40)}, (-172, -118, 172, 16))


def centrifuge_lid():
    """Returns the lid of the centrifuge cut open from the front, placed by the middle of the rim of the bowl it shuts on."""
    return asset(style.centrifuge_lid(), {"origin": (0, -style.CENTRIFUGE_RIM)})


def centrifuge_cover():
    """Returns the lid of the centrifuge from above, shut and seen through, placed by the axis of the rotor."""
    return asset(style.centrifuge_cover(), {"origin": (0, 0)})


def grinding_vial():
    """Returns the open grinding vial with its code and its swung cap, placed by its foot and drawn over what it holds."""
    return asset(f'<g id="front">{style.grinding_vial()}</g>', {"origin": style.VIAL_FOOT, "inside": style.VIAL_FOOT})


def vial_body():
    """Returns the grinding vial with its code and without its cap and its strap, placed by its foot and drawn over what it holds. The point a camera centres on is the middle of its drawing, which the frame shows at its size once the camera has closed in."""
    return asset(f'<g id="front">{style.vial_body()}</g>', {"origin": style.VIAL_FOOT, "inside": style.VIAL_FOOT, "focus": style.VIAL_FOCUS})


def vial_vessel():
    """Returns the grinding vial of `vial_body` as the vessel a scene throws bodies in and doses a liquid into, placed by its foot and drawn over what it holds. Its room is the inside of its wall, from the lower edge of its shut cap, where its mouth lies, down to its foot. Its liquid is the part `liquid`, which fills from the foot in the paint a scene gives it."""
    mouth, foot = style.VIAL_DEPTH
    room = f'<defs><path id="inside" d="{style.VIAL_ROOM}"/><clipPath id="inner"><path d="{style.vial_room(style.VIAL_WET_TOP)}"/></clipPath></defs>'
    liquid = f'<g clip-path="url(#inner)">{part("liquid", f"""<rect x="96" y="{mouth}" width="48" height="{foot - mouth}" fill="slot:liquid"/>""")}</g>'
    places = {"origin": style.VIAL_FOOT, "inside": style.VIAL_FOOT, "mouth": style.VIAL_ROOM_MOUTH, "pivot-liquid": (style.VIAL_FOOT[0], foot), "focus": style.VIAL_FOCUS}
    return asset(room + liquid + f'<g id="front">{style.vial_body()}</g>', places, tags="container")


def ethanol_bottle():
    """Returns the ethanol bottle, placed by the middle of its foot. Its ethanol is the part `liquid`, in the paint a scene gives it, which the dose drawn from it keeps. The bottle is drawn over it and hides it. The cut that shows its level is the part `level`, which a scene lowers with the ethanol, and its code plate is drawn over both."""
    left, top, wide, tall = (style.number(side) for side in style.dispenser_ethanol())
    held = f'<rect x="{left}" y="{top}" width="{wide}" height="{tall}" fill="slot:liquid"/>'
    room = f'<defs><clipPath id="inner"><path d="{style.dispenser_outline(style.DISPENSER_BOTTLE)}"/></clipPath></defs>'
    drawing = room + f'<g clip-path="url(#inner)">{part("liquid", held)}</g>' + style.dispenser_bottle() + f'<g id="front">{part("level", style.dispenser_level())}{style.dispenser_code()}</g>'
    return asset(drawing, {"origin": (0, 0), "pivot-liquid": (0, 0)}, tags="container")


def ethanol_dispenser():
    """Returns the dispenser on the ethanol bottle, placed by the middle of the foot of the bottle. The dose in its cylinder is the part `liquid`, which fills from its floor in the paint a scene gives it, and the piston with its rod and its handle is the part `plunger`, drawn on the full dose. It draws the dose at the point `intake`, low in the bottle, and lets it out at the point `tip`, the end of the spout. The point a camera centres on is the middle of the frame that shows the dispenser with the vial under its spout."""
    left, top, wide, tall = style.dispenser_dose()
    box = f'x="{style.number(left)}" y="{style.number(top)}" width="{style.number(wide)}" height="{style.number(tall)}"'
    dose = f'<defs><clipPath id="inner"><rect {box}/></clipPath></defs><g clip-path="url(#inner)">{part("liquid", f"""<rect {box} fill="slot:liquid"/>""")}</g>'
    drawing = style.dispenser_spout() + dose + style.dispenser_glass() + part("plunger", style.dispenser_plunger()) + style.dispenser_head()
    places = {"origin": (0, 0), "tip": style.dispenser_place(style.DISPENSER_TIP), "intake": style.dispenser_place(style.DISPENSER_INTAKE), "pivot-liquid": (left + wide / 2, top + tall), "focus": style.dispenser_focus()}
    return asset(drawing, places, tags="tool")


def vial_cap():
    """Returns the snap cap of the grinding vial shut on its mouth, placed and turned by its hinge."""
    return asset(style.vial_cap(), {"origin": style.VIAL_HINGE, "pivot": style.VIAL_HINGE})


def vial_strap(shut):
    """Returns what draws the strap of the cap of the grinding vial, as it bends while the cap is shut or as it lies while the cap is swung back, placed by the foot of the vial. The shut strap is a closure, so a scene that hangs it from the mouth of the vessel shuts the vial for its liquid."""

    def drawn():
        return asset(style.vial_strap(shut), {"origin": style.VIAL_FOOT}, tags="closure" if shut else None)

    return drawn


def steel_ball():
    """Returns a steel ball, placed by its middle. Its glint is its shine, which a scene turns to face its lights however the ball rolls."""
    return asset(style.steel_ball_disc() + f'<g id="shine">{style.steel_ball_glint()}</g>', {"origin": (0, 0), "pivot": (0, 0)})


def powder_grain():
    """Returns a grain of the ground sample, placed by its middle."""
    return asset(style.powder_grain(), {"origin": (0, 0)})


def sample_piece(index):
    """Returns what draws one piece of the dried sample, placed and flattened by the corner its outline starts from."""

    def drawn():
        return asset(f'<path class="mass" d="{style.FRACTION_PIECES[index][0]}"/>', {"origin": (0, 0), "pivot": (0, 0)})

    return drawn


def tweezers():
    """Returns tweezers closed on a piece of the dried sample, placed, turned and opened by their tips."""
    return asset(style.tweezers(), {"origin": (0, 0), "pivot": (0, 0)})


def reading_holder():
    """Returns what holds the signs of a reading, which draws nothing, placed and grown about its origin."""
    return asset("", {"origin": (0, 0), "pivot": (0, 0)}, (0, 0, 1, 1))


def sign(character):
    """Returns what draws one sign of a reading, placed by its top left corner, with the point `next` where the next sign of the reading starts."""
    _, _, height = style.FREEZER_READING

    def drawn():
        stroke, advance = style.sign_drawing(character, height)
        width = round(advance - style.READING_GAP * height, 4)
        return asset(stroke, {"origin": (0, 0), "next": (advance, 0)}, box=(0, 0, width, height))

    return drawn


def habitat_drawing(layer):
    """Returns the things of one layer of the habitat, everything of them that moves as a part."""
    things = style.habitat_things("ink", part)
    return "".join(things[name] for name in HABITAT_LAYERS[layer])


def habitat_layer(layer):
    """Returns what draws one layer of the habitat of the ecosystem photo. The habitat is three assets that a scene stacks back to front, what stands behind the plant, the plant, and the insects with the ground, so that a scene can fade everything but the plant. Each is placed and scaled by the middle of the box a viewfinder holds. Everything of it that moves is a part about its hinge, the sets of wings parts of their insect that fold onto the line of its body, and the leaf to collect is a part of the plant that a scene gives a role. The marker of a line sits on the side where the engine reads a heading above zero, since `svgoat` at `9fa35d6` writes a heading below zero as a transform no browser reads."""

    def drawn():
        middle = tuple((style.HABITAT_BOX[axis] + style.HABITAT_BOX[axis + 2]) / 2 for axis in (0, 1))
        drawing = habitat_drawing(layer)
        held = set(PART_NAME.findall(drawing))
        hinges = {name: hinge for name, hinge in style.habitat_hinges().items() if name in held}
        pivots = {f"pivot-{name}": hinge.pivot for name, hinge in hinges.items()}
        lines = {f"axis-{name}": style.heading_place(hinge.pivot, hinge.axis % 180, AXIS_REACH) for name, hinge in hinges.items() if hinge.axis}
        return asset(drawing, {"origin": middle, "pivot": middle} | pivots | lines)

    return drawn


def name_plate():
    """Returns the name plate of a labelled plant, placed and scaled by the foot of its post."""
    foot = (0, 0)
    return asset(style.name_plate(), {"origin": foot, "pivot": foot})


def fine_bracket():
    """Returns the top left bracket of the small viewfinder, placed, turned and grown by its corner."""
    corner = (0, 0)
    return asset(style.fine_bracket(), {"origin": corner, "pivot": corner})


def foot():
    """Returns the foot of the plant of the sample photo in the frame, about which whatever stands on the plant leans with it."""
    return style.framed(style.PLANT_FOOT, style.STAGINGS["leaf"].corner)


def flower_head():
    """Returns the head of the flower of the plant of the sample photo in its own colour, in frame units, placed and leaning by the foot of the plant."""
    return asset(style.bloom_head(), {"origin": foot(), "pivot": foot()})


def monarch():
    """Returns the monarch caterpillar that eats the left leaf of the plant of the sample photo, with its bites, in frame units, placed and leaning by the foot of the plant. Both layers of its head are parts that nod about the segment behind it, and each bite is a part that grows about its own middle."""
    pivots = {f"pivot-{name}": place for name, place in style.feeding_hinges().items()}
    return asset(style.feeding(part), {"origin": foot(), "pivot": foot()} | pivots)


def eggs():
    """Returns the clutch of ladybird eggs under the left leaf of the plant of the sample photo, in frame units, placed and leaning by the foot of the plant."""
    return asset(style.eggs(), {"origin": foot(), "pivot": foot()})


def detail_picture(name):
    """Returns what draws the picture of a detail photo about the middle of the card, framed by the room the card leaves it, which cuts whatever stands around the feature."""

    def drawn():
        across, upright = (math.ceil(side / 2) for side in style.picture_room())
        return asset(style.detail_picture(name), {"origin": (0, 0), "pivot": (0, 0)}, (-across, -upright, across, upright))

    return drawn


def standing(drawn):
    """Returns what draws a plant that passes between the camera and its subject, placed by its foot, over the paper edge that parts it from what stands behind it."""
    return lambda: asset(orbit.cleared(drawn()), {"origin": (0, 0), "pivot": (0, 0)})


def filmed(drawn, room=site.CLEARANCE):
    """Returns what draws a thing a video passes, placed by its foot, over a paper edge `room` wide in the units of its drawing that parts it from what stands behind it."""
    return lambda: asset(site.cleared(drawn(), room), {"origin": (0, 0), "pivot": (0, 0)})


def filmed_ground(*told):
    """Returns what draws the uneven ground of a video, placed where it lies in the frame."""
    return lambda: asset(site.wavy(*told), {"origin": (0, 0)})


def film_card():
    """Returns the card of a taped video about its centre, which shows what it holds through its window."""
    card, window = site.film_card()
    return asset(f'<defs><path id="inside" d="{window}"/></defs>' + card, {"origin": (0, 0), "pivot": (0, 0), "inside": (0, 0)})


def habitat_edge():
    """Returns the paper edge of the grasses, the tree and the plant of the habitat, placed as its layers are, with the parts of them that sway."""
    things = style.habitat_things("ink", part)
    drawing = orbit.clear(things["grasses"] + things["tree"] + things["plant"], 3)
    middle = tuple((style.HABITAT_BOX[axis] + style.HABITAT_BOX[axis + 2]) / 2 for axis in (0, 1))
    hinges = style.habitat_hinges()
    pivots = {f"pivot-{name}": hinges[name].pivot for name in PART_NAME.findall(drawing) if name in hinges}
    return asset(drawing, {"origin": middle, "pivot": middle} | pivots)


def bee():
    """Returns the bee of the habitat alone, placed where it flies there, with the parts of it that move."""
    drawing = style.habitat_things("ink", part)["bee"]
    hinges = {name: hinge for name, hinge in style.habitat_hinges().items() if name in PART_NAME.findall(drawing)}
    lines = {f"axis-{name}": style.heading_place(hinge.pivot, hinge.axis % 180, AXIS_REACH) for name, hinge in hinges.items() if hinge.axis}
    place = hinges["bee"].pivot
    return asset(drawing, {"origin": place, "pivot": place} | {f"pivot-{name}": hinge.pivot for name, hinge in hinges.items()} | lines)


def plant_edge():
    """Returns the paper edge of the plant, placed as the plant is, its left leaf and its right stalk the parts they are there."""
    top, pivots = plant_top()
    turned = {name: pivots[name] for name in ("pivot-left", "pivot-stalk")}
    edge = orbit.clear(style.mound()) + orbit.clear(style.plant_top(missing=("leaf", "flower"), part=lambda name, drawing: part(name, drawing + (style.leaf_piece("ink") if name == "stalk" else "")))) + orbit.clear(style.flower_piece("ink"))
    return asset(edge, {"origin": style.PLANT_FOOT} | turned)


def outlined_bracket():
    """Returns the top left bracket of a viewfinder that is drawn over what it frames, placed and turned by its corner."""
    return asset(orbit.outlined_bracket(), {"origin": (0, 0), "pivot": (0, 0)})


def directions():
    """Returns the directions a subject was filmed from about the red mark of the recording, each a part about its middle, clockwise from the top."""
    places = orbit.direction_places()
    marks = "".join(part(f"direction-{index}", orbit.direction(place)) for index, place in enumerate(places))
    return asset(orbit.direction_plate() + marks, {"origin": (0, 0), "pivot": (0, 0)} | {f"pivot-direction-{index}": place for index, place in enumerate(places)})


def plant_cloud():
    """Returns the plant as the ellipses a gaussian splatting renders it with, placed as the plant is, in sheaves that are each a part about its middle. The point `quarter` of a sheaf is where its middle stands once the plant has turned by a quarter about the point `axis`."""
    drawing, anchors = "", {"origin": style.PLANT_FOOT, "axis": (orbit.CLOUD_AXIS, style.PLANT_FOOT[1])}
    for index, (sheaf, middle, quarter) in enumerate(orbit.splats()):
        drawing += part(f"sheaf-{index}", sheaf)
        anchors |= {f"pivot-sheaf-{index}": middle, f"quarter-{index}": (orbit.CLOUD_AXIS + quarter, middle[1])}
    return asset(drawing, anchors)


ASSETS = {
    "plant": plant,
    "fruiting-plant": fruiting_plant,
    "lifted-plant": lifted_plant,
    "tree": tree,
    "frame": frame,
    "reading": reading_holder,
    "filter": coffee_filter,
    "folding-filter": folding_filter,
    "scissors": scissors,
    "scalpel": scalpel,
    "gouge": gouge,
    "check": check,
    "outlined-bracket": outlined_bracket,
    "directions": directions,
    "fern": standing(orbit.fern),
    "horsetail": standing(orbit.horsetail),
    "grasses": standing(orbit.grasses),
    "reeds": filmed(site.reeds),
    "log": filmed(site.log),
    "dandelion": filmed(site.dandelion),
    "hedgehog": filmed(site.hedgehog, 6),
    "snail": filmed(site.snail, 8),
    "lizard": filmed(site.lizard, 6),
    "conifer": filmed(site.conifer),
    "broad-tree": filmed(site.broad_tree),
    "hills": filmed(site.hills),
    "sky-cloud": filmed(site.sky_cloud),
    "bird": filmed(site.bird),
    "near-grass": filmed(lambda: site.near_grass(site.NEAR_GRASS)),
    "site-ground": filmed_ground(-40, 500, 204, 2.1, 211),
    "sample-ground": filmed_ground(-80, 420, 208, 1, 215),
    "bee": bee,
    "habitat-edge": habitat_edge,
    "film-card": film_card,
    "recording": lambda: asset(site.recording(), {"origin": (0, 0), "pivot": (0, 0)}),
    "plant-edge": plant_edge,
    "plant-cloud": plant_cloud,
    "glint": glint,
    "card": card,
    **{layer: habitat_layer(layer) for layer in HABITAT_LAYERS},
    "name-plate": name_plate,
    "fine-bracket": fine_bracket,
    "flower-head": flower_head,
    "monarch": monarch,
    "eggs": eggs,
    "tube": tube,
    "packet": packet,
    "insect": insect,
    "dried-insect": dried_insect,
    "perch": perch,
    "vented-cap": vented_cap,
    "scan-bracket": scan_bracket,
    "scan-line": scan_line,
    "box": transport_box,
    "dry-ice-grain": ice_grain,
    "box-lid": box_lid,
    "code-plate": code_plate,
    "loaded-tube": loaded_tube,
    "snowflake": snowflake,
    "freezer": freezer,
    "freezer-door": freezer_door,
    "packed-box": packed_box,
    "deep-freezer": deep_freezer,
    "shut-vial-box": shut_vial_box,
    "vial-box-body": vial_box_body,
    "vial-box-lid": vial_box_lid,
    "packed-vial-box": packed_vial_box,
    "liquid-chromatograph": liquid_chromatograph,
    "liquid-chromatograph-rows": liquid_chromatograph_rows,
    "solvent-bottle": solvent_bottle,
    "mass-spectrometer": mass_spectrometer,
    "open-vial-box": open_vial_box,
    "vial-box-empty": vial_box_empty,
    "vial-top": vial_top,
    "extract-top": extract_top,
    "aliquot-vial": aliquot_vial,
    "vial-holder": vial_holder,
    "place-mark": place_mark,
    "ion-positive": ion("positive"),
    "ion-negative": ion("negative"),
    "spectrum-base": spectrum(forms.spectrum_base),
    "survey-spectrum": spectrum(forms.survey_spectrum),
    "precursor-stick": spectrum(forms.precursor_stick),
    "fragment-spectrum": spectrum(forms.fragment_spectrum),
    "peak-spectrum": peak_spectrum,
    "cloud": cloud,
    "scan-bar": scan_bar,
    "wipe": wipe,
    "wash-bottle": wash_bottle,
    "drop": drop,
    "freeze-dryer": freeze_dryer,
    "dryer-chamber": dryer_chamber,
    "tube-rack": tube_rack,
    "balance": balance,
    "balance-pan": balance_pan,
    "balance-level": balance_level,
    "balance-wave": balance_wave,
    "pan-rack": pan_rack,
    "grinding-vial": grinding_vial,
    "tweezers": tweezers,
    "vial-body": vial_body,
    "vial-vessel": vial_vessel,
    "vial-cap": vial_cap,
    "vial-strap-open": vial_strap(False),
    "vial-strap-shut": vial_strap(True),
    "steel-ball": steel_ball,
    "powder-grain": powder_grain,
    "mill": mill,
    "mill-plate": mill_plate,
    "mill-hood": mill_hood,
    "mill-rack": mill_rack,
    "mill-bar": mill_bar,
    "centrifuge-top": centrifuge_top,
    "centrifuge-top-rotor": centrifuge_top_rotor,
    "centrifuge-cover": centrifuge_cover,
    "grinding-vial-top": grinding_vial_top,
    "centrifuge-bowl": centrifuge_bowl,
    "centrifuge-rotor": centrifuge_rotor,
    "centrifuge-lid": centrifuge_lid,
    "ethanol-bottle": ethanol_bottle,
    "ethanol-dispenser": ethanol_dispenser,
    "pair-rack": pair_rack,
    "extract-vial": extract_vial,
    "extract-cap": extract_cap,
    "extract-strap": extract_strap,
    "pipette": pipette,
    "wash-beaker": beaker(style.BEAKER),
    "waste-beaker": beaker(style.WASTE_BEAKER),
    "reagent-bottle": reagent_bottle,
    "bead-tray": bead_tray,
    "bead-jar": bead_jar,
    "jar-lid": jar_lid,
    "soap-bubbles": surface_mark(style.soap_bubbles),
    "water-waves": surface_mark(style.water_waves),
    "warm-air": surface_mark(style.warm_air),
    "sonicator": sonicator,
    "shimmer-rising": ripples(True),
    "shimmer-falling": ripples(False),
    "droplet": droplet,
    "rising-bubble": surface_mark(style.rising_bubble),
} | {f"sample-piece-{index}": sample_piece(index) for index in range(len(style.FRACTION_PIECES))} | {f"detail-{name}": detail_picture(name) for name in style.DETAILS} | {f"sign-{name}": sign(character) for character, name in style.SIGN_NAMES.items()}


def theme():
    """Returns the theme of the project, the roles that the exported drawings and their scenes paint, in the light scheme of the app."""
    palette = style.PALETTES["light"]
    return f"min_delta_e = {MIN_DELTA_E}\n" + "".join(f'\n[roles.{role}]\ncolor = "{palette[role]}"\n' for role in THEME_ROLES)


if __name__ == "__main__":
    (PROJECT / "assets").mkdir(exist_ok=True)
    for name, drawn in ASSETS.items():
        (PROJECT / "assets" / f"{name}.svg").write_text(drawn())
        print(PROJECT / "assets" / f"{name}.svg")
    (PROJECT / "theme.toml").write_text(theme())
    print(PROJECT / "theme.toml")
