# [Plan] layout_review.py swatch-ink sampler guard — chunk #2209 (issue #2209)

- **Date**: 2026-12-23
- **Kind**: chunk plan — three-stage agent execution (planning →
  implementation → review) for the single chunk of the `#2209` follow-up:
  a structural swatch-fill guard in the layout analyzer's Q1 ink sampler.
  No code in this commit.
- **Origin**: issue #2209 (with its comments); the operator's decision 11
  on #1912 (2026-12-22: "ship as is; the sampler guard ('ink must not be
  a chip fill') stays with #2209 for its dedicated pass" — recorded in
  the #1912 issue comments); the #1912 evidence report §7
  (`.artifacts/reports/2026-12-22-layout-review-modal-mask-report.md`) and
  its plan §12
  (`.artifacts/plans/2026-12-22-layout-review-modal-mask-plan.md`) — both
  committed on the #2268 branch (`fix/layout-review-modal-mask-2026-12-22`),
  branch copies until that PR lands; sibling boundaries #2265 and #2208;
  the T1-family-B follow-up filed from this planning pass as **#2281**.
- **Status**: READY — gated on **PR #2268 merging first** (measured
  below: the three findings this chunk guards against do not exist on
  today's `origin/main`; they are produced by the panel second pass that
  PR #2268 ships, which is open with all 10 required checks green as of
  2026-12-23 04:00 CET). Stage 2 begins only after that merge, per the
  sequencing gate in its prompt. Everything else is dispatchable now.

## 1. Verdict (measured)

Every factual claim of issue #2209 was re-measured at the state its
findings live in (commit `75b43f405`, the head of PR #2268) and against
today's `origin/main` (`8a93bf642`, this lane's base):

1. **The three findings are real, verbatim — but only in the #2268
   state, not yet on `origin/main`.** On `75b43f405` the corpus oracle
   (`python3 -B scripts/layout_review.py <goldens> --geometry`, 117
   goldens) reports 3188 findings with Q1: 4, including exactly the
   issue's three rows — `labels-form-open-light-1.0-1000`, regions
   (334,474)/(334,510)/(334,546), 324x36, inks (209,157,20)/(42,191,178)/
   (191,123,71) on (238,240,242), 2.2:1/2.0:1/3.0:1 Large, grade
   fix-now each. On `origin/main` @ `8a93bf642` the same command over
   the same goldens reports 3153 findings with **Q1: 1** (the
   habit-history streak-cell row — see point 5 below): the three swatch rows
   do not exist there, because the panel second pass they fall out of is
   exactly the code PR #2268 adds (`def panel_glyphs` and its
   `corner_background`/`canvas_scrim_flags` helpers are absent from
   `origin/main`'s `scripts/layout_review.py`; `git grep "def
   panel_glyphs" origin/main -- scripts/layout_review.py` matches
   nothing).
2. **The mechanism claim is TRUE, measured pixel-level.** For each of
   the three rows the extreme-deviation tail of the line box
   (`Q1_INK_EXTREME_PERCENTILE = 95.0`, `scripts/layout_review.py:198`
   at `75b43f405`) is **880 px of exactly one flat colour** — one
   swatch chip's fill (e.g. (209,157,20) occupying a 30x30 solid block,
   bbox fill 0.98) — and that fill is what the sampler reports as ink.
   The line is the row of nine 32x32 solid chips that the panel pass
   republished as glyph candidates (`panel_glyphs`,
   `scripts/layout_review.py:1008` at `75b43f405`; each chip 32 <= the
   34-logical `GLYPH_MAX_HEIGHT_LOGICAL` cap) and `group_lines` merged
   into one 9-component line (336,476,655,507).
3. **`grade_for` grades every Q1 finding fix-now — TRUE**
   (`scripts/layout_review.py:1765-1769` at `75b43f405`;
   `:1634-1638` on `origin/main`), so the three FPs land as false
   fix-now rows exactly as the issue says.
4. **One measured correction to the issue's DIRECTION**: the example
   predicate "a line whose dominant content colour covers most of its
   box area is a chip, not text" does NOT hold for this instance — no
   single colour covers most of the box (nine distinct chips at ~8-10%
   each; the box is 79% content). The guard below is designed against
   the measured signature instead (flat single-colour tail forming a
   SOLID chip-scale block), which separates the three FPs from every
   other Q1-evaluated line corpus-wide.
5. **The fourth Q1 row must survive.** The non-swatch Q1 finding —
   `habit-history-1.0-1000` (881,200) 37x37, "ink (120,122,128) on
   (66,70,84) → 2.2:1, fix-now" — is a habit-streak square (33x33 ring,
   fill (66,70,84)) carrying two day-cell digit strokes; the
   container-fill peel (`_peel_container_fill`,
   `scripts/layout_review.py:1196` at `75b43f405`) resolves the
   fill as the background and the digits are judged against it. That is
   the "chip whose fill carries a label" side of #2208's predicate —
   real text on a chip fill — and it already fires on `origin/main`
   (it is main's single Q1 row). The guard must keep it, and does
   (prototype proof: §7).

## 2. Premises (measured, with citations)

All line citations marked "`75b43f405`" refer to the head of PR #2268 —
the tree stage 2 starts from. All others refer to today's `origin/main`
(`8a93bf642`), which this lane's worktree is cut from.

- P1 — Corpus oracle (binding spelling, AGENT-RULES.md): `python3 -B
  scripts/layout_review.py crates/taskboard-ui-slint/tests/goldens
  --geometry`. Advisory-first: exit 0 regardless of findings
  (`scripts/layout_review.py:3450` at `75b43f405`, "D6").
- P2 — The goldens are byte-identical between `origin/main` and
  `75b43f405`: PR #2268's commit touches only
  `scripts/layout_review.py` (1 file changed, 212 insertions, 16
  deletions). Every corpus number in this plan therefore transfers to
  the post-merge main without a golden delta.
- P3 — Baseline corpus at `75b43f405` (--geometry): 117 goldens, 3188
  findings — A1 1207, A2 708, T1 596, M1 17, C1 22, **Q1 4**, I1 59,
  G1 24, G2 549, G3 2. Flag-less mode: Q1 4 as well (the swatch rows
  and the streak-cell row fire in both modes).
- P4 — `origin/main` @ `8a93bf642` corpus (--geometry, same goldens):
  3153 findings, Q1 1 (`habit-history-1.0-1000` (881,200) 37x37
  fix-now). The three swatch rows: absent.
- P5 — Q1 pipeline seam: `detect_q1` (`:1301` at `75b43f405`; `:1165`
  on main) loops the grouped T1 lines into `_eval_q1_line` (`:1245`
  at `75b43f405`; `:1109` on main); ink is the modal colour of the
  extreme tail of content pixels by deviation from the local
  background (`:1274-1275` at `75b43f405`; `:1138-1139` on main); the
  container-fill peel runs just before (`:1273`; `:1137`).
- P6 — The analyzer's pins are its `--self-test` cases
  (`self_test`, `:2257` at `75b43f405`; `:2125` on main), and CI runs
  that self-test as a step of the check/lint job (commit `c6d0155ba`,
  "#2176"). A failing self-test fails CI. Today's pin count: 99, all
  passing on `75b43f405`.
- P7 — Swatch-row pixel signature (measured on
  `labels-form-open-light-1.0-1000` at `75b43f405`, padded line box
  (334,474) 324x36): box content 9180/11664 px (79%); nine 32x32 chips
  of distinct colours, each ~880 flat px; local bg = panel surface
  (238,240,242) sampled from the 2484 noncontent px; extreme tail =
  880 px, ONE unique colour, forming a 30x30 block at bbox fill 0.98.
  Same shape at (334,510) and (334,546).
- P8 — Corpus-wide calibration set (measured over ALL 2312 Q1 lines
  `_eval_q1_line` evaluates at `75b43f405`, --geometry; re-measured
  unchanged on the landed base `534ef4988` at stage-3 review,
  2026-12-23): among flat tails (top-colour share >= 0.9, <= 2 unique
  tail colours), n=1145. At the guard's relevant scale the separation
  is unambiguous: among flat-tail blocks at min-side >= 24 logical,
  every text line's top-colour block fills <= 0.28 and the six
  swatch-chip rows fill 0.98 (30x30 logical, tail share 1.00 — three
  rows on each of the two labels-form goldens; the dark golden's rows
  measure compliant and emit no finding either way); the six chips are
  the only blocks passing all three guard conditions.
  **Stage-3 correction (2026-12-23):** the original prose claimed the
  bbox fill is "<= 0.32 for every text line" and that "the only blocks
  with fill >= 0.85 corpus-wide are the six swatch-chip records"; both
  are false at fill-only scope — the census instrumented over the
  exact `_eval_q1_line` seam finds 94 flat-tail blocks with fill
  >= 0.85, 88 of them stroke-scale 1-px stems at min-side 1.0 logical
  filling up to 1.00 (the population D2's condition (b) exists to
  exclude) and one non-chip block at min-side 11 filling 0.45. The
  boundary claim the constants rely on (text 0.28 vs chips 0.98 at
  min-side >= 24; exactly six full-boundary passers) holds as
  measured.
- P9 — The streak-cell signature (the row that must survive):
  `habit-history-1.0-1000` (881,200) 37x37 — box content 369/1369 px
  (27%), ring fill (66,70,84) 216 px (59% of content, peeled into the
  background), digit strokes (65,86,132) 37 px; extreme tail 39 px,
  TWO unique colours, block 10x13 logical (min-side 10 < 24).
- P10 — PR #2268 state as of planning: OPEN, all 10 required checks
  green (`gh pr checks 2268`: Code Coverage, Code Quality & Linting,
  Foreign-target compile smoke, MCP Harness Smoke, MSRV, Security &
  License Audit, SonarCloud x2, Test Execution, codecov/patch — all
  pass), `mergeStateStatus` UNKNOWN (awaiting the user's merge; `main`
  is branch-protected).
- P11 — Decision 11 on #1912 (operator, 2026-12-22, issue comment):
  ship the panel pass as is; the three Q1 rows are classified FP in
  the evidence report §7; the sampler guard is #2209's dedicated pass.
  This chunk is that pass.
- P12 — Sibling boundaries (deliberately NOT this chunk, measured
  above): #2265 owns the T1 em estimator (the asc+desc inflation
  family; T1 findings are byte-identical through this chunk's guard);
  #2208 owns chip-scale solids inside modals (the habit-history
  streak-cell row is its first measured Q1 instance — commented there
  from this pass); #2281 (filed from this pass) owns the T1
  family-B chip-as-line rows (8 findings, fix-later), which a
  sampler-only guard cannot touch.

## 3. Decisions (each with its reason)

- D1 — **The guard lives in `_eval_q1_line`, the sampler — not in
  line discovery.** Reason: decision 11 names a "sampler guard ('ink
  must not be a chip fill')"; a discovery-stage exemption (dropping
  solid chips from glyph candidacy) would also silence the eight T1
  family-B rows and change the panel pass's discovered-candidate
  counts — a wider corpus delta than this chunk is scoped to prove,
  and it would pre-empt #2281's dedicated calibration. Sampler-only
  keeps the identity proof sharp: exactly the three Q1 rows move.
- D2 — **The predicate is the measured three-part signature**: the
  extreme tail is (a) >= 90% one colour, (b) whose content pixels form
  a block whose smaller bbox side is >= 24 logical px at the line's
  scale, (c) whose bbox fill is >= 0.85. Reason: the measured gap
  (P8) is unambiguous corpus-wide — chips at fill 0.98 vs text at
  <= 0.32 — and all three conditions are required together: (a) alone
  would fire on flat-colour text lines (1145 of them), (b) alone
  would fire on wide flat headings (50x27 at fill 0.28), (c) alone
  would fire on small solid blocks (every constructed Q1 fixture's
  rect-ink segments measure fill ~1.0 at 10x10). The streak-cell row
  fails (b) by a factor of 2.4 and (c) by a factor of 3.
- D3 — **The constants are recorded constants with their calibration
  evidence in the comment**, in the Q1 sampling block next to
  `Q1_LOCAL_NOISE_FLOOR` (`:230` at `75b43f405`), expressed in
  logical px (multiplied by the line's scale like every other Q1
  threshold). Reason: the calibrated-constants law (header comment,
  `scripts/layout_review.py:78-81`; docs/coding_guidelines.org §1) —
  evidence-commented, corpus-calibrated, never per-finding. Values:
  `SWATCH_TAIL_SHARE = 0.90`, `SWATCH_MIN_SIDE_LOGICAL = 24.0`,
  `SWATCH_BLOCK_FILL = 0.85` (the 0.98-vs-0.32 measured gap leaves
  generous margins on both sides; 24 logical sits below the chips'
  measured 30 and above the largest stroke-scale solid observed).
- D4 — **The guard returns None (no finding), not a peeled
  re-sample.** Reason: a chip row has no text pair to judge —
  re-sampling would manufacture a ratio for content the invariant
  does not govern (Q1 is the text contrast floor; the fill-vs-surface
  question belongs to NonText/graphical-object work that does not
  exist in this analyzer).
- D5 — **Two new self-test pins, exactly as quoted in §5** — one RED
  trap for the guard (the chip row: no finding may fire) and one
  bite-boundary anti-pin (the streak-cell shape: still exactly one
  fix-now finding). Reason: AGENTS.md §5 TDD (RED first, GREEN
  after); the anti-pin is the structural statement of "does not
  silence real text on a chip fill" — the habit-history class — at
  the lowest layer (the sampler itself), without duplicating a
  golden-level assertion (the corpus proof §7 covers that side).
- D6 — **Scope boundary: the T1 family-B chip-as-line rows stay.**
  Reason: different invariant, different detector, graded fix-later
  (advisory noise, not a false fix-now row); owned by #2281 (filed
  from this pass with the measured numbers). The chunk's identity
  proof requires every T1 class byte-identical.
- D7 — **Sequencing: strictly after PR #2268 merges.** Reason: the
  guard's seam (`panel_glyphs`-published masks and the shifted
  `_eval_q1_line`) exists only post-merge (P4: the findings do not
  exist on main; P10: the PR is green and awaiting the user). The
  dispatcher's own sequencing comment on #2209 (2026-12-22) already
  records this order; stage 2 re-verifies it as its first action
  rather than assuming it.

## 4. Allowed diff (the exact file set — nothing else)

One file, one behaviour:

```
scripts/layout_review.py
```

- Insert the three evidence-commented constants in the Q1 sampling
  constants block (after `Q1_LOCAL_NOISE_FLOOR`, `:230` at
  `75b43f405`).
- Insert the guard block inside `_eval_q1_line` between the extreme
  tail computation and the ink sampling (`:1274-1275` at `75b43f405`).
- Append the two pins + their two fixture builders at the end of
  `self_test`, before the summary `print()` (`:3383` at
  `75b43f405`), in the house pin style (constructed fixtures through
  `findings_of`, structural assertions only).

No other file changes: no goldens, no sidecars, no manifest, no CI
files, no docs. The reference implementation of both edits (measured,
prototype-verified end to end — the proof battery in §5-§7 ran against
exactly these hunks):

```python
# constants (after Q1_LOCAL_NOISE_FLOOR):
# Q1 swatch-fill guard (#2209): a grouped text line's extreme tail is
# glyph strokes — many antialiasing shades over small stroke boxes. When
# the tail instead resolves to one flat colour whose content pixels form
# a SOLID chip-scale block, the sampled "ink" is a coloured chip/swatch
# FILL carried inside the line box (the labels-form swatch rows), not
# text ink, and the measured pair is fill-vs-surface — a structural
# false positive this sampler must not report. Calibration (2026-12-23,
# 117-golden corpus at 534ef4988, 2312 Q1 lines evaluated): among
# flat-tail blocks at min-side >= 24 logical, text tops out at bbox
# fill 0.28 while the six swatch rows fill 0.98 — the only blocks that
# pass all three conditions below. Fill >= 0.85 alone is not
# swatch-shaped: 88 stroke-scale 1-px stems fill up to 1.00, which the
# min-side condition excludes.
SWATCH_TAIL_SHARE = 0.90
SWATCH_MIN_SIDE_LOGICAL = 24.0
SWATCH_BLOCK_FILL = 0.85
```

```python
# inside _eval_q1_line, after `extreme = content[...]` / before
# `ink = _modal_colour(extreme)`:
# Swatch-fill guard (#2209): the ink-as-sampled must not be a chip fill.
if extreme.size:
    tail_vals, tail_cnts = np.unique(extreme, axis=0, return_counts=True)
    top = int(np.argmax(tail_cnts))
    if tail_cnts[top] >= SWATCH_TAIL_SHARE * len(extreme):
        box_sel = np.all(box == tail_vals[top], axis=1) & boxmask
        idxs = np.flatnonzero(box_sel)
        if idxs.size:
            wbox = px1 - px0 + 1
            bx, by = idxs % wbox, idxs // wbox
            bw, bh = int(bx.max() - bx.min() + 1), int(by.max() - by.min() + 1)
            if (
                min(bw, bh) >= SWATCH_MIN_SIDE_LOGICAL * scale
                and idxs.size >= SWATCH_BLOCK_FILL * bw * bh
            ):
                return None  # a chip/swatch fill carries this line: no text pair to judge
```

Naming/style may be adjusted by stage 2; the predicate semantics may
not, without re-running the §5 calibration step and recording the new
evidence.

Stage-3 correction (2026-12-23): the constants comment above was
corrected at review to the measured census split (P8's correction
note below) — the landed script `bb109f4d1` carries exactly this
corrected text; the predicate and constants are unchanged.

## 5. Proof protocol (TDD: RED first, GREEN after, bite-proofs)

Stage 2 works TDD: the two pins land in `self_test` FIRST (commit or
working-tree state before the guard), the RED run is quoted, then the
guard lands and the GREEN run is quoted. Both quotes go into the
commit body.

The pins (exact text; fixtures in the house constructed-case style,
assertions structural only — no text assertions):

```python
    # --- Q1 swatch-fill guard (#2209) ---------------------------------------
    # A row of solid colour chips inside a light panel (the labels-form
    # swatch-row shape): the extreme tail is one chip's flat fill, not glyph
    # strokes, so no Q1 finding may fire — fill-vs-surface is not a text pair.
    swatch_row_inks = [
        (209, 157, 20), (42, 191, 178), (191, 123, 71), (28, 128, 120),
        (34, 78, 162), (105, 105, 105), (118, 49, 195), (179, 93, 28),
        (192, 47, 34),
    ]

    def q1_swatch_row_fixture() -> Image.Image:
        im = _canvas(400, 90, bg=(238, 240, 242))
        for k, c in enumerate(swatch_row_inks):
            x0 = 20 + k * 36
            _rect(im, x0, 20, x0 + 31, 51, color=c)
        return im

    fs = [f for f in findings_of(q1_swatch_row_fixture()) if f["invariant"] == "Q1"]
    check(
        "Q1 swatch chip row (labels-form shape) → no finding (ink is a fill, not text)",
        not fs,
    )
    # The guard's bite boundary: real text strokes ON a chip fill still fire
    # (the habit-history streak-cell shape — ring + digits; the container-fill
    # peel resolves the fill as the background). Removing the guard re-reddens
    # the pin above, never this one.
    def q1_ring_digits_fixture() -> Image.Image:
        panel, ring, ink = (23, 26, 35), (66, 70, 84), (65, 86, 132)
        im = _canvas(200, 120, bg=panel)
        for k in range(4):
            x0 = 20 + k * 44
            _rect(im, x0, 20, x0 + 32, 52, color=ring)
            _rect(im, x0 + 2, 22, x0 + 30, 50, color=panel)  # hollow interior
        _rect(im, 26, 32, 30, 43, color=ink)  # digit stem
        _rect(im, 33, 32, 42, 44, color=ink)  # digit block
        return im

    fs = [f for f in findings_of(q1_ring_digits_fixture()) if f["invariant"] == "Q1"]
    check(
        "Q1 text strokes on a chip fill (streak-cell shape) → still one fix-now finding",
        len(fs) == 1 and fs[0]["grade"] == "fix-now",
    )
```

**RED — planner-measured on this box** (Python 3.14.4, the pins added
to the unguarded `75b43f405` script; stage 2 must reproduce this run
and quote it):

```
$ python3 -B scripts/layout_review.py --self-test; echo "exit=$?"
self-test FAIL: Q1 swatch chip row (labels-form shape) → no finding (ink is a fill, not text)
self-test: 1 failure(s)
exit=1
```

(99 existing pins still pass in the RED run; the anti-pin passes in
both states by construction — measured.)

**GREEN — planner-measured, same box, the guard applied** (stage 2
must reproduce):

```
$ python3 -B scripts/layout_review.py --self-test; echo "exit=$?"
self-test PASS: Q1 swatch chip row (labels-form shape) → no finding (ink is a fill, not text)
self-test PASS: Q1 text strokes on a chip fill (streak-cell shape) → still one fix-now finding
self-test: all invariants pinned (compliant → clean, misaligned → finding)
exit=0
```

(101 pins total: the previous 99 plus these two; zero failures.)

**Bite-proofs** (which single revert re-reddens which pin):

- Reverting ONLY the guard block in `_eval_q1_line` re-reddens the
  swatch pin (measured: the RED run above IS that revert; the corpus
  rows re-appear too — §7's removed-set returns).
- The anti-pin (streak-cell shape) is green in both states (measured);
  it re-reddens only if the guard is WIDENED past its bite boundary —
  e.g. dropping both the `SWATCH_MIN_SIDE_LOGICAL` and
  `SWATCH_BLOCK_FILL` conditions so flat glyph-stroke tails (the
  streak cell's 10x13 block at fill 0.28) get suppressed. Either
  condition alone can be weakened past its measured margin without
  reddening it; both together do. That asymmetry is the trap the
  anti-pin exists to catch; stage 3 re-checks it explicitly.
- Corpus-level bite: reverting the guard re-adds exactly the three
  labels-form-open-light Q1 rows and nothing else (measured, §7).

**Calibration re-verification (stage 2, before finalising constants)**:
re-run the tail-block census on the then-current tree (the instrumented
wrapper over `_eval_q1_line`: for every evaluated line record tail
size, unique tail colours, top-colour share, and the top colour's
box-coordinate block bbox min-side (logical) + fill; §7's numbers are
the `75b43f405` baseline). If the separation gap moved (any flat-tail
text block reaching fill >= 0.85, or the chips' signature shifting),
STOP and report instead of silently adjusting constants.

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
- `python3 -B scripts/layout_review.py --self-test` — exit 0, 101
  passes (§5).
- The corpus oracle + identity battery (§7), both modes.
- The full workspace suite, the coverage trio, clippy, cargo deny:
  NOT this chunk's gates — no `.rs` byte changes, and CI runs them
  authoritatively on the PR. The dispatcher's own verification between
  stages stays available per docs/agent_dispatch.org §3.
- SonarCloud duplication gate: NOT APPLICABLE to this chunk — the gate
  analyses `.rs` only (AGENT-RULES.md, "Only `.rs` is analysed") and
  this chunk stages no `.rs` bytes. Its replacement here is the
  `py_compile` gate + the self-test + the two-run byte-identity proof
  of §7. No `dupscan.py` run is required (staged diff has no new
  `.rs` lines).

## 7. Corpus proof (measured at 75b43f405; stage 2 re-proves on the landed main)

Command shape (both modes; `--out` under `/var/tmp`, never in the
tree):

```sh
python3 -B scripts/layout_review.py crates/taskboard-ui-slint/tests/goldens --geometry --out /var/tmp/findings-after.toml
python3 -B scripts/layout_review.py crates/taskboard-ui-slint/tests/goldens --out /var/tmp/findings-after-nogeo.toml
```

**Planner-measured delta (the prototype = the §4 reference
implementation, on the `75b43f405` tree):**

- `--geometry`: 3188 → 3185 findings; Q1 4 → 1. Removed: exactly the
  three `labels-form-open-light-1.0-1000` Q1 rows (§1.1's verbatim
  list). Added: 0. Every other invariant class byte-identical
  (class+grade counter delta: `{('Q1','fix-now'): (4, 1)}` and nothing
  else; a finding-by-finding identity diff over the full 3188-element
  list shows the three removals and no other change). The
  `habit-history-1.0-1000` streak-cell row survives byte-identical.
- Flag-less: same delta — removed 3, added 0, same three regions.
- Two runs byte-identical: `cmp` of two consecutive `--out` files —
  identical (measured on the prototype; stage 2 repeats it).
- Self-test with the pins: 99 → 101 passes, 0 failures (§5).

Stage 2's proof is the same battery executed on the post-merge main
with the landed guard; any delta beyond "three Q1 removals, nothing
else, both modes" is a STOP-and-report condition (it would mean the
landed panel pass differs from `75b43f405`).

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
surface delta are exempt" — the same exemption the #1912 and #2268
plans recorded for the same file). The observable change is confined
to the analyzer's findings output: three false fix-now rows disappear
from future advisory catalogue runs.

## 10. Merge class

**ON GREEN.** Same class as PR #2268 for the same reasons: offline
analyzer, no user-visible surface, no golden bytes, no CI wiring
change (the new pins ride the existing `--self-test` CI step from
`c6d0155ba`/#2176 — CI's check job executes them, which is exactly
the desired regression net; no workflow file is edited). Stage 3 ends
at PR-open; the dispatcher owns the CI watch, the `mergeStateStatus
CLEAN` verification, teardown, and the at-merge issue closures
(`Closes #2209`; #2281 and #2208 stay open — commented, not closed).

## 11. Boundaries — what this chunk is NOT (so nobody re-derives it)

- Not #2265 (T1 em estimator / asc+desc inflation): T1 findings are
  byte-identical through this chunk.
- Not #2208 (chip-scale solids inside modals): the habit-history
  streak-cell Q1 row must keep firing; this chunk adds the measured
  instance to #2208's evidence pool (commented 2026-12-23) instead of
  touching it.
- Not #2281 (T1 family-B chip-as-line rows): filed from this pass;
  a discovery-stage chip exemption belongs to it.
- Not #2206 (unscrimmed-canvas card-fill blindness, `needs-design`):
  the guard is canvas-agnostic and changes nothing about which
  surfaces the panel pass inspects.
- Not the token-level question the issue's tail names (do label
  colour tokens carry sub-floor TEXT on light panels?) — that stays
  token_tests territory.

**Ordering**: this chunk lands AFTER PR #2268 (hard gate — §3 D7) and
is order-independent relative to #2265/#2208/#2281 (disjoint seams;
whoever lands first re-runs the §5 calibration census on the newer
tree).

## 12. Stage-2 prompt (paste-ready)

```text
You are the stage-2 IMPLEMENTATION agent for chunk #2209 ("layout_review.py swatch-ink sampler guard", branch fix/layout-review-swatch-ink-sampler-2026-12-23) in the taskboard repo.

BINDING RULES (read first, in this order):
1. /var/tmp/tbdisp-verify/AGENT-RULES.md — the dispatcher's rules (law).
2. .artifacts/templates/stage-digests/implementer.md — your stage digest.
3. docs/agent_dispatch.org and AGENTS.md.
4. The stage-1 plan: .artifacts/plans/2026-12-23-layout-review-swatch-ink-sampler-plan.md (committed on your branch) — its §3 decisions, §4 allowed diff, §5 proof protocol and §7 corpus proof are binding; deviations need a recorded reason.
5. Issue #2209 WITH its comments: gh api repos/D4id4los/taskboard/issues/2209 and .../issues/2209/comments.

SEQUENCING GATE (your first action, before any work): PR #2268 (the #1912 panel pass) must have landed on origin/main. Verify: git fetch origin --prune, then git merge-base --is-ancestor 75b43f405 origin/main (or: git grep "def panel_glyphs" origin/main -- scripts/layout_review.py must match). If it has NOT landed: STOP and report — do not implement against a tree that lacks the seam.

THE CWD TRAP (binding): your shell resets its working directory on EVERY command — every command starts with: cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-layout-review-swatch-ink-sampler-2026-12-23 &&  — never read or measure code in /home/viktoria/src/taskboard (a main checkout whose local main is stale, and a DIFFERENT clone from this lane's). Check git rev-parse --abbrev-ref HEAD and git status --short before you touch anything. Your worktree and branch already exist (the stage-1 docs commit is landed on the branch; the lane's git common dir is /home/viktoria/nextcloud/viktoria/programming/taskboard/.git). If the worktree is missing, recreate it anchored to THIS lane family's primary checkout: git -C /home/viktoria/nextcloud/viktoria/programming/taskboard worktree add /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-layout-review-swatch-ink-sampler-2026-12-23 fix/layout-review-swatch-ink-sampler-2026-12-23 — never git worktree add <path> main. Then run scripts/worktree-doctor.sh from that same primary checkout first (nonzero exit = a resource floor is breached: STOP and report).

IMPLEMENTATION (TDD, exactly per the plan):
1. git rebase onto the fetched origin/main (the branch carries only the stage-1 docs commit; replay is clean — the rebase dance: git fetch origin --prune; git rebase origin/main; resolve nothing unless a real conflict appears). A replay skips the pre-commit hook (docs/agent_dispatch.org §2 #1796): after the rebase re-run the pre-commit-equivalent pair at the tip — scripts/memory-gate.sh --preflight cargo fmt --all -- --check — before working on.
2. RED: add the two pins + fixtures from plan §5 to self_test() EXACTLY as quoted, run python3 -B scripts/layout_review.py --self-test, and quote the failing output (expected: exactly one FAIL — the swatch pin; exit 1; the anti-pin and all 99 existing pins pass).
3. GREEN: add the constants and the guard from plan §4 (the reference implementation — semantics may not change; naming/style may), run the self-test again: exit 0, 101 passes. Quote both runs for the commit body.
4. Calibration re-verification (plan §5): re-run the instrumented tail-block census (plan §7 / planner baseline) on the landed tree. If any flat-tail text block reaches fill >= 0.85 or the chips' signature moved, STOP and report — do not silently adjust constants.
5. Corpus proof (plan §7): run the oracle in BOTH modes before (the pre-guard tree: git stash the guard hunk or use a scratch copy of the pre-guard script under /var/tmp, never in the tree) and after; prove: exactly three Q1 removals on labels-form-open-light-1.0-1000, zero additions, every other class byte-identical (a full-list identity diff), the habit-history row surviving byte-identical, and two consecutive runs byte-identical (cmp). Record the totals with the commit they were measured at.
6. Golden ledger (plan §8): git status --short must show only scripts/layout_review.py; git diff origin/main...HEAD -- crates/taskboard-ui-slint/tests/ must be empty.

GATES (Python-only chunk — no cargo beyond fmt and the hook):
- The pre-commit hook runs on your commit (a .py-only diff takes the docs-only clippy mode; this lane's target dir has never built so the clippy step skips per #2211). Never --no-verify.
- scripts/memory-gate.sh --preflight cargo fmt --all -- --check (preflight mode; compiles nothing).
- python3 -m py_compile scripts/layout_review.py — clean.
- python3 -B scripts/layout_review.py --self-test — exit 0, 101 passes.
- The §7 corpus battery, both modes.
- NOT your gates: the coverage trio (never locally — CI's Code Coverage job is the oracle), cargo clippy, cargo deny, nextest, the SonarCloud dupscan (it analyses .rs only; your replacement is py_compile + the self-test + the byte-identity proof).

LONG-COMMAND DISCIPLINE (binding, verbatim): a subagent is killed after ~600s without observable activity — any command expected over ~5 minutes runs backgrounded with short interleaved polls and useful work between polls; commit all landed work BEFORE any wait. When the gate lock is contended and no other useful work remains, never block: commit all landed work, report "gate deferred: lock held by <holder>", and end the stage. Every cargo invocation routes through scripts/memory-gate.sh (preflight mode for the fmt check). Before committing: grep MemAvailable /proc/meminfo must be >= 16000000 kB.

RULES THAT BIND THE CODE: no text assertions (the pins assert structure: no finding / exactly one fix-now finding); no per-finding tuning (the constants are corpus-calibrated, evidence-commented, logical px x scale); one behaviour, one test, lowest layer (the pins live in self_test, the analyzer's own pin harness — do not add golden-level or engine-level duplicates); scratch never lands (the instrumented census wrapper and the --out files live under /var/tmp); SPDX headers: scripts/ carry none today — do not add one to layout_review.py (match the file as it is); background hygiene: stop only background commands YOU started, by the task id or PID your own tool call returned — never kill by a command pattern (the dispatcher's tbdisp-* landing chains run on this box).

COMMIT: exactly one commit, fix(layout-review): silence the Q1 swatch-fill sampler FP (#2209), body = the RED and GREEN self-test quotes, the corpus before/after totals with the commit measured at, and the calibration census result. Amend later review fixes into it (no duplicate-subject fixups).

No push, no PR — shipping is stage 3's last task. Never push to or merge main.

BACKLOG (standing authorization): the moment you find out-of-scope work, search first (gh issue list --repo D4id4los/taskboard --search "<keywords>" --state all --limit 20) and comment on the existing issue or file a new backlog: issue with the FULL label set (queue backlog; category; priority; effort; scope — existing labels only). Report the numbers.

Report: per-gate results, the RED/GREEN quotes, the corpus identity proof (removed/added counts per mode), the calibration census outcome, any deviation from the plan and why.
```

## 13. Stage-3 prompt (paste-ready)

```text
You are the stage-3 REVIEW agent for chunk #2209 ("layout_review.py swatch-ink sampler guard", branch fix/layout-review-swatch-ink-sampler-2026-12-23).

BINDING RULES (read first, in this order):
1. /var/tmp/tbdisp-verify/AGENT-RULES.md — the dispatcher's rules (law).
2. .artifacts/templates/stage-digests/reviewer.md — your stage digest.
3. docs/agent_dispatch.org and AGENTS.md.
4. The stage-1 plan: .artifacts/plans/2026-12-23-layout-review-swatch-ink-sampler-plan.md — §5 proof protocol, §7 corpus proof, §8 golden ledger and §11 boundaries are your review checklist; the code-quality mandate below applies to you.
5. Issue #2209 WITH its comments.

THE CWD TRAP (binding): every command starts with: cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-layout-review-swatch-ink-sampler-2026-12-23 &&  — never read or measure code in /home/viktoria/src/taskboard. Check git rev-parse --abbrev-ref HEAD and git status --short before you touch anything.

BEGIN BY REBASING ONTO MAIN: git fetch origin --prune; git rebase origin/main (drop already-merged duplicates if any; resolve only real conflicts); push --force-with-lease if the rebase rewrote history. A rebase replay skips the pre-commit hook (docs/agent_dispatch.org §2 #1796): re-run scripts/memory-gate.sh --preflight cargo fmt --all -- --check and python3 -B scripts/layout_review.py --self-test at the rewritten tip before reviewing.

REVIEW the full branch diff versus the post-rebase base (git diff origin/main...HEAD) against the plan's acceptance criteria:
1. Diff shape: EXACTLY scripts/layout_review.py — three constants in the Q1 block, one guard block in _eval_q1_line, two pins + fixtures at the end of self_test. Any other path is a finding. git diff origin/main...HEAD -- crates/taskboard-ui-slint/tests/ must be empty (golden ledger, plan §8).
2. The pins must not have been weakened: the swatch pin asserts the chip row produces NO Q1 finding; the anti-pin asserts the streak-cell shape still produces exactly one fix-now finding. Their labels and fixtures match plan §5 verbatim (modulo recorded, reasoned adjustments).
3. The guard sits inside _eval_q1_line after the extreme-tail computation and before the ink sampling; the predicate is the three-part measured signature (tail share >= 0.90, solid block min-side >= 24 logical x scale, block fill >= 0.85); the constants are evidence-commented with the corpus census (the calibrated-constants law: no per-finding magic numbers, no "current behaviour" pins).
4. Re-run the §7 corpus battery yourself in BOTH modes: exactly three Q1 removals on labels-form-open-light-1.0-1000, zero additions, every other class byte-identical, the habit-history-1.0-1000 row surviving byte-identical, two consecutive runs byte-identical (cmp). Quote totals with the commit measured at. A delta beyond that is a BLOCKER: diagnose, do not re-baseline expectations.
5. The habit-history survival is the chunk's bite boundary — verify the anti-pin is present AND the corpus row survives; this is the invariant that could silently break if the guard were widened.
6. Single-revert bite-proofs hold: reverting the guard block re-reddens the swatch pin (plan §5 RED run); no single revert re-reddens the anti-pin except widening the guard past its bite boundary (plan §5).

CODE-QUALITY MANDATE (stage 3, every chunk): beyond functional review, evaluate (a) code quality: naming, comment discipline (comments state constraints, not narration), no dead code or speculative generality, test quality per AGENTS §5; (b) the Single Responsibility Principle: the guard stays inside the sampler's single job (it must not reach into discovery, grading, or reporting); (c) a single level of abstraction per function body: the guard block reads as one named operation over the sampled tail, not a mixed-level blob. Findings are fixed on the branch like any other finding.

GATES (Python-only chunk): the pre-commit hook (automatic), scripts/memory-gate.sh --preflight cargo fmt --all -- --check, python3 -m py_compile scripts/layout_review.py, python3 -B scripts/layout_review.py --self-test (exit 0, 101 passes), the §7 corpus battery both modes. NOT yours: the coverage trio, cargo mutants (never — mutations only in dedicated mutation work, operator ruling 2026-12-16), nextest, the dupscan (.rs-only; replaced by py_compile + self-test + byte-identity per plan §6).

Fix every finding on the branch by amending the single fix(layout-review) commit (no duplicate-subject fixups; every commit lands on main verbatim and must stand alone).

SHIP (your scope ends at PR-open): push the branch (git push --force-with-lease origin fix/layout-review-swatch-ink-sampler-2026-12-23), open the PR to main with gh: title fix(layout-review): silence the Q1 swatch-fill sampler FP (#2209); body Closes #2209 (the ONLY close-keyword line) plus related-not-closed: #2281 and #2208 (commented, untouched), #2265, #1912/#2268 (the landed predecessor). Do NOT watch CI — the dispatcher owns gh pr checks --watch, the mergeStateStatus CLEAN verification, teardown, and at-merge closures. main is branch-protected; never merge.

LONG-COMMAND DISCIPLINE (binding, verbatim): a subagent is killed after ~600s without observable activity — any command expected over ~5 minutes runs backgrounded with short interleaved polls and useful work between polls; commit all landed work BEFORE any wait. Gate-lock contention: never block — commit, report "gate deferred: lock held by <holder>", end the stage. Every cargo invocation routes through scripts/memory-gate.sh (preflight for the fmt check). Before committing: grep MemAvailable /proc/meminfo >= 16000000 kB.

BACKGROUND HYGIENE (binding): stop only background commands YOU started, by the task id or PID your own tool call returned; never kill by a command pattern — the dispatcher's tbdisp-* landing chains and other agents' commands run on this box.

BACKLOG (standing authorization): out-of-scope findings become backlog: issues (search first; full label set at filing; existing labels only). Report the numbers.

Teardown is the DISPATCHER's, not yours — do not remove the worktree.

Report: verdict, findings (functional + mandate), what you fixed, PR URL, and the re-run evidence (self-test counts, corpus identity numbers per mode).
```

## 14. Mutation hand-off note (a note only — no stage-2/3 duty)

For a future dedicated mutation-testing chunk (never stage 2/3;
operator ruling 2026-12-16): the natural targets are the guard's three
conditions in `_eval_q1_line` and the three constants — each
`SWATCH_*` reference and each comparison (`>=` boundaries, the
`min(bw, bh)` selection, the `& boxmask` intersection) is a candidate.
Expected killers: the swatch pin kills constant and boundary mutants
that weaken the guard; the anti-pin plus the corpus identity battery
kill widening mutants (dropping a condition would fire on the
streak-cell shape or on the corpus's flat-tail text lines — the
identity diff in §7 would catch the corpus-level widening, though a
run-per-mutant corpus comparison is expensive; the self-test pins are
the cheap killers). Scoped spelling per docs/testing_strategy.org §13
(#1739): pair `--file scripts/layout_review.py` with an unanchored
`--re 'swatch|SWATCH'`, via `scripts/mutants-gate.sh`. Constant-value
mutants among the three `SWATCH_*` literals may survive as
equivalent-within-margin — accept-list territory for that chunk's own
triage.

## 15. Needs a ruling

Nothing needs a ruling: every decision above either follows a recorded
one (decision 11's sampler-guard scoping, the dispatcher's recorded
#2209 sequencing, #2208's recorded predicate direction, #2265's
recorded ownership) or is an implementation detail governed by the
calibrated-constants law with corpus-measured evidence, and the merge
class (ON GREEN) matches the predecessor PR's recorded class.

This chunk changes nothing a user of the app can see: it edits an
advisory offline analysis script; the only observable difference is
three false fix-now rows disappearing from the analyzer's findings
output and no golden, sidecar, product, or CI-policy byte moving.

## Completion bookkeeping

- At merge, the dispatcher closes #2209 (`Closes #2209` in the PR
  body — the only close-keyword line) and repoints the branch-copy
  references on #2281 and the #2208 comment at main.
- Stays open, untouched: #2281 (T1 family-B chip-as-line — owns the
  eight remaining swatch T1 rows), #2208 (chip-scale solids; enriched
  with the habit-history Q1 instance), #2265 (em estimator), #2206
  (unscrimmed card-fill blindness, needs-design).
