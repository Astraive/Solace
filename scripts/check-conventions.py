#!/usr/bin/env python3
"""Validate a Solace commit subject or pull request title without editing it."""

import argparse
from pathlib import Path
import re
import subprocess
import sys


COMMIT_TYPES = "feat|fix|docs|style|refactor|perf|test|build|ci|chore|revert"
SCOPE = r"[a-z0-9]+(?:-[a-z0-9]+)*"
SUBJECT = re.compile(rf"(?:{COMMIT_TYPES})\({SCOPE}\): (?P<message>\S(?:.*\S)?)")
TICKET = re.compile(r"\[[A-Z][A-Z0-9]*(?:-[A-Z0-9]+)+\]")
TAIL = re.compile(r"(?:^| )(?P<suffix>\[[^\[\]]+\]?)$")
IDENTIFIER = re.compile(r"[A-Za-z][A-Za-z0-9]*(?:[-_][A-Za-z0-9]*)+")
COAUTHOR = re.compile(r"^\s*co-authored-by\s*:\s*(?P<value>.*)$", re.IGNORECASE)
COAUTHOR_VALUE = re.compile(r"[^<>\s](?:[^<>]*[^<>\s])?[ \t]+<[^<>\s@]+@[^<>\s@]+>")
AUTHOR_IDENT = re.compile(r"(?P<name>.+) <(?P<email>[^<>]+)> -?\d+ [+-]\d{4}")
ROOT = Path(__file__).resolve().parents[1]

# Match explicit assistance identities, not arbitrary substrings or whole company domains.
AI_NAMES = {
    "ai agent", "ai assistant", "aider", "chatgpt", "chatgpt codex connector",
    "claude", "claude code", "codex", "codex cli", "copilot", "cursor agent",
    "devin", "gemini", "gemini cli", "gemini code assist", "github copilot",
    "google gemini", "grok", "openai chatgpt", "openai codex", "openai codex cli",
}
CLAUDE_MODEL = re.compile(r"claude (?:opus|sonnet|haiku)(?: \d+(?:\.\d+)*)?")
AI_EMAILS = {
    "noreply@anthropic.com", "claude@anthropic.com", "claude-code@anthropic.com",
    "chatgpt@openai.com", "codex@openai.com", "copilot@github.com", "grok@x.ai",
}
AI_GITHUB_LOGINS = {
    "chatgpt-codex-connector", "claude-code", "github-copilot",
    "gemini-code-assist", "gemini-cli", "cursor-agent",
}
AI_GITHUB_BOT_LOGINS = AI_GITHUB_LOGINS | {
    "aider", "claude", "codex", "copilot", "devin", "grok", "openai-codex",
}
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
        coauthor = COAUTHOR.match(line)
        if coauthor and not COAUTHOR_VALUE.fullmatch(coauthor["value"].strip()):
            errors.append(f"line {number}: Co-authored-by must be Name <email>")
    return errors


def is_known_ai_author(name: str, email: str) -> bool:
    name = re.sub(r"\s*\[bot\]\s*$", "", name.casefold().strip())
    name = re.sub(r"[ _-]+", " ", name)
    if name in AI_NAMES or CLAUDE_MODEL.fullmatch(name):
        return True
    email = email.casefold()
    if email in AI_EMAILS:
        return True
    login, _, domain = email.rpartition("@")
    if domain == "users.noreply.github.com":
        login = re.sub(r"^\d+\+", "", login)
        if login.endswith("[bot]"):
            return login.removesuffix("[bot]") in AI_GITHUB_BOT_LOGINS
        return login in AI_GITHUB_LOGINS
    return False


def proposed_author() -> tuple[str, str]:
    # Git supplies the effective author environment to commit-msg. Unlike
    # user.name/user.email, this also reflects --author, GIT_AUTHOR_* and amend.
    ident = subprocess.run(
        ["git", "-C", str(ROOT), "var", "GIT_AUTHOR_IDENT"],
        check=True, capture_output=True, encoding="utf-8",
    ).stdout.rstrip("\r\n")
    match = AUTHOR_IDENT.fullmatch(ident)
    if not match:
        raise ValueError("unrecognized Git author identity")
    return match["name"], match["email"]


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    source = parser.add_mutually_exclusive_group(required=True)
    source.add_argument("--message-file", type=Path)
    source.add_argument("--title")
    parser.add_argument("--check-author", action="store_true",
                        help="also check the effective Git author (commit-msg hook)")
    args = parser.parse_args()
    if args.check_author and args.message_file is None:
        parser.error("--check-author requires --message-file")
    try:
        text = args.title if args.title is not None else args.message_file.read_text(encoding="utf-8")
    except (OSError, UnicodeError) as error:
        print(f"ERROR: cannot read commit message: {error}", file=sys.stderr)
        return 2
    errors = validate(text, title_only=args.title is not None)
    if args.check_author:
        try:
            name, email = proposed_author()
        except (OSError, UnicodeError, ValueError, subprocess.CalledProcessError) as error:
            print(f"ERROR: cannot determine the proposed Git author: {error}", file=sys.stderr)
            return 2
        if is_known_ai_author(name, email):
            errors.append("AI primary author is not permitted; use a genuine human primary author "
                          "and optionally credit actual AI assistance with a Co-authored-by trailer")
    for error in errors:
        print(f"ERROR: {error}", file=sys.stderr)
    return int(bool(errors))


if __name__ == "__main__":
    raise SystemExit(main())
