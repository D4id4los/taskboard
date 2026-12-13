# Layout Review Analyzer — Findings (round 8, chunk L2, tier 2)

- **Date**: 2026-11-25
- **Refresh note (2026-11-30, #1462/#1492 chunk)**: the corpus was re-run after the scale-axis semantics were recorded (#1462 — the 3.0 row samples sub-minimum design-logical windows; the four 3.0-row real-clip C1s re-grade to accept-as-legacy as fixture noise) and the Q1 sampler became scrim-aware (#1492 — recovered token pairs replace the waived scrim-blend band).
- **Tier 2 additions** (analyzer-invariant-tier2 plan): Q1 WCAG contrast floor (#1410), I1 icon-size conformance (#1409), and the T1 connected-component glyph-line estimator upgrade (#1417 — the row-run band method and its MAX_LINE_EM_LOGICAL exclusion cap are replaced by component-level glyph classification).
- **Posture**: advisory-first (binding, plan D6). This report is data, not a gate — the analyzer reports; it never gates. No CI wiring, no nextest test, no pre-commit hook references this tool.
- **Geometry mode** (atlas chunk 4, #1411): this run consumed the committed `<stem>.geometry.toml` sidecars (`--geometry`). G1/G2/G3 rows are sidecar-derived element-rect findings — window px, with design-logical comparisons dividing by the manifest scale; the pixel catalogue above is unchanged. A golden without a sidecar contributes pixel findings only. C1 real-clip findings whose edge is witnessed by a fully-inside, edge-reaching sidecar element re-grade to the `host-edge` classification (accept-as-legacy; the witness is named in the rationale).

- **Run command**:

  ```sh
  scripts/layout_review.py crates/taskboard-ui-slint/tests/goldens --geometry \
      --out .artifacts/reports/2026-12-13-layout-atlas-findings.toml
  ```

  `findings.toml` beside this file is the source of truth; this report is generated from it by `--emit-md`. Metric/region fields reproduce byte-identically on re-run (the corpus is byte-deterministic per G1); `grade` fields are applied deterministically per the recorded grading rules below (grade_for — the toml grades re-derive from the metric fields; for C1 the rubric consumes the #1418 typed classification (real-clip / thumb / chrome-speck) emitted by the detector, so the grade is reproducible without hand labour) and the accept-as-legacy grades name explained debt — the grade never silences the detector.

- **Calibration note** (D7): thresholds calibrated once on this corpus before grading — corner-sampled background flat at RGB ≈ (29,32,40) with ±2/255 anti-aliasing noise; content floor 12/255 sits above the noise and below the dimmest ink; edge floor 8 logical px sits above hairlines and below every real block boundary; text tolerance ±15% absorbs ≤1 px line-height slop at every corpus scale without overlapping ladder rungs (closest separation 12%, 12.5→14). Thresholds were not widened after grading.

## Headline counts — 2916 findings over the corpus

| invariant | accept-as-legacy | fix-now | fix-later | total |
|---|---|---|---|---|
| A1 | 957 | 0 | 174 | 1131 |
| A2 | 307 | 0 | 359 | 666 |
| T1 | 517 | 0 | 77 | 594 |
| M1 | 7 | 0 | 10 | 17 |
| C1 | 32 | 2 | 0 | 34 |
| Q1 | 0 | 88 | 0 | 88 |
| I1 | 0 | 0 | 59 | 59 |
| G1 | 0 | 0 | 24 | 24 |
| G2 | 0 | 0 | 300 | 300 |
| G3 | 0 | 0 | 3 | 3 |
| **total** | **1820** | **90** | **1006** | **2916** |

Grading rubric (D5): **fix-now** — a defect class the project already tracks as a bug (C1 clip signatures); **fix-later** — real drift from the invariant with no open issue (the finding is the intake record for a future backlog issue); **accept-as-legacy** — the deviation is load-bearing in the committed golden or the manifest's state note explains it.

Grading rules applied to this run (deterministic, recorded per D5 — the rubric absorbs legacy noise, never the detector):

- C1 (the #1418 clip-sentinel law, 2026-11-25): every C1 finding carries a typed classification — real-clip / thumb / chrome-speck — and the rubric reads the classification, not raw extent: thumb or chrome-speck → accept-as-legacy (rationale emitted from the classification + the calibration note); real-clip ≥ 12 px → fix-now (the severing class #1365/#1378); real-clip < 12 px → fix-later (a real drift smaller than the severing class — the class the old extent-only rubric had no home for). The thumb model is extent-band + track-column signature (a contiguous near-floor band ≥ 25% of the edge through the run), never a bare size threshold. The 12-px line stays in the metric strings as the calibration record.
- A1: delta to the nearest shared grid column ≤ 6 px → fix-later (near-miss drift); larger → accept-as-legacy (a distinct layout region, not a near-miss of the grid); no shared column at all (a singleton left edge) → accept-as-legacy (the grid judgment needs a neighbour to be a near-miss of — a lone edge is recorded, not graded fixable).
- A2: |gap − median| ≤ 8 px → fix-later (token-adjacent drift, the #1334 one-row-offset class); larger → accept-as-legacy (deliberate section breaks and spacers).
- T1: em ≥ 20 logical px → fix-later (genuine off-ladder text between the title and display rungs); em < 20 → accept-as-legacy (genuinely small off-ladder text — the tier-2 connected-component estimator classifies hairline rules and divider rows out at the component level, so the old hairline class no longer reaches the findings).
- Q1: a sub-floor contrast ratio is fix-now — the accessibility defect class (a floor is binary: 4.5 ≤ ratio is clean, below it is fix-now; there is no fix-later band inside a floor). Since #1492 the sampler is scrim-aware: overlay-golden lines rendered under the modal scrim (measured ink on the 50% #0b0d12 blend, max channel ≤ 140 vs ≥ 166 for unscrimmed text) are un-blended through the known transform and judged on the recovered token pair — the old class-wide accept-as-legacy band is retired, and a real sub-floor defect under a scrim now reads like any other.
- C1: thumb / chrome-speck → accept-as-legacy; real-clip at/above the severing floor → fix-now — EXCEPT inside a sub-minimum window (#1462): the corpus scale axis is the app's base-scale, so the 3.0 row exercises design-logical widths 200/333/500, below the 480 interactive minimum; clips there are fixture noise and grade accept-as-legacy (the finding still reports; the manifest header records the semantics).
- I1: fix-later (a drift from the Theme.icon-size token with no open issue; the finding is the intake record. Scope: icon-probe goldens only — the threshold string on every finding carries the guard).
- M1: icon-probe and board-drag-indicator margins → accept-as-legacy (the manifest's state note: deliberate kind-wall padding / mostly-empty drag canvas); the rest → fix-later.

Residual C1 fix-now explanation (round 8 L1, 2026-11-26; amended round 8 B4, 2026-11-26; re-baselined by the UI clip fixes chunk, 2026-11-28): the six remaining C1 fix-now findings are the recorded, explained residue. The four board-columns signatures (`board-0.5-600`, `board-3.0-600`) are the #1365 overflow regime — their fix is the #1419 option-A Flickable wrap, withdrawn twice on the remount-refocus defect (#1490 carries the diagnosis and the fix prompt); the law records them as accepted legacy pending #1490 (docs/widget_interactions.org, the clip-focus law's status section) — the rubric keeps their fix-now grade so the debt stays visible. The two `notification-3.0-1000` edge signatures (the left+right 206 px pair at y=209) are the timers section's ring class — not covered by #1416's shadow-blur disposition — recorded on #1491 as the accepted residual; the row's own min-content overflow healed with #1491's stacked creation row. The four N-today signatures (`today-3.0-1000` and the notification twin's row run) and the two `task-view-1.5-900` bottom-edge signatures healed in the UI clip fixes chunk (#1491's stacked creation row; #1504's outer page scroll with the #1435 inset intact).

## Findings by golden

### `action-menu-1.0-1000`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| A1 | fix-later | - | x=16 y=881 w=15 h=15 | x=16 y=881 w=15 h=15 | left edge at 16 px; nearest shared grid column 21 px (delta 5 px) |
| A1 | accept-as-legacy | - | x=107 y=60 w=32 h=748 | x=107 y=60 w=32 h=748 | left edge at 107 px; nearest shared grid column 51 px (delta 56 px) |
| A1 | accept-as-legacy | - | x=236 y=8 w=38 h=48 | x=236 y=8 w=38 h=48 | left edge at 236 px; nearest shared grid column 51 px (delta 185 px) |
| A1 | accept-as-legacy | - | x=262 y=8 w=12 h=48 | x=262 y=8 w=12 h=48 | left edge at 262 px; nearest shared grid column 51 px (delta 211 px) |
| A1 | accept-as-legacy | - | x=283 y=8 w=57 h=48 | x=283 y=8 w=57 h=48 | left edge at 283 px; nearest shared grid column 51 px (delta 232 px) |
| A1 | accept-as-legacy | - | x=332 y=60 w=24 h=748 | x=332 y=60 w=24 h=748 | left edge at 332 px; nearest shared grid column 559 px (delta 227 px) |
| A1 | accept-as-legacy | - | x=340 y=60 w=16 h=748 | x=340 y=60 w=16 h=748 | left edge at 340 px; nearest shared grid column 559 px (delta 219 px) |
| A1 | accept-as-legacy | - | x=370 y=60 w=20 h=748 | x=370 y=60 w=20 h=748 | left edge at 370 px; nearest shared grid column 559 px (delta 189 px) |
| A1 | accept-as-legacy | - | x=378 y=60 w=12 h=748 | x=378 y=60 w=12 h=748 | left edge at 378 px; nearest shared grid column 559 px (delta 181 px) |
| A1 | accept-as-legacy | - | x=544 y=60 w=12 h=748 | x=544 y=60 w=12 h=748 | left edge at 544 px; nearest shared grid column 559 px (delta 15 px) |
| A1 | accept-as-legacy | - | x=664 y=60 w=14 h=748 | x=664 y=60 w=14 h=748 | left edge at 664 px; nearest shared grid column 650 px (delta 14 px) |
| A2 | accept-as-legacy | - | x=0 y=808 w=1000 h=62 | x=0 y=808 w=1000 h=62 | gap 62 px vs section median 4 px (delta 58 px) |
| T1 | accept-as-legacy | - | x=14 y=90 w=8 h=4 | x=14 y=90 w=8 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=14 y=171 w=8 h=4 | x=14 y=171 w=8 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |

### `action-menu-1.0-1500`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| A1 | accept-as-legacy | - | x=233 y=60 w=74 h=748 | x=233 y=60 w=74 h=748 | left edge at 233 px; nearest shared grid column 359 px (delta 126 px) |
| A1 | accept-as-legacy | - | x=280 y=60 w=27 h=748 | x=280 y=60 w=27 h=748 | left edge at 280 px; nearest shared grid column 359 px (delta 79 px) |
| A1 | accept-as-legacy | - | x=383 y=60 w=56 h=748 | x=383 y=60 w=56 h=748 | left edge at 383 px; nearest shared grid column 361 px (delta 22 px) |
| A1 | accept-as-legacy | - | x=387 y=8 w=12 h=48 | x=387 y=8 w=12 h=48 | left edge at 387 px; nearest shared grid column 361 px (delta 26 px) |
| A1 | accept-as-legacy | - | x=408 y=8 w=57 h=48 | x=408 y=8 w=57 h=48 | left edge at 408 px; nearest shared grid column 361 px (delta 47 px) |
| A1 | accept-as-legacy | - | x=427 y=60 w=12 h=748 | x=427 y=60 w=12 h=748 | left edge at 427 px; nearest shared grid column 361 px (delta 66 px) |
| A1 | accept-as-legacy | - | x=499 y=60 w=258 h=748 | x=499 y=60 w=258 h=748 | left edge at 499 px; nearest shared grid column 361 px (delta 138 px) |
| A1 | accept-as-legacy | - | x=506 y=60 w=251 h=748 | x=506 y=60 w=251 h=748 | left edge at 506 px; nearest shared grid column 361 px (delta 145 px) |
| A1 | accept-as-legacy | - | x=516 y=60 w=241 h=748 | x=516 y=60 w=241 h=748 | left edge at 516 px; nearest shared grid column 361 px (delta 155 px) |
| A1 | accept-as-legacy | - | x=765 y=60 w=13 h=748 | x=765 y=60 w=13 h=748 | left edge at 765 px; nearest shared grid column 838 px (delta 73 px) |
| A1 | accept-as-legacy | - | x=802 y=60 w=54 h=748 | x=802 y=60 w=54 h=748 | left edge at 802 px; nearest shared grid column 838 px (delta 36 px) |
| A1 | accept-as-legacy | - | x=870 y=60 w=20 h=748 | x=870 y=60 w=20 h=748 | left edge at 870 px; nearest shared grid column 840 px (delta 30 px) |
| A1 | accept-as-legacy | - | x=878 y=60 w=12 h=748 | x=878 y=60 w=12 h=748 | left edge at 878 px; nearest shared grid column 840 px (delta 38 px) |
| A1 | accept-as-legacy | - | x=1044 y=60 w=12 h=748 | x=1044 y=60 w=12 h=748 | left edge at 1044 px; nearest shared grid column 1059 px (delta 15 px) |
| A1 | accept-as-legacy | - | x=1164 y=60 w=14 h=748 | x=1164 y=60 w=14 h=748 | left edge at 1164 px; nearest shared grid column 1150 px (delta 14 px) |
| A2 | accept-as-legacy | - | x=0 y=808 w=1500 h=64 | x=0 y=808 w=1500 h=64 | gap 64 px vs section median 4 px (delta 60 px) |
| T1 | accept-as-legacy | - | x=14 y=90 w=8 h=4 | x=14 y=90 w=8 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=758 y=236 w=8 h=4 | x=758 y=236 w=8 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |

### `action-menu-1.0-600`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| A1 | fix-later | - | x=16 y=864 w=32 h=32 | x=16 y=864 w=32 h=32 | left edge at 16 px; nearest shared grid column 21 px (delta 5 px) |
| A1 | accept-as-legacy | - | x=155 y=60 w=74 h=800 | x=155 y=60 w=74 h=800 | left edge at 155 px; nearest shared grid column 57 px (delta 98 px) |
| A1 | accept-as-legacy | - | x=202 y=60 w=27 h=800 | x=202 y=60 w=27 h=800 | left edge at 202 px; nearest shared grid column 57 px (delta 145 px) |
| A1 | accept-as-legacy | - | x=212 y=864 w=71 h=32 | x=212 y=864 w=71 h=32 | left edge at 212 px; nearest shared grid column 57 px (delta 155 px) |
| A1 | accept-as-legacy | - | x=264 y=60 w=16 h=800 | x=264 y=60 w=16 h=800 | left edge at 264 px; nearest shared grid column 57 px (delta 207 px) |
| A1 | accept-as-legacy | - | x=294 y=60 w=20 h=800 | x=294 y=60 w=20 h=800 | left edge at 294 px; nearest shared grid column 483 px (delta 189 px) |
| A1 | accept-as-legacy | - | x=302 y=60 w=12 h=800 | x=302 y=60 w=12 h=800 | left edge at 302 px; nearest shared grid column 483 px (delta 181 px) |
| A1 | accept-as-legacy | - | x=436 y=8 w=38 h=48 | x=436 y=8 w=38 h=48 | left edge at 436 px; nearest shared grid column 483 px (delta 47 px) |
| A1 | accept-as-legacy | - | x=462 y=8 w=12 h=48 | x=462 y=8 w=12 h=48 | left edge at 462 px; nearest shared grid column 483 px (delta 21 px) |
| A1 | accept-as-legacy | - | x=468 y=60 w=12 h=800 | x=468 y=60 w=12 h=800 | left edge at 468 px; nearest shared grid column 483 px (delta 15 px) |
| T1 | accept-as-legacy | - | x=14 y=90 w=8 h=4 | x=14 y=90 w=8 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=14 y=245 w=8 h=4 | x=14 y=245 w=8 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | fix-later | - | x=16 y=864 w=32 h=32 | x=16 y=864 w=32 h=32 | text line height 32 px (1 component) → em ≈ 45.7 logical px; nearest ladder rung 30 px |

### `alarm-window-1.0-1500`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| M1 | fix-later | - | x=1469 y=0 w=1 h=64 | x=1469 y=0 w=1 h=64 | right margin 30.0 logical px (30 px at scale 1.0); nearest rung 32 px |
| A1 | accept-as-legacy | - | x=25 y=32 w=26 h=16 | x=25 y=32 w=26 h=16 | left edge at 25 px; no other left edge shares this column |
| A1 | accept-as-legacy | - | x=64 y=32 w=28 h=16 | x=64 y=32 w=28 h=16 | left edge at 64 px; no other left edge shares this column |

### `alarm-window-1.0-351`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| M1 | fix-later | - | x=320 y=0 w=1 h=64 | x=320 y=0 w=1 h=64 | right margin 30.0 logical px (30 px at scale 1.0); nearest rung 32 px |
| A1 | accept-as-legacy | - | x=25 y=24 w=26 h=32 | x=25 y=24 w=26 h=32 | left edge at 25 px; no other left edge shares this column |
| A1 | accept-as-legacy | - | x=64 y=24 w=28 h=32 | x=64 y=24 w=28 h=32 | left edge at 64 px; no other left edge shares this column |

### `alarm-window-1.0-600`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| M1 | fix-later | - | x=569 y=0 w=1 h=64 | x=569 y=0 w=1 h=64 | right margin 30.0 logical px (30 px at scale 1.0); nearest rung 32 px |
| A1 | accept-as-legacy | - | x=25 y=24 w=26 h=32 | x=25 y=24 w=26 h=32 | left edge at 25 px; no other left edge shares this column |
| A1 | accept-as-legacy | - | x=64 y=24 w=28 h=32 | x=64 y=24 w=28 h=32 | left edge at 64 px; no other left edge shares this column |

### `board-0.5-1000`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| C1 | accept-as-legacy | thumb | x=0 y=33 w=1 h=3 | x=0 y=66 w=2 h=6 | content run touches the left edge (extent 3 px along the edge) — extent 3 px inside the thumb band with a track-column signature (contiguous near-floor band 856 px = 95% of the edge through the run) |
| A1 | accept-as-legacy | - | x=230 y=4 w=28 h=24 | x=460 y=8 w=56 h=48 | left edge at 230 px; nearest shared grid column 12 px (delta 218 px) |
| A1 | accept-as-legacy | - | x=264 y=4 w=6 h=24 | x=528 y=8 w=12 h=48 | left edge at 264 px; nearest shared grid column 12 px (delta 252 px) |
| A1 | accept-as-legacy | - | x=271 y=4 w=16 h=24 | x=542 y=8 w=32 h=48 | left edge at 271 px; nearest shared grid column 12 px (delta 259 px) |
| A1 | accept-as-legacy | - | x=512 y=4 w=245 h=24 | x=1024 y=8 w=490 h=48 | left edge at 512 px; nearest shared grid column 12 px (delta 500 px) |
| A1 | accept-as-legacy | - | x=861 y=4 w=6 h=24 | x=1722 y=8 w=12 h=48 | left edge at 861 px; nearest shared grid column 12 px (delta 849 px) |
| A1 | accept-as-legacy | - | x=953 y=61 w=7 h=18 | x=1906 y=122 w=14 h=36 | left edge at 953 px; nearest shared grid column 12 px (delta 941 px) |
| A1 | accept-as-legacy | - | x=980 y=4 w=6 h=24 | x=1960 y=8 w=12 h=48 | left edge at 980 px; nearest shared grid column 12 px (delta 968 px) |
| A2 | fix-later | - | x=0 y=28 w=1000 h=4 | x=0 y=56 w=2000 h=8 | gap 4 px vs section median 8 px (delta 4 px) |
| A2 | fix-later | - | x=0 y=45 w=1000 h=16 | x=0 y=90 w=2000 h=32 | gap 16 px vs section median 8 px (delta 8 px) |
| A2 | fix-later | - | x=0 y=79 w=1000 h=3 | x=0 y=158 w=2000 h=6 | gap 3 px vs section median 8 px (delta 5 px) |
| G2 | fix-later | - | x=0.0 y=878.0 w=1000.0 h=10.0 | x=0 y=1756 w=2000 h=20 | off-ladder gap 10.0 window px (20.0 design-logical; nearest rung 16) between 'BoardLayout::add-task' and 'AppWindow::status' along the y axis |
| G2 | fix-later | - | x=283.0 y=0.0 w=10.0 h=900.0 | x=566 y=0 w=20 h=1800 | off-ladder gap 10.0 window px (20.0 design-logical; nearest rung 16) between 'Today' and 'Toolbar::inbox-chip' along the x axis |

### `board-0.5-1500`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| C1 | accept-as-legacy | thumb | x=0 y=33 w=1 h=3 | x=0 y=66 w=2 h=6 | content run touches the left edge (extent 3 px along the edge) — extent 3 px inside the thumb band with a track-column signature (contiguous near-floor band 856 px = 95% of the edge through the run) |
| A1 | accept-as-legacy | - | x=355 y=4 w=28 h=24 | x=710 y=8 w=56 h=48 | left edge at 355 px; nearest shared grid column 12 px (delta 343 px) |
| A1 | accept-as-legacy | - | x=389 y=4 w=6 h=24 | x=778 y=8 w=12 h=48 | left edge at 389 px; nearest shared grid column 12 px (delta 377 px) |
| A1 | accept-as-legacy | - | x=396 y=4 w=16 h=24 | x=792 y=8 w=32 h=48 | left edge at 396 px; nearest shared grid column 12 px (delta 384 px) |
| A1 | accept-as-legacy | - | x=762 y=4 w=370 h=24 | x=1524 y=8 w=740 h=48 | left edge at 762 px; nearest shared grid column 12 px (delta 750 px) |
| A1 | accept-as-legacy | - | x=1298 y=4 w=6 h=24 | x=2596 y=8 w=12 h=48 | left edge at 1298 px; nearest shared grid column 12 px (delta 1286 px) |
| A1 | accept-as-legacy | - | x=1453 y=62 w=7 h=16 | x=2906 y=124 w=14 h=32 | left edge at 1453 px; nearest shared grid column 12 px (delta 1441 px) |
| A1 | accept-as-legacy | - | x=1480 y=4 w=6 h=24 | x=2960 y=8 w=12 h=48 | left edge at 1480 px; nearest shared grid column 12 px (delta 1468 px) |
| A2 | fix-later | - | x=0 y=45 w=1500 h=17 | x=0 y=90 w=3000 h=34 | gap 17 px vs section median 13 px (delta 4 px) |
| A2 | accept-as-legacy | - | x=0 y=78 w=1500 h=4 | x=0 y=156 w=3000 h=8 | gap 4 px vs section median 13 px (delta 9 px) |
| G2 | fix-later | - | x=0.0 y=878.0 w=1500.0 h=10.0 | x=0 y=1756 w=3000 h=20 | off-ladder gap 10.0 window px (20.0 design-logical; nearest rung 16) between 'BoardLayout::add-task' and 'AppWindow::status' along the y axis |
| G2 | fix-later | - | x=408.0 y=0.0 w=10.0 h=900.0 | x=816 y=0 w=20 h=1800 | off-ladder gap 10.0 window px (20.0 design-logical; nearest rung 16) between 'Today' and 'Toolbar::inbox-chip' along the x axis |

### `board-0.5-600`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| C1 | accept-as-legacy | thumb | x=599 y=76 w=1 h=8 | x=1198 y=152 w=2 h=16 | content run touches the right edge (extent 8 px along the edge) — extent 8 px inside the thumb band with a track-column signature (contiguous near-floor band 848 px = 94% of the edge through the run) |
| C1 | accept-as-legacy | host-edge | x=0 y=56 w=1 h=12 | x=0 y=112 w=2 h=24 | content run touches the left edge (extent 12 px along the edge) — geometry witness 'Board' (BoardView) reaches the left edge fully inside the window and overlaps the run's span — the pixel run is a host at the edge, not an unexplained clip |
| C1 | accept-as-legacy | thumb | x=0 y=76 w=1 h=8 | x=0 y=152 w=2 h=16 | content run touches the left edge (extent 8 px along the edge) — extent 8 px inside the thumb band with a track-column signature (contiguous near-floor band 812 px = 90% of the edge through the run) |
| A1 | accept-as-legacy | - | x=28 y=882 w=214 h=16 | x=56 y=1764 w=428 h=32 | left edge at 28 px; nearest shared grid column 9 px (delta 19 px) |
| A1 | accept-as-legacy | - | x=206 y=882 w=36 h=16 | x=412 y=1764 w=72 h=32 | left edge at 206 px; nearest shared grid column 9 px (delta 197 px) |
| A1 | accept-as-legacy | - | x=334 y=882 w=6 h=16 | x=668 y=1764 w=12 h=32 | left edge at 334 px; nearest shared grid column 9 px (delta 325 px) |
| A1 | accept-as-legacy | - | x=513 y=4 w=28 h=24 | x=1026 y=8 w=56 h=48 | left edge at 513 px; nearest shared grid column 9 px (delta 504 px) |
| A1 | accept-as-legacy | - | x=547 y=4 w=6 h=24 | x=1094 y=8 w=12 h=48 | left edge at 547 px; nearest shared grid column 9 px (delta 538 px) |
| A1 | accept-as-legacy | - | x=554 y=4 w=16 h=24 | x=1108 y=8 w=32 h=48 | left edge at 554 px; nearest shared grid column 9 px (delta 545 px) |
| A1 | accept-as-legacy | - | x=580 y=4 w=6 h=24 | x=1160 y=8 w=12 h=48 | left edge at 580 px; nearest shared grid column 9 px (delta 571 px) |
| T1 | fix-later | - | x=8 y=882 w=16 h=16 | x=16 y=1764 w=32 h=32 | text line height 16 px (1 component) → em ≈ 45.7 logical px; nearest ladder rung 30 px |
| G1 | fix-later | - | x=2.0 y=35.5 w=596.0 h=13.0 | x=4 y=71 w=1192 h=26 | Button 'Boards' measures 13.0 window px on its min dimension (26.0 design-logical) |
| G2 | fix-later | - | x=0.0 y=48.5 w=600.0 h=3.0 | x=0 y=97 w=1200 h=6 | off-ladder gap 3.0 window px (6.0 design-logical; nearest rung 4) between 'dev' and 'BoardBar::baseline' along the y axis |
| G2 | fix-later | - | x=566.0 y=0.0 w=10.0 h=900.0 | x=1132 y=0 w=20 h=1800 | off-ladder gap 10.0 window px (20.0 design-logical; nearest rung 16) between 'Today' and 'Toolbar::menu-button' along the x axis |

### `board-1.0-1000`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| C1 | accept-as-legacy | thumb | x=0 y=68 w=1 h=4 | x=0 y=68 w=1 h=4 | content run touches the left edge (extent 4 px along the edge) — extent 4 px inside the thumb band with a track-column signature (contiguous near-floor band 813 px = 90% of the edge through the run) |
| A1 | accept-as-legacy | - | x=16 y=881 w=15 h=15 | x=16 y=881 w=15 h=15 | left edge at 16 px; nearest shared grid column 210 px (delta 194 px) |
| A1 | accept-as-legacy | - | x=907 y=120 w=13 h=40 | x=907 y=120 w=13 h=40 | left edge at 907 px; nearest shared grid column 323 px (delta 584 px) |
| A2 | fix-later | - | x=0 y=89 w=1000 h=14 | x=0 y=89 w=1000 h=14 | gap 14 px vs section median 8 px (delta 6 px) |
| A2 | fix-later | - | x=0 y=104 w=1000 h=16 | x=0 y=104 w=1000 h=16 | gap 16 px vs section median 8 px (delta 8 px) |
| A2 | fix-later | - | x=0 y=160 w=1000 h=4 | x=0 y=160 w=1000 h=4 | gap 4 px vs section median 8 px (delta 4 px) |
| Q1 | fix-now | - | x=0 y=62 w=10 h=12 | x=0 y=62 w=10 h=12 | ink RGB (27, 29, 36) on background RGB (29, 31, 38) → contrast 1.0:1; role class Body; scrim-recovered pair |
| Q1 | fix-now | - | x=150 y=62 w=12 h=12 | x=150 y=62 w=12 h=12 | ink RGB (27, 29, 36) on background RGB (29, 31, 38) → contrast 1.0:1; role class Body; scrim-recovered pair |
| G2 | fix-later | - | x=0.0 y=857.0 w=1000.0 h=20.0 | x=0 y=857 w=1000 h=20 | off-ladder gap 20.0 window px (20.0 design-logical; nearest rung 16) between 'BoardLayout::add-task' and 'AppWindow::status' along the y axis |
| G2 | fix-later | - | x=314.75 y=0.0 w=20.0 h=900.0 | x=315 y=0 w=20 h=900 | off-ladder gap 20.0 window px (20.0 design-logical; nearest rung 16) between 'Today' and 'Toolbar::inbox-chip' along the x axis |

### `board-1.0-1500`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| C1 | accept-as-legacy | thumb | x=0 y=68 w=1 h=4 | x=0 y=68 w=1 h=4 | content run touches the left edge (extent 4 px along the edge) — extent 4 px inside the thumb band with a track-column signature (contiguous near-floor band 813 px = 90% of the edge through the run) |
| A1 | accept-as-legacy | - | x=16 y=881 w=15 h=15 | x=16 y=881 w=15 h=15 | left edge at 16 px; no other left edge shares this column |
| A1 | accept-as-legacy | - | x=335 y=8 w=56 h=48 | x=335 y=8 w=56 h=48 | left edge at 335 px; no other left edge shares this column |
| A1 | accept-as-legacy | - | x=1407 y=121 w=13 h=38 | x=1407 y=121 w=13 h=38 | left edge at 1407 px; no other left edge shares this column |
| A2 | accept-as-legacy | - | x=0 y=67 w=1500 h=1 | x=0 y=67 w=1500 h=1 | gap 1 px vs section median 10 px (delta 9 px) |
| A2 | fix-later | - | x=0 y=89 w=1500 h=14 | x=0 y=89 w=1500 h=14 | gap 14 px vs section median 10 px (delta 4 px) |
| A2 | fix-later | - | x=0 y=104 w=1500 h=17 | x=0 y=104 w=1500 h=17 | gap 17 px vs section median 10 px (delta 7 px) |
| A2 | fix-later | - | x=0 y=159 w=1500 h=5 | x=0 y=159 w=1500 h=5 | gap 5 px vs section median 10 px (delta 5 px) |
| Q1 | fix-now | - | x=0 y=62 w=10 h=12 | x=0 y=62 w=10 h=12 | ink RGB (27, 29, 36) on background RGB (29, 31, 38) → contrast 1.0:1; role class Body; scrim-recovered pair |
| Q1 | fix-now | - | x=150 y=62 w=12 h=12 | x=150 y=62 w=12 h=12 | ink RGB (27, 29, 36) on background RGB (29, 31, 38) → contrast 1.0:1; role class Body; scrim-recovered pair |
| G2 | fix-later | - | x=0.0 y=857.0 w=1500.0 h=20.0 | x=0 y=857 w=1500 h=20 | off-ladder gap 20.0 window px (20.0 design-logical; nearest rung 16) between 'BoardLayout::add-task' and 'AppWindow::status' along the y axis |
| G2 | fix-later | - | x=439.75 y=0.0 w=20.0 h=900.0 | x=440 y=0 w=20 h=900 | off-ladder gap 20.0 window px (20.0 design-logical; nearest rung 16) between 'Today' and 'Toolbar::inbox-chip' along the x axis |

### `board-1.0-600`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| C1 | accept-as-legacy | host-edge | x=599 y=152 w=1 h=16 | x=599 y=152 w=1 h=16 | content run touches the right edge (extent 16 px along the edge) — geometry witness 'Board' (BoardView) reaches the right edge fully inside the window and overlaps the run's span — the pixel run is a host at the edge, not an unexplained clip |
| C1 | accept-as-legacy | host-edge | x=0 y=112 w=1 h=24 | x=0 y=112 w=1 h=24 | content run touches the left edge (extent 24 px along the edge) — geometry witness 'Board' (BoardView) reaches the left edge fully inside the window and overlaps the run's span — the pixel run is a host at the edge, not an unexplained clip |
| C1 | accept-as-legacy | host-edge | x=0 y=152 w=1 h=16 | x=0 y=152 w=1 h=16 | content run touches the left edge (extent 16 px along the edge) — geometry witness 'Board' (BoardView) reaches the left edge fully inside the window and overlaps the run's span — the pixel run is a host at the edge, not an unexplained clip |
| A1 | accept-as-legacy | - | x=16 y=864 w=32 h=32 | x=16 y=864 w=32 h=32 | left edge at 16 px; no other left edge shares this column |
| A1 | accept-as-legacy | - | x=212 y=864 w=71 h=32 | x=212 y=864 w=71 h=32 | left edge at 212 px; no other left edge shares this column |
| A1 | accept-as-legacy | - | x=427 y=8 w=56 h=48 | x=427 y=8 w=56 h=48 | left edge at 427 px; no other left edge shares this column |
| A2 | fix-later | - | x=0 y=56 w=600 h=12 | x=0 y=56 w=600 h=12 | gap 12 px vs section median 4 px (delta 8 px) |
| T1 | fix-later | - | x=16 y=864 w=32 h=32 | x=16 y=864 w=32 h=32 | text line height 32 px (1 component) → em ≈ 45.7 logical px; nearest ladder rung 30 px |
| G1 | fix-later | - | x=4.0 y=71.5 w=592.0 h=25.0 | x=4 y=72 w=592 h=25 | Button 'Boards' measures 25.0 window px on its min dimension (25.0 design-logical) |
| G2 | fix-later | - | x=0.0 y=96.5 w=600.0 h=6.0 | x=0 y=96 w=600 h=6 | off-ladder gap 6.5 window px (6.5 design-logical; nearest rung 8) between 'dev' and 'BoardBar::baseline' along the y axis |
| G2 | fix-later | - | x=532.0 y=0.0 w=20.0 h=900.0 | x=532 y=0 w=20 h=900 | off-ladder gap 20.0 window px (20.0 design-logical; nearest rung 16) between 'Today' and 'Toolbar::menu-button' along the x axis |

### `board-1.5-1000`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| C1 | accept-as-legacy | thumb | x=0 y=103 w=1 h=5 | x=0 y=69 w=1 h=3 | content run touches the left edge (extent 5 px along the edge) — extent 5 px inside the thumb band with a track-column signature (contiguous near-floor band 770 px = 86% of the edge through the run) |
| A1 | accept-as-legacy | - | x=30 y=246 w=862 h=48 | x=20 y=164 w=575 h=32 | left edge at 30 px; no other left edge shares this column |
| A1 | accept-as-legacy | - | x=190 y=12 w=83 h=72 | x=127 y=8 w=55 h=48 | left edge at 190 px; no other left edge shares this column |
| A1 | accept-as-legacy | - | x=861 y=180 w=19 h=60 | x=574 y=120 w=13 h=40 | left edge at 861 px; no other left edge shares this column |
| A2 | fix-later | - | x=0 y=135 w=1000 h=19 | x=0 y=90 w=667 h=13 | gap 19 px vs section median 12 px (delta 7 px) |
| A2 | accept-as-legacy | - | x=0 y=156 w=1000 h=24 | x=0 y=104 w=667 h=16 | gap 24 px vs section median 12 px (delta 12 px) |
| A2 | fix-later | - | x=0 y=240 w=1000 h=6 | x=0 y=160 w=667 h=4 | gap 6 px vs section median 12 px (delta 6 px) |
| Q1 | fix-now | - | x=0 y=94 w=14 h=16 | x=0 y=63 w=9 h=11 | ink RGB (27, 29, 36) on background RGB (29, 31, 38) → contrast 1.0:1; role class Body; scrim-recovered pair |
| Q1 | fix-now | - | x=226 y=94 w=16 h=16 | x=151 y=63 w=11 h=11 | ink RGB (27, 29, 36) on background RGB (29, 31, 38) → contrast 1.0:1; role class Body; scrim-recovered pair |
| G2 | fix-later | - | x=0.0 y=836.0 w=1000.0 h=30.0 | x=0 y=557 w=667 h=20 | off-ladder gap 30.0 window px (20.0 design-logical; nearest rung 16) between 'BoardLayout::add-task' and 'AppWindow::status' along the y axis |
| G2 | fix-later | - | x=346.0 y=0.0 w=30.0 h=900.0 | x=231 y=0 w=20 h=600 | off-ladder gap 30.0 window px (20.0 design-logical; nearest rung 16) between 'Today' and 'Toolbar::inbox-chip' along the x axis |

### `board-1.5-1500`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| C1 | accept-as-legacy | thumb | x=0 y=103 w=1 h=5 | x=0 y=69 w=1 h=3 | content run touches the left edge (extent 5 px along the edge) — extent 5 px inside the thumb band with a track-column signature (contiguous near-floor band 770 px = 86% of the edge through the run) |
| A1 | accept-as-legacy | - | x=1361 y=180 w=19 h=60 | x=907 y=120 w=13 h=40 | left edge at 1361 px; nearest shared grid column 315 px (delta 1046 px) |
| A2 | fix-later | - | x=0 y=135 w=1500 h=19 | x=0 y=90 w=1000 h=13 | gap 19 px vs section median 14 px (delta 5 px) |
| A2 | accept-as-legacy | - | x=0 y=156 w=1500 h=24 | x=0 y=104 w=1000 h=16 | gap 24 px vs section median 14 px (delta 10 px) |
| A2 | fix-later | - | x=0 y=240 w=1500 h=6 | x=0 y=160 w=1000 h=4 | gap 6 px vs section median 14 px (delta 8 px) |
| Q1 | fix-now | - | x=0 y=94 w=14 h=16 | x=0 y=63 w=9 h=11 | ink RGB (27, 29, 36) on background RGB (29, 31, 38) → contrast 1.0:1; role class Body; scrim-recovered pair |
| Q1 | fix-now | - | x=226 y=94 w=16 h=16 | x=151 y=63 w=11 h=11 | ink RGB (27, 29, 36) on background RGB (29, 31, 38) → contrast 1.0:1; role class Body; scrim-recovered pair |
| G2 | fix-later | - | x=0.0 y=836.0 w=1500.0 h=30.0 | x=0 y=557 w=1000 h=20 | off-ladder gap 30.0 window px (20.0 design-logical; nearest rung 16) between 'BoardLayout::add-task' and 'AppWindow::status' along the y axis |
| G2 | fix-later | - | x=471.0 y=0.0 w=30.0 h=900.0 | x=314 y=0 w=20 h=600 | off-ladder gap 30.0 window px (20.0 design-logical; nearest rung 16) between 'Today' and 'Toolbar::inbox-chip' along the x axis |

### `board-2.0-1000`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| C1 | accept-as-legacy | thumb | x=0 y=138 w=1 h=6 | x=0 y=69 w=0 h=3 | content run touches the left edge (extent 6 px along the edge) — extent 6 px inside the thumb band with a track-column signature (contiguous near-floor band 726 px = 81% of the edge through the run) |
| A1 | accept-as-legacy | - | x=40 y=328 w=816 h=64 | x=20 y=164 w=408 h=32 | left edge at 40 px; nearest shared grid column 814 px (delta 774 px) |
| A1 | accept-as-legacy | - | x=170 y=16 w=111 h=96 | x=85 y=8 w=56 h=48 | left edge at 170 px; nearest shared grid column 814 px (delta 644 px) |
| A2 | accept-as-legacy | - | x=0 y=112 w=1000 h=16 | x=0 y=56 w=500 h=8 | gap 16 px vs section median 26 px (delta 10 px) |
| A2 | accept-as-legacy | - | x=0 y=144 w=1000 h=13 | x=0 y=72 w=500 h=6 | gap 13 px vs section median 26 px (delta 13 px) |
| A2 | fix-later | - | x=0 y=208 w=1000 h=32 | x=0 y=104 w=500 h=16 | gap 32 px vs section median 26 px (delta 6 px) |
| A2 | accept-as-legacy | - | x=0 y=320 w=1000 h=8 | x=0 y=160 w=500 h=4 | gap 8 px vs section median 26 px (delta 18 px) |
| A2 | accept-as-legacy | - | x=0 y=392 w=1000 h=133 | x=0 y=196 w=500 h=66 | gap 133 px vs section median 26 px (delta 107 px) |
| Q1 | fix-now | - | x=0 y=126 w=18 h=20 | x=0 y=63 w=9 h=10 | ink RGB (27, 29, 36) on background RGB (29, 31, 38) → contrast 1.0:1; role class Body; scrim-recovered pair |
| Q1 | fix-now | - | x=302 y=126 w=20 h=20 | x=151 y=63 w=10 h=10 | ink RGB (27, 29, 36) on background RGB (29, 31, 38) → contrast 1.0:1; role class Body; scrim-recovered pair |
| G2 | fix-later | - | x=0.0 y=814.0 w=1000.0 h=40.0 | x=0 y=407 w=500 h=20 | off-ladder gap 40.0 window px (20.0 design-logical; nearest rung 16) between 'BoardLayout::add-task' and 'AppWindow::status' along the y axis |
| G2 | fix-later | - | x=377.75 y=0.0 w=40.0 h=900.0 | x=189 y=0 w=20 h=450 | off-ladder gap 40.0 window px (20.0 design-logical; nearest rung 16) between 'Today' and 'Toolbar::inbox-chip' along the x axis |
| G2 | fix-later | - | x=632.0 y=0.0 w=182.0 h=900.0 | x=316 y=0 w=91 h=450 | off-ladder gap 182.0 window px (91.0 design-logical; nearest rung 96) between 'board' and '1' along the x axis |

### `board-2.0-1500`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| C1 | accept-as-legacy | thumb | x=0 y=138 w=1 h=6 | x=0 y=69 w=0 h=3 | content run touches the left edge (extent 6 px along the edge) — extent 6 px inside the thumb band with a track-column signature (contiguous near-floor band 726 px = 81% of the edge through the run) |
| A1 | accept-as-legacy | - | x=40 y=328 w=1316 h=64 | x=20 y=164 w=658 h=32 | left edge at 40 px; no other left edge shares this column |
| A1 | accept-as-legacy | - | x=295 y=16 w=111 h=96 | x=148 y=8 w=56 h=48 | left edge at 295 px; no other left edge shares this column |
| A1 | accept-as-legacy | - | x=1314 y=240 w=26 h=80 | x=657 y=120 w=13 h=40 | left edge at 1314 px; no other left edge shares this column |
| A2 | accept-as-legacy | - | x=0 y=112 w=1500 h=16 | x=0 y=56 w=750 h=8 | gap 16 px vs section median 26 px (delta 10 px) |
| A2 | accept-as-legacy | - | x=0 y=143 w=1500 h=14 | x=0 y=72 w=750 h=7 | gap 14 px vs section median 26 px (delta 12 px) |
| A2 | fix-later | - | x=0 y=208 w=1500 h=32 | x=0 y=104 w=750 h=16 | gap 32 px vs section median 26 px (delta 6 px) |
| A2 | accept-as-legacy | - | x=0 y=320 w=1500 h=8 | x=0 y=160 w=750 h=4 | gap 8 px vs section median 26 px (delta 18 px) |
| A2 | accept-as-legacy | - | x=0 y=392 w=1500 h=133 | x=0 y=196 w=750 h=66 | gap 133 px vs section median 26 px (delta 107 px) |
| Q1 | fix-now | - | x=0 y=126 w=18 h=20 | x=0 y=63 w=9 h=10 | ink RGB (27, 29, 36) on background RGB (29, 31, 38) → contrast 1.0:1; role class Body; scrim-recovered pair |
| Q1 | fix-now | - | x=302 y=126 w=20 h=20 | x=151 y=63 w=10 h=10 | ink RGB (27, 29, 36) on background RGB (29, 31, 38) → contrast 1.0:1; role class Body; scrim-recovered pair |
| G2 | fix-later | - | x=0.0 y=814.0 w=1500.0 h=40.0 | x=0 y=407 w=750 h=20 | off-ladder gap 40.0 window px (20.0 design-logical; nearest rung 16) between 'BoardLayout::add-task' and 'AppWindow::status' along the y axis |
| G2 | fix-later | - | x=502.75 y=0.0 w=40.0 h=900.0 | x=251 y=0 w=20 h=450 | off-ladder gap 40.0 window px (20.0 design-logical; nearest rung 16) between 'Today' and 'Toolbar::inbox-chip' along the x axis |

### `board-3.0-1000`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| C1 | accept-as-legacy | thumb | x=999 y=309 w=1 h=3 | x=333 y=103 w=0 h=1 | content run touches the right edge (extent 3 px along the edge) — extent 3 px inside the thumb band with a track-column signature (contiguous near-floor band 640 px = 71% of the edge through the run) |
| C1 | accept-as-legacy | thumb | x=0 y=209 w=1 h=7 | x=0 y=70 w=0 h=2 | content run touches the left edge (extent 7 px along the edge) — extent 7 px inside the thumb band with a track-column signature (contiguous near-floor band 640 px = 71% of the edge through the run) |
| A1 | accept-as-legacy | - | x=60 y=492 w=724 h=98 | x=20 y=164 w=241 h=33 | left edge at 60 px; nearest shared grid column 145 px (delta 85 px) |
| A1 | accept-as-legacy | - | x=555 y=192 w=110 h=120 | x=185 y=64 w=37 h=40 | left edge at 555 px; nearest shared grid column 150 px (delta 405 px) |
| A1 | accept-as-legacy | - | x=722 y=360 w=38 h=120 | x=241 y=120 w=13 h=40 | left edge at 722 px; nearest shared grid column 150 px (delta 572 px) |
| A2 | accept-as-legacy | - | x=0 y=168 w=1000 h=24 | x=0 y=56 w=333 h=8 | gap 24 px vs section median 48 px (delta 24 px) |
| A2 | accept-as-legacy | - | x=0 y=480 w=1000 h=12 | x=0 y=160 w=333 h=4 | gap 12 px vs section median 48 px (delta 36 px) |
| A2 | accept-as-legacy | - | x=0 y=590 w=1000 h=98 | x=0 y=197 w=333 h=33 | gap 98 px vs section median 48 px (delta 50 px) |
| A2 | accept-as-legacy | - | x=0 y=736 w=1000 h=108 | x=0 y=245 w=333 h=36 | gap 108 px vs section median 48 px (delta 60 px) |
| T1 | accept-as-legacy | - | x=884 y=54 w=28 h=3 | x=295 y=18 w=9 h=1 | text line height 3 px (1 component) → em ≈ 1.4 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=884 y=64 w=28 h=4 | x=295 y=21 w=9 h=1 | text line height 4 px (1 component) → em ≈ 1.9 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=884 y=75 w=28 h=3 | x=295 y=25 w=9 h=1 | text line height 3 px (1 component) → em ≈ 1.4 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=53 y=108 w=51 h=11 | x=18 y=36 w=17 h=4 | text line height 11 px (3 components) → em ≈ 5.2 logical px; nearest ladder rung 11 px |
| Q1 | fix-now | - | x=515 y=22 w=29 h=44 | x=172 y=7 w=10 h=15 | ink RGB (65, 71, 88) on background RGB (47, 51, 62) → contrast 1.4:1; role class Body; scrim-recovered pair |
| Q1 | fix-now | - | x=0 y=190 w=26 h=28 | x=0 y=63 w=9 h=9 | ink RGB (27, 29, 36) on background RGB (29, 31, 38) → contrast 1.0:1; role class Body; scrim-recovered pair |
| Q1 | fix-now | - | x=454 y=190 w=28 h=28 | x=151 y=63 w=9 h=9 | ink RGB (27, 29, 36) on background RGB (29, 31, 38) → contrast 1.0:1; role class Body; scrim-recovered pair |

### `board-3.0-1500`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| C1 | accept-as-legacy | thumb | x=1499 y=309 w=1 h=3 | x=500 y=103 w=0 h=1 | content run touches the right edge (extent 3 px along the edge) — extent 3 px inside the thumb band with a track-column signature (contiguous near-floor band 640 px = 71% of the edge through the run) |
| C1 | accept-as-legacy | thumb | x=0 y=209 w=1 h=7 | x=0 y=70 w=0 h=2 | content run touches the left edge (extent 7 px along the edge) — extent 7 px inside the thumb band with a track-column signature (contiguous near-floor band 640 px = 71% of the edge through the run) |
| A1 | accept-as-legacy | - | x=60 y=492 w=1224 h=96 | x=20 y=164 w=408 h=32 | left edge at 60 px; nearest shared grid column 1222 px (delta 1162 px) |
| A1 | accept-as-legacy | - | x=254 y=24 w=166 h=144 | x=85 y=8 w=55 h=48 | left edge at 254 px; nearest shared grid column 1222 px (delta 968 px) |
| A2 | accept-as-legacy | - | x=0 y=168 w=1500 h=24 | x=0 y=56 w=500 h=8 | gap 24 px vs section median 40 px (delta 16 px) |
| A2 | accept-as-legacy | - | x=0 y=216 w=1500 h=20 | x=0 y=72 w=500 h=7 | gap 20 px vs section median 40 px (delta 20 px) |
| A2 | fix-later | - | x=0 y=312 w=1500 h=48 | x=0 y=104 w=500 h=16 | gap 48 px vs section median 40 px (delta 8 px) |
| A2 | accept-as-legacy | - | x=0 y=480 w=1500 h=12 | x=0 y=160 w=500 h=4 | gap 12 px vs section median 40 px (delta 28 px) |
| A2 | accept-as-legacy | - | x=0 y=588 w=1500 h=121 | x=0 y=196 w=500 h=40 | gap 121 px vs section median 40 px (delta 81 px) |
| A2 | accept-as-legacy | - | x=0 y=715 w=1500 h=129 | x=0 y=238 w=500 h=43 | gap 129 px vs section median 40 px (delta 89 px) |
| T1 | accept-as-legacy | - | x=1384 y=54 w=28 h=3 | x=461 y=18 w=9 h=1 | text line height 3 px (1 component) → em ≈ 1.4 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=1384 y=64 w=28 h=4 | x=461 y=21 w=9 h=1 | text line height 4 px (1 component) → em ≈ 1.9 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=1384 y=75 w=28 h=3 | x=461 y=25 w=9 h=1 | text line height 3 px (1 component) → em ≈ 1.4 logical px; nearest ladder rung 11 px |
| Q1 | fix-now | - | x=0 y=190 w=26 h=28 | x=0 y=63 w=9 h=9 | ink RGB (27, 29, 36) on background RGB (29, 31, 38) → contrast 1.0:1; role class Body; scrim-recovered pair |
| Q1 | fix-now | - | x=454 y=190 w=28 h=28 | x=151 y=63 w=9 h=9 | ink RGB (27, 29, 36) on background RGB (29, 31, 38) → contrast 1.0:1; role class Body; scrim-recovered pair |

### `board-3.0-600`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| C1 | accept-as-legacy | thumb | x=599 y=309 w=1 h=3 | x=200 y=103 w=0 h=1 | content run touches the right edge (extent 3 px along the edge) — extent 3 px inside the thumb band with a track-column signature (contiguous near-floor band 259 px = 29% of the edge through the run) |
| C1 | accept-as-legacy | real-clip | x=599 y=456 w=1 h=48 | x=200 y=152 w=0 h=16 | content run touches the right edge (extent 48 px along the edge) — extent 48 px at/above the 12 px severing floor |
| C1 | accept-as-legacy | chrome-speck | x=0 y=309 w=1 h=3 | x=0 y=103 w=0 h=1 | content run touches the left edge (extent 3 px along the edge) — sub-severing extent 3 px at the chrome scale with no track-column signature (near-floor band 144 px = 16% of the edge) |
| C1 | accept-as-legacy | real-clip | x=0 y=336 w=1 h=72 | x=0 y=112 w=0 h=24 | content run touches the left edge (extent 72 px along the edge) — extent 72 px at/above the 12 px severing floor |
| C1 | accept-as-legacy | real-clip | x=0 y=456 w=1 h=48 | x=0 y=152 w=0 h=16 | content run touches the left edge (extent 48 px along the edge) — extent 48 px at/above the 12 px severing floor |
| A1 | accept-as-legacy | - | x=145 y=24 w=166 h=144 | x=48 y=8 w=55 h=48 | left edge at 145 px; no other left edge shares this column |
| A1 | accept-as-legacy | - | x=266 y=792 w=211 h=96 | x=89 y=264 w=70 h=32 | left edge at 266 px; no other left edge shares this column |
| A2 | accept-as-legacy | - | x=0 y=300 w=600 h=9 | x=0 y=100 w=200 h=3 | gap 9 px vs section median 36 px (delta 27 px) |
| A2 | accept-as-legacy | - | x=0 y=312 w=600 h=12 | x=0 y=104 w=200 h=4 | gap 12 px vs section median 36 px (delta 24 px) |
| A2 | accept-as-legacy | - | x=0 y=420 w=600 h=12 | x=0 y=140 w=200 h=4 | gap 12 px vs section median 36 px (delta 24 px) |
| A2 | accept-as-legacy | - | x=0 y=528 w=600 h=168 | x=0 y=176 w=200 h=56 | gap 168 px vs section median 36 px (delta 132 px) |
| A2 | accept-as-legacy | - | x=0 y=744 w=600 h=48 | x=0 y=248 w=200 h=16 | gap 48 px vs section median 36 px (delta 12 px) |
| T1 | accept-as-legacy | - | x=545 y=54 w=28 h=3 | x=182 y=18 w=9 h=1 | text line height 3 px (1 component) → em ≈ 1.4 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=545 y=64 w=28 h=4 | x=182 y=21 w=9 h=1 | text line height 4 px (1 component) → em ≈ 1.9 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=545 y=75 w=28 h=3 | x=182 y=25 w=9 h=1 | text line height 3 px (1 component) → em ≈ 1.4 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=53 y=108 w=51 h=11 | x=18 y=36 w=17 h=4 | text line height 11 px (3 components) → em ≈ 5.2 logical px; nearest ladder rung 11 px |
| T1 | fix-later | - | x=48 y=792 w=96 h=96 | x=16 y=264 w=32 h=32 | text line height 96 px (1 component) → em ≈ 45.7 logical px; nearest ladder rung 30 px |

### `board-drag-indicator-1.0-1000`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| C1 | accept-as-legacy | thumb | x=0 y=68 w=1 h=4 | x=0 y=68 w=1 h=4 | content run touches the left edge (extent 4 px along the edge) — extent 4 px inside the thumb band with a track-column signature (contiguous near-floor band 398 px = 44% of the edge through the run) |
| M1 | accept-as-legacy | - | x=0 y=501 w=1000 h=1 | x=0 y=501 w=1000 h=1 | bottom margin 398.0 logical px (398 px at scale 1.0); nearest rung 96 px |
| A1 | fix-later | - | x=16 y=466 w=17 h=17 | x=16 y=466 w=17 h=17 | left edge at 16 px; nearest shared grid column 20 px (delta 4 px) |
| A1 | accept-as-legacy | - | x=136 y=490 w=46 h=12 | x=136 y=490 w=46 h=12 | left edge at 136 px; nearest shared grid column 210 px (delta 74 px) |
| A1 | accept-as-legacy | - | x=339 y=490 w=69 h=12 | x=339 y=490 w=69 h=12 | left edge at 339 px; nearest shared grid column 323 px (delta 16 px) |
| A1 | accept-as-legacy | - | x=391 y=490 w=17 h=12 | x=391 y=490 w=17 h=12 | left edge at 391 px; nearest shared grid column 323 px (delta 68 px) |
| A1 | accept-as-legacy | - | x=436 y=490 w=68 h=12 | x=436 y=490 w=68 h=12 | left edge at 436 px; nearest shared grid column 323 px (delta 113 px) |
| A1 | accept-as-legacy | - | x=477 y=490 w=27 h=12 | x=477 y=490 w=27 h=12 | left edge at 477 px; nearest shared grid column 323 px (delta 154 px) |
| A1 | accept-as-legacy | - | x=528 y=490 w=52 h=12 | x=528 y=490 w=52 h=12 | left edge at 528 px; nearest shared grid column 323 px (delta 205 px) |
| A1 | accept-as-legacy | - | x=545 y=490 w=35 h=12 | x=545 y=490 w=35 h=12 | left edge at 545 px; nearest shared grid column 323 px (delta 222 px) |
| A1 | accept-as-legacy | - | x=660 y=490 w=20 h=12 | x=660 y=490 w=20 h=12 | left edge at 660 px; nearest shared grid column 323 px (delta 337 px) |
| A2 | fix-later | - | x=0 y=56 w=1000 h=8 | x=0 y=56 w=1000 h=8 | gap 8 px vs section median 14 px (delta 6 px) |
| A2 | fix-later | - | x=0 y=72 w=1000 h=6 | x=0 y=72 w=1000 h=6 | gap 6 px vs section median 14 px (delta 8 px) |
| A2 | accept-as-legacy | - | x=0 y=160 w=1000 h=4 | x=0 y=160 w=1000 h=4 | gap 4 px vs section median 14 px (delta 10 px) |
| A2 | accept-as-legacy | - | x=0 y=196 w=1000 h=84 | x=0 y=196 w=1000 h=84 | gap 84 px vs section median 14 px (delta 70 px) |
| A2 | accept-as-legacy | - | x=0 y=423 w=1000 h=43 | x=0 y=423 w=1000 h=43 | gap 43 px vs section median 23 px (delta 20 px) |
| A2 | accept-as-legacy | - | x=0 y=483 w=1000 h=7 | x=0 y=483 w=1000 h=7 | gap 7 px vs section median 23 px (delta 16 px) |
| T1 | fix-later | - | x=16 y=466 w=17 h=17 | x=16 y=466 w=17 h=17 | text line height 17 px (1 component) → em ≈ 24.3 logical px; nearest ladder rung 20 px |
| T1 | fix-later | - | x=920 y=466 w=16 h=17 | x=920 y=466 w=16 h=17 | text line height 17 px (2 components) → em ≈ 24.3 logical px; nearest ladder rung 20 px |
| T1 | accept-as-legacy | - | x=517 y=497 w=2 h=4 | x=517 y=497 w=2 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| Q1 | fix-now | - | x=0 y=62 w=10 h=12 | x=0 y=62 w=10 h=12 | ink RGB (27, 29, 36) on background RGB (29, 31, 38) → contrast 1.0:1; role class Body; scrim-recovered pair |
| Q1 | fix-now | - | x=150 y=62 w=12 h=12 | x=150 y=62 w=12 h=12 | ink RGB (27, 29, 36) on background RGB (29, 31, 38) → contrast 1.0:1; role class Body; scrim-recovered pair |

### `board-empty-1.0-1000`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| C1 | accept-as-legacy | thumb | x=0 y=383 w=1 h=4 | x=0 y=383 w=1 h=4 | content run touches the left edge (extent 4 px along the edge) — extent 4 px inside the thumb band with a track-column signature (contiguous near-floor band 813 px = 90% of the edge through the run) |
| A1 | accept-as-legacy | - | x=54 y=8 w=18 h=48 | x=54 y=8 w=18 h=48 | left edge at 54 px; nearest shared grid column 17 px (delta 37 px) |
| A1 | accept-as-legacy | - | x=226 y=8 w=56 h=48 | x=226 y=8 w=56 h=48 | left edge at 226 px; nearest shared grid column 17 px (delta 209 px) |
| A1 | accept-as-legacy | - | x=404 y=530 w=193 h=32 | x=404 y=530 w=193 h=32 | left edge at 404 px; nearest shared grid column 548 px (delta 144 px) |
| A1 | accept-as-legacy | - | x=436 y=486 w=128 h=32 | x=436 y=486 w=128 h=32 | left edge at 436 px; nearest shared grid column 548 px (delta 112 px) |
| A1 | accept-as-legacy | - | x=483 y=435 w=13 h=13 | x=483 y=435 w=13 h=13 | left edge at 483 px; nearest shared grid column 548 px (delta 65 px) |
| Q1 | fix-now | - | x=0 y=377 w=10 h=12 | x=0 y=377 w=10 h=12 | ink RGB (27, 29, 36) on background RGB (29, 31, 38) → contrast 1.0:1; role class Body; scrim-recovered pair |
| Q1 | fix-now | - | x=150 y=377 w=12 h=12 | x=150 y=377 w=12 h=12 | ink RGB (27, 29, 36) on background RGB (29, 31, 38) → contrast 1.0:1; role class Body; scrim-recovered pair |

### `board-light-0.5-600`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| M1 | fix-later | - | x=594 y=0 w=1 h=900 | x=1188 y=0 w=2 h=1800 | right margin 10.0 logical px (5 px at scale 0.5); nearest rung 8 px |
| A1 | accept-as-legacy | - | x=61 y=75 w=20 h=9 | x=122 y=150 w=40 h=18 | left edge at 61 px; nearest shared grid column 28 px (delta 33 px) |
| A1 | accept-as-legacy | - | x=67 y=75 w=14 h=9 | x=134 y=150 w=28 h=18 | left edge at 67 px; nearest shared grid column 28 px (delta 39 px) |
| A1 | accept-as-legacy | - | x=83 y=75 w=16 h=9 | x=166 y=150 w=32 h=18 | left edge at 83 px; nearest shared grid column 28 px (delta 55 px) |
| A1 | accept-as-legacy | - | x=101 y=75 w=43 h=9 | x=202 y=150 w=86 h=18 | left edge at 101 px; nearest shared grid column 28 px (delta 73 px) |
| A1 | accept-as-legacy | - | x=117 y=75 w=27 h=9 | x=234 y=150 w=54 h=18 | left edge at 117 px; nearest shared grid column 28 px (delta 89 px) |
| A1 | accept-as-legacy | - | x=131 y=75 w=13 h=9 | x=262 y=150 w=26 h=18 | left edge at 131 px; nearest shared grid column 28 px (delta 103 px) |
| A1 | accept-as-legacy | - | x=134 y=75 w=10 h=9 | x=268 y=150 w=20 h=18 | left edge at 134 px; nearest shared grid column 28 px (delta 106 px) |
| A1 | accept-as-legacy | - | x=162 y=75 w=18 h=9 | x=324 y=150 w=36 h=18 | left edge at 162 px; nearest shared grid column 28 px (delta 134 px) |
| A1 | accept-as-legacy | - | x=182 y=75 w=27 h=9 | x=364 y=150 w=54 h=18 | left edge at 182 px; nearest shared grid column 28 px (delta 154 px) |
| A1 | accept-as-legacy | - | x=208 y=882 w=16 h=16 | x=416 y=1764 w=32 h=32 | left edge at 208 px; nearest shared grid column 28 px (delta 180 px) |
| A1 | accept-as-legacy | - | x=334 y=882 w=6 h=16 | x=668 y=1764 w=12 h=32 | left edge at 334 px; nearest shared grid column 28 px (delta 306 px) |
| A1 | accept-as-legacy | - | x=517 y=8 w=20 h=13 | x=1034 y=16 w=40 h=26 | left edge at 517 px; nearest shared grid column 28 px (delta 489 px) |
| A1 | accept-as-legacy | - | x=547 y=8 w=23 h=13 | x=1094 y=16 w=46 h=26 | left edge at 547 px; nearest shared grid column 28 px (delta 519 px) |
| A1 | accept-as-legacy | - | x=580 y=8 w=6 h=13 | x=1160 y=16 w=12 h=26 | left edge at 580 px; nearest shared grid column 28 px (delta 552 px) |
| A2 | fix-later | - | x=0 y=6 w=600 h=2 | x=0 y=12 w=1200 h=4 | gap 2 px vs section median 10 px (delta 8 px) |
| A2 | fix-later | - | x=0 y=21 w=600 h=5 | x=0 y=42 w=1200 h=10 | gap 5 px vs section median 10 px (delta 5 px) |
| A2 | accept-as-legacy | - | x=0 y=40 w=600 h=1 | x=0 y=80 w=1200 h=2 | gap 1 px vs section median 10 px (delta 9 px) |
| A2 | fix-later | - | x=0 y=45 w=600 h=15 | x=0 y=90 w=1200 h=30 | gap 15 px vs section median 10 px (delta 5 px) |
| T1 | fix-later | - | x=8 y=882 w=16 h=16 | x=16 y=1764 w=32 h=32 | text line height 16 px (1 component) → em ≈ 45.7 logical px; nearest ladder rung 30 px |

### `board-light-1.0-1000`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| A1 | accept-as-legacy | - | x=16 y=881 w=15 h=15 | x=16 y=881 w=15 h=15 | left edge at 16 px; nearest shared grid column 50 px (delta 34 px) |
| A1 | accept-as-legacy | - | x=76 y=171 w=80 h=17 | x=76 y=171 w=80 h=17 | left edge at 76 px; nearest shared grid column 50 px (delta 26 px) |
| A1 | accept-as-legacy | - | x=185 y=78 w=37 h=12 | x=185 y=78 w=37 h=12 | left edge at 185 px; nearest shared grid column 166 px (delta 19 px) |
| A1 | accept-as-legacy | - | x=219 y=24 w=38 h=16 | x=219 y=24 w=38 h=16 | left edge at 219 px; nearest shared grid column 211 px (delta 8 px) |
| A1 | accept-as-legacy | - | x=222 y=171 w=39 h=17 | x=222 y=171 w=39 h=17 | left edge at 222 px; nearest shared grid column 211 px (delta 11 px) |
| A1 | accept-as-legacy | - | x=244 y=24 w=13 h=16 | x=244 y=24 w=13 h=16 | left edge at 244 px; nearest shared grid column 211 px (delta 33 px) |
| A1 | accept-as-legacy | - | x=305 y=171 w=46 h=17 | x=305 y=171 w=46 h=17 | left edge at 305 px; nearest shared grid column 321 px (delta 16 px) |
| A1 | accept-as-legacy | - | x=425 y=171 w=13 h=17 | x=425 y=171 w=13 h=17 | left edge at 425 px; nearest shared grid column 323 px (delta 102 px) |
| A1 | accept-as-legacy | - | x=484 y=171 w=27 h=17 | x=484 y=171 w=27 h=17 | left edge at 484 px; nearest shared grid column 323 px (delta 161 px) |
| A1 | accept-as-legacy | - | x=565 y=8 w=15 h=15 | x=565 y=8 w=15 h=15 | left edge at 565 px; nearest shared grid column 323 px (delta 242 px) |
| A2 | accept-as-legacy | - | x=0 y=23 w=1000 h=1 | x=0 y=23 w=1000 h=1 | gap 1 px vs section median 13 px (delta 12 px) |
| A2 | fix-later | - | x=0 y=56 w=1000 h=9 | x=0 y=56 w=1000 h=9 | gap 9 px vs section median 13 px (delta 4 px) |
| A2 | accept-as-legacy | - | x=0 y=68 w=1000 h=1 | x=0 y=68 w=1000 h=1 | gap 1 px vs section median 13 px (delta 12 px) |
| A2 | fix-later | - | x=0 y=70 w=1000 h=8 | x=0 y=70 w=1000 h=8 | gap 8 px vs section median 13 px (delta 5 px) |
| A2 | accept-as-legacy | - | x=0 y=104 w=1000 h=33 | x=0 y=104 w=1000 h=33 | gap 33 px vs section median 13 px (delta 20 px) |
| A2 | accept-as-legacy | - | x=0 y=146 w=1000 h=25 | x=0 y=146 w=1000 h=25 | gap 25 px vs section median 13 px (delta 12 px) |
| T1 | accept-as-legacy | - | x=210 y=8 w=4 h=4 | x=210 y=8 w=4 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=210 y=52 w=4 h=4 | x=210 y=52 w=4 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |

### `board-overflow-1.0-1000`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| C1 | fix-now | real-clip | x=999 y=164 w=1 h=32 | x=999 y=164 w=1 h=32 | content run touches the right edge (extent 32 px along the edge) — extent 32 px at/above the 12 px severing floor |
| C1 | accept-as-legacy | thumb | x=0 y=68 w=1 h=4 | x=0 y=68 w=1 h=4 | content run touches the left edge (extent 4 px along the edge) — extent 4 px inside the thumb band with a track-column signature (contiguous near-floor band 813 px = 90% of the edge through the run) |
| A1 | accept-as-legacy | - | x=54 y=8 w=18 h=48 | x=54 y=8 w=18 h=48 | left edge at 54 px; nearest shared grid column 21 px (delta 33 px) |
| A1 | accept-as-legacy | - | x=103 y=120 w=13 h=40 | x=103 y=120 w=13 h=40 | left edge at 103 px; nearest shared grid column 21 px (delta 82 px) |
| A1 | accept-as-legacy | - | x=152 y=164 w=104 h=32 | x=152 y=164 w=104 h=32 | left edge at 152 px; nearest shared grid column 21 px (delta 131 px) |
| A1 | accept-as-legacy | - | x=235 y=120 w=13 h=40 | x=235 y=120 w=13 h=40 | left edge at 235 px; nearest shared grid column 21 px (delta 214 px) |
| A1 | accept-as-legacy | - | x=284 y=164 w=104 h=32 | x=284 y=164 w=104 h=32 | left edge at 284 px; nearest shared grid column 21 px (delta 263 px) |
| A1 | accept-as-legacy | - | x=367 y=120 w=13 h=40 | x=367 y=120 w=13 h=40 | left edge at 367 px; nearest shared grid column 21 px (delta 346 px) |
| A1 | accept-as-legacy | - | x=416 y=164 w=104 h=32 | x=416 y=164 w=104 h=32 | left edge at 416 px; nearest shared grid column 21 px (delta 395 px) |
| A1 | accept-as-legacy | - | x=434 y=8 w=56 h=48 | x=434 y=8 w=56 h=48 | left edge at 434 px; nearest shared grid column 21 px (delta 413 px) |
| A1 | accept-as-legacy | - | x=499 y=120 w=13 h=40 | x=499 y=120 w=13 h=40 | left edge at 499 px; nearest shared grid column 21 px (delta 478 px) |
| A1 | accept-as-legacy | - | x=548 y=164 w=104 h=32 | x=548 y=164 w=104 h=32 | left edge at 548 px; nearest shared grid column 21 px (delta 527 px) |
| A1 | accept-as-legacy | - | x=631 y=120 w=13 h=40 | x=631 y=120 w=13 h=40 | left edge at 631 px; nearest shared grid column 21 px (delta 610 px) |
| A1 | accept-as-legacy | - | x=680 y=164 w=104 h=32 | x=680 y=164 w=104 h=32 | left edge at 680 px; nearest shared grid column 21 px (delta 659 px) |
| A1 | accept-as-legacy | - | x=689 y=120 w=87 h=40 | x=689 y=120 w=87 h=40 | left edge at 689 px; nearest shared grid column 21 px (delta 668 px) |
| A1 | accept-as-legacy | - | x=763 y=120 w=13 h=40 | x=763 y=120 w=13 h=40 | left edge at 763 px; nearest shared grid column 21 px (delta 742 px) |
| A1 | accept-as-legacy | - | x=812 y=164 w=104 h=32 | x=812 y=164 w=104 h=32 | left edge at 812 px; nearest shared grid column 21 px (delta 791 px) |
| A1 | accept-as-legacy | - | x=895 y=120 w=13 h=40 | x=895 y=120 w=13 h=40 | left edge at 895 px; nearest shared grid column 21 px (delta 874 px) |
| A2 | fix-later | - | x=0 y=56 w=1000 h=8 | x=0 y=56 w=1000 h=8 | gap 8 px vs section median 13 px (delta 5 px) |
| A2 | fix-later | - | x=0 y=104 w=1000 h=16 | x=0 y=104 w=1000 h=16 | gap 16 px vs section median 13 px (delta 3 px) |
| A2 | accept-as-legacy | - | x=0 y=160 w=1000 h=4 | x=0 y=160 w=1000 h=4 | gap 4 px vs section median 13 px (delta 9 px) |
| Q1 | fix-now | - | x=0 y=62 w=10 h=12 | x=0 y=62 w=10 h=12 | ink RGB (27, 29, 36) on background RGB (29, 31, 38) → contrast 1.0:1; role class Body; scrim-recovered pair |
| Q1 | fix-now | - | x=150 y=62 w=12 h=12 | x=150 y=62 w=12 h=12 | ink RGB (27, 29, 36) on background RGB (29, 31, 38) → contrast 1.0:1; role class Body; scrim-recovered pair |

### `capture-overlay-1.0-1000`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| A1 | fix-later | - | x=16 y=881 w=15 h=15 | x=16 y=881 w=15 h=15 | left edge at 16 px; nearest shared grid column 12 px (delta 4 px) |
| A1 | accept-as-legacy | - | x=74 y=123 w=19 h=12 | x=74 y=123 w=19 h=12 | left edge at 74 px; nearest shared grid column 64 px (delta 10 px) |
| A1 | accept-as-legacy | - | x=220 y=374 w=560 h=129 | x=220 y=374 w=560 h=129 | left edge at 220 px; nearest shared grid column 227 px (delta 7 px) |
| A1 | accept-as-legacy | - | x=236 y=24 w=38 h=19 | x=236 y=24 w=38 h=19 | left edge at 236 px; nearest shared grid column 227 px (delta 9 px) |
| A1 | accept-as-legacy | - | x=262 y=24 w=12 h=19 | x=262 y=24 w=12 h=19 | left edge at 262 px; nearest shared grid column 227 px (delta 35 px) |
| A1 | accept-as-legacy | - | x=344 y=123 w=17 h=12 | x=344 y=123 w=17 h=12 | left edge at 344 px; nearest shared grid column 430 px (delta 86 px) |
| A1 | accept-as-legacy | - | x=371 y=123 w=48 h=12 | x=371 y=123 w=48 h=12 | left edge at 371 px; nearest shared grid column 430 px (delta 59 px) |
| A1 | accept-as-legacy | - | x=442 y=123 w=282 h=12 | x=442 y=123 w=282 h=12 | left edge at 442 px; nearest shared grid column 430 px (delta 12 px) |
| A1 | accept-as-legacy | - | x=529 y=267 w=23 h=16 | x=529 y=267 w=23 h=16 | left edge at 529 px; nearest shared grid column 505 px (delta 24 px) |
| A1 | accept-as-legacy | - | x=734 y=123 w=28 h=12 | x=734 y=123 w=28 h=12 | left edge at 734 px; nearest shared grid column 505 px (delta 229 px) |
| A1 | accept-as-legacy | - | x=740 y=123 w=22 h=12 | x=740 y=123 w=22 h=12 | left edge at 740 px; nearest shared grid column 505 px (delta 235 px) |
| A1 | accept-as-legacy | - | x=909 y=123 w=79 h=12 | x=909 y=123 w=79 h=12 | left edge at 909 px; nearest shared grid column 986 px (delta 77 px) |
| A1 | accept-as-legacy | - | x=914 y=123 w=74 h=12 | x=914 y=123 w=74 h=12 | left edge at 914 px; nearest shared grid column 986 px (delta 72 px) |
| A2 | fix-later | - | x=0 y=20 w=1000 h=1 | x=0 y=20 w=1000 h=1 | gap 1 px vs section median 8 px (delta 7 px) |
| A2 | fix-later | - | x=0 y=23 w=1000 h=1 | x=0 y=23 w=1000 h=1 | gap 1 px vs section median 8 px (delta 7 px) |
| A2 | accept-as-legacy | - | x=0 y=56 w=1000 h=30 | x=0 y=56 w=1000 h=30 | gap 30 px vs section median 8 px (delta 22 px) |
| A2 | fix-later | - | x=0 y=96 w=1000 h=16 | x=0 y=96 w=1000 h=16 | gap 16 px vs section median 8 px (delta 8 px) |
| A2 | accept-as-legacy | - | x=0 y=145 w=1000 h=23 | x=0 y=145 w=1000 h=23 | gap 23 px vs section median 8 px (delta 15 px) |
| A2 | accept-as-legacy | - | x=0 y=177 w=1000 h=24 | x=0 y=177 w=1000 h=24 | gap 24 px vs section median 8 px (delta 16 px) |
| A2 | fix-later | - | x=0 y=204 w=1000 h=1 | x=0 y=204 w=1000 h=1 | gap 1 px vs section median 8 px (delta 7 px) |
| A2 | fix-later | - | x=0 y=221 w=1000 h=1 | x=0 y=221 w=1000 h=1 | gap 1 px vs section median 8 px (delta 7 px) |
| A2 | fix-later | - | x=0 y=247 w=1000 h=1 | x=0 y=247 w=1000 h=1 | gap 1 px vs section median 8 px (delta 7 px) |
| A2 | fix-later | - | x=0 y=251 w=1000 h=16 | x=0 y=251 w=1000 h=16 | gap 16 px vs section median 8 px (delta 8 px) |
| A2 | fix-later | - | x=0 y=283 w=1000 h=11 | x=0 y=283 w=1000 h=11 | gap 11 px vs section median 8 px (delta 3 px) |
| A2 | fix-later | - | x=0 y=303 w=1000 h=1 | x=0 y=303 w=1000 h=1 | gap 1 px vs section median 8 px (delta 7 px) |
| A2 | fix-later | - | x=0 y=306 w=1000 h=16 | x=0 y=306 w=1000 h=16 | gap 16 px vs section median 8 px (delta 8 px) |
| A2 | accept-as-legacy | - | x=0 y=331 w=1000 h=19 | x=0 y=331 w=1000 h=19 | gap 19 px vs section median 8 px (delta 11 px) |
| A2 | fix-later | - | x=0 y=360 w=1000 h=14 | x=0 y=360 w=1000 h=14 | gap 14 px vs section median 8 px (delta 6 px) |
| T1 | accept-as-legacy | - | x=336 y=8 w=4 h=3 | x=336 y=8 w=4 h=3 | text line height 3 px (1 component) → em ≈ 4.3 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=336 y=53 w=4 h=3 | x=336 y=53 w=4 h=3 | text line height 3 px (1 component) → em ≈ 4.3 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=14 y=90 w=8 h=4 | x=14 y=90 w=8 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=653 y=112 w=4 h=3 | x=653 y=112 w=4 h=3 | text line height 3 px (1 component) → em ≈ 4.3 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=653 y=142 w=4 h=3 | x=653 y=142 w=4 h=3 | text line height 3 px (1 component) → em ≈ 4.3 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=14 y=171 w=8 h=4 | x=14 y=171 w=8 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| Q1 | fix-now | - | x=339 y=124 w=6 h=12 | x=339 y=124 w=6 h=12 | ink RGB (121, 125, 142) on background RGB (35, 39, 52) → contrast 3.6:1; role class Body; scrim-recovered pair |

### `capture-overlay-1.0-1500`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| A1 | fix-later | - | x=16 y=881 w=15 h=15 | x=16 y=881 w=15 h=15 | left edge at 16 px; nearest shared grid column 21 px (delta 5 px) |
| A1 | fix-later | - | x=33 y=123 w=32 h=12 | x=33 y=123 w=32 h=12 | left edge at 33 px; nearest shared grid column 38 px (delta 5 px) |
| A1 | accept-as-legacy | - | x=74 y=123 w=19 h=12 | x=74 y=123 w=19 h=12 | left edge at 74 px; nearest shared grid column 50 px (delta 24 px) |
| A1 | accept-as-legacy | - | x=361 y=24 w=38 h=19 | x=361 y=24 w=38 h=19 | left edge at 361 px; nearest shared grid column 352 px (delta 9 px) |
| A1 | fix-later | - | x=387 y=24 w=12 h=19 | x=387 y=24 w=12 h=19 | left edge at 387 px; nearest shared grid column 383 px (delta 4 px) |
| A1 | accept-as-legacy | - | x=407 y=226 w=23 h=16 | x=407 y=226 w=23 h=16 | left edge at 407 px; nearest shared grid column 383 px (delta 24 px) |
| A1 | fix-later | - | x=511 y=123 w=16 h=12 | x=511 y=123 w=16 h=12 | left edge at 511 px; nearest shared grid column 508 px (delta 3 px) |
| A1 | accept-as-legacy | - | x=529 y=123 w=570 h=12 | x=529 y=123 w=570 h=12 | left edge at 529 px; nearest shared grid column 508 px (delta 21 px) |
| A1 | accept-as-legacy | - | x=538 y=123 w=561 h=12 | x=538 y=123 w=561 h=12 | left edge at 538 px; nearest shared grid column 508 px (delta 30 px) |
| A1 | accept-as-legacy | - | x=1109 y=123 w=28 h=12 | x=1109 y=123 w=28 h=12 | left edge at 1109 px; nearest shared grid column 756 px (delta 353 px) |
| A1 | accept-as-legacy | - | x=1115 y=123 w=22 h=12 | x=1115 y=123 w=22 h=12 | left edge at 1115 px; nearest shared grid column 756 px (delta 359 px) |
| A1 | accept-as-legacy | - | x=1367 y=123 w=121 h=12 | x=1367 y=123 w=121 h=12 | left edge at 1367 px; nearest shared grid column 1486 px (delta 119 px) |
| A2 | accept-as-legacy | - | x=0 y=10 w=1500 h=1 | x=0 y=10 w=1500 h=1 | gap 1 px vs section median 10 px (delta 9 px) |
| A2 | accept-as-legacy | - | x=0 y=20 w=1500 h=1 | x=0 y=20 w=1500 h=1 | gap 1 px vs section median 10 px (delta 9 px) |
| A2 | accept-as-legacy | - | x=0 y=23 w=1500 h=1 | x=0 y=23 w=1500 h=1 | gap 1 px vs section median 10 px (delta 9 px) |
| A2 | accept-as-legacy | - | x=0 y=56 w=1500 h=31 | x=0 y=56 w=1500 h=31 | gap 31 px vs section median 10 px (delta 21 px) |
| A2 | fix-later | - | x=0 y=96 w=1500 h=16 | x=0 y=96 w=1500 h=16 | gap 16 px vs section median 10 px (delta 6 px) |
| A2 | fix-later | - | x=0 y=145 w=1500 h=16 | x=0 y=145 w=1500 h=16 | gap 16 px vs section median 10 px (delta 6 px) |
| A2 | accept-as-legacy | - | x=0 y=170 w=1500 h=19 | x=0 y=170 w=1500 h=19 | gap 19 px vs section median 10 px (delta 9 px) |
| A2 | accept-as-legacy | - | x=0 y=199 w=1500 h=27 | x=0 y=199 w=1500 h=27 | gap 27 px vs section median 10 px (delta 17 px) |
| A2 | accept-as-legacy | - | x=0 y=262 w=1500 h=1 | x=0 y=262 w=1500 h=1 | gap 1 px vs section median 10 px (delta 9 px) |
| A2 | fix-later | - | x=0 y=264 w=1500 h=2 | x=0 y=264 w=1500 h=2 | gap 2 px vs section median 10 px (delta 8 px) |
| A2 | accept-as-legacy | - | x=0 y=316 w=1500 h=58 | x=0 y=316 w=1500 h=58 | gap 58 px vs section median 10 px (delta 48 px) |
| T1 | accept-as-legacy | - | x=461 y=8 w=4 h=3 | x=461 y=8 w=4 h=3 | text line height 3 px (1 component) → em ≈ 4.3 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=461 y=53 w=4 h=3 | x=461 y=53 w=4 h=3 | text line height 3 px (1 component) → em ≈ 4.3 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=14 y=90 w=8 h=4 | x=14 y=90 w=8 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=986 y=112 w=4 h=3 | x=986 y=112 w=4 h=3 | text line height 3 px (1 component) → em ≈ 4.3 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=986 y=142 w=4 h=3 | x=986 y=142 w=4 h=3 | text line height 3 px (1 component) → em ≈ 4.3 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=758 y=236 w=8 h=4 | x=758 y=236 w=8 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |

### `capture-overlay-1.0-600`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| A1 | fix-later | - | x=16 y=864 w=32 h=32 | x=16 y=864 w=32 h=32 | left edge at 16 px; nearest shared grid column 12 px (delta 4 px) |
| A1 | accept-as-legacy | - | x=74 y=123 w=19 h=12 | x=74 y=123 w=19 h=12 | left edge at 74 px; nearest shared grid column 64 px (delta 10 px) |
| A1 | accept-as-legacy | - | x=154 y=197 w=27 h=12 | x=154 y=197 w=27 h=12 | left edge at 154 px; nearest shared grid column 64 px (delta 90 px) |
| A1 | accept-as-legacy | - | x=329 y=341 w=23 h=16 | x=329 y=341 w=23 h=16 | left edge at 329 px; nearest shared grid column 436 px (delta 107 px) |
| A1 | accept-as-legacy | - | x=454 y=197 w=134 h=12 | x=454 y=197 w=134 h=12 | left edge at 454 px; nearest shared grid column 437 px (delta 17 px) |
| A1 | accept-as-legacy | - | x=462 y=24 w=12 h=19 | x=462 y=24 w=12 h=19 | left edge at 462 px; nearest shared grid column 437 px (delta 25 px) |
| A2 | fix-later | - | x=0 y=12 w=600 h=6 | x=0 y=12 w=600 h=6 | gap 6 px vs section median 9 px (delta 3 px) |
| A2 | fix-later | - | x=0 y=19 w=600 h=2 | x=0 y=19 w=600 h=2 | gap 2 px vs section median 9 px (delta 7 px) |
| A2 | fix-later | - | x=0 y=23 w=600 h=1 | x=0 y=23 w=600 h=1 | gap 1 px vs section median 9 px (delta 8 px) |
| A2 | accept-as-legacy | - | x=0 y=56 w=600 h=28 | x=0 y=56 w=600 h=28 | gap 28 px vs section median 9 px (delta 19 px) |
| A2 | accept-as-legacy | - | x=0 y=96 w=600 h=27 | x=0 y=96 w=600 h=27 | gap 27 px vs section median 9 px (delta 18 px) |
| A2 | accept-as-legacy | - | x=0 y=135 w=600 h=25 | x=0 y=135 w=600 h=25 | gap 25 px vs section median 9 px (delta 16 px) |
| A2 | fix-later | - | x=0 y=172 w=600 h=14 | x=0 y=172 w=600 h=14 | gap 14 px vs section median 9 px (delta 5 px) |
| A2 | fix-later | - | x=0 y=209 w=600 h=6 | x=0 y=209 w=600 h=6 | gap 6 px vs section median 9 px (delta 3 px) |
| A2 | accept-as-legacy | - | x=0 y=219 w=600 h=23 | x=0 y=219 w=600 h=23 | gap 23 px vs section median 9 px (delta 14 px) |
| A2 | accept-as-legacy | - | x=0 y=251 w=600 h=24 | x=0 y=251 w=600 h=24 | gap 24 px vs section median 9 px (delta 15 px) |
| A2 | fix-later | - | x=0 y=282 w=600 h=4 | x=0 y=282 w=600 h=4 | gap 4 px vs section median 9 px (delta 5 px) |
| A2 | fix-later | - | x=0 y=314 w=600 h=4 | x=0 y=314 w=600 h=4 | gap 4 px vs section median 9 px (delta 5 px) |
| A2 | fix-later | - | x=0 y=325 w=600 h=16 | x=0 y=325 w=600 h=16 | gap 16 px vs section median 9 px (delta 7 px) |
| T1 | accept-as-legacy | - | x=536 y=8 w=4 h=3 | x=536 y=8 w=4 h=3 | text line height 3 px (1 component) → em ≈ 4.3 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=536 y=53 w=4 h=3 | x=536 y=53 w=4 h=3 | text line height 3 px (1 component) → em ≈ 4.3 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=14 y=90 w=8 h=4 | x=14 y=90 w=8 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=12 y=186 w=4 h=3 | x=12 y=186 w=4 h=3 | text line height 3 px (1 component) → em ≈ 4.3 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=12 y=216 w=4 h=3 | x=12 y=216 w=4 h=3 | text line height 3 px (1 component) → em ≈ 4.3 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=14 y=245 w=8 h=4 | x=14 y=245 w=8 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | fix-later | - | x=16 y=864 w=32 h=32 | x=16 y=864 w=32 h=32 | text line height 32 px (1 component) → em ≈ 45.7 logical px; nearest ladder rung 30 px |

### `confirm-strip-danger-1.0-1000`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| C1 | accept-as-legacy | chrome-speck | x=0 y=78 w=1 h=3 | x=0 y=78 w=1 h=3 | content run touches the left edge (extent 3 px along the edge) — sub-severing extent 3 px at the chrome scale with no track-column signature (near-floor band 44 px = 5% of the edge) |
| C1 | accept-as-legacy | thumb | x=0 y=108 w=1 h=4 | x=0 y=108 w=1 h=4 | content run touches the left edge (extent 4 px along the edge) — extent 4 px inside the thumb band with a track-column signature (contiguous near-floor band 796 px = 88% of the edge through the run) |
| A1 | accept-as-legacy | - | x=16 y=881 w=15 h=15 | x=16 y=881 w=15 h=15 | left edge at 16 px; nearest shared grid column 50 px (delta 34 px) |
| A1 | accept-as-legacy | - | x=907 y=160 w=13 h=40 | x=907 y=160 w=13 h=40 | left edge at 907 px; nearest shared grid column 323 px (delta 584 px) |
| A2 | fix-later | - | x=0 y=56 w=1000 h=19 | x=0 y=56 w=1000 h=19 | gap 19 px vs section median 16 px (delta 3 px) |
| A2 | accept-as-legacy | - | x=0 y=112 w=1000 h=6 | x=0 y=112 w=1000 h=6 | gap 6 px vs section median 16 px (delta 10 px) |
| A2 | accept-as-legacy | - | x=0 y=200 w=1000 h=4 | x=0 y=200 w=1000 h=4 | gap 4 px vs section median 16 px (delta 12 px) |
| T1 | accept-as-legacy | - | x=235 y=82 w=2 h=4 | x=235 y=82 w=2 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=280 y=82 w=2 h=4 | x=280 y=82 w=2 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=549 y=82 w=2 h=4 | x=549 y=82 w=2 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| Q1 | fix-now | - | x=320 y=73 w=6 h=13 | x=320 y=73 w=6 h=13 | ink RGB (181, 106, 102) on background RGB (20, 22, 28) → contrast 4.5:1; role class Body |
| Q1 | fix-now | - | x=0 y=102 w=10 h=12 | x=0 y=102 w=10 h=12 | ink RGB (27, 29, 36) on background RGB (29, 31, 38) → contrast 1.0:1; role class Body; scrim-recovered pair |
| Q1 | fix-now | - | x=150 y=102 w=12 h=12 | x=150 y=102 w=12 h=12 | ink RGB (27, 29, 36) on background RGB (29, 31, 38) → contrast 1.0:1; role class Body; scrim-recovered pair |

### `confirm-strip-success-1.0-1000`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| C1 | accept-as-legacy | thumb | x=0 y=108 w=1 h=4 | x=0 y=108 w=1 h=4 | content run touches the left edge (extent 4 px along the edge) — extent 4 px inside the thumb band with a track-column signature (contiguous near-floor band 813 px = 90% of the edge through the run) |
| A1 | accept-as-legacy | - | x=16 y=881 w=15 h=15 | x=16 y=881 w=15 h=15 | left edge at 16 px; nearest shared grid column 210 px (delta 194 px) |
| A1 | fix-later | - | x=207 y=74 w=71 h=13 | x=207 y=74 w=71 h=13 | left edge at 207 px; nearest shared grid column 210 px (delta 3 px) |
| A1 | accept-as-legacy | - | x=254 y=74 w=24 h=13 | x=254 y=74 w=24 h=13 | left edge at 254 px; nearest shared grid column 210 px (delta 44 px) |
| A1 | accept-as-legacy | - | x=292 y=74 w=16 h=13 | x=292 y=74 w=16 h=13 | left edge at 292 px; nearest shared grid column 321 px (delta 29 px) |
| A1 | accept-as-legacy | - | x=391 y=74 w=54 h=13 | x=391 y=74 w=54 h=13 | left edge at 391 px; nearest shared grid column 323 px (delta 68 px) |
| A1 | accept-as-legacy | - | x=514 y=74 w=54 h=13 | x=514 y=74 w=54 h=13 | left edge at 514 px; nearest shared grid column 323 px (delta 191 px) |
| A1 | accept-as-legacy | - | x=534 y=74 w=34 h=13 | x=534 y=74 w=34 h=13 | left edge at 534 px; nearest shared grid column 323 px (delta 211 px) |
| A1 | accept-as-legacy | - | x=549 y=74 w=19 h=13 | x=549 y=74 w=19 h=13 | left edge at 549 px; nearest shared grid column 323 px (delta 226 px) |
| A1 | accept-as-legacy | - | x=690 y=74 w=38 h=13 | x=690 y=74 w=38 h=13 | left edge at 690 px; nearest shared grid column 323 px (delta 367 px) |
| A1 | accept-as-legacy | - | x=907 y=160 w=13 h=40 | x=907 y=160 w=13 h=40 | left edge at 907 px; nearest shared grid column 323 px (delta 584 px) |
| A2 | accept-as-legacy | - | x=0 y=112 w=1000 h=6 | x=0 y=112 w=1000 h=6 | gap 6 px vs section median 16 px (delta 10 px) |
| A2 | accept-as-legacy | - | x=0 y=200 w=1000 h=4 | x=0 y=200 w=1000 h=4 | gap 4 px vs section median 16 px (delta 12 px) |
| T1 | accept-as-legacy | - | x=220 y=82 w=2 h=4 | x=220 y=82 w=2 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=267 y=82 w=2 h=4 | x=267 y=82 w=2 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| Q1 | fix-now | - | x=0 y=102 w=10 h=12 | x=0 y=102 w=10 h=12 | ink RGB (27, 29, 36) on background RGB (29, 31, 38) → contrast 1.0:1; role class Body; scrim-recovered pair |
| Q1 | fix-now | - | x=150 y=102 w=12 h=12 | x=150 y=102 w=12 h=12 | ink RGB (27, 29, 36) on background RGB (29, 31, 38) → contrast 1.0:1; role class Body; scrim-recovered pair |

### `due-editor-datepicker-1.0-1000`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| A1 | fix-later | - | x=12 y=152 w=490 h=48 | x=12 y=152 w=490 h=48 | left edge at 12 px; nearest shared grid column 9 px (delta 3 px) |
| A1 | accept-as-legacy | - | x=135 y=204 w=20 h=272 | x=135 y=204 w=20 h=272 | left edge at 135 px; nearest shared grid column 100 px (delta 35 px) |
| A1 | accept-as-legacy | - | x=221 y=204 w=15 h=272 | x=221 y=204 w=15 h=272 | left edge at 221 px; nearest shared grid column 234 px (delta 13 px) |
| A1 | accept-as-legacy | - | x=347 y=8 w=13 h=48 | x=347 y=8 w=13 h=48 | left edge at 347 px; nearest shared grid column 357 px (delta 10 px) |
| A1 | accept-as-legacy | - | x=388 y=79 w=60 h=20 | x=388 y=79 w=60 h=20 | left edge at 388 px; nearest shared grid column 364 px (delta 24 px) |
| A1 | accept-as-legacy | - | x=435 y=79 w=13 h=20 | x=435 y=79 w=13 h=20 | left edge at 435 px; nearest shared grid column 364 px (delta 71 px) |
| A1 | accept-as-legacy | - | x=474 y=8 w=19 h=48 | x=474 y=8 w=19 h=48 | left edge at 474 px; nearest shared grid column 364 px (delta 110 px) |
| A1 | accept-as-legacy | - | x=514 y=152 w=91 h=48 | x=514 y=152 w=91 h=48 | left edge at 514 px; nearest shared grid column 611 px (delta 97 px) |
| A1 | accept-as-legacy | - | x=562 y=79 w=19 h=20 | x=562 y=79 w=19 h=20 | left edge at 562 px; nearest shared grid column 611 px (delta 49 px) |
| A2 | accept-as-legacy | - | x=0 y=56 w=1000 h=23 | x=0 y=56 w=1000 h=23 | gap 23 px vs section median 8 px (delta 15 px) |
| A2 | accept-as-legacy | - | x=0 y=99 w=1000 h=20 | x=0 y=99 w=1000 h=20 | gap 20 px vs section median 8 px (delta 12 px) |
| A2 | fix-later | - | x=0 y=200 w=1000 h=4 | x=0 y=200 w=1000 h=4 | gap 4 px vs section median 8 px (delta 4 px) |
| A2 | fix-later | - | x=0 y=493 w=1000 h=3 | x=0 y=493 w=1000 h=3 | gap 3 px vs section median 8 px (delta 5 px) |
| A2 | fix-later | - | x=0 y=869 w=1000 h=12 | x=0 y=869 w=1000 h=12 | gap 12 px vs section median 8 px (delta 4 px) |
| T1 | accept-as-legacy | - | x=164 y=23 w=9 h=4 | x=164 y=23 w=9 h=4 | text line height 4 px (2 components) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=233 y=23 w=4 h=4 | x=233 y=23 w=4 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | fix-later | - | x=335 y=23 w=73 h=17 | x=335 y=23 w=73 h=17 | text line height 17 px (6 components) → em ≈ 24.3 logical px; nearest ladder rung 20 px |
| T1 | accept-as-legacy | - | x=593 y=23 w=4 h=4 | x=593 y=23 w=4 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=252 y=79 w=10 h=4 | x=252 y=79 w=10 h=4 | text line height 4 px (2 components) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=322 y=79 w=4 h=4 | x=322 y=79 w=4 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | fix-later | - | x=423 y=79 w=73 h=17 | x=423 y=79 w=73 h=17 | text line height 17 px (6 components) → em ≈ 24.3 logical px; nearest ladder rung 20 px |
| T1 | accept-as-legacy | - | x=682 y=79 w=4 h=4 | x=682 y=79 w=4 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=20 y=83 w=4 h=6 | x=20 y=83 w=4 h=6 | text line height 6 px (1 component) → em ≈ 8.6 logical px; nearest ladder rung 11 px |
| T1 | fix-later | - | x=188 y=83 w=23 h=17 | x=188 y=83 w=23 h=17 | text line height 17 px (2 components) → em ≈ 24.3 logical px; nearest ladder rung 20 px |

### `export-dialog-1.0-1000`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| A1 | fix-later | - | x=16 y=881 w=15 h=15 | x=16 y=881 w=15 h=15 | left edge at 16 px; nearest shared grid column 21 px (delta 5 px) |
| A1 | fix-later | - | x=44 y=201 w=15 h=430 | x=44 y=201 w=15 h=430 | left edge at 44 px; nearest shared grid column 40 px (delta 4 px) |
| A1 | accept-as-legacy | - | x=74 y=112 w=19 h=33 | x=74 y=112 w=19 h=33 | left edge at 74 px; nearest shared grid column 56 px (delta 18 px) |
| A1 | accept-as-legacy | - | x=107 y=201 w=32 h=430 | x=107 y=201 w=32 h=430 | left edge at 107 px; nearest shared grid column 56 px (delta 51 px) |
| A1 | accept-as-legacy | - | x=220 y=201 w=257 h=430 | x=220 y=201 w=257 h=430 | left edge at 220 px; nearest shared grid column 227 px (delta 7 px) |
| A1 | accept-as-legacy | - | x=236 y=24 w=38 h=19 | x=236 y=24 w=38 h=19 | left edge at 236 px; nearest shared grid column 227 px (delta 9 px) |
| A1 | accept-as-legacy | - | x=262 y=24 w=12 h=19 | x=262 y=24 w=12 h=19 | left edge at 262 px; nearest shared grid column 227 px (delta 35 px) |
| A1 | accept-as-legacy | - | x=344 y=112 w=17 h=33 | x=344 y=112 w=17 h=33 | left edge at 344 px; nearest shared grid column 227 px (delta 117 px) |
| A1 | accept-as-legacy | - | x=371 y=112 w=48 h=33 | x=371 y=112 w=48 h=33 | left edge at 371 px; nearest shared grid column 227 px (delta 144 px) |
| A1 | accept-as-legacy | - | x=442 y=112 w=282 h=33 | x=442 y=112 w=282 h=33 | left edge at 442 px; nearest shared grid column 227 px (delta 215 px) |
| A1 | accept-as-legacy | - | x=567 y=201 w=16 h=430 | x=567 y=201 w=16 h=430 | left edge at 567 px; nearest shared grid column 758 px (delta 191 px) |
| A1 | accept-as-legacy | - | x=585 y=201 w=29 h=430 | x=585 y=201 w=29 h=430 | left edge at 585 px; nearest shared grid column 758 px (delta 173 px) |
| A1 | accept-as-legacy | - | x=594 y=201 w=20 h=430 | x=594 y=201 w=20 h=430 | left edge at 594 px; nearest shared grid column 758 px (delta 164 px) |
| A1 | accept-as-legacy | - | x=642 y=201 w=138 h=430 | x=642 y=201 w=138 h=430 | left edge at 642 px; nearest shared grid column 758 px (delta 116 px) |
| A1 | accept-as-legacy | - | x=667 y=201 w=113 h=430 | x=667 y=201 w=113 h=430 | left edge at 667 px; nearest shared grid column 758 px (delta 91 px) |
| A1 | accept-as-legacy | - | x=734 y=112 w=28 h=33 | x=734 y=112 w=28 h=33 | left edge at 734 px; nearest shared grid column 758 px (delta 24 px) |
| A1 | accept-as-legacy | - | x=740 y=112 w=22 h=33 | x=740 y=112 w=22 h=33 | left edge at 740 px; nearest shared grid column 758 px (delta 18 px) |
| A1 | accept-as-legacy | - | x=909 y=112 w=79 h=33 | x=909 y=112 w=79 h=33 | left edge at 909 px; nearest shared grid column 986 px (delta 77 px) |
| A1 | accept-as-legacy | - | x=914 y=112 w=74 h=33 | x=914 y=112 w=74 h=33 | left edge at 914 px; nearest shared grid column 986 px (delta 72 px) |
| A2 | accept-as-legacy | - | x=0 y=20 w=1000 h=1 | x=0 y=20 w=1000 h=1 | gap 1 px vs section median 13 px (delta 12 px) |
| A2 | accept-as-legacy | - | x=0 y=23 w=1000 h=1 | x=0 y=23 w=1000 h=1 | gap 1 px vs section median 13 px (delta 12 px) |
| A2 | fix-later | - | x=0 y=43 w=1000 h=10 | x=0 y=43 w=1000 h=10 | gap 10 px vs section median 13 px (delta 3 px) |
| A2 | fix-later | - | x=0 y=56 w=1000 h=8 | x=0 y=56 w=1000 h=8 | gap 8 px vs section median 13 px (delta 5 px) |
| A2 | fix-later | - | x=0 y=96 w=1000 h=16 | x=0 y=96 w=1000 h=16 | gap 16 px vs section median 13 px (delta 3 px) |
| A2 | accept-as-legacy | - | x=0 y=145 w=1000 h=22 | x=0 y=145 w=1000 h=22 | gap 22 px vs section median 13 px (delta 9 px) |
| A2 | accept-as-legacy | - | x=0 y=177 w=1000 h=24 | x=0 y=177 w=1000 h=24 | gap 24 px vs section median 13 px (delta 11 px) |
| T1 | accept-as-legacy | - | x=336 y=8 w=4 h=3 | x=336 y=8 w=4 h=3 | text line height 3 px (1 component) → em ≈ 4.3 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=336 y=53 w=4 h=3 | x=336 y=53 w=4 h=3 | text line height 3 px (1 component) → em ≈ 4.3 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=14 y=90 w=8 h=4 | x=14 y=90 w=8 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=653 y=112 w=4 h=3 | x=653 y=112 w=4 h=3 | text line height 3 px (1 component) → em ≈ 4.3 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=653 y=142 w=4 h=3 | x=653 y=142 w=4 h=3 | text line height 3 px (1 component) → em ≈ 4.3 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=14 y=171 w=8 h=4 | x=14 y=171 w=8 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| Q1 | fix-now | - | x=339 y=124 w=6 h=12 | x=339 y=124 w=6 h=12 | ink RGB (121, 125, 142) on background RGB (35, 39, 52) → contrast 3.6:1; role class Body; scrim-recovered pair |
| G2 | fix-later | - | x=0.0 y=98.0 w=1000.0 h=14.0 | x=0 y=98 w=1000 h=14 | off-ladder gap 14.0 window px (14.0 design-logical; nearest rung 12) between 'SectionHeader::disclosure-chevron' and 'Timer label' along the y axis |
| G2 | fix-later | - | x=0.0 y=137.0 w=1000.0 h=20.0 | x=0 y=137 w=1000 h=20 | off-ladder gap 20.0 window px (20.0 design-logical; nearest rung 16) between 'Alarm' and 'Habits' along the y axis |
| G2 | fix-later | - | x=0.0 y=179.0 w=1000.0 h=30.0 | x=0 y=179 w=1000 h=30 | off-ladder gap 30.0 window px (30.0 design-logical; nearest rung 32) between 'SectionHeader::disclosure-chevron' and 'Day review: done ✓' along the y axis |
| G2 | fix-later | - | x=0.0 y=243.0 w=1000.0 h=11.0 | x=0 y=243 w=1000 h=11 | off-ladder gap 11.0 window px (11.0 design-logical; nearest rung 12) between '2026-11-05 reviewed.' and 'ModalDialogHost::body' along the y axis |
| G2 | fix-later | - | x=0.0 y=306.0 w=1000.0 h=1.0 | x=0 y=306 w=1000 h=1 | off-ladder gap 1.0 window px (1.0 design-logical; nearest rung 4) between 'Capture a thought from anywhere — it lands in the inbox.' and 'Format' along the y axis |
| G2 | fix-later | - | x=0.0 y=373.0 w=1000.0 h=10.0 | x=0 y=373 w=1000 h=10 | off-ladder gap 10.0 window px (10.0 design-logical; nearest rung 8) between '2026-11-01' and 'TodayView::section-block' along the y axis |
| G2 | fix-later | - | x=0.0 y=383.0 w=1000.0 h=6.0 | x=0 y=383 w=1000 h=6 | off-ladder gap 6.0 window px (6.0 design-logical; nearest rung 4) between 'TodayView::section-block' and 'Until (UTC date)' along the y axis |
| G2 | fix-later | - | x=0.0 y=395.0 w=1000.0 h=2.0 | x=0 y=395 w=1000 h=2 | off-ladder gap 2.0 window px (2.0 design-logical; nearest rung 4) between 'TodayView::section-block' and '2026-11-21' along the y axis |
| G2 | fix-later | - | x=0.0 y=419.0 w=1000.0 h=11.0 | x=0 y=419 w=1000 h=11 | off-ladder gap 11.0 window px (11.0 design-logical; nearest rung 12) between 'TodayView::section-block' and 'Task filter' along the y axis |
| G2 | fix-later | - | x=0.0 y=431.0 w=1000.0 h=7.0 | x=0 y=431 w=1000 h=7 | off-ladder gap 7.0 window px (7.0 design-logical; nearest rung 8) between 'TodayView::section-block' and 'TextField::placeholder-text' along the y axis |
| G2 | fix-later | - | x=0.0 y=537.0 w=1000.0 h=62.0 | x=0 y=537 w=1000 h=62 | off-ladder gap 61.5 window px (61.5 design-logical; nearest rung 64) between 'TextField::placeholder-text' and 'DialogButton::btn' along the y axis |
| G2 | fix-later | - | x=332.0 y=0.0 w=20.0 h=900.0 | x=332 y=0 w=20 h=900 | off-ladder gap 20.0 window px (20.0 design-logical; nearest rung 16) between 'Today' and 'Toolbar::inbox-chip' along the x axis |
| G2 | fix-later | - | x=252.0 y=0.0 w=80.0 h=900.0 | x=252 y=0 w=80 h=900 | off-ladder gap 80.3 window px (80.3 design-logical; nearest rung 96) between 'TextField::placeholder-text' and 'Timer timing (in 10m or at 09:30)' along the x axis |
| G2 | fix-later | - | x=450.333 y=0.0 w=34.0 h=900.0 | x=450 y=0 w=34 h=900 | off-ladder gap 34.2 window px (34.2 design-logical; nearest rung 32) between 'in 10m · at 09:30' and 'Pdf today sheet' along the x axis |
| G2 | fix-later | - | x=760.0 y=0.0 w=73.0 h=900.0 | x=760 y=0 w=73 h=900 | off-ladder gap 72.8 window px (72.8 design-logical; nearest rung 64) between 'TippedField::help-tip' and 'Alarm' along the x axis |

### `focus-overlay-1.0-1000`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| A1 | fix-later | - | x=16 y=881 w=15 h=15 | x=16 y=881 w=15 h=15 | left edge at 16 px; nearest shared grid column 12 px (delta 4 px) |
| A1 | accept-as-legacy | - | x=74 y=123 w=19 h=12 | x=74 y=123 w=19 h=12 | left edge at 74 px; nearest shared grid column 64 px (delta 10 px) |
| A1 | accept-as-legacy | - | x=220 y=266 w=14 h=345 | x=220 y=266 w=14 h=345 | left edge at 220 px; nearest shared grid column 227 px (delta 7 px) |
| A1 | accept-as-legacy | - | x=236 y=24 w=38 h=19 | x=236 y=24 w=38 h=19 | left edge at 236 px; nearest shared grid column 227 px (delta 9 px) |
| A1 | accept-as-legacy | - | x=262 y=24 w=12 h=19 | x=262 y=24 w=12 h=19 | left edge at 262 px; nearest shared grid column 295 px (delta 33 px) |
| A1 | accept-as-legacy | - | x=268 y=266 w=20 h=345 | x=268 y=266 w=20 h=345 | left edge at 268 px; nearest shared grid column 295 px (delta 27 px) |
| A1 | accept-as-legacy | - | x=433 y=266 w=45 h=345 | x=433 y=266 w=45 h=345 | left edge at 433 px; nearest shared grid column 372 px (delta 61 px) |
| A1 | accept-as-legacy | - | x=442 y=123 w=282 h=12 | x=442 y=123 w=282 h=12 | left edge at 442 px; nearest shared grid column 372 px (delta 70 px) |
| A1 | accept-as-legacy | - | x=465 y=266 w=13 h=345 | x=465 y=266 w=13 h=345 | left edge at 465 px; nearest shared grid column 372 px (delta 93 px) |
| A1 | accept-as-legacy | - | x=551 y=266 w=12 h=345 | x=551 y=266 w=12 h=345 | left edge at 551 px; nearest shared grid column 372 px (delta 179 px) |
| A1 | accept-as-legacy | - | x=609 y=266 w=25 h=345 | x=609 y=266 w=25 h=345 | left edge at 609 px; nearest shared grid column 372 px (delta 237 px) |
| A1 | accept-as-legacy | - | x=734 y=123 w=28 h=12 | x=734 y=123 w=28 h=12 | left edge at 734 px; nearest shared grid column 986 px (delta 252 px) |
| A1 | accept-as-legacy | - | x=740 y=123 w=22 h=12 | x=740 y=123 w=22 h=12 | left edge at 740 px; nearest shared grid column 986 px (delta 246 px) |
| A1 | accept-as-legacy | - | x=766 y=266 w=14 h=345 | x=766 y=266 w=14 h=345 | left edge at 766 px; nearest shared grid column 986 px (delta 220 px) |
| A1 | accept-as-legacy | - | x=909 y=123 w=79 h=12 | x=909 y=123 w=79 h=12 | left edge at 909 px; nearest shared grid column 986 px (delta 77 px) |
| A1 | accept-as-legacy | - | x=914 y=123 w=74 h=12 | x=914 y=123 w=74 h=12 | left edge at 914 px; nearest shared grid column 986 px (delta 72 px) |
| A2 | fix-later | - | x=0 y=20 w=1000 h=1 | x=0 y=20 w=1000 h=1 | gap 1 px vs section median 8 px (delta 7 px) |
| A2 | fix-later | - | x=0 y=23 w=1000 h=1 | x=0 y=23 w=1000 h=1 | gap 1 px vs section median 8 px (delta 7 px) |
| A2 | accept-as-legacy | - | x=0 y=56 w=1000 h=30 | x=0 y=56 w=1000 h=30 | gap 30 px vs section median 8 px (delta 22 px) |
| A2 | fix-later | - | x=0 y=96 w=1000 h=16 | x=0 y=96 w=1000 h=16 | gap 16 px vs section median 8 px (delta 8 px) |
| A2 | accept-as-legacy | - | x=0 y=145 w=1000 h=23 | x=0 y=145 w=1000 h=23 | gap 23 px vs section median 8 px (delta 15 px) |
| A2 | accept-as-legacy | - | x=0 y=177 w=1000 h=24 | x=0 y=177 w=1000 h=24 | gap 24 px vs section median 8 px (delta 16 px) |
| A2 | fix-later | - | x=0 y=204 w=1000 h=1 | x=0 y=204 w=1000 h=1 | gap 1 px vs section median 8 px (delta 7 px) |
| A2 | fix-later | - | x=0 y=221 w=1000 h=1 | x=0 y=221 w=1000 h=1 | gap 1 px vs section median 8 px (delta 7 px) |
| A2 | fix-later | - | x=0 y=247 w=1000 h=1 | x=0 y=247 w=1000 h=1 | gap 1 px vs section median 8 px (delta 7 px) |
| A2 | fix-later | - | x=0 y=251 w=1000 h=15 | x=0 y=251 w=1000 h=15 | gap 15 px vs section median 8 px (delta 7 px) |
| T1 | accept-as-legacy | - | x=336 y=8 w=4 h=3 | x=336 y=8 w=4 h=3 | text line height 3 px (1 component) → em ≈ 4.3 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=336 y=53 w=4 h=3 | x=336 y=53 w=4 h=3 | text line height 3 px (1 component) → em ≈ 4.3 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=14 y=90 w=8 h=4 | x=14 y=90 w=8 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=653 y=112 w=4 h=3 | x=653 y=112 w=4 h=3 | text line height 3 px (1 component) → em ≈ 4.3 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=653 y=142 w=4 h=3 | x=653 y=142 w=4 h=3 | text line height 3 px (1 component) → em ≈ 4.3 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=14 y=171 w=8 h=4 | x=14 y=171 w=8 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| Q1 | fix-now | - | x=339 y=124 w=6 h=12 | x=339 y=124 w=6 h=12 | ink RGB (121, 125, 142) on background RGB (35, 39, 52) → contrast 3.6:1; role class Body; scrim-recovered pair |

### `focus-overlay-light-1.0-1000`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| A1 | fix-later | - | x=16 y=881 w=15 h=15 | x=16 y=881 w=15 h=15 | left edge at 16 px; nearest shared grid column 12 px (delta 4 px) |
| A1 | accept-as-legacy | - | x=74 y=123 w=19 h=12 | x=74 y=123 w=19 h=12 | left edge at 74 px; nearest shared grid column 64 px (delta 10 px) |
| A1 | accept-as-legacy | - | x=220 y=266 w=18 h=345 | x=220 y=266 w=18 h=345 | left edge at 220 px; nearest shared grid column 227 px (delta 7 px) |
| A1 | accept-as-legacy | - | x=236 y=24 w=38 h=19 | x=236 y=24 w=38 h=19 | left edge at 236 px; nearest shared grid column 244 px (delta 8 px) |
| A1 | fix-later | - | x=252 y=266 w=19 h=345 | x=252 y=266 w=19 h=345 | left edge at 252 px; nearest shared grid column 246 px (delta 6 px) |
| A1 | accept-as-legacy | - | x=262 y=24 w=12 h=19 | x=262 y=24 w=12 h=19 | left edge at 262 px; nearest shared grid column 246 px (delta 16 px) |
| A1 | accept-as-legacy | - | x=344 y=123 w=17 h=12 | x=344 y=123 w=17 h=12 | left edge at 344 px; nearest shared grid column 246 px (delta 98 px) |
| A1 | accept-as-legacy | - | x=371 y=123 w=48 h=12 | x=371 y=123 w=48 h=12 | left edge at 371 px; nearest shared grid column 246 px (delta 125 px) |
| A1 | accept-as-legacy | - | x=374 y=266 w=33 h=345 | x=374 y=266 w=33 h=345 | left edge at 374 px; nearest shared grid column 246 px (delta 128 px) |
| A1 | accept-as-legacy | - | x=442 y=123 w=276 h=12 | x=442 y=123 w=276 h=12 | left edge at 442 px; nearest shared grid column 246 px (delta 196 px) |
| A1 | accept-as-legacy | - | x=563 y=266 w=54 h=345 | x=563 y=266 w=54 h=345 | left edge at 563 px; nearest shared grid column 246 px (delta 317 px) |
| A1 | accept-as-legacy | - | x=577 y=8 w=15 h=12 | x=577 y=8 w=15 h=12 | left edge at 577 px; nearest shared grid column 246 px (delta 331 px) |
| A1 | accept-as-legacy | - | x=618 y=266 w=24 h=345 | x=618 y=266 w=24 h=345 | left edge at 618 px; nearest shared grid column 986 px (delta 368 px) |
| A1 | accept-as-legacy | - | x=651 y=266 w=129 h=345 | x=651 y=266 w=129 h=345 | left edge at 651 px; nearest shared grid column 986 px (delta 335 px) |
| A1 | accept-as-legacy | - | x=734 y=123 w=28 h=12 | x=734 y=123 w=28 h=12 | left edge at 734 px; nearest shared grid column 986 px (delta 252 px) |
| A1 | accept-as-legacy | - | x=740 y=123 w=22 h=12 | x=740 y=123 w=22 h=12 | left edge at 740 px; nearest shared grid column 986 px (delta 246 px) |
| A1 | accept-as-legacy | - | x=909 y=123 w=79 h=12 | x=909 y=123 w=79 h=12 | left edge at 909 px; nearest shared grid column 986 px (delta 77 px) |
| A1 | accept-as-legacy | - | x=914 y=123 w=74 h=12 | x=914 y=123 w=74 h=12 | left edge at 914 px; nearest shared grid column 986 px (delta 72 px) |
| A2 | fix-later | - | x=0 y=20 w=1000 h=1 | x=0 y=20 w=1000 h=1 | gap 1 px vs section median 8 px (delta 7 px) |
| A2 | fix-later | - | x=0 y=23 w=1000 h=1 | x=0 y=23 w=1000 h=1 | gap 1 px vs section median 8 px (delta 7 px) |
| A2 | accept-as-legacy | - | x=0 y=56 w=1000 h=30 | x=0 y=56 w=1000 h=30 | gap 30 px vs section median 8 px (delta 22 px) |
| A2 | fix-later | - | x=0 y=96 w=1000 h=16 | x=0 y=96 w=1000 h=16 | gap 16 px vs section median 8 px (delta 8 px) |
| A2 | accept-as-legacy | - | x=0 y=145 w=1000 h=23 | x=0 y=145 w=1000 h=23 | gap 23 px vs section median 8 px (delta 15 px) |
| A2 | accept-as-legacy | - | x=0 y=177 w=1000 h=24 | x=0 y=177 w=1000 h=24 | gap 24 px vs section median 8 px (delta 16 px) |
| A2 | fix-later | - | x=0 y=204 w=1000 h=1 | x=0 y=204 w=1000 h=1 | gap 1 px vs section median 8 px (delta 7 px) |
| A2 | fix-later | - | x=0 y=247 w=1000 h=1 | x=0 y=247 w=1000 h=1 | gap 1 px vs section median 8 px (delta 7 px) |
| A2 | fix-later | - | x=0 y=251 w=1000 h=15 | x=0 y=251 w=1000 h=15 | gap 15 px vs section median 8 px (delta 7 px) |
| T1 | accept-as-legacy | - | x=336 y=8 w=4 h=4 | x=336 y=8 w=4 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=336 y=52 w=4 h=4 | x=336 y=52 w=4 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=14 y=90 w=8 h=4 | x=14 y=90 w=8 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=653 y=112 w=4 h=4 | x=653 y=112 w=4 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=653 y=141 w=4 h=4 | x=653 y=141 w=4 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=14 y=171 w=8 h=4 | x=14 y=171 w=8 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| Q1 | fix-now | - | x=923 y=82 w=14 h=16 | x=923 y=82 w=14 h=16 | ink RGB (39, 40, 43) on background RGB (140, 141, 144) → contrast 4.4:1; role class Body |
| Q1 | fix-now | - | x=964 y=84 w=12 h=12 | x=964 y=84 w=12 h=12 | ink RGB (63, 64, 67) on background RGB (140, 141, 144) → contrast 3.1:1; role class Body |
| Q1 | fix-now | - | x=30 y=85 w=43 h=13 | x=30 y=85 w=43 h=13 | ink RGB (46, 47, 50) on background RGB (140, 141, 144) → contrast 4.0:1; role class Body |
| Q1 | fix-now | - | x=78 y=85 w=11 h=13 | x=78 y=85 w=11 h=13 | ink RGB (62, 65, 71) on background RGB (140, 141, 144) → contrast 3.1:1; role class Body |
| Q1 | fix-now | - | x=89 y=121 w=6 h=15 | x=89 y=121 w=6 h=15 | ink RGB (117, 121, 128) on background RGB (251, 253, 255) → contrast 4.3:1; role class Body; scrim-recovered pair |
| Q1 | fix-now | - | x=758 y=121 w=6 h=15 | x=758 y=121 w=6 h=15 | ink RGB (125, 125, 126) on background RGB (251, 253, 255) → contrast 4.0:1; role class Body; scrim-recovered pair |
| Q1 | fix-now | - | x=339 y=124 w=6 h=12 | x=339 y=124 w=6 h=12 | ink RGB (155, 157, 162) on background RGB (251, 253, 255) → contrast 2.7:1; role class Body; scrim-recovered pair |
| Q1 | fix-now | - | x=964 y=165 w=12 h=12 | x=964 y=165 w=12 h=12 | ink RGB (55, 87, 71) on background RGB (140, 141, 144) → contrast 2.4:1; role class Body |
| Q1 | fix-now | - | x=31 y=166 w=18 h=13 | x=31 y=166 w=18 h=13 | ink RGB (42, 43, 46) on background RGB (140, 141, 144) → contrast 4.3:1; role class Body |
| Q1 | fix-now | - | x=46 y=166 w=24 h=13 | x=46 y=166 w=24 h=13 | ink RGB (39, 40, 43) on background RGB (140, 141, 144) → contrast 4.4:1; role class Body |
| Q1 | fix-now | - | x=75 y=166 w=11 h=13 | x=75 y=166 w=11 h=13 | ink RGB (62, 65, 71) on background RGB (140, 141, 144) → contrast 3.1:1; role class Body |
| Q1 | fix-now | - | x=10 y=320 w=29 h=13 | x=10 y=320 w=29 h=13 | ink RGB (39, 40, 43) on background RGB (140, 141, 144) → contrast 4.4:1; role class Body |
| Q1 | fix-now | - | x=36 y=320 w=23 h=13 | x=36 y=320 w=23 h=13 | ink RGB (45, 46, 49) on background RGB (140, 141, 144) → contrast 4.1:1; role class Body |
| Q1 | fix-now | - | x=31 y=347 w=18 h=15 | x=31 y=347 w=18 h=15 | ink RGB (39, 40, 43) on background RGB (140, 141, 144) → contrast 4.4:1; role class Body |
| Q1 | fix-now | - | x=52 y=347 w=8 h=15 | x=52 y=347 w=8 h=15 | ink RGB (40, 41, 44) on background RGB (140, 141, 144) → contrast 4.4:1; role class Body |
| Q1 | fix-now | - | x=18 y=348 w=16 h=14 | x=18 y=348 w=16 h=14 | ink RGB (39, 40, 43) on background RGB (140, 141, 144) → contrast 4.4:1; role class Body |
| Q1 | fix-now | - | x=934 y=349 w=25 h=13 | x=934 y=349 w=25 h=13 | ink RGB (60, 63, 69) on background RGB (140, 141, 144) → contrast 3.2:1; role class Body |
| Q1 | fix-now | - | x=964 y=349 w=17 h=13 | x=964 y=349 w=17 h=13 | ink RGB (60, 63, 68) on background RGB (140, 141, 144) → contrast 3.2:1; role class Body |
| Q1 | fix-now | - | x=38 y=882 w=23 h=13 | x=38 y=882 w=23 h=13 | ink RGB (117, 121, 126) on background RGB (255, 255, 255) → contrast 4.4:1; role class Body; scrim-recovered pair |

### `habit-history-1.0-1000`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| A1 | fix-later | - | x=16 y=881 w=15 h=15 | x=16 y=881 w=15 h=15 | left edge at 16 px; nearest shared grid column 12 px (delta 4 px) |
| A1 | fix-later | - | x=45 y=849 w=17 h=13 | x=45 y=849 w=17 h=13 | left edge at 45 px; nearest shared grid column 42 px (delta 3 px) |
| A1 | fix-later | - | x=161 y=245 w=13 h=311 | x=161 y=245 w=13 h=311 | left edge at 161 px; nearest shared grid column 158 px (delta 3 px) |
| A1 | accept-as-legacy | - | x=214 y=245 w=205 h=311 | x=214 y=245 w=205 h=311 | left edge at 214 px; nearest shared grid column 227 px (delta 13 px) |
| A1 | accept-as-legacy | - | x=217 y=813 w=44 h=16 | x=217 y=813 w=44 h=16 | left edge at 217 px; nearest shared grid column 227 px (delta 10 px) |
| A1 | accept-as-legacy | - | x=220 y=245 w=199 h=311 | x=220 y=245 w=199 h=311 | left edge at 220 px; nearest shared grid column 227 px (delta 7 px) |
| A1 | accept-as-legacy | - | x=236 y=24 w=38 h=19 | x=236 y=24 w=38 h=19 | left edge at 236 px; nearest shared grid column 227 px (delta 9 px) |
| A1 | accept-as-legacy | - | x=249 y=813 w=12 h=16 | x=249 y=813 w=12 h=16 | left edge at 249 px; nearest shared grid column 227 px (delta 22 px) |
| A1 | accept-as-legacy | - | x=262 y=24 w=12 h=19 | x=262 y=24 w=12 h=19 | left edge at 262 px; nearest shared grid column 294 px (delta 32 px) |
| A1 | accept-as-legacy | - | x=335 y=813 w=12 h=16 | x=335 y=813 w=12 h=16 | left edge at 335 px; nearest shared grid column 369 px (delta 34 px) |
| A1 | accept-as-legacy | - | x=344 y=112 w=17 h=33 | x=344 y=112 w=17 h=33 | left edge at 344 px; nearest shared grid column 369 px (delta 25 px) |
| A1 | accept-as-legacy | - | x=393 y=813 w=25 h=16 | x=393 y=813 w=25 h=16 | left edge at 393 px; nearest shared grid column 371 px (delta 22 px) |
| A1 | accept-as-legacy | - | x=442 y=112 w=282 h=33 | x=442 y=112 w=282 h=33 | left edge at 442 px; nearest shared grid column 429 px (delta 13 px) |
| A1 | accept-as-legacy | - | x=581 y=245 w=199 h=311 | x=581 y=245 w=199 h=311 | left edge at 581 px; nearest shared grid column 429 px (delta 152 px) |
| A1 | accept-as-legacy | - | x=734 y=112 w=28 h=33 | x=734 y=112 w=28 h=33 | left edge at 734 px; nearest shared grid column 913 px (delta 179 px) |
| A1 | accept-as-legacy | - | x=740 y=112 w=22 h=33 | x=740 y=112 w=22 h=33 | left edge at 740 px; nearest shared grid column 913 px (delta 173 px) |
| A1 | fix-later | - | x=909 y=112 w=79 h=33 | x=909 y=112 w=79 h=33 | left edge at 909 px; nearest shared grid column 913 px (delta 4 px) |
| A2 | accept-as-legacy | - | x=0 y=20 w=1000 h=1 | x=0 y=20 w=1000 h=1 | gap 1 px vs section median 11 px (delta 10 px) |
| A2 | accept-as-legacy | - | x=0 y=23 w=1000 h=1 | x=0 y=23 w=1000 h=1 | gap 1 px vs section median 11 px (delta 10 px) |
| A2 | fix-later | - | x=0 y=56 w=1000 h=8 | x=0 y=56 w=1000 h=8 | gap 8 px vs section median 11 px (delta 3 px) |
| A2 | fix-later | - | x=0 y=96 w=1000 h=16 | x=0 y=96 w=1000 h=16 | gap 16 px vs section median 11 px (delta 5 px) |
| A2 | accept-as-legacy | - | x=0 y=145 w=1000 h=22 | x=0 y=145 w=1000 h=22 | gap 22 px vs section median 11 px (delta 11 px) |
| A2 | fix-later | - | x=0 y=177 w=1000 h=16 | x=0 y=177 w=1000 h=16 | gap 16 px vs section median 11 px (delta 5 px) |
| A2 | fix-later | - | x=0 y=801 w=1000 h=12 | x=0 y=801 w=1000 h=12 | gap 12 px vs section median 19 px (delta 7 px) |
| T1 | accept-as-legacy | - | x=336 y=8 w=4 h=3 | x=336 y=8 w=4 h=3 | text line height 3 px (1 component) → em ≈ 4.3 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=336 y=53 w=4 h=3 | x=336 y=53 w=4 h=3 | text line height 3 px (1 component) → em ≈ 4.3 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=14 y=90 w=8 h=4 | x=14 y=90 w=8 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=653 y=112 w=4 h=3 | x=653 y=112 w=4 h=3 | text line height 3 px (1 component) → em ≈ 4.3 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=653 y=142 w=4 h=3 | x=653 y=142 w=4 h=3 | text line height 3 px (1 component) → em ≈ 4.3 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=14 y=171 w=8 h=4 | x=14 y=171 w=8 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=14 y=379 w=8 h=4 | x=14 y=379 w=8 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| Q1 | fix-now | - | x=339 y=124 w=6 h=12 | x=339 y=124 w=6 h=12 | ink RGB (121, 125, 142) on background RGB (35, 39, 52) → contrast 3.6:1; role class Body; scrim-recovered pair |
| G1 | fix-later | - | x=12.0 y=373.0 w=85.0 h=15.0 | x=12 y=373 w=85 h=15 | Button 'Overdue' measures 15.0 window px on its min dimension (15.0 design-logical) |
| G2 | fix-later | - | x=0.0 y=98.0 w=1000.0 h=14.0 | x=0 y=98 w=1000 h=14 | off-ladder gap 14.0 window px (14.0 design-logical; nearest rung 12) between 'SectionHeader::disclosure-chevron' and 'Timer label' along the y axis |
| G2 | fix-later | - | x=0.0 y=137.0 w=1000.0 h=20.0 | x=0 y=137 w=1000 h=20 | off-ladder gap 20.0 window px (20.0 design-logical; nearest rung 16) between 'Alarm' and 'Habits' along the y axis |
| G2 | fix-later | - | x=0.0 y=179.0 w=1000.0 h=18.0 | x=0 y=179 w=1000 h=18 | off-ladder gap 18.0 window px (18.0 design-logical; nearest rung 16) between 'SectionHeader::disclosure-chevron' and 'hydrate' along the y axis |
| G2 | fix-later | - | x=0.0 y=230.0 w=1000.0 h=23.0 | x=0 y=230 w=1000 h=23 | off-ladder gap 23.0 window px (23.0 design-logical; nearest rung 24) between '1' and 'ModalDialogHost::body' along the y axis |
| G2 | fix-later | - | x=0.0 y=288.0 w=1000.0 h=10.0 | x=0 y=288 w=1000 h=10 | off-ladder gap 10.0 window px (10.0 design-logical; nearest rung 8) between '2026-11-05 reviewed.' and '1' along the y axis |
| G2 | fix-later | - | x=0.0 y=363.0 w=1000.0 h=10.0 | x=0 y=363 w=1000 h=10 | off-ladder gap 10.0 window px (10.0 design-logical; nearest rung 8) between '14' and 'Overdue' along the y axis |
| G2 | fix-later | - | x=0.0 y=501.0 w=1000.0 h=5.0 | x=0 y=501 w=1000 h=5 | off-ladder gap 5.0 window px (5.0 design-logical; nearest rung 4) between 'CheckBox::box' and 'Adherence 1/1' along the y axis |
| G2 | fix-later | - | x=332.0 y=0.0 w=20.0 h=900.0 | x=332 y=0 w=20 h=900 | off-ladder gap 20.0 window px (20.0 design-logical; nearest rung 16) between 'Today' and 'Toolbar::inbox-chip' along the x axis |
| G2 | fix-later | - | x=88.0 y=0.0 w=1.0 h=900.0 | x=88 y=0 w=1 h=900 | off-ladder gap 1.0 window px (1.0 design-logical; nearest rung 4) between '0' and '2' along the x axis |
| G2 | fix-later | - | x=97.0 y=0.0 w=3.0 h=900.0 | x=97 y=0 w=3 h=900 | off-ladder gap 3.0 window px (3.0 design-logical; nearest rung 4) between '2' and 'hydrate' along the x axis |
| G2 | fix-later | - | x=659.071 y=0.0 w=2.0 h=900.0 | x=659 y=0 w=2 h=900 | off-ladder gap 1.6 window px (1.6 design-logical; nearest rung 4) between '1' and 'Normal' along the x axis |
| G2 | fix-later | - | x=770.75 y=0.0 w=62.0 h=900.0 | x=771 y=0 w=62 h=900 | off-ladder gap 62.1 window px (62.1 design-logical; nearest rung 64) between '12m 0s' and 'Alarm' along the x axis |

### `icon-probe-0.5-392`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| M1 | accept-as-legacy | - | x=0 y=26 w=392 h=1 | x=0 y=52 w=784 h=2 | top margin 52.0 logical px (26 px at scale 0.5); nearest rung 48 px |
| M1 | accept-as-legacy | - | x=0 y=440 w=392 h=1 | x=0 y=880 w=784 h=2 | bottom margin 54.0 logical px (27 px at scale 0.5); nearest rung 48 px |
| M1 | accept-as-legacy | - | x=17 y=0 w=1 h=468 | x=34 y=0 w=2 h=936 | left margin 34.0 logical px (17 px at scale 0.5); nearest rung 32 px |
| M1 | accept-as-legacy | - | x=370 y=0 w=1 h=468 | x=740 y=0 w=2 h=936 | right margin 42.0 logical px (21 px at scale 0.5); nearest rung 48 px |
| A1 | accept-as-legacy | - | x=104 y=60 w=44 h=44 | x=208 y=120 w=88 h=88 | left edge at 104 px; nearest shared grid column 75 px (delta 29 px) |
| A1 | accept-as-legacy | - | x=123 y=387 w=6 h=6 | x=246 y=774 w=12 h=12 | left edge at 123 px; nearest shared grid column 75 px (delta 48 px) |
| A1 | accept-as-legacy | - | x=152 y=60 w=44 h=44 | x=304 y=120 w=88 h=88 | left edge at 152 px; nearest shared grid column 171 px (delta 19 px) |
| A2 | fix-later | - | x=0 y=104 w=392 h=19 | x=0 y=208 w=784 h=38 | gap 19 px vs section median 27 px (delta 8 px) |
| A2 | accept-as-legacy | - | x=0 y=143 w=392 h=42 | x=0 y=286 w=784 h=84 | gap 42 px vs section median 27 px (delta 15 px) |
| A2 | accept-as-legacy | - | x=0 y=249 w=392 h=18 | x=0 y=498 w=784 h=36 | gap 18 px vs section median 42 px (delta 24 px) |
| A2 | accept-as-legacy | - | x=0 y=273 w=392 h=18 | x=0 y=546 w=784 h=36 | gap 18 px vs section median 42 px (delta 24 px) |
| I1 | fix-later | - | x=25 y=26 w=10 h=7 | x=50 y=52 w=20 h=14 | icon bounding box 10 × 7 phys px → 20.0 × 14.0 logical px |
| I1 | fix-later | - | x=73 y=26 w=10 h=7 | x=146 y=52 w=20 h=14 | icon bounding box 10 × 7 phys px → 20.0 × 14.0 logical px |
| I1 | fix-later | - | x=121 y=26 w=10 h=7 | x=242 y=52 w=20 h=14 | icon bounding box 10 × 7 phys px → 20.0 × 14.0 logical px |
| I1 | fix-later | - | x=169 y=26 w=10 h=7 | x=338 y=52 w=20 h=14 | icon bounding box 10 × 7 phys px → 20.0 × 14.0 logical px |
| I1 | fix-later | - | x=217 y=26 w=10 h=7 | x=434 y=52 w=20 h=14 | icon bounding box 10 × 7 phys px → 20.0 × 14.0 logical px |
| I1 | fix-later | - | x=265 y=26 w=10 h=7 | x=530 y=52 w=20 h=14 | icon bounding box 10 × 7 phys px → 20.0 × 14.0 logical px |
| I1 | fix-later | - | x=313 y=26 w=10 h=7 | x=626 y=52 w=20 h=14 | icon bounding box 10 × 7 phys px → 20.0 × 14.0 logical px |
| I1 | fix-later | - | x=361 y=26 w=10 h=7 | x=722 y=52 w=20 h=14 | icon bounding box 10 × 7 phys px → 20.0 × 14.0 logical px |
| I1 | fix-later | - | x=104 y=60 w=44 h=44 | x=208 y=120 w=88 h=88 | icon bounding box 44 × 44 phys px → 88.0 × 88.0 logical px |
| I1 | fix-later | - | x=152 y=60 w=44 h=44 | x=304 y=120 w=88 h=88 | icon bounding box 44 × 44 phys px → 88.0 × 88.0 logical px |
| I1 | fix-later | - | x=25 y=78 w=10 h=7 | x=50 y=156 w=20 h=14 | icon bounding box 10 × 7 phys px → 20.0 × 14.0 logical px |
| I1 | fix-later | - | x=73 y=78 w=10 h=7 | x=146 y=156 w=20 h=14 | icon bounding box 10 × 7 phys px → 20.0 × 14.0 logical px |
| I1 | fix-later | - | x=112 y=123 w=28 h=20 | x=224 y=246 w=56 h=40 | icon bounding box 28 × 20 phys px → 56.0 × 40.0 logical px |
| I1 | fix-later | - | x=73 y=130 w=10 h=7 | x=146 y=260 w=20 h=14 | icon bounding box 10 × 7 phys px → 20.0 × 14.0 logical px |
| I1 | fix-later | - | x=17 y=182 w=10 h=7 | x=34 y=364 w=20 h=14 | icon bounding box 10 × 7 phys px → 20.0 × 14.0 logical px |

### `icon-probe-1.0-392`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| M1 | accept-as-legacy | - | x=0 y=26 w=392 h=1 | x=0 y=26 w=392 h=1 | top margin 26.0 logical px (26 px at scale 1.0); nearest rung 24 px |
| M1 | accept-as-legacy | - | x=371 y=0 w=1 h=468 | x=371 y=0 w=1 h=468 | right margin 20.0 logical px (20 px at scale 1.0); nearest rung 16 px |
| A1 | accept-as-legacy | - | x=104 y=60 w=44 h=44 | x=104 y=60 w=44 h=44 | left edge at 104 px; nearest shared grid column 73 px (delta 31 px) |
| A1 | accept-as-legacy | - | x=152 y=60 w=44 h=44 | x=152 y=60 w=44 h=44 | left edge at 152 px; nearest shared grid column 73 px (delta 79 px) |
| A2 | accept-as-legacy | - | x=0 y=33 w=392 h=27 | x=0 y=33 w=392 h=27 | gap 27 px vs section median 36 px (delta 9 px) |
| A2 | accept-as-legacy | - | x=0 y=104 w=392 h=19 | x=0 y=104 w=392 h=19 | gap 19 px vs section median 36 px (delta 17 px) |
| A2 | fix-later | - | x=0 y=143 w=392 h=42 | x=0 y=143 w=392 h=42 | gap 42 px vs section median 36 px (delta 6 px) |
| A2 | accept-as-legacy | - | x=0 y=188 w=392 h=52 | x=0 y=188 w=392 h=52 | gap 52 px vs section median 36 px (delta 16 px) |
| A2 | accept-as-legacy | - | x=0 y=252 w=392 h=13 | x=0 y=252 w=392 h=13 | gap 13 px vs section median 36 px (delta 23 px) |
| A2 | accept-as-legacy | - | x=0 y=275 w=392 h=13 | x=0 y=275 w=392 h=13 | gap 13 px vs section median 36 px (delta 23 px) |
| T1 | accept-as-legacy | - | x=27 y=132 w=6 h=4 | x=27 y=132 w=6 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=74 y=340 w=8 h=4 | x=74 y=340 w=8 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=81 y=433 w=3 h=3 | x=81 y=433 w=3 h=3 | text line height 3 px (1 component) → em ≈ 4.3 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=123 y=435 w=6 h=6 | x=123 y=435 w=6 h=6 | text line height 6 px (1 component) → em ≈ 8.6 logical px; nearest ladder rung 11 px |
| I1 | fix-later | - | x=25 y=26 w=10 h=7 | x=25 y=26 w=10 h=7 | icon bounding box 10 × 7 phys px → 10.0 × 7.0 logical px |
| I1 | fix-later | - | x=73 y=26 w=10 h=7 | x=73 y=26 w=10 h=7 | icon bounding box 10 × 7 phys px → 10.0 × 7.0 logical px |
| I1 | fix-later | - | x=121 y=26 w=10 h=7 | x=121 y=26 w=10 h=7 | icon bounding box 10 × 7 phys px → 10.0 × 7.0 logical px |
| I1 | fix-later | - | x=169 y=26 w=10 h=7 | x=169 y=26 w=10 h=7 | icon bounding box 10 × 7 phys px → 10.0 × 7.0 logical px |
| I1 | fix-later | - | x=217 y=26 w=10 h=7 | x=217 y=26 w=10 h=7 | icon bounding box 10 × 7 phys px → 10.0 × 7.0 logical px |
| I1 | fix-later | - | x=265 y=26 w=10 h=7 | x=265 y=26 w=10 h=7 | icon bounding box 10 × 7 phys px → 10.0 × 7.0 logical px |
| I1 | fix-later | - | x=313 y=26 w=10 h=7 | x=313 y=26 w=10 h=7 | icon bounding box 10 × 7 phys px → 10.0 × 7.0 logical px |
| I1 | fix-later | - | x=361 y=26 w=10 h=7 | x=361 y=26 w=10 h=7 | icon bounding box 10 × 7 phys px → 10.0 × 7.0 logical px |
| I1 | fix-later | - | x=104 y=60 w=44 h=44 | x=104 y=60 w=44 h=44 | icon bounding box 44 × 44 phys px → 44.0 × 44.0 logical px |
| I1 | fix-later | - | x=152 y=60 w=44 h=44 | x=152 y=60 w=44 h=44 | icon bounding box 44 × 44 phys px → 44.0 × 44.0 logical px |
| I1 | fix-later | - | x=25 y=78 w=10 h=7 | x=25 y=78 w=10 h=7 | icon bounding box 10 × 7 phys px → 10.0 × 7.0 logical px |
| I1 | fix-later | - | x=73 y=78 w=10 h=7 | x=73 y=78 w=10 h=7 | icon bounding box 10 × 7 phys px → 10.0 × 7.0 logical px |
| I1 | fix-later | - | x=112 y=123 w=28 h=20 | x=112 y=123 w=28 h=20 | icon bounding box 28 × 20 phys px → 28.0 × 20.0 logical px |
| I1 | fix-later | - | x=73 y=130 w=10 h=7 | x=73 y=130 w=10 h=7 | icon bounding box 10 × 7 phys px → 10.0 × 7.0 logical px |
| I1 | fix-later | - | x=17 y=182 w=10 h=7 | x=17 y=182 w=10 h=7 | icon bounding box 10 × 7 phys px → 10.0 × 7.0 logical px |
| I1 | fix-later | - | x=121 y=240 w=10 h=9 | x=121 y=240 w=10 h=9 | icon bounding box 10 × 9 phys px → 10.0 × 9.0 logical px |
| I1 | fix-later | - | x=169 y=241 w=10 h=7 | x=169 y=241 w=10 h=7 | icon bounding box 10 × 7 phys px → 10.0 × 7.0 logical px |
| I1 | fix-later | - | x=218 y=242 w=8 h=8 | x=218 y=242 w=8 h=8 | icon bounding box 8 × 8 phys px → 8.0 × 8.0 logical px |
| I1 | fix-later | - | x=268 y=242 w=5 h=8 | x=268 y=242 w=5 h=8 | icon bounding box 5 × 8 phys px → 5.0 × 8.0 logical px |
| I1 | fix-later | - | x=314 y=242 w=8 h=8 | x=314 y=242 w=8 h=8 | icon bounding box 8 × 8 phys px → 8.0 × 8.0 logical px |
| I1 | fix-later | - | x=170 y=265 w=9 h=10 | x=170 y=265 w=9 h=10 | icon bounding box 9 × 10 phys px → 9.0 × 10.0 logical px |
| I1 | fix-later | - | x=27 y=290 w=5 h=8 | x=27 y=290 w=5 h=8 | icon bounding box 5 × 8 phys px → 5.0 × 8.0 logical px |
| I1 | fix-later | - | x=121 y=290 w=10 h=7 | x=121 y=290 w=10 h=7 | icon bounding box 10 × 7 phys px → 10.0 × 7.0 logical px |
| I1 | fix-later | - | x=123 y=435 w=6 h=6 | x=123 y=435 w=6 h=6 | icon bounding box 6 × 6 phys px → 6.0 × 6.0 logical px |

### `icon-probe-3.0-392`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| A1 | accept-as-legacy | - | x=104 y=60 w=44 h=44 | x=35 y=20 w=15 h=15 | left edge at 104 px; nearest shared grid column 63 px (delta 41 px) |
| A1 | accept-as-legacy | - | x=152 y=60 w=44 h=44 | x=51 y=20 w=15 h=15 | left edge at 152 px; nearest shared grid column 63 px (delta 89 px) |
| A1 | accept-as-legacy | - | x=162 y=229 w=75 h=82 | x=54 y=76 w=25 h=27 | left edge at 162 px; nearest shared grid column 63 px (delta 99 px) |
| A2 | fix-later | - | x=0 y=33 w=392 h=27 | x=0 y=11 w=131 h=9 | gap 27 px vs section median 19 px (delta 8 px) |
| A2 | accept-as-legacy | - | x=0 y=143 w=392 h=42 | x=0 y=48 w=131 h=14 | gap 42 px vs section median 19 px (delta 23 px) |
| A2 | accept-as-legacy | - | x=0 y=188 w=392 h=41 | x=0 y=63 w=131 h=14 | gap 41 px vs section median 19 px (delta 22 px) |
| T1 | accept-as-legacy | - | x=25 y=26 w=10 h=7 | x=8 y=9 w=3 h=2 | text line height 7 px (1 component) → em ≈ 3.3 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=73 y=26 w=10 h=7 | x=24 y=9 w=3 h=2 | text line height 7 px (1 component) → em ≈ 3.3 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=121 y=26 w=10 h=7 | x=40 y=9 w=3 h=2 | text line height 7 px (1 component) → em ≈ 3.3 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=169 y=26 w=10 h=7 | x=56 y=9 w=3 h=2 | text line height 7 px (1 component) → em ≈ 3.3 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=217 y=26 w=10 h=7 | x=72 y=9 w=3 h=2 | text line height 7 px (1 component) → em ≈ 3.3 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=265 y=26 w=10 h=7 | x=88 y=9 w=3 h=2 | text line height 7 px (1 component) → em ≈ 3.3 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=313 y=26 w=10 h=7 | x=104 y=9 w=3 h=2 | text line height 7 px (1 component) → em ≈ 3.3 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=361 y=26 w=10 h=7 | x=120 y=9 w=3 h=2 | text line height 7 px (1 component) → em ≈ 3.3 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=25 y=78 w=10 h=7 | x=8 y=26 w=3 h=2 | text line height 7 px (1 component) → em ≈ 3.3 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=73 y=78 w=10 h=7 | x=24 y=26 w=3 h=2 | text line height 7 px (1 component) → em ≈ 3.3 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=73 y=130 w=10 h=7 | x=24 y=43 w=3 h=2 | text line height 7 px (1 component) → em ≈ 3.3 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=27 y=132 w=6 h=4 | x=9 y=44 w=2 h=1 | text line height 4 px (1 component) → em ≈ 1.9 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=17 y=182 w=10 h=7 | x=6 y=61 w=3 h=2 | text line height 7 px (1 component) → em ≈ 3.3 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=161 y=231 w=25 h=17 | x=54 y=77 w=8 h=6 | text line height 17 px (2 components) → em ≈ 8.1 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=354 y=244 w=24 h=4 | x=118 y=81 w=8 h=1 | text line height 4 px (1 component) → em ≈ 1.9 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=122 y=258 w=8 h=5 | x=41 y=86 w=3 h=2 | text line height 5 px (1 component) → em ≈ 2.4 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=313 y=277 w=10 h=4 | x=104 y=92 w=3 h=1 | text line height 4 px (1 component) → em ≈ 1.9 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=13 y=325 w=34 h=19 | x=4 y=108 w=11 h=6 | text line height 19 px (3 components) → em ≈ 9.0 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=67 y=336 w=22 h=12 | x=22 y=112 w=7 h=4 | text line height 12 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=13 y=340 w=34 h=19 | x=4 y=113 w=11 h=6 | text line height 19 px (3 components) → em ≈ 9.0 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=26 y=402 w=8 h=5 | x=9 y=134 w=3 h=2 | text line height 5 px (1 component) → em ≈ 2.4 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=87 y=423 w=8 h=8 | x=29 y=141 w=3 h=3 | text line height 8 px (1 component) → em ≈ 3.8 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=117 y=429 w=18 h=18 | x=39 y=143 w=6 h=6 | text line height 18 px (1 component) → em ≈ 8.6 logical px; nearest ladder rung 11 px |
| Q1 | fix-now | - | x=102 y=58 w=96 h=48 | x=34 y=19 w=32 h=16 | ink RGB (65, 71, 88) on background RGB (29, 31, 38) → contrast 1.8:1; role class Large; scrim-recovered pair |
| I1 | fix-later | - | x=25 y=26 w=10 h=7 | x=8 y=9 w=3 h=2 | icon bounding box 10 × 7 phys px → 3.3 × 2.3 logical px |
| I1 | fix-later | - | x=73 y=26 w=10 h=7 | x=24 y=9 w=3 h=2 | icon bounding box 10 × 7 phys px → 3.3 × 2.3 logical px |
| I1 | fix-later | - | x=121 y=26 w=10 h=7 | x=40 y=9 w=3 h=2 | icon bounding box 10 × 7 phys px → 3.3 × 2.3 logical px |
| I1 | fix-later | - | x=169 y=26 w=10 h=7 | x=56 y=9 w=3 h=2 | icon bounding box 10 × 7 phys px → 3.3 × 2.3 logical px |
| I1 | fix-later | - | x=217 y=26 w=10 h=7 | x=72 y=9 w=3 h=2 | icon bounding box 10 × 7 phys px → 3.3 × 2.3 logical px |
| I1 | fix-later | - | x=265 y=26 w=10 h=7 | x=88 y=9 w=3 h=2 | icon bounding box 10 × 7 phys px → 3.3 × 2.3 logical px |
| I1 | fix-later | - | x=313 y=26 w=10 h=7 | x=104 y=9 w=3 h=2 | icon bounding box 10 × 7 phys px → 3.3 × 2.3 logical px |
| I1 | fix-later | - | x=361 y=26 w=10 h=7 | x=120 y=9 w=3 h=2 | icon bounding box 10 × 7 phys px → 3.3 × 2.3 logical px |
| I1 | fix-later | - | x=25 y=78 w=10 h=7 | x=8 y=26 w=3 h=2 | icon bounding box 10 × 7 phys px → 3.3 × 2.3 logical px |
| I1 | fix-later | - | x=73 y=78 w=10 h=7 | x=24 y=26 w=3 h=2 | icon bounding box 10 × 7 phys px → 3.3 × 2.3 logical px |
| I1 | fix-later | - | x=112 y=123 w=28 h=20 | x=37 y=41 w=9 h=7 | icon bounding box 28 × 20 phys px → 9.3 × 6.7 logical px |
| I1 | fix-later | - | x=73 y=130 w=10 h=7 | x=24 y=43 w=3 h=2 | icon bounding box 10 × 7 phys px → 3.3 × 2.3 logical px |
| I1 | fix-later | - | x=17 y=182 w=10 h=7 | x=6 y=61 w=3 h=2 | icon bounding box 10 × 7 phys px → 3.3 × 2.3 logical px |
| I1 | fix-later | - | x=210 y=234 w=24 h=24 | x=70 y=78 w=8 h=8 | icon bounding box 24 × 24 phys px → 8.0 × 8.0 logical px |
| I1 | fix-later | - | x=307 y=235 w=22 h=22 | x=102 y=78 w=7 h=7 | icon bounding box 22 × 22 phys px → 7.3 × 7.3 logical px |
| I1 | fix-later | - | x=162 y=255 w=27 h=30 | x=54 y=85 w=9 h=10 | icon bounding box 27 × 30 phys px → 9.0 × 10.0 logical px |
| I1 | fix-later | - | x=361 y=277 w=22 h=23 | x=120 y=92 w=7 h=8 | icon bounding box 22 × 23 phys px → 7.3 × 7.7 logical px |
| I1 | fix-later | - | x=112 y=283 w=28 h=20 | x=37 y=94 w=9 h=7 | icon bounding box 28 × 20 phys px → 9.3 × 6.7 logical px |
| I1 | fix-later | - | x=87 y=423 w=8 h=8 | x=29 y=141 w=3 h=3 | icon bounding box 8 × 8 phys px → 2.7 × 2.7 logical px |
| I1 | fix-later | - | x=117 y=429 w=18 h=18 | x=39 y=143 w=6 h=6 | icon bounding box 18 × 18 phys px → 6.0 × 6.0 logical px |

### `kiosk-board-0.5-1000`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| C1 | accept-as-legacy | chrome-speck | x=0 y=33 w=1 h=3 | x=0 y=66 w=2 h=6 | content run touches the left edge (extent 3 px along the edge) — sub-severing extent 3 px at the chrome scale with no track-column signature (near-floor band 20 px = 2% of the edge) |
| A1 | accept-as-legacy | - | x=20 y=890 w=510 h=8 | x=40 y=1780 w=1020 h=16 | left edge at 20 px; nearest shared grid column 12 px (delta 8 px) |
| A1 | accept-as-legacy | - | x=462 y=4 w=28 h=24 | x=924 y=8 w=56 h=48 | left edge at 462 px; nearest shared grid column 12 px (delta 450 px) |
| A1 | accept-as-legacy | - | x=494 y=890 w=36 h=8 | x=988 y=1780 w=72 h=16 | left edge at 494 px; nearest shared grid column 12 px (delta 482 px) |
| A1 | accept-as-legacy | - | x=496 y=4 w=6 h=24 | x=992 y=8 w=12 h=48 | left edge at 496 px; nearest shared grid column 12 px (delta 484 px) |
| A1 | accept-as-legacy | - | x=503 y=4 w=16 h=24 | x=1006 y=8 w=32 h=48 | left edge at 503 px; nearest shared grid column 12 px (delta 491 px) |
| A1 | accept-as-legacy | - | x=953 y=60 w=7 h=20 | x=1906 y=120 w=14 h=40 | left edge at 953 px; nearest shared grid column 999 px (delta 46 px) |
| A1 | accept-as-legacy | - | x=980 y=4 w=6 h=24 | x=1960 y=8 w=12 h=48 | left edge at 980 px; nearest shared grid column 999 px (delta 19 px) |
| A2 | accept-as-legacy | - | x=0 y=45 w=1000 h=15 | x=0 y=90 w=2000 h=30 | gap 15 px vs section median 6 px (delta 9 px) |
| A2 | fix-later | - | x=0 y=80 w=1000 h=2 | x=0 y=160 w=2000 h=4 | gap 2 px vs section median 6 px (delta 4 px) |

### `kiosk-today-0.5-1000`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| A1 | fix-later | - | x=12 y=874 w=19 h=7 | x=24 y=1748 w=38 h=14 | left edge at 12 px; nearest shared grid column 10 px (delta 2 px) |
| A1 | fix-later | - | x=14 y=4 w=12 h=24 | x=28 y=8 w=24 h=48 | left edge at 14 px; nearest shared grid column 10 px (delta 4 px) |
| A1 | fix-later | - | x=20 y=890 w=510 h=8 | x=40 y=1780 w=1020 h=16 | left edge at 20 px; nearest shared grid column 23 px (delta 3 px) |
| A1 | accept-as-legacy | - | x=49 y=57 w=33 h=7 | x=98 y=114 w=66 h=14 | left edge at 49 px; nearest shared grid column 36 px (delta 13 px) |
| A1 | accept-as-legacy | - | x=51 y=856 w=15 h=8 | x=102 y=1712 w=30 h=16 | left edge at 51 px; nearest shared grid column 36 px (delta 15 px) |
| A1 | accept-as-legacy | - | x=60 y=57 w=22 h=7 | x=120 y=114 w=44 h=14 | left edge at 60 px; nearest shared grid column 36 px (delta 24 px) |
| A1 | accept-as-legacy | - | x=65 y=57 w=17 h=7 | x=130 y=114 w=34 h=14 | left edge at 65 px; nearest shared grid column 36 px (delta 29 px) |
| A1 | accept-as-legacy | - | x=68 y=856 w=19 h=8 | x=136 y=1712 w=38 h=16 | left edge at 68 px; nearest shared grid column 36 px (delta 32 px) |
| A1 | accept-as-legacy | - | x=116 y=57 w=10 h=7 | x=232 y=114 w=20 h=14 | left edge at 116 px; nearest shared grid column 36 px (delta 80 px) |
| A1 | accept-as-legacy | - | x=127 y=856 w=23 h=8 | x=254 y=1712 w=46 h=16 | left edge at 127 px; nearest shared grid column 210 px (delta 83 px) |
| A1 | accept-as-legacy | - | x=159 y=57 w=17 h=7 | x=318 y=114 w=34 h=14 | left edge at 159 px; nearest shared grid column 210 px (delta 51 px) |
| A1 | accept-as-legacy | - | x=176 y=856 w=24 h=8 | x=352 y=1712 w=48 h=16 | left edge at 176 px; nearest shared grid column 210 px (delta 34 px) |
| A1 | accept-as-legacy | - | x=178 y=57 w=31 h=7 | x=356 y=114 w=62 h=14 | left edge at 178 px; nearest shared grid column 210 px (delta 32 px) |
| A1 | accept-as-legacy | - | x=182 y=57 w=27 h=7 | x=364 y=114 w=54 h=14 | left edge at 182 px; nearest shared grid column 210 px (delta 28 px) |
| A1 | accept-as-legacy | - | x=196 y=57 w=13 h=7 | x=392 y=114 w=26 h=14 | left edge at 196 px; nearest shared grid column 210 px (delta 14 px) |
| A1 | accept-as-legacy | - | x=202 y=57 w=7 h=7 | x=404 y=114 w=14 h=14 | left edge at 202 px; nearest shared grid column 210 px (delta 8 px) |
| A1 | accept-as-legacy | - | x=226 y=57 w=26 h=7 | x=452 y=114 w=52 h=14 | left edge at 226 px; nearest shared grid column 211 px (delta 15 px) |
| A1 | accept-as-legacy | - | x=472 y=4 w=12 h=24 | x=944 y=8 w=24 h=48 | left edge at 472 px; nearest shared grid column 211 px (delta 261 px) |
| A1 | accept-as-legacy | - | x=485 y=4 w=6 h=24 | x=970 y=8 w=12 h=48 | left edge at 485 px; nearest shared grid column 211 px (delta 274 px) |
| A1 | accept-as-legacy | - | x=494 y=890 w=36 h=8 | x=988 y=1780 w=72 h=16 | left edge at 494 px; nearest shared grid column 211 px (delta 283 px) |
| A1 | accept-as-legacy | - | x=496 y=4 w=29 h=24 | x=992 y=8 w=58 h=48 | left edge at 496 px; nearest shared grid column 211 px (delta 285 px) |
| A1 | accept-as-legacy | - | x=630 y=874 w=18 h=7 | x=1260 y=1748 w=36 h=14 | left edge at 630 px; nearest shared grid column 960 px (delta 330 px) |
| A1 | accept-as-legacy | - | x=638 y=874 w=10 h=7 | x=1276 y=1748 w=20 h=14 | left edge at 638 px; nearest shared grid column 960 px (delta 322 px) |
| A1 | accept-as-legacy | - | x=642 y=874 w=6 h=7 | x=1284 y=1748 w=12 h=14 | left edge at 642 px; nearest shared grid column 960 px (delta 318 px) |
| A1 | accept-as-legacy | - | x=653 y=874 w=313 h=7 | x=1306 y=1748 w=626 h=14 | left edge at 653 px; nearest shared grid column 960 px (delta 307 px) |
| A1 | accept-as-legacy | - | x=693 y=856 w=18 h=8 | x=1386 y=1712 w=36 h=16 | left edge at 693 px; nearest shared grid column 960 px (delta 267 px) |
| A1 | accept-as-legacy | - | x=701 y=856 w=10 h=8 | x=1402 y=1712 w=20 h=16 | left edge at 701 px; nearest shared grid column 960 px (delta 259 px) |
| A1 | accept-as-legacy | - | x=705 y=856 w=6 h=8 | x=1410 y=1712 w=12 h=16 | left edge at 705 px; nearest shared grid column 960 px (delta 255 px) |
| A1 | accept-as-legacy | - | x=716 y=856 w=250 h=8 | x=1432 y=1712 w=500 h=16 | left edge at 716 px; nearest shared grid column 960 px (delta 244 px) |
| A1 | accept-as-legacy | - | x=975 y=118 w=10 h=6 | x=1950 y=236 w=20 h=12 | left edge at 975 px; nearest shared grid column 960 px (delta 15 px) |
| A1 | accept-as-legacy | - | x=980 y=4 w=6 h=24 | x=1960 y=8 w=12 h=48 | left edge at 980 px; nearest shared grid column 999 px (delta 19 px) |
| A2 | fix-later | - | x=0 y=28 w=1000 h=4 | x=0 y=56 w=2000 h=8 | gap 4 px vs section median 9 px (delta 5 px) |
| A2 | fix-later | - | x=0 y=80 w=1000 h=5 | x=0 y=160 w=2000 h=10 | gap 5 px vs section median 9 px (delta 4 px) |
| A2 | fix-later | - | x=0 y=90 w=1000 h=14 | x=0 y=180 w=2000 h=28 | gap 14 px vs section median 9 px (delta 5 px) |
| A2 | fix-later | - | x=0 y=124 w=1000 h=12 | x=0 y=248 w=2000 h=24 | gap 12 px vs section median 9 px (delta 3 px) |
| A2 | fix-later | - | x=0 y=141 w=1000 h=4 | x=0 y=282 w=2000 h=8 | gap 4 px vs section median 9 px (delta 5 px) |
| A2 | fix-later | - | x=0 y=171 w=1000 h=5 | x=0 y=342 w=2000 h=10 | gap 5 px vs section median 9 px (delta 4 px) |
| A2 | fix-later | - | x=0 y=177 w=1000 h=1 | x=0 y=354 w=2000 h=2 | gap 1 px vs section median 9 px (delta 8 px) |
| A2 | fix-later | - | x=0 y=850 w=1000 h=6 | x=0 y=1700 w=2000 h=12 | gap 6 px vs section median 9 px (delta 3 px) |

### `labels-form-open-1.0-1000`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| A1 | accept-as-legacy | - | x=16 y=881 w=15 h=15 | x=16 y=881 w=15 h=15 | left edge at 16 px; nearest shared grid column 9 px (delta 7 px) |
| A1 | accept-as-legacy | - | x=57 y=21 w=29 h=23 | x=57 y=21 w=29 h=23 | left edge at 57 px; nearest shared grid column 40 px (delta 17 px) |
| A1 | accept-as-legacy | - | x=60 y=79 w=16 h=20 | x=60 y=79 w=16 h=20 | left edge at 60 px; nearest shared grid column 40 px (delta 20 px) |
| A1 | accept-as-legacy | - | x=74 y=223 w=19 h=421 | x=74 y=223 w=19 h=421 | left edge at 74 px; nearest shared grid column 40 px (delta 34 px) |
| A1 | accept-as-legacy | - | x=145 y=79 w=29 h=20 | x=145 y=79 w=29 h=20 | left edge at 145 px; nearest shared grid column 170 px (delta 25 px) |
| A1 | accept-as-legacy | - | x=158 y=223 w=15 h=421 | x=158 y=223 w=15 h=421 | left edge at 158 px; nearest shared grid column 170 px (delta 12 px) |
| A1 | accept-as-legacy | - | x=221 y=223 w=15 h=421 | x=221 y=223 w=15 h=421 | left edge at 221 px; nearest shared grid column 234 px (delta 13 px) |
| A1 | accept-as-legacy | - | x=279 y=223 w=401 h=421 | x=279 y=223 w=401 h=421 | left edge at 279 px; nearest shared grid column 269 px (delta 10 px) |
| A1 | accept-as-legacy | - | x=291 y=223 w=389 h=421 | x=291 y=223 w=389 h=421 | left edge at 291 px; nearest shared grid column 298 px (delta 7 px) |
| A1 | accept-as-legacy | - | x=347 y=21 w=13 h=23 | x=347 y=21 w=13 h=23 | left edge at 347 px; nearest shared grid column 357 px (delta 10 px) |
| A1 | accept-as-legacy | - | x=474 y=21 w=19 h=23 | x=474 y=21 w=19 h=23 | left edge at 474 px; nearest shared grid column 364 px (delta 110 px) |
| A1 | accept-as-legacy | - | x=678 y=21 w=12 h=23 | x=678 y=21 w=12 h=23 | left edge at 678 px; nearest shared grid column 654 px (delta 24 px) |
| A1 | accept-as-legacy | - | x=854 y=8 w=15 h=12 | x=854 y=8 w=15 h=12 | left edge at 854 px; nearest shared grid column 654 px (delta 200 px) |
| A2 | accept-as-legacy | - | x=0 y=20 w=1000 h=1 | x=0 y=20 w=1000 h=1 | gap 1 px vs section median 19 px (delta 18 px) |
| A2 | accept-as-legacy | - | x=0 y=44 w=1000 h=9 | x=0 y=44 w=1000 h=9 | gap 9 px vs section median 19 px (delta 10 px) |
| A2 | fix-later | - | x=0 y=56 w=1000 h=23 | x=0 y=56 w=1000 h=23 | gap 23 px vs section median 19 px (delta 4 px) |
| A2 | accept-as-legacy | - | x=0 y=128 w=1000 h=7 | x=0 y=128 w=1000 h=7 | gap 7 px vs section median 19 px (delta 12 px) |
| A2 | accept-as-legacy | - | x=0 y=175 w=1000 h=4 | x=0 y=175 w=1000 h=4 | gap 4 px vs section median 19 px (delta 15 px) |
| A2 | accept-as-legacy | - | x=0 y=182 w=1000 h=6 | x=0 y=182 w=1000 h=6 | gap 6 px vs section median 19 px (delta 13 px) |
| A2 | accept-as-legacy | - | x=0 y=190 w=1000 h=33 | x=0 y=190 w=1000 h=33 | gap 33 px vs section median 19 px (delta 14 px) |
| A2 | accept-as-legacy | - | x=0 y=644 w=1000 h=39 | x=0 y=644 w=1000 h=39 | gap 39 px vs section median 19 px (delta 20 px) |
| T1 | accept-as-legacy | - | x=643 y=8 w=4 h=3 | x=643 y=8 w=4 h=3 | text line height 3 px (1 component) → em ≈ 4.3 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=164 y=23 w=9 h=4 | x=164 y=23 w=9 h=4 | text line height 4 px (2 components) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=234 y=23 w=3 h=4 | x=234 y=23 w=3 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | fix-later | - | x=335 y=23 w=73 h=17 | x=335 y=23 w=73 h=17 | text line height 17 px (6 components) → em ≈ 24.3 logical px; nearest ladder rung 20 px |
| T1 | accept-as-legacy | - | x=594 y=23 w=3 h=4 | x=594 y=23 w=3 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=643 y=53 w=4 h=3 | x=643 y=53 w=4 h=3 | text line height 3 px (1 component) → em ≈ 4.3 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=252 y=79 w=9 h=4 | x=252 y=79 w=9 h=4 | text line height 4 px (2 components) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=322 y=79 w=3 h=4 | x=322 y=79 w=3 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | fix-later | - | x=423 y=79 w=73 h=17 | x=423 y=79 w=73 h=17 | text line height 17 px (6 components) → em ≈ 24.3 logical px; nearest ladder rung 20 px |
| T1 | accept-as-legacy | - | x=682 y=79 w=3 h=4 | x=682 y=79 w=3 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=20 y=83 w=4 h=6 | x=20 y=83 w=4 h=6 | text line height 6 px (1 component) → em ≈ 8.6 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=488 y=179 w=8 h=4 | x=488 y=179 w=8 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=978 y=179 w=8 h=4 | x=978 y=179 w=8 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |

### `labels-overlay-1.0-1000`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| A1 | fix-later | - | x=57 y=21 w=29 h=23 | x=57 y=21 w=29 h=23 | left edge at 57 px; nearest shared grid column 60 px (delta 3 px) |
| A1 | accept-as-legacy | - | x=135 y=378 w=20 h=121 | x=135 y=378 w=20 h=121 | left edge at 135 px; nearest shared grid column 116 px (delta 19 px) |
| A1 | accept-as-legacy | - | x=145 y=79 w=29 h=20 | x=145 y=79 w=29 h=20 | left edge at 145 px; nearest shared grid column 170 px (delta 25 px) |
| A1 | accept-as-legacy | - | x=158 y=378 w=15 h=121 | x=158 y=378 w=15 h=121 | left edge at 158 px; nearest shared grid column 170 px (delta 12 px) |
| A1 | accept-as-legacy | - | x=221 y=378 w=15 h=121 | x=221 y=378 w=15 h=121 | left edge at 221 px; nearest shared grid column 234 px (delta 13 px) |
| A1 | accept-as-legacy | - | x=279 y=378 w=401 h=121 | x=279 y=378 w=401 h=121 | left edge at 279 px; nearest shared grid column 269 px (delta 10 px) |
| A1 | accept-as-legacy | - | x=291 y=378 w=389 h=121 | x=291 y=378 w=389 h=121 | left edge at 291 px; nearest shared grid column 298 px (delta 7 px) |
| A1 | accept-as-legacy | - | x=347 y=21 w=13 h=23 | x=347 y=21 w=13 h=23 | left edge at 347 px; nearest shared grid column 357 px (delta 10 px) |
| A1 | accept-as-legacy | - | x=474 y=21 w=19 h=23 | x=474 y=21 w=19 h=23 | left edge at 474 px; nearest shared grid column 364 px (delta 110 px) |
| A1 | accept-as-legacy | - | x=678 y=21 w=12 h=23 | x=678 y=21 w=12 h=23 | left edge at 678 px; nearest shared grid column 654 px (delta 24 px) |
| A1 | accept-as-legacy | - | x=854 y=8 w=15 h=12 | x=854 y=8 w=15 h=12 | left edge at 854 px; nearest shared grid column 654 px (delta 200 px) |
| A2 | accept-as-legacy | - | x=0 y=20 w=1000 h=1 | x=0 y=20 w=1000 h=1 | gap 1 px vs section median 13 px (delta 12 px) |
| A2 | fix-later | - | x=0 y=44 w=1000 h=9 | x=0 y=44 w=1000 h=9 | gap 9 px vs section median 13 px (delta 4 px) |
| A2 | accept-as-legacy | - | x=0 y=56 w=1000 h=23 | x=0 y=56 w=1000 h=23 | gap 23 px vs section median 13 px (delta 10 px) |
| A2 | fix-later | - | x=0 y=99 w=1000 h=20 | x=0 y=99 w=1000 h=20 | gap 20 px vs section median 13 px (delta 7 px) |
| A2 | fix-later | - | x=0 y=128 w=1000 h=7 | x=0 y=128 w=1000 h=7 | gap 7 px vs section median 13 px (delta 6 px) |
| A2 | fix-later | - | x=0 y=145 w=1000 h=19 | x=0 y=145 w=1000 h=19 | gap 19 px vs section median 13 px (delta 6 px) |
| A2 | accept-as-legacy | - | x=0 y=175 w=1000 h=4 | x=0 y=175 w=1000 h=4 | gap 4 px vs section median 13 px (delta 9 px) |
| A2 | fix-later | - | x=0 y=182 w=1000 h=6 | x=0 y=182 w=1000 h=6 | gap 6 px vs section median 13 px (delta 7 px) |
| A2 | accept-as-legacy | - | x=0 y=190 w=1000 h=33 | x=0 y=190 w=1000 h=33 | gap 33 px vs section median 13 px (delta 20 px) |
| A2 | accept-as-legacy | - | x=0 y=235 w=1000 h=33 | x=0 y=235 w=1000 h=33 | gap 33 px vs section median 13 px (delta 20 px) |
| A2 | accept-as-legacy | - | x=0 y=277 w=1000 h=35 | x=0 y=277 w=1000 h=35 | gap 35 px vs section median 13 px (delta 22 px) |
| A2 | accept-as-legacy | - | x=0 y=313 w=1000 h=2 | x=0 y=313 w=1000 h=2 | gap 2 px vs section median 13 px (delta 11 px) |
| A2 | accept-as-legacy | - | x=0 y=317 w=1000 h=2 | x=0 y=317 w=1000 h=2 | gap 2 px vs section median 13 px (delta 11 px) |
| A2 | accept-as-legacy | - | x=0 y=320 w=1000 h=28 | x=0 y=320 w=1000 h=28 | gap 28 px vs section median 13 px (delta 15 px) |
| T1 | accept-as-legacy | - | x=643 y=8 w=4 h=3 | x=643 y=8 w=4 h=3 | text line height 3 px (1 component) → em ≈ 4.3 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=164 y=23 w=9 h=4 | x=164 y=23 w=9 h=4 | text line height 4 px (2 components) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=234 y=23 w=3 h=4 | x=234 y=23 w=3 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | fix-later | - | x=335 y=23 w=73 h=17 | x=335 y=23 w=73 h=17 | text line height 17 px (6 components) → em ≈ 24.3 logical px; nearest ladder rung 20 px |
| T1 | accept-as-legacy | - | x=594 y=23 w=3 h=4 | x=594 y=23 w=3 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=643 y=53 w=4 h=3 | x=643 y=53 w=4 h=3 | text line height 3 px (1 component) → em ≈ 4.3 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=252 y=79 w=9 h=4 | x=252 y=79 w=9 h=4 | text line height 4 px (2 components) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=322 y=79 w=3 h=4 | x=322 y=79 w=3 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | fix-later | - | x=423 y=79 w=73 h=17 | x=423 y=79 w=73 h=17 | text line height 17 px (6 components) → em ≈ 24.3 logical px; nearest ladder rung 20 px |
| T1 | accept-as-legacy | - | x=682 y=79 w=3 h=4 | x=682 y=79 w=3 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=20 y=83 w=4 h=6 | x=20 y=83 w=4 h=6 | text line height 6 px (1 component) → em ≈ 8.6 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=488 y=179 w=8 h=4 | x=488 y=179 w=8 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=978 y=179 w=8 h=4 | x=978 y=179 w=8 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |

### `labels-submenu-1.0-1000`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| C1 | fix-now | real-clip | x=0 y=69 w=1 h=35 | x=0 y=69 w=1 h=35 | content run touches the left edge (extent 35 px along the edge) — extent 35 px at/above the 12 px severing floor |
| A1 | accept-as-legacy | - | x=8 y=304 w=32 h=329 | x=8 y=304 w=32 h=329 | left edge at 8 px; nearest shared grid column 16 px (delta 8 px) |
| A1 | accept-as-legacy | - | x=41 y=304 w=13 h=329 | x=41 y=304 w=13 h=329 | left edge at 41 px; nearest shared grid column 21 px (delta 20 px) |
| A1 | accept-as-legacy | - | x=54 y=8 w=18 h=48 | x=54 y=8 w=18 h=48 | left edge at 54 px; nearest shared grid column 21 px (delta 33 px) |
| A1 | accept-as-legacy | - | x=72 y=304 w=70 h=329 | x=72 y=304 w=70 h=329 | left edge at 72 px; nearest shared grid column 21 px (delta 51 px) |
| A1 | accept-as-legacy | - | x=165 y=304 w=19 h=329 | x=165 y=304 w=19 h=329 | left edge at 165 px; nearest shared grid column 21 px (delta 144 px) |
| A1 | accept-as-legacy | - | x=225 y=8 w=56 h=48 | x=225 y=8 w=56 h=48 | left edge at 225 px; nearest shared grid column 411 px (delta 186 px) |
| A1 | accept-as-legacy | - | x=344 y=304 w=26 h=329 | x=344 y=304 w=26 h=329 | left edge at 344 px; nearest shared grid column 411 px (delta 67 px) |
| A1 | accept-as-legacy | - | x=374 y=304 w=12 h=329 | x=374 y=304 w=12 h=329 | left edge at 374 px; nearest shared grid column 411 px (delta 37 px) |
| A1 | accept-as-legacy | - | x=488 y=164 w=440 h=90 | x=488 y=164 w=440 h=90 | left edge at 488 px; nearest shared grid column 452 px (delta 36 px) |
| A1 | accept-as-legacy | - | x=907 y=120 w=13 h=40 | x=907 y=120 w=13 h=40 | left edge at 907 px; nearest shared grid column 452 px (delta 455 px) |
| A2 | fix-later | - | x=0 y=56 w=1000 h=8 | x=0 y=56 w=1000 h=8 | gap 8 px vs section median 14 px (delta 6 px) |
| A2 | fix-later | - | x=0 y=72 w=1000 h=6 | x=0 y=72 w=1000 h=6 | gap 6 px vs section median 14 px (delta 8 px) |
| A2 | accept-as-legacy | - | x=0 y=160 w=1000 h=4 | x=0 y=160 w=1000 h=4 | gap 4 px vs section median 14 px (delta 10 px) |
| A2 | accept-as-legacy | - | x=0 y=254 w=1000 h=50 | x=0 y=254 w=1000 h=50 | gap 50 px vs section median 14 px (delta 36 px) |
| Q1 | fix-now | - | x=162 y=62 w=12 h=12 | x=162 y=62 w=12 h=12 | ink RGB (27, 29, 36) on background RGB (29, 31, 38) → contrast 1.0:1; role class Body; scrim-recovered pair |
| Q1 | fix-now | - | x=314 y=62 w=12 h=12 | x=314 y=62 w=12 h=12 | ink RGB (27, 29, 36) on background RGB (29, 31, 38) → contrast 1.0:1; role class Body; scrim-recovered pair |

### `notification-3.0-1000`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| C1 | accept-as-legacy | real-clip | x=999 y=209 w=1 h=258 | x=333 y=70 w=0 h=86 | content run touches the right edge (extent 258 px along the edge) — extent 258 px at/above the 12 px severing floor |
| C1 | accept-as-legacy | real-clip | x=0 y=209 w=1 h=258 | x=0 y=70 w=0 h=86 | content run touches the left edge (extent 258 px along the edge) — extent 258 px at/above the 12 px severing floor |
| A1 | accept-as-legacy | - | x=36 y=192 w=90 h=292 | x=12 y=64 w=30 h=97 | left edge at 36 px; no other left edge shares this column |
| A1 | accept-as-legacy | - | x=210 y=24 w=111 h=144 | x=70 y=8 w=37 h=48 | left edge at 210 px; no other left edge shares this column |
| A1 | accept-as-legacy | - | x=285 y=192 w=182 h=292 | x=95 y=64 w=61 h=97 | left edge at 285 px; no other left edge shares this column |
| A1 | accept-as-legacy | - | x=349 y=24 w=170 h=144 | x=116 y=8 w=57 h=48 | left edge at 349 px; no other left edge shares this column |
| A2 | accept-as-legacy | - | x=0 y=168 w=1000 h=24 | x=0 y=56 w=333 h=8 | gap 24 px vs section median 56 px (delta 32 px) |
| A2 | accept-as-legacy | - | x=0 y=484 w=1000 h=37 | x=0 y=161 w=333 h=12 | gap 37 px vs section median 56 px (delta 19 px) |
| A2 | fix-later | - | x=0 y=565 w=1000 h=64 | x=0 y=188 w=333 h=21 | gap 64 px vs section median 56 px (delta 8 px) |
| A2 | accept-as-legacy | - | x=0 y=673 w=1000 h=76 | x=0 y=224 w=333 h=25 | gap 76 px vs section median 56 px (delta 20 px) |
| T1 | accept-as-legacy | - | x=884 y=54 w=28 h=3 | x=295 y=18 w=9 h=1 | text line height 3 px (1 component) → em ≈ 1.4 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=884 y=64 w=28 h=4 | x=295 y=21 w=9 h=1 | text line height 4 px (1 component) → em ≈ 1.9 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=884 y=75 w=28 h=3 | x=295 y=25 w=9 h=1 | text line height 3 px (1 component) → em ≈ 1.4 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=88 y=108 w=51 h=11 | x=29 y=36 w=17 h=4 | text line height 11 px (3 components) → em ≈ 5.2 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=785 y=253 w=10 h=4 | x=262 y=84 w=3 h=1 | text line height 4 px (1 component) → em ≈ 1.9 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=121 y=262 w=5 h=4 | x=40 y=87 w=2 h=1 | text line height 4 px (1 component) → em ≈ 1.9 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=43 y=270 w=22 h=12 | x=14 y=90 w=7 h=4 | text line height 12 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=164 y=529 w=6 h=5 | x=55 y=176 w=2 h=2 | text line height 5 px (1 component) → em ≈ 2.4 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=969 y=550 w=8 h=5 | x=323 y=183 w=3 h=2 | text line height 5 px (1 component) → em ≈ 2.4 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=75 y=553 w=30 h=7 | x=25 y=184 w=10 h=2 | text line height 7 px (3 components) → em ≈ 3.3 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=299 y=637 w=6 h=5 | x=100 y=212 w=2 h=2 | text line height 5 px (1 component) → em ≈ 2.4 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=894 y=778 w=8 h=5 | x=298 y=259 w=3 h=2 | text line height 5 px (1 component) → em ≈ 2.4 logical px; nearest ladder rung 11 px |
| Q1 | fix-now | - | x=553 y=23 w=16 h=42 | x=184 y=8 w=5 h=14 | ink RGB (65, 71, 88) on background RGB (47, 51, 62) → contrast 1.4:1; role class Body; scrim-recovered pair |

### `plan-next-day-1.0-1000`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| A1 | accept-as-legacy | - | x=16 y=881 w=15 h=15 | x=16 y=881 w=15 h=15 | left edge at 16 px; nearest shared grid column 24 px (delta 8 px) |
| A1 | accept-as-legacy | - | x=219 y=8 w=38 h=48 | x=219 y=8 w=38 h=48 | left edge at 219 px; nearest shared grid column 24 px (delta 195 px) |
| A1 | accept-as-legacy | - | x=244 y=8 w=13 h=48 | x=244 y=8 w=13 h=48 | left edge at 244 px; nearest shared grid column 24 px (delta 220 px) |
| A1 | accept-as-legacy | - | x=266 y=8 w=57 h=48 | x=266 y=8 w=57 h=48 | left edge at 266 px; nearest shared grid column 24 px (delta 242 px) |

### `plan-next-day-1.0-1500`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| A1 | accept-as-legacy | - | x=16 y=881 w=15 h=15 | x=16 y=881 w=15 h=15 | left edge at 16 px; nearest shared grid column 24 px (delta 8 px) |
| A1 | accept-as-legacy | - | x=344 y=8 w=38 h=48 | x=344 y=8 w=38 h=48 | left edge at 344 px; nearest shared grid column 24 px (delta 320 px) |
| A1 | accept-as-legacy | - | x=369 y=8 w=13 h=48 | x=369 y=8 w=13 h=48 | left edge at 369 px; nearest shared grid column 24 px (delta 345 px) |
| A1 | accept-as-legacy | - | x=391 y=8 w=57 h=48 | x=391 y=8 w=57 h=48 | left edge at 391 px; nearest shared grid column 24 px (delta 367 px) |
| A2 | fix-later | - | x=0 y=865 w=1500 h=7 | x=0 y=865 w=1500 h=7 | gap 7 px vs section median 4 px (delta 3 px) |

### `plan-next-day-1.0-600`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| A1 | accept-as-legacy | - | x=16 y=864 w=32 h=32 | x=16 y=864 w=32 h=32 | left edge at 16 px; nearest shared grid column 24 px (delta 8 px) |
| A1 | fix-later | - | x=29 y=64 w=12 h=796 | x=29 y=64 w=12 h=796 | left edge at 29 px; nearest shared grid column 26 px (delta 3 px) |
| A1 | accept-as-legacy | - | x=212 y=864 w=71 h=32 | x=212 y=864 w=71 h=32 | left edge at 212 px; nearest shared grid column 26 px (delta 186 px) |
| A1 | accept-as-legacy | - | x=436 y=8 w=38 h=48 | x=436 y=8 w=38 h=48 | left edge at 436 px; nearest shared grid column 26 px (delta 410 px) |
| A1 | accept-as-legacy | - | x=462 y=8 w=12 h=48 | x=462 y=8 w=12 h=48 | left edge at 462 px; nearest shared grid column 26 px (delta 436 px) |
| A1 | accept-as-legacy | - | x=483 y=8 w=57 h=48 | x=483 y=8 w=57 h=48 | left edge at 483 px; nearest shared grid column 26 px (delta 457 px) |
| T1 | fix-later | - | x=16 y=864 w=32 h=32 | x=16 y=864 w=32 h=32 | text line height 32 px (1 component) → em ≈ 45.7 logical px; nearest ladder rung 30 px |

### `recur-editor-detach-armed-1.0-1000`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| A1 | fix-later | - | x=57 y=21 w=29 h=23 | x=57 y=21 w=29 h=23 | left edge at 57 px; nearest shared grid column 60 px (delta 3 px) |
| A1 | accept-as-legacy | - | x=135 y=294 w=20 h=289 | x=135 y=294 w=20 h=289 | left edge at 135 px; nearest shared grid column 116 px (delta 19 px) |
| A1 | accept-as-legacy | - | x=145 y=79 w=29 h=20 | x=145 y=79 w=29 h=20 | left edge at 145 px; nearest shared grid column 170 px (delta 25 px) |
| A1 | accept-as-legacy | - | x=158 y=294 w=15 h=289 | x=158 y=294 w=15 h=289 | left edge at 158 px; nearest shared grid column 170 px (delta 12 px) |
| A1 | accept-as-legacy | - | x=220 y=294 w=181 h=289 | x=220 y=294 w=181 h=289 | left edge at 220 px; nearest shared grid column 246 px (delta 26 px) |
| A1 | accept-as-legacy | - | x=347 y=21 w=13 h=23 | x=347 y=21 w=13 h=23 | left edge at 347 px; nearest shared grid column 357 px (delta 10 px) |
| A1 | accept-as-legacy | - | x=474 y=21 w=19 h=23 | x=474 y=21 w=19 h=23 | left edge at 474 px; nearest shared grid column 509 px (delta 35 px) |
| A1 | accept-as-legacy | - | x=664 y=294 w=14 h=289 | x=664 y=294 w=14 h=289 | left edge at 664 px; nearest shared grid column 654 px (delta 10 px) |
| A1 | accept-as-legacy | - | x=688 y=294 w=92 h=289 | x=688 y=294 w=92 h=289 | left edge at 688 px; nearest shared grid column 678 px (delta 10 px) |
| A1 | accept-as-legacy | - | x=758 y=294 w=22 h=289 | x=758 y=294 w=22 h=289 | left edge at 758 px; nearest shared grid column 678 px (delta 80 px) |
| A1 | accept-as-legacy | - | x=854 y=8 w=15 h=12 | x=854 y=8 w=15 h=12 | left edge at 854 px; nearest shared grid column 969 px (delta 115 px) |
| A2 | accept-as-legacy | - | x=0 y=20 w=1000 h=1 | x=0 y=20 w=1000 h=1 | gap 1 px vs section median 17 px (delta 16 px) |
| A2 | fix-later | - | x=0 y=44 w=1000 h=9 | x=0 y=44 w=1000 h=9 | gap 9 px vs section median 17 px (delta 8 px) |
| A2 | fix-later | - | x=0 y=56 w=1000 h=23 | x=0 y=56 w=1000 h=23 | gap 23 px vs section median 17 px (delta 6 px) |
| A2 | fix-later | - | x=0 y=99 w=1000 h=20 | x=0 y=99 w=1000 h=20 | gap 20 px vs section median 17 px (delta 3 px) |
| A2 | accept-as-legacy | - | x=0 y=128 w=1000 h=7 | x=0 y=128 w=1000 h=7 | gap 7 px vs section median 17 px (delta 10 px) |
| A2 | accept-as-legacy | - | x=0 y=175 w=1000 h=4 | x=0 y=175 w=1000 h=4 | gap 4 px vs section median 17 px (delta 13 px) |
| A2 | accept-as-legacy | - | x=0 y=182 w=1000 h=6 | x=0 y=182 w=1000 h=6 | gap 6 px vs section median 17 px (delta 11 px) |
| A2 | accept-as-legacy | - | x=0 y=190 w=1000 h=33 | x=0 y=190 w=1000 h=33 | gap 33 px vs section median 17 px (delta 16 px) |
| A2 | accept-as-legacy | - | x=0 y=235 w=1000 h=33 | x=0 y=235 w=1000 h=33 | gap 33 px vs section median 17 px (delta 16 px) |
| T1 | accept-as-legacy | - | x=643 y=8 w=4 h=3 | x=643 y=8 w=4 h=3 | text line height 3 px (1 component) → em ≈ 4.3 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=164 y=23 w=9 h=4 | x=164 y=23 w=9 h=4 | text line height 4 px (2 components) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=234 y=23 w=3 h=4 | x=234 y=23 w=3 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | fix-later | - | x=335 y=23 w=73 h=17 | x=335 y=23 w=73 h=17 | text line height 17 px (6 components) → em ≈ 24.3 logical px; nearest ladder rung 20 px |
| T1 | accept-as-legacy | - | x=594 y=23 w=3 h=4 | x=594 y=23 w=3 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=643 y=53 w=4 h=3 | x=643 y=53 w=4 h=3 | text line height 3 px (1 component) → em ≈ 4.3 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=252 y=79 w=9 h=4 | x=252 y=79 w=9 h=4 | text line height 4 px (2 components) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=322 y=79 w=3 h=4 | x=322 y=79 w=3 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | fix-later | - | x=423 y=79 w=73 h=17 | x=423 y=79 w=73 h=17 | text line height 17 px (6 components) → em ≈ 24.3 logical px; nearest ladder rung 20 px |
| T1 | accept-as-legacy | - | x=682 y=79 w=3 h=4 | x=682 y=79 w=3 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=20 y=83 w=4 h=6 | x=20 y=83 w=4 h=6 | text line height 6 px (1 component) → em ≈ 8.6 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=488 y=179 w=8 h=4 | x=488 y=179 w=8 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=978 y=179 w=8 h=4 | x=978 y=179 w=8 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |

### `recur-editor-modal-1.0-1000`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| A1 | fix-later | - | x=57 y=21 w=29 h=23 | x=57 y=21 w=29 h=23 | left edge at 57 px; nearest shared grid column 60 px (delta 3 px) |
| A1 | accept-as-legacy | - | x=135 y=294 w=20 h=289 | x=135 y=294 w=20 h=289 | left edge at 135 px; nearest shared grid column 116 px (delta 19 px) |
| A1 | accept-as-legacy | - | x=145 y=79 w=29 h=20 | x=145 y=79 w=29 h=20 | left edge at 145 px; nearest shared grid column 170 px (delta 25 px) |
| A1 | accept-as-legacy | - | x=158 y=294 w=15 h=289 | x=158 y=294 w=15 h=289 | left edge at 158 px; nearest shared grid column 170 px (delta 12 px) |
| A1 | accept-as-legacy | - | x=220 y=294 w=181 h=289 | x=220 y=294 w=181 h=289 | left edge at 220 px; nearest shared grid column 246 px (delta 26 px) |
| A1 | accept-as-legacy | - | x=347 y=21 w=13 h=23 | x=347 y=21 w=13 h=23 | left edge at 347 px; nearest shared grid column 357 px (delta 10 px) |
| A1 | accept-as-legacy | - | x=474 y=21 w=19 h=23 | x=474 y=21 w=19 h=23 | left edge at 474 px; nearest shared grid column 509 px (delta 35 px) |
| A1 | accept-as-legacy | - | x=664 y=294 w=14 h=289 | x=664 y=294 w=14 h=289 | left edge at 664 px; nearest shared grid column 654 px (delta 10 px) |
| A1 | accept-as-legacy | - | x=688 y=294 w=92 h=289 | x=688 y=294 w=92 h=289 | left edge at 688 px; nearest shared grid column 678 px (delta 10 px) |
| A1 | accept-as-legacy | - | x=758 y=294 w=22 h=289 | x=758 y=294 w=22 h=289 | left edge at 758 px; nearest shared grid column 678 px (delta 80 px) |
| A1 | accept-as-legacy | - | x=854 y=8 w=15 h=12 | x=854 y=8 w=15 h=12 | left edge at 854 px; nearest shared grid column 969 px (delta 115 px) |
| A2 | accept-as-legacy | - | x=0 y=20 w=1000 h=1 | x=0 y=20 w=1000 h=1 | gap 1 px vs section median 17 px (delta 16 px) |
| A2 | fix-later | - | x=0 y=44 w=1000 h=9 | x=0 y=44 w=1000 h=9 | gap 9 px vs section median 17 px (delta 8 px) |
| A2 | fix-later | - | x=0 y=56 w=1000 h=23 | x=0 y=56 w=1000 h=23 | gap 23 px vs section median 17 px (delta 6 px) |
| A2 | fix-later | - | x=0 y=99 w=1000 h=20 | x=0 y=99 w=1000 h=20 | gap 20 px vs section median 17 px (delta 3 px) |
| A2 | accept-as-legacy | - | x=0 y=128 w=1000 h=7 | x=0 y=128 w=1000 h=7 | gap 7 px vs section median 17 px (delta 10 px) |
| A2 | accept-as-legacy | - | x=0 y=175 w=1000 h=4 | x=0 y=175 w=1000 h=4 | gap 4 px vs section median 17 px (delta 13 px) |
| A2 | accept-as-legacy | - | x=0 y=182 w=1000 h=6 | x=0 y=182 w=1000 h=6 | gap 6 px vs section median 17 px (delta 11 px) |
| A2 | accept-as-legacy | - | x=0 y=190 w=1000 h=33 | x=0 y=190 w=1000 h=33 | gap 33 px vs section median 17 px (delta 16 px) |
| A2 | accept-as-legacy | - | x=0 y=235 w=1000 h=33 | x=0 y=235 w=1000 h=33 | gap 33 px vs section median 17 px (delta 16 px) |
| T1 | accept-as-legacy | - | x=643 y=8 w=4 h=3 | x=643 y=8 w=4 h=3 | text line height 3 px (1 component) → em ≈ 4.3 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=164 y=23 w=9 h=4 | x=164 y=23 w=9 h=4 | text line height 4 px (2 components) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=234 y=23 w=3 h=4 | x=234 y=23 w=3 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | fix-later | - | x=335 y=23 w=73 h=17 | x=335 y=23 w=73 h=17 | text line height 17 px (6 components) → em ≈ 24.3 logical px; nearest ladder rung 20 px |
| T1 | accept-as-legacy | - | x=594 y=23 w=3 h=4 | x=594 y=23 w=3 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=643 y=53 w=4 h=3 | x=643 y=53 w=4 h=3 | text line height 3 px (1 component) → em ≈ 4.3 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=252 y=79 w=9 h=4 | x=252 y=79 w=9 h=4 | text line height 4 px (2 components) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=322 y=79 w=3 h=4 | x=322 y=79 w=3 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | fix-later | - | x=423 y=79 w=73 h=17 | x=423 y=79 w=73 h=17 | text line height 17 px (6 components) → em ≈ 24.3 logical px; nearest ladder rung 20 px |
| T1 | accept-as-legacy | - | x=682 y=79 w=3 h=4 | x=682 y=79 w=3 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=20 y=83 w=4 h=6 | x=20 y=83 w=4 h=6 | text line height 6 px (1 component) → em ≈ 8.6 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=488 y=179 w=8 h=4 | x=488 y=179 w=8 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=978 y=179 w=8 h=4 | x=978 y=179 w=8 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |

### `review-empty-1.0-1000`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| A1 | accept-as-legacy | - | x=54 y=8 w=18 h=48 | x=54 y=8 w=18 h=48 | left edge at 54 px; nearest shared grid column 17 px (delta 37 px) |
| A1 | accept-as-legacy | - | x=413 y=480 w=169 h=12 | x=413 y=480 w=169 h=12 | left edge at 413 px; nearest shared grid column 446 px (delta 33 px) |
| A1 | accept-as-legacy | - | x=434 y=8 w=56 h=48 | x=434 y=8 w=56 h=48 | left edge at 434 px; nearest shared grid column 446 px (delta 12 px) |
| A1 | accept-as-legacy | - | x=439 y=480 w=143 h=12 | x=439 y=480 w=143 h=12 | left edge at 439 px; nearest shared grid column 446 px (delta 7 px) |
| A1 | accept-as-legacy | - | x=466 y=453 w=19 h=16 | x=466 y=453 w=19 h=16 | left edge at 466 px; nearest shared grid column 447 px (delta 19 px) |
| A1 | accept-as-legacy | - | x=536 y=453 w=24 h=16 | x=536 y=453 w=24 h=16 | left edge at 536 px; nearest shared grid column 545 px (delta 9 px) |

### `review-empty-light-1.0-1000`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| A1 | accept-as-legacy | - | x=54 y=24 w=18 h=16 | x=54 y=24 w=18 h=16 | left edge at 54 px; nearest shared grid column 17 px (delta 37 px) |
| A1 | accept-as-legacy | - | x=413 y=480 w=80 h=12 | x=413 y=480 w=80 h=12 | left edge at 413 px; nearest shared grid column 446 px (delta 33 px) |
| A1 | accept-as-legacy | - | x=439 y=480 w=54 h=12 | x=439 y=480 w=54 h=12 | left edge at 439 px; nearest shared grid column 446 px (delta 7 px) |
| A1 | accept-as-legacy | - | x=466 y=452 w=19 h=17 | x=466 y=452 w=19 h=17 | left edge at 466 px; nearest shared grid column 447 px (delta 19 px) |
| A1 | accept-as-legacy | - | x=469 y=24 w=12 h=16 | x=469 y=24 w=12 h=16 | left edge at 469 px; nearest shared grid column 447 px (delta 22 px) |
| A1 | accept-as-legacy | - | x=536 y=452 w=24 h=17 | x=536 y=452 w=24 h=17 | left edge at 536 px; nearest shared grid column 545 px (delta 9 px) |
| A2 | fix-later | - | x=0 y=19 w=1000 h=2 | x=0 y=19 w=1000 h=2 | gap 2 px vs section median 8 px (delta 6 px) |
| A2 | fix-later | - | x=0 y=23 w=1000 h=1 | x=0 y=23 w=1000 h=1 | gap 1 px vs section median 8 px (delta 7 px) |
| A2 | fix-later | - | x=0 y=40 w=1000 h=13 | x=0 y=40 w=1000 h=13 | gap 13 px vs section median 8 px (delta 5 px) |
| T1 | accept-as-legacy | - | x=434 y=8 w=4 h=4 | x=434 y=8 w=4 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=434 y=52 w=4 h=4 | x=434 y=52 w=4 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=462 y=452 w=3 h=3 | x=462 y=452 w=3 h=3 | text line height 3 px (1 component) → em ≈ 4.3 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=532 y=452 w=3 h=3 | x=532 y=452 w=3 h=3 | text line height 3 px (1 component) → em ≈ 4.3 logical px; nearest ladder rung 11 px |

### `review-ledger-1.0-1000`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| A1 | fix-later | - | x=207 y=821 w=24 h=17 | x=207 y=821 w=24 h=17 | left edge at 207 px; nearest shared grid column 202 px (delta 5 px) |
| A1 | accept-as-legacy | - | x=261 y=821 w=14 h=17 | x=261 y=821 w=14 h=17 | left edge at 261 px; nearest shared grid column 241 px (delta 20 px) |
| A1 | fix-later | - | x=457 y=821 w=121 h=17 | x=457 y=821 w=121 h=17 | left edge at 457 px; nearest shared grid column 451 px (delta 6 px) |
| A1 | accept-as-legacy | - | x=741 y=821 w=39 h=17 | x=741 y=821 w=39 h=17 | left edge at 741 px; nearest shared grid column 732 px (delta 9 px) |
| A1 | accept-as-legacy | - | x=923 y=420 w=29 h=48 | x=923 y=420 w=29 h=48 | left edge at 923 px; nearest shared grid column 956 px (delta 33 px) |
| A2 | fix-later | - | x=0 y=136 w=1000 h=16 | x=0 y=136 w=1000 h=16 | gap 16 px vs section median 8 px (delta 8 px) |
| A2 | fix-later | - | x=0 y=208 w=1000 h=15 | x=0 y=208 w=1000 h=15 | gap 15 px vs section median 8 px (delta 7 px) |
| A2 | accept-as-legacy | - | x=0 y=336 w=1000 h=19 | x=0 y=336 w=1000 h=19 | gap 19 px vs section median 8 px (delta 11 px) |
| A2 | accept-as-legacy | - | x=0 y=468 w=1000 h=19 | x=0 y=468 w=1000 h=19 | gap 19 px vs section median 8 px (delta 11 px) |
| A2 | accept-as-legacy | - | x=0 y=563 w=1000 h=27 | x=0 y=563 w=1000 h=27 | gap 27 px vs section median 8 px (delta 19 px) |
| A2 | accept-as-legacy | - | x=0 y=619 w=1000 h=19 | x=0 y=619 w=1000 h=19 | gap 19 px vs section median 8 px (delta 11 px) |
| A2 | accept-as-legacy | - | x=0 y=714 w=1000 h=27 | x=0 y=714 w=1000 h=27 | gap 27 px vs section median 8 px (delta 19 px) |
| A2 | accept-as-legacy | - | x=0 y=770 w=1000 h=19 | x=0 y=770 w=1000 h=19 | gap 19 px vs section median 8 px (delta 11 px) |
| A2 | accept-as-legacy | - | x=0 y=803 w=1000 h=18 | x=0 y=803 w=1000 h=18 | gap 18 px vs section median 8 px (delta 10 px) |
| A2 | fix-later | - | x=0 y=838 w=1000 h=1 | x=0 y=838 w=1000 h=1 | gap 1 px vs section median 8 px (delta 7 px) |
| A2 | fix-later | - | x=0 y=852 w=1000 h=16 | x=0 y=852 w=1000 h=16 | gap 16 px vs section median 8 px (delta 8 px) |
| A2 | fix-later | - | x=0 y=877 w=1000 h=4 | x=0 y=877 w=1000 h=4 | gap 4 px vs section median 8 px (delta 4 px) |
| T1 | accept-as-legacy | - | x=706 y=131 w=3 h=5 | x=706 y=131 w=3 h=5 | text line height 5 px (1 component) → em ≈ 7.1 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=805 y=131 w=3 h=5 | x=805 y=131 w=3 h=5 | text line height 5 px (1 component) → em ≈ 7.1 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=706 y=203 w=3 h=5 | x=706 y=203 w=3 h=5 | text line height 5 px (1 component) → em ≈ 7.1 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=805 y=203 w=3 h=5 | x=805 y=203 w=3 h=5 | text line height 5 px (1 component) → em ≈ 7.1 logical px; nearest ladder rung 11 px |
| T1 | fix-later | - | x=37 y=223 w=51 h=17 | x=37 y=223 w=51 h=17 | text line height 17 px (6 components) → em ≈ 24.3 logical px; nearest ladder rung 20 px |
| T1 | fix-later | - | x=37 y=355 w=51 h=17 | x=37 y=355 w=51 h=17 | text line height 17 px (6 components) → em ≈ 24.3 logical px; nearest ladder rung 20 px |
| T1 | fix-later | - | x=923 y=440 w=29 h=28 | x=923 y=440 w=29 h=28 | text line height 28 px (1 component) → em ≈ 40.0 logical px; nearest ladder rung 30 px |
| T1 | fix-later | - | x=956 y=741 w=28 h=29 | x=956 y=741 w=28 h=29 | text line height 29 px (1 component) → em ≈ 41.4 logical px; nearest ladder rung 30 px |
| T1 | accept-as-legacy | - | x=301 y=830 w=3 h=5 | x=301 y=830 w=3 h=5 | text line height 5 px (1 component) → em ≈ 7.1 logical px; nearest ladder rung 11 px |

### `review-walk-1.0-1000`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| A1 | fix-later | - | x=16 y=881 w=15 h=15 | x=16 y=881 w=15 h=15 | left edge at 16 px; nearest shared grid column 12 px (delta 4 px) |
| A1 | accept-as-legacy | - | x=74 y=123 w=19 h=12 | x=74 y=123 w=19 h=12 | left edge at 74 px; nearest shared grid column 64 px (delta 10 px) |
| A1 | accept-as-legacy | - | x=220 y=350 w=560 h=170 | x=220 y=350 w=560 h=170 | left edge at 220 px; nearest shared grid column 227 px (delta 7 px) |
| A1 | accept-as-legacy | - | x=237 y=24 w=37 h=19 | x=237 y=24 w=37 h=19 | left edge at 237 px; nearest shared grid column 227 px (delta 10 px) |
| A1 | accept-as-legacy | - | x=262 y=24 w=12 h=19 | x=262 y=24 w=12 h=19 | left edge at 262 px; nearest shared grid column 227 px (delta 35 px) |
| A1 | accept-as-legacy | - | x=344 y=123 w=17 h=12 | x=344 y=123 w=17 h=12 | left edge at 344 px; nearest shared grid column 358 px (delta 14 px) |
| A1 | fix-later | - | x=352 y=8 w=171 h=15 | x=352 y=8 w=171 h=15 | left edge at 352 px; nearest shared grid column 358 px (delta 6 px) |
| A1 | accept-as-legacy | - | x=371 y=123 w=48 h=12 | x=371 y=123 w=48 h=12 | left edge at 371 px; nearest shared grid column 359 px (delta 12 px) |
| A1 | accept-as-legacy | - | x=388 y=231 w=600 h=12 | x=388 y=231 w=600 h=12 | left edge at 388 px; nearest shared grid column 359 px (delta 29 px) |
| A1 | accept-as-legacy | - | x=442 y=123 w=282 h=12 | x=442 y=123 w=282 h=12 | left edge at 442 px; nearest shared grid column 430 px (delta 12 px) |
| A1 | accept-as-legacy | - | x=529 y=267 w=23 h=16 | x=529 y=267 w=23 h=16 | left edge at 529 px; nearest shared grid column 505 px (delta 24 px) |
| A1 | accept-as-legacy | - | x=576 y=8 w=15 h=15 | x=576 y=8 w=15 h=15 | left edge at 576 px; nearest shared grid column 505 px (delta 71 px) |
| A1 | accept-as-legacy | - | x=734 y=123 w=28 h=12 | x=734 y=123 w=28 h=12 | left edge at 734 px; nearest shared grid column 505 px (delta 229 px) |
| A1 | accept-as-legacy | - | x=740 y=123 w=22 h=12 | x=740 y=123 w=22 h=12 | left edge at 740 px; nearest shared grid column 505 px (delta 235 px) |
| A1 | accept-as-legacy | - | x=909 y=123 w=79 h=12 | x=909 y=123 w=79 h=12 | left edge at 909 px; nearest shared grid column 986 px (delta 77 px) |
| A1 | accept-as-legacy | - | x=914 y=123 w=74 h=12 | x=914 y=123 w=74 h=12 | left edge at 914 px; nearest shared grid column 986 px (delta 72 px) |
| A2 | accept-as-legacy | - | x=0 y=23 w=1000 h=1 | x=0 y=23 w=1000 h=1 | gap 1 px vs section median 11 px (delta 10 px) |
| A2 | accept-as-legacy | - | x=0 y=56 w=1000 h=30 | x=0 y=56 w=1000 h=30 | gap 30 px vs section median 11 px (delta 19 px) |
| A2 | fix-later | - | x=0 y=96 w=1000 h=16 | x=0 y=96 w=1000 h=16 | gap 16 px vs section median 11 px (delta 5 px) |
| A2 | fix-later | - | x=0 y=115 w=1000 h=8 | x=0 y=115 w=1000 h=8 | gap 8 px vs section median 11 px (delta 3 px) |
| A2 | fix-later | - | x=0 y=135 w=1000 h=7 | x=0 y=135 w=1000 h=7 | gap 7 px vs section median 11 px (delta 4 px) |
| A2 | accept-as-legacy | - | x=0 y=145 w=1000 h=23 | x=0 y=145 w=1000 h=23 | gap 23 px vs section median 11 px (delta 12 px) |
| A2 | accept-as-legacy | - | x=0 y=177 w=1000 h=24 | x=0 y=177 w=1000 h=24 | gap 24 px vs section median 11 px (delta 13 px) |
| A2 | fix-later | - | x=0 y=208 w=1000 h=4 | x=0 y=208 w=1000 h=4 | gap 4 px vs section median 11 px (delta 7 px) |
| A2 | fix-later | - | x=0 y=224 w=1000 h=7 | x=0 y=224 w=1000 h=7 | gap 7 px vs section median 11 px (delta 4 px) |
| A2 | accept-as-legacy | - | x=0 y=243 w=1000 h=1 | x=0 y=243 w=1000 h=1 | gap 1 px vs section median 11 px (delta 10 px) |
| A2 | fix-later | - | x=0 y=251 w=1000 h=16 | x=0 y=251 w=1000 h=16 | gap 16 px vs section median 11 px (delta 5 px) |
| A2 | accept-as-legacy | - | x=0 y=303 w=1000 h=1 | x=0 y=303 w=1000 h=1 | gap 1 px vs section median 11 px (delta 10 px) |
| A2 | fix-later | - | x=0 y=306 w=1000 h=16 | x=0 y=306 w=1000 h=16 | gap 16 px vs section median 11 px (delta 5 px) |
| A2 | fix-later | - | x=0 y=331 w=1000 h=19 | x=0 y=331 w=1000 h=19 | gap 19 px vs section median 11 px (delta 8 px) |
| T1 | accept-as-legacy | - | x=336 y=8 w=4 h=3 | x=336 y=8 w=4 h=3 | text line height 3 px (1 component) → em ≈ 4.3 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=336 y=53 w=4 h=3 | x=336 y=53 w=4 h=3 | text line height 3 px (1 component) → em ≈ 4.3 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=14 y=90 w=8 h=4 | x=14 y=90 w=8 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=653 y=112 w=4 h=3 | x=653 y=112 w=4 h=3 | text line height 3 px (1 component) → em ≈ 4.3 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=653 y=142 w=4 h=3 | x=653 y=142 w=4 h=3 | text line height 3 px (1 component) → em ≈ 4.3 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=14 y=171 w=8 h=4 | x=14 y=171 w=8 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| Q1 | fix-now | - | x=339 y=124 w=6 h=12 | x=339 y=124 w=6 h=12 | ink RGB (121, 125, 142) on background RGB (35, 39, 52) → contrast 3.6:1; role class Body; scrim-recovered pair |

### `review-walk-1.0-1500`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| A1 | fix-later | - | x=16 y=881 w=15 h=15 | x=16 y=881 w=15 h=15 | left edge at 16 px; nearest shared grid column 21 px (delta 5 px) |
| A1 | fix-later | - | x=33 y=123 w=32 h=12 | x=33 y=123 w=32 h=12 | left edge at 33 px; nearest shared grid column 38 px (delta 5 px) |
| A1 | accept-as-legacy | - | x=74 y=123 w=19 h=12 | x=74 y=123 w=19 h=12 | left edge at 74 px; nearest shared grid column 50 px (delta 24 px) |
| A1 | accept-as-legacy | - | x=362 y=24 w=37 h=19 | x=362 y=24 w=37 h=19 | left edge at 362 px; nearest shared grid column 352 px (delta 10 px) |
| A1 | fix-later | - | x=387 y=24 w=12 h=19 | x=387 y=24 w=12 h=19 | left edge at 387 px; nearest shared grid column 383 px (delta 4 px) |
| A1 | accept-as-legacy | - | x=407 y=226 w=23 h=16 | x=407 y=226 w=23 h=16 | left edge at 407 px; nearest shared grid column 383 px (delta 24 px) |
| A1 | fix-later | - | x=477 y=8 w=296 h=15 | x=477 y=8 w=296 h=15 | left edge at 477 px; nearest shared grid column 471 px (delta 6 px) |
| A1 | fix-later | - | x=511 y=123 w=16 h=12 | x=511 y=123 w=16 h=12 | left edge at 511 px; nearest shared grid column 508 px (delta 3 px) |
| A1 | accept-as-legacy | - | x=529 y=123 w=570 h=12 | x=529 y=123 w=570 h=12 | left edge at 529 px; nearest shared grid column 508 px (delta 21 px) |
| A1 | accept-as-legacy | - | x=538 y=123 w=561 h=12 | x=538 y=123 w=561 h=12 | left edge at 538 px; nearest shared grid column 508 px (delta 30 px) |
| A1 | accept-as-legacy | - | x=826 y=8 w=15 h=15 | x=826 y=8 w=15 h=15 | left edge at 826 px; nearest shared grid column 794 px (delta 32 px) |
| A1 | accept-as-legacy | - | x=971 y=296 w=66 h=12 | x=971 y=296 w=66 h=12 | left edge at 971 px; nearest shared grid column 794 px (delta 177 px) |
| A1 | accept-as-legacy | - | x=1102 y=296 w=386 h=12 | x=1102 y=296 w=386 h=12 | left edge at 1102 px; nearest shared grid column 794 px (delta 308 px) |
| A1 | accept-as-legacy | - | x=1109 y=123 w=28 h=12 | x=1109 y=123 w=28 h=12 | left edge at 1109 px; nearest shared grid column 794 px (delta 315 px) |
| A1 | accept-as-legacy | - | x=1115 y=123 w=22 h=12 | x=1115 y=123 w=22 h=12 | left edge at 1115 px; nearest shared grid column 794 px (delta 321 px) |
| A1 | accept-as-legacy | - | x=1132 y=296 w=356 h=12 | x=1132 y=296 w=356 h=12 | left edge at 1132 px; nearest shared grid column 794 px (delta 338 px) |
| A1 | accept-as-legacy | - | x=1367 y=123 w=121 h=12 | x=1367 y=123 w=121 h=12 | left edge at 1367 px; nearest shared grid column 1486 px (delta 119 px) |
| A2 | fix-later | - | x=0 y=23 w=1500 h=1 | x=0 y=23 w=1500 h=1 | gap 1 px vs section median 9 px (delta 8 px) |
| A2 | accept-as-legacy | - | x=0 y=56 w=1500 h=31 | x=0 y=56 w=1500 h=31 | gap 31 px vs section median 9 px (delta 22 px) |
| A2 | fix-later | - | x=0 y=96 w=1500 h=16 | x=0 y=96 w=1500 h=16 | gap 16 px vs section median 9 px (delta 7 px) |
| A2 | fix-later | - | x=0 y=145 w=1500 h=16 | x=0 y=145 w=1500 h=16 | gap 16 px vs section median 9 px (delta 7 px) |
| A2 | accept-as-legacy | - | x=0 y=170 w=1500 h=19 | x=0 y=170 w=1500 h=19 | gap 19 px vs section median 9 px (delta 10 px) |
| A2 | accept-as-legacy | - | x=0 y=199 w=1500 h=27 | x=0 y=199 w=1500 h=27 | gap 27 px vs section median 9 px (delta 18 px) |
| A2 | fix-later | - | x=0 y=262 w=1500 h=1 | x=0 y=262 w=1500 h=1 | gap 1 px vs section median 9 px (delta 8 px) |
| A2 | fix-later | - | x=0 y=264 w=1500 h=2 | x=0 y=264 w=1500 h=2 | gap 2 px vs section median 9 px (delta 7 px) |
| A2 | fix-later | - | x=0 y=271 w=1500 h=6 | x=0 y=271 w=1500 h=6 | gap 6 px vs section median 9 px (delta 3 px) |
| A2 | fix-later | - | x=0 y=286 w=1500 h=1 | x=0 y=286 w=1500 h=1 | gap 1 px vs section median 9 px (delta 8 px) |
| A2 | fix-later | - | x=0 y=308 w=1500 h=3 | x=0 y=308 w=1500 h=3 | gap 3 px vs section median 9 px (delta 6 px) |
| A2 | accept-as-legacy | - | x=0 y=316 w=1500 h=41 | x=0 y=316 w=1500 h=41 | gap 41 px vs section median 9 px (delta 32 px) |
| T1 | accept-as-legacy | - | x=461 y=8 w=4 h=3 | x=461 y=8 w=4 h=3 | text line height 3 px (1 component) → em ≈ 4.3 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=461 y=53 w=4 h=3 | x=461 y=53 w=4 h=3 | text line height 3 px (1 component) → em ≈ 4.3 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=14 y=90 w=8 h=4 | x=14 y=90 w=8 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=986 y=112 w=4 h=3 | x=986 y=112 w=4 h=3 | text line height 3 px (1 component) → em ≈ 4.3 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=986 y=142 w=4 h=3 | x=986 y=142 w=4 h=3 | text line height 3 px (1 component) → em ≈ 4.3 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=758 y=236 w=8 h=4 | x=758 y=236 w=8 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |

### `review-walk-1.0-600`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| A1 | fix-later | - | x=16 y=864 w=32 h=32 | x=16 y=864 w=32 h=32 | left edge at 16 px; nearest shared grid column 20 px (delta 4 px) |
| A1 | accept-as-legacy | - | x=74 y=123 w=19 h=12 | x=74 y=123 w=19 h=12 | left edge at 74 px; nearest shared grid column 64 px (delta 10 px) |
| A1 | accept-as-legacy | - | x=154 y=197 w=27 h=12 | x=154 y=197 w=27 h=12 | left edge at 154 px; nearest shared grid column 64 px (delta 90 px) |
| A1 | accept-as-legacy | - | x=227 y=275 w=66 h=50 | x=227 y=275 w=66 h=50 | left edge at 227 px; nearest shared grid column 64 px (delta 163 px) |
| A1 | accept-as-legacy | - | x=257 y=341 w=46 h=171 | x=257 y=341 w=46 h=171 | left edge at 257 px; nearest shared grid column 436 px (delta 179 px) |
| A1 | accept-as-legacy | - | x=358 y=275 w=230 h=50 | x=358 y=275 w=230 h=50 | left edge at 358 px; nearest shared grid column 436 px (delta 78 px) |
| A1 | accept-as-legacy | - | x=388 y=275 w=200 h=50 | x=388 y=275 w=200 h=50 | left edge at 388 px; nearest shared grid column 436 px (delta 48 px) |
| A1 | accept-as-legacy | - | x=454 y=197 w=134 h=12 | x=454 y=197 w=134 h=12 | left edge at 454 px; nearest shared grid column 437 px (delta 17 px) |
| A1 | accept-as-legacy | - | x=462 y=24 w=12 h=19 | x=462 y=24 w=12 h=19 | left edge at 462 px; nearest shared grid column 437 px (delta 25 px) |
| A2 | fix-later | - | x=0 y=12 w=600 h=6 | x=0 y=12 w=600 h=6 | gap 6 px vs section median 14 px (delta 8 px) |
| A2 | accept-as-legacy | - | x=0 y=19 w=600 h=2 | x=0 y=19 w=600 h=2 | gap 2 px vs section median 14 px (delta 12 px) |
| A2 | accept-as-legacy | - | x=0 y=23 w=600 h=1 | x=0 y=23 w=600 h=1 | gap 1 px vs section median 14 px (delta 13 px) |
| A2 | fix-later | - | x=0 y=43 w=600 h=9 | x=0 y=43 w=600 h=9 | gap 9 px vs section median 14 px (delta 5 px) |
| A2 | accept-as-legacy | - | x=0 y=56 w=600 h=28 | x=0 y=56 w=600 h=28 | gap 28 px vs section median 14 px (delta 14 px) |
| A2 | accept-as-legacy | - | x=0 y=96 w=600 h=27 | x=0 y=96 w=600 h=27 | gap 27 px vs section median 14 px (delta 13 px) |
| A2 | accept-as-legacy | - | x=0 y=135 w=600 h=25 | x=0 y=135 w=600 h=25 | gap 25 px vs section median 14 px (delta 11 px) |
| A2 | fix-later | - | x=0 y=190 w=600 h=7 | x=0 y=190 w=600 h=7 | gap 7 px vs section median 14 px (delta 7 px) |
| A2 | fix-later | - | x=0 y=209 w=600 h=6 | x=0 y=209 w=600 h=6 | gap 6 px vs section median 14 px (delta 8 px) |
| A2 | accept-as-legacy | - | x=0 y=219 w=600 h=23 | x=0 y=219 w=600 h=23 | gap 23 px vs section median 14 px (delta 9 px) |
| A2 | accept-as-legacy | - | x=0 y=251 w=600 h=24 | x=0 y=251 w=600 h=24 | gap 24 px vs section median 14 px (delta 10 px) |
| T1 | accept-as-legacy | - | x=536 y=8 w=4 h=3 | x=536 y=8 w=4 h=3 | text line height 3 px (1 component) → em ≈ 4.3 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=536 y=53 w=4 h=3 | x=536 y=53 w=4 h=3 | text line height 3 px (1 component) → em ≈ 4.3 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=14 y=90 w=8 h=4 | x=14 y=90 w=8 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=12 y=186 w=4 h=3 | x=12 y=186 w=4 h=3 | text line height 3 px (1 component) → em ≈ 4.3 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=12 y=216 w=4 h=3 | x=12 y=216 w=4 h=3 | text line height 3 px (1 component) → em ≈ 4.3 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=14 y=245 w=8 h=4 | x=14 y=245 w=8 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | fix-later | - | x=16 y=864 w=32 h=32 | x=16 y=864 w=32 h=32 | text line height 32 px (1 component) → em ≈ 45.7 logical px; nearest ladder rung 30 px |

### `search-palette-1.0-1000`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| A1 | fix-later | - | x=16 y=881 w=15 h=15 | x=16 y=881 w=15 h=15 | left edge at 16 px; nearest shared grid column 12 px (delta 4 px) |
| A1 | accept-as-legacy | - | x=74 y=123 w=19 h=12 | x=74 y=123 w=19 h=12 | left edge at 74 px; nearest shared grid column 64 px (delta 10 px) |
| A1 | accept-as-legacy | - | x=220 y=344 w=18 h=189 | x=220 y=344 w=18 h=189 | left edge at 220 px; nearest shared grid column 227 px (delta 7 px) |
| A1 | accept-as-legacy | - | x=236 y=24 w=38 h=19 | x=236 y=24 w=38 h=19 | left edge at 236 px; nearest shared grid column 227 px (delta 9 px) |
| A1 | accept-as-legacy | - | x=245 y=344 w=396 h=189 | x=245 y=344 w=396 h=189 | left edge at 245 px; nearest shared grid column 227 px (delta 18 px) |
| A1 | accept-as-legacy | - | x=262 y=24 w=12 h=19 | x=262 y=24 w=12 h=19 | left edge at 262 px; nearest shared grid column 227 px (delta 35 px) |
| A1 | accept-as-legacy | - | x=265 y=344 w=376 h=189 | x=265 y=344 w=376 h=189 | left edge at 265 px; nearest shared grid column 227 px (delta 38 px) |
| A1 | accept-as-legacy | - | x=278 y=344 w=363 h=189 | x=278 y=344 w=363 h=189 | left edge at 278 px; nearest shared grid column 227 px (delta 51 px) |
| A1 | accept-as-legacy | - | x=344 y=123 w=17 h=12 | x=344 y=123 w=17 h=12 | left edge at 344 px; nearest shared grid column 430 px (delta 86 px) |
| A1 | accept-as-legacy | - | x=371 y=123 w=48 h=12 | x=371 y=123 w=48 h=12 | left edge at 371 px; nearest shared grid column 430 px (delta 59 px) |
| A1 | accept-as-legacy | - | x=442 y=123 w=282 h=12 | x=442 y=123 w=282 h=12 | left edge at 442 px; nearest shared grid column 430 px (delta 12 px) |
| A1 | accept-as-legacy | - | x=529 y=267 w=23 h=16 | x=529 y=267 w=23 h=16 | left edge at 529 px; nearest shared grid column 505 px (delta 24 px) |
| A1 | accept-as-legacy | - | x=545 y=344 w=96 h=189 | x=545 y=344 w=96 h=189 | left edge at 545 px; nearest shared grid column 505 px (delta 40 px) |
| A1 | accept-as-legacy | - | x=605 y=344 w=36 h=189 | x=605 y=344 w=36 h=189 | left edge at 605 px; nearest shared grid column 505 px (delta 100 px) |
| A1 | accept-as-legacy | - | x=734 y=123 w=28 h=12 | x=734 y=123 w=28 h=12 | left edge at 734 px; nearest shared grid column 760 px (delta 26 px) |
| A1 | accept-as-legacy | - | x=740 y=123 w=22 h=12 | x=740 y=123 w=22 h=12 | left edge at 740 px; nearest shared grid column 760 px (delta 20 px) |
| A1 | accept-as-legacy | - | x=909 y=123 w=79 h=12 | x=909 y=123 w=79 h=12 | left edge at 909 px; nearest shared grid column 986 px (delta 77 px) |
| A1 | accept-as-legacy | - | x=914 y=123 w=74 h=12 | x=914 y=123 w=74 h=12 | left edge at 914 px; nearest shared grid column 986 px (delta 72 px) |
| A2 | fix-later | - | x=0 y=20 w=1000 h=1 | x=0 y=20 w=1000 h=1 | gap 1 px vs section median 8 px (delta 7 px) |
| A2 | fix-later | - | x=0 y=23 w=1000 h=1 | x=0 y=23 w=1000 h=1 | gap 1 px vs section median 8 px (delta 7 px) |
| A2 | accept-as-legacy | - | x=0 y=56 w=1000 h=30 | x=0 y=56 w=1000 h=30 | gap 30 px vs section median 8 px (delta 22 px) |
| A2 | fix-later | - | x=0 y=96 w=1000 h=16 | x=0 y=96 w=1000 h=16 | gap 16 px vs section median 8 px (delta 8 px) |
| A2 | accept-as-legacy | - | x=0 y=145 w=1000 h=23 | x=0 y=145 w=1000 h=23 | gap 23 px vs section median 8 px (delta 15 px) |
| A2 | accept-as-legacy | - | x=0 y=177 w=1000 h=24 | x=0 y=177 w=1000 h=24 | gap 24 px vs section median 8 px (delta 16 px) |
| A2 | fix-later | - | x=0 y=204 w=1000 h=1 | x=0 y=204 w=1000 h=1 | gap 1 px vs section median 8 px (delta 7 px) |
| A2 | fix-later | - | x=0 y=221 w=1000 h=1 | x=0 y=221 w=1000 h=1 | gap 1 px vs section median 8 px (delta 7 px) |
| A2 | fix-later | - | x=0 y=247 w=1000 h=1 | x=0 y=247 w=1000 h=1 | gap 1 px vs section median 8 px (delta 7 px) |
| A2 | fix-later | - | x=0 y=251 w=1000 h=16 | x=0 y=251 w=1000 h=16 | gap 16 px vs section median 8 px (delta 8 px) |
| A2 | fix-later | - | x=0 y=283 w=1000 h=11 | x=0 y=283 w=1000 h=11 | gap 11 px vs section median 8 px (delta 3 px) |
| A2 | fix-later | - | x=0 y=303 w=1000 h=1 | x=0 y=303 w=1000 h=1 | gap 1 px vs section median 8 px (delta 7 px) |
| A2 | fix-later | - | x=0 y=306 w=1000 h=16 | x=0 y=306 w=1000 h=16 | gap 16 px vs section median 8 px (delta 8 px) |
| A2 | fix-later | - | x=0 y=331 w=1000 h=13 | x=0 y=331 w=1000 h=13 | gap 13 px vs section median 8 px (delta 5 px) |
| T1 | accept-as-legacy | - | x=336 y=8 w=4 h=3 | x=336 y=8 w=4 h=3 | text line height 3 px (1 component) → em ≈ 4.3 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=336 y=53 w=4 h=3 | x=336 y=53 w=4 h=3 | text line height 3 px (1 component) → em ≈ 4.3 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=14 y=90 w=8 h=4 | x=14 y=90 w=8 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=653 y=112 w=4 h=3 | x=653 y=112 w=4 h=3 | text line height 3 px (1 component) → em ≈ 4.3 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=653 y=142 w=4 h=3 | x=653 y=142 w=4 h=3 | text line height 3 px (1 component) → em ≈ 4.3 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=14 y=171 w=8 h=4 | x=14 y=171 w=8 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=562 y=408 w=3 h=3 | x=562 y=408 w=3 h=3 | text line height 3 px (1 component) → em ≈ 4.3 logical px; nearest ladder rung 11 px |
| Q1 | fix-now | - | x=339 y=124 w=6 h=12 | x=339 y=124 w=6 h=12 | ink RGB (121, 125, 142) on background RGB (35, 39, 52) → contrast 3.6:1; role class Body; scrim-recovered pair |

### `search-palette-1.0-1500`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| A1 | fix-later | - | x=16 y=881 w=15 h=15 | x=16 y=881 w=15 h=15 | left edge at 16 px; nearest shared grid column 21 px (delta 5 px) |
| A1 | fix-later | - | x=33 y=123 w=32 h=12 | x=33 y=123 w=32 h=12 | left edge at 33 px; nearest shared grid column 38 px (delta 5 px) |
| A1 | accept-as-legacy | - | x=74 y=123 w=19 h=12 | x=74 y=123 w=19 h=12 | left edge at 74 px; nearest shared grid column 50 px (delta 24 px) |
| A1 | accept-as-legacy | - | x=361 y=24 w=38 h=19 | x=361 y=24 w=38 h=19 | left edge at 361 px; nearest shared grid column 352 px (delta 9 px) |
| A1 | fix-later | - | x=387 y=24 w=12 h=19 | x=387 y=24 w=12 h=19 | left edge at 387 px; nearest shared grid column 383 px (delta 4 px) |
| A1 | accept-as-legacy | - | x=407 y=226 w=23 h=16 | x=407 y=226 w=23 h=16 | left edge at 407 px; nearest shared grid column 383 px (delta 24 px) |
| A1 | accept-as-legacy | - | x=495 y=344 w=396 h=189 | x=495 y=344 w=396 h=189 | left edge at 495 px; nearest shared grid column 506 px (delta 11 px) |
| A1 | fix-later | - | x=511 y=123 w=16 h=12 | x=511 y=123 w=16 h=12 | left edge at 511 px; nearest shared grid column 508 px (delta 3 px) |
| A1 | accept-as-legacy | - | x=538 y=123 w=561 h=12 | x=538 y=123 w=561 h=12 | left edge at 538 px; nearest shared grid column 529 px (delta 9 px) |
| A1 | accept-as-legacy | - | x=795 y=344 w=96 h=189 | x=795 y=344 w=96 h=189 | left edge at 795 px; nearest shared grid column 756 px (delta 39 px) |
| A1 | accept-as-legacy | - | x=855 y=344 w=36 h=189 | x=855 y=344 w=36 h=189 | left edge at 855 px; nearest shared grid column 756 px (delta 99 px) |
| A1 | accept-as-legacy | - | x=1012 y=344 w=18 h=189 | x=1012 y=344 w=18 h=189 | left edge at 1012 px; nearest shared grid column 756 px (delta 256 px) |
| A1 | accept-as-legacy | - | x=1109 y=123 w=28 h=12 | x=1109 y=123 w=28 h=12 | left edge at 1109 px; nearest shared grid column 756 px (delta 353 px) |
| A1 | accept-as-legacy | - | x=1115 y=123 w=22 h=12 | x=1115 y=123 w=22 h=12 | left edge at 1115 px; nearest shared grid column 756 px (delta 359 px) |
| A1 | accept-as-legacy | - | x=1367 y=123 w=121 h=12 | x=1367 y=123 w=121 h=12 | left edge at 1367 px; nearest shared grid column 1486 px (delta 119 px) |
| A2 | accept-as-legacy | - | x=0 y=10 w=1500 h=1 | x=0 y=10 w=1500 h=1 | gap 1 px vs section median 10 px (delta 9 px) |
| A2 | accept-as-legacy | - | x=0 y=20 w=1500 h=1 | x=0 y=20 w=1500 h=1 | gap 1 px vs section median 10 px (delta 9 px) |
| A2 | accept-as-legacy | - | x=0 y=23 w=1500 h=1 | x=0 y=23 w=1500 h=1 | gap 1 px vs section median 10 px (delta 9 px) |
| A2 | accept-as-legacy | - | x=0 y=56 w=1500 h=31 | x=0 y=56 w=1500 h=31 | gap 31 px vs section median 10 px (delta 21 px) |
| A2 | fix-later | - | x=0 y=96 w=1500 h=16 | x=0 y=96 w=1500 h=16 | gap 16 px vs section median 10 px (delta 6 px) |
| A2 | fix-later | - | x=0 y=145 w=1500 h=16 | x=0 y=145 w=1500 h=16 | gap 16 px vs section median 10 px (delta 6 px) |
| A2 | accept-as-legacy | - | x=0 y=170 w=1500 h=19 | x=0 y=170 w=1500 h=19 | gap 19 px vs section median 10 px (delta 9 px) |
| A2 | accept-as-legacy | - | x=0 y=199 w=1500 h=27 | x=0 y=199 w=1500 h=27 | gap 27 px vs section median 10 px (delta 17 px) |
| A2 | accept-as-legacy | - | x=0 y=262 w=1500 h=1 | x=0 y=262 w=1500 h=1 | gap 1 px vs section median 10 px (delta 9 px) |
| A2 | fix-later | - | x=0 y=264 w=1500 h=2 | x=0 y=264 w=1500 h=2 | gap 2 px vs section median 10 px (delta 8 px) |
| A2 | accept-as-legacy | - | x=0 y=316 w=1500 h=28 | x=0 y=316 w=1500 h=28 | gap 28 px vs section median 10 px (delta 18 px) |
| T1 | accept-as-legacy | - | x=461 y=8 w=4 h=3 | x=461 y=8 w=4 h=3 | text line height 3 px (1 component) → em ≈ 4.3 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=461 y=53 w=4 h=3 | x=461 y=53 w=4 h=3 | text line height 3 px (1 component) → em ≈ 4.3 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=14 y=90 w=8 h=4 | x=14 y=90 w=8 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=986 y=112 w=4 h=3 | x=986 y=112 w=4 h=3 | text line height 3 px (1 component) → em ≈ 4.3 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=986 y=142 w=4 h=3 | x=986 y=142 w=4 h=3 | text line height 3 px (1 component) → em ≈ 4.3 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=758 y=236 w=8 h=4 | x=758 y=236 w=8 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=812 y=408 w=3 h=3 | x=812 y=408 w=3 h=3 | text line height 3 px (1 component) → em ≈ 4.3 logical px; nearest ladder rung 11 px |

### `search-palette-1.0-600`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| A1 | fix-later | - | x=16 y=864 w=32 h=32 | x=16 y=864 w=32 h=32 | left edge at 16 px; nearest shared grid column 12 px (delta 4 px) |
| A1 | fix-later | - | x=45 y=336 w=396 h=189 | x=45 y=336 w=396 h=189 | left edge at 45 px; nearest shared grid column 42 px (delta 3 px) |
| A1 | fix-later | - | x=74 y=123 w=19 h=12 | x=74 y=123 w=19 h=12 | left edge at 74 px; nearest shared grid column 78 px (delta 4 px) |
| A1 | accept-as-legacy | - | x=154 y=197 w=27 h=12 | x=154 y=197 w=27 h=12 | left edge at 154 px; nearest shared grid column 79 px (delta 75 px) |
| A1 | accept-as-legacy | - | x=345 y=336 w=96 h=189 | x=345 y=336 w=96 h=189 | left edge at 345 px; nearest shared grid column 436 px (delta 91 px) |
| A1 | accept-as-legacy | - | x=405 y=336 w=36 h=189 | x=405 y=336 w=36 h=189 | left edge at 405 px; nearest shared grid column 436 px (delta 31 px) |
| A1 | accept-as-legacy | - | x=454 y=197 w=134 h=12 | x=454 y=197 w=134 h=12 | left edge at 454 px; nearest shared grid column 437 px (delta 17 px) |
| A1 | accept-as-legacy | - | x=462 y=24 w=12 h=19 | x=462 y=24 w=12 h=19 | left edge at 462 px; nearest shared grid column 437 px (delta 25 px) |
| A1 | accept-as-legacy | - | x=562 y=336 w=18 h=189 | x=562 y=336 w=18 h=189 | left edge at 562 px; nearest shared grid column 586 px (delta 24 px) |
| A2 | fix-later | - | x=0 y=12 w=600 h=6 | x=0 y=12 w=600 h=6 | gap 6 px vs section median 9 px (delta 3 px) |
| A2 | fix-later | - | x=0 y=19 w=600 h=2 | x=0 y=19 w=600 h=2 | gap 2 px vs section median 9 px (delta 7 px) |
| A2 | fix-later | - | x=0 y=23 w=600 h=1 | x=0 y=23 w=600 h=1 | gap 1 px vs section median 9 px (delta 8 px) |
| A2 | accept-as-legacy | - | x=0 y=56 w=600 h=28 | x=0 y=56 w=600 h=28 | gap 28 px vs section median 9 px (delta 19 px) |
| A2 | accept-as-legacy | - | x=0 y=96 w=600 h=27 | x=0 y=96 w=600 h=27 | gap 27 px vs section median 9 px (delta 18 px) |
| A2 | accept-as-legacy | - | x=0 y=135 w=600 h=25 | x=0 y=135 w=600 h=25 | gap 25 px vs section median 9 px (delta 16 px) |
| A2 | fix-later | - | x=0 y=172 w=600 h=14 | x=0 y=172 w=600 h=14 | gap 14 px vs section median 9 px (delta 5 px) |
| A2 | fix-later | - | x=0 y=209 w=600 h=6 | x=0 y=209 w=600 h=6 | gap 6 px vs section median 9 px (delta 3 px) |
| A2 | accept-as-legacy | - | x=0 y=219 w=600 h=23 | x=0 y=219 w=600 h=23 | gap 23 px vs section median 9 px (delta 14 px) |
| A2 | accept-as-legacy | - | x=0 y=251 w=600 h=24 | x=0 y=251 w=600 h=24 | gap 24 px vs section median 9 px (delta 15 px) |
| A2 | fix-later | - | x=0 y=282 w=600 h=4 | x=0 y=282 w=600 h=4 | gap 4 px vs section median 9 px (delta 5 px) |
| A2 | fix-later | - | x=0 y=314 w=600 h=4 | x=0 y=314 w=600 h=4 | gap 4 px vs section median 9 px (delta 5 px) |
| T1 | accept-as-legacy | - | x=536 y=8 w=4 h=3 | x=536 y=8 w=4 h=3 | text line height 3 px (1 component) → em ≈ 4.3 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=536 y=53 w=4 h=3 | x=536 y=53 w=4 h=3 | text line height 3 px (1 component) → em ≈ 4.3 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=14 y=90 w=8 h=4 | x=14 y=90 w=8 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=12 y=186 w=4 h=3 | x=12 y=186 w=4 h=3 | text line height 3 px (1 component) → em ≈ 4.3 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=12 y=216 w=4 h=3 | x=12 y=216 w=4 h=3 | text line height 3 px (1 component) → em ≈ 4.3 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=14 y=245 w=8 h=4 | x=14 y=245 w=8 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=362 y=400 w=3 h=3 | x=362 y=400 w=3 h=3 | text line height 3 px (1 component) → em ≈ 4.3 logical px; nearest ladder rung 11 px |
| T1 | fix-later | - | x=16 y=864 w=32 h=32 | x=16 y=864 w=32 h=32 | text line height 32 px (1 component) → em ≈ 45.7 logical px; nearest ladder rung 30 px |

### `search-palette-empty-1.0-1000`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| A1 | fix-later | - | x=16 y=881 w=15 h=15 | x=16 y=881 w=15 h=15 | left edge at 16 px; nearest shared grid column 12 px (delta 4 px) |
| A1 | accept-as-legacy | - | x=74 y=123 w=19 h=12 | x=74 y=123 w=19 h=12 | left edge at 74 px; nearest shared grid column 64 px (delta 10 px) |
| A1 | accept-as-legacy | - | x=220 y=393 w=560 h=92 | x=220 y=393 w=560 h=92 | left edge at 220 px; nearest shared grid column 227 px (delta 7 px) |
| A1 | accept-as-legacy | - | x=236 y=24 w=38 h=19 | x=236 y=24 w=38 h=19 | left edge at 236 px; nearest shared grid column 227 px (delta 9 px) |
| A1 | accept-as-legacy | - | x=262 y=24 w=12 h=19 | x=262 y=24 w=12 h=19 | left edge at 262 px; nearest shared grid column 227 px (delta 35 px) |
| A1 | accept-as-legacy | - | x=344 y=123 w=17 h=12 | x=344 y=123 w=17 h=12 | left edge at 344 px; nearest shared grid column 430 px (delta 86 px) |
| A1 | accept-as-legacy | - | x=371 y=123 w=48 h=12 | x=371 y=123 w=48 h=12 | left edge at 371 px; nearest shared grid column 430 px (delta 59 px) |
| A1 | accept-as-legacy | - | x=442 y=123 w=282 h=12 | x=442 y=123 w=282 h=12 | left edge at 442 px; nearest shared grid column 430 px (delta 12 px) |
| A1 | accept-as-legacy | - | x=529 y=267 w=23 h=16 | x=529 y=267 w=23 h=16 | left edge at 529 px; nearest shared grid column 505 px (delta 24 px) |
| A1 | accept-as-legacy | - | x=734 y=123 w=28 h=12 | x=734 y=123 w=28 h=12 | left edge at 734 px; nearest shared grid column 505 px (delta 229 px) |
| A1 | accept-as-legacy | - | x=740 y=123 w=22 h=12 | x=740 y=123 w=22 h=12 | left edge at 740 px; nearest shared grid column 505 px (delta 235 px) |
| A1 | accept-as-legacy | - | x=909 y=123 w=79 h=12 | x=909 y=123 w=79 h=12 | left edge at 909 px; nearest shared grid column 986 px (delta 77 px) |
| A1 | accept-as-legacy | - | x=914 y=123 w=74 h=12 | x=914 y=123 w=74 h=12 | left edge at 914 px; nearest shared grid column 986 px (delta 72 px) |
| A2 | fix-later | - | x=0 y=20 w=1000 h=1 | x=0 y=20 w=1000 h=1 | gap 1 px vs section median 8 px (delta 7 px) |
| A2 | fix-later | - | x=0 y=23 w=1000 h=1 | x=0 y=23 w=1000 h=1 | gap 1 px vs section median 8 px (delta 7 px) |
| A2 | accept-as-legacy | - | x=0 y=56 w=1000 h=30 | x=0 y=56 w=1000 h=30 | gap 30 px vs section median 8 px (delta 22 px) |
| A2 | fix-later | - | x=0 y=96 w=1000 h=16 | x=0 y=96 w=1000 h=16 | gap 16 px vs section median 8 px (delta 8 px) |
| A2 | accept-as-legacy | - | x=0 y=145 w=1000 h=23 | x=0 y=145 w=1000 h=23 | gap 23 px vs section median 8 px (delta 15 px) |
| A2 | accept-as-legacy | - | x=0 y=177 w=1000 h=24 | x=0 y=177 w=1000 h=24 | gap 24 px vs section median 8 px (delta 16 px) |
| A2 | fix-later | - | x=0 y=204 w=1000 h=1 | x=0 y=204 w=1000 h=1 | gap 1 px vs section median 8 px (delta 7 px) |
| A2 | fix-later | - | x=0 y=221 w=1000 h=1 | x=0 y=221 w=1000 h=1 | gap 1 px vs section median 8 px (delta 7 px) |
| A2 | fix-later | - | x=0 y=247 w=1000 h=1 | x=0 y=247 w=1000 h=1 | gap 1 px vs section median 8 px (delta 7 px) |
| A2 | fix-later | - | x=0 y=251 w=1000 h=16 | x=0 y=251 w=1000 h=16 | gap 16 px vs section median 8 px (delta 8 px) |
| A2 | fix-later | - | x=0 y=283 w=1000 h=11 | x=0 y=283 w=1000 h=11 | gap 11 px vs section median 8 px (delta 3 px) |
| A2 | fix-later | - | x=0 y=303 w=1000 h=1 | x=0 y=303 w=1000 h=1 | gap 1 px vs section median 8 px (delta 7 px) |
| A2 | fix-later | - | x=0 y=306 w=1000 h=16 | x=0 y=306 w=1000 h=16 | gap 16 px vs section median 8 px (delta 8 px) |
| A2 | accept-as-legacy | - | x=0 y=331 w=1000 h=19 | x=0 y=331 w=1000 h=19 | gap 19 px vs section median 8 px (delta 11 px) |
| A2 | accept-as-legacy | - | x=0 y=360 w=1000 h=33 | x=0 y=360 w=1000 h=33 | gap 33 px vs section median 8 px (delta 25 px) |
| T1 | accept-as-legacy | - | x=336 y=8 w=4 h=3 | x=336 y=8 w=4 h=3 | text line height 3 px (1 component) → em ≈ 4.3 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=336 y=53 w=4 h=3 | x=336 y=53 w=4 h=3 | text line height 3 px (1 component) → em ≈ 4.3 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=14 y=90 w=8 h=4 | x=14 y=90 w=8 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=653 y=112 w=4 h=3 | x=653 y=112 w=4 h=3 | text line height 3 px (1 component) → em ≈ 4.3 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=653 y=142 w=4 h=3 | x=653 y=142 w=4 h=3 | text line height 3 px (1 component) → em ≈ 4.3 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=14 y=171 w=8 h=4 | x=14 y=171 w=8 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| Q1 | fix-now | - | x=339 y=124 w=6 h=12 | x=339 y=124 w=6 h=12 | ink RGB (121, 125, 142) on background RGB (35, 39, 52) → contrast 3.6:1; role class Body; scrim-recovered pair |

### `settings-1.0-1000`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| A1 | accept-as-legacy | - | x=82 y=87 w=18 h=21 | x=82 y=87 w=18 h=21 | left edge at 82 px; nearest shared grid column 71 px (delta 11 px) |
| A1 | accept-as-legacy | - | x=165 y=435 w=14 h=25 | x=165 y=435 w=14 h=25 | left edge at 165 px; nearest shared grid column 140 px (delta 25 px) |
| A1 | accept-as-legacy | - | x=181 y=496 w=176 h=33 | x=181 y=496 w=176 h=33 | left edge at 181 px; nearest shared grid column 210 px (delta 29 px) |
| A1 | fix-later | - | x=219 y=8 w=38 h=48 | x=219 y=8 w=38 h=48 | left edge at 219 px; nearest shared grid column 222 px (delta 3 px) |
| A1 | fix-later | - | x=238 y=496 w=119 h=33 | x=238 y=496 w=119 h=33 | left edge at 238 px; nearest shared grid column 233 px (delta 5 px) |
| A1 | accept-as-legacy | - | x=266 y=8 w=57 h=48 | x=266 y=8 w=57 h=48 | left edge at 266 px; nearest shared grid column 245 px (delta 21 px) |
| A1 | accept-as-legacy | - | x=366 y=496 w=19 h=33 | x=366 y=496 w=19 h=33 | left edge at 366 px; nearest shared grid column 456 px (delta 90 px) |
| A1 | accept-as-legacy | - | x=427 y=496 w=31 h=33 | x=427 y=496 w=31 h=33 | left edge at 427 px; nearest shared grid column 456 px (delta 29 px) |
| A1 | accept-as-legacy | - | x=440 y=679 w=45 h=25 | x=440 y=679 w=45 h=25 | left edge at 440 px; nearest shared grid column 456 px (delta 16 px) |
| A1 | accept-as-legacy | - | x=529 y=496 w=12 h=33 | x=529 y=496 w=12 h=33 | left edge at 529 px; nearest shared grid column 517 px (delta 12 px) |
| A1 | accept-as-legacy | - | x=549 y=496 w=427 h=33 | x=549 y=496 w=427 h=33 | left edge at 549 px; nearest shared grid column 517 px (delta 32 px) |
| A1 | accept-as-legacy | - | x=581 y=618 w=37 h=33 | x=581 y=618 w=37 h=33 | left edge at 581 px; nearest shared grid column 517 px (delta 64 px) |
| A1 | accept-as-legacy | - | x=585 y=557 w=154 h=33 | x=585 y=557 w=154 h=33 | left edge at 585 px; nearest shared grid column 517 px (delta 68 px) |
| A1 | accept-as-legacy | - | x=606 y=618 w=12 h=33 | x=606 y=618 w=12 h=33 | left edge at 606 px; nearest shared grid column 517 px (delta 89 px) |
| A1 | accept-as-legacy | - | x=627 y=618 w=118 h=33 | x=627 y=618 w=118 h=33 | left edge at 627 px; nearest shared grid column 517 px (delta 110 px) |
| A1 | accept-as-legacy | - | x=713 y=172 w=28 h=202 | x=713 y=172 w=28 h=202 | left edge at 713 px; nearest shared grid column 771 px (delta 58 px) |
| A1 | accept-as-legacy | - | x=725 y=172 w=16 h=202 | x=725 y=172 w=16 h=202 | left edge at 725 px; nearest shared grid column 771 px (delta 46 px) |
| A1 | accept-as-legacy | - | x=762 y=172 w=221 h=202 | x=762 y=172 w=221 h=202 | left edge at 762 px; nearest shared grid column 771 px (delta 9 px) |
| A1 | accept-as-legacy | - | x=830 y=557 w=30 h=33 | x=830 y=557 w=30 h=33 | left edge at 830 px; nearest shared grid column 856 px (delta 26 px) |
| A1 | accept-as-legacy | - | x=868 y=618 w=31 h=33 | x=868 y=618 w=31 h=33 | left edge at 868 px; nearest shared grid column 860 px (delta 8 px) |
| A2 | accept-as-legacy | - | x=0 y=56 w=1000 h=8 | x=0 y=56 w=1000 h=8 | gap 8 px vs section median 24 px (delta 16 px) |
| A2 | fix-later | - | x=0 y=71 w=1000 h=16 | x=0 y=71 w=1000 h=16 | gap 16 px vs section median 24 px (delta 8 px) |
| A2 | fix-later | - | x=0 y=108 w=1000 h=16 | x=0 y=108 w=1000 h=16 | gap 16 px vs section median 24 px (delta 8 px) |
| A2 | accept-as-legacy | - | x=0 y=132 w=1000 h=3 | x=0 y=132 w=1000 h=3 | gap 3 px vs section median 24 px (delta 21 px) |
| A2 | accept-as-legacy | - | x=0 y=460 w=1000 h=36 | x=0 y=460 w=1000 h=36 | gap 36 px vs section median 24 px (delta 12 px) |
| A2 | fix-later | - | x=0 y=529 w=1000 h=28 | x=0 y=529 w=1000 h=28 | gap 28 px vs section median 24 px (delta 4 px) |
| A2 | fix-later | - | x=0 y=590 w=1000 h=28 | x=0 y=590 w=1000 h=28 | gap 28 px vs section median 24 px (delta 4 px) |
| A2 | fix-later | - | x=0 y=651 w=1000 h=28 | x=0 y=651 w=1000 h=28 | gap 28 px vs section median 24 px (delta 4 px) |
| A2 | accept-as-legacy | - | x=0 y=704 w=1000 h=15 | x=0 y=704 w=1000 h=15 | gap 15 px vs section median 24 px (delta 9 px) |
| A2 | accept-as-legacy | - | x=0 y=729 w=1000 h=41 | x=0 y=729 w=1000 h=41 | gap 41 px vs section median 24 px (delta 17 px) |
| A2 | accept-as-legacy | - | x=0 y=782 w=1000 h=38 | x=0 y=782 w=1000 h=38 | gap 38 px vs section median 24 px (delta 14 px) |
| A2 | accept-as-legacy | - | x=0 y=877 w=1000 h=4 | x=0 y=877 w=1000 h=4 | gap 4 px vs section median 24 px (delta 20 px) |
| T1 | accept-as-legacy | - | x=96 y=87 w=4 h=4 | x=96 y=87 w=4 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=28 y=91 w=4 h=6 | x=28 y=91 w=4 h=6 | text line height 6 px (1 component) → em ≈ 8.6 logical px; nearest ladder rung 11 px |
| T1 | fix-later | - | x=102 y=91 w=35 h=17 | x=102 y=91 w=35 h=17 | text line height 17 px (3 components) → em ≈ 24.3 logical px; nearest ladder rung 20 px |
| T1 | accept-as-legacy | - | x=100 y=172 w=4 h=4 | x=100 y=172 w=4 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| Q1 | fix-now | - | x=702 y=215 w=32 h=16 | x=702 y=215 w=32 h=16 | ink RGB (123, 130, 151) on background RGB (29, 32, 40) → contrast 4.3:1; role class Body |
| Q1 | fix-now | - | x=731 y=215 w=48 h=16 | x=731 y=215 w=48 h=16 | ink RGB (123, 130, 151) on background RGB (29, 32, 40) → contrast 4.3:1; role class Body |
| Q1 | fix-now | - | x=168 y=505 w=22 h=15 | x=168 y=505 w=22 h=15 | ink RGB (123, 130, 151) on background RGB (29, 32, 40) → contrast 4.3:1; role class Body |

### `settings-1.0-1500`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| A1 | accept-as-legacy | - | x=82 y=88 w=18 h=20 | x=82 y=88 w=18 h=20 | left edge at 82 px; nearest shared grid column 71 px (delta 11 px) |
| A1 | accept-as-legacy | - | x=165 y=435 w=14 h=25 | x=165 y=435 w=14 h=25 | left edge at 165 px; nearest shared grid column 140 px (delta 25 px) |
| A1 | accept-as-legacy | - | x=211 y=820 w=23 h=25 | x=211 y=820 w=23 h=25 | left edge at 211 px; nearest shared grid column 222 px (delta 11 px) |
| A1 | accept-as-legacy | - | x=321 y=496 w=203 h=33 | x=321 y=496 w=203 h=33 | left edge at 321 px; nearest shared grid column 233 px (delta 88 px) |
| A1 | accept-as-legacy | - | x=344 y=8 w=38 h=48 | x=344 y=8 w=38 h=48 | left edge at 344 px; nearest shared grid column 233 px (delta 111 px) |
| A1 | accept-as-legacy | - | x=369 y=8 w=13 h=48 | x=369 y=8 w=13 h=48 | left edge at 369 px; nearest shared grid column 233 px (delta 136 px) |
| A1 | accept-as-legacy | - | x=391 y=8 w=57 h=48 | x=391 y=8 w=57 h=48 | left edge at 391 px; nearest shared grid column 233 px (delta 158 px) |
| A1 | accept-as-legacy | - | x=533 y=496 w=19 h=33 | x=533 y=496 w=19 h=33 | left edge at 533 px; nearest shared grid column 749 px (delta 216 px) |
| A1 | accept-as-legacy | - | x=593 y=496 w=81 h=33 | x=593 y=496 w=81 h=33 | left edge at 593 px; nearest shared grid column 749 px (delta 156 px) |
| A1 | accept-as-legacy | - | x=659 y=496 w=15 h=33 | x=659 y=496 w=15 h=33 | left edge at 659 px; nearest shared grid column 749 px (delta 90 px) |
| A1 | accept-as-legacy | - | x=690 y=679 w=45 h=25 | x=690 y=679 w=45 h=25 | left edge at 690 px; nearest shared grid column 749 px (delta 59 px) |
| A1 | accept-as-legacy | - | x=696 y=496 w=12 h=33 | x=696 y=496 w=12 h=33 | left edge at 696 px; nearest shared grid column 749 px (delta 53 px) |
| A1 | accept-as-legacy | - | x=708 y=679 w=27 h=25 | x=708 y=679 w=27 h=25 | left edge at 708 px; nearest shared grid column 749 px (delta 41 px) |
| A1 | accept-as-legacy | - | x=716 y=496 w=760 h=33 | x=716 y=496 w=760 h=33 | left edge at 716 px; nearest shared grid column 749 px (delta 33 px) |
| A1 | accept-as-legacy | - | x=1081 y=618 w=37 h=33 | x=1081 y=618 w=37 h=33 | left edge at 1081 px; nearest shared grid column 1125 px (delta 44 px) |
| A1 | accept-as-legacy | - | x=1085 y=557 w=154 h=33 | x=1085 y=557 w=154 h=33 | left edge at 1085 px; nearest shared grid column 1125 px (delta 40 px) |
| A1 | accept-as-legacy | - | x=1088 y=173 w=28 h=201 | x=1088 y=173 w=28 h=201 | left edge at 1088 px; nearest shared grid column 1125 px (delta 37 px) |
| A1 | accept-as-legacy | - | x=1100 y=173 w=16 h=201 | x=1100 y=173 w=16 h=201 | left edge at 1100 px; nearest shared grid column 1125 px (delta 25 px) |
| A1 | accept-as-legacy | - | x=1106 y=618 w=12 h=33 | x=1106 y=618 w=12 h=33 | left edge at 1106 px; nearest shared grid column 1125 px (delta 19 px) |
| A1 | accept-as-legacy | - | x=1137 y=173 w=346 h=201 | x=1137 y=173 w=346 h=201 | left edge at 1137 px; nearest shared grid column 1127 px (delta 10 px) |
| A1 | accept-as-legacy | - | x=1330 y=557 w=30 h=33 | x=1330 y=557 w=30 h=33 | left edge at 1330 px; nearest shared grid column 1358 px (delta 28 px) |
| A1 | accept-as-legacy | - | x=1368 y=618 w=31 h=33 | x=1368 y=618 w=31 h=33 | left edge at 1368 px; nearest shared grid column 1360 px (delta 8 px) |
| A2 | accept-as-legacy | - | x=0 y=56 w=1500 h=8 | x=0 y=56 w=1500 h=8 | gap 8 px vs section median 24 px (delta 16 px) |
| A2 | fix-later | - | x=0 y=69 w=1500 h=19 | x=0 y=69 w=1500 h=19 | gap 19 px vs section median 24 px (delta 5 px) |
| A2 | fix-later | - | x=0 y=108 w=1500 h=16 | x=0 y=108 w=1500 h=16 | gap 16 px vs section median 24 px (delta 8 px) |
| A2 | accept-as-legacy | - | x=0 y=132 w=1500 h=3 | x=0 y=132 w=1500 h=3 | gap 3 px vs section median 24 px (delta 21 px) |
| A2 | accept-as-legacy | - | x=0 y=460 w=1500 h=36 | x=0 y=460 w=1500 h=36 | gap 36 px vs section median 24 px (delta 12 px) |
| A2 | fix-later | - | x=0 y=529 w=1500 h=28 | x=0 y=529 w=1500 h=28 | gap 28 px vs section median 24 px (delta 4 px) |
| A2 | fix-later | - | x=0 y=590 w=1500 h=28 | x=0 y=590 w=1500 h=28 | gap 28 px vs section median 24 px (delta 4 px) |
| A2 | fix-later | - | x=0 y=651 w=1500 h=28 | x=0 y=651 w=1500 h=28 | gap 28 px vs section median 24 px (delta 4 px) |
| A2 | accept-as-legacy | - | x=0 y=704 w=1500 h=15 | x=0 y=704 w=1500 h=15 | gap 15 px vs section median 24 px (delta 9 px) |
| A2 | accept-as-legacy | - | x=0 y=729 w=1500 h=41 | x=0 y=729 w=1500 h=41 | gap 41 px vs section median 24 px (delta 17 px) |
| A2 | accept-as-legacy | - | x=0 y=782 w=1500 h=38 | x=0 y=782 w=1500 h=38 | gap 38 px vs section median 24 px (delta 14 px) |
| A2 | fix-later | - | x=0 y=845 w=1500 h=27 | x=0 y=845 w=1500 h=27 | gap 27 px vs section median 24 px (delta 3 px) |
| A2 | accept-as-legacy | - | x=0 y=877 w=1500 h=4 | x=0 y=877 w=1500 h=4 | gap 4 px vs section median 24 px (delta 20 px) |
| T1 | accept-as-legacy | - | x=96 y=87 w=4 h=4 | x=96 y=87 w=4 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=28 y=91 w=4 h=6 | x=28 y=91 w=4 h=6 | text line height 6 px (1 component) → em ≈ 8.6 logical px; nearest ladder rung 11 px |
| T1 | fix-later | - | x=102 y=91 w=35 h=17 | x=102 y=91 w=35 h=17 | text line height 17 px (3 components) → em ≈ 24.3 logical px; nearest ladder rung 20 px |
| T1 | accept-as-legacy | - | x=100 y=172 w=4 h=4 | x=100 y=172 w=4 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| Q1 | fix-now | - | x=1077 y=215 w=32 h=16 | x=1077 y=215 w=32 h=16 | ink RGB (123, 130, 151) on background RGB (29, 32, 40) → contrast 4.3:1; role class Body |
| Q1 | fix-now | - | x=1106 y=215 w=48 h=16 | x=1106 y=215 w=48 h=16 | ink RGB (123, 130, 151) on background RGB (29, 32, 40) → contrast 4.3:1; role class Body |
| Q1 | fix-now | - | x=209 y=505 w=22 h=15 | x=209 y=505 w=22 h=15 | ink RGB (123, 130, 151) on background RGB (29, 32, 40) → contrast 4.3:1; role class Body |

### `settings-1.0-600`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| A1 | accept-as-legacy | - | x=299 y=64 w=14 h=796 | x=299 y=64 w=14 h=796 | left edge at 299 px; nearest shared grid column 254 px (delta 45 px) |
| A1 | fix-later | - | x=442 y=64 w=33 h=796 | x=442 y=64 w=33 h=796 | left edge at 442 px; nearest shared grid column 439 px (delta 3 px) |
| A1 | accept-as-legacy | - | x=450 y=64 w=25 h=796 | x=450 y=64 w=25 h=796 | left edge at 450 px; nearest shared grid column 439 px (delta 11 px) |
| A1 | accept-as-legacy | - | x=458 y=64 w=17 h=796 | x=458 y=64 w=17 h=796 | left edge at 458 px; nearest shared grid column 439 px (delta 19 px) |
| A1 | accept-as-legacy | - | x=462 y=8 w=12 h=48 | x=462 y=8 w=12 h=48 | left edge at 462 px; nearest shared grid column 439 px (delta 23 px) |
| A1 | accept-as-legacy | - | x=483 y=8 w=57 h=48 | x=483 y=8 w=57 h=48 | left edge at 483 px; nearest shared grid column 501 px (delta 18 px) |
| A1 | accept-as-legacy | - | x=532 y=64 w=14 h=796 | x=532 y=64 w=14 h=796 | left edge at 532 px; nearest shared grid column 503 px (delta 29 px) |
| T1 | accept-as-legacy | - | x=96 y=87 w=4 h=4 | x=96 y=87 w=4 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=28 y=91 w=4 h=6 | x=28 y=91 w=4 h=6 | text line height 6 px (1 component) → em ≈ 8.6 logical px; nearest ladder rung 11 px |
| T1 | fix-later | - | x=102 y=91 w=35 h=17 | x=102 y=91 w=35 h=17 | text line height 17 px (3 components) → em ≈ 24.3 logical px; nearest ladder rung 20 px |
| T1 | accept-as-legacy | - | x=100 y=172 w=4 h=4 | x=100 y=172 w=4 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | fix-later | - | x=16 y=864 w=32 h=32 | x=16 y=864 w=32 h=32 | text line height 32 px (1 component) → em ≈ 45.7 logical px; nearest ladder rung 30 px |
| Q1 | fix-now | - | x=402 y=215 w=32 h=16 | x=402 y=215 w=32 h=16 | ink RGB (123, 130, 151) on background RGB (29, 32, 40) → contrast 4.3:1; role class Body |
| Q1 | fix-now | - | x=431 y=215 w=48 h=16 | x=431 y=215 w=48 h=16 | ink RGB (123, 130, 151) on background RGB (29, 32, 40) → contrast 4.3:1; role class Body |
| Q1 | fix-now | - | x=134 y=505 w=22 h=15 | x=134 y=505 w=22 h=15 | ink RGB (123, 130, 151) on background RGB (29, 32, 40) → contrast 4.3:1; role class Body |

### `settings-light-1.0-1000`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| A1 | fix-later | - | x=105 y=817 w=15 h=24 | x=105 y=817 w=15 h=24 | left edge at 105 px; nearest shared grid column 102 px (delta 3 px) |
| A1 | fix-later | - | x=121 y=817 w=15 h=24 | x=121 y=817 w=15 h=24 | left edge at 121 px; nearest shared grid column 118 px (delta 3 px) |
| A1 | fix-later | - | x=168 y=423 w=27 h=33 | x=168 y=423 w=27 h=33 | left edge at 168 px; nearest shared grid column 172 px (delta 4 px) |
| A1 | accept-as-legacy | - | x=180 y=423 w=15 h=33 | x=180 y=423 w=15 h=33 | left edge at 180 px; nearest shared grid column 173 px (delta 7 px) |
| A1 | fix-later | - | x=205 y=423 w=12 h=33 | x=205 y=423 w=12 h=33 | left edge at 205 px; nearest shared grid column 210 px (delta 5 px) |
| A1 | fix-later | - | x=214 y=127 w=18 h=283 | x=214 y=127 w=18 h=283 | left edge at 214 px; nearest shared grid column 210 px (delta 4 px) |
| A1 | fix-later | - | x=219 y=24 w=38 h=16 | x=219 y=24 w=38 h=16 | left edge at 219 px; nearest shared grid column 222 px (delta 3 px) |
| A1 | accept-as-legacy | - | x=244 y=24 w=13 h=16 | x=244 y=24 w=13 h=16 | left edge at 244 px; nearest shared grid column 223 px (delta 21 px) |
| A1 | fix-later | - | x=274 y=127 w=15 h=283 | x=274 y=127 w=15 h=283 | left edge at 274 px; nearest shared grid column 277 px (delta 3 px) |
| A1 | accept-as-legacy | - | x=294 y=127 w=12 h=283 | x=294 y=127 w=12 h=283 | left edge at 294 px; nearest shared grid column 278 px (delta 16 px) |
| A1 | accept-as-legacy | - | x=312 y=587 w=25 h=33 | x=312 y=587 w=25 h=33 | left edge at 312 px; nearest shared grid column 278 px (delta 34 px) |
| A1 | accept-as-legacy | - | x=499 y=127 w=14 h=283 | x=499 y=127 w=14 h=283 | left edge at 499 px; nearest shared grid column 510 px (delta 11 px) |
| A1 | accept-as-legacy | - | x=502 y=423 w=339 h=33 | x=502 y=423 w=339 h=33 | left edge at 502 px; nearest shared grid column 510 px (delta 8 px) |
| A1 | fix-later | - | x=515 y=127 w=226 h=283 | x=515 y=127 w=226 h=283 | left edge at 515 px; nearest shared grid column 511 px (delta 4 px) |
| A1 | accept-as-legacy | - | x=565 y=8 w=15 h=15 | x=565 y=8 w=15 h=15 | left edge at 565 px; nearest shared grid column 511 px (delta 54 px) |
| A1 | accept-as-legacy | - | x=713 y=127 w=28 h=283 | x=713 y=127 w=28 h=283 | left edge at 713 px; nearest shared grid column 748 px (delta 35 px) |
| A1 | accept-as-legacy | - | x=725 y=127 w=16 h=283 | x=725 y=127 w=16 h=283 | left edge at 725 px; nearest shared grid column 748 px (delta 23 px) |
| A1 | accept-as-legacy | - | x=762 y=127 w=222 h=283 | x=762 y=127 w=222 h=283 | left edge at 762 px; nearest shared grid column 750 px (delta 12 px) |
| A2 | accept-as-legacy | - | x=0 y=23 w=1000 h=1 | x=0 y=23 w=1000 h=1 | gap 1 px vs section median 16 px (delta 15 px) |
| A2 | fix-later | - | x=0 y=40 w=1000 h=13 | x=0 y=40 w=1000 h=13 | gap 13 px vs section median 16 px (delta 3 px) |
| A2 | fix-later | - | x=0 y=56 w=1000 h=8 | x=0 y=56 w=1000 h=8 | gap 8 px vs section median 16 px (delta 8 px) |
| A2 | fix-later | - | x=0 y=108 w=1000 h=19 | x=0 y=108 w=1000 h=19 | gap 19 px vs section median 16 px (delta 3 px) |
| A2 | fix-later | - | x=0 y=410 w=1000 h=13 | x=0 y=410 w=1000 h=13 | gap 13 px vs section median 16 px (delta 3 px) |
| A2 | fix-later | - | x=0 y=530 w=1000 h=24 | x=0 y=530 w=1000 h=24 | gap 24 px vs section median 16 px (delta 8 px) |
| A2 | fix-later | - | x=0 y=694 w=1000 h=20 | x=0 y=694 w=1000 h=20 | gap 20 px vs section median 16 px (delta 4 px) |
| A2 | fix-later | - | x=0 y=734 w=1000 h=20 | x=0 y=734 w=1000 h=20 | gap 20 px vs section median 16 px (delta 4 px) |
| A2 | accept-as-legacy | - | x=0 y=766 w=1000 h=6 | x=0 y=766 w=1000 h=6 | gap 6 px vs section median 16 px (delta 10 px) |
| A2 | fix-later | - | x=0 y=805 w=1000 h=12 | x=0 y=805 w=1000 h=12 | gap 12 px vs section median 16 px (delta 4 px) |
| A2 | accept-as-legacy | - | x=0 y=841 w=1000 h=28 | x=0 y=841 w=1000 h=28 | gap 28 px vs section median 16 px (delta 12 px) |
| A2 | accept-as-legacy | - | x=0 y=877 w=1000 h=4 | x=0 y=877 w=1000 h=4 | gap 4 px vs section median 16 px (delta 12 px) |
| T1 | accept-as-legacy | - | x=319 y=8 w=4 h=4 | x=319 y=8 w=4 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=319 y=52 w=4 h=4 | x=319 y=52 w=4 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=96 y=87 w=4 h=4 | x=96 y=87 w=4 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=100 y=127 w=4 h=4 | x=100 y=127 w=4 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=16 y=161 w=4 h=4 | x=16 y=161 w=4 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=16 y=190 w=4 h=4 | x=16 y=190 w=4 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=959 y=312 w=10 h=4 | x=959 y=312 w=10 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=16 y=423 w=4 h=4 | x=16 y=423 w=4 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=16 y=452 w=4 h=4 | x=16 y=452 w=4 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | fix-later | - | x=54 y=471 w=50 h=17 | x=54 y=471 w=50 h=17 | text line height 17 px (5 components) → em ≈ 24.3 logical px; nearest ladder rung 20 px |
| T1 | accept-as-legacy | - | x=980 y=587 w=4 h=4 | x=980 y=587 w=4 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=980 y=616 w=4 h=4 | x=980 y=616 w=4 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=980 y=772 w=4 h=4 | x=980 y=772 w=4 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=980 y=801 w=4 h=4 | x=980 y=801 w=4 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| Q1 | fix-now | - | x=26 y=88 w=9 h=12 | x=26 y=88 w=9 h=12 | ink RGB (172, 174, 177) on background RGB (255, 255, 255) → contrast 2.2:1; role class Body |
| Q1 | fix-now | - | x=260 y=170 w=6 h=15 | x=260 y=170 w=6 h=15 | ink RGB (111, 112, 112) on background RGB (238, 240, 242) → contrast 4.3:1; role class Body |
| Q1 | fix-now | - | x=748 y=170 w=6 h=15 | x=748 y=170 w=6 h=15 | ink RGB (152, 156, 166) on background RGB (247, 248, 248) → contrast 2.6:1; role class Body |
| Q1 | fix-now | - | x=170 y=215 w=6 h=15 | x=170 y=215 w=6 h=15 | ink RGB (120, 124, 128) on background RGB (238, 240, 242) → contrast 3.7:1; role class Body |

### `stack-view-1.0-1000`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| A1 | accept-as-legacy | - | x=16 y=881 w=15 h=15 | x=16 y=881 w=15 h=15 | left edge at 16 px; no other left edge shares this column |
| A1 | accept-as-legacy | - | x=210 y=8 w=56 h=48 | x=210 y=8 w=56 h=48 | left edge at 210 px; no other left edge shares this column |
| G2 | fix-later | - | x=314.75 y=0.0 w=20.0 h=900.0 | x=315 y=0 w=20 h=900 | off-ladder gap 20.0 window px (20.0 design-logical; nearest rung 16) between 'Today' and 'Toolbar::inbox-chip' along the x axis |

### `status-panel-1.0-1000`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| A1 | accept-as-legacy | - | x=16 y=881 w=15 h=15 | x=16 y=881 w=15 h=15 | left edge at 16 px; nearest shared grid column 24 px (delta 8 px) |
| A1 | accept-as-legacy | - | x=219 y=8 w=38 h=48 | x=219 y=8 w=38 h=48 | left edge at 219 px; nearest shared grid column 25 px (delta 194 px) |
| A1 | accept-as-legacy | - | x=244 y=8 w=13 h=48 | x=244 y=8 w=13 h=48 | left edge at 244 px; nearest shared grid column 25 px (delta 219 px) |
| A1 | accept-as-legacy | - | x=266 y=8 w=57 h=48 | x=266 y=8 w=57 h=48 | left edge at 266 px; nearest shared grid column 481 px (delta 215 px) |
| A1 | accept-as-legacy | - | x=458 y=733 w=48 h=12 | x=458 y=733 w=48 h=12 | left edge at 458 px; nearest shared grid column 481 px (delta 23 px) |
| A1 | accept-as-legacy | - | x=474 y=733 w=32 h=12 | x=474 y=733 w=32 h=12 | left edge at 474 px; nearest shared grid column 481 px (delta 7 px) |
| A2 | accept-as-legacy | - | x=0 y=695 w=1000 h=38 | x=0 y=695 w=1000 h=38 | gap 38 px vs section median 28 px (delta 10 px) |
| A2 | accept-as-legacy | - | x=0 y=804 w=1000 h=16 | x=0 y=804 w=1000 h=16 | gap 16 px vs section median 28 px (delta 12 px) |
| T1 | accept-as-legacy | - | x=64 y=91 w=3 h=3 | x=64 y=91 w=3 h=3 | text line height 3 px (1 component) → em ≈ 4.3 logical px; nearest ladder rung 11 px |
| Q1 | fix-now | - | x=514 y=731 w=6 h=15 | x=514 y=731 w=6 h=15 | ink RGB (125, 130, 145) on background RGB (29, 32, 40) → contrast 4.2:1; role class Body |
| G2 | fix-later | - | x=0.0 y=48.0 w=1000.0 h=40.0 | x=0 y=48 w=1000 h=40 | off-ladder gap 40.0 window px (40.0 design-logical; nearest rung 32) between 'Today' and 'Reading the status…' along the y axis |
| G2 | fix-later | - | x=314.75 y=0.0 w=20.0 h=900.0 | x=315 y=0 w=20 h=900 | off-ladder gap 20.0 window px (20.0 design-logical; nearest rung 16) between 'Today' and 'Toolbar::inbox-chip' along the x axis |

### `task-view-0.5-1500-900`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| A1 | accept-as-legacy | - | x=90 y=4 w=14 h=24 | x=180 y=8 w=28 h=48 | left edge at 90 px; nearest shared grid column 77 px (delta 13 px) |
| A1 | accept-as-legacy | - | x=100 y=40 w=6 h=10 | x=200 y=80 w=12 h=20 | left edge at 100 px; nearest shared grid column 77 px (delta 23 px) |
| A1 | accept-as-legacy | - | x=113 y=4 w=9 h=24 | x=226 y=8 w=18 h=48 | left edge at 113 px; nearest shared grid column 123 px (delta 10 px) |
| A1 | accept-as-legacy | - | x=141 y=4 w=12 h=24 | x=282 y=8 w=24 h=48 | left edge at 141 px; nearest shared grid column 134 px (delta 7 px) |
| A1 | fix-later | - | x=185 y=40 w=11 h=10 | x=370 y=80 w=22 h=20 | left edge at 185 px; nearest shared grid column 182 px (delta 3 px) |
| A1 | accept-as-legacy | - | x=191 y=4 w=7 h=24 | x=382 y=8 w=14 h=48 | left edge at 191 px; nearest shared grid column 182 px (delta 9 px) |
| A1 | accept-as-legacy | - | x=207 y=4 w=6 h=24 | x=414 y=8 w=12 h=48 | left edge at 207 px; nearest shared grid column 225 px (delta 18 px) |
| A1 | accept-as-legacy | - | x=235 y=40 w=7 h=10 | x=470 y=80 w=14 h=20 | left edge at 235 px; nearest shared grid column 226 px (delta 9 px) |
| A1 | fix-later | - | x=274 y=4 w=8 h=24 | x=548 y=8 w=16 h=48 | left edge at 274 px; nearest shared grid column 269 px (delta 5 px) |
| A1 | accept-as-legacy | - | x=288 y=4 w=11 h=24 | x=576 y=8 w=22 h=48 | left edge at 288 px; nearest shared grid column 269 px (delta 19 px) |
| A1 | fix-later | - | x=306 y=4 w=6 h=24 | x=612 y=8 w=12 h=48 | left edge at 306 px; nearest shared grid column 312 px (delta 6 px) |
| A1 | fix-later | - | x=318 y=40 w=8 h=10 | x=636 y=80 w=16 h=20 | left edge at 318 px; nearest shared grid column 313 px (delta 5 px) |
| A1 | accept-as-legacy | - | x=332 y=40 w=11 h=10 | x=664 y=80 w=22 h=20 | left edge at 332 px; nearest shared grid column 313 px (delta 19 px) |
| A1 | accept-as-legacy | - | x=373 y=59 w=21 h=6 | x=746 y=118 w=42 h=12 | left edge at 373 px; nearest shared grid column 313 px (delta 60 px) |
| A1 | accept-as-legacy | - | x=572 y=4 w=28 h=24 | x=1144 y=8 w=56 h=48 | left edge at 572 px; nearest shared grid column 761 px (delta 189 px) |
| A1 | accept-as-legacy | - | x=617 y=4 w=12 h=24 | x=1234 y=8 w=24 h=48 | left edge at 617 px; nearest shared grid column 761 px (delta 144 px) |
| A1 | accept-as-legacy | - | x=621 y=4 w=8 h=24 | x=1242 y=8 w=16 h=48 | left edge at 621 px; nearest shared grid column 761 px (delta 140 px) |
| A1 | accept-as-legacy | - | x=751 y=59 w=13 h=6 | x=1502 y=118 w=26 h=12 | left edge at 751 px; nearest shared grid column 761 px (delta 10 px) |
| A1 | fix-later | - | x=757 y=89 w=739 h=13 | x=1514 y=178 w=1478 h=26 | left edge at 757 px; nearest shared grid column 761 px (delta 4 px) |
| A1 | accept-as-legacy | - | x=907 y=4 w=297 h=24 | x=1814 y=8 w=594 h=48 | left edge at 907 px; nearest shared grid column 763 px (delta 144 px) |
| A1 | accept-as-legacy | - | x=1334 y=4 w=6 h=24 | x=2668 y=8 w=12 h=48 | left edge at 1334 px; nearest shared grid column 1484 px (delta 150 px) |
| A1 | fix-later | - | x=1480 y=4 w=6 h=24 | x=2960 y=8 w=12 h=48 | left edge at 1480 px; nearest shared grid column 1484 px (delta 4 px) |
| A1 | fix-later | - | x=1490 y=205 w=6 h=17 | x=2980 y=410 w=12 h=34 | left edge at 1490 px; nearest shared grid column 1484 px (delta 6 px) |
| A2 | fix-later | - | x=0 y=50 w=1500 h=9 | x=0 y=100 w=3000 h=18 | gap 9 px vs section median 6 px (delta 3 px) |
| A2 | fix-later | - | x=0 y=65 w=1500 h=3 | x=0 y=130 w=3000 h=6 | gap 3 px vs section median 6 px (delta 3 px) |
| A2 | fix-later | - | x=0 y=73 w=1500 h=10 | x=0 y=146 w=3000 h=20 | gap 10 px vs section median 6 px (delta 4 px) |
| A2 | fix-later | - | x=0 y=88 w=1500 h=1 | x=0 y=176 w=3000 h=2 | gap 1 px vs section median 6 px (delta 5 px) |
| A2 | fix-later | - | x=0 y=125 w=1500 h=11 | x=0 y=250 w=3000 h=22 | gap 11 px vs section median 6 px (delta 5 px) |
| A2 | accept-as-legacy | - | x=0 y=141 w=1500 h=19 | x=0 y=282 w=3000 h=38 | gap 19 px vs section median 6 px (delta 13 px) |
| A2 | accept-as-legacy | - | x=0 y=161 w=1500 h=15 | x=0 y=322 w=3000 h=30 | gap 15 px vs section median 6 px (delta 9 px) |
| A2 | fix-later | - | x=0 y=185 w=1500 h=13 | x=0 y=370 w=3000 h=26 | gap 13 px vs section median 6 px (delta 7 px) |
| A2 | fix-later | - | x=0 y=203 w=1500 h=2 | x=0 y=406 w=3000 h=4 | gap 2 px vs section median 6 px (delta 4 px) |
| A2 | fix-later | - | x=0 y=232 w=1500 h=13 | x=0 y=464 w=3000 h=26 | gap 13 px vs section median 6 px (delta 7 px) |
| A2 | fix-later | - | x=0 y=250 w=1500 h=2 | x=0 y=500 w=3000 h=4 | gap 2 px vs section median 6 px (delta 4 px) |
| A2 | fix-later | - | x=0 y=884 w=1500 h=2 | x=0 y=1768 w=3000 h=4 | gap 2 px vs section median 6 px (delta 4 px) |
| A2 | fix-later | - | x=0 y=888 w=1500 h=3 | x=0 y=1776 w=3000 h=6 | gap 3 px vs section median 6 px (delta 3 px) |
| G2 | fix-later | - | x=0.0 y=48.0 w=1500.0 h=10.0 | x=0 y=96 w=3000 h=20 | off-ladder gap 10.0 window px (20.0 design-logical; nearest rung 16) between 'CheckBox::box' and 'Stack' along the y axis |
| G2 | fix-later | - | x=0.0 y=121.0 w=1500.0 h=10.0 | x=0 y=242 w=3000 h=20 | off-ladder gap 10.0 window px (20.0 design-logical; nearest rung 16) between '30 or 1h30m' and 'Labels' along the y axis |
| G2 | fix-later | - | x=0.0 y=187.5 w=1500.0 h=10.0 | x=0 y=375 w=3000 h=20 | off-ladder gap 9.5 window px (19.0 design-logical; nearest rung 16) between '0s' and 'Reminders' along the y axis |
| G2 | fix-later | - | x=0.0 y=216.5 w=1500.0 h=6.0 | x=0 y=433 w=3000 h=12 | off-ladder gap 5.5 window px (11.0 design-logical; nearest rung 12) between 'ActionChip::swatch-square' and 'No reminder rules to clear' along the y axis |
| G2 | fix-later | - | x=624.75 y=0.0 w=10.0 h=900.0 | x=1250 y=0 w=20 h=1800 | off-ladder gap 10.0 window px (20.0 design-logical; nearest rung 16) between 'Today' and 'Toolbar::inbox-chip' along the x axis |

### `task-view-0.5-500`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| A1 | fix-later | - | x=47 y=227 w=21 h=6 | x=94 y=454 w=42 h=12 | left edge at 47 px; nearest shared grid column 50 px (delta 3 px) |
| A1 | fix-later | - | x=57 y=227 w=11 h=6 | x=114 y=454 w=22 h=12 | left edge at 57 px; nearest shared grid column 53 px (delta 4 px) |
| A1 | accept-as-legacy | - | x=90 y=4 w=14 h=24 | x=180 y=8 w=28 h=48 | left edge at 90 px; nearest shared grid column 77 px (delta 13 px) |
| A1 | accept-as-legacy | - | x=100 y=40 w=6 h=10 | x=200 y=80 w=12 h=20 | left edge at 100 px; nearest shared grid column 77 px (delta 23 px) |
| A1 | accept-as-legacy | - | x=113 y=4 w=9 h=24 | x=226 y=8 w=18 h=48 | left edge at 113 px; nearest shared grid column 123 px (delta 10 px) |
| A1 | accept-as-legacy | - | x=141 y=4 w=12 h=24 | x=282 y=8 w=24 h=48 | left edge at 141 px; nearest shared grid column 134 px (delta 7 px) |
| A1 | fix-later | - | x=185 y=40 w=11 h=10 | x=370 y=80 w=22 h=20 | left edge at 185 px; nearest shared grid column 182 px (delta 3 px) |
| A1 | accept-as-legacy | - | x=191 y=4 w=7 h=24 | x=382 y=8 w=14 h=48 | left edge at 191 px; nearest shared grid column 182 px (delta 9 px) |
| A1 | accept-as-legacy | - | x=207 y=4 w=6 h=24 | x=414 y=8 w=12 h=48 | left edge at 207 px; nearest shared grid column 225 px (delta 18 px) |
| A1 | accept-as-legacy | - | x=235 y=40 w=7 h=10 | x=470 y=80 w=14 h=20 | left edge at 235 px; nearest shared grid column 226 px (delta 9 px) |
| A1 | accept-as-legacy | - | x=248 y=59 w=21 h=6 | x=496 y=118 w=42 h=12 | left edge at 248 px; nearest shared grid column 268 px (delta 20 px) |
| A1 | fix-later | - | x=274 y=4 w=8 h=24 | x=548 y=8 w=16 h=48 | left edge at 274 px; nearest shared grid column 269 px (delta 5 px) |
| A1 | accept-as-legacy | - | x=288 y=4 w=11 h=24 | x=576 y=8 w=22 h=48 | left edge at 288 px; nearest shared grid column 269 px (delta 19 px) |
| A1 | fix-later | - | x=306 y=4 w=6 h=24 | x=612 y=8 w=12 h=48 | left edge at 306 px; nearest shared grid column 312 px (delta 6 px) |
| A1 | fix-later | - | x=318 y=40 w=8 h=10 | x=636 y=80 w=16 h=20 | left edge at 318 px; nearest shared grid column 313 px (delta 5 px) |
| A1 | accept-as-legacy | - | x=332 y=40 w=11 h=10 | x=664 y=80 w=22 h=20 | left edge at 332 px; nearest shared grid column 313 px (delta 19 px) |
| A1 | accept-as-legacy | - | x=447 y=4 w=28 h=24 | x=894 y=8 w=56 h=48 | left edge at 447 px; nearest shared grid column 507 px (delta 60 px) |
| A1 | accept-as-legacy | - | x=492 y=4 w=12 h=24 | x=984 y=8 w=24 h=48 | left edge at 492 px; nearest shared grid column 507 px (delta 15 px) |
| A1 | accept-as-legacy | - | x=496 y=4 w=8 h=24 | x=992 y=8 w=16 h=48 | left edge at 496 px; nearest shared grid column 507 px (delta 11 px) |
| A1 | fix-later | - | x=501 y=59 w=13 h=6 | x=1002 y=118 w=26 h=12 | left edge at 501 px; nearest shared grid column 507 px (delta 6 px) |
| A1 | accept-as-legacy | - | x=657 y=4 w=172 h=24 | x=1314 y=8 w=344 h=48 | left edge at 657 px; nearest shared grid column 513 px (delta 144 px) |
| A1 | accept-as-legacy | - | x=757 y=68 w=17 h=6 | x=1514 y=136 w=34 h=12 | left edge at 757 px; nearest shared grid column 984 px (delta 227 px) |
| A1 | accept-as-legacy | - | x=897 y=4 w=6 h=24 | x=1794 y=8 w=12 h=48 | left edge at 897 px; nearest shared grid column 984 px (delta 87 px) |
| A1 | fix-later | - | x=980 y=4 w=6 h=24 | x=1960 y=8 w=12 h=48 | left edge at 980 px; nearest shared grid column 984 px (delta 4 px) |
| A1 | fix-later | - | x=990 y=205 w=6 h=17 | x=1980 y=410 w=12 h=34 | left edge at 990 px; nearest shared grid column 984 px (delta 6 px) |
| A2 | fix-later | - | x=0 y=50 w=1000 h=9 | x=0 y=100 w=2000 h=18 | gap 9 px vs section median 6 px (delta 3 px) |
| A2 | fix-later | - | x=0 y=65 w=1000 h=3 | x=0 y=130 w=2000 h=6 | gap 3 px vs section median 6 px (delta 3 px) |
| A2 | fix-later | - | x=0 y=88 w=1000 h=1 | x=0 y=176 w=2000 h=2 | gap 1 px vs section median 6 px (delta 5 px) |
| A2 | fix-later | - | x=0 y=125 w=1000 h=11 | x=0 y=250 w=2000 h=22 | gap 11 px vs section median 6 px (delta 5 px) |
| A2 | accept-as-legacy | - | x=0 y=141 w=1000 h=18 | x=0 y=282 w=2000 h=36 | gap 18 px vs section median 6 px (delta 12 px) |
| A2 | accept-as-legacy | - | x=0 y=161 w=1000 h=15 | x=0 y=322 w=2000 h=30 | gap 15 px vs section median 6 px (delta 9 px) |
| A2 | fix-later | - | x=0 y=185 w=1000 h=13 | x=0 y=370 w=2000 h=26 | gap 13 px vs section median 6 px (delta 7 px) |
| A2 | fix-later | - | x=0 y=203 w=1000 h=2 | x=0 y=406 w=2000 h=4 | gap 2 px vs section median 6 px (delta 4 px) |
| A2 | fix-later | - | x=0 y=233 w=1000 h=12 | x=0 y=466 w=2000 h=24 | gap 12 px vs section median 6 px (delta 6 px) |
| A2 | fix-later | - | x=0 y=251 w=1000 h=1 | x=0 y=502 w=2000 h=2 | gap 1 px vs section median 6 px (delta 5 px) |
| A2 | fix-later | - | x=0 y=484 w=1000 h=2 | x=0 y=968 w=2000 h=4 | gap 2 px vs section median 6 px (delta 4 px) |
| A2 | fix-later | - | x=0 y=488 w=1000 h=2 | x=0 y=976 w=2000 h=4 | gap 2 px vs section median 6 px (delta 4 px) |

### `task-view-0.5-600-700`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| A1 | fix-later | - | x=47 y=227 w=21 h=6 | x=94 y=454 w=42 h=12 | left edge at 47 px; nearest shared grid column 50 px (delta 3 px) |
| A1 | fix-later | - | x=57 y=227 w=11 h=6 | x=114 y=454 w=22 h=12 | left edge at 57 px; nearest shared grid column 53 px (delta 4 px) |
| A1 | accept-as-legacy | - | x=90 y=4 w=14 h=24 | x=180 y=8 w=28 h=48 | left edge at 90 px; nearest shared grid column 77 px (delta 13 px) |
| A1 | accept-as-legacy | - | x=100 y=40 w=6 h=11 | x=200 y=80 w=12 h=22 | left edge at 100 px; nearest shared grid column 77 px (delta 23 px) |
| A1 | accept-as-legacy | - | x=113 y=4 w=9 h=24 | x=226 y=8 w=18 h=48 | left edge at 113 px; nearest shared grid column 123 px (delta 10 px) |
| A1 | accept-as-legacy | - | x=141 y=4 w=12 h=24 | x=282 y=8 w=24 h=48 | left edge at 141 px; nearest shared grid column 134 px (delta 7 px) |
| A1 | fix-later | - | x=185 y=40 w=11 h=11 | x=370 y=80 w=22 h=22 | left edge at 185 px; nearest shared grid column 182 px (delta 3 px) |
| A1 | accept-as-legacy | - | x=191 y=4 w=7 h=24 | x=382 y=8 w=14 h=48 | left edge at 191 px; nearest shared grid column 182 px (delta 9 px) |
| A1 | accept-as-legacy | - | x=235 y=40 w=7 h=11 | x=470 y=80 w=14 h=22 | left edge at 235 px; nearest shared grid column 226 px (delta 9 px) |
| A1 | fix-later | - | x=274 y=4 w=8 h=24 | x=548 y=8 w=16 h=48 | left edge at 274 px; nearest shared grid column 269 px (delta 5 px) |
| A1 | accept-as-legacy | - | x=288 y=4 w=11 h=24 | x=576 y=8 w=22 h=48 | left edge at 288 px; nearest shared grid column 306 px (delta 18 px) |
| A1 | fix-later | - | x=301 y=59 w=13 h=6 | x=602 y=118 w=26 h=12 | left edge at 301 px; nearest shared grid column 306 px (delta 5 px) |
| A1 | fix-later | - | x=318 y=40 w=8 h=11 | x=636 y=80 w=16 h=22 | left edge at 318 px; nearest shared grid column 313 px (delta 5 px) |
| A1 | fix-later | - | x=332 y=40 w=11 h=11 | x=664 y=80 w=22 h=22 | left edge at 332 px; nearest shared grid column 328 px (delta 4 px) |
| A1 | fix-later | - | x=334 y=682 w=6 h=16 | x=668 y=1364 w=12 h=32 | left edge at 334 px; nearest shared grid column 328 px (delta 6 px) |
| A1 | accept-as-legacy | - | x=457 y=68 w=6 h=7 | x=914 y=136 w=12 h=14 | left edge at 457 px; nearest shared grid column 584 px (delta 127 px) |
| A1 | accept-as-legacy | - | x=513 y=4 w=28 h=24 | x=1026 y=8 w=56 h=48 | left edge at 513 px; nearest shared grid column 584 px (delta 71 px) |
| A1 | accept-as-legacy | - | x=547 y=4 w=6 h=24 | x=1094 y=8 w=12 h=48 | left edge at 547 px; nearest shared grid column 584 px (delta 37 px) |
| A1 | accept-as-legacy | - | x=554 y=4 w=16 h=24 | x=1108 y=8 w=32 h=48 | left edge at 554 px; nearest shared grid column 584 px (delta 30 px) |
| A1 | fix-later | - | x=580 y=4 w=6 h=24 | x=1160 y=8 w=12 h=48 | left edge at 580 px; nearest shared grid column 584 px (delta 4 px) |
| A1 | fix-later | - | x=590 y=205 w=6 h=17 | x=1180 y=410 w=12 h=34 | left edge at 590 px; nearest shared grid column 584 px (delta 6 px) |
| A2 | fix-later | - | x=0 y=65 w=600 h=3 | x=0 y=130 w=1200 h=6 | gap 3 px vs section median 6 px (delta 3 px) |
| A2 | fix-later | - | x=0 y=125 w=600 h=11 | x=0 y=250 w=1200 h=22 | gap 11 px vs section median 6 px (delta 5 px) |
| A2 | accept-as-legacy | - | x=0 y=142 w=600 h=15 | x=0 y=284 w=1200 h=30 | gap 15 px vs section median 6 px (delta 9 px) |
| A2 | fix-later | - | x=0 y=163 w=600 h=13 | x=0 y=326 w=1200 h=26 | gap 13 px vs section median 6 px (delta 7 px) |
| A2 | fix-later | - | x=0 y=185 w=600 h=13 | x=0 y=370 w=1200 h=26 | gap 13 px vs section median 6 px (delta 7 px) |
| A2 | fix-later | - | x=0 y=204 w=600 h=1 | x=0 y=408 w=1200 h=2 | gap 1 px vs section median 6 px (delta 5 px) |
| A2 | fix-later | - | x=0 y=233 w=600 h=12 | x=0 y=466 w=1200 h=24 | gap 12 px vs section median 6 px (delta 6 px) |
| A2 | fix-later | - | x=0 y=251 w=600 h=1 | x=0 y=502 w=1200 h=2 | gap 1 px vs section median 6 px (delta 5 px) |
| A2 | fix-later | - | x=0 y=680 w=600 h=2 | x=0 y=1360 w=1200 h=4 | gap 2 px vs section median 6 px (delta 4 px) |
| T1 | fix-later | - | x=8 y=682 w=16 h=16 | x=16 y=1364 w=32 h=32 | text line height 16 px (1 component) → em ≈ 45.7 logical px; nearest ladder rung 30 px |
| G2 | fix-later | - | x=0.0 y=48.0 w=600.0 h=10.0 | x=0 y=96 w=1200 h=20 | off-ladder gap 10.0 window px (20.0 design-logical; nearest rung 16) between 'CheckBox::box' and 'Stack' along the y axis |
| G2 | fix-later | - | x=0.0 y=121.0 w=600.0 h=10.0 | x=0 y=242 w=1200 h=20 | off-ladder gap 10.0 window px (20.0 design-logical; nearest rung 16) between '30 or 1h30m' and 'Labels' along the y axis |
| G2 | fix-later | - | x=0.0 y=187.5 w=600.0 h=10.0 | x=0 y=375 w=1200 h=20 | off-ladder gap 9.5 window px (19.0 design-logical; nearest rung 16) between '0s' and 'Reminders' along the y axis |
| G2 | fix-later | - | x=0.0 y=216.5 w=600.0 h=6.0 | x=0 y=433 w=1200 h=12 | off-ladder gap 5.5 window px (11.0 design-logical; nearest rung 12) between 'ActionChip::swatch-square' and 'No reminder rules to clear' along the y axis |
| G2 | fix-later | - | x=566.0 y=0.0 w=10.0 h=700.0 | x=1132 y=0 w=20 h=1400 | off-ladder gap 10.0 window px (20.0 design-logical; nearest rung 16) between 'Today' and 'Toolbar::menu-button' along the x axis |

### `task-view-0.5-600-900`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| A1 | fix-later | - | x=47 y=227 w=21 h=6 | x=94 y=454 w=42 h=12 | left edge at 47 px; nearest shared grid column 50 px (delta 3 px) |
| A1 | fix-later | - | x=57 y=227 w=11 h=6 | x=114 y=454 w=22 h=12 | left edge at 57 px; nearest shared grid column 53 px (delta 4 px) |
| A1 | accept-as-legacy | - | x=90 y=4 w=14 h=24 | x=180 y=8 w=28 h=48 | left edge at 90 px; nearest shared grid column 77 px (delta 13 px) |
| A1 | accept-as-legacy | - | x=100 y=40 w=6 h=11 | x=200 y=80 w=12 h=22 | left edge at 100 px; nearest shared grid column 77 px (delta 23 px) |
| A1 | accept-as-legacy | - | x=113 y=4 w=9 h=24 | x=226 y=8 w=18 h=48 | left edge at 113 px; nearest shared grid column 123 px (delta 10 px) |
| A1 | accept-as-legacy | - | x=141 y=4 w=12 h=24 | x=282 y=8 w=24 h=48 | left edge at 141 px; nearest shared grid column 134 px (delta 7 px) |
| A1 | fix-later | - | x=185 y=40 w=11 h=11 | x=370 y=80 w=22 h=22 | left edge at 185 px; nearest shared grid column 182 px (delta 3 px) |
| A1 | accept-as-legacy | - | x=191 y=4 w=7 h=24 | x=382 y=8 w=14 h=48 | left edge at 191 px; nearest shared grid column 182 px (delta 9 px) |
| A1 | accept-as-legacy | - | x=235 y=40 w=7 h=11 | x=470 y=80 w=14 h=22 | left edge at 235 px; nearest shared grid column 226 px (delta 9 px) |
| A1 | fix-later | - | x=274 y=4 w=8 h=24 | x=548 y=8 w=16 h=48 | left edge at 274 px; nearest shared grid column 269 px (delta 5 px) |
| A1 | accept-as-legacy | - | x=288 y=4 w=11 h=24 | x=576 y=8 w=22 h=48 | left edge at 288 px; nearest shared grid column 306 px (delta 18 px) |
| A1 | fix-later | - | x=301 y=59 w=13 h=6 | x=602 y=118 w=26 h=12 | left edge at 301 px; nearest shared grid column 306 px (delta 5 px) |
| A1 | fix-later | - | x=318 y=40 w=8 h=11 | x=636 y=80 w=16 h=22 | left edge at 318 px; nearest shared grid column 313 px (delta 5 px) |
| A1 | fix-later | - | x=332 y=40 w=11 h=11 | x=664 y=80 w=22 h=22 | left edge at 332 px; nearest shared grid column 328 px (delta 4 px) |
| A1 | fix-later | - | x=334 y=882 w=6 h=16 | x=668 y=1764 w=12 h=32 | left edge at 334 px; nearest shared grid column 328 px (delta 6 px) |
| A1 | accept-as-legacy | - | x=457 y=68 w=6 h=7 | x=914 y=136 w=12 h=14 | left edge at 457 px; nearest shared grid column 584 px (delta 127 px) |
| A1 | accept-as-legacy | - | x=513 y=4 w=28 h=24 | x=1026 y=8 w=56 h=48 | left edge at 513 px; nearest shared grid column 584 px (delta 71 px) |
| A1 | accept-as-legacy | - | x=547 y=4 w=6 h=24 | x=1094 y=8 w=12 h=48 | left edge at 547 px; nearest shared grid column 584 px (delta 37 px) |
| A1 | accept-as-legacy | - | x=554 y=4 w=16 h=24 | x=1108 y=8 w=32 h=48 | left edge at 554 px; nearest shared grid column 584 px (delta 30 px) |
| A1 | fix-later | - | x=580 y=4 w=6 h=24 | x=1160 y=8 w=12 h=48 | left edge at 580 px; nearest shared grid column 584 px (delta 4 px) |
| A1 | fix-later | - | x=590 y=205 w=6 h=17 | x=1180 y=410 w=12 h=34 | left edge at 590 px; nearest shared grid column 584 px (delta 6 px) |
| A2 | fix-later | - | x=0 y=65 w=600 h=3 | x=0 y=130 w=1200 h=6 | gap 3 px vs section median 6 px (delta 3 px) |
| A2 | fix-later | - | x=0 y=125 w=600 h=11 | x=0 y=250 w=1200 h=22 | gap 11 px vs section median 6 px (delta 5 px) |
| A2 | accept-as-legacy | - | x=0 y=142 w=600 h=15 | x=0 y=284 w=1200 h=30 | gap 15 px vs section median 6 px (delta 9 px) |
| A2 | fix-later | - | x=0 y=163 w=600 h=13 | x=0 y=326 w=1200 h=26 | gap 13 px vs section median 6 px (delta 7 px) |
| A2 | fix-later | - | x=0 y=185 w=600 h=13 | x=0 y=370 w=1200 h=26 | gap 13 px vs section median 6 px (delta 7 px) |
| A2 | fix-later | - | x=0 y=204 w=600 h=1 | x=0 y=408 w=1200 h=2 | gap 1 px vs section median 6 px (delta 5 px) |
| A2 | fix-later | - | x=0 y=233 w=600 h=12 | x=0 y=466 w=1200 h=24 | gap 12 px vs section median 6 px (delta 6 px) |
| A2 | fix-later | - | x=0 y=251 w=600 h=1 | x=0 y=502 w=1200 h=2 | gap 1 px vs section median 6 px (delta 5 px) |
| A2 | fix-later | - | x=0 y=880 w=600 h=2 | x=0 y=1760 w=1200 h=4 | gap 2 px vs section median 6 px (delta 4 px) |
| T1 | fix-later | - | x=8 y=882 w=16 h=16 | x=16 y=1764 w=32 h=32 | text line height 16 px (1 component) → em ≈ 45.7 logical px; nearest ladder rung 30 px |
| G2 | fix-later | - | x=0.0 y=48.0 w=600.0 h=10.0 | x=0 y=96 w=1200 h=20 | off-ladder gap 10.0 window px (20.0 design-logical; nearest rung 16) between 'CheckBox::box' and 'Stack' along the y axis |
| G2 | fix-later | - | x=0.0 y=121.0 w=600.0 h=10.0 | x=0 y=242 w=1200 h=20 | off-ladder gap 10.0 window px (20.0 design-logical; nearest rung 16) between '30 or 1h30m' and 'Labels' along the y axis |
| G2 | fix-later | - | x=0.0 y=187.5 w=600.0 h=10.0 | x=0 y=375 w=1200 h=20 | off-ladder gap 9.5 window px (19.0 design-logical; nearest rung 16) between '0s' and 'Reminders' along the y axis |
| G2 | fix-later | - | x=0.0 y=216.5 w=600.0 h=6.0 | x=0 y=433 w=1200 h=12 | off-ladder gap 5.5 window px (11.0 design-logical; nearest rung 12) between 'ActionChip::swatch-square' and 'No reminder rules to clear' along the y axis |
| G2 | fix-later | - | x=566.0 y=0.0 w=10.0 h=900.0 | x=1132 y=0 w=20 h=1800 | off-ladder gap 10.0 window px (20.0 design-logical; nearest rung 16) between 'Today' and 'Toolbar::menu-button' along the x axis |

### `task-view-0.5-700`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| A1 | fix-later | - | x=47 y=227 w=21 h=6 | x=94 y=454 w=42 h=12 | left edge at 47 px; nearest shared grid column 50 px (delta 3 px) |
| A1 | fix-later | - | x=57 y=227 w=11 h=6 | x=114 y=454 w=22 h=12 | left edge at 57 px; nearest shared grid column 53 px (delta 4 px) |
| A1 | accept-as-legacy | - | x=90 y=4 w=14 h=24 | x=180 y=8 w=28 h=48 | left edge at 90 px; nearest shared grid column 77 px (delta 13 px) |
| A1 | accept-as-legacy | - | x=100 y=40 w=6 h=10 | x=200 y=80 w=12 h=20 | left edge at 100 px; nearest shared grid column 77 px (delta 23 px) |
| A1 | accept-as-legacy | - | x=113 y=4 w=9 h=24 | x=226 y=8 w=18 h=48 | left edge at 113 px; nearest shared grid column 123 px (delta 10 px) |
| A1 | accept-as-legacy | - | x=141 y=4 w=12 h=24 | x=282 y=8 w=24 h=48 | left edge at 141 px; nearest shared grid column 134 px (delta 7 px) |
| A1 | fix-later | - | x=185 y=40 w=11 h=10 | x=370 y=80 w=22 h=20 | left edge at 185 px; nearest shared grid column 182 px (delta 3 px) |
| A1 | accept-as-legacy | - | x=191 y=4 w=7 h=24 | x=382 y=8 w=14 h=48 | left edge at 191 px; nearest shared grid column 182 px (delta 9 px) |
| A1 | accept-as-legacy | - | x=207 y=4 w=6 h=24 | x=414 y=8 w=12 h=48 | left edge at 207 px; nearest shared grid column 225 px (delta 18 px) |
| A1 | accept-as-legacy | - | x=235 y=40 w=7 h=10 | x=470 y=80 w=14 h=20 | left edge at 235 px; nearest shared grid column 226 px (delta 9 px) |
| A1 | accept-as-legacy | - | x=248 y=59 w=21 h=6 | x=496 y=118 w=42 h=12 | left edge at 248 px; nearest shared grid column 268 px (delta 20 px) |
| A1 | fix-later | - | x=274 y=4 w=8 h=24 | x=548 y=8 w=16 h=48 | left edge at 274 px; nearest shared grid column 269 px (delta 5 px) |
| A1 | accept-as-legacy | - | x=288 y=4 w=11 h=24 | x=576 y=8 w=22 h=48 | left edge at 288 px; nearest shared grid column 269 px (delta 19 px) |
| A1 | fix-later | - | x=306 y=4 w=6 h=24 | x=612 y=8 w=12 h=48 | left edge at 306 px; nearest shared grid column 312 px (delta 6 px) |
| A1 | fix-later | - | x=318 y=40 w=8 h=10 | x=636 y=80 w=16 h=20 | left edge at 318 px; nearest shared grid column 313 px (delta 5 px) |
| A1 | accept-as-legacy | - | x=332 y=40 w=11 h=10 | x=664 y=80 w=22 h=20 | left edge at 332 px; nearest shared grid column 313 px (delta 19 px) |
| A1 | accept-as-legacy | - | x=447 y=4 w=28 h=24 | x=894 y=8 w=56 h=48 | left edge at 447 px; nearest shared grid column 507 px (delta 60 px) |
| A1 | accept-as-legacy | - | x=492 y=4 w=12 h=24 | x=984 y=8 w=24 h=48 | left edge at 492 px; nearest shared grid column 507 px (delta 15 px) |
| A1 | accept-as-legacy | - | x=496 y=4 w=8 h=24 | x=992 y=8 w=16 h=48 | left edge at 496 px; nearest shared grid column 507 px (delta 11 px) |
| A1 | fix-later | - | x=501 y=59 w=13 h=6 | x=1002 y=118 w=26 h=12 | left edge at 501 px; nearest shared grid column 507 px (delta 6 px) |
| A1 | accept-as-legacy | - | x=657 y=4 w=172 h=24 | x=1314 y=8 w=344 h=48 | left edge at 657 px; nearest shared grid column 513 px (delta 144 px) |
| A1 | accept-as-legacy | - | x=757 y=68 w=17 h=6 | x=1514 y=136 w=34 h=12 | left edge at 757 px; nearest shared grid column 984 px (delta 227 px) |
| A1 | accept-as-legacy | - | x=897 y=4 w=6 h=24 | x=1794 y=8 w=12 h=48 | left edge at 897 px; nearest shared grid column 984 px (delta 87 px) |
| A1 | fix-later | - | x=980 y=4 w=6 h=24 | x=1960 y=8 w=12 h=48 | left edge at 980 px; nearest shared grid column 984 px (delta 4 px) |
| A1 | fix-later | - | x=990 y=205 w=6 h=17 | x=1980 y=410 w=12 h=34 | left edge at 990 px; nearest shared grid column 984 px (delta 6 px) |
| A2 | fix-later | - | x=0 y=50 w=1000 h=9 | x=0 y=100 w=2000 h=18 | gap 9 px vs section median 6 px (delta 3 px) |
| A2 | fix-later | - | x=0 y=65 w=1000 h=3 | x=0 y=130 w=2000 h=6 | gap 3 px vs section median 6 px (delta 3 px) |
| A2 | fix-later | - | x=0 y=88 w=1000 h=1 | x=0 y=176 w=2000 h=2 | gap 1 px vs section median 6 px (delta 5 px) |
| A2 | fix-later | - | x=0 y=125 w=1000 h=11 | x=0 y=250 w=2000 h=22 | gap 11 px vs section median 6 px (delta 5 px) |
| A2 | accept-as-legacy | - | x=0 y=141 w=1000 h=18 | x=0 y=282 w=2000 h=36 | gap 18 px vs section median 6 px (delta 12 px) |
| A2 | accept-as-legacy | - | x=0 y=161 w=1000 h=15 | x=0 y=322 w=2000 h=30 | gap 15 px vs section median 6 px (delta 9 px) |
| A2 | fix-later | - | x=0 y=185 w=1000 h=13 | x=0 y=370 w=2000 h=26 | gap 13 px vs section median 6 px (delta 7 px) |
| A2 | fix-later | - | x=0 y=203 w=1000 h=2 | x=0 y=406 w=2000 h=4 | gap 2 px vs section median 6 px (delta 4 px) |
| A2 | fix-later | - | x=0 y=233 w=1000 h=12 | x=0 y=466 w=2000 h=24 | gap 12 px vs section median 6 px (delta 6 px) |
| A2 | fix-later | - | x=0 y=251 w=1000 h=1 | x=0 y=502 w=2000 h=2 | gap 1 px vs section median 6 px (delta 5 px) |
| A2 | fix-later | - | x=0 y=684 w=1000 h=2 | x=0 y=1368 w=2000 h=4 | gap 2 px vs section median 6 px (delta 4 px) |
| A2 | fix-later | - | x=0 y=688 w=1000 h=2 | x=0 y=1376 w=2000 h=4 | gap 2 px vs section median 6 px (delta 4 px) |
| G2 | fix-later | - | x=0.0 y=48.0 w=1000.0 h=10.0 | x=0 y=96 w=2000 h=20 | off-ladder gap 10.0 window px (20.0 design-logical; nearest rung 16) between 'CheckBox::box' and 'Stack' along the y axis |
| G2 | fix-later | - | x=0.0 y=121.0 w=1000.0 h=10.0 | x=0 y=242 w=2000 h=20 | off-ladder gap 10.0 window px (20.0 design-logical; nearest rung 16) between '30 or 1h30m' and 'Labels' along the y axis |
| G2 | fix-later | - | x=0.0 y=187.5 w=1000.0 h=10.0 | x=0 y=375 w=2000 h=20 | off-ladder gap 9.5 window px (19.0 design-logical; nearest rung 16) between '0s' and 'Reminders' along the y axis |
| G2 | fix-later | - | x=0.0 y=216.5 w=1000.0 h=6.0 | x=0 y=433 w=2000 h=12 | off-ladder gap 5.5 window px (11.0 design-logical; nearest rung 12) between 'ActionChip::swatch-square' and 'No reminder rules to clear' along the y axis |
| G2 | fix-later | - | x=499.75 y=0.0 w=10.0 h=700.0 | x=1000 y=0 w=20 h=1400 | off-ladder gap 10.0 window px (20.0 design-logical; nearest rung 16) between 'Today' and 'Toolbar::inbox-chip' along the x axis |
| G2 | fix-later | - | x=208.0 y=0.0 w=40.0 h=700.0 | x=416 y=0 w=80 h=1400 | off-ladder gap 39.5 window px (79.0 design-logical; nearest rung 64) between 'Custom offset, e.g. 45m' and 'Due date' along the x axis |

### `task-view-0.5-900`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| A1 | fix-later | - | x=47 y=227 w=21 h=6 | x=94 y=454 w=42 h=12 | left edge at 47 px; nearest shared grid column 50 px (delta 3 px) |
| A1 | fix-later | - | x=57 y=227 w=11 h=6 | x=114 y=454 w=22 h=12 | left edge at 57 px; nearest shared grid column 53 px (delta 4 px) |
| A1 | accept-as-legacy | - | x=90 y=4 w=14 h=24 | x=180 y=8 w=28 h=48 | left edge at 90 px; nearest shared grid column 77 px (delta 13 px) |
| A1 | accept-as-legacy | - | x=100 y=40 w=6 h=10 | x=200 y=80 w=12 h=20 | left edge at 100 px; nearest shared grid column 77 px (delta 23 px) |
| A1 | accept-as-legacy | - | x=113 y=4 w=9 h=24 | x=226 y=8 w=18 h=48 | left edge at 113 px; nearest shared grid column 123 px (delta 10 px) |
| A1 | accept-as-legacy | - | x=141 y=4 w=12 h=24 | x=282 y=8 w=24 h=48 | left edge at 141 px; nearest shared grid column 134 px (delta 7 px) |
| A1 | fix-later | - | x=185 y=40 w=11 h=10 | x=370 y=80 w=22 h=20 | left edge at 185 px; nearest shared grid column 182 px (delta 3 px) |
| A1 | accept-as-legacy | - | x=191 y=4 w=7 h=24 | x=382 y=8 w=14 h=48 | left edge at 191 px; nearest shared grid column 182 px (delta 9 px) |
| A1 | accept-as-legacy | - | x=207 y=4 w=6 h=24 | x=414 y=8 w=12 h=48 | left edge at 207 px; nearest shared grid column 225 px (delta 18 px) |
| A1 | accept-as-legacy | - | x=235 y=40 w=7 h=10 | x=470 y=80 w=14 h=20 | left edge at 235 px; nearest shared grid column 226 px (delta 9 px) |
| A1 | accept-as-legacy | - | x=248 y=59 w=21 h=6 | x=496 y=118 w=42 h=12 | left edge at 248 px; nearest shared grid column 268 px (delta 20 px) |
| A1 | fix-later | - | x=274 y=4 w=8 h=24 | x=548 y=8 w=16 h=48 | left edge at 274 px; nearest shared grid column 269 px (delta 5 px) |
| A1 | accept-as-legacy | - | x=288 y=4 w=11 h=24 | x=576 y=8 w=22 h=48 | left edge at 288 px; nearest shared grid column 269 px (delta 19 px) |
| A1 | fix-later | - | x=306 y=4 w=6 h=24 | x=612 y=8 w=12 h=48 | left edge at 306 px; nearest shared grid column 312 px (delta 6 px) |
| A1 | fix-later | - | x=318 y=40 w=8 h=10 | x=636 y=80 w=16 h=20 | left edge at 318 px; nearest shared grid column 313 px (delta 5 px) |
| A1 | accept-as-legacy | - | x=332 y=40 w=11 h=10 | x=664 y=80 w=22 h=20 | left edge at 332 px; nearest shared grid column 313 px (delta 19 px) |
| A1 | accept-as-legacy | - | x=447 y=4 w=28 h=24 | x=894 y=8 w=56 h=48 | left edge at 447 px; nearest shared grid column 507 px (delta 60 px) |
| A1 | accept-as-legacy | - | x=492 y=4 w=12 h=24 | x=984 y=8 w=24 h=48 | left edge at 492 px; nearest shared grid column 507 px (delta 15 px) |
| A1 | accept-as-legacy | - | x=496 y=4 w=8 h=24 | x=992 y=8 w=16 h=48 | left edge at 496 px; nearest shared grid column 507 px (delta 11 px) |
| A1 | fix-later | - | x=501 y=59 w=13 h=6 | x=1002 y=118 w=26 h=12 | left edge at 501 px; nearest shared grid column 507 px (delta 6 px) |
| A1 | accept-as-legacy | - | x=657 y=4 w=172 h=24 | x=1314 y=8 w=344 h=48 | left edge at 657 px; nearest shared grid column 513 px (delta 144 px) |
| A1 | accept-as-legacy | - | x=757 y=68 w=17 h=6 | x=1514 y=136 w=34 h=12 | left edge at 757 px; nearest shared grid column 984 px (delta 227 px) |
| A1 | accept-as-legacy | - | x=897 y=4 w=6 h=24 | x=1794 y=8 w=12 h=48 | left edge at 897 px; nearest shared grid column 984 px (delta 87 px) |
| A1 | fix-later | - | x=980 y=4 w=6 h=24 | x=1960 y=8 w=12 h=48 | left edge at 980 px; nearest shared grid column 984 px (delta 4 px) |
| A1 | fix-later | - | x=990 y=205 w=6 h=17 | x=1980 y=410 w=12 h=34 | left edge at 990 px; nearest shared grid column 984 px (delta 6 px) |
| A2 | fix-later | - | x=0 y=50 w=1000 h=9 | x=0 y=100 w=2000 h=18 | gap 9 px vs section median 6 px (delta 3 px) |
| A2 | fix-later | - | x=0 y=65 w=1000 h=3 | x=0 y=130 w=2000 h=6 | gap 3 px vs section median 6 px (delta 3 px) |
| A2 | fix-later | - | x=0 y=88 w=1000 h=1 | x=0 y=176 w=2000 h=2 | gap 1 px vs section median 6 px (delta 5 px) |
| A2 | fix-later | - | x=0 y=125 w=1000 h=11 | x=0 y=250 w=2000 h=22 | gap 11 px vs section median 6 px (delta 5 px) |
| A2 | accept-as-legacy | - | x=0 y=141 w=1000 h=18 | x=0 y=282 w=2000 h=36 | gap 18 px vs section median 6 px (delta 12 px) |
| A2 | accept-as-legacy | - | x=0 y=161 w=1000 h=15 | x=0 y=322 w=2000 h=30 | gap 15 px vs section median 6 px (delta 9 px) |
| A2 | fix-later | - | x=0 y=185 w=1000 h=13 | x=0 y=370 w=2000 h=26 | gap 13 px vs section median 6 px (delta 7 px) |
| A2 | fix-later | - | x=0 y=203 w=1000 h=2 | x=0 y=406 w=2000 h=4 | gap 2 px vs section median 6 px (delta 4 px) |
| A2 | fix-later | - | x=0 y=233 w=1000 h=12 | x=0 y=466 w=2000 h=24 | gap 12 px vs section median 6 px (delta 6 px) |
| A2 | fix-later | - | x=0 y=251 w=1000 h=1 | x=0 y=502 w=2000 h=2 | gap 1 px vs section median 6 px (delta 5 px) |
| A2 | fix-later | - | x=0 y=884 w=1000 h=2 | x=0 y=1768 w=2000 h=4 | gap 2 px vs section median 6 px (delta 4 px) |
| A2 | fix-later | - | x=0 y=888 w=1000 h=2 | x=0 y=1776 w=2000 h=4 | gap 2 px vs section median 6 px (delta 4 px) |
| G2 | fix-later | - | x=0.0 y=48.0 w=1000.0 h=10.0 | x=0 y=96 w=2000 h=20 | off-ladder gap 10.0 window px (20.0 design-logical; nearest rung 16) between 'CheckBox::box' and 'Stack' along the y axis |
| G2 | fix-later | - | x=0.0 y=121.0 w=1000.0 h=10.0 | x=0 y=242 w=2000 h=20 | off-ladder gap 10.0 window px (20.0 design-logical; nearest rung 16) between '30 or 1h30m' and 'Labels' along the y axis |
| G2 | fix-later | - | x=0.0 y=187.5 w=1000.0 h=10.0 | x=0 y=375 w=2000 h=20 | off-ladder gap 9.5 window px (19.0 design-logical; nearest rung 16) between '0s' and 'Reminders' along the y axis |
| G2 | fix-later | - | x=0.0 y=216.5 w=1000.0 h=6.0 | x=0 y=433 w=2000 h=12 | off-ladder gap 5.5 window px (11.0 design-logical; nearest rung 12) between 'ActionChip::swatch-square' and 'No reminder rules to clear' along the y axis |
| G2 | fix-later | - | x=499.75 y=0.0 w=10.0 h=900.0 | x=1000 y=0 w=20 h=1800 | off-ladder gap 10.0 window px (20.0 design-logical; nearest rung 16) between 'Today' and 'Toolbar::inbox-chip' along the x axis |
| G2 | fix-later | - | x=208.0 y=0.0 w=40.0 h=900.0 | x=416 y=0 w=80 h=1800 | off-ladder gap 39.5 window px (79.0 design-logical; nearest rung 64) between 'Custom offset, e.g. 45m' and 'Due date' along the x axis |

### `task-view-1.0-1500-900`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| A1 | fix-later | - | x=12 y=163 w=740 h=37 | x=12 y=163 w=740 h=37 | left edge at 12 px; nearest shared grid column 9 px (delta 3 px) |
| A1 | fix-later | - | x=16 y=881 w=15 h=15 | x=16 y=881 w=15 h=15 | left edge at 16 px; nearest shared grid column 22 px (delta 6 px) |
| A1 | accept-as-legacy | - | x=158 y=404 w=15 h=33 | x=158 y=404 w=15 h=33 | left edge at 158 px; nearest shared grid column 170 px (delta 12 px) |
| A1 | accept-as-legacy | - | x=221 y=404 w=15 h=33 | x=221 y=404 w=15 h=33 | left edge at 221 px; nearest shared grid column 234 px (delta 13 px) |
| A1 | accept-as-legacy | - | x=347 y=8 w=13 h=48 | x=347 y=8 w=13 h=48 | left edge at 347 px; nearest shared grid column 357 px (delta 10 px) |
| A1 | accept-as-legacy | - | x=388 y=79 w=60 h=21 | x=388 y=79 w=60 h=21 | left edge at 388 px; nearest shared grid column 371 px (delta 17 px) |
| A1 | accept-as-legacy | - | x=435 y=79 w=13 h=21 | x=435 y=79 w=13 h=21 | left edge at 435 px; nearest shared grid column 371 px (delta 64 px) |
| A1 | accept-as-legacy | - | x=474 y=8 w=19 h=48 | x=474 y=8 w=19 h=48 | left edge at 474 px; nearest shared grid column 371 px (delta 103 px) |
| A1 | accept-as-legacy | - | x=562 y=79 w=19 h=21 | x=562 y=79 w=19 h=21 | left edge at 562 px; nearest shared grid column 611 px (delta 49 px) |
| A2 | fix-later | - | x=0 y=56 w=1500 h=8 | x=0 y=56 w=1500 h=8 | gap 8 px vs section median 12 px (delta 4 px) |
| A2 | fix-later | - | x=0 y=100 w=1500 h=19 | x=0 y=100 w=1500 h=19 | gap 19 px vs section median 12 px (delta 7 px) |
| A2 | fix-later | - | x=0 y=129 w=1500 h=5 | x=0 y=129 w=1500 h=5 | gap 5 px vs section median 12 px (delta 7 px) |
| A2 | fix-later | - | x=0 y=146 w=1500 h=17 | x=0 y=146 w=1500 h=17 | gap 17 px vs section median 12 px (delta 5 px) |
| A2 | accept-as-legacy | - | x=0 y=245 w=1500 h=23 | x=0 y=245 w=1500 h=23 | gap 23 px vs section median 12 px (delta 11 px) |
| A2 | accept-as-legacy | - | x=0 y=277 w=1500 h=32 | x=0 y=277 w=1500 h=32 | gap 32 px vs section median 12 px (delta 20 px) |
| A2 | accept-as-legacy | - | x=0 y=321 w=1500 h=27 | x=0 y=321 w=1500 h=27 | gap 27 px vs section median 12 px (delta 15 px) |
| A2 | accept-as-legacy | - | x=0 y=365 w=1500 h=27 | x=0 y=365 w=1500 h=27 | gap 27 px vs section median 12 px (delta 15 px) |
| A2 | accept-as-legacy | - | x=0 y=402 w=1500 h=2 | x=0 y=402 w=1500 h=2 | gap 2 px vs section median 12 px (delta 10 px) |
| A2 | accept-as-legacy | - | x=0 y=457 w=1500 h=27 | x=0 y=457 w=1500 h=27 | gap 27 px vs section median 12 px (delta 15 px) |
| A2 | accept-as-legacy | - | x=0 y=494 w=1500 h=2 | x=0 y=494 w=1500 h=2 | gap 2 px vs section median 12 px (delta 10 px) |
| A2 | accept-as-legacy | - | x=0 y=869 w=1500 h=3 | x=0 y=869 w=1500 h=3 | gap 3 px vs section median 12 px (delta 9 px) |
| A2 | fix-later | - | x=0 y=877 w=1500 h=4 | x=0 y=877 w=1500 h=4 | gap 4 px vs section median 12 px (delta 8 px) |
| T1 | accept-as-legacy | - | x=164 y=23 w=9 h=4 | x=164 y=23 w=9 h=4 | text line height 4 px (2 components) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=233 y=23 w=4 h=4 | x=233 y=23 w=4 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | fix-later | - | x=335 y=23 w=73 h=17 | x=335 y=23 w=73 h=17 | text line height 17 px (6 components) → em ≈ 24.3 logical px; nearest ladder rung 20 px |
| T1 | accept-as-legacy | - | x=593 y=23 w=4 h=4 | x=593 y=23 w=4 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=252 y=79 w=10 h=4 | x=252 y=79 w=10 h=4 | text line height 4 px (2 components) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=322 y=79 w=4 h=4 | x=322 y=79 w=4 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | fix-later | - | x=423 y=79 w=73 h=17 | x=423 y=79 w=73 h=17 | text line height 17 px (6 components) → em ≈ 24.3 logical px; nearest ladder rung 20 px |
| T1 | accept-as-legacy | - | x=682 y=79 w=4 h=4 | x=682 y=79 w=4 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=20 y=83 w=4 h=6 | x=20 y=83 w=4 h=6 | text line height 6 px (1 component) → em ≈ 8.6 logical px; nearest ladder rung 11 px |
| T1 | fix-later | - | x=188 y=83 w=23 h=17 | x=188 y=83 w=23 h=17 | text line height 17 px (2 components) → em ≈ 24.3 logical px; nearest ladder rung 20 px |
| G2 | fix-later | - | x=0.0 y=96.0 w=1500.0 h=20.0 | x=0 y=96 w=1500 h=20 | off-ladder gap 20.0 window px (20.0 design-logical; nearest rung 16) between 'CheckBox::box' and 'Stack' along the y axis |
| G2 | fix-later | - | x=0.0 y=237.0 w=1500.0 h=20.0 | x=0 y=237 w=1500 h=20 | off-ladder gap 20.0 window px (20.0 design-logical; nearest rung 16) between '30 or 1h30m' and 'Labels' along the y axis |
| G2 | fix-later | - | x=0.0 y=369.5 w=1500.0 h=20.0 | x=0 y=370 w=1500 h=20 | off-ladder gap 19.5 window px (19.5 design-logical; nearest rung 16) between '0s' and 'Reminders' along the y axis |
| G2 | fix-later | - | x=0.0 y=426.5 w=1500.0 h=10.0 | x=0 y=426 w=1500 h=10 | off-ladder gap 10.5 window px (10.5 design-logical; nearest rung 12) between 'ActionChip::swatch-square' and 'No reminder rules to clear' along the y axis |
| G2 | fix-later | - | x=873.25 y=0.0 w=20.0 h=900.0 | x=873 y=0 w=20 h=900 | off-ladder gap 20.0 window px (20.0 design-logical; nearest rung 16) between 'Today' and 'Toolbar::inbox-chip' along the x axis |
| G2 | fix-later | - | x=47.0 y=0.0 w=5.0 h=900.0 | x=47 y=0 w=5 h=900 | off-ladder gap 5.0 window px (5.0 design-logical; nearest rung 4) between '5m' and 'TaskView::done-box' along the x axis |

### `task-view-1.0-600-700`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| A1 | fix-later | - | x=303 y=64 w=14 h=596 | x=303 y=64 w=14 h=596 | left edge at 303 px; nearest shared grid column 300 px (delta 3 px) |
| A1 | accept-as-legacy | - | x=326 y=64 w=12 h=596 | x=326 y=64 w=12 h=596 | left edge at 326 px; nearest shared grid column 315 px (delta 11 px) |
| A1 | accept-as-legacy | - | x=347 y=8 w=13 h=48 | x=347 y=8 w=13 h=48 | left edge at 347 px; nearest shared grid column 364 px (delta 17 px) |
| A1 | accept-as-legacy | - | x=388 y=64 w=60 h=596 | x=388 y=64 w=60 h=596 | left edge at 388 px; nearest shared grid column 364 px (delta 24 px) |
| A1 | accept-as-legacy | - | x=427 y=8 w=56 h=48 | x=427 y=8 w=56 h=48 | left edge at 427 px; nearest shared grid column 364 px (delta 63 px) |
| A1 | accept-as-legacy | - | x=435 y=64 w=13 h=596 | x=435 y=64 w=13 h=596 | left edge at 435 px; nearest shared grid column 364 px (delta 71 px) |
| A1 | accept-as-legacy | - | x=486 y=64 w=85 h=596 | x=486 y=64 w=85 h=596 | left edge at 486 px; nearest shared grid column 364 px (delta 122 px) |
| A1 | accept-as-legacy | - | x=503 y=64 w=68 h=596 | x=503 y=64 w=68 h=596 | left edge at 503 px; nearest shared grid column 364 px (delta 139 px) |
| T1 | accept-as-legacy | - | x=164 y=23 w=9 h=4 | x=164 y=23 w=9 h=4 | text line height 4 px (2 components) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=233 y=23 w=4 h=4 | x=233 y=23 w=4 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | fix-later | - | x=335 y=23 w=45 h=17 | x=335 y=23 w=45 h=17 | text line height 17 px (4 components) → em ≈ 24.3 logical px; nearest ladder rung 20 px |
| T1 | accept-as-legacy | - | x=382 y=35 w=17 h=5 | x=382 y=35 w=17 h=5 | text line height 5 px (3 components) → em ≈ 7.1 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=252 y=79 w=10 h=4 | x=252 y=79 w=10 h=4 | text line height 4 px (2 components) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=322 y=79 w=4 h=4 | x=322 y=79 w=4 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | fix-later | - | x=423 y=79 w=73 h=17 | x=423 y=79 w=73 h=17 | text line height 17 px (6 components) → em ≈ 24.3 logical px; nearest ladder rung 20 px |
| T1 | accept-as-legacy | - | x=20 y=83 w=4 h=6 | x=20 y=83 w=4 h=6 | text line height 6 px (1 component) → em ≈ 8.6 logical px; nearest ladder rung 11 px |
| T1 | fix-later | - | x=188 y=83 w=23 h=17 | x=188 y=83 w=23 h=17 | text line height 17 px (2 components) → em ≈ 24.3 logical px; nearest ladder rung 20 px |
| T1 | accept-as-legacy | - | x=517 y=91 w=11 h=5 | x=517 y=91 w=11 h=5 | text line height 5 px (2 components) → em ≈ 7.1 logical px; nearest ladder rung 11 px |
| T1 | fix-later | - | x=16 y=664 w=32 h=32 | x=16 y=664 w=32 h=32 | text line height 32 px (1 component) → em ≈ 45.7 logical px; nearest ladder rung 30 px |
| G2 | fix-later | - | x=0.0 y=96.0 w=600.0 h=20.0 | x=0 y=96 w=600 h=20 | off-ladder gap 20.0 window px (20.0 design-logical; nearest rung 16) between 'CheckBox::box' and 'Stack' along the y axis |
| G2 | fix-later | - | x=0.0 y=237.0 w=600.0 h=20.0 | x=0 y=237 w=600 h=20 | off-ladder gap 20.0 window px (20.0 design-logical; nearest rung 16) between '30 or 1h30m' and 'Labels' along the y axis |
| G2 | fix-later | - | x=0.0 y=369.5 w=600.0 h=20.0 | x=0 y=370 w=600 h=20 | off-ladder gap 19.5 window px (19.5 design-logical; nearest rung 16) between '0s' and 'Reminders' along the y axis |
| G2 | fix-later | - | x=0.0 y=426.5 w=600.0 h=10.0 | x=0 y=426 w=600 h=10 | off-ladder gap 10.5 window px (10.5 design-logical; nearest rung 12) between 'ActionChip::swatch-square' and 'No reminder rules to clear' along the y axis |
| G2 | fix-later | - | x=0.0 y=582.5 w=600.0 h=78.0 | x=0 y=582 w=600 h=78 | off-ladder gap 77.5 window px (77.5 design-logical; nearest rung 64) between '—' and 'AppWindow::status' along the y axis |
| G2 | fix-later | - | x=532.0 y=0.0 w=20.0 h=700.0 | x=532 y=0 w=20 h=700 | off-ladder gap 20.0 window px (20.0 design-logical; nearest rung 16) between 'Today' and 'Toolbar::menu-button' along the x axis |
| G2 | fix-later | - | x=47.0 y=0.0 w=5.0 h=700.0 | x=47 y=0 w=5 h=700 | off-ladder gap 5.0 window px (5.0 design-logical; nearest rung 4) between '5m' and 'TaskView::done-box' along the x axis |
| G2 | fix-later | - | x=221.5 y=0.0 w=22.0 h=700.0 | x=222 y=0 w=22 h=700 | off-ladder gap 22.5 window px (22.5 design-logical; nearest rung 24) between '—' and 'RuleList::custom-field' along the x axis |
| G2 | fix-later | - | x=380.5 y=0.0 w=82.0 h=700.0 | x=380 y=0 w=82 h=700 | off-ladder gap 82.5 window px (82.5 design-logical; nearest rung 96) between '—' and 'State' along the x axis |

### `task-view-1.0-600-900`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| A1 | fix-later | - | x=303 y=64 w=14 h=796 | x=303 y=64 w=14 h=796 | left edge at 303 px; nearest shared grid column 300 px (delta 3 px) |
| A1 | accept-as-legacy | - | x=326 y=64 w=12 h=796 | x=326 y=64 w=12 h=796 | left edge at 326 px; nearest shared grid column 315 px (delta 11 px) |
| A1 | accept-as-legacy | - | x=347 y=8 w=13 h=48 | x=347 y=8 w=13 h=48 | left edge at 347 px; nearest shared grid column 364 px (delta 17 px) |
| A1 | accept-as-legacy | - | x=388 y=64 w=60 h=796 | x=388 y=64 w=60 h=796 | left edge at 388 px; nearest shared grid column 364 px (delta 24 px) |
| A1 | accept-as-legacy | - | x=427 y=8 w=56 h=48 | x=427 y=8 w=56 h=48 | left edge at 427 px; nearest shared grid column 364 px (delta 63 px) |
| A1 | accept-as-legacy | - | x=435 y=64 w=13 h=796 | x=435 y=64 w=13 h=796 | left edge at 435 px; nearest shared grid column 364 px (delta 71 px) |
| A1 | accept-as-legacy | - | x=486 y=64 w=85 h=796 | x=486 y=64 w=85 h=796 | left edge at 486 px; nearest shared grid column 364 px (delta 122 px) |
| A1 | accept-as-legacy | - | x=503 y=64 w=68 h=796 | x=503 y=64 w=68 h=796 | left edge at 503 px; nearest shared grid column 364 px (delta 139 px) |
| T1 | accept-as-legacy | - | x=164 y=23 w=9 h=4 | x=164 y=23 w=9 h=4 | text line height 4 px (2 components) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=233 y=23 w=4 h=4 | x=233 y=23 w=4 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | fix-later | - | x=335 y=23 w=45 h=17 | x=335 y=23 w=45 h=17 | text line height 17 px (4 components) → em ≈ 24.3 logical px; nearest ladder rung 20 px |
| T1 | accept-as-legacy | - | x=382 y=35 w=17 h=5 | x=382 y=35 w=17 h=5 | text line height 5 px (3 components) → em ≈ 7.1 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=252 y=79 w=10 h=4 | x=252 y=79 w=10 h=4 | text line height 4 px (2 components) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=322 y=79 w=4 h=4 | x=322 y=79 w=4 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | fix-later | - | x=423 y=79 w=73 h=17 | x=423 y=79 w=73 h=17 | text line height 17 px (6 components) → em ≈ 24.3 logical px; nearest ladder rung 20 px |
| T1 | accept-as-legacy | - | x=20 y=83 w=4 h=6 | x=20 y=83 w=4 h=6 | text line height 6 px (1 component) → em ≈ 8.6 logical px; nearest ladder rung 11 px |
| T1 | fix-later | - | x=188 y=83 w=23 h=17 | x=188 y=83 w=23 h=17 | text line height 17 px (2 components) → em ≈ 24.3 logical px; nearest ladder rung 20 px |
| T1 | accept-as-legacy | - | x=517 y=91 w=11 h=5 | x=517 y=91 w=11 h=5 | text line height 5 px (2 components) → em ≈ 7.1 logical px; nearest ladder rung 11 px |
| T1 | fix-later | - | x=16 y=864 w=32 h=32 | x=16 y=864 w=32 h=32 | text line height 32 px (1 component) → em ≈ 45.7 logical px; nearest ladder rung 30 px |
| G2 | fix-later | - | x=0.0 y=96.0 w=600.0 h=20.0 | x=0 y=96 w=600 h=20 | off-ladder gap 20.0 window px (20.0 design-logical; nearest rung 16) between 'CheckBox::box' and 'Stack' along the y axis |
| G2 | fix-later | - | x=0.0 y=237.0 w=600.0 h=20.0 | x=0 y=237 w=600 h=20 | off-ladder gap 20.0 window px (20.0 design-logical; nearest rung 16) between '30 or 1h30m' and 'Labels' along the y axis |
| G2 | fix-later | - | x=0.0 y=369.5 w=600.0 h=20.0 | x=0 y=370 w=600 h=20 | off-ladder gap 19.5 window px (19.5 design-logical; nearest rung 16) between '0s' and 'Reminders' along the y axis |
| G2 | fix-later | - | x=0.0 y=426.5 w=600.0 h=10.0 | x=0 y=426 w=600 h=10 | off-ladder gap 10.5 window px (10.5 design-logical; nearest rung 12) between 'ActionChip::swatch-square' and 'No reminder rules to clear' along the y axis |
| G2 | fix-later | - | x=532.0 y=0.0 w=20.0 h=900.0 | x=532 y=0 w=20 h=900 | off-ladder gap 20.0 window px (20.0 design-logical; nearest rung 16) between 'Today' and 'Toolbar::menu-button' along the x axis |
| G2 | fix-later | - | x=47.0 y=0.0 w=5.0 h=900.0 | x=47 y=0 w=5 h=900 | off-ladder gap 5.0 window px (5.0 design-logical; nearest rung 4) between '5m' and 'TaskView::done-box' along the x axis |
| G2 | fix-later | - | x=221.5 y=0.0 w=22.0 h=900.0 | x=222 y=0 w=22 h=900 | off-ladder gap 22.5 window px (22.5 design-logical; nearest rung 24) between '—' and 'RuleList::custom-field' along the x axis |
| G2 | fix-later | - | x=380.5 y=0.0 w=82.0 h=900.0 | x=380 y=0 w=82 h=900 | off-ladder gap 82.5 window px (82.5 design-logical; nearest rung 96) between '—' and 'State' along the x axis |

### `task-view-1.0-700`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| A1 | fix-later | - | x=12 y=163 w=490 h=37 | x=12 y=163 w=490 h=37 | left edge at 12 px; nearest shared grid column 9 px (delta 3 px) |
| A1 | fix-later | - | x=16 y=681 w=15 h=15 | x=16 y=681 w=15 h=15 | left edge at 16 px; nearest shared grid column 22 px (delta 6 px) |
| A1 | accept-as-legacy | - | x=158 y=404 w=15 h=33 | x=158 y=404 w=15 h=33 | left edge at 158 px; nearest shared grid column 170 px (delta 12 px) |
| A1 | accept-as-legacy | - | x=221 y=404 w=15 h=33 | x=221 y=404 w=15 h=33 | left edge at 221 px; nearest shared grid column 234 px (delta 13 px) |
| A1 | accept-as-legacy | - | x=347 y=8 w=13 h=48 | x=347 y=8 w=13 h=48 | left edge at 347 px; nearest shared grid column 357 px (delta 10 px) |
| A1 | accept-as-legacy | - | x=388 y=79 w=60 h=21 | x=388 y=79 w=60 h=21 | left edge at 388 px; nearest shared grid column 364 px (delta 24 px) |
| A1 | accept-as-legacy | - | x=435 y=79 w=13 h=21 | x=435 y=79 w=13 h=21 | left edge at 435 px; nearest shared grid column 364 px (delta 71 px) |
| A1 | accept-as-legacy | - | x=474 y=8 w=19 h=48 | x=474 y=8 w=19 h=48 | left edge at 474 px; nearest shared grid column 514 px (delta 40 px) |
| A1 | accept-as-legacy | - | x=562 y=79 w=19 h=21 | x=562 y=79 w=19 h=21 | left edge at 562 px; nearest shared grid column 515 px (delta 47 px) |
| A2 | fix-later | - | x=0 y=56 w=1000 h=8 | x=0 y=56 w=1000 h=8 | gap 8 px vs section median 12 px (delta 4 px) |
| A2 | fix-later | - | x=0 y=71 w=1000 h=8 | x=0 y=71 w=1000 h=8 | gap 8 px vs section median 12 px (delta 4 px) |
| A2 | fix-later | - | x=0 y=100 w=1000 h=19 | x=0 y=100 w=1000 h=19 | gap 19 px vs section median 12 px (delta 7 px) |
| A2 | fix-later | - | x=0 y=129 w=1000 h=5 | x=0 y=129 w=1000 h=5 | gap 5 px vs section median 12 px (delta 7 px) |
| A2 | fix-later | - | x=0 y=148 w=1000 h=15 | x=0 y=148 w=1000 h=15 | gap 15 px vs section median 12 px (delta 3 px) |
| A2 | accept-as-legacy | - | x=0 y=245 w=1000 h=22 | x=0 y=245 w=1000 h=22 | gap 22 px vs section median 12 px (delta 10 px) |
| A2 | accept-as-legacy | - | x=0 y=278 w=1000 h=31 | x=0 y=278 w=1000 h=31 | gap 31 px vs section median 12 px (delta 19 px) |
| A2 | accept-as-legacy | - | x=0 y=321 w=1000 h=27 | x=0 y=321 w=1000 h=27 | gap 27 px vs section median 12 px (delta 15 px) |
| A2 | accept-as-legacy | - | x=0 y=365 w=1000 h=27 | x=0 y=365 w=1000 h=27 | gap 27 px vs section median 12 px (delta 15 px) |
| A2 | accept-as-legacy | - | x=0 y=402 w=1000 h=2 | x=0 y=402 w=1000 h=2 | gap 2 px vs section median 12 px (delta 10 px) |
| A2 | accept-as-legacy | - | x=0 y=457 w=1000 h=27 | x=0 y=457 w=1000 h=27 | gap 27 px vs section median 12 px (delta 15 px) |
| A2 | accept-as-legacy | - | x=0 y=669 w=1000 h=1 | x=0 y=669 w=1000 h=1 | gap 1 px vs section median 12 px (delta 11 px) |
| A2 | fix-later | - | x=0 y=677 w=1000 h=4 | x=0 y=677 w=1000 h=4 | gap 4 px vs section median 12 px (delta 8 px) |
| T1 | accept-as-legacy | - | x=164 y=23 w=9 h=4 | x=164 y=23 w=9 h=4 | text line height 4 px (2 components) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=233 y=23 w=4 h=4 | x=233 y=23 w=4 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | fix-later | - | x=335 y=23 w=73 h=17 | x=335 y=23 w=73 h=17 | text line height 17 px (6 components) → em ≈ 24.3 logical px; nearest ladder rung 20 px |
| T1 | accept-as-legacy | - | x=593 y=23 w=4 h=4 | x=593 y=23 w=4 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=252 y=79 w=10 h=4 | x=252 y=79 w=10 h=4 | text line height 4 px (2 components) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=322 y=79 w=4 h=4 | x=322 y=79 w=4 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | fix-later | - | x=423 y=79 w=73 h=17 | x=423 y=79 w=73 h=17 | text line height 17 px (6 components) → em ≈ 24.3 logical px; nearest ladder rung 20 px |
| T1 | accept-as-legacy | - | x=682 y=79 w=4 h=4 | x=682 y=79 w=4 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=20 y=83 w=4 h=6 | x=20 y=83 w=4 h=6 | text line height 6 px (1 component) → em ≈ 8.6 logical px; nearest ladder rung 11 px |
| T1 | fix-later | - | x=188 y=83 w=23 h=17 | x=188 y=83 w=23 h=17 | text line height 17 px (2 components) → em ≈ 24.3 logical px; nearest ladder rung 20 px |
| G2 | fix-later | - | x=0.0 y=96.0 w=1000.0 h=20.0 | x=0 y=96 w=1000 h=20 | off-ladder gap 20.0 window px (20.0 design-logical; nearest rung 16) between 'CheckBox::box' and 'Stack' along the y axis |
| G2 | fix-later | - | x=0.0 y=237.0 w=1000.0 h=20.0 | x=0 y=237 w=1000 h=20 | off-ladder gap 20.0 window px (20.0 design-logical; nearest rung 16) between '30 or 1h30m' and 'Labels' along the y axis |
| G2 | fix-later | - | x=0.0 y=369.5 w=1000.0 h=20.0 | x=0 y=370 w=1000 h=20 | off-ladder gap 19.5 window px (19.5 design-logical; nearest rung 16) between '0s' and 'Reminders' along the y axis |
| G2 | fix-later | - | x=0.0 y=426.5 w=1000.0 h=10.0 | x=0 y=426 w=1000 h=10 | off-ladder gap 10.5 window px (10.5 design-logical; nearest rung 12) between 'ActionChip::swatch-square' and 'No reminder rules to clear' along the y axis |
| G2 | fix-later | - | x=0.0 y=591.0 w=1000.0 h=86.0 | x=0 y=591 w=1000 h=86 | off-ladder gap 86.0 window px (86.0 design-logical; nearest rung 96) between '—' and 'AppWindow::status' along the y axis |
| G2 | fix-later | - | x=748.25 y=0.0 w=20.0 h=700.0 | x=748 y=0 w=20 h=700 | off-ladder gap 20.0 window px (20.0 design-logical; nearest rung 16) between 'Today' and 'Toolbar::inbox-chip' along the x axis |
| G2 | fix-later | - | x=47.0 y=0.0 w=5.0 h=700.0 | x=47 y=0 w=5 h=700 | off-ladder gap 5.0 window px (5.0 design-logical; nearest rung 4) between '5m' and 'TaskView::done-box' along the x axis |

### `task-view-1.0-900`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| A1 | fix-later | - | x=12 y=163 w=490 h=37 | x=12 y=163 w=490 h=37 | left edge at 12 px; nearest shared grid column 9 px (delta 3 px) |
| A1 | fix-later | - | x=16 y=881 w=15 h=15 | x=16 y=881 w=15 h=15 | left edge at 16 px; nearest shared grid column 22 px (delta 6 px) |
| A1 | accept-as-legacy | - | x=158 y=404 w=15 h=33 | x=158 y=404 w=15 h=33 | left edge at 158 px; nearest shared grid column 170 px (delta 12 px) |
| A1 | accept-as-legacy | - | x=221 y=404 w=15 h=33 | x=221 y=404 w=15 h=33 | left edge at 221 px; nearest shared grid column 234 px (delta 13 px) |
| A1 | accept-as-legacy | - | x=347 y=8 w=13 h=48 | x=347 y=8 w=13 h=48 | left edge at 347 px; nearest shared grid column 357 px (delta 10 px) |
| A1 | accept-as-legacy | - | x=388 y=79 w=60 h=21 | x=388 y=79 w=60 h=21 | left edge at 388 px; nearest shared grid column 364 px (delta 24 px) |
| A1 | accept-as-legacy | - | x=435 y=79 w=13 h=21 | x=435 y=79 w=13 h=21 | left edge at 435 px; nearest shared grid column 364 px (delta 71 px) |
| A1 | accept-as-legacy | - | x=474 y=8 w=19 h=48 | x=474 y=8 w=19 h=48 | left edge at 474 px; nearest shared grid column 514 px (delta 40 px) |
| A1 | accept-as-legacy | - | x=562 y=79 w=19 h=21 | x=562 y=79 w=19 h=21 | left edge at 562 px; nearest shared grid column 515 px (delta 47 px) |
| A2 | fix-later | - | x=0 y=56 w=1000 h=8 | x=0 y=56 w=1000 h=8 | gap 8 px vs section median 12 px (delta 4 px) |
| A2 | fix-later | - | x=0 y=71 w=1000 h=8 | x=0 y=71 w=1000 h=8 | gap 8 px vs section median 12 px (delta 4 px) |
| A2 | fix-later | - | x=0 y=100 w=1000 h=19 | x=0 y=100 w=1000 h=19 | gap 19 px vs section median 12 px (delta 7 px) |
| A2 | fix-later | - | x=0 y=129 w=1000 h=5 | x=0 y=129 w=1000 h=5 | gap 5 px vs section median 12 px (delta 7 px) |
| A2 | fix-later | - | x=0 y=148 w=1000 h=15 | x=0 y=148 w=1000 h=15 | gap 15 px vs section median 12 px (delta 3 px) |
| A2 | accept-as-legacy | - | x=0 y=245 w=1000 h=22 | x=0 y=245 w=1000 h=22 | gap 22 px vs section median 12 px (delta 10 px) |
| A2 | accept-as-legacy | - | x=0 y=278 w=1000 h=31 | x=0 y=278 w=1000 h=31 | gap 31 px vs section median 12 px (delta 19 px) |
| A2 | accept-as-legacy | - | x=0 y=321 w=1000 h=27 | x=0 y=321 w=1000 h=27 | gap 27 px vs section median 12 px (delta 15 px) |
| A2 | accept-as-legacy | - | x=0 y=365 w=1000 h=27 | x=0 y=365 w=1000 h=27 | gap 27 px vs section median 12 px (delta 15 px) |
| A2 | accept-as-legacy | - | x=0 y=402 w=1000 h=2 | x=0 y=402 w=1000 h=2 | gap 2 px vs section median 12 px (delta 10 px) |
| A2 | accept-as-legacy | - | x=0 y=457 w=1000 h=27 | x=0 y=457 w=1000 h=27 | gap 27 px vs section median 12 px (delta 15 px) |
| A2 | accept-as-legacy | - | x=0 y=869 w=1000 h=1 | x=0 y=869 w=1000 h=1 | gap 1 px vs section median 12 px (delta 11 px) |
| A2 | fix-later | - | x=0 y=877 w=1000 h=4 | x=0 y=877 w=1000 h=4 | gap 4 px vs section median 12 px (delta 8 px) |
| T1 | accept-as-legacy | - | x=164 y=23 w=9 h=4 | x=164 y=23 w=9 h=4 | text line height 4 px (2 components) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=233 y=23 w=4 h=4 | x=233 y=23 w=4 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | fix-later | - | x=335 y=23 w=73 h=17 | x=335 y=23 w=73 h=17 | text line height 17 px (6 components) → em ≈ 24.3 logical px; nearest ladder rung 20 px |
| T1 | accept-as-legacy | - | x=593 y=23 w=4 h=4 | x=593 y=23 w=4 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=252 y=79 w=10 h=4 | x=252 y=79 w=10 h=4 | text line height 4 px (2 components) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=322 y=79 w=4 h=4 | x=322 y=79 w=4 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | fix-later | - | x=423 y=79 w=73 h=17 | x=423 y=79 w=73 h=17 | text line height 17 px (6 components) → em ≈ 24.3 logical px; nearest ladder rung 20 px |
| T1 | accept-as-legacy | - | x=682 y=79 w=4 h=4 | x=682 y=79 w=4 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=20 y=83 w=4 h=6 | x=20 y=83 w=4 h=6 | text line height 6 px (1 component) → em ≈ 8.6 logical px; nearest ladder rung 11 px |
| T1 | fix-later | - | x=188 y=83 w=23 h=17 | x=188 y=83 w=23 h=17 | text line height 17 px (2 components) → em ≈ 24.3 logical px; nearest ladder rung 20 px |
| G2 | fix-later | - | x=0.0 y=96.0 w=1000.0 h=20.0 | x=0 y=96 w=1000 h=20 | off-ladder gap 20.0 window px (20.0 design-logical; nearest rung 16) between 'CheckBox::box' and 'Stack' along the y axis |
| G2 | fix-later | - | x=0.0 y=237.0 w=1000.0 h=20.0 | x=0 y=237 w=1000 h=20 | off-ladder gap 20.0 window px (20.0 design-logical; nearest rung 16) between '30 or 1h30m' and 'Labels' along the y axis |
| G2 | fix-later | - | x=0.0 y=369.5 w=1000.0 h=20.0 | x=0 y=370 w=1000 h=20 | off-ladder gap 19.5 window px (19.5 design-logical; nearest rung 16) between '0s' and 'Reminders' along the y axis |
| G2 | fix-later | - | x=0.0 y=426.5 w=1000.0 h=10.0 | x=0 y=426 w=1000 h=10 | off-ladder gap 10.5 window px (10.5 design-logical; nearest rung 12) between 'ActionChip::swatch-square' and 'No reminder rules to clear' along the y axis |
| G2 | fix-later | - | x=748.25 y=0.0 w=20.0 h=900.0 | x=748 y=0 w=20 h=900 | off-ladder gap 20.0 window px (20.0 design-logical; nearest rung 16) between 'Today' and 'Toolbar::inbox-chip' along the x axis |
| G2 | fix-later | - | x=47.0 y=0.0 w=5.0 h=900.0 | x=47 y=0 w=5 h=900 | off-ladder gap 5.0 window px (5.0 design-logical; nearest rung 4) between '5m' and 'TaskView::done-box' along the x axis |

### `task-view-1.5-1500-900`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| A1 | accept-as-legacy | - | x=332 y=606 w=22 h=50 | x=221 y=404 w=15 h=33 | left edge at 332 px; nearest shared grid column 350 px (delta 18 px) |
| A1 | accept-as-legacy | - | x=711 y=12 w=28 h=72 | x=474 y=8 w=19 h=48 | left edge at 711 px; nearest shared grid column 546 px (delta 165 px) |
| A1 | accept-as-legacy | - | x=771 y=262 w=717 h=38 | x=514 y=175 w=478 h=25 | left edge at 771 px; nearest shared grid column 917 px (delta 146 px) |
| A1 | accept-as-legacy | - | x=843 y=119 w=28 h=31 | x=562 y=79 w=19 h=21 | left edge at 843 px; nearest shared grid column 917 px (delta 74 px) |
| A2 | accept-as-legacy | - | x=0 y=150 w=1500 h=27 | x=0 y=100 w=1000 h=18 | gap 27 px vs section median 15 px (delta 12 px) |
| A2 | fix-later | - | x=0 y=192 w=1500 h=8 | x=0 y=128 w=1000 h=5 | gap 8 px vs section median 15 px (delta 7 px) |
| A2 | fix-later | - | x=0 y=221 w=1500 h=23 | x=0 y=147 w=1000 h=15 | gap 23 px vs section median 15 px (delta 8 px) |
| A2 | accept-as-legacy | - | x=0 y=261 w=1500 h=1 | x=0 y=174 w=1000 h=1 | gap 1 px vs section median 15 px (delta 14 px) |
| A2 | accept-as-legacy | - | x=0 y=368 w=1500 h=33 | x=0 y=245 w=1000 h=22 | gap 33 px vs section median 15 px (delta 18 px) |
| A2 | accept-as-legacy | - | x=0 y=418 w=1500 h=46 | x=0 y=279 w=1000 h=31 | gap 46 px vs section median 15 px (delta 31 px) |
| A2 | accept-as-legacy | - | x=0 y=482 w=1500 h=40 | x=0 y=321 w=1000 h=27 | gap 40 px vs section median 15 px (delta 25 px) |
| A2 | accept-as-legacy | - | x=0 y=550 w=1500 h=37 | x=0 y=367 w=1000 h=25 | gap 37 px vs section median 15 px (delta 22 px) |
| A2 | accept-as-legacy | - | x=0 y=602 w=1500 h=4 | x=0 y=401 w=1000 h=3 | gap 4 px vs section median 15 px (delta 11 px) |
| A2 | accept-as-legacy | - | x=0 y=688 w=1500 h=37 | x=0 y=459 w=1000 h=25 | gap 37 px vs section median 15 px (delta 22 px) |
| A2 | accept-as-legacy | - | x=0 y=743 w=1500 h=1 | x=0 y=495 w=1000 h=1 | gap 1 px vs section median 15 px (delta 14 px) |
| A2 | accept-as-legacy | - | x=0 y=854 w=1500 h=1 | x=0 y=569 w=1000 h=1 | gap 1 px vs section median 15 px (delta 14 px) |
| A2 | accept-as-legacy | - | x=0 y=866 w=1500 h=6 | x=0 y=577 w=1000 h=4 | gap 6 px vs section median 15 px (delta 9 px) |
| T1 | accept-as-legacy | - | x=246 y=36 w=14 h=5 | x=164 y=24 w=9 h=3 | text line height 5 px (2 components) → em ≈ 4.8 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=350 y=36 w=6 h=5 | x=233 y=24 w=4 h=3 | text line height 5 px (1 component) → em ≈ 4.8 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=890 y=36 w=6 h=5 | x=593 y=24 w=4 h=3 | text line height 5 px (1 component) → em ≈ 4.8 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=378 y=119 w=14 h=6 | x=252 y=79 w=9 h=4 | text line height 6 px (2 components) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=482 y=119 w=6 h=6 | x=321 y=79 w=4 h=4 | text line height 6 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=1022 y=119 w=6 h=6 | x=681 y=79 w=4 h=4 | text line height 6 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=91 y=336 w=3 h=3 | x=61 y=224 w=2 h=2 | text line height 3 px (1 component) → em ≈ 2.9 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=50 y=587 w=3 h=3 | x=33 y=391 w=2 h=2 | text line height 3 px (1 component) → em ≈ 2.9 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=75 y=673 w=3 h=3 | x=50 y=449 w=2 h=2 | text line height 3 px (1 component) → em ≈ 2.9 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=63 y=725 w=3 h=3 | x=42 y=483 w=2 h=2 | text line height 3 px (1 component) → em ≈ 2.9 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=84 y=725 w=3 h=3 | x=56 y=483 w=2 h=2 | text line height 3 px (1 component) → em ≈ 2.9 logical px; nearest ladder rung 11 px |
| G2 | fix-later | - | x=0.0 y=144.0 w=1500.0 h=30.0 | x=0 y=96 w=1000 h=20 | off-ladder gap 30.0 window px (20.0 design-logical; nearest rung 16) between 'CheckBox::box' and 'Stack' along the y axis |
| G2 | fix-later | - | x=0.0 y=356.0 w=1500.0 h=30.0 | x=0 y=237 w=1000 h=20 | off-ladder gap 30.0 window px (20.0 design-logical; nearest rung 16) between '30 or 1h30m' and 'Labels' along the y axis |
| G2 | fix-later | - | x=0.0 y=554.5 w=1500.0 h=30.0 | x=0 y=370 w=1000 h=20 | off-ladder gap 29.5 window px (19.7 design-logical; nearest rung 16) between '0s' and 'Reminders' along the y axis |
| G2 | fix-later | - | x=0.0 y=640.0 w=1500.0 h=16.0 | x=0 y=427 w=1000 h=11 | off-ladder gap 16.0 window px (10.7 design-logical; nearest rung 12) between 'ActionChip::swatch-square' and 'No reminder rules to clear' along the y axis |
| G2 | fix-later | - | x=0.0 y=812.0 w=1500.0 h=54.0 | x=0 y=541 w=1000 h=36 | off-ladder gap 54.0 window px (36.0 design-logical; nearest rung 32) between '—' and 'AppWindow::status' along the y axis |
| G2 | fix-later | - | x=1122.0 y=0.0 w=30.0 h=900.0 | x=748 y=0 w=20 h=600 | off-ladder gap 30.0 window px (20.0 design-logical; nearest rung 16) between 'Today' and 'Toolbar::inbox-chip' along the x axis |
| G2 | fix-later | - | x=71.0 y=0.0 w=7.0 h=900.0 | x=47 y=0 w=5 h=600 | off-ladder gap 7.0 window px (4.7 design-logical; nearest rung 4) between '5m' and 'TaskView::done-box' along the x axis |

### `task-view-1.5-500`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| A1 | accept-as-legacy | - | x=263 y=96 w=34 h=370 | x=175 y=64 w=23 h=247 | left edge at 263 px; nearest shared grid column 255 px (delta 8 px) |
| A1 | accept-as-legacy | - | x=658 y=12 w=83 h=72 | x=439 y=8 w=55 h=48 | left edge at 658 px; nearest shared grid column 546 px (delta 112 px) |
| A1 | accept-as-legacy | - | x=786 y=96 w=35 h=370 | x=524 y=64 w=23 h=247 | left edge at 786 px; nearest shared grid column 546 px (delta 240 px) |
| A1 | accept-as-legacy | - | x=843 y=96 w=28 h=370 | x=562 y=64 w=19 h=247 | left edge at 843 px; nearest shared grid column 546 px (delta 297 px) |
| T1 | accept-as-legacy | - | x=899 y=27 w=13 h=3 | x=599 y=18 w=9 h=2 | text line height 3 px (3 components) → em ≈ 2.9 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=246 y=36 w=14 h=5 | x=164 y=24 w=9 h=3 | text line height 5 px (2 components) → em ≈ 4.8 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=350 y=36 w=6 h=5 | x=233 y=24 w=4 h=3 | text line height 5 px (1 component) → em ≈ 4.8 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=598 y=54 w=26 h=6 | x=399 y=36 w=17 h=4 | text line height 6 px (3 components) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=378 y=119 w=14 h=6 | x=252 y=79 w=9 h=4 | text line height 6 px (2 components) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=482 y=119 w=6 h=6 | x=321 y=79 w=4 h=4 | text line height 6 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=881 y=138 w=27 h=6 | x=587 y=92 w=18 h=4 | text line height 6 px (3 components) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=91 y=336 w=3 h=3 | x=61 y=224 w=2 h=2 | text line height 3 px (1 component) → em ≈ 2.9 logical px; nearest ladder rung 11 px |

### `task-view-1.5-900`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| A1 | accept-as-legacy | - | x=658 y=12 w=83 h=72 | x=439 y=8 w=55 h=48 | left edge at 658 px; nearest shared grid column 546 px (delta 112 px) |
| A1 | accept-as-legacy | - | x=786 y=96 w=35 h=770 | x=524 y=64 w=23 h=513 | left edge at 786 px; nearest shared grid column 546 px (delta 240 px) |
| A1 | accept-as-legacy | - | x=843 y=96 w=28 h=770 | x=562 y=64 w=19 h=513 | left edge at 843 px; nearest shared grid column 546 px (delta 297 px) |
| T1 | accept-as-legacy | - | x=899 y=27 w=13 h=3 | x=599 y=18 w=9 h=2 | text line height 3 px (3 components) → em ≈ 2.9 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=246 y=36 w=14 h=5 | x=164 y=24 w=9 h=3 | text line height 5 px (2 components) → em ≈ 4.8 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=350 y=36 w=6 h=5 | x=233 y=24 w=4 h=3 | text line height 5 px (1 component) → em ≈ 4.8 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=598 y=54 w=26 h=6 | x=399 y=36 w=17 h=4 | text line height 6 px (3 components) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=378 y=119 w=14 h=6 | x=252 y=79 w=9 h=4 | text line height 6 px (2 components) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=482 y=119 w=6 h=6 | x=321 y=79 w=4 h=4 | text line height 6 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=881 y=138 w=27 h=6 | x=587 y=92 w=18 h=4 | text line height 6 px (3 components) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=91 y=336 w=3 h=3 | x=61 y=224 w=2 h=2 | text line height 3 px (1 component) → em ≈ 2.9 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=50 y=587 w=3 h=3 | x=33 y=391 w=2 h=2 | text line height 3 px (1 component) → em ≈ 2.9 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=75 y=673 w=3 h=3 | x=50 y=449 w=2 h=2 | text line height 3 px (1 component) → em ≈ 2.9 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=63 y=725 w=3 h=3 | x=42 y=483 w=2 h=2 | text line height 3 px (1 component) → em ≈ 2.9 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=84 y=725 w=3 h=3 | x=56 y=483 w=2 h=2 | text line height 3 px (1 component) → em ≈ 2.9 logical px; nearest ladder rung 11 px |
| G2 | fix-later | - | x=0.0 y=144.0 w=1000.0 h=30.0 | x=0 y=96 w=667 h=20 | off-ladder gap 30.0 window px (20.0 design-logical; nearest rung 16) between 'CheckBox::box' and 'Stack' along the y axis |
| G2 | fix-later | - | x=0.0 y=356.0 w=1000.0 h=30.0 | x=0 y=237 w=667 h=20 | off-ladder gap 30.0 window px (20.0 design-logical; nearest rung 16) between '30 or 1h30m' and 'Labels' along the y axis |
| G2 | fix-later | - | x=0.0 y=554.5 w=1000.0 h=30.0 | x=0 y=370 w=667 h=20 | off-ladder gap 29.5 window px (19.7 design-logical; nearest rung 16) between '0s' and 'Reminders' along the y axis |
| G2 | fix-later | - | x=0.0 y=640.0 w=1000.0 h=16.0 | x=0 y=427 w=667 h=11 | off-ladder gap 16.0 window px (10.7 design-logical; nearest rung 12) between 'ActionChip::swatch-square' and 'No reminder rules to clear' along the y axis |
| G2 | fix-later | - | x=0.0 y=812.0 w=1000.0 h=54.0 | x=0 y=541 w=667 h=36 | off-ladder gap 54.0 window px (36.0 design-logical; nearest rung 32) between '—' and 'AppWindow::status' along the y axis |
| G2 | fix-later | - | x=814.0 y=0.0 w=30.0 h=900.0 | x=543 y=0 w=20 h=600 | off-ladder gap 30.0 window px (20.0 design-logical; nearest rung 16) between 'Today' and 'Toolbar::inbox-chip' along the x axis |
| G2 | fix-later | - | x=914.0 y=0.0 w=14.0 h=900.0 | x=609 y=0 w=9 h=600 | off-ladder gap 14.0 window px (9.3 design-logical; nearest rung 8) between 'task-1 · 12m' and 'Toolbar::menu-button' along the x axis |
| G2 | fix-later | - | x=71.0 y=0.0 w=7.0 h=900.0 | x=47 y=0 w=5 h=600 | off-ladder gap 7.0 window px (4.7 design-logical; nearest rung 4) between '5m' and 'TaskView::done-box' along the x axis |
| G2 | fix-later | - | x=342.0 y=0.0 w=16.0 h=900.0 | x=228 y=0 w=11 h=600 | off-ladder gap 16.0 window px (10.7 design-logical; nearest rung 12) between '24h' and '—' along the x axis |
| G2 | fix-later | - | x=633.0 y=0.0 w=136.0 h=900.0 | x=422 y=0 w=91 h=600 | off-ladder gap 136.0 window px (90.7 design-logical; nearest rung 96) between '—' and 'State' along the x axis |

### `task-view-2.0-1500-900`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| A1 | accept-as-legacy | - | x=114 y=16 w=57 h=96 | x=57 y=8 w=28 h=48 | left edge at 114 px; nearest shared grid column 126 px (delta 12 px) |
| A1 | accept-as-legacy | - | x=290 y=128 w=55 h=726 | x=145 y=64 w=28 h=363 | left edge at 290 px; nearest shared grid column 339 px (delta 49 px) |
| A1 | fix-later | - | x=367 y=128 w=55 h=726 | x=184 y=64 w=28 h=363 | left edge at 367 px; nearest shared grid column 361 px (delta 6 px) |
| A1 | accept-as-legacy | - | x=376 y=128 w=46 h=726 | x=188 y=64 w=23 h=363 | left edge at 376 px; nearest shared grid column 361 px (delta 15 px) |
| A1 | accept-as-legacy | - | x=486 y=128 w=25 h=726 | x=243 y=64 w=12 h=363 | left edge at 486 px; nearest shared grid column 468 px (delta 18 px) |
| A1 | accept-as-legacy | - | x=552 y=16 w=44 h=96 | x=276 y=8 w=22 h=48 | left edge at 552 px; nearest shared grid column 538 px (delta 14 px) |
| A1 | accept-as-legacy | - | x=835 y=128 w=61 h=726 | x=418 y=64 w=30 h=363 | left edge at 835 px; nearest shared grid column 780 px (delta 55 px) |
| A1 | accept-as-legacy | - | x=871 y=128 w=25 h=726 | x=436 y=64 w=12 h=363 | left edge at 871 px; nearest shared grid column 780 px (delta 91 px) |
| A1 | accept-as-legacy | - | x=949 y=16 w=206 h=96 | x=474 y=8 w=103 h=48 | left edge at 949 px; nearest shared grid column 780 px (delta 169 px) |
| A1 | accept-as-legacy | - | x=1044 y=16 w=111 h=96 | x=522 y=8 w=56 h=48 | left edge at 1044 px; nearest shared grid column 1174 px (delta 130 px) |
| A1 | accept-as-legacy | - | x=1125 y=128 w=36 h=726 | x=562 y=64 w=18 h=363 | left edge at 1125 px; nearest shared grid column 1174 px (delta 49 px) |
| T1 | accept-as-legacy | - | x=1365 y=37 w=18 h=4 | x=682 y=18 w=9 h=2 | text line height 4 px (3 components) → em ≈ 2.9 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=328 y=48 w=18 h=7 | x=164 y=24 w=9 h=4 | text line height 7 px (2 components) → em ≈ 5.0 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=467 y=48 w=8 h=7 | x=234 y=24 w=4 h=4 | text line height 7 px (1 component) → em ≈ 5.0 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=504 y=160 w=18 h=7 | x=252 y=80 w=9 h=4 | text line height 7 px (2 components) → em ≈ 5.0 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=643 y=160 w=7 h=7 | x=322 y=80 w=4 h=4 | text line height 7 px (1 component) → em ≈ 5.0 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=1330 y=184 w=35 h=8 | x=665 y=92 w=18 h=4 | text line height 8 px (3 components) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=540 y=278 w=15 h=3 | x=270 y=139 w=8 h=2 | text line height 3 px (1 component) → em ≈ 2.1 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=933 y=278 w=15 h=3 | x=466 y=139 w=8 h=2 | text line height 3 px (1 component) → em ≈ 2.1 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=121 y=447 w=4 h=4 | x=60 y=224 w=2 h=2 | text line height 4 px (1 component) → em ≈ 2.9 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=67 y=782 w=4 h=4 | x=34 y=391 w=2 h=2 | text line height 4 px (1 component) → em ≈ 2.9 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=195 y=839 w=3 h=4 | x=98 y=420 w=2 h=2 | text line height 4 px (1 component) → em ≈ 2.9 logical px; nearest ladder rung 11 px |
| G2 | fix-later | - | x=0.0 y=192.0 w=1500.0 h=40.0 | x=0 y=96 w=750 h=20 | off-ladder gap 40.0 window px (20.0 design-logical; nearest rung 16) between 'CheckBox::box' and 'Stack' along the y axis |
| G2 | fix-later | - | x=0.0 y=474.0 w=1500.0 h=40.0 | x=0 y=237 w=750 h=20 | off-ladder gap 40.0 window px (20.0 design-logical; nearest rung 16) between '30 or 1h30m' and 'Labels' along the y axis |
| G2 | fix-later | - | x=0.0 y=738.5 w=1500.0 h=40.0 | x=0 y=369 w=750 h=20 | off-ladder gap 39.5 window px (19.8 design-logical; nearest rung 16) between '0s' and 'Reminders' along the y axis |
| G2 | fix-later | - | x=0.0 y=853.0 w=1500.0 h=1.0 | x=0 y=426 w=750 h=0 | off-ladder gap 1.0 window px (0.5 design-logical; nearest rung 4) between 'ActionChip::swatch-square' and 'AppWindow::status' along the y axis |
| G2 | fix-later | - | x=1252.0 y=0.0 w=40.0 h=900.0 | x=626 y=0 w=20 h=450 | off-ladder gap 40.0 window px (20.0 design-logical; nearest rung 16) between 'Today' and 'Toolbar::inbox-chip' along the x axis |
| G2 | fix-later | - | x=1385.0 y=0.0 w=19.0 h=900.0 | x=692 y=0 w=10 h=450 | off-ladder gap 19.0 window px (9.5 design-logical; nearest rung 8) between 'task-1 · 12m' and 'Toolbar::menu-button' along the x axis |
| G3 | fix-later | - | x=16.0 y=778.0 w=1468.0 h=122.0 | x=8 y=389 w=734 h=61 | 'TaskView::rule-list' rect overflows the window — bottom by 38.0 window px (19.0 design-logical) |

### `task-view-2.0-900`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| A1 | accept-as-legacy | - | x=114 y=16 w=57 h=96 | x=57 y=8 w=28 h=48 | left edge at 114 px; nearest shared grid column 126 px (delta 12 px) |
| A1 | accept-as-legacy | - | x=376 y=128 w=46 h=726 | x=188 y=64 w=23 h=363 | left edge at 376 px; nearest shared grid column 361 px (delta 15 px) |
| A1 | accept-as-legacy | - | x=486 y=128 w=25 h=726 | x=243 y=64 w=12 h=363 | left edge at 486 px; nearest shared grid column 468 px (delta 18 px) |
| A1 | accept-as-legacy | - | x=728 y=128 w=44 h=726 | x=364 y=64 w=22 h=363 | left edge at 728 px; nearest shared grid column 544 px (delta 184 px) |
| A1 | accept-as-legacy | - | x=799 y=128 w=46 h=726 | x=400 y=64 w=23 h=363 | left edge at 799 px; nearest shared grid column 544 px (delta 255 px) |
| A1 | accept-as-legacy | - | x=814 y=128 w=31 h=726 | x=407 y=64 w=16 h=363 | left edge at 814 px; nearest shared grid column 544 px (delta 270 px) |
| T1 | accept-as-legacy | - | x=865 y=37 w=18 h=4 | x=432 y=18 w=9 h=2 | text line height 4 px (3 components) → em ≈ 2.9 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=328 y=48 w=18 h=7 | x=164 y=24 w=9 h=4 | text line height 7 px (2 components) → em ≈ 5.0 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=467 y=48 w=8 h=7 | x=234 y=24 w=4 h=4 | text line height 7 px (1 component) → em ≈ 5.0 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=479 y=72 w=34 h=8 | x=240 y=36 w=17 h=4 | text line height 8 px (3 components) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=504 y=160 w=18 h=7 | x=252 y=80 w=9 h=4 | text line height 7 px (2 components) → em ≈ 5.0 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=643 y=160 w=7 h=7 | x=322 y=80 w=4 h=4 | text line height 7 px (1 component) → em ≈ 5.0 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=825 y=184 w=34 h=8 | x=412 y=92 w=17 h=4 | text line height 8 px (3 components) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=353 y=278 w=15 h=3 | x=176 y=139 w=8 h=2 | text line height 3 px (1 component) → em ≈ 2.1 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=620 y=278 w=15 h=3 | x=310 y=139 w=8 h=2 | text line height 3 px (1 component) → em ≈ 2.1 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=121 y=447 w=4 h=4 | x=60 y=224 w=2 h=2 | text line height 4 px (1 component) → em ≈ 2.9 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=67 y=782 w=4 h=4 | x=34 y=391 w=2 h=2 | text line height 4 px (1 component) → em ≈ 2.9 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=195 y=839 w=3 h=4 | x=98 y=420 w=2 h=2 | text line height 4 px (1 component) → em ≈ 2.9 logical px; nearest ladder rung 11 px |
| G2 | fix-later | - | x=0.0 y=192.0 w=1000.0 h=40.0 | x=0 y=96 w=500 h=20 | off-ladder gap 40.0 window px (20.0 design-logical; nearest rung 16) between 'CheckBox::box' and 'Stack' along the y axis |
| G2 | fix-later | - | x=0.0 y=474.0 w=1000.0 h=40.0 | x=0 y=237 w=500 h=20 | off-ladder gap 40.0 window px (20.0 design-logical; nearest rung 16) between '30 or 1h30m' and 'Labels' along the y axis |
| G2 | fix-later | - | x=0.0 y=738.5 w=1000.0 h=40.0 | x=0 y=369 w=500 h=20 | off-ladder gap 39.5 window px (19.8 design-logical; nearest rung 16) between '0s' and 'Reminders' along the y axis |
| G2 | fix-later | - | x=0.0 y=853.0 w=1000.0 h=1.0 | x=0 y=426 w=500 h=0 | off-ladder gap 1.0 window px (0.5 design-logical; nearest rung 4) between 'ActionChip::swatch-square' and 'AppWindow::status' along the y axis |
| G2 | fix-later | - | x=752.0 y=0.0 w=40.0 h=900.0 | x=376 y=0 w=20 h=450 | off-ladder gap 40.0 window px (20.0 design-logical; nearest rung 16) between 'Today' and 'Toolbar::inbox-chip' along the x axis |
| G2 | fix-later | - | x=885.0 y=0.0 w=19.0 h=900.0 | x=442 y=0 w=10 h=450 | off-ladder gap 19.0 window px (9.5 design-logical; nearest rung 8) between 'task-1 · 12m' and 'Toolbar::menu-button' along the x axis |
| G2 | fix-later | - | x=635.25 y=0.0 w=140.0 h=900.0 | x=318 y=0 w=70 h=450 | off-ladder gap 140.2 window px (70.1 design-logical; nearest rung 64) between '—' and 'State' along the x axis |
| G3 | fix-later | - | x=16.0 y=778.0 w=968.0 h=122.0 | x=8 y=389 w=484 h=61 | 'TaskView::rule-list' rect overflows the window — bottom by 38.0 window px (19.0 design-logical) |

### `task-view-3.0-500`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| A1 | accept-as-legacy | - | x=102 y=192 w=84 h=240 | x=34 y=64 w=28 h=80 | left edge at 102 px; nearest shared grid column 511 px (delta 409 px) |
| A1 | accept-as-legacy | - | x=171 y=24 w=311 h=144 | x=57 y=8 w=104 h=48 | left edge at 171 px; nearest shared grid column 511 px (delta 340 px) |
| A1 | accept-as-legacy | - | x=239 y=192 w=104 h=240 | x=80 y=64 w=35 h=80 | left edge at 239 px; nearest shared grid column 511 px (delta 272 px) |
| A1 | accept-as-legacy | - | x=316 y=24 w=166 h=144 | x=105 y=8 w=55 h=48 | left edge at 316 px; nearest shared grid column 511 px (delta 195 px) |
| A1 | accept-as-legacy | - | x=435 y=192 w=85 h=240 | x=145 y=64 w=28 h=80 | left edge at 435 px; nearest shared grid column 511 px (delta 76 px) |
| T1 | accept-as-legacy | - | x=798 y=54 w=27 h=6 | x=266 y=18 w=9 h=2 | text line height 6 px (3 components) → em ≈ 2.9 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=884 y=54 w=28 h=3 | x=295 y=18 w=9 h=1 | text line height 3 px (1 component) → em ≈ 1.4 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=884 y=64 w=28 h=4 | x=295 y=21 w=9 h=1 | text line height 4 px (1 component) → em ≈ 1.9 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=884 y=75 w=28 h=3 | x=295 y=25 w=9 h=1 | text line height 3 px (1 component) → em ≈ 1.4 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=342 y=417 w=22 h=4 | x=114 y=139 w=7 h=1 | text line height 4 px (1 component) → em ≈ 1.9 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=618 y=417 w=22 h=4 | x=206 y=139 w=7 h=1 | text line height 4 px (1 component) → em ≈ 1.9 logical px; nearest ladder rung 11 px |

### `task-view-3.0-900`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| A1 | accept-as-legacy | - | x=50 y=192 w=56 h=640 | x=17 y=64 w=19 h=213 | left edge at 50 px; nearest shared grid column 27 px (delta 23 px) |
| A1 | accept-as-legacy | - | x=61 y=192 w=45 h=640 | x=20 y=64 w=15 h=213 | left edge at 61 px; nearest shared grid column 27 px (delta 34 px) |
| A1 | accept-as-legacy | - | x=68 y=192 w=38 h=640 | x=23 y=64 w=13 h=213 | left edge at 68 px; nearest shared grid column 27 px (delta 41 px) |
| A1 | accept-as-legacy | - | x=171 y=24 w=311 h=144 | x=57 y=8 w=104 h=48 | left edge at 171 px; nearest shared grid column 27 px (delta 144 px) |
| A1 | accept-as-legacy | - | x=239 y=192 w=104 h=640 | x=80 y=64 w=35 h=213 | left edge at 239 px; nearest shared grid column 27 px (delta 212 px) |
| A1 | accept-as-legacy | - | x=297 y=192 w=46 h=640 | x=99 y=64 w=15 h=213 | left edge at 297 px; nearest shared grid column 511 px (delta 214 px) |
| A1 | accept-as-legacy | - | x=316 y=24 w=166 h=144 | x=105 y=8 w=55 h=48 | left edge at 316 px; nearest shared grid column 511 px (delta 195 px) |
| A1 | accept-as-legacy | - | x=435 y=192 w=72 h=640 | x=145 y=64 w=24 h=213 | left edge at 435 px; nearest shared grid column 511 px (delta 76 px) |
| A1 | accept-as-legacy | - | x=823 y=192 w=153 h=640 | x=274 y=64 w=51 h=213 | left edge at 823 px; nearest shared grid column 545 px (delta 278 px) |
| A1 | accept-as-legacy | - | x=910 y=192 w=66 h=640 | x=303 y=64 w=22 h=213 | left edge at 910 px; nearest shared grid column 545 px (delta 365 px) |
| T1 | accept-as-legacy | - | x=798 y=54 w=27 h=6 | x=266 y=18 w=9 h=2 | text line height 6 px (3 components) → em ≈ 2.9 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=884 y=54 w=28 h=3 | x=295 y=18 w=9 h=1 | text line height 3 px (1 component) → em ≈ 1.4 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=884 y=64 w=28 h=4 | x=295 y=21 w=9 h=1 | text line height 4 px (1 component) → em ≈ 1.9 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=884 y=75 w=28 h=3 | x=295 y=25 w=9 h=1 | text line height 3 px (1 component) → em ≈ 1.4 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=342 y=417 w=22 h=4 | x=114 y=139 w=7 h=1 | text line height 4 px (1 component) → em ≈ 1.9 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=618 y=417 w=22 h=4 | x=206 y=139 w=7 h=1 | text line height 4 px (1 component) → em ≈ 1.9 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=182 y=670 w=5 h=4 | x=61 y=223 w=2 h=1 | text line height 4 px (1 component) → em ≈ 1.9 logical px; nearest ladder rung 11 px |

### `task-view-focus-cell-1.0-900`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| A1 | fix-later | - | x=12 y=164 w=490 h=36 | x=12 y=164 w=490 h=36 | left edge at 12 px; nearest shared grid column 9 px (delta 3 px) |
| A1 | fix-later | - | x=16 y=881 w=15 h=15 | x=16 y=881 w=15 h=15 | left edge at 16 px; nearest shared grid column 22 px (delta 6 px) |
| A1 | accept-as-legacy | - | x=158 y=404 w=15 h=33 | x=158 y=404 w=15 h=33 | left edge at 158 px; nearest shared grid column 170 px (delta 12 px) |
| A1 | accept-as-legacy | - | x=221 y=404 w=15 h=33 | x=221 y=404 w=15 h=33 | left edge at 221 px; nearest shared grid column 234 px (delta 13 px) |
| A1 | accept-as-legacy | - | x=347 y=8 w=13 h=48 | x=347 y=8 w=13 h=48 | left edge at 347 px; nearest shared grid column 357 px (delta 10 px) |
| A1 | accept-as-legacy | - | x=388 y=79 w=60 h=20 | x=388 y=79 w=60 h=20 | left edge at 388 px; nearest shared grid column 364 px (delta 24 px) |
| A1 | accept-as-legacy | - | x=435 y=79 w=13 h=20 | x=435 y=79 w=13 h=20 | left edge at 435 px; nearest shared grid column 488 px (delta 53 px) |
| A1 | accept-as-legacy | - | x=474 y=8 w=19 h=48 | x=474 y=8 w=19 h=48 | left edge at 474 px; nearest shared grid column 488 px (delta 14 px) |
| A1 | accept-as-legacy | - | x=562 y=79 w=19 h=20 | x=562 y=79 w=19 h=20 | left edge at 562 px; nearest shared grid column 515 px (delta 47 px) |
| A2 | fix-later | - | x=0 y=56 w=1000 h=23 | x=0 y=56 w=1000 h=23 | gap 23 px vs section median 16 px (delta 7 px) |
| A2 | fix-later | - | x=0 y=99 w=1000 h=20 | x=0 y=99 w=1000 h=20 | gap 20 px vs section median 16 px (delta 4 px) |
| A2 | accept-as-legacy | - | x=0 y=128 w=1000 h=3 | x=0 y=128 w=1000 h=3 | gap 3 px vs section median 16 px (delta 13 px) |
| A2 | fix-later | - | x=0 y=200 w=1000 h=12 | x=0 y=200 w=1000 h=12 | gap 12 px vs section median 16 px (delta 4 px) |
| A2 | fix-later | - | x=0 y=245 w=1000 h=23 | x=0 y=245 w=1000 h=23 | gap 23 px vs section median 16 px (delta 7 px) |
| A2 | accept-as-legacy | - | x=0 y=277 w=1000 h=35 | x=0 y=277 w=1000 h=35 | gap 35 px vs section median 16 px (delta 19 px) |
| A2 | accept-as-legacy | - | x=0 y=313 w=1000 h=2 | x=0 y=313 w=1000 h=2 | gap 2 px vs section median 16 px (delta 14 px) |
| A2 | accept-as-legacy | - | x=0 y=317 w=1000 h=2 | x=0 y=317 w=1000 h=2 | gap 2 px vs section median 16 px (delta 14 px) |
| A2 | accept-as-legacy | - | x=0 y=320 w=1000 h=28 | x=0 y=320 w=1000 h=28 | gap 28 px vs section median 16 px (delta 12 px) |
| A2 | accept-as-legacy | - | x=0 y=365 w=1000 h=27 | x=0 y=365 w=1000 h=27 | gap 27 px vs section median 16 px (delta 11 px) |
| A2 | accept-as-legacy | - | x=0 y=401 w=1000 h=3 | x=0 y=401 w=1000 h=3 | gap 3 px vs section median 16 px (delta 13 px) |
| A2 | fix-later | - | x=0 y=437 w=1000 h=11 | x=0 y=437 w=1000 h=11 | gap 11 px vs section median 16 px (delta 5 px) |
| A2 | accept-as-legacy | - | x=0 y=457 w=1000 h=27 | x=0 y=457 w=1000 h=27 | gap 27 px vs section median 16 px (delta 11 px) |
| A2 | accept-as-legacy | - | x=0 y=493 w=1000 h=3 | x=0 y=493 w=1000 h=3 | gap 3 px vs section median 16 px (delta 13 px) |
| A2 | fix-later | - | x=0 y=869 w=1000 h=12 | x=0 y=869 w=1000 h=12 | gap 12 px vs section median 16 px (delta 4 px) |
| T1 | accept-as-legacy | - | x=164 y=23 w=9 h=4 | x=164 y=23 w=9 h=4 | text line height 4 px (2 components) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=233 y=23 w=4 h=4 | x=233 y=23 w=4 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | fix-later | - | x=335 y=23 w=73 h=17 | x=335 y=23 w=73 h=17 | text line height 17 px (6 components) → em ≈ 24.3 logical px; nearest ladder rung 20 px |
| T1 | accept-as-legacy | - | x=593 y=23 w=4 h=4 | x=593 y=23 w=4 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=252 y=79 w=10 h=4 | x=252 y=79 w=10 h=4 | text line height 4 px (2 components) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=322 y=79 w=4 h=4 | x=322 y=79 w=4 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | fix-later | - | x=423 y=79 w=73 h=17 | x=423 y=79 w=73 h=17 | text line height 17 px (6 components) → em ≈ 24.3 logical px; nearest ladder rung 20 px |
| T1 | accept-as-legacy | - | x=682 y=79 w=4 h=4 | x=682 y=79 w=4 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=20 y=83 w=4 h=6 | x=20 y=83 w=4 h=6 | text line height 6 px (1 component) → em ≈ 8.6 logical px; nearest ladder rung 11 px |
| T1 | fix-later | - | x=188 y=83 w=23 h=17 | x=188 y=83 w=23 h=17 | text line height 17 px (2 components) → em ≈ 24.3 logical px; nearest ladder rung 20 px |

### `task-view-light-1.0-1000`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| A1 | fix-later | - | x=16 y=881 w=15 h=15 | x=16 y=881 w=15 h=15 | left edge at 16 px; nearest shared grid column 22 px (delta 6 px) |
| A1 | accept-as-legacy | - | x=158 y=404 w=15 h=33 | x=158 y=404 w=15 h=33 | left edge at 158 px; nearest shared grid column 170 px (delta 12 px) |
| A1 | accept-as-legacy | - | x=221 y=404 w=15 h=33 | x=221 y=404 w=15 h=33 | left edge at 221 px; nearest shared grid column 234 px (delta 13 px) |
| A1 | accept-as-legacy | - | x=279 y=404 w=23 h=33 | x=279 y=404 w=23 h=33 | left edge at 279 px; nearest shared grid column 269 px (delta 10 px) |
| A1 | accept-as-legacy | - | x=347 y=8 w=13 h=36 | x=347 y=8 w=13 h=36 | left edge at 347 px; nearest shared grid column 357 px (delta 10 px) |
| A1 | accept-as-legacy | - | x=388 y=79 w=60 h=21 | x=388 y=79 w=60 h=21 | left edge at 388 px; nearest shared grid column 366 px (delta 22 px) |
| A1 | accept-as-legacy | - | x=435 y=79 w=13 h=21 | x=435 y=79 w=13 h=21 | left edge at 435 px; nearest shared grid column 366 px (delta 69 px) |
| A1 | accept-as-legacy | - | x=474 y=8 w=19 h=36 | x=474 y=8 w=19 h=36 | left edge at 474 px; nearest shared grid column 366 px (delta 108 px) |
| A1 | accept-as-legacy | - | x=562 y=79 w=19 h=21 | x=562 y=79 w=19 h=21 | left edge at 562 px; nearest shared grid column 611 px (delta 49 px) |
| A1 | accept-as-legacy | - | x=678 y=8 w=12 h=36 | x=678 y=8 w=12 h=36 | left edge at 678 px; nearest shared grid column 654 px (delta 24 px) |
| A1 | accept-as-legacy | - | x=854 y=8 w=15 h=36 | x=854 y=8 w=15 h=36 | left edge at 854 px; nearest shared grid column 998 px (delta 144 px) |
| A2 | fix-later | - | x=0 y=44 w=1000 h=9 | x=0 y=44 w=1000 h=9 | gap 9 px vs section median 15 px (delta 6 px) |
| A2 | fix-later | - | x=0 y=56 w=1000 h=8 | x=0 y=56 w=1000 h=8 | gap 8 px vs section median 15 px (delta 7 px) |
| A2 | fix-later | - | x=0 y=72 w=1000 h=7 | x=0 y=72 w=1000 h=7 | gap 7 px vs section median 15 px (delta 8 px) |
| A2 | fix-later | - | x=0 y=100 w=1000 h=19 | x=0 y=100 w=1000 h=19 | gap 19 px vs section median 15 px (delta 4 px) |
| A2 | accept-as-legacy | - | x=0 y=128 w=1000 h=6 | x=0 y=128 w=1000 h=6 | gap 6 px vs section median 15 px (delta 9 px) |
| A2 | accept-as-legacy | - | x=0 y=175 w=1000 h=4 | x=0 y=175 w=1000 h=4 | gap 4 px vs section median 15 px (delta 11 px) |
| A2 | accept-as-legacy | - | x=0 y=183 w=1000 h=5 | x=0 y=183 w=1000 h=5 | gap 5 px vs section median 15 px (delta 10 px) |
| A2 | accept-as-legacy | - | x=0 y=190 w=1000 h=33 | x=0 y=190 w=1000 h=33 | gap 33 px vs section median 15 px (delta 18 px) |
| A2 | accept-as-legacy | - | x=0 y=235 w=1000 h=32 | x=0 y=235 w=1000 h=32 | gap 32 px vs section median 15 px (delta 17 px) |
| A2 | accept-as-legacy | - | x=0 y=277 w=1000 h=32 | x=0 y=277 w=1000 h=32 | gap 32 px vs section median 15 px (delta 17 px) |
| A2 | accept-as-legacy | - | x=0 y=321 w=1000 h=27 | x=0 y=321 w=1000 h=27 | gap 27 px vs section median 15 px (delta 12 px) |
| A2 | accept-as-legacy | - | x=0 y=365 w=1000 h=27 | x=0 y=365 w=1000 h=27 | gap 27 px vs section median 15 px (delta 12 px) |
| A2 | accept-as-legacy | - | x=0 y=401 w=1000 h=3 | x=0 y=401 w=1000 h=3 | gap 3 px vs section median 15 px (delta 12 px) |
| A2 | fix-later | - | x=0 y=437 w=1000 h=10 | x=0 y=437 w=1000 h=10 | gap 10 px vs section median 15 px (delta 5 px) |
| A2 | accept-as-legacy | - | x=0 y=457 w=1000 h=27 | x=0 y=457 w=1000 h=27 | gap 27 px vs section median 15 px (delta 12 px) |
| T1 | accept-as-legacy | - | x=643 y=8 w=4 h=4 | x=643 y=8 w=4 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=164 y=23 w=9 h=4 | x=164 y=23 w=9 h=4 | text line height 4 px (2 components) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=233 y=23 w=4 h=4 | x=233 y=23 w=4 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | fix-later | - | x=335 y=23 w=73 h=17 | x=335 y=23 w=73 h=17 | text line height 17 px (6 components) → em ≈ 24.3 logical px; nearest ladder rung 20 px |
| T1 | accept-as-legacy | - | x=593 y=23 w=4 h=4 | x=593 y=23 w=4 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=643 y=52 w=4 h=4 | x=643 y=52 w=4 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=252 y=79 w=9 h=4 | x=252 y=79 w=9 h=4 | text line height 4 px (2 components) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=322 y=79 w=3 h=4 | x=322 y=79 w=3 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | fix-later | - | x=423 y=79 w=73 h=17 | x=423 y=79 w=73 h=17 | text line height 17 px (6 components) → em ≈ 24.3 logical px; nearest ladder rung 20 px |
| T1 | accept-as-legacy | - | x=682 y=79 w=3 h=4 | x=682 y=79 w=3 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=488 y=179 w=8 h=4 | x=488 y=179 w=8 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=978 y=179 w=8 h=4 | x=978 y=179 w=8 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| Q1 | fix-now | - | x=18 y=80 w=9 h=12 | x=18 y=80 w=9 h=12 | ink RGB (172, 174, 177) on background RGB (255, 255, 255) → contrast 2.2:1; role class Body |
| Q1 | fix-now | - | x=968 y=265 w=12 h=12 | x=968 y=265 w=12 h=12 | ink RGB (135, 138, 141) on background RGB (255, 255, 255) → contrast 3.5:1; role class Body |
| Q1 | fix-now | - | x=48 y=446 w=6 h=13 | x=48 y=446 w=6 h=13 | ink RGB (121, 125, 129) on background RGB (255, 255, 255) → contrast 4.1:1; role class Body |

### `task-view-overdue-banner-1.0-1000`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| A1 | fix-later | - | x=12 y=163 w=490 h=37 | x=12 y=163 w=490 h=37 | left edge at 12 px; nearest shared grid column 9 px (delta 3 px) |
| A1 | fix-later | - | x=16 y=881 w=15 h=15 | x=16 y=881 w=15 h=15 | left edge at 16 px; nearest shared grid column 22 px (delta 6 px) |
| A1 | accept-as-legacy | - | x=217 y=813 w=44 h=16 | x=217 y=813 w=44 h=16 | left edge at 217 px; nearest shared grid column 200 px (delta 17 px) |
| A1 | accept-as-legacy | - | x=221 y=404 w=15 h=33 | x=221 y=404 w=15 h=33 | left edge at 221 px; nearest shared grid column 234 px (delta 13 px) |
| A1 | fix-later | - | x=249 y=813 w=12 h=16 | x=249 y=813 w=12 h=16 | left edge at 249 px; nearest shared grid column 246 px (delta 3 px) |
| A1 | accept-as-legacy | - | x=347 y=8 w=13 h=48 | x=347 y=8 w=13 h=48 | left edge at 347 px; nearest shared grid column 357 px (delta 10 px) |
| A1 | accept-as-legacy | - | x=380 y=813 w=38 h=16 | x=380 y=813 w=38 h=16 | left edge at 380 px; nearest shared grid column 371 px (delta 9 px) |
| A1 | accept-as-legacy | - | x=388 y=79 w=60 h=21 | x=388 y=79 w=60 h=21 | left edge at 388 px; nearest shared grid column 371 px (delta 17 px) |
| A1 | accept-as-legacy | - | x=393 y=813 w=25 h=16 | x=393 y=813 w=25 h=16 | left edge at 393 px; nearest shared grid column 371 px (delta 22 px) |
| A1 | accept-as-legacy | - | x=474 y=8 w=19 h=48 | x=474 y=8 w=19 h=48 | left edge at 474 px; nearest shared grid column 435 px (delta 39 px) |
| A1 | accept-as-legacy | - | x=562 y=79 w=19 h=21 | x=562 y=79 w=19 h=21 | left edge at 562 px; nearest shared grid column 515 px (delta 47 px) |
| A2 | fix-later | - | x=0 y=56 w=1000 h=8 | x=0 y=56 w=1000 h=8 | gap 8 px vs section median 15 px (delta 7 px) |
| A2 | fix-later | - | x=0 y=71 w=1000 h=8 | x=0 y=71 w=1000 h=8 | gap 8 px vs section median 15 px (delta 7 px) |
| A2 | fix-later | - | x=0 y=100 w=1000 h=19 | x=0 y=100 w=1000 h=19 | gap 19 px vs section median 15 px (delta 4 px) |
| A2 | accept-as-legacy | - | x=0 y=129 w=1000 h=5 | x=0 y=129 w=1000 h=5 | gap 5 px vs section median 15 px (delta 10 px) |
| A2 | fix-later | - | x=0 y=200 w=1000 h=12 | x=0 y=200 w=1000 h=12 | gap 12 px vs section median 15 px (delta 3 px) |
| A2 | fix-later | - | x=0 y=245 w=1000 h=22 | x=0 y=245 w=1000 h=22 | gap 22 px vs section median 15 px (delta 7 px) |
| A2 | accept-as-legacy | - | x=0 y=278 w=1000 h=31 | x=0 y=278 w=1000 h=31 | gap 31 px vs section median 15 px (delta 16 px) |
| A2 | accept-as-legacy | - | x=0 y=321 w=1000 h=27 | x=0 y=321 w=1000 h=27 | gap 27 px vs section median 15 px (delta 12 px) |
| A2 | accept-as-legacy | - | x=0 y=365 w=1000 h=27 | x=0 y=365 w=1000 h=27 | gap 27 px vs section median 15 px (delta 12 px) |
| A2 | accept-as-legacy | - | x=0 y=402 w=1000 h=2 | x=0 y=402 w=1000 h=2 | gap 2 px vs section median 15 px (delta 13 px) |
| A2 | fix-later | - | x=0 y=437 w=1000 h=10 | x=0 y=437 w=1000 h=10 | gap 10 px vs section median 15 px (delta 5 px) |
| A2 | accept-as-legacy | - | x=0 y=457 w=1000 h=27 | x=0 y=457 w=1000 h=27 | gap 27 px vs section median 15 px (delta 12 px) |
| A2 | accept-as-legacy | - | x=0 y=793 w=1000 h=1 | x=0 y=793 w=1000 h=1 | gap 1 px vs section median 15 px (delta 14 px) |
| A2 | fix-later | - | x=0 y=801 w=1000 h=12 | x=0 y=801 w=1000 h=12 | gap 12 px vs section median 15 px (delta 3 px) |
| A2 | fix-later | - | x=0 y=829 w=1000 h=20 | x=0 y=829 w=1000 h=20 | gap 20 px vs section median 15 px (delta 5 px) |
| A2 | fix-later | - | x=0 y=863 w=1000 h=18 | x=0 y=863 w=1000 h=18 | gap 18 px vs section median 15 px (delta 3 px) |
| T1 | accept-as-legacy | - | x=164 y=23 w=9 h=4 | x=164 y=23 w=9 h=4 | text line height 4 px (2 components) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=233 y=23 w=4 h=4 | x=233 y=23 w=4 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | fix-later | - | x=335 y=23 w=73 h=17 | x=335 y=23 w=73 h=17 | text line height 17 px (6 components) → em ≈ 24.3 logical px; nearest ladder rung 20 px |
| T1 | accept-as-legacy | - | x=593 y=23 w=4 h=4 | x=593 y=23 w=4 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=252 y=79 w=10 h=4 | x=252 y=79 w=10 h=4 | text line height 4 px (2 components) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=322 y=79 w=4 h=4 | x=322 y=79 w=4 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | fix-later | - | x=423 y=79 w=73 h=17 | x=423 y=79 w=73 h=17 | text line height 17 px (6 components) → em ≈ 24.3 logical px; nearest ladder rung 20 px |
| T1 | accept-as-legacy | - | x=682 y=79 w=4 h=4 | x=682 y=79 w=4 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=20 y=83 w=4 h=6 | x=20 y=83 w=4 h=6 | text line height 6 px (1 component) → em ≈ 8.6 logical px; nearest ladder rung 11 px |
| T1 | fix-later | - | x=188 y=83 w=23 h=17 | x=188 y=83 w=23 h=17 | text line height 17 px (2 components) → em ≈ 24.3 logical px; nearest ladder rung 20 px |

### `today-0.5-1000`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| A1 | fix-later | - | x=12 y=874 w=19 h=7 | x=24 y=1748 w=38 h=14 | left edge at 12 px; nearest shared grid column 10 px (delta 2 px) |
| A1 | fix-later | - | x=14 y=4 w=12 h=24 | x=28 y=8 w=24 h=48 | left edge at 14 px; nearest shared grid column 16 px (delta 2 px) |
| A1 | fix-later | - | x=35 y=856 w=9 h=8 | x=70 y=1712 w=18 h=16 | left edge at 35 px; nearest shared grid column 39 px (delta 4 px) |
| A1 | accept-as-legacy | - | x=51 y=856 w=15 h=8 | x=102 y=1712 w=30 h=16 | left edge at 51 px; nearest shared grid column 40 px (delta 11 px) |
| A1 | accept-as-legacy | - | x=68 y=856 w=19 h=8 | x=136 y=1712 w=38 h=16 | left edge at 68 px; nearest shared grid column 40 px (delta 28 px) |
| A1 | accept-as-legacy | - | x=127 y=856 w=23 h=8 | x=254 y=1712 w=46 h=16 | left edge at 127 px; nearest shared grid column 40 px (delta 87 px) |
| A1 | accept-as-legacy | - | x=176 y=856 w=24 h=8 | x=352 y=1712 w=48 h=16 | left edge at 176 px; nearest shared grid column 40 px (delta 136 px) |
| A1 | accept-as-legacy | - | x=210 y=856 w=8 h=8 | x=420 y=1712 w=16 h=16 | left edge at 210 px; nearest shared grid column 40 px (delta 170 px) |
| A1 | accept-as-legacy | - | x=243 y=4 w=19 h=24 | x=486 y=8 w=38 h=48 | left edge at 243 px; nearest shared grid column 40 px (delta 203 px) |
| A1 | accept-as-legacy | - | x=266 y=4 w=29 h=24 | x=532 y=8 w=58 h=48 | left edge at 266 px; nearest shared grid column 40 px (delta 226 px) |
| A1 | accept-as-legacy | - | x=333 y=56 w=322 h=17 | x=666 y=112 w=644 h=34 | left edge at 333 px; nearest shared grid column 40 px (delta 293 px) |
| A1 | accept-as-legacy | - | x=518 y=4 w=242 h=24 | x=1036 y=8 w=484 h=48 | left edge at 518 px; nearest shared grid column 960 px (delta 442 px) |
| A1 | accept-as-legacy | - | x=630 y=874 w=18 h=7 | x=1260 y=1748 w=36 h=14 | left edge at 630 px; nearest shared grid column 960 px (delta 330 px) |
| A1 | accept-as-legacy | - | x=638 y=874 w=10 h=7 | x=1276 y=1748 w=20 h=14 | left edge at 638 px; nearest shared grid column 960 px (delta 322 px) |
| A1 | accept-as-legacy | - | x=642 y=874 w=6 h=7 | x=1284 y=1748 w=12 h=14 | left edge at 642 px; nearest shared grid column 960 px (delta 318 px) |
| A1 | accept-as-legacy | - | x=653 y=874 w=313 h=7 | x=1306 y=1748 w=626 h=14 | left edge at 653 px; nearest shared grid column 960 px (delta 307 px) |
| A1 | accept-as-legacy | - | x=659 y=56 w=170 h=17 | x=1318 y=112 w=340 h=34 | left edge at 659 px; nearest shared grid column 960 px (delta 301 px) |
| A1 | accept-as-legacy | - | x=693 y=856 w=18 h=8 | x=1386 y=1712 w=36 h=16 | left edge at 693 px; nearest shared grid column 960 px (delta 267 px) |
| A1 | accept-as-legacy | - | x=701 y=856 w=10 h=8 | x=1402 y=1712 w=20 h=16 | left edge at 701 px; nearest shared grid column 960 px (delta 259 px) |
| A1 | accept-as-legacy | - | x=705 y=856 w=6 h=8 | x=1410 y=1712 w=12 h=16 | left edge at 705 px; nearest shared grid column 960 px (delta 255 px) |
| A1 | accept-as-legacy | - | x=716 y=856 w=250 h=8 | x=1432 y=1712 w=500 h=16 | left edge at 716 px; nearest shared grid column 960 px (delta 244 px) |
| A1 | accept-as-legacy | - | x=862 y=4 w=6 h=24 | x=1724 y=8 w=12 h=48 | left edge at 862 px; nearest shared grid column 960 px (delta 98 px) |
| A1 | accept-as-legacy | - | x=907 y=56 w=87 h=17 | x=1814 y=112 w=174 h=34 | left edge at 907 px; nearest shared grid column 960 px (delta 53 px) |
| A1 | accept-as-legacy | - | x=975 y=149 w=10 h=6 | x=1950 y=298 w=20 h=12 | left edge at 975 px; nearest shared grid column 960 px (delta 15 px) |
| A1 | accept-as-legacy | - | x=980 y=4 w=6 h=24 | x=1960 y=8 w=12 h=48 | left edge at 980 px; nearest shared grid column 999 px (delta 19 px) |
| A2 | fix-later | - | x=0 y=28 w=1000 h=4 | x=0 y=56 w=2000 h=8 | gap 4 px vs section median 8 px (delta 4 px) |
| A2 | fix-later | - | x=0 y=73 w=1000 h=11 | x=0 y=146 w=2000 h=22 | gap 11 px vs section median 8 px (delta 3 px) |
| A2 | accept-as-legacy | - | x=0 y=89 w=1000 h=17 | x=0 y=178 w=2000 h=34 | gap 17 px vs section median 8 px (delta 9 px) |
| A2 | fix-later | - | x=0 y=111 w=1000 h=5 | x=0 y=222 w=2000 h=10 | gap 5 px vs section median 8 px (delta 3 px) |
| A2 | fix-later | - | x=0 y=121 w=1000 h=14 | x=0 y=242 w=2000 h=28 | gap 14 px vs section median 8 px (delta 6 px) |
| A2 | fix-later | - | x=0 y=155 w=1000 h=12 | x=0 y=310 w=2000 h=24 | gap 12 px vs section median 8 px (delta 4 px) |
| A2 | fix-later | - | x=0 y=172 w=1000 h=4 | x=0 y=344 w=2000 h=8 | gap 4 px vs section median 8 px (delta 4 px) |
| A2 | fix-later | - | x=0 y=202 w=1000 h=4 | x=0 y=404 w=2000 h=8 | gap 4 px vs section median 8 px (delta 4 px) |
| A2 | fix-later | - | x=0 y=210 w=1000 h=2 | x=0 y=420 w=2000 h=4 | gap 2 px vs section median 8 px (delta 6 px) |
| A2 | fix-later | - | x=0 y=245 w=1000 h=4 | x=0 y=490 w=2000 h=8 | gap 4 px vs section median 8 px (delta 4 px) |
| A2 | fix-later | - | x=0 y=850 w=1000 h=6 | x=0 y=1700 w=2000 h=12 | gap 6 px vs section median 9 px (delta 3 px) |
| T1 | accept-as-legacy | - | x=7 y=44 w=4 h=3 | x=14 y=88 w=8 h=6 | text line height 3 px (1 component) → em ≈ 8.6 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=7 y=85 w=4 h=3 | x=14 y=170 w=8 h=6 | text line height 3 px (1 component) → em ≈ 8.6 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=7 y=168 w=4 h=3 | x=14 y=336 w=8 h=6 | text line height 3 px (1 component) → em ≈ 8.6 logical px; nearest ladder rung 11 px |
| G1 | fix-later | - | x=6.0 y=166.0 w=43.0 h=8.0 | x=12 y=332 w=86 h=16 | Button 'Overdue' measures 8.0 window px on its min dimension (16.0 design-logical) |
| G2 | fix-later | - | x=0.0 y=49.0 w=1000.0 h=7.0 | x=0 y=98 w=2000 h=14 | off-ladder gap 7.0 window px (14.0 design-logical; nearest rung 12) between 'SectionHeader::disclosure-chevron' and 'Timer label' along the y axis |
| G2 | fix-later | - | x=0.0 y=69.0 w=1000.0 h=10.0 | x=0 y=138 w=2000 h=20 | off-ladder gap 10.0 window px (20.0 design-logical; nearest rung 16) between 'Alarm' and 'Habits' along the y axis |
| G2 | fix-later | - | x=0.0 y=90.0 w=1000.0 h=15.0 | x=0 y=180 w=2000 h=30 | off-ladder gap 15.0 window px (30.0 design-logical; nearest rung 32) between 'SectionHeader::disclosure-chevron' and 'Day review: done ✓' along the y axis |
| G2 | fix-later | - | x=0.0 y=123.0 w=1000.0 h=10.0 | x=0 y=246 w=2000 h=20 | off-ladder gap 10.0 window px (20.0 design-logical; nearest rung 16) between '2026-11-05 reviewed.' and 'Tracked' along the y axis |
| G2 | fix-later | - | x=0.0 y=173.0 w=1000.0 h=3.0 | x=0 y=346 w=2000 h=6 | off-ladder gap 3.0 window px (6.0 design-logical; nearest rung 4) between 'SectionHeader::disclosure-chevron' and 'TodaySectionBlock::row-viewport-clip' along the y axis |
| G2 | fix-later | - | x=0.0 y=193.0 w=1000.0 h=7.0 | x=0 y=386 w=2000 h=14 | off-ladder gap 7.0 window px (14.0 design-logical; nearest rung 12) between 'CheckBox::box' and 'TaskCard::deco-row' along the y axis |
| G2 | fix-later | - | x=0.0 y=232.5 w=1000.0 h=4.0 | x=0 y=465 w=2000 h=8 | off-ladder gap 3.5 window px (7.0 design-logical; nearest rung 8) between 'CheckBox::box' and 'TaskCard::deco-row' along the y axis |
| G2 | fix-later | - | x=291.25 y=0.0 w=10.0 h=900.0 | x=582 y=0 w=20 h=1800 | off-ladder gap 10.0 window px (20.0 design-logical; nearest rung 16) between 'Today' and 'Toolbar::inbox-chip' along the x axis |
| G2 | fix-later | - | x=44.0 y=0.0 w=1.0 h=900.0 | x=88 y=0 w=2 h=1800 | off-ladder gap 1.0 window px (2.0 design-logical; nearest rung 4) between '0' and '2' along the x axis |
| G2 | fix-later | - | x=49.0 y=0.0 w=1.0 h=900.0 | x=98 y=0 w=2 h=1800 | off-ladder gap 1.0 window px (2.0 design-logical; nearest rung 4) between '2' and 'a very long ascii task title that overflows the card column width' along the x axis |

### `today-0.5-1500`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| A1 | fix-later | - | x=12 y=875 w=19 h=6 | x=24 y=1750 w=38 h=12 | left edge at 12 px; nearest shared grid column 10 px (delta 2 px) |
| A1 | fix-later | - | x=14 y=4 w=12 h=24 | x=28 y=8 w=24 h=48 | left edge at 14 px; nearest shared grid column 10 px (delta 4 px) |
| A1 | accept-as-legacy | - | x=35 y=857 w=9 h=7 | x=70 y=1714 w=18 h=14 | left edge at 35 px; nearest shared grid column 20 px (delta 15 px) |
| A1 | accept-as-legacy | - | x=51 y=857 w=15 h=7 | x=102 y=1714 w=30 h=14 | left edge at 51 px; nearest shared grid column 20 px (delta 31 px) |
| A1 | accept-as-legacy | - | x=68 y=857 w=19 h=7 | x=136 y=1714 w=38 h=14 | left edge at 68 px; nearest shared grid column 20 px (delta 48 px) |
| A1 | accept-as-legacy | - | x=127 y=857 w=23 h=7 | x=254 y=1714 w=46 h=14 | left edge at 127 px; nearest shared grid column 20 px (delta 107 px) |
| A1 | accept-as-legacy | - | x=176 y=857 w=24 h=7 | x=352 y=1714 w=48 h=14 | left edge at 176 px; nearest shared grid column 20 px (delta 156 px) |
| A1 | accept-as-legacy | - | x=210 y=857 w=8 h=7 | x=420 y=1714 w=16 h=14 | left edge at 210 px; nearest shared grid column 20 px (delta 190 px) |
| A1 | accept-as-legacy | - | x=368 y=4 w=19 h=24 | x=736 y=8 w=38 h=48 | left edge at 368 px; nearest shared grid column 20 px (delta 348 px) |
| A1 | accept-as-legacy | - | x=391 y=4 w=29 h=24 | x=782 y=8 w=58 h=48 | left edge at 391 px; nearest shared grid column 20 px (delta 371 px) |
| A1 | accept-as-legacy | - | x=499 y=56 w=490 h=17 | x=998 y=112 w=980 h=34 | left edge at 499 px; nearest shared grid column 775 px (delta 276 px) |
| A1 | accept-as-legacy | - | x=757 y=113 w=7 h=35 | x=1514 y=226 w=14 h=70 | left edge at 757 px; nearest shared grid column 775 px (delta 18 px) |
| A1 | accept-as-legacy | - | x=768 y=4 w=367 h=24 | x=1536 y=8 w=734 h=48 | left edge at 768 px; nearest shared grid column 775 px (delta 7 px) |
| A1 | accept-as-legacy | - | x=975 y=875 w=10 h=6 | x=1950 y=1750 w=20 h=12 | left edge at 975 px; nearest shared grid column 779 px (delta 196 px) |
| A1 | accept-as-legacy | - | x=993 y=56 w=252 h=17 | x=1986 y=112 w=504 h=34 | left edge at 993 px; nearest shared grid column 779 px (delta 214 px) |
| A1 | accept-as-legacy | - | x=1038 y=857 w=10 h=7 | x=2076 y=1714 w=20 h=14 | left edge at 1038 px; nearest shared grid column 779 px (delta 259 px) |
| A1 | accept-as-legacy | - | x=1299 y=4 w=6 h=24 | x=2598 y=8 w=12 h=48 | left edge at 1299 px; nearest shared grid column 1460 px (delta 161 px) |
| A1 | accept-as-legacy | - | x=1371 y=56 w=8 h=17 | x=2742 y=112 w=16 h=34 | left edge at 1371 px; nearest shared grid column 1460 px (delta 89 px) |
| A1 | accept-as-legacy | - | x=1480 y=4 w=6 h=24 | x=2960 y=8 w=12 h=48 | left edge at 1480 px; nearest shared grid column 1499 px (delta 19 px) |
| A2 | fix-later | - | x=0 y=28 w=1500 h=4 | x=0 y=56 w=3000 h=8 | gap 4 px vs section median 8 px (delta 4 px) |
| A2 | fix-later | - | x=0 y=101 w=1500 h=12 | x=0 y=202 w=3000 h=24 | gap 12 px vs section median 8 px (delta 4 px) |
| A2 | fix-later | - | x=0 y=148 w=1500 h=1 | x=0 y=296 w=3000 h=2 | gap 1 px vs section median 8 px (delta 7 px) |
| A2 | fix-later | - | x=0 y=156 w=1500 h=2 | x=0 y=312 w=3000 h=4 | gap 2 px vs section median 8 px (delta 6 px) |
| A2 | fix-later | - | x=0 y=191 w=1500 h=4 | x=0 y=382 w=3000 h=8 | gap 4 px vs section median 8 px (delta 4 px) |
| A2 | fix-later | - | x=0 y=850 w=1500 h=7 | x=0 y=1700 w=3000 h=14 | gap 7 px vs section median 10 px (delta 3 px) |
| T1 | accept-as-legacy | - | x=7 y=44 w=4 h=3 | x=14 y=88 w=8 h=6 | text line height 3 px (1 component) → em ≈ 8.6 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=7 y=114 w=4 h=3 | x=14 y=228 w=8 h=6 | text line height 3 px (1 component) → em ≈ 8.6 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=754 y=118 w=4 h=3 | x=1508 y=236 w=8 h=6 | text line height 3 px (1 component) → em ≈ 8.6 logical px; nearest ladder rung 11 px |
| G1 | fix-later | - | x=6.0 y=112.0 w=43.0 h=8.0 | x=12 y=224 w=86 h=16 | Button 'Overdue' measures 8.0 window px on its min dimension (16.0 design-logical) |
| G2 | fix-later | - | x=0.0 y=49.0 w=1500.0 h=7.0 | x=0 y=98 w=3000 h=14 | off-ladder gap 7.0 window px (14.0 design-logical; nearest rung 12) between 'SectionHeader::disclosure-chevron' and 'Timer label' along the y axis |
| G2 | fix-later | - | x=0.0 y=69.0 w=1500.0 h=10.0 | x=0 y=138 w=3000 h=20 | off-ladder gap 10.0 window px (20.0 design-logical; nearest rung 16) between 'Alarm' and 'Tracked' along the y axis |
| G2 | fix-later | - | x=0.0 y=178.5 w=1500.0 h=4.0 | x=0 y=357 w=3000 h=8 | off-ladder gap 3.5 window px (7.0 design-logical; nearest rung 8) between 'CheckBox::box' and 'TaskCard::deco-row' along the y axis |
| G2 | fix-later | - | x=416.25 y=0.0 w=10.0 h=900.0 | x=832 y=0 w=20 h=1800 | off-ladder gap 10.0 window px (20.0 design-logical; nearest rung 16) between 'Today' and 'Toolbar::inbox-chip' along the x axis |
| G2 | fix-later | - | x=44.0 y=0.0 w=1.0 h=900.0 | x=88 y=0 w=2 h=1800 | off-ladder gap 1.0 window px (2.0 design-logical; nearest rung 4) between '0' and '2' along the x axis |
| G2 | fix-later | - | x=49.0 y=0.0 w=1.0 h=900.0 | x=98 y=0 w=2 h=1800 | off-ladder gap 1.0 window px (2.0 design-logical; nearest rung 4) between '2' and 'a very long ascii task title that overflows the card column width' along the x axis |

### `today-0.5-600`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| A1 | fix-later | - | x=12 y=866 w=19 h=7 | x=24 y=1732 w=38 h=14 | left edge at 12 px; nearest shared grid column 10 px (delta 2 px) |
| A1 | fix-later | - | x=14 y=4 w=12 h=24 | x=28 y=8 w=24 h=48 | left edge at 14 px; nearest shared grid column 16 px (delta 2 px) |
| A1 | fix-later | - | x=35 y=848 w=9 h=9 | x=70 y=1696 w=18 h=18 | left edge at 35 px; nearest shared grid column 39 px (delta 4 px) |
| A1 | accept-as-legacy | - | x=51 y=848 w=15 h=9 | x=102 y=1696 w=30 h=18 | left edge at 51 px; nearest shared grid column 40 px (delta 11 px) |
| A1 | accept-as-legacy | - | x=68 y=848 w=19 h=9 | x=136 y=1696 w=38 h=18 | left edge at 68 px; nearest shared grid column 40 px (delta 28 px) |
| A1 | accept-as-legacy | - | x=127 y=848 w=23 h=9 | x=254 y=1696 w=46 h=18 | left edge at 127 px; nearest shared grid column 40 px (delta 87 px) |
| A1 | accept-as-legacy | - | x=176 y=848 w=24 h=9 | x=352 y=1696 w=48 h=18 | left edge at 176 px; nearest shared grid column 40 px (delta 136 px) |
| A1 | accept-as-legacy | - | x=206 y=882 w=36 h=16 | x=412 y=1764 w=72 h=32 | left edge at 206 px; nearest shared grid column 40 px (delta 166 px) |
| A1 | accept-as-legacy | - | x=210 y=848 w=8 h=9 | x=420 y=1696 w=16 h=18 | left edge at 210 px; nearest shared grid column 40 px (delta 170 px) |
| A1 | accept-as-legacy | - | x=334 y=882 w=6 h=16 | x=668 y=1764 w=12 h=32 | left edge at 334 px; nearest shared grid column 560 px (delta 226 px) |
| A1 | accept-as-legacy | - | x=375 y=866 w=10 h=7 | x=750 y=1732 w=20 h=14 | left edge at 375 px; nearest shared grid column 560 px (delta 185 px) |
| A1 | accept-as-legacy | - | x=438 y=848 w=10 h=9 | x=876 y=1696 w=20 h=18 | left edge at 438 px; nearest shared grid column 560 px (delta 122 px) |
| A1 | accept-as-legacy | - | x=517 y=4 w=20 h=24 | x=1034 y=8 w=40 h=48 | left edge at 517 px; nearest shared grid column 560 px (delta 43 px) |
| A1 | accept-as-legacy | - | x=541 y=4 w=29 h=24 | x=1082 y=8 w=58 h=48 | left edge at 541 px; nearest shared grid column 560 px (delta 19 px) |
| A1 | accept-as-legacy | - | x=575 y=187 w=10 h=7 | x=1150 y=374 w=20 h=14 | left edge at 575 px; nearest shared grid column 560 px (delta 15 px) |
| A1 | accept-as-legacy | - | x=580 y=4 w=6 h=24 | x=1160 y=8 w=12 h=48 | left edge at 580 px; nearest shared grid column 599 px (delta 19 px) |
| A2 | fix-later | - | x=0 y=49 w=600 h=7 | x=0 y=98 w=1200 h=14 | gap 7 px vs section median 4 px (delta 3 px) |
| A2 | fix-later | - | x=0 y=111 w=600 h=11 | x=0 y=222 w=1200 h=22 | gap 11 px vs section median 4 px (delta 7 px) |
| A2 | accept-as-legacy | - | x=0 y=127 w=600 h=17 | x=0 y=254 w=1200 h=34 | gap 17 px vs section median 4 px (delta 13 px) |
| A2 | accept-as-legacy | - | x=0 y=159 w=600 h=14 | x=0 y=318 w=1200 h=28 | gap 14 px vs section median 4 px (delta 10 px) |
| A2 | fix-later | - | x=0 y=179 w=600 h=8 | x=0 y=358 w=1200 h=16 | gap 8 px vs section median 4 px (delta 4 px) |
| A2 | fix-later | - | x=0 y=194 w=600 h=11 | x=0 y=388 w=1200 h=22 | gap 11 px vs section median 4 px (delta 7 px) |
| A2 | fix-later | - | x=0 y=842 w=600 h=6 | x=0 y=1684 w=1200 h=12 | gap 6 px vs section median 9 px (delta 3 px) |
| T1 | accept-as-legacy | - | x=7 y=44 w=4 h=3 | x=14 y=88 w=8 h=6 | text line height 3 px (1 component) → em ≈ 8.6 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=7 y=123 w=4 h=3 | x=14 y=246 w=8 h=6 | text line height 3 px (1 component) → em ≈ 8.6 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=7 y=206 w=4 h=3 | x=14 y=412 w=8 h=6 | text line height 3 px (1 component) → em ≈ 8.6 logical px; nearest ladder rung 11 px |
| T1 | fix-later | - | x=8 y=882 w=16 h=16 | x=16 y=1764 w=32 h=32 | text line height 16 px (1 component) → em ≈ 45.7 logical px; nearest ladder rung 30 px |
| G1 | fix-later | - | x=6.0 y=204.0 w=43.0 h=8.0 | x=12 y=408 w=86 h=16 | Button 'Overdue' measures 8.0 window px on its min dimension (16.0 design-logical) |
| G2 | fix-later | - | x=0.0 y=49.0 w=600.0 h=7.0 | x=0 y=98 w=1200 h=14 | off-ladder gap 7.0 window px (14.0 design-logical; nearest rung 12) between 'SectionHeader::disclosure-chevron' and 'Timer label' along the y axis |
| G2 | fix-later | - | x=0.0 y=107.0 w=600.0 h=10.0 | x=0 y=214 w=1200 h=20 | off-ladder gap 10.0 window px (20.0 design-logical; nearest rung 16) between 'Alarm' and 'Habits' along the y axis |
| G2 | fix-later | - | x=0.0 y=128.0 w=600.0 h=15.0 | x=0 y=256 w=1200 h=30 | off-ladder gap 15.0 window px (30.0 design-logical; nearest rung 32) between 'SectionHeader::disclosure-chevron' and 'Day review: done ✓' along the y axis |
| G2 | fix-later | - | x=0.0 y=161.0 w=600.0 h=10.0 | x=0 y=322 w=1200 h=20 | off-ladder gap 10.0 window px (20.0 design-logical; nearest rung 16) between '2026-11-05 reviewed.' and 'Tracked' along the y axis |
| G2 | fix-later | - | x=0.0 y=211.0 w=600.0 h=3.0 | x=0 y=422 w=1200 h=6 | off-ladder gap 3.0 window px (6.0 design-logical; nearest rung 4) between 'SectionHeader::disclosure-chevron' and 'TodaySectionBlock::row-viewport-clip' along the y axis |
| G2 | fix-later | - | x=0.0 y=231.0 w=600.0 h=7.0 | x=0 y=462 w=1200 h=14 | off-ladder gap 7.0 window px (14.0 design-logical; nearest rung 12) between 'CheckBox::box' and 'TaskCard::deco-row' along the y axis |
| G2 | fix-later | - | x=0.0 y=270.5 w=600.0 h=4.0 | x=0 y=541 w=1200 h=8 | off-ladder gap 3.5 window px (7.0 design-logical; nearest rung 8) between 'CheckBox::box' and 'TaskCard::deco-row' along the y axis |
| G2 | fix-later | - | x=566.0 y=0.0 w=10.0 h=900.0 | x=1132 y=0 w=20 h=1800 | off-ladder gap 10.0 window px (20.0 design-logical; nearest rung 16) between 'Today' and 'Toolbar::menu-button' along the x axis |
| G2 | fix-later | - | x=44.0 y=0.0 w=1.0 h=900.0 | x=88 y=0 w=2 h=1800 | off-ladder gap 1.0 window px (2.0 design-logical; nearest rung 4) between '0' and '2' along the x axis |
| G2 | fix-later | - | x=49.0 y=0.0 w=1.0 h=900.0 | x=98 y=0 w=2 h=1800 | off-ladder gap 1.0 window px (2.0 design-logical; nearest rung 4) between '2' and 'a very long ascii task title that overflows the card column width' along the x axis |

### `today-1.0-1000`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| A1 | fix-later | - | x=16 y=881 w=15 h=15 | x=16 y=881 w=15 h=15 | left edge at 16 px; nearest shared grid column 13 px (delta 3 px) |
| A1 | fix-later | - | x=45 y=849 w=17 h=14 | x=45 y=849 w=17 h=14 | left edge at 45 px; nearest shared grid column 48 px (delta 3 px) |
| A1 | accept-as-legacy | - | x=81 y=813 w=16 h=16 | x=81 y=813 w=16 h=16 | left edge at 81 px; nearest shared grid column 60 px (delta 21 px) |
| A1 | accept-as-legacy | - | x=107 y=201 w=32 h=50 | x=107 y=201 w=32 h=50 | left edge at 107 px; nearest shared grid column 60 px (delta 47 px) |
| A1 | accept-as-legacy | - | x=217 y=813 w=44 h=16 | x=217 y=813 w=44 h=16 | left edge at 217 px; nearest shared grid column 60 px (delta 157 px) |
| A1 | accept-as-legacy | - | x=236 y=8 w=38 h=48 | x=236 y=8 w=38 h=48 | left edge at 236 px; nearest shared grid column 60 px (delta 176 px) |
| A1 | accept-as-legacy | - | x=249 y=813 w=12 h=16 | x=249 y=813 w=12 h=16 | left edge at 249 px; nearest shared grid column 60 px (delta 189 px) |
| A1 | accept-as-legacy | - | x=262 y=8 w=12 h=48 | x=262 y=8 w=12 h=48 | left edge at 262 px; nearest shared grid column 60 px (delta 202 px) |
| A1 | accept-as-legacy | - | x=283 y=8 w=57 h=48 | x=283 y=8 w=57 h=48 | left edge at 283 px; nearest shared grid column 60 px (delta 223 px) |
| A1 | accept-as-legacy | - | x=332 y=112 w=313 h=33 | x=332 y=112 w=313 h=33 | left edge at 332 px; nearest shared grid column 60 px (delta 272 px) |
| A1 | accept-as-legacy | - | x=335 y=813 w=12 h=16 | x=335 y=813 w=12 h=16 | left edge at 335 px; nearest shared grid column 60 px (delta 275 px) |
| A1 | accept-as-legacy | - | x=380 y=813 w=38 h=16 | x=380 y=813 w=38 h=16 | left edge at 380 px; nearest shared grid column 60 px (delta 320 px) |
| A1 | accept-as-legacy | - | x=393 y=813 w=25 h=16 | x=393 y=813 w=25 h=16 | left edge at 393 px; nearest shared grid column 60 px (delta 333 px) |
| A1 | accept-as-legacy | - | x=653 y=112 w=172 h=33 | x=653 y=112 w=172 h=33 | left edge at 653 px; nearest shared grid column 986 px (delta 333 px) |
| A1 | accept-as-legacy | - | x=909 y=112 w=79 h=33 | x=909 y=112 w=79 h=33 | left edge at 909 px; nearest shared grid column 986 px (delta 77 px) |
| A1 | accept-as-legacy | - | x=914 y=112 w=74 h=33 | x=914 y=112 w=74 h=33 | left edge at 914 px; nearest shared grid column 986 px (delta 72 px) |
| A2 | fix-later | - | x=0 y=56 w=1000 h=8 | x=0 y=56 w=1000 h=8 | gap 8 px vs section median 16 px (delta 8 px) |
| A2 | fix-later | - | x=0 y=71 w=1000 h=13 | x=0 y=71 w=1000 h=13 | gap 13 px vs section median 16 px (delta 3 px) |
| A2 | fix-later | - | x=0 y=145 w=1000 h=22 | x=0 y=145 w=1000 h=22 | gap 22 px vs section median 16 px (delta 6 px) |
| A2 | fix-later | - | x=0 y=177 w=1000 h=24 | x=0 y=177 w=1000 h=24 | gap 24 px vs section median 16 px (delta 8 px) |
| A2 | accept-as-legacy | - | x=0 y=306 w=1000 h=25 | x=0 y=306 w=1000 h=25 | gap 25 px vs section median 16 px (delta 9 px) |
| A2 | accept-as-legacy | - | x=0 y=341 w=1000 h=6 | x=0 y=341 w=1000 h=6 | gap 6 px vs section median 16 px (delta 10 px) |
| A2 | accept-as-legacy | - | x=0 y=397 w=1000 h=7 | x=0 y=397 w=1000 h=7 | gap 7 px vs section median 16 px (delta 9 px) |
| A2 | accept-as-legacy | - | x=0 y=414 w=1000 h=2 | x=0 y=414 w=1000 h=2 | gap 2 px vs section median 16 px (delta 14 px) |
| A2 | accept-as-legacy | - | x=0 y=480 w=1000 h=7 | x=0 y=480 w=1000 h=7 | gap 7 px vs section median 16 px (delta 9 px) |
| A2 | fix-later | - | x=0 y=801 w=1000 h=12 | x=0 y=801 w=1000 h=12 | gap 12 px vs section median 18 px (delta 6 px) |
| T1 | accept-as-legacy | - | x=14 y=90 w=8 h=4 | x=14 y=90 w=8 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=14 y=171 w=8 h=4 | x=14 y=171 w=8 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=14 y=334 w=8 h=4 | x=14 y=334 w=8 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| G1 | fix-later | - | x=12.0 y=328.0 w=85.0 h=15.0 | x=12 y=328 w=85 h=15 | Button 'Overdue' measures 15.0 window px on its min dimension (15.0 design-logical) |
| G2 | fix-later | - | x=0.0 y=98.0 w=1000.0 h=14.0 | x=0 y=98 w=1000 h=14 | off-ladder gap 14.0 window px (14.0 design-logical; nearest rung 12) between 'SectionHeader::disclosure-chevron' and 'Timer label' along the y axis |
| G2 | fix-later | - | x=0.0 y=137.0 w=1000.0 h=20.0 | x=0 y=137 w=1000 h=20 | off-ladder gap 20.0 window px (20.0 design-logical; nearest rung 16) between 'Alarm' and 'Habits' along the y axis |
| G2 | fix-later | - | x=0.0 y=179.0 w=1000.0 h=30.0 | x=0 y=179 w=1000 h=30 | off-ladder gap 30.0 window px (30.0 design-logical; nearest rung 32) between 'SectionHeader::disclosure-chevron' and 'Day review: done ✓' along the y axis |
| G2 | fix-later | - | x=0.0 y=243.0 w=1000.0 h=20.0 | x=0 y=243 w=1000 h=20 | off-ladder gap 20.0 window px (20.0 design-logical; nearest rung 16) between '2026-11-05 reviewed.' and 'Tracked' along the y axis |
| G2 | fix-later | - | x=0.0 y=341.5 w=1000.0 h=6.0 | x=0 y=342 w=1000 h=6 | off-ladder gap 5.5 window px (5.5 design-logical; nearest rung 4) between 'SectionHeader::disclosure-chevron' and 'TodaySectionBlock::row-viewport-clip' along the y axis |
| G2 | fix-later | - | x=0.0 y=380.0 w=1000.0 h=13.0 | x=0 y=380 w=1000 h=13 | off-ladder gap 13.0 window px (13.0 design-logical; nearest rung 12) between 'CheckBox::box' and 'TaskCard::deco-row' along the y axis |
| G2 | fix-later | - | x=0.0 y=456.0 w=1000.0 h=6.0 | x=0 y=456 w=1000 h=6 | off-ladder gap 6.0 window px (6.0 design-logical; nearest rung 4) between 'CheckBox::box' and 'TaskCard::deco-row' along the y axis |
| G2 | fix-later | - | x=332.0 y=0.0 w=20.0 h=900.0 | x=332 y=0 w=20 h=900 | off-ladder gap 20.0 window px (20.0 design-logical; nearest rung 16) between 'Today' and 'Toolbar::inbox-chip' along the x axis |
| G2 | fix-later | - | x=88.0 y=0.0 w=1.0 h=900.0 | x=88 y=0 w=1 h=900 | off-ladder gap 1.0 window px (1.0 design-logical; nearest rung 4) between '0' and '2' along the x axis |
| G2 | fix-later | - | x=97.0 y=0.0 w=3.0 h=900.0 | x=97 y=0 w=3 h=900 | off-ladder gap 3.0 window px (3.0 design-logical; nearest rung 4) between '2' and 'a very long ascii task title that overflows the card column width' along the x axis |
| G2 | fix-later | - | x=450.333 y=0.0 w=58.0 h=900.0 | x=450 y=0 w=58 h=900 | off-ladder gap 58.2 window px (58.2 design-logical; nearest rung 64) between 'in 10m · at 09:30' and 'Tracked today total' along the x axis |
| G2 | fix-later | - | x=770.75 y=0.0 w=62.0 h=900.0 | x=771 y=0 w=62 h=900 | off-ladder gap 62.1 window px (62.1 design-logical; nearest rung 64) between '12m 0s' and 'Alarm' along the x axis |

### `today-1.0-1500`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| A1 | fix-later | - | x=16 y=881 w=15 h=15 | x=16 y=881 w=15 h=15 | left edge at 16 px; nearest shared grid column 13 px (delta 3 px) |
| A1 | fix-later | - | x=45 y=850 w=17 h=13 | x=45 y=850 w=17 h=13 | left edge at 45 px; nearest shared grid column 48 px (delta 3 px) |
| A1 | accept-as-legacy | - | x=81 y=814 w=16 h=15 | x=81 y=814 w=16 h=15 | left edge at 81 px; nearest shared grid column 52 px (delta 29 px) |
| A1 | accept-as-legacy | - | x=217 y=814 w=44 h=15 | x=217 y=814 w=44 h=15 | left edge at 217 px; nearest shared grid column 52 px (delta 165 px) |
| A1 | accept-as-legacy | - | x=249 y=814 w=12 h=15 | x=249 y=814 w=12 h=15 | left edge at 249 px; nearest shared grid column 52 px (delta 197 px) |
| A1 | accept-as-legacy | - | x=335 y=814 w=12 h=15 | x=335 y=814 w=12 h=15 | left edge at 335 px; nearest shared grid column 52 px (delta 283 px) |
| A1 | accept-as-legacy | - | x=361 y=8 w=38 h=48 | x=361 y=8 w=38 h=48 | left edge at 361 px; nearest shared grid column 52 px (delta 309 px) |
| A1 | accept-as-legacy | - | x=380 y=814 w=38 h=15 | x=380 y=814 w=38 h=15 | left edge at 380 px; nearest shared grid column 52 px (delta 328 px) |
| A1 | accept-as-legacy | - | x=387 y=8 w=12 h=48 | x=387 y=8 w=12 h=48 | left edge at 387 px; nearest shared grid column 52 px (delta 335 px) |
| A1 | accept-as-legacy | - | x=393 y=814 w=25 h=15 | x=393 y=814 w=25 h=15 | left edge at 393 px; nearest shared grid column 52 px (delta 341 px) |
| A1 | accept-as-legacy | - | x=408 y=8 w=57 h=48 | x=408 y=8 w=57 h=48 | left edge at 408 px; nearest shared grid column 756 px (delta 348 px) |
| A1 | accept-as-legacy | - | x=499 y=112 w=479 h=33 | x=499 y=112 w=479 h=33 | left edge at 499 px; nearest shared grid column 756 px (delta 257 px) |
| A1 | accept-as-legacy | - | x=765 y=225 w=14 h=66 | x=765 y=225 w=14 h=66 | left edge at 765 px; nearest shared grid column 756 px (delta 9 px) |
| A1 | accept-as-legacy | - | x=851 y=296 w=32 h=78 | x=851 y=296 w=32 h=78 | left edge at 851 px; nearest shared grid column 756 px (delta 95 px) |
| A1 | accept-as-legacy | - | x=986 y=112 w=256 h=33 | x=986 y=112 w=256 h=33 | left edge at 986 px; nearest shared grid column 756 px (delta 230 px) |
| A1 | accept-as-legacy | - | x=1367 y=112 w=121 h=33 | x=1367 y=112 w=121 h=33 | left edge at 1367 px; nearest shared grid column 1486 px (delta 119 px) |
| A2 | fix-later | - | x=0 y=56 w=1500 h=8 | x=0 y=56 w=1500 h=8 | gap 8 px vs section median 16 px (delta 8 px) |
| A2 | accept-as-legacy | - | x=0 y=200 w=1500 h=25 | x=0 y=200 w=1500 h=25 | gap 25 px vs section median 16 px (delta 9 px) |
| A2 | accept-as-legacy | - | x=0 y=291 w=1500 h=5 | x=0 y=291 w=1500 h=5 | gap 5 px vs section median 16 px (delta 11 px) |
| A2 | fix-later | - | x=0 y=374 w=1500 h=8 | x=0 y=374 w=1500 h=8 | gap 8 px vs section median 16 px (delta 8 px) |
| A2 | fix-later | - | x=0 y=801 w=1500 h=13 | x=0 y=801 w=1500 h=13 | gap 13 px vs section median 18 px (delta 5 px) |
| A2 | fix-later | - | x=0 y=829 w=1500 h=21 | x=0 y=829 w=1500 h=21 | gap 21 px vs section median 18 px (delta 3 px) |
| T1 | accept-as-legacy | - | x=14 y=90 w=8 h=4 | x=14 y=90 w=8 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=14 y=228 w=8 h=4 | x=14 y=228 w=8 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=758 y=236 w=8 h=4 | x=758 y=236 w=8 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| G1 | fix-later | - | x=12.0 y=222.0 w=85.0 h=15.0 | x=12 y=222 w=85 h=15 | Button 'Overdue' measures 15.0 window px on its min dimension (15.0 design-logical) |
| G2 | fix-later | - | x=0.0 y=98.0 w=1500.0 h=14.0 | x=0 y=98 w=1500 h=14 | off-ladder gap 14.0 window px (14.0 design-logical; nearest rung 12) between 'SectionHeader::disclosure-chevron' and 'Timer label' along the y axis |
| G2 | fix-later | - | x=0.0 y=137.0 w=1500.0 h=20.0 | x=0 y=137 w=1500 h=20 | off-ladder gap 20.0 window px (20.0 design-logical; nearest rung 16) between 'Alarm' and 'Tracked' along the y axis |
| G2 | fix-later | - | x=0.0 y=287.0 w=1500.0 h=6.0 | x=0 y=287 w=1500 h=6 | off-ladder gap 6.0 window px (6.0 design-logical; nearest rung 4) between 'TaskCard::deco-row' and '2026-11-05 reviewed.' along the y axis |
| G2 | fix-later | - | x=0.0 y=350.0 w=1500.0 h=6.0 | x=0 y=350 w=1500 h=6 | off-ladder gap 6.0 window px (6.0 design-logical; nearest rung 4) between 'CheckBox::box' and 'TaskCard::deco-row' along the y axis |
| G2 | fix-later | - | x=457.0 y=0.0 w=20.0 h=900.0 | x=457 y=0 w=20 h=900 | off-ladder gap 20.0 window px (20.0 design-logical; nearest rung 16) between 'Today' and 'Toolbar::inbox-chip' along the x axis |
| G2 | fix-later | - | x=88.0 y=0.0 w=1.0 h=900.0 | x=88 y=0 w=1 h=900 | off-ladder gap 1.0 window px (1.0 design-logical; nearest rung 4) between '0' and '2' along the x axis |
| G2 | fix-later | - | x=97.0 y=0.0 w=3.0 h=900.0 | x=97 y=0 w=3 h=900 | off-ladder gap 3.0 window px (3.0 design-logical; nearest rung 4) between '2' and 'a very long ascii task title that overflows the card column width' along the x axis |

### `today-1.0-600`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| A1 | fix-later | - | x=74 y=64 w=22 h=720 | x=74 y=64 w=22 h=720 | left edge at 74 px; nearest shared grid column 71 px (delta 3 px) |
| A1 | accept-as-legacy | - | x=81 y=796 w=16 h=16 | x=81 y=796 w=16 h=16 | left edge at 81 px; nearest shared grid column 71 px (delta 10 px) |
| A1 | accept-as-legacy | - | x=212 y=864 w=71 h=32 | x=212 y=864 w=71 h=32 | left edge at 212 px; nearest shared grid column 71 px (delta 141 px) |
| A1 | accept-as-legacy | - | x=217 y=796 w=44 h=16 | x=217 y=796 w=44 h=16 | left edge at 217 px; nearest shared grid column 71 px (delta 146 px) |
| A1 | accept-as-legacy | - | x=249 y=796 w=12 h=16 | x=249 y=796 w=12 h=16 | left edge at 249 px; nearest shared grid column 367 px (delta 118 px) |
| A1 | accept-as-legacy | - | x=335 y=796 w=12 h=16 | x=335 y=796 w=12 h=16 | left edge at 335 px; nearest shared grid column 367 px (delta 32 px) |
| A1 | accept-as-legacy | - | x=380 y=796 w=46 h=16 | x=380 y=796 w=46 h=16 | left edge at 380 px; nearest shared grid column 369 px (delta 11 px) |
| A1 | accept-as-legacy | - | x=393 y=796 w=33 h=16 | x=393 y=796 w=33 h=16 | left edge at 393 px; nearest shared grid column 369 px (delta 24 px) |
| A1 | accept-as-legacy | - | x=462 y=8 w=12 h=48 | x=462 y=8 w=12 h=48 | left edge at 462 px; nearest shared grid column 437 px (delta 25 px) |
| A1 | accept-as-legacy | - | x=483 y=8 w=57 h=48 | x=483 y=8 w=57 h=48 | left edge at 483 px; nearest shared grid column 437 px (delta 46 px) |
| A2 | accept-as-legacy | - | x=0 y=56 w=600 h=8 | x=0 y=56 w=600 h=8 | gap 8 px vs section median 18 px (delta 10 px) |
| A2 | fix-later | - | x=0 y=784 w=600 h=12 | x=0 y=784 w=600 h=12 | gap 12 px vs section median 18 px (delta 6 px) |
| T1 | accept-as-legacy | - | x=14 y=90 w=8 h=4 | x=14 y=90 w=8 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=14 y=245 w=8 h=4 | x=14 y=245 w=8 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=14 y=408 w=8 h=4 | x=14 y=408 w=8 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | fix-later | - | x=16 y=864 w=32 h=32 | x=16 y=864 w=32 h=32 | text line height 32 px (1 component) → em ≈ 45.7 logical px; nearest ladder rung 30 px |
| G1 | fix-later | - | x=12.0 y=402.0 w=85.0 h=15.0 | x=12 y=402 w=85 h=15 | Button 'Overdue' measures 15.0 window px on its min dimension (15.0 design-logical) |
| G2 | fix-later | - | x=0.0 y=98.0 w=600.0 h=14.0 | x=0 y=98 w=600 h=14 | off-ladder gap 14.0 window px (14.0 design-logical; nearest rung 12) between 'SectionHeader::disclosure-chevron' and 'Timer label' along the y axis |
| G2 | fix-later | - | x=0.0 y=211.0 w=600.0 h=20.0 | x=0 y=211 w=600 h=20 | off-ladder gap 20.0 window px (20.0 design-logical; nearest rung 16) between 'Alarm' and 'Habits' along the y axis |
| G2 | fix-later | - | x=0.0 y=253.0 w=600.0 h=30.0 | x=0 y=253 w=600 h=30 | off-ladder gap 30.0 window px (30.0 design-logical; nearest rung 32) between 'SectionHeader::disclosure-chevron' and 'Day review: done ✓' along the y axis |
| G2 | fix-later | - | x=0.0 y=317.0 w=600.0 h=20.0 | x=0 y=317 w=600 h=20 | off-ladder gap 20.0 window px (20.0 design-logical; nearest rung 16) between '2026-11-05 reviewed.' and 'Tracked' along the y axis |
| G2 | fix-later | - | x=0.0 y=415.5 w=600.0 h=6.0 | x=0 y=416 w=600 h=6 | off-ladder gap 5.5 window px (5.5 design-logical; nearest rung 4) between 'SectionHeader::disclosure-chevron' and 'TodaySectionBlock::row-viewport-clip' along the y axis |
| G2 | fix-later | - | x=0.0 y=454.0 w=600.0 h=13.0 | x=0 y=454 w=600 h=13 | off-ladder gap 13.0 window px (13.0 design-logical; nearest rung 12) between 'CheckBox::box' and 'TaskCard::deco-row' along the y axis |
| G2 | fix-later | - | x=0.0 y=530.0 w=600.0 h=6.0 | x=0 y=530 w=600 h=6 | off-ladder gap 6.0 window px (6.0 design-logical; nearest rung 4) between 'CheckBox::box' and 'TaskCard::deco-row' along the y axis |
| G2 | fix-later | - | x=532.0 y=0.0 w=20.0 h=900.0 | x=532 y=0 w=20 h=900 | off-ladder gap 20.0 window px (20.0 design-logical; nearest rung 16) between 'Today' and 'Toolbar::menu-button' along the x axis |
| G2 | fix-later | - | x=88.0 y=0.0 w=1.0 h=900.0 | x=88 y=0 w=1 h=900 | off-ladder gap 1.0 window px (1.0 design-logical; nearest rung 4) between '0' and '2' along the x axis |
| G2 | fix-later | - | x=97.0 y=0.0 w=3.0 h=900.0 | x=97 y=0 w=3 h=900 | off-ladder gap 3.0 window px (3.0 design-logical; nearest rung 4) between '2' and 'a very long ascii task title that overflows the card column width' along the x axis |
| G2 | fix-later | - | x=470.75 y=0.0 w=45.0 h=900.0 | x=471 y=0 w=45 h=900 | off-ladder gap 45.2 window px (45.2 design-logical; nearest rung 48) between '12m 0s' and 'TimersSection::setter-button' along the x axis |

### `today-1.5-1000`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| A1 | accept-as-legacy | - | x=38 y=825 w=32 h=20 | x=25 y=550 w=21 h=13 | left edge at 38 px; nearest shared grid column 31 px (delta 7 px) |
| A1 | accept-as-legacy | - | x=122 y=771 w=23 h=24 | x=81 y=514 w=15 h=16 | left edge at 122 px; nearest shared grid column 107 px (delta 15 px) |
| A1 | accept-as-legacy | - | x=205 y=771 w=32 h=24 | x=137 y=514 w=21 h=16 | left edge at 205 px; nearest shared grid column 268 px (delta 63 px) |
| A1 | accept-as-legacy | - | x=230 y=12 w=56 h=72 | x=153 y=8 w=37 h=48 | left edge at 230 px; nearest shared grid column 268 px (delta 38 px) |
| A1 | accept-as-legacy | - | x=332 y=96 w=302 h=656 | x=221 y=64 w=201 h=437 | left edge at 332 px; nearest shared grid column 300 px (delta 32 px) |
| A1 | accept-as-legacy | - | x=373 y=771 w=19 h=24 | x=249 y=514 w=13 h=16 | left edge at 373 px; nearest shared grid column 300 px (delta 73 px) |
| A1 | accept-as-legacy | - | x=502 y=771 w=18 h=24 | x=335 y=514 w=12 h=16 | left edge at 502 px; nearest shared grid column 300 px (delta 202 px) |
| A1 | accept-as-legacy | - | x=571 y=771 w=56 h=24 | x=381 y=514 w=37 h=16 | left edge at 571 px; nearest shared grid column 300 px (delta 271 px) |
| A1 | accept-as-legacy | - | x=589 y=771 w=38 h=24 | x=393 y=514 w=25 h=16 | left edge at 589 px; nearest shared grid column 300 px (delta 289 px) |
| A1 | accept-as-legacy | - | x=646 y=96 w=175 h=656 | x=431 y=64 w=117 h=437 | left edge at 646 px; nearest shared grid column 979 px (delta 333 px) |
| A1 | accept-as-legacy | - | x=905 y=96 w=18 h=656 | x=603 y=64 w=12 h=437 | left edge at 905 px; nearest shared grid column 979 px (delta 74 px) |
| A2 | accept-as-legacy | - | x=0 y=84 w=1000 h=12 | x=0 y=56 w=667 h=8 | gap 12 px vs section median 27 px (delta 15 px) |
| A2 | fix-later | - | x=0 y=752 w=1000 h=19 | x=0 y=501 w=667 h=13 | gap 19 px vs section median 27 px (delta 8 px) |
| T1 | accept-as-legacy | - | x=60 y=131 w=3 h=3 | x=40 y=87 w=2 h=2 | text line height 3 px (1 component) → em ≈ 2.9 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=21 y=135 w=12 h=6 | x=14 y=90 w=8 h=4 | text line height 6 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=83 y=253 w=3 h=3 | x=55 y=169 w=2 h=2 | text line height 3 px (1 component) → em ≈ 2.9 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=21 y=257 w=12 h=6 | x=14 y=171 w=8 h=4 | text line height 6 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=95 y=317 w=3 h=3 | x=63 y=211 w=2 h=2 | text line height 3 px (1 component) → em ≈ 2.9 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=160 y=345 w=3 h=3 | x=107 y=230 w=2 h=2 | text line height 3 px (1 component) → em ≈ 2.9 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=21 y=493 w=12 h=6 | x=14 y=329 w=8 h=4 | text line height 6 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=188 y=774 w=8 h=3 | x=125 y=516 w=5 h=2 | text line height 3 px (2 components) → em ≈ 2.9 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=258 y=774 w=3 h=3 | x=172 y=516 w=2 h=2 | text line height 3 px (1 component) → em ≈ 2.9 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=624 y=774 w=3 h=3 | x=416 y=516 w=2 h=2 | text line height 3 px (1 component) → em ≈ 2.9 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=947 y=785 w=4 h=3 | x=631 y=523 w=3 h=2 | text line height 3 px (1 component) → em ≈ 2.9 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=947 y=839 w=4 h=3 | x=631 y=559 w=3 h=2 | text line height 3 px (1 component) → em ≈ 2.9 logical px; nearest ladder rung 11 px |
| G1 | fix-later | - | x=18.0 y=485.0 w=126.0 h=22.0 | x=12 y=323 w=84 h=15 | Button 'Overdue' measures 22.0 window px on its min dimension (14.7 design-logical) |
| G2 | fix-later | - | x=0.0 y=147.0 w=1000.0 h=21.0 | x=0 y=98 w=667 h=14 | off-ladder gap 21.0 window px (14.0 design-logical; nearest rung 12) between 'SectionHeader::disclosure-chevron' and 'Timer label' along the y axis |
| G2 | fix-later | - | x=0.0 y=206.0 w=1000.0 h=30.0 | x=0 y=137 w=667 h=20 | off-ladder gap 30.0 window px (20.0 design-logical; nearest rung 16) between 'Alarm' and 'Habits' along the y axis |
| G2 | fix-later | - | x=0.0 y=269.0 w=1000.0 h=45.0 | x=0 y=179 w=667 h=30 | off-ladder gap 45.0 window px (30.0 design-logical; nearest rung 32) between 'SectionHeader::disclosure-chevron' and 'Day review: done ✓' along the y axis |
| G2 | fix-later | - | x=0.0 y=505.0 w=1000.0 h=8.0 | x=0 y=337 w=667 h=5 | off-ladder gap 8.0 window px (5.3 design-logical; nearest rung 4) between 'SectionHeader::disclosure-chevron' and 'TodaySectionBlock::row-viewport-clip' along the y axis |
| G2 | fix-later | - | x=0.0 y=562.5 w=1000.0 h=20.0 | x=0 y=375 w=667 h=13 | off-ladder gap 19.5 window px (13.0 design-logical; nearest rung 12) between 'CheckBox::box' and 'TaskCard::deco-row' along the y axis |
| G2 | fix-later | - | x=0.0 y=675.5 w=1000.0 h=10.0 | x=0 y=450 w=667 h=7 | off-ladder gap 9.5 window px (6.3 design-logical; nearest rung 8) between 'CheckBox::box' and 'TaskCard::deco-row' along the y axis |
| G2 | fix-later | - | x=0.0 y=739.0 w=1000.0 h=13.0 | x=0 y=493 w=667 h=9 | off-ladder gap 13.0 window px (8.7 design-logical; nearest rung 8) between 'board › a' and 'Overdue tasks' along the y axis |
| G2 | fix-later | - | x=372.25 y=0.0 w=30.0 h=900.0 | x=248 y=0 w=20 h=600 | off-ladder gap 30.0 window px (20.0 design-logical; nearest rung 16) between 'Today' and 'Toolbar::inbox-chip' along the x axis |
| G2 | fix-later | - | x=131.0 y=0.0 w=2.0 h=900.0 | x=87 y=0 w=1 h=600 | off-ladder gap 2.0 window px (1.3 design-logical; nearest rung 4) between '0' and '2' along the x axis |
| G2 | fix-later | - | x=509.0 y=0.0 w=4.0 h=900.0 | x=339 y=0 w=3 h=600 | off-ladder gap 3.5 window px (2.3 design-logical; nearest rung 4) between 'in 10m · at 09:30' and 'Tracked today total' along the x axis |
| G2 | fix-later | - | x=781.25 y=0.0 w=52.0 h=900.0 | x=521 y=0 w=35 h=600 | off-ladder gap 51.8 window px (34.5 design-logical; nearest rung 32) between '12m 0s' and 'Alarm' along the x axis |

### `today-1.5-1500`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| A1 | fix-later | - | x=38 y=825 w=32 h=20 | x=25 y=550 w=21 h=13 | left edge at 38 px; nearest shared grid column 32 px (delta 6 px) |
| A1 | accept-as-legacy | - | x=122 y=771 w=23 h=24 | x=81 y=514 w=15 h=16 | left edge at 122 px; nearest shared grid column 75 px (delta 47 px) |
| A1 | accept-as-legacy | - | x=205 y=771 w=32 h=24 | x=137 y=514 w=21 h=16 | left edge at 205 px; nearest shared grid column 75 px (delta 130 px) |
| A1 | accept-as-legacy | - | x=355 y=12 w=56 h=72 | x=237 y=8 w=37 h=48 | left edge at 355 px; nearest shared grid column 499 px (delta 144 px) |
| A1 | accept-as-legacy | - | x=373 y=771 w=19 h=24 | x=249 y=514 w=13 h=16 | left edge at 373 px; nearest shared grid column 499 px (delta 126 px) |
| A1 | accept-as-legacy | - | x=393 y=12 w=18 h=72 | x=262 y=8 w=12 h=48 | left edge at 393 px; nearest shared grid column 499 px (delta 106 px) |
| A1 | accept-as-legacy | - | x=424 y=12 w=85 h=72 | x=283 y=8 w=57 h=48 | left edge at 424 px; nearest shared grid column 499 px (delta 75 px) |
| A1 | accept-as-legacy | - | x=571 y=771 w=56 h=24 | x=381 y=514 w=37 h=16 | left edge at 571 px; nearest shared grid column 502 px (delta 69 px) |
| A1 | accept-as-legacy | - | x=589 y=771 w=38 h=24 | x=393 y=514 w=25 h=16 | left edge at 589 px; nearest shared grid column 502 px (delta 87 px) |
| A1 | accept-as-legacy | - | x=772 y=337 w=21 h=222 | x=515 y=225 w=14 h=148 | left edge at 772 px; nearest shared grid column 502 px (delta 270 px) |
| A1 | accept-as-legacy | - | x=979 y=168 w=259 h=50 | x=653 y=112 w=173 h=33 | left edge at 979 px; nearest shared grid column 502 px (delta 477 px) |
| A1 | accept-as-legacy | - | x=1372 y=168 w=110 h=50 | x=915 y=112 w=73 h=33 | left edge at 1372 px; nearest shared grid column 1479 px (delta 107 px) |
| A2 | accept-as-legacy | - | x=0 y=84 w=1500 h=12 | x=0 y=56 w=1000 h=8 | gap 12 px vs section median 22 px (delta 10 px) |
| A2 | fix-later | - | x=0 y=256 w=1500 h=27 | x=0 y=171 w=1000 h=18 | gap 27 px vs section median 22 px (delta 5 px) |
| A2 | accept-as-legacy | - | x=0 y=300 w=1500 h=37 | x=0 y=200 w=1000 h=25 | gap 37 px vs section median 22 px (delta 15 px) |
| A2 | accept-as-legacy | - | x=0 y=559 w=1500 h=10 | x=0 y=373 w=1000 h=7 | gap 10 px vs section median 22 px (delta 12 px) |
| A2 | fix-later | - | x=0 y=752 w=1500 h=19 | x=0 y=501 w=1000 h=13 | gap 19 px vs section median 27 px (delta 8 px) |
| T1 | accept-as-legacy | - | x=60 y=131 w=3 h=3 | x=40 y=87 w=2 h=2 | text line height 3 px (1 component) → em ≈ 2.9 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=21 y=135 w=12 h=6 | x=14 y=90 w=8 h=4 | text line height 6 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=21 y=341 w=12 h=6 | x=14 y=227 w=8 h=4 | text line height 6 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=824 y=350 w=3 h=3 | x=549 y=233 w=2 h=2 | text line height 3 px (1 component) → em ≈ 2.9 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=762 y=354 w=12 h=6 | x=508 y=236 w=8 h=4 | text line height 6 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=836 y=414 w=3 h=3 | x=557 y=276 w=2 h=2 | text line height 3 px (1 component) → em ≈ 2.9 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=901 y=442 w=3 h=3 | x=601 y=295 w=2 h=2 | text line height 3 px (1 component) → em ≈ 2.9 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=188 y=774 w=8 h=3 | x=125 y=516 w=5 h=2 | text line height 3 px (2 components) → em ≈ 2.9 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=258 y=774 w=3 h=3 | x=172 y=516 w=2 h=2 | text line height 3 px (1 component) → em ≈ 2.9 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=624 y=774 w=3 h=3 | x=416 y=516 w=2 h=2 | text line height 3 px (1 component) → em ≈ 2.9 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=1447 y=785 w=4 h=3 | x=965 y=523 w=3 h=2 | text line height 3 px (1 component) → em ≈ 2.9 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=1447 y=839 w=4 h=3 | x=965 y=559 w=3 h=2 | text line height 3 px (1 component) → em ≈ 2.9 logical px; nearest ladder rung 11 px |
| G1 | fix-later | - | x=18.0 y=333.0 w=126.0 h=22.0 | x=12 y=222 w=84 h=15 | Button 'Overdue' measures 22.0 window px on its min dimension (14.7 design-logical) |
| G2 | fix-later | - | x=0.0 y=147.0 w=1500.0 h=21.0 | x=0 y=98 w=1000 h=14 | off-ladder gap 21.0 window px (14.0 design-logical; nearest rung 12) between 'SectionHeader::disclosure-chevron' and 'Timer label' along the y axis |
| G2 | fix-later | - | x=0.0 y=206.0 w=1500.0 h=30.0 | x=0 y=137 w=1000 h=20 | off-ladder gap 30.0 window px (20.0 design-logical; nearest rung 16) between 'Alarm' and 'Tracked' along the y axis |
| G2 | fix-later | - | x=0.0 y=410.5 w=1500.0 h=1.0 | x=0 y=274 w=1000 h=1 | off-ladder gap 0.5 window px (0.3 design-logical; nearest rung 4) between 'CheckBox::box' and 'Day review: done ✓' along the y axis |
| G2 | fix-later | - | x=0.0 y=430.0 w=1500.0 h=9.0 | x=0 y=287 w=1000 h=6 | off-ladder gap 9.0 window px (6.0 design-logical; nearest rung 4) between 'TaskCard::deco-row' and '2026-11-05 reviewed.' along the y axis |
| G2 | fix-later | - | x=0.0 y=523.5 w=1500.0 h=10.0 | x=0 y=349 w=1000 h=7 | off-ladder gap 9.5 window px (6.3 design-logical; nearest rung 8) between 'CheckBox::box' and 'TaskCard::deco-row' along the y axis |
| G2 | fix-later | - | x=497.25 y=0.0 w=30.0 h=900.0 | x=332 y=0 w=20 h=600 | off-ladder gap 30.0 window px (20.0 design-logical; nearest rung 16) between 'Today' and 'Toolbar::inbox-chip' along the x axis |
| G2 | fix-later | - | x=131.0 y=0.0 w=2.0 h=900.0 | x=87 y=0 w=1 h=600 | off-ladder gap 2.0 window px (1.3 design-logical; nearest rung 4) between '0' and '2' along the x axis |
| G2 | fix-later | - | x=675.6669999999999 y=0.0 w=83.0 h=900.0 | x=450 y=0 w=55 h=600 | off-ladder gap 83.3 window px (55.6 design-logical; nearest rung 48) between 'in 10m · at 09:30' and 'Habits' along the x axis |
| G2 | fix-later | - | x=868.0 y=0.0 w=111.0 h=900.0 | x=579 y=0 w=74 h=600 | off-ladder gap 111.3 window px (74.2 design-logical; nearest rung 64) between '0' and 'Insistence' along the x axis |
| G2 | fix-later | - | x=1156.25 y=0.0 w=93.0 h=900.0 | x=771 y=0 w=62 h=600 | off-ladder gap 93.4 window px (62.3 design-logical; nearest rung 64) between '12m 0s' and 'Alarm' along the x axis |

### `today-2.0-1000`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| A1 | accept-as-legacy | - | x=163 y=727 w=30 h=31 | x=82 y=364 w=15 h=16 | left edge at 163 px; nearest shared grid column 115 px (delta 48 px) |
| A1 | accept-as-legacy | - | x=223 y=16 w=75 h=96 | x=112 y=8 w=38 h=48 | left edge at 223 px; nearest shared grid column 312 px (delta 89 px) |
| A1 | accept-as-legacy | - | x=274 y=16 w=24 h=96 | x=137 y=8 w=12 h=48 | left edge at 274 px; nearest shared grid column 312 px (delta 38 px) |
| A1 | accept-as-legacy | - | x=498 y=727 w=25 h=31 | x=249 y=364 w=12 h=16 | left edge at 498 px; nearest shared grid column 316 px (delta 182 px) |
| A1 | accept-as-legacy | - | x=733 y=128 w=208 h=574 | x=366 y=64 w=104 h=287 | left edge at 733 px; nearest shared grid column 972 px (delta 239 px) |
| A2 | accept-as-legacy | - | x=0 y=112 w=1000 h=16 | x=0 y=56 w=500 h=8 | gap 16 px vs section median 37 px (delta 21 px) |
| A2 | accept-as-legacy | - | x=0 y=702 w=1000 h=25 | x=0 y=351 w=500 h=12 | gap 25 px vs section median 37 px (delta 12 px) |
| T1 | accept-as-legacy | - | x=80 y=174 w=4 h=4 | x=40 y=87 w=2 h=2 | text line height 4 px (1 component) → em ≈ 2.9 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=29 y=180 w=14 h=8 | x=14 y=90 w=7 h=4 | text line height 8 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=111 y=484 w=4 h=4 | x=56 y=242 w=2 h=2 | text line height 4 px (1 component) → em ≈ 2.9 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=29 y=490 w=14 h=8 | x=14 y=245 w=7 h=4 | text line height 8 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=127 y=571 w=4 h=3 | x=64 y=286 w=2 h=2 | text line height 3 px (1 component) → em ≈ 2.1 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=214 y=609 w=4 h=3 | x=107 y=304 w=2 h=2 | text line height 3 px (1 component) → em ≈ 2.1 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=282 y=624 w=3 h=4 | x=141 y=312 w=2 h=2 | text line height 4 px (1 component) → em ≈ 2.9 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=250 y=731 w=12 h=4 | x=125 y=366 w=6 h=2 | text line height 4 px (2 components) → em ≈ 2.9 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=344 y=731 w=5 h=4 | x=172 y=366 w=2 h=2 | text line height 4 px (1 component) → em ≈ 2.9 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=929 y=746 w=6 h=3 | x=464 y=373 w=3 h=2 | text line height 3 px (1 component) → em ≈ 2.1 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=597 y=748 w=21 h=5 | x=298 y=374 w=10 h=2 | text line height 5 px (3 components) → em ≈ 3.6 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=929 y=818 w=6 h=3 | x=464 y=409 w=3 h=2 | text line height 3 px (1 component) → em ≈ 2.1 logical px; nearest ladder rung 11 px |
| G2 | fix-later | - | x=0.0 y=196.0 w=1000.0 h=28.0 | x=0 y=98 w=500 h=14 | off-ladder gap 28.0 window px (14.0 design-logical; nearest rung 12) between 'SectionHeader::disclosure-chevron' and 'Timer label' along the y axis |
| G2 | fix-later | - | x=0.0 y=422.0 w=1000.0 h=40.0 | x=0 y=211 w=500 h=20 | off-ladder gap 40.0 window px (20.0 design-logical; nearest rung 16) between 'Alarm' and 'Habits' along the y axis |
| G2 | fix-later | - | x=0.0 y=506.0 w=1000.0 h=60.0 | x=0 y=253 w=500 h=30 | off-ladder gap 60.0 window px (30.0 design-logical; nearest rung 32) between 'SectionHeader::disclosure-chevron' and 'Day review: done ✓' along the y axis |
| G2 | fix-later | - | x=0.0 y=699.0 w=1000.0 h=3.0 | x=0 y=350 w=500 h=2 | off-ladder gap 3.0 window px (1.5 design-logical; nearest rung 4) between '12m 0s' and 'Overdue tasks' along the y axis |
| G2 | fix-later | - | x=413.0 y=0.0 w=40.0 h=900.0 | x=206 y=0 w=20 h=450 | off-ladder gap 40.0 window px (20.0 design-logical; nearest rung 16) between 'Today' and 'Toolbar::inbox-chip' along the x axis |
| G2 | fix-later | - | x=119.0 y=0.0 w=13.0 h=900.0 | x=60 y=0 w=6 h=450 | off-ladder gap 13.0 window px (6.5 design-logical; nearest rung 8) between 'Idle' and 'TrackedTodaySection::total-touch' along the x axis |
| G2 | fix-later | - | x=791.5 y=0.0 w=40.0 h=900.0 | x=396 y=0 w=20 h=450 | off-ladder gap 40.5 window px (20.2 design-logical; nearest rung 24) between '12m 0s' and 'TimersSection::setter-button' along the x axis |

### `today-2.0-1500`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| A1 | accept-as-legacy | - | x=163 y=727 w=30 h=31 | x=82 y=364 w=15 h=16 | left edge at 163 px; nearest shared grid column 105 px (delta 58 px) |
| A1 | accept-as-legacy | - | x=441 y=16 w=113 h=96 | x=220 y=8 w=56 h=48 | left edge at 441 px; nearest shared grid column 401 px (delta 40 px) |
| A1 | accept-as-legacy | - | x=780 y=128 w=27 h=574 | x=390 y=64 w=14 h=287 | left edge at 780 px; nearest shared grid column 762 px (delta 18 px) |
| A1 | accept-as-legacy | - | x=972 y=128 w=45 h=574 | x=486 y=64 w=22 h=287 | left edge at 972 px; nearest shared grid column 866 px (delta 106 px) |
| A2 | accept-as-legacy | - | x=0 y=112 w=1500 h=16 | x=0 y=56 w=750 h=8 | gap 16 px vs section median 37 px (delta 21 px) |
| A2 | accept-as-legacy | - | x=0 y=702 w=1500 h=25 | x=0 y=351 w=750 h=12 | gap 25 px vs section median 37 px (delta 12 px) |
| T1 | accept-as-legacy | - | x=80 y=174 w=4 h=4 | x=40 y=87 w=2 h=2 | text line height 4 px (1 component) → em ≈ 2.9 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=29 y=180 w=14 h=8 | x=14 y=90 w=7 h=4 | text line height 8 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=29 y=454 w=14 h=8 | x=14 y=227 w=7 h=4 | text line height 8 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=849 y=465 w=4 h=4 | x=424 y=232 w=2 h=2 | text line height 4 px (1 component) → em ≈ 2.9 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=767 y=471 w=14 h=8 | x=384 y=236 w=7 h=4 | text line height 8 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=865 y=552 w=4 h=3 | x=432 y=276 w=2 h=2 | text line height 3 px (1 component) → em ≈ 2.1 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=952 y=590 w=4 h=3 | x=476 y=295 w=2 h=2 | text line height 3 px (1 component) → em ≈ 2.1 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=1020 y=605 w=3 h=4 | x=510 y=302 w=2 h=2 | text line height 4 px (1 component) → em ≈ 2.9 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=250 y=731 w=12 h=4 | x=125 y=366 w=6 h=2 | text line height 4 px (2 components) → em ≈ 2.9 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=344 y=731 w=5 h=4 | x=172 y=366 w=2 h=2 | text line height 4 px (1 component) → em ≈ 2.9 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=832 y=731 w=5 h=4 | x=416 y=366 w=2 h=2 | text line height 4 px (1 component) → em ≈ 2.9 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=1429 y=746 w=6 h=3 | x=714 y=373 w=3 h=2 | text line height 3 px (1 component) → em ≈ 2.1 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=1429 y=818 w=6 h=3 | x=714 y=409 w=3 h=2 | text line height 3 px (1 component) → em ≈ 2.1 logical px; nearest ladder rung 11 px |
| G1 | fix-later | - | x=24.0 y=443.0 w=168.0 h=30.0 | x=12 y=222 w=84 h=15 | Button 'Overdue' measures 30.0 window px on its min dimension (15.0 design-logical) |
| G2 | fix-later | - | x=0.0 y=196.0 w=1500.0 h=28.0 | x=0 y=98 w=750 h=14 | off-ladder gap 28.0 window px (14.0 design-logical; nearest rung 12) between 'SectionHeader::disclosure-chevron' and 'Timer label' along the y axis |
| G2 | fix-later | - | x=0.0 y=274.0 w=1500.0 h=40.0 | x=0 y=137 w=750 h=20 | off-ladder gap 40.0 window px (20.0 design-logical; nearest rung 16) between 'Alarm' and 'Tracked' along the y axis |
| G2 | fix-later | - | x=0.0 y=546.5 w=1500.0 h=1.0 | x=0 y=273 w=750 h=0 | off-ladder gap 0.5 window px (0.2 design-logical; nearest rung 4) between 'CheckBox::box' and 'Day review: done ✓' along the y axis |
| G2 | fix-later | - | x=0.0 y=572.0 w=1500.0 h=13.0 | x=0 y=286 w=750 h=6 | off-ladder gap 13.0 window px (6.5 design-logical; nearest rung 8) between 'TaskCard::deco-row' and '2026-11-05 reviewed.' along the y axis |
| G2 | fix-later | - | x=0.0 y=697.0 w=1500.0 h=5.0 | x=0 y=348 w=750 h=2 | off-ladder gap 5.0 window px (2.5 design-logical; nearest rung 4) between 'CheckBox::box' and 'Overdue tasks' along the y axis |
| G2 | fix-later | - | x=538.0 y=0.0 w=40.0 h=900.0 | x=269 y=0 w=20 h=450 | off-ladder gap 40.0 window px (20.0 design-logical; nearest rung 16) between 'Today' and 'Toolbar::inbox-chip' along the x axis |
| G2 | fix-later | - | x=175.0 y=0.0 w=2.0 h=900.0 | x=88 y=0 w=1 h=450 | off-ladder gap 2.0 window px (1.0 design-logical; nearest rung 4) between '0' and '2' along the x axis |
| G2 | fix-later | - | x=734.0 y=0.0 w=28.0 h=900.0 | x=367 y=0 w=14 h=450 | off-ladder gap 28.0 window px (14.0 design-logical; nearest rung 12) between 'in 10m · at 09:30' and 'Habits' along the x axis |
| G2 | fix-later | - | x=1166.5 y=0.0 w=82.0 h=900.0 | x=583 y=0 w=41 h=450 | off-ladder gap 82.5 window px (41.2 design-logical; nearest rung 48) between '12m 0s' and 'Alarm' along the x axis |
| G3 | fix-later | - | x=24.0 y=443.0 w=1452.0 h=457.0 | x=12 y=222 w=726 h=228 | 'TodayView::grid' rect overflows the window — bottom by 2.0 window px (1.0 design-logical) |

### `today-3.0-1000`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| A1 | accept-as-legacy | - | x=36 y=192 w=90 h=412 | x=12 y=64 w=30 h=137 | left edge at 36 px; nearest shared grid column 181 px (delta 145 px) |
| A1 | accept-as-legacy | - | x=349 y=24 w=170 h=144 | x=116 y=8 w=57 h=48 | left edge at 349 px; nearest shared grid column 210 px (delta 139 px) |
| A2 | accept-as-legacy | - | x=0 y=168 w=1000 h=24 | x=0 y=56 w=333 h=8 | gap 24 px vs section median 56 px (delta 32 px) |
| A2 | accept-as-legacy | - | x=0 y=604 w=1000 h=37 | x=0 y=201 w=333 h=12 | gap 37 px vs section median 56 px (delta 19 px) |
| T1 | accept-as-legacy | - | x=884 y=54 w=28 h=3 | x=295 y=18 w=9 h=1 | text line height 3 px (1 component) → em ≈ 1.4 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=884 y=64 w=28 h=4 | x=295 y=21 w=9 h=1 | text line height 4 px (1 component) → em ≈ 1.9 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=884 y=75 w=28 h=3 | x=295 y=25 w=9 h=1 | text line height 3 px (1 component) → em ≈ 1.4 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=88 y=108 w=51 h=11 | x=29 y=36 w=17 h=4 | text line height 11 px (3 components) → em ≈ 5.2 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=785 y=253 w=10 h=4 | x=262 y=84 w=3 h=1 | text line height 4 px (1 component) → em ≈ 1.9 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=121 y=262 w=5 h=4 | x=40 y=87 w=2 h=1 | text line height 4 px (1 component) → em ≈ 1.9 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=43 y=270 w=22 h=12 | x=14 y=90 w=7 h=4 | text line height 12 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=689 y=592 w=104 h=12 | x=230 y=197 w=35 h=4 | text line height 12 px (5 components) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=376 y=647 w=16 h=6 | x=125 y=216 w=5 h=2 | text line height 6 px (2 components) → em ≈ 2.9 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=894 y=670 w=8 h=5 | x=298 y=223 w=3 h=2 | text line height 5 px (1 component) → em ≈ 2.4 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=894 y=778 w=8 h=5 | x=298 y=259 w=3 h=2 | text line height 5 px (1 component) → em ≈ 2.4 logical px; nearest ladder rung 11 px |
| Q1 | fix-now | - | x=553 y=23 w=16 h=42 | x=184 y=8 w=5 h=14 | ink RGB (65, 71, 88) on background RGB (47, 51, 62) → contrast 1.4:1; role class Body; scrim-recovered pair |

### `today-3.0-1500`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| A1 | accept-as-legacy | - | x=36 y=192 w=74 h=412 | x=12 y=64 w=25 h=137 | left edge at 36 px; nearest shared grid column 60 px (delta 24 px) |
| A1 | accept-as-legacy | - | x=46 y=192 w=64 h=412 | x=15 y=64 w=21 h=137 | left edge at 46 px; nearest shared grid column 60 px (delta 14 px) |
| A1 | accept-as-legacy | - | x=335 y=24 w=111 h=144 | x=112 y=8 w=37 h=48 | left edge at 335 px; nearest shared grid column 469 px (delta 134 px) |
| A1 | accept-as-legacy | - | x=497 y=192 w=438 h=412 | x=166 y=64 w=146 h=137 | left edge at 497 px; nearest shared grid column 474 px (delta 23 px) |
| A1 | accept-as-legacy | - | x=959 y=192 w=108 h=412 | x=320 y=64 w=36 h=137 | left edge at 959 px; nearest shared grid column 474 px (delta 485 px) |
| A1 | accept-as-legacy | - | x=1352 y=192 w=112 h=412 | x=451 y=64 w=37 h=137 | left edge at 1352 px; nearest shared grid column 474 px (delta 878 px) |
| A2 | accept-as-legacy | - | x=0 y=168 w=1500 h=24 | x=0 y=56 w=500 h=8 | gap 24 px vs section median 56 px (delta 32 px) |
| A2 | accept-as-legacy | - | x=0 y=604 w=1500 h=37 | x=0 y=201 w=500 h=12 | gap 37 px vs section median 56 px (delta 19 px) |
| T1 | accept-as-legacy | - | x=1384 y=54 w=28 h=3 | x=461 y=18 w=9 h=1 | text line height 3 px (1 component) → em ≈ 1.4 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=1384 y=64 w=28 h=4 | x=461 y=21 w=9 h=1 | text line height 4 px (1 component) → em ≈ 1.9 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=1384 y=75 w=28 h=3 | x=461 y=25 w=9 h=1 | text line height 3 px (1 component) → em ≈ 1.4 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=1285 y=253 w=10 h=4 | x=428 y=84 w=3 h=1 | text line height 4 px (1 component) → em ≈ 1.9 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=121 y=262 w=5 h=4 | x=40 y=87 w=2 h=1 | text line height 4 px (1 component) → em ≈ 1.9 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=43 y=270 w=22 h=12 | x=14 y=90 w=7 h=4 | text line height 12 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=376 y=647 w=16 h=6 | x=125 y=216 w=5 h=2 | text line height 6 px (2 components) → em ≈ 2.9 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=517 y=647 w=6 h=6 | x=172 y=216 w=2 h=2 | text line height 6 px (1 component) → em ≈ 2.9 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=1394 y=670 w=8 h=5 | x=465 y=223 w=3 h=2 | text line height 5 px (1 component) → em ≈ 2.4 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=896 y=673 w=30 h=7 | x=299 y=224 w=10 h=2 | text line height 7 px (3 components) → em ≈ 3.3 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=1394 y=778 w=8 h=5 | x=465 y=259 w=3 h=2 | text line height 5 px (1 component) → em ≈ 2.4 logical px; nearest ladder rung 11 px |

### `today-3.0-600`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| A1 | accept-as-legacy | - | x=36 y=192 w=90 h=360 | x=12 y=64 w=30 h=120 | left edge at 36 px; nearest shared grid column 171 px (delta 135 px) |
| A1 | accept-as-legacy | - | x=266 y=792 w=211 h=96 | x=89 y=264 w=70 h=32 | left edge at 266 px; nearest shared grid column 173 px (delta 93 px) |
| A1 | accept-as-legacy | - | x=311 y=24 w=170 h=144 | x=104 y=8 w=57 h=48 | left edge at 311 px; nearest shared grid column 173 px (delta 138 px) |
| A2 | accept-as-legacy | - | x=0 y=168 w=600 h=24 | x=0 y=56 w=200 h=8 | gap 24 px vs section median 56 px (delta 32 px) |
| A2 | accept-as-legacy | - | x=0 y=552 w=600 h=37 | x=0 y=184 w=200 h=12 | gap 37 px vs section median 56 px (delta 19 px) |
| A2 | accept-as-legacy | - | x=0 y=628 w=600 h=69 | x=0 y=209 w=200 h=23 | gap 69 px vs section median 56 px (delta 13 px) |
| T1 | accept-as-legacy | - | x=545 y=54 w=28 h=3 | x=182 y=18 w=9 h=1 | text line height 3 px (1 component) → em ≈ 1.4 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=545 y=64 w=28 h=4 | x=182 y=21 w=9 h=1 | text line height 4 px (1 component) → em ≈ 1.9 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=545 y=75 w=28 h=3 | x=182 y=25 w=9 h=1 | text line height 3 px (1 component) → em ≈ 1.4 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=53 y=108 w=51 h=11 | x=18 y=36 w=17 h=4 | text line height 11 px (3 components) → em ≈ 5.2 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=403 y=253 w=10 h=4 | x=134 y=84 w=3 h=1 | text line height 4 px (1 component) → em ≈ 1.9 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=121 y=262 w=5 h=4 | x=40 y=87 w=2 h=1 | text line height 4 px (1 component) → em ≈ 1.9 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=43 y=270 w=22 h=12 | x=14 y=90 w=7 h=4 | text line height 12 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=564 y=618 w=8 h=5 | x=188 y=206 w=3 h=2 | text line height 5 px (1 component) → em ≈ 2.4 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=75 y=621 w=30 h=7 | x=25 y=207 w=10 h=2 | text line height 7 px (3 components) → em ≈ 3.3 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=564 y=726 w=8 h=5 | x=188 y=242 w=3 h=2 | text line height 5 px (1 component) → em ≈ 2.4 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=75 y=729 w=30 h=7 | x=25 y=243 w=10 h=2 | text line height 7 px (3 components) → em ≈ 3.3 logical px; nearest ladder rung 11 px |
| T1 | fix-later | - | x=48 y=792 w=96 h=96 | x=16 y=264 w=32 h=32 | text line height 96 px (1 component) → em ≈ 45.7 logical px; nearest ladder rung 30 px |

### `today-empty-1.0-1000`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| A1 | fix-later | - | x=16 y=881 w=15 h=15 | x=16 y=881 w=15 h=15 | left edge at 16 px; nearest shared grid column 12 px (delta 4 px) |
| A1 | accept-as-legacy | - | x=64 y=201 w=67 h=50 | x=64 y=201 w=67 h=50 | left edge at 64 px; nearest shared grid column 50 px (delta 14 px) |
| A1 | accept-as-legacy | - | x=263 y=8 w=12 h=48 | x=263 y=8 w=12 h=48 | left edge at 263 px; nearest shared grid column 228 px (delta 35 px) |
| A1 | accept-as-legacy | - | x=284 y=8 w=57 h=48 | x=284 y=8 w=57 h=48 | left edge at 284 px; nearest shared grid column 228 px (delta 56 px) |
| A1 | accept-as-legacy | - | x=332 y=112 w=313 h=33 | x=332 y=112 w=313 h=33 | left edge at 332 px; nearest shared grid column 430 px (delta 98 px) |
| A1 | accept-as-legacy | - | x=355 y=294 w=74 h=12 | x=355 y=294 w=74 h=12 | left edge at 355 px; nearest shared grid column 430 px (delta 75 px) |
| A1 | accept-as-legacy | - | x=358 y=201 w=630 h=50 | x=358 y=201 w=630 h=50 | left edge at 358 px; nearest shared grid column 430 px (delta 72 px) |
| A1 | accept-as-legacy | - | x=388 y=201 w=600 h=50 | x=388 y=201 w=600 h=50 | left edge at 388 px; nearest shared grid column 430 px (delta 42 px) |
| A1 | accept-as-legacy | - | x=402 y=294 w=27 h=12 | x=402 y=294 w=27 h=12 | left edge at 402 px; nearest shared grid column 430 px (delta 28 px) |
| A1 | accept-as-legacy | - | x=471 y=267 w=19 h=16 | x=471 y=267 w=19 h=16 | left edge at 471 px; nearest shared grid column 505 px (delta 34 px) |
| A1 | accept-as-legacy | - | x=529 y=267 w=23 h=16 | x=529 y=267 w=23 h=16 | left edge at 529 px; nearest shared grid column 549 px (delta 20 px) |
| A1 | accept-as-legacy | - | x=653 y=112 w=172 h=33 | x=653 y=112 w=172 h=33 | left edge at 653 px; nearest shared grid column 549 px (delta 104 px) |
| A1 | accept-as-legacy | - | x=909 y=112 w=79 h=33 | x=909 y=112 w=79 h=33 | left edge at 909 px; nearest shared grid column 986 px (delta 77 px) |
| A1 | accept-as-legacy | - | x=914 y=112 w=74 h=33 | x=914 y=112 w=74 h=33 | left edge at 914 px; nearest shared grid column 986 px (delta 72 px) |
| A2 | fix-later | - | x=0 y=56 w=1000 h=8 | x=0 y=56 w=1000 h=8 | gap 8 px vs section median 16 px (delta 8 px) |
| A2 | fix-later | - | x=0 y=71 w=1000 h=13 | x=0 y=71 w=1000 h=13 | gap 13 px vs section median 16 px (delta 3 px) |
| A2 | fix-later | - | x=0 y=145 w=1000 h=22 | x=0 y=145 w=1000 h=22 | gap 22 px vs section median 16 px (delta 6 px) |
| A2 | fix-later | - | x=0 y=177 w=1000 h=24 | x=0 y=177 w=1000 h=24 | gap 24 px vs section median 16 px (delta 8 px) |
| A2 | fix-later | - | x=0 y=283 w=1000 h=11 | x=0 y=283 w=1000 h=11 | gap 11 px vs section median 16 px (delta 5 px) |
| T1 | accept-as-legacy | - | x=14 y=90 w=8 h=4 | x=14 y=90 w=8 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=14 y=171 w=8 h=4 | x=14 y=171 w=8 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |

### `today-habits-1.0-1000`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| A1 | fix-later | - | x=16 y=881 w=15 h=15 | x=16 y=881 w=15 h=15 | left edge at 16 px; nearest shared grid column 12 px (delta 4 px) |
| A1 | accept-as-legacy | - | x=68 y=193 w=52 h=41 | x=68 y=193 w=52 h=41 | left edge at 68 px; nearest shared grid column 58 px (delta 10 px) |
| A1 | fix-later | - | x=107 y=293 w=32 h=50 | x=107 y=293 w=32 h=50 | left edge at 107 px; nearest shared grid column 101 px (delta 6 px) |
| A1 | accept-as-legacy | - | x=236 y=8 w=38 h=48 | x=236 y=8 w=38 h=48 | left edge at 236 px; nearest shared grid column 101 px (delta 135 px) |
| A1 | accept-as-legacy | - | x=262 y=8 w=12 h=48 | x=262 y=8 w=12 h=48 | left edge at 262 px; nearest shared grid column 101 px (delta 161 px) |
| A1 | accept-as-legacy | - | x=283 y=8 w=57 h=48 | x=283 y=8 w=57 h=48 | left edge at 283 px; nearest shared grid column 430 px (delta 147 px) |
| A1 | accept-as-legacy | - | x=332 y=112 w=313 h=33 | x=332 y=112 w=313 h=33 | left edge at 332 px; nearest shared grid column 430 px (delta 98 px) |
| A1 | accept-as-legacy | - | x=355 y=386 w=74 h=12 | x=355 y=386 w=74 h=12 | left edge at 355 px; nearest shared grid column 430 px (delta 75 px) |
| A1 | accept-as-legacy | - | x=402 y=386 w=27 h=12 | x=402 y=386 w=27 h=12 | left edge at 402 px; nearest shared grid column 430 px (delta 28 px) |
| A1 | accept-as-legacy | - | x=471 y=359 w=19 h=16 | x=471 y=359 w=19 h=16 | left edge at 471 px; nearest shared grid column 505 px (delta 34 px) |
| A1 | fix-later | - | x=499 y=193 w=382 h=41 | x=499 y=193 w=382 h=41 | left edge at 499 px; nearest shared grid column 505 px (delta 6 px) |
| A1 | accept-as-legacy | - | x=529 y=359 w=23 h=16 | x=529 y=359 w=23 h=16 | left edge at 529 px; nearest shared grid column 549 px (delta 20 px) |
| A1 | accept-as-legacy | - | x=653 y=112 w=172 h=33 | x=653 y=112 w=172 h=33 | left edge at 653 px; nearest shared grid column 549 px (delta 104 px) |
| A1 | accept-as-legacy | - | x=893 y=193 w=23 h=41 | x=893 y=193 w=23 h=41 | left edge at 893 px; nearest shared grid column 986 px (delta 93 px) |
| A1 | accept-as-legacy | - | x=909 y=112 w=79 h=33 | x=909 y=112 w=79 h=33 | left edge at 909 px; nearest shared grid column 986 px (delta 77 px) |
| A1 | accept-as-legacy | - | x=914 y=112 w=74 h=33 | x=914 y=112 w=74 h=33 | left edge at 914 px; nearest shared grid column 986 px (delta 72 px) |
| A2 | fix-later | - | x=0 y=56 w=1000 h=8 | x=0 y=56 w=1000 h=8 | gap 8 px vs section median 16 px (delta 8 px) |
| A2 | fix-later | - | x=0 y=71 w=1000 h=13 | x=0 y=71 w=1000 h=13 | gap 13 px vs section median 16 px (delta 3 px) |
| A2 | fix-later | - | x=0 y=145 w=1000 h=22 | x=0 y=145 w=1000 h=22 | gap 22 px vs section median 16 px (delta 6 px) |
| A2 | accept-as-legacy | - | x=0 y=234 w=1000 h=4 | x=0 y=234 w=1000 h=4 | gap 4 px vs section median 16 px (delta 12 px) |
| A2 | fix-later | - | x=0 y=281 w=1000 h=12 | x=0 y=281 w=1000 h=12 | gap 12 px vs section median 16 px (delta 4 px) |
| A2 | fix-later | - | x=0 y=375 w=1000 h=11 | x=0 y=375 w=1000 h=11 | gap 11 px vs section median 16 px (delta 5 px) |
| T1 | accept-as-legacy | - | x=14 y=90 w=8 h=4 | x=14 y=90 w=8 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=14 y=171 w=8 h=4 | x=14 y=171 w=8 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | fix-later | - | x=893 y=198 w=23 h=33 | x=893 y=198 w=23 h=33 | text line height 33 px (1 component) → em ≈ 47.1 logical px; nearest ladder rung 30 px |
| Q1 | fix-now | - | x=10 y=191 w=12 h=12 | x=10 y=191 w=12 h=12 | ink RGB (27, 29, 36) on background RGB (29, 31, 38) → contrast 1.0:1; role class Body; scrim-recovered pair |
| Q1 | fix-now | - | x=978 y=191 w=12 h=12 | x=978 y=191 w=12 h=12 | ink RGB (27, 29, 36) on background RGB (29, 31, 38) → contrast 1.0:1; role class Body; scrim-recovered pair |
| Q1 | fix-now | - | x=10 y=224 w=12 h=12 | x=10 y=224 w=12 h=12 | ink RGB (27, 29, 36) on background RGB (29, 31, 38) → contrast 1.0:1; role class Body; scrim-recovered pair |
| Q1 | fix-now | - | x=978 y=224 w=12 h=12 | x=978 y=224 w=12 h=12 | ink RGB (27, 29, 36) on background RGB (29, 31, 38) → contrast 1.0:1; role class Body; scrim-recovered pair |

### `today-habits-kiosk-0.5-1000`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| A1 | fix-later | - | x=54 y=91 w=6 h=18 | x=108 y=182 w=12 h=36 | left edge at 54 px; nearest shared grid column 50 px (delta 4 px) |
| A1 | fix-later | - | x=65 y=57 w=17 h=7 | x=130 y=114 w=34 h=14 | left edge at 65 px; nearest shared grid column 61 px (delta 4 px) |
| A1 | accept-as-legacy | - | x=116 y=57 w=10 h=7 | x=232 y=114 w=20 h=14 | left edge at 116 px; nearest shared grid column 61 px (delta 55 px) |
| A1 | accept-as-legacy | - | x=159 y=57 w=17 h=7 | x=318 y=114 w=34 h=14 | left edge at 159 px; nearest shared grid column 61 px (delta 98 px) |
| A1 | accept-as-legacy | - | x=178 y=57 w=31 h=7 | x=356 y=114 w=62 h=14 | left edge at 178 px; nearest shared grid column 61 px (delta 117 px) |
| A1 | accept-as-legacy | - | x=182 y=57 w=27 h=7 | x=364 y=114 w=54 h=14 | left edge at 182 px; nearest shared grid column 61 px (delta 121 px) |
| A1 | accept-as-legacy | - | x=196 y=57 w=13 h=7 | x=392 y=114 w=26 h=14 | left edge at 196 px; nearest shared grid column 61 px (delta 135 px) |
| A1 | accept-as-legacy | - | x=202 y=57 w=7 h=7 | x=404 y=114 w=14 h=14 | left edge at 202 px; nearest shared grid column 61 px (delta 141 px) |
| A1 | accept-as-legacy | - | x=211 y=57 w=9 h=7 | x=422 y=114 w=18 h=14 | left edge at 211 px; nearest shared grid column 61 px (delta 150 px) |
| A1 | accept-as-legacy | - | x=226 y=57 w=26 h=7 | x=452 y=114 w=52 h=14 | left edge at 226 px; nearest shared grid column 61 px (delta 165 px) |
| A1 | accept-as-legacy | - | x=451 y=186 w=19 h=7 | x=902 y=372 w=38 h=14 | left edge at 451 px; nearest shared grid column 468 px (delta 17 px) |
| A1 | fix-later | - | x=462 y=186 w=8 h=7 | x=924 y=372 w=16 h=14 | left edge at 462 px; nearest shared grid column 468 px (delta 6 px) |
| A1 | fix-later | - | x=485 y=4 w=6 h=24 | x=970 y=8 w=12 h=48 | left edge at 485 px; nearest shared grid column 491 px (delta 6 px) |
| A1 | fix-later | - | x=494 y=890 w=36 h=8 | x=988 y=1780 w=72 h=16 | left edge at 494 px; nearest shared grid column 491 px (delta 3 px) |
| A1 | fix-later | - | x=496 y=4 w=29 h=24 | x=992 y=8 w=58 h=48 | left edge at 496 px; nearest shared grid column 491 px (delta 5 px) |
| A1 | accept-as-legacy | - | x=499 y=91 w=441 h=18 | x=998 y=182 w=882 h=36 | left edge at 499 px; nearest shared grid column 491 px (delta 8 px) |
| A1 | accept-as-legacy | - | x=524 y=186 w=20 h=7 | x=1048 y=372 w=40 h=14 | left edge at 524 px; nearest shared grid column 491 px (delta 33 px) |
| A1 | accept-as-legacy | - | x=529 y=186 w=15 h=7 | x=1058 y=372 w=30 h=14 | left edge at 529 px; nearest shared grid column 491 px (delta 38 px) |
| A1 | accept-as-legacy | - | x=942 y=111 w=6 h=22 | x=1884 y=222 w=12 h=44 | left edge at 942 px; nearest shared grid column 999 px (delta 57 px) |
| A1 | accept-as-legacy | - | x=947 y=91 w=10 h=18 | x=1894 y=182 w=20 h=36 | left edge at 947 px; nearest shared grid column 999 px (delta 52 px) |
| A1 | accept-as-legacy | - | x=953 y=111 w=40 h=22 | x=1906 y=222 w=80 h=44 | left edge at 953 px; nearest shared grid column 999 px (delta 46 px) |
| A1 | accept-as-legacy | - | x=958 y=111 w=35 h=22 | x=1916 y=222 w=70 h=44 | left edge at 958 px; nearest shared grid column 999 px (delta 41 px) |
| A1 | accept-as-legacy | - | x=975 y=215 w=10 h=6 | x=1950 y=430 w=20 h=12 | left edge at 975 px; nearest shared grid column 999 px (delta 24 px) |
| A1 | accept-as-legacy | - | x=980 y=4 w=6 h=24 | x=1960 y=8 w=12 h=48 | left edge at 980 px; nearest shared grid column 999 px (delta 19 px) |
| A2 | fix-later | - | x=0 y=28 w=1000 h=4 | x=0 y=56 w=2000 h=8 | gap 4 px vs section median 8 px (delta 4 px) |
| A2 | fix-later | - | x=0 y=64 w=1000 h=11 | x=0 y=128 w=2000 h=22 | gap 11 px vs section median 8 px (delta 3 px) |
| A2 | fix-later | - | x=0 y=90 w=1000 h=1 | x=0 y=180 w=2000 h=2 | gap 1 px vs section median 8 px (delta 7 px) |
| A2 | fix-later | - | x=0 y=109 w=1000 h=2 | x=0 y=218 w=2000 h=4 | gap 2 px vs section median 8 px (delta 6 px) |
| A2 | fix-later | - | x=0 y=133 w=1000 h=11 | x=0 y=266 w=2000 h=22 | gap 11 px vs section median 8 px (delta 3 px) |
| A2 | fix-later | - | x=0 y=149 w=1000 h=5 | x=0 y=298 w=2000 h=10 | gap 5 px vs section median 8 px (delta 3 px) |
| A2 | fix-later | - | x=0 y=159 w=1000 h=14 | x=0 y=318 w=2000 h=28 | gap 14 px vs section median 8 px (delta 6 px) |
| A2 | fix-later | - | x=0 y=181 w=1000 h=5 | x=0 y=362 w=2000 h=10 | gap 5 px vs section median 8 px (delta 3 px) |

### `today-light-1.0-1000`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| A1 | fix-later | - | x=16 y=881 w=15 h=15 | x=16 y=881 w=15 h=15 | left edge at 16 px; nearest shared grid column 13 px (delta 3 px) |
| A1 | fix-later | - | x=45 y=849 w=17 h=14 | x=45 y=849 w=17 h=14 | left edge at 45 px; nearest shared grid column 42 px (delta 3 px) |
| A1 | fix-later | - | x=81 y=813 w=16 h=16 | x=81 y=813 w=16 h=16 | left edge at 81 px; nearest shared grid column 76 px (delta 5 px) |
| A1 | accept-as-legacy | - | x=101 y=423 w=23 h=53 | x=101 y=423 w=23 h=53 | left edge at 101 px; nearest shared grid column 76 px (delta 25 px) |
| A1 | accept-as-legacy | - | x=107 y=201 w=32 h=50 | x=107 y=201 w=32 h=50 | left edge at 107 px; nearest shared grid column 76 px (delta 31 px) |
| A1 | accept-as-legacy | - | x=214 y=354 w=39 h=32 | x=214 y=354 w=39 h=32 | left edge at 214 px; nearest shared grid column 227 px (delta 13 px) |
| A1 | accept-as-legacy | - | x=217 y=813 w=44 h=16 | x=217 y=813 w=44 h=16 | left edge at 217 px; nearest shared grid column 227 px (delta 10 px) |
| A1 | accept-as-legacy | - | x=236 y=24 w=38 h=19 | x=236 y=24 w=38 h=19 | left edge at 236 px; nearest shared grid column 227 px (delta 9 px) |
| A1 | accept-as-legacy | - | x=262 y=24 w=12 h=19 | x=262 y=24 w=12 h=19 | left edge at 262 px; nearest shared grid column 255 px (delta 7 px) |
| A1 | fix-later | - | x=344 y=112 w=17 h=33 | x=344 y=112 w=17 h=33 | left edge at 344 px; nearest shared grid column 341 px (delta 3 px) |
| A1 | accept-as-legacy | - | x=380 y=813 w=38 h=16 | x=380 y=813 w=38 h=16 | left edge at 380 px; nearest shared grid column 371 px (delta 9 px) |
| A1 | accept-as-legacy | - | x=393 y=813 w=25 h=16 | x=393 y=813 w=25 h=16 | left edge at 393 px; nearest shared grid column 371 px (delta 22 px) |
| A1 | accept-as-legacy | - | x=442 y=112 w=283 h=33 | x=442 y=112 w=283 h=33 | left edge at 442 px; nearest shared grid column 417 px (delta 25 px) |
| A1 | accept-as-legacy | - | x=476 y=354 w=27 h=32 | x=476 y=354 w=27 h=32 | left edge at 476 px; nearest shared grid column 417 px (delta 59 px) |
| A1 | accept-as-legacy | - | x=734 y=112 w=28 h=33 | x=734 y=112 w=28 h=33 | left edge at 734 px; nearest shared grid column 986 px (delta 252 px) |
| A1 | accept-as-legacy | - | x=740 y=112 w=22 h=33 | x=740 y=112 w=22 h=33 | left edge at 740 px; nearest shared grid column 986 px (delta 246 px) |
| A1 | accept-as-legacy | - | x=909 y=112 w=79 h=33 | x=909 y=112 w=79 h=33 | left edge at 909 px; nearest shared grid column 986 px (delta 77 px) |
| A1 | accept-as-legacy | - | x=914 y=112 w=74 h=33 | x=914 y=112 w=74 h=33 | left edge at 914 px; nearest shared grid column 986 px (delta 72 px) |
| A2 | accept-as-legacy | - | x=0 y=23 w=1000 h=1 | x=0 y=23 w=1000 h=1 | gap 1 px vs section median 16 px (delta 15 px) |
| A2 | fix-later | - | x=0 y=43 w=1000 h=10 | x=0 y=43 w=1000 h=10 | gap 10 px vs section median 16 px (delta 6 px) |
| A2 | fix-later | - | x=0 y=56 w=1000 h=8 | x=0 y=56 w=1000 h=8 | gap 8 px vs section median 16 px (delta 8 px) |
| A2 | fix-later | - | x=0 y=72 w=1000 h=12 | x=0 y=72 w=1000 h=12 | gap 12 px vs section median 16 px (delta 4 px) |
| A2 | fix-later | - | x=0 y=145 w=1000 h=22 | x=0 y=145 w=1000 h=22 | gap 22 px vs section median 16 px (delta 6 px) |
| A2 | fix-later | - | x=0 y=177 w=1000 h=24 | x=0 y=177 w=1000 h=24 | gap 24 px vs section median 16 px (delta 8 px) |
| A2 | accept-as-legacy | - | x=0 y=306 w=1000 h=25 | x=0 y=306 w=1000 h=25 | gap 25 px vs section median 16 px (delta 9 px) |
| A2 | fix-later | - | x=0 y=341 w=1000 h=13 | x=0 y=341 w=1000 h=13 | gap 13 px vs section median 16 px (delta 3 px) |
| A2 | fix-later | - | x=0 y=413 w=1000 h=10 | x=0 y=413 w=1000 h=10 | gap 10 px vs section median 16 px (delta 6 px) |
| A2 | fix-later | - | x=0 y=476 w=1000 h=11 | x=0 y=476 w=1000 h=11 | gap 11 px vs section median 16 px (delta 5 px) |
| A2 | fix-later | - | x=0 y=801 w=1000 h=12 | x=0 y=801 w=1000 h=12 | gap 12 px vs section median 18 px (delta 6 px) |
| T1 | accept-as-legacy | - | x=336 y=8 w=4 h=4 | x=336 y=8 w=4 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=336 y=52 w=4 h=4 | x=336 y=52 w=4 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=14 y=90 w=8 h=4 | x=14 y=90 w=8 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=653 y=112 w=4 h=4 | x=653 y=112 w=4 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=653 y=141 w=4 h=4 | x=653 y=141 w=4 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=14 y=171 w=8 h=4 | x=14 y=171 w=8 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=14 y=334 w=8 h=4 | x=14 y=334 w=8 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| Q1 | fix-now | - | x=758 y=121 w=6 h=15 | x=758 y=121 w=6 h=15 | ink RGB (111, 112, 112) on background RGB (238, 240, 242) → contrast 4.3:1; role class Body |
| Q1 | fix-now | - | x=964 y=165 w=12 h=12 | x=964 y=165 w=12 h=12 | ink RGB (85, 147, 110) on background RGB (255, 255, 255) → contrast 3.6:1; role class Body |
| Q1 | fix-now | - | x=918 y=811 w=16 h=16 | x=918 y=811 w=16 h=16 | ink RGB (165, 112, 76) on background RGB (255, 255, 255) → contrast 4.2:1; role class Body |
| Q1 | fix-now | - | x=918 y=847 w=16 h=16 | x=918 y=847 w=16 h=16 | ink RGB (165, 112, 76) on background RGB (255, 255, 255) → contrast 4.2:1; role class Body |

### `today-two-column-1.0-1600`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| A1 | fix-later | - | x=16 y=881 w=15 h=15 | x=16 y=881 w=15 h=15 | left edge at 16 px; nearest shared grid column 13 px (delta 3 px) |
| A1 | fix-later | - | x=25 y=850 w=37 h=12 | x=25 y=850 w=37 h=12 | left edge at 25 px; nearest shared grid column 21 px (delta 4 px) |
| A1 | fix-later | - | x=45 y=850 w=17 h=12 | x=45 y=850 w=17 h=12 | left edge at 45 px; nearest shared grid column 48 px (delta 3 px) |
| A1 | accept-as-legacy | - | x=81 y=814 w=16 h=15 | x=81 y=814 w=16 h=15 | left edge at 81 px; nearest shared grid column 52 px (delta 29 px) |
| A1 | accept-as-legacy | - | x=217 y=814 w=44 h=15 | x=217 y=814 w=44 h=15 | left edge at 217 px; nearest shared grid column 52 px (delta 165 px) |
| A1 | accept-as-legacy | - | x=249 y=814 w=12 h=15 | x=249 y=814 w=12 h=15 | left edge at 249 px; nearest shared grid column 433 px (delta 184 px) |
| A1 | accept-as-legacy | - | x=335 y=814 w=12 h=15 | x=335 y=814 w=12 h=15 | left edge at 335 px; nearest shared grid column 433 px (delta 98 px) |
| A1 | accept-as-legacy | - | x=380 y=814 w=38 h=15 | x=380 y=814 w=38 h=15 | left edge at 380 px; nearest shared grid column 433 px (delta 53 px) |
| A1 | accept-as-legacy | - | x=386 y=8 w=38 h=48 | x=386 y=8 w=38 h=48 | left edge at 386 px; nearest shared grid column 433 px (delta 47 px) |
| A1 | accept-as-legacy | - | x=393 y=814 w=25 h=15 | x=393 y=814 w=25 h=15 | left edge at 393 px; nearest shared grid column 433 px (delta 40 px) |
| A1 | accept-as-legacy | - | x=412 y=8 w=12 h=48 | x=412 y=8 w=12 h=48 | left edge at 412 px; nearest shared grid column 433 px (delta 21 px) |
| A1 | accept-as-legacy | - | x=532 y=112 w=513 h=33 | x=532 y=112 w=513 h=33 | left edge at 532 px; nearest shared grid column 433 px (delta 99 px) |
| A1 | accept-as-legacy | - | x=815 y=225 w=14 h=66 | x=815 y=225 w=14 h=66 | left edge at 815 px; nearest shared grid column 806 px (delta 9 px) |
| A1 | accept-as-legacy | - | x=901 y=296 w=32 h=78 | x=901 y=296 w=32 h=78 | left edge at 901 px; nearest shared grid column 806 px (delta 95 px) |
| A1 | accept-as-legacy | - | x=1053 y=112 w=272 h=33 | x=1053 y=112 w=272 h=33 | left edge at 1053 px; nearest shared grid column 806 px (delta 247 px) |
| A1 | accept-as-legacy | - | x=1459 y=112 w=129 h=33 | x=1459 y=112 w=129 h=33 | left edge at 1459 px; nearest shared grid column 1586 px (delta 127 px) |
| A1 | accept-as-legacy | - | x=1464 y=112 w=124 h=33 | x=1464 y=112 w=124 h=33 | left edge at 1464 px; nearest shared grid column 1586 px (delta 122 px) |
| A2 | fix-later | - | x=0 y=56 w=1600 h=8 | x=0 y=56 w=1600 h=8 | gap 8 px vs section median 16 px (delta 8 px) |
| A2 | accept-as-legacy | - | x=0 y=200 w=1600 h=25 | x=0 y=200 w=1600 h=25 | gap 25 px vs section median 16 px (delta 9 px) |
| A2 | accept-as-legacy | - | x=0 y=291 w=1600 h=5 | x=0 y=291 w=1600 h=5 | gap 5 px vs section median 16 px (delta 11 px) |
| A2 | fix-later | - | x=0 y=374 w=1600 h=8 | x=0 y=374 w=1600 h=8 | gap 8 px vs section median 16 px (delta 8 px) |
| A2 | fix-later | - | x=0 y=801 w=1600 h=13 | x=0 y=801 w=1600 h=13 | gap 13 px vs section median 19 px (delta 6 px) |
| T1 | accept-as-legacy | - | x=14 y=90 w=8 h=4 | x=14 y=90 w=8 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=14 y=228 w=8 h=4 | x=14 y=228 w=8 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=808 y=236 w=8 h=4 | x=808 y=236 w=8 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |

### `today-two-column-light-1.0-1600`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| A1 | fix-later | - | x=16 y=881 w=15 h=15 | x=16 y=881 w=15 h=15 | left edge at 16 px; nearest shared grid column 13 px (delta 3 px) |
| A1 | fix-later | - | x=33 y=123 w=32 h=12 | x=33 y=123 w=32 h=12 | left edge at 33 px; nearest shared grid column 30 px (delta 3 px) |
| A1 | fix-later | - | x=45 y=850 w=17 h=12 | x=45 y=850 w=17 h=12 | left edge at 45 px; nearest shared grid column 42 px (delta 3 px) |
| A1 | fix-later | - | x=81 y=814 w=16 h=15 | x=81 y=814 w=16 h=15 | left edge at 81 px; nearest shared grid column 76 px (delta 5 px) |
| A1 | accept-as-legacy | - | x=101 y=317 w=23 h=53 | x=101 y=317 w=23 h=53 | left edge at 101 px; nearest shared grid column 76 px (delta 25 px) |
| A1 | accept-as-legacy | - | x=214 y=248 w=39 h=41 | x=214 y=248 w=39 h=41 | left edge at 214 px; nearest shared grid column 249 px (delta 35 px) |
| A1 | accept-as-legacy | - | x=217 y=814 w=44 h=15 | x=217 y=814 w=44 h=15 | left edge at 217 px; nearest shared grid column 249 px (delta 32 px) |
| A1 | fix-later | - | x=380 y=814 w=38 h=15 | x=380 y=814 w=38 h=15 | left edge at 380 px; nearest shared grid column 377 px (delta 3 px) |
| A1 | accept-as-legacy | - | x=386 y=24 w=38 h=19 | x=386 y=24 w=38 h=19 | left edge at 386 px; nearest shared grid column 377 px (delta 9 px) |
| A1 | accept-as-legacy | - | x=393 y=814 w=25 h=15 | x=393 y=814 w=25 h=15 | left edge at 393 px; nearest shared grid column 377 px (delta 16 px) |
| A1 | fix-later | - | x=412 y=24 w=12 h=19 | x=412 y=24 w=12 h=19 | left edge at 412 px; nearest shared grid column 416 px (delta 4 px) |
| A1 | accept-as-legacy | - | x=476 y=248 w=27 h=41 | x=476 y=248 w=27 h=41 | left edge at 476 px; nearest shared grid column 417 px (delta 59 px) |
| A1 | accept-as-legacy | - | x=544 y=123 w=17 h=12 | x=544 y=123 w=17 h=12 | left edge at 544 px; nearest shared grid column 417 px (delta 127 px) |
| A1 | accept-as-legacy | - | x=571 y=123 w=48 h=12 | x=571 y=123 w=48 h=12 | left edge at 571 px; nearest shared grid column 417 px (delta 154 px) |
| A1 | accept-as-legacy | - | x=642 y=123 w=533 h=12 | x=642 y=123 w=533 h=12 | left edge at 642 px; nearest shared grid column 806 px (delta 164 px) |
| A1 | accept-as-legacy | - | x=815 y=248 w=75 h=41 | x=815 y=248 w=75 h=41 | left edge at 815 px; nearest shared grid column 806 px (delta 9 px) |
| A1 | accept-as-legacy | - | x=858 y=248 w=32 h=41 | x=858 y=248 w=32 h=41 | left edge at 858 px; nearest shared grid column 806 px (delta 52 px) |
| A1 | accept-as-legacy | - | x=1184 y=123 w=28 h=12 | x=1184 y=123 w=28 h=12 | left edge at 1184 px; nearest shared grid column 806 px (delta 378 px) |
| A1 | accept-as-legacy | - | x=1190 y=123 w=22 h=12 | x=1190 y=123 w=22 h=12 | left edge at 1190 px; nearest shared grid column 806 px (delta 384 px) |
| A1 | accept-as-legacy | - | x=1459 y=123 w=129 h=12 | x=1459 y=123 w=129 h=12 | left edge at 1459 px; nearest shared grid column 1586 px (delta 127 px) |
| A1 | accept-as-legacy | - | x=1464 y=123 w=124 h=12 | x=1464 y=123 w=124 h=12 | left edge at 1464 px; nearest shared grid column 1586 px (delta 122 px) |
| A2 | fix-later | - | x=0 y=23 w=1600 h=1 | x=0 y=23 w=1600 h=1 | gap 1 px vs section median 8 px (delta 7 px) |
| A2 | fix-later | - | x=0 y=43 w=1600 h=11 | x=0 y=43 w=1600 h=11 | gap 11 px vs section median 8 px (delta 3 px) |
| A2 | fix-later | - | x=0 y=69 w=1600 h=15 | x=0 y=69 w=1600 h=15 | gap 15 px vs section median 8 px (delta 7 px) |
| A2 | fix-later | - | x=0 y=96 w=1600 h=16 | x=0 y=96 w=1600 h=16 | gap 16 px vs section median 8 px (delta 8 px) |
| A2 | fix-later | - | x=0 y=145 w=1600 h=16 | x=0 y=145 w=1600 h=16 | gap 16 px vs section median 8 px (delta 8 px) |
| A2 | accept-as-legacy | - | x=0 y=171 w=1600 h=17 | x=0 y=171 w=1600 h=17 | gap 17 px vs section median 8 px (delta 9 px) |
| A2 | accept-as-legacy | - | x=0 y=199 w=1600 h=26 | x=0 y=199 w=1600 h=26 | gap 26 px vs section median 8 px (delta 18 px) |
| A2 | fix-later | - | x=0 y=307 w=1600 h=1 | x=0 y=307 w=1600 h=1 | gap 1 px vs section median 8 px (delta 7 px) |
| A2 | fix-later | - | x=0 y=316 w=1600 h=1 | x=0 y=316 w=1600 h=1 | gap 1 px vs section median 8 px (delta 7 px) |
| A2 | fix-later | - | x=0 y=370 w=1600 h=11 | x=0 y=370 w=1600 h=11 | gap 11 px vs section median 8 px (delta 3 px) |
| A2 | fix-later | - | x=0 y=801 w=1600 h=13 | x=0 y=801 w=1600 h=13 | gap 13 px vs section median 19 px (delta 6 px) |
| T1 | accept-as-legacy | - | x=486 y=8 w=4 h=4 | x=486 y=8 w=4 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=486 y=52 w=4 h=4 | x=486 y=52 w=4 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=14 y=90 w=8 h=4 | x=14 y=90 w=8 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=1053 y=112 w=4 h=4 | x=1053 y=112 w=4 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=1053 y=141 w=4 h=4 | x=1053 y=141 w=4 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=14 y=228 w=8 h=4 | x=14 y=228 w=8 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=808 y=236 w=8 h=4 | x=808 y=236 w=8 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| Q1 | fix-now | - | x=1208 y=121 w=6 h=15 | x=1208 y=121 w=6 h=15 | ink RGB (111, 112, 112) on background RGB (238, 240, 242) → contrast 4.3:1; role class Body |
| Q1 | fix-now | - | x=1564 y=230 w=12 h=12 | x=1564 y=230 w=12 h=12 | ink RGB (85, 147, 110) on background RGB (255, 255, 255) → contrast 3.6:1; role class Body |
| Q1 | fix-now | - | x=1518 y=811 w=16 h=16 | x=1518 y=811 w=16 h=16 | ink RGB (165, 112, 76) on background RGB (255, 255, 255) → contrast 4.2:1; role class Body |
| Q1 | fix-now | - | x=1518 y=847 w=16 h=16 | x=1518 y=847 w=16 h=16 | ink RGB (165, 112, 76) on background RGB (255, 255, 255) → contrast 4.2:1; role class Body |

### `track-entries-1.0-1000`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| A1 | fix-later | - | x=12 y=164 w=490 h=36 | x=12 y=164 w=490 h=36 | left edge at 12 px; nearest shared grid column 9 px (delta 3 px) |
| A1 | fix-later | - | x=16 y=881 w=15 h=15 | x=16 y=881 w=15 h=15 | left edge at 16 px; nearest shared grid column 22 px (delta 6 px) |
| A1 | accept-as-legacy | - | x=135 y=381 w=20 h=81 | x=135 y=381 w=20 h=81 | left edge at 135 px; nearest shared grid column 116 px (delta 19 px) |
| A1 | accept-as-legacy | - | x=158 y=381 w=15 h=81 | x=158 y=381 w=15 h=81 | left edge at 158 px; nearest shared grid column 170 px (delta 12 px) |
| A1 | accept-as-legacy | - | x=221 y=381 w=15 h=81 | x=221 y=381 w=15 h=81 | left edge at 221 px; nearest shared grid column 234 px (delta 13 px) |
| A1 | accept-as-legacy | - | x=347 y=8 w=13 h=48 | x=347 y=8 w=13 h=48 | left edge at 347 px; nearest shared grid column 357 px (delta 10 px) |
| A1 | accept-as-legacy | - | x=388 y=79 w=60 h=20 | x=388 y=79 w=60 h=20 | left edge at 388 px; nearest shared grid column 364 px (delta 24 px) |
| A1 | accept-as-legacy | - | x=435 y=79 w=13 h=20 | x=435 y=79 w=13 h=20 | left edge at 435 px; nearest shared grid column 364 px (delta 71 px) |
| A1 | accept-as-legacy | - | x=474 y=8 w=19 h=48 | x=474 y=8 w=19 h=48 | left edge at 474 px; nearest shared grid column 514 px (delta 40 px) |
| A1 | accept-as-legacy | - | x=562 y=79 w=19 h=20 | x=562 y=79 w=19 h=20 | left edge at 562 px; nearest shared grid column 515 px (delta 47 px) |
| A1 | fix-later | - | x=632 y=381 w=360 h=81 | x=632 y=381 w=360 h=81 | left edge at 632 px; nearest shared grid column 626 px (delta 6 px) |
| A2 | fix-later | - | x=0 y=56 w=1000 h=23 | x=0 y=56 w=1000 h=23 | gap 23 px vs section median 18 px (delta 5 px) |
| A2 | accept-as-legacy | - | x=0 y=128 w=1000 h=7 | x=0 y=128 w=1000 h=7 | gap 7 px vs section median 18 px (delta 11 px) |
| A2 | fix-later | - | x=0 y=200 w=1000 h=12 | x=0 y=200 w=1000 h=12 | gap 12 px vs section median 18 px (delta 6 px) |
| A2 | fix-later | - | x=0 y=245 w=1000 h=23 | x=0 y=245 w=1000 h=23 | gap 23 px vs section median 18 px (delta 5 px) |
| A2 | accept-as-legacy | - | x=0 y=277 w=1000 h=35 | x=0 y=277 w=1000 h=35 | gap 35 px vs section median 18 px (delta 17 px) |
| A2 | accept-as-legacy | - | x=0 y=313 w=1000 h=2 | x=0 y=313 w=1000 h=2 | gap 2 px vs section median 18 px (delta 16 px) |
| A2 | accept-as-legacy | - | x=0 y=317 w=1000 h=2 | x=0 y=317 w=1000 h=2 | gap 2 px vs section median 18 px (delta 16 px) |
| A2 | accept-as-legacy | - | x=0 y=320 w=1000 h=28 | x=0 y=320 w=1000 h=28 | gap 28 px vs section median 18 px (delta 10 px) |
| A2 | fix-later | - | x=0 y=462 w=1000 h=22 | x=0 y=462 w=1000 h=22 | gap 22 px vs section median 18 px (delta 4 px) |
| A2 | accept-as-legacy | - | x=0 y=493 w=1000 h=3 | x=0 y=493 w=1000 h=3 | gap 3 px vs section median 18 px (delta 15 px) |
| A2 | fix-later | - | x=0 y=869 w=1000 h=12 | x=0 y=869 w=1000 h=12 | gap 12 px vs section median 18 px (delta 6 px) |
| T1 | accept-as-legacy | - | x=164 y=23 w=9 h=4 | x=164 y=23 w=9 h=4 | text line height 4 px (2 components) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=233 y=23 w=4 h=4 | x=233 y=23 w=4 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | fix-later | - | x=335 y=23 w=73 h=17 | x=335 y=23 w=73 h=17 | text line height 17 px (6 components) → em ≈ 24.3 logical px; nearest ladder rung 20 px |
| T1 | accept-as-legacy | - | x=593 y=23 w=4 h=4 | x=593 y=23 w=4 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=252 y=79 w=10 h=4 | x=252 y=79 w=10 h=4 | text line height 4 px (2 components) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=322 y=79 w=4 h=4 | x=322 y=79 w=4 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | fix-later | - | x=423 y=79 w=73 h=17 | x=423 y=79 w=73 h=17 | text line height 17 px (6 components) → em ≈ 24.3 logical px; nearest ladder rung 20 px |
| T1 | accept-as-legacy | - | x=682 y=79 w=4 h=4 | x=682 y=79 w=4 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=20 y=83 w=4 h=6 | x=20 y=83 w=4 h=6 | text line height 6 px (1 component) → em ≈ 8.6 logical px; nearest ladder rung 11 px |
| T1 | fix-later | - | x=188 y=83 w=23 h=17 | x=188 y=83 w=23 h=17 | text line height 17 px (2 components) → em ≈ 24.3 logical px; nearest ladder rung 20 px |

### `widget-catalogue-0.5-500`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| M1 | fix-later | - | x=0 y=640 w=500 h=1 | x=0 y=1280 w=1000 h=2 | bottom margin 118.0 logical px (59 px at scale 0.5); nearest rung 96 px |
| M1 | fix-later | - | x=337 y=0 w=1 h=700 | x=674 y=0 w=2 h=1400 | right margin 324.0 logical px (162 px at scale 0.5); nearest rung 96 px |
| A1 | fix-later | - | x=21 y=230 w=7 h=61 | x=42 y=460 w=14 h=122 | left edge at 21 px; nearest shared grid column 19 px (delta 2 px) |
| A1 | accept-as-legacy | - | x=27 y=113 w=9 h=112 | x=54 y=226 w=18 h=224 | left edge at 27 px; nearest shared grid column 34 px (delta 7 px) |
| A1 | fix-later | - | x=82 y=113 w=7 h=112 | x=164 y=226 w=14 h=224 | left edge at 82 px; nearest shared grid column 86 px (delta 4 px) |
| A1 | fix-later | - | x=90 y=92 w=6 h=12 | x=180 y=184 w=12 h=24 | left edge at 90 px; nearest shared grid column 88 px (delta 2 px) |
| A1 | fix-later | - | x=108 y=92 w=6 h=12 | x=216 y=184 w=12 h=24 | left edge at 108 px; nearest shared grid column 110 px (delta 2 px) |
| A1 | fix-later | - | x=122 y=230 w=8 h=61 | x=244 y=460 w=16 h=122 | left edge at 122 px; nearest shared grid column 117 px (delta 5 px) |
| A1 | accept-as-legacy | - | x=152 y=8 w=14 h=79 | x=304 y=16 w=28 h=158 | left edge at 152 px; nearest shared grid column 138 px (delta 14 px) |
| A1 | accept-as-legacy | - | x=154 y=294 w=9 h=7 | x=308 y=588 w=18 h=14 | left edge at 154 px; nearest shared grid column 138 px (delta 16 px) |
| A1 | accept-as-legacy | - | x=167 y=8 w=21 h=79 | x=334 y=16 w=42 h=158 | left edge at 167 px; nearest shared grid column 186 px (delta 19 px) |
| A1 | fix-later | - | x=202 y=334 w=48 h=24 | x=404 y=668 w=96 h=48 | left edge at 202 px; nearest shared grid column 198 px (delta 4 px) |
| A1 | accept-as-legacy | - | x=206 y=230 w=21 h=61 | x=412 y=460 w=42 h=122 | left edge at 206 px; nearest shared grid column 198 px (delta 8 px) |
| A1 | accept-as-legacy | - | x=228 y=230 w=25 h=61 | x=456 y=460 w=50 h=122 | left edge at 228 px; nearest shared grid column 237 px (delta 9 px) |
| A1 | accept-as-legacy | - | x=246 y=8 w=7 h=79 | x=492 y=16 w=14 h=158 | left edge at 246 px; nearest shared grid column 238 px (delta 8 px) |
| A2 | fix-later | - | x=0 y=104 w=500 h=9 | x=0 y=208 w=1000 h=18 | gap 9 px vs section median 5 px (delta 4 px) |
| A2 | accept-as-legacy | - | x=0 y=318 w=500 h=16 | x=0 y=636 w=1000 h=32 | gap 16 px vs section median 5 px (delta 11 px) |
| A2 | accept-as-legacy | - | x=0 y=358 w=500 h=30 | x=0 y=716 w=1000 h=60 | gap 30 px vs section median 5 px (delta 25 px) |
| G1 | fix-later | - | x=194.0 y=474.0 w=90.0 h=12.0 | x=388 y=948 w=180 h=24 | Button 'Catalogue activation stop' measures 12.0 window px on its min dimension (24.0 design-logical) |
| G1 | fix-later | - | x=194.0 y=492.0 w=90.0 h=12.0 | x=388 y=984 w=180 h=24 | RadioButton 'Catalogue radio stop' measures 12.0 window px on its min dimension (24.0 design-logical) |
| G1 | fix-later | - | x=194.0 y=585.0 w=90.0 h=12.0 | x=388 y=1170 w=180 h=24 | Slider 'Hue' measures 12.0 window px on its min dimension (24.0 design-logical) |
| G1 | fix-later | - | x=194.0 y=231.5 w=90.0 h=13.0 | x=388 y=463 w=180 h=26 | Button 'Catalogue dropdown' measures 13.0 window px on its min dimension (26.0 design-logical) |
| G2 | fix-later | - | x=0.0 y=82.0 w=500.0 h=10.0 | x=0 y=164 w=1000 h=20 | off-ladder gap 10.0 window px (20.0 design-logical; nearest rung 16) between 'CheckBox::box' and 'demo badge' along the y axis |
| G2 | fix-later | - | x=0.0 y=257.0 w=500.0 h=21.0 | x=0 y=514 w=1000 h=42 | off-ladder gap 21.0 window px (42.0 design-logical; nearest rung 48) between 'Add a task to begin' and 'Catalogue row' along the y axis |
| G2 | fix-later | - | x=0.0 y=16.0 w=500.0 h=22.0 | x=0 y=32 w=1000 h=44 | off-ladder gap 22.0 window px (44.0 design-logical; nearest rung 48) between 'Catalogue notice' and 'Delete the demo task?' along the y axis |
| G2 | fix-later | - | x=0.0 y=62.0 w=500.0 h=10.0 | x=0 y=124 w=1000 h=20 | off-ladder gap 10.0 window px (20.0 design-logical; nearest rung 16) between 'Delete the demo task?' and 'Day' along the y axis |
| G2 | fix-later | - | x=0.0 y=81.0 w=500.0 h=31.0 | x=0 y=162 w=1000 h=62 | off-ladder gap 31.0 window px (62.0 design-logical; nearest rung 64) between 'Week' and 'Mood' along the y axis |
| G2 | fix-later | - | x=0.0 y=122.0 w=500.0 h=18.0 | x=0 y=244 w=1000 h=36 | off-ladder gap 18.0 window px (36.0 design-logical; nearest rung 32) between 'Mood' and 'Low' along the y axis |
| G2 | fix-later | - | x=0.0 y=150.5 w=500.0 h=14.0 | x=0 y=301 w=1000 h=28 | off-ladder gap 13.5 window px (27.0 design-logical; nearest rung 24) between 'Slider::track' and 'Catalogue field' along the y axis |
| G2 | fix-later | - | x=0.0 y=176.5 w=500.0 h=10.0 | x=0 y=353 w=1000 h=20 | off-ladder gap 9.5 window px (19.0 design-logical; nearest rung 16) between 'Type here' and 'Tipped field' along the y axis |
| G2 | fix-later | - | x=0.0 y=199.0 w=500.0 h=9.0 | x=0 y=398 w=1000 h=18 | off-ladder gap 9.0 window px (18.0 design-logical; nearest rung 16) between 'HH:MM' and 'Time' along the y axis |
| G2 | fix-later | - | x=0.0 y=221.0 w=500.0 h=9.0 | x=0 y=442 w=1000 h=18 | off-ladder gap 9.0 window px (18.0 design-logical; nearest rung 16) between 'HH:MM' and 'Catalogue editor' along the y axis |
| G2 | fix-later | - | x=0.0 y=258.5 w=500.0 h=26.0 | x=0 y=517 w=1000 h=52 | off-ladder gap 25.5 window px (51.0 design-logical; nearest rung 48) between 'MultiLineEditor::view-text' and 'Catalogue label' along the y axis |
| G2 | fix-later | - | x=0.0 y=36.0 w=500.0 h=18.0 | x=0 y=72 w=1000 h=36 | off-ladder gap 18.0 window px (36.0 design-logical; nearest rung 32) between 'CheckBox::box' and 'TaskCard::deco-row' along the y axis |
| G2 | fix-later | - | x=0.0 y=94.0 w=500.0 h=30.0 | x=0 y=188 w=1000 h=60 | off-ladder gap 30.0 window px (60.0 design-logical; nearest rung 64) between 'Catalogue list row two' and 'Shell row one' along the y axis |
| G2 | fix-later | - | x=0.0 y=140.0 w=500.0 h=14.0 | x=0 y=280 w=1000 h=28 | off-ladder gap 14.0 window px (28.0 design-logical; nearest rung 24) between 'Shell row one' and 'DropdownFlyout::flyout-row' along the y axis |
| G2 | fix-later | - | x=0.0 y=160.0 w=500.0 h=10.0 | x=0 y=320 w=1000 h=20 | off-ladder gap 10.0 window px (20.0 design-logical; nearest rung 16) between 'MenuRow::check-glyph' and 'DropdownFlyout::flyout-row' along the y axis |
| G2 | fix-later | - | x=0.0 y=181.0 w=500.0 h=11.0 | x=0 y=362 w=1000 h=22 | off-ladder gap 11.0 window px (22.0 design-logical; nearest rung 24) between 'MenuRow::leading-glyph-icon' and 'QuickListFlyout::flyout-row' along the y axis |
| G2 | fix-later | - | x=0.0 y=244.5 w=500.0 h=20.0 | x=0 y=489 w=1000 h=40 | off-ladder gap 19.5 window px (39.0 design-logical; nearest rung 32) between 'One' and 'ModalDialogHost::body' along the y axis |
| G2 | fix-later | - | x=0.0 y=273.0 w=500.0 h=1.0 | x=0 y=546 w=1000 h=2 | off-ladder gap 0.5 window px (1.0 design-logical; nearest rung 4) between 'ModalDialogHost::body' and 'DialogButton::btn' along the y axis |
| G2 | fix-later | - | x=184.0 y=0.0 w=10.0 h=700.0 | x=368 y=0 w=20 h=1400 | off-ladder gap 10.0 window px (20.0 design-logical; nearest rung 16) between 'Week' and 'Catalogue list row one' along the x axis |
| G2 | fix-later | - | x=76.0 y=0.0 w=10.0 h=700.0 | x=152 y=0 w=20 h=1400 | off-ladder gap 10.0 window px (20.0 design-logical; nearest rung 16) between 'meta' and 'Catalogue field' along the x axis |
| G2 | fix-later | - | x=72.0 y=0.0 w=14.0 h=700.0 | x=144 y=0 w=28 h=1400 | off-ladder gap 14.0 window px (28.0 design-logical; nearest rung 24) between 'Catalogue menu row' and 'LabeledValueRow::inner' along the x axis |

### `widget-catalogue-1.0-1000`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| M1 | fix-later | - | x=0 y=1280 w=1000 h=1 | x=0 y=1280 w=1000 h=1 | bottom margin 119.0 logical px (119 px at scale 1.0); nearest rung 96 px |
| M1 | fix-later | - | x=673 y=0 w=1 h=1400 | x=673 y=0 w=1 h=1400 | right margin 326.0 logical px (326 px at scale 1.0); nearest rung 96 px |
| A1 | accept-as-legacy | - | x=35 y=460 w=19 h=122 | x=35 y=460 w=19 h=122 | left edge at 35 px; nearest shared grid column 24 px (delta 11 px) |
| A1 | accept-as-legacy | - | x=43 y=606 w=33 h=30 | x=43 y=606 w=33 h=30 | left edge at 43 px; nearest shared grid column 24 px (delta 19 px) |
| A1 | accept-as-legacy | - | x=56 y=606 w=20 h=30 | x=56 y=606 w=20 h=30 | left edge at 56 px; nearest shared grid column 75 px (delta 19 px) |
| A1 | accept-as-legacy | - | x=108 y=460 w=14 h=122 | x=108 y=460 w=14 h=122 | left edge at 108 px; nearest shared grid column 97 px (delta 11 px) |
| A1 | accept-as-legacy | - | x=118 y=606 w=59 h=30 | x=118 y=606 w=59 h=30 | left edge at 118 px; nearest shared grid column 128 px (delta 10 px) |
| A1 | accept-as-legacy | - | x=162 y=227 w=14 h=222 | x=162 y=227 w=14 h=222 | left edge at 162 px; nearest shared grid column 170 px (delta 8 px) |
| A1 | accept-as-legacy | - | x=210 y=227 w=28 h=222 | x=210 y=227 w=28 h=222 | left edge at 210 px; nearest shared grid column 200 px (delta 10 px) |
| A1 | accept-as-legacy | - | x=274 y=776 w=96 h=48 | x=274 y=776 w=96 h=48 | left edge at 274 px; nearest shared grid column 250 px (delta 24 px) |
| A1 | accept-as-legacy | - | x=282 y=227 w=17 h=222 | x=282 y=227 w=17 h=222 | left edge at 282 px; nearest shared grid column 250 px (delta 32 px) |
| A1 | fix-later | - | x=394 y=776 w=96 h=48 | x=394 y=776 w=96 h=48 | left edge at 394 px; nearest shared grid column 388 px (delta 6 px) |
| A1 | accept-as-legacy | - | x=402 y=668 w=96 h=48 | x=402 y=668 w=96 h=48 | left edge at 402 px; nearest shared grid column 409 px (delta 7 px) |
| A1 | fix-later | - | x=514 y=16 w=52 h=157 | x=514 y=16 w=52 h=157 | left edge at 514 px; nearest shared grid column 518 px (delta 4 px) |
| A1 | accept-as-legacy | - | x=526 y=16 w=40 h=157 | x=526 y=16 w=40 h=157 | left edge at 526 px; nearest shared grid column 518 px (delta 8 px) |
| A1 | accept-as-legacy | - | x=546 y=460 w=20 h=122 | x=546 y=460 w=20 h=122 | left edge at 546 px; nearest shared grid column 518 px (delta 28 px) |
| A2 | fix-later | - | x=0 y=208 w=1000 h=19 | x=0 y=208 w=1000 h=19 | gap 19 px vs section median 11 px (delta 8 px) |
| A2 | fix-later | - | x=0 y=582 w=1000 h=4 | x=0 y=582 w=1000 h=4 | gap 4 px vs section median 11 px (delta 7 px) |
| A2 | fix-later | - | x=0 y=600 w=1000 h=6 | x=0 y=600 w=1000 h=6 | gap 6 px vs section median 11 px (delta 5 px) |
| A2 | accept-as-legacy | - | x=0 y=636 w=1000 h=32 | x=0 y=636 w=1000 h=32 | gap 32 px vs section median 11 px (delta 21 px) |
| A2 | accept-as-legacy | - | x=0 y=716 w=1000 h=60 | x=0 y=716 w=1000 h=60 | gap 60 px vs section median 11 px (delta 49 px) |
| A2 | fix-later | - | x=0 y=1089 w=1000 h=8 | x=0 y=1089 w=1000 h=8 | gap 8 px vs section median 4 px (delta 4 px) |
| A2 | fix-later | - | x=0 y=1193 w=1000 h=8 | x=0 y=1193 w=1000 h=8 | gap 8 px vs section median 4 px (delta 4 px) |
| T1 | fix-later | - | x=174 y=247 w=28 h=28 | x=174 y=247 w=28 h=28 | text line height 28 px (2 components) → em ≈ 40.0 logical px; nearest ladder rung 30 px |
| T1 | fix-later | - | x=210 y=247 w=28 h=28 | x=210 y=247 w=28 h=28 | text line height 28 px (2 components) → em ≈ 40.0 logical px; nearest ladder rung 30 px |
| T1 | fix-later | - | x=246 y=247 w=28 h=28 | x=246 y=247 w=28 h=28 | text line height 28 px (2 components) → em ≈ 40.0 logical px; nearest ladder rung 30 px |
| T1 | fix-later | - | x=282 y=247 w=28 h=28 | x=282 y=247 w=28 h=28 | text line height 28 px (2 components) → em ≈ 40.0 logical px; nearest ladder rung 30 px |
| T1 | fix-later | - | x=318 y=247 w=28 h=28 | x=318 y=247 w=28 h=28 | text line height 28 px (2 components) → em ≈ 40.0 logical px; nearest ladder rung 30 px |
| T1 | accept-as-legacy | - | x=352 y=428 w=8 h=4 | x=352 y=428 w=8 h=4 | text line height 4 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=61 y=473 w=3 h=3 | x=61 y=473 w=3 h=3 | text line height 3 px (1 component) → em ≈ 4.3 logical px; nearest ladder rung 11 px |
| T1 | fix-later | - | x=534 y=1057 w=32 h=32 | x=534 y=1057 w=32 h=32 | text line height 32 px (1 component) → em ≈ 45.7 logical px; nearest ladder rung 30 px |
| G1 | fix-later | - | x=386.0 y=948.0 w=180.0 h=24.0 | x=386 y=948 w=180 h=24 | Button 'Catalogue activation stop' measures 24.0 window px on its min dimension (24.0 design-logical) |
| G1 | fix-later | - | x=386.0 y=984.0 w=180.0 h=24.0 | x=386 y=984 w=180 h=24 | RadioButton 'Catalogue radio stop' measures 24.0 window px on its min dimension (24.0 design-logical) |
| G1 | fix-later | - | x=386.0 y=1169.0 w=180.0 h=24.0 | x=386 y=1169 w=180 h=24 | Slider 'Hue' measures 24.0 window px on its min dimension (24.0 design-logical) |
| G1 | fix-later | - | x=386.0 y=463.5 w=180.0 h=25.0 | x=386 y=464 w=180 h=25 | Button 'Catalogue dropdown' measures 25.0 window px on its min dimension (25.0 design-logical) |
| G2 | fix-later | - | x=0.0 y=164.0 w=1000.0 h=20.0 | x=0 y=164 w=1000 h=20 | off-ladder gap 20.0 window px (20.0 design-logical; nearest rung 16) between 'CheckBox::box' and 'demo badge' along the y axis |
| G2 | fix-later | - | x=0.0 y=513.5 w=1000.0 h=42.0 | x=0 y=514 w=1000 h=42 | off-ladder gap 42.5 window px (42.5 design-logical; nearest rung 48) between 'Add a task to begin' and 'Catalogue row' along the y axis |
| G2 | fix-later | - | x=0.0 y=31.0 w=1000.0 h=45.0 | x=0 y=31 w=1000 h=45 | off-ladder gap 45.0 window px (45.0 design-logical; nearest rung 48) between 'Catalogue notice' and 'Delete the demo task?' along the y axis |
| G2 | fix-later | - | x=0.0 y=124.0 w=1000.0 h=20.0 | x=0 y=124 w=1000 h=20 | off-ladder gap 20.0 window px (20.0 design-logical; nearest rung 16) between 'Delete the demo task?' and 'Day' along the y axis |
| G2 | fix-later | - | x=0.0 y=161.0 w=1000.0 h=63.0 | x=0 y=161 w=1000 h=63 | off-ladder gap 63.0 window px (63.0 design-logical; nearest rung 64) between 'Week' and 'Mood' along the y axis |
| G2 | fix-later | - | x=0.0 y=243.0 w=1000.0 h=36.0 | x=0 y=243 w=1000 h=36 | off-ladder gap 36.0 window px (36.0 design-logical; nearest rung 32) between 'Mood' and 'Low' along the y axis |
| G2 | fix-later | - | x=0.0 y=301.0 w=1000.0 h=27.0 | x=0 y=301 w=1000 h=27 | off-ladder gap 27.0 window px (27.0 design-logical; nearest rung 24) between 'Slider::track' and 'Catalogue field' along the y axis |
| G2 | fix-later | - | x=0.0 y=352.5 w=1000.0 h=20.0 | x=0 y=352 w=1000 h=20 | off-ladder gap 19.5 window px (19.5 design-logical; nearest rung 16) between 'Type here' and 'Tipped field' along the y axis |
| G2 | fix-later | - | x=0.0 y=397.0 w=1000.0 h=19.0 | x=0 y=397 w=1000 h=19 | off-ladder gap 19.0 window px (19.0 design-logical; nearest rung 16) between 'HH:MM' and 'Time' along the y axis |
| G2 | fix-later | - | x=0.0 y=441.0 w=1000.0 h=19.0 | x=0 y=441 w=1000 h=19 | off-ladder gap 19.0 window px (19.0 design-logical; nearest rung 16) between 'HH:MM' and 'Catalogue editor' along the y axis |
| G2 | fix-later | - | x=0.0 y=516.5 w=1000.0 h=52.0 | x=0 y=516 w=1000 h=52 | off-ladder gap 51.5 window px (51.5 design-logical; nearest rung 48) between 'MultiLineEditor::view-text' and 'Catalogue label' along the y axis |
| G2 | fix-later | - | x=0.0 y=72.0 w=1000.0 h=36.0 | x=0 y=72 w=1000 h=36 | off-ladder gap 36.0 window px (36.0 design-logical; nearest rung 32) between 'CheckBox::box' and 'TaskCard::deco-row' along the y axis |
| G2 | fix-later | - | x=0.0 y=188.0 w=1000.0 h=60.0 | x=0 y=188 w=1000 h=60 | off-ladder gap 60.0 window px (60.0 design-logical; nearest rung 64) between 'Catalogue list row two' and 'Shell row one' along the y axis |
| G2 | fix-later | - | x=0.0 y=280.0 w=1000.0 h=28.0 | x=0 y=280 w=1000 h=28 | off-ladder gap 28.0 window px (28.0 design-logical; nearest rung 24) between 'Shell row one' and 'DropdownFlyout::flyout-row' along the y axis |
| G2 | fix-later | - | x=0.0 y=320.0 w=1000.0 h=20.0 | x=0 y=320 w=1000 h=20 | off-ladder gap 20.0 window px (20.0 design-logical; nearest rung 16) between 'MenuRow::check-glyph' and 'DropdownFlyout::flyout-row' along the y axis |
| G2 | fix-later | - | x=0.0 y=362.0 w=1000.0 h=22.0 | x=0 y=362 w=1000 h=22 | off-ladder gap 22.0 window px (22.0 design-logical; nearest rung 24) between 'MenuRow::leading-glyph-icon' and 'QuickListFlyout::flyout-row' along the y axis |
| G2 | fix-later | - | x=0.0 y=488.5 w=1000.0 h=40.0 | x=0 y=488 w=1000 h=40 | off-ladder gap 39.5 window px (39.5 design-logical; nearest rung 32) between 'One' and 'ModalDialogHost::body' along the y axis |
| G2 | fix-later | - | x=0.0 y=545.0 w=1000.0 h=1.0 | x=0 y=545 w=1000 h=1 | off-ladder gap 0.5 window px (0.5 design-logical; nearest rung 4) between 'ModalDialogHost::body' and 'DialogButton::btn' along the y axis |
| G2 | fix-later | - | x=366.0 y=0.0 w=20.0 h=1400.0 | x=366 y=0 w=20 h=1400 | off-ladder gap 20.0 window px (20.0 design-logical; nearest rung 16) between 'Week' and 'Catalogue list row one' along the x axis |
| G2 | fix-later | - | x=150.0 y=0.0 w=20.0 h=1400.0 | x=150 y=0 w=20 h=1400 | off-ladder gap 20.0 window px (20.0 design-logical; nearest rung 16) between 'meta' and 'Catalogue field' along the x axis |
| G2 | fix-later | - | x=142.0 y=0.0 w=28.0 h=1400.0 | x=142 y=0 w=28 h=1400 | off-ladder gap 28.0 window px (28.0 design-logical; nearest rung 24) between 'Catalogue menu row' and 'LabeledValueRow::inner' along the x axis |

### `widget-catalogue-3.0-3000`

| invariant | grade | classification | region (phys px) | logical | metric |
|---|---|---|---|---|---|
| M1 | fix-later | - | x=0 y=3842 w=3000 h=1 | x=0 y=1281 w=1000 h=0 | bottom margin 119.0 logical px (357 px at scale 3.0); nearest rung 96 px |
| M1 | fix-later | - | x=2019 y=0 w=1 h=4200 | x=673 y=0 w=0 h=1400 | right margin 326.7 logical px (980 px at scale 3.0); nearest rung 96 px |
| A1 | accept-as-legacy | - | x=324 y=1380 w=54 h=360 | x=108 y=460 w=18 h=120 | left edge at 324 px; nearest shared grid column 259 px (delta 65 px) |
| A1 | accept-as-legacy | - | x=332 y=1380 w=46 h=360 | x=111 y=460 w=15 h=120 | left edge at 332 px; nearest shared grid column 259 px (delta 73 px) |
| A1 | accept-as-legacy | - | x=723 y=1380 w=47 h=360 | x=241 y=460 w=16 h=120 | left edge at 723 px; nearest shared grid column 748 px (delta 25 px) |
| A1 | accept-as-legacy | - | x=820 y=2328 w=288 h=144 | x=273 y=776 w=96 h=48 | left edge at 820 px; nearest shared grid column 748 px (delta 72 px) |
| A1 | accept-as-legacy | - | x=1180 y=2328 w=288 h=144 | x=393 y=776 w=96 h=48 | left edge at 1180 px; nearest shared grid column 1156 px (delta 24 px) |
| A1 | accept-as-legacy | - | x=1204 y=2004 w=288 h=144 | x=401 y=668 w=96 h=48 | left edge at 1204 px; nearest shared grid column 1156 px (delta 48 px) |
| A1 | accept-as-legacy | - | x=1228 y=1380 w=75 h=360 | x=409 y=460 w=25 h=120 | left edge at 1228 px; nearest shared grid column 1156 px (delta 72 px) |
| A1 | accept-as-legacy | - | x=1527 y=48 w=169 h=462 | x=509 y=16 w=56 h=154 | left edge at 1527 px; nearest shared grid column 1552 px (delta 25 px) |
| A1 | accept-as-legacy | - | x=1636 y=1380 w=60 h=360 | x=545 y=460 w=20 h=120 | left edge at 1636 px; nearest shared grid column 1553 px (delta 83 px) |
| A2 | accept-as-legacy | - | x=0 y=510 w=3000 h=4 | x=0 y=170 w=1000 h=1 | gap 4 px vs section median 23 px (delta 19 px) |
| A2 | accept-as-legacy | - | x=0 y=517 w=3000 h=35 | x=0 y=172 w=1000 h=12 | gap 35 px vs section median 23 px (delta 12 px) |
| A2 | accept-as-legacy | - | x=0 y=624 w=3000 h=59 | x=0 y=208 w=1000 h=20 | gap 59 px vs section median 23 px (delta 36 px) |
| A2 | accept-as-legacy | - | x=0 y=685 w=3000 h=4 | x=0 y=228 w=1000 h=1 | gap 4 px vs section median 23 px (delta 19 px) |
| A2 | accept-as-legacy | - | x=0 y=1347 w=3000 h=33 | x=0 y=449 w=1000 h=11 | gap 33 px vs section median 23 px (delta 10 px) |
| A2 | accept-as-legacy | - | x=0 y=1740 w=3000 h=3 | x=0 y=580 w=1000 h=1 | gap 3 px vs section median 23 px (delta 20 px) |
| A2 | accept-as-legacy | - | x=0 y=1745 w=3000 h=13 | x=0 y=582 w=1000 h=4 | gap 13 px vs section median 23 px (delta 10 px) |
| A2 | accept-as-legacy | - | x=0 y=1790 w=3000 h=4 | x=0 y=597 w=1000 h=1 | gap 4 px vs section median 23 px (delta 19 px) |
| A2 | accept-as-legacy | - | x=0 y=1908 w=3000 h=96 | x=0 y=636 w=1000 h=32 | gap 96 px vs section median 23 px (delta 73 px) |
| A2 | accept-as-legacy | - | x=0 y=2148 w=3000 h=180 | x=0 y=716 w=1000 h=60 | gap 180 px vs section median 23 px (delta 157 px) |
| A2 | accept-as-legacy | - | x=0 y=3267 w=3000 h=24 | x=0 y=1089 w=1000 h=8 | gap 24 px vs section median 13 px (delta 11 px) |
| A2 | accept-as-legacy | - | x=0 y=3579 w=3000 h=24 | x=0 y=1193 w=1000 h=8 | gap 24 px vs section median 13 px (delta 11 px) |
| T1 | accept-as-legacy | - | x=748 y=56 w=5 h=5 | x=249 y=19 w=2 h=2 | text line height 5 px (1 component) → em ≈ 2.4 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=246 y=72 w=28 h=3 | x=82 y=24 w=9 h=1 | text line height 3 px (1 component) → em ≈ 1.4 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=246 y=82 w=28 h=4 | x=82 y=27 w=9 h=1 | text line height 4 px (1 component) → em ≈ 1.9 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=246 y=93 w=28 h=3 | x=82 y=31 w=9 h=1 | text line height 3 px (1 component) → em ≈ 1.4 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=76 y=186 w=28 h=3 | x=25 y=62 w=9 h=1 | text line height 3 px (1 component) → em ≈ 1.4 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=76 y=196 w=28 h=4 | x=25 y=65 w=9 h=1 | text line height 4 px (1 component) → em ≈ 1.9 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=76 y=207 w=28 h=3 | x=25 y=69 w=9 h=1 | text line height 3 px (1 component) → em ≈ 1.4 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=851 y=308 w=26 h=6 | x=284 y=103 w=9 h=2 | text line height 6 px (3 components) → em ≈ 2.9 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=1382 y=381 w=6 h=6 | x=461 y=127 w=2 h=2 | text line height 6 px (1 component) → em ≈ 2.9 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=1382 y=477 w=6 h=6 | x=461 y=159 w=2 h=2 | text line height 6 px (1 component) → em ≈ 2.9 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=536 y=570 w=28 h=3 | x=179 y=190 w=9 h=1 | text line height 3 px (1 component) → em ≈ 1.4 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=644 y=570 w=28 h=3 | x=215 y=190 w=9 h=1 | text line height 3 px (1 component) → em ≈ 1.4 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=536 y=580 w=28 h=4 | x=179 y=193 w=9 h=1 | text line height 4 px (1 component) → em ≈ 1.9 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=644 y=580 w=28 h=4 | x=215 y=193 w=9 h=1 | text line height 4 px (1 component) → em ≈ 1.9 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=536 y=591 w=28 h=3 | x=179 y=197 w=9 h=1 | text line height 3 px (1 component) → em ≈ 1.4 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=644 y=591 w=28 h=3 | x=215 y=197 w=9 h=1 | text line height 3 px (1 component) → em ≈ 1.4 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=270 y=682 w=5 h=5 | x=90 y=227 w=2 h=2 | text line height 5 px (1 component) → em ≈ 2.4 logical px; nearest ladder rung 11 px |
| T1 | fix-later | - | x=520 y=740 w=84 h=84 | x=173 y=247 w=28 h=28 | text line height 84 px (2 components) → em ≈ 40.0 logical px; nearest ladder rung 30 px |
| T1 | fix-later | - | x=628 y=740 w=84 h=84 | x=209 y=247 w=28 h=28 | text line height 84 px (2 components) → em ≈ 40.0 logical px; nearest ladder rung 30 px |
| T1 | fix-later | - | x=736 y=740 w=84 h=84 | x=245 y=247 w=28 h=28 | text line height 84 px (2 components) → em ≈ 40.0 logical px; nearest ladder rung 30 px |
| T1 | fix-later | - | x=844 y=740 w=84 h=84 | x=281 y=247 w=28 h=28 | text line height 84 px (2 components) → em ≈ 40.0 logical px; nearest ladder rung 30 px |
| T1 | fix-later | - | x=952 y=740 w=84 h=84 | x=317 y=247 w=28 h=28 | text line height 84 px (2 components) → em ≈ 40.0 logical px; nearest ladder rung 30 px |
| T1 | accept-as-legacy | - | x=175 y=790 w=5 h=4 | x=58 y=263 w=2 h=1 | text line height 4 px (1 component) → em ≈ 1.9 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=1058 y=844 w=5 h=4 | x=353 y=281 w=2 h=1 | text line height 4 px (1 component) → em ≈ 1.9 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=306 y=1234 w=5 h=4 | x=102 y=411 w=2 h=1 | text line height 4 px (1 component) → em ≈ 1.9 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=1055 y=1284 w=22 h=12 | x=352 y=428 w=7 h=4 | text line height 12 px (1 component) → em ≈ 5.7 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=838 y=1288 w=24 h=4 | x=279 y=429 w=8 h=1 | text line height 4 px (1 component) → em ≈ 1.9 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=182 y=1422 w=8 h=7 | x=61 y=474 w=3 h=2 | text line height 7 px (1 component) → em ≈ 3.3 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=396 y=1503 w=5 h=4 | x=132 y=501 w=2 h=1 | text line height 4 px (1 component) → em ≈ 1.9 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=1446 y=1593 w=6 h=6 | x=482 y=531 w=2 h=2 | text line height 6 px (1 component) → em ≈ 2.9 logical px; nearest ladder rung 11 px |
| T1 | accept-as-legacy | - | x=289 y=1713 w=30 h=7 | x=96 y=571 w=10 h=2 | text line height 7 px (3 components) → em ≈ 3.3 logical px; nearest ladder rung 11 px |
| T1 | fix-later | - | x=1600 y=3170 w=96 h=96 | x=533 y=1057 w=32 h=32 | text line height 96 px (1 component) → em ≈ 45.7 logical px; nearest ladder rung 30 px |
| G1 | fix-later | - | x=1156.0 y=2844.0 w=540.0 h=72.0 | x=385 y=948 w=180 h=24 | Button 'Catalogue activation stop' measures 72.0 window px on its min dimension (24.0 design-logical) |
| G1 | fix-later | - | x=1156.0 y=2952.0 w=540.0 h=72.0 | x=385 y=984 w=180 h=24 | RadioButton 'Catalogue radio stop' measures 72.0 window px on its min dimension (24.0 design-logical) |
| G1 | fix-later | - | x=1156.0 y=3507.0 w=540.0 h=72.0 | x=385 y=1169 w=180 h=24 | Slider 'Hue' measures 72.0 window px on its min dimension (24.0 design-logical) |
| G1 | fix-later | - | x=1156.0 y=1390.5 w=540.0 h=75.0 | x=385 y=464 w=180 h=25 | Button 'Catalogue dropdown' measures 75.0 window px on its min dimension (25.0 design-logical) |
| G2 | fix-later | - | x=0.0 y=492.0 w=3000.0 h=60.0 | x=0 y=164 w=1000 h=20 | off-ladder gap 60.0 window px (20.0 design-logical; nearest rung 16) between 'CheckBox::box' and 'demo badge' along the y axis |
| G2 | fix-later | - | x=0.0 y=1539.5 w=3000.0 h=128.0 | x=0 y=513 w=1000 h=43 | off-ladder gap 128.5 window px (42.8 design-logical; nearest rung 48) between 'Add a task to begin' and 'Catalogue row' along the y axis |
| G2 | fix-later | - | x=0.0 y=92.0 w=3000.0 h=136.0 | x=0 y=31 w=1000 h=45 | off-ladder gap 136.0 window px (45.3 design-logical; nearest rung 48) between 'Catalogue notice' and 'Delete the demo task?' along the y axis |
| G2 | fix-later | - | x=0.0 y=372.0 w=3000.0 h=60.0 | x=0 y=124 w=1000 h=20 | off-ladder gap 60.0 window px (20.0 design-logical; nearest rung 16) between 'Delete the demo task?' and 'Day' along the y axis |
| G2 | fix-later | - | x=0.0 y=483.0 w=3000.0 h=189.0 | x=0 y=161 w=1000 h=63 | off-ladder gap 189.0 window px (63.0 design-logical; nearest rung 64) between 'Week' and 'Mood' along the y axis |
| G2 | fix-later | - | x=0.0 y=728.0 w=3000.0 h=108.0 | x=0 y=243 w=1000 h=36 | off-ladder gap 108.0 window px (36.0 design-logical; nearest rung 32) between 'Mood' and 'Low' along the y axis |
| G2 | fix-later | - | x=0.0 y=903.0 w=3000.0 h=81.0 | x=0 y=301 w=1000 h=27 | off-ladder gap 81.0 window px (27.0 design-logical; nearest rung 24) between 'Slider::track' and 'Catalogue field' along the y axis |
| G2 | fix-later | - | x=0.0 y=1057.5 w=3000.0 h=58.0 | x=0 y=352 w=1000 h=19 | off-ladder gap 58.5 window px (19.5 design-logical; nearest rung 16) between 'Type here' and 'Tipped field' along the y axis |
| G2 | fix-later | - | x=0.0 y=1191.0 w=3000.0 h=57.0 | x=0 y=397 w=1000 h=19 | off-ladder gap 57.0 window px (19.0 design-logical; nearest rung 16) between 'HH:MM' and 'Time' along the y axis |
| G2 | fix-later | - | x=0.0 y=1323.0 w=3000.0 h=57.0 | x=0 y=441 w=1000 h=19 | off-ladder gap 57.0 window px (19.0 design-logical; nearest rung 16) between 'HH:MM' and 'Catalogue editor' along the y axis |
| G2 | fix-later | - | x=0.0 y=1549.5 w=3000.0 h=154.0 | x=0 y=516 w=1000 h=51 | off-ladder gap 154.5 window px (51.5 design-logical; nearest rung 48) between 'MultiLineEditor::view-text' and 'Catalogue label' along the y axis |
| G2 | fix-later | - | x=0.0 y=216.0 w=3000.0 h=108.0 | x=0 y=72 w=1000 h=36 | off-ladder gap 108.0 window px (36.0 design-logical; nearest rung 32) between 'CheckBox::box' and 'TaskCard::deco-row' along the y axis |
| G2 | fix-later | - | x=0.0 y=564.0 w=3000.0 h=180.0 | x=0 y=188 w=1000 h=60 | off-ladder gap 180.0 window px (60.0 design-logical; nearest rung 64) between 'Catalogue list row two' and 'Shell row one' along the y axis |
| G2 | fix-later | - | x=0.0 y=840.0 w=3000.0 h=84.0 | x=0 y=280 w=1000 h=28 | off-ladder gap 84.0 window px (28.0 design-logical; nearest rung 24) between 'Shell row one' and 'DropdownFlyout::flyout-row' along the y axis |
| G2 | fix-later | - | x=0.0 y=960.0 w=3000.0 h=60.0 | x=0 y=320 w=1000 h=20 | off-ladder gap 60.0 window px (20.0 design-logical; nearest rung 16) between 'MenuRow::check-glyph' and 'DropdownFlyout::flyout-row' along the y axis |
| G2 | fix-later | - | x=0.0 y=1086.0 w=3000.0 h=66.0 | x=0 y=362 w=1000 h=22 | off-ladder gap 66.0 window px (22.0 design-logical; nearest rung 24) between 'MenuRow::leading-glyph-icon' and 'QuickListFlyout::flyout-row' along the y axis |
| G2 | fix-later | - | x=0.0 y=1465.5 w=3000.0 h=118.0 | x=0 y=488 w=1000 h=39 | off-ladder gap 118.5 window px (39.5 design-logical; nearest rung 32) between 'One' and 'ModalDialogHost::body' along the y axis |
| G2 | fix-later | - | x=0.0 y=1635.0 w=3000.0 h=2.0 | x=0 y=545 w=1000 h=1 | off-ladder gap 1.5 window px (0.5 design-logical; nearest rung 4) between 'ModalDialogHost::body' and 'DialogButton::btn' along the y axis |
| G2 | fix-later | - | x=1096.0 y=0.0 w=60.0 h=4200.0 | x=365 y=0 w=20 h=1400 | off-ladder gap 60.0 window px (20.0 design-logical; nearest rung 16) between 'Week' and 'Catalogue list row one' along the x axis |
| G2 | fix-later | - | x=448.0 y=0.0 w=60.0 h=4200.0 | x=149 y=0 w=20 h=1400 | off-ladder gap 60.0 window px (20.0 design-logical; nearest rung 16) between 'meta' and 'Catalogue field' along the x axis |
| G2 | fix-later | - | x=424.0 y=0.0 w=84.0 h=4200.0 | x=141 y=0 w=28 h=1400 | off-ladder gap 84.0 window px (28.0 design-logical; nearest rung 24) between 'Catalogue menu row' and 'LabeledValueRow::inner' along the x axis |

