#!/usr/bin/env python3
"""Check the commit's Git index, not working tree versions of staged files."""

import json
import os
from pathlib import Path, PurePosixPath
import posixpath
import re
import subprocess
import sys
from urllib.parse import unquote, urlsplit


ROOT = Path(__file__).resolve().parents[1]
# Inherit Git's temporary index for path-limited commits but never fetch blobs.
ENV = {**os.environ, "GIT_NO_LAZY_FETCH": "1"}
DIFF = ("diff", "--cached", "--no-ext-diff", "--no-textconv")
REGULAR_FILE_MODES = {b"100644", b"100755"}
LOCAL_DIRS = {".issues", ".local"}
ENV_EXAMPLES = {".env.example", ".env.sample"}
LINK = re.compile(r"(?<!\\)\[[^\]\n]*\]\(\s*(?:<([^>\n]*)>|([^()\s]+))(?=[\s)])")
FENCE = re.compile(r"^ {0,3}(`{3,}|~{3,})(.*)$")
CODE = re.compile(r"(?<!`)(`+)(?!`).*?(?<!`)\1(?!`)")


def git(*args: str, capture: bool = True, check: bool = True) -> subprocess.CompletedProcess:
    return subprocess.run(["git", "-C", str(ROOT), *args], capture_output=capture,
                          check=check, env=ENV)


def nul_records(data: bytes) -> list[bytes]:
    return data.split(b"\0")[:-1]


def read_index() -> dict[str, tuple[bytes, str]]:
    files = {}
    for entry in nul_records(git("ls-files", "--stage", "-z").stdout):
        metadata, raw_name = entry.split(b"\t", 1)
        mode, oid, stage = metadata.split()
        if stage == b"0":
            files[os.fsdecode(raw_name)] = (mode, oid.decode("ascii"))
    return files


def local_only(path: PurePosixPath) -> bool:
    name = path.name.lower()
    return (
        bool(LOCAL_DIRS.intersection(path.parts))
        or (name == ".env" or name.startswith(".env.")) and name not in ENV_EXAMPLES
    )


def markdown_errors(path: str, text: str, tracked: set[str]) -> list[str]:
    errors = []
    fence = None
    for number, line in enumerate(text.splitlines(), 1):
        marker = FENCE.match(line)
        if fence:
            if marker and marker[1][0] == fence[0] and len(marker[1]) >= len(fence) and not marker[2].strip():
                fence = None
            continue
        if marker and (marker[1][0] == "~" or "`" not in marker[2]):
            fence = marker[1]
            continue
        visible = CODE.sub(lambda span: " " * len(span[0]), line)
        for match in LINK.finditer(visible):
            destination = match[1] if match[1] is not None else match[2]
            if destination.startswith(("/", "#")):
                continue
            prefix = f"{path!r}:{number}"
            try:
                target = urlsplit(destination)
            except ValueError:
                errors.append(f"{prefix}: invalid Markdown link {destination!r}")
                continue
            if target.scheme or target.netloc or not target.path:
                continue
            resolved = posixpath.normpath(posixpath.join(posixpath.dirname(path), unquote(target.path)))
            if resolved == ".." or resolved.startswith(("../", "/")):
                errors.append(f"{prefix}: relative link escapes the repository: {destination!r}")
            elif resolved not in tracked:
                errors.append(f"{prefix}: link target is not tracked or staged: {destination!r}")
    if fence:
        errors.append(f"{path!r}: unclosed Markdown code fence")
    return errors


def main() -> int:
    try:
        whitespace = git(*DIFF, "--check", "--", capture=False, check=False)
        files = read_index()
        tracked = set(files)
        tracked.update(parent.as_posix() for name in files for parent in PurePosixPath(name).parents)
        changed = nul_records(git(*DIFF, "--name-only", "--diff-filter=ACMRT", "-z", "--").stdout)
        errors = []
        for name in changed:
            path = os.fsdecode(name)
            parsed = PurePosixPath(path)
            if local_only(parsed):
                errors.append(f"{path!r}: local-only path cannot be committed")
                continue
            suffix = parsed.suffix.lower()
            mode, oid = files[path]
            if suffix not in {".json", ".md"} or mode not in REGULAR_FILE_MODES:
                continue
            contents = git("cat-file", "blob", oid).stdout
            try:
                text = contents.decode("utf-8-sig")
            except UnicodeDecodeError as error:
                errors.append(f"{path!r}: invalid UTF-8: {error}")
                continue
            if suffix == ".json":
                try:
                    json.loads(text, parse_constant=invalid_json_constant)
                except ValueError as error:
                    errors.append(f"{path!r}: invalid JSON: {error}")
            else:
                errors.extend(markdown_errors(path, text, tracked))
    except (KeyError, OSError, ValueError, subprocess.CalledProcessError) as error:
        print(f"ERROR: cannot validate Git's index: {error}", file=sys.stderr)
        return 2
    for error in errors:
        print(f"ERROR: {error}", file=sys.stderr)
    return int(bool(errors or whitespace.returncode))


def invalid_json_constant(value: str) -> None:
    raise ValueError(f"{value} is not a JSON value")


if __name__ == "__main__":
    raise SystemExit(main())
