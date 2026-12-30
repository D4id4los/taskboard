"""The runner backend (stage-1 plan D4/B3) over the FakeRunner seam.

A supported tool (opencode run / zcode-cli) makes the model call with
its own credentials; the backend composes argv lists, extracts by the
configured keys, retries ``RunnerFailure`` under the bounded backoff,
and never retries a missing binary (``ProviderUnavailable``, no network
call).
"""

import json
from collections.abc import Sequence
from datetime import UTC, datetime
from pathlib import Path

import pytest
from conftest import RecordingSleeper

from harness.clock import FrozenClock
from harness.llm.client import LlmPolicy, Message, ProviderUnavailable
from harness.llm.runner_backend import (
    RunnerBackend,
    RunnerFailure,
    RunnerSpec,
    build_argv,
    parse_runner_output,
)
from harness.logstore import EventKind, EventStore, show_events
from harness.runner import FakeResult, FakeRunner, RunResult

_CLOCK = FrozenClock(datetime(2026, 12, 30, 8, 0, 0, tzinfo=UTC))
_MODEL = "lmstudio/qwen/qwen3-coder-30b"
_SPEC = RunnerSpec(
    command="opencode",
    argv_prefix=("run", "--format", "json"),
    argv_suffix=(),
    text_key="text",
    usage_key="usage",
    models=(_MODEL,),
)


def _backend(
    runner: FakeRunner,
    sleeper: RecordingSleeper,
    store: EventStore,
    *,
    spec: RunnerSpec = _SPEC,
    policy: LlmPolicy | None = None,
) -> RunnerBackend:
    return RunnerBackend(
        runner,
        spec,
        clock=_CLOCK,
        sleeper=sleeper,
        store=store,
        policy=policy,
    )


def _document_stdout(text: str = '{"ok": true}', usage: dict[str, int] | None = None) -> bytes:
    document: dict[str, object] = {"id": "call-1", "text": text}
    if usage is not None:
        document["usage"] = usage
    return (json.dumps(document) + "\n").encode()


# --- the argv law ---


def test_builds_argv_from_spec() -> None:
    argv = build_argv(_SPEC, "reply with json")
    assert argv == ["opencode", "run", "--format", "json", "reply with json"]


def test_model_flag_selects_the_model_before_the_prompt() -> None:
    # D4 extension (recorded): a runner that serves several models takes
    # the selection on its command line — opencode's --model flag (fact
    # 5) — inserted before the trailing positional prompt.
    spec = RunnerSpec(
        command="opencode",
        argv_prefix=("run", "--format", "json"),
        argv_suffix=(),
        model_flag=("--model",),
        text_key="text",
        usage_key="",
        models=("lmstudio/glm-4.7-flash",),
    )
    argv = build_argv(spec, "reply", model="lmstudio/glm-4.7-flash")
    assert argv == [
        "opencode",
        "run",
        "--format",
        "json",
        "--model",
        "lmstudio/glm-4.7-flash",
        "reply",
    ]
    # No model_flag (or no model): the selection is the tool's default.
    assert build_argv(_SPEC, "reply", model="whatever") == [
        "opencode",
        "run",
        "--format",
        "json",
        "reply",
    ]


def test_zcode_shape_takes_the_prompt_after_prompt_flag() -> None:
    spec = RunnerSpec(
        command="zcode-cli",
        argv_prefix=("--prompt",),
        argv_suffix=("--output-format", "json"),
        text_key="result",
        usage_key="usage",
        models=(),
    )
    assert build_argv(spec, "p") == [
        "zcode-cli",
        "--prompt",
        "p",
        "--output-format",
        "json",
    ]


# --- extraction by the configured keys ---


def test_extracts_text_by_configured_key(
    sleeper_recorder: RecordingSleeper, tmp_path: Path
) -> None:
    runner = FakeRunner([FakeResult(returncode=0, stdout=_document_stdout())])
    backend = _backend(runner, sleeper_recorder, EventStore(home=tmp_path / "home"))
    completion = backend.complete((Message(role="user", content="say ok"),), model=_MODEL)
    assert completion.text == '{"ok": true}'
    assert completion.finish_reason is None
    assert runner.calls == [["opencode", "run", "--format", "json", "say ok"]]


def test_usage_key_maps_to_token_usage(sleeper_recorder: RecordingSleeper, tmp_path: Path) -> None:
    runner = FakeRunner(
        [FakeResult(returncode=0, stdout=_document_stdout(usage={"total_tokens": 9}))]
    )
    backend = _backend(runner, sleeper_recorder, EventStore(home=tmp_path / "home"))
    completion = backend.complete((Message(role="user", content="say ok"),), model=_MODEL)
    assert completion.usage is not None
    assert completion.usage.total_tokens == 9
    assert completion.usage.prompt_tokens is None


def test_empty_usage_key_reads_no_usage(sleeper_recorder: RecordingSleeper, tmp_path: Path) -> None:
    spec = RunnerSpec(
        command="opencode",
        argv_prefix=(),
        argv_suffix=(),
        text_key="text",
        usage_key="",
        models=(),
    )
    runner = FakeRunner(
        [FakeResult(returncode=0, stdout=_document_stdout(usage={"total_tokens": 9}))]
    )
    backend = _backend(runner, sleeper_recorder, EventStore(home=tmp_path / "home"), spec=spec)
    completion = backend.complete((Message(role="user", content="say ok"),), model=_MODEL)
    assert completion.usage is None


_OPENCODE_SHAPE_LINES = (
    json.dumps(
        {
            "type": "step_start",
            "timestamp": 1798595168048,
            "sessionID": "ses_fixture",
            "part": {
                "id": "prt_start",
                "messageID": "msg_1",
                "sessionID": "ses_fixture",
                "type": "step-start",
            },
        }
    ),
    json.dumps(
        {
            "type": "text",
            "timestamp": 1798595168441,
            "sessionID": "ses_fixture",
            "part": {
                "id": "prt_text",
                "messageID": "msg_1",
                "sessionID": "ses_fixture",
                "type": "text",
                "text": '{"ok": true}',
                "time": {"start": 1798595168048},
            },
        }
    ),
    json.dumps(
        {
            "type": "step_finish",
            "timestamp": 1798595168441,
            "sessionID": "ses_fixture",
            "part": {
                "id": "prt_finish",
                "reason": "stop",
                "messageID": "msg_1",
                "sessionID": "ses_fixture",
                "type": "step-finish",
                "tokens": {"total": 12158, "input": 12135, "output": 6, "reasoning": 17},
                "cost": 0,
            },
        }
    ),
)


def test_measured_opencode_shape_extracts_text_and_tokens_by_dotted_key(
    sleeper_recorder: RecordingSleeper, tmp_path: Path
) -> None:
    # The live probe's measured shape (opencode 1.18.32, `--format json`):
    # the reply text lives at part.text on the text-type line, the token
    # accounting at part.tokens on the step-finish line — different lines,
    # so the last object CARRYING the configured key wins per key.
    spec = RunnerSpec(
        command="opencode",
        argv_prefix=("run", "--format", "json"),
        argv_suffix=(),
        model_flag=("--model",),
        text_key="part.text",
        usage_key="part.tokens",
        models=(),
    )
    stdout = ("\n".join(_OPENCODE_SHAPE_LINES) + "\n").encode()
    runner = FakeRunner([FakeResult(returncode=0, stdout=stdout)])
    backend = _backend(runner, sleeper_recorder, EventStore(home=tmp_path / "home"), spec=spec)
    completion = backend.complete((Message(role="user", content="say ok"),), model=_MODEL)
    assert completion.text == '{"ok": true}'
    assert completion.usage is not None
    # The tool's token names are input/output/total; the lenient wire
    # mapping reads the aliases.
    assert completion.usage.prompt_tokens == 12135
    assert completion.usage.completion_tokens == 6
    assert completion.usage.total_tokens == 12158


def test_dotted_key_resolves_through_mappings() -> None:
    stdout = json.dumps({"part": {"text": "nested"}}).encode()
    spec = RunnerSpec(
        command="opencode",
        argv_prefix=(),
        argv_suffix=(),
        text_key="part.text",
        usage_key="",
        models=(),
    )
    output = parse_runner_output(
        spec, RunResult(argv=("opencode",), returncode=0, stdout=stdout, stderr=b"")
    )
    assert output.text == "nested"


def test_last_json_line_wins(sleeper_recorder: RecordingSleeper, tmp_path: Path) -> None:
    lines = "\n".join(
        (
            json.dumps({"type": "event", "text": "partial"}),
            json.dumps({"type": "done", "text": '{"ok": true}'}),
        )
    )
    runner = FakeRunner([FakeResult(returncode=0, stdout=(lines + "\n").encode())])
    backend = _backend(runner, sleeper_recorder, EventStore(home=tmp_path / "home"))
    completion = backend.complete((Message(role="user", content="say ok"),), model=_MODEL)
    assert completion.text == '{"ok": true}'


def test_parse_runner_output_requires_the_text_key() -> None:
    result = RunResult(
        argv=("opencode", "run", "p"),
        returncode=0,
        stdout=json.dumps({"nope": 1}).encode(),
        stderr=b"",
    )
    with pytest.raises(RunnerFailure):
        parse_runner_output(_SPEC, result)


# --- the typed failure paths ---


def test_nonzero_exit_is_typed_runner_failure(
    sleeper_recorder: RecordingSleeper, tmp_path: Path
) -> None:
    # Five scripted failures: the default policy retries to its bound
    # before the typed exhaustion (the bound itself is pinned below).
    runner = FakeRunner([FakeResult(returncode=1, stdout=b"", stderr=b"boom") for _ in range(5)])
    backend = _backend(runner, sleeper_recorder, EventStore(home=tmp_path / "home"))
    with pytest.raises(RunnerFailure):
        backend.complete((Message(role="user", content="say ok"),), model=_MODEL)
    assert len(runner.calls) == 5


def test_unparsable_stdout_is_typed_runner_failure(
    sleeper_recorder: RecordingSleeper, tmp_path: Path
) -> None:
    runner = FakeRunner([FakeResult(returncode=0, stdout=b"plain human text\n") for _ in range(5)])
    backend = _backend(runner, sleeper_recorder, EventStore(home=tmp_path / "home"))
    with pytest.raises(RunnerFailure):
        backend.complete((Message(role="user", content="say ok"),), model=_MODEL)
    assert len(runner.calls) == 5


def test_runner_failure_retries_with_backoff_then_exhausts(
    sleeper_recorder: RecordingSleeper, tmp_path: Path
) -> None:
    runner = FakeRunner([FakeResult(returncode=1, stdout=b"") for _ in range(3)])
    backend = _backend(
        runner,
        sleeper_recorder,
        EventStore(home=tmp_path / "home"),
        policy=LlmPolicy(max_attempts=3),
    )
    with pytest.raises(RunnerFailure):
        backend.complete((Message(role="user", content="say ok"),), model=_MODEL)
    assert len(runner.calls) == 3
    assert sleeper_recorder.requested == [2.0, 4.0]


def test_missing_binary_is_provider_unavailable(
    sleeper_recorder: RecordingSleeper, tmp_path: Path
) -> None:
    class AbsentRunner:
        """A SubprocessRunner-shaped fake whose binary never starts."""

        def run(self, argv: Sequence[str], *, cwd: Path | None = None) -> RunResult:
            raise FileNotFoundError(2, "no such file or directory", "opencode")

    backend = RunnerBackend(
        AbsentRunner(),
        _SPEC,
        clock=_CLOCK,
        sleeper=sleeper_recorder,
        store=EventStore(home=tmp_path / "home"),
    )
    with pytest.raises(ProviderUnavailable):
        backend.complete((Message(role="user", content="say ok"),), model=_MODEL)
    assert sleeper_recorder.requested == []


# --- the event log ---


def test_runner_call_logs_llm_call_event(
    sleeper_recorder: RecordingSleeper, tmp_path: Path
) -> None:
    home = tmp_path / "home"
    runner = FakeRunner(
        [FakeResult(returncode=0, stdout=_document_stdout(usage={"total_tokens": 9}))]
    )
    backend = _backend(runner, sleeper_recorder, EventStore(home=home))
    backend.complete((Message(role="user", content="say ok"),), model=_MODEL)
    events = [event for event in show_events(home) if event.kind is EventKind.LLM_CALL]
    assert len(events) == 1
    assert events[0].data["backend"] == "opencode"
    usage_object = events[0].data["usage"]
    assert isinstance(usage_object, dict)
    assert usage_object["total_tokens"] == 9
