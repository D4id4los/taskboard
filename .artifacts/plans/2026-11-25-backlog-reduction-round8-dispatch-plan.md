# Backlog-Reduction Round 8 ("review-agent field + the big split") — Implementation & Dispatch Plan

- **Date**: 2026-11-25
- **Kind**: dispatch plan — three-stage agent prompts for the accepted
  round-8 scope (`.artifacts/reports/2026-11-25-backlog-reduction-round8-scope-report.md`,
  operator-accepted 2026-11-25 **including E1's adapter.rs
  decomposition**): the review-agent family L1–L4 first, the GUI
  bug/design batch B1–B4, the journey-gated feature batch C1–C3, the
  CI/testing debt D1–D3, and the architecture tail E1–E3. No code in
  this commit.
- **Origin**: the scope report (§A–§E waves, §F deferrals, §G shape —
  normative), operator acceptance 2026-11-25 with the E1 inclusion
  ruling. Issue bodies normative. The G3 analyzer (landed) and its
  findings report are L1's input; the round-4/7 golden/manifest base
  is L3's input.
- **Status**: READY, three phases with four gates: the **#1419
  clip-focus law** (L1's, operator), the **C1 theme design** and the
  **C2/C3 journeys** (one sitting), **E3's #1341 ruling** (stage-1
  escalation), and **E1's module map** (dispatcher-confirmed like
  R4's). Resource law: ≤3 concurrent except **E1 is the exclusive
  lane** once it starts; every cargo invocation through
  `scripts/memory-gate.sh`; flock-deferral.
- **Orchestration law**: `docs/agent_dispatch.org` (PR #852 + #894's
  flock-deferral rule + the round-3 amendments + the 2026-11-23
  all-cargo gate law). Stage prompts restate the discipline
  verbatim.

## 1. Chunks & ordering

| Chunk | Issues | Branch | Covers (one line) | UX coverage | Size |
|---|---|---|---|---|---|
| L1 | #1418 + the C1 fix-now class + #1419 | `fix/clip-sentinel-law` | clip-sentinel classification + the ruled clip-focus law + the 27 fix-now fixes | no UX plan (bug fixes; the law is the gate) | M |
| L3 | #1392, #1390, #1382, #1416, #1414 | `test/golden-corpus-truth` | kiosk capture scale, name stems, probe rename, shadow disposition, contrast pairs | no UX plan | M |
| B1 | #1303 | `fix/edit-habit-entry` | the never-dispatched p1: edit-habit entry/cancel/title | no UX plan (p1 bug) | M |
| D1 | #1403, #1402, #1401, #1421, #1413, #1424 | `ci/scheduled-lanes-debt` | the three cut/failing lanes + toolchain sync + dead-man's switch + the clippy-lane fix | no UX plan | M/L |
| J-C1 | #1437 | `docs/theme-design-round` | the theme architecture design round | **design round → operator gate** | M (docs) |
| J-C2/C3 | #1438, #1436, #1428, #1440, #1439 | `docs/sound-today-colour-journeys` | the reminder-sound + Today/colour journeys + chunk plans | **journey plans** | M (docs) |
| J-B3 | #1430 | (amends the J3 habit-surface journey) | the habit repeat editor redesign journey amendment | **journey amendment** | S (docs) |
| L2 | #1417, #1410, #1409 | `test/analyzer-invariant-tier2` | the text-line estimator + contrast/hue + icon-size invariants | no UX plan | M |
| B2 | #1431, #1432 | `fix/dayreview-quota-bugs` | the mood/energy hardcode + the quota-kind model refresh | no UX plan | S/M |
| B4 | the stage-1 small inventory | `fix/ui-small-inventory` | the GUI small-fix survivors | no UX plan | S |
| E3 | #1363, #1340, #1341 | `docs/habit-sync-tails-ruling` | the habit-sync tails design + the #1341 ruling escalation | design doc → operator gate | M (docs) |
| C1-impl | #1437 | `feat/theme-support` | the theme implementation per the accepted design | the accepted design | L |
| C2-impl | #1438 | `feat/reminder-sound-semantics` | once-on-firing vs continuous-until-dismissed | the accepted journey | S/M |
| C3a | #1436 | `feat/today-two-column` | the two-column Today at large widths | the accepted journey | M |
| C3b | #1428, #1440, #1439 | `feat/schedule-colour-ux` | schedule start+due + the colour picker/palette | the accepted journey | M |
| D2 | #1374, #1373, #1375, #1367, #1324, #1405, #1404 | `test/hermetic-seam-suites` | the hermetic seam suites + docs | no UX plan | M |
| D3 | #1385 + the verify pass | `fix/move-marker-concurrency` | the marker RMW guard + the round-5/6/7 verify inventory | no UX plan | S |
| E2 | #1399, #1400 | `fix/move-ring-rehome` | the move-ring re-home + the tie determinism | no UX plan | S/M |
| E1 | #1349 | `refactor/adapter-decomposition` | adapter.rs (~18.9k lines) → an adapter/ module directory | no UX plan (mechanical split) | XL — EXCLUSIVE |
| L4 | #1415 | `fix/label-chip-contrast` | the chip text contrast rule (after L2's #1410 defines correct) | no UX plan | S |

**Dependency graph & order:**

- **Phase 0** (≤3 lanes): **J-C1 ∥ J-C2/C3 ∥ J-B3** (journey/design
  agents) ∥ **L1** (its gate is the operator's #1419 ruling — request
  it at dispatch) ∥ **L3** ∥ **B1**. D1 starts as a lane frees; the
  dispatcher runs **A6-style compressed items** (#1405/#1404 ride D2;
  #1103/#867 notes) opportunistically.
- **Gates**: (1) #1419's clip-focus law → L1's fix half; (2) the C1
  design + C2/C3 journeys + B3's amendment (one sitting); (3) E3's
  #1341 ruling; (4) E1's module map (dispatcher-confirmed).
- **Phase 1**: **L2** ∥ **B2** ∥ **D2** ∥ **E2** ∥ **E3** (docs) —
  and **E1 starts its exclusive lane** once ≤1 other lane runs (its
  stage-1 map is confirmed before stage 2's mechanical split).
- **Phase 2**: **L4** (after L2) ∥ **C1-impl** (if the design is
  accepted) ∥ **C2-impl** ∥ **C3a → C3b** ∥ **D3** ∥ **B4**.

**Dispatch mechanics**: one agent session per prompt, in order; never
two agents share a worktree; worktrees at
`../taskboard-WT-<flat-suffix>`, branched off the fetched origin with
`git worktree add -b <branch> ../taskboard-WT-<flat-suffix> origin/main`
(explicit start point per #1185; never without `-b`, never on `main`);
landed branch ⇒ resume on `<branch>-v2`; `scripts/worktree-doctor.sh`
first, every agent, nonzero = STOP.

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
   invocation** routes through `scripts/memory-gate.sh` (the
   2026-11-23 systemd-oomd law). The dispatcher runs the full AGENTS
   §10 suite between stage 2's landing and stage 3's ship; CI's Code
   Coverage check runs it authoritatively on the PR.
2. *Stage 3's scope ends at PR-open*: push, open the PR, report — the
   dispatcher owns `gh pr checks --watch`, `mergeStateStatus CLEAN`,
   teardown, at-merge closures (§14).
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

**UX completeness mandate** (stage 3, B3/C1-impl/C2-impl/C3a/C3b —
verbatim): re-run `scripts/ux-coverage.sh <journey-plan> --gate`
(step tokens are REQUIRED rows; MISSING on a claimed row is not
done); execute the walkthrough protocol over every P1 story with
evidence, then the six-heuristic pass; BLOCKER/MAJOR fixed on the
branch, MINOR to backlog issues. Reports a verdict.

**Journey-gated chunk pattern** (B3, C1-impl, C2-impl, C3a, C3b): the
J-agent lands the accepted journey/design plan + the chunk plan on
the chunk's branch; stage 2 opens "GATE CLEARED: the operator
accepted — implement exactly its wiring rows"; stage 3 carries both
mandates.

## 2. Chunk L1 — clip-sentinel law + the fix-now fixes (#1418, #1419, the C1 class, `fix/clip-sentinel-law`) — operator gate inside

- **Covers** (normative): **#1418** — the C1 clip-sentinel
  classification (scrollbar thumbs at 8 px vs real clips at ≥12 px —
  the analyzer's rubric needs the structural classifier so fix-now is
  precise); **the C1 fix-now class** (the 27 findings: flush panels —
  the #1365/#1378 severing class); **#1419 — the operator gate**: the
  board-columns scroll seek is blocked on the *clip-focus law* — the
  operator rules whether focusing an element inside a clipped
  container forces the container's scroll (a law: clipped focus
  auto-scrolls the nearest scrollable ancestor) or clipped-focus is a
  typed dead-end (the walk's stop ladder treats it as a stop with a
  typed signal). The ruling decides the fix shape for the board
  columns AND the law text.
- **Acceptance**: the classifier pinned (thumbs/classified-legacy vs
  real clips classified fix-now — constructed cases both ways); the
  27 fix-now findings fixed (each with a structural pin; the golden
  re-records carry dated notes); the ruled law implemented per the
  ruling (board-columns seek works or the typed dead-end surfaces)
  and added to the focus-law docs; the analyzer's C1 rubric updated
  to consume the classifier (future runs classify, not guess); diffs
  confined to the named sites + the classifier + the law docs.

**Prompt L1.1 (planning + the gate request):**

```text
You are the stage-1 PLANNING agent for chunk L1 of round 8 ("clip-sentinel law + the fix-now fixes", branch fix/clip-sentinel-law) in /home/viktoria/src/taskboard. Your plan carries the round's first OPERATOR GATE: the #1419 clip-focus law ruling — request it, do not assume it.

[D] Long-command discipline (binding; docs/agent_dispatch.org; PR #852 + the #879/#894 flock-deferral rule + the all-cargo gate law): your gate is the pre-commit hooks plus scripts/run-quality-gates.sh cargo nextest run --workspace (flock-safe; background + poll beyond ~5 minutes; commit all landed work BEFORE any wait). EVERY cargo invocation routes through scripts/memory-gate.sh. When the gate lock is contended and no other useful work remains, never block: commit, report "gate deferred: lock held by <holder>", end the stage.
[L] Round laws (binding): (a) the classifier's output is typed (thumb / real-clip / chrome-speck per the #1418 rubric), never prose; (c) the analyzer's C1 rubric is consumed, not re-derived — the classifier feeds it; the 27 fix-now findings are the work list (the findings report is the source of truth); (d) out-of-scope findings become `backlog:` issues immediately; report the numbers.
[R] Run scripts/worktree-doctor.sh from /home/viktoria/src/taskboard first (nonzero = STOP and report), then git worktree add -b fix/clip-sentinel-law ../taskboard-WT-fix-clip-sentinel-law origin/main (explicit start point per #1185; never without -b, never on main).

1. Read AGENTS.md, the scope report .artifacts/reports/2026-11-25-backlog-reduction-round8-scope-report.md §A-L1 (normative), the dispatch plan .artifacts/plans/2026-11-25-backlog-reduction-round8-dispatch-plan.md §1/§2, issues #1418 #1419, the analyzer findings report (.artifacts/reports/2026-11-25-layout-review-analyzer-findings.md — the C1 fix-now class is the work list), and the landed #1365/#1378 context.
2. Read the seams: the analyzer's C1 detector (scripts/layout_review.py — what it measures), the classified findings' sites (the flush panels), the scrollbar-thumb geometry, the board-columns scroll container (#1365's landed state) and the clip-focus interaction (#1419's blocked seek).
3. Decide: the classifier's detection method (constructed cases both ways per the G3 precedent), the 27 findings' fix shapes (grouped by class — the severing idiom where applicable), and THE GATE REQUEST: write the #1419 clip-focus law question as a decision-grade options record (option A: clipped focus auto-scrolls the nearest scrollable ancestor — the law text, the enforcement seam, the walk-ladder interaction; option B: clipped focus is a typed dead-end — the stop-ladder signal, what the user sees; exactly one recommendation). STOP the plan at the gate: the fix-half details wait for the ruling.
4. Write the chunk plan at .artifacts/plans/2026-11-25-clip-sentinel-law-plan.md with the gate request section explicit. Commit as: docs(plan): the clip sentinel law chunk plan. Do not implement; do not push.
5. Backlog issues per [L](d); list the numbers.

Report: plan path, the classifier design, the gate request summary, GATE-PAUSED (law ruling).
```

**Prompt L1.2 (implementation — dispatch after the operator's ruling):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk L1 of round 8 (branch fix/clip-sentinel-law). GATE CLEARED: the operator ruled the clip-focus law — implement exactly the recorded option.

[D] Long-command discipline (binding; docs/agent_dispatch.org; PR #852 + the #879/#894 flock-deferral rule + the all-cargo gate law): your gate is the pre-commit hooks plus scripts/run-quality-gates.sh cargo nextest run --workspace (flock-safe; background + poll beyond ~5 min; commit all landed work BEFORE any wait; defer per the rule if contended). EVERY cargo invocation routes through scripts/memory-gate.sh.
[L] Round laws (binding): (a) typed outcomes; (c) TDD — the classifier's constructed cases and the 27 fixes' pins fail pre-fix; the ruled law lands in the focus-law docs with the ruling's date; (d) backlog issues immediately; report the numbers.

1. Read AGENTS.md, the scope report §A-L1 (normative), the dispatch plan §1/§2, the stage-1 plan .artifacts/plans/2026-11-25-clip-sentinel-law-plan.md, and THE RECORDED RULING (the dispatcher provides it) in ../taskboard-WT-fix-clip-sentinel-law (recreate on the branch if missing; landed branch ⇒ fix/clip-sentinel-law-v2).
2. Implement exactly per the plan + ruling: the classifier, the 27 fix-now fixes grouped by class (each with its structural pin), the ruled law's implementation + doc text. Diff confined to the recorded sites; every commit standalone.
3. Gate: pre-commit hooks + scripts/run-quality-gates.sh cargo nextest run --workspace (background + poll; defer per the rule if contended). The full §10 suite is the dispatcher's.
4. No push, no PR. Never push to or merge main.
5. Backlog issues per [L](d); list the numbers.

Report: per-class fix evidence, the law implementation, per-gate results, deviations.
```

**Prompt L1.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk L1 of round 8 (branch fix/clip-sentinel-law).

[D] Long-command discipline (binding; docs/agent_dispatch.org; PR #852 + the #879/#894 flock-deferral rule + the all-cargo gate law): your gate is the pre-commit hooks plus scripts/run-quality-gates.sh cargo nextest run --workspace (flock-safe; background + poll; defer per the rule if contended). Your scope ends at PR-open: push, open the PR with gh, report the URL — the dispatcher owns gh pr checks --watch, mergeStateStatus CLEAN, teardown, at-merge closures.
[L] Round laws (binding): (a) typed outcomes; (c) the classifier's constructed cases exist both ways; the 27 findings each have a pin + a golden re-record where the fix changes a golden (dated notes); the ruled law's implementation matches the recorded option exactly (a law amendment beyond the ruling is a finding); re-run the analyzer's C1 detector over the fixed surfaces — the fix-now count must drop to zero or the residual is explained; (d) backlog issues immediately; report the numbers.

1. Read AGENTS.md, the scope report §A-L1 (normative), the dispatch plan §1/§2 (the code-quality mandate applies in full), the stage-1 plan + the recorded ruling; rebase onto main (fetch --prune; rebase onto origin/main; drop merged duplicates; push --force-with-lease if rewritten); review the branch diff versus the post-rebase base in ../taskboard-WT-fix-clip-sentinel-law.
2. Functional focus — this chunk's traps: (a) the classifier must not reclassify a real clip as a thumb (the 12 px rubric boundary is the pinned case); (b) the severing-idiom fixes follow the E1-census posture (a per-consumer patch is a finding); (c) the law doc's text is the operator's ruling verbatim-shaped, not a paraphrase that drifts.
3. Code-quality mandate (verbatim from §1). Fixed on the branch.
4. Re-run scripts/run-quality-gates.sh cargo nextest run --workspace yourself (defer per the rule if contended); any failure is a finding.
5. Fix every issue on the branch (amend/reword).
6. Ship: push, open the PR to main with gh (body references #1418 #1419 — closures are the dispatcher's at merge), report the URL + verdict. Do NOT watch CI.
7. Backlog issues per [L](d); list the numbers.

Report: verdict, findings, fixes, PR URL, the re-run C1 count.
```

## 3. Chunks L3/L4 — the corpus truth + the contrast bug

**L3 — golden corpus truth (#1392/#1390/#1382/#1416/#1414,
`test/golden-corpus-truth`, M).** Covers: **#1392** — the kiosk
goldens render at scale 1.0 while names/manifest claim 0.5 (the
capture-method bug: the review agent reads the manifest as truth —
fix the capture to match the claim or the claim to match the capture,
recorded); **#1390** — the golden name stems embed stale width/height
(rename with the manifest updated atomically; the ux-coverage/
analyzer path expectations updated — the #1070 lesson); **#1382** —
the probe rename the census mismatches (rename + census cell);
**#1416** — disposition the 8px drop-shadow sites against
`Theme.shadow-blur` (fix or waive per site, recorded); **#1414** —
token_tests' contrast pairs extended to the raised/hover surfaces.
Acceptance: manifest/names/truth aligned (a re-run of the analyzer +
the coverage gate over the corpus is the evidence); per-item pins.
*(Standard pattern; body references all five; traps: #1392's fix
direction is recorded — the kiosk goldens' purpose decides whether
0.5-scale captures or 1.0 names are truthful; #1390's rename updates
the analyzer's input paths atomically.)*

**L4 — #1415 (`fix/label-chip-contrast`, S) — after L2.** Covers: the
chip text colour rule derives from the label colour's luminance (the
typed rule: light-on-dark / dark-on-light by threshold — stage-1
records the threshold and its WCAG anchor); pinned per the #1410
invariant's contrast method (the constructed cases both ways); the
existing label-colour corpus re-checked (the #1440 colour work
composes later). *(Standard pattern; body references #1415; traps:
the rule lives where the chip renders — one site, not per-consumer.)*

## 4. Chunk B1 — the never-dispatched p1 (#1303, `fix/edit-habit-entry`)

- **Covers** (normative): the round-6 A4 chunk that never dispatched.
  Three compounding defects: Edit Habit from the habit context menu
  opens an **empty** editor (not the habit's values), titled with the
  board name; cancel returns to Board, not the originating view.
- **Acceptance**: Edit Habit opens the habit's editor populated (the
  title is the habit's name — structural pin); cancel returns to the
  originating view (the N-3 focus/back contract — journey pin);
  empty-editor regression impossible (the pin asserts populated
  fields, not just non-crash). *(Standard pattern; body references
  #1303; traps: the r9 H4 editor surface is the landed base — the
  entry wiring predates it; verify the current mount path first —
  the round-4 D3b work may have moved the site.)*

## 5. Chunk D1 — scheduled-lanes debt (#1403/#1402/#1401/#1421/#1413/#1424, `ci/scheduled-lanes-debt`, M/L)

- **Covers** (normative), the triage-first chunk: **#1403 (p2)** —
  the Nextcloud Integration stable leg fails at build weekly since
  10-21 (diagnose the build failure; fix or explicitly mothball the
  lane with an alarm — a permanently-red scheduled lane hides real
  signal); **#1402** — the Miri lane cut at 120 min (shrink scope /
  split / raise cap per evidence); **#1401 (p2)** — the mutation sweep
  cut at 240 min (same); **#1421 (p2)** — the local stable toolchain
  lags CI by one release (sync procedure documented + applied);
  **#1413 (p2)** — the dead-man's switch (a red/timed-out streak on
  any scheduled workflow is reported — a reporting workflow, not a
  new infra dependency); **#1424 (p2)** — the docs-only cold clippy
  outside the gate (the #1274 fix's residue — the hook's path
  detection). Acceptance: per-lane disposition recorded with evidence
  (fixed green / shrunk-with-rationale / mothballed-with-alarm); the
  dead-man's switch live (its own failure path tested); #1424's fix
  proven per the #1274 method. *(Standard pattern; body references
  all six; traps: #1413 must not become a second silent lane — its
  own red state must surface per its design.)*

## 6. The journey wave (J-C1, J-C2/C3, J-B3 — Phase 0 docs-only)

**Prompt J-C1 (theme design round, `docs/theme-design-round`):**

```text
You are the stage-1 DESIGN-ROUND agent for round 8's theme support (#1437, branch docs/theme-design-round) in /home/viktoria/src/taskboard. The issue scopes this as a design round: your deliverable is the theme architecture design → operator gate → C1-impl queues.

[D] Long-command discipline (binding; docs/agent_dispatch.org; PR #852 + the #879/#894 flock-deferral rule + the all-cargo gate law): docs-only stage — pre-commit hooks are your gate; commit landed work BEFORE any wait; long searches backgrounded with useful work between polls.
[L] Round laws (binding): (a) decision-grade design: the token lattice vs the current hard-coded palette, the switch surface, the persistence, the light theme's source (emacs leuven per the issue), the file-driven future; exactly one recommendation with alternatives recorded; (d) out-of-scope findings become `backlog:` issues immediately; report the numbers.
[R] Run scripts/worktree-doctor.sh from /home/viktoria/src/taskboard first (nonzero = STOP), then git worktree add -b docs/theme-design-round ../taskboard-WT-docs-theme-design-round origin/main (explicit start point per #1185; never without -b, never on main).

1. Read AGENTS.md, the scope report §C-C1 (normative), issue #1437, the Theme token ladder (the font-size/spacing/shadow tokens the analyzer checks), the colour grammar (the A1 mint, the #1440/#1439 colour work), and the widget base layer (where hard-coded colours live — the #1361 token-lint census).
2. Design: the theme token lattice (what becomes a token, what stays), the dark/light pair (current dark + leuven light), the switch surface (settings entry per the O-5 posture), the persistence key (the config lane), the file-driven extension path, and the migration shape for the ~40 hard-coded sites (#1361's census is the inventory).
3. Write the design doc (.artifacts/plans/2026-11-25-theme-support-design.md) + the C1-impl chunk plan skeleton (.artifacts/plans/2026-11-25-theme-support-impl-plan.md — completed at gate clearance). Resolve every open question with a recorded decision.
4. Commit as: docs(plan): the theme support design round. Do not implement; do not push.
5. Backlog issues per [L](d); list the numbers.

Report: the design's recommendation, the migration shape, GATE-PAUSED.
```

**Prompt J-C2/C3 (sound + Today/colour journeys,
`docs/sound-today-colour-journeys`):** same spine; origin: #1438
(reminders once-on-firing / alarms continuous-until-dismissed — the
#1307 fix's semantics completion; the audio posture #1322 recorded),
#1436 (two-column Today at large widths — the A1 aggregation contract
composes; stage-1 verifies the multi-board row set's two-column
shape), #1428 (schedule today/tomorrow sets start+due — the
day-window first/last rule), #1440/#1439 (the HSL/HSV picker two-way
+ the multi-tone palette — the colour grammar's A1 mint composes).
Plans: `2026-11-25-sound-today-colour-journeys-*.md` + chunk plans
for C2-impl/C3a/C3b.

**Prompt J-B3 (habit repeat editor amendment):** the J3 habit-surface
journey is amended (dated note) with #1430's redesign story: label
every control, replace the checkmark-row grammar with the labelled
control set the a11y findings demand; the B3 chunk plan completed;
branch: the J3 journey branch's `-v2` successor or a fresh
`docs/habit-repeat-amendment` branch off origin/main.

## 7. Chunks B2/B4 — the GUI bug pair + the small inventory

**B2 — #1431/#1432 (`fix/dayreview-quota-bugs`, S/M).** Covers:
**#1431** — the day-review walk never collects mood/energy ratings
(the record path hardcodes them — restore the collection per the
day-review journey's original grammar; the journey amendment cites
this fix); **#1432** — the quota-kind switch doesn't refresh the
pushed model (the r9-era models-pass wiring). Acceptance: both pinned
red-first (a rating change persists; a kind switch re-renders);
diffs confined to the named surfaces. *(Standard pattern; body
references both.)*

**B4 — the small inventory (`fix/ui-small-inventory`, S).** Stage-1
inventories the GUI small-fix survivors (#1429 right-click focus, the
#1208-class leftovers, anything the r5/r6 waves left) and groups
them; each survivor per its body. *(Standard pattern; the inventory
is the stage-1 deliverable; body references #1429.)*

## 8. Chunks D2/D3 — hermetic suites + the marker guard

**D2 — hermetic seam suites (#1374/#1373/#1375/#1367/#1324/#1405/
#1404, `test/hermetic-seam-suites`, M).** Covers: #1374 (the
boot/wiring seams — ui.rs resolvers, CommandSink::dispatch, main.rs
overrides), #1373 (status_remediation's hermetic suite), #1375 (the
repo_error constraint mapping table — four sqlx kinds), #1367 (the
find verb untested at any tier), #1324 (journey first-match clicks
order-fragile — the shared-label disambiguation), #1405 (the NUL-byte
literal makes the file "binary" — re-encode), #1404 (AGENTS.md §2/§6
gain the two files crates — docs). Acceptance: per-item suites/pins
(fails-when-broken evidence); #1404's doc edit consistent. *(Standard
pattern; body references all seven.)*

**D3 — marker concurrency + verify (#1385 + the verify pass,
`fix/move-marker-concurrency`, S).** Covers: **#1385 (p2)** —
write_move_marker's sidecar read-modify-write has no concurrency
guard (lost marker/lost update — the B5-p1 suite's finding); the
guard per the issue's recorded options (stage-1 decides: conditional
PUT / retry-with-recheck / the recorded equivalent). Plus the verify
pass: #1268/#1277/#1237/#1172/#1097-class items verified against the
tracker — closed-with-evidence or folded. *(Standard pattern; body
references #1385.)*

## 9. Chunk E2 — move-ring re-home + tie determinism (#1399/#1400, `fix/move-ring-rehome`, S/M)

- **Covers** (normative): **#1399** — re-home the move ring family
  (move_ring/live_boards/stacks_in_board) into taskboard-domain (the
  UI's minting vs the domain's floor_midpoint — the #1351 parity
  landed; this finishes the re-home); **#1400** — the
  insertion_order_after adjacency tie resolves by UUIDv7 mint-order
  luck (the determinism law: the tiebreak must be explicit —
  stage-1 records the deterministic key). Acceptance: the family
  lives in domain with the UI consuming it; the tie is deterministic
  and pinned; behavior-identical corpus. *(Standard pattern; body
  references both.)*

## 10. Chunk E1 — adapter.rs decomposition (#1349, `refactor/adapter-decomposition`) — EXCLUSIVE, XL

- **Covers** (normative): decompose `crates/taskboard-ui-slint/src/adapter.rs`
  (~18.9k production lines) into an `adapter/` module directory by
  surface family. **Mechanical discipline**: the split moves code and
  adjusts visibility/imports ONLY — no semantic edits, no drive-by
  fixes (findings become `backlog:` issues), no public-API changes
  (the crate's exports are identical). **The module map is the
  dispatcher gate** (stage-1 produces it; confirmed before stage 2's
  mechanical move).
- **Sequencing**: E1 dispatches in **Phase 2 as the exclusive lane**
  — all other UI-touching chunks land first, so the decomposition
  absorbs the round's state once and every future chunk pays the
  smaller files. While E1 runs, no other lane runs.
- **Acceptance**: the module map implemented (surface-family modules:
  board/today/habit/notification/settings/sync-status/... per the
  map); `cargo nextest list` identity (zero test-case changes); the
  goldens untouched (no render change — G1's determinism makes this
  provable: a post-split regen is byte-identical); clippy/fmt green;
  the public API unchanged; the file's line count post-split recorded
  (the target: no module over the recorded ceiling — stage-1 sets it).
  *(Standard pattern with the exclusive-lane note; body references
  #1349.)*

**Prompt E1.1 (planning — the map gate):**

```text
You are the stage-1 PLANNING agent for chunk E1 of round 8 ("adapter decomposition", branch refactor/adapter-decomposition) in /home/viktoria/src/taskboard. Your module map is a DISPATCHER GATE — confirmed before the mechanical split dispatches.

[D] Long-command discipline (binding; docs/agent_dispatch.org; PR #852 + the #879/#894 flock-deferral rule + the all-cargo gate law): your gate is the pre-commit hooks; the census greps run backgrounded with useful work between polls; commit landed work BEFORE any wait.
[L] Round laws (binding): (a) mechanical discipline — the split moves code and adjusts visibility/imports ONLY; no semantic edits, no public-API changes, no test-case changes; (c) the map is complete (every line of adapter.rs lands in exactly one module — no orphan regions, no duplicated homes); (d) out-of-scope findings become `backlog:` issues immediately; report the numbers.
[R] Run scripts/worktree-doctor.sh from /home/viktoria/src/taskboard first (nonzero = STOP), then git worktree add -b refactor/adapter-decomposition ../taskboard-WT-refactor-adapter-decomposition origin/main (explicit start point per #1185; never without -b, never on main).

1. Read AGENTS.md, the scope report §E-E1 (normative), the dispatch plan §1/§10, issue #1349, and the structure context: the crate's module tree, the adapter.rs region census (grep the surface-family markers — board/today/habit/notification/settings/sync-status/etc.), the E1 guard's census (#1252/#1362-landed).
2. Produce the module map: the adapter/ directory's module list, each module's line ranges (from the region census), the visibility/import adjustment notes, the per-module ceiling you set (recorded), and the regions that resist family assignment (their recorded home). The map is the reviewable artifact — complete, or the plan says what is ambiguous.
3. Write the chunk plan at .artifacts/plans/2026-11-25-adapter-decomposition-plan.md with the map as its center. Commit as: docs(plan): the adapter decomposition map. Do not implement; do not push. Report GATE-PAUSED (map confirmation).
4. Backlog issues per [L](d); list the numbers.

Report: the map summary, the ceiling, the ambiguous regions, GATE-PAUSED.
```

**Prompt E1.2 (implementation — after map confirmation; EXCLUSIVE lane):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk E1 of round 8 (branch refactor/adapter-decomposition). GATE CLEARED: the dispatcher confirmed the module map — execute the split exactly.

[D] Long-command discipline (binding; docs/agent_dispatch.org; PR #852 + the #879/#894 flock-deferral rule + the all-cargo gate law): your gate is the pre-commit hooks plus scripts/run-quality-gates.sh cargo nextest run --workspace (flock-safe; background + poll beyond ~5 min; commit all landed work BEFORE any wait; defer per the rule if contended). EVERY cargo invocation routes through scripts/memory-gate.sh. YOUR LANE IS EXCLUSIVE: no other chunk runs beside you; your builds own the box within the gate.
[L] Round laws (binding): (a) mechanical only — visibility/import adjustments; zero semantic edits (a behavior hunk in the diff is a shipping blocker); zero test-case changes (the nextest list identity diff is the evidence); zero public-API changes; (d) findings become `backlog:` issues — NEVER drive-by fixes; report the numbers.

1. Read AGENTS.md, the scope report §E-E1 (normative), the dispatch plan §1/§10, and the confirmed map in .artifacts/plans/2026-11-25-adapter-decomposition-plan.md in ../taskboard-WT-refactor-adapter-decomposition (recreate on the branch if missing; landed branch ⇒ refactor/adapter-decomposition-v2).
2. Execute the split per-module commits (git mv semantics preserved; the adapter.rs file becomes the module root re-exports). After the split: the nextest-list identity diff, the byte-identical golden regen proof (G1's determinism makes this the render-identity evidence), clippy/fmt green.
3. Gate: pre-commit hooks + scripts/run-quality-gates.sh cargo nextest run --workspace (background + poll; defer per the rule if contended). The full §10 suite is the dispatcher's.
4. No push, no PR. Never push to or merge main.
5. Findings become `backlog:` issues — never drive-by fixes; list the numbers.

Report: the split summary (module count/line spread), the identity evidences, per-gate results, deviations.
```

**Prompt E1.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk E1 of round 8 (branch refactor/adapter-decomposition).

[D] Long-command discipline (binding; docs/agent_dispatch.org; PR #852 + the #879/#894 flock-deferral rule + the all-cargo gate law): your gate is the pre-commit hooks plus scripts/run-quality-gates.sh cargo nextest run --workspace (flock-safe; background + poll; defer per the rule if contended). Your scope ends at PR-open: push, open the PR with gh, report the URL — the dispatcher owns gh pr checks --watch, mergeStateStatus CLEAN, teardown, at-merge closures.
[L] Round laws (binding): (a) re-derive the identity evidences yourself (nextest list diff; a golden regen byte-compare); (c) every module respects the map (a region in a different home than the map records is a finding); the per-module ceiling holds; zero semantic hunks (review every non-import hunk); (d) backlog issues immediately; report the numbers.

1. Read AGENTS.md, the scope report §E-E1 (normative), the dispatch plan §1/§10 (the code-quality mandate applies in full), the confirmed map; rebase onto main (fetch --prune; rebase onto origin/main; drop merged duplicates; push --force-with-lease if rewritten); review the branch diff versus the post-rebase base in ../taskboard-WT-refactor-adapter-decomposition.
2. Functional focus — this chunk's traps: (a) the module root's re-exports keep the crate's public API identical (the workspace's other crates compile unchanged — proof: the full suite); (b) #[cfg(test)] modules moved with their regions (a test module left behind in adapter.rs is a finding); (c) the in-file test modules the #1357 issue describes are placed per the map (that issue's own restructure is a follow-up, not this chunk).
3. Code-quality mandate (verbatim from §1). Fixed on the branch.
4. Re-run scripts/run-quality-gates.sh cargo nextest run --workspace yourself (defer per the rule if contended); any failure is a finding.
5. Fix every issue on the branch (amend/reword).
6. Ship: push, open the PR to main with gh (body references #1349 — closure is the dispatcher's at merge; the body notes #1357's follow-up relationship), report the URL + verdict. Do NOT watch CI.
7. Backlog issues per [L](d); list the numbers.

Report: verdict, findings, fixes, PR URL, the identity evidence.
```

## 11. Chunk E3 — habit-sync tails design (#1363/#1340/#1341, `docs/habit-sync-tails-ruling`) — operator gate on #1341

```text
You are the stage-1 DESIGN agent for chunk E3 of round 8 ("habit-sync tails", branch docs/habit-sync-tails-ruling) in /home/viktoria/src/taskboard. Your deliverable carries an OPERATOR GATE: the #1341 semantics ruling.

[D] Long-command discipline (binding; docs/agent_dispatch.org; PR #852 + the #879/#894 flock-deferral rule + the all-cargo gate law): docs-only stage — pre-commit hooks are your gate; commit landed work BEFORE any wait.
[L] Round laws (binding): (a) decision-grade: options + trade-offs + exactly one recommendation per open question; recorded reality (file:line or repro); (d) out-of-scope findings become `backlog:` issues immediately; report the numbers.
[R] Run scripts/worktree-doctor.sh from /home/viktoria/src/taskboard first (nonzero = STOP), then git worktree add -b docs/habit-sync-tails-ruling ../taskboard-WT-docs-habit-sync-tails-ruling origin/main (explicit start point per #1185; never without -b, never on main).

1. Read AGENTS.md, the scope report §E-E3 (normative), issues #1363 #1340 #1341, and the landed base: the A3 habit-time-tracking chain (domain/storage/sync wire), the files sidecar connector's lane structure, the B1 clock-bump rule.
2. Decide: (a) #1363 — the files sidecar's habit-time lane: implement the lane or record the deferred Deck-only boundary (recommendation + rationale); (b) #1340 — the day-log overlay's sync lane question (device-local vs synced per-day completions — the semantics decision with the sync-wire cost); (c) #1341 — THE GATE: the week/month undo divergence (a LogHabit undo on non-anchor windows diverges day-log attribution) — options + trade-offs + exactly one recommendation.
3. Write the design doc (.artifacts/plans/2026-11-25-habit-sync-tails-design.md). Commit as: docs(plan): the habit sync tails design. Do not implement; do not push. Report GATE-PAUSED (#1341 ruling; #1363/#1340 dispositions confirmed).
4. Backlog issues per [L](d); list the numbers.

Report: the three decisions/recommendations, GATE-PAUSED.
```

*(E3's implementation, if the rulings authorize work, queues as
follow-up chunks in round 9 — not dispatched here; the design doc is
the deliverable. #1094's CRDT round stays separate.)*

## 12. Chunks C1-impl/C2-impl/C3a/C3b — the journey/design-gated implementations (Phase 2)

Follow the established journey-gated pattern (stage-2 "GATE CLEARED";
stage-3 both mandates). Substitutions:

- **C1-impl** (`feat/theme-support`, from J-C1's accepted design +
  completed impl plan): traps: (a) the ~40 hard-coded sites migrate
  per #1361's census (the token-lint lint extended where the lattice
  lacks a token); (b) the leuven light theme's contrast pairs pass
  the #1414-extended token tests; (c) the switch surface + persistence
  key per the design; the file-driven future stays a recorded
  extension. Body references #1437.
- **C2-impl** (`feat/reminder-sound-semantics`, from J-C2/C3's
  journey): traps: (a) once-on-firing vs continuous-until-dismissed is
  the ruled contract per kind; (b) the audio sink seam (the #1307
  fake) pins both behaviors; (c) kiosk posture documented. Body
  references #1438.
- **C3a** (`feat/today-two-column`, from the journey): traps: (a) the
  two-column shape composes with the A1 aggregation contract
  (multi-board rows in both columns' ordering recorded); (b) the
  breakpoint(s) per the journey; (c) the severing guard (E1-census)
  covers the new layout arm. Body references #1436.
- **C3b** (`feat/schedule-colour-ux`, from the journey): traps: (a)
  #1428's start+due writes use the day-window first/last rule (the
  N-4 law); (b) the HSL/HSV picker is two-way with the HEX field (the
  colour grammar's A1 mint owns conversion); (c) the multi-tone
  palette derives incrementally per #1439's recorded derivation. Body
  references #1428 #1440 #1439.

## 13. Chunks L2/B2/B4/D1/D2/D3/E2 prompts

All follow the standard three-stage pattern ([D]/[L]/[R] verbatim;
diagnose→decide→plan→commit stage-1; TDD stage-2; rebase→review→fix→
ship stage-3) with the covers/acceptance/traps from §3–§10 and these
plan names:

| Chunk | Stage-1 plan name |
|---|---|
| L2 | 2026-11-25-analyzer-invariant-tier2-plan.md |
| B2 | 2026-11-25-dayreview-quota-bugs-plan.md |
| B4 | 2026-11-25-ui-small-inventory-plan.md |
| D1 | 2026-11-25-scheduled-lanes-debt-plan.md |
| D2 | 2026-11-25-hermetic-seam-suites-plan.md |
| D3 | 2026-11-25-move-marker-concurrency-plan.md |
| E2 | 2026-11-25-move-ring-rehome-plan.md |
| L4 | 2026-11-25-label-chip-contrast-plan.md |
| B1 | 2026-11-25-edit-habit-entry-plan.md |
| E3 | 2026-11-25-habit-sync-tails-design.md (design doc) |

PR bodies reference the chunk's issues; closures are the dispatcher's
at merge.

## 14. Dispatcher runbook & at-merge closures (binding)

**Runbook**: per `docs/agent_dispatch.org` — stage-exit verification
between stages (resume over redo, playbook §8); the full §10 suite
between stage-2 landing and stage-3 ship of every code chunk; CI watch
+ `mergeStateStatus CLEAN` + absolute-path teardown after each
PR-open; ≤3 concurrent except E1's exclusive lane; **every cargo
invocation through `scripts/memory-gate.sh`**; the four gates
(#1419 law, the C1 design + C2/C3 journeys + B3 amendment, E3's
#1341 ruling, E1's map) verified recorded before the dependent
stages dispatch; **#1274's probe repeated** once D2's residue fix
lands if applicable.

**At-merge closures** (dispatcher-owned): L1 → #1418, #1419 (+#1365/
#1378-class fix-now residuals as recorded); L3 → #1392, #1390, #1382,
#1416, #1414; L4 → #1415; B1 → #1303; B2 → #1431, #1432; B4 → its
inventory survivors; D1 → #1403, #1402, #1401, #1421, #1413, #1424;
D2 → #1374, #1373, #1375, #1367, #1324, #1405, #1404; D3 → #1385 (+
verify-pass closures); E2 → #1399, #1400; E1 → #1349; C1-impl →
#1437; C2-impl → #1438; C3a → #1436; C3b → #1428, #1440, #1439; E3 →
#1363/#1340 close or carry per the accepted dispositions (#1341 stays
open until its implementation lands per the ruling, with the ruling
comment posted).

**Deliberately not dispatched here** (scope report §F): #1094 (the
CRDT design round), #1357 (the lib.rs restructure — E1's follow-up),
the watch sets, the flaky armed/watchlist, the perf family
(#131–#157 set), the feature-scale items, C-6 deferrals, #113/#114/
#115, #867/#1103 (operator), the habit enhancement family
(#1318/#1317/#1316/#1319).

**What opens next**: **the layout/design review agent run** (the
field is prepared; its findings' fix-now class sweeps in round 9);
#1357's lib.rs restructure (rides the E1 split's follow-up); round 9
sweeps whatever this round defers; the habit-enhancement family
(#1318/#1317/#1316/#1319) when the operator schedules it.
