#!/usr/bin/env python3
"""Inspect or change only this checkout's repository-local Git hook setting."""

import argparse
import os
from pathlib import Path
import subprocess
import sys


ROOT = Path(__file__).resolve().parents[1]
KEY = "core.hooksPath"
HOOKS = ".githooks"
# A caller's alternate repository/index variables cannot redirect the installer.
LOCATORS = {
    "GIT_COMMON_DIR", "GIT_DIR", "GIT_INDEX_FILE", "GIT_WORK_TREE",
    "GIT_OBJECT_DIRECTORY", "GIT_ALTERNATE_OBJECT_DIRECTORIES",
}
ENV = {key: value for key, value in os.environ.items() if key not in LOCATORS}


def git(*args: str, missing_ok: bool = False) -> bytes:
    result = subprocess.run(["git", "-C", str(ROOT), *args], capture_output=True, env=ENV)
    if missing_ok and result.returncode == 1 and not result.stdout and not result.stderr:
        return b""
    result.check_returncode()
    return result.stdout


def config_values(*scope: str) -> list[bytes]:
    values = git("config", *scope, "--null", "--get-all", KEY, missing_ok=True)
    return values.split(b"\0")[:-1] if values else []


def display(values: list[bytes]) -> str:
    return ", ".join(repr(os.fsdecode(value)) for value in values)


def default_hook_files() -> list[str]:
    directory = Path(os.fsdecode(git("rev-parse", "--path-format=absolute", "--git-path", "hooks")
                                 .removesuffix(b"\n").removesuffix(b"\r")))
    try:
        return sorted(item.name for item in directory.iterdir()
                      if not item.name.endswith(".sample"))
    except FileNotFoundError:
        return []


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    modes = parser.add_mutually_exclusive_group()
    modes.add_argument("--status", action="store_true")
    modes.add_argument("--uninstall", action="store_true")
    args = parser.parse_args()
    own = [os.fsencode(HOOKS)]
    try:
        root = git("rev-parse", "--show-toplevel").removesuffix(b"\n").removesuffix(b"\r")
        if Path(os.fsdecode(root)).resolve() != ROOT:
            print("ERROR: the installer must be inside the repository root.", file=sys.stderr)
            return 2
        local = config_values("--local", "--no-includes")
        effective = config_values()
        if args.status:
            if local:
                print(f"Repository-local {KEY}: {display(local)}")
                if effective[-1:] != local[-1:]:
                    print(f"Effective {KEY} differs: {display(effective)}")
            elif effective:
                print(f"Repository-local {KEY} not configured; other settings: {display(effective)}")
            else:
                print(f"Repository-local {KEY} not configured; using Git's default.")
        elif args.uninstall:
            if local == own:
                git("config", "--local", "--no-includes", "--fixed-value", "--unset", KEY, HOOKS)
                print(f"Removed repository-local {KEY} = {HOOKS}")
            elif local:
                print(f"Existing repository-local {KEY} preserved: {display(local)}")
            else:
                print(f"Repository-local {KEY} not configured.")
        elif local == own and effective[-1:] == own:
            print("Solace hooks are already configured for this repository.")
        elif local or effective:
            print(f"ERROR: existing {KEY} preserved: {display(effective or local)}", file=sys.stderr)
            return 1
        else:
            existing = default_hook_files()
            if existing:
                names = ", ".join(repr(name) for name in existing)
                print(f"ERROR: default hook files preserved; refusing to shadow: {names}", file=sys.stderr)
                return 1
            git("config", "--local", "--no-includes", KEY, HOOKS)
            print(f"Configured repository-local {KEY} = {HOOKS}")
    except (OSError, subprocess.CalledProcessError) as error:
        print(f"ERROR: could not configure Git hooks: {error}", file=sys.stderr)
        return 2
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
