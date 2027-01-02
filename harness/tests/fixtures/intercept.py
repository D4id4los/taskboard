"""The intercepting runner: real children for git and ``env(1)``-style
wrappers; scripted results for the faked prefixes (``uv`` gate
children, ``gh`` reads/writes, the ``bash`` pr-watch children).

Composition over :class:`harness.runner.RealRunner` keeps the
Protocol's contravariant argv type. Scripted lists are consumed in call
order; a prefix that runs dry raises the fake runner's loud Tooling —
never a guessed success. An unscripted ``gh`` child is refused loudly
instead of delegating: ``gh`` is always the fake (design §15) — the
fall-through once reached the real binary, passing on an authenticated
dev box and failing CI on an unauthenticated runner (the 2026-12-31
incident, run 52817412183).
"""

from collections.abc import Callable, Sequence
from pathlib import Path

from harness.runner import FakeResult, RealRunner, RunResult


class _Lazy:
    """A scripted slot resolved at consumption time."""

    def __init__(self, factory: Callable[[], FakeResult]) -> None:
        self._factory = factory

    def pop(self, _index: int) -> FakeResult:
        return self._factory()


class _Always:
    """A scripted slot that never runs dry (script_always)."""

    def __init__(self, result: FakeResult) -> None:
        self._result = result

    def pop(self, _index: int) -> FakeResult:
        return self._result


#: What one prefix's script slot holds: a consumed-in-order queue (whose
#: entries may be lazy), or the exclusive always-slot. Both pop a
#: ``FakeResult`` by index, so ``run`` reads them uniformly.
_ScriptedEntry = FakeResult | _Lazy
_ScriptedQueue = list[_ScriptedEntry] | _Always


_StandingValue = FakeResult | _Lazy


class InterceptRunner:
    """Script-by-prefix delegation over the real subprocess seam."""

    def __init__(self) -> None:
        self._real = RealRunner()
        self.calls: list[list[str]] = []
        self.cwds: list[Path | None] = []
        self._scripted: dict[str, _ScriptedQueue] = {}
        self._standing: dict[tuple[str, ...], _StandingValue] = {}

    def standing(self, argv: Sequence[str], result: FakeResult) -> None:
        """Answer ``argv`` (exact match) with ``result`` on every call —
        a standing fact of the fake world (the repository's ruleset),
        served before and consumed by no prefix queue, so the queue's
        order models the other children only."""
        self._standing[tuple(argv)] = result

    def standing_lazy(self, argv: Sequence[str], factory: Callable[[], FakeResult]) -> None:
        """Answer ``argv`` (exact match) with ``factory()`` resolved at
        consumption time on every call (stage-1 chunk-4 plan D19): for
        standing facts whose answer must carry a worktree HEAD the run
        has not created yet."""
        self._standing[tuple(argv)] = _Lazy(factory)

    def script(self, prefix: str, results: Sequence[FakeResult]) -> None:
        """Script ``results`` for children whose ``argv[0]`` equals
        ``prefix`` (a path prefix keys the suite-gate child)."""
        queued: list[_ScriptedEntry] = list(results)
        self._scripted[prefix] = queued

    def script_always(self, prefix: str, result: FakeResult) -> None:
        """One repeated result for a prefix (never runs dry)."""
        self._scripted[prefix] = _Always(result)

    def _queue(self, prefix: str) -> list[_ScriptedEntry]:
        """The prefix's append queue: its plain list, else a fresh one.
        An always-slot is exclusive and loud — appends never silently
        discard it."""
        slot = self._scripted.get(prefix)
        if isinstance(slot, _Always):
            raise AssertionError(f"prefix {prefix!r} was scripted always; appends cannot extend it")
        if not isinstance(slot, list):
            fresh: list[_ScriptedEntry] = []
            self._scripted[prefix] = fresh
            return fresh
        return slot

    def append_script(self, prefix: str, result: FakeResult) -> None:
        """Append one result to a prefix's queue without resetting the
        consumption cursor (the world builders script incrementally)."""
        self._queue(prefix).append(result)

    def append_lazy(self, prefix: str, factory: Callable[[], FakeResult]) -> None:
        """Append a result resolved at consumption time — the fixture
        stand-in for facts that only exist once the run has created
        them (a worktree HEAD the scripted document must carry)."""
        self._queue(prefix).append(_Lazy(factory))

    def run(self, argv: Sequence[str], *, cwd: Path | None = None) -> RunResult:
        self.calls.append(list(argv))
        self.cwds.append(cwd)
        standing = self._standing.get(tuple(argv))
        if standing is not None:
            resolved = standing.pop(0) if isinstance(standing, _Lazy) else standing
            return RunResult(
                argv=tuple(argv),
                returncode=resolved.returncode,
                stdout=resolved.stdout,
                stderr=resolved.stderr,
            )
        scripted = self._scripted.get(argv[0])
        if scripted is not None:
            if not scripted:
                raise AssertionError(
                    f"intercept runner ran dry for prefix {argv[0]!r} at argv {argv!r}"
                )
            result = scripted.pop(0)
            if isinstance(result, _Lazy):
                result = result.pop(0)
            return RunResult(
                argv=tuple(argv),
                returncode=result.returncode,
                stdout=result.stdout,
                stderr=result.stderr,
            )
        if argv[0] == "gh":
            # The §15 law at the fixture layer. A raw AssertionError, not
            # a HarnessError: the CLI would map the latter to an exit
            # code and hide the leak from the test instead of failing it.
            raise AssertionError(
                f"unscripted gh child in tests: {argv!r} — gh is always"
                " the fake (design §15); script it with script()/"
                "script_always(), never fall through to the real binary"
            )
        return self._real.run(argv, cwd=cwd)
