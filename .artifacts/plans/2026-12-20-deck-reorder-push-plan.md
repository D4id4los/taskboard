# Deck Same-Stack Reorder Push — Implementation Plan (#1787)

- **Date:** 2026-12-20
- **Branch:** `fix/sync-deck-reorder-push`
- **Worktree:**
  `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-sync-deck-reorder-push`
- **Issues:** `#1787` (closes it at merge)
- **Ruling:** none required — the fix shape is settled by the issue's own
  proposed direction (a) plus the dispatch's hard constraints and M2a's
  recorded preservation ruling (the operator comment on #1787,
  2026-12-03). The one genuine fork (whether a CROSS-stack aim's
  renumbered target-neighbours should also enqueue move ops) is decided
  NO by the dispatch's "cross-stack behaviour unchanged" constraint and
  M2a's byte-identical preservation; the residual is recorded in §10.
- **UX Journey Plan:** exempt — pure sync internals with no surface
  delta (`docs/ux_planning.org` §1: "Pure engine/storage/sync internals
  with no surface delta are exempt"). No verb, badge, view, or setting
  changes; the reorder verbs and their minted commands are untouched.
- **Worktree HEAD at planning:** `a33b4aaa4` = `origin/main` tip.

---

## 1. Scope & Ruling

Exactly the #1787 defect: a same-stack task reorder on a Deck-bound
board plans only changed-row `UpsertTask` actions plus the board flush —
it enqueues no `LocalOp::MoveTask`, so no wire call is ever made and
other devices never see the new order (the next pull merges the server's
stale orders against the local rows' fresher `clocks.position`, so the
divergence persists silently). Files-bound boards are unaffected (the
flush rides the board-document lane whose upload carries the renumbered
rows); the cross-stack `MoveTask` command pushes correctly (pinned by
`it_docker.rs` D2).

The fix: same-stack reorder aims enqueue `LocalOp::MoveTask(id)` per
CHANGED row, so the reorder rides the existing Deck move primitive
(`MaterializedOp::MoveTask { to: (stack, order) }` → `reorder_card`).
The domain command planner is the ONLY layer that changes.

## 2. The fix shape — DECIDED: gated per-changed-row enqueue in the two domain planners

**Law:** in `move_tasks_to_gap_plan`, when every absorbed member is
already on the target stack (a pure same-stack aim), enqueue
`LocalOp::MoveTask(id)` per changed row in dense post order; otherwise
today's stack-changer-only loop runs VERBATIM (byte-identical op
stream). In `task_reorder_plan` (the `TaskMoveUp`/`TaskMoveDown`
planner — single-stack by construction), enqueue per changed row
unconditionally. The board flush rides unchanged in both.

Why this shape (the dispatch's "decide in the plan and say why"):

1. **Every changed row must push, not just the mover.** After the push
   cycle the server sequence must equal the local dense `0..n` sequence.
   The reorder push carries `echo: None` (ADR 0004: "a `reorder` push
   returns no usable echo — the op completes and the next pull
   reconciles"), so the next pull diffs against a stale baseline, finds
   `changed.position == true`, and the remote WINS
   (`merge.rs:555-569`). If only the mover pushed and Deck's own
   renumbering disagreed with our dense sequence anywhere, the pull
   would adopt the divergent server orders over the local ones and
   visibly reshuffle the board. Pushing every changed row to its exact
   dense index makes the pull's adoption a semantic no-op and fixes the
   order for other devices regardless of Deck's intermediate renumber
   semantics: each changed row's move is placed at its final dense
   index (the executor skips any card already there — see 4).
2. **Cross-stack and mixed aims stay byte-identical.** M2a's operator
   ruling preserved the stack-changer-only stream deliberately, and the
   dispatch lists "cross-stack behaviour unchanged" as a hard
   constraint. Cross-stack convergence needs no fix: Deck renumbers the
   target/source stacks server-side and the next pull adopts the
   renumbered sibling orders through the same `merge.rs:555-569` law.
   The gate (`all members same-stack`) is computed from apply-time
   member stacks vs the target — a cheap read of data the planner
   already holds.
3. **The downstream pipeline needs zero changes.** `plan_pushes` already
   buckets `LocalOp::MoveTask` into task groups (`push.rs:452-455`),
   materialises `MaterializedOp::MoveTask { to: (row.stack, row.order) }`
   from the current row (`push.rs:833-849`), coalesces multiple move ops
   of one task into a single move to the latest position, and the
   executor's `move_task` arm is tier-2 verified with an idempotence
   skip (`execute.rs:987-998`). Enqueueing is the entire missing half.
4. **Idempotence:** a retry/duplicate `MoveTask` to the same gap is
   already safe twice over — the planner coalesces per task to the
   current row, and the executor skips the wire call when the fetched
   `(stack, order)` already equals the destination (`execute.rs:987-998`).
   A transport abort reports nothing for unexecuted groups; the ops stay
   queued and re-materialise from the current row next cycle.

## 3. Verified premises — re-located on this worktree's HEAD

| Claim | Anchor (verified this session) |
|---|---|
| `task_reorder_plan`: changed-row `UpsertTask` + flush, NO op | `crates/taskboard-domain/src/command.rs:1058-1119` (changed filter `:1103`, flush `:1112-1114`) |
| `TaskMoveUp`/`TaskMoveDown` route into `task_reorder_plan` | `command.rs:1883-1901` |
| `TaskReorder` (legacy alias) delegates to `move_tasks_to_gap_plan` | `command.rs:1916-1934` |
| `MoveTasksToGap` arm delegates verbatim | `command.rs:1939-1941` |
| `move_tasks_to_gap_plan`: identity no-op before any planning | `command.rs:1199-1201` |
| Changed filter `order != order \|\| stack != target.id`; stack-changer-only enqueue loop; unconditional flush | `command.rs:1210`, `:1221-1227`, `:1228` |
| The wiring doc names #1787 as deliberate debt | `command.rs:1136-1141`, `:1221-1222` |
| `LocalOp::MoveTask(TaskId)` definition | `crates/taskboard-domain/src/outbox.rs:29` |
| Planner buckets MoveTask → task groups; materialises from CURRENT row; UpdateTask/MoveTask split; per-task coalescing | `crates/taskboard-domain/src/push.rs:452-455`, `:833-849`, `:808-832` |
| Executor dispatch + move arm: fetch-before-write, idempotence skip, `reorder_card`, `echo: None` | `crates/taskboard-sync-nextcloud/src/push_exec/execute.rs:87`, `:969-1030` (skip `:987-998`, wire `:1001-1015`, echo `:1017-1020`) |
| Wire contract: PUT `boards/{b}/stacks/{s}/cards/{c}/reorder`, body `{order, stackId}`; response undecodable by design | `crates/taskboard-sync-nextcloud/src/client.rs:1342-1393` |
| Deck actor scopes ops per board via `owning_board`; document groups defer post-pull | `crates/taskboard-sync-nextcloud/src/actor.rs:577-585`, `:630`, `:638-646` |
| Files drain plans the same groups; Task groups mark rows dirty; the flush's subtree law dirties EVERY live row | `crates/taskboard-sync-files-nextcloud/src/board_cycle.rs:1049-1078`, `:1103-1107`, `:1126-1169` |
| Pull duel: position is one composite field, remote wins on `authored_remote_wins` + stale-baseline diff | `crates/taskboard-domain/src/merge.rs:555-569`; `docs/adr/0004-sync-conflict-policy.org:91-94` |
| Unbound entity move rejects `LocalData` at the executor (`card_of → None`) | `execute.rs:977-979` + `push_exec/outcomes.rs:88-95`; today's `MoveTask` arm already enqueues unconditionally (`command.rs:1866`) — the fix's unbound posture matches today's cross-stack one |
| The defect pin (same-stack leg asserts "never enqueues a task op") | `command.rs:6969-7043` (same-stack leg `:7019-7031`) |
| Downstream pins that must stay green untouched | `push.rs:1181` (`move_only_group_materializes_a_move`), `push.rs:1212` (`edits_and_moves_split_into_update_then_move_groups`), `push_exec/tests.rs:1514` (`move_same_stack_different_order_sends_the_reorder`), `:1580` (`move_sends_reorder_only_when_the_position_differs`), `crates/taskboard-sync-nextcloud/tests/it_docker.rs:206-306` (D2, cross-stack, membership assert) |
| Snapshot suite: the ONLY scenario touching a reorder mint is s1, whose aim is CROSS-stack (already enqueues today) | `crates/taskboard-state/tests/snapshots.rs:376-380`; `snap()` dumps persisted state incl. outbox (`:148-186`) — no same-stack reorder scenario exists, so no snapshot drift |
| CLI same-stack leg (`tasks move --before/--after`) inherits the fix via `TaskReorder` delegation | `crates/taskboard-app/src/commands/tasks.rs:548-557` |
| UI journeys assert the MINTED command against a fake engine — plan-side changes invisible there | `crates/taskboard-ui-slint/tests/journeys/*` (`assert_commands`), `tests/support/fake_engine.rs` |
| Mutation pins: `command.rs:1082:27/49` sit ABOVE every planned edit (no shift); `:1399:37/76`, `:2523:17`, `:2537:17`, `:3998:23` shift by the inserted lines | `scripts/mutation-accepted.txt` (coordinates listed) |
| UX exemption wording | `docs/ux_planning.org:36-38` |

## 4. Tasks — commits in order

1. **`docs(plan)`** — this file, before any code (committed by the
   planner).
2. **`fix(domain): same-stack reorders enqueue a Deck move op per changed row (#1787)`**
   — ONE atomic commit in `crates/taskboard-domain/src/command.rs` only:
   - `move_tasks_to_gap_plan`: after the member absorption, compute
     `let same_stack_aim = members.iter().all(|id| app.tasks.get(id).is_some_and(|t| t.stack == target.id));`.
     Collect the changed-row ids (the same predicate as the upsert
     filter at `:1210`) in post order while building `actions`; then:
     `if same_stack_aim { for id in &changed_ids { actions.push(enqueue(LocalOp::MoveTask(*id), ids, now)); } } else { `today's stack-changer loop `:1221-1227` verbatim` }`,
     before the unchanged `board_flush` push (`:1228`).
   - `task_reorder_plan`: collect the changed-row ids (the upsert filter
     at `:1103`) in post order and enqueue `LocalOp::MoveTask(id)` per
     changed row before the flush — the planner is single-stack by
     construction, no gate needed.
   - Doc comments rewritten to the new law: the wiring paragraph
     `:1136-1141` and the inline `:1221-1222` (drop the "asymmetry,
     #1787" debt sentence — the issue is being fixed), and
     `task_reorder_plan`'s doc `:1047-1057` gains the enqueue sentence.
   - TDD red/green: the two NEW tests (§5) run BEHAVIORALLY RED against
     the unmodified planners (`scripts/memory-gate.sh cargo nextest run
     -p taskboard-domain move_tasks_to_gap task_move_up` → 2 failed),
     then the enqueue law turns them green (same command, 0 failed).
     The red is demonstrated uncommitted; the commit carries the green
     final state only.
   - No `.slint`, no goldens, no new dependency, no `push.rs`, no
     executor, no Files-lane file, no snapshot acceptance.

No other commits: no `docs/` file records the old asymmetry (grep
verified), the census is UI-only, ADR 0004 is unchanged by this fix.

## 5. Named tests (exact)

| Test | Home | Status |
|---|---|---|
| `move_tasks_to_gap_enqueues_a_move_op_per_changed_row_on_a_same_stack_aim` | `command.rs` tests module (engine-planner layer — the lowest layer that can observe the enqueue) | NEW — REPLACES `move_tasks_to_gap_enqueues_move_ops_for_stack_changers_only` (DELETED: its name states the superseded law; its cross-stack leg's assertions move verbatim into the new test as the byte-identical pin) |
| `task_move_up_enqueues_a_move_op_per_changed_row` | same module, through `StateCommand::TaskMoveUp` (the only path into `task_reorder_plan`) | NEW |
| `move_tasks_to_gap_in_place_aims_no_op`, `move_tasks_to_gap_cross_stack_interior_gap_lands_at_the_gap`, `task_reorder_renumbers_dense_and_sparse_alike_with_only_changed_upserts`, the `task_reorder_*` landing pins, the proptest pair | same module | PRESERVED GREEN (landing/upsert assertions unaffected by an enqueue-only diff) |

The new tests' exact fixture math (spelled so stage 2 need not re-derive):

- **T1 same-stack leg:** `move_gap_app(5, 0)` → `a0..a4` orders `0..4`;
  `MoveTasksToGap { tasks: [a0], stack: base, gap: 3 }` → post
  `[a1, a2, a3, a0, a4]`. Typed assertions: exactly 4 `EnqueueOp` whose
  op is `LocalOp::MoveTask`, ids in post order `[a1, a2, a3, a0]`; `a4`
  (order unchanged) appears in NEITHER the op set nor the upsert set;
  one `FlushBoardAppData` rides. RED reason before the fix: today 0
  same-stack move ops are enqueued (`command.rs:1221-1227` filters them
  out).
- **T1 cross-stack leg (preserved verbatim):** `move_gap_app(2, 1)`,
  members `[a0, a1]` → `stack_b` gap 0 → exactly 2 `MoveTask` ops (the
  stack-changers; `b0`'s displacement enqueues nothing), flush rides.
  This is the byte-identical law pinned.
- **T2:** 3-row stack `[a0, a1, a2]`, `TaskMoveUp` on `a2` → target gap
  1 → post `[a0, a2, a1]`; exactly 2 `MoveTask` ops `[a2, a1]` + flush.
  RED reason: today 0.

No new push.rs / wiremock / it_docker test: the materialisation, the
same-stack wire call, the skip-on-match, and the live-server reorder are
each already pinned at the layers listed in §3 — adding one would
duplicate a behaviour through two layers (AGENTS §5, one behaviour /
one test / lowest layer). The higher layers test routing only, and the
routing is unchanged.

Typed outcomes only: assertions match on `PersistenceAction::EnqueueOp`
+ `LocalOp::MoveTask(id)` variants and exact id sequences — never op
counts of other kinds, never message/status/log text.

## 6. Goldens

None — no UI surface changes (no `.slint` file, no presentation code).
`tests/goldens/` holds UI surfaces only; no PNG, manifest, or
`.geometry.toml` change.

## 7. Mutation pins

NOT edited by stage 2/3 (the dispatcher or a dedicated mutation chunk
renumbers, the 2026-12-16 ruling's lane discipline). Analysis:
`scripts/mutation-accepted.txt` pins 7 `command.rs` coordinates —
`:1082:27/:1082:49` sit ABOVE every planned edit (edits start at
`:1098`) → no shift; `:1399:37/:1399:76`, `:2523:17`, `:2537:17`,
`:3998:23` shift down by the ~14 inserted production lines (test-module
edits are below all pinned coordinates — no further shift). The lane
never runs in stage 2/3; the checker is content-matched at the next
dedicated mutation chunk per the corpus's own "numbers only" shift
convention.

## 8. Interplay notes (each verified, no change needed)

- **Pull:** after the push cycle the server sequence equals the local
  dense sequence (§2.1), so the next pull's remote-wins position
  adoption (`merge.rs:555-569`) is a semantic no-op locally and delivers
  the new order to other devices. No pull-side code change.
- **Files-bound boards byte-unaffected:** the reorder's flush trigger is
  unconditional (`command.rs:1112-1114`, `:1228`); on a Files board the
  flush group's subtree law already dirties every live row
  (`board_cycle.rs:1126-1169`), so the extra `MoveTask` ops only add
  dirty marks for rows already riding the chunk — the uploaded document
  bytes are identical. `routes_to_files` never consults `MoveTask` ops
  (`push.rs:482-510` — only the document-lane ops route by ownership).
- **Unbound / local-only boards:** ops enqueue exactly like today's
  cross-stack `MoveTask` ops on unbound boards (`command.rs:1866`
  enqueues unconditionally); with no connector session nothing is sent,
  and a bound-later push of an unbound card rejects `LocalData`
  (`execute.rs:977-979`) — today's posture, no new failure mode.
- **Undo:** inverse classes and restore minting are untouched
  (`undo.rs:2010`, `:3595-3613`); the board-delete undo's op filter
  cancels the new ops with every other op of the board
  (`undo.rs:1591-1616`). The undo suite must stay green.
- **CLI:** the `tasks move --before/--after` same-stack leg inherits the
  fix through `TaskReorder`'s delegation — no app-crate change.

## 9. Gates

Every cargo invocation via `scripts/memory-gate.sh`; the FULL suite only
as `scripts/run-quality-gates.sh cargo nextest run --workspace` (warm
~4–6 min, background + poll); before each commit
`scripts/memory-gate.sh cargo fmt --all` (never `--no-verify`). Handoff
block: `cargo fmt --all -- --check`, clippy `-D warnings`, full nextest,
`cargo test --doc --workspace`, `cargo deny check`. No coverage trio
locally (CI's Code Coverage job is the oracle); no `cargo mutants` run
(a `--list` listing stays allowed; none needed here). `CARGO_TARGET_DIR`
is pre-warmed at `/var/tmp/taskboard-target/fix-sync-deck-reorder-push`.

## 10. Explicit non-goals

- Cross-stack and mixed aims (`MoveTasksToGap` with any member from
  another stack) keep today's stack-changer-only op stream
  byte-identically — including the residual that a same-stack member
  inside a MIXED batch still does not enqueue its own move op (its
  position converges via the pull's Deck-renumber adoption). Recorded
  as a scope comment on #1787, not new work.
- No pull-side, planner (`push.rs`), executor, client, Files-lane, UI,
  golden, dependency, or snapshot change.
- No renumbering of Deck's server-side orders beyond what the pushed
  moves themselves do; no batching/coalescing optimisation of the move
  sequence.

---

## Stage-2 prompt (paste-ready)

You are the stage-2 IMPLEMENTATION agent for ONE single-issue chunk in
the taskboard repo (D4id4los/taskboard): GitHub issue #1787 "backlog:
same-stack reorders never enqueue a Deck push op — TaskReorder is
local-only on Deck-bound boards". Read
`.artifacts/templates/stage-digests/implementer.md` first and follow it,
then AGENTS.md. Your plan is
`.artifacts/plans/2026-12-20-deck-reorder-push-plan.md` on your branch —
read it FIRST; it carries every file:line premise, the exact fix shape,
the exact fixture math, and the named tests. Implement it exactly; do
not redesign.

## Where you work (the dispatcher created it — never create, move, lock or delete it)

- Worktree path:
  `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-sync-deck-reorder-push`
- Branch: `fix/sync-deck-reorder-push` (off `origin/main` @ `a33b4aaa4`;
  the plan commit is already on it)
- Branch target dir (pre-warmed):
  `CARGO_TARGET_DIR=/var/tmp/taskboard-target/fix-sync-deck-reorder-push`
  — export it explicitly on every cargo invocation.
- The main checkout `/home/viktoria/src/taskboard` is NOT yours: never
  touch it, never touch another worktree.

## DISCIPLINE

- A subagent is killed after ~600s without observable activity: no command may run silently for long. Anything expected over ~3 minutes runs with the Bash tool's `run_in_background`, polled with short checks and useful work between polls; no sleep-loop pollers. Commit all landed work BEFORE any wait.
- Every cargo invocation goes through `scripts/memory-gate.sh <command>` (full suites only through `scripts/run-quality-gates.sh cargo nextest run --workspace`); never a bare cargo command, never `--no-verify`. Set `CARGO_TARGET_DIR=/var/tmp/taskboard-target/<branch-slug>` explicitly (a slash in the branch name becomes `-`).
- Gate: the pre-commit hooks (automatic) plus `scripts/run-quality-gates.sh cargo nextest run --workspace` (flock-safe, ~4–6 min warm; background + poll). No coverage trio locally (`cargo llvm-cov …` is CI's oracle). Never run `cargo mutants` (a `--list` listing is allowed; no runs) — mutation testing is dedicated-chunk work only.
- Flock deferral (#879): when the gate lock is contended and no other useful work remains, never block — commit all landed work, report "gate deferred: lock held by <holder>", and end the stage; the dispatcher runs the gate.
- Work only inside the worktree named above, on its branch.
- Out-of-scope findings become `backlog:` GitHub issues in `D4id4los/taskboard` the moment they are found (search first: `gh issue list --repo D4id4los/taskboard --state open --search "<terms>"`; comment on the existing issue instead of duplicating). Every NEW issue gets, AT FILING TIME, the complete uniform label set (AGENTS.md §7): `backlog` + one or more category labels (`architecture`, `refactoring`, `testing`, `performance`, `ui`, `dx`, `ci`, `security`, `documentation`, `bug`, `enhancement`, `accessibility`, `storage`, `sync`, `reliability`, `observability`, `scaling`, `design`, `chore`) + exactly one of `p1`/`p2`/`p3` + exactly one of `effort:low`/`effort:medium`/`effort:high` + exactly one of `scope:existing`/`scope:new`; title prefixed `backlog:`; body a summary plus a permalink to the originating plan/report under `.artifacts/`. Use existing labels only; never act on another repository. Report the issue numbers.

## The work (plan §4 task 2 — ONE commit)

- TDD: write the two NEW tests of plan §5 first, show them RED against
  the unmodified planners (targeted nextest via the memory gate, red
  output recorded in your report), then implement the enqueue law and
  turn them green. The commit carries the green final state only.
- The fix lives ENTIRELY in `crates/taskboard-domain/src/command.rs`:
  the gated per-changed-row enqueue in `move_tasks_to_gap_plan`, the
  unconditional per-changed-row enqueue in `task_reorder_plan`, and the
  three doc-comment rewrites (plan §4). Commit message:
  `fix(domain): same-stack reorders enqueue a Deck move op per changed row (#1787)`
  with a body explaining the gated law and the byte-identical
  cross-stack preservation.

## This chunk's traps (the invariants that could silently break)

- **No diff outside `crates/taskboard-domain/src/command.rs`** (plus the
  already-committed plan doc): no `.slint` change, no golden change, no
  new dependency, no `push.rs`/`push_exec`/client change, NO Files-lane
  file (`taskboard-sync-files*`), no app-crate change. If you believe
  another file must change, STOP and report instead.
- **The identity-splice no-op must stay op-free**: the gate sits after
  the `post_ids == current_ids` check (`command.rs:1199-1201`); an
  in-place aim returns `no_op()` and enqueues NOTHING.
  `move_tasks_to_gap_in_place_aims_no_op` must stay green untouched.
- **Cross-stack byte-identical**: the `else` branch is today's
  stack-changer loop (`:1221-1227`) VERBATIM. A mixed or cross aim must
  enqueue exactly what it enqueues on `origin/main` — the new test's
  cross-stack leg pins "exactly 2 ops for 2 stack-changers" and must
  pass with unchanged counts. Do not "improve" it to per-changed-row.
- **Do not weaken any test.** The deleted pin's cross-stack assertions
  move verbatim into the renamed test. Existing landing/upsert pins
  (`move_tasks_to_gap_cross_stack_interior_gap_lands_at_the_gap`,
  `task_reorder_renumbers_dense_and_sparse_alike_with_only_changed_upserts`,
  the proptests) must stay green unmodified — your diff is enqueue-only.
- **Typed assertions only**: match on `LocalOp::MoveTask(id)` variants
  and exact id sequences; never message/status/log text, never
  wall-clock (AGENTS §5).
- **Snapshot drift is a bug signal**: no s-series snapshot should change
  (the only reorder scenario, s1, is cross-stack). If any `.snap` needs
  acceptance, STOP and report — do not accept it.
- **Enqueue order**: dense post order (the same order as the upserts),
  before the flush — the new tests pin the exact id sequences.
- **Doc comments are part of the fix**: the #1787 debt sentences at
  `command.rs:1136-1141` and `:1221-1222` must be rewritten to the new
  law; leaving them would re-assert the defect as deliberate.
- Do NOT comment on or close #1787, do not push, do not open a PR —
  the dispatcher owns all of that.

## Handoff

Run the full gate (`scripts/run-quality-gates.sh cargo nextest run
--workspace`, background + poll), then `scripts/memory-gate.sh cargo
fmt --all -- --check`, clippy `-D warnings` (both via the memory gate),
`scripts/memory-gate.sh cargo test --doc --workspace`, and
`scripts/memory-gate.sh cargo deny check`. Commit all landed work
BEFORE any wait. If the gate lock is contended with no useful work
left: commit, report "gate deferred: lock held by <holder>", end the
stage. Report: the red evidence, the commit sha, the exact diff
(`git diff --stat origin/main..HEAD` minus the plan commit), gate
results, and any `backlog:` issue numbers.

---

## Stage-3 prompt (paste-ready)

You are the stage-3 REVIEW agent for ONE single-issue chunk in the
taskboard repo (D4id4los/taskboard): GitHub issue #1787 "backlog:
same-stack reorders never enqueue a Deck push op — TaskReorder is
local-only on Deck-bound boards". Read
`.artifacts/templates/stage-digests/reviewer.md` first and follow it,
then AGENTS.md. The plan is
`.artifacts/plans/2026-12-20-deck-reorder-push-plan.md` on the branch —
read it first; it carries the verified premises, the decided fix shape
(gated per-changed-row enqueue), and the traps. Review the landed state
against the plan; do not redesign.

## Where you work (the dispatcher created it — never create, move, lock or delete it)

- Worktree path:
  `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-sync-deck-reorder-push`
- Branch: `fix/sync-deck-reorder-push`
- Branch target dir (pre-warmed):
  `CARGO_TARGET_DIR=/var/tmp/taskboard-target/fix-sync-deck-reorder-push`
  — export it explicitly on every cargo invocation.
- The main checkout `/home/viktoria/src/taskboard` is NOT yours: never
  touch it, never touch another worktree.

## DISCIPLINE

- A subagent is killed after ~600s without observable activity: no command may run silently for long. Anything expected over ~3 minutes runs with the Bash tool's `run_in_background`, polled with short checks and useful work between polls; no sleep-loop pollers. Commit all landed work BEFORE any wait.
- Every cargo invocation goes through `scripts/memory-gate.sh <command>` (full suites only through `scripts/run-quality-gates.sh cargo nextest run --workspace`); never a bare cargo command, never `--no-verify`. Set `CARGO_TARGET_DIR=/var/tmp/taskboard-target/<branch-slug>` explicitly (a slash in the branch name becomes `-`).
- Gate: the pre-commit hooks (automatic) plus `scripts/run-quality-gates.sh cargo nextest run --workspace` (flock-safe, ~4–6 min warm; background + poll). No coverage trio locally (`cargo llvm-cov …` is CI's oracle). Never run `cargo mutants` (a `--list` listing is allowed; no runs) — mutation testing is dedicated-chunk work only.
- Flock deferral (#879): when the gate lock is contended and no other useful work remains, never block — commit all landed work, report "gate deferred: lock held by <holder>", and end the stage; the dispatcher runs the gate.
- Work only inside the worktree named above, on its branch.
- Out-of-scope findings become `backlog:` GitHub issues in `D4id4los/taskboard` the moment they are found (search first: `gh issue list --repo D4id4los/taskboard --state open --search "<terms>"`; comment on the existing issue instead of duplicating). Every NEW issue gets, AT FILING TIME, the complete uniform label set (AGENTS.md §7): `backlog` + one or more category labels (`architecture`, `refactoring`, `testing`, `performance`, `ui`, `dx`, `ci`, `security`, `documentation`, `bug`, `enhancement`, `accessibility`, `storage`, `sync`, `reliability`, `observability`, `scaling`, `design`, `chore`) + exactly one of `p1`/`p2`/`p3` + exactly one of `effort:low`/`effort:medium`/`effort:high` + exactly one of `scope:existing`/`scope:new`; title prefixed `backlog:`; body a summary plus a permalink to the originating plan/report under `.artifacts/`. Use existing labels only; never act on another repository. Report the issue numbers.

## Review checklist (the traps — verify each in the landed diff)

- The fix lives ENTIRELY in `crates/taskboard-domain/src/command.rs`
  (plus the plan doc commit): no `.slint` change, no golden change, no
  new dependency, no `push.rs`/`push_exec`/client change, no Files-lane
  file, no app-crate change, no snapshot accepted.
- The gate: `same_stack_aim` = every absorbed member's apply-time stack
  equals the target; the identity-splice no-op check precedes any
  enqueue; the `else` branch is the old stack-changer loop verbatim
  (byte-identical cross-stack stream).
- `move_tasks_to_gap_enqueues_move_ops_for_stack_changers_only` is
  REPLACED (not weakened): the renamed test carries the cross-stack leg
  verbatim (exactly 2 ops for 2 stack-changers) and the new same-stack
  law (4 ops `[a1, a2, a3, a0]` for the 5-row/gap-3 fixture; `a4`
  absent from ops AND upserts). `task_move_up_enqueues_a_move_op_per_changed_row`
  asserts 2 ops `[a2, a1]` + flush. Assertions are typed
  (`LocalOp::MoveTask(id)` matches, exact id sequences) — no text
  assertions, no weakened pin, no today's-behavior pin.
- The #1787 debt doc comments (`command.rs:1136-1141`, `:1221-1222`,
  `:1047-1057`) are rewritten to the new law.
- The named greens are green unmodified:
  `move_tasks_to_gap_in_place_aims_no_op`,
  `move_tasks_to_gap_cross_stack_interior_gap_lands_at_the_gap`,
  the `task_reorder_*` landing pins, the proptest pair, the push.rs
  planner pins, the wiremock move pins.
- Re-run the gates yourself (plan §9 spellings) unless deferred per
  DISCIPLINE; verify `git diff --stat origin/main..HEAD` shows exactly
  the plan commit + the one fix commit.

## Handoff and STOP

Your scope ends at PR-open: `git push -u origin fix/sync-deck-reorder-push`,
open the PR to `main` with `gh` (title `fix(sync): same-stack reorders
enqueue a Deck move op per changed row (#1787)`, body = summary + test
evidence + `Closes #1787`), then STOP — do not watch checks, do not
merge, do not comment on or close issues, do not remove the worktree;
the dispatcher owns all of that.

Report: the review verdict per checklist item, gate results (or the
deferral line), the PR URL, and any `backlog:` issue numbers.
