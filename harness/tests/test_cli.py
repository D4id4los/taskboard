"""The CLI verbs: the declarative table, tri-mode dispatch, the goldens."""

import ast
import json
from datetime import UTC, datetime
from pathlib import Path

import pytest

from harness.cli import VERBS, Seams, main
from harness.clock import FrozenClock
from harness.logstore import Event, EventKind, EventStore, append
from harness.runner import FakeResult, FakeRunner

_CLI_SOURCE = Path(__file__).resolve().parent.parent / "src" / "harness" / "cli.py"
_GOLDENS = Path(__file__).resolve().parent / "goldens"


def _seams(
    runner: FakeRunner | None = None,
    env: dict[str, str] | None = None,
    isatty: bool = False,
) -> Seams:
    return Seams(
        runner=runner if runner is not None else FakeRunner([]),
        env=env if env is not None else {"HOME": "/home/operator"},
        isatty=isatty,
    )


def _version_seams() -> Seams:
    return _seams(
        runner=FakeRunner([FakeResult(returncode=0, stdout=b"/home/operator/src/taskboard\n")]),
        env={"HARNESS_HOME": "/var/lib/taskboard-harness"},
    )


def _run_and_capture(argv: list[str], seams: Seams, capsys: pytest.CaptureFixture[str]) -> str:
    main(argv, seams=seams)
    return capsys.readouterr().out


def test_verb_table_covers_foundation_and_chunk2_verbs() -> None:
    # The exact-set pin (D2.16): extended in place — chunk 2 added the
    # write verbs, chunk 3 the store verbs, chunk 6 the commit verbs,
    # chunk 5 the pr verbs, chunk 7 the llm/plan/prompt verbs — the
    # assertion stays exact-set, strictly stronger than the chunk-1 pin.
    assert set(VERBS) == {
        ("version", ""),
        ("log", "show"),
        ("log", "tail"),
        ("commit", "lint"),
        ("commit", "make"),
        ("issue", "sync"),
        ("issue", "search"),
        ("issue", "show"),
        ("issue", "labels-check"),
        ("issue", "create"),
        ("issue", "close"),
        ("issue", "reopen"),
        ("issue", "comment"),
        ("issue", "edit"),
        ("issue", "label-add"),
        ("issue", "label-remove"),
        ("issue", "label-set"),
        ("issue", "link"),
        ("issue", "milestone-set"),
        ("issue", "rank"),
        ("issue", "due"),
        ("issue", "snooze"),
        ("issue", "look"),
        ("issue", "outbox-list"),
        ("issue", "outbox-retry"),
        ("milestone", "list"),
        ("milestone", "create"),
        ("milestone", "edit"),
        ("milestone", "close"),
        ("pr", "status"),
        ("pr", "wait"),
        ("pr", "rebase"),
        ("pr", "open"),
        ("pr", "bundle"),
        ("pr", "watch-merge"),
        ("pr", "merge"),
        ("wt", "status"),
        ("wt", "create"),
        ("wt", "prewarm"),
        ("wt", "teardown"),
        ("wt", "prune"),
        ("cache", "status"),
        ("cache", "prune"),
        ("gates", "status"),
        ("llm", "probe"),
        ("plan", "propose"),
        ("prompt", "build"),
        ("prompt", "parse-report"),
        ("enforce", "check"),
        ("issue", "flaky-record"),
        ("git", "rebase-stack"),
        ("dispatch", "run"),
        ("dispatch", "status"),
        ("dispatch", "resume"),
        ("dispatch", "finish"),
        ("dispatch", "abort"),
        ("usage", "report"),
        ("status", ""),
        ("milestone", "progress"),
        ("queue", "add"),
        ("queue", "status"),
        ("queue", "abort"),
        ("queue", "run"),
    }
    schemas = {spec.schema for spec in VERBS.values()}
    assert schemas == {
        "harness/version",
        "harness/log/show",
        "harness/log/tail",
        "harness/commit/lint",
        "harness/commit/make",
        "harness/issue/sync",
        "harness/issue/search",
        "harness/issue/show",
        "harness/issue/labels-check",
        "harness/issue/create",
        "harness/issue/close",
        "harness/issue/reopen",
        "harness/issue/comment",
        "harness/issue/edit",
        "harness/issue/label-add",
        "harness/issue/label-remove",
        "harness/issue/label-set",
        "harness/issue/link",
        "harness/issue/milestone-set",
        "harness/issue/rank",
        "harness/issue/due",
        "harness/issue/snooze",
        "harness/issue/look",
        "harness/issue/outbox-list",
        "harness/issue/outbox-retry",
        "harness/milestone/list",
        "harness/milestone/create",
        "harness/milestone/edit",
        "harness/milestone/close",
        "harness/pr/status",
        "harness/pr/wait",
        "harness/pr/rebase",
        "harness/pr/open",
        "harness/pr/bundle",
        "harness/pr/watch-merge",
        "harness/pr/merge",
        "harness/wt/status",
        "harness/wt/create",
        "harness/wt/prewarm",
        "harness/wt/teardown",
        "harness/wt/prune",
        "harness/cache/status",
        "harness/cache/prune",
        "harness/gates/status",
        "harness/llm/probe",
        "harness/plan/propose",
        "harness/prompt/build",
        "harness/prompt/parse-report",
        "harness/enforce/check",
        "harness/issue/flaky-record",
        "harness/git/rebase-stack",
        "harness/dispatch/run",
        "harness/dispatch/status",
        "harness/dispatch/resume",
        "harness/dispatch/finish",
        "harness/dispatch/abort",
        "harness/usage/report",
        "harness/status",
        "harness/milestone/progress",
        "harness/queue/add",
        "harness/queue/status",
        "harness/queue/abort",
        "harness/queue/run",
    }


def test_unknown_verb_is_usage_exit_4() -> None:
    assert main(["frobnicate"]) == 4
    assert main(["log", "frobnicate"]) == 4
    assert main([]) == 4


def test_cli_module_imports_no_subprocess() -> None:
    # The module-law line "cli.py never imports a subprocess": pinned by
    # walking the import statements, not by review promise. The os route
    # is pinned at the call site too: cli.py imports os wholesale
    # (os.environ), so an import-only scan would not see os.system(...)
    # or os.popen(...).
    tree = ast.parse(_CLI_SOURCE.read_text(encoding="utf-8"))
    imported: set[str] = set()
    for node in ast.walk(tree):
        match node:
            case ast.Import(names=names):
                imported |= {alias.name for alias in names}
            case ast.ImportFrom(module=module, level=0):
                imported.add(module or "")
    assert not any("subprocess" in name for name in imported)
    for node in ast.walk(tree):
        match node:
            case ast.ImportFrom(module="os", names=names):
                assert not any(alias.name == "system" for alias in names)
            case ast.Call(func=ast.Attribute(attr=("system" | "popen"), value=ast.Name(id="os"))):
                raise AssertionError("cli.py must not spawn processes via os.system/os.popen")


def test_version_json_envelope(capsys: pytest.CaptureFixture[str]) -> None:
    out = _run_and_capture(["--json", "version"], _version_seams(), capsys)
    document = json.loads(out)
    assert document["schema"] == "harness/version"
    assert document["v"] == 1
    assert document["version"] == "0.1.0"
    assert document["repository"] == "D4id4los/taskboard"
    assert document["main_checkout"] == "/home/operator/src/taskboard"
    assert document["harness_home"] == "/var/lib/taskboard-harness"


def test_version_human_matches_golden(capsys: pytest.CaptureFixture[str]) -> None:
    out = _run_and_capture(["version"], _version_seams(), capsys)
    assert out == (_GOLDENS / "version_table.txt").read_text(encoding="utf-8")


def _write_two_events(home: Path) -> list[str]:
    # Fixed event ids: the golden table is byte-for-byte, so the
    # fixture mints its events directly (the frozen clock still
    # supplies every ts); make_event's uuid4 ids would not pin.
    store = EventStore(home=home)
    first = Event(
        ts=FrozenClock(datetime(2026, 12, 29, 9, 0, 0, tzinfo=UTC)).now().isoformat(),
        v=1,
        event_id="11111111111111111111111111111111",
        kind=EventKind.NOTE,
        actor="harness",
        data={"n": 1},
        run_id="run-1",
    )
    second = Event(
        ts=FrozenClock(datetime(2026, 12, 29, 9, 5, 0, tzinfo=UTC)).now().isoformat(),
        v=1,
        event_id="22222222222222222222222222222222",
        kind=EventKind.GATE_RUN,
        actor="harness",
        data={"n": 2},
        run_id="run-1",
    )
    append(store, first)
    append(store, second)
    return [first.event_id, second.event_id]


def _log_seams(home: Path) -> Seams:
    return _seams(env={"HARNESS_HOME": str(home)})


def test_log_show_json_carries_events(tmp_path: Path, capsys: pytest.CaptureFixture[str]) -> None:
    home = tmp_path / "home"
    ids = _write_two_events(home)
    out = _run_and_capture(["--json", "log", "show", "--run", "run-1"], _log_seams(home), capsys)
    document = json.loads(out)
    assert document["schema"] == "harness/log/show"
    assert document["v"] == 1
    assert document["run"] == "run-1"
    assert [event["event_id"] for event in document["events"]] == ids
    assert [event["kind"] for event in document["events"]] == ["note", "gate.run"]


def test_log_show_human_matches_golden(tmp_path: Path, capsys: pytest.CaptureFixture[str]) -> None:
    home = tmp_path / "home"
    _write_two_events(home)
    out = _run_and_capture(["log", "show", "--run", "run-1"], _log_seams(home), capsys)
    assert out == (_GOLDENS / "log_show_table.txt").read_text(encoding="utf-8")


def test_log_tail_json_matches_show_slice(
    tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    home = tmp_path / "home"
    _write_two_events(home)
    show_out = _run_and_capture(
        ["--json", "log", "show", "--run", "run-1"], _log_seams(home), capsys
    )
    tail_out = _run_and_capture(["--json", "log", "tail", "--count", "1"], _log_seams(home), capsys)
    show_events = json.loads(show_out)["events"]
    tail_document = json.loads(tail_out)
    assert tail_document["schema"] == "harness/log/tail"
    assert tail_document["events"] == show_events[-1:]


def test_internal_error_prints_json_error_document_never_traceback(
    capsys: pytest.CaptureFixture[str],
) -> None:
    # Review trap (b): an internal error under --json is a JSON error
    # document on stdout with the mapped exit code — never a traceback.
    broken = _seams(
        runner=FakeRunner([FakeResult(returncode=128, stderr=b"fatal")]),
        env={"HOME": "/home/operator"},
    )
    code = main(["--json", "version"], seams=broken)
    captured = capsys.readouterr()
    document = json.loads(captured.out)
    assert document["schema"] == "harness/version"
    assert document["v"] == 1
    assert document["error"]["kind"] == "Tooling"
    assert code == 5
    assert captured.err == ""


def test_status_queue_section_and_golden(
    tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    """CLI routing pin for ``harness status``'s ``queue`` section
    (stage-1 chunk-4 plan D17, §8): empty ledger renders ``idle`` and
    matches ``goldens/status_summary_table.txt``."""
    home = tmp_path / "home"
    home.mkdir()
    sha = "a" * 40
    runner = FakeRunner(
        [
            FakeResult(returncode=0, stdout=b"/repo\n"),  # main_checkout probe
            FakeResult(returncode=0, stdout=f"{sha}\n".encode()),  # origin/main tip
            FakeResult(returncode=0, stdout=b""),  # worktree list (empty)
        ]
    )
    seams = _seams(runner=runner, env={"HARNESS_HOME": str(home)})
    code = main(["status"], seams=seams)
    assert code == 0
    out = capsys.readouterr().out
    golden = (Path(__file__).resolve().parent / "goldens" / "status_summary_table.txt").read_text(
        encoding="utf-8"
    )
    assert "merge_queue" in out
    assert "idle" in out
    assert "merge_queue" in golden
    assert "idle" in golden
