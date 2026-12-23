# [Plan] layout_review.py Q1 sub-scale skip posture — chunk #2288 (issue #2288)

- **Date**: 2026-12-23
- **Kind**: chunk plan — three-stage agent execution (planning →
  implementation → review) for the single chunk of the `#2288` follow-up:
  a scale-aware posture for the layout analyzer's Q1 contrast floor below
  manifest scale 1.0 (an honest per-golden skip note instead of judging
  rasterization blends). No code in this commit.
- **Origin**: issue #2288 (with its comments); the #2285 re-measurement
  report (`.artifacts/reports/2026-12-23-settings-sync-switch-contrast-remeasure-report.md`,
  on the unmerged planner branch `fix/settings-sync-switch-contrast-2026-12-23`
  in lane
  `../taskboard-WT-fix-settings-sync-switch-contrast-2026-12-23` — read
  there READ-ONLY; **branch copy; the dispatcher repoints it at main if
  the report lands with PR #2289**); #2265's plan D9
  (`../taskboard-WT-test-layout-review-em-estimator-2026-12-23/.artifacts/plans/2026-12-23-layout-review-em-estimator-plan.md`,
  READ-ONLY, whose §7 accounting this chunk protects); #2209's plan
  (in implementation,
  `../taskboard-WT-fix-layout-review-swatch-ink-sampler-2026-12-23/`) and
  #2281's plan
  (`../taskboard-WT-test-layout-review-swatch-chip-as-line-2026-12-23/`) —
  the two sibling chunks whose hunks share this file; the #1912 evidence
  report §7 (`.artifacts/reports/2026-12-22-layout-review-modal-mask-report.md`,
  committed on this lane's base).
- **Status**: READY — **sequenced LAST of four chunks on one file**:
  this chunk lands AFTER #2209 (swatch-ink sampler guard), AFTER #2265
  (topology-aware em estimator), and AFTER #2281 (T1 chip-solid
  exemption). Stage 2's FIRST action verifies all three landed
  (§12's `git grep` markers); otherwise STOP and report. Everything
  else in this plan is dispatchable now; every line number and constant
  the three siblings can move is marked "re-measure on the landed main
  at stage 2".
- **Effort reality (measured)**: the code is one file, one behaviour,
  ~45 lines + ~40 lines of pins — one small PR by the AGENTS §7 rubric
  ("low: about one small PR, one localized chunk"); the issue's
  `effort:medium` label (as filed) covers the proof load — the 19-golden
  sub-scale census and the #2265 reconciliation — not the code size.
  No label change proposed; existing labels only.

## 1. Verdict (measured)

Every factual claim of issue #2288 was re-measured at this lane's base =
today's `origin/main` tip `534ef4988` (2026-12-23 — PR #2268's
modal-panel pass is landed; `git rev-parse origin/main` == HEAD here):

1. **The artifact reproduces exactly.** On `settings-0.5-1000`
   (manifest scale 0.5) the analyzer's own pipeline
   (`content_mask` → `connected_components` → `panel_glyphs` →
   `detect_t1` → `_eval_q1_line`) measures the "Switch to Sync via this
   Connection" line — grouped line (869,318,943,325), h=8, w=75,
   ncomp=8 — at ink (119,124,139) on background (29,32,40) →
   **3.91:1**, em = 8/0.70/0.5 ≈ 22.9 → Large class → floor 3.0 →
   **passes today** (no finding). The #2285 report proved the same
   label's true pair is `Theme.text-secondary` (166,171,189) on
   `Theme.surface` (29,32,40) = **7.12:1** (light 5.69:1), enforced
   ≥ 4.5 Body by `token_tests.rs` in both palettes: the sampled ink is a
   60–65% antialiasing blend, and **no pixel in the line box reaches the
   raw ink** at scale 0.5. Two further lines on the same golden —
   (864,349,920,356,6) and (864,516,920,523,6), h=8 w=57 — measure the
   identical 3.91:1 blend signature.
2. **The false fix-now row does NOT exist on today's main.** The corpus
   oracle at `534ef4988` (both modes) reports **117 goldens, 3188
   findings (--geometry), Q1: 4** — `habit-history-1.0-1000` (881,200)
   37x37 2.2:1 fix-now plus the three `labels-form-open-light-1.0-1000`
   swatch rows that #2209's chunk removes — and **zero Q1 findings on
   any of the 19 sub-scale goldens**, skips: 0. The row is **created by
   #2265's landing**: once its topology-aware estimator re-reads the
   line em ≈ 18.8 (ascender branch; true role size ≈ 16) → Body → floor
   4.5, the 3.91:1 blend flips to a fix-now finding on a compliant pair.
   #2265's own §7 accounting predicts exactly that one added Q1 row
   (its D9 calls it "honest"); the planner census above finds THREE
   3.91:1 candidate lines on the golden and predicts the other two stay
   Large under #2265's member-topology branches — the exact post-#2265
   row set is **to be measured at stage 2 on the landed main** (§7).
3. **The sub-scale census (the blast radius of direction (a))**: across
   all 19 scale-0.5 goldens the pipeline groups **631 text lines**, of
   which **39 clear Q1's three admission gates** (`Q1_MIN_LINE_COMPONENTS`
   ≥ 2, height ≥ 8 phys px, width ≥ 3 phys px — `scripts/layout_review.py:1256-1259`
   at `534ef4988`) and are fully judged today. Measured ratio
   distribution of the 39: **3 lines < 4.5:1** (all on
   `settings-0.5-1000`, all the 3.91:1 blend — would be fix-now once
   #2265 classes them Body); **6 lines in [4.5, 7.0)** — four at 6.33:1
   with ink (214,133,86) (`today-0.5-{600,1000,1500}`,
   `kiosk-today-0.5-1000`) and two at 5.94:1 with ink (154,156,163) ≈
   an 80% blend of text-secondary (`settings-0.5-1000`) — i.e. **wrong
   measurements that happen to pass**; **30 lines ≥ 7.0:1** (full- or
   near-token inks: (232,234,240) = text-primary on (20,22,28); near
   reads like (158,163,181) ≈ 90% of text-secondary). So ~23% of
   sub-scale judgments carry blend-contaminated numbers today; the
   sampler's own calibration law states core glyph pixels exist only at
   scale ≥ 1.0 (`scripts/layout_review.py:196-197`, `:204-205`).
4. **The prototype (the §4 reference implementation, applied to a
   scratch copy of the `534ef4988` script under `/var/tmp`, never in the
   tree) moves exactly what direction (a) intends**: corpus findings
   **byte-identical in both modes** (--geometry 3188 → 3188, removed 0,
   added 0; flag-less 2613 → 2613), skips **0 → 19** — one honest
   per-golden `[[skip]]` note per sub-scale golden, each naming its
   in-scope line count (settings-0.5-1000 n=10; widget-catalogue-0.5-500
   n=4; the task-view 0.5 cells n=3 …) — and two consecutive runs
   byte-identical (`cmp`). On the post-#2265 main the same posture
   additionally removes the false fix-now row(s) (§7's battery proves
   the removal set).
5. **Boundary answer (the dispatch question)**: "below manifest scale
   1.0" is the right boundary; a physical-height raise is not (D2).
   At scale 1.0 the sibling labels ("Sync via this Connection",
   "Restore" — h=6 phys at 0.5, skipped "by luck" of the height gate)
   render h=12–14 and the sampler reports the **raw token** — exactly
   the 7.12:1 of #2285's §3 table on settings-1.0-600/1000/1500 and
   settings-enabled-1.0-1000. The posture changes nothing at scale
   ≥ 1.0 (prototype: zero finding deltas corpus-wide); the height gate
   keeps its calibrated meaning there.

## 2. Premises (measured, with citations)

All line citations refer to `origin/main` @ `534ef4988` (= this lane's
HEAD). The three sibling chunks (#2209, #2265, #2281) move most of them;
**stage 2 re-derives every cited line on the landed main before
editing** (§12).

- P1 — Corpus oracle (binding spelling, AGENT-RULES.md): `python3 -B
  scripts/layout_review.py crates/taskboard-ui-slint/tests/goldens
  --geometry`. Advisory-first: exit 0 regardless of findings. Planner
  totals at `534ef4988`: 117 goldens, 3188 findings — A1 1207, A2 708,
  T1 596, M1 17, C1 22, **Q1 4**, I1 59, G1 24, G2 549, G3 2; skips 0.
  Flag-less mode: 2613 findings, the same Q1 4.
- P2 — Q1's admission gates live in `_eval_q1_line`
  (`scripts/layout_review.py:1245`, gates at `:1256-1259`): ncomp ≥
  `Q1_MIN_LINE_COMPONENTS` = 2 (`:221`), height ≥
  `Q1_MIN_LINE_HEIGHT_PX` = 8 phys px (`:206`), width ≥
  `Q1_MIN_LINE_WIDTH_PX` = 3 phys px (`:212`). The height gate's own
  calibration comment (`:200-205`) documents the sub-8-px failure mode
  ("at scale 0.5 a 14-px-em body line is ~7 phys px tall and every
  pixel is a blend … the measured ratio would report rasterization, not
  the token pair") and the extreme-tail sampler's domain ("isolates
  core glyph pixels … on every corpus scale ≥ 1.0", `:196-197`). The
  Switch line's h=8 sits exactly ON the gate boundary and slips through;
  its h=6 siblings are skipped only by that gate.
- P3 — The role-class split uses em = height / `EM_FRACTION` (0.70,
  `:139`) / scale (`_eval_q1_line:1281`); Large at em ≥
  `LARGE_TEXT_EM_LOGICAL` = 20 (`:181`), floors 4.5/3.0 (`:179-180`).
  Today's bare estimator inflates the Switch line to em 22.9 → Large →
  the blend passes at 3.0. #2265 replaces the bare recompute with
  `line_em(...)` (its plan §3 hunks; member-topology branches
  EM_FRACTION_ASC 0.85 / EM_FRACTION_ASC_DESC 1.0) — the honest
  reclassification that creates the row.
- P4 — Every Q1 finding grades fix-now (`grade_for`,
  `scripts/layout_review.py:1765-1769`: "a sub-floor ratio is a real
  defect wherever it renders") — so post-#2265 the blend row lands as a
  **false fix-now** on a pair token_tests.rs enforces at 7.12:1
  (#2285 §4–5: dark disabled 7.12, light disabled 5.69, every declared
  text-secondary × EVERY_SURFACE pair passes at MinRatio::Body).
- P5 — The honest-skip mechanism exists and is the recorded precedent:
  `detect_t1` returns `(findings, skip_note, lines)` and suppresses its
  ladder judgment below `T1_MIN_LINES` with an explicit recorded note —
  "an honest skip — never silent" (`:1152-1156`, the note minted at
  `:1166-1167`); `analyze_golden` collects it (`:1796`); `run()` emits
  `{"golden", "note"}` rows (`:1885-1886`); the `--out` TOML writes
  `[[skip]]` tables (`:1898-1902`); the report renders a "Recorded
  skips (honest-skip, never silent)" section (`:2157-2162`). The T1
  suppression pin asserts on the note structurally
  (`not fs and skip is not None and "n=2" in skip`, `:2391-2398`) — the
  house shape for skip-note pins.
- P6 — The analyzer's pins are its `--self-test` cases (`self_test`,
  `:2257`; helper `findings_of(im, scale=1.0, name="")` at `:2267-2283`
  already takes a scale parameter and runs the identical detector chain;
  the direct `detect_q1` call inside self_test at `:2593` is scale-1.0
  only), and CI runs the self-test as a step of the check job (commit
  `c6d0155ba`, #2176). Today's pin count: **99, all passing** on
  `534ef4988`.
- P7 — The corpus's sub-scale axis is 19 goldens, **all at scale 0.5**
  (manifest.toml: 73 × 1.0, 19 × 0.5, 11 × 3.0, 8 × 1.5, 6 × 2.0). The
  0.5 cells are reachable configurations (design-logical window =
  width/scale; the manifest header records the axis semantics). Their
  stated purpose is the base-scale/kiosk legibility lever — the subject
  of #1894's text-size-floor audit, not Q1's token-pair floor.
- P8 — View-level scale-1.0 coverage of the 19 sub-scale goldens: 16
  belong to views with scale-1.0 sibling goldens (board ×3, today ×3,
  settings ×3 + enabled, task-view ×5, board-light, icon-probe,
  widget-catalogue). **Three views are captured ONLY at scale 0.5**:
  `kiosk-board-0.5-1000`, `kiosk-today-0.5-1000`,
  `today-habits-kiosk-0.5-1000` — for those, the honest skip note is
  the only Q1-side statement (their token-pair truth stays with
  token_tests.rs; filed as a coverage observation — see Completion
  bookkeeping).
- P9 — Direction (b)'s premise, measured correction: geometry sidecars
  EXIST for 12 of the 19 sub-scale goldens (board ×3, task-view ×5,
  today ×3, widget-catalogue; absent for settings-0.5-1000,
  board-light-0.5-600, icon-probe-0.5-392, kiosk-board/kiosk-today/
  today-habits-kiosk) — "the 0.5 cells carry no geometry sidecar" is
  true only for 7. (b) remains out of reach regardless: the blocker is
  the ink→element→declared-token mapping (a sidecar row carries
  label/id + geometry, not the role→token table; the analyzer is
  pixel-only today — its palette knowledge is limited to the two scrim
  constants), i.e. a new oracle mode, not a sidecar gap alone.
- P10 — Direction (c) is unsound without a token set, measured: a real
  sub-floor pair and a partial blend of a compliant pair are
  ratio-indistinguishable (both can measure 3.91:1 — the Switch blend
  and the #2285-filed 3.91 pair coincide numerically), so a
  "minimum-ink-saturation" gate either inverts against the plausible
  token set (= direction (b)'s machinery) or guesses a threshold that
  the 5.94:1 80%-blend lines sail through while still reporting
  rasterization. It also adds a second calibration-sensitive constant
  to the same `_eval_q1_line` body #2209 is guarding right now.
- P11 — The goldens are untouched by the three sibling chunks in pixel
  bytes (#2209: script-only; #2265: script-only; #2281: script-only) —
  every corpus number above transfers to the post-siblings main except
  where their findings deltas move Q1/T1 rows (§7 states the
  before/after battery on the landed main, which is immune to that
  drift).

## 3. Decisions (each with its reason)

- D1 — **Adopt direction (a): the scale-aware Q1 posture.** Reason: the
  issue recommends it and the measurements agree — (c) is unsound
  without a token set (P10), (b) needs an oracle mode that does not
  exist (P9), and (a) replaces 23%-contaminated sub-scale judgments
  with an honest note while losing only 30 clean measurements whose
  token-pair truth is enforced at the token level (token_tests.rs) and
  witnessed at scale 1.0 for 16 of 19 goldens. The sub-scale legibility
  question stays where the issue points: #1894.
- D2 — **The boundary is the manifest scale: `scale < 1.0` skips the
  whole golden's Q1 judgment; the height/width/ncomp gates stay
  unchanged for scale ≥ 1.0.** Reason: the calibration law's own domain
  statement is scale-based ("core glyph pixels … on every corpus scale
  ≥ 1.0", `:196-197`) — the posture simply enforces the domain the
  sampler was calibrated in. A physical-height raise (e.g. ≥ 9 px)
  re-rolls the dice (the Switch line sits exactly ON today's boundary;
  any raster change moves a blend line onto the new one) and keeps
  wrong-but-passing measurements flowing (the 5.94:1 80%-blend lines);
  scale ≥ 1.0 text measures ≥ 8 px by calibration, so the gates keep
  their meaning there. The corpus has no scale between 0.5 and 1.0
  today; a future 0.75 cell is covered automatically by the scale
  spelling.
- D3 — **The skip is an honest per-golden `[[skip]]` note through the
  existing mechanism, mirroring detect_t1's shape.** `detect_q1` returns
  `(findings, note)`; `analyze_golden` appends the note to its skips;
  `run()`/emit/`[[skip]]`/report sections are untouched (they already
  render it). The note carries the scale, the in-scope line count, the
  reason (sub-scale ink is an antialiasing blend, not the token pair —
  the sampler isolates core glyph pixels only at scale ≥ 1.0), and the
  pointer that token pairs stay enforced by token_tests.rs. Never a
  silent drop: the analyzer "only reports", and hiding findings needs a
  stated reason — the note IS that reason, per golden, per run.
- D4 — **The in-scope counter shares the gate law with `_eval_q1_line`
  through one small helper** (`_q1_line_in_scope`), so the note's count
  and the sampler's gates cannot drift apart. The helper reads the
  tuple shape-agnostically (`x0, y0, x1, y1, ncomp = line[:5]`) so it
  survives #2265's 5-tuple → 6-tuple line change without touching this
  chunk's code.
- D5 — **Three new self-test pins** (exact text in §5): the posture pin
  (sub-floor line at scale 0.5 → no Q1 finding), the boundary anti-pin
  (the same fixture at scale 1.0 → exactly one fix-now finding), and
  the honest-note pin (the scale-0.5 golden records a Q1 skip note with
  its in-scope count — the T1 suppression pin's structural shape, P5).
  The constructed fixture uses a FULL-ink sub-floor pair (2.74:1 —
  sub-floor at any role class) because constructed rects carry no
  antialiasing; the real-blend corpus side is §7's battery.
- D6 — **Reconciliation with #2265's D9: this chunk owns the row's
  removal; D9's verdict is superseded on that one point.** #2265's D9
  records the settings-0.5 Q1 fix-now row as "honest … the analyzer
  un-masking real a11y debt" — written against the belief that 3.91:1
  was the true pair. #2285's re-measurement proved the pair is 7.12:1
  (compliant, token-enforced), and this plan's census shows the sampled
  ink is a 60–65% blend. #2265's estimator change itself is untouched
  and still correct (the em correction is real; its T1 accounting
  stands). The row D9 predicts is removed by THIS chunk at its landing,
  replaced by the honest skip note; between the two landings the
  advisory catalogue transiently carries a false fix-now row —
  acceptable (advisory-only; the corpus is not a CI gate), and the
  recorded dispatch order (four chunks, one at a time, this one last)
  makes the window as short as the file's serialization allows. The
  reconciliation is commented on #2265 (Completion bookkeeping) so
  neither chunk assumes the other owns the row.
- D7 — **Sequencing: strictly after #2209, #2265 and #2281.** Reason:
  four chunks edit one file; the recorded order lands them one at a
  time. Stage 2 verifies all three markers before any work (§12);
  hunks are written to rebase cleanly against each sibling's landed
  shape (D4's tuple-agnostic helper; the constant anchored in the Q1
  sampling block after #2209's landed SWATCH_* constants; the pins
  appended after the landed siblings' pins).
- D8 — **Scope boundary: T1, I1, M1, A*, C1, G* are untouched below
  scale 1.0.** The T1 ladder judgment keeps its (advisory,
  fix-later/accept-as-legacy) sub-scale rows — its estimator is
  #2265's concern and its grades never fix-now. The posture suppresses
  ONLY Q1's pixel-sampled contrast judgment, the one invariant whose
  method is calibrated to scale ≥ 1.0 (P2). The corpus identity proof
  pins every other class byte-identical.

## 4. Allowed diff (the exact file set — nothing else)

One file, one behaviour:

```
scripts/layout_review.py
```

Hunks (positions at `534ef4988`; **all re-anchored on the landed main
at stage 2** — #2209 inserts SWATCH_* constants and a guard in
`_eval_q1_line`, #2265 inserts constants after `EM_FRACTION` (:139),
`line_em` before `group_lines` (:1090) and widens lines to 6-tuples,
#2281 inserts CHIP_* constants after GLYPH_MAX_WIDTH_LOGICAL (:154) and
filters in `panel_glyphs`/`detect_t1`):

1. Constants: in the Q1 sampling constants block (post-#2209: after the
   SWATCH_* constants near `Q1_LOCAL_NOISE_FLOOR`, `:230`), insert
   `Q1_SUBSCALE_MIN_SCALE = 1.0` with its measured-evidence comment
   (the census numbers of §1.3; the calibrated-constants law: the
   header comment at `:78-81` — evidence-commented, corpus-calibrated,
   never per-finding).
2. New helper `_q1_line_in_scope(line)` immediately before
   `_peel_container_fill` (`:1196`): the three admission gates in one
   place, tuple-agnostic to a 6th field (D4).
3. `_eval_q1_line` (`:1245`): replace the two gate checks
   (`:1256-1259`) with the helper call; keep the tuple unpack (post-#2265
   shape: 6 fields) and everything after untouched (the em recompute,
   scrim recovery, and #2209's swatch guard all stay).
4. `detect_q1` (`:1301`): return type → `tuple[list[dict], str | None]`;
   immediately after the scrim-flag computation, the sub-scale posture —
   `if scale < Q1_SUBSCALE_MIN_SCALE:` return `([], note)` with the
   note minted per D3 (in-scope count via the helper); the normal path
   returns `(findings, None)`.
5. `analyze_golden` (`:1776`): unpack the pair (`q1, q1_skip =
   detect_q1(...)`), `findings += q1`, and append `q1_skip` to the
   returned skips list next to the T1 note (`:1796`).
6. `self_test`: the three pins + their fixture builder appended after
   the landed Q1 pins (post-#2209/#2265: after theirs), before the
   summary `print()`; and the two existing `detect_q1` call sites
   inside self_test unpack the pair — `findings_of` (`:2279`) and the
   lmodal scrim pin (`:2593`).

Reference implementation (the exact planner-measured patch, prototype
verified end to end — the §5 RED/GREEN runs and the §7 battery ran
against exactly these hunks):

```python
# constants (in the Q1 sampling block, after #2209's SWATCH_* constants):
# Q1 sub-scale posture (#2288): below this manifest scale the sampler is
# out of its calibrated domain — the extreme-5%-tail ink isolation
# (Q1_INK_EXTREME_PERCENTILE) isolates core glyph pixels only at scale
# >= 1.0, and at scale 0.5 a 14-px-em body line is ~7 phys px tall with
# every pixel an antialiasing blend (Q1_MIN_LINE_HEIGHT_PX's calibration
# law). Measured 2026-12-23 sub-scale census (19 goldens, scale 0.5):
# 39 gate-clearing lines, 3 sampling 60-65% blends at 3.91:1 (the
# settings Switch-label artifact — the true pair is 7.12:1, enforced
# compliant by token_tests.rs) and 6 more on partial blends at
# 4.5-7.0:1. Judging those pairs reports rasterization, not the token
# pair; the token-pair truth stays with token_tests.rs and the
# scale-1.0 sibling goldens, and the sub-scale legibility question is
# #1894's. Q1 records an honest per-golden skip note instead (the T1
# population-suppression precedent) — never a silent drop.
Q1_SUBSCALE_MIN_SCALE = 1.0
```

```python
def _q1_line_in_scope(line) -> bool:
    """The sampler's cheap admission gates — the same law `_eval_q1_line`
    applies before sampling (a grouped multi-component line whose raster
    box is tall/wide enough to carry core ink pixels). Exposed so the
    sub-scale skip note (#2288) counts the lines it declines to judge.
    Reads the first five fields so a future line-tuple extension (the
    #2265 members field) cannot desync the count from the gates."""
    x0, y0, x1, y1, ncomp = line[:5]
    return (
        ncomp >= Q1_MIN_LINE_COMPONENTS
        and y1 - y0 + 1 >= Q1_MIN_LINE_HEIGHT_PX
        and x1 - x0 + 1 >= Q1_MIN_LINE_WIDTH_PX
    )
```

```python
# inside detect_q1, after canvas_scrim_flags(gbg_t):
    if scale < Q1_SUBSCALE_MIN_SCALE:
        in_scope = sum(1 for line in lines if _q1_line_in_scope(line))
        return [], (
            f"Q1: skipped (scale {scale} < {Q1_SUBSCALE_MIN_SCALE:g}; "
            f"n={in_scope} line(s) in sampling scope; sub-scale ink is an "
            "antialiasing blend, not the token pair — the sampler isolates "
            "core glyph pixels only at scale >= 1.0; token pairs stay "
            "enforced by token_tests.rs)"
        )
```

```python
# inside _eval_q1_line, replacing the two gate checks (keep the unpack):
    if not _q1_line_in_scope(line):
        return None  # single component (icon/dot/pill/stem) or sub-gate raster size
```

No other file changes: no goldens, no sidecars, no manifest, no CI
files, no docs.

## 5. Proof protocol (TDD: RED first, GREEN after, bite-proofs)

Stage 2 works TDD: the three pins land in `self_test` FIRST (working-tree
state before the posture), the RED run is quoted, then the §4 hunks land
and the GREEN run is quoted. Both quotes go into the commit body.

The pins (exact text; fixture in the house constructed-case style,
assertions structural only — the note check follows the T1 suppression
pin's recorded shape, P5):

```python
    # --- Q1 sub-scale posture (#2288) ---------------------------------------
    # Below manifest scale 1.0 the sampler is out of its calibrated domain
    # (Q1_INK_EXTREME_PERCENTILE / Q1_MIN_LINE_HEIGHT_PX: core glyph pixels
    # exist only at scale >= 1.0), so Q1 judges nothing there and records an
    # honest skip note — the T1 population-suppression precedent. The
    # constructed proxy uses a FULL-ink sub-floor pair (2.74:1 — sub-floor at
    # any role class) because constructed rects carry no antialiasing; the
    # real-blend corpus side is the corpus battery. The same fixture at
    # scale 1.0 must still emit exactly one fix-now finding — the posture
    # must not leak above the boundary (removing the posture re-reddens the
    # first pin; widening it past 1.0 re-reddens the second).
    def q1_subscale_fixture() -> Image.Image:
        ink = (90, 100, 120)  # 2.74:1 on the (29,32,40) canvas
        im = _canvas(200, 80, bg=(29, 32, 40))
        _rect(im, 40, 20, 45, 27, color=ink)  # glyph block 1
        _rect(im, 48, 20, 53, 27, color=ink)  # glyph block 2 (gap 3 <= LINE_X_GAP_LOGICAL x 0.5)
        return im

    fs = [f for f in findings_of(q1_subscale_fixture(), scale=0.5) if f["invariant"] == "Q1"]
    check(
        "Q1 sub-scale posture: a sub-floor line at scale 0.5 emits no finding",
        not fs,
    )
    fs = [f for f in findings_of(q1_subscale_fixture(), scale=1.0) if f["invariant"] == "Q1"]
    check(
        "Q1 sub-scale posture: the same line at scale 1.0 still emits one fix-now finding",
        len(fs) == 1 and fs[0]["grade"] == "fix-now",
    )
    _, sk = analyze_golden(np.asarray(q1_subscale_fixture(), dtype=np.int16), 0.5, name="")
    check(
        "Q1 sub-scale posture: the scale-0.5 golden records an honest Q1 skip note with its in-scope count",
        any(s.startswith("Q1:") and "n=1" in s for s in sk),
    )
```

**Stage-3 correction (measured on the landed tree at `3f7d33b1c`,
base `988bf33b1`):** the review adds a FOURTH pin to this block —
the per-golden honesty law's zero-count case, which the three pins
above do not cover (their only note fixture has n=1, so the B3b
regression below left all three green). The added pin, folded into
the chunk commit (+18 lines, `self_test` only): a scale-0.5 canvas
whose single glyph-sized block groups into a line with ncomp=1 —
below `Q1_MIN_LINE_COMPONENTS` — must still record its skip note
with count 0 (the recorded structural shape: `startswith("Q1:")`
and `"n=0" in s`); the counter runs over a NON-EMPTY line list, so
a count-all-lines regression cannot hide either. GREEN at
`3f7d33b1c`: **111 PASS, 0 FAIL**; the corpus outputs are
byte-identical to the pre-review tip's (the pin is self_test-only).

**RED — planner-measured on this box** (Python 3.13's `python3 -B`, the
pins added to the unpatched `534ef4988` script in a scratch copy under
`/var/tmp`; stage 2 must reproduce this run and quote it — expected
shape: exactly 2 FAILs, the anti-pin and all 99 existing pins PASS,
exit 1):

```
$ python3 -B <scratch>/red_variant.py --self-test; echo "exit=$?"
self-test FAIL: Q1 sub-scale posture: a sub-floor line at scale 0.5 emits no finding
self-test PASS: Q1 sub-scale posture: the same line at scale 1.0 still emits one fix-now finding
self-test FAIL: Q1 sub-scale posture: the scale-0.5 golden records an honest Q1 skip note with its in-scope count
self-test: 2 failure(s)
exit=1
```

(Measured: exit=1, 100 PASS lines = the 99 existing pins + the
anti-pin; on the post-#2265 main the posture pin's RED shape may gain
class wording but not its verdict — the fixture is sub-floor at any
role class, so the pin is estimator-proof.)

**GREEN — planner-measured, same box, the §4 hunks applied** (stage 2
must reproduce):

```
$ python3 -B <scratch>/patched_with_pins.py --self-test; echo "exit=$?"
self-test PASS: Q1 sub-scale posture: a sub-floor line at scale 0.5 emits no finding
self-test PASS: Q1 sub-scale posture: the same line at scale 1.0 still emits one fix-now finding
self-test PASS: Q1 sub-scale posture: the scale-0.5 golden records an honest Q1 skip note with its in-scope count
self-test: all invariants pinned (compliant → clean, misaligned → finding)
exit=0
```

(102 pins total: the landed main's pins — 99 at `534ef4988`, plus the
siblings' landed pins — plus these three; zero failures.)

**Bite-proofs** (which single revert re-reddens which pin; all
planner-measured):

- Reverting the posture block in `detect_q1` (the early return) AND its
  `analyze_golden` append re-reddens the posture pin and the note pin —
  the RED run above IS that revert. The corpus-level bite (once #2265
  has landed): reverting re-adds exactly the settings-0.5 false fix-now
  rows and nothing else (§7).
- The boundary anti-pin is green in both states; it re-reddens ONLY if
  the posture is WIDENED past scale 1.0 — measured: setting
  `Q1_SUBSCALE_MIN_SCALE = 1.1` re-reddens exactly the anti-pin
  (exit 1, the other two pins stay green). That asymmetry is the trap
  the anti-pin exists to catch; stage 3 re-checks it explicitly.
- The honest-note pin re-reddens if the note is dropped below the
  in-scope-count floor (e.g. minting the note only when in_scope > 0 —
  the corpus's n=0 goldens must still record the note: the skip is
  per-golden honesty, not per-line).

**Stage-3 correction (bites re-taken at `3f7d33b1c`, with the fourth
pin above):** the B3b spelling in this bullet left ALL THREE stage-2
pins green when measured at the pre-review tip — only the corpus's
five n=0 goldens caught it (19 → 14 notes). With the fourth pin the
self-test is the catcher: B3b re-reddens EXACTLY the zero-scope pin
(exit 1, 110 PASS, 1 FAIL); B1 (posture + append reverted) re-reddens
the posture, honest-note and zero-scope pins together (exit 1,
108 PASS, 3 FAIL); B3a (note minted without its count) re-reddens
both note pins (exit 1, 109 PASS, 2 FAIL); B2 (boundary widened to
1.1) leaves the zero-scope pin green while re-reddening the anti-pin
plus the 11 landed scale-1.0 Q1 pins (exit 1, 99 PASS, 12 FAIL) —
asymmetry unchanged.

**Calibration re-verification (stage 2, on the landed main, before
finalising)**: re-run the sub-scale census (the instrumented wrapper
over the pipeline: per sub-scale golden — grouped lines, gate-clearing
lines, ratio distribution; §1.3's numbers are the `534ef4988` baseline)
AND enumerate the landed main's Q1 rows on the 19 sub-scale goldens
(the post-#2265 false fix-now set). If the census moved materially
(a sub-scale line now measuring full-token ink at ratio < 4.5 — a REAL
sub-floor pair would be a true finding worth keeping visible), STOP and
report instead of silently proceeding.

## 6. Gates (a Python-only chunk)

No cargo beyond the format check and the pre-commit hook (the
dispatcher's rule for Python-only chunks, restated verbatim in both
stage prompts):

- Pre-commit hook (automatic on the commit; `.py`-only diffs take the
  docs-only clippy mode — no staged Rust paths, and this lane's target
  dir has never built, so the hook's clippy step skips per #2211;
  `.githooks/pre-commit:77-82`). Never `--no-verify`.
- `scripts/memory-gate.sh --preflight cargo fmt --all -- --check`
  (compiles nothing → preflight mode per AGENT-RULES.md).
- `python3 -m py_compile scripts/layout_review.py` — the Python syntax
  gate; clean exit required (run it with the file OUTSIDE the tree or
  accept the `__pycache__` side-effect and remove it — `git status
  --short` must be clean of scratch).
- `python3 -B scripts/layout_review.py --self-test` — exit 0, all pins
  passing (the landed main's count + these three; 99 + siblings' + 3 at
  plan time — quote the exact counts measured at stage 2).
- The corpus oracle + identity battery (§7), both modes.
- The full workspace suite, the coverage trio, clippy, cargo deny,
  nextest: NOT this chunk's gates — no `.rs` byte changes, and CI runs
  them authoritatively on the PR. **Never the coverage trio locally;
  never `cargo mutants`** (mutations only in dedicated mutation work,
  operator ruling 2026-12-16). Every cargo invocation — the fmt check
  included — routes through `scripts/memory-gate.sh` (preflight for
  fmt).
- SonarCloud duplication gate: NOT APPLICABLE — the gate analyses `.rs`
  only and this chunk stages no `.rs` bytes. Its replacement here is
  the `py_compile` gate + the self-test + the two-run byte-identity
  proof of §7. No `dupscan.py` run is required.

## 7. Corpus proof (planner-measured at 534ef4988; stage 2 re-proves on the landed main)

Command shape (both modes; `--out` under `/var/tmp`, never in the
tree):

```sh
python3 -B scripts/layout_review.py crates/taskboard-ui-slint/tests/goldens --geometry --out /var/tmp/findings-after.toml
python3 -B scripts/layout_review.py crates/taskboard-ui-slint/tests/goldens --out /var/tmp/findings-after-nogeo.toml
```

**Planner-measured delta (the prototype = the §4 reference
implementation, on the `534ef4988` tree)**:

- `--geometry`: findings byte-identical, 3188 → 3188 (removed: 0,
  added: 0; a finding-by-finding identity diff over the full list shows
  no change; every invariant class unchanged). Flag-less: identical,
  2613 → 2613.
- Skips: 0 → 19 — one per sub-scale golden, every note starting "Q1:",
  each carrying its in-scope count (measured counts: settings-0.5-1000
  n=10, widget-catalogue-0.5-500 n=4, the six task-view-0.5 cells
  n=3 each (task-view-0.5-{500,600-700,600-900,700,900,1500-900} —
  stage-2 correction 2026-12-23: the planner list named five, which
  sums 36 and contradicts the sum of 39 below; the corpus carries six),
  today-0.5-{600,1000,1500} n=1 each,
  kiosk-today-0.5-1000 n=1, today-habits-kiosk-0.5-1000 n=2,
  board-light-0.5-600 n=1, board-0.5-{600,1000,1500} n=0,
  kiosk-board-0.5-1000 n=0, icon-probe-0.5-392 n=0 — the n=0 rows are
  the honest statement that no sub-scale line is in sampling scope
  there; sum = 39, the census's gate-clearing set). Stage 2 re-derived
  these counts on the landed post-#2209+#2265+#2281 tree: every count
  above is unchanged there (the siblings' filters move the corpus's
  grouped-line total, 631 → 622, not any in-scope count).
- Two consecutive `--geometry` runs byte-identical (`cmp`) — measured.
- Self-test: 99 → 102 pins, 0 failures (§5).

**Stage 2's battery on the landed main** (the post-#2209+#2265+#2281
tree; the exact numbers there are the landed tree's, not these):

1. BEFORE run (the landed main, pre-patch working tree or a scratch
   copy of the pre-patch script under `/var/tmp`): quote the totals and
   **enumerate the Q1 findings on the 19 sub-scale goldens** — the
   premise re-proof. Expected shape: the post-#2265 false fix-now
   row(s) on `settings-0.5-1000` (D9's predicted one row at padded
   region (867,316) 79x12; the census's other two 3.91:1 candidates
   only if #2265's branches class them Body — measure, do not assume).
   **If the landed main shows NO Q1 finding on any sub-scale golden
   (e.g. #2265 landed without the row, or a sibling already suppresses
   it): STOP and report — the premise changed; the issue may close
   without code.**
2. AFTER run (the patch applied): the delta must be exactly — Q1: the
   settings-0.5 false fix-now row(s) removed; skips: +19 per-golden Q1
   notes (in-scope counts re-derived on the landed tree — #2281's chip
   filter can move them, e.g. widget-catalogue-0.5-500); every other
   invariant class byte-identical; every scale ≥ 1.0 golden's findings
   byte-identical (the `habit-history-1.0-1000` row survives
   byte-identical — it is scale 1.0 and must keep firing).
3. Two consecutive AFTER runs byte-identical (`cmp`), both modes.

A delta beyond "the settings-0.5 Q1 removals + 19 skip notes, nothing
else, both modes" is a STOP-and-report condition.

## 8. Golden ledger

**Expectation: no golden, sidecar, or manifest byte moves — EMPTY
ledger.** The analyzer only READS the goldens (`run()` opens the PNGs
and sidecars; nothing writes into
`crates/taskboard-ui-slint/tests/goldens/`), and the allowed diff (§4)
contains no golden paths. Named proofs:

- `git status --short` after the corpus runs shows only
  `scripts/layout_review.py` modified (the `--out` files live under
  `/var/tmp`; any `scripts/__pycache__/` from `py_compile` is removed —
  never committed).
- `git diff origin/main...HEAD -- crates/taskboard-ui-slint/tests/`
  is empty at stage 3 review.
- The sidecar `.geometry.toml` files are unaffected (no named-element
  change — the golden-ledger rule concerns UI-crate changes; this
  chunk touches none).
- CI's Code Coverage job is unaffected in expectation (no `.rs`
  lines); no coverage artefact is re-baselined.

## 9. UX journey

**None — nothing a user of the app sees.** `scripts/layout_review.py`
is an advisory, offline analysis tool over the committed golden corpus;
it never gates, ships in no binary, and exposes no verb, badge, view,
or setting a human can perceive or act on (docs/ux_planning.org §1's
exemption — the same one the #1912/#2268, #2209, #2265 and #2281 plans
recorded for the same file). The observable change is confined to the
analyzer's findings output: no Q1 judgment below manifest scale 1.0,
replaced by 19 honest per-golden skip notes. No UX journey plan is
cited or needed; `scripts/ux-coverage.sh` has no plan to gate.

## 10. Merge class

**ON GREEN.** Same class as PR #2268 and the #2209/#2265/#2281 chunks
for the same reasons: offline analyzer, no user-visible surface, no
golden bytes, no CI wiring change (the new pins ride the existing
`--self-test` CI step from `c6d0155ba`/#2176 — CI's check job executes
them, which is exactly the desired regression net; no workflow file is
edited, so this is not a tool-policy change). Stage 3 ends at
PR-open; the dispatcher owns the CI watch, the `mergeStateStatus CLEAN`
verification, teardown, and the at-merge issue closures (`Closes
#2288`; #2265, #2209's issue, #2281, #1894 stay open — commented, not
closed).

## 11. Boundaries — what this chunk is NOT (so nobody re-derives it)

- Not #2265 (T1/Q1 em estimator): the em computation is untouched; the
  T1 ladder keeps its sub-scale rows; the chunk lands after #2265 and
  removes the ONE Q1 row its D9 predicted — with the recorded
  reconciliation (D6, commented on #2265).
- Not #2209 (Q1 swatch-fill sampler guard): the guard and its three
  constants are untouched; at sub-scale the guard simply never runs
  (the posture returns before sampling). Its pins stay green.
- Not #2281 (T1 chip-solid exemption): discovery is untouched; the
  16 chip rows and the 4 residue rows stay; only #2281's knock-on
  effect on the in-scope counts is re-derived at stage 2.
- Not #1894 (the base-scale legibility audit): "0.5-scale text is
  small/washed" is that audit's subject; this chunk only stops Q1 from
  claiming token-pair verdicts its sampler cannot measure, and hands
  the per-golden notes to the audit as the machine-readable pointer.
- Not the token-level question (do any declared pairs sit sub-floor?):
  token_tests.rs owns it; this chunk's evidence (#2285 §4) shows every
  declared text-secondary pair passing.
- Not the kiosk-coverage gap (P8's three 0.5-only views): filed as its
  own backlog issue (Completion bookkeeping) — adding scale-1.0 kiosk
  cells is a corpus change, out of this chunk's file set.

**Ordering**: this chunk lands AFTER #2209, #2265 and #2281 (hard
gates — §12). It is last in the recorded dispatch order for this file;
no sibling depends on it.

## 12. Sequencing versus the three neighbours (exact functions and hunks)

- **#2209** (`fix/layout-review-swatch-ink-sampler-2026-12-23`, in
  implementation): adds three SWATCH_* constants in the Q1 sampling
  block (after `Q1_LOCAL_NOISE_FLOOR`), a guard inside `_eval_q1_line`
  between the extreme-tail computation and the ink sampling, two pins
  at the end of `self_test`. **Overlap with this chunk: the constants
  block (both anchor there) and `_eval_q1_line`'s body (their guard
  mid-body, our gate refactor at the head — textually disjoint)**.
  Landed-state marker stage 2 verifies FIRST:
  `git grep "SWATCH_TAIL_SHARE" origin/main -- scripts/layout_review.py`
  must match; our constant is inserted after theirs on the landed tree.
- **#2265** (`test/layout-review-em-estimator-2026-12-23`): constants
  after `EM_FRACTION` (`:139`), helper `line_em` before `group_lines`,
  `group_lines` returns 6-tuples (5 fields + members), `detect_t1` and
  `_eval_q1_line` unpack 6 and compute em via `line_em`, four pins.
  **Overlap with this chunk: `_eval_q1_line`'s head (their 6-field
  unpack + em line vs our gate refactor)** — D4's helper reads
  `line[:5]`, so it is invariant to their tuple widening; stage 2
  writes hunk 3 against THEIR landed unpack. Marker:
  `git grep "def line_em" origin/main -- scripts/layout_review.py`.
- **#2281** (`test/layout-review-swatch-chip-as-line-2026-12-23`):
  CHIP_SOLID_FILL/CHIP_MIN_SIDE_LOGICAL constants after
  `GLYPH_MAX_WIDTH_LOGICAL` (`:154`), a chip-solid filter in
  `panel_glyphs`'s emit loop and a statement in `detect_t1` after the
  glyph merge. **Overlap with this chunk: none textually** (disjoint
  functions); its filter can change the sub-scale in-scope counts
  (chip candidates removed before grouping) — §7's step 2 re-derives
  the counts on the landed tree. Marker:
  `git grep "CHIP_SOLID_FILL" origin/main -- scripts/layout_review.py`.
- **#1912/#2268** (landed — this lane's base `534ef4988`): `panel_glyphs`,
  `canvas_scrim_flags`, the `extra_glyphs` parameter — consumed as is.

All three markers must match BEFORE any work; otherwise STOP and
report (the §7 battery's expectations are stated against the
post-siblings Q1/T1 baseline).

## 13. Stage-2 prompt (paste-ready)

```text
You are the stage-2 IMPLEMENTATION agent for chunk #2288 ("layout_review.py Q1 sub-scale skip posture", branch fix/layout-review-q1-scale-ink-mode-2026-12-23) in the taskboard repo.

BINDING RULES (read first, in this order):
1. /var/tmp/tbdisp-verify/AGENT-RULES.md — the dispatcher's rules (law).
2. .artifacts/templates/stage-digests/implementer.md — your stage digest.
3. docs/agent_dispatch.org and AGENTS.md.
4. The stage-1 plan: .artifacts/plans/2026-12-23-layout-review-q1-subscale-posture-plan.md (committed on your branch) — its §3 decisions, §4 allowed diff, §5 proof protocol and §7 corpus proof are binding; deviations need a recorded reason.
5. Issue #2288 WITH its comments: gh api repos/D4id4los/taskboard/issues/2288 and .../issues/2288/comments.

SEQUENCING GATE (your first action, before any work): chunks #2209, #2265 and #2281 must ALL have landed on origin/main — this chunk is LAST of four on one file. Verify ALL three markers: git fetch origin --prune, then git grep "SWATCH_TAIL_SHARE" origin/main -- scripts/layout_review.py, git grep "def line_em" origin/main -- scripts/layout_review.py, and git grep "CHIP_SOLID_FILL" origin/main -- scripts/layout_review.py must ALL match. If any is missing: STOP and report — do not implement against a tree that lacks the predecessors.

PREMISE RE-PROOF (your second action, plan §7 step 1): run the corpus oracle on the landed main BEFORE your patch — python3 -B scripts/layout_review.py crates/taskboard-ui-slint/tests/goldens --geometry --out /var/tmp/findings-landed.toml — and enumerate the Q1 findings on the 19 scale-0.5 goldens. Expected: the post-#2265 false fix-now row(s) on settings-0.5-1000 (the 3.91:1 blend line(s) — plan §7 names the candidates). If there are NONE (and none can exist — e.g. the estimator no longer classes them Body): STOP and report; the issue may close without code.

THE CWD TRAP (binding): your shell resets its working directory on EVERY command — every command starts with: cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-layout-review-q1-scale-ink-mode-2026-12-23 &&  — never read or measure code in /home/viktoria/src/taskboard (a main checkout whose local main is stale, and a DIFFERENT clone from this lane's). Check git rev-parse --abbrev-ref HEAD and git status --short before you touch anything. Your worktree and branch already exist (the stage-1 docs commit is landed on the branch). If the worktree is missing, recreate it anchored to THIS lane family's primary checkout: git -C /home/viktoria/nextcloud/viktoria/programming/taskboard worktree add /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-layout-review-q1-scale-ink-mode-2026-12-23 fix/layout-review-q1-scale-ink-mode-2026-12-23 — never git worktree add <path> main. Then run scripts/worktree-doctor.sh from that same primary checkout first (nonzero exit = a resource floor is breached: STOP and report).

IMPLEMENTATION (TDD, exactly per the plan):
1. git rebase onto the fetched origin/main (the branch carries only the stage-1 docs commit; replay is clean — the rebase dance: git fetch origin --prune; git rebase origin/main; resolve nothing unless a real conflict appears). A replay skips the pre-commit hook (docs/agent_dispatch.org §2 #1796): after the rebase re-run the pre-commit-equivalent pair at the tip — scripts/memory-gate.sh --preflight cargo fmt --all -- --check — before working on.
2. RED: add the three pins + fixture from plan §5 to self_test() EXACTLY as quoted (after the landed siblings' Q1 pins), run python3 -B scripts/layout_review.py --self-test, and quote the failing output (expected: exactly 2 FAILs — the posture pin and the honest-note pin; exit 1; the boundary anti-pin and all landed pins pass).
3. GREEN: apply the §4 hunks (the reference implementation — semantics may not change; naming/style may; re-anchor each hunk on the landed tree per §4's citations; the helper reads line[:5] so #2265's 6-tuples pass through unchanged), run the self-test again: exit 0, all pins passing (landed count + 3). Quote both runs for the commit body.
4. Census + premise re-verification (plan §5): re-run the sub-scale census and the landed-main Q1-row enumeration (plan §7 step 1's wrapper) on the patched tree. If a sub-scale line now measures full-token ink at ratio < 4.5 (a REAL sub-floor pair), STOP and report — do not silently proceed past a true finding.
5. Corpus proof (plan §7): run the oracle in BOTH modes before and after (before = the pre-patch tree: git stash the hunks or use a scratch copy of the pre-patch script under /var/tmp, never in the tree); prove: exactly the settings-0.5 Q1 removals (the enumerated post-#2265 set) + 19 per-golden Q1 skip notes added, every other invariant class byte-identical, every scale >= 1.0 golden byte-identical (the habit-history-1.0-1000 row surviving byte-identical), and two consecutive runs byte-identical (cmp). Record the totals with the commit they were measured at.
6. Golden ledger (plan §8): git status --short must show only scripts/layout_review.py (remove any scripts/__pycache__ py_compile left); git diff origin/main...HEAD -- crates/taskboard-ui-slint/tests/ must be empty.

GATES (Python-only chunk — no cargo beyond fmt and the hook):
- The pre-commit hook runs on your commit (a .py-only diff takes the docs-only clippy mode; this lane's target dir has never built so the clippy step skips per #2211). Never --no-verify.
- scripts/memory-gate.sh --preflight cargo fmt --all -- --check (preflight mode; compiles nothing).
- python3 -m py_compile scripts/layout_review.py — clean.
- python3 -B scripts/layout_review.py --self-test — exit 0, all pins passing.
- The §7 corpus battery, both modes.
- NOT your gates: the coverage trio (never locally — CI's Code Coverage job is the oracle), cargo clippy, cargo deny, nextest, cargo mutants (never — mutations only in dedicated mutation work, operator ruling 2026-12-16), the SonarCloud dupscan (.rs-only; replaced by py_compile + the self-test + the byte-identity proof).

LONG-COMMAND DISCIPLINE (binding, verbatim): a subagent is killed after ~600s without observable activity — any command expected over ~5 minutes runs backgrounded with short interleaved polls and useful work between polls; commit all landed work BEFORE any wait. When the gate lock is contended and no other useful work remains, never block: commit all landed work, report "gate deferred: lock held by <holder>", and end the stage. Every cargo invocation routes through scripts/memory-gate.sh (preflight mode for the fmt check). Before committing: grep MemAvailable /proc/meminfo must be >= 16000000 kB.

RULES THAT BIND THE CODE: no text assertions beyond the recorded skip-note structural shape (the T1 suppression pin's precedent: note is not None plus the "n=1" structural marker; findings asserted as counts/grades/structure); no per-finding tuning (Q1_SUBSCALE_MIN_SCALE is the calibration law's own domain boundary, evidence-commented); one behaviour, one test, lowest layer (the pins live in self_test — do not add golden-level duplicates); scratch never lands (the census wrapper, the RED/GREEN variants and the --out files live under /var/tmp); scripts/layout_review.py carries no SPDX header today — do not add one (match the file as it is); background hygiene: stop only background commands YOU started, by the task id or PID your own tool call returned — never kill by a command pattern (the dispatcher's tbdisp-* landing chains run on this box).

COMMIT: exactly one commit, fix(layout-review): Q1 records an honest skip note below manifest scale 1.0 (#2288), body = the RED and GREEN self-test quotes, the premise re-proof (the landed main's sub-scale Q1 rows), the corpus before/after totals per mode with the commit measured at. Amend later review fixes into it (no duplicate-subject fixups).

No push, no PR — shipping is stage 3's last task. Never push to or merge main.

BACKLOG (standing authorization): the moment you find out-of-scope work, search first (gh issue list --repo D4id4los/taskboard --search "<keywords>" --state all --limit 20) and comment on the existing issue or file a new backlog: issue with the FULL label set (queue backlog; category; priority; effort; scope — existing labels only). Report the numbers.

Report: per-gate results, the sequencing-marker checks, the premise re-proof, the RED/GREEN quotes, the corpus identity proof (removals/skips per mode), the census outcome, any deviation from the plan and why.
```

## 14. Stage-3 prompt (paste-ready)

```text
You are the stage-3 REVIEW agent for chunk #2288 ("layout_review.py Q1 sub-scale skip posture", branch fix/layout-review-q1-scale-ink-mode-2026-12-23).

BINDING RULES (read first, in this order):
1. /var/tmp/tbdisp-verify/AGENT-RULES.md — the dispatcher's rules (law).
2. .artifacts/templates/stage-digests/reviewer.md — your stage digest.
3. docs/agent_dispatch.org and AGENTS.md.
4. The stage-1 plan: .artifacts/plans/2026-12-23-layout-review-q1-subscale-posture-plan.md — §5 proof protocol, §7 corpus proof, §8 golden ledger and §11 boundaries are your review checklist; the code-quality mandate below applies to you.
5. Issue #2288 WITH its comments.

THE CWD TRAP (binding): every command starts with: cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-layout-review-q1-scale-ink-mode-2026-12-23 &&  — never read or measure code in /home/viktoria/src/taskboard. Check git rev-parse --abbrev-ref HEAD and git status --short before you touch anything.

BEGIN BY REBASING ONTO MAIN: git fetch origin --prune; git rebase origin/main (drop already-merged duplicates if any; resolve only real conflicts); push --force-with-lease if the rebase rewrote history — after stage 3 opens the PR, per its SHIP step. A rebase replay skips the pre-commit hook (docs/agent_dispatch.org §2 #1796): re-run scripts/memory-gate.sh --preflight cargo fmt --all -- --check and python3 -B scripts/layout_review.py --self-test at the rewritten tip before reviewing.

REVIEW the full branch diff versus the post-rebase base (git diff origin/main...HEAD) against the plan's acceptance criteria:
1. Diff shape: EXACTLY scripts/layout_review.py — one constant (Q1_SUBSCALE_MIN_SCALE) in the Q1 sampling block with its evidence comment, the _q1_line_in_scope helper (reading line[:5]), the _eval_q1_line gate refactor, the detect_q1 posture + tuple return, the analyze_golden unpack/append, the findings_of and lmodal call-site unpacks, three pins + fixture at the end of self_test. Any other path is a finding. git diff origin/main...HEAD -- crates/taskboard-ui-slint/tests/ must be empty (golden ledger, plan §8).
2. The pins must not have been weakened: the posture pin asserts NO Q1 finding at scale 0.5; the boundary anti-pin asserts exactly one fix-now finding at scale 1.0; the honest-note pin asserts a recorded Q1 note carrying the in-scope count (the T1 suppression pin's structural shape). Labels and fixtures match plan §5 verbatim (modulo recorded, reasoned adjustments).
3. The posture sits at the head of detect_q1 after the scrim-flag computation and before the per-line loop; the constant is the calibration law's own domain boundary (evidence-commented, no per-finding tuning); the note names the scale, the in-scope count, the blend reason and the token_tests.rs pointer (an honest skip — never silent).
4. Re-run the §7 corpus battery yourself in BOTH modes: exactly the settings-0.5 Q1 removals + 19 skip notes, every other class byte-identical, every scale >= 1.0 golden byte-identical, the habit-history-1.0-1000 row surviving byte-identical, two consecutive runs byte-identical (cmp). Quote totals with the commit measured at. A delta beyond that is a BLOCKER: diagnose, do not re-baseline expectations.
5. The scale-1.0 behaviour is the chunk's bite boundary — verify the boundary anti-pin is present AND the corpus shows zero finding change at scale >= 1.0; this is the invariant that could silently break if the posture were widened past 1.0 (plan §5's measured widening bite: Q1_SUBSCALE_MIN_SCALE = 1.1 re-reddens exactly that pin).
6. Single-revert bite-proofs hold: reverting the posture + append re-reddens the posture and note pins (plan §5 RED); no single revert re-reddens the anti-pin except widening the constant past 1.0 (plan §5).
7. Sequencing held: the three predecessor markers exist on the base (git grep SWATCH_TAIL_SHARE / def line_em / CHIP_SOLID_FILL against origin/main); the hunks sit against the siblings' landed shapes (the helper reads line[:5]; the constant follows the landed SWATCH_* block; the pins follow the landed pins).

CODE-QUALITY MANDATE (stage 3, every chunk): beyond functional review, evaluate (a) code quality: naming, comment discipline (comments state constraints, not narration), no dead code or speculative generality, test quality per AGENTS §5; (b) the Single Responsibility Principle: the posture stays inside detect_q1's single job (it must not reach into discovery, grading, or reporting); (c) a single level of abstraction per function body: the posture block reads as one named decision (scale below the calibrated domain → record and return), not a mixed-level blob. Findings are fixed on the branch like any other finding.

GATES (Python-only chunk): the pre-commit hook (automatic), scripts/memory-gate.sh --preflight cargo fmt --all -- --check, python3 -m py_compile scripts/layout_review.py, python3 -B scripts/layout_review.py --self-test (exit 0, all pins passing), the §7 corpus battery both modes. NOT yours: the coverage trio (never locally — CI's Code Coverage job is the oracle), cargo mutants (never — mutations only in dedicated mutation work, operator ruling 2026-12-16), nextest, cargo clippy, cargo deny, the dupscan (.rs-only; replaced by py_compile + self-test + byte-identity per plan §6).

Fix every finding on the branch by amending the single fix(layout-review) commit (no duplicate-subject fixups; every commit lands on main verbatim and must stand alone).

SHIP (your scope ends at PR-open): push the branch (git push --force-with-lease origin fix/layout-review-q1-scale-ink-mode-2026-12-23), open the PR to main with gh: title fix(layout-review): Q1 records an honest skip note below manifest scale 1.0 (#2288); body Closes #2288 (the ONLY close-keyword line) plus related-not-closed: #2265 (the estimator whose D9 row this supersedes — commented), #2209 and #2281 (the landed sibling chunks), #2285 (the origin re-measurement), #1894 (the sub-scale legibility audit this hands its pointer to). Do NOT watch CI — the dispatcher owns gh pr checks --watch, the mergeStateStatus CLEAN verification, teardown, and at-merge closures. main is branch-protected; never merge.

LONG-COMMAND DISCIPLINE (binding, verbatim): a subagent is killed after ~600s without observable activity — any command expected over ~5 minutes runs backgrounded with short interleaved polls and useful work between polls; commit all landed work BEFORE any wait. Gate-lock contention: never block — commit, report "gate deferred: lock held by <holder>", end the stage. Every cargo invocation routes through scripts/memory-gate.sh (preflight for the fmt check). Before committing: grep MemAvailable /proc/meminfo >= 16000000 kB.

BACKGROUND HYGIENE (binding): stop only background commands YOU started, by the task id or PID your own tool call returned; never kill by a command pattern — the dispatcher's tbdisp-* landing chains and other agents' commands run on this box.

BACKLOG (standing authorization): out-of-scope findings become backlog: issues (search first; full label set at filing; existing labels only). Report the numbers.

Teardown is the DISPATCHER's, not yours — do not remove the worktree.

Report: verdict, findings (functional + mandate), what you fixed, PR URL, and the re-run evidence (self-test counts, corpus identity numbers per mode).
```

## 15. Mutation hand-off note (a note only — no stage-2/3 duty)

For a future dedicated mutation-testing chunk (never stage 2/3;
operator ruling 2026-12-16): the natural targets are
`Q1_SUBSCALE_MIN_SCALE` (constant and `<` comparison — a `<=` mutant
skips scale-1.0 goldens and the boundary anti-pin plus the corpus's
scale-1.0 identity kill it), the in-scope counter (`_q1_line_in_scope`'s
three comparisons — weakening one desyncs the note's count from the
gates; the honest-note pin's `n=1` and the corpus's n-sum=39 census
kill it), and the `analyze_golden` append (dropping it silences the
note — the honest-note pin kills it directly). Scoped spelling per
docs/testing_strategy.org §13 (#1739): pair
`--file scripts/layout_review.py` with an unanchored
`--re 'subscale|SUBSCALE|in_scope'`, via `scripts/mutants-gate.sh`.

## 16. Needs a ruling

- **R1 — Adopt direction (a), the scale-aware Q1 posture, as this
  chunk's scope.** Options: (a) below manifest scale 1.0, Q1 records an
  honest per-golden skip note instead of judging (RECOMMENDED — the
  issue's own recommendation; measured in §1.3/§1.4: it removes the
  only false fix-now class and 6 wrong-but-passing blend measurements
  at the cost of 30 clean measurements whose token-pair truth is
  enforced at the token level and witnessed at scale 1.0 for 16 of 19
  goldens); (b) a sub-scale token oracle — judge sub-scale lines
  against declared token pairs (out of reach for this chunk: needs the
  ink→element→declared-token mapping machinery that does not exist; 12
  of 19 sub-scale goldens DO carry sidecars — a measured correction to
  the issue's premise — but settings-0.5-1000, the golden in question,
  is among the 7 without); (c) a minimum-ink-saturation gate on the
  sampled ink (rejected on the measurement: a real sub-floor pair and a
  partial blend of a compliant pair are ratio-indistinguishable, so the
  gate either needs the token set — collapsing into (b) — or guesses a
  threshold the 80%-blend lines sail through while still reporting
  rasterization; it also adds a second calibration-sensitive constant
  to the `_eval_q1_line` body #2209 is guarding right now). Note this
  supersedes ONE recorded verdict: #2265's plan D9 ("the one added Q1
  row is honest and stays") is contradicted by #2285's evidence and is
  replaced by this chunk's removal + skip note (D6; commented on
  #2265).
- **R2 — The boundary is the manifest scale (< 1.0), not a physical
  line-height raise.** Options: (a) manifest scale < 1.0 skips the
  golden's Q1 judgment; the height/width/ncomp gates stay unchanged for
  scale ≥ 1.0 (RECOMMENDED — it enforces exactly the sampler's
  calibrated domain, its own comment's wording; automatic for any
  future sub-1.0 scale cell); (b) raise `Q1_MIN_LINE_HEIGHT_PX` past 8
  (rejected: the Switch line sits exactly ON today's boundary, so any
  raster change re-rolls which blend line slips through — luck, not
  law; and the wrong-but-passing 5.94:1 80%-blend measurements keep
  flowing); (c) both (a) and (b) (rejected: (b) adds nothing once (a)
  holds and moves a calibrated constant without a calibration need).
  Neither R1 nor R2 reverses an operator ruling or changes a tool
  policy: CI keeps running the analyzer's existing `--self-test` step
  (c6d0155ba/#2176) and no workflow byte moves; the supersedence of
  #2265's D9 is evidence-driven and commented on that issue for the
  operator to see.

**User visibility (the plain sentence):** nothing in this chunk is
visible to a user of the app — it edits an advisory offline analysis
script; the only observable difference is in the analyzer's own
findings output (no Q1 judgment below manifest scale 1.0, replaced by
19 honest per-golden skip notes), with no golden, sidecar, product, or
CI-policy byte moving.

## Completion bookkeeping

- At merge, the dispatcher closes #2288 (`Closes #2288` in the PR
  body — the only close-keyword line) and repoints the branch-copy
  references at main.
- Comments filed at planning (2026-12-23): on #2288 (the plan path —
  "branch copy; the dispatcher repoints it at main after the merge" —
  plus the two-sentence verdict and the sequencing); on #2265 (the D6
  reconciliation: D9's row is this chunk's removal, with the #2285
  evidence); on #1894 (Q1 now explicitly declines sub-scale judgment;
  the per-golden skip notes are the audit's machine-readable pointer).
- New backlog issue filed at planning: the kiosk-coverage observation
  (P8 — kiosk-board / kiosk-today / today-habits-kiosk captured only at
  scale 0.5; after this chunk no golden witnesses their text token
  pairs at the sampler's calibrated scale) — number reported in the
  stage-1 report and on #2288.
- Stays open, untouched: #2265 (estimator; D9 superseded on the one
  point), #2209's issue and #2281 (sibling chunks, landing before this
  one), #1894 (legibility audit), the #2285 report's branch (its PR
  #2289 lands independently).
