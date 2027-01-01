"""Static explicit measurement profile and exact host-wrapper derivation checks."""
import copy
import hashlib
import importlib.util
from pathlib import Path
import unittest

ROOT = Path(__file__).resolve().parents[3]


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


V = load("artifact_verifier", ROOT / "scripts/verify-wasm-bootstrap-artifacts.py")
SCOPE = "wasm011-boundary-cost-fixture-v1"


class BoundaryArtifact(unittest.TestCase):
    def test_distinct_fixed_opt_in_profile(self):
        self.assertEqual(len(V.SCOPES), 5)
        self.assertEqual(len(V.ALL_SCOPES), 6)
        self.assertNotIn("boundary-cost-verification", V.plan_for_scope(V.HISTORY_SCOPE)["cargoFlags"])
        with self.assertRaisesRegex(V.Refusal, "unsupported-bootstrap-family"):
            V.plan_for_scope(SCOPE)
        ordinary = V.plan_for_scope(V.SCOPES[4])
        plan = V.boundary_cost_fixture_plan()
        self.assertEqual(plan["staticManifest"]["scope"], SCOPE)
        self.assertEqual(plan["staticManifest"]["abiRevision"], 1)
        self.assertEqual(plan["staticManifest"]["wireKind"], "wasm011-boundary-cost-observation-v1")
        self.assertEqual(plan["staticManifest"]["actualFamilies"], ordinary["staticManifest"]["actualFamilies"] + ["measure-boundary-cost-v1"])
        self.assertEqual(plan["cargoFlags"], ordinary["cargoFlags"] + ["--features", "boundary-cost-verification"])
        self.assertEqual(V.approved_schema(plan), "solace.wasm-boundary-cost-fixture-approved-build.v1")
        self.assertEqual(len(V.parity_fixture_plan()["staticManifest"]["actualFamilies"]), 1)

    def test_exact_profile_flags_and_cross_scope_refusal(self):
        plan = V.boundary_cost_fixture_plan()
        ordinary = V.plan_for_scope(V.SCOPES[4])
        def manifest(p):
            static = p["staticManifest"]
            inputs = {**p["expectedToolIdentity"], "sourceRevision": "a"*40, "sourceTree": "b"*40,
                      "cargoLockSha256": "c"*64, "bunLockSha256": "d"*64, "rustToolchainConfigSha256": "e"*64,
                      "cargoFlags": p["cargoFlags"], "generatorMode": "web", "generatorFlags": p["generatorFlags"],
                      "bootstrapScope": static["scope"], "abiRevision": static["abiRevision"], "wireKind": static["wireKind"],
                      "wireRevision": static["wireRevision"], "actualFamilies": static["actualFamilies"]}
            return {**static, "buildInputs": inputs, "buildPairId": hashlib.sha256(V.canonical(inputs)).hexdigest(),
                    "artifacts": [{"kind": k, "path": path, "sizeBytes": 1, "sha256": "f"*64} for k,path in p["artifactPaths"].items()]}
        good = manifest(plan)
        V.validate_manifest(good, plan)
        for p in [ordinary, V.parity_fixture_plan(), V.plan_for_scope(V.HISTORY_SCOPE)]:
            with self.assertRaisesRegex(V.Refusal, "manifest-scope-or-version"):
                V.validate_manifest(good, p)
            with self.assertRaisesRegex(V.Refusal, "manifest-scope-or-version"):
                V.validate_manifest(manifest(p), plan)
        for flags in (ordinary["cargoFlags"], plan["cargoFlags"] + ["--all-features"]):
            altered = copy.deepcopy(good)
            altered["buildInputs"]["cargoFlags"] = flags
            altered["buildPairId"] = hashlib.sha256(V.canonical(altered["buildInputs"])).hexdigest()
            with self.assertRaisesRegex(V.Refusal, "cargo-flags"):
                V.validate_manifest(altered, plan)

    def test_controlled_derivation_keeps_exact_binding_and_ordinary_source(self):
        D = load("derive", ROOT / "scripts/derive-wasm-boundary-cost-wrapper.py")
        original = (ROOT / "crates/solace-wasm/browser/bootstrap.mjs").read_bytes()
        types = (ROOT / "crates/solace-wasm/browser/exchange.d.mts").read_bytes()
        plan = V.boundary_cost_fixture_plan()
        derived, declaration = D.derive(original, types, plan, "a"*64, "b"*40)
        original_text = original.decode()
        binding = original_text[original_text.index("function makeHandleBinding(registry){"):
                                original_text.index("/** Intentional bootstrap boundary")]
        self.assertIn(binding, derived.decode())
        self.assertNotIn(b"initializeBoundaryCostFixture", original)
        self.assertNotIn(b"solace_boundary_cost_measurements_v1", original)
        self.assertIn(b"export async function initializeBoundaryCostFixture", derived)
        self.assertIn(b"solace_boundary_cost_registry()", derived)
        self.assertIn(b"drainMeasurements", declaration)
        self.assertNotIn(b"__SOLACE_BUILD_PAIR__", derived)
        self.assertNotIn(b"__SOLACE_SOURCE_REVISION__", derived)
        for changed, d in [(original+b"\n", types), (original.replace(b"registry.close(key)", b"registry.teardown()"), types),
                           (original, types+b"\n")]:
            with self.assertRaisesRegex(RuntimeError, "boundary-wrapper-source-identity"):
                D.derive(changed, d, plan, "a"*64, "b"*40)


if __name__ == "__main__":
    unittest.main()
