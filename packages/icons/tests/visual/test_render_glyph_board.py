"""Pure calibration controls for the browser screenshot inspection, not render evidence."""
import importlib.util
from pathlib import Path
import unittest

from PIL import Image, ImageDraw

PATH = Path(__file__).parents[1] / "render-glyph-board.py"
SPEC = importlib.util.spec_from_file_location("render_glyph_board", PATH)
MODULE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(MODULE)


class PaintCalibration(unittest.TestCase):
    def test_safe_painted_aperture_and_actual_clipped_edge_contrast(self):
        safe = Image.new("RGB", (240, 240), (255, 255, 255))
        draw = ImageDraw.Draw(safe)
        draw.rectangle((20, 20, 219, 219), fill=(23, 23, 23))
        measurement = MODULE.measure_pixels(safe, (255, 255, 255))
        self.assertEqual(measurement["paintBounds"], [20, 20, 219, 219])
        self.assertTrue(MODULE.inside_aperture(measurement, 240))
        clipped = safe.copy()
        ImageDraw.Draw(clipped).rectangle((0, 50, 9, 70), fill=(23, 23, 23))
        measurement = MODULE.measure_pixels(clipped, (255, 255, 255))
        self.assertEqual(measurement["paintBounds"][0], 0)
        self.assertFalse(MODULE.inside_aperture(measurement, 240))

    def test_distinct_pixel_support_not_background_and_no_empty_pass(self):
        one = Image.new("RGB", (16, 16), (17, 17, 17))
        two = one.copy()
        ImageDraw.Draw(one).point((3, 6), fill=(245, 245, 245))
        ImageDraw.Draw(two).point((12, 6), fill=(245, 245, 245))
        a = MODULE.measure_pixels(one, (17, 17, 17))
        b = MODULE.measure_pixels(two, (17, 17, 17))
        self.assertEqual(a["paintedPixels"], 1)
        self.assertNotEqual(a["maskSha256"], b["maskSha256"])
        with self.assertRaisesRegex(ValueError, "empty-painted-support"):
            MODULE.measure_pixels(Image.new("RGB", (16, 16), (17, 17, 17)), (17, 17, 17))


if __name__ == "__main__":
    unittest.main()
