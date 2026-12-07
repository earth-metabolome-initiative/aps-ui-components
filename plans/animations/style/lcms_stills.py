"""Stills of the LC-MS forms on paper, one for each approval."""

import io
import sys
from pathlib import Path
from xml.etree import ElementTree

import cairosvg
from PIL import Image

STYLE = Path(__file__).resolve().parent
sys.path[:0] = [str(STYLE), str(STYLE.parent), str(STYLE.parent / "collection")]

import export_assets
import lcms_forms as forms
import lcms_motion as rigs
import motion_proof as proof
import style_sheet as style

OPTIONS = STYLE / "options" / "lcms"
PALETTE = style.PALETTES["light"]
GUTTER = 24
DOTS = 4

STILLS = {
    "aliquot-vial": lambda: [style.tube(capped=True, tone="second"), forms.aliquot_vial()],
    "vial-box": lambda: [forms.vial_box(), forms.vial_box_shut()],
    "vial-holder": lambda: [forms.vial_holder([(0, 0)])],
    "liquid-chromatograph": lambda: [style.group(forms.liquid_chromatograph(), "translate(56 0)")],
    "mass-spectrometer": lambda: [style.group(forms.mass_spectrometer(), "translate(-56 -50)")],
    "lcms-system": lambda: [forms.lcms_system()],
    "cold-store": lambda: [forms.cold_store()],
    "cloud": lambda: [forms.FORMS["cloud"]()],
    "ions": lambda: [style.group(forms.FORMS[name](), "translate(-56 -50)") for name in ("ion-positive", "ion-negative")],
    "spectra": lambda: [style.group(forms.FORMS[name](), "translate(-56 39)") for name in ("survey-spectrum", "fragment-spectrum")],
    "vial-box-retrieve": lambda: [style.retrieve_stage(held, forms.cold_box(), forms.COLD_READING) for held in proof.retrieve_keys()],
    "system-scan": lambda: [rigs.system_scan_stage(held) for held in rigs.system_scan_keys()],
    "vial-place": lambda: [rigs.vial_place_stage(held) for held in rigs.vial_place_keys()],
    "holder-dock": lambda: [rigs.holder_dock_stage(held) for held in rigs.holder_dock_keys()],
    "sequence-start": lambda: [rigs.sequence_stage(held) for held in rigs.sequence_keys()],
    "data-push": lambda: [rigs.data_push_stage(held) for held in rigs.data_push_keys()],
}


def coloured(markup):
    """Returns a drawing as elements that carry their own paints in the colours of the palette, the halo of every mass as an element of its own under it, which shows the same picture on a renderer that paints a stroke over its fill."""
    root = export_assets.plain(markup)
    for parent in list(root.iter()):
        for index in reversed(range(len(parent))):
            shape = parent[index]
            if shape.attrib.pop("paint-order", None):
                parent.insert(index, ElementTree.Element(shape.tag, {**shape.attrib, "fill": "none"}))
                shape.set("stroke", "none")
    for element in root.iter():
        for paint in ("fill", "stroke"):
            role = element.get(paint, "")
            if role.startswith("role:"):
                element.set(paint, PALETTE[role.removeprefix("role:")])
    return "".join(ElementTree.tostring(child, encoding="unicode") for child in root)


def sheet(tiles, reach=0):
    """Returns the SVG of drawings side by side on paper, each in its own frame with a margin of a reach on every side."""
    side = style.TILE + 2 * reach
    wide = len(tiles) * side + (len(tiles) - 1) * GUTTER
    framed = "".join(
        f'<svg x="{index * (side + GUTTER)}" y="0" width="{side}" height="{side}" viewBox="{-reach} {-reach} {side} {side}">{coloured(tile)}</svg>'
        for index, tile in enumerate(tiles)
    )
    return (
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {wide} {side}" width="{wide}" height="{side}">'
        f'<rect width="{wide}" height="{side}" fill="{PALETTE["paper"]}"/>{framed}</svg>\n'
    )


def picture(markup, dots=DOTS, reach=0):
    """Returns the PNG of one drawing on paper at a number of dots for each unit."""
    return cairosvg.svg2png(bytestring=sheet([markup], reach).encode(), scale=dots)


def write(name):
    """Writes a still as a drawing and as a picture, and returns where the two are."""
    OPTIONS.mkdir(parents=True, exist_ok=True)
    drawing = sheet(STILLS[name]())
    vector, raster = OPTIONS / f"{name}.svg", OPTIONS / f"{name}.png"
    vector.write_text(drawing)
    Image.open(io.BytesIO(cairosvg.svg2png(bytestring=drawing.encode(), scale=DOTS))).convert("RGB").save(raster, optimize=True)
    return vector, raster


if __name__ == "__main__":
    for still in sys.argv[1:] or STILLS:
        print(*write(still))
