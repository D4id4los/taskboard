"""The queue's shared seams (stage-1 chunk-2 plan §5): injected, never
constructed inside the effects — the orchestrator-Seams law applied to
the queue. ``home`` is the leases home (the orchestrator's wiring
passes the harness home; leases live under ``<home>/leases``) and the
batch bodies write under ``<home>/runs/queue-<batch_id>/``.
``watch_script`` is the ``pr-watch.sh`` copy the evidence wait calls.
``proc_root`` feeds the teardown's lease-liveness read; tests inject a
fake proc tree."""

import sqlite3
from collections.abc import Mapping
from dataclasses import dataclass, field
from pathlib import Path

from harness.clock import Clock
from harness.dispatch.ledger import log_run_event
from harness.gh.client import GhClient
from harness.logstore import EventKind, EventStore
from harness.runner import SubprocessRunner
from harness.sleep import Sleeper


@dataclass(frozen=True)
class QueueSeams:
    """Everything a queue effect acts through."""

    main_checkout: Path
    runner: SubprocessRunner
    client: GhClient
    ledger: sqlite3.Connection
    store: EventStore
    clock: Clock
    sleeper: Sleeper
    home: Path
    scratch_dir: Path
    watch_script: Path
    proc_root: Path
    #: The target-dir helper's environment deltas (the orchestrator's
    #: ``target_env``); keeps the build tests hermetic of the host's
    #: ``/var/tmp`` layout.
    target_env: Mapping[str, str] = field(default_factory=dict)


def queue_note(seams: QueueSeams, data: dict[str, object]) -> None:
    """One ``dispatch.queue`` NOTE with ``run_id=None`` — the queue has
    no walk of its own (plan D14). The effects pass their ``action``
    and facts in ``data``."""
    log_run_event(
        seams.ledger,
        seams.store,
        seams.clock,
        kind=EventKind.NOTE,
        data={"verb": "dispatch.queue", **data},
        run_id=None,
    )
