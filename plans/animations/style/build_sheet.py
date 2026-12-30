"""Writes the style sheet of the ink silhouette style in the light and in the dark scheme."""

import re
import subprocess
import sys
import tempfile
from pathlib import Path

import kind_icons
import style_sheet as style
from style_sheet import TILE

STYLE = Path(__file__).resolve().parent
COLLECTION = STYLE.parent / "collection"
ENGINE_TONE = re.compile(r"var\(--svgoat-([a-z0-9-]+), [^)]+\)")

KEY_POSES = {
    "ecosystem-photo": ((0.6, "brackets come in from the frame corners"), (1.85, "brackets close on the habitat, flash"), (2.85, "the habitat draws back, its photograph lands"), (4.55, "brackets leave, rest and confirm")),
    "sample-photo": ((0.6, "brackets come in from the frame corners"), (1.85, "brackets close on the plant, flash"), (2.85, "the plant draws back, its photograph lands"), (4.55, "brackets leave, rest and confirm")),
    "labelled-sample-photo": ((0.6, "brackets come in from the frame corners"), (1.85, "brackets close on plant and plate, flash"), (2.85, "both draw back, their photograph lands"), (4.55, "brackets leave, rest and confirm")),
    "detail-photo-leaf": ((1.85, "the camera closed in on the leaf to collect, flash"), (4.55, "photograph of the leaf to collect at rest")),
    "detail-photo-flower": ((1.85, "the camera closed in on the flower, flash"), (4.55, "photograph of the flower at rest")),
    "detail-photo-herbivory": ((1.85, "the camera closed in on the caterpillar, flash"), (4.55, "photograph of the caterpillar at rest")),
    "detail-photo-refuge": ((1.85, "the camera closed in on the eggs, flash"), (4.55, "photograph of the eggs at rest")),
    "label-photo": ((0.2, "the plant stands by its name plate"), (1.85, "the camera closed in on the plate, flash"), (2.85, "the plate draws back, its photograph lands"), (4.55, "brackets leave, rest and confirm")),
    "splat-recording": ((1.7, "the camera starts round the plant"), (3.6, "half way round, each direction is marked"), (5.85, "the plant turns into ellipses"), (7.8, "they turned once, confirm")),
    "site-video": ((1.2, "the red mark beats, the video starts"), (2.8, "the camera travels, near things pass faster"), (4.2, "it reaches the tree and the plant"), (6.6, "the video plays on its card, confirm")),
    "sample-video": ((1.2, "the red mark beats, the video starts"), (2.8, "the camera travels past the plant"), (4.2, "it stops beside the plant"), (6.6, "the video plays on its card, confirm")),
    "leaf-wrap": ((0.2, "filter with the leaf from the cut"), (0.95, "a tap settles the leaf inside"), (2.15, "top folds down twice"), (4.0, "sides fold in, rest and confirm")),
    "tube-scan": ((0.75, "camera follows the packet into the tube"), (2.15, "cap comes down"), (3.75, "code is read"), (4.9, "rest and confirm")),
    "box-preserve": ((1.35, "the code of the box is read"), (2.6, "the tube tips over as it drops"), (3.65, "the lid comes down"), (5.0, "cold, rest and confirm")),
    "box-freeze": ((1.35, "the code of the freezer is read"), (2.6, "the box goes onto a shelf"), (3.62, "the door swings shut"), (5.0, "cold, rest and confirm")),
    "box-retrieve": ((1.35, "the code of the freezer is read"), (2.35, "the door swings open"), (3.3, "the box slides out"), (4.5, "rest and confirm")),
    "tube-retrieve": ((0.75, "the lid lifts off"), (1.7, "the tube rises and turns upright"), (3.75, "the camera closes in, the code is read"), (4.9, "rest and confirm")),
    "tube-dry": ((1.35, "the code of the freeze dryer is read"), (2.95, "the chamber lifts off, the tube goes in"), (4.0, "the chamber comes down"), (6.5, "cold, the time is up, confirm")),
    "tube-dried": ((0.8, "the time is up, the chamber lifts off"), (1.3, "the tube rises out of its rack"), (3.75, "the camera closes in, the code is read"), (4.9, "rest and confirm")),
    "packet-weigh": ((1.05, "the cap is unscrewed and lifts off, the packet rises"), (2.0, "the camera follows the packet to the balance"), (3.4, "the code of the balance is read"), (5.45, "the packet lands, the balance settles, confirm")),
    "fraction-weigh": ((4.0, "the packet leaves the pan and unfolds"), (4.85, "tweezers take a piece, the camera follows"), (6.45, "the code of the vial is read"), (11.5, "piece by piece, it settles, confirm")),
    "balls-drop": ((1.55, "the camera closes in, three balls wait"), (1.98, "the first ball drops in"), (3.8, "one after the other"), (5.7, "the cap swings shut, confirm")),
    "vial-clamp": ((1.1, "the camera draws back, the vial rises"), (3.6, "the code of the mill is read"), (5.25, "the vial is in, the bar comes down"), (8.1, "hood down, the camera closes in")),
    "vial-grind": ((0.2, "the shut vial in the shut mill"), (0.9, "the plate shakes, the pieces break"), (1.5, "the chips grind into powder"), (3.7, "powder in the foot, confirm")),
    "ethanol-dose": ((6.0, "the cap is open, the code of the bottle is read"), (7.3, "the piston rises, the dose shows"), (9.6, "the dose falls onto the powder"), (11.0, "the vial stays open, confirm")),
    "wet-grind": ((2.3, "clear of the spout, the cap swings shut"), (5.2, "into the mill, the bar comes down"), (8.3, "the plate shakes, the ethanol takes the powder"), (10.8, "the ethanol is cloudy, confirm")),
    "centrifuge-spin": ((0.3, "the shut vial in the shut mill"), (3.0, "the vial travels to the centrifuge"), (4.8, "cut open, the code is read"), (6.4, "the vial sits, the blank comes down"), (7.75, "both sit, the lid is shut"), (9.1, "from above, the rotor spins"), (11.15, "the powder is packed under clear ethanol"), (12.6, "the vial is out, confirm")),
    "extract-take": ((0.9, "the vial travels from the centrifuge"), (3.0, "the code of the empty vial is read"), (5.05, "the tip is down between the balls"), (6.05, "the clear extract is up the tip"), (9.0, "the extract is in its vial"), (10.4, "the cap is shut, the pellet leaves"), (11.2, "the extract is shut, confirm")),
    "extract-weigh": ((1.4, "the vial is carried, the camera follows"), (2.8, "the code of the balance is read"), (4.2, "the vial lands, the pan gives"), (5.3, "the balance holds, confirm")),
    "blade-clean": ((1.2, "the bottle wets the paper"), (2.85, "the paper wipes the blade"), (4.08, "the paper is thrown away"), (5.1, "the blade is clean, check")),
}


def key_poses(scene):
    """Returns the tiles of a scene of `aps-animations`, each the frame the `stills` task of `xtask` draws of it at the seconds of a key pose, under the label of that pose. The task runs as a release build, the profile the tests of the scenes run in."""
    poses = KEY_POSES[scene]
    with tempfile.TemporaryDirectory() as folder:
        subprocess.run(["cargo", "run", "--release", "--quiet", "--package", "xtask", "--", "stills", str(COLLECTION), folder, scene, *(str(seconds) for seconds, _ in poses)], check=True, cwd=STYLE)
        frames = [Path(folder, f"{scene}-{index}.svg").read_text() for index in range(len(poses))]
    return [(label, frame.replace("<svg ", f'<svg width="{TILE}" height="{TILE}" ', 1)) for (_, label), frame in zip(poses, frames)]


def rows():
    """Returns every row of the sheet as its title and its (label, markup) tiles."""
    details = [key_poses(f"detail-photo-{name}") for name in ("leaf", "flower", "herbivory", "refuge")]
    return [
        ("Cast, every thing in ink", style.cast()),
        ("One plant drawing, the collected part carries its natural colour", style.part_frames()),
        ("One tree drawing for the bark, with the scar its strip leaves and the gouge that lifts it", style.tree_frames()),
        ("The cut composed from the collected part and the tool in the slot", style.slot_frames()),
        ("C5 Ecosystem photo, four key poses", key_poses("ecosystem-photo")),
        ("Recording for gaussian splatting, four key poses", key_poses("splat-recording")),
        ("Video of the site, four key poses", key_poses("site-video")),
        ("Video of the sample, four key poses", key_poses("sample-video")),
        ("C6 Sample photo, four key poses", key_poses("sample-photo")),
        ("C6 Sample photo of a labelled plant, four key poses", key_poses("labelled-sample-photo")),
        ("C7 Detail photo, the shot of each of its four features", [shot for shot, _ in details]),
        ("C7 Detail photo, the end pose of each of its four features", [end for _, end in details]),
        ("C8 Label photo, four key poses", key_poses("label-photo")),
        ("C11 Cut of a leaf with scissors, four key poses", style.cut_frames("leaf", "scissors")),
        ("C11 Cut of a flower with a scalpel, four key poses", style.cut_frames("flower", "scalpel")),
        ("C11 Cut of a fruit with scissors, four key poses", style.cut_frames("fruit", "scissors")),
        ("C11 Cut of a root with a scalpel, the plant lifted and its stem held back, four key poses", style.cut_frames("root", "scalpel")),
        ("C11 Cut of bark with a gouge, four key poses", style.cut_frames("bark", "gouge")),
        ("C11 A sapling too small to cut is collected whole, four key poses", style.sapling_frames()),
        ("C12 Wrap, four key poses", key_poses("leaf-wrap")),
        ("C13 Tube and scan, four key poses", key_poses("tube-scan")),
        ("C14 Preserve, four key poses", key_poses("box-preserve")),
        ("Freeze, four key poses", key_poses("box-freeze")),
        ("Retrieve, four key poses", key_poses("box-retrieve")),
        ("Tube out of the box, four key poses", key_poses("tube-retrieve")),
        ("Tube into the freeze dryer, four key poses", key_poses("tube-dry")),
        ("Tube out of the freeze dryer, four key poses", key_poses("tube-dried")),
        ("Packet onto the balance, four key poses", key_poses("packet-weigh")),
        ("Fraction into the grinding vial, four key poses", key_poses("fraction-weigh")),
        ("Three steel balls into the grinding vial, four key poses", key_poses("balls-drop")),
        ("The grinding vial clamped in the mill, four key poses", key_poses("vial-clamp")),
        ("The dried sample ground in the mill, four key poses", key_poses("vial-grind")),
        ("Ethanol onto the ground sample, four key poses", key_poses("ethanol-dose")),
        ("The ground sample ground wet in the ethanol, four key poses", key_poses("wet-grind")),
        ("The grinding vial spun in the centrifuge, eight key poses", key_poses("centrifuge-spin")),
        ("The extract taken off the pellet, seven key poses", key_poses("extract-take")),
        ("The extract weighed in its vial, four key poses", key_poses("extract-weigh")),
        ("Clean the blade, four key poses", key_poses("blade-clean")),
        ("Dewar of a cryogenic liquid, closed by default, with falling fog, the symbol of its coolant and an optional code", style.dewar_frames()),
        ("Kind icons of the procedure template cards, drawn on a 24 unit grid with the icon weights", kind_icons.icon_tiles()),
    ]


def sheet(palette_name, rows):
    """Returns the sheet of a palette, the rows built before the rules so every scale has its strokes. A frame the engine drew names each paint by the custom property of its role, which takes the tone of the palette here, so the sheet holds no property a renderer has to resolve."""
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
    body = ENGINE_TONE.sub(lambda found: palette[found.group(1)], body)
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
