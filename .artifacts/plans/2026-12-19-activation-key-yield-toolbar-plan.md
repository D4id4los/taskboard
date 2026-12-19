# Activation key yield on the toolbar — the view chain yields Return/Space to a focused activation stop (chunk plan)

Date: 2026-12-19. Owner: compressed dispatch chunk 9 (docs/agent_dispatch.org
§7: per-chunk plan first, then implementation in one session; the PR is
MERGE-HELD for the operator's look at renders of the real widget). Issue:
#1926. Ruling: Decision 26.7 — "Option A, as drawn in the sheet's A: the
view chain yields Return/Space to a focused activation widget; piloted on
the toolbar per the report's phasing" — FINAL (operator, 2026-12-16).
Worktree: `taskboard-WT-feat-activation-key-yield-toolbar`, branch
`feat/activation-key-yield-toolbar` (off `origin/main` `3c1bdaf4e`).
Normative inputs: the UX journey plan
`.artifacts/plans/2026-12-17-rulings-wave-1-activation-key-yield-ux-plan.md`
(US-1; W-1–W-4; R-1, R-2), dispatch plan §1/§10, report Q-1926, sheet
`2026-12-16-design-batch-needs-design-mockups.html` §4 (the drawn option A:
"segment picks — view binding waits"; states that differ: "Return/Space
over a focused RadioStop/ActivationStop/CheckBox activate that widget
instead of routing the view verb").

## Scope (exactly the ruling + the drawn option A)

The key-root capture (`ui/app-window.slint` `capture-key-pressed =>
intercept-key`) keeps every view-chain binding EXCEPT: when a toolbar
view-switcher segment (`RadioStop`) holds slint focus and the stroke is
bare Return or bare Space, the capture yields (rejects) so the focused
segment's own raw-key half fires `activated()` and the segment picks.
Pilot scope: the toolbar's SegmentedControl only, per the ruling's
phasing — no other surface publishes the yield fact in this chunk.

Verified premises (read on `origin/main`): the capture is installed from
the Rust adapter (`src/adapter/mod.rs` `on_intercept_key` → `sync.rs`
`intercept`); Return binds `HabitEdit` on Today
(`keymap/presets.rs` HABIT_TODAY_ROWS) and `TaskEdit` on Board
(presets.rs `(TaskEdit, Board, ["Return"])`); Space binds `TaskComplete`
on Board and Today (presets.rs, the TaskComplete rows); the RadioStop
raw-key half already fires `activated()` on bare Return/Space wherever
the chain leaves the strokes unbound (`ui/widgets/focus-stops.slint`,
the M2c grammar, journey `us91_s2` through the settings picker).

## The exact rule (checkable without reading the code)

1. Focus a toolbar view segment with Tab (or Shift+Tab).
2. Press Return — the segment activates: the view switches to the
   segment's view (Board segment → Board, Today segment → Today), and
   the view chain's own Return verb (edit the anchored habit on Today /
   open the walked task on Board) does NOT fire.
3. Press Space on a focused segment — same activation; the chain's
   complete-task verb does NOT fire (a walked task's done state is
   untouched).
4. With NO toolbar segment focused, Return/Space keep today's verbs
   exactly (habit editor opens on Today; the walked task completes on
   Board).
5. Only the BARE strokes yield: Ctrl/Alt/Shift/Meta + Return or Space
   route the chain as before (Ctrl+Space still reopens; a text field
   holding focus excludes a segment holding focus — slint focus is
   exclusive). A pending keymap prefix still owns Return (the prefix
   abort semantics are untouched — the yield only deflects a direct
   `Action` answer of the resolver, the existing task-view reservation's
   exact precedent shape).
6. A menu or the palette being open keeps today's behavior (the same
   gates the task-view reservation consults).
7. Non-toolbar activation stops behave exactly as today: the task view's
   cell stops keep their existing reservation; the settings picker's
   segments need no yield (their chain leaves the strokes unbound, the
   raw-key half already picks — `us91_s2` stays green).

Sheet-vs-prose check: the sheet's drawn option A and the ruling text
agree ("segment picks — view binding waits"); no disagreement to note.

## Design (the smallest faithful delta)

The capture consult is the special-case-C reservation consult
(`src/adapter/sync.rs` `intercept_inner`, the `reserved` computation
feeding the `Resolution::Action` arm's yield). The task-view cell stops
already publish a focus count (`EditingFacts.activation-focus-count`)
that this consult reads; the toolbar segments publish nothing — that is
the whole defect. Delta:

1. `ui/editing-facts.slint`: `EditingFacts` gains
   `switcher-focus-count` (the same +1/−1 count discipline; documented
   as counting the TOOLBAR view-switcher's segments only, and
   deliberately NOT reset by the adapter's `reset_editing_facts` — the
   toolbar never unmounts, so zeroing at a view swap would strand an
   engaged segment: the pick itself swaps the view while the segment
   keeps focus, and the next Return would route the chain verb again).
2. `ui/compositions/toolbar.slint`: the Toolbar publishes the fact —
   the derived-property wrap idiom (`property <bool>
   switcher-stop-focused: view-switcher.focused-slot >= 0;` +
   `changed` handler) bumps the count. The shared
   `widgets/segmented-control.slint` is NOT touched: the settings,
   timers, export, recur-editor and task-view pickers must not publish
   (R-2 / pilot scope; stage-3 trap (c)).
3. `src/adapter/sync.rs`: the `reserved` consult reads
   `activation_focus_count > 0 || switcher_focus_count > 0` — the
   yield branch in the `Action` arm already returns false (delivery
   continues into the focused RadioStop's `key-pressed`). No keymap
   preset table changes (stage-3 red flag), no new seam callback, no
   new command/request.

`keyscope::activation_reserved` is unchanged (it already takes "an
activation stop holds focus" as one bool — a focused toolbar segment IS
an activation stop; the drawn option A's widget-class wording). The
behavior is observable only at the window-level intercept, so the
journeys are the lowest layer that can pin it; no synthetic unit test
re-implements the consult.

## Tasks (self-standing commits, compile order)

- **T1 — `docs(plan)`: this file.**
- **T2 — `test(ui-slint)`: the two green pins** — new journey file
  `crates/taskboard-ui-slint/tests/journeys/toolbar_activation_journeys.rs`
  (registered in `tests/journey_suites.rs`) with
  `us1_s1_tab_focuses_the_board_segment` (W-4: Tab reaches the Board
  segment, the focused element is the radio stop) and
  `us1_s4_chain_verbs_fire_when_no_stop_is_focused` (W-3/R-1: Return on
  Today opens the habit editor (typed: `View::TaskDetail` + habit
  model); Space on Board with a walked task completes it (typed:
  `SetTaskDone` at the boundary)). Green before any production change.
- **T3 — `feat(ui-slint)`: the yield + the two delta journeys.**
  First RED: write `us1_s2_return_picks_the_focused_board_segment`
  (W-1/AC-1: focus the Board segment over Today, stroke Return, assert
  typed pick `View::Board` + the habit editor did NOT open + zero
  boundary commands) and `us1_s3_space_picks_the_focused_today_segment`
  (W-2/AC-2: focus the Today segment over Board with a walked task,
  stroke Space, assert typed pick `View::Today` + the walked task NOT
  completed — `assert_commands(&[])`). Run → both fail because the
  chain verb fires instead (the exact defect). Then land the design
  delta above; run → all six green. One commit (a red-tests-only commit
  would break the every-commit-stands-alone rule; the red run is
  captured in the stage report as the red/green evidence).
- **T4 — `docs`: the §5.1 capture-law amendment.** The law's text home
  is `docs/widget_interactions.org` §5.1 ("The single key scope") — it
  gains the yield exception as law (bare Return/Space defer to a
  focused activation stop; the task-view reservation joined by the
  toolbar switcher pilot; prefix/menu/palette semantics unchanged;
  Decision 26.7 provenance). `docs/architecture.org`'s adapter
  clause ("=adapter= (the root-FocusScope capture interception)") gains
  the one-line yield exception pointer — the dispatch plan's
  "architecture.org §5.1" maps to these two homes; noted in the stage
  report.

## Named tests (the ux-coverage nominations)

| W row | step | test |
|---|---|---|
| W-1 | US-1/S2 | `toolbar_activation_journeys::us1_s2_return_picks_the_focused_board_segment` |
| W-2 | US-1/S3 | `toolbar_activation_journeys::us1_s3_space_picks_the_focused_today_segment` |
| W-3 | US-1/S4 | `toolbar_activation_journeys::us1_s4_chain_verbs_fire_when_no_stop_is_focused` |
| W-4 | US-1/S1 | `toolbar_activation_journeys::us1_s1_tab_focuses_the_board_segment` |

All assertions are typed (the picked `View`, the presence/absence of
`StateCommand`s, the task's done state) — no label/text assertions, no
sleeps (`advance_time(0)` delivery passes only). AC-3's "existing keymap
journeys stay green" is the full-suite run; the M2c `us91_s2` journey is
named as the canary.

## Goldens

NONE. The delta is transient key routing; no pixel changes (the focus
ring the segments already paint is untouched — W-4 is display-only via
the existing a11y/focus machinery). No `.geometry.toml` sidecars, no
atlas remount cells, no `#1879` re-verification is triggered.

## Inventory rows

NONE added or flipped. Justification per inventory: `repeater_refresh_guard`
pins `window.on_*` / global callback installs (none added — the fact is a
plain property read at the existing intercept); `seam_inventory` pins
callback installs (none); `menu_key_scope_inventory` /
`overlay_host_stacking_inventory` pin host mounts (untouched);
`view_mount_inventory` / `ui_purity_inventory` pin mounts and crate purity
(untouched). The suite run verifies all stay green.

## Blast radius (the stage-1 at-risk classification)

The publication lives only on the Toolbar composition, so only a journey
holding focus on a TOOLBAR switcher segment while stroking Return/Space
could change behavior. Corpus scan at implementation time:
- `m2c_option_switcher_chrome_journeys` (`us91_s2`, `us91_s3`): the
  settings keymap picker — no toolbar focus; unaffected. Canary.
- Detail-cell / editor journeys stroking Return/Space
  (`detail_focus_journeys`, `batch2b us2_s1`, `action_roundup_and_walk`
  the Space-over-field pin): focus sits on cells/fields, never on a
  toolbar segment; unaffected.
- Tab-walk journeys (`focus_law_journeys`, `focus_restore_*`): stroke
  Tab, not Return/Space at toolbar stops; unaffected.
- The riskiest shape — a walk that happens to END on a switcher segment
  and then strokes a verb key — does not exist in the corpus (verified
  by grep at T3 time; any hit gets re-classified before the run).
The full `nextest` suite is the arbiter.

## Render evidence (merge-hold sheet)

`/var/tmp/activation-key-yield-review/` — captured through the journey
harness's headless-render snapshot path (`driver::snapshot()`), frozen
clock, both palettes (UiSettings.theme), 1.0 and 0.5 scales:
the toolbar with a focused Board segment (the focus ring visible — the
state Return now picks), and the post-pick state (Board picked). A
README.txt lists each cell; images are review artifacts only, never
committed.

## Explicit non-goals

- No widening beyond the toolbar pilot: no publisher on the shared
  SegmentedControl, the settings pickers, the board-bar stops, or the
  kiosk chrome (widening candidates named in the stage report for the
  operator; a backlog issue if demand surfaces).
- No keymap preset table edits — every chain binding stays byte-identical.
- No change to the RadioStop raw-key half or the TabStop.
- No focus-after-pick behavior change (the pick rides the existing
  `switcher-*-clicked` seams and the existing view-switch restore law).
- No `scripts/mutation-accepted.txt` edits; shifted pin lines are
  reported instead.

## Merge hold

Stage-3 opens the PR (`Closes #1926`) and HOLDS: the operator reviews
the render sheet before merge (dispatch plan §13).
