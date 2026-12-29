"""Independent receipt-shape and fail-closed controls, not target qualification."""
from __future__ import annotations
import hashlib
import importlib.util
import json
import tempfile
import unittest
from pathlib import Path

CANDIDATE = Path(__file__).resolve().parents[2] / "scripts/run-scoped-preflight.py"
SPEC = importlib.util.spec_from_file_location("scoped_preflight", CANDIDATE)
P = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(P)


def digest(raw):
    return hashlib.sha256(raw).hexdigest()


def save(path, value):
    path.parent.mkdir(parents=True, exist_ok=True)
    raw = value if isinstance(value, bytes) else json.dumps(value).encode()
    path.write_bytes(raw)
    return raw


class ReceiptControls(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.out = Path(self.tmp.name)
        self.build = self.out / "browser-build"
        self.build.mkdir()
        self.before = {
            "sourceRevision": "1" * 40, "sourceTree": "2" * 40,
            "cargoLockSha256": "3" * 64, "bunLockSha256": "4" * 64,
            "rustToolchainConfigSha256": "5" * 64,
        }
        # Synthetic helper fixture deliberately has no actual built module or
        # approved artifact provenance. Only receipt consistency is tested.
        self.plan = {"artifactPaths": {
            "wasm-module": "generated/example_bg.wasm",
            "generated-glue": "generated/example.js",
            "generated-js-types": "generated/example.d.ts",
            "generated-wasm-types": "generated/example_bg.wasm.d.ts",
            "js-wrapper": "solace-bootstrap.mjs",
            "js-wrapper-types": "solace-bootstrap.d.mts",
        }, "staticManifest": {"limits": {"initializationAggregateBinaryBytes": 65536}}}
        self.rows = []
        for kind, path in self.plan["artifactPaths"].items():
            raw = b"\x00asm\x01\x00\x00\x00" if kind == "wasm-module" else f"synthetic {kind}".encode()
            self.artifact(kind, "dist/" + path, raw)
        dist_rows = [{**row, "path": row["path"].removeprefix("dist/")} for row in self.rows]
        self.pair = "6" * 64
        self.artifact("artifact-manifest", "dist/artifact-manifest.json",
                      {"buildInputs": self.before, "buildPairId": self.pair, "artifacts": dist_rows})
        self.artifact("raw-rust-wasm", "producer/raw-solace-wasm.wasm", b"\x00asm\x01\x00\x00\x00")
        approved = save(self.build / "approved-build-candidate.json", {"synthetic": True})
        steps = []
        for name in ("cargo-build.log", "wasm-bindgen.log"):
            raw = save(self.build / name, b"synthetic log")
            steps.append({"command": ["synthetic"], "exitCode": 0, "log": name, "logSha256": digest(raw)})
        self.receipt = {
            **self.before, "schema": "solace.browser-build-receipt.v1", "mode": "browser-artifact-build",
            "status": "Pass", "targetTriple": "wasm32-unknown-unknown", "browserRuntimeStatus": "Not run",
            "buildTools": {"bun": "1.5.0", "rustc": "1.101.0", "cargo": "1.101.0", "wasmBindgenCli": "0.2.131"},
            "artifacts": self.rows, "buildPairId": self.pair,
            "manifestSha256": self.rows[-2]["sha256"], "expectedRecordSha256": digest(approved), "steps": steps,
        }

    def artifact(self, kind, path, data):
        raw = save(self.build / path, data)
        self.rows.append({"kind": kind, "path": path, "sizeBytes": len(raw), "sha256": digest(raw)})

    def verify(self):
        save(self.build / "browser-build-receipt.json", self.receipt)
        return P.verify_product_receipt(self.build, self.before, self.plan)

    def test_projection_is_relative_to_parent_and_preserves_original(self):
        result = self.verify()
        self.assertEqual(result["sourceRevision"], self.before["sourceRevision"])
        self.assertEqual(result["sourceTree"], self.before["sourceTree"])
        self.assertEqual(result["browserRuntimeStatus"], "Not run")
        self.assertEqual(len(result["artifacts"]), 8)
        self.assertEqual({row["kind"] for row in result["artifacts"]}, {row["kind"] for row in self.rows})
        for row in result["artifacts"]:
            self.assertEqual(P.hfile(self.out / row["path"]), row["sha256"])
        self.assertEqual(P.hfile(self.out / result["producerReceiptPath"]), result["producerReceiptSha256"])
        self.assertEqual(result["steps"][0]["log"], "browser-build/cargo-build.log")

    def test_source_tree_lock_and_runtime_mismatch(self):
        for key, replacement in (("sourceRevision", "0" * 40), ("sourceTree", "0" * 40),
                                 ("cargoLockSha256", "0" * 64), ("bunLockSha256", "0" * 64),
                                 ("browserRuntimeStatus", "Pass")):
            with self.subTest(key=key):
                old = self.receipt[key]
                self.receipt[key] = replacement
                with self.assertRaisesRegex(RuntimeError, "browser-receipt-identity"):
                    self.verify()
                self.receipt[key] = old

    def test_omitted_and_duplicate_role(self):
        old = self.rows.pop()
        with self.assertRaisesRegex(RuntimeError, "browser-artifact-inventory"):
            self.verify()
        self.rows.append(self.rows[0])
        with self.assertRaisesRegex(RuntimeError, "browser-artifact-inventory"):
            self.verify()
        self.rows[-1] = old

    def test_tampered_distribution_bytes(self):
        save(self.build / self.rows[0]["path"], b"spoof")
        with self.assertRaisesRegex(RuntimeError, "browser-artifact-identity"):
            self.verify()

    def test_tampered_original_step_log(self):
        save(self.build / "cargo-build.log", b"spoof")
        with self.assertRaisesRegex(RuntimeError, "browser-producer-step-identity"):
            self.verify()

    def test_wrong_expected_record(self):
        save(self.build / "approved-build-candidate.json", b"spoof")
        with self.assertRaisesRegex(RuntimeError, "browser-expected-record-identity"):
            self.verify()

    def test_relative_path_and_symlink(self):
        path = self.rows[0]["path"]
        self.rows[0]["path"] = "../outside.wasm"
        with self.assertRaisesRegex(RuntimeError, "browser-artifact-inventory"):
            self.verify()
        self.rows[0]["path"] = path
        actual = self.build / path
        renamed = actual.with_name("other.wasm")
        actual.rename(renamed)
        actual.symlink_to(renamed)
        with self.assertRaisesRegex(RuntimeError, "artifact-symlink"):
            self.verify()

    def test_native_parser_requires_actual_test_executable(self):
        target = self.out / "target"
        target.mkdir()
        lib = target / "foo.rlib"
        lib.write_bytes(b"fixture lib")
        proof = {"reason": "compiler-artifact", "filenames": [str(lib)], "profile": {"test": False}, "executable": None}
        log = self.out / "native.log"
        save(log, (json.dumps(proof) + "\n").encode())
        with self.assertRaisesRegex(RuntimeError, "native-artifacts-unavailable"):
            P.target_artifacts(self.out, target, {"log": log.name}, "debug")
        exe = target / "tests"
        exe.write_bytes(b"fixture executable")
        proof = {"reason": "compiler-artifact", "filenames": [str(lib), str(exe)],
                 "profile": {"test": True}, "executable": str(exe)}
        save(log, (json.dumps(proof) + "\n").encode())
        result = P.target_artifacts(self.out, target, {"log": log.name}, "debug")
        self.assertEqual(len(result), 2)
        self.assertEqual(sum("test-executable" in row["kinds"] for row in result), 1)
        outside = self.out / "outside"
        outside.write_bytes(b"outside")
        proof["executable"] = str(outside)
        save(log, (json.dumps(proof) + "\n").encode())
        with self.assertRaisesRegex(RuntimeError, "artifact-outside-target"):
            P.target_artifacts(self.out, target, {"log": log.name}, "debug")

    def test_cache_link_is_rebased_and_external_link_refused(self):
        source = self.out / "source-cache"
        source.mkdir()
        package = source / "package"
        package.mkdir()
        (package / "file").write_bytes(b"cache fixture")
        (source / "link").symlink_to(package)
        destination = self.out / "copied-cache"
        observed = P.copy_bun_cache(source, destination)
        self.assertEqual((destination / "link").resolve(), destination / "package")
        self.assertEqual((destination / "link/file").read_bytes(), b"cache fixture")
        self.assertEqual(observed["entries"], 2)
        self.assertEqual(len(observed["observedInputTreeSha256"]), 64)
        outside = self.out / "outside-cache-file"
        outside.write_bytes(b"fixture")
        (source / "external").symlink_to(outside)
        with self.assertRaisesRegex(RuntimeError, "bun-cache-external-link"):
            P.copy_bun_cache(source, self.out / "must-not-copy")

    def test_native_test_counts_are_observed_not_inferred(self):
        log = self.out / "fixture-tests.log"
        log.write_text("test result: ok. 3 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0s\n"
                       "test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0s\n")
        self.assertEqual(P.actual_test_observations(log), {"suites":2,"passed":5,"failed":0,"ignored":1})
        log.write_text("test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0s\n")
        with self.assertRaisesRegex(RuntimeError, "native-test-observations-unavailable"):
            P.actual_test_observations(log)

    def test_native_profile_plan_preserves_default_both_and_real_release_scope(self):
        commands, outcomes = P.native_test_plan("/pinned/cargo", "both")
        self.assertEqual([key for key, _ in commands], ["native-debug", "native-release"])
        self.assertEqual(outcomes, {"debug":{"status":"Not run","reason":"not-started"},
                                    "release":{"status":"Not run","reason":"not-started"}})
        for label, argv in commands:
            self.assertEqual(argv[:3], ["/pinned/cargo","test","--workspace"])
            self.assertIn("--locked",argv)
            self.assertIn("--offline",argv)
            self.assertEqual("--release" in argv,label=="native-release")
        commands, outcomes = P.native_test_plan("/pinned/cargo", "release")
        self.assertEqual([key for key,_ in commands], ["native-release"])
        self.assertIn("--release",commands[0][1])
        self.assertEqual(outcomes["debug"], {"status":"Not run","reason":"not-selected"})
        self.assertEqual(outcomes["release"], {"status":"Not run","reason":"not-started"})
        commands, outcomes = P.native_test_plan("/pinned/cargo", "debug")
        self.assertEqual([key for key,_ in commands], ["native-debug"])
        self.assertNotIn("--release",commands[0][1])
        self.assertEqual(outcomes["release"], {"status":"Not run","reason":"not-selected"})
        with self.assertRaisesRegex(RuntimeError,"native-profile-selection"):
            P.native_test_plan("/pinned/cargo", "pretend")

    def test_source_preservation_demotes_profile_even_on_outer_failure(self):
        row={"id":"native","status":"Fail","reason":"later-metadata-failed",
             "artifacts":[{"path":"synthetic-observation"}],
             "testProfiles":{"debug":{"status":"Not run","reason":"not-selected"},
                             "release":{"status":"Pass","testObservations":{"passed":3}}}}
        P.invalidate_native_attribution(row)
        self.assertEqual(row["status"],"Fail")
        self.assertEqual(row["reason"],"later-metadata-failed")
        self.assertEqual(row["artifacts"],[])
        self.assertEqual(row["testProfiles"]["debug"],{"status":"Not run","reason":"not-selected"})
        self.assertEqual(row["testProfiles"]["release"],{"status":"Fail","reason":"source-preservation",
                         "observedStatus":"Pass","testObservations":{"passed":3}})
        other={"id":"browser","status":"Pass","artifacts":[{"path":"fixture"}]}
        P.invalidate_native_attribution(other)
        self.assertEqual(other,{"id":"browser","status":"Pass","artifacts":[{"path":"fixture"}]})

    def test_environment_overrides_names_only(self):
        names = P.ambient_names({"PATH": "normal", "RUSTC": "bad", "CARGO_TARGET_DIR": "bad",
                                  "CC": "bad", "LD_PRELOAD": "bad", "SOLACE_BOOTSTRAP_SOURCE_REVISION": "bad",
                                  "GIT_CONFIG_COUNT": "bad", "BUN_INSTALL_CACHE_DIR": "bad", "PYTHONPATH": "bad"})
        self.assertEqual(names, sorted(["RUSTC", "CARGO_TARGET_DIR", "CC", "LD_PRELOAD",
            "SOLACE_BOOTSTRAP_SOURCE_REVISION", "GIT_CONFIG_COUNT", "BUN_INSTALL_CACHE_DIR", "PYTHONPATH"]))


if __name__ == "__main__":
    unittest.main()
