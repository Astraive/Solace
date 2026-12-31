"""Actual disposable file-role and tar-refusal controls."""
import tempfile
from pathlib import Path
import tarfile
import unittest
import io
import sys
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parents[3] / "packages/ui/scripts"))
from package_stage import Refusal, expected_installed
from pack_roles import scan, verify_archive, verify_installed

class ExactRoles(unittest.TestCase):
    def test_archive_role_and_installer_controls(self):
        with tempfile.TemporaryDirectory() as d:
            root=Path(d); tar=root/"one.tgz"
            payload={"package.json":b"{}", "dist/tokens/tokens.js":b"export {};"}
            with tarfile.open(tar,"w:gz") as a:
                for name,raw in payload.items():
                    item=tarfile.TarInfo("package/"+name);item.size=len(raw)
                    a.addfile(item,io.BytesIO(raw))
            self.assertEqual(set(verify_archive(tar,payload)["members"]),set(payload))
            with self.assertRaises(Refusal):verify_archive(tar,{"package.json":b"{}"})
            installed=root/"node_modules"/"solace-ui"
            for name,raw in expected_installed(payload,tar.read_bytes()).items():
                p=installed/name;p.parent.mkdir(parents=True,exist_ok=True);p.write_bytes(raw)
            self.assertTrue(verify_installed(installed,payload,tar.read_bytes())["physicalPathContained"])
            (installed/".bun-tag").write_bytes(b"wrong")
            with self.assertRaises(Refusal):verify_installed(installed,payload,tar.read_bytes())
            (installed/".bun-tag").write_bytes(expected_installed(payload,tar.read_bytes())[".bun-tag"])
            (installed/"extra").write_bytes(b"extra")
            with self.assertRaises(Refusal):verify_installed(installed,payload,tar.read_bytes())
            (installed/"extra").unlink()
            (installed/"link").symlink_to(installed/"package.json")
            with self.assertRaises(Refusal):scan(installed)
if __name__=="__main__":
    unittest.main()
