# [Plan] Chunk 5 — CLI: `habits update --board` (#1766, the last chunk)

- **Date**: 2026-12-16 (stage-1 plan written 2026-12-16)
- **Kind**: stage-1 implementation plan for chunk 5 of the #1766 habit
  target-board reassign dispatch (`feat/cli-habit-board-move`), the
  LAST chunk — after it, the accepted UX plan's row set is fully
  landed and the PR may say `Closes #1766` (§6). Planning only; no
  code in this commit.
- **Origin**:
  `.artifacts/plans/2026-12-14-habit-target-board-reassign-ux-plan.md`
  (ACCEPTED 2026-12-14, operator ruling on issue #1766) — §2 ruling
  R-3 ("**add** `--board <board>` to `habits update`", confirmed
  2026-12-14; NOT a new `habits move` verb), §3 US-3/AC-3, §4 journey
  `US-3/S3`, §6 wiring W-6 (`StateCommand::UpdateHabit`, "CLI arg
  routing only"), §8 (the W-6 test name is the gate's exact-name
  nomination). Plus the landed chunk plans
  `2026-12-14-habit-board-move-{domain,chunk2-storage,chunk3-wire,chunk4-ui}-plan.md`
  (merged via PRs #1941, #1951, #1957, #1969) and the bounding backlog
  issues #1968 (the read-only single-live-board GUI gap — the CLI is
  its partial escape, deliberately not closed by this chunk) and
  #1954 (the deleted/unknown-board surface audit — out of scope).
- **Facts verified on this branch** (`origin/main` @ `8f6b23fb4`):
  (a) chunk 1 landed the compile carrier — `update_on` builds
  `HabitChanges { …, board: None }` under the comment "Chunk-1
  compile carrier (#1766 CC-1): chunk 5 routes the real `--board`
  flag into this leg"
  (`crates/taskboard-app/src/commands/habits.rs:783-785`);
  (b) the engine's placement law is landed: a `changes.board` naming
  an absent, tombstoned, or archived board is refused typed with
  `CommandError::HabitBoardNotLive { habit, board }` **before any
  plan exists**, and one variant names all three alike
  (`crates/taskboard-domain/src/command.rs:3663-3677`, variant doc
  `:225-237`); (c) an unchanged-board mask plans zero actions —
  `updated == stored` returns `no_op()`
  (`crates/taskboard-domain/src/command.rs:3749-3752`), and a real
  move stamps `clocks.board` + `clocks.order`, appends
  `append_order_after(target board's live orders)`, and flushes BOTH
  boards source-then-target (`:3768-3795`); (d) the app-side error
  kind mapping for `D::HabitBoardNotLive` already exists —
  `"habit-board-not-live"`
  (`crates/taskboard-app/src/commands/mod.rs:962`); (e) the clap
  `--board` grammar is uuid-only via `parse_board_id`
  (`crates/taskboard-app/src/cli.rs:556-563`), used by every existing
  board-scoped flag including `habits add --board`; (f)
  `resolve_board`
  (`crates/taskboard-app/src/commands/mod.rs:1123-1155`) is the
  pre-construction lookup law — "typed lookup refusals when the id
  names nothing / a tombstone — the same kinds the engine would
  refuse with, surfaced before construction" — but it checks
  `deleted` only, NOT `archived` (archived boards stay commandable,
  `crates/taskboard-domain/src/command.rs:687`), so it is NOT
  reusable verbatim for the placement pre-check; (g) the h-series CLI
  test anatomy: hermetic standalone tempdirs, receipts asserted as
  typed values, refusals via `matches!`/`error_kind()`
  (`crates/taskboard-app/tests/cli/cli_habits.rs:1-53`), with shared
  fixtures in `tests/common/`; (h) `habits list --board <uuid>`
  filters by board through `list_on`
  (`crates/taskboard-app/src/commands/habits.rs:564-580`) — the typed
  CLI-surface observable for "the habit now lives on board B";
  (i) the update receipt is `HabitUpdateReceipt { changed, habit }`
  (`crates/taskboard-app/src/commands/output.rs:1831-1837`) —
  `changed: false` is the documented zero-flag/unchanged-mask no-op;
  (j) `apply_habit_move` re-reads the habit's board from the
  post-update state, so `--before/--after` resolve against the habit's
  NEW board after a same-invocation `--board` move
  (`crates/taskboard-app/src/commands/habits.rs:665-711`);
  (k) the ux-coverage gate on the untouched tree exits **1** with
  exactly the two MISSING rows `US-3/S3 journey test` and
  `habit.board_edit cites US-3` (29 checks, 27 FOUND — measured
  2026-12-16, output recorded in §5); (l) the gate's nomination
  resolution (`nom_file`, `scripts/ux-coverage.sh:1537-1545`) resolves
  a `/`-containing Test-cell path LITERALLY against the repo root —
  the accepted plan's W-6 Test cell names
  `crates/taskboard-app/tests/cli_habit_board.rs`, so the test file
  must be created at exactly that (top-level) path for the gate to
  read FOUND.
- **Status**: READY. No operator question blocks dispatch: every
  open point is resolved with a recorded decision in §2, and the two
  genuinely operator-owned items (§8 Q-1/Q-2) are non-blocking
  recommendations. Stage 2 can dispatch on this plan as committed.

## 0. Scope and non-goals

`taskboard-app` only (three source files, one new test file), plus
the census CLI-cell amendment. Exact files:

1. `crates/taskboard-app/src/cli.rs` — one `--board` arg on the
   `habits update` subcommand (T1).
2. `crates/taskboard-app/src/commands/habits.rs` — the
   `HabitsInvocation::Update` field, the `collapse` leg, and the
   `update_on` routing (T1/T2). The compile-carrier comment is
   replaced by the real routing.
3. `crates/taskboard-app/src/commands/mod.rs` — one small
   pre-construction placement-refusal helper beside `resolve_board`
   (T2).
4. `crates/taskboard-app/tests/cli_habit_board.rs` (new — at the
   TOP-LEVEL `tests/` path, NOT `tests/cli/`; §2 D5 records why) +
   the test catalogue of §3.
5. `docs/ux-surface-census.org` — the `habit.board_edit` row's CLI
   cell amendment (§6).

**Non-goals** (stated so the boundary is not re-derived): no new
verb (`habits move` does not exist; R-3 is a flag on `habits update`),
no domain/state/storage changes (everything behind the flag landed in
chunks 1–3), no UI changes (chunk 4 landed), no receipt-shape or
renderer change (§2 D4, Q-1), no board-title selector leg on
`--board` (every other `--board` flag is uuid-only via
`parse_board_id` — consistency is the answer, not a new parser), no
`--board` on `habits rm/skip/pause/…` (the UX plan scopes the flag to
`update` only), no GUI work for the #1968 single-live-board gap (the
CLI accepting `--board <second board>` on such a setup IS the partial
escape; the GUI posture stays as ruled), no #1954 surface audit, no
mutation runs (operator ruling 2026-12-16 — stage agents never run
cargo mutants; one-line hand-off note in §5), no
`scripts/mutation-accepted.txt` edit (the chunk touches only
`taskboard-app` files — the accept list has ZERO `taskboard-app`
entries, so no pin moves; §5).

## 1. Reachability and the two dispatch lanes

The CLI verb family runs over two lanes — the one-shot
`habits::run(config, store, invocation)` boot and the session seam
`run_on(app, invocation)` (`habits.rs:346-356`, `:393-433`). Both
converge on `update_on`, so ONE change covers both lanes; the h-series
tests exercise the one-shot lane (a full boot/work/shutdown "process",
`tests/cli/cli_habits.rs:2-6`) and that is sufficient — no new lane
plumbing exists to test. No kiosk leg exists on the CLI (the kiosk is
a UI posture; the GUI habit editor never mounts on kiosk — census
D7 — which is exactly why this chunk carries the move for kiosk
users). No `--json` renderer change: `HabitOutcome::Updated` is the
serde-pinned JSON payload itself.

## 2. Design decisions (binding for stage 2)

### D1 — the flag grammar (R-3 verbatim)

`habits update <habit> --board <uuid>` — an `Option<
taskboard_domain::BoardId>` arg via `parse_board_id`
(`cli.rs:556-563`, the every-other-`--board` grammar). Clap doc
comment mirrors the family's spelling ("Target board (uuid); …"). A
malformed uuid is a clap usage error (exit 2) at the parse boundary —
the `parse_board_id` law, "the id must be typed before any dispatch,
never mid-assembly" (`cli.rs:564-570`). `HabitsInvocation::Update`
gains the `board` field; `collapse` passes it through (the
`Add`/`List` precedent, `habits.rs:87`, `:98`, `:210`). No
conflicts_with edges (the board flag is orthogonal to every other
edit leg — a move + title edit in one save is the atomic-update law's
CLI half, mirroring the GUI's one-`UpdateHabit`-one-undo-step).

### D2 — the pre-construction placement refusal ("route typed,
nothing dispatched")

After `resolve_habit` names the habit, and BEFORE any
`engine.execute`, a `--board` value that names an absent, tombstoned,
or archived board is refused typed — mirroring `resolve_board`'s
"surfaced before construction" law, extended with the archived leg
that `resolve_board` deliberately does not carry (fact (f)). The
refusal is the domain's own placement variant wrapped the app's
standing way (the `resolve_board` precedent,
`mod.rs:1131-1140`):
`CommandError::Engine(Box::new(taskboard_state::ExecuteError::
Rejected(D::HabitBoardNotLive { habit, board })))` — the app's kind
mapping already spells `"habit-board-not-live"` (`mod.rs:962`). New
helper beside `resolve_board` in `mod.rs` (e.g.
`refuse_not_live_for_placement(engine, habit, board) -> Result<(),
CommandError>`), reading `state.boards.get(&board)` with the same
three-way match the engine plans (`command.rs:3666-3675`). The engine
refusal stays the backstop for the race between the CLI's state read
and the engine's plan (the #1314 law's CLI half — chunk 4 §2 W-2's
identical posture). "Nothing dispatched" is observable in the tests
as: the refusal returns, and a subsequent `habits list --board B1`
still shows the habit (state untouched, fact (h)).

### D3 — unchanged target is the engine NoOp, not an error (binding,
not an operator question)

`--board <the habit's current board>` flows through: the pre-check
passes (the current board is live — the habit sits on it), the mask
plans zero actions (`updated == stored → no_op()`,
`command.rs:3749-3752`), the receipt is `changed: false`, exit 0.
This is the engine's landed unchanged-mask law and the dispatch
entry's documented contract ("0 success (including idempotent `NoOp`
repeats)", `mod.rs:1181-1183`); the GUI's untouched-leg posture
(US-3/S2's "board stays as-is") is the same semantics. Pinned by a
test (§3), not re-decided.

### D4 — receipt shape unchanged

`HabitUpdateReceipt { changed, habit }` stays as landed. The move's
success signal is `changed: true` plus the row read back from the
published snapshot (the `update_on` pattern,
`habits.rs:798-803`); the board itself is visible through the
typed surfaces that already project it (`habits list --board`,
`boards roster`). Adding a `board` leg to `HabitRow` would ripple
the add/list/skip receipts for no accepted requirement — Q-1 asks
the operator whether the receipt should name the board anyway;
default: no change.

### D5 — the test file lives at the nominated top-level path

`crates/taskboard-app/tests/cli_habit_board.rs` (NOT
`tests/cli/cli_habit_board.rs`). Reason: the accepted UX plan's W-6
Test cell nominates exactly that path, and the gate's `nom_file`
resolves a `/`-containing nomination literally
(`scripts/ux-coverage.sh:1537-1540`, fact (l)) — a `tests/cli/`
placement would leave `US-3/S3` MISSING (exit 1) unless the accepted
plan were edited or alias lines added. Top-level `tests/*.rs` targets
remain the house pattern for older suites (`cli_tasks.rs`,
`cli_sync.rs`, `it_cli.rs`); cargo auto-discovers the new target.
Shared fixtures come from `tests/common/` (`forbidden_store`,
`standalone_config`, `tempdir` — the `cli_habits.rs` imports,
`:22-24`); the file defines its own thin `parse`/`run_one` helpers
(the per-target helper pattern `cli_habits.rs:28-53` spells).

### D6 — `--board` combined with `--before/--after` (emergent,
pinned)

The landed sequencing is update-first-then-move
(`habits.rs:790-797`), and `apply_habit_move` reads the habit's board
from the post-update state (`:684-690`) — so
`habits update h --board B2 --before <neighbour-on-B2>` moves the
habit AND places it in B2's sequence in one invocation, while a
`--before` neighbour still living on the old board reads
`MoveNeighbourMismatch` typed (the neighbour must live on the
habit's board — the #1356 law, `:704-708`). This is emergent from
landed code, coherent with the GUI's atomic-save story, and gets ONE
regression test, not a redesign (Q-2 records it for the operator).

## 3. Test catalogue (TDD, contractual names — UX plan §8's W-6 row
is the floor)

All in the new `crates/taskboard-app/tests/cli_habit_board.rs`
(D5), h-series style: hermetic standalone tempdirs, two boards
seeded via `boards::create` (the `seeded_config` twin, extended to
two boards), receipts asserted as typed values, refusals via
`matches!` on the wrapped `D::HabitBoardNotLive` (or `error_kind()`
== `habit-board-not-live`), NEVER message text. Determinism: every
test is a full boot/work/shutdown sequence over a tempdir — no
clocks, no sleeps, no wall-clock fixture (nothing in this chunk
reads time; the habit rows' clocks are never asserted). Durability
legs use the fresh-boot idiom (the h01 pattern,
`tests/cli/cli_habits.rs:77-88`).

1. `us3_s3_cli_update_board_routes_the_change` — the exact W-6
   nomination name (the gate's exact-name credit). Two live boards;
   habit added on B1; `habits update <habit> --board B2` →
   `HabitOutcome::Updated(HabitUpdateReceipt { changed: true, .. })`;
   fresh boot: `habits list --board B2` carries the habit's title and
   `habits list --board B1` does not (typed observable, fact (h));
   durability proven across the boot boundary (US-3/S3's "same board
   change routes" AC). The board change rides ONE `UpdateHabit`
   (nothing else dispatched — no other receipt kind is produced).
2. `cli_update_board_refuses_absent_target_before_dispatch` —
   `--board <random uuid>` → `matches!` on the wrapped
   `D::HabitBoardNotLive { board }` naming the flag's id; then
   `habits list --board B1` still shows the habit (the
   nothing-dispatched observable, D2).
3. `cli_update_board_refuses_archived_target_before_dispatch` — B2
   archived first (the boards verb family's archive command; the
   placement guard's archived leg — the case `resolve_board` does
   NOT cover, fact (f)); same typed refusal shape; state untouched.
4. `cli_update_board_refuses_deleted_target_before_dispatch` — B2
   tombstoned; same shape (the three-way law's third leg, asserted
   separately so no leg can silently degrade into another).
5. `cli_update_board_unchanged_target_is_the_no_op` —
   `--board <current board>` → receipt `changed == false`, exit-0
   outcome; `habits list --board B1` still shows the habit (D3's
   pin).
6. `cli_update_board_parse_carries_the_uuid` — the clap surface:
   `habits update <habit> --board <uuid>` parses into
   `HabitsInvocation::Update { board: Some(id), .. }` with every
   other leg untouched (the sparse-parse law; the `parse()` helper,
   `cli_habits.rs:28-36`), and a malformed board token is a clap
   error (the `Cli::try_parse_from` err shape — a structural
   `ErrorKind` check, not text).
7. `cli_update_board_and_before_place_within_the_target_board` —
   the D6 pin: three-board state, `--board B2 --before
   <B2-neighbour>` succeeds with `changed: true` and the habit lists
   on B2; the neighbour-on-the-old-board variant reads
   `MoveNeighbourMismatch` typed (optional in the floor sense —
   include it; it guards the sequencing that D6 relies on).

Regression guards (existing, must pass unmodified): the h-series
`cli_habits.rs::h04_update_routes_move_and_rm_keeps_the_log_queryable`
(`:210`) — the update verb's existing mask semantics; the domain's
placement/no-op tests (`command.rs:13848-13879`) — untouched; the
chunk-4 GUI journeys — untouched. NO snapshot or golden can move
(no UI file is touched; zero committed goldens exist for the CLI).

## 4. Task list (files, in landing order)

- **T1 — the flag (clap + invocation)**: `cli.rs` Update variant
  gains `--board` (D1); `habits.rs` `HabitsInvocation::Update` field
  + `collapse` leg. Files: `src/cli.rs`,
  `src/commands/habits.rs`. Test: catalogue #6 (TDD: write first).
- **T2 — the routing (typed refusal + mask leg)**: `mod.rs` helper
  (D2); `update_on` gains the `board` param, calls the refusal, sets
  `changes.board = board_flag` — the compile carrier's comment
  becomes the real leg. Files: `src/commands/mod.rs`,
  `src/commands/habits.rs`. Tests: #1–#5 (TDD: write first).
- **T3 — the combined-edge pin**: no production change (D6 is
  emergent); test #7 only. Files: the test file.
- **T4 — census amendment**: the `habit.board_edit` row's CLI cell
  (§6). Files: `docs/ux-surface-census.org`.
- **T5 — the gate**: `scripts/ux-coverage.sh
  .artifacts/plans/2026-12-14-habit-target-board-reassign-ux-plan.md
  --gate --root .` must reach EXIT 0 (§5) — stage 2 reports the
  output verbatim.

Commit hygiene: green standalone commits (rebase-merge law), no
deliberately red commits — tests and implementation land together
with red-run evidence in the body. Suggested split: T1+T6 (parse) in
one, T2+#1–#5 in one, T3 in one, T4 in one.

## 5. Mutation hand-off and accept-list note

No mutation runs are planned or executed — stage agents never run
cargo mutants (operator ruling 2026-12-16, AGENTS.md §10); dedicated
mutation work only. **Accept-list**: the chunk's production diff
touches exactly `crates/taskboard-app/src/{cli.rs,
commands/habits.rs, commands/mod.rs}`; `grep -c taskboard-app
scripts/mutation-accepted.txt` == **0** (verified 2026-12-16) — no
file the chunk moves carries a pin, no pin's line numbers shift.
Stage 3 re-verifies the grep and reports "no pin moves".

**Gate expectation (measured, not predicted)** — the gate on the
untouched tree (run 2026-12-16, this branch):

```
US-3/S3 journey test → MISSING
habit.board_edit cites US-3 → MISSING
---
checks: 29, FOUND: 27, MISSING: 2, AMBIGUOUS: 0, BOUND: 0,
INVENTORY-MISS: 0, WAIVED: 0, UNNOMINATED: 0
EXIT=1
```

Those two rows are exactly this chunk's; after T1–T4 land, the gate
reaches EXIT 0. Waiving either would be a lie (nominated, then
landed) — never waive.

## 6. Does this chunk close #1766?

**Yes — the PR may say `Closes #1766`.** The accepted UX plan's row
set is the issue's accepted scope; chunks 1–4 landed everything
except W-6/US-3/S3, and this chunk lands those. Two deliberate
spin-offs stay OPEN and are NOT regressions: #1968 (the
single-live-board GUI read-only posture offers no GUI move — the
ruling accepted the read-only posture, and this chunk's CLI is the
ruled partial escape) and #1954 (the deleted/unknown-board surface
audit — bounded future work). Stage 3's PR body names both as
tracked follow-ups so the closure reads as scoped, not sloppy.

## 7. Anchor verification record

Every seam cited re-read on this branch (`origin/main` @
`8f6b23fb4`): the compile carrier `habits.rs:783-785` ✓;
`HabitsInvocation::Update` `:114-143` + `collapse` `:222-249` ✓;
`update_on` `:752-804` ✓; `resolve_habit` `:855-897` ✓;
`apply_habit_move` `:665-711` (board re-read `:684-690`, mismatch
`:704-708`) ✓; `list_on` board filter `:564-580` ✓; `run`/`run_on`
lanes `:346-356`/`:393-433` ✓; `resolve_board` + its deleted-only
check `mod.rs:1123-1155` ✓; the kind mapping `mod.rs:962` ✓; the
dispatch no-op contract `mod.rs:1181-1183` ✓; `parse_board_id`
`cli.rs:556-563` ✓; the clap Update block `cli.rs:1699-1785` ✓; the
placement refusal `command.rs:3663-3677` + variant doc `:225-237` ✓;
the no-op law `command.rs:3749-3752` + both-board flush `:3768-3795`
✓; `HabitUpdateReceipt` `output.rs:1831-1837` ✓; h-series anatomy
`tests/cli/cli_habits.rs:1-53` ✓; common fixtures
`tests/common/{mod.rs,export_fixture.rs}` ✓; the W-6 row (UX plan §6)
+ US-3/S3 (§4) + R-3 (§2) ✓; the census CLI cell
`docs/ux-surface-census.org:615` ✓; `nom_file` literal-path
resolution `scripts/ux-coverage.sh:1537-1545` ✓; accept-list grep ==
0 ✓; the measured gate output (§5) ✓.

## 8. Operator questions

- **Q-1 (non-blocking)**: should the `habits update` receipt name the
  moved-to board? The landed `HabitUpdateReceipt` carries
  `changed` + the row, and `HabitRow` projects no board field — the
  board is observable through `habits list --board` and
  `boards roster`. This plan recommends NO receipt change (one
  surface per fact; `changed: true` + the list views answer "did it
  move, and where"), but a `board` leg on `HabitRow`/the update
  receipt is a small, additive follow-up if the operator wants the
  receipt self-contained. Default if unanswered: no change (§2 D4).
- **Q-2 (non-blocking, recorded for the walkthrough)**: the combined
  `habits update h --board B2 --before <n>` semantics (D6) — the
  neighbour resolves against the NEW board, and an old-board
  neighbour reads `MoveNeighbourMismatch`. This plan recommends
  keeping the emergent sequencing (it makes move-and-place one
  invocation; the refusal is typed and explains itself through its
  kind), pinned by test #7. If the operator would rather forbid the
  combination outright (a `conflicts_with` edge), that is a one-line
  clap change to fold into review. Default if unanswered: keep, no
  conflict edge.

## Stage-2 prompt (implementation — paste-ready)

```text
You are the stage-2 IMPLEMENTATION agent for chunk 5 — the LAST chunk — of the #1766 habit board reassign dispatch ("CLI — habits update --board", branch feat/cli-habit-board-move).

1. Read AGENTS.md, .artifacts/plans/2026-12-14-habit-target-board-reassign-ux-plan.md (§2 R-3, §3 US-3/AC-3, §4 US-3/S3, §6 W-6, §8 normative — the W-6 test name is the gate's exact nomination), and the stage-1 plan (.artifacts/plans/2026-12-16-habit-board-move-chunk5-cli-plan.md — §2's decisions D1–D6 are binding; §3's test catalogue is the floor) in the worktree ../taskboard-WT-feat-cli-habit-board-move (branch feat/cli-habit-board-move). Recreate the worktree on that branch if missing (scripts/worktree-doctor.sh first from the main checkout; <branch>-v2 if it landed — AGENTS §8).
2. Implement exactly per the approved plan, TDD, every commit standalone (rebase-merge hygiene). NO deliberately red commits: tests and implementation land together in green commits; red-run evidence (command + failing assertion summary) goes in the commit body. Hard rules: SPDX header AGPL-3.0-only on new .rs files (taskboard-app is an application crate); CLI routes typed — no business logic beyond the boundary refusals the plan spells (AGENTS §2); no text assertions (matches! on the wrapped D::HabitBoardNotLive, typed receipts, error_kind()); no sleeps, no wall-clock fixtures, deterministic boot/work/shutdown tests; one behavior, one test, lowest layer. The test file MUST be crates/taskboard-app/tests/cli_habit_board.rs (top-level tests/ path — the gate's nomination resolves it literally, plan §2 D5).
3. Every cargo invocation routes through scripts/memory-gate.sh <command> — never bare cargo, never --no-verify on hooks. The full suite runs ONLY as: scripts/run-quality-gates.sh cargo nextest run --workspace (background + poll with useful work between polls; flock deferral: when the lock is contended and no useful work remains, commit all landed work, report "gate deferred: lock held by <holder>", end the stage — the dispatcher runs the gate). NEVER the bare llvm-cov wrapper; the coverage trio NEVER runs locally (CI's Code Coverage job is the oracle). NEVER cargo mutants (operator ruling 2026-12-16).
4. Bookkeeping this chunk owns: the docs/ux-surface-census.org habit.board_edit CLI-cell amendment exactly as the plan §6/§4-T4 spells it. No other docs; no goldens; no snapshots.
5. Run scripts/ux-coverage.sh .artifacts/plans/2026-12-14-habit-target-board-reassign-ux-plan.md --gate --root . and report its output verbatim — it must reach EXIT 0 (before your work it exits 1 with exactly US-3/S3 and the cites-US-3 aggregation MISSING; those are yours, never waive).
6. No push, no PR: stage 3 opens the PR — you stop at green commits. Kill every background poll/watch before you finish; no pollers survive your stage.
7. Backlog issues: open/comment on `backlog:` GitHub issues autonomously for any out-of-scope finding (AGENTS §7 standing authorization) — "no push" never means "no issues"; list the issue numbers in your report.

Report: per-test red-run evidence, the full gate output (EXIT 0), the census diff, gate results, any deviation from the plan and why.
```

## Stage-3 prompt (review — paste-ready)

```text
You are the stage-3 REVIEW agent for chunk 5 — the LAST chunk — of the #1766 habit board reassign dispatch (branch feat/cli-habit-board-move). The PR may say `Closes #1766`: the accepted UX plan's rows are fully landed after this chunk; name #1968 and #1954 in the PR body as deliberate open follow-ups.

1. Read AGENTS.md, .artifacts/plans/2026-12-14-habit-target-board-reassign-ux-plan.md (§2 R-3, §3 US-3/AC-3, §4 US-3/S3, §6 W-6, §8), and the stage-1 plan (.artifacts/plans/2026-12-16-habit-board-move-chunk5-cli-plan.md); review the full branch diff (git diff main...HEAD) in ../taskboard-WT-feat-cli-habit-board-move. Begin by rebasing onto main (git fetch origin --prune; rebase onto origin/main; drop already-merged duplicates; push --force-with-lease only if history rewrote).
2. Functional focus (the invariants that could silently break): (a) the archived leg of the pre-dispatch refusal exists — a refactor that routes through resolve_board verbatim would silently admit archived targets to the engine (the refusal must cover absent+deleted+archived, plan §2 D2); (b) the refusal wraps the DOMAIN's HabitBoardNotLive variant (the app's Engine(Rejected(D)) shape) so error_kind() reads habit-board-not-live — a new app-side error enum member would fork the kind vocabulary; (c) --board <current board> stays the engine NoOp (changed:false, exit 0) — a CLI-side equality short-circuit that returns a fake Applied would break the idempotence contract; (d) the mask leg rides ONE UpdateHabit — no second command for the move; (e) the test file is at crates/taskboard-app/tests/cli_habit_board.rs exactly (plan §2 D5); (f) no test asserts message text; no sleeps; no wall-clock fixture; (g) the h-series and the domain placement tests pass unmodified.
3. UX completeness mandate: re-run scripts/ux-coverage.sh .artifacts/plans/2026-12-14-habit-target-board-reassign-ux-plan.md --gate --root . — it MUST reach EXIT 0 with zero MISSING/AMBIGUOUS/UNNOMINATED rows. Then run the walkthrough protocol scope-appropriately: one CLI journey (US-3/S3) — walk the four cognitive-walkthrough questions over `habits update <habit> --board <uuid>` (the uuid-only selector is the accepted grammar; check the error path's discoverability), and note the §8 Q-1/Q-2 recommendations in the report for the operator. BLOCKER/MAJOR findings are fixed on the branch; MINOR findings become backlog issues (report the numbers).
4. Code-quality mandate: beyond functional review, evaluate (a) code quality: naming, comment discipline, no dead code or speculative generality, test quality per AGENTS §5; (b) SRP: the CLI stays routing + boundary refusals — the move semantics (order append, clock stamps, dual flush) live in the domain, never re-implemented at the boundary; (c) a single level of abstraction per function body.
5. Re-run the gate yourself (pre-commit hooks + scripts/run-quality-gates.sh cargo nextest run --workspace, the long-command discipline: every cargo through scripts/memory-gate.sh, never the bare wrapper, never --no-verify); any failure is a finding.
6. Scan the branch's new TEST code for duplication against the Sonar new-code 3% gate (reuse tests/common/ fixtures; per-target helpers only for what common does not carry).
7. Verify the accept-list: grep -c taskboard-app scripts/mutation-accepted.txt (expected 0 — report "no pin moves"). Do NOT edit the accept list; no mutation runs (operator ruling 2026-12-16).
8. Fix every issue directly on the branch (amend/reword — no duplicate-subject fixups; every commit standalone).
9. Ship: push the branch, open the PR to main with gh (body: Closes #1766, the two follow-ups named, the gate output), report the URL. Do NOT watch CI — the dispatcher owns gh pr checks. main is protected: never merge; the user merges on GitHub.
10. Teardown: from the project root, git -C /home/viktoria/src/taskboard worktree remove --force ../taskboard-WT-feat-cli-habit-board-move (everything is pushed; confirm with git worktree list that the removed path was the intended one). Kill every background poll/watch before you finish.

Report: verdict, walkthrough notes, gate output (EXIT 0), what you fixed, PR URL, accept-list confirmation, worktree-removed confirmation. Never merge; never touch main.
```
