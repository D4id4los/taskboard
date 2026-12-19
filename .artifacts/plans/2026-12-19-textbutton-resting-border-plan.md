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
focus-ring colour today and must keep doing so. Decision — per SIZE
leg, because the normal-emphasis colour arm serves compact too and the
compact posture is frozen by the amendment:

```slint
pure function border-colour() -> color {
    if (root.emphasis == TextButtonEmphasis.cta) {
        scope.has-focus && root.enabled ? Semantic.focus-ring : Theme.border
    } else if (root.size == TextButtonSize.compact) {
        Semantic.focus-ring
    } else {
        touch.has-hover || scope.has-focus ? Semantic.focus-ring : Theme.border
    }
}
```

Regular rest = `Theme.border` (the drawn grey hairline); hover/focus
lift to `Semantic.focus-ring` exactly as today. Compact keeps its
pre-existing unconditional focus-ring rest colour — the first cut of
this arm (no compact leg) changed compact's rest colour and was caught
RED by the compact posture pin (§3 pin 6) before any golden was
touched; the compact leg is the fix. No token value changes (R-2).
Grammar note for the census: the normal+regular rest border now
matches the cta rest border (`Theme.border`, focus-ring lift) — one
border colour grammar, two thickness ladders.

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
re-render path — `TASKBOARD_REGEN_GOLDENS=1` over the four capture
binaries (`--test journey_suites --test atlas_suites
--test probe_composition --test probe_pixel`, `--no-fail-fast` because
the regen markers are designed failures and nextest's fail-fast would
cancel the corpus) — then diff bytes against the pre-change hashes.
The regen run is designed to fail (the regen markers); the evidence is
the byte diff.

**Render-proven manifest (110 PNGs hashed; 9 changed; 101
byte-identical).** Every changed frame's pixels localize to TextButton
outlines (pixel-level bboxes verified):

| Golden | Cause (the one widget-arm delta) |
|---|---|
| `status-panel-1.0-1000` (+sidecar) | "Restart daemon" + "Refresh" (enabled, at rest) gain the border; "Kill holder"/"Force unlock" render disabled in the same frame and stay borderless (bbox = the two full-width outlines, y 771–852) |
| `export-dialog-1.0-1000` (+sidecar) | "Preview" + "Copy" (enabled, at rest) gain the border — the cta+normal side-by-side frame |
| `labels-overlay-1.0-1000` | "Restore all deleted labels" (overlay open, no form) gains the border |
| `today-habits-1.0-1000` | the two habit cards' phrase buttons (editing-enabled desktop posture) gain the border |
| `habit-history-1.0-1000` (+sidecar) | the today view's habit phrase button visible BESIDE the history overlay panel gains the border (sidecar rect x 899, y 201.5, 17×33); the pager's `<`/`>` stay borderless (clamped-disabled, as predicted) |
| `settings-account-cascade-overlay-1.0-1000` | the settings roster rows' TextButtons visible beside the armed cascade overlay gain the border |
| `widget-catalogue-0.5-500 / 1.0-1000 / 3.0-3000` (+sidecars) | the "Catalogue button" row — the widget pinned in isolation (S3) |

Scales: 0.5 via `widget-catalogue-0.5-500`, 1.0 elsewhere, 3.0 via the
catalogue. Palettes: **dark only in the changed set; light is proven
absent** — every light golden (`board-light-*`, `today-light`,
`today-two-column-light`, `task-view-light`, `settings-light`,
`review-empty-light`, `focus-overlay-light`) is byte-identical because
no light frame carries a resting enabled normal-regular TextButton (the
light staging shares the dark frames' content; the palette resolution
of the new border is exercised in the merge-hold evidence cells
instead).

Notable not-expected results (byte-identical, with the render-proven
cause): `settings-1.0-{600,1000,1500}` + `settings-light-1.0-1000` —
the divergence staging's visible frame mounts several normal-regular
TextButtons ("Sign in", "Remove", "Disconnect", the files-board row
actions) but EVERY one of them is disabled in that staging
(the `busy` machine + the invalid draft's `save-enabled: false` gate),
so the disabled rest posture keeps them borderless and no pixel moves —
CORRECTED at stage-3 review: the first cut of this paragraph claimed
the visible frame carries zero TextButton elements / the rows sit
below the fold, which the committed PNG disproves — "Sign in" and the
roster row are visibly in-frame at y≈450/500; the sidecar's element
dump was the wrong oracle, it does not track TextButtons). The rulings
report's "settings" mention was a prediction, not a measurement; the
render oracle overrules it. The rest of the not-expected set (101 PNGs
total) is
byte-identical by hash: board/today/task-view/kiosk/review/capture/
action-menu/search-palette/plan-next-day/alarm/notification/focus/
confirm-strip (compact)/recur/due-editor/track-entries/labels-form-open
(button hidden)/labels-submenu (menu page)/stack-view/icon-probe/
today-habits-kiosk (phrase button gated disabled), all carrying only
cta/compact/disabled buttons or none.

Sidecar law (#1879 remount cells, the dispatch amendment): the six
re-baselined atlas cells' `.geometry.toml` re-minted from the same
shared fixtures by the same regen pass — each verified to differ from
committed ONLY in the capture date (borders move no rects); the
remount tests (`the_status_panel_atlas_cell_holds`,
`the_export_dialog_atlas_cell_holds`, `the_habit_history_atlas_cell_holds`,
`the_widget_catalogue_cells_hold_across_the_three_scales`,
`the_settings_remount_cells_hold` — the last byte-identical) pass on
the compare run. The other 53 sidecars the regen rewrote were
capture-date-only churn on unchanged cells and were restored from git;
`manifest.toml` came out unchanged (toml_edit upsert of identical
values).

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
