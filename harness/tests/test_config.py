"""The project seam: path resolution (the duality fact) and HARNESS_HOME."""

from pathlib import Path

import pytest

from harness.config import (
    DEFAULT_LOOK_CADENCE_DAYS,
    REPOSITORY_SLUG,
    harness_home,
    issues_db_path,
    main_checkout,
    worktree_parent,
)
from harness.errors import Tooling
from harness.runner import FakeResult, FakeRunner


def _toplevel_runner(path: Path) -> FakeRunner:
    return FakeRunner([FakeResult(returncode=0, stdout=str(path).encode() + b"\n")])


def test_main_checkout_resolves_through_a_symlink(tmp_path: Path) -> None:
    # Design §1 fact 1 (the path duality): a checkout reached through a
    # symlink must resolve to its physical path.
    real = tmp_path / "real-repo"
    real.mkdir()
    link = tmp_path / "link"
    link.symlink_to(real, target_is_directory=True)
    assert main_checkout(_toplevel_runner(link)) == real.resolve()


def test_worktree_parent_is_the_resolved_parent(tmp_path: Path) -> None:
    checkout = tmp_path / "taskboard"
    checkout.mkdir()
    assert worktree_parent(_toplevel_runner(checkout)) == checkout.resolve().parent


def test_repository_slug_is_the_project_seam_constant() -> None:
    assert REPOSITORY_SLUG == "D4id4los/taskboard"


def test_harness_home_env_override_wins() -> None:
    assert harness_home({"HARNESS_HOME": "/h"}) == Path("/h")


def test_harness_home_xdg_state_default() -> None:
    env = {"XDG_STATE_HOME": "/xdg", "HOME": "/home/t"}
    assert harness_home(env) == Path("/xdg") / "taskboard-harness"


def test_harness_home_falls_under_home_when_xdg_unset() -> None:
    assert harness_home({"HOME": "/home/t"}) == (
        Path("/home/t") / ".local" / "state" / "taskboard-harness"
    )


def test_harness_home_without_any_base_is_a_typed_tooling_error() -> None:
    with pytest.raises(Tooling):
        harness_home({})


def test_issues_db_path_is_under_harness_home(tmp_path: Path) -> None:
    # Design §6's layout: the issue store lives at <harness_home>/issues.db,
    # outside the checkout (ruling Q6).
    assert issues_db_path({"HARNESS_HOME": str(tmp_path)}) == tmp_path / "issues.db"


def test_look_cadence_default_is_thirty_days() -> None:
    # Design §8's "now + 30 d (config)".
    assert DEFAULT_LOOK_CADENCE_DAYS == 30
