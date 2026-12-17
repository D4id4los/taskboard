# Habit Vanished-Board Window — Census Record Plan (Decision 26.8, #1954)

- **Date:** 2026-12-17
- **Branch:** `docs/habit-vanish-board-census`
- **Worktree:** `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-docs-habit-vanish-board-census`
- **Issues:** `#1954` (Decision 26.8 — closes it)
- **UX Journey Plan:** Not required — a census record only; no user-visible
  capability changes (the ruling explicitly accepts today's behaviour,
  Option A; options B and C were rejected).
- **Dispatch origin:** chunk 5 of
  `.artifacts/plans/2026-12-17-rulings-wave-1-dispatch-plan.md` §6
  (Prompt 5.1), run COMPRESSED per `docs/agent_dispatch.org` §7 —
  this session is planner and implementer in one; the plan commits
  first, then the census edit, then the gate.

---

## 1. Scope & Ruling

Record the operator's Decision 26.8 ruling (2026-12-16, issue #1954,
Option A — FINAL) in `docs/ux-surface-census.org`: the one-sync-cycle
window in which a habit whose board vanished (locally deleted or
unknown target) shows oddly is **accepted**, with the mechanism, the
exit path, and the edit-form's existing posture recorded. **Zero code
diff** — the final diff vs `origin/main` is the census doc + this plan
file and nothing else.

Explicit non-goals (rejected options, per the ruling): no code; no
orphaned-habits strip on Today/habit surfaces (option B); no transient
"1 habit is between boards" notice (option C).

Ruling authority (verbatim origin): "**Operator ruling 2026-12-16
(Decision 26.8)** — Option A, as drawn in the sheet's A: accept the
one-sync-cycle window in which a habit whose board vanished shows
oddly; record it in `docs/ux-surface-census.org`. Origin:
.artifacts/reports/2026-12-16-design-batch-needs-design-rulings-report.md
(Q-1954)." Sheet:
`.artifacts/reports/2026-12-16-design-batch-needs-design-mockups.html`.

## 2. Verified Premises — re-located on current main (worktree HEAD
`8c7e783bf` = `origin/main`)

The dispatch plan §6 cited `merge.rs:1660-1666` and
`presentation.rs:13958`/`13920` at an older HEAD; every anchor below
was re-opened and re-located on current main. Every factual claim in
the census entry carries one of these verifiable citations.

| Claim | Current anchor (verified this session) |
|---|---|
| The fold re-homes a `Moved` habit onto its target unconditionally | `crates/taskboard-domain/src/merge.rs:1664-1671` — the `HabitRecord::Moved` arm (a match arm, not a symbol: the line range is a deliberate multi-line seam citation); adoption resolves through `crates/taskboard-domain/src/merge.rs::adopt_board_leg` (line 1698), the placement-stamp duel only |
| The W-4 no-target-liveness-validation law | `crates/taskboard-domain/src/merge.rs::fold_habits` doc comment (lines 1527-1533): "No target-liveness validation: the sender's planner validated at command time, and refusing an adoption whose target row is locally stale would strand the habit (W-4)." |
| The sender validates only at command time | `crates/taskboard-domain/src/command.rs::HabitBoardNotLive` (line 231, applied at line 3673) — placement onto an absent/tombstoned/archived board refused typed on the issuing device |
| The no-validation law is pinned | `crates/taskboard-domain/src/merge.rs::fold_moved_to_locally_dead_board_adopts_unconditionally` (line 10112) |
| The invisibility mechanism | `crates/taskboard-ui-slint/src/presentation.rs::today_habit_rows` (lines 9050-9060) aggregates `habit_rows` over `crates/taskboard-domain/src/order.rs::live_boards` (lines 134-140, the `!deleted && !archived` filter); the doc (lines 9039-9048) states "an archived or deleted board's habits never appear" |
| Exit path — board row resolves at the next fold | `crates/taskboard-domain/src/pipeline.rs::apply_files_board_snapshot_with_index` (line 1854) resolves a bound board's row through `crates/taskboard-domain/src/reconcile.rs::merge_board_pair` (lines 364-386; the `deleted` leg picked by per-field clock at line 376); a locally unbound board adopts fold-first (lines 1920-1948) |
| Exit path — resurrection leg | A newer live board row wins `merge_board_pair`'s `deleted` duel → the board resurrects → the habit reappears on every board-scoped surface |
| Exit path — delete leg, the existing cascade | `crates/taskboard-domain/src/pipeline.rs::cascade_board` (line 2587, the R6 fold-time law, fired from `pipeline.rs::apply_sync_report_with_index` lines 567-579) and the command-time twin, the `StateCommand::DeleteBoard` arm in `crates/taskboard-domain/src/command.rs` (lines 2338-2446) — both cascade **stacks, tasks, labels only** |
| Habits are NOT cascade-tombstoned (recorded reality) | Neither cascade's doomed-set filters mention habits (verified: no habit-side board-delete cascade exists anywhere in `crates/taskboard-domain/src/`) — a habit re-homed onto a deleted board remains a live row under it, so the vanished posture persists for that habit while the board stays deleted; the one-cycle resolution is the common case (the resurrection leg), exactly as the issue frames it ("the window is one sync cycle in the common case") |
| Edit-form posture — deleted/unknown current board | `presentation.rs::habit_edit_board_projection` (lines 10060-10101): empty label, no selection; test `presentation.rs::habit_edit_board_projection_missing_current_board_renders_empty_label` (line 13958); the live-boards-only offer pinned by `presentation.rs::habit_edit_board_projection_lists_live_boards_only` (line 13855) |
| Edit-form posture — archived current board | read-only name from full state; test `presentation.rs::habit_edit_board_projection_labels_archived_current_without_selection` (line 13920) |

## 3. The Census Edit — exact content

Two edits in `docs/ux-surface-census.org`, both inside the **Slice:
Today** (the habit family's slice), mirroring the nearest analogous
recorded posture — the dated habit prose ruling blocks that follow the
habit matrix (`* Habit window/anchor ruling (operator, 2026-11-18,
O-1...)`, `* Habit row rework supersessions (H2, ...)`) and the dated
NOTE style used inside matrix cells (e.g. the M3A NOTE on `board.delete`).

### 3.1 New prose ruling block (the canonical record)

Inserted immediately after the `* Habit row rework supersessions (H2,
round 9 chunk 6, 2026-11-18)` block (before the matrix resumes at
`| task.due_today |`), under the heading
`* Habit vanished-board window ruling (operator, 2026-12-16, Decision 26.8, #1954)`:

- **The window (accepted):** a habit re-homed onto a locally deleted
  or unknown board keeps its stored row but renders nowhere — the
  Today habit section aggregates over live boards only
  (`presentation.rs::today_habit_rows` over
  `crates/taskboard-domain/src/order.rs::live_boards`, the
  `!deleted && !archived` filter). Rare but silent; made reachable
  through ordinary use by the #1766 habit reassign (move on device A,
  target deleted on device B before it learns of the move).
- **The ruling:** Option A as drawn on the sheet — accept the window,
  record it here; the orphaned-habits strip (B) and the transient
  "between boards" notice (C) are rejected. Authority: Decision 26.8,
  2026-12-16, issue #1954; origin Q-1954 in the needs-design rulings
  report; sheet `2026-12-16-design-batch-needs-design-mockups.html`.
- **The cause:** the fold re-homes a `Moved` habit onto its target
  unconditionally (`crates/taskboard-domain/src/merge.rs:1664-1671`,
  the `HabitRecord::Moved` arm; adoption through
  `merge.rs::adopt_board_leg`, the placement-stamp duel only) — no
  target-liveness validation, the deliberate W-4 law
  (`merge.rs::fold_habits`'s doc: the sender's planner validated at
  command time, `command.rs::HabitBoardNotLive`; refusing a locally
  stale target would strand the habit and diverge devices; pinned by
  `merge.rs::fold_moved_to_locally_dead_board_adopts_unconditionally`).
- **The exit path:** the board row resolves at the next fold —
  `pipeline.rs::apply_files_board_snapshot_with_index` resolves a
  bound board's row through `reconcile.rs::merge_board_pair` (the
  per-field clock duel). A newer live board row resurrects the board
  and the habit reappears everywhere. A newer delete resolves the row
  deleted and the board's stacks/tasks/labels follow the existing
  cascade (`pipeline.rs::cascade_board`, the R6 fold-time law, fired
  from `apply_sync_report_with_index`; command-time twin: the
  `StateCommand::DeleteBoard` arm in `command.rs`) — the cascade does
  not tombstone habits, so the re-homed habit remains a live row under
  the dead board (the vanished posture persists for that habit while
  the board stays deleted; the one-cycle resolution is the common
  case, the resurrection leg).
- **The one visible trace meanwhile:** the habit editor's Board row
  (#1766 chunk 4) — a deleted/unknown current board renders an EMPTY
  label with no selection, no invented name, the dropdown listing live
  boards only and offered when more than one is live
  (`presentation.rs::habit_edit_board_projection`;
  `presentation.rs::habit_edit_board_projection_missing_current_board_renders_empty_label`,
  `presentation.rs::habit_edit_board_projection_lists_live_boards_only`);
  an archived current board shows its name read-only
  (`presentation.rs::habit_edit_board_projection_labels_archived_current_without_selection`).

### 3.2 Cross-reference NOTE in the `habit.board_edit` matrix row

Appended to the TaskDetail cell (where a reader of the reassign
posture will look), in the census's dated-NOTE style, one sentence
pointing at the block: the vanished-board window is ruled accepted
(2026-12-16, Decision 26.8, #1954) with the mechanism/exit-path record
in the vanished-board ruling block below.

## 4. Steps

1. Commit this plan: `docs(plan): habit vanished-board census record`.
2. Apply §3's two edits; verify every `file::symbol` anchor greps in
   the worktree and every line range matches what was read this
   session.
3. Commit: `docs(census): record the Decision 26.8 vanished-board window`.
4. Gate: pre-commit hooks run on both commits (docs commits build);
   `scripts/run-quality-gates.sh cargo nextest run --workspace` —
   background it, commit BEFORE any wait; flock-contended with no
   useful work left ⇒ report "gate deferred: <holder>" and end.
   `scripts/memory-gate.sh cargo fmt --all` is harmless on a
   docs-only change; never bare `cargo`, never `--no-verify`.
5. Verify `git diff --stat origin/main...HEAD` lists exactly two files
   (the census doc + this plan).
6. Backlog issues autonomously for any out-of-scope findings (none
   expected — the chunk is a pure record).

## 5. Acceptance (from the dispatch plan §6)

The census gains the recorded posture (the window, its cause with the
merge.rs citation, the exit path, the edit-form posture with its test
names, the ruling citation: Decision 26.8, issue #1954,
2026-12-16); zero code diff. Scope ends at a clean, committed branch —
no push, no PR, no merge, no worktree removal (this compressed chunk
has no stage-3 session; the dispatcher owns the PR, the CI watch, and
teardown).
