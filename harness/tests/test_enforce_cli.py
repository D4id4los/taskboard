"""The ``harness enforce check`` verb wiring (stage-1 plan D1, Phase A).

The verb is the hook's entry point: exit 2 deny / 0 allow / 5 payload
error — the hook protocol's contract, pinned here at the CLI layer with
the real payload corpus. Typed assertions on the JSON documents and the
exit codes only; the deny reason on stderr is human-facing text, never
asserted.
"""

import json
import sys
from pathlib import Path

import pytest
from fixtures.hook_payloads import payload_bytes, pretooluse_bash, pretooluse_other

from harness.cli import VERBS, Seams, main
from harness.runner import FakeRunner

_ENFORCE_SCHEMA = "harness/enforce/check"


def _seams() -> Seams:
    return Seams(runner=FakeRunner([]), env={"HOME": "/home/operator"}, isatty=False)


def _run(argv: list[str], seams: Seams, capsys: pytest.CaptureFixture[str]) -> tuple[int, str, str]:
    code = main(argv, seams=seams)
    captured = capsys.readouterr()
    return code, captured.out, captured.err


def test_verb_table_carries_enforce_check() -> None:
    assert ("enforce", "check") in VERBS
    assert VERBS[("enforce", "check")].schema == _ENFORCE_SCHEMA


def test_enforce_check_denies_gh_payload_exit_2(
    tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    payload_file = tmp_path / "payload.json"
    payload_file.write_bytes(payload_bytes(pretooluse_bash("gh issue list")))
    code, out, _err = _run(
        ["--json", "enforce", "check", "--payload-file", str(payload_file)], _seams(), capsys
    )
    assert code == 2
    document = json.loads(out)
    assert document["schema"] == _ENFORCE_SCHEMA
    assert document["verdict"] == "Denied"
    assert document["rule"] == "gh"


def test_enforce_check_allows_harness_payload_exit_0(
    tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    payload_file = tmp_path / "payload.json"
    payload_file.write_bytes(payload_bytes(pretooluse_bash("harness issue rank")))
    code, out, _err = _run(
        ["--json", "enforce", "check", "--payload-file", str(payload_file)], _seams(), capsys
    )
    assert code == 0
    document = json.loads(out)
    assert document["verdict"] == "Allowed"


def test_enforce_check_allows_non_bash_tool_exit_0(
    tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    payload_file = tmp_path / "payload.json"
    payload_file.write_bytes(payload_bytes(pretooluse_other(tool="Read")))
    code, out, _err = _run(
        ["--json", "enforce", "check", "--payload-file", str(payload_file)], _seams(), capsys
    )
    assert code == 0
    document = json.loads(out)
    assert document["verdict"] == "Allowed"


def test_enforce_check_payload_error_is_tooling_exit_5(
    tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    payload_file = tmp_path / "payload.json"
    payload_file.write_bytes(b"{not json")
    code, out, _err = _run(
        ["--json", "enforce", "check", "--payload-file", str(payload_file)], _seams(), capsys
    )
    assert code == 5
    document = json.loads(out)
    assert document["schema"] == _ENFORCE_SCHEMA
    assert document["error"]["kind"] == "PayloadError"
    assert document["error"]["reason"] == "json_syntax"


def test_enforce_check_reads_stdin_without_flag(
    tmp_path: Path, capsys: pytest.CaptureFixture[str], monkeypatch: pytest.MonkeyPatch
) -> None:
    monkeypatch.setattr(
        sys,
        "stdin",
        type(
            "_FakeStdin",
            (),
            {"read": lambda self: json.dumps(pretooluse_bash("git push origin main"))},
        )(),
    )
    code, out, _err = _run(["--json", "enforce", "check"], _seams(), capsys)
    assert code == 2
    document = json.loads(out)
    assert document["verdict"] == "Denied"
    assert document["rule"] == "git push"


def test_enforce_check_human_mode_allow_prints_nothing(
    tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    # The hook's real path is human mode: an allow is 0 with NO output
    # (ZCode treats stdout output as potential decision JSON).
    payload_file = tmp_path / "payload.json"
    payload_file.write_bytes(payload_bytes(pretooluse_bash("git status")))
    code, out, _err = _run(
        ["enforce", "check", "--payload-file", str(payload_file)], _seams(), capsys
    )
    assert code == 0
    assert out == ""
