# Opt-in local Git hooks

Solace follows [Ferox's hook layout](https://github.com/Astraive/Ferox/tree/main/.githooks), with checks for this repository's Rust and TypeScript workspace. Installing hooks is optional; these are not GitHub branch protections or server-side checks.

- **Pre-commit** checks staged whitespace and rejects staged local-only paths (`.issues/`, `.local/` and private `.env` variants). It checks staged JSON and Markdown as UTF-8. Ordinary inline relative Markdown targets must exist with the exact case in the index; fenced and inline code examples are ignored. The check does not resolve URLs, anchor fragments, reference-style Markdown links or links in unchanged files, and is not a secret scanner.
- **Commit message** checks `type(scope): message [TICKET-ID]`. The scope is lowercase kebab-case and a ticket suffix, when used, is uppercase and hyphenated. Use the real stable ticket ID for ticketed work, not a guessed one; standalone work does not need a suffix. The check validates syntax rather than querying GitHub. The hook requires a genuine human primary commit author. AI agents such as Claude, Codex, Grok, Copilot and ChatGPT may be credited as optional `Co-authored-by: Name <email>` trailers if they actually contributed, but not as the primary author. Genuine human co-authors are also permitted; malformed co-author trailers are rejected.

The authorship check reads Git's proposed author through `git var GIT_AUTHOR_IDENT`, including explicit `--author`, author environment overrides, and the retained author of an amended commit. It matches a finite list of known AI display names, exact service email addresses and selected GitHub bot handles (case-insensitive). It does not block an entire company's email domain, establish that an identity is truly human, or detect every AI identity. Ask a maintainer to review any legitimate identity collision; never change or impersonate an identity to evade a check. The hook neither changes the author nor rewrites a commit message.

```text
chore(git): add opt-in repository hooks
docs(sdk): describe the extension boundary
```

## Install, inspect or uninstall

Use Git and Python 3.10+ with a POSIX shell (Git Bash on Windows). Review the repo hooks before opting in: they execute scripts from the current checkout.

```sh
sh .githooks/install.sh
sh .githooks/install.sh --status
sh .githooks/install.sh --uninstall
```

The installer only writes the checkout's repository-local `core.hooksPath`. It refuses to replace another configured hook path or shadow files in Git's default hooks directory, ignoring Git's inactive `.sample` files. Uninstall only removes a single repository-local setting pointing to `.githooks`; other values or duplicates are left intact. Git worktrees share repository-local configuration, so other worktrees need the hook files too while this setting is enabled. Global hooks, author identity, and signing configuration remain unchanged.

## Run checks without installing

```sh
python3 scripts/check-repository.py
python3 scripts/check-conventions.py --title 'docs(sdk): describe the extension boundary'
python3 scripts/test-git-hooks.py -v
```

The checks read the staged index, not unstaged versions of files, and never fetch from the network, modify staged files, or rewrite messages. Tests create temporary Git repositories and a temporary local bare remote without touching your checkout's settings or any hosted repository.
