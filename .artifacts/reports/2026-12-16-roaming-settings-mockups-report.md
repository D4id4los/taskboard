# Roaming settings consumption mockups — companion note (2026-12-16, issue #701)

Companion to `.artifacts/reports/2026-12-16-roaming-settings-mockups.html`
(open the sheet locally from your checkout: `file://<checkout>/.artifacts/reports/2026-12-16-roaming-settings-mockups.html`
— it is self-contained/offline, palette switch or pin with `#light`).
Draft UX journey plan: `.artifacts/plans/2026-12-16-roaming-settings-consumption-ux-plan.md`.

## Root causes (why this round exists, with anchors)

| Fact | Anchor |
|---|---|
| The roaming settings home syncs and persists but nothing consumes it — the app lane is the snapshot's single writer and never reads the home | `crates/taskboard-domain/src/state.rs:70-77` (the `settings` snapshot doc comment), `crates/taskboard-domain/src/state.rs:48-53` (`roaming` home) |
| The snapshot is minted solely from the decoded figment config | `crates/taskboard-app/src/ui.rs:422` (`settings_snapshot_from_config`), reply mirror `crates/taskboard-app/src/ui.rs:485` (`settings_snapshot_from_domain`) |
| The snapshot's only write path is the whole-snapshot command | `crates/taskboard-domain/src/messages.rs:978` (`UpdateSettings`) |
| The roam-set is the landed 15-key pinned list (user intent roams; machine facts stay local) | `crates/taskboard-domain/src/settings.rs:814` (`ROAMING_SETTING_NAMES`), pin test `roaming_setting_names_is_exactly_the_classified_list` in the same file |
| Ingest folds rows per-key LWW (ties to the import) into the persisted home | `crates/taskboard-state/src/actor.rs:1497-1498`, fold `crates/taskboard-domain/src/settings.rs:952` (`import_settings`) |
| The home hydrates at boot from migration 0024 | `crates/taskboard-storage-sqlite/migrations/0024_roaming_settings.sql`, hydration test `crates/taskboard-storage-sqlite/src/connect.rs:216` |
| The settings rows' per-key fact grammar (the badge a roaming badge joins) | `crates/taskboard-ui-slint/ui/views/settings-view.slint` (`SettingsFactRow`, `env-locked` field, struct at :54-58) |
| A fleet value unused locally renders nothing today | the settings view has no roaming posture field anywhere; the §1 crop shows the closest committed state |

## Token changes per option

No new tokens anywhere; every option re-points existing semantic tones only
(all referenced as `var(--semantic-*)` on the sheet, embedded via
`scripts/mockup-tokens.py --html`, drift check green):

- **Q2-A (recommended)** — quiet class unmarked; roaming-only rows take
  `--semantic-sync-active`; both-present-differing takes `--semantic-warning`;
  Adopt pick outlined in `--color-focus-ring`. Env-locked composes unchanged.
- **Q2-B (banner)** — same warning tone on a left rule (`--semantic-warning`);
  no row tones change.
- **Q2-C (silent)** — no tones at all.
- **Q1-A / Q1-B** — same Q2-A tones; B additionally renders converged rows in
  `--semantic-sync-active` (no new tone).
- **Q3-A / Q3-B** — reuse Q2-A's tones; B adds a head-level banner (Q2-B's furniture).

## Goldens each option would touch (cause per golden)

| Golden | Touched by | Cause |
|---|---|---|
| `crates/taskboard-ui-slint/tests/goldens/settings-1.0-600.png` | Q2-A / Q2-B | the settings view's rows gain the roaming posture badge (or the banner mounts above them) |
| `crates/taskboard-ui-slint/tests/goldens/settings-1.0-1000.png` | Q2-A / Q2-B | same, at the 1000px golden width |
| `crates/taskboard-ui-slint/tests/goldens/settings-1.0-1500.png` | Q2-A / Q2-B | same, at 1500px |
| `crates/taskboard-ui-slint/tests/goldens/settings-light-1.0-1000.png` | Q2-A / Q2-B | the light-palette twin of the same change |
| `crates/taskboard-ui-slint/tests/goldens/settings-account-cascade-overlay-1.0-1000.png` | none expected | the cascade overlay does not render the general/facts rows; re-verify only if the ruled treatment touches the facts composition |

Q1/Q3 rulings change no goldens by themselves (behaviour + pick affordance;
the pick only renders under Q2-A). Any golden re-baseline happens at the
implementation chunk's UI stage, never for the mockup itself.

## Openness

Nothing is approved: the sheet and this note propose; the operator rules by the
numbered questions (Q1–Q6, sheet §4 = plan §10). The draft UX journey plan stays
DRAFT until those rulings land.
