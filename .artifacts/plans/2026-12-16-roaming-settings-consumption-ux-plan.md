# [Plan] UX Journey Plan — Roaming settings consumption: config-overlay merge + UI surfacing (#701)

<!-- Written from the ux-journey-plan.md template; guidance comment
     retained per the template's own instruction. -->

- **Date**: 2026-12-16
- **Kind**: UX journey plan — user stories, journeys, flows, wiring
  contract for the app lane consuming the roaming settings home
  (GitHub issue #701). No implementation decisions beyond the command
  contract.
- **Origin**: issue #701 (triage 2026-11-30; operator ruling
  2026-12-14: implement last); the landed DR-9 chunk-2 design settle
  (`.artifacts/plans/2026-11-07-userdata-settings-proofs-plan.md`,
  §5 "Deliberate decisions" — consumption explicitly deferred, the
  backlog became #701); the GUI options are proposed on
  `.artifacts/reports/2026-12-16-roaming-settings-mockups.html`
  (AGENTS §7 mockup-sheet ruling, 2026-12-04).
- **Status**: ACCEPTED — the operator accepted this plan on 2026-12-16
  (Decision 25). Q1–Q6 all RULED (2026-12-16): **Decision 23** ruled Q1 =
  publish-back (full two-way) — "Receive only does not make sense, as
  at the beginning there are no fleet settings; fleet settings are
  established by a user changing them on one device and this change
  propagating" — Q2 = the per-row badge AND the differing-count banner
  with a ring "next differing setting" button, together, Q3 = one
  click per setting (no adopt-all), Q4 = the 15-key roam-set confirmed
  as landed, Q5 = kiosk confirmed (silent apply + publish, no kiosk
  UI). **Decision 24** ruled Q6 moot: "All settings that are fleet
  synced should be editable in the UI" — and they already are: the
  settings view has editors for every one of the 15 roam-set keys
  (landed 2026-11-04; R-6 below), so this ruling closes as *every
  roam-set key has an editor and every edit there publishes*.
- **Surfaces touched**: the app lane's settings-snapshot mint
  (`crates/taskboard-app/src/ui.rs::settings_snapshot_from_config`,
  `settings_snapshot_from_domain`), the settings view's rows
  (`crates/taskboard-ui-slint/ui/views/settings-view.slint`, the
  `SettingsFactRow`/`LabeledField` grammar), the adapter settings
  seams, `docs/ux-surface-census.org` (slice update lands with the UI
  chunk).
- **Platform scope**: both — the merge runs identically on desktop and
  kiosk (kiosk has no settings editor: fleet-set values must still
  apply, and do, because the merge lives below the UI); divergence
  surfacing is desktop-only (the kiosk gate, R-5).

## 1. Scope & goals

**What exists today (the landed DR-9 chunk-2 state level):** the
`settings` wire section's roaming home is fully landed below the
app lane — the pinned 15-key roam-set
(`crates/taskboard-domain/src/settings.rs:814`, `ROAMING_SETTING_NAMES`,
pinned by the exact-list test), the typed `RoamingSettingValue` enum
with per-key write clocks (`RoamingSettingRow`, settings.rs:920–935),
the per-key LWW import fold with ties-to-the-import
(`import_settings`, settings.rs:952), the per-user document
emission/decode in `taskboard-sync-files`, the engine ingest arm
(`crates/taskboard-state/src/actor.rs:1497`), and the persisted home
(migration `0024_roaming_settings.sql`, hydrated at boot —
`crates/taskboard-storage-sqlite/src/connect.rs:216`). The app lane
never reads it: `AppState.settings` (the live `SettingsSnapshot`,
`crates/taskboard-domain/src/state.rs:70–77`) is minted solely from
the decoded figment config at boot
(`crates/taskboard-app/src/ui.rs:422 settings_snapshot_from_config`)
and replaced wholesale by `StateCommand::UpdateSettings`
(`crates/taskboard-domain/src/messages.rs:978`). A fleet-set value
syncs into `AppState.roaming` and then just sits there.

**What this round adds (the user-visible capability):**

1. **The merge — fleet preferences take effect.** A device that has
   NOT locally set a roam-set key adopts the fleet's value: the
   effective settings the app runs on become
   *config file (device-authoritative for locally set keys) over
   roaming home (fills unset keys)*. On a kiosk this is the whole
   feature: an operator sets preferences on the desktop, they arrive
   on the kiosk and apply with no editor and no restart.
2. **Divergence surfacing — the settings UI shows where fleet and
   device disagree.** Each roam-set row gains a typed roaming posture
   (local-only / roaming-only / both-present) and, where the fleet's
   value differs from the effective one, an *adopt* affordance: one
   click adopts the fleet-set value for that key (drops the device's
   local override; the roaming value then fills the key on the next
   merge pass).
3. **Publish-back — RULED YES (Q1, Decision 23).** A local edit of a
   roam-set key is a write with a fresh clock that publishes into the
   roaming home and propagates to the fleet. This is what makes the
   fleet home useful at all: at the beginning it is empty, and fleet
   settings come into existence only by a user changing them on one
   device. The publish path (ruled design, §"The publish path" below):
   which writer stamps the clock, when it flushes, offline behaviour,
   and concurrent-edit resolution.

**The publish path (ruled Q1 + Decision 24 design):**

- **Primary entry: the settings view's own commits.** Every one of the
  15 roam-set keys is already editable in the settings view (the
  editors landed 2026-11-04): the text fields `field-edited` /
  `general-committed` cover `GeneralField::DayStart`,
  `ReminderBefore`, `DueSoonDays`, `UpcomingDays`,
  `ReviewWindowShortDays`, `ReviewWindowLongDays`,
  `SnoozePostponeMins`, `SnoozeSpansMins`, `AlarmWindowSnoozeMins`,
  `TimerPresetMins` and the four focus minute fields
  (`FocusWorkMins`/`BreakMins`/`LongBreakMins`/`LongBreakEvery` =
  `focus_timing`), and the pick seams `reminders-picked`,
  `focus-enabled-picked`, `focus-chain-picked`, `focus-notify-picked`
  cover the booleans
  (`crates/taskboard-ui-slint/src/adapter/settings.rs:1013-1031`,
  `:2515`, `:2572`, `:2624`, `:2677`). These commit funnels already
  route to the app's settings write port (the overlay writers); the
  publish hooks INTO that port: each roam-set commit that changed a
  value publishes from there. So the publish path starts from the
  settings view's own commits — the UI gains no new write path.
- **Writer and clock stamp.** The app lane stamps the clock — it owns
  the settings write port and the injected `Clock` seam at that
  boundary. A roam-set write mints `clock = clock.now()` at the app
  lane and dispatches a new
  `StateCommand::PublishRoamingSetting { value, clock }`; the engine
  folds it through the landed per-key LWW
  (`import_settings`'s `>=`-ties-to-import guard
  `crates/taskboard-domain/src/settings.rs:952`), persists via the
  landed `UpsertRoamingSetting` action, and publishes. The app lane
  stays the snapshot's single writer (the #685 law); the engine stays
  the home's single writer (the persist-then-interpret law).
- **Config-file and CLI edits publish too — and the app lane CAN
  observe them.** An external edit of the config file reloads live
  through the landed config-reload path: the watcher
  (`crates/taskboard-app/src/config_watcher.rs`) folds
  `SystemEvent::ConfigReload(ConfigReloadOutcome)` into a
  whole-snapshot apply (the 2026-11-19 #909/#910 batch journey;
  census row `config.reload_outcome_display`), and the CLI `config
  set` writes the toml layer through the same atomic overlay + apply
  path (census row `settings.knob_set`, CLI column). The re-merge
  pass diffs the decoded config's roam-set values against the roaming
  home; any change it did not publish itself is a foreign edit and
  publishes with a fresh stamp on that pass — one place, the same
  stamp discipline, no second detection mechanism.
- **Flush timing.** Same pass, no debounce: the publish rides the
  re-merge pass that applies the change (an editor commit, a live
  reload, a CLI write; boot hydration for an edit read at boot). One
  user-visible edit ⇒ one stamped publish.
- **Offline.** Nothing special: the publish persists into the local
  `roaming_settings` home immediately (the storage batch commits
  regardless of connectivity), and the files-sync transport forwards
  it on its next cycle — the store-and-forward posture every synced
  home already has. No new queue, no new retry machinery.
- **Concurrent fleet edit of the same key.** Per-key LWW with
  ties-to-import (the landed fold, unchanged): a fresher clock wins
  everywhere; the older write is skipped as stale on the receiving
  side; convergence is order-independent. Because every local write
  publishes with a fresh clock, the *last* device to write a key wins
  it — the operator's chosen "the change propagates" semantics.
- **Kiosk.** A kiosk runs the same UI (its settings view can edit and
  publish where a UI exists) and the same CLI/file paths on its host;
  either way the edits apply and publish silently — no kiosk-specific
  publish surface exists or is added (R-5).

**Merge semantics (amended for two-way; the design the journeys
assume):** the merge lives in the app lane, the owner of the
config-overlay knowledge. Per roam-set key, the postures the UI
folds:

- **Local-only** — the key is explicitly set in the device's config
  file (the toml layer, not env or default) and no roaming row (or a
  stale one) exists: the config value runs, unchanged, until its
  publish lands (which is the same pass — see the publish path).
- **Roaming-only** — no explicit config-layer value and a roaming row
  exists: the roaming value runs (the fleet-fill path).
- **Both present** — an explicit config-layer value AND a roaming row:
  the DEVICE'S config value runs (ruling 2026-12-17, Decision 33);
  the per-key clocks decide only the fleet-side propagation (the
  freshly stamped local publish wins the fleet's row by LWW, so the
  fleet converges to the last writer), never which value the device
  runs. The divergence badge tells the user where the fleet and the
  device currently differ, and *Adopt* takes the fleet value without
  editing. Env-locked keys never change posture by merging (the env
  layer still overrides the effective value; the badge reflects the
  config/roaming divergence beneath it, as `env-locked` already
  composes with the editor today).

Re-merge triggers: boot hydration, every published state whose
`roaming` home changed (the ingest arm publishes after folding —
`actor.rs:1497–1498` — so a mid-session fleet edit applies live, no
restart), and every local roam-set write (which also publishes). The
re-merge mints the effective snapshot and applies it through the
landed whole-snapshot `UpdateSettings` path — the app lane stays the
snapshot's single writer, per the #685 law.

**The editors ruling (Q6 MOOT — Decision 24, 2026-12-16):** Q1 ruled
THAT a local change publishes; the operator then ruled WHERE from:
"All settings that are fleet synced should be editable in the UI" —
and they already are. The settings view has editors for every one of
the 15 roam-set keys (landed 2026-11-04; the commit funnels and pick
seams are cited in the publish path above); no roam-set key is
read-only. The read-only rows on that screen are device facts
(deployment rows, env-locked values) which do not roam by design.
Closed shape: **every roam-set key has an editor in the settings view,
and every edit there publishes** (the publish path hooks the existing
commit funnels at the app's settings write port). The
`editor_publish` capability row is therefore a *guard*, not a
build item — its invariant test below keeps a future roamer from
being added read-only:

- **Invariant test (structural)**: `every_roaming_setting_has_an_editor_seam`
  in `crates/taskboard-ui-slint/src/ui.rs` (beside the landed
  `the_registry_covers_exactly_the_editor_field_lattice` precedent) —
  it walks `ROAMING_SETTING_NAMES`
  (`crates/taskboard-domain/src/settings.rs:816`) and asserts each
  name maps to an editor seam in the settings view's field/pick
  registry: the `GeneralField` text-field lattice (`DayStart`,
  `ReminderBefore`, `DueSoonDays`, `UpcomingDays`,
  `ReviewWindowShortDays`, `ReviewWindowLongDays`,
  `SnoozePostponeMins`, `SnoozeSpansMins`, `AlarmWindowSnoozeMins`,
  `TimerPresetMins`, the four focus minute fields = `focus_timing`)
  plus the pick seams (`RemindersEnabled`, `FocusEnabled`,
  `FocusChain`, `FocusNotify`). A future roamer added without an
  editor fails this test first — the same pin-the-list discipline the
  domain exact-list test uses.

**Non-goals (each with a home):**

- **No global adopt-all affordance** — ruled Q3: one click per
  setting.
- **No kiosk divergence UI** — the kiosk's settings view (where a UI
  exists) edits and publishes exactly like desktop's; the merge and
  CLI/file paths apply and publish silently; nothing kiosk-specific
  renders (R-5). The web kiosk dashboard is display-only today and
  gains nothing this round.
- **Roam-set membership is not renegotiated** — confirmed Q4 as
  landed; the 15-key list is pinned as data in the domain
  (settings.rs:814, the exact-list test); adding/removing a key is a
  future domain change that fails the pin first, never a UI decision.

## 2. Capability × surface matrix

| Capability | Board | TaskDetail | Today | Review | Settings | Capture | CLI |
|---|---|---|---|---|---|---|---|
| settings.roaming_merge | — (R-5) | — (R-5) | — (R-5) | — (R-5) | D+ (US-1/US-2/US-3 — the merge itself is invisible except through effective values) | — (R-5) | U (effective values visible through `config get`) |
| settings.roaming_divergence_display | — (R-5) | — (R-5) | — (R-5) | — (R-5) | D (US-4 — the per-row badge + fleet value AND the differing-count banner, ruled Q2 A+B) | — (R-5) | E (`config facts` gains the roaming column, the one producer's second frontend) |
| settings.divergence_ring_scroll | — (R-5) | — (R-5) | — (R-5) | — (R-5) | D (US-4/S4 — the banner's one button scrolls the view to the next differing setting in a ring; pure navigation, no command) | — (R-5) | — (R-5) |
| settings.roaming_adopt | — (R-5) | — (R-5) | — (R-5) | — (R-5) | E (US-5 — the per-key Adopt pick, ruled Q3 one-per-setting) | — (R-5) | E (CLI twin `config adopt <key>`, the kiosk-surface escape hatch) |
| settings.roaming_publish | — (R-5) | — (R-5) | — (R-5) | — (R-5) | E (US-7 — every roam-set editor commit publishes, ruled Q1+Decision 24) | — (R-5) | E (US-7 — every `config set`/config-file roam-set edit publishes via the live-reload observation; `config get` shows the effective value) |
| settings.editor_publish (guard) | — (R-5) | — (R-5) | — (R-5) | — (R-5) | E (pre-existing editors, ruled Decision 24 — every roam-set key editable; the invariant test `every_roaming_setting_has_an_editor_seam` guards it) | — (R-5) | — (R-5) |

**Rulings** (every deliberate absence):

| ID | Ruling | Reason | Home |
|---|---|---|---|
| R-1 | RULED YES (Decision 23, 2026-12-16): publish-back — every local roam-set edit publishes with a fresh clock | The operator: "Receive only does not make sense, as at the beginning there are no fleet settings; fleet settings are established by a user changing them on one device and this change propagating." Design: the publish path in §1 (app lane stamps, same-pass flush, store-and-forward offline, per-key LWW conflicts). | this plan §1 + US-7; ruled |
| R-2 | RULED (Decision 23): divergence surfacing is Q2-A AND Q2-B together — the per-row badge + inline fleet value + Adopt pick AND a top banner ("X preferences differ from the fleet") whose one button scrolls to the next differing setting in a ring | Badge keeps the fact at the key; banner gives the at-a-glance count and a keyboard-friendly walk of the differences; the ring wraps. | this plan US-4/S3-S4, W-7; ruled |
| R-3 | RULED (Decision 23): adoption is per key, one click; no adopt-all | Per-key matches the per-key clock model; adopting is not destructive. | this plan US-5; ruled |
| R-4 | RULED (Decision 23): the roam-set is the landed 15-key pin, confirmed as-is | The classification is pinned by the domain data test — `roaming_setting_names_is_exactly_the_classified_list`. | this plan §1; ruled |
| R-5 | RULED (Decision 23): kiosk — the merge applies and kiosk-side changes publish silently; no kiosk UI. A kiosk can change roam-set keys only via its host's config file or the CLI (no settings editor); such edits publish the same as any local write | The kiosk runs no settings editor (#685); the CLI/file paths are the kiosk's write surface and they ride the ruled publish path. | this plan US-6; ruled |
| R-6 | RULED (Decision 24, 2026-12-16): Q6 MOOT — every roam-set key already has an editor in the settings view (landed 2026-11-04) and every edit there publishes ("All settings that are fleet synced should be editable in the UI"); the invariant test `every_roaming_setting_has_an_editor_seam` guards future roamers against landing read-only | The editors exist (`crates/taskboard-ui-slint/src/adapter/settings.rs:1013-1031`, `:2515`, `:2572`, `:2624`, `:2677`); the read-only rows are device facts that do not roam by design. | this plan §1 "The editors ruling" + §8 invariant test; ruled |

## 3. User stories

### US-1 — A device with no local override adopts the fleet value (boot merge)

- **Story**: When I set preferences on my desktop and a fresh device
  (or a kiosk) joins the fleet, I want those preferences to take
  effect there without touching its config file, so that every device
  behaves the same unless someone deliberately overrides it.
- **Platforms**: both (kiosk is the primary beneficiary — no editor)
- **Entry points**: boot hydration (the merge runs at snapshot mint
  before the engine's first publish); CLI `config get` shows the
  effective value.
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given a roaming row for an unset key When the app lane mints
    the effective snapshot Then the roaming value fills the key and
    the engine's published settings carry it — verified by seam test
    (merge fold, typed snapshot diff).
  - AC-2: Given a roaming row whose value fails the value's own
    validation at the merge boundary When the merge runs Then the key
    keeps its default (the fold never invents a value; the row was
    already validated at decode — the merge re-check is the typed
    outcome only) — verified by fold test.

### US-2 — A fleet-set value arrives mid-session and applies live

- **Story**: When the sync delivers a fleet-set preference while the
  app is running, I want the effective value to update without a
  restart, so that fleet changes do not require walking to each device.
- **Platforms**: both
- **Entry points**: the ingest arm's publish (roaming home changed);
  no user affordance starts this.
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given a running app with no local override When an ingest
    folds a roaming row for an unset key Then the next published state
    carries the merged effective snapshot (one `UpdateSettings`
    application, no restart) — verified by seam test.
  - AC-2: Given a local override for the key When the same ingest
    lands Then the effective value is unchanged and the row's posture
    becomes both-present — verified by fold test.

### US-3 — A locally set key stays device-authoritative

- **Story**: As a device owner who deliberately set a value in my
  config file, I want my value to keep winning over the fleet's, so
  that fleet defaults never silently clobber a deliberate local choice.
- **Platforms**: both
- **Entry points**: pre-existing config file content; the merge reads
  the toml layer's explicit keys (env and defaults are not "locally
  set" for merge purposes — env already overrides the effective value
  by its own layer).
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given an explicit toml-layer key and a roaming row with a
    newer clock When the merge runs Then the device's config value
    runs and the posture is both-present with the differs badge
    (ruled 2026-12-17, Decision 33: the explicit config value is
    device-authoritative; the newer clock decides only the fleet's
    row) — verified by fold test.
  - AC-2: Given a key set only by env override (no toml value, no
    default change) When a roaming row lands Then the env value still
    wins the effective run and the merge fills the layer beneath it —
    verified by seam test.

### US-4 — The settings view shows where fleet and device disagree (badge + banner, ruled Q2 A+B)

- **Story**: As a desktop user looking at my settings, I want to see
  when the fleet has set a value my device is not using — at a glance
  (a banner counting the differing preferences) and at each key (a
  badge naming the fleet value) — so that I can decide per key whether
  to keep my local value or take the fleet's, and walk the differences
  without hunting.
- **Platforms**: desktop
- **Entry points**: the Settings view's roam-set rows (the existing
  facts/field grammar gains the roaming posture) and the view's top
  banner (mounted iff ≥1 key differs); CLI `config facts`.
- **Priority**: P1 (display), the treatment ruled Q2 = A+B together.
- **Acceptance**:
  - AC-1: Given both-present posture with differing values When the
    settings view renders Then the row carries the typed roaming
    posture and the fleet value (badge; the fold is an enum, never
    label text) — verified by presentation fold test.
  - AC-2: Given local-only or roaming-only posture When the view
    renders Then the row shows that posture (or no marker, per the
    quiet class) — verified by presentation fold test.
  - AC-3: Given ≥1 differing key When the view renders Then the banner
    mounts with the differing count; given 0 differing keys it does
    not mount — verified by journey test.
  - AC-4: Given the banner mounted When the ring button is picked Then
    the view scrolls to the next differing setting and focuses it, in
    roam-set order, wrapping (two picks reach the second differing
    setting) — verified by journey test.

### US-5 — Adopt a fleet-set value per key

- **Story**: As a desktop user who sees a fleet value I prefer, I want
  to adopt it with one click, so that my device falls in line without
  hand-editing the config file.
- **Platforms**: desktop (GUI); the CLI twin `config adopt <key>` is
  the kiosk-surface path
- **Entry points**: the row's Adopt pick (callback per Q2's ruled
  treatment); CLI `config adopt <key>`.
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given both-present posture When the Adopt pick commits Then
    the local toml-layer override is removed (the landed overlay
    remove path), the next merge pass fills the key from the roaming
    home, and the row's posture becomes roaming-only — verified by
    journey test.
  - AC-2: Given a pending settings request When Adopt is picked Then
    the pick refuses typed through the busy lane (the landed
    `RequestPending` grammar) — verified by journey test.
  - AC-3: Given no roaming row for a key When Adopt is somehow
    dispatched Then it refuses typed (nothing to adopt) — verified by
    seam test.

### US-7 — A local edit publishes to the fleet (ruled Q1 two-way)

- **Story**: When I change a preference on this device — in the
  settings view's editor for a roam-set key, in the config file, or
  via `config set` — I want that change to propagate to my other
  devices, so that the fleet's settings are established by the changes
  I make anywhere.
- **Platforms**: both
- **Entry points**: any local write of a roam-set key — a settings
  view editor commit (the landed `general-committed` / pick funnels,
  the primary path per Decision 24), the CLI `config set`, or an
  external config-file edit folded by the landed live reload.
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given a local write of a roam-set key When the app lane's
    re-merge pass runs Then it stamps a fresh clock and dispatches
    `PublishRoamingSetting`; the engine folds per-key LWW, persists
    via `UpsertRoamingSetting`, and publishes — verified by seam test.
  - AC-2: Given the device offline When the publish lands Then the
    roaming home persists the row locally and the transport forwards
    it on its next cycle (store-and-forward, no new queue) — verified
    by seam test.
  - AC-3: Given a concurrent fleet edit of the same key with a later
    clock When both sides exchange Then the later clock wins on both
    devices and the older write is skipped stale (ties to the import)
    — verified by fold test (the landed LWW laws, unchanged).
  - AC-4: Given a write whose value equals the current roaming row
    When the publish is stamped Then it is a silent no-op (no batch,
    no publish) — verified by seam test.

### US-6 — Kiosk consumption gate (display-only platform)

- **Story**: When a kiosk is provisioned by a fleet-set home, I want
  the preferences to apply with no editor and no restart, so that the
  appliance behaves like the fleet without a per-device setup walk.
- **Platforms**: kiosk
- **Entry points**: boot hydration + live ingest (US-1/US-2 paths); no
  kiosk affordance exists or is added.
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given kiosk mode When a roaming row folds Then the effective
    settings change exactly as on desktop and no settings-view
    affordance mounts (the kiosk gate: every GUI verb of this plan
    renders absent) — verified by kiosk gate test.

## 4. Journey specs

<!-- US-1/US-2/US-3/US-6 are boot/ingest behaviours: their journeys are
     short (no user affordance starts them) but each step still carries
     an escape. US-4 has the two-frontend display journey plus the
     ruled banner and ring scroll. US-5 is the interactive adopt
     journey; US-7 is the publish journey (started by a local write,
     not by a UI affordance). -->

### US-1 — Boot merge fills unset keys

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-1/S1 | snapshot mint (app lane, no widget) | — (boot) | — internal merge pass (no command; the mint precedes the first publish) | unset roam-set keys fill from the roaming home before the engine's first publish | a roaming value that fails validation at the merge boundary keeps the key's default — the fold never invents a value |
| US-1/S2 | effective settings (display via `config get`) | — (display only) | — display only | the published snapshot carries the merged values | the merge pass itself fails (I/O at the overlay read): the last-known-good snapshot stands, the boot continues with config-only values |

### US-2 — Live re-merge on ingest

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-2/S1 | sync ingest (no affordance) | — (ingest) | — internal (the landed ingest arm folds the row, `actor.rs:1497`) | the roaming home changes and the state publishes | the row is stale (older/equal clock): the fold skips it, no publish-side change |
| US-2/S2 | effective settings (display) | — | `StateCommand::UpdateSettings` (the whole-snapshot apply) | the app lane observes the changed roaming home, re-merges, applies | a no-op ingest (home unchanged) stays silent — no re-merge, no apply |

### US-3 — The explicit config value runs where both exist

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-3/S1 | effective settings (display) | — (display only) | — internal merge pass | where the config layer and a roaming row both exist, the device's explicitly set config value runs (ruling 2026-12-17, Decision 33); the posture folds to both-present | the config decode fails for the key: the config value still runs (the decode is pre-validated; a failure is a config-level error surfaced by the landed config reload lane, not the merge) |
| US-3/S2 | effective settings (display) | — (display only) | — internal merge pass | an env-overridden key keeps the env value above whatever the merge fills beneath it | the env var is unset: the next config re-read lets the merged value take effect (the landed env re-read path, no new machinery) |

### US-4 — Divergence display, both frontends (badge + banner + ring, ruled Q2 A+B)

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-4/S1 | Settings view, the roam-set rows | — (display only) | — display only | each row folds its typed `RoamingPosture` (the badge + inline fleet value; both caption halves mint by the one producer's human form — Decision 56, #2036) | an unknown/total fold gap renders the quiet class (no marker) — the fold is total over the enum, a gap is a fold-test failure |
| US-4/S2 | CLI `config facts` | — (display only) | — display only | the facts rows carry the same posture column (the one producer's second frontend) | a posture-less key (not in the roam-set) renders no posture cell — absence is the dash |
| US-4/S3 | Settings view top banner | — (display only) | — display only | the banner mounts iff ≥1 key differs and carries the differing count | 0 differing keys: the banner does not mount (absence is the ruled quiet class) |
| US-4/S4 | the banner's one ring button | Pick "next differing setting" | — display only (pure navigation; no command dispatches) | the view scrolls to the next differing setting in roam-set order and focuses it, wrapping after the last | 1 differing key: every pick lands on the same key (a ring of one); the differing set shrinks mid-walk (an Adopt or a publish lands): the ring re-derives from the live fold, never scrolls to a stale key |

### US-7 — A local edit publishes to the fleet

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-7/S1 | a local write path — the settings view's roam-set editor commit (primary), the CLI `config set`, or a config-file edit | edit a roam-set key | — (the landed commit funnels / write + live-reload paths; no new affordance) | the app lane's re-merge pass observes the changed value (its own apply, or a foreign edit via the reload diff) | the write fails validation at the field mirror/overlay/CLI gate: the landed typed refusal stands, nothing publishes |
| US-7/S2 | app lane, the publish stamp | — | `StateCommand::PublishRoamingSetting` (fresh clock stamped by the app lane's injected Clock) | the engine folds per-key LWW into the roaming home | the value equals the current row: silent no-op, no batch, no publish |
| US-7/S3 | engine + storage | — | the landed `UpsertRoamingSetting` persistence batch + publish | the row persists locally and the transport forwards it on its next cycle | offline: the batch still commits (store-and-forward); the transport forwards later — no new queue |
| US-7/S4 | the fleet's devices | — | — display only | each peer's ingest folds the row (ties-to-import), re-merges, and the effective value updates live | a peer's older local write is skipped stale; the newer clock won — convergence per the landed fold laws |

### US-5 — Adopt a fleet-set value (the interactive journey)

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-5/S1 | Settings view, a roam-set row in both-present posture with differing values | Pick Adopt on the row | `UiRequest::AdoptRoamingSetting(key)` | The busy lane arms; the adapter stages the overlay remove | A pending request refuses typed (`SettingsError::RequestPending`, the busy lane renders it) |
| US-5/S2 | adapter seam | — | overlay write: remove the toml-layer key (the landed `remove_key` path, `settings_overlay.rs:609`) | Prove-and-write succeeds; the local config decode drops the key | The prove/write fails typed; the row keeps both-present posture, an error surfaces in the outcome lane |
| US-5/S3 | app-lane merge pass | — | `StateCommand::UpdateSettings` (the whole-snapshot apply) | The roaming value now fills the key; the published snapshot carries it; the row re-derives to roaming-only | The merge finds no roaming row (row vanished between stages): refuses typed, posture falls back to local-only, nothing applied |
| US-5/S4 | settings view | — | — display only | The row re-renders in roaming-only posture; the outcome lane reports the adopt applied | An ingest folding a newer local-key row mid-journey re-renders the posture before S4 — the render is idempotent, no queued state |

## 5. Interaction flows

### US-6 — Kiosk consumption gate

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-6/S1 | kiosk runtime (no affordance) | — (boot/ingest) | — internal (the same US-1/US-2 merge paths) | fleet values apply identically to desktop; nothing renders | the same escapes as US-1/S1-S2 (the merge is platform-invariant) |
| US-6/S2 | the kiosk UI | — (display only) | — display only | the gate: none of this plan's GUI affordances mounts on kiosk | the gate test fails loudly if any affordance mounts — a structural pin, never a skip |

```mermaid
flowchart TD
  ING[Sync ingest folds roaming row<br/>(actor.rs ingest arm)] --> PUB{roaming home changed?}
  PUB -- no --> QUIET[silent, no re-merge]
  PUB -- yes --> REMERGE[app-lane re-merge pass]
  BOOT[Boot: snapshot mint] --> REMERGE
  REMERGE --> PERKEY{per roam-set key: explicit toml value?}
  PERKEY -- yes --> LOCAL[config value runs<br/>posture both-present]
  PERKEY -- no --> ROAM{roaming row?}
  ROAM -- yes --> FILL[roaming value runs<br/>posture roaming-only]
  ROAM -- no --> DEF[default runs<br/>posture local-only]
  LOCAL --> APPLY[UpdateSettings whole-snapshot apply]
  FILL --> APPLY
  DEF --> APPLY
  APPLY --> UI[Settings view rows re-derive posture]
  UI -- "Adopt pick (desktop)" --> ADOPT[US-5/S1..S4 journey]
  LOCALWRITE[Local roam-set write<br/>settings editor commit / config set / config file] --> STAMP[US-7/S2 app lane stamps a fresh clock<br/>PublishRoamingSetting]
  STAMP --> FOLD[US-7/S3 engine folds per-key LWW<br/>+ UpsertRoamingSetting batch + publish]
  FILL --> APPLY
  FOLD --> SYNC[transport forwards next cycle<br/>store-and-forward offline]
  SYNC --> ING
```

No overlay/editor/modal is added beyond the row badge + banner + pick,
so no stateDiagram is needed; the adopt journey's internal states are
S1–S4's escape column, the publish journey's are S1–S4's escapes.

## 6. Wiring inventory

| ID | Surface file | Widget | Callback | Adapter seam | ActionId | Commands | Row addressing | Journey steps | Test |
|---|---|---|---|---|---|---|---|---|---|
| W-1 | `crates/taskboard-app/src/ui.rs` | — (snapshot mint, no widget) | — (pure function) | `settings_snapshot_from_config` grows the merge input (the roaming home + the toml-layer explicit set); the publish stamp rides the same pass | — | UpdateSettings | — | US-1/S1, US-1/S2, US-2/S1, US-2/S2, US-3/S1, US-3/S2, US-6/S1 | `crates/taskboard-app/src/ui.rs::us1_s1_merge_fills_unset_keys_from_roaming_home` `crates/taskboard-app/src/ui.rs::us1_s2_merge_failure_keeps_last_known_good_snapshot` `crates/taskboard-state/src/actor.rs::us2_s1_stale_roaming_row_is_skipped_without_a_change_publish` `crates/taskboard-app/src/ui.rs::us2_s2_changed_roaming_home_remerges_and_applies` `crates/taskboard-app/src/ui.rs::us3_s1_explicit_toml_key_wins_and_marks_both_present` `crates/taskboard-app/src/ui.rs::us3_s2_env_layer_wins_above_the_merge` `crates/taskboard-app/src/ui.rs::us6_s1_kiosk_merge_is_platform_invariant` |
| W-7 | `crates/taskboard-ui-slint/ui/views/settings-view.slint` | the top banner (the differing count + one ring button); the ring pick is window-level, adapter-mounted; pure navigation — scrolls + focuses the next differing row, wraps | `settings-roaming-differs-next-picked` | `adapter.rs::roaming_differs_next_picked` (derives the differing ring from the posture fold; no command dispatches) | — | — (display only — scroll/focus navigation) | `ItemAddr::Settings(key)` — the ring's targets are the differing rows | US-4/S3, US-4/S4 | `crates/taskboard-ui-slint/tests/journeys/roaming_settings_journeys.rs::us4_s3_banner_mounts_iff_a_key_differs` `crates/taskboard-ui-slint/tests/journeys/roaming_settings_journeys.rs::us4_s4_ring_button_scrolls_and_focuses_the_next_differing_row` |
| W-8 | `crates/taskboard-app/src/ui.rs` (the publish stamp, beside the re-merge) + `crates/taskboard-domain/src/messages.rs` | — (no widget; the write paths are the affordance) | — | the re-merge pass detects a changed config-layer roam-set value and stamps `clock = Clock::now()` | — | PublishRoamingSetting | — | US-7/S1, US-7/S2, US-7/S3, US-7/S4 | `crates/taskboard-app/src/ui.rs::us7_s1_local_roam_set_write_stamps_and_publishes` `crates/taskboard-app/src/ui.rs::us7_s2_publish_offline_persists_and_forwards_next_cycle` `crates/taskboard-domain/src/settings.rs::us7_s3_concurrent_fleet_edit_fresher_clock_wins_stale_skipped` `crates/taskboard-app/src/ui.rs::us7_s4_equal_value_publish_is_a_silent_no_op` |
| W-2 | `crates/taskboard-ui-slint/ui/views/settings-view.slint` | the roam-set rows' posture badge (the `SettingsFactRow` grammar's new typed field) | — (display only; no callback installs) | `adapter.rs` settings projection (the fold that derives the posture enum per key) | — | — (display only — a badge, not a verb) | `ItemAddr::Settings(key)` — the row is addressed by the roam-set key name | US-4/S1 | `crates/taskboard-ui-slint/tests/journeys/roaming_settings_journeys.rs::us4_s1_posture_badge_folds_the_typed_enum` |
| W-3 | `crates/taskboard-ui-slint/ui/views/settings-view.slint` | the row's Adopt pick (window-level, adapter-mounted) | `settings-roaming-adopt-picked` | `adapter.rs::roaming_adopt_picked` | — (Settings rows carry no ActionId; the request is the verb) | AdoptRoamingSetting | `ItemAddr::Settings(key)` | US-5/S1, US-5/S2, US-5/S3, US-5/S4 | `crates/taskboard-ui-slint/tests/journeys/roaming_settings_journeys.rs::us5_s1_adopt_pick_dispatches_per_key_request` `crates/taskboard-ui-slint/tests/journeys/roaming_settings_journeys.rs::us5_s2_adopt_refuses_while_request_pending` `crates/taskboard-ui-slint/tests/journeys/roaming_settings_journeys.rs::us5_s3_adopt_without_a_roaming_row_refuses_typed` `crates/taskboard-ui-slint/tests/journeys/roaming_settings_journeys.rs::us5_s4_adopt_rerenders_roaming_only_posture` |
| W-4 | `crates/taskboard-app/src/commands/config.rs` | — (CLI twin) | — | the knob table grows `config adopt <key>` → the same remove+re-merge path as W-3 | — | AdoptRoamingSetting | — | US-5/S3 | `crates/taskboard-app/src/commands/config.rs::us5_s3_cli_adopt_removes_the_local_override` |
| W-5 | `crates/taskboard-app/src/ui.rs` | — (facts producer) | — | `settings_facts` gains the roaming posture column (the one producer's two frontends: settings view + `config facts`) | — | — (display only) | — | US-4/S2 | `crates/taskboard-app/src/ui.rs::us4_s2_facts_carry_the_roaming_posture` |
| W-6 | `crates/taskboard-ui-slint/tests/journeys/roaming_settings_journeys.rs` | — (kiosk gate, no widget) | — (no callback; the gate asserts absence) | — (the gate inspects the mounted surface) | — | — (display only — the gate pins that nothing mounts) | — | US-6/S2 | `crates/taskboard-ui-slint/tests/journeys/roaming_settings_journeys.rs::us6_s2_kiosk_mounts_no_settings_affordance` |

## 7. Command-contract delta

| Kind | Name | Payload sketch | Journeys |
|---|---|---|---|
| UiRequest | `AdoptRoamingSetting` | `key: String` (one arm per request; the adapter validates roam-set membership and both-present posture before staging) | US-5/S1, US-5/S3 (the CLI twin rides the same lane) |
| StateCommand | `PublishRoamingSetting` (ruled Q1) | `value: RoamingSettingValue`, `clock: DateTime<Utc>` — stamped by the app lane's injected Clock at the local-write boundary; the engine folds per-key LWW, persists via the landed `UpsertRoamingSetting`, publishes | US-7/S1..S4 |
| StateCommand | `UpdateSettings` (existing — no new variant) | the whole-snapshot apply; the merge's output vehicle | US-1/S2, US-2/S2, US-3/S1, US-3/S2, US-6/S1, US-5/S3 |

No new `ActionId`: the Settings surface's verbs are requests, not
keymap-bound actions (the census `settings.knob_set` precedent).

## 8. Verification plan

- **Journey tests** (step-ID-named,
  `crates/taskboard-ui-slint/tests/journeys/roaming_settings_journeys.rs`):
  `us4_s1_posture_badge_folds_the_typed_enum`,
  `us4_s2_quiet_postures_render_no_marker` (the US-4/S2 CLI-twin facts
  posture rides `crates/taskboard-app/src/ui.rs::us4_s2_facts_carry_the_roaming_posture`),
  `us4_s3_banner_mounts_iff_a_key_differs`,
  `us4_s4_ring_button_scrolls_and_focuses_the_next_differing_row`,
  `us5_s1_adopt_pick_dispatches_per_key_request`,
  `us5_s2_adopt_refuses_while_request_pending`,
  `us5_s3_adopt_without_a_roaming_row_refuses_typed`,
  `us5_s4_adopt_rerenders_roaming_only_posture`,
  `us6_s2_kiosk_mounts_no_settings_affordance`.
- **Seam tests** (publish path):
  `crates/taskboard-app/src/ui.rs::us7_s1_local_roam_set_write_stamps_and_publishes`,
  `crates/taskboard-app/src/ui.rs::us7_s2_publish_offline_persists_and_forwards_next_cycle`,
  `crates/taskboard-domain/src/settings.rs::us7_s3_concurrent_fleet_edit_fresher_clock_wins_stale_skipped`,
  `crates/taskboard-app/src/ui.rs::us7_s4_equal_value_publish_is_a_silent_no_op`.
- **Seam tests** (state actor):
  `crates/taskboard-state/src/actor.rs::us2_s1_stale_roaming_row_is_skipped_without_a_change_publish`.
- **Seam tests** (app lane):
  `crates/taskboard-app/src/ui.rs::us1_s1_merge_fills_unset_keys_from_roaming_home`,
  `crates/taskboard-app/src/ui.rs::us1_s2_merge_failure_keeps_last_known_good_snapshot`,
  `crates/taskboard-app/src/ui.rs::us2_s2_changed_roaming_home_remerges_and_applies`,
  `crates/taskboard-app/src/ui.rs::us3_s1_explicit_toml_key_wins_and_marks_both_present`,
  `crates/taskboard-app/src/ui.rs::us3_s2_env_layer_wins_above_the_merge`,
  `crates/taskboard-app/src/ui.rs::us6_s1_kiosk_merge_is_platform_invariant`,
  `crates/taskboard-app/src/commands/config.rs::us5_s3_cli_adopt_removes_the_local_override`.
- **Fold/presentation tests**: the posture enum
  (`RoamingPosture`: `LocalOnly | RoamingOnly | BothPresent{ differs }`)
  — enum assertions, never label text; the merge is a pure function
  over (toml-explicit map, roaming home) with typed per-key outcomes.
- **Structural invariant (Decision 24 guard)**:
  `every_roaming_setting_has_an_editor_seam` in
  `crates/taskboard-ui-slint/src/ui.rs` — walks `ROAMING_SETTING_NAMES`
  (`crates/taskboard-domain/src/settings.rs:816`) and asserts each
  name maps to an editor seam in the settings view's registry: the
  `GeneralField` text-field lattice (`DayStart`, `ReminderBefore`,
  `DueSoonDays`, `UpcomingDays`, `ReviewWindowShortDays`,
  `ReviewWindowLongDays`, `SnoozePostponeMins`, `SnoozeSpansMins`,
  `AlarmWindowSnoozeMins`, `TimerPresetMins`, the four focus minute
  fields = `focus_timing`) plus the pick seams (`RemindersEnabled`,
  `FocusEnabled`, `FocusChain`, `FocusNotify`) — a future roamer
  cannot land read-only (the domain exact-list pin's UI twin).
- **Kiosk gates**: `us6_s1_kiosk_merges_and_mounts_no_settings_affordance`
  — every GUI verb of this plan renders absent on kiosk; the merge
  itself is platform-invariant.
- **Manual**: the ruled badge + banner + ring treatment per
  palette/scale is judged on the mockup sheet + the golden re-baseline
  at the UI chunk (the goldens this plan expects to change:
  `settings-1.0-{600,1000,1500}.png` and
  `settings-light-1.0-1000.png` — cause: the roam-set rows gain the
  posture badge AND the banner mounts above the rows;
  `settings-account-cascade-overlay-1.0-1000.png` unchanged unless the
  ruled treatment touches the facts composition). Stage 3's
  walkthrough protocol covers the sheet's ruled treatment, including
  the ring button's scroll/focus/wrap behaviour.

## 9. Definition of done

- [ ] `scripts/ux-coverage.sh <this file> --gate --root .` exits 0
      (post-acceptance, at the dispatch plan's stage 2; the DRAFT
      pre-implementation run reports journey rows MISSING)
- [ ] Every P1 story's journey completes end-to-end including escapes
- [ ] Walkthrough protocol executed at stage 3; findings resolved or homed
- [ ] All matrix absences carry rulings; census updated
- [ ] Non-goals filed as backlog issues (none new this round: all six
      rulings R-1..R-6 are closed — Decisions 23–24 — and the only
      pending gate is the operator's acceptance of this plan; the rest
      reference existing homes)

## 10. Numbered ruling questions — ALL RULED (Decisions 23–24, 2026-12-16)

- **Q1 — RULED: publish-back (two-way).** A local edit publishes with a
  fresh clock and propagates; the operator's rationale: fleet settings
  come into existence only by a user changing them on one device.
  Design: §1's publish path. Shape: US-7.
- **Q2 — RULED: A + B together.** The per-row badge with the inline
  fleet value and an Adopt pick AND a top banner ("X preferences
  differ from the fleet settings") whose one button scrolls the view
  to the next differing setting in a ring (wraps). Shape: US-4/S3-S4,
  W-7.
- **Q3 — RULED: one click per setting; no adopt-all.** Shape: US-5.
- **Q4 — RULED: the 15-key roam-set confirmed as landed** (the
  plain-language list stands as printed on the mockup sheet §4).
- **Q5 — RULED: kiosk confirmed.** The merge applies silently; a kiosk
  CAN change roam-set keys — only via its host's config file or the
  CLI (it has no settings editor) — and such edits publish silently
  the same as any local write; no kiosk UI exists or is added.
- **Q6 — RULED (Decision 24, 2026-12-16): MOOT.** "All settings that
  are fleet synced should be editable in the UI" — and they already
  are: every one of the 15 roam-set keys has an editor in the settings
  view (landed 2026-11-04; the read-only rows are device facts that do
  not roam). Closed shape: every roam-set key has an editor and every
  edit there publishes (the publish path hooks the existing commit
  funnels). Guard: the invariant test
  `every_roaming_setting_has_an_editor_seam` (§8) fails first if a
  future roamer lands without an editor.
