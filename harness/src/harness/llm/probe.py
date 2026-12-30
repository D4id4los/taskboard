"""The capability probe (``harness llm probe``; spike S3, stage-1 plan D15).

Under P10 the probe never holds, takes, reads, or prints a Coding Plan
key: the LMStudio server needs none, and the runner backends make their
model calls inside the supported tool with that tool's own credentials.
Per configured backend x model the probe records, one :class:`ProbeRow`
each: the exact request (appendix of the report), the observed status,
whether :func:`harness.llm.structured.extract_json` retrieves an object
from the reply, which usage fields came back (``None`` where absent),
and the latency as the difference of two injected-clock reads (tests see
zero latency; a live run sees real milliseconds). An unstartable or
unreachable provider — or an unconfigured backend — becomes a row with
``outcome == "unavailable"`` and its cause kind; the probe continues
with the remaining backends. Every call appends one ``llm.call`` event
with its usage or an explicit null.
"""

import json
from collections.abc import Mapping
from dataclasses import dataclass, field
from datetime import date
from pathlib import Path

from harness.clock import Clock
from harness.llm.client import TokenUsage
from harness.llm.http_backend import HttpPoster
from harness.llm.providers import HttpProviderConfig, ProviderConfig
from harness.llm.runner_backend import (
    RunnerFailure,
    RunnerSpec,
    build_argv,
    parse_runner_output,
)
from harness.llm.structured import ExtractionFailed, extract_json
from harness.logstore import EventKind, EventStore, append, make_event
from harness.runner import SubprocessRunner

#: The four HTTP rungs, in probe order (D15): the response-format rungs
#: the client can use, plus the forced tool call — evidence only, the
#: client never builds one (D3/D16).
HTTP_RUNGS: tuple[str, ...] = ("plain", "json_object", "json_schema", "tool_call")

#: The runner probes' JSON-only prompt (D15).
RUNNER_PROMPT = 'Reply with exactly {"ok": true}'

#: The probe's shared user prompt: the reply shape the extractable
#: verdict expects.
PROBE_PROMPT = 'Reply with exactly the JSON object {"answer": "ok"}'

#: The json_schema rung's tiny canonical schema (D15): an object with
#: ``answer: string``.
ANSWER_SCHEMA: dict[str, object] = {
    "type": "object",
    "properties": {"answer": {"type": "string"}},
    "required": ["answer"],
    "additionalProperties": False,
}

_TOOL_NAME = "record_answer"
_TOOL_SCHEMA: dict[str, object] = {
    "type": "object",
    "properties": {"answer": {"type": "string"}},
    "required": ["answer"],
}

_USAGE_FIELDS: tuple[str, ...] = ("prompt_tokens", "completion_tokens", "total_tokens")


@dataclass(frozen=True)
class ProbeRow:
    """One backend x model x rung observation (or a backend-level
    ``unavailable`` row, whose ``rung`` is empty)."""

    backend: str
    model: str
    rung: str
    outcome: str  # "ok" | "unavailable" | "failed"
    status: int | None  # HTTP status, or the runner tool's returncode
    extractable: bool | None  # None = the row never got a reply text
    usage_fields: Mapping[str, int | None] = field(default_factory=dict)
    usage_present: bool = False
    latency_seconds: float = 0.0
    request_json: str | None = None  # the exact request body (HTTP rungs)
    observed_fields: tuple[str, ...] = ()  # runner probes: the document's keys
    # Runner probes: the exact argv — no key by construction (D15), the
    # supported tool holds its own credentials.
    argv: tuple[str, ...] | None = None
    cause: str | None = None  # the cause kind for unavailable/failed rows


@dataclass(frozen=True)
class ProbeResult:
    """The probe's rows and the report it wrote (or ``None``)."""

    rows: tuple[ProbeRow, ...]
    report_path: Path | None = None

    @property
    def verified_count(self) -> int:
        """Rows whose call completed — the verb's exit-0 population."""
        return sum(1 for row in self.rows if row.outcome == "ok")


def _empty_usage() -> dict[str, int | None]:
    return {name: None for name in _USAGE_FIELDS}


def _usage_from_mapping(usage: object) -> tuple[dict[str, int | None], bool]:
    """The three usage names with their values (``None`` where the reply
    did not carry them); ``usage_present`` says whether the reply carried
    a usage object at all."""
    fields = _empty_usage()
    if not isinstance(usage, dict):
        return fields, False
    for name in _USAGE_FIELDS:
        value = usage.get(name)
        fields[name] = value if isinstance(value, int) and not isinstance(value, bool) else None
    return fields, True


def _usage_from_token_usage(usage: TokenUsage | None) -> tuple[dict[str, int | None], bool]:
    if usage is None:
        return _empty_usage(), False
    return {
        "prompt_tokens": usage.prompt_tokens,
        "completion_tokens": usage.completion_tokens,
        "total_tokens": usage.total_tokens,
    }, True


def _rung_body(rung: str, model: str, prompt: str) -> dict[str, object]:
    """The exact request body of one rung (the report appendix carries
    it verbatim). No tool-call request outside the ``tool_call`` rung."""
    body: dict[str, object] = {
        "model": model,
        "messages": [{"role": "user", "content": prompt}],
    }
    if rung == "json_object":
        body["response_format"] = {"type": "json_object"}
    elif rung == "json_schema":
        body["response_format"] = {
            "type": "json_schema",
            "json_schema": {"name": "probe", "schema": ANSWER_SCHEMA},
        }
    elif rung == "tool_call":
        body["tools"] = [
            {
                "type": "function",
                "function": {
                    "name": _TOOL_NAME,
                    "description": "Record the answer.",
                    "parameters": _TOOL_SCHEMA,
                },
            }
        ]
        body["tool_choice"] = {"type": "function", "function": {"name": _TOOL_NAME}}
    return body


def _row_unavailable(backend: str, model: str, rung: str, cause: str) -> ProbeRow:
    return ProbeRow(
        backend=backend,
        model=model,
        rung=rung,
        outcome="unavailable",
        status=None,
        extractable=None,
        cause=cause,
    )


def _probe_http_rung(
    poster: HttpPoster,
    config: HttpProviderConfig,
    model: str,
    rung: str,
    *,
    clock: Clock,
    store: EventStore,
    run_id: str | None,
) -> ProbeRow:
    prompt = PROBE_PROMPT
    body = _rung_body(rung, model, prompt)
    request_json = json.dumps(body)
    url = config.base_url.rstrip("/") + "/chat/completions"
    headers: dict[str, str] = {"Content-Type": "application/json"}
    started = clock.now()
    try:
        reply = poster.post(url, json.dumps(body).encode("utf-8"), headers, config.timeout_seconds)
    except OSError:
        latency = (clock.now() - started).total_seconds()
        _log_rung(
            store,
            "http",
            model,
            rung,
            run_id,
            prompt,
            "",
            "os_error",
            None,
            clock,
            latency_seconds=latency,
        )
        return ProbeRow(
            backend="http",
            model=model,
            rung=rung,
            outcome="unavailable",
            status=None,
            extractable=None,
            latency_seconds=latency,
            request_json=request_json,
            cause="os_error",
        )
    latency = (clock.now() - started).total_seconds()
    if not 200 <= reply.status < 300:
        outcome = "failed"
        cause = "http_4xx" if reply.status < 500 else "http_5xx"
        _log_rung(
            store,
            "http",
            model,
            rung,
            run_id,
            prompt,
            "",
            cause,
            None,
            clock,
            latency_seconds=latency,
        )
        return ProbeRow(
            backend="http",
            model=model,
            rung=rung,
            outcome=outcome,
            status=reply.status,
            extractable=None,
            latency_seconds=latency,
            request_json=request_json,
            cause=cause,
        )
    try:
        document = json.loads(reply.body.decode("utf-8"))
    except (ValueError, UnicodeDecodeError):
        _log_rung(
            store,
            "http",
            model,
            rung,
            run_id,
            prompt,
            "",
            "unparsable_body",
            None,
            clock,
            latency_seconds=latency,
        )
        return ProbeRow(
            backend="http",
            model=model,
            rung=rung,
            outcome="failed",
            status=reply.status,
            extractable=None,
            latency_seconds=latency,
            request_json=request_json,
            cause="unparsable_body",
        )
    choices = document.get("choices") if isinstance(document, dict) else None
    text = ""
    if isinstance(choices, list) and choices and isinstance(choices[0], dict):
        message = choices[0].get("message")
        if isinstance(message, dict) and isinstance(message.get("content"), str):
            text = message["content"]
    usage_fields, usage_present = _usage_from_mapping(
        document.get("usage") if isinstance(document, dict) else None
    )
    extractable = _is_extractable(text)
    _log_rung(
        store,
        "http",
        model,
        rung,
        run_id,
        prompt,
        text,
        "ok",
        usage_fields,
        clock,
        latency_seconds=latency,
    )
    return ProbeRow(
        backend="http",
        model=model,
        rung=rung,
        outcome="ok",
        status=reply.status,
        extractable=extractable,
        usage_fields=usage_fields,
        usage_present=usage_present,
        latency_seconds=latency,
        request_json=request_json,
    )


def _is_extractable(text: str) -> bool:
    """Whether :func:`extract_json` retrieves an object from the text."""
    try:
        return isinstance(extract_json(text), dict)
    except ExtractionFailed:
        return False


def _probe_runner(
    runner: SubprocessRunner,
    backend: str,
    spec: RunnerSpec,
    model: str,
    *,
    clock: Clock,
    store: EventStore,
    run_id: str | None,
) -> ProbeRow:
    argv = build_argv(spec, RUNNER_PROMPT, model=model)
    argv_tuple = tuple(argv)
    started = clock.now()
    try:
        result = runner.run(argv)
    except OSError:
        latency = (clock.now() - started).total_seconds()
        _log_rung(
            store,
            backend,
            model,
            "json_prompt",
            run_id,
            RUNNER_PROMPT,
            "",
            "os_error",
            None,
            clock,
            latency_seconds=latency,
        )
        return ProbeRow(
            backend=backend,
            model=model,
            rung="json_prompt",
            outcome="unavailable",
            status=None,
            extractable=None,
            latency_seconds=latency,
            argv=argv_tuple,
            cause="os_error",
        )
    latency = (clock.now() - started).total_seconds()
    if result.returncode != 0:
        _log_rung(
            store,
            backend,
            model,
            "json_prompt",
            run_id,
            RUNNER_PROMPT,
            "",
            "nonzero_exit",
            None,
            clock,
            latency_seconds=latency,
        )
        return ProbeRow(
            backend=backend,
            model=model,
            rung="json_prompt",
            outcome="failed",
            status=result.returncode,
            extractable=None,
            latency_seconds=latency,
            argv=argv_tuple,
            cause="nonzero_exit",
        )
    try:
        output = parse_runner_output(spec, result)
    except RunnerFailure:
        _log_rung(
            store,
            backend,
            model,
            "json_prompt",
            run_id,
            RUNNER_PROMPT,
            "",
            "runner_failure",
            None,
            clock,
            latency_seconds=latency,
        )
        return ProbeRow(
            backend=backend,
            model=model,
            rung="json_prompt",
            outcome="failed",
            status=result.returncode,
            extractable=None,
            latency_seconds=latency,
            argv=argv_tuple,
            cause="runner_failure",
        )
    usage_fields, usage_present = _usage_from_token_usage(output.usage)
    extractable = _is_extractable(output.text)
    _log_rung(
        store,
        backend,
        model,
        "json_prompt",
        run_id,
        RUNNER_PROMPT,
        output.text,
        "ok",
        usage_fields,
        clock,
        latency_seconds=latency,
    )
    return ProbeRow(
        backend=backend,
        model=model,
        rung="json_prompt",
        outcome="ok",
        status=result.returncode,
        extractable=extractable,
        usage_fields=usage_fields,
        usage_present=usage_present,
        latency_seconds=latency,
        observed_fields=tuple(sorted(output.document)),
        argv=argv_tuple,
    )


def _log_rung(
    store: EventStore,
    backend: str,
    model: str,
    rung: str,
    run_id: str | None,
    prompt: str,
    response_text: str,
    outcome: str,
    usage_fields: Mapping[str, int | None] | None,
    clock: Clock,
    *,
    latency_seconds: float,
) -> None:
    """One ``llm.call`` event per probe call — usage or an explicit null."""
    event = make_event(
        EventKind.LLM_CALL,
        "harness",
        {
            "backend": backend,
            "model": model,
            "rung": rung,
            "attempt": 1,
            "json_mode": rung in ("json_object", "json_schema"),
            "outcome": outcome,
            "finish_reason": None,
            "usage": dict(usage_fields) if usage_fields is not None else None,
            "latency_seconds": latency_seconds,
            "messages": [{"role": "user", "content": prompt}],
            "response_text": response_text,
        },
        clock=clock,
        run_id=run_id,
    )
    append(store, event)


def probe(
    config: ProviderConfig,
    *,
    clock: Clock,
    http_poster: HttpPoster,
    runner: SubprocessRunner,
    store_home: Path,
    out_path: Path | None = None,
    run_id: str | None = None,
) -> ProbeResult:
    """Run every configured backend x model x rung; write the report when
    ``out_path`` is given. Pure over the seams — no test touches the
    network, the fake poster/runner do."""
    store = EventStore(home=store_home)
    rows: list[ProbeRow] = []
    if config.http is None:
        rows.append(_row_unavailable("http", "", "", "unconfigured"))
    else:
        for model in config.http.models:
            for rung in HTTP_RUNGS:
                rows.append(
                    _probe_http_rung(
                        http_poster,
                        config.http,
                        model,
                        rung,
                        clock=clock,
                        store=store,
                        run_id=run_id,
                    )
                )
    for backend, spec in config.runners.items():
        for model in spec.models:
            rows.append(
                _probe_runner(runner, backend, spec, model, clock=clock, store=store, run_id=run_id)
            )
    rows_tuple = tuple(rows)
    report_path: Path | None = None
    if out_path is not None:
        report_path = Path(out_path)
        report_path.parent.mkdir(parents=True, exist_ok=True)
        report_path.write_text(
            render_probe_report(ProbeResult(rows=rows_tuple), date=clock.now().date()),
            encoding="utf-8",
        )
    return ProbeResult(rows=rows_tuple, report_path=report_path)


def _table_cell(value: object) -> str:
    text = str(value)
    return text.replace("|", "\\|") or " "


def _usage_cell(row: ProbeRow) -> str:
    if row.outcome != "ok":
        return "(n/a)"
    if not row.usage_present:
        return "(usage absent)"
    return ", ".join(f"{name}={row.usage_fields[name]}" for name in _USAGE_FIELDS)


def render_probe_report(result: ProbeResult, *, date: date) -> str:
    """The operator's report (the dispatch §8 acceptance clause): one
    markdown line per backend x model x rung with the command/request
    reference and the observed outcome, plus an appendix carrying each
    rung's exact request JSON. Pure — golden-pinned."""
    lines = [
        f"# Harness LLM capability probe — {date.isoformat()}",
        "",
        "One row per backend x model x rung; `ok` = the call completed and its",
        "outcome was recorded. The structured layer always validates locally, so a",
        "lower verified rung degrades the request shape, never the check. An",
        "`unavailable` row needs an operator action (design P10): configure the",
        "local LMStudio server under `[http]` in `<harness_home>/config.toml`, or",
        "configure a runner for GLM inside the supported tool (`opencode auth",
        "login`) — never a key handover.",
        "",
        "| backend | model | rung | outcome | status | extractable "
        "| usage / observed | latency s | note |",
        "| --- | --- | --- | --- | --- | --- | --- | --- | --- |",
    ]
    for row in result.rows:
        lines.append(
            "| "
            + " | ".join(
                (
                    _table_cell(row.backend or "(unconfigured)"),
                    _table_cell(row.model or "(none)"),
                    _table_cell(row.rung or "(none)"),
                    _table_cell(row.outcome),
                    _table_cell(row.status if row.status is not None else "(none)"),
                    _table_cell(
                        "(n/a)" if row.extractable is None else ("yes" if row.extractable else "no")
                    ),
                    _table_cell(_usage_cell(row)),
                    _table_cell(f"{row.latency_seconds:.3f}"),
                    _table_cell(row.cause or ""),
                )
            )
            + " |"
        )
    lines.extend(
        (
            "",
            f"Verified rungs: {result.verified_count} of {len(result.rows)} rows.",
            "",
            "## Appendix — the exact requests (HTTP bodies, runner argv)",
            "",
        )
    )
    for row in result.rows:
        if row.request_json is not None:
            lines.extend(
                (
                    f"### http / {row.model} / {row.rung}",
                    "",
                    "```json",
                    row.request_json,
                    "```",
                    "",
                )
            )
    for row in result.rows:
        if row.argv is not None:
            # The argv list as JSON — the display keeps the list spelling
            # the runner seam's law builds (never a shell string).
            lines.extend(
                (
                    f"### {row.backend} / {row.model} / {row.rung}",
                    "",
                    "```json",
                    json.dumps(list(row.argv)),
                    "```",
                    "",
                )
            )
    return "\n".join(lines).rstrip() + "\n"
