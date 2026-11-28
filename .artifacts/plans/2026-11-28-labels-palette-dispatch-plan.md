# Labels palette (colour×tone grid + enlarged picker) — Dispatch Plan & Agent Prompts

- **Date**: 2026-11-28
- **Kind**: dispatch plan — three-stage agent prompts (planning →
  implementation → review) for the 2 chunks of the labels palette
  redesign (#1598 and the swatch half of #1460). No code in this
  commit.
- **Origin**: the design round
  `.artifacts/reports/2026-11-28-labels-palette-design-report.md`
  (§2 grid, §3 picker, §3.6 seam delta, §6 risks, §8 decisions) and the
  UX journey plan
  `.artifacts/plans/2026-11-28-labels-palette-ux-journey-plan.md`
  (US-40, US-41, W-1…W-6, R-1/R-2). Status is PARTIALLY READY: both
  origins are **DRAFT pending operator acceptance** — no chunk is
  dispatchable until the operator accepts the journey plan (the
  AGENTS §7 gate: an accepted UX journey plan must exist before a
  dispatch plan may chunk the work).
- **Status**: PARTIALLY READY — chunks 1–2 gated on the operator's
  acceptance of the journey plan; nothing is deliberately deferred
  beyond the report §8/§9 non-goals (board-bar strip follow-up and
  touch-friendly sizing live in their backlog homes).

## 1. Chunks & ordering

| Chunk | Origin slice | Branch | Covers | UX coverage | Size |
|---|---|---|---|---|---|
| 1 | report §2, journey plan US-40, W-1/W-2 | `feat/labels-palette-grid` | the palette grid component + flat-index mapping in `labels-overlay.slint`; replaces the 27-cell swatch row; grid keyboard roving cursor; 32 px cells / 4 px gaps; commit/discard buttons get their own row; no picker change | US-40/S1–S3, W-1, W-2 (S3's probe test may land here or in chunk 2 — stage 1 records which) | M |
| 2 | report §3, journey plan US-41, W-3/W-4/W-6 + report §3.5 | `feat/labels-picker-enlarge` | picker → vertical pair (SV area 100 %×64 px above hue bar 100 %×24 px) below the square decision; preview echo 16→32 px; mask-walk extent 6→9; goldens regen (D7 + new form-open); probe regen | US-41/S1–S3, W-3, W-4, W-6 | M |

**Dependency graph**: chunk 2 depends on chunk 1's landed form layout
(both touch `labels-overlay.slint`'s form mount and the same walk
extent arithmetic) — serial dispatch, chunk 2 re-based off the
then-current `origin/main` after chunk 1's PR lands. Chunk 1 is
independently shippable (it fixes the #1598 overflow alone).

**Dispatch mechanics**: one agent session per prompt, in order
(N.1 → N.2 → N.3 within a chunk); never two agents share a worktree.
Every chunk works in `../taskboard-WT-<branch>` next to the project
root (AGENTS §8), branched off the then-current `main`, no PR ever
stacked. **Branch names are never reused after their PR lands**
(AGENTS §8, issue #415): a resume/second round works on
`<branch>-v2`, never on the landed branch. Create worktrees with
`git worktree add -b <branch> ../taskboard-WT-<branch>` (never
`git worktree add <path> main`). Disk hygiene: any agent creating or
recreating a worktree runs `scripts/worktree-doctor.sh` from the main
checkout first — nonzero exit stops the chunk; stage 3 removes the
worktree as its final handoff task.

**Shared execution model** (binding for every chunk):

**Long-command discipline** *(binding for every chunk, every stage —
full law: `docs/agent_dispatch.org`)*: a subagent is killed after
~600s without observable activity, so long silent commands kill
working agents.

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
6. *Resource law*: at most **3 concurrent work-performing agents per
   box**, staggered ≥3 minutes apart; the dispatcher's full §10 suite
   counts as ONE slot toward the cap. Every real build routes through
   `scripts/memory-gate.sh`; the full §10 suite keeps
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
   (recreates it on the branch if missing), implements per the approved
   plan — TDD, every commit standalone (rebase-merge hygiene), fast
   gate green per the long-command discipline above (the dispatcher
   owns the full suite). Implement exactly the wiring inventory rows
   this chunk claims (W-1/W-2 or W-3/W-4/W-6), embed journey-step
   tokens in test names, and run
   `scripts/ux-coverage.sh .artifacts/plans/2026-11-28-labels-palette-ux-journey-plan.md --gate`
   before reporting done (MISSING on a claimed row is not done; the
   plan's 5 DRAFT-state MISSING rows must be FOUND/BOUND after the
   chunk that owns them). Does **not** push or open a PR. Reports
   deviations.
3. **Stage 3 — review agent**: **begins by rebasing onto `main`**
   (`git fetch origin --prune`, rebase onto `origin/main`, push
   `--force-with-lease` if history was rewritten), reviews the full
   branch diff versus the **post-rebase** base against the chunk's
   acceptance criteria + AGENTS rules **plus the mandate below**,
   re-runs the fast gate, fixes every finding on the branch (amend/
   reword, never duplicate-subject fixups). **Its scope ends at
   PR-open**: push, open the PR with `gh`, report the URL — the
   *dispatcher* owns `gh pr checks --watch`, the `mergeStateStatus
   CLEAN` verification, **the teardown** (`git -C
   /home/viktoria/nextcloud/viktoria/programming/taskboard worktree
   remove --force ../taskboard-WT-<branch>`, confirmed via
   `git worktree list`), and at-merge issue closures. Stage 3
   additionally carries the **UX completeness mandate**: re-run the
   gate above; then execute the walkthrough protocol
   (docs/ux_planning.org §2.4) over every P1 story — the four
   walkthrough questions per step with evidence, then the
   six-heuristic pass over touched surfaces; BLOCKER/MAJOR findings
   fixed on the branch, MINOR findings become backlog issues. Reports
   a verdict. Never merges; never touches `main`.

**Code-quality mandate** (stage 3, every chunk): beyond functional
review, evaluate (a) code quality: naming, comment discipline
(comments state constraints, not narration), idiomatic use of the
approved stack, no dead code or speculative generality, test quality
per AGENTS §5; (b) the Single Responsibility Principle: the crate-role
boundaries of AGENTS §2 are the SRP line — a boundary violation is an
SRP violation (the UI stays a dumb presentation client: no colour
math, no model mutation in slint); (c) a single level of abstraction
per function body. Findings are fixed on the branch like any other
finding.

## 2. Chunk 1 — the palette grid (`feat/labels-palette-grid`)

- **Covers**: report §2 (normative: §2.1 mapping, §2.2 geometry,
  §2.3 states, §2.4 keyboard, §2.5 narrow-dialog posture, §2.6 kiosk);
  journey plan US-40/S1–S3, W-1, W-2. Files:
  `crates/taskboard-ui-slint/ui/compositions/labels-overlay.slint`
  (the form's swatch row → grid; commit/discard row separation), the
  new grid component (composition-local or `ui/widgets/` per stage-1
  call). **Non-goals**: no picker change, no adapter/model change
  (`swatch-clicked(int)` flat index and `swatch-selected` travel
  verbatim), no goldens (chunk 2 owns regen; chunk 1's stage 1
  records whether the D7 golden's committed pixels change — if the
  form-closed render is untouched, no regen is owed here).
- **Acceptance**: `us40_s1_grid_cell_click_reseeds_the_draft`,
  `us40_s2_grid_keyboard_reseeds_the_draft` green;
  `us29_s1_swatch_row_shows_the_tone_ladder_grid` green verbatim
  (27-row model + exact-hex re-seed unchanged); the #1598 probe
  (grid's right edge ≤ panel inner right edge with the form open)
  green; fmt/clippy/nextest green; no adapter or domain diff.

**Chunk-specific traps** (stage 3 functional focus): the Slint
width-binding min==max trap — every grid cell length bound via explicit
`min-width`/`max-width`, never a bare `width:` inside a layout (#1598's
root cause class); the flat index mapping is `col·3+row` — a
row-major transpose silently re-seeds wrong tones and `us29_s1`'s
`swatch_clicked(3)` assertion catches it, do not touch that test;
`swatch-selected`'s changed-handler re-seeds the colour field text —
the grid must keep that edge firing.

**Prompt 1.1 (planning):**

```text
You are the stage-1 PLANNING agent for chunk 1 of the labels-palette round ("the palette grid", branch feat/labels-palette-grid) in the taskboard repo at /home/viktoria/nextcloud/viktoria/programming/taskboard (work from a worktree, never the main checkout).

Precondition: the operator has ACCEPTED .artifacts/plans/2026-11-28-labels-palette-ux-journey-plan.md (status line reads ACCEPTED) and the design round .artifacts/reports/2026-11-28-labels-palette-design-report.md is accepted. If not, STOP and report instead of planning.

1. Read AGENTS.md, then the design report §2 (normative) and §3.4/§3.6, the journey plan (US-40, W-1/W-2, §7 zero-delta), and the dispatch plan .artifacts/plans/2026-11-28-labels-palette-dispatch-plan.md §1/§2.
2. Read the current seams: crates/taskboard-ui-slint/ui/compositions/labels-overlay.slint (the if (root.form-open) mount, the swatch row, the MaskWalkFacts extent), src/presentation.rs derived_swatches/tone_ladder, ui/compositions/colour-picker.slint (grammar reference for FocusScope drag/tab patterns), and the tests you must not break: tests/journeys/schedule_colour_journeys.rs::us29_s1_swatch_row_shows_the_tone_ladder_grid, tests/journeys/golden_visuals.rs::the_labels_overlay_golden_holds, tests/inventory/seam_inventory.rs.
3. Run scripts/worktree-doctor.sh from the main checkout first (nonzero exit = STOP and report), then create the worktree with git worktree add -b feat/labels-palette-grid ../taskboard-WT-feat-labels-palette-grid off the fetched origin/main.
4. Write a detailed TDD-first plan at .artifacts/plans/<today>-labels-palette-grid-plan.md: the grid component's shape (GridLayout vs nested rows), the explicit min-width/max-width binding spelling, the roving-cursor keyboard grammar, the probe test for the #1598 edge law, which chunk owns us40_s3's probe test. Resolve every open question with a recorded decision; deviations from the origin need a recorded reason.
5. Commit it as: docs(plan): labels palette grid chunk plan. Do not implement; do not push.
6. Backlog issues: open/comment on `backlog:` GitHub issues autonomously for any out-of-scope finding (AGENTS §7 standing authorization); list the issue numbers in your report.

Report: plan path, decisions, risks, estimated diff size.
```

**Prompt 1.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk 1 of the labels-palette round ("the palette grid").

1. Read AGENTS.md, the design report §2/§3.4/§3.6, the journey plan (US-40, W-1/W-2), the dispatch plan .artifacts/plans/2026-11-28-labels-palette-dispatch-plan.md §1/§2, and the stage-1 plan in the worktree ../taskboard-WT-feat-labels-palette-grid (branch feat/labels-palette-grid). Recreate the worktree on that branch if missing.
2. Implement exactly per the approved plan, TDD, every commit standalone. Hard rules: SPDX AGPL-3.0-only header on new .slint files; no colour math in slint (the model's flat index is the contract); every cell length an explicit min-width/max-width token binding, never a bare width: in a layout; no sleeps in tests, no text assertions, typed outcomes only; us29_s1 must pass verbatim.
3. Write the journey tests us40_s1_grid_cell_click_reseeds_the_draft and us40_s2_grid_keyboard_reseeds_the_draft in tests/journeys/labels_palette_journeys.rs (new file, journey-harness style). Run the fast gate per the long-command discipline above (pre-commit hooks + scripts/run-quality-gates.sh cargo nextest run --workspace; background + poll; flock deferral per item 3), then scripts/ux-coverage.sh .artifacts/plans/2026-11-28-labels-palette-ux-journey-plan.md --gate: US-40/S1 and US-40/S2 must read FOUND (the remaining MISSING rows belong to chunk 2 — report the counts).
4. No push, no PR. Never push to or merge main.
5. Backlog issues autonomously per AGENTS §7; list numbers.

Report: per-gate results, gate counts, deviations.
```

**Prompt 1.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk 1 of the labels-palette round (branch feat/labels-palette-grid).

1. Read AGENTS.md, the design report §2/§3.4/§3.6, the journey plan, the dispatch plan §1/§2 (the code-quality mandate applies to you), and the stage-1 plan; then review the full branch diff (git diff origin/main...HEAD) in ../taskboard-WT-feat-labels-palette-grid.
2. Functional focus — the chunk-specific traps: (a) any bare width: binding on a layout child reintroduces the #1598 overflow class — check every length binding in the new grid; (b) the flat index is col*3+row (ladder-major) — a transposed mapping is caught by us29_s1's swatch_clicked(3) assertion, which must pass VERBATIM (not weakened, not re-derived); (c) swatch-selected's field re-seed edge still fires on grid selection; (d) the mask walk consumption arithmetic still lands on commit/discard (the form-open extent may legitimately change only if the stage-1 plan recorded it — verify against its decision); (e) no adapter/domain/colour-model diff exists.
3. Code-quality mandate: (a) code quality — naming, comment discipline (constraints, not narration), no dead code or speculative generality, test quality per AGENTS §5; (b) SRP: the UI stays a dumb presentation client — no colour math or model mutation in slint, the crate boundaries of AGENTS §2 hold; (c) one level of abstraction per function body. Fix findings on the branch.
4. Re-run the fast gate yourself (pre-commit hooks + scripts/run-quality-gates.sh cargo nextest run --workspace) and scripts/ux-coverage.sh <journey plan> --gate; any failure is a finding.
5. Fix every issue directly on the branch (amend/reword — no duplicate-subject fixups).
6. Ship: push the branch, open the PR to main with gh (Refs #1598, #1460), then report — you do NOT watch CI (the dispatcher owns gh pr checks --watch). main is protected: never merge.
7. Backlog issues autonomously per AGENTS §7; list numbers.
8. Teardown: from the main checkout, git -C /home/viktoria/nextcloud/viktoria/programming/taskboard worktree remove --force ../taskboard-WT-feat-labels-palette-grid; confirm via git worktree list.

Report: verdict, findings, fixes, PR URL, worktree-removed confirmation. Never merge; never touch main.
```

## 3. Chunk 2 — the enlarged picker + integration (`feat/labels-picker-enlarge`)

- **Covers**: report §3 (normative: §3.1 below-placement, §3.2 sizes,
  §3.3 dialog layout, §3.4 swatch-row fate, §3.5 walk extent 6→9, §3.6
  zero seam delta) and §4 accessibility; journey plan US-41/S1–S3,
  W-3, W-4, W-6. Files:
  `ui/compositions/colour-picker.slint` (vertical pair; the labels
  mount's geometry — keep the component's seam/callback surface
  identical so the schedule-colour plan's US-28 tests hold),
  `labels-overlay.slint` (preview echo 16→32 px, mask extent, form
  stack order), goldens. **Non-goals**: no new callback/ActionId, no
  board-bar picker change, no kiosk branch.
- **Acceptance**: `us41_s1_sv_drag_writes_the_draft_hex` and
  `us41_s2_hue_drag_writes_the_draft_hex` green;
  `us41_s3` reads BOUND via the plan's test-alias (us28_s4 passes
  verbatim); us28_s1–s3 pass verbatim; D7 golden regenerated
  (`TASKBOARD_REGEN_GOLDENS=1`, regen-run designed failure honoured)
  plus a new form-open golden; the walk probes green with extent 9;
  fmt/clippy/nextest green; full ux-coverage gate: 0 MISSING/AMBIGUOUS.

**Chunk-specific traps** (stage 3 functional focus): the tab-order
flip (square before strip) is the accepted US-40/41 ruling — review it
as intended, not drift; the picker's callback surface must not change
(the schedule-colour plan's us28 tests are the contract); the mask
extent 6→9 must land in the SAME commit as the new tab stops (a missed
stop strands the walk before the commit pair — the detail_focus
overlay walk probes are the detectors); the regen protocol's
post-write failure is by design, never "fixed"; the preview echo's
growth must not re-seed the colour field (the mount-only-read rule).

**Prompt 2.1 (planning):**

```text
You are the stage-1 PLANNING agent for chunk 2 of the labels-palette round ("the enlarged picker + integration", branch feat/labels-picker-enlarge) in the taskboard repo at /home/viktoria/nextcloud/viktoria/programming/taskboard.

Precondition: chunk 1's PR has landed (the grid is on origin/main) and the journey plan is ACCEPTED. If not, STOP and report.

1. Read AGENTS.md, the design report §3/§4/§6 (normative), the journey plan (US-41, W-3/W-4/W-6, the test-alias line), the dispatch plan §1/§3.
2. Read the seams: ui/compositions/colour-picker.slint (the whole file — the projection discipline and the keyboard grammar), ui/compositions/labels-overlay.slint (the picker mount, the preview echo, watch-extent), the adapter seams in src/adapter/seams/task.rs (labels_overlay_hue_picked / labels_overlay_sat_val_picked — unchanged), and the tests you must not break: schedule_colour_journeys.rs us28_s1–s4, golden_visuals.rs the_labels_overlay_golden_holds, detail_focus_journeys.rs overlay walk probes, tests/probes/editor_inset_probe_tests.rs.
3. Run scripts/worktree-doctor.sh from the main checkout (nonzero = STOP), then git worktree add -b feat/labels-picker-enlarge ../taskboard-WT-feat-labels-picker-enlarge off the fetched origin/main.
4. Write the TDD-first plan at .artifacts/plans/<today>-labels-picker-enlarge-plan.md: the vertical pair's exact geometry bindings, the walk-extent arithmetic and which commit lands it in, the goldens regen checklist (which goldens, the regen protocol), the probe assertions for the ≥2/3-width law. Resolve every open question; deviations need recorded reasons.
5. Commit as: docs(plan): labels picker enlargement chunk plan. No implementation; no push.
6. Backlog issues autonomously (AGENTS §7); list numbers.

Report: plan path, decisions, risks, estimated diff size.
```

**Prompt 2.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk 2 of the labels-palette round ("the enlarged picker + integration").

1. Read AGENTS.md, the design report §3/§4/§6, the journey plan, the dispatch plan §1/§3, and the stage-1 plan in ../taskboard-WT-feat-labels-picker-enlarge (branch feat/labels-picker-enlarge). Recreate the worktree if missing.
2. Implement per the approved plan, TDD, standalone commits. Hard rules: the picker's callbacks/hue-sat-val semantics byte-identical (us28_s1–s4 verbatim); the walk extent 6→9 lands with the tab stops in one commit; preview echo growth never re-seeds the field; SPDX headers; no sleeps, no text assertions.
3. Tests: write us41_s1_sv_drag_writes_the_draft_hex and us41_s2_hue_drag_writes_the_draft_hex in tests/journeys/labels_palette_journeys.rs; regenerate the D7 golden and add the form-open golden via TASKBOARD_REGEN_GOLDENS=1 (the regen run's post-write failure is by design — commit the PNGs, never "fix" the marker); review the PNG diff before landing. Run the fast gate per the long-command discipline, then scripts/ux-coverage.sh <journey plan> --gate: 0 MISSING/AMBIGUOUS/INVENTORY-MISS is done.
4. No push, no PR.
5. Backlog issues autonomously; list numbers.

Report: per-gate results, gate counts, the golden diff summary, deviations.
```

**Prompt 2.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk 2 of the labels-palette round (branch feat/labels-picker-enlarge).

1. Read AGENTS.md, the design report §3/§4/§6, the journey plan, the dispatch plan §1/§3 (code-quality mandate applies), and the stage-1 plan; review git diff origin/main...HEAD in ../taskboard-WT-feat-labels-picker-enlarge.
2. Functional focus — chunk-specific traps: (a) the picker's callback surface unchanged (us28_s1–s4 pass verbatim); (b) the tab-order flip (square→strip) is the accepted ruling — it must be PRESENT, and the walk extent 9 consumed correctly by the overlay walk probes; (c) the hue bar sits below the SV area and the pair spans the inner width (the probe pins it); (d) the committed goldens match the regen protocol (a regen marker test passing = red flag); (e) the form-open render stays inside the panel at every reachable width.
3. Code-quality mandate (verbatim from §1): code quality, SRP (dumb presentation client — no colour math in slint), one abstraction level per body. Fix findings on the branch.
4. Re-run the fast gate and scripts/ux-coverage.sh <journey plan> --gate yourself; any failure is a finding.
5. Fix on the branch (amend/reword).
6. Ship: push, open the PR to main (Refs #1598, #1460), report the URL — do NOT watch CI.
7. Backlog issues autonomously; list numbers.
8. Teardown: git -C /home/viktoria/nextcloud/viktoria/programming/taskboard worktree remove --force ../taskboard-WT-feat-labels-picker-enlarge (confirm via git worktree list).

Report: verdict, findings, fixes, PR URL, worktree-removed confirmation. Never merge; never touch main.
```

## 4. Completion bookkeeping

- Chunk 1 closes #1598's grid half (comment with the PR link; the
  issue closes at merge by the dispatcher) and delivers #1460's swatch
  half (32 px cells) — #1460 closes when chunk 1 lands.
- Chunk 2 closes #1598's picker half; #1598 closes when chunk 2 lands.
- **Deliberately not dispatched here**: the board-bar colour strip's
  grid adoption (design report §8 decision 5 — its own backlog issue);
  touch-friendly sizing (standing backlog); the micro-window Flickable
  fallback (report §2.5, unreachable regime).
- What opens next: nothing scheduled — the census slice updates ride
  the chunks themselves.
