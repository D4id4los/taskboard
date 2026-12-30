"""The stacked-PR fixture repositories and the pair-scripted runner
(stage-1 plan §3.1).

Real git in throwaway repos (design §15): an upstream, a clone wired to
it through the local-path remote, a landed feature branch
(``feat-a`` — its rebase-merge simulated by upstream cherry-picks, the
patch-equivalent rewrite ``gh pr merge --rebase`` produces) and a
branch stacked behind it (``stack-b``).

Every fixture commit pins its author/committer dates: the originals at
``_ORIGINAL_DATE``, the upstream rewrites at ``_LANDED_DATE`` — so the
rewrite is sha-distinct by construction, never by wall-clock luck (a
same-second run once made the cherry-picks sha-identical to the
originals and collapsed the whole scenario).

The verification pair (``cargo fmt`` + the memory-gated clippy) is
**always scripted** — the :class:`PairScriptedRunner` runs real ``git``
children and replays scripted results for the pair argv, so no test
compiles or formats anything (D7) while fetch/rebase/push run for real
against the local object stores. No network.
"""

from collections.abc import Sequence
from dataclasses import dataclass
from pathlib import Path

from fixtures.git_repo import git, git_out, make_repo_pair
from fixtures.recording import RecordingRunner
from harness.runner import FakeResult, FakeRunner, RunResult

#: The originals' pinned identity (author + committer).
_DATE_ORIGINAL = "2026-01-01T00:00:00+00:00"
#: The upstream rewrites' pinned identity — a different second from the
#: originals, so a rebase-merge is sha-distinct deterministically.
_DATE_LANDED = "2026-01-02T00:00:00+00:00"


@dataclass(frozen=True)
class StackFixture:
    """The fixture's paths and shas (the plan §3.1's catalogue)."""

    upstream: Path
    clone: Path
    a1: str
    a2: str
    b1: str
    b2: str
    rewritten_tip: str
    ahead: int


def _commit_at(repo: Path, message: str, files: dict[str, str], date: str) -> str:
    """Commit ``files`` (path → text) with the pinned identity; the sha
    is then a function of the fixture's data, not the wall clock."""
    for name, text in files.items():
        target = repo / name
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(text, encoding="utf-8")
        git("add", "--", name, cwd=repo)
    git(
        "commit",
        "-q",
        "-m",
        message,
        cwd=repo,
        env={"GIT_AUTHOR_DATE": date, "GIT_COMMITTER_DATE": date},
    )
    return git_out("rev-parse", "HEAD", cwd=repo)


def _cherry_pick_landed(repo: Path, shas: Sequence[str]) -> str:
    """The rebase-merge simulation (D3): upstream cherry-picks the
    landed branch's commits — the patch-equivalent rewrite
    ``gh pr merge --rebase`` produces, at the pinned ``_LANDED_DATE``."""
    git(
        "cherry-pick",
        *shas,
        cwd=repo,
        env={"GIT_AUTHOR_DATE": _DATE_LANDED, "GIT_COMMITTER_DATE": _DATE_LANDED},
    )
    return git_out("rev-parse", "HEAD", cwd=repo)


def _build_stacked_clone(tmp_path: Path) -> tuple[Path, Path, str, str, str, str]:
    """The shared base: upstream + clone, ``feat-a`` (A1, A2), ``stack-b``
    (B1, B2) stacked on it, ``stack-b`` pushed (the branch has a PR)."""
    upstream, clone = make_repo_pair(tmp_path)
    git("checkout", "-q", "-b", "feat-a", cwd=clone)
    a1 = _commit_at(clone, "feat(a): A1", {"a.txt": "a1\n"}, _DATE_ORIGINAL)
    a2 = _commit_at(clone, "feat(a): A2", {"a2.txt": "a2\n"}, _DATE_ORIGINAL)
    git("checkout", "-q", "-b", "stack-b", cwd=clone)
    b1 = _commit_at(clone, "feat(b): B1", {"b.txt": "b1\n"}, _DATE_ORIGINAL)
    b2 = _commit_at(clone, "feat(b): B2", {"b2.txt": "b2\n"}, _DATE_ORIGINAL)
    git("push", "-q", "origin", "stack-b", cwd=clone)
    return upstream, clone, a1, a2, b1, b2


def make_stack_fixture(tmp_path: Path) -> StackFixture:
    """Upstream + clone with ``feat-a`` landed upstream by rebase-merge
    (cherry-picked A1, A2) and ``stack-b`` stacked behind: ahead of
    ``origin/main`` by 4 (the two originals + the two own commits)."""
    upstream, clone, a1, a2, b1, b2 = _build_stacked_clone(tmp_path)
    rewritten_tip = _cherry_pick_landed(upstream, [a1, a2])
    git("fetch", "-q", "origin", "--prune", cwd=clone)
    ahead = int(git_out("rev-list", "--count", "origin/main..stack-b", cwd=clone))
    return StackFixture(
        upstream=upstream,
        clone=clone,
        a1=a1,
        a2=a2,
        b1=b1,
        b2=b2,
        rewritten_tip=rewritten_tip,
        ahead=ahead,
    )


def stack_conflict_fixture(tmp_path: Path) -> StackFixture:
    """The measured conflict shape (plan §3.1): the upstream's landed
    commits plus one independent commit appending to ``a.txt`` (what
    another landed PR is), and a stacked commit appending to ``a.txt``
    too — a stacked commit touching only its own files replays clean,
    which is why the fixture needs the shared-file edit on both sides."""
    upstream, clone, a1, a2, b1, b2 = _build_stacked_clone(tmp_path)
    _cherry_pick_landed(upstream, [a1, a2])
    _commit_at(
        clone, "feat(b): B3 stack-side a.txt edit", {"a.txt": "a1\nb3-stack\n"}, _DATE_ORIGINAL
    )
    c = _commit_at(
        upstream, "feat(c): independent a.txt edit", {"a.txt": "a1\nc-upstream\n"}, _DATE_LANDED
    )
    rewritten_tip = git_out("rev-parse", "main", cwd=upstream)
    assert rewritten_tip == c
    git("fetch", "-q", "origin", "--prune", cwd=clone)
    ahead = int(git_out("rev-list", "--count", "origin/main..stack-b", cwd=clone))
    return StackFixture(
        upstream=upstream,
        clone=clone,
        a1=a1,
        a2=a2,
        b1=b1,
        b2=b2,
        rewritten_tip=rewritten_tip,
        ahead=ahead,
    )


def landed(clone: Path, sha: str) -> str:
    """The fetch the verb runs (D2 row 4), for fixtures that must move
    ``origin/main`` before a second verb call; ``sha`` is the expected
    upstream tip (a fixture-misbuild fails loudly)."""
    git("fetch", "-q", "origin", "--prune", cwd=clone)
    fetched = git_out("rev-parse", "origin/main", cwd=clone)
    assert fetched == sha, "fixture fetch did not produce the expected origin/main"
    return fetched


def fully_landed(clone: Path, upstream: Path, b1: str, b2: str) -> str:
    """The fully-landed state of the stack fixture (plan §3.2 test 9):
    B1, B2 cherry-picked upstream too (their current shas fetched from
    the clone first), then the clone fetches; every stacked patch now
    has an upstream equivalent."""
    git("fetch", "-q", str(clone), "stack-b", cwd=upstream)
    git(
        "cherry-pick",
        b1,
        b2,
        cwd=upstream,
        env={"GIT_AUTHOR_DATE": _DATE_LANDED, "GIT_COMMITTER_DATE": _DATE_LANDED},
    )
    tip = git_out("rev-parse", "main", cwd=upstream)
    return landed(clone, tip)


class PairScriptedRunner(RecordingRunner):
    """Real ``git`` children; the verification pair is scripted, never
    executed (D7/the acceptance's letter): argv whose first element is
    ``cargo`` or a ``memory-gate.sh`` path replays the injected
    :class:`FakeRunner` results. ``calls`` observes the full order,
    ``cwds`` the pair's working directories."""

    def __init__(self, scripted: Sequence[FakeResult]) -> None:
        super().__init__()
        self._fake = FakeRunner(list(scripted))
        self.cwds: list[Path | None] = []

    @staticmethod
    def _is_pair_argv(argv: Sequence[str]) -> bool:
        first = str(argv[0]) if argv else ""
        return first == "cargo" or first.endswith("memory-gate.sh")

    def run(self, argv: Sequence[str], *, cwd: Path | None = None) -> RunResult:
        self.calls.append(list(argv))
        self.cwds.append(cwd)
        if self._is_pair_argv(argv):
            return self._fake.run(argv)
        return self._real.run(argv)
