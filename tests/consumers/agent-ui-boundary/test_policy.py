import json
from pathlib import Path
import tempfile
import unittest

from policy import BoundaryRefusal, audit_graph, admit_versions

class BoundaryTest(unittest.TestCase):
    def test_only_admitted_ordinary_graph(self):
        graph={"inputs":{"host.tsx":{"imports":[]},"node_modules/@ui-sdk/react/dist/button.js":{"imports":[]}},"outputs":{"host.js":{"imports":[]}}}
        self.assertEqual(audit_graph(graph,[], "host.tsx")["moduleCount"],2)
    def test_actual_graph_negative_calibration(self):
        for path in ("node_modules/@ui-sdk/core/dist/page/agent/agent.js","node_modules/@ui-sdk/react/dist/agent.js","node_modules/@ai-sdk/react/dist/index.js","node_modules/@json-render/core/dist/index.mjs"):
            with self.subTest(path=path):
                with self.assertRaisesRegex(BoundaryRefusal,"forbidden-runtime-import"):
                    audit_graph({"inputs":{"host.tsx":{"imports":[]},path:{"imports":[]}},"outputs":{"host.js":{"imports":[]}}},[],"host.tsx")
        with self.assertRaisesRegex(BoundaryRefusal,"forbidden-runtime-import"):
            audit_graph({"inputs":{"agent-leak.ts":{"imports":[]}},"outputs":{"agent-leak.js":{"imports":[{"path":"@ui-sdk/react/agent","external":True}]}}},[{"path":"@ui-sdk/react/agent"}],"agent-leak.ts")
    def test_version_metadata(self):
        with tempfile.TemporaryDirectory() as d:
            root=Path(d);p=root/"node_modules"/"@ui-sdk/react";p.mkdir(parents=True)
            (p/"package.json").write_text(json.dumps({"name":"@ui-sdk/react","version":"0.1.0-beta.26"}))
            self.assertEqual(admit_versions(root,{"@ui-sdk/react":"0.1.0-beta.26"})["@ui-sdk/react"]["version"],"0.1.0-beta.26")
            (p/"package.json").write_text(json.dumps({"name":"@ui-sdk/react","version":"0.1.0-beta.25"}))
            with self.assertRaisesRegex(BoundaryRefusal,"version-mismatch"):
                admit_versions(root,{"@ui-sdk/react":"0.1.0-beta.26"})

class CssRepresentationTest(unittest.TestCase):
    def test_exact_hex_representation(self):
        from browser import normalized_hex
        self.assertEqual(normalized_hex("#fff"),"#ffffff")
        self.assertEqual(normalized_hex("#111"),"#111111")
        self.assertEqual(normalized_hex("#AbC"),"#aabbcc")
        self.assertEqual(normalized_hex("#171717"),"#171717")
        for invalid in ("#abcd","rgba(255,255,255,1)","white","#12345678",""):
            with self.assertRaisesRegex(BoundaryRefusal,"unexpected-css-hex"):
                normalized_hex(invalid)
