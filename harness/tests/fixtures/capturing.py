"""A recording runner that also captures ``--input`` request payloads.

The write verbs unlink their request files best-effort after the call
(D2.19), so the wire payload is only observable mid-flight: this fake
parses each ``--input`` file at the moment gh would have read it.
"""

import json
from collections.abc import Sequence
from pathlib import Path

from harness.runner import FakeResult, FakeRunner, RunResult


class CapturingRunner(FakeRunner):
    """FakeRunner that records every ``--input`` file's parsed content."""

    def __init__(self, scripted: Sequence[FakeResult]) -> None:
        super().__init__(scripted)
        self.request_payloads: list[dict[str, object]] = []

    def run(self, argv: Sequence[str]) -> RunResult:
        elements = list(argv)
        for index, element in enumerate(elements):
            if element == "--input" and index + 1 < len(elements):
                self.request_payloads.append(
                    json.loads(Path(elements[index + 1]).read_text(encoding="utf-8"))
                )
        return super().run(argv)
