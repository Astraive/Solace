"""Independent expected-only calibration for the finite QA-025 bridge frames."""
import hashlib
import importlib.util
import json
from pathlib import Path
import sys
import unittest

sys.dont_write_bytecode = True
HERE = Path(__file__).resolve().parent
SPEC = importlib.util.spec_from_file_location("property_browser_frames", HERE / "property-browser-frames.py")
FRAMES = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(FRAMES)

def pin(raw):
    return {"bytes": len(raw), "sha256": hashlib.sha256(raw).hexdigest(), "hex": raw.hex()}


class PropertyFrames(unittest.TestCase):
    def test_exact_independent_expected_49_frames(self):
        bank = json.loads((HERE / "property-browser-oracle-v1.json").read_text())
        self.assertEqual(bank["status"], "Not run")
        observed = 0
        for row in bank["cases"]:
            actual = FRAMES.frames_for(row["seed"])
            self.assertEqual(list(actual), list(row["frames"]))
            for stage, raw in actual.items():
                self.assertEqual(pin(raw), row["frames"][stage], (row["seed"], stage))
                observed += 1
        actual = FRAMES.frames_for(1, reduced=True)
        self.assertEqual(list(actual), ["append-mark"])
        self.assertEqual(pin(actual["append-mark"]), bank["reducedSeed1"]["frame"])
        self.assertEqual(observed + 1, 49)

    def test_reject_unregistered_seed_and_minimized_shape(self):
        for seed in (0, 3, -1, 0x100000000, True):
            with self.assertRaisesRegex(ValueError, "unregistered-property-seed"):
                FRAMES.frames_for(seed)
        with self.assertRaisesRegex(ValueError, "unregistered-reduced-seed"):
            FRAMES.frames_for(2, reduced=True)


if __name__ == "__main__":
    unittest.main()
