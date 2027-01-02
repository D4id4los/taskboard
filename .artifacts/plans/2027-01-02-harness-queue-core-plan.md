# [Plan] Harness Merge Queue — Chunk 1 "Queue Core" (ledger schema v3 and the pure decisions)

- **Date**: 2027-01-02
- **Kind**: stage-1 chunk plan (dispatch stage 1 of the three-stage protocol —
  `docs/agent_dispatch.org` §2; TDD-first; no implementation here).
- **Origin**: design round
  `.artifacts/plans/2027-01-02-harness-merge-queue-design-plan.md` §3
  (principles P1–P7, binding), §4 D1, D8, D10, §5 (normative: the DDL,
  `decide_entry`, `admit`, the due-step table, what `attempts` counts),
  §8, §9, §13 (rulings Q1–Q9, all accepted 2027-01-02), §14; dispatch
  plan `.artifacts/plans/2027-01-02-harness-merge-queue-dispatch-plan.md`
  §1 (the shared execution model) and §2 (this chunk's Covers, non-goals,
  Acceptance list and prompt 1.1's decision list).
- **Issue / branch**: #2505, `dx/harness-queue-core`, lane
  `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-queue-core`.
- **Planned by**: the dispatcher's interactive session. Two
  `harness-planner` sessions on this chunk died of provider-side
  failures before writing a line (run `813c367b`: context ~185k tokens,
  then header timeouts; run `68388ef3`: a 32,000-token reasoning burst
  that ended `length` with no output) — #2514, #2515, #2516. The walk
  re-enters at `stage1_verified` through `dispatch run --from`.
- **Rust**: none. Every path is under `harness/`; the gate is the
  harness's own (`uv run ruff check .`, `uv run ruff format --check .`,
  `uv run mypy .`, `uv run pytest .` from `harness/`).

## 0. Execution protocol (binding for stage 2; added 2027-01-02)

Two implementer sessions on this chunk ended their turn with no output
and no tool call right after the reading phase (#2518: a request whose
reasoning ran to the provider's output cap). The protocol below keeps
every request small — it is how the plan is meant to be executed anyway:

1. **Read, then write at once.** After reading §4–§10 once, start
   commit 1 of §10 immediately. The plan *is* the deliberation: do not
   re-derive it, do not plan the whole chunk before the first write, do
   not re-read a section you have already read.
2. **Small steps, one file per request.** One tool call per turn. Write
   a file in pieces of at most ~150 lines (create with the first piece,
   extend with edits); never compose a whole module inside one request.
3. **Commit 1 is tiny on purpose** — the migration's two `CREATE TABLE`
   statements and three indices plus the version bump and the two
   moved pins — finish and commit it before anything else is written.
4. **Commit after every green step**, before any longer command. Gates
   run in the foreground; `uv run pytest .` takes about two minutes.
5. If a turn ends without a tool call (the session's last message is
   reasoning only), the next turn starts with the next concrete write.

## 1. Scope

**Lands**: ledger schema version 3 (one migration adding `queue_entry`
and `queue_batch`); the row types; the ledger-bound store (the idempotent
enqueue; batch formation in one transaction; one claim-style primitive
for batch rows and one for entry rows; the composed transactions the
due-step table names — parked wait, split, eject, abort, landed, the
turn, finalize); the pure decisions (`decide_entry`, `formation_plan`,
`admit`, `main_is_where_batch_expects`, `red_batch_rule`,
`nothing_merged_since`, `park_rule`, `enqueue_rule`); the constants;
their tests.

**Does not land**: any git or `gh` child; any CLI verb; any change to
`dispatch/orchestrator.py`, `pr/merge.py`, `harness status` or any
existing transition, guard or exit code; any event kind; any dependency.

## 2. Facts (read on this branch, `main` at `268d2b03a`)

1. The ledger's schema version is a constant and its migrations a
   module tuple: `SCHEMA_VERSION = 2` at
   `harness/src/harness/dispatch/ledger.py:38`; `_MIGRATIONS` at `:43-112`
   — `(1, (…CREATE TABLE IF NOT EXISTS…))` and `(2, ("ALTER TABLE run
   ADD COLUMN compressed INTEGER NOT NULL DEFAULT 0",))`.
2. `connect(path)` opens with `isolation_level=None` (autocommit), WAL
   and `busy_timeout=5000` (`ledger.py:115-121`); `migrate` applies the
   pending statements inside `BEGIN IMMEDIATE … COMMIT`, rewrites the
   single `schema_version` row and is idempotent (`:124-146`).
3. The stores use no CHECK constraints; indices are spelled
   `CREATE INDEX IF NOT EXISTS idx_<table>_<what> ON <table>(…)`
   (`ledger.py:88`, `harness/src/harness/issues/store.py:79-80`).
4. Row mapping law: `_int_cell` — "anything else is schema drift — loud,
   never guessed" — raises `Tooling` (`ledger.py:550-555`); `_run_of`
   maps columns positionally (`:558-577`); `update_run` never nulls a
   set field (`:635-675`).
5. The typed-error contract: `HarnessError` maps to TOOLING by default;
   `Usage` exit 4; `Refused(reason)` exit 3 with `detail()`;
   `Tooling(cause)` exit 5 (`harness/src/harness/errors.py:32-88`).
   The ledger's own refusals subclass `Refused` and carry typed fields
   (`TransitionDenied` `ledger.py:473-482`, `RunAlreadyActive`
   `:485-493`).
6. `log_run_event(conn, store, clock, *, kind, data, run_id=None,
   chunk_id=None, stage=None)` writes the JSONL log first and the
   ledger `event` table second (`ledger.py:898-928`); `EventKind.NOTE`
   is one of the nine kinds (`harness/src/harness/logstore.py:31-42`).
   The design adds no kind (design §5 "Events").
7. The clock seam: `Clock` protocol with `now() -> datetime`;
   `FrozenClock(instant)` (`harness/src/harness/clock.py:13-34`).
8. The constants live in `harness/src/harness/config.py` with a `#:`
   comment each (`FIXUP_MAX_ATTEMPTS` at `:105`, `SCHEDULER_POLL_SECONDS`
   at `:110`); the roster follows at `:139-166` — untouched here.
9. Test idioms: a per-test ledger file through `connect(tmp_path /
   "ledger.db")` + `migrate` (`harness/tests/test_dispatch_ledger.py:46-50`),
   `EventStore(home=tmp_path)` (`:53-54`), `FrozenClock(datetime(2026,
   12, 30, 12, 0, 0, tzinfo=UTC))` (`:40-41`); the two version pins are
   `test_migrate_creates_current_schema` (`:69-79`, asserts
   `SCHEMA_VERSION == 2` at `:74`) and
   `test_migration_2_adds_compressed_column` (`:82-97`, asserts
   `migrate(conn) == 2` at `:92`). Hypothesis is pinned
   (`harness/pyproject.toml:23`) and used as `@given(…)` with
   `st.lists(st.integers(…))` (`harness/tests/test_dispatch_scheduler.py:455-462`).
10. Gates: ruff `line-length = 100`, rule set `E, F, W, I, UP, B, SIM,
    RUF`; mypy `strict = true`, `warn_unreachable = true`
    (`harness/pyproject.toml:27-44`).
11. The design's DDL and decisions (design §5, `:404-483`) and the
    clarification of what `attempts` counts (design §5, the paragraph
    after the due-step table) are normative.

## 3. Decisions

**D1 — Module layout.** A new package `harness/src/harness/queue/`:

- `__init__.py` — a one-line docstring only (the `dispatch/__init__.py`
  idiom); no re-exports.
- `rows.py` — `EntryState`, `BatchState`, `QueueEntry`, `QueueBatch`,
  the column tuples and the private row mappers.
- `decisions.py` — every pure function of §7 and the snapshot types
  (`QueueSnapshot`, `MergeEvent`, `MainPosition`, `Decision`, `Wait`,
  `WaitReason`, `RedOutcome`, `ParkOutcome`, `EnqueueVerdict`).
- `store.py` — every ledger-bound function of §6.
- `errors.py` — `QueueRowDrift(Tooling)`, `MemberNotWaiting(Refused)`,
  `TwoBatchesInFlight(Tooling)`.

The migration itself stays in `dispatch/ledger.py` (`_MIGRATIONS` gains
version 3; `SCHEMA_VERSION = 3`), because `migrate` is the one entry
(fact 2) and the queue store must never open its own migration path.

**D2 — The DDL** (§4 below) is design §5's text plus three indices and
nothing else. No CHECK constraint: the stores carry none (fact 3) and
the row mappers validate every enum cell (D4).

**D3 — Timestamps are `datetime` at the row boundary.** The ledger's
`Run` keeps raw ISO strings, but every consumer of a queue row compares
times (`nothing_merged_since`, the turn age, readiness order). The
mappers parse with `datetime.fromisoformat`; a cell that is not an
aware ISO instant raises `QueueRowDrift` — the `_int_cell` law applied
to time (fact 4). `tips_json` is decoded to a tuple in position order
(tip of position *i* is `tips[i - 1]`); a non-list or a non-string
member is `QueueRowDrift`.

**D4 — Unknown enum cells are drift.** A `state` cell outside its enum
raises `QueueRowDrift`, never a guessed value.

**D5 — Return convention of the store.** A state-changing function
returns `bool` — a row changed — or, for the composed transactions, the
tuple of PR numbers it moved. A conditional `UPDATE` that matches no row
is `False`: "not mine", never an error; the caller re-reads. A
transaction that cannot complete rolls back and raises its typed
refusal.

**D6 — Readiness order** is `ORDER BY enqueued_at, pr` over `waiting`
rows. `enqueued_at` is the PR's **first** enqueue time and survives a
re-activation, so a PR keeps its place in the queue across splits and
aborts.

**D7 — One transition primitive per table.** `transition_batch` and
`transition_entry` (§6) take a frozenset of source states, a target and
a frozen patch of the fields to set; every due-step row is one call.
The rule "no read-then-write" holds because the condition lives in the
`WHERE` clause.

**D8 — Batch identity.** `batch_id` is allocated inside the forming
transaction as `COALESCE(MAX(batch_id), 0) + 1` (the `BEGIN IMMEDIATE`
lock makes it exclusive) and the branch is `queue/<batch_id>` — one
`INSERT`, no placeholder row. `INTEGER PRIMARY KEY` honours an explicit
value and continues after it.

**D9 — The parked-wait count.** `record_park` increments `attempts` on
every current member of a batch in `testing`; if any member's new count
reaches `QUEUE_PARK_ABORT_AT` (3) the same transaction aborts the batch
and returns its unlanded members to `waiting` with their marks. A
member's count is never reset by a split or an abort — only a
re-activation on a new head resets it (design §5: "the count stays on
the entry").

**D10 — A red batch of one ends `aborted`.** `split_batch` (members back
to `waiting`, marked singleton) ends the batch `split`;
`eject_red_singleton` ejects the member and ends the batch `aborted`
with `note = "ejected:<pr>"`. `split` means "its members are waiting
again"; nothing waits after an ejection.

**D11 — `--force-batch` is the singleton mark.** No extra column: an
entry enqueued with `singleton = 1` forms a batch alone even when a
direct landing would do (design D8's singleton rule; D14's dogfooding
flag). `decide_entry` therefore needs no `force` parameter.

**D12 — Nothing merged since: equal counts as moved.**
`nothing_merged_since` is `True` only when every merge is strictly
before the evidence run's start (design D1; dispatch plan prompt 4.3
(c): a merge in the same second counts as moved).

## 4. The DDL (migration 3; verbatim from design §5 plus the indices)

```sql
CREATE TABLE IF NOT EXISTS queue_entry (
  pr INTEGER PRIMARY KEY, branch TEXT NOT NULL, head_sha TEXT NOT NULL,
  evidence_run_id INTEGER NOT NULL, evidence_started_at TEXT NOT NULL,
  state TEXT NOT NULL,             -- waiting | batched | landed | ejected | dropped
  batch_id INTEGER, position INTEGER,
  run_id TEXT,                     -- the owning walk, or NULL for a walk-less entry
  attempts INTEGER NOT NULL DEFAULT 0, singleton INTEGER NOT NULL DEFAULT 0,
  eject_reason TEXT, eject_detail TEXT,
  enqueued_at TEXT NOT NULL, updated_at TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS queue_batch (
  batch_id INTEGER PRIMARY KEY, state TEXT NOT NULL,
  -- building | testing | green | landing | split | landed | aborted
  base_sha TEXT NOT NULL, branch TEXT NOT NULL, pr INTEGER, head_sha TEXT,
  tips_json TEXT NOT NULL,         -- position -> T_i, in order
  next_position INTEGER NOT NULL DEFAULT 1, next_since TEXT,
  evidence_run_id INTEGER, note TEXT, claimed_by TEXT,
  created_at TEXT NOT NULL, updated_at TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_queue_entry_state ON queue_entry(state);
CREATE INDEX IF NOT EXISTS idx_queue_entry_batch ON queue_entry(batch_id, position);
CREATE INDEX IF NOT EXISTS idx_queue_batch_state ON queue_batch(state);
```

`SCHEMA_VERSION = 3`; the comment above the tuple entry cites design §5
and #2505. A version-2 file migrates forward with its `run`, `stage_run`
and `event` rows intact; a fresh file arrives at 3.

## 5. Row types (`queue/rows.py`)

```python
class EntryState(enum.StrEnum):
    WAITING = "waiting"; BATCHED = "batched"; LANDED = "landed"
    EJECTED = "ejected"; DROPPED = "dropped"

class BatchState(enum.StrEnum):
    BUILDING = "building"; TESTING = "testing"; GREEN = "green"; LANDING = "landing"
    SPLIT = "split"; LANDED = "landed"; ABORTED = "aborted"

#: A batch in one of these states is "in flight" (exactly one may exist).
BATCH_TERMINAL: frozenset[BatchState] = frozenset({SPLIT, LANDED, ABORTED})

@dataclass(frozen=True)
class QueueEntry:
    pr: int; branch: str; head_sha: str; evidence_run_id: int
    evidence_started_at: datetime; state: EntryState
    batch_id: int | None; position: int | None; run_id: str | None
    attempts: int; singleton: bool
    eject_reason: str | None; eject_detail: str | None
    enqueued_at: datetime; updated_at: datetime

@dataclass(frozen=True)
class QueueBatch:
    batch_id: int; state: BatchState; base_sha: str; branch: str
    pr: int | None; head_sha: str | None; tips: tuple[str, ...]
    next_position: int; next_since: datetime | None
    evidence_run_id: int | None; note: str | None; claimed_by: str | None
    created_at: datetime; updated_at: datetime
```

Column order follows the DDL top to bottom, left to right (the `_run_of`
convention). The mappers are `_entry_of(row)` and `_batch_of(row)`; the
column tuples `_ENTRY_COLUMNS` / `_BATCH_COLUMNS`.

## 6. The store (`queue/store.py`) — `conn` first, `clock` where a stamp is written

**Readers** (no clock): `get_entry(conn, pr)`, `get_batch(conn,
batch_id)`, `waiting_entries(conn)` (D6 order), `members_of(conn,
batch_id)` (position order), `entries_with_state(conn, state)`,
`batch_in_flight(conn)` — the one batch outside `BATCH_TERMINAL`, or
`None`; two raise `TwoBatchesInFlight` — and
`finalize_pending_batches(conn)` (`state = 'landed' AND note =
'finalize_pending'`, oldest first).

**Enqueue.** `enqueue(conn, *, pr, branch, head_sha, evidence_run_id,
evidence_started_at, run_id, singleton, clock) -> tuple[QueueEntry,
EnqueueVerdict]` executes `enqueue_rule` (§7) on the existing row:

- `ACCEPTED` — `INSERT` (`attempts 0`, `state waiting`, `enqueued_at`
  and `updated_at` = now).
- `NO_OP` — no statement; the stored entry is returned unchanged.
- `REACTIVATED` — one `UPDATE … WHERE pr = ? AND state IN (?, ?)` over
  the terminal `ejected`/`dropped` states, or over `waiting` with a
  different head: `head_sha`, `evidence_run_id`,
  `evidence_started_at`, `singleton`, `run_id`, `attempts = 0`,
  `eject_reason = NULL`, `eject_detail = NULL`, `state = 'waiting'`,
  `updated_at`; `enqueued_at` kept (D6). The update is conditional; a
  lost race returns the stored row with the verdict folded into
  `NO_OP`.

**Formation.** `form_batch(conn, *, members: Sequence[QueueEntry],
base_sha, clock) -> QueueBatch` — one `BEGIN IMMEDIATE` transaction:
allocate the id (D8); `INSERT` the batch (`building`, `tips_json '[]'`,
`next_position 1`); for each member in order `UPDATE queue_entry SET
state = 'batched', batch_id = ?, position = ?, updated_at = ? WHERE pr =
? AND state = 'waiting'`; if any member's update changes no row:
`ROLLBACK` and raise `MemberNotWaiting(pr)`. `COMMIT`; return the batch.
The caller passes exactly what `formation_plan` returned.

**Transition primitives** (D7):

```python
@dataclass(frozen=True)
class BatchPatch:
    pr: int | None = None; head_sha: str | None = None
    tips: tuple[str, ...] | None = None      # stored as tips_json
    evidence_run_id: int | None = None; note: str | None = None
    next_since: datetime | None = None; claimed_by: str | None = None
    clear_claim: bool = False                # sets claimed_by = NULL

@dataclass(frozen=True)
class EntryPatch:
    head_sha: str | None = None; evidence_run_id: int | None = None
    evidence_started_at: datetime | None = None; run_id: str | None = None
    attempts: int | None = None; singleton: bool | None = None
    eject_reason: str | None = None; eject_detail: str | None = None
    leave_batch: bool = False                # batch_id = NULL, position = NULL

def transition_batch(conn, batch_id, *, sources: frozenset[BatchState],
                     target: BatchState, clock, patch: BatchPatch = BatchPatch()) -> bool
def transition_entry(conn, pr, *, sources: frozenset[EntryState],
                     target: EntryState, clock, patch: EntryPatch = EntryPatch()) -> bool
```

`WHERE batch_id = ? AND state IN (…)` / `WHERE pr = ? AND state IN (…)`
with the source values as parameters; `patch` fields that are not
`None` are `SET`; `updated_at` always. Empty `sources` is a `Usage`
refusal before any statement (a caller bug, never a silent `False`).

**Composed transactions** (each `BEGIN IMMEDIATE … COMMIT`; a first
statement that changes no row rolls back and returns "nothing moved"):

| Function | Effect | Returns |
|---|---|---|
| `claim_build(conn, batch_id, *, actor, clock) -> bool` | `claimed_by = actor` where `state = 'building' AND claimed_by IS NULL` | a row changed |
| `release_claim(conn, batch_id, *, actor, clock) -> bool` | `claimed_by = NULL` where `claimed_by = actor` | a row changed |
| `record_park(conn, batch_id, *, clock) -> ParkOutcome` | members in `batched`: `attempts += 1`; any member at `QUEUE_PARK_ABORT_AT` → the batch `testing → aborted` (`note 'parked_three_times'`) and those members → `waiting` (marks kept, `leave_batch`) | `COUNT` or `ABORT` |
| `split_batch(conn, batch_id, *, clock, dropped: Mapping[int, str] = {}) -> tuple[int, ...]` | batch `testing → split`; each `batched` member in `dropped` → `dropped` (`eject_detail` = the mapping's text), every other → `waiting`, `singleton = 1`, `leave_batch` | the PRs returned to waiting |
| `eject_red_singleton(conn, batch_id, *, reason, detail, clock) -> bool` | the one `batched` member → `ejected` (`eject_reason`, `eject_detail`); batch `testing → aborted`, `note 'ejected:<pr>'` | both statements changed |
| `abort_batch(conn, batch_id, *, note, clock, after_position: int \| None = None) -> tuple[int, ...]` | batch from any non-terminal state → `aborted` (`note`); members in `batched` whose position is beyond `after_position` (all of them when `None`) → `waiting`, `leave_batch`, marks kept | the PRs returned to waiting |
| `mark_landed(conn, pr, *, batch_id, clock) -> bool` | entry `batched → landed` where `batch_id` matches | a row changed |
| `advance_turn(conn, batch_id, *, expected_position, clock) -> bool` | batch in `green`/`landing`: `state = 'landing'`, `next_position = next_position + 1`, `next_since = now` where `next_position = expected_position` | a row changed |
| `eject_entry(conn, pr, *, reason, detail, clock) -> bool` | entry `batched → ejected` with its evidence | a row changed |
| `set_finalize_pending(conn, batch_id, *, clock) -> bool` | batch in `green`/`landing` → `landed`, `note 'finalize_pending'` | a row changed |
| `finalize_batch(conn, batch_id, *, clock) -> bool` | batch in `green`/`landing` → `landed` with `note = NULL`; or `landed` with `note = 'finalize_pending'` → `note = NULL` | a row changed |

`abort_batch` with `after_position` is the stop-and-requeue rule of
design D6/§7 (the members behind an ejected or mismatched position were
tested with it and re-batch on the new `main`); chunk 3 calls it.

## 7. The pure decisions (`queue/decisions.py`) — no IO, no clock, no ledger

```python
@dataclass(frozen=True)
class MergeEvent: pr: int; merged_at: datetime
@dataclass(frozen=True)
class MainPosition: sha: str; tree: str        # main's head now
@dataclass(frozen=True)
class QueueSnapshot:
    batch: QueueBatch | None                   # the one in flight, or None
    waiting: tuple[int, ...]                   # PR numbers, readiness order
    merges: tuple[MergeEvent, ...]             # merges into main, any order
    main: MainPosition | None                  # None = could not read (P3)

class Decision(enum.StrEnum): DIRECT = "direct"; FORM_BATCH = "form_batch"; WAIT = "wait"
class WaitReason(enum.StrEnum):
    BATCH_NOT_GREEN = "batch_not_green"; NOT_MY_TURN = "not_my_turn"
    MAIN_MOVED = "main_moved"; MAIN_UNKNOWN = "main_unknown"
@dataclass(frozen=True)
class Wait: reason: WaitReason
class RedOutcome(enum.StrEnum): SPLIT = "split"; EJECT = "eject"
class ParkOutcome(enum.StrEnum): COUNT = "count"; ABORT = "abort"
class EnqueueVerdict(enum.StrEnum):
    ACCEPTED = "accepted"; NO_OP = "no_op"; REACTIVATED = "reactivated"
    REFUSED_LANDED = "refused_landed"; REFUSED_BATCHED = "refused_batched"
    REFUSED_SAME_HEAD = "refused_same_head"

def nothing_merged_since(evidence_started_at: datetime, merges: Sequence[MergeEvent]) -> bool
    # every merge strictly before the start (D12)

def decide_entry(entry: QueueEntry, snapshot: QueueSnapshot) -> Decision
    # state != waiting, or a batch in flight  -> WAIT
    # entry.singleton                           -> FORM_BATCH
    # alone and nothing_merged_since(...)       -> DIRECT
    # otherwise                                 -> FORM_BATCH

def formation_plan(waiting: Sequence[QueueEntry], max_batch: int = MAX_BATCH) -> tuple[int, ...]
    # waiting is in readiness order (D6); empty -> ()
    # first entry singleton -> (that pr,)
    # otherwise the non-singleton entries in order, at most max_batch
    # max_batch < 1 is a Usage error

def main_is_where_batch_expects(batch: QueueBatch, position: int, main: MainPosition | None) -> bool
    # main None -> False; position 1 -> main.sha == batch.base_sha
    # position i > 1 -> main.tree == batch.tips[i - 2]; a missing tip -> False

def admit(entry: QueueEntry, batch: QueueBatch, snapshot: QueueSnapshot) -> Literal["LAND"] | Wait
    # batch.state != GREEN          -> Wait(BATCH_NOT_GREEN)
    # batch.next_position != entry.position -> Wait(NOT_MY_TURN)
    # snapshot.main is None         -> Wait(MAIN_UNKNOWN)
    # not main_is_where_batch_expects(batch, entry.position, snapshot.main) -> Wait(MAIN_MOVED)
    # else "LAND"

def red_batch_rule(members: Sequence[QueueEntry]) -> RedOutcome
    # one member -> EJECT; more than one -> SPLIT; none -> Usage

def park_rule(attempts_before: int) -> ParkOutcome
    # attempts_before + 1 >= QUEUE_PARK_ABORT_AT -> ABORT else COUNT; negative input -> Usage

def enqueue_rule(existing: QueueEntry | None, head_sha: str) -> EnqueueVerdict
    # None                                         -> ACCEPTED
    # waiting, same head                           -> NO_OP
    # waiting, different head                      -> REACTIVATED
    # batched, same head                           -> NO_OP
    # batched, different head                      -> REFUSED_BATCHED
    # landed                                       -> REFUSED_LANDED
    # ejected/dropped, different head              -> REACTIVATED
    # ejected/dropped, same head                   -> REFUSED_SAME_HEAD
```

## 8. Constants (`harness/src/harness/config.py`, a `#: ` comment each)

```python
QUEUE_BRANCH_PREFIX = "queue/"      # design §10: a batch branch is recognisable
MAX_BATCH = 4                       # design D8
QUEUE_POLL_SECONDS = 60             # design D11 / §8
QUEUE_POLL_LIMIT = 120              # two hours of polls — the MainRed wait's bound
TURN_SECONDS = 300                  # design D6
QUEUE_PARK_ABORT_AT = 3             # design §5 / §7: the third park aborts the batch
QUEUE_MODE = "shadow"               # design D14: the default until the shadow week ends
```

## 9. Test catalogue (typed assertions only; no network; no sleep; no wall clock)

Every file under `harness/tests/`. Existing pins that move with the
measured truth (their own comments say so): `test_dispatch_ledger.py`
`test_migrate_creates_current_schema` asserts `SCHEMA_VERSION == 3`
(`:74`) and the table set gains `queue_entry`, `queue_batch`;
`test_migration_2_adds_compressed_column` asserts `migrate(conn) == 3`
(`:92`). Nothing else in the suite pins the version.

**`tests/test_queue_rows.py`**
- `test_entry_row_round_trips_every_column` — insert through the store,
  read back through `get_entry`; all fields equal.
- `test_batch_row_decodes_tips_in_position_order` — `tips_json`
  `["a", "b"]` reads as `("a", "b")`.
- `test_unknown_entry_state_cell_is_drift`, `test_unknown_batch_state_cell_is_drift`
  — a raw `UPDATE … SET state = 'bogus'` then the reader raises
  `QueueRowDrift` (`pytest.raises(QueueRowDrift)`).
- `test_naive_timestamp_cell_is_drift`, `test_malformed_tips_cell_is_drift`.

**`tests/test_queue_decisions.py`** (table-driven with `pytest.mark.parametrize`)
- `test_decide_entry_table` — one row per branch of §7: not waiting →
  WAIT; batch in flight → WAIT; singleton alone → FORM_BATCH; alone and
  unmoved → DIRECT; alone but moved → FORM_BATCH; not alone → FORM_BATCH.
- `test_nothing_merged_since_is_strict` — a merge one microsecond before
  → True; equal → False; after → False; empty → True.
- `test_formation_plan_table` — empty; cap at 4; order kept; a
  singleton first forms alone; singletons behind a plain entry are
  skipped; `max_batch=0` raises `Usage`.
- `test_main_is_where_batch_expects_table` — position 1 by SHA; position
  2 by the tree of tip 1; `None` main → False; a missing tip → False.
- `test_admit_table` — each wait reason in the design's order, then
  `"LAND"`; `MAIN_UNKNOWN` before `MAIN_MOVED`.
- `test_red_batch_rule`, `test_park_rule` (0→COUNT, 1→COUNT, 2→ABORT,
  −1→Usage), `test_enqueue_rule_table` (eight rows).

**`tests/test_queue_store.py`** (a real ledger file per test under
`tmp_path`; the `conn`/`store`/`_CLOCK` idiom of
`test_dispatch_ledger.py:40-54`)
- `test_migration_3_keeps_version_2_rows` — build a v2 file from
  `_MIGRATIONS[:2]` with a `run` row and an `event` row, set the version
  to 2, `migrate` → 3; both rows read back unchanged; both queue tables
  exist; a second `migrate` is a no-op.
- `test_enqueue_accepts_then_is_no_op_for_same_head`.
- `test_enqueue_reactivates_an_ejected_entry_on_a_new_head` — attempts
  and eject fields cleared, `enqueued_at` kept, `singleton` taken from
  the call.
- `test_enqueue_reactivates_a_waiting_entry_whose_head_moved`.
- `test_enqueue_refusal_verdicts_write_nothing` — landed; batched with a
  new head; ejected with the same head: the row is equal before and
  after (`get_entry` equality) and the verdict is the typed one.
- `test_form_batch_is_one_transaction` — three members become `batched`
  with positions 1, 2, 3; the batch reads `building`, branch
  `queue/<id>`, `tips == ()`, `next_position == 1`.
- `test_form_batch_rolls_back_when_a_member_stopped_waiting` — a second
  connection flips one member to `dropped` between the plan and the
  call; `MemberNotWaiting` is raised and the ledger holds no batch row
  and no `batched` entry.
- `test_two_connections_racing_claim_build_change_one_row` — two
  connections to one file; exactly one `claim_build` returns `True`;
  `release_claim` by the loser returns `False`, by the winner `True`.
- `test_transition_refuses_a_wrong_source_state` — `False`, row
  unchanged; `test_transition_with_empty_sources_is_usage`.
- `test_record_park_counts_then_aborts_at_three` — COUNT, COUNT, ABORT;
  after ABORT the batch is `aborted` and its members `waiting` with
  `singleton` unchanged and `attempts == 3`.
- `test_split_batch_returns_members_as_singletons` — batch `split`;
  members `waiting`, `singleton` True, `batch_id` None; the returned
  tuple is in position order; a member in `dropped` is `dropped` with
  its detail.
- `test_eject_red_singleton_ejects_and_aborts_the_batch`.
- `test_abort_batch_returns_only_members_behind_after_position`.
- `test_advance_turn_requires_the_expected_position` — position 2 →
  `False`; position 1 → `True`, then `next_position == 2`, `state ==
  landing`, `next_since == _CLOCK.now()`.
- `test_mark_landed_requires_the_batch_id`.
- `test_finalize_pending_then_finalize` — `set_finalize_pending` →
  `finalize_pending_batches` lists it; `finalize_batch` clears the note
  and the reader no longer lists it.
- `test_batch_in_flight_is_none_two_is_drift` — none; one; two raw rows
  → `TwoBatchesInFlight`.

**`tests/test_queue_property.py`** (hypothesis; a fresh in-memory ledger
per example — `sqlite3.connect(":memory:", isolation_level=None)` with
the two pragmas of `connect`, then `migrate`; no file, no second
connection, so no fixture scope is involved)
- `test_interleavings_never_admit_two_members_or_out_of_order` —
  `@given` draws up to 40 events from: arrive(PR, singleton, moved?),
  form, advance, admit(PR). The world keeps `main` where the batch
  expects it. Invariants, asserted after every event: (1) `admit` said
  `"LAND"` for at most one position since the last advance; (2) the
  positions that landed form `1, 2, 3, …` with no repeat; (3) every
  formed batch has at most `MAX_BATCH` members and a singleton-first
  batch has exactly one; (4) `decide_entry` returned `DIRECT` only for a
  lone, unmarked, unmoved waiter with no batch in flight. A non-vacuity
  guard: at least one batch was formed and one member landed across the
  drawn events (the generator makes a `form` and an `advance` likely;
  `@settings(max_examples=200)`).

## 10. RED→GREEN order (one commit per line, gates green each time)

1. `feat(harness): ledger schema v3 — the queue tables (#2505)` — the
   migration, `SCHEMA_VERSION`, the two moved pins,
   `test_migration_3_keeps_version_2_rows`.
2. `feat(harness): queue row types and mappers (#2505)` — `rows.py`,
   `errors.py`, `tests/test_queue_rows.py`.
3. `feat(harness): queue constants and entry rules (#2505)` — §8,
   `enqueue_rule`, `tests/test_queue_decisions.py`'s rule tables.
4. `feat(harness): queue store — the enqueue (#2505)` — `enqueue` and
   its tests.
5. `feat(harness): queue decisions — formation, decide_entry, admit (#2505)`
   — `formation_plan`, `decide_entry`, `main_is_where_batch_expects`,
   `admit`, their tables.
6. `feat(harness): queue store — batch formation in one transaction (#2505)`
   — `form_batch`, its two tests, `batch_in_flight`, `members_of`.
7. `feat(harness): queue store — the claim-style transitions (#2505)` —
   `transition_batch`, `transition_entry`, `claim_build`,
   `release_claim`, their tests including the two-connection race.
8. `feat(harness): queue store — parks, split, eject, abort, the turn, finalize (#2505)`
   — the composed transactions and their tests; `park_rule`,
   `red_batch_rule` with theirs.
9. `test(harness): queue interleavings never admit two members at once (#2505)`
   — the property test.

Each behaviour goes RED first for the expected reason (an
`ImportError`/`AttributeError` for a missing symbol is expected only at
step boundaries; within a step the failing assertion must be the
behaviour's), then GREEN; commit after each line.

## 11. Acceptance mapping (dispatch plan §2 → here)

| Dispatch-plan acceptance | Where it is pinned |
|---|---|
| v2 → v3 with rows intact; `migrate` idempotent; fresh ledger at 3 | `test_migration_3_keeps_version_2_rows`, the two moved pins |
| `decide_entry` direct only for a lone waiter, no batch in flight, nothing merged | `test_decide_entry_table`, property invariant (4) |
| `admit` lands only on green + my turn + main where expected; typed waits | `test_admit_table`, `test_main_is_where_batch_expects_table`, invariants (1) (2) |
| formation one transaction, cap, FIFO, singleton rule; racing claims see one row | `test_form_batch_is_one_transaction`, `test_formation_plan_table`, `test_two_connections_racing_claim_build_change_one_row` |
| every due-step setter changes exactly the design's rows and reports it | §6's tests, `test_transition_refuses_a_wrong_source_state` |
| the third park aborts; an earlier park only counts | `test_record_park_counts_then_aborts_at_three`, `test_park_rule` |
| the property test and its two named invariants | `test_interleavings_never_admit_two_members_or_out_of_order` |
| gates green; no test weakened; no network, sleep or wall clock; typed assertions | the harness gates; the suite-wide no-network audit (`tests/conftest.py`) |

## 12. Risks

- **`UPDATE … WHERE state IN (…)` with an empty frozenset** would match
  nothing silently — D7 makes it a `Usage` error.
- **`fromisoformat` on Python 3.12** accepts `Z` and offsets; the
  ledger's own stamps are `datetime.isoformat()` output. A naive stamp
  is refused (D3) — a test pins it.
- **The two-connection race test** needs a real file (WAL) and a second
  `connect()`; under `tmp_path` this is deterministic because the first
  claim commits before the second runs.
- **Property test runtime**: in-memory ledgers and ≤ 40 events per
  example keep it well under the suite's norms; the non-vacuity guard
  keeps it honest.

## 13. Out of scope (and who consumes what)

- Every effect: git, `gh`, the build, the batch PR, `pr_wait`,
  `queue status`/`abort` — chunk 2 (#2506); landing, the tree check,
  `queue run` — chunk 3 (#2507); the walk's queue step, `queue add`,
  `harness status`, the law edits — chunk 4 (#2508).
- A stage agent's death by provider failure, the provider timeouts and
  the planner's context growth — #2514, #2515, #2516 (filed by the
  dispatcher tonight; nothing in this chunk).
- The scheduler defects that made `--all-ready` unusable — #2510,
  #2511.
