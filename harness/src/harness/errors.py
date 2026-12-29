"""Typed errors and the exit-code contract (design §5).

Every verb resolves to exactly one exit code through
:func:`exit_code_for`: a successful/checked :class:`Outcome` or a typed
:class:`HarnessError` variant. The codes are law, shared with
``scripts/lane-watch.sh``: "red" and "could not check" are never
conflated.
"""

import enum


class ExitCode(enum.IntEnum):
    """The six-slot contract; every verb maps onto exactly one."""

    OK = 0
    RED = 1
    PENDING = 2
    REFUSED = 3
    USAGE = 4
    TOOLING = 5


class Outcome(enum.Enum):
    """The checked-condition verdicts a verb's payload can carry."""

    OK = "ok"
    RED = "red"
    PENDING = "pending"


class HarnessError(Exception):
    """Base class of every typed verb error.

    The base maps conservatively to TOOLING: an unmapped error means
    "could not check", never "red". ``detail()`` projects the variant's
    structured payload (D3.17, D15) for ``output.error_document`` to
    merge into the JSON error object after ``kind`` — the default is
    empty, so existing documents stay byte-identical.
    """

    exit_code: ExitCode = ExitCode.TOOLING

    def detail(self) -> dict[str, object]:
        """The structured payload merged into the JSON error document
        (D15): variants with typed fields override this; the default is
        empty, so existing error documents gain no key."""
        return {}


class Usage(HarnessError):
    """The caller misused the verb (exit 4)."""

    exit_code = ExitCode.USAGE


class Refused(HarnessError):
    """A precondition or guard did not hold; nothing changed (exit 3).

    ``reason`` is the typed variant name (``"DoctorFloor"``, a guard's
    name). ``stdout`` carries the doctor seam's captured output (D6):
    the doctor-copy run's stdout, so the refusal event can log it and
    ``detail()`` can project it — the error document's kind stays
    ``Refused``.
    """

    exit_code = ExitCode.REFUSED

    def __init__(self, reason: str, *, stdout: str | None = None) -> None:
        super().__init__(reason)
        self.reason = reason
        self.stdout = stdout

    def detail(self) -> dict[str, object]:
        if self.stdout is None:
            return {}
        return {"stdout": self.stdout}


class Tooling(HarnessError):
    """A tooling or transport failure — could not check (exit 5)."""

    exit_code = ExitCode.TOOLING

    def __init__(self, cause: str) -> None:
        super().__init__(cause)
        self.cause = cause


def exit_code_for(result: Outcome | HarnessError) -> int:
    """Map a verb's outcome or error onto the contract's exit code."""
    if isinstance(result, HarnessError):
        return int(result.exit_code)
    match result:
        case Outcome.OK:
            return int(ExitCode.OK)
        case Outcome.RED:
            return int(ExitCode.RED)
        case Outcome.PENDING:
            return int(ExitCode.PENDING)
