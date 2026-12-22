# Report — layout_review.py modal-panel blindness (#1912): premise measurement, mechanism, prototype, corpus delta

- **Date**: 2026-12-22
- **Author**: stage-1 planner, chunk `fix/layout-review-modal-mask-2026-12-22`
- **Base**: `6728cb784` = origin/main. Every number below was measured on that
  tree by the planner; the probe edits to `scripts/layout_review.py` used to
  produce the RED/GREEN evidence were throwaway and the file was restored
  byte-exact (`git status` shows only the plan/report artefacts).
- **Companion plan**: `.artifacts/plans/2026-12-22-layout-review-modal-mask-plan.md`

## 1. Premise verdict

**The issue's claim HOLDS today, with a refinement.** The blind spot is real,
but it has TWO layers and the second one (#1674's scrim recovery
manufacturing compliant ratios for panel ink) was not visible in 2026-12-13:

1. **Discovery blindness** (the issue's mechanism, confirmed): on scrimmed
   modal goldens the corner-sampled `global_bg` is the scrim colour; the
   unscrimmed dialog panel differs from it by more than `CONTENT_FLOOR = 12`
   (`scripts/layout_review.py:85`, `content_mask` at `:484-497`), so the whole
   panel (fill + everything inside it) is ONE masked component
   (`connected_components`, `:515`); `classify_glyphs` (`:930-947`) drops it
   (height > 34 or width > 40 logical); no glyph candidates → no lines →
   `detect_t1`/`detect_q1` never inspect panel text.
2. **Sampling false-negative layer** (new measurement): even when a panel line
   is handed to `detect_q1`, the padded line box has NO non-content pixels
   (the global mask swallowed the whole panel interior), so
   `_eval_q1_line:1121` falls back to the scrim corner colour as `bg`, and
   `_resolve_q1_scrim_rgb:1072-1094` classifies the pair as scrimmed-canvas
   ink; `unblend_scrim:620-632` then manufactures a compliant ratio. Measured
   on a constructed fixture: ink (90,95,110) on panel fill (38,42,53) really
   measures 2.25:1, but the fallback + recovery reports the recovered pair
   (169,177,202) on (27,29,38) = 7.9:1 — a false PASS. A fix that only fixes
   discovery would silently keep panel text un-judged.

The existing self-test pin "Q1 unscrimmed white modal panel on light-scrim
canvas → sub-floor fires verbatim" (`scripts/layout_review.py:2411-2423` on
the base tree) does NOT cover this: it calls `detect_q1` directly with
pre-computed lines on a fixture where the canvas IS the panel — it bypasses
the `content_mask → connected_components → classify_glyphs` discovery chain
entirely, which is why the blind spot survived #1674.

## 2. The scrimmed modal set (measured, not assumed)

Corner colours + `detect_q1`'s own canvas predicates
(`DARK_SCRIM_GLOBAL_BG_MAX = 30` ≠ (20,22,28); light band [115,148]) classify
exactly 20 of the 115 goldens as scrimmed-modal (dark 18, light 2):

| golden | corner bg | sidecar |
|---|---|---|
| capture-overlay-1.0-{600,1000,1500} | (19,21,28) | yes (600/1500 yes, 1000 yes) |
| focus-overlay-1.0-1000 | (19,21,28) | NO |
| focus-overlay-light-1.0-1000 | (136,137,140) | NO |
| export-dialog-1.0-1000 | (19,21,28) | yes |
| search-palette-1.0-{600,1000,1500} | (19,21,28) | yes |
| search-palette-empty-1.0-1000 | (19,21,28) | NO |
| review-walk-1.0-{600,1000,1500} | (19,21,28) | yes |
| labels-overlay-1.0-1000 | (19,21,28) | NO |
| recur-editor-modal-1.0-1000 | (19,21,28) | NO |
| recur-editor-detach-armed-1.0-1000 | (19,21,28) | NO |
| habit-history-1.0-1000 | (19,21,28) | yes |
| settings-account-cascade-overlay-1.0-1000 | (19,21,28) | NO |
| labels-form-open-1.0-1000 | (19,21,28) | NO |
| labels-form-open-light-1.0-1000 | (136,137,140) | NO |

(`alarm-window-*` is NOT scrimmed — its corner is unscrimmed Theme.background
(20,22,28) — and is correctly not in the set. The dispatcher's candidate list
named it; measurement overrides.)

## 3. Per-golden blind-row measurement (BEFORE the fix)

Oracle: a committed sidecar `RoleText` row is COVERED when any discovered T1
line box (padded ±2 px, Q1's own sampling box) overlaps the row rect;
otherwise it is BLIND (its ink is never sampled by T1 or Q1).

| golden | RoleText rows | blind before | blind rows' local bg (d_global) |
|---|---|---|---|
| capture-overlay-1.0-600 | 25 | 8 | panel fill (38,42,53) d=25 |
| capture-overlay-1.0-1000 | 26 | 4 | (38,42,53) d=25 |
| capture-overlay-1.0-1500 | 26 | 4 | (38,42,53) d=25 |
| export-dialog-1.0-1000 | 31 | 9 | 7 on (38,42,53) d=25 ('CSV', 'Tracking', '2026-11-01', 3 radio blanks) + 2 on (16,18,24) d=4 |
| search-palette-1.0-600 | 29 | 10 | (38,42,53) d=25 |
| search-palette-1.0-1000 | 30 | 6 | (38,42,53) d=25 |
| search-palette-1.0-1500 | 30 | 6 | (38,42,53) d=25 |
| review-walk-1.0-600 | 32 | 16 | (38,42,53) d=25 |
| review-walk-1.0-1000 | 33 | 12 | (38,42,53) d=25 (+1 toolbar row d=20) |
| review-walk-1.0-1500 | 33 | 12 | same |
| habit-history-1.0-1000 | 69 | 38 | 30 calendar day-cell digits on (76,79,90)/(77,59,67)/(63,103,82)/(52,76,69) d=55-82 + 'November 2026', 'Adherence 1/1', 'Best streak' on (38,42,53) d=25 + 2 on (23,35,33) d=14 |
| (sidecar-less, component evidence) focus-overlay-1.0-1000 | — | panel = component (220,259)-(779,618) 560×360, bboxfill 0.95, mode (38,42,53) |
| focus-overlay-light-1.0-1000 | — | panel (220,259)-(779,618) 560×360, bboxfill 0.99, mode (238,240,242) |
| labels-overlay-1.0-1000 | — | panel (307,378)-(679,498) 373×121, bboxfill 0.97, mode (38,42,53) |
| recur-editor-modal / detach-armed | — | panel (181,290)-(779,586) 599×297, bboxfill 0.81 |
| settings-account-cascade-overlay-1.0-1000 | — | dialog (120,356)-(779,518) 660×163, bboxfill 0.69 |
| search-palette-empty-1.0-1000 | — | panel (220,393)-(779,484) 560×92, bboxfill 1.00 |
| labels-form-open-1.0-1000 | — | panel (307,234)-(679,643) 373×410, bboxfill 0.96, solid 0.56 |
| labels-form-open-light-1.0-1000 | — | same panel, mode (238,240,242) |

Sidecarred subtotal: **239 of 364 RoleText rows covered before; 125 blind.**

Blindness is NOT modal-specific in mechanism: unscrimmed goldens have the
same swallow at card scale (today-1.0-1000: 11 blind rows on surface-raised
(38,42,53), d=13, one above CONTENT_FLOOR; task-view-1.0-900: 10). The fix
below does NOT touch those — the scrim gate keeps non-modal goldens
byte-identical (§6). That residual is filed as its own `backlog:` issue.

## 4. RED evidence (the plan's §4 pins, on the base tree)

Probe edit (throwaway, restored): three constructed-case pins appended to
`self_test()` after the existing light-modal pin. Fixture = the real modal
shape the existing pins never build: scrimmed canvas + large solid panel +
sub-floor ink ON the panel fill.

```
$ python3 -B scripts/layout_review.py --self-test; echo exit=$?
self-test PASS: Q1 unscrimmed white modal panel on light-scrim canvas → sub-floor fires verbatim (scrim=False)
self-test FAIL: Q1 dark modal panel (sub-floor ink on the dialog panel fill over a scrimmed canvas) → fix-now inside the panel
self-test FAIL: Q1 light modal panel (#aaaaaa on the dialog panel fill over a light-scrim canvas) → fix-now verbatim (scrim=False)
self-test FAIL: T1 modal-panel discovery (five panel lines, one off-rung em 24) → exactly one off-rung finding
exit=1
(93 existing pins PASS, 3 new pins FAIL)
```

The dark Q1 pin fails for BOTH layers: zero findings (discovery blindness);
hand-feeding the discovered line to `detect_q1` measures 7.9:1
scrim-recovered (the §1 sampling layer) — the pin's `fix-now` + region
assertions catch it.

## 5. The prototype (measured reference implementation)

Shape (full code in the plan §3): `corner_background()` +
`canvas_scrim_flags()` factored out of `content_mask`/`detect_q1` (one
definition each); `panel_glyphs(mask, rgb, scale, components)` — fires only
on a scrimmed canvas; re-thresholds inside every classify_glyphs-dropped
component that passes three structural gates (long side ≥ 150 logical — the
issue's own "giant" measure; bbox masked-fraction ≥ 0.5 — "a panel fills its
bbox"; interior mode colour ≥ 0.5 of masked pixels — the `_peel_container_fill`
law); recursion into nested panel-scale solids to depth 3; exact-duplicate
glyph boxes deduped against the top-level glyph set; returns the second-pass
glyph boxes AND the mask with each re-thresholded interior republished, which
`detect_q1` samples against so panel ink is judged against the panel fill
(closing the §1 sampling layer). `detect_t1` gains a keyword-only
`extra_glyphs` parameter. No threshold widened per finding; three new
constants, each evidence-commented.

Gate provenance, measured on the corpus (why each exists):

| gate | keeps out (measured) | keeps in (measured) |
|---|---|---|
| scrimmed canvas | all 95 non-scrimmed goldens (zero diff) | the 20 modal goldens |
| long side ≥ 150 logical | window-switcher chips 117×48, list-row bands 494×35, day cells 74×14, small buttons 55×33 | every dialog panel 373×121 … 1000×813; large buttons 154×33 (long side 154) |
| bboxfill ≥ 0.5 | sparse chip rows (0.13-0.19), the day-review progress strip (0.06) | panels 0.69-1.00 |
| solid ≥ 0.5 | mixed components with no single interior fill | panels 0.56-1.00 (labels-form panel at 0.56 still passes) |

Two measured false-positive families drove the structural gates — without
the long-side + bboxfill gates the delta was +208 findings with junk:

- **Chrome-chip fill-vs-fill** (`capture-overlay-1.0-1000` Q1 region
  (235,25) 42×14, "ink (12,14,20) on bg (71,74,85) 2.2:1"): pixel census of
  the region — (12,14,20) covers 386 of 445 pixels; the "ink" is the
  neighbouring chip's FILL, not glyph strokes. All such findings sat on
  components with bboxfill 0.13-0.19.
- **Day-review strip inversion**: the (19,214) findings sampled the thin
  green progress strip (bboxfill 0.06) as `bg` against canvas pixels as
  "ink" — a fill-vs-fill artifact, not text measurement.

## 6. Corpus delta (BEFORE → AFTER), both modes, at 6728cb784

Commands: `python3 -B scripts/layout_review.py crates/taskboard-ui-slint/tests/goldens --geometry --out <f.toml>` and the same without `--geometry`.

| invariant | --geometry before | after | pixel-only before | after |
|---|---|---|---|---|
| A1 | 1175 | 1175 | 1175 | 1175 |
| A2 | 697 | 697 | 697 | 697 |
| T1 | 552 | **584 (+32)** | 552 | **584 (+32)** |
| M1 | 17 | 17 | 17 | 17 |
| C1 | 22 | 22 | 22 | 22 |
| Q1 | 0 | **3 (+3)** | 0 | **3 (+3)** |
| I1 | 59 | 59 | 59 | 59 |
| G1 | 24 | 24 | — | — |
| G2 | 537 | 537 | — | — |
| G3 | 3 | 3 | — | — |
| **total** | **3086** | **3121** | **2522** | **2557** |

- Changed goldens: exactly **15** (all scrimmed modals): capture ×3 (+2/+2/+1),
  focus ×2 (+1/+1), labels-form-open (+4), labels-form-open-light (+7),
  recur-editor ×2 (+4/+4), review-walk ×3 (+2 each), search-palette-1000/1500
  (+1 each), settings-account-cascade-overlay (+1).
- **The other 100 goldens are byte-identical in both modes** (set-diff of
  (invariant, region, metric, grade) per golden: empty). Zero REMOVED
  findings anywhere.
- The delta is identical with and without `--geometry` (the fix does not read
  sidecars).
- Determinism: two consecutive runs produce byte-identical findings.toml
  (`cmp` verified). Runtime: self-test ~0.8 s; corpus ~16-85 s (run-to-run
  cache noise; no regression measured).
- NOTE (dispatcher addendum): these totals are measured at 6728cb784. PR
  #2180 (grade_for fixture-noise re-grade) and #1894 (geometry detectors)
  also touch this file; the implementer re-measures at dispatch time, and
  the identity proof is stated relative to the tree stage 2 starts from.

## 7. Classification of the 35 added findings

### Q1 (3) — analyzer FALSE POSITIVE (fill-vs-fill), with a real question behind it
`labels-form-open-light-1.0-1000` (334,474/510/546) 324×36 "ink (209,157,20)/(42,191,178)/(191,123,71) on (238,240,242) 2.0-3.0:1 Large": the sampled
"ink" is the label-colour SWATCH CHIP fill, not glyph strokes — the padded
line box at the panel-published mask contains the whole coloured chip as
"content". Evidence: the ink values are the label colour tokens themselves;
the line boxes are the chip rects. The underlying real question (do the
label colour tokens carry text anywhere on light panels below floor?) is a
token-level check, not this sampler's — filed as a `backlog:` issue.

### T1 — family A: real off-rung text candidates (4, grade fix-later)
capture-overlay-1.0-1000 (244,398) 119×17 14 comps, capture-1500 (494,398),
search-palette-1000 (244,368), search-1500 (494,368) — em ≈ 24.3, nearest
rung 20 (tolerance 15%). Sidecar-backed real text ('Capture a thought…'
placeholder, search row). Stage 2 attributes against the slint source
(rendered size vs AA-inflated estimate) before filing any defect issue.

### T1 — family B: swatch-chip-as-line (8, grade fix-later) — FP
labels-form-open(-light) (336,476/512/548) 320×32 9 comps + the 32×32
single-component squares (632,331)/(511,331): the line box is the swatch
chip (height 32 = chip height) with border-ring fragments merged. Not text.

### T1 — family C: fragments (17, grade accept-as-legacy) — FP, benign
2-8 px wide, 3-5 px tall single-component "lines" (em 4.3-7.1) inside
panels: borders, rounded-corner arcs, carets. Same class as pre-existing
speck findings elsewhere in the corpus (e.g. the baseline's (14,90) 8×4
em-5.7 findings on export-dialog); the rubric grades them
accept-as-legacy.

### T1 — family D: merged-fragment pseudo-line (3, grade fix-later) — FP
review-walk-1.0-{600,1000,1500} (190/390,363/373) 53×29 3 comps em 41.4:
vertically-adjacent fragments of the 'Start your day review' heading merged
into one 29-px pseudo-line (the line-grouping centre-tolerance artifact);
the heading is real text but this is not its em.

## 8. Unblinding proof at row granularity (AFTER the fix)

Same oracle as §3, run against the prototype:

| golden | rows | covered before → after |
|---|---|---|
| capture-overlay-1.0-600 | 25 | 17 → 23 |
| capture-overlay-1.0-1000 | 26 | 22 → **26 (all)** |
| capture-overlay-1.0-1500 | 26 | 22 → **26 (all)** |
| export-dialog-1.0-1000 | 31 | 22 → 26 |
| search-palette-1.0-600 | 29 | 19 → 28 |
| search-palette-1.0-1000 | 30 | 24 → **30 (all)** |
| search-palette-1.0-1500 | 30 | 24 → **30 (all)** |
| review-walk-1.0-600 | 32 | 16 → 30 |
| review-walk-1.0-1000 | 33 | 21 → **33 (all)** |
| review-walk-1.0-1500 | 33 | 21 → **33 (all)** |
| habit-history-1.0-1000 | 69 | 31 → 33 |
| **sidecarred total** | **364** | **239 → 318** |

The 9 sidecar-less modals unblind structurally (the panel pass fires 27-167
extra glyph candidates on each: focus ×2, search-empty, labels-overlay,
recur ×2, cascade, labels-form ×2).

Residual blind (46 sidecarred rows), each with its reason:
- habit-history's 36 calendar day-cell digits: cell components 74×14 (long
  side 74 < the 150 panel floor) — chip-scale, out of the panel-pass scope
  by the measured FP gate; filed as `backlog:`.
- export-dialog's 5 (three 3-px radio blanks + two sub-floor d=4 fragments):
  3-px glyph fragments below the discovery floors.
- capture-600's 2 + review-walk-600's 3: same small-fragment class.

## 9. Conclusion

The chunk is exactly what the plan scopes: fix the discovery chain + the Q1
sampling fallback for panel-scale solids on scrimmed canvases, pin RED→GREEN
with constructed-case self-tests, keep the 100 non-scrimmed goldens
byte-identical, classify the +35 delta (27 analyzer FPs graded, 4 real-text
attribution candidates handed to stage 2, 3 Q1 fill-vs-fill FPs filed as
backlog), and hand the two residual blindness classes to `backlog:` issues.
