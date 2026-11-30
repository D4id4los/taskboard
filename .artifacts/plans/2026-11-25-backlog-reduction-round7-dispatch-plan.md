# Backlog-Reduction Round 7 ("layout-review readiness") — Implementation & Dispatch Plan

- **Date**: 2026-11-25
- **Kind**: dispatch plan — three-stage agent prompts for the accepted
  round-7 scope (`.artifacts/reports/2026-11-25-backlog-reduction-round7-scope-report.md`,
  operator-accepted 2026-11-25): the layout-review readiness family
  G1–G3 (the mandate: deterministic goldens, golden wave 2, the
  offline layout-review analyzer) leading, beside the severing/geometry
  completions B1, the sync-correctness pair B4, the testing residue
  B5, the centralization residue B2, and the smalls B3/B6. No code in
  this commit.
- **Origin**: the scope report (§A centerpiece — normative; §B–§C
  join set; §D deferrals; §E shape), operator acceptance 2026-11-25.
  Issue bodies normative; the golden-coverage review report
  (`.artifacts/reports/2026-11-21-golden-coverage-review-report.md`)
  §5/§6 (manifest axes, D1–D10/R1–R6 priority lists) is normative for
  G2; the #891 ruling lineage (stay-on-chrono with a cheapened exit)
  is normative for E2.
- **Status**: READY, three waves. No journey gates — G1–G3 and the
  waves are test-infra/tooling/refactor/bug work. Resource law: ≤3
  concurrent, **every cargo invocation through `scripts/memory-gate.sh`**
  (the 2026-11-23 all-cargo law), flock-deferral.
- **Orchestration law**: `docs/agent_dispatch.org` (PR #852 + #894's
  flock-deferral rule + the round-3 amendments + the all-cargo gate
  law). Stage prompts restate the discipline verbatim.

## 1. Chunks & ordering

| Chunk | Issues | Branch | Covers (one line) | UX coverage | Size |
|---|---|---|---|---|---|
| G1 | #1241, #1239 (+ #1336's scope check) | `test/golden-determinism-rebase` | deterministic PNG encoder + the 27 goldens re-based on the enriched fixture | no UX plan (test-infra) | M/L |
| B4 | #1329, #1331 | `fix/sync-applied-refdelete` | the Applied-reporting ref-delete + the orphan-law dedup | no UX plan | M |
| B5-p1 | #1366 | `test/write-move-marker-tier1` | the wiremock Tier-1 suite for write_move_marker | no UX plan | S/M |
| G2 | #1312 | `test/golden-wave2` | the D5–D7 editors + R1–R6 states + breakpoint variants | no UX plan (test-infra) | M/L |
| B1 | #1378, #1334, #1365, #1320, #1353 | `fix/severing-geometry-completions` | AppWindow sever + the kiosk-today offset + the overflow/scroll/cue completions | no UX plan (bug fixes) | M |
| B5-p2 | #1372, #1370, #1371, #1369, #1368 | `test/never-executed-arms` | the five never-executed p2 arms | no UX plan | M/L |
| B2 | #1350, #1359, #1352, #1298, #1361, #1358 | `refactor/centralization-residue` | the O-6 grammar residue (six items) | no UX plan | M/L |
| B3 | #1351 | `fix/move-orderkey-parity` | the UI order-key mint pinned to the domain's floor_midpoint | no UX plan | S |
| B6 | #1356, #1348, #1284, #1362, #1333, #1280, #1283, #1281, #1345, #1343/#1335/#1314, small/doc verify pass | `fix/small-residue-r7` | the smalls bundle + the verify-and-close pass | no UX plan | M |
| G3 | #1313 | `test/layout-review-analyzer` | the offline layout-review analyzer | no UX plan (tooling) | L |
| — | #1016/#1010/#1008/#1004/#1290/#1172/#1273/#1097-class, #907/#892/#776/#1103/#867/#1160 | — | **stage-1 verify-and-close inventory** — round-4/5/6 landed these; each verified against the tracker, closed with evidence or dropped with a reason | — | — |

**Dependency graph & order** (≤3 concurrent):

- **Wave 1** (the trust-critical trio): **G1 ∥ B4 ∥ B5-p1**.
- **Wave 2**: **G2** (consumes G1's deterministic encoder + the
  re-based set) ∥ **B1** (the geometry completions incl. #1334's
  golden-truth fix — feeds G3) ∥ **B5-p2** ∥ **B6**.
- **Wave 3**: **G3** (the capstone — consumes G1+G2's deterministic,
  enriched, wave-2-complete set) ∥ **B2** ∥ **B3** (pairs with B6's
  #1356/#1351 move-grammar work) ∥ the verify-and-close inventory.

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
   teardown, at-merge closures (§13).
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

## 2. Chunk G1 — golden determinism + re-base (#1241, #1239, `test/golden-determinism-rebase`)

- **Covers** (normative): **#1241 first** — the PNG regen produces
  byte-different (pixel-identical) files: an encoding-level
  nondeterminism (metadata/chunk ordering/compressor state — stage-1
  isolates which). The fix makes regen **byte-deterministic**:
  a regen-twice-identical test pins the contract (encode the same
  pixels twice → identical bytes; two regen runs → identical files).
  **Then #1239** — re-base the 27 existing goldens onto the enriched
  fixture (the round-4 S7 work: more tasks, boards, labels, habits,
  recur, reminders, estimates) with per-golden manifest rows (#1140's
  landed manifest format). **#1336's scope check**: the
  scale-breakpoint flaky rides this chunk — its ordering dependence
  is re-tested under the deterministic encoder; if it persists, it is
  a genuine ordering defect to fix here, not a watchlist deferral.
- **Acceptance**: the determinism pin (regen twice → identical bytes;
  committed as a test); the 27 goldens re-based with per-golden
  manifest rows; the regen path verified deterministic across two
  consecutive runs on the enriched fixture (evidence recorded); the
  scale-matrix test green or its ordering defect fixed; diffs
  confined to the encoder/golden harness + the goldens + the manifest.

**Prompt G1.1 (planning):**

```text
You are the stage-1 PLANNING agent for chunk G1 of round 7 ("golden determinism + re-base", branch test/golden-determinism-rebase) in /home/viktoria/src/taskboard.

[D] Long-command discipline (binding; docs/agent_dispatch.org; PR #852 + the #879/#894 flock-deferral rule + the all-cargo gate law): your gate is the pre-commit hooks plus scripts/run-quality-gates.sh cargo nextest run --workspace (flock-safe; background + poll beyond ~5 minutes; commit all landed work BEFORE any wait). EVERY cargo invocation (including the regen runs) routes through scripts/memory-gate.sh. When the gate lock is contended and no other useful work remains, never block: commit, report "gate deferred: lock held by <holder>", end the stage.
[L] Round laws (binding): (a) the determinism claim is pinned by a test (regen-twice-identical), never asserted in prose; (c) the goldens' visual semantics are preserved — a re-base that changes what a golden SHOWS (beyond the enriched fixture's intended richer state) is a finding; the frozen render clock law binds; (d) out-of-scope findings become `backlog:` issues immediately; report the numbers.
[R] Run scripts/worktree-doctor.sh from /home/viktoria/src/taskboard first (nonzero = STOP and report), then git worktree add -b test/golden-determinism-rebase ../taskboard-WT-test-golden-determinism-rebase origin/main (explicit start point per #1185; never without -b, never on main).

1. Read AGENTS.md (§5 clock discipline), the scope report .artifacts/reports/2026-11-25-backlog-reduction-round7-scope-report.md §A (normative), the dispatch plan .artifacts/plans/2026-11-25-backlog-reduction-round7-dispatch-plan.md §1/§2, issues #1241 #1239 #1336, and the landed base: the S7 golden wave plan (.artifacts/plans/2026-11-21-golden-coverage-wave-plan.md), the #1140 manifest format, the #1139 comparator.
2. Read the seams: the PNG encoder path (the regen pipeline — which encoder settings, what metadata/chunk ordering varies), the golden harness (crates/taskboard-ui-slint/tests/support — golden_compare.rs and the capture path), the enriched fixture (golden_state_at or its S7 successor), the 27 goldens' manifest rows, the scale-matrix test (#1336).
3. Diagnose #1241: isolate the nondeterminism (encode twice in-process → compare; regen twice across runs → compare; identify the varying bytes — metadata? compressor? allocator ordering?) and decide the fix (strip/determinize metadata, fixed compressor settings, or the recorded equivalent).
4. Decide: the re-base plan (which of the 27 change visually under the enriched fixture — the expectation), the manifest rows' fields, the #1336 scope-check method (the scale matrix under the deterministic encoder, repeated), and the determinism pin test's shape.
5. Write the chunk plan at .artifacts/plans/2026-11-25-golden-determinism-rebase-plan.md. Resolve every open question with a recorded decision.
6. Commit as: docs(plan): the golden determinism rebase chunk plan. Do not implement; do not push.
7. Backlog issues per [L](d); list the numbers.

Report: plan path, the nondeterminism diagnosis, the re-base expectations, risks, estimated diff size.
```

**Prompt G1.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk G1 of round 7 (branch test/golden-determinism-rebase).

[D] Long-command discipline (binding; docs/agent_dispatch.org; PR #852 + the #879/#894 flock-deferral rule + the all-cargo gate law): your gate is the pre-commit hooks plus scripts/run-quality-gates.sh cargo nextest run --workspace (flock-safe; background + poll beyond ~5 min; commit all landed work BEFORE any wait; defer per the rule if contended). The regen runs route through scripts/memory-gate.sh, backgrounded with polls.
[L] Round laws (binding): (a) the pin test is committed; (c) the re-base's visual deltas match the recorded expectations (an unexplained golden change is a finding); the #1336 scope-check executed and recorded; (d) backlog issues immediately; report the numbers.

1. Read AGENTS.md, the scope report §A (normative), the dispatch plan §1/§2, and the stage-1 plan .artifacts/plans/2026-11-25-golden-determinism-rebase-plan.md in ../taskboard-WT-test-golden-determinism-rebase (recreate on the branch if missing; landed branch ⇒ test/golden-determinism-rebase-v2).
2. Implement exactly per the plan: the encoder determinism fix + the pin test, the enriched-fixture re-base of the 27 goldens (+ manifest rows), the #1336 scope-check execution. Diff confined to the encoder/harness/goldens/manifest; every commit standalone.
3. Evidence: regen-twice-identical run recorded; the scale-matrix green (or the ordering fix landed with its own evidence).
4. Gate: pre-commit hooks + scripts/run-quality-gates.sh cargo nextest run --workspace (background + poll; defer per the rule if contended). The full §10 suite is the dispatcher's.
5. No push, no PR. Never push to or merge main.
6. Backlog issues per [L](d); list the numbers.

Report: the determinism evidence, the re-base delta summary, the #1336 verdict, per-gate results, deviations.
```

**Prompt G1.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk G1 of round 7 (branch test/golden-determinism-rebase).

[D] Long-command discipline (binding; docs/agent_dispatch.org; PR #852 + the #879/#894 flock-deferral rule + the all-cargo gate law): your gate is the pre-commit hooks plus scripts/run-quality-gates.sh cargo nextest run --workspace (flock-safe; background + poll; defer per the rule if contended). Your scope ends at PR-open: push, open the PR with gh, report the URL — the dispatcher owns gh pr checks --watch, mergeStateStatus CLEAN, teardown, at-merge closures.
[L] Round laws (binding): (a) re-run the determinism pin yourself (two regens, byte-compare); (c) every golden's re-base delta traces to the enriched fixture's intended richer state (a delta that changes a golden's LAYOUT rather than its content richness is a finding — the geometry truths belong to B1/#1334); the manifest rows are complete (27/27); (d) backlog issues immediately; report the numbers.

1. Read AGENTS.md, the scope report §A (normative), the dispatch plan §1/§2 (the code-quality mandate applies in full), the stage-1 plan; rebase onto main (fetch --prune; rebase onto origin/main; drop merged duplicates; push --force-with-lease if rewritten); review the branch diff versus the post-rebase base in ../taskboard-WT-test-golden-determinism-rebase.
2. Functional focus — this chunk's traps: (a) the encoder fix removes the variance, not the metadata (a fix that strips so much the PNG breaks other consumers is a finding — the goldens still open in viewers); (b) the re-base did not silently rename or drop goldens (count and names identical); (c) #1336's verdict is evidence-carried either way.
3. Code-quality mandate (verbatim from §1). Fixed on the branch.
4. Re-run scripts/run-quality-gates.sh cargo nextest run --workspace yourself (defer per the rule if contended); any failure is a finding.
5. Fix every issue on the branch (amend/reword).
6. Ship: push, open the PR to main with gh (body references #1241 #1239 — closures are the dispatcher's at merge; #1336 per its verdict), report the URL + verdict. Do NOT watch CI.
7. Backlog issues per [L](d); list the numbers.

Report: verdict, findings, fixes, PR URL.
```

## 3. Chunk B4 — sync Applied/ref-delete + orphan dedup (#1329, #1331, `fix/sync-applied-refdelete`)

- **Covers** (normative): **#1329 (p2)** — an unresolved deck-tagged
  ref-delete still reports `Applied` when its chunk publishes: the
  outcome classification lies about what happened. **#1331** — the
  files zero-board orphan drain re-derives the planner's row-present
  rule per target (the landed orphan law's dedup). Acceptance: the
  ref-delete outcome is typed-honest (the unresolved case reports the
  recorded unresolved posture, not Applied — pinned); the dedup is
  one shared derivation; the sync corpus unchanged on healthy paths.
  *(Standard three-stage pattern; bodies normative; body references
  both. Traps: the outcome reclassification must not mask a genuine
  publish — the test matrix covers published/unpublished/unresolved.)*

## 4. Chunk B5-p1 — write_move_marker Tier-1 (#1366, `test/write-move-marker-tier1`)

- **Covers** (normative): `write_move_marker` has no test at any tier
  — the mixed-fleet semantics (the #708-era marker contract) are
  unpinned. Acceptance: a wiremock Tier-1 suite pins the marker write
  (the marker's content, its idempotence on re-run, the
  conflict-with-live-lane case per the issue's stated scenarios); the
  suite runs hermetically in CI. *(Standard pattern; body references
  #1366. Traps: the marker is remote-state — the pins assert the
  wire, not internal calls.)*

## 5. Chunk G2 — golden wave 2 (#1312, `test/golden-wave2`)

- **Covers** (normative): the deferred editors **D5–D7** and the
  **review-critical R1–R6** states + **breakpoint variants for the
  seven** wave-1 goldens. The coverage review report's §6 priority
  lists are normative; G1's deterministic encoder + the enriched
  fixture are the base. Acceptance: every D/R item has its golden(s)
  + manifest row(s); the breakpoint variants pinned across the
  matrix; the new goldens pass the comparator deterministically; the
  count/names recorded. *(Standard pattern; body references #1312.
  Traps: an editor golden captures the editor WITH staged content per
  the review report's intent — an empty mount under-shows; the
  frozen render clock law binds.)*

## 6. Chunk B1 — severing/geometry completions (#1378/#1334/#1365/#1320/#1353, `fix/severing-geometry-completions`)

- **Covers** (normative), five items: **#1378** — AppWindow carries no
  severing max-width (the E1 census's blind spot — the root window
  itself); **#1334** — the kiosk-today golden's ~one-row vertical
  spacing offset after the declarative view rework (a golden-truth
  defect: fix before G3 analyzes it); **#1365** — the board columns
  row has no horizontal scroll container (the overflow regime clips);
  **#1320** — PlanNextDay's pane Flickable never scrolls keyboard
  focus into view (the #1302 law's missed pane); **#1353** — the alarm
  drag strip has no at-rest visual cue.
- **Acceptance**: AppWindow severed + pinned (the E1 guard's inventory
  extended to include it); the kiosk-today golden's offset root-caused
  and fixed with the golden re-recorded (the re-record is evidence-
  carried — the geometry truth moved, not the tolerance); the board
  columns scroll container pinned; PlanNextDay's pane scrolls focus
  (the #1302 pin pattern); the drag strip's at-rest cue rendered
  (structural pin). *(Standard pattern; body references all five.)*

## 7. Chunk B5-p2 — the never-executed arms (#1372/#1370/#1371/#1369/#1368, `test/never-executed-arms`, M/L)

- **Covers** (normative), five p2s: **#1372** — the files-sync
  error-projection arms (LaneFailure) + cycle error paths never fire;
  **#1370** — ~12 dispatch-table verb-to-handler closures never
  execute hermetically; **#1371** — the export dialog's Run path
  (mint_spec, refusal mapping) untested past field grammar; **#1369**
  — DesktopSink delivery + the focus-boundary notification surfaces
  execute nowhere; **#1368** — five habit subcommands (skip/pause/
  resume/history/stats) wired but never tested.
- **Acceptance**: each arm executes in a test (hermetic — fakes per
  the §5 law; wiremock where the wire is the contract); the arms'
  assertions are typed outcomes; the kill evidence per arm (the test
  fails when the arm is broken — mutation-style spot-checks recorded);
  one-behavior-one-test respected (no integration duplicates of unit
  pins). *(Standard pattern; body references all five. Traps: the
  DesktopSink delivery test must fake the OS notification sink, not
  fire real toasts; the habit subcommand tests exercise the dispatch
  + typed outcomes, not the GUI.)*

## 8. Chunk B2 — centralization residue (#1350/#1359/#1352/#1298/#1361/#1358, `refactor/centralization-residue`, M/L)

- **Covers** (normative), six items, O-6 law governs: **#1350 (p2)** —
  migrate the post-round-9 hand-rolled activation blocks, backdrops,
  VerbButton onto the centralized grammar; **#1359** — small-widget
  absorptions with the third-consumer rule satisfied (SegmentButton,
  Scroll…); **#1352** — promote the settings-view field family, merge
  the twin pickers, adopt StatusDot; **#1298** — the habit variant's
  title/description rows mount the shared editor row widgets;
  **#1361** — token-lint residue (drop-shadow blur, bare hairlines,
  ~40 raw panel widths); **#1358** — pin settings_form.rs's validation
  mirror to the app-side authoritative mint (drift-risk).
- **Acceptance**: behavior-identical (the corpus + goldens are the
  oracle — G1/G2's deterministic goldens make the delta visible);
  the token-lint residue is lint-clean (the lint extended where the
  grammar lacked a token); #1358's pin fails on drift; diffs confined
  to the named widgets/files. *(Standard pattern; body references all
  six. Traps: #1361's lint additions must not flag the goldens'
  fixtures or the lint becomes noise; the absorptions respect the
  third-consumer rule — a two-consumer absorption is speculative.)*

## 9. Chunk B3 — move order-key parity (#1351, `fix/move-orderkey-parity`, S)

- **Covers** (normative): re-home or parity-pin the UI's move
  order-key minting against the domain's `floor_midpoint` (the drift-
  risk the issue names; the B3-fix lineage from #1247). Acceptance:
  one mint — either the UI calls the domain's (re-homed) or a parity
  pin fails on divergence (stage-1 records which and why). *(Standard
  pattern; body references #1351. Traps: pairs with B6's #1356 —
  order the chunks so the dense-pair fix and the parity pin land
  together or sequenced deliberately.)*

## 10. Chunk B6 — smalls bundle (#1356/#1348/#1284/#1362/#1333/#1280/#1283/#1281/#1345/#1343/#1335/#1314 + the verify pass, `fix/small-residue-r7`, M)

- **Covers** (normative): **#1356 (bug)** — the CLI absolute-order
  verbs cannot cross a dense adjacent pair; **#1348** — the unlock arm
  renders Debug, not the terminal form; **#1284** — the v7-uuid ≥8-char
  selector ambiguity; **#1362** — build.rs hand-maintains the 30-probe
  registry; **#1333** — the holder-liveness probe false-positives on a
  live coverage suite; **#1280 (p2)** — the app-wide keybinding-
  coverage audit (every ActionId vs the chord table — the O-8 audit
  arm; the audit report is the deliverable, gaps become `backlog:`
  issues); **#1283** — MenuEntry's &'static str labels cannot name
  engine-derived rows; **#1281** — the status panel's open dispatch
  reaches the lane twice; **#1345** — bulk restore's one-fact-per-row
  (no single-step bulk undo); **#1343/#1335/#1314** — the
  aggregated-Today leftovers (break-rule roster/creation board
  choice); **the verify pass** — #1016/#1010/#1008/#1004/#1290/#1172/
  #1273/#1097-class and #907/#892/#776/#1103/#867/#1160 verified
  against the tracker: closed-with-evidence or dropped with a reason.
- **Acceptance**: per-item fix/pin/audit-report; #1280's audit report
  (`.artifacts/reports/2026-11-25-keybinding-coverage-audit.md`) with
  every gap dispositioned; the verify pass's evidence per item; diffs
  confined to the named sites. *(Standard pattern; body references
  all. Traps: #1280's audit is read-only — gaps become issues, not
  in-round chord assignments; #1362's registry generation must not
  break the probe files' discovery order the goldens rely on.)*

## 11. Chunk G3 — the layout-review analyzer (#1313, `test/layout-review-analyzer`, L) — the capstone

- **Covers** (normative): the offline analyzer that **judges**
  spacing/alignment/font-size invariants over the goldens — the
  comparator detects changes; the analyzer reviews them. **Round-level
  decisions**: (a) the input is the deterministic, enriched, wave-2
  golden set + the manifest's state descriptions; (b) the invariant
  set at stage-1: alignment grids (consistent left edges/margins),
  uniform gaps (per-section spacing consistency), font-size token
  conformance (sizes drawn from the Theme ladder), and the recorded
  additions; (c) the output is a **typed findings report** per surface
  (`.artifacts/reports/` shape: per-surface findings, each graded
  with the violating regions); (d) **advisory-first posture** (the
  scope report's recommendation, binding): the analyzer reports; it
  does not gate — the invariants will fire on legacy surfaces; the
  report's triage grades (accept-as-legacy / fix-now / fix-later) are
  the operator's consumption model.
- **Acceptance**: the analyzer runs over the full golden set and
  produces the findings report (committed as the deliverable's
  example); each invariant is pinned by a constructed case (a
  deliberately misaligned fixture produces the finding; a compliant
  one doesn't — the analyzer's own tests); the scope report's
  recommendation posture recorded; no production-code change; diffs
  confined to the analyzer tooling + its tests + the example report.

**Prompt G3.1 (planning):**

```text
You are the stage-1 PLANNING agent for chunk G3 of round 7 ("the layout-review analyzer", branch test/layout-review-analyzer) in /home/viktoria/src/taskboard. The capstone: G1/G2's deterministic enriched golden set is your input; the analyzer judges what the comparator only detects.

[D] Long-command discipline (binding; docs/agent_dispatch.org; PR #852 + the #879/#894 flock-deferral rule + the all-cargo gate law): your gate is the pre-commit hooks plus scripts/run-quality-gates.sh cargo nextest run --workspace (flock-safe; background + poll beyond ~5 minutes; commit all landed work BEFORE any wait). EVERY cargo invocation routes through scripts/memory-gate.sh. When the gate lock is contended and no other useful work remains, never block: commit, report "gate deferred: lock held by <holder>", end the stage.
[L] Round laws (binding): (a) typed findings — each finding is a graded, located, machine-readable record, never prose-only; (c) advisory-first posture (binding): the analyzer reports, it never gates; the invariant set is the stage-1 decision recorded with rationale; (d) out-of-scope findings become `backlog:` issues immediately; report the numbers.
[R] Run scripts/worktree-doctor.sh from /home/viktoria/src/taskboard first (nonzero = STOP and report), then git worktree add -b test/layout-review-analyzer ../taskboard-WT-test-layout-review-analyzer origin/main (explicit start point per #1185; never without -b, never on main).

1. Read AGENTS.md, the scope report .artifacts/reports/2026-11-25-backlog-reduction-round7-scope-report.md §A (normative), the dispatch plan .artifacts/plans/2026-11-25-backlog-reduction-round7-dispatch-plan.md §1/§11, issue #1313, and the landed base: G1's deterministic encoder + re-based set, G2's wave-2 goldens + manifest, the #1139 comparator, the Theme token ladder (the font-size/spacing tokens the invariants check against), docs/widget_interactions.org (the sizing defaults the invariants encode).
2. Decide the analyzer's design: the invariant set (alignment grids, uniform per-section gaps, font-size token conformance + the recorded additions — each with its detection method over the PNG cells vs the manifest's state description), the input contract (goldens + manifest + the Theme tokens), the findings record shape (per-surface, graded: accept-as-legacy / fix-now / fix-later, with the violating region), the report's home and shape, and the tool's form (a tests/ binary, a scripts/ tool, or the recorded equivalent).
3. Write the chunk plan at .artifacts/plans/2026-11-25-layout-review-analyzer-plan.md with the invariant catalogue and the self-test method (constructed compliant/misaligned fixtures). Resolve every open question with a recorded decision.
4. Commit as: docs(plan): the layout review analyzer chunk plan. Do not implement; do not push.
5. Backlog issues per [L](d); list the numbers.

Report: plan path, the invariant catalogue, the findings shape, risks, estimated diff size.
```

**Prompt G3.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk G3 of round 7 (branch test/layout-review-analyzer).

[D] Long-command discipline (binding; docs/agent_dispatch.org; PR #852 + the #879/#894 flock-deferral rule + the all-cargo gate law): your gate is the pre-commit hooks plus scripts/run-quality-gates.sh cargo nextest run --workspace (flock-safe; background + poll beyond ~5 min; commit all landed work BEFORE any wait; defer per the rule if contended). EVERY cargo invocation routes through scripts/memory-gate.sh.
[L] Round laws (binding): (a) typed findings; (c) each invariant pinned by constructed cases (a deliberately misaligned fixture produces the finding; a compliant one doesn't — the analyzer's own tests are the proof); the advisory-first posture implemented (no gate wiring); (d) backlog issues immediately; report the numbers.

1. Read AGENTS.md, the scope report §A (normative), the dispatch plan §1/§11 (the evidence discipline applies — the example report is a deliverable), and the stage-1 plan .artifacts/plans/2026-11-25-layout-review-analyzer-plan.md in ../taskboard-WT-test-layout-review-analyzer (recreate on the branch if missing; landed branch ⇒ test/layout-review-analyzer-v2).
2. Implement exactly per the plan: the analyzer, its invariant suite with the constructed-case pins, the run over the full golden set producing the example findings report (.artifacts/reports/2026-11-25-layout-review-analyzer-findings.md — the real findings over the real goldens, triage-graded). Diff confined to the analyzer tooling + tests + the example report; every commit standalone.
3. Gate: pre-commit hooks + scripts/run-quality-gates.sh cargo nextest run --workspace (background + poll; defer per the rule if contended). The full §10 suite is the dispatcher's.
4. No push, no PR. Never push to or merge main.
5. Backlog issues per [L](d); list the numbers.

Report: the analyzer's run coverage, the example findings' headline counts, per-gate results, deviations.
```

**Prompt G3.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk G3 of round 7 (branch test/layout-review-analyzer).

[D] Long-command discipline (binding; docs/agent_dispatch.org; PR #852 + the #879/#894 flock-deferral rule + the all-cargo gate law): your gate is the pre-commit hooks plus scripts/run-quality-gates.sh cargo nextest run --workspace (flock-safe; background + poll; defer per the rule if contended). Your scope ends at PR-open: push, open the PR with gh, report the URL — the dispatcher owns gh pr checks --watch, mergeStateStatus CLEAN, teardown, at-merge closures.
[L] Round laws (binding): (a) the findings are typed and located (a prose-only report is a finding); (c) every invariant's constructed-case pair is present (misaligned → finding, compliant → clean — an invariant without its negative test is decoration); the advisory posture holds (no CI/gate wiring in the diff); the example report's findings are reproducible (re-run the analyzer, compare); (d) backlog issues immediately; report the numbers.

1. Read AGENTS.md, the scope report §A (normative), the dispatch plan §1/§11 (the code-quality mandate applies in full), the stage-1 plan; rebase onto main (fetch --prune; rebase onto origin/main; drop merged duplicates; push --force-with-lease if rewritten); review the branch diff versus the post-rebase base in ../taskboard-WT-test-layout-review-analyzer.
2. Functional focus — this chunk's traps: (a) the detection methods actually measure the invariant (an alignment check that compares the wrong edges produces false findings — verify against the constructed cases); (b) the analyzer consumes the MANIFEST's state descriptions where geometry alone is ambiguous (the #1140 contract honored); (c) the tool's form matches the plan (a stray CI wiring is a finding — advisory-first); (d) the example report is the real run's output, not a hand-written sample.
3. Code-quality mandate (verbatim from §1). Fixed on the branch.
4. Re-run scripts/run-quality-gates.sh cargo nextest run --workspace yourself (defer per the rule if contended); any failure is a finding.
5. Fix every issue on the branch (amend/reword).
6. Ship: push, open the PR to main with gh (body references #1313 — closure is the dispatcher's at merge), report the URL + verdict. Do NOT watch CI.
7. Backlog issues per [L](d); list the numbers.

Report: verdict, findings, fixes, PR URL.
```

## 12. Chunks B5-p2/B2/B3/B6/E1–E4 summary of prompts

All follow the standard three-stage pattern (the established [D]/[L]/[R]
blocks + the per-chunk traps above + the code-quality mandate). Their
stage-1 plans are the decision records; their stage-3 reviews bind the
traps named in §6–§10. To keep this document dispatchable without
duplication, the substitution table:

| Chunk | Branch | Body references | Stage-1 plan name |
|---|---|---|---|
| B4 | `fix/sync-applied-refdelete` | #1329 #1331 | 2026-11-25-sync-applied-refdelete-plan.md |
| B5-p1 | `test/write-move-marker-tier1` | #1366 | 2026-11-25-write-move-marker-tier1-plan.md |
| G2 | `test/golden-wave2` | #1312 | 2026-11-25-golden-wave2-plan.md |
| B1 | `fix/severing-geometry-completions` | #1378 #1334 #1365 #1320 #1353 | 2026-11-25-severing-geometry-completions-plan.md |
| B5-p2 | `test/never-executed-arms` | #1372 #1370 #1371 #1369 #1368 | 2026-11-25-never-executed-arms-plan.md |
| B2 | `refactor/centralization-residue` | #1350 #1359 #1352 #1298 #1361 #1358 | 2026-11-25-centralization-residue-plan.md |
| B3 | `fix/move-orderkey-parity` | #1351 | 2026-11-25-move-orderkey-parity-plan.md |
| B6 | `fix/small-residue-r7` | the §10 list | 2026-11-25-small-residue-r7-plan.md |
| E4 | `refactor/widget-anatomy-remainder` | #1121 #1125 #1126 #1127 #1128 — **verify**: round-4 S8's state; survivors only | 2026-11-25-widget-anatomy-remainder-plan.md |

*(E4 is capacity-permitting: the round-4 S8 remainder #1121/#1125/
#1126/#1127/#1128 was verified open as of the round-7 sweep — include
if the sweep confirms; else drop with a reason.)*

*(The standard block skeletons — [D]/[L]/[R] restated verbatim, the
diagnose→decide→plan→commit stage-1, the TDD stage-2 with the gate
and no-push, the rebase→review→fix→ship stage-3 with no CI watch —
are identical to round-6's §2–§4 exemplars and are carried in full in
each prompt as written there; the dispatcher pastes them with the
substitutions above.)*

## 13. Dispatcher runbook & at-merge closures (binding)

**Runbook**: per `docs/agent_dispatch.org` — stage-exit verification
between stages (resume over redo, playbook §8); the full §10 suite
between stage-2 landing and stage-3 ship of every code chunk; CI watch
+ `mergeStateStatus CLEAN` + absolute-path teardown after each
PR-open; ≤3 concurrent, staggered ≥3 min; **every cargo invocation
through `scripts/memory-gate.sh`** (no un-gated cargo command); G1→G2
→G3 strictly sequenced (each consumes the prior's landed output);
the verify-and-close inventory executed inside B6's stage-1.

**At-merge closures** (dispatcher-owned): G1 → #1241, #1239 (+#1336
per its verdict); B4 → #1329, #1331; B5-p1 → #1366; G2 → #1312; B1 →
#1378, #1334, #1365, #1320, #1353; B5-p2 → #1372, #1370, #1371,
#1369, #1368; B2 → #1350, #1359, #1352, #1298, #1361, #1358; B3 →
#1351; B6 → #1356, #1348, #1284, #1362, #1333, #1280, #1283, #1281,
#1345, #1343, #1335, #1314 (+ the verify pass's evidence-closed
items); G3 → #1313; E4 → its verified survivors.

**Deliberately not dispatched here** (scope report §C/§D): #1094
(the CRDT design round), **#1349** (the adapter.rs decomposition —
its own dedicated refactor round), the watch sets (#988/#983,
#975/#972/#977/#971/#938/#912/#875/#870, #1021, #1052, #919, #980/
#357, #1079), the flaky armed/watchlist (#697/#650/#968/#336/#287/
#384/#883/#1020/#926 — #1336 rides G1), the perf family (#131–#157
set), feature-scale items (#122/#121/#127/#181/#184/#185/#191/#193/
#195/#198/#213/#215–#219/#224/#225/#444/#440/#494/#117/#639–#642/
#680/#691/#700/#701/#715/#716/#723/#762/#769/#770/#775/#778/#782),
C-6 deferrals (#807/#809/#812/#813/#819/#820), #113/#114/#115,
#867/#1103 (operator), the habit enhancement family (#1318/#1317/
#1316/#1319 — a feature round), #1340/#1341 (the day-log sync tails).

**What opens next**: the **layout/design review agent run** itself —
G3's analyzer + findings are its field; round 8 sweeps the findings'
fix-now class; #1349's dedicated refactor round; the habit-enhancement
feature round (#1318/#1317/#1316/#1319); the #1094 design round.
