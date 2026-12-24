# [Plan] layout_review.py Q1 container-fill peel guard for multi-level AA glyphs (#2327)

- **Date**: 2026-12-24
- **Kind**: stage-1 plan (three-stage dispatch protocol, one chunk) for the
  analyzer-internal fix of issue #2327: the Q1 sampler's container-fill peel
  misreads a glyph's own bar-core as a container fill on multi-level
  antialiased shapes and reports the glyph's INTERNAL AA levels against each
  other instead of glyph-vs-surface.
- **Origin**: issue #2327 (with its cited evidence report
  `2026-12-23-low-contrast-non-text-affordances-mockups-report.md` §1 RC3 and
  §2, measured on lane `64b12ea4e`, golden corpus byte-identical to this
  chunk's base); sibling issues #2209 (the swatch-fill guard — the same
  machinery family, landed as PR #2308), #2310 (the Q1 single-component
  admission — decision 25, option 2, recorded on the issue), #2326 (the
  planned NonText invariant — explicitly OUT of scope here, but a consumer of
  this fix).
- **Base**: `origin/main` @ `ae0035efd` (branch
  `fix/layout-review-peel-multilevel-aa-2026-12-24`). All file:line citations
  below are read at this base.
- **Classification**: `backlog, bug, p3, testing, effort:low, scope:existing`.
  Analyzer-internal, no user-visible surface → no UX journey plan, no mockup
  sheet, no golden changes (an analyzer fix changes FINDINGS, never pixels).
  No operator ruling needed — every decision below is resolved with
  measurement; the one candidate question (a residual two-tone-glyph class,
  §5 D5) is resolved as "not in the corpus, documented at the constant" and
  surfaced to #2326 by comment, not by ruling.

## 1. Premises (all verified at the base by reading or by pure-Python runs)

1. `_peel_container_fill` (`scripts/layout_review.py:1435-1456`) fires when
   >50% of a line's content pixels share one flat colour AND some pixel
   deviates strictly farther from the local background than
   `fill + CONTENT_FLOOR` (`CONTENT_FLOOR = 12`, `:88`); it then peels the
   majority colour into `bg` and judges the remaining pixels against it.
2. Its only production caller is `_eval_q1_line` `:1510`; the padded box,
   content, local bg and deviation array are built at `:1498-1507`
   (`Q1_BOX_PAD_PX = 2`, `:238`); the extreme-tail ink sample is `:1511`
   (`Q1_INK_EXTREME_PERCENTILE = 95.0`, `:250`); the #2209 swatch guard sits
   after it at `:1512-1527`.
3. Q1 judges only grouped lines with `ncomp >= 2` (`_q1_line_in_scope`,
   `:1420-1432`) — the peel-artefact rows are single-component lines and are
   therefore invisible to today's live findings (the corpus has exactly one
   live Q1 finding, `habit-history-1.0-1000 (881,200) 37×37`, a legitimate
   peel product). The artefact surfaces in any FORCED census of the singles
   (the #2310 instrument) and will surface in #2326's NonText detector.
4. The five analyzer-stack PRs (#2308/#2313/#2317/#2318/#2321) are MERGED and
   contained in this base — no open PR touches `scripts/layout_review.py`
   (verified `gh pr list --state open` is empty, 2026-12-24).
5. The #2209 precedent (`a26c532e4`) is the house pattern for this fix
   family: an evidence-commented calibrated constant pair
   (`SWATCH_TAIL_SHARE/SWATCH_MIN_SIDE_LOGICAL/SWATCH_BLOCK_FILL`,
   `:284-299`), a guard inside `_eval_q1_line`, constructed-case pins in
   `self_test` (`:3820-3861`), a corpus identity battery, and RED/GREEN
   quotes in the commit body. The swatch law's scale conversion spelling is
   `SWATCH_MIN_SIDE_LOGICAL * scale` (`:1524`).
6. Baselines measured at this base (pure Python; the machine's resource
   pause forbids cargo, not the analyzer):
   - `--self-test`: 113 PASS / 0 FAIL.
   - Corpus battery: flag-less 2535 findings (Q1: 1);
     `--geometry` 3430 findings (Q1: 1). Findings TOMLs byte-compared
     between consecutive runs: identical.
   - Forced census (the #2310 instrument, sibling plan Appendix A, run
     against this base): 1035 singles judged / 53 sub-floor — reproduces the
     issue's and the sibling lane's numbers exactly.

## 2. Root cause (with measured pixels)

On a multi-level AA glyph (a plus cross, an X), the glyph's own solid core
level is the MAJORITY of the line box's content pixels, and the glyph's
double-covered overlap level deviates strictly farther from the local
background than that core does — the peel's two conditions both hold on ONE
glyph's internal levels, so the peel "peels" the glyph's own core into the
background and reports tail-vs-core — the glyph's INTERNAL AA levels —
instead of glyph-vs-surface.

Measured (`today-1.0-1000` (966,86), probe reusing the analyzer's own
primitives): one 8×8 component (966,86)-(973,93); padded box 12×12 = 144 px;
content 28 px; majority fill (125,127,133) = 16 px = 0.57 of content (0.111
of the box); overlap-tail (178,180,186) = 4 px, dev 158 vs the fill's 105 →
peel fires → reported pair (178,180,186) on (125,127,133) = **1.93:1**; the
true pair is core-vs-surface (125,127,133) on (20,22,28) = **4.52:1**
(matches the issue and the RC3 report exactly). `task-view-1.5-900`
(955,401): same structure at 1.5 scale (12×12 component, fill (128,133,148)
32 px of 44 content), peel pair **1.43:1**, true **4.91:1**.

The class is wider than the plus family: the forced census carries it at
LINE level wherever a stroke glyph's core dominates its box — the
labels-overlay dark X rows at (970,267) report **1.34:1** the same way, and
at 1.5 scale the peel even selects the OVERLAP TAIL itself as the "fill"
(`today-1.5-1000` (949,129) reports (218,220,225) on (178,181,186) = 1.5:1).
What every artefact row shares: the "container fill" is a STROKE-GLYPH core
whose colour-pixel bounding box spans ≤ ~9.5 logical px (icon-scale — the
glyph IS its own core's extent), while every legitimate peel in the corpus
peels a CONTAINER — a panel, chip, tile or ring whose fill spans ≥ 12
logical px (the smallest live case is a 12×13 px chip at scale 1.0).

## 3. The fix

A container-scale precondition on the peel, mirroring the #2209 swatch
guard's calibration discipline (the issue's own option (b)):

- New constant `PEEL_FILL_MIN_SIDE_LOGICAL = 10.0`, placed directly after
  the swatch block (`:299`), evidence-commented per the calibrated-constants
  law. Calibration measured on the 117-golden corpus at this base:
  - Artefact class (the rows the forced census misreports): fill bbox
    min-side ≤ 8.0 logical (plus crosses 8×8 @1.0 and 12×12 @1.5 both
    measure 8.0 logical — the measure is scale-free; labels X ≤ ~9.5).
  - Live container fills (all 35 peel firings corpus-wide, instrumented):
    min-side ≥ 12.0 logical (minimum: the (19,21,28) 12×13 px chip;
    distribution 12.0–33.0, plus the scale-3.0 tile pin at 14.67).
  - 10.0 sits between with ≥ 1.2× margin on BOTH sides; the comment states
    the recalibration trigger (a new glyph class whose core spans 10–12
    logical) and the residual two-tone-glyph case (§5 D5).
- `_peel_container_fill` gains two REQUIRED parameters — `boxmask` (the 2-D
  content mask of the padded box) and `scale` — and returns unchanged when
  the majority fill's colour-pixel bounding box fails
  `min(bw, bh) >= PEEL_FILL_MIN_SIDE_LOGICAL * scale` (the swatch law's own
  conversion spelling, `:1524`). The fill pixels' positions reconstruct
  row-major from `np.nonzero(boxmask)` exactly as `content = box[boxmask]`
  (`:1500-1502`) flattens them. The single call site `:1510` passes
  `mask[py0 : py1 + 1, px0 : px1 + 1], scale`.
- Docstrings updated: `_peel_container_fill` states the container-scale
  precondition (a glyph's own core is never a container); `detect_q1`
  (`:1561-1575`) gains the one-clause pointer.

Rejected designs (each measured, recorded so nobody re-derives them):

- **Padded-box share** (the issue's option (a) read literally: the fill must
  be a majority of the padded box): the legitimate hollow-ring fills measure
  0.11–0.22 of their padded boxes vs the cross's 0.09–0.14 — a 1.1–1.7×
  margin, scale-sensitive. Fails the calibrated-margin discipline.
- **Mask-component co-membership** ("the inner pixels must live in a
  component free of the fill colour"): emulated on a scratch copy — breaks
  the #1674 tile pin (ink drawn ON a solid fill is mask-connected to it —
  the boolean mask cannot separate fill from ink by connectivity).
- **Solid-block OR hollow-separation two-branch guard**: emulated — adds 15
  false positives (the habit-history green streak cells carry text whose AA
  TOUCHES the thin dark ring: thin fill + same-component ink is exactly the
  streak-ring structure, and no shape-structure predicate separates it from
  the cross's core). The min-side measure is the only separating quantity
  the corpus supports.
- **Supermajority peel threshold** (>50% → higher): live firings include
  fills at 64% of content; the cross sits at 57% — 1.12× margin. No.

## 4. Decisions (each with its reason)

- **D1 — Guard the peel primitive, not the consumers.** The peel is shared
  machinery (Q1 today; the #2310 forced census; #2326's future detector all
  reach it). A guard at the primitive fixes every consumer at once; a
  consumer-side filter would be re-derived per consumer. Reason: the
  artefact is a property of the peel's own inputs, not of any caller.
- **D2 — Fill-bbox min-side in LOGICAL px (`× scale`), not pixel shares.**
  Measured scale-free: the cross's fill measures 8.0 logical at scale 1.0
  AND 1.5; the container floor (12.0 logical) is set by a scale-1.0 chip and
  holds at every scale. Pixel-share variants (§3 rejected designs) are
  scale-fragile.
- **D3 — Floor = 10.0.** The measured split is 8.0 (artefact ceiling) vs
  12.0 (container floor); 10.0 keeps ≥ 1.2× on both sides — the same margin
  discipline as the #2209 constant's 24.0 (text ≤ fill 0.28 vs swatch 0.98
  split, min-side 24). The exact-equality case (a 12.0-logical fill at a
  12.0 floor) has zero margin and is rejected for that reason.
  (Corrected at review 2026-12-24: the review's pre-guard peel instrument
  over the #2310 forced census measured the artefact fills' FILL-COLOUR
  bboxes at 6.0–9.0 logical min-side across 34 blocked rows — plus crosses
  6.0 / 6.67 (glyph boxes 8×8 px @1.0 / 12×12 px @1.5; the "8.0" above is
  the glyph-box size, not the fill bbox), the labels-overlay dark X 6.0,
  the tightest artefact 9.0 (habit-history (135,472)) — so against the
  tightest artefact the floor 10.0 holds only ~1.11×; the "≥ 1.2× on both
  sides" claim holds container-side (12.0/10.0) and against the 8.0
  glyph-box ceiling (10.0/8.0), not against the tightest artefact. Floor
  and every verdict unchanged.)
- **D4 — Required `boxmask`/`scale` parameters, no None-default.** The peel
  has exactly one caller (`:1510`); an optional-None spelling would create a
  silent unguarded path for future callers. The scratch instruments that
  call the peel directly (census `tail_uniq` diagnostics) are /var/tmp-only
  and adapted by stage 2 when re-run.
- **D5 — No operator ruling needed.** The residual class a min-side guard
  cannot reach is a two-tone glyph whose SOLID fill spans ≥ 10 logical px
  with a same-component lighter inner level (e.g. a filled icon with a
  lighter detail). No corpus row has this shape (the 35 live firings are
  all panels/chips/tiles/rings; the artefact rows are all stroke-glyph
  cores ≤ 9.5 logical). It is documented at the constant (recalibration
  trigger) and surfaced to #2326 by comment — the NonText detector's own
  classification stage is its proper home. No user-visible decision exists.
- **D6 — No golden changes; no new calibrated consumer constants.** An
  analyzer fix changes findings, not pixels: `git diff` must show nothing
  under `crates/taskboard-ui-slint/tests/`. The guard adds exactly ONE
  constant.

## 5. Tests (named; none weakened)

All pins live in `self_test` (constructed-case suite; CI runs it as the
"Layout Review Analyzer Self-Test" step, `.github/workflows/ci.yml:117-128`;
the corpus stays advisory per the module docstring `:5-13`).

- **NEW — `Q1 peel container-fill guard (multi-level AA plus cross) → no
  finding`** and the same at **scale 1.5** (two check lines, one fixture):
  fixture `q1_peel_cross_fixture()` mirroring the measured artefact
  structure — 24×24 canvas bg (20,22,28), 8×8 plus cross of 1-px bars in
  (125,127,133) with a 2×2 junction block in (178,180,186); the pin calls
  `_eval_q1_line` directly with a hand-built line tuple
  `(8, 8, 15, 15, 2, [(8, 8, 15, 15), (8, 8, 15, 15)])` (ncomp raised to 2
  so the seam's admission gate passes — the #2281 T1 pins
  (`:3890-3896`) and the #2310 instrument establish direct-seam calls as
  house style). Asserts `finding is None` at both scales.
  - RED (guard absent, measured): the seam emits
    `ink RGB (178, 180, 186) on background RGB (125, 127, 133) → contrast
    1.9:1; role class Body` at scale 1.0 AND 1.5.
  - GREEN (guard applied, measured): no finding at both scales.
- **ANTI-SIDE (existing pins, must stay green — none weakened):** the two
  #1674 container-fill peel tile pins (`:3116-3136` — compliant and
  sub-floor glyph inside surface-raised tiles at scale 3.0: the tile's fill
  spans 14.67 logical ≥ 10), the #2209 swatch pins and streak-cell anti-pin
  (`:3820-3861` — the ring is 33 logical), the #2288 sub-scale pins, and the
  rest of the 113. Expected self-test count: **113 → 115 PASS, 0 FAIL**.
- **Corpus anti-pin (structural, not a new test):** the one live Q1 finding
  `habit-history-1.0-1000 (881,200) 37×37` (ink (120,122,128) on the ring
  (66,70,84) → 2.2:1 fix-now — the #2209 bite boundary's corpus anchor) must
  survive byte-identical (its ring fill spans 33 logical ≥ 10).

## 6. Expected analyzer figures (before → after; all measured at this base)

| Oracle | Before | After (guard) |
|---|---|---|
| `--self-test` | 113 PASS / 0 FAIL | 115 PASS / 0 FAIL (2 new pins green) |
| Corpus flag-less | 2535 findings (Q1: 1) | **byte-identical** (cmp) |
| Corpus `--geometry` | 3430 findings (Q1: 1) | **byte-identical** (cmp) |
| Forced census (singles) | 1035 judged / 53 sub-floor | 1035 judged / **24** sub-floor |
| Live firings (instrumented) | 35 | 35 — all pass the floor (min fill 12.0 ≥ 10) |
| Goldens | — | **none change** (no pixel moves) |

The census's 31 removed rows decompose exactly (row-level diff measured):
19 toolbar-cross rows at (966,86)/(1466,86)/(566,86) across
today/capture-overlay/export-dialog/focus-overlay/habit-history/review-walk/
search-palette goldens (the issue's "~19"; reported 1.93:1 unscrimmed,
1.5:1 under the RC2 scrim), 4 labels-overlay dark-X rows at (970,267)
(1.34:1), 4 task-view-1.5 rows (1.43:1), 4 today-1.5 rows (1.5/1.46:1).
The 24 KEPT rows are the genuine #2322 classes (chip slivers 1.14:1 ×3,
light Back chevrons 2.22:1 ×2, icon-probe chevrons 2.94–3.88:1 ×3, data
dots 2.34–4.40:1 ×4, clock icons 4.18:1 ×4, light-theme crosses
3.47–3.65:1 ×3, export-dialog stems 2.9:1 ×2, light labels X 3.52/4.16 ×2)
— #2326's population, untouched here.

## 7. Chunk size, protocol, and gates

**Size**: S — one file (`scripts/layout_review.py`: ~15 code lines + ~12
comment lines + ~45 pin lines) plus this plan. **Protocol: the FULL
three-stage dispatch** — `docs/agent_dispatch.org` §7: "Feature chunks (any
code) always get the full protocol"; compression is reserved for docs-only
chunks and this chunk edits code.

**Gates (the dispatch brief's question, answered):**

- **Stage 2 and stage 3 need NO cargo at all** beyond
  `scripts/memory-gate.sh --preflight cargo fmt --all -- --check`
  (preflight mode compiles nothing). The implementer does **not** owe
  `scripts/run-quality-gates.sh cargo nextest run --workspace`: the diff has
  no Rust bytes, and the house precedent for exactly this file is the
  #2310 sibling plan §17/§18 ("Python-only chunk — no cargo beyond fmt and
  the hook"; the .py-only diff takes the docs-only clippy mode per #2211).
  The chunk-specific gate is the analyzer's own suite: `py_compile`,
  `--self-test`, the corpus battery in BOTH modes with the cmp identity
  proof, and the forced-census instrument. CI's check job runs `--self-test`
  authoritatively; the corpus stays advisory (no CI step, no nextest, no
  hook runs it — module docstring `:5-13`).
- Pre-commit hooks run on every commit (never `--no-verify`).
- The coverage trio, clippy, deny, mutants, and the SonarCloud dupscan are
  NOT stage gates here (no .rs bytes; the 2026-12-04 operator ruling keeps
  the coverage trio on CI; the 2026-12-16 ruling bans mutants in stage 2/3).

## 8. Overlap and ordering with #2310's plan

The sibling plan
(`.artifacts/plans/2026-12-23-layout-review-q1-single-component-lines-plan.md`
on lane `fix/layout-review-q1-single-component-lines-2026-12-23`, revised
for ruling decision 25 option 2 "calibrated admission", not yet
implemented) touches the SAME file in ADJACENT-DISJOINT seams:

| | #2310 (exception branch) | this chunk |
|---|---|---|
| functions | `_q1_line_in_scope` (`:1420-1432`, signature + predicate), its call sites (`:1495`, `:1579`) | `_peel_container_fill` (`:1435-1456`), its call (`:1510`) |
| constants | near `Q1_MIN_LINE_COMPONENTS` (`:273`) | directly after the swatch block (`:299`) |
| pins | appended at the `self_test` tail | appended at the `self_test` tail |

**Semantic coupling: none.** The admission predicate reads the line's mask
shape (fill/aspect/min-side) — the peel runs only AFTER admission, inside
`_eval_q1_line`; the guard reads the fill bbox, not the admission. The
ruling's measured admission set (288 singles judged, 0 sub-floor) is
unaffected: the artefact singles fail the predicate's fill test (a cross's
content fill ≈ 0.44 < 0.55), and the guard changes no admitted row's
verdict (none of the 24 residual census rows is a peel artefact).

**Ordering: either order works; this chunk is dispatched first.** Textual
conflict points are the constants region and the self_test tail (both
chunks append) — trivial rebases. **Coordination warning, stated
prominently:** if THIS chunk lands first, the #2310 plan's §17 premise
"census … 53 sub-floor" MOVES to 24 (the artefact rows left the census) —
their stage-2 STOP clause will fire; the dispatcher resumes that lane with
this note instead of re-deriving. Conversely, if #2310 lands first, THIS
chunk's stage 2 re-derives its census-before at its own tree (the premise
clause below handles both orderings) — never quote a stale 53.

## 9. Stage prompts

### Prompt 2 (implementation — paste-ready)

```text
You are the stage-2 IMPLEMENTATION agent for chunk #2327 ("layout_review.py Q1 container-fill peel guard for multi-level AA glyphs", branch fix/layout-review-peel-multilevel-aa-2026-12-24) in the taskboard repo.

BINDING RULES (read first, in this order):
1. .artifacts/templates/stage-digests/implementer.md — your stage digest.
2. docs/agent_dispatch.org and AGENTS.md.
3. The stage-1 plan: .artifacts/plans/2026-12-24-layout-review-peel-multilevel-aa-plan.md — its §1 premises, §3 fix shape, §4 decisions, §5 tests, §6 expected figures, §7 gates, §8 ordering and this prompt are binding; deviations need a recorded reason.
4. Issue #2327: gh issue view 2327 --repo D4id4los/taskboard — read in full.
5. The #2209 precedent commit (git show a26c532e4) — the house pattern for calibrated guards on this file.

THE CWD TRAP (binding): your shell resets its working directory on EVERY command — every command starts with: cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-layout-review-peel-multilevel-aa-2026-12-24 &&  — never read or measure code in any other checkout or worktree. Check git rev-parse --abbrev-ref HEAD and git status --short before you touch anything. Your worktree and branch already exist (the stage-1 docs commit is landed on the branch). If the worktree is missing, recreate it anchored to THIS lane family's primary checkout: git -C /home/viktoria/nextcloud/viktoria/programming/taskboard worktree add /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-layout-review-peel-multilevel-aa-2026-12-24 fix/layout-review-peel-multilevel-aa-2026-12-24 — never git worktree add <path> main. Then run a current copy of scripts/worktree-doctor.sh (git show origin/main:scripts/worktree-doctor.sh written to a temp path, WORKTREE_DOCTOR_ROOT anchored at the primary checkout — the on-disk copy may be stale, #2286) first; a nonzero exit means a resource floor is breached: STOP and report.

OPERATOR RESOURCE PAUSE (binding unless the dispatcher's prompt says it is lifted): run NO cargo command except scripts/memory-gate.sh --preflight cargo fmt --all -- --check (preflight compiles nothing). Establish every fact by reading or by pure-Python runs of the analyzer (python3 -I -B), its self-test, and its corpus battery — these read only and use one core. Route scratch through /var/tmp (never /tmp), remove it before you finish.

PREMISE RE-VERIFICATION (plan §1, with the STOP clause) — re-run at your tree BEFORE any edit and quote the totals: (1) python3 -B scripts/layout_review.py --self-test → expect 113 PASS / 0 FAIL; (2) the corpus battery BOTH modes (python3 -B scripts/layout_review.py crates/taskboard-ui-slint/tests/goldens --out /var/tmp/tbdisp-2327/before-flagless.toml, and with --geometry) → expect 2535 flag-less / 3430 --geometry, Q1: 1 in both; (3) the forced census (the #2310 instrument — re-create it under /var/tmp from the sibling plan's Appendix A at .artifacts/plans/2026-12-23-layout-review-q1-single-component-lines-plan.md on the sibling lane worktree /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-layout-review-q1-single-component-lines-2026-12-23, read-only, pointing LR_SCRIPT at YOUR tree's scripts/layout_review.py) → expect 1035 judged / 53 sub-floor IF the #2310 chunk has not landed; if it HAS landed, re-derive the before-baseline at your tree and use YOUR numbers everywhere (never quote a stale 53). Any moved premise beyond that ordering note: STOP and report — do not silently re-derive.

IMPLEMENTATION (TDD, exactly per plan §3/§5):
1. RED: append the two new pins + the q1_peel_cross_fixture fixture at the END of self_test (house style per the #2209 pins at :3820-3861; the plan §5 spells the fixture, the hand-built line tuple, and the two scale assertions). Run python3 -B scripts/layout_review.py --self-test → the two new pins MUST FAIL with the 1.9:1 metric (quote the RED run); the 113 existing pins stay green.
2. GREEN: apply the guard exactly per plan §3 — the PEEL_FILL_MIN_SIDE_LOGICAL = 10.0 constant with its calibration comment directly after the swatch block (:299); the required boxmask/scale parameters on _peel_container_fill; the min-side check with the swatch law's conversion spelling (PEEL_FILL_MIN_SIDE_LOGICAL * scale, cf. :1524); the call site passes mask[py0:py1+1, px0:px1+1], scale; both docstrings updated. Run python3 -B scripts/layout_review.py --self-test → 115 PASS / 0 FAIL (quote GREEN).
3. Corpus identity battery BOTH modes: byte-compare (cmp) against your re-derived before-baseline TOMLs — must be byte-identical; run each mode twice and cmp the two runs. All --out files under /var/tmp, never in the tree.
4. Forced census after: expect 1035 judged / 24 sub-floor at this base; quote the totals and the removed-row count (31 at the stage-1 measurement) in the commit body. If the #2310 chunk landed first, re-derive and quote YOUR before/after pair.
5. Instrumented firing census (scratch, /var/tmp): wrap _peel_container_fill with a logger around run() and verify all 35 live firings still fire (their fill bboxes bottom at 12.0 logical >= the 10.0 floor) — quote the count.
6. Golden ledger: git diff origin/main...HEAD -- crates/taskboard-ui-slint/tests/ must be EMPTY (an analyzer fix changes findings, never pixels). git status --short shows only scripts/layout_review.py (+ this plan's edits); remove any scripts/__pycache__ before committing.

GATES (Python-only chunk — plan §7): the pre-commit hooks (automatic on commit; never --no-verify — the .py-only diff takes the docs-only clippy mode per #2211); scripts/memory-gate.sh --preflight cargo fmt --all -- --check; python3 -m py_compile scripts/layout_review.py; python3 -B scripts/layout_review.py --self-test (exit 0, 115 PASS); the corpus battery with the identity proof; the census after-quote. NOT your gates: the coverage trio (CI's Code Coverage job is the oracle — never locally), cargo clippy, cargo deny, nextest, cargo mutants (never in stage 2 — operator ruling 2026-12-16), the SonarCloud dupscan (.rs-only; not applicable).

LONG-COMMAND DISCIPLINE (binding, verbatim): a subagent is killed after ~600s without observable activity, so long silent commands kill working agents. 1. The coverage trio never runs inside a subagent: a stage-2/stage-3 agent's gate is the pre-commit hooks (automatic) plus scripts/run-quality-gates.sh cargo nextest run --workspace (flock-safe, ~4–6 min; background + poll with useful work between polls if needed) — FOR THIS PYTHON-ONLY CHUNK the plan §7 records the recorded-reason deviation: the analyzer's own suite replaces the nextest run; the dispatcher owns the full AGENTS §10 suite. 2. Stage 3's scope ends at PR-open. 3. Any command a subagent expects to exceed ~5 minutes runs backgrounded with short interleaved polls and useful work between polls — and the agent commits all landed work BEFORE any wait. Flock deferral (#879): when the gate lock is contended and no other useful work remains, never block — commit all landed work, report "gate deferred: lock held by <holder>", and end the stage. 4. Stage prompts restate this discipline verbatim. 5. Dispatcher stage-exit verification applies to you: land clean. 6. Resource law: at most 3 concurrent work-performing agents per box; any real build routes through scripts/memory-gate.sh; the strict zero-agent free window is reserved for when memory-gate.sh --status shows pressure.

RULES THAT BIND THE CODE: no text assertions (the pins assert structure: finding is None — never a metric-string substring); no per-finding tuning (the one constant is corpus-calibrated, evidence-commented, logical px × scale — the plan §3 quotes the measured split); one behaviour, one test, lowest layer (the pins live in self_test at the _eval_q1_line seam; no golden-level duplicates); do NOT weaken any existing pin (the tile pins :3116-3136, the swatch/streak pins :3820-3861, the #2288 note pins, the singleton pin — all must stay GREEN); scratch (census scripts, instruments, --out files) never lands — /var/tmp only; match the file as it is (no SPDX/header/formatting churn outside the hunks).

COMMIT: exactly one commit on top of the stage-1 docs commit: fix(layout-review): guard the Q1 container-fill peel against glyph-internal AA levels (#2327). Body = the RED and GREEN self-test quotes, the corpus identity totals with the tree they were measured at, the census before/after totals, the instrumented-firing count. Amend later review fixes into it (no duplicate-subject fixups).

No push, no PR — shipping is stage 3's last task. Never push to or merge main.

BACKLOG (standing authorization): the moment you find out-of-scope work, search first (gh issue list --repo D4id4los/taskboard --search "<keywords>" --state all --limit 20) and comment on the existing issue or file a new backlog: issue with the FULL label set (queue backlog; one category; priority; effort; scope — existing labels only). Report the numbers.

Report: per-gate results, the RED/GREEN quotes, the premise re-verification counts, the corpus identity proof per mode, the census before/after totals, any deviation from the plan and why.
```

### Prompt 3 (review — paste-ready)

```text
You are the stage-3 REVIEW agent for chunk #2327 ("layout_review.py Q1 container-fill peel guard for multi-level AA glyphs", branch fix/layout-review-peel-multilevel-aa-2026-12-24).

BINDING RULES (read first, in this order):
1. .artifacts/templates/stage-digests/reviewer.md — your stage digest.
2. docs/agent_dispatch.org and AGENTS.md.
3. The stage-1 plan: .artifacts/plans/2026-12-24-layout-review-peel-multilevel-aa-plan.md — §3 fix shape, §5 tests, §6 expected figures, §7 gates, §8 ordering are your review checklist; the code-quality mandate below applies to you.
4. Issue #2327 — read in full; the diff must implement exactly the plan §3 guard.

THE CWD TRAP (binding): every command starts with: cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-layout-review-peel-multilevel-aa-2026-12-24 &&  — never read or measure code in any other checkout or worktree.

BEGIN BY REBASING ONTO main: git fetch origin --prune; git rebase origin/main (drop already-merged duplicate commits if any — AGENTS §8 rebase dance; resolve only real conflicts; push --force-with-lease if the rebase rewrote history). A rebase replay skips the pre-commit hook (docs/agent_dispatch.org §2 #1796): re-run scripts/memory-gate.sh --preflight cargo fmt --all -- --check and python3 -B scripts/layout_review.py --self-test at the rewritten tip before reviewing.

REVIEW the full branch diff versus the post-rebase base (git diff origin/main...HEAD) against the plan's acceptance criteria:
1. Diff shape: EXACTLY scripts/layout_review.py (constant + comment after the swatch block, the _peel_container_fill signature + min-side check + docstrings, the :1510 call site, the two new pins + fixture at the self_test tail) plus the plan docs. Any other path is a finding. git diff origin/main...HEAD -- crates/taskboard-ui-slint/tests/ must be EMPTY.
2. The existing pins must not have been weakened: the #1674 tile pins (:3116-3136), the #2209 swatch/streak pins (:3820-3861), the #2288 note pins, the singleton pin are present and passing; the two new pins assert finding is None (no text assertions), carry the calibration comment's numbers, and the fixture matches the plan §5 spec.
3. The constant is evidence-commented with the measured split (artefact ≤ 8.0 logical vs live-container ≥ 12.0 logical, floor 10.0, ≥ 1.2× both sides) and names the recalibration trigger (calibrated-constants law: no per-finding magic numbers; the conversion spelling matches the swatch law's × scale form).
4. Re-run the gates yourself (plan §7): py_compile, preflight fmt, --self-test (115 PASS / 0 FAIL), the corpus battery BOTH modes with the cmp identity proof against a freshly derived before-baseline, the forced census (expect the plan §6 after-totals at this base; if #2310 landed meanwhile, expect ITS after-state and verify the artefact rows are still gone). A verdict delta on the ONE live Q1 finding (habit-history-1.0-1000 (881,200), byte-identical) is a BLOCKER.
5. FUNCTIONAL FOCUS (this chunk's specific traps): the guard must sit AFTER the inner-pixels early return and BEFORE the peel-through (an earlier placement would change the peel's contract for inner-empty lines — today a no-op, but the placement is the documented bite boundary); the fill bbox must be measured from the FILL-COLOUR pixels' positions (not the whole content bbox); boxmask and scale are REQUIRED parameters (no None-default unguarded path); the two docstrings name the precondition.

CODE-QUALITY MANDATE (stage 3, every chunk): (a) code quality: the comment states constraints and measured census evidence, not narration; no dead code or speculative generality; the fixture reads in the house constructed-case style; (b) SRP: the guard lives in the peel's own seam — no discovery, grading, or reporting reach-through; (c) one level of abstraction per hunk. Findings are fixed on the branch by amending the single chunk commit (no duplicate-subject fixups; every commit lands on main verbatim).

GATES (Python-only chunk — plan §7): the pre-commit hook (automatic), scripts/memory-gate.sh --preflight cargo fmt --all -- --check, python3 -m py_compile scripts/layout_review.py, python3 -B scripts/layout_review.py --self-test (exit 0, 115 PASS), the corpus battery both modes with the identity proof. NOT yours: the coverage trio, cargo mutants (never — mutations only in dedicated mutation work, operator ruling 2026-12-16), nextest, the dupscan (.rs-only; not applicable).

SHIP: push the branch, open the PR to main with gh, then report the URL — the DISPATCHER owns gh pr checks --watch, the mergeStateStatus CLEAN verification (BEHIND/DIRTY ⇒ rebase, push --force-with-lease, repeat), the teardown (git -C /home/viktoria/nextcloud/viktoria/programming/taskboard worktree remove --force ../taskboard-WT-fix-layout-review-peel-multilevel-aa-2026-12-24, absolute anchor, confirm via git worktree list), and at-merge issue closures. Never merge; never touch main.

BACKLOG (standing authorization): out-of-scope findings become backlog: issues (or comments on existing ones) the moment they are discovered; search first; full label set; report the numbers.

Report: verdict, findings (functional + mandate), what you fixed, PR URL, worktree-removed confirmation. Never merge; never touch main.
```

## 10. Completion bookkeeping

- Closes #2327 at merge (the PR body says `Closes #2327`).
- Comment (not a new issue) on #2326 with the measured facts the NonText
  design needs: the artefact class's measured LINE-level population (31
  forced-census rows: 19 toolbar-cross + 4 dark-X + 8 at 1.5 scale), the
  guard's shape (fill-bbox min-side ≥ 10 logical), the post-guard residual
  (24 rows = the genuine #2322 classes), and the sampling-method note (the
  AA-tail method OVERESTIMATES contrast on partial-coverage glyphs — the
  overlay crosses sample ~8:1 post-guard where the honest token pair is
  1.98:1; RC1's geometry lever is the fix, the sampler cannot recover the
  token pair from pixels).
- **Deliberately not dispatched here**: #2326's NonText invariant (its own
  scope:new chunk); #2310's implementation (its own lane, decision 25
  recorded); the #2322 palette/geometry/mockup round (the operator's ruling
  A/B/C/D is pending there).
- What opens next: #2326's design round can cite this chunk's census-after
  residual (24 rows) as its measured population.

## Appendix A — the measured calibration table (instrumented, 35 live firings)

Fill bbox min-side of every live peel firing at this base (px → logical):
44px@3.0 = 14.67; 18px = 18.0; 16×13 = 13.0; 42×16 = 16.0; 114×16 = 16.0;
32×13 = 13.0; 13×13 = 13.0; 72×14 = 14.0; 107×18 = 18.0; 41×16 = 16.0;
32×16 = 16.0; 25×13 = 13.0; 17×13 = 13.0; 33×33 = 33.0; 65×16 = 16.0;
45×13 = 13.0; 12×13 = **12.0 (the minimum)**; 72×13 = 13.0; 31×15 = 15.0;
52×13 = 13.0; 113×18 = 18.0; 17×13 = 13.0; 55×14 = 14.0; 33×16 = 16.0;
47×15 = 15.0; 57×13 = 13.0; 21×15 = 15.0. Every value ≥ 12.0 logical ≥ the
10.0 floor. The artefact rows (the forced census's 31) all measure ≤ 9.5
logical (plus cores 8.0, labels X ≤ ~9.5).

## Appendix B — reproduction commands (all pure Python, read-only; scratch under /var/tmp)

```sh
cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-layout-review-peel-multilevel-aa-2026-12-24
python3 -B scripts/layout_review.py --self-test
python3 -B scripts/layout_review.py crates/taskboard-ui-slint/tests/goldens --out /var/tmp/tbdisp-2327/before-flagless.toml
python3 -B scripts/layout_review.py crates/taskboard-ui-slint/tests/goldens --geometry --out /var/tmp/tbdisp-2327/before-geometry.toml
# forced census: re-create the #2310 instrument (sibling plan Appendix A,
# /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-layout-review-q1-single-component-lines-2026-12-23/.artifacts/plans/2026-12-23-layout-review-q1-single-component-lines-plan.md)
# under /var/tmp with LR_SCRIPT pointing at this tree's scripts/layout_review.py
```
