"""Test-only pure exact graph control; actual Bun build/pack are separate."""
import importlib.util
from pathlib import Path
import unittest

PATH = Path(__file__).parents[1] / "pack-picker-consumer.py"
SPEC = importlib.util.spec_from_file_location("pack_picker_consumer", PATH)
MODULE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(MODULE)


class SelectionAuditCalibration(unittest.TestCase):
    def test_exact_two_individual_sources_and_actual_retained_content(self):
        selected = ["paragraph", "quote"]
        originals = {"paragraph": b"<svg>original P</svg>\n", "quote": b"<svg>original Q</svg>\n",
                     "heading": b"<svg>original H</svg>\n"}
        meta = {"inputs": {"consumer.ts": {}, "glyphs/paragraph.svg": {}, "glyphs/quote.svg": {}},
                "outputs": {"dist/index.js": {"inputs": {"consumer.ts": {}, "glyphs/paragraph.svg": {},
                                                          "glyphs/quote.svg": {}}, "imports": []}}}
        actual = [[key, originals[key].decode()] for key in selected]
        self.assertEqual(MODULE.audit_selection(meta, actual, selected, originals),
                         {"selectedSources": ["paragraph", "quote"], "extraSources": []})
        meta["inputs"]["glyphs/heading.svg"] = {}
        meta["outputs"]["dist/index.js"]["inputs"]["glyphs/heading.svg"] = {}
        actual.append(["heading", originals["heading"].decode()])
        with self.assertRaisesRegex(ValueError, "unused-source-in-output"):
            MODULE.audit_selection(meta, actual, selected, originals)

    def test_tampered_actual_source_and_external_import_refuse(self):
        selected = ["paragraph", "quote"]
        originals = {"paragraph": b"P", "quote": b"Q"}
        meta = {"inputs": {"consumer.ts": {}, "glyphs/paragraph.svg": {}, "glyphs/quote.svg": {}},
                "outputs": {"dist/index.js": {"inputs": {"consumer.ts": {}, "glyphs/paragraph.svg": {},
                                                          "glyphs/quote.svg": {}}, "imports": []}}}
        with self.assertRaisesRegex(ValueError, "selected-source-byte-mismatch"):
            MODULE.audit_selection(meta, [["paragraph", "P"], ["quote", "changed"]], selected, originals)
        meta["outputs"]["dist/index.js"]["imports"] = [{"path": "outside", "external": True}]
        with self.assertRaisesRegex(ValueError, "external-import-in-output"):
            MODULE.audit_selection(meta, [["paragraph", "P"], ["quote", "Q"]], selected, originals)


if __name__ == "__main__":
    unittest.main()
