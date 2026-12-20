# Board Compact Leg Window-Edge Inset (the #1910 nav rail + flush cards) — Implementation Plan

- **Date:** 2026-12-20
- **Branch:** `fix/ui-board-nav-rail-inset`
- **Worktree:**
  `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-ui-board-nav-rail-inset`
- **Branch target dir:**
  `CARGO_TARGET_DIR=/var/tmp/taskboard-target/fix-ui-board-nav-rail-inset`
- **Issues:** closes `#1910` at merge (the operator's 2026-12-13
  fix-later ruling, executed). Advances, does not close: `#1932` (its
  board-BAR strip slice is the REGULAR leg's bar; §11 keeps it out).
- **Origin:** issue `#1910`; layout atlas `#1411` chunk 4 (PR `#1890`),
  plan §7 question 2
  (`.artifacts/plans/2026-12-13-atlas-analyzer-geometry-plan.md:421-424`);
  findings report
  `.artifacts/reports/2026-12-13-layout-atlas-findings.md`; the #2052
  precedent (`98bf0947b`, "the board columns viewport gutters both
  window edges mid-scroll") is the house rule this chunk carries to the
  compact leg.
- **UX Journey Plan:**
  `.artifacts/plans/2026-11-14-board-stack-management-ux-plan.md` — the
  accepted plan that owns the board surface's mounts: §2 `board.select`
  (the compact switcher IS the nav rail — the plan's own mount text:
  "board-bar segment click `adapter.rs`, compact switcher"), R-1 (the
  board entity renders only in the board bar / switcher region), R-3/R-5
  (stack columns / count display render only on board columns). This
  chunk adds no verb, badge, view, or setting — it insets existing
  mounts — so no new journey plan is written; the gate baseline is
  recorded in §8 and must reproduce identically.
- **Worktree HEAD at planning:** `3d3d65b55` = `origin/main` tip (the
  cut the dispatcher made after `#2052` landed as `98bf0947b`). All
  `file:line` anchors below are verified on THIS HEAD by reading (no
  build); the analyzer run and the UX gate run are this session's, on
  this tree (§1, §8).

---

## D. DECISION GATE — verdict: PLANNED (the ruled fix, one obvious reading)

The operator's ruling is on record in `#1910` (2026-12-13): *the rail
should not sit flush — record as a fix-later layout item.* The inset
value is unambiguous from the house law: **`Theme.space-3` (12
design-logical px, `theme.slint:94`), the same window-edge gutter the
board columns viewport gained in `#2052`
(`board-layout.slint:366-367`)** — one consistent window-edge inset for
the whole board surface. The double-gap question is settled by the leg
structure itself: the compact leg (`board-layout.slint:966`) and the
regular leg (`:310`) are **mutually exclusive `if` arms** — the columns
viewport does not exist in the compact regime (`compact-active` gates
them apart, `:237`), so the rail's inset can never coexist with, let
alone double up, the `#2052` viewport gutter. The switcher is not inside
any viewport: it is a direct child of the compact leg's `VerticalLayout`.

The fix is one padding pair on the compact leg's outer layout:

```slint
if (root.stacks.length > 0 && root.compact-active): VerticalLayout {
    spacing: Theme.space-1;
    // Both window gutters are this leg's own padding (#1910): the
    // stack switcher (the compact nav rail), the selected column's
    // cards, the add-task ghost and the board-bar slot previously
    // painted flush against the window edges (the analyzer's C1
    // host-edge/thumb runs); space-3 is the #2052 viewport-gutter
    // rule carried to the compact leg — one consistent window-edge
    // inset for the whole board surface. The legs are exclusive, so
    // this never stacks with the regular leg's viewport inset.
    padding-left: Theme.space-3;
    padding-right: Theme.space-3;
```

**Why the whole leg and not the rail alone** (the re-measure's material
finding, §1): only **two of the issue's four host-edge runs are the
rail** (the switcher's selected-segment fill). The other two — and two
more thumb-classified runs the issue did not count — are the **compact
task card's background**, which spans the full window width today
(`BoardLayout::compact-drag`, `board-layout.slint:1139-1141`, fills the
`ListView` viewport at `:1109`; the card fills the DragArea). A
rail-only inset would leave the card flush, four of the six compact-cell
edge runs alive, and the issue unresolved by its own metric. Insetting
the leg insets rail + cards + ghost + bar slot in one mechanism — the
exactly analogous move to `#2052`'s "the gutter is the viewport's own
inset". The alternative (padding the switcher and the column separately)
leaves the board-bar dropdown field jutting 8 px LEFT of the rail line
(today it sits 4 px inside it) — a new raggedness; rejected.

## 1. Scope — the re-measure on this tree (the "before")

`python3 scripts/layout_review.py crates/taskboard-ui-slint/tests/goldens
--geometry --out /var/tmp/tb-1910-findings.toml` (this session, this
tree): **111 goldens, 2939 findings — A1 1111, A2 663, T1 520, M1 17,
C1 33, I1 59, G1 24, G2 509, G3 3.**

**Reconciliation with the dispatch's numbers:** the dispatcher-side run
("G1: 24, G2: 509, G3: 3") matches exactly. The **G3 findings (3) are
NOT #1910's** — they are `task-view-2.0-900` + `task-view-2.0-1500-900`
(`TaskView::rule-list` bottom overflow, 38 window px) and
`today-2.0-1500` (`TodayView::grid` bottom, 10 px). #1910's four are
**C1-invariant findings with the `host-edge` classification** — the
issue's own wording ("the host-edge rule re-graded") is correct.

**#1910's four, re-measured today — all four persist at IDENTICAL
coordinates after `#2052`/`98bf0947b`** (which re-baselined the ten
board sidecars; the commit's own ledger: exactly one PNG changed,
`board-overflow-1.0-1000` — the compact leg was untouched):

| # | golden | invariant/classification | region (window px) | element (proven below) |
|---|---|---|---|---|
| 1 | `board-0.5-600` | C1 / host-edge | x=0, y=56, w=1, h=12 (extent 12) | the switcher's selected segment fill (the rail) |
| 2 | `board-1.0-600` | C1 / host-edge | x=0, y=112, w=1, h=24 (extent 24) | the switcher's selected segment fill (the rail) |
| 3 | `board-1.0-600` | C1 / host-edge | x=0, y=152, w=1, h=16 (extent 16) | **the compact task card fill — not the rail** |
| 4 | `board-1.0-600` | C1 / host-edge | x=599, y=152, w=1, h=16 (extent 16) | **the compact task card fill — not the rail** |

Plus **two thumb-classified runs the issue's four do not count**, same
two elements: `board-0.5-600` x=0 y=76 h=8 (card, left) and x=599 y=76
h=8 (card, right).

**The element attribution is arithmetic, not conjecture** — each run's
extent equals the painting box minus twice its corner radius:

- The switcher row is 32 design-logical tall
  (`BoardLayout::switcher`, sidecar rect y=108..140 at 1.0); its
  selected segment paints `Theme.surface-raised` with
  `border-radius: Theme.radius-small` (`board-layout.slint:1017-1027`);
  `radius-small = 4px * base-scale` (`theme.slint:149`). At the x=0
  column the rounded corners leave a straight band of
  32 − 2·4 = **24** px (run #2, y=112..136). At 0.5 the same geometry
  in physical px: 16 − 2·2 = **12** (run #1, y=56..68). Exact match.
- The compact card row is 32 tall (`BoardLayout::compact-drag` sidecar
  y=144..176 at 1.0); the card fills it
  (`compact-task ... width: 100%`, `board-layout.slint:1155-1157`) with
  the TaskCard surface radius `radius-medium = 8px * base-scale`
  (`theme.slint:155`). Straight band at the edge: 32 − 2·8 = **16**
  (runs #3/#4, y=152..168; at 0.5: 16 − 2·4 = **8**, the thumb runs).
  Exact match.

**Sidecar truth** (the quote the dispatch asked for): at
`board-1.0-600.geometry.toml`, `window = { logical-width = 600.0, ... }`
(`:4`) against `BoardLayout::switcher rect = { x = 0.000, y = 108.000,
w = 600.000, h = 32.000 }` (`:105-110`) and
`BoardLayout::compact-drag rect = { x = 0.000, y = 144.000, w = 600.000,
h = 32.000 }` (`:88-94`) — both full-width at x=0. At
`board-0.5-600.geometry.toml` (`window logical-width = 1200`, scale
0.5): switcher `{ x = 0, y = 54, w = 600, h = 16 }` (`:105-110`),
compact-drag `{ x = 0, y = 72, w = 600, h = 16 }` (`:88-94`) — same
flush posture (sidecar rects are WINDOW px per the coordinate-space
law, `scripts/layout_review.py:46`).

**What the user sees** (both goldens viewed this session): the "c"
stack segment's raised fill runs into the left window edge; the task
card's surface fill runs edge-to-edge — the row's checkbox and title
have insets, but the card body touches both glass edges. The board-bar
dropdown field ("dev") sits at a near-flush 4 design-logical px
(`board-bar.slint:180`, `x: Theme.space-1` inside its slot).

**The break-point regime** (why "the compact (600-wide) regime at both
scales" is the right frame): `breakpoint_for_width` reads the window's
Slint-logical width against the UNSCALED `COMPACT_MAX_WIDTH = 720.0`
(`responsive.rs:21,45`); at platform scale 1 the window px width is the
logical width, so every 600 px-window cell is compact at every
base-scale. The compact corpus cells: `board-0.5-600`,
`board-1.0-600`, `board-3.0-600`, `board-light-0.5-600` — exactly the
§7 ledger.

## 2. Verified premises — re-located on this worktree's HEAD (`3d3d65b55`)

| Claim | Anchor (read this session) |
|---|---|
| The compact leg is a bare `VerticalLayout`, no horizontal padding | `board-layout.slint:966-967` — `if (root.stacks.length > 0 && root.compact-active): VerticalLayout { spacing: Theme.space-1;` |
| The legs are mutually exclusive | regular `:310` (`!root.compact-active`), compact `:966` (`root.compact-active`); `compact-active` `:237` |
| `#2052`'s viewport gutter lives ONLY in the regular leg | `board-layout.slint:366-367` — `x: Theme.space-3; width: parent.width - 2 * Theme.space-3;` inside `columns-scroll`/`columns-row` (`:356-357`) |
| The compact switcher is the nav rail | `board-layout.slint:989-1060` — `switcher := HorizontalLayout { spacing: space-1; accessible-role: tab-list; accessible-label: "Stacks"; ... }`; segments `:993-1060`; trailing `IconButton` "New stack" `:1064-1068`; `board.select`'s compact mount per the UX plan §2 row |
| The compact card row spans the full width | `task-viewport := ListView` `:1109`; `compact-drag := DragArea { width: 100%; ... }` `:1139-1141`; `compact-task := TaskCard { width: 100%; ... }` `:1155-1158` |
| The compact ghost spans the full width | `add-task-compact := GhostOpener` `:1203-1209` (sidecar: x=0, w=600) |
| The compact bar slot is full width; its dropdown insets itself 4 px | `BoardBar { width: 100%; dropdown-at: 0; }` `:975-983`; `bar-dd := Dropdown { x: Theme.space-1; width: parent.width - 2 * Theme.space-1; ... }` `board-bar.slint:178-187` |
| The bar's baseline hairline is a bar child | `board-bar.slint:136-142` — `baseline := Rectangle { width: 100%; height: Theme.hairline-width; }` (insets with the leg's padding; the regular leg's baseline stays full-bleed — §10/render review) |
| The space ladder | `theme.slint:94` — `space-3: 12px * base-scale` |
| The radii (the run-extent arithmetic) | `theme.slint:149` (`radius-small = 4px`), `:155` (`radius-medium = 8px`); the switcher's segment box `board-layout.slint:1017-1027` |
| The breakpoint mapping is unscaled, window-fed | `responsive.rs:21` (`COMPACT_MAX_WIDTH = 720.0`), `:41-52` (`breakpoint_for_width`); Rust owns it (D17), the slint side reads the pushed `Responsive` global (`responsive.slint:14`) |
| The sidecars' coordinate-space law | `scripts/layout_review.py:47-49` — element rects are WINDOW px; design-logical comparisons divide by the manifest scale |
| Only two compact board cells carry sidecars | `tests/goldens/` — `board-0.5-600.geometry.toml`, `board-1.0-600.geometry.toml` exist; `board-3.0-600` and `board-light-0.5-600` are PNG-only (that is why the geometry pass reported only two cells) |
| Which tests write the compact goldens | `board-0.5-600`/`board-3.0-600`: `the_board_goldens_hold_across_the_scale_breakpoint_matrix` (`journeys/golden_visuals.rs:395`; `SCALES = [0.5, 3.0]` `:65`, `BREAKPOINTS = [600, 1000, 1500]` `:63`); `board-1.0-600` + sidecar: the atlas cell `atlas/primary.rs:77` via `the_board_atlas_cells_hold_across_the_primary_matrix` (`:157`); `board-light-0.5-600`: `the_board_light_compact_golden_holds` (`golden_visuals.rs:1242`) |
| No other golden embeds the board at a sub-720 window | manifest sweep of all `<720` rows + viewed PNGs: `today-*`, `task-view-*`, `alarm-window`, `plan-next-day`, `search-palette`, `review-walk`, `capture-overlay`, `settings`, `action-menu` (all 1.0-600) ride their own surfaces or Today (each viewed: no board content at the edges); `widget-catalogue-0.5-500` imports widgets only (`widget_catalogue_probe.slint:29-36`); `kiosk-board-0.5-1000` is 1000 px (regular) |
| The probe harness pattern (compact arm + scale arm) | `tests/probes/timers_row_probe_tests.rs:20-45` — `run_arm(breakpoint, scale, width, job)` pushes `Theme.base_scale` + `Responsive.current-breakpoint`, sizes the window, advances the clock; geometry via `support::driver::find_all_by_id_on` (`:47-65`); typed length asserts only |
| The probe mount pattern | `tests/columns_seek_probe.slint:20-28` — the real `BoardLayout` at `width: 100%; height: 100%` with model-fed stacks; the generated suite rides `probe_composition` (`tests/probes/columns_seek_probe_tests.rs:14`) |
| The window-edge-constant precedent | `columns_seek_probe_tests.rs:166-167` ("the suite's window-edge constants are hardcoded — `us76_s1`'s precedent") and the exact identity guard `:272-283` (`first_x == 12.0`) |
| `#2052` did not touch the compact leg | `git show 98bf0947b` — the diff is the Flickable inset + the row paddings; the compact leg is diff-clean; its ledger: exactly one PNG (`board-overflow-1.0-1000`) |
| The virtualisation suite pins counts, not geometry | `tests/probes/virtualisation.rs:422-441` (`the_board_compact_leg_virtualises` counts `BoardLayout::compact-task` instances) |
| The mutation accept-list has no pins in this change's paths | `scripts/mutation-accepted.txt` — no `board-layout`/`board-layout.slint` entries |
| The analyzer is advisory-only | `scripts/layout_review.py:5-9` — "it never gates" |

**Corrections to the issue text (`#1910`)** — posted as a comment on the
issue this session, with these anchors:

1. Runs #3/#4 are the compact task card, not the nav rail (the run
   arithmetic above; `board-layout.slint:1139-1158`). The issue's "all
   ... the compact board navigation rail" covers 2 of 4.
2. Two more thumb-classified runs (both edges of `board-0.5-600`, the
   card band) belong to the same defect cluster — a full fix clears SIX
   compact-cell runs, not four.
3. Re-measured on `main` @ `98bf0947b` (post-`#2052`): all four
   host-edge runs persist at identical coordinates — the columns-viewport
   gutter did not and could not touch the compact leg (exclusive arms).
4. The findings are C1/host-edge; today's three G3 findings
   (task-view ×2, today ×1) are unrelated surfaces.

**Label observation (for the dispatcher):** `#1910` reports a real,
persisting defect (flush content at the window edges, re-measured on
today's `main`) but carries no `bug` label —
`p3, ui, backlog, effort:low, scope:existing` only.

## 3. The decided fix (complete diff shape)

`crates/taskboard-ui-slint/ui/compositions/board-layout.slint` — the
ONLY production file:

At `:966-967`, the compact leg gains the two padding lines and the law
comment (the exact spelling in §D). NOTHING else changes: the regular
leg, the empty leg, the columns viewport (`#2052`'s inset), the seek
handlers, the scrollbar block, every Rust file — all diff-clean. A Rust
diff (beyond the new probe suite) is a STOP.

**The at-rest consequences** (design-logical, W = window width; the
render-review content of §12):

| Element | Today | After | Note |
|---|---|---|---|
| switcher box | x=0, w=W | x=12, w=W−24 | the rail inset — the ruling's subject |
| segment content text ("c") | x=8 | x=20 | the segment's own space-2 padding rides inside |
| trailing "New stack" icon | right edge at W | right edge at W−12 | |
| compact card row | x=0, w=W | x=12, w=W−24 | runs #3/#4 die |
| add-task-compact ghost | x=0, w=W | x=12, w=W−24 | |
| board-bar dropdown field ("dev") | fill at x=4 | fill at x=16 | the bar's own `space-1` inset is preserved INSIDE the slot — the field keeps its exact 4-px-forward offset relative to the rail line; nothing re-aligns |
| bar baseline hairline | x=0, w=W | x=12, w=W−24 | the hairline shortens (the bar child, `board-bar.slint:136-142`); recorded for the render review, §12 |
| y positions | — | — | unchanged (no vertical padding; the baseline stays y=103, the switcher y=108, the card y=144 at 1.0) |

## 4. Laws interplay — verdicts

- **The `#2052` rule (board content keeps a space-3 window-edge
  gutter):** carried to the compact leg; the legs' exclusivity makes the
  double-gap question void (§D). The PR body states the rule once for
  both legs.
- **Token lint** (`scripts/check_slint_tokens.py`): `Theme.space-3`
  arithmetic only. Clean.
- **D17 (Rust owns the breakpoint):** untouched — the slint side reads
  the pushed global; zero Rust change.
- **D-1365a (the width resolver stays window-fed):** vacuous here — the
  compact leg has no width resolver.
- **US-74/US-75/US-76 (the columns seek/re-clamp/scrollbar journeys):**
  not mounted in the compact regime; their probe suite
  (`columns_seek_probe_tests.rs`) runs the REAL `BoardLayout` at 1000 px
  (regular) — the added padding is on the compact arm only, so the suite
  is untouched and stays green.
- **The C1 severing law (the analyzer):** the six compact-cell edge runs
  die (§1's table + the two thumb runs); no new edge run can appear —
  every leg child lands ≥ 12 px inside the window, and nothing new
  paints at the edges (the padded leg's background is transparent; the
  board background shows in the two 12 px bands, exactly like `#2052`'s
  gutter bands).
- **The G2/A1 advisory churn:** the compact cells' x-position advisory
  findings (A1 grid columns, G2 x-gaps) re-cluster after the +12 move —
  accept-as-legacy/fix-later class churn on re-baselined sidecars is
  EXPECTED and recorded; the STOP rule is only about edge runs and
  fix-now appearances (§7 step 4).
- **R-2 (no new click/drag threshold):** no gesture machinery touched;
  the 12 px bands are plain board background under the leg's existing
  dead-zone layers (the leg fills the window as today).
- **Min-content floor (the one behavioural delta):** the leg's
  min-width rises by 2·space-3 (24 design-logical). At the app-window
  floor (480 design-logical, `min-width: 480px * Theme.base-scale`,
  `app-window.slint:206`) a switcher whose
  stack titles overflowed at ≥ 456 px of min-content now overflows 24 px
  sooner. No golden exercises it (the fixtures' titles are short); the
  atlas will catch a real clip if a future cell ever hits it. Accepted;
  recorded in §10.

## 5. Tasks — commits in order (TDD)

1. **`docs(plan)`** — this file, before any code (this commit).
2. **`fix(ui): the board compact leg insets both window edges by one space-3 (#1910)`**
   — ONE atomic commit (probe + fix + the regenerated goldens + their
   sidecars; every commit green on its own, rebase-merge hygiene):
   - **Tests first, RED demonstrated uncommitted** (§6): add
     `tests/board_compact_inset_probe.slint` +
     `tests/probes/board_compact_inset_probe_tests.rs`, run the RED
     command — the inset pins fail on their geometry asserts
     (switcher/card/ghost at x=0 today), the bar-field pin fails
     (x=4 < 12), the bar-slot pin fails (x=0 < 12).
   - **The fix** (§3's one hunk). Nothing else in the file.
   - **GREEN on the targeted set** — all pins pass at both scale arms.
   - **Golden regeneration** — exactly the §7 ledger, harness-driven.
   - **Corpus verification** — the §7 step 4 analyzer oracle.
   - **UX gate self-check** — §8's counts identical.
3. **PR body** (stage 3) carries: the before/after analyzer counts
   (the six compact-cell edge runs → none), the four-PNG + two-sidecar
   ledger, the render-review notes (§12), and
   `Closes #1910` + a "References #1932" line (the bar-strip slice
   stays #1932's).

## 6. Named tests (exact) — the new suite
`tests/probes/board_compact_inset_probe_tests.rs` (+ `tests/board_compact_inset_probe.slint`)

The suite mounts the REAL `BoardLayout` (the `columns_seek_probe.slint`
mount pattern) in a 600×900 window, pushes `Breakpoint::Compact` and the
arm's base scale (the `timers_row_probe_tests.rs:20-45` `run_arm`
pattern), feeds ONE stack with ONE task (so the switcher, the card row
and the ghost all mount), and reads geometry via
`support::driver::find_all_by_id_on` — typed lengths only, no pixel, no
text oracles. The probe component re-exports `Theme` and `Responsive`
so the Rust side drives the globals (the `timers_row_probe` idiom).

Helper: `leg_child_box(window, id) -> (f32, f32, f32)` returning
`(absolute_position().x, size().width)` pairs for the first instance of
an id (the compact fixture mounts exactly one of each).

| Test | Kind | Oracle (typed lengths only) | RED shape on the unchanged tree |
|---|---|---|---|
| `the_compact_nav_rail_insets_off_the_left_window_edge` (scale 1.0 arm) | NEW pin (the ruling's rung) | `BoardLayout::switcher` x `>= 12.0` (`Theme.space-3` at the arm's base scale; the suite hardcodes window-edge constants — the `us76_s1` precedent) | switcher x = 0.0 today → FAILS |
| `the_compact_nav_rail_insets_off_the_right_window_edge` (scale 1.0 arm) | NEW pin | switcher `x + width <= 600.0 - 12.0` | `0 + 600 = 600 > 588` → FAILS |
| `the_compact_nav_rail_keeps_its_inset_at_half_scale` (scale 0.5 arm) | NEW pin (the kiosk-scale twin — issue cell `board-0.5-600`) | switcher x `>= 6.0` AND `x + width <= 600.0 - 6.0` (12 × 0.5) | x = 0.0 → FAILS |
| `the_compact_cards_inset_off_both_window_edges` (scale 1.0 arm) | NEW pin (the re-measure's finding — the issue's runs #3/#4) | first `BoardLayout::compact-drag`: x `>= 12.0` AND `x + width <= 588.0` | x = 0.0 → FAILS |
| `the_compact_ghost_and_bar_slot_inset_off_both_window_edges` (scale 1.0 arm) | NEW pin | `BoardLayout::add-task-compact` and `BoardBar::bar-dd` boxes: x `>= 12.0` AND `x + width <= 588.0` | ghost x = 0.0, bar-dd x = 4.0 (< 12) → FAILS |
| `the_compact_leg_keeps_its_at_rest_rail_origin` (scale 1.0 arm) | NEW regression guard (GREEN only after the fix — pins the ruled inset exactly, the `columns_seek` `first_x == 12.0` precedent) | switcher x `== 12.0` exact | fails pre-fix (x = 0.0) by design |

Untouched and expected green unmodified:
`the_board_compact_leg_virtualises` (`virtualisation.rs:425` — counts
instances, not positions), `width_push_flips_the_compact_rendering_fact`
(`view_component_tests.rs:353` — the rendering fact, not geometry), the
whole `columns_seek` suite (regular arm), the board journeys (routing,
not geometry).

**RED demonstration** (before touching `board-layout.slint`):

```sh
scripts/memory-gate.sh env CARGO_TARGET_DIR=/var/tmp/taskboard-target/fix-ui-board-nav-rail-inset \
  cargo nextest run -p taskboard-ui-slint --test probe_composition board_compact_inset_probe_tests
```

→ all six new tests fail on their geometry asserts. Record the output.
**GREEN** = the same command all-green after the fix.

## 7. Goldens — the deliberate re-baseline ledger

**Exactly FOUR PNGs change corpus-wide, and exactly TWO sidecars:**

| Artefact | Why it changes | Written by |
|---|---|---|
| `tests/goldens/board-0.5-600.png` | the compact leg insets (scale 0.5 dark cell; issue run #1 + a thumb run die) | `journey_suites` `the_board_goldens_hold_across_the_scale_breakpoint_matrix` |
| `tests/goldens/board-1.0-600.png` | the compact leg insets (scale 1.0 dark cell; runs #2/#3/#4 die) | `atlas_suites` `the_board_atlas_cells_hold_across_the_primary_matrix` (+ its sidecar) |
| `tests/goldens/board-1.0-600.geometry.toml` | truthful post-fix rects: `BoardLayout::switcher` x 0→12 w 600→576; `compact-drag` likewise; `add-task-compact` likewise; `BoardBar::bar-dd` x 4→16 w 592→568; `Dropdown::field-scope/-text/flyout-anchor` ride; `segment-drop` w shrinks; `capture` date bumps | the atlas regen pass (never hand-edited) |
| `tests/goldens/board-3.0-600.png` | the compact leg insets (scale 3.0 cell; the inset renders 36 window px) | `journey_suites` matrix test |
| `tests/goldens/board-light-0.5-600.png` | the light palette's compact twin — pixel-identical mechanics, light tokens | `journey_suites` `the_board_light_compact_golden_holds` |
| `tests/goldens/board-0.5-600.geometry.toml` | same rect deltas as the 1.0 sidecar, at 0.5 | the atlas regen pass |

Nothing else: `board-empty-1.0-1000` (empty leg — a different `if` arm,
`board-layout.slint:256`), every regular/expansive board cell
(`board-*-1000`, `board-*-1500`, `board-overflow-1.0-1000`,
`board-drag-indicator-1.0-1000`, `board-light-1.0-1000`,
`kiosk-board-0.5-1000`), all non-board surfaces, and the overlay goldens
at 600 (they ride Today/own surfaces — each PNG viewed this session,
§2) are **byte-identical; any diff is a STOP**. The manifest rows upsert
identically (fixture, state string, scale, size unchanged — no diff,
the `#2052` precedent).

**Expected region diffs in the four PNGs** (design-logical; `python3
-I` PIL scans, review evidence only): the board content band
`[0, W) → [12, W−12)` — the switcher segment fill, the card fill, the
ghost and the bar field/baseline pull one space-3 inside both edges;
the two 12 px bands at the extreme left/right of the leg's rows show
the board background. At 0.5 that is 6 window px per side; at 3.0, 36.
Everything above the leg (toolbar) and below it (status bar) is
pixel-identical.

**Regeneration protocol** (`docs/testing_strategy.org` §7 — explicit,
reviewed, never CI-blessed; a regen run rewrites and then FAILS by
design — never read as a pass; never a whole-corpus sweep; never a
hand-edited PNG or sidecar):

1. Save the committed artefacts aside first (`git show HEAD:<path> >
   /var/tmp/…`).
2. Regenerate ONLY the named goldens (two commands, through the gate):
   ```sh
   scripts/memory-gate.sh env CARGO_TARGET_DIR=/var/tmp/taskboard-target/fix-ui-board-nav-rail-inset \
     TASKBOARD_REGEN_GOLDENS=1 cargo nextest run -p taskboard-ui-slint \
     --test journey_suites the_board_goldens_hold_across_the_scale_breakpoint_matrix \
     the_board_light_compact_golden_holds
   scripts/memory-gate.sh env CARGO_TARGET_DIR=/var/tmp/taskboard-target/fix-ui-board-nav-rail-inset \
     TASKBOARD_REGEN_GOLDENS=1 cargo nextest run -p taskboard-ui-slint \
     --test atlas_suites the_board_atlas_cells_hold_across_the_primary_matrix
   ```
3. Region review (PIL scan): the ONLY diffs are the §7 band moves in the
   four PNGs; the two sidecars differ only in the compact-leg rows'
   x/w and the `capture` date. ANY other artefact changing: STOP.
4. **Analyzer oracle** — before-counts recorded on THIS tree this
   session (`python3 scripts/layout_review.py
   crates/taskboard-ui-slint/tests/goldens --geometry --out
   /var/tmp/tb-1910-findings.toml`): **111 goldens, 2939 findings;
   C1 33 (six of them the §1 table's compact-cell runs — four
   host-edge + two thumb); G3 3.** After the change + regeneration:
   **the six compact-cell runs GONE (C1 33 → 27); no new C1 run
   anywhere; no new fix-now; G3 unchanged at 3** (the task-view/today
   overflows are other surfaces, §11). A surviving board-cell edge run,
   or a new run at any window edge, is a STOP. `--self-test` stays
   green.
5. Findings bookkeeping — nothing to update: the analyzer is
   advisory-only (`layout_review.py:5-9`); the PR body carries the
   counts.

## 8. UX journey law + gate baseline

- The owning accepted plan:
  `.artifacts/plans/2026-11-14-board-stack-management-ux-plan.md` — §2's
  `board.select` row (the compact switcher is board.select's compact
  mount), R-1 (the board entity renders only in the board-bar/switcher
  region), R-3/R-5 (stack columns/count display render only on board
  columns). The operator ruling on record: `#1910`, 2026-12-13. This
  chunk adds no verb, badge, view, or setting (existing mounts inset) —
  no new journey plan, no new rows, and the new pins are descriptively
  named (no `us*` nominations).
- **Gate baseline on the UNCHANGED tree (this session):**
  `bash scripts/ux-coverage.sh
  .artifacts/plans/2026-11-14-board-stack-management-ux-plan.md --gate`
  → exit 1, `checks: 86, FOUND: 45, MISSING: 13, AMBIGUOUS: 27,
  BOUND: 1, INVENTORY-MISS: 0, WAIVED: 0, UNNOMINATED: 0`.
  The MISSING/AMBIGUOUS rows are the plan's PRE-EXISTING drift on
  `main` (generic `US-n/S-k` journey-token nominations that the grown
  journey corpus made ambiguous — the `#2063` drift class; filed as a
  backlog issue this session, §10). **The stage-2/3 baseline is
  no-regress: the counts must be IDENTICAL** — any new MISSING,
  AMBIGUOUS, INVENTORY-MISS or UNNOMINATED row is a STOP (this chunk
  adds no nominations, so it cannot legitimately move the counts). The
  gate is never CI. The PR is merge-held for the operator's render
  review (§12) regardless of the gate's pre-existing exit.

## 9. Gates

Identical to the house block (AGENTS §10), restated verbatim in the
stage prompts' DISCIPLINE. Pre-commit hooks run automatically; never
`--no-verify`. The full suite ONLY as
`scripts/run-quality-gates.sh cargo nextest run --workspace`
(background + poll; flock-safe). No coverage trio locally. Never
`cargo mutants` (no runs; the accept-list has no pins in this change's
paths, §2 — and mutations are dedicated-work-only, AGENTS §10).
`scripts/layout_review.py` and `scripts/ux-coverage.sh` are script
tools — they never need cargo or the gate.

## 10. Risks — the invariants that could silently break

- **Corpus drift**: exactly four PNGs + two sidecars may change (§7).
  ANY other artefact diff is a STOP.
- **The min-content floor** (§4): the leg's min-width rises 24
  design-logical; extremely long stack titles overflow 24 px sooner at
  the 480 floor. Accepted; no golden exercises it.
- **The baseline hairline shortens** (§3): the compact bar's 1 px
  `Theme.hairline-width` rule stops 12 px short of each edge while the
  regular leg's stays full-bleed. Cosmetic, recorded for the render
  review (§12); if the operator wants it full-bleed, the fix is moving
  `baseline` out of the padded slot — its own decision, not this chunk's.
- **Advisory churn on the two re-baselined cells** (§4/§7 step 4): A1/G2
  accept-as-legacy rows may re-cluster — expected; the STOP rule is
  edge runs and fix-now only.
- **The probe's Responsive push**: the probe pushes the global directly
  (the `timers_row` idiom) — it does NOT exercise
  `breakpoint_for_width`. That mapping already has its own unit +
  proptest coverage (`responsive.rs:54-96`); this suite adds none.
- **Binding cycles**: the padding reads a constant token — no new
  dependencies.

## 11. Explicit non-goals

- The REGULAR leg's board-bar tab strip flush at x=0
  (`board-1.0-1000` sidecar: `BoardBar::tab` "dev" x=0 y=64 w=160; the
  analyzer's thumb run x=0 y=68 h=4 this session) — owned by `#1932`'s
  in-flight board-bar plan (§3.2 on local branch
  `fix/ui-board-bar-edge-clips`); this session's evidence posted on
  `#1932`.
- The three G3 findings (`task-view-2.0-900`,
  `task-view-2.0-1500-900`, `today-2.0-1500`) — other surfaces.
- The bar dropdown field's own 4 px inset (`board-bar.slint:180`) —
  preserved as-is inside the inset slot.
- The `#1359` centralized scrollbar, any law-doc edit, any analyzer
  change, any UX-plan edit, no mockup sheet (the verdict is PLANNED —
  the inset value is law, not a judgement call).

## 12. Render review — what the operator sees (the PR's merge-hold note)

Four compact board cells change; every other pixel in the corpus is
identical. In each: the stack-switcher segment ("c"), the task card
row, the add-task ghost and the board-bar dropdown field pull one
`space-3` (12 design-logical px; 6 window px at 0.5, 36 at 3.0) inside
both window edges, matching the gutter the regular board's columns have
had since `#2052`. The bar's baseline hairline shortens to match (§10).
The dark cells (`board-0.5-600`, `board-1.0-600`, `board-3.0-600`) and
the light twin (`board-light-0.5-600`) show the same move. GitHub
renders the PNG diffs; the operator reviews the four images before
merge (merge-held).

## 13. Stage-2 prompt (paste-ready)

```text
You are the stage-2 IMPLEMENTATION agent for #1910 ("board nav rail sits
flush against the window edge", branch fix/ui-board-nav-rail-inset) in
the taskboard repo. Worktree:
/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-ui-board-nav-rail-inset
(recreate it on that branch if missing — never `git worktree add <path>
main`; if the branch's PR already landed, work `<branch>-v2` off the
fetched origin/main per AGENTS §8). Run scripts/worktree-doctor.sh from
the main checkout /home/viktoria/src/taskboard first; nonzero exit = a
resource floor is breached: STOP and report.

1. Read AGENTS.md, the stage-1 plan
   .artifacts/plans/2026-12-20-board-nav-rail-inset-plan.md (binding:
   §D the decided fix, §3 the diff shape, §5 the task order, §6 the
   test catalogue, §7 the golden ledger + regen protocol, §8 the UX
   gate baseline), and the cited anchors.
2. TDD: write the probe suite EXACTLY per §6
   (tests/board_compact_inset_probe.slint +
   tests/probes/board_compact_inset_probe_tests.rs — the real
   BoardLayout, the Responsive/Theme global pushes, typed length
   asserts only, no text/pixel oracles, no tokio::time::sleep),
   demonstrate RED with the plan's command, THEN apply §3's one hunk
   (padding-left/right Theme.space-3 + the law comment on the compact
   leg, board-layout.slint:966-967 — NOTHING else in any production
   file; a Rust diff beyond the new probe suite is a STOP), then GREEN.
3. Regenerate the goldens EXACTLY per §7's protocol — the two named
   commands, the six-artefact ledger (4 PNG + 2 sidecars), region
   review, and the analyzer oracle (the six compact-cell edge runs
   gone, no new C1 run, no new fix-now, G3 unchanged at 3). Fix +
   golden re-baselines land in the SAME single commit
   (`fix(ui): the board compact leg insets both window edges by one
   space-3 (#1910)`). NEVER hand-edit a golden or a sidecar;
   TASKBOARD_REGEN_GOLDENS=1 only over the named tests, through the
   memory gate; any golden OUTSIDE the ledger changing is a STOP.
4. Long-command discipline (binding): every cargo invocation routes
   through scripts/memory-gate.sh <command> run from inside the
   worktree — never a bare cargo; anything expected over ~3 minutes
   runs in the background with useful work between polls; the coverage
   trio NEVER runs locally; never cargo mutants. The full suite is the
   dispatcher's; your gate is the pre-commit hooks plus
   scripts/run-quality-gates.sh cargo nextest run --workspace
   (flock-safe; background + poll; if the lock is contended past ~10
   minutes with no useful work left, commit all landed work and report
   "gate deferred: lock held by <holder>" — scripts/run-quality-gates.sh
   --status names the holder).
5. UX gate self-check: bash scripts/ux-coverage.sh
   .artifacts/plans/2026-11-14-board-stack-management-ux-plan.md --gate
   must reproduce §8's baseline counts EXACTLY (checks 86, FOUND 45,
   MISSING 13, AMBIGUOUS 27, BOUND 1 — the pre-existing main drift;
   no-regress). The gate is never CI.
6. Commit hygiene: every commit standalone (rebase-merge hygiene), no
   duplicate-subject fixups. No push, no PR — shipping is stage 3's
   last task. Never push to or merge main.
7. Backlog issues: open/comment on `backlog:` GitHub issues
   autonomously for any out-of-scope finding (AGENTS §7 standing
   authorization) — "no push" never means "no issues"; list the numbers
   in your report.

Report: RED/GREEN evidence, per-gate results, the analyzer
before/after, the ledger check, any deviation and why.
```

## 14. Stage-3 prompt (paste-ready)

```text
You are the stage-3 REVIEW agent for #1910 (branch
fix/ui-board-nav-rail-inset). Worktree:
/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-ui-board-nav-rail-inset.

1. Read AGENTS.md, the stage-1 plan
   .artifacts/plans/2026-12-20-board-nav-rail-inset-plan.md (§4 laws
   interplay, §6 tests, §7 ledger, §8 UX baseline, §12 render-review
   content), then BEGIN by rebasing: git fetch origin --prune; rebase
   the branch onto origin/main (AGENTS §8 rebase dance — drop
   already-merged duplicates; resolve only real conflicts); push
   --force-with-lease if history was rewritten.
2. Review the full branch diff (git diff origin/main...HEAD):
   functional focus — (a) the diff shape: ONLY the compact-leg padding
   hunk in board-layout.slint + the new probe suite + the six ledger
   artefacts; any other production diff is a finding; (b) the pins are
   typed geometry (no text/pixel oracles), both scale arms present, no
   weakened test anywhere; (c) the sidecars' rect deltas match §7's
   table (never hand-edited — the regen pass owns them); (d) the four
   PNGs' diffs are the §7 band moves only.
3. Code-quality mandate: naming, comment discipline (constraints, not
   narration), no dead code or speculative generality, test quality per
   AGENTS §5; the crate-role boundaries of AGENTS §2 are the SRP line;
   a single level of abstraction per function body. Findings are fixed
   on the branch (amend/reword — no duplicate-subject fixups).
4. Re-run the gates yourself: the pre-commit hooks run automatically;
   scripts/run-quality-gates.sh cargo nextest run --workspace
   (background + poll; if contended past ~10 minutes with no useful
   work left, commit and report "gate deferred: lock held by <holder>").
   Every cargo invocation through scripts/memory-gate.sh; the coverage
   trio NEVER runs locally; never cargo mutants. Re-run the analyzer
   oracle (§7 step 4's after-state) and the UX gate (§8's exact counts).
5. Ship — your scope ENDS at PR-open: push the branch, open the PR to
   main with gh (body carries §5 item 3's content + §12's render-review
   note; the PR is merge-held for the operator's render review), and
   report the URL. The DISPATCHER owns gh pr checks --watch, the
   mergeStateStatus CLEAN verification, teardown, and at-merge issue
   closures — you do NOT watch CI.
6. Backlog issues: open/comment on `backlog:` GitHub issues
   autonomously for any out-of-scope finding (AGENTS §7 standing
   authorization); list the numbers in your report.

Report: verdict, findings (functional + mandate), what you fixed, PR
URL, worktree status. Never merge; never touch main.
```
