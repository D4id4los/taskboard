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


def test_live_issue_sync_then_rank(capsys: pytest.CaptureFixture[str]) -> None:
    # The acceptance's live smoke: sync the real repository, then rank.
    code = main(["--json", "issue", "sync"], seams=_seams())
    captured = capsys.readouterr()
    document = json.loads(captured.out)
    assert document["schema"] == "harness/issue/sync"
    assert document["v"] == 1
    assert code == 0
    code = main(["--json", "issue", "rank", "--top", "20"], seams=_seams())
    captured = capsys.readouterr()
    document = json.loads(captured.out)
    assert document["schema"] == "harness/issue/rank"
    assert document["v"] == 1
    assert code == 0


def test_live_issue_search_returns_rows(capsys: pytest.CaptureFixture[str]) -> None:
    # Store-backed search needs a seeded store: sync first (B10), then
    # the search itself stays in the {0, 1} window.
    code = main(["--json", "issue", "sync"], seams=_seams())
    capsys.readouterr()
    assert code == 0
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


def test_live_issue_sync_then_flaky_search(capsys: pytest.CaptureFixture[str]) -> None:
    # The chunk-10 acceptance's live read: the store-backed search over
    # the synced repository; structure only, never green.
    code = main(["--json", "issue", "sync"], seams=_seams())
    capsys.readouterr()
    assert code == 0
    code = main(["--json", "issue", "search", "flaky:"], seams=_seams())
    captured = capsys.readouterr()
    document = json.loads(captured.out)
    assert document["schema"] == "harness/issue/search"
    assert document["v"] == 1
    assert code in {0, 1}
