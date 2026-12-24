# [Plan] The dim "task-1" digit — measured resolution (issue #2347) — Dispatch Plan & Agent Prompts

- **Date**: 2026-12-24
- **Kind**: dispatch plan — three-stage agent prompts (planning →
  implementation → review) for the **one chunk** that executes the
  operator's mockup ruling on the dim "task-1" digit: the resolution the
  measurement supports. No code in this commit.
- **Origin**: issue #2347 (with the ruling question comment this round
  posts on it); the #2310 calibrated-admission machinery (decision 25,
  option 2, recorded on #2310 comment `7997175979`; PR #2353 — landing);
  this round's stage-1 evidence:
  `.artifacts/reports/2026-12-24-dim-chip-digit-mockups-report.md` (root
  causes with `file:line`, the measured pairs, the 24-row classification)
  and its sheet
  `.artifacts/reports/2026-12-24-dim-chip-digit-mockups.html`; the
  operator's ruling on that sheet's Q1–Q3 (recorded on the issue — **the
  gate this plan dispatches behind**).
- **Status**: **PARTIALLY READY** — dispatchable the moment the operator
  rules on the sheet (the questions are posted on #2347; the recommended
  set is **D**). Until then nothing dispatches: a mockup is not
  acceptance. What is deliberately **not** dispatched here: the
  text-vs-shape classifier (#2326's design round — option C's sequencing
  gate), the NonText contrast invariant itself (#2326), and any palette
  re-tune beyond what the ruling names.

## 0. What stage 1 measured (the facts this plan stands on)

Full evidence in the mockups report; the load-bearing summary (measured at
`origin/main` @ `cd16b4d4e`, goldens and `scripts/layout_review.py`
byte-identical to the #2310 census base `8577da19a`):

1. **No muted token exists.** The flagged digit is one glyph of ONE text
   run — the Today page Tracked-today row title — on the app's primary
   ink: `crates/taskboard-ui-slint/ui/compositions/tracked-today.slint:96`
   (the row loop), `:108-114` (the title `RoleText`, no ink override →
   `crates/taskboard-ui-slint/ui/theme.slint:318`
   `text-color: Theme.text-primary`). The row's only deliberate
   de-emphasis is the mono **total**'s `text-secondary`
   (`tracked-today.slint:118`). The issue's "chip fill (47,49,55)" is an
   anti-aliasing fringe pixel — text-primary at 15.1% coverage over the
   dimmed page; no palette token has that value
   (`crates/taskboard-ui-slint/src/palette.rs`).
2. **Both goldens capture the Today row behind an open dialog's scrim**
   (`theme.slint:194`, J2 R-3, operator-owned tuning;
   `ui/widgets/modal-dialog-host.slint:213-216`). Perceived peak behind
   the scrim: digit 4.43:1, letters' stems 2.85–3.95:1, mono total
   2.77:1 — the scrim recedes everything behind the dialog by design and
   pins full ink at ≈4.45:1 dark / 4.48:1 light (computed). The same row
   undimmed (`today-1.0-1000.png`) renders full ink: **15.03:1** dark
   (measured); light token pair 12.63:1 (computed).
3. **The 2.90:1 is the analyzer's box-size-gated sampling.** The scrim
   recovery (`scripts/layout_review.py:1501`, applied `:1573`) fires for
   the same label's "task-" fragment (padded box 32×16 — the
   `#2327` container-scale peel guard at `:1462-1503` passes its bg peel,
   min side 16 ≥ `PEEL_FILL_MIN_SIDE_LOGICAL`×scale = 10 at `:326`) and
   reads it compliant at **14.74:1**. The digit's padded box is 8×15 —
   the peel is refused (min side 8 < 10), `bg` stays the fringe pixel
   (47,49,55), `max(bg)=55 > DARK_SCRIM_SURFACE_MAX=44` (`:374`) refuses
   the recovery, and the reported pair is mid-AA ink on AA fringe →
   **2.90:1** (`:1548`, `:1555`, `:1572`, `:1577`; Body floor at em
   15.71 < 20.0, `:233`). Through the same recovery the digit reads
   **≈14.2:1** (computed). Reproduced exactly through the analyzer's own
   functions on both goldens.
4. **The census premise reproduces on this lane**: the #2310 instrument
   (Appendix A of its plan; run from scratch, pointed at this lane's
   script and goldens) → `{"singles_judged": 1035, "singles_subfloor":
   24}`. Classification of the 24: **2 real text** (this issue's stems),
   **22 non-text affordances** (#2322's population — 6 plus-crosses, 3
   clipped chip slivers, 4 data dots, 4 chevrons, 5 icons), **0
   already-compliant** (0 sub-floor among the 288 band-admitted singles).
   No third real-text row exists anywhere in the corpus.
5. **Band interaction, measured**: zero of the 24 rows fall inside
   decision 25's admission band (19 by the fill band, our 2 stems by
   aspect 0.364 < 0.6, the 21×40 pill by aspect 0.525). Widening the
   aspect band to admit 0.364 necessarily admits the 0.525 non-text pill
   (fill 0.852 is in-band; min-side 13.3 < 24) — no aspect-only line
   separates this text from that shape; the separator is #2326's
   classifier.

## 1. UX journey law (addressed explicitly)

`docs/ux_planning.org`'s trigger rule covers plans that "add or change a
user-visible **capability** — any new verb, badge, view, or setting a
human can perceive or act on". The recommended ruling (option D) changes
**no capability and no pixel**: it edits `scripts/layout_review.py` (a
review instrument, not shipped presentation) and re-derives analyzer pins.
Even the ruled-out pixel options (A/B) would be the visual tuning of an
existing label on existing surfaces — the M2c option-switcher look-round
class, which goes through the mockup-sheet ruling, not a journey plan;
this is the same reading the #2322 round recorded (its plan §1). The
journey plans that own these surfaces — `2026-11-21-habit-family-ux-plan.md`
(HF3 US-7, the habit-history surface) and the Today tracked rows' plans —
are untouched: no verb, callback, `ActionId`, command variant, or
accessible label changes under any option. **No UX journey plan is
required or written**; the user-visible decision this round needs is
exactly the mockup ruling the 2026-12-04 operator ruling prescribes,
recorded on #2347 before this plan dispatches. Consequently
`scripts/ux-coverage.sh` has no origin plan to gate (`no UX plan in
origin` — stage 2 does not run it), and stage 3 carries the review hold
of §3.4 instead of the UX walkthrough mandate.

## 2. Chunks & ordering

| Chunk | Origin slice | Branch | Covers | UX coverage | Size |
|---|---|---|---|---|---|
| 1 | #2347 whole, under the operator's Q1–Q3 ruling | `fix/dim-chip-digit-contrast-2026-12-24-impl` (fresh; **never** this mockup branch) | the ruled resolution: under the recommended **D**, the analyzer small-box sampling fix + the re-derived debt pin + the census evidence; under a ruled pixel option, the token change + its golden consequences (§3.3) | `no UX plan in origin` | S (D) / M (B) |

**Dependency graph**: single chunk, gated only on the operator's ruling.
PR #2353 (#2310's admission, which owns `q1_task1_stem_currently_pins_skip`
and the band constants `Q1_SINGLE_*`) must land FIRST — the chunk edits the
landed machinery, not an open PR's tree; if it has not landed, the chunk
waits (the dispatcher holds the prompt). The analyzer-stack PRs
(#2308/#2313/#2317/#2318/#2321) are landed; #2327 landed as `8577da19a`.

**Dispatch mechanics** (verbatim obligations): one agent session per
prompt, in order (1.1 → 1.2 → 1.3). The chunk works in
`../taskboard-WT-fix-dim-chip-digit-contrast-2026-12-24-impl` next to the
project root, **branched off the then-current `main`** — never off this
mockup branch (this branch holds only the stage-1 artefacts and never
receives implementation; AGENTS §8's branch-reuse law applies: the impl
branch is a fresh name, and a resume round uses `<branch>-v2`). Create
worktrees with `git worktree add -b <branch> ../taskboard-WT-<branch>
<the fetched origin/main>` (explicit fetched start point, #1185 — never
`git worktree add <path> main`); run a **current** copy of
`scripts/worktree-doctor.sh` first (`git show origin/main:scripts/worktree-doctor.sh`
written to a temp path; `WORKTREE_DOCTOR_ROOT` anchored at the main
checkout — the main checkout's on-disk copy may be stale, #2286) — a
nonzero exit stops the chunk. Stage 3 removes the worktree as its final
handoff task.

**Shared execution model** (binding for every chunk):

**Long-command discipline** *(binding for every chunk, every stage —
added 2026-11-16 from the framework rollout; full law:
`docs/agent_dispatch.org`)*: a subagent is killed after ~600s without
observable activity, so long silent commands kill working agents.

1. *The coverage trio never runs inside a subagent*: a stage-2/stage-3
   agent's gate is the pre-commit hooks (automatic) plus
   `scripts/run-quality-gates.sh cargo nextest run --workspace`
   (flock-safe, ~4–6 min; background + poll with useful work between
   polls if needed). The dispatcher runs the full AGENTS §10 suite in
   its own session between stage 2's landing and stage 3's ship; CI's
   Code Coverage check runs it authoritatively on the PR.
2. *Stage 3's scope ends at PR-open*: the stage-3 agent rebases,
   reviews, fixes, pushes, opens the PR, and reports — it does NOT
   watch CI. The dispatcher owns `gh pr checks --watch`, the
   `mergeStateStatus CLEAN` verification, teardown, and at-merge issue
   closures.
3. *Any command a subagent expects to exceed ~5 minutes runs
   backgrounded* with short interleaved polls and useful work between
   polls — and the agent commits all landed work BEFORE any wait.
   *Flock deferral (#879)*: when the gate lock is contended and no
   other useful work remains, never block — commit all landed work,
   report "gate deferred: lock held by <holder>", and end the stage;
   the dispatcher runs the gate.
4. *Stage prompts restate this discipline verbatim* (an agent that
   must find it in another file will not carry it).
5. *Dispatcher stage-exit verification*: before dispatching stage N+1,
   the dispatcher verifies stage N's landed state in the worktree
   (commits present, tree clean, gate evidence re-runnable). A stalled
   or quota-cut stage is completed from its landed commits or resumed
   with a state-check message — never re-dispatched blind.
6. *Resource law (concurrency cap + memory gate)*: at most **3
   concurrent work-performing agents per box**, staggered ≥3 minutes
   apart (cold pre-commit build peaks must not align); the
   **dispatcher's full §10 suite counts as ONE slot toward the ≤3
   cap** (agents + suite runs ≤ 3 total; `run-quality-gates.sh`'s
   flock still serializes suites; the memory gate still guards every
   agent build) — the suite is the heaviest single slot on the box, so
   stagger it ≥3 minutes from any agent start like any other slot. The
   strict **zero-agent free window is reserved for when
   `memory-gate.sh --status` shows pressure** (MemAvailable below the
   floor). Bench/measurement worktrees live outside the
   `taskboard-WT-*` glob. Docs-only stages count toward the cap (their
   commits trigger hook builds). Any real build (>~1 min) and the
   pre-commit hook's clippy step route through
   `scripts/memory-gate.sh` (cross-worktree flock + `MemAvailable`
   floor, bounded wait, `--status`); the full §10 suite keeps
   `scripts/run-quality-gates.sh`. *Two-mode routing*: builds and the
   hook's clippy step route gated-hold; self-capped long runs route
   `memory-gate.sh --preflight` only; never hold the gate lock across
   a multi-hour run. Gate deferral follows item 3. *Mutations only in
   dedicated mutation work* (operator ruling 2026-12-16): stage-2 and
   stage-3 agents never run `cargo mutants` — mutation testing belongs
   to a dedicated mutation-testing chunk or mutation-issue work only
   (AGENTS.md §10). Evidence: the 2026-11-17 global OOM
   (`.artifacts/reports/2026-11-17-oom-incident-concurrency-learning-report.md`);
   full law: `docs/agent_dispatch.org` §2.

0. **Every stage, every agent**: out-of-scope findings become
   `backlog:` GitHub issues (or comments on existing ones) the moment
   they are discovered, without asking (AGENTS §7 standing
   authorization). "No push / no PR" governs git refs only — never
   issues. Known and already filed, do not re-file: #2347 itself,
   #2310, #2322, #2326, #2281.

## 3. Chunk 1 — the ruled resolution (`fix/dim-chip-digit-contrast-2026-12-24-impl`)

### 3.1 Covers

- The operator's recorded ruling on the sheet's Q1–Q3 (posted on
  #2347), executed exactly. Under the **recommended set (Q1a + Q2a, with
  Q3a's sequencing)** the covered work is:
  - `scripts/layout_review.py`: the small-box sampling fix so the
    sampler's own scrim recovery reaches fragments whose container-scale
    peel is refused (the #2347 class) — the seams are `_peel_container_fill`'s
    refusal path (`:1462-1503`), `_resolve_q1_scrim_rgb`'s band
    (`:1501-1521`), and/or the padded-box `bg` estimate (`:1548`); stage
    2 picks the minimal mechanism that satisfies §3.2's gates. The
    #2327 guard's recorded purpose MUST survive: a glyph's own bar core
    never peels (the #2322 report §1 RC3 bug class must not return).
  - The analyzer self-test suite (`layout_review.py --self-test`): the
    new pin(s) per §3.2's RED/GREEN contract, plus the re-derivation of
    any moved pin — named per AGENTS §5, with the no-weakening law
    applied (a debt pin whose debt is being PAID flips to a compliance
    assertion carrying the measured evidence, never deleted).
  - The corpus evidence: the forced census instrument re-run (scratch
    copy per the #2310 plan's Appendix A discipline) showing the two
    stems leave the sub-floor list (24 → 22) and every other recorded
    row unchanged; the corpus battery findings byte-identical (§3.2).
- **Explicit non-goals**: no `.slint`, no palette, no token, no golden
  change (under D); no admission-band change (`Q1_SINGLE_*` untouched —
  option C is #2326-sequenced per the recommended Q3a); no NonText
  invariant work (#2326's own round); no chip/row/pixel edit; no test
  weakened.

### 3.2 Acceptance (stage 3 reviews against this checklist)

1. **Premise re-verification first (with the STOP clause)**: at the tree
   stage 2 starts from, re-derive the before-baseline: (a) the corpus
   battery BOTH modes — `python3 -B scripts/layout_review.py
   crates/taskboard-ui-slint/tests/goldens --geometry` and the same
   without `--geometry` — quoting the finding totals with the commit
   they were measured at; (b) `python3 -B scripts/layout_review.py
   --self-test` (the #2310 expectation at its landing: all PASS, 0 FAIL
   — re-derive whatever the landed tree actually shows; never quote a
   stale number); (c) the forced census instrument (scratch copy, this
   tree's script) → the two stem rows' recorded pairs are the 2.90:1
   artefact pairs and totals are 1035/24. A moved premise: STOP and
   report — do not silently re-derive.
2. **RED**: the new self-test pin, named in the plan-of-record below,
   constructed from the MEASURED fixture (a scrimmed canvas whose
   corners carry the scrim; a page fill at the scrimmed-page value; an
   AA ramp matching the digit's measured columns; a 4×11 single-component
   stem whose padded box is 8×15) asserting the sampler reports the
   scrim-recovered COMPLIANT pair (≈14.2:1, no finding) — RED on the
   pre-change tree (it reports the artefact pair). The commit body
   quotes both runs.
3. **GREEN**: the pin passes after the fix; every OTHER self-test pin
   stays green (any moved pin re-derived with its cause named in the
   commit body — the no-weakening law; the #2310 debt pin
   `q1_task1_stem_currently_pins_skip` is expected to survive UNCHANGED
   in its assertion (the aspect band still skips the line) — if the
   landed shape makes that false, stage 2 re-derives it with the
   measured evidence and says so).
4. **Corpus gates**: the corpus battery findings output BYTE-IDENTICAL
   pre/post (both modes; the digit is not band-admitted, so no finding
   may appear or disappear); the forced census totals move exactly
   1035/24 → 1035/22 with the two stems' recorded pairs now the
   recovered values and every other row unchanged.
5. **Golden gates**: `git status --short` over
   `crates/taskboard-ui-slint/tests/goldens/` must be EMPTY (no PNG, no
   sidecar moves — the fix is analyzer-side only).
6. **Gate suite**: the pre-commit hooks green; the fast gate
   (`scripts/run-quality-gates.sh cargo nextest run --workspace`) green
   per the long-command discipline (an analyzer-script change cannot
   break Rust, but the suite is the chunk's standing gate).
7. **Diff shape**: the entire branch diff = the plan/report cherry-pick
   commits + the one `fix(layout-review): …` commit (script + its test
   pins + the commit body's RED/GREEN evidence). No scratch, no
   instrument copies in-tree.

### 3.3 The conditional appendix (only if the operator ruled a pixel option)

If the operator ruled **Q1b (option B)** instead: `Theme.text_primary`
raises in BOTH palettes (`crates/taskboard-ui-slint/src/palette.rs` —
the ruling names the values; the sheet's modelled near-white anchor is
`0xf8fafc` dark; the light twin keeps `text-primary ≥ 4.5:1` on every
ladder surface per `token_tests.rs` §9.1), the mirror-parity literals in
`ui/theme.slint:72-73` move in the SAME commit, and the golden
re-baseline rides that SAME commit (a split produces a red intermediate
commit under rebase merges): the sanctioned spelling is
`scripts/regen-atlas-goldens.sh <job>` — for the two named goldens
`capture_export_dialog_cell` and `capture_habit_history_cell`
(`crates/taskboard-ui-slint/tests/atlas/surfaces.rs:311,315`, Tier-S
cells) — and, since a primary-ink change moves text on EVERY atlas view,
the whole atlas job list, with each regenerated golden carrying a cause
row in the commit body. The journeys tier's protocol is whole-corpus
PNG-only re-recording (docs/testing_strategy.org §7). The PR is then
**HELD for the operator's render review** with the sheet as its review
sheet. If the operator ruled **Q2b/Q2c (option C, the band widening)**:
the band constants live on the LANDED #2310 machinery — the chunk edits
`Q1_SINGLE_ASPECT_MIN` with the #2326-sequencing caveat recorded on the
issue; the mis-classified pill row (`board-3.0-1000` (529,24)) and its
corpus-battery delta are named in the commit body and accepted only if
the operator's ruling explicitly took them.

### 3.4 Review hold

Under the recommended option D there is **no render delta** (the golden
gate above is empty by construction); the PR nevertheless ships only
after the operator's sheet ruling is recorded on #2347 (the dispatch
gate), and the PR body carries the sheet as the review artefact plus the
before/after census lines for the two stems. Under a ruled pixel option,
§3.3's hold applies in full.

**Prompt 1.1 (planning):** — already executed: this plan and its sheet +
companion report ARE the stage-1 deliverables, landed on
`fix/dim-chip-digit-contrast-2026-12-24` (commits recorded in §5). No
planning session re-runs.

**Prompt 1.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk 1 of the #2347 dispatch ("the dim task-1 digit — the ruled resolution", branch fix/dim-chip-digit-contrast-2026-12-24-impl) in the taskboard repo at /home/viktoria/src/taskboard.

THE LONG-COMMAND DISCIPLINE (binding, verbatim): a subagent is killed after ~600s without observable activity. (1) The coverage trio never runs inside a subagent — your gate is the pre-commit hooks plus scripts/run-quality-gates.sh cargo nextest run --workspace (flock-safe; background + poll with useful work between polls). (2) Your scope ends before the PR: you do not push; stage 3 ships. (3) Any command expected over ~5 minutes runs backgrounded with short interleaved polls, and you commit all landed work BEFORE any wait; when the gate lock is contended and no useful work remains, commit and report "gate deferred: lock held by <holder>". (4) Every cargo invocation routes through scripts/memory-gate.sh (never bare cargo); the full suite only as scripts/run-quality-gates.sh cargo nextest run --workspace; never the coverage trio; never cargo mutants (AGENTS.md §10 — mutations only in dedicated mutation work).

PRECONDITIONS (verify before starting; any failure: STOP and report):
1. PR #2353 (#2310's calibrated admission) is MERGED — `gh pr view 2353 --repo D4id4los/taskboard --json state` says MERGED, and the landed main carries the Q1_SINGLE_* constants (grep Q1_SINGLE_ASPECT_MIN scripts/layout_review.py). If not merged, STOP — the chunk edits the landed machinery, never an open PR's tree.
2. The operator's ruling on the #2347 mockup sheet (Q1-Q3) is recorded on the issue (`gh api repos/D4id4los/taskboard/issues/2347/comments`). If no ruling comment: STOP — a mockup is not acceptance. The recommended set is Q1a+Q2a (option D: the analyzer small-box sampling fix, no pixel change). Execute EXACTLY the ruled option; if the ruling is Q1b (option B) or Q2b/c (option C), follow the plan §3.3 conditional appendix to the letter and say so in your report.
3. The dispatcher's worktree/doctor rules: run a CURRENT copy of scripts/worktree-doctor.sh (git show origin/main:scripts/worktree-doctor.sh > /var/tmp/wd-2347.sh, run it with WORKTREE_DOCTOR_ROOT anchored at /home/viktoria/src/taskboard); nonzero exit = a resource floor is breached: STOP and report.

SETUP (the implementation branch is FRESH, never the mockup branch):
- git fetch origin --prune
- git worktree add -b fix/dim-chip-digit-contrast-2026-12-24-impl ../taskboard-WT-fix-dim-chip-digit-contrast-2026-12-24-impl origin/main   (explicit fetched start point; never `git worktree add <path> main`)
- cd ../taskboard-WT-fix-dim-chip-digit-contrast-2026-12-24-impl
- Cherry-pick the stage-1 artefact commits FIRST, in chronological order from the mockup branch fix/dim-chip-digit-contrast-2026-12-24: git cherry-pick <report-commit-sha> <plan-commit-sha>  (f3eb5689a is the sheet+report; the plan commit's sha is on the branch — `git log --oneline fix/dim-chip-digit-contrast-2026-12-24 -- .artifacts/plans/2026-12-24-dim-chip-digit-contrast-plan.md`). Cherry-pick replays skip the pre-commit hook (#1796): after the picks re-run the pre-commit-equivalent pair at the tip — scripts/memory-gate.sh --preflight cargo fmt --all -- --check, and (docs-only commits compile nothing; the first Rust commit later in this stage is gated by its own hook) — and note the re-verification in your report.

READ FIRST: AGENTS.md; the plan .artifacts/plans/2026-12-24-dim-chip-digit-contrast-plan.md (§3.1 Covers, §3.2 Acceptance, §3.3 conditional appendix if the ruling needs it) and the companion report .artifacts/reports/2026-12-24-dim-chip-digit-mockups-report.md (§1 root causes with file:line, §7 measurement method); the ruled option's evidence sections; scripts/layout_review.py at the named seams (:1462-1503 _peel_container_fill, :1501-1521 _resolve_q1_scrim_rgb, :1526-1595 _eval_q1_line, :1548 bg estimate, :1573 scrim resolve, constants :238/:250/:326/:374, the self-test suite self_test() ~:2616 and its pin fixtures).

THEN, IN ORDER (TDD; every claim carries a command + observed outcome):
1. PREMISE RE-VERIFICATION (STOP clause): at YOUR tree — (a) the corpus battery BOTH modes: python3 -B scripts/layout_review.py crates/taskboard-ui-slint/tests/goldens --geometry  (and the same without --geometry); quote the totals with the commit they were measured at; (b) python3 -B scripts/layout_review.py --self-test — quote PASS/FAIL counts; (c) the forced census instrument: copy the #2310 census instrument (its shape is pinned by the #2310 plan Appendix A; if /var/tmp/tbdisp-2310-rev/census2310-rev.py exists, copy it to YOUR OWN scratch /var/tmp/tbdisp-2347-impl/census.py and repoint its SCRIPT constant at a copy of YOUR tree's scripts/layout_review.py — never run it against another lane's script), run it against this tree's goldens, and confirm the two stem rows (export-dialog-1.0-1000 [54,353,4,11]; habit-history-1.0-1000 [54,343,4,11]) record the artefact pairs (117,119,125)/(47,49,55) → 2.904:1 and totals 1035/24. Any moved premise: STOP and report — do not silently re-derive.
2. RED: write the new self-test pin in layout_review.py's self-test suite, named q1_stem_small_box_scrim_recovery — a constructed fixture reproducing the MEASURED shape: canvas corners carrying the dark scrim over the background value; a page-fill region at the scrimmed-page value (14,16,22); a 4x11 single-component stem whose AA ramp matches the measured columns (edge (47,49,55)-class fringe, core (117,119,125)-class, peak (120,122,128)-class) with the stem straddling a pixel boundary (two columns ~55/45% coverage); padded box 8x15. Assert _eval_q1_line reports NO finding (the scrim-recovered pair ≈14.2:1 clears the Body floor). Run it: it MUST FAIL today (the sampler reports the sub-floor artefact pair). Quote the failing run.
3. GREEN: implement the minimal sampling fix at the named seams so the scrim recovery reaches fragments whose container-scale peel is refused, WITHOUT re-opening the #2327 bug class (a glyph's own bar core must still never peel — the #2322 report §1 RC3 regression; do NOT weaken the PEEL_FILL_MIN_SIDE_LOGICAL guard for container-scale fills). Hard acceptance gates (plan §3.2): the corpus battery findings output stays BYTE-IDENTICAL pre/post in BOTH modes (diff the captured outputs; the digit is not band-admitted — no finding may appear or disappear anywhere); the forced census totals move exactly 1035/24 -> 1035/22, the two stems' recorded pairs become the recovered compliant values, and every OTHER recorded row is unchanged; every other self-test pin stays green (any moved pin is re-derived with its cause named — never weakened; the #2310 debt pin q1_task1_stem_currently_pins_skip is expected to survive unchanged since the aspect band still skips the line — verify and say so).
4. Commit: ONE commit, fix(layout-review): <short-desc> (#2347), body = the RED run + the GREEN run + the corpus-battery byte-identity proof + the census before/after lines + which pins moved and why. The pre-commit hooks run as usual (never --no-verify). Before each commit: grep MemAvailable /proc/meminfo must be >= 16000000 kB (poll with a background until-loop; no foreground sleeps >= 25s).
5. GOLDEN GATE: git status --short over crates/taskboard-ui-slint/tests/goldens/ must be EMPTY. Under the recommended ruling no pixel changes exist; if the ruling was a pixel option, plan §3.3's conditional appendix governs instead (the golden re-baseline rides the SAME commit as the token change; the sanctioned spelling is scripts/regen-atlas-goldens.sh <job> — capture_export_dialog_cell / capture_habit_history_cell are the two named cells, a primary-ink change moves every atlas view's job; the PR is then HELD for the operator's render review).
6. GATE: scripts/run-quality-gates.sh cargo nextest run --workspace (background + poll; commit first). Green or the flock-deferral report.
7. NO push, NO PR — shipping is stage 3's task. Backlog duty: out-of-scope findings become backlog: issues (or comments on existing ones) immediately — search first with gh issue list --repo D4id4los/taskboard --search "<keywords>" --state all --limit 20; known and already filed, do not re-file: #2347, #2310, #2322, #2326, #2281. Report the numbers.

Report: the ruled option executed; per-gate results; the RED/GREEN evidence; the census before/after; the corpus-battery byte-identity proof; any deviation from the plan and why.
```

**Prompt 1.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk 1 of the #2347 dispatch (branch fix/dim-chip-digit-contrast-2026-12-24-impl).

THE LONG-COMMAND DISCIPLINE (binding, verbatim): a subagent is killed after ~600s without observable activity. (1) The coverage trio never runs inside a subagent — your gate is the pre-commit hooks plus scripts/run-quality-gates.sh cargo nextest run --workspace. (2) Your scope ENDS AT PR-OPEN: rebase, review, fix, push, open the PR, report — you do NOT watch CI; the dispatcher owns gh pr checks --watch, the mergeStateStatus CLEAN verification, teardown, and at-merge issue closures. (3) Long commands backgrounded with polls; commit all landed work before any wait; flock deferral over blocking. (4) Every cargo invocation routes through scripts/memory-gate.sh; the suite only as scripts/run-quality-gates.sh cargo nextest run --workspace; never the coverage trio; never cargo mutants.

1. Read AGENTS.md, the plan .artifacts/plans/2026-12-24-dim-chip-digit-contrast-plan.md (§3.2 Acceptance — your checklist), the companion report .artifacts/reports/2026-12-24-dim-chip-digit-mockups-report.md, and the ruled option recorded on #2347. The evidence block from stage 2's report is a claim, not proof: re-run what you doubt, by name.
2. Begin by rebasing onto main: git fetch origin --prune; git rebase origin/main (the rebase dance: drop already-merged duplicates, resolve only real conflicts; cherry-pick/rebase replays skip the pre-commit hook — re-run the pre-commit-equivalent pair at the rewritten tip: scripts/memory-gate.sh --preflight cargo fmt --all -- --check plus scripts/memory-gate.sh cargo clippy --workspace --all-targets -- -D warnings); push --force-with-lease if history was rewritten.
3. Review the full post-rebase branch diff against §3.2's checklist. Functional focus — this chunk's specific traps: (a) the #2327 regression class: the sampling fix must NOT let a glyph's own bar core peel (compare against the #2322 report §1 RC3 pair-forensics; run the crosses' today-1.0-1000 (966,86) case through the changed code if in doubt); (b) the corpus battery findings output must be BYTE-IDENTICAL pre/post in BOTH modes — re-run both modes yourself and diff against stage 2's captured pre-change baseline; (c) the census delta must be EXACTLY the two stems (24 -> 22, same totals line otherwise) — any other moved row is a finding; (d) no golden bytes moved (git diff --stat origin/main...HEAD -- crates/taskboard-ui-slint/tests/goldens/ is empty under the recommended ruling); (e) no test weakened: every moved pin carries its cause; the RED test is present and asserts the compliant outcome; (f) the diff shape: only the cherry-picked docs commits + the one fix(layout-review) commit; no scratch, no instrument copies in-tree; (g) the ruled option executed exactly — any silent scope drift toward another option is a BLOCKER.
4. Code-quality mandate (verbatim): beyond functional review, evaluate (a) code quality: naming, comment discipline (comments state constraints, not narration), idiomatic use of the approved stack, no dead code or speculative generality, test quality per AGENTS §5; (b) the Single Responsibility Principle: the crate-role boundaries of AGENTS §2 are the SRP line — a boundary violation is an SRP violation; (c) a single level of abstraction per function body: a function either orchestrates named operations or works in primitive data, never mixes. Findings are fixed on the branch like any other finding.
5. Re-run the fast gate yourself: scripts/run-quality-gates.sh cargo nextest run --workspace; any failure is a finding.
6. Fix every issue directly on the branch (amend/reword — no duplicate-subject fixups).
7. Ship: push the branch (git push --force-with-lease origin fix/dim-chip-digit-contrast-2026-12-24-impl), open the PR to main with gh: title matching the landed commit subject; body Closes #2347 ONLY IF the ruled option resolves it (under the recommended D it does — the analyzer reads the stem compliant and the debt pin carries the honest pair), plus related-not-closed: #2310 (the admission machinery — untouched), #2322 (the NonText population — untouched), #2326 (the text-vs-shape classifier — the sequencing gate for any band widening). Attach the sheet path and the before/after census lines for the two stems. The PR is HELD for the operator's review with the sheet as its review artefact (plan §3.4; under a ruled pixel option §3.3's render-review hold applies in full). Do NOT watch CI — the dispatcher owns the watch, merge-state verification, teardown, and at-merge closures. main is branch-protected; never merge.
8. Backlog duty: out-of-scope findings become backlog: issues (or comments) immediately — search first; known and already filed, do not re-file: #2347, #2310, #2322, #2326, #2281. Report the numbers.
9. Teardown: from the project root, git -C /home/viktoria/src/taskboard worktree remove --force ../taskboard-WT-fix-dim-chip-digit-contrast-2026-12-24-impl; confirm via git worktree list that the removed path was the intended one.

Report: verdict, findings (functional + mandate), what you fixed, PR URL, the green-checks handoff state, worktree-removed confirmation. Never merge; never touch main.
```

## 4. Needs a ruling

**This decision space includes a change something a user can see — option
B changes a colour on shipped surfaces (the app's primary text ink in
both palettes) — so the operator's pick is required before anything is
implemented; the recommended option D changes nothing a user can see
(the review script only).** The mockup sheet
(`.artifacts/reports/2026-12-24-dim-chip-digit-mockups.html`, questions
Q1–Q3 at its §4, posted on #2347) carries the numbered options:

- **Q1** — pixels: (a) no colour change (recommended — measured grounds:
  the row passes 15.03:1 undimmed; behind the dialog the scrim is the
  documented, operator-owned de-emphasis and holds full ink at ≈4.45:1);
  (b) raise the primary ink app-wide (option B — every text pixel in all
  117 goldens moves, the reported number still fails).
- **Q2** — the analyzer: (a) fix the small-fragment sampling so the
  tool's own scrim recovery reaches the digit (recommended, option D —
  the label reads compliant end to end; #2347 closes as
  measured-compliant); (b) widen the admission band so the tool emits
  the 2.90:1 as a finding (option C — **reverses part of decision 25**
  and imports the mis-classified 0.525-aspect non-text pill); (c) both;
  (d) neither — keep the recorded debt pin.
- **Q3** — sequencing: any band widening waits for #2326's
  text-vs-shape classifier (recommended); or widen now and accept the
  noise.

**Recommendation: Q1a + Q2a + Q3a (option D).** Grounds: the measured
root cause (report §1) — the flagged pair is a sampling artefact whose
"background" is an AA fringe pixel; the tool's own correction already
reads the same label's larger fragment compliant (14.74:1) and the
digit's corrected read is ≈14.2:1; no muted token exists (A is a no-op,
B chases the artefact through the whole corpus without moving the
number). **Goldens it regenerates: none** (analyzer-side only). Option B
would regenerate the full atlas corpus (the two named cells ride
`capture_export_dialog_cell` / `capture_habit_history_cell`, and a
primary-ink change moves every view's job) and hold the PR for the
operator's render review; option C regenerates none but reverses part of
decision 25 — recorded on #2310 comment `7997175979` — which is named as
such per the dispatcher rules.

## 5. Stage-1 record (landed artefacts)

| Artefact | Commit | Subject |
|---|---|---|
| Sheet + companion report | `f3eb5689a` | `docs(report): #2347 dim chip digit mockup sheet and companion report` |
| This plan | (this commit) | `docs(plan): #2347 dim chip digit contrast dispatch plan` |

Both on `fix/dim-chip-digit-contrast-2026-12-24` (cut from
`origin/main` @ `cd16b4d4e`). The implementation chunk cherry-picks both
onto the fresh impl branch (Prompt 1.2, SETUP step).

## 6. Completion bookkeeping

- **At-merge closures** (the dispatcher's): under the recommended D, PR
  body `Closes #2347`; #2310 stays closed-by-#2353; #2322 and #2326 stay
  open (named related, untouched). The #2310 plan's debt-pin note
  (§4.2's "filed as #2347, pinned as recorded debt") gets its resolution
  comment on #2347 (stage 2's report supplies the before/after census
  lines).
- **Deliberately not dispatched here**: #2326 (the NonText invariant +
  the text-vs-shape classifier — its own design round; the sequencing
  gate for any future band widening), #2322's remaining product work
  (its own ruling cycle), the scrim token's visual tuning (operator-owned
  per `theme.slint:182-194`, out of scope for a contrast fix).
- **What opens next**: if the operator rules Q2b/c, the #2326 design
  round gains a concrete acceptance row (the 0.525 pill must classify
  non-text before the band widens) — the plan's §0 fact 5 is the input.
