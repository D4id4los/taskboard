# [Plan] Roaming settings consumption — chunk 2: UI divergence surfaces (badge + banner + ring + Adopt) — Stage-1 Plan

- **Date**: 2026-12-17
- **Kind**: stage-1 implementation plan (dispatch chunk 2 of the
  roaming-settings consumption round, issue #701) — UI crate only:
  the per-row roaming posture badge + inline fleet value, the
  differing-count banner + ring-scroll button, the per-key Adopt pick
  with its typed refusals, the editor-seam guard test, the journey
  tests, the golden re-baseline + the new 0.5 cell.
- **Origin** (normative; chunked, not re-opened):
  `.artifacts/plans/2026-12-16-roaming-settings-consumption-ux-plan.md`
  — ACCEPTED (Decision 25); §1 "The editors ruling", §2 R-2/R-3,
  §3 US-4/US-5/US-6, §4 US-4/US-5/US-6 journeys, §6 W-2/W-3/W-6/W-7,
  §7 command-contract delta, §8 verification. Plus
  `.artifacts/plans/2026-12-17-roaming-settings-consumption-dispatch-plan.md`
  §0/§1/§3/§6/§7; the operator rulings (Decisions 23/24 on the mockup
  sheet's ruled banner; **Decisions 32–35** in
  `.artifacts/reports/2026-12-16-design-batch-needs-design-rulings-report.md`
  §"Rulings — operator session 2026-12-17": Decision 33 = the device's
  explicitly set config value runs and the row shows the differs badge
  with Adopt; Decision 35 = a boot-read edit applies locally as
  `BothPresent{differs}` and does not publish; Decision 34 = a
  field-level unset of a roam-set key unsets the whole setting —
  landed, #1999); the ruled look:
  `.artifacts/reports/2026-12-16-roaming-settings-mockups.html` +
  `-mockups-report.md`.
- **Naming note (recorded deviation)**: the dispatch plan's Prompt 2.1
  names branch `feat/roaming-settings-ui-badge-banner` and plan file
  `2026-12-17-roaming-settings-ui-badge-banner-chunk2-plan.md`; the
  dispatcher's stage-1 message directs branch `feat/roaming-settings-ui`
  and plan file `2026-12-17-roaming-settings-ui-chunk2-plan.md` (this
  file). The dispatcher's names are authoritative; the stage prompts in
  §10 below cite the actual names so no stage follows the stale ones.
- **Status**: DRAFT — committed on `feat/roaming-settings-ui` for the
  dispatcher; stage 2 implements it, stage 3 reviews. This chunk's PR
  is **MERGE-HELD** for the operator's render review (dispatch §7.2):
  the dispatcher presents the re-based goldens (both palettes, 1.0 and
  0.5, frozen clock) plus a ring-button journey run before merge.
- **Worktree**: `/home/viktoria/src/taskboard-WT-feat-roaming-settings-ui`
  (branch `feat/roaming-settings-ui`, created off fetched
  `origin/main` = `8c7e783bf`, the chunk-1 merge; worktree-doctor green
  at creation: 59.9G target dirs / 200G budget, 190.1G free, floor 25G
  disk + 8192 MiB mem OK).

## 0. Verified anchors (all read in this worktree at `8c7e783bf`)

Chunk 1 (PR #1999, merge `8c7e783bf`) landed everything app-side; the
UI crate has **zero** roaming awareness today (`grep roaming_postures
crates/taskboard-ui-slint/src` → no hits):

- **Domain posture fold (landed)**: `RoamingPosture`
  (`LocalOnly | RoamingOnly | BothPresent { differs }`)
  `crates/taskboard-domain/src/settings.rs:998-1022`;
  `merge_roaming_settings` (pure, total over
  `ROAMING_SETTING_NAMES` — the 15-key pin at
  `settings.rs:826-842`) `settings.rs:1069-1096`; the postures ride
  the published snapshot's
  `SettingsSnapshot.roaming_postures: BTreeMap<String, RoamingPosture>`
  (`settings.rs:747`).
- **Two snapshot types** (the chunk's central fact): the *domain*
  `taskboard_domain::SettingsSnapshot` (above) is what the engine
  publishes; the *UI lane's* `taskboard_ui_slint::requests::SettingsSnapshot`
  (`crates/taskboard-ui-slint/src/requests.rs:294`) is what the
  settings editor's VM echoes (`SettingsVm.snapshot`,
  `crates/taskboard-ui-slint/src/adapter/settings_vm.rs:139`), seeded
  at hand-over (`UiSettings.general`,
  `crates/taskboard-ui-slint/src/lib.rs:98/:178`) and refreshed ONLY
  from write replies (`PendingReply::Snapshot` drain arm,
  `crates/taskboard-ui-slint/src/adapter/settings.rs:112-154`:
  `self.settings.snapshot = snapshot` then the settle push re-renders).
- **The app-lane mint sites** (all carry the full `AppState` or the
  published settings at hand): `resolve_settings_snapshot`
  (`crates/taskboard-app/src/ui.rs:405`, hand-over caller
  `ui.rs:1263`, `main.rs:1024`, test `ui.rs:2625`),
  `settings_snapshot_from_domain` (`ui.rs:763`; write-reply callers
  `crates/taskboard-app/src/ui_requests.rs:1044` and `:1303` — both
  have `workspace.engine.shared_state().load()` in scope),
  `settings_snapshot_from_config` (`ui.rs:428`, the engine-less boot).
- **The one display producer (landed)**: `roam_value_display`
  (`ui.rs:686-709`) + `roam_dotted_keys`/`roam_key_of_dotted`
  (`ui.rs:490-519`) + `settings_roaming_facts` (`ui.rs:720-754`, the
  CLI facts frontend). The UI caption reuses the same producer's
  display form (Decision: D-c1).
- **The adopt request (landed, no UI caller yet)**:
  `UiRequest::AdoptRoamingSetting { key, reply:
  oneshot::Sender<Result<SettingsSnapshot, SettingsError>> }`
  (`crates/taskboard-ui-slint/src/requests.rs:1149`), the refusals
  `NotRoaming/NoRoamingRow/EnvLockedKey`
  (`requests.rs:196-220`), the outcome fold
  (`adapter/settings_vm.rs:237-243`, all three →
  `SettingsOutcome::Rejected`), the status-sentence classes
  (`crates/taskboard-ui-slint/src/settings_status.rs:73-79`), and the
  app-side executor `adopt_roaming_setting`
  (`crates/taskboard-app/src/ui_requests.rs:971-1035+`: membership →
  env-lock → roaming-row checks, then
  `prove_and_remove_doc` + re-merge, replying the post-adopt
  snapshot).
- **The busy-lane refusal pattern**: the pending guard +
  `SettingsError::RequestPending` typed detail
  (`adapter/settings.rs:2344-2354`); the structural projections the
  journeys assert: `last-error-request-pending`
  (`SettingsModel`, `ui/views/settings-view.slint:246`),
  `last-outcome` (`settings-view.slint:236`).
- **The 15 roam-set keys' editor rows** (the furniture's 18 sites —
  the view is EDITABLE, all `ui/views/settings-view.slint`):
  `GeneralField` instances at :1581 (`day_start_time`, field-index 5),
  :1848 (`reminder_before`, 7), :1994 (`due_soon_days`, 11), :2017
  (`upcoming_days`, 17), :2037/:2057 (review windows, 18/19),
  :2077/:2097/:2117 (snooze postpone/spans, alarm snooze, 20/21/22),
  :2137 (`timer_preset_mins`, 23), :1643/:1663/:1715/:1735 (the four
  `focus_timing` minute fields, 12/13/14/15) = 14 sites; the four
  segmented picks `reminders_enabled` :1796-1827, `focus_enabled`
  :1614-1642, `focus_chain` :1683-1714, `focus_notify` :1755-1782 = 4
  sites. Non-roam rows (tick :1828, poll :1928, backoffs :1948/:1968,
  files-poll) get NO furniture. The pinned `field-edited` index
  contract (5..23) must not shift — the furniture adds no field
  index.
- **The view's pinned slots**: header :755-770; the outcome status
  line :789-822 (pinned, conditional-mount = true absence, the
  recorded Slint fact at :772-788); the scroll host `flick`
  :828-895 with `SettingsScrollFacts` two-way `viewport-y`
  (`ui/settings-facts.slint:9-21`) and the scale-anchor one-shot
  pattern (`scale-row-y`/`anchor-offset`/`anchor-requested`,
  `settings-facts.slint:16-20`, consumed at `settings-view.slint:
  869-892`) — the ring-scroll's mechanical precedent.
- **Widget vocabulary (reuse, do not invent)**: `Badge`
  (`ui/widgets/badge.slint`, `Tone` ladder; `Tone.warning` /
  `Tone.sync-active` exist, `ui/theme.slint:245-254`, semantic
  colours :258-266); `TextButton` compact (always-on
  `Semantic.focus-ring` border — the mockup's outlined pick,
  `ui/widgets/text-button.slint:90-105`); `StatusNotice`
  (`ui/widgets/status-notice.slint`); the banner paint precedent =
  the status-bar's overdue-banner slot (surface background + left
  rule + caption row, `ui/compositions/status-bar.slint:150-175`).
- **Kiosk posture**: the adapter's `kiosk: bool`
  (`crates/taskboard-ui-slint/src/adapter/mod.rs:409-411`); the
  model-side absence precedent `set_export_affordance(!kiosk)`
  (`adapter/mod.rs:1556-1558`); the kiosk-journey mount
  `UiSettings { kiosk: true, .. }`
  (`tests/journeys/kiosk_and_account_cards_journeys.rs:149-153`).
- **Laws**: the clip-focus law (#1419 — a focused element's nearest
  scrollable ancestor owes it visibility;
  `docs/widget_interactions.org:858-880`); the overlay stacking law
  (#1254 — its scope is window-level overlay hosts,
  `docs/widget_interactions.org:467-500`; the banner is NOT a host);
  the single key scope (#870, `docs/widget_interactions.org:788+` —
  the banner's button sits inside `key-root` like every view widget).
- **Gate/infra facts**: the ux-coverage gate's residual on this
  branch = exactly **11 MISSING** rows (run 2026-12-17, verbatim in
  §2/Task list); a wiring row resolves when the slint callback exists
  AND an adapter handler exists AND the callback is listed in the
  seam inventory (`scripts/ux-coverage.sh` header; INVENTORY-MISS
  #760); the seam inventory's name list
  (`tests/inventory/seam_inventory.rs:160-200+`); the golden harness
  (`tests/journeys/golden_visuals.rs`: `capture_settings` :2679-2688,
  the capture body :2560-2673 — `UiSettings { clock:
  Some(fixture::PINNED_NOW), .. }` :2581-2593; regen convention
  `TASKBOARD_REGEN_GOLDENS=1` :87; light twin `light_settings`
  :1151-1159, `light_path` :1164); the manifest rows
  (`tests/goldens/manifest.toml`: settings-1.0-1000 :230,
  settings-1.0-600 :368, settings-1.0-1500 :410,
  settings-light-1.0-1000 :464, settings-account-cascade-overlay-1.0-1000
  :691-696); **no 0.5 settings cell exists** (dispatch §0 verified
  too). Token lint warning class: bare `Text {` in probes
  (`scripts/check_slint_tokens.py:84-98` — use `RoleText`).
  The guard test's precedent + registry:
  `the_registry_covers_exactly_the_editor_field_lattice`
  (`crates/taskboard-app/src/ui.rs:1592` — the dispatch plan §0 cited
  :1301, the line drifted with chunk 1's tests; the anchor is the
  name), `settings_apply_registry()` (`ui.rs:854`),
  `editor_field_keys()` (`crates/taskboard-app/src/ui_requests.rs:1425`).

## 1. The ruled look → mockup-cell correspondence

The implementation corresponds EXACTLY to the ruled section §3 of
`.artifacts/reports/2026-12-16-roaming-settings-mockups.html` (the §2
option cards are alternatives, superseded by §3's composite; §1.1 is
the measured current state). The sheet is self-contained/offline and
re-renders its cells per palette via its dark/light switch — every
cell below holds on BOTH palettes (the tokens
`Semantic.warning`/`Semantic.sync-active`/`Semantic.focus-ring`
re-resolve per palette; contrast is theme-owned), and the app scales
are 1.0 (desktop default) and 0.5 (the slider's floor / the kiosk
scale):

| Mockup cell | What it pins | Where it lands |
|---|---|---|
| §3.1 cell "scale 1.0 — sheet zoom 1x — banner with the ring button + badge rows" (s10 z1) | the banner's composition (count sentence + ONE "Next differing ›" pick) above badge rows; the quiet row shows no divergence furniture | the banner mount (Task 4) + the row furniture (Task 2) |
| §3.1 cell "scale 1.0 — 2x — the four postures of the ruled badge" (s10 z2) | local-only = no marker; roaming-only = `sync-active` "fleet" badge; both-present-differing = `warning` badge "local: <value>" + "fleet: <value>" caption + Adopt pick | the posture fold (Task 2, D-c4) |
| §3.1 cell "scale 1.0 — 2x — the ring button's focus/scroll behaviour" (s10 z2) | each pick scrolls to the next differing row and focuses it; wraps; a ring of one re-picks the same key; a shrunk set re-derives live | the ring (Task 4, D-c9) |
| §3.1 cell "scale 0.5 (kiosk) — 2x" (s05 z2) | no divergence furniture on the kiosk display; the badge@0.5 is a token re-resolution reference only | the kiosk gate (Task 5, D-c10); the real-widget 0.5 render is the new `settings-0.5-1000.png` (Task 6) |
| §3.2 cells "Editor commit = publish" (s10 z2, incl. @0.5) | the editors stay; a commit publishes (chunk 1 landed the publish); the badge/banner/ring furniture is the ONLY new chrome | no work — restated as a non-goal guard (§5) |

Token changes: none (no new tokens; the ruled treatment re-points
`Tone.warning`, `Tone.sync-active`, `Semantic.focus-ring`,
`Theme.surface-hover` — mockups-report §"Token changes per option",
"unchanged by the rulings"). `scripts/mockup-tokens.py --check` is
not touched (no sheet change in this chunk). The mockup's badge/fleet
words ("ON", "OFF", "25/5 min") are HTML approximations — the real
render shows the app's value display forms (`roam_value_display`,
`ui.rs:686`: `true`/`false`, `%H:%M`, minute lists); the operator's
render review judges the REAL widget goldens, per the sheet's own
honesty banner.

## 1b. Decisions register

- **D-c1 — the divergence data lane rides the UI lane's
  `requests::SettingsSnapshot`** (struct extension, minted app-side).
  The map: `roaming: BTreeMap<String, RoamingDivergence>` keyed by
  the roam-set name, `RoamingDivergence { posture:
  taskboard_domain::RoamingPosture, fleet_value: String }` (the
  posture is the domain enum verbatim — an enum end to end, never
  label text; `fleet_value` is the display string minted app-side by
  reusing `roam_value_display`, the one-producer law). Total over
  `ROAMING_SETTING_NAMES` at every mint; `Default` = empty map = the
  quiet class everywhere. Reasons: (a) the settings editor's whole
  echo architecture already flows through this snapshot (hand-over +
  write replies + the adopt reply), so the badge re-renders through
  the EXISTING `PendingReply::Snapshot` drain arm with no new push
  trigger; (b) the fleet-value display must not be re-implemented
  UI-side (the CLI facts column and the UI caption are one producer's
  two frontends, W-5); (c) the journeys construct this snapshot
  directly (`general_snapshot()` precedent), so fixtures stay typed.
  Rejected alternative: folding from the live `AppState` per
  `push_settings` pass — the UI crate would mint display strings from
  the domain home (a second display producer) and the badge's source
  would diverge from the editor echoes' source.
  `settings_snapshot_from_domain(config, settings)` gains a
  `roaming: &taskboard_domain::RoamingSettings` parameter (the
  posture map copies `settings.roaming_postures`; `fleet_value`
  mints from `roaming.0.get(name)`); `resolve_settings_snapshot`
  gains the same (its callers hold the full `AppState`); the
  engine-less `settings_snapshot_from_config` mints the empty map.
  Call sites updated: `ui.rs:1263`, `main.rs:1024`,
  `ui_requests.rs:1044`, `ui_requests.rs:1303`, plus the test caller
  `ui.rs:2625`. The ~12 UI-test `SettingsSnapshot { .. }` literals
  (10 files; e.g. `settings_general_and_focus_journeys.rs:66`,
  `settings_time_constants_journeys.rs`, `m1b_audio_posture_…:8×`,
  `journeys_support.rs`) gain the one new field mechanically.
- **D-c2 — the posture fold (adapter, total over the enum)**: per
  key, `LocalOnly` → no badge, no caption, no pick;
  `RoamingOnly` → `Badge(Tone.sync-active)` text "fleet", no pick;
  `BothPresent { differs: false }` → quiet (nothing renders; Q3
  below asks the operator about an optional value chip);
  `BothPresent { differs: true }` → `Badge(Tone.warning)` text
  "local: <local display>" + caption "fleet: <fleet_value>" +
  Adopt pick. The "local display" mints from the VM snapshot's own
  echoed value (the same per-key display rules; adapter-side,
  presentation copy, never asserted by tests). A MISSING map entry
  renders the quiet class (defensive); map totality over the 15
  names is pinned by the mint test (Task 1) and the fold's totality
  over the three variants by `us4_s1`.
- **D-c3 — the furniture lands on the 18 editor-row sites, NOT on
  the read-only Deployment facts rows.** Correction to dispatch-plan
  W-2's "the `SettingsFactRow` grammar grows" wording: the
  `SettingsFactRow` struct (`settings-view.slint:54-59`) backs the
  read-only "Deployment" facts list (:2184-2218) — device facts that
  do not roam (Decision 24: "the read-only rows on that screen are
  device facts"). The mockup sheet's badge joins the EDITABLE rows
  (its §1 note: "the settings rows' per-key fact badge grammar the
  roaming badge joins" = the per-row caption grammar). The
  `SettingsFactRow` struct itself does NOT change.
- **D-c4 — the model shape**: `SettingsModel` gains
  `in-out property <[RoamingRowFacts]> roaming-rows` — exactly 15
  entries, `ROAMING_SETTING_NAMES` order, pushed every pass from the
  VM snapshot (the `connection-items` positional-projection
  precedent, `settings-view.slint:132-181`). `RoamingRowFacts {
  badge-tone: Tone, badge-text: string, fleet-text: string,
  adopt-visible: bool }` (empty text = absent, the files-roster
  badge grammar, `settings-view.slint:167-172`). Each of the 18 view
  sites reads its constant index (`SettingsModel.roaming-rows[I]`,
  the `board-options[i]` indexing precedent) — the four
  `focus_timing` fields share one index; the furniture renders on
  the FIRST of them only ("Focus block (minutes)", :1643), with the
  combined fleet caption (Q4 below asks the operator to confirm the
  site). The badge line renders under the row's control (the
  env-locked caption's slot, `settings-view.slint:623-632`), one
  conditional `HorizontalLayout`: Badge, fleet caption
  (`RoleText` caption, secondary ink, value bolded primary — the
  mockup's "fleet: **ON**"), Adopt `TextButton { size: compact }`.
- **D-c5 — the Adopt verb**: callback `roaming-adopt-picked(int)`
  (the row's roam-set index; the adapter maps index → name via the
  pinned order → stages `UiRequest::AdoptRoamingSetting { key:
  <first dotted key of the roam setting> }` — `roam_dotted_keys`'
  first element is deterministic; `focus_timing`'s four dotted keys
  all resolve to the same roam name app-side,
  `ui_requests.rs:988`). No new `ActionId` (the §7 census precedent:
  Settings verbs are requests). The seam's gates, in order:
  (a) busy → `SettingsOutcome::Rejected` +
  `SettingsError::RequestPending` (the :2344 pattern) — US-5/S2;
  (b) the fold's posture for the key must be
  `BothPresent { differs: true }` — anything else refuses typed
  `SettingsError::NoRoamingRow { key }` with NO request staged (the
  UX plan §7's "the adapter validates … both-present posture before
  staging"; the pick only renders on differing rows, so this is the
  "somehow dispatched" arm, US-5/AC-3) — US-5/S3; (c) stage through
  `SettingsVm::send` with a NEW `PendingKind::AdoptRoaming`
  (attribution only; no busy marker matches it — the `Theme`
  precedent) and the EXISTING `PendingReply::Snapshot` reply shape
  (the app replies the post-adopt snapshot; the drain arm re-renders
  the posture to `RoamingOnly` — US-5/S4 falls out of D-c1). The
  restart-pending arm (`settings.rs:126-133`) matches
  `PendingKind::General` only — an adopt never arms the restart
  badge (the adopt applies live through the re-merge).
- **D-c6 — env-locked composition**: a differing row whose roam
  setting is env-pinned renders the divergence badge + caption
  (Decision 33's honesty: the badge reflects the config/roaming
  divergence beneath the env layer) but the Adopt pick renders
  DISABLED (the editor rows' read-only grammar,
  `settings-view.slint:610`; Q2 below asks the operator to confirm
  vs. a live pick whose typed refusal renders). The app's
  `EnvLockedKey` refusal stays as defence-in-depth (the
  :2355 doctrine — the typed refusal lane still exists for the
  "somehow dispatched" arm).
- **D-c7 — the banner**: mounts iff ≥1 key has
  `BothPresent { differs: true }`; carries the differing COUNT and
  one button. Mount slot: PINNED, between the outcome status line
  and the scroll host (the status-line's pinned-slot precedent:
  "a visible outcome is readable without scrolling"; functional
  argument: the ring button must stay clickable through the walk —
  an in-scroll banner scrolls away under the very navigation it
  drives). Conditional mount = true absence (the :772-788 recorded
  Slint fact), so zero differences leave the viewport identical.
  Q1 below asks the operator to confirm pinned vs. in-scroll.
  Paint: the status-bar banner grammar (`status-bar.slint:150-175`)
  — `Theme.surface-hover` background, left rule in
  `Semantic.warning`, `radius-small`, caption row: the count
  sentence composed markup-side from the count (the status-bar
  "\{n} more overdue" precedent) + the pick
  `TextButton { size: compact }` "Next differing ›". Model:
  `SettingsModel` gains `roaming-banner-visible: bool` +
  `roaming-banner-count: int` (the count is the structural oracle;
  the sentence text is never asserted).
- **D-c8 — the ring navigation (callback
  `roaming-differs-next-picked()`, window-level,
  adapter-mounted)**: pure navigation, NO command dispatches (W-7;
  the trap list). Adapter state: the differing-key list re-derives
  from the VM snapshot's fold AT EVERY PICK (live; never a cached
  ring — US-4/S4's escape), in `ROAMING_SETTING_NAMES` order,
  wrapping; a ring of one re-picks the same key. Mechanics = the
  scale-anchor pattern (`settings-facts.slint:16-20`,
  `settings-view.slint:869-892`): each of the 15 furniture sites
  mirrors its content-space y into a new
  `SettingsRoamingFacts` global (`ui/settings-facts.slint`,
  beside `SettingsScrollFacts`: per-key `in-out property <length>`
  slots — explicit and compile-checked, no dynamic model; the
  non-furniture rows mirror nothing); the adapter writes the
  target's y + a one-shot request bit; the view applies
  `SettingsScrollFacts.viewport-y` (clamped to
  `content-height - viewport-height`, the anchor's math) and the
  target row's control takes focus (`TextField::grab-focus()`,
  `ui/widgets/text-field.slint:137`; the segmented picks'
  FocusScope) — the clip-focus law's user promise realized for the
  settings flick. Observation seam for the journeys: the facts
  global mirrors `ring-target-key: int` (the roam-set index the
  adapter addressed), `ring-focus-nonce: int` (edge-triggered,
  the `TryRefocus` nonce precedent), and `focused-key: int`
  (the index whose control holds focus, −1 none — the
  `SettingsBoardFacts.field-focused` precedent,
  `settings-facts.slint:28-38`). Test oracles: the typed facts,
  never pixels.
- **D-c9 — kiosk gate**: the divergence fold gates on
  `!self.kiosk` (the `export_affordance` mint precedent): on kiosk
  the adapter pushes an all-quiet `roaming-rows` (15 quiet entries),
  `roaming-banner-visible: false`, and installs no adopt/ring
  behaviour. The EDITORS keep rendering and publishing on a kiosk
  that runs a UI (Q5/Decision 24 — the gate pins the divergence
  FURNITURE's absence, not the view's). `us6_s2` mounts
  `kiosk: true` with a divergence-carrying snapshot and asserts the
  structural absence (banner flag false, badge texts empty,
  adopt-invisible, count 0) plus the editors still present — a
  structural pin, never a skip.
- **D-c10 — the guard test** `every_roaming_setting_has_an_editor_seam`
  lands in `crates/taskboard-app/src/ui.rs` beside its precedent
  (the dispatch-plan §0 correction — the accepted plan's
  `crates/taskboard-ui-slint/src/ui.rs` home does not exist): for
  every `name` in `ROAMING_SETTING_NAMES`, every dotted key of
  `roam_dotted_keys(name)` must be in `editor_field_keys()`
  (`ui_requests.rs:1425`) — a future roamer without an editor seam
  fails first. Stage 2 shows the failure-mode evidence (temporarily
  drop e.g. `Field::FocusChain` from the `ALL` list → the test
  fails; revert; evidence in the report — never a committed
  weakening).
- **D-c11 — goldens**: the four re-baselines + the new 0.5 cell
  (§4 below, cause each). The capture fixture's `UiSettings.general`
  gains a deliberate divergence set mirroring the mockup §3.1
  composition mapped onto real keys: `reminders_enabled`
  `BothPresent { differs: true }` (fleet "true" vs local "false"),
  `day_start_time` `BothPresent { differs: true }` (fleet "08:30"),
  `due_soon_days` `BothPresent { differs: false }` (quiet),
  `focus_timing` `RoamingOnly` → banner count 2, one sync-active
  badge, two warning badges + picks. Render clock frozen
  (`fixture::PINNED_NOW` — the clock discipline; the goldens embed
  clock-derived text).
- **D-c12 — inventory rows**: the seam inventory gains the two new
  callbacks (`roaming_adopt_picked`, `roaming_differs_next_picked`)
  in its name list; the stacking inventory gains NO row — the banner
  is an inline conditional layout element inside the view, not a
  window-level overlay host (the stacking law's scope,
  `docs/widget_interactions.org:467`); no mount-order sibling is
  added to `app-window.slint`. Token lint: any probe `.slint` touched
  uses `RoleText` (the warning-class bare-`Text` rule,
  `check_slint_tokens.py:84-98`).
- **D-c13 — census rows chunk 3 needs** (drafted here so chunk 3
  writes them truthfully; the citations move to the landed tree):
  `settings.roaming_divergence_display` (Settings surface: the
  badge + banner fold — evidence: the furniture sites, the fold,
  `us4_s1`/`us4_s3`; CLI: the facts posture column, chunk 1's
  `ui.rs:720-754`; every other surface absent per R-5),
  `settings.divergence_ring_scroll` (Settings only; pure navigation,
  no command; `us4_s4`), `settings.roaming_adopt` (Settings pick +
  CLI twin `config adopt`; `us5_s1..s4`), plus chunk 1's
  `settings.roaming_merge`, `settings.roaming_publish`,
  `settings.editor_publish` (guard) — each with platform absences
  citing R-5. Chunk 3 verifies the landed file:line at dispatch.

## 2. Task graph (each task = one self-standing commit; compile order)

Gate baseline (verbatim, this branch, 2026-12-17): `checks: 42,
FOUND: 31, MISSING: 11` — the 11 rows this chunk closes:
`US-4/S1 journey test`, `US-4/S3 journey test`, `US-4/S4 journey
test`, `US-5/S1 journey test`, `US-5/S2 journey test`,
`US-5/S4 journey test`, `settings.roaming_divergence_display cites
US-4`, `settings.divergence_ring_scroll cites US-4`,
`settings.roaming_adopt cites US-5`, `W-7 callback
roaming-differs-next-picked`, `W-3 callback roaming-adopt-picked`.
(`W-3 command AdoptRoamingSetting` and `US-5/S3` are already FOUND
via chunk 1; the journeys file still lands `us5_s3_…` per dispatch
§3's acceptance list.) The gate emits no US-6 rows at all — the
predicted script gap, filed as #2002.

- **Task 1 — `feat(ui): the settings snapshot carries the roaming
  divergence lane`** (compile base; touches `taskboard-ui-slint/src/
  requests.rs` + `taskboard-app/src/ui.rs`/`ui_requests.rs`/
  `main.rs` + the fixture literals). D-c1/D-c2's data half: the
  `RoamingDivergence` struct + the `roaming` map; the minters fill
  it (postures copied from the published snapshot's
  `roaming_postures`; `fleet_value` from the home via
  `roam_value_display`; total over the 15 names whenever the
  published snapshot carries postures — the merge mints them; a
  pre-merge snapshot (engine-less boot) mints the empty map). New
  app-lane test (Task 1's own, not gate-nominated):
  `the_ui_snapshot_carries_the_roaming_divergence_map` beside the
  chunk-1 merge tests (`ui.rs:1632+` block) — asserts: the map
  present and total (15 keys) after a merge-shaped publish;
  `posture` values fold as the domain merge does; `fleet_value`
  equals the display form; the engine-less mint carries the empty
  map. Mechanical: the ~12 fixture literals gain the field.
- **Task 2 — `feat(ui-slint): the roaming posture badge and fleet
  caption on the settings rows`** (depends T1). D-c3/D-c4: the
  `RoamingRowFacts` model + the adapter fold
  (`push_settings`/`push_general_settings` build the 15-entry vec
  from `vm.snapshot.roaming`, gated `!self.kiosk` per D-c9) + the
  18 view sites' furniture block (Badge/caption/pick mount per
  D-c4/D-c6; the pick's `clicked` seam is Task 3's callback — this
  commit mounts it inert (no-op callback declared) so the commit
  builds and renders). Includes the env-locked disabled posture and
  the `focus_timing` first-row-only placement (Q4's recommended
  reading, flip on ruling). Internal fold test (adapter
  `tests.rs`, the `PendingReply::Snapshot` fixture precedent
  :888-941): `the_posture_fold_maps_every_variant_structurally` —
  total over the three variants + the missing-key quiet arm.
- **Task 3 — `feat(ui-slint): the per-key Adopt pick dispatches the
  typed adopt request`** (depends T2). D-c5: `PendingKind::
  AdoptRoaming`, the `roaming-adopt-picked` slint callback (int) +
  `install_settings_seams` block + the seam's gates (busy →
  RequestPending; posture → NoRoamingRow; stage
  `AdoptRoamingSetting` with a `PendingReply::Snapshot` reply).
  Journeys (new file
  `tests/journeys/roaming_settings_journeys.rs`, registered in
  `tests/journey_suites.rs`; the fixture mints the divergence
  snapshot from Task 1's shape): `us5_s1_adopt_pick_dispatches_per_
  key_request` (pick → exactly one drained
  `UiRequest::AdoptRoamingSetting` with the dotted key; busy armed),
  `us5_s2_adopt_refuses_while_request_pending` (hold the first
  request unanswered → second pick → `last-outcome == Rejected` +
  `last-error-request-pending`; no second request),
  `us5_s3_adopt_without_a_roaming_row_refuses_typed` (seam invoked
  on a quiet/posture-less key → zero requests drained + Rejected;
  the map entry unchanged), `us5_s4_adopt_rerenders_roaming_only_
  posture` (settle the reply with a `RoamingOnly`-shaped snapshot →
  the row's badge flips to the sync-active class, the pick
  disappears, banner count drops — structural model assertions).
- **Task 4 — `feat(ui-slint): the divergence banner and the ring
  scroll`** (depends T2; after T3 in the same files). D-c7/D-c8:
  `SettingsRoamingFacts` global (per-key y slots + ring-target-key +
  ring-focus-nonce + focused-key), the banner mount (pinned slot;
  Q1's recommended reading, a two-line move if the operator rules
  in-scroll), the model's banner flag + count, the
  `roaming-differs-next-picked()` callback + adapter seam (live
  re-derive, roam-set order, wrap, scroll+focus write). Journeys:
  `us4_s3_banner_mounts_iff_a_key_differs` (0/1/2 differing
  fixtures → flag+count exactly; 0 → no mount),
  `us4_s4_ring_button_scrolls_and_focuses_the_next_differing_row`
  (two differing keys: pick 1 → `ring-target-key` = first,
  `focused-key` = first, viewport applied; pick 2 → the second;
  pick 3 → wraps to the first; a ring of one re-picks it). No
  command dispatches — the journeys assert `drain_requests()` empty
  after picks.
- **Task 5 — `test(ui-slint,app): the posture fold journey, the
  kiosk gate, and the editor-seam guard`** (depends T2–T4).
  `us4_s1_posture_badge_folds_the_typed_enum` (a fixture carrying
  all four postures across four keys → per-row tone/presence/
  adopt-visible assertions + the missing-entry quiet arm),
  `us6_s2_kiosk_mounts_no_settings_affordance` (D-c9's structural
  absence pin; the editors still render), the guard test
  `every_roaming_setting_has_an_editor_seam` (D-c10, app crate) +
  its failure-mode evidence, the seam-inventory rows (D-c12).
- **Task 6 — `test(ui-slint): re-baseline the settings goldens for
  the divergence furniture; add the 0.5 cell`** (depends T2+T4;
  LAST — everything else must be render-final). D-c11: the capture
  fixture's divergence set; `TASKBOARD_REGEN_GOLDENS=1` regen (the
  run fails by design after regen — review the PNG diff, then
  commit); the new `settings-0.5-1000.png` cell (`scale_settings
  (0.5)`, dark, frozen clock) + the manifest upsert; the cascade-
  overlay golden verified UNCHANGED (its `UiSettings.general` stays
  the default/empty map → no banner → byte-identical; §4). Then
  `scripts/ux-coverage.sh .artifacts/plans/
  2026-12-16-roaming-settings-consumption-ux-plan.md --gate --root .`
  → the 11 rows FOUND (gate exit 0 is chunk 3's oracle; chunk 2's
  stage 2/3 expect the residual set empty of UI rows).

Fast gate per task: the pre-commit hooks (fmt + clippy + slint lint,
automatic; every cargo invocation routes through
`scripts/memory-gate.sh`; never a bare `cargo`) plus
`scripts/run-quality-gates.sh cargo nextest run --workspace` per the
long-command discipline (background + poll; on flock contention with
no other useful work: commit all landed work, report "gate deferred:
lock held by <holder>", end the stage). Never `cargo mutants`. No
push, no PR from stage 2.

## 3. Test catalogue (TDD; the named oracles)

Named gate rows (exact names; the file
`crates/taskboard-ui-slint/tests/journeys/roaming_settings_journeys.rs`
unless stated):

| Test | Oracle (typed, never text) |
|---|---|
| `us4_s1_posture_badge_folds_the_typed_enum` | per-key `roaming-rows[I]`: tone (`matches!`-style enum equality on `Tone`), badge presence (text empty/non-empty), `adopt-visible` bool; the missing-map-entry key renders the quiet class |
| `us4_s3_banner_mounts_iff_a_key_differs` | `roaming-banner-visible` + `roaming-banner-count` for 0/1/2 differing fixtures; 0 → flag false |
| `us4_s4_ring_button_scrolls_and_focuses_the_next_differing_row` | `SettingsRoamingFacts.ring-target-key`/`focused-key` sequence across three picks (wrap) + one-key ring + the viewport write; `drain_requests()` empty |
| `us5_s1_adopt_pick_dispatches_per_key_request` | exactly one drained `UiRequest::AdoptRoamingSetting { key }`; busy flag armed |
| `us5_s2_adopt_refuses_while_request_pending` | `last-outcome == Rejected` + `last-error-request-pending == true`; no second request |
| `us5_s3_adopt_without_a_roaming_row_refuses_typed` | zero requests drained; `last-outcome == Rejected`; posture unchanged |
| `us5_s4_adopt_rerenders_roaming_only_posture` | settled reply → the row's tone flips sync-active, `adopt-visible` false, banner count decremented |
| `us6_s2_kiosk_mounts_no_settings_affordance` | kiosk mount + divergence snapshot → banner flag false, all badge texts empty, all `adopt-visible` false, count 0; the editors' echoes still render |
| `every_roaming_setting_has_an_editor_seam` (`crates/taskboard-app/src/ui.rs`) | `roam_dotted_keys(name)` ⊆ `editor_field_keys()` for all 15 names; failure-mode evidence in the stage-2 report |

Internal (not gate-nominated, same discipline):
`the_ui_snapshot_carries_the_roaming_divergence_map` (T1, app
crate), `the_posture_fold_maps_every_variant_structurally` (T2,
adapter tests). Hard rules restated: no `tokio::time::sleep` (the
journeys' driver clock is the mock; poll facts tuples to a deadline
where needed); no text assertions (count/tone/presence/bool only);
deterministic by construction (the reply-settle drains, no fixed
waits); the goldens' render clock is `UiSettings::clock` =
`fixture::PINNED_NOW`, never the wall clock.

## 4. Goldens

Re-baselined (`TASKBOARD_REGEN_GOLDENS=1`, manifest already carries
the rows; cause per golden):

| Golden | Cause |
|---|---|
| `tests/goldens/settings-1.0-1000.png` (manifest :230) | the roam-set rows gain the posture badges + the fleet captions/Adopt picks AND the divergence banner mounts above the scroll (the capture fixture's divergence set, D-c11) |
| `tests/goldens/settings-1.0-600.png` (:368) | same, at the 600 axis (the banner's wrap + the furniture's narrow fit) |
| `tests/goldens/settings-1.0-1500.png` (:410) | same, at the 1500 axis |
| `tests/goldens/settings-light-1.0-1000.png` (:464) | the light-palette twin of the same change (both palettes, 1.0) |

Added: `tests/goldens/settings-0.5-1000.png` — the 0.5-scale dark
cell (no 0.5 settings cell exists; the operator's render review
requires 1.0 and 0.5); manifest upsert with fixture/state/axes;
`scale_settings(0.5)` + the frozen clock.

Must NOT change (verify in the regen diff; any drift is a finding):
`tests/goldens/settings-account-cascade-overlay-1.0-1000.png`
(:691-696 — the cascade capture's `UiSettings.general` stays the
default empty map: no postures → no banner → byte-identical; state
the outcome either way in the PR per dispatch §3) and every
non-settings golden (the divergence model is settings-only;
`SettingsModel` changes cannot re-render other views).

Stage 3's operator review pack: the five PNGs above (both palettes
at 1.0, dark at 0.5) + a ring-button journey run — the dispatcher
presents them; the merge-hold ruling lands on #701.

## 5. Non-goals (STOP and report if a build seems to force one)

- No engine/app/domain BEHAVIOUR changes (the app-lane delta is the
  snapshot mint's new field + parameter threading only; no CLI
  change; no new write path — chunk 1 owns the publish port).
- No roam-set membership change (R-4 — the domain pin fails first);
  no adopt-all (R-3); no kiosk divergence UI (R-5 — the gate pins
  absence); no new ActionId (§7 census precedent); no new tokens
  (the mockups-report token note); no census edits (chunk 3); no
  `SettingsFactRow` struct change (D-c3); no overlay host (D-c12).
- The editors' commit funnels are untouched (§3.2: the publish rides
  them from chunk 1; this chunk adds no editor chrome beyond the
  furniture block).

## 6. Inventory / census / lint deliverables

- `tests/inventory/seam_inventory.rs`: the two new callback names in
  the explicit list (the #760 INVENTORY-MISS otherwise).
- `tests/inventory/overlay_host_stacking_inventory.rs`: NO row — the
  banner is not a window-level host; stated here so stage 3 does not
  read its absence as an omission.
- `scripts/check_slint_tokens.py`: clean errors; zero bare-`Text`
  warnings in any touched probe (use `RoleText`).
- Census (chunk 3's input): the six `settings.roaming_*` rows per
  D-c13, each surface absence citing R-5 and the landed evidence.

## 7. Risks

1. **The 18-site fan-out** in `settings-view.slint` is the diff's
   widest surface; a missed site = a silent no-furniture row.
   Mitigation: the fold test + `us4_s1` walk the model (15 entries
   always), and the guard test pins the seam lattice — but the VIEW
   sites are compile-time static; stage 2 greps its own diff for the
   18 indices and stage 3 re-counts.
2. **The `SettingsSnapshot` field ripple** (~12 fixture literals +
   4 mint call sites) — mechanical but wide; a missed literal is a
   compile error (safe direction).
3. **Ring scroll mechanics** — the y-mirroring depends on layout
   pass ordering (the scale-anchor's `changed y` idiom);
   a flaky viewport assertion would violate determinism. Mitigation:
   the journeys assert the adapter-written typed facts
   (`ring-target-key`/`focused-key`) as primary oracles; the
   viewport-y check reads the two-way facts mirror after a driver
   pass, never pixel geometry.
4. **Golden churn breadth** — the furniture changes row heights; if
   the banner's pinned slot re-flows the whole viewport, the PNG
   diffs are large. Accepted: the operator reviews the real renders
   at the hold; `settings-account-cascade-overlay` must stay
   byte-identical (the canary).
5. **Busy-lane interplay** — an adopt staged while an editor commit
   is pending must refuse, and vice versa (one lane, one
   `pending`). The seam gates cover it; `us5_s2` pins it.
6. **The `focus_timing` placement (Q4) and the banner slot (Q1) may
   flip on the operator's render ruling** — both are recorded as
   localized flips (one furniture site; one mount move), not
   redesigns; the merge-hold makes the flip cheap.
7. **Decision 35 interaction** — a boot-read edit renders
   `BothPresent { differs: true }` (the chunk-1 fold already
   implements this); the UI must not treat `differs` as
   "fleet is newer" (the mockup §3.1's fourth posture cell —
   "fleet wins (fresher clock)" — is NOT implemented as a distinct
   state; Decision 33 removed the clock from the device's decision:
   there is ONE differing treatment, the badge + Adopt). Stage 3
   checks no clock comparison leaked into the fold.

## 8. Operator questions (numbered; the visual calls the accepted
plan/mockup sheet does not settle)

- **Q1 — Banner pinning.** When settings differ from the fleet, the
  banner that counts them ("2 preferences differ from the fleet
  settings.") and carries the "Next differing ›" button can either
  stay FIXED at the top of the settings screen (always visible while
  you walk the differing rows — recommended, so the button stays
  clickable through the whole walk, matching how the status line
  already stays pinned), or sit at the top of the scrolling content
  (it scrolls away as you walk). Which do you want?
  (Recommended: fixed/pinned.)
- **Q2 — Adopt button on environment-locked rows.** A row whose
  value is pinned by a `TASKBOARD_*` environment variable can still
  show a fleet divergence underneath. Should its Adopt button render
  greyed-out/disabled (recommended — the same treatment the editor
  fields already get when env-pinned, and the refusal still explains
  itself if triggered by other paths), or stay clickable and show a
  refusal message when pressed?
- **Q3 — Quiet rows with equal values.** When a device and the fleet
  carry the SAME value for a setting, the ruled sheet's composite
  picture shows that row with a small grey chip repeating its value
  (e.g. "3 days"), while the sheet's ruled summary says quiet rows
  "stay unmarked" and its "local-only" specimen shows no chip at
  all. Should a same-value row show (a) nothing at all —
  recommended; the value is already in the row's editor field, a
  chip would duplicate it and mark all 15 rows — or (b) the small
  value chip as drawn in the composite picture?
- **Q4 — Focus-timing rows.** The focus timing is ONE synced setting
  spread over FOUR editor fields (work/break/long-break/every). The
  badge + fleet value + Adopt furniture is per SETTING. Where should
  it render: on the first of the four fields only ("Focus block
  (minutes)") with the combined fleet caption — recommended; the
  four fields stay clean — or on all four fields, or on a separate
  summary line under the "Focus" section header?

## 9. Out-of-scope discoveries → homed

- #2002 (`backlog: ci: ux-coverage.sh emits no US-6 gate rows…`) —
  the dispatch §6-predicted script gap, observed at planning.
- #2003 (`backlog: ui: focus_timing's fleet-value display form reads
  machine-ish ("minted"/"absent")…`) — chunk 1's `roam_value_display`
  form reused verbatim by the UI caption; the human form is a
  follow-up.
- The dispatch-plan §0 corrections (the guard test's app-lane home;
  the `import_settings` :957 line drift) were already recorded there
  — no new issue.
- Searched first (`gh issue list --search`) for stage-digests,
  US-6/gate, and focus_timing display collisions: none open; #1832
  (the digests round) is CLOSED COMPLETED and the digests exist on
  `origin/main` (my first "missing" reading was the stale local
  `main` checkout, not repo drift — no issue).

## 10. Paste-ready stage prompts (the actual branch/file names;
long-command discipline restated verbatim in each)

**Stage 2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk 2 of roaming settings consumption ("UI badge + banner + Adopt + ring", branch feat/roaming-settings-ui). This chunk is MERGE-HELD: the dispatcher shows the operator the real renders before merge — that is not your concern; land the branch, do not push.

1. Read AGENTS.md, the ACCEPTED UX journey plan .artifacts/plans/2026-12-16-roaming-settings-consumption-ux-plan.md (§1 "The editors ruling", §2 R-2/R-3, §3 US-4/US-5/US-6, §4 US-4/US-5/US-6, §6 W-2/W-3/W-6/W-7, §7, §8 — normative), the dispatch plan .artifacts/plans/2026-12-17-roaming-settings-consumption-dispatch-plan.md §0/§1/§3/§6/§7, and the stage-1 plan (.artifacts/plans/2026-12-17-roaming-settings-ui-chunk2-plan.md — ITS decisions D-c1..D-c13, task graph, test catalogue, goldens, and the four operator questions' RECOMMENDED readings are binding; an operator ruling may later flip Q1/Q2/Q3/Q4, that is not yours to predict). Work in ../taskboard-WT-feat-roaming-settings-ui (recreate on the branch if missing: git worktree add ../taskboard-WT-feat-roaming-settings-ui feat/roaming-settings-ui — the branch exists; never re-branch).
2. Implement exactly per the approved plan's §2 task graph, TDD, every commit standalone (rebase-merge hygiene). Hard rules: presentation logic only in the UI layer (the posture arrives folded; the adapter folds UI-shape only); the posture is an enum end to end (never label text in state); no new ActionId (Adopt and the ring are callbacks/requests per §7); every cargo invocation routes through scripts/memory-gate.sh <command>; long commands (expect >~5 min) run backgrounded with short interleaved polls and useful work between polls, and all landed work is committed BEFORE any wait; no tokio::time::sleep in tests (the mock driver clock; poll facts tuples to a deadline); no text assertions (assert the differing count structurally, tones/presence/bools; matches!-style enum equality); freeze the render clock via UiSettings::clock = fixture::PINNED_NOW for goldens; SPDX AGPL-3.0-only header on new .rs files in this crate; the pre-commit hooks run on every commit — never --no-verify.
   The long-command discipline binding you: the coverage trio never runs inside a subagent — your gate is the pre-commit hooks plus scripts/run-quality-gates.sh cargo nextest run --workspace (flock-safe; background + poll; on flock contention with no other useful work, commit all landed work, report "gate deferred: lock held by <holder>", and end the stage — the dispatcher runs the gate). You never run cargo mutants. You never run scripts/run-quality-gates.sh with no arguments. Stage 3 ships; you do not push or open a PR.
3. Land the six tasks of plan §2 in order (each = one commit with the plan's subject); run the fast gate green per task (fmt, clippy -D warnings, nextest --workspace, test --doc, deny via scripts/run-quality-gates.sh).
4. Implement exactly the wiring rows W-2/W-3/W-6/W-7 this chunk claims; embed journey-step tokens in test names (the eight tests of plan §3). Land the guard test every_roaming_setting_has_an_editor_seam in crates/taskboard-app/src/ui.rs and include in your report the evidence that it fails when a roamer lacks a seam (a temporary local probe, reverted — never a committed weakening).
5. Regenerate goldens with TASKBOARD_REGEN_GOLDENS=1 (the run fails by design after regen — review the PNG diff, then commit): the four re-baselines of plan §4 with the stated cause, the new settings-0.5-1000.png + manifest upsert, and verify settings-account-cascade-overlay-1.0-1000.png is byte-identical (state the outcome either way).
6. Then run scripts/ux-coverage.sh .artifacts/plans/2026-12-16-roaming-settings-consumption-ux-plan.md --gate --root . — every one of the 11 UI rows of plan §2's baseline must be FOUND (MISSING on a claimed row is not done; the gate's missing US-6 rows are #2002's known script gap, not yours).
7. No push, no PR. Never push to or merge main.
8. Backlog issues: open/comment on `backlog:` GitHub issues autonomously for any out-of-scope finding (AGENTS §7 standing authorization) — "no push" never means "no issues"; list the numbers in your report.

Report: per-gate results, golden diff summary (which PNGs changed, why), the guard-test failure evidence, the ux-coverage residual set, deviations from the plan (each with a recorded reason).
```

**Stage 3 (review):**

```text
You are the stage-3 REVIEW agent for chunk 2 of roaming settings consumption (branch feat/roaming-settings-ui). This chunk's PR is MERGE-HELD: open the PR and report; the dispatcher runs the operator's render review before merge — do not merge, do not lift the hold.

1. Read AGENTS.md, the ACCEPTED UX journey plan .artifacts/plans/2026-12-16-roaming-settings-consumption-ux-plan.md (§1, §2, §3, §4, §6, §7, §8 — the code-quality mandate and the UX completeness mandate apply to you), the dispatch plan .artifacts/plans/2026-12-17-roaming-settings-consumption-dispatch-plan.md §0/§1/§3/§6/§7, the stage-1 plan (.artifacts/plans/2026-12-17-roaming-settings-ui-chunk2-plan.md), and the mockup companion note (.artifacts/reports/2026-12-16-roaming-settings-mockups-report.md); begin by rebasing onto origin/main (git fetch origin --prune; rebase onto origin/main per AGENTS §8's rebase dance — drop already-merged duplicate commits; push --force-with-lease only if history rewrote), then review the full branch diff versus the post-rebase base in ../taskboard-WT-feat-roaming-settings-ui.
2. Functional focus — this chunk's traps (plan §7): the RoamingPosture fold is total (a missing arm is a fold-test failure, not a silent quiet-class render) and NO clock comparison leaked into it (Decision 33: one differing treatment; the mockup's "fleet wins (fresher clock)" cell is not a state); the banner mounts iff ≥1 key differs and shows the live count; roaming-differs-next-picked dispatches NO command (pure scroll+focus, wraps, re-derived from the live fold — a stale key is never targeted); Adopt dispatches AdoptRoamingSetting per key, refuses typed through the busy lane while pending, and the no-row/non-differing case refuses typed BEFORE staging; the kiosk gate asserts structural absence of every new affordance while the editors still render (a pin, never a skip); the guard test lives in crates/taskboard-app/src/ui.rs and was not weakened; the four settings goldens changed for the stated cause only, settings-account-cascade-overlay-1.0-1000.png byte-identical or the deviation explained, the new settings-0.5-1000 cell recorded in tests/goldens/manifest.toml with the frozen render clock; no text assertions anywhere; the UI layer holds no business logic; the field-edited index contract (5..23) did not shift; the pinned 18 furniture sites all read their constant index.
3. Code-quality mandate: beyond functional review, evaluate (a) code quality: naming, comment discipline (constraints, not narration), idiomatic use of the approved stack, no dead code or speculative generality, test quality per AGENTS §5; (b) SRP: AGENTS §2 crate boundaries are the SRP line — presentation logic only in taskboard-ui-slint, no IO deps; the fleet-value display stays the app lane's one producer (no display formatting re-implemented UI-side); (c) a single level of abstraction per function body. Findings are fixed on the branch (amend/reword — no duplicate-subject fixups).
4. UX completeness mandate: re-run scripts/ux-coverage.sh .artifacts/plans/2026-12-16-roaming-settings-consumption-ux-plan.md --gate --root . — every one of the 11 UI rows FOUND. Execute the walkthrough protocol (docs/ux_planning.org) over US-4 (S1, S3, S4), US-5 (S1–S4) and US-6/S2: the four questions per step with evidence (drive the real journeys in the headless harness), then the six-heuristic pass over the settings rows + banner (both palettes, 1.0 and 0.5 renders). BLOCKER/MAJOR findings are fixed on the branch; MINOR findings become backlog issues. Prepare the operator review pack in your report: the five re-based PNGs (both palettes at 1.0, dark at 0.5) + the ring-button journey evidence — the dispatcher presents them at the merge hold.
5. Re-run the fast gate (scripts/run-quality-gates.sh; any cargo invocation otherwise goes through scripts/memory-gate.sh); any failure is a finding. Never run cargo mutants. Never run scripts/run-quality-gates.sh with no arguments.
6. Ship: push the branch, open the PR to main (body references issue #701, states the MERGE-HELD gate and lists the golden PNGs for the operator), and report the URL — the dispatcher owns gh pr checks --watch, mergeStateStatus CLEAN, teardown, and the operator gate. main is protected: never merge.
7. Backlog issues: open/comment autonomously; list the numbers.
8. Teardown: git -C /home/viktoria/src/taskboard worktree remove --force ../taskboard-WT-feat-roaming-settings-ui; confirm via git worktree list that the removed path was the intended one.

Report: verdict, findings (functional + mandates), what you fixed, PR URL, the operator review pack (golden list), worktree-removed confirmation. Never merge.
```

## 11. Estimated diff

~600–900 lines: `requests.rs` (+30), app minters (+60), the adapter
(+150: fold, seams, ring), `settings-view.slint` (+180: furniture at
18 sites + banner + facts), `settings-facts.slint` (+25),
`settings_vm.rs`/`replies.rs` (+15), journeys file (+350: 8 tests +
fixtures), guard test (+30), inventory/manifest/capture (+60), the
fixture-literal ripple (~12 × 1 line).
