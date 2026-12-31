"""The intercept runner's delegation contract (the CI incident of
2026-12-31, run 52817412183): real children for git and ``env(1)``-style
wrappers, scripted results for every faked prefix — and an UNSCRIPTED
``gh`` child is refused loudly, never delegated. ``gh`` is always the
fake (design §15): the old fall-through reached the real binary in two
CLI tests, passing on an authenticated dev box and failing CI on an
unauthenticated runner with a Transport the tests never scripted.
"""

import pytest
from fixtures.intercept import InterceptRunner


def test_unscripted_gh_is_refused_loudly() -> None:
    runner = InterceptRunner()
    with pytest.raises(AssertionError):
        runner.run(["gh", "pr", "list", "--repo", "D4id4los/taskboard", "--json", "number"])


def test_git_still_delegates_to_the_real_child() -> None:
    # The other half of the contract: the fixture repositories' real-git
    # fall-through keeps working (a version read touches no repo, no
    # network).
    runner = InterceptRunner()
    result = runner.run(["git", "--version"])
    assert result.returncode == 0
