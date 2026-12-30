"""Static fixture/source binding and Inconclusive controls, not timed evidence."""
import hashlib
import importlib.util
from pathlib import Path
import tempfile
import unittest

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("boundary_runner", HERE / "run-boundary-cost-browser.py")
B = importlib.util.module_from_spec(spec)
spec.loader.exec_module(B)


class ClaimedInputs(unittest.TestCase):
    def test_current_tree_and_all_lock_identities(self):
        state = {"sourceRevision": "a" * 40, "sourceTree": "b" * 40, "cargoLockSha256": "c" * 64,
                 "bunLockSha256": "d" * 64, "rustToolchainConfigSha256": "e" * 64}
        B.bind_source({"buildInputs": state}, state)
        for key in state:
            altered = dict(state); altered[key] = "f" * len(altered[key])
            with self.assertRaisesRegex(ValueError, "artifact-source-binding"):
                B.bind_source({"buildInputs": altered}, state)

    def test_exact_fixture_extent_digest_and_path(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            name = "portable-rich-1000.json"
            raw = b"original synthetic calibration"
            pin = {"file": name, "bytes": len(raw), "sha256": hashlib.sha256(raw).hexdigest()}
            (root / name).write_bytes(raw)
            self.assertEqual(B.fixture_file(root, name, pin, 1024), raw)
            with self.assertRaisesRegex(ValueError, "fixture-path"):
                B.fixture_file(root, name, {**pin, "file": "../foreign"}, 1024)
            (root / name).write_bytes(raw[:-1] + b"x")
            with self.assertRaisesRegex(ValueError, "fixture-digest"):
                B.fixture_file(root, name, pin, 1024)

    def test_probe_or_fixture_failure_never_pass(self):
        self.assertEqual(B.final_status({"status":"Pass"}, True, True), "Pass")
        for observed,local,stable in [({"status":"Inconclusive"}, True, True),
                                      ({"status":"Pass"}, False, True),
                                      ({"status":"Pass"}, True, False),
                                      (None, True, True)]:
            self.assertEqual(B.final_status(observed, local, stable), "Inconclusive")


if __name__ == "__main__":
    unittest.main()
