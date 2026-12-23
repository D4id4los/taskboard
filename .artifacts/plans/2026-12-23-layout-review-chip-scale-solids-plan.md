# [Plan] layout_review.py chip-scale second pass inside modal solids — chunk #2208 (issue #2208)

- **Date**: 2026-12-23
- **Kind**: chunk plan — three-stage agent execution (planning →
  implementation → review) for the single chunk of issue `#2208`: teach the
  layout analyzer's panel second pass a chip-scale tier (and admit the one
  mixed container the solidity gate blocks) so chip-scale swallowed text
  inside modal dialogs is discovered and judged. No code in this commit.
- **Origin**: issue #2208 (with its comments — the dispatcher's sequencing
  note and the #2209 planner's measured Q1 instance); PR #2268's landed
  panel pass (`534ef4988`, now on `origin/main`); the #1912 evidence report
  §3/§8 and plan §12 (`.artifacts/reports/2026-12-22-layout-review-modal-mask-report.md`,
  `.artifacts/plans/2026-12-22-layout-review-modal-mask-plan.md`); sibling
  boundaries #2209 (swatch-ink sampler guard), #2265 (T1 em estimator),
  #2281 (T1 chip-solid exemption); the calibrated-constants law
  (`scripts/layout_review.py:74-81`).
- **Status**: READY — gated on **#2209, #2265 and #2281's chunks landing
  first** (four chunks edit `scripts/layout_review.py`; they land one at a
  time per the dispatcher's recorded order). Stage 2 begins by re-proving
  the premise on the landed main (§5 step 0) — every corpus total and line
  number below is measured at `534ef4988` and MOVES when the siblings land.

## 1. Verdict (measured)

Every claim of issue #2208 was re-measured 2026-12-23 on this lane's base
`origin/main` @ `534ef4988` (the landed #2268 panel pass; corpus oracle
baseline: 3188 findings `--geometry`, 2613 flag-less — A1 1207, A2 708,
T1 596, M1 17, C1 22, Q1 4, I1 59, G1 24, G2 549, G3 2; matches #2209's
plan P3 verbatim). The issue's direction was right; **the measured
mechanism is different from the one the issue assumed** (it was written
before #2268 landed), and the fix that falls out of the measurement is
smaller and more precise than "lower the long-side floor":

1. **The habit-history day-cell digits are real and still blind — but they
   are not "dropped components below the 150-logical floor".** The calendar
   dialog on `habit-history-1.0-1000` is ONE component (12,245)-(987,555)
   976x311, bboxfill 0.585, whose modal fill (38,42,53) covers only **0.490
   of its masked pixels** — just under `PANEL_SOLID_FRACTION = 0.5`
   (`scripts/layout_review.py:1005`, applied at `:1069`). The landed panel
   pass therefore rejects the dialog and the day cells never even emerge as
   components at any frame level. Measured coverage (the #1912 §3/§8
   oracle): 33/69 committed `RoleText` rows covered, 36 blind — the 30
   day-cell digit rows (74x14 each) plus `November 2026`, `Adherence 1/1`,
   `Best streak`, `12m 0s` and three small rows.
2. **The "small labelled buttons below the floor" class is already
   covered.** `settings-account-cascade-overlay-1.0-1000`'s 61x14 row
   (702,443) is a top-level solid (bboxfill 0.995, solidity 0.613) whose
   label strokes are discovered through the dialog panel's own
   re-threshold — the row's fill equals the panel fill (38,42,53), so the
   panel's local mask separates the strokes; a top-level chip frame over
   the same component re-thresholds to the same five glyph boxes and the
   dedup drops them (measured: byte-identical corpus). The
   `focus-overlay` inner field (89x24, fill (29,32,40)) likewise: its
   strokes are top-level visible (the field fill sits within CONTENT_FLOOR
   of the scrim), already inspected. No remaining blind chip-scale class
   exists corpus-wide outside habit-history's calendar.
3. **The measured FP family does not need the long-side floor.** The
   scrimmed view-switcher chip 117x48 — the component family behind #1912's
   chrome-chip fill-vs-fill FPs — measures bboxfill 0.181-0.193 on every
   scrimmed golden (measured on all 20), so `PANEL_MIN_BBOX_FILL = 0.5`
   excludes it independently of `PANEL_MIN_SIDE_LOGICAL`. The long-side
   floor stays exactly as landed; nothing in this chunk touches it.
4. **The real structural predicate the issue asked for is measured, and it
   is not a threshold — it is a pixel-set restriction.** A naive chip tier
   that re-thresholds a component's whole bbox against its dominant fill
   INVERTS the fill wherever the bbox contains parent-background gaps: on a
   constructed sparse row (dots + connectors, bboxfill 0.73) the gaps
   become "content" and produced 8 junk T1 rows (measured, §5). Restricting
   the re-threshold to the component's OWN masked pixels (`& parent-local
   mask`) makes that junk class impossible by construction — "chip whose
   fill carries a label" (own pixels deviate from the fill → candidates)
   vs "chip whose fill is the content" (own pixels ≈ fill → zero
   candidates) — and costs zero on the corpus (measured: byte-identical
   delta with and without the restriction).
5. **The fix is two calibrated changes, measured end-to-end** (reference
   implementation §4, prototype measured): admit mixed containers at
   `PANEL_SOLID_FRACTION = 0.45` (the corpus's only bboxfill-passing
   panel-scale frame below 0.5 is habit-history's dialog at 0.490; the only
   frame below 0.45 — the scrimmed main-view union 1000x737 at solid 0.428
   — fails bboxfill 0.276 independently and stays out), plus the nested
   chip-scale tier with the own-pixels rule and publish-iff-candidates.
   Corpus delta: **exactly +2 T1 rows on `habit-history-1.0-1000` (grade
   fix-later), zero removals, zero non-modal changes, Q1 unchanged (4), in
   both modes**; coverage 33/69 → **69/69** on habit-history, every other
   sidecarred modal golden byte-identical. The +2 rows are the day-review
   strip's dark inner chips (26x33, em ≈ 47.1) — members of #2281's
   chip-as-line family (min-side 26 ≥ its 24, fill ~0.93 ≥ 0.875), which
   #2281's exemption is expected to absorb once it lands (commented there);
   stage 2 re-derives whether the landed main yields +2 or +0.

## 2. Premises (measured, with citations)

All line numbers refer to `origin/main` @ `534ef4988` (this lane's base).
Everything is re-measured at stage 2 (§5 step 0).

- P1 — Corpus oracle (binding spelling): `python3 -B scripts/layout_review.py
  crates/taskboard-ui-slint/tests/goldens --geometry` (and the flag-less
  twin). Advisory-first: the tool REPORTS, never gates (module docstring
  `:3-11`); exit 0 regardless of findings.
- P2 — Baseline at `534ef4988`: 3188 `--geometry` / 2613 flag-less; Q1: 4
  (one habit-history streak-cell row + three labels-form-open-light
  swatch rows, removed by #2209's guard when it lands).
- P3 — The panel second pass: `panel_glyphs` `:1008-1087`; the scrim gate
  `:1034-1037` (identity backbone, #1912 D1); the admission list `:1042-1051`
  (dropped-for-size AND panel-scale ≥ 150 logical AND bboxfill ≥ 0.5); the
  frame body's solidity gate `:1069` (`PANEL_SOLID_FRACTION`, comment
  `:1000-1005`); the bbox re-threshold `:1072` (FULL bbox — the inversion
  risk §1.4 measured); publication `:1073` (unconditional); recursion
  `:1080-1086` (panel-scale only, `PANEL_PASS_DEPTH = 3` `:980`); dedup
  `:1053` (top-level glyph set).
- P4 — `analyze_golden` `:1776-1799` and the self-test's `findings_of`
  `:2267-2283` both call `panel_glyphs` — the fix flows through BOTH with
  no wiring change (unlike #1912, which added a parameter).
- P5 — The habit-history dialog: top-level component (12,245)-(987,555)
  976x311, bboxfill 0.585, solid 0.490, fill (38,42,53); the only
  bboxfill-passing panel-scale frame in the solid band [0.45, 0.50) across
  all 20 scrimmed modal goldens (measured census, §7). Its local re-threshold
  yields 51 components: 20 direct glyph candidates, **30 chip-scale solids
  (74x36, bboxfill 0.998-0.999)** — the calendar cells (cell row + streak
  square merged), digits swallowed inside.
- P6 — Coverage oracle (the #1912 §3/§8 instrument): a committed sidecar
  `type = "RoleText"` row is COVERED when any discovered T1 line box
  (padded ±2 px, `Q1_BOX_PAD_PX = 2` `:186`) overlaps the row rect.
  habit-history: 33/69 before, **69/69 after** the prototype; every other
  sidecarred modal golden byte-identical (23/25, 26/26, 26/26, 26/31,
  28/29, 30/30, 30/30, 30/32, 33/33, 33/33 — measured unchanged).
- P7 — Q1's own gates unchanged: `Q1_MIN_LINE_COMPONENTS = 2` `:221`
  (applied `:1256`) skips the 22 single-component digit lines (9
  multi-component digit lines are judged — all compliant; the corpus Q1
  count stays 4). Planner-measured sub-floor instances among the skipped
  singles: 1.24:1 at (495,352), 1.44:1 at (650,315), 4.17:1 at (263,312)
  (ink/bg in the issue body) — filed as **#2310** (a different calibration;
  this chunk does NOT widen the gate).
- P8 — Sibling seams (deliberately NOT this chunk): #2209 owns
  `_eval_q1_line` + the `SWATCH_*` constants (Q1 block); #2265 owns the T1
  em estimator (`EM_FRACTION`/topology); #2281 owns the chip-solid
  exemption at the T1 glyph-classification stage
  (`CHIP_MIN_SIDE_LOGICAL = 24.0`, bbox fill ≥ 0.875). Disjoint hunks;
  positional conflicts resolve by keeping both self_test pin blocks.
- P9 — The digit lines' em measures 11.4 logical (cap-band topology) →
  on-rung 12 → no T1 findings from the digits themselves; #2265's
  topology-aware estimator keeps the cap-band divisor (0.70) — re-verified
  at stage 2.
- P10 — The corpus's scrimmed-modal set is exactly the 20 goldens of the
  #1912 report §2 (re-derived from the corner-colour predicates; unchanged
  by the siblings).

## 3. Decisions (each with its reason)

- D1 — **The long-side floor `PANEL_MIN_SIDE_LOGICAL = 150` stays
  untouched.** Reason: measured — the FP family it was blamed for is
  excluded by `PANEL_MIN_BBOX_FILL = 0.5` alone (§1.3), and the actual
  blocker of the issue's class is the solidity gate (§1.1). The issue's
  "lower/replace the long-side floor" direction is satisfied by the
  measurement: the floor is replaced as the load-bearing guard by
  bboxfill+solidity+the own-pixels rule, and it remains as the
  panel-tier bound.
- D2 — **`PANEL_SOLID_FRACTION = 0.5 → 0.45`, comment rewritten with the
  measured provenance.** Reason: the corpus's bboxfill-passing panel-scale
  frames measure solid 0.56-1.00 (admitted today) plus exactly ONE mixed
  container at 0.490 (the habit-history calendar dialog — the issue's own
  headline golden); the only frame below 0.45 (the scrimmed main-view
  union, 1000x737 at 0.428) fails bboxfill (0.276) independently. 0.45
  admits the measured target with margin on both sides (0.428 blocked, 0.490
  admitted, 0.56 lowest already-admitted) and never per-finding. The
  constant is corpus-calibrated, evidence-commented, x-scale-free (a
  fraction, like its predecessor).
- D3 — **The chip tier is nested-only: it fires on components discovered
  INSIDE a re-thresholded frame, never at top level.** Reason: measured —
  top-level chip frames add zero glyphs/coverage corpus-wide (the cascade
  row is deduped; the scrollbar thumb re-thresholds to nothing), while the
  issue's classes all live inside frames. Nested-only keeps today's
  behaviour for every top-level chip-scale component on a scrimmed canvas
  (the view-switcher included) — the narrower FP surface at zero measured
  cost.
- D4 — **Chip frames re-threshold ONLY the component's own masked pixels
  (`& parent-local mask`), not the full bbox.** Reason: the measured
  inversion FP (§1.4, §5): a full-bbox re-threshold marks parent-background
  gaps as content (8 junk T1 rows on the constructed sparse row). The
  own-pixels rule is the issue's predicate, made structural: candidates can
  only come from the component's own pixels deviating from its own fill —
  swallowed content — never from background showing through. Measured
  corpus cost: zero (byte-identical delta with and without).
- D5 — **Chip frames publish iff they discovered ≥ 1 glyph candidate;
  panel frames keep the landed unconditional publication.** Reason: a
  chip whose re-threshold yields nothing is "fill is the content" —
  publishing would erase it from the Q1 sampling mask and shift
  neighbouring lines' background sampling without discovering anything.
  Measured moot on today's corpus (both publication modes byte-identical),
  kept as defense-in-depth at zero cost. (Panel frames stay unconditional:
  their landed identity is byte-exact — §7.)
- D6 — **Depth stays `PANEL_PASS_DEPTH = 3`.** Reason: measured — the cells
  sit at level 1 under the dialog frame (pushed from a level-0 frame,
  processed at level 1); nothing corpus-wide nests deeper. No new depth
  constant.
- D7 — **No wiring change.** `analyze_golden` and `findings_of` call
  `panel_glyphs` (P4); the tier rides inside it. One file, one behaviour,
  three edit regions (§4).
- D8 — **The +2 T1 fix-later rows ship classified** (if #2281's exemption
  has not already absorbed them on the landed main). Reason: the same
  shape as #1912 decision 11 — the tool is advisory, the family is
  classified in the evidence, and #2281 owns the predicate that removes
  the class. This EXTENDS decision 11's recorded posture to two new rows;
  it does not reverse it (§15).
- D9 — **Q1's `Q1_MIN_LINE_COMPONENTS` gate is NOT widened.** Reason: the
  22 single-component digit lines it skips include measured sub-floor text
  (1.24:1 — P7), but widening the gate re-judges every single-speck line
  corpus-wide — a different calibration with a different blast radius,
  filed as **#2310**. This chunk's scope is the discovery blindness;
  recording the residual honestly is part of the plan (§11).

## 4. Allowed diff (the exact file set — nothing else)

One file:

```
scripts/layout_review.py
```

Three regions (base-tree coordinates; **re-measure every coordinate on the
landed main at stage 2** — #2209/#2265/#2281 move the neighbourhood):

| # | region (base coordinates) | edit | sibling overlap |
|---|---|---|---|
| R1 | `PANEL_SOLID_FRACTION` constant + comment `:1000-1005` | value 0.5 → 0.45; comment rewritten with the measured provenance (§3 D2) | none (the panel constants block; #2209's SWATCH constants live in the Q1 block, #2265's EM constants above) |
| R2 | `panel_glyphs` `:1008-1087` | the chip tier (reference implementation below): the frame tuple gains `is_chip`; chip frames re-threshold own pixels and publish iff candidates; the recursion block gains the chip-tier elif | #2281's exemption sits at the T1 classification stage (detect_t1/classify_glyphs), NOT inside panel_glyphs — disjoint; re-check at stage 2 |
| R3 | `self_test()` — new pins appended immediately after the `# --- end Modal-panel discovery (#1912) ---` block (ends `:2662`), as one marked `# --- Chip-scale second pass (#2208) ---` section | two pins + their two fixture builders (§5) | all three siblings add self_test pins; resolve positionally, never delete/weaken a sibling pin |

Forbidden edits: `_eval_q1_line` and the Q1 constants (#2209), the em
estimator and `EM_FRACTION` (#2265), the T1 classification stage and
`classify_glyphs` (#2281), every existing pin, `PANEL_MIN_SIDE_LOGICAL`,
`PANEL_MIN_BBOX_FILL`, `PANEL_PASS_DEPTH`, any `.rs` file, anything under
`crates/`, `scripts/mutation-accepted.txt`, CI wiring.

### R1 — the constant (reference text, verbatim)

```python
# A dropped component re-thresholds against its interior fill only when the
# fill is genuinely SOLID: the modal colour of the component's own masked
# pixels must cover at least this fraction. #2208 lowered 0.5 → 0.45 on a
# measured corpus basis (2026-12-23, 117-golden corpus at 534ef4988): among
# bboxfill-passing panel-scale frames, admitted solids measure 0.56-1.00 and
# the ONLY frame below 0.5 is habit-history's calendar dialog (976x311,
# solid 0.490 — the panel fill 49% + the day-cell chip fills 51%), whose
# mixed contents are precisely a container whose fill carries labelled
# chips. The only frame below 0.45 (the scrimmed main-view union 1000x737,
# solid 0.428) fails PANEL_MIN_BBOX_FILL (0.276) independently and stays
# out. Calibration note, never widened per finding.
PANEL_SOLID_FRACTION = 0.45
```

### R2 — the tier (reference implementation, measured end-to-end —
prototype corpus-verified at §7; stage 2 applies it verbatim; naming may
be adjusted, semantics may not without re-running the whole §5 protocol)

```python
def panel_glyphs(
    mask: np.ndarray,
    rgb: np.ndarray,
    scale: float,
    components: list[tuple[int, int, int, int]],
) -> tuple[list[tuple[int, int, int, int]], np.ndarray]:
    # ... docstring: keep the landed text, append one paragraph:
    # "Chip-scale second pass (#2208): inside every re-thresholded frame,
    # components the frame's local mask yields that classify_glyphs drops
    # for size while sitting BELOW the panel floor (PANEL_MIN_SIDE_LOGICAL)
    # — chip-scale solids whose fill carries a label — re-threshold ONCE
    # against their own dominant fill, restricted to their OWN masked
    # pixels (a full-bbox re-threshold would invert the fill wherever the
    # bbox contains parent-background gaps — measured 8-junk-T1 FP on a
    # constructed sparse row) — and publish only when they discovered
    # candidates. Chip frames never recurse into panel frames (a chip is
    # below the panel floor, so nothing inside it can be panel-scale)."
    gbg_t = tuple(int(v) for v in corner_background(rgb))
    dark_scrim_canvas, light_scrim_canvas = canvas_scrim_flags(gbg_t)
    if not (dark_scrim_canvas or light_scrim_canvas):
        return [], mask  # unscrimmed canvas: exactly today's behaviour

    def panel_scale(x0: int, y0: int, x1: int, y1: int) -> bool:
        return max(x1 - x0 + 1, y1 - y0 + 1) >= PANEL_MIN_SIDE_LOGICAL * scale

    dropped = [
        c
        for c in components
        if (
            (c[2] - c[0] + 1) > GLYPH_MAX_WIDTH_LOGICAL * scale
            or (c[3] - c[1] + 1) > GLYPH_MAX_HEIGHT_LOGICAL * scale
        )
        and panel_scale(*c)
        and mask[c[1] : c[3] + 1, c[0] : c[2] + 1].mean() >= PANEL_MIN_BBOX_FILL
    ]
    out: list[tuple[int, int, int, int]] = []
    seen: set[tuple[int, int, int, int]] = set(classify_glyphs(components, scale))
    published = mask.copy()
    # Each frame: (mask, rgb, box-in-mask-coords, origin-of-mask-in-global,
    # nesting level, is_chip). is_chip frames are the #2208 tier.
    stack = [(mask, rgb, box, 0, 0, 0, False) for box in dropped]
    while stack:
        m, im, (x0, y0, x1, y1), ox, oy, lvl, is_chip = stack.pop()
        sub_m = m[y0 : y1 + 1, x0 : x1 + 1]
        sub = im[y0 : y1 + 1, x0 : x1 + 1]
        if sub_m.mean() < PANEL_MIN_BBOX_FILL:
            continue  # not a solid sheet (nested frames re-check)
        px = sub[sub_m]
        if px.size == 0:
            continue
        vals, cnts = np.unique(px, axis=0, return_counts=True)
        top = int(np.argmax(cnts))
        if int(cnts[top]) < PANEL_SOLID_FRACTION * px.shape[0]:
            continue  # no dominant interior fill to extract
        fill = vals[top].astype(np.int16)
        if is_chip:
            # Own pixels only (#2208): the re-threshold judges the
            # component's own masked pixels against the component's own
            # fill — never the parent background showing through the bbox
            # gaps (a full-bbox re-threshold inverts the fill there and
            # manufactures junk glyph candidates, measured).
            local = (np.abs(sub - fill).max(axis=2) > CONTENT_FLOOR) & sub_m
        else:
            local = np.abs(sub - fill).max(axis=2) > CONTENT_FLOOR
        frame_cands: list[tuple[int, int, int, int]] = []
        for gx0, gy0, gx1, gy1 in classify_glyphs(connected_components(local), scale):
            g = (gx0 + x0 + ox, gy0 + y0 + oy, gx1 + x0 + ox, gy1 + y0 + oy)
            if g not in seen:
                seen.add(g)
                frame_cands.append(g)
        out.extend(frame_cands)
        if frame_cands or not is_chip:
            # Publish iff the frame discovered something (#2208): a chip
            # whose fill IS the content (zero candidates) must not be
            # erased from the Q1 sampling mask. Panel frames keep the
            # landed unconditional publication (byte-identical identity).
            published[y0 + oy : y1 + oy + 1, x0 + ox : x1 + ox + 1] = local
        if lvl + 1 < PANEL_PASS_DEPTH:
            for bx0, by0, bx1, by1 in connected_components(local):
                big = (bx1 - bx0 + 1) > GLYPH_MAX_WIDTH_LOGICAL * scale or (
                    by1 - by0 + 1
                ) > GLYPH_MAX_HEIGHT_LOGICAL * scale
                if not big:
                    continue
                if panel_scale(bx0, by0, bx1, by1) and not is_chip:
                    stack.append(
                        (local, sub, (bx0, by0, bx1, by1), ox + x0, oy + y0, lvl + 1, False)
                    )
                elif local[by0 : by1 + 1, bx0 : bx1 + 1].mean() >= PANEL_MIN_BBOX_FILL:
                    # The chip tier (#2208): chip-scale solids below the
                    # panel floor, admitted only when they fill their bbox
                    # in the parent's local mask (the same gate the panel
                    # tier applies), re-threshold once as leaf frames.
                    stack.append(
                        (local, sub, (bx0, by0, bx1, by1), ox + x0, oy + y0, lvl + 1, True)
                    )
    return out, published
```

(Stage 2 may lift the two inline comments into the function docstring per
house comment discipline — the semantics, the gate order and the
publication rule may not change.)

### R3 — the two pins (the plan names the tests; AGENTS §5)

Measured RED/GREEN in §5. Fixtures in the house constructed-case style
(`_canvas`/`_rect`/`findings_of`), assertions structural only:

1. **Pin 1 — `Q1 chip-scale label inside a mixed calendar dialog → exactly one fix-now finding`.**
   The habit-history calendar shape, constructed: scrimmed canvas
   (19,21,28) 560x280; dialog rect (10,10)-(549,269) fill (38,42,53); a
   5x5 grid of 74x40 solid cell chips (fills cycling
   (77,59,67)/(63,103,82)/(76,79,90)/(52,76,69), 78x44 pitch from (20,20))
   so the dialog's solidity lands at **0.473** (measured — below the landed
   0.5, above the new 0.45); the last chip carries a two-glyph label, ink
   (135,135,145) on the chip fill, glyph rects (348,210)-(359,223) and
   (364,210)-(375,223) (4-px gap ≤ LINE_X_GAP_LOGICAL so the line is
   multi-component and Q1 judges it). Assertion: exactly one Q1 finding,
   region (346,208) 32x18 (± the label position), grade fix-now. RED on the
   landed tree: zero findings (the dialog is rejected at 0.473 < 0.5 → the
   chips never emerge → the label strokes stay swallowed). Bites: reverting
   R1 alone OR removing the chip-tier elif alone re-reddens it (both
   measured RED states, §5).
2. **Pin 2 (anti-pin) — `Q1 sparse chip row inside a panel (view-switcher shape) → no finding`.**
   The measured FP mechanism, constructed: the same scrimmed dialog, a
   sparse chip-scale row (five 12x12 dots connected by 2-px connectors,
   fill (122,162,247), bbox (30,60)-(105,71), bboxfill 0.726) plus a solid
   neighbour chip (150,56)-(189,75) fill (200,80,80). With the fix: zero
   findings (the row's own pixels are its fill → zero candidates → no
   publication → no lines). The bite: replacing the own-pixels conjunction
   with a full-bbox re-threshold manufactures 8 junk T1 rows (em ≈ 7.1,
   measured) — the anti-pin reddens exactly on that revert and on any
   widening that drops the bboxfill admission.

Both pins live inside `self_test()` through `findings_of` (which inherits
the fix via `panel_glyphs` — P4, no mirror edit needed).

## 5. Proof protocol (RED first; exact commands; bite-proofs)

**Order matters: RED runs on a tree where the pipeline is un-edited.**
Stage 2 applies R3 (pins) FIRST alone, captures RED, then applies R1-R2
and captures GREEN. Both outputs go verbatim into the commit body. No
commit lands red.

0. **Premise re-proof on the landed main (stage 2's FIRST action).** The
   siblings (#2209/#2265/#2281) change the baseline and possibly absorb the
   +2 T1 rows (§1.5). Re-run, on the then-current tree: (a) the corpus
   baseline both modes; (b) the solid-band census — the corpus's
   bboxfill-passing panel-scale frames below 0.5 must be exactly
   habit-history's dialog (a scratch census script under `/var/tmp`, the
   probe quoted in §7); (c) the coverage oracle — habit-history 33/69 (or
   the landed-main equivalent). If the census shows MORE frames in the band
   (a sibling's change admitting mixed containers first) or the dialog
   already admitted (its solidity re-classified), STOP and report — the
   plan's premise needs a stage-1 revision, not a silent adjustment.
1. **RED** — pins only, pipeline untouched:
   ```
   cd <worktree> && python3 -B scripts/layout_review.py --self-test; echo exit=$?
   ```
   Expected (measured on the base tree): exit **1**; exactly the two
   `#2208` labels FAIL — pin 1 (zero findings where the fix yields one
   fix-now) and pin 2 only if a sibling changed the panel pass's
   discovered set (measured on the base tree: pin 2 is GREEN in both
   states — it is an anti-pin; its RED state is the §5 bite experiment,
   not the landed tree) — with all existing pins PASS. If pin 2 REDs on
   the landed tree, STOP and diagnose (a sibling's landed change moved the
   panel pass; re-prove the premise before touching anything).
2. **GREEN** — R1-R3 applied:
   ```
   python3 -B scripts/layout_review.py --self-test; echo exit=$?
   ```
   Expected: exit **0**, **101 PASS / 0 FAIL** at `534ef4988` (99 existing
   pins + 2; re-count on the landed main — siblings add pins).
3. **Corpus before** (un-edited tree): the two oracle runs with `--out`
   under `/var/tmp/tbdisp-2208/` (both modes). At `534ef4988`: 3188
   `--geometry` / 2613 flag-less (P2).
4. **Corpus after** (R1-R3 applied): 3190 / 2615 at `534ef4988` — the only
   changed golden `habit-history-1.0-1000`, +2 T1 fix-later (403,253) and
   (571,253) 26x33, em ≈ 47.1; every other invariant identical; zero
   removals; identical in both modes. On the landed main the totals move
   (siblings) and the +2 may be absorbed by #2281's exemption (+0): the
   INVARIANT to assert is the shape — additive-only, one modal golden,
   T1/Q1-only delta — re-derived per §7's battery.
5. **Identity battery** (the #1912 §4.5 protocol, re-stated for this
   chunk): per golden, multiset-diff `(invariant, region, metric, grade)`;
   assert EVERY golden outside the modal list byte-identical (NON-MODAL
   changed: 0), zero removals anywhere, the delta only in T1/Q1, and the
   changed set ⊆ {habit-history-1.0-1000}. A moved finding outside a modal
   golden, or ANY removal, means the fix is reshaped — never weaken the
   proof.
6. **Coverage re-check** (the unblinding oracle): habit-history 33/69 →
   69/69 at `534ef4988`; every other sidecarred modal golden unchanged.
   Stage 2 re-derives with the throwaway probe (scratch under `/var/tmp`,
   never the repo) and reports the dispatch-time numbers.
7. **Determinism**: run step 4 twice per mode; `cmp` the two `--out`
   files — byte-identical (measured at `534ef4988`).
8. **Bite-proofs (measured):**
   - Reverting R1 (0.45 → 0.5) re-reddens pin 1 (the dialog is rejected
     again; coverage falls back to 33/69 — the corpus delta disappears).
   - Removing the chip-tier elif (keeping R1) re-reddens pin 1 as well
     (the dialog re-thresholds but the cells never do; the digits stay
     swallowed — the landed run's 0-findings state with the dialog
     admitted).
   - Replacing the own-pixels conjunction with the full-bbox re-threshold
     re-reddens pin 2 (8 junk T1 rows on the constructed sparse row) and
     re-inflates the corpus delta (measured on the prototype).
   - The corpus-level bite: reverting R1+R2 restores the baseline
     byte-identically (the fix is purely additive at the findings level).

## 6. Gates (a Python-only chunk)

No cargo beyond the format check and the pre-commit hook:

- Pre-commit hook (automatic on the commit; `.py`-only diffs take the
  docs-only clippy mode — no staged Rust paths, and this lane's target dir
  has never built, so the hook's clippy step skips per #2211;
  `.githooks/pre-commit`). Never `--no-verify`.
- `scripts/memory-gate.sh --preflight cargo fmt --all -- --check`
  (compiles nothing → preflight mode per AGENT-RULES.md).
- `python3 -m py_compile scripts/layout_review.py` — the Python syntax
  gate; clean exit required (the repo has NO python lint step — hooks and
  CI run no ruff/flake8/pylint; verified, not assumed).
- `python3 -B scripts/layout_review.py --self-test` — exit 0 (101 passes
  at `534ef4988`; re-count on the landed main).
- The corpus oracle + identity battery + coverage oracle (§5, §7), both
  modes.
- The full workspace suite, the coverage trio, clippy, cargo deny: NOT this
  chunk's gates — no `.rs` byte changes, and CI runs them authoritatively
  on the PR. SonarCloud duplication: analyses `.rs` only — NOT APPLICABLE;
  its replacement here is `py_compile` + the self-test + the two-run
  byte-identity proof. No `dupscan.py` run required (staged diff has no
  new `.rs` lines).
- NO `cargo mutants` — mutations only in dedicated mutation work
  (operator ruling 2026-12-16); `scripts/mutation-accepted.txt` is never
  edited (§14 is a hand-off note only).

## 7. Corpus proof (measured at 534ef4988; stage 2 re-proves on the landed main)

Prototype = the §4 reference implementation, run as a monkeypatch over the
real `run()` (scratch probes under `/var/tmp/tbdisp-2208/`, never in the
tree). Commands (both modes, `--out` under `/var/tmp`):

```sh
python3 -B scripts/layout_review.py crates/taskboard-ui-slint/tests/goldens --geometry --out /var/tmp/tbdisp-2208/after-geom.toml
python3 -B scripts/layout_review.py crates/taskboard-ui-slint/tests/goldens --out /var/tmp/tbdisp-2208/after-pixel.toml
```

**Planner-measured delta (the prototype at `534ef4988`):**

| invariant | --geometry before → after | flag-less before → after |
|---|---|---|
| A1 | 1207 → 1207 | 1207 → 1207 |
| A2 | 708 → 708 | 708 → 708 |
| T1 | 596 → **598 (+2)** | 596 → **598 (+2)** |
| M1 | 17 → 17 | 17 → 17 |
| C1 | 22 → 22 | 22 → 22 |
| Q1 | 4 → 4 | 4 → 4 |
| I1 | 59 → 59 | 59 → 59 |
| G1/G2/G3 | 24/549/2 → 24/549/2 | — |
| **total** | **3188 → 3190** | **2613 → 2615** |

- Changed goldens: exactly **1** (`habit-history-1.0-1000`, a modal
  golden): +2 T1 fix-later, regions (403,253) and (571,253) 26x33,
  metric "text line height 33 px (2 components) → em ≈ 47.1 logical px;
  nearest ladder rung 30 px" — the day-review strip's dark inner chips,
  #2281's family (commented there 2026-12-23). ZERO removals, zero
  non-modal changes, identical in both modes (measured separately).
- **Classification of the +2**: analyzer FP of the chip-as-line family,
  graded fix-later (advisory noise, not a false fix-now row); expected to
  be absorbed by #2281's exemption once it lands (both chips inside its
  calibrated signature: min-side 26 ≥ 24, fill ~0.93 ≥ 0.875) — stage 2
  re-derives.
- **Coverage**: habit-history 33/69 → **69/69** (all 30 day-cell digit
  rows + `November 2026` + `Adherence 1/1` + `Best streak` + `12m 0s` +
  three small rows); all other sidecarred modal goldens byte-identical
  (P6 table). The digit lines: 31 calendar lines (9 multi-component —
  Q1-judged, all compliant, Q1 unchanged; 22 single-component — skipped by
  the landed `Q1_MIN_LINE_COMPONENTS` gate, P7 → **#2310**).
- **Determinism**: two consecutive runs byte-identical per mode (`cmp`,
  measured).
- **Solid-band census** (the R1 calibration): across all 20 scrimmed
  modal goldens, bboxfill-passing panel-scale frames measure solid
  0.56-1.00 except exactly ONE frame in [0.45, 0.50) — habit-history's
  dialog (0.490); the only frame below 0.45 (1000x737, 0.428) fails
  bboxfill (0.276). Stage 2 re-runs the census (scratch probe; the
  instrumented walk is the frame loop of §4 R2 with per-frame stats).

## 8. Golden ledger

**Expectation: EMPTY — no golden, sidecar, or manifest byte moves.** The
analyzer only READS the goldens (`run()` opens the PNGs and sidecars;
nothing writes into `crates/taskboard-ui-slint/tests/goldens/`), and the
allowed diff (§4) contains no golden paths. Named proofs:

- `git status --short` after the corpus runs shows only
  `scripts/layout_review.py` (the `--out` files live under `/var/tmp`).
- `git diff origin/main...HEAD -- crates/taskboard-ui-slint/tests/` is
  empty at stage 3 review.
- No named-element change → no `.geometry.toml` sidecar change → no
  golden-ledger entry. CI's Code Coverage job is unaffected in
  expectation (no `.rs` lines).

## 9. UX journey

**None — nothing a user of the app sees.** `scripts/layout_review.py` is
an advisory, offline analysis tool over the committed golden corpus; it
never gates, ships in no binary, and exposes no verb, badge, view, or
setting a human can perceive or act on (docs/ux_planning.org §1
no-surface-delta exemption — the same exemption the #1912/#2268/#2209
plans recorded for the same file). The observable change is confined to
the analyzer's findings output: 36 habit-history day-cell digit rows
become inspected (and measure compliant), and two classified fix-later
chip-as-line rows join the advisory report. `scripts/ux-coverage.sh` does
not apply.

## 10. Merge class

**ON GREEN.** Same class as PR #2268 and the #2209 plan: offline analyzer,
no user-visible surface, no golden bytes, no CI wiring change (the new
pins ride the existing `--self-test` CI step from `c6d0155ba`/#2176). If
CI's coverage job or any required check changes its gating for this file,
that is a tool-policy question for the operator, not a stage decision —
the plan defaults to ON GREEN and stage 3 stops on that point if it
arises. Stage 3 ends at PR-open; the dispatcher owns the CI watch,
`mergeStateStatus CLEAN` verification, teardown, and the at-merge issue
closures (`Closes #2208`).

## 11. Boundaries — what this chunk is NOT (so nobody re-derives it)

- Not #2209 (Q1 swatch-fill sampler guard): Q1 findings are byte-identical
  through this chunk; disjoint hunks (`_eval_q1_line` vs `panel_glyphs`).
- Not #2265 (T1 em estimator): the digit lines are cap-band topology
  (em 11.4, on-rung 12) — unchanged by the estimator; disjoint hunks.
- Not #2281 (chip-solid exemption): its predicate may absorb this chunk's
  +2 T1 rows once landed (commented there); disjoint hunks
  (classification stage vs discovery stage). Land order: siblings first.
- Not #2206 (unscrimmed card-fill blindness, needs-design): the scrim
  gate is untouched; this chunk changes nothing outside scrimmed canvases.
- Not #2310 (single-component Q1 lines): the measured sub-floor singles
  (1.24:1/1.44:1/4.17:1) stay unjudged by design — the gate is a separate
  calibration (§3 D9).
- Not the cascade-overlay buttons or the focus-overlay field: measured
  already-covered (§1.2) — no mechanism left to fix there.

**Ordering**: this chunk lands AFTER #2209, #2265 and #2281's chunks
(four writers of one file, one at a time). Stage 2's first action is the
§5 step-0 premise re-proof on the landed main.

## 12. Stage-2 prompt (paste-ready)

```text
You are the stage-2 IMPLEMENTATION agent for chunk #2208 ("layout_review.py chip-scale second pass inside modal solids", branch fix/layout-review-chip-scale-solids-2026-12-23) in the taskboard repo.

BINDING RULES (read first, in this order):
1. /var/tmp/tbdisp-verify/AGENT-RULES.md — the dispatcher's rules (law).
2. .artifacts/templates/stage-digests/implementer.md — your stage digest.
3. docs/agent_dispatch.org and AGENTS.md.
4. The stage-1 plan: .artifacts/plans/2026-12-23-layout-review-chip-scale-solids-plan.md (committed on your branch) — its §3 decisions, §4 allowed diff + reference implementation, §5 proof protocol and §7 corpus proof are binding; deviations need a recorded reason.
5. Issue #2208 WITH its comments: gh api repos/D4id4los/taskboard/issues/2208 and .../issues/2208/comments.

SEQUENCING GATE (your first action, before any work): the #2209 (swatch-ink sampler guard), #2265 (T1 em estimator) and #2281 (T1 chip-solid exemption) chunks must have landed on origin/main — four chunks edit scripts/layout_review.py and land one at a time. Verify: git fetch origin --prune, then check the landed state of each (gh pr list --repo D4id4los/taskboard --state merged --search "layout_review" and/or grep the landed tree for their seams: SWATCH_ constants / the topology estimator / CHIP_MIN_SIDE_LOGICAL). If any has NOT landed: STOP and report — do not implement against the wrong tree.

THEN re-prove the premise on the landed main (plan §5 step 0): the corpus baseline both modes, the solid-band census (exactly one bboxfill-passing panel-scale frame in [0.45, 0.50) — habit-history's calendar dialog), the coverage oracle (habit-history 33/69 or the landed equivalent), and whether #2281's exemption already absorbs the plan's +2 T1 rows. If the census shows more band frames or the dialog is already admitted: STOP and report — the premise needs a stage-1 revision.

THE CWD TRAP (binding): your shell resets its working directory on EVERY command — every command starts with: cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-layout-review-chip-scale-solids-2026-12-23 &&  — never read or measure code in /home/viktoria/src/taskboard (a main checkout whose local main is stale, and a DIFFERENT clone from this lane's). Check git rev-parse --abbrev-ref HEAD and git status --short before you touch anything. Your worktree and branch already exist (the stage-1 docs commit is landed on the branch). If the worktree is missing, recreate it anchored to THIS lane family's primary checkout: git -C /home/viktoria/nextcloud/viktoria/programming/taskboard worktree add /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-layout-review-chip-scale-solids-2026-12-23 fix/layout-review-chip-scale-solids-2026-12-23 — never git worktree add <path> main. Then run scripts/worktree-doctor.sh from that same primary checkout first (nonzero exit = a resource floor is breached: STOP and report).

IMPLEMENTATION (TDD, exactly per the plan):
1. git rebase onto the fetched origin/main (the branch carries only the stage-1 docs commit; replay is clean — the rebase dance: git fetch origin --prune; git rebase origin/main; resolve only real conflicts, keeping both sibling pin blocks positionally). A replay skips the pre-commit hook (docs/agent_dispatch.org §2 #1796): after the rebase re-run scripts/memory-gate.sh --preflight cargo fmt --all -- --check before working on.
2. RED: add the two pins + fixtures from plan §4 R3 to self_test() EXACTLY as specified, run python3 -B scripts/layout_review.py --self-test, and quote the failing output (expected: exactly the pin-1 #2208 label FAILs; exit 1; pin 2 is an anti-pin — green in both states; all existing pins pass).
3. GREEN: apply R1 (PANEL_SOLID_FRACTION 0.45 with the measured provenance comment) and R2 (the chip tier in panel_glyphs — the reference implementation verbatim; naming may be adjusted, semantics may not), run the self-test again: exit 0, all pins pass. Quote both runs for the commit body.
4. Corpus proof (plan §5/§7): the oracle in BOTH modes before (the pre-fix tree: a scratch copy of the pre-fix script under /var/tmp, never in the tree) and after, with --out under /var/tmp/tbdisp-2208/; the identity battery re-derived YOURSELF (assert: every golden outside the modal list byte-identical, zero removals, T1/Q1-only delta, changed set ⊆ {habit-history-1.0-1000}); the coverage re-check (habit-history → 69/69, all other sidecarred modals unchanged); two consecutive runs byte-identical per mode (cmp). Record totals with the commit measured at. On the landed main the +2 may be absorbed by #2281's exemption — the invariant is the SHAPE (additive-only, one modal golden), not the count.
5. Golden ledger (plan §8): git status --short must show only scripts/layout_review.py; git diff origin/main...HEAD -- crates/taskboard-ui-slint/tests/ must be empty.

GATES (Python-only chunk — no cargo beyond fmt and the hook):
- The pre-commit hook runs on your commit (a .py-only diff takes the docs-only clippy mode; this lane's target dir has never built so the clippy step skips per #2211). Never --no-verify.
- scripts/memory-gate.sh --preflight cargo fmt --all -- --check (preflight mode; compiles nothing).
- python3 -m py_compile scripts/layout_review.py — clean.
- python3 -B scripts/layout_review.py --self-test — exit 0, all pins.
- The §5/§7 corpus battery, both modes.
- NOT your gates: the coverage trio (never locally — CI's Code Coverage job is the oracle), cargo clippy, cargo deny, nextest, the SonarCloud dupscan (it analyses .rs only; your replacement is py_compile + the self-test + the byte-identity proof). NO cargo mutants (never — mutations only in dedicated mutation work, operator ruling 2026-12-16); never edit scripts/mutation-accepted.txt.

LONG-COMMAND DISCIPLINE (binding, verbatim): a subagent is killed after ~600s without observable activity — any command expected over ~5 minutes runs backgrounded with short interleaved polls and useful work between polls; commit all landed work BEFORE any wait. When the gate lock is contended and no other useful work remains, never block: commit all landed work, report "gate deferred: lock held by <holder>", and end the stage. Every cargo invocation routes through scripts/memory-gate.sh (preflight mode for the fmt check). Before committing: grep MemAvailable /proc/meminfo must be >= 16000000 kB.

RULES THAT BIND THE CODE: no text assertions (the pins assert structure: exactly one fix-now finding at the labelled chip / no finding on the sparse row); no per-finding tuning (PANEL_SOLID_FRACTION is corpus-calibrated with the measured provenance comment; PANEL_MIN_SIDE_LOGICAL, PANEL_MIN_BBOX_FILL, PANEL_PASS_DEPTH stay untouched); one behaviour, one test, lowest layer (the pins live in self_test — do not add golden-level duplicates); scratch never lands (probes and --out files live under /var/tmp); no SPDX header on layout_review.py (match the file as it is); background hygiene: stop only background commands YOU started, by the task id or PID your own tool call returned — never kill by a command pattern (the dispatcher's tbdisp-* landing chains run on this box).

COMMIT: exactly one commit, fix(layout-review): unblind chip-scale text inside modal solids (#2208), body = the RED and GREEN self-test quotes, the corpus before/after totals with the commit measured at, the identity-battery result, the coverage table, and one line per changed constant naming its measured provenance. Amend later review fixes into it (no duplicate-subject fixups).

No push, no PR — shipping is stage 3's last task. Never push to or merge main.

BACKLOG (standing authorization): the moment you find out-of-scope work, search first (gh issue list --repo D4id4los/taskboard --search "<keywords>" --state all --limit 20) and comment on the existing issue or file a new backlog: issue with the FULL label set (queue backlog; category; priority; effort; scope — existing labels only). Report the numbers (#2310 exists for the single-component Q1 gate — comment there, do not duplicate).

Report: per-gate results, the premise re-proof outcome, the RED/GREEN quotes, the corpus identity proof per mode, the coverage table, the +2-or-+0 outcome vs #2281, any deviation from the plan and why.
```

## 13. Stage-3 prompt (paste-ready)

```text
You are the stage-3 REVIEW agent for chunk #2208 ("layout_review.py chip-scale second pass inside modal solids", branch fix/layout-review-chip-scale-solids-2026-12-23).

BINDING RULES (read first, in this order):
1. /var/tmp/tbdisp-verify/AGENT-RULES.md — the dispatcher's rules (law).
2. .artifacts/templates/stage-digests/reviewer.md — your stage digest.
3. docs/agent_dispatch.org and AGENTS.md.
4. The stage-1 plan: .artifacts/plans/2026-12-23-layout-review-chip-scale-solids-plan.md — §4's regions, §5's proof protocol, §7's corpus proof, §8 golden ledger and §11 boundaries are your review checklist; the code-quality mandate below applies to you.
5. Issue #2208 WITH its comments.

THE CWD TRAP (binding): every command starts with: cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-layout-review-chip-scale-solids-2026-12-23 &&  — never read or measure code in /home/viktoria/src/taskboard. Check git rev-parse --abbrev-ref HEAD and git status --short before you touch anything.

BEGIN BY REBASING ONTO MAIN: git fetch origin --prune; git rebase origin/main (drop already-merged duplicates if any; resolve only real conflicts — keep both sibling pin blocks positionally); push --force-with-lease if the rebase rewrote history. A rebase replay skips the pre-commit hook (docs/agent_dispatch.org §2 #1796): re-run scripts/memory-gate.sh --preflight cargo fmt --all -- --check and python3 -B scripts/layout_review.py --self-test at the rewritten tip before reviewing.

REVIEW the full branch diff versus the post-rebase base (git diff origin/main...HEAD) against the plan's acceptance criteria:
1. Diff shape: EXACTLY scripts/layout_review.py — R1 (PANEL_SOLID_FRACTION 0.45 + provenance comment), R2 (the chip tier inside panel_glyphs: the is_chip flag, the own-pixels conjunction for chip frames, the publish-iff-candidates rule, the chip-tier elif), R3 (two pins + fixtures after the #1912 block). Any other path is a finding. git diff origin/main...HEAD -- crates/taskboard-ui-slint/tests/ must be empty (golden ledger, plan §8).
2. The landed invariants that could silently break: (a) the scrim gate returns ([], mask) unchanged on unscrimmed canvases; (b) PANEL frames publish unconditionally and re-threshold the full bbox EXACTLY as landed (byte-identical panel behaviour — any diff on a panel-scale frame's output is a finding); (c) PANEL_MIN_SIDE_LOGICAL, PANEL_MIN_BBOX_FILL, PANEL_PASS_DEPTH and every pre-existing pin are untouched; (d) chip frames never recurse into panel frames and never fire at top level (nested-only, plan §3 D3); (e) the own-pixels conjunction is present for chip frames (dropping it manufactures junk candidates — plan §5's measured bite); (f) no text assertions in the new pins; no weakening of any existing pin or sibling pin.
3. Re-run the gates INDEPENDENTLY: python3 -m py_compile scripts/layout_review.py; python3 -B scripts/layout_review.py --self-test (exit 0); the corpus battery BOTH modes with --out under /var/tmp/tbdisp-2208-review/; the identity battery re-derived YOURSELF (non-modal changed: 0, zero removals, T1/Q1-only, changed set ⊆ {habit-history-1.0-1000}); the coverage re-check (habit-history 69/69, other sidecarred modals unchanged); the two-run cmp per mode. Quote totals with the commit measured at. A delta beyond the plan's stated shape (additive-only on one modal golden, +2 T1 or +0 if #2281's exemption absorbed the rows) is a BLOCKER: diagnose, do not re-baseline expectations.
4. Single-revert bite-proofs hold: reverting the constant OR the tier re-reddens pin 1; replacing the own-pixels conjunction re-reddens pin 2 (plan §5). Verify by reading the pins against the diff.
5. The calibrated-constants law: PANEL_SOLID_FRACTION's comment states the measured provenance (the band census numbers with the corpus commit); no other constant changed; no per-finding special case anywhere in the diff.

CODE-QUALITY MANDATE (stage 3, every chunk): (a) naming, comment discipline (comments state constraints and measured provenance, not narration), no dead code or speculative generality, test quality per AGENTS §5; (b) SRP: the tier stays inside panel_glyphs' single job (no reach into detect_t1/detect_q1/grade_for); (c) a single level of abstraction per function body (the frame loop orchestrates; per-frame work is primitive numpy). Findings are fixed on the branch by amending the single fix(layout-review) commit (no duplicate-subject fixups; every commit lands on main verbatim and must stand alone).

GATES (Python-only chunk): the pre-commit hook (automatic), scripts/memory-gate.sh --preflight cargo fmt --all -- --check, python3 -m py_compile scripts/layout_review.py, python3 -B scripts/layout_review.py --self-test, the corpus battery both modes. NOT yours: the coverage trio, cargo mutants (never), nextest, the dupscan (.rs-only).

SHIP (your scope ends at PR-open): push the branch (git push --force-with-lease origin fix/layout-review-chip-scale-solids-2026-12-23), open the PR to main with gh: title fix(layout-review): unblind chip-scale text inside modal solids (#2208); body Closes #2208 (the ONLY close-keyword line) plus related-not-closed: #2209, #2265, #2281 (sibling writers of the same file, landed or landing), #2310 (the single-component Q1 gate, untouched), #2206 (unscrimmed card-fill blindness, needs-design), #1912 (the predecessor panel pass). Do NOT watch CI — the dispatcher owns gh pr checks --watch, the mergeStateStatus CLEAN verification, teardown, and at-merge closures. main is branch-protected; never merge.

LONG-COMMAND DISCIPLINE (binding, verbatim): a subagent is killed after ~600s without observable activity — any command expected over ~5 minutes runs backgrounded with short interleaved polls and useful work between polls; commit all landed work BEFORE any wait. Gate-lock contention: never block — commit, report "gate deferred: lock held by <holder>", end the stage. Every cargo invocation routes through scripts/memory-gate.sh (preflight for the fmt check). Before committing: grep MemAvailable /proc/meminfo >= 16000000 kB.

BACKGROUND HYGIENE (binding): stop only background commands YOU started, by the task id or PID your own tool call returned; never kill by a command pattern — the dispatcher's tbdisp-* landing chains and other agents' commands run on this box.

BACKLOG (standing authorization): out-of-scope findings become backlog: issues (search first; full label set at filing; existing labels only). Report the numbers.

Teardown is the DISPATCHER's, not yours — do not remove the worktree.

Report: verdict, findings (functional + mandate), what you fixed, PR URL, and the re-run evidence (self-test counts, corpus identity numbers per mode, coverage table).
```

## 14. Mutation hand-off note (a note only — no stage-2/3 duty)

For a future dedicated mutation-testing chunk (never stage 2/3; operator
ruling 2026-12-16): the natural targets are the chip tier's three
decisions in `panel_glyphs` — the own-pixels conjunction (`& sub_m`),
the publish-iff-candidates rule, the chip-tier elif's bboxfill admission —
and the `PANEL_SOLID_FRACTION = 0.45` boundary. Expected killers: pin 1
kills the constant-boundary and tier-removal mutants; pin 2 kills the
own-pixels removal; the corpus identity battery kills widening mutants
(the non-modal identity would catch a top-level or full-bbox tier).
Scoped spelling per docs/testing_strategy.org §13 (#1739): pair
`--file scripts/layout_review.py` with an unanchored
`--re 'is_chip|PANEL_SOLID_FRACTION|frame_cands'`, via
`scripts/mutants-gate.sh`. The 0.45 boundary mutants may survive as
equivalent-within-margin (the measured gap 0.428/0.490/0.56 leaves
0.428-0.45 and 0.49-0.56 equivalent bands) — accept-list territory for
that chunk's own triage.

## 15. Needs a ruling

1. **The predicate package (R1+R2) replaces the issue's assumed mechanism
   with the measured one.** The issue's direction was "find a structural
   predicate separating chip-fill-carries-label from chip-fill-is-content,
   then lower/replace the long-side floor"; the measurement says the
   long-side floor is not the blocker (the solidity gate is, at 0.490 vs
   0.5) and the separating predicate is the own-pixels restriction plus
   publish-iff-candidates, not a new threshold. Options:
   (a, recommended) adopt the measured package — solid 0.45 + nested chip
   tier with own-pixels re-threshold and publish-iff-candidates, the
   long-side floor untouched (measured: +2 T1 on one modal golden,
   69/69 coverage, zero non-modal delta, both modes);
   (b) keep `PANEL_SOLID_FRACTION = 0.5` and special-case the
   habit-history dialog by a container-specific predicate (e.g. "a frame
   whose fill is ≥ 0.45 AND carries ≥ N bboxfill-passing chip-scale
   children") — rejected by this planner: a second constant with a
   weaker measured basis, calibrated around one golden;
   (c) do nothing (keep the blindness; close #2208 as won't-fix) —
   rejected: the 36 digits are the issue's measured, real, still-blind
   class and the fix costs two classified advisory rows.
   This EXTENDS #1912 decision 11 (classified chip-as-line FPs shipping in
   the advisory report, +2 rows) — named as such; it does not reverse it.
2. Nothing else needs a ruling: the merge class (ON GREEN) matches the
   predecessor PRs' recorded class; the sibling boundaries and land order
   are the dispatcher's recorded ones; #2310 (the single-component Q1
   gate) is filed with its own measured evidence and stays out of scope.

**A plain sentence on visibility: this chunk changes nothing a user of the
app can see — it edits an advisory offline analysis script; the only
observable difference is inside the analyzer's findings output (36
previously-uninspected habit-history calendar rows now inspected and
measuring compliant, two classified fix-later chip-as-line rows added),
with no golden, sidecar, product, or CI-policy byte moving.**

## Completion bookkeeping

- At merge, the dispatcher closes #2208 (`Closes #2208` in the PR body —
  the only close-keyword line) and repoints the branch-copy references on
  #2208's comment, #2281's comment and #2310's body at main.
- Stays open, untouched: #2209, #2265, #2281 (sibling chunks), #2310
  (single-component Q1 gate — the measured sub-floor singles), #2206
  (unscrimmed card-fill blindness, needs-design).
