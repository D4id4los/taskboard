"""The intercepting runner: real children for git and ``env(1)``-style
wrappers; scripted results for the faked prefixes (``uv`` gate
children, ``gh`` reads/writes, the ``bash`` pr-watch children).

Composition over :class:`harness.runner.RealRunner` keeps the
Protocol's contravariant argv type. Scripted lists are consumed in call
order; a prefix that runs dry raises the fake runner's loud Tooling —
never a guessed success.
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


class InterceptRunner:
    """Script-by-prefix delegation over the real subprocess seam."""

    def __init__(self) -> None:
        self._real = RealRunner()
        self.calls: list[list[str]] = []
        self.cwds: list[Path | None] = []
        self._scripted: dict[str, list[FakeResult | _Lazy]] = {}

    def script(self, prefix: str, results: Sequence[FakeResult]) -> None:
        """Script ``results`` for children whose ``argv[0]`` equals
        ``prefix`` (a path prefix keys the suite-gate child)."""
        self._scripted[prefix] = list(results)

    def script_always(self, prefix: str, result: FakeResult) -> None:
        """One repeated result for a prefix (never runs dry)."""

        class _Always:
            def pop(self, _index: int) -> FakeResult:
                return result

        self._scripted[prefix] = _Always()  # type: ignore[assignment]

    def append_script(self, prefix: str, result: FakeResult) -> None:
        """Append one result to a prefix's queue without resetting the
        consumption cursor (the world builders script incrementally)."""
        self._scripted.setdefault(prefix, []).append(result)

    def append_lazy(self, prefix: str, factory: Callable[[], FakeResult]) -> None:
        """Append a result resolved at consumption time — the fixture
        stand-in for facts that only exist once the run has created
        them (a worktree HEAD the scripted document must carry)."""
        self._scripted.setdefault(prefix, []).append(_Lazy(factory))

    def run(self, argv: Sequence[str], *, cwd: Path | None = None) -> RunResult:
        self.calls.append(list(argv))
        self.cwds.append(cwd)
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
        return self._real.run(argv, cwd=cwd)
