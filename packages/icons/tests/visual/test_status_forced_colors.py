"""Pure review-guard calibration; actual host semantic observations are separate."""
import importlib.util
from pathlib import Path
import unittest

SPEC = importlib.util.spec_from_file_location("status_forced_colors", Path(__file__).parents[1] / "run-status-forced-colors.py")
MODULE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(MODULE)


class StatusHostReview(unittest.TestCase):
    def test_reject_missing_meaningful_name(self):
        self.assertEqual(MODULE.review_meaningful_host(1, 0, True, False), "Pass")
        self.assertEqual(MODULE.review_meaningful_host(0, 1, True, False), "missing-meaningful-host-name")

    def test_svg_ua_preserves_system_parent_color_without_disabling_adjustment(self):
        self.assertTrue(MODULE.adjustment_preserves_system("preserve-parent-color", "auto"))
        self.assertTrue(MODULE.adjustment_preserves_system("auto", "auto"))
        self.assertFalse(MODULE.adjustment_preserves_system("none", "auto"))
        self.assertFalse(MODULE.adjustment_preserves_system("preserve-parent-color", "none"))

    def test_reject_invalid_or_focusable_decoration(self):
        self.assertEqual(MODULE.review_meaningful_host(1, 0, False, False), "invalid-decoration-semantics")
        self.assertEqual(MODULE.review_meaningful_host(1, 0, True, True), "invalid-decoration-semantics")
        self.assertEqual(MODULE.review_meaningful_host(1, 1, True, False), "invalid-host-observation")
        self.assertEqual(MODULE.review_meaningful_host(0, 0, True, False), "invalid-host-observation")


if __name__ == "__main__":
    unittest.main()
