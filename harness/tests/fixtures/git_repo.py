"""Real git in throwaway fixture repositories (design §15).

The commit-lint and commit-make tests observe behaviour against real
git: a ``git init`` repository under ``tmp_path``, a deterministic
identity, and commits written from message files with ``-F`` (never
``-m``). No network; the only git inside the fixture repo's own object
store.
"""

import subprocess
from collections.abc import Sequence
from pathlib import Path

import pytest


def run_git(args: Sequence[str], cwd: Path) -> str:
    """One git child in the fixture repo; stdout as text. A nonzero
    child fails the test loudly (the fixture misbuilt, not the verb)."""
    completed = subprocess.run(["git", *args], cwd=cwd, check=True, capture_output=True, text=True)
    return completed.stdout


def init_repo(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> Path:
    """A fresh fixture repository on branch ``main`` with a pinned
    identity; the cwd is moved into it (git verbs inherit the cwd)."""
    repo = tmp_path / "repo"
    repo.mkdir()
    run_git(["init", "-b", "main"], cwd=repo)
    run_git(["config", "user.email", "agent@example.invalid"], cwd=repo)
    run_git(["config", "user.name", "Agent"], cwd=repo)
    run_git(["config", "commit.gpgsign", "false"], cwd=repo)
    monkeypatch.chdir(repo)
    return repo


def commit_file(repo: Path, messages_dir: Path, subject: str, body: str, filename: str) -> str:
    """Write ``filename`` with placeholder content and commit it with
    ``git commit -F``; returns the new HEAD sha."""
    message = messages_dir / "commit-msg.txt"
    message.write_text(f"{subject}\n\n{body}\n", encoding="utf-8")
    target = repo / filename
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_text("content\n", encoding="utf-8")
    run_git(["add", "--", filename], cwd=repo)
    run_git(["commit", "-F", str(message)], cwd=repo)
    return run_git(["rev-parse", "HEAD"], cwd=repo).strip()
