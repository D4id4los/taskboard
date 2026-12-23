# [Plan] layout_review.py T1 em estimator — topology-aware ink-span divisors — chunk #2265 (issue #2265)

- **Date**: 2026-12-23
- **Kind**: chunk plan — three-stage agent execution (planning →
  implementation → review) for the single chunk of the `#2265` follow-up:
  a topology-aware em estimator in the layout analyzer's T1 detector (with
  the Q1 role-class split sharing it). No code in this commit.
- **Origin**: issue #2265 (with its comments, including the stage-3
  re-count comment of 2026-12-22T23:10:39Z); the #1912 evidence report §7
  family-A attribution (`.artifacts/reports/2026-12-22-layout-review-modal-mask-report.md`,
  branch copy on the #2268 branch); sibling boundaries #2209 (swatch-ink
  sampler guard, planned), #2208 (habit-history Q1 row), #2281 (T1
  chip-as-line rows); docs/ux_planning.org §1 (no-surface-delta
  exemption); the calibrated-constants law (`scripts/layout_review.py`
  header, D7).
- **Status**: READY — gated on **PR #2268 merging first** (the corpus
  baseline this chunk re-baselines against includes the panel-pass
  family-A rows, which exist only post-#2268; measured below: the 41-row
  family on the #2268 tree vs 37 on today's `origin/main`). PR #2268 was
  open with all required checks green as of 2026-12-23 (per #2209's plan
  P10). Order-independent relative to #2209/#2208/#2281 (disjoint hunks;
  §11). Stage 2 begins only after that merge, per the sequencing gate in
  its prompt.

## 1. Verdict (measured)

The issue's core claim reproduces on today's `origin/main` (`e7c9c9f4b`,
this lane's base): the corpus oracle (`python3 -B scripts/layout_review.py
crates/taskboard-ui-slint/tests/goldens --geometry`, 117 goldens) reports
3153 findings with **T1: 564**, among which **37 rows carry the identical
"text line height 17 px → em ≈ 24.3 logical px; nearest ladder rung 20 px"
metric** across 19 distinct goldens, all grade fix-later — the
off-rung FP class the issue describes. The token table
(`python3 scripts/mockup-tokens.py --html`) records
`body-size: calc(14px * var(--base-scale))`, and
`crates/taskboard-ui-slint/ui/theme.slint:233` defines
`Typography.body = 14px`; the flagged text is NOT off-rung.

**Two planner-measured corrections to the issue's framing**, both
material to the design:

1. **The dominant member of the class is 20 px title text, not 14 px
   body.** The family rows at e.g. (179,23) 314x17 on the task-view
   goldens are lines of the elided toolbar title
   "a very long ascii task title that overflows the card column width"
   (`Toolbar::title-text`, `crates/taskboard-ui-slint/ui/compositions/toolbar.slint:90`,
   `role: Typography.title` = **20 px**, `theme.slint:231`) — pixel crop
   verified ("…i task title that overflows the card c…", bold). These
   lines have **NO descender topology**: their member bottoms cluster in a
   1-px band ({38: 9, 39: 18} for the probe line — subpixel baseline
   rounding), and their 17-px boxes are **ascender-only ink** spanning
   ascender-top to baseline. 17/20 = 0.85 em. The issue's stage-3
   re-count comment ("all confirmed on-rung 14 px Typography.body ink")
   is right about the *finding being an FP* and about the 4 family-A rows
   (those ARE 14 px body: the capture-overlay placeholder is
   sidecar-anchored at `capture-overlay-1.0-1000.geometry.toml:378-383`,
   rect (244,398,132,17), `TextField::placeholder-text` =
   `Typography.body`, `text-field.slint:206-213`) — but the 37-row base
   family on main is title ink, and the *estimator defect is one*:
   `EM_FRACTION = 0.70` (`scripts/layout_review.py:139`) assumes
   cap-height-only ink for every line.
2. **The fix cannot be one new divisor.** Planner prototypes (§5, all
   measured end-to-end on scratch copies under /var/tmp, never in the
   tree): a descender-drop-only predicate fixes 3/37 and adds 34 rows
   (v1); an ascender-excess predicate with a single bare 1.21 divisor
   fixes 36/37 but floods +574 rows (v2) because 9-11 px badge/menu lines
   also carry ascender excess and deflate off-ladder. The measured design
   that separates everything (v8, §3-§4): classify each line's ink
   topology — descender-drop vs ascender-excess vs cap-band — and divide
   by the matching recorded constant, with the AA smear subtracted in the
   descender branch only.

Planner-measured corpus delta of the reference implementation (v8 patch,
scratch copy, `--geometry`):

- **Today's main (`e7c9c9f4b`)**: 3153 → 3103 findings. Removed: 51 T1
  rows — 35 of the 37-row family plus 16 habit-edit/-readonly
  checkbox+label rows (32-px boxes reading em ≈ 45.7, also fix-later
  noise). Added: 1 Q1 row (honest re-classification, §7). Remaining
  family: the 2 `board-drag-indicator` single-component dot rows
  (ncomp = 1 — no member topology to read; #2281's family, §11).
- **The #2268 tree (`75b43f405`, post-panel-pass)**: 3188 → 3134
  findings. Removed: 56 T1 rows — **37 of the 41-row family** (the
  capture-overlay placeholder rows (244,398,132,17) DO resolve —
  verified) plus the same 16 habit-edit rows plus 3 review-walk rows.
  Added: 2 — the same honest Q1 row plus one newly-honest T1 row
  (settings-account-cascade-overlay (573,533) 145x11, 13 components,
  em ≈ 9.0; the old estimator silently read it rung 14). Remaining
  family: 4 rows — the 2 board-drag dot rows + 2 `search-palette`
  24x17 rows (§7 residue list).
- The `habit-history-1.0-1000` Q1 row (881,200) 37x37 fix-now — #2209's
  anti-pin row — survives **byte-identical** on both trees (2.2:1 fails
  both the Body and the Large floor; its role-class text does not move).
  The three labels-form swatch Q1 rows are equally untouched by this
  chunk (they are #2209's removals; verified present in both the before
  and after sets on the patched #2268 tree).
- Self-test on the patched scratch copies: all existing pins pass
  (96 on main, 99 on the #2268 tree — the panel pass's own pins), exit 0.

## 2. Premises (measured, with citations)

All line citations marked "`75b43f405`" refer to the head of PR #2268 —
the tree stage 2 starts from. All others refer to today's `origin/main`
(`e7c9c9f4b`).

- P1 — Corpus oracle (binding spelling, AGENT-RULES.md): `python3 -B
  scripts/layout_review.py crates/taskboard-ui-slint/tests/goldens
  --geometry`. Advisory-first: exit 0 regardless of findings; only
  `--self-test` gates (ci.yml check-job step, commit `c6d0155ba`,
  #2176).
- P2 — Baseline corpus on the #2268 tree (`75b43f405`, --geometry,
  planner-measured for this plan): 117 goldens, 3188 findings — A1 1207,
  A2 708, **T1 596**, M1 17, C1 22, **Q1 4**, I1 59, G1 24, G2 549,
  G3 2; self-test 99 pins, exit 0. Identical to #2209's plan P3 (same
  commit).
- P3 — Baseline corpus on today's main (`e7c9c9f4b`, --geometry):
  3153 findings, T1 564, Q1 1 (`habit-history-1.0-1000` (881,200) 37x37
  fix-now); self-test 96 pins, exit 0.
- P4 — The T1 estimator seam: `detect_t1`
  (`scripts/layout_review.py:1014` on main; `:1142` at `75b43f405`)
  groups components via `classify_glyphs` (`:942`/`:974`-ish) +
  `group_lines` (`:962`/`:1090`), then per line computes
  `em = height / EM_FRACTION / scale` (`:1036` on main; `:1170` loop,
  em line inside, at `75b43f405`). `EM_FRACTION = 0.70` with the
  "x-height-to-cap span ≈ 0.70 em" evidence comment (`:136-139` on
  main; `:139` at `75b43f405`).
- P5 — The Q1 seam shares the estimator: `_eval_q1_line`
  (`:1109` on main; `:1245` at `75b43f405`) recomputes
  `em = (y1 - y0 + 1) / EM_FRACTION / scale` (`:1145` on main; `:1281`
  at `75b43f405`) for the Body/Large role-class split at
  `LARGE_TEXT_EM_LOGICAL = 20.0` (`:186`-ish block). The same inflation
  mis-classifies asc/desc body text as Large (floor 3.0 instead of 4.5).
- P6 — Consumers of `group_lines`' output: `detect_t1` (5-tuple unpack),
  `_eval_q1_line` (`x0, y0, x1, y1, ncomp = line`, `:1119` on main;
  `:1255` at `75b43f405`), `detect_i1`'s line-claim loop
  (`for lx0, ly0, lx1, ly1, n in lines or []`, `:1225` on main; `:1346`-ish
  at `75b43f405`), and `detect_q1`/`analyze_golden` (`:1660-1663` on
  main; `:1776`+ at `75b43f405`) plus the self-test call sites
  (`:2144-2146`, `:2261-2262`, `:2291/:2301/:2307/:2313` group_lines
  pins — those assert `len(...)` and list equality, both shape-agnostic —
  and the lmodal Q1 fixture `:2459-2460` on main).
- P7 — The family line topology (probe: `track-entries-1.0-1000`
  (179,23) 314x17, 27 members): bottoms {38: 9, 39: 18} (1-px subpixel
  ramp, no descender), tops {23, 24, 25, 28} (ascender band + cap/x
  band), member heights [11, 12, 15, 16]. The 17-px box = ascender-top
  to baseline; the ink/em fraction 17/20 = 0.85 (20 px title,
  toolbar.slint:90).
- P8 — The family-A topology (the post-#2268 capture-overlay
  placeholder rows): 14 px body with ascenders AND descenders ("Capture
  a thought…" — 'p', 'g'), 17-px box, 17/14 = 1.214 em raw, i.e. span
  ≈ 1.0 em + the ~2 logical px AA smear. AA/em is size-dependent, which
  is why the descender branch subtracts it before dividing and the
  ascender branch keeps a bare fraction (calibrated at the family's
  20-px size; §3 D3).
- P9 — False-fire census (planner prototypes v1/v2/v6, measured): the
  corpus's non-text "lines" that topology predicates must not classify —
  2-component icon/pixel pairs (today-2.0 (851,173) 18x18, heights
  [5,18]; icon-probe-3.0-392 (159,375) 30x30, heights [14,30];
  notification-3.0-1000 (776,259) 28x28, heights [8,28] — a tall member
  IS the box, bottom tie 1-1), top-aligned chip rows (alarm-window
  (184,38) 22x10 heights [8,8,10] with uniform tops {38:3};
  review-ledger (13,553) 25x10 heights [7,7,7,10] uniform tops), and
  sliver+block mixes (icon-probe (15,421) 30x32, 7 members, modal-bottom
  tie 3-3). Separators measured: baseline-cluster majority (family lines
  0.67-1.0; false fires 0.43-0.5) and ascender excess (family 5 px;
  chip rows 0).
- P10 — The 2-px-drop residue (v5 → v7): `habit-history-1.0-1000`
  (104,514) 43x11 (drop exactly 2, em 9.1) and `task-view-light-1.0-1000`
  (353,418) 24x11 (drop 2) — killed by raising `DESCENDER_MIN_DROP_LOGICAL`
  to 2.5 (both fall to the cap-band divisor: em ≈ 15.7, rung 14, on-rung,
  silent — same place the old estimator had them, off-rung finding gone
  in v7? NO: measured v7 — these two rows were already absent from the
  added set at threshold 2.5; their old findings had been removed by v5's
  descender branch, and at 2.5 they revert to on-rung cap-band: no
  finding either way).
- P11 — PR #2268 state as of planning: OPEN, all required checks green
  (#2209's plan P10, 2026-12-23 04:00 CET); the panel pass is exactly
  the +4 family-A rows' producer (37 → 41 rows, issue comment
  2026-12-22T23:10:39Z; planner-measured 41 on `75b43f405`).
- P12 — Sibling boundaries: #2209 owns the labels-form swatch Q1 rows
  (sampler guard inside `_eval_q1_line`, between the extreme-tail
  computation and the ink sampling — a different hunk than this chunk's
  em line); #2208 owns chip-scale solids inside modals (its
  habit-history Q1 row is byte-identical through this chunk); #2281 owns
  chip-as-line rows (its structural exemption covers this chunk's 4
  residue rows — 2 single-component dots + 2 search-palette short
  placeholders; commented there from this pass).

## 3. Decisions (each with its reason)

- D1 — **The estimator becomes per-line topology-aware behind one
  helper, `line_em(height, members, scale)`; both T1 and Q1 consume it.**
  Reason: the defect is one shared assumption (§1 correction 2); fixing
  only `detect_t1` leaves Q1's role-class split inflating asc/desc body
  text into the Large floor — the measured settings-0.5 masking is
  exactly that bug (§7). One helper = one computation site; the tuple
  flowing to Q1 grows the members list so no topology is recomputed.
- D2 — **The branch predicates (all thresholds logical px × scale,
  corpus-calibrated, evidence-commented — the calibrated-constants
  law)**, measured in P7-P9:
  1. Cluster member bottoms within 1 px (a subpixel baseline ramp
     quantises one baseline to 2-3 adjacent rows on long lines — P7's
     {38:9, 39:18}).
  2. The modal bottom cluster (the baseline) must hold ≥
     `BASELINE_RATIO = 0.6` of the members, else the line is not
     baseline-aligned text: cap-band divisor (kills the icon/pixel pairs
     and sliver mixes — P9's 0.43-0.5 vs the family's 0.67-1.0).
  3. Descender branch: baseline-cluster majority AND max member bottom
     hangs ≥ `DESCENDER_MIN_DROP_LOGICAL = 2.5` below the baseline AND
     the modal member top sits ≥ `ASCENDER_EXCESS_LOGICAL = 2.0` above
     the lowest top (ascender variation — kills the top-aligned chip
     rows, P9) → em = (height − `AA_INK_LOGICAL = 2.0` × scale) /
     `EM_FRACTION_ASC_DESC = 1.0` / scale.
  4. Ascender branch: baseline-cluster majority AND excess ≥ 2.0 → em =
     height / `EM_FRACTION_ASC = 0.85` / scale (bare fraction: it absorbs
     the AA smear at the family's calibration size; the size-linear
     variant was measured to flood — §1 correction 2, v6: +251).
  5. Else: cap-band, `EM_FRACTION = 0.70` — byte-for-byte today's path
     for every cap-only line and every fixture (all 96/99 existing pins
     pass unchanged on the patched copies).
- D3 — **The AA subtraction lives only in the descender branch.**
  Reason: measured anchors — asc+desc ink of the 14 px placeholder class
  is span 1.0 em + ~2 px AA (17 = 1.0×14 + 3, inside the ±15% ladder
  tolerance; the AA-subtracted form reads 15 → rung 14 ✓ and keeps
  20-px-class lines Large, killing the settings-0.5 knife-edge the bare
  1.21 divisor produced at v7); ascender-only ink varies 0.82-0.93 em
  across the ladder (badge 11 px → display 30 px) and the bare 0.85
  stays within 4-5% of truth at every rung while (h−2)/0.75 floods
  off-ladder at the small end (v6 measured: 9-px menu lines → em 9.3,
  0.05 under the rung-11 band edge).
- D4 — **`group_lines` returns 6-tuples (box + members); the three
  consumer unpack sites update mechanically.** Reason: the topology needs
  members; `group_lines` is where they are still held. The #1913 pins
  (`len(group_lines(...)) == 1`, list-equality order pin) are
  shape-agnostic and pass unchanged (measured). `detect_i1`'s claim loop
  unpacks the sixth field and ignores it — its `n > 1` claim semantics
  are untouched (measured: I1 59 before, 59 after, both trees).
- D5 — **The finding's metric/threshold text reports the applied
  branch** (cap / ascender / asc+desc), because the threshold string
  currently hardcodes `EM_FRACTION` and would lie after the change. No
  test asserts that text (no-text-assertions law); the corpus diff
  accounts the string change on the removed rows (they vanish) and on
  any surviving T1 row whose branch changed — measured: none survive
  with a changed branch except the 4 residue rows, which keep the old
  text byte-identical (they stay cap-band).
  **Stage-3 correction (measured on the landed tree at `2155e51ef`,
  base `c58f7022d`):** the planner's scratch measurement under-counted
  this population. Three NON-residue T1 rows survive with changed
  branch text — `icon-probe-3.0-392` (13,340) 34x19 (em 9.0 → 7.5,
  ascender), `icon-probe-3.0-392` (161,231) 25x17 (em 8.1 → 6.7,
  ascender), `settings-account-cascade-overlay-1.0-1000` (397,855)
  125x6 (em 8.6 → 7.1, ascender) — still findings, same region and
  grade; the identity protocol holds (the full-list diff accounts every
  one of them), only the predicted population was empty when written.
  The 4 residue rows keep the old text byte-identical as stated.
- D6 — **RED-first pins, four of them** (exact text in §5): the
  ascender-only title shape (17-px box, x-band majority + 2 ascender
  members, on-rung 20 → NO finding; RED under the old estimator: em
  24.3), the asc+desc placeholder shape (17-px box, 2 descender members
  hanging 3 px below a 5-vote baseline cluster, on-rung 14 → NO
  finding; RED: em 24.3), the Q1 role-class flip (an asc+desc body line
  at 3.9:1 → exactly one fix-now Body finding; RED under the old
  estimator: em 24.3 → Large → 3.9 ≥ 3.0 → no finding), and the
  anti-pin: a solid cap-band 17-px line (no descender, no excess) still
  reports off-rung — the bite boundary that keeps the guards from
  swallowing the estimator's real job. Reason: AGENTS §5 TDD; each pin
  mirrors a measured corpus class (P7, P8, §7's settings row) at the
  lowest layer (the helper + the sampler), constructed fixtures only,
  structural assertions only.
- D7 — **Sequencing: strictly after PR #2268 merges; order-independent
  relative to #2209.** Reason: the 41-row baseline (P11) and the shifted
  line numbers exist only post-merge; relative to #2209 the hunks are
  disjoint (theirs: the sampler guard between the extreme-tail and ink
  lines inside `_eval_q1_line`; ours: the `em =` line + the unpack line
  + `detect_t1`/`group_lines`/`detect_i1`) and the effects are disjoint
  (their proof pins T1 byte-identical through their guard — verified
  true of this patch; our proof pins their three labels-form Q1 rows
  byte-identical through ours — verified on the patched #2268 tree, §1).
  Whoever lands second rebases and re-runs the §7 battery on the newer
  tree. The dispatcher's recorded #2209 sequencing comment already puts
  #2209 directly after #2268; this chunk queues behind both in the
  default order and may slot between them without re-planning.
- D8 — **The 4 residue rows stay, enumerated and handed off.** The 2
  board-drag-indicator rows are single-component dot "lines" (ncomp = 1:
  no member topology exists — the estimator cannot classify what is not
  a line) and the 2 search-palette 24x17 rows are short placeholder
  fragments failing the baseline-cluster guard (ncomp small). All four
  are chip-as-line artifacts — #2281's structural exemption family;
  commented there from this pass with the measured regions. NOT tuned
  away here (no per-finding constants).
- D9 — **The one added Q1 row is honest and stays.**
  `settings-0.5-1000` (867,316) 79x12 padded ("Switch to Sync via this
  Connection", `presentation.rs:7068`): a real text line whose old em
  (22.9 → Large, floor 3.0) masked 3.9:1 contrast; the corrected
  estimator reads ≈ 18.8 (ascender branch; true role size ≈ 16 px class)
  → Body, floor 4.5 → one fix-now finding. This is the analyzer
  un-masking real a11y debt, not an FP; filed as a backlog issue from
  this pass (§ Completion bookkeeping), graded fix-now by `grade_for` as
  designed. Stage 2 re-verifies the element's identity (crop + source)
  and re-derives nothing.

## 4. Allowed diff (the exact file set — nothing else)

One file, one behaviour:

```
scripts/layout_review.py
```

Hunks (line numbers at `75b43f405`; main's are ~130 lower — stage 2
works post-#2268):

1. Constants: after `EM_FRACTION = 0.70` (`:139`), insert
   `EM_FRACTION_ASC = 0.85`, `EM_FRACTION_ASC_DESC = 1.0`,
   `AA_INK_LOGICAL = 2.0`, `DESCENDER_MIN_DROP_LOGICAL = 2.5`,
   `ASCENDER_EXCESS_LOGICAL = 2.0`, `BASELINE_RATIO = 0.6`, each with
   its measured-evidence comment (P7-P9 anchors: the 20-px title family
   17/20 = 0.85; the placeholder 17 = 1.0×14 + 3; the false-fire census
   margins).
2. New helper `line_em` immediately before `group_lines` (`:1090`).
3. `group_lines`' returned boxes gain a 6th field, `members` (the
   comprehension at `:1129-1141`).
4. `detect_t1`: unpack 6 (`:1170`), `em = line_em(height, members,
   scale)`, and the metric/threshold strings name the applied branch.
5. `_eval_q1_line`: unpack 6 (`:1255`), replace the bare em recompute
   (`:1281`) with `em = line_em(y1 - y0 + 1, members, scale)`.
6. `detect_i1`: the claim loop unpacks the 6-tuple, ignoring members.
7. `self_test`: the four pins + their two fixture builders at the end
   of the T1 pin block / the Q1 pin block, in the house constructed-case
   style (`findings_of`, structural assertions only), before the summary
   print.

Reference implementation (the exact planner-measured patch, applied and
verified on both scratch trees):

```python
# constants (after EM_FRACTION):
# T1 (#2265): bare fraction for lines rising above the cap/x band without
# a descender drop (ascender-only ink). Measured on the 37-row family:
# 20-px Typography.title lines (toolbar.slint:90) render 17-px ink boxes
# (17/20 = 0.85; the bare fraction absorbs the ~2 logical px AA smear at
# the calibration size).
EM_FRACTION_ASC = 0.85

# T1 (#2265): bare fraction for baseline-clustered lines whose members
# hang below the modal baseline (descender ink); the AA smear is
# subtracted before division. Anchor: the capture-overlay placeholder
# (Typography.body 14 px) renders a 17-px asc+desc box (17 = 1.0*14 + 3).
EM_FRACTION_ASC_DESC = 1.0

# T1 (#2265): the ~2 logical px of antialiasing smear padding the ink box
# (1 px per edge + baseline rounding), subtracted before the asc+desc
# division (a bare fraction absorbs it only at its calibration size).
AA_INK_LOGICAL = 2.0

# T1 (#2265): a member hangs below the modal baseline (descender) when
# its bottom is at least this many logical px lower.
DESCENDER_MIN_DROP_LOGICAL = 2.5

# T1 (#2265): a member rises above the modal cap/x band (ascender ink)
# when its top is at least this many logical px higher.
ASCENDER_EXCESS_LOGICAL = 2.0

# T1 (#2265): a line is baseline-aligned text only when its modal bottom
# cluster (bottoms within 1 px) holds at least this fraction of members.
# Corpus: title-line families cluster 0.67-1.0; false-fire icon/chip
# pairs measure 1/2 and tie 3/7.
BASELINE_RATIO = 0.6
```

```python
def line_em(height: int, members: list, scale: float) -> float:
    """(#2265) em estimate for one grouped line, per its ink topology.
    Guards first: a line whose member bottoms do not cluster on a
    baseline (modal-bottom cluster < BASELINE_RATIO of members) is not
    baseline-aligned text — cap-band divisor. The descender branch
    additionally requires ascender variation; a top-aligned set with one
    hanging member is a chip row, not text."""
    bottoms: dict[int, int] = {}
    tops: dict[int, int] = {}
    for c in members:
        bottoms[c[3]] = bottoms.get(c[3], 0) + 1
        tops[c[1]] = tops.get(c[1], 0) + 1
    # Cluster bottoms within 1 px (subpixel baseline ramp) before the
    # modal vote: one baseline quantises to 2-3 adjacent rows across a
    # long line.
    clustered: dict[int, int] = {}
    for b, cnt in bottoms.items():
        placed = False
        for cb in list(clustered):
            if abs(b - cb) <= 1:
                clustered[cb] += cnt
                placed = True
                break
        if not placed:
            clustered[b] = cnt
    cbest = max(clustered, key=lambda c: (clustered[c], -c))
    cmin, cmax = cbest - 1, cbest + 1
    baseline_votes = sum(cnt for b, cnt in bottoms.items() if cmin <= b <= cmax)
    baseline = max(b for b in bottoms if cmin <= b <= cmax)
    baseline_ratio = baseline_votes / len(members)
    drop = max(bottoms) - baseline
    modal_top = max(tops, key=lambda t: (tops[t], t))
    excess = modal_top - min(tops)
    if (
        baseline_ratio >= BASELINE_RATIO
        and drop >= DESCENDER_MIN_DROP_LOGICAL * scale
        and excess >= ASCENDER_EXCESS_LOGICAL * scale
    ):
        # asc+desc ink: subtract the ~2 logical px AA smear (size-linear)
        return (height - AA_INK_LOGICAL * scale) / EM_FRACTION_ASC_DESC / scale
    if baseline_ratio >= BASELINE_RATIO and excess >= ASCENDER_EXCESS_LOGICAL * scale:
        return height / EM_FRACTION_ASC / scale
    return height / EM_FRACTION / scale
```

Call-site edits are the mechanical ones listed above (unpack 6 / call
the helper / branch-named threshold text). Naming and comment wording
may be adjusted by stage 2; the predicate semantics and constant values
may not, without re-running the §5 calibration step and recording the
new evidence.

## 5. Proof protocol (TDD: RED first, GREEN after, bite-proofs)

Stage 2 works TDD: the four pins land in `self_test` FIRST (working-tree
state before the estimator change), the RED run is quoted, then the
estimator lands and the GREEN run is quoted. Both quotes go into the
commit body.

The pins (fixtures in the house constructed-case style, structural
assertions only; member distributions mirror the measured corpus classes
— x-band majority, 1-px baseline ramps):

```python
    # --- T1 topology-aware em estimator (#2265) -----------------------------
    # The corpus's two mis-measured ink classes, as constructed fixtures.
    # Ascender-only title class (toolbar title shape): x-band majority,
    # two ascender-topped members, 17-px box — on-rung 20, no finding.
    # (Old estimator: 17/0.70 = 24.3 → off-rung finding = the RED trap.)
    def t1_asc_line_fixture() -> Image.Image:
        im = _canvas(300, 220)
        for base_y in (20, 46, 72, 98):  # four cap-band on-rung filler lines
            for k in range(3):
                x0 = 20 + k * 44
                _rect(im, x0, base_y, x0 + 39, base_y + 9)  # 10-px cap band (14 em)
        y = 130
        for k in range(3):  # three x-band members (top y+5, bottom y+16)
            x0 = 20 + k * 44
            _rect(im, x0, y + 5, x0 + 39, y + 16)
        for k in range(2):  # two ascender members (top y, bottom y+16)
            x0 = 152 + k * 44
            _rect(im, x0, y, x0 + 39, y + 16)
        return im

    fs = [f for f in findings_of(t1_asc_line_fixture()) if f["invariant"] == "T1"]
    check(
        "T1 ascender-only ink class (title shape, 17-px box) → on-rung, no finding",
        not fs,
    )

    # Asc+desc placeholder class: a 5-vote baseline cluster, two descender
    # members hanging 3 px below, 17-px box — on-rung 14, no finding.
    def t1_asc_desc_line_fixture() -> Image.Image:
        im = _canvas(300, 220)
        for base_y in (20, 46, 72, 98):
            for k in range(3):
                x0 = 20 + k * 44
                _rect(im, x0, base_y, x0 + 39, base_y + 9)
        y = 130
        for k in range(2):  # tall members: top y, bottom y+13 (baseline)
            x0 = 20 + k * 44
            _rect(im, x0, y, x0 + 39, y + 13)
        for k in range(3):  # x-band members: top y+5, bottom baseline
            x0 = 108 + k * 44
            _rect(im, x0, y + 5, x0 + 39, y + 13)
        for k in range(2):  # descender members: hang to y+16
            x0 = 240 + k * 24
            _rect(im, x0, y + 5, x0 + 19, y + 16)
        return im

    fs = [f for f in findings_of(t1_asc_desc_line_fixture()) if f["invariant"] == "T1"]
    check(
        "T1 asc+desc ink class (placeholder shape, 17-px box) → on-rung, no finding",
        not fs,
    )

    # Bite boundary (anti-pin): a SOLID cap-band 17-px block has no
    # topology — it must still read off-rung (the estimator's real job).
    def t1_solid_block_fixture() -> Image.Image:
        im = _canvas(300, 220)
        for base_y in (20, 46, 72, 98):
            for k in range(3):
                x0 = 20 + k * 44
                _rect(im, x0, base_y, x0 + 39, base_y + 9)
        _rect(im, 20, 130, 219, 146)  # one 200x17 solid cap-band block
        return im

    fs = [f for f in findings_of(t1_solid_block_fixture()) if f["invariant"] == "T1"]
    check(
        "T1 solid cap-band 17-px block (no topology) → still one off-rung finding",
        len(fs) == 1 and fs[0]["region"][3] == 17,
    )

    # Q1 role-class flip: an asc+desc body line at 3.9:1 — Body floor
    # 4.5 fires; the old estimator's inflated em classed it Large
    # (floor 3.0) and stayed silent. (Ink 118-ish grey on canvas bg ≈ 3.9:1;
    # the exact pair follows q1_fixture's known-answer discipline.)
    fs = [f for f in findings_of(q1_asc_desc_body_fixture()) if f["invariant"] == "Q1"]
    check(
        "Q1 asc+desc body line at 3.9:1 → one fix-now Body finding (not masked as Large)",
        len(fs) == 1 and fs[0]["grade"] == "fix-now",
    )
```

(`q1_asc_desc_body_fixture` is the fourth fixture, built on
`q1_fixture`'s shape with the §4 member geometry and an ink pair at
3.9:1 — stage 2 picks the exact RGB pair via `contrast_ratio` so the
ratio is 3.9 ± 0.1, asserting structure only. The three T1 fixtures'
filler lines satisfy `T1_MIN_LINES`.)

**RED — planner-measured on this box** (the pins added to the
UNPATCHED `75b43f405` script copy; stage 2 must reproduce the same
shape of run — exactly the three trap pins fail, the anti-pin and all
existing pins pass, exit 1):

```
self-test FAIL: T1 ascender-only ink class (title shape, 17-px box) → on-rung, no finding
self-test FAIL: T1 asc+desc ink class (placeholder shape, 17-px box) → on-rung, no finding
self-test FAIL: Q1 asc+desc body line at 3.9:1 → one fix-now Body finding (not masked as Large)
self-test: 3 failure(s)
exit=1
```

**GREEN — expected after the §4 estimator lands** (stage 2 quotes the
actual run): exit 0, **103 passes** (99 existing + 4 new), zero
failures. (Stage-3 correction: the landed tree has **101 existing
pins**, not the 99 counted here — stages 2 and 3 both measure
**105 passes** = 101 existing + 4 new; the RED run correspondingly
shows 102 passes.)

**Bite-proofs** (which single revert re-reddens which pin):

- Reverting ONLY the `line_em` helper (leaving the 6-tuple plumbing) —
  equivalently, hard-capping the estimator back to `height /
  EM_FRACTION / scale` — re-reddens the two T1 class pins and the Q1
  flip pin (the RED run IS that revert).
- Removing ONLY the 1-px bottom clustering re-reddens the asc+desc pin
  (the baseline vote splits {n, n+1} rows and the ratio guard rejects
  the real-text shape) — measured motivation: 14 family rows returned
  in v4 exactly this way.
  (Stage-3 correction, measured: as literally worded this bite is NOT
  observable on the §5 sketch fixture — it has no 1-px ramp, and the
  ±1 vote window rescues any single-row histogram anyway. The true
  single revert is the **1-px baseline tolerance unit** (cluster merge
  AND exact vote window) against a fixture that carries the ramp; the
  landed asc+desc fixture gained the plan-stated 1-px subpixel baseline
  ramp at stage 3 (two x-band bottoms ride it), and that revert
  re-reddens exactly that pin — the 5-vote baseline splits {3,2} and
  the ratio guard rejects the shape. The clustering's corpus-level
  motivation stands (P7's {38: 9, 39: 18}; v4's 14 returned rows).)
- Widening the descender branch's excess requirement away (accepting
  uniform-top sets with one hanging member) re-reddens nothing in the
  self-test but re-adds the corpus false-fire families of §2 P9 — the
  §7 identity battery is the net for that class (the v1/v5 measured
  sets).
- The anti-pin re-reddens only if the guards are dropped entirely (a
  solid block classed asc/desc) — the trap for an over-broad branch.

**Calibration re-verification (stage 2, before finalising)**: re-run the
planner's census protocol on the landed tree — for every grouped line
record member-bottom/top histograms, branch taken, and old-vs-new em;
confirm the P7-P9 margins still hold (family lines baseline-clustered
≥ 0.67 with excess ≥ 5 px at scale 1.0; false-fire families below the
ratio guard). If the landed panel pass or #2209's guard moved any
margin (a false-fire family entering the kept set, or a family line
losing its branch), STOP and report instead of silently adjusting
constants.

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
- `python3 -m py_compile scripts/layout_review.py` — clean exit.
- `python3 -B scripts/layout_review.py --self-test` — exit 0, 103
  passes (§5).
- The corpus oracle + identity battery (§7), both modes, two runs
  `cmp`-identical.
- NOT this chunk's gates: the full workspace suite, the coverage trio
  (never locally — CI's Code Coverage job is the oracle), cargo clippy,
  cargo deny, nextest, cargo mutants (never in stage 2/3 — operator
  ruling 2026-12-16), the SonarCloud dupscan (`.rs`-only; no `.rs`
  bytes staged — replaced by py_compile + self-test + byte-identity).

## 7. Corpus proof (planner-measured on 75b43f405 and on e7c9c9f4b; stage 2 re-proves on the landed main)

Command shape (both modes; `--out` under /var/tmp, never in the tree):

```sh
python3 -B scripts/layout_review.py crates/taskboard-ui-slint/tests/goldens --geometry --out /var/tmp/findings-after.toml
python3 -B scripts/layout_review.py crates/taskboard-ui-slint/tests/goldens --out /var/tmp/findings-after-nogeo.toml
```

**Planner-measured delta (the §4 reference implementation, on the
`75b43f405` tree, --geometry):** 3188 → 3134 findings; T1 596 → 540;
Q1 4 → 5. (Stage-3 correction: "540" is an internal slip — this
section's own sets imply **541** = 596 − 56 + 1, and the landed tree
measures T1 596 → 541 at `2155e51ef`.) Removed: exactly 56 T1 rows —

- 37 of the 41 "line height 17 px → em ≈ 24.3" family rows (all 37
  non-residue rows, including the 4 post-#2268 family-A rows:
  capture-overlay-1.0-{1000,1500} (244,398,132,17)/(758,240,132,17)-class
  and search-palette's 132-px placeholder rows);
- 16 habit-edit-1.0-1000 / habit-edit-readonly-1.0-1000 checkbox+label
  rows (32-px boxes, em ≈ 45.7 → on-rung under the descender branch);
- 3 review-walk-{600,1000,1500} rows (same mechanism).

Added: exactly 2 —

- `settings-account-cascade-overlay-1.0-1000` (573,533) 145x11, 13
  components, "em ≈ 9.0 logical px; nearest ladder rung 11 px", grade
  accept-as-legacy (newly-honest: the old estimator silently read it
  rung 14);
- `settings-0.5-1000` (867,316) 79x12 Q1 fix-now, "ink RGB (119,124,139)
  on background RGB (29,32,40) → contrast 3.9:1; role class Body"
  (D9's honest un-masking).

Surviving family (the enumerated residue, byte-identical text — they
stay cap-band): `board-drag-indicator-1.0-1000` (16,466) 17x17 and
(920,466) 16x17 (single-component dot "lines"), `search-palette-1.0-1000`
(244,368) 24x17 and `search-palette-1.0-1500` (494,368) 24x17 (short
placeholder fragments failing the baseline-cluster guard). The
`habit-history-1.0-1000` Q1 row survives byte-identical; the three
labels-form swatch Q1 rows are untouched (they are #2209's removals —
order-independence verified).

**On today's main (`e7c9c9f4b`) the same patch measured**: 3153 → 3103;
removed 51 T1 (35/37 family + the same 16 habit-edit rows), added the
same 1 Q1 row; residue 2 (the board-drag dots — the search-palette and
review-walk rows do not exist pre-#2268).

Flag-less mode (`--geometry` omitted): T1/Q1 fire identically in both
modes (the G invariants are the only geometry-gated ones) — stage 2
verifies the same removed/added sets in flag-less output and quotes
both.

Stage 2's proof is the same battery on the post-merge main (rebased onto
whatever #2209 landed, if anything): the class-by-class accounting above
is the expected shape; **any delta beyond the enumerated sets is a
STOP-and-report condition** (a moved margin per §5's calibration
re-verification, or a landed neighbour change this plan has not seen).
Two consecutive runs byte-identical (`cmp`).

## 8. Golden ledger

**Expectation: no golden, sidecar, or manifest byte moves.** The
analyzer only READS the goldens; the allowed diff (§4) contains no
golden paths. Named proofs:

- `git status --short` after the corpus runs shows only
  `scripts/layout_review.py` modified (the `--out` files live under
  /var/tmp).
- `git diff origin/main...HEAD -- crates/taskboard-ui-slint/tests/`
  is empty at stage 3 review.
- The `.geometry.toml` sidecars are unaffected (no named-element
  change — the golden-ledger rule concerns UI-crate changes; this chunk
  touches none).
- CI's Code Coverage job is unaffected in expectation (no `.rs`
  lines); no coverage artefact is re-baselined. The self-test pins ride
  the existing `--self-test` CI step (#2176) — no workflow file edited.

## 9. UX journey

**None — nothing a user of the app sees.** `scripts/layout_review.py`
is an advisory, offline analysis tool over the committed golden corpus;
it never gates, ships in no binary, and exposes no verb, badge, view,
or setting a human can perceive or act on (docs/ux_planning.org §1:
"Pure engine/storage/sync internals with no surface delta are exempt" —
the same exemption the #1912/#2268/#2209 plans recorded for the same
file). The observable change is confined to the analyzer's findings
output: false fix-later noise rows disappear, two honestly-surfaced
rows appear, no product byte moves.

## 10. Merge class

**ON GREEN.** Same class as PR #2268/#2209 for the same reasons:
offline analyzer, no user-visible surface, no golden bytes, no CI
wiring change. Stage 3 ends at PR-open; the dispatcher owns the CI
watch, the `mergeStateStatus CLEAN` verification, teardown, and the
at-merge issue closures (`Closes #2265`; #2281/#2208 stay open —
commented, not closed; the new settings-contrast backlog issue stays
open, referenced not closed).

## 11. Boundaries — what this chunk is NOT (so nobody re-derives it)

- Not #2281 (T1 chip-as-line rows): the 8 labels-form swatch rows and
  this chunk's 4 residue rows (2 board-drag dots, 2 search-palette
  fragments) belong to its structural exemption at glyph-classification
  or line-admission stage; the dots are single-component and can never
  be fixed by an em-side change. Commented there from this pass.
- Not #2208 (chip-scale solids inside modals): the habit-history
  streak-cell Q1 row must keep firing; it does, byte-identical.
- Not #2209 (swatch-ink sampler guard): disjoint hunks, disjoint
  effects (§3 D7); its T1-byte-identical proof and this chunk's
  labels-form-Q1-byte-identical proof interlock.
- Not the token-level question of whether any shipped text colour
  token carries sub-floor contrast (the settings row's 3.9:1 is filed
  as its own backlog issue; token_tests territory decides it).
- Not a cap-band estimator rework: `EM_FRACTION = 0.70` and its
  fixture contract stay byte-for-byte (the cap branch's AA-absorbed
  constant is recorded debt, out of scope — no measured corpus class
  filed against it).

**Ordering**: this chunk lands AFTER PR #2268 (hard gate) and is
order-independent relative to #2209/#2208/#2281 (§3 D7); whoever lands
second re-runs the §7 battery on the newer tree.

## 12. Stage-2 prompt (paste-ready)

```text
You are the stage-2 IMPLEMENTATION agent for chunk #2265 ("layout_review.py T1 em estimator — topology-aware ink-span divisors", branch test/layout-review-em-estimator-2026-12-23) in the taskboard repo.

BINDING RULES (read first, in this order):
1. /var/tmp/tbdisp-verify/AGENT-RULES.md — the dispatcher's rules (law).
2. .artifacts/templates/stage-digests/implementer.md — your stage digest.
3. docs/agent_dispatch.org and AGENTS.md.
4. The stage-1 plan: .artifacts/plans/2026-12-23-layout-review-em-estimator-plan.md (committed on your branch) — its §3 decisions, §4 allowed diff + reference implementation, §5 proof protocol and §7 corpus proof are binding; deviations need a recorded reason.
5. Issue #2265 WITH its comments: gh api repos/D4id4los/taskboard/issues/2265 and .../issues/2265/comments.

SEQUENCING GATE (your first action, before any work): PR #2268 (the #1912 panel pass) must have landed on origin/main. Verify: git fetch origin --prune, then git grep "def panel_glyphs" origin/main -- scripts/layout_review.py (must match). If it has NOT landed: STOP and report — the 41-row corpus baseline this chunk re-baselines exists only post-merge.

THE CWD TRAP (binding): your shell resets its working directory on EVERY command — every command starts with: cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-layout-review-em-estimator-2026-12-23 &&  — never read or measure code in /home/viktoria/src/taskboard (a main checkout whose local main is stale, and a DIFFERENT clone from this lane's). Check git rev-parse --abbrev-ref HEAD and git status --short before you touch anything. Your worktree and branch already exist (the stage-1 docs commit is landed on the branch; the lane's git common dir is /home/viktoria/nextcloud/viktoria/programming/taskboard/.git). If the worktree is missing, recreate it anchored to THIS lane family's primary checkout: git -C /home/viktoria/nextcloud/viktoria/programming/taskboard worktree add /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-layout-review-em-estimator-2026-12-23 test/layout-review-em-estimator-2026-12-23 — never git worktree add <path> main. Then run scripts/worktree-doctor.sh from that same primary checkout first (nonzero exit = a resource floor is breached: STOP and report).

DISK AND BUILDS (binding): the box is at its limits — run NO cargo command except the two preflight ones named below; everything in this chunk is Python (the analyzer, its self-test, the corpus oracle). Scratch (--out files, census wrappers) lives under /var/tmp, never in the tree.

IMPLEMENTATION (TDD, exactly per the plan):
1. git rebase onto the fetched origin/main (the branch carries only the stage-1 docs commit; replay is clean). A rebase replay skips the pre-commit hook (docs/agent_dispatch.org §2 #1796): after the rebase re-run scripts/memory-gate.sh --preflight cargo fmt --all -- --check before working on.
2. RED: add the four pins + fixtures from plan §5 to self_test() (the three T1/Q1 traps + the solid-block anti-pin; q1_asc_desc_body_fixture picks its ink pair via contrast_ratio at 3.9 ± 0.1), run python3 -B scripts/layout_review.py --self-test, and quote the failing output (expected shape: exactly the 3 trap pins FAIL, the anti-pin and all 99 existing pins PASS, exit 1).
3. GREEN: apply the §4 reference implementation (constants + line_em + the three consumer call sites + the branch-named threshold strings). Run the self-test again: exit 0, 103 passes, zero failures. Quote both runs for the commit body.
4. Calibration re-verification (plan §5): re-run the census protocol (member-bottom/top histograms + branch + old-vs-new em per grouped line, scratch wrapper under /var/tmp) on the landed tree; confirm the P7-P9 margins. Any moved margin: STOP and report.
5. Corpus proof (plan §7): run the oracle in BOTH modes before (the pre-change tree: git stash the estimator hunks or use a scratch copy of the pre-change script under /var/tmp, never in the tree) and after; prove the class-by-class accounting: exactly the removed sets (37 family + 16 habit-edit + 3 review-walk T1 rows on the post-#2268 tree) and the added set (the settings-account-cascade-overlay T1 row + the settings-0.5 Q1 row), the 4 residue rows byte-identical, the habit-history Q1 row byte-identical, every other class byte-identical (a full-list identity diff), and two consecutive runs byte-identical (cmp). Record the totals with the commit they were measured at. Verify the settings-account-cascade-overlay and settings rows' element identity (crop the golden; attribute the role in the .slint source) and record the honest verdict for each in your report.
6. Golden ledger (plan §8): git status --short must show only scripts/layout_review.py; git diff origin/main...HEAD -- crates/taskboard-ui-slint/tests/ must be empty.

GATES (Python-only chunk — no cargo beyond the preflight fmt check and the hook):
- The pre-commit hook runs on your commit (a .py-only diff takes the docs-only clippy mode; this lane's target dir has never built so the clippy step skips per #2211). Never --no-verify. Before committing: grep MemAvailable /proc/meminfo must be >= 16000000 kB.
- scripts/memory-gate.sh --preflight cargo fmt --all -- --check (preflight mode; compiles nothing).
- python3 -m py_compile scripts/layout_review.py — clean.
- python3 -B scripts/layout_review.py --self-test — exit 0, 103 passes.
- The §7 corpus battery, both modes, two runs cmp-identical.
- NOT your gates: the coverage trio (never locally — CI's Code Coverage job is the oracle), cargo clippy, cargo deny, nextest, cargo mutants (never in stage 2/3 — operator ruling 2026-12-16), the SonarCloud dupscan (.rs-only; replaced by py_compile + the self-test + the byte-identity proof).

LONG-COMMAND DISCIPLINE (binding, verbatim): a subagent is killed after ~600s without observable activity — any command expected over ~5 minutes runs backgrounded with short interleaved polls and useful work between polls; commit all landed work BEFORE any wait. When the gate lock is contended and no other useful work remains, never block: commit all landed work, report "gate deferred: lock held by <holder>", and end the stage.

RULES THAT BIND THE CODE: no text assertions (the pins assert structure: no finding / exactly one finding / region height — never the metric strings); no per-finding tuning (the constants are corpus-calibrated, evidence-commented, logical px × scale); one behaviour, one test, lowest layer (the pins live in self_test; do not add golden-level duplicates); scratch never lands; background hygiene: stop only background commands YOU started, by the task id or PID your own tool call returned — never kill by a command pattern (the dispatcher's tbdisp-* landing chains run on this box).

COMMIT: exactly one commit, fix(layout-review): topology-aware em spans in the T1/Q1 estimator (#2265), body = the RED and GREEN self-test quotes, the corpus before/after totals per mode with the commit measured at, and the calibration census outcome. Amend later review fixes into it (no duplicate-subject fixups).

No push, no PR — shipping is stage 3's last task. Never push to or merge main.

BACKLOG (standing authorization): the moment you find out-of-scope work, search first (gh issue list --repo D4id4los/taskboard --search "<keywords>" --state all --limit 20) and comment on the existing issue or file a new backlog: issue with the FULL label set (queue backlog; category; priority; effort; scope — existing labels only). Report the numbers.

Report: per-gate results, the RED/GREEN quotes, the corpus identity proof per mode (removed/added/residue with the class accounting), the calibration census outcome, the two element-identity verdicts, any deviation from the plan and why.
```

## 13. Stage-3 prompt (paste-ready)

```text
You are the stage-3 REVIEW agent for chunk #2265 ("layout_review.py T1 em estimator — topology-aware ink-span divisors", branch test/layout-review-em-estimator-2026-12-23).

BINDING RULES (read first, in this order):
1. /var/tmp/tbdisp-verify/AGENT-RULES.md — the dispatcher's rules (law).
2. .artifacts/templates/stage-digests/reviewer.md — your stage digest.
3. docs/agent_dispatch.org and AGENTS.md.
4. The stage-1 plan: .artifacts/plans/2026-12-23-layout-review-em-estimator-plan.md — §5 proof protocol, §7 corpus proof, §8 golden ledger and §11 boundaries are your review checklist; the code-quality mandate below applies to you.
5. Issue #2265 WITH its comments.

THE CWD TRAP (binding): every command starts with: cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-layout-review-em-estimator-2026-12-23 &&  — never read or measure code in /home/viktoria/src/taskboard. Check git rev-parse --abbrev-ref HEAD and git status --short before you touch anything.

BEGIN BY REBASING ONTO MAIN: git fetch origin --prune; git rebase origin/main (drop already-merged duplicates if any — #2268 and possibly #2209's guard may have landed under you; resolve only real conflicts); push --force-with-lease if the rebase rewrote history. A rebase replay skips the pre-commit hook (docs/agent_dispatch.org §2 #1796): re-run scripts/memory-gate.sh --preflight cargo fmt --all -- --check and python3 -B scripts/layout_review.py --self-test at the rewritten tip before reviewing.

REVIEW the full branch diff versus the post-rebase base (git diff origin/main...HEAD) against the plan's acceptance criteria:
1. Diff shape: EXACTLY scripts/layout_review.py — six evidence-commented constants after EM_FRACTION, one line_em helper before group_lines, the 6-tuple in group_lines' boxes, three consumer call sites (detect_t1 unpack + helper call + branch-named strings; _eval_q1_line unpack + helper call replacing the bare em line; detect_i1's claim loop), four pins + fixtures at the end of self_test. Any other path is a finding. git diff origin/main...HEAD -- crates/taskboard-ui-slint/tests/ must be empty (golden ledger, plan §8).
2. The pins must not have been weakened: the two class pins assert NO T1 finding, the anti-pin asserts exactly one finding with region height 17, the Q1 pin asserts exactly one fix-now finding; labels and fixtures match plan §5 (modulo recorded, reasoned adjustments). If #2209's guard landed under the rebase, verify its three labels-form Q1 removals coexist with this chunk's accounting (re-run the battery and reconcile per §7).
3. The estimator constants carry their measured-evidence comments (the calibrated-constants law: no per-finding magic numbers, no "current behaviour" pins); the guards are exactly D2's three-part shape (baseline-cluster ratio, descender drop, ascender excess) with the AA subtraction only in the descender branch.
4. Re-run the §7 corpus battery yourself in BOTH modes, two runs cmp-identical: the class-by-class accounting must hold exactly (removed: 37 family + 16 habit-edit + 3 review-walk T1 rows; added: the settings-account-cascade-overlay T1 row + the settings-0.5 Q1 row; the 4 residue rows and the habit-history Q1 row byte-identical; every other class byte-identical). Quote totals with the commit measured at. A delta beyond that is a BLOCKER: diagnose, do not re-baseline expectations.
5. Single-revert bite-proofs hold per plan §5 (reverting line_em re-reddens the three trap pins; dropping the 1-px clustering re-reddens the asc+desc pin; the anti-pin re-reddens only under total guard removal).
6. The residue hand-off: confirm the 4 residue rows are enumerated in the plan and commented on #2281 (the stage-1 pass did; verify the comment exists), and that no per-finding special-case was added for them.

CODE-QUALITY MANDATE (stage 3, every chunk): beyond functional review, evaluate (a) code quality: naming, comment discipline (comments state constraints, not narration), no dead code or speculative generality, test quality per AGENTS §5; (b) the Single Responsibility Principle: line_em does one job (classify a line's ink topology, return the em) — discovery stays in group_lines, sampling stays in _eval_q1_line, grading in grade_for; (c) a single level of abstraction per function body: the clustering/branching reads as named operations over the member histograms, not a mixed-level blob. Findings are fixed on the branch like any other finding.

GATES (Python-only chunk): the pre-commit hook (automatic), scripts/memory-gate.sh --preflight cargo fmt --all -- --check, python3 -m py_compile scripts/layout_review.py, python3 -B scripts/layout_review.py --self-test (exit 0, 103 passes), the §7 corpus battery both modes. NOT yours: the coverage trio, cargo mutants (never — mutations only in dedicated mutation work, operator ruling 2026-12-16), nextest, the dupscan (.rs-only).

Fix every finding on the branch by amending the single fix(layout-review) commit (no duplicate-subject fixups; every commit lands on main verbatim and must stand alone).

SHIP (your scope ends at PR-open): push the branch (git push --force-with-lease origin test/layout-review-em-estimator-2026-12-23), open the PR to main with gh: title fix(layout-review): topology-aware em spans in the T1/Q1 estimator (#2265); body Closes #2265 (the ONLY close-keyword line) plus related-not-closed: #2281 (residue rows commented, untouched), #2208 (untouched, row byte-identical), #2209 (order-independent sibling), #2268 (the landed predecessor). Do NOT watch CI — the dispatcher owns gh pr checks --watch, the mergeStateStatus CLEAN verification, teardown, and at-merge closures. main is branch-protected; never merge.

LONG-COMMAND DISCIPLINE (binding, verbatim): a subagent is killed after ~600s without observable activity — any command expected over ~5 minutes runs backgrounded with short interleaved polls and useful work between polls; commit all landed work BEFORE any wait. Gate-lock contention: never block — commit, report "gate deferred: lock held by <holder>", end the stage.

BACKGROUND HYGIENE (binding): stop only background commands YOU started, by the task id or PID your own tool call returned; never kill by a command pattern — the dispatcher's tbdisp-* landing chains and other agents' commands run on this box.

BACKLOG (standing authorization): out-of-scope findings become backlog: issues (search first; full label set at filing; existing labels only). Report the numbers.

Teardown is the DISPATCHER's, not yours — do not remove the worktree.

Report: verdict, findings (functional + mandate), what you fixed, PR URL, and the re-run evidence (self-test counts, corpus identity numbers per mode).
```

## 14. Mutation hand-off note (a note only — no stage-2/3 duty)

For a future dedicated mutation-testing chunk (never stage 2/3;
operator ruling 2026-12-16): the natural targets are `line_em`'s guards
and the six constants — each `BASELINE_RATIO` /
`DESCENDER_MIN_DROP_LOGICAL` / `ASCENDER_EXCESS_LOGICAL` /
`AA_INK_LOGICAL` reference and each comparison boundary is a candidate;
the clustering loop's `abs(b - cb) <= 1` is the sharpest (it re-reddens
the asc+desc pin when broken to 0 or 2). Expected killers: the three
trap pins + the anti-pin (constant/boundary weakening), the corpus
identity battery (widening mutants — expensive per-mutant; the pins are
the cheap killers). Scoped spelling per docs/testing_strategy.org §13
(#1739): pair `--file scripts/layout_review.py` with an unanchored
`--re 'line_em|EM_FRACTION|BASELINE|DESCENDER|ASCENDER|AA_INK'`, via
`scripts/mutants-gate.sh`.

## 15. Needs a ruling

Nothing needs a ruling: every decision above either follows a recorded
one (the issue's own "classify each line's ink vertical extent … before
dividing by EM_FRACTION" direction, decision 11's sampler scoping on
#1912, the dispatcher's recorded #2209 sequencing, the
calibrated-constants law governing every constant) or is an
implementation detail with corpus-measured evidence, and the merge
class (ON GREEN) matches the predecessor PRs' recorded class. The one
judgment call an operator could revisit — accepting the two
honestly-surfaced rows (the settings-0.5 Q1 fix-now row and the
settings-account-cascade-overlay T1 row) as the corpus's new truth
rather than re-tuning the estimator to keep them silent — is exactly
the "no quality ceilings / no pins of today's behaviour" law applied to
analyzer output: the plan recommends accepting them (D9) and filing the
contrast debt; reversing that would be a new operator decision, not
this chunk's.

This chunk changes nothing a user of the app can see: it edits an
advisory offline analysis script; the only observable difference is
false fix-later rows disappearing from the analyzer's findings output
plus two honestly-surfaced rows, with no golden, sidecar, product, or
CI-policy byte moving.

## Completion bookkeeping

- At merge, the dispatcher closes #2265 (`Closes #2265` in the PR body
  — the only close-keyword line) and repoints the branch-copy
  references at main.
- Stays open, untouched: #2281 (enriched with this pass's 4 residue
  rows), #2208 (untouched), #2209 (order-independent sibling), and the
  new `backlog:` issue for the settings-view 3.9:1 text contrast debt
  (filed from this planning pass; the analyzer finding is its evidence).
- Deliberately not dispatched here: the cap-band `EM_FRACTION = 0.70`
  rework (recorded debt, no filed class); the #2281 structural
  exemption; #2208's calibration follow-up.
