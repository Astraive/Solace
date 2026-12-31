"""Pure procedure calibration, not actual compiler or browser evidence."""
import unittest
from audit_bundle import audit_bundle, verify_installed_archive
import base64
import hashlib

RUNTIME = "node_modules/solace-icons/dist/internal/packed-glyph.js"
UNDO = "node_modules/solace-icons/dist/glyphs/undo/default.js"
REDO = "node_modules/solace-icons/dist/glyphs/redo/default.js"


def synthetic(paths, *, external=False, missing_output=None):
    top = {p: {"bytes": 10, "imports": []} for p in paths}
    output = {p: {"bytesInOutput": 5} for p in paths if p != missing_output}
    return {"inputs": top, "outputs": {"./fixture.js": {"bytes": 40, "imports": ["external"] if external else [], "entryPoint": "consumer.ts", "inputs": output}}}


class GraphContract(unittest.TestCase):
    def test_admitted_single_entry(self):
        report = audit_bundle(synthetic(["consumer.ts", RUNTIME, UNDO]), 40, "consumer.ts", {"consumer.ts"}, {"undo"}, {"undo"})
        self.assertEqual(report["status"], "Pass")
        self.assertEqual(report["glyphInputs"], ["undo"])

    def test_sibling_leakage_measured_by_same_rule(self):
        report = audit_bundle(synthetic(["consumer.ts", RUNTIME, UNDO, REDO]), 40, "consumer.ts", {"consumer.ts"}, {"undo"}, {"undo", "redo"})
        self.assertEqual(report["status"], "Fail")
        self.assertEqual(report["reason"], "extra-glyph-inputs")
        self.assertEqual(report["extraGlyphs"], ["redo"])

    def test_only_exact_installer_tag_added_to_exact_archive(self):
        archive = {"package.json": b"manifest", "dist/undo.js": b"original"}
        tar = b"exact-test-tar-bytes"
        tag = b"sha512-" + base64.b64encode(hashlib.sha512(tar).digest())
        actual = {**archive, ".bun-tag": tag}
        self.assertEqual(verify_installed_archive(archive, tar, actual), tag)
        for changed in (archive, {**actual, ".bun-tag": b"wrong"}, {**actual, "unexpected.js": b"extra"}, {**actual, "dist/undo.js": b"different"}):
            with self.assertRaisesRegex(ValueError, "installed-archive-member-byte-mismatch"):
                verify_installed_archive(archive, tar, changed)

    def test_external_or_missing_contribution_is_not_accepted(self):
        for graph in (synthetic(["consumer.ts", RUNTIME, UNDO], external=True), synthetic(["consumer.ts", RUNTIME, UNDO], missing_output=UNDO), synthetic(["consumer.ts", RUNTIME, UNDO, "node_modules/react/index.js"])):
            self.assertEqual(audit_bundle(graph, 40, "consumer.ts", {"consumer.ts"}, {"undo"}, {"undo"})["status"], "Fail")


if __name__ == "__main__":
    unittest.main()
