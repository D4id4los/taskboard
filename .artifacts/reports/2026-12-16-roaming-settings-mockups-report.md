# Roaming settings consumption mockups — companion note (2026-12-16, issue #701; amended for Decisions 23–24)

Companion to `.artifacts/reports/2026-12-16-roaming-settings-mockups.html`
(open the sheet locally from your checkout: `file://<checkout>/.artifacts/reports/2026-12-16-roaming-settings-mockups.html`
— it is self-contained/offline, palette switch or pin with `#light`).
UX journey plan (DRAFT, rulings recorded):
`.artifacts/plans/2026-12-16-roaming-settings-consumption-ux-plan.md`.

## Ruling record (2026-12-16)

- **Decision 23**: Q1 = publish-back (two-way); Q2 = per-row badge AND the
  differing-count banner with a ring "next differing setting" button, together;
  Q3 = one click per setting, no adopt-all; Q4 = the 15-key roam-set confirmed;
  Q5 = kiosk confirmed (silent apply + publish).
- **Decision 24**: Q6 moot — "All settings that are fleet synced should be
  editable in the UI". They already are: the settings view has editors for all
  15 roam-set keys (landed 2026-11-04). Every roam-set edit publishes; an
  invariant test (`every_roaming_setting_has_an_editor_seam`, plan §8) guards
  future roamers against landing read-only. The read-only rows on that screen
  are device facts, which do not roam by design.

## Root causes (why this round exists, with anchors)

| Fact | Anchor |
|---|---|
| The roaming settings home syncs and persists but nothing consumes it — the app lane is the snapshot's single writer and never reads the home | `crates/taskboard-domain/src/state.rs:70-77` (`settings` snapshot doc), `crates/taskboard-domain/src/state.rs:48-53` (`roaming` home) |
| The snapshot is minted solely from the decoded figment config | `crates/taskboard-app/src/ui.rs:422` (`settings_snapshot_from_config`), reply mirror `crates/taskboard-app/src/ui.rs:485` |
| The snapshot's only write path is the whole-snapshot command | `crates/taskboard-domain/src/messages.rs:978` (`UpdateSettings`) |
| The roam-set is the landed 15-key pinned list | `crates/taskboard-domain/src/settings.rs:816` (`ROAMING_SETTING_NAMES`), pin test `roaming_setting_names_is_exactly_the_classified_list` |
| Ingest folds rows per-key LWW (ties to the import) into the persisted home | `crates/taskboard-state/src/actor.rs:1497-1498`, fold `crates/taskboard-domain/src/settings.rs:952` (`import_settings`) |
| The home hydrates at boot from migration 0024 | `crates/taskboard-storage-sqlite/migrations/0024_roaming_settings.sql`, hydration test `crates/taskboard-storage-sqlite/src/connect.rs:216` |
| All 15 roam-set keys are ALREADY editable in the settings view (Decision 24's premise) | the commit funnels + pick seams: `crates/taskboard-ui-slint/src/adapter/settings.rs:1013-1031`, `:2515`, `:2572`, `:2624`, `:2677`; the `field-edited`/`general-committed` text fields in `crates/taskboard-ui-slint/ui/views/settings-view.slint` |
| The settings rows' per-key fact badge grammar (what the roaming badge joins) | `crates/taskboard-ui-slint/ui/views/settings-view.slint` (`SettingsFactRow`, `env-locked`, struct at :54-58) |
| A fleet value unused locally renders nothing today | the view has no roaming posture field anywhere; the §1 crop shows the closest committed state (the same screen's editable rows) |
| Config-file/CLI edits are observable by the app lane (they publish too) | the landed live reload: `crates/taskboard-app/src/config_watcher.rs` → `SystemEvent::ConfigReload(ConfigReloadOutcome)` → the whole-snapshot apply (2026-11-19 #909/#910; census `config.reload_outcome_display`), and `config set`'s atomic overlay write (census `settings.knob_set`, CLI column) |

## Token changes per option (unchanged by the rulings)

No new tokens; the ruled treatment re-points existing semantic tones only
(embedded via `scripts/mockup-tokens.py --html`, drift check green):

- **Q2-A badge (ruled, with B)** — quiet class unmarked; roaming-only rows take
  `--semantic-sync-active`; both-present-differing takes `--semantic-warning`;
  Adopt pick outlined in `--color-focus-ring`; env-locked composes unchanged.
- **Q2-B banner (ruled, with A)** — the warning tone on a left rule; the ring
  button outlined in `--color-focus-ring`; the banner mounts iff ≥1 key differs.
- **Q3-A per-key Adopt (ruled)** — reuse Q2-A's tones; no adopt-all chrome.
- **Decision 24 editors** — no new chrome: the editor commit funnels exist; the
  sheet's §3.2 approximation adds only an input styled from
  `--color-surface`/`--color-border`.

## Goldens the ruled set touches (cause per golden)

| Golden | Cause |
|---|---|
| `crates/taskboard-ui-slint/tests/goldens/settings-1.0-600.png` | the roam-set rows gain the posture badge AND the banner mounts above them |
| `crates/taskboard-ui-slint/tests/goldens/settings-1.0-1000.png` | same, at the 1000px golden width |
| `crates/taskboard-ui-slint/tests/goldens/settings-1.0-1500.png` | same, at 1500px |
| `crates/taskboard-ui-slint/tests/goldens/settings-light-1.0-1000.png` | the light-palette twin of the same change |
| `crates/taskboard-ui-slint/tests/goldens/settings-account-cascade-overlay-1.0-1000.png` | untouched expected — the cascade overlay does not render the general/facts rows; re-verify only if the ruled treatment touches the facts composition |

## Openness

Q1–Q6 are all ruled (Decisions 23–24, recorded on the sheet's ruled banner and
§4). The plan remains DRAFT awaiting the operator's acceptance of the amended
plan; nothing is implementation-approved until that acceptance.
