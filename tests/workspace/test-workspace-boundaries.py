#!/usr/bin/env python3
"""Verify the actual manifest-graph checker and its isolated negative controls."""
import hashlib
import json
import re
from pathlib import Path
import runpy
import subprocess
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]
SCRIPT = ROOT / "scripts/check-workspace-boundaries.py"
FIXTURE = ROOT / "tests/workspace/boundary-fixtures.json"


def run_checker(*args):
    return subprocess.run(
        [sys.executable, str(SCRIPT), *args], cwd=ROOT,
        text=True, capture_output=True, timeout=90,
    )


class BoundaryTests(unittest.TestCase):
    def test_current_graph_reports_real_members_and_omissions(self):
        result = run_checker()
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        value = json.loads(result.stdout)
        actual = subprocess.run(
            ["cargo", "metadata", "--no-deps", "--format-version", "1", "--locked", "--offline"],
            cwd=ROOT, text=True, capture_output=True, timeout=60,
        )
        self.assertEqual(actual.returncode, 0, actual.stdout + actual.stderr)
        metadata = json.loads(actual.stdout)
        expected = {
            Path(p["manifest_path"]).parent.relative_to(ROOT).as_posix()
            for p in metadata["packages"] if p["id"] in metadata["workspace_members"]
        }
        for folder in ("packages", "apps"):
            expected.update(p.parent.relative_to(ROOT).as_posix()
                            for p in (ROOT / folder).glob("*/package.json"))
        policy = (ROOT / "docs/architecture/decisions/workspace-boundaries.md").read_text()
        planned = set(re.findall(r"^\| `((?:crates|packages|apps)/[^`]+)` \|", policy, re.M))
        self.assertEqual(set(value["presentMembers"]), expected)
        self.assertEqual(set(value["plannedOmissions"]), planned - expected)
        self.assertFalse(set(value["presentMembers"]) & set(value["plannedOmissions"]))
        self.assertIn("crates/solace-core", expected)
        self.assertEqual(value["violations"], [])
        for name, expected_digest in value["manifestSha256"].items():
            self.assertEqual(hashlib.sha256((ROOT / name).read_bytes()).hexdigest(), expected_digest)
        for name in ("Cargo.toml", "package.json", "crates/solace-core/Cargo.toml"):
            self.assertIn(name, value["manifestSha256"])

    def test_all_reference_cases_are_independently_replayed(self):
        api = runpy.run_path(str(SCRIPT))
        fixture = json.loads(FIXTURE.read_text())
        for scenario in fixture["cases"]:
            with self.subTest(scenario=scenario["id"]):
                expected = scenario["expectedViolations"]
                actual = api["check_graph"](scenario["members"], scenario["edges"])
                self.assertEqual(
                    sorted((v["code"], v["source"], v["target"]) for v in actual),
                    sorted((v["code"], v["source"], v["target"]) for v in expected),
                )

    def test_cli_reports_and_rejects_representative_invalid_fixtures(self):
        for case, code, source, target in [
            ("independent-browser-host", None, None, None),
            ("core-to-server", "forbidden-edge", "crates/solace-core", "crates/solace-server"),
            ("sdk-to-workspace", "forbidden-edge", "packages/sdk", "apps/web"),
            ("runtime-test-kit", "production-test-kit", "packages/sdk", "packages/test-kit"),
        ]:
            with self.subTest(case=case):
                result = run_checker("--fixture", case)
                self.assertEqual(result.returncode, 1 if code else 0, result.stdout + result.stderr)
                value = json.loads(result.stdout)
                if code:
                    self.assertIn((code, source, target),
                                  {(v["code"], v["source"], v["target"]) for v in value["violations"]})
                else:
                    self.assertEqual(value["violations"], [])

    def test_policy_marker_drift_requires_rule_review(self):
        api = runpy.run_path(str(SCRIPT))
        path = "docs/architecture/decisions/workspace-boundaries.md"
        source = (ROOT / path).read_text()
        self.assertEqual(api["policy_errors"](ROOT), [])
        for original, changed in [
            (" (optional) |", " |"),
            (" (browser binding artifact) |", " |"),
        ]:
            with self.subTest(marker=original), tempfile.TemporaryDirectory() as temp:
                root = Path(temp)
                destination = root / path
                destination.parent.mkdir(parents=True)
                revised = source.replace(original, changed, 1)
                self.assertNotEqual(revised, source)
                destination.write_text(revised)
                self.assertIn("policy-drift", {v["code"] for v in api["policy_errors"](root)})

    def test_ts_manifest_alias_and_dependency_groups(self):
        api = runpy.run_path(str(SCRIPT))
        with tempfile.TemporaryDirectory(prefix="solace-ts-boundary-") as temp:
            root = Path(temp)
            def write(member, doc):
                path = root / member / "package.json"
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text(json.dumps(doc))
            write(".", {"name": "fixture-root", "private": True,
                        "workspaces": ["packages/*", "apps/*"]})
            write("packages/sdk", {
                "name": "@fixture/sdk", "version": "0.0.0",
                "optionalDependencies": {"hidden-web": "file:../../apps/web"},
                "peerDependencies": {"fixture-kit": "workspace:@fixture/kit@*"},
                "devDependencies": {"@fixture/kit": "workspace:*"},
                "dependencies": {"registry-alias": "npm:@fixture/web@0.0.0",
                                 "unresolved": "workspace:*"},
            })
            write("packages/test-kit", {"name": "@fixture/kit", "version": "0.0.0"})
            write("apps/web", {"name": "@fixture/web", "version": "0.0.0",
                               "dependencies": {"@fixture/sdk": "workspace:*"}})
            (root / "packages/mcp").mkdir()
            (root / "packages/mcp/README.md").write_text("Planning only")
            model = api["load_typescript"](root)
            self.assertEqual(set(model["members"]), {"packages/sdk", "packages/test-kit", "apps/web"})
            self.assertNotIn("packages/mcp", model["members"])
            edges = {(e["source"], e["target"], e["kind"]) for e in model["edges"]}
            self.assertIn(("packages/sdk", "apps/web", "production"), edges)
            self.assertIn(("packages/sdk", "packages/test-kit", "production"), edges)
            self.assertIn(("packages/sdk", "packages/test-kit", "dev"), edges)
            self.assertIn(("apps/web", "packages/sdk", "production"), edges)
            problems = model["violations"] + api["check_graph"](model["members"], model["edges"])
            signatures = {(p["code"], p["source"], p["target"]) for p in problems}
            for expected in [
                ("forbidden-edge", "packages/sdk", "apps/web"),
                ("production-test-kit", "packages/sdk", "packages/test-kit"),
                ("nonlocal-internal-spec", "packages/sdk", "apps/web"),
                ("unresolved-workspace-dependency", "packages/sdk", "unresolved"),
                ("cycle", "", ""),
            ]:
                self.assertIn(expected, signatures)

    def test_actual_cargo_metadata_captures_target_optional_rename(self):
        api = runpy.run_path(str(SCRIPT))
        with tempfile.TemporaryDirectory(prefix="solace-cargo-boundary-") as temp:
            root = Path(temp)
            (root / "Cargo.toml").write_text(
                '[workspace]\nmembers=["crates/solace-core","crates/solace-server"]\nresolver="3"\n'
            )
            for member in ("solace-core", "solace-server"):
                path = root / "crates" / member
                (path / "src").mkdir(parents=True)
                (path / "src/lib.rs").write_text("// synthetic metadata fixture\n")
                text = f'[package]\nname="{member}"\nversion="0.0.0"\nedition="2024"\npublish=false\n'
                if member == "solace-core":
                    text += ('[target.\'cfg(unix)\'.dependencies]\n'
                             'hidden_server={package="solace-server",path="../solace-server",optional=true}\n')
                (path / "Cargo.toml").write_text(text)
            result = subprocess.run(["cargo", "generate-lockfile", "--offline"], cwd=root,
                                    capture_output=True, text=True, timeout=60)
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
            model = api["load_rust"](root)
            self.assertEqual(model["violations"], [])
            self.assertEqual(set(model["members"]), {"crates/solace-core", "crates/solace-server"})
            self.assertEqual(len(model["edges"]), 1)
            edge = model["edges"][0]
            self.assertEqual(edge["source"], "crates/solace-core")
            self.assertEqual(edge["target"], "crates/solace-server")
            self.assertTrue(edge["optional"])
            self.assertIn("hidden_server", edge["origin"])
            self.assertIn("cfg(unix)", edge["origin"])
            violations = api["check_graph"](model["members"], model["edges"])
            self.assertIn(("forbidden-edge", "crates/solace-core", "crates/solace-server"),
                          {(v["code"], v["source"], v["target"]) for v in violations})

    def test_rust_manifest_not_registered_cannot_be_silently_omitted(self):
        api = runpy.run_path(str(SCRIPT))
        with tempfile.TemporaryDirectory(prefix="solace-unregistered-crate-") as temp:
            root = Path(temp)
            (root / "Cargo.toml").write_text('[workspace]\nmembers=["crates/solace-core"]\nresolver="3"\n')
            for member in ("solace-core", "solace-wasm"):
                path = root / "crates" / member
                (path / "src").mkdir(parents=True)
                (path / "src/lib.rs").write_text("// fixture\n")
                (path / "Cargo.toml").write_text(
                    f'[package]\nname="{member}"\nversion="0.0.0"\nedition="2024"\npublish=false\n'
                )
            result = subprocess.run(["cargo", "generate-lockfile", "--offline"], cwd=root,
                                    capture_output=True, text=True, timeout=60)
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
            model = api["load_rust"](root)
            self.assertEqual(model["members"], ["crates/solace-core"])
            self.assertIn(("unregistered-crate", "crates/solace-wasm", ""),
                          {(v["code"], v["source"], v["target"]) for v in model["violations"]})


if __name__ == "__main__":
    unittest.main()
