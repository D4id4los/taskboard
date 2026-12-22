# Plan: the task view's rule list stays inside the window at base-scale 2.0 (#1884)

- **Date**: 2026-12-21
- **Kind**: chunk plan — one branch (`fix/task-view-rule-list-overflow-2026-12-21`),
  one PR, three stages (this plan → implementation → review), for the
  layout half of #1884.
- **Issue**: https://github.com/D4id4los/taskboard/issues/1884 (labels
  `backlog, bug, ui, p2, effort:medium, scope:existing` — unchanged).
- **Origin**: the atlas analyzer-geometry chunk's G3 invariant
  (`.artifacts/plans/2026-12-13-atlas-analyzer-geometry-plan.md` D10,
  landed in `scripts/layout_review.py:1364-1403`); the #1504 outer
  page scroll and its probe; the #1310/#373 today-section cap law;
  the MultiLineEditor viewport law.
- **Merge class correction**: the dispatch assumed golden-changing
  (merge-HELD). The recommended fix below is **PNG-byte-identical by
  construction** — the fold cut at the two defect cells does not move;
  only two geometry sidecars change. Not render-held. If the operator
  rules for the pixel-changing alternative (§8 option 2), the chunk is
  re-planned and becomes merge-HELD with the before/after image
  protocol this plan already carries (§6).
  **Amended 2026-12-22** (the dispatcher ruling under the operator's
  "proceed"): the landed chunk re-records **15 geometry sidecars** (the
  original "two sidecars" account was stale — named elements surface in
  every atlas sidecar of every cell that renders the task view), still
  **zero .png** — so the merge class is **HELD for the operator** after
  all (§5.3, §6, §13).

## 1. Recorded reality (all numbers measured in this worktree at
`origin/main` = `9fd15b466`; file:line read, oracle rows from an actual
run)

### 1.1 The defect, typed

`python3 -B scripts/layout_review.py crates/taskboard-ui-slint/tests/goldens
--geometry` today prints `analyzed 111 goldens: 2921 findings` with
`G3: 3`. The three G3 rows (regions clipped to the window):

| golden | metric |
|---|---|
| `task-view-2.0-900` | `'TaskView::rule-list' rect overflows the window — bottom by 38.0 window px (19.0 design-logical)` |
| `task-view-2.0-1500-900` | `'TaskView::rule-list' rect overflows the window — bottom by 38.0 window px (19.0 design-logical)` |
| `today-2.0-1500` | `'TodayView::grid' rect overflows the window — bottom by 10.0 window px (5.0 design-logical)` |

The issue's today figure (`y+r = 902`, 2 px) is **stale**: the
committed sidecar (capture `2026-12-14`) reads `y = 451, h = 459 →
end 910`. Measured and reported to the issue (§10).

### 1.2 The rule-list cells, from the sidecars

`task-view-2.0-900` (window 1000×900 physical, base-scale 2.0, logical
500×450): toolbar 0..128, `AppWindow::status` 854..900, `TaskView`
128..854 (h=726), `TaskView::rule-list` y=778 h=160 → **938**; the
preset chips (`RuleList::preset-chip`) 808..874; the clear-all row and
the rest of the body are entirely below the viewport floor (854) and
therefore absent from the sidecar (the dump walk visits visible items
only — `tests/support/atlas_dump.rs:469-477`).

The same anatomy at every scale, rule-list bottom in physical px:
197+41=238 (0.5), 389+80=469 (1.0), 584+120=704 (1.5), 778+160=938
(2.0). Divided by scale the bottom sits at **469 design-logical px
from the window top at every scale** (469.33 at 1.5 — one rounding
hair) — the content stack is scale-invariant design px, while the
capture matrix pins the window at 900 *physical* px at every scale
(`tests/atlas/primary.rs:128-151`), i.e. 450 design px at 2.0. 469 >
450: the overhang is exactly 19 design-logical px. At 1.0 (900 design)
and 1.5 (600 design) the same stack fits — **no rounding difference;
pure geometry**. 900 physical at 2.0 is a legal window:
`min-height: 400px * Theme.base-scale` (`ui/app-window.slint:208`) →
800 physical ≤ 900.

### 1.3 The sum, from the source

`TaskView` mounts between toolbar and status bar in the window's
`VerticalLayout` (`ui/app-window.slint:776`, view mount `:1070`, status
`:1197`). The view root's content column
(`ui/views/task-view.slint:600-619`) is `page := Flickable` >
`content := VerticalLayout` (padding `Theme.space-2` legs, spacing
`Theme.space-3`; tokens `ui/theme.slint:93-94`: space-2 = 8px·scale,
space-3 = 12px·scale). Rows above the rule list, all stretch-0
content-height (`task-view.slint`): task-header-row `:1084`,
metadata-row, priority-row, effort-row `:1728` area, labels block,
add-repeat button `:1700`, tracked-row `:1728` block — at 2.0 they
sum 626 physical px (16 pad-top + 466 rows + 6×24 gaps) to the
rule-list's top offset 650; the rule-list instantiation is
`task-view.slint:1795` (`rule-list := RuleList`, `if (!is-habit)`-mounted),
the composition `ui/compositions/rule-list.slint:37` — a plain
`VerticalLayout` (caption `:93`, hint `:99`, muted row `:109`, rule
rows `:125`, presets row `:185`, error caption `:231`, clear-all row
`:242`). In the fixture (a rule-less task) it measures 160 physical =
caption 30 + presets row 66 + clear row 64.

### 1.4 Root cause, in one paragraph

The #1504 outer page scroll (`page := Flickable`, landed by
`.artifacts/plans/2026-11-28-ui-clip-fix-waves-plan.md` D2(a)) sizes
its content at `max(content-preferred, viewport)` — a Flickable
**never runs a deficit**: at every fit the whole column lays out at
its full preferred height and the viewport scrolls. At base-scale 2.0
the matrix window is 450 design px tall while the preferred stack to
the rule-list's bottom is 469 design px (§1.2), so the rule-list
(a stretch-0, content-sized `VerticalLayout` with no height cap, no
clip, and no inner viewport — `rule-list.slint:37`) renders whole and
its rect crosses the window bottom by 38 physical = 19 design px; the
page Flickable clips the *paint* at 854 (the PNG shows the preset
chips cut mid-glyph at the card's bottom edge) and scrolls 124 px to
reveal the rest — with no scroll affordance anywhere (a bare
Flickable has no scrollbar; the #1504 journey amendment accepted
scroll-without-affordance for the page). Nothing about rounding: the
identical design-px stack fits at 1.0/1.5 because those windows are
900/600 design px tall.

### 1.5 Why the alternatives fail (measured, not assumed)

- **(b) reduce a fixed height/token**: the stack is scale-invariant
  design px (§1.2); the needed 19 design px exist in no single token —
  they are the surplus of *all* fixed rows over a 450-design window.
  Any scaled constant cap (`k·base-scale`) either caps at 1.0 too
  (preferred there is 80 design px) or misses the 2.0 target (61
  design px of remaining space) — no constant satisfies both.
- **(c) let the content scale**: content already scales with
  base-scale; the window height is the fixture's constant. Raising the
  app `min-height` to make 450-design windows illegal would game the
  oracle and break real small-window use. Rejected.
- **(a-lite) declarative `vertical-stretch`/`max-height` alone**: a
  Flickable content column *never shrinks a child* — the content box
  grows to the preferred sum and scrolls (that is why the rule-list
  renders at full 160 today despite the stretch-1 description below
  it). Any fix that binds the rule-list's height must therefore bind
  it out of the layout graph — the #1310-recorded facts-channel
  decoupling (`today-view.slint:243-296`, the recorded binding-loop
  and convergence traps), not a declarative stretch.

### 1.6 The house's own answers to "content taller than the window"

- **Page level**: the outer page Flickable (task view #1504; today
  `today-view.slint:678-682` "The sections scroll: a long day never
  pushes the chrome around").
- **List level**: `TodaySectionBlock` (`today-view.slint:243-296`) —
  content-sized while fitting, capped at `page-cap`
  (viewport-height − 2·space-3) with `clip: true` and an internal
  ListView when overflowing. The position-derivative data leaves the
  layout graph through the `TodayClipFacts` adapter seam.
- **In-view twin, inside this very surface**: `MultiLineEditor`
  (`ui/widgets/multi-line-editor.slint`) — the description's viewport:
  `clip: true` (`:130`), a token floor `min-height: 3 * line-height +
  2 * Theme.space-2` (`:132`), the Flickable law
  `content-height: max(self.height, view-text.preferred-height)`
  (`:171`), and a two-way thumb (D-MLE-3, `:113-120`) — the house's
  scroll-affordance grammar for a bounded viewport.

The rule-list is the one unbounded row collection in the workspace
with **no** viewport: a task with enough rules overflows the window at
*any* scale today (the 2.0 preset-row cells merely exposed it with a
rule-less fixture). That latent defect is in scope here and dies with
the same fix.

### 1.7 Oracle status

Chunk 4 of the atlas (#1411) **has landed**: `detect_g3` lives at
`scripts/layout_review.py:1364-1403` (graded `fix-later`, docstring
names #1884 as the live case). No Rust test pins the 938 geometry.
The probes that DO pin this surface and must be respected:

- `tests/probes/task_detail_fit_probe_tests.rs` — `the_page_scroll_affordance_tracks_the_content_demand`
  (tight arm: 12 seeded rule rows at 1.5×667×600 logical,
  `page-content-height − page-height ≥ 100`) and
  `the_description_section_stops_at_its_content_at_a_loose_fit`.
  **The tight arm's oracle migrates** under this fix (§4 T3): the
  demand the 12 rows create moves from the page into the rule-list's
  inner viewport, so the page-level read flips to ~0 while the list's
  own demand stays ≥ 100. Same intent, new locus — not a weakening;
  the probe's own docstring calls the pair "the typed discriminator".
- `tests/probes/gating_mount_probe_tests.rs:274` — `TaskView::rule-list`
  must mount exactly once; the instantiation id stays.
- `tests/inventory/widget_policy_inventory.rs:120` — pins
  `compositions/rule-list.slint` × `TouchArea {` × exactly 1 (the row
  press ladder). The fix adds no TouchArea.
- `tests/journeys/reminders_menus_and_palette_journeys.rs:191` — the
  rule-list journey leg (preset add, custom add, remove, unmute,
  jump-to-due). Elements keep their ids and positions at every
  fitting cell; clicks stay hit-testable.

## 2. The fix (binding decisions)

**D1 — the rule-list becomes a bounded, clipped, internally-scrolling
viewport** (the MultiLineEditor viewport class applied to the
composition), with the height bound through a facts channel so the
realized rect can never cross the window bottom:

1. `ui/compositions/rule-list.slint`: the root stays a
   `VerticalLayout` (the `RuleList` type name and the
   `TaskView::rule-list` id survive — the gating-mount probe reads
   them). The caption stays fixed at the top; everything after it
   (hint, muted row, rule rows, presets row, error caption, clear
   row) moves into `body-viewport := Flickable` with
   `clip: true` and the editor's content law
   `content-height: max(self.height, body.preferred-height)`
   (`multi-line-editor.slint:171` is the cited spelling).
2. The composition's height binds
   `height: max(floor, min(demand, cap))` where:
   - `demand` = caption height + the body's preferred height (a
     downward read — parent-from-child, no cycle; the
     `view-text.preferred-height` precedent),
   - `floor` = caption height + the presets row's preferred height
     (the body's one always-mounted row — the
     `3 * line-height` floor's analog; token-derived fallback if the
     layout's `preferred-height` read needs a different spelling),
   - `cap` = the page viewport's remaining height below the list's
     top, delivered by a facts channel (D2), never read from the
     layout graph.
3. `ui/views/task-view.slint`: a new view-local facts global (the
   `HabitCaptionFacts` pattern, `task-view.slint:56-63` — declared in
   the view file, exported for the probe) carrying
   `page-height` and `list-top` (the wrapper's realized window-absolute
   top). The pushes are the #954 AnchorMirror init/changed idiom this
   file already uses six times (e.g. `:2012-2029`); `init` covers the
   first frame, `changed` the resizes. `cap` is computed in the
   binding from the two globals — pure arithmetic, no adapter code.
   Convergence is trivial by construction: the rows above the list are
   stretch-0 fixed content, so `list-top` does not depend on the
   list's own height (the oscillation class the today sections hit —
   `today-view.slint:247-264` — does not exist here); record this
   argument in the global's comment.
4. No thumb, no scrollbar, no new visible affordance: the fold cut and
   every painted pixel at the two defect cells stay byte-identical
   (§6). The body scrolls by wheel/drag exactly like the page does
   today. An affordance (the D-MLE-3 thumb) is a visible design change
   — §8 option 2 territory, not this chunk.
5. The page Flickable, the padding legs, the description-section
   (still stretch-1, the loose-fit absorber), and every other row are
   untouched.

**D2 — why the facts channel is mandatory** (recorded, §1.5): a
Flickable content column lays out at preferred, so a declarative
`max-height`/stretch spelling either does nothing (max ≥ preferred) or
changes 1.0 (max < preferred). The `height:` binding must read a value
that left the layout graph — exactly the #1310/#592 decoupling record
(`today-view.slint:247-264`). The position-derivative data (list-top)
is stable here, so the plain changed-edge push suffices; the
adapter-computed `TodayClipFacts` callback is the heavier twin, not
required.

**D3 — expected behaviour after the fix** (the operator's "what you
should see"): at `task-view-2.0-900`/`-1500-900` the visible render is
**unchanged** (the chips still cut at the card's bottom edge, the
status bar below); the rule-list's *typed* rect now ends at 874
physical (floor-bound: caption 30 + presets row 66) — inside the
window; the page no longer scrolls at these cells (the content fits
the viewport; the list's inner viewport owns the remaining 64 px of
body); wheel/drag over the list reveals the clear-all row. At every
fitting cell (all 1.0/1.5/0.5 goldens) nothing changes at all — the
binding yields `min(demand, cap) = demand = preferred`. A many-rule
task at any scale now caps the list and scrolls its rows internally
instead of pushing the page taller — the latent §1.6 defect dies.

**D4 — the today grid does NOT ride along.** Same *mechanism*
(scale-invariant content vs the pinned-900 window, fold cut, tail rect
crosses) but a different remedy: the grid's columns are stacks of
already-capped sections; clearing its finding requires re-capping the
sections at the *remaining* viewport (251 physical at that cell)
instead of `page-cap`, which rewrites the #1436 journey-planned
two-column height law to hide section tails that are today
page-scroll-reachable. That is a design change to a journey-planned
surface, not a sibling one-liner. Filed as its own issue (§10); after
this chunk the corpus oracle reads **G3: 1** (the grid row only).

**D5 — journey-plan amendment, no new journey plan** (the
clip-fix-waves D5 precedent): the fix adds no verb/badge/view/setting;
the actability change (oversized rule-list bodies scroll inside the
list instead of pushing the page; the page stops scrolling at the two
2.0 cells) amends the owning journey lineage
(`.artifacts/plans/2026-11-25-ui-small-inventory-plan.md` group C).
Stage 2 appends verbatim:

> R-x (2026-12-21, #1884): the task detail's rule list gains the
> workspace's bounded-viewport law (MultiLineEditor viewport class):
> content-sized while fitting, floor-and-cap bound with an internal
> scroll when the window is tighter than the body. New affordance
> locus: an oversized rule list scrolls within the list (wheel/drag);
> the detail page itself stops scrolling when only the rule body
> overflows. Journey impact: no story step changes — the rule verbs,
> presets, clear-all and unmute are untouched; S-steps asserting
> below-fold rule content assert scroll-then-visible within the list.
> Coverage: no W-row changes; the migrated fit-probe arm is the wiring
> evidence.

No `scripts/ux-coverage.sh --gate` run: this chunk plan carries no UX
journey section (same shape as the clip-fix-waves plan; the gate is
for journey-section plans).

## 3. Chunk list

One chunk. Deliverable: the composition viewport + the facts channel +
the migrated probe arm + the two regenerated sidecars + the corpus
oracle at G3:1, all green, PR opened. Estimated: one focused UI chunk
(two .slint files, one probe file, two sidecars).

## 4. TDD order (name every test; never weaken one)

- **T1 (red, structural)**: extend `tests/probes/task_detail_fit_probe_tests.rs`
  with `the_rule_list_stays_inside_the_window_at_the_tight_cell` —
  mount the existing fixture at the 2.0 matrix's logical size
  (500×450, base-scale 2.0, the fixture's rule-less model), read new
  typed seams (T2) and assert `rule-list-bottom ≤ window-height`
  (typed geometry, no pixel/text oracles). RED on main: the realized
  bottom is 938 physical. This is the chunk's pin — the geometry side
  the corpus oracle reports, pinned in-suite.
- **T2 (seams)**: expose on `TaskView` (the probe-catalogue rule, the
  `detail-page-height` precedent at `task-view.slint:544-545`):
  `rule-list-height` and `rule-list-content-height` (the inner
  viewport's content extent), re-exposed window-side in
  `tests/task_detail_fit_probe.slint` beside `:31-33`.
- **T3 (migration, same intent)**: rewrite
  `the_page_scroll_affordance_tracks_the_content_demand`'s tight arm
  to assert the demand at its new locus:
  `rule-list-content-height − rule-list-height ≥ 100` (the same
  metric-robust floor; the 12-row seed stays; the docstring's
  fixture-robustness note carries over). The loose arm
  (`the_description_section_stops_at_its_content_at_a_loose_fit`)
  is untouched and must stay green unchanged. The tight arm's
  docstring records the migration reason and cites this plan.
- **T4 (regression guard, existing)**: the gating-mount probe, the
  widget-policy inventory pin, and the rule-list journey leg must pass
  UNCHANGED (§1.7) — run them explicitly before the atlas capture.
- **T5 (goldens)**: regenerate ONLY through the documented capture
  path (§7 commands); the comparator + `git status` prove the PNG
  account (§6).

## 5. Measurement protocol (what the implementer pastes verbatim into
the commit body)

1. Oracle before (on `origin/main`, run first):
   `python3 -B scripts/layout_review.py crates/taskboard-ui-slint/tests/goldens --geometry`
   → `analyzed 111 goldens: 2921 findings` / `G3: 3`, plus the three
   metric rows from §1.1.
2. Oracle after (same command) → `G3: 1`, only the
   `today-2.0-1500` `'TodayView::grid' … bottom by 10.0` row remains.
3. Golden account (AMENDED 2026-12-22 — the original "exactly the two
   task-view-2.0-* sidecars" text was stale: the fix names elements
   (`caption-text`, `body-viewport`, `presets-row`) whose id-carrying
   rows surface in every atlas sidecar of every cell that renders the
   task view): `git status --short` after the regen shows **15
   geometry sidecars, zero `.png` entries** — the 14 task-view cells
   plus `track-entries-form-1.0-1000` (the surfaces cell renders the
   task view beneath its form). The two 2.0 cells change the
   `TaskView::rule-list` row `h = 160.000 → 96.000`, end
   `938.000 → 874.000`; every changed cell re-ids the anonymous
   "Reminders" caption row as `RuleList::caption-text` at an identical
   rect and gains `RuleList::body-viewport` (+ `RuleList::presets-row`
   except at the 2.0 cells, where the page viewport's fold prunes it);
   all 15 carry `capture = "2026-12-22"`. Per-cell deltas: §6.
4. Gate summaries (§7) verbatim.

## 6. Golden account (measured, per-cell; AMENDED 2026-12-22 — the
landed account, re-verified by stage-3 review; ruling note in §5.3)

Cells containing the task view: 14 (`tests/atlas/primary.rs:128-151`)
plus `track-entries-form-1.0-1000` (the surfaces cell renders the task
view beneath its form — missed by this plan's original account, caught
by the dispatcher's verification run).
- **Rect change (2)**: `task-view-2.0-900`, `task-view-2.0-1500-900` —
  the `TaskView::rule-list` row `h 160.000 → 96.000`, end
  `938.000 → 874.000` (floor-bound: caption 30 + presets row 66); the
  cells' PNGs byte-identical (the fold cut at 854 is untouched: the
  chips paint 808..854-visible before and after; the floor-bound rect
  ends at 874, below which nothing paints in either state because the
  page Flickable already clipped at 854). The anonymous "Reminders"
  caption row re-ids as `RuleList::caption-text` at the identical rect;
  `RuleList::body-viewport` (Flickable, 808..874) joins;
  `RuleList::presets-row` does not surface there (the page viewport's
  fold prunes it). +18/−10 each.
- **Rects unchanged (12 fitting task-view cells, 0.5/1.0/1.5 tiers)**:
  at those scales the binding yields `min(demand, cap) = demand` (cap ≥
  demand everywhere: remaining space ≥ 282 physical at the tightest,
  1.5-900) so the realized rect equals today's preferred rect; the
  700-height row exists only at 0.5/1.0 where space is larger still.
  The same caption re-id at an identical rect;
  `RuleList::body-viewport` and `RuleList::presets-row` join.
  +25/−9 each.
- **track-entries-form-1.0-1000**: rects unchanged; the caption re-id
  at the identical rect; `RuleList::body-viewport` and
  `RuleList::presets-row` join. +25/−9.
- **Zero .png changes (comparator byte-identity); the manifest
  unchanged.** The named ids are unavoidable: the floor/demand/cap law
  reads `caption-text.preferred-height`, `body.preferred-height`,
  `presets-row.preferred-height`, and `body-viewport.content-height`,
  and id-carrying elements surface in the atlas walk at every cell that
  renders the task view.
- **All other goldens byte-identical**: the corpus oracle's other
  findings are count-identical before/after (3086 → 3084: exactly the
  two G3 `TaskView::rule-list` rows gone).

## 7. Exact gate commands (the worktree; every cargo invocation through
the wrappers; the coverage trio is CI's, never local)

```sh
cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-task-view-rule-list-overflow-2026-12-21
# fast inner loop (one binary, named tests):
scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test probe_composition \
  -E 'test(the_rule_list_stays_inside_the_window_at_the_tight_cell) | test(the_page_scroll_affordance_tracks_the_content_demand) | test(the_description_section_stops_at_its_content_at_a_loose_fit)'
# regression guards (binary selectors separate, name filters in one -E):
scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test probe_composition \
  -E 'test(us84_s1_habit_variant_unmounts_all_seven_task_rows_and_hidden_nudge_preview)'
scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test journey_suites \
  -E 'test(the_rule_list_journeys_reach_the_boundary)'
# the golden capture job + regen (heavy: through the flock wrapper):
scripts/run-quality-gates.sh env TASKBOARD_REGEN_GOLDENS=1 \
  cargo nextest run -p taskboard-ui-slint --test atlas_suites \
  -E 'test(the_task_view_atlas_cells_hold_across_the_scale_width_height_matrix)'
# corpus oracle (python — no gate):
python3 -B scripts/layout_review.py crates/taskboard-ui-slint/tests/goldens --geometry
# full handoff sequence:
scripts/run-quality-gates.sh
```

(The regen pass owns the two sidecars; never hand-edit a
`geometry.toml`. `TASKBOARD_REGEN_GOLDENS=1` is the documented capture
path — `tests/atlas/common.rs:281-282`.)

## 8. Needs a ruling

One question; the chunk as specced proceeds on the recommendation if
the dispatcher accepts it.

1. **(Recommended) The typed fix as specced (§2)** — zero pixel
   change; the corpus oracle drops to G3:1; the latent unbounded-list
   overflow dies at every scale; the render review is a non-event
   (PNGs byte-identical). The visible defect (chips cut at the card
   edge until scrolled) remains exactly as the #1504 journey amendment
   accepted for the page — now scoped to the list.
2. **A visible scroll affordance / compact regime** — the D-MLE-3
   thumb on the rule-list viewport, and/or a compact task-detail row
   regime at tight viewports (Responsive breakpoint). Genuinely
   user-visible improvement at 2.0; a GUI design question → requires
   the HTML mockup sheet (`.artifacts/templates/mockup-sheet.html`,
   `python3 scripts/mockup-tokens.py --html`) and an accepted UX round
   BEFORE a dispatch plan chunks it; golden-changing → merge-HELD.
   Not this chunk.
3. **Analyzer-side exemption** — teach G3 the viewport fold (exempt
   rects inside a scrollable page viewport). No layout change;
   #1884's two task-view rows would re-grade accept-as-legacy. Only
   if the operator prefers the scroll posture declared
   correct-by-ruling; leaves the latent unbounded-list defect alive.

## 9. Risk register

- **1.0 regression (the binding mis-spelled)**: if any fitting cell's
  PNG or sidecar drifts, the binding is wrong — the comparator catches
  it (§5.3); do NOT re-baseline a drifted fitting golden; fix the
  spelling. The dangerous spellings are max-height-on-root (caps 1.0)
  and any layout-graph read of `self.y` (the recorded binding loop,
  `today-view.slint:252-257`).
- **First-frame convergence**: the facts globals default so the first
  frame binds at the floor; the mirrors' init edges + the atlas
  `Trivial` settle + `advance_probe_clock(0)` cover it. The recorded
  "changed-edge stopped re-firing" trap (`today-view.slint:257-259`)
  is why the init leg is mandatory. If the probe flakes on frame
  order, advance the probe clock and re-read — never sleep.
- **The status-bar band**: the floor-bound rect (874) reaches into the
  854..900 band the status bar owns. The paint is Flickable-clipped at
  854 (invisible; the status bar paints over in z-order), G3's
  boundary is the window (900) — clean. Record the argument in the
  composition's comment so stage 3 does not re-litigate it.
- **Residual, out of corpus**: at the legal minimum window
  (400·scale design px) with the full task anatomy, even the
  floor-bound rect crosses (list-top 389 + floor 48 = 437 design px
  vs 400). No matrix cell samples it (shortest task-view cell: 700
  physical at 1.0 = 700 design px). Recorded here, not fixed — the
  cure is §8 option 2's compact regime.
- **The walk stops inside the viewport**: preset chips carry
  ActivationStops (stop-id 90+i, `rule-list.slint:203`); the
  non-virtualized Flickable keeps every child mounted and
  hit-testable (the MultiLineEditor precedent — never a ListView
  here; virtualization would drop off-window stops from the a11y
  walk).
- **Accept-list**: `grep -c 'taskboard-ui-slint/src'
  scripts/mutation-accepted.txt` = 78 rows, all
  `src/presentation.rs` text-producing constants (verified). The chunk
  touches only `.slint` + test files → **0 rows in scope**; the
  accept list is never edited in this chunk; no mutants runs (AGENTS
  §10: mutations only in dedicated mutation work).

## 10. Out-of-scope findings filed

- The `today-2.0-1500` grid overhang (measured 10.0 window px / 5.0
  design-logical, not the issue's 2 px): filed as its own `backlog:`
  issue (searched first — none existed; #1884 keeps its labels) with
  the mechanism summary and the permalink to this plan. Its remedy
  rewrites the #1436 grid-arm height law → separate design round.
- The issue's stale 2 px figure: commented on #1884 with the measured
  oracle rows and this plan's link (the standing authorization).

## 11. Stage-2 prompt (paste-ready)

```
You are STAGE 2 (implementation) for chunk 1 of #1884 in the taskboard
repo (D4id4los/taskboard), under docs/agent_dispatch.org's three-stage
protocol. Your plan:
.artifacts/plans/2026-12-21-task-view-rule-list-overflow-plan.md — read
it first, then AGENTS.md §5/§7/§10, docs/testing_strategy.org, and the
plan's §1 recorded reality before writing code.

Worktree (the ONLY place you work; the shell resets cwd between
commands so EVERY command starts with):
cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-task-view-rule-list-overflow-2026-12-21 && ...
Branch: fix/task-view-rule-list-overflow-2026-12-21 (already checked
out; base origin/main = 9fd15b466). No worktree-doctor, no worktree
recreation, no push, no PR (stage 3 opens it), never --no-verify,
never edit scripts/mutation-accepted.txt, never run cargo mutants.

Implement the plan §2 exactly (D1-D5): the rule-list viewport in
crates/taskboard-ui-slint/ui/compositions/rule-list.slint, the facts
channel + mirrors in crates/taskboard-ui-slint/ui/views/task-view.slint,
the probe seams (plan §4 T2) and the T1/T3 test changes in
crates/taskboard-ui-slint/tests/probes/task_detail_fit_probe_tests.rs +
tests/task_detail_fit_probe.slint. TDD order is plan §4: T1 red first
(run it, paste the failure), then the fix, then T3's migration, then
T4's guards. Keep the plan's binding decisions — do not redesign; if a
spelling dead-ends (e.g. the preferred-height read on a layout), pick
the plan's recorded fallback and note it in the commit body.

Every cargo invocation routes through the wrappers (plan §7 has the
exact spellings; binary selectors separate, test-name filters together
in ONE -E 'test(a) | test(b)'; tests/journeys/*.rs are modules of the
journey_suites binary). Never run bare cargo. Regenerate goldens ONLY
through the documented capture path (plan §7: TASKBOARD_REGEN_GOLDENS=1
under scripts/run-quality-gates.sh) — never by hand; never edit a
geometry.toml. The measurement protocol (plan §5) is the commit body:
oracle rows before/after, the golden account (git status showing the 15
re-recorded geometry sidecars per the amended §5.3/§6 account — named
elements surface in every cell that renders the task view; zero PNGs),
gate summaries.

Snapshot (git status + the two sidecars' rule-list rows) before any
throwaway edit you might revert. Commit with
fix(ui): the task view's rule list stays inside the window at base-scale 2.0 (#1884)
plus the measurement body. Then run the full gates
(scripts/run-quality-gates.sh) and stop. Hand back: the commit SHA,
the pasted measurement protocol, git status --short, and any deviation
from the plan with its reason. Do not open a PR; do not push.
```

## 12. Stage-3 prompt (paste-ready)

```
You are STAGE 3 (review) for chunk 1 of #1884 in the taskboard repo
(D4id4los/taskboard), under docs/agent_dispatch.org. The plan:
.artifacts/plans/2026-12-21-task-view-rule-list-overflow-plan.md. The
implementer's hand-back names the commit SHA on branch
fix/task-view-rule-list-overflow-2026-12-21 in worktree
/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-task-view-rule-list-overflow-2026-12-21
(EVERY command starts with
cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-task-view-rule-list-overflow-2026-12-21 && ).
No worktree-doctor, no push beyond opening the PR, never --no-verify,
never edit scripts/mutation-accepted.txt, no cargo mutants, no local
coverage trio (CI's Code Coverage job is the oracle).

Review against the plan: the binding decisions D1-D5 held; the TDD
order ran (T1 red evidence in the commit body); the measurement
protocol (plan §5) is pasted verbatim in the commit body and re-runs
clean today — re-run the corpus oracle
(python3 -B scripts/layout_review.py crates/taskboard-ui-slint/tests/goldens --geometry)
and expect G3: 1 with only the today-2.0-1500 grid row. Re-verify the
golden account: git status vs origin/main shows exactly the 15 geometry
sidecars of the amended §6 account (the two 2.0 cells change the
rule-list rect; the other 13 change only the caption re-id and the two
new named rows at identical rects) and ZERO .png files. Verify
no test was weakened: the loose-fit probe arm and the gating-mount,
inventory and journey guards are byte-identical to main; the migrated
tight arm keeps the >= 100 metric-robust floor at its new locus.

Because the fix is PNG-byte-identical by construction there are no
before/after images to produce; the render-review artefact is the
sidecar diff instead: in the PR body, link the two sidecars' diffs
(git show on the commit) with one line each — "the rule-list's typed
rect ends at 874 (was 938); the render is byte-identical, comparator-
proven". If the comparator shows ANY PNG drift, STOP: the plan's §9
risk 1 applies — do not open the PR; report the drifted cells.

Run the full gates (scripts/run-quality-gates.sh) in the worktree,
open the PR to main with gh, title:
fix(ui): the task view's rule list stays inside the window at base-scale 2.0 (#1884)
body: closes #1884's task-view half (the today-grid half moved to its
own issue — link it), the measurement protocol, the sidecar-diff
links, and the journey-plan amendment note (plan §D5 — stage 2
appended it to .artifacts/plans/2026-11-25-ui-small-inventory-plan.md;
verify it is there). Do not watch CI, do not merge, do not remove the
worktree (the dispatcher owns teardown and the CI watch). Hand back:
the PR URL, the re-run oracle output, the golden-account proof, and
any findings.
```

## 13. Proposed PR title and merge class

- Title: `fix(ui): the task view's rule list stays inside the window at
  base-scale 2.0 (#1884)`
- Merge class: **merge-HELD for the operator** (ruling 2026-12-22: a
  golden-ledger change — 15 geometry sidecars, zero pixel — is the
  operator's merge call; the PR body and the hold comment spell out the
  whole account). The render is byte-identical by construction,
  comparator-proven; the render-review artefact is the sidecar diff.
  The §8-option-2 pixel-changing alternative remains re-plan territory
  with the §6 before/after image protocol.
