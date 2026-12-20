# Context-Menu Fly-Out Left-Edge Flip — Implementation Plan (#1917)

- **Date:** 2026-12-20
- **Branch:** `fix/ui-context-menu-flyout-flips-right`
- **Worktree:**
  `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-ui-context-menu-flyout-flips-right`
- **Branch target dir:**
  `CARGO_TARGET_DIR=/var/tmp/taskboard-target/fix-ui-context-menu-flyout-flips-right`
- **Issues:** `#1917` (closes it at merge). Related, read and ruled out
  of scope: `#1932` (its labels-submenu half is NOT this clamp — §7),
  `#1916` (a different defect — the RowMenu settle prelude; untouched).
- **UX Journey Plan (normative, accepted — no new plan needed):** this
  chunk is a bug fix of the existing fly-out placement, not a new
  verb/badge/view/setting. The owning accepted plans:
  `.artifacts/plans/2026-12-04-m3b-overlay-stacking-contract-ux-plan.md`
  (story US-5 "The menu fly-out's parent dead space reads the C-4 law",
  journey id `stack.menu-flyout.parent-dead-space` — the journeys this
  chunk extends) and `.artifacts/plans/2026-12-03-m2b-tracking-pill-and-labels-submenu-ux-plan.md`
  (owns the `labels-submenu` golden capture journey). Gate baselines on
  the UNCHANGED tree (this planning session): m3b plan — `checks: 40,
  FOUND: 35, MISSING: 0, AMBIGUOUS: 0, BOUND: 5` (exit 0); m2b plan —
  `checks: 54, FOUND: 50, MISSING: 0, AMBIGUOUS: 0, BOUND: 4` (exit 0).
  The gate's inventory needs **no new row** (it resolves plan
  nominations → code; extra code-side journeys never trip it).
- **Origin:** issue `#1917`, discovered during M3b-B2e planning
  (`.artifacts/plans/2026-12-13-m3b-b2e-menu-flyout-deadspace-plan.md`,
  #1254). The issue's proposed direction (flip right when the left
  does not fit and the right does; clamp only when neither fits) is
  adopted verbatim as §3's invariant — the target is fully determined
  by the issue; no design choice remains open, so no operator question
  and no HTML mockup sheet (AGENTS §7's mockup rule governs *proposing
  options*; there are none here).
- **Worktree HEAD at planning:** `acba3cb67` = `origin/main` tip
  (dispatcher-provided fetch). All `file:line` anchors below are
  verified on this HEAD.

---

## 1. Scope

Exactly the issue's placement defect: the fly-out `ActionMenu` sibling
(the non-compact submenu page) positions itself unconditionally LEFT of
the root panel and clamps into the viewport. For a pointer-anchored
card context menu opened in the left half of the window the clamp pins
the fly-out to the left window margin, directly OVER the root panel's
top-left corner (its quick-bar row and first menu rows), even though
ample room exists to the root panel's right. The fix: prefer the left
side; flip to the right of the root panel when the left candidate does
not fit AND the right candidate fits; keep today's viewport clamp
verbatim when neither side fits. `y`, the fly-out's width law, the
vertical placement rules, and every stacking/light-dismiss/focus law
are untouched (§4).

One committed golden changes deliberately (`labels-submenu-1.0-1000.png`,
§7); the PR is GUI-visible and is **merge-held for the operator's render
review** of that regenerated golden (§8) — that review is the acceptance
of the pixels, not a design question.

## 2. Verified premises — re-located on this worktree's HEAD

| Claim | Anchor (verified this session) |
|---|---|
| The fly-out's mount + x/y/width expressions | `crates/taskboard-ui-slint/ui/app-window.slint:2262-2272` — mount `if` `:2262-2263`; width law `:2264-2266`; **the defective x clamp `:2267-2269`**; y `:2270-2272` (untouched); available-height `:2273-2275` (untouched) |
| The root panel's anchor bindings | `app-window.slint:2196-2207` — hamburger `anchor-x = toolbar.menu-anchor-x + toolbar.menu-anchor-width - self.panel-width` `:2204`; pointer-anchored `anchor-x = menu-pointer-x - panel-width/2` `:2201-2202`; pointer `anchor-width/height = 0` `:2205-2206`; `placement: OverlayPlacement.below` `:2208` |
| The host's panel x clamp (what the panel can never exceed) | `crates/taskboard-ui-slint/ui/widgets/anchored-overlay.slint:148-153` (`computed-x`: `max(Theme.space-2, min(anchor-x, viewport-width - overlay-width - Theme.space-2))`) |
| The host's observation seams feeding `MenuPanelFacts` | `app-window.slint:2216-2226` (`init` + `changed panel-*` mirrors); seams declared `anchored-overlay.slint:251-254` |
| `MenuPanelFacts` + the fly-out slots | `crates/taskboard-ui-slint/ui/menu-facts.slint:8-19` (`x/y/width/height` `:9-12`, `flyout-x/y/width/height` `:15-18`) |
| Who writes the flyout slots | `crates/taskboard-ui-slint/ui/compositions/action-menu.slint:138-156` — `mirror-facts()` (`:145-156`): `is-flyout` writes `flyout-*` (`:146-149`); `host-managed-facts` skips (`:139-141`); the fly-out instance sets `is-flyout: true` at `app-window.slint:2277` |
| The hamburger anchor producer | `crates/taskboard-ui-slint/ui/compositions/toolbar.slint:78-80` (`menu-anchor-x: menu-button.absolute-position.x`, `menu-anchor-width: menu-button.width` — the toolbar's right-end button) |
| Pointer anchor → keyboard state | `crates/taskboard-ui-slint/src/adapter/sync.rs:156-165` (`MenuAnchor::Pointer(x, y)` → `menu-pointer-anchored/x/y`); `MenuAnchor::Pointer` set in `src/adapter/seams/context.rs:247` |
| Compact excludes the fly-out | `app-window.slint:2262-2263` (mount `if` requires `!= Breakpoint.compact`); `src/responsive.rs:21` (`COMPACT_MAX_WIDTH: f32 = 720.0`), `:68` (720 itself is Regular) |
| The committed defect, in pixels | `tests/goldens/labels-submenu-1.0-1000.png` (1000x900, border-ring pixel scan this session): root panel x∈[140,459] y∈[304,632]; fly-out x∈[8,327] y∈[304,371]; overlap region [140,327]×[304,371] ≈ 188×68 px covering the panel's top-left corner — top border, the quick-bar row (8 px padding + 32 px `space-6` buttons; the buttons' band starts at y≈312, hidden under the fly-out today), and the first menu row's label ("Edit task" clipped mid-glyph; visible sliver band y=[370,374]) |
| The capture that produces it | `crates/taskboard-ui-slint/tests/journeys/golden_visuals.rs:2114-2175` (`capture_labels_submenu`; the pointer anchor `invoke_board_task_context_requested(0, 0, 300.0, 300.0)` at `:2133`); test `the_labels_submenu_golden_holds` `:2190-2193` (width 1000 only) |
| Manifest entry; no geometry sidecar | `tests/goldens/manifest.toml:511-515`; sidecars biject with ATLAS cells only (manifest header, `manifest.toml:28-36`) — `labels-submenu` carries none |
| The hamburger goldens that pin the left-side fly-out | `action-menu-1.0-{600,1000,1500}.png` via `open_action_menu_tier` (`tests/support/legacy_walks.rs:51-79` — `ActionId::AppMenu`, the hamburger); captures `golden_visuals.rs:2090-2105`; sidecars exist for all three |
| The existing left-side journey assertion | `tests/journeys/m3b_overlay_stacking_journeys.rs:2461-2472` (`assert_disjoint_flyout`: `flyout_x + flyout_width <= panel_x`, doc names `#1917` as its precondition); callers `:1376` (us1_s1), `:2588`, `:2646` (us5_s1) — all anchor the context menu at x=650 (right half) |
| Existing fly-out-opening journeys (must stay green) | `us1_s1_right_press_on_parent_dead_band_closes_only_child` `:1367`; `us1_s4_left_click_on_dead_band_unchanged` `:1455`; `us5_s1_menu_root_deadspace_level_back` `:2580` (board leg `:2583-2626`, Today leg `:2637-2652` — Today anchor also 650); `us5_s2_menu_root_deadspace_absorbs_at_root_level` `:2668` (compact leg anchor 400 at `:2690` — no fly-out mounts); `verify_us5_hamburger_coexistence` `:2549-2568` (asserts only `flyout_width > 0` `:2560-2563`) |
| Tokens | `crates/taskboard-ui-slint/ui/theme.slint:92-93` (`space-1` = 4px·scale, `space-2` = 8px·scale), `:202` (`dialog-max-width` = 560px·scale) |
| #1932's labels-submenu finding | `.artifacts/reports/2026-12-13-layout-atlas-findings.md:1126-1146` (C1 at `:1130`: x=0 y=69 h=35) — measured this session off the committed PNG: the run is y=72-103, the board-bar "dev" chip ring painted flush at x=0; NOT the fly-out (§7) |

## 3. The placement invariant — DECIDED (the issue's direction, verbatim)

**INVARIANT (#1917).** The non-compact fly-out `ActionMenu` mounts on
the side of the root panel that fits, LEFT first:

1. **Left candidate** `x_L = MenuPanelFacts.x - Theme.space-1 - self.width`
   — chosen iff `x_L >= Theme.space-2`.
2. Otherwise **right candidate**
   `x_R = MenuPanelFacts.x + MenuPanelFacts.width + Theme.space-1` —
   chosen iff `x_R + self.width <= root.width - Theme.space-2`.
3. Otherwise (**neither fits** — narrow non-compact windows) the
   pre-#1917 clamp expression stands **byte-verbatim**:
   `max(Theme.space-2, min(x_L, root.width - self.width - Theme.space-2))`
   (the recorded tolerance: the fly-out then overlaps the panel exactly
   as today; no regression, no new rule).

`y`, the width law (`app-window.slint:2264-2266`), `available-height`,
and the mount condition are untouched. The vertical rules
(`anchored-overlay.slint:131-147`) are untouched.

**The smallest `.slint` change that makes the invariant true** — two
element-local named properties + a three-arm `x` binding replacing
`app-window.slint:2267-2269`:

```slint
// #1917: the fly-out prefers the root panel's LEFT (the hamburger's
// right-aligned panel always has room there — byte-identical); it
// flips RIGHT of the root panel only when the left candidate falls
// under the window margin AND the right candidate fits; when neither
// side fits (narrow windows) the pre-#1917 viewport clamp stands
// verbatim (the recorded tolerance: the fly-out then overlaps the
// panel exactly as before). y and the width law are untouched.
property <length> left-x:
    MenuPanelFacts.x - Theme.space-1 - self.width;
property <length> right-x:
    MenuPanelFacts.x + MenuPanelFacts.width + Theme.space-1;
x: self.left-x >= Theme.space-2 ? self.left-x
    : self.right-x + self.width <= root.width - Theme.space-2
        ? self.right-x
        : max(Theme.space-2,
              min(self.left-x, root.width - self.width - Theme.space-2));
```

**Why the hamburger case is byte-identical at every width** (the
stage-2/3 trap). Branch analysis against today's expression
`E = max(Theme.space-2, min(x_L, root.width - self.width - Theme.space-2))`:

- *Left fits* (`x_L >= space-2`): the host clamps
  `panel.x <= root.width - panel.width - space-2`
  (`anchored-overlay.slint:148-153`), so
  `x_L = panel.x - space-1 - width <= root.width - width + (space-1 - space-2) < right-cap`;
  `min` picks `x_L`, and `max(space-2, x_L) = x_L`. New expr returns
  `x_L` — identical.
- *Neither fits*: new expr falls through to `E` verbatim — identical.
- *Left does not fit, right fits*: today `E = max(space-2, x_L) =
  space-2` (the left-margin pin — the defect); new expr returns `x_R`.
  **This is the only behavior change**, and it is exactly the issue's
  target.

The flip can never fire for the hamburger: right-fits requires
`panel.x + panel.width <= root.width - space-2 - width - space-1`,
i.e. the panel's right edge must sit at least `width + space-1 + ...`
(≥ 320 + 4 px at scale ≥ 1) left of the window's right margin. The
hamburger panel is right-aligned under the toolbar's last button
(`toolbar.slint:78-80`, `app-window.slint:2204`): its right edge is a
few px from `root.width - space-2`. So the hamburger always takes
branch 1 (left fits: at width 1000 the sidecar-derived panel rect is
x≈668, `x_L = 668 - 4 - 320 = 344 >= 8` ✓; at 1500, `x_L = 932 - 4 - 560
= 368 >= 8` ✓) or branch 3 (narrow non-compact windows where neither
side fits) — both byte-identical. The `action-menu` golden trio pins
this: they must stay byte-identical (§7).

**The capture's numbers, worked** (pointer 300,300 at width 1000):
`panel-width = 320` (`min(1000-16, max(320, min(pref, 560)))`), host
clamp → `panel.x = min(max(300 - 160, 8), 1000-320-8) = 140`,
`panel.y = below-y = 300 + 0 + 4 = 304` — matches the committed PNG's
measured panel rect exactly. Fly-out: `x_L = 140 - 4 - 320 = -184 < 8`
→ today `E = 8` (the committed fly-out rect [8,327]×[304,371] ✓);
`x_R = 140 + 320 + 4 = 464`, `464 + 320 = 784 <= 1000 - 8 = 992` ✓ →
after the fix the fly-out mounts at x = 464, strictly right of the
panel ([140,460]), zero overlap, same y (304).

**No operator question is needed**: every anchor class is fully
determined by the invariant (both sides fit → left, the issue's kept
preference; left only → left; right only → right; neither → the
recorded clamp tolerance).

## 4. Stacking / interaction-law interplay — verdict: NONE

Checked against `docs/widget_interactions.org` (the M3b overlay-stacking
contract) and the adapter seams; every law is side-agnostic:

- **Clause 1 (nesting, P5)** (`widget_interactions.org:500-510`): "P5
  menu + fly-out … do NOT stack a second window-level host … one host,
  one underlay" — the fly-out stays the same sibling of `menu-host`;
  the flip moves its x, not its mount grammar.
- **Clause 2 (the no-underlay child)** (`:552-572`): the fly-out is
  "the recorded pre-widget conforming mount — underlay-free, sharing
  the menu host's single underlay". The fly-out declares no underlay
  and no absorbing dead space; its hit surface is its rows
  (`quick-list`-style fall-through). Moving it right changes which
  pixels it paints over, not what clicks land where on it.
- **Clause 3 (the C-4(a) dead-space law)** (`:628-637`, pinned by
  `us5_s1_menu_root_deadspace_level_back`): `menu-host`'s dead space
  routes `menu-level-back()` while `child-open` — routing by
  containment (`child-open: menu-active-group >= 0 && !compact`,
  `app-window.slint:2200-2201`), never by side. The flipped fly-out
  does not cover `root_deadspace_point` (panel top-right ≈ (456, 308);
  the flipped fly-out starts at x=464 — 8 px clear), and the new
  journey re-pins the route under the flipped geometry (§5, `us5_s3`).
- **The z-order inventory item 10** (`:702-705`): "the menu-host's
  ActionMenu child …, then the fly-out ActionMenu (not a host …; the
  P5 pair)" — sibling order unchanged.
- Adapter seams (`effects.rs` `UiEffect::OpenMenu`'s settle prelude,
  `seams/context.rs`'s openers): none reads the fly-out's geometry;
  `MenuPanelFacts` is a read-only observation seam for tests.

No law text, seam, or rule assumes the fly-out is to the left. The ONE
left-side assumption in the tree is the test helper
`assert_disjoint_flyout` (`m3b_overlay_stacking_journeys.rs:2461-2472`),
which §5 generalizes from "strictly left" to the invariant's actual
claim: disjoint of the root panel, either side.

## 5. Tasks — commits in order (TDD)

1. **`docs(plan)`** — this file, before any code.
2. **`fix(ui): the submenu fly-out flips to the root panel's right when the left does not fit (#1917)`**
   — ONE atomic commit (tests + expression + regenerated golden; every
   commit green on its own, rebase-merge hygiene):
   - **Tests first, RED demonstrated uncommitted** (the house TDD
     shape — the commit carries the green final state only):
     - `tests/journeys/m3b_overlay_stacking_journeys.rs`: generalize
       `assert_disjoint_flyout` (`:2461-2472`) — body becomes
       `flyout_x >= panel_x + panel_width || flyout_x + flyout_width <= panel_x`
       ("disjoint of the root panel, either side; zero overlap"), doc
       updated to cite #1917's resolution. **Not a weakening**: the
       side was the defect's decision variable and is now pinned
       side-specifically by the two new journeys; all four existing
       call sites (`:1376`, `:2588`, `:2646` + none other — grep
       verified) anchor at 650 where the fly-out stays left, so they
       pass unchanged before AND after.
     - NEW `us5_s3_flyout_flips_right_of_root_panel_near_left_edge`
       (after `us5_s2`, the US-5 section's end): `run_us5_journey` →
       `open_board_card_context_menu(harness, 300.0, 300.0)` (the LEFT
       half — the golden capture's own anchor) → click "Labels" →
       assert `flyout_x >= panel_x + panel_width` (the flip, RED on
       the unchanged tree: today `8 >= 460` is false) +
       `assert_disjoint_flyout` (also RED today: 328 <= 140 false, 8 >=
       460 false) → then `click_root_deadspace_and_expect(…, -1,
       Some(labels_group), …)` (the C-4(a) route under the flipped
       geometry; the dead-space point (456, 308) clears the flipped
       fly-out by 8 px) → `dismiss_menu_outside`. Typed oracles only:
       `MenuPanelFacts` geometry through `journeys_support::facts`
       (`journeys_support.rs:50-54`) and the adapter's command drain —
       never label/status/log text.
     - NEW `us5_s4_hamburger_flyout_keeps_left_placement` (the
       contrast leg, GREEN before and after — a regression pin for the
       invariant's branch 1): `run_us5_journey` → `AppMenu` → click
       "View & navigation" (the same walk `verify_us5_hamburger_coexistence`
       uses) → assert `flyout_x + flyout_width <= panel_x` (strictly
       LEFT). This is the named journey-level pin behind the
       byte-identical hamburger claim; the pixel-level pin is the
       `action-menu` golden trio (§7).
     - RED demonstration (before touching `.slint`):
       `scripts/memory-gate.sh env CARGO_TARGET_DIR=/var/tmp/taskboard-target/fix-ui-context-menu-flyout-flips-right cargo nextest run -p taskboard-ui-slint us5_s3_flyout_flips_right_of_root_panel_near_left_edge`
       → the two geometry asserts fail (the overlap). Everything else
       green.
   - **The fix** (`crates/taskboard-ui-slint/ui/app-window.slint:2267-2269`):
     replace the x binding with §3's three-arm expression (the two
     named properties + the comment). Nothing else in the file
     changes — `y`, width, available-height, mount condition, the
     host, and `action-menu.slint`'s mirror are untouched.
   - **GREEN on the targeted set** (same command + `us5_s4`,
     `us1_s1`, `us1_s4`, `us5_s1`, `us5_s2`): all journeys pass.
   - **Golden regeneration** (only after GREEN — §7's protocol):
     `scripts/memory-gate.sh env CARGO_TARGET_DIR=/var/tmp/taskboard-target/fix-ui-context-menu-flyout-flips-right TASKBOARD_REGEN_GOLDENS=1 cargo nextest run -p taskboard-ui-slint the_labels_submenu_golden_holds`
     → `labels-submenu-1.0-1000.png` re-encodes in place; the regen
     pass upserts the manifest entry (state string unchanged — the
     menu state is identical); NO sidecar exists for this golden.
     Region review per §7 before accepting the file.
   - **The full gate** (background + poll — DISCIPLINE block in §9's
     stage prompts): `scripts/run-quality-gates.sh cargo nextest run --workspace`
     with the branch's `CARGO_TARGET_DIR` exported. Also
     `python3 scripts/check_slint_tokens.py` (the new binding uses
     tokens only — no bare px) and `cargo fmt`/clippy ride the
     pre-commit hooks.
3. No docs commits: `docs/widget_interactions.org` needs NO change
   (§4 — every clause is side-agnostic; the law text names no side),
   and `docs/ux-surface-census.org` carries no fly-out placement prose
   (grep verified). The UX plans are not edited mid-flight (the m3b
   plan is accepted; the new journeys cite US-5 without new rows).

## 6. Named tests (exact)

| Test | Home | Status |
|---|---|---|
| `us5_s3_flyout_flips_right_of_root_panel_near_left_edge` | `tests/journeys/m3b_overlay_stacking_journeys.rs` (US-5 section) | NEW — the behavioral RED (fails on the unchanged tree: the fly-out overlaps the panel); oracle = `MenuPanelFacts` geometry + C-4(a) level-back routing |
| `us5_s4_hamburger_flyout_keeps_left_placement` | same | NEW contrast pin — GREEN before and after (the flip must never fire for the hamburger) |
| `assert_disjoint_flyout` (helper) | same `:2461-2472` | GENERALIZED left→either-side (doc + body); callers unchanged, all still green at every step |
| `us1_s1_right_press_on_parent_dead_band_closes_only_child`, `us1_s4_left_click_on_dead_band_unchanged`, `us5_s1_menu_root_deadspace_level_back`, `us5_s2_menu_root_deadspace_absorbs_at_root_level` | same | UNCHANGED greens — the C-4(a)/compact laws at anchors where the fly-out stays left; any diff in these is a STOP |
| `the_labels_submenu_golden_holds` | `tests/journeys/golden_visuals.rs:2190-2193` | PASSES only after the §7 regeneration (deliberate golden change) |
| `the_action_menu_golden_holds` + `the_action_menu_goldens_hold_across_the_breakpoints` | `golden_visuals.rs:2090-2105` | UNCHANGED greens — byte-identical hamburger pins; any diff is a STOP |

Red→green: exactly one behavioral red (`us5_s3`'s two geometry
asserts), demonstrated uncommitted; `us5_s4` and every existing test
must be green at every step; the golden test goes red only after the
`.slint` fix and returns green with the regenerated PNG in the same
commit.

## 7. Goldens — the deliberate re-baseline ledger

Candidates enumerated by grepping the manifest for the context-menu /
submenu / menu captures: exactly two families mount the ActionMenu at
all — `action-menu-*` (the hamburger) and `labels-submenu-*` (the
pointer-anchored context menu). The full ledger:

| Golden | Verdict | Cause |
|---|---|---|
| `labels-submenu-1.0-1000.png` | **CHANGES (deliberate)** | The fly-out block (panel chrome + the 4 label rows + the selected "urgent" row ring + check glyphs) moves from x∈[8,328]×y∈[304,371] (the left-margin pin, overlapping the root panel's top-left corner) to x∈[464,784]×y∈[304,371] (strictly right of the panel). Region A = the old rect: the fly-out disappears, revealing the root panel's top-left corner — its top border, the quick-bar row (icon buttons at y≈312-344, x≈148-327, fully hidden today; pixel scan confirms no bar content right of x=327), and the "Edit task" row un-clipping (today a sliver band [370,374], mid-glyph) — plus the board column a's background strip x∈[8,140]. Region B = the new rect: the fly-out appears over the column gap + column b's empty background (pixel scan: no lit pixels in [464,784]×[304,371] today — nothing obscured). **Everything else in the frame must stay pixel-identical**: toolbar, board bar, both columns and their cards, the root panel's box and all its visible rows (except the newly revealed corner), the status bar. |
| `action-menu-1.0-1000.png` | byte-identical | Hamburger anchor (panel x≈668): left fits (`x_L = 344 >= 8`) → branch 1, identical value (§3's proof). Any diff is a STOP. |
| `action-menu-1.0-1500.png` | byte-identical | Same theorem (`x_L = 368 >= 8`). Any diff is a STOP. |
| `action-menu-1.0-600.png` | byte-identical | Width 600 < 720 = `COMPACT_MAX_WIDTH` (`src/responsive.rs:21,68`) → compact replace mode; the fly-out does not mount (`app-window.slint:2262-2263`). Any diff is a STOP. |
| every other golden | byte-identical | None mounts the ActionMenu (manifest grep exhaustive). Any diff is a STOP. |

**Regeneration + review protocol** (`docs/testing_strategy.org` §7
Tier 3 — "Golden regeneration is an explicit, reviewed step — never
CI-blessed"):

1. Save the committed PNG aside (`git show HEAD:<path> > /tmp/…`).
2. Regenerate ONLY this golden: the targeted regen command in §5 task
   2 (never a whole-corpus `TASKBOARD_REGEN_GOLDENS=1` sweep — no
   encoder-version churn may ride this content change,
   `golden_compare.rs:243-250`'s drift law).
3. Region diff (a short `python3 -I` PIL scan, review evidence only —
   not a committed test): every pixel outside A∪B identical; region A
   shows the revealed panel corner (quick-bar buttons, "Edit task"
   whole); region B shows the labels page. Paste the counts in the
   stage report.
4. `scripts/layout_review.py <goldens-dir>` over the regenerated
   corpus: record whether #1932's labels-submenu left-edge finding
   (x=0, y≈72, extent 35 px) persists. **Expected: it persists** — it
   is the board-bar "dev" chip, not the fly-out (the fly-out move
   touches only y 304-371); the flip does NOT resolve #1932's
   labels-submenu half. Verdict recorded with pixel evidence and
   posted on #1932 this session:
   https://github.com/D4id4los/taskboard/issues/1932#issuecomment-7880216212.
   The A1 legacy rows at x=8 y=304 (the fly-out's left-border band)
   move with the fly-out — accept-as-legacy grades may shift rows;
   no C1 may appear at the new rect (its left edge is 464 px from the
   window edge; its right edge 784, 208 px clear of x=999).
5. No `.geometry.toml` update (none exists for this golden); the
   manifest entry is upserted by the regen pass and
   `the_manifest_bijects_with_the_golden_corpus` must stay green.

## 8. UX journey law + render review

- This chunk is a bug fix (a placement defect): it adds no verb,
  badge, view, or setting (`AGENTS.md` §7's mandatory-UX-plan rule
  does not trigger). The owning accepted plans are cited in the
  header; the m3b plan's US-5 journeys are exactly the ones §5/§6
  extend. No new UX journey plan, no UX-plan edit, no new gate rows.
- Gate baselines (UNCHANGED tree, this session): m3b
  `scripts/ux-coverage.sh .artifacts/plans/2026-12-04-m3b-overlay-stacking-contract-ux-plan.md --gate --root .`
  → exit 0, `MISSING: 0`; m2b (the labels-submenu capture's plan) →
  exit 0, `MISSING: 0`. Stage 3 re-runs the m3b gate (exit 0
  expected — the gate is never CI).
- **Merge-hold for render review**: the PR is GUI-visible. The
  dispatcher holds the merge for the operator's review of the
  regenerated `labels-submenu-1.0-1000.png` (the PR body's "Render
  review" section names the file and the moved region, §13). That
  review is the acceptance of the pixels — not a design question:
  the target (no overlap; flip only when the left does not fit) is
  fully determined by the issue, and §3 records that no open design
  choice remains, so no HTML mockup sheet is warranted.

## 9. Gates

Identical to the house block (AGENTS §10) — restated in the stage
prompts' DISCIPLINE verbatim. Pre-commit hooks run automatically;
never `--no-verify`. The full suite ONLY as
`scripts/run-quality-gates.sh cargo nextest run --workspace`
(background + poll; flock-safe; ~4-6 min warm). No coverage trio
locally. Never `cargo mutants` (no runs; a `--list` listing is
allowed). The branch target dir
`/var/tmp/taskboard-target/fix-ui-context-menu-flyout-flips-right` has
a pre-warm build queued behind a sibling lane — a cargo command that
waits on the memory-gate lock is waiting for that; prefer reading over
running, and commit all landed work before any wait (flock deferral
#879).

## 10. Risks

- **Silent hamburger drift** (the biggest trap): any accidental edit
  to `MenuPanelFacts` mirroring, the host's clamp, or the width law
  would move the `action-menu` trio. Defense: §3's proof + the byte-
  identical golden pins + `us5_s4`.
- **Binding cycles**: the new `x` reads only what the old `x` read
  (`MenuPanelFacts.x/width`) — no new fact dependency; the fly-out's
  own mirror writes only the `flyout-*` slots and is
  `host-managed-facts`-guarded out of the plain slots
  (`action-menu.slint:139-150`). No cycle is added.
- **Narrow non-compact windows keep today's overlap** (branch 3): the
  recorded tolerance, unchanged by this chunk — do not "fix" it here
  (it is the issue's own clamp clause).
- **Golden drift from unrelated churn**: the regen is targeted to one
  test; if the region diff shows ANY change outside A∪B, STOP and
  report (a renderer/font change landed underneath — the dispatcher
  decides).
- **`check_slint_tokens.py`**: the new binding introduces no bare
  lengths (only `Theme.space-*` arithmetic) — the lint stays clean.

## 11. Explicit non-goals

- #1932's board-overflow and labels-submenu clips (the latter is NOT
  this clamp — §7; triage comment posted on the issue).
- #1916 (the RowMenu/context-menu settle prelude) — a different
  defect, untouched.
- The vertical placement laws, the width law, compact replace mode,
  the C-4(a) routing, the adapter's settle preludes — all untouched.
- The neither-fits clamp tolerance (branch 3) — preserved verbatim,
  not "improved".
- No UX-plan edit, no law-doc edit, no census edit, no mockup sheet.

## 12. Stage-2 prompt (paste-ready)

```text
You are the stage-2 IMPLEMENTATION agent for the single-issue chunk
"#1917 — the ActionMenu fly-out always clamps left and overlaps the
root panel when a pointer-anchored context menu opens near the left
edge" (branch fix/ui-context-menu-flyout-flips-right).

Worktree: /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-ui-context-menu-flyout-flips-right
(branch fix/ui-context-menu-flyout-flips-right). Work ONLY inside this
worktree, on this branch. Recreate it only if missing:
git -C /home/viktoria/src/taskboard fetch origin --prune && git -C
/home/viktoria/src/taskboard worktree add -b
fix/ui-context-menu-flyout-flips-right
../taskboard-WT-fix-ui-context-menu-flyout-flips-right origin/main — if
the branch exists, recreate it ON the branch
(git worktree add ../taskboard-WT-fix-ui-context-menu-flyout-flips-right
fix/ui-context-menu-flyout-flips-right), never on main.

Read first: AGENTS.md; the stage-1 plan
.artifacts/plans/2026-12-20-context-menu-flyout-flip-plan.md IN THE
WORKTREE (it is the full spec: §2 verified premises with file:line,
§3 the placement invariant + the byte-identity proof, §5 the task
list, §6 the named tests, §7 the golden ledger + regeneration
protocol); docs/testing_strategy.org §7 (golden regeneration is an
explicit, reviewed step). The issue: gh issue view 1917 --repo
D4id4los/taskboard.

Implement exactly per the plan, TDD-first:

1. Write the tests FIRST (plan §5 task 2's first bullet): generalize
   assert_disjoint_flyout (m3b_overlay_stacking_journeys.rs:2461-2472)
   and add us5_s3_flyout_flips_right_of_root_panel_near_left_edge +
   us5_s4_hamburger_flyout_keeps_left_placement after us5_s2. Typed
   oracles only (MenuPanelFacts geometry via
   crate::journeys_support::facts; menu_active_group; the command
   drain) — never label/status/log text; no sleeps; no weakened
   existing test.
2. Demonstrate the RED uncommitted:
   scripts/memory-gate.sh env
   CARGO_TARGET_DIR=/var/tmp/taskboard-target/fix-ui-context-menu-flyout-flips-right
   cargo nextest run -p taskboard-ui-slint
   us5_s3_flyout_flips_right_of_root_panel_near_left_edge
   must fail on the two geometry asserts (the overlap) while
   us5_s4 and every existing fly-out journey stay green.
3. Land the fix: replace ONLY the x binding at
   crates/taskboard-ui-slint/ui/app-window.slint:2267-2269 with the
   plan §3 three-arm expression (two named properties left-x/right-x +
   the comment). Nothing else in the file changes; y, the width law,
   available-height, the mount condition, the host, and
   compositions/action-menu.slint stay untouched.
4. Green on the targeted set (same command plus us5_s4, us1_s1,
   us1_s4, us5_s1, us5_s2), then regenerate the ONE golden per plan
   §7: scripts/memory-gate.sh env
   CARGO_TARGET_DIR=/var/tmp/taskboard-target/fix-ui-context-menu-flyout-flips-right
   TASKBOARD_REGEN_GOLDENS=1 cargo nextest run -p taskboard-ui-slint
   the_labels_submenu_golden_holds
   Review the PNG per §7's region protocol (region A = [8,328]x[304,372]
   reveals the panel corner; region B = [464,784]x[304,372] gains the
   fly-out; EVERY pixel outside A∪B must be identical — a python3 -I
   PIL scan, evidence only). Run scripts/layout_review.py over the
   goldens dir and record the #1932 labels-submenu finding's
   persistence (expected: persists — it is the board-bar chip).
   If ANY golden other than labels-submenu-1.0-1000.png diffs, or the
   region diff shows changes outside A∪B: STOP and report.
5. Commit ONE atomic commit (tests + fix + regenerated golden),
   subject: fix(ui): the submenu fly-out flips to the root panel's
   right when the left does not fit (#1917), body = the invariant in
   one paragraph + the golden note. No WIP noise; the tree builds and
   passes hooks at that commit.
6. Run the full gate (below) and make it green. Also
   python3 scripts/check_slint_tokens.py.

DISCIPLINE (binding — docs/agent_dispatch.org §2 is the law):

- A subagent is killed after ~600s without observable activity: no command may run silently for long. Anything expected over ~3 minutes runs with the Bash tool's `run_in_background`, polled with short checks and useful work between polls; no sleep-loop pollers. Commit all landed work BEFORE any wait.
- Every cargo invocation goes through `scripts/memory-gate.sh <command>` (full suites only through `scripts/run-quality-gates.sh cargo nextest run --workspace` — never the bare `scripts/run-quality-gates.sh`, whose no-argument mode appends the coverage trio); never a bare cargo command, never `--no-verify`. Set `CARGO_TARGET_DIR=/var/tmp/taskboard-target/<branch-slug>` explicitly (a slash in the branch name becomes `-`).
- Gate: the pre-commit hooks (automatic) plus `scripts/run-quality-gates.sh cargo nextest run --workspace` (flock-safe, ~4–6 min warm; background + poll). No coverage trio locally (`cargo llvm-cov …` is CI's oracle). Never run `cargo mutants` (a `--list` listing is allowed; no runs) — mutation testing is dedicated-chunk work only.
- Flock deferral (#879): when the gate lock is contended and no other useful work remains, never block — commit all landed work, report "gate deferred: lock held by <holder>", and end the stage; the dispatcher runs the gate.
- Work only inside the worktree named above, on its branch.
- Out-of-scope findings become `backlog:` GitHub issues in `D4id4los/taskboard` the moment they are found (search first: `gh issue list --repo D4id4los/taskboard --state open --search "<terms>"`; comment on the existing issue instead of duplicating). Every NEW issue gets, AT FILING TIME, the complete uniform label set (AGENTS.md §7): `backlog` + one or more category labels (`architecture`, `refactoring`, `testing`, `performance`, `ui`, `dx`, `ci`, `security`, `documentation`, `bug`, `enhancement`, `accessibility`, `storage`, `sync`, `reliability`, `observability`, `scaling`, `design`, `chore`) + exactly one of `p1`/`p2`/`p3` + exactly one of `effort:low`/`effort:medium`/`effort:high` + exactly one of `scope:existing`/`scope:new`; title prefixed `backlog:`; body a summary plus a permalink to the originating plan/report under `.artifacts/`. Use existing labels only; never act on another repository. Report the issue numbers.

This chunk's specific traps (the invariants that could silently break):
- The hamburger placement is BYTE-IDENTICAL: the flip fires only when
  the left candidate falls under Theme.space-2 AND the right candidate
  fits; for the right-aligned hamburger panel the right side never
  fits, so branches 1/3 reproduce today's value exactly (plan §3's
  proof). the_action_menu_golden_holds and
  the_action_menu_goldens_hold_across_the_breakpoints must stay
  byte-identical; any diff there is a STOP.
- y (app-window.slint:2270-2272), the fly-out width law (:2264-2266),
  available-height (:2273-2275), and the mount condition (:2262-2263)
  are UNCHANGED — no drive-by refactors.
- The stacking/light-dismiss/focus laws are untouched:
  docs/widget_interactions.org is side-agnostic (plan §4) and must not
  be edited; us1_s1/us1_s4/us5_s1/us5_s2 must stay green.
- No test weakened: assert_disjoint_flyout is GENERALIZED
  (left -> either side) with the side pins moved into us5_s3 (right)
  and us5_s4 (left) — never deleted or loosened; every existing
  caller stays green.
- The golden is regenerated ONLY for labels-submenu-1.0-1000.png and
  ONLY with the stated cause (plan §7) — any other golden diff is a
  STOP. No .geometry.toml exists for it; the manifest upserts
  automatically. Never hand-edit a PNG; never mix encoder churn.
- The neither-fits clamp tolerance (plan §3 branch 3) is preserved
  verbatim — narrow windows keep today's overlap by design; do not
  "improve" it in this chunk.
- No push, no PR — shipping is stage 3's job. Never push to or merge
  main.

Report: the RED evidence, per-gate results, the golden region-diff
counts (pixels changed inside A, inside B, outside A∪B), the
layout_review verdict for #1932's labels-submenu finding, any
deviation from the plan and why, and any backlog issue numbers.
```

## 13. Stage-3 prompt (paste-ready)

```text
You are the stage-3 REVIEW agent for the single-issue chunk "#1917 —
the ActionMenu fly-out always clamps left and overlaps the root panel
when a pointer-anchored context menu opens near the left edge"
(branch fix/ui-context-menu-flyout-flips-right).

Worktree: /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-ui-context-menu-flyout-flips-right
(branch fix/ui-context-menu-flyout-flips-right). Work ONLY inside this
worktree, on this branch; recreate it on the branch if missing (never
on main; see the stage-2 prompt's recreate spelling).

Read first: AGENTS.md; the stage-1 plan
.artifacts/plans/2026-12-20-context-menu-flyout-flip-plan.md IN THE
WORKTREE (§3 the invariant + byte-identity proof, §4 the stacking-law
verdict, §6 the named tests, §7 the golden ledger + review protocol,
§10 the risks); docs/testing_strategy.org §7. The issue: gh issue view
1917 --repo D4id4los/taskboard.

Review the full branch diff (git diff origin/main...HEAD) against the
plan, then verify functionally:

1. The x binding at crates/taskboard-ui-slint/ui/app-window.slint
   matches plan §3 EXACTLY (left preference; flip only when
   left-x < Theme.space-2 AND right-x + width <= root.width -
   Theme.space-2; the neither-fits clamp byte-verbatim). Confirm
   nothing else in the file moved: y (:2270-2272), width (:2264-2266),
   available-height (:2273-2275), the mount condition (:2262-2263),
   the menu-host block, menu-facts.slint, compositions/action-menu.slint,
   widgets/anchored-overlay.slint, and docs/widget_interactions.org
   must be diff-clean.
2. The hamburger byte-identity: git shows the action-menu goldens
   untouched; us5_s4_hamburger_flyout_keeps_left_placement exists and
   asserts strictly LEFT; the_action_menu_golden_holds and
   the_action_menu_goldens_hold_across_the_breakpoints pass.
3. The tests: us5_s3 asserts the RIGHT-side flip through MenuPanelFacts
   geometry (typed oracle, no text assertions) and re-pins the C-4(a)
   dead-space route under the flipped geometry; assert_disjoint_flyout
   is generalized (either side, zero overlap) — not weakened; every
   existing caller still green; us1_s1/us1_s4/us5_s1/us5_s2
   diff-clean and green.
4. The golden: exactly ONE PNG changed — labels-submenu-1.0-1000.png —
   with the plan §7 cause (fly-out [8,328]x[304,371] -> [464,784]x[304,372]
   band; the panel corner revealed). Re-run the §7 region protocol
   yourself (python3 -I PIL scan against git show HEAD~1 or the parent
   commit's blob): every pixel outside A∪B identical. Any other golden
   or manifest churn is a FINDING. Run scripts/layout_review.py over
   the goldens dir and confirm #1932's labels-submenu left-edge
   finding (x=0, y~72) persists (it is the board-bar chip — the flip
   does not resolve it; the triage comment already on the issue stands).
5. Re-run scripts/ux-coverage.sh
   .artifacts/plans/2026-12-04-m3b-overlay-stacking-contract-ux-plan.md
   --gate --root . (exit 0 expected; the gate is never CI).
6. Re-run the full gate suite yourself (below); any failure is a
   finding. Fix every issue directly on the branch (amend/reword — no
   duplicate-subject fixups; every commit stands alone).

DISCIPLINE (binding — docs/agent_dispatch.org §2 is the law):

- A subagent is killed after ~600s without observable activity: no command may run silently for long. Anything expected over ~3 minutes runs with the Bash tool's `run_in_background`, polled with short checks and useful work between polls; no sleep-loop pollers. Commit all landed work BEFORE any wait.
- Every cargo invocation goes through `scripts/memory-gate.sh <command>` (full suites only through `scripts/run-quality-gates.sh cargo nextest run --workspace` — never the bare `scripts/run-quality-gates.sh`, whose no-argument mode appends the coverage trio); never a bare cargo command, never `--no-verify`. Set `CARGO_TARGET_DIR=/var/tmp/taskboard-target/<branch-slug>` explicitly (a slash in the branch name becomes `-`).
- Gate: the pre-commit hooks (automatic) plus `scripts/run-quality-gates.sh cargo nextest run --workspace` (flock-safe, ~4–6 min warm; background + poll). No coverage trio locally (`cargo llvm-cov …` is CI's oracle). Never run `cargo mutants` (a `--list` listing is allowed; no runs) — mutation testing is dedicated-chunk work only.
- Flock deferral (#879): when the gate lock is contended and no other useful work remains, never block — commit all landed work, report "gate deferred: lock held by <holder>", and end the stage; the dispatcher runs the gate.
- Work only inside the worktree named above, on its branch.
- Out-of-scope findings become `backlog:` GitHub issues in `D4id4los/taskboard` the moment they are found (search first: `gh issue list --repo D4id4los/taskboard --state open --search "<terms>"`; comment on the existing issue instead of duplicating). Every NEW issue gets, AT FILING TIME, the complete uniform label set (AGENTS.md §7): `backlog` + one or more category labels (`architecture`, `refactoring`, `testing`, `performance`, `ui`, `dx`, `ci`, `security`, `documentation`, `bug`, `enhancement`, `accessibility`, `storage`, `sync`, `reliability`, `observability`, `scaling`, `design`, `chore`) + exactly one of `p1`/`p2`/`p3` + exactly one of `effort:low`/`effort:medium`/`effort:high` + exactly one of `scope:existing`/`scope:new`; title prefixed `backlog:`; body a summary plus a permalink to the originating plan/report under `.artifacts/`. Use existing labels only; never act on another repository. Report the issue numbers.

This chunk's specific traps (the invariants that could silently break):
- The hamburger placement is byte-identical; y, the fly-out width, and
  the vertical rules unchanged; the stacking/light-dismiss/focus laws
  untouched; no test weakened; the golden is regenerated ONLY for the
  named file and ONLY with the stated cause — any other golden diff is
  a STOP (details: plan §3/§4/§6/§7).
- The branch's pre-warm build is queued behind a sibling lane under
  the memory-gate lock; a cargo command waiting on that lock is not
  hung — poll patiently and do useful read-only work between polls.

Ship. Your scope ends at PR-open: `git push -u origin
fix/ui-context-menu-flyout-flips-right`, open the PR to `main` with
`gh` (title `fix(ui): the submenu fly-out flips to the root panel's
right when the left does not fit (#1917)`, body = summary + a 'Render
review' section with the before → after of the regenerated golden
(name the file crates/taskboard-ui-slint/tests/goldens/labels-submenu-1.0-1000.png
and the region that moved: the labels fly-out from the left window
margin x≈8 to the right of the root panel x≈464, y 304-371) + test
evidence + `Closes #1917`), then STOP — do not watch checks, do not
merge, do not comment on or close issues, do not remove the worktree;
the dispatcher owns all of that. (The PR is GUI-visible: the dispatcher
merge-holds it for the operator's render review of the regenerated
golden — that review is the acceptance of the pixels.)

Report: verdict, findings (functional + discipline), what you fixed,
the PR URL, and the region-diff evidence you verified.
```
