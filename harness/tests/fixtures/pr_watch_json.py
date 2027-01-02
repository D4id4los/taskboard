"""Canned ``pr-watch.sh status --json`` documents (F-P2).

The builders reproduce the script's wire layout exactly
(``scripts/pr-watch.sh:188-197``) — one place that would break loudly if
the script's document ever changed and the parser with it:

- ``pr`` is a JSON **string** (the script builds it with ``--arg``).
- ``counts`` are derived from the check rows, exactly as the script's
  tally loop derives them.
- ``checks`` rows carry ``{class, name, durationSeconds, url, required}``
  (the ``required`` verdict is the script's, from the ``--required`` list
  the harness passes — #2521); ``failedExcerpts`` rows carry
  ``{name, excerpt}`` for FAIL rows only.
- ``counts`` tally the REQUIRED rows; advisory rows (``required: false``)
  tally under ``advisory`` — exactly the script's two tally loops.
"""

import json
from typing import Any


def check_row(
    *,
    check_class: str = "PASS",
    name: str = "check",
    duration_seconds: int | None = None,
    url: str | None = None,
    required: bool = True,
) -> dict[str, Any]:
    """One ``checks`` row of the script's document."""
    return {
        "class": check_class,
        "name": name,
        "durationSeconds": duration_seconds,
        "url": url,
        "required": required,
    }


def excerpt_row(*, name: str = "check", excerpt: str = "error: boom") -> dict[str, Any]:
    """One ``failedExcerpts`` row of the script's document."""
    return {"name": name, "excerpt": excerpt}


def status_document(
    *,
    pr: str = "5",
    state: str = "OPEN",
    merge_state_status: str = "CLEAN",
    behind: bool = False,
    head_ref_name: str = "feat/branch",
    base_ref_name: str = "main",
    head_ref_oid: str = "a" * 40,
    checks: tuple[dict[str, Any], ...] = (),
    failed_excerpts: tuple[dict[str, Any], ...] = (),
) -> bytes:
    """The exact F-P2 document shape with the counts tallied from ``checks``."""

    def tally(rows: tuple[dict[str, Any], ...]) -> dict[str, int]:
        classes = [row["class"] for row in rows]
        return {
            "pass": classes.count("PASS"),
            "fail": classes.count("FAIL"),
            "pending": classes.count("PENDING"),
            "skip": classes.count("SKIP"),
        }

    required = tuple(row for row in checks if row.get("required", True))
    advisory = tuple(row for row in checks if not row.get("required", True))
    return json.dumps(
        {
            "pr": pr,
            "state": state,
            "mergeStateStatus": merge_state_status,
            "behind": behind,
            "headRefName": head_ref_name,
            "baseRefName": base_ref_name,
            "headRefOid": head_ref_oid,
            "counts": tally(required),
            "advisory": tally(advisory),
            "checks": list(checks),
            "failedExcerpts": list(failed_excerpts),
        }
    ).encode()
