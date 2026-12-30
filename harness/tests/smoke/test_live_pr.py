"""The live ``pr status`` smoke (D17) — never CI, never the default
suite.

Runs ONLY with ``HARNESS_SMOKE=1`` AND an open PR number in
``HARNESS_SMOKE_PR`` against the real repository. It is a read, and it
asserts structure only: the JSON envelope keys and the exit code in
{0,1,2,3} — never a verdict (R6's law: a red PR exits 1 legitimately,
which is the verb working).
"""

import json
import os

import pytest

from harness.cli import Seams, main
from harness.runner import RealRunner

pytestmark = pytest.mark.skipif(
    "HARNESS_SMOKE" not in os.environ or "HARNESS_SMOKE_PR" not in os.environ,
    reason="live pr smoke runs only with HARNESS_SMOKE=1 and HARNESS_SMOKE_PR set (never CI)",
)


def _seams() -> Seams:
    return Seams(runner=RealRunner(), env=os.environ, isatty=False)


def test_live_pr_status_is_a_read(capsys: pytest.CaptureFixture[str]) -> None:
    number = os.environ["HARNESS_SMOKE_PR"]
    code = main(["--json", "pr", "status", number], seams=_seams())
    captured = capsys.readouterr()
    document = json.loads(captured.out)
    assert document["schema"] == "harness/pr/status"
    assert document["v"] == 1
    assert code in {0, 1, 2, 3}
