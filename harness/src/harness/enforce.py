"""The PreToolUse decision (design §14, ruling Q5; stage-1 plan D1/D2).

``harness enforce check`` is a pure function over the hook's stdin
payload: parse it (a carrier — only the fields the decision needs),
classify the ``Bash`` command, and return the typed verdict. The deny
law (binding, design §14/§16): a command segment denies only when its
INVOKED program is ``gh``, a bare ``cargo``, or ``git push`` — a line
that merely mentions those words is allowed, and
``scripts/memory-gate.sh cargo …`` is allowed because its segment's
program is the wrapper script. A wrong verdict is fixed in the
classifier with a new decision-table row; the list is never widened or
narrowed to make a caller pass.

Segmentation is a small quote-aware scanner, no shell dependency.
Recorded coverage limits (D2.5, backlog #2454): command substitution
``$(…)``, ``sudo``, process substitution and leading redirects are not
expanded; a ``sh``/``bash`` body is classified only for the exact
tokens ``sh``/``bash`` with a bare ``-c`` argument.
"""

import enum
import re
from dataclasses import dataclass
from json import JSONDecodeError, loads

from harness.errors import ExitCode, HarnessError

#: The exit code a deny returns. The hook protocol owns this slot:
#: ZCode maps a PreToolUse hook's exit 2 to ``permissionDecision:
#: "deny"`` (configured-runner-callback.ts:127-128). It collides with
#: the CLI contract's PENDING slot deliberately — this verb's caller is
#: ZCode's hook runner, not a CLI consumer (stage-1 plan D1).
HOOK_DENY_EXIT = 2


@dataclass(frozen=True)
class HookPayload:
    """The fields the decision needs out of the hook's stdin payload."""

    tool_name: str
    command: str


class PayloadReason(enum.StrEnum):
    """The typed parse failures of the payload carrier (D1)."""

    JSON_SYNTAX = "json_syntax"
    MISSING_TOOL_NAME = "missing_tool_name"
    TOOL_INPUT_NOT_OBJECT = "tool_input_not_object"
    MISSING_COMMAND = "missing_command"


class PayloadError(HarnessError):
    """The hook payload could not be parsed — could-not-check (exit 5).

    Recorded shape deviation from the plan sketch (a bare frozen
    dataclass): the error rides the ``HarnessError`` hierarchy so the
    CLI's error document carries the typed kind and the exit-code
    contract maps through the class. ZCode's default ``onError: allow``
    makes exit 5 fail open — enforcement is a guardrail against
    accidents, not an adversarial boundary (stage-1 plan D1).
    """

    exit_code = ExitCode.TOOLING

    def __init__(self, reason: PayloadReason) -> None:
        super().__init__(reason.value)
        self.reason = reason

    def detail(self) -> dict[str, object]:
        return {"reason": self.reason.value}


def parse_payload(text: str) -> HookPayload | PayloadError:
    """Parse one hook stdin payload; total — never raises.

    Both field spellings ride the real payload (the compat aliases are
    added beside the camelCase originals,
    ``configured-runner-input.ts:18-24``), so the carrier prefers the
    snake spelling and falls back to the camel one. A JSON document
    that is not an object is a syntax failure (there is nothing to
    ``get`` from it).
    """
    try:
        document: object = loads(text)
    except JSONDecodeError:
        return PayloadError(PayloadReason.JSON_SYNTAX)
    if not isinstance(document, dict):
        return PayloadError(PayloadReason.JSON_SYNTAX)
    tool_name = document.get("tool_name") or document.get("toolName")
    if not isinstance(tool_name, str):
        return PayloadError(PayloadReason.MISSING_TOOL_NAME)
    tool_input: object = document.get("tool_input") or document.get("toolInput")
    if isinstance(tool_input, str):
        try:
            tool_input = loads(tool_input)
        except JSONDecodeError:
            return PayloadError(PayloadReason.TOOL_INPUT_NOT_OBJECT)
    if not isinstance(tool_input, dict):
        return PayloadError(PayloadReason.TOOL_INPUT_NOT_OBJECT)
    command = tool_input.get("command")
    if not isinstance(command, str):
        if tool_name == "Bash":
            # The only tool whose decision consumes the command: a Bash
            # payload without one is a parse failure. A non-Bash tool's
            # input legally carries no command (a Read payload names a
            # file) — the carrier reads only the fields the event needs
            # (09-hooks.md:76), so the missing field is a placeholder,
            # never an error, and `decide` allows on the tool name.
            return PayloadError(PayloadReason.MISSING_COMMAND)
        command = ""
    return HookPayload(tool_name=tool_name, command=command)


class DenyRule(enum.StrEnum):
    """The exactly three deny rules (design §14; never widened)."""

    GH = "gh"
    CARGO = "cargo"
    GIT_PUSH = "git push"


@dataclass(frozen=True)
class Allowed:
    """The segment's invoked program is not on the deny list."""


@dataclass(frozen=True)
class Denied:
    """The segment's invoked program matched a deny rule."""

    rule: DenyRule
    segment: str


Verdict = Allowed | Denied


#: Top-level segmentation splits at these one-char operators (beside
#: ``&&``/``||``) — never inside quotes.
_SEGMENT_OPERATORS = frozenset({";", "|", "&", "\n"})

#: Inside double quotes a backslash escapes exactly this set.
_DQ_ESCAPABLE = frozenset({"$", '"', "`", "\n"})


def _split_segments(command: str) -> list[str]:
    """The quote-aware scanner (D2.1): split at top-level ``&&``, ``||``,
    ``;``, ``|``, ``&`` and newlines; quotes and backslash escapes
    travel verbatim (the tokenizer re-reads them)."""
    segments: list[str] = []
    current: list[str] = []
    quote: str | None = None
    i = 0
    n = len(command)

    def flush() -> None:
        text = "".join(current).strip()
        current.clear()
        if text:
            segments.append(text)

    while i < n:
        ch = command[i]
        if quote == "'":
            if ch == "'":
                quote = None
            current.append(ch)
            i += 1
            continue
        if quote == '"':
            if ch == "\\" and i + 1 < n and command[i + 1] in _DQ_ESCAPABLE:
                current.append(command[i : i + 2])
                i += 2
                continue
            if ch == '"':
                quote = None
            current.append(ch)
            i += 1
            continue
        if ch == "\\":
            if i + 1 < n:
                current.append(command[i : i + 2])
                i += 2
            else:
                current.append(ch)
                i += 1
            continue
        if ch in ("'", '"'):
            quote = ch
            current.append(ch)
            i += 1
            continue
        if command[i : i + 2] in ("&&", "||"):
            flush()
            i += 2
            continue
        if ch in _SEGMENT_OPERATORS:
            flush()
            i += 1
            continue
        current.append(ch)
        i += 1
    flush()
    return segments


def _tokens_of(segment: str) -> list[str]:
    """The segment's words: split on unquoted whitespace runs, quotes
    stripped, backslash escapes resolved — a quoted run stays inside
    its one token (``FOO="a b"`` is one assignment token, D2.2)."""
    tokens: list[str] = []
    current: list[str] | None = None
    quote: str | None = None
    i = 0
    n = len(segment)

    def start() -> list[str]:
        return [] if current is None else current

    while i < n:
        ch = segment[i]
        if quote == "'":
            if ch == "'":
                quote = None
            else:
                current = start()
                current.append(ch)
            i += 1
            continue
        if quote == '"':
            current = start()
            if ch == "\\" and i + 1 < n and segment[i + 1] in _DQ_ESCAPABLE:
                current.append(segment[i + 1])
                i += 2
                continue
            if ch == '"':
                quote = None
            else:
                current.append(ch)
            i += 1
            continue
        if ch in " \t":
            if current is not None:
                tokens.append("".join(current))
                current = None
            i += 1
            continue
        if ch == "\\":
            current = start()
            if i + 1 < n:
                current.append(segment[i + 1])
                i += 2
            else:
                current.append(ch)
                i += 1
            continue
        if ch in ("'", '"'):
            current = start()
            quote = ch
            i += 1
            continue
        current = start()
        current.append(ch)
        i += 1
    if current is not None:
        tokens.append("".join(current))
    return tokens


_ASSIGNMENT = re.compile(r"[A-Za-z_][A-Za-z0-9_]*=")


def _program_and_args(tokens: list[str]) -> tuple[str, list[str]]:
    """The invoked program after the leading ``NAME=value`` assignment
    tokens are stripped (D2.2), with its arguments."""
    index = 0
    while index < len(tokens) and _ASSIGNMENT.match(tokens[index]) is not None:
        index += 1
    if index >= len(tokens):
        return "", []
    return tokens[index], tokens[index + 1 :]


def _skip_env_options(args: list[str]) -> list[str]:
    """The ``env`` binary's own arguments (D2.4): assignments,
    ``-i``/``--ignore-environment``, and ``-u VAR`` pairs."""
    index = 0
    while index < len(args):
        token = args[index]
        if _ASSIGNMENT.match(token) is not None or token in ("-i", "--ignore-environment"):
            index += 1
            continue
        if token == "-u" and index + 1 < len(args):
            index += 2
            continue
        break
    return args[index:]


def _shell_c_body(program: str, args: list[str]) -> str | None:
    """The ``sh -c``/``bash -c`` body (D2.3): the argument immediately
    after a bare ``-c``, quoted already stripped by the tokenizer."""
    if program not in ("sh", "bash"):
        return None
    if "-c" not in args:
        return None
    index = args.index("-c")
    if index + 1 >= len(args):
        return None
    return args[index + 1]


#: The git global options that consume a separate value token (D2).
_GIT_VALUE_OPTIONS = frozenset({"-C", "--git-dir", "--work-tree", "-c"})

#: The git global options whose ``=`` form is self-contained.
_GIT_EQ_PREFIXES = ("--git-dir=", "--work-tree=", "--exec-path=")

#: The valueless git global options.
_GIT_FLAG_OPTIONS = frozenset({"--no-pager", "--bare", "--version"})


def _git_pushes(args: list[str]) -> bool:
    """Walk the global options (D2) and read the first non-flag token:
    the subcommand. ``git push`` (any spelling on the deny list) is the
    denied form; every other subcommand — and a git call with no
    subcommand — allows."""
    index = 0
    while index < len(args):
        token = args[index]
        if token in _GIT_VALUE_OPTIONS:
            index += 2
            continue
        if token.startswith(_GIT_EQ_PREFIXES):
            index += 1
            continue
        if token in _GIT_FLAG_OPTIONS or token == "--exec-path":
            index += 1
            continue
        if token == "-c" or (token.startswith("-c") and len(token) > 2):
            # `-c name=value` consumed above; `-cname=value` is one token.
            index += 1
            continue
        if token.startswith("-"):
            index += 1
            continue
        return token == "push"
    return False


def _verdict_for(program: str, args: list[str], segment: str) -> Verdict:
    """The deny rule over one resolved program (D2): the basename
    decides — plain, path-qualified and relative spellings of the same
    program are the same rule."""
    basename = program.rsplit("/", 1)[-1]
    if basename == "gh":
        return Denied(rule=DenyRule.GH, segment=segment)
    if basename == "cargo":
        return Denied(rule=DenyRule.CARGO, segment=segment)
    if basename == "git" and _git_pushes(args):
        return Denied(rule=DenyRule.GIT_PUSH, segment=segment)
    return Allowed()


def classify(command: str) -> Verdict:
    """The classifier over one command line (D2): every top-level
    segment's verdict; the first deny wins."""
    for segment in _split_segments(command):
        tokens = _tokens_of(segment)
        program, args = _program_and_args(tokens)
        if program == "":
            continue
        if program == "env":
            resolved = _skip_env_options(args)
            if not resolved:
                continue
            program, args = resolved[0], resolved[1:]
        body = _shell_c_body(program, args)
        if body is not None:
            verdict = classify(body)
            if isinstance(verdict, Denied):
                return verdict
            continue
        verdict = _verdict_for(program, args, segment)
        if isinstance(verdict, Denied):
            return verdict
    return Allowed()


def decide(payload: HookPayload) -> Verdict:
    """The decision mapping (D1): a non-``Bash`` tool allows (the verb
    stays correct when invoked outside the matcher; ``Bash`` is
    case-sensitive, as the matcher is), a ``Bash`` command classifies."""
    if payload.tool_name != "Bash":
        return Allowed()
    return classify(payload.command)


__all__ = [
    "HOOK_DENY_EXIT",
    "Allowed",
    "Denied",
    "DenyRule",
    "HookPayload",
    "PayloadError",
    "PayloadReason",
    "Verdict",
    "classify",
    "decide",
    "parse_payload",
]
