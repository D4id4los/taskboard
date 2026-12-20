# [Plan] The UI low-tier test pins — the habit-swap re-zero leg, the pointer roster landing, the viewport-relative seek bounds

- **Date**: 2026-12-20
- **Kind**: dispatch plan — three-stage agent prompts (planning →
  implementation → review) for the **one test-only chunk** (three
  self-standing tasks, one branch, one PR) that closes the queue's three
  lowest-tier test-pin issues **#1807**, **#2004**, **#2066**. No code in
  this commit beyond this plan file; at implementation time test files
  only.
- **Origin**: the three issues (bodies + the dispatcher's 2026-12-20
  re-measure comment on #2004) and this plan's own premise checks +
  measured bite-proofs on `main` @ `696c8166c` (§2–§4 carry the
  `file:line` evidence).
- **Status**: **PARTIALLY READY** — #2004 and #2066 are dispatchable
  now (premises verified, bite-proofs measured); **#1807 is
  PLANNED-WITH-STOP**: its rect leg's premise is FALSE on this tree —
  the mid-flight swap does NOT re-zero today (a measured production
  defect, §2d) — so the rect pin cannot land in a test-only chunk; only
  #1807's anchor leg lands here (`Refs #1807`, the issue stays open),
  and the defect routes to a production-fix chunk (backlog issue filed
  by this plan; §2d carries the evidence and the proposed fix).

## 1. Chunk & ordering

| Chunk | Origin slice | Branch | Covers | UX coverage | Size |
|---|---|---|---|---|---|
| 1 (whole lane) | #1807 (anchor leg only — the rect leg is STOPPED, §2b), #2004, #2066 — one commit per issue, issue order | `test/ui-low-tier-pins` | three test-only landings: the anchor-reader unreachability journey (`Refs #1807`); the pointer roster landing's twin demote (view_state unit, `Closes #2004`); the viewport-relative seek bounds (seek probe, `Closes #2066`). Explicit non-goals: any production change (the mid-flight re-zero defect routes out, §2b); #1816's anchor facts; the other `us74`/`us75` bounds (§7) | n/a — no surface delta (§9) | S |

**Dependency graph**: the three tasks are order-independent (disjoint
files — §6); the prescribed commit order is issue order (#1807 → #2004 →
#2066) purely for review readability. One branch, one PR; no stacking.

**Dispatch mechanics**: one agent session per prompt, in order
(1.2 → 1.3); the chunk works in
`../taskboard-WT-test-ui-low-tier-pins` next to the project root
(AGENTS §8), branch `test/ui-low-tier-pins` off `origin/main`
@ `696c8166c` (already created). Branch names are never reused after
their PR lands (AGENTS §8, #415); a resume round works on
`test/ui-low-tier-pins-v2`. Disk hygiene: `scripts/worktree-doctor.sh`
first (nonzero exit = STOP and report; measured PASS 2026-12-20:
target-dirs 60.6G / 200G, disk free 190.1G / 100G floor, MemAvailable
18546 MiB / 8192 floor).

**Shared execution model** (binding for every stage of this chunk):

**Long-command discipline** *(binding for every chunk, every stage —
added 2026-11-16 from the framework rollout; full law:
`docs/agent_dispatch.org`)*: a subagent is killed after ~600s without
observable activity, so long silent commands kill working agents.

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
   apart; the **dispatcher's full §10 suite counts as ONE slot toward
   the ≤3 cap**; the strict **zero-agent free window is reserved for
   when `memory-gate.sh --status` shows pressure**. Any real build
   (>~1 min) and the pre-commit hook's clippy step route through
   `scripts/memory-gate.sh` (cross-worktree flock + `MemAvailable`
   floor, bounded wait, `--status`); the full §10 suite keeps
   `scripts/run-quality-gates.sh`. *Two-mode routing*: builds and the
   hook's clippy step route gated-hold; self-capped long runs route
   `memory-gate.sh --preflight` only; never hold the gate lock across a
   multi-hour run. *Mutations only in dedicated mutation work* (operator
   ruling 2026-12-16): stage-2 and stage-3 agents never run
   `cargo mutants` (AGENTS.md §10; §8 here).

0. **Every stage, every agent**: out-of-scope findings become
   `backlog:` GitHub issues (or comments on existing ones) the moment
   they are discovered, without asking (AGENTS §7 standing
   authorization). "No push / no PR" governs git refs only — never
   issues.

1. **Stage 1 — planning agent**: DONE (this file; committed on the
   lane's branch as the plan's own commit).
2. **Stage 2 — implementation agent**: continues in that worktree,
   executes §2–§4 in issue order — one commit per issue, each commit
   standalone (a correct build; a green fast gate), each commit closing
   its issue (`Closes #N` in the body). Every cargo invocation routes
   through `scripts/memory-gate.sh <command>`; the full suite runs ONLY
   as `scripts/run-quality-gates.sh cargo nextest run --workspace` (the
   argument form — never bare). Does **not** push or open a PR.
   Reports deviations.
3. **Stage 3 — review agent**: begins by rebasing onto `main` (the
   rebase dance, AGENTS §8), reviews the full branch diff versus the
   post-rebase base against §2–§4's acceptance criteria + AGENTS rules
   plus the code-quality mandate below, re-runs the fast gate,
   implements fixes on the branch (amend/reword — no duplicate-subject
   fixups), then pushes and opens the PR to `main` with `gh` and
   reports the URL. Its scope ends at PR-open. Never merges; never
   touches `main`.

**Code-quality mandate** (stage 3, this chunk): beyond functional
review, evaluate (a) code quality: naming, comment discipline (comments
state constraints, not narration), idiomatic use of the approved stack,
no dead code or speculative generality, test quality per AGENTS §5; (b)
the Single Responsibility Principle: the crate-role boundaries of
AGENTS §2 are the SRP line — a boundary violation is an SRP violation;
(c) a single level of abstraction per function body. For this test-only
chunk the functional focus is §5's pin-bites evidence: each commit's
test must be the pin §2–§4 names, with no weakened sibling and no
production file touched.

## 2. Task 1 — #1807: the anchor's reader unreachability leg lands; the mid-flight re-zero leg is a MEASURED PRODUCTION DEFECT (STOP)

### 2a. Verified premise (this tree, `main` @ `696c8166c`)

- The root-level `watch-habit-flip` `changed` handler re-zeroes all 13
  stale push-edge declarations when `root.task.is-habit` flips false→true:
  `crates/taskboard-ui-slint/ui/views/task-view.slint:522-537` (landed
  with `3fd1b8338`, 2026-12-04 — the M3a chunk, matching the issue's
  PR #1802 origin note). The 13 declarations:
  `task-view.slint:503-515` (stack ×4, state ×4, effort ×3,
  description ×2). The push edges: metadata-row init/changed
  (`task-view.slint:1291-1333`), effort-row mirrors
  (`task-view.slint:1555-1557, 1586-1588`), description-section mirrors
  (`task-view.slint:1975-1979`). The flip-back re-push: the metadata
  row's `init` pushes stack/state unconditionally
  (`task-view.slint:1291-1300`) and the effort/description mirrors
  re-init with the branch re-mount.
- `us84_s1`
  (`crates/taskboard-ui-slint/tests/probes/gating_mount_probe_tests.rs:213`,
  `us84_s1_habit_variant_unmounts_all_seven_task_rows_and_hidden_nudge_preview`)
  pins the zero contract only at MOUNT time, across TWO separate
  `TaskView` instances (the probe's disjoint bands,
  `tests/gating_mount_probe.slint:49-63`). The mid-flight swap on ONE
  live instance is asserted nowhere: `git log -S 'watch-habit-flip'`
  names no test; `set_task_model` appears exactly once in the whole
  test tree (the us84_s1 mount itself). `us84_s2`
  (`tests/journeys/m3a_confirm_strip_and_autofocus_journeys.rs:404`) is
  the control-ladder journey; `us84_s3` does not exist (the issue's
  proposed `us84_s4` slot is free).
- #1816 landed on this tree: the `DatePickerFacts` re-export at
  `ui/app-window.slint:101` (commit `1ba968d85`) and the journey
  `the_due_edit_click_lands_the_picker_anchor_facts`
  (`tests/journeys/task_editors_and_today_journeys.rs:1079` on this
  tree pre-task; the file's import block already carries
  `crate::journeys_support::{... local_midnight ...}` and
  `use crate::support;`). The global:
  `ui/menu-facts.slint:30-34` (four `in-out` anchor lengths). The sole
  WRITER is the metadata row's `push-due-anchor`/`push-scheduled-anchor`
  (`task-view.slint:1250-1260`); the sole READER is app-window's
  editor-unit overlay bindings (`ui/app-window.slint:1287-1290`), gated
  on `current-view == View.task-detail && (task-model.due-open ||
  task-model.scheduled-open)` (`app-window.slint:1263-1264`).

### 2b. THE PREMISE IS FALSE ON THE RECT LEG — a measured production defect

The issue (and this plan's first draft) presumed the watcher already
re-zeros the rects on the mid-flight swap, making the pin a
correct-behavior pin. **The planner's probe run on the clean tree
disproves that: the mid-flight swap does NOT re-zero today.** The
prescribed `us84_s4` probe (fixture: one live `TaskView` band, mount the
task variant, verify all 13 rects non-zero, flip the model task → habit
via the same `window.set_task_model` write the adapter performs, one
clock turn) FAILS on `main` @ `696c8166c`:

```
assertion `left == right` failed: stack-rect-x re-zeroed through the
watch-habit-flip handler after the mid-flight task-to-habit swap
  left: 8.0   right: 0.0
FAIL taskboard-ui-slint::probe_composition
     gating_mount_probe_tests::us84_s4_the_midflight_model_swap_rezeros_the_push_edges_and_flip_back_re_pushes
```

The planner's diagnostic (all 13 mirrors, pre-flip → post-set →
post-flip) pins the mechanism precisely:

| declaration | pre-flip | post-flip | verdict |
|---|---|---|---|
| stack-rect-x / y / width / height | 8 / 628 / 219.25 / 32 | 8 / 628 / **215** / 32 | NOT zeroed; width CHANGED during the flip |
| state-rect-x / y / width / height | 735.75 / 628 / 216.25 / 32 | **733** / 628 / **219** / 32 | NOT zeroed; x and width CHANGED |
| effort-rect-x / y / height | 8 / 724 / 33 | 0 / 0 / 0 | re-zeroed ✓ |
| description-rect-y / height | 976 / 168 | 0 / 0 | re-zeroed ✓ |

**Mechanism**: the watcher's zeros DO fire — the effort-row and
description-section mirrors (separate `if` branches) read zero after the
flip. But the metadata row's keep-alive watches
(`changed watch-stack-x => { self.push-stack-rect(); }` and siblings,
`task-view.slint:1326-1333`) fire DURING the same change propagation —
the dying branch re-lays-out before it unmounts (the changed widths
prove a fresh layout pass) — and their last `push-stack-rect()` /
`push-state-rect()` re-push overwrites the watcher's zeros. The branch
then unmounts, leaving freshly re-pushed non-zero rects dangling where
ruling 45b's zero contract reads zeros. The mount-time contract
(us84_s1's two bands) cannot see this: band 3 mounts directly into the
habit variant and never pushes.

**Impact**: today the `*-rect-*` declarations have no production reader
outside task-view itself (their consumers are the om geometry tests and
the overlay anchor seams that read realized metadata-block geometry
across the editor's open/close — `task-view.slint:493-502`'s comment);
a stale-rect dangle mis-anchors any such consumer after a mid-flight
swap. It is a contract violation with a typed oracle missing, not a
live user-visible break.

**Proposed fix direction (for the fix chunk to evaluate — NOT this
chunk)**: guard the metadata row's push functions with the variant flag
(`function push-stack-rect() { if (!root.task.is-habit) { … } }`, same
for `push-state-rect`) so the dying branch's last changed re-push is a
no-op while every legitimate push (the mounted task variant's init and
keep-alive watches) passes unchanged. Ordering-proof: whichever order
the dying re-pushes and the watcher's zeros propagate in, the final
value is the zero. Land it together with §2d's `us84_s4` probe RED→GREEN
in a dedicated `fix(ui)` chunk.

**STOP decision (per the dispatch law)**: the rect pin's landing
requires a production change first — a knowingly-failing test cannot
land, and folding the fix into this test-only chunk is forbidden. The
rect leg therefore STOPS here; the dispatcher routes it (the backlog
issue this plan files carries the evidence; §11). The rect pin's full
prescription (test + probe mirrors) is preserved in §2d for that chunk.

### 2c. What LANDS in this chunk from #1807 — the anchor leg only

**Leg — the anchor's reader unreachability (journey tier; a new
journey, sibling of #1816's writer pin).** Test-only, green today,
independent of the rect defect.

- Why the journey tier is the lowest layer for THIS leg: the anchor's
  sole reader is the app-window editor-unit overlay
  (`app-window.slint:1287-1290`) — a binding that exists only on the
  real `AppWindow`; the gating probe does not mount it, and no pure
  function captures "gate closed while the habit variant is mounted
  with a stale anchor armed".
- Test name: `the_habit_variant_mount_never_reads_the_stale_picker_anchor`
  in `tests/journeys/task_editors_and_today_journeys.rs`, placed
  directly before `the_picker_overlay_dismisses_without_disturbing_the_editor`
  (after #1816's writer pin, keeping the anchor-facts family together).
- Fixture: `fixture::journey_state()` + `state_habit` (reuse
  `crate::habit_surface_journeys::state_habit` — the established
  cross-module pattern, e.g. `keymap_consistency_wave1_journeys.rs:11`)
  + `task1.duedate = Some(local_midnight(2030, 1, 31))` (the #1816
  fixture idiom).
- Sequence + exact assertions (typed facts + element mounts; the labels
  are addresses, never text oracles):
  1. Navigate to the task detail (`NavFocusDown` ×2, `NavNextView` ×2),
     click `Edit due date` (the label address), one clock turn.
  2. `DatePickerFacts.anchor_width > 0.0 && anchor_height > 0.0` over
     `window.global::<taskboard_ui_slint::DatePickerFacts>()` (the #1816
     idiom) — the click pushed a realized anchor.
  3. *Positive control*: `find_all_by_id_on(&window,
     "AppWindow::editor-overlay")` resolves at least one instance —
     the sole reader is mounted and addressable while the editor is
     armed.
  4. The Escape ladder's clean close (two Escapes with clock turns —
     the r4 D25 ladder the sibling cycle test documents):
     `!get_task_model().due_open`.
  5. `NavFocusBoard`, clock turn, then `window.invoke_habits_edit_asked(0)`
     (the same seam us2_s1 uses), clock turn.
  6. `get_current_view() == View::TaskDetail` &&
     `get_task_model().is_habit` — the habit variant is mounted.
  7. `!due_open && !scheduled_open` — the overlay's mount gate is
     closed on the habit subject.
  8. `anchor_width > 0.0 && anchor_height > 0.0` — the stale values
     survive the flip (documented staleness: nothing resets the global;
     the habit variant's metadata row — the only writer — is unmounted).
  9. `find_all_by_id_on(&window, "AppWindow::editor-overlay")` is EMPTY
     — **the load-bearing unreachability pin**: the sole reader never
     mounts while the habit variant is mounted. A future habit-side
     opener that arms the gate (and reads the stale anchor) flips
     assertions 7 and 9 to RED.
- RED-proof (measured by the planner, §2e): a THROWAWAY one-line
  production edit in `crates/taskboard-ui-slint/src/models.rs` faking
  the future habit-side opener — deriving `due_open` true whenever the
  subject is a habit (`let due_open = habit.is_some() || matches!(...)`
  at the `models.rs` `due_open` derivation, ~:2930) — must flip
  assertions 7 and 9 to RED (the overlay mounts on the habit variant
  and reads the stale anchor). Restore immediately; `git status --short`
  clean afterwards.
- GREEN expectation: all nine blocks pass today.
- Harness idiom (the planner hit it twice — don't repeat it):
  `harness.handle.window()` returns a reference tied to the harness
  borrow, so a long-lived `let window = …` binding collides with every
  `harness.press(...)` (E0502) and `find_all_by_id_on(&window, …)`
  double-references (E0277) — fetch the window INLINE at each use
  (`harness.handle.window().get_task_model()`, `find_all_by_id_on(
  harness.handle.window(), …)`, the sibling journeys' idiom) and scope
  the `global::<DatePickerFacts>()` reads in a block when a later
  `harness.press` follows.
- Files touched: `tests/journeys/task_editors_and_today_journeys.rs`.
- Commit shape: subject
  `test(ui): the habit variant mount never reads the stale picker anchor (#1807)`;
  body states the split (the anchor leg lands; the mid-flight rect leg
  is a measured defect routed to the backlog issue), `Refs #1807` — the
  issue stays OPEN (the rect leg + fix close it). The implementing
  agent comments the defect summary + the backlog-issue number on
  #1807 (AGENTS §7 standing authorization — issue comments are never
  blocked by no-push).

### 2d. The rect pin's prescription — carried for the FIX chunk (do not land here)

The probe pin the fix chunk lands RED→GREEN alongside the fix:

- Test name:
  `us84_s4_the_midflight_model_swap_rezeros_the_push_edges_and_flip_back_re_pushes`
  in `crates/taskboard-ui-slint/tests/probes/gating_mount_probe_tests.rs`
  (a sibling of `us84_s1` — the mount law and the swap-reset law are
  different behaviors; one behavior, one test).
- Probe change (test-only): eleven new band-2 out-property mirrors in
  `tests/gating_mount_probe.slint` (after the existing five at :32-36),
  binding `task-instance.{stack-rect-x, stack-rect-y, stack-rect-width,
  stack-rect-height, state-rect-x, state-rect-y, state-rect-width,
  state-rect-height, effort-rect-x, effort-rect-y, description-rect-y}`
  — the two already-mirrored `task-effort-height` /
  `task-description-height` complete the 13. A `task_band_rects`
  helper enumerates the 13 in declaration order.
- Exact assertions (all typed length reads; no text/pixel oracles):
  1. *Precondition*: after mounting the task variant and one clock
     turn, all 13 mirrors read `> 0.0` (measured: the values in §2b's
     table's pre-flip column).
  2. *The swap*: `window.set_task_model(<is_habit: true model>)` (the
     `habit_variant_models()` task arm) + one clock turn → all 13
     mirrors read `== 0.0` (RED today per §2b; GREEN after the fix).
  3. *The flip back*: `window.set_task_model(task_variant_model())` +
     one clock turn → all 13 mirrors read `> 0.0` again (the branch
     init re-push; NOT yet measured — the clean-tree run died at
     assertion 2 before reaching this leg; the fix chunk measures it
     GREEN alongside the fix).
- RED-proof today: none needed — the pin is RED on the clean tree (the
  defect itself, §2b). After the fix chunk's production change it must
  be GREEN; the fix chunk's own bite-proof is `git revert`-style: throw
  the guard off the push functions, watch assertion 2 go RED again,
  restore.

### 2e. Measured evidence (planner's throwaway runs, 2026-12-20)

- `us74_s2` + `us84_s4` on the clean tree
  (`scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint
  --test probe_composition us74_s2 us84_s4`): 2 run — us74_s2 PASS
  (the re-anchored bounds hold), us84_s4 FAIL (the defect, §2b).
- The §2b diagnostic (all 13 mirrors, three snapshots): the table above.
- Anchor journey GREEN (measured): `scripts/memory-gate.sh cargo
  nextest run -p taskboard-ui-slint --test journey_suites
  the_habit_variant_mount_never_reads_the_stale_picker_anchor` → PASS,
  1 run, 1 passed, 1199 skipped — all nine blocks, including the
  positive control (the editor-overlay id resolves while the editor is
  armed) and the final empty lookup.
- Anchor-leg RED (`due_open` faked on the habit subject, measured):
  **FAIL** —
  `the editor overlay's mount gate stays closed on the habit variant`
  at `task_editors_and_today_journeys.rs:1189`; the pin bites exactly
  on the guarded behavior (a habit-side opener arms the gate and mounts
  the sole reader against the stale anchor).

## 3. Task 2 — #2004: the pointer roster landing's twin demote pin

### 3a. Verified premise (this tree)

- `ViewState::select_break_rule_cursor`
  (`crates/taskboard-ui-slint/src/view_state.rs:1606-1610`) clears both
  twins since its introduction (`31c4c3758`, 2026-11-22 — verified via
  `git log -S`):
  `self.break_rule_cursor = Some(rule); self.focused_task = None;
  self.focused_habit = None;` — the defect half of the issue was never
  live (the dispatcher's 2026-12-20 re-measure on `main` @ `70a2a0509`
  confirmed; re-confirmed here at `696c8166c`).
- The one shipped caller is the Timers break-row click seam
  (`crates/taskboard-ui-slint/src/adapter/seams/timer.rs:164`), which
  routes `BreakRuleRemove` right after — nothing re-arms the task.
- The pin gap: every existing call site of `select_break_rule_cursor`
  in the unit tests runs on a fresh `today_walk()` fixture
  (`view_state.rs:9767-9773` — `focused_task` forced `None`), so the
  two `= None` writes are unobserved. The keyboard twin's roster
  landing IS pinned (`the_walk_landing_clears_both_twin_cursors`,
  `view_state.rs:11370`, via `focus_today_row(TodayRow::BreakRule(..))`)
  and the reverse direction IS pinned
  (`the_pointer_landings_demote_the_roster_cursor_too`,
  `view_state.rs:11614`); the pointer-roster quadrant is the missing
  mirror.

### 3b. The pin

- Test name: `the_pointer_roster_landing_demotes_both_twin_cursors`,
  placed directly after
  `the_pointer_landings_demote_the_roster_cursor_too` in
  `view_state.rs`'s test module (the exclusivity law's tests cluster).
- Lowest-layer argument: a Tier-1 pure-Rust unit test over `ViewState`'s
  public-ish seams (`focus_today_row`, `select_break_rule_cursor`,
  `walk_focus`) — it drives the production write, not a fixture; the
  fixture only seeds the state (`today_walk` + one
  `focus_today_row(TodayRow::Task(a))` arm per family). No test-helper
  behavior is asserted: the arms are preconditions (asserted as such),
  the pin is the demote.
- Exact assertions (typed facts; `WalkFocus` fields
  `view_state.rs:52-62`):
  1. `focus_today_row(TodayRow::Task(a))` → `walk_focus().task ==
     Some(a)` (precondition, asserted as one).
  2. `select_break_rule_cursor(rule)` → `walk_focus().roster ==
     Some(rule)` && `walk_focus().task == None` ("the pointer roster
     landing demotes the task cursor") && `walk_focus().habit == None`.
  3. `focus_today_row(TodayRow::Habit(<minted habit id>))` →
     `walk_focus().habit == Some(habit)` (precondition).
  4. `select_break_rule_cursor(rule)` again → `walk_focus().roster ==
     Some(rule)` && `walk_focus().habit == None` ("…demotes the habit
     cursor") && `walk_focus().task == None`.
- RED-proof (measured by the planner, §3d): a THROWAWAY edit deleting
  the two demote writes from `select_break_rule_cursor` (keeping only
  `self.break_rule_cursor = Some(rule);`) flips assertion 2 to RED
  (`the pointer roster landing demotes the task cursor` —
  `left: Some(TaskId(..)), right: None` at the assertion line); the
  keyboard sibling (`the_walk_landing_clears_both_twin_cursors`) and
  the reverse-direction sibling
  (`the_pointer_landings_demote_the_roster_cursor_too`) stay GREEN
  under the same throwaway (their roster-arming call sites run on
  `None`-armed fixtures — the new pin is the only red, which is exactly
  "one behavior, one test"). Restore immediately; `git status --short`
  clean afterwards.
- GREEN expectation: passes today (correct-behavior pin, green on
  arrival).
- Files touched: `crates/taskboard-ui-slint/src/view_state.rs` (test
  module only — no production line changes).

### 3c. Commit shape (implementation time)

- Subject: `test(ui): the pointer roster landing demotes both twin cursors (#2004)`
- Body: one paragraph (the exclusivity law's pointer-roster quadrant;
  the defect half was never live — cite the dispatcher's re-measure) +
  `Closes #2004`.

## 4. Task 3 — #2066: re-anchor `us74_s2`'s two viewport-entry bounds to the viewport

### 4a. Verified premise (this tree) — with a measured CORRECTION to the issue's arithmetic

- The two bounds live at
  `crates/taskboard-ui-slint/tests/probes/columns_seek_probe_tests.rs:358`
  (`second_content_left + x >= 0.0`) and `:363`
  (`second_content_left + x + 500.0 <= 1000.0`) inside
  `us74_s2_the_seek_is_a_minimal_shift_under_scroll` (`:330`). The
  helper exists and is the #2052-established oracle:
  `columns_viewport_box` (`:55-67`) reads `BoardLayout::columns-row`'s
  `(absolute_position().x, size().width)`; the #2052 re-anchored
  siblings use exactly that shape (`:154`, `:392`, `:411`). Not already
  done: `git log -S 'second_content_left'` shows the bounds untouched
  since the test's landing.
- **The issue's premise needs a measured correction** (the planner's
  diagnostic runs, §4d): the arithmetic inside the test is not what the
  issue assumes. `second_content_left` is read AT REST in WINDOW space
  (= the viewport origin + the column's content offset), while `x`
  (`columns_layout_window_x`, the content row's live window x) carries
  the same origin plus the scroll. `second_content_left + x` therefore
  double-counts the viewport origin: it equals the landed column's
  window-space left **plus `viewport_x`**. Measured consequences:
  - the ORIGINAL lower bound (`>= 0.0`) resolves to
    `column_window_left >= -12` — **24 px looser** than the viewport
    law (`>= 12`), twice the issue's claim;
  - the ORIGINAL upper bound (`<= 1000.0`) resolves to
    `column_window_left <= 488` — **exactly the viewport law** (the
    +12 double-count cancels the 1000-vs-988 window gap), not "12 px
    looser" as the issue states;
  - the issue's PROPOSED spellings are NOT the law: `>= viewport_x` on
    the un-corrected base resolves to `column_window_left >= 0` (still
    12 px loose), and `<= viewport_x + viewport_width` resolves to
    `column_window_left <= 476` (12 px TIGHTER than the law — a false
    failure waiting for a flush-right landing).
- The honest re-anchor therefore sheds the viewport origin from the
  at-rest base first (derived from the helper, never a literal 12),
  and then the viewport-relative bounds are the true law.

### 4b. The pin (a re-anchor of an existing test — not a new test, not a weakening)

- The re-anchored assertions (in `us74_s2`, same test, same structure):
  1. `(viewport_x, viewport_width)` is captured from
     `columns_viewport_box(window)` at rest (the box is scroll-invariant);
  2. `second_content_left` becomes the column's CONTENT-space left —
     the at-rest window read less the viewport origin:
     `zones.get(1).map_or(zones[0].1.width + zones[0].0.x - viewport_x,
     |(position, _)| position.x - viewport_x)` (the fallback keeps its
     original shape minus the origin; the comment states the
     origin-shedding reason);
  3. lower: `second_content_left + x >= viewport_x`;
  4. upper: `second_content_left + x + zones[1].1.width <= viewport_x +
     viewport_width` (the at-rest zone width — the landed column's own
     width — kills the `500.0` literal; the fixture widths stay the
     model input).
- Both bounds stay `>=`/`<=` (the seek clamps INSIDE; the clean landing
  sits flush at the viewport's left edge — measured 12.0 exactly, and
  the seek's own arithmetic makes the flush value exact, so no epsilon
  is needed, matching the siblings' `#[allow(clippy::float_cmp)]`
  rationale).
- Net effect vs the original: the lower bound tightens 24 px to the
  true law; the upper bound keeps its exact constant but states it
  truthfully (the law explicit instead of the coincidence). Nothing
  else in `us74_s2` changes; the other `us74`/`us75` bounds are not
  touched (§7).
- RED-proof (measured by the planner, §4d): a THROWAWAY production edit
  in `ui/compositions/board-layout.slint:467` — the seek's leftward arm
  subtracts an extra `12px` slop
  (`columns-row.content-x - left-w - 12px`) so the landed column parks
  12 px outside the viewport's left edge — must keep the ORIGINAL
  bounds GREEN (their 24 px lower slack absorbs the violation) and flip
  the RE-ANCHORED lower bound RED. The direct demonstration that the
  re-anchor closes a real regression window the old bounds tolerated.
  Restore immediately; `git status --short` clean afterwards.
- GREEN expectation: the re-anchored bounds pass on the clean tree (the
  seek clamps the landed column flush inside the viewport's left edge).
- Files touched: `tests/probes/columns_seek_probe_tests.rs` (the base
  correction + the two bounds + their messages only).

### 4c. Commit shape (implementation time)

- Subject: `test(ui): us74_s2's viewport-entry bounds read the viewport box (#2066)`
- Body: one paragraph (window-edge constants → `columns_viewport_box`;
  the 12 px slack per edge the old bounds carried) + `Closes #2066`.

### 4d. Measured evidence (planner's throwaway runs, 2026-12-20)

- The geometry diagnostic (12 px slop in place): at-rest zones
  `[12, 524]` (widths 500 — the #2052 inset and the 12 px layout
  spacing), after `land_column(2)` the layout x reads −536 with the
  visible zones `[-24, 488]` (column 0's fully-clipped zone drops out
  of the element query — the traversal visits visible items only, so
  the at-rest indices are the only stable addressing), after the
  slop'd `land_column(1)` the layout x reads −512: the landed column's
  true window left is `12 + 512 − 524 = 0`, i.e. 12 px outside the
  viewport's left edge (12) — exactly the violation the old bounds
  must catch and did not.
- The ISSUE'S PROPOSED spellings + slop (un-corrected base, measured):
  PASS — proving the issue's proposed bounds are not the law (the
  lower still 12 px loose; the upper never bites in this scenario).
- The ORIGINAL bounds under the same violation: derived from the
  corrected run's own printed values — the un-corrected quantity is
  `524 + (−512) = 12 ≥ 0`, so the original lower bound passes; the
  identity `second_content_left + x = column_window_left + viewport_x`
  is grounded in those measured numbers (quantity 12 with the column's
  true window left 0).
- Corrected base + slop (measured): **RED** —
  `the landed column's left edge entered the viewport (content left =
  512, columns window x = -512, viewport x = 12)` at
  `columns_seek_probe_tests.rs:363`; the pin bites.
- Corrected base, clean tree (measured): **PASS** — 1 run, 1 passed,
  250 skipped (the law holds: the landed column sits flush at the
  viewport's left edge).

## 5. Golden ledger

**NONE — no golden, sidecar, or `manifest.toml` byte may change.** The
chunk touches no `tests/goldens/**` file, no `manifest.toml`, and no
surface the golden suites render: the journeys read typed facts, the
seek-probe change is two assertion bounds, and the view_state change is
a unit test. **STOP rule**: if any run (fast gate, suite, or a
bite-proof re-run) reports a golden, atlas-suite, or geometry-sidecar
diff, STOP the chunk and report — a changed golden is a production
regression or a renderer drift this chunk must not paper over; never
re-baseline a golden to make this chunk green (AGENTS §7 / testing
strategy §7 tier-3).

## 6. Files the whole chunk touches

| Task | File | Change |
|---|---|---|
| #1807 (anchor leg) | `crates/taskboard-ui-slint/tests/journeys/task_editors_and_today_journeys.rs` | +`the_habit_variant_mount_never_reads_the_stale_picker_anchor` |
| #2004 | `crates/taskboard-ui-slint/src/view_state.rs` | +`the_pointer_roster_landing_demotes_both_twin_cursors` (test module only) |
| #2066 | `crates/taskboard-ui-slint/tests/probes/columns_seek_probe_tests.rs` | re-anchor the two `us74_s2` bounds |

Three files, all test-side. No production file is part of the chunk's
diff (`view_state.rs`'s production lines are untouched; the throwaway
bite-proof edits — the models.rs `due_open` slop, the board-layout.slint
seek slop — live only inside the implementing agent's session and are
restored before every commit). **Not in this chunk**: the two gating
probe files (`tests/gating_mount_probe.slint`,
`tests/probes/gating_mount_probe_tests.rs`) — the `us84_s4` rect pin
they carry is RED today (the §2b defect); they land with the fix chunk
per §2d.

**Sibling overlap**: none of the five files is shared with the in-flight
work named by the dispatcher (PR #2089/#1911: `adapter/sync.rs`,
`adapter/effects.rs`, `tests/journeys/m3b_overlay_stacking_journeys.rs`,
`tests/inventory/overlay_host_stacking_inventory.rs`; #2045:
`adapter/seams/due.rs`, `ui/date-editor-facts.slint`, `ui/due-editor.slint`
+ the same m3b journeys file; #2044: `adapter/seams/timer.rs`,
`adapter/seams/habit.rs`; held PRs #2081 board layout + board goldens
and #2087 `track-entries.slint`). The closest neighbors —
`adapter/seams/timer.rs` (#2044) vs this chunk's `view_state.rs` test
module, and the m3b journeys file vs this chunk's
`task_editors_and_today_journeys.rs` — are disjoint files. The chunk can
be cut now; a rebase onto a landed sibling is stage 3's ordinary rebase
dance, and no conflict is expected (none of the five files is in any
sibling's diff).

## 7. Explicit non-goals

- **Any production change.** The chunk's diff is three test-side files;
  the bite-proof production edits (models.rs `due_open` derivation,
  board-layout.slint seek slop) are planning/implementation-session
  throwaways, restored before any commit, proven byte-identical by
  `git status --short` + `git diff` afterwards. **The mid-flight
  re-zero defect is NOT fixed here** — it routes to the backlog issue
  (§2b, §11) and a `fix(ui)` chunk.
- **#1816's anchor facts** — the writer pin, the placement law, and the
  re-export stay exactly as landed (`1ba968d85`); the new journey only
  reads them.
- **The other `us74`/`us75` bounds** —
  `a_landing_in_the_fitting_regime_rearms_nothing`, `us75_s1`, `us75_s2`
  are already viewport-relative; `the_columns_viewport_insets_*` pin
  the gutter itself. Only the two `us74_s2` bounds move.
- **The `us84_s3` slot and the `us84_s4` rect pin** — s3 is unclaimed
  by any plan on this tree (this chunk does not invent a story for it);
  s4's probe pin lands with the fix chunk, not here (§2d).
- **No journey-plan gate** — §9.

## 8. Mutation hand-off note

Test-only chunk: **no `cargo mutants` run is expected or permitted in
stages 2–3** (operator ruling 2026-12-16, AGENTS §10). Accept-list
answer: **no `scripts/mutation-accepted.txt` pin sits in a touched
file's changed region** — the accept-list's only `view_state.rs` entry
is `:1952` (`switch_plan_pane`'s toggle `+`, #1602), far from this
chunk's `select_break_rule_cursor` (`:1606`) and test-module insert
(`~:11640`); `columns_seek_probe_tests.rs` and
`task_editors_and_today_journeys.rs` carry no accept-list entries (the
accept-list pins production lines only; this chunk changes none). The
planner never edits the accept-list. Note for the follow-up `fix(ui)`
chunk: its production touch (`task-view.slint`) carries no accept-list
entry either (verified by the same grep), so its mutation hand-off can
reuse this section's method.

## 9. UX coverage answer

**No UX journey plan is required or cited.** The chunk adds no
user-visible verb, badge, view, or setting — it pins already-shipped
presentation behavior at the test tiers (`docs/ux_planning.org`'s
activation applies to user-visible capability, which a pure test chunk
does not add). No journey plan nominates these tests (the M3a UX plan's
US-84 stories are s1/s2; this chunk adds the issue-proposed s4 probe
and one reader-unreachability journey as regression pins, not surface
work). `scripts/ux-coverage.sh --gate` is therefore not run — the gate
is never CI and there is no plan for it to check.

## 10. Stage prompts (paste-ready)

### Prompt 1.2 (implementation)

```text
You are the stage-2 IMPLEMENTATION agent for the "three lowest-layer test pins" lane (branch test/ui-low-tier-pins) in the taskboard repo at /home/viktoria/src/taskboard; the worktree is ../taskboard-WT-test-ui-low-tier-pins (recreate it on that branch if missing — never on main; if the branch's PR already landed, work test/ui-low-tier-pins-v2 off the fetched origin/main instead, AGENTS §8).

LONG-COMMAND DISCIPLINE (binding, verbatim from the dispatch law docs/agent_dispatch.org §2): a subagent is killed after ~600s without observable activity, so long silent commands kill working agents. (1) The coverage trio never runs inside a subagent — your gate is the pre-commit hooks (automatic) plus `scripts/run-quality-gates.sh cargo nextest run --workspace` (the wrapper's arbitrary-command mode, flock-safe, ~4–6 min; background + poll with useful work between polls). (2) Any command you expect to exceed ~5 minutes runs backgrounded, with short interleaved polls and useful work between polls — and you commit all landed work BEFORE any wait. Flock deferral (#879): when the gate lock is contended and no other useful work remains, never block — commit all landed work, report "gate deferred: lock held by <holder>", and end your stage; the dispatcher runs the gate. (3) Every cargo invocation — a targeted `cargo nextest run -p …`, clippy, any build — routes through `scripts/memory-gate.sh <command>`; the full suite keeps `scripts/run-quality-gates.sh cargo nextest run --workspace` (the argument form; NEVER the wrapper bare). Never `cargo mutants`; never `--no-verify`; never push; never touch main.

1. Read AGENTS.md (§5 test directives, §7 artefact rules, §10 gates), the plan .artifacts/plans/2026-12-20-low-tier-test-pins-plan.md (§2c, §3, §4 are normative for what LANDS — test names, exact assertions, RED-proof recipes, commit shapes; §2b/§2d are the STOPPED rect leg and its carried prescription — do NOT implement them), and docs/testing_strategy.org §7/§9.
2. Execute the three tasks in issue order (#1807 anchor leg → #2004 → #2066), one commit per issue, each commit standalone (a correct build, a green fast gate over the suites the task's tests live in):
   - #1807: ONLY the anchor journey per §2c, exactly its nine assertion blocks; run the prescribed bite-proof RED BEFORE committing (throwaway models.rs edit, restore, `git status --short` clean), keep the measured outputs in your report. The commit body says `Refs #1807` (the issue stays open) and the agent comments the defect summary + backlog-issue number on #1807 after committing.
   - #2004: the unit pin per §3b; bite-proof RED per §3b before committing; `Closes #2004` in the body.
   - #2066: the re-anchor per §4b; bite-proof per §4b (slop GREEN on old bounds / RED on re-anchored) before committing; `Closes #2066` in the body.
3. The pre-commit hooks (fmt + clippy + slint lint) run on every commit automatically; never --no-verify. Test-only chunk: no production file may appear in any commit's diff; if a run reports a golden/atlas/manifest.toml diff, STOP and report (the plan's §5 STOP rule).
4. No push, no PR — shipping is stage 3's last task. Never push to or merge main.
5. Backlog issues: open/comment on `backlog:` GitHub issues autonomously for any out-of-scope finding (AGENTS §7 standing authorization) — "no push" never means "no issues"; list the issue numbers in your report.

Report: per-gate results, each pin's GREEN + measured RED outputs (quote the failing assertions), any deviation from the plan and why.
```

### Prompt 1.3 (review)

```text
You are the stage-3 REVIEW agent for the "three lowest-layer test pins" lane (branch test/ui-low-tier-pins) in /home/viktoria/src/taskboard; the worktree is ../taskboard-WT-test-ui-low-tier-pins.

LONG-COMMAND DISCIPLINE (binding, verbatim from the dispatch law docs/agent_dispatch.org §2): the coverage trio never runs inside a subagent — your gate is the pre-commit hooks plus `scripts/run-quality-gates.sh cargo nextest run --workspace`; any command expected over ~5 minutes runs backgrounded with useful work between polls; commit all landed work before any wait; flock deferral: never block on a held gate lock — report "gate deferred: lock held by <holder>" and end your stage. Every cargo invocation routes through `scripts/memory-gate.sh <command>`. Never `cargo mutants`; never `--no-verify`; never merge; never touch main.

1. Read AGENTS.md, the plan .artifacts/plans/2026-12-20-low-tier-test-pins-plan.md (the code-quality mandate in §1 and the acceptance criteria in §2–§4 apply to you), docs/testing_strategy.org §7/§9.
2. Begin by rebasing onto main: `git fetch origin --prune`, rebase the branch onto origin/main (AGENTS §8's rebase dance — drop already-merged duplicate commits; resolve only real conflicts), push --force-with-lease if the rebase rewrote history.
3. Review the full branch diff versus the post-rebase base. Functional focus (this chunk's specific traps): (a) the diff is EXACTLY the three test-side files of §6 — any production file in the diff is a blocker (the plan's §2b defect must NOT have been "fixed" here); (b) the #1807 commit says `Refs #1807` and the other two say `Closes #N`, each standalone; (c) no test was weakened: us84_s1, the_walk_landing_clears_both_twin_cursors, the_pointer_landings_demote_the_roster_cursor_too, and the two us74_s2 bounds' replacements must all be present and strictly stronger-or-equal; (d) the us74_s2 bounds are derived from columns_viewport_box — a literal 12 anywhere in them is a finding; (e) no text assertions, no sleeps, no fixture-behavior pins (AGENTS §5); (f) no golden/manifest.toml byte changed (§5 STOP rule).
4. Code-quality mandate: naming, comment discipline (constraints, not narration), no dead code or speculative generality, test quality per AGENTS §5; the SRP line is AGENTS §2's crate boundaries; a single level of abstraction per function body. Findings are fixed on the branch (amend/reword — no duplicate-subject fixups).
5. Re-run the fast gate yourself: `scripts/run-quality-gates.sh cargo nextest run --workspace` (the argument form); any failure is a finding.
6. Ship: push the branch, open the PR to main with gh (title summarizing the three pins, body listing the three Closes), then report the URL. Your scope ENDS at PR-open — the dispatcher owns gh pr checks --watch, the mergeStateStatus CLEAN verification, teardown, and at-merge issue closures.
7. Backlog issues: open/comment on `backlog:` GitHub issues autonomously for any out-of-scope finding (AGENTS §7 standing authorization); list the numbers.

Report: verdict, findings (functional + mandate), what you fixed, PR URL. Never merge; never touch main; do not watch CI.
```

## 11. Completion bookkeeping

- The #2004 and #2066 commits close their issues (`Closes #N` in the
  body); the #1807 commit annotates it (`Refs #1807` — the issue stays
  open for the rect leg); the dispatcher performs the at-merge closures
  for #2004/#2066 after the user merges (stage 3's scope ends at
  PR-open) and comments the landing on #1807.
- **Deliberately not dispatched here**: the mid-flight re-zero
  production fix + its `us84_s4` pin (the backlog issue this plan files
  carries the evidence and the proposed fix direction; §2b/§2d); the
  `us84_s3` story slot; any other coverage gap discovered during
  implementation → a `backlog:` issue per the standing authorization,
  not absorbed into this chunk.
- Follow-up: the `fix(ui)` chunk that fixes the mid-flight re-zero
  (guarded push functions) and lands §2d's probe pin RED→GREEN.
