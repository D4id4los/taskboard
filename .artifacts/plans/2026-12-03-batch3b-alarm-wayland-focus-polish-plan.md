# [Plan] Design Batch 3b — Alarm, Wayland, Focus & Settings Polish
  (`feat/ui-batch3b-alarm-wayland-focus-polish`)

- **Date**: 2026-12-03
- **Kind**: TDD-first Stage 2 implementation plan for Operator-Accepted
  Design Batch 3b (rulings 24a `#819`, 25a `#1321`, 27a `#1553`, 28a
  `#1397`, 29b `#1406`) plus the two filed items actionable as filed
  (`#1767` bug p2, `#1780` backlog).
- **Origin**: Accepted UX journey plan
  `.artifacts/plans/2026-12-03-batch3b-alarm-wayland-focus-polish-ux-plan.md`
  (US-55–US-61, W-1–W-23, R-1–R-12; the ruling-letter readings for 24a
  and 28a are recorded in its §1 and restated in §0 below).
- **Status**: READY — written against `HEAD` (`6f059be7`) in worktree
  `../taskboard-WT-feat-ui-batch3b-alarm-wayland-focus-polish`.
- **Branch**: `feat/ui-batch3b-alarm-wayland-focus-polish` (up to date
  with `origin/main`).

## 0. Key Architectural Confirmations

1. **Ruling readings carried from the UX plan §1** (dispatcher
   check-points): 24a keeps `OnRestart` semantics and ties the deferred
   fact to the edit's outcome moment (the Live conversion stays on
   `#1768`); 28a is the issue's first direction (counter-mirror
   stageability for the priority flyouts + the R2b record correction).
   If the operator's 28a meant the second direction, only chunk 7
   shrinks (drop `us61_s1`/`us61_s2` and the staging global; keep the
   R2b record fix).
2. **Zero domain changes**: every chunk lives in `taskboard-ui-slint`
   and `taskboard-app`. No `StateCommand` delta (the only command the
   batch touches is the pre-existing `StateCommand::UpdateHabit`),
   no SQLite migration, no sync wire section. The single new
   `UiRequest` is `AlarmWindowPlacementChanged` (`#1321`); the single
   new keymap context is `ContextId::HabitEditor` (`#1780`).
3. **`#1767` fix shape** (verified against `alarms.rs:212-227` and the
   `#1751` precedent at `adapter/interpret.rs:1685-1698`): under
   Wayland, `DragApplier::press` returns `DragArm::Compositor` and the
   compositor never delivers the matching `PointerUp` — Slint's
   `WindowInner` keeps the strip's `TouchArea` as the active mouse
   grabber, so every later click dies. The fix dispatches
   `slint::platform::WindowEvent::PointerExited` on the alarm window
   through a zero-duration single-shot `slint::Timer` (the
   `teardown_runtime_drag` mechanics verbatim): the runtime tears the
   in-flight drag down and the `TouchArea` Exit arm clears
   pressed/hover. Only the `Compositor` arm tears down — the delta and
   fallback arms keep today's byte-identical posture (a real `PointerUp`
   arrives there). No `.slint` behavioral change: the strip has no
   `dragging` state of its own (`strip-ta.pressed` is the only pressed
   read, `alarm-window.slint:109,126,134`), and `PointerExited` clears
   it. Two typed probe mirrors are added (the `#1023` typed-mirror law,
   the `selected-row-width` precedent): `strip-grabbed` and the
   dismiss button's absolute position, both written by their own
   elements from their own geometry.
4. **`#1321` shape** (the `ui.window_geometry` precedent, `#412`):
   placement is a two-f32 logical position — a hand-rolled A1 newtype
   `AlarmPlacement` (private fields, fallible `::new(f32, f32) -> Self`?
   no — fallible `try_new(x, y, scale-free)` minting, no derives beyond
   `Copy`; deliberate leniency documented at the type: absurd magnitudes
   refuse, the compositor-default fallback is the caller's `None` arm),
   carried on `UiSettings` (`lib.rs:98`), applied at the first alarm
   mount through the placement sink (never a direct window write — the
   `placement_available()` gate keeps non-winit backends structurally
   inert), persisted through a NEW debounced `UiRequest` lane (the
   `WindowGeometryChanged` twin at `ui_requests.rs:251,275`) writing
   `[ui] alarm_window_placement { x, y }`. Capture points: the delta
   arm's strip release and the pass's hide leg (the compositor arm has
   no client-side end event — the hide read of the LIVE sink position
   is the only honest capture; the trap-3 law "never a cached origin"
   holds at both points). Env override `TASKBOARD_UI__ALARM_WINDOW_PLACEMENT__X/Y`
   comes free with the figment hierarchy.
5. **`#819` shape** (zero per-variant elements, zero wire delta):
   every knob commit is its own `UiRequest` variant
   (`SetReminderSink`, `SetFocusEnabled`, …, `requests.rs:906-998`),
   each replying `Result<SettingsSnapshot, _>`, and the adapter's
   `PendingKind::Snapshot(Field)` attribution (`adapter/replies.rs:82+`)
   already names the lane field at settle time. The settle arm
   (`adapter/settings.rs:112-134`) reads the committed key from that
   attribution (a `Field → dotted key` mapping beside
   `GeneralField::key()`, `adapter/settings_vm.rs:280-295`), looks the
   key's registry verdict up in the reply's own `snapshot.applies`, and
   stamps ONE new typed lane bit `SettingsModel.restart-pending`
   (`settings-view.slint`); the status strip
   (`settings-view.slint:731-754`) renders the existing `Badge` beside
   the outcome while the bit is set. The send seam and the mount push
   clear it; a non-Ok fold never arms it. No `UiRequest` changes, no
   new Rust-side text constants (the marker is the existing `Badge`
   primitive's short word, slint-side — the mutation lane gains
   nothing).
6. **`#1406` shape** (ruling 29b = the deliberate scrim gain):
   `ModalDialogHost.scrim` already landed (PR #1778,
   `modal-dialog-host.slint:126`). The migration retires
   `app-window.slint:2267-2271` (`focus-overlay-backdrop := TouchArea`)
   and the free-positioned mount (`app-window.slint:2272-2288`),
   mounting `ModalDialogHost { open: true; scrim: true; kind: confirm;
   title: "Concentration"; viewport-floor: status.y; walk-stops: 1;
   dismissed => root.focus-overlay-close-requested(); }` with
   `FocusOverlay` as the body child. Geometry: the host's panel law
   (`modal-dialog-host.slint:225-235`) is the same max/min shape as the
   bespoke mount's x/y/width expressions (`app-window.slint:2273-2277`)
   with `viewport-floor = status.y` — pixel-equal placement for free.
   Width: `body-preferred-width: Theme.dialog-max-width` makes the
   host's `max(body-preferred, dialog-min)` term collapse to the old
   `min(width - 2·space-2, dialog-max-width)` law. The composition
   drops ONLY its visual shell (`focus-overlay.slint:57-61`:
   background/radius/border/shadow — the host panel paints the same
   tokens) and shrinks its inner padding `space-3 → space-1` so the
   host's `space-2` body padding composes back to today's `space-3`
   inset; its focus ritual (`focus-overlay.slint:28-38`:
   `MaskWalkFacts.extent = 1` + `stop-focus.focus()`) and all
   callbacks stay verbatim — the host's `walk-stops: 1` arm is
   idempotent with the composition's own. Escape keeps routing through
   the root capture layer (the host carries no key handlers — the G
   catalogue law), so `modal_dismiss_reachability.rs`'s FocusMode
   enrollment passes unchanged and all three ledgers stay `&[]`.
7. **`#1780` shape** — WHY the mask context, not the `#1208` funnel
   twin: the pause editor needed the `keyscope` funnel
   (`habit_pause_dismisses`, `keyscope.rs:338`) because it is an inline
   band with NO mask context and its date field holds the insert phase
   ("the resolver never sees the stroke from this surface"). The FULL
   habit editor can have a mask context — the `habit_history` shape
   (`scope_stack`, `keyscope.rs:151-159` returns
   `[HabitHistory, ViInsert, Global]` ahead of the mode branch, so the
   head binding resolves EVEN in the insert phase). The mask buys the
   Back chevron hint for free: hints project through
   `Keymap::first_binding_display` (`models.rs:1931-1956`) — a funnel
   arm has nothing to project, and retiring the hint would leave the
   chevron un-advertised (the issue names the wrong advertisement, not
   the absence of one). `ContextId::HabitEditor` arms from a new
   `shell.habit_editor` mirror set in `sync_view_context`
   (`adapter/sync.rs:1747`) reading `view_state.subject_habit().is_some()`
   on the `TaskDetail` root — the `habit_history` mirror's exact twin
   (`adapter/sync.rs:1793-1797`). The dismissal routes
   `ActionId::MenuDismiss → UiEffect::MenuBack` (router.rs:1588,
   unchanged) through a NEW `MenuBack` ladder arm (the `habit_quota`
   arm's twin, `adapter/effects.rs:223-226`) calling the cancel funnel
   extracted from the `habit-editor-cancelled` seam body
   (`adapter/seams/habit.rs:669-681`) so click ≡ Escape ≡ `Ctrl+g` is
   one path. `TaskDetail`-for-TASKS keeps Global `Escape =
   TaskMoveCancel` byte-identical (the mask arms only while
   `subject_habit` holds; nothing else in the editor's key vocabulary
   changes — the section openers are `ContextId::Today` rows and the
   fields ride `ViInsert` + the printable monopoly as before).
8. **`#1397` shape** (the counter idiom, the recorded precedent):
   `DropdownLadder.moves` (`dropdown.slint:147-151`) exists because "a
   global counter survives the backend's unreliable `changed`
   mirroring". The task-detail flyouts' open edge rides the pushed
   struct-field mirror (`task-view.slint:1315-1330`) which the headless
   backend does not deliver (the `golden_visuals.rs:3140-3151` record).
   A new global `PriorityPickerFacts { open-nonce: int, close-nonce:
   int }` is bumped by the adapter beside the existing
   `TaskModel.importance_open`/`urgency_open` writes (arming and the
   commit's close); the slint mirrors watch the nonces' `changed` and
   invoke the same `open-requested()` / `close-settling()` functions.
   Production behavior is unchanged (the flags stay authoritative; the
   counters are a delivery channel, not a second truth). The R2b record
   (`golden_visuals.rs:3140-3151`) is corrected: the recur picker is a
   `SegmentedControl`, the substitute golden stands, and the flyout is
   now stageable.
9. **`#1553` shape**: two `settings_facts` rows
   (`crates/taskboard-app/src/ui.rs:557-668`) —
   `("sync.http_connect_timeout_secs", value, Apply::OnRestart)` and
   `("sync.http_read_timeout_secs", value, Apply::OnRestart)` after the
   `ipc.client_read_timeout_secs` row (the resolution-deadline family
   groups together); `OnRestart` because "a client is built once at
   boot" (the issue's own semantics, the `fact()` helper
   `ui.rs:673-679`). No `settings_apply_registry` entry (the registry
   is the EDITABLE lattice; the rows are read-only facts — the registry
   test's drift check is unaffected).
10. **PR granularity**: ONE PR (AGENTS §8 default — one coherent
    batch), six clean standalone commits as below. `#1406`'s golden
    re-bless rides commit 5; `#1780`'s snapshot refresh rides commit 6.

## 1. Commit Breakdown & Exact File Touch List

### Commit 1: `fix(ui): release the alarm strip grab after a Wayland compositor move (#1767)`

- `crates/taskboard-ui-slint/src/alarms.rs`:
  - `install_alarm_callbacks`' drag block (`alarms.rs:370-385`): hold
    an `Rc<slint::Timer>` beside the applier `Rc` (the adapter's
    `drag_teardown_timer` field precedent — a dropped `Timer` never
    fires); in the `on_drag_start` closure, when
    `press()` returns `DragArm::Compositor`, start the timer
    (`TimerMode::SingleShot`, `Duration::ZERO`) with the same weak
    handle: `weak.upgrade()` →
    `window.window().dispatch_event(slint::platform::WindowEvent::PointerExited)`.
    Doc comment names `#1767` and the `teardown_runtime_drag`
    precedent (`adapter/interpret.rs:1676-1698`).
  - `DragApplier` itself is UNTOUCHED (the arm decision stays pure;
    the teardown is the wiring layer's concern — the seam/probe split
    the file already documents).
- `crates/taskboard-ui-slint/ui/alarm-window.slint`:
  - Two typed probe mirrors (the W-4/`#1023` law — each written by its
    own element from its own geometry):
    `out property <bool> strip-grabbed: strip-ta.pressed;` at the root
    (the strip's own pressed state), and
    `out property <length> dismiss-btn-x; out property <length>
    dismiss-btn-y;` written by the first row's Dismiss `IconButton`
    (`alarm-window.slint:196-201`) via
    `changed width`/`changed height`-style self-writes of its
    `absolute-position`/size (the `selected-row-width` mirror's
    `init` + `changed` twin at `alarm-window.slint:184-193`).
- `crates/taskboard-ui-slint/tests/probes/alarm_window_drag_tests.rs`
  (the suite's header comment updated to name the third posture):
  - `us55_s1_compositor_press_arms_the_teardown`: mount `AlarmWindow`
    via the golden-visuals host pattern (`AlarmWindow::new()` +
    `install_alarm_callbacks` with the `FakeSink` granted + a commands
    mpsc + empty rows), `dispatch_event(PointerPressed)` at the strip's
    mid-point, assert `get_strip_grabbed()`; fake compositor refusing
    + delta arms assert NO teardown dispatch (the `strip-grabbed`
    stays until a real release — the synthetic `PointerReleased` clears
    it as today).
  - `us55_s2_compositor_press_releases_the_strip_grab`: press →
    `advance_time(0)` (the zero-duration timer fires) →
    `!get_strip_grabbed()`.
  - `us55_s3_click_through_dispatches_dismiss`: after the teardown,
    `dispatch_event(PointerPressed{position: (dismiss-btn-x +
    dismiss-btn-y mirror), button: Left})` + `PointerReleased` → the
    commands channel received exactly one dismiss command (the
    `presentation::alarm_command` typed variant, `matches!`).
- Gate: `scripts/memory-gate.sh cargo nextest -p taskboard-ui-slint
  alarm_window_drag`.

### Commit 2: `feat(ui): persist the alarm window's dragged placement (#1321)`

- `crates/taskboard-ui-slint/src/alarms.rs`:
  - New `pub struct AlarmPlacement` (A1: private `x: f32, y: f32`;
    `pub fn try_new(x: f32, y: f32) -> Option<Self>` refusing
    non-finite and `|v| > 1e6` (documented leniency: a value beyond any
    real desktop span is a corrupt table, not a position); `pub const
    fn x()/y() -> f32`; `Copy`).
  - `AlarmLanes` gains `placement: Option<AlarmPlacement>` and
    `placement_sent: std::cell::Cell<bool>` (the apply-once latch: the
    stored position applies at the FIRST mount only — a later pass
    never re-teleports a dragged window).
  - `run_alarm_pass` (`alarms.rs:24-94`): at the lazy-build success
    arm (`alarms.rs:47-50`), before `window.show()` — if
    `lanes.placement` is `Some` and `!placement_sent.get()`:
    `AlarmWindowSink { weak }.set_position(...)` guarded by
    `placement_available()` (the sink trait is the only position
    channel; non-winit stays inert), then set the latch. At the hide
    leg (`alarms.rs:87-92`) and through a NEW `on_drag_end` seam
    invoked by the strip's release: read
    `AlarmWindowSink::position()` and
    `try_send(UiRequest::AlarmWindowPlacementChanged { placement })`
    (a full/closed inbox logs the drop — the lane's standing posture).
    The capture reads the LIVE sink position, never a cached value.
- `crates/taskboard-ui-slint/ui/alarm-window.slint`: callback
  `drag-end()` declared; the strip's `strip-ta.pointer-event` gains the
  `PointerEventKind.up` arm invoking `root.drag-end()` (the delta arm's
  release point; the compositor arm's release never arrives — its
  capture is the hide leg).
- `crates/taskboard-ui-slint/src/requests.rs` (~`requests.rs:745`, the
  `WindowGeometryChanged` twin):
  `AlarmWindowPlacementChanged { placement: crate::alarms::AlarmPlacement }`.
- `crates/taskboard-ui-slint/src/lib.rs`: `UiSettings` gains
  `pub alarm_window_placement: Option<crate::alarms::AlarmPlacement>`
  (default `None`); `AlarmLanes` construction seeds it; the mount
  plumbing threads the requests sender into the lanes (the `commands`
  field's twin).
- `crates/taskboard-app/src/config.rs` (`UiSection`, `config.rs:735`
  region): `#[serde(default, skip_serializing_if = "Option::is_none")]
  pub alarm_window_placement: Option<AlarmWindowPlacementTable>`; the
  raw table struct `{ x: f64, y: f64 }` (the `WindowGeometryTable`
  shape's two-field twin, `config.rs:746`). Round-trip test with
  negative coordinates beside `config.rs:2984`.
- `crates/taskboard-app/src/ui.rs` (`resolve_ui_settings`): mint
  leniently — a present table with out-of-range/non-finite values
  hands `None` (the `resolve_mints_the_window_geometry_leniently` test
  twin at `ui.rs:1500`).
- `crates/taskboard-app/src/ui_requests.rs`: a third debounced slot
  `pending_alarm_placement: Option<AlarmPlacementTable>`; the match
  arms at `ui_requests.rs:251/275` gain the variant (latest wins);
  `flush` (`ui_requests.rs:285-302` region) merges it into the config
  before write (the geometry merge's twin); the `ui_requests.rs:505`
  exhaustiveness arm gains the variant. Test: the lane debounces a
  burst to one write with the last value (the geometry lane's test
  twin at `ui_requests.rs:3554`).
- Tests: new
  `crates/taskboard-ui-slint/tests/probes/alarm_window_placement_tests.rs`
  (`us56_s1_delta_release_sends_the_live_position`,
  `us56_s2_hide_leg_sends_the_live_position`,
  `us56_s3_mount_applies_the_stored_placement` — FakeSink records the
  mount-time `set_position`,
  `us56_s4_hostile_table_degrades_to_the_compositor_default` — the
  mint refuses; the app-crate tests live in `config.rs`/`ui.rs` as
  named twins).

### Commit 3: `feat(ui): on-restart knob commits mark the outcome (#819)`

- `crates/taskboard-ui-slint/src/adapter/settings_vm.rs`: a
  `Field → dotted key` mapping (a `pub(in crate::adapter) fn
  dotted_key(self) -> &'static str` on `requests::Field` beside
  `GeneralField::key()`, `settings_vm.rs:280-295` — the same keys the
  registry and `snapshot.applies` use, including the choice fields'
  keys: `reminders.enabled`, `reminders.sink`, `focus.enabled`,
  `focus.chain`, `focus.notify`, `files_sync.enabled`).
- `crates/taskboard-ui-slint/src/adapter/settings.rs`:
  - The settle loop's `PendingReply::Snapshot` Ok arm
    (`settings.rs:112-134`; the enum at `adapter/replies.rs:24`,
    send sites `settings.rs:1841, 2190, 2247, 2300, …` stay UNTOUCHED):
    read the committing field from the still-held
    `self.settings.pending` attribution
    (`PendingKind::Snapshot(Field)` — cleared only after the match,
    `settings.rs:185`), map it to the dotted key, and stamp
    `restart_pending = snapshot.applies.get(key)
    .is_some_and(|a| a.apply == SectionApply::OnRestart)` onto the VM;
    a non-Ok arm clears it.
  - The `SettingsVm` gains `restart_pending: bool` (default false,
    `settings_vm.rs:54-151`).
  - The send seams (`settings_vm.rs::send`, `settings_vm.rs:162-178`):
    clear `restart_pending` on every send (one outstanding edit's fact).
  - The push (`settings.rs:909-915` region): mirror the bit onto
    `SettingsModel.restart-pending`.
- `crates/taskboard-ui-slint/ui/views/settings-view.slint`:
  - `in-out property <bool> restart-pending: false;` on SettingsModel
    (beside `reload-lane-state`, `settings-view.slint:362-364`).
  - The status line (`settings-view.slint:731-754`): after
    `status-text`, `if SettingsModel.restart-pending &&
    SettingsModel.last-outcome == SettingsOutcome.ok:` the existing
    `Badge` primitive with the standing `restart` word (the facts-row
    badge's own word, `settings-view.slint:1989-1994`) in
    `Tone.info` — one element, the whole knob family, slint-side text
    only.
- Tests: `settings_surface_journeys.rs` gains
  `us57_s1_commit_sends_and_arms_the_busy_strip`,
  `us57_s2_on_restart_commit_marks_the_outcome` (commit
  `reminders.sink` via the segment seam → the reply → the strip's
  typed facts read `restart-pending` true with outcome ok),
  `us57_s3_next_send_clears_the_marker` (a live knob commit clears);
  an adapter unit test pins the verdict fold (`OnRestart` key stamps,
  `Live` key never, non-Ok never, send clears).

### Commit 4: `feat(app): surface the sync HTTP timeouts as settings facts (#1553)`

- `crates/taskboard-app/src/ui.rs` (`settings_facts`,
  `ui.rs:557-668`): after the `ipc.client_read_timeout_secs` row
  (`ui.rs:634-641`), two rows:
  `fact("sync.http_connect_timeout_secs",
  config.sync.http_connect_timeout_secs.to_string(), Apply::OnRestart)`
  and the read-timeout twin (the fields land at `config.rs:536,541`).
- Tests (`ui.rs` unit module): 
  `us58_s1_settings_facts_lists_the_sync_http_timeouts` — the facts
  vec carries both keys with the resolved values and
  `SectionApply::OnRestart`; the existing facts-inventory test
  (`ui.rs:1078-1145` region — the registry/facts drift assertions)
  updated for the two new keys.
- Census: `docs/ux-surface-census.org` — amend the settings slice with
  the two read-only rows (display-only cells, `#1553` authority).

### Commit 5: `refactor(ui): mount FocusOverlay on ModalDialogHost with the scrim (#1406)`

- `crates/taskboard-ui-slint/ui/app-window.slint`:
  - Delete the `focus-overlay-backdrop := TouchArea` site
    (`app-window.slint:2267-2271`).
  - Replace the free mount (`app-window.slint:2272-2288`) with:
    `if (root.focus-overlay-open): ModalDialogHost { open: true;
    title: "Concentration"; scrim: true; kind: DialogKind.confirm;
    body-preferred-width: Theme.dialog-max-width; walk-stops: 1;
    viewport-floor: status.y; dismissed =>
    root.focus-overlay-close-requested(); FocusOverlay { phase-text:
    …; remaining-text: …; task-title: …; rows: …; selected-index: …;
    note-initial-text: …; note-edited(…); note-accepted();
    switcher-activated(…); stop-clicked(); } }` (every binding carried
    over verbatim from the old site; `FocusOverlay` fills the host's
    body slot — no width/x/y of its own).
- `crates/taskboard-ui-slint/ui/compositions/focus-overlay.slint`:
  - Drop the visual shell (`focus-overlay.slint:57-61`:
    background/border-radius/border-width/border-color/drop-shadow-blur
    — the host panel paints the identical tokens;
    `focus-overlay.slint:9-10`'s "the app-window mounts the scrim"
    comment updated to the host law).
  - The inner `VerticalLayout` padding `Theme.space-3 → Theme.space-1`
    (`focus-overlay.slint:64`) — the host's `space-2` body padding
    composes back to today's `space-3` inset (the recorded
    space-fact in the commit body).
  - The `init`/`changed watch-mask-nonce` focus ritual
    (`focus-overlay.slint:28-38`) STAYS (the walk clamp + stop-focus
    grab are behavior, not chrome; the host's `walk-stops: 1` arm is
    idempotent: both write `extent = 1, cursor = 0`).
- Structural inventory updates:
  - `tests/inventory/widget_policy_inventory.rs`: AppWindow
    `TouchArea {` 7 → 6 (`widget_policy_inventory.rs:93`, doc row
    `:46` gains "#1406 retired `focus-overlay-backdrop` onto
    `ModalDialogHost`"); `compositions/focus-overlay.slint` rows
    (`widget_policy_inventory.rs:107-110`) unchanged (the composition
    keeps 2 `TouchArea {` — stop + row touch — 1 `key-pressed`,
    1 `FocusScope {`; its `visible:` count unchanged).
  - `tests/journeys/focus_coverage.rs`: the vocabulary tuple
    `("TouchArea:AppWindow::focus-overlay-backdrop", …)`
    (`focus_coverage.rs:122-125`) removed; the
    `focus_overlay_has_no_pointer_only_controls` exemption list drops
    the entry (`focus_coverage.rs:1758-1766` → `&[]` — the scan now
    sees the host's `ModalDialogHost::dismissal`, already in the
    vocabulary at `focus_coverage.rs:114-118`).
  - `tests/inventory/modal_dismiss_reachability.rs`: UNTOUCHED —
    `FocusMode` stays enrolled with ledgers `&[]`
    (`modal_dismiss_reachability.rs:224,229,233`).
- Goldens: re-bless with
  `TASKBOARD_REGEN_GOLDENS=1 scripts/memory-gate.sh cargo nextest -p
  taskboard-ui-slint the_ -- --ignored` (the golden pass's established
  invocation; ONLY these two PNGs change):
  `crates/taskboard-ui-slint/tests/goldens/focus-overlay-1.0-1000.png`
  and `focus-overlay-light-1.0-1000.png` — the scrim appears behind
  the panel. `tests/goldens/manifest.toml` `state` lines for both
  entries (`manifest.toml:64-67,430-433`) amended to name the
  host-mounted scrimmed overlay. Diff-review the PNGs before staging
  (the regen guard's law).
- Tests: `batch3b_alarm_wayland_focus_polish_journeys.rs` (new file,
  commit 5 creates it):
  `us59_s1_overlay_mounts_on_the_host_with_the_scrim` (the host's
  `scrim-color` observation seam reads `Theme.scrim` while open — the
  typed seam, never pixels),
  `us59_s2_scrim_click_closes_the_overlay` (synthesized click on the
  scrim area → `focus-overlay-close-requested` fired → zero commands),
  `us59_s3_escape_closes_the_overlay_with_zero_commands` (the standing
  reachability, re-proven on the new mount).

### Commit 6: `feat(ui): the full habit editor cancels with Escape back to origin (#1780)`

- `crates/taskboard-ui-slint/src/actions.rs`: `ContextId::HabitEditor`
  (after `HabitQuota`, `actions.rs` enum ~line 86) with the `HabitQuota`
  doc's twin; the ContextId display/slug match arm gains the variant.
- `crates/taskboard-ui-slint/src/keymap/presets.rs`: after the
  `HabitQuota` rows (`presets.rs:440,456`) in each preset table —
  `(ActionId::MenuDismiss, ContextId::HabitEditor, &["Escape"])` in
  Standard/Emacs/Vi and `(ActionId::MenuDismiss, ContextId::HabitEditor,
  &["Ctrl+g"])` in Emacs (the `HabitHistory` rows' exact twins,
  `presets.rs:437,440,455,456`).
- `crates/taskboard-ui-slint/src/shell.rs` (the `KeymapShell` home):
  `habit_editor: bool` (default false) beside `habit_history`.
- `crates/taskboard-ui-slint/src/keyscope.rs` (`scope_stack`,
  after the `habit_quota` arm at `keyscope.rs:160-168`):
  `if shell.habit_editor { return vec![ContextId::HabitEditor,
  ContextId::ViInsert, ContextId::Global]; }` (the
  `habit_history`/`export_dialog` shape; ahead of the undo-picker and
  mode arms — the ladder arm in `effects.rs` must match this
  precedence). The `scope_stack` ordering proptest
  (`keyscope.rs:1250+`) gains the new boolean.
- `crates/taskboard-ui-slint/src/adapter/sync.rs`
  (`sync_view_context`, after the `habit_history` mirror at
  `sync.rs:1793-1797`): `self.shell.habit_editor =
  self.view_state.view() == crate::view_state::ViewId::TaskDetail &&
  self.view_state.subject_habit().is_some();` (verify the exact
  `subject_habit` accessor name at `view_state.rs:1698`).
- `crates/taskboard-ui-slint/src/adapter/effects.rs` (the `MenuBack`
  ladder, after the `habit_quota` arm at `effects.rs:223-226`):
  `else if self.shell.habit_editor { self.cancel_habit_editor(window); }`
  (precedence matches `scope_stack`: menu → undo picker → notification
  → palette → focus overlay → habit history → habit quota → habit
  editor → close-menu fallback).
- `crates/taskboard-ui-slint/src/adapter/seams/habit.rs`
  (`habit-editor-cancelled`, `habit.rs:669-681`): extract the body
  into `pub(in crate::adapter) fn cancel_habit_editor(&mut self,
  window: &AppWindow)` on the Adapter (draft clear → `discard_edit()`
  → `close_habit_editor()` → `apply_outcomes` → `finish_mutation`);
  the seam and the effect arm both call it (one path — the click ≡ key
  law by construction).
- `crates/taskboard-ui-slint/src/models.rs` (the nav-back hint,
  `models.rs:1950-1956`): the projected action becomes
  habit-aware — when the habit editor is mounted (the same predicate
  the shell mirror reads, available via the pushed chain), project
  `rows(ActionId::MenuDismiss)` instead of `rows(ActionId::NavFocusBoard)`
  (the `#1724` shadow-aware projection surfaces `Esc`; the chevron
  keeps `hint-keys: root.nav-back-hint` — the MODEL flips, the slint
  site stays).
- `crates/taskboard-ui-slint/ui/views/task-view.slint`: UNCHANGED (the
  chevron at `task-view.slint:637-644` already routes
  `habit-editor-cancelled`; only its advertised keys change, via the
  model).
- Structural inventory updates:
  - Keymap snapshots:
    `crates/taskboard-ui-slint/tests/inventory/snapshots/structural__keymap_snapshots__resolved_preset_keymaps.snap`
    regenerated (+2 rows per preset: Escape in all three; `Ctrl+g`
    in Emacs — the `HabitHistory` batch's exact churn shape;
    `registry.snap` untouched, the batch 2a precedent).
  - `tests/inventory/modal_dismiss_reachability.rs`: enroll
    `ModalSurface::HabitEditor` — the `ALL_MODAL_SURFACES` census
    (`modal_dismiss_reachability.rs:191-211`), `dismiss_actions` →
    `&[ActionId::MenuDismiss]` (`:238-257`), `emacs_has_ctrl_g_dismiss`
    → true (`:261-277`), a `scope_stack_over_board` arm
    (`shell.habit_editor = true; view: Some(ContextId::TaskDetail)`,
    `:282-372`), and a `probe_raw_stroke_once` arm opening the editor
    from `today_habit_state()` (`:559-564`) via
    `ActionId::HabitEdit` + raw-stroke Escape + zero-command assert —
    the ledgers STAY `&[]` (the surface joins the enforced set).
  - Census: `docs/ux-surface-census.org` — the habit editor's row
    gains a BATCH 3b NOTE (the Escape/`Ctrl+g` cancel to origin, the
    mask context, the hint projection; authority `#1780` + this plan).
- Tests: `batch3b_alarm_wayland_focus_polish_journeys.rs` gains
  `us60_s1_editor_mounts_over_the_recorded_origin`,
  `us60_s2_escape_cancels_back_to_origin_with_zero_commands` (open
  from Today, raw Escape → `current_view` back to Today, zero drained
  commands; the armed-flow leg: arm a title edit flow first, Escape
  discards it),
  `us60_s2_insert_phase_escape_still_cancels` (focus the title field,
  Escape — the head binding wins over ViInsert's `ModeNormal`),
  `us60_s3_chevron_click_escape_and_ctrl_g_share_one_funnel` (Emacs
  preset: `Ctrl+g` ≡ Escape ≡ chevron click — one funnel, the funnel's
  invocation count observed once per gesture),
  `us60_s3_back_chevron_hint_advertises_the_dismiss_binding` (the
  pushed `nav-back-hint` model reads the MenuDismiss projection while
  mounted and the NavFocusBoard projection while not — typed model
  facts, never key-cap text),
  `us60_s4_save_path_unregressed` (the save seam still commits the
  sparse `UpdateHabit` and closes).

### Commit 7: `test(ui): stage the priority flyout headlessly via the counter mirror (#1397)`

- `crates/taskboard-ui-slint/ui/widgets/dropdown.slint` (or a sibling
  global block in `task-view.slint`'s imports): new global
  `PriorityPickerFacts { in-out property <int> open-nonce: 0;
  in-out property <int> close-nonce: 0; }` (the `DropdownLadder`
  shape, `dropdown.slint:147-151`).
- `crates/taskboard-ui-slint/ui/views/task-view.slint`
  (`task-view.slint:1310-1330`): the two flag mirrors gain the nonce
  watches — `property <int> imp-open-watch:
  PriorityPickerFacts.open-nonce; changed imp-open-watch => { if
  (root.task.importance-open) { importance-dd.open-requested(); } }`
  (and the urgency twin; the close nonces drive `close-settling()` the
  same way). The OLD struct-field mirrors
  (`imp-open-mirror`/`urg-open-mirror`, `task-view.slint:1315-1322,
  1323-1330`) are RETIRED (the counters are the one delivery channel —
  two truths is the duplication the widget policy bans; production
  behavior is unchanged because the adapter bumps the nonces at the
  same sites it wrote the flags).
- `crates/taskboard-ui-slint/src/adapter/` (the priority arming site —
  `interpret.rs:77-100`'s `PriorityPickerOpen` arm and the commit's
  close site in the priority seams): bump
  `PriorityPickerFacts.open-nonce` after `refresh_forced` when arming,
  `close-nonce` when closing (the `MaskWalkFacts` global-write
  pattern; bump AFTER the model push so the flags are already current
  when the `changed` fires).
- `crates/taskboard-ui-slint/tests/journeys/golden_visuals.rs`
  (`golden_visuals.rs:3140-3151`): the R2b record corrected — the
  "not reachable in the headless harness" clause retires; the record
  keeps the `SegmentedControl` fact and the substitute golden's
  provenance, and names the counter-mirror staging (this batch).
- Tests: `batch3b_alarm_wayland_focus_polish_journeys.rs` gains
  `us61_s1_staged_open_opens_the_flyout_headless` (dispatch
  `ActionId::TaskImportanceEdit` on a task detail → `advance_time(0)`
  → the dropdown's open fact reads true — the staging the old mirror
  could never deliver) and
  `us61_s2_pick_commits_and_closes` (synthesize the pick → the commit
  command dispatches (typed `matches!`) → the flyout closes via the
  close nonce).

## 2. Structural Inventory Updates (summary)

| Inventory | Chunk | Change |
|---|---|---|
| `tests/inventory/widget_policy_inventory.rs` | 5 | AppWindow `TouchArea {` 7 → 6 (the doc row names `#1406`); all other counts byte-stable (the composition's own TouchAreas/`visible:`/`key-pressed` counts unchanged; the host adds none to the capture) |
| `tests/journeys/focus_coverage.rs` | 5 | the `focus-overlay-backdrop` vocabulary tuple + scan exemption retired (→ `&[]`) |
| `tests/inventory/modal_dismiss_reachability.rs` | 6 | `HabitEditor` enrolled (census + dismiss actions + scope arm + probe arm); all three ledgers stay `&[]` |
| keymap `resolved_preset_keymaps.snap` | 6 | +2 rows/preset (Escape ×3, Emacs `Ctrl+g`); `registry.snap` untouched |
| `docs/ux-surface-census.org` | 4, 6 | settings fact rows note (`#1553`); habit editor cancel note (`#1780`) |
| `tests/inventory/seam_inventory.rs` | 1–7 | no new adapter-installed slint callbacks exist in the batch (the only new seams are Rust-side: the placement capture points and the extracted `cancel_habit_editor` funnel) — verify with `scripts/ux-coverage.sh … --gate` at stage 3 |

## 3. `scripts/mutation-accepted.txt` Impact Audit

- The accepted baseline (`scripts/mutation-accepted.txt`, 222 lines)
  hosts entries in exactly two `taskboard-ui-slint` files:
  `src/presentation.rs` (74 entries) and `src/view_state.rs` (1 entry,
  `view_state.rs:1912:72`, `ViewState::switch_plan_pane`); the rest
  are `taskboard-domain` files this batch never touches.
- This batch's planned Rust edits:
  `src/alarms.rs`, `src/lib.rs`, `src/requests.rs`,
  `src/adapter/settings.rs`, `src/adapter/sync.rs`,
  `src/adapter/effects.rs`, `src/adapter/seams/habit.rs`,
  `src/keyscope.rs`, `src/keymap/presets.rs`, `src/actions.rs`,
  `src/shell.rs`, `src/models.rs` (UI crate) and
  `crates/taskboard-app/src/{config.rs, ui.rs, ui_requests.rs}` —
  NONE of them hosts an accepted entry. `presentation.rs` and
  `view_state.rs` are untouched **by construction**: no planned edit
  inserts or removes lines in either file (the UX plan's wiring rows
  name no function in them; `close_habit_editor`
  (`view_state.rs:1710`) is consumed as-is, never edited).
- Zero line-number shifts are therefore expected; every entry stays
  byte-equal. Stage 2 MUST still verify after the last commit:
  `scripts/mutation-accepted-check.sh --self-test` (exit 0) and a
  targeted `grep` of both files' entry lines unchanged
  (`git diff --stat main -- scripts/mutation-accepted.txt` → empty).
  If a chunk DOES end up editing either file, re-run
  `cargo mutants --list` for the touched file and re-point the shifted
  entries in the SAME commit (the checker's stale-entry report is the
  drift alarm).

## 4. Expected Golden PNG Updates

- `crates/taskboard-ui-slint/tests/goldens/focus-overlay-1.0-1000.png`
  — the scrim (`Theme.scrim` over the background) now renders behind
  the overlay panel (ruling 29b's deliberate visual change).
- `crates/taskboard-ui-slint/tests/goldens/focus-overlay-light-1.0-1000.png`
  — the light-palette twin, same scrim delta.
- Both `manifest.toml` `state` lines amended (`manifest.toml:64-67,
  430-433`).
- **Everything else stays byte-identical**: `#1767`/`#1321` touch no
  painted chrome (the alarm window's geometry renders unchanged; the
  placement restore is compositor-side), `#1780`'s only visual is the
  hover-tooltip hint keys (tooltips never render in static captures —
  `icon-button.slint:148` — and no golden captures the habit editor),
  `#1397` changes no painted pixels (staging machinery), `#819`'s
  marker renders only after a knob commit (no golden commits a knob),
  `#1553` adds facts rows (the Settings goldens capture the editor's
  top region… verify: the settings goldens' viewport shows the facts
  section only if captured scrolled there — the standing settings
  goldens capture the header/forms region; stage 2 runs the full
  golden pass and diff-reviews, re-blessing ONLY if the two focus
  PNGs and no others differ; any third diff is a stage-2 defect to
  diagnose, never a silent re-bless).

## 5. Verification & Gates (stage-2 exit checklist)

1. `scripts/ux-coverage.sh
   .artifacts/plans/2026-12-03-batch3b-alarm-wayland-focus-polish-ux-plan.md
   --gate` — every `us<nn>_s<k>` FOUND (the stage-1 run is
   0 UNNOMINATED / 0 AMBIGUOUS / 2 WAIVED / 27 MISSING = the pending
   test fns + the new `UiRequest` variant + the composed matrix
   citations — each resolves as its commit lands).
2. `python3 scripts/check_slint_tokens.py` — clean.
3. `scripts/mutation-accepted-check.sh --self-test` — passed; the
   accepted list diff-empty (§3).
4. The full quality-gate sequence through
   `scripts/run-quality-gates.sh` (fmt, clippy `-D warnings`,
   nextest, doc tests, deny, the coverage trio) — per AGENTS §10;
   every ad-hoc `cargo` call through `scripts/memory-gate.sh`.
5. The Wayland drag-click recovery and the placement restore get
   their manual legs recorded in the stage-3 walkthrough (UX plan §8).
