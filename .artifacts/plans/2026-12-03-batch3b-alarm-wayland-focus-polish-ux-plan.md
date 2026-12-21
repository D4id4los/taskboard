# [Plan] UX Journey Plan — Batch 3b Alarm, Wayland, Focus & Settings Polish

<!--
How to use: copy of `.artifacts/templates/ux-journey-plan.md` (guidance
preserved per the template's law).

A UX journey plan is written BEFORE the dispatch plan that chunks the
feature (the dispatch plan's Origin must cite this file). It plans the
user-visible capability: stories, journeys, flows, and the wiring
contract. No implementation decisions beyond the command contract.
Full law: docs/ux_planning.org; trigger rule: AGENTS.md §7.

Sections 2, 4, 6, 7 use fixed table headers AND fixed level-2 heading
titles — scripts/ux-coverage.sh parses them. Do not rename columns or
section headings. Step IDs are greppable tokens; tests embed them in
snake_case (US-55/S2 -> us55_s2). Cells avoid `|`.
-->

- **Date**: 2026-12-03
- **Kind**: UX journey plan — user stories, journeys, flows, wiring
  contract for Batch 3b (`#819`, `#1321`, `#1767`, `#1553`, `#1397`,
  `#1406`, `#1780`). No implementation decisions beyond the command
  contract.
- **Origin**: Operator-accepted Design Batch 3b (2026-12-02/03 rulings
  24a `#819`, 25a `#1321`, 27a `#1553`, 28a `#1397`, 29b `#1406`), plus
  the two filed defects/backlog items actionable as filed (`#1767`
  bug p2, `#1780` backlog). Ruling-letter reading recorded in §1
  notes; every story cites its issue.
- **Status**: ACCEPTED — dispatch may chunk from it
- **Surfaces touched**: `crates/taskboard-ui-slint/ui/alarm-window.slint`,
  `crates/taskboard-ui-slint/src/alarms.rs`,
  `crates/taskboard-ui-slint/src/lib.rs` (`AlarmLanes`/`UiSettings`),
  `crates/taskboard-ui-slint/src/requests.rs`,
  `crates/taskboard-ui-slint/ui/app-window.slint`,
  `crates/taskboard-ui-slint/ui/compositions/focus-overlay.slint`,
  `crates/taskboard-ui-slint/ui/views/settings-view.slint`,
  `crates/taskboard-ui-slint/src/adapter/settings.rs`,
  `crates/taskboard-ui-slint/ui/views/task-view.slint`,
  `crates/taskboard-ui-slint/ui/widgets/dropdown.slint` neighbours
  (the priority-picker staging global),
  `crates/taskboard-ui-slint/src/keyscope.rs`,
  `crates/taskboard-ui-slint/src/keymap/presets.rs`,
  `crates/taskboard-ui-slint/src/router.rs`,
  `crates/taskboard-ui-slint/src/adapter/effects.rs`,
  `crates/taskboard-ui-slint/src/adapter/sync.rs`,
  `crates/taskboard-ui-slint/src/models.rs`,
  `crates/taskboard-app/src/config.rs`,
  `crates/taskboard-app/src/ui.rs` (`settings_facts`),
  `crates/taskboard-app/src/ui_requests.rs`
- **Platform scope**: desktop (the alarm window, Settings, the priority
  flyout and the habit editor are desktop surfaces; kiosk renders the
  settings rows display-only and never mounts the editors — per story
  below)
- **Test-root**: crates/taskboard-ui-slint/tests

## 1. Scope & goals

Seven operator-accepted polish and reliability fixes landing together
as Batch 3b:

1. **Wayland alarm drag click recovery (`#1767`, defect)**: after
   dragging the alarm notification window via the top drag strip under
   Wayland, the mouse keeps working — the compositor-owned move no
   longer leaves Slint's synthetic pointer grab stuck on the strip
   (today the Dismiss/Snooze/Cancel buttons are unclickable until a
   keyboard dismiss).
2. **Alarm window placement persists across sessions (`#1321`, ruling
   25a)**: the dragged placement survives a restart — a hierarchical
   figment key (`[ui] alarm_window_placement`, the `ui.window_geometry`
   precedent) is written when the placement changes and honoured
   leniently at the next mount; a refused/absent table degrades to the
   compositor default position.
3. **On-restart knob feedback at the edit moment (`#819`, ruling
   24a)**: committing a knob whose registry verdict is `OnRestart`
   surfaces the deferred-application fact beside the outcome itself —
   the "ok" and the effect time stop disagreeing (triage finding
   T-36/SC-4); the standing per-knob restart captions stay.
4. **Sync HTTP-timeout fact rows (`#1553`, ruling 27a)**: the two
   file/env-only keys `sync.http_connect_timeout_secs` /
   `sync.http_read_timeout_secs` (#1540) render as read-only
   `SettingsFact` rows (the `app.shutdown_timeout_secs` precedent) with
   `OnRestart` semantics stated.
5. **FocusOverlay joins the modal-dialog host (`#1406`, ruling 29b)**:
   the concentration overlay mounts on `ModalDialogHost` with the scrim
   visible (the deliberate visual change 29b rules) — its bespoke
   free-positioned mount and invisible hand-rolled backdrop
   (`focus-overlay-backdrop`) retire; keyboard (Escape / the toggle
   stroke) and scrim-click dismissal reachability stay exactly as
   today (`modal_dismiss_reachability.rs` ledgers stay `&[]`).
6. **Full habit editor Escape-cancel (`#1780`)**: pressing `Escape`
   inside the full habit editor (TaskView when `task.is-habit`)
   cancels back to the recorded origin view
   (`ViewState::close_habit_editor()`, the `#1303` law) with nothing
   dispatched — the `#1208` pause-editor UX twin — and the `Back`
   chevron's advertised keys flip from the dead `NavFocusBoard`
   bindings to the editor's own dismiss binding (keyboard ≡ chevron
   click ≡ funnel).
7. **Priority-picker flyout stageability (`#1397`, ruling 28a)**: the
   task-detail importance/urgency flyout becomes stageable in the
   headless harness (the pushed flag's `changed` mirror — the recorded
   unreliable-mirroring fact — is replaced by the counter idiom, the
   `DropdownLadder.moves` precedent) so captures and journeys can stage
   it; the R2b record's stale "frequency dropdown flyout" wording is
   corrected (the recur picker is a `SegmentedControl`; the recorded
   substitute golden `recur-editor-detach-armed-1.0-1000` stands).

**Ruling-letter interpretations** (recorded for the dispatcher; each is
the plan's reading of the accepted ruling as relayed in the batch
dispatch):

- **24a** reads as: keep the `OnRestart` semantics (the Live conversion
  is separately homed on `#1768` — explicitly out of scope) and close
  the T-36/SC-4 defect by tying the deferred-application fact to the
  edit's own outcome moment, with a hint form that scales to the
  18-variant knob family without per-variant churn (one lane-level
  element, not 18) — the triage wait-conditions (1) and (2); condition
  (3) (apply-now vs on-restart split) stays closed with `#1768`.
- **28a** reads as: the issue's first suggested direction — make the
  priority pickers stageable (the settings-dropdown open-path parity)
  — plus the R2b vocabulary correction the issue says happens either
  way. If the operator's 28a instead meant the second direction
  (document pointer/settings-only and drop the flyout from the
  vocabulary), the delta is confined to US-61/S1's shape: the staging
  commit shrinks to the R2b record correction and the vocabulary-list
  amendment, and US-61/S2's journey test is dropped.

Non-goals (each with a home):

- Converting `OnRestart` knobs to live effect — `#1768` (operator
  filed; the evaluate-and-decide issue).
- The `AnchoredOverlayHost` panel-max-width knob and the `on-anchor`
  placement arm (`#1406`'s other two shape decisions) — stay open on
  `#1406`; this batch rules only the FocusOverlay migration (29b).
- A Settings *editor* surface for the HTTP timeouts (editable rows) —
  the ruling 27a surface is the read-only fact rows; an editable path
  would need its own UX journey plan per `#1553`'s body.
- Persisting the alarm window's SIZE or multi-monitor docking — the
  ruling 25a surface is the dragged placement (x, y) only.
- Habit-editor input validation or field ordering — `#1712` landed the
  section anchors; `#1780` is the Escape/back grammar only.

## 2. Capability × surface matrix

| Capability | Board | TaskDetail | Today | Review | Settings | Capture | CLI |
|---|---|---|---|---|---|---|---|
| alarm.drag_click_recovery | — (R-1) | — (R-1) | — (R-1) | — (R-1) | — (R-1) | — (R-1) | — (R-2) |
| alarm.placement_persist | — (R-1) | — (R-1) | — (R-1) | — (R-1) | — (R-1) | — (R-1) | — (R-2) |
| settings.on_restart_ack | — (R-3) | — (R-3) | — (R-3) | — (R-3) | D, E (US-57) | — (R-3) | — (R-4) |
| settings.sync_http_timeouts | — (R-3) | — (R-3) | — (R-3) | — (R-3) | D (US-58) | — (R-3) | D (`config` read, R-5) |
| focus.overlay_host | — (R-6) | — (R-6) | D, E (US-59; desktop) | — (R-6) | — (R-6) | — (R-6) | — (R-7) |
| habit.editor_escape_cancel | — (R-8) | E (desktop) (US-60) | — (R-9) | — (R-8) | — (R-8) | — (R-8) | — (R-10) |
| priority.flyout_stage | — (R-11) | E (desktop) (US-61) | — (R-11) | — (R-11) | — (R-11) | — (R-11) | — (R-12) |

**Rulings** (every deliberate absence):

| ID | Ruling | Reason | Home |
|---|---|---|---|
| R-1 | `alarm.drag_click_recovery` and `alarm.placement_persist` are absent on Board, TaskDetail, Today, Review, Settings, Capture | The alarm window is a standalone top-level insistence window (`alarm-window.slint`), never mounted inside the main window's views; its drag/placement facts have no per-view expression | `#1767`, `#1321` |
| R-2 | `alarm.*` absent on CLI | The alarm insistence window is a GUI surface; the CLI's notification lane covers the alarm verbs (`timers` family) and has no window to drag or place | `#1767`, `#1321` |
| R-3 | `settings.on_restart_ack` / `settings.sync_http_timeouts` absent on Board, TaskDetail, Today, Review, Capture | Settings feedback and fact rows are the Settings view's own surface; no other view hosts settings rows | `#819`, `#1553` |
| R-4 | `settings.on_restart_ack` absent on CLI | The acknowledgement is the Settings status strip's render; the CLI's `config set` already answers per-invocation and has no strip to decorate | `#819` |
| R-5 | `settings.sync_http_timeouts` CLI cell is the existing read path only | `taskboard config` (read-only, T-18's recorded posture) already prints resolved config values; the ruling 27a surface adds no CLI verb | `#1553` |
| R-6 | `focus.overlay_host` absent on Board, TaskDetail, Review, Settings, Capture | The concentration overlay mounts over the launching view's window root exactly as today (the mount site moves into the host widget; the surface set is unchanged — the overlay is app-global, entered from the tracking verbs' toggle) | `#1406` |
| R-7 | `focus.overlay_host` absent on CLI | The focus session overlay is a GUI surface; the CLI tracks time without the pomodoro UI | `#1406` |
| R-8 | `habit.editor_escape_cancel` absent on Board, Review, Settings, Capture | The full habit editor replaces the app root (`ViewState::replace_root`, the `#1303` mount law) and is opened from Today (or the detail habit surface); the other views never host it | `#1780` |
| R-9 | `habit.editor_escape_cancel` TaskDetail-only (not Today) | While the editor is mounted the origin view (Today included) is destroyed by the root swap — the editor surface IS the TaskDetail root for its lifetime; Escape fires on the editor surface, never underneath it | `#1780` |
| R-10 | `habit.editor_escape_cancel` absent on CLI | The CLI's `habits update` is one-shot per invocation; there is no persistent editor session to cancel | `#1780` |
| R-11 | `priority.flyout_stage` absent on Board, Today, Review, Settings, Capture | The importance/urgency dropdown consumers mount only on the task-detail priority rows (`task-view.slint` `DropdownConsumer.task-importance`/`task-urgency`); the ruling 28a change is their open-edge staging, not their surface set | `#1397` |
| R-12 | `priority.flyout_stage` absent on CLI | Importance/urgency edits ride the CLI's task-field flags directly; no flyout exists to stage | `#1397` |

Kiosk note: `focus.overlay_host` keeps today's kiosk posture (the
overlay never mounts — the focus runtime's kiosk gates are unchanged);
`habit.editor_escape_cancel` is desktop-only (the kiosk belt never
mounts the editor — `ViewState::kiosk_habit_belt`); the Settings rows
render display-only on kiosk exactly as the existing facts rows do.

## 3. User stories

### US-55 — Wayland alarm drag keeps the mouse alive

- **Story**: When I drag the alarm notification window by its top strip
  under Wayland, I want the mouse to keep working afterwards, so that I
  can click Dismiss/Snooze/Cancel without a keyboard detour.
- **Platforms**: desktop (Wayland sessions; the delta arms are
  unaffected and regression-pinned)
- **Entry points**: pointer press on the alarm window's top drag strip
  (`drag-strip`), then Dismiss / Snooze / Cancel buttons (pointer or
  keyboard)
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given a compositor-granted interactive move (the
    `DragArm::Compositor` press), when the strip press lands and no
    `PointerUp` is ever delivered, then Slint's synthetic grab on the
    strip is released (the strip's pressed state clears) and a
    subsequent synthesized click on the Dismiss button dispatches the
    dismiss command — verified by `alarm_window_drag_tests.rs`.
  - AC-2: Given the delta arm (X11/Windows posture) or the fallback
    no-op arm, when the drag runs, then no teardown dispatch happens
    and today's behavior is byte-identical — verified by
    `alarm_window_drag_tests.rs`.

### US-56 — The alarm window reopens where I left it

- **Story**: When I have dragged the alarm window somewhere convenient
  and a later alarm fires, I want the window to reopen at that spot, so
  that the insistence surface stays where I put it instead of jumping
  to the compositor default every session.
- **Platforms**: desktop
- **Entry points**: the drag strip (placement change), the alarm pass's
  mount (restore), the config file `[ui] alarm_window_placement`
  (hand-edit / env `TASKBOARD_UI__ALARM_WINDOW_PLACEMENT__*`)
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given a stored placement, when the alarm window mounts, then
    the stored logical position is applied through the placement sink
    before the first show — verified by `alarm_window_drag_tests.rs`.
  - AC-2: Given a hostile stored table (non-finite or out-of-range
    coordinates), when the hand-over resolves, then the value is
    refused (typed `None`) and the mount keeps the compositor default —
    verified by `alarm_window_placement_tests.rs` (config round-trip +
    lenient mint, `config.rs` unit tests).
  - AC-3: Given a drag (delta arm release) or a compositor-arm session
    ending (the pass's hide leg), when the placement changed, then one
    debounced persist request carries the live position (latest wins;
    never a cached origin) — verified by `alarm_window_drag_tests.rs`.

### US-57 — An on-restart knob edit says so at the moment it lands

- **Story**: When I commit a settings knob that takes effect at the
  next restart (e.g. `reminders.sink`, `focus.enabled`,
  `focus.notify`, `files_sync.enabled`), I want the outcome feedback to
  carry that fact, so that "Done." never silently means "done at
  reboot".
- **Platforms**: desktop (kiosk renders the Settings surface
  display-only; the strip is present wherever Settings mounts)
- **Entry points**: any editable Settings row's commit seam (text
  Return commit, segmented pick, toggle pick, Files picks)
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given a committed knob whose registry verdict is `OnRestart`,
    when the write reply lands `Ok`, then the settings status strip
    renders the outcome together with the deferred-application marker
    (typed `restart-pending` bit, one lane-level element) — verified by
    `settings_surface_journeys.rs` journey + adapter seam test.
  - AC-2: Given a committed knob whose verdict is `Live`, when the
    reply lands `Ok`, then no deferred marker renders — verified by
    `settings_surface_journeys.rs`.
  - AC-3: Given a refused/failed commit (any non-Ok outcome) or the
    next commit's send, when the strip re-renders, then the marker is
    cleared or never armed — verified by `settings_surface_journeys.rs`.

### US-58 — The sync HTTP timeouts are visible facts

- **Story**: When I audit the Settings surface's deployment facts, I
  want the resolved `sync.http_connect_timeout_secs` /
  `sync.http_read_timeout_secs` values shown as read-only rows with
  their restart semantics, so that the #1540 tuning knobs are
  discoverable without reading the config file.
- **Platforms**: desktop (kiosk inherits the read-only rows; no control)
- **Entry points**: Settings view → Deployment facts group
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given the resolved config hand-over, when the Settings view
    mounts, then the facts list carries the two rows keyed
    `sync.http_connect_timeout_secs` / `sync.http_read_timeout_secs`
    with their resolved values and the `OnRestart` fact — verified by
    `ui.rs` `settings_facts` unit tests + the settings facts journey.

### US-59 — The concentration overlay speaks the dialog grammar

- **Story**: When the concentration overlay is open, I want it to read
  as a dialog of the app (scrimmed, host-chromed) and to keep its
  dismissal grammar exactly as today (Escape / the toggle stroke close;
  a click on the scrim closes), so that the surface stops being a
  bespoke one-off shell.
- **Platforms**: desktop (kiosk never mounts the overlay — unchanged)
- **Entry points**: the focus toggle verb (pointer chip / `Escape`-and-
  toggle keymap entries, unchanged), the scrim click (new host-carried
  layer, same effect as the retired backdrop), Escape (unchanged route)
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given the overlay open, when a raw Escape (every preset) or
    the toggle stroke arrives, then the overlay closes with zero
    commands — verified by `modal_dismiss_reachability.rs`
    (FocusMode stays enrolled, ledgers stay `&[]`) and
    `focus_coverage.rs`.
  - AC-2: Given the overlay open, when the pointer clicks the scrim
    (outside the panel), then the overlay closes with zero commands —
    verified by `batch3b_alarm_wayland_focus_polish_journeys.rs`.
  - AC-3: Given the overlay open, then the composition carries no
    hand-rolled backdrop `TouchArea` of its own (the host's dismissal
    layer is the one outside surface) — verified by `focus_coverage.rs`
    (the pointer-only scan's backdrop exemption retired) and
    `widget_policy_inventory.rs` (AppWindow `TouchArea {` count 7 → 6).

### US-60 — The full habit editor cancels with Escape back to origin

- **Story**: When I open the full habit editor from Today and press
  `Escape` (or Emacs `Ctrl+g`), I want the editor to close back to the
  view I came from with nothing committed, so that the keyboard exit
  matches the `Back` chevron and the pause editor's grammar.
- **Platforms**: desktop (kiosk never mounts the editor — the kiosk
  belt posture stands)
- **Entry points**: `Escape` (raw, any focus state in the editor,
  including a focused text field), Emacs `Ctrl+g`, the `Back` chevron
  (click — unchanged seam), the `Cancel` affordance (unchanged seam)
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given the habit editor mounted over Today, when raw Escape
    arrives (all three presets; also with a text field holding the
    insert phase), then the editor closes back to Today, an armed
    shared edit flow discards, and zero `StateCommand`s dispatch —
    verified by `batch3b_alarm_wayland_focus_polish_journeys.rs` +
    `modal_dismiss_reachability.rs` (HabitEditor enrolled, ledgers stay
    `&[]`).
  - AC-2: Given the editor mounted, when Emacs `Ctrl+g` arrives, then
    the same clean cancel fires — verified by
    `batch3b_alarm_wayland_focus_polish_journeys.rs`.
  - AC-3: Given the editor mounted, then the `Back` chevron's advertised
    keys are the editor dismiss binding's projected keys (never the
    shadowed `NavFocusBoard` family), and the chevron click ≡ Escape ≡
    `Ctrl+g` (one funnel) — verified by
    `batch3b_alarm_wayland_focus_polish_journeys.rs` (hint model reads
    the dismiss binding's projection; parity assertion click ≡ key).

### US-61 — The priority flyout is stageable (and the R2b record is honest)

- **Story**: When a capture or journey stages the task-detail
  importance/urgency flyout in the headless harness, I want the open
  edge to actually fire, so that the flyout joins the golden/journey
  vocabulary instead of being documented as unreachable.
- **Platforms**: desktop (the flyout is desktop-only today — the kiosk
  refusal lives in the adapter's open gate, unchanged)
- **Entry points**: the field's own click/Return (production, unchanged
  visible behavior), the harness staging route (test-only: the adapter
  arms the open and the counter mirror delivers it)
- **Priority**: P2
- **Acceptance**:
  - AC-1: Given the adapter armed the importance open (the existing
    `TaskImportanceEdit` route), when the headless harness advances,
    then the flyout is open (the counter-mirror delivered the edge) —
    verified by `batch3b_alarm_wayland_focus_polish_journeys.rs`.
  - AC-2: Given the flyout open, when a row is picked, then the commit
    dispatches the same command as today and the flyout closes (the
    close edge delivered by the same counter mechanism) — verified by
    `batch3b_alarm_wayland_focus_polish_journeys.rs`.
  - AC-3: The R2b record (`golden_visuals.rs`) no longer claims the
    task-detail flyout is headless-unreachable; the recur
    `SegmentedControl` fact and the recorded substitute golden stand —
    verified by the record's own wording (documentation change, no
    behavior).

## 4. Journey specs

### US-55 — Wayland alarm drag keeps the mouse alive

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-55/S1 | Alarm window top drag strip | Pointer press on `drag-strip` | `drag-start()` → `DragApplier::press()` (`DragArm::Compositor` under a granting compositor) | The compositor owns the move (`xdg_toplevel.move`); the applier arms a zero-duration deferred `PointerExited` teardown | Compositor refuses (`CompositorMoveUnsupported`) → fallback no-op arm, no teardown, today's posture |
| US-55/S2 | Alarm window (grab state) | (no user action — the compositor never delivers `PointerUp`) | deferred `WindowEvent::PointerExited` (zero-duration `slint::Timer`, the `#1751` `teardown_runtime_drag` precedent) | The strip's synthetic grab tears down; pressed/hover clear; the window never re-enters the callback mid-press | Teardown timer never fires (window hidden first) → the hide tears the window down; the next mount starts fresh |
| US-55/S3 | Dismiss/Snooze/Cancel buttons | Pointer click on a button (e.g. Dismiss) | `dismiss(index)` → `StateCommand` via the alarm command lane | The button's click lands (the grab is gone); the command dispatches exactly once | A stray index degrades to a no-op (the `on_row` guard, unchanged) |

### US-56 — The alarm window reopens where I left it

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-56/S1 | Alarm window drag strip (delta arm) | Drag, then release | `drag-by(dx, dy)` deltas; release arms the end-of-drag capture | The live position is sent as one `UiRequest::AlarmWindowPlacementChanged` | A full/closed request inbox drops the request with a logged warn (the lane's standing posture); the config keeps the previous placement |
| US-56/S2 | Alarm window (compositor arm) | Drag via the compositor; the session ends (roster drains → the pass's hide leg) | the hide leg reads the sink's LIVE position → `UiRequest::AlarmWindowPlacementChanged` | Latest-wins debounced write of `[ui] alarm_window_placement` | The read races a teardown → the weak upgrade fails, the capture silently skips (the window is gone; nothing to persist) |
| US-56/S3 | Next session's alarm mount | (none — an alarm fires) | hand-over carries the minted placement in `UiSettings`; the first mount applies it through the sink before show | The window opens at the stored logical position | A refused/absent table (hostile values, non-winit backend `placement_available() == false`) → compositor default; never a wrong-position bug |
| US-56/S4 | Config file | Hand-edit / env override of the placement keys | figment resolve (file → env precedence, the standard hierarchy) | The next boot's hand-over mints leniently from the effective value | A decode failure falls back to the section default (`None`) — the Q15 lenient-read law |

### US-57 — An on-restart knob edit says so at the moment it lands

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-57/S1 | Settings editor row (e.g. the `reminders.sink` segment) | Commit a value | `UiRequest::SettingsSnapshotWrite` (the lane's existing commit request; the busy marker rides `pending`) | The strip shows busy; the marker lane stays unset | The busy lane refuses a second click (`RequestPending` → `Rejected`, T-38's posture, unchanged) |
| US-57/S2 | Settings status strip | (reply lands) | the write reply (`Ok(snapshot, applied_key)`) | The outcome renders `Ok` and the strip renders the deferred-application marker (typed `restart-pending` bit — one element for the whole knob family) | A non-Ok reply renders the typed refusal; the marker never arms |
| US-57/S3 | Settings status strip | Commit any other knob afterwards | the next commit's send | The marker clears with the new send (one outstanding edit's fact, never a stale banner) | Leaving Settings unmounts the strip; the next mount starts clean |

### US-58 — The sync HTTP timeouts are visible facts

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-58/S1 | Settings → Deployment facts | Open Settings (read-only journey) | the mount hand-over (`settings_facts(config)`) | The facts list carries `sync.http_connect_timeout_secs` / `sync.http_read_timeout_secs` with resolved values and the `OnRestart` fact badge | An env-override of either key renders the `env` badge beside the row (the per-key honesty overlay, unchanged machinery) |
| US-58/S2 | Deployment facts rows | (none — display-only) | — (no dispatch; pure display, R-5) | The rows are never editable from this surface (no callbacks installed) | A future editable path needs its own UX journey plan (`#1553` body law) |

### US-59 — The concentration overlay speaks the dialog grammar

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-59/S1 | ModalDialogHost mount (FocusOverlay as the body) | Open the overlay (the toggle verb — unchanged) | the focus flow open (unchanged) | The overlay renders host-chromed with the visible scrim (`scrim: true` — the 29b ruling); the walk mask arms exactly as today | The focus runtime's kiosk gate refuses the open (unchanged; no overlay on kiosk) |
| US-59/S2 | The host's scrim dismissal layer | Click the scrim outside the panel | `dismissed()` → `focus-overlay-close-requested()` (the retired backdrop's exact callback) | The overlay closes; the session keeps running (the standing posture) | A click inside the panel absorbs (the host's absorbing panel root — the §4(a) law) |
| US-59/S3 | The overlay (keyboard) | Press Escape / the toggle stroke | the existing keymap route (`FocusModeToggle` / `MenuDismiss` at the FocusMode head) | The overlay closes with zero commands | A foreign flow settles first and re-runs (the resolver's standing matrix) |

### US-60 — The full habit editor cancels with Escape back to origin

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-60/S1 | Today habit row → full habit editor | Open the editor (the `HabitEdit` verb — unchanged) | `UiEffect::HabitEdit` → `ViewState::open_habit_editor` (records the origin, `#1303`) | The editor mounts as the TaskDetail root with the habit subject; the `HabitEditor` mask context arms | A dead/vanished habit subject degrades per the standing dead-subject pass (unchanged) |
| US-60/S2 | The editor (keyboard, any field state) | Press raw Escape (or Emacs `Ctrl+g`) | `MenuDismiss` (the `HabitEditor` head binding) → the cancel funnel (`habit_edit_draft = None`, `discard_edit()`, `close_habit_editor()`) | The editor closes back to the recorded origin view; zero `StateCommand`s; an armed title/description flow discards its buffer | No recorded origin (a restored-snapshot posture) → the board-root fallback (the `close_habit_editor` law) |
| US-60/S3 | The editor's `Back` chevron | Click `Back` (or read its advertised keys) | `habit-editor-cancelled()` — the same funnel | Origin restores; the chevron's hint-keys show the dismiss binding's projection (`Esc`, Emacs also `Ctrl+g`) — never the shadowed `NavFocusBoard` family | A click during an armed flow cancels the flow first (the seam's `discard_edit`, unchanged) |
| US-60/S4 | The editor's Save affordance | (contrast case) Save with a changeset | the sparse `UpdateHabit` + close (unchanged seam) | The save path is byte-identical — the Escape grammar touches nothing on the save side | The gate's refusal renders unchanged (the save gate, unchanged) |

### US-61 — The priority flyout is stageable

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-61/S1 | Task-detail importance row (production: click; harness: the staging route) | Open the picker | the adapter's open gate (exclusivity/kiosk, unchanged) arms the open and bumps the open counter | The flyout opens (production unchanged; headless the counter-mirror delivers the edge the broken `changed` mirror missed) | Kiosk or no subject → the open refuses (the standing gate, unchanged) |
| US-61/S2 | The flyout's rows | Pick a level | the commit seam (unchanged command) | The commit dispatches; the close counter delivers the close edge; the echo re-renders from the reply | `Escape` (`CancelMove` routing) closes the open picker first (the standing arm, unchanged) |
| US-61/S3 | The R2b record | (documentation) | — | `golden_visuals.rs`'s R2b doc names the `SegmentedControl` fact and the stageable flyout; the recorded substitute golden stands | — (a record correction; no runtime surface) |
| US-61/S4 | The staging counters' close lane (the Stage-3 review's pin) | Leave the view by walk while a picker is open (`NavFocusBoard`) | no dispatch (the leaving settle closes the flag) | The leaving settle bumps the close counter — the flyout closes headless (the bare flag clear never reached Slint: the pushed-field mirror it retires was never delivered); a plain pass with no picker open (subject none, no picker) never moves the counter — the counter is an edge channel, not a tick mirror | — (the view leave is itself the dismissal) |

## 5. Interaction flows

```mermaid
flowchart TD
    START55[Pointer press on drag strip] --> ARM55[DragApplier::press]
    ARM55 -- "Compositor (Wayland, granted)" --> TEARDOWN55[Deferred PointerExited teardown]
    ARM55 -- "Delta (X11/Windows)" --> DELTA55[Delta accumulator, unchanged]
    ARM55 -- "Refused / no channel" --> NOOP55[Fallback no-op, unchanged]
    TEARDOWN55 --> CLICK55[Buttons clickable again US-55/S3]
    DELTA55 --> PERSIST56a[Release capture → AlarmWindowPlacementChanged]
    TEARDOWN55 --> HIDE56[Hide-leg capture → AlarmWindowPlacementChanged]
    PERSIST56a --> DEBOUNCE[Debounce flush: config write]
    HIDE56 --> DEBOUNCE
    DEBOUNCE --> MOUNT56[Next mount: lenient mint → sink.set_position before show]
```

```mermaid
stateDiagram-v2
    [*] --> EditorMounted: HabitEdit (origin recorded)
    EditorMounted --> EditorMounted: title/description fields (ViInsert phase)
    EditorMounted --> Cancelled: Escape / Ctrl+g (HabitEditor head)
    EditorMounted --> Cancelled: Back chevron / Cancel click
    EditorMounted --> Saved: Save (sparse UpdateHabit, unchanged)
    Cancelled --> [*]: origin view restored, zero commands
    Saved --> [*]: command dispatched, origin restored
```

```mermaid
stateDiagram-v2
    [*] --> OverlayOpen: focus toggle (unchanged)
    OverlayOpen --> OverlayOpen: walk/note/switcher inside the panel
    OverlayOpen --> Closed: scrim click (host dismissal layer)
    OverlayOpen --> Closed: Escape / toggle stroke (keymap, unchanged)
    OverlayOpen --> Closed: Stop session (unchanged verb)
    Closed --> [*]: session keeps running
```

```mermaid
flowchart TD
    EDIT57[Commit a Settings knob] --> BUSY[Strip busy]
    BUSY --> REPLY57{Write reply}
    REPLY57 -- "Ok, verdict OnRestart" --> RESTART[Ok + restart-pending marker]
    REPLY57 -- "Ok, verdict Live" --> OKONLY[Ok, no marker]
    REPLY57 -- "Err" --> REFUSED[Typed refusal, no marker]
    RESTART --> NEXT[Next commit send clears the marker]
    OKONLY --> NEXT
    REFUSED --> NEXT
```

## 6. Wiring inventory

| ID | Surface file | Widget | Callback | Adapter seam | ActionId | Commands | Row addressing | Journey steps | Test |
|---|---|---|---|---|---|---|---|---|---|
| W-1 | crates/taskboard-ui-slint/src/alarms.rs | AlarmWindow drag strip | — | DragApplier::press via the drag-start callback (the compositor arm decision) | — | — | — | US-55/S1 | alarm_window_drag_tests.rs::us55_s1_compositor_press_arms_the_teardown |
| W-2 | crates/taskboard-ui-slint/src/alarms.rs | AlarmWindow grab teardown | — | the deferred zero-duration PointerExited dispatch on the Compositor arm (the #1751 teardown_runtime_drag precedent) | — | — | — | US-55/S2 | alarm_window_drag_tests.rs::us55_s2_compositor_press_releases_the_strip_grab |
| W-3 | crates/taskboard-ui-slint/ui/alarm-window.slint | AlarmWindow row buttons | — | install_alarm_callbacks' dismiss dispatch (the on_row index-keyed seam, unchanged) | — | — | — | US-55/S3 | alarm_window_drag_tests.rs::us55_s3_click_through_dispatches_dismiss |
| W-4 | crates/taskboard-ui-slint/src/requests.rs | the alarm pass's capture points | — | the delta-release and hide-leg reads send the live sink position | — | UiRequest::AlarmWindowPlacementChanged | — | US-56/S1 | alarm_window_placement_tests.rs::us56_s1_delta_release_sends_the_live_position |
| W-5 | crates/taskboard-ui-slint/src/lib.rs | AlarmLanes (the pass) | — | the hide-leg capture reads the sink's LIVE position and sends the request | — | UiRequest::AlarmWindowPlacementChanged | — | US-56/S2 | alarm_window_placement_tests.rs::us56_s2_hide_leg_sends_the_live_position |
| W-6 | crates/taskboard-ui-slint/src/lib.rs | UiSettings hand-over | — | the first mount applies the stored placement through the sink before show | — | — | — | US-56/S3 | alarm_window_placement_tests.rs::us56_s3_mount_applies_the_stored_placement |
| W-7 | crates/taskboard-app/src/config.rs | the config's `[ui]` section | — | resolve_ui_settings mints `alarm_window_placement` leniently (the window_geometry precedent) | — | — | — | US-56/S4 | alarm_window_placement_tests.rs::us56_s4_hostile_table_degrades_to_the_compositor_default |
| W-8 | crates/taskboard-ui-slint/src/adapter/settings.rs | SettingsModel lane bit | — | the Snapshot write reply stamps the committed key's registry verdict; the send and mount legs clear it | — | — | — | US-57/S1 | batch3b_alarm_wayland_focus_polish_journeys.rs::us57_s1_commit_sends_and_arms_the_busy_strip |
| W-9 | crates/taskboard-ui-slint/ui/views/settings-view.slint | the settings status strip | — | the restart-pending bit renders the deferred-application marker beside the Ok outcome | — | — | — | US-57/S2 | batch3b_alarm_wayland_focus_polish_journeys.rs::us57_s2_on_restart_commit_marks_the_outcome |
| W-10 | crates/taskboard-ui-slint/ui/views/settings-view.slint | the settings status strip | — | the next commit's send (and a non-Ok fold) clears or never arms the marker | — | — | — | US-57/S3 | batch3b_alarm_wayland_focus_polish_journeys.rs::us57_s3_next_send_clears_the_marker |
| W-11 | crates/taskboard-app/src/ui.rs | the Settings facts inventory | — | settings_facts gains the two HTTP-timeout rows with Apply::OnRestart | — | — | — | US-58/S1 | crates/taskboard-app/src/ui.rs::us58_s1_settings_facts_lists_the_sync_http_timeouts |
| W-12 | crates/taskboard-ui-slint/ui/views/settings-view.slint | the Deployment facts rows | — | — (pure display; the rows install no callbacks — the R-5 ruling) | — | — | — | US-58/S2 | — |
| W-13 | crates/taskboard-ui-slint/ui/app-window.slint | ModalDialogHost (FocusOverlay body) | — | — (no adapter change; the focus flow's open/close machinery is untouched) | — | — | — | US-59/S1 | batch3b_alarm_wayland_focus_polish_journeys.rs::us59_s1_overlay_mounts_on_the_host_with_the_scrim |
| W-14 | crates/taskboard-ui-slint/ui/widgets/modal-dialog-host.slint | the host's dismissal layer | focus-overlay-close-requested | the host's kind:confirm arm routes it (the retired backdrop's exact callback) | — | — | — | US-59/S2 | batch3b_alarm_wayland_focus_polish_journeys.rs::us59_s2_scrim_click_closes_the_overlay |
| W-15 | crates/taskboard-ui-slint/src/adapter/effects.rs | the MenuBack ladder's FocusMode arm | — | the standing close leg (close_focus_mode, zero commands) — unchanged, re-proven | — | ActionId::MenuDismiss | — | US-59/S3 | batch3b_alarm_wayland_focus_polish_journeys.rs::us59_s3_escape_closes_the_overlay_with_zero_commands |
| W-16 | crates/taskboard-ui-slint/src/view_state.rs | the habit editor mount | — | ViewState::open_habit_editor records the origin (the #1303 law) — unchanged | — | — | — | US-60/S1 | batch3b_alarm_wayland_focus_polish_journeys.rs::us60_s1_editor_mounts_over_the_recorded_origin |
| W-17 | crates/taskboard-ui-slint/src/keyscope.rs | the HabitEditor mask context | — | the shell mirror arms the head while the editor is mounted; MenuDismiss resolves at the head | — | ActionId::MenuDismiss | — | US-60/S2 | batch3b_alarm_wayland_focus_polish_journeys.rs::us60_s2_escape_cancels_back_to_origin_with_zero_commands |
| W-18 | crates/taskboard-ui-slint/src/adapter/effects.rs | the MenuBack ladder's HabitEditor arm | habit-editor-cancelled | the effect arm and the seam share the one extracted cancel funnel | — | — | — | US-60/S3 | batch3b_alarm_wayland_focus_polish_journeys.rs::us60_s3_chevron_click_escape_and_ctrl_g_share_one_funnel |
| W-19 | crates/taskboard-ui-slint/src/models.rs | the nav-back hint projection | — | the hint projects the dismiss binding's display while the editor is mounted (the #1724 shadow-aware projection) | — | ActionId::MenuDismiss | — | US-60/S3 | batch3b_alarm_wayland_focus_polish_journeys.rs::us60_s3_back_chevron_hint_advertises_the_dismiss_binding |
| W-20 | crates/taskboard-ui-slint/ui/views/task-view.slint | the editor's Save affordance | habit-save-clicked | the standing sparse UpdateHabit close (unchanged; the contrast leg) | — | StateCommand::UpdateHabit | — | US-60/S4 | batch3b_alarm_wayland_focus_polish_journeys.rs::us60_s4_save_path_unregressed |
| W-21 | crates/taskboard-ui-slint/ui/views/task-view.slint | the importance Dropdown | — | the adapter's open gate arms the open and bumps the staging counter; the counter mirror invokes the field's open-requested arms (the DropdownLadder counter idiom) | — | — | — | US-61/S1 | batch3b_alarm_wayland_focus_polish_journeys.rs::us61_s1_staged_open_opens_the_flyout_headless |
| W-22 | crates/taskboard-ui-slint/ui/views/task-view.slint | the priority flyout rows | priority-slot-clicked | the standing commit seam; the close counter delivers the close edge | — | — | — | US-61/S2 | batch3b_alarm_wayland_focus_polish_journeys.rs::us61_s2_pick_commits_and_closes |
| W-23 | crates/taskboard-ui-slint/tests/journeys/golden_visuals.rs | the R2b doc record | — | — (documentation only: the record names the SegmentedControl fact and the stageable flyout) | — | — | — | US-61/S3 | golden_visuals.rs::the_recur_detach_strip_golden_holds |
| W-24 | crates/taskboard-ui-slint/src/adapter/walk.rs | the leaving settle's close shot | — | `settle_flows_on_leaving` bumps the close counter through the shared bump helper when a picker was actually open; the refresh pass's subject-death guard and the labels-open arm take-and-guard the same edge (a plain pass never moves the counter) | — | — | — | US-61/S4 | batch3b_alarm_wayland_focus_polish_journeys.rs::us61_s4_leaving_the_view_closes_through_the_counter_and_plain_passes_stay_silent |

Steps W-12 (US-58/S2) and W-23 (US-61/S3) are display-only /
documentation steps carrying no runtime surface:

  waive-unnominated: US-58/S2: display-only fact row, no runtime surface; the row's existence is US-58/S1's evidence

  bound-test: US-61/S3 -> crates/taskboard-ui-slint/tests/journeys/golden_visuals.rs::the_recur_detach_strip_golden_holds
  (AMENDED 2026-12-21, #2063: the m1b plan's `us61_s3_status_panel_reports_the_audio_posture`
  fn shares the us61 band, so the bare-token ambient scan finds one candidate and the
  waiver can no longer fire (waivers sit below ambient hits, docs/ux_planning.org §2.3);
  the step binds to the fn whose doc comment IS the R2b record the step cites.)

Rows with `—` in Commands are presentation, observation, or staging
wiring: no `StateCommand` exists anywhere in the batch except the
pre-existing `StateCommand::UpdateHabit` (W-20), and the only new
`UiRequest` is the placement persist (W-4/W-5). The dismissal verbs
(W-15, W-17) deliberately commit nothing (the destructive-role
dismissal law).

## 7. Command-contract delta

| Kind | Name | Payload sketch | Journeys |
|---|---|---|---|
| UiRequest | `AlarmWindowPlacementChanged` | `{ placement: AlarmPlacement }` — the typed minted (x, y) logical position newtype (the `WindowGeometry` A1 pattern); debounced latest-wins app-side | US-56/S1, US-56/S2 |
| UiRequest | (none for `#819`) | the committed knob's dotted key rides the adapter's existing `PendingKind::Snapshot(Field)` attribution at settle time (internal seam data — the wire reply `SettingsSnapshot` is unchanged; the registry verdict comes from the reply's own `applies` map) | US-57/S2 |
| UiRequest | `SettingsSnapshot` (payload extension, existing variant) | unchanged at rest — the facts list gains the two HTTP-timeout rows app-side (`settings_facts`) | US-58/S1 |
| ActionId | (none new) | the dismiss verb reuses `ActionId::MenuDismiss` (the `HabitHistory`/`UndoPicker` precedent); no new `StateCommand` anywhere in the batch — every mutation in the batch rides existing commands or commits nothing | US-60/S2, US-59/S3 |

Non-table contract notes: `ContextId::HabitEditor` (new mask context,
`actions.rs` — the `HabitHistory` twin) and the priority-pickers'
staging counter global are neither `StateCommand`s, `UiRequest`s, nor
`ActionId`s; they are listed here because §7 is the derivation hinge.
The keymap preset rows they imply (`(MenuDismiss, ContextId::HabitEditor,
&["Escape"])` across the three presets, plus `(MenuDismiss,
ContextId::HabitEditor, &["Ctrl+g"])` in Emacs — the `HabitHistory`
rows' exact twins) update
`structural__keymap_snapshots__resolved_preset_keymaps.snap` only
(the batch 2a/2b precedent: `registry.snap` untouched).

## 8. Verification plan

- **Journey tests** (step-ID-named; new per-plan file
  `crates/taskboard-ui-slint/tests/journeys/batch3b_alarm_wayland_focus_polish_journeys.rs`):
  `us59_s2_scrim_click_closes_the_overlay`,
  `us59_s3_escape_closes_the_overlay_with_zero_commands`,
  `us60_s2_escape_cancels_back_to_origin_with_zero_commands`,
  `us60_s2_insert_phase_escape_still_cancels`,
  `us60_s3_chevron_click_escape_and_ctrl_g_share_one_funnel`,
  `us60_s3_back_chevron_hint_advertises_the_dismiss_binding`,
  `us61_s1_staged_open_opens_the_flyout_headless`,
  `us61_s2_pick_commits_and_closes`,
  `us61_s4_leaving_the_view_closes_through_the_counter_and_plain_passes_stay_silent`.
- **Seam / probe tests** (existing homes extended):
  `crates/taskboard-ui-slint/tests/probes/alarm_window_drag_tests.rs`
  (US-55's three arms + the teardown + click-through + the placement
  capture/mount seams; US-56/S1), new
  `crates/taskboard-ui-slint/tests/probes/alarm_window_placement_tests.rs`
  (US-56 config round-trip, lenient mint, debounced persist lane),
  `crates/taskboard-ui-slint/tests/journeys/settings_surface_journeys.rs`
  (US-57 strip marker), `crates/taskboard-app/src/ui.rs` unit tests
  (US-57 reply verdict stamp seam; US-58 fact rows),
  `crates/taskboard-ui-slint/tests/inventory/modal_dismiss_reachability.rs`
  (US-59 FocusMode re-proves green, ledgers stay `&[]`; US-60
  HabitEditor enrolled: scope-head + preset bindings + raw-stroke
  harness probe + the Emacs `Ctrl+g` leg).
- **Fold/presentation tests**: the placement mint's typed refusal
  (`None` on hostile tables), the `restart-pending` bit's set/clear
  folds (enum/flag assertions only — no strip text), the hint model's
  projection fold (`first_binding_display(MenuDismiss, chain)` non-empty
  while mounted; the `NavFocusBoard` projection absent — typed facts,
  never label text).
- **Kiosk gates**: the habit editor never mounts on kiosk (the belt);
  the focus overlay never mounts on kiosk; the Settings rows render
  display-only; the alarm window is desktop-only — each gate re-proven
  by the standing mount-refusal tests, no new kiosk surface.
- **Golden/regen expectations**: exactly two PNGs change —
  `focus-overlay-1.0-1000.png` and `focus-overlay-light-1.0-1000.png`
  (the scrim appears behind the overlay; re-bless with
  `TASKBOARD_REGEN_GOLDENS=1` and amend the two manifest `state` lines
  to name the host-mounted scrimmed overlay). No other golden changes:
  the hint-keys render only in hover tooltips (never in static
  captures), and the batch touches no other painted chrome.
- **Manual**: the Wayland drag-click recovery (US-55) on a real
  compositor (the probe proves the seam; a human confirms the feel of
  the post-drag click on sway/GNOME); the persisted placement across a
  real restart (US-56) including the unplugged-monitor fallback
  posture; the scrim's visual weight over the overlay at both palettes
  (US-59) — judged at the stage-3 walkthrough.

## 9. Definition of done

- [ ] `scripts/ux-coverage.sh .artifacts/plans/2026-12-03-batch3b-alarm-wayland-focus-polish-ux-plan.md --gate` exits 0
- [ ] Every P1 story's journey completes end-to-end including escapes
- [ ] Walkthrough protocol executed at stage 3; findings resolved or homed
- [ ] All matrix absences carry rulings; census updated
  (`docs/ux-surface-census.org`: the habit-editor cancel note, the
  Settings fact rows, the alarm placement fact, the overlay-host note)
- [ ] Non-goals filed as backlog issues (already homed: `#1768`,
  `#1406`'s residual decisions stay on the issue; `#1553`'s editable
  path stays on the issue)
