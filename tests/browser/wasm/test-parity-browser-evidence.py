"""Static comparison/admission calibrations, not product observations."""
import importlib.util
from pathlib import Path
import unittest

HERE = Path(__file__).resolve().parent
SPEC = importlib.util.spec_from_file_location("parity_browser", HERE / "run-parity-browser.py")
B = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(B)


class Evidence(unittest.TestCase):
    def test_exact_source_tree_and_locks_bound_before_runtime(self):
        source = {"sourceRevision": "a" * 40, "sourceTree": "b" * 40,
                  "cargoLockSha256": "c" * 64, "bunLockSha256": "d" * 64,
                  "rustToolchainConfigSha256": "e" * 64}
        B.verify_source_binding({"buildInputs": source}, source)
        for key in source:
            mutated = {"buildInputs": {**source, key: "f" * len(source[key])}}
            with self.assertRaisesRegex(ValueError, "artifact-source-binding"):
                B.verify_source_binding(mutated, source)

    def test_exact_common_state_and_missing_field_refuse(self):
        # Calibration only; actual binary frames are supplied by real
        # emitted product/fixture runs, never manufactured by the runner.
        observed = {"snapshotHex": "11", "portableHex": "22", "revision": "0", "sameLineage": True,
                    "projectionBytes": 1}
        B.compare_state("sample", observed, {**observed, "history": {"fixture-only": True}})
        for field in observed:
            changed = dict(observed)
            changed[field] = None
            with self.assertRaisesRegex(ValueError, "common-sample-" + field):
                B.compare_state("sample", changed, observed)
        missing = dict(observed); del missing["revision"]
        with self.assertRaisesRegex(ValueError, "common-sample-revision"):
            B.compare_state("sample", missing, observed)

    def test_actual_finite_rejection_shape_and_optional_index(self):
        raw = "dispatch-rejected|core|invalid-target|duplicate-block-id|core-validation-v1|1||"
        normalized = {"code": "dispatch-rejected", "phase": "core", "class": "invalid-target",
                      "reason": "duplicate-block-id", "profile": "core-validation-v1", "operationIndex": 1}
        self.assertEqual(B.diagnostic_from_frame(raw), normalized)
        self.assertEqual(B.diagnostic_from_frame("dispatch-rejected|core|stale-revision|base-revision-mismatch|core-validation-v1|||"),
                         {"code": "dispatch-rejected", "phase": "core", "class": "stale-revision",
                          "reason": "base-revision-mismatch", "profile": "core-validation-v1"})
        for malformed in (raw + "|x", raw.replace("|1||", "|-1||"), raw.replace("|1||", "|01||"),
                          raw.replace("duplicate-block-id", "arbitrary-text"),
                          "dispatch-rejected|core|invalid-target|duplicate-block-id|core-validation-v1|1|batch-operations|1024"):
            with self.assertRaisesRegex(ValueError, "common-native-diagnostic"):
                B.diagnostic_from_frame(malformed)


if __name__ == "__main__":
    unittest.main()
