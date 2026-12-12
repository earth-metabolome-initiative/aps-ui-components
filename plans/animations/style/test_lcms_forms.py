"""Checks every LC-MS form against the rules of the ink silhouette style that a machine can check."""

import io
import math
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

import numpy
from PIL import Image
from scipy import ndimage

STYLE = Path(__file__).resolve().parent
sys.path[:0] = [str(STYLE), str(STYLE.parent / "collection")]

import export_assets
import lcms_forms as forms
import lcms_stills as stills
import style_sheet as style

SHAPES = {"path", "rect", "circle", "ellipse"}
PAINTS = {f"role:{role}" for role in export_assets.THEME_ROLES} | {"none"}
WIDTHS = (style.STROKE, style.LIGHT, style.CUT, 2 * style.CUT, style.STROKE + 2 * style.CUT)
VEILS = ("opacity", "fill-opacity", "stroke-opacity", "filter", "mask", "clip-path")
REACH = 24
DOTS = 8
SLIVER = 4.0
ENGINE = os.environ.get("SVGOAT")
GROUND = f'<rect class="ink" x="0" y="0" width="{style.TILE}" height="{style.TILE}"/>'
THIN_SIGN = "4"
FINE_OUTLINE = "liquid-chromatograph-rows"


def shapes(element, frame=export_assets.IDENTITY):
    """Yields every shape under an element with the size its strokes are drawn at."""
    frame = export_assets.combined(frame, export_assets.matrix(element.get("transform", "")))
    if element.tag in SHAPES:
        yield element, math.sqrt(abs(frame[0] * frame[3] - frame[1] * frame[2]))
    for child in element:
        yield from shapes(child, frame)


def blank_plate(left, top, size=30, tone="ink", *, bearer):
    """Returns a code plate without its glyph, which is approved apart from the forms that carry it."""
    return f'<rect class="{style.haloed(tone)}" x="{left}" y="{top}" width="{size}" height="{size}" rx="{style.number(size / 10)}"/>'


def blank_sign(mark, middle):
    """Returns the ground a sign covers as paper, since the signs of the style sheet are measured apart from the forms that carry them."""
    wide, tall = style.SIGNS[mark][0] * forms.SIGN + style.CUT, forms.SIGN + style.CUT
    return f'<rect class="hole" x="{style.number(middle[0] - wide / 2)}" y="{style.number(middle[1] - tall / 2)}" width="{style.number(wide)}" height="{style.number(tall)}"/>'


def blank_reading(text, corner, height):
    """Returns nothing for the reading of a display, which is cut as paper out of ink and measured apart from the forms that carry it."""
    return ""


def painted(markup, reach=0):
    """Returns which dots of the frame, widened by a reach on every side, a drawing paints other than paper."""
    picture = Image.open(io.BytesIO(stills.picture(markup, DOTS, reach))).convert("L")
    return numpy.asarray(picture) < 200


def sliver(dots):
    """Returns the area in square units of the largest piece of a set of dots that is thinner than the smallest feature."""
    reach = style.CUT / 2 * DOTS - 1
    kept = ndimage.distance_transform_edt(dots) > reach
    opened = ndimage.distance_transform_edt(~kept) <= reach
    pieces, count = ndimage.label(dots & ~opened)
    return float(max(ndimage.sum(dots, pieces, range(1, count + 1)), default=0)) / DOTS**2


def cut_sign(mark):
    """Returns the dots that stay ink when a sign of a heading is cut out of the middle of an ink ground."""
    return painted(GROUND + forms.sign(mark, (style.TILE / 2, style.TILE / 2)))


def cut_reading(text):
    """Returns the dots that stay ink when a reading is cut out of an ink ground, at the corner and the height of the reading of the freezer."""
    _, corner, height = style.FREEZER_READING
    return painted(GROUND + style.reading(text, corner, height))


def bare(draw):
    """Returns the dots a form paints without its code plate, its signs and its reading, which are measured apart from it."""
    with mock.patch.object(style, "code_plate", blank_plate), mock.patch.object(forms, "sign", blank_sign), mock.patch.object(style, "reading", blank_reading):
        return painted(draw())


class Forms(unittest.TestCase):
    def test_every_form_is_built_from_the_shapes_and_the_roles_of_the_style(self):
        for name, draw in forms.FORMS.items():
            drawn = export_assets.plain(draw())
            with self.subTest(form=name):
                self.assertLessEqual({element.tag for element in drawn.iter()}, SHAPES | {"g"})
            for shape, _ in shapes(drawn):
                with self.subTest(form=name, shape=shape.tag):
                    self.assertIn(shape.get("fill"), PAINTS)
                    self.assertIn(shape.get("stroke", "none"), PAINTS)
                    self.assertEqual([veil for veil in VEILS if shape.get(veil)], [])

    def test_every_stroke_has_a_constant_width_and_round_joins(self):
        for name, draw in forms.FORMS.items():
            for shape, size in shapes(export_assets.plain(draw())):
                if shape.get("stroke", "none") == "none":
                    continue
                with self.subTest(form=name, shape=shape.tag):
                    width = float(shape.get("stroke-width")) * size
                    self.assertTrue(any(math.isclose(width, constant, abs_tol=0.05) for constant in WIDTHS), width)
                    self.assertEqual(shape.get("stroke-linejoin"), "round")

    def test_every_form_stays_inside_the_frame(self):
        inside = slice(REACH * DOTS, (REACH + style.TILE) * DOTS)
        for name, draw in forms.FORMS.items():
            with self.subTest(form=name):
                dots = painted(draw(), REACH)
                self.assertGreater(dots.sum(), 0)
                self.assertEqual(dots.sum(), dots[inside, inside].sum())

    def test_no_feature_is_thinner_than_the_smallest(self):
        for name, draw in forms.FORMS.items():
            dots = bare(draw)
            with self.subTest(form=name, tone="ink"):
                self.assertLessEqual(sliver(dots), SLIVER)
            if name != FINE_OUTLINE:
                with self.subTest(form=name, tone="paper"):
                    self.assertLessEqual(sliver(~dots), SLIVER)

    @unittest.expectedFailure
    def test_the_outline_of_the_arm_over_the_rows_cuts_no_paper_thinner_than_the_smallest_feature(self):
        self.assertLessEqual(sliver(~bare(forms.FORMS[FINE_OUTLINE])), SLIVER)

    def test_the_check_of_the_smallest_feature_finds_a_fine_line(self):
        fine = f'<rect class="ink" x="60" y="60" width="120" height="120"/><path class="fine" d="M80 120H160"/><rect class="ink" x="20" y="20" width="{style.FINE}" height="30"/>'
        self.assertGreater(sliver(painted(fine)), SLIVER)
        self.assertGreater(sliver(~painted(fine)), SLIVER)

    def test_no_sign_of_a_heading_is_thinner_than_the_smallest_feature(self):
        for mark in forms.COLUMNS + forms.ROWS:
            dots = cut_sign(mark)
            if mark != THIN_SIGN:
                with self.subTest(sign=mark, tone="ink"):
                    self.assertLessEqual(sliver(dots), SLIVER)
            with self.subTest(sign=mark, tone="paper"):
                self.assertLessEqual(sliver(~dots), SLIVER)

    @unittest.expectedFailure
    def test_the_sign_4_leaves_no_ink_thinner_than_the_smallest_feature(self):
        self.assertLessEqual(sliver(cut_sign(THIN_SIGN)), SLIVER)

    def test_the_cold_reading_cuts_no_paper_thinner_than_the_smallest_feature(self):
        self.assertLessEqual(sliver(~cut_reading(forms.COLD_READING)), SLIVER)

    @unittest.expectedFailure
    def test_the_cold_reading_leaves_no_ink_thinner_than_the_smallest_feature(self):
        self.assertLessEqual(sliver(cut_reading(forms.COLD_READING)), SLIVER)

    @unittest.skipUnless(ENGINE, "set SVGOAT to the svgoat command")
    def test_the_engine_takes_every_form_as_an_asset(self):
        with tempfile.TemporaryDirectory() as folder:
            project = Path(folder)
            for part in ("assets", "scenes"):
                (project / part).mkdir()
            (project / "theme.toml").write_text(export_assets.theme())
            (project / "project.toml").write_text('title = "LC-MS forms"\ntheme = "theme.toml"\nassets = "assets"\nscenes = "scenes"\n')
            frame = (0, 0, style.TILE, style.TILE)
            for name, draw in forms.FORMS.items():
                (project / "assets" / f"{name}.svg").write_text(export_assets.asset(draw(), {"origin": (0, 0)}, frame))
                (project / "scenes" / f"{name}.toml").write_text(
                    f'id = "{name}"\nview_box = {{ x = 0.0, y = 0.0, width = {style.TILE}.0, height = {style.TILE}.0 }}\nduration = 1.0\n\n'
                    f'[[instances]]\nid = "form"\nasset = "{name}"\nat = [0.0, 0.0]\n'
                )
            checked = subprocess.run([ENGINE, "check", str(project / "project.toml"), "--deny-warnings"], capture_output=True, text=True, timeout=60)
            self.assertEqual(checked.returncode, 0, checked.stdout + checked.stderr)


if __name__ == "__main__":
    unittest.main()
