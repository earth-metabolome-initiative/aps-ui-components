"""Checks that every thing that carries a code shows one code of its own on the exported drawings."""

import sys
import unittest
import xml.etree.ElementTree as ElementTree
from pathlib import Path

PROJECT = Path(__file__).resolve().parent
sys.path[:0] = [str(PROJECT)]

import export_assets

# The drawings that show the code of each thing, and the drawings that show the codes of several things.
SHOWN = {
    "tube": ("tube", "loaded-tube"),
    "box": ("code-plate",),
    "freezer": ("freezer",),
    "deep-freezer": ("deep-freezer",),
    "freeze-dryer": ("freeze-dryer",),
    "balance": ("balance",),
    "grinding-vial": ("grinding-vial", "vial-body", "vial-vessel"),
    "extract-vial": ("extract-vial",),
    "mill": ("mill",),
    "centrifuge": ("centrifuge-bowl",),
    "ethanol-bottle": ("ethanol-bottle",),
    "aliquot-vial": ("aliquot-vial",),
    "vial-box": ("vial-box-body", "packed-vial-box"),
    "liquid-chromatograph": ("liquid-chromatograph", "liquid-chromatograph-rows"),
}
GATHERED = {"packed-box": ("tube", "box")}
RECT = "{http://www.w3.org/2000/svg}rect"
PLATE = 30


def measures(rect):
    """Returns the left, the top and the side of a square, or nothing for another shape."""
    if rect.tag != RECT or rect.get("width") != rect.get("height"):
        return None
    return float(rect.get("x")), float(rect.get("y")), float(rect.get("width"))


def codes(name):
    """Returns the codes an exported drawing shows, each as the places of its marks on a plate of 30 units. A plate is a square with an outline followed by the square of its first corner, and its marks are the small paper squares drawn on it after that."""
    found = []
    for parent in ElementTree.fromstring(export_assets.ASSETS[name]()).iter():
        shapes = list(parent)
        for index, shape in enumerate(shapes[:-1]):
            plate, corner = measures(shape), measures(shapes[index + 1])
            if plate is None or corner is None or "paint-order" not in shape.attrib or abs(corner[2] / plate[2] - 0.3) > 0.01:
                continue
            left, top, side = plate
            marks = set()
            for mark in shapes[index + 1 :]:
                square = measures(mark)
                if square is None or not (left <= square[0] <= left + side and top <= square[1] <= top + side):
                    break
                if mark.get("fill") == "role:paper" and square[2] < 0.2 * side:
                    marks.add((round((square[0] - left) / side * PLATE, 1), round((square[1] - top) / side * PLATE, 1)))
            found.append(frozenset(marks))
    return found


class Codes(unittest.TestCase):
    def test_every_drawing_with_a_code_is_listed(self):
        listed = {name for names in SHOWN.values() for name in names} | set(GATHERED)
        self.assertEqual({name for name in export_assets.ASSETS if codes(name)}, listed)

    def test_a_thing_shows_one_code_on_all_its_drawings(self):
        for bearer, names in SHOWN.items():
            with self.subTest(bearer=bearer):
                self.assertEqual({code for name in names for code in codes(name)}, set(codes(names[0])))
                self.assertEqual(len(codes(names[0])), 1)

    def test_no_two_things_share_a_code(self):
        shown = {bearer: codes(names[0])[0] for bearer, names in SHOWN.items()}
        for bearer, code in shown.items():
            with self.subTest(bearer=bearer):
                self.assertEqual([other for other in shown if shown[other] == code], [bearer])

    def test_no_two_codes_differ_by_a_single_mark(self):
        shown = {bearer: codes(names[0])[0] for bearer, names in SHOWN.items()}
        for bearer, code in shown.items():
            with self.subTest(bearer=bearer):
                self.assertEqual([other for other in shown if other != bearer and len(shown[other] ^ code) < 2], [])

    def test_a_drawing_of_several_things_shows_the_code_of_each(self):
        for name, bearers in GATHERED.items():
            with self.subTest(name=name):
                self.assertEqual(set(codes(name)), {codes(SHOWN[bearer][0])[0] for bearer in bearers})
                self.assertEqual(len(codes(name)), len(bearers))


if __name__ == "__main__":
    unittest.main()
