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
- **Status**: DRAFT — awaiting operator acceptance. Every open GUI /
  behaviour decision is a numbered ruling question (§ below and on the
  mockup sheet); nothing here is normative until the operator rules.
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
3. **Publish-back — an open operator question, not an assumption**
   (Q1 / R-1): whether a *local* edit of a roam-set key also publishes
   into the roaming home with a fresh clock (full two-way roam-set),
   or this round stays receive-only. This plan's default posture is
   **receive-only** (recommendation and costs under R-1); the merge
   design below is written so publish-back can be added later as a
   new command plus one merge-source change without reworking the
   surfacing work.

**Merge semantics (the design the journeys assume — pending
acceptance):** the merge lives in the app lane, the owner of the
config-overlay knowledge. Per roam-set key, three postures:

- **Local-only** — the key is explicitly set in the device's config
  file (the toml layer, not env or default) and no roaming row (or a
  stale one) exists: the config value runs, unchanged.
- **Roaming-only** — no explicit config-layer value and a roaming row
  exists: the roaming value runs (this is the new adoption path).
- **Both present** — an explicit config-layer value AND a roaming row:
  the ruling space is Q1/Q4. With per-key clocks to decide, the local
  write must stamp a clock — which *is* publish-back (R-1). Under the
  recommended receive-only ruling, **local always wins** where both
  exist (device-authoritative, the #685 §1 posture verbatim); the
  divergence badge tells the user a fleet value exists and *Adopt*
  converts the key to roaming-only by removing the local override.
  Env-locked keys never change posture by merging (the env layer
  still overrides the effective value; the badge reflects the
  config/roaming divergence beneath it, as `env-locked` already
  composes with the editor today).

Re-merge triggers: boot hydration, and every published state whose
`roaming` home changed (the ingest arm publishes after folding —
`actor.rs:1497–1498` — so a mid-session fleet edit applies live, no
restart). The re-merge mints the effective snapshot and applies it
through the landed whole-snapshot `UpdateSettings` path — the app lane
stays the snapshot's single writer, per the #685 law.

**Non-goals (each with a home):**

- **Publish-back is not assumed** — it is Q1/R-1. If ruled yes it
  enters this round's scope as a ruled amendment; if ruled no it is
  recorded as future work on #701, not a backlog duplicate.
- **No new settings editors** — this round adds divergence display and
  adopt; the editable knob family (`settings.knob_set` in the census)
  is unchanged. Whether any *new* editor work rides this round is Q6.
- **No kiosk divergence UI** — the kiosk has no settings view; fleet
  values apply silently (R-5). The web kiosk dashboard is display-only
  today and gains nothing this round.
- **No global adopt-all affordance in the first slice** — Q3 rules
  per-key vs global; the plan nominates per-key (R-3) with adopt-all as
  the ruled alternative.
- **Roam-set membership is not renegotiated** — the 15-key list is
  pinned as data in the domain (settings.rs:814, the exact-list test);
  adding/removing a key is a future domain change that fails the pin
  first, never a UI decision. Q4 asks the operator to *confirm the
  list* in plain language, not to edit it here.

## 2. Capability × surface matrix

| Capability | Board | TaskDetail | Today | Review | Settings | Capture | CLI |
|---|---|---|---|---|---|---|---|
| settings.roaming_merge | — (R-5) | — (R-5) | — (R-5) | — (R-5) | D+ (US-1/US-2/US-3 — the merge itself is invisible except through effective values) | — (R-5) | U (effective values visible through `config get`) |
| settings.roaming_divergence_display | — (R-5) | — (R-5) | — (R-5) | — (R-5) | D (US-4 — the per-row roaming badge + fleet value) | — (R-5) | E (`config facts` gains the roaming column, the one producer's second frontend) |
| settings.roaming_adopt | — (R-5) | — (R-5) | — (R-5) | — (R-5) | E (US-5 — the per-key Adopt pick) | — (R-5) | E (CLI twin `config adopt <key>`, the kiosk-surface escape hatch) |
| settings.roaming_publish | — (R-5) | — (R-5) | — (R-5) | — (R-5) | — (R-1, ruled out unless Q1 = yes) | — (R-5) | — (R-1) |

**Rulings** (every deliberate absence):

| ID | Ruling | Reason | Home |
|---|---|---|---|
| R-1 | Publish-back (local edit → roaming home) is an operator question, recommended **receive-only** for this round | Receive-only is strictly simpler: no local-write clock ledger, no feedback loop where two devices fight over a key, no risk of a kiosk's boot defaults churning the fleet home. Costs of yes: a new engine command (`PublishRoamingSetting`), a clock stamp on every local overlay write, and a defined conflict answer (per-key LWW already exists — the fold's ties-to-import guard). | Q1 on the mockup sheet; if yes, amended into this plan before acceptance |
| R-2 | Divergence surfacing is a per-row badge naming the fleet value, not a banner and not silence | The env-locked badge precedent (`settings-view.slint::SettingsFactRow.env-locked`) is the row's established per-key fact grammar; a banner scales badly (15 keys, mixed postures) and silence hides the feature. Q2 rules the exact treatment. | Q2 on the mockup sheet |
| R-3 | Adoption is per key, one click, in the row (Adopt pick); no global adopt-all in the first slice | Per-key matches the per-key clock model and the armed-strip-free low-risk grammar (adopting is not destructive — the local value is recoverable by editing). Q3 rules; adopt-all can be a ruled add-on. | Q3 on the mockup sheet |
| R-4 | The roam-set is the landed 15-key pin (Q4 confirms it in plain language; no membership change in this round) | The classification (user intent roams, machine facts stay local) was settled at the DR-9 design afternoon and is pinned by the domain data test — `crates/taskboard-domain/src/settings.rs` `roaming_setting_names_is_exactly_the_classified_list`. | Q4 on the mockup sheet (confirmation, not change) |
| R-5 | Kiosk: the merge applies (it lives below the UI) with zero divergence UI; every GUI affordance in this plan is desktop-only | The kiosk runs no settings editor (#685); display-only surfacing there has no surface to land on. The CLI twin and `config get` are the kiosk operator's windows. | Q5 on the mockup sheet (confirmation) |
| R-6 | UI settings editing does NOT enter scope with this round; the existing knob family is untouched | The editors exist and work (the census `settings.knob_set` family); this round's user-visible delta is consumption + divergence, not new edit verbs. | Q6 on the mockup sheet |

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
    newer clock When the merge runs Then the config value runs and the
    posture is both-present (receive-only ruling; Q1/R-1 may amend the
    winner to per-key clock) — verified by fold test.
  - AC-2: Given a key set only by env override (no toml value, no
    default change) When a roaming row lands Then the env value still
    wins the effective run and the merge fills the layer beneath it —
    verified by seam test.

### US-4 — The settings view shows where fleet and device disagree

- **Story**: As a desktop user looking at my settings, I want to see
  when the fleet has set a value my device is not using, so that I can
  decide per key whether to keep my local value or take the fleet's.
- **Platforms**: desktop
- **Entry points**: the Settings view's roam-set rows (the existing
  facts/field grammar gains the roaming posture); CLI `config facts`.
- **Priority**: P1 (display), the exact visual treatment is Q2.
- **Acceptance**:
  - AC-1: Given both-present posture with differing values When the
    settings view renders Then the row carries the typed roaming
    posture and the fleet value (badge treatment per Q2; the fold is
    an enum, never label text) — verified by presentation fold test.
  - AC-2: Given local-only or roaming-only posture When the view
    renders Then the row shows that posture (or no marker, per Q2's
    treatment of the quiet class) — verified by presentation fold test.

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
     an escape. US-4 has the two-frontend display journey. US-5 is the
     one interactive journey. -->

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

### US-3 — Local override wins where both exist

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-3/S1 | effective settings (display) | — (display only) | — internal merge pass | an explicit toml-layer key runs despite a newer-clock roaming row; the posture folds to both-present | the config decode fails for the key: the config value still runs (the decode is pre-validated; a failure is a config-level error surfaced by the landed config reload lane, not the merge) |
| US-3/S2 | effective settings (display) | — (display only) | — internal merge pass | an env-overridden key keeps the env value above whatever the merge fills beneath it | the env var is unset: the next config re-read lets the merged value take effect (the landed env re-read path, no new machinery) |

### US-4 — Divergence display, both frontends

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-4/S1 | Settings view, the roam-set rows | — (display only) | — display only | each row folds its typed `RoamingPosture` (the badge per Q2's ruled treatment) | an unknown/total fold gap renders the quiet class (no marker) — the fold is total over the enum, a gap is a fold-test failure |
| US-4/S2 | CLI `config facts` | — (display only) | — display only | the facts rows carry the same posture column (the one producer's second frontend) | a posture-less key (not in the roam-set) renders no posture cell — absence is the dash |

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
```

No overlay/editor/modal is added beyond the row badge + pick, so no
stateDiagram is needed; the adopt journey's internal states are
S1–S4's escape column.

## 6. Wiring inventory

| ID | Surface file | Widget | Callback | Adapter seam | ActionId | Commands | Row addressing | Journey steps | Test |
|---|---|---|---|---|---|---|---|---|---|
| W-1 | `crates/taskboard-app/src/ui.rs` | — (snapshot mint, no widget) | — (pure function) | `settings_snapshot_from_config` grows the merge input (the roaming home + the toml-layer explicit set) | — | UpdateSettings | — | US-1/S1, US-1/S2, US-2/S1, US-2/S2, US-3/S1, US-3/S2, US-6/S1 | `crates/taskboard-app/src/ui.rs::us1_s1_merge_fills_unset_keys_from_roaming_home` `crates/taskboard-app/src/ui.rs::us1_s2_merge_failure_keeps_last_known_good_snapshot` `crates/taskboard-state/src/actor.rs::us2_s1_stale_roaming_row_is_skipped_without_a_change_publish` `crates/taskboard-app/src/ui.rs::us2_s2_changed_roaming_home_remerges_and_applies` `crates/taskboard-app/src/ui.rs::us3_s1_explicit_toml_key_wins_and_marks_both_present` `crates/taskboard-app/src/ui.rs::us3_s2_env_layer_wins_above_the_merge` `crates/taskboard-app/src/ui.rs::us6_s1_kiosk_merge_is_platform_invariant` |
| W-2 | `crates/taskboard-ui-slint/ui/views/settings-view.slint` | the roam-set rows' posture badge (the `SettingsFactRow` grammar's new typed field) | — (display only; no callback installs) | `adapter.rs` settings projection (the fold that derives the posture enum per key) | — | — (display only — a badge, not a verb) | `ItemAddr::Settings(key)` — the row is addressed by the roam-set key name | US-4/S1 | `crates/taskboard-ui-slint/tests/journeys/roaming_settings_journeys.rs::us4_s1_posture_badge_folds_the_typed_enum` |
| W-3 | `crates/taskboard-ui-slint/ui/views/settings-view.slint` | the row's Adopt pick | `roaming-adopt-picked` (window-level, adapter-mounted) | `adapter.rs::roaming_adopt_picked` | — (Settings rows carry no ActionId; the request is the verb) | AdoptRoamingSetting | `ItemAddr::Settings(key)` | US-5/S1, US-5/S2, US-5/S3, US-5/S4 | `crates/taskboard-ui-slint/tests/journeys/roaming_settings_journeys.rs::us5_s1_adopt_pick_dispatches_per_key_request` `crates/taskboard-ui-slint/tests/journeys/roaming_settings_journeys.rs::us5_s2_adopt_refuses_while_request_pending` `crates/taskboard-ui-slint/tests/journeys/roaming_settings_journeys.rs::us5_s3_adopt_without_a_roaming_row_refuses_typed` `crates/taskboard-ui-slint/tests/journeys/roaming_settings_journeys.rs::us5_s4_adopt_rerenders_roaming_only_posture` |
| W-4 | `crates/taskboard-app/src/commands/config.rs` | — (CLI twin) | — | the knob table grows `config adopt <key>` → the same remove+re-merge path as W-3 | — | AdoptRoamingSetting | — | US-5/S3 | `crates/taskboard-app/src/commands/config.rs::us5_s3_cli_adopt_removes_the_local_override` |
| W-5 | `crates/taskboard-app/src/ui.rs` | — (facts producer) | — | `settings_facts` gains the roaming posture column (the one producer's two frontends: settings view + `config facts`) | — | — (display only) | — | US-4/S2 | `crates/taskboard-app/src/ui.rs::us4_s2_facts_carry_the_roaming_posture` |
| W-6 | `crates/taskboard-ui-slint/tests/journeys/roaming_settings_journeys.rs` | — (kiosk gate, no widget) | — (no callback; the gate asserts absence) | — (the gate inspects the mounted surface) | — | — (display only — the gate pins that nothing mounts) | — | US-6/S2 | `crates/taskboard-ui-slint/tests/journeys/roaming_settings_journeys.rs::us6_s2_kiosk_mounts_no_settings_affordance` |

## 7. Command-contract delta

| Kind | Name | Payload sketch | Journeys |
|---|---|---|---|
| UiRequest | `AdoptRoamingSetting` | `key: String` (one arm per request; the adapter validates roam-set membership and both-present posture before staging) | US-5/S1, US-5/S3 (the CLI twin rides the same lane) |
| StateCommand | `UpdateSettings` (existing — no new variant) | the whole-snapshot apply; the merge's output vehicle | US-1/S2, US-2/S2, US-3/S1, US-3/S2, US-6/S1, US-5/S3 |
| UiRequest | `PublishRoamingSetting` (ONLY if Q1 is ruled yes) | `value: RoamingSettingValue` + fresh clock stamped by the engine; rides the existing ingest-free local path into `AppState.roaming` + persistence batch | (unruled — R-1) |

No new `ActionId`: the Settings surface's verbs are requests, not
keymap-bound actions (the census `settings.knob_set` precedent).

## 8. Verification plan

- **Journey tests** (step-ID-named,
  `crates/taskboard-ui-slint/tests/journeys/roaming_settings_journeys.rs`):
  `us4_s1_posture_badge_folds_the_typed_enum`,
  `us4_s2_quiet_postures_render_no_marker` (the US-4/S2 CLI-twin facts
  posture rides `crates/taskboard-app/src/ui.rs::us4_s2_facts_carry_the_roaming_posture`),
  `us5_s1_adopt_pick_dispatches_per_key_request`,
  `us5_s2_adopt_refuses_while_request_pending`,
  `us5_s3_adopt_without_a_roaming_row_refuses_typed`,
  `us5_s4_adopt_rerenders_roaming_only_posture`,
  `us6_s2_kiosk_mounts_no_settings_affordance`.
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
- **Kiosk gates**: `us6_s1_kiosk_merges_and_mounts_no_settings_affordance`
  — every GUI verb of this plan renders absent on kiosk; the merge
  itself is platform-invariant.
- **Manual**: badge visual treatment per palette/scale is judged on
  the mockup sheet + the golden re-baseline at the UI chunk (the goldens
  this plan expects to change: `settings-1.0-{600,1000,1500}.png` and
  `settings-light-1.0-1000.png` — cause: the roam-set rows gain the
  posture badge; `settings-account-cascade-overlay-1.0-1000.png`
  unchanged unless the ruled treatment touches the facts composition).
  Stage 3's walkthrough protocol covers the sheet's ruled treatment.

## 9. Definition of done

- [ ] `scripts/ux-coverage.sh <this file> --gate --root .` exits 0
      (post-acceptance, at the dispatch plan's stage 2; the DRAFT
      pre-implementation run reports journey rows MISSING)
- [ ] Every P1 story's journey completes end-to-end including escapes
- [ ] Walkthrough protocol executed at stage 3; findings resolved or homed
- [ ] All matrix absences carry rulings; census updated
- [ ] Non-goals filed as backlog issues (none new this round: publish-back
      lives on #701 itself under R-1; the rest reference existing homes)

## 10. Numbered ruling questions for the operator (also on the mockup sheet)

- **Q1 — Publish-back or receive-only?** When you change a preference
  on THIS device, should that change travel to the other devices
  (publish-back, full two-way), or stay on this device while fleet-set
  values keep flowing in (receive-only)? **Recommendation:
  receive-only.** It is strictly simpler and cannot get two devices
  fighting over one key; two-way can be added later without reworking
  this round's UI. Cost of yes: every local write must carry a
  "when" stamp and a new internal command.
- **Q2 — What does the settings screen show for a fleet-set value this
  device is not using?** A small badge on the row naming the fleet
  value (recommended), a banner strip at the top of the settings
  screen, or nothing. **Recommendation: the badge** — it sits with the
  key it concerns and matches the existing env-locked badge grammar.
- **Q3 — Can a device take the fleet's value, and is that one click
  per setting or one global "adopt everything" button?**
  **Recommendation: yes, adoptable, one click per setting** (per-key
  matches the per-setting sync model; adopt-all can be added later).
- **Q4 — Which settings travel at all?** Confirm the landed 15-key
  list: day start time, reminders on/off, default reminder lead time,
  due-soon window, upcoming window, short/long review windows,
  snooze postpone minutes, snooze choices, alarm snooze minutes, timer
  presets, focus on/off, focus work/break lengths, focus chain, focus
  notifications. Machine facts (polling cadence, notification hardware,
  display scale, window layout, paths, secrets) never travel.
  **Recommendation: confirm as-is** (the classification is pinned in
  code and tested; changes go through a deliberate domain change).
- **Q5 — Kiosk behaviour.** The kiosk has no settings editor; fleet
  values apply silently at boot and live. Nothing new renders there.
  **Recommendation: confirm** (CLI `config get` / `config facts`
  remain the kiosk operator's window).
- **Q6 — Does editing settings in the UI enter scope with this round?**
  The editors already exist and are untouched by this round.
  **Recommendation: no** — this round adds consumption + divergence +
  adopt only.
