# Board-Verb Undo Wave 1 — Dispatch Plan & Agent Prompts

- **Date**: 2026-11-28
- **Kind**: dispatch plan — three-stage agent prompts (planning →
  implementation → review) for the 3 chunks of wave-1 board-verb undo
  (the three mechanical same-verb inverses + `DeleteBoard` recovery +
  surfaces), per the operator's 2026-11-28 ruling (issues #357, #980).
  No code in this commit.
- **Origin**: design report
  `.artifacts/reports/2026-11-28-board-verb-undo-wave1-design-report.md`
  (§1 current state, §2 scope — normative, §3 risks, §4 operator
  decisions OD-1…OD-5, §5 sizes), UX journey plan
  `.artifacts/plans/2026-11-28-board-verb-undo-wave1-ux-journey-plan.md`
  (ACCEPTED by the operator, 2026-11-28;
  US-1…US-3, W-1…W-7, R-1…R-3), plus the operator's chunking
  decision implied by the ruling. Restore-family precedent:
  `.artifacts/plans/2026-11-18-state-restore-family-plan.md` D-3/D-5;
  undo architecture: `.artifacts/plans/2026-10-19-undo-architecture-design-plan.md` §3.
- **Status**: READY — the operator accepted the design round and the
  UX journey plan on 2026-11-28 (rulings: OD-1 (a), OD-2 (a),
  OD-3 **re-ask the confirm on redo** — overruling the report's
  original no-re-arm recommendation, OD-4 yes, OD-5 confirmed). All
  three chunks are dispatchable in order. Chunk 1 and 2 touch the same
  domain files (`undo.rs`, `journal.rs` tests) and are serial; chunk 3
  depends on both.

## 1. Chunks & ordering

| Chunk | Origin slice | Branch | Covers | UX coverage | Size |
|---|---|---|---|---|---|
| 1 | design §2.1 | `feat/board-edit-verb-undo` | `undo.rs` classification arms (2 matches) + 3 inverse-synthesis rows + watermark passthrough for `RenameBoard`/`SetBoardColor`/`SetBoardArchived`; re-pin the two ceremony-fence tests; no UI, no captions | US-1/S1–S3 (engine legs; toast rows W-3/W-4 are generic and render unchanged) | S |
| 2 | design §2.2, §3, OD-1/OD-2/OD-3 | `feat/board-delete-undo-recovery` | `DeleteBoard` → `PreImages`; composite inverse (board + stacks + tasks + labels + #900 rule-resurrects); pre-push op retraction + flush re-queue (OD-2); post-push unbound-restore posture + typed receipt fact (OD-1); redo re-arms the confirm ceremony — confirm re-deletes, cancel leaves the redo entry on the stack (OD-3, as ruled) | US-2/S2–S5 engine legs | M |
| 3 | design §2 (surfaces), OD-4; UX plan W-1/W-2 + journey tests | `feat/board-verb-undo-surfaces` | caption changes (BoardDelete/BoardArchive), journey-test file `board_verb_undo_journeys.rs` (W-3…W-7 + caption tests), CLI receipt tests, CHANGELOG + `docs/architecture.org` line | US-1, US-2, US-3 end-to-end; `scripts/ux-coverage.sh <plan> --gate` must exit 0 | S |

**Dependency graph**: 1 → 2 → 3, strictly serial (chunks 1 and 2 both
rewrite the same classifier/inverse-synthesis matches in
`crates/taskboard-domain/src/undo.rs`; chunk 3's journey tests need
both engines legs landed). No parallelism. Default dispatch order
1.1→1.2→1.3, then 2.x, then 3.x.

**Dispatch mechanics**: one agent session per prompt, in order
(N.1 → N.2 → N.3 within a chunk); never two agents share a worktree.
Every chunk works in `../taskboard-WT-<branch>` next to the project
root (AGENTS §8), branched off the then-current `main`, no PR ever
stacked. **Branch names are never reused after their PR lands**
(AGENTS §8, issue #415): a resume/second round of a chunk works on
`<branch>-v2` (or re-branches off the fetched `origin/main`), never on
the landed branch. Create worktrees with `git worktree add -b <branch>
../taskboard-WT-<branch>` (never `git worktree add <path> main`).
Disk hygiene: any agent creating or recreating a worktree runs
`scripts/worktree-doctor.sh` from the main checkout first — nonzero
exit stops the chunk; stage 3 removes the worktree as its final
handoff task.

**Shared execution model** (binding for every chunk):

**Long-command discipline** *(binding for every chunk, every stage;
full law: `docs/agent_dispatch.org`)*:

1. *The coverage trio never runs inside a subagent*: a stage-2/stage-3
   agent's gate is the pre-commit hooks (automatic) plus
   `scripts/run-quality-gates.sh cargo nextest run --workspace`
   (flock-safe, ~4–6 min; background + poll with useful work between
   polls if needed). The dispatcher runs the full AGENTS §10 suite in
   its own session between stage 2's landing and stage 3's ship; CI's
   Code Coverage check runs it authoritatively on the PR.
2. *Stage 3's scope ends at PR-open*: the stage-3 agent rebases,
   reviews, fixes, pushes, opens the PR, and reports — it does NOT
   watch CI. The dispatcher owns `gh pr checks --watch`, the
   `mergeStateStatus CLEAN` verification, teardown, and at-merge issue
   closures.
3. *Any command a subagent expects to exceed ~5 minutes runs
   backgrounded* with short interleaved polls and useful work between
   polls — and the agent commits all landed work BEFORE any wait.
   *Flock deferral (#879)*: when the gate lock is contended and no
   other useful work remains, never block — commit all landed work,
   report "gate deferred: lock held by <holder>", and end the stage;
   the dispatcher runs the gate.
4. *Stage prompts restate this discipline verbatim* (an agent that
   must find it in another file will not carry it).
5. *Dispatcher stage-exit verification*: before dispatching stage N+1,
   the dispatcher verifies stage N's landed state in the worktree
   (commits present, tree clean, gate evidence re-runnable). A stalled
   or quota-cut stage is completed from its landed commits or resumed
   with a state-check message — never re-dispatched blind.
6. *Resource law (concurrency cap + memory gate)*: at most **3
   concurrent work-performing agents per box**, staggered ≥3 minutes
   apart; the **dispatcher's full §10 suite counts as ONE slot**; any
   real build (>~1 min) and the pre-commit hook's clippy step route
   through `scripts/memory-gate.sh`; the full §10 suite keeps
   `scripts/run-quality-gates.sh`. Gate deferral follows item 3.

0. **Every stage, every agent**: out-of-scope findings become
   `backlog:` GitHub issues (or comments on existing ones) the moment
   they are discovered, without asking (AGENTS §7 standing
   authorization). "No push / no PR" governs git refs only — never
   issues.

1. **Stage 1 — planning agent**: creates the worktree
   `../taskboard-WT-<branch>` on a new branch off the current `main`,
   writes the TDD-first plan at
   `.artifacts/plans/<today>-<topic>-plan.md` in the house `[Plan]`
   style, resolving every open question with a recorded decision,
   commits it (`docs(plan): …`). No implementation, no push. Origin
   sections marked normative are binding; deviations need a recorded
   reason.
2. **Stage 2 — implementation agent**: continues in that worktree
   (recreates it on the branch if missing), implements per the
   approved plan, TDD, every commit standalone (rebase-merge hygiene),
   fast gate green per the long-command discipline above (the
   dispatcher owns the full suite). When the origin cites a UX journey
   plan: implement exactly the wiring inventory rows this chunk
   claims, embed journey-step tokens in test names, and run
   `scripts/ux-coverage.sh <plan> --gate` before reporting done
   (MISSING on a claimed row is not done). Does **not** push or open a
   PR. Reports deviations.
3. **Stage 3 — review agent**: **begins by rebasing onto `main`**
   (`git fetch origin --prune`, rebase onto `origin/main` — AGENTS §8
   rebase dance; push `--force-with-lease` if history was rewritten) —
   then reviews the entire branch diff versus the **post-rebase** base
   against the chunk's acceptance criteria + AGENTS rules **plus the
   code-quality mandate below**, re-runs the fast gate, implements
   fixes on the branch (amend/reword, never duplicate-subject fixups).
   **Its scope ends at PR-open**: push the branch, open the PR to
   `main` with `gh`, and report the URL — the *dispatcher* owns
   `gh pr checks --watch`, `mergeStateStatus CLEAN` verification, the
   teardown (`git -C /home/viktoria/src/taskboard worktree remove
   --force ../taskboard-WT-<branch>`, absolute anchor, confirm via
   `git worktree list`), and at-merge issue closures. When the origin
   cites a UX journey plan (chunk 3), stage 3 additionally carries the
   **UX completeness mandate**: re-run
   `scripts/ux-coverage.sh <plan> --gate`; then execute the walkthrough
   protocol (docs/ux_planning.org) over every P1 story — the four
   walkthrough questions per step with evidence, then the
   six-heuristic pass over touched surfaces; BLOCKER/MAJOR findings
   are fixed on the branch, MINOR findings become backlog issues.
   Reports a verdict. Never merges; never touches `main`.

**Code-quality mandate** (stage 3, every chunk): beyond functional
review, evaluate (a) code quality: naming, comment discipline
(comments state constraints, not narration), idiomatic use of the
approved stack, no dead code or speculative generality, test quality
per AGENTS §5; (b) the Single Responsibility Principle: the crate-role
boundaries of AGENTS §2 are the SRP line — a boundary violation is an
SRP violation; (c) a single level of abstraction per function body: a
function either orchestrates named operations or works in primitive
data, never mixes. Findings are fixed on the branch like any other
finding.

## 2. Chunk 1 — mechanical board-edit inverses (`feat/board-edit-verb-undo`)

- **Covers**: design §2.1 (normative): reclassify `RenameBoard`,
  `SetBoardColor`, `SetBoardArchived` from the board arm at
  `crates/taskboard-domain/src/undo.rs:635-648` to the
  `journaled_pre_images` arm, shrink the lockstep arm at
  `undo.rs:1702-1712` accordingly, add three inverse-synthesis rows
  (same-verb inverse from `PreImage::Board`), watermark passthrough.
  Non-goals: no `DeleteBoard`, no captions/UI, no CLI changes, no
  reason-enum change (`BoardCeremony` stays live for the remaining six).
- **Tests that pin the `BoardCeremony` classification — re-pin, never
  weaken**:
  - `board_ceremony_commands_never_journal_pre_images`
    (`crates/taskboard-domain/src/undo/tests.rs:3607`) — remove the
    three verbs from the ceremony list; the remaining six must keep
    asserting `NotUndoable(BoardCeremony)` unchanged.
  - `scoped_undo_on_a_not_undoable_head_still_names_the_reason`
    (`crates/taskboard-domain/src/undo/tests.rs`, ~line 3704) — its
    fixture uses `RenameBoard` as the not-undoable head; switch the
    fixture to a still-fenced verb (`ResetBoard`) — the assertion
    shape stays.
  - `the_not_undoable_reason_kinds_are_the_adr_0019_discriminators`
    and `the_detail_carrying_variants_keep_their_detail`
    (`crates/taskboard-app/src/commands/mod.rs`, ~line 3416–3440) must
    pass **unchanged**.
- **Acceptance**: red→green: new tests
  `undo_of_rename_board_restores_title_and_clocks`,
  `undo_of_set_board_color_restores_color`,
  `undo_of_set_board_archived_restores_flag`,
  `board_edit_undo_refuses_on_newer_foreign_write` (watermark), plus a
  redo round-trip; legacy-entry compatibility test (an entry recorded
  as `NotUndoable(BoardCeremony)` keeps refusing); fast gate green;
  the pre-commit hooks pass.

**Prompt 1.1 (planning):**

```text
You are the stage-1 PLANNING agent for chunk 1 of the board-verb undo wave 1 ("mechanical board-edit inverses", branch feat/board-edit-verb-undo) in the taskboard repo at /home/viktoria/src/taskboard.

1. Read AGENTS.md, then the design report .artifacts/reports/2026-11-28-board-verb-undo-wave1-design-report.md §1/§2.1/§3 (normative), the UX journey plan .artifacts/plans/2026-11-28-board-verb-undo-wave1-ux-journey-plan.md (US-1, W-3/W-4), and the dispatch plan .artifacts/plans/2026-11-28-board-verb-undo-wave1-dispatch-plan.md §1/§2.
2. Read the seams you will extend: crates/taskboard-domain/src/undo.rs (classification arm ~635-648, inverse-class lockstep ~1702-1712, synthesize_undo catalogue, the UpdateTask-class watermark passthrough), crates/taskboard-domain/src/journal.rs (PreImage::Board, UndoWatermark), and the tests you must not weaken: undo/tests.rs board_ceremony_commands_never_journal_pre_images (re-pin: shrink the ceremony list, keep the remaining six assertions verbatim) and scoped_undo_on_a_not_undoable_head_still_names_the_reason (re-pin: fixture verb swaps to ResetBoard), plus taskboard-app/src/commands/mod.rs ADR-0019 discriminator tests which must pass unchanged.
3. Run scripts/worktree-doctor.sh from /home/viktoria/src/taskboard first (nonzero exit = STOP and report), then create the worktree: git worktree add -b feat/board-edit-verb-undo ../taskboard-WT-feat-board-edit-verb-undo (never without -b, never on main).
4. Write a TDD-first plan at .artifacts/plans/<today>-board-edit-verb-undo-plan.md settling: the exact inverse-synthesis row shapes (same-verb inverse from PreImage::Board; value = before's field), watermark check placement, the legacy NotUndoable(BoardCeremony) entry compat test, and the full test catalogue (named in the dispatch plan §2 acceptance). Resolve every open question with a recorded decision; deviations from the origin need a recorded reason.
5. Commit it as: docs(plan): chunk-1 plan for the mechanical board-edit verb inverses. Do not implement; do not push.
6. Backlog issues: open/comment on `backlog:` GitHub issues autonomously for any out-of-scope finding (AGENTS §7 standing authorization); list issue numbers in your report.

Report: plan path, decisions, risks, estimated diff size.
```

**Prompt 1.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk 1 of the board-verb undo wave 1 ("mechanical board-edit inverses", branch feat/board-edit-verb-undo).

1. Read AGENTS.md, the design report §2.1 (normative), the dispatch plan §1/§2, and the stage-1 plan in the worktree ../taskboard-WT-feat-board-edit-verb-undo (recreate it on that branch if missing).
2. Implement exactly per the approved plan, TDD (red→green per named test in dispatch plan §2 acceptance), every commit standalone. Hard rules: SPDX headers on new files; #![forbid(unsafe_code)] holds (domain crate); no tokio::time::sleep in tests; no text assertions (typed outcomes only); the exhaustive match lockstep means both matches in undo.rs change in the same commit.
3. Run the fast gate: scripts/run-quality-gates.sh cargo nextest run --workspace (background + poll; flock deferral per the long-command discipline: commit all landed work, report "gate deferred: lock held by <holder>", end the stage). Any build routes through scripts/memory-gate.sh.
4. Do not touch backlog issue #357/#980 closures — the dispatcher owns at-merge closures.
5. No push, no PR — shipping is stage 3's last task. Never push to or merge main.
6. Backlog issues autonomously for out-of-scope findings; list numbers.

Report: per-gate results, any deviation from the plan and why.
```

**Prompt 1.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk 1 of the board-verb undo wave 1 (branch feat/board-edit-verb-undo).

1. Read AGENTS.md, the design report §2.1/§3, the dispatch plan §1/§2 (the code-quality mandate applies to you), and the stage-1 plan; then review the full branch diff (git diff main...HEAD) in ../taskboard-WT-feat-board-edit-verb-undo after rebasing onto origin/main (rebase dance; --force-with-lease if rewritten).
2. Functional focus (chunk-specific traps): (a) the two ceremony-fence re-pins must be re-pins, not weakenings — the remaining six verbs still assert NotUndoable(BoardCeremony) verbatim; (b) legacy persisted entries recorded as NotUndoable(BoardCeremony) for these three verbs must still decode and refuse (the no-migration law); (c) the inverse carries the pre-image's clocks verbatim (no re-stamp — the D-3 law); (d) no wildcard in either exhaustive match.
3. Code-quality mandate: (verbatim from §1 of this dispatch plan).
4. Re-run the fast gate yourself (scripts/run-quality-gates.sh cargo nextest run --workspace); any failure is a finding.
5. Fix every issue directly on the branch (amend/reword — no duplicate-subject fixups).
6. Ship: push the branch, open the PR to main with gh (Refs #357), then report the URL — do NOT watch CI; the dispatcher owns checks, teardown and at-merge closures. Never merge; never touch main.
7. Backlog issues autonomously; list numbers.
8. Teardown: from the project root, git -C /home/viktoria/src/taskboard worktree remove --force ../taskboard-WT-feat-board-edit-verb-undo; confirm via git worktree list.

Report: verdict, findings, fixes, PR URL, worktree-removed confirmation.
```

## 3. Chunk 2 — DeleteBoard recovery (`feat/board-delete-undo-recovery`)

- **Covers**: design §2.2 + §3 (normative), OD-1/OD-2/OD-3 as accepted
  (or amended) by the operator: reclassify `DeleteBoard` to
  `journaled_pre_images`; composite inverse batch (board, stacks,
  tasks, labels un-tombstoned from pre-images; #900 verbatim
  rule-resurrects action-level appended **after** the task restores —
  the ordering is load-bearing for the rule guards); pre-push undo
  retracts the queued `LocalOp::DeleteBoard` op and re-queues one
  `FlushBoardAppData(board)` (OD-2 — cancelled child ops stay
  cancelled); post-push undo restores locally, board unbound, typed
  receipt fact (OD-1); redo **re-arms the `BoardDelete` confirm
  ceremony** (OD-3, as ruled): confirm → the cascade re-runs and the
  redo pointer advances; cancel → nothing dispatched and the redo
  entry stays on the stack. Non-goals: no remote resurrection attempt
  (recreate-and-push-into is #1618, not this wave), no new
  StateCommand, no retention knob, no caption changes (chunk 3).
- **Re-pin, never weaken**: the shrinking
  `board_ceremony_commands_never_journal_pre_images` list loses
  `DeleteBoard` in this chunk (chunk 1 already shrank it once —
  merge-order aware).
- **Acceptance**: red→green: `undo_of_delete_board_restores_subtree_pre_push`
  (board/stacks/tasks/labels live with pre-delete values, rules
  resurrected, delete op retracted, flush re-queued),
  `undo_of_pushed_delete_board_restores_unbound` (typed unbound fact),
  `redo_of_undone_delete_board_re_arms_the_confirm` (confirm exit:
  cascade re-runs, redo pointer advances; cancel exit: nothing
  dispatched, the entry stays on the stack),
  `delete_board_undo_refuses_on_newer_foreign_board_write` (watermark),
  proptest inverse round-trip (delete → undo → equal → redo → equal),
  legacy-entry compat test; fast gate green.

**Prompt 2.1 (planning):**

```text
You are the stage-1 PLANNING agent for chunk 2 of the board-verb undo wave 1 ("DeleteBoard recovery", branch feat/board-delete-undo-recovery) in the taskboard repo at /home/viktoria/src/taskboard.

1. Read AGENTS.md, then the design report .artifacts/reports/2026-11-28-board-verb-undo-wave1-design-report.md §1/§2.2/§3/§4 OD-1..OD-3 (normative — the operator's accepted wording binds; amendments recorded in the round PR override), the state-restore-family plan .artifacts/plans/2026-11-18-state-restore-family-plan.md D-3/D-5 (the rule-resurrect and composite-inverse precedent), the DeletedStack composite (D-3.2) in the C8 plan .artifacts/plans/2026-11-17-state-restore-stack-plan.md, and the dispatch plan §1/§3.
2. Read the seams: crates/taskboard-domain/src/command.rs DeleteBoard handler (~2121-2214: cascade, FailOp sweep, single wire intent), undo.rs (synthesize_undo, the DeletedStack composite to copy, the rule-resurrect action-level append from #900), journal.rs (PreImage::ReminderRule — already captured for DeleteBoard cascades; no new variant), and the push semantics: taskboard-sync-nextcloud push_exec execute.rs DeleteBoard arm (~129-145) + the R9c binding-clear law in the delete handler comment. Tests you must not weaken: the chunk-1-shrunk board_ceremony_commands_never_journal_pre_images (now loses DeleteBoard), plus every DeleteStack composite-restore test as the shape precedent.
3. Run scripts/worktree-doctor.sh from /home/viktoria/src/taskboard (nonzero = STOP and report), then git worktree add -b feat/board-delete-undo-recovery ../taskboard-WT-feat-board-delete-undo-recovery off the current main. If chunk 1's PR has not landed yet, STOP and report — this chunk is serial after chunk 1.
4. Write the TDD-first plan at .artifacts/plans/<today>-board-delete-undo-recovery-plan.md settling: the composite batch's row order (tasks before rules — load-bearing), the pre-push retraction mechanics (which op ids are retracted vs left cancelled; the FlushBoardAppData re-queue), the post-push unbound posture (how the receipt fact is typed — new outcome field vs existing UndoLabel machinery), the watermark guard set for the board entity, and the named test catalogue from dispatch plan §3 acceptance. Resolve every open question with a recorded decision; deviations need a recorded reason.
5. Commit as: docs(plan): chunk-2 plan for the DeleteBoard recovery path. No implementation; no push.
6. Backlog issues autonomously; list numbers.

Report: plan path, decisions, risks, estimated diff size.
```

**Prompt 2.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk 2 of the board-verb undo wave 1 ("DeleteBoard recovery", branch feat/board-delete-undo-recovery).

1. Read AGENTS.md, the design report §2.2/§3/§4 OD-1..OD-3 (normative), the dispatch plan §1/§3, and the stage-1 plan in ../taskboard-WT-feat-board-delete-undo-recovery (recreate on branch if missing).
2. Implement exactly per the approved plan, TDD (red→green per dispatch plan §3 acceptance), every commit standalone. Hard rules: no new PreImage variant; tasks restore before rules in the composite batch (the #900 guard ordering is load-bearing); no remote write is ever planned by a post-push delete-undo (the unbound board plans nothing); no sleeps in tests; typed outcomes only.
3. Fast gate per the long-command discipline: scripts/run-quality-gates.sh cargo nextest run --workspace, background + poll, flock deferral on contention (commit first, report the holder, end the stage). Builds through scripts/memory-gate.sh.
4. Do not close #980 — dispatcher owns at-merge closures.
5. No push, no PR. Never push to or merge main.
6. Backlog issues autonomously; list numbers.

Report: per-gate results, deviations and why.
```

**Prompt 2.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk 2 of the board-verb undo wave 1 (branch feat/board-delete-undo-recovery).

1. Read AGENTS.md, the design report §2.2/§3/§4, the dispatch plan §1/§3 (the code-quality mandate applies to you), and the stage-1 plan; review the full branch diff in ../taskboard-WT-feat-board-delete-undo-recovery after rebasing onto origin/main.
2. Functional focus (chunk-specific traps): (a) the composite batch is all-or-nothing under the existing watermark — partial application is the #1 failure shape; (b) task-restore-before-rule-resurrect ordering is load-bearing (the #900 divergence guard's owner must exist); (c) a post-push undo must plan zero remote ops — grep the diff for any LocalOp enqueue reachable from the unbound-restore path; (d) the pre-push retraction must not resurrect FailOp'd child ops (OD-2); (e) redo RE-ARMS the BoardDelete ceremony (OD-3, as ruled): the confirm exit re-deletes and advances the redo pointer, the cancel exit dispatches nothing and leaves the entry on the redo stack — the forward ceremony confirm itself is unchanged; (f) the proptest round-trip must assert exact state equality both ways.
3. Code-quality mandate: (verbatim from §1).
4. Re-run the fast gate yourself; any failure is a finding.
5. Fix on the branch (amend/reword).
6. Ship: push, open the PR with gh (Refs #357, #980), report the URL — do NOT watch CI; dispatcher owns checks/teardown/at-merge closures. Never merge; never touch main.
7. Backlog issues autonomously; list numbers.
8. Teardown: git -C /home/viktoria/src/taskboard worktree remove --force ../taskboard-WT-feat-board-delete-undo-recovery; confirm via git worktree list.

Report: verdict, findings, fixes, PR URL, worktree-removed confirmation.
```

## 4. Chunk 3 — surfaces, captions, journey tests (`feat/board-verb-undo-surfaces`)

- **Covers**: UX plan W-1/W-2 caption deltas (OD-4 facts), the new
  journey-test file
  `crates/taskboard-ui-slint/tests/journeys/board_verb_undo_journeys.rs`
  (W-3…W-7 step-token-named tests + the two caption presentation
  tests), CLI receipt tests for the new undoable verbs (typed,
  `--json` discriminators unchanged), CHANGELOG entry and the one
  `docs/architecture.org` line. Non-goals: no new ActionIds, no new
  StateCommands, no kiosk-specific affordance (R-1), no per-board undo
  row (R-2), no consent-strip undo affordance (R-3).
- **Acceptance**: `scripts/ux-coverage.sh
  .artifacts/plans/2026-11-28-board-verb-undo-wave1-ux-journey-plan.md
  --gate` exits 0 (all ten step rows FOUND); caption tests assert
  typed fields/flags, never label text; the board-ceremonies journey
  suite passes unchanged except where a caption fact legitimately
  changed (OD-4); fast gate green.

**Prompt 3.1 (planning):**

```text
You are the stage-1 PLANNING agent for chunk 3 of the board-verb undo wave 1 ("surfaces, captions, journey tests", branch feat/board-verb-undo-surfaces) in the taskboard repo at /home/viktoria/src/taskboard.

1. Read AGENTS.md, the UX journey plan .artifacts/plans/2026-11-28-board-verb-undo-wave1-ux-journey-plan.md (ACCEPTED by now; US-1..US-3, W-1..W-7, R-1..R-3 are binding), the design report §2 (surfaces consequences) and §4 OD-4, and the dispatch plan §1/§4.
2. Read the seams: crates/taskboard-ui-slint/src/actions.rs (BoardDelete ~1562, BoardArchive ~1576 entries and the r1-erratum caption law), src/level_state.rs (toast row source), tests/journeys/undo_family_restore_clear_surfaces_journeys.rs and tests/journeys/board_ceremonies_journeys.rs (the caption-test house style to copy), crates/taskboard-app/src/commands (CLI undo receipts).
3. Run scripts/worktree-doctor.sh from /home/viktoria/src/taskboard (nonzero = STOP and report), then git worktree add -b feat/board-verb-undo-surfaces ../taskboard-WT-feat-board-verb-undo-surfaces off current main. If chunk 2's PR has not landed, STOP and report — serial after chunk 2.
4. Write the TDD-first plan at .artifacts/plans/<today>-board-verb-undo-surfaces-plan.md: the exact caption fact fields (typed, per OD-4), the journey-test catalogue mapping W-3..W-7 rows to the ten step-token tests, the CLI receipt assertions, and the CHANGELOG/architecture.org edits.
5. Commit as: docs(plan): chunk-3 plan for board-verb undo surfaces. No implementation; no push.
6. Backlog issues autonomously; list numbers.

Report: plan path, decisions, risks, estimated diff size.
```

**Prompt 3.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk 3 of the board-verb undo wave 1 (branch feat/board-verb-undo-surfaces).

1. Read AGENTS.md, the UX journey plan (US/W/R ids binding), the dispatch plan §1/§4, and the stage-1 plan in ../taskboard-WT-feat-board-verb-undo-surfaces (recreate on branch if missing).
2. Implement exactly the W-1..W-7 rows this chunk claims, embedding journey-step tokens in test names (us1_s1_..., us2_s4_..., etc.); every commit standalone. Hard rules: no text assertions in tests (typed fields/flags); kiosk posture unchanged (R-1); no new commands or ActionIds.
3. Run scripts/ux-coverage.sh .artifacts/plans/2026-11-28-board-verb-undo-wave1-ux-journey-plan.md --gate — it must exit 0 (MISSING on a claimed row is not done) — plus the fast gate per the long-command discipline (run-quality-gates.sh wrapper, background + poll, flock deferral on contention). Builds through scripts/memory-gate.sh.
4. Do not close #357/#980 — dispatcher owns at-merge closures.
5. No push, no PR. Never push to or merge main.
6. Backlog issues autonomously; list numbers.

Report: gate outputs (both), deviations and why.
```

**Prompt 3.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk 3 of the board-verb undo wave 1 (branch feat/board-verb-undo-surfaces).

1. Read AGENTS.md, the UX journey plan, the design report §4 OD-4, the dispatch plan §1/§4 (the code-quality mandate AND the UX completeness mandate apply to you), and the stage-1 plan; review the full branch diff in ../taskboard-WT-feat-board-verb-undo-surfaces after rebasing onto origin/main.
2. Functional focus: (a) captions assert through typed fields, never label text — grep the new tests for string literals under assert; (b) the deleted-undo toast row for the pushed case carries the unbound-restore typed fact (OD-1) visibly on both the toast and CLI receipt paths; (c) the remaining six fenced verbs' captions still say not-undoable where they did before (no over-broad copy change); (d) R-1/R-2/R-3 absences hold (no kiosk delta, no per-board row, no strip affordance).
3. Code-quality mandate: (verbatim from §1).
4. UX completeness mandate: re-run scripts/ux-coverage.sh <plan> --gate (must exit 0); execute the walkthrough protocol (docs/ux_planning.org) over US-1 and US-2 (the P1 stories) — four walkthrough questions per step with evidence, then the six-heuristic pass over the touched surfaces; BLOCKER/MAJOR fixed on the branch, MINOR become backlog issues.
5. Re-run the fast gate yourself; any failure is a finding.
6. Fix on the branch (amend/reword).
7. Ship: push, open the PR with gh (Refs #357, #980), report the URL — do NOT watch CI; dispatcher owns checks/teardown/at-merge closures. Never merge; never touch main.
8. Backlog issues autonomously; list numbers.
9. Teardown: git -C /home/viktoria/src/taskboard worktree remove --force ../taskboard-WT-feat-board-verb-undo-surfaces; confirm via git worktree list.

Report: verdict (including walkthrough), findings, fixes, PR URL, worktree-removed confirmation.
```

## 5. Completion bookkeeping

- #357 closes at the merge of chunk 3 (dispatcher, at-merge): the
  wave-1 verbs are undoable; the still-fenced six remain recorded in
  the design report §2.3 (the issue's ceremony-defense law survives as
  the surviving fence, noted in the closing comment).
- #980 closes at the same merge: the cascade's captured
  `PreImage::ReminderRule` pre-images become consultable via the
  DeleteBoard undo.
- #356's undo-v2 task list gains a checked entry for the wave-1 board
  slice; `CreateBoard` undo stays recorded as restore-planner-wave
  work (design §2.3 / OD-5) — annotated, not closed.
- **Deliberately not dispatched here**: the six still-fenced board
  verbs; `CreateBoard` undo (rides the #356 restore planner); remote
  trash integration; retention configuration.
- Follow-up: after chunk 3 lands, #355 (per-board undo line scoping)
  consumes the board-tagged entries with no further domain work.
