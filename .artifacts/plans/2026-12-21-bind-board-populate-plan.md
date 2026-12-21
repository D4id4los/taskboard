# [Plan] BindBoard / publish_on: populate a published local board (issue #1770)

- **Date**: 2026-12-21
- **Kind**: stage-1 chunk plan (three-stage protocol) — one chunk: teach
  `publish_on`'s `BindBoard` to enqueue the create-class outbox ops for a
  published board's unbound live descendants, so wave-1's "rebind and push
  with the existing verbs" recovery actually pushes.
- **Origin**: issue #1770 (split from #1618 per operator ruling 2026-12-02,
  H1 Q69a); OD-1/OD-2 of the board-delete undo design
  (`.artifacts/plans/2026-11-29-board-delete-undo-recovery-plan.md` §D2
  step 4 / §D4); the wave-1 UX contract
  (`.artifacts/plans/2026-11-28-board-verb-undo-wave1-ux-journey-plan.md`).
- **Status**: READY — no human gate; engine/sync behaviour only, no UI
  surface delta (§11), merges on green.
- **All `file:line` citations verified on this tree** (`fix/bind-board-populate-2026-12-21`
  @ `9fd15b466`) by this planner. Every command named in §10 was run to
  produce the counts quoted.

## 1. The defect, reproduced by reading

**The recovery contract.** A pushed `DeleteBoard` undo restores the board
UNBOUND (`remote: None`) — the Deck board is gone server-side — and the
design says the user "rebinds and pushes with the existing verbs"
(`crates/taskboard-domain/src/undo.rs:1420-1426`; design record
`.artifacts/plans/2026-11-29-board-delete-undo-recovery-plan.md` §D2
step 4, §D4). To make that posture honest, the undo batch **deliberately
drops every board-scoped op** the child restore verbs planned
(`crates/taskboard-domain/src/undo.rs:1560-1616`, the `actions.retain`):
"the unbound posture plans ZERO board-scoped remote ops … No flush is
re-queued: an unbound board has no board-scoped push group until a
re-bind."

**The gap.** The re-bind ceremony is `boards publish` / GUI
`publish_board` → `publish_on` (`crates/taskboard-app/src/commands/boards.rs:768`)
→ remote `create_board` (title + color only, boards.rs:809-812) →
`StateCommand::BindBoard` (boards.rs:818-824). The `BindBoard` planner arm
(`crates/taskboard-domain/src/command.rs:2592-2694`) wipes stale
descendant refs to `None` (the bind-wipe, command.rs:2629-2684) and
enqueues **nothing**. The sync actor cycles only bound boards
(`crates/taskboard-sync-nextcloud/src/actor.rs:566`), so after bind the
next cycle pushes whatever the outbox holds — for a restored board,
nothing. Result: an empty Deck board; every stack, label and task stays
locally unbound. The stranded state is exactly the one the undo retain
manufactured; `BindBoard`'s own comment ("create-class ops stay queued",
command.rs:2632-2634) presumes a population the undo path removed.

**Second reachable posture, same defect.** A fully-synced bound board →
`UnbindBoard` (outbox untouched but empty — everything drained;
command.rs:2695-2719) → `boards publish` to a new remote: bind wipes the
bound descendant refs (they name the old remote), enqueues nothing →
empty Deck board, stranded content.

**What is NOT broken (and must not regress).** A freshly-built local
board (created via local verbs while unbound) already has its create ops
queued — every planner verb enqueues unconditionally
(command.rs:2046 CreateStack, 2159 CreateLabel, 2261 AssignLabel, 2334/2352/2370
UpdateBoard, 1351/4791 CreateTask, 970 FlushBoardAppData). For that
board, today's publish already drains the queue onto the fresh board —
pinned end-to-end by `v16_publish_creates_binds_and_reports`
(`crates/taskboard-app/tests/cli/cli_attach.rs:220` "The queued local
create drains onto the fresh board"). The fix must dedup against this
population, never double-enqueue.

**Also missing on publish (same arm, same fix):**
- `UpdateBoard(archived)`: `create_board` carries title+color only
  (boards.rs:809-812; the wire shape `mapping::board_changes_from` adds
  archived only on the update path, execute.rs:166-202). A restored
  archived board publishes unarchived remotely with nothing queued.
- `FlushBoardAppData`: the undo retain explicitly dropped the flush
  (undo.rs:1567-1568) and publish never re-queues it — the sidecar
  app-data document (rules, habits, time entries, per-task app fields)
  never re-uploads onto the fresh board.

**Wire-format/schema constraint (issue):** satisfied by construction —
the fix enqueues existing `LocalOp` kinds only; `outbox.op_kind` tags
already cover all of them (`crates/taskboard-domain/src/outbox.rs:144-165`);
no SQLite migration, no new wire payload.

## 2. Binding decisions

### D1 — Shape: `upload_local: bool` on `StateCommand::BindBoard` (not a new command, not always-on)

`BindBoard` grows one field:

```rust
BindBoard {
    board: BoardId,
    remote: RemoteBoardId,
    connector: ConnectorId,
    /// Publish posture (`publish_on`): after the bind-wipe, enqueue the
    /// create-class ops for every live descendant left unbound, plus
    /// `UpdateBoard` when the board is archived and one
    /// `FlushBoardAppData` when the board holds document-lane content.
    /// `false` (serde default) is today's behaviour byte-for-byte.
    #[serde(default)]
    upload_local: bool,
}
```

Evidence for the choice:

- **Three callers with different intents.** `BindBoard` is sent by
  `publish_on` (boards.rs:818, target is a board this process just
  created — provably empty), `select_on` (boards.rs:1332, target is an
  EXISTING remote board of unknown content, reconciled by title —
  `ReconcileByTitle` runs in the same ceremony, boards.rs:1274-1276), and
  `files_bind_on` (boards.rs:1126-1128, files lane: content re-derives
  structurally next cycle, no outbox fan-out exists or applies).
  Always-on enqueue would make `select` push creates onto an existing
  remote where title-reconcile is the safe path (duplicate-create churn
  before reconcile merges), and would enqueue Deck create ops for a
  files-bound board that the Deck connector would strand forever (the
  actor skips non-Deck bindings loudly, actor.rs:572-575). The house
  precedent is explicit: "the engine cannot know the operator's intent;
  the flag gate is UX policy, caller-owned (DF-2)"
  (`crates/taskboard-app/src/commands/boards.rs:1310-1312`).
- **A separate `PopulateBoardOutbox` command would open an unrecoverable
  crash window.** A plan's actions commit atomically — one
  `persist_batch` per engine command
  (`crates/taskboard-state/src/actor.rs:1230`, then
  `core.interpret`, actor.rs:1250). Bind+fan-out in ONE `CommandPlan`
  (this design) has no window where the bind committed but the
  population did not. Two commands (bind, then populate) leave: bind
  committed, crash before populate → board bound, content stranded,
  re-run publish refused `BoardAlreadyBound` (boards.rs:791-800), no
  recovery verb. Rejected.
- **The issue's own text** names `upload_local: true` as a blessed
  alternative; this plan adopts it verbatim as the field name.
- **`#[serde(default)]` is mandatory**: `StateCommand` is
  `Serialize + Deserialize` (`crates/taskboard-domain/src/messages.rs:22-23`)
  and journal entries embed commands verbatim — user workspaces hold
  persisted `BindBoard` journal entries without the field (snapshot
  evidence: `crates/taskboard-state/tests/snapshots/s10_persisted_state.snap:162-167`).
  Default `false` = today's semantics, old journals parse.
- **Undo posture unchanged**: all three undo-catalogue rows match
  `BindBoard { .. }` / `BindBoard { board, .. }`
  (`crates/taskboard-domain/src/undo.rs:745, 1001, 2091`) — they compile
  untouched; `BindBoard` stays `NotUndoable(BoardCeremony)`; the flag
  changes nothing about the undo machinery and the OD-1 retain at
  undo.rs:1591-1616 is NOT touched (the undo still plans zero ops; the
  population happens at bind time).
- **Files-target leniency**: `upload_local: true` with a non-Deck
  `remote` (unreachable from every current caller — `publish_on` mints
  `RemoteBoardId::deck(created.id)`, boards.rs:821) plans the plain bind,
  no fan-out; documented at the arm as deliberate leniency, not a typed
  refusal (a new `CommandError` variant for a caller bug is surface
  churn). The Deck-create ops for a files board would strand, which is
  why no caller passes true there.

### D2 — The fan-out rule (the planner arm's `upload_local: true` path)

After the existing guards (same-binding no-op, `BoardAlreadyBound`,
`RemoteBoardInUse`) and the bind-wipe pass, when `upload_local` is set
and the bind target is Deck-tagged, enqueue — in this order, one
`enqueue(LocalOp::…, ids, now)` per op (`enqueue`:
command.rs:5110-5116):

1. **`CreateStack(s)`** for every live stack of the board
   (`s.board == board_id && !s.deleted`) whose post-wipe binding is
   unbound — i.e. `!(s.remote.is_some_and(|r| r.board == *remote))` —
   AND no `LocalOp::CreateStack(s)` already queued in `outbox`.
2. **`CreateLabel(l)`** — same rule over live labels (`l.board == board_id && !l.deleted`).
3. **`CreateTask(t)`** — same rule over live tasks
   (`t.is_live()` per the wipe pass's own predicate, command.rs:2655-2658;
   membership in the board's live stacks).
4. **`AssignLabel(t, l)`** for every membership of every task that got a
   `CreateTask` in step 3 (`t.label_memberships`), skipping pairs with a
   queued `AssignLabel(t, l)`. The assign rides the task's create group
   push-side (`plan_task_groups` buckets per task; the create is
   primary — `MaterializedOp::CreateTask`'s subsumed handler assigns
   through the dedicated sub-endpoint, execute.rs:526-568), and the
   label's remote id is available by then: `CreateLabel` groups rank
   before task groups (`kind_rank`, push.rs:551-561) and a successful
   create extends the executor's overlay in-cycle (execute.rs:299-302).
5. **`UpdateBoard(board_id)`** iff `board.archived` is true (the create
   carried title+color; archived is the one divergent field), skipping
   when an `UpdateBoard(board_id)` op is already queued.
6. **`FlushBoardAppData(board_id)`** iff the board holds document-lane
   content — any live task on the board (per-task app fields, time
   entries, reminder rules and mutes all key on tasks) OR any habit row
   with `habit.board == board_id` (`Habit.board`,
   crates/taskboard-domain/src/habit.rs:645; `habits_for` filters on it,
   appdata.rs:3160-3167) — skipping when a `FlushBoardAppData(board_id)`
   op is already queued. A redundant flush is harmless bookkeeping
   ("a stale or duplicated trigger is harmless bookkeeping, never a
   delta", outbox.rs:86-88) and the fresh board's `Absent` evidence puts
   the flush into rebuild scope (flush.rs:295-304, 332-336), but an
   empty board must not gain a sidecar document it never had: the gate
   keeps the bare-board publish byte-identical.

The outcome stays `CommandOutcome::Bound { wiped_refs }` — **no new
receipt field, no outcome shape change** (§11's no-UI-delta rule); the
upload is observable through the outbox/sync status, not through a new
surface.

### D3 — Ordering and dependency (confirmed from the pipeline, nothing new needed)

- `plan_pushes` buckets ops per entity and sorts groups by
  `kind_rank`: Board(0) → Stack(1) → Label(2) → Task(3) → Document(4),
  then queue position within a kind
  (`crates/taskboard-domain/src/push.rs:523-527, 551-561`). The fan-out's
  enqueue order matches the ranks; queue order also preserves
  stack-before-stack relative order, though the wire carries each
  stack's `order` field anyway (create_stack sends `row.title, row.order`,
  execute.rs:96-105).
- The created stack's remote id reaches its tasks **within one cycle**:
  a successful `CreateStack` inserts the echoed `RemoteStackId` into the
  executor's `stack_by_local` overlay (execute.rs:108-111), and task
  groups execute after stack groups in the same cycle, resolving the
  stack through it (execute.rs:475-477). A task whose stack create
  failed classifies per the existing table (reject `LocalData` when the
  stack never bound, execute.rs:475-477) and retries next cycle.
- The document flush cannot race the creates: the actor defers document
  groups and executes the flush **between the cycle's pull and its
  report** (execute.rs:69-74; actor.rs:638-645), so the flush's
  card-keyed entries see the cycle's echoed card ids (push.rs:523-525,
  549-550).
- Burst shape: the drain executes groups sequentially; there is no rate
  limiter, and none is added. The one big-boredom risk — a restored
  500-task board becomes ~500+ wire calls in the first cycle — is
  already instrumented, not bounded: `analyze_outbox_burst` +
  `emit_outbox_burst_watch` measure the drain at the actor boundary
  (actor.rs:630-637; `OutboxBurstStats`, watch.rs:530-539), a 429's
  advertised floor schedules the retry (execute.rs abort path,
  actor.rs:648-671), and a transport failure aborts the cycle with the
  landed outcomes kept (actor.rs:648-656). This is byte-for-byte the
  burst a fresh populated board's first publish already produces today
  (v16's posture, scaled) — no new limiter is in scope for #1770.

### D4 — Idempotency and interruption matrix

| Scenario | Outbox before | What happens | Outbox after |
|---|---|---|---|
| Publish called twice | populated stranded board; ops after bind 1: the fan-out | bind 2 hits the same-binding guard → `NoOp` (command.rs:2607-2608; app-side guard refuses earlier still, boards.rs:791-800) | unchanged |
| Fresh local board (ops already queued) + publish | `CreateStack/CreateTask/…` queued from verbs | fan-out dedups: every descendant already has its create → steps 1-4 enqueue nothing | exactly the pre-existing ops (+ UpdateBoard/Flush gates if earned) |
| Publish, first stack POST lands, transport dies mid-cycle | the fan-out's ops | group aborts; landed outcomes kept, rest stay queued; next cycle re-plans (actor.rs:648-671). The landed-but-unreported create re-POSTs next cycle → the Deck duplicate is collapsed by the existing crash-window duplicate machinery (pipeline §2b, push.rs:581-588 / R-dup) — Deck has no idempotency keys; this hazard is pre-existing for ALL creates (execute.rs:558-562) and is not new here | landed ops drained; remainder queued |
| Descendant created locally while publish is in flight | n/a | verbs enqueue unconditionally; before bind the op was already queued (dedup covers it), after bind it queues normally; both drain on the next cycle | one op per entity |
| Bind wiped stale refs, then re-publish to ANOTHER new remote (user republished after the first restore) | fan-out ops from bind 1, partially drained | bind 2: unbound descendants (creates still queued or drained-successfully-bound) — dedup skips queued creates; already-bound-to-old-remote descendants are wiped again (their refs name the old remote) and re-enqueued | consistent: one live create per unbound descendant |
| Repeat `upload_local: true` bind, same remote | fan-out ops from bind 1 | `NoOp` — the fan-out lives inside the arm AFTER the same-binding return | unchanged |

The "op enqueued twice must not create a duplicate" requirement is met
at the source: the dedup checks (D2 steps 1-6) plus the same-binding
`NoOp` guard. The push-side re-POST-after-transport-loss duplicate is
the pre-existing no-idempotency-key law, reconciled pull-side (§D3), and
out of scope to change.

### D5 — What counts as "unbound live" (evidence)

- **Live**: the same predicates the bind-wipe itself uses — stacks
  `!s.deleted` (command.rs:2640-2645), tasks `t.is_live()` within the
  board's live stacks (command.rs:2655-2658), labels `!l.deleted`
  (command.rs:2672-2677). Tombstoned descendants (deleted tasks/stacks/
  labels) are NOT enqueued — their deletes finalized with the old board;
  the restore verbs re-enqueue creates for them case-by-case when the
  user restores them individually (plan_task_restore Case 2,
  command.rs:4786-4791; plan_stack_restore, command.rs:4836-4841).
- **Unbound**: post-wipe `remote` is `None` OR names a different remote
  board (the wipe already set those to `None` in the plan's local rows).
  A descendant whose ref already names the bind target ("pathological-
  but-possible", command.rs:2631-2632) is bound — NOT enqueued.
- **Labels with no tasks**: enqueued — Deck labels are board-scoped and
  the label's local row is live unbound; `CreateLabel` needs nothing
  else.
- **Archived stacks**: `CreateStack` sends title+order only (no
  archived on the Deck stack-create wire, execute.rs:96-105) — the same
  field gap every stack create has today; syncing stack `archived` is
  NOT introduced by this chunk (no existing op kind carries it; a new
  wire payload is forbidden by the issue). Noted as a known pre-existing
  gap, not a regression of this fix.
- **Board ops**: `UpdateBoard` only when `board.archived` (D2 step 5);
  `FlushBoardAppData` gated per D2 step 6.

### D6 — No schema or wire change; what does change byte-wise

Zero SQLite schema change; zero new `LocalOp` variant/tag; zero new Deck
endpoint or payload. The one representation change: persisted journal
entries for NEW binds carry `upload_local` (`false` for every
non-publish caller); old journals parse via `#[serde(default)]` (D1).
Four committed insta snapshots gain one line per `BindBoard` journal
entry (§6 goldens).

## 3. Chunk list

**One chunk.** The state-engine change (messages + planner + tests) and
the app-side change (three call sites' field value) are one reviewable
behaviour — the app diff is four one-line field additions. Splitting
them would put a compile-broken or behaviour-dead commit mid-stack.

## 4. TDD order — RED first

The RED runs happen on trees where the code compiles but the behaviour
is un-edited; their failure output is pasted verbatim into the commit
body (§9). No commit lands red.

1. **Commit 1 — `feat(domain): BindBoard grows upload_local`**: the
   `messages.rs` field with `#[serde(default)]`; every existing
   construction site gets `upload_local: false` (§6 mechanical
   inventory) — including `publish_on`: commit 1 is behaviour-neutral,
   the flip to `true` is commit 3. The four snapshot re-baselines land
   in this commit (`upload_local: false` lines; insta review: every
   change is exactly that line on a `BindBoard` journal entry). Gate
   green; behaviour byte-identical to `main`.
2. **Commit 2 — `fix(domain): publish upload enqueues the unbound descendants (#1770)`**:
   the RED planner tests are written first against commit 1's tree and
   run RED (the arm still ignores the flag — zero ops planned); the RED
   output is captured; then the fan-out (§D2) lands in the same commit
   with the tests; RED + GREEN outputs pasted in the body. Includes the
   engine snapshot scenario RED→GREEN (its snap review shows the
   stranded outbox becoming the populated one).
3. **Commit 3 — `fix(app): publish_on uploads local content (#1770)`**:
   boards.rs:819 flips to `upload_local: true`; the e2e
   `v22_publish_uploads_a_populated_local_board` lands here (RED
   captured against commit 2's tree, where the flag exists but
   publish_on still passes false — the wiremock mounts never fire).

## 5. Test catalogue (all names final)

**Domain planner — `crates/taskboard-domain/src/command.rs` tests module
(the `run` helper's module; new tests beside
`bind_board_sets_the_remote_binding_without_an_outbox_op`, command.rs:8683):**

1. `publish_upload_enqueues_unbound_descendants_in_dependency_order` —
   **the RED test.** Populated unbound board: 2 stacks, 1 label, 3 live
   tasks (one with a label membership, one archived, one done), a habit
   row on the board, board `archived: true`, empty outbox.
   `BindBoard { upload_local: true }` → the plan's enqueued ops read
   exactly: `CreateStack×2, CreateLabel, CreateTask×3, AssignLabel,
   UpdateBoard, FlushBoardAppData` — stacks/labels/tasks in the
   fixture's id order (the planner iterates `BTreeMap` values, so the
   fixture's fixed uuids make the sequence deterministic), board upsert
   present, outcome `Bound { wiped_refs: 0 }`. Today: zero enqueued ops
   (the pin at command.rs:8704 proves the current shape).
2. `upload_skips_descendants_with_queued_create_ops` — same fixture but
   the outbox pre-holds `CreateStack/CreateTask/AssignLabel` for the
   descendants (the fresh-local posture) → no duplicate create-class
   ops; the planned op set is the queued set plus only the earned
   gates.
3. `upload_plans_create_for_wiped_stale_ref_descendants` — the exact
   restore posture: descendants hold refs naming `deck(7)`, bind
   targets `deck(42)` → `wiped_refs` counted AND the creates planned
   (wipe + fan-out in one plan).
4. `upload_skips_bound_and_tombstoned_descendants` — a stack/task/label
   already ref'd to the bind target, plus tombstoned rows → no ops for
   them; live unbound siblings still enqueue.
5. `bind_board_without_upload_leaves_the_outbox_untouched` — **this
   renames the existing pin** `bind_board_sets_the_remote_binding_without_an_outbox_op`
   (command.rs:8683): same fixture (empty board), now spelled
   `upload_local: false`, assertion unchanged (`actions.len() == 1`).
   Not a weakening: the assertion is identical; the name now states the
   flag it pins. Additional body: a populated+queued variant (fixture of
   test 2) with `upload_local: false` → only the board upsert (the
   select path's exact today-behaviour).
6. `archived_gate_update_board_only_when_archived` — two boards, one
   archived one not; only the archived one plans `UpdateBoard`.
7. `flush_gate_only_when_document_content_exists` — a bare board (no
   stacks/tasks/labels/habits) with `upload_local: true` plans NO ops
   at all (`actions.len() == 1`); a board with only a habit row plans
   exactly the flush.
8. Property (the existing `proptest!` module, command.rs:6348 precedent):
   `bind_upload_property_one_create_per_live_unbound_descendant` —
   arbitrary populated unbound states: after an upload-bind, the planned
   outbox holds exactly one create-class op per live unbound descendant,
   none for tombstoned or already-bound entities, and no duplicate of
   any pre-queued create.

**State-engine snapshot — `crates/taskboard-state/tests/snapshots.rs`:**

9. New scenario `s_bind_upload_snapshots_the_populated_outbox` — seed a
   populated unbound board (rows, no ops) via the harness
   (`s.run(...)`, snapshots.rs:785-800 shape), execute
   `BindBoard { upload_local: true }`, snapshot the persisted state.
   RED: the generated snap shows the stranded outbox (no ops); after
   commit 2 the reviewed snap pins the populated outbox + journal entry
   with `upload_local: true`. New snap pair follows the `s*_persisted_state.snap`
   naming; reviewed with `cargo insta`, never hand-edited.

**E2E — `crates/taskboard-app/tests/cli/cli_attach.rs` (wiremock):**

10. `v22_publish_uploads_a_populated_local_board` — next V number after
    `v21_a_sweep_failure_never_fails_the_publish` (cli_attach.rs:534).
    A new seeder variant beside `seed_local_board` (cli_attach.rs:74-129)
    seeds board + stack + label + task rows with **no** `EnqueueOp`
    actions (the restore posture; the existing seeder's shape minus
    line 119-123). Mounts: board POST (existing), stack POST, label
    POST, cards POST. Publish → the mounts must all have fired
    (`server.received_requests()` / mock hits asserted structurally, no
    text assertions), receipt returns, a fresh `boards list` sees the
    local stack pushed onto the fresh board. Routing pin for the CLI
    verb; the GUI `publish_board` routes through the same
    `publish_on` function object (`crates/taskboard-app/src/ui_requests.rs:2066`)
    so no separate GUI pin is added (higher layers test routing only,
    AGENTS §5).

**Routing pins for the other two callers** — covered by not breaking
them: v15 (`cli_attach.rs:136`) and the files convergence tests
(`crates/taskboard-app/tests/services/files_sync_convergence.rs:561,787,881`)
continue to pass with `upload_local: false` — that IS the pin that
select/files behaviour is unchanged. No new test files.

## 6. Mechanical inventory (verified counts)

`grep -rn 'BindBoard {$' crates/ --include='*.rs'` → **49 hits = 47
construction literals + 1 destructuring pattern (the planner arm itself,
command.rs:2592, which must bind the new field and use it) + 1 variant
definition** (messages.rs:222), across:

| File | Sites | Change |
|---|---|---|
| `crates/taskboard-domain/src/command.rs` | 14 test constructions + the planner arm pattern (:2592) | tests `upload_local: false` (the new tests use true); the arm destructures `upload_local` and branches on it |
| `crates/taskboard-domain/src/undo/tests.rs` | 1 (:2966) | `false` |
| `crates/taskboard-domain/src/test_support/messages.rs` | 1 (:164, proptest generator) | `false` + a comment: the generator's state space never depended on bind-side enqueues; the true-path's property coverage is test 8 |
| `crates/taskboard-domain/src/messages.rs` | the definition | field + doc + `#[serde(default)]` |
| `crates/taskboard-app/src/commands/boards.rs` | 4 (:819 publish_on, :933, :1127 files_bind_on, :1332 select_on) | `:819` → `true` in commit 3; `:933/:1127/:1332` → `false` |
| `crates/taskboard-app/src/board_move_ceremony.rs` | 2 (:503, :525) | `false` (move binds to existing moved content) |
| `crates/taskboard-app/src/ui_requests.rs` | 6 (:1910, :3160, :3231, :3240, :3320, :3344) | `false` |
| `crates/taskboard-app/tests/services/files_sync_convergence.rs` | 3 | `false` |
| `crates/taskboard-app/tests/services/ui_settings.rs` | 7 | `false` |
| `crates/taskboard-state/tests/snapshots.rs` | 5 | `false` (the new scenario's bind uses `true`) |
| `crates/taskboard-state/tests/suite/engine.rs` | 3 | `false` |
| `crates/taskboard-sync-nextcloud/tests/common/sync_pair.rs` | 1 (:119) | `false` |

Match-arm patterns (`undo.rs:745/1001/2091`, `journal.rs:727` and every
`BindBoard { .. }` / `BindBoard { board, .. }` pattern) need no edit.

**Goldens that move, with cause (AGENTS §5):** exactly four snapshot
files gain one `upload_local: false` line per `BindBoard` journal entry
— `s7_persisted_state.snap` (:257), `s10_persisted_state.snap` (:162),
`s_deck_full_sync_golden_persisted_state.snap` (:264),
`s_files_board_sync_golden_persisted_state.snap` (:206) — cause: the
new serde-serialized field on the journaled command (D1/D6); verified
`grep -c BindBoard crates/taskboard-state/tests/snapshots/*.snap` → 4
files. The published-tail snaps contain no BindBoard entries (the grep
returned no other files). Commit 1 re-baselines all four; the golden
re-baseline rides the SAME commit as the field it witnesses. No UI
goldens (no `taskboard-ui-slint` surface or golden change).

## 7. Accept-list inventory (read-only; the dispatcher carries shifts)

`grep -n 'taskboard-domain/src/command.rs\|taskboard-domain/src/undo.rs\|taskboard-domain/src/messages.rs\|taskboard-app/src/commands/boards.rs\|taskboard-app/src/ui_requests.rs\|taskboard-domain/src/test_support\|board_move_ceremony\|taskboard-state/src\|taskboard-app/src' scripts/mutation-accepted.txt`:

- **`crates/taskboard-domain/src/command.rs` — 3 rows SHIFT (numbers
  only)**: lines 169 (`:2561:17` `||`→`&&` in plan_command), 170
  (`:2575:17`), 171 (`:4045:23` `<`→`<=`). All three sit in
  `plan_command` ABOVE/BESIDE the `BindBoard` arm (:2592-2694) this
  chunk edits; insertions inside the arm shift every later coordinate
  (4045 at minimum; 2561/2575 sit just above the arm — the fan-out
  helper insertion point decides; treat all three as shifting).
  Content matched; no row is invalidated — none pins the `BindBoard`
  arm itself.
- **`crates/taskboard-domain/src/undo.rs` — 9 rows (file lines
  198-206 of the accept list), NONE shift**: the chunk does not edit
  `undo.rs` (the OD-1 retain at undo.rs:1591-1616 is untouched; note
  rows 200/201 pin that retain's arms — intact).
- Rows 116-118 (`plan_day_rolls:1433`) and 277-278
  (`task_reorder_plan:1086`) are outside the edit region — no shift.
- No rows exist for `messages.rs`, `boards.rs`, `ui_requests.rs`,
  `board_move_ceremony.rs`, `taskboard-state/src`, or `test_support/`
  (the grep returned only the rows above). **No pinned row sits on a
  function this chunk rewrites.** Agents never edit the accept list;
  the dispatcher owns the three shifted coordinates.

## 8. Risk register

- **Duplicate create on the Deck** (the fan-out double-enqueues, or the
  dedup predicate misses an op spelling): mitigated by the property
  test 8 and the same-binding `NoOp`; residual push-side re-POST risk
  is the pre-existing no-idempotency-key law reconciled pull-side (D4).
- **Lost local edit made during publish**: a command between the state
  read (boards.rs:776) and the bind plans against its own outbox entry —
  verbs enqueue regardless of binding, so the edit's op exists before or
  after the fan-out and drains normally; the fan-out dedups per entity,
  so the edit's create is never duplicated and its later update rides
  the create group (subsumed, execute.rs:571-576).
- **Burst** (restored 500-task board): no limiter today, none added;
  watch-instrumented (D3); a future push-rate limiter is a separate
  `backlog:` idea, not filed here (the burst shape is pre-existing for
  fresh populated boards — filing it would duplicate an existing
  concern, not new information).
- **Publish settle timeout on a huge board**: `wait_for_adoption`
  (boards.rs:1402-1438) waits for the FIRST cycle to settle (phase
  Idle + binding); a 500-call cycle can exceed the 60s default and the
  receipt reports the timeout class while the upload continues and
  retries — pre-existing semantics for big drains, unchanged.
- **Archived-stack field gap** (D5): pre-existing, not introduced here;
  if the operator wants stack-archived sync, that is a new wire payload
  → out of #1770's scope by the issue's own constraint.
- **A staged recipe that never reaches its state** (the failure mode
  that cost an implementer an hour in past plans): the e2e seeder
  variant in test 10 must go through the SAME storage-actor apply path
  as `seed_local_board` (cli_attach.rs:75-127) — rows written via
  `PersistenceAction` on a spawned storage actor against the tempdir
  db — never a hand-rolled SQL insert.

## 9. Measurement protocol (what stage 2 pastes verbatim into commit bodies)

1. **RED 1** (commit 2 body): `scripts/memory-gate.sh cargo nextest run
   -p taskboard-domain --lib` filtered to the new planner tests —
   `cargo nextest run -p taskboard-domain --lib -E 'test(publish_upload_enqueues_unbound_descendants_in_dependency_order) | test(upload_skips_descendants_with_queued_create_ops) | test(upload_plans_create_for_wiped_stale_ref_descendants)'`
   — run on commit 1's tree; the failures (zero enqueued ops) pasted.
2. **GREEN 1** (same body): the same command after the fan-out lands —
   all pass.
3. **Snapshot RED→GREEN** (commit 2 body): the new scenario's first
   `cargo insta` run output (the stranded-outbox snap) and the reviewed
   accept of the populated snap.
4. **RED 2 / GREEN 2** (commit 3 body): `v22_publish_uploads_a_populated_local_board`
   run on commit 2's tree (publish_on still `false`) — the mount-hit
   assertion failure pasted — then green after the flip.
5. **Gate summaries** (final commit body): the full §10 block's result
   lines (fmt/clippy/nextest/doc-tests/deny) via
   `scripts/run-quality-gates.sh`.

## 10. Gates (exact spellings, AGENTS §10; every cargo call wrapped)

```
scripts/memory-gate.sh cargo fmt --all -- --check        # via run-quality-gates.sh, not standalone — see below
scripts/run-quality-gates.sh                              # the full AGENTS §10 block, flock-wrapped
```

Stage 2/3 run the pre-commit hooks (automatic) plus
`scripts/run-quality-gates.sh cargo nextest run --workspace`
(backgrounded, per the long-command discipline); the dispatcher owns
any wider suite and CI. Targeted runs go through
`scripts/memory-gate.sh` with the nextest filter spelling: binary
selectors separate (`-p taskboard-domain --lib`), test-name filters
together in ONE `-E 'test(a) | test(b)'`. Never `--no-verify`; never
`cargo mutants`; never edit `scripts/mutation-accepted.txt`; no
coverage trio locally (CI's Code Coverage job is the oracle).

## 11. UX / merge class

**No user-visible surface change**: no new verb, badge, view, setting,
receipt field, CLI output, or GUI element — `boards publish`, GUI
`publish_board`, `boards select`, and the files publish all keep their
surfaces byte-identical; the change is engine/sync behaviour (what the
outbox holds after a publish bind). Per AGENTS §7's exemption
("pure engine/storage/sync internals exempt") no UX journey plan update
is required; the r6 publish journey
(`.artifacts/plans/2026-11-12-ui-r6-publish-board-plan.md`) pins the
ceremony surface (guard → create → bind → nudge → settle), which is
unchanged, and its receipts/UX steps name no board-content expectation.
The documented contract this implements is already accepted operator
ruling (OD-1 wave-1: "rebinds and pushes with the existing verbs";
#1618 body constraint: "the push must be idempotent"). **Merge class:
merges on green** (engine/sync behaviour, no confirmation/progress/
setting added). `scripts/ux-coverage.sh` does not apply (no journey plan
in origin).

## 12. Needs a ruling

**No.** The choice between always-on, flag, and separate command is
settled by evidence (D1): the documented contract ("rebind and push with
the existing verbs") gives the answer for publish; DF-2's caller-owned
intent rule (boards.rs:1310-1312) gives it for select/files; the crash
window rules out the separate command. No user-visible decision remains.

## 13. Stage prompts (paste-ready)

**Prompt 2.1 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for the #1770 chunk ("BindBoard
publish upload", branch fix/bind-board-populate-2026-12-21) of the
taskboard repo.

THE CWD TRAP: your worktree is
/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-bind-board-populate-2026-12-21
(branch fix/bind-board-populate-2026-12-21). The shell tool resets its
working directory between commands: EVERY command must start with
`cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-bind-board-populate-2026-12-21 && `
and every file path is absolute under that worktree. Never touch the
main checkout /home/viktoria/src/taskboard, another worktree, or main.

Read first: AGENTS.md (whole file; §2 crate boundaries, §5 testing
directives, §10 gates), the stage-1 plan at
.artifacts/plans/2026-12-21-bind-board-populate-plan.md (binding:
decisions D1-D6, test catalogue §5, commit order §4, mechanical
inventory §6), and docs/agent_dispatch.org. Then implement exactly per
the plan:

1. Commit 1 `feat(domain): BindBoard grows upload_local` — the messages.rs
   field with #[serde(default)] and its doc comment; `upload_local: false`
   at every construction site in the §6 inventory (publish_on included,
   for now); re-baseline the four .snap files in the same commit with
   `cargo insta` (review: each diff is exactly the new line on a
   BindBoard journal entry; never hand-edit a .snap).
2. Commit 2 `fix(domain): publish upload enqueues the unbound
   descendants (#1770)` — write the §5 planner tests (1-8) FIRST, run
   them RED on commit 1's tree through the memory gate, capture the
   output, then implement the D2 fan-out in the BindBoard arm and land
   tests + implementation in ONE commit with the RED and GREEN outputs
   pasted verbatim in the body. The snapshot scenario (test 9) rides
   this commit: generate with cargo insta, review the stranded→populated
   diff, accept.
3. Commit 3 `fix(app): publish_on uploads local content (#1770)` — flip
   boards.rs publish_on's site to `upload_local: true`; add the e2e
   test 10 (v22) with its seeder variant through the storage-actor apply
   path; capture its RED (run against commit 2's tree first) and GREEN.

Hard rules, restated: TDD, every commit standalone and green (rebase-
merge hygiene; the golden/snap re-baseline rides the SAME commit as the
change it witnesses). No sleeps in tests; assert typed outcomes or
structural facts, never text; one behaviour one test lowest layer.
SPDX headers on any new .rs file; crates other than taskboard-ui-slint
forbid unsafe. NO doctor (the dispatcher owns resource checks for this
chunk — do not run scripts/worktree-doctor.sh, do not recreate the
worktree). NO push, NO PR, NO merge. Never `--no-verify`. Never run
`cargo mutants` and never edit scripts/mutation-accepted.txt (three
command.rs rows will shift coordinates — report the new numbers, do not
touch the file). Snapshot any throwaway edit state before discarding it
— nothing scratch lands.

Long-command discipline (binding): a subagent is killed after ~600s
without observable activity, so every cargo run routes through
scripts/memory-gate.sh (it exports the branch-keyed CARGO_TARGET_DIR
automatically — never set CARGO_TARGET_DIR yourself, never cargo
clean), and anything expected to exceed ~5 minutes runs backgrounded
with short interleaved polls and useful work between polls. The full
workspace suite runs ONLY as `scripts/run-quality-gates.sh cargo
nextest run --workspace` (flock-safe, backgrounded, commit all landed
work first); targeted runs are
`scripts/memory-gate.sh cargo nextest run -p taskboard-domain --lib -E 'test(a) | test(b)'`
(binary selectors separate, test-name filters together in ONE -E).
If the gate lock is contended and no useful work remains, commit all
landed work, report "gate deferred: lock held by <holder>", and end
the stage. The coverage trio never runs locally — CI's Code Coverage
job is the oracle.

Finish with the gates green: pre-commit hooks on every commit plus
scripts/run-quality-gates.sh (the full AGENTS §10 block) green, then
report per-gate results, the pasted RED/GREEN evidence locations, any
deviation from the plan and why, and the three shifted accept-list
coordinates. Backlog issues: open/comment on `backlog:` GitHub issues
autonomously for any out-of-scope finding (AGENTS §7 standing
authorization) — "no push" never means "no issues"; list the numbers.
```

**Prompt 3.1 (review):**

```text
You are the stage-3 REVIEW agent for the #1770 chunk ("BindBoard publish
upload", branch fix/bind-board-populate-2026-12-21) of the taskboard
repo.

THE CWD TRAP: your worktree is
/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-bind-board-populate-2026-12-21.
The shell tool resets its working directory between commands: EVERY
command must start with
`cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-bind-board-populate-2026-12-21 && `
and every file path is absolute under that worktree. Never touch the
main checkout /home/viktoria/src/taskboard, another worktree, or main.

1. BEGIN by rebasing onto main: `git fetch origin --prune`, rebase the
   branch onto origin/main (AGENTS §8 rebase dance: drop already-merged
   duplicates; resolve only real conflicts), push --force-with-lease if
   history moved (never plain --force).
2. Read AGENTS.md, the stage-1 plan
   .artifacts/plans/2026-12-21-bind-board-populate-plan.md (its
   decisions D1-D6 and test catalogue §5 are the acceptance criteria),
   and docs/agent_dispatch.org; then review the full branch diff versus
   the post-rebase base.
3. Functional focus — the invariants that could silently break: (a) the
   select path (upload_local: false) plans byte-identically to main —
   any op planned where main planned none on a false-bind is a finding;
   (b) the fan-out dedup can NEVER double-enqueue a create-class op for
   one entity (property test present and meaningful, not vacuous);
   (c) tombstoned and already-bound descendants are never enqueued;
   (d) the flush gate keeps a bare board at actions.len() == 1;
   (e) #[serde(default)] is on the new field (old persisted journals
   must parse — a round-trip assertion or the snapshot pair proves it);
   (f) the four re-baselined .snaps differ from main ONLY by the
   upload_local lines, and the new scenario's snap pins the populated
   outbox; (g) files_bind_on and select_on and the move ceremony pass
   false; (h) no test was weakened — the renamed pin at
   bind_board_without_upload_leaves_the_outbox_untouched keeps the
   identical assertion; (i) no text assertions, no sleeps, no wall
   clock in the new tests.
4. Code-quality mandate: beyond functional review, evaluate (a) code
   quality: naming, comment discipline (comments state constraints, not
   narration), idiomatic use of the approved stack, no dead code or
   speculative generality, test quality per AGENTS §5; (b) the Single
   Responsibility Principle: the crate-role boundaries of AGENTS §2 are
   the SRP line — a boundary violation is an SRP violation (the fan-out
   lives in the domain planner; the app layer only picks the flag
   value); (c) a single level of abstraction per function body: a
   function either orchestrates named operations or works in primitive
   data, never mixes. Findings are fixed on the branch like any other
   finding.
5. Re-run the gates yourself: pre-commit hooks on every commit you
   touch, plus scripts/run-quality-gates.sh cargo nextest run
   --workspace (backgrounded per the discipline below); any failure is
   a finding. cargo fmt/clippy/nextest/doc-tests/deny via the wrapper,
   never bare. NO doctor. NO coverage trio (CI is the oracle). Never
   `cargo mutants`; never edit scripts/mutation-accepted.txt; never
   `--no-verify`.
6. Long-command discipline (binding): every cargo run routes through
   scripts/memory-gate.sh or scripts/run-quality-gates.sh; anything
   over ~5 minutes runs backgrounded with short polls and useful work
   between; commit all landed work BEFORE any wait; if the gate lock is
   held and no useful work remains, report "gate deferred: lock held by
   <holder>" and stop there (the dispatcher runs the gate).
7. Fix every issue directly on the branch (amend/reword — no
   duplicate-subject fixups, every commit standalone).
8. Ship — your scope ends at PR-open: push the branch, open the PR to
   main with gh (title: `fix(sync): publish_on populates the outbox for unbound descendants (#1770)`,
   body: root cause one-paragraph from the plan §1, the RED/GREEN
   evidence, `Closes #1770`), and report the URL. Do NOT watch CI, do
   NOT merge (main is protected; the user merges on GitHub), do NOT run
   the teardown (the dispatcher owns the watch, the merge-state check,
   and the worktree removal).
9. Backlog issues: open/comment on `backlog:` GitHub issues autonomously
   for any out-of-scope finding (AGENTS §7 standing authorization);
   list the numbers.

Report: verdict, findings (functional + mandate), what you fixed, PR
URL, and the rebase/push state.
```

## 14. PR title & merge class

- **PR title**: `fix(sync): publish_on populates the outbox for unbound descendants (#1770)`
- **Merge class**: on green — engine/sync behaviour, no UI surface, no
  confirmation/progress/setting, no golden beyond the four journaled
  `upload_local: false` lines (§6).
- **Closes**: #1770. Related, NOT closed: #1618 (the level-a+ automatic
  recreate keeps its own design round; this chunk delivers the manual
  half the Q69a ruling scheduled).
