# Stack-Detail Title Card-Border Inset + Centring — Implementation Plan (#1909)

- **Date:** 2026-12-20
- **Branch:** `fix/ui-stack-detail-title-padding`
- **Worktree:**
  `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-ui-stack-detail-title-padding`
- **Branch target dir (cold):**
  `CARGO_TARGET_DIR=/var/tmp/taskboard-target/fix-ui-stack-detail-title-padding`
- **Issues:** `#1909` (closes it at merge). No other issue touched.
- **Operator ruling (2026-12-13, recorded on #1909):** the stack-detail
  title box needs appropriate spacing on both sides of the card border,
  and stack titles in this view are **centred**, not left-aligned. The
  ruling is given; this plan only implements it.
- **UX Journey Plan (normative, accepted — no new plan needed):** this
  chunk is a ruled cosmetic repair of the existing stack-detail view
  (L3, D22); it adds no verb, badge, view, or setting, so
  `docs/ux_planning.org`'s activation rule does not demand a new
  journey plan. The owning accepted plans this chunk binds to:
  `.artifacts/plans/2026-11-14-task-lifecycle-ux-plan.md` (the accepted
  UX plan carrying the stack-detail view's rows: US-2's stack-detail
  toggle entry point `:130`, US-3's stack-detail activation entry point
  `:156` — untouched by this chunk, cited as the view's journey owner)
  and `.artifacts/plans/2026-12-13-atlas-surface-completions-plan.md`
  `:117` (the layout-atlas chunk-3 plan, PR #1882, that minted the
  `stack-view-1.0-1000` cell whose golden this chunk re-baselines).
  **Gate baseline on the UNCHANGED tree (this planning session):**
  `scripts/ux-coverage.sh .artifacts/plans/2026-11-14-task-lifecycle-ux-plan.md --gate`
  → exit 0, `checks: 84, FOUND: 62, MISSING: 0, AMBIGUOUS: 0, BOUND: 22,
  INVENTORY-MISS: 0, WAIVED: 0, UNNOMINATED: 0`. The gate needs **no
  new row** (it resolves plan nominations → code; this chunk adds no
  journey step).
- **Worktree HEAD at planning:** `afe0044c8`. Note: `origin/main` has
  moved 3 commits past the cut point (`1558d3852` + `98bf0947b` +
  `48e68b208` — the #2052/#2067 board-gutter round; disjoint files).
  Stage 3's standard rebase absorbs it; nothing here depends on it.
  All `file:line` anchors below are verified on `afe0044c8` in this
  worktree.

---

## 1. Scope

Exactly the ruled defect: in the stack-detail view the stack title's
text box spans the full card width with its glyph ink at the card's
left border stroke — the ink overlaps the stroke by ~1 px
(`stack-view.slint:58-64`; measured off the committed golden, §2). The
fix, per the ruling: the **title box** is inset by the sibling ring
containers' content token (`Theme.space-3`, §3) on **both** sides, and
the title text is **centred** within the inset box. Only the title row
changes: the task-card rows, the task viewport, the create field, and
the empty state keep today's geometry (§11). One committed golden pair
changes deliberately (§7); the PR is GUI-visible and is **merge-held
for the operator's render review** of the regenerated golden (§8).

## 2. Verified premises — re-located on this worktree's HEAD

| Claim | Anchor (verified this session) |
|---|---|
| The title element | `crates/taskboard-ui-slint/ui/views/stack-view.slint:58-64` — a bare `RoleText` (`role: Typography.heading`, `text: root.stack.title`, `wrap: word-wrap`), no name, no alignment override |
| Why it touches: the layout has no horizontal inset | `stack-view.slint:50-56` — the `VerticalLayout` inside the ring sets only `width/height: 100%` and `spacing: Theme.space-2`; **no padding-left/right**; the `ring := Rectangle` (`:43-48`) adds none either |
| The "card border" is the view's ring | `stack-view.slint:43-48` — `border-width: root.has-focus ? Theme.focus-ring-width : 0`, `border-color: Semantic.focus-ring`; the view self-focuses on mount (`init => self.focus()` `:40`), so the ring renders in practice and in the golden. Stroke width: `Theme.focus-ring-width = 2px * base-scale` (`ui/theme.slint:156`) |
| The mount adds nothing | `crates/taskboard-ui-slint/ui/app-window.slint:970-980` — `StackView` mounts bare in the key-root `VerticalLayout`; no wrapper, no padding |
| Left-alignment is the RoleText default | `ui/theme.slint:316-325` — `text-halign: left` default (`:319`), mapped to `horizontal-alignment` (`:324`) |
| The measured before-state, at scale 1.0 (sidecar) | `tests/goldens/stack-view-1.0-1000.geometry.toml` — title row `rect = { x = 0.000, y = 64.000, w = 1000.000, h = 20.000 }` (`:24-30`, `id = ""`, `label = "c"`); the card region `type = "StackView"`, `rect = { x = 0.000, y = 64.000, w = 1000.000, h = 813.000 }` (`:16-22`) |
| The measured before-state, in ink (committed PNG, pixel scan this session) | `tests/goldens/stack-view-1.0-1000.png` (1000×900): left border stroke x∈[0,2]; glyph ink bbox x∈[1,7], y∈[71,79] — **the ink starts inside the stroke band (gap ≈ −1 px; the box's left gap is 0)**. Right border stroke x∈[998,1000]; the box's right edge is 1000 — **right gap 0** (no ink there today: left-aligned single glyph). Top: stroke y∈[64,66], ink top y=71 — **5 px clear vertically; the vertical is NOT part of the defect** |
| The house token for "border → first content column" is `Theme.space-3` | Every sibling ring container insets its content: `ui/views/today-view.slint:672-684` (`ring := Rectangle` → `content := VerticalLayout { padding: Theme.space-3 }` `:682-683`); `ui/views/review-view.slint:337,342`; `ui/views/plan-next-day-view.slint:112,117`; the board columns' gutter rule #2052 is `Theme.space-3` on this tree (`ui/compositions/board-layout.slint:401-403`, the row's gutter padding — which the merged-but-post-cut `98bf0947b` re-homes into the viewport's own `x: Theme.space-3` inset, same value). Outliers, noted not followed: `task-view.slint:616-617` (space-2 horizontal), `settings-view.slint:932` (space-4). **space-3 is the majority + the just-ruled gutter value: ONE obvious reading** |
| Centring is already this view's posture for standalone text | `ui/widgets/empty-state.slint:14-21` — the EmptyState mounted by this very view (`stack-view.slint:66-69`) centres its `RoleText`s (`alignment: center` `:14`, `horizontal-alignment: center` `:19-20`). House centring spelling on a `RoleText` instance is `text-halign: center` (`ui/compositions/rule-list.slint:196`, `ui/compositions/focus-overlay.slint:125`, `ui/widgets/text-button.slint:196`, `ui/compositions/habits.slint:778`, `ui/widgets/rating-scale.slint:32`) |
| The atlas cell is unique | `tests/atlas/surfaces.rs:189-191` — `tier_s_cells![("stack-view-1.0-1000", STACK_VIEW_STATE)]`: the ONLY stack-view cell (reference axes 1.0/1000/900 `:169-175`); **no 0.5/1.5/2.0 cell, no light variant exists for this view** (goldens dir listing this session). Meta `:153-160` (fixture `golden_state_enriched_at(PINNED_NOW)`, escape = `NavNextView` ×2); capture job `:217-223`; test `the_stack_view_atlas_cell_holds` `:244-248` |
| The typed precondition asserts only the view enum | `tests/atlas/surfaces.rs:77-83` (`verify_stack_view` — `get_current_view() == View::StackDetail`; no geometry) |
| The capture pipeline's order | `tests/atlas/common.rs:114-168` — mount with `scale_settings(cell.scale)` `:124-134`; escape dispatch `:137-139`; `advance_time(0)` `:140`; typed verify `:145` (pre-resize); `set_window_size` `:146`; settle `:147`; snapshot `:151`; settled dump `:160`; PNG compare `:166`; sidecar verify `:167` |
| The sidecar is a live geometry pin | `tests/atlas/common.rs:248-261` — `verify_sidecar_against_capture` re-renders the committed sidecar from the fresh rows (substituting only the committed `capture` date, `:242-247`) and asserts byte-identity: the re-baselined rect pins on every future run |
| Regen mechanics | `tests/atlas/common.rs:281-284` (`TASKBOARD_REGEN_GOLDENS=1`), `:289-292` (`minted_capture_date` — UTC today), `:94-107` — `run_capture_job` ends with `assert!(!regen, "atlas cells regenerated — review the PNG + sidecar diff before landing")`: **a regen run of the cell test is EXPECTED to end in that assertion panic** (the review reminder); the artifacts are still written |
| Row schema for the new test | `tests/support/atlas_dump.rs:59-67` — `AtlasElement { id, label, role, type_name, rect: Rect { x, y, w, h }, opacity }` |
| The dump drops anonymous rows | `tests/support/atlas_dump.rs:55-58` — a row carrying neither `id` nor `label` is dropped. The title row survives today only via its LABEL (the fixture's stack name `"c"`); naming the element (§3) makes its addressing structural |
| No other golden mounts `StackView` | Grep this session: `tests/stack_demo_probe.slint` (preview-only, header `:2-7` "never asserted") and `tests/stack_window_max_probe.slint` (the severing probe; its only test `tests/probes/stack_window_max_probe_tests.rs:35` asserts the window max-width law, no title geometry) |
| Analyzer verdict: silent before AND after | `scripts/layout_review.py` — G2 judges consecutive-row sibling gaps and **skips touching intervals** (`gap <= GAP_TOUCH_EPS → continue`, `detect_g2` `:1248-1293`); G3 needs a rect crossing the window boundary (`detect_g3` `:1295-1335` — the title row touches but never crosses); G1 floors interactive roles only (`G1_INTERACTIVE_ROLES` `:376`, the heading is `Text`). The defect class (ink touching a border stroke) is invisible to G1–G3 — that is why the operator's eye, not the analyzer, caught it. The fix produces 12 px gaps = on-ladder (space-3), so G2 stays silent after |
| Inventory rows untouched | `tests/inventory/widget_policy_inventory.rs:139` pins `("views/stack-view.slint", "FocusScope {", 1)` — the fix adds no FocusScope; `tests/inventory/severing_census.rs:34-36` pins the `max-width` sever line `stack-view.slint:23` — untouched |
| Manifest row is content-stable | `tests/goldens/manifest.toml:649-653` — the stack-view row's fields (name/fixture/state/axes) are all unchanged by the fix → the regen upsert rewrites identical bytes |
| Accept-list impact | None: no `.slint` pin, no `scripts/mutation-accepted.txt` entry (and mutations are excluded from stage 2/3 by the 2026-12-16 ruling anyway) |
| Sibling PRs | #2067 (`fix/ui-board-columns-left-gutter`) is MERGED on `origin/main` but post-dates this branch's cut (`git log afe0044c8..origin/main` = its 3 commits); files disjoint (board-layout.slint + board goldens/sidecars — never `views/stack-view.slint` or `stack-view-*`). #2050 (dropdown.slint + its probes), #2073 (`app-window.slint` export block + a journey + mutation-accepted.txt), #2076 (labels_palette_journeys.rs), #2070 (adapter seams + harness.rs), #2071 (focus-overlay.slint + its goldens) — **none touches `views/stack-view.slint`, `tests/atlas/surfaces.rs`, or `stack-view-*` goldens** (`gh pr view <n> --json files`, this session). No re-baseline ordering constraint with any of them |

## 3. The ruled posture — DECIDED (no open design choice)

**INVARIANT (#1909, ruling 2026-12-13).** In the stack-detail view the
stack title's text box keeps **≥ `Theme.space-3`** between both of its
horizontal edges and the card region's edges, and the title text is
**horizontally centred** within that box (a long title wraps —
`wrap: word-wrap` stays — and each wrapped line centres within the
inset box; there is no elision to pin: `Text` with `word-wrap` never
elides).

**Scope decision — title-only, not layout-wide (recorded reason).** The
ruling names the *title box*; the operator's cell review flagged only
the title. Insetting the whole content layout (`padding-left/right` on
`stack-view.slint:50-56`) would also squeeze every `TaskCard` row, the
viewport, and the create field — visible geometry changes to surfaces
the operator accepted, and a golden diff far beyond the ruling.
Title-only achieves the complete ruled posture (with the box inset
symmetrically, centred-in-box == centred-in-card). The create field's
full-bleed surface is today's accepted posture everywhere (neutral
border-width is 0 — `ui/widgets/text-field.slint:120-121`; task-card
rows are full-bleed the same way) and is not a defect (§11).

**Token decision — `Theme.space-3` (recorded reason).** Every sibling
`ring := Rectangle`-bordered view container insets its content by
space-3 (today `today-view.slint:683`, review `:342`, plan-next-day
`:117`) and the board gutter rule #2052 is space-3. The two outliers
(task-view space-2 horizontal `:616-617`, settings space-4 `:932`) are
single surfaces against four space-3 siblings; the gutter ruling — the
most recent operator word on border-to-content spacing — is space-3.
Nothing is left to choose.

**The exact hunk** — `crates/taskboard-ui-slint/ui/views/stack-view.slint:58-64`,
replaced by:

```slint
            // #1909 (ruling 2026-12-13): the title box keeps the
            // sibling ring containers' content inset (Theme.space-3 —
            // today-view.slint, review-view, plan-next-day-view; the
            // board gutter rule) on both sides of the card border,
            // and the title is centred, not left-aligned (the
            // EmptyState posture this view already mounts). Naming the
            // element gives the sidecar row a structural id (today it
            // survives only via the fixture stack's name as its
            // label). wrap stays: a long title wraps, each wrapped
            // line centred within the inset box.
            HorizontalLayout {
                padding-left: Theme.space-3;
                padding-right: Theme.space-3;

                stack-title := RoleText {
                    role: Typography.heading;
                    text: root.stack.title;
                    text-halign: center;
                    // A D15 enabler: a long title wraps instead of
                    // forcing the layout min above the window floors.
                    wrap: word-wrap;
                }
            }
```

Properties that stay byte-identical: `role`, `text`, `wrap` (the D15
law, `stack-view.slint:61-63`); the row's vertical slot (the wrapper's
preferred height is the text's own — the `space-2` rhythm to the
viewport below is unchanged); the severing cap (`stack-view.slint:23`).
The wrapper stays unnamed (an anonymous layout row is dropped from the
dump — `atlas_dump.rs:55-58` — so the sidecar gains no wrapper row);
the RoleText gains the name `stack-title` → sidecar id
`StackView::stack-title`.

**Predicted after-state, at scale 1.0:** title row
`rect = { x = 12.000, y = 64.000, w = 976.000, h = 20.000 }` — left
gap 12 px, right gap 12 px, box centre 500 = region centre; the "c"
glyph ink moves from x∈[1,7] to ≈[496,504] (y unchanged). Every other
sidecar row byte-identical except the title row's re-sort (the
non-empty id sorts it into the `StackView::*` block).

## 4. Analyzer / inventory interplay — verdict: no trip, no fix, no edit

§2's rows: G1–G3 are silent on both sides of the change (touching gaps
are G2-exempt; no boundary crossing; non-interactive role). The
inventory rows (widget policy, severing census) are untouched by the
hunk. `docs/` needs no edit: no law text names the stack-detail
title's inset. No mockup sheet: the token is settled by the sibling
law and centring by the ruling — there is no option to propose
(AGENTS §7's mockup rule governs *proposing options*; there are none).

## 5. Tasks — commits in order (TDD)

1. **`docs(plan)`** — this file, before any code.
2. **`fix(ui): the stack-detail title sits inset and centred in its card (#1909)`**
   — ONE atomic commit (test + `.slint` hunk + regenerated golden pair;
   every commit green on its own, rebase-merge hygiene):
   - **Test first, RED demonstrated uncommitted** (the house TDD
     shape — the commit carries the green final state only). NEW test
     `the_stack_view_title_sits_inset_and_centred` in
     `tests/atlas/surfaces.rs`, immediately after
     `the_stack_view_atlas_cell_holds` (`:244-248`):
     - Driver-scoped like the self-test's spelling
       (`tests/atlas/harness_selftest.rs:33-40`):
       `support::driver::run(DriverOptions { headless_renderer:
       crate::HEADLESS_RENDERER }, |driver| { … })`.
     - The atlas cell's mount, copied with its reason (the
       duplication-gate law; the precedent is
       `mount_today_with_habit_at_quota`, `surfaces.rs:85-90` —
       `per_cell_capture` is the golden pipeline and cannot host a
       plain assertion): `common::mount_enriched_board()` state +
       `FakeEngine::channel` + `taskboard_ui_slint::mount(...)` with
       `common::scale_settings(1.0)` and the dummy seams (the exact
       arg shape: `common.rs:121-135`), `driver.bind`, the cell's
       two-press walk-in (`ActionId::NavNextView` ×2 —
       `surfaces.rs:157`), `driver.advance_time(0)`,
       `driver.set_window_size(1000, 900)`,
       `crate::settle_hooks::settle(driver, &handle, Trivial)`.
     - Then the settled dump `let rows =
       support::atlas_dump::dump_sorted(handle.window());` and the
       law's assertions (typed geometry, no text assertions):
       - region = the row with `type_name == "StackView"`;
       - title = the row with `type_name == "RoleText"` &&
         `role == "Text"` whose `rect.y` equals the region's `rect.y`
         (the sidecar pins both at 64.000 — exactly one row qualifies);
       - `title.rect.x - region.rect.x >= 12.0` and
         `(region.rect.x + region.rect.w) - (title.rect.x +
         title.rect.w) >= 12.0` (both sides; a floor, never a ceiling —
         `12.0` is `Theme.space-3` at scale 1.0, named as a local
         const with that comment);
       - `|(title.rect.x + title.rect.w/2) - (region.rect.x +
         region.rect.w/2)| <= 0.5` (centred; the G2 ladder-tolerance
         analogue).
     - The centred-glyph pixel contract itself rides the cell's PNG
       comparator (§7): the dump's rect is the text BOX; only the
       committed PNG pins the ink's position. That is the atlas
       corpus's role (the visual contract, `stack_demo_probe.slint:5-7`).
     - RED demonstration, before touching `.slint` (cold target dir —
       background + poll, §9):
       `scripts/memory-gate.sh env CARGO_TARGET_DIR=/var/tmp/taskboard-target/fix-ui-stack-detail-title-padding cargo nextest run -p taskboard-ui-slint the_stack_view_title_sits_inset_and_centred`
       → the inset assertions fail (today x − region.x = 0 < 12).
   - **The fix:** apply §3's hunk to `stack-view.slint`. Nothing else
     in the file changes.
   - **GREEN on the same command** (12 / 12 / centred).
   - **Golden regeneration** (only after GREEN — §7's protocol):
     `scripts/memory-gate.sh env CARGO_TARGET_DIR=/var/tmp/taskboard-target/fix-ui-stack-detail-title-padding TASKBOARD_REGEN_GOLDENS=1 cargo nextest run -p taskboard-ui-slint the_stack_view_atlas_cell_holds`
     — re-encodes `stack-view-1.0-1000.png`, re-renders the sidecar,
     upserts the manifest, and then ends in the expected
     `assert!(!regen, …)` panic (`common.rs:101-105`): that panic is
     the review reminder, not a failure to fix. The non-regen re-run
     of the same test must then pass.
   - **Region review** of the regenerated pair (§7), then the full
     gate (§9) and `python3 scripts/check_slint_tokens.py` (the hunk
     uses tokens only — no bare px).
3. No docs commits: no law doc, census, or UX-plan edit (§4, §8).

## 6. Named tests (exact)

| Test | Home | Status |
|---|---|---|
| `the_stack_view_title_sits_inset_and_centred` | `tests/atlas/surfaces.rs` (after `:248`) | NEW — the behavioral RED (fails on the unchanged tree: left/right insets 0 < 12, box centre at the region edge, not the middle); oracle = the settled atlas dump's geometry, typed, no text assertions |
| `the_stack_view_atlas_cell_holds` | `tests/atlas/surfaces.rs:244-248` | PASSES only after the §7 regeneration (deliberate golden change); non-regen run pins PNG + sidecar thereafter |
| `verify_stack_view` (typed precondition) | `tests/atlas/surfaces.rs:77-83` | UNCHANGED — the view-enum precondition stays; the geometry law lives in the NEW test |
| `the_manifest_bijects_with_the_golden_corpus` + harness self-tests | `tests/atlas/harness_selftest.rs` | UNCHANGED greens — the re-minted capture date and the re-sorted title row must re-render byte-identically (the sidecar determinism contract); any failure is a STOP |
| `the_stack_view_never_bounds_the_window_max_width` | `tests/probes/stack_window_max_probe_tests.rs:35` | UNCHANGED green — the severing law; the hunk adds no width constraint |
| widget-policy / severing / seam inventories | `tests/inventory/*` | UNCHANGED greens (§2's rows) |

Red→green: exactly one behavioral red (the new test's inset/centre
asserts), demonstrated uncommitted; every existing test green at every
step; the cell test goes red only after the `.slint` hunk (the golden
drift) and returns green with the regenerated pair in the same commit.

## 7. Goldens — the deliberate re-baseline ledger

Candidates enumerated by grepping the manifest + goldens dir for
stack-view: exactly ONE cell exists (`surfaces.rs:189-191`), and no
other golden mounts `StackView` (§2). The full ledger:

| Golden | Verdict | Cause |
|---|---|---|
| `tests/goldens/stack-view-1.0-1000.png` | **CHANGES (deliberate)** | The title glyph moves from the card's top-left corner (ink x∈[1,7], y∈[71,79], overlapping the 2 px border stroke) to the inset box's horizontal centre (≈x∈[496,504], y unchanged). Region A = the old glyph band padded (≈[0,12]×[64,92]); Region B = the new centre band padded (≈[488,512]×[64,92]); **every pixel outside A∪B must stay identical** (ring, toolbar, the task-card row, status bar). The pixel contract is now: the centred glyph, pinned by the comparator on every run |
| `tests/goldens/stack-view-1.0-1000.geometry.toml` | **CHANGES (deliberate)** | The title row: `id = ""` → `"StackView::stack-title"` (the §3 naming; today the row survives only via the fixture stack's name as its label — a fragile address), `rect` x 0→12, w 1000→976 (y/h unchanged); the row re-sorts into the `StackView::*` id block; the `capture` header re-mints to the regen date (absorbed by `verify_sidecar_against_capture`'s date substitution, `common.rs:242-247`). All other rows byte-identical |
| `tests/goldens/manifest.toml` | upserted, byte-identical | The regen pass re-records the row (`common.rs:228-235`); every field is constant (§2) |
| every other golden (172 files: 62 geometry sidecars + 110 PNGs; the corpus's 175th file, manifest.toml, is the row above) | byte-identical | None mounts `StackView`; the hunk touches no shared widget (`RoleText`/`HorizontalLayout` usage is local to this hunk). Any diff is a STOP |

**Regeneration + review protocol** (`docs/testing_strategy.org` §7
Tier 3 — golden regeneration is an explicit, reviewed step, never
CI-blessed):

1. Save the committed PNG aside (`git show HEAD:<path> > /var/tmp/planner-1909-scratch/…` — unique scratch names).
2. Regenerate ONLY this cell: the targeted regen command in §5 task 2 (never a whole-corpus `TASKBOARD_REGEN_GOLDENS=1` sweep — no encoder-version churn may ride this content change). The run's trailing `assert!(!regen, …)` panic is expected (§5).
3. Region diff (a short `python3 -I` PIL scan, review evidence only — not a committed test): compute the changed-pixel bounding boxes; every changed pixel falls inside A∪B; report the counts (inside A, inside B, outside) in the stage report.
4. `python3 scripts/layout_review.py --geometry <goldens-dir>` over the regenerated corpus: record the G1/G2/G3 verdict for the stack-view cell (expected: no finding, before and after — §4).
5. The sidecar's predicted title row (§3) is the review's checklist item, not a hand-edit: never hand-edit a golden or sidecar; the regen pass owns every byte.

**STOP rule:** if ANY golden outside this ledger diffs — or the region
diff shows changes outside A∪B — STOP and report (a renderer/font
change landed underneath; the dispatcher decides).

## 8. UX journey law + render review

- This chunk is a ruled cosmetic repair of the existing stack-detail
  view: no new verb, badge, view, or setting, so no new UX journey
  plan (the dispatch's own determination; the ruling is on record on
  #1909, 2026-12-13). The owning accepted plans are cited in the
  header; no UX-plan edit, no new gate rows.
- **Gate baseline (UNCHANGED tree, this planning session):**
  `scripts/ux-coverage.sh .artifacts/plans/2026-11-14-task-lifecycle-ux-plan.md --gate`
  → exit 0, `checks: 84, FOUND: 62, MISSING: 0, AMBIGUOUS: 0, BOUND:
  22, INVENTORY-MISS: 0, WAIVED: 0, UNNOMINATED: 0`. Stage 2 re-runs
  it before reporting done; stage 3 re-runs it (exit 0 expected; the
  gate is never CI).
- **Merge-hold for render review:** the PR is GUI-visible. The
  dispatcher holds the merge for the operator's review of the
  regenerated `stack-view-1.0-1000.png`. The PR body's "Render review"
  section states, in operator terms: BEFORE — the stack's title letter
  sits at the very top-left of the stack card, its glyph touching the
  card's left border line; AFTER — the title is centred at the top of
  the card with a 12 px breathing room to the border on both sides
  (and the same at every UI scale, the token being scale-proportional:
  `4px * base_scale` steps, `theme.slint:92-98`). Palette: the only
  committed cell of this view is dark-palette (no light stack-view
  cell exists in the atlas — §2); the ruling's geometry is
  palette-independent (position, not colour). That render review is
  the acceptance of the pixels, not a design question.

## 9. Gates

Identical to the house block (AGENTS §10) — restated in the stage
prompts' DISCIPLINE verbatim. Pre-commit hooks run automatically;
never `--no-verify`. The full suite ONLY as
`scripts/run-quality-gates.sh cargo nextest run --workspace`
(background + poll; flock-safe; ~4–6 min warm). No coverage trio
locally. Never `cargo mutants` (no runs; a `--list` listing is
allowed). **The branch target dir is COLD** (the dir
`/var/tmp/taskboard-target/fix-ui-stack-detail-title-padding` does not
exist yet): the first gated cargo command pays a full cold build of
the UI crate's test binary — run it in the background and do useful
read-only work between polls; keep every cargo command targeted
(`-p taskboard-ui-slint` + a test-name filter) so only what one
command needs builds. Disk is tight (~120 GiB free, floor 100 GiB):
no whole-corpus regen sweep, no coverage run, no extra builds. Commit
all landed work before any wait (flock deferral #879).

## 10. Risks

- **Silent drift into other goldens** (the biggest trap): any
  accidental edit to a shared widget (`RoleText`, `TaskCard`,
  `EmptyState`, `text-field`) would ripple across the whole corpus.
  Defense: the hunk is local to `views/stack-view.slint`; the ledger's
  STOP rule; the region diff.
- **The dump's title locator**: the new test locates the title as the
  region-top `RoleText`/`Text` row. If the fixture ever grew a second
  text row at the region's top edge the locator would break loudly
  (two candidates — assert exactly one), not silently. Prefer the
  loud form: assert the filtered set has exactly one row.
- **The sidecar re-sort**: the title row moves position when it gains
  the id; the determinism contract re-renders from live rows, so this
  is self-consistent — but the stage-2 diff review must expect the
  row to MOVE, not only to change (a "moved row" diff line is not a
  STOP condition; an unexplained extra/missing row is).
- **Cold-build cost**: §9's target-dir note; the RED and regen
  commands each rebuild the UI test binary after the `.slint` change
  (Slint recompiles the crate) — budget two warm-ups, background both.
- **Binding loops**: none — the hunk introduces static paddings and a
  constant alignment on an existing binding (`text: root.stack.title`
  unchanged).
- `check_slint_tokens.py`: the hunk uses `Theme.space-3` only — no
  bare lengths.

## 11. Explicit non-goals

- **Vertical (top) inset**: the title ink clears the top border stroke
  by 5 px (measured, §2) — the ruling names "both sides" (left/right);
  the vertical posture is not part of the defect and is not "fixed"
  here.
- **The create field's full-bleed surface** and the task-card rows'
  full-bleed posture: the accepted look of this cell; neutral fields
  draw no border (`text-field.slint:120-121`). Not a defect; untouched.
- **Layout-wide padding** on `stack-view.slint:50-56`: rejected in §3
  with the recorded reason (would move accepted task-row geometry
  beyond the ruling).
- The outlier insets of task-view (space-2) and settings (space-4):
  recorded, not harmonized — no drive-by token migration.
- No UX-plan edit, no law-doc edit, no census edit, no mockup sheet,
  no `stack_demo_probe.slint`/`stack_window_max_probe.slint` change.
- No new atlas cells (a 0.5/2.0 stack-view cell is the atlas matrix's
  business, not this fix's).

## 12. Stage-2 prompt (paste-ready)

```text
You are the stage-2 IMPLEMENTATION agent for the single-issue chunk
"#1909 — the stack-detail title touches the card's left border and is
left-aligned; the operator ruled (2026-12-13) for side padding + a
centred title" (branch fix/ui-stack-detail-title-padding).

Worktree: /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-ui-stack-detail-title-padding
(branch fix/ui-stack-detail-title-padding). Work ONLY inside this
worktree, on this branch. Recreate it only if missing:
git -C /home/viktoria/src/taskboard fetch origin --prune && git -C
/home/viktoria/src/taskboard worktree add -b
fix/ui-stack-detail-title-padding
../taskboard-WT-fix-ui-stack-detail-title-padding origin/main — if the
branch exists, recreate it ON the branch
(git worktree add ../taskboard-WT-fix-ui-stack-detail-title-padding
fix/ui-stack-detail-title-padding), never on main.

Read first: AGENTS.md; the stage-1 plan
.artifacts/plans/2026-12-20-stack-detail-title-padding-plan.md IN THE
WORKTREE (it is the full spec: §2 verified premises with file:line,
§3 the ruled invariant + the exact hunk + the scope/token decisions,
§5 the task list, §6 the named tests, §7 the golden ledger +
regeneration protocol); docs/testing_strategy.org §7 (golden
regeneration is an explicit, reviewed step). The issue: gh issue view
1909 --repo D4id4los/taskboard.

Implement exactly per the plan, TDD-first:

1. Write the test FIRST: the_stack_view_title_sits_inset_and_centred
   in crates/taskboard-ui-slint/tests/atlas/surfaces.rs, right after
   the_stack_view_atlas_cell_holds (plan §5 task 2's first bullet has
   the full recipe: the driver::run spelling, the cell-mount copy with
   its named reason, the structural locator (exactly-one assertion),
   the >= 12.0 both-side insets, the <= 0.5 centre tolerance; typed
   geometry oracles only — never label/status/log text; no sleeps).
2. Demonstrate the RED uncommitted (cold target dir — background +
   poll):
   scripts/memory-gate.sh env
   CARGO_TARGET_DIR=/var/tmp/taskboard-target/fix-ui-stack-detail-title-padding
   cargo nextest run -p taskboard-ui-slint
   the_stack_view_title_sits_inset_and_centred
   must fail on the inset asserts (today title.x - region.x = 0).
3. Land the fix: apply the plan §3 hunk to
   crates/taskboard-ui-slint/ui/views/stack-view.slint:58-64 — the
   HorizontalLayout wrapper (padding-left/right: Theme.space-3), the
   named stack-title := RoleText with text-halign: center, role/text/
   wrap byte-identical, the #1909 comment. NOTHING else in the file
   changes (the VerticalLayout at :50-56, the ring at :43-48, the
   severing cap at :23, the viewport, the create field — untouched).
4. Green on the same command; then regenerate the ONE golden cell per
   plan §7:
   scripts/memory-gate.sh env
   CARGO_TARGET_DIR=/var/tmp/taskboard-target/fix-ui-stack-detail-title-padding
   TASKBOARD_REGEN_GOLDENS=1 cargo nextest run -p taskboard-ui-slint
   the_stack_view_atlas_cell_holds
   The run is EXPECTED to end in the harness's
   assert!(!regen, "atlas cells regenerated — review …") panic — that
   is the review reminder, not a failure. Review the pair per §7's
   protocol: save the committed PNG aside, region-diff with a
   python3 -I PIL scan (changed pixels only inside ≈[0,12]x[64,92] ∪
   [488,512]x[64,92]; report inside-A/inside-B/outside counts); check
   the sidecar's title row reads id = "StackView::stack-title",
   rect = { x = 12.000, y = 64.000, w = 976.000, h = 20.000 } and that
   all other rows are byte-identical (the title row re-sorting into
   the StackView::* id block is expected). Re-run the test WITHOUT
   TASKBOARD_REGEN_GOLDENS — it must pass. Then
   python3 scripts/layout_review.py --geometry over the goldens dir
   and record the stack-view verdict (expected: no finding — plan §4).
   If ANY golden outside {stack-view-1.0-1000.png,
   stack-view-1.0-1000.geometry.toml} diffs, manifest.toml changes
   content, or the region diff shows pixels outside A∪B: STOP and
   report. Never hand-edit a PNG or a sidecar.
5. Commit ONE atomic commit (test + hunk + regenerated pair), subject:
   fix(ui): the stack-detail title sits inset and centred in its card
   (#1909), body = the invariant in one paragraph + the golden note.
   No WIP noise; the tree builds and passes hooks at that commit.
6. Run the full gate (below) and make it green. Also
   python3 scripts/check_slint_tokens.py. Re-run
   scripts/ux-coverage.sh
   .artifacts/plans/2026-11-14-task-lifecycle-ux-plan.md --gate
   (exit 0 expected; the gate is never CI).

DISCIPLINE (binding — docs/agent_dispatch.org §2 is the law):

- A subagent is killed after ~600s without observable activity: no command may run silently for long. Anything expected over ~3 minutes runs with the Bash tool's `run_in_background`, polled with short checks and useful work between polls; no sleep-loop pollers. Commit all landed work BEFORE any wait.
- Every cargo invocation goes through `scripts/memory-gate.sh <command>` (full suites only through `scripts/run-quality-gates.sh cargo nextest run --workspace` — never the bare `scripts/run-quality-gates.sh`, whose no-argument mode appends the coverage trio); never a bare cargo command, never `--no-verify`. Set `CARGO_TARGET_DIR=/var/tmp/taskboard-target/<branch-slug>` explicitly (a slash in the branch name becomes `-`).
- Gate: the pre-commit hooks (automatic) plus `scripts/run-quality-gates.sh cargo nextest run --workspace` (flock-safe, ~4–6 min warm; background + poll). No coverage trio locally (`cargo llvm-cov …` is CI's oracle). Never run `cargo mutants` (a `--list` listing is allowed; no runs) — mutation testing is dedicated-chunk work only.
- Flock deferral (#879): when the gate lock is contended and no other useful work remains, never block — commit all landed work, report "gate deferred: lock held by <holder>", and end the stage; the dispatcher runs the gate.
- Work only inside the worktree named above, on its branch.
- Out-of-scope findings become `backlog:` GitHub issues in `D4id4los/taskboard` the moment they are found (search first: `gh issue list --repo D4id4los/taskboard --state open --search "<terms>"`; comment on the existing issue instead of duplicating). Every NEW issue gets, AT FILING TIME, the complete uniform label set (AGENTS.md §7): `backlog` + one or more category labels (`architecture`, `refactoring`, `testing`, `performance`, `ui`, `dx`, `ci`, `security`, `documentation`, `bug`, `enhancement`, `accessibility`, `storage`, `sync`, `reliability`, `observability`, `scaling`, `design`, `chore`) + exactly one of `p1`/`p2`/`p3` + exactly one of `effort:low`/`effort:medium`/`effort:high` + exactly one of `scope:existing`/`scope:new`; title prefixed `backlog:`; body a summary plus a permalink to the originating plan/report under `.artifacts/`. Use existing labels only; never act on another repository. Report the issue numbers.

This chunk's specific traps (the invariants that could silently break):
- The fix is TITLE-ONLY: the VerticalLayout (:50-56) gains NO padding;
  task-card rows, the viewport, the create field, and the empty state
  keep today's geometry (plan §3's scope decision, §11). A layout-wide
  padding "fix" is a finding, not an improvement.
- The hunk is local to views/stack-view.slint: any edit to a shared
  widget (RoleText/TaskCard/EmptyState/text-field/theme.slint) ripples
  the corpus — the ledger's STOP rule (plan §7) applies.
- role/text/wrap on the title stay byte-identical (the D15 law,
  stack-view.slint:61-63); the severing cap (:23) untouched; the
  window-max probe test must stay green.
- The regen is ONLY the_stack_view_atlas_cell_holds and ONLY with the
  stated cause (plan §7); the regen run's trailing assert panic is
  expected; a whole-corpus TASKBOARD_REGEN_GOLDENS=1 sweep is a
  finding (encoder churn). Never hand-edit a golden/sidecar/manifest.
- No test weakened; no text assertions; the new test's locator asserts
  exactly one candidate row (fail loudly, not ambiguously).
- No push, no PR — shipping is stage 3's job. Never push to or merge
  main.

Report: the RED evidence, per-gate results, the golden region-diff
counts (inside A, inside B, outside A∪B), the sidecar title-row
before/after, the layout_review verdict, the ux-coverage gate line,
any deviation from the plan and why, and any backlog issue numbers.
```

## 13. Stage-3 prompt (paste-ready)

```text
You are the stage-3 REVIEW agent for the single-issue chunk "#1909 —
the stack-detail title touches the card's left border and is
left-aligned; the operator ruled (2026-12-13) for side padding + a
centred title" (branch fix/ui-stack-detail-title-padding).

Worktree: /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-ui-stack-detail-title-padding
(branch fix/ui-stack-detail-title-padding). Work ONLY inside this
worktree, on this branch; recreate it on the branch if missing (never
on main; see the stage-2 prompt's recreate spelling).

Read first: AGENTS.md; the stage-1 plan
.artifacts/plans/2026-12-20-stack-detail-title-padding-plan.md IN THE
WORKTREE (§3 the ruled invariant + the exact hunk + the recorded
scope/token decisions, §4 the analyzer verdict, §6 the named tests,
§7 the golden ledger + review protocol, §10 the risks);
docs/testing_strategy.org §7. The issue: gh issue view 1909 --repo
D4id4los/taskboard.

Begin by rebasing onto main: git fetch origin --prune, then rebase the
branch onto origin/main (origin/main is 3 commits past this branch's
cut point — the #2052/#2067 board-gutter round; files are disjoint, so
no conflict is expected; AGENTS §8's rebase dance applies if anything
stacked landed), push --force-with-lease only if the rebase rewrote
history.

Review the full branch diff (git diff origin/main...HEAD after the
rebase) against the plan, then verify functionally:

1. The hunk at crates/taskboard-ui-slint/ui/views/stack-view.slint
   matches plan §3 EXACTLY: the HorizontalLayout wrapper with
   padding-left/right: Theme.space-3; stack-title := RoleText with
   text-halign: center; role: Typography.heading, text:
   root.stack.title, wrap: word-wrap byte-identical to the old row;
   the #1909 comment. Confirm nothing else moved: the VerticalLayout
   (:50-56), the ring (:43-48), the severing cap (:23), the task
   viewport, the create field, app-window.slint (:970-980), and every
   shared widget (theme.slint, task-card.slint, empty-state.slint,
   text-field.slint) must be diff-clean.
2. The test: the_stack_view_title_sits_inset_and_centred exists in
   tests/atlas/surfaces.rs, uses the settled-dump geometry oracle
   (typed; no text assertions), asserts BOTH-side insets >= 12.0 and
   centre tolerance <= 0.5 with an exactly-one locator, and its mount
   block carries the duplication-gate reason comment. verify_stack_view
   (:77-83) is unchanged.
3. The goldens: exactly the ledger — stack-view-1.0-1000.png (the
   glyph moved from the corner to the centre band; region diff
   clean outside A∪B — re-run the python3 -I PIL scan yourself against
   the parent commit's blob) and stack-view-1.0-1000.geometry.toml
   (title row id "StackView::stack-title", rect x=12 w=976 y=64 h=20;
   other rows byte-identical; the row re-sort and the re-minted
   capture date are expected). manifest.toml byte-identical. Any other
   golden diff is a FINDING. Run
   python3 scripts/layout_review.py --geometry over the goldens dir
   and confirm the stack-view cell carries no G1/G2/G3 finding
   (plan §4).
4. Re-run scripts/ux-coverage.sh
   .artifacts/plans/2026-11-14-task-lifecycle-ux-plan.md --gate (exit
   0 expected; the gate is never CI).
5. Re-run the full gate suite yourself (below); any failure is a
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
- Title-only scope: a layout-wide padding or any task-row geometry
  drift is a FINDING (plan §3/§11).
- Golden ledger exactness: exactly one PNG + one sidecar change, with
  the §7 causes; manifest byte-identical; everything else byte-clean.
  Never hand-edit a golden; never accept a whole-corpus regen sweep.
- role/text/wrap byte-identical (the D15 law); the severing cap
  untouched; the window-max probe test green.
- The rebase onto origin/main absorbs the #2052/#2067 round — files
  are disjoint; a conflict there means someone re-based wrong: STOP
  and report instead of resolving blind.

Ship. Your scope ends at PR-open: `git push -u origin
fix/ui-stack-detail-title-padding`, open the PR to `main` with `gh`
(title `fix(ui): the stack-detail title sits inset and centred in its
card (#1909)`, body = summary + a 'Render review' section in operator
terms: BEFORE — the stack title's letter sits at the very top-left of
the stack card, touching the card's left border line; AFTER — the
title is centred at the top of the card with 12 px clearance to the
border on both sides (the dark-palette reference cell
crates/taskboard-ui-slint/tests/goldens/stack-view-1.0-1000.png is the
committed before/after evidence; the spacing is scale-proportional) +
test evidence + `Closes #1909`), then STOP — do not watch checks, do
not merge, do not comment on or close issues, do not remove the
worktree; the dispatcher owns all of that. (The PR is GUI-visible: the
dispatcher merge-holds it for the operator's render review of the
regenerated golden — that review is the acceptance of the pixels.)

Report: verdict, findings (functional + discipline), what you fixed,
the PR URL, and the region-diff evidence you verified.
```
