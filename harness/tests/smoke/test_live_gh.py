"""The live smoke tier (design §15; the acceptance's live reads).

Runs ONLY with ``HARNESS_SMOKE=1`` against the real repository — never
in CI, never in the default suite. Asserts structure only (the JSON
envelope keys; the exit code in {0,1}), never green: R6 — a violating
repository exits 1 legitimately, which is the verb working.
"""

import json
import os

import pytest

from harness.cli import Seams, main
from harness.runner import RealRunner

pytestmark = pytest.mark.skipif(
    "HARNESS_SMOKE" not in os.environ,
    reason="live smoke runs only with HARNESS_SMOKE=1 (never CI)",
)


def _seams() -> Seams:
    return Seams(runner=RealRunner(), env=os.environ, isatty=False)


def test_live_issue_search_returns_rows(capsys: pytest.CaptureFixture[str]) -> None:
    code = main(["--json", "issue", "search", "worktree"], seams=_seams())
    captured = capsys.readouterr()
    document = json.loads(captured.out)
    assert document["schema"] == "harness/issue/search"
    assert document["v"] == 1
    assert code in {0, 1}


def test_live_labels_check_runs(capsys: pytest.CaptureFixture[str]) -> None:
    code = main(["--json", "issue", "labels-check", "--all"], seams=_seams())
    captured = capsys.readouterr()
    document = json.loads(captured.out)
    assert document["schema"] == "harness/issue/labels-check"
    assert document["v"] == 1
    assert code in {0, 1}
