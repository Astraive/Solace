"""External lock projection: exact accepted rows only, no registry discovery."""
import hashlib
import base64
import unittest
import sys
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parents[3] / "packages/ui/scripts"))
from package_stage import Refusal, project_external_lock, exact_projected_lock_bytes, PACKAGE, VENDOR, PEER, DEV

NAMES={"@types/react","@types/react-dom","@ui-sdk/core","@ui-sdk/react","csstype","react","react-dom","scheduler"}
ACCEPTED={"lockfileVersion":2,"configVersion":1,
          "packages":{n:[n+"@exact","",{},"sha512-synthetic-"+n] for n in sorted(NAMES|{"solace-sdk"})}}
COMPILER={"name":"local-compiler","dependencies":VENDOR|{"react":DEV["react"],"react-dom":DEV["react-dom"]},
          "devDependencies":{"@types/react":DEV["@types/react"],"@types/react-dom":DEV["@types/react-dom"]}}
CONSUMER={"name":"local-consumer","dependencies":{PACKAGE:"file:../pack-one/solace-ui-0.0.0.tgz",
          "react":DEV["react"],"react-dom":DEV["react-dom"]},"devDependencies":COMPILER["devDependencies"]}

class Project(unittest.TestCase):
    def test_exact_registry_and_local_actual_tar(self):
        c=project_external_lock(ACCEPTED,COMPILER)
        self.assertEqual(c["packages"],{n:ACCEPTED["packages"][n] for n in NAMES})
        self.assertEqual(c["workspaces"],{"":COMPILER})
        tar=b"actual frozen synthetic tar bytes"
        host=project_external_lock(ACCEPTED,CONSUMER,tar)
        self.assertEqual(set(host["packages"]),NAMES|{PACKAGE})
        for name in NAMES:self.assertEqual(host["packages"][name],ACCEPTED["packages"][name])
        self.assertEqual(host["packages"][PACKAGE],[PACKAGE+"@../pack-one/solace-ui-0.0.0.tgz",
                         {"dependencies":VENDOR,"peerDependencies":PEER},
                         "sha512-"+base64.b64encode(hashlib.sha512(tar).digest()).decode("ascii")])
    def test_full_raw_rows_exact_and_local_distinct(self):
        import json
        raw=("{\n" + "\n".join("    "+json.dumps(n)+": "+json.dumps(v)+"," for n,v in ACCEPTED["packages"].items()) + "\n}\n").encode()
        projected=exact_projected_lock_bytes(project_external_lock(ACCEPTED,CONSUMER,b"tar"),raw)
        for name in NAMES:
            line=next(x for x in raw.splitlines() if x.startswith(("    "+json.dumps(name)+": ").encode()))
            self.assertIn(line,projected.splitlines())
        self.assertNotIn(b'"solace-sdk":',projected)
        self.assertIn(b'"solace-ui":',projected)
    def test_unreviewed_target_or_manifest_refuses(self):
        with self.assertRaises(Refusal):project_external_lock(ACCEPTED,CONSUMER)
        with self.assertRaises(Refusal):project_external_lock(ACCEPTED,COMPILER,b"tar")
        with self.assertRaises(Refusal):project_external_lock(ACCEPTED,COMPILER|{"dependencies":{"new-package":"*"}})
        with self.assertRaises(Refusal):project_external_lock({"lockfileVersion":2,"configVersion":1,
            "packages":{}},COMPILER)
if __name__=="__main__":unittest.main()
