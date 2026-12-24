# The dim "task-1" digit — mockups report (#2347)

- **Date**: 2026-12-24
- **Kind**: stage-1 mockups companion note (AGENTS.md §7 mockup-sheet rule) for issue
  #2347; the sheet is
  `.artifacts/reports/2026-12-24-dim-chip-digit-mockups.html` on
  `fix/dim-chip-digit-contrast-2026-12-24` (branch copy; the dispatcher repoints
  permalinks at main after the merge).
- **Measurement base**: lane `origin/main` @ `cd16b4d4e`; the golden corpus and
  `scripts/layout_review.py` are byte-identical to the #2310 census base `8577da19a`
  (verified: `git diff --stat 8577da19a cd16b4d4e -- crates/taskboard-ui-slint/tests/goldens
  scripts/layout_review.py` is empty). The census instrument (#2310 plan Appendix A;
  `/var/tmp/tbdisp-2310-rev/census2310-rev.py`, copied to scratch as
  `/var/tmp/tbdisp-2347/census2347.py` and re-pointed at THIS lane's script copy) was run
  against THIS lane's goldens and reproduces the issue's population exactly:
  **`totals: {"singles_judged": 1035, "singles_subfloor": 24}`** — same totals as the
  #2310 revision pass at `8577da19a`.

## 1. Root causes (with file:line)

The issue's premise — "one label cannot carry two inks unless the digit is drawn by
another element or another token" — is **refuted by measurement**: there is one ink, and
the 2.90:1 number is a three-layer artefact of (a) where the row sits, (b) a deliberate
documented scrim, and (c) a box-size-gated sampling gap in the analyzer. Three root
causes, none of them a muted colour:

### RC1 — The label is ONE text run on the app's primary ink; no muted digit token exists

The flagged glyph is part of the Today page's **Tracked today** row title
(`task-1`), drawn by a single `RoleText`:

- `crates/taskboard-ui-slint/ui/compositions/tracked-today.slint:96` — the row loop
  (`for row[row-index] in root.rows: row-entry := PressableRow`); `:108-114` — the title
  `RoleText { role: Typography.body; text: row.title; … }` with **no `text-color`
  override**, so it binds the component default
  `crates/taskboard-ui-slint/ui/theme.slint:318` —
  `in property <color> text-color: Theme.text-primary`. Every glyph of "task-1",
  digit included, is one paint call.
- The row's only deliberate de-emphasis is the **value**, not the title:
  `tracked-today.slint:115-120` renders the mono total with an explicit
  `text-color: Theme.text-secondary` at `:118`. That is a token-level, deliberate choice
  — and it applies to "12m 0s", never to the digit.
- A11y sidecar witness: `crates/taskboard-ui-slint/tests/goldens/export-dialog-1.0-1000.geometry.toml`
  (`label = "task-1"`, `type = "RoleText"`, `rect = { x = 20, y = 343, w = 907, h = 32 }`,
  `opacity = 1.000`). No element named by the sidecar draws the digit separately.

The issue's "chip fill (47,49,55)" is **not a fill token**: the 16-token palette
(`crates/taskboard-ui-slint/src/palette.rs`, `Palette::DARK`/`LIGHT`) contains no such
value (nearest: `surface-hover` (48,53,69), `surface-raised` (38,42,53)). Measured, that
colour is text-primary at **15.1% coverage** over the dimmed page — an anti-aliasing
fringe pixel: `14 + 0.151 × (232 − 14) = 47`, and identically per channel.

The undimmed truth: on `today-1.0-1000.png` the same row renders its title at full ink —
peaks (232,234,240), the digit zone (231,233,239) — on the page background (20,22,28):
**15.03:1**, far above the 4.5:1 body floor. The light palette token pair is 12.63:1 on
white (computed). Nothing is wrong with the glyph, the element, or the token.

### RC2 — The two goldens capture the row behind an open dialog's scrim (deliberate, documented)

Neither golden shows the export dialog or habit-history dialog containing the row: the
flagged x=54 column lies far outside the centered modal panel
(`modal-dialog-host.slint:252-254` caps the panel at `dialog-max-width` = 560px; the row
spans x=12–988). Both goldens capture the **Today page behind the open dialog**, dimmed by
the modal scrim:

- `theme.slint:194` — `in-out property <color> scrim: #0b0d1280;` with the comment block
  at `:182-193`: "The modal scrim (J2 R-3, D-W1-5): translucent dark drawn under every
  ModalDialogHost panel — visible, non-interactive … visual tuning is operator-owned".
- `ui/widgets/modal-dialog-host.slint:213-216` — the scrim `Rectangle` painting
  `Theme.scrim` full-surface; `:259` — the panel itself paints `Theme.surface-raised`.
- Blend arithmetic (alpha `0x80` = 0.502, verified against the pixels): text-primary
  (232,234,240) under the scrim → (121,123,129); the goldens' letter peaks measure
  (118–120,120–122,126–128) — the AA ramp topping out just under the full-coverage blend.
  The page background (20,22,28) → (15,17,23) computed vs (14,16,22) measured (integer
  blend rounding).

Perceived peak contrast behind the scrim (measured pixels vs measured dimmed page
(14,16,22)): the digit's peak (120,122,128) → **4.43:1**; the letters' stems → 3.95:1 ("k")
and 2.85:1 ("t" — the dimmest glyph of the row, not the digit); the mono total's peak
(87,90,102) → 2.77:1. Computed at full coverage the scrim pins the pair at
**4.45:1 dark / 4.48:1 light** — a 50% wash over any palette compresses every
behind-the-dialog pair toward ≈4.5:1 by construction. The dimmed look is the scrim doing
its documented job; the #2322 round already classified scrim-dimmed chrome behind modals
as WCAG-exempt for the same reason (its report §1 RC2).

### RC3 — The analyzer's own scrim correction is box-size-gated; the digit's box misses it

`scripts/layout_review.py`'s Q1 sampler (`_eval_q1_line`, `:1526`) has a calibrated
"undo the scrim" chain, and the chain is **box-scale-dependent**:

1. `:1548` — `bg` = modal colour of the NON-masked pixels in the padded line box
   (`Q1_BOX_PAD_PX = 2`, `:238`). For the digit's box (source box 4×11 → padded 8×15) that
   modal is the AA-fringe pixel (47,49,55) — RC1's phantom "fill".
2. `:1555`/`:1572` — `ink` = modal colour of the 95th-percentile channel-deviation tail
   (`Q1_INK_EXTREME_PERCENTILE = 95`, `:250`) = the digit's mid-AA stem pixel
   (117,119,125). The stem never reaches full ink in the raster because it straddles the
   x56/x57 pixel boundary (columns 120+117 — per-glyph pixel-grid luck; the calendar
   digits in the same habit-history golden DO reach (232,234,240)).
3. `:1462` `_peel_container_fill` — the container-fill peel would substitute the true
   page colour (14,16,22) (81% of the box content) for `bg`, but the #2327 container-scale
   guard refuses: the fill colour's own bbox is the 8px-wide box — min side 8 <
   `PEEL_FILL_MIN_SIDE_LOGICAL × scale` = 10 (`:326`) — "a glyph's own bar core is never a
   container". For the letters' line (padded 32×16, min side 16 ≥ 10) the peel fires.
4. `:1501` `_resolve_q1_scrim_rgb` / `:1573` — the scrim recovery requires
   `max(bg) ≤ DARK_SCRIM_SURFACE_MAX = 44` (`:374`). The letters' peeled bg (14,16,22)
   passes → both sides un-blend (2×value − scrim (11,13,18)) → **(227,229,236) on
   (17,19,26) → 14.74:1 — compliant** (the #2310 plan's "ask-" number, reproduced exactly).
   The digit's unpeeled bg (47,49,55) fails the band → no recovery → the raw artefact pair
   **(117,119,125) on (47,49,55) → 2.90:1** (`:1577`, floor Body 4.5 at em 15.71 < 20.0,
   `:233`).

Both goldens produce byte-identical pairs through the analyzer's own functions
(reproduced twice, once per golden). The split verdict on one label — letters compliant,
digit failing — is **purely the padded-box width**: 32 vs 8 pixels across the same ink on
the same scrim.

### Is the muted colour deliberate? — There is no muted colour

Deliberate, documented de-emphases in play: (1) the mono **total**'s `text-secondary`
(`tracked-today.slint:118`) — deliberate, token-level; (2) the **modal scrim**
(`theme.slint:182-194`, J2 R-3) — deliberate, operator-owned tuning. Neither is the digit's
ink. No comment or decision record de-emphasises the title; the issue's premise of a
per-digit muted token has no referent in the source.

## 2. The measured pairs, per palette and scale

The goldens carry these two views only at scale 1.0, dark palette only (no
`export-dialog-light`/`habit-history-light`, no 0.5/1.5/2.0/3.0 variants). The digit's
rendered size decides the floor: source box 4×11 px at scale 1.0, `line_em` cap-branch
em ≈ 15.71 logical < `LARGE_TEXT_EM_LOGICAL` 20.0 → **Body floor 4.5:1** (even the Large
3.0:1 floor would fail the reported 2.90:1 by a hair).

| Read | Dark (measured unless noted) | Light | Floor | Verdict |
|---|---|---|---|---|
| Token pair: `text-primary` (232,234,240) on `background` (20,22,28) | **15.03:1** | 12.63:1 on white (computed) | 4.5 | pass |
| Token pair on the other ladder surfaces | surface 13.54 / raised 11.92 / hover 10.15 | raised 11.06 (computed) | 4.5 | pass (token_tests §9.1 already pins these) |
| Same row, undimmed golden (`today-1.0-1000`) | peaks (232,234,240) → 15.03:1 | `today-light-1.0-1000` carries the row; token pair governs | 4.5 | pass |
| Perceived peak behind the scrim (digit) | (120,122,128) on (14,16,22) → **4.43:1** | ≈4.48:1 at full coverage (computed) | 4.5 | at the floor (the scrim's design value) |
| Perceived stems of the same label behind the scrim | "k" 3.95:1, "t" 2.85:1; mono total 2.77:1 | ≈ same by construction | 4.5 | the scrim recedes everything |
| Analyzer-reported pair — the digit (`export-dialog` (54,353,4,11) / `habit-history` (54,343,4,11)) | (117,119,125) on (47,49,55) → **2.90:1** | n/a (no light dialog goldens) | 4.5 | the issue's failure — RC3 artefact |
| Analyzer pair — same label's "task-" fragment, scrim-corrected | (227,229,236) on (17,19,26) → **14.74:1** | n/a | 4.5 | pass (the tool's own recovery) |
| The digit through the same recovery | (223,225,232) on (17,19,26) → **14.20:1** (computed) | n/a | 4.5 | pass |

## 3. The same token's other users (what a token change would move)

- **`Theme.text-primary`** (the label's ink; `theme.slint:72` dark, `palette.rs` LIGHT
  `0x333333`): the default ink of every `RoleText` (`theme.slint:318`) — every title,
  label, value and menu row in the app. Raising it moves every text pixel in **all 117
  goldens** (plus sidecars where AA shifts), both palettes in step; the token-test floors
  (`crates/taskboard-ui-slint/src/token_tests.rs` §9.1 pair table) keep passing (raising
  only helps), but the whole corpus re-baselines. Option B's arithmetic: the reported
  pair scales with the ink but so does its fringe "background" — at near-white ink
  (0xf8fafc) the reported pair reaches only ≈3.3:1 and the behind-scrim perceived pair
  caps at ≈5.1:1. **No ink value clears the reported number; the corpus cost is total.**
- **`Theme.text-secondary`** (the row's total; `tracked-today.slint:118`): all secondary
  text app-wide — same blast-radius shape. Its token pair already passes (7.91:1 dark on
  background, 6.05:1 light on white); raising it does not touch the digit.
- **`Theme.scrim`** (`theme.slint:194`): every modal dialog golden. Weakening it would
  brighten every behind-modal surface — a deliberate-visual change with an explicit
  operator-tuning note, out of scope for a contrast "fix" (it would also un-dim the
  modality cue itself).
- **No other element draws the digit** — the blast radius of a *scoped* fix is empty
  because there is nothing scoped to scope.

## 4. The whole population — the 24 forced sub-floor rows, classified

The forced census (the #2310 instrument on this lane) reports **1035 judgable singles,
24 sub-floor**, matching the #2310 plan §4.2 row-for-row. Classification:

| Family | Count | Rows |
|---|---|---|
| Real text — the "task-1" digit stem (**this issue**) | **2** | `export-dialog-1.0-1000` (54,353) 4×11; `habit-history-1.0-1000` (54,343) 4×11 — both pairs (117,119,125)/(47,49,55) → 2.90:1 |
| Non-text affordance — plus-cross drag handles (#2322) | 6 | focus-overlay-light / today-light (966,171); task-view-light / labels-form-open-light (970,267); labels-overlay (602,404); today-two-column-light (1566,236) |
| Non-text — clipped toolbar chip slivers (#2322's "pill" family) | 3 | notification-3.0 / today-3.0 (564,24) 9×40 fill 0.911; board-3.0 (529,24) 21×40 fill 0.852 — all 1.14:1 |
| Non-text — solid data-colour dots (#2322) | 4 | settings (120,752) ×3 scales (2.34:1); labels-submenu (472,309) (4.40:1) |
| Non-text — chevron half-icons (#2322) | 4 | task-view-light (20,82); settings-light (28,90) (2.22:1 each); icon-probe (268,242) 2.94:1; (27,290) 3.77:1 |
| Non-text — icons: spinner/clocks (#2322) | 5 | icon-probe (24,336) 3.88:1; today-light (920,813)/(920,849) and today-two-column-light (1520,813)/(1520,849) 4.18:1 |
| Already compliant | 0 | (0 sub-floor among the 288 band-admitted singles — the #2310 chunk's own gate) |

**More real text below the floor than the issue's two rows: none.** The 22 non-text rows
are #2322's population (its invariant home is the #2326 proposal). Band interaction,
measured: zero of the 24 fall inside decision 25's admission band — 19 are excluded by
the fill band (≤0.451 or ≥0.911 vs 0.55–0.90), our 2 stems by the aspect band (0.364 <
0.6), and the 21×40 pill by aspect too (0.525). Widening the aspect band to admit the
stem (0.364) necessarily admits the 0.525 pill (fill 0.852 is inside the fill band;
min-side 13.3 < 24) — **there is no aspect-only line that separates this text from that
non-text shape**; the separator is a text-vs-shape classifier, which is #2326's design
round.

## 5. The options, their token changes, and the goldens each would touch

- **A — the digit takes its label's ink** (the issue's option (a) first half): no token
  change exists to make — RC1. No golden moves. Resolved as a no-op by measurement.
- **B — raise the "muted token"** (the issue's option (a) second half): nearest real
  token `Theme.text-primary` (+ light twin). Moves **all 117 goldens + sidecars**, both
  palettes; reported pair still fails (≈3.3:1 at near-white — §3 arithmetic). Rejected on
  the measurement.
- **C — recalibrate the admission band** (the issue's option (b)): edit the #2310
  branch's `Q1_SINGLE_ASPECT_MIN = 0.6` (its `scripts/layout_review.py:285`) to admit
  aspect ≤ 0.364. Zero golden changes; reverses part of decision 25 (recorded on #2310,
  comment `7997175979`); admits the 0.525 non-text pill as a Q1 "text" finding (§4);
  reports the 2.90:1 artefact pair as a finding whose named "background" is an AA fringe
  pixel. Sequenced behind #2326 if ever taken.
- **D — fix the analyzer's small-box sampling so RC3's recovery reaches the digit**
  (recommended; the measurement's own answer): no token, no pixel, no golden change; no
  decision-25 reversal. The corrected sampler reports the digit at ≈14.2:1 — the same
  compliant verdict its own label already gets at 14.74:1 — the #2310 debt pin
  (`q1_task1_stem_currently_pins_skip`, the #2310 plan's test-ledger row 12) re-derives
  to the honest pair, and #2347 resolves as measured-compliant. The intended-review
  collateral: the corpus battery's findings output must stay byte-identical (the digit is
  not band-admitted, so findings cannot change), and the forced census totals move
  24 → 22 (both stems leave the sub-floor list).

## 6. The questions as posted (sheet §4; posted on the issue)

- **Q1** — Should any colour on the shipped screens change? (a: no colour change —
  recommended; b: raise the app's main text ink app-wide, option B).
- **Q2** — How should the measuring tool treat this fragment? (a: fix the small-fragment
  gap so the tool's own dimming-layer correction reaches it; close #2347 as
  measured-compliant — recommended, option D; b: widen the "what gets judged" band so the
  tool emits the 2.90:1 as a finding — option C; c: both; d: neither, keep the recorded
  debt pin).
- **Q3** — If the band is ever widened (Q2b/c): widen only after the tool can tell text
  from shapes (#2326's design round)? (a: yes — recommended; b: widen now, accept the
  mis-classified findings).

## 7. Measurement method (reproducibility)

- Census: `python3 -I -B /var/tmp/tbdisp-2347/census2347.py
  <worktree>/crates/taskboard-ui-slint/tests/goldens /var/tmp/tbdisp-2347/census2347.json`
  (the #2310 instrument, copied unmodified except the `SCRIPT` path, which points at a
  copy of THIS lane's `scripts/layout_review.py` @ `cd16b4d4e`). Scratch only — never
  lands in the tree.
- Pair reproduction: the module-level functions of this lane's
  `scripts/layout_review.py` (`content_mask` → `connected_components` → `panel_glyphs` →
  `detect_t1` → `_eval_q1_line` with a recorder around `contrast_ratio`), run per golden
  for the digit box and the letters line; the recorded pairs match the issue and the
  #2310 plan to the byte.
- Blend arithmetic: WCAG 2.x relative luminance (the `contrast_ratio` definition,
  `crates/taskboard-ui-slint/src/presentation.rs`), scrim blend at alpha 128/255.
