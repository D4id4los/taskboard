# [Plan] The two un-reddened #2179 census bite-proofs get discriminating oracles (#2290)

- **Date**: 2026-12-23
- **Kind**: chunk plan — three-stage agent prompts (planning done here →
  implementation → review) for the single test-only chunk of issue
  **#2290**: two of #2179's five census bite-proofs cannot redden their
  named tests as spelled; this chunk lands the replacement oracles.
  No code in this commit (the plan commit is docs-only).
- **Origin**: issue
  [`#2290`](https://github.com/D4id4los/taskboard/issues/2290) (the
  stage-2 finding from chunk #2179); `.artifacts/plans/2026-12-22-activation-latch-sites-plan.md`
  §4 (branch copy on `refactor/activation-latch-sites-2026-12-22`; the
  dispatcher repoints it at main after the merge) — its five
  bite-proofs are the protocol this plan corrects; AGENTS.md §5; the
  operator's 2026-12-23 dispatch brief.
- **Status**: **READY, strictly sequenced after #2179's PR merges.**
  Every fact below is measured on the collapsed #2179 head
  (`69c46ea3a`, read in its lane read-only); the replacement oracles
  bite the COLLAPSED code. Stage 2 must not start before #2179's PR
  is merged into `main` (the precondition check is in the stage-2
  prompt). One measured correction already dissolves half the issue —
  **a test that already discriminates proof 2 exists on the #2179
  head** (`row7_importance_cell_return_opens_the_picker`), so proof 2
  needs ZERO new bytes: its oracle is re-pointed and verified by a
  bite-proof run, not written. Proof 1's inversion direction has no
  existing discriminator (the survey is §1.3) and gets the one new
  test of §2.1.

**One-behaviour-one-test note (AGENTS §5)**: the reservation's
*consult* behaviour (bare Return yields to the focused stop) stays
pinned by the existing rows (row3/row4/row7/row8); the new test pins
the *publish* discipline (the census counts exactly the focused
publishers) — a distinct behaviour at the same site, at the same
(journey) layer, because the slint `changed` edge only fires in a
mounted window. Nothing is duplicated; nothing is weakened.

## 1. The gap, measured on the #2179 head (`69c46ea3a`)

All line numbers below are on the collapsed head
(`refactor/activation-latch-sites-2026-12-22`, commit `69c46ea3a`).
The census arithmetic lives in exactly one place since the collapse:
`ActivationLatch::step` (`crates/taskboard-ui-slint/ui/editing-facts.slint:83-98`)
— the re-baseline arm (generation mismatch) pays
`delta: focused ? 1 : 0`, the edge arm (focused ≠ counted) pays
`delta: focused ? 1 : -1` — and the per-counter wrappers
(`edge` → `EditingFacts.activation-focus-count`, editing-facts.slint:100-105).
The consult is the key doorway's reservation
(`crates/taskboard-ui-slint/src/adapter/sync.rs:529-547`):
`reserved` is `activation-focus-count > 0 || switcher-focus-count > 0`
(gated by menu/palette/bare-Return-or-Space, `src/keyscope.rs:701`),
and **`reserved` is consulted only in the `Resolution::Action` arm**
(sync.rs:539-543, `return false` = yield to the focused widget).
`Resolution::Unhandled` never consults it.

### 1.1 Proof 2 (dropdown) — diagnosis CONFIRMED, and the mesh already exists

- **Confirmed by construction**: `us94_s3_open_state_grey_field_ring_and_grey_panel`
  (`tests/journeys/m2c_option_switcher_chrome_journeys.rs:531`) mounts
  `run_journey` → `UiSettings::default()` → the Standard preset, whose
  `TaskTitleEdit @ TaskDetail` row binds **F2**
  (`src/keymap/presets.rs:843`, `STANDARD_S0B`). Bare Return in the
  TaskDetail chain resolves `Unhandled`, the intercept never reaches
  the `reserved` consult, and the stroke yields to the focused
  dropdown field whose widget-internal ladder opens the flyout. No
  perturbation of the dropdown census can redden this test — its
  Return path never consults the census.
- **The mesh already exists**: `row7_importance_cell_return_opens_the_picker`
  (`tests/journeys/detail_focus_journeys.rs:201`) mounts **Emacs**,
  walks the detail ladder to the importance dropdown field, and presses
  bare Return. Under Emacs, `TaskTitleEdit @ TaskDetail` binds
  **Return** (`presets.rs:1405`, `EMACS_S0B` — the no-claimant
  fallback row its own comment describes), so the resolver answers
  `Action(TaskTitleEdit)` and the consult fires. The walk
  (`open_detail_first_card` + `walk_to`, detail_focus_journeys.rs:50-84)
  abandons only **activation-stop-site** publishers — the title, due
  and scheduled cells are all `LabeledValueRow` cell-mode rows hosting
  `ActivationStop` (`ui/widgets/labeled-value-row.slint:281`) — whose
  net contribution is 0 when only the **dropdown** site
  (`ui/widgets/dropdown.slint:485-486`, the field-scope's
  `changed activation-focused` edge) is flipped. The census at row7's
  consult is therefore **exactly the importance field's own
  contribution**: 1 unperturbed (re-baseline arm, delta 1 — the
  field's first touch on the current generation), 0 under either
  spelled flip (inversion pays 0 at the re-baseline arm; the drop pays
  nothing). Count 0 → not reserved → `route(TaskTitleEdit)` → the
  title editor arms → row7's first assert
  (`!title_edit_open`, detail_focus_journeys.rs:212-215) fails RED.
  Unperturbed: count 1 → reserved → yield → the field's own ladder
  opens the picker → GREEN. **row7 discriminates the dropdown flip in
  both directions, on today's tree, unchanged by the collapse.**
- Consequence: the issue's proposed remedy for proof 2 ("a journey
  whose Return resolves to an Action under the mounted preset") already
  exists. The dispatcher may close the proof-2 half of #2290 with this
  evidence alone.

### 1.2 Proof 1 (activation-stop) — diagnosis CONFIRMED: the inversion is sign-preserving

Simulated against `ActivationLatch::step` (each site keeps one latch;
per-transition deltas below; `G` = the generation after the board →
detail swap):

| transition | correct delta | inverted delta (`edge(!self.focused, …)`) | running count |
|---|---|---|---|
| title gain (latch `{false,-1}`) | +1 (re-baseline) | 0 (re-baseline arm, param `false`) | 0 |
| title loss / due gain | −1 / +1 | **+1** (edge arm: param `true` ≠ counted `false`) / 0 (re-baseline) | 1 |
| due focused at the Return consult | 1 (due's own) | 1 (title's residue) | 1 |

Both worlds read `count = 1 > 0` at the consult → `reserved` → yield →
the due cell's own `key-pressed` opens the due editor → row3 stays
GREEN. The pin reads the census only through "count > 0 arms the
reservation", so **any sign-preserving misstatement is invisible**: the
inversion converts "focused stops contribute 1" into "abandoned stops
contribute 1", and a walk that abandons exactly one stop before the
consult reads 1 either way. The dangerous (undercount) direction —
`edge(false, …)`, the site contributes nothing — reddens row3 at
detail_focus_journeys.rs:140 (recorded in the issue; confirmed by the
same arithmetic: count 0 → `TaskTitleEdit` routes → the title editor
arms).

### 1.3 The already-discriminates survey for the inversion (none found)

Checked on the #2179 head, by reading (no cargo tonight, per the
brief):

- The census-consulting Return journeys are the detail-focus rows
  (row1–row9, all Emacs — the only preset binding Return at
  TaskDetail). Every row that presses Return on a **non-title** stop
  walks through ≥ 1 abandoned activation-stop-site stop first →
  residue masks the inversion (row3 traced in §1.2; rows 4/6/7/8/9
  abandon more). **row1** (Return on the title cell itself, zero
  abandoned stops) is verb-identical under the flip: the yield path
  (the cell's `activated`) and the route path (`TaskTitleEdit`) both
  arm the title editor → indistinguishable by construction.
- The overlay-restore legs
  (`restore_due_editor_lands_on_the_due_cell`, detail_focus_journeys.rs:383,
  and its siblings) land focus back on a publisher but **never press
  Return afterwards** — the census is never consulted. (A
  restore-then-Return journey was evaluated and REJECTED as the
  oracle — see §6 option A-b: its green-tree behaviour depends on the
  close funnel's reset-before-refocus ordering, which reading could
  not fully establish for the date editor's Escape path, and its
  inverted-run arithmetic oscillates unless a generation bump
  intervenes.)
- The existing `activation_focus_count()` pins
  (`m3b_overlay_stacking_journeys.rs:1094/1112/5563`,
  `habit_family_journeys.rs:748/759/794/805/1009`) walk or click
  publishers of **other** sites: the timer setter's walk stays inside
  its popover (the panel grabs focus on mount,
  `ui/compositions/timer-setter.slint:76` + `grab-mask-control` at
  :113, and its stops are the composition's own composite census,
  text fields and icon-buttons), and the quota steppers are
  `IconButton`s (`ui/compositions/habits.slint:984/996` — the
  icon-button site). An `activation-stop.slint` flip leaves every one
  of those pins green.
- The board view has no activation-stop publishers at all (no
  `ActivationStop`/`ActionChip`/census publish in
  `ui/views/board-view.slint`), so no board Return consults a census.
- The only `ActivationStop` instantiations are `labeled-value-row.slint:281`
  (cell mode) and `action-chip.slint:129` — the detail's cells and
  the chips; no journey presses bare Return with a chip focused under
  Emacs.

**Conclusion: no existing test discriminates the activation-stop
inversion. Proof 1 needs one new oracle.**

### 1.4 The discriminating observation (the shortest real sequence)

Walk the detail ladder **two** stops past the first cell and read the
census: at the **scheduled** cell ("Edit start date") the walk has
abandoned the title and due cells and focuses the scheduled cell — all
three are activation-stop-site publishers:

| world | title (abandoned) | due (abandoned) | scheduled (focused) | total |
|---|---|---|---|---|
| correct | +1 −1 = 0 | +1 −1 = 0 | +1 | **1** |
| inverted | 0 (re-baseline) → **+1** (loss) | 0 → **+1** (loss) | 0 (re-baseline arm) | **2** |
| dropped (`edge(false, …)`) | 0 | 0 | 0 | **0** |

The exact pin `activation_focus_count() == 1` at that point separates
all three worlds. The keystroke sequence (all real, the suite's
recorded grammar): board `NavFocusDown` → `TaskEdit` (Return, opens
the detail) → `NavFocusDown` ×2 (the ladder, Emacs bindings). No
Return consult, no reset-seam dependency, no editor episode — the
read happens directly on the ladder. One abandoned stop (the due cell
only) does NOT discriminate (1 vs 1 — the row3 mask, §1.2), which is
why the pin sits on the **second** stop past the title.

## 2. The two oracles — tests, flips, RED lines

### 2.1 Oracle A (NEW — proof 1): the census-publish pin

One new test + one file-local helper in
`crates/taskboard-ui-slint/tests/journeys/detail_focus_journeys.rs`,
inserted immediately after `row4_scheduled_cell_return_opens_the_scheduled_editor`
(the file's row block; row4 ends just before the tracking-button row
at :176):

```rust
/// The detail ladder's census publish (the #2290 oracle): walking the
/// metadata cells leaves exactly the focused cell counted — each
/// abandoned cell's gain/loss pair nets zero and the focused cell's
/// own gain pays one. The count is the reservation's one input; a
/// sign-flipped publish pays the loss +1 and the (re-baselined) gain
/// 0, so the two abandoned cells read 2 against the pinned 1, and a
/// dropped publish reads 0. The walk must pass TWO abandoned stops:
/// one abandoned stop reads 1 under the inversion too (the row3 mask
/// the issue records).
#[test]
fn the_detail_walk_counts_exactly_the_focused_cell() {
    golden_state_journey(|_state| {
        let preset = Preset::Emacs;
        let mut harness = JourneyHarness::mount(detail_fixture_state(), preset);
        open_detail_first_card(&mut harness, preset);
        walk_to(&mut harness, preset, "Edit start date");
        assert_eq!(
            activation_focus_count(&harness),
            1,
            "the walked-to scheduled cell is the one counted stop"
        );
    });
}
```

with the file-local read helper (the `anchor_kind` pattern,
detail_focus_journeys.rs:26-33):

```rust
/// The `EditingFacts.activation-focus-count` read (the census-publish
/// oracle — the reservation's one input).
fn activation_focus_count(harness: &JourneyHarness) -> i32 {
    harness
        .handle
        .window()
        .global::<taskboard_ui_slint::EditingFacts>()
        .get_activation_focus_count()
}
```

- **Perturbations it must catch** (the flips, restated):
  1. the inversion — `ui/widgets/activation-stop.slint:50` becomes
     `ActivationLatch.edge(!self.focused, self.activation-latch);` →
     RED `assert_eq` left: 2, right: 1 ("the walked-to scheduled cell
     is the one counted stop");
  2. the drop — the same line becomes
     `ActivationLatch.edge(false, self.activation-latch);` → RED
     left: 0, right: 1.
- **Typed assertion**: an exact `i32` equality on the census global —
  structural, not text; the exact count IS the invariant (the
  #2065/#2102 census-leg family asserts exact counts the same way,
  e.g. m3b_overlay_stacking_journeys.rs:1094). Not a quality ceiling:
  the census's contract is exactness ("the focused stepper is the one
  counted stop" is the family's recorded reading), and a strictly
  better publish still passes.
- **Layer**: the `journey_suites` binary (the journeys files are its
  modules — the #2242 erratum's spelling), next to its neighbours.
- **Determinism**: no sleeps, no wall-clock reads; the walk is
  bounded by `walk_to`'s structural guard; the read lands after
  `harness.advance()` like every neighbour's model-flag read.
- **Fixture**: `detail_fixture_state()` (the file's enriched fixture
  — every metadata cell mounts), the same as row3/row4/row7.

### 2.2 Oracle B (EXISTING — proof 2): row7, re-pointed, zero bytes

`row7_importance_cell_return_opens_the_picker`
(detail_focus_journeys.rs:201 on the #2179 head; :235 on this
branch's tree — Oracle A's insertion moved it down 34 lines) is
proof 2's canonical oracle from this plan forward. The chunk adds NO test for it; stage 2 produces
its bite-proof evidence by running the dropdown flips against it
(§3 step 3):

- the inversion — `ui/widgets/dropdown.slint:486` becomes
  `ActivationLatch.edge(!self.activation-focused, self.activation-latch);`
  → RED at detail_focus_journeys.rs:245 on this branch's tree — :213
  was the pre-insertion line measured on the #2179 head
  (`!title_edit_open` fails — `TaskTitleEdit` routed, the title
  editor armed);
- the drop — the same line becomes
  `ActivationLatch.edge(false, self.activation-latch);` → RED at the
  same line.
- restore byte-exact → GREEN both times.

## 3. The proof protocol (stage 2, both oracles)

Two-sided bite-proofs, the #2179 §4 discipline with the two
corrections this plan records (the canonical perturbation for
count-fed reservations is the **undercount** `edge(false, …)` — the
sign-preserving inversion is caught by Oracle A's structural pin
instead of a consult; proof 2's consult-based proof runs under the
preset that binds Return at the surface — Emacs — not the harness
default):

1. Oracle A unperturbed-first: on the clean (post-rebase) tree, run
   the new test GREEN (the standalone-green commit precondition — a
   test-only commit must not red the tree; rebase-merge hygiene).
2. Oracle A bite-proof: apply flip 1 → targeted RED (the filter in
   §4) → quote the failing assert → restore BY HAND byte-exact
   (`git status --short` shows nothing but the staged plan/test
   paths; never `git checkout -- <file>` over live work) → re-run
   GREEN. Then flip 2 → RED (left: 0) → restore → GREEN.
3. Oracle B bite-proof (zero bytes): apply the dropdown inversion →
   targeted RED on `row7_importance_cell_return_opens_the_picker` →
   quote → restore → GREEN. Then the drop spelling → RED → restore →
   GREEN.
4. **Contamination gate (AGENTS §5, both oracles)**: a RED on the
   UNPERTURBED tree is either a staging defect or a production bug —
   evaluate both before changing anything. A census bug on the clean
   tree (e.g. a stuck count after the walk) is out of this chunk's
   scope: do NOT commit a red test, do NOT weaken it; file the
   finding (the stage-2 report plus a `backlog:` issue) and stop.
5. The whole UI-crate suite (never a subset — the journeys file is
   shared infrastructure): `scripts/run-quality-gates.sh cargo
   nextest run -p taskboard-ui-slint --no-fail-fast`.
6. The golden ledger: the chunk adds no element, no a11y markup, no
   `.slint` byte — `git diff origin/main...HEAD --
   crates/taskboard-ui-slint/tests/goldens` must be EMPTY (all 182
   files byte-identical). Any golden/sidecar delta is a plan-vs-code
   defect → STOP.

## 4. Allowed diff, gates, PR shape

- **The whole allowed diff**: `crates/taskboard-ui-slint/tests/journeys/detail_focus_journeys.rs`
  (one test + the file-local read helper — the §2.1 snippet: a 7-line
  function plus its 2-line doc comment) and the plan file. **Zero
  production bytes** — no `.slint`, no `src/`, no other test file, no
  goldens, no snapshots. A sixth path is a plan violation.
- Targeted RED/GREEN run spelling (the journeys files are modules of
  the `journey_suites` test target):

  ```sh
  scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test journey_suites the_detail_walk_counts_exactly_the_focused_cell
  scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test journey_suites row7_importance_cell_return_opens_the_picker
  ```

- Full suite: `scripts/run-quality-gates.sh cargo nextest run -p
  taskboard-ui-slint --no-fail-fast` (background + polls; the flock
  deferral law below). Plus the preflight-mode format check and the
  dependency audit (`scripts/memory-gate.sh --preflight cargo fmt --
  all -- --check`, `--preflight cargo deny check`). No coverage trio
  (CI's Code Coverage job is the oracle); never `cargo mutants`
  (mutations live in dedicated mutation work only, AGENTS §10).
- **SonarCloud duplication stand-in** before the report and again
  before the PR opens:
  `python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10; echo "exit=$?"`
  — pass iff exit 0 AND no `counted:` line reports more than 0 new
  lines; quote the exact lines. The designed window-breakers: the new
  test's body diverges from its neighbours after the 3-line preamble
  (the walk target, the read helper, the assert), and the helper is a
  9-line block (a 7-line function plus its 2-line doc comment — under
  the 12-line minimum, and unlike every neighbour's doc comment).
- **Commit**: one standalone-green commit — subject
  `test(ui): the detail ladder census counts exactly the focused cell (#2290)`,
  body quoting the RED/GREEN evidence for BOTH oracles (the four
  quoted runs of §3). Never `--no-verify`; `grep MemAvailable
  /proc/meminfo` ≥ 16000000 kB before committing (poll with a
  background until-loop; no foreground sleeps ≥ 25 s).
- **PR** (stage 3): title `test(ui): the detail ladder census counts exactly the focused cell (#2290)`;
  `Closes #2290` as the ONLY close-linker; merge class: **test-only,
  merges on green** — no golden-ledger change, no keyboard-interaction
  claim, no user-visible delta.

## 5. UX journey plan question (AGENTS §7)

None. The chunk is test-only: no new verb, badge, view, or setting a
human can perceive — nothing a user of the app can see (the suite's
behaviour is unchanged by construction; the new test pins existing
publish behaviour). The UX journey mandate and
`scripts/ux-coverage.sh` do not apply; stages state the exemption in
their reports and do NOT run the gate (the #2242 plan §5 precedent).

## 6. Needs a ruling

**Does a user see any of this? No** — both oracles are test-side;
the app's behaviour, UI, and goldens are untouched.

Per oracle, the candidates measured, with exactly one recommendation
each:

**Oracle A (proof 1, the activation-stop inversion):**

- **A-a (RECOMMENDED): the structural census pin at the second
  abandoned stop** — §2.1. Shortest discriminating sequence (two
  ladder steps, no consult), no reset-seam dependency, exact typed
  assert, the #2065/#2102 exact-count family precedent, bites both
  flip directions at the named site.
- **A-b: the restore-then-Return behavioural journey** — open the due
  editor, Escape, then Return again and pin the due editor (not the
  title). Rejected: its green-tree behaviour depends on the date
  editor's close funnel running the census reset BEFORE the restore
  refocus — reading could not fully establish that ordering for the
  Escape path (`settle_popover_disarm_facts` orders reset-then-handoff,
  sync.rs:1097-1102, but the date editor's Escape close path was not
  traceable to that funnel), and under the inversion the refocus gain
  pays −1 (the oscillation), so the discriminator exists only if the
  bump intervenes. It also needs a modal episode (longer), and a RED
  on the clean tree would surface mid-stage as a possible production
  bug — the wrong place to discover that.
- **A-c: a seam-level assert on the consult's inputs** — rejected:
  `keyscope::activation_reserved` is already pure-tested; the seam
  between census and consult is sync.rs's call site, not assertable
  below the journey layer without production bytes.

**Oracle B (proof 2, the dropdown):**

- **B-a (RECOMMENDED): re-point at row7, zero bytes** — §2.2. The
  existing Emacs-mounted journey already discriminates both
  directions; the bite-proof run produces the evidence; nothing is
  duplicated.
- **B-b: a new Emacs-mounted twin of us94_s3** — rejected: it would
  re-pin the picker-opens behaviour row7 already owns (one behaviour,
  one test, lowest layer) and add a redundant journey to maintain.
- **B-c: a structural count pin for the dropdown field** — rejected
  for the same reason: row7's consult already reads the dropdown's
  publish; a second pin at the same site duplicates the behaviour
  Oracle B-a covers.

None of these reverses a recorded decision (the #2154 keymap type
rule and the presets are untouched; no tool policy changes) — no
operator question beyond the recommendations above, which the
dispatcher may take under the 2026-12-23 standing authorisation
(internal-only chunk).

## 7. Backlog bookkeeping

- This chunk **closes #2290** at merge (`Closes #2290`, the PR's only
  close-linker).
- The **protocol correction** (record here + on the issue, not in
  #2179's plan — that branch lands as-is): (1) a bite-proof against a
  count-fed reservation must use the **undercount** perturbation
  (`edge(false, …)`) as its canonical flip — the sign-preserving
  inversion is caught only by a structural publish pin, never by a
  consult-only test; (2) a consult-based bite-proof must mount a
  preset that binds the stolen stroke at that surface (Emacs binds
  Return at TaskDetail, presets.rs:1405; Standard binds F2,
  presets.rs:843) — the harness default (Standard) makes every
  TaskDetail Return consult-free by construction.
- #2179's plan §4 keeps its spelled proofs 1/2 on its branch; the
  correction travels with this plan and the issue comment.
- Stages 2 and 3 comment on #2290 (not before stage 2's evidence
  exists) and file any new out-of-scope finding per the standing
  authorization.

## 8. Sequencing & dispatcher mechanics

- **Hard precondition**: #2179's PR
  (`refactor/activation-latch-sites-2026-12-22`) is MERGED into
  `main` before stage 2 starts. Stage 2 verifies the collapse is in
  its base tree (the grep in the prompt below); absence → STOP and
  report (sequencing violated), never plan around it.
- Branch `test/activation-latch-bite-oracle-2026-12-23` (this lane's);
  stage 2 recreates the worktree on it off the fetched `origin/main`
  (or `<branch>-v2` if the branch's PR landed — AGENTS §8, never
  reuse a landed branch name; never `git worktree add <path> main`).
- One agent session per prompt, in order 2 → 3; stage 3's scope ends
  at PR-open (the dispatcher owns CI watch, teardown, at-merge issue
  closures).

## 9. Stage 2 prompt (implementation) — paste-ready

```text
You are the stage-2 IMPLEMENTATION agent for #2290 ("the two un-reddened #2179 census bite-proofs get discriminating oracles"), branch test/activation-latch-bite-oracle-2026-12-23, worktree /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-activation-latch-bite-oracle-2026-12-23 (recreate it on that branch off the FETCHED origin/main if missing — never on main; if the branch's PR already landed, work <branch>-v2 per AGENTS §8). The CWD LAW: your shell resets cwd on EVERY command — every command starts with `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-activation-latch-bite-oracle-2026-12-23 && …`. The main checkout /home/viktoria/src/taskboard is STALE — never read or measure code there. Never read, build in, or commit to any other taskboard-WT-* worktree.

LONG-COMMAND DISCIPLINE (binding): a subagent is killed after ~600s without observable activity — any command expected to exceed ~5 minutes runs BACKGROUNDED with short interleaved polls and useful work between polls, and you commit all landed work BEFORE any wait. Flock deferral (#879): when the gate lock is contended and no other useful work remains, never block — commit all landed work, report "gate deferred: lock held by <holder>", and end the stage; the dispatcher runs the gate. Every cargo invocation goes through scripts/memory-gate.sh (or scripts/run-quality-gates.sh in its argument form for the full suite) — never bare cargo. The coverage trio never runs locally (CI's Code Coverage job is the oracle); never cargo mutants (AGENTS §10: mutations only in dedicated mutation work). Commands that compile nothing run in the gate's preflight mode (scripts/memory-gate.sh --preflight cargo fmt --all -- --check; --preflight cargo deny check). nextest 0.9.148 rejects --no-fail-fast together with --no-run — never combine them.

1. SEQUENCING PRECONDITION: `git fetch origin --prune`, then verify the activation-latch collapse is in your base tree: `git grep -n "ActivationLatch.edge" crates/taskboard-ui-slint/ui/widgets/activation-stop.slint` must hit (the collapsed edge call, activation-stop.slint:50 on the #2179 head). If it does not hit, #2179 has not merged yet — STOP and report; do not plan around it.

2. Read AGENTS.md, docs/testing_strategy.org, and the approved plan .artifacts/plans/2026-12-23-activation-latch-bite-oracle-plan.md (§1 the measured gap, §2 the two oracles, §3 the proof protocol, §4 the allowed diff and gates — all normative), and the issue: gh api repos/D4id4los/taskboard/issues/2290 (gh issue view may print empty for subagents).

3. TDD-first, but this chunk's RED is TRANSIENT (bite-proof discipline, #2179 §4's shape with the two corrections in plan §3): the tree must be GREEN before and after each flip; the flips are throwaway edits restored BYTE-EXACT by hand (Read before Write; never git checkout -- over live work; git status --short must show only the staged test file + plan file between steps).

4. Write Oracle A per plan §2.1 EXACTLY: the test the_detail_walk_counts_exactly_the_focused_cell and the activation_focus_count helper (the §2.1 snippet — a 7-line function plus its 2-line doc comment), in crates/taskboard-ui-slint/tests/journeys/detail_focus_journeys.rs immediately after row4_scheduled_cell_return_opens_the_scheduled_editor. Zero production bytes anywhere (plan §4's exhaustive allowed diff). Then run it UNPERTURBED (targeted spelling, backgrounded — the first build on this lane is cold):

   cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-activation-latch-bite-oracle-2026-12-23 && scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test journey_suites the_detail_walk_counts_exactly_the_focused_cell

   Expected GREEN (count == 1). CONTAMINATION GATE: a RED here is a staging defect or a PRODUCTION BUG — evaluate both (AGENTS §5); a census bug on the clean tree is out of scope: do NOT commit a red test, do NOT weaken it; file the finding and stop.

5. Oracle A bite-proofs (plan §3 step 2): flip ui/widgets/activation-stop.slint:50 to `ActivationLatch.edge(!self.focused, self.activation-latch);` → re-run the filter → quote RED (assert_eq left: 2, right: 1, "the walked-to scheduled cell is the one counted stop") → restore BYTE-EXACT → re-run GREEN. Then the drop spelling `ActivationLatch.edge(false, self.activation-latch);` → RED (left: 0, right: 1) → restore → GREEN. Quote all four runs.

6. Oracle B bite-proofs (plan §3 step 3, ZERO bytes): flip ui/widgets/dropdown.slint:486 to `ActivationLatch.edge(!self.activation-focused, self.activation-latch);` → run `scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test journey_suites row7_importance_cell_return_opens_the_picker` → quote RED at detail_focus_journeys.rs:245 (the branch-tree line after Oracle A's insertion; :213 was the pre-insertion measurement on the #2179 head) → restore BYTE-EXACT → GREEN. Then the drop spelling `ActivationLatch.edge(false, self.activation-latch);` → RED → restore → GREEN. Quote all four runs. If row7 does NOT redden under a flip, the plan's §1.1 reading is wrong somewhere — STOP and report; do not re-point at another test unilaterally.

7. Commit ONE standalone-green commit: subject `test(ui): the detail ladder census counts exactly the focused cell (#2290)`, body quoting the RED/GREEN evidence of steps 5-6 (all eight runs: two oracles x two flips x RED+GREEN, plus the step-4 unperturbed GREEN). Before committing: `grep MemAvailable /proc/meminfo` must be >= 16000000 kB — poll with a background until-loop (no foreground sleeps >= 25 s). The pre-commit hooks run fmt + clippy through the memory gate; let them. Never --no-verify.

8. Gate: the WHOLE UI-crate suite (never a subset — the journeys file is shared infrastructure), backgrounded:

   cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-activation-latch-bite-oracle-2026-12-23 && scripts/run-quality-gates.sh cargo nextest run -p taskboard-ui-slint --no-fail-fast

   Plus the preflight-mode checks: scripts/memory-gate.sh --preflight cargo fmt --all -- --check and scripts/memory-gate.sh --preflight cargo deny check.

9. Golden-ledger check (plan §3 step 6): `git diff origin/main...HEAD -- crates/taskboard-ui-slint/tests/goldens` must be EMPTY; a delta is a plan-vs-code defect → STOP.

10. Dupscan stand-in, mandatory before you report:

    cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-activation-latch-bite-oracle-2026-12-23 && python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10; echo "exit=$?"

    Pass iff exit 0 AND no `counted:` line reports more than 0 new lines. Quote the exact lines. A failure is a finding — restructure per plan §4's window-breaker notes, never by weakening an assert.

11. No push, no PR — shipping is stage 3's job. Never merge, never touch main.

12. UX exemption: state in your report that this chunk is test-only (nothing a human can perceive changes) so the AGENTS §7 UX journey mandate and its gate do not apply (plan §5). Do NOT run scripts/ux-coverage.sh.

13. Backlog duty (standing authorization, AGENTS §7): file any new out-of-scope finding as a `backlog:` issue with the full label set (search first with gh issue list --repo D4id4los/taskboard --search). Do NOT comment the closing evidence on #2290 — that is the dispatcher's at-merge duty; report your evidence instead.

Report: the step-4 unperturbed GREEN, all eight bite-proof runs (RED/GREEN quoted verbatim with test names and lines), the gate result (or the deferral), the golden-ledger empty-diff confirmation, the dupscan lines, per-gate results, any deviation from the plan and why, issues filed/commented.
```

## 10. Stage 3 prompt (review) — paste-ready

```text
You are the stage-3 REVIEW agent for #2290 ("the two un-reddened #2179 census bite-proofs get discriminating oracles"), branch test/activation-latch-bite-oracle-2026-12-23, worktree /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-activation-latch-bite-oracle-2026-12-23. The CWD LAW: every command starts `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-activation-latch-bite-oracle-2026-12-23 && …`; never read or measure code in /home/viktoria/src/taskboard (STALE); never touch another taskboard-WT-* worktree. The code-quality mandate applies to you.

LONG-COMMAND DISCIPLINE (binding): long commands run BACKGROUNDED with interleaved polls; commit all landed work BEFORE any wait; flock deferral — if the gate lock is contended with no useful work left, report "gate deferred: lock held by <holder>" instead of blocking. Every cargo invocation goes through scripts/memory-gate.sh (or scripts/run-quality-gates.sh in argument form for the suite) — never bare cargo. No coverage trio; never cargo mutants; never --no-verify. Commands that compile nothing run --preflight.

1. Begin by rebasing onto main: `git fetch origin --prune`, rebase the branch onto origin/main (the AGENTS §8 rebase dance — drop already-merged duplicate commits, resolve only real conflicts), push --force-with-lease if history was rewritten. Then review the FULL branch diff versus the post-rebase base (`git diff origin/main...HEAD`) against the approved plan .artifacts/plans/2026-12-23-activation-latch-bite-oracle-plan.md (§2/§3/§4 normative) and AGENTS rules. Read the issue: gh api repos/D4id4los/taskboard/issues/2290.

2. Functional focus — this chunk's specific traps: (a) the diff must be EXACTLY the allowed set (plan §4): detail_focus_journeys.rs (one test + the activation_focus_count helper — the §2.1 snippet, a 7-line function plus its 2-line doc comment) + the plan file — ZERO production bytes, no .slint byte, no other test file, no golden/snapshot change (any delta is a wrongly-held PR and a plan violation); (b) the new test must pin the typed census fact (assert_eq on activation_focus_count == 1) with the walk landing pinned by walk_to's structural guard — a text assertion, a quality ceiling, or a weakened assert is a blocker; (c) every existing test must be byte-untouched — in particular row7_importance_cell_return_opens_the_picker and row3_due_cell_return_opens_the_due_editor carry the proof-2/undercount coverage and must not be reworded, re-pointed, or moved; (d) the commit body must quote the bite-proof evidence (two oracles x two flips x RED+GREEN plus the unperturbed GREEN) and the commit must be standalone-green on the post-rebase tree; (e) the flips themselves must NOT be in the tree — git status clean, and the two .slint sites byte-identical to origin/main.

3. Code-quality mandate (verbatim): beyond functional review, evaluate (a) code quality: naming, comment discipline (comments state constraints, not narration), idiomatic use of the approved stack, no dead code or speculative generality, test quality per AGENTS §5; (b) the Single Responsibility Principle: the crate-role boundaries of AGENTS §2 are the SRP line — a boundary violation is an SRP violation (here: the test must not re-derive the latch arithmetic inline — it reads the published census, never simulates it); (c) a single level of abstraction per function body: a function either orchestrates named operations or works in primitive data, never mixes. Findings are fixed on the branch like any other finding.

4. Re-run the gates yourself: the whole UI-crate suite `scripts/run-quality-gates.sh cargo nextest run -p taskboard-ui-slint --no-fail-fast` (background + polls; commit all landed work BEFORE any wait; the flock deferral law above), plus `scripts/memory-gate.sh --preflight cargo fmt --all -- --check` and `scripts/memory-gate.sh --preflight cargo deny check`. Any failure is a finding. Re-run the golden-ledger check (`git diff origin/main...HEAD -- crates/taskboard-ui-slint/tests/goldens` empty) and the dupscan stand-in (`python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10; echo "exit=$?"` — pass iff exit 0 AND no counted: line above 0 new lines; quote the lines).

5. Fix every finding on the branch (amend/reword into the chunk's commit — no duplicate-subject fixups; a plan correction is its own `docs(plan): ...` commit).

6. Ship — your scope ends at PR-open: push the branch, open the PR to main with gh. Title: `test(ui): the detail ladder census counts exactly the focused cell (#2290)`. Body: summary; the RED/GREEN bite-proof evidence; `Closes #2290` as the ONLY close-linker (never behind a close keyword: name any related issue "related, untouched by this PR"); merge class to state in the body: test-only, merges on green — no golden-ledger change, no keyboard-interaction claim, nothing a user can see. Do NOT watch CI — the dispatcher owns gh pr checks --watch, the mergeStateStatus CLEAN verification, teardown, and at-merge issue closures.

7. Backlog duty: file any new out-of-scope finding as a `backlog:` issue with the full label set (search first). Report the numbers.

8. Teardown is the DISPATCHER's (stage 3's scope ends at PR-open) — do not remove the worktree.

Report: verdict, findings (functional + mandate), what you fixed, PR URL, the push confirmation, the dupscan lines, the golden-ledger confirmation, issues filed/commented. Never merge; never touch main.
```

## 11. Completion bookkeeping

- This chunk closes #2290 at merge. The dispatcher's at-merge duty
  includes the issue comment repointing the plan link at main.
- Deliberately not dispatched here: amending #2179's plan §4 (its
  branch lands as-is — the correction travels with this plan and the
  issue, §7); a behavioural restore-then-Return journey (§6 A-b,
  rejected); any dropdown-side structural pin (§6 B-c, rejected —
  row7 owns that behaviour); the bite-proof protocol's broader
  rewrite (a future docs chunk, only if the operator wants the two
  §7 corrections promoted into `.artifacts/templates/` or
  `docs/testing_strategy.org`).
- What opens next: nothing queued — the mesh over the five collapsed
  census sites is complete once this lands (three consult-based
  proofs from #2179 §4 + Oracle A's publish pin + row7's re-pointed
  consult proof).
