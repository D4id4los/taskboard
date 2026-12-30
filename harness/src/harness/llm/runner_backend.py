"""The runner backend: a supported tool makes the model call (design §12, D4).

P10's letter: the harness never holds or sends the Coding Plan key, so a
GLM call runs inside ``opencode run`` or ``zcode-cli`` with that tool's
own credentials. The backend composes an argv list (never a shell
string), runs it through the injected :class:`SubprocessRunner`, and
parses the tool's stdout as one JSON object or as JSON-lines (the last
parsable object wins — tolerant by configuration, not by guessing: the
``text_key``/``usage_key`` spellings come from the provider config, and
the live probe report is their verification, D4).

``RunnerFailure`` (a ``Transport`` subclass) is retryable under the
bounded backoff — §12's transport-error law; ``ProviderUnavailable``
(the binary is not startable) is raised immediately, never retried, and
makes no network call. Every attempt logs one ``llm.call`` event with
its usage or an explicit null.
"""

import json
from collections.abc import Mapping, Sequence
from dataclasses import dataclass

from harness.clock import Clock
from harness.llm.client import (
    Completion,
    LlmPolicy,
    Message,
    ProviderUnavailable,
    TokenUsage,
    Transport,
    optional_int,
    usage_document,
)
from harness.logstore import EventKind, EventStore, append, make_event
from harness.runner import RunResult, SubprocessRunner
from harness.sleep import Sleeper


class RunnerFailure(Transport):
    """The tool ran but produced no structured artifact (exit 5)."""


@dataclass(frozen=True)
class RunnerSpec:
    """One supported tool's documented invocation contract (D4).

    ``model_flag`` is the recorded stage-2 extension: a tool that
    serves several models takes the selection on its command line
    (opencode's ``--model <provider/model>`` — design fact 5); an
    empty tuple leaves the selection to the tool's own default."""

    command: str
    argv_prefix: tuple[str, ...]
    argv_suffix: tuple[str, ...]
    text_key: str
    usage_key: str  # "" = the tool's output carries no usage object
    models: tuple[str, ...]
    model_flag: tuple[str, ...] = ()


@dataclass(frozen=True)
class RunnerOutput:
    """One parsed tool run: the whole output document, the extracted
    text, the usage (or ``None``)."""

    document: Mapping[str, object]
    text: str
    usage: TokenUsage | None


def build_argv(spec: RunnerSpec, prompt: str, *, model: str | None = None) -> list[str]:
    """The argv list: command, prefix, the model selection (when the
    spec carries a model flag and a model was named), the prompt
    (opencode takes it as the trailing positional — design fact 5;
    zcode-cli after ``--prompt`` — fact 6), suffix. One element per
    token, never a shell string."""
    selection = (*spec.model_flag, model) if spec.model_flag and model else ()
    return [spec.command, *spec.argv_prefix, *selection, prompt, *spec.argv_suffix]


def compose_prompt(messages: Sequence[Message]) -> str:
    """One prompt string out of the message list: the contents joined by
    a blank line. A single-shot tool call has no turn-taking, so roles
    are not rendered (the documented leniency)."""
    return "\n\n".join(message.content for message in messages)


def _objects_of(stdout: bytes) -> list[Mapping[str, object]]:
    """Every parsable JSON object in the tool's stdout: the whole-text
    object when one parses, else each JSON-lines object in document
    order (D4's tolerant-by-configuration reading, sharpened by the
    live probe: a tool may emit event streams where the reply text and
    the token accounting live on different lines)."""
    text = stdout.decode("utf-8", errors="replace")
    try:
        whole = json.loads(text)
    except ValueError:
        whole = None
    if isinstance(whole, dict):
        return [whole]
    objects: list[Mapping[str, object]] = []
    for line in text.splitlines():
        stripped = line.strip()
        if not stripped:
            continue
        try:
            parsed = json.loads(stripped)
        except ValueError:
            continue
        if isinstance(parsed, dict):
            objects.append(parsed)
    return objects


def _resolve(document: Mapping[str, object], dotted: str) -> object:
    """A dotted key path through mappings — ``part.text`` reads
    ``document["part"]["text"]`` (the measured opencode spelling; a
    plain key is a one-segment path)."""
    value: object = document
    for segment in dotted.split("."):
        if isinstance(value, dict):
            value = value.get(segment)
        else:
            return None
    return value


def _last_carrying(
    objects: Sequence[Mapping[str, object]], dotted: str
) -> Mapping[str, object] | None:
    """The last object that carries the configured key — per key, so a
    stream whose text and tokens live on different lines extracts both."""
    for document in reversed(objects):
        if _resolve(document, dotted) is not None:
            return document
    return None


def _token_usage_of_aliases(usage_object: Mapping[str, object]) -> TokenUsage:
    """The lenient wire mapping (D4): the OpenAI field names first, then
    the measured tool aliases (opencode's step-finish tokens carry
    ``input``/``output``/``total``)."""
    prompt = usage_object.get("prompt_tokens")
    if prompt is None:
        prompt = usage_object.get("input")
    completion = usage_object.get("completion_tokens")
    if completion is None:
        completion = usage_object.get("output")
    total = usage_object.get("total_tokens")
    if total is None:
        total = usage_object.get("total")
    return TokenUsage(
        prompt_tokens=optional_int(prompt),
        completion_tokens=optional_int(completion),
        total_tokens=optional_int(total),
    )


def parse_runner_output(spec: RunnerSpec, result: RunResult) -> RunnerOutput:
    """Extract text and usage by the configured (dotted) keys; a key no
    object carries — or a non-string under ``text_key`` — is
    :class:`RunnerFailure`."""
    objects = _objects_of(result.stdout)
    if not objects:
        raise RunnerFailure("stdout carries no parsable JSON object")
    text_document = _last_carrying(objects, spec.text_key)
    if text_document is None:
        raise RunnerFailure(f"no output object carries {spec.text_key}")
    text = _resolve(text_document, spec.text_key)
    if not isinstance(text, str):
        raise RunnerFailure(f"{spec.text_key} does not read as a string")
    usage: TokenUsage | None = None
    if spec.usage_key:
        usage_document = _last_carrying(objects, spec.usage_key)
        if usage_document is not None:
            usage_object = _resolve(usage_document, spec.usage_key)
            if isinstance(usage_object, dict):
                usage = _token_usage_of_aliases(usage_object)
    return RunnerOutput(document=objects[-1], text=text, usage=usage)


def _payload_of(prompt: str, *, response_text: str) -> dict[str, object]:
    return {"messages": [{"role": "user", "content": prompt}], "response_text": response_text}


class RunnerBackend:
    """The :class:`harness.llm.client.ChatClient` over a supported tool (D4)."""

    def __init__(
        self,
        runner: SubprocessRunner,
        spec: RunnerSpec,
        *,
        clock: Clock,
        sleeper: Sleeper,
        store: EventStore,
        policy: LlmPolicy | None = None,
        run_id: str | None = None,
    ) -> None:
        self._runner = runner
        self._spec = spec
        self._clock = clock
        self._sleeper = sleeper
        self._store = store
        self._policy = policy if policy is not None else LlmPolicy()
        self._run_id = run_id

    def complete(
        self,
        messages: Sequence[Message],
        *,
        model: str,
        json_mode: bool = False,
        response_schema: Mapping[str, object] | None = None,
    ) -> Completion:
        # json_mode/response_schema are accepted for protocol parity but
        # not sent: the tool decides how it runs its model call (D4).
        prompt = compose_prompt(messages)
        argv = build_argv(self._spec, prompt, model=model)
        payload = _payload_of(prompt, response_text="")
        for attempt in range(1, self._policy.max_attempts + 1):
            try:
                result = self._runner.run(argv)
            except OSError as error:
                # Binary not startable: typed, never retried, no network
                # call (D4) — the supported tool is simply absent. The
                # cause is the OSError class name; its message can carry
                # local paths we do not forward.
                self._log_attempt(model, attempt, "os_error", None, payload)
                raise ProviderUnavailable(error.__class__.__name__) from error
            if result.returncode != 0:
                self._log_attempt(model, attempt, "runner_failure", None, payload)
            else:
                try:
                    output = parse_runner_output(self._spec, result)
                except RunnerFailure:
                    self._log_attempt(model, attempt, "runner_failure", None, payload)
                else:
                    payload = _payload_of(prompt, response_text=output.text)
                    self._log_attempt(model, attempt, "ok", output.usage, payload)
                    return Completion(text=output.text, usage=output.usage, finish_reason=None)
            if attempt < self._policy.max_attempts:
                self._sleeper.sleep(self._policy.base_seconds * 2 ** (attempt - 1))
        raise RunnerFailure(f"retries exhausted after {self._policy.max_attempts} attempts")

    def _log_attempt(
        self,
        model: str,
        attempt: int,
        outcome: str,
        usage: TokenUsage | None,
        payload: dict[str, object],
    ) -> None:
        event = make_event(
            EventKind.LLM_CALL,
            "harness",
            {
                "backend": self._spec.command,
                "model": model,
                "attempt": attempt,
                "json_mode": False,
                "outcome": outcome,
                "finish_reason": None,
                "usage": usage_document(usage),
                **payload,
            },
            clock=self._clock,
            run_id=self._run_id,
        )
        append(self._store, event)
