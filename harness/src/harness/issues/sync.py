"""The sync: one full dump, then incremental ``updatedAt`` batches (§8).

The incremental query re-fetches the boundary second (the measured,
inclusive ``updated:>=`` qualifier; stage-1 plan fact 1), so the cursor
— the max parsed instant's original string — never skips an issue.
One batch is one transaction: all upserts and the cursor commit
together or not at all (D3.6). Hitting the batch cap is typed Tooling —
a partial sync is never silently green.
"""

from dataclasses import dataclass
from datetime import datetime

from harness.clock import Clock
from harness.config import REPOSITORY_SLUG
from harness.errors import Tooling
from harness.gh.client import GhClient, Transport, rows_of
from harness.gh.issues import Issue
from harness.issues import store

#: The sync_cursor key of the issue cache's incremental position.
CURSOR_KEY = "issues_updated_at"

#: One batch limit for both modes (the full-dump cap; measured
#: headroom: ~1,445 issues total). Reaching it means the batch would be
#: partial — the operator recovers with --since or a cursor reset.
SYNC_BATCH_LIMIT = 5000

#: The sync's field list — chunk 2's read fields plus ``body`` (fact 3:
#: the bulk list carries the body, zero per-issue calls needed).
_SYNC_FIELDS = "number,title,body,state,createdAt,updatedAt,closedAt,labels,milestone"


@dataclass(frozen=True)
class SyncReport:
    """What one sync did: its mode, the row count, the cursor before and
    after, and the ``fetched_at`` stamp it wrote."""

    mode: str
    upserted: int
    cursor_before: str | None
    cursor_after: str | None
    fetched_at: str


def sync_list_argv(*, since: str | None, limit: int) -> list[str]:
    """The sync batch's argv: a full dump when ``since`` is None, the
    inclusive incremental qualifier otherwise."""
    argv = [
        "gh",
        "issue",
        "list",
        "--repo",
        REPOSITORY_SLUG,
        "--state",
        "all",
    ]
    if since is not None:
        argv += ["--search", f"updated:>={since}"]
    argv += ["--limit", str(limit), "--json", _SYNC_FIELDS]
    return argv


def sync(
    client: GhClient, conn: store.Connection, clock: Clock, *, since: str | None = None
) -> SyncReport:
    """One sync batch over the injected client, store and clock."""
    cursor_before = store.get_cursor(conn, CURSOR_KEY)
    mode = "full" if cursor_before is None and since is None else "incremental"
    rows = rows_of(
        client.call_json(
            sync_list_argv(
                since=since if since is not None else cursor_before, limit=SYNC_BATCH_LIMIT
            ),
            write=False,
        ),
        "gh issue list stdout was not a JSON array of objects",
    )
    if len(rows) >= SYNC_BATCH_LIMIT:
        raise Tooling("sync batch hit the limit; the refresh would be partial")
    issues = [Issue.from_cli_json(row) for row in rows]
    fetched_at = clock.now().isoformat()
    cursor_after = _cursor_of(issues, default=cursor_before)
    store.upsert_issues(
        conn,
        issues,
        fetched_at=fetched_at,
        cursor=(CURSOR_KEY, cursor_after) if cursor_after is not None else None,
    )
    return SyncReport(
        mode=mode,
        upserted=len(issues),
        cursor_before=cursor_before,
        cursor_after=cursor_after,
        fetched_at=fetched_at,
    )


def _cursor_of(issues: list[Issue], *, default: str | None) -> str | None:
    """The batch's cursor: the ``updatedAt`` string of the row with the
    maximum parsed instant (never a raw-string max — D3.5). A sync row
    without a parsable ``updatedAt`` is wire drift and fails loudly."""
    best: tuple[datetime, str] | None = None
    for issue in issues:
        if issue.updated_at is None:
            raise Transport("gh list row carried no updatedAt")
        instant = _parse_instant(issue.updated_at)
        if best is None or instant > best[0]:
            best = (instant, issue.updated_at)
    return default if best is None else best[1]


def _parse_instant(value: str) -> datetime:
    try:
        return datetime.fromisoformat(value)
    except ValueError as error:
        raise Transport(f"gh timestamp was not a parsable instant: {error}") from error
