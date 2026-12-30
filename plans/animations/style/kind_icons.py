"""Draws procedure actions and an unclassified asset model. Run with a folder, it writes the previews there and the icons of the product into `icons/kinds`."""

import sys
from html import escape
from pathlib import Path

import style_sheet as ink

ICON = 24
ICON_STROKE = 2
ICON_LIGHT = 1.25
ICON_CUT = 0.75
ICON_CORNER = 1
ICON_TIP = 1.15
ICON_THIN = ("light", "cut")
ICON_FILES = Path(__file__).resolve().parents[3] / "icons" / "kinds"


def icon_rules(palette):
    """Returns icon stroke widths with colours inherited from the sheet."""
    widths = {"mass": 2 * ICON_CUT, "shell": ICON_STROKE, "shell-halo": ICON_STROKE + 2 * ICON_CUT, "light": ICON_LIGHT, "cut": ICON_CUT}
    return "".join(f".icon .{name}{{stroke-width:{ink.number(width)}}}" for name, width in widths.items())


def _path(outline, classes="ink", free=False, pointed=False):
    """Returns a path with its corners rounded by F9, a shell line as far from its corner as leaves its inner side the radius of a shape. A thin line is left as it is. A free path, a drop, a piece, a glint or a bracket, keeps its corners and says so with the class `free`. A pointed path, a blade, keeps its point and says so with the class `pointed`."""
    names = classes.split()
    if free:
        return f'<path class="{classes} free" d="{outline}"/>'
    if not any(name in ICON_THIN for name in names):
        outline = ink.rounded(outline, ICON_CORNER + (ICON_STROKE / 2 if "shell" in names else 0), pointed)
    return f'<path class="{classes + " pointed" if pointed else classes}" d="{outline}"/>'


def _arrow(outline, tip):
    """Returns a shell line with its tip, a triangle drawn `ICON_TIP` times larger about its middle so that its rounded corners reach as far as its outline."""
    places = ink.corners(tip)
    middle = [sum(axis) / len(places) for axis in zip(*places)]
    grown = [tuple(centre + (value - centre) * ICON_TIP for centre, value in zip(middle, place)) for place in places]
    return _path(outline, "shell") + _path("M" + "L".join(ink.point(place) for place in grown) + "Z")


def _shelf():
    """Returns a storage shelf open on its left, with one board."""
    return _path("M8 8V3H21V21H8V16M8 17H21", "shell")


def procedure():
    """Returns a clipboard with two completed steps."""
    return '<rect class="ink" x="4" y="3" width="16" height="19" rx="2"/><rect class="mass" x="8" y="2" width="8" height="4" rx="1"/>' + _path("M7 10L8 11L10 8.5M7 16L8 17L10 14.5M12 10H17M12 16H17", "cut")


def aliquoting():
    """Returns a dropper dispensing into a row of tubes."""
    tubes = "".join(f"M{left} 15V19A2 2 0 0 0 {left + 4} 19V15" for left in (3, 10, 17))
    return _path(tubes, "shell") + '<rect class="ink" x="3" y="2" width="4" height="5" rx="2"/>' + _path("M4 5H6V8L5 10L4 8Z") + _path("M5 11C4 12 3.5 12.5 3.5 13A1.5 1.5 0 0 0 6.5 13C6.5 12.5 6 12 5 11Z", free=True)


def ball_milling():
    """Returns beads and sample fragments inside a shaking vial."""
    return '<rect class="shell" x="6" y="5" width="12" height="16" rx="2"/><rect class="ink" x="6" y="2" width="12" height="4" rx="1"/><circle class="ink" cx="9.5" cy="10" r="1.7"/><circle class="ink" cx="14.5" cy="16.5" r="1.7"/>' + _path("M13 8L16 8.5L15 10L15.5 12L12.5 11ZM8 15L10.5 13.5L10 15.5L11.5 17L9 18ZM8 19L10 18.5L10.5 19.5L8.5 19.8Z", free=True) + _path("M3 7L2.5 10L3.5 13L2.5 17M21 7L21.5 10L20.5 13L21.5 17", "light")


def centrifuging():
    """Returns a rotor with a clockwise sweep."""
    rotor = '<circle class="ink" cx="12" cy="12" r="2"/>' + ''.join(ink.group('<rect class="ink" x="10" y="6" width="4" height="5" rx="2"/>', f'rotate({angle} 12 12)') for angle in (0, 120, 240))
    return rotor + _arrow("M20.5 13A8.5 8.5 0 1 1 16 4.5", "M15 1.5L20 5L14 7Z")


def container_sealing():
    """Returns a ridged tube cap descending onto its mouth."""
    return '<rect class="ink" x="3" y="4" width="12" height="5" rx="1"/><rect class="ink" x="7" y="2" width="4" height="3" rx="1"/>' + _path("M5.5 5.5V7.5M9 5.5V7.5M12.5 5.5V7.5", "cut") + _path("M4 13H14M5 13V18L9 21L13 18V13", "shell") + _arrow("M19 6V12", "M16.5 11L19 15L21.5 11Z")


def disposal():
    """Returns a discard falling into a lattice waste basket."""
    return _path("M4 10H20L18 21Q18 22 17 22H7Q6 22 6 21Z") + _path("M8 12L9 20M12 12V20M16 12L15 20M6 14H18M6.5 18H17.5", "cut") + _path("M9 2L13 3L12 6L8 5Z") + _path("M15 4L15 7M14 6L15 7L16 6", "light")


def fractioning():
    """Returns three separated column bands leaving sideways."""
    return '<rect class="shell" x="3" y="3" width="9" height="18" rx="2"/>' + _path("M3 4H12V8H3ZM3 10H12V14H3Z") + _path("M5 10L7 14M8 10L10 14", "cut") + _path("M3 9H12M3 15H12", "light") + _path("M13.5 5H17V3L21 6L17 9V7H13.5ZM13.5 11H17V9L21 12L17 15V13H13.5ZM13.5 17H17V15L21 18L17 21V19H13.5Z")


def freeze_drying():
    """Returns water lifted away from frozen material."""
    return ink.snowflake((8.5, 16), 5) + _path("M9 2C7.5 4 6 5.5 6 7A3 3 0 0 0 12 7C12 5.5 10.5 4 9 2Z", free=True) + _arrow("M19 14V6", "M16 7L19 2.5L22 7Z")


def freezing():
    """Returns a snowflake beside a falling temperature arrow."""
    return ink.snowflake((8.5, 11), 6) + _arrow("M19 3V18", "M15.5 16L19 21L22.5 16Z")


def geopositioning():
    """Returns a position pin locating its concentric rings."""
    return '<ellipse class="light" cx="12" cy="18.5" rx="9" ry="3"/><ellipse class="light" cx="12" cy="18.5" rx="4.5" ry="1.5"/>' + _path("M12 18C10 15 6 10 6 8A6 6 0 1 1 18 8C18 10 14 15 12 18Z", "mass") + '<circle class="hole" cx="12" cy="8" r="2"/>'


def harvesting():
    """Returns a scythe with its curved blade and two grips."""
    return _path("M17 5C10 1.5 4 4 2 12C6 7 10 6 16 8Z", pointed=True) + _path("M16 7C14 12 15 16 11 21M15 12H19M13.5 17H17", "shell") + _path("M3 16Q5 13 8 12", "light")


def packaging():
    """Returns an object entering an open folded box."""
    return _path("M5 13L12 16L19 13V20L12 22L5 20ZM2 11L5 8L12 11L9 14ZM12 11L19 8L22 11L15 14Z") + _path("M12 17V21", "cut") + _arrow("M12 2.5V7", "M9 5.5L12 9.5L15 5.5Z")


def photographing():
    """Returns viewfinder brackets around an exposure burst."""
    return _path("M3 7L3 3L7 3M17 3L21 3L21 7M21 17L21 21L17 21M7 21L3 21L3 17", "shell", free=True) + _path("M12 6L13.5 10.5L18 12L13.5 13.5L12 18L10.5 13.5L6 12L10.5 10.5Z", free=True)


def pouring():
    """Returns a tilted jerry can pouring from its spout."""
    can = '<rect class="ink" x="4" y="7" width="10" height="12" rx="1.5"/>' + _path("M6 7V4H11V7", "shell") + _path("M13 8H16V6H18V10H13Z") + _path("M7 10L11 16M11 10L7 16", "cut")
    return ink.group(can, "rotate(-30 11 12)") + _path("M15.06 5.04Q20 5 20 10V16", "light") + _path("M20 18C18.5 20 18.5 21.5 20 21.5C21.5 21.5 21.5 20 20 18Z", free=True)


def retrieval():
    """Returns a load leaving a storage shelf."""
    return ink.group(_shelf() + _arrow("M14 12H4.5", "M6 8.5L1.5 12L6 15.5Z"), "translate(24 0) scale(-1 1)")


def storage():
    """Returns a load entering a storage shelf."""
    return _shelf() + _arrow("M2.5 12H14", "M12 8.5L16.5 12L12 15.5Z")


def supernatant_collection():
    """Returns liquid drawn off above a tube pellet."""
    return _path("M3 6V17L8 21L13 17V6", "shell") + _path("M4 11H12", "light") + '<ellipse class="ink" cx="8" cy="17.6" rx="2" ry="1.2"/><rect class="mass" x="6" y="2" width="4" height="5" rx="2"/>' + _path("M7.25 6H8.75V11L8 14L7.25 11Z", "mass") + _arrow("M19 13V6", "M16 7L19 2.5L22 7Z")


def weighing():
    """Returns a traditional balance with a tilted beam and hanging pans."""
    return _path("M12 4V21M8 21H16M4 6L20 9", "shell") + '<circle class="ink" cx="12" cy="5" r="2"/>' + _path("M4 7L2.5 14M4 7L7 14M20 10L17 17M20 10L21.5 17", "light") + _path("M1.5 14H8Q7 18 4.5 18Q2 18 1.5 14ZM16 17H22.5Q22 21 19.5 21Q17 21 16 17Z")


KIND_ICONS = {
    "procedure_templates": ("Procedure", procedure),
    "aliquoting_procedure_templates": ("Aliquoting", aliquoting),
    "ball_mill_procedure_templates": ("Ball milling", ball_milling),
    "centrifuge_procedure_templates": ("Centrifuging", centrifuging),
    "container_sealing_procedure_templates": ("Container sealing", container_sealing),
    "disposal_procedure_templates": ("Disposal", disposal),
    "fractioning_procedure_templates": ("Fractioning", fractioning),
    "freeze_drying_procedure_templates": ("Freeze-drying", freeze_drying),
    "freezing_procedure_templates": ("Freezing", freezing),
    "geopositioning_procedure_templates": ("Geopositioning", geopositioning),
    "harvesting_procedure_templates": ("Harvesting", harvesting),
    "packaging_procedure_templates": ("Packaging", packaging),
    "photograph_procedure_templates": ("Photographing", photographing),
    "pouring_procedure_templates": ("Pouring", pouring),
    "retrieval_procedure_templates": ("Retrieval", retrieval),
    "storage_procedure_templates": ("Storage", storage),
    "supernatant_procedure_templates": ("Supernatant collection", supernatant_collection),
    "weighing_procedure_templates": ("Weighing", weighing),
}


def kind_icon(table):
    """Returns the wrapped action icon with a generic fallback."""
    return f'<g class="icon">{KIND_ICONS.get(table, KIND_ICONS["procedure_templates"])[1]()}</g>'


def icon_file(table):
    """Returns the file that holds a kind icon for the product."""
    return f'<svg xmlns="http://www.w3.org/2000/svg" class="icon" width="{ICON}" height="{ICON}" viewBox="0 0 {ICON} {ICON}" aria-hidden="true">{KIND_ICONS[table][1]()}</svg>\n'


@ink.made
def asset_model(tone="ink"):
    """Returns a rounded solid with an attached identification tag."""
    body = f'<rect class="{ink.haloed(tone)}" x="62" y="55" width="112" height="140" rx="34"/>'
    tether = f'<path class="{ink.outlined(tone)}" d="M153 73Q185 40 192 70Q194 89 173 98"/>'
    tag = f'<path class="{ink.haloed(tone)}" d="M162 85L183 85L198 103L198 141Q198 147 192 147H162Q156 147 156 141V91Q156 85 162 85Z"/><circle class="hole" cx="175" cy="96" r="3"/>'
    return body + tether + tag + ink.code_plate(162, 108, 30, tone, bearer="asset-model")


def icon_tiles():
    """Returns eighteen enlarged actions and two reference tiles."""
    tiles = [(label, ink.group(kind_icon(table), "translate(48 48) scale(6)")) for table, (label, _) in KIND_ICONS.items()]
    tiles.append(("asset model without its own drawing", asset_model()))
    small = ""
    for index, table in enumerate(KIND_ICONS):
        left, top = 15 + index % 6 * 36, 45 + index // 6 * 42
        small += f'<rect class="rule" fill="none" x="{left}" y="{top}" width="30" height="30" rx="6"/>'
        small += ink.group(kind_icon(table), f"translate({left + 3} {top + 3})")
    tiles.append(("real size, 24 px in a 30 px tile", small))
    return tiles


def preview(palette):
    """Returns a four column sheet with captions and a paper background."""
    tiles = icon_tiles()
    content = f'<rect class="hole" width="960" height="1200"/>'
    for index, (label, markup) in enumerate(tiles):
        framed = f'<svg width="240" height="218" viewBox="0 0 240 218">{markup}</svg><text class="note" text-anchor="middle" x="120" y="232">{escape(label)}</text>'
        content += ink.group(framed, f"translate({index % 4 * ink.TILE} {index // 4 * ink.TILE})")
    return f'<svg xmlns="http://www.w3.org/2000/svg" width="960" height="1200" viewBox="0 0 960 1200"><style>{ink.stylesheet(palette)}{icon_rules(palette)}</style>{content}</svg>'


if __name__ == "__main__":
    target = Path(sys.argv[1])
    target.mkdir(parents=True, exist_ok=True)
    for name, palette in ink.PALETTES.items():
        (target / f"kind-icons-{name}.svg").write_text(preview(palette))
    for table in KIND_ICONS:
        (ICON_FILES / f"{table}.svg").write_text(icon_file(table))
