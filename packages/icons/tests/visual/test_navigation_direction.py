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


if __name__ == "__main__":
    unittest.main()
