"""The CLI: argument parsing and rendering, nothing else (the module law).

The verb table is declarative data (D4): each :class:`VerbSpec` carries
its parser-construction flags and the handler wiring over the injected
seams; the domain handlers live in :mod:`harness.config` and
:mod:`harness.logstore`. This module never imports a subprocess — the
AST scan in ``tests/test_cli.py`` pins that line as a fact.
"""

import argparse
import json
import os
import sys
from collections.abc import Callable, Mapping, Sequence
from dataclasses import dataclass
from typing import NoReturn

from harness.config import harness_home, version_info
from harness.errors import ExitCode, HarnessError, Usage, exit_code_for
from harness.logstore import Event, event_document, show_events, tail_events
from harness.output import (
    colour_enabled,
    error_document,
    render_json,
    render_table,
)
from harness.runner import RealRunner, SubprocessRunner

#: ``harness log tail``'s default depth, overridable with ``--count``.
TAIL_DEFAULT_COUNT = 20


@dataclass(frozen=True)
class Seams:
    """The seams ``main`` wires: the runner, the environment, the TTY."""

    runner: SubprocessRunner
    env: Mapping[str, str]
    isatty: bool


@dataclass(frozen=True)
class VerbOutput:
    """What a verb renders: its JSON payload and its human table."""

    json_payload: Mapping[str, object]
    headers: tuple[str, ...]
    rows: tuple[tuple[str, ...], ...]


@dataclass(frozen=True)
class FlagSpec:
    """One verb flag's parser-construction data."""

    name: str
    dest: str
    default: object = None
    type: type[str] | type[int] = str


@dataclass(frozen=True)
class VerbSpec:
    """One verb of the surface: its key, schema, flags and wiring."""

    noun: str
    verb: str  # "" for the noun-less ``harness version``
    schema: str
    flags: tuple[FlagSpec, ...]
    run: Callable[[Seams, Mapping[str, object]], VerbOutput]


def _run_version(seams: Seams, flags: Mapping[str, object]) -> VerbOutput:
    info = version_info(seams.runner, seams.env)
    return VerbOutput(
        json_payload={
            "version": info.version,
            "repository": info.repository_slug,
            "main_checkout": str(info.main_checkout),
            "harness_home": str(info.harness_home),
        },
        headers=("field", "value"),
        rows=(
            ("version", info.version),
            ("repository", info.repository_slug),
            ("main-checkout", str(info.main_checkout)),
            ("harness-home", str(info.harness_home)),
        ),
    )


def _log_output(events: list[Event]) -> VerbOutput:
    return VerbOutput(
        json_payload={
            "count": len(events),
            "events": [event_document(event) for event in events],
        },
        headers=("ts", "kind", "actor", "id"),
        rows=tuple((event.ts, event.kind.value, event.actor, event.event_id) for event in events),
    )


def _run_log_show(seams: Seams, flags: Mapping[str, object]) -> VerbOutput:
    run = flags.get("run")
    run_id = run if isinstance(run, str) else None
    events = show_events(harness_home(seams.env), run_id=run_id)
    output = _log_output(events)
    return VerbOutput(
        json_payload={"run": run_id, **dict(output.json_payload)},
        headers=output.headers,
        rows=output.rows,
    )


def _run_log_tail(seams: Seams, flags: Mapping[str, object]) -> VerbOutput:
    count = flags.get("count")
    if not isinstance(count, int):
        raise Usage
    output = _log_output(tail_events(harness_home(seams.env), count))
    return VerbOutput(
        json_payload=output.json_payload,
        headers=output.headers,
        rows=output.rows,
    )


_RUN_FLAG = FlagSpec(name="--run", dest="run")
_COUNT_FLAG = FlagSpec(name="--count", dest="count", default=TAIL_DEFAULT_COUNT, type=int)

#: The declarative verb table (D4) — chunk 1's three foundation verbs.
VERBS: dict[tuple[str, str], VerbSpec] = {
    ("version", ""): VerbSpec(
        noun="version",
        verb="",
        schema="harness/version",
        flags=(),
        run=_run_version,
    ),
    ("log", "show"): VerbSpec(
        noun="log",
        verb="show",
        schema="harness/log/show",
        flags=(_RUN_FLAG,),
        run=_run_log_show,
    ),
    ("log", "tail"): VerbSpec(
        noun="log",
        verb="tail",
        schema="harness/log/tail",
        flags=(_COUNT_FLAG,),
        run=_run_log_tail,
    ),
}


class _Parser(argparse.ArgumentParser):
    """ArgumentParser whose usage errors follow the exit-code contract."""

    def error(self, message: str) -> NoReturn:
        # argparse's own exit 2 would conflate usage with "pending";
        # the contract owns this slot: usage is 4.
        raise Usage


def _build_parser() -> _Parser:
    parser = _Parser(prog="harness")
    parser.add_argument("--json", action="store_true", default=False)
    parser.add_argument("--ascii", action="store_true", default=False)
    parser.add_argument("--no-color", action="store_true", default=False)
    subparsers = parser.add_subparsers(dest="noun", required=True, metavar="<noun>")
    by_noun: dict[str, list[VerbSpec]] = {}
    for spec in VERBS.values():
        by_noun.setdefault(spec.noun, []).append(spec)
    for noun, specs in by_noun.items():
        noun_parser = subparsers.add_parser(noun)
        if specs[0].verb == "":
            for flag in specs[0].flags:
                noun_parser.add_argument(
                    flag.name, dest=flag.dest, default=flag.default, type=flag.type
                )
        else:
            verb_subparsers = noun_parser.add_subparsers(
                dest="verb", required=True, metavar="<verb>"
            )
            for spec in specs:
                verb_parser = verb_subparsers.add_parser(spec.verb)
                for flag in spec.flags:
                    verb_parser.add_argument(
                        flag.name, dest=flag.dest, default=flag.default, type=flag.type
                    )
    return parser


@dataclass(frozen=True)
class Options:
    """The resolved tri-mode switches of one invocation."""

    json_mode: bool
    ascii: bool
    colour: bool


def _default_seams() -> Seams:
    return Seams(
        runner=RealRunner(),
        env=os.environ,
        isatty=sys.stdout.isatty(),
    )


def _emit(output: VerbOutput, schema: str, options: Options) -> int:
    if options.json_mode:
        sys.stdout.write(render_json(schema, dict(output.json_payload)))
    else:
        sys.stdout.write(
            render_table(
                output.headers,
                output.rows,
                ascii_mode=options.ascii,
                colour=options.colour,
            )
        )
    return int(ExitCode.OK)


def _emit_error(schema: str, error: HarnessError, options: Options) -> int:
    if options.json_mode:
        sys.stdout.write(json.dumps(error_document(schema, error)) + "\n")
    else:
        sys.stderr.write(f"{type(error).__name__}\n")
    return exit_code_for(error)


def main(argv: Sequence[str] | None = None, *, seams: Seams | None = None) -> int:
    """Parse, wire, render — the whole of the CLI's logic."""
    schema = "harness/usage"
    options = Options(json_mode=False, ascii=False, colour=False)
    try:
        args = _build_parser().parse_args(list(argv) if argv is not None else None)
        resolved = seams if seams is not None else _default_seams()
        options = Options(
            json_mode=bool(args.json),
            ascii=bool(args.ascii),
            colour=(not bool(args.no_color)) and colour_enabled(resolved.isatty, resolved.env),
        )
        spec = VERBS[(str(args.noun), str(getattr(args, "verb", "") or ""))]
        schema = spec.schema
        flags: dict[str, object] = {
            flag.dest: getattr(args, flag.dest, flag.default) for flag in spec.flags
        }
        output = spec.run(resolved, flags)
    except HarnessError as error:
        return _emit_error(schema, error, options)
    return _emit(output, schema, options)
