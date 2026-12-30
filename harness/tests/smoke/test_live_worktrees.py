"""The live smoke tier for the chunk-4 read verbs (plan §3.12, test 69).

Runs ONLY with ``HARNESS_SMOKE=1`` against the real repository, target
cache and gates — never in CI, never in the default suite. Asserts
structure only (the JSON envelope; the exit code), never green: a
violating or locked gate reports honestly.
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


def test_live_wt_status_reads_only(capsys: pytest.CaptureFixture[str]) -> None:
    code = main(["--json", "wt", "status"], seams=_seams())
    captured = capsys.readouterr()
    document = json.loads(captured.out)
    assert document["schema"] == "harness/wt/status"
    assert document["v"] == 1
    assert isinstance(document["count"], int)
    assert code == 0  # a read against the real repository; envelope + exit 0 only


def test_live_cache_status_reads_only(capsys: pytest.CaptureFixture[str]) -> None:
    code = main(["--json", "cache", "status"], seams=_seams())
    captured = capsys.readouterr()
    document = json.loads(captured.out)
    assert document["schema"] == "harness/cache/status"
    assert document["v"] == 1
    assert "target_root" in document
    assert "dirs" in document
    assert code == 0


def test_live_gates_status_reads_only(capsys: pytest.CaptureFixture[str]) -> None:
    code = main(["--json", "gates", "status"], seams=_seams())
    captured = capsys.readouterr()
    document = json.loads(captured.out)
    assert document["schema"] == "harness/gates/status"
    assert document["v"] == 1
    assert set(document) >= {"memory_gate", "quality_gates"}
    assert code == 0  # the parity law: a status query never refuses
