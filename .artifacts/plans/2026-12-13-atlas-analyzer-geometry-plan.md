# Atlas analyzer geometry — chunk 4 plan (#1411, the `--geometry` mode)

- **Date**: 2026-12-13
- **Kind**: TDD-first stage-1 chunk plan (three-stage dispatch, chunk 4 of
  the layout atlas). Branch `test/atlas-analyzer-geometry`, worktree
  `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-atlas-analyzer-geometry`
  (created by the dispatcher on `origin/main` 4ce2d2b3 — chunks 1–3
  landed).
- **Origin (normative)**: dispatch plan
  `.artifacts/plans/2026-12-07-layout-atlas-dispatch-plan.md` §2.5 (the
  analyzer-consumption decision) and §7 (this chunk's deliverables,
  acceptance, traps). The stage prompt is 7.1/7.2/7.3 in that file.
- **Status**: READY. Every open question is resolved below as a
  recorded D-decision; the four deviations from the dispatch plan each
  carry a reason (§D8, §D9, §D10, §D14).

## 1. Current state (recorded, with citations)

Everything below was read in this worktree at plan time (branch
`test/atlas-analyzer-geometry` = `origin/main` 4ce2d2b3).

### 1.1 The analyzer

`scripts/layout_review.py` (1839 lines) is the advisory-first offline
analyzer (D6: "it never gates", `layout_review.py:5-10`; exit 0 on any
completed run, `layout_review.py:1834`). Structure:

- `main` (`:1784-1834`): `goldens_dir`, `--out findings.toml`,
  `--emit-md FINDINGS_TOML REPORT_MD`, `--reconcile`, `--self-test`.
- `run` (`:1084-1139`): iterates `manifest.toml`'s `[[golden]]`
  entries, `analyze_golden` per entry, emits findings.toml when
  `--out`. The per-finding dict gains C1-only extra keys
  (`classification`/`rationale`/`extent`) at `:1109-1117`.
- `detect_c1` (`:463-527`) → `classify_c1_run` (`:530-568`): the typed
  `C1_CLASSIFICATIONS = ("real-clip", "thumb", "chrome-speck")` at
  `:288`. The structural exemption (`EDGE_RUN_EXEMPT_FRACTION = 0.3`,
  `:233`) drops any edge run spanning ≥ 30% of its edge BEFORE
  classification — this swallow is the gap G3 closes (§3/D10).
- `grade_for` (`:1010-1061`): the D5 rubric. C1: thumb/chrome-speck →
  accept-as-legacy; real-clip ≥ `SEVERING_EXTENT_PX` (12) → fix-now
  unless the #1462 fixture-noise re-grade (`design_logical_width <
  480`, `:1041-1044`); sub-severing real-clip → fix-later.
- `emit_md` (`:1154+`): renders findings.toml → report md; its
  `invariants` list (`["A1","A2","T1","M1","C1","Q1","I1"]`, `:1165`)
  must grow G1/G2/G3.
- `self_test` (`:1401-1778`): constructed-case pins only (PIL canvases
  in memory, no filesystem) — the chunk's test suite. Every new arm
  needs both-way pins (compliant → clean, violating → finding).
- Prior committed findings artefacts:
  `.artifacts/reports/2026-11-25-layout-review-analyzer-findings{.md,.toml}`
  (the naming precedent for D9).

### 1.2 The sidecar corpus (the input contract)

- 108 committed PNGs, **41 `<stem>.geometry.toml` sidecars** under
  `crates/taskboard-ui-slint/tests/goldens/` (chunks 2–3 landed). The
  67 legacy goldens carry no sidecar (#1879) — the mode must degrade
  per-golden (D8).
- Sidecar header: `name`, `axes = { scale, width, height }`,
  `window = { logical-width, logical-height }`, `reachable`,
  `capture` (e.g. `board-1.5-1000.geometry.toml:1-6`). Then
  `[[element]]` rows: `id`, `label`, `role`, `type`,
  `rect = { x, y, w, h }`, `opacity` (the dumper's renderer,
  `tests/support/atlas_dump.rs:112-190`).
- **Coordinate space (the trap the whole chunk hangs on)**: element
  rects are the driver's `size()`/`absolute_position()` values —
  **window px at platform scale factor 1**, i.e. the same space the
  PNG pixels live in. The header's `window.logical-*` fields are the
  DESIGN-logical window (`width/scale`), computed informationally at
  `atlas_dump.rs:35-41, 180-188` — they are NOT the rect space. Tokens
  render at `base-px × scale` window px, so a `space-*` rung measures
  `rung × scale` in rect space; conversely `rect / scale` is
  design-logical. The manifest header records the same semantics
  (`tests/goldens/manifest.toml:7-25`). All rules below state their
  space explicitly; this is dispatch trap (e) ("one stated coordinate
  space").
- Role vocabulary in the corpus (41 sidecars, 3006 rows): Text 1085,
  None 1365, TextInput 127, Button 85, Region 84, RadioGroup 52,
  Image 37, ListItem 28, Tab 19, Slider 9, Table 3, RadioButton 3,
  TabList 2, List 2. The driver's interactive predicates are exactly
  Button / TextInput / RadioButton / Slider
  (`tests/support/driver.rs:221-244`); `role_name` renders the variant
  name or `"none"` (`driver.rs:271-274`).

### 1.3 The known inputs, graded by hand

The dispatcher handed two known defects in. The hand-run (§3's rules
executed over all 41 sidecars; scripts under `/var/tmp`, nothing
committed):

1. **2.0-scale cells slice lists at the viewport fold — confirmed, and
   it is invisible to C1.** `task-view-2.0-900` and
   `task-view-2.0-1500-900`: `TaskView::rule-list` (RuleList) ends at
   y+h = 938 in a 900 px window — a 38 window px (= 19 design-logical)
   overflow. `today-2.0-1500`: `TodayView::grid` overflows 2 px. C1
   reports nothing: the bottom-edge run spans > 30% of the edge, so
   the structural exemption (`layout_review.py:233,495-496`) drops it
   before classification, and `host-edge` has no candidate run to
   re-grade. This is why **G3 exists** (D10, deviation).
2. **`stack-view-1.0-1000` breadcrumb fragment — NOT reproduced.** The
   cell has zero C1 findings (no left-edge run above thresholds) and
   no element rect crosses any window boundary; its left-edge rows are
   full-bleed flush elements (`Stack: c` Region at x=0 w=1000,
   StatusBar, Toolbar). Whatever fragment was observed when chunk 3
   planned the cell either does not manifest in the committed capture
   or is sub-threshold. Recorded here so stage 2 does not chase it;
   the operator note is §7 Q3.

## 2. Contract

- **Invocation** (the only new user surface):
  `layout_review.py <goldens-dir> --geometry [--out findings.toml]`.
  A run without `--geometry` is byte-identical to the pre-chunk tool
  (D8). Exit codes unchanged: 0 on completed runs, nonzero only for
  tool errors (`layout_review.py:5-10`). No CI wiring, no nextest
  test, no pre-commit hook (binding non-goal; stage 3 greps the diff).
- **Inputs**: the goldens dir's manifest + PNGs as today; per golden
  with `--geometry`, the sidecar `<stem>.geometry.toml` when present
  (tomllib; absent → that golden's pixel-only behaviour, exactly).
- **Outputs**: findings rows as today, plus:
  - C1 real-clip findings witnessing a host element re-grade to
    `classification = "host-edge"`, grade accept-as-legacy, rationale
    naming the witness (D4).
  - New rows `invariant = "G1" | "G2" | "G3"` with region, metric,
    threshold, grade (D5–D10). G-row regions are design-logical
    rounded ints via the existing `logical()` helper
    (`layout_review.py:984-991`) applied to the window-px rect —
    consistent with how pixel findings report `logical_region`.
- **Artefacts**: the fresh committed findings run
  `.artifacts/reports/2026-12-13-layout-atlas-findings.{toml,md}`
  (D9), regenerated by the documented command (§6).
- **Self-test**: `--self-test` gains ≥ 9 pins (§5), all constructed
  cases (synthetic PNGs + sidecars written into a
  `tempfile.TemporaryDirectory` — stdlib, no new dependency; the
  existing pins' shapes at `layout_review.py:1669-1771`).

## 3. The rule set (arithmetic, severity, today's findings)

All rules share the space law (§1.2): rects and window bounds in
window px; `÷ scale` for anything compared to a design-logical
constant. `EPS = 0.5` window px everywhere "reaches"/"crosses" is
tested. **The tables below are the stage-2 oracle** — produced by the
hand-run over the committed 41 sidecars with exactly this arithmetic;
a stage-2 implementation whose committed findings run diverges must
document the divergence or fix the implementation.

### D4 — host-edge (the C1 re-grade, dispatch §2.5(a))

Applies only to C1 findings whose classification is `real-clip`
(thumbs are untouched — a thumb is *explained* already). A finding
re-grades when an element row (the **witness**) satisfies ALL of:

1. **Reaches the same edge**: for right: `x+w ≥ axes.width − EPS`;
   left: `x ≤ EPS`; bottom: `y+h ≥ axes.height − EPS`; top:
   `y ≤ EPS`.
2. **Lies fully inside the window**: `x ≥ −EPS`, `y ≥ −EPS`,
   `x+w ≤ axes.width + EPS`, `y+h ≤ axes.height + EPS` — an element
   that pokes past the boundary is itself clipped, never a host-edge
   witness (dispatch trap (c): "must not swallow real clips"; the
   inside clause is this plan's sharpening of it).
3. **Overlaps the run's span along the edge**: the element's
   cross-edge interval intersects the pixel run's interval
   (`layout_review.py:501-510` regions) by more than EPS.

Effect: `classification` becomes `"host-edge"` (appended to
`C1_CLASSIFICATIONS`, `layout_review.py:288`), `grade_for` returns
accept-as-legacy for it (the rubric arm at `:1033-1036` grows one
case), and the rationale names the witness (`label`, falling back to
`id`). The pixel run itself is unchanged.

**Today's re-grades — exactly 4** (all witness `Board`, the board
nav rail, on the compact-width cells):

| golden | edge | prior class | extent px |
|---|---|---|---|
| board-0.5-600 | left | real-clip | 12 |
| board-1.0-600 | right | real-clip | 16 |
| board-1.0-600 | left | real-clip | 24 |
| board-1.0-600 | left | real-clip | 16 |

Zero residual non-thumb C1 findings remain on the 41 sidecar cells
after re-grading (the other C1 rows there are 10 thumbs). On the 67
sidecar-less goldens nothing changes.

### D5 — G1 target-size floor (dispatch §2.5(b), #1460)

**Rule**: an element row with `role ∈ {Button, TextInput,
RadioButton, Slider}` (exactly the driver's four interactive
predicates, `driver.rs:221-244` — roles, never label/type heuristics,
dispatch trap (b)) and `min(w, h) / scale < 32.0` design-logical →
one G1 finding (region = the element rect, metric names role, label,
and the measured min dimension, threshold = the 32 px floor).
**Grade**: fix-later (operator ruling 2026-12-12, dispatch §8 Q2 —
the disposition stays #1460's; the corpus comment posted there at
plan time carries these numbers).

**Today: 24 findings over 15 of 41 cells** (26 clean). Per cell:
board-0.5-600, board-1.0-600, habit-history-1.0-1000, today-{0.5-600,
0.5-1000, 0.5-1500, 1.0-600, 1.0-1000, 1.0-1500, 1.5-1000, 1.5-1500,
2.0-1500} one each (the `Overdue` chip Button 84–85 × 14.7–15 and the
compact `Boards` nav Button 592×25 / 1192×26 design-logical);
widget-catalogue-{0.5-500, 1.0-1000, 3.0-3000} four each (the
stop-probe Button 180×24, RadioButton 180×24, Slider 180×24, dropdown
Button 180×25 — scale-invariant, a good self-test fixture pattern).

### D6 — G2 space-ladder gaps (dispatch §2.5(b))

**Sibling definition** (no parent edges exist in the sidecar — the
format is flat by §2.2 of the dispatch plan): a geometric
approximation, stated as such. Along each axis independently:
group rows into bands by overlap of their cross-axis intervals
(greedy: a row joins the first band whose span it overlaps by
> 1e-9, extending the band's span; sorted by cross-axis start);
rows within a band are sorted along the axis; **consecutive pairs**
are candidates. **Exclusions**: pairs whose axis intervals overlap
or touch (gap ≤ 1e-6) are skipped (overlaps are not gaps); gaps
above the inter-section ceiling `96 × scale` window px are skipped
(A2's own law — inter-section gaps are deliberately large,
`layout_review.py:84-86`).

**Rule**: a candidate gap of `g` window px is compliant iff
`|g/scale − rung| ≤ 0.5` for some rung of `SPACE_LADDER`
(`layout_review.py:45`, design-logical compare). Off-ladder → one G2
finding naming both rows (`label` else `id`), the gap, and the axis.
**Grade**: fix-later (advisory data; threshold/token recalibration is
explicitly out of scope, dispatch §7 non-goals and #1674's family).

**Today: 303 findings, zero clean cells** (41/41 carry ≥ 1). The
dominant off-ladder families are 20, 10, 30, 40 design-logical px
(39/36/18/15 occurrences) — real spacing that the ladder does not
contain; recorded for the operator as backlog #1885, not graded
here. Per-cell counts (the oracle): board-0.5-1000/1500/600: 2/2/2;
board-1.0-1000/1500/600: 2/2/2; board-1.5-1000/1500: 2/2;
board-2.0-1000/1500: 3/2; export-dialog-1.0-1000: 15;
habit-history-1.0-1000: 12; stack-view-1.0-1000: 1;
status-panel-1.0-1000: 2; task-view-0.5-1500-900 / -600-700 /
-600-900 / -700 / -900: 5/5/5/6/6; task-view-1.0-1500-900 / -600-700
/ -600-900 / -700 / -900: 6/9/8/7/6; task-view-1.5-1500-900 / -900:
7/10; task-view-2.0-1500-900 / -900: 6/7; today-0.5-1000/1500/600:
10/6/10; today-1.0-1000/1500/600: 12/7/11; today-1.5-1000/1500:
11/10; today-2.0-1000/1500: 7/9; widget-catalogue-0.5-500 /
1.0-1000 / 3.0-3000: 22/22/22.

**Stage-3 note (2026-12-13, oracle divergence confirmed)**: the
shipped tool measures **300** findings — 38/41 cells exactly as
recorded above, but the three widget-catalogue cells measure **21**,
not 22. Stage-3 independently rebuilt the rule from this section's
prose and swept four sibling-grouping variants (greedy first-fit
with span extension = the prose above; first-fit with frozen band
spans; transitive overlap chains; largest-overlap assignment) ×
rung tolerance {0, 0.25, 0.5, 1, 1.5, 2, 4} × ceiling on/off —
**no combination reproduces this table** (best per-cell match is the
shipped prose rule at 38/41; the chain grouping reaches 22/22/22 on
the catalogue cells but drops to ~20/41 overall). The recorded
catalogue triplet is not reproducible from any single consistent
rule; the prose rule (this section's normative text) ships, and the
divergence is recorded in commit eaaa3c82's body. #1885's substance
(the off-ladder families) is unaffected.

### D10 — G3 window-boundary overflow (DEVIATION, added)

**Not in dispatch §2.5.** Recorded reason: the dispatcher's own known
input (the 2.0-scale viewport-fold slicing) is unreachable by both
named rules — C1's structural exemption swallows the bottom-edge run
before `host-edge` ever sees a candidate (§1.3.1). G3 makes the
known defect typed instead of leaving the geometry mode blind to the
exact case it was built to grade.

**Rule**: an element row whose rect crosses the window boundary —
`x < −EPS`, `y < −EPS`, `x+w > axes.width + EPS`, or `y+h >
axes.height + EPS` — → one G3 finding (metric names the row and the
overflow distance in window px AND design-logical px; region = the
rect clipped to the window). **Grade**: fix-later.

**Today: 3 findings**: task-view-2.0-900 and task-view-2.0-1500-900
(`TaskView::rule-list`, 38 window px = 19 design-logical past the
bottom — user-visible at base-scale 2.0, backlog **#1884**); 
today-2.0-1500 (`TodayView::grid`, 2 px past the bottom, same issue).

### D7 — severity summary

Every new finding grades fix-later or accept-as-legacy; the mode
creates no fix-now path. Advisory-first posture unchanged: the run
exits 0, findings are data. This is deliberately conservative — the
first geometry run must reclassify and enumerate, not escalate.

## 4. Decisions ledger (each with its reason)

- **D1 coordinate space**: window px everywhere for cross-checks;
  `÷ scale` only at design-logical comparisons (G1 floor, G2 ladder,
  G3's reported design-logical distance). Stated once, in the
  sidecar-reader module docstring. Reason: §1.2's space law; this
  makes element-vs-pixel comparisons conversion-free (dispatch trap
  (e)).
- **D2 `--geometry` spelling**: a boolean flag; sidecars are
  discovered by stem beside each PNG. DEVIATION from dispatch §2.5's
  `--geometry <dir|file>`. Reason: the sidecar home is fixed beside
  the PNGs (dispatch §2.2, chunks 2–3 landed that way); a dir/file
  argument would name the same goldens dir the tool already takes or
  a layout that does not exist. The flag is additive and defaults off.
- **D3 sidecar reader**: one `load_sidecar(goldens_dir, name) ->
  dict | None` (tomllib; typed access with clear `SystemExit`-free
  error handling — a malformed sidecar yields a `[[skip]]` note row
  naming the file, mirroring the existing skip mechanism at
  `layout_review.py:1120-1121`, not a tool crash; the corpus tests on
  the Rust side already pin parse validity, chunk 1's bijection/parse
  tests). No copied helpers from the Rust dumper — the reader owns
  its own tiny typed view.
- **D4 host-edge**: §3's three-clause predicate; re-grade path only
  for `real-clip`; `thumb` untouched; rationale names the witness.
- **D5 G1**: role vocabulary = the driver's four interactive
  predicates; floor 32 design-logical on min(w, h); fix-later.
- **D6 G2**: §3's band-grouping sibling approximation; exclusions as
  listed; fix-later. The 303-finding noise level is accepted for this
  round (findings are data; #1885 owns the families).
- **D7 severity**: no fix-now paths added.
- **D8 additive identity (binding)**: with no `--geometry`, every
  code path the flag gates is unreached — the findings dict gains no
  keys, `C1_CLASSIFICATIONS` membership is only consulted under the
  flag, and `run()`'s output bytes are identical. Pinned by a
  self-test that runs the same constructed corpus twice (flag off →
  captured output; flag off again after the geometry code is loaded →
  byte-equal) plus the stage-3 spot-check: run the pre-chunk tool
  (`git stash`/`main` checkout of `layout_review.py` is NOT needed —
  the pin compares `--out` bytes of the new tool run without the
  flag against the committed pre-chunk findings.toml for a fixed
  constructed corpus). Reason: dispatch §7 acceptance names this pin
  explicitly.
- **D9 report artefact name**: `.artifacts/reports/2026-12-13-layout-atlas-findings.{toml,md}`.
  DEVIATION from dispatch §7.5's `2026-12-07-layout-atlas-findings.*`.
  Reason: the house convention is the artefact's own date
  (`2026-11-25-layout-review-analyzer-findings.*` precedent); the
  2026-12-07 date is the dispatch plan's authoring date, three
  landings ago.
- **D10 G3**: added (reason in §3/D10).
- **D11 CI/scripts wiring: NONE.** Nothing invokes the analyzer in CI,
  hooks, or scripts after this chunk; the findings artefacts are
  regenerated by hand with the documented command (§6) and their
  reproducibility is stage-3-verified by re-running it. Reason:
  advisory-first D6 stands (dispatch §7 non-goals; the trap grep).
  Nothing lengthens the CI full run.
- **D12 grade strings**: G1/G2/G3 → `fix-later` from `grade_for`'s
  final return (`layout_review.py:1061`) with explicit arms added for
  documentation value; `host-edge` → accept-as-legacy. The docstring
  catalogue (`:17-28`) gains G1/G2/G3 entries; `emit_md`'s
  `invariants` list (`:1165`) gains them too.
- **D13 Python constraints**: no new dependencies beyond
  numpy/Pillow/tomllib/argparse/tempfile/stdlib (dispatch 7.2 hard
  rule); no `dataclasses`-free style changes to existing functions —
  the geometry code is additive functions (`load_sidecar`,
  `witness_host_edge`, `detect_g1`, `detect_g2`, `detect_g3`) plus
  one `--geometry` branch in `run`/`main`. Single level of
  abstraction per function (the §3 mandate).
- **D14 stack-view known input**: hand-run reproduces no defect on
  `stack-view-1.0-1000` (§1.3.2). No code chase in this chunk; the
  operator note is §7 Q3.

## 5. TDD — the self-test pins (the chunk's suite)

All constructed cases; synthetic sidecars are written into a
`tempfile.TemporaryDirectory` next to tiny PIL PNGs (the
`_canvas`/`_rect` helpers, `layout_review.py:1393-1399`). Each pin
both ways where the rule has a compliant side (the existing pins'
shape, `layout_review.py:1669-1771`). Minimum set (names indicative):

1. **G1 compliant** — a Button 180×32+ design-logical → no G1 finding.
2. **G1 violating + role guard** — a Button 180×24 → one finding; a
   `Text` row at the same 24 px → none (roles, not heuristics).
3. **G1 scale pin** — a Button 48 window px at scale 1.5 (= 32
   design-logical) → none; 47.9/1.5 → one (the ÷scale arithmetic).
4. **G2 compliant** — two siblings with a 16×scale gap → none.
5. **G2 violating + exclusions** — an 18-px design-logical gap → one
   finding; an overlapping pair → none; a 100-px gap (> ceiling) →
   none.
6. **G3 inside / overflow** — a rect fully inside → none; a rect
   ending 38 px past the bottom → one finding with the right
   distance; the clipped-to-window region asserted.
7. **host-edge witnessed** — a real-clip run whose edge has a fully
   inside, reaching, overlapping element row → re-graded
   `host-edge`/accept-as-legacy with the witness named in rationale.
8. **host-edge not-witnessed** — the same run with the element 4 px
   short of the edge → stays `real-clip`; and with the element
   poking past the window edge → stays `real-clip` (both refusal
   clauses).
9. **additive identity** — the constructed corpus run without
   `--geometry` produces findings.toml bytes equal to the
   pre-geometry expectation (fixed literal or pre-captured), and
   `run(...)` emits no geometry-only keys for a golden whose sidecar
   is present but the flag is off.

Stage 2 lands pins with (or before) the arm they pin — no
deliberately red commits (binding constraint; any red-run evidence
goes into the commit body as text).

## 6. CI / script wiring and the regeneration command

- **Nothing is wired** (D11): no workflow edit, no hook edit, no
  nextest test, no `scripts/*.sh` change. The committed artefacts
  regenerate by hand:
  ```sh
  python3 scripts/layout_review.py \
    crates/taskboard-ui-slint/tests/goldens --geometry \
    --out .artifacts/reports/2026-12-13-layout-atlas-findings.toml
  python3 scripts/layout_review.py --emit-md \
    .artifacts/reports/2026-12-13-layout-atlas-findings.toml \
    .artifacts/reports/2026-12-13-layout-atlas-findings.md
  ```
- Reproducibility law (dispatch trap, last bullet): the artefacts'
  numbers must regenerate byte-identically from the committed corpus
  — no host-derived input, no absolute paths in the findings rows
  (the existing emitter already writes only golden names/regions).

## 7. Open operator questions (plain language)

1. **G2's noise floor**: every atlas cell has at least one off-ladder
   gap (303 findings), dominated by 20/10/30/40 px spacing the theme
   ladder does not contain (#1885). Do you want the ladder to gain
   rungs, the spacings moved onto tokens, or G2's tolerance/ceiling
   recalibrated once the families are named? (No action needed for
   this chunk — G2 is advisory and fix-later.)
2. **host-edge posture**: the four board-rail re-grades flip
   real-clip → accept-as-legacy. Comfortable accepting the compact
   board nav rail as a legitimate edge host, or should the board
   rail's flush-at-edge placement be a fix-later layout item instead?
3. **stack-view breadcrumb**: the committed `stack-view-1.0-1000`
   cell shows no left-edge clip (no C1 run, no overflowing element).
   If you still see a clipped breadcrumb fragment in that PNG, it is
   below the analyzer's thresholds — say the word and it becomes its
   own look (not this chunk).
4. **The 2.0-scale overflow (#1884)**: `TaskView::rule-list` loses
   its bottom 19 design-logical px at base-scale 2.0 — user-visible
   on kiosk/high-scale setups. Confirm the backlog disposition
   (issue opened; fix not in this chunk).

## 8. Commit sequence (each standalone, rebase-merge hygiene)

Pre-commit hooks run on every commit (shellcheck for `*.sh`; the
cold workspace clippy rides the memory gate — expect the ~10 min
hook build on the first commit; `CARGO_TARGET_DIR=/var/tmp/taskboard-target/test-atlas-analyzer-geometry`,
backgrounded commits, bounded polls, never `--no-verify`).

1. `feat(analyzer): geometry sidecar reader with G1/G2/G3 invariants`
   — the reader (D3), the three detectors (D5/D6/D10), the docstring
   catalogue entries, `emit_md`'s invariant list, and pins 1–6.
   Standalone: `--self-test` green; a flag-less run unchanged.
2. `feat(analyzer): host-edge C1 re-grade from geometry witnesses`
   — the `host-edge` classification, the rubric arm (D4), pins 7–9
   (9's identity pin includes the classification path). Standalone:
   full `--self-test` green; flag-less run still unchanged.
3. `docs(analysis): atlas geometry-mode findings over the 41-cell corpus`
   — the two artefacts (§6's commands) + a short findings summary in
   the commit body (per-invariant counts: the §3 oracle numbers).

No Rust changes at any point; the fast Rust suite is untouched but
stage 2 still runs the floor gate per prompt 7.2.

## 9. Stage-2 evidence checklist (what the report must carry)

- `--self-test` output (all pins PASS, count stated).
- The additive identity proof: findings.toml bytes from a flag-less
  run over the committed corpus, asserted unchanged vs the pre-chunk
  tool (state how, per D8).
- The committed findings run's per-invariant counts vs the §3 oracle
  table — any divergence named and explained (the oracle is the
  hand-run over the same arithmetic).
- The two artefact paths + the regeneration command re-run clean.
- Gate results: self-test green; fast suite
  (`scripts/run-quality-gates.sh cargo nextest run --workspace`) per
  the long-command discipline (background + poll, flock deferral,
  commit landed work before any wait).
- Backlog numbers touched: #1884 (opened at plan time), #1885
  (opened), #1460 + #1879 (commented).

## 10. Stage-3 traps (functional focus, verbatim carry)

1. Grep the diff for CI/hook/nextest references to `layout_review` —
   any wiring is a finding (D11; advisory-first is binding).
2. The additive pin must be real (D8): a flag-less run's bytes
   identical; geometry-only keys absent without the flag.
3. host-edge cannot swallow real clips: the witness must REACH the
   edge AND lie fully inside the window AND overlap the run's span
   (all three clauses, D4).
4. G1 reads roles (`{Button, TextInput, RadioButton, Slider}`), never
   label/type heuristics (D5).
5. One stated coordinate space: window px for cross-checks, `÷ scale`
   only at design-logical comparisons (D1); a rule comparing a rect
   to a bare ladder/floor constant without ÷scale is a bug (the
   plan-time probe made exactly this mistake twice — §3's oracle is
   the corrected arithmetic).
6. The committed artefacts regenerate from the committed corpus:
   spot-check by re-running §6's commands and diffing.
7. Every new arm's pin covers both the compliant and the violating
   case (§5); no pin weakened; no new dependency.
8. No Rust changes anywhere in the diff; no test weakened; the two
   binding style laws of this round hold (no copied helpers — the
   Python reader is its own code; no rustfmt-vertical tables —
   nothing in this chunk is Rust, and the plan's own tables are
   markdown).
9. Duplication gate: the pre-commit/CI quality gates apply to the
   branch's Python as reviewed code — keep the detectors small,
   shared helpers factored once, no copy-pasted band-grouping between
   axes (one parameterised function).

## 11. Estimated diff size

`scripts/layout_review.py` +~330 lines (reader, three detectors,
witness predicate, classification + rubric arm, pins, docstring),
two artefacts (~findings.toml of the grown corpus — expect
O(1500) finding rows ≈ a few hundred KB — and the md report), plan
commit already landed. Three commits, no Rust.
