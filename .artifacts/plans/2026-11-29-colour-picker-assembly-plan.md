# Colour picker assembly widget — chunk-1 plan (labels palette round)

- **Date**: 2026-11-29
- **Kind**: `[Plan]` — TDD-first implementation plan for dispatch chunk 1
  of the labels-palette round (the shared `ColourPickerAssembly`
  widget), from
  `.artifacts/plans/2026-11-28-labels-palette-dispatch-plan.md` §1/§2
  (prompts 1.1/1.2) against the accepted origins
  `.artifacts/reports/2026-11-28-labels-palette-design-report.md`
  (§2 grid, §3.1/§3.2 picker pair, §3.6 zero seam delta, §3.7 the
  widget — normative) and
  `.artifacts/plans/2026-11-28-labels-palette-ux-journey-plan.md`
  (US-40/US-41, W-1…W-6).
- **Status**: READY — every open question resolved below with a
  recorded decision (D-1…D-9). Branch: `feat/colour-picker-assembly`,
  worktree `../taskboard-WT-feat-colour-picker-assembly`.
- **Scope**: ONE new file
  `crates/taskboard-ui-slint/ui/widgets/colour-pickers.slint` plus
  its probe/unit tests. No consumer mount (labels overlay untouched —
  chunks 2–3), no board picker change (#1620), no adapter/model diff,
  no goldens.

## 1. The widget's public surface (design report §3.7 — binding)

```slint
// SPDX-License-Identifier: AGPL-3.0-only
export enum PickMode { grid-only, free-only, both }

export component ColourPickerAssembly inherits Rectangle {
    in property <[color]> swatches;        // the flat 27-row model, col·3+row
    in property <int> swatch-selected;     // the armed flat index
    in property <float> hue;               // the picker projection (read only)
    in property <float> sat;
    in property <float> val;
    in property <color> hue-colour;        // adapter-computed pure hue
    in property <PickMode> mode: PickMode.both;
    callback swatch-clicked(int);          // forwarded verbatim
    callback hue-picked(float);            // forwarded verbatim
    callback sat-val-picked(float, float); // forwarded verbatim
}
```

Zero adapter delta (§3.6): the callbacks carry the identical payloads
the labels overlay forwards today; the widget invents no seam, no
rename, no colour math (no HSL/HSV conversion anywhere — the cells
render model colours, the picker renders `hue-colour`).

## 2. Layout & geometry (the binding spellings)

One inner `VerticalLayout` (`spacing: Theme.space-2`) whose children
are two conditional mounts (D-2):

1. **The picker pair** (`if mode != PickMode.grid-only`): the SV tone
   area (full width × `min-height`/`max-height` = `Theme.space-7 +
   Theme.space-2` = 64 px) ABOVE the hue bar (full width ×
   `Theme.space-5` = 24 px) — ruling 1/5. Full width is the
   `VerticalLayout` stretch default; **no width binding on either** —
   the fixed heights ride explicit `min-height`/`max-height` token
   bindings (D-1). Anatomy copied from
   `ui/compositions/colour-picker.slint` (ramp stops, SV overlay
   gradients, thumbs, drag-surface projection functions, ±3°/±5 %
   nudge grammar, slider roles) with the geometry re-targeted; the
   nudge semantics are byte-identical (us28_s4 is the contract).
2. **The palette grid** (`if mode != PickMode.free-only`): one
   `FocusScope` (the single tab stop) wrapping a `GridLayout`
   (`spacing: Theme.space-1`) of 9 columns × 3 rows over
   `for swatch[index] in root.swatches`. Every cell binds
   `min-width: Theme.space-5; max-width: Theme.space-6;` and the
   same for height — **never a bare `width:`** (#1598's root-cause
   class). Narrow regime: the layout compresses cells toward the
   24 px floor and never below (ruling 3); the Flickable fallback is
   the unreachable regime's non-goal (§2.5) and is not built.

Grid extent at full size: 9·32 + 8·4 = 320 px; the 360 px dialog's
344 px inner width leaves 24 px slack (§2.2).

**D-1 (length-binding decision).** The report mandates explicit
min/max bindings "everywhere"; for the two full-width picker bands
the correct spelling is *no width binding at all* (the layout
stretches children; a `min-width: 100%; max-width: 100%` pair would
re-fix min==max and fight the host's own compression). The full-width
law is pinned by the probe (click at the SV area's right extreme →
sat ≈ 1), not by a binding. Recorded as a deliberate reading of
§3.2, not a deviation from the acceptance criteria (the probe set in
§5 pins "pair spans its container's full width").

**D-2 (unmount, not hide).** The mode property drives `if` conditional
mounts, so the non-selected element's drag surfaces and tab stops
cease to exist (a hidden picker FocusScope is a focus trap). The
probe proves it behaviourally: gestures at the unmounted element's
coordinates dispatch nothing, and the tab walk skips it.

## 3. The grid's interaction model (§2.3/§2.4, ruling 2)

- **One tab stop**: the wrapping `FocusScope` carries
  `focus-on-tab-navigation: true` and `accessible-label: "Label
  colour palette"`. The 27 cells are not individually addressable.
- **Roving cursor**: a private `property <int> cursor`; ←/→ move
  ±3 (flat, column-major across ladders), ↑/↓ move ±1 (tone rows),
  clamped at the edges (no wrap); Home/End jump to the first/last
  column of the cursor's row (flat `row` / `8·3+row`).
- **Activation**: Enter/Space and the scope's
  `accessible-action-activate` dispatch
  `swatch-clicked(cursor)` — the identical seam a pointer click
  rides.
- **Init on focus**: `changed has-focus => cursor = clamp(swatch-
  selected, 0, 26)` — recognition over recall; focus lands on the
  armed tone.
- **States** (§2.3): the selected cell carries
  `border-width: Theme.focus-ring-width; border-color:
  Semantic.focus-ring`; the cursor's cell carries the same ring while
  the grid holds focus (one visual grammar for "armed"); hover is a
  non-displacing border swap `Theme.border` → `Semantic.focus-ring`
  on the cell's `TouchArea.has-hover`. Every cell always carries
  `Theme.hairline-width; Theme.border` (SC 1.4.11, §4).

**D-3 (accessible role).** Slint 1.18 has no `grid` role
(i-slint-common's `AccessibleRole`: button…table, no grid); the
scope uses `AccessibleRole.table` — the grid-equivalent posture the
report names. The picker parts keep `AccessibleRole.slider` verbatim
from the predecessor.

## 4. Dead-code posture before chunks 2–3 mount it

**D-4 (decision).** The app compiles only `ui/app-window.slint`
(build.rs), so an unmounted widget file is inert for the app build —
there is no Slint dead-code lint that would fail on it; the token
lint (`scripts/check_slint_tokens.py`) and the compiler still walk
the file, which is the lint posture that matters. The widget stays
*compile-verified and behaviour-tested* through its probe:
`tests/colour_picker_assembly_probe.slint` (build.rs's derived probe
registry compiles every `tests/*.slint`) imports and mounts
`ColourPickerAssembly` — test-only consumption, the dispatch plan's
named posture. Chunk 1's PR therefore lands cleanly alone (the plan
§1 table's "shippable as dead-code-free new surface once a consumer
exists"; the probe is the consumer until chunk 2 mounts it for
real). No `if`-mount inside app-window, no minimal app-side mount.

## 5. The probe & the widget-level tests (TDD order)

Probe: `crates/taskboard-ui-slint/tests/colour_picker_assembly_probe.slint`
— a window hosting one `ColourPickerAssembly` with observation
globals (the r4 D38 p4 window-root-mirror precedent):
`swatch-clicks` (count + last index), `hue-picks` / `sv-picks` (count
+ last values), a `mode` setter mirror, and the model seeded from
Rust with the REAL `presentation::derived_swatches()` colours.
Tests: `crates/taskboard-ui-slint/tests/probes/colour_picker_assembly_probe_tests.rs`,
harness `support::driver::run` + `WindowEvent` dispatch (no sleeps,
mock clock, typed outcomes only).

**D-5 (observation seams on the widget).** The widget exposes two
read-only observation properties the probe mirrors:
`out property <length> grid-width` (the realized `GridLayout` width)
and `out property <int> cursor` (the roving cursor's flat index).
The slider's `rendered-value` is the house precedent
(widgets expose probe-read observation seams). Recorded as an
addition to §3.7's property list — probe-facing, read-only, no
consumer may write them; stage 3 reviews that they carry no logic.

TDD order — each test written before the surface that satisfies it:

| # | Test (probe tests file) | Pins | Origin |
|---|---|---|---|
| T1 | `the_click_matrix_maps_every_cell_to_its_ladder_major_flat_index` | 27 clicks at computed (col,row) centres → exact flat `col·3+row` per cell (geometry + mapping in one pin; us29_s1's index contract at the widget layer) | §2.1 |
| T2 | `the_grid_geometry_is_32px_cells_with_4px_gaps` | at full width the realized `grid-width` is 9·space-6 + 8·space-1 (320 px at base-scale 1) | §2.2 |
| T3 | `the_roving_cursor_initialises_to_swatch_selected_and_moves_with_clamps` | focus → `cursor == swatch-selected`; ←/→ ±3, ↑/↓ ±1, clamped; Home/End jump rows' first/last column; Enter dispatches `swatch-clicked(cursor)`; Space likewise | §2.4 |
| T4 | `the_picker_pair_spans_the_full_width_with_the_bar_below` | SV click at the container's right extreme → sat ≈ 1.0; click in the band BELOW the SV area → `hue-picked`; the SV band's click → `sat-val-picked` | §3.1/§3.2 |
| T5 | `cells_compress_to_the_24px_floor_and_never_below` | at a 264 px-wide mount the grid fits (≤ mount width); at a 248 px mount cells sit exactly at the floor (`grid-width == 248`); at a 200 px mount the grid refuses to go below the floor (`grid-width == 248` — overflow, the unreachable regime §2.5) | §2.5 |
| T6 | `grid_only_mode_unmounts_the_picker` | clicks/nudges at the picker region dispatch nothing; the tab walk skips the pair (first Tab reaches the grid) | §3.7 |
| T7 | `free_only_mode_unmounts_the_grid` | clicks in the grid region dispatch nothing; the tab walk skips the grid | §3.7 |

Rust-side unit additions: none — the flat mapping already lives in
`presentation.rs` (its tests pin `derived_swatches()` order); the
widget treats the model as opaque colours, so a Rust-side mapping
unit test would duplicate T1's oracle at a lower layer for a
constant the widget never computes (AGENTS §5 one-behavior-one-test).

## 6. Seams, callbacks, wiring inventory posture

The callbacks are declared in the NEW widget file; the adapter
handling (`labels_overlay_swatch_clicked` / `_hue_picked` /
`_sat_val_picked`) and `seam_inventory.rs` are untouched — the
ux-coverage W-rows keep resolving by their full adapter-seam
spelling (verified: the pre-change gate run reads W-1…W-6 FOUND,
US-41/S3 BOUND, 5 journey steps MISSING — the exact expected
end-state for this chunk, since W-1…W-4/W-6's tests belong to chunks
2–3 and US-40/S3's probe lands in chunk 2/3 per the dispatch table).
Nothing in this chunk may turn a FOUND row AMBIGUOUS or an
INVENTORY row INVENTORY-MISS; the post-change gate run must equal
the baseline counts (19 checks, 13 FOUND, 5 MISSING, 1 BOUND,
0 AMBIGUOUS, 0 INVENTORY-MISS).

## 7. Gates & commit plan

Commits (each standalone, `<type>(<ui>): … (#1598)` + body):

1. `test(ui): the colour-picker assembly probe seeds the harness matrix (#1598)`
   — probe slint + tests, red (widget absent → compile error is the
   red state; the first green lands with commit 2 — recorded
   TDD shape for a new-file chunk: the probe commit is the failing
   spec, the widget commit makes it green; both standalone-compilable
   is impossible for a NEW widget + its probe, so the two commit as
   ONE commit: `feat(ui): the ColourPickerAssembly widget — grid, picker pair, modes (#1598)`,
   with the probe+tests inside. Revised plan: single feat commit,
   TDD honoured in-authoring (tests written first, run red against a
   stub-free tree in the worktree before the widget lands).
2. `feat(ui): the ColourPickerAssembly widget — grid, picker pair, mode unmounts (#1598)`
   — the widget file (with its probe + tests).

Gates: pre-commit hooks (fmt + token lint + memory-gated clippy) on
every commit; then the fast gate
`scripts/run-quality-gates.sh cargo nextest run --workspace`
backgrounded, poll, flock deferral per the dispatch discipline.
Known foreign failure tolerated per the dispatcher: only
`taskboard-app::cli_tasks cli_habits::h08_history_renders_the_grid_vocabulary_chronologically`
(#1622). No full §10 suite, no llvm-cov (dispatcher-owned).
`scripts/ux-coverage.sh … --gate` before reporting.

## 8. Open questions — all resolved

| # | Question | Decision |
|---|---|---|
| D-1 | How to spell the full-width picker bands without the min==max trap | no width binding; layout stretch; probe pins the law (§2) |
| D-2 | hide vs unmount for `mode` | `if` conditional mounts; behavioural probe proof (§3) |
| D-3 | accessible role for the grid (no `grid` role in slint 1.18) | `AccessibleRole.table` on the scope (§3) |
| D-4 | dead-weight/lint posture pre-consumer | probe-only consumption; no app mount (§4) |
| D-5 | probe-facing observation seams | `out grid-width` + `out cursor`, read-only (§5) |
| D-6 | TDD commit shape for a brand-new widget+probe pair | one feat commit carrying spec+impl (tests authored and run red first in the worktree) (§7) |
| D-7 | rust-side unit test for the mapping | none — duplicates T1 over a const the widget never computes (§5) |
| D-8 | picker anatomy source | copy of `colour-picker.slint` anatomy, geometry re-targeted, nudge semantics byte-identical (§2) |
| D-9 | hue-bar keyboard order | SV scope is the pair's first tab stop, bar second (§3.1's ruling; the tab-order flip is chunk 3's consumer concern, but the widget's internal order already implements it) |

Estimated diff: ~210 lines slint (widget) + ~90 (probe) + ~380
(probe tests).

## 9. Implementation addendum (recorded deviations, 2026-11-29)

Landed during stage 2; each is a deviation from an origin with its
reason:

- **SV band height token**: design report §3.2's prose says "height
  64 px (`space-7 + space-2`)" but that token sum computes 56 px
  (space-7 = 48, space-2 = 8) — the report is internally
  inconsistent. Ruling 5's normative number (the wide band 344×64,
  8.6× the current 16×48 pointer area) wins: the widget binds
  `Theme.space-8` (64 px) for the SV band's min/max-height.
- **D-5 revision — `grid-width` seam dropped**: layout-managed
  `width` on a `GridLayout` evaluates at init and never emits a
  `changed` callback, so the planned `out property <length>
  grid-width` could only ever read 0. The compression/full-width
  probes pin the geometry behaviourally instead (click matrices at
  the full, compressed and floor lattices) — strictly stronger
  evidence than a width read. The `out property <int> cursor` seam
  stays as planned.
- **`accessible-action-activate` not available**: Slint 1.18's
  `FocusScope` exposes only the increment/decrement accessible
  actions; the report §2.4's "the FocusScope's
  `accessible-action-activate`" spelling doesn't compile. Keyboard
  activation rides the key-pressed grammar (Enter/Space), which the
  probe pins.
- **TDD red-state shape**: as pre-decided in D-6, the brand-new
  widget + its probe compile-couple; the tests were authored first
  and driven red→green through the five fix iterations inside the
  single feat commit (function-call spelling, `Key.Return`, the
  FocusScope activate callback, the geometry constants, the free-only
  scan corrections).
