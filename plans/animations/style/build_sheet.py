"""Writes the style sheet of the ink silhouette style in the light and in the dark scheme."""

import sys
from pathlib import Path

import kind_icons
import motion_proof as proof
import style_sheet as style
from style_sheet import TILE


def rows():
    """Returns every row of the sheet as its title and its (label, markup) tiles."""
    return [
        ("Cast, every thing in ink", style.cast()),
        ("One plant drawing, the collected part carries its natural colour", style.part_frames()),
        ("One tree drawing for the bark, with the scar its strip leaves and the gouge that lifts it", style.tree_frames()),
        ("The cut composed from the collected part and the tool in the slot", style.slot_frames()),
        ("C5 Ecosystem photo, four key poses", style.habitat_frames(proof.habitat_keys())),
        ("C6 Sample photo, four key poses", style.photo_frames()),
        ("C6 Sample photo of a labelled plant, four key poses", style.labelled_photo_frames()),
        ("C7 Detail photo, the shot of each of its four features", style.detail_frames()),
        ("C7 Detail photo, the end pose of each of its four features", style.detail_ends()),
        ("C8 Label photo, four key poses", style.label_frames()),
        ("C11 Cut of a leaf with scissors, four key poses", style.cut_frames("leaf", "scissors")),
        ("C11 Cut of a flower with a scalpel, four key poses", style.cut_frames("flower", "scalpel")),
        ("C11 Cut of a fruit with scissors, four key poses", style.cut_frames("fruit", "scissors")),
        ("C11 Cut of a root with a scalpel, the plant lifted and its stem held back, four key poses", style.cut_frames("root", "scalpel")),
        ("C11 Cut of bark with a gouge, four key poses", style.cut_frames("bark", "gouge")),
        ("C11 A sapling too small to cut is collected whole, four key poses", style.sapling_frames()),
        ("C12 Wrap, four key poses", style.wrap_frames(proof.wrap_keys())),
        ("C13 Tube and scan, four key poses", style.tube_frames(proof.tube_keys())),
        ("C14 Preserve, four key poses", style.box_frames(proof.box_keys())),
        ("Freeze, four key poses", style.freeze_frames(proof.freeze_keys())),
        ("Retrieve, four key poses", style.retrieve_frames(proof.retrieve_keys())),
        ("Tube out of the box, four key poses", style.unbox_frames(proof.unbox_keys())),
        ("Tube into the freeze dryer, four key poses", style.dry_frames(proof.dry_keys())),
        ("Tube out of the freeze dryer, four key poses", style.dried_frames(proof.dried_keys())),
        ("Packet onto the balance, four key poses", style.weigh_frames(proof.weigh_keys())),
        ("Fraction into the grinding vial, four key poses", style.fraction_frames(proof.fraction_keys())),
        ("Three steel balls into the grinding vial, four key poses", style.balls_frames(proof.balls_keys())),
        ("Clean the blade, four key poses", style.clean_frames(proof.clean_keys(), len(proof.CLEAN_DROPS))),
        ("Dewar of a cryogenic liquid, closed by default, with falling fog, the symbol of its coolant and an optional code", style.dewar_frames()),
        ("Kind icons of the procedure template cards, drawn on a 24 unit grid with the icon weights", kind_icons.icon_tiles()),
    ]


def sheet(palette_name, rows):
    """Returns the sheet of a palette, the rows built before the rules so every scale has its strokes."""
    palette = style.PALETTES[palette_name]
    width, margin, band = 4 * TILE, 86, 40
    body = f'<text class="title" x="16" y="30" style="font-size:20px;fill:{palette["ink"]}">Ink silhouette style. {palette["caption"]}</text>'
    cursor = margin
    for title, tiles in rows:
        body += f'<text class="title" x="16" y="{cursor - 14}">{title}</text>'
        for index, (label, markup) in enumerate(tiles):
            left, top = (index % 4) * TILE, cursor + (index // 4) * TILE
            caption = f'<text class="note" x="{TILE / 2}" y="{TILE - 8}" text-anchor="middle">{label}</text>'
            body += style.group(f'<g clip-path="url(#frame)">{markup}</g>{caption}', f"translate({left} {top})")
            if index % 4:
                body += f'<path class="rule" d="M{left} {top + 16}L{left} {top + TILE - 16}"/>'
        cursor += TILE * ((len(tiles) + 3) // 4) + band
    height = cursor - band + 8
    return (
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {width} {height}" width="{width}" height="{height}">'
        f'<defs><clipPath id="frame"><rect width="{TILE}" height="{TILE - 22}"/></clipPath></defs>'
        f"<style>{style.stylesheet(palette)}{kind_icons.icon_rules(palette)}</style>"
        f'<rect width="{width}" height="{height}" fill="{palette["paper"]}"/>{body}</svg>'
    )


if __name__ == "__main__":
    target = Path(sys.argv[1])
    drawn = rows()
    for name in style.PALETTES:
        (target / f"style-sheet-{name}.svg").write_text(sheet(name, drawn))
        print(target / f"style-sheet-{name}.svg")
