# [Plan] always-on TextButton resting border (Decision 26.4, #1867) — chunk 10

- **Date**: 2026-12-19
- **Kind**: stage-1 chunk plan (planning + implementation, combined
  dispatch) — one widget arm plus the golden re-baseline it forces.
- **Origin**: operator ruling 2026-12-16 (Decision 26.4, FINAL, comment
  on #1867 — "Option A, as drawn"); ruling material
  `.artifacts/reports/2026-12-16-design-batch-needs-design-rulings-report.md`
  Q-1867 (§Group B) and its Decision table row (line ~604); the sheet
  `.artifacts/reports/2026-12-16-design-batch-needs-design-mockups.html`
  §1.1/§1.2 option A; the NORMATIVE UX journey plan
  `.artifacts/plans/2026-12-17-rulings-wave-1-button-border-ux-plan.md`
  (US-1; W-1–W-3; R-1, R-2); the dispatch plan
  `.artifacts/plans/2026-12-17-rulings-wave-1-dispatch-plan.md` §11.
- **Branch**: `feat/textbutton-resting-border` (worktree
  `taskboard-WT-feat-textbutton-resting-border`, off `origin/main`
  78a6853f6). Merge-held (§13 of the dispatch plan).

## 1. The one-arm delta (the decision the ruling asks stage 1 to settle)

**Widget**: `crates/taskboard-ui-slint/ui/widgets/text-button.slint`.

### 1a. Thickness — the ruling's core leg

`border-thickness()`'s final (normal-emphasis, regular-size) leg flips
from the hover/focus-conditional to the always-on value, with the
disabled posture preserved (UX plan R-1: disabled buttons are not
pressable, the #1674 law stays; the dispatch amendment: cta/compact/
disabled postures unchanged, disabled-only goldens byte-identical):

```slint
} else {
    root.enabled || touch.has-hover || scope.has-focus
        ? Theme.focus-ring-width : 0
}
```

Truth table vs today: enabled at rest 0 → `focus-ring-width` (THE
ruling); enabled hover/focus unchanged; disabled at rest 0 (unchanged);
disabled hover/focus unchanged (the `enabled ||` keeps their existing
border).

### 1b. Colour — the rest state uses `Theme.border` (the sheet's drawing)

Dispatch prompt 10.1(a) asks stage 1 to decide the rest colour per the
sheet. The drawing is explicit twice:

- sheet §1.2 option A's card `.tb.always { border: var(--focus-ring-width)
  solid var(--color-border) }` (line 140), and
- the companion mockups report's token note: "The Q-1867 border options
  differ only in *when* `--focus-ring-width` of `--color-border` paints."

`--color-border` maps to `Theme.border`; `--color-focus-ring` maps to
`Semantic.focus-ring`. The A card also states "hover/focus unchanged" —
and production's normal-emphasis `border-colour()` returns
`Semantic.focus-ring` unconditionally, so hover/focus render the
focus-ring colour today and must keep doing so. Decision:

```slint
pure function border-colour() -> color {
    if (root.emphasis == TextButtonEmphasis.cta) {
        scope.has-focus && root.enabled ? Semantic.focus-ring : Theme.border
    } else {
        touch.has-hover || scope.has-focus ? Semantic.focus-ring : Theme.border
    }
}
```

Rest = `Theme.border` (the drawn grey hairline); hover/focus lift to
`Semantic.focus-ring` exactly as today. No token value changes (R-2:
`Theme.focus-ring-width` reused as-is). Grammar note for the census:
this makes the normal+regular rest border match the cta rest border
(`Theme.border`, focus-ring lift) — one border colour grammar, two
thickness ladders; the compact arm's rest colour stays
`Semantic.focus-ring` as it is today (compact posture is frozen by the
amendment — not re-ruled here).

### 1c. Comment law

The ladder comment (`text-button.slint:74-79`) is updated: normal+
regular becomes "raised; disabled→surface; the always-on `Theme.border`
border whose hover/focus lift stays the focus-ring colour; disabled
keeps no at-rest border".

### 1d. No other widget change

No sizing, background, label, tooltip or gate change. The background
hover arm stays absent for regular buttons (the sheet's
`.tb.always.hover` background lift is the compact/cta treatment; the A
card's "hover/focus unchanged" wins — the UX plan's S1 escape column:
"Hover/focus tint behaviour is unchanged on top of the always-on
border").

## 2. Re-baseline enumeration — by rendering, not by guessing

Method (binding): hash every committed PNG (sha256, pre-change), make
the widget change, re-render the whole corpus through the atlas
re-render path — `TASKBOARD_REGEN_GOLDENS=1` over all three capture
binaries (`--test journey_suites --test atlas_suites
--test probe_composition`), never hand-edited pixels — then diff bytes
against the pre-change hashes. The regen run is designed to fail (the
regen markers); the evidence is the byte diff.

Predicted changed set (from the call-site census below; the render diff
is the oracle — any PNG changing outside this list is investigated as a
defect, never re-baselined blindly):

| Golden(s) | Surface staging a resting enabled normal regular TextButton |
|---|---|
| `status-panel-1.0-1000` (+sidecar) | status panel: "Restart daemon" (remediation-permitted true on desktop) + "Refresh" (always enabled) enabled; "Kill holder"/"Force unlock" render disabled in the same frame and must stay borderless |
| `settings-1.0-600/1000/1500` (+sidecars) | settings view: "Sign in", "Remove", row action / "Restore" / "Refresh" buttons (busy=false in the divergence fixture) |
| `settings-light-1.0-1000` | the light twin of the same surface |
| `settings-account-cascade-overlay-1.0-1000` | the settings view under the armed cascade overlay (the overlay's own buttons are cta; the settings furniture around it carries the normal buttons) |
| `export-dialog-1.0-1000` (+sidecar) | the dialog's two normal buttons over the host's cta row — the cta+normal side-by-side frame |
| `widget-catalogue-0.5-500 / 1.0-1000 / 3.0-3000` (+sidecars) | the "Catalogue button" row — the widget pinned in isolation (S3) |
| `labels-overlay-1.0-1000` | "Restore all deleted labels" (overlay open, no form) |
| `today-habits-1.0-1000` | the habit card's phrase button (editing-enabled on desktop) |

Both palettes (dark + `settings-light`), both judged scales (0.5 via
`widget-catalogue-0.5-500`, 1.0 elsewhere) represented.

Predicted byte-identical (the not-expected set — proven by hash):
`board-*`, `today-*` (incl. `today-two-column`, `today-empty`,
`today-light*`), `task-view*` (the "History" button sits in the habit
editor, not in the captured task detail), `kiosk-board`, `kiosk-today`,
`today-habits-kiosk-0.5-1000` (phrase button gated disabled),
`habit-history-1.0-1000` (both pager buttons clamped-disabled: the
fixture's single month satisfies `can_page_back`/`can_page_forward`
false), `stack-view-1.0-1000`, `review-*` (the walk overlay's buttons
are compact), `capture-overlay-*`, `action-menu-*`, `search-palette-*`,
`plan-next-day-*`, `alarm-window-*`, `notification-3.0-1000`,
`focus-overlay*`, `confirm-strip-*` (compact), `recur-editor-*`,
`due-editor-datepicker`, `track-entries-1.0-1000`, `board-empty`,
`board-drag-indicator`, `board-overflow`, `labels-form-open` (bulk
button hidden), `labels-submenu-*` (menu page, not the overlay),
`icon-probe-1.0-392`, `task-view-focus-cell-1.0-900`, `review-ledger`,
`review-empty*`. Every one of these carries only cta/compact/disabled
buttons or none.

Sidecar law (#1879 remount cells, the dispatch amendment): every
re-baselined golden covered by a remount/atlas cell (`settings-*`,
`status-panel`, `export-dialog`, `widget-catalogue-*`) gets its
`.geometry.toml` re-minted from the same shared fixture by the same
regen pass (`write_cell` writes PNG + sidecar + manifest atomically);
the remount tests (`the_settings_remount_cells_hold`,
`the_status_panel_atlas_cell_holds`, `the_export_dialog_atlas_cell_holds`,
`the_widget_catalogue_cells_hold_across_the_three_scales`) must pass on
the compare run. Sidecars of cells whose PNG is byte-identical are
restored post-regen (their re-mint would only bump the capture date —
churn without a pixel cause); `manifest.toml` must come out unchanged
(toml_edit upsert of identical values) — verified, restored if churn.

## 3. Posture pins (TDD: red before the arm change, green after)

Fixture (`tests/widget_framework_probe.slint`): the proof mount gains a
size axis and border observation seams (the `seg-border-*` precedent,
line 232-234 — reading the realized properties off the mounted widget;
no new TextButton seam needed):

- `in-out property <TextButtonSize> probe-button-size:` (default
  regular), wired to the mount's `size:`;
- `out property <length> button-border-width: probe-button.border-width;`
- `out property <color> button-border-color: probe-button.border-color;`

(`TextButtonSize` joins the probe's import line.)

Tests (`tests/probes/widget_framework_probe_tests.rs`), all typed
structural reads against the `theme-border` / `semantic-focus-ring` /
`theme-focus-ring-width` seams — no text, no pixel assertions:

1. `the_normal_regular_text_button_paints_its_border_at_rest` — THE new
   law: at rest (no pointer, no focus) width == `theme-focus-ring-width`,
   colour == `theme-border`. RED before §1 (width 0, colour focus-ring),
   green after.
2. `the_disabled_normal_button_keeps_the_borderless_rest_posture` —
   enabled=false at rest → width 0 (R-1; green before and after).
3. `the_normal_hover_lift_stays_the_focus_ring_colour` — PointerMoved
   onto the button (the `open_modal` geometry-pass idiom) → width ring,
   colour `semantic-focus-ring` (pins hover unchanged; green before and
   after).
4. `the_normal_focus_lift_stays_the_focus_ring_colour` — request-focus
   → colour `semantic-focus-ring` (green before and after).
5. `the_cta_posture_is_unchanged` — emphasis=cta at rest → width ring,
   colour `theme-border`; disabled cta → width ring (always-on), colour
   `theme-border` (green before and after).
6. `the_compact_posture_is_unchanged` — size=compact at rest → width
   ring, colour `semantic-focus-ring` (the existing compact quirk,
   frozen by the amendment; green before and after).

## 4. ux-coverage evidence binding (#1285 aliases)

The accepted UX plan's §6 nominations (`us1_s1/s2/s3_...`) name invented
evidence fns, and their file sides pointed at `journeys/golden_visuals.rs`
while the behavior-bearing captures live in the atlas binary (the status
panel, settings remount and catalogue cells are atlas members). The
gate's #1285 mechanism resolves an alias by searching the target fn
inside the NOMINATED file, so the binding corrects both halves
mechanically (no design change): the §6 file sides now name the atlas
files, and the alias lines (added under the plan's §9) bind the
invented names to the real capture tests:

    test-alias: us1_s1_status_panel_resting_border_golden_rebaseline -> crates/taskboard-ui-slint/tests/atlas/surfaces.rs::the_status_panel_atlas_cell_holds
    test-alias: us1_s2_settings_confirm_resting_border_golden_rebaseline -> crates/taskboard-ui-slint/tests/atlas/legacy_remount.rs::the_settings_remount_cells_hold
    test-alias: us1_s3_widget_catalogue_resting_border_golden_rebaseline -> crates/taskboard-ui-slint/tests/atlas/catalogue.rs::the_widget_catalogue_cells_hold_across_the_three_scales

Gate verified green at plan time (exit 0: 11 FOUND, 3 BOUND, 0
MISSING).

AC-1's structural half is pin 1 of §3 (the plan's AC-1 wording:
"structural widget-state assertion, not pixel text"); AC-2's half is
the re-baselined corpus. The gate:
`scripts/ux-coverage.sh .artifacts/plans/2026-12-17-rulings-wave-1-button-border-ux-plan.md --gate --root .` — exit 0, run without a pipe.

## 5. Merge-hold render evidence (§13)

Staged under `/var/tmp/textbutton-resting-border-review/` (outside the
repo): real-window renders through the journey harness snapshot path
(`support::driver` software renderer), cells:

- status panel, settings, export dialog (cta + normal side by side) ×
  dark/light × 1.0/0.5 — the 1.0 dark/light legs double as the
  re-baselined goldens; the missing axes (0.5, light-0.5) render
  through a throwaway scratch capture (untracked test file, deleted
  before the handoff gates; never committed);
- a before/after pair per family with a committed pre-change golden
  (`git show origin/main:<png>` labelled "before"; the re-baselined
  committed golden labelled "after");
- `README.md` naming each cell and what to look at (the rest border's
  colour/weight vs the cta hairline; the disabled buttons staying
  borderless; the 0.5 legibility).

## 6. Docs

- `docs/ux-surface-census.org` — a Decision 26.4 amendment note on the
  button-primitives block (the §round-9 W3 block, ~line 300): the
  always-on border now covers every normal-size TextButton (rest =
  `Theme.border` at `Theme.focus-ring-width`, hover/focus lift
  unchanged, disabled keeps the borderless rest posture); the
  hover-only law for regular buttons is retired app-wide (#1867).
- `docs/` and `.slint` comment sweep: the only hover-only-law
  statements found are the widget's ladder comment (§1c) and the
  issue/census text above — the census has no separate status-panel
  row; the issue body names it and closes with the PR.
- `scripts/mutation-accepted.txt` untouched (`.slint` is not mutated;
  no pinned `.rs` line moves — the only production `.rs` edits are none:
  the delta is entirely in `.slint` + tests).

## 7. Commits (each builds, hooks green, on its own)

1. `docs(plan): always-on border on normal TextButtons (chunk 10)` —
   this file + the UX plan's alias block.
2. `feat(ui-slint): always-on resting border on normal TextButtons` —
   the widget arm (§1), the probe seams + six pins (§3; the red/green
   evidence recorded in the stage report).
3. `test(ui-slint): re-baseline goldens for the resting TextButton border`
   — exactly the §2 manifest, per-file causes in the body, sidecars
   re-minted.
4. `docs(ux): record Decision 26.4 in the census` — the census note.

Handoff gate: fmt check, clippy `-D warnings`, the full suite through
`scripts/run-quality-gates.sh cargo nextest run --workspace`,
`cargo test --doc --workspace`, `cargo deny check` — every cargo
invocation through `scripts/memory-gate.sh`. No push, no PR, no
worktree removal (stage 3 owns the ship step).
