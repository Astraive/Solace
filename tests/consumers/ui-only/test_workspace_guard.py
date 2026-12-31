"""Actual disposable owner-dist contrast fixtures; no editor or browser."""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "packages/ui/scripts"))
from package_stage import Refusal, manifest_bytes
from workspace_guard import (activate_dist, require_ignored_dist, read_manifest,
                             verify_manifest_transform, snapshot)

BASE = "2150159406081e55b22225ef6a55d4c23892c96c"
FILES = {"package.json": b'{"name":"synthetic"}\n',
         "dist/tokens/tokens.js": b"export const local=1;\n",
         "dist/tokens/tokens.d.ts": b"export declare const local: 1;\n",
         "dist/css/theme.css": b".synthetic { color: black; }\n",
         "dist/css/theme.css.d.ts": b"export {};\n"}

def populate(root):
    for name, data in FILES.items():
        target = root/name
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes(data)

def git(root, *args):
    return subprocess.run(["git","-C",str(root),*args],capture_output=True,check=True)

class WorkspaceGuard(unittest.TestCase):
    def test_fresh_and_repeat_preserve_exact_inventory(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp).resolve()
            first, second, dest = (root/x for x in ("first","second","dist"))
            populate(first); populate(second)
            self.assertEqual(activate_dist(first,dest),"activated")
            self.assertFalse(first.exists())
            self.assertEqual(snapshot(dest),FILES)
            inode=dest.lstat().st_ino
            self.assertEqual(activate_dist(second,dest),"unchanged")
            self.assertEqual(dest.lstat().st_ino,inode)
            self.assertEqual(snapshot(dest),FILES)
            self.assertEqual(snapshot(second),FILES)

    def test_existing_drift_and_links_never_replace_destination(self):
        with tempfile.TemporaryDirectory() as temp:
            root=Path(temp).resolve()
            stage=root/"generated";populate(stage)
            for mode in ("changed","missing","extra","empty","link","dangling","fifo"):
                with self.subTest(mode=mode):
                    target=root/mode
                    if mode=="dangling":target.symlink_to(root/"absent",target_is_directory=True)
                    else:populate(target)
                    if mode=="changed":(target/"dist/css/theme.css").write_bytes(b"changed\n")
                    if mode=="missing":(target/"dist/css/theme.css").unlink()
                    if mode=="extra":(target/"extra").write_bytes(b"preserve\n")
                    if mode=="empty":(target/"empty").mkdir()
                    if mode=="link":(target/"linked").symlink_to(stage/"package.json")
                    if mode=="fifo":os.mkfifo(target/"pipe")
                    before=target.lstat().st_ino
                    with self.assertRaises(Refusal):activate_dist(stage,target)
                    self.assertEqual(before,target.lstat().st_ino)
                    self.assertEqual(snapshot(stage),FILES)
                    if mode=="changed":self.assertEqual((target/"dist/css/theme.css").read_bytes(),b"changed\n")
                    if mode=="missing":self.assertFalse((target/"dist/css/theme.css").exists())
                    if mode=="extra":self.assertEqual((target/"extra").read_bytes(),b"preserve\n")
                    if mode=="empty":self.assertTrue((target/"empty").is_dir())
                    if mode=="link":self.assertTrue((target/"linked").is_symlink())
                    if mode=="dangling":self.assertTrue(target.is_symlink())
                    if mode=="fifo":self.assertTrue(__import__("stat").S_ISFIFO((target/"pipe").lstat().st_mode))

    def test_limits_and_overlap(self):
        with tempfile.TemporaryDirectory() as temp:
            root=Path(temp).resolve();stage=root/"generated";populate(stage)
            for target in (stage,stage/"dist",root):
                with self.subTest(target=target.name), self.assertRaises(Refusal):activate_dist(stage,target)
            target=root/"depth"; populate(target)
            tail=target.joinpath(*(["deep"]*10));tail.mkdir(parents=True)
            with self.assertRaises(Refusal):activate_dist(stage,target)
            self.assertTrue(tail.is_dir())
            target=root/"count";populate(target)
            for i in range(257):(target/str(i)).touch()
            with self.assertRaises(Refusal):activate_dist(stage,target)
            self.assertTrue((target/"256").is_file())
            target=root/"extent";populate(target)
            with (target/"oversize").open("wb") as f:f.truncate(16*1024*1024+1)
            with self.assertRaises(Refusal):activate_dist(stage,target)
            self.assertEqual((target/"oversize").stat().st_size,16*1024*1024+1)
            self.assertEqual(snapshot(stage),FILES)

    def test_actual_git_ignored_and_untracked_required(self):
        with tempfile.TemporaryDirectory() as temp:
            root=Path(temp).resolve();git(root,"init","--quiet")
            with self.assertRaisesRegex(Refusal,"dist-not-ignored"):require_ignored_dist(root)
            (root/".gitignore").write_text("dist/\n")
            require_ignored_dist(root)
            populate(root/"dist")
            git(root,"add","--force","dist/package.json")
            with self.assertRaisesRegex(Refusal,"dist-tracked"):require_ignored_dist(root)
            self.assertEqual((root/"dist/package.json").read_bytes(),FILES["package.json"])

    def test_regular_manifest_and_exact_one_script_transform(self):
        raw=subprocess.check_output(["git","-C",str(ROOT),"show",BASE+":packages/ui/package.json"])
        v=json.loads(raw);v["scripts"]["build"]="python3 -B scripts/build-workspace.py"
        current=manifest_bytes(v)
        verify_manifest_transform(raw,current)
        for key,value in (("exports",{".":"./src/index.ts"}),
                          ("dependencies",{"malformed":"1"}),
                          ("scripts",v["scripts"]|{"prepack":"unknown"})):
            with self.subTest(key=key), self.assertRaises(Refusal):
                verify_manifest_transform(raw,manifest_bytes(v|{key:value}))
        with tempfile.TemporaryDirectory() as temp:
            root=Path(temp).resolve();p=root/"package.json"
            p.write_bytes(current)
            self.assertEqual(read_manifest(root),current)
            p.unlink();other=root/"sentinel";other.write_bytes(b"preserve")
            p.symlink_to(other)
            with self.assertRaises(Refusal):read_manifest(root)
            self.assertEqual(other.read_bytes(),b"preserve")
            p.unlink()
            with p.open("wb") as f:f.truncate(1_048_577)
            with self.assertRaises(Refusal):read_manifest(root)
            self.assertEqual(p.stat().st_size,1_048_577)

if __name__=="__main__":
    unittest.main()
