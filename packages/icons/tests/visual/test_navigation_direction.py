#!/usr/bin/env python3
"""Pure calibration, not browser evidence."""
import importlib.util
from pathlib import Path
import unittest

PATH = Path(__file__).resolve().parents[1] / "render-navigation-direction.py"
SPEC = importlib.util.spec_from_file_location("navigation_direction", PATH)
NAV = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(NAV)


class DirectionTests(unittest.TestCase):
    def test_direction_scope_and_independent_panel_placement(self):
        self.assertEqual(NAV.expected_transform("logical-inline", "ltr", "", ""), (False, False))
        self.assertEqual(NAV.expected_transform("logical-inline", "rtl", "", ""), (True, False))
        for direction in ("ltr", "rtl"):
            self.assertEqual(NAV.expected_transform("fixed", direction, "", ""), (False, False))
            self.assertEqual(NAV.expected_transform("host-panel", direction, "left", "true"), (False, False))
            self.assertEqual(NAV.expected_transform("host-panel", direction, "right", "true"), (True, False))
            self.assertEqual(NAV.expected_transform("host-panel", direction, "left", "false"), (False, True))
            self.assertEqual(NAV.expected_transform("host-panel", direction, "right", "false"), (True, True))
        for value in [("fixed", "rtl", "left", "true"), ("logical-inline", "rtl", "", "false"),
                      ("host-panel", "rtl", "", "true"), ("fixed", "auto", "", "")]:
            with self.assertRaises(ValueError):
                NAV.expected_transform(*value)

    def test_mask_relations_refuse_missing_or_wrong_mirror(self):
        left = bytes([1, 0, 0, 1, 1, 0])
        right = bytes([0, 0, 1, 0, 1, 1])
        self.assertTrue(NAV.compare_masks(left, left, 3, "same"))
        self.assertTrue(NAV.compare_masks(left, right, 3, "mirror"))
        self.assertTrue(NAV.compare_masks(left, right, 3, "different"))
        self.assertFalse(NAV.compare_masks(left, left, 3, "mirror"))
        self.assertFalse(NAV.compare_masks(left, right, 3, "same"))
        self.assertFalse(NAV.compare_masks(left, left, 3, "different"))
        for a,b,width,kind in [(b"",b"",3,"same"), (left,b"",3,"same"),
                               (left,right,4,"mirror"),(left,right,3,"unknown")]:
            with self.assertRaises(ValueError):
                NAV.compare_masks(a,b,width,kind)


    def test_fringe_calibration_retains_exact_failure_and_refuses_strong_or_excess_difference(self):
        # Signal is measured channel distance from actual background.
        # 200 is the fixture's observed foreground/background distance.
        valid = bytes([200, 0, 0, 0, 0, 200, 0, 0])
        weak = bytes([200, 0, 10, 0, 0, 200, 0, 12])
        review = lambda other, relation="same": NAV.review_support(valid, other, 4, relation, 200)
        self.assertTrue(review(valid)["accepted"])
        self.assertTrue(review(weak)["accepted"])
        self.assertFalse(review(weak)["exactMatch"])
        self.assertEqual(review(weak)["supportXorPixels"], 2)
        self.assertEqual(review(weak)["maximumXorSignal"], 12)
        self.assertFalse(review(weak, "different")["accepted"])
        self.assertFalse(review(bytes([0, 0, 0, 0, 0, 200, 0, 0]))["accepted"])
        self.assertFalse(review(bytes([200, 0, 90, 0, 0, 200, 0, 0]))["accepted"])
        self.assertFalse(review(bytes([200, 10, 10, 0, 0, 200, 0, 10]))["accepted"])
        self.assertFalse(review(bytes([200, 13, 0, 0, 0, 200, 0, 0]))["accepted"])
        reflected = bytes([0, 0, 0, 200, 0, 0, 200, 0])
        self.assertTrue(review(reflected, "mirror")["accepted"])
        self.assertFalse(review(valid, "mirror")["accepted"])
        self.assertTrue(review(reflected, "different")["accepted"])
        with self.assertRaises(ValueError):
            NAV.review_support(valid, valid, 4, "same", 0)


if __name__ == "__main__":
    unittest.main()
