# Habit-history dialog settles the armed popovers (chunk plan, #1990)

Date: 2026-12-18. Owner: compressed dispatch chunk (issue #1990, ruling
Decision 28). Worktree: `taskboard-WT-fix-habit-history-settles-popovers`,
branch `fix/habit-history-settles-popovers` (at `origin/main`
`fe2aaa0c6`). Inputs: the operator ruling on #1990 (2026-12-17 session,
Decision 28 = option 1 — FINAL: the habit-history dialog SETTLES the
timer-setter and habit-pause popovers on open, the export dialog's
treatment); the stacking law `docs/widget_interactions.org` ("The overlay
stacking law", clause 4 + the pair annex); the swept pair table
`crates/taskboard-ui-slint/tests/inventory/overlay_host_stacking_inventory.rs`;
the dispatch plan `.artifacts/plans/2026-12-17-rulings-wave-1-dispatch-plan.md`
chunk 3 (Decision 27's option A — the rows were tabulated honestly;
Decision 28 now flips the verdict) and
`.artifacts/reports/2026-12-16-design-batch-needs-design-rulings-report.md`
(the ruling session's context).

## The ruling, restated as behavior

Opening the habit-history dialog closes any open timer-setter or
habit-pause popover (CLOSES-THE-OTHER, never refuse — the B3b modality
rule's shape). The alternative (gating the two popover chords behind the
dialog's mask) was NOT chosen. No other behavior changes; no visual
change: a settle only closes an ARMED popover, so goldens are untouched.

## Verified reality (read at `fe2aaa0c6`)

- The ONE opener: `open_habit_history_from_subject`
  (`crates/taskboard-ui-slint/src/adapter/effects.rs:940`) — the
  `(Flow::None, UiEffect::HabitHistoryOpen)` interpret arm
  (`adapter/interpret.rs:899`) and the editor's History-row seam
  (`adapter/seams/board.rs:603`, `on_habit_editor_history_clicked`)
  converge here. It resolves the subject (`habit_edit_subject()` else
  `view_state.subject_habit()`), then mounts via
  `view_state.open_habit_history(habit, today)`. A subjectless dispatch
  arms the typed no-target notice and mounts nothing. Kiosk dispatch is
  structurally inert at the arm (`interpret.rs:893`, R-3).
- The settle family: `settle_sibling_popovers`
  (`adapter/sync.rs:1059`) disarms the three independent popovers
  (`TimerSetter`, `HabitQuota`, `HabitPause` — `adapter/mod.rs:90`)
  through their existing funnels, then restores focus. Modal/chord
  members call it with `keep: None` before mounting: `OpenMenu`,
  `UndoBranchesOpen` (effects.rs:100,130), `ExportDialogOpen`
  (interpret.rs:1157), `BeginCapture`, `ToggleFocusMode`,
  `OpenReviewWalk` (interpret.rs:248,274,713). The export dialog is the
  ruled precedent ("the same treatment the export dialog already gets").
- The chord route (the live co-open route the ruling forecloses):
  `(ActionId::HabitHistory, ContextId::Today, &["Ctrl+Shift+i"])`
  (`keymap/presets.rs:225`). The setter and the pause editor arm NO key
  mask (no `TimerSetter`/`HabitPause` context anywhere in
  `keyscope.rs`/`presets.rs`), so the Today tail survives in the chain
  and the chord resolves over an armed popover. Subject-gated: the pause
  seam arms `focused_habit` (`seams/habit.rs:167`); the setter's open
  seam clears nothing. The pause editor's through-field autofocus holds
  the D20 insert phase (chain `[ViInsert, Global]`, the chord starves)
  until focus walks off the fields — the row's IconButtons are tab stops
  (`ui/compositions/habits.slint:440-466`, one Tab from the autofocus
  field lands on the check IconButton).
- The pinned today-rows: `PAIR_TABLE` carries exactly two
  `StackedAccepted` rows — `timer-setter × habit-history` and
  `habits-pause × habit-history`
  (`overlay_host_stacking_inventory.rs:720-741`). Their structural
  basis is the absence scan
  `the_history_dialog_chord_route_survives_over_the_mask_less_popovers`
  (same file, ~2085): it asserts the opener body contains NO
  `settle_sibling_popovers`/`disarm_` and the interpret arm settles
  nothing. The family scan
  `the_independent_popover_openers_cross_close_their_siblings`
  (same file, ~1876) asserts every OTHER opener runs the funnel — the
  history opener is absent from it.
- Goldens: only `habit-history-1.0-1000.{png,geometry.toml}` exist for
  the history dialog; no golden shows a popover stacked over it (no
  timer-setter/pause/quota goldens at all). The golden fixtures arm no
  popover, so the settle is a no-op there — zero golden changes.
- `scripts/mutation-accepted.txt` pins only `presentation.rs` and
  `view_state.rs` lines; this chunk touches `adapter/effects.rs` and
  test files — no pinned line can shift.

## Change 1 — the opener joins the settle family (production, minimal)

In `open_habit_history_from_subject` (effects.rs), inside the
subject-resolved branch, AFTER the day/today computation and BEFORE the
mount (`view_state.open_habit_history`):

```rust
self.settle_sibling_popovers(window, None);
```

with a comment naming B3b (#1254) + Decision 28 (#1990) and the export
dialog's shape (the mask-less setter/pause are the live victims; the
quota arm is defensive — its own total mask already blocks every chord).

Placement law: inside the ONE opener, not the interpret arm — the arm
convention ("the subject resolution, the kiosk/subject refusals, and the
view-state write happen in exactly one place") plus the editor History
row seam both get the settle; the refusal branch (no subject) settles
nothing (nothing becomes exclusive — the dialog does not mount), which
is the quota-refusal path's existing shape. `keep: None` matches the
modal members (export dialog), not `Some(_)`, because the history dialog
is not an `IndependentPopover`.

## Change 2 — the journey pin (TDD: written FIRST, red, then green)

`us4_s3_habit_history_takeover_closes_armed_popovers` in
`crates/taskboard-ui-slint/tests/journeys/m3b_overlay_stacking_journeys.rs`
(the us4 modality family's file, after `us4_s2_chord_takeover_closes_armed_vm_modal`;
uses its idioms — `state_habit`, `open_setter`, raw chord strokes, the
window-property bits). Two legs, each: arm the popover, arm the subject,
stroke the history chord, assert the dialog mounted AND the popover
closed; then the dialog's own Escape closes it.

- Leg 1 (setter): `invoke_habits_log_clicked(0)` arms `focused_habit`
  (the #1711-proven shape), `open_setter` (the header button — its seam
  clears no subject), assert setter open; `Ctrl+Shift+i` (parses via
  `keymap::stroke::parse`); assert `get_habit_history_open()` (the chord
  resolved + subject resolved — today this passes, the co-open is live)
  and `!get_timer_setter_open()` (THE pin — red today: the setter stays
  open under the dialog). Escape; assert history closed.
- Leg 2 (pause): `invoke_habits_pause_asked(0)` (arms `focused_habit`
  AND the pause editor — the seam at habit.rs:167), assert pause open;
  one raw `Tab` walks focus off the autofocus through-field onto the
  row's check IconButton (the insert phase drops, the Today tail
  returns — the swept route's own basis); `Ctrl+Shift+i`; assert
  `get_habit_history_open()` and `!get_habits_pause_open()` (red today
  for the same reason). Escape; assert history closed.

Assertions are typed/structural window-property reads only; no sleeps
(`advance_time(0)` ticks only), no label/text asserts, deterministic.
No `assert_commands` pinning beyond what the legs need (none — the
settled outcome is the mounted flags).

## Change 3 — the inventory flips (structural scans, blanked-source discipline)

`crates/taskboard-ui-slint/tests/inventory/overlay_host_stacking_inventory.rs`:

1. `PAIR_TABLE`: the two rows flip `StackedAccepted` →
   `ExclusiveByAdapter` (the vocabulary's correct class: an adapter seam
   closes one host when the other opens). Basis cells name the opener's
   settle (`open_habit_history_from_subject` runs
   `settle_sibling_popovers` before the dialog mounts; Decision 28,
   #1990) and keep the route facts (the Today-bound chord over the
   mask-less popover's plain chain; subject-gated) so the row explains
   WHY the class is `ExclusiveByAdapter` and not `ExclusiveByMask`. The
   comment above the rows ("the history dialog's opener does NOT … per
   option A's honest inventory") is rewritten to the flipped verdict.
2. `the_history_dialog_chord_route_survives_over_the_mask_less_popovers`
   is rewritten (renamed — "survives" now reads as debt): it keeps the
   route-basis assertions that stay true (keyscope carries no
   `HabitPause` token; the masks list names no `HabitPause`; the presets
   bind `HabitHistory` at `ContextId::Today`; the interpret arm routes
   through `open_habit_history_from_subject`) and FLIPS the absence
   assertions into the family membership (the opener body CONTAINS
   `settle_sibling_popovers`, before `open_habit_history(`). The
   "arm settles nothing" assertion and its rationale are retired — the
   settle's home is the opener, and the family scan pins presence there.
3. `the_independent_popover_openers_cross_close_their_siblings` gains
   the history opener's scan (the effects.rs `open_habit_history_from_subject`
   block contains `settle_sibling_popovers` — the same structural shape
   as the `OpenMenu`/`UndoBranchesOpen` effect-arm entries), so the
   family scan is again complete over every opener. Its doc comment's
   opener list gains the history dialog (Decision 28, #1990).

No other inventory test touches the history opener (verified:
`the_dialog_arming_heads_are_total_masks_excluding_the_chord_hosts` and
`the_setter_arms_no_key_mask_so_the_global_chords_resolve` pin mask
facts unaffected by this change).

## Change 4 — the law doc stays the law's home

`docs/widget_interactions.org`:

- Clause 4's per-surface table gains the habit-history row: opener
  `open_habit_history_from_subject` (the `(Flow::None,
  UiEffect::HabitHistoryOpen)` arm + the `on_habit_editor_history_clicked`
  seam), evidence `src/adapter/effects.rs`, settles the three popovers
  (the mask-less setter/pause live; quota defensive) — the export
  dialog row's twin.
- The pair annex: the `timer-setter` and `habits-pause`
  `ExclusiveByAdapter` rows' newer-surface lists gain `habit-history`
  ("menu-host / undo-picker / palette / export / habit-history / flow
  chords"), with Decision 28 named.

## Goldens

Zero golden changes expected (see Verified reality). Any golden diff =
STOP and report as an operator question (per the dispatch prompt).

## Gates

Pre-commit hooks + `scripts/memory-gate.sh cargo fmt --all -- --check`
before each commit; then all green: `scripts/memory-gate.sh cargo
clippy --workspace --all-targets -- -D warnings`,
`scripts/run-quality-gates.sh cargo nextest run --workspace`,
`scripts/memory-gate.sh cargo test --doc --workspace`,
`scripts/memory-gate.sh cargo deny check`. Every cargo invocation via
`scripts/memory-gate.sh`; the full suite only via
`scripts/run-quality-gates.sh`; never the coverage trio, never
`cargo mutants`, never `--no-verify`.

## Out of scope / traps

- No other behavior: the refusal branch, kiosk arms, the menu route
  (already behind OpenMenu's settle), and the editor route (its editor
  masks the chain) change nothing observable; only the chord route over
  an armed mask-less popover is live-to-dead.
- Do not add a mask/context for the popovers (that was the NOT-chosen
  option); do not touch `settle_sibling_popovers` itself.
- The journey leg 2's Tab count is fixture, not assertion: exactly one
  raw Tab from the autofocus field (the check IconButton is the next
  stop). If the red run shows the chord starving, re-read
  `ui/compositions/habits.slint`'s stop order before touching anything.
- TDD order: the journey test is written and run to RED in the working
  tree (both legs' close-asserts fail on the still-open popover, the
  dialog-open asserts pass) BEFORE Change 1 exists; the failure output
  is recorded in the chunk report. Commit hygiene (§8: every commit
  stands alone, a correct build) forbids committing the red state, so
  the green commit carries test + fix together.
- Commit shape: the plan commit first (this file, `docs(plan)`); then
  ONE green commit `fix(ui): the habit-history opener settles the armed
  popovers (#1990)` carrying Change 1 + Change 2 + Change 3 + Change 4
  (the inventory/doc flips assert the new structural fact and would be
  red without it — same commit). fmt before each commit.
