"""The provider seam: configuration load and the client factory (D7).

The provider file is ``<harness_home>/config.toml`` (never committed;
``harness_home`` is ``config.py``'s). Format::

    version = 1

    [http]
    base_url = "http://127.0.0.1:1234/v1"   # LMStudio; no key needed
    model  = "qwen/qwen3-coder-30b"          # the client's default model
    key_file = ""                            # optional; absolute path, mode 0600
    timeout_seconds = 120

    [[http.models]]                          # repeated: the probe's HTTP targets
    name = "qwen/qwen3-coder-30b"

    [runner.opencode]                        # one table per runner backend
    argv_prefix = ["run", "--format", "json"]
    argv_suffix = []
    model_flag = ["--model"]                 # the model selection lands before the prompt
    text_key  = "part.text"                  # dotted path; the live probe verifies
    usage_key = "part.tokens"
    models    = ["lmstudio/qwen/qwen3-coder-30b"]

    [runner.zcode-cli]
    argv_prefix = ["--prompt"]
    argv_suffix = ["--output-format", "json"]
    text_key  = "result"
    usage_key = "usage"
    models    = []

    [roster]                                # a stage kind's reasoning variant,
    implementer = "medium"                  # overridden on this machine only (#2518)

    [opencode]                              # the stage runner's child environment
    output_token_max = 65536                # OPENCODE_EXPERIMENTAL_OUTPUT_TOKEN_MAX
    header_timeout_seconds = 900            # OPENCODE_CONFIG_CONTENT: headerTimeout
    chunk_timeout_seconds = 900             # OPENCODE_CONFIG_CONTENT: chunkTimeout

An absent file means every backend is unconfigured. ``version != 1`` is
:class:`ConfigUnsupported`; a malformed table is :class:`ConfigInvalid`.
A Coding Plan endpoint is refused at load (D6), so a misconfigured file
fails before any client exists. ``key_file``, when non-empty, must exist
with owner-only mode (0600, design §16); its content is read at client
construction (:func:`make_client`) and passed to the backend only —
never carried in the config structures, never logged, never inherited by
a subprocess. The runner tables fill the shipped documented-contract
specs (:func:`runner_default_spec`); a corrected spelling is a
``config.toml`` edit, never a code edit (D4). The ``[roster]`` table
overrides a stage kind's reasoning variant for this machine — the
committed roster (:data:`harness.config.ROSTER`, the operator's ruling)
stays the default and keeps the model and the agent file (#2518).
The ``[opencode]`` table is the stage runner's two provider-side levers
(#2514, #2515, #2518), each optional and unset by default: the output
cap — opencode clamps every model's output to its own
``OUTPUT_TOKEN_MAX = 32_000`` regardless of the catalog's limit
(``packages/opencode/src/provider/transform.ts`` at 1.18.32), and a
request whose interleaved reasoning reaches it ends with
``finish: "length"`` and no text — and the provider timeouts (opencode's
default 300 s to the headers and between chunks; a large-context
planner stopped getting a first byte inside them). The settings ride the
child's environment (:mod:`harness.dispatch.agents`), never a code edit.
"""

import tomllib
from collections.abc import Mapping
from dataclasses import dataclass, field
from pathlib import Path

from harness.clock import Clock
from harness.config import ROSTER, harness_home
from harness.errors import ExitCode, HarnessError, Refused
from harness.llm.client import (
    ChatClient,
    CodingPlanEndpointRefused,
    LlmPolicy,
    coding_plan_marker_of,
)
from harness.llm.http_backend import HttpBackend, HttpPoster, RealHttpPoster
from harness.llm.runner_backend import RunnerBackend, RunnerSpec
from harness.logstore import EventStore
from harness.runner import RealRunner, SubprocessRunner
from harness.sleep import Sleeper

#: The local LMStudio spelling (design §12).
DEFAULT_HTTP_BASE_URL = "http://127.0.0.1:1234/v1"

_DEFAULT_TIMEOUT_SECONDS = LlmPolicy().timeout_seconds

#: The shipped runner specs over design facts 5 and 6 (D4): the argv
#: shapes and the output keys are documented-contract defaults whose
#: verification is the live probe report.
_RUNNER_DEFAULTS: Mapping[str, RunnerSpec] = {
    # The opencode keys are the live probe's measured spelling
    # (2026-12-30, opencode 1.18.32 --format json): the reply at
    # part.text on the text-type event line, the tokens at part.tokens
    # on the step-finish line.
    "opencode": RunnerSpec(
        command="opencode",
        argv_prefix=("run", "--format", "json"),
        argv_suffix=(),
        text_key="part.text",
        usage_key="part.tokens",
        models=(),
        model_flag=("--model",),
    ),
    "zcode-cli": RunnerSpec(
        command="zcode-cli",
        argv_prefix=("--prompt",),
        argv_suffix=("--output-format", "json"),
        text_key="result",
        usage_key="usage",
        models=(),
    ),
}


def runner_default_spec(name: str) -> RunnerSpec:
    """The shipped documented-contract spec for one runner name (D4)."""
    return _RUNNER_DEFAULTS[name]


class ConfigUnsupported(HarnessError):
    """The provider file's ``version`` is not 1 (exit 5)."""

    exit_code = ExitCode.TOOLING

    def __init__(self, message: str, *, version: object) -> None:
        super().__init__(message)
        self.version = version

    def detail(self) -> dict[str, object]:
        # A non-int version stays out of the payload: the detail mapping
        # carries typed scalar evidence only.
        return {"version": self.version if isinstance(self.version, int) else None}


class ConfigInvalid(HarnessError):
    """A malformed provider table (exit 5). ``detail()`` names the table
    when the failure is one table's; a whole-file parse failure carries
    no table."""

    exit_code = ExitCode.TOOLING

    def __init__(self, cause: str, *, table: str | None = None) -> None:
        super().__init__(cause)
        self.cause = cause
        self.table = table

    def detail(self) -> dict[str, object]:
        if self.table is None:
            return {}
        return {"table": self.table}


@dataclass(frozen=True)
class HttpProviderConfig:
    """The ``[http]`` table: the direct backend's endpoint and probe targets."""

    base_url: str
    model: str = ""
    key_file: str = ""
    timeout_seconds: float = _DEFAULT_TIMEOUT_SECONDS
    models: tuple[str, ...] = ()


@dataclass(frozen=True)
class OpencodeSettings:
    """The ``[opencode]`` table: the stage runner's child-environment
    levers, each ``None`` = opencode's own default (no override)."""

    output_token_max: int | None = None
    header_timeout_seconds: int | None = None
    chunk_timeout_seconds: int | None = None


@dataclass(frozen=True)
class ProviderConfig:
    """The whole provider file: the http table (or ``None``), the
    runner tables keyed by their runner name, the roster table (a
    stage kind's overridden reasoning variant), and the opencode
    settings."""

    http: HttpProviderConfig | None = None
    runners: Mapping[str, RunnerSpec] = field(default_factory=dict)
    roster_variants: Mapping[str, str] = field(default_factory=dict)
    opencode: OpencodeSettings = field(default_factory=OpencodeSettings)


def _invalid(table: str, why: str) -> ConfigInvalid:
    return ConfigInvalid(f"provider table {table!r} is malformed: {why}", table=table)


def _refuse_at_load(base_url: str) -> None:
    """A Coding Plan endpoint fails at load, not at first call (D6)."""
    marker = coding_plan_marker_of(base_url)
    if marker is None:
        return
    raise CodingPlanEndpointRefused(
        f"configured base_url carries the marker {marker}",
        base_url=base_url,
        marker=marker,
    )


def _guard_key_file(key_file: str) -> None:
    """``key_file`` non-empty must exist with owner-only mode (design §16)."""
    path = Path(key_file)
    if not path.is_file():
        raise Refused("key_file does not exist: a mode-0600 file is required")
    if path.stat().st_mode & 0o777 != 0o600:
        raise Refused("key_file must have owner-only mode 0600")


def _http_table(value: object) -> HttpProviderConfig | None:
    if value is None:
        return None
    if not isinstance(value, dict):
        raise _invalid("http", "not a table")
    base_url = value.get("base_url")
    if not isinstance(base_url, str) or not base_url:
        raise _invalid("http", "base_url must be a non-empty string")
    _refuse_at_load(base_url)
    model = value.get("model", "")
    key_file = value.get("key_file", "")
    timeout = value.get("timeout_seconds", _DEFAULT_TIMEOUT_SECONDS)
    if not isinstance(model, str) or not isinstance(key_file, str):
        raise _invalid("http", "model and key_file must be strings")
    if isinstance(timeout, bool) or not isinstance(timeout, (int, float)):
        raise _invalid("http", "timeout_seconds must be a number")
    if key_file:
        _guard_key_file(key_file)
    models_row = value.get("models", [])
    if not isinstance(models_row, list):
        raise _invalid("http.models", "not an array of tables")
    models: list[str] = []
    for row in models_row:
        if not isinstance(row, dict) or not isinstance(row.get("name"), str) or not row["name"]:
            raise _invalid("http.models", "every row needs a non-empty name string")
        models.append(row["name"])
    return HttpProviderConfig(
        base_url=base_url,
        model=model,
        key_file=key_file,
        timeout_seconds=float(timeout),
        models=tuple(models),
    )


def _runner_tables(value: object) -> dict[str, RunnerSpec]:
    if value is None:
        return {}
    if not isinstance(value, dict):
        raise _invalid("runner", "not a table")
    specs: dict[str, RunnerSpec] = {}
    for name, row in value.items():
        specs[str(name)] = _runner_spec(str(name), row)
    return specs


def _roster_table(value: object) -> dict[str, str]:
    """The ``[roster]`` table: a stage kind's reasoning variant, keyed by
    the committed roster's kinds (a kind the roster does not know would
    silently never apply — refused at load, exit 5)."""
    if value is None:
        return {}
    if not isinstance(value, dict):
        raise _invalid("roster", "not a table")
    variants: dict[str, str] = {}
    for kind, variant in value.items():
        if kind not in ROSTER:
            raise _invalid("roster", f"{kind!r} is not a stage kind")
        if not isinstance(variant, str) or not variant:
            raise _invalid("roster", f"{kind} must be a non-empty string")
        variants[kind] = variant
    return variants


#: The ``[opencode]`` keys and their floors (a whole second, a thousand
#: tokens): a setting below its floor is a typo, refused at load.
_OPENCODE_KEYS: Mapping[str, int] = {
    "output_token_max": 1000,
    "header_timeout_seconds": 1,
    "chunk_timeout_seconds": 1,
}


def _opencode_table(value: object) -> OpencodeSettings:
    """The ``[opencode]`` table: known keys only, positive integers at
    or above each key's floor (a bool is not an integer here)."""
    if value is None:
        return OpencodeSettings()
    if not isinstance(value, dict):
        raise _invalid("opencode", "not a table")
    unknown = sorted(set(value) - set(_OPENCODE_KEYS))
    if unknown:
        raise _invalid("opencode", f"unknown keys: {', '.join(unknown)}")
    settings: dict[str, int | None] = {}
    for key, floor in _OPENCODE_KEYS.items():
        number = value.get(key)
        if number is None:
            settings[key] = None
            continue
        if isinstance(number, bool) or not isinstance(number, int) or number < floor:
            raise _invalid("opencode", f"{key} must be an integer >= {floor}")
        settings[key] = number
    return OpencodeSettings(**settings)


def _runner_spec(name: str, value: object) -> RunnerSpec:
    if not isinstance(value, dict):
        raise _invalid(f"runner.{name}", "not a table")
    default = _RUNNER_DEFAULTS.get(
        name,
        RunnerSpec(
            command=name,
            argv_prefix=(),
            argv_suffix=(),
            text_key="text",
            usage_key="",
            models=(),
        ),
    )
    prefix = value.get("argv_prefix", list(default.argv_prefix))
    suffix = value.get("argv_suffix", list(default.argv_suffix))
    model_flag = value.get("model_flag", list(default.model_flag))
    for label, tokens in (
        ("argv_prefix", prefix),
        ("argv_suffix", suffix),
        ("model_flag", model_flag),
    ):
        if not isinstance(tokens, list) or not all(isinstance(token, str) for token in tokens):
            raise _invalid(f"runner.{name}", f"{label} must be an array of strings")
    text_key = value.get("text_key", default.text_key)
    usage_key = value.get("usage_key", default.usage_key)
    if not isinstance(text_key, str) or not isinstance(usage_key, str):
        raise _invalid(f"runner.{name}", "text_key and usage_key must be strings")
    models = value.get("models", list(default.models))
    if not isinstance(models, list) or not all(isinstance(model, str) for model in models):
        raise _invalid(f"runner.{name}", "models must be an array of strings")
    command = value.get("command", default.command)
    if not isinstance(command, str):
        raise _invalid(f"runner.{name}", "command must be a string")
    return RunnerSpec(
        command=command,
        argv_prefix=tuple(prefix),
        argv_suffix=tuple(suffix),
        text_key=text_key,
        usage_key=usage_key,
        models=tuple(models),
        model_flag=tuple(model_flag),
    )


def load_provider_config(
    env: Mapping[str, str] | None = None, *, path: str | None = None
) -> ProviderConfig:
    """Read ``<harness_home>/config.toml`` (or the explicit ``path``);
    an absent file is the empty config (D7)."""
    config_path = Path(path) if path is not None else harness_home(env) / "config.toml"
    if not config_path.is_file():
        return ProviderConfig()
    try:
        raw = tomllib.loads(config_path.read_text(encoding="utf-8"))
    except (tomllib.TOMLDecodeError, UnicodeDecodeError) as error:
        raise ConfigInvalid(f"config.toml does not parse: {error.__class__.__name__}") from error
    version = raw.get("version")
    if version != 1:
        raise ConfigUnsupported(
            f"config.toml version {version!r} is not supported", version=version
        )
    return ProviderConfig(
        http=_http_table(raw.get("http")),
        runners=_runner_tables(raw.get("runner")),
        roster_variants=_roster_table(raw.get("roster")),
        opencode=_opencode_table(raw.get("opencode")),
    )


def read_key(key_file: str) -> str:
    """The configured key's content, stripped — read here only, passed to
    the backend only (D3/D7). An empty ``key_file`` reads as no key."""
    if not key_file:
        return ""
    return Path(key_file).read_text(encoding="utf-8").strip()


def real_poster() -> HttpPoster:
    """The production poster, constructed through this seam so
    ``cli.py`` never imports a backend module (D16)."""
    return RealHttpPoster()


def make_client(
    config: ProviderConfig,
    *,
    clock: Clock,
    sleeper: Sleeper,
    store: EventStore,
    run_id: str | None = None,
    poster: HttpPoster | None = None,
    runner: SubprocessRunner | None = None,
) -> ChatClient:
    """The client factory: the http backend when configured, else the
    first runner table that serves a model, else :class:`Refused` —
    exit 3 is the verb's no-provider slot (D16)."""
    if config.http is not None:
        return HttpBackend(
            poster if poster is not None else RealHttpPoster(),
            config.http,
            api_key=read_key(config.http.key_file),
            clock=clock,
            sleeper=sleeper,
            store=store,
            run_id=run_id,
        )
    for spec in config.runners.values():
        if spec.models:
            return RunnerBackend(
                runner if runner is not None else RealRunner(),
                spec,
                clock=clock,
                sleeper=sleeper,
                store=store,
                run_id=run_id,
            )
    raise Refused("no LLM provider is configured in config.toml")


def default_model(config: ProviderConfig) -> str | None:
    """The model a verb's calls use: the http table's ``model``, else its
    first probe target, else the first serving runner's first model."""
    if config.http is not None:
        if config.http.model:
            return config.http.model
        if config.http.models:
            return config.http.models[0]
    for spec in config.runners.values():
        if spec.models:
            return spec.models[0]
    return None


#: Re-exported so ``cli.py`` never imports a backend module directly (D16).
__all__ = [
    "DEFAULT_HTTP_BASE_URL",
    "ConfigInvalid",
    "ConfigUnsupported",
    "HttpProviderConfig",
    "ProviderConfig",
    "RealHttpPoster",
    "default_model",
    "load_provider_config",
    "make_client",
    "read_key",
    "real_poster",
    "runner_default_spec",
]
