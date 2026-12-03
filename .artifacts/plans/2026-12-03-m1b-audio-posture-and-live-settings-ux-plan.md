# [Plan] UX Journey Plan — Medium Batch M1b: Audio Posture & Live Settings (`#1703`, `#1322`, `#1323`, `#1768`)

<!--
How to use: copy this file to
`.artifacts/plans/YYYY-MM-DD-<topic>-ux-plan.md`, and fill every
`<...>` placeholder. This guidance comment STAYS in the copy — it
instructs future readers; only the `<...>` placeholders go unfilled.

A UX journey plan is written BEFORE the dispatch plan that chunks the
feature (the dispatch plan's Origin must cite this file). It plans the
user-visible capability: stories, journeys, flows, and the wiring
contract. No implementation decisions beyond the command contract.
Full law: docs/ux_planning.org; trigger rule: AGENTS.md §7.

Sections 2, 4, 6, 7 use fixed table headers AND fixed level-2 heading
titles — scripts/ux-coverage.sh parses them. Do not rename columns or
section headings. Step IDs are greppable tokens; tests embed them in
snake_case (US-1/S2 -> us1_s2). Cells avoid `|`.
-->

- **Date**: 2026-12-03
- **Kind**: UX journey plan — user stories, journeys, flows, wiring
  contract for Medium Batch M1b (audio posture + live settings). No
  implementation decisions beyond the command contract.
- **Origin**: Operator rulings 36a (`#1703`), 37a (`#1322`), 38a
  (`#1323`), and 66a (`#1768`, 2026-12-02) over
  `.artifacts/reports/2026-11-30-gui-observations-triage-report.md`
  (OBS-13 / §4.15) and `.artifacts/plans/2026-11-24-timer-sound-plan.md`
  (decisions D3/D4/D5, which homed #1322/#1323).
- **Status**: ACCEPTED — dispatch may chunk from it
- **Surfaces touched**: `crates/taskboard-ui-slint/ui/views/settings-view.slint`,
  `crates/taskboard-ui-slint/ui/compositions/status-bar.slint`,
  `crates/taskboard-ui-slint/ui/compositions/status-panel.slint`,
  `crates/taskboard-ui-slint/ui/app-window.slint`,
  `crates/taskboard-ui-slint/src/presentation.rs`,
  `crates/taskboard-ui-slint/src/requests.rs`,
  `crates/taskboard-ui-slint/src/adapter/*`; app-side producers in
  `crates/taskboard-app/src/{bootstrap,notifications,escalation,ui,ui_requests,main,repl}.rs`.
- **Platform scope**: both (US-60/US-61/US-62 desktop-first; the
  StatusPanel audio row is read-only on kiosk too; the posture chip and
  the settings editor are desktop-only per rulings below)

## 1. Scope & goals

This batch closes the OBS-13 family — "the operator hears no sound
ever" — and converts the three high-ROI restart-gated settings to
immediate effect:

1. **`FrontendPosture` + the bare-launch audio trap (`#1703`, ruling
   36a)**: a GUI session launched bare (`taskboard` from a
   file manager, or `taskboard gui`) under the daemon-default config
   is audio- and toast-capable: the delivery matrices (toast sink,
   chime gate, focus-boundary surface) follow the *actually running
   frontend* (`FrontendPosture`), not the config's `[app] mode`
   deployment fact. A visible desktop GUI is audio-capable regardless
   of `[app] mode`; kiosk and headless lifecycles stay structurally
   silent by the muted-environment contract
   (`docs/architecture.org` "muted-environment contract"). A **"Test
   chime"** control in Settings plays the chime on demand so the user
   can verify real audio-device playback at any time — including as
   the recovery trigger for a degraded (open-failed) audio path.
2. **`AudioPosture` surfacing (`#1322`, ruling 37a)**: the resolved
   audio posture — `Enabled` / `Gated { reason }` / `Degraded` — is
   published on a `tokio::sync::watch` (the `DeliveryHealth` lane's
   twin) and rendered in three surfaces: a Settings caption row beside
   the notifier-sink row, an always-present "Audio" row in the
   StatusPanel (read-only diagnostics, kiosk included), and a
   status-bar chip that appears only when audio is gated-by-sink or
   degraded (never on the healthy default, never on kiosk where
   silence is the designed posture).
3. **`RetryableChime` (`#1323`, ruling 38a)**: a failed audio-open no
   longer silences the process for its lifetime. The mounted chime
   re-attempts the open on demand — at the next chime demand after a
   cool-down, and immediately via the "Test chime" control — and a
   successful late re-mount re-publishes `Enabled` on the posture
   watch (the chip/caption/panel update live). The gate itself is
   re-adjudicated per chime against the *live* published settings, so
   a `reminders.sink` flip (now Live, item 4) re-opens or silences
   audio in-session.
4. **Live settings (`#1768`, ruling 66a)**: `focus.enabled`,
   `focus.notify`, and `reminders.sink` apply immediately — no
   restart, no actor respawn, zero SQLite/wire change. The editor's
   three "Takes effect at the next restart." captions and their
   registry `OnRestart` verdicts are retired; the boot arcs become
   per-event consulters of the published settings snapshot.

**Non-goals** (each homed):
- Live conversion of `files_sync.enabled` / `files_sync.anchor`
  (substrate wiring fenced) — `#1771`.
- Live conversion of the read-only `OnRestart` deployment facts
  (`app.mode`, `sync.http_*`, storage, web, ipc) — rejected by ruling
  66a; they stay facts.
- A CLI `status` audio-posture row — the CLI `status` verb keeps its
  current projection; filed as `backlog:` issue at stage 2 if wanted
  (the UX plan's surfaces are the three named GUI ones).
- Device-hotplug detection (a real device-availability signal) —
  Linux/Windows offer no portable cpal-level hotplug callback; demand-
  driven retry + the Test chime trigger is the designed recovery.
  Filed as `backlog:` issue at stage 2.
- Per-kind tonal vocabulary / volume config — the D-I9 fence stands
  (constants stay named in `escalation.rs`, never config).

## 2. Capability × surface matrix

<!-- Rows: every verb on every entity this feature touches — CREATE VERBS
ENUMERATED BY DEFAULT. Cells: D display, E edit, C create, X remove +
story ID. "—" = deliberately absent; every "—" on a core verb needs a
ruling below. Platform-qualify where kiosk differs: "E (desktop)".
Header row is a parser contract — do not rename or reorder columns. -->

| Capability | Board | TaskDetail | Today | Review | Settings | Capture | CLI |
|---|---|---|---|---|---|---|---|
| audio.posture_display | D US-61 | — | D US-61 | — | D US-61 | — | — |
| audio.test_chime | — | — | — | — | E (desktop) US-62 | — | — |
| settings.focus_enabled_live | — | — | — | — | E US-63 | — | E US-63 |
| settings.focus_notify_live | — | — | — | — | E US-64 | — | E US-64 |
| settings.reminder_sink_live | — | — | — | — | E US-65 | — | E US-65 |

**Rulings** (every deliberate absence):

| ID | Ruling | Reason | Home |
|---|---|---|---|
| R-1 | `audio.posture_display` absent on TaskDetail/Review/Capture | The posture is a session capability fact, not board/task data; its named surfaces are the status bar (visible on Board and Today only — the status bar does not render on TaskDetail/Review), the StatusPanel (menu-anchored, reachable from every view — the row is counted once under Board's cell), and Settings. | `#1322` triage (2026-11-30) |
| R-2 | `audio.test_chime` absent on kiosk and CLI | The kiosk is a passive appliance (no settings editor mounts, R3.5.3 fence); the CLI `config set` lane carries no audio proof verb — the GUI Settings control is the designed surface (ruling 36a). | `#1703`, ADR 0016 |
| R-3 | The posture chip never renders on kiosk | Kiosk silence is the muted-environment contract's designed state — a permanent "audio off" chip on every appliance is noise, not information. The StatusPanel row (opened on purpose) still reports it on kiosk. | this plan (muted-environment contract, `docs/architecture.org`) |
| R-4 | `settings.*_live` absent on Board/TaskDetail/Today/Review/Capture | The settings editor owns every editable knob (the settings-editor lattice, #1051/#1297); no per-view audio/focus/sink affordance exists or is wanted. | the settings editor precedent |

## 3. User stories

### US-60 — Bare-launched GUI makes sound and toasts (`#1703`)

- **Story**: As a user who launches `taskboard` from a file manager
  (or runs `taskboard gui`) under the default config, I want the
  window's timers, alarms, and reminders to chime and toast even
  though `[app] mode` still reads `daemon`, so that a fully visible
  interactive app is not structurally silent.
- **Platforms**: desktop
- **Entry points**: bare `taskboard` (daemon config + display present,
  the `#236` route), `taskboard gui`; a firing timer/reminder is the
  trigger; Settings "Test chime" is the manual trigger (US-62).
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given the daemon-default config and a display, When the
    desktop UI lifecycle boots, Then the sink matrix resolves Desktop
    (toasts) and the audio gate allows chimes — the boot posture is
    `Enabled` when the device opens — verified by seam test (pure
    posture/gate matrix).
  - AC-2: Given `mode = "kiosk"` or a headless lifecycle (REPL, daemon
    daemon-tail), When the core boots, Then the audio gate stays
    `Gated { Frontend }` and the toast sink stays on the configured
    (log) path — the muted-environment contract is unchanged —
    verified by seam test.

### US-61 — Audio posture surfaced in Settings, StatusPanel, and status bar (`#1322`)

- **Story**: When audio is gated (the notifier sink resolves away from
  desktop) or degraded (the audio device could not be opened), I want
  the Settings view, the StatusPanel, and the status bar to say so —
  and to clear when audio recovers — so that silence is never
  unexplained.
- **Platforms**: desktop (chip + settings caption), both (StatusPanel
  row, read-only on kiosk)
- **Entry points**: Settings view (reminder sink section caption),
  menu → Status panel ("Audio" row), status-bar chip (automatic).
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given a session whose audio gate resolves `Gated` (explicit
    `sink = "log"`), When the surfaces render, Then the status-bar
    chip is visible on desktop, the Settings caption row is visible,
    and the StatusPanel "Audio" row reports the gated posture —
    verified by journey test.
  - AC-2: Given a session whose audio open failed (`Degraded`), When
    the surfaces render, Then the same three surfaces report the
    degraded posture and the Test chime control stays enabled (it is
    the recovery trigger) — verified by journey test.
  - AC-3: Given audio is `Enabled`, When the surfaces render, Then the
    chip and the Settings caption are absent (the healthy default is
    silent chrome) and the StatusPanel row reports enabled — verified
    by journey test.
  - AC-4: Given a live posture change (recovery via retry), When the
    posture watch publishes, Then the chip, caption, and panel update
    on the next drain without a restart — verified by journey test.

### US-62 — "Test chime" proves playback on demand (`#1703`/`#1323`)

- **Story**: As a user diagnosing silence, I want a "Test chime"
  control in Settings that plays the app's chime through the real
  audio device — and doubles as the immediate retry for a degraded
  path — so that I can prove (or fix) audio capability without waiting
  for a timer to fire.
- **Platforms**: desktop
- **Entry points**: Settings view, reminder sink section, "Test chime"
  button (mouse + keyboard focus navigation; the keyboard-first law's
  focus-reach minimum — a dedicated chord is deliberately not added
  for this rare diagnostic verb, justified per `docs/ux_planning.org`
  §2.7's exception clause).
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given audio `Enabled` or `Degraded`, When the user clicks
    (or Return-activates) "Test chime", Then a `UiRequest::TestChime`
    dispatches and the chime plays through the mounted arc (a degraded
    path re-attempts the open first); the settings status line shows
    the typed outcome — verified by journey test.
  - AC-2: Given audio `Gated`, When the surfaces render, Then the
    Test chime button is disabled (nothing to test; the posture
    caption explains why) and no request can dispatch from it —
    verified by journey test.
  - AC-3: Given a degraded path whose re-open succeeds during a test
    chime, When the chime plays, Then the posture watch re-publishes
    `Enabled` and the chip/caption clear — verified by journey test.
  - AC-4: Manual (device boundary): the operator hears the two-tone
    chime on real hardware; samples-to-device cannot be proven
    hermetically (cpal has no null host) — covered by the stage-3
    walkthrough checklist.

### US-63 — `focus.enabled` applies immediately (`#1768`)

- **Story**: When I turn focus mode on or off in Settings, I want the
  change to take effect in the running session — starting or parking
  the focus runtime right away — so that I never restart the app to
  apply a toggle.
- **Platforms**: desktop (the settings editor; the runtime is
  desktop/daemon only — kiosk never spawns it)
- **Entry points**: Settings view, Focus section, "Focus mode"
  segmented control; CLI `taskboard config set focus.enabled …`.
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given a running session booted with focus disabled, When the
    user enables focus mode, Then the runtime (spawned parked) begins
    stepping on the next published state — no restart — verified by
    integration test.
  - AC-2: Given a running focus session, When the user disables focus
    mode, Then the runtime parks inert on the signal lane (the
    existing live-disable direction) — verified by integration test
    (the direction's existing pin, re-homed).

### US-64 — `focus.notify` applies immediately (`#1768`)

- **Story**: When I toggle phase-boundary announcements, I want the
  next focus boundary (not the next process start) to follow the new
  setting, so that announcement posture is a live preference.
- **Platforms**: desktop
- **Entry points**: Settings view, Focus section, "Announcements"
  toggle; CLI `taskboard config set focus.notify …`.
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given a running focus runtime with announcements off, When
    the user turns them on, Then the next runtime-driven boundary
    emits the desktop surface (toast + gentle chime through the shared
    arc, per the live sink choice) — verified by integration test.
  - AC-2: Given announcements on, When the user turns them off, Then
    the next boundary is the honest no-op — verified by integration
    test.

### US-65 — `reminders.sink` applies immediately (`#1768`)

- **Story**: When I switch the notifier sink (auto/log/desktop), I
  want fired reminders to start routing through the new sink in the
  running session — and the audio posture to re-adjudicate — so that
  delivery posture is live.
- **Platforms**: desktop
- **Entry points**: Settings view, Reminders section, "Notifier"
  segmented control; CLI `taskboard config set reminders.sink …`.
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given a running session on the log sink, When the user
    selects Desktop, Then the next fired reminder delivers through the
    desktop toast sink (and the audio gate allows chimes, per US-60's
    posture) — verified by integration test.
  - AC-2: Given a running session on the desktop sink, When the user
    selects Log, Then the next fired reminder logs instead, and the
    audio posture re-adjudicates to `Gated { SinkChoice }` (the chip
    appears per US-61) — verified by integration test.

## 4. Journey specs

### US-60 — Bare-launched GUI makes sound and toasts

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-60/S1 | Process boot (no UI affordance) | Launch bare `taskboard` under the daemon-default config with a display present | `BareRoute::DesktopUi` (existing routing) | The lifecycle boots with `FrontendPosture::DesktopUi`; the sink matrix resolves Desktop for `auto`; the chime mounts with boot posture `Enabled` (or `Degraded` when the device open fails) | No display / explicit `daemon` subcommand: the headless lifecycles boot `Headless` — gate `Gated { Frontend }`, log trail only |
| US-60/S2 | Timer/reminder surfaces (Today timers, toasts) | Start a timer (or await a reminder) and let it fire | `StateCommand::StartTimer` (existing verbs) | At t₀ the one-shot chime sounds and the desktop toast delivers — through the same arcs as a `mode = "desktop"` session | The audio device open fails: posture `Degraded`, visual-only delivery, the status-bar chip and Settings caption explain (US-61); recovery via US-62 |

### US-61 — Audio posture surfaced in Settings, StatusPanel, and status bar

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-61/S1 | Status bar (desktop) | Render the bar while posture is `Gated { SinkChoice }` or `Degraded` | — display only (watch drain) | The audio chip appears in the chips row beside the delivery chip, warning-toned | Posture `Enabled`: the chip is absent (no chrome noise); kiosk: the chip never renders (R-3) |
| US-61/S2 | Settings view, reminder sink section | Open Settings and read the audio caption row under the "Notifier" control | — display only (watch drain) | The caption row is visible iff posture is not `Enabled`, naming the typed posture; the Test chime button's enabled gate follows (US-62) | Healthy posture: the caption row is absent; the section renders exactly as today |
| US-61/S3 | StatusPanel (menu-anchored) | Open the status panel | `UiRequest::StatusQuery` (existing) | The "Audio" row reports the typed posture (enabled / gated / degraded); read-only, kiosk included | The panel's failure posture hides the fact rows as today; the audio row re-reads on Refresh |

### US-62 — "Test chime" proves playback on demand

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-62/S1 | Settings view, "Test chime" button | Click / Return-activate the button | `UiRequest::TestChime` | The forwarder consults the posture, plays one chime at the one-shot volume through the mounted arc (a degraded path re-attempts the open first); the settings status line folds the typed outcome (`Played` → ok tone, `Failed` → failure tone) | `Disabled` outcome (gated race): no status line noise — the posture caption is the explanation; the button is disabled under a settled `Gated` posture |
| US-62/S2 | Settings view + posture surfaces | After a successful test chime on a degraded path | `UiRequest::TestChime` | The posture watch re-publishes `Enabled`; chip, caption, and panel clear on the next drain (US-61/S1–S3 refresh) | The re-open fails again: `Failed` status, posture stays `Degraded`, the retry cool-down re-arms (the next demand or test chime re-attempts) |

### US-63 — `focus.enabled` applies immediately

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-63/S1 | Settings view, "Focus mode" segmented control | Pick the enabling segment | `UiRequest::SetFocusEnabled` (existing lane) | The persist-then-command choreography lands `UpdateSettings`; the runtime (spawned at boot, parked) wakes on the publish and steps on the next due boundary | The engine apply fails (`Gone`): the file stays the boot authority, the typed refusal renders (existing editor semantics) |
| US-63/S2 | Settings view, same control | Pick the disabling segment | `UiRequest::SetFocusEnabled` | The runtime parks inert (no timer armed) on the next published state; an open break/work entry is left as the user set it (no auto-cancel — the runtime never mutates on park) | Re-enabling resumes stepping; timings ride the published settings as today |

### US-64 — `focus.notify` applies immediately

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-64/S1 | Settings view, "Announcements" toggle | Turn announcements on | `UiRequest::SetFocusNotify` (existing lane) | The next runtime-driven boundary resolves the desktop surface per event: passive toast + gentle chime (the shared arc, live sink choice) | Toast/chime failures are logged-and-dropped (the boundary is best-effort by contract) |
| US-64/S2 | Settings view, same toggle | Turn announcements off | `UiRequest::SetFocusNotify` | The next boundary is the honest no-op (silent, no toast) | The toggle is reversible at every boundary; no in-flight boundary is recalled |

### US-65 — `reminders.sink` applies immediately

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-65/S1 | Settings view, "Notifier" segmented control | Pick `Desktop` (from `Auto`/`Log`) | `UiRequest::SetReminderSink` (existing lane) | Fired reminders deliver through the desktop sink from the next fire; the audio posture re-adjudicates (gated → allowed where the frontend permits); the audio caption clears when audio recovers | The desktop toast backend fails: the typed `NotifyError` logs, delivery health degrades (the existing chip) |
| US-65/S2 | Settings view, same control | Pick `Log` (from `Desktop`) | `UiRequest::SetReminderSink` | Fired reminders log from the next fire; the audio posture re-adjudicates to `Gated { SinkChoice }`; the chip and caption appear (US-61) | Env-locked key: the typed `EnvLocked` refusal renders (existing guard) |

## 5. Interaction flows

```mermaid
flowchart LR
    Bare["Bare launch (daemon config + display)"] -->|US-60/S1| GUI["DesktopUi posture: sink Desktop, gate allowed"]
    GUI -->|US-60/S2 fire| Sound["Chime + toast at t0"]
    Sound -->|device open fails| Degrade["Posture Degraded"]
    Degrade -->|US-61/S1,S2,S3| Surfaces["Chip + Settings caption + StatusPanel row"]
    Surfaces -->|US-62/S1| Test["Test chime (retry + play)"]
    Test -->|reopen ok| Sound
    Test -->|reopen fails| Degrade
    Settings["Settings editor"] -->|US-65/S1 sink=desktop| Gate["Posture re-adjudicates live"]
    Settings -->|US-65/S2 sink=log| Gate
    Settings -->|US-63/S1,S2| Focus["Focus runtime wake / park"]
    Settings -->|US-64/S1,S2| Boundary["Boundary surface per event"]
```

```mermaid
stateDiagram-v2
    [*] --> Boot: mount_chime seeds the watch
    Boot --> Enabled: verdict allowed ∧ open ok
    Boot --> Degraded: verdict allowed ∧ open failed
    Boot --> Gated: verdict gated (frontend / sink)
    Gated --> Enabled: live flip (sink) or posture path only via restart-free settings
    Degraded --> Enabled: demand retry ok (chime demand or Test chime)
    Degraded --> Degraded: retry fails (cool-down re-arms)
    Enabled --> Gated: live flip (sink=log)
    Enabled --> Degraded: device lost (open fails at a later demand)
```

## 6. Wiring inventory

| ID | Surface file | Widget | Callback | Adapter seam | ActionId | Commands | Row addressing | Journey steps | Test |
|---|---|---|---|---|---|---|---|---|---|
| W-1 | `crates/taskboard-ui-slint/ui/compositions/status-bar.slint` | `SidecarChip` (audio chip) | — | `drain_audio_posture` (watch drain, paints `audio-chip-visible`/`audio-chip`) | — | — (pure display: the posture watch is a state lane, never a command) | — | US-61/S1 | `m1b_audio_posture_and_live_settings_journeys.rs::us61_s1_audio_chip_follows_the_posture_watch` |
| W-2 | `crates/taskboard-ui-slint/ui/compositions/status-panel.slint` | `LabeledValueRow` ("Audio" row) + `StatusPanelFacts.audio-posture` | — | `drain_audio_posture` (pushes the panel global) | — | — (pure display) | — | US-61/S3 | `m1b_audio_posture_and_live_settings_journeys.rs::us61_s3_status_panel_reports_the_audio_posture` |
| W-3 | `crates/taskboard-ui-slint/ui/views/settings-view.slint` | `RoleText` (audio caption row) | — | `drain_audio_posture` (paints `audio-gated-visible`/`audio-note`/`audio-test-enabled`) | — | — (pure display) | — | US-61/S2 | `m1b_audio_posture_and_live_settings_journeys.rs::us61_s2_settings_caption_follows_the_posture_watch` |
| W-4 | `crates/taskboard-ui-slint/ui/views/settings-view.slint` | `TextButton` ("Test chime") | `test-chime-clicked` | `on_test_chime_clicked` | — | `UiRequest::TestChime` | — | US-62/S1, US-62/S2 | `m1b_audio_posture_and_live_settings_journeys.rs::us62_s1_s2_test_chime_dispatches_folds_outcome_and_recovers` |
| W-5 | `crates/taskboard-ui-slint/ui/views/settings-view.slint` | `SegmentedControl` ("Focus mode") | `settings-focus-enabled-picked` | `on_settings_focus_enabled_picked` | — | `UiRequest::SetFocusEnabled` | — | US-63/S1, US-63/S2 | `m1b_audio_posture_and_live_settings_journeys.rs::us63_s1_s2_focus_enabled_toggle_applies_live` |
| W-6 | `crates/taskboard-ui-slint/ui/views/settings-view.slint` | toggle row ("Announcements") | `settings-focus-notify-picked` | `on_settings_focus_notify_picked` | — | `UiRequest::SetFocusNotify` | — | US-64/S1, US-64/S2 | `m1b_audio_posture_and_live_settings_journeys.rs::us64_s1_s2_focus_notify_toggle_applies_live` |
| W-7 | `crates/taskboard-ui-slint/ui/views/settings-view.slint` | `SegmentedControl` ("Notifier") | `settings-sink-picked` | `on_settings_sink_picked` | — | `UiRequest::SetReminderSink` | — | US-65/S1, US-65/S2 | `m1b_audio_posture_and_live_settings_journeys.rs::us65_s1_s2_sink_pick_reroutes_and_readjudicates` |

## 7. Command-contract delta

| Kind | Name | Payload sketch | Journeys |
|---|---|---|---|
| UiRequest | `TestChime` | `{ reply: oneshot::Sender<ChimeTestOutcome> }`; `ChimeTestOutcome { Played, Disabled, Failed }` (new requests.rs enum) — the forwarder consults the posture watch, plays one chime at the one-shot volume through the mounted `Arc<dyn ChimeSink>`, and replies typed | US-62 |
| StateCommand | (none — unchanged) | `UpdateSettings` already carries the whole live snapshot; the three Live knobs ride the existing lane with zero schema, wire, or command change | US-63, US-64, US-65 |
| UiRequest | (unchanged) | `SetFocusEnabled` / `SetFocusNotify` / `SetReminderSink` keep their exact shapes; only their registry verdicts and the post-write effect change | US-63, US-64, US-65 |

## 8. Verification plan

- **Journey tests** (step-ID-named, in
  `crates/taskboard-ui-slint/tests/journeys/m1b_audio_posture_and_live_settings_journeys.rs`):
  - `us61_s1_audio_chip_follows_the_posture_watch`
  - `us61_s2_settings_caption_follows_the_posture_watch`
  - `us61_s3_status_panel_reports_the_audio_posture`
  - `us62_s1_s2_test_chime_dispatches_folds_outcome_and_recovers`
  - `us63_s1_s2_focus_enabled_toggle_applies_live`
  - `us64_s1_s2_focus_notify_toggle_applies_live`
  - `us65_s1_s2_sink_pick_reroutes_and_readjudicates`
  - Multi-step bindings (the paired `us6x_s1_s2_*` tests carry both
    steps' evidence; the S2 halves bind here per the #1285 grammar;
    US-60's steps are waived below — the boot posture is seam-verified
    in the app crate, not window-journeyed):
    bound-test: US-62/S2 -> m1b_audio_posture_and_live_settings_journeys.rs::us62_s1_s2_test_chime_dispatches_folds_outcome_and_recovers
    bound-test: US-63/S2 -> m1b_audio_posture_and_live_settings_journeys.rs::us63_s1_s2_focus_enabled_toggle_applies_live
    bound-test: US-64/S2 -> m1b_audio_posture_and_live_settings_journeys.rs::us64_s1_s2_focus_notify_toggle_applies_live
    bound-test: US-65/S2 -> m1b_audio_posture_and_live_settings_journeys.rs::us65_s1_s2_sink_pick_reroutes_and_readjudicates
    waive-unnominated: US-60/S1: the boot posture decision has no UI affordance — it is seam-verified by the app-crate posture/gate matrix tests (§8 Seam tests), and the device ear check is the manual leg
    waive-unnominated: US-60/S2: the firing-timer path is the existing proven chain (reminder_sound_journeys US-16..US-20) re-mounted under the promoted posture; no new surface exists to journey — the posture seeding seam test plus the manual ear check cover it
- **Seam tests** (app crate):
  - `crates/taskboard-app/src/ui.rs` posture matrix: `frontend_posture`
    over every `BareRoute`; `effective_mode` totality; the daemon-config
    × DesktopUi-pair pin (AC-1/AC-2 of US-60).
  - `crates/taskboard-app/src/notifications.rs` /
    `escalation.rs`: the mount matrix (allowed+ok / allowed+failed /
    gated-frontend / gated-sink) asserting `ChimeMount.posture` and the
    factory-called fact; the retry cool-down (manual clock, no sleeps);
    the live sink/boundary consults (published-settings flip → next
    call routes the other leg).
  - `crates/taskboard-app/src/bootstrap.rs`: boot seeds the watch from
    the mount verdict; `App` carries the receiver.
  - `crates/taskboard-app/src/ui_requests.rs`: the `TestChime` arm's
    typed reply over a fake arc (Played / Failed) and the gated
    pre-check (Disabled).
- **Fold/presentation tests**: `presentation.rs` — `AudioPosture`
  default = `Enabled` (the golden-stability pin), the chip fold
  (`None` on Enabled and on kiosk-gated; `Some` otherwise), the
  settings-caption fold, the Test-chime enabled fold
  (`Enabled`/`Degraded` → true, `Gated` → false). Structure only —
  never chip/caption text content (AGENTS §5).
- **Kiosk gates**: the chip never renders on kiosk (R-3); the Test
  chime button never mounts on kiosk (the settings editor never
  mounts, R-2); the StatusPanel audio row renders read-only on kiosk.
- **Manual**: AC-4 of US-62 (the operator hears the two-tone chime on
  real hardware; cpal has no null host) — the stage-3 walkthrough
  covers it; the OBS-13 distinguisher greps
  (`audio disabled by the boot gate` vs the degrade record) remain the
  journald trail.

## 9. Definition of done

- [ ] `scripts/ux-coverage.sh .artifacts/plans/2026-12-03-m1b-audio-posture-and-live-settings-ux-plan.md --gate` exits 0
- [ ] Every P1 story's journey completes end-to-end including escapes
- [ ] Walkthrough protocol executed at stage 3; findings resolved or
      homed
- [ ] All matrix absences carry rulings; census updated
      (`docs/ux-surface-census.org` audio/settings slice)
- [ ] Non-goals filed as backlog issues (CLI status row; device
      hotplug detection)
