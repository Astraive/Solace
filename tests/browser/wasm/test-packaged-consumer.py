"""Static package-admission controls, no product or browser result."""
import importlib.util
import io
import json
from pathlib import Path
import tarfile
import tempfile
import unittest

SPEC = importlib.util.spec_from_file_location("packaged", Path(__file__).with_name("packaged-consumer-support.py"))
P = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(P)

ARTIFACTS = {
    "solace-bootstrap.mjs": b"wrapper",
    "solace-bootstrap.d.mts": b"declaration",
    "artifact-manifest.json": b"manifest",
    "generated/solace_wasm.js": b"glue",
    "generated/solace_wasm.d.ts": b"glue types",
    "generated/solace_wasm_bg.wasm": b"synthetic bytes",
    "generated/solace_wasm_bg.wasm.d.ts": b"wasm types",
}


class PackageAdmission(unittest.TestCase):
    def package_files(self):
        files = P.expected_package(ARTIFACTS)
        assert set(files) == {"package.json"} | {"dist/" + path for path in ARTIFACTS}
        assert json.loads(files["package.json"]) == {
            "name": "solace-wasm-local-fixture", "version": "0.0.0", "private": True, "type": "module",
            "exports": {".": {"types": "./dist/solace-bootstrap.d.mts", "import": "./dist/solace-bootstrap.mjs"}},
            "files": ["dist"],
        }
        return files

    def test_exact_installed_files_and_changed_extent_refusal(self):
        files = self.package_files()
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp) / "package"
            P.stage_package(root, files)
            self.assertEqual(set(P.verify_tree(root, files)), set(files))
            (root / "dist/generated/solace_wasm_bg.wasm").write_bytes(b"synthetic bytez")
            with self.assertRaisesRegex(P.Refusal, "^package-file-identity$"):
                P.verify_tree(root, files)

    def test_extra_file_and_symlink_cannot_be_admitted(self):
        files = self.package_files()
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp) / "package"
            P.stage_package(root, files)
            (root / "dist/extra.js").write_bytes(b"extra")
            with self.assertRaisesRegex(P.Refusal, "^package-file-inventory$"):
                P.verify_tree(root, files)
            (root / "dist/extra.js").unlink()
            path = root / "dist/solace-bootstrap.mjs"
            path.unlink()
            path.symlink_to(root / "dist/solace-bootstrap.d.mts")
            with self.assertRaisesRegex(P.Refusal, "^package-path$"):
                P.verify_tree(root, files)

    def test_tar_inventory_rejects_extra_and_duplicate_member(self):
        files = self.package_files()
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "local.tgz"
            def write(extra=None):
                with tarfile.open(path, "w:gz") as archive:
                    for name, data in [*files.items(), *([extra] if extra else [])]:
                        item = tarfile.TarInfo("package/" + name)
                        item.size = len(data)
                        archive.addfile(item, io.BytesIO(data))
            write()
            self.assertEqual(set(P.verify_tarball(path, files)), set(files))
            for extra in [("dist/unexpected", b"extra"), ("package.json", files["package.json"]), ("../outside", b"escape")]:
                write(extra)
                with self.assertRaisesRegex(P.Refusal, "^tar-member-inventory$"):
                    P.verify_tarball(path, files)

    def test_installer_metadata_is_exact_tar_integrity_not_archive_member(self):
        files = self.package_files()
        installed = P.expected_installed(files, b"abc")
        want = b"sha512-3a81oZNherrMQXNJriBBMRLm+k6JqX6iCp7u5ktV05ohkpkqJ0/BqDa6PCOj/uu9RU1EI2Q86A4qmslPpUyknw=="
        self.assertEqual(installed, {**files, ".bun-tag": want})
        self.assertNotIn(".bun-tag", files)
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp) / "package"
            P.stage_package(root, files)
            tag = root / ".bun-tag"
            tag.write_bytes(want)
            self.assertEqual(P.verify_tree(root, installed)[".bun-tag"], P.pin(want))
            tag.write_bytes(want[:-1] + b"!")
            with self.assertRaisesRegex(P.Refusal, "^package-file-identity$"):
                P.verify_tree(root, installed)
            tag.unlink()
            with self.assertRaisesRegex(P.Refusal, "^package-file-inventory$"):
                P.verify_tree(root, installed)

    def test_source_changes_must_be_reviewed_consumer_only(self):
        P.admit_changes(["tests/browser/wasm/packaged-consumer-support.py",
                         "tests/fixtures/wasm/packaged-consumer-v1/fixture-v1.json"])
        for changed in ["Cargo.lock", "bun.lock", "crates/solace-wasm/browser/bootstrap.mjs",
                        "scripts/build-wasm-bootstrap.py", "tests/browser/wasm/run-parity-browser.py"]:
            with self.assertRaisesRegex(P.Refusal, "^producer-source-changed$"):
                P.admit_changes([changed])


if __name__ == "__main__":
    unittest.main()
