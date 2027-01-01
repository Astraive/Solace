"""Bounded activation of an admitted private local UI package.

Trusted serialized checkout/build only. No deletion or replacement of an
existing destination; portable rename is not a hostile concurrent-writer
no-clobber guarantee. No caller-nominated workspace output path.
"""
import json
import os
from pathlib import Path, PurePosixPath
import stat
import subprocess

from package_stage import Refusal, manifest_bytes, require

BUILD_SCRIPT = "python3 -B scripts/build-workspace.py"
MAX_FILE = 16 * 1024 * 1024
MAX_TOTAL = 64 * 1024 * 1024
MAX_ENTRIES = 256
MAX_DEPTH = 8


def ordinary_directory(path):
    path = Path(path).absolute()
    try:
        require(stat.S_ISDIR(path.lstat().st_mode) and path.resolve(strict=True) == path,
                "dist-path-refused")
    except OSError as error:
        raise Refusal("dist-path-refused") from error
    return path


def bounded_regular(path, maximum, code):
    path = Path(path).absolute()
    try:
        before = path.lstat()
        require(stat.S_ISREG(before.st_mode) and path.resolve(strict=True) == path
                and 0 < before.st_size <= maximum, code)
        fd = os.open(path, os.O_RDONLY | getattr(os, "O_NOFOLLOW", 0))
        try:
            opened = os.fstat(fd)
            require(stat.S_ISREG(opened.st_mode)
                    and (opened.st_dev, opened.st_ino, opened.st_size) ==
                    (before.st_dev, before.st_ino, before.st_size), code)
            raw = bytearray()
            while len(raw) < opened.st_size:
                piece = os.read(fd, min(64 * 1024, opened.st_size - len(raw)))
                require(bool(piece), code)
                raw.extend(piece)
            after = os.fstat(fd)
            require((after.st_size, after.st_mtime_ns, after.st_ctime_ns) ==
                    (opened.st_size, opened.st_mtime_ns, opened.st_ctime_ns), code)
            return bytes(raw)
        finally:
            os.close(fd)
    except OSError as error:
        raise Refusal(code) from error


def read_manifest(owner):
    try:
        root = ordinary_directory(owner)
        return bounded_regular(root / "package.json", 1_048_576, "workspace-manifest-refused")
    except Refusal as error:
        raise Refusal("workspace-manifest-refused") from error


def verify_manifest_transform(original, current):
    try:
        value = json.loads(original)
        require(isinstance(value, dict) and isinstance(value.get("scripts"), dict)
                and "build" not in value["scripts"] and manifest_bytes(value) == original,
                "workspace-manifest-drift")
        value["scripts"]["build"] = BUILD_SCRIPT
        require(manifest_bytes(value) == current, "workspace-manifest-drift")
    except (ValueError, TypeError) as error:
        raise Refusal("workspace-manifest-drift") from error


def verify_tooltip_manifest_extension(original,current):
    """Exact already-admitted #229 manifest to current typed Tooltip extension."""
    try:
        value=json.loads(original)
        require(isinstance(value,dict) and isinstance(value.get("scripts"),dict)
                and value["scripts"].get("build")==BUILD_SCRIPT
                and isinstance(value.get("exports"),dict)
                and len(value["exports"])==15 and "./tooltip" not in value["exports"]
                and "./tooltip.css" not in value["exports"] and manifest_bytes(value)==original,
                "workspace-manifest-drift")
        test=value["scripts"].get("test")
        require(isinstance(test,str) and test.endswith("tests/toolbar-focus.test.tsx"),"workspace-manifest-drift")
        value["exports"]["./tooltip"]="./src/Tooltip.tsx"
        value["exports"]["./tooltip.css"]="./src/tooltip.css"
        value["scripts"]["test"]+=" tests/tooltip.test.tsx"
        require(manifest_bytes(value)==current,"workspace-manifest-drift")
    except (ValueError,TypeError) as error:
        raise Refusal("workspace-manifest-drift") from error

def verify_menu_manifest_extension(original,current):
    """Exact already-admitted #226 manifest to current typed Menu extension."""
    try:
        value=json.loads(original)
        require(isinstance(value,dict) and isinstance(value.get("scripts"),dict)
                and value["scripts"].get("build")==BUILD_SCRIPT
                and isinstance(value.get("exports"),dict)
                and len(value["exports"])==17 and "./menu" not in value["exports"]
                and "./menu.css" not in value["exports"] and manifest_bytes(value)==original,
                "workspace-manifest-drift")
        test=value["scripts"].get("test")
        require(isinstance(test,str) and test.endswith("tests/tooltip.test.tsx"),"workspace-manifest-drift")
        value["exports"]["./menu"]="./src/Menu.tsx"
        value["exports"]["./menu.css"]="./src/menu.css"
        value["scripts"]["test"]+=" tests/menu-navigation.test.tsx"
        require(manifest_bytes(value)==current,"workspace-manifest-drift")
    except (ValueError,TypeError) as error:
        raise Refusal("workspace-manifest-drift") from error

def verify_tooltip_config_extension(original,current,names):
    try:
        value=json.loads(original)
        require(isinstance(value,dict) and isinstance(value.get("include"),list)
                and all(name not in value["include"] for name in names)
                and manifest_bytes(value)==original,"workspace-config-drift")
        value["include"]+=list(names)
        require(manifest_bytes(value)==current,"workspace-config-drift")
    except (ValueError,TypeError) as error:
        raise Refusal("workspace-config-drift") from error


def require_ignored_dist(owner):
    root = ordinary_directory(owner)
    def git(*args):
        try:
            return subprocess.run(["git", "-C", str(root), *args],
                                  capture_output=True, timeout=20)
        except (OSError, subprocess.TimeoutExpired) as error:
            raise Refusal("dist-git-inventory") from error
    tracked = git("ls-files", "-z", "--", "dist")
    require(tracked.returncode == 0, "dist-git-inventory")
    require(not tracked.stdout, "dist-tracked")
    ignored = git("check-ignore", "--no-index", "--", "dist/.solace-build-probe")
    require(ignored.returncode == 0, "dist-not-ignored")


def snapshot(root):
    root = ordinary_directory(root)
    files = {}
    directories = set()
    count = 0
    total = 0

    def visit(path, level):
        nonlocal count, total
        require(level <= MAX_DEPTH, "dist-inventory-limit")
        try:
            with os.scandir(path) as entries:
                for entry in entries:
                    count += 1
                    require(count <= MAX_ENTRIES and "\\" not in entry.name,
                            "dist-inventory-limit")
                    child = path / entry.name
                    name = child.relative_to(root).as_posix()
                    info = child.lstat()
                    require(not stat.S_ISLNK(info.st_mode)
                            and child.resolve(strict=True) == child, "dist-path-refused")
                    if stat.S_ISDIR(info.st_mode):
                        directories.add(name)
                        visit(child, level + 1)
                    else:
                        require(stat.S_ISREG(info.st_mode) and 0 < info.st_size <= MAX_FILE,
                                "dist-file-refused")
                        total += info.st_size
                        require(total <= MAX_TOTAL, "dist-inventory-limit")
                        files[name] = bounded_regular(child, MAX_FILE, "dist-file-refused")
        except OSError as error:
            raise Refusal("dist-path-refused") from error

    visit(root, 0)
    expected_dirs = {p.as_posix() for name in files for p in PurePosixPath(name).parents
                     if str(p) != "."}
    require(bool(files) and directories == expected_dirs, "dist-inventory")
    return dict(sorted(files.items()))


def absent(path):
    try:
        path.lstat()
        return False
    except FileNotFoundError:
        return True


def activate_dist(generated, destination):
    source = ordinary_directory(generated)
    target = Path(destination).absolute()
    parent = ordinary_directory(target.parent)
    require(not source.is_relative_to(target) and not target.is_relative_to(source),
            "dist-path-refused")
    expected = snapshot(source)
    if not absent(target):
        require(snapshot(target) == expected, "dist-drift")
        return "unchanged"
    require(source.lstat().st_dev == parent.lstat().st_dev and absent(target),
            "dist-destination-refused")
    # The checked owner is serialized. Never remove a destination; an
    # unrelated hostile racing writer is outside this local build contract.
    os.rename(source, target)
    require(snapshot(target) == expected, "dist-activation-changed")
    return "activated"
