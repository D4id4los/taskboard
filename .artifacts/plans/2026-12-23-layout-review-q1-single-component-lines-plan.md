# [Plan] layout_review.py Q1 single-component line gate — corpus census, damage list, and the measured branch decision (#2310)

- **Date**: 2026-12-23
- **Kind**: chunk plan — three-stage agent execution (planning →
  implementation → review) for the single chunk of issue `#2310`: the
  calibration pass over the analyzer's single-component line population,
  ending in either a topology-aware admission or a documented acceptance.
  Mostly docs/pins; the code delta (if any) is one comment block plus one
  self-test pin (accepted branch) or one predicate + constants + pins
  (exception branch).
- **Origin**: issue #2310 (with its comments — none as of 2026-12-23);
  its predecessor chain #1912 → #2208 → #2209/#2265/#2281/#2288 (the
  five stacked analyzer chunks, open as PRs #2308, #2313, #2317, #2318,
  #2321); the sibling chunk plans on those branches, modelled here:
  `.artifacts/plans/2026-12-23-layout-review-swatch-ink-sampler-plan.md`
  (#2209) and
  `.artifacts/plans/2026-12-23-layout-review-chip-scale-solids-plan.md`
  (#2208) — branch copies on the stack until the PRs land.
- **Status**: READY, pending two gates carried in §15/§17: (1) the
  `Needs a ruling` decision (§19 — recommended: the documented-acceptance
  branch), recordable by the dispatcher under the operator's standing
  authorisation for internal-only chunks; (2) the sequencing gate: stage 2
  begins only after PR #2321 (and therefore #2308/#2313/#2317/#2318) has
  landed or by rebasing onto its branch and re-verifying every premise at
  that tip (§15, with the STOP clause).

## 1. Verdict (measured)

Issue #2310's structural claim is TRUE and its damage claim is DISPROVEN
at the state this chunk will change — the stack tip
`origin/fix/layout-review-chip-scale-solids-2026-12-23` @ `38966b2a3`:

1. **The gate exists as described.** `_eval_q1_line` declines any line
   with fewer than `Q1_MIN_LINE_COMPONENTS = 2` members
   (`scripts/layout_review.py:273`, applied at `:1429` via
   `_q1_line_in_scope`, returned at `:1495-1496` "single component
   (icon/dot/pill/stem) or sub-gate raster size"). The comment block at
   `:266-272` names the calibration: without sidecar text labels a single
   connected component is pixel-indistinguishable from a NonText Lucide
   12×12 icon, an 8×8 pulsing StatusDot, or a squeezed empty chip pill.
2. **The population is large.** Corpus-wide (117 goldens, stage-1 census
   instrument, §3): 4453 grouped lines, of which **1888 are
   single-component**. Inside Q1's domain (scale ≥ 1.0) and raster gates
   (h ≥ 8 px, w ≥ 3 px — `:258`, `:264`), **1035 singles are judgable**;
   791 more sit below the raster gates and 428 on sub-scale goldens the
   #2288 skip note already covers (`:1578-1586`).
3. **The issue's three measured samples do not exist at the tip.** All 14
   habit-history calendar day-cell digit singles measure **6.78:1** — ink
   (232,234,240) on cell fill (76,79,90), compliant (§4.1). The issue's
   1.24:1 at (495,352), 1.44:1 at (650,315) and 4.17:1 at (263,312) were
   measured against `origin/main` @ `534ef4988`, i.e. BEFORE #2208's
   panel un-blinding: there the published mask exposed only antialiasing
   blends of the digit ink into the cell fill, and the sampled "ink"
   ((89,93,103), (63,103,82)) was a blend artefact, not the token pair.
   At the tip the re-thresholded panel mask isolates the core glyph
   pixels and the pair is the true text-primary-on-cell-fill pair. The
   feared sub-floor text the analyzer "structurally cannot report" is
   not there anymore; what remains is a **coverage** gap (those lines
   are unjudged), not a defect.
4. **The corpus-wide damage list contains zero text.** Among the 1035
   judgable singles, forced-sampling the Q1 seam (`Q1_MIN_LINE_COMPONENTS`
   temporarily 1) yields **53 sub-floor rows — every one NonText**
   (visually classified from pixel crops, §4.2): 37 plus-cross drag
   handles, 3 scrollbar-thumb pills, 4 solid colour dots/swatches, 4
   chevron half-icons, 5 icons (spinner, clock). **Zero sub-floor text
   exists in the single-component population.**
5. **Real text does live in the population — and it is compliant.** The
   day-cell digits are single-component because the today-selection ring
   bridges the two glyph stems into one connected component (mask
   verified at (495,352): the ring row `.####.################.#`
   connects "1"+"5"); timestamp fragments bridge the same way
   (review-ledger "-06" at (63,822) 14×9, 7.20:1, fill 0.611). Letters
   and digits also appear as genuine lone glyphs (action-menu "0"
   (80,87) 7×9; labels-submenu "N" (441,348) 6×9). All compliant.
6. **Consequence for the issue's DIRECTION.** The issue's own decision
   procedure — measure the population corpus-wide, then either a
   topology-aware exception or a documented acceptance — resolves, on
   today's measured corpus, to the **documented acceptance** branch
   (§5, §6): every admission predicate that reports zero false rows
   also reports zero true rows (findings delta 0), so the machinery's
   only present-day payoff is hypothetical future regressions, bought
   with 2–4 new calibrated constants and a measured false-positive risk
   (chip-scale grey circles at fill 0.832–0.840 sit inside any
   text-admitting fill band; a scrollbar pill at 0.852 sits inside any
   band wide enough for the dense "1" glyph at 0.875 — the fill
   distributions of text and NonText singles overlap).

## 2. Premises (measured, with citations)

All line citations marked "at `38966b2a3`" refer to
`scripts/layout_review.py` on
`origin/fix/layout-review-chip-scale-solids-2026-12-23` — the script
this chunk edits (its sixth and last chunk on the file). Golden-corpus
numbers refer to this lane's goldens (`origin/main` @ `20aa36f86`, byte
content; the stack touches no golden — `git diff origin/main...38966b2a3
-- crates/taskboard-ui-slint/tests/goldens` is empty except plans).

- P1 — Corpus oracle (binding spelling, AGENT-RULES.md):
  `python3 -B scripts/layout_review.py crates/taskboard-ui-slint/tests/goldens
  --geometry`. Advisory-first: exit 0 regardless of findings.
- P2 — Tip baselines, planner-measured 2026-12-23 (the tip script run
  against the lane's goldens, `python3 -I -B`): self-test **113 PASS /
  0 FAIL**; `--geometry` **3091 findings** (A1 1207, A2 708, T1 525, M1
  17, C1 22, Q1 1, I1 59, G1 24, G2 526, G3 2) with **19 Q1 sub-scale
  skip notes**; flag-less **2539 findings** (same A1–I1 counts).
  **Measured correction to the dispatch brief**: the brief's expected
  `--geometry` total 3114 corresponds to the tip script against the
  PRE-`#2139` golden state (verified: tip script + the `75b43f405`
  goldens = 3114, G2 549). Commit `7a255eb26` (#2139, landed on main
  after that measurement) changed 68 sidecar-only `.geometry.toml`
  files; sidecars feed only the geometry-mode G classes, so G2 moved
  549 → 526 (−23) and the flag-less total is unaffected (2539 both
  ways). Stage 2 records totals with the tree they were measured at;
  either pair is correct for its golden state.
- P3 — The single Q1 finding on the corpus at the tip is the known
  habit-history streak-cell row (`habit-history-1.0-1000` (881,200)
  37×37, ink (120,122,128) on (66,70,84), 2.2:1, fix-now, Large) —
  #2208's first measured instance. Unchanged by this chunk on the
  recommended branch.
- P4 — Q1 seam: `analyze_golden` (`:2042`) runs `content_mask` →
  `connected_components` → `panel_glyphs` (`:1118`, the #1912/#2208
  second pass returning the published `q1_mask`) → `detect_t1`
  (`:1346`, returning `lines`) → `detect_q1` (`:1554`) which loops
  `_eval_q1_line` (`:1484`). Admission gates live in
  `_q1_line_in_scope` (`:1420-1432`): `ncomp ≥
  Q1_MIN_LINE_COMPONENTS` (`:273`), height ≥
  `Q1_MIN_LINE_HEIGHT_PX = 8` (`:258`), width ≥
  `Q1_MIN_LINE_WIDTH_PX = 3` (`:264`). The #2288 sub-scale skip note
  counts in-scope lines through the same function (`:1424`, `:1578-1586`).
- P5 — The sampler's anti-FP machinery already inside
  `_eval_q1_line`: local-noise floor (`:282`, `:1508-1509`), the
  container-fill peel (`:1435-1456`, called `:1510`), the #2209
  swatch-fill guard (`:1512-1527`), extreme-tail ink sampling
  (`:250`, `:1511`, `:1528`), scrim recovery (`:1459-1481`,
  `:1529-1533`), role-class floors via `line_em` (`:1242-1289`,
  `:1534-1537`). `grade_for` grades every sub-floor Q1 finding
  fix-now (`:1983`).
- P6 — Chip-solid machinery from #2281 (same file, disjoint seam):
  `is_chip_solid` (`:1042-1058`) with `CHIP_SOLID_FILL = 0.85`
  (`:205`) and `CHIP_MIN_SIDE_LOGICAL = 24.0` (`:206`) excludes solid
  chip-scale blocks from T1 glyph candidacy BEFORE grouping; singles
  discussed in this plan are what survived that exemption.
- P7 — The analyzer's pins are its `--self-test` cases and CI runs
  them as a step of the check/lint job. At the tip: 113 pins, all
  passing (P2). The existing ncomp=1 pin ("Q1 singleton icon / 2-px
  vertical stem (ncomp=1) → no Q1 finding", `:3137-3144`) and the
  #2288 sub-scale note pins (`:3934-3982`, including the n=0 counter
  pin whose fixture is a single 8×6 block at `:3970-3977`) are the
  load-bearing pins this chunk must not weaken.
- P8 — Census population (stage-1 instrument, Appendix A; 117 goldens):
  4453 grouped lines; ncomp histogram peaks at 1 (1888), 2 (490), 3
  (473), 4 (420), 5 (336); singles = 1888, of which 428 on sub-scale
  goldens, 791 below the raster gates, **1035 in Q1's judgable scope**.
  Top singles goldens: habit-history-1.0-1000 (51), icon-probe-1.0-392
  (39), recur-editor-detach-armed-1.0-1000 (30), recur-editor-modal-1.0-1000
  (29), today-light/today-two-column-light/today-1.5 (23 each).
- P9 — Damage census: forced-sampling the 1035 judgable singles with
  the component floor at 1 yields **53 sub-floor rows over 43 goldens**
  (§4.2). Zero are text. Representative pairs: plus-cross drag handle
  (966,86) 8×8 on 13 dark goldens — ink (93,95,101) on (67,69,75) →
  1.50:1; scrollbar pill (564,24) 9×40 at scale 3.0 — ink (38,42,53)
  on (29,32,40) → 1.14:1; solid dot (120,752) 8×8 on settings — ink
  (70,89,132) on (29,32,40) → 2.34:1; chevron half (20,82) 5×8 on
  task-view-light — ink (172,174,177) on (255,255,255) → 2.22:1;
  clock icon (920,813) 12×12 on today-light — ink (165,112,76) on
  (255,255,255) → 4.18:1; spinner icon icon-probe (24,336) 12×12 —
  ink (112,116,130) on (20,22,28) → 3.88:1.
- P10 — Day-cell digits at the tip: habit-history-1.0-1000 carries 14
  calendar day-cell singles (boxes x∈[259,742], y∈[352,479], 6–14 px
  wide × 8 tall), ALL ink (232,234,240) on (76,79,90) → 6.78:1,
  compliant; fills 0.60–0.88 (the lone dense "1" cell at (262,352)
  fills 0.875). The two-digit cells are ncomp=2 lines (already judged)
  or ring-bridged ncomp=1 singles. The #2208 plan's "36 day-cell digit
  rows" discovery prediction is confirmed at the Q1 seam by this
  census.
- P11 — Text-shaped fill/aspect distribution among the verified-real
  text singles: fills 0.552–0.875, aspect (w/h) 0.67–1.75, min-side
  6–14 logical. NonText singles inside or near any candidate band:
  grey chip-scale circles fill 0.832–0.840 at min-side 24–32 logical
  (today-1.0-600 (16,864) 32×32; widget-catalogue-1.0-1000 (75,292)
  24×24); scrollbar pills fill 0.852/0.911 at aspect 0.225/0.525;
  solid dots fill 0.938 at 8×8. The distributions OVERLAP: dense "1"
  text at 0.875 vs pill NonText at 0.852; "N" text at 0.833 vs circle
  NonText at 0.832. No single fill threshold separates them; shape
  conditions (min-side, aspect) do, at measured margins recorded in §5.
- P12 — Predicate admission measurements (census, all at the tip):
  fill band [0.55, 0.85] alone admits 284 singles, 0 sub-floor; band
  [0.55, 0.85) + min-side < 24 logical admits 270, 0 sub-floor; the
  full refined predicate (fill [0.55, 0.90], aspect [0.6, 3.0],
  min-side < 24 logical) admits 288, 0 sub-floor. All three report
  **zero findings delta** on today's corpus (no admitted single is
  sub-floor).
- P13 — Raw floor-flip measurement (option (b)): lowering
  `Q1_MIN_LINE_COMPONENTS` to 1 with no other change emits **53
  additional Q1 findings over 43 goldens, all grade fix-now
  (`:1983`), all false** (the P9 NonText rows).
- P14 — Sub-scale skip-note interaction: extending
  `_q1_line_in_scope` with any single-component admission changes the
  #2288 note counts on 12 sub-scale goldens (measured):
  board-0.5-600/1000/1500 and kiosk-board-0.5-1000 n=0→1;
  task-view-0.5-* (six goldens) n=3→7; board-light-0.5-600 n=1→2;
  settings-0.5-1000 n=10→12. Findings are unaffected (sub-scale
  emits no findings either way).
- P15 — PR states as of 2026-12-23: #2308/#2313/#2317/#2318/#2321
  open (the stacked five; #2321's head is `38966b2a3`). `main` is
  branch-protected; this chunk's stage 2 does not start until the
  sequencing gate of §15 is satisfied.

## 3. The census instrument and the population (issue direction item 1)

The instrument is a planner-stage scratch script (never lands in the
tree; kept at `/var/tmp/tbdisp-2310/census2310.py`, quoted in full in
Appendix A). It reproduces `analyze_golden`'s pipeline exactly to the
Q1 seam (`content_mask` → `connected_components` → `panel_glyphs` →
`detect_t1` → `lines`, `:2050-2060` at `38966b2a3`), then:

1. histograms every grouped line by component count;
2. for every ncomp == 1 line inside the raster gates and scale ≥ 1.0,
   forces the sampler by temporarily setting
   `Q1_MIN_LINE_COMPONENTS = 1` and records the measured ink/bg pair
   via a `contrast_ratio` recorder (the exact float; `_eval_q1_line`
   calls `contrast_ratio` exactly once, `:1533`);
3. records the shape/topology stats a predicate needs: bbox fill share
   against the published `q1_mask`, unique colours in the padded box,
   extreme-tail uniqueness, sibling singles (same-golden rows of
   same-size singles, |Δcentre-y| and |Δheight| ≤ 25 %), the `line_em`
   branch, and the member box.

Run (verify the tip script first per §2 P2; the lane's goldens dir):

```sh
git fetch origin --prune
git show origin/fix/layout-review-chip-scale-solids-2026-12-23:scripts/layout_review.py \
  > /var/tmp/tbdisp-2310/layout_review-tip.py
python3 -I -B /var/tmp/tbdisp-2310/layout_review-tip.py --self-test        # 113 PASS
python3 -I -B /var/tmp/tbdisp-2310/census2310.py \
  crates/taskboard-ui-slint/tests/goldens /var/tmp/tbdisp-2310/census.json
```

Population result (P8): **1888 single-component lines corpus-wide;
1035 judgable by Q1's own raster/domain gates; 428 on sub-scale
goldens; 791 below the raster gates.** Classification of the 1035
(heuristics + pixel-crop verification, §4): the population is
dominated by NonText single components — plus-cross drag handles,
chevrons, status dots, colour swatch dots, scrollbar pills, icons
(stopwatch, clock, spinner) — plus the ring-bridged text family (day
cells, timestamp fragments) and genuine lone glyph letters/digits.
Classification instrument: PIL crops of each box (commands in
Appendix A; 18 crops inspected visually this pass, covering one
representative of every sub-floor family and the text families).

## 4. The damage list and its classification (issue direction item 2)

### 4.1 The issue's three samples, re-measured at the tip

| Issue's sample (measured @ `534ef4988`) | At the tip (`38966b2a3`) | Verdict |
|---|---|---|
| 1.24:1 at (495,352) 9×8 — ink (89,93,103) on (76,79,90) | ink (232,234,240) on (76,79,90) → **6.78:1** | compliant; the old "ink" was the pre-unblinding mask's AA blend of text-primary into the cell fill |
| 1.44:1 at (650,315) 13×16 — ink (63,103,82) on (52,76,69) | the same visual cell measures **5.13:1** (ink (227,230,235) on (63,103,82)) | compliant; same blend artefact, corrected by the #2208 re-thresholded mask |
| 4.17:1 at (263,312) 4×8 — ink (169,162,170) on (77,59,67) | no corresponding single at that coordinate at the tip; the surrounding day-cell rows measure 6.78:1 (this row's line merged with the selection ring) | not reproducible; blend artefact of the old mask |
| "the other 19 measure 6.78:1–8.63:1 (compliant)" | confirmed and extended: **all 14** day-cell singles measure 6.78:1 (P10) | compliant |

The "22 of the 31 digit lines are single-component" split also moved:
at the tip the calendar carries 23 digit lines on habit-history-1.0-1000
(14 ncomp=1 ring-bridged singles + 9 ncomp=2), because the selection
ring changes which cells bridge. The structural statement (some digit
lines are ncomp=1 and are skipped) holds; the damage statement does not.

### 4.2 The corpus-wide damage list: 53 sub-floor singles, zero text

Forced-sampler result over the 1035 judgable singles (P9). Every row
was classified by pixel crop (the crop commands in Appendix A
regenerate all of them; boxes are per-row in the census JSON).

| Family | Count | Representative (golden, box, pair, ratio) | Classification evidence |
|---|---|---|---|
| Plus-cross drag handle | 37 | (966,86) 8×8 on 13 dark goldens, ink (93,95,101) on (67,69,75) → 1.50:1; light-surface variants 2.22–3.65:1; best 4.16:1 (labels-overlay (602,404)) | crop: a symmetric grey cross, never glyph-like |
| Scrollbar-thumb pill | 3 | (564,24) 9×40 @ scale 3.0 notification/today-3.0, ink (38,42,53) on (29,32,40) → 1.14:1; board-3.0 (529,24) 21×40 → 1.14:1 | crop: rounded solid vertical pill (the "squeezed empty chip pill" of `:270-272`) |
| Solid colour dot/swatch | 4 | settings (120,752) 8×8 blue (70,89,132) on (29,32,40) → 2.34:1 ×3 goldens; labels-submenu (472,309) 8×8 red (229,83,75) → 4.40:1 | crop: solid disc/square colour indicator |
| Chevron half-icon | 4 | task-view-light (20,82) 5×8, ink (172,174,177) on (255,255,255) → 2.22:1; icon-probe (268,242) 5×8 → 2.94:1; (27,290) 5×8 → 3.77:1 | crop: a curved stroke, the sidebar-collapse chevron or an icon sub-stroke |
| Icon (spinner/clock) | 5 | icon-probe (24,336) 12×12 four-point spinner, 5 tail colours → 3.88:1; today-light (920,813)/(920,849) 12×12 clock ×4 → 4.18:1 | crop: Lucide-style icon outline; multi-shade tail |
| **Real text** | **0 sub-floor** | — | all verified text singles are compliant (day cells 6.78:1 ×14; "-06" 7.20:1; "0" 5.11:1-class; "N") |

Sampling-artefact check (the issue's "which are artefacts" question):
none of the 53 is a sampling artefact — each pair is the component's
own ink against its true local background (the #2209 swatch guard and
the container-fill peel already ran inside the forced sample). They are
genuinely low-contrast **NonText** affordances; the reason Q1 must not
report them is classification, not measurement: Q1 is the text
contrast floor, and these are icons/dots/pills/handles governed (if at
all) by a non-text contrast invariant this analyzer does not have
(filed as backlog, §16).

## 5. Options, measured (issue direction item 3)

### (a) Topology-aware exception — admit text-shaped singles

Predicate (measured form; constants reuse #2281's where possible):
a ncomp==1 line passing today's raster gates is admitted when its
**bbox fill share** (component pixels / line-box pixels, against the
published `q1_mask`) is in a calibrated band **and** its shape is
glyph-scale. Measured variants (P12):

- fill band [0.55, 0.85] alone: admits 284, sub-floor 0 → findings
  delta **0**. Margin: excluded sub-floor tops at fill 0.451 (chevron
  halves) — lower-edge margin 0.099; but the scrollbar pill at 0.852
  sits 0.002 above the upper edge — razor-thin; and the dense "1"
  (0.875, real text) stays excluded.
- band [0.55, 0.85) + min-side < `CHIP_MIN_SIDE_LOGICAL` (24 logical,
  `:206`): admits 270, sub-floor 0. The min-side condition removes the
  chip-scale grey circles (24–32 logical); the pill margin stays 0.002.
- full refined predicate — fill [0.55, 0.90], aspect w/h [0.6, 3.0],
  min-side < 24 logical: admits 288, sub-floor 0, findings delta **0**.
  This variant admits the dense "1" (0.875, aspect 0.75) and excludes:
  circles (min-side ≥ 24), pills (aspect 0.225/0.525 < 0.6; the 21×40
  pill also fill 0.911 > 0.90), solid dots (0.938 > 0.90), crosses
  (fill ≤ 0.451), chevrons (fill ≤ 0.451), icons (fill 0.442–0.451).
  Margins: text-vs-NonText nearest pairs are "1" 0.875 vs upper edge
  0.90 (0.025, with solid dots at 0.938 above it — 0.038); pill-1
  aspect 0.225 vs lower edge 0.6 (wide); pill-2 aspect 0.525 vs 0.6
  (0.075); circles min-side 24 vs edge 24 (boundary, principled: the
  #2281 chip-scale law).

What it still skips: everything below the raster gates (791 singles),
the sub-scale domain (428), and by construction every non-admitted
ncomp=1 shape — the predicate admits **288** of 1035; the 747
un-admitted judgable singles remain skipped (all compliant today, all
NonText-shaped or flat single-colour fragments).

Cost: 3 new calibrated constants + a `_q1_line_in_scope` signature
change (it must read the mask and scale to measure fill/aspect — today
it reads the tuple only, `:1420-1432`); 12 sub-scale skip-note count
changes (P14) with a pin; two new pins + fixtures (RED→GREEN: a
sub-floor digit-shaped single fixture goes 0 → 1 fix-now finding; the
anti-pin: the plus-cross and solid-dot shapes stay unjudged); the
existing singleton-icon pin (`:3137-3144`) must stay GREEN (its 8×8
icon fixture: fill below the band — verified shape class, stage 2
re-measures the fixture's fill before trusting this). Corpus delta:
findings byte-identical both modes; the 12 P14 note rows change.

Self-test pins it needs (both branches share the fixtures):
1. bridged-day-cell fixture (two digit stems joined by a selection
   ring → ONE component, ncomp=1) with a sub-floor ink pair → under
   (a): exactly one fix-now finding; under (c): no finding, labelled
   `..._currently_pins_...` (AGENTS.md §5 debt naming).
2. plus-cross fixture (ncomp=1, fill ~0.44, sub-floor pair) → no
   finding under BOTH branches (the anti-pin; it is what makes (a)
   honest — the gate stays closed for the 53-row NonText family).
3. (a) only: sub-scale skip-note count pin (a band-passing single
   counts in the note's n=).

### (b) Lower the component floor to one with a different anti-speckle guard

- Raw floor = 1, no guard: **+53 findings over 43 goldens, every one a
  false fix-now row** (P13) — a false-positive flood on exactly the
  icon/dot/pill shapes the gate comment (`:266-272`) was calibrated
  against. Measured: rejected.
- Floor = 1 + any anti-speckle guard that removes those 53: the guard
  must distinguish "digit/cross/chevron/dot/pill/icon" — which is
  precisely option (a)'s predicate inverted. The two options are the
  same code; (a) is the honest spelling because it keeps the default
  closed and names the admitted band, instead of opening the gate and
  re-closing it with a second mechanism. Measured: (b) collapses into
  (a); no separate cost figure.

### (c) Documented acceptance — the analyzer states its limit

No functional change. The chunk:

1. extends the `Q1_MIN_LINE_COMPONENTS` calibration comment
   (`:266-272`) with the 2026-12-23 census verdict: 1888 singles
   corpus-wide, 1035 judgable, 53 sub-floor — all NonText (families
   counted), zero sub-floor text; the day-cell digits measure 6.78:1
   at the tip (the issue's 1.24/1.44/4.17 samples were pre-#2208 mask
   blends); the measured overlap statement (text 0.875 vs pill 0.852,
   "N" 0.833 vs circle 0.832) recording WHY no admission band exists
   on this corpus;
2. adds ONE self-test pin: the bridged-day-cell fixture with a
   sub-floor pair → no finding, labelled
   `..._currently_pins_...` so it reads as debt, not contract
   (AGENTS.md §5); the fixture is shared with option (a)'s pin 1, so
   a future ruling flip re-labels and re-asserts it, it does not
   re-derive the shape;
3. files the NonText contrast debt as its own issue (§16 — already
   filed from this planning pass) instead of widening a text
   invariant over non-text shapes.

Findings delta: **0, byte-identical both modes**. Self-test: 113 →
114 pins. Cost: one comment block + one pin + its fixture; the
smallest possible chunk; zero FP risk added; the structural limit
becomes documented, evidence-backed, and named as debt.

## 6. Recommendation (issue direction item 4)

**Recommend option (c), documented acceptance** — recorded formally as
the ruling question in §19 with the reasoning:

1. The issue's damage premise is disproven at the tip (§1.3): the
   analyzer's blind spot no longer hides any sub-floor text; #2208's
   un-blinding fixed both the discovery AND the sampling domain of the
   day-cell digits.
2. Every correct admission predicate measured reports zero findings
   today (P12) — the machinery buys hypothetical regression coverage
   only, while adding 3 constants, a signature change, and a measured
   false-positive exposure (the fill distributions of text and NonText
   singles overlap: 0.875 text vs 0.852 pill, 0.833 "N" vs 0.832
   circle — P11). The calibrated-constants law admits constants whose
   separation is measured and stable; this separation is measured to
   be UNSTABLE (overlapping distributions).
3. The 53 genuinely sub-floor rows are NonText; reporting them at Q1
   would be a misclassification, and the right home for them is the
   non-text contrast invariant this analyzer does not have — filed as
   its own backlog issue from this pass (§16).
4. The acceptance is documented where the law wants evidence: in the
   calibrated comment at the constant, with the census numbers, and
   pinned by a `..._currently_pins_...` test so the debt is visible in
   the pin list, re-examinable, and cheap to flip if the corpus ever
   grows stable text-shaped singles.

**What a user of the app sees: nothing.** `scripts/layout_review.py`
is an advisory offline analysis tool over the committed golden corpus;
it never gates, ships in no binary, and exposes no verb, badge, view,
or setting a human can perceive or act on — the plan's changes are
confined to a comment and a self-test pin (option (c)), or to the
analyzer's findings output (options (a)/(b)); no golden, sidecar,
product, or CI byte moves in any branch. If the recommended option had
reported real sub-floor text on a shipped surface, that would be an
operator-facing finding independent of the analyzer — measured answer:
it does not; the shipped-surface defects found in this population are
the NonText affordances of §4.2, filed separately (§16).

## 7. Decisions (each with its reason)

- D1 — **The census measures at the stack tip, not at main.** The
  five stacked analyzer chunks change exactly the seams this issue
  names (panel un-blinding #2208, chip-solid exemption #2281, skip
  note #2288, swatch guard #2209, em estimator #2265); main's numbers
  would answer a question nobody is asking. Verified by running the
  tip's script (`git show` to `/var/tmp`, never checking the branch
  out).
- D2 — **The forced sample lowers `Q1_MIN_LINE_COMPONENTS` to 1
  around the real `_eval_q1_line` call** (monkeypatched module global,
  restored in a `finally`), rather than re-implementing the sampler.
  Reason: the sampler body (peel → tail → scrim → ratio) is the
  thing whose verdict matters; a transcription could drift. The
  recorder wraps `contrast_ratio` (called exactly once per eval,
  `:1533`) to capture the exact pair even when the floor returns
  None.
- D3 — **Classification is by pixel crop, not by heuristic alone.**
  Shape heuristics (fill, tail colours, aspect) group the 1035; every
  sub-floor family and every claimed-real-text family got a crop
  inspected visually (18 crops). Reason: the whole verdict ("zero
  sub-floor text") rests on the classification; heuristics alone
  would be a guess with extra steps.
- D4 — **The two branches share fixtures.** The bridged-day-cell and
  plus-cross fixtures serve (c)'s debt pin and (a)'s RED→GREEN pair.
  Reason: a ruling flip must not re-derive the shapes; the pins are
  the recorded form of the measurement.
- D5 — **No admission predicate lands without a stable separation.**
  The measured text/NonText fill overlap (P11) is a STOP-quality fact
  for option (a): if stage 2's re-census at its tip still shows the
  overlap, (a) is not implementable as a calibrated-constants change
  and the plan's recommendation stands. This is the calibrated
  -constants law applied as a gate, not a preference.
- D6 — **Sequencing: strictly after PR #2321** (and its stack). The
  premises (P2 baselines, P8–P14 census) are measured at
  `38966b2a3`; stage 2 re-verifies them at its starting tree (§15).

## 8. Allowed diff (the exact file set — nothing else)

```
scripts/layout_review.py
```

- **Accepted branch (recommended)**: extend the `Q1_MIN_LINE_COMPONENTS`
  comment block (`:266-272`) with the census evidence paragraph;
  append ONE pin + fixture at the end of `self_test` (before the
  summary print) in the house constructed-fixture style. Nothing else.
- **Exception branch (if ruled)**: the calibrated constants in the Q1
  constants block, the admission predicate inside
  `_q1_line_in_scope` (signature gains mask+scale; both call sites
  `:1495`, `:1579` updated), the two/three pins + fixtures, and the
  12 sub-scale note-count changes accepted per P14. Nothing else.

No other file changes in either branch: no goldens, no sidecars, no
manifest, no CI files, no docs. Reference comment text (accepted
branch, to append inside the existing block after the
"real grouped text lines carry ≥ 2 glyph components" line):

```python
# Corpus census (2026-12-23, #2310, 117-golden corpus at the five-chunk
# stack tip): 1888 single-component lines, 1035 inside the raster gates
# and scale >= 1.0. Forced-sampling them finds 53 sub-floor rows — ALL
# NonText (37 plus-cross drag handles 1.14-4.16:1, 3 scrollbar pills
# 1.14:1, 4 solid colour dots 2.34-4.40:1, 4 chevron half-icons
# 2.22-3.77:1, 5 icons 3.88-4.18:1) and ZERO text: the habit-history
# day-cell digits are ring-bridged ncomp=1 singles measuring 6.78:1
# compliant (the issue's 1.24/1.44/4.17 samples were blends of the
# pre-#2208 mask, disproven at the tip). No admission band separates
# text from NonText here: the distributions overlap (dense "1" glyph
# fill 0.875 vs scrollbar pill 0.852; "N" glyph 0.833 vs chip-scale
# circle 0.832), so the gate stays closed and the limit is documented;
# the sub-floor NonText rows belong to a non-text contrast invariant
# this analyzer does not have (#2310 plan §5 option (c)).
```

Reference pin (accepted branch; fixture style per the existing
`q1_ring_digits_fixture` and singleton pins; stage 2 may adjust names,
not semantics):

```python
    # --- Q1 single-component acceptance (#2310) -----------------------------
    # A selection ring bridges two digit stems into ONE component: the
    # day-cell shape the corpus census proved compliant-but-unjudged.
    # Currently pins the accepted Q1 skip (#2310): the gate stays closed
    # for ncomp=1 lines; if a ruling ever admits text-shaped singles,
    # this pin's assertion flips to exactly one fix-now finding.
    def q1_bridged_digit_cell_fixture() -> Image.Image:
        cell, ring, ink = (76, 79, 90), (105, 110, 124), (89, 93, 103)
        im = _canvas(120, 60, bg=(29, 32, 40))
        _rect(im, 30, 15, 61, 46, color=cell)          # day-cell fill
        _rect(im, 30, 15, 61, 17, color=ring)          # top ring band
        _rect(im, 30, 44, 61, 46, color=ring)          # bottom ring band
        _rect(im, 40, 24, 42, 37, color=ink)           # digit stem "1"
        _rect(im, 47, 24, 49, 37, color=ink)           # digit stem "1"
        _rect(im, 46, 24, 48, 26, color=ink)           # bridge pixel run
        return im

    fs = [
        f
        for f in findings_of(q1_bridged_digit_cell_fixture())
        if f["invariant"] == "Q1"
    ]
    check(
        "Q1 bridged single-component digit cell (day-cell shape) → currently pins the accepted skip (no finding; #2310)",
        not fs,
    )
```

Stage 2 verifies the fixture actually groups to ncomp=1 with a
sub-floor sampled pair (print the forced pair once while building it;
the committed assertion stays structural: `not fs`).

## 9. Proof protocol (TDD, per branch)

- **Accepted branch**: there is no behaviour change, so there is no
  RED step; the pin is added and passes. The commit body records:
  self-test 113 → 114 PASS / 0 FAIL (before/after quotes), and the
  corpus identity battery of §11 (byte-identical findings, both
  modes). The "bite" of the pin: reverting ONLY the pin's fixture
  setup to make the two digit stems separate components (ncomp=2)
  re-reddens nothing but removes the pin's force — the pin's value is
  the ncomp=1 grouping, so stage 2 proves the grouping once (a
  printed `ncomp` assertion during development, structural `not fs`
  in the landed pin).
- **Exception branch (if ruled)**: proper RED → GREEN. RED: pins 1
  and 3 land first; pin 1 FAILS (the sub-floor bridged cell produces
  no finding today) — quote the failing run. GREEN: the predicate +
  constants land; all pins pass; quote the run. Corpus battery per
  §11 with the 12 P14 note changes predicted. Bite-proofs: reverting
  the predicate re-reddens pin 1 (and restores the 12 notes);
  widening the band past the measured margins re-reddens the
  plus-cross anti-pin (the 53-row families return); the corpus
  identity diff catches any corpus-level widening.

Both branches: `python3 -m py_compile scripts/layout_review.py` clean;
`python3 -B scripts/layout_review.py --self-test` exit 0 with the
expected pin count; the corpus battery both modes with the §11
identity proof; two consecutive `--out` runs byte-identical (`cmp`).

## 10. Gates (a Python-only chunk)

No cargo beyond the format check and the pre-commit hook:

- Pre-commit hook (automatic on the commit; a `.py`-only or docs-only
  diff takes the docs-only clippy mode — no staged Rust paths, and
  this lane's target dir has never built, so the hook's clippy step
  skips per #2211, `.githooks/pre-commit:77-82`). Never `--no-verify`.
- `scripts/memory-gate.sh --preflight cargo fmt --all -- --check`
  (compiles nothing → preflight mode per AGENT-RULES.md).
- `python3 -m py_compile scripts/layout_review.py` — clean exit.
- `python3 -B scripts/layout_review.py --self-test` — exit 0, 114
  passes (accepted branch) / 116 (exception branch, per §9's three
  pins).
- The corpus oracle + identity battery (§11), both modes.
- The full workspace suite, the coverage trio, clippy, cargo deny:
  NOT this chunk's gates — no `.rs` byte changes, and CI runs them
  authoritatively on the PR.
- **SonarCloud duplication gate**: NOT APPLICABLE — the gate analyses
  `.rs` only and this chunk stages no `.rs` bytes. Per AGENT-RULES the
  stand-in run is still NAMED: `python3 -I -B
  /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10; echo
  "exit=$?"` would pass vacuously (no new `.rs` lines); the sibling
  chunk plans recorded the same not-applicable ruling and no run was
  required. This plan requires none either; stage 3 names it in the
  PR body's gate list as not-applicable with this reason.
- Mutation work: none in stage 2/3 (operator ruling 2026-12-16) —
  see §18 for the dedicated-chunk hand-off note.

## 11. Corpus proof (measured at 38966b2a3; stage 2 re-proves at its tip)

Command shape (both modes; `--out` under `/var/tmp`, never in the
tree):

```sh
python3 -B scripts/layout_review.py crates/taskboard-ui-slint/tests/goldens --geometry --out /var/tmp/findings-after.toml
python3 -B scripts/layout_review.py crates/taskboard-ui-slint/tests/goldens --out /var/tmp/findings-after-nogeo.toml
```

- **Accepted branch — planner-measured expectation**: findings
  byte-identical to the P2 baselines in BOTH modes (3091 `--geometry`
  / 2539 flag-less at the lane's goldens; the 19 skip notes
  unchanged); the bag-of-complete-records diff over the full findings
  list shows zero changed records; two consecutive runs
  `cmp`-identical. Any delta is a STOP-and-report condition.
- **Exception branch — planner-measured expectation**: findings
  delta exactly **0 rows** in both modes (P12); the ONLY output
  change is the 12 sub-scale skip-note texts of P14 (n=0→1 ×4,
  n=3→7 ×6, n=1→2, n=10→12); everything else byte-identical;
  two-run `cmp` identity. A findings-row delta beyond zero is a
  STOP-and-report condition (it would mean the corpus moved under
  the predicate).
- Baseline drift note (P2): totals are only comparable against the
  same golden state. Stage 2 quotes its totals with the tree they
  were measured at; if its tree carries golden-sidecar changes beyond
  `7a255eb26`'s, it re-derives the before-baseline by running the
  PRE-change script against the SAME tree (a scratch copy under
  `/var/tmp`), never by quoting a stale number.

## 12. Golden ledger

**Expectation: no golden, sidecar, or manifest byte moves** — in
either branch. The analyzer only READS the goldens; the allowed diff
(§8) contains no golden paths; the census and battery write only
under `/var/tmp`.

- `git status --short` after the corpus runs shows only
  `scripts/layout_review.py` (and the plan/docs).
- `git diff origin/main...HEAD -- crates/taskboard-ui-slint/tests/`
  is empty at stage 3 review.
- No named-element change → no `.geometry.toml` sidecar change (the
  AGENT-RULES golden-ledger rule concerns UI-crate changes; this
  chunk touches none).
- CI's Code Coverage job is unaffected in expectation (no `.rs`
  lines); no coverage artefact is re-baselined.

## 13. UX journey

**None — nothing a user of the app sees.** `scripts/layout_review.py`
is an advisory, offline analysis tool over the committed golden
corpus; it never gates, ships in no binary, and exposes no verb,
badge, view, or setting a human can perceive or act on
(docs/ux_planning.org §1: "Pure engine/storage/sync internals with no
surface delta are exempt" — the same exemption the #2209/#2265/#2281/
#2288/#2208 plans recorded for the same file). `scripts/ux-coverage.sh
--gate` is therefore not run; the reason is recorded here per the
dispatch law. No HTML mockup sheet (AGENTS.md §7) — no visual/UX
option is proposed to the operator.

## 14. Merge class

**ON GREEN.** Same class as the five predecessor analyzer PRs:
offline analyzer, no user-visible surface, no golden bytes, no CI
wiring change (a new self-test pin rides the existing `--self-test`
CI step; no workflow file is edited). Stage 3 ends at PR-open; the
dispatcher owns the CI watch, the `mergeStateStatus CLEAN`
verification, teardown, and the at-merge issue closures
(`Closes #2310` if the ruling adopted the recommended branch and the
issue is fully answered by it; the NonText backlog issue stays open —
commented, not closed).

## 15. Sequencing and the re-verification premises (stage 2's first duty)

This chunk lands AFTER PR #2321 — and therefore after #2308, #2313,
#2317 and #2318 — because the premises are measured at their joint
tip `38966b2a3` (the sixth and last analyzer chunk on this file).
Stage 2's FIRST action, before any work:

1. `git fetch origin --prune`.
2. If PR #2321 has merged: `git rebase origin/main` (the branch
   carries only this lane's docs commit(s); replay is clean). If it
   has NOT merged: `git rebase origin/fix/layout-review-chip-scale-solids-2026-12-23`
   — work on the stack tip; the dispatcher's landing order handles
   the rest. After any rebase, re-run the pre-commit-equivalent pair
   at the rewritten tip (docs/agent_dispatch.org §2 #1796):
   `scripts/memory-gate.sh --preflight cargo fmt --all -- --check`
   and `python3 -B scripts/layout_review.py --self-test`.
3. **Re-verify the premises at that tree, with a STOP clause.**
   Re-run: the self-test (expect 113 PASS / 0 FAIL), the corpus
   battery both modes (expect the §11 numbers against the same
   golden state — re-derive the before-baseline per the drift note
   if the tree's goldens differ), and the census instrument
   (Appendix A; expect P8/P9 totals: 1888 singles / 1035 judgable /
   53 sub-floor / 0 sub-floor text / day cells 6.78:1). If ANY
   premise moved — self-test count, corpus totals beyond the
   documented #2139 sidecar effect, census counts, or the day-cell
   compliance verdict — STOP and report; do not re-derive the plan's
   decision from a moved corpus silently.

## 16. Backlog duty executed from this pass

- Filed **`backlog: low-contrast NonText affordances — drag-handle
  crosses 1.14–4.16:1, scrollbar pills 1.14:1, solid colour dots
  2.34–4.40:1, chevron halves 2.22–3.77:1, spinner/clock icons
  3.88–4.18:1 (53 analyzer-census rows)`** — the §4.2 population is a
  real shipped-surface accessibility observation that no existing
  issue covers (searched: "contrast", "non-text", "scrollbar thumb";
  neighbours #2311–#2321 are sibling PRs) and that option (c)
  deliberately does not fix (a text invariant must not absorb it; the
  proper home is a non-text contrast invariant, a capability that
  does not exist today). Labels at filing: `backlog`, `ui`,
  `accessibility`, `p3`, `effort:medium`, `scope:new`; body = the
  census summary + a permalink to this plan (branch copy; the
  dispatcher repoints it at main after the merge). Issue number
  recorded in the stage-1 report and on #2310's plan comment.
- Commented on #2310 with the plan link, the ruling questions, the
  recommendation, and the one-sentence shipped-surface verdict
  (§19/§6).

## 17. Stage-2 prompt (paste-ready)

```text
You are the stage-2 IMPLEMENTATION agent for chunk #2310 ("layout_review.py Q1 single-component line gate", branch fix/layout-review-q1-single-component-lines-2026-12-23) in the taskboard repo.

BINDING RULES (read first, in this order):
1. /var/tmp/tbdisp-verify/AGENT-RULES.md — the dispatcher's rules (law).
2. .artifacts/templates/stage-digests/implementer.md — your stage digest.
3. docs/agent_dispatch.org and AGENTS.md.
4. The stage-1 plan: .artifacts/plans/2026-12-23-layout-review-q1-single-component-lines-plan.md (committed on your branch) — its §2 premises, §5 options, §7 decisions, §8 allowed diff, §9 proof protocol, §11 corpus proof and §15 sequencing are binding; deviations need a recorded reason.
5. Issue #2310 WITH its comments: gh api repos/D4id4los/taskboard/issues/2310 and .../issues/2310/comments — the dispatcher's recorded ruling on the plan's §19 question decides your branch (accepted vs exception). If no ruling is recorded: STOP and report.

THE CWD TRAP (binding): your shell resets its working directory on EVERY command — every command starts with: cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-layout-review-q1-single-component-lines-2026-12-23 &&  — never read or measure code in /home/viktoria/src/taskboard (a stale checkout, and a DIFFERENT clone from this lane's). Check git rev-parse --abbrev-ref HEAD and git status --short before you touch anything. Your worktree and branch already exist (the stage-1 docs commit is landed on the branch). If the worktree is missing, recreate it anchored to THIS lane family's primary checkout: git -C /home/viktoria/nextcloud/viktoria/programming/taskboard worktree add /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-layout-review-q1-single-component-lines-2026-12-23 fix/layout-review-q1-single-component-lines-2026-12-23 — never git worktree add <path> main. Then run scripts/worktree-doctor.sh from that same primary checkout first (nonzero exit = a resource floor is breached: STOP and report).

SEQUENCING GATE (your first action, before any work — plan §15): git fetch origin --prune; if PR #2321 (the #2208 chip-scale chunk) has landed on origin/main, git rebase origin/main; if NOT, git rebase origin/fix/layout-review-chip-scale-solids-2026-12-23 (your premises live at its tip 38966b2a3). After the rebase re-run the pre-commit-equivalent pair at the rewritten tip: scripts/memory-gate.sh --preflight cargo fmt --all -- --check and python3 -B scripts/layout_review.py --self-test.

PREMISE RE-VERIFICATION (plan §15, with the STOP clause): re-run at your tree — (1) the self-test (expect 113 PASS / 0 FAIL before your change), (2) the corpus battery BOTH modes (expect 3091 --geometry / 2539 flag-less against the stage-1 golden state; if your tree's goldens differ from origin/main @ 20aa36f86, re-derive the before-baseline by running the PRE-change script against YOUR tree from a scratch copy under /var/tmp — never quote a stale number), (3) the census instrument (plan Appendix A; expect 1888 singles / 1035 judgable / 53 sub-floor / 0 sub-floor text / the 14 habit-history day-cell singles at 6.78:1). Any moved premise: STOP and report — do not silently re-derive the decision.

IMPLEMENTATION (exactly per the recorded ruling's branch; plan §8/§9):
- ACCEPTED branch (recommended): extend the Q1_MIN_LINE_COMPONENTS comment block with the census-evidence paragraph from plan §8 (verbatim modulo recorded reasons) and append the ONE currently-pins bridged-day-cell pin + fixture from plan §8 at the end of self_test (house style; structural assertion; verify the fixture groups to ncomp=1 with a sub-floor sampled pair while building it — print once, assert structurally in the landed pin). Self-test must go 113 → 114 PASS, 0 FAIL. No RED step exists (no behaviour change); quote the before/after self-test runs for the commit body.
- EXCEPTION branch: the calibrated constants + the admission predicate inside _q1_line_in_scope (signature gains mask+scale; update both call sites), pins RED-first (plan §9): the sub-floor bridged-cell pin FAILS before the predicate (quote the RED run), passes after (quote GREEN); the plus-cross anti-pin and the sub-scale note-count pin must pass in both states. Re-measure the admission counts at your tree (plan §5 variants: 270/284/288 with 0 sub-floor) and record them in the commit body. If the text/NonText fill overlap of plan §2 P11 persists at your tree (dense "1" >= pill fill, or "N" >= circle fill), STOP and report — the predicate is not implementable as a calibrated-constants change (plan §7 D5).

GATES (Python-only chunk — no cargo beyond fmt and the hook):
- The pre-commit hook runs on your commit (a .py-only diff takes the docs-only clippy mode; this lane's target dir has never built so the clippy step skips per #2211). Never --no-verify.
- scripts/memory-gate.sh --preflight cargo fmt --all -- --check (preflight mode; compiles nothing).
- python3 -m py_compile scripts/layout_review.py — clean.
- python3 -B scripts/layout_review.py --self-test — exit 0, expected pass count (114 accepted / 116 exception, per plan §10).
- The §11 corpus battery BOTH modes with the identity proof: accepted branch = findings byte-identical to your re-derived before-baseline, both modes, 19 skip notes unchanged; exception branch = findings rows delta exactly 0, only the 12 sub-scale skip-note texts of plan §2 P14 change, everything else byte-identical; two consecutive runs cmp-identical. All --out files under /var/tmp, never in the tree.
- Golden ledger (plan §12): git status --short shows only scripts/layout_review.py (+ docs); git diff origin/main...HEAD -- crates/taskboard-ui-slint/tests/ must be empty.
- NOT your gates: the coverage trio (never locally — CI's Code Coverage job is the oracle), cargo clippy, cargo deny, nextest, cargo mutants (never in stage 2 — operator ruling 2026-12-16), the SonarCloud dupscan (.rs-only; not applicable — your staged diff has no .rs bytes; the plan §10 names the stand-in run and records why no run is required).

LONG-COMMAND DISCIPLINE (binding, verbatim): a subagent is killed after ~600s without observable activity — any command expected over ~5 minutes runs backgrounded with short interleaved polls and useful work between polls; commit all landed work BEFORE any wait. When the gate lock is contended and no other useful work remains, never block: commit all landed work, report "gate deferred: lock held by <holder>", and end the stage. Every cargo invocation routes through scripts/memory-gate.sh (preflight mode for the fmt check). Before committing: grep MemAvailable /proc/meminfo must be >= 16000000 kB.

RULES THAT BIND THE CODE: no text assertions (the pins assert structure: no finding / exactly one fix-now finding / the note's counted n); no per-finding tuning (any constants are corpus-calibrated, evidence-commented, logical px x scale); one behaviour, one test, lowest layer (pins live in self_test; do not add golden-level duplicates); the currently-pins pin is NAMED as debt per AGENTS.md §5; do not weaken the existing singleton-icon pin (:3137-3144) or the #2288 note pins (:3934-3982) — verify they stay GREEN; scratch (census script, crops, --out files) never lands — /var/tmp only; no SPDX header on layout_review.py (match the file as it is); background hygiene: stop only background commands YOU started, by the task id or PID your own tool call returned — never kill by a command pattern (the dispatcher's tbdisp-* landing chains run on this box).

COMMIT: exactly one commit. Accepted branch: docs(layout-review): record the Q1 single-component census and pin the accepted skip (#2310). Exception branch: fix(layout-review): admit text-shaped single-component lines at the Q1 gate (#2310). Body = the self-test before/after quotes, the corpus identity totals with the tree they were measured at, the census re-verification counts. Amend later review fixes into it (no duplicate-subject fixups).

No push, no PR — shipping is stage 3's last task. Never push to or merge main.

BACKLOG (standing authorization): the moment you find out-of-scope work, search first (gh issue list --repo D4id4los/taskboard --search "<keywords>" --state all --limit 20) and comment on the existing issue or file a new backlog: issue with the FULL label set (queue backlog; category; priority; effort; scope — existing labels only). Report the numbers.

Report: per-gate results, the self-test quotes, the premise re-verification counts, the corpus identity proof per mode, the ruling branch executed, any deviation from the plan and why.
```

## 18. Stage-3 prompt (paste-ready)

```text
You are the stage-3 REVIEW agent for chunk #2310 ("layout_review.py Q1 single-component line gate", branch fix/layout-review-q1-single-component-lines-2026-12-23).

BINDING RULES (read first, in this order):
1. /var/tmp/tbdisp-verify/AGENT-RULES.md — the dispatcher's rules (law).
2. .artifacts/templates/stage-digests/reviewer.md — your stage digest.
3. docs/agent_dispatch.org and AGENTS.md.
4. The stage-1 plan: .artifacts/plans/2026-12-23-layout-review-q1-single-component-lines-plan.md — §2 premises, §8 allowed diff, §9 proof protocol, §11 corpus proof, §12 golden ledger and §15 sequencing are your review checklist; the code-quality mandate below applies to you.
5. Issue #2310 WITH its comments — the dispatcher's recorded §19 ruling decides which branch the diff must implement; reviewing the wrong branch is a BLOCKER finding.

THE CWD TRAP (binding): every command starts with: cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-layout-review-q1-single-component-lines-2026-12-23 &&  — never read or measure code in /home/viktoria/src/taskboard. Check git rev-parse --abbrev-ref HEAD and git status --short before you touch anything.

BEGIN BY REBASING ONTO THE LANDED BASE: git fetch origin --prune; if PR #2321 landed, git rebase origin/main, else stay on the stack tip; drop already-merged duplicates if any; resolve only real conflicts; push --force-with-lease if the rebase rewrote history. A rebase replay skips the pre-commit hook (docs/agent_dispatch.org §2 #1796): re-run scripts/memory-gate.sh --preflight cargo fmt --all -- --check and python3 -B scripts/layout_review.py --self-test at the rewritten tip before reviewing.

REVIEW the full branch diff versus the post-rebase base (git diff origin/main...HEAD) against the plan's acceptance criteria:
1. Diff shape: EXACTLY scripts/layout_review.py plus the plan docs. Accepted branch: the census-evidence comment inside the Q1_MIN_LINE_COMPONENTS block + ONE currently-pins pin + fixture at the end of self_test — nothing else. Exception branch: constants + predicate + pins only. Any other path is a finding. git diff origin/main...HEAD -- crates/taskboard-ui-slint/tests/ must be empty (golden ledger, plan §12).
2. The existing pins must not have been weakened: the singleton-icon pin (:3137-3144) and the #2288 sub-scale note pins (:3934-3982) are present and passing. The new currently-pins pin carries the debt-naming label; its assertion matches the recorded ruling's branch.
3. Exception branch only: the predicate sits inside _q1_line_in_scope (both call sites updated); the constants are evidence-commented with the stage-2 census (calibrated-constants law: no per-finding magic numbers); the admission counts and the fill-overlap check are quoted in the commit body; any moved premise was a STOP, not a silent re-derivation.
4. Re-run the §11 corpus battery yourself in BOTH modes with the identity proof (accepted: byte-identical findings, 19 notes; exception: 0 findings rows + exactly the 12 P14 note changes; two-run cmp identity). Quote totals with the tree measured at. A delta beyond the predicted set is a BLOCKER: diagnose, do not re-baseline expectations.
5. The habit-history day-cell verdict is the chunk's bite boundary — verify the census still shows the 14 singles at 6.78:1 and (accepted branch) that the currently-pins pin is exactly what documents their unjudged state.

CODE-QUALITY MANDATE (stage 3, every chunk): (a) code quality: the comment states constraints and census evidence, not narration; no dead code or speculative generality; the fixture reads in the house constructed-case style; (b) SRP: the pin/constant lives in the sampler's own seam — no discovery, grading, or reporting reach-through; (c) one level of abstraction per hunk. Findings are fixed on the branch by amending the single chunk commit (no duplicate-subject fixups; every commit lands on main verbatim).

GATES (Python-only chunk): the pre-commit hook (automatic), scripts/memory-gate.sh --preflight cargo fmt --all -- --check, python3 -m py_compile scripts/layout_review.py, python3 -B scripts/layout_review.py --self-test (exit 0, expected count), the §11 corpus battery both modes. NOT yours: the coverage trio, cargo mutants (never — mutations only in dedicated mutation work, operator ruling 2026-12-16), nextest, the dupscan (.rs-only; not applicable per plan §10).

SHIP (your scope ends at PR-open): push the branch (git push --force-with-lease origin fix/layout-review-q1-single-component-lines-2026-12-23), open the PR to main with gh: title matching the landed commit subject; body Closes #2310 (the ONLY close-keyword line — and only if the ruling adopted the recommended branch and the issue is fully answered; otherwise relate, don't close) plus related-not-closed: the NonText contrast backlog issue (commented, untouched), #2208/#2209/#2265/#2281/#2288 (the stacked predecessors). Do NOT watch CI — the dispatcher owns gh pr checks --watch, the mergeStateStatus CLEAN verification, teardown, and at-merge closures. main is branch-protected; never merge.

LONG-COMMAND DISCIPLINE (binding, verbatim): a subagent is killed after ~600s without observable activity — any command expected over ~5 minutes runs backgrounded with short interleaved polls and useful work between polls; commit all landed work BEFORE any wait. Gate-lock contention: never block — commit, report "gate deferred: lock held by <holder>", end the stage. Every cargo invocation routes through scripts/memory-gate.sh (preflight for the fmt check). Before committing: grep MemAvailable /proc/meminfo >= 16000000 kB.

BACKGROUND HYGIENE (binding): stop only background commands YOU started, by the task id or PID your own tool call returned; never kill by a command pattern — the dispatcher's tbdisp-* landing chains and other agents' commands run on this box.

BACKLOG (standing authorization): out-of-scope findings become backlog: issues (search first; full label set at filing; existing labels only). Report the numbers.

Teardown is the DISPATCHER's, not yours — do not remove the worktree.

Report: verdict, findings (functional + mandate), what you fixed, PR URL, and the re-run evidence (self-test count, corpus identity numbers per mode, the census re-verification counts).
```

## 19. Needs a ruling

**Q1 — Which branch does the chunk implement for the Q1
single-component gate?** The issue's own direction names both;
today's measured corpus decides between them, and the choice between
"accept a documented limit" vs "add calibrated admission machinery"
is a tool-policy call that is not stage 1's to make.

1. **Documented acceptance (RECOMMENDED).** Extend the gate's
   calibration comment with the census verdict, add one
   `..._currently_pins_...` pin for the bridged-day-cell shape, file
   the NonText debt where it belongs (done: the backlog issue of
   §16). Reasoning: zero sub-floor text exists in the population
   (the issue's samples were pre-#2208 mask blends, disproven at the
   tip — §4.1); every correct admission predicate reports zero
   findings today (P12), so the machinery's only payoff is
   hypothetical; the measured text/NonText fill distributions overlap
   (0.875 vs 0.852, 0.833 vs 0.832 — P11), which fails the calibrated
   -constants law's stability expectation and plants future false
   fix-now rows on chip-scale circles; effort:low is honoured by a
   comment + pin chunk. Cost: none beyond the comment and pin; the
   coverage gap stays documented as debt, re-examinable by flipping
   the shared fixture's pin if a future corpus re-runs this
   calibration with a stable separation.
2. **Topology-aware admission (option (a), refined predicate).**
   Admit ncomp==1 lines with fill [0.55, 0.90], aspect [0.6, 3.0],
   min-side < 24 logical (reusing `CHIP_MIN_SIDE_LOGICAL`), constants
   evidence-commented; findings delta 0, +288 lines judged, 12
   sub-scale note changes (P14), pins RED→GREEN. Choose this if the
   operator wants the day-cell digits UNDER judgment today (a future
   token regression on the calendar becomes visible to the analyzer)
   and accepts the measured overlap margins (upper fill edge 0.025
   above the dense "1", solid dots 0.038 above that) as stable enough.
3. **Raw floor flip (option (b)) — measured and rejected.** Lowering
   `Q1_MIN_LINE_COMPONENTS` to 1 with no guard adds 53 false fix-now
   rows over 43 goldens (P13), on exactly the icon/dot/pill shapes the
   gate was calibrated against; with any effective guard it collapses
   into option 2. Listed for completeness; not viable.

**Does a user see anything?** No — the chunk edits an advisory
offline analysis script (comment + self-test pin, or the analyzer's
admission predicate); no binary, golden, sidecar, app, or CI-policy
byte moves, and the app's rendered UI is untouched in every branch.

## 20. Mutation hand-off note (a note only — no stage-2/3 duty)

For a future dedicated mutation-testing chunk (never stage 2/3;
operator ruling 2026-12-16): the natural targets if the exception
branch ever lands are the predicate's three conditions and constants
in `_q1_line_in_scope` (each boundary a candidate; the
bridged-cell pin kills weakening mutants, the plus-cross anti-pin and
the corpus identity battery kill widening mutants). On the accepted
branch the target is `Q1_MIN_LINE_COMPONENTS` itself and the skip
return at `:1495-1496` — the singleton pin (`:3137-3144`) and the new
debt pin are the killers. Scoped spelling per
docs/testing_strategy.org §13 (#1739): pair `--file
scripts/layout_review.py` with an unanchored `--re
'single|Q1_MIN_LINE_COMPONENTS|q1_bridged'`, via
`scripts/mutants-gate.sh`.

## Appendix A — the census instrument (as run; planner scratch under /var/tmp)

The instrument ran at `/var/tmp/tbdisp-2310/census2310.py` (quoted
below in full), aggregation at
`/var/tmp/tbdisp-2310/aggregate2310.py`, crops via the quoted PIL
commands. It is scratch: it never lands in the tree; stage 2 quotes or
re-creates it under `/var/tmp`.

```python
"""Census instrument for issue #2310 (planner stage 1, measured at the
layout_review tip 38966b2a3).

Reproduces analyze_golden's pipeline up to the detect_q1 seam exactly
(content_mask -> connected_components -> panel_glyphs -> detect_t1 ->
lines, layout_review-tip.py:2050-2060) and then:

1. counts every grouped line by component count (the population census);
2. for every ncomp == 1 line inside Q1's raster gates (h >= 8 px, w >= 3
   px) and domain (scale >= 1.0), forces the sampler by temporarily
   setting Q1_MIN_LINE_COMPONENTS = 1 and records the measured ink/bg
   pair via a contrast_ratio recorder (the exact float, not the metric
   string's rounded form);
3. records the shape/topology stats a predicate would need: bbox fill,
   unique colours in the padded box, sibling singles (a row of same-size
   cells), the em branch, and the member box.

Run:  python3 -I -B census2310.py <goldens-dir> <out.json>
Scratch only — never lands in the tree (issue #2310 stage-1 instrument).
"""

import importlib.util
import json
import sys
from pathlib import Path

import numpy as np

SCRIPT = "/var/tmp/tbdisp-2310/layout_review-tip.py"

spec = importlib.util.spec_from_file_location("lrtip", SCRIPT)
mod = importlib.util.module_from_spec(spec)
spec.loader.exec_module(mod)

goldens = Path(sys.argv[1])
out_path = Path(sys.argv[2])

# Recorder around contrast_ratio: _eval_q1_line calls it exactly once
# (layout_review-tip.py:1533) with the REPORTED ink/bg (post un-blend).
recorded = []


def _recording_contrast_ratio(a, b):
    r = mod.contrast_ratio_orig(a, b)
    recorded.append({"ink": tuple(int(v) for v in a), "bg": tuple(int(v) for v in b), "ratio": r})
    return r


mod.contrast_ratio_orig = mod.contrast_ratio
mod.contrast_ratio = _recording_contrast_ratio

manifest = mod.read_manifest(goldens)
report = {"goldens": {}, "totals": {"singles_judged": 0, "singles_subfloor": 0}}
for entry in manifest:
    name = entry["name"]
    axes, note = mod.entry_axes(entry)
    if note:
        continue
    scale = float(axes["scale"])
    rgb = mod.load_golden(goldens, name)
    mask, bg = mod.content_mask(rgb)
    components = mod.connected_components(mask)
    panel_boxes, q1_mask = mod.panel_glyphs(mask, rgb, scale, components)
    _t1f, _tskip, lines = mod.detect_t1(mask, scale, components, extra_glyphs=panel_boxes)
    gbg_t = tuple(int(v) for v in bg)
    dark_scrim, light_scrim = mod.canvas_scrim_flags(gbg_t)

    ncomp_hist: dict[int, int] = {}
    singles = []
    below_raster = 0  # ncomp==1 but outside Q1's h/w raster gates
    h_px = rgb.shape[0]
    w_px = rgb.shape[1]
    pad = mod.Q1_BOX_PAD_PX

    single_lines = []
    for idx, line in enumerate(lines):
        x0, y0, x1, y1, ncomp, members = line
        ncomp_hist[ncomp] = ncomp_hist.get(ncomp, 0) + 1
        if ncomp == 1:
            single_lines.append(idx)

    # Sibling predicate data: rows of same-size singles.
    single_boxes = [lines[i] for i in single_lines]

    for idx in single_lines:
        x0, y0, x1, y1, ncomp, members = lines[idx]
        w = x1 - x0 + 1  # x extent (width)
        h = y1 - y0 + 1  # y extent (height)
        if h < mod.Q1_MIN_LINE_HEIGHT_PX or w < mod.Q1_MIN_LINE_WIDTH_PX:
            below_raster += 1
            continue
        if scale < mod.Q1_SUBSCALE_MIN_SCALE:
            continue  # outside Q1's domain entirely (#2288 note counts these)
        recorded.clear()
        old_gate = mod.Q1_MIN_LINE_COMPONENTS
        mod.Q1_MIN_LINE_COMPONENTS = 1
        try:
            finding = mod._eval_q1_line(
                q1_mask, rgb, gbg_t, dark_scrim, light_scrim, lines[idx], scale
            )
        finally:
            mod.Q1_MIN_LINE_COMPONENTS = old_gate
        rec = recorded[-1] if recorded else None
        em, branch = mod.line_em(h, members, scale)
        box_mask = q1_mask[y0 : y1 + 1, x0 : x1 + 1]
        comp_px = int(box_mask.sum())
        py0, py1 = max(0, y0 - pad), min(h_px - 1, y1 + pad)
        px0, px1 = max(0, x0 - pad), min(w_px - 1, x1 + pad)
        box_rgb = rgb[py0 : py1 + 1, px0 : px1 + 1].reshape(-1, 3)
        uniq = np.unique(box_rgb, axis=0)
        cy = (y0 + y1) / 2
        siblings = 0
        for k, sidx in enumerate(single_lines):
            if sidx == idx:
                continue
            sx0, sy0, sx1, sy1, sn, _sm = single_boxes[k]
            scy = (sy0 + sy1) / 2
            sh = sy1 - sy0 + 1
            if abs(scy - cy) <= 0.25 * h and abs(sh - h) <= 0.25 * h:
                siblings += 1
        large = em >= mod.LARGE_TEXT_EM_LOGICAL
        floor = mod.LARGE_MIN_RATIO if large else mod.BODY_MIN_RATIO
        sub_floor = bool(rec and rec["ratio"] < floor)
        # tail uniqueness: the sampler's extreme-tail computation, verbatim
        # seam (_eval_q1_line :1502-1511)
        tail_uniq = None
        box = rgb[py0 : py1 + 1, px0 : px1 + 1].reshape(-1, 3)
        boxmask = q1_mask[py0 : py1 + 1, px0 : px1 + 1].reshape(-1)
        content = box[boxmask]
        if content.size:
            noncontent = box[~boxmask]
            lbg = mod._modal_colour(noncontent) if noncontent.size else gbg_t
            dev = np.abs(content.astype(np.int64) - np.array(lbg)).max(axis=1)
            if int(dev.max()) <= mod.Q1_LOCAL_NOISE_FLOOR:
                tail_uniq = 0
            else:
                content2, lbg2, dev2 = mod._peel_container_fill(content, lbg, dev)
                extreme = content2[
                    dev2 >= np.percentile(dev2, mod.Q1_INK_EXTREME_PERCENTILE)
                ]
                tail_uniq = int(len(np.unique(extreme, axis=0)))
        singles.append(
            {
                "box": [int(x0), int(y0), int(w), int(h)],
                "box_logical": [round(w / scale, 1), round(h / scale, 1)],
                "em": round(em, 2),
                "em_branch": branch,
                "large": large,
                "floor": floor,
                "pair": rec,
                "sub_floor": sub_floor,
                "would_report": finding is not None,
                "comp_fill": round(comp_px / (w * h), 3),
                "box_uniq_colours": int(len(uniq)),
                "tail_uniq": tail_uniq,
                "siblings": siblings,
                "member0": [int(members[0][0]), int(members[0][1]),
                            int(members[0][2] - members[0][0] + 1),
                            int(members[0][3] - members[0][1] + 1)],
            }
        )
        report["totals"]["singles_judged"] += 1
        if sub_floor:
            report["totals"]["singles_subfloor"] += 1

    report["goldens"][name] = {
        "scale": scale,
        "lines_total": len(lines),
        "ncomp_hist": {str(k): v for k, v in sorted(ncomp_hist.items())},
        "singles_below_raster_scope": below_raster,
        "singles": singles,
    }

with open(out_path, "w") as fh:
    json.dump(report, fh, indent=1)
print(f"wrote {out_path}")
print("totals:", json.dumps(report["totals"]))
```

Crop commands (classification evidence; regenerate any row):

```python
from pathlib import Path
from PIL import Image
GOLD = Path("crates/taskboard-ui-slint/tests/goldens")
golden, box, pad = "habit-history-1.0-1000", [495, 352, 9, 8], 16  # example row
x, y, w, h = box
im = Image.open(GOLD / f"{golden}.png").convert("RGB")
crop = im.crop((max(0, x - pad), max(0, y - pad), x + w + pad, y + h + pad))
crop = crop.resize((crop.width * 10, crop.height * 10), Image.NEAREST)
crop.save(f"/var/tmp/tbdisp-2310/crops/{golden}-{x}-{y}.png")
```

Crops inspected this pass (one per family + the text families):
hh-digit-495-352 ("15" ring-bridged), hh-digit-260-392 ("11"
ring-bridged), hh-8x8-966-86 (plus cross), hh-8x8-580-267 (chevron),
notif-tall-564-24 (scrollbar pill), board-tall-529-24 (scrollbar
pill), settings-blue-120-752 (solid dot), labels-red-472-309 (solid
dot), iconprobe-24-336 (spinner), iconprobe-268-242 (chevron
half), iconprobe-27-290 (chevron half), todaylight-920-813 (clock
icon), tv15-dot-955-401 (plus cross), labels-970-267 (plus cross),
today15-949-129 (plus cross), tvlight-20-82 (chevron half, light),
setlight-28-90 (chevron half, light), tvlight-970-267 (plus cross,
light), labelsovl-602-404 (plus cross), multi-0-task-view-focus-cell
(stopwatch icon), multi-3-review-ledger ("-06" bridged text),
adm-top-today-16-864 (chip-scale grey circle), adm-top-widget-75-292
(chip-scale grey circle), adm-top-labels-441-348 ("N" glyph),
adm-mid-action-80-87 ("0" glyph).

## Completion bookkeeping

- At merge, the dispatcher closes #2310 (only if the recorded ruling
  adopted the recommended branch and the PR body's single
  `Closes #2310` line is present) and repoints the branch-copy plan
  permalink on the NonText backlog issue at main.
- Stays open, untouched: the NonText contrast backlog issue (§16,
  owns the 53-row population), #2281 (chip-as-line T1 rows — disjoint
  seam), #2206 (unscrimmed card-fill blindness, needs-design),
  #1894 (text-size floor audit — the sub-scale legibility sibling).
- The census scratch (`/var/tmp/tbdisp-2310/`) is planner-stage
  scratch; stage 2 recreates or quotes it from Appendix A.
