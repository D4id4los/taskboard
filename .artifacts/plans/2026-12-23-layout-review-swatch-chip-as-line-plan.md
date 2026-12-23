# [Plan] layout_review.py T1 chip-solid exemption — chunk #2281 (issue #2281)

- **Date**: 2026-12-23
- **Kind**: chunk plan — three-stage agent execution (planning →
  implementation → review) for the single chunk of issue #2281: a
  structural chip-solid exemption at the T1 glyph-classification stage of
  the layout analyzer. No code in this commit.
- **Origin**: issue #2281 (with its comments — the #2265 planner's residue
  hand-off is measured and CORRECTED in §1.3); PR #2268's panel pass
  (`fix/layout-review-modal-mask-2026-12-22` at `75b43f405`, open, all
  required checks green, queued to land tonight) whose `panel_glyphs`
  publishes the swatch-chip interiors these findings fall out of; the
  #2209 chunk plan `.artifacts/plans/2026-12-23-layout-review-swatch-ink-sampler-plan.md`
  (branch copy) which deliberately leaves these T1 rows and filed this
  issue; the #2265 chunk plan `.artifacts/plans/2026-12-23-layout-review-em-estimator-plan.md`
  (branch copy at `d68617e0f`) whose 4 residue rows are measured in §1.3;
  #2208 (chip-scale solids inside modals — different surface, untouched);
  docs/ux_planning.org §1 (no-surface-delta exemption).
- **Status**: READY for stage 2 — gated on **PR #2268 landing first, and
  #2209's sampler-guard chunk landing before this one** (the dispatcher's
  recorded order; this chunk lands strictly after #2209's chunk). Both
  gates are re-verified as stage 2's first action (§13). The 8 labels-form
  rows exist only in the post-#2268 analyzer state; the 8 top-level
  chip-solid rows of §1.2 exist on today's `origin/main` already — the
  exemption resolves all 16 in one calibrated predicate.

## Landing note — plan correction (2026-12-23, stage-1 re-planning pass)

Stage 2 stopped on this plan's §5 anti-pin: its RED/GREEN runs were
measured on the pre-#2265 tree (`75b43f405`), where every line took the
cap branch; on the rebased stack tip `654c96710` (#2265's chunk with the
topology-aware `line_em` is landed beneath this plan) the constructed
ring+digit fixture classifies ON-rung — its digit bottoms sit 1 px apart,
cluster 2/3 on the subpixel baseline ramp, and the line takes the
asc+desc branch: em = (33 − 2×1.0)/1.0 = 31.0, within 15 % of rung 30 —
so the old finding-asserting anti-pin failed in BOTH states (stage-2
measured with the original pin: RED 105 PASS / 2 FAIL, GREEN 106 PASS /
1 FAIL, exit 1 — the plan's RED/GREEN expectations were unreachable).
This commit re-cuts the anti-pin and corrects the tip-drifted numbers;
nothing else changes (mechanism, constants, corpus expectations and
sequencing all re-verified and holding):

- The anti-pin is re-stated **structurally** (§3 D6, §5): the fixture is
  unchanged byte-for-byte and the pin no longer asserts a finding — it
  asserts the exemption's bite boundary (the 33x33 three-member line
  survives the exemption with all members intact). Re-measured on
  scratch copies of `654c96710` (§5): RED 106 PASS / 1 FAIL (the
  chip-row pin), GREEN 107 PASS / 0 FAIL, exit 0.
- Every number re-verified at `654c96710` on 2026-12-23: corpus 3131
  findings `--geometry` / 2556 flag-less (T1 541, Q1 2); 105 self-test
  pins, all passing; the §1.6 calibration census reproduces (74 zone
  members, zero text components); the §4 hunks on a scratch copy remove
  exactly the 16 T1 fix-later rows of §1.2 with zero additions
  (3131 → 3115 `--geometry`, 2556 → 2540 flag-less, T1 541 → 525,
  every other finding byte-identical, the habit-history anti-targets
  T1 (883,202) 33x33 em ≈ 47.1 cap-band and Q1 (881,200) 37x37 and the
  four §1.3 residue rows surviving byte-identical). Self-test counts
  corrected throughout (99/100/101 → 105/106/107); §7's corpus
  before-totals corrected to the tip's 3131/2556 (the `75b43f405`
  numbers 3188/3169 remain as labelled history).

## 1. Verdict (measured)

Every claim re-measured 2026-12-23 by running the analyzer from
`origin/main` @ `2d9cc285b` (this lane's base) and from the PR #2268 head
`75b43f405` (scratch copies under `/var/tmp`, never inside a neighbour
worktree) over the committed corpus
(`crates/taskboard-ui-slint/tests/goldens`, 117 goldens, `--geometry`).
Premises re-verified on the rebased stack tip `654c96710` on 2026-12-23
— see the landing note above; §7 carries the tip-measured totals.

1. **Baselines.** `2d9cc285b`: 3153 findings — A1 1207, A2 708, T1 564,
   M1 17, C1 22, Q1 1, I1 59, G1 24, G2 549, G3 2. `75b43f405`: 3188
   findings — same per-class numbers except T1 596 and Q1 4 (the panel
   pass's own deltas; matches #2209's plan P3 verbatim).
2. **The family is 16 rows, not the issue's 8.** The issue's 8
   (labels-form-open(-light): three 320x32 9-component rows at
   (336,476)/(336,512)/(336,548), one 32x32 1-component square at
   (632,331) dark / (511,331) light, all "em ≈ 45.7, fix-later") reproduce
   verbatim on `75b43f405` — they are products of `panel_glyphs`
   (`scripts/layout_review.py:1008` at `75b43f405`): the dialog panel is a
   scrimmed-canvas PANEL-scale solid, its interior re-thresholds against
   the panel fill, and each 32x32 swatch chip becomes a glyph candidate
   that `group_lines` merges (9 chips, 4-px gaps) into one pseudo-line; a
   lone chip forms a 1-component line. **A corpus-wide census the issue
   did not run finds 8 more rows of the same structural family on
   top-level components** (present on today's `origin/main` in the T1
   564): `board-0.5-600`/`today-0.5-600`/`board-light-0.5-600`/
   `task-view-0.5-600-900` (8,882) and `task-view-0.5-600-700` (8,682) —
   16x16 phys at scale 0.5 = 32x32 logical solid drag-indicator dots,
   fill 0.875; `review-ledger-1.0-1000` (923,440) 29x28 fill 1.0 and
   (956,741) 28x29 fill 1.0 — solid streak squares; `today-habits-1.0-1000`
   (877,202) 39x33 fill 0.992 — a solid block. No issue owns them
   (searched: "layout_review in:title", "T1 chip", "review-ledger OR
   today-habits OR drag-indicator T1").
3. **The #2265 comment's 4 residue rows: two measured corrections.** All
   4 reproduce on `75b43f405`, but per-component measurement (§1.4's
   facts) shows (a) `board-drag-indicator-1.0-1000` (920,466) 16x17 is
   **ncomp = 2 — a hollow pill (fill 0.636, 37 colours) with an inner
   knob**, not the "single-component status dot" the comment describes;
   (b) the two `search-palette` rows ((244,368) 24x17 at scale 1.0 /
   (494,368) at scale 1.5) are **re-published text fragments** (members
   13x17 and 10x9 at fill 1.0 but 49–51 colours, min-side 9–13 logical) —
   chip-scale they are not. Only (16,466) 17x17 (fill 0.889, the solid
   drag dot at scale 1.0) is a chip-solid, and its min-side (17 logical)
   sits below the calibrated 24 (§3 D2). **None of the 4 is removable by
   a solid-chip predicate; they stay after this chunk** — recorded on the
   issue and handed back to #2265's residue accounting.
4. **The separating signature (per-component facts, all measured against
   the mask each component was discovered in).** Every chip-as-line
   member: min-side 28–33 logical at bbox fill 0.875–1.0 (the swatch
   chips 32x32 at fill 0.996–1.0, top-colour share 0.754–0.863, 13–16
   colours). The largest solid TEXT component corpus-wide: min-side ≤ 12
   logical (glyph stems are solid — fill up to 1.0 — but 1–4 logical
   wide; glyph clusters ≤ 19 wide at fill ≤ 0.79). The #2209 planner's
   Q1 signature (flat tail ≥ 90% one colour, min-side ≥ 24, block fill
   ≥ 0.85) transfers to the component stage with the same 24-logical
   min-side and a fill floor of 0.85 — the flat-tail condition is
   REPLACED by the component's own bbox fill, because a chip component
   is solid by construction (fill 0.875–1.0 measured) while a text
   stroke cluster never is.
5. **The anti-targets survive.** `habit-history-1.0-1000` carries the
   "real digits on a peeled chip" rows the brief pins: T1 (883,202)
   33x33, **3 components** (the 33x33 streak ring at fill 0.27 + two
   digit strokes), em ≈ 47.1, fix-later — byte-identical on both trees
   — and Q1 (881,200) 37x37 fix-now (#2208's measured instance). The
   ring's fill is 4× below the 0.85 floor and the digits are small
   stroke clusters: the exemption cannot touch either. The 4 residue
   rows of §1.3 survive (min-side ≤ 17). The committed T1 fixtures
   survive: the largest fixture rect is the em-30 mixed-band segment at
   min-side 21 logical < 24.
6. **Zone census (the calibrated-constants evidence).** Over all 117
   goldens, components admitted by `classify_glyphs` (top-level) or
   minted by `panel_glyphs` (extras), with min-side ≥ 24 logical AND
   bbox fill ≥ 0.85: **74 components — 56 swatch chips (28 per
   labels-form golden, as extras), 8 top-level solids of §1.2, and 10
   widget-catalogue swatch samples** (0.5: one 12x12 + three 16x12 phys;
   1.0: three 32x24; 3.0: three 96x72 — the same 32x24/12x12-logical
   samples at three scales) which are **on-rung (em 34.3 → rung 30) or
   inside suppressed goldens today, so exempting them produces no
   finding delta** (verified: zero widget-catalogue rows in the corpus
   diff). The zone contains zero text components. Nothing outside the
   predicate's two constants separates the 16 finding rows from the
   other 58 zone members — one predicate, corpus-calibrated, never
   per-finding.
7. **STOP-condition checked: the rows are live.** On `origin/main` @
   `2d9cc285b` the 8 top-level chip-solid rows fire today (T1 564
   includes them); the 8 labels-form rows fire once #2268 lands (the
   panel pass is exactly their producer). #2209's head (its branch
   carries only the plan commit; script byte-identical to `2d9cc285b`,
   `git diff 2d9cc285b 82140bdd8 -- scripts/layout_review.py` empty)
   leaves every T1 class byte-identical by its own D6 identity proof.
   Nothing resolved anywhere — the chunk proceeds.

## 2. Premises (measured, with citations)

- P1 — Corpus oracle (binding spelling, AGENT-RULES.md):
  `python3 -B scripts/layout_review.py crates/taskboard-ui-slint/tests/goldens
  --geometry`; advisory-first, exit 0 regardless of findings
  (`scripts/layout_review.py:3254` at `2d9cc285b`).
- P2 — Pipeline seam: `analyze_golden` (`:1776` at `75b43f405`;
  `:1645` on main) calls `panel_glyphs` (`:1791`) and feeds its glyph
  boxes to `detect_t1(..., extra_glyphs=panel_glyph_boxes)` (`:1792`);
  `detect_t1` (`:1142` at `75b43f405`; `:1014` on main) merges
  `classify_glyphs(components, scale)` (`:1162`; `:1029`) with the
  extras (`:1163-1164`) and `group_lines` merges them into lines
  (`:1165`; `:1029`); the lines feed Q1 (`:1794`) and I1 (`:1795`).
  The chip components pass through `classify_glyphs` INSIDE
  `panel_glyphs` (`:1075`) — an exemption must therefore live where the
  discovering mask is available: `panel_glyphs` for extras (measured
  against the re-thresholded `local` mask), `detect_t1` for top-level
  components (measured against the global content mask).
- P3 — The mask-source law (measured, the plan's sharpest fact): the
  grey swatch chip (516,512) on `labels-form-open-light-1.0-1000` sits
  within CONTENT_FLOOR of the golden's global background — its bbox
  fill is **0.125 against the global content mask but 0.996 against the
  panel-published local mask**. A predicate that measures extras
  against the global mask misses it and leaves a 1-component chip line
  behind (measured: the prototype's first cut produced exactly that
  ADDED row; the corrected fill source removes it — zero additions).
- P4 — `classify_glyphs` (`:957` at `75b43f405`; `:942` on main)
  receives only `(components, scale)` — no mask — so the exemption
  CANNOT live inside it without a signature change; the two-site
  placement (P2) keeps every existing signature intact.
- P5 — The pins are the analyzer's `--self-test` cases
  (`self_test`, `:2257` at `75b43f405`; `:2390` on the rebased tip
  `654c96710`), run by CI's check job (commit `c6d0155ba`, #2176).
  Pin inventory: 99, all passing on `75b43f405` (measured: 99 PASS /
  0 FAIL, exit 0); 105, all passing on the rebased tip `654c96710`
  (re-measured 2026-12-23 in the plan-correction pass). With §5's two
  pins the GREEN self-test reports 107 passes.
- P6 — `grade_for` T1 (`:1763-1764` at `75b43f405`; `:1632-1633` on
  main): fix-later iff em ≥ 20 — all 16 family rows are em 40–47.1, so
  the whole delta is `('T1', 'fix-later')`.
- P7 — Prototype proof (this planning pass, scratch copies under
  `/var/tmp/tb-2281-scratch/`, never in a worktree; HISTORICAL — the
  pin counts and corpus totals below were measured at `75b43f405`,
  pre-#2265; the tip-measured RED/GREEN are §5, the tip-measured
  corpus totals §7): the §4 reference
  implementation added to the `75b43f405` copy —
  - RED (pins only): 100 PASS / **1 FAIL** ("T1 chip row (solid 32x32
    swatch chips) → no finding, filler lines intact"), exit 1;
  - GREEN (exemption applied): 101 PASS / 0 FAIL, exit 0;
  - corpus `--geometry`: 3188 → 3169 findings; T1 596 → 580, Q1 4 → 1;
    **19 rows gone, 0 added** — the 16 T1 fix-later rows of §1.2 plus
    the 3 `labels-form-open-light` Q1 fix-now swatch rows (the same rows
    #2209's sampler guard removes — an OVERLAPPING effect, not
    additive: on the landed post-#2209 tree this chunk's delta is
    exactly the 16 T1 rows and Q1 is byte-identical); every other
    finding byte-identical including threshold strings;
  - flag-less: same delta (T1 596 → 580, Q1 4 → 1);
  - two consecutive runs: `cmp` — identical.
- P8 — #2209's plan (committed `82140bdd8`) D6 pins T1 byte-identical
  through its guard; its §7 measured 596 T1 before and after. This
  chunk's removal set is therefore intact on the tree stage 2 lands on.
- P9 — #2265's plan (committed `d68617e0f`) D2/D4: new constants after
  `EM_FRACTION` (`:139`), helper `line_em` before `group_lines`,
  `group_lines` returns 6-tuples, `detect_t1` unpacks 6 and calls
  `line_em` in the findings loop, `_eval_q1_line`/`detect_i1` unpack 6.
  Its D2.5 cap-band branch is "byte-for-byte today's path" — the chip
  lines (uniform member heights, no descender/ascender topology) stay
  cap-band, and single-component lines carry trivial topology — so the
  16 rows exist through #2265 and this chunk removes them on either
  order (whoever lands second rebases; §12).
- P10 — Sequencing state as of planning: PR #2268 OPEN, all required
  checks green (#2209's plan P10, 2026-12-23 04:00 CET), queued to land
  tonight; #2209's chunk dispatches directly after it; this chunk
  queues behind #2209.

## 3. Decisions (each with its reason)

- D1 — **The exemption lives at the two discovery sites, not inside
  `classify_glyphs` and not at line admission.** Reason: P4 (no mask
  access in `classify_glyphs` without a signature change) and P3 (the
  fill must be measured against the mask the component was discovered
  in — one shared helper `is_chip_solid(mask, comp, scale)` called from
  both sites). Line admission (inside `group_lines`) would fire after
  single-component lines are already formed and would need the merged
  box's fill — a weaker signal than the per-component fill (#2265's
  comment independently reaches the same conclusion: "the exemption
  belongs at classification (before line grouping), not only at line
  admission"). The single helper shared by both sites is the
  byte-parallel-siblings pattern the coding guidelines require (one
  computation site, no duplicated predicate).
- D2 — **The predicate is the measured two-part signature**: min-side ≥
  `CHIP_MIN_SIDE_LOGICAL = 24.0` logical px (× scale) AND bbox fill ≥
  `CHIP_SOLID_FILL = 0.85`, measured against the discovering mask.
  Reason: §1.4/§1.6's gap — chips at min-side 28–33 / fill 0.875–1.0
  vs text at min-side ≤ 12; 24 sits below the smallest chip (28) and
  above the largest committed T1 fixture rect (21, the em-30 mixed-band
  segment — P5's existing pins must stay green: 99 on `75b43f405`,
  105 on the rebased tip) and above the board-drag
  scale-1.0 dot (17) which therefore SURVIVES (§1.3). The flat-tail
  condition of #2209's Q1 signature is dropped: at component level the
  bbox fill IS the solidity measure (a chip component is one flat fill
  by construction); adding a top-share condition would be redundant
  width with no measured need.
- D3 — **Extras are filtered at their source (inside `panel_glyphs`'s
  emit loop, against `local`), top-level components in `detect_t1`
  (against the global mask).** Reason: P3 — the grey chip's fill only
  reads solid in its local mask; filtering extras at the source also
  keeps them out of `panel_glyphs`'s `seen` dedup consistently, and
  keeps `detect_t1`'s merge site a single expression.
- D4 — **Exempted components vanish from T1 lines entirely — they
  neither join a line nor form a single-component line.** Reason: the
  issue's own DIRECTION sentence; a chip is not text ink, and Q1/I1
  consume the surviving lines only (measured: Q1 and I1 byte-identical
  post-#2209; I1's component list is untouched by the exemption).
- D5 — **Scope: the whole measured family (16 rows), not just the
  issue's 8.** Reason: the 8 top-level rows meet the same predicate and
  are the same defect (a solid chip-scale block read as a text line);
  scoping to the labels-form goldens would require an artificial
  extra-only boundary — a per-surface carve-out the calibrated-constants
  law forbids ("never widened per-finding", and its mirror: never
  narrowed per-surface). The alternative (labels-form-only, leaving the
  8 top-level rows to a follow-up) was evaluated and rejected for that
  reason; it is recorded here so nobody re-derives it.
- D6 — **Two new self-test pins, exactly as quoted in §5** — the chip-row
  pin (RED trap: a constructed 9-chip swatch row over five em-14 filler
  lines must produce NO T1 finding with the filler lines intact) and the
  anti-pin (the habit-history streak-cell shape: a hollow 33x33 ring
  carrying two digit strokes must keep its three-member line through the
  exemption, asserted structurally — members intact; NO finding is
  asserted). Reason: AGENTS.md §5 TDD; the `len(lines) == 5` clause in
  the chip-row pin is the bite-proof that the exemption did not eat the
  filler lines (a green pin with eaten fillers would hide an
  over-broad predicate); the anti-pin is the structural statement of
  "real digits on a chip survive" at the lowest layer the exemption acts
  on (glyph candidacy / line membership), mirroring the corpus
  anti-target of §1.5 — whose finding-level survival is pinned by §7's
  corpus battery (byte-identical). The anti-pin deliberately asserts no
  finding: the line's em branch is the estimator's surface (#2265). The
  original finding-asserting form measured red in BOTH states on the
  rebased tip — the fixture's ring+digit line takes the asc+desc branch
  (em ≈ 31.0, on-rung; digit bottoms 1 px apart cluster on the subpixel
  baseline ramp) while the corpus golden takes the cap branch (em ≈ 47.1,
  off-rung; digit bottoms spread 2 px and miss the ramp) — so the pin
  was re-cut structurally (measured, landing note).
- D7 — **The 4 residue rows of §1.3 stay, enumerated, and the #2265
  comment's premises are corrected on the issue.** Reason: measured
  facts (P3/§1.3) — three of the four are not chip-scale solids at all,
  and the fourth (the 17-logical dot) sits below the calibrated floor
  that keeps the committed fixtures green. Removing them would need a
  different predicate (hollow-shape or fragment classification) with
  its own calibration — a different chunk. NOT tuned away here.
- D8 — **Sequencing: strictly after PR #2268 lands and #2209's chunk
  lands.** Reason: the labels-form rows and the `panel_glyphs` seam
  exist only post-#2268 (P10); #2209's Q1 guard changes the Q1 baseline
  this chunk's identity proof is stated against (its 3 Q1 rows must
  already be gone so this chunk's delta is exactly 16 T1 rows); the
  dispatcher's recorded order already fixes both. Stage 2 re-verifies
  the gates as its first action rather than assuming them.

## 4. Allowed diff (the exact file set — nothing else)

One file, one behaviour:

```
scripts/layout_review.py
```

Hunks (line numbers at `75b43f405` — the tree stage 2 starts from;
today's `2d9cc285b` numbers in parentheses; stage 2 rebases first and
re-derives the landed numbers):

1. Constants: after `GLYPH_MAX_WIDTH_LOGICAL = 40.0` (`:154` both
   trees), insert `CHIP_SOLID_FILL = 0.85` and
   `CHIP_MIN_SIDE_LOGICAL = 24.0`, each with its measured-evidence
   comment (§1.4/§1.6 anchors: chips 28–33 logical at fill 0.875–1.0;
   text ≤ 12 logical; streak ring 0.27; the em-30 fixture segment at
   21).
2. New helper `is_chip_solid(mask, comp, scale)` immediately before
   `classify_glyphs` (`:957` at `75b43f405`; `:942` on main).
3. `panel_glyphs`'s emit loop (`:1075-1079` at `75b43f405`; the function
   exists only post-#2268): filter chip-solid boxes measured against
   `local` before they are minted.
4. `detect_t1`'s glyph merge (`:1162` at `75b43f405`; `:1029` on main):
   filter top-level chip-solid components measured against `mask`.
5. `self_test`: the two pins + their two fixture builders appended
   after the last existing pin block, before the summary `print()`
   (`:3381-3385` at `75b43f405`), in the house pin style (constructed
   fixtures through `findings_of`/`detect_t1`, structural assertions
   only).

No other file changes: no goldens, no sidecars, no manifest, no CI
files, no docs. The reference implementation (prototype-verified end to
end — §5/§7 ran against exactly these hunks):

```python
# constants (after GLYPH_MAX_WIDTH_LOGICAL):
# T1 (tier-2 chip-solid exemption, #2281): a glyph candidate that is a
# SOLID block at chip scale is a swatch/chip fill, not glyph ink — it
# neither joins a text line nor forms a single-component line. Measured
# (2026-12-23, 117-golden corpus at 75b43f405 with the panel pass): every
# chip-as-line finding's members are solid blocks of min-side 28-33
# logical at bbox fill 0.875-1.0 ... (the §1.4 evidence, verbatim)
CHIP_SOLID_FILL = 0.85
CHIP_MIN_SIDE_LOGICAL = 24.0
```

```python
def is_chip_solid(
    mask: np.ndarray, comp: tuple[int, int, int, int], scale: float
) -> bool:
    """Chip-solid exemption (#2281): the component is a solid block at chip
    scale — its bbox is at least CHIP_MIN_SIDE_LOGICAL (× scale) on the
    smaller side and at least CHIP_SOLID_FILL of the bbox is content — so
    it is a swatch/chip fill, not glyph ink. Measured against the mask the
    component was discovered in (the global content mask for top-level
    components, the re-thresholded panel interior for panel_glyphs
    candidates): a chip whose fill sits inside the global noise floor
    (the grey swatch on labels-form-open-light) is solid in its LOCAL mask
    at fill 0.996 and must classify out there."""
    x0, y0, x1, y1 = comp
    w, h = x1 - x0 + 1, y1 - y0 + 1
    if min(w, h) < CHIP_MIN_SIDE_LOGICAL * scale:
        return False
    return bool(mask[y0 : y1 + 1, x0 : x1 + 1].mean() >= CHIP_SOLID_FILL)
```

```python
# inside panel_glyphs, before minting the box:
        for gx0, gy0, gx1, gy1 in classify_glyphs(comps2, scale):
            if is_chip_solid(local, (gx0, gy0, gx1, gy1), scale):
                continue  # chip-solid exemption (#2281): a swatch fill is not glyph ink
            g = (gx0 + x0 + ox, gy0 + y0 + oy, gx1 + x0 + ox, gy1 + y0 + oy)
```

```python
# in detect_t1, replacing the bare merge:
    glyphs = [
        g
        for g in classify_glyphs(components, scale)
        if not is_chip_solid(mask, g, scale)
    ]
    if extra_glyphs:
        glyphs = glyphs + list(extra_glyphs)
```

Naming/style may be adjusted by stage 2; the predicate semantics may
not, without re-running the §5 calibration step and recording the new
evidence.

## 5. Proof protocol (TDD: RED first, GREEN after, bite-proofs)

Stage 2 works TDD: the two pins land in `self_test` FIRST (commit or
working-tree state before the exemption), the RED run is quoted, then
the exemption lands and the GREEN run is quoted. Both quotes go into
the commit body. The pins (exact text; fixtures in the house
constructed-case style, structural assertions only — no text
assertions):

```python
    # --- T1 chip-solid exemption (#2281) -------------------------------------
    # A row of solid colour chips (the labels-form swatch-row shape, drawn
    # top-level so no panel pass is involved): each chip is a solid block at
    # chip scale — a swatch fill, not glyph ink — so the row must not read
    # as a text line and no T1 finding may fire. The five filler lines keep
    # the fixture above the ladder-population floor so the green outcome is
    # discovery, not suppression (len(lines) == 5 asserts the fillers
    # survived the exemption too).
    chip_inks_2281 = [
        (34, 142, 87), (34, 78, 162), (192, 47, 34), (209, 157, 20),
        (118, 49, 195), (105, 105, 105), (179, 93, 28), (81, 51, 28),
        (28, 128, 120),
    ]

    def t1_chip_row_fixture() -> Image.Image:
        im = _canvas(400, 220)
        for k, c in enumerate(chip_inks_2281):
            x0 = 20 + k * 36
            _rect(im, x0, 20, x0 + 31, 51, color=c)
        for k in range(5):
            y = 90 + k * 18
            for seg in range(3):
                x0 = 20 + seg * 44
                _rect(im, x0, y, x0 + 39, y + 9)  # em-14 lines (10 px ≈ 0.7 em)
        return im

    fs = [f for f in findings_of(t1_chip_row_fixture()) if f["invariant"] == "T1"]
    _rgb_chip = np.asarray(t1_chip_row_fixture(), dtype=np.int16)
    _mask_chip, _ = content_mask(_rgb_chip)
    _, _, _lines_chip = detect_t1(_mask_chip, 1.0)
    check(
        "T1 chip row (solid 32x32 swatch chips) → no finding, filler lines intact",
        not fs and len(_lines_chip) == 5,
    )
    # The bite boundary (the habit-history streak-cell shape): a hollow 33x33
    # chip ring carrying two mid-ring digit strokes. The ring's bbox fill is
    # ~0.33 — far below CHIP_SOLID_FILL — and the digits are stroke clusters
    # (min-side 4 and 9 logical), so the exemption must not touch any of the
    # three members. Asserted structurally — the line survives with all three
    # members; no finding is asserted because the line's em branch is the
    # estimator's surface (#2265): the corpus's real streak-cell classifies
    # cap-band (em ≈ 47.1, off-rung) while this fixture's 1-px-tighter digit
    # bottoms cluster on the subpixel baseline ramp and classify asc+desc
    # (em ≈ 31.0, on-rung). The finding-level survival is pinned by the
    # corpus battery (§7): habit-history-1.0-1000 T1 (883,202) 33x33 stays
    # byte-identical in both modes.
    def t1_ring_digits_fixture() -> Image.Image:
        im = _canvas(400, 220)
        for k in range(5):
            y = 90 + k * 18
            for seg in range(3):
                x0 = 120 + seg * 44
                _rect(im, x0, y, x0 + 39, y + 9)  # five on-rung filler lines
        _rect(im, 30, 30, 62, 62, color=(66, 70, 84))   # 33x33 ring outer
        _rect(im, 33, 33, 59, 59, color=(29, 32, 40))   # hollow interior
        _rect(im, 40, 40, 43, 51, color=(65, 86, 132))  # digit stroke
        _rect(im, 47, 40, 55, 52, color=(65, 86, 132))  # digit block
        return im

    _rgb_ring = np.asarray(t1_ring_digits_fixture(), dtype=np.int16)
    _mask_ring, _ = content_mask(_rgb_ring)
    _, _, _lines_ring = detect_t1(_mask_ring, 1.0)
    _ring_line = [ln for ln in _lines_ring if ln[:4] == (30, 30, 62, 62)]
    check(
        "T1 digits on a chip ring (streak-cell shape) → line survives, 3 members intact",
        len(_ring_line) == 1
        and _ring_line[0][4] == 3
        and sorted(_ring_line[0][5])
        == [(30, 30, 62, 62), (40, 40, 43, 51), (47, 40, 55, 52)],
    )
```

**RED — planner-measured on this box** (the §5 pins applied to an
unexempted scratch copy of the rebased tip `654c96710`; the identical
run stage 2 reproduces with the pins landed in the tree first; quote
it):

```
$ python3 -B scripts/layout_review.py --self-test; echo "exit=$?"
self-test FAIL: T1 chip row (solid 32x32 swatch chips) → no finding, filler lines intact
self-test: 1 failure(s)
exit=1
```

(106 PASS: the 105 pins already on the rebased tip plus the anti-pin,
which is green in both states by construction — measured 2026-12-23.
History: the pre-#2265 measurement at `75b43f405` was 100 PASS /
1 FAIL with 99 existing pins; stage 2's first re-run with this plan's
ORIGINAL finding-asserting anti-pin measured 105 PASS / 2 FAIL — that
pin red in both states on the rebased tip — which is what the re-cut
fixes.)

**GREEN — planner-measured, same box, the exemption applied** (stage 2
must reproduce):

```
$ python3 -B scripts/layout_review.py --self-test; echo "exit=$?"
self-test PASS: T1 chip row (solid 32x32 swatch chips) → no finding, filler lines intact
self-test PASS: T1 digits on a chip ring (streak-cell shape) → line survives, 3 members intact
self-test: all invariants pinned (compliant → clean, misaligned → finding)
exit=0
```

(107 pins total: the 105 pins already on the rebased tip `654c96710` +
these two; zero failures. The count the implementer must see at GREEN:
**107 passes**. History: the pre-#2265 measurement at `75b43f405` was
101 pins total — 99 + these two.)

**Bite-proofs** (which single revert re-reddens which pin):

- Reverting ONLY the two filter hunks (constants + helper + the two
  call sites) re-reddens the chip-row pin (the RED run above IS that
  revert; the corpus rows re-appear too — §7's removed-set returns).
- The anti-pin re-reddens only if the exemption is WIDENED past its
  bite boundary — measured on `654c96710` scratch copies: dropping the
  `CHIP_SOLID_FILL` condition ALONE (set to 0.0; any ≥ 24-min-side
  component exempted) re-reddens EXACTLY the anti-pin (106 PASS /
  1 FAIL, exit 1 — the fixture ring at fill ≈ 0.33 is exempted and the
  33x33 line loses its ring member, so the members-intact clause fails;
  the chip-row pin stays green). Lowering `CHIP_MIN_SIDE_LOGICAL`
  below 9 — the wider digit stroke's min-side — starts exempting digit
  strokes with the fill floor intact and fails the members-intact
  clause too (measured at floor 9.0: 90 PASS / 17 FAIL, the anti-pin
  among them — at that width the whole T1/Q1 fixture family breaks
  broadly, which is why the calibrated floor sits at 24). At any floor
  ≥ 10 the anti-pin stays green by the same member arithmetic (the
  ring's fill 0.33 < `CHIP_SOLID_FILL` can only be exempted by dropping
  the fill floor; the digit strokes at min-side 4/9 sit below any floor
  ≥ 10); in that band the corpus battery guards the board-drag dot
  (17 < 24 — §7's residue-row survival). That asymmetry is the trap the
  anti-pin exists to catch; stage 3 re-checks it explicitly.
- The chip-row pin's `len(_lines_chip) == 5` clause re-reddens if the
  exemption eats the em-14 filler lines (min-side 10) — the over-broad
  predicate guard.

**Calibration re-verification (stage 2, before finalising constants)**:
re-run the zone census (§1.6's instrument: over every golden, every
top-level and panel-minted glyph candidate, record min-side logical,
bbox fill against the discovering mask) on the then-current tree. If
any TEXT component enters the zone (min-side ≥ 24 AND fill ≥ 0.85) or
the chips' signature shifted, STOP and report instead of silently
adjusting constants.

## 6. Gates (a Python-only chunk)

No cargo beyond the format check and the pre-commit hook (the
dispatcher's rule for Python-only chunks, restated in both stage
prompts):

- Pre-commit hook (automatic on the commit; `.py`-only diffs take the
  docs-only clippy mode — no staged Rust paths, and this lane's target
  dir has never built, so the hook's clippy step skips per #2211;
  `.githooks/pre-commit:77-82`). Never `--no-verify`.
- `scripts/memory-gate.sh --preflight cargo fmt --all -- --check`
  (compiles nothing → preflight mode per AGENT-RULES.md).
- `python3 -m py_compile scripts/layout_review.py` — the Python
  syntax gate; clean exit required.
- `python3 -B scripts/layout_review.py --self-test` — exit 0, 107
  passes (§5; 105 pins already on the rebased tip + these two).
- The corpus oracle + identity battery (§7), both modes.
- The full workspace suite, the coverage trio, clippy, cargo deny:
  NOT this chunk's gates — no `.rs` byte changes, and CI runs them
  authoritatively on the PR. The dispatcher's own verification between
  stages stays available per docs/agent_dispatch.org §3.
- SonarCloud duplication gate: NOT APPLICABLE to this chunk — the gate
  analyses `.rs` only and this chunk stages no `.rs` bytes. Its
  replacement here is the `py_compile` gate + the self-test + the
  two-run byte-identity proof of §7. The shared-helper rule
  (docs/coding_guidelines.org §1) is satisfied by construction: the
  predicate exists ONCE (`is_chip_solid`) and both sites call it — no
  byte-parallel duplicate blocks are added. No `dupscan.py` run is
  required (staged diff has no new `.rs` lines).

## 7. Corpus proof (measured at 75b43f405; stage 2 re-proves on the landed main)

Command shape (both modes; `--out` under `/var/tmp`, never in the
tree):

```sh
python3 -B scripts/layout_review.py crates/taskboard-ui-slint/tests/goldens --geometry --out /var/tmp/findings-after.toml
python3 -B scripts/layout_review.py crates/taskboard-ui-slint/tests/goldens --out /var/tmp/findings-after-nogeo.toml
```

**Planner-measured delta (the prototype = the §4 reference
implementation, on the `75b43f405` tree, WITHOUT #2209's guard):**

- `--geometry`: 3188 → 3169 findings; T1 596 → 580, Q1 4 → 1. Removed:
  exactly the 16 T1 fix-later rows of §1.2 PLUS the 3
  `labels-form-open-light-1.0-1000` Q1 fix-now swatch rows
  ((334,474)/(334,510)/(334,546) 324x36 — the rows #2209's guard
  removes). Added: 0. Every other finding byte-identical (a
  finding-by-finding identity diff over the full list: golden,
  invariant, grade, region, metric, threshold — zero drift).
- Flag-less: same delta (T1 596 → 580, Q1 4 → 1).
- Two runs byte-identical: `cmp` of two consecutive `--out` files —
  identical (measured; stage 2 repeats it).
- Self-test with the pins: 105 → 107 passes, 0 failures on the rebased
  tip `654c96710` (§5; the pre-#2265 measurement was 99 → 101).

**The landed-tree expectation (stage 2's proof, post-#2209):** the 3 Q1
rows are already gone (the sampler guard), so the identity battery must
show **exactly the 16 T1 fix-later rows removed, 0 added, every other
class byte-identical in both modes, the `habit-history-1.0-1000` T1
(883,202) 33x33 and Q1 (881,200) 37x37 rows surviving byte-identical,
and two consecutive runs `cmp`-identical**. **Measured at `654c96710`**
(stage-2 STOP report, re-verified from the scratch `.toml`s in the
plan-correction pass): `--geometry` 3131 → 3115, flag-less 2556 → 2540,
T1 541 → 525, Q1 2 → 2 byte-identical; the removed set is exactly
§1.2's 16 rows by (golden, region); zero additions. Any delta beyond
that is a STOP-and-report condition (it would mean the landed
#2268/#2209 state differs from the premises here). If #2265 has landed
first, the T1 metric strings carry its branch names and the removed
rows' em text may
differ — the identity diff is taken against THAT tree's own before-run,
so the removal-set check is by (golden, region) membership, and the
4 residue rows of §1.3 must still be present before and after.

## 8. Golden ledger

**Expectation: no golden, sidecar, or manifest byte moves.** The
analyzer only READS the goldens (`run()` opens the PNGs and sidecars;
nothing writes into `crates/taskboard-ui-slint/tests/goldens/`), and
the allowed diff (§4) contains no golden paths. Named proofs:

- `git status --short` after the corpus runs shows only
  `scripts/layout_review.py` modified (the `--out` files live under
  `/var/tmp`).
- `git diff origin/main...HEAD -- crates/taskboard-ui-slint/tests/`
  is empty at stage 3 review.
- The sidecar `.geometry.toml` files are unaffected (no named-element
  change — the AGENT-RULES golden-ledger rule concerns UI-crate
  changes; this chunk touches none).
- CI's Code Coverage job is unaffected in expectation (no `.rs`
  lines); no coverage artefact is re-baselined.

## 9. UX journey

**None — nothing a user of the app sees.** `scripts/layout_review.py`
is an advisory, offline analysis tool over the committed golden
corpus; it never gates, ships in no binary, and exposes no verb,
badge, view, or setting a human can perceive or act on
(docs/ux_planning.org §1: "Pure engine/storage/sync internals with no
surface delta are exempt" — the same exemption the #1912/#2268,
#2209 and #2265 plans recorded for the same file). The observable
change is confined to the analyzer's findings output: sixteen
false fix-later rows disappear from future advisory catalogue runs.

## 10. Merge class

**ON GREEN.** Same class as PR #2268 for the same reasons: offline
analyzer, no user-visible surface, no golden bytes, no CI wiring
change (the new pins ride the existing `--self-test` CI step from
`c6d0155ba`/#2176 — CI's check job executes them, which is exactly
the desired regression net; no workflow file is edited). Stage 3 ends
at PR-open; the dispatcher owns the CI watch, the `mergeStateStatus
CLEAN` verification, teardown, and the at-merge issue closures
(`Closes #2281`; #2265 and #2208 stay open — commented, not closed).

## 11. Boundaries — what this chunk is NOT (so nobody re-derives it)

- Not #2265 (T1 em estimator): the em computation is untouched; the 16
  rows are removed at discovery, before any em is computed; the 4
  residue rows #2265 hands over are measured NOT chip-solids (§1.3)
  and stay.
- Not #2209 (Q1 swatch-fill sampler guard): the sampler is untouched;
  its 3 Q1 rows disappear as a side effect of the lines vanishing (an
  overlapping effect, not an additive delta — §7); its pins stay green
  (its swatch-row pin asserts no Q1 finding — still true; its
  ring-digits anti-pin: the ring at fill 0.33 is not exempted — still
  one finding).
- Not #2208 (chip-scale solids inside modals): the habit-history
  streak-cell rows (T1 3-component at (883,202); Q1 at (881,200))
  MUST survive byte-identical — they are the anti-target; the
  panel-pass 150-logical floor is untouched.
- Not the #2268 panel pass itself: `panel_glyphs`'s discovery logic,
  its constants, and its published mask are unchanged except for the
  chip filter at its emit loop (which only REMOVES candidates; it
  never adds or re-thresholds anything new).
- Not the hollow-shape/fragment classes (the (920,466) pill, the
  search-palette fragments): no predicate for them is calibrated here;
  they stay enumerated on the issue.

**Ordering**: this chunk lands AFTER PR #2268 and AFTER #2209's chunk
(hard gates — §3 D8), and is order-independent relative to #2265
(disjoint hunks; whoever lands second rebases and re-runs the §7
battery on the newer tree — §12 details the exact overlap).

## 12. Sequencing versus the three neighbours (exact functions and hunks)

- **PR #2268** (`fix/layout-review-modal-mask-2026-12-22` @
  `75b43f405`, queued to land tonight): adds `corner_background`
  (`:496`), `canvas_scrim_flags` (`:511`), the PANEL_* constants
  (`:968-1005`), `panel_glyphs` (`:1008-1087`), the `extra_glyphs`
  parameter on `detect_t1` (`:1142-1164`), and rewires
  `analyze_golden` (`:1791-1794`). This chunk EXTENDS two of its
  functions: the filter inside `panel_glyphs`'s emit loop
  (`:1075-1079`) and a statement between `:1162` and `:1163` in
  `detect_t1`. **Hard gate: #2268 lands first** — stage 2 verifies
  `git merge-base --is-ancestor 75b43f405 origin/main` (or
  `git grep "def panel_glyphs" origin/main -- scripts/layout_review.py`
  matches) before any work; otherwise STOP and report.
- **#2209** (`fix/layout-review-swatch-ink-sampler-2026-12-23`,
  planned at `82140bdd8`, dispatches directly after #2268): adds three
  Q1 constants, a guard inside `_eval_q1_line` between the
  extreme-tail computation and the ink sampling, and two pins at the
  end of `self_test`. Hunks are disjoint from this chunk's (Q1 sampler
  vs T1 discovery; different constants block; its pins precede ours in
  `self_test`). **Hard gate: #2209's chunk lands before this one** —
  stage 2 verifies the guard exists on the base
  (`git grep "SWATCH_TAIL_SHARE" origin/main -- scripts/layout_review.py`
  matches); otherwise STOP and report (the §7 identity expectation is
  stated against the post-#2209 Q1 baseline).
- **#2265** (`test/layout-review-em-estimator-2026-12-23`, planned at
  `d68617e0f`): constants after `EM_FRACTION` (`:139`), helper
  `line_em` before `group_lines` (`:1090`), `group_lines` returns
  6-tuples, `detect_t1` unpacks 6 and computes `em = line_em(...)`
  inside the findings loop, `_eval_q1_line`/`detect_i1` unpack 6, four
  pins. **Overlap with this chunk: both edit `detect_t1`** — ours is a
  filter on the glyph list right after the merge statement (`:1162`),
  theirs is the 6-tuple unpack + em line inside the findings loop
  (several statements later); textually disjoint, same function —
  whoever lands second rebases (no semantic conflict: this chunk's
  filters act on glyphs BEFORE grouping and never unpack a line
  tuple, so the 5-tuple → 6-tuple shape change is invisible to them;
  this chunk's pins consume `findings_of`/`detect_t1` outputs, not
  `group_lines` tuples). Order-independent; both orders are proven
  (P9: the 16 rows exist through #2265's cap-band path).
- **#2208** (open backlog, unowned): untouched; its measured Q1
  instance and the T1 streak-cell row are this chunk's anti-targets.

## 13. Stage-2 prompt (paste-ready)

```text
You are the stage-2 IMPLEMENTATION agent for chunk #2281 ("layout_review.py T1 chip-solid exemption", branch test/layout-review-swatch-chip-as-line-2026-12-23) in the taskboard repo.

BINDING RULES (read first, in this order):
1. /var/tmp/tbdisp-verify/AGENT-RULES.md — the dispatcher's rules (law).
2. .artifacts/templates/stage-digests/implementer.md — your stage digest.
3. docs/agent_dispatch.org and AGENTS.md.
4. The stage-1 plan: .artifacts/plans/2026-12-23-layout-review-swatch-chip-as-line-plan.md (committed on your branch) — its §3 decisions, §4 allowed diff, §5 proof protocol, §7 corpus proof and §12 sequencing facts are binding; deviations need a recorded reason.
5. Issue #2281 WITH its comments: gh api repos/D4id4los/taskboard/issues/2281 and .../issues/2281/comments.

SEQUENCING GATES (your first action, before any work; both must hold):
(a) PR #2268 (the #1912 panel pass) has landed: git fetch origin --prune, then git merge-base --is-ancestor 75b43f405 origin/main, or git grep "def panel_glyphs" origin/main -- scripts/layout_review.py must match.
(b) #2209's sampler guard has landed: git grep "SWATCH_TAIL_SHARE" origin/main -- scripts/layout_review.py must match.
If either fails: STOP and report — do not implement against a tree that lacks the seam.

THE CWD TRAP (binding): your shell resets its working directory on EVERY command — every command starts with: cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-layout-review-swatch-chip-as-line-2026-12-23 &&  — never read or measure code in /home/viktoria/src/taskboard (a main checkout whose local main is stale, and a DIFFERENT clone from this lane's). Check git rev-parse --abbrev-ref HEAD and git status --short before you touch anything. Your worktree and branch already exist (the stage-1 docs commit is landed on the branch). If the worktree is missing, recreate it anchored to THIS lane family's primary checkout: git -C /home/viktoria/nextcloud/viktoria/programming/taskboard worktree add /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-layout-review-swatch-chip-as-line-2026-12-23 test/layout-review-swatch-chip-as-line-2026-12-23 — never git worktree add <path> main. Then run scripts/worktree-doctor.sh from that same primary checkout first (nonzero exit = a resource floor is breached: STOP and report).

IMPLEMENTATION (TDD, exactly per the plan):
1. git rebase onto the fetched origin/main (the branch carries only the stage-1 docs commit; replay is clean — the rebase dance: git fetch origin --prune; git rebase origin/main; resolve nothing unless a real conflict appears). A replay skips the pre-commit hook (docs/agent_dispatch.org §2 #1796): after the rebase re-run the pre-commit-equivalent pair at the tip — scripts/memory-gate.sh --preflight cargo fmt --all -- --check — before working on.
2. RED: add the two pins + fixtures from plan §5 to self_test() EXACTLY as quoted, run python3 -B scripts/layout_review.py --self-test, and quote the failing output (expected: exactly one FAIL — the chip-row pin; exit 1; the anti-pin and all existing pins pass).
3. GREEN: add the constants, the is_chip_solid helper, the panel_glyphs emit-loop filter and the detect_t1 merge filter from plan §4 (the reference implementation — semantics may not change; naming/style may), run the self-test again: exit 0, 107 passes. Quote both runs for the commit body.
4. Calibration re-verification (plan §5): re-run the zone census (plan §1.6 instrument) on the landed tree. If any TEXT component enters the zone (min-side >= 24 logical AND bbox fill >= 0.85 measured against the discovering mask) or the chips' signature moved, STOP and report — do not silently adjust constants.
5. Corpus proof (plan §7): run the oracle in BOTH modes before (the pre-exemption tree: a scratch copy of the pre-exemption script under /var/tmp, never in the tree) and after; prove: exactly the 16 T1 fix-later rows removed (plan §1.2's list, matched by golden+region), zero additions, every other finding byte-identical (a full-list identity diff over golden, invariant, grade, region, metric, threshold), the habit-history-1.0-1000 T1 (883,202) and Q1 (881,200) rows surviving byte-identical, the four §1.3 residue rows surviving byte-identical, and two consecutive runs byte-identical (cmp). Record the totals with the commit they were measured at.
6. Golden ledger (plan §8): git status --short must show only scripts/layout_review.py; git diff origin/main...HEAD -- crates/taskboard-ui-slint/tests/ must be empty.

GATES (Python-only chunk — no cargo beyond fmt and the hook):
- The pre-commit hook runs on your commit (a .py-only diff takes the docs-only clippy mode; this lane's target dir has never built so the clippy step skips per #2211). Never --no-verify.
- scripts/memory-gate.sh --preflight cargo fmt --all -- --check (preflight mode; compiles nothing).
- python3 -m py_compile scripts/layout_review.py — clean.
- python3 -B scripts/layout_review.py --self-test — exit 0, 107 passes.
- The §7 corpus battery, both modes.
- NOT your gates: the coverage trio (never locally — CI's Code Coverage job is the oracle), cargo clippy, cargo deny, nextest, cargo mutants (never — mutations only in dedicated mutation work, operator ruling 2026-12-16), the SonarCloud dupscan (it analyses .rs only; your replacement is py_compile + the self-test + the byte-identity proof).

LONG-COMMAND DISCIPLINE (binding, verbatim): a subagent is killed after ~600s without observable activity — any command expected over ~5 minutes runs backgrounded with short interleaved polls and useful work between polls; commit all landed work BEFORE any wait. When the gate lock is contended and no other useful work remains, never block: commit all landed work, report "gate deferred: lock held by <holder>", and end the stage. Every cargo invocation routes through scripts/memory-gate.sh (preflight mode for the fmt check). Before committing: grep MemAvailable /proc/meminfo must be >= 16000000 kB.

RULES THAT BIND THE CODE: no text assertions (the pins assert structure: no finding + line count / exactly one finding with a region shape); no per-finding tuning (the constants are corpus-calibrated, evidence-commented, logical px x scale); one behaviour, one test, lowest layer (the pins live in self_test, the analyzer's own pin harness — do not add golden-level duplicates); the predicate exists ONCE (is_chip_solid) — both call sites share it, no duplicated predicate blocks; scratch never lands (the zone census wrapper and the --out files live under /var/tmp); SPDX headers: scripts/ carry none today — do not add one to layout_review.py (match the file as it is); background hygiene: stop only background commands YOU started, by the task id or PID your own tool call returned — never kill by a command pattern (the dispatcher's tbdisp-* landing chains run on this box).

COMMIT: exactly one commit, fix(layout-review): exempt chip-solid blocks from T1 glyph candidacy (#2281), body = the RED and GREEN self-test quotes, the corpus before/after totals with the commit measured at, and the calibration census result. Amend later review fixes into it (no duplicate-subject fixups).

No push, no PR — shipping is stage 3's last task. Never push to or merge main.

BACKLOG (standing authorization): the moment you find out-of-scope work, search first (gh issue list --repo D4id4los/taskboard --search "<keywords>" --state all --limit 20) and comment on the existing issue or file a new backlog: issue with the FULL label set (queue backlog; category; priority; effort; scope — existing labels only). Report the numbers.

Report: per-gate results, the RED/GREEN quotes, the corpus identity proof (removed/added counts per mode), the calibration census outcome, any deviation from the plan and why.
```

## 14. Stage-3 prompt (paste-ready)

```text
You are the stage-3 REVIEW agent for chunk #2281 ("layout_review.py T1 chip-solid exemption", branch test/layout-review-swatch-chip-as-line-2026-12-23).

BINDING RULES (read first, in this order):
1. /var/tmp/tbdisp-verify/AGENT-RULES.md — the dispatcher's rules (law).
2. .artifacts/templates/stage-digests/reviewer.md — your stage digest.
3. docs/agent_dispatch.org and AGENTS.md.
4. The stage-1 plan: .artifacts/plans/2026-12-23-layout-review-swatch-chip-as-line-plan.md — §5 proof protocol, §7 corpus proof, §8 golden ledger, §11 boundaries and §12 sequencing are your review checklist; the code-quality mandate below applies to you.
5. Issue #2281 WITH its comments.

THE CWD TRAP (binding): every command starts with: cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-layout-review-swatch-chip-as-line-2026-12-23 &&  — never read or measure code in /home/viktoria/src/taskboard. Check git rev-parse --abbrev-ref HEAD and git status --short before you touch anything.

BEGIN BY REBASING ONTO MAIN: git fetch origin --prune; git rebase origin/main (drop already-merged duplicates if any; resolve only real conflicts); push --force-with-lease if the rebase rewrote history. A rebase replay skips the pre-commit hook (docs/agent_dispatch.org §2 #1796): re-run scripts/memory-gate.sh --preflight cargo fmt --all -- --check and python3 -B scripts/layout_review.py --self-test at the rewritten tip before reviewing.

REVIEW the full branch diff versus the post-rebase base (git diff origin/main...HEAD) against the plan's acceptance criteria:
1. Diff shape: EXACTLY scripts/layout_review.py — two constants in the T1 tier-2 block, one is_chip_solid helper before classify_glyphs, one filter statement in panel_glyphs' emit loop, one filter in detect_t1's merge, two pins + fixtures at the end of self_test. Any other path is a finding. git diff origin/main...HEAD -- crates/taskboard-ui-slint/tests/ must be empty (golden ledger, plan §8).
2. The pins must not have been weakened: the chip-row pin asserts NO T1 finding AND len(lines) == 5 (the filler lines intact); the anti-pin asserts the 33x33 ring+digit line survives the exemption with all three members intact (sorted members equal to the constructed rects; it asserts NO finding — the em branch is the estimator's surface, #2265). Their labels and fixtures match plan §5 verbatim (modulo recorded, reasoned adjustments).
3. The predicate is the two-part measured signature (min-side >= CHIP_MIN_SIDE_LOGICAL x scale AND bbox fill >= CHIP_SOLID_FILL, measured against the discovering mask — local inside panel_glyphs, global in detect_t1); the constants are evidence-commented with the corpus census (the calibrated-constants law: no per-finding magic numbers, no "current behaviour" pins, no per-surface carve-outs).
4. Re-run the §7 corpus battery yourself in BOTH modes: exactly the 16 T1 fix-later rows removed (plan §1.2's list), zero additions, every other finding byte-identical, the habit-history-1.0-1000 T1 (883,202) and Q1 (881,200) rows surviving byte-identical, the four §1.3 residue rows surviving, two consecutive runs byte-identical (cmp). Quote totals with the commit measured at. A delta beyond that is a BLOCKER: diagnose, do not re-baseline expectations.
5. The habit-history survival is the chunk's bite boundary — verify the anti-pin is present AND the corpus rows survive; this is the invariant that could silently break if the exemption were widened.
6. Single-revert bite-proofs hold: reverting the filter hunks re-reddens the chip-row pin (plan §5 RED run); no single revert re-reddens the anti-pin except widening the exemption past its bite boundary — dropping the fill floor alone re-reddens exactly it (measured on a 654c96710 scratch: 106 PASS / 1 FAIL); lowering the min-side floor below 9 re-reddens it with the broader suite (measured at floor 9.0: 90 PASS / 17 FAIL); any floor ≥ 10 keeps it green (plan §5).
7. If #2265 has landed first, verify the removal set is unchanged (matched by golden+region) and the four residue rows are still present before and after.

CODE-QUALITY MANDATE (stage 3, every chunk): beyond functional review, evaluate (a) code quality: naming, comment discipline (comments state constraints, not narration), idiomatic use of the existing analyzer idioms, no dead code or speculative generality, test quality per AGENTS §5; (b) the Single Responsibility Principle: the exemption stays inside discovery's single job (it must not reach into sampling, grading, or reporting); (c) a single level of abstraction per function body: is_chip_solid reads as one predicate over the discovering mask; the call sites read as named operations, not mixed-level blobs. Findings are fixed on the branch like any other finding.

GATES (Python-only chunk): the pre-commit hook (automatic), scripts/memory-gate.sh --preflight cargo fmt --all -- --check, python3 -m py_compile scripts/layout_review.py, python3 -B scripts/layout_review.py --self-test (exit 0, 107 passes), the §7 corpus battery both modes. NOT yours: the coverage trio, cargo mutants (never — mutations only in dedicated mutation work, operator ruling 2026-12-16), nextest, the dupscan (.rs-only; replaced by py_compile + self-test + byte-identity per plan §6).

Fix every finding on the branch by amending the single fix(layout-review) commit (no duplicate-subject fixups; every commit lands on main verbatim and must stand alone).

SHIP (your scope ends at PR-open): push the branch (git push --force-with-lease origin test/layout-review-swatch-chip-as-line-2026-12-23), open the PR to main with gh: title fix(layout-review): exempt chip-solid blocks from T1 glyph candidacy (#2281); body Closes #2281 (the ONLY close-keyword line) plus related-not-closed: #2209, #2265, #2208, #1912/#2268 (the landed predecessors). Do NOT watch CI — the dispatcher owns gh pr checks --watch, the mergeStateStatus CLEAN verification, teardown, and at-merge closures. main is branch-protected; never merge.

LONG-COMMAND DISCIPLINE (binding, verbatim): a subagent is killed after ~600s without observable activity — any command expected over ~5 minutes runs backgrounded with short interleaved polls and useful work between polls; commit all landed work BEFORE any wait. Gate-lock contention: never block — commit, report "gate deferred: lock held by <holder>", end the stage. Every cargo invocation routes through scripts/memory-gate.sh (preflight for the fmt check). Before committing: grep MemAvailable /proc/meminfo >= 16000000 kB.

BACKGROUND HYGIENE (binding): stop only background commands YOU started, by the task id or PID your own tool call returned; never kill by a command pattern — the dispatcher's tbdisp-* landing chains and other agents' commands run on this box.

BACKLOG (standing authorization): out-of-scope findings become backlog: issues (search first; full label set at filing; existing labels only). Report the numbers.

Teardown is the DISPATCHER's, not yours — do not remove the worktree.

Report: verdict, findings (functional + mandate), what you fixed, PR URL, and the re-run evidence (self-test counts, corpus identity numbers per mode).
```

## 15. Mutation hand-off note (a note only — no stage-2/3 duty)

For a future dedicated mutation-testing chunk (never stage 2/3;
operator ruling 2026-12-16): the natural targets are the two
constants and the two comparisons inside `is_chip_solid` (the
min-side floor, the fill floor, the `min(w, h)` selection, the bbox
mean) plus the two call sites (dropping a call site is a removal
mutant each pin/corpus row kills differently — the panel_glyphs site
is killed by the labels-form corpus rows, the detect_t1 site by the
board-0.5/review-ledger/today-habits rows). Expected killers: the
chip-row pin kills weakening mutants of both floors; the anti-pin
plus the corpus identity battery kill widening mutants (dropping the
fill floor fires on the streak ring; the identity diff catches any
corpus-level widening). Scoped spelling per docs/testing_strategy.org
§13 (#1739): pair `--file scripts/layout_review.py` with an
unanchored `--re 'chip_solid|CHIP_'`, via `scripts/mutants-gate.sh`.

## 16. Needs a ruling

Nothing needs a ruling. Every decision above either follows a recorded
one (the dispatcher's recorded sequencing — #2268, then #2209, then
#2281; #2209's recorded D1/D6 boundary that reserves the discovery-stage
exemption for this chunk; #2265's recorded D8 hand-off, whose premise
error is measured and reported, not decided) or is an implementation
detail governed by the calibrated-constants law with corpus-measured
evidence (the two constants, the two discovery sites, the shared
helper), and the merge class (ON GREEN) matches the predecessor PRs'
recorded class. The one evaluated alternative — scoping the exemption
to the labels-form panel-pass rows only and leaving the 8 top-level
chip-solid rows for a follow-up — is recorded with its rejection reason
in §3 D5; it is a calibration-scope question the constants law decides,
not an operator ruling. No question here reverses a recorded decision
or changes a tool policy.

This chunk changes nothing a user of the app can see: it edits an
advisory offline analysis script; the only observable difference is
sixteen false fix-later rows disappearing from the analyzer's findings
output and no golden, sidecar, product, or CI-policy byte moving.

## Completion bookkeeping

- At merge, the dispatcher closes #2281 (`Closes #2281` in the PR
  body — the only close-keyword line) and repoints the branch-copy
  references on the issue at main.
- Stays open, untouched: #2265 (em estimator — its 4 residue rows
  stay, with the measured corrections recorded on both issues), #2208
  (chip-scale solids inside modals — its habit-history rows are this
  chunk's anti-target), #2206 (unscrimmed card-fill blindness) and the
  hollow-shape/fragment FP classes noted on #2281 (no calibrated
  predicate yet — future work, not scheduled here).
