# [Plan] Implementation Plan — Medium Batch M1b: Audio Posture & Live Settings (`#1703`, `#1322`, `#1323`, `#1768`)

- **Date**: 2026-12-03
- **Origin**: `.artifacts/plans/2026-12-03-m1b-audio-posture-and-live-settings-ux-plan.md`
  (operator rulings 36a / 37a / 38a / 66a)
- **Branch**: `feat/ui-m1b-audio-posture-and-live-settings` (this
  worktree; the plan was written on it, worktree at
  `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-feat-ui-m1b-audio-posture-and-live-settings`)
- **Schema / Wire / `StateCommand` Impact**: **NONE.** `UpdateSettings`
  already carries the whole live snapshot; `reminder_sink` is a
  device-local machine fact (deliberately banned from
  `ROAMING_SETTING_NAMES`, pinned at
  `crates/taskboard-domain/src/settings.rs:543-584`) and
  `focus_enabled`/`focus_notify` already roam unchanged. Zero SQLite
  migration, zero files-sync wire change, zero `StateCommand` change.
  The one new `UiRequest::TestChime` rides the existing UI→app request
  channel (in-process lane, no wire).
- **Design law**: every `cargo` invocation routes through
  `scripts/memory-gate.sh`; no `tokio::time::sleep` in tests (manual
  clock / paused runtime); no text assertions (typed folds only);
  fakes over mocks; `#![forbid(unsafe_code)]` holds (no new file is
  planned — all changes land in existing files).

---

## 0. Work-item map (four issues, one batch)

| # | Ruling | Work item | Section |
|---|---|---|---|
| `#1703` | 36a | `FrontendPosture` + posture-aware sink resolution + Test chime lane | §1.1, §1.3, §1.7 |
| `#1322` | 37a | `AudioPosture` type + watch lane + three surfaces | §1.2, §1.5, §1.6 |
| `#1323` | 38a | `LiveChime` (verdict consult + demand retry) replacing the boot-frozen `DisabledChime` | §1.4 |
| `#1768` | 66a | Live trio: registry flip, always-spawned focus runtime, live boundary + sink consults | §1.8 |

## 1. Detailed design by work item

### 1.1 `FrontendPosture` (`crates/taskboard-app/src/ui.rs`, #1703)

- Insert after `bare_invocation_route` (ends `ui.rs:177`), before
  `resolve_ui_settings` (`ui.rs:179`):
  ```rust
  /// The frontend actually running this session (ruling 36a, #1703):
  /// the delivery matrices (toast sink, chime gate, focus boundary)
  /// consult this, not the config's `[app] mode` deployment fact — a
  /// visible desktop GUI is audio-capable regardless of `[app] mode`
  /// (the #236 trap); kiosk and headless lifecycles keep the
  /// muted-environment contract.
  #[derive(Debug, Clone, Copy, PartialEq, Eq)]
  pub enum FrontendPosture { DesktopUi, Kiosk, Headless }

  /// The pure `BareRoute` → posture mapping (the routing table's
  /// other face; `Repl`/`DaemonLifecycle` are the headless family).
  #[must_use]
  pub fn frontend_posture(route: BareRoute) -> FrontendPosture { … }

  /// The posture's effective `[app] mode` for the D-R13 sink matrix:
  /// `DesktopUi ⇒ Desktop`, `Kiosk ⇒ Kiosk`, `Headless ⇒ Daemon`
  /// (total over the routing table — a desktop config can never route
  /// headless, a daemon config never routes DesktopUi without the
  /// #236 display rule).
  #[must_use]
  pub fn effective_mode(posture: FrontendPosture) -> crate::config::AppMode { … }
  ```
- **Tests** (same file, `tests` module after `bare_invocation_routing_maps_modes_per_d4`,
  `ui.rs:1297`): `frontend_posture_covers_every_bare_route` (total
  match, compile-exhaustive over `BareRoute`), and
  `the_daemon_config_desktop_ui_pair_resolves_desktop_audio` — the
  #236-trap pin: `(AppMode::Daemon` config, `FrontendPosture::DesktopUi)`
  → `effective_mode == Desktop` (today this pair is covered only
  implicitly; the issue's named verification gap).

### 1.2 `AudioPosture` presentation type
(`crates/taskboard-ui-slint/src/presentation.rs`, #1322)

- Add at the **end of the production region**, after
  `rating_draft_value` (ends `presentation.rs:~9012`), before the
  `#[cfg(test)]` module at line 9014 (the batch3a2 insertion-point
  convention: everything pinned in `scripts/mutation-accepted.txt` for
  this file sits at lines ≤ 8899 — zero shift; see §3):
  ```rust
  /// The resolved audio posture (ruling 37a, #1322) — the
  /// `DeliveryHealth` lane's twin: a state-of-the-world snapshot the
  /// app publishes on a `tokio::sync::watch`, the UI drains per
  /// cadence tick. `Default` is `Enabled` (the DeliveryHealth
  /// default's "no news" twin — an absent lane renders no chrome;
  /// the golden-stability pin).
  #[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
  pub enum AudioPosture {
      #[default]
      Enabled,
      Gated { reason: AudioGateReason },
      Degraded,
  }

  #[derive(Debug, Clone, Copy, PartialEq, Eq)]
  pub enum AudioGateReason {
      /// Kiosk/headless posture — silence is the designed state.
      Frontend,
      /// The live sink choice resolves away from desktop toasts.
      SinkChoice,
  }

  /// The status-bar chip's fold: `Some` (visible) iff the posture is
  /// user-actionably bad on THIS surface — never on `Enabled`, never
  /// on kiosk (`Gated { Frontend }` there is the muted contract, R-3).
  #[must_use]
  pub fn audio_posture_chip(posture: AudioPosture, kiosk: bool) -> Option<String> { … }

  /// The Settings caption row's visibility fold: visible iff not
  /// `Enabled`.
  #[must_use]
  pub fn audio_posture_gated(posture: AudioPosture) -> bool { … }

  /// The Test chime button's enabled fold: `Enabled`/`Degraded` play
  /// (degraded is the retry trigger), `Gated` has nothing to test.
  #[must_use]
  pub fn audio_test_chime_enabled(posture: AudioPosture) -> bool { … }
  ```
  Chip/caption sentence constants beside `DELIVERY_CHIP_TEXT`
  (`presentation.rs:63-67`) — two `&'static str` consts (degraded,
  gated), never asserted (class-a text producers; see §3 mutation
  entries).
- **Tests** (in the existing presentation test modules):
  `the_audio_posture_default_is_enabled` (golden-stability pin),
  `the_audio_chip_fold_hides_healthy_and_kiosk_gated` (all
  posture × kiosk cells, `Option`/`None` structural asserts only),
  `the_test_chime_gate_follows_the_posture`.

### 1.3 Posture-aware boot resolution (`crates/taskboard-app/src/{ui,bootstrap,main,repl}.rs`, #1703)

- `crates/taskboard-app/src/bootstrap.rs` — `resolve_notifier_sink`
  (`bootstrap.rs:1166`) gains the posture and feeds the *effective*
  mode into the unchanged D-R13 matrix:
  ```rust
  pub fn resolve_notifier_sink(config: &AppConfig, posture: crate::ui::FrontendPosture)
      -> Arc<dyn NotificationSink> {
      match crate::notifications::resolve_sink(
          config.reminders.sink, crate::ui::effective_mode(posture)) { … }
  }
  ```
  (`notifications::resolve_sink`, `notifications.rs:467-474`, is
  untouched — its matrix tests at `notifications.rs:982-994` stay
  green.)
- **Bootstrap signature**: `bootstrap` (`bootstrap.rs:1108`),
  `bootstrap_in` (`:1125`), `bootstrap_with_modules` (`:1295`) each
  gain a final `posture: crate::ui::FrontendPosture` parameter. The
  audio gate block (`bootstrap.rs:1485-1499`) collapses into the
  §1.4 mount (the two-line gate and its warn move into
  `escalation.rs`'s `mount_chime`; the boot warn stays — emitted from
  the gated-seed arm with the same `mode`/`sink`/`gate` fields).
- **Production call sites** (each appends the posture argument):
  - `crates/taskboard-app/src/ui.rs:874-875` (`run_desktop`):
    `FrontendPosture::DesktopUi`.
  - `crates/taskboard-app/src/main.rs:643` (`boot_and_serve`, shared
    by the kiosk appliance and the daemon tail): a posture parameter
    threaded from the two callers — `run_kiosk` (`main.rs:925`) passes
    `FrontendPosture::Kiosk`, `daemon_lifecycle` passes
    `FrontendPosture::Headless`.
  - `crates/taskboard-app/src/repl.rs:1212-1213`: `FrontendPosture::Headless`.
  - The one-shot command lanes
    (`crates/taskboard-app/src/commands/{tasks.rs:55-56, boards.rs:646-647, boards.rs:913-914, boards.rs:1084-1085, sync.rs:73-74, sync.rs:560, sync.rs:834, mod.rs:1387}`):
    `FrontendPosture::Headless` (one-shot verbs never mount a frontend).
  - Test fixtures: `crates/taskboard-app/src/test_support.rs:255`,
    `crates/taskboard-app/tests/cli/cli_tasks_json.rs:66`,
    `crates/taskboard-app/tests/core/find.rs:19`, and the
    `bootstrap_with_modules` calls in `bootstrap.rs`'s test module
    (sites at `bootstrap.rs:2234, 2322, 2410, 2511, 2596, 2655, 2730,
    2962`) + `bootstrap_in` at `:3040` — explicit postures per
    fixture intent (mostly `Headless`; the audio-lane fixtures name
    what they prove).
- **Tests**: existing bootstrap tests compile-adjusted; new
  `resolve_notifier_sink_follows_the_posture` (DesktopUi under a
  daemon config → Desktop sink; Headless under the same config → Log).

### 1.4 `LiveChime` — verdict consult + demand retry
(`crates/taskboard-app/src/escalation.rs`, #1323 + #1703's gate)

- **Replace the boot-frozen degrade** (`mount_chime`,
  `escalation.rs:212-233`) with one always-live mount. New public
  shape (same insertion region; `DisabledChime`/`disabled_chime`
  (`:110-124`) and `RodioChime::open_with` (`:166-176`) stay):
  ```rust
  /// The mount verdict + observability bundle (#1703 direction c):
  /// the arc AND the typed posture travel together — a bootstrap test
  /// asserts both without touching a device.
  pub struct ChimeMount {
      pub sink: std::sync::Arc<dyn ChimeSink>,
      pub posture: taskboard_ui_slint::presentation::AudioPosture,
  }

  /// The pure gate (the issue's direction b): DesktopUi-posture ∧
  /// desktop-resolved sink ⇒ allowed; anything else is `Gated` with
  /// its typed reason. Total, unit-tested, consulted per chime —
  /// never boot-frozen.
  pub fn audio_verdict(posture: FrontendPosture, sink: SinkKind) -> AudioGate { … }
  pub enum AudioGate { Allowed, Gated(taskboard_ui_slint::presentation::AudioGateReason) }

  pub fn mount_chime(
      frontend: FrontendPosture,
      state: Arc<arc_swap::ArcSwap<AppState>>,
      clock: Arc<dyn Clock>,
      posture_tx: tokio::sync::watch::Sender<AudioPosture>,
      open: impl Fn() -> Result<Arc<dyn ChimeSink>, AudioError> + Send + Sync + 'static,
  ) -> ChimeMount
  ```
  `mount_chime` semantics: consult `audio_verdict(frontend,
  resolve_sink_kind_live(snapshot.settings.reminder_sink, frontend))`;
  `Gated` → seed `Gated { reason }` on `posture_tx`, mount `LiveChime`
  in the gated state (never opens the device; the muted contract). 
  `Allowed` → one eager open attempt (today's boot behavior): ok →
  `LiveChime` live, seed `Enabled`; err → `LiveChime` failed, seed
  `Degraded`, the warn record keeps today's fields (the journald
  OBS-13 distinguisher survives).
- **`LiveChime`** (new `pub(crate) struct`, `escalation.rs`, beside
  `RodioChime`): fields `frontend`, `state` (the published-settings
  ArcSwap), `clock`, `cool_down: chrono::TimeDelta` (named const
  `RETRY_COOL_DOWN: TimeDelta = TimeDelta::seconds(30)`; never config,
  the D-I9 fence), `posture_tx`, `open` (the boxed factory),
  `inner: std::sync::Mutex<LiveState>` where
  `LiveState = Live(Arc<dyn ChimeSink>) | Failed { cause: String, since: chrono::DateTime<Utc> } | Gated(AudioGateReason)`.
  `impl ChimeSink for LiveChime`: per call — re-adjudicate the verdict
  from the *published* snapshot (`reminder_sink` is Live per §1.8);
  gated → publish `Gated` if changed, return `Ok(())` (the typed
  no-op); allowed → ensure live (open when `Gated`/`Failed` and
  `clock.now() - since >= cool_down`, or when the verdict just turned
  allowed after a gated stretch); success publishes `Enabled`, failure
  publishes `Degraded` and returns `AudioError::Open` (the caller's
  log-and-drop contract is unchanged — `escalation.rs:594-598`).
  The per-chime play delegates to the live inner arc (a `RodioChime`).
- **Retire `DisabledChime` + `disabled_chime`** (`escalation.rs:107-124`):
  the gated arm now mounts `LiveChime` (gated state) — one production
  `ChimeSink`, per-event honest. Update the module doc
  (`escalation.rs:25-45`, the muted-environment contract paragraph:
  the gate is now per-chime-live, kiosk/headless stay structurally
  silent) and `docs/architecture.org`'s muted-environment paragraph
  (the FrontendPosture sentence).
- **Tests** (`escalation.rs` test module + the public-journeys file):
  - `the_audio_verdict_matrix_pins_the_trap_pair` —
    `(DesktopUi, Desktop)` allowed; `(DesktopUi, Log-sink)` gated
    SinkChoice; `(Kiosk, _)`/`(Headless, _)` gated Frontend; the
    `(Daemon-config, DesktopUi)` pair allowed (US-60/AC-1).
  - `mount_chime` matrix: gated seeds `Gated{Frontend}` and the
    factory is **never invoked** (counting factory); allowed+ok seeds
    `Enabled` and the first chime delegates; allowed+failed seeds
    `Degraded` and chime re-attempts after the cool-down (manual clock
    — `taskboard_domain::test_support::ManualClock`, advanced, zero
    sleeps); a gated→allowed live flip (snapshot `reminder_sink`
    mutated via `ArcSwap::store`) opens on the next chime (US-65/AC-1's
    audio half).
  - Update `escalation.rs:1092 audio_init_failure_degrades_to_visual_only`:
    the degrade is now *retryable* — the test keeps the first-failure
    assert and adds the post-cool-down recovery leg (rename
    `audio_init_failure_degrades_then_retries_after_the_cool_down`).
  - Update
    `crates/taskboard-app/tests/reminder_sound_journeys.rs`:
    `us20_s1_kiosk_mounts_the_disabled_chime` (`:581`) becomes
    `us20_s1_kiosk_mount_silences_without_opening_the_device` (same
    kiosk fixture; asserts `chime()` returns `Ok` and the counting
    factory stays at zero calls); `us16_s3_degraded_sink_still_delivers_the_toast`
    (`:391`) keeps its shape (the mount now returns `ChimeMount` — the
    tests destructure `.sink`).

### 1.5 The `AudioPosture` watch lane (`bootstrap.rs` + `ui.rs` + `main.rs`, #1322)

- `bootstrap_with_modules` creates
  `let (audio_posture_tx, audio_posture_rx) =
  tokio::sync::watch::channel(AudioPosture::default());` beside the
  health channel (`bootstrap.rs:1418`), passes `audio_posture_tx`
  into `mount_chime`, and `App` gains
  `pub audio_posture: watch::Receiver<AudioPosture>` beside
  `delivery_health` (`bootstrap.rs:655-659`; the `App` literal at
  `bootstrap.rs:1725` and the `_`-pattern test at `:851` gain the
  field).
- `run_desktop` hands `app.audio_posture.clone()` to
  `taskboard_ui_slint::mount` (`ui.rs:938-947`); the kiosk hand-over
  (`main.rs`, the `KioskStart::Appliance` arm) does the same.

### 1.6 UI surfaces (`crates/taskboard-ui-slint/…`, #1322 + #1703)

- **`mount()` signature** (`crates/taskboard-ui-slint/src/lib.rs:311-320`):
  append
  `audio_posture: tokio::sync::watch::Receiver<crate::presentation::AudioPosture>`
  after `delivery_health`; thread through `adapter::install`
  (`adapter/mod.rs:1150-1151` params, `Adapter` struct fields at
  `:897-900`, construction at `:1385`). Call sites to update (the
  mechanical set): `src/models.rs:6891` area (the test watch twin),
  `src/test_platform.rs`, `src/mount_tests.rs`,
  `src/first_frame_tests.rs`, `src/view_component_tests.rs`,
  `tests/support/{harness.rs:148, driver.rs:640,
  driver.rs:713, fake_engine.rs:1162, focus_journey.rs:57}`,
  `tests/journeys/golden_visuals.rs` (11 sites), and the four journeys
  support files (`status_export_journeys_support.rs`,
  `status_surface_journeys.rs`, `undo_picker_journeys_support.rs`,
  `board_ceremonies_journeys.rs`). A `tests/support/health.rs`
  `detached_audio()` twin (default-seeded detached receiver) keeps the
  call sites one-line.
- **Tick wiring** (`src/timers.rs:250-259`): after the files-sync
  drain, `if adapter.borrow_mut().drain_audio_posture(&window) {
  signal_dirty = true; }`.
- **`adapter/notices.rs`** — `drain_audio_posture` beside
  `drain_delivery_health` (`notices.rs:112-141`): `has_changed`
  guard → paint `window.set_audio_chip_visible/_chip` (via
  `presentation::audio_posture_chip(posture, self.kiosk)`),
  `window.set_audio_gated_visible/_note/_test_chime_enabled`
  (caption + button folds), and the `StatusPanelFacts` global's new
  `audio-posture` property (slint enum mirror below).
- **Markup**:
  - `ui/app-window.slint`: properties `audio-chip-visible: bool`,
    `audio-chip: string`, `audio-gated-visible: bool`,
    `audio-note: string`, `audio-test-chime-enabled: bool` (beside the
    delivery chip block, `app-window.slint:428-432`); forward the
    first two into the `StatusBar` mount (the
    `app-window.slint:1061-1062` block) and the caption/button trio
    into `SettingsView`; forward the panel property push via the
    global (no AppWindow prop needed); new callback
    `test-chime-clicked()` forwarded into `SettingsView`'s
    `test-chime-clicked`.
  - `ui/compositions/status-bar.slint`: `in property <bool>
    audio-chip-visible;` + `in property <string> audio-chip;` beside
    the delivery chip (`status-bar.slint:102-103`); render a
    `SidecarChip` beside the delivery chip's `:397-398` conditional,
    warning-toned, passive (no click affordance — the delivery chip's
    contract).
  - `ui/compositions/status-panel.slint`: `export enum
    StatusAudioPosture { enabled, gated, degraded }` +
    `in-out property <StatusAudioPosture> audio-posture: enabled;` on
    the `StatusPanelFacts` global; a `LabeledValueRow { label: "Audio";
    visible: !StatusPanelFacts.failure; value: <pure per-variant
    caption> }` beside the Connector row (`status-panel.slint:171-176`).
  - `ui/views/settings-view.slint`: under the Notifier segment block
    (`:1805-1842`): the audio caption row
    (`if SettingsModel.audio-gated-visible: RoleText { warning-toned }`,
    the env-locked caption's shape) + the "Test chime" `TextButton`
    (`enabled: SettingsModel.audio-test-chime-enabled;` + keyboard
    reach via the standard `TextButton` grammar), the callback
    `test-chime-clicked()` declared beside `sink-picked` (`:664`) and
    forwarded by AppWindow. Delete the three restart captions and
    their model properties: `sink-on-restart` (`:312`, block
    `:1837-1841`), `focus-enabled-on-restart` (`:320`, block
    `:1575-1580`), `focus-notify-on-restart` (`:352`, block
    `:1714-1725`) — per §1.8's Live flip.
- **Test chime reply drain** (the export-run precedent,
  `lib.rs:569-581` + `adapter` poll): `UiHandle::drain_chime_test`
  public seam; the adapter folds `ChimeTestOutcome` into the settings
  status line (`Played → SettingsOutcome::Ok`, `Failed →
  SettingsOutcome::Failed`, `Disabled → None` — no status noise) and
  invokes `window.invoke_chime_test_outcome_shown()` on settle; the
  tick wiring calls it after `drain_export_run` (`timers.rs:~275`).
- **Journeys** (`tests/journeys/m1b_audio_posture_and_live_settings_journeys.rs`,
  the naming law's per-plan file): the seven §8 tests, driven through
  the support harness with the posture watch's `Sender` kept in the
  test (send → `drain_audio_posture` via the public handle seam — the
  `drain_delivery_health` harness precedent,
  `src/mount_tests.rs:367-377`).

### 1.7 `UiRequest::TestChime` (`crates/taskboard-ui-slint/src/requests.rs` + `crates/taskboard-app/src/ui_requests.rs`, #1703)

- `requests.rs`: beside the `UiRequest` enum (`:733`) add
  ```rust
  /// The Test chime's typed outcome (US-62): `Played` — the chime
  /// went through the mounted arc; `Failed` — the open/play refused
  /// (typed cause stays in the app log); `Disabled` — the posture
  /// gate refused (the button should not have been enabled; honest
  /// no-op).
  #[derive(Debug, Clone, Copy, PartialEq, Eq)]
  pub enum ChimeTestOutcome { Played, Disabled, Failed }
  ```
  and the `UiRequest::TestChime { reply:
  tokio::sync::oneshot::Sender<ChimeTestOutcome> }` variant (the
  `StatusQuery`/`StatusRemediate` reply-arm grammar).
- `ui_requests.rs`: `ConnectionWorkspace` gains two fields after
  `remediation` (`ui_requests.rs`, struct end):
  `pub chime: std::sync::Arc<dyn crate::escalation::ChimeSink>` and
  `pub audio_posture: tokio::sync::watch::Receiver<taskboard_ui_slint::presentation::AudioPosture>`.
  New match arm beside `StatusRemediate` (`ui_requests.rs:617-627`):
  read the posture rx (`Gated` → `Disabled` reply without touching the
  arc; else) call `chime.chime(crate::escalation::ONE_SHOT_CHIME_VOLUME)`
  → `Ok` → `Played` / `Err` → `Failed`; fire-and-forget-honest reply
  (the lane's contract). The `run_desktop` workspace literal
  (`ui.rs:896-929`) fills both from `app`; the kiosk workspace
  (`main.rs`) fills the same (its UI never mounts the button —
  R-2; the workspace field is data, the permission lives in the
  markup gate).
- **Tests** (`ui_requests.rs` test module): `the_test_chime_arm_replies_typed_outcomes`
  over a counting fake arc (Played), a failing factory (Failed), and a
  gated seed (Disabled — zero arc calls).

### 1.8 Live settings (`#1768`, ruling 66a)

- **Registry flip** (`crates/taskboard-app/src/ui.rs:494-543`):
  `restart_entry("reminders.sink", …)` → `live_entry("reminders.sink")`;
  same for `focus.enabled` (`:511-517`) and `focus.notify`
  (`:523-527`). Rewrite the registry doc-comment deviation paragraph
  (`ui.rs:463-478`): the three retired justifications become the
  recorded conversion (ruling 66a; the boot arcs consult the published
  snapshot per event — no actor respawn); the remaining `OnRestart`
  editable set is exactly `files_sync.enabled` + `files_sync.anchor`
  (their spawn/binding boot decisions, homed `#1771`).
- **Tests** (`ui.rs`): `the_snapshot_applies_carry_the_registry_verdicts`
  (`ui.rs:1112-1153`) — move the three keys into the `Live` loop,
  leaving `files_sync.enabled`/`anchor` in the OnRestart assert;
  `applies.len() == 19` unchanged (`ui.rs:1072`).
- **`focus.enabled` — always-spawned runtime**
  (`crates/taskboard-app/src/focus.rs:440-448` +
  `bootstrap.rs:1540-1554`): `focus_spawn_decision` loses the enabled
  leg —
  ```rust
  pub(crate) fn focus_spawn_decision(mode: AppMode) -> bool { mode != AppMode::Kiosk }
  ```
  (the kiosk exclusion ruling D-F13 stays, pinned by the existing
  tests at `focus.rs:762-781`, reshaped to the bool). The bootstrap
  call site becomes `if crate::focus::focus_spawn_decision(config.app.mode)
  { … }` — the runtime spawns parked when disabled (the loop's
  `live_focus()` park, `focus.rs:246-261`, is the existing tested
  both-directions behavior; the boot-disabled asymmetric half dies).
  The doc comment at `focus.rs:229` updates. New integration test
  (focus.rs test module, real engine + `UpdateSettings`): boot
  disabled → runtime parked (no boundary actions on a would-be
  boundary) → live-enable publishes → the next boundary fires through
  the boundaries fake.
- **`focus.notify` + `reminders.sink` — per-event consults**
  (`crates/taskboard-app/src/notifications.rs`):
  - `resolve_sink_kind_live(choice: taskboard_domain::ReminderSinkChoice,
    posture: FrontendPosture) -> SinkKind` (pure, beside
    `resolve_sink`, `notifications.rs:467`): maps the domain choice
    and consults `effective_mode`.
  - `LiveNotificationSink` (new, implements `NotificationSink` — the
    two-method trait, `notifications.rs` trait block): fields
    `desktop: Arc<dyn NotificationSink>`, `log: Arc<dyn
    NotificationSink>`, `state: Arc<ArcSwap<AppState>>`,
    `posture: FrontendPosture`; per `deliver`/`withdraw` call resolve
    the live sink kind from `snapshot.settings.reminder_sink` and
    delegate (`Debug` forwards to the pair's names). Bootstrap mounts
    it around the caller's sink arc (the `notifier_sink` param keeps
    its role as the desktop leg — documented at the param; `LogSink`
    is the log leg), so the notifier consumer, the escalation driver's
    re-toasts, and the boundary surface all follow the live choice
    through one shared wrapper (`spawn_notifier` call at
    `bootstrap.rs:1420-1424`, `spawn_escalation_driver` sink at
    `:1518`).
  - `mount_focus_boundaries` (`notifications.rs:775-788`) becomes the
    live consult: signature
    `(state: Arc<ArcSwap<AppState>>, posture: FrontendPosture, chime:
    Arc<dyn ChimeSink>) -> Arc<dyn FocusBoundarySink>`, returning one
    `LiveBoundaries { state, posture, chime, backend:
    platform_backend() }`; per boundary event it reads
    `snapshot.settings.focus_notify` +
    `resolve_sink_kind_live(...)` and reuses the existing pure
    `resolve_boundary_surface` (`notifications.rs:663-670`) to pick
    the Disabled/Log/Desktop behavior (the three strategy impls
    `DisabledBoundaries`/`LogBoundaries`/`DesktopBoundaries` stay as
    the per-event bodies — `resolve_boundary_surface`'s matrix tests
    and `mount_focus_boundaries`' posture tests reshape to the live
    consult).
  - Bootstrap call sites: `mount_focus_boundaries(config.focus.notify,
    …)` (`bootstrap.rs:1542-1546`) → the live form (the notify flag's
    boot read dies).
- **Copy** (`crates/taskboard-ui-slint/src/settings_status.rs`):
  `HELP_SINK` (`:319`) and `HELP_FOCUS_ENABLED` (`:321-322`) drop the
  restart sentence (live wording); fix `HELP_REMINDERS` (`:317-318`) —
  its "apply at the next restart." sentence is stale even today
  (`reminders.enabled` is already `Live` in the registry).
- **Domain doc** (`crates/taskboard-domain/src/settings.rs:211-215`):
  the `SettingsSnapshot` struct-doc paragraph ("the apply registry
  treats enabling as restart-scoped…") updates to the Live verdict.
- **Adapter folds** (`crates/taskboard-ui-slint/src/adapter/settings.rs:1124-1160`):
  the `set_sink_on_restart`/`set_focus_enabled_on_restart`/
  `set_focus_notify_on_restart` pushes fold to constant `false` — or
  (preferred) delete the pushes together with the slint properties
  (§1.6); the settings VM keeps the `Field` lattice untouched (same
  keys, `ui_requests.rs:1017-1062` — no `editor_field_keys` change,
  the registry-lattice test `ui.rs:1181-1190` stays green).
- **CLI/REPL parity**: `config set` lanes
  (`crates/taskboard-app/src/commands/config.rs:363-396`) already
  persist-then-command via `run_settings_write` — the live effect
  arrives through the same `UpdateSettings` (no lane change); the
  REPL's settings arms ride the same port.

## 2. Structural inventory impacts

1. **`crates/taskboard-ui-slint/tests/inventory/seam_inventory.rs`**:
   the new `on_test_chime_clicked` install appends `"test_chime_clicked"`
   to `SEAM_INVENTORY` (side-2 count law — an unlisted install fails
   the census). The three settings picks are already listed
   (`settings_focus_enabled_picked`/`settings_focus_notify_picked` at
   `:396-397`, `settings_sink_picked` beside them).
2. **`widget_policy_inventory.rs`**: the "Test chime" control is a
   `TextButton` (sanctioned) and the caption rows are `RoleText` — no
   raw `TouchArea` anywhere.
3. **`view_mount_inventory.rs` / probe tests**
   (`tests/settings_window_max_probe*.rs`, `settings_demo_probe*`):
   the settings view gains two conditional rows in the reminders
   section — the probes assert channel-coverage laws, not row counts;
   stage 2 runs them and updates any pinned extent/coverage constants
   in the same commit if a clip fact shifts.
4. **`ui_purity_inventory.rs`**: zero Slint-side logic — the chip,
   caption, button gate, and posture enum mirror are all pushed from
   the adapter (`drain_audio_posture`); the StatusPanel's per-variant
   caption is a pure `pure function` over the global enum (the
   `StatusPanelPosture` precedent).
5. **AppWindow property count**: five new display properties + one
   callback + one invoke (`chime-test-outcome-shown`) — the
   first-frame/mount tests compile-adjusted via the harness, not
   re-baselined.

## 3. `scripts/mutation-accepted.txt` audit

- **No pinned line shifts.** The file's only UI-crate entries are
  `presentation.rs` (74 entries, highest pinned line **8899**) and
  `view_state.rs` (1 entry at `:1912`). This batch adds presentation
  code **after line ~9012** (before the `#[cfg(test)]` module at
  9014) — zero shift of any pinned entry; `view_state.rs` is not
  touched. No `taskboard-app` file has any pinned entry, so the
  bootstrap/notifications/escalation/ui changes shift nothing.
- **New survivors to pre-declare** (the stage-2 mutants lane): the two
  new chip/caption `&'static str` consts and their fold functions are
  class-a text producers — after the mutation run, add the exact
  survivor lines with the standing class-a wording (`… display
  phrase/label; exact string not assertable per AGENTS §5 — issue
  #1703/#1322`) via the established sweep process. Everything else
  (`audio_verdict`, `resolve_sink_kind_live`, the retry cool-down
  gate, the folds returning bool/enum) is killable by the §1 tests —
  a survivor there is a coverage gap (backlog issue, never accepted).
- **Stage-2 obligation**: run `scripts/mutants-gate.sh` over the
  touched shards per the dispatch plan; reconcile
  `scripts/mutation-accepted.txt` exactly as above.

## 4. Golden PNG impact (exact)

- **Expected to update (4 files)** — re-baseline via
  `TASKBOARD_REGEN_GOLDENS=1` with a reviewed PNG diff:
  - `crates/taskboard-ui-slint/tests/goldens/settings-1.0-600.png`
  - `crates/taskboard-ui-slint/tests/goldens/settings-1.0-1000.png`
  - `crates/taskboard-ui-slint/tests/goldens/settings-1.0-1500.png`
  - `crates/taskboard-ui-slint/tests/goldens/settings-light-1.0-1000.png`
  Reason: the settings view's scroll-indicator thumb geometry derives
  from `flick.content-height` (`settings-view.slint:2002-2025`) — the
  added Test-chime row plus the three removed restart captions change
  the content height, so the thumb's height/position shifts
  pixel-wise even though every changed row sits below the captured
  fold. The captures' `state` descriptions ("theme row + scale row" /
  "connection cards + board roster rows") are unchanged — update the
  manifest `state` strings only if the fold itself moved (it should
  not).
- **Expected NOT to change (verify in stage 2)**:
  - `board-*.png`, `today-*.png`, `kiosk-*.png` — the status-bar chip
    is hidden at the `AudioPosture::default()` seed (the
    `detached_audio()` hand-over is `Enabled`-seeded; the visibility
    fold returns `None`), so the chips row renders byte-identical.
  - `review-*.png`, `alarm-window-*.png`, `notification-*.png`,
    `focus-overlay-*.png`, capture/capture-overlay goldens — untouched
    surfaces.
  - `manifest.toml` bijection test (`the_manifest_bijects_with_the_golden_corpus`)
    — the regen pass upserts entries; no name/axes change.

## 5. TDD implementation order (stage 2)

1. **`FrontendPosture`** (`ui.rs`) — tests first
   (`frontend_posture_covers_every_bare_route`,
   `the_daemon_config_desktop_ui_pair_resolves_desktop_audio`), then
   the enum + pure fns; `bare_invocation_route` untouched.
2. **`AudioPosture` presentation type** (`presentation.rs`) — fold
   tests first, then the enum/folds at the §1.2 insertion point;
   verify `scripts/mutation-accepted.txt` pins unchanged (`git diff`
   on the file must be empty at this point).
3. **`LiveChime` + `ChimeMount` + `audio_verdict`**
   (`escalation.rs`) — verdict matrix test, mount matrix test,
   cool-down retry test (ManualClock), live-flip test; then rework
   `mount_chime`, retire `DisabledChime`, update the module docs;
   update `reminder_sound_journeys.rs` (US-20 rename + `ChimeMount`
   destructuring) and `escalation.rs:1092`.
4. **Bootstrap wiring** — posture parameter through
   `bootstrap`/`bootstrap_in`/`bootstrap_with_modules`; call-site
   sweep (§1.3 list, one mechanical commit); the watch channel + `App`
   field; `resolve_notifier_sink(config, posture)` tests.
5. **Live consults** (`notifications.rs` + `focus.rs`) —
   `resolve_sink_kind_live` tests; `LiveNotificationSink` +
   `LiveBoundaries` tests (published-snapshot flips reroute the next
   call); `focus_spawn_decision` reshape + always-spawn integration
   test; registry flip + `ui.rs` test updates.
6. **`UiRequest::TestChime`** — `ChimeTestOutcome` + variant; forwarder
   arm + workspace fields; typed-reply tests.
7. **UI lane** — `mount()` signature + harness `detached_audio()` +
   call-site sweep; AppWindow/StatusBar/StatusPanel/SettingsView
   markup; `drain_audio_posture` + tick wiring + the test-chime reply
   drain; the seven journeys tests
   (`m1b_audio_posture_and_live_settings_journeys.rs`); inventory
   updates (`seam_inventory.rs` entry).
8. **Copy + docs** — `settings_status.rs` help texts; the settings
   caption deletion; `escalation.rs` module doc;
   `docs/architecture.org` muted-environment paragraph;
   `crates/taskboard-domain/src/settings.rs` struct doc.
9. **Goldens** — run the golden suite; expect exactly the §4 four
   settings files; re-baseline with `TASKBOARD_REGEN_GOLDENS=1` and
   eyeball the PNG diff (thumb geometry only).
10. **Gates** (all through `scripts/memory-gate.sh`; the coverage
    trio only via `scripts/run-quality-gates.sh` by the dispatcher —
    subagents gate on hooks + flock-wrapped nextest):
    - `scripts/ux-coverage.sh .artifacts/plans/2026-12-03-m1b-audio-posture-and-live-settings-ux-plan.md --gate`
    - `scripts/memory-gate.sh cargo nextest run -p taskboard-app -p taskboard-ui-slint -p taskboard-domain`
    - `scripts/memory-gate.sh cargo clippy --workspace --all-targets -- -D warnings`
    - `scripts/memory-gate.sh cargo fmt --all -- --check`
    - mutation shard via `scripts/mutants-gate.sh` per the dispatch
      plan; reconcile §3's entries.
    - Pre-commit hooks clean on every commit (never `--no-verify`).
11. **Backlog filings** (standing authorization, §7): the CLI-status
    audio row idea; device-hotplug detection; each as
    `backlog:` issues referencing this plan.
