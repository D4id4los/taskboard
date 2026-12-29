"""The doctor seam (design §9, plan D6): the current-copy discipline.

The harness never runs the main checkout's on-disk doctor (#2286): it
fetches ``origin/main:scripts/worktree-doctor.sh`` and executes that
copy with ``WORKTREE_DOCTOR_ROOT`` anchored at the main checkout. The
copy is unlinked in a ``finally`` — leaving a second doctor copy on
disk is exactly the stale-copy hazard the guard exists for. The doctor
is run only as ``create``'s precondition and as ``prune --apply``'s
actor — never for information alone (no dry-run switch, design §1
fact 9); no floor, budget or grace rule is re-implemented here (P2).
"""

import contextlib
import uuid
from dataclasses import dataclass
from pathlib import Path

from harness.errors import Refused, Tooling
from harness.runner import SubprocessRunner


@dataclass(frozen=True)
class DoctorRun:
    """One doctor execution.

    ``output_path`` names the fetched copy, which is unlinked before the
    return — its recorded semantic is provenance for the log line, not a
    readable handle (D6). ``stdout`` carries the captured output for the
    refusal event (the logstore spills over 4 KiB).
    """

    exit_code: int
    output_path: Path
    stdout: str


def check(main_checkout: Path, runner: SubprocessRunner, scratch_dir: Path) -> DoctorRun:
    """Fetch a CURRENT doctor copy, run it anchored at the main
    checkout; a nonzero exit raises :class:`Refused` (``DoctorFloor``)
    with the captured stdout as the refusal detail."""
    main = main_checkout.resolve()
    fetched = runner.run(["git", "-C", str(main), "show", "origin/main:scripts/worktree-doctor.sh"])
    if fetched.returncode != 0:
        # origin/main unresolvable or the file missing: the doctor's own
        # stale-copy condition — fail closed here too.
        raise Tooling("git show origin/main:scripts/worktree-doctor.sh failed")

    scratch_dir.mkdir(parents=True, exist_ok=True)
    scratch_dir.chmod(0o700)
    script = scratch_dir / f"worktree-doctor-{uuid.uuid4().hex}.sh"
    script.write_bytes(fetched.stdout)
    script.chmod(0o700)
    try:
        run = runner.run(["env", f"WORKTREE_DOCTOR_ROOT={main}", "bash", str(script)])
    finally:
        with contextlib.suppress(OSError):
            script.unlink()

    doctor_run = DoctorRun(
        exit_code=run.returncode,
        output_path=script,
        stdout=run.stdout.decode(errors="replace"),
    )
    if doctor_run.exit_code != 0:
        raise Refused("DoctorFloor", stdout=doctor_run.stdout)
    return doctor_run
