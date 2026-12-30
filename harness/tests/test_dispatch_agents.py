"""The agents layer (stage-1 plan §8, §10, §13 phase D; design §13).

The runners are pure over the injected :class:`ProcessSpawner`: tests
script the child's result and assert the argv, the env overlay, the
parsed :class:`AgentExit` and the transcript file. No test spawns a
real process; no wall clock is read.
"""

import json
from datetime import UTC, datetime
from pathlib import Path

import pytest

from harness.clock import FrozenClock
from harness.config import PROMPT_MAX_BYTES
from harness.dispatch.agents import (
    AgentExit,
    AgentRunner,
    FakeSpawner,
    OpencodeRunner,
    ProcessResult,
    RunnerUnconfigured,
    ZcodeRunner,
    load_zcode_config,
    opencode_spawn_argv,
    parse_opencode_events,
    parse_zcode_document,
    zcode_spawn_argv,
)
from harness.errors import Usage
from harness.llm.client import TokenUsage
from harness.logstore import EventKind, EventStore, show_events

_NOW = FrozenClock(datetime(2026, 12, 30, 12, 0, 0, tzinfo=UTC))
_WORKTREE = Path("/wt/taskboard-WT-dx-harness-dispatch")
_RUN_ID = "runabc123"
_MODEL = "zai-coding-plan/glm-5.3-flash"


def _spawn(
    runner: AgentRunner,
    prompt: str = "prompt",
    worktree: Path = _WORKTREE,
) -> AgentExit:
    """Spawn and wait: the typed exit of the scripted child."""
    handle = runner.spawn(
        prompt,
        worktree,
        stage=2,
        attempt=1,
        kind="implementer",
        model=_MODEL,
        variant="high",
        run_id=_RUN_ID,
    )
    return handle.wait()


def _resume(
    runner: AgentRunner, session_id: str, message: str, worktree: Path = _WORKTREE
) -> AgentExit:
    handle = runner.resume(
        session_id,
        message,
        worktree,
        stage=2,
        attempt=2,
        kind="implementer",
        model=_MODEL,
        variant="high",
        run_id=_RUN_ID,
    )
    return handle.wait()


def _opencode_runner(tmp_path: Path, spawner: FakeSpawner) -> OpencodeRunner:
    return OpencodeRunner(
        spawner=spawner,
        home=tmp_path,
        store=EventStore(home=tmp_path),
        clock=_NOW,
    )


def _zcode_config(home: Path) -> None:
    (home / "config.toml").write_text(
        '[zcode]\nelectron_path = "/opt/zcode/zcode"\n'
        'bundle_path = "/opt/zcode/resources/glm/zcode.cjs"\n'
        'data_dir = "/var/tmp/zcode-data"\n',
        encoding="utf-8",
    )


def _zcode_runner(tmp_path: Path, spawner: FakeSpawner) -> ZcodeRunner:
    _zcode_config(tmp_path)
    return ZcodeRunner(
        spawner=spawner,
        home=tmp_path,
        store=EventStore(home=tmp_path),
        clock=_NOW,
    )


def test_opencode_argv_uses_verified_flags_only() -> None:
    argv = opencode_spawn_argv(
        "the prompt body",
        _WORKTREE,
        agent_id="harness-implementer",
        model=_MODEL,
        variant="high",
        title="harness-implementer-runabc123",
    )
    assert argv == [
        "opencode",
        "run",
        "--format",
        "json",
        "--dir",
        str(_WORKTREE),
        "--agent",
        "harness-implementer",
        "--model",
        _MODEL,
        "--variant",
        "high",
        "--title",
        "harness-implementer-runabc123",
        "the prompt body",
    ]
    # The prompt rides as the trailing positional — never a shell string.
    assert argv[-1] == "the prompt body"


def test_opencode_parses_events_session_text_usage() -> None:
    lines = [
        json.dumps({"type": "session", "sessionID": "ses_abc"}),
        json.dumps({"type": "message", "part": {"type": "step-start"}}),
        json.dumps({"type": "message", "part": {"type": "text", "text": "all gates green"}}),
        json.dumps(
            {
                "type": "message",
                "part": {
                    "type": "step-finish",
                    "tokens": {"input": 120, "output": 45, "total": 165},
                },
            }
        ),
    ]
    session_id, final_text, usage = parse_opencode_events("\n".join(lines).encode())
    assert session_id == "ses_abc"
    assert final_text == "all gates green"
    assert usage == TokenUsage(prompt_tokens=120, completion_tokens=45, total_tokens=165)


def test_opencode_missing_usage_stores_null() -> None:
    lines = [
        json.dumps({"type": "session", "sessionID": "ses_xyz"}),
        json.dumps({"type": "message", "part": {"type": "text", "text": "done"}}),
    ]
    session_id, final_text, usage = parse_opencode_events("\n".join(lines).encode())
    assert session_id == "ses_xyz"
    assert final_text == "done"
    # The tolerance S2 recorded: a field the events do not carry is
    # stored as null and said so — never invented.
    assert usage is None


def test_opencode_error_event_is_a_failure(tmp_path: Path) -> None:
    error_line = json.dumps(
        {
            "type": "error",
            "timestamp": "2026-12-30T12:00:00Z",
            "sessionID": "ses_err",
            "error": {"name": "UnknownError", "data": {"message": "boom", "ref": "x"}},
        }
    )
    spawner = FakeSpawner([ProcessResult(returncode=1, stdout=error_line.encode())])
    runner = _opencode_runner(tmp_path, spawner)
    exit_ = _spawn(runner)
    assert exit_.exit_code == 1
    # The session id is carried even on the failure event (S2.4).
    assert exit_.session_id == "ses_err"


def test_opencode_spawn_writes_transcript_and_logs(tmp_path: Path) -> None:
    stdout = json.dumps(
        {"type": "message", "part": {"type": "text", "text": "the final text"}}
    ).encode()
    spawner = FakeSpawner([ProcessResult(returncode=0, stdout=stdout)])
    runner = _opencode_runner(tmp_path, spawner)
    exit_ = _spawn(runner, prompt="the whole prompt")
    assert exit_.final_text == "the final text"
    assert exit_.exit_code == 0
    assert exit_.transcript_path is not None
    transcript = Path(exit_.transcript_path)
    assert transcript == tmp_path / "runs" / _RUN_ID / "transcripts" / "2-1.txt"
    assert transcript.read_bytes() == stdout
    # The child ran in the run's worktree (D9).
    assert spawner.calls[0].cwd == _WORKTREE
    # P5: the spawn intent logged before, the exit after.
    kinds = [event.kind for event in show_events(tmp_path)]
    assert kinds == [EventKind.AGENT_SPAWN, EventKind.AGENT_EXIT]
    exit_event = show_events(tmp_path)[1]
    assert exit_event.data["exit_code"] == 0


def test_prompt_ceiling_refuses_before_spawn(tmp_path: Path) -> None:
    spawner = FakeSpawner([])
    runner = _opencode_runner(tmp_path, spawner)
    oversized = "x" * (PROMPT_MAX_BYTES + 1)
    with pytest.raises(Usage):
        _spawn(runner, prompt=oversized)
    assert spawner.calls == []
    with pytest.raises(Usage):
        _resume(runner, "ses_abc", oversized)
    assert spawner.calls == []


def test_zcode_argv_uses_the_pinned_flags() -> None:
    argv = zcode_spawn_argv(
        "the prompt body",
        _WORKTREE,
        electron_path=Path("/opt/zcode/zcode"),
        bundle_path=Path("/opt/zcode/resources/glm/zcode.cjs"),
    )
    assert argv == [
        "/opt/zcode/zcode",
        "/opt/zcode/resources/glm/zcode.cjs",
        "--prompt",
        "the prompt body",
        "--cwd",
        str(_WORKTREE),
        "--mode",
        "yolo",
        "--disallowed-tools",
        "AskUserQuestion EnterPlanMode ExitPlanMode",
        "--output-format",
        "json",
        "--no-color",
    ]


def test_zcode_env_overlay_is_the_isolation_contract(tmp_path: Path) -> None:
    stdout = json.dumps({"sessionId": "sess_1", "response": "r"}).encode()
    spawner = FakeSpawner([ProcessResult(returncode=0, stdout=stdout)])
    runner = _zcode_runner(tmp_path, spawner)
    _spawn(runner)
    env = dict(spawner.calls[0].env_overrides)
    data_dir = str(load_zcode_config(tmp_path).data_dir)
    assert env["ELECTRON_RUN_AS_NODE"] == "1"
    # The data-dir overlay is the tool's own isolation contract (D12):
    # exactly the four keys, the environment otherwise inherited.
    assert env == {
        "ELECTRON_RUN_AS_NODE": "1",
        "HOME": data_dir,
        "USERPROFILE": data_dir,
        "ZCODE_DATA_BASE_DIR": data_dir,
    }
    # The child ran in the run's worktree (D9).
    assert spawner.calls[0].cwd == _WORKTREE


def test_zcode_parses_single_json_document() -> None:
    document = json.dumps(
        {
            "sessionId": "sess_abc",
            "traceId": "t-1",
            "response": "the response text",
            "usage": {
                "inputTokens": 10,
                "outputTokens": 5,
                "totalTokens": 15,
                "cacheReadTokens": 0,
            },
            "eventCount": 3,
        }
    ).encode()
    session_id, final_text, usage = parse_zcode_document(document)
    assert session_id == "sess_abc"
    assert final_text == "the response text"
    assert usage == TokenUsage(prompt_tokens=10, completion_tokens=5, total_tokens=15)
    # The S1 caveat: a missing usage object stores null.
    session_id2, _text2, usage2 = parse_zcode_document(
        json.dumps({"sessionId": "sess_d", "response": "r"}).encode()
    )
    assert session_id2 == "sess_d"
    assert usage2 is None
    # And an unparseable document stores nulls (tolerant, never a raise).
    session_id3, text3, usage3 = parse_zcode_document(b"not json at all")
    assert session_id3 is None
    assert text3 is None
    assert usage3 is None


def test_zcode_unconfigured_refuses(tmp_path: Path) -> None:
    spawner = FakeSpawner([])
    runner = ZcodeRunner(
        spawner=spawner,
        home=tmp_path,  # no config.toml
        store=EventStore(home=tmp_path),
        clock=_NOW,
    )
    with pytest.raises(RunnerUnconfigured):
        _spawn(runner)
    assert spawner.calls == []


def test_resume_carries_session_and_landed_state(tmp_path: Path) -> None:
    spawner = FakeSpawner(
        [
            ProcessResult(returncode=0, stdout=b""),
            ProcessResult(returncode=0, stdout=b""),
        ]
    )
    runner = _opencode_runner(tmp_path, spawner)
    message = "<<<LANDED_STATE\nthe landed facts\nLANDED_STATE>>>"
    exit_ = _resume(runner, "ses_abc", message)
    assert exit_.exit_code == 0
    argv = spawner.calls[-1].argv
    assert "--session" in argv
    assert argv[argv.index("--session") + 1] == "ses_abc"
    assert argv[-1] == message
    # The zcode resume carries --resume <session> with the same data
    # dir overlay.
    zspawner = FakeSpawner([ProcessResult(returncode=0, stdout=b"{}")])
    zrunner = _zcode_runner(tmp_path, zspawner)
    _resume(zrunner, "sess_abc", message)
    zargv = zspawner.calls[-1].argv
    assert "--resume" in zargv
    assert zargv[zargv.index("--resume") + 1] == "sess_abc"
    zenv = dict(zspawner.calls[-1].env_overrides)
    assert zenv["ZCODE_DATA_BASE_DIR"] == str(load_zcode_config(tmp_path).data_dir)
