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

> **2026-12-22, post-ruling:** decisions 16 (#1905) and 17 (#2234) are
> RULED — option 1 for both. §14 below is the NORMATIVE addendum that
> extends the chunk to all three Today-bound popovers; where §1–§13 and
> §14 disagree, §14 wins and the older text stays as the dated record.
> The rebased tip re-measured every coordinate §14 cites (branch head
> `75b3a2d09`, code = fetched `origin/main` `5c944fcea`).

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
*(Superseded 2026-12-22: decision 16 ruled Face B option 1 and decision
17 extended the remedy to the quota and pause popovers — no stop
remains; §14 is normative.)*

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
   *(Superseded 2026-12-22 by Decision 5, §14.4: the operator ruled
   §11 option 1 and extended it to all three popovers — no stop
   remains.)*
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

> **RULED 2026-12-22 — no question remains open.** Decision 16
> (#1905, operator comment 2026-12-22T18:08:29Z) picked **option 1**;
> decision 17 (#2234, comment 2026-12-22T18:08:30Z) applied the same
> remedy to the habit-quota and habit-pause popovers in the same PR.
> The ruled option's diff shape, extended to the family, is §14.4
> (normative). The text below stays as the dated record of the three
> options and their pre-written shapes.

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

> **SUPERSEDED 2026-12-22 (the rulings landed):** §14.9 and §14.10 are
> the paste-ready stage prompts for the EXTENDED chunk (all three
> popovers, both issues, no stop). The prompts below stay as the dated
> record of the pre-ruling protocol — including §12.1's step 3
> (stop-on-Decision-2), which is retired.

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

> **Extended 2026-12-22:** §14.12 is the post-ruling bookkeeping (the
> PR closes BOTH issues). The text below stays as the dated record;
> its "deliberately not dispatched" bullet naming the quota/pause hole
> is retired by §14.8 (the hole IS this chunk now).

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

## 14. Addendum — decisions 16 and 17 ruled (2026-12-22)

**Status: NORMATIVE.** This section extends the chunk after the
operator's two 2026-12-22 rulings. Where it contradicts §1–§13, THIS
section wins; the older sections stay as the dated record. Everything
below was re-measured on the REBASED tip (branch head `75b3a2d09` =
fetched `origin/main` `5c944fcea` + this plan's commits; the rebase
shifted several §2 coordinates — noted inline in §14.3). Stage 2
re-verifies every coordinate before editing; the SHAPES are the
contract, not the numbers.

### 14.1 The rulings (record)

- **Decision 16** (#1905, operator comment 2026-12-22T18:08:29Z,
  option 1): "Close the timer-setter whenever the app leaves the Today
  view — on every route (menu, keyboard, opening a task). One check in
  the place every view change already passes, next to the two existing
  checks of this kind. No visual change, no keyboard change; coming
  back to Today shows it closed." Both halves of the issue in ONE PR,
  merged on green.
- **Decision 17** (#2234, operator comment 2026-12-22T18:08:30Z,
  option 1): "The same remedy you pick for #1905, applied to all three
  popovers in one go — under your #2154 rule that all UI elements of
  one type behave consistently." The habit-quota and habit-pause
  popovers get the same close-on-leave behaviour in the SAME PR, and
  that PR closes both issues. (#2234's finding: both are opened from
  the Today view and stay on screen when you leave it; the habit-pause
  editor can even sit over the wrong view, because it is anchored to a
  Today section that is no longer shown.)

Consequences: §11 has **no open question**. The chunk's single PR
closes #1905 AND #2234 (§14.11). "All three popovers" is exactly the
`IndependentPopover` enum's membership (`src/adapter/mod.rs:91-96`:
`TimerSetter`, `HabitQuota`, `HabitPause`) — the ruled trio and the
modality rule's family are the same set; the measured boundaries are
§14.8.

### 14.2 What changed, at a glance

| Section | Change | Why |
|---|---|---|
| §1 Scope | Face B is no longer undecided; the chunk is ONE decided whole (Face A + the three-leg view-binding belt), both issues | decisions 16 + 17 |
| §2 Premises | §14.3 adds the quota/pause family inventory and the view-change seam, re-measured on the rebased tip | brief item 2 |
| §3 Decisions | Decision 2 is superseded by Decision 5 (§14.4) | the ruling |
| §4 Tasks | §14.4/§14.5 are the whole allowed diff and the RED-first journeys (four legs) | brief item 3 |
| §5 Tests | +`us4_s8`, +`us4_s9`; keep-green extended to the quota/pause own-face legs | brief item 3 |
| §6 Goldens | re-verified ZERO: no committed golden stages any of the three popovers (§14.6) | brief item 4 |
| §7 Gates | the UX amendment grows to S6–S9 + W-5d–W-5g; steady state `checks: 48, FOUND: 43` (§14.7) | brief item 5 |
| §8 Sibling overlap | rewritten for the live lanes (§14.8) | brief item 7 |
| §9 | the belt's mutants are the named bites B2/B3/B4 | — |
| §10 Non-goals | the quota/pause hole moves IN; the series-pause boundary measured closed (§14.8) | decision 17 |
| §11 | RULED — banner added; no open question | the ruling |
| §12 | §14.9/§14.10 are the paste-ready prompts | brief item 6 |
| §13 | §14.12 extends the bookkeeping | brief item 6 |

### 14.3 The re-measured premises — the quota and pause family (§2 extension)

§2's setter facts re-verified unchanged, with these rebase shifts
recorded: the leaving-class block is `src/adapter/interpret.rs:53-66`
(settle call `:71-72`; §2.3 said `:53-77`, same shape);
`activate_focused` is `src/view_state.rs:3184-3196` (§2.3 said
`:3186-3203`); `us4_s3` is `tests/journeys/m3b_overlay_stacking_journeys.rs:2207-2286`
(§2.1 said legs `:2224-2244`, end `:2285`); the menu-disarm twin is
`src/adapter/refresh.rs:607-609` (§2.3 said `:607-608`).

**The family is the enum.** `IndependentPopover`
(`src/adapter/mod.rs:91-96`) has exactly the three members — the
modality funnel's family, §2.2's settle trio, and decision 17's "all
three popovers" are one set.

**Habit-quota popover**

- Window flag `habits-quota-open` (`ui/app-window.slint:3261`); mount
  `:1474` `if (root.habits-quota-open): AnchoredOverlayHost` — NO view
  conjunct (the gate-less mount #2234 names); dismissal
  `dismissed => root.habits-quota-dismissed()` (`:1486`).
- Openers, both Today-only, converging on ONE arming site: the
  row-phrase click seam `on_habits_quota_edit_asked`
  (`src/adapter/seams/habit.rs:367`; the affordance exists only in
  `ui/views/today-view.slint` — callback `:583`, layout forwards
  `:812` and `:922`), which routes `ActionId::HabitQuotaEdit` (click ≡
  key); and the direct effect arm `(Flow::None, UiEffect::HabitQuotaEdit)`
  (`src/adapter/interpret.rs:841`; the kiosk refusal `:840`) — the
  settle `settle_sibling_popovers(window, Some(HabitQuota))` at `:864`,
  the arm `set_habits_quota_open(true)` at `:866-867` ("the one arming
  site both invocation paths converge on", the arm's own comment).
- Closers: the funnel `disarm_habit_quota` (`src/adapter/sync.rs:1291-1296`:
  window flag drop + one-shot draft clear + `shell.habit_quota = false`
  + `settle_popover_disarm_facts`; NO `refresh_forced` — the funnel's
  doc `:1288-1290` names the contrast), reached from the settle
  funnel's quota rung (`sync.rs:1219-1222`) and the dismissal seam
  (`habit.rs:444`); the commit close in the commit seam `on_habits_quota_committed`
  (`habit.rs:391`: flag drop `:439`, route + settle `:441-443`).
- Keyboard mirror: the `shell.habit_quota` self-healing pull
  (`sync.rs:2435`, #1744).
- Kiosk: structurally inert (the arm's kiosk refusal
  `interpret.rs:840`; the disabled affordance posture,
  `app-window.slint:1442-1444`).

**Habit-pause editor**

- Adapter arming flag `habit_pause_open`; window mount flag
  `habits-pause-open` (`app-window.slint:480`), pushed EVERY pass
  inside `refresh_forced` at `src/adapter/refresh.rs:1196`; the kiosk
  mount gate `habits-pause-mountable(!self.kiosk)` at `:1197`; mount
  `app-window.slint:1457` `if (root.habits-pause-open):
  habits-pause-host := AnchoredOverlayHost` — NO view conjunct; the
  on-anchor placement pins the panel to `HabitPauseFacts`
  (`:1459-1463`) — the stale-anchor face of #2234: after a view change
  the panel renders over the wrong view, anchored to a Today section
  that is no longer shown.
- Openers, both Today-only: the row-affordance seam
  `on_habits_pause_asked` (`habit.rs:167`; the affordance only in
  `today-view.slint` — callback `:568`, forwards `:818`/`:928`): the
  settle `Some(HabitPause)` at `:179`, the arm `:185`, the pass
  `:190`; and the direct effect arm `(_, UiEffect::HabitPauseOpen)`
  (`interpret.rs:546`; kiosk refusal `:545`): the settle at `:550`
  (the window flag rides the armed pass's push, `refresh.rs:1196`).
- Closers: the funnel `disarm_habit_pause` (`sync.rs:1026-1032`:
  adapter flag + one-shot target clear + window flag drop +
  `refresh_forced` + settle facts) — NOTE the nested `refresh_forced`,
  which the belt's tail must NOT re-enter (§14.4); reached from the
  settle funnel's pause rung (`sync.rs:1223-1226`) and the cancel seam
  (`habit.rs:255`); the commit close in `on_habits_pause_until_picked`
  (`habit.rs:211`: flag drop `:245`, route + settle).
- Keyboard mirror: the `shell.habit_pause` self-healing pull
  (`sync.rs:2445`, #2150).

**The timer-setter (re-verified)**

- Flag `timer-setter-open` (`app-window.slint:3248`); mount `:1502`
  gate-less; open seam `on_timers_setter_opened`
  (`src/adapter/seams/timer.rs:205`, settle `:212`, arm `:214`; the
  Today-only openers `today-view.slint:510/:721/:888`); closers
  `disarm_timer_setter` (`sync.rs:1189-1194`), the dismissal seam
  (`timer.rs:221`), the settle funnel's setter rung
  (`sync.rs:1215-1218`); mirror pull `sync.rs:2440` (#2111).

**The seam every view change already passes (the ruling's "one check
in the place every view change already passes")**

Every root swap returns `[FlowOutcome::RefreshNow]` (`replace_root`,
`src/view_state.rs:1103`; the flips `focus_board` `:2135`,
`focus_today` `:2142`, `show_task` `:2155`, `open_habit_editor`
`:1747`, `activate_focused` `:3184-3196`), and `apply_outcomes` maps
`RefreshNow => needs_refresh` (`refresh.rs:183`) into `refresh_forced`
(`:201-203`) — ONE linear pipeline (`refresh.rs:562-1236`) that
already carries the two belts of this kind: the push-side kiosk belt
(`:598-600`) and the pinned object menu's disarm (`:607-609`). What
"leaving Today" is, per route:

- **Menu route:** a menu row dispatches a flip action (the
  `NavNextView`/`NavFocusBoard`/`ViewToday` class — the leaving class
  `interpret.rs:53-66`) → the flip → the pass.
- **Keyboard chord route:** the vi flips route the same flip effects —
  but while any of the three is armed, the flip chords are INERT (the
  `TimerSetter`/`HabitQuota`/`HabitPause` masks, §2.1/§2.5): the
  keyboard route cannot leave Today while armed. Decision 16's
  "keyboard route" is satisfied by the masks; the belt covers
  everything the masks cannot see.
- **Opening a task:** `ActionId::TaskEdit` → `Activate` →
  `activate_focused` (`view_state.rs:3184-3196`) swaps the root to
  TaskDetail → the pass; `ShowTask` → `show_task` (`:2155`)
  likewise; `HabitEdit` → `open_habit_editor` (`:1747`) likewise.
- **The direct/automation route:** `dispatch_action`
  (`src/lib.rs:801-803`) routes `route()` straight past the masks —
  for every one of these effects, and for any future seam — and lands
  in the same pass.

**Why a mid-pass belt is safe (the two staleness questions, answered
by the code, not assumed):**

1. The keyboard chain re-pulls the shell mirrors on EVERY key
   dispatch — the doorway runs `sync_view_context` before
   `chain_with` (`sync.rs:494`, "The chain reflects the view-state
   machine, not a stale seam write"), so a flag dropped mid-pass can
   never strand a stale mask.
2. The pause mount flag is pushed later in the SAME pass
   (`refresh.rs:1196`), so a belt placed beside the twins (before the
   derive/push tail) carries the dropped flag with no nested refresh.
   The quota funnel takes no refresh at all (`sync.rs:1288-1290`), and
   a settle that runs after another settle is the funnel's own existing
   shape (`settle_sibling_popovers` runs `disarm_habit_quota` — whose
   tail settles — and then its own `:1266-1268` handback tail; the
   reset is idempotent and the handback identical, the #2065 batch's
   recorded law).

### 14.4 Decision 5 (supersedes §3.2): the ruled remedy, extended to all three

In `refresh_forced` (`src/adapter/refresh.rs:562`), immediately after
the menu-disarm twin (`:607-609`), ONE belt block guards all three
popovers (shape; stage 2 writes the exact Rust):

```text
if self.view_state.view() != ViewId::Today {
    let mut closed = false;
    if window.get_timer_setter_open() {          // the funnel's own rung guard, sync.rs:1215
        self.clear_timer_setter(window);         // refresh.rs:1496
        window.set_timer_setter_open(false);     // disarm_timer_setter minus its refresh
        closed = true;
    }
    if self.shell.habit_quota {                  // the funnel's own rung guard, sync.rs:1219
        self.disarm_habit_quota(window);         // the WHOLE funnel — refresh-free (sync.rs:1291-1296)
        closed = true;
    }
    if self.habit_pause_open {                   // the funnel's own rung guard, sync.rs:1223
        self.habit_pause_open = false;           // disarm_habit_pause minus its refresh:
        self.habit_pause_target = None;          //   the pass's own push (refresh.rs:1196)
        window.set_habits_pause_open(false);     //   re-carries the dropped flag
        closed = true;
    }
    if closed {
        self.settle_popover_disarm_facts(window); // ONE D20 reset + handback for the pass
    }                                             // (sync.rs:1062-1067; settle_sibling_popovers'
}                                                 //  tail's spelling)
```

- Placement contract: after the entry `sync_view_context` (`:588`) and
  `view_state.reconcile` (`:591`) — so `self.view_state.view()` reads
  the NEW view (`view()` at `view_state.rs:1025-1027`; `ViewId::Today`
  at `:131-132`) — and before the derive/push tail, so the pass's own
  pause push (`:1196`) and models re-derive over the disarmed state.
- Reading conventions mirror the settle funnel's own rungs verbatim
  (`sync.rs:1215/:1219/:1223`): the setter's window flag, the quota's
  self-healing shell pull, the pause's adapter flag.
- Every tail is a funnel body MINUS its nested `refresh_forced` (the
  menu-disarm twin's no-re-entrant-refresh shape, `:607-609`); the
  quota leg calls the whole funnel because it already has no refresh.
- The belt carries the clause comment naming decisions 16/17 and the
  two belts it joins (the kiosk belt, the menu disarm).
- Files this adds to the allowed set: `src/adapter/refresh.rs` ONLY
  (every funnel is CALLED, none is modified in code), no `.slint`
  byte, no keymap surface — for the whole chunk, not just Face A.

The complete allowed-file set for the EXTENDED chunk — NOTHING else:
`src/adapter/interpret.rs` (Face A's settle, unchanged from §3.1),
`src/adapter/refresh.rs` (the belt),
`src/adapter/sync.rs` (the §4 F2 doc-comment precision edit ONLY —
comment lines in `settle_sibling_popovers`' doc `:1196-1208`, no code
change; NOTE: §4's original allowed list omitted sync.rs while its F2
named it — this addendum makes the list honest),
`tests/journeys/m3b_overlay_stacking_journeys.rs` (the four journeys),
`tests/inventory/overlay_host_stacking_inventory.rs` (the pair rows),
`docs/widget_interactions.org` (the law rows),
`.artifacts/plans/2026-12-04-m3b-overlay-stacking-contract-ux-plan.md`
(the UX-plan rows §14.7 names).

### 14.5 The extended proof protocol (§4's RED-first, carried to the family)

Journey placement: all four in
`tests/journeys/m3b_overlay_stacking_journeys.rs`, inserted together
after `us4_s3_habit_history_takeover_closes_armed_popovers`
(`:2207-2286` on this tree) and before the `picker_grid_origin`
helper (`:2289`) — the setter-family neighbourhood, never the file's
end. Assertion idiom unchanged (§3.3): the `popovers()` helper
(`:822-828`), `get_current_view()`, `assert_commands(&[])`,
`advance_time(0)` ticks only, no text assertions, no sleeps.

**Amended R2 — `us4_s7_view_change_disarms_the_today_bound_setter`**
(the §4 protocol gains the return leg — normative): seed the
fixture's overdue task; `harness.handle.dispatch_action(ActionId::NavFirstItem)`
seats the Today walk cursor; `open_setter(harness)`
(`tests/journeys/journeys_support.rs:512-519`); then
`dispatch_action(ActionId::TaskEdit)`. RED on the un-edited tree:
`get_current_view() == View::TaskDetail` AND the setter armed (the
issue's path-2 witness). GREEN after Decision 5: disarmed. THEN
`dispatch_action(ActionId::ViewToday)` (`src/router.rs:2490` →
`FocusToday`): GREEN — the setter comes back CLOSED (the flag dropped,
not hidden — decision 16's "coming back to Today shows it closed").
`assert_commands(&[])` after the settles.

**New R3 — `us4_s8_view_change_disarms_the_armed_habit_quota_popover`:**
seed (`fixture::journey_state()` + `state_habit(&mut state, board)`,
the `us4_s1` idiom, m3b `:946-949`); arm the quota through the SEAM
`invoke_habits_quota_edit_asked(0)` + tick (m3b `:912` and `:952`), assert
`Popovers { setter: false, quota: true, pause: false }`; leave Today
by the flip-class route `dispatch_action(ActionId::NavFocusBoard)`.
RED: view Board AND the quota armed (the popover over Board). Return
`dispatch_action(ActionId::ViewToday)`: RED today — the quota comes
back ARMED; GREEN after the belt — closed. Re-arm, then the task-open
class: `dispatch_action(ActionId::NavFirstItem)`;
`dispatch_action(ActionId::TaskEdit)`. GREEN: TaskDetail, quota
closed, the other two flags false. `assert_commands(&[])`.

**New R4 — `us4_s9_view_change_disarms_the_armed_habit_pause_editor`:**
the same shape through `invoke_habits_pause_asked(0)` (m3b `:898`) /
`Popovers { pause: true }`; the same two leave routes
and the same return leg. The pause's RED witness is the sharpest of
the three: the armed panel sits over the new view pinned to a Today
section's stale anchor (`app-window.slint:1459-1463`) — decision 17's
exact wording, reproduced. GREEN: closed on leaving; the return to
Today shows it closed.

**Bites** (single throwaway reverts, restored byte-exact, RED quoted
each; B1 unchanged from §4):

- B2 revert the belt's setter leg → R2 RED.
- B3 revert the belt's quota leg → R3 RED.
- B4 revert the belt's pause leg → R4 RED.

**Inventory rows (F1 extended):** after §4 F1's
`("timer-setter", "track-entries-modal-host", "ExclusiveByAdapter", …)`
and §11 option 1's `("timer-setter", "editor-overlay", …)` row, add
TWO family rows with the inventory's own host spellings:
`("habits-quota", "editor-overlay", "ExclusiveByAdapter", …)` and
`("habits-pause", "editor-overlay", "ExclusiveByAdapter", …)` — each
basis naming decision 17 and the belt (the view-binding belt disarms
the Today-born popover on any root swap; the chord face is its own
#1744/#2150 total mask). The vocabulary test stays green
(ExclusiveByAdapter is in the vocabulary, §2.4).

**Law doc (F2 extended):** the clause-4 region gains ONE family
sentence — the three Today-born popovers carry the view-binding belt
beside the kiosk-belt/menu-disarm twins in `refresh_forced` (decisions
16/17), and the leaving-class settle (`interpret.rs:53-66`) stays
FLOWS-only. §4 F2's `settle_sibling_popovers` doc-comment precision
edit is unchanged.

**Commit plan:** the Face-A commit unchanged (§1's subject); the
remedy is its own commit
`fix(ui): the Today-bound popovers close on leaving the Today view (#1905, #2234)`
(the R2–R4 journeys, the belt, the bites, the rows and §14.7's UX
cells ride it; the commit body carries §14.5's evidence verbatim).

**Keep-green (§5 extension, named so stage 3 verifies them as
no-regression claims):** the quota popover's own-face legs
`habit_family_journeys.rs::us4_s1_quota_popover_mounts_from_the_row_phrase`,
`::us4_s2_quota_commit_routes_update_habit`,
`::us4_s3_row_shows_the_updated_quota` (the habit-family UX plan's W-5
nominations) — all on Today, where the belt is a no-op; the pause
editor's arming/cancel legs in `pause_span_journeys.rs` (the batch's
subject-death legs excepted — they are the sibling lane's work); and
§5's existing set unchanged (the masks' `us4_s5` raw-flip legs pin
that no stroke resolution changed).

### 14.6 Golden ledger verdict (§6 extension — measured, not assumed)

- The corpus: **182 files** (`ls crates/taskboard-ui-slint/tests/goldens/ | wc -l`, measured on this tree 2026-12-22). The filters
  `timer`, `setter`, `quota`, `pause` match **ZERO** files. The
  `habit` filter matches `habit-edit-1.0-1000.*`,
  `habit-edit-readonly-1.0-1000.*`, `habit-history-1.0-1000.*` (the
  habit EDITOR and the history dialog — other surfaces) and
  `today-habits-1.0-1000.png` (+ its kiosk twin) — the Today habits
  SECTION with no popover mounted. **No committed golden stages any
  of the three popovers, alone or across a view change.**
- The ruled diff contains NO `.slint` byte (§14.4) — the
  atlas-sidecar law has no trigger; no geometry sidecar can move.
- Keymap snapshots: UNCHANGED — no `ContextId`, no `masks()` entry, no
  keymap row, no `KeymapShell` field (§6's proof, extended verbatim:
  the belt changes which FLAGS are armed when a view renders, never
  which strokes resolve).
- Verdict: **expected ZERO golden, geometry and keymap-snapshot
  bytes.** The PR is NOT render-HELD; decision 16's "no visual change"
  holds. Stage 2 still runs the WHOLE UI-crate suite (§7) — if any
  golden file shows up in `git status` anyway, STOP and report: a
  moving golden would falsify this premise and contradict the ruling's
  letter.

### 14.7 UX journey law verdict (§7 extension)

- **No accepted UX journey plan states that any of the three popovers
  survives a view change** — searched, not assumed: the m3b UX plan's
  US-4 step table (`.artifacts/plans/2026-12-04-m3b-overlay-stacking-contract-ux-plan.md:406-411`)
  pins opening faces and chord inertness, never view binding (§2.6's
  finding stands); the quota popover's own plan
  (`.artifacts/plans/2026-11-21-habit-family-ux-plan.md`, US-4/S1
  `:399`, W-5 `:496`) pins mount-from-row-phrase, commit and
  Escape/outside-cancel only; the habit-tracking plan
  (`.artifacts/plans/2026-11-24-habit-tracking-ux-plan.md:292`)
  records the overlays as "untouched" by its verb; HF1's plan
  (`.artifacts/plans/2026-11-21-habit-skip-pause-plan.md`) is an
  implementation chunk whose W-3 is a different row (the chord). **No
  amendment is owed to any of them.**
- The governing accepted journey plan for the ruled behaviour remains
  the m3b overlay-stacking contract UX plan (the modality rule's user
  face). Its amendment spec (§7) grows by four cells, same house
  cells, same placement rules:
  - step row `US-4/S8` (after S7): the habit-quota popover armed, the
    app leaves Today (a flip or a task open) | fire it | the
    view-change pass (existing — `replace_root`'s `RefreshNow` →
    `refresh_forced`) | the view-binding belt disarms the Today-born
    popover (decisions 16/17 — #1905/#2234): it closes through its
    funnel tail and a return to Today shows it closed | Escape no
    longer reaches it (already closed) | …/m3b_overlay_stacking_journeys.rs::us4_s8_view_change_disarms_the_armed_habit_quota_popover.
  - step row `US-4/S9` (after S8): the same user face for the
    habit-pause editor (the stale-anchor panel over the wrong view is
    the defect's witness) | …::us4_s9_view_change_disarms_the_armed_habit_pause_editor.
  - wiring row `W-5f` (after W-5e): `(adapter-side —
    src/adapter/refresh.rs) | — no widget | — no new callback (the
    rule extends the EXISTING pass) | `refresh_forced` gains the
    Today-bound view-binding belt — three guarded funnel tails + one
    settle, closes on leaving (decisions 16/17) | — (no ActionId
    change) | — no command | n/a (flag invariants, not rows) |
    US-4/S8 | …::us4_s8_….
  - wiring row `W-5g` (after W-5f): the pause leg, same cells |
    US-4/S9 | …::us4_s9_….
  - Step-numbering note (§7's, extended): S3/S4/S5 are burned by the
    sweep's scenario-named tests; S6/S7 by this chunk's first two
    steps; the new legs skip to S8/S9 so each step token matches
    exactly one row.
- Gate counts (arithmetic on §7's recorded baseline — the gate re-run
  is the oracle): baseline `checks: 40, FOUND: 35, BOUND: 5`; after
  Face A `checks: 42, FOUND: 37, MISSING: 2`; §7's post-ruling steady
  state was `checks: 44, FOUND: 39`; the EXTENDED chunk's steady state
  is **`checks: 48, FOUND: 43, MISSING: 0`** (S8/W-5f/S9/W-5g add four
  FOUND cells). When the remedy lands together with Face A (the
  extended chunk's normal shape), stage 2 observes the intermediate
  only if it amends in two steps. This plan itself is still NOT a
  ux-coverage input (the gate exits 2 on dispatch plans).

### 14.8 Gates, sibling overlap, pins at risk, boundaries (§7/§8/§9/§10 extensions)

**Gates:** §7's block is unchanged except the targeted filters — the
RED/GREEN legs run as one OR-filter over the four journey names
(`-E 'test(us4_s6_…) | test(us4_s7_…) | test(us4_s8_…) |
test(us4_s9_…)'`), and the UX-gate expectation is §14.7's. The
dupscan risk stays nil (one settle call + one belt block + table rows
+ doc sentences) but the scan still runs (§7).

**Sibling overlap (rewritten for the live lanes; §8's original text
stays as the dated record):**

- **The popover batch** (`fix/popover-walk-batch-2026-12-21`; its
  chunk-A commit `24f4312b2` is landed IN ITS LANE, NOT in
  `origin/main` — measured on this tree:
  `git merge-base --is-ancestor 24f4312b2 origin/main` is false). It
  touches `adapter/refresh.rs` (+29: the derive-pipeline subject-death
  absorbs ~`:708-790`, a settle tail ~`:1241-1249`,
  `reset_editing_facts` ~`:1863-1870` — NONE inside `refresh_forced`'s
  `:562-610` twin region where the belt lands), `adapter/sync.rs` (+5:
  `disarm_habit_create`'s settle tail ~`:1017` — a funnel this chunk
  never edits), `seams/habit.rs` (+4: a commit-close settle),
  `seams/timer.rs` (+12: the setter's own-dismissal scrim tail — a
  close path the belt does not touch), `seams/recur.rs`,
  `seams/review.rs`, `seams/task.rs`, `seams/tracking.rs`, and SIX
  journey files including `m3b_overlay_stacking_journeys.rs` (+70: new
  legs — my journeys' insertion coordinates shift by it). **The
  meets-point is coordinate drift plus append-append journey legs; no
  production hunk collision.** Cut order: either branch may land
  first; the later one rebases onto fetched `origin/main` and
  re-verifies by SHAPE.
- **#2158 date-editor key mask** (plan
  `.artifacts/plans/2026-12-22-date-editor-key-mask-plan.md`, branch
  `fix/date-editor-key-mask-2026-12-22`; read-only for this lane): its
  allowed files include `adapter/sync.rs` (the mirror pulls), the
  keymap surfaces, the m3b journeys, the stacking inventory, the
  keymap snapshot, and `docs/widget_interactions.org` (its
  `:829-845` awaiting-members sentence + the settle-table notes
  `:674-675`). This chunk: NO keymap surface, NO `sync.rs` code edit
  (F2's doc-comment precision is the one sync.rs touch — comment
  lines only); the
  shared files are the m3b journeys and the stacking inventory
  (append-append, distinct tokens: journey names, pair rows) and the
  law doc — **this chunk's clause-4 rows (`:675`, `:677-687`) are
  line-ADJACENT to #2158's settle-table notes (`:674-675`): a rebase
  may need a one-line resolve there. Named so it is not a surprise.**
- **#2157 capture-dialog key mask** (plan
  `.artifacts/plans/2026-12-22-capture-dialog-key-mask-plan.md`,
  implementing in its own worktree): the same shared-file set as
  #2158; disjoint from this chunk's production diff.
- **Cut order:** the dispatcher owns it (the #2158 plan's own §8
  posture). This chunk rebases onto fetched `origin/main` before
  stage 2 edits; if a sibling PR lands mid-chunk and touches an
  allowed file: STOP, rebase, re-verify the coordinates by SHAPE,
  report the drift (§8's original rule, restated).

**§9 extension (mutation hand-off):** the new surface is ONE belt
block — three guarded flag drops + one settle. Natural mutants:
dropping the view guard, a leg, or the settle — exactly bites
B2/B3/B4 (a guard-less belt would also close on unrelated non-Today
passes, caught by the keep-green Today legs). No new accept-list
candidates.

**§10 boundaries (the first non-goal bullet is SUPERSEDED — the
quota/pause hole is IN scope per decision 17):**

- The **series-pause (recur) editor** is NOT one of the ruled trio and
  has NO view-binding hole: it is not an `IndependentPopover` member
  (`adapter/mod.rs:91-96`), it renders INLINE in the TaskDetail
  surface (`ui/views/task-view.slint` hosts it — the `recur-pause-*`
  callbacks `:477/:3427-3432`; no `AnchoredOverlayHost` mount for it
  exists in `app-window.slint` — searched), and its flag's
  subject-death absorb runs on the pass (`refresh.rs:717`). A view
  change retires it with its root — measured, nothing to file.
- Kiosk: unchanged (all three structurally cannot arm there —
  `interpret.rs:545/:840` and the desktop-only openers; the belt is a
  no-op on a kiosk pass).
- The beneath-verb direct-route face: §10's original bullet stands.
- No `.slint` change; no new `ActionId`/`ContextId`/seam/command; no
  keymap surface — now TRUE FOR THE WHOLE CHUNK.

### 14.9 Stage 2 — implementation (paste-ready; supersedes §12.1)

```text
You are the stage-2 IMPLEMENTER for #1905 + #2234 in worktree
/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-timer-setter-co-open-2026-12-22
(branch fix/timer-setter-co-open-2026-12-22). Read, in order:
/var/tmp/tbdisp-verify/AGENT-RULES.md,
.artifacts/templates/stage-digests/implementer.md, the plan
.artifacts/plans/2026-12-22-timer-setter-co-open-plan.md
(every section normative — §14 is the post-ruling addendum and wins
where it differs from §1-§13), AGENTS.md.

0. THE CWD LAW: the shell's cwd RESETS between commands. EVERY command
   starts `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-timer-setter-co-open-2026-12-22 && …`
   — no exceptions. Read files by absolute path under the worktree.
   This chunk does NOT run scripts/worktree-doctor.sh and does NOT
   recreate the worktree (the dispatcher owns it); if the worktree is
   missing or anomalous, STOP and report.

1. FIRST `git fetch origin --prune`; rebase onto fetched origin/main if
   it moved (sibling lanes are LIVE: the popover batch
   fix/popover-walk-batch-2026-12-21 and the #2157/#2158 key-mask
   lanes — see plan §14.8 for the named meets-points). Re-verify every
   plan file:line before editing — the SHAPES cited are the contract,
   not the numbers (the rebase already shifted several §2 coordinates;
   §14.3 records them).

2. DISCIPLINE (binding — docs/agent_dispatch.org §2 is the law): every
   cargo invocation routes through scripts/memory-gate.sh <command…>;
   the full suite ONLY as scripts/run-quality-gates.sh cargo nextest
   run --workspace (the argument form — never bare); never the
   coverage trio locally (CI's Code Coverage job is the oracle); never
   cargo mutants (AGENTS §10, the 2026-12-16 ruling — §9/§14.8 is a
   hand-off note, never a deliverable); never --no-verify; never push;
   never touch main; never edit scripts/mutation-accepted.txt; never
   set CARGO_TARGET_DIR by hand and never cargo clean (the gates
   export the scheme-D branch dir). Commands expected over ~5 minutes
   run backgrounded with short interleaved polls, and all landed work
   commits BEFORE any wait. Snapshot (save a copy of) any file before
   a throwaway edit and restore it byte-identically after.

3. SCOPE (decided — no stop remains): the operator ruled decisions 16
   (issue #1905) and 17 (issue #2234), option 1 for both. Implement
   the WHOLE extended chunk: Decision 1 (plan §3.1/§4 Face A) AND
   Decision 5 (plan §14.4, the three-leg view-binding belt). The only
   allowed files are §14.4's list — NOTHING else (no .slint byte, no
   keymap surface, no sync.rs CODE edit — F2's doc-comment precision
   is the one sync.rs touch).

4. TDD — implement exactly in this order. Face A first (plan §4): the
   R1 journey (tests/journeys/m3b_overlay_stacking_journeys.rs, after
   the us4_s3 test's end — §14.5's placement) FIRST, RED on the
   un-edited tree with a targeted uncommitted gated run:
   scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint
   --test journey_suites -E 'test(us4_s6_track_entries_open_over_the_armed_setter_settles_it)'
   (quote the RED: both units mounted). Then the §3.1 settle arm
   (src/adapter/interpret.rs, the TrackEntriesOpen arm, the
   FocusMode-arm spelling), then GREEN on the same filter, then the
   bite B1 (single throwaway revert of the settle line, RED quoted,
   restored byte-exact, git status clean between). Then Decision 5
   (plan §14.4/§14.5): the belt block in refresh_forced (beside the
   menu-disarm twin), then the R2/R3/R4 journeys RED one at a time
   (same gated filter, OR-ed over the four test names), then GREEN,
   then bites B2/B3/B4 (leg reverts, RED quoted, restored
   byte-exact). Then F1 (the FOUR pair rows: timer-setter ×
   track-entries-modal-host, timer-setter × editor-overlay,
   habits-quota × editor-overlay, habits-pause × editor-overlay),
   F2 (the law-doc rows + the sync.rs:1204-1208 doc-comment
   precision), F3 (the UX-plan rows: §7's S6/W-5d AND §14.7's
   S7/S8/S9 + W-5e/W-5f/W-5g, verbatim from the plan) and the UX-gate
   re-run (plan §14.7's counts).

5. GATES (§7 + §14.6/§14.7/§14.8, all of it): the whole UI-crate suite
   scripts/run-quality-gates.sh cargo nextest run -p taskboard-ui-slint
   --no-fail-fast; then scripts/run-quality-gates.sh cargo nextest run
   --workspace; cargo test --doc --workspace (gated); the --preflight
   fmt and deny checks; the dupscan
   python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10
   (pass = exit 0, no counted: line above 0 — quote the lines); the UX
   gate re-run bash scripts/ux-coverage.sh
   .artifacts/plans/2026-12-04-m3b-overlay-stacking-contract-ux-plan.md
   --gate --root . with the §14.7 expected steady-state counts
   (checks: 48, FOUND: 43, MISSING: 0). GOLDEN GATE: §14.6 expects
   ZERO golden/geometry/keymap-snapshot bytes — if any such file shows
   up in git status, STOP and report (do not regen, do not commit).

6. Commit hygiene: TWO commits, each standing alone (build + hooks
   green):
   `fix(ui): the track-entries opener settles the armed timer-setter (#1905)`
   (Face A: R1 + the settle arm + B1 + its F-rows), then
   `fix(ui): the Today-bound popovers close on leaving the Today view (#1905, #2234)`
   (Decision 5: R2/R3/R4 + the belt + B2/B3/B4 + its rows). The commit
   bodies carry the plan §4/§14.5 protocols verbatim (the RED lines,
   the GREEN summaries, the bite REDs, the gate summaries). Never a
   duplicate-subject fixup.

7. Report to the dispatcher: the commit shas + subjects; the RED/GREEN
   evidence for R1-R4; the bite REDs B1-B4; the gate outputs (suite
   counts, dupscan lines, UX counts, the zero-golden git status);
   every deviation from the plan with its reason; anything needing a
   ruling; issues filed or commented.
```

### 14.10 Stage 3 — review (paste-ready; supersedes §12.2)

```text
You are the stage-3 REVIEWER for #1905 + #2234 in worktree
/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-timer-setter-co-open-2026-12-22
(branch fix/timer-setter-co-open-2026-12-22). Read, in order:
/var/tmp/tbdisp-verify/AGENT-RULES.md,
.artifacts/templates/stage-digests/reviewer.md, the plan
.artifacts/plans/2026-12-22-timer-setter-co-open-plan.md
(every section normative — §14 is the post-ruling addendum and wins
where it differs from §1-§13), AGENTS.md.

0. THE CWD LAW: every command starts `cd
   /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-timer-setter-co-open-2026-12-22 && …`.
   No worktree-doctor, no worktree recreation.

1. DISCIPLINE: identical to stage 2's §2 (memory gate on every cargo
   call; the full suite only through run-quality-gates.sh; no coverage
   trio; no mutants; no --no-verify; no push beyond what PR-open
   requires below; never touch main).

2. PREREQUISITE: the rulings ARE recorded (decisions 16/17 on the
   issues, 2026-12-22) — verify they are still the issues' last
   comments and that neither issue carries needs-design. If the state
   changed, STOP and report.

3. Verify the landed state against plan §4 + §14: the diff touches
   ONLY §14.4's allowed files; the RED/GREEN/bite evidence is in the
   commit bodies; the named tests of §5 + §14.5 exist and pass
   (re-run the four legs us4_s6/us4_s7/us4_s8/us4_s9 through the
   memory gate); the keep-green set is green (the chord faces
   unchanged; the quota/pause own-face legs of §14.5); no golden file,
   no geometry sidecar and no keymap snapshot moved (§14.6 — this is
   the render-review gate: any movement means STOP, the ruling's
   "no visual change" is falsified); the pair table carries all FOUR
   new rows; the UX-gate counts match §14.7's steady state (checks:
   48, FOUND: 43, exit 0); the dupscan passes (quote the lines).

4. Open the PR: title `fix(ui): the Today-bound popovers close on
   leaving the Today view (#1905, #2234)`; body ends with BOTH close
   lines — `Closes #1905` and `Closes #2234` (the chunk's own issues —
   GitHub links any close keyword before a number, so name #2154,
   #2157 and #2158 related, untouched by this PR, with NO close
   keyword). Merge class ON GREEN (§14.11 — the ruling's letter; the
   key claims each name their test). PR-open is this stage's LAST
   action: CI watch, teardown and at-merge closures are the
   dispatcher's (docs/agent_dispatch.org). Do NOT remove the
   worktree; do NOT run the coverage trio; do NOT run cargo mutants.

5. Report to the dispatcher: the PR number + URL; the verification
   results (each §3 item, pass/fail); any plan deviation found; any
   issue filed or commented.
```

### 14.11 PR title, merge class, closes lines (supersedes §12.3)

- Title: `fix(ui): the Today-bound popovers close on leaving the Today
  view (#1905, #2234)`
- Merge class: **ON GREEN** — decision 16's letter ("no visual change,
  no keyboard change… merged on green"). Proof (§14.6 + §6): no
  keymap surface in the diff, both keymap snapshots byte-identical,
  the chord-face keep-green set green (the masks' own journeys —
  `us4_s5`'s raw-flip legs — pin that no stroke resolution changed),
  zero golden movement. §12.3's option-2 HOLD escape hatch is
  RETIRED: the operator ruled option 1. On the AGENT-RULES
  "keyboard-interaction changes make it HELD" law: the belt changes no
  key route; the one keyboard-ADJACENT fact — the masks' arming truth
  now drops on view changes — is a presentation-flag change whose
  every claim is backed by a named test (§5 + §14.5), and decision 16
  explicitly ruled the class ON GREEN.
- Closes lines (the chunk's own issues — both): `Closes #1905` and
  `Closes #2234`. Related, untouched by this PR, named WITHOUT any
  close keyword: #2154 (the fielded-popover type rule — the key tier
  it rules is already landed), #2157/#2158 (the capture/date-editor
  masks, their own lanes).
- No golden changes under the ruled remedy, so no render hold applies
  (§14.6).

### 14.12 Completion bookkeeping (§13 extension)

- The chunk closes BOTH issues at merge: #1905 (both faces) and #2234
  (the family remedy, decision 17). The dispatcher owns the at-merge
  closes.
- §13's "deliberately not dispatched" bullet naming the quota/pause
  hole is retired — it IS this chunk now (§14.8's boundaries are the
  replacement record: the series-pause editor measured hole-free; the
  beneath-verb face still not a defect surface; #2157/#2158 their own
  lanes).
- The UX-plan amendment (S6–S9, W-5d–W-5g) rides the chunk's commits;
  no separate bookkeeping artefact.
- What opens next: nothing — the trio was the whole family
  (`IndependentPopover`, `adapter/mod.rs:91-96`); the family
  generalization §13 pointed at the backlog issue for is DONE by this
  chunk.
