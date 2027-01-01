"""Independent static sealed profile/admission checks; no emitted artifact or browser."""
import hashlib
import importlib.util
from pathlib import Path
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[3]
SPEC = importlib.util.spec_from_file_location("artifact_verifier", ROOT / "scripts/verify-wasm-bootstrap-artifacts.py")
V = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(V)
SCOPE = "wasm010-sealed-parity-fixture-v1"


def manifest(plan, payloads):
    static = plan["staticManifest"]
    inputs = {
        **plan["expectedToolIdentity"],
        "sourceRevision": "a" * 40, "sourceTree": "b" * 40,
        "cargoLockSha256": "c" * 64, "bunLockSha256": "d" * 64,
        "rustToolchainConfigSha256": "e" * 64,
        "cargoFlags": plan["cargoFlags"], "generatorMode": "web",
        "generatorFlags": plan["generatorFlags"], "bootstrapScope": static["scope"],
        "abiRevision": static["abiRevision"], "wireKind": static["wireKind"],
        "wireRevision": static["wireRevision"], "actualFamilies": static["actualFamilies"],
    }
    return {**static, "buildInputs": inputs, "buildPairId": hashlib.sha256(V.canonical(inputs)).hexdigest(),
            "artifacts": [{"kind": k, "path": path, "sizeBytes": len(payloads[path]),
                           "sha256": hashlib.sha256(payloads[path]).hexdigest()}
                          for k, path in plan["artifactPaths"].items()]}


class SealedProfile(unittest.TestCase):
    def test_fixture_opt_in_cannot_select_product(self):
        self.assertEqual(len(V.SCOPES), 5)
        self.assertEqual(len(V.ALL_SCOPES), 6)
        for scope in V.SCOPES:
            self.assertNotIn("--features", V.plan_for_scope(scope)["cargoFlags"])
        history = V.plan_for_scope(V.HISTORY_SCOPE)
        self.assertEqual(history["cargoFlags"], V.PLAN["cargoFlags"] + ["--features", "ordinary-history-replay"])
        for scope in V.ALL_SCOPES:
            self.assertNotIn("parity-verification", V.plan_for_scope(scope)["cargoFlags"])
        with self.assertRaisesRegex(V.Refusal, "unsupported-bootstrap-family"):
            V.plan_for_scope(SCOPE)
        plan = V.parity_fixture_plan()
        self.assertEqual(plan["staticManifest"]["scope"], SCOPE)
        self.assertEqual(plan["staticManifest"]["abiRevision"], 1)
        self.assertEqual(plan["staticManifest"]["actualFamilies"], ["run-sealed-synthetic-parity-v1"])
        self.assertEqual(plan["staticManifest"]["limits"]["sealedObservationBytes"], 1048576)
        self.assertEqual(plan["cargoFlags"], V.PLAN["cargoFlags"] + ["--features", "parity-verification"])
        self.assertEqual(V.approved_schema(plan), "solace.wasm-parity-fixture-approved-build.v1")

    def test_profiles_cannot_cross_admit(self):
        parity = V.parity_fixture_plan()
        payloads = {path: b"synthetic" for path in parity["artifactPaths"].values()}
        m = manifest(parity, payloads)
        V.validate_manifest(m, parity)
        for profile in V.ALL_SCOPES:
            prod = V.plan_for_scope(profile)
            other = manifest(prod, payloads)
            with self.assertRaisesRegex(V.Refusal, "manifest-scope-or-version"):
                V.validate_manifest(m, prod)
            with self.assertRaisesRegex(V.Refusal, "manifest-scope-or-version"):
                V.validate_manifest(other, parity)

    def test_feature_flags_exact_even_if_pair_recomputed(self):
        plan = V.parity_fixture_plan()
        payloads = {path: b"synthetic" for path in plan["artifactPaths"].values()}
        for flags in (V.PLAN["cargoFlags"], plan["cargoFlags"] + ["--all-features"]):
            mutated = manifest(plan, payloads)
            mutated["buildInputs"]["cargoFlags"] = flags
            mutated["buildPairId"] = hashlib.sha256(V.canonical(mutated["buildInputs"])).hexdigest()
            with self.assertRaisesRegex(V.Refusal, "cargo-flags"):
                V.validate_manifest(mutated, plan)

    def test_same_strict_artifact_paths_and_independent_approval(self):
        plan = V.parity_fixture_plan()
        payloads = {path: b"static-only" for path in plan["artifactPaths"].values()}
        payloads[plan["artifactPaths"]["wasm-module"]] = b"\x00asm\x01\x00\x00\x00"
        m = manifest(plan, payloads)
        raw = V.canonical(m)
        approved = {"schema": V.approved_schema(plan), "manifestSha256": hashlib.sha256(raw).hexdigest(),
                    "manifestSizeBytes": len(raw), "manifest": m}
        with tempfile.TemporaryDirectory() as temp:
            parent = Path(temp)
            root = parent / "dist"
            root.mkdir()
            for path, content in payloads.items():
                file = root / path
                file.parent.mkdir(parents=True, exist_ok=True)
                file.write_bytes(content)
            (root / "artifact-manifest.json").write_bytes(raw)
            record = parent / "approved.json"
            record.write_bytes(V.canonical(approved))
            verified = V.verify(root, record, plan)
            self.assertEqual(verified["status"], "Pass")
            self.assertEqual(verified["browserRuntimeStatus"], "Not run")
            with self.assertRaisesRegex(V.Refusal, "expected-record-shape"):
                V.verify(root, record, V.plan_for_scope(V.SCOPES[4]))
            extra = root / "unexpected"
            extra.write_bytes(b"x")
            with self.assertRaisesRegex(V.Refusal, "undisclosed-artifact"):
                V.verify(root, record, plan)
            extra.unlink()
            changed = root / plan["artifactPaths"]["generated-glue"]
            changed.write_bytes(b"static-xxxx")
            with self.assertRaisesRegex(V.Refusal, "artifact-integrity-mismatch"):
                V.verify(root, record, plan)


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("optimized-python-refused")
    unittest.main()
