# Design-batch needs-design mockups — Companion Note

- **Date**: 2026-12-16
- **Sheet**: `.artifacts/reports/2026-12-16-design-batch-needs-design-mockups.html`
  (self-contained; open locally — repo-relative golden crops resolve from the checkout).
- **Branch**: `design/batch-needs-design-rulings-2026-12-16` (based on `origin/main`
  at `ef57e8110`). Companion ruling report:
  `2026-12-16-design-batch-needs-design-rulings-report.md` (all fourteen questions).

## Scope

Six visual/interaction questions on the sheet (Q-1867, Q-1893, Q-1902, Q-1926,
Q-1954, Q-1968), plus a "no question" banner for #1853 (premise superseded by the
landed #1829 — evidence in the main report, group D). The other eight issues are
plain-language questions answered in the main report alone.

## Root causes / current-state anchors (verified at `ef57e8110`)

- **Q-1867 — the hover-only border on normal TextButtons**:
  `crates/taskboard-ui-slint/ui/widgets/text-button.slint:97-104` —
  `border-thickness()` returns `Theme.focus-ring-width` unconditionally for
  `cta` and `compact`, but for normal size only `touch.has-hover || scope.has-focus`,
  else 0. Measured on the committed golden `status-panel-1.0-1000.png`
  ("Restart daemon"/"Refresh" borderless at rest); the dialog treatment
  (always-bordered) is `widget-catalogue-1.0-1000.png` (Cancel/Save).
- **Q-1893 — the fold divergence**:
  `crates/taskboard-app/src/escalation.rs:506` (`awaiting_alarms` filters
  `Insistence::Alarm` only — anchor-blind) vs
  `crates/taskboard-ui-slint/src/presentation.rs:3476-3506`
  (`alarm_window_rows` filters `Insistence::Alarm` AND `ReminderAnchor::Alarm`;
  its comment "always alarm-anchored" is true only for the implicit defaults).
  The rule's insistence reaches the payload at
  `crates/taskboard-domain/src/reminders.rs:804-814`; the CLI accepts `alarm`
  at `crates/taskboard-app/src/cli.rs:750-752,1032`.
- **Q-1902 — the dead-space right-button half**:
  `crates/taskboard-ui-slint/ui/widgets/anchored-overlay.slint:345-349` and
  `child-overlay-panel.slint:204-207` — the dead-space `TouchArea` routes
  `clicked` (left release) only; the underlay's right-button-down dismissal
  (`anchored-overlay.slint:174-177`, `:270-273`) has no dead-band counterpart.
- **Q-1926 — the capture law vs the focused segment**:
  `ui/app-window.slint:4` (the Rust-installed capture-phase interception);
  view-chain bindings `keymap/presets.rs:287` (Today Return = HabitEdit),
  `:688` (Board Space = TaskComplete), `:707` (Today Space); the widget-level
  raw-key half is intact at `ui/widgets/focus-stops.slint:32-40`.
- **Q-1954 — the unvalidated re-home and the tested edit-form posture**:
  `crates/taskboard-domain/src/merge.rs:1664-1666` (`HabitRecord::Moved`
  adopts the target board unconditionally);
  `src/presentation.rs:10060-10099` (`habit_edit_board_projection`: deleted
  current board → empty label, no selection; tests `:13920` archived,
  `:13958` deleted).
- **Q-1968 — the one-option-is-no-offer law on the edit row**:
  `src/presentation.rs:10094` (`picker_offered = options.len() > 1`).

## Token changes per option

**None.** Every option reuses the existing tokens; no token is minted,
re-pointed, or re-baselined. The approximated specimens compose
`--color-*`, `--semantic-*`, typography and geometry tokens only
(the sheet's embedded `<style id="mockup-tokens">` block is the verbatim
`python3 scripts/mockup-tokens.py --html` output; `--check` green; no
hand-copied colour). The Q-1867 border options differ only in *when*
`--focus-ring-width` of `--color-border` paints, and Q-1954-B's badge tint
reuses `--semantic-warning`.

## Goldens each option would touch

- **Q-1867-A** — the only heavy option: re-baselines every committed golden
  containing a resting normal-size TextButton (status-panel, settings,
  widget-catalogue, today/board toolbars, dialogs' secondary verbs — most of
  the 109-PNG corpus). **B**: none. **C**: `status-panel-*.png` families only.
- **Q-1893-A** — the committed `alarm-window-1.0-{351,600,1500}.png` stay
  byte-identical (no current fixture stages an alarm-insistent reminder rule);
  the new row shape needs a **new** golden + journey, not a re-baseline.
  **B/C**: none.
- **Q-1902, Q-1926, Q-1954, Q-1968** — none: all states are transient
  (pointer/keyboard routing, form postures) that no committed golden captures;
  coverage is new probe legs/journeys/fixtures, never re-baselines.
- **#1853 closure** — none.

## Goldens cropped by the sheet (all measured)

- `crates/taskboard-ui-slint/tests/goldens/status-panel-1.0-1000.png` —
  crop (24, 762) 560×92: the borderless Restart daemon / Refresh buttons;
  crop (200, 0) 150×62: the Board | Today segments with focus on "Today".
- `crates/taskboard-ui-slint/tests/goldens/widget-catalogue-1.0-1000.png` —
  crop (395, 540) 290×60: the always-bordered dialog Cancel / Save.
- `crates/taskboard-ui-slint/tests/goldens/alarm-window-1.0-600.png` —
  crop (0, 0) 600×52: the alarm row with its Done / snooze / dismiss affordances.

## Mockup-sheet craft notes

- Built from `.artifacts/templates/mockup-sheet.html`; the token block is the
  generator's output spliced verbatim (`scripts/mockup-tokens.py --html`;
  `--check` green on the committed template).
- Current-look specimens are the golden crops named above; every alternative
  and every transient-state "current posture" (edit-form fields, nested-overlay
  diagram) is labelled "approximated from source". No golden was re-baselined.
- Both palettes via the switch (every token re-resolves under
  `data-palette`); scale 1.0 cells throughout and true kiosk 0.5 cells where
  hairlines decide (Q-1867's border), zoom 2x where sub-pixel deltas matter.
