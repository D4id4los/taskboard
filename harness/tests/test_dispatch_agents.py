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
    OPENCODE_CONFIG_CONTENT_ENV,
    OPENCODE_OUTPUT_TOKEN_MAX_ENV,
    AgentDeath,
    AgentDeathKind,
    AgentExit,
    AgentRunner,
    FakeSpawner,
    OpencodeRunner,
    ProcessResult,
    RunnerUnconfigured,
    ZcodeRunner,
    classify_opencode_death,
    load_zcode_config,
    opencode_env_overrides,
    opencode_spawn_argv,
    parse_opencode_events,
    parse_zcode_document,
    zcode_spawn_argv,
)
from harness.errors import Usage
from harness.llm.client import TokenUsage
from harness.llm.providers import OpencodeSettings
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


# --- the opencode env overlay (the [opencode] settings, #2514/#2515/#2518) ---


def test_opencode_env_overrides_empty_when_nothing_is_configured() -> None:
    assert opencode_env_overrides(OpencodeSettings(), _MODEL) == {}


def test_opencode_env_overrides_carry_the_output_cap_alone() -> None:
    overrides = opencode_env_overrides(OpencodeSettings(output_token_max=65536), _MODEL)
    assert overrides == {OPENCODE_OUTPUT_TOKEN_MAX_ENV: "65536"}


def test_opencode_env_overrides_carry_the_timeouts_for_the_spawns_provider() -> None:
    # The inline config names the spawn's own provider and the
    # milliseconds opencode reads; one timeout set leaves the other to
    # opencode's default (the key is absent, never null).
    both = opencode_env_overrides(
        OpencodeSettings(header_timeout_seconds=900, chunk_timeout_seconds=1800), _MODEL
    )
    assert both == {
        OPENCODE_CONFIG_CONTENT_ENV: json.dumps(
            {
                "provider": {
                    "zai-coding-plan": {
                        "options": {"headerTimeout": 900_000, "chunkTimeout": 1_800_000}
                    }
                }
            },
            sort_keys=True,
        )
    }
    header_only = opencode_env_overrides(
        OpencodeSettings(header_timeout_seconds=900), "other-provider/other-model"
    )
    assert json.loads(header_only[OPENCODE_CONFIG_CONTENT_ENV]) == {
        "provider": {"other-provider": {"options": {"headerTimeout": 900_000}}}
    }


def test_opencode_runner_spawn_and_resume_carry_the_overlay(tmp_path: Path) -> None:
    spawner = FakeSpawner(
        [ProcessResult(returncode=0, stdout=b""), ProcessResult(returncode=0, stdout=b"")]
    )
    runner = OpencodeRunner(
        spawner=spawner,
        home=tmp_path,
        store=EventStore(home=tmp_path),
        clock=_NOW,
        settings=OpencodeSettings(output_token_max=65536, header_timeout_seconds=900),
    )
    _spawn(runner)
    _resume(runner, "ses_resume", "continue")
    assert len(spawner.calls) == 2
    for call in spawner.calls:
        overrides = dict(call.env_overrides)
        assert overrides[OPENCODE_OUTPUT_TOKEN_MAX_ENV] == "65536"
        assert json.loads(overrides[OPENCODE_CONFIG_CONTENT_ENV]) == {
            "provider": {"zai-coding-plan": {"options": {"headerTimeout": 900_000}}}
        }


def test_opencode_runner_without_settings_spawns_with_an_empty_overlay(tmp_path: Path) -> None:
    spawner = FakeSpawner([ProcessResult(returncode=0, stdout=b"")])
    _spawn(_opencode_runner(tmp_path, spawner))
    assert spawner.calls[0].env_overrides == {}


# --- opencode death classification (stage-retry plan D1, #2514/#2518) ---


def _jsonl(*events: dict[str, object]) -> bytes:
    return ("\n".join(json.dumps(event) for event in events) + "\n").encode("utf-8")


def test_classify_output_cap_death() -> None:
    stream = _jsonl(
        {"type": "step_start", "sessionID": "ses_cap", "part": {"type": "step-start"}},
        {"type": "text", "sessionID": "ses_cap", "part": {"type": "text", "text": ""}},
        {
            "type": "step_finish",
            "sessionID": "ses_cap",
            "part": {
                "type": "step-finish",
                "reason": "length",
                "tokens": {
                    "total": 212892,
                    "input": 1052,
                    "output": 0,
                    "reasoning": 32000,
                },
            },
        },
    )
    death = classify_opencode_death(stream)
    assert isinstance(death, AgentDeath)
    assert death.kind is AgentDeathKind.OUTPUT_CAP
    assert isinstance(death.detail, str)
    assert death.detail != ""


def test_classify_provider_death() -> None:
    stream = _jsonl(
        {"type": "step_start", "sessionID": "ses_prov", "part": {"type": "step-start"}},
        {
            "type": "error",
            "sessionID": "ses_prov",
            "error": {
                "name": "APIError",
                "data": {
                    "message": "SSE read timed out",
                    "isRetryable": True,
                    "metadata": {"code": "ProviderResponseStreamError"},
                },
            },
        },
    )
    death = classify_opencode_death(stream)
    assert isinstance(death, AgentDeath)
    assert death.kind is AgentDeathKind.PROVIDER
    assert isinstance(death.detail, str)
    assert death.detail != ""


def test_classify_provider_death_by_code_prefix() -> None:
    stream = _jsonl(
        {"type": "step_start", "sessionID": "ses_hdr", "part": {"type": "step-start"}},
        {
            "type": "error",
            "sessionID": "ses_hdr",
            "error": {
                "name": "APIError",
                "data": {
                    "message": "header timed out",
                    "metadata": {"code": "ProviderHeaderTimeoutError"},
                },
            },
        },
    )
    death = classify_opencode_death(stream)
    assert isinstance(death, AgentDeath)
    assert death.kind is AgentDeathKind.PROVIDER


def test_classify_none_for_a_finished_turn() -> None:
    stream = _jsonl(
        {"type": "text", "sessionID": "ses_ok", "part": {"type": "text", "text": "done"}},
        {
            "type": "step_finish",
            "sessionID": "ses_ok",
            "part": {
                "type": "step-finish",
                "reason": "stop",
                "tokens": {"input": 100, "output": 20, "reasoning": 0},
            },
        },
    )
    assert classify_opencode_death(stream) is None


def test_classify_none_for_a_non_provider_error() -> None:
    stream = _jsonl(
        {"type": "step_start", "sessionID": "ses_err", "part": {"type": "step-start"}},
        {
            "type": "error",
            "sessionID": "ses_err",
            "error": {
                "name": "LocalError",
                "data": {
                    "message": "bad request",
                    "isRetryable": False,
                    "metadata": {"code": "ContextLengthExceeded"},
                },
            },
        },
    )
    assert classify_opencode_death(stream) is None


def test_classify_uses_the_streams_end() -> None:
    stream = _jsonl(
        {"type": "step_start", "sessionID": "ses_rec", "part": {"type": "step-start"}},
        {
            "type": "step_finish",
            "sessionID": "ses_rec",
            "part": {
                "type": "step-finish",
                "reason": "length",
                "tokens": {"input": 100, "output": 0, "reasoning": 32000},
            },
        },
        {"type": "step_start", "sessionID": "ses_rec", "part": {"type": "step-start"}},
        {
            "type": "step_finish",
            "sessionID": "ses_rec",
            "part": {
                "type": "step-finish",
                "reason": "stop",
                "tokens": {"input": 100, "output": 40, "reasoning": 0},
            },
        },
    )
    assert classify_opencode_death(stream) is None


def test_classify_empty_stream() -> None:
    assert classify_opencode_death(b"") is None
    assert classify_opencode_death(b"not json\n{broken\n[1, 2, 3]\n") is None


def test_opencode_runner_exit_carries_the_death(tmp_path: Path) -> None:
    cap_stream = _jsonl(
        {"type": "step_start", "sessionID": "ses_cap", "part": {"type": "step-start"}},
        {
            "type": "step_finish",
            "sessionID": "ses_cap",
            "part": {
                "type": "step-finish",
                "reason": "length",
                "tokens": {"total": 212892, "input": 1052, "output": 0, "reasoning": 32000},
            },
        },
    )
    finished_stream = _jsonl(
        {"type": "text", "sessionID": "ses_ok", "part": {"type": "text", "text": "done"}},
        {
            "type": "step_finish",
            "sessionID": "ses_ok",
            "part": {
                "type": "step-finish",
                "reason": "stop",
                "tokens": {"input": 100, "output": 20, "reasoning": 0},
            },
        },
    )
    spawner = FakeSpawner(
        [
            ProcessResult(returncode=0, stdout=cap_stream),
            ProcessResult(returncode=0, stdout=finished_stream),
        ]
    )
    runner = _opencode_runner(tmp_path, spawner)
    cap_exit = _spawn(runner)
    assert cap_exit.death is not None
    assert cap_exit.death.kind is AgentDeathKind.OUTPUT_CAP
    ok_exit = _resume(runner, "ses_ok", "continue")
    assert ok_exit.death is None
