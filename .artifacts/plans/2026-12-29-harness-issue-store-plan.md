# [Plan] Chunk 3 — Issue store: cache, enrichment, ranking, due looks, outbox

- **Date**: 2026-12-29
- **Issue**: #2385 (chunk 3 of the pipeline-harness implementation dispatch
  plan); milestone `pipeline-harness`
- **Branch**: `dx/harness-issue-store` (created by the dispatcher off the
  fetched `origin/main`; chunk 2 landed on it: `6e050fd37`, `e12f6de36`,
  `252e83544`, `b0c0b565e`, `a3a8ed8f7`)
- **Stage**: 1 (planning) — this document is the chunk's binding
  implementation spec; stage 2 executes it TDD-first, stage 3 reviews it
  against the dispatch acceptance list
- **Normative inputs**: design plan §3, §4, §8, §15
  (`.artifacts/plans/2026-12-29-pipeline-harness-design-plan.md`;
  §8 = lines 556–605); dispatch plan §1 and §4
  (`.artifacts/plans/2026-12-29-pipeline-harness-implementation-dispatch-plan.md`,
  §4 = lines 505–624); `AGENTS.md` §5 and §7
- **Stage prompts**: not reproduced here — dispatch §4 carries Prompts
  3.1/3.2/3.3 verbatim (lines 545–624); stage 2 and 3 read them from
  there, and this plan binds them through its decisions (§2), DDL (§3)
  and test catalogue (§5–§7)

## 0. Summary

Chunk 3 adds the `harness/src/harness/issues/` package — the SQLite
cache (schema v1, versioned migrations), the sync (full dump, then
incremental by `updatedAt` with the boundary second re-fetched), the
pure ranking, the due-look verbs, the outbox with replay, the
comment-marker parser — and wires cache-awareness into the CLI:
`issue sync`, store-backed `issue show`/`search`, `issue rank`, `issue
due`, `issue snooze`, `issue look`, `issue outbox list`/`retry`, and
read-before-write on every acting verb of chunk 2 via one helper.
GitHub stays authoritative (P6): the store is a pull cache plus private
enrichment; it never edits a GitHub-owned field locally.

## 1. Context & verified facts (anchored; measured 2026-12-29)

All `gh` measurements are read-only against `D4id4los/taskboard`,
gh 2.102.0, from this worktree.

1. **The incremental search works, inclusive on the boundary.**
   `gh issue list --repo D4id4los/taskboard --state all --search
   "updated:>=2026-12-29T21:48:32Z" --limit 50` accepted the ISO-8601
   timestamp (with `T` and `Z`) and returned the boundary issue #2405
   itself (its `updatedAt` equals the qualifier; result set 2 rows, min
   = the boundary instant, max `2026-12-29T22:08:29Z`; both calls exit
   0). The boundary second is therefore re-fetched by an inclusive
   qualifier, exactly the design's mechanism (§8 Sync).
2. **Closed issues ride along under `--state all`.** The same query
   over a 9-day window returned 310 rows: 218 closed, 92 open. The
   incremental sync sees state transitions (open→closed) without a
   second query.
3. **`gh issue list --json` carries `body` in the bulk list.**
   `--json number,title,body,state,updatedAt` returned a full body for
   #2405 (1,383 chars). The full dump can populate the store's `body`
   column with zero per-issue calls. (Chunk 2's `issue_list_argv`,
   `harness/src/harness/gh/issues.py:188-201`, does not request `body`
   — its readers don't need it; sync gets its own argv builder.)
4. **Comments are NOT bulk-fetchable.** `gh issue list --json
   comments` returned empty arrays in list mode. The `issue_link`
   table therefore cannot be filled by bulk sync; it is filled lazily
   per refreshed issue (decision D3.13).
5. **Repository scale**: 1,445 issues total (open+closed) — comfortable
   headroom under the 5,000 full-dump cap; ~310 updates in the last 9
   days under the 5,000 incremental cap.
6. **Milestones on the repo** (`gh api repos/D4id4los/taskboard/milestones`):
   `v0.1.0` (#1, 0 open), `v0.2` (#6, 4 open), `nextcloud-files-sync`
   (#7, 0 open), `pipeline-harness` (#8, 9 open). The configured
   ranking order defaults to the active wave first (D3.20).
7. **The seams chunk 3 extends** (all read this session):
   `harness/src/harness/clock.py` (`Clock`/`FrozenClock`/`SystemClock`),
   `runner.py` (`SubprocessRunner`, `FakeRunner` replays scripted
   `FakeResult`s in order and records every call), `errors.py`
   (`ExitCode` 0/1/2/3/4/5, `HarnessError` family,
   `exit_code_for`), `config.py` (`harness_home`, `REPOSITORY_SLUG`),
   `logstore.py` (`EventKind`, `EventStore`, `append`),
   `output.py` (`envelope`, `render_json`, `error_document`,
   `render_table`), `cli.py` (declarative `VerbSpec` table at
   `cli.py:512-657`; `Seams` carries runner/env/isatty/clock/sleeper;
   `main` parses, wires, renders), `gh/client.py` (`GhClient` tri-carrier
   `call`/`call_json`/`call_ok`, bounded retry, `marker_key`/
   `marker_line` at `client.py:96-103`, `GhPolicy` per_page=100),
   `gh/issues.py` (typed `Issue` with `from_cli_json` already reading
   `body`, guarded writes, the paged marker scan `_scan_marker` at
   `issues.py:453-475`), `gh/milestones.py`, `gh/labels.py`
   (`validate_labels`, the AGENTS-drift parsers).
8. **Chunk-2 tests that pin current acting-verb call shapes**
   (they change in this chunk — see §8): `tests/test_cli_gh.py`
   `_WRITE_CASES` + `test_issue_write_verbs_route_and_render`
   (`test_cli_gh.py:193-331`), `test_issue_show_json_envelope`
   (`:119-130`), `test_issue_search_json_envelope_and_rows`
   (`:74-101`), `test_issue_search_human_rows_are_structural`
   (`:103-116`); the library-level `tests/test_gh_issues.py` pins the
   gh verbs themselves, which chunk 3 does not modify — those tests
   stay untouched.
9. **The live smoke tier** (`tests/smoke/test_live_gh.py:27-43`) runs
   `issue search` and `labels-check` against the real repository under
   `HARNESS_SMOKE=1`, asserting `code in {0, 1}`. Store-backed search
   on an empty store would exit 3 and fail that smoke — the smoke
   gains `issue sync` first (§7, test L1).
10. **Facts 20 (design §1)**: GitHub issues have no custom fields
    (Projects v2 only), so blocked-by relations come from the comment
    markers chunk 2 writes (`LINK_LINE_FORMATS`,
    `issues.py:405-409`: `Related: #n`, `Blocked by: #n`,
    `Blocks: #n`).

## 2. Decisions (each binding; a stage-2 deviation needs a recorded reason)

**D3.1 — Store location, connection, thread model.** The database file
is `<harness_home>/issues.db` — the name design §6's layout line
already fixes — via a new `config.issues_db_path(env) =
harness_home(env) / "issues.db"`. Mutable state stays outside the
checkout (Q6). `issues/store.py:connect(path) -> sqlite3.Connection`
sets, in order: `PRAGMA journal_mode=WAL`, `PRAGMA busy_timeout=5000`,
and `isolation_level=None` (autocommit; every multi-statement
operation opens an explicit `BEGIN IMMEDIATE`), leaving
`foreign_keys` off. **No foreign keys in v1**: the store is a cache
whose consistency is guaranteed by sync's single transaction (D3.6),
not by referential constraints; cross-table orphans are harmless rows
a later sync or refresh replaces. Connections are per-verb, single
threaded — no check_same_thread games.

**D3.2 — Schema v1 DDL.** Design §8's six tables verbatim, plus the
version table of D3.3. Column spellings:

```sql
CREATE TABLE IF NOT EXISTS schema_version (version INTEGER NOT NULL);

CREATE TABLE IF NOT EXISTS issue (
    number      INTEGER PRIMARY KEY,   -- GitHub's issue number
    title       TEXT NOT NULL,
    body        TEXT,                  -- gh list rows may carry null
    state       TEXT NOT NULL,         -- verbatim gh spelling: 'OPEN' | 'CLOSED'
    labels_json TEXT NOT NULL,         -- canonical JSON array of names, sorted
    milestone   TEXT,                  -- milestone title or NULL
    created_at  TEXT,
    updated_at  TEXT,                  -- GitHub's updatedAt (Zulu ISO)
    closed_at   TEXT,
    fetched_at  TEXT NOT NULL          -- the injected clock's instant of the upsert
);
CREATE INDEX IF NOT EXISTS idx_issue_state ON issue(state);
CREATE INDEX IF NOT EXISTS idx_issue_updated_at ON issue(updated_at);

CREATE TABLE IF NOT EXISTS enrichment (
    number                   INTEGER PRIMARY KEY,
    next_look_at             TEXT,     -- NULL = never snoozed
    upstream_last_checked_at TEXT,
    upstream_note            TEXT,
    triage_state             TEXT,     -- reserved for chunk 8; NULL in v1
    updated_at               TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS issue_link (
    number INTEGER NOT NULL,          -- the issue whose comment carries the marker
    other  INTEGER NOT NULL,          -- the referenced issue number
    kind   TEXT NOT NULL,             -- 'related' | 'blocked-by' | 'blocks'
    PRIMARY KEY (number, other, kind)
);

CREATE TABLE IF NOT EXISTS chunk_link (
    run_id   TEXT NOT NULL,
    chunk_id TEXT NOT NULL,
    number   INTEGER NOT NULL,
    PRIMARY KEY (run_id, chunk_id, number)
);

CREATE TABLE IF NOT EXISTS outbox (
    id              INTEGER PRIMARY KEY AUTOINCREMENT,
    idempotency_key TEXT NOT NULL UNIQUE,   -- marker_key(verb, number, payload)
    verb            TEXT NOT NULL,
    payload_json    TEXT NOT NULL,          -- canonical JSON of the verb's args
    state           TEXT NOT NULL,          -- 'pending' | 'sent'
    attempts        INTEGER NOT NULL DEFAULT 0,
    created_at      TEXT NOT NULL,
    sent_at         TEXT,
    last_error      TEXT
);
CREATE INDEX IF NOT EXISTS idx_outbox_state ON outbox(state, id);

CREATE TABLE IF NOT EXISTS sync_cursor (
    key        TEXT PRIMARY KEY,      -- 'issues_updated_at'
    value      TEXT NOT NULL,         -- the max updatedAt of the last batch
    updated_at TEXT NOT NULL
);
```

Rationale for the contested points: `state` stores gh's own CLI
spelling verbatim (D2.15's wire-fidelity discipline — sync is the only
writer, and rank/due compare against the `"OPEN"` constant; no
silent translation). `labels_json` is the sorted canonical JSON array
so label-set comparisons and round-trips are stable. `milestone`
stores the title (the gh list shape and the ranking key's unit).
Timestamps are stored exactly as gh delivered them; comparisons that
need chronology parse to instants (D3.5). `chunk_link` has no writer
in this chunk (the orchestrator writes it, §13) — the table exists so
chunk 8 needs a migration v2 only for the milestone cache, not for its
own linkage. `enrichment.triage_state` is likewise a reserved NULL
column.

**D3.3 — Migration mechanism.** `issues/store.py` carries
`SCHEMA_VERSION = 1` and
`MIGRATIONS: tuple[tuple[int, tuple[str, ...]], ...]` — an ordered
list of `(target_version, statements)` where every statement is
idempotent (`CREATE TABLE IF NOT EXISTS`, `CREATE INDEX IF NOT
EXISTS`). `migrate(conn) -> int`: one `BEGIN IMMEDIATE`
transaction that (a) creates `schema_version` if absent, (b) reads the
current version (absent row ⇒ 0), (c) applies each migration with
`target_version > current` in list order, (d) rewrites the single
version row (`DELETE` + `INSERT`), (e) commits, and returns the final
version. A second call on a v1 file applies zero statements.
**"Schema v0" is the empty/absent state**: chunk 3 introduces the
store, so there is no legacy shape to lift; the forward-migration test
uses a v0 fixture — a file at version 0 that also carries a foreign
leftover table — and pins that v1's tables are created and the foreign
object is untouched (the `IF NOT EXISTS` discipline never clobbers
what it does not own). The ordered list exists precisely so chunk 9's
milestone cache (design §5's `milestone progress … from the cache`)
arrives as a v2 migration, not as a schema rewrite.

**D3.4 — Sync modes, batch limit, incremental query, fallback.**
`issues/sync.py` exposes `sync(client, conn, clock, *, since: str |
None = None) -> SyncReport` (frozen dataclass: `mode` (`"full"` |
`"incremental"`), `upserted`, `cursor_before`, `cursor_after`,
`fetched_at`). One batch limit for both modes:
`SYNC_BATCH_LIMIT = 5000` (design's full-dump cap; measured headroom:
1,445 issues total). The gh carrier is `client.call_json` with a
dedicated argv builder `sync_list_argv(*, since: str | None, limit:
int)` — `gh issue list --repo D4id4los/taskboard --state all --limit
5000 --json number,title,body,state,createdAt,updatedAt,closedAt,labels,milestone`;
with a cursor, `--search "updated:>=<cursor>"` is inserted (the
measured, boundary-inclusive qualifier; fact 1). Mode selection: no
`sync_cursor` row and no `--since` ⇒ full dump; otherwise
incremental. `--since <date|datetime>` (design §5's flag) replaces the
cursor source for this one run: the query uses the given instant, and
afterwards the cursor is the batch max (the operator may deliberately
roll it back). Hitting the cap (`len(rows) >= SYNC_BATCH_LIMIT`) is
typed `Tooling` — a partial sync is never silently green (the
`issues_labels_scan` precedent at `issues.py:299-307`), and the
refusal leaves the store untouched (D3.6). **Recorded fallback** (the
dispatch prompt asks for it either way): if a future gh drops or
changes the `updated:>=` qualifier, the incremental call fails typed
(transport ⇒ retry ⇒ exhaustion ⇒ `Tooling`, exit 5) and the operator
recovers with `--since <older instant>` or a cursor reset — both
route through the already-implemented full-dump path whose idempotent
upserts make any full re-fetch correct (all open plus recently closed
rows re-read in one call). No code is written for the fallback beyond
what the typed failure already does.

**D3.5 — Timestamps, cursor, `fetched_at`, idempotent re-sync.** The
cursor value is the `updatedAt` string of the row with the maximum
**parsed** instant in the batch (max computed over
`datetime.fromisoformat`-parsed values — never over raw strings —
while the stored cursor is that winner's original string, so the
query spells exactly what gh emitted). Every row of the batch is
unconditionally upserted with gh-owned fields overwritten and
`fetched_at` = the batch's injected `clock.now()`; rows outside the
batch keep their previous `fetched_at`. A re-sync is therefore
idempotent in row count and field values, and its only visible
difference is the boundary rows' `fetched_at` — the acceptance's
"row counts and fetched_at semantics pinned".

**D3.6 — Sync transaction boundary.** One batch = one transaction:
`BEGIN IMMEDIATE`, all upserts, the cursor write, `COMMIT`. A parse
failure or cap refusal mid-batch rolls back to the pre-batch store and
cursor; nothing partial survives. WAL + `busy_timeout` (D3.1) make the
file safe against a concurrent reader while the write transaction is
open.

**D3.7 — Tiers: names, order, predicates.** Design §8's six tiers,
verbatim names, verbatim order: `actionable`, `needs_ruling`,
`blocked_upstream`, `watch`, `needs_triage`, `snoozed`. Evaluation is
a **first-match cascade in that order** over OPEN rows:

- `actionable` — has `backlog` ∧ complete required-kind set (each of
  queue/category/priority/effort/scope present exactly once) ∧ none of
  `needs-design`, `under-watch`, `watchlist`, `flaky-test`,
  `blocked-upstream` ∧ not snoozed (`next_look_at` is NULL or ≤ now).
  The not-snoozed conjunct is spelled in the design's own actionable
  definition.
- `needs_ruling` — has `needs-design` (regardless of snooze: a
  pending ruling blocks on a human, not on a look-back).
- `blocked_upstream` — has `blocked-upstream`.
- `watch` — has `under-watch` or `watchlist`.
- `needs_triage` — the required-kind set is incomplete. This is also
  where flaky-test issues land: the flaky exception set
  `{flaky-test, watchlist, testing}` has no backlog/priority/effort/
  scope labels, so the incompleteness predicate captures them, while
  `watch` does not (its labels are `under-watch`/`watchlist` only).
- `snoozed` — `next_look_at > now` (fall-through: a plain issue whose
  only active state is a future look).

Every OPEN row lands in exactly one tier (an open row with a complete
set, no special labels and no future look is actionable — the
cascade's base case), so `rank` is a total function and the tier
properties are hypothesis-testable. Closed rows are excluded before
tiering. The tier cascade ignores snooze except where spelled
(`actionable`, `snoozed`) — the design lists snoozed last and gives
the not-snoozed conjunct to `actionable` only; recorded interpretation.

**D3.8 — Within-tier key; milestone order from configuration.** Within
a tier the key is
`(milestone_rank, priority_rank, effort_rank, created_at, number)`:

- `milestone_rank`: the source is **configuration** —
  `config.MILESTONE_ORDER: tuple[str, ...]`, default
  `("pipeline-harness", "v0.2", "nextcloud-files-sync")` (measured
  milestone set, active wave first; the tuple is a config constant,
  trivially editable, and no test pins its exact content). A row whose
  milestone title is in the configured list ranks by that list's
  index; a milestone **not** in the list ranks next, alphabetically by
  title; **no milestone ranks last** (design §8: "issues with a
  milestone sort first").
- `priority_rank`: `p1` < `p2` < `p3`; missing ⇒ after `p3`.
- `effort_rank`: `effort:low` < `effort:medium` < `effort:high`;
  missing ⇒ last.
- `created_at`: oldest first (the stored strings are uniform Zulu
  ISO, so a chronological tie-break by parsed instant equals the
  string order for gh-delivered values; the comparison parses —
  D3.5's rule).
- `number`: final total-order tiebreak.

`rank.py` is pure: it imports nothing from `gh/`, `sqlite3`, or any IO
module; its input is a frozen `RankRow` dataclass the store layer
fills (number, title, labels, milestone, created_at, next_look_at,
fetched_at), plus `now: datetime` and `milestone_order`; its output is
a tuple of frozen `RankEntry`s (number, title, tier, milestone,
priority, effort, created_at, due, fetched_at) in final order.

**D3.9 — Default look cadence is configuration.**
`config.DEFAULT_LOOK_CADENCE_DAYS = 30` (design §8's "now + 30 d
(config)"). `look` uses it for its implicit `next_look_at`.

**D3.10 — Snooze/look verb spellings** (design §5's surface, not
invented): `issue snooze <n> --until <date|+Nd> [--reason <text>]` —
`--until` accepts an ISO date/datetime or the relative `+Nd` form
(parsed against `now`); malformed ⇒ `Usage` (exit 4); `--reason` is
optional and lands in `enrichment.upstream_note` (deviation note
§9.4: §5's usage line shows `--reason` unconditionally; it is treated
as optional). `issue look <n> [--found <note>] [--until <t>]` —
stamps `upstream_last_checked_at = now`, stores `--found` in
`upstream_note`, sets `next_look_at = now + DEFAULT_LOOK_CADENCE_DAYS`
unless `--until` overrides. Both require the row to be cached:
`NotCached` (exit 3). `snooze`/`look` write `enrichment.updated_at`
and never touch the `issue` table (private enrichment, P6).

**D3.11 — Due predicate and verb.** Pure, in `due.py`:
`is_due(state, labels, next_look_at, now)` = state is OPEN ∧
( `next_look_at` is not NULL ∧ `next_look_at` ≤ now  ∨
`next_look_at` is NULL ∧ `blocked-upstream` ∈ labels ).
The unsnoozed blocked-upstream disjunct is the design's "so nothing
waits for a first manual step"; it is the **same predicate** the
dispatch acceptance pins on `issue due` and the design §8 sentence
attributes to rank — `rank` rows carry a `due` boolean computed with
it, resolving the two documents' different attributions without a
deviation. `issue due` is a listing verb: exit 0 always (the row set
is data; it is not a green/red check); each row carries a typed
`reason`: `"overdue"` or `"unsnoozed_blocked_upstream"`. `--now <iso>`
overrides the clock's instant for tests and reports; unparsable ⇒
exit 4. `rank` takes `--now` too (its snoozed tier and due column
need the same instant; the library function takes `now` either way).

**D3.12 — Comment-marker grammar and the total parser.** New pure
module `issues/markers.py` (a sixth module beside §8's five — recorded
addition, §9.1). Grammar, line-anchored:

```
link_line   := kind ":" sep number (sep number)*
kind        := "Related" | "Relates" | "Blocked by" | "Blocks"
sep         := " "+ | " "?, "," " "*        (comma or whitespace separated)
number      := "#" [0-9]+
```

- Only lines whose **start** begins a kind are links (mid-line
  mentions like `see Blocked by: #5` are not); several link lines in
  one comment accumulate.
- Kinds map case-sensitively to the store's kind column:
  `Related`/`Relates` → `related`, `Blocked by` → `blocked-by`,
  `Blocks` → `blocks`. `Relates` is the dispatch prompt's spelling and
  a recorded **tolerance** on top of chunk 2's `Related` (§9.2); the
  kind table is built **from** `gh.issues.LINK_LINE_FORMATS` so the
  parser can never drift from what chunk 2 writes.
- `parse_link_markers(text: str) -> tuple[ParsedLink, ...]` is **total
  on malformed input**: any line not matching the grammar contributes
  nothing and never raises; `ParsedLink(number, other, kind)` is
  frozen with `number` > 0. The hypothesis property over arbitrary
  `st.text()` plus an explicit malformed corpus pin totality (§4.5,
  §5).

**D3.13 — Link enrichment is lazy, per refreshed issue.** Because
comments are not in the bulk list (fact 4), `issue_link` rows are
written by `store.refresh_target` (D3.14) — one target's comment pages
scanned with `parse_link_markers`, the target's link set rewritten
with set semantics (rows that no longer appear are deleted; refresh is
idempotent). Bulk sync never touches `issue_link`. Recorded as a
deviation-with-reason (§9.3): §8's DDL is implemented as specified,
but its population is per-issue on refresh, not repo-wide.

**D3.14 — The one read-before-write helper.**
`issues/store.py:refresh_target(client, conn, number, *, clock) ->
StoredIssue` — the single helper every acting verb of chunk 2 goes
through: (1) `gh.issues.issue_get(client, number)` **first** (the
acceptance's call-order pin), (2) upsert the row with
`fetched_at = clock.now()`, (3) page the issue's comments through the
existing carrier (`comments_page_argv`, `client.policy.per_page`) and
rewrite the link set (D3.13), returning the typed `StoredIssue`. The
acting wrappers in `store.py` — `close_cached`, `reopen_cached`,
`comment_cached`, `edit_cached`, `label_add_cached`,
`label_remove_cached`, `label_set_cached`, `link_cached` — follow one
law: **pure guards first** (e.g. `validate_labels` on the target set,
the link-kind enum — zero gh calls on a violation, preserving chunk
2's guarantee), **then `refresh_target`**, **then the chunk-2 gh verb**
unchanged. Exemptions, recorded: `issue_create` (no target exists; its
search-before-create already reads; refresh N/A) and all
`milestone_*` verbs plus `issue_milestone_set` (schema v1 has no
milestone table — their resolution reads stay as chunk 2 built them).
The gh verbs themselves are not modified; the wrappers live above them
(`issues/` imports `gh/`, never the reverse). Accepted cost: the verb's
own marker scan pages the same comments again — bounded by
`per_page=100`, correctness-neutral, and a later chunk can thread a
prefetched scan if it ever matters.

**D3.15 — Outbox states, enqueue, replay, transaction boundary.**
`issues/outbox.py`. States: `pending` → `sent` (two states; a replay
that fails again leaves the row `pending` with `attempts + 1` and
`last_error` = the typed error class name). Enqueue: on `Transport`
exhaustion from a wrapped verb (caught in D3.14's wrappers),
`enqueue(conn, *, verb, number, payload, clock)` inserts
`INSERT OR IGNORE ... ON CONFLICT(idempotency_key) DO NOTHING` keyed by
`marker_key(verb, number, payload)` — a second failure returns the
existing row's id; the enqueue happens inside one short transaction.
The verb then raises the typed `Queued(outbox_id)` — a
`HarnessError` with `exit_code = ExitCode.REFUSED`, following design
§8's explicit "the verb exits 3 with the outbox id" (the §5 table's
generic transport slot, exit 5, loses to the specific §8 sentence;
recorded, §9.5) — and its `detail` carries the id (D3.17).
Replay: `outbox retry` walks **all** pending entries in `id` order;
per entry the boundary is two short transactions with the gh call
outside any transaction — [tx: read the entry's payload] → call the
**same chunk-2 verb function** over the real client (its internal
marker scan makes an already-landed write a zero-write no-op —
exactly-once on GitHub, at-least-once attempts) → [tx: `state=sent`,
`sent_at`, `attempts+1`; on error: `attempts+1`, `last_error`, stays
`pending`]. A crash between the gh write and the closing transaction
leaves `pending`; the next replay's marker scan finds the comment and
marks `sent` with zero writes — the acceptance's "not posted twice".
Replay continues past a failing entry, collecting typed per-entry
outcomes; exit 0 if every entry resolved, 5 if any failed; empty
pending set ⇒ 0. Replay also emits one `state.transition` log event
per resolved entry (the §6 vocabulary's slot for it).

**D3.16 — Which verbs queue (v1 scope).** The comment-family appends
only: `issue_comment`, `issue_close` (evidence comment; the follow-up
state PATCH re-runs harmlessly — an already-closed issue re-closes as
a no-op), `issue_reopen`, `issue_edit` (body edits carry the marker;
title-only edits re-run as an idempotent PATCH), `issue_link`. Not
queued, with reasons: `label_add`/`label_remove`/`label_set` — the
absolute target set is computed at act time from a then-current read;
replaying it later could clobber newer label changes (read-modify-
write, the design's "no read-modify-write is ever merged");
`issue_milestone_set` — not an append; `issue_create` — no replay
scan exists for creates (its duplicate guard is search-first) and the
keyed marker would collide on `number=None`. Recorded scope, not an
omission.

**D3.17 — Typed error detail in JSON documents.** `HarnessError` gains
an optional `detail: Mapping[str, object]` (default `{}`);
`output.error_document` merges it into the `error` object after
`kind`. Additive: every existing error document keeps `{"kind": ...}`
and every chunk-1 assertion keeps holding; `Queued` uses it to deliver
`{"kind": "Queued", "outbox_id": N, "verb": ...}` — design §8's
"with the outbox id" made data, not prose.

**D3.18 — CLI surface of this chunk** (schema strings, flags, exits;
`cli.py` stays parsing-and-wiring only):

| Verb | Flags | Schema | Exit notes |
|---|---|---|---|
| `issue sync` | `--since <date>` | `harness/issue/sync` | 0 ok; cap/transport ⇒ 5 |
| `issue show <n>` | `--refresh` | `harness/issue/show` | cache read; payload carries `fetched_at`; `--refresh` runs `sync()` **first** (design §8 and the acceptance's literal wording), then reads; missing row ⇒ 3 `NotCached` |
| `issue search <q>` | `--limit N` (default 30) | `harness/issue/search` | store-backed; case-insensitive substring over title and body (`LIKE` with escaped `%`/`_`, parameter-bound); empty result ⇒ 0 with `count: 0`; `fetched_at` = max row value |
| `issue rank` | `--top N`, `--now <iso>` | `harness/issue/rank` | 0 always; `--top` truncates after the sort (default: all) |
| `issue due` | `--now <iso>` | `harness/issue/due` | 0 always; rows carry `reason` |
| `issue snooze <n>` | `--until <date|+Nd>`, `--reason <t>` | `harness/issue/snooze` | 4 malformed `--until`; 3 `NotCached` |
| `issue look <n>` | `--found <note>`, `--until <t>` | `harness/issue/look` | same |
| `issue outbox list` | — | `harness/issue/outbox-list` | all rows, `id` order, state column |
| `issue outbox retry` | — | `harness/issue/outbox-retry` | 0 all resolved / 5 any failed |

Acting verbs (`issue close/reopen/comment/edit/label-add/label-remove/
label-set/link`) keep their chunk-2 flags and schemas but route
through the D3.14 wrappers — including the transport-failure path that
now queues (D3.15) instead of surfacing exit 5. `issue create`,
`labels-check` and `milestone *` are untouched.

**D3.19 — How the recording fake serves sync fixtures.** One gh child
call per sync batch: gh's `--limit` aggregates the server-side
pagination inside a single subprocess (chunk 2's `issue_list` already
relies on this at `--limit 30`; measured here at repo scale), so
`FakeRunner` scripts exactly one `cli_json(*rows)` result per `sync()`
invocation and records the argv for the mode/qualifier pins. The new
fixture module `tests/fixtures/sync_rows.py` wraps the existing
`issue_cli_json` builder (extended with an optional `body` kwarg,
default unchanged) with `full_dump(*rows)` and
`incremental(*rows)` shorthands; multi-page fixtures are not needed
for sync — the *comment* paging that `refresh_target` does is served
with the existing `comments_json(*bodies)` pages, one `api_ok` per
page, the same idiom chunk 2's replay tests use. Cap fixtures script
exactly `SYNC_BATCH_LIMIT` rows (builder-generated with
`issue_cli_json` in a loop — never 5,000 hand-written literals).

**D3.20 — Ranking configuration lives in `config.py`.** `MILESTONE_ORDER`
(D3.8) and `DEFAULT_LOOK_CADENCE_DAYS` (D3.9) join
`REPOSITORY_SLUG`/`harness_home` as the project seam — design §4's
"project-specific facts sit in exactly one module (`config.py`)".

## 3. Behaviours and RED→GREEN order

Stage 2 works in this order; every step is test-first (RED = the named
test fails because the function/module does not yet exist or the old
behaviour shows; GREEN = the minimal implementation). Files mirror the
flat chunk-2 convention (`tests/test_issues_*.py`).

**B1 — Configuration additions** (`tests/test_config.py`)
- RED `test_issues_db_path_is_under_harness_home` —
  `issues_db_path({"HARNESS_HOME": tmp}) == tmp/"issues.db"` (§6's
  layout name).
- RED `test_look_cadence_default_is_thirty_days` —
  `DEFAULT_LOOK_CADENCE_DAYS == 30` (design §8's number).
- GREEN: `config.py` constants + `issues_db_path`.

**B2 — Store: migrations, pragmas, row IO** (`tests/test_issues_store.py`;
all on a throwaway `tmp_path` file through `store.connect`)
- RED `test_connect_sets_wal_and_busy_timeout` — `PRAGMA
  journal_mode` reads `wal`, `busy_timeout` reads `5000` (pragma
  values are structural facts, not message text).
- RED `test_migrate_migrates_v0_fixture_forward` — fixture: fresh
  file, a foreign `legacy_note` table inserted, version forced 0;
  after `migrate` the six v1 tables + `schema_version` exist, version
  row == 1, the foreign row survives.
- RED `test_migrate_twice_is_noop` — second `migrate` returns 1 with
  `conn.total_changes` delta 0.
- RED `test_upsert_issues_is_idempotent_and_stamps_fetched_at` —
  same rows twice under two `FrozenClock` instants: one row per
  number, gh-owned fields overwritten, `fetched_at` == second instant.
- RED `test_upsert_preserves_rows_outside_the_batch` — a row absent
  from the second batch keeps its first `fetched_at` (D3.5's pin).
- RED `test_labels_stored_sorted_canonical_json` — upsert with
  unsorted labels; stored JSON is sorted; read-back tuple sorted.
- RED `test_get_issue_returns_none_when_missing`.
- RED `test_search_issues_matches_title_substring_case_insensitive` —
  case-insensitive `LIKE` hit and a `_`-literal needle that must not
  wildcard (escaped).
- GREEN: `store.py` `connect`/`migrate`/`MIGRATIONS`/upsert/get/search.
  `conftest.py` gains an additive `tmp_store` fixture (a migrated conn
  over `tmp_path`); nothing existing changes.

**B3 — Marker parser** (`tests/test_issues_markers.py`; pure)
- RED `test_parses_chunk2_link_spellings` — `Related: #7`,
  `Blocked by: #12`, `Blocks: #34` each parse to the right kind;
  built from `LINK_LINE_FORMATS` (drift-proof by construction).
- RED `test_parses_comma_separated_lists` — `Blocked by: #12, #34`
  yields two links; whitespace-separated variant too.
- RED `test_relates_alias_maps_to_related` — `Relates: #7` →
  `related` (the recorded tolerance).
- RED `test_link_lines_anchor_at_line_start` — `see Blocked by: #5`
  mid-line yields nothing.
- RED `test_malformed_corpus_yields_no_links` — the corpus
  `["Blocked by", "Blocked by: #x", "Relates #7", "#12",
  "Blocked by: #", ""]` parses to `()` and never raises.
- RED `test_parser_is_total_on_arbitrary_text` — hypothesis
  `st.text()`: no exception; every returned link has kind in
  `LINK_KINDS` and positive numbers (§4.5).
- GREEN: `issues/markers.py`.

**B4 — Sync** (`tests/test_issues_sync.py`; the recording fake, the
injected clock, a `tmp_store`)
- RED `test_sync_full_dump_populates_store_and_cursor` — no cursor ⇒
  full dump; rows upserted with `fetched_at` == the frozen instant;
  cursor == the max-instant row's original string.
- RED `test_sync_full_dump_argv_fields` — pinned argv: `--state all`,
  `--limit 5000`, no `--search`, `--json` field list includes `body`
  (D3.4).
- RED `test_sync_incremental_uses_inclusive_boundary_search` — with a
  cursor row, argv carries `--search "updated:>=<cursor>"`; fixture
  includes the boundary row itself (fact 1's shape) and it is
  upserted; cursor advances.
- RED `test_sync_re_run_is_idempotent` — same data twice: row count
  and gh-owned fields unchanged; only batch rows' `fetched_at`
  moved (the acceptance's pin).
- RED `test_sync_cap_is_typed_tooling_and_store_unchanged` —
  `SYNC_BATCH_LIMIT` rows scripted ⇒ `Tooling`, row count and cursor
  untouched.
- RED `test_sync_batch_failure_is_all_or_nothing` — a mid-batch
  malformed row (missing `number` ⇒ the loud wire-drift Transport) ⇒
  typed failure, store and cursor as before the call (D3.6).
- RED `test_sync_since_overrides_cursor` — `--since` (via the library
  param) replaces the query instant; post-batch cursor is the batch
  max.
- RED `test_refresh_target_updates_row_and_links` — scripted
  `issue_get` + one comments page carrying `Blocked by: #12, #34`,
  `Relates: #7` and garbage: row fresh, link rows exactly
  `{(n,12,blocked-by),(n,34,blocked-by),(n,7,related)}`; a second
  refresh changes nothing.
- RED `test_refresh_target_replaces_stale_links` — a link row absent
  from the fresh pages is deleted (set semantics).
- GREEN: `issues/sync.py` + `refresh_target` in `store.py`.

**B5 — Rank (pure)** (`tests/test_issues_rank.py`; `RankRow` built
in-test, `FrozenClock` instants as `now`; no store, no gh)
- RED `test_rank_is_a_total_order` (§4.1)
- RED `test_rank_is_invariant_under_permutation` (§4.2)
- RED `test_rank_tier_precedence` (§4.3)
- RED `test_rank_within_tier_key_order` (§4.4)
- RED `test_flaky_set_lands_in_needs_triage` — the exact flaky
  exception set ⇒ `needs_triage`, not `watch` and not `actionable`.
- RED `test_closed_rows_are_excluded`.
- RED `test_unsnoozed_blocked_upstream_ranks_blocked_and_due` — tier
  `blocked_upstream`, `due` True (D3.11's shared predicate).
- RED `test_milestone_order_configured_then_unknown_then_none`.
- RED `test_missing_priority_and_effort_sort_last`.
- GREEN: `issues/rank.py` (+ `due.py`'s predicate it imports).

**B6 — Due, snooze, look** (`tests/test_issues_due.py`)
- RED `test_due_predicate_overdue_boundary` — `next_look_at == now`
  is due (≤).
- RED `test_due_excludes_future_and_unsnoozed_plain_rows`.
- RED `test_due_includes_unsnoozed_blocked_upstream` (the acceptance).
- RED `test_snooze_sets_next_look_at_absolute_and_relative` — `--until`
  ISO and `+30d` both land; malformed ⇒ `Usage`.
- RED `test_snooze_stores_reason_as_upstream_note`.
- RED `test_look_stamps_checked_at_and_default_cadence` —
  `upstream_last_checked_at == now`, `next_look_at == now + 30 d`;
- RED `test_look_until_overrides_cadence`, RED
  `test_look_found_stores_note`.
- RED `test_snooze_and_look_require_a_cached_row` — typed `NotCached`.
- GREEN: `issues/due.py` (predicate + `snooze`/`look`/`due_rows`).

**B7 — Outbox + acting wrappers** (`tests/test_issues_outbox.py`,
`tests/test_issues_acting.py`)
- RED `test_close_refreshes_target_before_anything` — call order on
  the fake: argv[0] is the `issues/7` REST get, argv[1] the comments
  page, then the verb's scan/post/patch (the acceptance's order pin).
- RED `test_label_set_guard_runs_before_refresh` — a violating target
  set makes **zero** gh calls (the pure-guard-first law).
- RED `test_create_is_exempt_from_refresh` — no leading get (the
  corpus read is the first call, as chunk 2 pinned).
- RED `test_transport_failure_queues_exactly_one_row` —
  `transport_failure()` × 5 scripted through the wrapper (the
  `RecordingSleeper` records the backoff): typed `Queued`, exactly one
  pending row, `idempotency_key == marker_key(...)` (§4.6).
- RED `test_second_failure_reuses_the_same_row` — wrapper twice under
  failures: still one row, same id.
- RED `test_queued_error_is_typed_refused_with_outbox_id` —
  `Queued.exit_code == ExitCode.REFUSED`, `detail["outbox_id"]` set.
- RED `test_replay_posts_once_and_marks_sent` — pending entry; fake
  scripts scan(empty) + POST ok: exactly **one** POST argv in the
  fake's recorded calls, row `sent` with `sent_at`, `attempts == 1`.
- RED `test_replay_after_landing_is_zero_write` — the scan page
  already carries the marker: zero write argv, row flips to `sent`
  (the exactly-once pin, §4.6).
- RED `test_replay_failure_keeps_pending_and_bumps_attempts`.
- RED `test_replay_processes_pending_in_id_order_with_typed_outcomes`
  — two entries, second failing: outcomes in id order, aggregate exit 5.
- RED `test_outbox_list_rows_carry_state` (store-level listing).
- GREEN: `issues/outbox.py` + the wrappers' catch-and-queue path.

**B8 — CLI wiring** (`tests/test_cli_issues.py`; `Seams` with
`HARNESS_HOME` pointing into `tmp_path`, `FrozenClock`, the fake —
the `_run` idiom of `test_cli_gh.py:44-53`)
- RED `test_issue_sync_json_envelope_and_mode`, RED
  `test_issue_sync_cli_full_then_incremental` — two invocations over
  the same tmp store; second argv carries the search qualifier.
- RED `test_issue_show_reads_store_without_gh` — pre-seeded store,
  zero gh calls, payload carries `fetched_at`.
- RED `test_issue_show_refresh_runs_sync_first` — one gh call (the
  dump), then the row; `fetched_at` updated.
- RED `test_issue_show_uncached_is_exit_three` (error kind
  `NotCached`).
- RED `test_issue_search_searches_the_store` (envelope + count + zero
  gh).
- RED `test_issue_rank_envelope_top_and_tiers` — `--top` truncation,
  tier values in rows.
- RED `test_issue_due_envelope_and_now_flag`, RED
  `test_issue_due_bad_now_is_usage` (exit 4).
- RED `test_issue_snooze_and_look_route_to_store` (envelope + the
  enrichment row effect).
- RED `test_issue_outbox_list_envelope`, RED
  `test_issue_outbox_retry_exit_codes` (0 all-resolved, 5 any-failed).
- RED `test_acting_close_queues_on_transport_exit_three` — the CLI
  path of the outbox (exit 3, `outbox_id` in the error document,
  D3.17).
- GREEN: `cli.py` new handlers + the verb-table entries; `errors.py`
  `detail`; `output.py` detail merge.

**B9 — Chunk-2 rewire updates** (existing files, §8) — flipped
together with B7/B8, each change an *extension of the scripted
sequence*, never a weaker assertion.

**B10 — Live smoke** (`tests/smoke/test_live_gh.py`, only under
`HARNESS_SMOKE=1`, structure-only assertions)
- RED→GREEN `test_live_issue_sync_then_rank` — `issue sync --json`
  exit 0, then `issue rank --top 20 --json` envelope + `code == 0`
  (the acceptance's live smoke).
- Update `test_live_issue_search_returns_rows` to run **after** sync
  (store-backed search; still `code in {0, 1}` for the search itself).

## 4. Hypothesis properties and the exactly-once fixture (strategies)

1. **Total order** (`test_rank_is_a_total_order`). Strategy: a
   composite drawing lists (0–30) of `RankRow`s from
   `rank_row_strategy()` — labels drawn from a pool of the real label
   names (each label independently present with p≈0.3, so incomplete,
   complete, exceptional and decorated sets all occur), milestone from
   `st.one_of(st.none(), st.sampled_from(("pipeline-harness", "v0.2",
   "nextcloud-files-sync")) | st.text(min_size=1))`, created_at from
   ISO-Z datetimes within one year, distinct numbers via
   `unique_by=lambda r: r.number`, `next_look_at` from
   `st.one_of(st.none(), instants around `FROZEN_NOW`)`. Assertion:
   the output entries are strictly increasing under the sort key
   (`sort_key(entries[i]) < sort_key(entries[j])` for i<j — never
   equal for distinct numbers), and re-ranking the output rows yields
   the identical sequence (antisymmetry + transitivity via
   idempotence).
2. **Permutation invariance** (`test_rank_is_invariant_under_permutation`).
   Same row strategy; draw `st.permutations(range(len(rows)))`,
   shuffle, assert `rank(shuffled, ...) == rank(rows, ...)` element
  wise (frozen dataclasses compare by value).
3. **Tier precedence** (`test_rank_tier_precedence`). Strategy: a
   feature pool of five *feature builders* — `needs-design` label,
   `blocked-upstream` label, `under-watch`/`watchlist` label,
   incomplete required set, future `next_look_at` — each mapping to
   its tier by the documented predicate; draw an unordered pair of
   distinct features (`st.tuples(st.integers(0,4), st.integers(0,4))
   .filter(lambda p: p[0] != p[1]).map(sorted)`), build one row
   carrying both features on an otherwise-actionable base, assert
   `entry.tier == TIER_ORDER[min(i, j)]`. Includes actionable-vs-
   anything pairs (the base row alone is actionable).
4. **Within-tier key** (`test_rank_within_tier_key_order`). Strategy:
   draw component tuples (milestone from the configured list ∪ {None ∪
   unknown}, priority from {p1,p2,p3,None}, effort likewise,
   created_at instants, distinct numbers) with all five components
   distinct across rows; the **test** sorts the tuples by the
   documented key `(milestone_rank, priority_rank, effort_rank,
   created_at, number)` — the key spelled in the test *is* the spec —
   builds the rows in that expected order, then feeds a
   hypothesis-shuffled permutation and asserts the output order equals
   the explicitly constructed expected order (all rows share one tier
   by using complete, undecorated, unsnoozed label sets).
5. **Marker totality** (`test_parser_is_total_on_arbitrary_text`).
   Strategy: `st.text()` (full unicode, up to ~500 chars). Assertion:
   no exception; every `ParsedLink` has `kind` in
   `gh.issues.LINK_KINDS` and `0 < other` (and `number` equals the
   scanned issue's number where the fixture fixes it). Complemented by
   the explicit malformed corpus (B3) so the *interesting* malformed
   shapes are pinned deterministically, not just statistically.
6. **Outbox exactly-once fixture** (the two replay tests of B7).
   Fixture: a pending row enqueued by a failed `comment_cached` (its
   `idempotency_key == marker_key("issue_comment", 3, {"body": "a
   note"})`). For `test_replay_posts_once_and_marks_sent` the fake
   scripts `[api_ok(comments_json())]` (scan: no marker) then
   `[api_ok(json.dumps({"id": 9, ...}))]` (POST) and the assertion is
   the fake's own recorded argv — exactly one POST to
   `issues/3/comments`, zero further attempts on a second replay (the
   row is now `sent`; a third replay attempt over an empty pending
   set is exit 0 with zero calls). For
   `test_replay_after_landing_is_zero_write` the fake scripts only the
   scan page whose body embeds `marker_line(key)` (`comments_json`
   with the marked body, the chunk-2 replay idiom at
   `test_gh_issues.py:420-430`): the recorded write argv list must be
   empty while the row flips to `sent` — the fake's call count *is*
   the exactly-once assertion, no text assertions anywhere.

## 5. Test inventory (files × counts, all typed, tmp_path stores, no network, no sleeps)

| File | New/changed | Tests |
|---|---|---|
| `tests/test_config.py` | +2 | B1 |
| `tests/test_issues_store.py` | new, 8 | B2 |
| `tests/test_issues_markers.py` | new, 7 | B3 |
| `tests/test_issues_sync.py` | new, 9 | B4 |
| `tests/test_issues_rank.py` | new, 9 | B5 |
| `tests/test_issues_due.py` | new, 9 | B6 |
| `tests/test_issues_outbox.py` | new, 8 | B7 |
| `tests/test_issues_acting.py` | new, 3 | B7 |
| `tests/test_cli_issues.py` | new, 12 | B8 |
| `tests/test_cli_gh.py` | 3 rewritten + scripted extensions in `_WRITE_CASES` | B9 |
| `tests/smoke/test_live_gh.py` | +1 new, 1 updated | B10 |
| `tests/fixtures/sync_rows.py` | new fixture module | B4 |
| `tests/conftest.py` | +`tmp_store` fixture (additive) | B2 |

≈ 73 tests + 5 hypothesis properties. Every store test runs on a
throwaway SQLite file under `tmp_path`; every gh interaction goes
through `FakeRunner`/`CapturingRunner`; every instant through
`FrozenClock` or the `--now`/`now` parameter; every wait through
`RecordingSleeper` (asserted, never slept). Assertions are typed
outcomes, dataclass fields, exit codes, pragma values and structure —
never message, log or table text (P9; AGENTS §5 applied per design
§15).

## 6. Law compliance checklist for stage 2 (self-check before every commit)

- No `datetime.now()` / `time.time()` / `date.today()` anywhere in
  `src/harness` outside `clock.py` (the reviewer greps it).
- `rank.py` imports no IO module; `markers.py` likewise.
- Runtime `[project] dependencies` stays empty (the store is the
  standard library's `sqlite3`).
- mypy strict clean; sqlite row access goes through small private
  typed helpers in the gh wire-row style (`required_int`/`required_str`
  equivalents) so identity columns fail loudly on drift.
- Python 3.12 syntax only; every new `.py` under `src/` and `tests/`
  needs no SPDX header check beyond the existing convention — the
  harness package's files carry none today (chunk 1's landed state);
  follow the incumbent style.
- The gates, from `harness/`: `uv run ruff check .`, `uv run ruff
  format --check .`, `uv run mypy .`, `uv run pytest .` — after every
  change (dispatch §1's shared execution model).

## 7. Existing-test impact (named; no assertion weakened)

1. `tests/test_cli_gh.py` `_WRITE_CASES` (`:193-313`) — the wrapped
   cases (`close`, `reopen`, `comment`, `edit`, `label-add`,
   `label-remove`, `label-set`, `link`) each gain the leading
   `[api_ok(issue_rest_json(...)), api_ok(comments_json())]` results
   of `refresh_target`; `create` and `milestone-set` keep their exact
   scripts (exempt, D3.14). `test_issue_write_verbs_route_and_render`
   itself is unchanged (it asserts envelope + exit 0, which still
   hold).
2. `test_issue_show_json_envelope` (`:119-130`) — rewritten to
   seed the tmp store and assert the store-backed document (zero gh
   calls, `fetched_at` present); the gh-call-based variant it pinned
   no longer exists.
3. `test_issue_search_json_envelope_and_rows` (`:74-101`) and
   `test_issue_search_human_rows_are_structural` (`:103-116`) —
   rewritten store-backed (seeded rows; zero gh; the structural human
   check becomes a row-count check on rendered output, still not
   byte-text).
4. `tests/smoke/test_live_gh.py::test_live_issue_search_returns_rows`
   (`:27-33`) — gains a preceding `issue sync` step (B10) since
   store-backed search on an empty store exits 3 and would fail the
   smoke's `{0, 1}` window.
5. **Unchanged by construction**: everything in
   `tests/test_gh_issues.py`, `test_gh_client.py`,
   `test_gh_labels.py`, `test_gh_milestones.py`, `test_gh_pulls.py`
   (the gh layer is not modified), `test_logstore.py`,
   `test_output.py` (the detail merge is additive and
   `error_document`'s existing output for detail-less errors is
   byte-identical), `test_errors.py`, `test_clock.py`,
   `test_runner.py`, `test_sleep.py`, `test_cli.py` (foundation verbs
   and the AST no-subprocess scan — `cli.py` still imports no
   subprocess).

## 8. Open questions → resolved decisions (index into §2)

| Question | Decision |
|---|---|
| Does `updated:>=` accept ISO-8601 and include the boundary? | **Yes** — measured (fact 1); fallback recorded in D3.4 |
| `schema_version` table vs `PRAGMA user_version` | Table (the dispatch prompt names it; portable, testable) — D3.3 |
| What is a "v0 fixture" for the migration test | The empty/absent state plus a foreign leftover table — D3.3 |
| Foreign keys in the cache | None — D3.1 |
| Sync batch limit / what happens at the cap | One 5,000 cap, typed `Tooling`, store untouched — D3.4 |
| Full-dump field set | Chunk 2's list + `body` — D3.4, fact 3 |
| Cursor comparison over raw strings? | No — max over parsed instants, original string stored — D3.5 |
| `fetched_at` semantics on re-sync | Batch rows restamp; others keep — D3.5 |
| Tier for a flaky-test issue | `needs_triage` (incomplete required kinds) — D3.7 |
| Does snooze suppress higher tiers? | Only `actionable` carries the not-snoozed conjunct (the design's own text) — D3.7 |
| Milestone-order source | `config.MILESTONE_ORDER`; configured → unknown-alpha → none — D3.8, D3.20 |
| Default look cadence | `config.DEFAULT_LOOK_CADENCE_DAYS = 30` — D3.9 |
| `Relates:` vs chunk 2's `Related:` | Both accepted, mapped to `related`; table built from `LINK_LINE_FORMATS` — D3.12 |
| Where link rows come from (comments not bulk-fetchable) | Lazy per-target refresh — D3.13, §9.3 |
| The read-before-write helper's shape | `store.refresh_target`; guards → refresh → verb; create + milestone verbs exempt — D3.14 |
| Outbox states / replay boundary | `pending`→`sent`; two short transactions around the gh call — D3.15 |
| Queued exit code: 3 (§8) vs 5 (§5 table) | 3, the specific sentence wins; id delivered as typed detail — D3.15, §9.5 |
| Which verbs queue | Comment-family appends only — D3.16 |
| `--refresh` semantics | Runs `sync()` first, then reads (both documents' literal wording) — D3.18 |
| Store-backed `search`/`show` miss behaviour | search: exit 0, count 0; show: exit 3 `NotCached` — D3.18 |
| `issue due` exit code | 0 always (listing verb; `reason` column carries the data) — D3.11 |
| How the fake serves paged sync | One child call per batch (gh aggregates paging); `sync_rows.py` builders — D3.19 |

## 9. Deviations from the design plan (each with its reason)

1. **`issues/markers.py` added beside §8's five modules** (§4 lists
   `store.py sync.py rank.py due.py outbox.py`). Reason: the parser is
   pure, shared by `store.refresh_target` and later by chunks 8/10;
   keeping it inside `sync.py` would give `store.py` a reason to
   import the sync module for a data transform. An addition, not a
   replacement — the five designed modules keep their scope.
2. **`Relates:` accepted as a spelling of `related`.** The dispatch
   prompt names `Relates: #7` in the grammar while chunk 2 writes
   `Related:`; the parser accepts both so the store reads everything
   the surface has ever produced. Tolerated input is documented at the
   type (the house leniency rule).
3. **Link enrichment is lazy per refreshed issue**, not part of bulk
   sync. Reason: measured fact 4 — gh's list mode returns no comment
   data, and a repo-wide comment crawl is ~1,445+ API calls. §8's DDL
   and its "parsed from the comment markers" note are implemented
   as specified; only the population trigger is narrower.
4. **`snooze --reason` optional.** §5's usage line shows `--reason`
   without marking it optional; §8's semantics ("snooze sets
   next_look_at") make the note incidental. Optional, stored NULL when
   absent.
5. **`Queued` exits 3 rather than the §5 table's transport slot 5.**
   Design §8 states it explicitly ("the verb exits 3 with the outbox
   id"); the general table loses to the specific sentence, and the
   typed error + JSON detail distinguish a queueing from a guard
   refusal. If the operator prefers 5, it is a one-line change in
   `outbox.py` + this plan's errata.

## 10. Out of scope here (recorded, no action in this chunk)

- `milestone progress` reads from the cache (design §5) — chunk 9;
  schema v1 deliberately has no milestone table; chunk 9 arrives as
  migration v2 (D3.3).
- `enrichment.triage_state` — reserved NULL column for chunk 8's
  ledger states.
- `chunk_link` has no writer in chunk 3 (the orchestrator, §13,
  writes it).
- A repo-wide link-graph crawl verb — only if chunk 8's admission
  logic needs bulk relations (then a dedicated verb, not a sync
  change).
- Surface drift note, no work implied: design §5 spells `issue labels
  check`; chunk 2 landed `issue labels-check`. The landed spelling
  stays; if the design text is ever revised, it is a docs change.

## 11. Estimated diff size and risks

**Size**: ~1,280 lines added under `src/harness/` (issues/ package
≈ 965 across seven files; `cli.py` ≈ +260; `config.py` ≈ +20;
`errors.py`/`output.py` ≈ +16) and ~1,650 under `tests/` (nine new
files + fixture module + additive conftest fixture), ~60 lines removed
(the rewritten show/search CLI tests), plus the smoke rewrite.
Estimated total ≈ +2,900 / −60 across ~20 files — consistent with the
dispatch's M sizing for this chunk (3–4 days).

**Risks**:
1. **Chunk-2 CLI test churn** (§7.1–7.3) — every change extends a
   scripted sequence or re-targets a rewritten test; none weakens an
   assertion. The stage-3 reviewer checks exactly this.
2. **Search-qualifier drift** (a gh upgrade changing search syntax) —
   fails typed (exit 5) rather than silently partial; the recorded
   fallback is the full-dump path (D3.4). Measured working on the
   installed gh 2.102.0.
3. **Timestamp chronology** — guarded by parsing for comparisons
   (D3.5); a wire change to non-Z offsets would surface as a loud
   parse Transport, not silent mis-ordering.
4. **Double comment paging on acting verbs** (refresh + the verb's
   marker scan) — bounded cost, accepted in D3.14; revisit only if a
   chunk profiles it.
5. **mypy strict over `sqlite3`** — row values arrive as `Any`;
   the store's private column helpers check and narrow types so
   identity columns fail loudly (the D2.15 discipline carried into
   the store).

## 12. Hand-off notes for stages 2 and 3

- Stage 2's binding order is §3's B1→B10; the gates are §6's four
  `uv run` commands, quoted with exit codes in the stage report; the
  report block is the dispatch §4 Prompt 3.2 contract.
- Stage 3's checklist is dispatch §4's acceptance list (lines
  519–543) — items map to tests as follows: throwaway SQLite + WAL +
  v0 migration → B2; sync full/incremental/idempotence → B4; rank
  properties → B5/§4; due under a frozen clock + unsnoozed
  blocked-upstream → B5/B6; outbox exactly-once → B7/§4.6;
  read-before-write call order → B7; `fetched_at` + `--refresh` → B8;
  the wall-clock grep → §6; live smoke → B10.
- This plan does not restate the stage prompts; dispatch §4 lines
  545–624 carry them verbatim and the dispatcher pastes them.
