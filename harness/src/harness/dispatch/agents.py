"""The agent runners (design §13, stage-1 plan §8, §10; decisions D8,
D12, D13).

Every stage agent is a child process driven through an injected
:class:`ProcessSpawner` — argv lists, never a shell string; the pid
identity triple is readable from the handle BEFORE any wait, so the
ledger records it first (D8). The opencode runner rides the S2-verified
flag set and the chunk-7 event shapes (``sessionID``, ``part.text``,
``part.tokens``); the zcode runner rides the S1-verified entry point
(Electron-as-Node over the bundled CLI) and the source-pinned single
JSON document, with tolerant parsing (a field the document does not
carry is stored as null — never invented). Both runners enforce the
prompt ceiling BEFORE any spawn (D13: a refusal, never a truncation),
write the whole child stdout as the stage transcript, and log the
spawn intent and the exit through the event store (P5).

D12 (the zcode env overlay vs §16's inherit-unchanged law): the four
overlay keys ARE the tool's own isolation contract — the headless CLI
reads its model credentials from the data dir — not credential
scrubbing; the whitelist scrub remains chunk 11's cutover.

The opencode overlay (2027-01-02, #2514/#2515/#2518): the ``[opencode]``
settings of the provider file ride the child's environment — the
output cap opencode clamps every model to (its own 32 000, whatever the
catalog says; a reasoning burst that reaches it ends the turn empty)
and the provider timeouts (300 s by default; a large-context planner
stopped getting a first byte inside them). Two documented opencode
knobs, nothing else: ``OPENCODE_EXPERIMENTAL_OUTPUT_TOKEN_MAX`` and
``OPENCODE_CONFIG_CONTENT`` (an inline JSON merged last). Unset, the
overlay is empty and opencode runs its own defaults.
"""

from __future__ import annotations

import enum
import json
import os
import subprocess
import tomllib
from collections.abc import Callable, Mapping, Sequence
from dataclasses import dataclass
from pathlib import Path
from typing import Protocol

from harness.clock import Clock
from harness.config import PROMPT_MAX_BYTES
from harness.errors import Refused, Usage
from harness.llm.client import TokenUsage, usage_document
from harness.llm.providers import OpencodeSettings
from harness.llm.runner_backend import _token_usage_of_aliases
from harness.logstore import EventKind, EventStore, append, make_event
from harness.worktrees.leases import ProcessIdentity, identity_for

#: The zcode env overlay keys (D12): the tool's own data-dir contract.
ELECTRON_RUN_AS_NODE = "1"

#: The opencode env overlay keys (opencode 1.18.32): the output cap's
#: override (``outputTokenMax = G("OPENCODE_EXPERIMENTAL_OUTPUT_TOKEN_MAX")``
#: feeding ``maxOutputTokens(model, outputTokenMax)`` — the cap a
#: request's reasoning + output must fit) and the inline config merged
#: after every file ("inject inline JSON as a final local-scope merge"),
#: where the provider options ``headerTimeout``/``chunkTimeout`` (ms)
#: live.
OPENCODE_OUTPUT_TOKEN_MAX_ENV = "OPENCODE_EXPERIMENTAL_OUTPUT_TOKEN_MAX"
OPENCODE_CONFIG_CONTENT_ENV = "OPENCODE_CONFIG_CONTENT"

#: The tools zcode's documented ``--disallowed-tools`` spelling keeps
#: out of the headless stage agents' reach (design fact 6's list).
ZCODE_DISALLOWED_TOOLS = "AskUserQuestion EnterPlanMode ExitPlanMode"

#: The transcript directory under the harness home (plan §4).
_TRANSCRIPTS_SUBDIR = ("runs",)


# --- the process seam (D8) ---


@dataclass(frozen=True)
class ProcessResult:
    """What one child process did (the spawner's exit facts)."""

    returncode: int
    stdout: bytes
    stderr: bytes = b""


@dataclass(frozen=True)
class ProcessHandle:
    """A live child's handle: the pid identity readable immediately,
    the blocking wait second."""

    pid: int
    identity: ProcessIdentity | None
    _wait: Callable[[], ProcessResult]

    def wait(self) -> ProcessResult:
        """Wait for the child; never raise for a nonzero exit."""
        return self._wait()


class ProcessSpawner(Protocol):
    """The one way the orchestrator starts a child process."""

    def spawn(
        self,
        argv: Sequence[str],
        *,
        env_overrides: Mapping[str, str],
        cwd: Path | None,
    ) -> ProcessHandle: ...


class PopenSpawner:
    """The production spawner around :class:`subprocess.Popen` (argv
    lists; the environment inherited unchanged plus the explicit
    overrides — D12)."""

    def spawn(
        self,
        argv: Sequence[str],
        *,
        env_overrides: Mapping[str, str],
        cwd: Path | None,
    ) -> ProcessHandle:
        env = dict(os.environ)
        env.update(env_overrides)
        proc = subprocess.Popen(
            list(argv),
            env=env,
            cwd=cwd,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
        )
        identity = identity_for(proc.pid, Path("/proc"))

        def _wait() -> ProcessResult:
            stdout, stderr = proc.communicate()
            return ProcessResult(
                returncode=proc.returncode,
                stdout=stdout if stdout is not None else b"",
                stderr=stderr if stderr is not None else b"",
            )

        return ProcessHandle(pid=proc.pid, identity=identity, _wait=_wait)


@dataclass(frozen=True)
class SpawnCall:
    """One recorded spawn: the argv, the env overlay, the cwd, the pid."""

    argv: list[str]
    env_overrides: dict[str, str]
    cwd: Path | None
    pid: int


class FakeSpawner:
    """The test spawner: scripts results in order, records every call,
    mints pids deterministically."""

    def __init__(self, scripted: Sequence[ProcessResult] = ()) -> None:
        self._scripted = list(scripted)
        self.calls: list[SpawnCall] = []
        self._next_pid = 4242

    def spawn(
        self,
        argv: Sequence[str],
        *,
        env_overrides: Mapping[str, str],
        cwd: Path | None,
    ) -> ProcessHandle:
        pid = self._next_pid
        self._next_pid += 1
        self.calls.append(
            SpawnCall(argv=list(argv), env_overrides=dict(env_overrides), cwd=cwd, pid=pid)
        )
        result = (
            self._scripted.pop(0)
            if self._scripted
            else ProcessResult(returncode=0, stdout=b"", stderr=b"")
        )
        return ProcessHandle(pid=pid, identity=None, _wait=lambda: result)


# --- the agent seam (plan §10) ---


class AgentDeathKind(enum.StrEnum):
    """The classified stage-agent deaths of stage-retry plan D1 (#2514)."""

    OUTPUT_CAP = "output_cap"
    PROVIDER = "provider"


@dataclass(frozen=True)
class AgentDeath:
    """One classified death from the opencode stream: its typed kind and
    operator-facing evidence detail (never asserted by tests)."""

    kind: AgentDeathKind
    detail: str


#: Provider error detail truncation cap (stage-retry plan D1, §7.4).
_DEATH_DETAIL_MAX_CHARS = 200


@dataclass(frozen=True)
class AgentExit:
    """The typed exit of one stage-agent child (plan §10): a field the
    tool's output does not carry is stored as null."""

    exit_code: int
    final_text: str | None
    session_id: str | None
    usage: TokenUsage | None
    transcript_path: str | None
    death: AgentDeath | None = None


@dataclass(frozen=True)
class AgentHandle:
    """The pid-first handle between spawn and wait."""

    pid: int
    identity: ProcessIdentity | None
    _wait: Callable[[], AgentExit]

    def wait(self) -> AgentExit:
        """Wait for the agent child and parse its output."""
        return self._wait()


class AgentRunner(Protocol):
    """One tool's way of running a stage agent (design §13)."""

    def spawn(
        self,
        prompt: str,
        worktree: Path,
        *,
        stage: int,
        attempt: int,
        kind: str,
        model: str,
        variant: str | None,
        run_id: str,
    ) -> AgentHandle: ...

    def resume(
        self,
        session_id: str,
        message: str,
        worktree: Path,
        *,
        stage: int,
        attempt: int,
        kind: str,
        model: str,
        variant: str | None,
        run_id: str,
    ) -> AgentHandle: ...


def _refuse_oversized(prompt: str) -> None:
    """D13: a prompt over the ceiling refuses before any spawn — a
    silently clipped stage prompt would break the discipline-preamble
    law (agent_dispatch §5)."""
    if len(prompt.encode()) > PROMPT_MAX_BYTES:
        raise Usage(f"prompt exceeds PROMPT_MAX_BYTES ({PROMPT_MAX_BYTES})")


def _transcript_path(home: Path, run_id: str, stage: int, attempt: int) -> Path:
    return home.joinpath(*_TRANSCRIPTS_SUBDIR, run_id, "transcripts", f"{stage}-{attempt}.txt")


def _log_spawn(
    store: EventStore,
    clock: Clock,
    *,
    argv: Sequence[str],
    prompt: str,
    runner_name: str,
    stage: int,
    attempt: int,
    run_id: str,
) -> None:
    """The spawn intent (P5): the argv shape without the prompt body —
    the prompt rides the transcript file, never the log line."""
    bodyless = [element for element in argv if element != prompt]
    append(
        store,
        make_event(
            EventKind.AGENT_SPAWN,
            "harness",
            {
                "runner": runner_name,
                "argv": bodyless,
                "prompt_bytes": len(prompt.encode()),
                "stage": stage,
                "attempt": attempt,
            },
            clock=clock,
            run_id=run_id,
            stage=stage,
        ),
    )


def _log_exit(
    store: EventStore,
    clock: Clock,
    *,
    exit_code: int,
    session_id: str | None,
    usage: TokenUsage | None,
    runner_name: str,
    stage: int,
    run_id: str,
) -> None:
    append(
        store,
        make_event(
            EventKind.AGENT_EXIT,
            "harness",
            {
                "runner": runner_name,
                "exit_code": exit_code,
                "session_id": session_id,
                "usage": usage_document(usage),
            },
            clock=clock,
            run_id=run_id,
            stage=stage,
        ),
    )


def parse_opencode_events(stdout: bytes) -> tuple[str | None, str | None, TokenUsage | None]:
    """The S2 shapes over ``--format json``'s JSON lines: ``sessionID``
    from the last line carrying it, the final text from the last
    text-type event, the usage from the last step-finish event through
    the chunk-7 alias mapper. A field the events do not carry reads as
    ``None``; an unparseable line is skipped (tolerant, S2.5)."""
    session_id: str | None = None
    final_text: str | None = None
    usage: TokenUsage | None = None
    for raw_line in stdout.splitlines():
        line = raw_line.strip()
        if not line:
            continue
        try:
            obj: object = json.loads(line)
        except json.JSONDecodeError:
            continue
        if not isinstance(obj, dict):
            continue
        candidate = obj.get("sessionID")
        if isinstance(candidate, str):
            session_id = candidate
        part = obj.get("part")
        if not isinstance(part, dict):
            continue
        part_type = part.get("type")
        text = part.get("text")
        if part_type == "text" and isinstance(text, str):
            final_text = text
        tokens = part.get("tokens")
        if part_type == "step-finish" and isinstance(tokens, dict):
            usage = _token_usage_of_aliases(tokens)
    return session_id, final_text, usage


def _provider_error_death(obj: Mapping[str, object]) -> AgentDeath | None:
    """Classify a trailing ``type == "error"`` event as ``PROVIDER`` when
    ``error.data.isRetryable`` is True or ``error.data.metadata.code``
    starts with ``"Provider"`` (stage-retry plan D1)."""
    if obj.get("type") != "error":
        return None
    err = obj.get("error")
    if not isinstance(err, dict):
        return None
    data = err.get("data")
    if not isinstance(data, dict):
        return None
    retryable = data.get("isRetryable") is True
    metadata = data.get("metadata")
    raw_code = metadata.get("code") if isinstance(metadata, dict) else None
    code = raw_code if isinstance(raw_code, str) else None
    if not (retryable or (code is not None and code.startswith("Provider"))):
        return None
    raw_message = data.get("message")
    message = raw_message[:_DEATH_DETAIL_MAX_CHARS] if isinstance(raw_message, str) else ""
    parts = [part for part in (code, message) if part]
    detail = ": ".join(parts) if parts else "provider_error"
    return AgentDeath(kind=AgentDeathKind.PROVIDER, detail=detail)


def _output_cap_death(part: Mapping[str, object]) -> AgentDeath | None:
    """Classify the stream's last ``step-finish`` part as ``OUTPUT_CAP``
    when ``reason == "length"`` (stage-retry plan D1)."""
    if part.get("reason") != "length":
        return None
    tokens = part.get("tokens")
    output = tokens.get("output") if isinstance(tokens, dict) else None
    reasoning = tokens.get("reasoning") if isinstance(tokens, dict) else None
    detail = f"finish=length output={output} reasoning={reasoning}"
    return AgentDeath(kind=AgentDeathKind.OUTPUT_CAP, detail=detail)


def classify_opencode_death(stdout: bytes) -> AgentDeath | None:
    """Classify a dead opencode session from its JSON-line stream alone
    (stage-retry plan D1, #2514/#2518).

    Walks lines with the same tolerant skip as :func:`parse_opencode_events`,
    keeping only the stream's end — the last parseable event and the last
    ``step-finish`` part. Returns ``PROVIDER`` when the last event is a
    retryable or ``Provider*`` error, otherwise ``OUTPUT_CAP`` when the
    last ``step-finish`` ended with ``reason == "length"`` (a ``length``
    finish survived by a later step classifies ``None``), otherwise ``None``.
    """
    last_event: dict[str, object] | None = None
    last_step_finish: dict[str, object] | None = None
    for raw_line in stdout.splitlines():
        line = raw_line.strip()
        if not line:
            continue
        try:
            obj: object = json.loads(line)
        except json.JSONDecodeError:
            continue
        if not isinstance(obj, dict):
            continue
        last_event = obj
        part = obj.get("part")
        if isinstance(part, dict) and part.get("type") == "step-finish":
            last_step_finish = part
    if last_event is not None:
        provider = _provider_error_death(last_event)
        if provider is not None:
            return provider
    if last_step_finish is not None:
        return _output_cap_death(last_step_finish)
    return None


def opencode_spawn_argv(
    prompt: str,
    worktree: Path,
    *,
    agent_id: str,
    model: str,
    variant: str | None,
    title: str,
) -> list[str]:
    """The S2-verified flag set only (plan §10): the prompt is the
    trailing positional."""
    argv = [
        "opencode",
        "run",
        "--format",
        "json",
        "--dir",
        str(worktree),
        "--agent",
        agent_id,
        "--model",
        model,
    ]
    if variant is not None:
        argv.extend(["--variant", variant])
    argv.extend(["--title", title, prompt])
    return argv


def opencode_resume_argv(
    message: str,
    worktree: Path,
    *,
    agent_id: str,
    model: str,
    variant: str | None,
    title: str,
    session_id: str,
) -> list[str]:
    """Resume through the explicit ``--session`` (the plan's recorded
    choice over ``--continue``)."""
    base = opencode_spawn_argv(
        message, worktree, agent_id=agent_id, model=model, variant=variant, title=title
    )
    return [*base[:-1], "--session", session_id, message]


def opencode_env_overrides(settings: OpencodeSettings, model: str) -> dict[str, str]:
    """The opencode child's environment overlay for one spawn: the
    output cap when ``output_token_max`` is set, and the provider
    timeouts for the spawn's own provider (``<provider>/<model>``) when
    either timeout is set — ``OPENCODE_CONFIG_CONTENT`` carrying
    ``{"provider": {"<provider>": {"options": {...}}}}`` with the
    milliseconds opencode reads. Empty when nothing is configured."""
    overrides: dict[str, str] = {}
    if settings.output_token_max is not None:
        overrides[OPENCODE_OUTPUT_TOKEN_MAX_ENV] = str(settings.output_token_max)
    options: dict[str, int] = {}
    if settings.header_timeout_seconds is not None:
        options["headerTimeout"] = settings.header_timeout_seconds * 1000
    if settings.chunk_timeout_seconds is not None:
        options["chunkTimeout"] = settings.chunk_timeout_seconds * 1000
    if options:
        provider = model.split("/", 1)[0]
        document = {"provider": {provider: {"options": options}}}
        overrides[OPENCODE_CONFIG_CONTENT_ENV] = json.dumps(document, sort_keys=True)
    return overrides


class OpencodeRunner:
    """The default runner (S2 live-verified); its env overlay is the
    ``[opencode]`` settings (:func:`opencode_env_overrides`)."""

    runner_name = "opencode"

    def __init__(
        self,
        *,
        spawner: ProcessSpawner,
        home: Path,
        store: EventStore,
        clock: Clock,
        settings: OpencodeSettings | None = None,
    ) -> None:
        self._spawner = spawner
        self._home = home
        self._store = store
        self._clock = clock
        self._settings = settings if settings is not None else OpencodeSettings()

    def _run_argv(
        self,
        prompt: str,
        worktree: Path,
        *,
        kind: str,
        model: str,
        variant: str | None,
        run_id: str,
        session_id: str | None,
    ) -> list[str]:
        title = f"harness-{kind}-{run_id}"
        if session_id is None:
            return opencode_spawn_argv(
                prompt,
                worktree,
                agent_id=f"harness-{kind}",
                model=model,
                variant=variant,
                title=title,
            )
        return opencode_resume_argv(
            prompt,
            worktree,
            agent_id=f"harness-{kind}",
            model=model,
            variant=variant,
            title=title,
            session_id=session_id,
        )

    def _spawn_common(
        self,
        prompt: str,
        worktree: Path,
        *,
        stage: int,
        attempt: int,
        kind: str,
        model: str,
        variant: str | None,
        run_id: str,
        session_id: str | None,
    ) -> AgentHandle:
        _refuse_oversized(prompt)
        argv = self._run_argv(
            prompt,
            worktree,
            kind=kind,
            model=model,
            variant=variant,
            run_id=run_id,
            session_id=session_id,
        )
        _log_spawn(
            self._store,
            self._clock,
            argv=argv,
            prompt=prompt,
            runner_name=self.runner_name,
            stage=stage,
            attempt=attempt,
            run_id=run_id,
        )
        handle = self._spawner.spawn(
            argv,
            env_overrides=opencode_env_overrides(self._settings, model),
            cwd=worktree,
        )
        transcript = _transcript_path(self._home, run_id, stage, attempt)

        def _wait() -> AgentExit:
            result = handle.wait()
            transcript.parent.mkdir(parents=True, exist_ok=True)
            transcript.write_bytes(result.stdout)
            session, final_text, usage = parse_opencode_events(result.stdout)
            death = classify_opencode_death(result.stdout)
            _log_exit(
                self._store,
                self._clock,
                exit_code=result.returncode,
                session_id=session,
                usage=usage,
                runner_name=self.runner_name,
                stage=stage,
                run_id=run_id,
            )
            return AgentExit(
                exit_code=result.returncode,
                final_text=final_text,
                session_id=session,
                usage=usage,
                transcript_path=str(transcript),
                death=death,
            )

        return AgentHandle(pid=handle.pid, identity=handle.identity, _wait=_wait)

    def spawn(
        self,
        prompt: str,
        worktree: Path,
        *,
        stage: int,
        attempt: int,
        kind: str,
        model: str,
        variant: str | None,
        run_id: str,
    ) -> AgentHandle:
        return self._spawn_common(
            prompt,
            worktree,
            stage=stage,
            attempt=attempt,
            kind=kind,
            model=model,
            variant=variant,
            run_id=run_id,
            session_id=None,
        )

    def resume(
        self,
        session_id: str,
        message: str,
        worktree: Path,
        *,
        stage: int,
        attempt: int,
        kind: str,
        model: str,
        variant: str | None,
        run_id: str,
    ) -> AgentHandle:
        return self._spawn_common(
            message,
            worktree,
            stage=stage,
            attempt=attempt,
            kind=kind,
            model=model,
            variant=variant,
            run_id=run_id,
            session_id=session_id,
        )


# --- the zcode runner (S1 passed with caveat, plan §2) ---


@dataclass(frozen=True)
class ZcodeConfig:
    """The ``[zcode]`` table of ``<home>/config.toml`` (the providers
    idiom; never committed)."""

    electron_path: Path
    bundle_path: Path
    data_dir: Path


class RunnerUnconfigured(Refused):
    """The zcode paths are not configured — refused before any spawn."""

    def __init__(self) -> None:
        super().__init__("RunnerUnconfigured")

    def detail(self) -> dict[str, object]:
        return {"table": "zcode"}


def load_zcode_config(home: Path) -> ZcodeConfig:
    """Read the ``[zcode]`` table; an absent or incomplete table is the
    typed refusal at the caller (never a guessed path)."""
    path = home / "config.toml"
    try:
        document: object = tomllib.loads(path.read_text(encoding="utf-8"))
    except (OSError, tomllib.TOMLDecodeError) as error:
        raise RunnerUnconfigured() from error
    if not isinstance(document, dict):
        raise RunnerUnconfigured()
    table = document.get("zcode")
    if not isinstance(table, dict):
        raise RunnerUnconfigured()
    electron = table.get("electron_path")
    bundle = table.get("bundle_path")
    data_dir = table.get("data_dir")
    if not (isinstance(electron, str) and isinstance(bundle, str) and isinstance(data_dir, str)):
        raise RunnerUnconfigured()
    return ZcodeConfig(
        electron_path=Path(electron), bundle_path=Path(bundle), data_dir=Path(data_dir)
    )


def zcode_spawn_argv(
    prompt: str,
    worktree: Path,
    *,
    electron_path: Path,
    bundle_path: Path,
) -> list[str]:
    """The S1-verified entry point (plan §2.5/§10): the Electron binary
    run as Node over the bundled CLI, the documented flags only."""
    return [
        str(electron_path),
        str(bundle_path),
        "--prompt",
        prompt,
        "--cwd",
        str(worktree),
        "--mode",
        "yolo",
        "--disallowed-tools",
        ZCODE_DISALLOWED_TOOLS,
        "--output-format",
        "json",
        "--no-color",
    ]


def zcode_resume_argv(
    message: str,
    worktree: Path,
    *,
    electron_path: Path,
    bundle_path: Path,
    session_id: str,
) -> list[str]:
    """Resume through the documented ``--resume <sessionId>``."""
    base = zcode_spawn_argv(message, worktree, electron_path=electron_path, bundle_path=bundle_path)
    return [*base, "--resume", session_id]


def parse_zcode_document(stdout: bytes) -> tuple[str | None, str | None, TokenUsage | None]:
    """ONE JSON object (plan §2.8's pinned shape): ``sessionId``,
    ``response``, ``usage.inputTokens/outputTokens/totalTokens``; a
    missing field — or an unparseable document — stores ``None`` (the
    S1 caveat's tolerance; never a raise)."""
    try:
        obj: object = json.loads(stdout.strip() or b"{}")
    except json.JSONDecodeError:
        return None, None, None
    if not isinstance(obj, dict):
        return None, None, None
    session_id = obj.get("sessionId")
    final_text = obj.get("response")
    usage: TokenUsage | None = None
    raw_usage = obj.get("usage")
    if isinstance(raw_usage, dict):
        usage = TokenUsage(
            prompt_tokens=(
                raw_usage["inputTokens"]
                if isinstance(raw_usage.get("inputTokens"), int)
                and not isinstance(raw_usage.get("inputTokens"), bool)
                else None
            ),
            completion_tokens=(
                raw_usage["outputTokens"]
                if isinstance(raw_usage.get("outputTokens"), int)
                and not isinstance(raw_usage.get("outputTokens"), bool)
                else None
            ),
            total_tokens=(
                raw_usage["totalTokens"]
                if isinstance(raw_usage.get("totalTokens"), int)
                and not isinstance(raw_usage.get("totalTokens"), bool)
                else None
            ),
        )
    return (
        session_id if isinstance(session_id, str) else None,
        final_text if isinstance(final_text, str) else None,
        usage,
    )


class ZcodeRunner:
    """The S1 runner (source-pinned shape; tolerant parsing)."""

    runner_name = "zcode"

    def __init__(
        self,
        *,
        spawner: ProcessSpawner,
        home: Path,
        store: EventStore,
        clock: Clock,
    ) -> None:
        self._spawner = spawner
        self._home = home
        self._store = store
        self._clock = clock

    def _spawn_common(
        self,
        prompt: str,
        worktree: Path,
        *,
        stage: int,
        attempt: int,
        kind: str,
        model: str,
        variant: str | None,
        run_id: str,
        session_id: str | None,
    ) -> AgentHandle:
        _refuse_oversized(prompt)
        config = load_zcode_config(self._home)
        if session_id is None:
            argv = zcode_spawn_argv(
                prompt,
                worktree,
                electron_path=config.electron_path,
                bundle_path=config.bundle_path,
            )
        else:
            argv = zcode_resume_argv(
                prompt,
                worktree,
                electron_path=config.electron_path,
                bundle_path=config.bundle_path,
                session_id=session_id,
            )
        # D12: the additive data-dir overlay — the tool's own isolation
        # contract, the environment otherwise inherited unchanged.
        env_overrides = {
            "ELECTRON_RUN_AS_NODE": ELECTRON_RUN_AS_NODE,
            "HOME": str(config.data_dir),
            "USERPROFILE": str(config.data_dir),
            "ZCODE_DATA_BASE_DIR": str(config.data_dir),
        }
        _log_spawn(
            self._store,
            self._clock,
            argv=argv,
            prompt=prompt,
            runner_name=self.runner_name,
            stage=stage,
            attempt=attempt,
            run_id=run_id,
        )
        handle = self._spawner.spawn(argv, env_overrides=env_overrides, cwd=worktree)
        transcript = _transcript_path(self._home, run_id, stage, attempt)

        def _wait() -> AgentExit:
            result = handle.wait()
            transcript.parent.mkdir(parents=True, exist_ok=True)
            transcript.write_bytes(result.stdout)
            session, final_text, usage = parse_zcode_document(result.stdout)
            _log_exit(
                self._store,
                self._clock,
                exit_code=result.returncode,
                session_id=session,
                usage=usage,
                runner_name=self.runner_name,
                stage=stage,
                run_id=run_id,
            )
            return AgentExit(
                exit_code=result.returncode,
                final_text=final_text,
                session_id=session,
                usage=usage,
                transcript_path=str(transcript),
            )

        return AgentHandle(pid=handle.pid, identity=handle.identity, _wait=_wait)

    def spawn(
        self,
        prompt: str,
        worktree: Path,
        *,
        stage: int,
        attempt: int,
        kind: str,
        model: str,
        variant: str | None,
        run_id: str,
    ) -> AgentHandle:
        return self._spawn_common(
            prompt,
            worktree,
            stage=stage,
            attempt=attempt,
            kind=kind,
            model=model,
            variant=variant,
            run_id=run_id,
            session_id=None,
        )

    def resume(
        self,
        session_id: str,
        message: str,
        worktree: Path,
        *,
        stage: int,
        attempt: int,
        kind: str,
        model: str,
        variant: str | None,
        run_id: str,
    ) -> AgentHandle:
        return self._spawn_common(
            message,
            worktree,
            stage=stage,
            attempt=attempt,
            kind=kind,
            model=model,
            variant=variant,
            run_id=run_id,
            session_id=session_id,
        )
