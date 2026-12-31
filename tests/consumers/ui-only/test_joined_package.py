"""Current independent export/guard bank; no product or browser execution."""
import copy
import hashlib
import json
from pathlib import Path
import subprocess
import sys
import unittest

HERE = Path(__file__).absolute().parent
ROOT = HERE.parents[2]
sys.path.insert(0, str(ROOT / "packages/ui/scripts"))
from package_stage import (admit_historical_source_manifest as admit_source_manifest,
                           historical_artifact_manifest as artifact_manifest, manifest_bytes, Refusal)

BANK = json.loads((HERE / "joined-expectation-v2.json").read_bytes())
BASE = "2150159406081e55b22225ef6a55d4c23892c96c"

def accepted_manifest():
    return subprocess.check_output(["git", "-C", str(ROOT), "show", BASE + ":packages/ui/package.json"])

class JoinedPolicy(unittest.TestCase):
    def test_current_finite_export_manifest(self):
        source = json.loads(accepted_manifest())
        source["scripts"]["build"] = BANK["sourceManifestTransform"]["addOnly"]["scripts.build"]
        raw = manifest_bytes(source)
        self.assertEqual(len(raw), BANK["sourceManifestTransform"]["afterForecast"]["bytes"])
        self.assertEqual(hashlib.sha256(raw).hexdigest(), BANK["sourceManifestTransform"]["afterForecast"]["sha256"])
        artifact = artifact_manifest(admit_source_manifest(source))
        wanted = BANK["expectedArtifact"]
        self.assertEqual(set(artifact), {"name","version","private","type","exports","files","peerDependencies","dependencies"})
        for key in artifact:
            self.assertEqual(artifact[key], wanted[key])
        self.assertEqual(len(artifact["exports"]), 15)
        self.assertEqual(len(artifact["files"])+1, 41)
        self.assertEqual(sum(p.endswith(".css.d.ts") for p in artifact["files"]), 7)
        self.assertNotIn(".", artifact["exports"])
        self.assertNotIn("./*", artifact["exports"])

    def test_unreviewed_new_source_export_refused(self):
        source = json.loads(accepted_manifest())
        source["scripts"]["build"] = BANK["sourceManifestTransform"]["addOnly"]["scripts.build"]
        for spec in (".","./*","./fields","./new.css"):
            wrong = copy.deepcopy(source)
            wrong["exports"][spec] = "./src/unknown.ts"
            with self.subTest(spec=spec), self.assertRaisesRegex(Refusal,"unreviewed-source-export"):
                admit_source_manifest(wrong)

if __name__ == "__main__":
    unittest.main()
