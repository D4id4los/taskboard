# The timer-setter yields to the one-overlay rule — plan (#1905)

Issue: https://github.com/D4id4los/taskboard/issues/1905 — the two co-open
paths it names, re-measured on `origin/main` @ `cf7be9fcf` (the issue's
citations date from 2026-12-04; the #2111 keyboard-takeover landing has
since retired the keyboard faces of BOTH paths — §2.1).
Branch: `fix/timer-setter-co-open-2026-12-22` (base `origin/main` =
`cf7be9fcf`; the plan's own commit rides first — this file is the amended
stub).
Worktree:
`/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-timer-setter-co-open-2026-12-22`.

**Line-number provenance (binding):** every `file:line` below is cited on
THIS tree (branch head = `cf7be9fcf` + the plan stub; the code state is
`cf7be9fcf`'s). The sibling lanes in flight (#2210 script work, #2215 a
cold UI-test build, landing chains PR #2224/#2229/#2231) touch none of
this chunk's allowed files. Stage 2 re-verifies every coordinate before
editing — the SHAPES cited are the contract, not the numbers.

## 1. Scope

The issue's headline premise is stale in one half and live in the other.
The timer-setter DOES arm a key mask today (the `TimerSetter` total mask,
#2111 option B, landed in PR #2188 commit `3ae23e773`), so both issue
paths' KEYBOARD faces are already closed and pinned GREEN by the
re-pinned chord journeys (§2.1). What remains live on `main` are the two
STRUCTURAL faces the issue's invariant text names:

- **Face A (issue path 1's direct face)** — the subject-aware
  `Ctrl+Shift+i` redirect converts the settle-covered `HabitHistory`
  opener into the settle-UNcovered `TaskTrackEntries`
  (`src/adapter/sync.rs:1589-1601`), so the track-entries modal mounts
  over an armed timer-setter with no settle, breaking the M3b clause-4
  modality rule ("every independent opener runs it before arming
  itself") and the "at most one `TimeField`-hosting parent mounted at
  once" invariant (the shared `TimeFieldFacts.open` class global,
  `src/adapter/seams/tracking.rs:87`).
- **Face B (issue path 2's structural face)** — no site enforces the
  setter's view binding: the mount unit has no view gate
  (`ui/app-window.slint:1502`) and no view-change site disarms the
  armed setter, so any direct-route view change leaves `timer-unit`
  mounted over the new view (alongside `editor-unit`/`track-unit` on
  TaskDetail — the issue's "survives view switches into TaskDetail").

The contract DECIDES Face A (§3.1 — closes-the-other, never refuse); it
does NOT decide Face B (§11 — an operator ruling with three options and
a recommendation). Stage 2 implements Face A and STOPS on Face B.

Merge class: **ON GREEN** for the Face-A diff (purely a settle change,
no key route added or removed — the proof is §6: no keymap surface in
the diff, both keymap snapshots byte-identical, the chord-face journeys
green). The Face-B remedy re-classes only if the operator rules option 2
(§11 — it touches the mask's mirror; HELD for keyboard review then).

One commit at the end of stage 2 (Face A; the Face-B remedy joins the
same commit or a second `fix(ui): …` commit once the ruling lands —
§12.1):
`fix(ui): the track-entries opener settles the armed timer-setter (#1905)`.

## 2. Verified premises

### 2.1 What the mask already retired (the issue's keyboard faces)

- The `TimerSetter` total mask is landed: `crates/taskboard-ui-slint/src/shell.rs:92-97`
  (`pub timer_setter: bool`, "mirrors `window.get_timer_setter_open()`…
  the key scope stack flips to `[TimerSetter, ViInsert, Global]` and the
  zero-row head starves every other stroke"),
  `crates/taskboard-ui-slint/src/keyscope.rs:211-224`
  (`independent_popover_mask_arm`'s timer_setter arm — "while the panel
  holds, NO key resolves against the view beneath it… the Global chords
  (menu, undo-picker, history, row menu, the vi view flips) are inert
  until the doorway Escape dismisses it"). Landed by PR #2188 (`3ae23e773`,
  the #2111 option-B ruling; the ruling text and the landing are on
  issue #2154's thread, comment 2026-12-22T12:40:23Z).
- The chord face of the issue's path 1 is PINNED INERT (GREEN on main):
  `us4_s3_habit_history_takeover_closes_armed_popovers`'s setter leg
  (`tests/journeys/m3b_overlay_stacking_journeys.rs:2224-2244` —
  Ctrl+Shift+i over the armed setter: nothing mounts, the setter stays
  armed, Escape dismisses). The view-flip face of the issue's path 2 is
  PINNED INERT too: `us4_s5_row_menu_chord_takeover_closes_armed_popovers`'s
  raw-flip leg (`:4421` — the raw `g`/`t` strokes leave the view
  unchanged; `press(NavNextView)` would panic at the masked hint lookup).
  The stacking inventory carries the mask-face verdicts:
  `tests/inventory/overlay_host_stacking_inventory.rs:548-571`
  (`timer-setter × menu-host` and `timer-setter × undo-picker`,
  ExclusiveByMask) and `:697-708` (`timer-setter × habit-history`,
  ExclusiveByAdapter — "the Today-bound Ctrl+Shift+i chord never
  resolves over the armed setter").
- Consequence: the issue's two LIVE co-open paths AS FILED are retired
  at the keyboard tier. What this chunk closes is the funnel tier the
  mask cannot see: `dispatch_action` (`src/lib.rs:801-803`, "the
  automation/test seam for the action layer without a keyboard event
  loop") routes `route()` directly — the mask never sees it — and so
  does every future direct route (a new seam, a notification
  affordance). The B3 doctrine sentence is the house's own answer:
  "converts the accidental exclusion into a structural adapter
  invariant" (`docs/widget_interactions.org:680-682`).

### 2.2 The redirect and the settle gap (Face A)

- The rewrite: `route_inner` flips `ActionId::HabitHistory` →
  `ActionId::TaskTrackEntries` on Today (desktop, walk subject Task,
  menu subject not Habit) and arms the one-shot `track_target`
  (`src/adapter/sync.rs:1589-1601`; the comment block `:1581-1588`
  cites #1711/#1638). The router maps `HabitHistory` →
  `UiEffect::HabitHistoryOpen` (`src/router.rs:2009`) and
  `TaskTrackEntries` → `UiEffect::TrackEntriesOpen` (`src/router.rs:2201`).
- The settled opener the redirect bypasses:
  `open_habit_history_from_subject`
  (`src/adapter/effects.rs:971-997`) runs
  `self.settle_sibling_popovers(window, None)` before the dialog mounts
  (`:989`, the comment names "B3b (the modality rule, #1254; Decision
  28, #1990)"). The law's Habit-history row
  (`docs/widget_interactions.org:675`) lists this opener (and the
  palette's `settle_palette_target` / `(Flow::Palette, ShowTask)` /
  `on_palette_row_activated` sites) as SETTLING openers. The rewrite at
  `sync.rs:1589-1601` happens BEFORE the router dispatch, so the
  HabitHistoryOpen arm — and its settle — never runs for the redirected
  chord; the `TrackEntriesOpen` arm runs instead.
- The landing arm has NO popover settle:
  `(_, UiEffect::TrackEntriesOpen)` (`src/adapter/interpret.rs:330-359`)
  resolves the target and calls `self.view_state.open_track_entries(task)`
  (`:356`) — a pure flow write (`src/view_state.rs:3674-3680`: the rule
  cursor clear + `Flow::TrackEntries` + `RefreshNow`; no popover touch).
  Contrast the focus-overlay opener two arms up
  (`src/adapter/interpret.rs:270-275`: "B3b (the modality rule, #1254):
  an armed independent popover closes before the overlay mounts" +
  `self.settle_sibling_popovers(window, None)` at `:274`).
- The other `TrackEntriesOpen` producers reach the same arm:
  `on_task_track_entries_clicked` sets `track_target` and routes
  `ActionId::TaskTrackEntries` (`src/adapter/seams/tracking.rs:70-74`);
  the kiosk arm refuses (`:284-286`) and the already-open arm is inert
  (`:287-290`) — neither mounts, neither needs the settle. One settle in
  the `:330` arm covers every producer, the redirect included.
- The funnel: `settle_sibling_popovers`
  (`src/adapter/sync.rs:1209-1269`) disarms the three popovers through
  their existing funnels (`keep: None` also runs the modal-takeover
  half — the switcher flyout and view-level dropdowns, `:1245-1260`),
  and its doc (`:1196-1208`) states the rule's letter ("one independent
  overlay at a time, CLOSES-THE-OTHER — never refuse… every remaining
  Global-bound opener (chunk B3b, the operator's no-exceptions ruling)").
  `disarm_timer_setter` (`:1189-1194`) is the setter's funnel (draft
  clear → flag drop → `refresh_forced` → `settle_popover_disarm_facts`;
  `clear_timer_setter` at `src/adapter/refresh.rs:1496`).
- The ambiguity the invariant guards:
  `on_track_entries_dismiss_requested` reads the SHARED class global
  first (`src/adapter/seams/tracking.rs:87-90` — the quick-list rung),
  which is unambiguous only while at most one `TimeField`-hosting unit
  is mounted (the issue's Impact paragraph).

### 2.3 The view-binding gap (Face B)

- The mount unit: `if (root.timer-setter-open): timer-unit := Rectangle`
  (`ui/app-window.slint:1502`) — no view conjunct. Every OTHER
  `TimeField`-hosting unit is view-gated:
  `editor-unit` `if (root.current-view == View.task-detail && (due-open
  || scheduled-open))` (`:1264-1265`), `track-unit`
  `if (root.current-view == View.task-detail && track-entries-open)`
  (`:1626-1627`), `track-modal-unit`
  `if (root.current-view != View.task-detail && track-entries-open)`
  (`:1782-1783`). The quota (`:1474`) and pause (`:1457`) hosts are
  gate-less too (same family hole — out of scope here, filed as
  backlog, §10).
- The setter is born on Today: its only openers are the Today view's
  TimersBlock buttons (`ui/views/today-view.slint:510` the callback,
  `:721` and `:888` the two layout arms' `setter-opened()` forwards).
  The open seam settles quota+pause before arming
  (`src/adapter/seams/timer.rs:205-214`,
  `settle_sibling_popovers(&window, Some(IndependentPopover::TimerSetter))`
  at `:212`).
- No view-change site disarms: the view flips
  (`focus_today`/`focus_board`/`show_task` —
  `src/view_state.rs:2135-2167`; `open_habit_editor` `:1747-1756`;
  `activate_focused` `:3186-3203`) touch no popover state; the flow
  tier's own view-flip settle is the "leaving" class
  (`src/adapter/interpret.rs:53-77`, `settle_flows_on_leaving` for
  NextView/PrevView/FocusBoard/FocusToday/BoardNext/BoardPrevious/
  BoardSelect/ShowTracked) — FLOWS only, popovers invisible to it — and
  TaskDetail entry (the activations above) is not even in that class.
- Every view flip still lands ONE pass:
  `replace_root` returns `[FlowOutcome::RefreshNow]`;
  `apply_outcomes` maps it to `refresh_forced`
  (`src/adapter/refresh.rs:183` "The view machine's re-derive verdict:
  forced — the derive inputs are adapter-side", `:201-203`).
- The pass already carries the belt precedent:
  `refresh_forced` (`src/adapter/refresh.rs:562-609`) runs the push-side
  kiosk belt (`:598-600`, "a habit-variant mount that slipped past the
  dispatch gates steps back on the same pass") and the pinned object
  menu's disarm (`:607-608`, "close on the same reconciliation pass…
  never a frame late") — the exact shape a view-binding belt for the
  setter would join.

### 2.4 The census/seam posture (no seam work)

- The setter is a census-covered fielded popover:
  `tests/inventory/fielded_popover_mask_census.rs:350-354` (row
  `key: "if (root.timer-setter-open)", fielded: true`), `arming_of`
  `:713-714` (`Arming::Flag("timer_setter")`). This chunk adds NO
  arming head, NO boolean, NO keymap row — the census, the keymap
  snapshots and `surfaces.rs`'s
  `scope_head_declares_the_masking_modals_and_nothing_else`
  (`src/surfaces.rs:1093`) are untouched.
- The stacking inventory has NO row for `timer-setter ×
  track-entries-modal-host` or `timer-setter × editor-overlay` (the
  setter's rows are `:555-719` — menu-host, undo-picker, quota, pause,
  palette, export, flow chords, habit-history). Face A's fix adds the
  first pair's row (ExclusiveByAdapter); Face B's ruled remedy adds the
  second's.

### 2.5 The #2154 fielded-popover type-rule relation (one paragraph)

The timer-setter IS a fielded popover (the label text field + the when
field; the census row `fielded: true`,
`tests/inventory/fielded_popover_mask_census.rs:350-354`), so the
operator's #2154 type rule ("every fielded popover takes the keyboard
over while it is open — no key reaches the surface underneath; only the
popover's own keys work", issue #2154 comment 2026-12-21T14:10:43Z,
GENERAL for the type) ALREADY covers the setter's keyboard tier — that
is exactly the `TimerSetter` mask #2188 landed, and it is why the issue's
"timer-setter arms no key mask" premise is stale. The type rule governs
KEYS WHILE OPEN; it says nothing about overlay STACKING (which openers
close an armed popover) or about view BINDING (which view an armed
popover may render over) — those are the M3b clause-4 law's territory
(`docs/widget_interactions.org:645-687`). This chunk is therefore only
the co-open/mount part: the key-mask half is done, and this plan does
not touch any keymap surface. The #2157/#2158 family's work (the
capture dialog's and date editors' masks) is unrelated and untouched.

### 2.6 The ruled posture and the contract citations

- Clause 4 (`docs/widget_interactions.org:645-658`): "Every surface that
  is NOT a nested child … runs ONE INDEPENDENT OVERLAY AT A TIME, and
  the rule is CLOSES-THE-OTHER everywhere — never refuse (B3; extended
  by the operator's B3b ruling Q28(a): NO exceptions). One funnel
  implements it: `Adapter::settle_sibling_popovers` … every independent
  opener runs it before arming itself, keeping only itself." The
  track-entries modal is one of "the other VM modals" (`:647-649`) — an
  independent surface — so Face A's opener is contract-bound to settle.
  Option (b) of the brief (refuse) is RULED OUT by the same clause
  ("never refuse").
- Path 2's (c): the contract's clause 4 governs overlay openers; a view
  flip is not an overlay opener, and no contract text (clause 1–4, the
  pair annex `:760-785`, the mount-order spine `:689-730`) names a view
  binding for the independent popovers. The nearest lettered rules are
  the mount-fact law's "the layer can never linger" comment
  (`ui/app-window.slint:1453-1454`, the pause host's gate letter) and
  the flow tier's own leaving-settle (`interpret.rs:53-77`) — neither
  decides the popover family's view-binding remedy. **It IS an operator
  ruling** (§11).

## 3. Decisions (binding)

1. **Face A: the TrackEntriesOpen arm settles before it opens.** In
   `src/adapter/interpret.rs`'s `(_, UiEffect::TrackEntriesOpen)` arm
   (`:330`), the `Some(task)` branch (`:353-357`) gains
   `self.settle_sibling_popovers(window, None);` immediately before
   `self.view_state.open_track_entries(task)`, with the clause-4 +
   Decision-28 comment (the FocusMode arm's `:270-275` spelling is the
   template). `keep: None` because the track-entries modal is a modal
   takeover (the `keep: None` half also closes the switcher flyout and
   view-level dropdown — `sync.rs:1245-1260`, the #1911 OpenMenu law
   the funnel's doc names). The refusal branches (`:284-290`) settle
   nothing (nothing mounts — `open_habit_history_from_subject`'s
   refusal-branch precedent, `effects.rs:987-988`). NO new seam, NO new
   effect, NO new `ActionId`, NO keymap surface, NO `.slint` byte.
2. **Face B is NOT decided here.** The contract does not name a view
   binding for the independent popovers (§2.6); the remedy is the
   operator's (§11 — three options, recommendation = the refresh-pass
   belt). Stage 2 implements Decision 1 and STOPS on Decision 2; the
   dispatcher takes §11 to the operator; stage 2 resumes and lands the
   ruled option (its diff shape is pre-written per option in §11 so the
   resume is mechanical). #1905 closes only when both faces have landed.
3. **The pin set rides the fix, not the ruled posture's letter alone.**
   The new journeys assert typed structure only: the window mount bit
   (`get_timer_setter_open()`), the task-model open bit
   (`get_task_model().track_entries_open`), the view identity
   (`get_current_view()`), and the drained command lane
   (`assert_commands(&[])`) — the m3b journeys' own assertion idiom
   (`:2096-2106`). No text assertions, no sleeps, `advance_time(0)`
   ticks only.
4. **No test is weakened.** Nothing on `main` pins the co-open (the
   pair table has no row for it, §2.4; no journey pins "the setter
   survives a view switch" — the view-flip legs pin the OPPOSITE, the
   mask's inertness). Every amendment in §4 is an addition; the
   keep-green set (§5) pins the unchanged faces.

## 4. Tasks — commits in order, the whole allowed diff, the proof protocol

Stage 2 lands Face A as ONE commit:
`fix(ui): the track-entries opener settles the armed timer-setter (#1905)`
(the commit body carries §4's RED/GREEN evidence verbatim + the bite RED
+ the gate summaries). Allowed files — NOTHING else:
`src/adapter/interpret.rs`,
`tests/journeys/m3b_overlay_stacking_journeys.rs`,
`tests/inventory/overlay_host_stacking_inventory.rs`,
`docs/widget_interactions.org`,
`.artifacts/plans/2026-12-04-m3b-overlay-stacking-contract-ux-plan.md`
(the UX-plan rows §7 names). The Face-B remedy (after the ruling) adds
its option's files per §11 and rides a second `fix(ui): …` commit or is
folded into the same one — the dispatcher's sequencing call, stated in
the stage-2 prompt.

**RED first** (on the un-edited tree, uncommitted, gated targeted run —
the RED is the ruled posture failing, not a weakening):

- R1 `us4_s6_track_entries_open_over_the_armed_setter_settles_it`
  (`tests/journeys/m3b_overlay_stacking_journeys.rs`, beside the
  setter-family legs — placed after
  `us4_s3_habit_history_takeover_closes_armed_popovers` ends at `:2285`,
  never at the file's end). Journey: seed the fixture's overdue task;
  `harness.handle.dispatch_action(ActionId::NavFirstItem)` seats the
  Today walk cursor on the task row (the `batch2b` `us1_s1` harness
  shape, `tests/journeys/batch2b_keymap_history_polish_journeys.rs:73-79`
  — the walk seats BEFORE the arming: the setter's FocusScope consumes
  walk arrows while armed, `m3b` `:4424-4429`); `open_setter(harness)`
  (`tests/journeys/journeys_support.rs:512-519`, the header-button
  click); then `harness.handle.dispatch_action(ActionId::HabitHistory)`
  — the direct route the mask never sees; the rewrite
  (`sync.rs:1589-1601`) flips it to `TaskTrackEntries` and the
  `TrackEntriesOpen` arm mounts `track-modal-unit` over Today.
  RED today: `get_task_model().track_entries_open == true` AND
  `get_timer_setter_open() == true` — both units mounted, the co-open
  (the `TimeFieldFacts` invariant broken). GREEN after Decision 1: the
  setter disarmed (`get_timer_setter_open() == false`), the modal
  mounted (`track_entries_open == true`), the view still Today
  (`get_current_view() == View::Today`) — exactly one overlay. Also
  assert `harness.assert_commands(&[])` after the setter disarm settles
  (the projection dispatches zero engine commands — the history dialog's
  own precedent, `m3b` `:2238`).

Then GREEN (the §3.1 arm), the inventory row, the law-doc row, the
UX-plan rows:

- F1 `overlay_host_stacking_inventory.rs`: add the pair row
  `("timer-setter", "track-entries-modal-host", "ExclusiveByAdapter", …)`
  after the `timer-setter × habit-history` row (`:697-708`), with the
  basis naming Decision 1 (the landing-arm settle; the chord face is the
  #2111 mask; the redirect is the route that made the settle
  load-bearing). The table-vocabulary test
  (`the_stacked_pair_truth_table_carries_the_swept_relations`, `:782+`)
  stays green (ExclusiveByAdapter is in the vocabulary, `:745-754`).
- F2 `docs/widget_interactions.org`: the clause-4 opener table's
  Habit-history row (`:675`) gains the redirect half-sentence ("the
  Today task-row redirect lands in the TrackEntriesOpen arm, which
  carries the settle — Decision 28's guarantee follows the flip"), and
  the pointer-grammar note's tail (`:677-687`) gains one sentence naming
  the direct-route face as the settle's remaining load-bearing route
  (the mask owns the chord face). Also refresh the stale "mask-less
  setter/pause" wording in `settle_sibling_popovers`' doc comment
  (`sync.rs:1204-1208`) to "the masks own the chord face; the settle is
  the direct-route face" — a comment-precision edit riding the same
  commit.
- F3 the UX-plan rows (§7's amendment spec — S6 + W-5d).

Then the bite proof (single throwaway revert, restored byte-exact after
— `git status --short` clean between; quote the RED):

- B1 revert the §3.1 settle line in the `TrackEntriesOpen` arm → R1 RED
  again (the co-open reproduces). Nothing else moves (the arm's other
  callers are unchanged); restore byte-exact.

**Face B's proof protocol (post-ruling, written now so the resume is
mechanical):** the RED journey
`us4_s7_view_change_disarms_the_today_bound_setter` — seed; dispatch
`NavFirstItem`; `open_setter`; `dispatch_action(ActionId::TaskEdit)`
(`src/router.rs:2334` maps TaskEdit → `UiEffect::Activate`;
`activate_focused` `view_state.rs:3186-3203` swaps the root to
TaskDetail). RED today: `get_current_view() == View::TaskDetail` AND
`get_timer_setter_open() == true` (the setter over TaskDetail — the
issue's path-2 witness). GREEN per the ruled option (§11's per-option
GREEN spelling). Bites per option are named in §11. The ruled option's
inventory row + law-doc sentence + UX-plan S7/W-5e rows join the same
commit.

## 5. Named tests (exact)

New (RED first, §4):
- `journey_suites` → `tests/journeys/m3b_overlay_stacking_journeys.rs`
  (wired at `tests/journey_suites.rs:98-99`):
  `us4_s6_track_entries_open_over_the_armed_setter_settles_it`.
- Post-ruling: `us4_s7_view_change_disarms_the_today_bound_setter`
  (same file).

Amended (Face A): `overlay_host_stacking_inventory.rs`'s PAIR_TABLE
(+1 row, F1) — the structural scan test stays green.

Keep-green (named so stage 3 verifies them as no-regression claims):
- `batch2b_keymap_history_polish_journeys.rs::us1_s1_today_task_history_opens`
  (`:89`) — the redirect's chord face with NOTHING armed: the settle
  no-ops, the journey stays byte-green. This is the proof the settle is
  additive.
- `m3b_overlay_stacking_journeys.rs::us4_s3_habit_history_takeover_closes_armed_popovers`
  (`:2207`) — the chord face over the armed setter stays INERT (the
  settle is an arm-side change; the key path is untouched).
- `m3b_overlay_stacking_journeys.rs::us4_s1_exclusive_pair_opener_pinned`
  (`:849`) and `us4_s2_chord_takeover_closes_armed_vm_modal` (`:2080`)
  — the modality family unchanged.
- `m3b_overlay_stacking_journeys.rs::us4_s2_bare_return_over_the_armed_setter_never_opens_the_beneath_editor`
  (`:1385`) and `us4_s2_bare_space_over_the_armed_setter_never_logs_the_beneath_habit`
  (`:1428`) — the mask's beneath-verb pins unchanged.
- The census (`fielded_popover_mask_census.rs`) and the keymap snapshots
  — untouched (no keymap surface in the diff, §6).

Every behavioural claim in the PR names one of the above.

## 6. Goldens and keymap snapshots

- Golden PNGs / atlas sidecars: **none change — measured, not assumed**:
  the allowed Face-A diff contains NO `.slint` file (no accessible
  element added, removed or renamed — the atlas-sidecar law has no
  trigger), and the corpus carries ZERO timer/setter captures
  (`ls crates/taskboard-ui-slint/tests/goldens/ | wc -l` = 182; the
  `timer|setter` filter matches 0 — measured 2026-12-22 on this tree),
  so a Face-B mount-gate remedy (option 2) would also move no golden
  byte. Stage 2 runs the WHOLE UI-crate suite (§7), which would catch
  any drift; if any golden file shows up in `git status` anyway, STOP
  and report — that would falsify this premise.
- Keymap snapshots
  (`tests/inventory/snapshots/structural__keymap_snapshots__resolved_preset_keymaps.snap`,
  `…registry.snap`) and the projected-hints test: UNCHANGED — no
  `ContextId`, no `masks()` entry, no keymap row, no `KeymapShell`
  field in the diff.
- Merge class proof (the brief's ON-GREEN letter): the diff adds no key
  route and removes none — the settle changes which SURFACES are armed
  when the track modal opens (a presentation-flag change), never which
  strokes resolve. The named proof: the snapshots byte-identical + the
  chord-face keep-green set green + no keymap file in the diff. The
  Face-B ruling can re-class the PR only via §11 option 2 (the mirror
  conjunction is a key-route-adjacent change — HELD for keyboard review
  then); options 1 and 3 stay ON GREEN under the same proof.

## 7. Gates

- Every cargo invocation through `scripts/memory-gate.sh <command…>`;
  the full suite ONLY as `scripts/run-quality-gates.sh cargo nextest
  run --workspace` (the argument form — never bare); never the coverage
  trio locally (CI's Code Coverage job is the oracle); never
  `cargo mutants` in stage 2/3 (AGENTS §10, the 2026-12-16 ruling — §9
  is a hand-off note); never `--no-verify`; never push in stage 2.
- Targeted RED/GREEN runs (the wiring:
  `tests/journey_suites.rs:98-99` wires the m3b journeys into
  `journey_suites`; the stacking inventory is a `structural` binary
  member):
  `scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint
  --test journey_suites -E 'test(us4_s6_track_entries_open_over_the_armed_setter_settles_it)'`
  for the RED/GREEN leg;
  `scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint
  --test structural -E 'test(the_stacked_pair_truth_table_carries_the_swept_relations)'`
  for the F1 row.
- Handoff block: `scripts/memory-gate.sh --preflight cargo fmt --all --
  --check`; `cargo clippy` runs inside the pre-commit hook (gated);
  `scripts/run-quality-gates.sh cargo nextest run -p taskboard-ui-slint
  --no-fail-fast` (the WHOLE UI-crate suite — the atlas-sidecar law's
  never-a-subset rule; this chunk claims no sidecar delta, and the
  whole-suite run is what proves it) +
  `scripts/run-quality-gates.sh cargo nextest run --workspace`;
  `cargo test --doc --workspace` (gated);
  `scripts/memory-gate.sh --preflight cargo deny check`; the
  duplication stand-in
  `python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10`
  (pass = exit 0 and no `counted:` line above 0 new lines — the diff is
  one settle call + one table row + doc sentences, so the risk is nil,
  but the scan runs anyway; quote the lines).
- **UX journey law statement**: the chunk changes user-visible stacking
  behaviour (an overlay closes where it previously stayed — Face A's
  armed-setter close; Face B's ruled view-change close). The governing
  accepted journey plan is
  `.artifacts/plans/2026-12-04-m3b-overlay-stacking-contract-ux-plan.md`
  (US-4 is the modality rule's user face, `:319-356` + the step table
  `:406-411`). The amendment rides the chunk's commit and adds, in the
  exact house cells:
  - step row `US-4/S6` in §4's US-4 table (after the US-4/S2 row,
    `:411`): "Timer-setter popover armed, the track-entries opener (the
    Today task-row `Ctrl+Shift+i` redirect's direct face or the
    detail's entries affordance) | fire it | the `TaskTrackEntries` /
    `TrackEntriesOpen` route (existing) | the landing arm settles the
    armed popover first (clause 4, Decision 1 — #1905): the setter
    closes through its existing funnel, then the modal mounts — one
    independent overlay; the chord face stays the #2111 mask (inert)"
    | Escape dismisses whichever surface holds".
  - wiring row `W-5d` in §6 (after W-5c, `:456`): `(adapter-side —
    src/adapter/interpret.rs) | — no widget | — no new callback (the
    rule extends the EXISTING `TrackEntriesOpen` arm) | the arm runs
    `settle_sibling_popovers` before `open_track_entries` —
    closes-the-other (#1905) | — (no ActionId change) | — no command |
    n/a (flag invariants, not rows) | US-4/S6 |
    …/m3b_overlay_stacking_journeys.rs::us4_s6_track_entries_open_over_the_armed_setter_settles_it`.
  - step row `US-4/S7` + wiring row `W-5e` for the Face-B remedy, added
    with the ruled option's commit (the S7 row's Dispatches/System
    response cells name the ruled option verbatim from §11).
  - Step-numbering note (recorded so the gate stays unambiguous): the
    S3/S4/S5 step tokens are burned by the sweep's scenario-named tests
    the US-4/S2 row's cell already lists (`us4_s3_habit_history…`,
    `us4_s4_escape_clears_the_selection_without_dispatch`,
    `us4_s5_row_menu_chord…`) — the new steps skip to S6/S7 so each
    step token matches exactly one row.
  - Gate baseline recorded on THIS tree (planner run 2026-12-22 17:53
    CET, the plan UNAMENDED):
    `bash scripts/ux-coverage.sh .artifacts/plans/2026-12-04-m3b-overlay-stacking-contract-ux-plan.md --gate --root .`
    → `checks: 40, FOUND: 35, MISSING: 0, AMBIGUOUS: 0, BOUND: 5,
    INVENTORY-MISS: 0, WAIVED: 0, UNNOMINATED: 0` (exit 0). **Stage 2
    re-runs the gate after amending the plan**: the steady state is the
    same count line with `checks: 44, FOUND: 39` (the four new
    S6/W-5d/S7/W-5e evidence cells FOUND) — S7/W-5e only after the
    Face-B remedy lands; between Face A and the ruling the expected
    intermediate is `checks: 42, FOUND: 37, MISSING: 2` (the S7/W-5e
    cells MISSING — the honest pre-remedy state, exit 1). This plan
    itself is NOT a ux-coverage input (the gate exits 2 on dispatch
    plans).

## 8. Sibling overlap and cut order

- The sibling lanes in flight touch none of this chunk's allowed files
  (§4): #2210 is script work, #2215 a cold UI-test build, PR
  #2224/#2229/#2231 are landing chains (their rebases run gated clippy
  only). The queued #2228 touches `ui/widgets/text-button.slint` and
  probe files only (per the #2157 plan §8). No rebase-first gate
  applies (no stacked sibling in front of this branch); stage 2 still
  fetches `origin/main` first and rebases if it moved.
- The two sibling plans of this dispatch family are read-only
  references: `.artifacts/plans/2026-12-22-capture-dialog-key-mask-plan.md`
  (#2157, in the capture-dialog worktree) and
  `.artifacts/plans/2026-12-21-popover-walk-batch-plan.md` (#2065 batch)
  — neither edits this chunk's files.
- If a sibling PR lands mid-chunk and touches an allowed file, STOP,
  rebase onto fetched `origin/main`, re-verify the §2 coordinates, and
  report the drift to the dispatcher before continuing.

## 9. Mutation hand-off note (accept-list inventory)

Per the 2026-12-16 operator ruling, stage 2 and stage 3 never run
`cargo mutants`. Hand-off note for a future dedicated mutation chunk:
the new surface is ONE guarded call (the `settle_sibling_popovers`
invocation in the TrackEntriesOpen arm — a survivor would be caught by
the R1 journey) plus data rows (the PAIR_TABLE row is table data pinned
by the vocabulary scan). Natural accept-list candidates: none new — the
settle call is a single unguarded statement whose only mutant (removal)
is exactly the bite B1. `cargo mutants --list` (a listing, not a run)
stays allowed for coordinates.

## 10. Explicit non-goals and filed findings

- The habit-quota and habit-pause view-binding hole (same shape as
  Face B: gate-less mounts `app-window.slint:1457/:1474`, no
  disarm-on-view-change, the pause on-anchor anchored to Today's habits
  section) — OUT OF SCOPE here (the issue names the setter; the
  smallest diff closes the setter). FILED as a backlog issue at
  planning time (the number is in the stage-1 report; the body links
  this plan's commit, marked "branch copy; the dispatcher repoints it
  at main after the merge"), proposing `needs-design` — the remedy
  should follow §11's ruled option for the family.
- The quota/pause/setter SYMMETRY inside settle_sibling_popovers is
  already complete for the OVERLAY openers (clause 4's funnel); no
  cross-close arm is added here.
- No `.slint` change; no new `ActionId`/`ContextId`/seam/command; no
  keymap surface; no kiosk-face change (the kiosk refusal
  `interpret.rs:284-286` is untouched — kiosk cannot arm the setter's
  co-open: its openers are desktop-only).
- The beneath-verb direct-route face (e.g. `dispatch_action(TaskComplete)`
  over an armed setter) is NOT this chunk's — the masks own the key
  path and the direct route is the automation funnel; no contract row
  names it. Not filed: it is the automation seam's documented nature
  (`lib.rs:799-803`), not a defect surface.

## 11. Needs a ruling

**Face B — the timer-setter's view binding (the issue's path 2
remedy).** The contract (clause 4 + the pair annex) does not name a
view binding for the independent popovers (§2.6); the remedy is the
operator's. The options, with the diff shape and the per-option GREEN
and bite spelled so stage 2's resume is mechanical:

1. **The refresh-pass view-binding belt (RECOMMENDED).** In
   `refresh_forced` (`src/adapter/refresh.rs:562`), beside the kiosk
   belt and menu-disarm twins (`:598-608`):
   `if window.get_timer_setter_open() && self.view_state.view() !=
   ViewId::Today { <the disarm tail> }` — the disarm tail is
   `clear_timer_setter(window)` + `window.set_timer_setter_open(false)`
   + `settle_popover_disarm_facts(window)` (the `disarm_timer_setter`
   body MINUS the nested `refresh_forced` — the pass itself continues;
   the menu-disarm twin's no-re-entrant-refresh shape). GREEN: the R2
   journey's setter bit drops on the TaskDetail entry. Bite: revert the
   belt block → R2 RED again. Files: `src/adapter/refresh.rs` + the R2
   journey + F1-style inventory row (`timer-setter × editor-overlay`,
   ExclusiveByAdapter, "the view-binding belt disarms the Today-born
   setter on any root swap") + the law-doc sentence + the UX-plan
   S7/W-5e rows. No key route changes (ON GREEN holds). Catches EVERY
   route (dispatch_action, future seams) at one site — the structural
   -invariant shape B3 itself used.
2. **The mount-unit view gate + the mirror conjunction.**
   `ui/app-window.slint:1502`'s gate gains
   `root.current-view == View.today &&` AND the shell mirror
   (`sync_view_context`'s setter pull) binds the conjunction
   (`shell.timer_setter = window.get_timer_setter_open() && view ==
   Today`). GREEN: the panel unmounts and the mask drops on the view
   change. Bite: revert the gate conjunct → the R2 journey's render
   half RED. Drawbacks: the FLAG survives (a return to Today
   re-reveals a stale-anchored panel — the header button may have
   moved or the section collapsed); a `.slint` byte changes (the
   census row's key string `fielded_popover_mask_census.rs:352` must
   flip to the new gate text — mechanical, but it is surface churn);
   the mirror conjunction is a KEY-ROUTE-adjacent change (the mask's
   arming truth now reads a compound) — **merge class HELD for
   keyboard review** under the AGENT-RULES letter.
3. **The leaving-class popover settle.** `interpret.rs:53-77`'s leaving
   block gains `self.settle_sibling_popovers(window, None);` beside
   `settle_flows_on_leaving`. GREEN on the Nav-class flips. INCOMPLETE
   ALONE: the TaskDetail-entry activations (`activate_focused`,
   `open_habit_editor`) are not in the leaving class (§2.3) — the
   issue's named face stays open. Only acceptable as a complement to
   option 1 (and then redundant), never alone.

Recommendation: **option 1** — one site, every route, the house's own
belt precedent (`refresh.rs:598-608`), no surface churn, no key-route
delta, and it generalizes to the quota/pause family (the filed backlog
issue) under the #2154 ruling's "consistent behaviour for all UI
elements of a specific type" letter if the operator so rules.

Stage 2 and stage 3 report this section and STOP on it (AGENT-RULES
"Design questions are not yours"); #1905's close line waits for the
ruled option to land.

## 12. Stage prompts (paste-ready)

### 12.1 Stage 2 — implementation

```text
You are the stage-2 IMPLEMENTER for #1905 in worktree
/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-timer-setter-co-open-2026-12-22
(branch fix/timer-setter-co-open-2026-12-22). Read, in order:
/var/tmp/tbdisp-verify/AGENT-RULES.md,
.artifacts/templates/stage-digests/implementer.md, the plan
.artifacts/plans/2026-12-22-timer-setter-co-open-plan.md
(every section normative), AGENTS.md.

0. THE CWD LAW: the shell's cwd RESETS between commands. EVERY command
   starts `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-timer-setter-co-open-2026-12-22 && …`
   — no exceptions. Read files by absolute path under the worktree.
   This chunk does NOT run scripts/worktree-doctor.sh and does NOT
   recreate the worktree (the dispatcher owns it); if the worktree is
   missing or anomalous, STOP and report.

1. FIRST `git fetch origin --prune`; rebase onto fetched origin/main if
   it moved (no stacked sibling is expected). Re-verify every plan
   file:line before editing — the SHAPES cited are the contract, not
   the numbers.

2. DISCIPLINE (binding — docs/agent_dispatch.org §2 is the law): every
   cargo invocation routes through scripts/memory-gate.sh <command…>;
   the full suite ONLY as scripts/run-quality-gates.sh cargo nextest
   run --workspace (the argument form — never bare); never the
   coverage trio locally (CI's Code Coverage job is the oracle); never
   cargo mutants (AGENTS §10, the 2026-12-16 ruling — §9 is a
   hand-off note, never a deliverable); never --no-verify; never push;
   never touch main; never edit scripts/mutation-accepted.txt; never
   set CARGO_TARGET_DIR by hand and never cargo clean (the gates
   export the scheme-D branch dir). Commands expected over ~5 minutes
   run backgrounded with short interleaved polls, and all landed work
   commits BEFORE any wait. Snapshot (save a copy of) any file before
   a throwaway edit and restore it byte-identically after.

3. SCOPE GATE (binding): this chunk has a NEEDS-A-RULING point (plan
   §11, Face B). Implement Decision 1 (plan §3.1, §4's Face-A diff:
   the R1 journey RED, the §3.1 settle arm GREEN, the bite B1, F1-F3)
   and then STOP on Decision 2: do NOT implement any §11 option until
   the dispatcher's message carries the operator's ruling. Report the
   stop explicitly. When the ruling arrives (a resume message naming
   the ruled option), land it per §11's pre-written diff shape (the R2
   journey RED, the option's GREEN, the option's bite, its inventory/
   law-doc/UX-plan rows), then run §7's handoff block in full.

4. TDD — implement exactly the plan §4, in its order: the R1 journey
   (tests/journeys/m3b_overlay_stacking_journeys.rs, after the
   us4_s3 test's end) FIRST, RED on the un-edited tree with a targeted
   uncommitted gated run:
   scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint
   --test journey_suites -E 'test(us4_s6_track_entries_open_over_the_armed_setter_settles_it)'
   (quote the RED: both units mounted). Then the §3.1 settle arm
   (src/adapter/interpret.rs, the TrackEntriesOpen arm, the
   FocusMode-arm spelling), then GREEN on the same filter, then the
   bite B1 (single throwaway revert of the settle line, RED quoted,
   restored byte-exact, git status clean between), then F1 (the
   stacking-inventory row) and F2 (the law-doc rows + the
   sync.rs:1204-1208 doc-comment precision), then F3 (the UX-plan S6 +
   W-5d rows verbatim from plan §7) and the UX-gate re-run (plan §7's
   counts).

5. GATES (§7, all of it): the whole UI-crate suite
   scripts/run-quality-gates.sh cargo nextest run -p taskboard-ui-slint
   --no-fail-fast; then scripts/run-quality-gates.sh cargo nextest run
   --workspace; cargo test --doc --workspace (gated); the --preflight
   fmt and deny checks; the dupscan
   python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10
   (pass = exit 0, no counted: line above 0 — quote the lines); the UX
   gate re-run bash scripts/ux-coverage.sh
   .artifacts/plans/2026-12-04-m3b-overlay-stacking-contract-ux-plan.md
   --gate --root . with the §7 expected steady-state counts (the
   post-Face-A intermediate: checks: 42, FOUND: 37, MISSING: 2).

6. Commit hygiene: the Face-A work is ONE commit
   `fix(ui): the track-entries opener settles the armed timer-setter
   (#1905)` — the commit body carries the plan §4 protocol verbatim
   (the RED line, the GREEN summary, the bite RED, the gate summaries).
   Commit hygiene for rebase merges: the commit must stand alone
   (build + hooks green). The ruled Face-B remedy is its own commit
   `fix(ui): the timer-setter yields its Today binding on view changes
   (#1905)` (or the exact subject the ruling message names). Never a
   duplicate-subject fixup.

7. Report to the dispatcher: the commit sha(s) + subject(s); the
   RED/GREEN evidence; the bite RED; the gate outputs (suite counts,
   dupscan lines, UX counts); the explicit STOP on Decision 2 if the
   ruling has not arrived; every deviation from the plan with its
   reason; anything needing a ruling; issues filed or commented.
```

### 12.2 Stage 3 — review

```text
You are the stage-3 REVIEWER for #1905 in worktree
/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-timer-setter-co-open-2026-12-22
(branch fix/timer-setter-co-open-2026-12-22). Read, in order:
/var/tmp/tbdisp-verify/AGENT-RULES.md,
.artifacts/templates/stage-digests/reviewer.md, the plan
.artifacts/plans/2026-12-22-timer-setter-co-open-plan.md
(every section normative), AGENTS.md.

0. THE CWD LAW: every command starts `cd
   /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-timer-setter-co-open-2026-12-22 && …`.
   No worktree-doctor, no worktree recreation.

1. DISCIPLINE: identical to stage 2's §2 (memory gate on every cargo
   call; the full suite only through run-quality-gates.sh; no coverage
   trio; no mutants; no --no-verify; no push beyond what PR-open
   requires below; never touch main).

2. PREREQUISITE (binding): the dispatcher's message must carry the
   operator's §11 ruling (Face B). If it does not, STOP and report —
   the PR cannot close #1905 with Face B unlanded, and stage 2's stop
   was the correct posture.

3. Verify the landed state against the plan §4: the diff touches ONLY
   the allowed files (§4, plus the ruled option's files per §11); the
   RED/GREEN/bite evidence is in the commit body(ies); the named tests
   of §5 exist and pass (re-run the us4_s6 leg — and us4_s7 after the
   ruled remedy — through the memory gate); the keep-green set of §5
   is green (the chord faces unchanged); no golden file and no keymap
   snapshot moved (§6); the pair table carries the F1 row (and the
   ruled option's row); the UX-gate counts match §7's expected steady
   state (post-ruling: checks: 44, FOUND: 39, exit 0); the dupscan
   passes (quote the lines).

4. Open the PR: title `fix(ui): the timer-setter yields to the
   one-overlay rule (#1905)`; body ends `Closes #1905` (the chunk's
   own issue ONLY — name #2154/#2157/#2158 and the filed
   quota/pause-view-binding backlog issue related, untouched by this
   PR, with no close keyword). If the ruled option was 2, the body
   carries the HELD-for-keyboard-review note and every key claim
   names its test (§5). PR-open is this stage's LAST action: CI
   watch, teardown and at-merge closures are the dispatcher's
   (docs/agent_dispatch.org). Do NOT remove the worktree; do NOT run
   the coverage trio; do NOT run cargo mutants.

5. Report to the dispatcher: the PR number + URL; the verification
   results (each §3 item, pass/fail); any plan deviation found; any
   issue filed or commented.
```

### 12.3 PR title, merge class, closes line

- Title: `fix(ui): the timer-setter yields to the one-overlay rule (#1905)`
- Merge class: **ON GREEN** — the diff is a settle + a view-binding
  state change with NO key-route change; the proof is §6 (no keymap
  surface in the diff, both keymap snapshots byte-identical, the
  chord-face keep-green set green). Exception: if the operator rules
  §11 option 2, the mirror conjunction makes it **HELD** for the
  operator's keyboard review (every key claim backed by a named test,
  §5). No golden changes under any option, so no render hold applies.
- Closes line: `Closes #1905`. Related, untouched by this PR: #2154
  (the fielded-popover type rule — the key tier it rules is already
  landed), #2157/#2158 (the capture/date-editor masks), and the
  filed quota/pause view-binding backlog issue (number in the stage-1
  report) — named WITHOUT any close keyword.

## 13. Completion bookkeeping

- The chunk closes #1905 (both faces landed: Decision 1 + the ruled
  Face-B option). The dispatcher owns the at-merge close.
- The UX-plan amendment (S6/W-5d, S7/W-5e) is recorded in the plan
  itself (§7) — no separate bookkeeping artefact.
- The law doc's clause-4 table gains the redirect half-sentence and the
  sync.rs doc-comment precision (F2) — the B4-style law text stays the
  one home of the rule.
- **Deliberately not dispatched here**: the quota/pause view-binding
  hole (the filed backlog issue — it waits on the same §11 ruling
  generalizing); the beneath-verb direct-route face (§10 — not a
  defect surface); the #2157/#2158 mask work (their own lanes).
- What opens next: nothing — the chunk is self-contained; the ruled
  option's family generalization is the backlog issue's own future
  chunk.
