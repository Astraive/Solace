#!/usr/bin/env python3
"""Validate a Solace commit subject or pull request title without editing it."""

import argparse
from pathlib import Path
import re
import sys


COMMIT_TYPES = "feat|fix|docs|style|refactor|perf|test|build|ci|chore|revert"
SCOPE = r"[a-z0-9]+(?:-[a-z0-9]+)*"
SUBJECT = re.compile(rf"(?:{COMMIT_TYPES})\({SCOPE}\): (?P<message>\S(?:.*\S)?)")
TICKET = re.compile(r"\[[A-Z][A-Z0-9]*(?:-[A-Z0-9]+)+\]")
TAIL = re.compile(r"(?:^| )(?P<suffix>\[[^\[\]]+\]?)$")
IDENTIFIER = re.compile(r"[A-Za-z][A-Za-z0-9]*(?:[-_][A-Za-z0-9]*)+")
COAUTHOR = re.compile(r"^\s*co-authored-by\s*:", re.IGNORECASE)
FORMAT = "type(scope): message [TICKET-ID] (ticket suffix optional)"


def validate(text: str, *, title_only: bool) -> list[str]:
    lines = text.splitlines()
    subject = SUBJECT.fullmatch(lines[0]) if lines else None
    errors = []
    if not subject or (title_only and lines != [text]):
        errors.append(f"subject must match {FORMAT}")
    else:
        message = subject["message"]
        tail = TAIL.search(message)
        if tail:
            suffix = tail["suffix"]
            inner = suffix[1:].removesuffix("]")
            ticket_like = IDENTIFIER.fullmatch(inner) and (
                inner == inner.upper() or any(character.isdecimal() for character in inner)
            )
            if ticket_like and (not TICKET.fullmatch(suffix) or suffix == message):
                errors.append(f"invalid ticket suffix or missing message; expected {FORMAT}")
    for number, line in enumerate(lines, 1):
        if COAUTHOR.match(line):
            errors.append(f"line {number}: Co-authored-by trailers are not permitted")
    return errors


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    source = parser.add_mutually_exclusive_group(required=True)
    source.add_argument("--message-file", type=Path)
    source.add_argument("--title")
    args = parser.parse_args()
    try:
        text = args.title if args.title is not None else args.message_file.read_text(encoding="utf-8")
    except (OSError, UnicodeError) as error:
        print(f"ERROR: cannot read commit message: {error}", file=sys.stderr)
        return 2
    errors = validate(text, title_only=args.title is not None)
    for error in errors:
        print(f"ERROR: {error}", file=sys.stderr)
    return int(bool(errors))


if __name__ == "__main__":
    raise SystemExit(main())
