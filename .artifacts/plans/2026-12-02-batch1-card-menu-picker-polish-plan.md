# [Plan] Implementation Plan — Batch 1 Card, Menu & Picker Polish

- **Date**: 2026-12-02
- **Kind**: Stage 2 implementation plan
- **Origin**: `.artifacts/plans/2026-12-02-batch1-card-menu-picker-polish-ux-plan.md`
  (Operator-accepted Design Batch 1 rulings 1a, 2a, 3a, 5a, 6a, 7a)
- **Branch**: `feat/ui-batch1-card-menu-picker-polish`
- **PR closure line**: `Closes #1689, #1690, #1692, #971, #1445` and `Refs #1503`
  (do **not** include `Closes #1503` — dispatcher will move `#1503` to
  `blocked-upstream` on Slint 1.18.1's 1-D `AccessibleRole` limitation after merge).

---

## 1. Exact File Touch List

### Item 1 — #1689 (1a): ActionMenu & UndoBranchPicker space-filling hit coverage
- `crates/taskboard-ui-slint/ui/compositions/action-menu.slint`
  - `ActionMenu`: remove outer padding and inter-row spacing from `content := VerticalLayout` (`padding: 0; spacing: 0;`) so rows are full-bleed horizontally and meet seamlessly vertically (absorbing inter-row spacing and outer vertical padding). Keep `MenuRow`'s internal `padding-left: Theme.space-2; padding-right: Theme.space-2;` so glyph/label alignment is unchanged; give rows vertical padding/min-height so total row pitch stays comfortable and consistent.
  - `UndoBranchPicker`: same full-bleed `VerticalLayout` (`padding: 0; spacing: 0;`) with section headers (`"Undo steps"`, `"Branches"`) keeping horizontal inset padding as the only non-interactive bands.
- `crates/taskboard-ui-slint/ui/widgets/menu-row.slint`
  - Keep `row-touch := TouchArea` enabled (`enabled: true`) so disabled rows allow hover (`has-hover` engages for tooltip/feedback), and guard `clicked => { if (root.enabled) { root.invoked(); } }` (and right-click `context` if appropriate) so clicking a disabled row is a no-op.
- `crates/taskboard-ui-slint/tests/menu_shell_probe.slint` & `crates/taskboard-ui-slint/tests/probes/menu_shell_probe_tests.rs`
  - Add `us1_s1_action_menu_full_bleed_hit_coverage` and `us1_s2_disabled_menu_row_hover_without_invoke`.

### Item 2 — #1690 (2a): TaskCard & habit trailing-slot polish sweep
- `crates/taskboard-ui-slint/ui/widgets/task-card.slint`
  - Add `padding-left: Theme.space-2;` on the root `HorizontalLayout` so `done-box` clears both member (`focus-ring-width`) and anchor (`focus-ring-width * 2`) selection rings.
  - Vertically centre `track-control` (`y: (parent.height - self.height) / 2;`).
  - Switch `title-text` role from `root.model.done ? Typography.caption : Typography.body` to `root.model.done ? Typography.caption : Typography.body-emphasized`.
- `crates/taskboard-ui-slint/ui/compositions/habits.slint`
  - Vertically centre `slot := HorizontalLayout` (`y: (parent.height - self.height) / 2;`).
- `crates/taskboard-ui-slint/tests/task_card_hover_probe.slint` & `crates/taskboard-ui-slint/tests/probes/task_card_hover_probe_tests.rs`
  - Add selected/anchor + done fixtures and `us2_s1_task_card_polish_geometry_and_typography`.

### Item 3 — #1692 (3a): Dropdown none-indicator fix + urgency/importance dot indicator
- `crates/taskboard-ui-slint/ui/assets/icons/dot.svg` (new vendored monochrome Lucide circle/dot SVG, `stroke="currentColor"` / `fill="currentColor"` matching existing icons).
- `crates/taskboard-ui-slint/ui/widgets/icon.slint`
  - Add `dot` to `IconKind` and map `kind == IconKind.dot ? @image-url("../assets/icons/dot.svg")` in `Icon.source`.
- `crates/taskboard-ui-slint/ui/widgets/dropdown.slint`
  - Add `dot` to `DropdownIndicator`.
  - Fix `DropdownFacts.indicator-kind(indicator)`:
    ```slint
    return indicator == DropdownIndicator.none ? IconKind.none
        : indicator == DropdownIndicator.link ? IconKind.link
        : indicator == DropdownIndicator.link-off ? IconKind.link-off
        : indicator == DropdownIndicator.dot ? IconKind.dot
        : IconKind.warn;
    ```
    (Keeps terminal else `IconKind.warn` per the loud-fallback law.)
- `crates/taskboard-ui-slint/src/models.rs`
  - Update `dropdown_vocabulary_rows`: `unset` stays `DropdownIndicator::None` + `DropdownTone::Neutral`; the 5 levels (`VeryLow..VeryHigh`) use `DropdownIndicator::Dot` with `DropdownTone` mirroring `level_tone` (`VeryLow`/`Low` -> `Neutral`, `Normal` -> `Accent`, `High` -> `Warning`, `VeryHigh` -> `Danger` — verify exact `level_tone` arms at `src/models.rs:3653`).
  - Add unit test covering `dropdown_vocabulary_rows` indicators and tones.
- `crates/taskboard-ui-slint/tests/probes/dropdown_probe_tests.rs`
  - Update line 301 (`the_indicator_and_tone_mappings_are_totals`: `assert_eq!(window.get_mapped_none(), IconKind::None)`).
  - Add `us3_s1_dropdown_none_and_dot_indicator_mapping` (exposing `mapped-dot` on the probe if needed).

### Item 4 — #971 (5a): Multi-selection quick bar Complete & Delete buttons
- `crates/taskboard-ui-slint/ui/compositions/action-menu.slint`
  - Import `Tone` from `../theme.slint`.
  - Add `tone: Tone` field to `QuickBarEntryModel`.
  - Pass `tone: bar-entry.tone;` to `quick-bar-button := IconButton`.
- `crates/taskboard-ui-slint/src/menu.rs`
  - Add `Check` and `Trash` variants to `QuickBarIcon` and a `tone` field (e.g. `QuickBarTone { Neutral, Danger }` or `danger: bool`) to `QuickBarEntry`.
  - Update `multi_quick_bar` to include `ActionId::TaskComplete` (`QuickBarIcon::Check`, neutral) and trailing `ActionId::TaskDelete` (`QuickBarIcon::Trash`, danger).
  - Update existing `the_multi_quick_bar_composes_per_aggregate` test in `src/menu.rs`.
- `crates/taskboard-ui-slint/src/adapter/sync.rs`
  - Map `QuickBarIcon::Check => IconKind::Check`, `QuickBarIcon::Trash => IconKind::Trash`, and `tone` into `QuickBarEntryModel`.
- `crates/taskboard-ui-slint/src/adapter/seams/context.rs`
  - Verify `multi_quick_bar` call site needs no signature change (or update if needed).
- `crates/taskboard-ui-slint/tests/probes/quick_bar_gate_probe_tests.rs`
  - Update any `QuickBarEntryModel` literals with `tone: Tone::Neutral` and add `us4_s1_multi_quick_bar_complete_and_delete_tone`.

### Item 5 — #1445 (6a): Runtime surface-contrast warning for user-chosen label colours
- `crates/taskboard-ui-slint/src/presentation.rs`
  - **Mutation-accepted line-shift invariant (CRITICAL):** `scripts/mutation-accepted.txt` pins line numbers in `presentation.rs` at lines 110, 443, 601, 751–803, and **1309–8887**.
  - Line 975 is `#[cfg(test)]` directly above `pub(crate) fn contrast_ratio(a: &str, b: &str) -> f64`.
  - Replace line 975 `#[cfg(test)]` in-place with a single comment line (e.g. `// Ungated for runtime label surface-contrast check (#1445).`) so **lines 976..8887 have ZERO line shift**.
  - Place the new `pub(crate) fn label_surface_contrast_low(hex: &str) -> bool` helper (checking `contrast_ratio(hex, CARD_SURFACE_HEX) < 3.0` on valid 6-hex-digit inputs) **after line 8897** (below the last `mutation-accepted.txt` entry at line 8887), or in `src/models.rs` / `src/adapter/sync.rs` calling `presentation::contrast_ratio`. Zero entries in `scripts/mutation-accepted.txt` will shift!
- `crates/taskboard-ui-slint/ui/compositions/labels-overlay.slint` & `crates/taskboard-ui-slint/ui/app-window.slint` & `crates/taskboard-ui-slint/src/adapter/sync.rs`
  - Add `in property <bool> colour-low-contrast: false;` on `LabelsPanel` (and `label-overlay-colour-low-contrast` on `AppWindow`, pushed from `adapter/sync.rs`).
  - Render a non-blocking warning caption (`RoleText` with `Typography.caption`, `Semantic.warning`) beside/below the preview swatch when `root.colour-valid && root.colour-low-contrast`.
- `crates/taskboard-ui-slint/tests/probes/labels_palette_probe_tests.rs`
  - Add `us5_s1_labels_low_contrast_warning_non_blocking`.

### Item 6 — #1503 (7a): Colour picker SV square live `accessible-description`
- `crates/taskboard-ui-slint/ui/widgets/colour-pickers.slint`
  - On `sv-scope := FocusScope`, add a live `accessible-description` announcing the brightness/value axis (e.g. `"Brightness " + Math.round(root.val * 100) + "%"`).
- `crates/taskboard-ui-slint/tests/probes/colour_picker_assembly_probe_tests.rs`
  - Add `us6_s1_sv_scope_live_accessible_description`.

---

## 2. Commit Breakdown

Each commit must build and pass targeted tests cleanly:
1. `feat(ui): full-bleed hit coverage for ActionMenu and UndoBranchPicker (#1689)`
2. `feat(ui): polish TaskCard spacing, typography, and habit slot alignment (#1690)`
3. `feat(ui): fix DropdownIndicator.none and add toned dot indicators for priority (#1692)`
4. `feat(ui): add Complete and danger-toned Delete to multi-selection quick bar (#971)`
5. `feat(ui): warn non-blockingly on low label surface contrast (#1445)`
6. `feat(ui): add live brightness accessible-description to colour picker SV square (#1503)`
7. `test(ui): re-baseline affected visual goldens for Batch 1 polish`

---

## 3. Golden Re-baseline List

Expected affected goldens under `crates/taskboard-ui-slint/tests/goldens/` (re-generate via `TASKBOARD_REGEN_GOLDENS=1 scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test golden_visuals` and **visually inspect every modified PNG** in Stage 2 and Stage 3):
- `action-menu-1.0-{600,1000,1500}.png` (#1689 full-bleed rows)
- `board-*.png`, `kiosk-board-0.5-1000.png`, `today-*.png`, `kiosk-today-0.5-1000.png` (#1690 TaskCard padding-left, body-emphasized active titles, centred track-control & habit slot)
- `icon-probe-{0.5,1.0,3.0}-392.png` (#1692 new `IconKind.dot` / `dot.svg` if icon probe renders all `IconKind` variants)
- `labels-form-open-1.0-1000.png` (only if the fixture's default swatch triggers `< 3:1` — verify; expected unchanged if default swatch is high-contrast)

---

## 4. Inventory Gate Checklist

Verify all inventory tests pass after implementation:
- `icon_mapping`: `IconKind.dot` mapped, `ui/assets/icons/dot.svg` vendored and referenced (no dead SVGs).
- `widget_policy_inventory`: no forbidden raw primitives or hardcoded colours.
- `seam_inventory`: no un-inventoried callbacks introduced.
- `source_scan` & `ui_purity_inventory`: no domain logic in `.slint`, SPDX headers present.
- `golden_visuals`: `manifest.toml` bijects with PNG corpus.

---

## 5. Verification Commands (Stage 2)

All cargo invocations MUST route through `scripts/memory-gate.sh` (never bare `cargo`, never `cargo llvm-cov`):

```sh
scripts/ux-coverage.sh .artifacts/plans/2026-12-02-batch1-card-menu-picker-polish-ux-plan.md --gate
scripts/memory-gate.sh cargo fmt --all -- --check
scripts/memory-gate.sh cargo clippy --workspace --all-targets -- -D warnings
scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint
scripts/memory-gate.sh cargo test --doc -p taskboard-ui-slint
```
