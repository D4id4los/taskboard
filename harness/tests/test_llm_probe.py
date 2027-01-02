"""The capability probe (spike S3, stage-1 plan D15/B1) over fake seams.

Every transport is a fake (:class:`fixtures.http_poster.ScriptedPoster`,
:class:`harness.runner.FakeRunner`); latency is a ``FrozenClock``
difference; the probe never reads a credential store and never passes
an auth header. The provider configuration seam
(:func:`harness.llm.providers.load_provider_config`, D7) is tested here
too — the probe is its first consumer.
"""

import json
from datetime import UTC, date, datetime
from pathlib import Path

import pytest
from fixtures.http_poster import ScriptedPoster

from harness.clock import FrozenClock
from harness.errors import Refused
from harness.llm.client import CodingPlanEndpointRefused
from harness.llm.http_backend import HttpReply
from harness.llm.probe import probe, render_probe_report
from harness.llm.providers import (
    ConfigInvalid,
    ConfigUnsupported,
    OpencodeSettings,
    ProviderConfig,
    load_provider_config,
    runner_default_spec,
)
from harness.logstore import EventKind, EventStore, show_events
from harness.runner import FakeResult, FakeRunner

_CLOCK = FrozenClock(datetime(2026, 12, 30, 8, 0, 0, tzinfo=UTC))
_REPORT_DATE = date(2026, 12, 30)
_MODEL = "qwen/qwen3-coder-30b"
_RUNNER_MODEL = "lmstudio/qwen/qwen3-coder-30b"
_FULL_USAGE = {"prompt_tokens": 12, "completion_tokens": 5, "total_tokens": 17}

_GOLDENS = Path(__file__).resolve().parent / "goldens"


def _reply_body(
    text: str = '{"answer": "ok"}',
    usage: dict[str, int] | None = None,
    finish_reason: str = "stop",
) -> bytes:
    document: dict[str, object] = {
        "choices": [{"message": {"content": text}, "finish_reason": finish_reason}],
    }
    if usage is not None:
        document["usage"] = usage
    return json.dumps(document).encode()


# --- the provider configuration seam (D7) ---


def test_provider_config_absent_file_is_empty(tmp_path: Path) -> None:
    config = load_provider_config(env={"HARNESS_HOME": str(tmp_path)})
    assert config.http is None
    assert config.runners == {}
    assert config.roster_variants == {}


def test_provider_config_roster_table_overrides_named_kinds_only(tmp_path: Path) -> None:
    (tmp_path / "config.toml").write_text(
        'version = 1\n\n[roster]\nplanner = "medium"\nfixer = "low"\n',
        encoding="utf-8",
    )
    config = load_provider_config(env={"HARNESS_HOME": str(tmp_path)})
    assert config.roster_variants == {"planner": "medium", "fixer": "low"}


@pytest.mark.parametrize(
    "table",
    [
        '[roster]\nreviewer = "medium"\ncoach = "high"\n',  # not a stage kind
        '[roster]\nreviewer = "medium"\nfixer = 3\n',  # not a string
        '[roster]\nreviewer = ""\n',  # empty: `--variant ""` is not a variant
        'roster = "medium"\n',  # not a table
    ],
)
def test_provider_config_roster_table_malformed_is_invalid(tmp_path: Path, table: str) -> None:
    (tmp_path / "config.toml").write_text(f"version = 1\n\n{table}", encoding="utf-8")
    with pytest.raises(ConfigInvalid) as raised:
        load_provider_config(env={"HARNESS_HOME": str(tmp_path)})
    assert raised.value.table == "roster"


def test_provider_config_opencode_table_defaults_are_unset(tmp_path: Path) -> None:
    config = load_provider_config(env={"HARNESS_HOME": str(tmp_path)})
    assert config.opencode == OpencodeSettings()
    assert config.opencode.output_token_max is None


def test_provider_config_opencode_table_parses_the_three_keys(tmp_path: Path) -> None:
    (tmp_path / "config.toml").write_text(
        "version = 1\n\n[opencode]\noutput_token_max = 65536\n"
        "header_timeout_seconds = 900\nchunk_timeout_seconds = 1800\n",
        encoding="utf-8",
    )
    config = load_provider_config(env={"HARNESS_HOME": str(tmp_path)})
    assert config.opencode == OpencodeSettings(
        output_token_max=65536, header_timeout_seconds=900, chunk_timeout_seconds=1800
    )


@pytest.mark.parametrize(
    "table",
    [
        '[opencode]\nreasoning_effort = "low"\n',  # not a lever: unknown key
        "[opencode]\noutput_token_max = true\n",  # a bool is not a count
        "[opencode]\noutput_token_max = 65536.0\n",  # a float is not a count
        "[opencode]\noutput_token_max = 999\n",  # below the floor: a typo
        "[opencode]\nheader_timeout_seconds = 0\n",  # a zero timeout is not one
        'opencode = "medium"\n',  # not a table
    ],
)
def test_provider_config_opencode_table_malformed_is_invalid(tmp_path: Path, table: str) -> None:
    (tmp_path / "config.toml").write_text(f"version = 1\n\n{table}", encoding="utf-8")
    with pytest.raises(ConfigInvalid) as raised:
        load_provider_config(env={"HARNESS_HOME": str(tmp_path)})
    assert raised.value.table == "opencode"


def test_provider_config_bad_version_is_config_unsupported(tmp_path: Path) -> None:
    (tmp_path / "config.toml").write_text("version = 2\n", encoding="utf-8")
    with pytest.raises(ConfigUnsupported):
        load_provider_config(env={"HARNESS_HOME": str(tmp_path)})


def test_provider_config_http_table_without_base_url_is_invalid(tmp_path: Path) -> None:
    (tmp_path / "config.toml").write_text('version = 1\n\n[http]\nmodel = "m"\n', encoding="utf-8")
    with pytest.raises(ConfigInvalid):
        load_provider_config(env={"HARNESS_HOME": str(tmp_path)})


def test_provider_config_refuses_coding_plan_base_url_at_load(tmp_path: Path) -> None:
    (tmp_path / "config.toml").write_text(
        'version = 1\n\n[http]\nbase_url = "https://api.z.ai/api/anthropic"\n',
        encoding="utf-8",
    )
    with pytest.raises(CodingPlanEndpointRefused):
        load_provider_config(env={"HARNESS_HOME": str(tmp_path)})


def test_provider_config_key_file_must_exist_with_owner_only_mode(tmp_path: Path) -> None:
    missing = tmp_path / "absent.env"
    (tmp_path / "config.toml").write_text(
        f'version = 1\n\n[http]\nbase_url = "http://127.0.0.1:1234/v1"\nkey_file = "{missing}"\n',
        encoding="utf-8",
    )
    with pytest.raises(Refused):
        load_provider_config(env={"HARNESS_HOME": str(tmp_path)})

    world_readable = tmp_path / "key.env"
    world_readable.write_text("k\n", encoding="utf-8")
    world_readable.chmod(0o644)
    (tmp_path / "config.toml").write_text(
        "version = 1\n\n[http]\n"
        'base_url = "http://127.0.0.1:1234/v1"\n'
        f'key_file = "{world_readable}"\n',
        encoding="utf-8",
    )
    with pytest.raises(Refused):
        load_provider_config(env={"HARNESS_HOME": str(tmp_path)})


def test_provider_config_runner_defaults_fill_documented_shape(tmp_path: Path) -> None:
    (tmp_path / "config.toml").write_text(
        "version = 1\n\n[http]\n"
        'base_url = "http://127.0.0.1:1234/v1"\n\n'
        "[runner.opencode]\n"
        f'models = ["{_RUNNER_MODEL}"]\n',
        encoding="utf-8",
    )
    config = load_provider_config(env={"HARNESS_HOME": str(tmp_path)})
    spec = config.runners["opencode"]
    default = runner_default_spec("opencode")
    assert spec.command == default.command
    assert spec.argv_prefix == default.argv_prefix
    assert spec.argv_suffix == default.argv_suffix
    assert spec.models == (_RUNNER_MODEL,)


# --- the probe over the fake seams (B1) ---


def _probe_store(tmp_path: Path) -> EventStore:
    return EventStore(home=tmp_path / "home")


def test_unconfigured_backend_rows_are_unavailable(tmp_path: Path) -> None:
    config = load_provider_config(env={"HARNESS_HOME": str(tmp_path)})
    result = probe(
        config,
        clock=_CLOCK,
        http_poster=ScriptedPoster(),
        runner=FakeRunner([]),
        store_home=tmp_path / "home",
    )
    assert len(result.rows) == 1
    assert result.rows[0].outcome == "unavailable"
    assert result.rows[0].cause == "unconfigured"
    assert result.verified_count == 0


def test_http_rungs_recorded(tmp_path: Path) -> None:
    poster = ScriptedPoster(
        scripted=[
            _reply(200, _reply_body()),
            _reply(200, _reply_body()),
            _reply(200, _reply_body()),
            _reply(200, _reply_body()),
        ]
    )
    config = load_provider_config(env=_env_with_http(tmp_path))
    result = probe(
        config,
        clock=_CLOCK,
        http_poster=poster,
        runner=FakeRunner([]),
        store_home=tmp_path / "home",
    )
    assert [row.rung for row in result.rows] == [
        "plain",
        "json_object",
        "json_schema",
        "tool_call",
    ]
    assert all(row.outcome == "ok" for row in result.rows)
    assert all(row.status == 200 for row in result.rows)
    assert all(row.extractable is True for row in result.rows)
    assert len(poster.calls) == 4
    assert result.verified_count == 4


def test_usage_fields_recorded_from_response(tmp_path: Path) -> None:
    full = {"prompt_tokens": 12, "completion_tokens": 5, "total_tokens": 17}
    poster = ScriptedPoster(
        scripted=[
            _reply(200, _reply_body(usage=full)),
            _reply(200, _reply_body(usage={"prompt_tokens": 12})),
            _reply(200, _reply_body()),
            _reply(200, _reply_body(usage=full)),
        ]
    )
    config = load_provider_config(env=_env_with_http(tmp_path))
    result = probe(
        config,
        clock=_CLOCK,
        http_poster=poster,
        runner=FakeRunner([]),
        store_home=tmp_path / "home",
    )
    # plain rung: full usage object
    assert result.rows[0].usage_present is True
    assert result.rows[0].usage_fields["prompt_tokens"] == 12
    assert result.rows[0].usage_fields["total_tokens"] == 17
    # json_object rung: partial usage object — absent fields read as None
    assert result.rows[1].usage_fields["completion_tokens"] is None
    assert result.rows[1].usage_fields["prompt_tokens"] == 12
    # json_schema rung: no usage key at all
    assert result.rows[2].usage_present is False
    assert result.rows[2].usage_fields["total_tokens"] is None


def test_latency_from_injected_clock(tmp_path: Path) -> None:
    poster = ScriptedPoster(scripted=[_reply(200, _reply_body()) for _ in range(4)])
    config = load_provider_config(env=_env_with_http(tmp_path))
    result = probe(
        config,
        clock=_CLOCK,
        http_poster=poster,
        runner=FakeRunner([]),
        store_home=tmp_path / "home",
    )
    assert all(row.latency_seconds == 0.0 for row in result.rows)


def _opencode_stdout(text: str = '{"ok": true}') -> bytes:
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


def test_runner_probe_records_observed_fields(tmp_path: Path) -> None:
    runner = FakeRunner([FakeResult(returncode=0, stdout=_opencode_stdout())])
    config = _config_with_opencode_runner(tmp_path)
    result = probe(
        config,
        clock=_CLOCK,
        http_poster=ScriptedPoster(),
        runner=runner,
        store_home=tmp_path / "home",
    )
    assert len(result.rows) == 1
    row = result.rows[0]
    assert row.backend == "opencode"
    assert row.model == _RUNNER_MODEL
    assert row.outcome == "ok"
    assert row.extractable is True
    # The last event line's top-level keys — the observed-fields
    # evidence the report records.
    assert row.observed_fields == ("part", "sessionID", "type")
    assert row.usage_present is True
    assert row.usage_fields["prompt_tokens"] == 16
    assert runner.calls and all(argv[:2] == ["opencode", "run"] for argv in runner.calls)
    assert result.verified_count == 1


def test_unreachable_server_is_provider_unavailable_row_and_exit_pending(
    tmp_path: Path,
) -> None:
    poster = ScriptedPoster(scripted=[OSError("refused") for _ in range(4)])
    config = load_provider_config(env=_env_with_http(tmp_path))
    result = probe(
        config,
        clock=_CLOCK,
        http_poster=poster,
        runner=FakeRunner([]),
        store_home=tmp_path / "home",
    )
    assert len(result.rows) == 4
    assert all(row.outcome == "unavailable" for row in result.rows)
    assert all(row.cause == "os_error" for row in result.rows)
    assert result.verified_count == 0


def test_probe_never_passes_a_key(tmp_path: Path) -> None:
    poster = ScriptedPoster(scripted=[_reply(200, _reply_body()) for _ in range(4)])
    runner = FakeRunner([FakeResult(returncode=0, stdout=_opencode_stdout())])
    config = _config_with_http_and_runner(tmp_path)
    result = probe(
        config,
        clock=_CLOCK,
        http_poster=poster,
        runner=runner,
        store_home=tmp_path / "home",
    )
    assert len(result.rows) == 5
    assert len(poster.calls) == 4
    for call in poster.calls:
        assert "Authorization" not in call.headers
        assert "authorization" not in call.headers


def test_probe_logs_one_llm_call_event_per_call(tmp_path: Path) -> None:
    poster = ScriptedPoster(scripted=[_reply(200, _reply_body()) for _ in range(4)])
    runner = FakeRunner([FakeResult(returncode=0, stdout=_opencode_stdout())])
    config = _config_with_http_and_runner(tmp_path)
    home = tmp_path / "home"
    probe(
        config,
        clock=_CLOCK,
        http_poster=poster,
        runner=runner,
        store_home=home,
    )
    events = show_events(home)
    llm_calls = [event for event in events if event.kind is EventKind.LLM_CALL]
    assert len(llm_calls) == 5
    assert all(event.data["usage"] is not None for event in llm_calls)


def test_report_rows_cover_every_backend_model_rung(tmp_path: Path) -> None:
    poster = ScriptedPoster(scripted=[_reply(200, _reply_body()) for _ in range(4)])
    config = _config_with_http_and_runner(tmp_path)
    runner = FakeRunner([FakeResult(returncode=0, stdout=_opencode_stdout())])
    result = probe(
        config,
        clock=_CLOCK,
        http_poster=poster,
        runner=runner,
        store_home=tmp_path / "home",
    )
    report = render_probe_report(result, date=_REPORT_DATE)
    table_rows = [
        line for line in report.splitlines() if line.startswith("| ") and "---" not in line
    ]
    # One body row per probe row, plus the single table's header row.
    assert len(table_rows) - 1 == len(result.rows)


def test_probe_writes_report_file(tmp_path: Path) -> None:
    poster = ScriptedPoster(
        scripted=[
            _reply(200, _reply_body(usage=_FULL_USAGE)),
            _reply(200, _reply_body()),
            _reply(500, b"boom"),
            _reply(200, _reply_body(text="not json at all")),
        ]
    )
    config = _config_with_http_and_runner(tmp_path)
    runner = FakeRunner([FakeResult(returncode=0, stdout=_opencode_stdout())])
    out = tmp_path / "reports" / "probe.md"
    result = probe(
        config,
        clock=_CLOCK,
        http_poster=poster,
        runner=runner,
        store_home=tmp_path / "home",
        out_path=out,
    )
    assert result.report_path == out
    golden = _GOLDENS / "llm_probe_report.md"
    assert out.read_text(encoding="utf-8") == golden.read_text(encoding="utf-8")


# --- helpers: scripted replies and config files ---


def _reply(status: int, body: bytes) -> HttpReply:
    return HttpReply(status=status, body=body)


def _env_with_http(tmp_path: Path) -> dict[str, str]:
    (tmp_path / "config.toml").write_text(
        "version = 1\n\n[http]\n"
        'base_url = "http://127.0.0.1:1234/v1"\n'
        f'model = "{_MODEL}"\n'
        "timeout_seconds = 120\n\n"
        "[[http.models]]\n"
        f'name = "{_MODEL}"\n',
        encoding="utf-8",
    )
    return {"HARNESS_HOME": str(tmp_path)}


def _config_with_opencode_runner(tmp_path: Path) -> ProviderConfig:
    (tmp_path / "config.toml").write_text(
        "version = 1\n\n[http]\n"
        'base_url = "http://127.0.0.1:1234/v1"\n\n'
        "[runner.opencode]\n"
        f'models = ["{_RUNNER_MODEL}"]\n',
        encoding="utf-8",
    )
    return load_provider_config(env={"HARNESS_HOME": str(tmp_path)})


def _config_with_http_and_runner(tmp_path: Path) -> ProviderConfig:
    (tmp_path / "config.toml").write_text(
        "version = 1\n\n[http]\n"
        'base_url = "http://127.0.0.1:1234/v1"\n\n'
        "[[http.models]]\n"
        f'name = "{_MODEL}"\n\n'
        "[runner.opencode]\n"
        f'models = ["{_RUNNER_MODEL}"]\n',
        encoding="utf-8",
    )
    return load_provider_config(env={"HARNESS_HOME": str(tmp_path)})
