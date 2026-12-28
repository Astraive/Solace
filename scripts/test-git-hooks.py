#!/usr/bin/env python3
"""Exercise Solace hook behavior with disposable Git repositories."""

import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest


SOURCE = Path(__file__).resolve().parents[1]


class HookTests(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory(prefix="solace hook fixtures ")
        self.addCleanup(temporary.cleanup)
        self.outer = Path(temporary.name)
        self.repo = self.outer / "checkout with spaces"
        self.repo.mkdir()
        self.env = {key: value for key, value in os.environ.items() if not key.startswith("GIT_")}
        self.env.update(
            GIT_CONFIG_GLOBAL=str(self.outer / "gitconfig"),
            GIT_CONFIG_NOSYSTEM="1",
            GIT_TEMPLATE_DIR=str(self.outer / "empty init template"),
        )
        Path(self.env["GIT_TEMPLATE_DIR"]).mkdir()
        self.git("init", "-q")
        self.git("config", "--local", "user.name", "Example Contributor")
        self.git("config", "--local", "user.email", "fixture@example.invalid")
        for directory in (".githooks", "scripts"):
            shutil.copytree(SOURCE / directory, self.repo / directory)
        for filename in (".gitattributes", ".gitignore"):
            path = SOURCE / filename
            if path.is_file():
                shutil.copy2(path, self.repo / filename)
        self.write("README.md", "# Fixture\n")
        self.git("commit", "-qm", "fixture without opt-in hooks")

    def run_cmd(self, *args, cwd=None, expected=0):
        result = subprocess.run(
            args, cwd=cwd or self.repo, env=self.env, capture_output=True,
            encoding="utf-8", errors="replace", timeout=20,
        )
        output = result.stdout + result.stderr
        self.assertEqual(result.returncode, expected, f"{args}:\n{output}")
        return output

    def git(self, *args, **kwargs):
        return self.run_cmd("git", *args, **kwargs)

    def install(self, *args, **kwargs):
        return self.run_cmd("sh", str(self.repo / ".githooks" / "install.sh"), *args, **kwargs)

    def write(self, path, content, *, stage=True):
        destination = self.repo / path
        destination.parent.mkdir(parents=True, exist_ok=True)
        destination.write_text(content, encoding="utf-8", newline="\n")
        if stage:
            self.git("add", "--", path)

    def commit(self, title="test(hooks): exercise the fixture", *args, **kwargs):
        return self.git("commit", "-m", title, *args, **kwargs)

    def test_opt_in_install_is_idempotent_and_uninstalls_only_its_setting(self):
        self.assertIn("not configured", self.install("--status"))
        self.assertIn(".githooks", self.install())
        self.assertIn("already configured", self.install())
        self.assertEqual(self.git("config", "--local", "--get-all", "core.hooksPath").splitlines(), [".githooks"])
        self.assertEqual(self.git("config", "--local", "--get", "user.name").strip(), "Example Contributor")
        self.install("--uninstall")
        self.install("--uninstall")
        self.git("config", "--local", "--get-all", "core.hooksPath", expected=1)

    def test_existing_local_and_global_configuration_is_preserved(self):
        self.git("config", "--global", "core.hooksPath", "global-hooks")
        self.assertIn("preserved", self.install(expected=1))
        self.git("config", "--local", "--get", "core.hooksPath", expected=1)
        self.git("config", "--local", "core.hooksPath", "local-hooks")
        self.assertIn("preserved", self.install(expected=1))
        self.install("--uninstall")
        self.assertEqual(self.git("config", "--local", "--get", "core.hooksPath").strip(), "local-hooks")
        self.assertEqual(self.git("config", "--global", "--get", "core.hooksPath").strip(), "global-hooks")

    def test_default_hook_files_are_not_shadowed(self):
        self.write(".git/hooks/pre-commit", "#!/bin/sh\nexit 0\n", stage=False)
        self.assertIn("default hook", self.install(expected=1))
        self.git("config", "--local", "--get", "core.hooksPath", expected=1)

    def test_ambiguous_local_values_are_never_uninstalled(self):
        self.git("config", "--local", "--add", "core.hooksPath", ".githooks")
        self.git("config", "--local", "--add", "core.hooksPath", ".githooks")
        self.assertIn("preserved", self.install("--uninstall"))
        self.assertEqual(
            self.git("config", "--local", "--get-all", "core.hooksPath").splitlines(),
            [".githooks", ".githooks"],
        )

    def test_commit_subject_rejects_malformed_scope_or_ticket(self):
        self.install()
        self.write("README.md", "# Conventional subject\n")
        for title in (
            "fix(SDK): preserve selection",
            "fix(sdk-): preserve selection",
            "fix(sdk--dom): preserve selection",
            "fix(sdk) : preserve selection",
            "fix(sdk):  preserve selection",
            "fix(sdk): preserve selection [sdk-001]",
            "fix(sdk): preserve selection [SDK_001]",
            "fix(sdk): preserve selection [SDK-001",
            "fix(sdk): [SDK-001]",
            "fix: unscoped",
        ):
            with self.subTest(title=title):
                self.assertIn("TICKET-ID", self.commit(title, expected=1))
        self.commit("fix(sdk): preserve selection [SDK-042]")

    def test_human_primary_accepts_ai_and_human_coauthors(self):
        self.install()
        self.write("README.md", "# Authored change\n")
        self.commit(
            "docs(sdk): describe selection",
            "-m", "Describe the implementation.",
            "-m", "Co-authored-by: Claude <noreply@anthropic.com>\n"
                  "Co-AuThOrEd-By: Someone Else <other@example.invalid>",
        )
        self.assertEqual(self.git("log", "-1", "--format=%an").strip(), "Example Contributor")
        message = self.git("log", "-1", "--format=%B")
        self.assertIn("Co-authored-by: Claude <noreply@anthropic.com>", message)
        self.assertIn("Co-AuThOrEd-By: Someone Else <other@example.invalid>", message)

    def test_malformed_coauthor_is_rejected_without_rewriting_message(self):
        self.install()
        self.write("README.md", "# Authored change\n")
        for trailer in (
            "Co-authored-by: Claude",
            "Co-authored-by: <noreply@anthropic.com>",
            "Co-authored-by: Claude <invalid>",
        ):
            with self.subTest(trailer=trailer):
                self.assertIn("Co-authored-by", self.commit(
                    "docs(sdk): describe selection", "-m", trailer, expected=1,
                ))
        self.commit("docs(sdk): describe selection [usage notes]")

    def test_known_ai_primary_from_config_is_rejected(self):
        self.install()
        self.write("README.md", "# Authorship check\n")
        for name in (
            "Claude", "Claude Code", "Codex", "OpenAI Codex", "Grok",
            "GitHub Copilot", "ChatGPT", "Gemini CLI",
        ):
            with self.subTest(name=name):
                self.git("config", "--local", "user.name", name)
                self.assertIn("AI primary author", self.commit(expected=1))
        self.git("config", "--local", "user.name", "Example Contributor")
        self.commit()

    def test_explicit_author_checks_known_names_and_agent_email_not_config(self):
        self.install()
        self.write("README.md", "# Authorship check\n")
        for author in (
            "CoDiX <noreply@anthropic.com>",
            "Claude Code <claude@example.invalid>",
            "Example Contributor <4242+chatgpt-codex-connector[bot]@users.noreply.github.com>",
            "Grok <grok@example.invalid>",
        ):
            with self.subTest(author=author):
                self.assertIn("AI primary author", self.commit(
                    "docs(sdk): update documentation", f"--author={author}", expected=1,
                ))
        self.commit(
            "docs(sdk): update documentation",
            "--author=Alice Claude <alice@openai.com>",
        )
        self.assertEqual(self.git("log", "-1", "--format=%an").strip(), "Alice Claude")

    def test_author_environment_is_used_and_not_mutated(self):
        self.install()
        self.write("README.md", "# Authorship check\n")
        self.env.update(GIT_AUTHOR_NAME="Codex", GIT_AUTHOR_EMAIL="codex@example.invalid")
        self.assertIn("AI primary author", self.commit(expected=1))
        self.assertEqual(self.git("config", "--local", "--get", "user.name").strip(), "Example Contributor")
        self.env.update(GIT_AUTHOR_NAME="Human Example", GIT_AUTHOR_EMAIL="human@example.invalid")
        self.commit()
        self.assertEqual(self.git("log", "-1", "--format=%an").strip(), "Human Example")

    def test_amend_uses_retained_actual_author_and_allows_human_reset(self):
        self.write("README.md", "# Historical fixture\n")
        self.git(
            "commit", "-m", "fixture before opt-in",
            "--author=Claude <noreply@anthropic.com>",
        )
        self.install()
        self.assertIn("AI primary author", self.commit(
            "docs(sdk): amend historical fixture", "--amend", expected=1,
        ))
        self.commit("docs(sdk): amend historical fixture", "--amend", "--reset-author")
        self.assertEqual(self.git("log", "-1", "--format=%an").strip(), "Example Contributor")

    def test_json_is_read_from_index_not_the_worktree(self):
        self.install()
        self.write("metadata.json", "{\n")
        self.write("metadata.json", '{"ready":true}\n', stage=False)
        self.assertIn("invalid JSON", self.commit(expected=1))
        self.git("add", "--", "metadata.json")
        self.write("metadata.json", "{ unstaged junk\n", stage=False)
        self.commit()
        self.assertEqual(self.git("show", "HEAD:metadata.json"), '{"ready":true}\n')

    def test_staged_whitespace_is_rejected(self):
        self.install()
        self.write("notes.txt", "staged trailing whitespace  \n")
        self.assertIn("trailing whitespace", self.commit(expected=1))

    def test_local_artifacts_fail_if_force_staged(self):
        self.install()
        self.write(".issues/unpublished.json", "{\n", stage=False)
        self.write(".env.local", "SECRET=placeholder\n", stage=False)
        self.git("add", "-f", "--", ".issues/unpublished.json", ".env.local")
        output = self.commit(expected=1)
        self.assertIn("local-only path", output)
        self.assertIn(".issues/unpublished.json", output)
        self.assertIn(".env.local", output)
        self.git("reset", "--", ".issues/unpublished.json", ".env.local")
        self.write(".env.example", "EXAMPLE=placeholder\n")
        self.commit()

    def test_relative_markdown_link_requires_exact_indexed_target(self):
        self.install()
        self.write("docs/Target Plan.md", "# Target\n", stage=False)
        self.write("docs/source.md", "# Source\n\n[Target](<target Plan.md>)\n")
        self.assertIn("link target is not tracked or staged", self.commit(expected=1))
        self.git("add", "--", "docs/Target Plan.md")
        self.assertIn("link target is not tracked or staged", self.commit(expected=1))
        self.write(
            "docs/source.md",
            "# Source\n\n[Target](Target%20Plan.md#target) and `[example](missing.md)`.\n"
            "\n~~~markdown\n[Example](not-a-file.md)\n~~~\n",
        )
        self.commit()

    def test_relative_link_cannot_escape_repository(self):
        self.install()
        self.write("docs/source.md", "# Source\n\n[Out](../../other.md)\n")
        self.assertIn("link escapes the repository", self.commit(expected=1))

    def test_unclosed_markdown_fence_is_rejected(self):
        self.install()
        self.write("README.md", "# Fixture\n\n```text\nunterminated\n")
        self.assertIn("unclosed Markdown code fence", self.commit(expected=1))

    def test_selected_commit_keeps_unrelated_staged_paths_and_survives_push(self):
        self.install()
        self.write("not-in-this-commit.json", "{\n")
        self.write("docs/é with spaces.md", "# Scoped commit\n")
        self.commit("docs(hooks): commit an explicit path", "--", "docs/é with spaces.md")
        bare = self.outer / "bare remote"
        self.run_cmd("git", "init", "--bare", "-q", str(bare))
        self.git("push", str(bare), "HEAD:refs/heads/main")
        self.assertEqual(
            self.run_cmd("git", "-C", str(bare), "show", "main:docs/é with spaces.md"),
            "# Scoped commit\n",
        )
        self.assertIn("not-in-this-commit.json", self.git("diff", "--cached", "--name-only"))

    def test_title_cli_checks_multiline_and_reserved_suffix(self):
        args = (sys.executable, str(SOURCE / "scripts" / "check-conventions.py"), "--title")
        self.run_cmd(*args, "chore(git): add local hooks")
        self.run_cmd(*args, "docs(sdk): clarify the extension API [SDK-042]")
        self.run_cmd(*args, "docs(sdk): clarify notes [on-call]")
        self.assertIn("TICKET-ID", self.run_cmd(*args, "docs(sdk): first\u2028second", expected=1))
        self.assertIn("TICKET-ID", self.run_cmd(*args, "docs(sdk): first\n", expected=1))


if __name__ == "__main__":
    unittest.main()
