# [Plan] Decision 26 ruling wave — Dispatch Plan & Agent Prompts

- **Date**: 2026-12-17
- **Kind**: dispatch plan — three-stage agent prompts (planning →
  implementation → review) for the 11 ruled backlog issues of the
  2026-12-16 operator ruling wave ("Decision 26" + Decision 27). No
  code in this commit.
- **Origin**: the operator rulings of 2026-12-16, recorded as dated
  comments on each issue (`gh issue view N -R D4id4los/taskboard
  --comments`, "Operator ruling 2026-12-16"); the verified premises
  and options live in
  `.artifacts/reports/2026-12-16-design-batch-needs-design-rulings-report.md`
  (on branch `design/batch-needs-design-rulings-2026-12-16`, PR #1987)
  and the sheet
  `.artifacts/reports/2026-12-16-design-batch-needs-design-mockups.html`.
  The five user-visible chunks carry accepted UX journey plans written
  for this wave (cited per chunk below). The rulings are FINAL — the
  chunks do not re-open any choice; two overrule the planner's
  recommendation (#1952 → FIX not document; #1879 → ATTACH sidecars
  not document).
- **Status**: READY — all eleven chunks are dispatchable now. No chunk
  is gated on a merge or a human decision at dispatch time; the GUI
  chunks (6, 7, 8, 9, 10) are **MERGE-HELD** (the PRs are opened, but
  the dispatcher holds the merge until the operator reviews renders of
  the real widget — see §13). Deliberately **not** dispatched here:
  the group-C items #1924 (deferred to the #138 design round) and
  #1928 (needs its own design round + UX journey plan first), and the
  #1853 close proposal — all outside this wave's eleven.

## 1. Chunks & ordering

| Chunk | Origin slice | Branch | Covers | UX coverage | Size |
|---|---|---|---|---|---|
| 1 | Q-1952 / Decision 26.2 (#1952) | `fix/journal-root-redo` | `taskboard-domain/src/undo.rs` (`plan_redo`) + `journal.rs` (`UndoView::derive`): redo of a journal-root entry works when the head is `None`; no UI change | n/a — no surface delta | S |
| 2 | Q-1857 / Decision 26.10 (#1857) | `fix/notification-fallback-mask` | `adapter/sync.rs` Unhandled arm: the notification grammar's fallback defers to mask-headed chains; one keymap test + D-N1 doc line | n/a — key-routing fix, no new verb (a behaviour correction, not a capability) | S |
| 3 | Q-1825 / Decision 27 (#1825) | `test/overlay-inventory-dialog-rows` | `tests/inventory/overlay_host_stacking_inventory.rs` gains the ExclusiveByMask rows (export-dialog, habit-history × menu-host/undo-picker; pause/setter × dialog); B3 table errata; zero behaviour change | n/a — test inventory only | S |
| 4 | Q-1880 / Decision 26.3 (#1880) | `chore/slint-probe-text-lint` | `scripts/check_slint_tokens.py` warning-class rule for bare `Text {` in probe `.slint` files, doc note folded into the lint message; `docs/testing_strategy.org` line | n/a — tooling | S |
| 5 | Q-1954 / Decision 26.8 (#1954) | `docs/habit-vanish-board-census` | `docs/ux-surface-census.org` records the accepted one-sync-cycle window for habits whose board vanished | n/a — census record only | S |
| 6 | Q-1968 / Decision 26.1 (#1968) | `feat/habit-move-dropdown-rule` | `presentation.rs::habit_edit_board_projection` + the habit edit Board row: offer rule, status-suffixed closed field, active-only options | `.artifacts/plans/2026-12-17-rulings-wave-1-habit-move-dropdown-ux-plan.md` (US-1, US-2; W-1–W-7; R-1, R-2) | M |
| 7 | Q-1902 / Decision 26.6 (#1902) | `fix/dead-band-right-press` | `anchored-overlay.slint` + `child-overlay-panel.slint` dead bands gain the right-button-down half routed to `child-dismissed` | `.artifacts/plans/2026-12-17-rulings-wave-1-dead-band-right-press-ux-plan.md` (US-1; W-1–W-4; R-1, R-2) | M |
| 8 | Q-1893 / Decision 26.5 (#1893) | `feat/alarm-window-task-rules` | `alarm_window_rows` drops the anchor leg; the alarm window gains task-anchored rows with Done/Mute | `.artifacts/plans/2026-12-17-rulings-wave-1-alarm-task-rules-ux-plan.md` (US-1; W-1–W-4; R-1, R-2) | M |
| 9 | Q-1926 / Decision 26.7 (#1926) | `feat/activation-key-yield-toolbar` | the key-root capture yields Return/Space to a focused activation stop — piloted on the toolbar; `docs/architecture.org` §5.1 amended | `.artifacts/plans/2026-12-17-rulings-wave-1-activation-key-yield-ux-plan.md` (US-1; W-1–W-3; R-1, R-2) | M |
| 10 | Q-1867 / Decision 26.4 (#1867) | `feat/textbutton-resting-border` | `text-button.slint` `border-thickness()` normal-size arm paints always; broad golden re-baseline with the cause named per golden | `.artifacts/plans/2026-12-17-rulings-wave-1-button-border-ux-plan.md` (US-1; W-1; R-1, R-2) | M |
| 11 | Q-1879 / Decision 26.11 (#1879) | `feat/legacy-golden-geometry-sidecars` | the atlas binary re-mounts the highest-value legacy golden families' fixtures and mints `<stem>.geometry.toml` sidecars; no PNG re-baseline | n/a — tooling/golden metadata, no surface delta | M |

**Dependency graph**: chunks 1–5 are order-independent (off `main`,
disjoint files) and may run concurrently. In round 2, chunks 6 and 8
both edit `crates/taskboard-ui-slint/src/presentation.rs` — dispatch
them serially (6 before 8, or rebase 8 onto the landed 6) to keep the
mutation-accept-list renumbering in one direction; chunks 7, 9, 10, 11
are disjoint from everything else and may run concurrently with them
(subject to the ≤3-concurrent-agents cap, docs/agent_dispatch.org §2).
Chunk 11's fixture remounts are independent of the GUI chunks, but if
any GUI chunk lands first and changes a rendered surface (10 does),
11 should rebase first so its sidecars describe the landed pixels.
Default order: 1 → 2 → 3 → 4 → 5 in parallel, then 6 → 8 serially with
7, 9, 10, 11 interleaved under the concurrency cap.

**Dispatch mechanics**: one agent session per prompt, in order
(N.1 → N.2 → N.3 within a chunk); independent chunks may run
concurrently as separate sessions; never two agents share a
worktree. Every chunk works in `../taskboard-WT-<branch>` next to the
project root (AGENTS §8), branched off the then-current `main`,
no PR ever stacked. **Branch names are never reused after their PR
lands** (AGENTS §8, issue #415): a resume/second round of a chunk
works on `<branch>-v2` (or re-branches off the fetched `origin/main`),
never on the landed branch — the doctor treats any worktree whose
`HEAD` is fully contained in `origin/main` as disposable. Create
worktrees with `git worktree add -b <branch> ../taskboard-WT-<branch>
origin/main` (explicit fetched start point, #1185; flat path suffix,
slashes replaced with `-`), never `git worktree add <path> main`.
Disk hygiene (AGENTS §8 worktree lifecycle): any agent creating or
recreating a worktree runs `scripts/worktree-doctor.sh` from the main
checkout first — nonzero exit (a resource floor is breached) stops the
chunk; the DISPATCHER removes the worktree at teardown (the dispatcher
owns teardown; a stage-3 agent never removes it), and the branch
target dir under `/var/tmp/taskboard-target/` survives teardown.

**Pre-warm (operator ruling 2026-12-07)**: right after `git worktree
add`, before spawning the stage-2 agent, the dispatcher pays the cold
compile:
`CARGO_TARGET_DIR=$(scripts/target-dir-for-branch.sh <branch>)
scripts/memory-gate.sh cargo nextest run --workspace --no-run` from the
new worktree — held through the gate lock, never overlapping another
heavy command. The agent then starts on a warm dir.

**Shared execution model** (binding for every chunk):

**Long-command discipline** *(binding for every chunk, every stage;
full law: `docs/agent_dispatch.org` §2)*:

1. *The coverage trio never runs inside a subagent*: a stage-2/stage-3
   agent's gate is the pre-commit hooks (automatic) plus
   `scripts/run-quality-gates.sh cargo nextest run --workspace`
   (flock-safe, ~4–6 min; background + poll with useful work between
   polls if needed). The dispatcher runs the full AGENTS §10 suite in
   its own session between stage 2's landing and stage 3's ship; CI's
   Code Coverage check runs it authoritatively on the PR.
2. *Stage 3's scope ends at PR-open*: the stage-3 agent rebases,
   reviews, fixes, pushes, opens the PR, and reports — it does NOT
   watch CI. The dispatcher owns `gh pr checks --watch` (via
   `scripts/pr-watch.sh wait`), the `mergeStateStatus CLEAN`
   verification, teardown, at-merge issue closures — and the merge
   holds of §13.
3. *Any command a subagent expects to exceed ~5 minutes runs
   backgrounded* with short interleaved polls and useful work between
   polls — and the agent commits all landed work BEFORE any wait.
   *Flock deferral (#879)*: when the gate lock is contended and no
   other useful work remains, never block — commit all landed work,
   report "gate deferred: lock held by <holder>", and end the stage;
   the dispatcher runs the gate.
4. *Stage prompts restate this discipline verbatim* (each prompt below
   carries the LONG-COMMAND DISCIPLINE block).
5. *Dispatcher stage-exit verification*: before dispatching stage N+1,
   the dispatcher verifies stage N's landed state in the worktree
   (commits present, tree clean, gate evidence re-runnable). A stalled
   or quota-cut stage is completed from its landed commits or resumed
   with a state-check message — never re-dispatched blind.
6. *Resource law*: at most **3 concurrent work-performing agents per
   box**, staggered ≥3 minutes apart; the dispatcher's full §10 suite
   counts as ONE slot; `memory-gate.sh --status` pressure ⇒ zero-agent
   window. Every cargo invocation routes through
   `scripts/memory-gate.sh <command>`. *Mutations only in dedicated
   mutation work* (operator ruling 2026-12-16): stage-2 and stage-3
   agents never run `cargo mutants` — a chunk's mutation note (§12)
   is a hand-off note only.

0. **Every stage, every agent**: out-of-scope findings become
   `backlog:` GitHub issues (or comments on existing ones) the moment
   they are discovered, without asking (AGENTS §7 standing
   authorization); GitHub actions never leave `D4id4los/taskboard`
   (#778). "No push / no PR" governs git refs only — never issues.

1. **Stage 1 — planning agent**: creates the worktree (doctor first),
   writes the TDD-first plan at
   `.artifacts/plans/<today>-<topic>-plan.md` in the house `[Plan]`
   style, resolving every open question with a recorded decision,
   commits it (`docs(plan): …`). No implementation, no push. Origin
   sections marked normative are binding; deviations need a recorded
   reason.
2. **Stage 2 — implementation agent**: continues in that worktree
   (recreates it on the branch if missing; `<branch>-v2` if the PR
   landed), executes per the approved plan — TDD, every commit
   standalone (rebase-merge hygiene), fast gate green per the
   discipline above. When the chunk cites a UX journey plan: implement
   exactly the wiring inventory rows the chunk claims, embed
   journey-step tokens in test names, and run
   `scripts/ux-coverage.sh <plan> --gate --root .` before reporting
   done (MISSING on a claimed row is not done). Does **not** push or
   open a PR. Reports deviations.
3. **Stage 3 — review agent**: **begins by rebasing onto `main`** —
   `git fetch origin --prune`, rebase onto `origin/main` (drop
   already-merged duplicate commits; resolve only real conflicts),
   push `--force-with-lease` if history was rewritten — then reviews
   the entire post-rebase branch diff against the chunk's acceptance
   criteria + AGENTS rules plus the code-quality mandate (§1.4 below),
   re-runs the fast gate, implements fixes on the branch (amend/reword,
   never duplicate-subject fixups). **Scope ends at PR-open**: push,
   open the PR with `gh`, report the URL — no CI watch, no teardown.
   When the chunk cites a UX journey plan, stage 3 additionally carries
   the **UX completeness mandate**: re-run
   `scripts/ux-coverage.sh <plan> --gate --root .`; then execute the
   walkthrough protocol (docs/ux_planning.org) over every P1 story —
   the four walkthrough questions per step with evidence, then the
   six-heuristic pass over touched surfaces; BLOCKER/MAJOR findings are
   fixed on the branch, MINOR findings become backlog issues. Reports
   a verdict. Never merges; never touches `main`.

**Code-quality mandate** (stage 3, every implementation chunk):
beyond functional review, evaluate (a) code quality: naming, comment
discipline (comments state constraints, not narration), idiomatic use
of the approved stack, no dead code or speculative generality, test
quality per AGENTS §5 (typed outcomes, no text assertions, no sleeps,
deterministic by construction, one behaviour one test lowest layer);
(b) the Single Responsibility Principle: the crate-role boundaries of
AGENTS §2 are the SRP line — a boundary violation is an SRP violation;
(c) a single level of abstraction per function body. Findings are
fixed on the branch like any other finding.

**LONG-COMMAND DISCIPLINE** (verbatim block carried in every stage
prompt below): *The coverage trio (`cargo llvm-cov …`) never runs in a
subagent — CI's Code Coverage job is the oracle. Your gate is the
pre-commit hooks plus `scripts/run-quality-gates.sh cargo nextest run
--workspace` (~4–6 min; background it if it may exceed ~5 min, commit
all landed work BEFORE any wait, poll with useful work between polls).
Every cargo invocation routes through `scripts/memory-gate.sh
<command>` — no bare cargo, ever; never invoke
`scripts/run-quality-gates.sh` with no arguments. Gate flock contended
with no useful work left ⇒ commit, report "gate deferred: lock held by
<holder>", end the stage — never block. Never run `cargo mutants`
(operator ruling 2026-12-16). Stage 3: your scope ends at PR-open —
the dispatcher owns the CI watch, merge-state verification, teardown,
and at-merge issue closures. Never `--no-verify`; never push to or
merge `main` yourself except stage 3's single branch push.*

## 2. Chunk 1 — redo of a journal-root entry (`fix/journal-root-redo`)

- **Covers**: Decision 26.2 (#1952) — Option A FIX. Verified premises:
  `plan_redo`'s target selection is `journal.head.and_then(...)`
  (`crates/taskboard-domain/src/undo.rs:1653-1661`), so `head == None`
  (after undoing a root entry, `parent: None`,
  `crates/taskboard-domain/src/journal.rs:56`) yields no target;
  `UndoView::derive`'s `can_redo` likewise requires
  `journal.head.is_some_and(...)` (`journal.rs:536-540`). The fix
  teaches both to consider the children of `None` when the head is
  `None`. Explicit non-goals: no UI change, no ADR edit, no change to
  undo planning (`plan_undo`), no change to `plan_redo_to`'s picker
  semantics beyond the same root-visibility rule.
- **Acceptance**: new domain tests pin: (a) undoing a root entry then
  redoing re-plans and re-applies that entry (typed
  `CommandOutcome::Undone`/`Redone` outcomes, engine-level
  `insta`-free assertions on state); (b) `UndoView::derive` exposes
  `can_redo == true` and the branch window lists the root's undone
  entry when the head is `None`; (c) the existing undo/redo suite
  stays green (no weakened test). Gate suite green. Closes #1952.

**Prompt 1.1 (planning):**

```text
You are the stage-1 PLANNING agent for chunk 1 of the Decision 26 ruling wave ("redo of a journal-root entry", branch fix/journal-root-redo) in the taskboard repo. Read .artifacts/templates/stage-digests/planner.md first.

1. Read AGENTS.md; the ruling: `gh issue view 1952 -R D4id4los/taskboard --comments` (Operator ruling 2026-12-16, Decision 26.2 — Option A FIX; the ruling is FINAL); the report section Q-1952 (git show origin/design/batch-needs-design-rulings-2026-12-16:.artifacts/reports/2026-12-16-design-batch-needs-design-rulings-report.md); the dispatch plan .artifacts/plans/2026-12-17-rulings-wave-1-dispatch-plan.md §1/§2.
2. Read the seams: crates/taskboard-domain/src/undo.rs (plan_redo ~1640-1680, the head.and_then target selection; plan_redo_of_entry; the NothingToRedo error shape), crates/taskboard-domain/src/journal.rs (UndoView::derive ~525-560, children_of, JournalEntry.parent at :56), plus the tests you must not break: the undo/redo suites in taskboard-domain.
3. Run scripts/worktree-doctor.sh from /home/viktoria/src/taskboard (nonzero exit = STOP and report), then: git fetch origin --prune && git worktree add -b fix/journal-root-redo ../taskboard-WT-fix-journal-root-redo origin/main (never without -b, never on main).
4. Write a TDD-first plan at .artifacts/plans/2026-12-17-journal-root-redo-plan.md settling: the exact children-of-None rule for plan_redo (scope filter unchanged — an out-of-scope root child still blocks per #355's law), the UndoView::derive head-None branch (can_redo, branch_children newest-first by (created_at, id) — the same D5 tie-break), the NothingToRedoForBoard interaction (a board-scoped redo with head None: only in-scope root children count), the fixture (an adoption-lineage journal whose first entry is a root — e.g. a DeleteBoard root), and the test catalogue (typed outcomes only; no sleeps; no text assertions). Pure domain chunk: no UI, no ADR edits.
5. Commit it as docs(plan): journal-root redo reachable from an empty head. Do not implement; do not push.
6. Backlog issues: open/comment on `backlog:` GitHub issues autonomously for any out-of-scope finding (AGENTS §7 standing authorization; D4id4los/taskboard only); list the numbers in your report.

Report: plan path, decisions, risks, estimated diff size.
```

**Prompt 1.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk 1 of the Decision 26 ruling wave ("redo of a journal-root entry", branch fix/journal-root-redo).

LONG-COMMAND DISCIPLINE (verbatim, binding): The coverage trio (cargo llvm-cov …) never runs in a subagent — CI's Code Coverage job is the oracle. Your gate is the pre-commit hooks plus `scripts/run-quality-gates.sh cargo nextest run --workspace` (~4–6 min; background it if it may exceed ~5 min, commit all landed work BEFORE any wait, poll with useful work between polls). Every cargo invocation routes through `scripts/memory-gate.sh <command>` — no bare cargo, ever; never invoke `scripts/run-quality-gates.sh` with no arguments. Gate flock contended with no useful work left ⇒ commit, report "gate deferred: lock held by <holder>", end the stage — never block. Never run `cargo mutants` (operator ruling 2026-12-16). Never `--no-verify`; no push, no PR.

1. Read AGENTS.md, the ruling (gh issue view 1952 -R D4id4los/taskboard --comments), the dispatch plan .artifacts/plans/2026-12-17-rulings-wave-1-dispatch-plan.md §1/§2, and your stage-1 plan (.artifacts/plans/2026-12-17-journal-root-redo-plan.md) in ../taskboard-WT-fix-journal-root-redo (recreate on the branch if missing; doctor first).
2. Implement exactly per the plan, TDD (tests first, watch them fail for the right reason), every commit standalone with feat/fix(test) subjects carrying SPDX-licensed files; the crate keeps #![forbid(unsafe_code)]; deterministic tests only.
3. Run the fast gate (`scripts/run-quality-gates.sh cargo nextest run --workspace`) and make it green; the pre-commit hooks cover fmt+clippy. Do NOT run the coverage trio.
4. Do NOT touch scripts/mutation-accepted.txt (if your change renumbers the undo.rs pins at mutation-accepted.txt lines ~3703/3716/3863/3864, note the expected shift in your report — numbers-only renumbering is the dispatcher's).
5. Backlog issues autonomously for out-of-scope findings; list the numbers.

Report: per-gate results, tests added (names), any deviation and why.
```

**Prompt 1.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk 1 of the Decision 26 ruling wave (branch fix/journal-root-redo).

LONG-COMMAND DISCIPLINE (verbatim, binding): [as in prompt 1.2, plus] Stage 3's scope ends at PR-open: after push + `gh pr open`, STOP — the dispatcher owns the CI watch, merge-state verification, teardown, and at-merge closures.

1. Read AGENTS.md, the dispatch plan §1/§2 (the code-quality mandate applies to you), the stage-1 plan; then git fetch origin --prune and rebase the branch onto origin/main (drop merged duplicates; resolve only real conflicts; push --force-with-lease if rewritten); review the full post-rebase diff (git diff origin/main...HEAD).
2. Functional traps: (a) the D5 tie-break ((created_at, id), greatest child) must hold for root children too — an out-of-scope newer root sibling must still block an in-scope one under UndoScope::Board; (b) RedoConsent::ForEntry mismatch detection must work when head is None (actual None vs expected Some = typed mismatch, no panic); (c) the existing undo suite must be untouched — a weakened or deleted test is a blocker; (d) plan_redo_to (the picker) must agree with plan_redo on root visibility.
3. Code-quality mandate: naming, comment discipline (constraints not narration), no speculative generality, test quality per AGENTS §5 (typed outcomes; no text assertions; no sleeps), SRP (taskboard-domain stays pure — no async, no network).
4. Re-run the fast gate yourself; any failure is a finding.
5. Fix everything on the branch (amend/reword, no fixup commits).
6. Ship: push the branch, open the PR to main with gh (body: summary, `Closes #1952`), report the URL. Do NOT watch checks; do NOT remove the worktree.

Report: verdict, findings, fixes, PR URL.
```

## 3. Chunk 2 — notification fallback defers to mask-headed chains (`fix/notification-fallback-mask`)

- **Covers**: Decision 26.10 (#1857) — Option A. Verified premises:
  the `Resolution::Unhandled` arm in
  `crates/taskboard-ui-slint/src/adapter/sync.rs:560-584` arms the
  notification grammar as a FALLBACK wherever the visible chain left
  the stroke dead, and it runs BEFORE the editor-Normal inert consume
  (the comment block at `sync.rs:584+`); the EditorNormal mask head
  rides the masks list (`keymap/presets.rs:156-161`) and claims
  totality ("Everything else: unhandled → starved"). The fix: one
  arm-condition — a modal mask head on the active chain silences the
  fallback. Explicit non-goals: no no-op rows added to the preset
  (option B rejected); no change to the notification surface's own
  grammar when IT is engaged (a surface resets the grammar — recorded
  precedent); no change to the #1858/#1862 inert-consume rulings.
- **Acceptance**: a keymap-level test with an editor-Normal +
  notifications fixture asserts the typed resolution outcome (the vi
  strip letters resolve through the editor table / starve; the
  fallback does not fire) — `matches!`-style, no text assertions. The
  existing notification-grammar journeys and vi editor journeys stay
  green. One line in the D-N1 grammar doc naming the mask-headed
  deferral. Closes #1857.

**Prompt 2.1 (planning):**

```text
You are the stage-1 PLANNING agent for chunk 2 of the Decision 26 ruling wave ("notification fallback defers to mask-headed chains", branch fix/notification-fallback-mask). Read .artifacts/templates/stage-digests/planner.md first.

1. Read AGENTS.md; the ruling: `gh issue view 1857 -R D4id4los/taskboard --comments` (Decision 26.10, Option A — FINAL); report section Q-1857 (git show origin/design/batch-needs-design-rulings-2026-12-16:.artifacts/reports/2026-12-16-design-batch-needs-design-rulings-report.md); the dispatch plan §1/§3.
2. Read the seams: crates/taskboard-ui-slint/src/adapter/sync.rs (the Unhandled arm ~560-595 and the inert-consume block that follows), src/keymap/presets.rs (the EditorNormal mask head ~150-161, the ladder strip), src/keyscope.rs (mask-head exposure), the D-N1 grammar doc home (grep docs/ for the notification grammar), plus the tests you must not break: the notification grammar journeys and m3b_vi_editor_ladder_journeys.rs.
3. Run scripts/worktree-doctor.sh from /home/viktoria/src/taskboard (nonzero = STOP), then git fetch origin --prune && git worktree add -b fix/notification-fallback-mask ../taskboard-WT-fix-notification-fallback-mask origin/main.
4. Write a TDD-first plan at .artifacts/plans/2026-12-17-notification-fallback-mask-plan.md settling: the exact deferral predicate (which mask states count as "mask-headed" — the chunk plan must enumerate: EditorNormal confirmed; whether other modal mask heads defer too, per the ruling's "fixes every future modal mask at once" phrasing), where the predicate reads the active mask (keyscope vs the adapter), the fixture shape (editor-Normal + notifications present; assert the stroke reaches the editor / starves — typed Resolution outcomes, never text), and the doc line's home. Boundary case: the notification SURFACE engaged resets the grammar — pin that this path is unchanged.
5. Commit as docs(plan): notification grammar defers to mask-headed chains. Do not implement; do not push.
6. Backlog issues autonomously for out-of-scope findings; list numbers.

Report: plan path, decisions, risks, diff size.
```

**Prompt 2.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk 2 ("notification fallback defers to mask-headed chains", branch fix/notification-fallback-mask).

LONG-COMMAND DISCIPLINE (verbatim, binding): The coverage trio never runs in a subagent — CI's Code Coverage job is the oracle. Your gate is the pre-commit hooks plus `scripts/run-quality-gates.sh cargo nextest run --workspace` (~4–6 min; background if it may exceed ~5 min, commit all landed work BEFORE any wait, poll with useful work between polls). Every cargo invocation routes through `scripts/memory-gate.sh <command>` — no bare cargo; never `scripts/run-quality-gates.sh` with no arguments. Gate contended, no useful work left ⇒ commit, report "gate deferred: lock held by <holder>", end the stage. Never run `cargo mutants`. Never `--no-verify`; no push, no PR.

1. Read AGENTS.md, the ruling (gh issue view 1857 --comments), the dispatch plan §1/§3, and your stage-1 plan in ../taskboard-WT-fix-notification-fallback-mask (recreate if missing; doctor first).
2. Implement exactly per the plan: TDD; the arm-condition change is minimal (comments state the mask-totality constraint); the new keymap-level test embeds the step token and asserts typed outcomes. SPDX headers; no new unsafe.
3. Run the fast gate; make it green.
4. Do NOT touch scripts/mutation-accepted.txt; note any expected adapter/sync.rs pin shift in your report.
5. Backlog issues autonomously; list numbers.

Report: per-gate results, tests added (names), deviations.
```

**Prompt 2.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk 2 (branch fix/notification-fallback-mask).

LONG-COMMAND DISCIPLINE (verbatim, binding): [as prompt 2.2, plus] Your scope ends at PR-open — push + open the PR, then STOP (the dispatcher owns checks/teardown/at-merge closures).

1. Read AGENTS.md, the dispatch plan §1/§3 (code-quality mandate), the stage-1 plan; rebase onto origin/main first; review the post-rebase diff.
2. Functional traps: (a) the fallback must still fire on chains with NO mask head (the Down/Up walk and verb keys' existing behaviour — the notification journeys pin it); (b) the inert-consume block after the fallback must stay ordered AFTER the (now-narrower) fallback — a printable at editor-Normal still consumed, Return/Shift+Return still the field's grammar; (c) the engaged notification surface must still reset the grammar (its own arm, not the fallback); (d) no text assertions in the new test.
3. Code-quality mandate: as §1 (naming, comments-as-constraints, no speculative generality, SRP — the keymap table data stays data).
4. Re-run the fast gate; any failure is a finding. Fix on the branch.
5. Ship: push, open the PR (`Closes #1857`), report the URL; no CI watch, no teardown.

Report: verdict, findings, fixes, PR URL.
```

## 4. Chunk 3 — overlay-stacking inventory rows (`test/overlay-inventory-dialog-rows`)

- **Covers**: Decision 27 (#1825) — Option A confirmed, zero
  behaviour change. Verified premises:
  `settle_sibling_popovers` ranges over the three popovers only
  (`crates/taskboard-ui-slint/src/adapter/sync.rs:1052-1069`); the
  pair table `crates/taskboard-ui-slint/tests/inventory/
  overlay_host_stacking_inventory.rs` carries no row for
  export-dialog or habit-history. The chunk adds: the two dialog ×
  menu-host / undo-picker rows as `ExclusiveByMask` (the total mask
  guarantees the exclusion — keyscope returns the mask head + ViInsert
  + Global over the dialogs), the untabulated habits-pause × dialog
  and setter × dialog pairs, and the M3b-B3 plan's table errata.
  Explicit non-goals: NO change to `settle_sibling_popovers` (option B
  rejected — unreachable-by-construction code); no stacking-contract
  doc rewrite; no goldens.
- **Acceptance**: the inventory table compiles and its assertions pass
  (it is a test file — the gate IS the suite); the new rows carry the
  relation `ExclusiveByMask` with the mechanism named; the errata
  note lands in the M3b-B3 plan (location per the stage-1 plan). Test
  diff only + one plan errata. Closes #1825.

**Prompt 3.1 (planning):**

```text
You are the stage-1 PLANNING agent for chunk 3 ("overlay inventory dialog rows", branch test/overlay-inventory-dialog-rows). Read .artifacts/templates/stage-digests/planner.md first.

1. Read AGENTS.md; the ruling: `gh issue view 1825 -R D4id4los/taskboard --comments` (Decision 27, Option A — FINAL); report section Q-1825; the dispatch plan §1/§4.
2. Read the seams: crates/taskboard-ui-slint/tests/inventory/overlay_host_stacking_inventory.rs (the pair table's shape, the relation vocabulary, how the quota rows express ExclusiveByMask — the precedent shape), src/adapter/sync.rs settle_sibling_popovers (1052-1069, to name in the rows' rationale what does NOT arm), src/keyscope.rs (the dialogs' mask), and locate the M3b-B3 plan file under .artifacts/plans/ whose B3 table needs the errata.
3. Doctor, then git fetch origin --prune && git worktree add -b test/overlay-inventory-dialog-rows ../taskboard-WT-test-overlay-inventory-dialog-rows origin/main.
4. Write the plan at .artifacts/plans/2026-12-17-overlay-inventory-dialog-rows-plan.md: the exact new rows (host names as the table scans them, pair relation, rationale cells), the B3 errata wording, and the assertion strategy (structural scans only, the table's blanked-source discipline). No behaviour change — the diff shape is test file + plan errata, nothing else.
5. Commit as docs(plan): overlay inventory gains the dialog pair rows. Do not implement; do not push.
6. Backlog issues autonomously; list numbers.

Report: plan path, decisions, diff size.
```

**Prompt 3.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk 3 (branch test/overlay-inventory-dialog-rows).

LONG-COMMAND DISCIPLINE (verbatim, binding): The coverage trio never runs in a subagent — CI's Code Coverage job is the oracle. Your gate is the pre-commit hooks plus `scripts/run-quality-gates.sh cargo nextest run --workspace` (~4–6 min; background if needed, commit BEFORE any wait). Every cargo invocation routes through `scripts/memory-gate.sh <command>`. Contended gate + no useful work ⇒ commit, report "gate deferred: <holder>", end the stage. Never `cargo mutants`. Never `--no-verify`; no push, no PR.

1. Read AGENTS.md, the dispatch plan §1/§4, and your stage-1 plan in ../taskboard-WT-test-overlay-inventory-dialog-rows (recreate if missing; doctor first).
2. Implement per the plan: new table rows + B3 errata only; SPDX header on touched .rs; every commit standalone.
3. Run the fast gate (`scripts/run-quality-gates.sh cargo nextest run --workspace`) — the inventory tests themselves are part of it; make it green.
4. Do NOT touch scripts/mutation-accepted.txt.
5. Backlog issues autonomously; list numbers.

Report: per-gate results, the rows added, deviations.
```

**Prompt 3.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk 3 (branch test/overlay-inventory-dialog-rows).

LONG-COMMAND DISCIPLINE (verbatim, binding): [as prompt 3.2, plus] Your scope ends at PR-open — push + open the PR, then STOP.

1. Read AGENTS.md, dispatch plan §1/§4 (code-quality mandate), stage-1 plan; rebase onto origin/main; review the post-rebase diff.
2. Functional traps: (a) the diff must be exactly test rows + plan errata — ANY production-code change (especially adapter/sync.rs settle_sibling_popovers) is a blocker (the ruling explicitly rejects joining the family); (b) the new rows must express ExclusiveByMask with the MASK named as the mechanism, not settle_sibling_popovers; (c) the scans must stay structural (blanked source, whitespace-tolerant) per the table's discipline.
3. Code-quality mandate: rationale cells state constraints; no dead assertions.
4. Re-run the fast gate; fix findings on the branch.
5. Ship: push, open the PR (`Closes #1825`), report the URL; no CI watch, no teardown.

Report: verdict, findings, fixes, PR URL.
```

## 5. Chunk 4 — bare `Text` probe lint rule (`chore/slint-probe-text-lint`)

- **Covers**: Decision 26.3 (#1880) — warning-class lint rule in
  `scripts/check_slint_tokens.py` for a bare `Text {` instantiation in
  a `tests/*.slint` probe, with the doc note folded into the lint's
  message (why: a bare Text's font-size ignores the theme scale and
  silently pins a mixed-scale frame into the layout atlas). Verified
  premises: the existing rule 2 (font-size writes) self-tests at
  `scripts/check_slint_tokens.py:188-190`; the caught instance was
  fixed by hand (`tests/widget_catalogue_probe.slint` uses RoleText)
  but nothing prevents recurrence. Explicit non-goals: no error-class
  escalation; no rule outside `tests/*.slint` scope; no golden/doc
  changes beyond the one `docs/testing_strategy.org` line.
- **Acceptance**: the lint fires warning-class on a bare `Text {` in
  probe scope, does NOT fire on `RoleText`/role-carrying widgets; the
  script's self-test rows cover both sides; the message carries the
  scale rationale; the testing_strategy line lands. Closes #1880.

**Prompt 4.1 (planning):**

```text
You are the stage-1 PLANNING agent for chunk 4 ("bare Text probe lint", branch chore/slint-probe-text-lint). Read .artifacts/templates/stage-digests/planner.md first.

1. Read AGENTS.md; the ruling: `gh issue view 1880 -R D4id4los/taskboard --comments` (Decision 26.3 — FINAL); report section Q-1880; the dispatch plan §1/§5.
2. Read the seams: scripts/check_slint_tokens.py (the rule registry, rule 2's shape and its self-test block ~180-215, how warnings vs errors are classified and what the pre-commit hook does with warnings), tests/*.slint probe inventory (which files the rule must scope), docs/testing_strategy.org (where the one-line note lands).
3. Doctor, then git fetch origin --prune && git worktree add -b chore/slint-probe-text-lint ../taskboard-WT-chore-slint-probe-text-lint origin/main.
4. Write the plan at .artifacts/plans/2026-12-17-slint-probe-text-lint-plan.md: the rule's match predicate (bare `Text {` instantiation vs role-carrying widgets — enumerate the false-positive risks, e.g. `Text` inside RoleText is fine, a property named text is not), the warning classification path (commit-time visibility of a warning), the self-test rows, the message wording home (the doc note is IN the message), and the testing_strategy line. Python changes only in the script + the org doc line.
5. Commit as docs(plan): warning-class lint for bare Text in probe files. Do not implement; do not push.
6. Backlog issues autonomously; list numbers.

Report: plan path, decisions, diff size.
```

**Prompt 4.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk 4 (branch chore/slint-probe-text-lint).

LONG-COMMAND DISCIPLINE (verbatim, binding): The coverage trio never runs in a subagent — CI's Code Coverage job is the oracle. Your gate is the pre-commit hooks plus `scripts/run-quality-gates.sh cargo nextest run --workspace` (~4–6 min; background if needed, commit BEFORE any wait). Every cargo invocation routes through `scripts/memory-gate.sh <command>`. Contended gate + no useful work ⇒ commit, report "gate deferred: <holder>", end the stage. Never `cargo mutants`. Never `--no-verify`; no push, no PR.

1. Read AGENTS.md, the dispatch plan §1/§5, and your stage-1 plan in ../taskboard-WT-chore-slint-probe-text-lint (recreate if missing; doctor first).
2. Implement per the plan: the rule + self-test rows + the testing_strategy line; the message carries the scale rationale (probes must use RoleText/role widgets). Verify the lint against the existing probe corpus (it must produce zero warnings on the committed probes).
3. Gates: the pre-commit hooks run the lint itself; also run the fast suite (`scripts/run-quality-gates.sh cargo nextest run --workspace`) since the hook executes the script.
4. Do NOT touch scripts/mutation-accepted.txt.
5. Backlog issues autonomously; list numbers.

Report: per-gate results, the rule's self-test outcomes, deviations.
```

**Prompt 4.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk 4 (branch chore/slint-probe-text-lint).

LONG-COMMAND DISCIPLINE (verbatim, binding): [as prompt 4.2, plus] Your scope ends at PR-open — push + open the PR, then STOP.

1. Read AGENTS.md, dispatch plan §1/§5 (code-quality mandate), stage-1 plan; rebase onto origin/main; review the post-rebase diff.
2. Functional traps: (a) zero warnings on the committed probe corpus (a false positive would break every agent commit — test this explicitly); (b) the rule does NOT fire on RoleText/role-carrying widgets or property names; (c) warning (not error) classification — an error would hard-block commits against the ruling's soft-rollout intent; (d) the doc note lives in the lint MESSAGE (per the ruling), with only a pointer line in testing_strategy.org.
3. Code-quality mandate: the script's style matches its neighbours; the self-tests cover fire and clean sides.
4. Re-run the gates; fix findings on the branch.
5. Ship: push, open the PR (`Closes #1880`), report the URL; no CI watch, no teardown.

Report: verdict, findings, fixes, PR URL.
```

## 6. Chunk 5 — census record for the vanished-board window (`docs/habit-vanish-board-census`)

- **Covers**: Decision 26.8 (#1954) — Option A: accept the
  one-sync-cycle window; record it in `docs/ux-surface-census.org`.
  Verified premises: the fold re-homes a `Moved` habit onto its target
  unconditionally with no target-liveness validation
  (`crates/taskboard-domain/src/merge.rs:1660-1666`, the deliberate
  W-4 law); the edit form's posture is already tested (empty label for
  a missing current board —
  `presentation.rs:13958` `habit_edit_board_projection_missing_current_board_renders_empty_label`;
  archived read-only — `presentation.rs:13920`). Docs-only chunk; may
  run COMPRESSED (docs/agent_dispatch.org §7: the dispatcher acts as
  planner and implementer — plan committed first, the edit, the gate
  suite, the PR — stating the compression choice). Explicit
  non-goals: no code; no orphaned-habits strip (option B rejected); no
  transient notice (option C rejected).
- **Acceptance**: the census gains the recorded posture (the window,
  its cause with the merge.rs citation, the exit path, the ruling
  citation); zero code diff. Closes #1954.

**Prompt 5.1 (planning+implementation, compressed):**

```text
You are the agent for chunk 5 of the Decision 26 ruling wave ("census record for the vanished-board window", branch docs/habit-vanish-board-census), run COMPRESSED per docs/agent_dispatch.org §7: you are planner and implementer in one session.

LONG-COMMAND DISCIPLINE (verbatim, binding): The coverage trio never runs in a subagent — CI's Code Coverage job is the oracle. Your gate is the pre-commit hooks plus `scripts/run-quality-gates.sh cargo nextest run --workspace` (~4–6 min; background if needed, commit BEFORE any wait). Every cargo invocation routes through `scripts/memory-gate.sh <command>`. Contended gate + no useful work ⇒ commit, report "gate deferred: <holder>", end the stage. Never `cargo mutants`. Never `--no-verify`; no push, no PR.

1. Read AGENTS.md; the ruling: `gh issue view 1954 -R D4id4los/taskboard --comments` (Decision 26.8, Option A — FINAL); report section Q-1954; the dispatch plan §1/§6; docs/ux-surface-census.org's existing entry format (find the nearest analogous recorded posture and mirror its shape).
2. Doctor, then git fetch origin --prune && git worktree add -b docs/habit-vanish-board-census ../taskboard-WT-docs-habit-vanish-board-census origin/main.
3. Commit the plan first (docs(plan): habit vanished-board census record — the plan states the census entry's exact content), then make the census edit citing merge.rs:1660-1666 (the W-4 no-liveness-validation law), the one-cycle window, the edit-form posture with its test names, and the ruling. Zero code diff.
4. Run the fast suite (the hooks build on docs commits); make it green.
5. Backlog issues autonomously for out-of-scope findings; list numbers.

Report: plan path, the census entry's anchor, gate results.
```

**Prompt 5.2 (review, compressed):**

```text
You are the review agent for chunk 5 (branch docs/habit-vanish-board-census).

LONG-COMMAND DISCIPLINE (verbatim, binding): [as prompt 5.1, plus] Your scope ends at PR-open — push + open the PR, then STOP.

1. Rebase onto origin/main; review the post-rebase diff: it must be the census doc (+ the plan commit) and NOTHING else. Check the entry cites the ruling (Decision 26.8, issue #1954), the merge.rs mechanism, and the existing test names accurately (open the cited files — record reality, never invent). Evidence & artefact mandate: every factual claim in the census entry carries a verifiable citation.
2. Fix findings on the branch; run the fast suite; push; open the PR (`Closes #1954`); report the URL. No CI watch, no teardown.

Report: verdict, findings, PR URL.
```

## 7. Chunk 6 — habit move dropdown rule (`feat/habit-move-dropdown-rule`) — MERGE-HELD

- **Covers**: Decision 26.1 (#1968) — Option B as ONE rule: the Board
  dropdown shows when at least one ACTIVE board the habit is not in
  exists; the closed field shows the current board with its status
  (e.g. "Home renos (archived)"); the open list lists ONLY active
  boards. Verified premises: `picker_offered = options.len() > 1`
  (`crates/taskboard-ui-slint/src/presentation.rs:10094`); options are
  live boards only (`presentation.rs:10068-10074`); the closed label
  is the bare title (`presentation.rs:10085-10093`). **UX journey
  plan (normative)**:
  `.artifacts/plans/2026-12-17-rulings-wave-1-habit-move-dropdown-ux-plan.md`
  (US-1, US-2; W-1–W-7; R-1, R-2). Explicit non-goals: the
  create-habit picker's law unchanged; the staged-pick death law
  unchanged; the existing pins `presentation.rs:13920/:13958` stay
  green. Merge-hold (§13).
- **Goldens**: none re-baselined — no committed golden captures the
  edit form (transient state), verified against
  `crates/taskboard-ui-slint/tests/goldens/`. The merge-hold render is
  produced fresh by the dispatcher.
- **Acceptance**: the UX plan's P1 journeys complete end-to-end
  including escapes; the fold tests pin the offer rule (single live
  alternative → offered; sole active board → not offered, R-1) and the
  archived flag (typed flag, no text equality); the existing
  reassign journeys stay green; `scripts/ux-coverage.sh <ux-plan>
  --gate --root .` exits 0 at stage 2 and stage 3. Closes #1968.

**Prompt 6.1 (planning):**

```text
You are the stage-1 PLANNING agent for chunk 6 ("habit move dropdown rule", branch feat/habit-move-dropdown-rule). Read .artifacts/templates/stage-digests/planner.md first.

1. Read AGENTS.md; the ruling: `gh issue view 1968 -R D4id4los/taskboard --comments` (Decision 26.1 — FINAL); report Q-1968 (git show origin/design/batch-needs-design-rulings-2026-12-16:.artifacts/reports/2026-12-16-design-batch-needs-design-rulings-report.md); the UX journey plan .artifacts/plans/2026-12-17-rulings-wave-1-habit-move-dropdown-ux-plan.md (US/W/R IDs are normative); the dispatch plan §1/§7.
2. Read the seams: src/presentation.rs habit_edit_board_projection (10060-10096) and its tests (13920, 13958); the Board row in ui/views/task-view.slint (DropdownConsumer.habit-edit-block spelled habit-edit-board — read the actual consumer block ~1000-1035); the adapter's habit-edit-board-picked seam; journeys/habit_board_reassign_journeys.rs (fixtures two_board_with_habit, with_board_archived, archived_current_twin, open_habit_editor — reuse, don't duplicate).
3. Doctor, then git fetch origin --prune && git worktree add -b feat/habit-move-dropdown-rule ../taskboard-WT-feat-habit-move-dropdown-rule origin/main.
4. Write the plan at .artifacts/plans/2026-12-17-habit-move-dropdown-rule-plan.md settling: the new offer predicate in the fold (at least one option whose board != the habit's current board — enumerate the staged-pick interaction), the archived flag field (typed bool on HabitEditBoardProjection; the suffix composition stays in the slint row or a presentation phrase fn — decide and record; NO text-equality tests), the exact W-1–W-4 test names from the UX plan, and the journey fixture (one archived + one live board, habit on the archived one).
5. Commit as docs(plan): habit move dropdown offer rule. Do not implement; do not push.
6. Backlog issues autonomously; list numbers.

Report: plan path, decisions, risks, diff size.
```

**Prompt 6.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk 6 (branch feat/habit-move-dropdown-rule, chunk cites UX journey plan 2026-12-17-rulings-wave-1-habit-move-dropdown-ux-plan.md).

LONG-COMMAND DISCIPLINE (verbatim, binding): The coverage trio never runs in a subagent — CI's Code Coverage job is the oracle. Your gate is the pre-commit hooks plus `scripts/run-quality-gates.sh cargo nextest run --workspace` (~4–6 min; background if needed, commit BEFORE any wait, poll with useful work between polls). Every cargo invocation routes through `scripts/memory-gate.sh <command>`. Contended gate + no useful work ⇒ commit, report "gate deferred: <holder>", end the stage. Never `cargo mutants`. Never `--no-verify`; no push, no PR.

1. Read AGENTS.md, the ruling (gh issue view 1968 --comments), the UX journey plan (US-1/US-2, W-1–W-4, R-1/R-2 normative), the dispatch plan §1/§7, and your stage-1 plan in ../taskboard-WT-feat-habit-move-dropdown-rule (recreate if missing; doctor first).
2. Implement exactly the W-1–W-7 rows; embed the us1/us2 step tokens in test names; TDD; no text assertions (the archived status is a typed flag + composition, asserted structurally); the existing pins at presentation.rs:13920/:13958 and the reassign journeys must stay green.
3. Run `scripts/ux-coverage.sh .artifacts/plans/2026-12-17-rulings-wave-1-habit-move-dropdown-ux-plan.md --gate --root .` (capture `cmd; echo exit=$?` — never a pipe) and make every claimed row FOUND; then the fast gate, green.
4. Do NOT touch scripts/mutation-accepted.txt; note the expected presentation.rs pin shift in your report (your insertions sit below most pins; state which).
5. Backlog issues autonomously; list numbers.

Report: per-gate results, the ux-coverage residual rows (verbatim), tests added, deviations.
```

**Prompt 6.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk 6 (branch feat/habit-move-dropdown-rule; UX completeness mandate applies).

LONG-COMMAND DISCIPLINE (verbatim, binding): [as prompt 6.2, plus] Your scope ends at PR-open — push + open the PR, then STOP (the dispatcher owns CI, the merge hold, teardown).

1. Read AGENTS.md, the ruling, the UX journey plan, dispatch plan §1/§7 (code-quality mandate), stage-1 plan; rebase onto origin/main; review the post-rebase diff.
2. Functional traps: (a) R-1 — the sole-active-board case must NOT offer the picker (a rule spelled "at least one active board the habit is not in", not ">1 board"); (b) R-2 — the open list never contains the current archived board; (c) the staged-pick death law untouched (a staged pick that died selects nothing — the existing comment contract at presentation.rs:10076-10083); (d) the create-picker's `options.len() > 1` law unchanged (diff shape: only the edit-row fold + row + tests); (e) no test asserts label text.
3. Code-quality mandate per §1; UX completeness mandate: re-run `scripts/ux-coverage.sh <ux-plan> --gate --root .` (record `cmd; echo exit=$?`); walkthrough protocol over US-1 and US-2 (four questions per step with evidence, then the six-heuristic pass); BLOCKER/MAJOR fixed on the branch, MINOR to backlog issues.
4. Re-run the fast gate; fix findings on the branch.
5. Ship: push, open the PR (`Closes #1968`), report the URL. MERGE-HELD: note in the PR body that the dispatcher holds the merge for the operator's render review. No CI watch, no teardown.

Report: verdict, findings, walkthrough results, PR URL.
```

## 8. Chunk 7 — dead-band right press (`fix/dead-band-right-press`) — MERGE-HELD

- **Covers**: Decision 26.6 (#1902) — Option A: a right-button press
  on the parent panel's dead band closes ONLY the child (mirroring the
  left C-4(a) rule). Verified premises: the dead bands route only
  `clicked` (`anchored-overlay.slint:345-349`;
  `child-overlay-panel.slint:204-207`); the underlay's right-button-DOWN
  dismiss exists (`anchored-overlay.slint:174-177,270-273`) — the
  dead band lacks the half. **UX journey plan (normative)**:
  `.artifacts/plans/2026-12-17-rulings-wave-1-dead-band-right-press-ux-plan.md`
  (US-1; W-1–W-4; R-1, R-2). Explicit non-goals: scrim/underlay
  dismissal unchanged; left-click routing unchanged; on-anchor guards
  unchanged. Merge-hold (§13). Goldens: none (no committed golden
  captures a nested-overlay press — transient).
- **Acceptance**: per-host journey legs (anchored-overlay host and
  child-overlay-panel host) pin: right-down on the dead band with the
  child open fires `child-dismissed` only; with no child, inert; the
  existing stacking journeys stay green. Closes #1902.

**Prompt 7.1 (planning):**

```text
You are the stage-1 PLANNING agent for chunk 7 ("dead-band right press", branch fix/dead-band-right-press). Read .artifacts/templates/stage-digests/planner.md first.

1. Read AGENTS.md; the ruling: `gh issue view 1902 -R D4id4los/taskboard --comments` (Decision 26.6 — FINAL); report Q-1902; the UX journey plan .artifacts/plans/2026-12-17-rulings-wave-1-dead-band-right-press-ux-plan.md (normative); dispatch plan §1/§8.
2. Read the seams: ui/widgets/anchored-overlay.slint (the deadspace TouchArea ~340-352; the underlay's right-down half ~170-180 and ~265-275 for the event shape), ui/widgets/child-overlay-panel.slint (~195-210), the C-4(a) journeys in tests/journeys/m3b_overlay_stacking_journeys.rs (how the harness synthesizes left clicks — find the right-button event path or its absence), and the focus-coverage scan's dismissal-class exemption (the deadspaces are NAMED for it — keep the names).
3. Doctor, then git fetch origin --prune && git worktree add -b fix/dead-band-right-press ../taskboard-WT-fix-dead-band-right-press origin/main.
4. Write the plan at .artifacts/plans/2026-12-17-dead-band-right-press-plan.md settling: the event leg per host (pointer-event right-down → child-dismissed, mirroring the underlay's event shape), whether one shared journey covers both hosts or two (the UX plan nominates two tests — W-1/W-2), the synthetic right-press mechanism in the harness, and the inert-guard case. Trap to settle: a right-down that ALSO releases over the band must not double-fire with clicked.
5. Commit as docs(plan): dead band right press closes only the child. Do not implement; do not push.
6. Backlog issues autonomously; list numbers.

Report: plan path, decisions, risks, diff size.
```

**Prompt 7.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk 7 (branch fix/dead-band-right-press; cites UX journey plan 2026-12-17-rulings-wave-1-dead-band-right-press-ux-plan.md).

LONG-COMMAND DISCIPLINE (verbatim, binding): The coverage trio never runs in a subagent — CI's Code Coverage job is the oracle. Your gate is the pre-commit hooks plus `scripts/run-quality-gates.sh cargo nextest run --workspace` (~4–6 min; background if needed, commit BEFORE any wait). Every cargo invocation routes through `scripts/memory-gate.sh <command>`. Contended gate + no useful work ⇒ commit, report "gate deferred: <holder>", end the stage. Never `cargo mutants`. Never `--no-verify`; no push, no PR.

1. Read AGENTS.md, the ruling (gh issue view 1902 --comments), the UX journey plan (US-1, W-1/W-2, R-1/R-2 normative), dispatch plan §1/§8, your stage-1 plan in ../taskboard-WT-fix-dead-band-right-press (recreate if missing; doctor first).
2. Implement exactly W-1–W-4; embed the us1 step tokens in test names; the existing stacking journeys and the focus-coverage scan must stay green (keep the deadspace element names); TDD.
3. Run `scripts/ux-coverage.sh .artifacts/plans/2026-12-17-rulings-wave-1-dead-band-right-press-ux-plan.md --gate --root .` (capture exit without a pipe) — claimed rows FOUND; then the fast gate, green.
4. Do NOT touch scripts/mutation-accepted.txt.
5. Backlog issues autonomously; list numbers.

Report: per-gate results, ux-coverage residuals (verbatim), tests added, deviations.
```

**Prompt 7.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk 7 (branch fix/dead-band-right-press; UX completeness mandate applies).

LONG-COMMAND DISCIPLINE (verbatim, binding): [as prompt 7.2, plus] Your scope ends at PR-open — push + open the PR, then STOP.

1. Read AGENTS.md, the ruling, the UX journey plan, dispatch plan §1/§8 (code-quality mandate), stage-1 plan; rebase onto origin/main; review the post-rebase diff.
2. Functional traps: (a) R-1 — the scrim's whole-overlay dismissal must be untouched (the contrast twin journey pins it); (b) the LEFT clicked route on the same pixels unchanged; (c) the on-anchor guards unchanged (no dead band exists there — the guards stay); (d) no double-fire: a right press must not also route through clicked; (e) the deadspace elements keep their names (the focus-coverage scan exempts them by id).
3. Code-quality mandate per §1; UX completeness mandate: re-run the gate (exit without pipe); walkthrough protocol over US-1's four steps; BLOCKER/MAJOR fixed, MINOR to backlog.
4. Fast gate green; fix findings on the branch.
5. Ship: push, open the PR (`Closes #1902`), note the merge hold in the body, report the URL. No CI watch, no teardown.

Report: verdict, findings, walkthrough results, PR URL.
```

## 9. Chunk 8 — alarm window task-rule rows (`feat/alarm-window-task-rules`) — MERGE-HELD

- **Covers**: Decision 26.5 (#1893) — Option A as drawn: the alarm
  window LISTS alarm-insistent task reminder rules, with Done / Mute.
  Verified premises: `alarm_window_rows` filters
  `Insistence::Alarm` AND `ReminderAnchor::Alarm`
  (`presentation.rs:3476-3506` — the second leg drops task-anchored
  payloads the escalation ladder already escalates,
  `taskboard-app/src/escalation.rs` `awaiting_alarms`); the window
  exposes `dismiss/snooze/cancel(int)` (`ui/alarm-window.slint`);
  the domain mute command is `SetTaskRemindersMuted`
  (`taskboard-domain/src/messages.rs:285-291`). **UX journey plan
  (normative)**:
  `.artifacts/plans/2026-12-17-rulings-wave-1-alarm-task-rules-ux-plan.md`
  (US-1; W-1–W-4; R-1, R-2). Explicit non-goals: the rule grammar
  unchanged (option B rejected); alarm-anchored rows' affordances
  unchanged. Merge-hold (§13).
- **Goldens**: the committed `alarm-window-1.0-{351,600,1500}.png`
  (verified present) stay byte-identical — no current fixture stages
  an alarm-insistent task rule. The NEW task-row shape gets a new
  atlas cell + golden(s) minted per the atlas scale policy (at least
  the 1.0 frame; the stage-1 plan names the exact set). Cause per
  golden: new row kind, additive.
- **Acceptance**: the fold returns task-anchored rows (typed);
  Done/Mute journey legs land the typed commands (the completion
  variant + `SetTaskRemindersMuted`); the alarm-anchored affordances
  pinned unchanged; existing alarm journeys + goldens stay green;
  ux-coverage gate exits 0. Closes #1893.

**Prompt 8.1 (planning):**

```text
You are the stage-1 PLANNING agent for chunk 8 ("alarm window task-rule rows", branch feat/alarm-window-task-rules). Read .artifacts/templates/stage-digests/planner.md first.

1. Read AGENTS.md; the ruling: `gh issue view 1893 -R D4id4los/taskboard --comments` (Decision 26.5 — FINAL); report Q-1893; the UX journey plan .artifacts/plans/2026-12-17-rulings-wave-1-alarm-task-rules-ux-plan.md (normative); dispatch plan §1/§9.
2. Read the seams: src/presentation.rs alarm_window_rows (3476-3506) and the AlarmRow struct; src/alarms.rs (the index-keyed appliers, alarm_command_with_snooze ~610-640 — find the Done seam the D-P11 toast rows use for the completion variant); ui/alarm-window.slint (rows model, selected-row walk, the drag handle, the tooltip panel); the D-P11 row-button table (presentation.rs ~3490-3510); the alarm atlas fixtures (tests/atlas/ — how the alarm-window goldens are staged) and tests/goldens/manifest.toml.
3. Doctor, then git fetch origin --prune && git worktree add -b feat/alarm-window-task-rules ../taskboard-WT-feat-alarm-window-task-rules origin/main.
4. Write the plan at .artifacts/plans/2026-12-17-alarm-window-task-rules-plan.md settling: the fold's new shape (drop the anchor leg; the row kind enum or option-carrying ids — decide; the canonical (occurrence, reminder) order unchanged), AlarmRowModel widening (task id / kind; the slint row template's conditional Done/Mute vs Dismiss/Snooze/Cancel buttons), the exact completion command variant for Done (read the D-P11 seam — name it), the index-keyed appliers for alarm-row-done/alarm-row-mute, the selected-row walk's interaction with mixed kinds, the atlas cell + golden mint plan (name the exact new files; the existing alarm-window-*.png must stay byte-identical), and the frozen-clock fixture (UiSettings::clock: Some(fixture::PINNED_NOW)) for any clock-derived row text. NOTE: serialise with chunk 6 — presentation.rs is shared; verify your base contains chunk 6 or plan the rebase.
5. Commit as docs(plan): alarm window lists task reminder rules. Do not implement; do not push.
6. Backlog issues autonomously; list numbers.

Report: plan path, decisions, risks, diff size.
```

**Prompt 8.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk 8 (branch feat/alarm-window-task-rules; cites UX journey plan 2026-12-17-rulings-wave-1-alarm-task-rules-ux-plan.md).

LONG-COMMAND DISCIPLINE (verbatim, binding): The coverage trio never runs in a subagent — CI's Code Coverage job is the oracle. Your gate is the pre-commit hooks plus `scripts/run-quality-gates.sh cargo nextest run --workspace` (~4–6 min; background if needed, commit BEFORE any wait). Every cargo invocation routes through `scripts/memory-gate.sh <command>`. Contended gate + no useful work ⇒ commit, report "gate deferred: <holder>", end the stage. Never `cargo mutants`. Never `--no-verify`; no push, no PR.

1. Read AGENTS.md, the ruling (gh issue view 1893 --comments), the UX journey plan (US-1, W-1–W-4, R-1/R-2 normative), dispatch plan §1/§9, your stage-1 plan in ../taskboard-WT-feat-alarm-window-task-rules (recreate if missing; doctor first; verify your base — chunk 6's presentation.rs work may have landed; rebase if needed).
2. Implement exactly W-1–W-4; embed the us1 step tokens in test names; TDD; typed outcomes only (the Done/Mute assertions land commands; no window-copy text assertions); frozen clock for clock-derived text.
3. Mint the new atlas golden(s) per the plan; verify the existing alarm-window-*.png stay byte-identical.
4. Run `scripts/ux-coverage.sh .artifacts/plans/2026-12-17-rulings-wave-1-alarm-task-rules-ux-plan.md --gate --root .` (exit without pipe) — claimed rows FOUND; then the fast gate, green.
5. Do NOT touch scripts/mutation-accepted.txt; report the expected presentation.rs pin shifts (the fold edit at ~3476 renumbers pins above it? — no, below it: state precisely).
6. Backlog issues autonomously; list numbers.

Report: per-gate results, ux-coverage residuals (verbatim), goldens minted, tests added, deviations.
```

**Prompt 8.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk 8 (branch feat/alarm-window-task-rules; UX completeness mandate applies).

LONG-COMMAND DISCIPLINE (verbatim, binding): [as prompt 8.2, plus] Your scope ends at PR-open — push + open the PR, then STOP.

1. Read AGENTS.md, the ruling, the UX journey plan, dispatch plan §1/§9 (code-quality mandate), stage-1 plan; rebase onto origin/main (mind chunk 6's landing); review the post-rebase diff.
2. Functional traps: (a) R-1 — alarm-ANCHORED rows keep Dismiss/Snooze/Cancel ONLY (no Done/Mute leak; the contrast-twin test must exist and be real); (b) the escalation ladder untouched (the fix is display-side only — a diff touching taskboard-app escalation is a blocker); (c) the (occurrence, reminder) canonical order unchanged; (d) the selected-row walk handles mixed-kind rows (a shrinking roster clamps Rust-side — same law); (e) the existing alarm-window-*.png byte-identical (verify by hashing against origin/main); (f) no text assertions.
3. Code-quality mandate per §1; UX completeness mandate: re-run the gate; walkthrough over US-1's four steps; BLOCKER/MAJOR fixed, MINOR to backlog.
4. Fast gate green; fix findings on the branch.
5. Ship: push, open the PR (`Closes #1893`), note the merge hold, report the URL. No CI watch, no teardown.

Report: verdict, findings, walkthrough results, PR URL.
```

## 10. Chunk 9 — activation key yield on the toolbar (`feat/activation-key-yield-toolbar`) — MERGE-HELD

- **Covers**: Decision 26.7 (#1926) — Option A as drawn, piloted on
  the toolbar per the report's phasing. Verified premises: the
  key-root capture intercepts chain-bound strokes before the focused
  widget (`ui/app-window.slint:4` install; the §5.1 capture law);
  Return is bound on Today (`HabitEdit`, `presets.rs:287`), Space on
  Board/Today (`TaskComplete`, `presets.rs:688,707`); the RadioStop
  raw-key half works wherever unbound
  (`ui/widgets/focus-stops.slint:32-40`). **UX journey plan
  (normative)**:
  `.artifacts/plans/2026-12-17-rulings-wave-1-activation-key-yield-ux-plan.md`
  (US-1; W-1–W-3; R-1, R-2). Explicit non-goals: no widening beyond
  the toolbar pilot; every other chain binding unchanged; the M2c
  `us91_s2` journey stays green. `docs/architecture.org` §5.1 gains
  the recorded yield exception. Merge-hold (§13). Goldens: none
  (transient key routing).
- **Acceptance**: journey legs pin Return-picks and Space-picks on the
  focused segment (typed: the picked view; the negative pin that the
  chain verb did NOT fire); the no-focus case keeps the chain verbs
  (existing keymap journeys green); the architecture.org §5.1
  amendment lands. Closes #1926.

**Prompt 9.1 (planning):**

```text
You are the stage-1 PLANNING agent for chunk 9 ("activation key yield on the toolbar", branch feat/activation-key-yield-toolbar). Read .artifacts/templates/stage-digests/planner.md first.

1. Read AGENTS.md; the ruling: `gh issue view 1926 -R D4id4los/taskboard --comments` (Decision 26.7 — FINAL); report Q-1926; the UX journey plan .artifacts/plans/2026-12-17-rulings-wave-1-activation-key-yield-ux-plan.md (normative); dispatch plan §1/§10; docs/architecture.org §5.1 (the capture law you will amend).
2. Read the seams: src/adapter/sync.rs + src/resolver.rs (where the key-root capture resolves chain strokes — the exact consult point for "an activation stop holds focus"), src/keyscope.rs (how focused-stop state is exposed, if at all — this chunk may need a new scope fact), ui/widgets/focus-stops.slint (RadioStop/ActivationStop/CheckBox stops, the raw-key half), ui/compositions/toolbar.slint + segmented-control.slint (which stop type the segments use), the M2c journey (us91_s2) you must not break.
3. Doctor, then git fetch origin --prune && git worktree add -b feat/activation-key-yield-toolbar ../taskboard-WT-feat-activation-key-yield-toolbar origin/main.
4. Write the plan at .artifacts/plans/2026-12-17-activation-key-yield-toolbar-plan.md settling: the yield predicate (which widget classes count as activation stops — RadioStop/ActivationStop/CheckBox per the ruling's option A; enumerate how the adapter learns the focused widget class), the stroke set (exactly Return and Space, no modifiers — the RadioStop raw-key half's condition is the precedent), the toolbar-only pilot scope (how the pilot is scoped: the segments' stop class vs a global widening), the negative pins (chain verbs must NOT fire), the architecture.org §5.1 amendment text home, and the W-1–W-3 test names. Blast-radius control: enumerate every journey that presses Return/Space while a stop MAY hold focus (search the journey corpus) and classify each as unaffected/at-risk.
5. Commit as docs(plan): view chain yields activation keys to focused stops. Do not implement; do not push.
6. Backlog issues autonomously; list numbers.

Report: plan path, decisions, the at-risk journey list, diff size.
```

**Prompt 9.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk 9 (branch feat/activation-key-yield-toolbar; cites UX journey plan 2026-12-17-rulings-wave-1-activation-key-yield-ux-plan.md).

LONG-COMMAND DISCIPLINE (verbatim, binding): The coverage trio never runs in a subagent — CI's Code Coverage job is the oracle. Your gate is the pre-commit hooks plus `scripts/run-quality-gates.sh cargo nextest run --workspace` (~4–6 min; background if needed, commit BEFORE any wait). Every cargo invocation routes through `scripts/memory-gate.sh <command>`. Contended gate + no useful work ⇒ commit, report "gate deferred: <holder>", end the stage. Never `cargo mutants`. Never `--no-verify`; no push, no PR.

1. Read AGENTS.md, the ruling (gh issue view 1926 --comments), the UX journey plan (US-1, W-1–W-3, R-1/R-2 normative), dispatch plan §1/§10, your stage-1 plan in ../taskboard-WT-feat-activation-key-yield-toolbar (recreate if missing; doctor first).
2. Implement exactly W-1–W-4 (the yield consult + the journeys + the architecture.org §5.1 amendment); embed the us1 step tokens in test names; TDD; typed outcomes (picked view + the chain verb's absence), no text assertions; deterministic (synthetic key events, no sleeps).
3. Run `scripts/ux-coverage.sh .artifacts/plans/2026-12-17-rulings-wave-1-activation-key-yield-ux-plan.md --gate --root .` (exit without pipe) — claimed rows FOUND; then the fast gate, green; the stage-1 at-risk journey list must all pass.
4. Do NOT touch scripts/mutation-accepted.txt.
5. Backlog issues autonomously; list numbers.

Report: per-gate results, ux-coverage residuals (verbatim), at-risk journey outcomes, tests added, deviations.
```

**Prompt 9.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk 9 (branch feat/activation-key-yield-toolbar; UX completeness mandate applies).

LONG-COMMAND DISCIPLINE (verbatim, binding): [as prompt 9.2, plus] Your scope ends at PR-open — push + open the PR, then STOP.

1. Read AGENTS.md, the ruling, the UX journey plan, dispatch plan §1/§10 (code-quality mandate), stage-1 plan; rebase onto origin/main; review the post-rebase diff.
2. Functional traps: (a) R-1 — with NO activation stop focused, every chain binding fires exactly as today (the negative-pin journeys are the evidence; a diff that edits keymap preset TABLES is a red flag — the delta belongs in the capture consult, not the keymap data); (b) modifier combinations (Ctrl+Return etc.) unchanged; (c) the pilot is scoped — a non-toolbar stop (e.g. a settings picker) must behave as today unless the stage-1 plan explicitly scoped it in; (d) us91_s2 and the M2c suite green; (e) architecture.org §5.1 amended to state the exception as law.
3. Code-quality mandate per §1; UX completeness mandate: re-run the gate; walkthrough over US-1's four steps; BLOCKER/MAJOR fixed, MINOR to backlog.
4. Fast gate green; fix findings on the branch.
5. Ship: push, open the PR (`Closes #1926`), note the merge hold, report the URL. No CI watch, no teardown.

Report: verdict, findings, walkthrough results, PR URL.
```

## 11. Chunk 10 — always-on TextButton border (`feat/textbutton-resting-border`) — MERGE-HELD

- **Covers**: Decision 26.4 (#1867) — Option A as drawn: every
  normal-size TextButton paints its border always. Verified premise:
  `border-thickness()`'s normal arm returns 0 unless hovered/focused
  (`crates/taskboard-ui-slint/ui/widgets/text-button.slint:97-104`);
  cta/compact paint always. **UX journey plan (normative)**:
  `.artifacts/plans/2026-12-17-rulings-wave-1-button-border-ux-plan.md`
  (US-1; W-1; R-1, R-2). Merge-hold (§13).
- **Goldens (re-baseline, cause per golden: "resting normal TextButton
  border appears — one widget-line delta")**: every committed frame
  containing a resting enabled normal-size TextButton. Families
  verified present under `crates/taskboard-ui-slint/tests/goldens/`:
  `status-panel-1.0-1000.png` (the report's measured instance),
  `settings-1.0-{600,1000,1500}.png`, `settings-light-*`,
  `settings-account-cascade-overlay-1.0-1000.png`,
  `widget-catalogue-*` (the widget pinned in isolation), plus any
  further families the stage-1 render enumeration proves. The stage-1
  plan MUST enumerate the exact re-baseline list by rendering, not by
  guessing; every re-baselined golden's cause is the same named
  pixel-level delta. Goldens with only cta/compact/disabled buttons
  must NOT change.
- **Acceptance**: the widget delta is one arm (`border-thickness()`
  normal leg → the always-on value); the corpus re-baseline is exactly
  the enumerated set (hash-verified: unchanged goldens byte-identical);
  disabled/cta/compact postures pinned unchanged; the operator's
  merge-hold render reviewed (§13). Closes #1867.

**Prompt 10.1 (planning):**

```text
You are the stage-1 PLANNING agent for chunk 10 ("always-on TextButton border", branch feat/textbutton-resting-border). Read .artifacts/templates/stage-digests/planner.md first.

1. Read AGENTS.md; the ruling: `gh issue view 1867 -R D4id4los/taskboard --comments` (Decision 26.4 — FINAL); report Q-1867; the UX journey plan .artifacts/plans/2026-12-17-rulings-wave-1-button-border-ux-plan.md (normative); dispatch plan §1/§11.
2. Read the seams: ui/widgets/text-button.slint (border-thickness 97-104, border-colour, the disabled-label law block, every emphasis/size combination), the atlas suite (how goldens are staged and re-baselined — tests/atlas/, tests/goldens/manifest.toml), and the golden corpus (ls crates/taskboard-ui-slint/tests/goldens/).
3. Doctor, then git fetch origin --prune && git worktree add -b feat/textbutton-resting-border ../taskboard-WT-feat-textbutton-resting-border origin/main.
4. Write the plan at .artifacts/plans/2026-12-17-textbutton-resting-border-plan.md settling: (a) the one-arm delta (normal leg -> Theme.focus-ring-width at rest; hover/focus colour logic unchanged — or does the colour need the rest state to use Theme.border? decide per the sheet's drawing and record); (b) the EXACT re-baseline enumeration: build/render every atlas surface and diff each committed golden against the post-change render — the list of families and stems whose bytes change, each with the cause; (c) the pin that cta/compact/disabled frames are byte-identical; (d) both palettes and the 1.0/0.5 scales represented in the change set.
5. Commit as docs(plan): always-on border on normal TextButtons. Do not implement; do not push.
6. Backlog issues autonomously; list numbers.

Report: plan path, the enumerated re-baseline list, decisions, diff size.
```

**Prompt 10.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk 10 (branch feat/textbutton-resting-border; cites UX journey plan 2026-12-17-rulings-wave-1-button-border-ux-plan.md).

LONG-COMMAND DISCIPLINE (verbatim, binding): The coverage trio never runs in a subagent — CI's Code Coverage job is the oracle. Your gate is the pre-commit hooks plus `scripts/run-quality-gates.sh cargo nextest run --workspace` (~4–6 min; background if needed, commit BEFORE any wait). Every cargo invocation routes through `scripts/memory-gate.sh <command>`. Contended gate + no useful work ⇒ commit, report "gate deferred: <holder>", end the stage. Never `cargo mutants`. Never `--no-verify`; no push, no PR.

1. Read AGENTS.md, the ruling (gh issue view 1867 --comments), the UX journey plan, dispatch plan §1/§11, your stage-1 plan in ../taskboard-WT-feat-textbutton-resting-border (recreate if missing; doctor first).
2. Implement: the widget arm; re-baseline EXACTLY the enumerated goldens (the atlas re-render path — never hand-edit pixels); verify the not-expected set is byte-identical (hash check, include the result in your report).
3. Run `scripts/ux-coverage.sh .artifacts/plans/2026-12-17-rulings-wave-1-button-border-ux-plan.md --gate --root .` (exit without pipe); then the fast gate, green.
4. Do NOT touch scripts/mutation-accepted.txt.
5. Backlog issues autonomously; list numbers.

Report: per-gate results, ux-coverage residuals (verbatim), the re-baseline manifest (file -> cause), hash-verification result, deviations.
```

**Prompt 10.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk 10 (branch feat/textbutton-resting-border; UX completeness mandate applies).

LONG-COMMAND DISCIPLINE (verbatim, binding): [as prompt 10.2, plus] Your scope ends at PR-open — push + open the PR, then STOP.

1. Read AGENTS.md, the ruling, the UX journey plan, dispatch plan §1/§11 (code-quality mandate), stage-1 plan; rebase onto origin/main; review the post-rebase diff.
2. Functional traps: (a) the diff is one widget arm + goldens + tests — any token value change or colour-logic rewrite beyond the stage-1 decision is a blocker; (b) every re-baselined golden's cause is named in the commit/report (AGENTS §5 golden law); (c) disabled/cta/compact frames byte-identical (hash-verify a sample yourself); (d) both palettes and 0.5/1.0 present in the change set; (e) no PNG re-baselined that the stage-1 enumeration did not list.
3. Code-quality mandate per §1; UX completeness mandate: re-run the gate; walkthrough over US-1 (the render-state steps; judge the six heuristics over the status panel and settings surfaces using the re-baselined goldens); BLOCKER/MAJOR fixed, MINOR to backlog.
4. Fast gate green; fix findings on the branch.
5. Ship: push, open the PR (`Closes #1867`), note the merge hold, report the URL. No CI watch, no teardown.

Report: verdict, findings, walkthrough results, PR URL.
```

## 12. Chunk 11 — legacy golden geometry sidecars (`feat/legacy-golden-geometry-sidecars`)

- **Covers**: Decision 26.11 (#1879) — Option A: attach geometry
  sidecars to the highest-value legacy golden families FIRST, by
  re-mounting their fixtures in the atlas binary. Verified premises:
  `load_sidecar` degrades to pixel-only when absent
  (`scripts/layout_review.py:412-421`); 41 sidecars exist beside 109
  goldens; the legacy families (task-view, today + variants,
  settings, search-palette, review-walk, plan-next-day, icon-probe,
  capture-overlay, alarm-window, action-menu, labels) carry none
  (verified against `tests/goldens/`). Never re-baselines a PNG —
  sidecars are additive metadata. Explicit non-goals: no
  `layout_review.py` findings-report change (option B dropped by the
  ruling); no new invariant code; no fixture duplication outside the
  atlas binary (the remount reuses the atlas staging).
- **Acceptance**: sidecars exist (and parse — the atlas suite's
  bijection/parse tests cover them) for the stage-1-chosen
  highest-value families; every PNG byte-identical (hash proof in the
  report); the geometry invariants now report over the new families
  (one `layout_review.py --geometry` findings excerpt as evidence).
  Closes #1879. Mutation note: n/a (no Rust production code).
- **Ordering note**: rebase onto `origin/main` AFTER chunk 10 lands
  (or plan around it) — a re-baselined frame's geometry must match the
  landed pixels.

**Prompt 11.1 (planning):**

```text
You are the stage-1 PLANNING agent for chunk 11 ("legacy golden geometry sidecars", branch feat/legacy-golden-geometry-sidecars). Read .artifacts/templates/stage-digests/planner.md first.

1. Read AGENTS.md; the ruling: `gh issue view 1879 -R D4id4los/taskboard --comments` (Decision 26.11, Option A — FINAL; it OVERRIDES the report's option-B recommendation); report Q-1879; the dispatch plan §1/§12.
2. Read the seams: scripts/layout_review.py load_sidecar (~412-421) + the sidecar schema the atlas tier writes; the atlas binary + suites (tests/atlas/ — how cells stage fixtures and mint sidecars; the bijection/parse tests that pin committed sidecars); the atlas fixture inventory (which legacy surfaces already stage in the atlas vs which are captured only by the legacy corpus binary); tests/goldens/ (which stems lack sidecars — verified: alarm-window, action-menu, capture-overlay, today + variants, task-view + variants, settings, search-palette, review-*, plan-next-day, icon-probe, labels, kiosk-*).
3. Doctor, then git fetch origin --prune && git worktree add -b feat/legacy-golden-geometry-sidecars ../taskboard-WT-feat-legacy-golden-geometry-sidecars origin/main.
4. Write the plan at .artifacts/plans/2026-12-17-legacy-golden-geometry-sidecars-plan.md settling: the PRIORITY list ("highest-value first" — the wave-1 breakpoint overlays and the most-used surfaces; name the families and justify each pick), per family: whether the atlas already stages an equivalent fixture (reuse) or a remount is needed, the sidecar minting path, and the invariant-coverage evidence method. The byte-identity proof method (hash before/after) is mandatory. Chunk 11 rebases over chunk 10's landed border if it landed — plan the check.
5. Commit as docs(plan): geometry sidecars for the highest-value legacy goldens. Do not implement; do not push.
6. Backlog issues autonomously; list numbers.

Report: plan path, the priority list, decisions, diff size.
```

**Prompt 11.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk 11 (branch feat/legacy-golden-geometry-sidecars).

LONG-COMMAND DISCIPLINE (verbatim, binding): The coverage trio never runs in a subagent — CI's Code Coverage job is the oracle. Your gate is the pre-commit hooks plus `scripts/run-quality-gates.sh cargo nextest run --workspace` (~4–6 min; background if needed, commit BEFORE any wait). Every cargo invocation routes through `scripts/memory-gate.sh <command>`. Contended gate + no useful work ⇒ commit, report "gate deferred: <holder>", end the stage. Never `cargo mutants`. Never `--no-verify`; no push, no PR.

1. Read AGENTS.md, the ruling (gh issue view 1879 --comments), dispatch plan §1/§12, your stage-1 plan in ../taskboard-WT-feat-legacy-golden-geometry-sidecars (recreate if missing; doctor first).
2. Implement per the plan: remount/mint the sidecars for the priority families; hash-prove every PNG byte-identical (before/after, in the report); run one `scripts/layout_review.py --geometry` findings pass over a new family as coverage evidence (excerpt in the report, no report file lands).
3. Fast gate green (the atlas parse/bijection tests are part of it).
4. Do NOT touch scripts/mutation-accepted.txt; do NOT edit scripts/layout_review.py.
5. Backlog issues autonomously; list numbers.

Report: per-gate results, sidecars minted (list), hash-proof result, the findings excerpt, deviations.
```

**Prompt 11.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk 11 (branch feat/legacy-golden-geometry-sidecars).

LONG-COMMAND DISCIPLINE (verbatim, binding): [as prompt 11.2, plus] Your scope ends at PR-open — push + open the PR, then STOP.

1. Read AGENTS.md, dispatch plan §1/§12 (evidence & artefact mandate applies — every claim carries the command + observed outcome), stage-1 plan; rebase onto origin/main; review the post-rebase diff.
2. Functional traps: (a) NOT ONE PNG may differ from origin/main (hash-verify the full change set yourself — a silent re-baseline here is the chunk's cardinal sin); (b) sidecars parse (the atlas suite pins it) and describe the LANDED pixels (post-chunk-10 rebase check); (c) no layout_review.py or invariant-code change; (d) the fixture remounts reuse the atlas staging (no duplicated fixture source).
3. Evidence & artefact mandate: the hash proof, the findings excerpt, and the priority justification must all be in the report with their commands; scratch never lands; the PR diff is exactly sidecars + atlas fixture code.
4. Fast gate green; fix findings on the branch.
5. Ship: push, open the PR (`Closes #1879`), report the URL. No CI watch, no teardown.

Report: verdict, findings, hash-proof, PR URL.
```

## 13. Merge holds (GUI chunks 6, 7, 8, 9, 10)

The dispatcher holds the merge of every GUI chunk's PR until the
operator reviews renders of the REAL widget (never HTML mockups):

- **What the dispatcher prepares**: from each held chunk's PR branch,
  extract the relevant committed goldens / fresh harness renders —
  BOTH palettes, at the 1.0 and 0.5 scales, with the frozen render
  clock (`UiSettings::clock: Some(fixture::PINNED_NOW)`) wherever the
  frame embeds clock-derived text. Chunk 10's evidence is its
  re-baseline manifest (before/after crops of one representative
  golden per family); chunks 6/7/8/9 need one fresh render each (the
  edit form row; a nested overlay mid-interaction staged by the probe;
  the alarm window with a task row; the focused toolbar segment) —
  staged via the existing probes/atlas fixtures, not ad-hoc builds.
- **How the operator decides**: reply on the PR (or to the
  dispatcher's summary) with approve / change request. A change
  request reopens the chunk's stage 2 on `<branch>-v2` with the
  operator's note — the ruling stays final; only the rendering craft
  is negotiable.
- **Held PRs merge only after**: checks green + `mergeStateStatus
  CLEAN` + the operator's approval recorded.

## 14. Mutation hand-off notes (dispatcher-only; stage agents never run mutants)

Per the operator ruling 2026-12-16 (AGENTS §10) no stage agent runs
`cargo mutants`. Hand-off notes for a future dedicated mutation chunk
(numbers-only renumbering of `scripts/mutation-accepted.txt` is the
dispatcher's; do not edit the file in these chunks):

- Chunk 1 (`fix/journal-root-redo`): edits
  `taskboard-domain/src/undo.rs` (plan_redo ~1650) and `journal.rs`
  (UndoView::derive ~536). The accept list's undo.rs pins (lines
  ~3703/3716/3863/3864) are BELOW the edit site in plan_undo's
  neighbourhood — verify whether plan_redo insertions shift them;
  journal.rs may carry no pins (verify).
- Chunk 2 (`fix/notification-fallback-mask`): edits
  `adapter/sync.rs` ~560-584. Verify whether sync.rs carries pins.
- Chunk 6 (`feat/habit-move-dropdown-rule`): edits
  `presentation.rs::habit_edit_board_projection` (~10060-10096) —
  the 74 presentation.rs pins at smaller line numbers are unaffected;
  pins ABOVE 10060 do not exist in the list (largest is ~9377), so no
  renumber expected; verify.
- Chunk 8 (`feat/alarm-window-task-rules`): edits
  `presentation.rs` ~3476-3506 — pins at 3577, 3663-3740, 3843-3845
  sit ABOVE the edit site and will shift by the insertion delta
  (numbers-only renumber, dispatcher's).
- Chunks 3, 4, 5, 7, 9, 10, 11: no production-Rust mutation surface
  expected (test files, scripts, docs, .slint widgets); chunk 9's
  adapter/resolver edits — verify for resolver.rs pins.

## 15. Completion bookkeeping

- Each chunk closes exactly its own issue via `Closes #N` in the PR
  body: 1→#1952, 2→#1857, 3→#1825, 4→#1880, 5→#1954, 6→#1968,
  7→#1902, 8→#1893, 9→#1926, 10→#1867, 11→#1879. At-merge closure of
  any OTHER referenced issue (e.g. #700's recurrence note on chunk
  10) is the dispatcher's, per docs/agent_dispatch.org §2.
- Census updates: chunk 5 owns the #1954 census record; chunks 6–10
  add their own census rows for the touched affordances (the UX
  plans' "census updated" DoD items) in their own chunks.
- ADRs / docs/architecture.org: chunk 9 owns the §5.1 capture-law
  amendment; no other chunk touches architecture.org. No ADR changes
  in this wave (the #1952 ADR-0019 correction the report suggested is
  MOOT — the ruling chose the fix).
- **Deliberately not dispatched here**: #1924 (the #138 design round
  owns the analyzer's document lane; the interim doc-comment softening
  may ride that round), #1928 (needs its own design round + UX journey
  plan first — the report's framing preference is the board-vanish
  reconciliation), #1853 (close-as-superseded proposal awaits the
  operator).
- Once the last held PR merges: the wave is complete; no follow-up
  dispatch round is opened by this plan.

## 16. UX coverage gate results (planning-time, 2026-12-17)

Run as `scripts/ux-coverage.sh <plan> --gate --root .` from this
worktree, exit captured without a pipe (`cmd > f; echo exit=$?`).
Every plan is well-formed: zero PARSE-ERROR, zero AMBIGUOUS, zero
INVENTORY-MISS, zero UNNOMINATED. The residual MISSING rows are the
expected PRE-IMPLEMENTATION steady state — each names a journey test,
window callback, or matrix story row that its chunk's stage 2 must
land; MISSING on a claimed row is not done (the stage-2 and stage-3
prompts re-run the gate). Verbatim residuals:

### habit-move-dropdown
```
US-1/S1 journey test → MISSING
US-1/S2 journey test → MISSING
US-1/S3 journey test → MISSING
US-1/S4 journey test → MISSING
US-2/S1 journey test → MISSING
US-2/S2 journey test → MISSING
habit.move_board (edit form) cites US-1 → MISSING
habit.move_board (edit form) cites US-1 → MISSING
checks: 19, FOUND: 11, MISSING: 8, AMBIGUOUS: 0, BOUND: 0, INVENTORY-MISS: 0, WAIVED: 0, UNNOMINATED: 0
```

### alarm-task-rules
```
US-1/S1 journey test → MISSING
US-1/S2 journey test → MISSING
US-1/S3 journey test → MISSING
US-1/S4 journey test → MISSING
reminder.done (alarm-insistent task rule firing) cites US-1 → MISSING
reminder.mute (alarm-insistent task rule firing) cites US-1 → MISSING
W-1 callback alarm-row-done → MISSING
W-2 callback alarm-row-mute → MISSING
checks: 14, FOUND: 6, MISSING: 8, AMBIGUOUS: 0, BOUND: 0, INVENTORY-MISS: 0, WAIVED: 0, UNNOMINATED: 0
```

### dead-band-right-press
```
US-1/S1 journey test → MISSING
US-1/S2 journey test → MISSING
US-1/S3 journey test → MISSING
US-1/S4 journey test → MISSING
overlay.dismiss_child (right press on parent dead band) cites US-1 → MISSING
overlay.dismiss_child (right press on parent dead band) cites US-1 → MISSING
overlay.dismiss_child (right press on parent dead band) cites US-1 → MISSING
checks: 13, FOUND: 6, MISSING: 7, AMBIGUOUS: 0, BOUND: 0, INVENTORY-MISS: 0, WAIVED: 0, UNNOMINATED: 0
```

### activation-key-yield
```
US-1/S1 journey test → MISSING
US-1/S2 journey test → MISSING
US-1/S3 journey test → MISSING
US-1/S4 journey test → MISSING
view.pick (activate a focused toolbar segment with Return/Space) cites US-1 → MISSING
view.pick (activate a focused toolbar segment with Return/Space) cites US-1 → MISSING
view.pick (activate a focused toolbar segment with Return/Space) cites US-1 → MISSING
view.pick (activate a focused toolbar segment with Return/Space) cites US-1 → MISSING
checks: 16, FOUND: 8, MISSING: 8, AMBIGUOUS: 0, BOUND: 0, INVENTORY-MISS: 0, WAIVED: 0, UNNOMINATED: 0
```

### button-border
```
US-1/S1 journey test → MISSING
US-1/S2 journey test → MISSING
US-1/S3 journey test → MISSING
button.affordance (resting border display on normal-size TextButton) cites US-1 → MISSING
button.affordance (resting border display on normal-size TextButton) cites US-1 → MISSING
button.affordance (resting border display on normal-size TextButton) cites US-1 → MISSING
button.affordance (resting border display on normal-size TextButton) cites US-1 → MISSING
button.affordance (resting border display on normal-size TextButton) cites US-1 → MISSING
button.affordance (resting border display on normal-size TextButton) cites US-1 → MISSING
checks: 14, FOUND: 5, MISSING: 9, AMBIGUOUS: 0, BOUND: 0, INVENTORY-MISS: 0, WAIVED: 0, UNNOMINATED: 0
```
