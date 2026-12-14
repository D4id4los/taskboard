# [Plan] M2c — Option-Switcher Chrome: One Ring Language (Segmented, Chips, Dropdown, Sibling Panels) (`#1708`)

- **Date**: 2026-12-04
- **Kind**: TDD implementation plan (dispatch chunk work order). Origin
  (UX law): `.artifacts/plans/2026-12-04-m2c-option-switcher-chrome-ux-plan.md`
  — chunk from it, never instead of it. Design origin: the M2c mockup
  exploration `.artifacts/reports/2026-12-04-m2c-option-switcher-mockups.html`
  + `...-report.md`, as **ruled by the operator on 2026-12-04** (Q1 = A
  with stronger selected/unselected contrast; Q2 = blue focus ring
  inside; Q3 = B outlined chips; **Q3-check DECIDED 2026-12-04 = green
  border + green check**; Q4 = B with blue kept for the open
  dropdown's CURSORed row; Q5 = field wears the grey ring at rest;
  Q6 = siblings in the same pass). No open ruling remains.
- **Base**: `origin/main` @ `d4ef403c` (verified: `origin/main` is
  exactly the branch base of `feat/ui-m2c-option-switcher-mockups`).
  All `file:line` anchors below are against `d4ef403c`; re-anchor after
  each stage lands.
- **Issues**: `#1708` (this round); cross-referenced: `#1809` (no
  ToggleStrip golden — stays open, this round adds probes not goldens),
  `#1810` (dropdown hover — stays out, R-3), #1465 (chip glyph ruling —
  extended by the decided Q3-check).
- **Ruling-faithfulness note**: Q3's "outlined per-slot chips with
  CheckBox-grammar borders" is planned **as option B was mocked and
  approved** (1px `Theme.border` rest outline, 2px `Semantic.success`
  checked border — decision D-2 below); a 2px-everywhere literal
  CheckBox-width reading is a one-line variant if review prefers it.

## 0. SQLite, domain & wire-impact statement

**ZERO SQLite, domain, storage, sync, or `StateCommand`/`UiRequest`/
`ActionId` changes.**
- Zero edits to `crates/taskboard-domain`, `crates/taskboard-state`,
  `crates/taskboard-storage-sqlite`, `crates/taskboard-sync-nextcloud`,
  `crates/taskboard-sync-files`, `crates/taskboard-sync-files-nextcloud`,
  `crates/taskboard-app`, and zero edits to
  `crates/taskboard-domain/src/messages.rs`,
  `crates/taskboard-ui-slint/src/requests.rs`,
  `crates/taskboard-ui-slint/src/actions.rs`.
- Rust production edits are confined to
  `crates/taskboard-ui-slint/src/palette.rs` (two new palette fields +
  two `apply()` pushes) — data only, no logic. All other production
  edits are `.slint` files. Every journey in the UX plan dispatches the
  exact pre-round commands (UX plan §7 zero-delta rows).

## Decision ledger (the numbers the operator asked for)

### D-1 — Selected vs unselected segment contrast (Q1's strengthened ask)

**New palette tokens** (15th and 16th `Palette` fields; theme.slint
gets the matching `in-out` properties; the dark literals are the boot
defaults and stay mirror-equal to `Palette::DARK`):

| Token | DARK | LIGHT | Role |
|---|---|---|---|
| `surface-sunken` | `#101218` | `#dfe3e8` | the segmented container's interior track (what unselected segments show) |
| `selection-fill` | `#262a35` (≡ today's `surface-raised` value — zero dark-side fill change) | `#ffffff` (the white island) | the selected segment's fill |

**New derived geometry token**: `Theme.radius-inner` =
`Theme.radius-small − Theme.focus-ring-width` (= 2px × scale at 1.0) —
the inner-radius recipe option A needs so the selection fill meets the
ring's inner curve exactly (kills the corner-sliver artifact).

**The pair, proven** (WCAG 2.x relative-luminance contrast, computed
with the same formula as `presentation.rs::contrast_ratio`):

| Palette | Pair | Ratio | Today |
|---|---|---|---|
| DARK | `#262a35` (selection-fill) vs `#101218` (surface-sunken) | **1.31 : 1** | 1.14 : 1 |
| LIGHT | `#ffffff` (selection-fill) vs `#dfe3e8` (surface-sunken) | **1.29 : 1** | 1.07 : 1 |

**Why not 3:1** — the operator's "prove the ratio" includes the
negative result: a fill 3:1 above the dark track needs relative
luminance ≥ 0.118 (≈ mid-grey `#9aa0ab`), on which the selected label's
`text-primary` collapses to **2.18:1**, far below the 4.5:1 Body floor
the token tests enforce; likewise a light fill 3:1 below the white
island needs L ≤ 0.232 (≈ `#8a8f96`), collapsing `text-primary`
`#333333` to **3.88:1**. The fill pair therefore cannot carry WCAG
1.4.11 alone; the state's non-text compliance rides the composite cue:
the 1.3:1 fill step + the selected label's text-primary /
unselected text-secondary tone flip (each ≥ 4.5:1 on its own fill:
11.92:1 and 8.18:1 dark, 12.63:1 and 4.69:1 light) + the container's
2px `Theme.border` ring (4.89:1 dark / 3.75:1 light vs the track). The
1.29–1.31 pair is the strongest reachable while every token-test floor
holds; the operator confirms it visually on the sheet's RULLED
DIRECTION section.

**Every floor the new tokens add to the pair table passes** (computed;
the implementation re-proves them by running the extended
`token_tests.rs`):

| Pair (× both palettes) | DARK | LIGHT | Floor |
|---|---|---|---|
| `text-primary` on `surface-sunken` | 15.56 | 9.80 | Body 4.5 |
| `text-secondary` on `surface-sunken` | 8.18 | 4.69 | Body 4.5 |
| `success` on `surface-sunken` | 10.67 | 4.80 | Body 4.5 |
| `warning` on `surface-sunken` | 11.01 | 4.70 | Body 4.5 |
| `danger` on `surface-sunken` | 7.36 | 5.18 | Body 4.5 |
| `overdue` on `surface-sunken` | 9.21 | 5.58 | Body 4.5 |
| `border` on `surface-sunken` | 4.89 | 3.75 | NonText 3.0 |
| `focus-ring` on `surface-sunken` | 7.43 | 4.61 | NonText 3.0 |
| `text-primary` on `selection-fill` | 11.92 | 12.63 | Body 4.5 |
| `focus-ring` on `selection-fill` (Q2 blue-inside-selection) | 5.69 | 5.95 | NonText 3.0 |

`surface-sunken` joins `EVERY_SURFACE` (so every ladder leg above is
mechanically enforced); `selection-fill` joins as a fill surface for
`text-primary` + `Semantic.focus-ring`. The chip-fill composite over
the sunken track (if `CHIP_SURFACES` grows) passes the Body floor for
every tone in both palettes (checked by computation; re-proven by the
extended test). Disabled segment labels (`Theme.border`) on the track:
4.89 / 3.75 — disabled text has no WCAG floor (and today's value is
unchanged).

### D-2 — Chip grammar weight (Q3)

As mocked and approved: **1px `Theme.border`** rest outline,
`surface-hover` fill on hover, **2px `Semantic.success`** checked
border, **`Semantic.success`-colourized check glyph when checked
(Q3-check, decided 2026-12-04)**, `Semantic.focus-ring` ring inside
when focused. The glyph tone flip replaces #1465's `Tone.info` →
`text-primary` checked rendering; #1465 gets a comment when the stage
lands.

### D-3 — Unselected-segment hover

Keep the `surface-hover` fill binding (today's; CheckBox/chips share
it) **and add the label lift** text-secondary → text-primary on hover
(the IconButton neutral-hover precedent, `icon-button.slint:124-131`).
Over the new sunken track the fill step is 1.53:1 dark / 1.02:1 light —
the **label lift carries the light-palette hover cue** (6.05 → 9.80 on
the light track). Recorded trade-off: the light fill-step is retired
by the track; review may revisit (the alternative — a `tone-fill`
wash — is sketched in the UX plan's origin discussion and rejected
here for token sprawl).

### D-4 — Cursor border on `MenuRow` (Q4's kept mapping)

`MenuRow.highlighted` gains a 2px `Semantic.focus-ring` border over
today's `surface-hover` background (`menu-row.slint:91`). Because
`MenuRow` is the one row anatomy for the menu family (its header
comment, `menu-row.slint:1-16`), the cursor language absorbs **once**
for the dropdown flyout, the four quick-list flyouts, AND the
action-menu rows (the standing no-ad-hoc-surfaces direction). The
already-conformant cursor sites (rule-list, notification-surface,
date-picker cells, board selected-stack) are untouched (UX plan R-5).

### D-5 — Date-picker internals unchanged

Only the panel's border re-points (`date-picker.slint:101-103`); the
cell cursor's `cursor ? Semantic.success : Semantic.focus-ring`
(`:217`) already speaks the ruled language.

### D-6 — Board colour strip selected-swatch ring

The strip panel border → grey (`app-window.slint:1714-1716`); the
selected swatch's ring (`:1733-1735`) re-languages **off focus-blue**
to `Theme.text-primary` (a crisp selection ink on every swatch hue in
both palettes; `Semantic.success` was rejected — green is itself a
swatch colour). `board-color-picked` dispatch is untouched.

### D-7 — Token-test law extensions (`token_tests.rs`)

- `extractor_finds_every_declared_theme_token`: expected list += the
  two new colour tokens (count assert `23` → `25`).
- `light_lookup` (+ `Palette`): arms for `surface-sunken`,
  `selection-fill`.
- `the_slint_defaults_mirror_the_dark_palette`: rows += the two new
  fields.
- `PAIR_LADDERS`: `surface-sunken` joins `EVERY_SURFACE` (grows 4 → 5
  entries); new rows `text-primary × [selection-fill]` (Body) and
  `Semantic.focus-ring × [selection-fill]` (NonText, alongside the
  existing BASE_SURFACES legs); `pairs()`' count assert `37` → the
  recomputed total (UNVERIFIED exact count until the expansion is run;
  by hand: text-primary 5+1, text-secondary 5, success/warning/danger/
  overdue 5 each, offline 2, Theme.focus-ring 2, Semantic.focus-ring
  3 (2 base + selection-fill), border 5, sync-active 2,
  text-primary×selection-fill 1 = **47**).

  > **Erratum (recorded at stage-3 review, 2026-12-04):** the
  > itemization above sums to **46**, not the stated 47 — the
  > `Semantic.focus-ring 3 (2 base + selection-fill)` line is the
  > omission. D-1's floor table explicitly carries
  > `focus-ring` × `surface-sunken` (7.43 dark / 4.61 light, NonText)
  > among "every floor the new tokens add to the pair table", and
  > D-1's "`surface-sunken` joins `EVERY_SURFACE` (so every ladder leg
  > above is mechanically enforced)" makes that row a *requirement* —
  > mechanically satisfiable only by a `Semantic.focus-ring` ladder of
  > base + sunken + selection-fill (4 legs; the ring the widgets bind
  > paints adjacent to the sunken track in the approved design). With
  > the 4-leg ladder the itemization sums to exactly 47, matching the
  > stated total and the shipped `pairs()` assert. The implementation
  > (stage 2) took this reading; this note records it as the plan's
  > intended set, so the D-7 parenthetical reads
  > `Semantic.focus-ring 4 (2 base + surface-sunken + selection-fill)`.
- `CHIP_SURFACES` += `surface-sunken` (24 → 32 composite pairs) — the
  chips can now sit on the track inside editors.
- `the_light_palette_covers_every_declared_token` and
  `every_declared_token_appears_in_a_pair_or_an_exemption` then pass
  with the new fields/rows in place (they are the enforcement).

---

## 1. Stage 1 — Tokens + ring recipe (branch `feat/ui-m2c-tokens-sunken-selection`)

**Zero golden impact** (no rendering site consumes the tokens yet).
Independently mergeable; everything else depends on it.

### 1.1 TDD — extend the token tests FIRST (RED)

In `crates/taskboard-ui-slint/src/token_tests.rs`, per D-7: extend the
expected-token list, `light_lookup`, the mirror rows, `PAIR_LADDERS`/
`EVERY_SURFACE`/`CHIP_SURFACES`, and the count asserts. Run
`scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint token` —
the completeness tests fail RED (tokens undeclared).

### 1.2 Implement the tokens

- `crates/taskboard-ui-slint/ui/theme.slint`: after `surface-hover`
  (line 56) add `in-out property <color> surface-sunken: #101218;` and
  after it `in-out property <color> selection-fill: #262a35;` (dark
  boot defaults, mirror-law); in the radii block after `radius-small`
  (line 134) add `out property <length> radius-inner: Theme.radius-small - Theme.focus-ring-width;`
  with the recipe comment. Palette-law comment updates (the ladder
  comment at `:41-48` notes the sunken step and the per-palette
  selection anchor: dark ≡ raised's value, light ≡ background's value —
  the "selected pops out of the sunken track" metaphor; palette data
  carries the asymmetry, widgets bind one token).
- `crates/taskboard-ui-slint/src/palette.rs`: `Palette` gains
  `surface_sunken` + `selection_fill` (`:50-70`); `DARK` `:75-90`
  (`0x101218`, `0x262a35`), `LIGHT` `:100-115` (`0xdfe3e8`,
  `0xffffff`); `apply()` `:215-241` gains the two pushes. Doc comments
  state the roles and the D-1 numbers.
- Green: the extended token tests pass; the pair ratio is asserted in
  a new focused test pinning D-1's numbers (1.31 / 1.29, exact to
  2dp) so a future palette tune cannot silently shrink the pair —
  placed in `token_tests.rs` (pure Rust, no slint dependency).

### 1.3 Acceptance

Extended `token_tests` green; `cargo clippy --workspace --all-targets
-- -D warnings` green; `cargo fmt --check` green. Zero goldens move
(probe mount unchanged). Commit: `feat(ui): mint surface-sunken,
selection-fill, radius-inner tokens with contrast-pair pins (#1708)`.

---

## 2. Stage 2 — SegmentedControl re-chrome (branch `feat/ui-m2c-segmented-ring`)

Depends on stage 1. **Golden re-baseline stage** (its own commit).
Consumers need no edits — the widget absorbs everything (the standing
direction).

### 2.1 TDD — probe tests FIRST (RED)

- `crates/taskboard-ui-slint/tests/widget_framework_probe.slint`
  (the segmented proof mount at `:314-330`, seams `:170-179`): add
  out-properties for `seg-border-color`, `seg-track-color`,
  `seg-selected-fill`, `seg-unselected-label-color`,
  `seg-selected-label-color`, `seg-focus-active`,
  `seg-focus-border-color` (mirror `probe-seg`'s internals; the probe
  is the typed oracle — never pixels). In
  `tests/probes/widget_framework_probe_tests.rs` add:
  - `us90_s1_segmented_rest_rings_track_and_selection_fills` —
    container border 2px `Theme.border` + `radius-small`; track =
    `Theme.surface-sunken`; selected fill = `Theme.selection-fill`;
    label tones; **the selected segment's fill rect is inset by the
    border** (assert the realized row origin = widget origin +
    `Theme.focus-ring-width` — RED today: the row spans the whole box,
    `segmented-control.slint:60`).
  - `us90_s3_unselected_hover_washes_and_lifts_label` — hover fill +
    label text-primary lift.
  - `us91_s1_focus_ring_sits_inside_with_grey_ring_visible` — with
    `probe-seg` focused: focus border colour `Semantic.focus-ring`,
    width `Theme.focus-ring-width`, painted on the inset segment (so
    it sits inside the grey ring), and the container border stays
    `Theme.border` (RED today: `:69-70` paints blue over the shared
    edge).
- Run RED via `scripts/memory-gate.sh cargo nextest run -p
  taskboard-ui-slint --test probe_composition`.

### 2.2 Implement `crates/taskboard-ui-slint/ui/widgets/segmented-control.slint`

- Container (`:49-53`): unchanged ring (`Theme.border`, 2px,
  `radius-small`) except `background: Theme.surface-sunken` (the track).
- Segment row (`:60`): inset past the border — wrap `options-layout`
  so the row box = widget box − 2×`Theme.focus-ring-width` (an inset
  Rectangle wrapper or per-edge padding; the exact Slint spelling is
  stage-2's, UNVERIFIED which of the two compiles cleaner — both are
  token-pure).
- Segment fills (`:61-71`): `border-radius: Theme.radius-inner`
  (`:68`); selected background → `Theme.selection-fill` (`:65`); hover
  arm (`:66`) keeps `Theme.surface-hover` **and the label lifts** —
  `:78-79`'s text-color ternary gains the hover arm
  (unselected-hovered → `Theme.text-primary`).
- Focus (`:69-70`): keep width 2px / colour `Semantic.focus-ring` —
  now painted on the inset segment, it sits **inside** the grey ring
  (Q2) with no geometry change to the `RadioStop` (`:91-102`).
- Update the module comment (`:1-18`) with the ruled chrome language
  and the D-1 pair.

### 2.3 Journeys

New `crates/taskboard-ui-slint/tests/journeys/m2c_option_switcher_chrome_journeys.rs`
(register in `tests/journey_suites.rs`): `us90_s2_pointer_pick_still_dispatches_existing_command`
(toolbar switcher click → the exact pre-round view-switch dispatch),
`us90_s4_disabled_segment_renders_dimmed_and_swallows_pick`,
`us91_s2_return_space_picks_focused_segment`,
`us91_s3_disabled_focused_segment_swallows_activation`,
`us92_s1_half_scale_geometry_folds_and_golden_holds` (mount at scale
0.5 via the golden harness's settings path; assert the probe seams +
the kiosk goldens hold),
`us92_s2_triple_scale_geometry_folds_and_golden_holds`,
`us92_s3_light_palette_pair_and_live_switch` (switch palette via the
settings picker's existing request; assert the light values through
the probe seams).

### 2.4 Golden re-baseline (cause per golden)

All **72** scenes that render a `SegmentedControl` (the toolbar view
switcher `toolbar.slint:64` mounts in every main-window scene;
overlays dim it but the pixels change). The committed corpus's 6
exemptions: `icon-probe-1.0-392`, `icon-probe-0.5-392`,
`icon-probe-3.0-392`, `alarm-window-1.0-351`, `alarm-window-1.0-600`,
`alarm-window-1.0-1500` (separate windows, no toolbar). The full
re-bless list (from `tests/goldens/manifest.toml` @ `d4ef403c`), with
cause:

- Toolbar-switcher cause (every scene below renders the toolbar or an
  overlay above it): `board-0.5-600`, `board-0.5-1000`,
  `board-0.5-1500`, `board-3.0-600`, `board-3.0-1000`,
  `board-3.0-1500`, `board-1.5-1000`, `board-2.0-1000`,
  `board-overflow-1.0-1000`, `board-empty-1.0-1000`,
  `board-drag-indicator-1.0-1000`, `board-light-0.5-600`,
  `board-light-1.0-1000`, `today-0.5-600`, `today-0.5-1000`,
  `today-0.5-1500`, `today-3.0-600`, `today-3.0-1000`,
  `today-3.0-1500`, `today-1.5-1000`, `today-2.0-1000`,
  `today-empty-1.0-1000`, `today-habits-1.0-1000`,
  `today-two-column-1.0-1600`, `today-light-1.0-1000`,
  `today-two-column-light-1.0-1600`, `review-empty-1.0-1000`,
  `review-ledger-1.0-1000`, `review-walk-1.0-1000`,
  `review-walk-1.0-600`, `review-walk-1.0-1500`,
  `review-empty-light-1.0-1000`, `task-view-focus-cell-1.0-900`,
  `task-view-0.5-900`, `task-view-0.5-500`, `task-view-1.5-900`,
  `task-view-1.5-500`, `task-view-3.0-900`, `task-view-3.0-500`,
  `task-view-overdue-banner-1.0-1000`, `task-view-light-1.0-1000`,
  `settings-1.0-600`, `settings-1.0-1000`, `settings-1.0-1500`,
  `settings-light-1.0-1000` (**plus** the settings scenes' own
  picker mounts — palette/keymap/etc. segmented controls re-render),
  `plan-next-day-1.0-1000/600/1500`, `capture-overlay-1.0-1000/600/1500`,
  `search-palette-1.0-1000/600/1500`, `search-palette-empty-1.0-1000`,
  `action-menu-1.0-1000/600/1500`, `focus-overlay-1.0-1000`,
  `focus-overlay-light-1.0-1000`, `notification-3.0-1000`,
  `labels-overlay-1.0-1000`, `labels-form-open-1.0-1000`,
  `due-editor-datepicker-1.0-1000`, `track-entries-1.0-1000`,
  `confirm-strip-success-1.0-1000`, `confirm-strip-danger-1.0-1000`,
  `recur-editor-modal-1.0-1000`, `recur-editor-detach-armed-1.0-1000`
  (the recur editor renders its own segmented pattern pickers —
  `recur-editor.slint:133,184,212,222` — over the toolbar).
- **Verify at implementation (may be exempt if the kiosk frame hides
  the toolbar)**: `kiosk-board-0.5-1000`, `kiosk-today-0.5-1000`,
  `today-habits-kiosk-0.5-1000`.

Procedure: run `golden_visuals` without regen first; the toolbar
switcher pixels MUST differ (the whole point); regenerate ONLY these
scenes with `TASKBOARD_REGEN_GOLDENS=1`, visually inspect via `Read`
(ring continuous, island inset, no blue leaks), confirm deterministic
across a second run. Precedent: the 6190a84c chip-costume re-bless
(22 goldens); per-fbcbc15a budgets (8/255). Commit: `test(ui):
re-baseline the toolbar-bearing goldens for the ruled segmented chrome
(#1708)` — a standalone commit after the widget commit.

### 2.5 Acceptance

Probe + journey tests green; structural suite green (§5); goldens
re-baselined with inspection; `scripts/ux-coverage.sh <ux-plan>
--gate` — the US-90/91/92 rows FOUND. Two commits (widget+tests;
goldens).

---

## 3. Stage 3 — ToggleStrip chips (branch `feat/ui-m2c-toggle-chips`)

Depends on stage 1 only (can run parallel to stage 2/4; order among
2/3/4 is free — 3 has zero golden overlap with them). **Zero golden
impact** (no committed golden shows any ToggleStrip posture — the
#1809 gap this stage deliberately does not close; it adds probes).

### 3.1 TDD — probe tests FIRST (RED)

`crates/taskboard-ui-slint/tests/widget_framework_probe.slint` (the
ToggleStrip proof mount `:297-312`, seams `:158-168`) + the strip's
mount in `tests/small_widget_probe.slint:422-429`: add out-properties
for per-slot `chip-border-width`, `chip-border-color`, `chip-checked`,
`chip-focus-color`. In `tests/probes/widget_framework_probe_tests.rs`
add:

- `us93_s1_unchecked_chip_carries_rest_outline` — unchecked slot:
  1px `Theme.border`, radius-small, empty square (RED: today no
  outline exists at all, `toggle-strip.slint:23` has no container).
- `us93_s3_chip_focus_ring_inside_outline` — focused slot: blue ring
  inside the chip outline (RED: IconButton's ring paints at its own
  edge with no outline outside).
- `us93_s4_mode_icons_render_in_both_states` — the icons posture
  renders both states inside the chip chrome (partial RED: geometry
  invariant holds today, the chip does not).
(`us93_s2`'s paint half is asserted with the journey test below; its
dispatch half is pre-round behaviour pinned by
`m2c_option_switcher_chrome_journeys.rs::us93_s2_chip_toggle_paints_success_and_dispatches`
— the recur weekly-arm toggle → the exact pre-round mask-update
dispatch.)

### 3.2 Implement `crates/taskboard-ui-slint/ui/widgets/toggle-strip.slint`

- Wrap each slot's `IconButton` (`:83-106`) in a chip `Rectangle`
  (same 32px `space-6` footprint — Slint borders paint inside the box,
  so **slot geometry stays invariant**; the `strip-x/y/w/h` seams and
  the #1465 empty-square law hold): `border-width: hairline` rest /
  `focus-ring-width` checked; `border-color: Theme.border` rest /
  `Semantic.success` checked; `radius-small`; hover fill
  `Theme.surface-hover` (the CheckBox grammar's hover arm,
  `check-box.slint:73-80`) inside the chip.
- Checked glyph colour (`:88`): `tone: root.checked-mask[i] ?
  Tone.success : Tone.neutral` — the **decided Q3-check**: the glyph
  colourizes `Semantic.success` when checked (replacing `Tone.info`).
  This is the one-line decision surface; #1465 gets a cross-reference
  comment (`:63-74` gate unchanged).
- The `labelled`/`descriptions`/`focus-nonce`/`focused-slot` machinery
  (`:36-53`, `:92-105`) is untouched; the module comment gains the
  chip grammar.

### 3.3 Acceptance

Probe + journey green; zero goldens (assert with a `golden_visuals`
run: no ToggleStrip scene exists); structural suite green. Commit:
`feat(ui): ToggleStrip slots become outlined chips with the CheckBox
grammar's success state (#1708, Q3/Q3-check ruled)`.

> **Amendment (operator render review, 2026-12-14):** the chips need
> short visible labels in front (Mon..Sun) so the recur weekday
> strip reads slot-by-slot; the dispatcher ruled the label BESIDE the
> chip (the existing labelled grammar's pattern — no label-above
> layout). Realized as the `short-labels` input (a11y names stay
> long; the labels derive chrono-side via
> `presentation::weekday_short_names` and ride `RecurEditorModel`);
> the catalogue atlas cells were re-baselined by the stage (outside
> this plan's zero-golden prediction — the corpus instantiates every
> exported widget).

---

## 4. Stage 4 — Dropdown + sibling panels (branch `feat/ui-m2c-dropdown-sibling-chrome`)

Depends on stage 1 (and logically after stage 2's golden re-baseline
so its re-bless diffs isolate its own causes; parallel dispatch is
possible but the golden commit must follow stage 2's landing).
**Golden re-baseline stage.**

### 4.1 TDD — probe tests FIRST (RED)

`crates/taskboard-ui-slint/tests/small_widget_probe.slint` (a Dropdown
mount exists? — if not, mount one; UNVERIFIED whether the probe
already mounts `Dropdown`, grep at stage time; the widget's
`DropdownFacts` global makes a probe mount straightforward) +
`tests/small_widget_probe_tests.rs`:

- `us94_s1_closed_field_grey_ring_at_rest` — field border 2px
  `Theme.border` while closed and unfocused (RED: `dropdown.slint:551`
  gates the border on focus).
- `us94_s2_closed_field_focus_swaps_grey_to_blue` — focused + closed:
  `Semantic.focus-ring`, same width/geometry.

### 4.2 Implement

- `crates/taskboard-ui-slint/ui/widgets/dropdown.slint` `:551-553`:
  `border-width: Theme.focus-ring-width;` (unconditional — rest ring);
  `border-color: (field-scope.has-focus && !root.open) ? Semantic.focus-ring : Theme.border;`
  (focus swaps grey → blue; the ring stays grey while open — Q4/Q5).
  Radius `:371` unchanged. Module comment updated.
- `crates/taskboard-ui-slint/ui/widgets/menu-shell.slint` `:31-32`:
  `border-color: Theme.border;` (grey ring; width/shadow/radius
  unchanged). `DropdownFlyout` + `QuickListFlyout` inherit (Q4 + the
  quick-list half of Q6).
- `crates/taskboard-ui-slint/ui/widgets/menu-row.slint` `:91` region:
  add `border-width: root.highlighted ? Theme.focus-ring-width : 0;`
  `border-color: Semantic.focus-ring;` (the cursor row's blue focus
  border over the hover fill — Q4's kept mapping; absorbed once per
  D-4 for the action-menu rows too).
- `crates/taskboard-ui-slint/ui/compositions/date-picker.slint`
  `:101-103`: `border-color: Theme.border;` (D-5; cells untouched).
- `crates/taskboard-ui-slint/ui/app-window.slint` `:1714-1716`:
  strip panel `border-color: Theme.border;`; `:1733-1735`: selected
  swatch `border-color: Theme.text-primary;` (D-6).

### 4.3 Journeys

In `m2c_option_switcher_chrome_journeys.rs`:
`us94_s3_open_state_grey_field_ring_and_grey_panel` (open a dropdown —
e.g. the capture target — through the existing driver; assert via
probe seams the field border is grey and the panel's is grey, and
blue appears only on the cursor row),
`us94_s4_cursor_row_carries_blue_focus_border`,
`us94_s5_pick_selects_closes_and_dispatches` (the exact pre-round
command, select-close, field refocus),
`us94_s6_escape_closes_without_dispatch`,
`us95_s1_quick_list_flyout_grey_ring_blue_cursor` (open a time-field
quick-list; the panel FocusScope ladder unchanged),
`us95_s2_date_picker_panel_grey_ring` (open the due editor's
date-picker),
`us95_s3_board_colour_strip_grey_ring_and_selected_swatch` (open the
strip; pick a swatch → the exact pre-round colour request).

### 4.4 Golden re-baseline (cause per golden)

**Firm (16)** — dropdown-field rest-ring cause:
- Settings family (4): `settings-1.0-600`, `settings-1.0-1000`,
  `settings-1.0-1500`, `settings-light-1.0-1000` — the
  `SettingsPicker` mounts (`settings-view.slint:537`) gain the rest
  ring.
- Task-view family (9): `task-view-focus-cell-1.0-900`,
  `task-view-0.5-900`, `task-view-0.5-500`, `task-view-1.5-900`,
  `task-view-1.5-500`, `task-view-3.0-900`, `task-view-3.0-500`,
  `task-view-overdue-banner-1.0-1000`, `task-view-light-1.0-1000` —
  the importance/urgency dropdowns (`task-view.slint:1359,1391`).
- Capture family (3): `capture-overlay-1.0-1000`,
  `capture-overlay-1.0-600`, `capture-overlay-1.0-1500` — the capture
  target dropdown (`capture-overlay.slint:59`).

**Panel-chrome cause (1, firm)**: `due-editor-datepicker-1.0-1000` —
the date-picker panel's ring goes grey (D-5); the grid is open in this
golden.

**Verify at implementation (5)**: `board-0.5-600`,
`board-light-0.5-600` (the board bar's dropdown-mode switcher may
render at these narrow bars — `board-bar.slint:179`); the
`action-menu-1.0-1000/600/1500` trio (the menu is open with a
cursor/highlighted row — if visible, the MenuRow cursor border
moves them; if the captured state has no highlighted row, zero
delta). No flyout-open goldens exist (the flyout grey ring alone
moves zero goldens — verified in the mockup report §4).

Procedure identical to §2.4 (inspect: grey rings, blue only under
real focus/cursor). Commit: `test(ui): re-baseline the dropdown-field
and panel goldens for the ruled ring language (#1708)`.

### 4.5 Acceptance

Probe + journey green; structural suite green (§5); goldens
re-baselined; ux-coverage gate rows for US-94/95 FOUND. Two commits
(widget+tests; goldens).

---

## 5. Structural inventory impact audit

| Inventory | Expected delta |
|---|---|
| `tests/inventory/widget_policy_inventory.rs` | **0 changes expected** — no `TouchArea {`, `FocusScope {`, `key-pressed`, or `visible:` counts move (the chip wrapper is a plain `Rectangle`; the segment inset is a layout/geometry change). UNVERIFIED until the suite runs; if the segmented inset wrapper changes a counted pattern, update the count + doc comment in the same commit. |
| `tests/inventory/view_mount_inventory.rs` | **0 changes** — no callback set changes on any view/component. |
| `tests/inventory/seam_inventory.rs` | **0 changes** — no new adapter seams (the UX plan's rows are display-only; the gate's INVENTORY-MISS count is 0 at plan time). |
| `tests/inventory/modal_dismiss_reachability.rs` | **0 changes** — escape/dismissal grammar untouched (US-94/S6 re-verifies). |
| `tests/inventory/severing_census.rs`, `ui_purity_inventory.rs`, `source_scan.rs` | **0 changes** — no new exported view components, no Rust IO/locks, no hover-only TouchArea. UNVERIFIED until run. |

---

## 6. `scripts/mutation-accepted.txt` impact

Verified against `origin/main` @ `d4ef403c`:
- `crates/taskboard-ui-slint/src/palette.rs` and
  `crates/taskboard-ui-slint/src/token_tests.rs` carry **zero**
  accepted entries today (the accepted UI entries are
  `presentation.rs` × 74 + `view_state.rs` × 1).
- Stage 1 edits `palette.rs` (+2 fields, +2 pushes, doc comments) and
  `token_tests.rs` (test-only) — **0 line shifts of any accepted
  entry** (no accepted line moves; the files had none). New mutants on
  the new lines are fresh discoveries for the next sweep, not shifts;
  the D-1 pin test kills the data mutants that matter (field-value
  swaps break the mirror/pair/ratio tests).
- Stages 2–4 touch only `.slint` files + tests — **0 impact**.
- Contingency: any unexpected Rust production edit re-verifies with
  `scripts/mutants-gate.sh -p taskboard-ui-slint --file <file> --list`
  and updates `scripts/mutation-accepted.txt` in the SAME commit (the
  #1718 law).

---

## 7. Documentation & census updates

In each stage's final commit:
1. `docs/widget_interactions.org`: the segmented control's ruled
   chrome (continuous ring, inset fills, `radius-inner`, selection
   fill, hover label lift, focus-inside), the ToggleStrip chip
   grammar (incl. the decided Q3-check green glyph, superseding the
   #1465 white-glyph note), the dropdown's one-ring-language state
   table (rest grey / focus blue / open grey / cursor blue), and the
   sibling panels' re-chrome.
2. `docs/ux-surface-census.org`: annotate the option-switcher family
   slice with the ruled language (grey = chrome, blue = focus/cursor,
   success = on/valid) and the M2c rulings with their date.
3. The HTML sheet's RULLED DIRECTION section (already committed with
   this plan round) stays as the visual reference; link it from the
   census note.

---

## 8. Dispatch chunks & ordering (three-stage protocol)

| Stage | Branch | Covers (UX plan IDs) | Goldens | Depends on | Start gate |
|---|---|---|---|---|---|
| 1 tokens | `feat/ui-m2c-tokens-sunken-selection` | W-8/W-9/W-10, US-92 | 0 | — | **startable now** |
| 2 segmented | `feat/ui-m2c-segmented-ring` | W-1–W-7, US-90/91/92 | 72 (−3 verify) | stage 1 | **startable now** (no ruling pending) |
| 3 chips | `feat/ui-m2c-toggle-chips` | W-11–W-14, US-93 | 0 | stage 1 | **startable now** — the Q3-check ruling DECIDED 2026-12-04 removed the last gate; had it stayed open, only the one-line glyph tone (`toggle-strip.slint:88`) would have waited, confined to this stage |
| 4 dropdown+siblings | `feat/ui-m2c-dropdown-sibling-chrome` | W-15–W-23, US-94/95 | 16 firm + 6 verify | stage 1; golden commit after stage 2's lands | **startable now** |

- Default order 1 → 2 → 3 → 4; 3 is independent of 2/4 (disjoint
  files, zero golden overlap) and may run parallel; 4's widget work
  may run parallel to 2 but its golden re-baseline lands after 2's
  (shared settings/task-view/capture scenes re-bless once per cause).
- Every stage: the three-stage agent protocol per
  `docs/agent_dispatch.org` — the coverage trio never runs inside a
  subagent (pre-commit hooks + flock-wrapped `cargo nextest` are the
  subagent gate; the dispatcher owns the full suite, CI watch,
  teardown); the dispatcher verifies each stage's landed state in the
  worktree before dispatching the next; stage prompts restate the
  long-command discipline verbatim.
- UX gate: each stage's stage-2 runs `scripts/ux-coverage.sh
  .artifacts/plans/2026-12-04-m2c-option-switcher-chrome-ux-plan.md
  --gate` and must clear its claimed rows (FOUND); MISSING on an
  unclaimed row is not this stage's debt. Current plan-time state:
  `checks: 87, FOUND: 28, MISSING: 59, AMBIGUOUS: 0,
  INVENTORY-MISS: 0, UNNOMINATED: 0` — the 59 MISSING are the
  not-yet-written nominated tests, expected to drain to 0 across the
  four stages.

## 9. UNVERIFIED register (facts this plan could not check without building)

1. The exact expanded pair count after D-7's ladder growth (hand count
   47; the assert update is mechanical once the expansion runs).
2. Whether the segmented inset is spelled as a wrapper Rectangle or
   per-edge padding (both token-pure; compile-cleanliness decides).
3. Whether `small_widget_probe.slint` already mounts a `Dropdown`
   (stage 4 greps; mounting one is routine if not).
4. Whether the kiosk golden rows render the toolbar (§2.4's verify
   row) and whether the narrow board bar renders `bar-dd` (§4.4).
5. Whether the action-menu goldens capture a highlighted row (§4.4).
6. `widget_policy_inventory` counts under the chip wrapper / segment
   inset (§5 — expected zero; suite confirms).
7. Probe out-property spellings compile as sketched (the probe seams
   follow the existing `probe-seg`/`probe-strip` pattern; the exact
   property wiring is stage-local).
