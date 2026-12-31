"""Independent finite packaging-policy controls; no product execution."""
import copy
import json
from pathlib import Path
import unittest
import sys
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parents[3] / "packages/ui/scripts"))
from package_stage import (admit_source_manifest, artifact_manifest, audit_producer,
                           audit_consumer, expected_installed, Refusal)

ROOT = Path(__file__).resolve().parents[3]
SOURCE = json.loads((ROOT / "packages/ui/package.json").read_bytes())


def graph(inputs, output, imports=(), export_names=()):
    return {"inputs": {name: {"bytes": 12, "imports": []} for name in inputs},
            "outputs": {output: {"bytes": 4, "entryPoint": inputs[0],
                                 "imports": [{"path": p, "external": True} for p in imports],
                                 "inputs": {name: {"bytesInOutput": 1} for name in inputs},
                                 "exports": list(export_names)}}}


class PolicyTests(unittest.TestCase):
    def test_manifest_is_explicit_and_preserves_runtime_contract(self):
        admitted = admit_source_manifest(SOURCE)
        result = artifact_manifest(admitted)
        self.assertEqual(set(result["exports"]), set(SOURCE["exports"]))
        self.assertEqual(len(result["exports"]), 17)
        self.assertEqual(result["dependencies"], SOURCE["dependencies"])
        self.assertEqual(result["peerDependencies"], SOURCE["peerDependencies"])
        self.assertNotIn("scripts", result)
        self.assertNotIn("devDependencies", result)
        self.assertNotIn(".", result["exports"])
        self.assertEqual(result["exports"]["./tokens"]["import"], "./dist/tokens/tokens.js")
        self.assertEqual(result["exports"]["./tokens"]["types"], "./dist/tokens/tokens.d.ts")
        self.assertEqual(result["exports"]["./buttons.css"], {
            "types":"./dist/css/buttons.css.d.ts","import":"./dist/css/buttons.css","default":"./dist/css/buttons.css"})
        self.assertIn("dist/css/buttons.css.d.ts",result["files"])
        self.assertEqual(sum(p.endswith(".css.d.ts") for p in result["files"]),8)
        self.assertTrue(all(path.startswith("dist/") for path in result["files"]))
        self.assertEqual(len(result["files"]), len(set(result["files"])))

    def test_manifest_never_silently_admits_new_entry_or_dependency(self):
        for kind in ("new", "source-drift", "wild", "engine", "sdk-drift", "peer-drift"):
            candidate = copy.deepcopy(SOURCE)
            if kind == "new":
                candidate["exports"]["./new"] = "./src/new.ts"
            elif kind == "source-drift":
                candidate["exports"]["./tokens"] = "./src/ThemeProvider.tsx"
            elif kind == "wild":
                candidate["exports"]["./*"] = "./src/*"
            elif kind == "engine":
                candidate["dependencies"]["solace-sdk"] = "workspace:*"
            elif kind == "sdk-drift":
                candidate["dependencies"]["@ui-sdk/react"] = "^0.1.0-beta.26"
            else:
                candidate["peerDependencies"]["react"] = "*"
            with self.subTest(kind=kind), self.assertRaises(Refusal):
                admit_source_manifest(candidate)

    def test_token_graph_accepts_only_data(self):
        files = ["packages/ui/src/tokens.ts", "packages/ui/src/token-data.ts"]
        meta = graph(files, "tokens.js")
        self.assertEqual(audit_producer(meta, "tokens")["inputs"], sorted(files))
        for extra in ("packages/sdk/src/session.ts", "packages/test-kit/src/fixture-registry.ts",
                      "packages/ui/src/ThemeProvider.tsx", "packages/ui/src/theme.css"):
            with self.subTest(extra=extra), self.assertRaises(Refusal):
                audit_producer(graph(files+[extra], "tokens.js"), "tokens")
        for spec in ("react", "react-dom/client", "@ui-sdk/react/button", "solace-sdk"):
            with self.subTest(spec=spec), self.assertRaises(Refusal):
                audit_producer(graph(files, "tokens.js", [spec]), "tokens")
        bad = copy.deepcopy(meta)
        bad["outputs"]["leak.css"] = {"bytes": 1}
        with self.assertRaises(Refusal):
            audit_producer(bad, "tokens")

    def test_actual_external_graph_and_emitted_scan_are_both_required(self):
        name="packages/ui/src/ThemeProvider.tsx"
        meta=graph([name],"ThemeProvider.js")
        meta["inputs"][name]["imports"]=[{"path":"react","external":True},{"path":"react/jsx-runtime","external":True}]
        emitted=[{"path":"react","kind":"import-statement"},{"path":"react/jsx-runtime","kind":"import-statement"}]
        result=audit_producer(meta,"theme",emitted)
        self.assertEqual(result["externalInputImports"],["react","react/jsx-runtime"])
        self.assertEqual(result["emittedImports"],emitted)
        self.assertEqual(result["reportedOutputExternalImports"],[])
        with self.assertRaises(Refusal):audit_producer(meta,"theme",[])
        with self.assertRaises(Refusal):
            audit_producer(meta,"theme",emitted+[{"path":"solace-sdk","kind":"import-statement"}])

    def test_input_external_engine_edge_refuses_before_selected_shape(self):
        meta=graph(["engine-leak.mjs"],"engine.js")
        meta["inputs"]["engine-leak.mjs"]["imports"]=[{"path":"solace-sdk","external":True}]
        with self.assertRaisesRegex(Refusal,"forbidden-engine-workspace-testkit-import"):
            audit_consumer(meta,"host")

    def test_consumer_exact_selected_inputs_and_no_stray_css(self):
        token = ["tokens.mjs", "node_modules/solace-ui/dist/tokens/tokens.js"]
        self.assertEqual(audit_consumer(graph(token, "token.js"), "tokens")["inputs"], sorted(token))
        for path in ("node_modules/react-dom/index.js", "node_modules/@ui-sdk/core/index.js",
                     "node_modules/solace-sdk/dist/index.js", "node_modules/solace-test-kit/src/fixture-registry.ts",
                     "node_modules/solace-ui/dist/css/theme.css"):
            with self.subTest(path=path), self.assertRaises(Refusal):
                audit_consumer(graph(token+[path], "token.js"), "tokens")

    def test_host_only_real_pruned_core_edges(self):
        core="node_modules/@ui-sdk/core/dist/renderer.js"
        omitted="node_modules/@ui-sdk/core/dist/foundation/value.js"
        chosen=["host.tsx","node_modules/solace-ui/dist/theme/ThemeProvider.js",
                "node_modules/solace-ui/dist/buttons/buttons.js","node_modules/solace-ui/dist/css/theme.css",
                "node_modules/solace-ui/dist/css/buttons.css",core]
        meta=graph(chosen,"host.js")
        meta["outputs"]["host.css"]={"bytes":5,"imports":[],"inputs":{
            "node_modules/solace-ui/dist/css/theme.css":{"bytesInOutput":1}}}
        edge={"path":omitted,"kind":"import-statement","original":"./foundation/value.js"}
        meta["inputs"][core]["imports"]=[edge]
        result=audit_consumer(meta,"host",{core,omitted})
        self.assertEqual(result["prunedVendorEdges"],[{"source":core,"target":omitted,"original":"./foundation/value.js"}])
        with self.assertRaises(Refusal):audit_consumer(meta,"host",{core})
        with self.assertRaises(Refusal):audit_consumer(meta,"host",{omitted})
        for change in ({"external":True},{"original":"./other.js"},
                       {"path":"node_modules/solace-ui/dist/status/status.js"},
                       {"path":"node_modules/@ui-sdk/core/dist/foundation/style.css",
                        "original":"./foundation/style.css"}):
            candidate=copy.deepcopy(meta)
            candidate["inputs"][core]["imports"]=[edge|change]
            with self.assertRaises(Refusal):audit_consumer(candidate,"host",{core,omitted,change.get("path",omitted)})
        candidate=copy.deepcopy(meta);candidate["outputs"]["host.js"]["inputs"][omitted]={"bytesInOutput":3}
        with self.assertRaises(Refusal):audit_consumer(candidate,"host",{core,omitted})

    def test_installer_tag_bound_to_archive(self):
        self.assertEqual(expected_installed({"package.json": b"x"}, b"tar")[".bun-tag"],
                         b"sha512-" + __import__("base64").b64encode(__import__("hashlib").sha512(b"tar").digest()))
        with self.assertRaises(Refusal):
            expected_installed({".bun-tag": b"malicious"}, b"tar")


if __name__ == "__main__":
    unittest.main()
