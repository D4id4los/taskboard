# Backlog-Reduction Round 6 ("p1 GUI wave") — Implementation & Dispatch Plan

- **Date**: 2026-11-24
- **Kind**: dispatch plan — three-stage agent prompts for the accepted
  round-6 scope (`.artifacts/reports/2026-11-24-backlog-reduction-round6-scope-report.md`,
  operator-accepted 2026-11-24): the p1 GUI wave A1–A5 first, the p2
  cluster B1–B3, the habit/status follow-ups C1–C2, the testing/gate
  residue D1–D2, and the architecture tail E1–E2. No code in this
  commit.
- **Origin**: the scope report (§A–§E waves, §F deferrals, §G shape —
  normative); issue bodies normative (the p1 filings carry their own
  code findings — hypotheses to verify, not fixes to paste); the O-1/
  O-2/O-5/O-6/O-8 rulings are standing authority.
- **Status**: READY, phased. **Phase 0**: the J-agent for A3/#1305 +
  B1's #1308 journey (docs-only) ∥ the ungated p1 chunks **A1 ∥ A2 ∥
  A5a/A5b** ∥ **D1's S-wave starts**. **Gate**: the journeys. **Phase
  1**: A3 (post-gate) ∥ B1 ∥ B2 ∥ B3 (after A1's diagnosis lands) ∥
  D1 completion. **Phase 2**: C1–C2 ∥ D2 ∥ E1–E2. Resource law: ≤3
  concurrent, **every cargo invocation through `scripts/memory-gate.sh`**
  (the 2026-11-23 systemd-oomd incident law: the gate never sees an
  un-gated cargo command), flock-deferral.
- **Orchestration law**: `docs/agent_dispatch.org` (PR #852 + #894's
  flock-deferral rule + the round-3 amendments + the all-cargo-
  invocations gate law). Stage prompts restate the discipline
  verbatim.

## 1. Chunks & ordering

| Chunk | Issues | Branch | Covers (one line) | UX coverage | Size |
|---|---|---|---|---|---|
| A1 | #1310, #1304, #1301 | `fix/today-geometry-aggregation` | section overlap/viewport growth + Today aggregates all live boards | no UX plan (bug fixes; census/journey re-checks ride) | L |
| A2 | #1309, #1311 | `fix/context-menu-hotbar` | Hot-Bar z-order occlusion + habit menu keyboard hints | no UX plan (bug fixes) | S/M |
| A5a | #1302 | `fix/scroll-to-focused` | focus-out-of-view scrolls into view, all views | no UX plan | S/M |
| A5b | #1306 | `fix/timer-overlay-echo` | the timer overlay's SegmentedControl echo wiring | no UX plan | S |
| J1 | #1305 | `docs/habit-tracking-journey` | the habit tracking feature's journey plan + chunk plan | **journey plan** | M (docs) |
| J2 | #1308 | `docs/alarm-window-journey` | the alarm window UX design journey + chunk plan | **journey plan** | S (docs) |
| A3 | #1305 | `feat/habit-time-tracking` | the full chain: domain → storage → sync → UI | J1 accepted | L |
| B1 | #1308 | `feat/alarm-window-ux` | the alarm window redesign per the accepted journey | J2 accepted | M |
| B2 | #1307 | `fix/timer-sound` | the audio path diagnosis + fix | no UX plan | S/M |
| B3 | #1247 | `fix/move-geometry-trio` | the compact-move/board-DnD geometry (A1's sibling) | no UX plan | S |
| C1 | #1289, #1184, #1115, #1221, #1190, #1191, #1194, #1286 | `fix/ui-r56-residue` | the p2/p3 UI residue bundle | no UX plan (small fixes; #1289's law re-base recorded) | M |
| C2 | #1256, #1255, #1291, #1158-remainder | `fix/sync-orphan-lanes` | the orphan-lane blind spots (zero-board, files connector, deleted-entries) | no UX plan | M |
| D1 | #1264, #1269, #1267, #1273, #1271, #1293 | `test/test-support-residue` | test_support consolidation + seeds/prunes | no UX plan | M |
| D2 | #1285, #1282, #1266, #1268, #1277, #1274, #1297 | `ci/gate-ci-residue` | gate grammar/aliasing + CI/law refinements | no UX plan | M |
| E1 | #1252, #1251 | `ci/severing-guard` | the CI structural severing guard + AlarmWindow twin | no UX plan | S/M |
| E2 | #987 | `refactor/chrono-wrapper-seam` | the internal chrono wrapper seam | no UX plan | M |
| E3 | #1144-remainder, #1245, #1246, #1248, #1249, #1152-remainder, #1227/#1226-remainder, #1104-impl | `feat/followup-sweep` | the wave-3 survivor sweep (inventory-gated at stage 1) | amendments to the accepted family journeys (cited) | M |
| — | #1239/#1241, #1163, #1290, #1156-remainder, #1232-class leftovers | — | **stage-1 inventory verdicts only** — anything round 5 already closed is dropped with a reason; survivors fold into E3/E4 follow-ups or round 7 | — | — |

**Dependency graph & order:**

- **Phase 0**: **J1 ∥ J2** (journey agents) ∥ **A1 ∥ A2** (the p1s) ∥
  **A5a ∥ A5b** (smalls) — ≤3 concurrent, so dispatch order: A1 → A2
  → A5a → A5b, with J1/J2 interleaved as lanes free. **D2's #1274
  refinement** (pre-commit hooks behind the gate lock) is verified
  early by the dispatcher — it affects every chunk's commit latency.
- **Gate**: J1/J2 acceptance.
- **Phase 1**: **A3** (post-gate, L — the round's heavyweight) ∥
  **B1** (post-gate) ∥ **B2** ∥ **B3** (after A1's geometry diagnosis
  lands — it reuses A1's findings).
- **Phase 2**: **C1 ∥ C2** ∥ **D1 ∥ D2** ∥ **E1** (pairs with A3's
  landed sever) ∥ **E2** ∥ **E3** (stage-1 inventory first).

**Dispatch mechanics**: one agent session per prompt, in order; never
two agents share a worktree; worktrees at
`../taskboard-WT-<flat-suffix>`, branched off the fetched origin with
`git worktree add -b <branch> ../taskboard-WT-<flat-suffix> origin/main`
(explicit start point per #1185's stale-local-main lesson; never
without `-b`, never on `main`); landed branch ⇒ resume on
`<branch>-v2`; `scripts/worktree-doctor.sh` first, every agent,
nonzero = STOP.

**Shared execution model** (binding for every chunk, every stage):

**Long-command discipline** *(binding — `docs/agent_dispatch.org`;
PR #852 + the #879/#894 flock-deferral rule + the round-3 amendments
+ the 2026-11-23 all-cargo gate law)*: a subagent is killed after
~600s without observable activity, so long silent commands kill
working agents.

1. *The coverage trio never runs inside a subagent*: a stage-2/stage-3
   agent's gate is the pre-commit hooks (automatic) plus
   `scripts/run-quality-gates.sh cargo nextest run --workspace`
   (flock-safe; background + poll with useful work between polls if
   needed). **Flock-deferral rule: when the gate lock is contended and
   no other useful work remains, never block — commit all landed work,
   report "gate deferred: lock held by <holder>", and end the stage;
   the dispatcher runs the gate.** **Every agent-launched cargo
   invocation** (targeted `cargo test -p`, `cargo build`, clippy,
   anything) routes through `scripts/memory-gate.sh` — the
   2026-11-23 systemd-oomd law: oomd kills on pressure, not on the
   entry floor, and un-gated "cheap" builds aggregate past the box's
   budget. The dispatcher runs the full AGENTS §10 suite between
   stage 2's landing and stage 3's ship; CI's Code Coverage check
   runs it authoritatively on the PR.
2. *Stage 3's scope ends at PR-open*: push, open the PR, report — the
   dispatcher owns `gh pr checks --watch`, `mergeStateStatus CLEAN`,
   teardown, at-merge closures (§12).
3. *Any command expected over ~5 minutes runs backgrounded* with
   short interleaved polls and useful work between polls — commit all
   landed work BEFORE any wait.
4. *Stage prompts restate this discipline verbatim*.
5. *Dispatcher stage-exit verification* between stages — resume over
   redo, playbook §8.

0. **Every stage, every agent**: out-of-scope findings become
   `backlog:` issues immediately (AGENTS §7 standing authorization);
   report the numbers.

**Code-quality mandate** (stage 3, every code chunk — verbatim):
beyond functional review, evaluate (a) code quality: naming, comment
discipline (comments state constraints, not narration), idiomatic use
of the approved stack, no dead code or speculative generality, test
quality per AGENTS §5; (b) the Single Responsibility Principle: the
crate-role boundaries of AGENTS §2 are the SRP line; (c) a single
level of abstraction per function body. Findings are fixed on the
branch.

**UX completeness mandate** (stage 3, A3/B1 — verbatim): re-run
`scripts/ux-coverage.sh <journey-plan> --gate` (step tokens are
REQUIRED rows; MISSING on a claimed row is not done); execute the
walkthrough protocol (`docs/ux_planning.org`) over every P1 story
with evidence, then the six-heuristic pass over the touched surface;
BLOCKER/MAJOR fixed on the branch, MINOR to backlog issues. Reports
a verdict.

**Journey-gated chunk pattern** (A3, B1): the J-agent (Phase 0) lands
the accepted journey plan + the chunk plan on the chunk's branch;
stage 2 opens "GATE CLEARED: the operator accepted the journey —
implement exactly its wiring rows"; stage 3 carries both mandates.

## 2. Chunk A1 — Today geometry + aggregation (#1310, #1304, #1301, `fix/today-geometry-aggregation`)

- **Covers** (normative): **#1310/#1304** — the Today sections
  overlap and their viewports don't grow with content (one geometry
  root cause: the section container's height is content-bounded
  wrong); **#1301** — the Today view renders only `ViewState::board()`'s
  data (`models.rs` `push_habits` → `presentation::habit_rows(state,
  vs.board(), …)`) but **must aggregate all live (non-archived,
  non-deleted) boards**.
- **Round-level decisions**: (a) the geometry fix is at the section
  container/viewport level (the min-height/growth semantics), not a
  per-section patch; (b) the aggregation change touches the Today
  projection contract — the census/journey expectations that assumed
  board scoping are re-checked and re-recorded (dated notes); the
  cross-board habit rows compose with the r9 H2 row grammar; (c) the
  focused-row scroll contract (#1302's A5a seam) is verified against
  the new multi-board row set (order of operations: A1 lands before
  A5a's journey-level pin if both touch the row set — stage-1
  records the sequencing).
- **Acceptance**: sections never overlap at any content volume
  (structural geometry pins at 1/5/20-row sections); viewports grow
  (pinned); the Today view aggregates all live boards (pinned: rows
  from ≥2 boards render; an archived/deleted board's rows never
  render); the focused-row contract verified; census notes dated;
  existing Today journeys re-checked with per-plan diagnosis for any
  expectation change; diffs confined to the models/presentation/view
  seams.

**Prompt A1.1 (planning):**

```text
You are the stage-1 PLANNING agent for chunk A1 of round 6 ("Today geometry + aggregation", branch fix/today-geometry-aggregation) in /home/viktoria/src/taskboard.

[D] Long-command discipline (binding; docs/agent_dispatch.org; PR #852 + the #879/#894 flock-deferral rule + the 2026-11-23 all-cargo gate law): your gate is the pre-commit hooks plus scripts/run-quality-gates.sh cargo nextest run --workspace (flock-safe; background + poll beyond ~5 minutes; commit all landed work BEFORE any wait). EVERY cargo invocation you launch (targeted tests, builds) routes through scripts/memory-gate.sh. When the gate lock is contended and no other useful work remains, never block: commit, report "gate deferred: lock held by <holder>", end the stage.
[L] Round laws (binding): (a) typed/structural outcomes — geometry pins are structural (row counts/positions), never pixel-text; (c) diagnosis-first — the filings name the symptom class; the root cause is yours to verify; the aggregation change is a projection-contract change: every census/journey expectation that assumed board scoping gets a dated re-record; never weaken a correct test; (d) out-of-scope findings become `backlog:` issues immediately; report the numbers.
[R] Run scripts/worktree-doctor.sh from /home/viktoria/src/taskboard first (nonzero = STOP and report), then git worktree add -b fix/today-geometry-aggregation ../taskboard-WT-fix-today-geometry-aggregation origin/main (explicit fetched start point per #1185; never without -b, never on main — AGENTS §8).

1. Read AGENTS.md, the scope report .artifacts/reports/2026-11-24-backlog-reduction-round6-scope-report.md §A (normative), the dispatch plan .artifacts/plans/2026-11-24-backlog-reduction-round6-dispatch-plan.md §1/§2, issues #1310 #1304 #1301 (screenshots cited in the p1 bodies), and the r9 today-surface context (the H2/H3 row grammar).
2. Read the seams: the Today view's section container/viewport geometry (the growth defect), models.rs push_habits + presentation::habit_rows (the board-scoped projection), ViewState::board's seeding, the census/journey rows that assumed the scoped contract (grep the journeys + docs/ux-surface-census.org), and A5a's focused-row scroll seam (order-of-operations note).
3. Decide: the geometry fix's level (container/viewport semantics — the recorded root cause), the aggregation shape (which boards' rows, the ordering across boards, the empty-board behavior), the projection-contract re-record list (census cells + journey expectations, each with a dated note), and the test catalogue (structural geometry pins + the multi-board aggregation pins).
4. Write the chunk plan at .artifacts/plans/2026-11-24-today-geometry-aggregation-plan.md. Resolve every open question with a recorded decision.
5. Commit as: docs(plan): the today geometry aggregation chunk plan. Do not implement; do not push.
6. Backlog issues per [L](d); list the numbers.

Report: plan path, the geometry root cause, the aggregation shape, the re-record list, risks, estimated diff size.
```

**Prompt A1.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk A1 of round 6 (branch fix/today-geometry-aggregation).

[D] Long-command discipline (binding; docs/agent_dispatch.org; PR #852 + the #879/#894 flock-deferral rule + the all-cargo gate law): your gate is the pre-commit hooks plus scripts/run-quality-gates.sh cargo nextest run --workspace (flock-safe; background + poll beyond ~5 min; commit all landed work BEFORE any wait; defer per the rule if contended). EVERY cargo invocation routes through scripts/memory-gate.sh.
[L] Round laws (binding): (a) structural pins; (c) TDD — the geometry pins fail pre-fix; the aggregation pins fail on the scoped projection; the re-record list lands with its dated notes; (d) backlog issues immediately; report the numbers.

1. Read AGENTS.md, the scope report §A (normative), the dispatch plan §1/§2, and the stage-1 plan .artifacts/plans/2026-11-24-today-geometry-aggregation-plan.md in ../taskboard-WT-fix-today-geometry-aggregation (recreate on the branch if missing; landed branch ⇒ fix/today-geometry-aggregation-v2).
2. Implement exactly per the plan: the geometry fix, the aggregation, the re-recorded contracts. Diff confined to the recorded seams; every commit standalone; new slint seams carry `// slint: <callback>`.
3. Gate: pre-commit hooks + scripts/run-quality-gates.sh cargo nextest run --workspace (background + poll; defer per the rule if contended). The full §10 suite is the dispatcher's.
4. No push, no PR. Never push to or merge main.
5. Backlog issues per [L](d); list the numbers.

Report: red→green evidence per pin, the re-record list's execution, per-gate results, deviations.
```

**Prompt A1.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk A1 of round 6 (branch fix/today-geometry-aggregation).

[D] Long-command discipline (binding; docs/agent_dispatch.org; PR #852 + the #879/#894 flock-deferral rule + the all-cargo gate law): your gate is the pre-commit hooks plus scripts/run-quality-gates.sh cargo nextest run --workspace (flock-safe; background + poll; defer per the rule if contended). Your scope ends at PR-open: push, open the PR with gh, report the URL — the dispatcher owns gh pr checks --watch, mergeStateStatus CLEAN, teardown, at-merge closures.
[L] Round laws (binding): (a) structural pins; (c) the aggregation respects the live-board filter exactly (archived/deleted excluded — construct the exclusion cases); the geometry pins hold at the recorded volumes; every re-recorded expectation carries its dated note; (d) backlog issues immediately; report the numbers.

1. Read AGENTS.md, the scope report §A (normative), the dispatch plan §1/§2 (the code-quality mandate applies in full), the stage-1 plan; rebase onto main (fetch --prune; rebase onto origin/main; drop merged duplicates; push --force-with-lease if rewritten); review the branch diff versus the post-rebase base in ../taskboard-WT-fix-today-geometry-aggregation.
2. Functional focus — this chunk's traps: (a) the overlap fix and the growth fix are the same root cause — verify the recorded mechanism actually explains BOTH symptoms (a fix that addresses one and masks the other is a finding); (b) the aggregation's board ordering is deterministic (id-order or the plan's recorded rule — an unstable order across renders is a finding); (c) the Today journeys that assumed scoping were re-recorded, not silently changed.
3. Code-quality mandate (verbatim from §1). Fixed on the branch.
4. Re-run scripts/run-quality-gates.sh cargo nextest run --workspace yourself (defer per the rule if contended); any failure is a finding.
5. Fix every issue on the branch (amend/reword).
6. Ship: push, open the PR to main with gh (body references #1310 #1304 #1301 — closures are the dispatcher's at merge), report the URL + verdict. Do NOT watch CI.
7. Backlog issues per [L](d); list the numbers.

Report: verdict, findings, fixes, PR URL.
```

## 3. Chunk A2 — context-menu family (#1309, #1311, `fix/context-menu-hotbar`)

- **Covers** (normative): **#1309** — the Hot-Bar still not rendered:
  a z-order/occlusion bug in `action-menu.slint` (the Flickable paints
  over it) — the M1-era fix's residue; the finding names the file.
  **#1311** — the habit context menu shows no keyboard hints (bindings
  exist but under the wrong context — the hint-key derivation's
  context parameter). One chunk, same file family.
- **Acceptance**: the Hot-Bar renders above the Flickable (structural
  pin: the quick-bar rows are present and hit-testable with the menu
  scrolled); the habit menu's rows carry their binding hints (the
  hint derivation reads the habit context — pinned per-row); the M1
  grammar (multi-bar, chevron) unregressed; diffs confined to
  `action-menu.slint` + the hint derivation + tests.

**Prompt A2.1 (planning):**

```text
You are the stage-1 PLANNING agent for chunk A2 of round 6 ("context-menu family", branch fix/context-menu-hotbar) in /home/viktoria/src/taskboard.

[D] Long-command discipline (binding; docs/agent_dispatch.org; PR #852 + the #879/#894 flock-deferral rule + the all-cargo gate law): your gate is the pre-commit hooks plus scripts/run-quality-gates.sh cargo nextest run --workspace (flock-safe; background + poll beyond ~5 minutes; commit all landed work BEFORE any wait). EVERY cargo invocation routes through scripts/memory-gate.sh. When the gate lock is contended and no other useful work remains, never block: commit, report "gate deferred: lock held by <holder>", end the stage.
[L] Round laws (binding): (a) structural pins — the Hot-Bar pin asserts presence AND hit-testability (rendered-under is the bug); (c) the #1309 finding names the mechanism — verify it (the Flickable paints over the bar), then fix at the z-order level; #1311's wrong-context hint derivation is the same-file family; (d) out-of-scope findings become `backlog:` issues immediately; report the numbers.
[R] Run scripts/worktree-doctor.sh from /home/viktoria/src/taskboard first (nonzero = STOP and report), then git worktree add -b fix/context-menu-hotbar ../taskboard-WT-fix-context-menu-hotbar origin/main (explicit start point per #1185; never without -b, never on main).

1. Read AGENTS.md, the scope report §A (normative), the dispatch plan §1/§3, issues #1309 #1311 (the screenshot path in #1309), and the M1-era context (the multi-bar/chevron grammar, the menu.slint/action-menu.slint surfaces).
2. Read the seams: ui/compositions/action-menu.slint (the Hot-Bar row vs the Flickable's z-order/geometry — verify the occlusion mechanism), the habit context menu's hint-key derivation (where the context parameter goes wrong — the bindings exist under the task context per the issue).
3. Decide: the z-order fix (which layer hosts the bar — above the Flickable, outside the scroll, or a restructure the W1 grammar prefers), the hint derivation's context fix, the structural pins (bar presence + hit-test with the menu scrolled; hints per habit row).
4. Write the chunk plan at .artifacts/plans/2026-11-24-context-menu-hotbar-plan.md. Resolve every open question with a recorded decision.
5. Commit as: docs(plan): the context menu hotbar chunk plan. Do not implement; do not push.
6. Backlog issues per [L](d); list the numbers.

Report: plan path, the verified mechanism, decisions, risks, estimated diff size.
```

**Prompt A2.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk A2 of round 6 (branch fix/context-menu-hotbar).

[D] Long-command discipline (binding; docs/agent_dispatch.org; PR #852 + the #879/#894 flock-deferral rule + the all-cargo gate law): your gate is the pre-commit hooks plus scripts/run-quality-gates.sh cargo nextest run --workspace (flock-safe; background + poll beyond ~5 min; commit all landed work BEFORE any wait; defer per the rule if contended). EVERY cargo invocation routes through scripts/memory-gate.sh.
[L] Round laws (binding): (a) structural pins — presence AND hit-testability; (c) TDD — the pins fail pre-fix (the bar absent/occluded, hints missing); (d) backlog issues immediately; report the numbers.

1. Read AGENTS.md, the scope report §A (normative), the dispatch plan §1/§3, and the stage-1 plan .artifacts/plans/2026-11-24-context-menu-hotbar-plan.md in ../taskboard-WT-fix-context-menu-hotbar (recreate on the branch if missing; landed branch ⇒ fix/context-menu-hotbar-v2).
2. Implement exactly per the plan, TDD. Diff confined to action-menu.slint + the hint derivation + tests; every commit standalone; new seams carry `// slint: <callback>`.
3. Gate: pre-commit hooks + scripts/run-quality-gates.sh cargo nextest run --workspace (background + poll; defer per the rule if contended). The full §10 suite is the dispatcher's.
4. No push, no PR. Never push to or merge main.
5. Backlog issues per [L](d); list the numbers.

Report: red→green evidence, per-gate results, deviations.
```

**Prompt A2.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk A2 of round 6 (branch fix/context-menu-hotbar).

[D] Long-command discipline (binding; docs/agent_dispatch.org; PR #852 + the #879/#894 flock-deferral rule + the all-cargo gate law): your gate is the pre-commit hooks plus scripts/run-quality-gates.sh cargo nextest run --workspace (flock-safe; background + poll; defer per the rule if contended). Your scope ends at PR-open: push, open the PR with gh, report the URL — the dispatcher owns gh pr checks --watch, mergeStateStatus CLEAN, teardown, at-merge closures.
[L] Round laws (binding): (a) the pin asserts hit-testability, not just visibility (render the menu scrolled and assert the bar's rows respond); (c) the M1 grammar unregressed (multi-bar, chevron, hint-keys on task menus); the habit hints' context is the habit bindings (a hint naming a task chord is a finding); (d) backlog issues immediately; report the numbers.

1. Read AGENTS.md, the scope report §A (normative), the dispatch plan §1/§3 (the code-quality mandate applies in full), the stage-1 plan; rebase onto main (fetch --prune; rebase onto origin/main; drop merged duplicates; push --force-with-lease if rewritten); review the branch diff versus the post-rebase base in ../taskboard-WT-fix-context-menu-hotbar.
2. Functional focus — this chunk's traps: (a) the z-order fix doesn't break the Flickable's scroll behavior (the menu body still scrolls under/around the bar); (b) the hint derivation reads the ACTIVE context at menu build (a stale-context hint is the #1311 bug's residue); (c) the fix is at the recorded level (a per-consumer overlay patch would re-create the duplication O-6 banned).
3. Code-quality mandate (verbatim from §1). Fixed on the branch.
4. Re-run scripts/run-quality-gates.sh cargo nextest run --workspace yourself (defer per the rule if contended); any failure is a finding.
5. Fix every issue on the branch (amend/reword).
6. Ship: push, open the PR to main with gh (body references #1309 #1311 — closures are the dispatcher's at merge), report the URL + verdict. Do NOT watch CI.
7. Backlog issues per [L](d); list the numbers.

Report: verdict, findings, fixes, PR URL.
```

## 4. Chunks A5a/A5b — the small p1s

**A5a — #1302 (`fix/scroll-to-focused`, S/M).** Covers: focus moving
out of the visible area never scrolls (all views; the scroll-to-focus
exists but is incomplete — the issue says so). Acceptance: walking
past the last visible row scrolls it into view (pinned per view
family); the N-3 focus contract composes; the incomplete path's
inventory (which views had it, which didn't) recorded. *(Standard
pattern; body references #1302. Traps: the scroll must not fight the
walk's stop ladder; kiosk views are in the inventory too.)*

**A5b — #1306 (`fix/timer-overlay-echo`, S).** Covers: every
SegmentedControl in the set-timer overlay fails to echo the picked
selection (the widget is deliberately stateless — the caller in
`timer-setter.slint` doesn't feed `selected-index` back). Acceptance:
picking a segment echoes immediately (structural pin on the
selected-index flow); the Today-line's correct switching is
unregressed; the other overlay choosers inventoried for the same
caller-side miss. *(Standard pattern; body references #1306. Traps:
fix at the caller; the widget's stateless contract is a design
decision — do not "fix" the widget.)*

## 5. Chunk J1 — habit tracking journey (`docs/habit-tracking-journey`)

```text
You are the stage-1 JOURNEY-PLANNING agent for round 6's habit tracking feature (#1305, branch docs/habit-tracking-journey) in /home/viktoria/src/taskboard. Your plans gate the round's feature heavyweight — the operator accepts them before A3 dispatches.

[D] Long-command discipline (binding; docs/agent_dispatch.org; PR #852 + the #879/#894 flock-deferral rule + the all-cargo gate law): docs-only stage — pre-commit hooks are your gate; commit landed work BEFORE any wait; long searches run backgrounded with useful work between polls.
[L] Round laws (binding): (a) the journey plan follows .artifacts/templates/ux-journey-plan.md citing the O-rulings (O-2 additive-only domain; O-7's habit posture); recorded decisions, never silent choices; (d) out-of-scope findings become `backlog:` issues immediately; report the numbers.
[R] Run scripts/worktree-doctor.sh from /home/viktoria/src/taskboard first (nonzero = STOP), then git worktree add -b docs/habit-tracking-journey ../taskboard-WT-docs-habit-tracking-journey origin/main (explicit start point per #1185; never without -b, never on main).

1. Read AGENTS.md, docs/ux_planning.org, the scope report §A-A3 (normative), issue #1305 (its findings section: the chain is absent by design at the domain layer — feature gap plus dead UI affordances), the habit domain surface (habit.rs, the B1 clock-bump rule, the O-1 window law), and the tracking surfaces that exist for tasks (the tracker grammar to mirror).
2. Design the feature end-to-end: the domain shape (habit time entries — additive per O-2: a new entry kind or a habit-side tracker state, recorded with the replay-determinism argument per the #986/#1095 precedents), the storage/changeset/sync wire additions (additive), the UI affordances (the play button wiring, the menu entry, the tracker display), and the semantics decisions (does habit tracking interact with the O-1 windows/streaks? recorded).
3. Write the journey plan (.artifacts/plans/2026-11-24-habit-tracking-ux-plan.md) + the A3 chunk plan (.artifacts/plans/2026-11-24-habit-time-tracking-plan.md) with US-n/S-k/W-x/R-x ids, wiring rows, the test catalogue (typed outcomes; the Σ property extended if the window semantics interact), and the sync-wire delta.
4. Commit as: docs(plan): the habit tracking journey and chunk plans. Do not implement; do not push.
5. Backlog issues per [L](d); list the numbers.

Report: plan paths, the domain-shape decision, the semantics decisions, GATE-PAUSED.
```

## 6. Chunk J2 — alarm window journey (`docs/alarm-window-journey`)

```text
You are the stage-1 JOURNEY-PLANNING agent for round 6's alarm window redesign (#1308, branch docs/alarm-window-journey) in /home/viktoria/src/taskboard. Your plan gates B1.

[D] Long-command discipline (binding; docs/agent_dispatch.org; PR #852 + the #879/#894 flock-deferral rule + the all-cargo gate law): docs-only stage — pre-commit hooks are your gate; commit landed work BEFORE any wait.
[L] Round laws (binding): (a) the journey plan follows the template citing the alarm-window posture (the r7 anchor-aware shape, #815's closed rulings); recorded decisions; (d) backlog issues immediately; report the numbers.
[R] Run scripts/worktree-doctor.sh from /home/viktoria/src/taskboard first (nonzero = STOP), then git worktree add -b docs/alarm-window-journey ../taskboard-WT-docs-alarm-window-journey origin/main (explicit start point; never without -b, never on main).

1. Read AGENTS.md, docs/ux_planning.org, the scope report §B (normative), issue #1308 (the design-tagged findings: cannot move, larger than contents, no visible buttons), and the alarm window's landed base (the r7 anchor-aware shape, the W1/W2 widget grammar, #1251's severing gap — E1 composes).
2. Design the redesign: the size/contents contract (content-sized or the recorded rationale), the move affordance (drag model vs the recorded alternative), the button visibility grammar (the W1 button model's roles), and the kiosk-posture notes.
3. Write the journey plan (.artifacts/plans/2026-11-24-alarm-window-ux-plan.md) + the B1 chunk plan (.artifacts/plans/2026-11-24-alarm-window-ux-impl-plan.md). Resolve every open question with a recorded decision.
4. Commit as: docs(plan): the alarm window journey and chunk plans. Do not implement; do not push.
5. Backlog issues per [L](d); list the numbers.

Report: plan paths, the design decisions, GATE-PAUSED.
```

## 7. Chunk A3 — habit time tracking (#1305, `feat/habit-time-tracking`) — journey-gated, L

Follows the journey-gated pattern (stage-2 "GATE CLEARED" from J1's
landed plans; stage-3 with both mandates). **Traps**: (a) the domain
additions are additive (O-2) and replay-deterministic (the #986/#1095
precedents — the Σ property extends if the window semantics
interact); (b) the sync wire carries the fields additively (a breaking
changeset is a shipping blocker); (c) the play button/menu entry/
tracker display are exactly the accepted wiring rows — the dead
affordances' removal-or-wiring decision is the plan's; (d) the
storage additions follow the migration-fixture discipline (#877's
landed helper — the next ALTER costs zero fixture edits, prove it).
Body references #1305.

## 8. Chunk B1 — alarm window UX (#1308, `feat/alarm-window-ux`) — journey-gated, M

Follows the journey-gated pattern from J2. **Traps**: (a) the size/
move/buttons contract per the accepted design; (b) the E1 severing
guard composes (the window_max probe twin lands with the redesigned
window or E1 catches it — sequencing recorded); (c) the anchor-aware
r7 semantics (no Done/Mute shape decisions) are preserved unless the
journey supersedes with a dated note. Body references #1308.

## 9. Chunks B2/B3 — the p2 fixes

**B2 — #1307 (`fix/timer-sound`, S/M).** Covers: Normal timers
structurally silent; the Alarm chime gated/degraded. Diagnosis-first:
the audio path (rodio is in the dependency graph) — where the sound
should fire, why it doesn't. Acceptance: the sound fires on timer
completion (a typed test at the seam — the audio sink is faked, the
trigger is pinned); the Alarm chime's gating explained and fixed per
the diagnosis; kiosk-posture notes (audio on a headless box is
environment-dependent — the muted-environment contract documented).
*(Standard pattern; body references #1307.)*

**B3 — #1247 (`fix/move-geometry-trio`, S).** Covers: the task
compact-move pair and board drag-drop share the habit move geometry
bug (midpoint slop) — **sequences after A1 lands** (A1's diagnosis is
the reused input; stage-1 verifies the shared geometry claim, fixes
all three consumers together, and the A1 pins unregressed). Acceptance:
the three consumers' move geometry pinned (the midpoint rule typed,
not pixel-fudged). *(Standard pattern; body references #1247.)*

## 10. Chunk C1 — UI residue bundle (#1289/#1184/#1115/#1221/#1190/#1191/#1194/#1286, `fix/ui-r56-residue`)

Covers, each body normative: **#1289 (p2)** — re-base the root
quick-row budget law on the measured registry (the #1184 saturation
follow-up; the law text lands with the measurement), **#1184's**
remaining shape decision if not subsumed, **#1115** (the armed
habit-remove staging survives the menu's Escape — the confirm
binding), **#1221** (the recur editor's invalid staged draft silent
on both surfaces), **#1190** (the export refusal renders a bare kind
index — a human label per the typed outcomes), **#1191** (the export
dialog's unreachable accepted arm — drop or wire per the body),
**#1194** (the StatusPanelOpen binding), **#1286** (the habit done
slot's a11y label says "Mark task done"). Acceptance: per-issue pins;
#1289's law re-base is recorded (the measured registry cited);
diffs confined to the named sites. *(Standard pattern; body
references all eight.)*

## 11. Chunk C2 — sync orphan lanes (#1256/#1255/#1291/#1158-remainder, `fix/sync-orphan-lanes`)

Covers: **#1256** (orphan-lane ops strand unattempted when zero boards
are owned/bound — the #1150 fix's zero-state sibling), **#1255** (the
Files connector has no orphan lane at all), **#1291** (the carried
deleted-entries section transiently lists a live row), plus #1158's
remainder if it survived round 5 (verify at stage 1). Acceptance: the
zero-board case drains (pinned), the files connector's lane exists
with the same semantics as the Deck one (one orphan law, two
connectors), the transient live-row listing pinned against; diffs
confined to the sync crates. *(Standard pattern; body references all
four; traps: the orphan law is stated once — a connector-specific
divergence needs the recorded reason.)*

## 12. Chunks D1/D2 — testing & CI residue

**D1 — test-support residue (#1264/#1269/#1267/#1273/#1271/#1293,
`test/test-support-residue`, M).** Covers: #1264 (fold the ~7 local
FakeClock/FrozenClock doubles onto one shared domain test_support
class), #1269 (deterministic entity mints in test_support so
app-layer tests stop composing strategies), #1267 (the age_phrase
bucket-boundary mutants need a fixed-instant boundary table),
#1273 (two raw mount sites in usability_components.rs onto the B4a
harness), #1271 (prune/normalize the historical zero-duration
HabitSnooze rows from the pre-#1211 CLI — a data migration decision
recorded), #1293 (the restore --from ambiguous-prefix candidates mix
entry-id uuids into a journal-selector — typed separation).
Acceptance: per-item fixes; the doubles' count drops (measured);
the migration decision recorded on #1271. *(Standard pattern; body
references all six.)*

**D2 — gate/CI residue (#1285/#1282/#1266/#1268/#1277/#1274/#1297,
`ci/gate-ci-residue`, M).** Covers: #1285 (the exact-name nomination
alias/bind mechanism — plan-named twins), #1282 (snake vs kebab
callback spelling in the plan-template grammar), #1266 (dash-cell
grammar with annotations), #1268 (the mutants lane's pdf-feature
window), #1277 (the doctor's locale sort warnings), **#1274 (pre-commit
hooks block behind the memory-gate lock — docs-only commits wait; the
dispatcher verifies this chunk's fix early — it changes every
chunk's commit latency)**, #1297 (the old-code duplication blocks in
status/export production files — the SonarCloud class). Acceptance:
the gate fixes carry self-tests (the N-A/B5/E1 precedent); #1274's
fix is proven (a docs-only commit during a held lock completes); the
law amendments state constraints. *(Standard pattern; body references
all seven.)*

## 13. Chunk E1 — severing guard (#1252/#1251, `ci/severing-guard`)

Covers: the CI structural guard — every `ui/views` view root carries
the severing max-width + a `window_max` probe twin (#1252), and
AlarmWindow gains both (#1251). Pairs with A3's landing (the guard
runs against the swept roots). Acceptance: the guard fails on a
root missing the sever (the negative case tested — a guard that
can't fail is decoration); AlarmWindow carries both; the view-root
inventory complete. *(Standard pattern; body references both.)*

## 14. Chunk E2 — chrono wrapper seam (#987, `refactor/chrono-wrapper-seam`)

Covers: the internal chrono wrapper seam (the #891 ruling's cheapen-
the-migration follow-up) — scope per the issue: which call sites
route through the seam, the seam's shape (a thin module the future
migration retargets), behavior-identical. Acceptance: the seam
lands with the call sites it names migrated (the issue's scoped
first step, not the whole workspace — stage-1 records the scope);
the corpus unchanged. *(Standard pattern; body references #987;
traps: no speculative full-workspace migration — the ruling was
"stay with a cheapened exit", the seam is that exit.)*

## 15. Chunk E3 — follow-up sweep (#1144-remainder/#1245/#1246/#1248/#1249/#1152-remainder/#1227-#1226-remainder/#1104-impl, `feat/followup-sweep`)

Covers: the wave-3 survivors — **stage-1 inventories** which of the
listed items survived round 5 (each verified against the tracker;
closed ones dropped with a reason) and groups the survivors into
coherent commits under the accepted family journeys (amendments
cited, not new plans): the restore bulk rows (#1245), the
ClearReminderRules CLI spelling (#1246), the status remediation
lanes (#1248/#1249), the heatmap/editor/kiosk remainders (#1144/
#1152/#1227/#1226), #1104's implementation if its design was
accepted. Acceptance: the inventory recorded; each survivor
implemented per its accepted journey rows; anything whose journey
row doesn't exist is a scope question to the dispatcher, not
silent growth. *(Standard pattern; the inventory is the stage-1
deliverable.)*

## 16. The stage-1 inventory verdicts (no chunks — dispatcher/bookkeeping)

#1239/#1241 (golden re-base + PNG encoding nondeterminism),
#1163 (insta names), #1290 (habit restore's newest-tombstone-only),
#1156-remainder, #1232-class leftovers: stage-1 of the touching
chunks verifies each against the tracker; round-5-closed items are
dropped with a reason in the touching chunk's report; genuine
survivors fold into E3 or are filed forward to round 7. #1137/
#1133/#1097-class items: verify closed (round-5 scope said so);
reopen only with new information.

## 17. Dispatcher runbook (binding)

Per `docs/agent_dispatch.org`: stage-exit verification between stages
(resume over redo, playbook §8); the full §10 suite between stage-2
landing and stage-3 ship of every code chunk; CI watch +
`mergeStateStatus CLEAN` + absolute-path teardown after each PR-open;
≤3 concurrent, staggered ≥3 min; **every cargo invocation through
`scripts/memory-gate.sh`** (the 2026-11-23 law — no un-gated cargo
command, including targeted tests); the J1/J2 gate is one sitting;
A2's law-escalation checkpoint and B3's A1-sequencing verified by
the dispatcher before the dependent stage dispatches; **#1274's
early verification** (the dispatcher commits a docs-only probe during
a held gate lock once D2's fix lands — the latency evidence recorded).

## 18. At-merge closures & bookkeeping (dispatcher-owned)

- A1 → #1310, #1304, #1301; A2 → #1309, #1311; A5a → #1302; A5b →
  #1306; A3 → #1305; B1 → #1308; B2 → #1307; B3 → #1247; C1 →
  #1289, #1184, #1115, #1221, #1190, #1191, #1194, #1286; C2 →
  #1256, #1255, #1291 (+ #1158-remainder if it survived); D1 →
  #1264, #1269, #1267, #1273, #1271, #1293; D2 → #1285, #1282,
  #1266, #1268, #1277, #1274, #1297; E1 → #1252, #1251; E2 → #987;
  E3 → its stage-1 inventory's surviving items (recorded per-issue).
- **Deliberately not dispatched here** (scope report §F): #1094
  (CRDT design round), the watch sets (#988/#983/#987-minus-E2,
  #975/#972/#977/#971, #1021, #1052, #919, #980/#357, #1079), the
  flaky armed/watchlist (#697/#650/#968/#336/#287/#384/#883/#1020/
  #926), the perf family (#131–#157 set), feature-scale items
  (#122/#121/#127/#181/#184/#185/#191/#193/#195/#198/#213/#215–#219/
  #224/#225/#444/#440/#494/#117/#639–#642/#680/#691/#700/#701/#715/
  #716/#723/#762/#769/#770/#775/#778/#782), C-6 deferrals
  (#807/#809/#812/#813/#819/#820), #113/#114/#115, #867/#1103
  (operator).

**What opens next**: round 7 (the E3 inventory's round-forward items +
the next user-review batch + the perf family if the operator ever
schedules it); the #1094 design round; #867's hosted evidence session.
