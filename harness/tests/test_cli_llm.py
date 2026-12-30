"""The chunk-7 verbs at the CLI layer (stage-1 plan D16/B9).

Every transport stays fake: the probe runs over an empty or
runner-configured provider file (the http rungs' fakes live in
``test_llm_probe.py``), and the propose happy path rides the
:class:`harness.runner.FakeRunner` through the runner backend — the
CLI passes ``seams.runner`` into the client factory, so no test
touches a subprocess or the network.
"""

import json
from pathlib import Path

import pytest

from harness.cli import VERBS, Seams, main
from harness.gh.issues import Issue
from harness.issues.store import connect, migrate, upsert_issues
from harness.logstore import EventKind, show_events
from harness.runner import FakeResult, FakeRunner

_REPO_ROOT = Path(__file__).resolve().parents[2]


def _opencode_stdout(text: str) -> bytes:
    """The live probe's measured opencode 1.18.32 ``--format json``
    shape: event lines; the reply at part.text, the tokens at
    part.tokens on the step-finish line."""
    lines = (
        json.dumps(
            {"type": "step_start", "sessionID": "ses", "part": {"id": "1", "type": "step-start"}}
        ),
        json.dumps(
            {
                "type": "text",
                "sessionID": "ses",
                "part": {"id": "2", "type": "text", "text": text},
            }
        ),
        json.dumps(
            {
                "type": "step_finish",
                "sessionID": "ses",
                "part": {
                    "id": "3",
                    "type": "step-finish",
                    "reason": "stop",
                    "tokens": {"total": 21, "input": 16, "output": 5},
                },
            }
        ),
    )
    return ("\n".join(lines) + "\n").encode()


_LIVE_PLAN = (
    _REPO_ROOT
    / ".artifacts"
    / "plans"
    / "2026-12-29-pipeline-harness-implementation-dispatch-plan.md"
)
_NOW = "2026-06-01T12:00:00Z"


def _seams(
    runner: FakeRunner | None = None,
    env: dict[str, str] | None = None,
) -> Seams:
    return Seams(
        runner=runner if runner is not None else FakeRunner([]),
        env=env if env is not None else {"HOME": "/home/operator"},
        isatty=False,
    )


def test_verb_table_extends_exact_set() -> None:
    # The exact-set assertion lives in test_cli.py (extended in place,
    # never weakened); this pins the four new rows' schemas at the
    # wiring table itself.
    for key, schema in (
        (("llm", "probe"), "harness/llm/probe"),
        (("plan", "propose"), "harness/plan/propose"),
        (("prompt", "build"), "harness/prompt/build"),
        (("prompt", "parse-report"), "harness/prompt/parse-report"),
    ):
        assert VERBS[key].schema == schema


def test_cli_prompt_build_human_mode_raw_text(capsys: pytest.CaptureFixture[str]) -> None:
    seams = _seams(env={"HARNESS_HOME": "/var/lib/taskboard-harness"})
    exit_code = main(
        ["prompt", "build", "--plan", str(_LIVE_PLAN), "--chunk", "7", "--stage", "1"],
        seams=seams,
    )
    out = capsys.readouterr().out
    assert exit_code == 0
    assert out.startswith("<<<DISCIPLINE\n")
    assert "<<<CHUNK_PROMPT\nYou are the stage-1 PLANNING agent for chunk 7" in out
    assert out.endswith("CHUNK_PROMPT>>>")


def test_cli_prompt_build_json_envelope(capsys: pytest.CaptureFixture[str]) -> None:
    seams = _seams(env={"HARNESS_HOME": "/var/lib/taskboard-harness"})
    exit_code = main(
        [
            "--json",
            "prompt",
            "build",
            "--plan",
            str(_LIVE_PLAN),
            "--chunk",
            "7",
            "--stage",
            "1",
        ],
        seams=seams,
    )
    document = json.loads(capsys.readouterr().out)
    assert exit_code == 0
    assert document["schema"] == "harness/prompt/build"
    assert document["v"] == 1
    assert [part["kind"] for part in document["parts"]] == ["DISCIPLINE", "CHUNK_PROMPT"]
    assert document["chars"] == len(document["prompt"])


def test_cli_prompt_build_log_writes_note_event(
    tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    home = tmp_path / "home"
    seams = _seams(env={"HARNESS_HOME": str(home)})
    exit_code = main(
        [
            "prompt",
            "build",
            "--plan",
            str(_LIVE_PLAN),
            "--chunk",
            "7",
            "--stage",
            "1",
            "--log",
        ],
        seams=seams,
    )
    assert exit_code == 0
    events = show_events(home)
    notes = [event for event in events if event.kind is EventKind.NOTE]
    assert len(notes) == 1
    # The assembled prompt is far over the spill bound: the payload
    # moves to the spill file, the line carries the reference.
    assert notes[0].payload_path is not None
    assert notes[0].payload_bytes is not None and notes[0].payload_bytes > 4096
    spilled = Path(notes[0].payload_path or "").read_text(encoding="utf-8")
    assert '"verb": "prompt_build"' in spilled


def test_cli_prompt_build_unreadable_plan_is_exit_5(
    tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    broken = tmp_path / "broken.md"
    broken.write_text("# no chunks\n", encoding="utf-8")
    seams = _seams(env={"HARNESS_HOME": str(tmp_path / "home")})
    exit_code = main(
        ["prompt", "build", "--plan", str(broken), "--chunk", "7", "--stage", "1"],
        seams=seams,
    )
    assert exit_code == 5


def _seed_propose_store(home: Path) -> None:
    conn = connect(home / "issues.db")
    migrate(conn)
    upsert_issues(
        conn,
        (
            Issue(
                number=101,
                title="issue 101",
                state="OPEN",
                created_at="2026-01-01T00:00:00Z",
                updated_at="2026-01-02T00:00:00Z",
                labels=("backlog", "bug", "p2", "effort:low", "scope:existing"),
                body="a body",
            ),
        ),
        fetched_at=_NOW,
    )
    conn.close()


_PROPOSAL_DOCUMENT = {
    "schema": "harness/plan/proposal",
    "v": 1,
    "notes": "one slice",
    "chunks": [
        {
            "id": "c1",
            "title": "the slice",
            "kind": "fix",
            "issues": [101],
            "depends_on": [],
            "effort": "low",
            "risks": "none recorded",
            "acceptance": ["it works"],
            "ux_journey": None,
        }
    ],
}


def test_cli_plan_propose_happy_path(tmp_path: Path, capsys: pytest.CaptureFixture[str]) -> None:
    home = tmp_path / "home"
    home.mkdir()
    _seed_propose_store(home)
    # Runner-only provider config: make_client prefers the http backend
    # when its table exists, and the tests must never open a connection.
    (home / "config.toml").write_text(
        'version = 1\n\n[runner.opencode]\nmodels = ["lmstudio/qwen3"]\n',
        encoding="utf-8",
    )
    document_stdout = _opencode_stdout(json.dumps(_PROPOSAL_DOCUMENT))
    runner = FakeRunner([FakeResult(returncode=0, stdout=document_stdout)])
    seams = _seams(runner=runner, env={"HARNESS_HOME": str(home)})
    exit_code = main(
        [
            "--json",
            "plan",
            "propose",
            "--out",
            str(tmp_path / "proposal"),
            "--now",
            _NOW,
        ],
        seams=seams,
    )
    document = json.loads(capsys.readouterr().out)
    assert exit_code == 0
    assert document["schema"] == "harness/plan/propose"
    assert document["chunk_count"] == 1
    assert (tmp_path / "proposal.json").is_file()
    assert (tmp_path / "proposal.md").is_file()
    # The runner backend rode the FakeRunner with the configured argv;
    # the prompt is the trailing positional.
    assert len(runner.calls) == 1
    argv = runner.calls[0]
    assert argv[:4] == ["opencode", "run", "--format", "json"]
    # The opencode default spec carries --model: the selection precedes
    # the trailing positional prompt.
    assert argv[4:6] == ["--model", "lmstudio/qwen3"]
    assert "dossier" in argv[6]


def test_cli_plan_propose_no_provider_exit_3(
    tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    seams = _seams(env={"HARNESS_HOME": str(tmp_path / "home")})
    exit_code = main(
        ["--json", "plan", "propose", "--out", str(tmp_path / "p"), "--now", _NOW],
        seams=seams,
    )
    document = json.loads(capsys.readouterr().out)
    assert exit_code == 3
    assert document["error"]["kind"] == "Refused"


def test_cli_plan_propose_rejected_exit_5(
    tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    home = tmp_path / "home"
    home.mkdir()
    _seed_propose_store(home)
    # Runner-only provider config: make_client prefers the http backend
    # when its table exists, and the tests must never open a connection.
    (home / "config.toml").write_text(
        'version = 1\n\n[runner.opencode]\nmodels = ["lmstudio/qwen3"]\n',
        encoding="utf-8",
    )
    garbage = _opencode_stdout("not json")
    runner = FakeRunner([FakeResult(returncode=0, stdout=garbage) for _ in range(2)])
    seams = _seams(runner=runner, env={"HARNESS_HOME": str(home)})
    exit_code = main(
        ["--json", "plan", "propose", "--out", str(tmp_path / "p"), "--now", _NOW],
        seams=seams,
    )
    document = json.loads(capsys.readouterr().out)
    assert exit_code == 5
    assert [attempt["attempt"] for attempt in document["rejected"]["attempts"]] == [1, 2]


def test_cli_llm_probe_exit_pending_on_unavailable(
    tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    home = tmp_path / "home"
    # No config.toml: every backend unconfigured → one unavailable row →
    # the verb's pending slot (exit 2), never a red.
    toplevel = tmp_path / "repo"
    toplevel.mkdir()
    runner = FakeRunner([FakeResult(returncode=0, stdout=(str(toplevel) + "\n").encode())])
    seams = _seams(runner=runner, env={"HARNESS_HOME": str(home)})
    exit_code = main(["--json", "llm", "probe"], seams=seams)
    document = json.loads(capsys.readouterr().out)
    assert exit_code == 2
    assert document["schema"] == "harness/llm/probe"
    assert document["verified"] == 0
    assert document["rows"][0]["outcome"] == "unavailable"
    assert document["rows"][0]["cause"] == "unconfigured"
    report = Path(document["report_path"])
    assert report.is_file()
    assert report.read_text(encoding="utf-8").startswith("# Harness LLM capability probe")


def test_cli_llm_probe_exit_ok_on_verified_runner(
    tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    home = tmp_path / "home"
    home.mkdir()
    # Runner-only provider config: make_client prefers the http backend
    # when its table exists, and the tests must never open a connection.
    (home / "config.toml").write_text(
        'version = 1\n\n[runner.opencode]\nmodels = ["lmstudio/qwen3"]\n',
        encoding="utf-8",
    )
    toplevel = tmp_path / "repo"
    toplevel.mkdir()
    document_stdout = _opencode_stdout('{"ok": true}')
    # Call 1: git rev-parse for the default report path; call 2: the probe.
    runner = FakeRunner(
        [
            FakeResult(returncode=0, stdout=(str(toplevel) + "\n").encode()),
            FakeResult(returncode=0, stdout=document_stdout),
        ]
    )
    seams = _seams(runner=runner, env={"HARNESS_HOME": str(home)})
    exit_code = main(["--json", "llm", "probe"], seams=seams)
    document = json.loads(capsys.readouterr().out)
    assert exit_code == 0
    assert document["verified"] == 1
    # Row 0 is the unconfigured http backend's row (the probe continues
    # with the remaining backends); row 1 is the runner probe.
    assert document["rows"][0]["outcome"] == "unavailable"
    assert document["rows"][0]["cause"] == "unconfigured"
    assert document["rows"][1]["outcome"] == "ok"
    assert document["rows"][1]["extractable"] is True
    assert document["rows"][1]["observed_fields"] == ["part", "sessionID", "type"]


def test_cli_prompt_parse_report_exit_codes(
    tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    fixtures = Path(__file__).resolve().parent / "fixtures" / "stage-reports"
    real = fixtures / "chunk-2-stage-3.md"
    malformed = (
        Path(__file__).resolve().parent / "fixtures" / "stage-reports-malformed" / "bad-status.md"
    )

    seams = _seams(env={"HARNESS_HOME": str(tmp_path / "home")})
    exit_code = main(["--json", "prompt", "parse-report", "--file", str(real)], seams=seams)
    document = json.loads(capsys.readouterr().out)
    assert exit_code == 0
    assert document["schema"] == "harness/prompt/parse-report"
    assert document["report"]["chunk"] == 2
    assert document["report"]["status"] == "done"

    exit_code = main(["--json", "prompt", "parse-report", "--file", str(malformed)], seams=seams)
    document = json.loads(capsys.readouterr().out)
    assert exit_code == 1
    assert document["error"]["kind"] == "ReportMalformed"
    assert document["error"]["field"] == "status"

    exit_code = main(["prompt", "parse-report", "--file", str(tmp_path / "absent.md")], seams=seams)
    assert exit_code == 4
