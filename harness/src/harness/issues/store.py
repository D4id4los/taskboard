"""The SQLite cache: schema v1, versioned migrations, row IO (design §8).

Connection law (D3.1): WAL, ``busy_timeout=5000``, autocommit — every
multi-statement operation opens its own ``BEGIN IMMEDIATE``. No foreign
keys: the cache's consistency comes from sync's single transaction, not
referential constraints; a stray row is harmless data a later sync
replaces. GitHub-owned columns are written only by the sync/refresh
path — nothing in the package edits them locally (P6).
"""

import json
import sqlite3
from collections.abc import Iterable, Iterator
from contextlib import contextmanager
from dataclasses import dataclass
from pathlib import Path

from harness.clock import Clock
from harness.errors import ExitCode, HarnessError, Tooling
from harness.gh.client import GhClient, Transport
from harness.gh.issues import Issue, comments_page_argv, issue_get
from harness.issues.markers import ParsedLink, parse_link_markers

#: The current schema version; a store file below it migrates forward on
#: open (D3.3).
SCHEMA_VERSION = 1

#: The verbatim gh CLI spelling of an open row (D3.2: sync is the only
#: writer, nothing translates); rank/due compare against this constant.
OPEN_STATE = "OPEN"

#: The connection type the store hands out (the pragmas are the point;
#: the alias keeps callers' annotations short).
Connection = sqlite3.Connection

#: Ordered, idempotent migrations: every statement is ``IF NOT EXISTS``,
#: so replaying one is a no-op and a foreign object is never clobbered.
MIGRATIONS: tuple[tuple[int, tuple[str, ...]], ...] = (
    (
        1,
        (
            "CREATE TABLE IF NOT EXISTS schema_version (version INTEGER NOT NULL)",
            """
            CREATE TABLE IF NOT EXISTS issue (
                number      INTEGER PRIMARY KEY,
                title       TEXT NOT NULL,
                body        TEXT,
                state       TEXT NOT NULL,
                labels_json TEXT NOT NULL,
                milestone   TEXT,
                created_at  TEXT,
                updated_at  TEXT,
                closed_at   TEXT,
                fetched_at  TEXT NOT NULL
            )
            """,
            "CREATE INDEX IF NOT EXISTS idx_issue_state ON issue(state)",
            "CREATE INDEX IF NOT EXISTS idx_issue_updated_at ON issue(updated_at)",
            """
            CREATE TABLE IF NOT EXISTS enrichment (
                number                   INTEGER PRIMARY KEY,
                next_look_at             TEXT,
                upstream_last_checked_at TEXT,
                upstream_note            TEXT,
                triage_state             TEXT,
                updated_at               TEXT NOT NULL
            )
            """,
            """
            CREATE TABLE IF NOT EXISTS issue_link (
                number INTEGER NOT NULL,
                other  INTEGER NOT NULL,
                kind   TEXT NOT NULL,
                PRIMARY KEY (number, other, kind)
            )
            """,
            """
            CREATE TABLE IF NOT EXISTS chunk_link (
                run_id   TEXT NOT NULL,
                chunk_id TEXT NOT NULL,
                number   INTEGER NOT NULL,
                PRIMARY KEY (run_id, chunk_id, number)
            )
            """,
            """
            CREATE TABLE IF NOT EXISTS outbox (
                id              INTEGER PRIMARY KEY AUTOINCREMENT,
                idempotency_key TEXT NOT NULL UNIQUE,
                verb            TEXT NOT NULL,
                payload_json    TEXT NOT NULL,
                state           TEXT NOT NULL,
                attempts        INTEGER NOT NULL DEFAULT 0,
                created_at      TEXT NOT NULL,
                sent_at         TEXT,
                last_error      TEXT
            )
            """,
            "CREATE INDEX IF NOT EXISTS idx_outbox_state ON outbox(state, id)",
            """
            CREATE TABLE IF NOT EXISTS sync_cursor (
                key        TEXT PRIMARY KEY,
                value      TEXT NOT NULL,
                updated_at TEXT NOT NULL
            )
            """,
        ),
    ),
)

#: The issue row's column order — every read spells it through here so
#: the mapping below never drifts from the DDL.
_ISSUE_COLUMNS = (
    "number, title, body, state, labels_json, milestone, "
    "created_at, updated_at, closed_at, fetched_at"
)

_UPSERT_ISSUE = (
    f"INSERT INTO issue ({_ISSUE_COLUMNS}) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?) "
    "ON CONFLICT(number) DO UPDATE SET title=excluded.title, body=excluded.body, "
    "state=excluded.state, labels_json=excluded.labels_json, milestone=excluded.milestone, "
    "created_at=excluded.created_at, updated_at=excluded.updated_at, closed_at=excluded.closed_at, "
    "fetched_at=excluded.fetched_at"
)


class NotCached(HarnessError):
    """The requested issue is not in the cache (exit 3)."""

    exit_code = ExitCode.REFUSED


@dataclass(frozen=True)
class StoredIssue:
    """One cached issue row, read back typed."""

    number: int
    title: str
    body: str | None
    state: str
    labels: tuple[str, ...]
    milestone: str | None
    created_at: str | None
    updated_at: str | None
    closed_at: str | None
    fetched_at: str


@dataclass(frozen=True)
class Enrichment:
    """One private-enrichment row (never a GitHub-owned field)."""

    number: int
    next_look_at: str | None
    upstream_last_checked_at: str | None
    upstream_note: str | None
    triage_state: str | None
    updated_at: str


def connect(path: Path) -> sqlite3.Connection:
    """Open the store file with the connection law's pragmas (D3.1)."""
    path.parent.mkdir(parents=True, exist_ok=True)
    conn = sqlite3.connect(path, isolation_level=None)
    conn.execute("PRAGMA journal_mode=WAL")
    conn.execute("PRAGMA busy_timeout=5000")
    return conn


@contextmanager
def transaction(conn: sqlite3.Connection) -> Iterator[sqlite3.Connection]:
    """One ``BEGIN IMMEDIATE`` unit: all-or-nothing, ROLLBACK on any error."""
    conn.execute("BEGIN IMMEDIATE")
    try:
        yield conn
    except BaseException:
        conn.execute("ROLLBACK")
        raise
    conn.execute("COMMIT")


def migrate(conn: sqlite3.Connection) -> int:
    """Apply every pending migration in one transaction; return the
    final version. A second call on a current file applies zero
    statements (the version row is rewritten only when something ran)."""
    with transaction(conn):
        conn.execute("CREATE TABLE IF NOT EXISTS schema_version (version INTEGER NOT NULL)")
        row = conn.execute("SELECT version FROM schema_version").fetchone()
        current = _version_cell(row)
        final = current
        for target, statements in MIGRATIONS:
            if target <= current:
                continue
            for statement in statements:
                conn.execute(statement)
            final = target
        if final != current:
            conn.execute("DELETE FROM schema_version")
            conn.execute("INSERT INTO schema_version (version) VALUES (?)", (final,))
    return final


def upsert_issues(
    conn: sqlite3.Connection,
    issues: Iterable[Issue],
    *,
    fetched_at: str,
    cursor: tuple[str, str] | None = None,
) -> int:
    """Insert-or-overwrite the GitHub-owned fields of each row, stamping
    ``fetched_at``; rows outside the batch keep their previous stamp.
    When ``cursor`` carries a (key, value) row it is written in the
    same transaction — one sync batch is all-or-nothing including the
    cursor (D3.6)."""
    count = 0
    with transaction(conn):
        for issue in issues:
            _upsert_issue(conn, issue, fetched_at)
            count += 1
        if cursor is not None:
            key, value = cursor
            conn.execute(
                "INSERT INTO sync_cursor (key, value, updated_at) VALUES (?, ?, ?) "
                "ON CONFLICT(key) DO UPDATE SET value=excluded.value, "
                "updated_at=excluded.updated_at",
                (key, value, fetched_at),
            )
    return count


def upsert_with_links(
    conn: sqlite3.Connection, issue: Issue, *, fetched_at: str, links: Iterable[ParsedLink]
) -> StoredIssue:
    """One refreshed target: the row upsert and the link-set rewrite
    (delete-then-insert, set semantics) commit together (D3.14)."""
    with transaction(conn):
        _upsert_issue(conn, issue, fetched_at)
        conn.execute("DELETE FROM issue_link WHERE number = ?", (issue.number,))
        for link in links:
            conn.execute(
                "INSERT OR IGNORE INTO issue_link (number, other, kind) VALUES (?, ?, ?)",
                (link.number, link.other, link.kind),
            )
    stored = get_issue(conn, issue.number)
    if stored is None:
        raise Tooling("refreshed issue row vanished from the store")
    return stored


def refresh_target(client: GhClient, conn: Connection, number: int, *, clock: Clock) -> StoredIssue:
    """The read-before-write helper (D3.14): ``issue_get`` FIRST — the
    call-order pin every acting verb's test relies on — then the
    comment pages scanned for link markers, then one transaction
    committing the fresh row and its link set. P6: the write path
    never builds a request off a stale cached row."""
    issue = issue_get(client, number)
    links = _scan_links(client, number)
    return upsert_with_links(conn, issue, fetched_at=clock.now().isoformat(), links=links)


def _scan_links(client: GhClient, number: int) -> tuple[ParsedLink, ...]:
    """Every link marker across the issue's comment pages (count-paged
    per F8); duplicate markers collapse into one link row."""
    links: dict[tuple[int, int, str], ParsedLink] = {}
    page = 1
    while True:
        response = client.call(
            comments_page_argv(number, page, per_page=client.policy.per_page), write=False
        )
        rows = response.json_body
        if not isinstance(rows, list):
            raise Transport("comments page was not a JSON array")
        for row in rows:
            if not isinstance(row, dict):
                raise Transport("comments page row was not a JSON object")
            body = row.get("body")
            if isinstance(body, str):
                for link in parse_link_markers(body, number=number):
                    links[(link.number, link.other, link.kind)] = link
        if len(rows) < client.policy.per_page:
            return tuple(links.values())
        page += 1


def get_issue(conn: sqlite3.Connection, number: int) -> StoredIssue | None:
    row = conn.execute(f"SELECT {_ISSUE_COLUMNS} FROM issue WHERE number = ?", (number,)).fetchone()
    if row is None:
        return None
    return _stored_issue(tuple(row))


def search_issues(conn: sqlite3.Connection, needle: str, *, limit: int) -> tuple[StoredIssue, ...]:
    """Case-insensitive substring over title and body; ``%``/``_`` in
    the needle are literals (escaped), never wildcards."""
    escaped = needle.replace("\\", "\\\\").replace("%", "\\%").replace("_", "\\_")
    pattern = f"%{escaped.lower()}%"
    rows = conn.execute(
        f"SELECT {_ISSUE_COLUMNS} FROM issue "
        "WHERE lower(title) LIKE ? ESCAPE '\\' OR lower(coalesce(body, '')) LIKE ? ESCAPE '\\' "
        "ORDER BY number LIMIT ?",
        (pattern, pattern, limit),
    ).fetchall()
    return tuple(_stored_issue(tuple(row)) for row in rows)


def get_enrichment(conn: sqlite3.Connection, number: int) -> Enrichment | None:
    row = conn.execute(
        "SELECT number, next_look_at, upstream_last_checked_at, upstream_note, "
        "triage_state, updated_at FROM enrichment WHERE number = ?",
        (number,),
    ).fetchone()
    if row is None:
        return None
    cells = tuple(row)
    return Enrichment(
        number=_required_int(cells[0], "enrichment row number is not an integer"),
        next_look_at=_optional_text(cells[1]),
        upstream_last_checked_at=_optional_text(cells[2]),
        upstream_note=_optional_text(cells[3]),
        triage_state=_optional_text(cells[4]),
        updated_at=_required_text(cells[5], "enrichment row updated_at is not a string"),
    )


def put_enrichment(conn: sqlite3.Connection, enrichment: Enrichment) -> None:
    """Write one full enrichment row (the caller merges with the
    existing one — this is the private-write side of P6)."""
    with transaction(conn):
        conn.execute(
            "INSERT INTO enrichment (number, next_look_at, upstream_last_checked_at, "
            "upstream_note, triage_state, updated_at) VALUES (?, ?, ?, ?, ?, ?) "
            "ON CONFLICT(number) DO UPDATE SET next_look_at=excluded.next_look_at, "
            "upstream_last_checked_at=excluded.upstream_last_checked_at, "
            "upstream_note=excluded.upstream_note, triage_state=excluded.triage_state, "
            "updated_at=excluded.updated_at",
            (
                enrichment.number,
                enrichment.next_look_at,
                enrichment.upstream_last_checked_at,
                enrichment.upstream_note,
                enrichment.triage_state,
                enrichment.updated_at,
            ),
        )


def get_cursor(conn: sqlite3.Connection, key: str) -> str | None:
    row = conn.execute("SELECT value FROM sync_cursor WHERE key = ?", (key,)).fetchone()
    if row is None:
        return None
    return _optional_text(_first_cell(tuple(row)))


def put_cursor(conn: sqlite3.Connection, key: str, value: str, *, updated_at: str) -> None:
    with transaction(conn):
        conn.execute(
            "INSERT INTO sync_cursor (key, value, updated_at) VALUES (?, ?, ?) "
            "ON CONFLICT(key) DO UPDATE SET value=excluded.value, updated_at=excluded.updated_at",
            (key, value, updated_at),
        )


def open_issues_with_look(conn: sqlite3.Connection) -> Iterator[tuple[StoredIssue, str | None]]:
    """Every open cached row joined with its scheduled look, in number
    order — the ``issue due`` listing's reader."""
    rows = conn.execute(
        "SELECT issue.number, issue.title, issue.body, issue.state, issue.labels_json, "
        "issue.milestone, issue.created_at, issue.updated_at, issue.closed_at, "
        "issue.fetched_at, enrichment.next_look_at "
        "FROM issue LEFT JOIN enrichment ON issue.number = enrichment.number "
        "WHERE issue.state = ? ORDER BY issue.number",
        (OPEN_STATE,),
    ).fetchall()
    for row in rows:
        cells = tuple(row)
        yield _stored_issue(cells[:10]), _optional_text(cells[10])


# --- private cell narrowers (the store's wire-drift discipline: the
# --- identity columns we wrote must read back typed, or fail loudly) ---


def _upsert_issue(conn: sqlite3.Connection, issue: Issue, fetched_at: str) -> None:
    """The parameter-bound upsert of one GitHub-owned row (no
    transaction of its own — the caller owns the boundary)."""
    conn.execute(
        _UPSERT_ISSUE,
        (
            issue.number,
            issue.title,
            issue.body,
            issue.state,
            json.dumps(sorted(issue.labels), separators=(",", ":")),
            issue.milestone,
            issue.created_at,
            issue.updated_at,
            issue.closed_at,
            fetched_at,
        ),
    )


def _first_cell(row: tuple[object, ...]) -> object:
    return row[0]


def _version_cell(row: tuple[object, ...] | None) -> int:
    # An absent row is version 0 (D3.3): the store file exists but no
    # migration has ever run on it.
    if row is None:
        return 0
    value = row[0]
    if isinstance(value, int) and not isinstance(value, bool):
        return value
    raise Tooling("schema_version row is not a single integer")


def _required_int(value: object, cause: str) -> int:
    if isinstance(value, int) and not isinstance(value, bool):
        return value
    raise Tooling(cause)


def _required_text(value: object, cause: str) -> str:
    if isinstance(value, str):
        return value
    raise Tooling(cause)


def _optional_text(value: object) -> str | None:
    return value if isinstance(value, str) else None


def _labels_of(cell: object) -> tuple[str, ...]:
    if not isinstance(cell, str):
        raise Tooling("issue row labels_json is not a string")
    decoded = json.loads(cell)
    if not isinstance(decoded, list):
        raise Tooling("issue row labels_json is not a JSON array")
    return tuple(_required_text(item, "labels_json item is not a string") for item in decoded)


def _stored_issue(row: tuple[object, ...]) -> StoredIssue:
    return StoredIssue(
        number=_required_int(row[0], "issue row number is not an integer"),
        title=_required_text(row[1], "issue row title is not a string"),
        body=_optional_text(row[2]),
        state=_required_text(row[3], "issue row state is not a string"),
        labels=_labels_of(row[4]),
        milestone=_optional_text(row[5]),
        created_at=_optional_text(row[6]),
        updated_at=_optional_text(row[7]),
        closed_at=_optional_text(row[8]),
        fetched_at=_required_text(row[9], "issue row fetched_at is not a string"),
    )
