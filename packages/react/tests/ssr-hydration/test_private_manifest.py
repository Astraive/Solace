import json
from pathlib import Path
import unittest

ROOT = Path(__file__).resolve().parents[4]

class PrivateManifest(unittest.TestCase):
    def test_exact_local_named_exports_and_peer_contract(self):
        manifest = json.loads((ROOT / "packages/react/packaging/manifest-v1.json").read_bytes())
        self.assertEqual(manifest, {
            "name": "solace-react", "version": "0.0.0", "private": True, "type": "module",
            "types": "./dist/ssr-entry.d.ts",
            "exports": {".": {"types": "./dist/ssr-entry.d.ts", "import": "./dist/ssr-entry.js"}},
            "files": ["dist/ssr-entry.js", "dist/ssr-entry.d.ts", "dist/hydrated-surface.d.ts"],
            "peerDependencies": {"react": "19.3.1", "react-dom": "19.3.1", "solace-sdk": "0.0.0"},
        })

    def test_no_root_registered_package_or_lock_change(self):
        self.assertFalse((ROOT / "packages/react/package.json").exists())
        self.assertFalse((ROOT / "packages/dom/package.json").exists())

if __name__ == "__main__":
    unittest.main()
