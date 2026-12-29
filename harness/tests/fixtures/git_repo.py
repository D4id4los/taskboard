"""Real git in throwaway fixture repositories (design §15).

Two fixture idioms share this module. The commit-lint and commit-make
tests build a ``git init`` repository under ``tmp_path`` with a
deterministic identity and commit from message files with ``-F``
(never ``-m``). The worktree/cache tests build the
``tests/scripts/worktree-doctor-test.sh`` idiom: an upstream repo, a
clone wired to it through a local-path remote, and ``origin/main``
moved via ``update-ref`` so "the fetched tip" is test-controlled.
That fixture pair also carries the *fake* bytes of the scripts the
harness wraps: a test-controlled ``worktree-doctor.sh`` (exit code
the test picks) and the real ``target-dir-for-branch.sh`` copied in
verbatim, so the helper seam is exercised end-to-end without touching
the real repository. No network; the only git runs inside the fixture
repos' own object stores.
"""

import shutil
import subprocess
from collections.abc import Sequence
from pathlib import Path

import pytest

from harness.runner import RealRunner, RunResult

_RUNNER = RealRunner()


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


def git(*argv: str, cwd: Path | None = None, env: dict[str, str] | None = None) -> RunResult:
    """One fixture git call; a nonzero exit is a fixture bug, loud.
    ``env`` deltas ride an ``env(1)`` prefix (the package's own D15
    spelling), never a shell string."""
    prefix = ["git"] if cwd is None else ["git", "-C", str(cwd)]
    full = [*prefix, *argv]
    if env:
        full = ["env", *[f"{key}={value}" for key, value in env.items()], *full]
    result = _RUNNER.run(full)
    if result.returncode != 0:
        message = result.stderr.decode(errors="replace").strip()
        raise AssertionError(f"fixture git failed: {argv!r}: {message}")
    return result


def git_out(*argv: str, cwd: Path | None = None) -> str:
    return git(*argv, cwd=cwd).stdout.decode().strip()


def commit(repo: Path, message: str, files: dict[str, str] | None = None) -> str:
    """Commit ``files`` (path → text) into ``repo``; return the new sha."""
    for name, text in (files or {}).items():
        target = repo / name
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(text, encoding="utf-8")
        git("add", "--", name, cwd=repo)
    git("commit", "-q", "-m", message, cwd=repo)
    return git_out("rev-parse", "HEAD", cwd=repo)


def make_repo_pair(tmp_path: Path, *, doctor_exit: int | None = 0) -> tuple[Path, Path]:
    """``(upstream, main)`` — a repo pair whose ``origin/main`` moves
    independently of the clone's local ``main`` ref.

    ``origin`` is a local path remote (``git push`` works). The upstream
    carries ``scripts/worktree-doctor.sh`` whose body exits
    ``doctor_exit`` (the fake doctor; ``None`` plants no doctor file at
    all — the seam's show-failure case) and the real
    ``target-dir-for-branch.sh`` copied in verbatim.
    """
    upstream = tmp_path / "upstream"
    main = tmp_path / "main-checkout"
    upstream.mkdir()
    git("init", "-q", "--initial-branch=main", ".", cwd=upstream)
    git("config", "user.email", "test@example.invalid", cwd=upstream)
    git("config", "user.name", "test", cwd=upstream)
    # The upstream plays origin; pushes into its checked-out main must
    # land (a throwaway fixture — its working tree is never read).
    git("config", "receive.denyCurrentBranch", "ignore", cwd=upstream)
    scripts = upstream / "scripts"
    scripts.mkdir()
    if doctor_exit is not None:
        (scripts / "worktree-doctor.sh").write_text(
            f"#!/usr/bin/env bash\nexit {doctor_exit}\n", encoding="utf-8"
        )
        (scripts / "worktree-doctor.sh").chmod(0o755)
    helper_source = Path(__file__).resolve().parents[3] / "scripts" / "target-dir-for-branch.sh"
    if helper_source.exists():
        helper_target = scripts / "target-dir-for-branch.sh"
        shutil.copy(helper_source, helper_target)
        helper_target.chmod(0o755)
    (upstream / "seed").write_text("seed\n", encoding="utf-8")
    git("add", "-A", cwd=upstream)
    git("commit", "-q", "-m", "seed", cwd=upstream)
    git("clone", "-q", str(upstream), str(main), cwd=tmp_path)
    git("config", "user.email", "test@example.invalid", cwd=main)
    git("config", "user.name", "test", cwd=main)
    return upstream, main


def update_origin_main(main: Path, sha: str) -> None:
    """Move the fetched tip: ``origin/main`` is the clone's
    remote-tracking ref, so it moves in the clone (the doctor runs
    against the main checkout, not the upstream)."""
    git("update-ref", "refs/remotes/origin/main", sha, cwd=main)


def add_worktree(main: Path, branch: str, name: str, *, base: str = "origin/main") -> Path:
    """Register a real worktree under ``name`` off ``base`` — the
    explicit start-point spelling (AGENTS §8, #1185)."""
    path = main.parent / name
    git("worktree", "add", "-q", "-b", branch, str(path), base, cwd=main)
    return path
