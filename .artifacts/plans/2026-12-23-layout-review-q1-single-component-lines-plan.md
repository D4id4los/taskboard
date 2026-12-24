# [Plan] layout_review.py Q1 single-component line gate — the calibrated admission (decision 25, option 2) (#2310)

- **Date**: 2026-12-23 (revised 2026-12-24 for operator decision 25 —
  option 2, calibrated admission; every number below is re-measured at
  the CURRENT tree, `origin/main` @ `8577da19a`).
- **Kind**: chunk plan — three-stage agent execution (planning →
  implementation → review) for the single chunk of issue `#2310`: the
  calibrated admission of text-shaped single-component lines at the Q1
  gate. The code delta is one admission predicate + four constants +
  thirteen self-test pins; the analyzer's findings output is expected
  byte-identical.
- **Origin**: issue #2310 (with its comments — notably decision 25:
  comment `7988772184` holds the three measured options for the
  operator, comment `7997175979` records the ruling); its predecessor
  chain #1912 → #2208 → #2209/#2265/#2281/#2288 (all five landed on
  `main` as PRs #2308, #2313, #2317, #2318, #2321) plus #2327's
  container-fill peel guard (PR #2344, merged as `8577da19a`); the
  sibling chunk plans on the same file:
  `.artifacts/plans/2026-12-23-layout-review-swatch-ink-sampler-plan.md`
  (#2209) and
  `.artifacts/plans/2026-12-23-layout-review-chip-scale-solids-plan.md`
  (#2208).
- **Status**: READY for stage 2. The `Needs a ruling` question is
  answered: **decision 25, option 2 — calibrated admission** (recorded
  on #2310 by the operator, 2026-12-23 15:55 CET; §6). No ruling is
  pending. Stage 2's first duty is the premise re-verification of §15
  (with its STOP clause) at whatever tree it starts from.

## 1. Verdict (re-measured at the current tree, 8577da19a)

The original plan (commit `818d488da`) measured at the five-chunk stack
tip `38966b2a3` and recommended documented acceptance. The operator
ruled otherwise (decision 25, option 2), and the tree has since gained
#2327's container-fill peel guard, which moved this plan's headline
numbers. Everything below is the re-measured state:

1. **The gate exists as described.** `_q1_line_in_scope` declines any
   line with fewer than `Q1_MIN_LINE_COMPONENTS = 2` members
   (`scripts/layout_review.py:1447-1459`, applied at `:1537` with the
   early return "single component (icon/dot/pill/stem) or sub-gate
   raster size" at `:1538`, and counted for the #2288 sub-scale skip
   note at `:1625`). The calibration comment at `:266-272` names the
   original anti-speckle reasoning; it is rewritten by this chunk
   (§8).
2. **The population (re-census at `8577da19a`)**: 4454 grouped lines
   corpus-wide (was 4453), **1889 single-component** (was 1888), of
   which **1035 are judgable** by Q1's own raster/domain gates
   (h ≥ 8 px `:258`, w ≥ 3 px `:264`, scale ≥ 1.0 `:342` — unchanged),
   792 sit below the raster gates (was 791) and 62 on sub-scale goldens
   inside the raster gates (the #2288 skip-note population; the notes
   counted 39 in-scope lines at this tree — the note counts lines, not
   singles, so the two figures answer different questions).
3. **The issue's three measured samples remain disproven.** All 22
   habit-history calendar day-cell singles measure 5.13:1–8.63:1
   (compliant); the issue's 1.24/1.44/4.17:1 samples were blends of the
   pre-#2208 mask (§4.1, unchanged).
4. **The sub-floor forced census is now 24 rows, not 53.** Forced
   -sampling the 1035 judgable singles with the component floor at 1
   yields **24 sub-floor rows** (the #2327 chunk recorded the same
   figure; confirmed). The 53-row list contained 31 peel artefacts —
   all in the drag-handle-cross family, which #2327's
   `PEEL_FILL_MIN_SIDE_LOGICAL` guard (`:326`, applied `:1494`) now
   samples at their honest 4.52–4.91:1 pairs — and it was missing 2
   real-text stems that surfaced once the artefact blend was gone
   (§4.2). **One sub-floor text family now exists in the population**:
   the dim "task-1" chip digit at 2.90:1 (2 rows over 2 goldens, filed
   as #2347) — and the ruled band still excludes it, by shape (§4.2).
5. **The ruled admission measured.** The decision-25 band (fill
   0.55–0.90, aspect 0.6–3.0, smallest side < 24 logical) admits
   **288 of the 1035 judgable singles** (exact-float count, over 89
   goldens), produces **zero findings delta in both output modes**, and
   changes **exactly twelve sub-scale skip-note counts**. All three
   figures equal the ones recorded in the decision-25 comment — which
   was measured at the OLD tip; the agreement across the #2327 script
   change is itself evidence the band is population-stable (§3, §11).
6. **Consequence.** The chunk is option 2 as ruled: the admission
   predicate + constants land; the 288 text-shaped singles come under
   judgment (all compliant today — findings delta 0); the 24-row
   sub-floor population stays unjudged by shape, each of its families
   pinned by a named anti-pin; the 2 real-text stems stay unjudged as
   recorded debt (#2347, and the `..._currently_pins_...` stem test of
   §7).

## 2. Premises (re-measured 2026-12-24 at origin/main 8577da19a)

All line citations refer to `scripts/layout_review.py` at
`8577da19a` = this lane's worktree HEAD's parent (`git diff
8577da19a -- scripts/layout_review.py` is empty; the only commit
beyond it is this lane's plan docs commit `818d488da`). Golden-corpus
numbers are measured against this tree's goldens (byte-identical to
`origin/main`'s; 118 sidecar files and one PNG — today-habits-kiosk
-0.5-1000.png — differ from the old tip `38966b2a3`'s goldens, which
is part of why the old totals are superseded).

- P1 — Corpus oracle (binding spelling, AGENT-RULES.md):
  `python3 -B scripts/layout_review.py crates/taskboard-ui-slint/tests/goldens
  --geometry`. Advisory-first: exit 0 regardless of findings.
- P2 — **Baselines at `8577da19a` (planner-measured 2026-12-24;
  supersede the old P2's 113 / 3091 / 2539)**: self-test **115 PASS /
  0 FAIL** (113 pins at the old tip + the two #2327 peel-guard pins);
  `--geometry` **3430 findings** (A1 1203, A2 708, C1 22, G1 31, G2
  850, G3 14, I1 59, M1 17, Q1 1, T1 525) with **19 Q1 sub-scale skip
  notes** whose n= counts sum to **39**; flag-less **2535 findings**
  (A1 1203, A2 708, C1 22, I1 59, M1 17, Q1 1, T1 525). The G-class
  moves (G2 526 → 850, G3 2 → 14, G1 24 → 31) and the A1 move (1207 →
  1203) are golden-state drift on `main` since the old measurement
  (the 118 sidecar files + 1 PNG above; sidecars feed only the
  geometry-mode G classes, and the one changed PNG shifts A1 by −4 in
  both modes) — not script behaviour. Stage 2 re-derives its
  before-baseline per §11's drift note.
- P3 — The single Q1 finding on the corpus at this tree is unchanged:
  the habit-history streak-cell row (`habit-history-1.0-1000` (881,200)
  37×37, 2.2:1, fix-now, Large).
- P4 — Q1 seam: `analyze_golden` (`:2088`) runs `content_mask` →
  `connected_components` → `panel_glyphs` (`:1145`, returning the
  published `q1_mask`) → `detect_t1` (`:1373`, returning `lines`) →
  `detect_q1` (`:1598`) which loops `_eval_q1_line` (`:1526`).
  Admission lives in `_q1_line_in_scope` (`:1447-1459`): `ncomp ≥
  Q1_MIN_LINE_COMPONENTS` (`:273`), height ≥
  `Q1_MIN_LINE_HEIGHT_PX = 8` (`:258`), width ≥
  `Q1_MIN_LINE_WIDTH_PX = 3` (`:264`); the #2288 skip note counts
  in-scope lines through the same function (`:1625`).
- P5 — The sampler's anti-FP machinery inside `_eval_q1_line`: local
  -noise floor (`:282`, `:1550`), the container-fill peel with the
  #2327 container-scale guard (`:1462-1498`, guard at `:1494`, called
  `:1552`), the #2209 swatch-fill guard (`:1556-1571`), extreme-tail
  ink sampling (`:250`, `:1555`), scrim recovery (`:1501-1523`,
  `:1573`), role-class floors via `line_em` (`:1269`, `:1578`).
  `grade_for` (`:2002`) grades every sub-floor Q1 finding fix-now.
- P6 — Chip-solid machinery from #2281: `is_chip_solid` (`:1080-1085`)
  with `CHIP_SOLID_FILL = 0.85` (`:205`) and `CHIP_MIN_SIDE_LOGICAL =
  24.0` (`:206`) excludes solid chip-scale blocks from T1 glyph
  candidacy BEFORE grouping. The admission predicate REUSES
  `CHIP_MIN_SIDE_LOGICAL` as its min-side bound (§7 D3) — the two
  predicates tile the shape space without a gap or overlap.
- P7 — The analyzer's pins are its `--self-test` cases; CI runs them as
  a step of the check/lint job. At `8577da19a`: **115 pins, all
  passing** (P2). The load-bearing pins this chunk must not weaken:
  the singleton icon/stem pin (`:3183-3191` — its 8×8 icon fixture is
  a SOLID square, bbox fill 1.0, above the ruled band's 0.90, and its
  2×11 stem fails the width gate, so it stays GREEN under the
  predicate; stage 2 re-measures the fixture's fill before trusting
  this), the #2288 sub-scale note pins (`:3991-4030`, including the
  n=1 counter pin — its fixture is a TWO-block ncomp=2 line, unaffected
  by the single-component branch — and the n=0 counter pin
  `:4021-4029` — its 8×6 single block is below the height gate, so it
  stays n=0), and the #2327 peel pins (`:3159-3181`, ncomp=2 tiles,
  unaffected).
- P8 — Census population (the revision instrument, Appendix A; 117
  goldens at `8577da19a`; **supersedes the old P8's 1888/1035/791/428
  split only in the totals** — 4454 lines, 1889 singles, 792 below
  raster, 1035 judgable, 62 sub-scale in-raster): top singles goldens
  are now habit-history-1.0-1000 (48), icon-probe-1.0-392 (39),
  recur-editor-detach-armed-1.0-1000 (30), recur-editor-modal-1.0-1000
  (29).
- P9 — Damage census at this tree (**supersedes the old P9's 53 rows
  over 43 goldens**): forced-sampling the 1035 judgable singles yields
  **24 sub-floor rows over 22 goldens**, families in §4.2. The
  recorded #2327 figure ("24 rows; 31 artefact rows leave; 2
  export-dialog stems surface at their honest 2.9:1") is CONFIRMED in
  every part.
- P10 — Day-cell digits: habit-history-1.0-1000 carries 48 singles;
  the calendar region (x ∈ [255, 745], y ∈ [300, 480]) holds 22 of
  them, **19 admitted by the ruled band, all compliant (6.78:1–8.63:1)
  **, including the dense "1" cell at (262,352) (fill 0.875, aspect
  0.75, min-side 6 logical). Three calendar singles stay unadmitted
  and compliant: (263,312) (fill 0.625, aspect 0.5 < 0.6), (732,312)
  (fill 0.5 < 0.55) and **(650,315) (fill 0.923 > 0.90; compliant at
  5.13:1 — the issue's own second sample coordinate, now measuring the
  true pair the old mask hid)**.
- P11 — The ruled band's measured margins at this tree (exact-float
  census + instrumented prototype, Appendix A): admitted fill range
  0.552–0.893, aspect range 0.6–2.333, min-side range 6.0–17.0
  logical. Nearest measured rows OUTSIDE each edge: fill lower —
  0.548077 (task-view-3.0 20×26, compliant 13.5:1; margin 0.0019) and
  a family at 0.535–0.548; fill upper — scrollbar pill 0.911 (margin
  0.011) and solid dots 0.938; aspect lower — the #2347 stems 0.364
  and pills 0.225/0.525; aspect upper — nothing measured above the
  admitted maximum 2.333; min-side — **two chip-scale circle rows sit
  EXACTLY at 24.0 logical** (widget-catalogue-1.0-1000 (75,292) 24×24
  fill 0.840; widget-catalogue-3.0-3000 (224,876) 72×72 = 24.0
  logical, fill 0.806 — both in-band on fill and aspect, excluded only
  by the strict `<`), and the nearest admitted min-side is 17.0. The
  text/NonText overlap the old plan recorded (dense "1" 0.875 vs pill
  0.852; "N" 0.833 vs circle 0.832) still exists and is still inside
  the band on both sides — the operator accepted these thin margins
  explicitly in decision 25.
- P12 — **Ruled-guard admission measurement (the prototype of §8 run
  on the corpus at `8577da19a`; supersedes the old P12's option-(a)
  variants as the operative numbers, which it nonetheless reproduces
  exactly)**: admits **288** of 1035 (exact-float count; the
  3-decimal census JSON gives the same 288), sub-floor among admitted
  **0**, findings delta **0 rows in both modes**, skip-note changes
  **exactly 12** (P14). The three decision-25 numbers (288 / zero new
  findings / twelve notes) measured at the old tip all reproduce at
  the current tree.
- P13 — Raw floor-flip measurement (no guard): would emit the 24
  sub-floor rows as findings, 22 of them false NonText rows — measured
  and rejected, as before (now 24, not 53; the same conclusion).
- P14 — Sub-scale skip-note interaction (**re-measured; identical to
  the old P14's set**): the predicate changes the #2288 note counts on
  exactly 12 sub-scale goldens: board-0.5-600/1000/1500 and
  kiosk-board-0.5-1000 n=0→1; task-view-0.5-500, -600-700, -700, -900,
  -600-900, -1500-900 n=3→7; board-light-0.5-600 n=1→2;
  settings-0.5-1000 n=10→12. Note-count sum 39 → 70. Findings are
  unaffected (sub-scale emits none either way). The #2327 peel guard
  did NOT move these counts (it changes sampling, not scope), and the
  guard prototype's diff over the full findings output is
  byte-identical outside these 12 notes in BOTH modes.
- P15 — PR states: #2308/#2313/#2317/#2318/#2321 and #2327/#2344 are
  ALL MERGED (verified 2026-12-24 via `gh api`). The five-chunk stack
  the original plan sequenced behind has landed (rebase-merged, so its
  branch SHAs are rewritten; the content is on `main`). §15's
  sequencing gate reduces to: rebase onto `origin/main` and re-verify.

## 3. The census instrument, the population, and what is now judged

The instrument is planner-stage scratch (never lands in the tree; the
revision ran it at `/var/tmp/tbdisp-2310-rev/census2310-rev.py`,
quoted in full in Appendix A — the Appendix-A listing of the original
plan is the same instrument at the old tip; the revision listing adds
exact `aspect`/`min_side_logical` fields and points `SCRIPT` at the
current tree's script). It reproduces `analyze_golden`'s pipeline to
the Q1 seam (`content_mask` → `connected_components` → `panel_glyphs`
→ `detect_t1` → `lines`, `:2088-2098`), then histograms every line by
component count and forces the sampler for every raster-gated
scale ≥ 1.0 single (temporarily `Q1_MIN_LINE_COMPONENTS = 1`),
recording the exact ink/bg pair, bbox fill against the published
`q1_mask`, aspect, min-side-logical, and the em branch.

Population result (P8): **1889 single-component lines corpus-wide;
1035 judgable; 792 below the raster gates; 62 sub-scale in-raster.**

What the ruled band now judges (the decision-25 record's "a census of
what is now judged"): **288 singles over 89 goldens**, fill
0.552–0.893, aspect 0.6–2.333, min-side 6.0–17.0 logical. The
admitted population is dominated by real text that was previously
invisible to Q1:

- habit-history-1.0-1000: 24 admitted (48 singles), including **19
  calendar day-cell singles (of 22 in the calendar region), all
  compliant (6.78–8.63:1)** and the dense "1" at fill 0.875 — the
  exact shape the original plan predicted would sit closest to the
  band's upper edge (0.893 admitted max is a 15×15 ring-bridged digit
  pair in the same golden; the "1" itself fills 0.875);
- the lone-glyph families: labels-submenu "N" (441,348) fill 0.833 →
  admitted; action-menu "0" (80,87) fill 0.556 → admitted (the old
  plan recorded this glyph at fill 0.508 — BELOW the band — at the old
  tip; the #2208/#2327 mask changes re-measure it at 0.556, inside);
- ring-bridged timestamp fragments and two-digit cells across the
  dark and light surfaces (the 21×9 wide fragment rows at aspect
  2.333 are the farthest measured rows from the aspect upper edge).

Classification instrument: PIL crops of each box (commands in
Appendix A). The revision inspected 5 new crops (both #2347 stems,
the 24.0-logical-boundary circle, the dense "1", and the widest
admitted fragment), adding to the original pass's 25.

## 4. The damage list and its classification

### 4.1 The issue's three samples — verdict unchanged

Re-confirmed at `8577da19a`: the day-cell pairs are the true
text-primary-on-cell-fill pair (5.13:1–8.63:1, all compliant); the
issue's
1.24/1.44/4.17:1 rows were pre-#2208 mask blends. The "22 of 31 digit
lines are single-component" split is at this tree "the calendar
carries 19 admitted digit singles plus 3 unadmitted (P10)" — the
structural statement (some digit lines are ncomp=1) holds; the damage
statement (sub-floor) does not.

### 4.2 The corpus-wide sub-floor list: 24 rows, one text family

Forced-sampler result over the 1035 judgable singles (P9). Every row
was classified by pixel crop (crop commands in Appendix A; the
revision's new crops cover the stems and the boundary circle).

| Family | Count | Representative | Classification |
|---|---|---|---|
| Plus-cross drag handle (light-surface/overlay variants) | 6 | (966,171) 8×8 on focus-overlay-light / today-light → 3.63–3.65:1; (970,267) on task-view-light / labels-form-open-light → 3.47/3.52:1; (1566,236) today-two-column-light → 3.63:1; labels-overlay (602,404) → 4.16:1 | crop: symmetric grey cross; fill 0.438 — excluded by the fill band's lower edge |
| Scrollbar-thumb pill | 3 | notification/today-3.0 (564,24) 9×40 fill 0.911 → 1.14:1; board-3.0 (529,24) 21×40 fill 0.852 → 1.14:1 | crop: rounded solid vertical pill; the 9×40 excluded by fill AND aspect (0.225), the 21×40 by aspect (0.525) |
| Solid colour dot/swatch | 4 | settings (120,752) 8×8 fill 0.938 → 2.34:1 ×3 goldens; labels-submenu (472,309) fill 0.938 → 4.40:1 | crop: solid disc; excluded by the fill band's upper edge |
| Chevron half-icon | 4 | task-view-light (20,82) 5×8 fill 0.4 → 2.22:1; settings-light (28,90) → 2.22:1; icon-probe (268,242) → 2.94:1, (27,290) → 3.77:1 | crop: curved stroke; fill ≤ 0.451 — fill lower edge |
| Icon (spinner/clock) | 5 | icon-probe (24,336) 12×12 spinner fill 0.451 → 3.88:1; today-light (920,813)/(920,849) and today-two-column-light (1520,813)/(1520,849) 12×12 clocks fill 0.444–0.451 → 4.18:1 | crop: Lucide-style icon outline; fill lower edge |
| **Real text stem (the dim "task-1" chip digit)** | **2** | export-dialog-1.0-1000 (54,353) 4×11 fill 0.795, ink (117,119,125) on chip fill (47,49,55) → **2.90:1**; habit-history-1.0-1000 (54,343) same | crop: the digit "1" of a low-contrast "ask-1" chip label (the label's "ask-" part is a 5-component line measuring 14.74:1 — compliant); **real text, sub-floor, and unadmissible by the ruled band: aspect 0.364 < 0.6** — filed as **#2347**, pinned as recorded debt by the plan's stem test (§7) |

Sampling-artefact check — now CLOSED: the original plan's "none of
the 53 is a sampling artefact" was wrong for 31 of the 53 rows. #2327
proved the unguarded container-fill peel reported the crosses'
INTERNAL AA levels (1.43–1.93:1) instead of their true glyph-vs
-surface pairs (4.52–4.91:1); with the guard landed those 31 rows
measure above every floor and leave the population. The remaining 22
NonText rows are genuine (each pair is the component's own ink against
its true local background, the swatch guard and guarded peel having
run inside the forced sample). The 2 stems are genuine text. The
reason Q1 must not report the 22 NonText rows remains classification
(Q1 is the text floor; their home is #2322's NonText invariant); the
reason it does not report the 2 text stems is the ruled band's aspect
bound — a recorded, pinned coverage gap (#2347), not a misclassification.

## 5. The options, measured — DECIDED (history)

**Decision 25 settled this section: option 2, calibrated admission
(the operator, 2026-12-23 15:55 CET; recorded on #2310 in comment
`7997175979`).** The measured comparison below is kept as the
decision's evidence base; nothing in it drives the chunk anymore. The
original plan recommended option 1 — that recommendation is
superseded by the ruling and no remaining instruction in this plan
implements or assumes it.

1. **Calibrated admission — RULED.** The measured predicate (old
   P12's refined variant, now the ruled band): fill [0.55, 0.90],
   aspect w/h [0.6, 3.0], min-side < 24 logical. Admits 288 of 1035,
   findings delta 0, twelve note changes (P12/P14). Cost: 4 new
   constants + a `_q1_line_in_scope` signature change + 13 pins
   (§7–§9). Recorded trade-off the operator accepted: the thin margins
   (a dense "1" fills 0.875 where a pill fills 0.852; chip-scale
   circles sit exactly on the 24.0 min-side edge — P11) mean a later
   token change could turn chip-scale circles into false alarms.
2. **Documented acceptance** — the original plan's recommendation;
   not chosen. (Measured: zero findings either way; a comment + one
   debt pin.)
3. **Raw floor flip (no guard)** — measured and rejected then and now:
   the 24 sub-floor rows (22 false NonText + 2 true text the band
   deliberately still excludes) would flood in as fix-now rows (P13).

## 6. The ruling (decision 25) — recorded

From #2310 comment `7997175979` (the operator, in chat, 2026-12-23
15:55 CET), verbatim in its operative parts:

> **Ruling — decision 25 (the operator, in chat, 2026-12-23, 15:55
> CET): option 2, calibrated admission.**
>
> From now on the text-contrast check (Q1) judges a single-symbol line
> when it has a text-like shape — a fill ratio between 0.55 and 0.90,
> an aspect ratio between 0.6 and 3.0, and a smallest side under 24
> logical px — instead of skipping every line made of one symbol.
> Measured on today's corpus: 288 more lines judged, no new finding,
> twelve skip-note counts change. […] **What follows for this chunk**:
> its plan is revised for option 2 before anything is implemented —
> the admission guard with its three bounds, a test at each bound (a
> text-shaped single symbol is judged; a dot, a chevron and a drag
> handle are still skipped), the skip note's new counts, and a census
> of what is now judged. `needs-design` is removed with this ruling;
> the issue returns to the Stage 1 queue, ordered by its labels.
> Implementation waits until the operator's resource pause is lifted.

This revision IS that plan revision. All four named deliverables are
in place: the guard (§7/§8), a test at each bound plus the three named
skips (§7 D5, §9), the skip note's new counts (P14, §11), and the
census of what is now judged (§3).

## 7. Decisions (each with its reason)

- D1 — **The revision measures at the current tree, `8577da19a`.** The
  original premises were measured at the stack tip `38966b2a3`;
  #2327's peel guard moved the census numbers (53 → 24 sub-floor
  rows) and the golden state moved the corpus totals. Stage 2
  re-verifies at ITS starting tree (§15) — its first duty, with a
  STOP clause.
- D2 — **The forced sample lowers `Q1_MIN_LINE_COMPONENTS` to 1 around
  the real `_eval_q1_line` call** (monkeypatched module global,
  restored in a `finally`), rather than re-implementing the sampler.
  The recorder wraps `contrast_ratio` (called exactly once per eval,
  `:1577`) to capture the exact pair even when the floor returns None.
  Unchanged from the original plan; re-validated at this tree.
- D3 — **The three bounds land with these comparison spellings** (the
  ruling says "between"/"under"; the spellings are fixed by the
  measured boundary rows, and each choice is pinned):
  - **fill [0.55, 0.90], inclusive both ends.** No measured corpus row
    sits at either edge (nearest inside 0.552083 / 0.893333; nearest
    outside 0.548077 below, 0.911/0.938 above), so inclusive vs
    exclusive changes no measured row; the closed band is the reading
    the ruling's own 288 figure was computed with (verified: the
    exact-float count with closed bands is exactly 288), and the
    excluded NonText sits strictly outside with real margins (0.099
    below, 0.011–0.038 above). Pins 2 and 3 of §9 construct exact
    -edge fixtures (fill exactly 0.55 and 0.90) so the spelling can
    never drift silently.
  - **aspect [0.6, 3.0], inclusive both ends — load-bearing at the
    lower edge.** Three measured 6×10 rows sit at aspect exactly 0.6
    (fill 0.65, compliant 12.04:1, admitted by the closed band); a
    strict `>` would exclude them, and the ruling's 288 includes them
    (verified). Pin 4 constructs an aspect-exactly-0.6 fixture; pin 5
    the 3.0 upper edge (nothing measured near it — the widest admitted
    is 2.333 — but the bound exists in code and gets an exact-edge
    pin and a just-outside anti-pin).
  - **min-side strictly `< 24.0` logical, reusing
    `CHIP_MIN_SIDE_LOGICAL` (`:206`) — load-bearing and exclusive.**
    Two measured circle rows sit at exactly 24.0 logical min-side,
    in-band on fill and aspect (P11); the strict `<` is what keeps
    them out, and it is the exact complement of #2281's chip-scale law
    (`is_chip_solid` claims min-side ≥ 24), so the two predicates tile
    the space with no gap. "Under 24 logical px" in the ruling reads
    as strictly under, and the measured boundary rows only make sense
    excluded. Pin 11 constructs the 24.0-logical boundary fixture.
- D4 — **Classification is by pixel crop, not by heuristic alone**
  (unchanged law; the revision's crops: both #2347 stems, the
  24.0-boundary circle, the dense "1", the widest admitted fragment).
  Reason: the §4.2 verdicts rest on the classification.
- D5 — **A test at each bound, plus the three named skips — thirteen
  pins total.** The decision-25 record names the test set: a
  text-shaped single judged; a dot, a chevron and a drag handle still
  skipped; and per the dispatch revision, each bound pinned on both
  sides where the semantics differ. §9's table is the complete list
  with each pin's bound attribution, fixture shape and kill target
  (the bite map). The 2 real-text stems get a
  `..._currently_pins_...` debt pin (AGENTS.md §5 debt naming): the
  ruled band excludes them by shape, and the pin makes that visible
  in the pin list for any future recalibration (#2347).
- D6 — **No admission-affecting STOP exists anymore.** The original
  D5 ("no predicate lands without a stable separation") is superseded:
  the operator chose admission knowing the margins, in writing. Stage
  2's STOP clause (§15) is about MOVED NUMBERS only (self-test count,
  corpus totals, census counts, the day-cell compliance verdict) —
  never about the margin thinness, which is recorded, ruled, and
  pinned.
- D7 — **Sequencing: rebase onto `origin/main`.** The five-chunk
  stack landed (P15); the old conditional (stack tip vs main) is gone.
  The premises live at `8577da19a`; stage 2 re-derives anything that
  moved per §11's drift note.

## 8. Allowed diff (the exact file set — nothing else)

```
scripts/layout_review.py
```

- The four calibrated constants in the Q1 constants block beside
  `Q1_MIN_LINE_COMPONENTS` (`:273`), evidence-commented with the
  stage-2 census (calibrated-constants law: no per-finding magic
  numbers; bounds in logical px × scale where geometry demands it):
  `Q1_SINGLE_FILL_MIN = 0.55`, `Q1_SINGLE_FILL_MAX = 0.90`,
  `Q1_SINGLE_ASPECT_MIN = 0.6`, `Q1_SINGLE_ASPECT_MAX = 3.0`. The
  min-side bound REUSES `CHIP_MIN_SIDE_LOGICAL` (`:206`) — never a
  duplicate constant.
- The admission predicate `_q1_single_admitted(line, mask, scale)` and
  the `_q1_line_in_scope` signature change (gains `mask` and `scale`;
  BOTH call sites updated: `:1537` in `_eval_q1_line`, `:1625` in
  `detect_q1`'s skip-note count), with the `_eval_q1_line` early-return
  comment (`:1538`) updated — singles now return there only when the
  band declines them.
- The calibration comment at `:266-272` rewritten: it currently ends
  "real grouped text lines carry ≥ 2 glyph components", which is no
  longer the law; it must state the calibrated admission with the
  census evidence.
- The thirteen pins + fixtures appended in `self_test` (before the
  summary print), house constructed-fixture style (§9).

No other file changes: no goldens, no sidecars, no manifest, no CI
files, no docs beyond this plan. Reference predicate (the prototype
whose corpus numbers §3/§11 quote; stage 2 may adjust names and the
evidence comment, not semantics):

```python
def _q1_single_admitted(line, mask: np.ndarray, scale: float) -> bool:
    """The calibrated admission band for a single-component line
    (#2310, decision 25 option 2): a lone symbol is judged when it has
    a text-like shape — bbox fill share within [Q1_SINGLE_FILL_MIN,
    Q1_SINGLE_FILL_MAX] (inclusive both ends; measured neighbours:
    crosses/chevrons/icons fill <= 0.451 below, scrollbar pill 0.911
    and solid dots 0.938 above, dense "1" glyph 0.875 inside), aspect
    w/h within [Q1_SINGLE_ASPECT_MIN, Q1_SINGLE_ASPECT_MAX] (inclusive
    both ends; scrollbar pill 0.225/0.525 and the "task-1" stem 0.364
    below, three measured rows exactly 0.6), and smallest side
    strictly under CHIP_MIN_SIDE_LOGICAL logical px (exclusive; the
    #2281 chip-scale law — circles measured at exactly 24.0 logical
    stay exempt)."""
    x0, y0, x1, y1 = line[:4]
    w = x1 - x0 + 1
    h = y1 - y0 + 1
    fill = float(mask[y0 : y1 + 1, x0 : x1 + 1].sum()) / float(w * h)
    aspect = w / h
    min_side_logical = min(w, h) / scale
    return (
        Q1_SINGLE_FILL_MIN <= fill <= Q1_SINGLE_FILL_MAX
        and Q1_SINGLE_ASPECT_MIN <= aspect <= Q1_SINGLE_ASPECT_MAX
        and min_side_logical < CHIP_MIN_SIDE_LOGICAL
    )


def _q1_line_in_scope(line, mask: np.ndarray, scale: float) -> bool:
    """... (existing docstring, extended: a single-component line is in
    scope only when its shape admits it, #2310 decision 25) ..."""
    x0, y0, x1, y1, ncomp = line[:5]
    if not (
        y1 - y0 + 1 >= Q1_MIN_LINE_HEIGHT_PX
        and x1 - x0 + 1 >= Q1_MIN_LINE_WIDTH_PX
    ):
        return False
    if ncomp >= Q1_MIN_LINE_COMPONENTS:
        return True
    return _q1_single_admitted(line, mask, scale)
```

Reference replacement for the `:266-272` calibration comment's final
sentence and the constants (stage 2 fills the census figures from ITS
re-verification, not from this draft):

```python
# Q1 single-component admission (#2310, operator decision 25, option 2,
# 2026-12-23): a single-component line is JUDGED when it has a
# text-like shape — bbox fill share, aspect and min-side inside the
# calibrated band below — instead of being skipped for its component
# count. Calibration (2026-12-24, 117-golden corpus at 8577da19a): the
# band admits 288 of the 1035 judgable singles with zero findings
# delta; every excluded sub-floor shape is measured outside it (§ the
# constants' own comments), and the "task-1" stem (2.90:1, aspect
# 0.364) is the one real-text family the band still excludes — pinned
# as debt, filed as #2347.
Q1_SINGLE_FILL_MIN = 0.55    # inclusive; nearest NonText below: crosses/chevrons/icons <= 0.451
Q1_SINGLE_FILL_MAX = 0.90    # inclusive; nearest NonText above: scrollbar pill 0.911, dots 0.938
Q1_SINGLE_ASPECT_MIN = 0.6   # inclusive; three measured rows sit exactly at 0.6; pills 0.225/0.525 and the stem 0.364 below
Q1_SINGLE_ASPECT_MAX = 3.0   # inclusive; widest admitted measured 2.333
# min-side: strictly < CHIP_MIN_SIDE_LOGICAL (24.0) — the #2281
# chip-scale law's complement; measured circles sit exactly at 24.0.
```

## 9. Proof protocol (TDD) — the thirteen pins

New pins live in `self_test`, appended before the summary print,
house constructed-fixture style. Self-test goes **115 → 128 PASS /
0 FAIL** (P2 + 13). Fixtures may share shape-builder helpers but each
pin is one behaviour assertion. Construction law for exact-edge
fixtures: the line box IS the component's bbox, so a solid rect always
fills 1.0 — exact fill values need interior notches (e.g. a 10×10 bbox
with a 2×5 interior notch = 90/100 = 0.90 exactly; minus a 5-wide +
partial notch totalling 45 px = 0.55; aspect is bbox w/h — 6×10 gives
exactly 0.6, 30×10 exactly 3.0; min-side at scale 1.0 is integer px, so
the 24.0 boundary is a 24-px fixture). Stage 2 print-verifies each
fixture's measured fill/aspect/min-side/ncomp AND its sampled pair
once while building it; the landed assertions stay structural.

RED-first order: pins 1–6 and 13 assert behaviour that does not exist
today — they land FIRST and FAIL (singles are skipped today; the
note's n= is 0), quote the failing run; then the predicate lands and
all 13 pass, quote the GREEN run. Pins 7–12 are anti-pins: GREEN in
both states (they must never flip).

| # | Pin (name stem; final naming stage 2's) | Bound / side | Fixture intent | Assertion | Killed by (bite) |
|---|---|---|---|---|---|
| 1 | `q1_bridged_digit_cell` | band interior (real text) | two 3×14 digit stems + a bridge run on a cell-fill canvas → ONE component, bbox 9×14, fill ≈ 0.69, sub-floor pair (1.24:1 class) | exactly one Q1 finding, grade fix-now | reverting the predicate; min-side bar raised past 9 |
| 2 | `q1_single_fill_lower_edge` | fill 0.55 inclusive | 10×10 bbox, 55 content px, sub-floor ink | exactly one fix-now finding | `0.55 <=` → `0.55 <` |
| 3 | `q1_single_fill_upper_edge` | fill 0.90 inclusive | 10×10 bbox with a 2×5 interior notch (90/100), sub-floor ink | exactly one fix-now finding | `<= 0.90` → `< 0.90` |
| 4 | `q1_single_aspect_lower_edge` | aspect 0.6 inclusive | 6×10 bbox, 48 content px ring (fill 0.80), sub-floor ink | exactly one fix-now finding | `0.6 <=` → `0.6 <` (kills the exclusive misreading; the 3 measured 0.6-exact rows are why) |
| 5 | `q1_single_aspect_upper_edge` | aspect 3.0 inclusive | 30×10 bbox, in-band fill (≈ 0.89), sub-floor ink | exactly one fix-now finding | `<= 3.0` → `< 3.0` |
| 6 | `q1_single_wide_bar_skipped` | aspect upper OUT | 40×8 bbox, in-band fill (≈ 0.55), sub-floor ink (aspect 5.0) | no finding | `<= 3.0` → anything admitting 5.0 |
| 7 | `q1_solid_dot_skipped` | fill upper OUT (the ruling's dot) | 16×16 bbox minus a 4×4 corner notch (0.938 — the measured dot class), sub-floor ink | no finding | `<= 0.90` widened past 0.938 |
| 8 | `q1_drag_handle_cross_skipped` | fill lower OUT (the ruling's drag handle) | 8×8 plus cross (3-px arms, fill 0.4375 — the measured class), sub-floor ink | no finding | `0.55 <=` narrowed past 0.4375 |
| 9 | `q1_chevron_half_skipped` | fill lower OUT (the ruling's chevron) | 5×8 stroke (fill ≈ 0.35–0.45), sub-floor ink | no finding | same widening as pin 8 (a second shape family, as the ruling names it) |
| 10 | `q1_scrollbar_pill_skipped` | aspect lower OUT | 21×40 bbox ring, in-band fill (≈ 0.61), sub-floor ink (aspect 0.525) | no finding | `0.6 <=` narrowed past 0.525 |
| 11 | `q1_chip_circle_min_side_edge` | min-side 24.0 strict `<` | 24×24 bbox ring t=4 (fill 0.556, aspect 1.0, min-side exactly 24.0 — the measured widget-catalogue class) | no finding | `< 24.0` → `<= 24.0` (and any widening admitting 24.0) |
| 12 | `q1_task1_stem_currently_pins_skip` | aspect lower OUT — recorded TEXT debt (#2347) | 4×11 bbox ring (fill ≈ 0.59, aspect 0.364 — the measured stem class), sub-floor ink | no finding, NAMED as `..._currently_pins_...` | `0.6 <=` narrowed past 0.364 (which would also be a plan/behaviour change, not a fix) |
| 13 | `q1_subscale_note_counts_admitted_single` | the skip note's new counts | the 6×10 in-band single of pin 4 at scale 0.5 (min-side 12 logical < 24 — admitted; sub-scale emits no findings) | the #2288 note records `n=1` | reverting the predicate (n back to 0); the existing n=1 pin (`:4008-4012`, ncomp=2 fixture) and n=0 pin (`:4021-4029`, 6-px-tall block) must stay GREEN — verified at this tree (P7) |

Existing pins must all stay GREEN (measured with the prototype at this
tree: the full self-test with the predicate landed is 115/0 — P12/P7):
the singleton icon/stem pin (`:3183-3191`; its icon is a solid square,
fill 1.0, above the band — the original plan's draft claim "fill below
the band" was wrong, the conclusion unchanged), the #2288 n=1/n=0
pins, the #2327 peel pins.

After GREEN: `python3 -m py_compile scripts/layout_review.py` clean;
`python3 -B scripts/layout_review.py --self-test` exit 0, 128 passes;
the §11 corpus battery both modes; two consecutive `--out` runs
byte-identical (`cmp`). Commit body records: the RED run quote, the
GREEN run quote, the corpus identity totals with the tree measured at,
the re-verified census counts, and the bite map (which single revert
re-reddens which pin).

## 10. Gates (a Python-only chunk)

**No Rust byte changes.** The chunk's diff is `scripts/layout_review.py`
and this plan — no `.rs` file is touched, so the ONLY cargo command in
the whole chunk is the memory gate's preflight format check (below);
everything else cargo-side (clippy, nextest, doc tests, cargo deny,
coverage, mutants) is not this chunk's gate and CI runs it
authoritatively on the PR.

- Pre-commit hook (automatic on the commit; a `.py`-only diff takes
  the docs-only clippy mode — no staged Rust paths, and this lane's
  target dir has never built, so the hook's clippy step skips per
  #2211). Never `--no-verify`.
- `scripts/memory-gate.sh --preflight cargo fmt --all -- --check`
  (compiles nothing → preflight mode per AGENT-RULES.md).
- `python3 -m py_compile scripts/layout_review.py` — clean exit.
- `python3 -B scripts/layout_review.py --self-test` — exit 0, **128
  passes** (P2's 115 + §9's 13).
- The corpus oracle + identity battery (§11), both modes.
- **SonarCloud duplication gate**: NOT APPLICABLE — the gate analyses
  `.rs` only and this chunk stages no `.rs` bytes. Per AGENT-RULES the
  stand-in run is still NAMED: `python3 -I -B
  /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10; echo
  "exit=$?"` would pass vacuously (no new `.rs` lines); stage 3 names
  it in the PR body's gate list as not-applicable with this reason.
- Mutation work: none in stage 2/3 (operator ruling 2026-12-16) —
  see §20 for the dedicated-chunk hand-off note.

## 11. Corpus proof (measured at 8577da19a; stage 2 re-proves at its tip)

Command shape (both modes; `--out` under `/var/tmp`, never in the
tree):

```sh
python3 -B scripts/layout_review.py crates/taskboard-ui-slint/tests/goldens --geometry --out /var/tmp/findings-after.toml
python3 -B scripts/layout_review.py crates/taskboard-ui-slint/tests/goldens --out /var/tmp/findings-after-nogeo.toml
```

Planner-measured expectation (the prototype run; P12/P14):

- **Findings delta exactly 0 rows in BOTH modes.** The full findings
  output is byte-identical to the P2 baselines except the skip-note
  n= counts (verified by normalising `n=<d>` in the note strings and
  comparing: identical in both modes). Q1 stays at exactly 1 finding
  (the habit-history streak cell, P3).
- **The ONLY output change is the 12 sub-scale skip-note texts of
  P14** (board-0.5-600/1000/1500 + kiosk-board-0.5-1000 n=0→1;
  task-view-0.5-500/-600-700/-700/-900/-600-900/-1500-900 n=3→7;
  board-light-0.5-600 n=1→2; settings-0.5-1000 n=10→12; note-count
  sum 39 → 70) — identical set in both modes. A findings-row delta
  beyond zero, or any note change outside the 12, is a STOP-and
  -report condition.
- Two consecutive runs per mode `cmp`-identical (measured).
- Baseline drift note: totals are only comparable against the same
  golden + script state. Stage 2 quotes its totals with the tree they
  were measured at; if its tree differs from `8577da19a` (upstream
  landed meanwhile), it re-derives the before-baseline by running the
  PRE-change script (a scratch copy of its starting tree's
  `scripts/layout_review.py` under `/var/tmp`) against the SAME tree,
  never by quoting a stale number — and re-runs the census (§15).

## 12. Golden ledger

**Expectation: no golden, sidecar, or manifest byte moves.** The
analyzer only READS the goldens; the allowed diff (§8) contains no
golden paths; the census and battery write only under `/var/tmp`.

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
surface delta are exempt" — the same exemption the five predecessor
analyzer plans recorded for the same file). The admission predicate
changes the analyzer's judgment set (288 more lines judged), not any
shipped surface; the measured findings output is byte-identical.
`scripts/ux-coverage.sh --gate` is therefore not run; the reason is
recorded here per the dispatch law. No HTML mockup sheet (AGENTS.md
§7) — no visual/UX option is proposed to the operator.

## 14. Merge class

**ON GREEN.** Same class as the five predecessor analyzer PRs:
offline analyzer, no user-visible surface, no golden bytes, no CI
wiring change (new self-test pins ride the existing `--self-test` CI
step; no workflow file is edited). Stage 3 ends at PR-open; the
dispatcher owns the CI watch, the `mergeStateStatus CLEAN`
verification, teardown, and the at-merge issue closures. The PR body
carries a single `Closes #2310` (unconditional now: decision 25 chose
option 2, and the decision-25 comment records that under option 2 the
issue closes with the chunk); the NonText backlog issue #2322 and the
stem debt issue #2347 stay open — referenced as related, untouched.

## 15. Sequencing and the re-verification premises (stage 2's first duty)

The five-chunk analyzer stack has landed on `main` (P15: #2308,
#2313, #2317, #2318, #2321 merged; #2327/#2344 merged on top), so
there is no stack-tip alternative anymore. Stage 2's FIRST action,
before any work:

1. `git fetch origin --prune`.
2. `git rebase origin/main` (the branch carries only this lane's docs
   commit(s); replay is clean; expected a no-op or near-noop). After
   any rebase, re-run the pre-commit-equivalent pair at the rewritten
   tip (docs/agent_dispatch.org §2 #1796):
   `scripts/memory-gate.sh --preflight cargo fmt --all -- --check`
   and `python3 -B scripts/layout_review.py --self-test`.
3. **Re-verify the premises at that tree, with a STOP clause.** Re-run:
   the self-test (expect **115 PASS / 0 FAIL** before the change), the
   corpus battery both modes (expect the §11 numbers — re-derive the
   before-baseline per the drift note if the tree moved), and the
   census instrument (Appendix A; expect P8/P9/P12: 4454 lines / 1889
   singles / 1035 judgable / 24 sub-floor / 288 admitted / 0 findings
   delta / the 12-note set / the day-cell compliance (22 calendar
   singles, 19 admitted at 6.78:1–8.63:1, 3 unadmitted and compliant —
   P10). If ANY premise moved —
   self-test count, corpus totals beyond the documented golden drift,
   census counts, or the day-cell compliance verdict — STOP and
   report; do not re-derive the plan's decision from a moved corpus
   silently. (A moved number after a re-measurement is stage-1
   business: report it; the dispatcher decides whether the plan needs
   another revision.)

## 16. Backlog duty executed from this pass (and the revision's)

From the ORIGINAL planning pass:

- Filed **#2322** — the NonText affordance population (53 rows at the
  then-tip), labels `bug`, `accessibility`, `p2`, `ui`, `backlog`,
  `effort:medium`, `scope:existing`.

From THIS revision pass (2026-12-24, measured at `8577da19a`):

- Filed **#2347** — `backlog: dim "task-1" chip digit measures 2.90:1
  (export-dialog / habit-history goldens) — real text the calibrated
  Q1 admission still skips (aspect 0.36)`; labels `backlog`, `ui`,
  `accessibility`, `p3`, `effort:low`, `scope:existing`; body = the
  measured pairs + the aspect-exclusion + a permalink to this plan
  (branch copy; the dispatcher repoints it at main after the merge).
  The §9 stem debt pin is this issue's pin-side twin.
- Commented on **#2322** with the re-measured population: 24 rows (6
  crosses 3.47–4.16:1, 3 pills 1.14:1, 4 dots 2.34–4.40:1, 4 chevrons
  2.22–3.77:1, 5 spinner/clock icons 3.88–4.18:1, + 2 text stems →
  #2347), the 31 cross rows explained by #2327's peel fix, and the
  ruled band's zero-admission over the 24 rows. Comment link recorded
  in the stage-1 report. Its 53-row inventory is historical; the
  issue stays open (the NonText invariant work is unchanged).

## 17. Stage-2 prompt (paste-ready)

```text
You are the stage-2 IMPLEMENTATION agent for chunk #2310 ("layout_review.py Q1 single-component line gate — the calibrated admission, decision 25 option 2", branch fix/layout-review-q1-single-component-lines-2026-12-23) in the taskboard repo.

BINDING RULES (read first, in this order):
1. /var/tmp/tbdisp-verify/AGENT-RULES.md — the dispatcher's rules (law).
2. .artifacts/templates/stage-digests/implementer.md — your stage digest.
3. docs/agent_dispatch.org and AGENTS.md.
4. The stage-1 plan, REVISED for the ruling: .artifacts/plans/2026-12-23-layout-review-q1-single-component-lines-plan.md (committed on your branch) — its §2 premises, §7 decisions, §8 allowed diff, §9 proof protocol (the thirteen-pin table with the bite map), §11 corpus proof and §15 sequencing are binding; deviations need a recorded reason.
5. Issue #2310 WITH its comments: gh api repos/D4id4los/taskboard/issues/2310 and .../issues/2310/comments. The ruling is DECISION 25, OPTION 2 (comment 7997175979): the calibrated admission — fill 0.55-0.90, aspect 0.6-3.0, smallest side strictly under 24 logical px. There is no branch question anymore; implementing anything else (e.g. the rejected documented-acceptance variant) is a plan violation. If the ruling comment is missing when you read: STOP and report.

THE CWD TRAP (binding): your shell resets its working directory on EVERY command — every command starts with: cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-layout-review-q1-single-component-lines-2026-12-23 &&  — never read or measure code in /home/viktoria/src/taskboard (a stale checkout, and a DIFFERENT clone from this lane's). Check git rev-parse --abbrev-ref HEAD and git status --short before you touch anything. Your worktree and branch already exist (the stage-1 docs commits are landed on the branch). If the worktree is missing, recreate it anchored to THIS lane family's primary checkout: git -C /home/viktoria/nextcloud/viktoria/programming/taskboard worktree add /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-layout-review-q1-single-component-lines-2026-12-23 fix/layout-review-q1-single-component-lines-2026-12-23 — never git worktree add <path> main. Then run scripts/worktree-doctor.sh from that same primary checkout first (nonzero exit = a resource floor is breached: STOP and report).

SEQUENCING (your first action, before any work — plan §15): git fetch origin --prune; git rebase origin/main (the five-chunk analyzer stack AND #2327 are merged; there is no stack-tip alternative). After the rebase re-run the pre-commit-equivalent pair at the rewritten tip: scripts/memory-gate.sh --preflight cargo fmt --all -- --check and python3 -B scripts/layout_review.py --self-test.

PREMISE RE-VERIFICATION (plan §15, with the STOP clause): re-run at your tree — (1) the self-test (expect 115 PASS / 0 FAIL before your change), (2) the corpus battery BOTH modes (expect --geometry 3430 findings: A1 1203, A2 708, C1 22, G1 31, G2 850, G3 14, I1 59, M1 17, Q1 1, T1 525, and flag-less 2535: A1 1203, A2 708, C1 22, I1 59, M1 17, Q1 1, T1 525, 19 Q1 skip notes whose n= counts sum to 39 — all measured at origin/main 8577da19a; if your tree moved, re-derive the before-baseline by running the PRE-change script against YOUR tree from a scratch copy under /var/tmp — never quote a stale number), (3) the census instrument (plan Appendix A; expect 4454 grouped lines / 1889 singles / 1035 judgable / 792 below raster / 24 forced sub-floor rows / 0 sub-floor among the 288 admitted / the habit-history day-cell compliance: 22 calendar singles, 19 admitted at 6.78:1-8.63:1, 3 unadmitted and compliant). Any moved premise: STOP and report — do not silently re-derive. (Margin thinness is NOT a STOP: the operator accepted the measured margins in decision 25 — plan §7 D6.)

IMPLEMENTATION (exactly the ruled option 2; plan §8/§9):
- The four calibrated constants Q1_SINGLE_FILL_MIN = 0.55, Q1_SINGLE_FILL_MAX = 0.90, Q1_SINGLE_ASPECT_MIN = 0.6, Q1_SINGLE_ASPECT_MAX = 3.0 in the Q1 constants block, evidence-commented (plan §8 reference block; fill the census figures from YOUR re-verification). The min-side bound REUSES CHIP_MIN_SIDE_LOGICAL (:206) strictly: min_side_logical < CHIP_MIN_SIDE_LOGICAL — never a duplicate constant, never <=.
- The predicate _q1_single_admitted(line, mask, scale) + the _q1_line_in_scope signature change (gains mask and scale; BOTH call sites updated: :1537 in _eval_q1_line and :1625 in detect_q1's skip-note count); update the :1538 early-return comment; rewrite the :266-272 calibration comment per plan §8.
- THE THIRTEEN PINS of plan §9, RED-first: pins 1-6 and 13 land FIRST and FAIL (singles are skipped today; the note's n= is 0) — quote the failing run; then the predicate lands and all 13 pass — quote the GREEN run. Pins 7-12 are anti-pins, GREEN in both states. The pin table in plan §9 gives each pin's bound, fixture intent (with the exact-edge construction law: interior notches for exact fills; 6x10 = aspect exactly 0.6; 30x10 = exactly 3.0; 24 px = the min-side boundary at scale 1.0), assertion and kill target. Print-verify each fixture's measured fill/aspect/min-side/ncomp and its sampled pair once while building it; the landed assertions stay structural. Self-test must go 115 -> 128 PASS, 0 FAIL.
- The existing pins must stay GREEN: the singleton icon/stem pin (:3183-3191 — its icon fixture is a SOLID square, fill 1.0, above the band; the 2x11 stem fails the width gate), the #2288 n=1 pin (:4008-4012, ncomp=2 fixture) and n=0 pin (:4021-4029, 6-px-tall block), the #2327 peel pins (:3159-3181). Do not weaken any of them.
- Grading: the admitted-sub-floor pins assert grade fix-now via the existing findings_of/analyze_golden path (grade_for :2002). No new grading logic.

GATES (Python-only chunk — no Rust byte changes; the only cargo command of the chunk is the preflight format check):
- The pre-commit hook runs on your commit (a .py-only diff takes the docs-only clippy mode; this lane's target dir has never built so the clippy step skips per #2211). Never --no-verify.
- scripts/memory-gate.sh --preflight cargo fmt --all -- --check (preflight mode; compiles nothing).
- python3 -m py_compile scripts/layout_review.py — clean.
- python3 -B scripts/layout_review.py --self-test — exit 0, 128 passes.
- The §11 corpus battery BOTH modes with the identity proof: findings rows delta exactly 0 in both modes (Q1 stays 1), the ONLY change the 12 sub-scale skip-note texts of plan §2 P14 (sum 39 -> 70), everything else byte-identical (verify by normalising n=<d> inside the note strings and comparing), two consecutive runs per mode cmp-identical. All --out files under /var/tmp, never in the tree.
- Golden ledger (plan §12): git status --short shows only scripts/layout_review.py (+ docs); git diff origin/main...HEAD -- crates/taskboard-ui-slint/tests/ must be empty.
- NOT your gates: the coverage trio (never locally — CI's Code Coverage job is the oracle), cargo clippy, cargo deny, nextest, cargo mutants (never in stage 2 — operator ruling 2026-12-16), the SonarCloud dupscan (.rs-only; not applicable — your staged diff has no .rs bytes; plan §10 names the stand-in run and records why no run is required).

LONG-COMMAND DISCIPLINE (binding, verbatim): a subagent is killed after ~600s without observable activity — any command expected over ~5 minutes runs backgrounded with short interleaved polls and useful work between polls; commit all landed work BEFORE any wait. When the gate lock is contended and no other useful work remains, never block: commit all landed work, report "gate deferred: lock held by <holder>", and end the stage. Every cargo invocation routes through scripts/memory-gate.sh (preflight mode for the fmt check). Before committing: grep MemAvailable /proc/meminfo must be >= 16000000 kB.

RULES THAT BIND THE CODE: no text assertions (the pins assert structure: exactly one fix-now finding / no finding / the note's counted n); no per-finding tuning (the four constants are corpus-calibrated, evidence-commented, logical px x scale); one behaviour, one test, lowest layer (pins live in self_test; do not add golden-level duplicates); the stem debt pin is NAMED ..._currently_pins_... per AGENTS.md §5; scratch (census script, crops, --out files, the prototype) never lands — /var/tmp only; no SPDX header on layout_review.py (match the file as it is); background hygiene: stop only background commands YOU started, by the task id or PID your own tool call returned — never kill by a command pattern (the dispatcher's tbdisp-* landing chains run on this box).

COMMIT: exactly one commit: fix(layout-review): admit text-shaped single-component lines at the Q1 gate (#2310). Body = the RED/GREEN self-test quotes, the corpus identity totals with the tree they were measured at, the census re-verification counts, and the bite map (which single revert re-reddens which pin). Amend later review fixes into it (no duplicate-subject fixups).

No push, no PR — shipping is stage 3's last task. Never push to or merge main.

BACKLOG (standing authorization): the moment you find out-of-scope work, search first (gh issue list --repo D4id4los/taskboard --search "<keywords>" --state all --limit 20) and comment on the existing issue or file a new backlog: issue with the FULL label set (queue backlog; category; priority; effort; scope — existing labels only). Known and already filed, do not re-file: #2322 (the NonText population), #2326 (the NonText invariant), #2347 (the task-1 stem), #2310 itself. Report the numbers.

Report: per-gate results, the RED and GREEN self-test quotes, the premise re-verification counts, the corpus identity proof per mode, the 12-note diff, any deviation from the plan and why.
```

## 18. Stage-3 prompt (paste-ready)

```text
You are the stage-3 REVIEW agent for chunk #2310 ("layout_review.py Q1 single-component line gate — the calibrated admission, decision 25 option 2", branch fix/layout-review-q1-single-component-lines-2026-12-23).

BINDING RULES (read first, in this order):
1. /var/tmp/tbdisp-verify/AGENT-RULES.md — the dispatcher's rules (law).
2. .artifacts/templates/stage-digests/reviewer.md — your stage digest.
3. docs/agent_dispatch.org and AGENTS.md.
4. The stage-1 plan, REVISED for the ruling: .artifacts/plans/2026-12-23-layout-review-q1-single-component-lines-plan.md — §2 premises, §8 allowed diff, §9 proof protocol (the thirteen-pin table), §11 corpus proof, §12 golden ledger and §15 sequencing are your review checklist; the code-quality mandate below applies to you.
5. Issue #2310 WITH its comments — the ruling is DECISION 25, OPTION 2 (comment 7997175979): the calibrated admission. A diff implementing anything else (documented acceptance, a raw floor flip, different bounds) is a BLOCKER finding.

THE CWD TRAP (binding): every command starts with: cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-layout-review-q1-single-component-lines-2026-12-23 &&  — never read or measure code in /home/viktoria/src/taskboard. Check git rev-parse --abbrev-ref HEAD and git status --short before you touch anything.

BEGIN BY REBASING ONTO THE LANDED BASE: git fetch origin --prune; git rebase origin/main (expected a no-op or a one-commit replay); resolve only real conflicts; push --force-with-lease if the rebase rewrote history. A rebase replay skips the pre-commit hook (docs/agent_dispatch.org §2 #1796): re-run scripts/memory-gate.sh --preflight cargo fmt --all -- --check and python3 -B scripts/layout_review.py --self-test at the rewritten tip before reviewing.

REVIEW the full branch diff versus the post-rebase base (git diff origin/main...HEAD) against the plan's acceptance criteria:
1. Diff shape: EXACTLY scripts/layout_review.py plus the plan docs. Inside the script: the four constants, the predicate + the _q1_line_in_scope signature change (BOTH call sites updated), the :266-272 comment rewrite, the thirteen pins + fixtures — nothing else. Any other path is a finding. git diff origin/main...HEAD -- crates/taskboard-ui-slint/tests/ must be empty (golden ledger, plan §12).
2. The existing pins must not have been weakened: the singleton icon/stem pin (:3183-3191), the #2288 sub-scale note pins (:3991-4030) and the #2327 peel pins (:3159-3181) are present and passing. The stem debt pin carries the ..._currently_pins_... debt-naming label. The three ruling-named skips (dot, chevron, drag handle) each have their named anti-pin, and each of the three bounds has a pin on both sides where the semantics differ (plan §9's table).
3. The constants are evidence-commented with the stage-2 census (calibrated-constants law: no per-finding magic numbers); the min-side bound reuses CHIP_MIN_SIDE_LOGICAL strictly (< 24.0, never <=); the fill and aspect bands are INCLUSIVE both ends with exact-edge pins proving the spelling; the RED-first quotes and the bite map are in the commit body.
4. Re-run the §11 corpus battery yourself in BOTH modes with the identity proof (findings rows delta exactly 0, Q1 stays 1, only the 12 P14 note changes with sum 39 -> 70, two-run cmp identity per mode; verify by normalising n=<d> inside the note strings and comparing). Quote totals with the tree measured at. A delta beyond the predicted set is a BLOCKER: diagnose, do not re-baseline expectations.
5. The census of what is now judged: re-run the census instrument (plan Appendix A) and confirm 288 admitted / 0 sub-floor among admitted / the 20 habit-history calendar singles admitted at 6.78:1-8.63:1 (the chunk's bite boundary). Any moved premise was a STOP, not a silent re-derivation.

CODE-QUALITY MANDATE (stage 3, every chunk): (a) code quality: the comment states constraints and census evidence, not narration; no dead code or speculative generality; the fixtures read in the house constructed-case style; (b) SRP: the predicate lives in the sampler's own admission seam — no discovery, grading, or reporting reach-through; (c) one level of abstraction per hunk. Findings are fixed on the branch by amending the single chunk commit (no duplicate-subject fixups; every commit lands on main verbatim).

GATES (Python-only chunk): the pre-commit hook (automatic), scripts/memory-gate.sh --preflight cargo fmt --all -- --check, python3 -m py_compile scripts/layout_review.py, python3 -B scripts/layout_review.py --self-test (exit 0, 128 passes), the §11 corpus battery both modes. NOT yours: the coverage trio, cargo mutants (never — mutations only in dedicated mutation work, operator ruling 2026-12-16), nextest, the dupscan (.rs-only; not applicable per plan §10).

SHIP (your scope ends at PR-open): push the branch (git push --force-with-lease origin fix/layout-review-q1-single-component-lines-2026-12-23), open the PR to main with gh: title matching the landed commit subject; body Closes #2310 (the ONLY close-keyword line) plus related-not-closed: #2322 (the NonText contrast backlog issue), #2347 (the task-1 stem debt — the currently-pins pin is its twin), #2326 (the NonText invariant proposal). Do NOT watch CI — the dispatcher owns gh pr checks --watch, the mergeStateStatus CLEAN verification, teardown, and at-merge closures. main is branch-protected; never merge.

LONG-COMMAND DISCIPLINE (binding, verbatim): a subagent is killed after ~600s without observable activity — any command expected over ~5 minutes runs backgrounded with short interleaved polls and useful work between polls; commit all landed work BEFORE any wait. Gate-lock contention: never block — commit, report "gate deferred: lock held by <holder>", end the stage. Every cargo invocation routes through scripts/memory-gate.sh (preflight for the fmt check). Before committing: grep MemAvailable /proc/meminfo >= 16000000 kB.

BACKGROUND HYGIENE (binding): stop only background commands YOU started, by the task id or PID your own tool call returned; never kill by a command pattern — the dispatcher's tbdisp-* landing chains and other agents' commands run on this box.

BACKLOG (standing authorization): out-of-scope findings become backlog: issues (search first; full label set at filing; existing labels only). Report the numbers.

Teardown is the DISPATCHER's, not yours — do not remove the worktree.

Report: verdict, findings (functional + mandate), what you fixed, PR URL, and the re-run evidence (self-test count, corpus identity numbers per mode, the census re-verification counts).
```

## 19. Needs a ruling

**None — decision 25 is recorded and settles this chunk.** The
original §19 asked which branch the chunk implements; the operator
answered (option 2, calibrated admission; §6 records it), and this
revision implements exactly that answer. The re-measurement raised no
genuinely new question the ruling does not settle:

- The three decision-25 numbers reproduce exactly at the current tree
  (288 admitted / zero new findings / twelve note changes — P12/P14),
  so no recalibration question exists.
- The two real-text stems at 2.90:1 are OUTSIDE the ruled band
  (aspect 0.364 < 0.6). That is the ruling working as written, not a
  new question: the pair is filed as **#2347**, pinned as recorded
  debt by §9's stem test, and any band widening is a future
  recalibration for the operator, not a stage decision.
- The inclusive/exclusive spellings at the bounds are pinned by
  construction (§7 D3); the one measured-at-the-edge ambiguity
  (min-side exactly 24.0) is resolved by the ruling's own words
  ("under 24") plus the #2281 complement law.

**Does a user of the app see anything?** No — the chunk edits an
advisory offline analysis script (an admission predicate and self
-test pins); no binary, golden, sidecar, app, or CI-policy byte moves,
and the app's rendered UI is untouched. (The measured findings output
is byte-identical in both modes — the analyzer's advisories do not
change either.)

## 20. Mutation hand-off note (a note only — no stage-2/3 duty)

For a future dedicated mutation-testing chunk (never stage 2/3;
operator ruling 2026-12-16): the natural targets are the predicate's
three comparisons and four constants in `_q1_single_admitted` — each
bound edge a candidate, and §9's pin table IS the kill map (in-side
pins 1–5 kill weakening mutants, anti-pins 6–12 kill widening
mutants, pin 13 kills scope-count mutants; the corpus identity battery
backs them at corpus level). Scoped spelling per
docs/testing_strategy.org §13 (#1739): pair `--file
scripts/layout_review.py` with an unanchored `--re
'single|Q1_SINGLE|q1_bridged'`, via `scripts/mutants-gate.sh`.

## Appendix A — the census instrument (as run by the REVISION; planner scratch under /var/tmp)

The revision ran the instrument at
`/var/tmp/tbdisp-2310-rev/census2310-rev.py` (quoted below in full),
with the current tree's script copied to
`/var/tmp/tbdisp-2310-rev/layout_review-current.py`. Differences from
the original plan's Appendix-A listing: `SCRIPT` points at the current
tree's script, the recorded dict adds exact `aspect` and
`min_side_logical` fields, and the tail-uniqueness peel call passes
the 2-D mask patch (the #2327 signature). It is scratch: it never
lands in the tree; stage 2 quotes or re-creates it under `/var/tmp`.

```python
"""Census instrument for issue #2310, revision pass (stage 1, 2026-12-24).

Same instrument as the original plan's Appendix A (written at the
five-chunk stack tip 38966b2a3), pointed at the CURRENT tree's script
— origin/main 8577da19a, which adds #2327's container-fill peel guard.
Verbatim from Appendix A except: the SCRIPT path, and the recorded
dict also stores aspect and min-side-logical so the ruled admission
guard (fill 0.55-0.90, aspect 0.6-3.0, smallest side < 24 logical) can
be evaluated offline.

Run:  python3 -I -B census2310-rev.py <goldens-dir> <out.json>
Scratch only — never lands in the tree (issue #2310 stage-1 instrument).
"""

import importlib.util
import json
import sys
from pathlib import Path

import numpy as np

SCRIPT = "/var/tmp/tbdisp-2310-rev/layout_review-current.py"

spec = importlib.util.spec_from_file_location("lrtip", SCRIPT)
mod = importlib.util.module_from_spec(spec)
spec.loader.exec_module(mod)

goldens = Path(sys.argv[1])
out_path = Path(sys.argv[2])

# Recorder around contrast_ratio: _eval_q1_line calls it exactly once
# (layout_review.py:1577 at 8577da19a) with the REPORTED ink/bg (post
# un-blend).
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

    single_boxes = [lines[i] for i in single_lines]

    for idx in single_lines:
        x0, y0, x1, y1, ncomp, members = lines[idx]
        w = x1 - x0 + 1
        h = y1 - y0 + 1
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
                content2, lbg2, dev2 = mod._peel_container_fill(
                    content, lbg, dev,
                    q1_mask[py0 : py1 + 1, px0 : px1 + 1], scale,
                )
                extreme = content2[
                    dev2 >= np.percentile(dev2, mod.Q1_INK_EXTREME_PERCENTILE)
                ]
                tail_uniq = int(len(np.unique(extreme, axis=0)))
        singles.append(
            {
                "box": [int(x0), int(y0), int(w), int(h)],
                "box_logical": [round(w / scale, 1), round(h / scale, 1)],
                "aspect": round(w / h, 3),
                "min_side_logical": round(min(w, h) / scale, 2),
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

The ruled-guard measurement (scratch, two pieces):

1. **The prototype script** — the current tree's script with the §8
   reference patch applied (constants, `_q1_single_admitted`,
   `_q1_line_in_scope(line, mask, scale)`, both call sites), run over
   the corpus in both modes and diffed against the P2 baselines
   (result: §11). An instrumented copy counted admissions inside
   `_q1_single_admitted` (scale ≥ 1.0 callers only): **288**, plus
   the exact near-bound rows of P11.
2. **Crop commands** (classification evidence; regenerate any row):

```python
from pathlib import Path
from PIL import Image
GOLD = Path("crates/taskboard-ui-slint/tests/goldens")
golden, box, pad = "export-dialog-1.0-1000", [54, 353, 4, 11], 24  # example row
x, y, w, h = box
im = Image.open(GOLD / f"{golden}.png").convert("RGB")
crop = im.crop((max(0, x - pad), max(0, y - pad), x + w + pad, y + h + pad))
crop = crop.resize((crop.width * 10, crop.height * 10), Image.NEAREST)
crop.save(f"/var/tmp/tbdisp-2310-rev/crops/{golden}-{x}-{y}.png")
```

Crops inspected by the REVISION pass (adding to the original pass's
25): export-dialog-54-353 and habit-history-54-343 (the "task-1" chip
label — the "1" stem dim at 2.90:1, "ask-" compliant at 14.74:1),
widget-catalogue-75-292 (the 24.0-logical chip-scale circle), habit
-history-262-352 (the dense "1"), search-palette-257-875 (the widest
admitted fragment, aspect 2.333).

## Completion bookkeeping

- At merge, the dispatcher closes #2310 (the PR body's single
  `Closes #2310` line is present; decision 25 records that under
  option 2 the issue closes with the chunk) and repoints the
  branch-copy plan permalinks (this plan on #2347 and the #2322
  comment) at main.
- Stays open, untouched: **#2347** (the dim "task-1" chip digit — the
  stem debt this chunk pins but does not fix), **#2322** (the NonText
  affordance population, now 22 NonText rows + pointers), **#2326**
  (the NonText contrast invariant proposal), #2281 (chip-as-line T1
  rows — disjoint seam), #2206 (unscrimmed card-fill blindness,
  needs-design), #1894 (text-size floor audit — the sub-scale
  legibility sibling).
- The census scratch (`/var/tmp/tbdisp-2310-rev/`) is planner-stage
  scratch; stage 2 recreates or quotes it from Appendix A.
