# Board Columns Left-Gutter Mid-Scroll Clip — Implementation Plan (#2052)

- **Date:** 2026-12-20
- **Branch:** `fix/ui-board-columns-left-gutter`
- **Worktree:**
  `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-ui-board-columns-left-gutter`
- **Branch target dir:**
  `CARGO_TARGET_DIR=/var/tmp/taskboard-target/fix-ui-board-columns-left-gutter`
- **Issues:** `#2052` (closes it at merge). Advances, does not close:
  `#1932` (§1's relationship decision: this chunk executes #1932's
  already-ruled viewport right-edge rung; #1932 stays open for its
  board-BAR strip ruling).
- **Origin:** issue `#2052`; §3.1's last bullet of
  `.artifacts/plans/2026-12-20-board-bar-edge-clips-plan.md` on local
  branch `fix/ui-board-bar-edge-clips` (unpushed; read via
  `git show`, never checked out).
- **UX Journey Plan:** `.artifacts/plans/2026-12-03-m2a-move-to-gap-and-board-scroll-ux-plan.md`
  — the accepted plan that owns the board columns row's overflow-scroll
  journeys (origin ruling 40a, `#1365`): US-74 (the seek), US-75 (the
  re-clamp), US-76 (the scrollbar affordance; the manifest's own
  board-overflow state string cites its W-16 row). This chunk is a bug
  fix of that surface's clip edges — it adds no verb, badge, view, or
  setting, so no new journey plan is written; the gate baseline is
  recorded in §8 and must reproduce identically.
- **Worktree HEAD at planning:** `1d74e4c73` = `origin/main` tip. All
  `file:line` anchors below are verified on THIS HEAD by reading (no
  build, no render); the analyzer and UX-gate baselines were run on
  this tree this session (§7 step 4, §8).

---

## D. DECISION GATE — verdict: PLANNED (no operator ruling needed)

The GUI design law's one question: **is there a fix that is
pixel-identical AT REST (fitting regime and at rest in the overflow
regime) and only moves where cards clip mid-scroll?** — **YES.** Move
the left gutter's ownership from the row's `padding-left` band into the
viewport's own x-inset, and (as the same arithmetic move) the right
gutter's ownership from the row's `padding-right` band into the
viewport's width inset:

```slint
columns-row := Flickable {
    x: Theme.space-3;
    width: parent.width - 2 * Theme.space-3;   // was: width: 100%
```

and on the inner layout (`board-layout.slint:399-403`) delete
`padding-left: Theme.space-3;` and `padding-right: Theme.space-3;`
(`padding-bottom` stays; `spacing` stays).

**The at-rest identity proof** (all claims re-derived from the code
anchors in §2):

1. Every visible child of the columns layout is left-packed at an
   explicit width (`width: column.width-px`, `board-layout.slint:479`;
   the GhostOpener locked 40px, `ghost-opener.slint:49-52`). A child's
   window-space x is `viewport-x + padding-left + content-offset`.
   The change maps `(viewport-x, padding-left) = (0, 12) → (12, 0)` —
   the sum is constant 12, so **every card, gap and the add-column
   ghost keep their exact at-rest window x in both regimes.** Widths
   are untouched: the resolver reads `window.get_window_w()`
   (`models.rs:2219`), never the viewport (the D-1365a law), and no
   Rust line changes (§3).
2. The right frame at rest: the rightmost child (the ghost) is the
   layout's slack absorber, and its right edge is
   `viewport-x + viewport-width − padding-right = 12 + (W−12·2) − 0 = W−12`
   — the same `W−12` it paints at today. The 12px band `[W−12, W)`
   today shows through the transparent `padding-right` band
   (`columns-scroll` declares no background); after the change that
   band is simply outside the viewport and shows the same board
   background. **Identical pixels.** Symmetrically the left band
   `[0, 12)`: today the transparent `padding-left` band, after the
   change outside the viewport. Same background either side.
3. The scroll range is invariant: reachable `content-x` is
   `[width − content-width, 0]`; both terms shrink by exactly 24px
   (viewport `W → W−24`; intrinsic `pl + Σ + gaps + pr + ghost` loses
   `pl + pr = 24`), so the range endpoints are unchanged. A board
   scrolled to either end lands at the same offset as before; only
   where the clip edge sits moves (that is the fix).
4. The scrollbar-mount condition is invariant:
   `columns-row.content-width > columns-row.width`
   (`board-layout.slint:921`) holds iff the intrinsic width exceeds
   the viewport, and both sides shift by 24 — the strip mounts under
   exactly the same regimes as today (fitting: never; overflow: as
   today). In the fitting regime the equality is exact: the resolver
   targets `row_w = W − (2·space-3 + space-3·count + affordance)`
   (`models.rs:2216-2219`), so the post-change intrinsic is
   `0 + row_w + space-3·count + (space-6+space-2) = W − 24 = viewport
   width` — `>` is false, no spurious strip, no dead scroll range.
   The 2026-11-25 law "in the fitting regime the layout's intrinsic
   width equals the viewport" (`board-layout.slint:342-344`) holds
   verbatim after the change.
5. What the mid-scroll gutter BAND shows: the board/window background
   behind the transparent `columns-scroll` Rectangle — the same paint
   #1932's right-edge rung produces in its gutter (its §3.1:
   "a 12px window-background gutter"). The band is chrome, not a new
   look; mid-scroll appearance is the bug fix's intended outcome.

**The overflow regime's at-rest RIGHT cut moves 999 → 988.** That is
not a new decision: it is exactly the rung #1932's plan §3.1 already
records as DECIDED ("the overflow cut moves to x≈988 behind a 12px
gutter, no Rust change"). This chunk adopts it (§1); every other
at-rest pixel in the corpus is byte-identical (§7's ledger: exactly one
golden changes).

## 1. Scope and the #1932 relationship — decision: (a), this chunk lands BOTH viewport edges

This chunk touches the same `columns-row` lines #1932's §3.1 targets.
**Decision (a): this PR lands the viewport's two edges together** —
the left-edge fix of #2052 plus the right-edge rung decided in #1932
§3.1 — and **#1932's plan §3.1 is superseded.** The dispatcher records
the supersession on #1932 (this chunk's agent does not edit that plan
or comment on the issue). After this lands, #1932's PR shrinks to its
board-BAR strip fix (its §3.2, gated on its Q1 inset-rung ruling) plus
the `labels-submenu-1.0-1000.png` re-baseline — **zero file overlap**
with this branch.

**Why (a):** under (b) both PRs edit `board-layout.slint:356-358` and
both regenerate `board-overflow-1.0-1000.png` (one of the two golden
states is stale between the PRs, and the second must rebase and
re-baseline again). Under (a) there is one mechanism — the viewport
owns both gutters; the gutters' ownership moves out of the row's
padding into the viewport inset in one commit — one golden, one
regeneration, no source overlap left for #1932.

**Correction the dispatcher must carry to #1932 (material):** #1932's
§3.1 proof subtracts the add-column affordance from the fitting
content width ("Fitting content-width = Σwidths + gaps + 2·space-3 =
window_w − 40"), but the affordance IS a child of the columns layout —
`add-col-ghost := GhostOpener` inside the `HorizontalLayout`
(`board-layout.slint:900-906`), width-locked at
`space-6 + space-2 = 40px` (`ghost-opener.slint:49-52`). The correct
fitting intrinsic is `2·space-3 + row_w + space-3·count + 40 = W`
exactly (the 2026-11-25 comment `board-layout.slint:342-344` says so).
Consequently **#1932's width-only spelling (`width:
parent.width - Theme.space-3`, `x: 0`, row paddings unchanged) would
mount the scrollbar and a 12px dead scroll range on EVERY fitting
board** (`content-width W > width W−12`), regressing every fitting
board golden — its §3.1 "stays false" conclusion is wrong, and this
chunk's combined spelling (both paddings move into the inset) is the
correct implementation of #1932's DECIDED EFFECT (right clip one
space-3 inside the window edge; fitting-regime pixel identity). The
§D proof's items 3–4 are the corrected form.

**PR #2051 ordering (dispatcher note):** held PR #2051
(`fix/ui-context-menu-flyout-flips-right`) regenerates
`labels-submenu-1.0-1000.png` — a different file and region from this
chunk's single golden (`board-overflow-1.0-1000.png`). No conflict,
no ordering constraint between #2051 and this branch. (Only #1932's
later PR overlaps #2051's golden, as its own plan already records.)

## 2. Verified premises — re-located on this worktree's HEAD (`1d74e4c73`)

| Claim | Anchor (read this session) |
|---|---|
| The populated regular leg spans the window | `board-layout.slint:310-321` — `VerticalLayout { width: 100%; spacing: space-2; … }` |
| The columns strip's positioning parent is a transparent Rectangle | `board-layout.slint:355` — `columns-scroll := Rectangle {` declares NO background; the gutter bands show the board background behind it |
| The viewport spans the full width today | `board-layout.slint:356-358` — `columns-row := Flickable { width: 100%; height: 100%; }` (no explicit `x` → 0) |
| The re-clamp writes FROM width/content-width | `board-layout.slint:371-384` — two `changed` handlers clamp `content-x` into `[width − content-width, 0]`; "the min/max pair inverts and the clamp resolves to 0" in the fitting regime (`:365-367`) |
| The left gutter today is the row's padding-left band | `board-layout.slint:399-403` — `columns := HorizontalLayout { spacing: space-3; padding-left: space-3; padding-right: space-3; padding-bottom: space-3; }`; the padding is INSIDE the scrolled content, so it scrolls away mid-scroll (the bug) |
| Column widths are explicit model px | `board-layout.slint:479` — `width: column.width-px` (the stretch machinery is dead on this row, r4 D5) |
| The trailing affordance is a layout child, 40px locked | `board-layout.slint:900-906` (`add-col-ghost := GhostOpener` after the `for`), `ghost-opener.slint:49-52` (`min-width == max-width == space-6 + space-2` for `GhostOrientation.column`) |
| The resolver reads the WINDOW, never the viewport | `models.rs:2210-2242` (`board_row`); `models.rs:2215-2218` (chrome = `2·space-3 + space-3·count + (space-6+space-2)`); `models.rs:2219` (`window.get_window_w()`); `app-window.slint:725` (`window-w: root.width / 1px`); D-1365a law: the oracle input must not change (`.artifacts/plans/2026-11-25-severing-geometry-completions-plan.md:216,398`) |
| Σ resolved widths == row_w when minimums fit | `models.rs:2190-2199` (the `BoardRow` doc); `widths.rs:79` (`resolve_row`); the readability floor 120px `widths.rs:22` |
| The focus-seek reads window space and clamps to the reachable range | `board-layout.slint:432-472` — `left-w = self.absolute-position.x − columns.absolute-position.x + content-x`, `view = columns-row.width`, `min-x = view − content-width`, both arms clamp to `[min-x, 0]`; all terms are viewport-relative, so an inset viewport needs no change here (the absolute positions shift with the box together) |
| W-1 (in-viewport click-out) fills the viewport | `board-layout.slint:393-398` — `TouchArea { width: 100%; height: 100%; enabled: root.flow-open; }` — its coverage shrinks to the inset viewport (the recorded delta, §10) |
| W-2 (board-level click-out) covers the WHOLE board beneath everything | `board-layout.slint:227-232` — `TouchArea { width: 100%; height: 100%; enabled: root.flow-open; }` declared at lowest z — flow-open clicks in the new gutter bands still route `board-dead-zone-clicked` via W-2 exactly as they route via W-1 today |
| The scrollbar is a sibling of the Flickable, reads its parent | `board-layout.slint:921-943` — mount iff `content-width > width` (`:921`); track `x: space-2; width: parent.width − 2·space-2` (`:922-924`, spans `[8, W−8]` unchanged); thumb width `parent.width²/content-width`, x from `−content-x/(content-width − width)` (`:929-942`) |
| Tokens | `theme.slint:92-99` — the space ladder; `space-2 = 8px` (`:93`), `space-3 = 12px` (`:94`), `space-6 = 32px` (`:97`); scale-multiplied (`base-scale`) |
| The overflow capture is the ONLY overflow-regime golden and never scrolls | `golden_visuals.rs:1712-1753` — `the_board_overflow_scrollbar_golden_holds`, fixture `golden_state_with_stacks(8)` (`:1726`), width 1000 (`:1742`), the capture only dispatches `NavFocusBoard` (no scroll input; `content-x = 0` at commit); grep-verified: no `content-x`/`FocusScrollHint` use anywhere in `golden_visuals.rs`; manifest entry `tests/goldens/manifest.toml:505-509`; the file has NO geometry sidecar (journeys golden, PNG only) |
| The overflow golden's geometry at rest (arithmetic, scale 1.0, W=1000) | `row_w = 1000 − 24 − 96 − 40 = 840 < 8·120` → all 8 columns clamp to the 120 floor (`widths.rs:22`); card 1 window x = 12; card 8 spans `[936, 1056]` → severed at 999 today (the C1 finding `region = {x=999, y=164, w=1, h=32}` in the §7 baseline run); content-width = `12 + 960 + 96 + 12 + 40 = 1120` today → `1096` after; reachable range `−120` today → `−120` after |
| The probe suite exists and is the lowest-layer host | `tests/probes/columns_seek_probe_tests.rs` (mounted via `tests/probe_composition.rs:55-56`, `#[path]` mod; binary `--test probe_composition`); it mounts the REAL `BoardLayout` (`tests/columns_seek_probe.slint:20-28`) with literal-width column models, drives the scroll through the production `FocusScrollHint` edge (`land_column`, `:148-154`), and reads geometry via the driver element query (`find_all_by_id_on`, `:33-49, :159-166`) — the established seam; NO out-property seams are needed (this corrects #1932's plan §5 task 2, which proposed new `columns-viewport-x/-width` seams) |
| The mutation accept-list has no pins this change could invalidate | `scripts/mutation-accepted.txt` (290 lines): grep for `widths`, `board_row`, `board-layout`, `models.rs:22` → no matches; the only taskboard-ui-slint entries are `presentation.rs` text-constant unkillables (`:49-64`) |
| The analyzer is advisory-only | `scripts/layout_review.py:5-9` — "it never gates — no CI wiring, no nextest test, no pre-commit hook" |

**Corrections to the issue text (#2052):**

1. The issue's two-sided candidate — "viewport `x: Theme.space-3;
   width: parent.width - 2*Theme.space-3`" with the row paddings
   left in place — is worse than the issue says: it does not merely
   shift fitting boards +12px right, it also **mounts a spurious
   scrollbar and a 24px dead scroll range on every fitting board**
   (fitting content-width `W` > viewport `W−24`, `board-layout.slint:921`).
   The at-rest-neutral treatment REQUIRES moving the gutters'
   ownership: delete the row's `padding-left`/`padding-right` in the
   same commit (§D).
2. "at rest the row's `padding-left: Theme.space-3` band is the left
   gutter" — verified (`board-layout.slint:401`); and the symmetric
   right gutter is the `padding-right` band (`:402`) — the issue does
   not name it, but the same ownership move applies to both (§1).
3. The issue's line anchors (`board-layout.slint:355-403`,
   `src/models.rs:2211-2243`) hold on this HEAD exactly.

**Correction to #1932's plan (§1 carries it):** its §3.1 fitting
content-width arithmetic excludes the 40px GhostOpener child; corrected
proof in §D items 3–4; its width-only spelling would regress fitting
boards (spurious scrollbar + dead range).

## 3. The decided fix (complete diff shape)

`crates/taskboard-ui-slint/ui/compositions/board-layout.slint` — the
ONLY production file:

1. `:356-358` the Flickable:
   ```slint
   columns-row := Flickable {
   x: Theme.space-3;
   width: parent.width - 2 * Theme.space-3;
   height: 100%;
   ```
   with a comment recording the law: both gutters are the viewport's
   own inset; the row's horizontal padding moved here (#2052, the
   #1932 rung's corrected spelling); the fitting-regime intrinsic
   `W − 24` equals this width exactly (no spurious strip, no dead
   range); the resolver stays window-fed (D-1365a).
2. `:399-403` the layout: delete `padding-left: Theme.space-3;` and
   `padding-right: Theme.space-3;` (keep `spacing` and
   `padding-bottom`).
3. `:344-346` the stale prose: "The width resolver's oracle input is
   UNCHANGED (D-1365a): it reads the viewport width app-side" — the
   resolver reads the WINDOW width (`models.rs:2219`); reword to say
   the window (a comment-only tidy riding the same commit; it protects
   the invariant this fix leans on).

NOTHING else changes: `src/models.rs`, `src/widths.rs`,
`src/adapter/*`, `ui/app-window.slint`, the compact leg
(`board-layout.slint:958+`), the dropdown legs, W-1/W-2 declarations,
the scrollbar block, the seek handler — all diff-clean. A Rust diff
(including test-support Rust beyond `tests/probes/columns_seek_probe_tests.rs`)
is a STOP.

## 4. Laws interplay — verdicts

- **Token lint** (`scripts/check_slint_tokens.py`): `Theme.space-3`
  arithmetic only; two padding lines deleted. Clean.
- **D-1365a** (the resolver's oracle input must not change): satisfied
  vacuously — zero Rust change; the viewport inset cannot couple the
  resolver (it reads `window.get_window_w()`, `models.rs:2219`).
- **The 2026-11-25 fitting law** ("the layout's intrinsic width equals
  the viewport", `board-layout.slint:342-344`): preserved exactly
  (§D item 4).
- **R-2 (no new click/drag threshold, m2a plan §R-2)**: no gesture
  machinery touched. The recorded micro-delta: a horizontal pan/fling
  STARTING inside the 12px left (or right) gutter band no longer
  reaches the Flickable (the band is outside the viewport; W-2 is a
  plain TouchArea). Flow-open CLICK-OUT still routes (via W-2,
  `board-layout.slint:227-232`). This is the same band behavior
  #1932's right-edge rung already introduces on the right; the two
  edges stay symmetric. Accepted; recorded for the render review.
- **US-74/US-75 journeys (seek + re-clamp)**: the seek math
  (`board-layout.slint:432-472`) and the re-clamp handlers
  (`:371-384`) are written entirely in viewport-relative terms
  (`columns-row.width`, `content-width`, absolute-position deltas) —
  self-consistent under the inset; §6 re-anchors three existing probe
  asserts and adds the scrolled-gutter pin.
- **US-76 (the scrollbar affordance)**: mount condition invariant
  (§D item 4); the track span `[8, W−8]` unchanged (it reads its
  parent `columns-scroll`, not the viewport) — it now overhangs BOTH
  viewport edges by 4px symmetrically (the cosmetic nuance #1932's
  §3.1 already accepted on the right; `#1359`'s centralized scrollbar
  remains the future subject). The thumb's width fraction uses
  `content-width` (1120 → 1096 in the overflow golden) — the thumb
  widens ≈19px (≈864 → ≈883 at the golden's geometry); its x stays
  0 at rest. Recorded in §7's region protocol.
- **The C1 severing law** (analyzer C1, runs at the window edge): the
  board-overflow right-edge finding disappears (the cut is 12px
  inside); no new edge run appears anywhere (§7 step 4's oracle).
- **The empty-board CTA precedent** (`board-layout.slint:277-282`,
  #1932 §4): unchanged — the compact/empty legs have no columns
  viewport.

## 5. Tasks — commits in order (TDD)

1. **`docs(plan)`** — this file, before any code (this commit).
2. **`fix(ui): the board columns viewport gutters both window edges mid-scroll (#2052)`**
   — ONE atomic commit (tests + fix + the regenerated golden; every
   commit green on its own, rebase-merge hygiene):
   - **Tests first, RED demonstrated uncommitted** (§6): add the four
     new pins and the three anchor corrections to
     `tests/probes/columns_seek_probe_tests.rs`, then run the RED
     command below — the three inset pins fail on their geometry
     asserts, everything else (including the anchor-corrected tests,
     which are updated together with the pins and are expected GREEN
     only after the fix — `a_landing_in_the_fitting_regime_rearms_nothing`,
     `us75_s1`, `us75_s2` fail on the unchanged tree under their
     corrected anchors exactly as they would have failed under the old
     anchors post-fix) stays as recorded.
   - **The fix** (§3's three edits). Nothing else in the file.
   - **GREEN on the targeted set** (the RED command's filter) — all
     four new pins pass, the three re-anchored tests pass, and the
     untouched suite members (`a_landing_in_a_clipped_column_seeks_the_row`,
     `us74_s1`, `us74_s2`, `us76_s1`, `us76_s2`) stay green unmodified.
   - **Golden regeneration** — exactly one golden, explicit and
     reviewed (§7).
   - **Corpus verification** — the §7 step 4 analyzer oracle.
   - **UX gate self-check** — §8's counts identical.
3. **PR body** (stage 3) carries: the before/after analyzer counts
   (6 → 5 fix-now), the one-golden ledger with its region notes, the
   recorded pan-from-band micro-delta, and the #1932 supersession
   note (the dispatcher records it on #1932; the PR advances #1932
   but closes only #2052 — `Closes #2052`, a "Refences #1932" line,
   no `Closes #1932`).

## 6. Named tests (exact) — all in `tests/probes/columns_seek_probe_tests.rs`

The suite's existing fixture is reused verbatim: `run_probe(&[500.0,
500.0, 500.0], …)` — the 1000×900 window (`:87`), three 500px columns
(Σ 1500 + chrome → the overflow regime), the scroll driven through the
production `FocusScrollHint` edge (`land_column`, `:148-154`), geometry
read through the driver element query (`find_all_by_id_on(window,
"BoardLayout::columns-row")` for the Flickable's box — the same idiom
the suite already uses for `BoardLayout::columns` (`:33-49`) and
`BoardLayout::columns-scrollbar` (`:388`)). New helper:
`columns_viewport_box(window) -> (f32, f32)` returning the
`columns-row` element's `(absolute_position().x, size().width)`.

| Test | Kind | Oracle (typed lengths only) | RED shape on the unchanged tree |
|---|---|---|---|
| `the_columns_viewport_insets_off_the_left_window_edge` | NEW pin (this issue's rung) | at rest: `viewport_x >= 12.0` (`Theme.space-3` at the probe's base scale; the constant documented, the suite's existing precedent `us76_s1` hardcodes window-edge constants) | `viewport_x == 0.0` (`width: 100%`, no `x`) → FAILS |
| `the_columns_viewport_insets_off_the_right_window_edge` | NEW pin (#1932 §3.1's decided rung, folded here; supersedes that plan's `the_columns_viewport_stops_short_of_the_window_edge`) | at rest: `viewport_x + viewport_width <= 1000.0 - 12.0` | `0 + 1000 = 1000 > 988` → FAILS |
| `the_scrolled_columns_keep_the_left_gutter` | NEW pin (the bug's live posture) | `land_column(window, 2)` (scrolls right); assert `columns_layout_window_x < viewport_x` (a real scrolled offset — the layout box rides left of the viewport origin) AND `viewport_x >= 12.0` still (the clip origin is scroll-invariant) | the gutter assert fails today (`viewport_x == 0`) → FAILS |
| `the_columns_cards_keep_their_at_rest_origin` | NEW regression guard (GREEN today BY DESIGN — it pins the at-rest identity this plan proves) | at rest, overflow fixture: the FIRST `BoardLayout::drop-zone`'s window x (`drop_zone_rects`, `:159-166`) `== 12.0` | passes unchanged today and after the fix; any future edit that moves the at-rest content origin turns it RED |
| `a_landing_in_the_fitting_regime_rearms_nothing` (`:128-144`) | ANCHOR CORRECTION | `x == 0.0` → `x == viewport_x` (the law "no dead scroll range: the layout box rides AT the viewport origin" — constant-free, exact under any inset) | under the corrected anchor it fails on the unchanged tree exactly as intended for a behavior-driving test (the box moves to 12 only after the fix) |
| `us75_s1_content_shrink_reclamps_the_offset_no_dead_space` (`:273-308`) | ANCHOR CORRECTION | the reachable-range bound `x >= 1000.0 - content_width` → `x >= (viewport_x + viewport_width) - content_width`; the fitting pin `x == 0.0` → `x == viewport_x` | same: fails pre-fix, green post-fix |
| `us75_s2_viewport_growth_reclamps_toward_zero` (`:314-335`) | ANCHOR CORRECTION | `x == 0.0` → `x == viewport_x` | same |

Untouched, expected green unmodified (verified numerically against the
post-change geometry: viewport `[12, 988]`, content-width 1524,
reachable `[-548, 0]`, seek col 2 → `content-x = −548`, layout box x =
−536): `a_landing_in_a_clipped_column_seeks_the_row` (`x < 0` holds at
−536; the `x >= -550.0` slack bound holds with margin — left as-is,
its message's constant noted as pre-change slack), `us74_s1`
(both bounds hold), `us74_s2` (both bounds hold; the
`second_content_left + x` sums now carry a +12 box term — true but
imprecise; left as-is, noted in §10), `us76_s1`, `us76_s2` (strip
presence/band asserts — the track span is parent-fed and unchanged).

These are coordinate-anchor corrections, not weakenings: every
corrected assert states the SAME law ("no dead scroll range",
"the offset stays within the reachable range") in viewport-relative
terms, and each is strictly exact (the old spelling silently assumed
the viewport origin is the window origin).

**RED demonstration** (before touching `board-layout.slint`):

```sh
scripts/memory-gate.sh env CARGO_TARGET_DIR=/var/tmp/taskboard-target/fix-ui-board-columns-left-gutter \
  cargo nextest run -p taskboard-ui-slint --test probe_composition \
  the_columns_viewport the_scrolled_columns the_columns_cards \
  a_landing us74 us75 us76
```

→ the three inset pins (and the three re-anchored tests) fail on their
geometry asserts; `us74_s1`, `us74_s2`, `us76_s1`, `us76_s2` green.
Record the output. **GREEN** = the same command all-green after the
fix.

## 7. Goldens — the deliberate re-baseline ledger

**Exactly ONE PNG changes corpus-wide:
`crates/taskboard-ui-slint/tests/goldens/board-overflow-1.0-1000.png`**
(the only overflow-regime capture; journeys golden, no geometry
sidecar; manifest entry `manifest.toml:505-509`, state string
unchanged — the fixture and walk are identical). Every other golden —
all fitting-regime board cells (atlas `board-0.5-*`, `board-1.0-*`,
`board-1.5-*`, `board-2.0-*` PNG + sidecar pairs; journeys
`board-1.0-1000`, `board-light-*`, `board-empty`, `board-drag-indicator`,
`confirm-strip-*`, `kiosk-board-*`, `labels-submenu`, all compact
`board-3.0-*`/600-width cells, `capture-overlay-*`) and every non-board
golden — is **byte-identical; any diff is a STOP** (§D's at-rest
identity; the compact leg has no columns viewport at all).

**Implementation addendum (2026-12-20; stage-2 corpus finding, ruled
into the ledger by the dispatcher):** the sidecars of the ATLAS BOARD
CELLS join this ledger as a mechanical re-baseline. The at-rest
identity held empirically — every atlas PNG compare passed and the
regenerated PNGs are byte-identical — but the atlas dump's
`dedupe_instances` (`tests/support/driver.rs`) collapses element
instances with identical geometry, and the viewport inset makes
`columns-row`'s box distinct from its parent `columns-scroll` for the
first time, so each re-rendered sidecar truthfully gains the
`BoardLayout::columns-row` row. The harness regen
(`TASKBOARD_REGEN_GOLDENS=1 … the_board_atlas_cells`; by-design
failure at `tests/atlas/common.rs:104`) changed exactly ten files, all
of them board sidecars: the eight viewport-bearing cells
`board-{0.5,1.0,1.5,2.0}-{1000,1500}` (+9/−1 each — the harness's
clock-derived `capture` date byte (`minted_capture_date`,
`common.rs:289`; the D-4 contract's "one clock-derived byte",
substituted per file on verify) plus the 8-line row), and the two
compact-leg 600-width cells `board-0.5-600`, `board-1.0-600` (+1/−1 —
the capture byte only; the compact leg has no columns viewport, so no
row exists to add). No PNG, no manifest row, no non-board sidecar, and
no other corpus file changed; `verify_sidecar_against_capture`
substitutes each file's own `capture` date, so mixed capture dates
verify.

Expected region diffs in the ONE changing golden (1000×900, scale 1.0;
`python3 -I` PIL scans, review evidence only):

1. **The right cut**: the 8th card's severing column moves from x=999
   to x=987/988; the band `[988, 1000)` becomes the 12px
   board-background gutter (the #1932 rung's decided outcome).
2. **The scrollbar thumb** widens ≈19px at its right end (≈864 → ≈883;
   `content-width` 1120 → 1096 in the width fraction,
   `board-layout.slint:929-933`); its x stays 0 (the golden's rest
   state). Track span `[8, 992]` unchanged.
3. Everything else — in particular the left card edge at x=12, the
   board-bar band, and the dead-zone/click-out surfaces — pixel-identical.

**Regeneration protocol** (`docs/testing_strategy.org` §7 — explicit,
reviewed, never CI-blessed; a regen run rewrites the PNG and then
FAILS the run by design, `golden_visuals.rs:36-41` — never read as a
pass):

1. Save the committed artifact aside first
   (`git show HEAD:<path> > /tmp/…`).
2. Regenerate ONLY the named golden:
   ```sh
   scripts/memory-gate.sh env CARGO_TARGET_DIR=/var/tmp/taskboard-target/fix-ui-board-columns-left-gutter \
     TASKBOARD_REGEN_GOLDENS=1 cargo nextest run -p taskboard-ui-slint \
     --test journey_suites the_board_overflow_scrollbar_golden_holds
   ```
   (the harness upserts the manifest row; the state string is
   unchanged). NEVER a whole-corpus sweep; never hand-edit a PNG.
3. Region review (PIL scan): the ONLY diff bands are (1) and (2)
   above. ANY other changed pixel: STOP and report.
4. **Analyzer oracle** — before-counts recorded on THIS tree this
   session (`python3 -I scripts/layout_review.py
   crates/taskboard-ui-slint/tests/goldens --out <file>`):
   **111 goldens, 2405 findings — 6 fix-now, 1704 accept-as-legacy,
   695 fix-later** (identical to #1932's recorded baseline). After the
   change + regeneration: **fix-now 6 → 5** — the
   `board-overflow-1.0-1000` right-edge C1 GONE
   (`region = {x=999, y=164, w=1, h=32}` in the before-TOML); the four
   #1910 rail entries and the labels-submenu finding REMAIN (they are
   #1932's/#1910's subjects — not this chunk's scope); **no new
   fix-now anywhere** (a run at the new cut or in the gutter band is a
   STOP). The board-overflow LEFT-edge C1 accept-as-legacy entry
   (`x=0, y=68, h=4` — the board-bar strip band) is #1932 §3.2's
   surface and must persist unchanged. `--self-test` stays green.
5. Findings bookkeeping — nothing to update: the analyzer is
   advisory-only (`layout_review.py:5-9`); the committed dated
   findings snapshots are not edited; the PR body carries the counts.

## 8. UX journey law + gate baseline

- The owning accepted plan:
  `.artifacts/plans/2026-12-03-m2a-move-to-gap-and-board-scroll-ux-plan.md`
  (ruling 40a, `#1365`): US-74 (the seek), US-75 (the re-clamp),
  US-76 (the scrollbar affordance) own the columns row's overflow
  scroll step; wiring rows W-9–W-11 name this suite. This chunk adds
  no verb, badge, view, or setting (the clip edges of an existing
  surface move) — no new journey plan, no new rows, and the new pins
  are descriptively named (no `us*` nominations).
- **Gate baseline on the UNCHANGED tree (this session):**
  `scripts/ux-coverage.sh .artifacts/plans/2026-12-03-m2a-move-to-gap-and-board-scroll-ux-plan.md --root .`
  → `checks: 55, FOUND: 52, MISSING: 0, AMBIGUOUS: 0, BOUND: 3,
  INVENTORY-MISS: 0, WAIVED: 0, UNNOMINATED: 0`. Stage 2 re-runs it as
  the self-check (`--gate` on the same spelling), stage 3 re-runs it;
  **the counts must be IDENTICAL** — any drift is a STOP. The gate is
  never CI.

## 9. Gates

Identical to the house block (AGENTS §10), restated verbatim in the
stage prompts' DISCIPLINE. Pre-commit hooks run automatically; never
`--no-verify`. The full suite ONLY as
`scripts/run-quality-gates.sh cargo nextest run --workspace`
(background + poll; flock-safe). No coverage trio locally. Never
`cargo mutants` (no runs; a `--list` listing is allowed — none needed
here: the accept-list has no pins in this change's paths, §2).
`scripts/layout_review.py` and `scripts/ux-coverage.sh` are script
tools — they never need cargo or the gate.

## 10. Risks — the invariants that could silently break

- **Corpus drift**: exactly one golden may change (§7). The atlas
  board cells' sidecars, the compact cells, and every non-board golden
  are byte-identical — any diff is a STOP. (The light-palette trap
  #1932 carried does not exist here: nothing shifts at rest.)
  (Implementation correction, 2026-12-20: the atlas board sidecars are
  NOT all byte-identical — the identity held for pixels and for every
  geometry row except the newly-distinct `columns-row`; the ruled
  re-baseline is §7's addendum.)
- **The fitting-regime equality**: the no-spurious-scrollbar proof
  rides on `intrinsic_new == viewport width` (integer arithmetic at
  integral scales; at fractional window widths the resolver's `u32`
  truncation, `models.rs:2220-2221`, keeps `intrinsic_new ≤ viewport`
  — `>` still false). If ANY fitting board golden grows the scrollbar
  strip, or `us76_s2` goes red, the equality is broken — STOP.
- **The scroll range must stay exact**: reachable `[-120, 0]` at the
  overflow golden's geometry before and after. If `us75_s1`/`us75_s2`
  need bounds looser than the reachable range, the algebra is broken —
  STOP.
- **Pan-from-band micro-delta** (§4): horizontal flings starting in a
  12px edge band no longer pan the row; click-out unaffected (W-2).
  Accepted, recorded in the PR body. If review wants the pan back, the
  fix is a flow-open band TouchArea relaying to the Flickable — its own
  decision, not this chunk's.
- **`us74_s2`'s imprecision** (§6): its viewport-entry bounds remain
  true but carry a `+viewport_x` slack term after the change. If a
  future inset > 250px ever lands, its upper bound could go brittle —
  the reviewer's note, not this chunk's change.
- **The stale D-1365a prose** (§3 item 3): comment-only; if the reword
  grows beyond the sentence, drop it from this chunk and file it
  separately.
- **Binding cycles**: the Flickable's `x` reads a constant token; the
  width reads the parent; the handlers write `content-x` from
  `width`/`content-width` (the recorded binding-loop-safe law) — no
  new dependencies.

## 11. Explicit non-goals

- #1932's board-BAR strip fix (its §3.2 + Q1 ruling) — untouched here;
  this PR merely ADVANCES #1932.
- #1910's compact rail (its four fix-now findings persist by design).
- #2051's fly-out flip (no shared file).
- The scrollbar track's 4px two-sided overhang (accepted; `#1359`).
- The pan-from-band gesture restore (§4/§10; recorded, not built).
- No law-doc edit, no census edit, no UX-plan edit, no mockup sheet,
  no analyzer change, no new backlog issue (nothing out-of-scope
  surfaced; the #1932 correction travels through the dispatcher).

## 12. Stage-2 prompt (paste-ready)

```text
You are the stage-2 IMPLEMENTATION agent for the single-issue chunk
"#2052 — the board columns row cuts cards at the LEFT window edge
mid-scroll; land the at-rest-neutral two-sided viewport gutter (which
also executes #1932's already-decided right-edge rung at its corrected
spelling)" (branch fix/ui-board-columns-left-gutter).

Worktree: /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-ui-board-columns-left-gutter
(branch fix/ui-board-columns-left-gutter). Work ONLY inside this
worktree, on this branch. Recreate it only if missing:
git -C /home/viktoria/src/taskboard fetch origin --prune && git -C
/home/viktoria/src/taskboard worktree add -b fix/ui-board-columns-left-gutter
../taskboard-WT-fix-ui-board-columns-left-gutter origin/main — if the
branch exists, recreate it ON the branch (git worktree add
../taskboard-WT-fix-ui-board-columns-left-gutter
fix/ui-board-columns-left-gutter), never on main.

Read first: AGENTS.md; the stage-1 plan
.artifacts/plans/2026-12-20-board-columns-left-gutter-plan.md IN THE
WORKTREE (it is the full spec: §D the at-rest identity proof, §1 the
#1932 relationship + the material correction to its §3.1 arithmetic,
§2 verified premises with file:line, §3 the exact diff shape, §6 the
named tests with RED shapes and the anchor corrections, §7 the
one-golden ledger + regeneration protocol + analyzer oracles, §10 the
traps). The issue: gh issue view 2052 --repo D4id4los/taskboard.

Implement exactly per the plan, TDD-first:

1. Write the tests FIRST (plan §6) in
   crates/taskboard-ui-slint/tests/probes/columns_seek_probe_tests.rs:
   the four new pins (the_columns_viewport_insets_off_the_left_window_edge,
   the_columns_viewport_insets_off_the_right_window_edge,
   the_scrolled_columns_keep_the_left_gutter,
   the_columns_cards_keep_their_at_rest_origin) plus the three anchor
   corrections (a_landing_in_the_fitting_regime_rearms_nothing, us75_s1,
   us75_s2 — viewport-relative bounds; typed lengths only, never text).
   A small columns_viewport_box helper reads the
   "BoardLayout::columns-row" element's absolute x and width (the
   suite's existing find_all_by_id_on idiom). NO out-property seams on
   BoardLayout; NO new probe files.
2. Demonstrate the RED uncommitted (plan §6's command):
   scripts/memory-gate.sh env
   CARGO_TARGET_DIR=/var/tmp/taskboard-target/fix-ui-board-columns-left-gutter
   cargo nextest run -p taskboard-ui-slint --test probe_composition
   the_columns_viewport the_scrolled_columns the_columns_cards a_landing
   us74 us75 us76 — the three inset pins and the three re-anchored
   tests fail on their geometry asserts; us74_s1/us74_s2/us76_s1/us76_s2
   stay green. Record the output.
3. Land the fix (plan §3 — the ONLY production edits, all in
   crates/taskboard-ui-slint/ui/compositions/board-layout.slint):
   columns-row gains x: Theme.space-3 and width: parent.width -
   2 * Theme.space-3 (:356-358); the columns HorizontalLayout loses
   padding-left and padding-right (:399-403, padding-bottom and
   spacing stay); the :344-346 D-1365a prose is reworded to "the
   WINDOW width". NOTHING else. src/models.rs, src/widths.rs, the
   adapters, app-window.slint, the compact leg, the scrollbar block,
   the seek handler: all diff-clean. A Rust production diff is a STOP.
4. Green on the targeted set (the same command all-green), then
   regenerate ONLY the one golden with the plan §7 step 2 command
   (TASKBOARD_REGEN_GOLDENS=1 … the_board_overflow_scrollbar_golden_holds;
   the regen run failing afterwards is by design). NEVER a corpus
   sweep; never hand-edit a PNG. Region-scan the regenerated PNG per
   §7 step 3 (python3 -I PIL scans, evidence only): the right cut
   999→987/988 with the 12px gutter, the thumb ≈+19px wider, EVERYTHING
   else pixel-identical — in particular the first card at x=12.
5. Verify the §7 step 4 oracles: python3 -I
   scripts/layout_review.py crates/taskboard-ui-slint/tests/goldens
   --out /tmp/findings-after.toml — fix-now 6 → 5 (the
   board-overflow-1.0-1000 right-edge C1 gone), the four #1910 entries
   and the labels-submenu finding intact, the board-overflow left band
   accept-as-legacy entry (x=0, y=68) unchanged, NO new fix-now
   anywhere; record the exact counts. layout_review.py --self-test
   green.
6. Re-run the UX gate self-check and compare to the plan §8 baseline:
   scripts/ux-coverage.sh
   .artifacts/plans/2026-12-03-m2a-move-to-gap-and-board-scroll-ux-plan.md
   --gate --root . — the counts must be IDENTICAL (checks 55, FOUND
   52, MISSING 0, AMBIGUOUS 0, BOUND 3); any drift is a STOP.
7. Commit ONE atomic commit (tests + fix + the regenerated golden +
   the manifest upsert), subject: fix(ui): the board columns viewport
   gutters both window edges mid-scroll (#2052), body = the mechanism
   in two short paragraphs (the ownership move + the corrected #1932
   arithmetic) + the one-golden ledger + the analyzer counts. No WIP
   noise; the tree builds and passes hooks at that commit.
8. Run the full gate (below) and make it green. Also python3
   scripts/check_slint_tokens.py.

DISCIPLINE (binding — docs/agent_dispatch.org §2 is the law):

- A subagent is killed after ~600s without observable activity: no
  command may run silently for long. Anything expected over ~3 minutes
  runs with the Bash tool's `run_in_background`, polled with short
  checks and useful work between polls; no sleep-loop pollers. Commit
  all landed work BEFORE any wait.
- Every cargo invocation goes through `scripts/memory-gate.sh
  <command>` (full suites only through
  `scripts/run-quality-gates.sh cargo nextest run --workspace` — never
  the bare `scripts/run-quality-gates.sh`, whose no-argument mode
  appends the coverage trio); never a bare cargo command, never
  `--no-verify`. Set
  CARGO_TARGET_DIR=/var/tmp/taskboard-target/fix-ui-board-columns-left-gutter
  explicitly.
- Gate: the pre-commit hooks (automatic) plus
  `scripts/run-quality-gates.sh cargo nextest run --workspace`
  (flock-safe, ~4–6 min warm; background + poll). No coverage trio
  locally (`cargo llvm-cov …` is CI's oracle). Never run
  `cargo mutants` (a `--list` listing is allowed; no runs) — mutation
  testing is dedicated-chunk work only.
- Flock deferral (#879): when the gate lock is contended and no other
  useful work remains, never block — commit all landed work, report
  "gate deferred: lock held by <holder>", and end the stage; the
  dispatcher runs the gate.
- Work only inside the worktree named above, on its branch.
- Out-of-scope findings become `backlog:` GitHub issues in
  D4id4los/taskboard the moment they are found (search first:
  gh issue list --repo D4id4los/taskboard --state open --search
  "<terms>"; comment on the existing issue instead of duplicating).
  Every NEW issue gets, AT FILING TIME, the complete uniform label set
  (AGENTS.md §7): `backlog` + one or more category labels
  (`architecture`, `refactoring`, `testing`, `performance`, `ui`,
  `dx`, `ci`, `security`, `documentation`, `bug`, `enhancement`,
  `accessibility`, `storage`, `sync`, `reliability`, `observability`,
  `scaling`, `design`, `chore`) + exactly one of `p1`/`p2`/`p3` +
  exactly one of `effort:low`/`effort:medium`/`effort:high` + exactly
  one of `scope:existing`/`scope:new`; title prefixed `backlog:`; body
  a summary plus a permalink to the originating plan/report under
  `.artifacts/`. Use existing labels only; never act on another
  repository. Report the issue numbers.

This chunk's specific traps (the invariants that could silently break):
- ONLY board-overflow-1.0-1000.png changes. Every other golden — the
  atlas board cells AND their sidecars, the compact cells, the light
  palette, labels-submenu, every non-board golden — must be
  byte-identical; any diff there is a STOP.
- The first card's at-rest origin stays at x=12 in EVERY regime; the
  fitting regime gains NO scrollbar strip (the §D equality proof); the
  reachable range stays exactly [-120, 0] at the overflow golden's
  geometry. If any of these move, the algebra is broken — STOP.
- No test weakened: the three anchor corrections restate the same laws
  viewport-relative; every other existing test is unmodified and
  green; the_columns_cards_keep_their_at_rest_origin is green today
  BY DESIGN (the identity guard).
- The labels-submenu golden and the board-bar strip are #1932's
  surface — untouched. The four #1910 rail findings persist — do not
  "fix" them here.
- Token lint stays clean: Theme.space-3 arithmetic only
  (python3 scripts/check_slint_tokens.py).
- No push, no PR — shipping is stage 3's job. Never push to or merge
  main.

Report: the RED evidence, per-gate results, the exact regenerated
artifact list, the region-scan counts, the layout_review before/after
counts, the ux-coverage counts vs the §8 baseline, any deviation from
the plan and why.
```

## 13. Stage-3 prompt (paste-ready)

```text
You are the stage-3 REVIEW agent for the single-issue chunk "#2052 —
the board columns viewport gutters both window edges (the at-rest-
neutral left-edge fix + #1932's decided right-edge rung at its
corrected spelling)" (branch fix/ui-board-columns-left-gutter).

Worktree: /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-ui-board-columns-left-gutter
(branch fix/ui-board-columns-left-gutter). Work ONLY inside this
worktree, on this branch; recreate it on the branch if missing (never
on main; see the stage-2 prompt's recreate spelling).

Read first: AGENTS.md; the stage-1 plan
.artifacts/plans/2026-12-20-board-columns-left-gutter-plan.md IN THE
WORKTREE (§D the at-rest identity proof, §1 the #1932 relationship +
the material correction, §3 the exact diff shape, §6 the named tests,
§7 the one-golden ledger + analyzer oracles, §10 the traps). The
issue: gh issue view 2052 --repo D4id4los/taskboard; also check
whether #1932 has landed or moved (this PR advances it; the dispatcher
records the supersession).

Review the full branch diff (git diff origin/main...HEAD) against the
plan, then verify functionally:

1. The fix matches plan §3 EXACTLY: board-layout.slint's columns-row
   x: Theme.space-3 + width: parent.width - 2 * Theme.space-3; the
   columns layout's padding-left/padding-right REMOVED (spacing and
   padding-bottom intact); the :344-346 D-1365a prose reworded to the
   window. Confirm src/models.rs, src/widths.rs, the adapters,
   app-window.slint, the compact leg, W-1/W-2, the scrollbar block,
   and the seek handler are diff-clean. Any Rust production diff is a
   STOP.
2. The tests (plan §6): the four new pins + the three anchor
   corrections exist in tests/probes/columns_seek_probe_tests.rs,
   assert typed geometry only (never text), and the RED demonstration
   is recorded in the stage-2 report. No test weakened anywhere in the
   diff: the three corrections restate the same laws viewport-relative;
   every other existing test unmodified and green.
3. The corpus: git shows EXACTLY board-overflow-1.0-1000.png changed
   (+ the manifest upsert if the harness wrote one). Region-verify it
   per §7 step 3 (python3 -I PIL scans): right cut at 987/988 with the
   12px background gutter [988, 1000); thumb ≈864 → ≈883; the first
   card still at x=12; EVERY other pixel identical. Every other golden
   in the corpus byte-identical — any diff is a STOP.
4. The oracles: python3 -I scripts/layout_review.py
   crates/taskboard-ui-slint/tests/goldens --out
   /tmp/findings-after-stage3.toml and scripts/layout_review.py
   --self-test. Expected: fix-now 6 → 5 (the board-overflow right-edge
   C1 gone), the four #1910 entries and the labels-submenu finding
   intact, the board-overflow left-band accept-as-legacy entry
   unchanged, NO new fix-now anywhere; record the exact counts for the
   PR body.
5. The UX gate: scripts/ux-coverage.sh
   .artifacts/plans/2026-12-03-m2a-move-to-gap-and-board-scroll-ux-plan.md
   --gate --root . must match the plan §8 baseline exactly (checks 55,
   FOUND 52, MISSING 0, AMBIGUOUS 0, BOUND 3). The gate is never CI.
6. Quality: python3 scripts/check_slint_tokens.py clean; the branch's
   commits are clean (one docs(plan) + one atomic fix commit, no WIP
   noise, subjects per the house format).

Your scope ends at PR-open: `git push -u origin <branch>`, open the PR
to `main` with `gh` (title `fix(ui): the board columns viewport
gutters both window edges mid-scroll (#2052)`, body = summary + the
render-review section (the one golden's before → after region notes:
the right cut, the thumb, the unchanged left edge) + the recorded
pan-from-band micro-delta + the layout_review before/after counts +
test evidence + `Closes #2052` and a `Refs #1932` line noting the
supersession of its §3.1 spelling), then STOP — do not watch checks,
do not merge, do not comment on or close issues, do not remove the
worktree; the dispatcher owns all of that.

DISCIPLINE (binding — docs/agent_dispatch.org §2 is the law):

- A subagent is killed after ~600s without observable activity: no
  command may run silently for long. Anything expected over ~3 minutes
  runs with the Bash tool's `run_in_background`, polled with short
  checks and useful work between polls; no sleep-loop pollers. Commit
  all landed work BEFORE any wait.
- Every cargo invocation goes through `scripts/memory-gate.sh
  <command>` (full suites only through
  `scripts/run-quality-gates.sh cargo nextest run --workspace` — never
  the bare `scripts/run-quality-gates.sh`, whose no-argument mode
  appends the coverage trio); never a bare cargo command, never
  `--no-verify`. Set
  CARGO_TARGET_DIR=/var/tmp/taskboard-target/fix-ui-board-columns-left-gutter
  explicitly.
- Gate: the pre-commit hooks (automatic) plus
  `scripts/run-quality-gates.sh cargo nextest run --workspace`
  (flock-safe, ~4–6 min warm; background + poll). No coverage trio
  locally (`cargo llvm-cov …` is CI's oracle). Never run
  `cargo mutants` (a `--list` listing is allowed; no runs) — mutation
  testing is dedicated-chunk work only.
- Flock deferral (#879): when the gate lock is contended and no other
  useful work remains, never block — commit all landed work, report
  "gate deferred: lock held by <holder>", and end the stage; the
  dispatcher runs the gate.
- Work only inside the worktree named above, on its branch.
- Out-of-scope findings become `backlog:` GitHub issues in
  D4id4los/taskboard the moment they are found (search first:
  gh issue list --repo D4id4los/taskboard --state open --search
  "<terms>"; comment on the existing issue instead of duplicating).
  Every NEW issue gets, AT FILING TIME, the complete uniform label set
  (AGENTS.md §7): `backlog` + one or more category labels
  (`architecture`, `refactoring`, `testing`, `performance`, `ui`,
  `dx`, `ci`, `security`, `documentation`, `bug`, `enhancement`,
  `accessibility`, `storage`, `sync`, `reliability`, `observability`,
  `scaling`, `design`, `chore`) + exactly one of `p1`/`p2`/`p3` +
  exactly one of `effort:low`/`effort:medium`/`effort:high` + exactly
  one of `scope:existing`/`scope:new`; title prefixed `backlog:`; body
  a summary plus a permalink to the originating plan/report under
  `.artifacts/`. Use existing labels only; never act on another
  repository. Report the issue numbers.

This chunk's specific traps (the invariants that could silently break):
- ONLY board-overflow-1.0-1000.png may differ in the golden corpus;
  anything else (compact cells, sidecars, light palette, non-board
  goldens) is a STOP.
- No production Rust diff; no app-window.slint diff; the compact leg
  and the board-bar strip untouched.
- No new layout_review fix-now finding; the five surviving findings
  persist (four #1910 + labels-submenu — NOT this chunk's scope).
- No test weakened; token lint clean; never hand-edit a PNG/sidecar;
  never run cargo mutants; never push anywhere but the PR-open step
  above; never merge.

Report: the diff-vs-plan verdict per §13 step, the region-scan counts,
the layout_review before/after counts, the ux-coverage counts vs the
§8 baseline, the PR URL, and any deviation from the plan and why.
```
