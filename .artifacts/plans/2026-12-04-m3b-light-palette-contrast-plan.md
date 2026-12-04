# M3b Light-Palette Q1 Contrast Debt — Stage 1 Plan (#1674, chunk M3b-2)

- **Date**: 2026-12-04
- **Kind**: Stage 1 implementation plan (planning only; Stage 2
  implements under the three-stage dispatch protocol)
- **Issue**: `#1674` (light-palette Q1 contrast debt — 52 sub-floor
  body-text findings the scrim-blend band used to waive; the
  scrim-aware sampler landed in PR #1669 via #1492)
- **Branch**: `test/ui-m3b-light-palette-contrast`
- **Worktree**: `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-ui-m3b-light-palette-contrast`
- **Base**: `origin/main` @ `d4ef403c`
- **UX journey plan**: **Not required** under AGENTS.md §7 /
  docs/ux_planning.org §1 — this chunk adds or changes no
  user-visible capability: no new verb, badge, view, or setting a
  human can perceive or act on. The deliverables are (i)
  analyzer-sampler corrections (testing infrastructure), (ii) pinned
  structural assertions of existing rendering, and (iii) — only in
  the ruled sub-step — re-tuning EXISTING text-token values (colour
  arithmetic on already-present text, never a new surface). The
  framework's trigger covers capability deltas; a contrast-remediation
  pass that changes no interaction and adds no affordance is the
  engine/internals-exempt class. (Precedent: the #1450/#1458
  contrast-pairs chunk landed as testing work; the #1415 token-test
  floor is a build-time gate, not a UX surface.) The operator still
  signs off on the token table itself (§2 step 3's gate) because the
  issue's triage names it "a palette decision … no dispatch until
  accepted" — that is an acceptance gate on this plan, not a UX
  journey plan.
- **Round map**: M3b design round, chunk **M3b-2** (contrast debt).
  Siblings: M3b-1 (#1254/#870), M3b-3 (#1446/#691). Independent of
  both (analyzer + theme files + token tests; no host/key-path
  overlap) — parallel dispatch is fine, but its golden re-baselines
  must not stack with M3b-3a's board migration in one PR.

## 0. Verified facts (exact `file:line` anchors and data, `origin/main` @ `d4ef403c`)

1. **The corpus data.** `.artifacts/reports/2026-11-25-layout-review-analyzer-findings.toml`
   holds exactly **52 Q1 `fix-now` findings**. Aggregated by this
   plan (all 52 metric lines parsed):
   - **17 light-golden findings** (the issue's real subject):
     `focus-overlay-light-1.0-1000` ×2, `today-light-1.0-1000` ×4,
     `task-view-light-1.0-1000` ×3, `settings-light-1.0-1000` ×4,
     `today-two-column-light-1.0-1600` ×4 — ratios 2.2:1–4.3:1;
     measured ink classes: (172,174,177) & (135,138,141) &
     (121,125,129) on white; (111,112,112) & (120,124,128) on
     (238,240,242); (152,156,166) on (247,248,248); (85,147,110)
     (a green — success/tone class) on white; (165,112,76) (an
     orange — warning/tone class) on white.
   - **35 dark-golden findings**: 26 are "scrim-recovered pair" rows
     with ink RGB (27,29,36) on background RGB (29,31,38) → **1.0:1**
     — the recovered ink is essentially the scrim's own colour
     (`Theme.scrim` base `0x1a1c22` ≈ (26,28,34)), i.e. the recovery
     transform likely recovered the SCRIM as ink on goldens whose
     dimming is NOT the known 50% blend (suspected sampler artifact,
     not palette debt); 6 are `settings-1.0-*` rows at 4.3:1 (ink
     (123,130,151) on (29,32,40)); 3 are muted-ink rows at 3.6:1
     (ink (121,125,142) on (35,39,52)); plus `icon-probe-3.0-392` at
     1.8:1 (recovered).
2. **The committed light palette PASSES the floors.**
   `crates/taskboard-ui-slint/src/palette.rs:100–115` (`Palette::LIGHT`):
   `text_primary 0x333333`, `text_secondary 0x5f6368`, `success
   0x1d6f3e`, `warning 0x7a5f00`, `danger 0xa03a32`, `overdue
   0x8a4416`, `sync_active 0x3a63a8` on `background 0xffffff` /
   `surface 0xf7f8f8` / `surface_raised 0xeef0f2`. WCAG ratios
   computed for this plan (the standard formula): text_primary
   11.06–12.63:1; **text_secondary 5.30–6.05:1**; **success
   5.41–6.18:1**; **warning 5.31–6.06:1**; danger 5.84–6.68:1;
   overdue 6.30–7.19:1; sync_active 5.21–5.95:1 — **every text
   token passes AA (≥ 4.5:1) on every surface**.
3. **Therefore the 17 light findings are NOT the palette table** —
   they are (hypothesis A) **alpha-derived text**: ink (172,174,177)
   ≈ `text_secondary` 0x5f6368=(95,99,104) at ~50% opacity on white
   (blend ≈ (175,177,180)); ink (111,112,112) ≈ `text_secondary` at
   ~90%; the green (85,147,110) ≈ `success 0x1d6f3e`=(29,111,62) at
   ~70–75% on white; the orange (165,112,76) ≈ `overdue 0x8a4416`/
   `warning`-class at partial alpha. The alpha application sites live
   in slint (`.with_alpha()`/opacity modifiers) or in derived-role
   code — **attribution UNVERIFIED**; Stage 2 pins each finding's
   rendering site (golden region → composition → token expression)
   before any value moves. Hypothesis B (measurement artifact: the
   glyph sampler reading anti-aliased edges on small/light text)
   must be excluded FIRST per finding class (the analyzer's
   threshold string names the method; a controlled probe golden with
   a known token settles which hypothesis holds per class).
4. **The build-time contrast machinery exists.**
   `crates/taskboard-ui-slint/src/token_tests.rs` (the §9.1
   contrast-pair completeness law: every colour token needs a
   contrast pair or a recorded exemption — `:665+`; the ramp
   distinctness guard `:466–472`; `contrast_ratio` from
   `presentation.rs`). Any palette/derived-token change re-runs this
   gate (theme.slint:37–41 names it: "tuning palette values re-runs
   it").
5. **The analyzer and its grading rules.**
   `scripts/layout_review.py` (advisory-first — no CI wiring); the
   report's recorded rubric: Q1 sub-floor = fix-now, binary, no
   fix-later band (`.artifacts/reports/2026-11-25-layout-review-analyzer-findings.md`,
   the Q1 rubric line); the scrim-recovery transform and its
   predicate landed in #1492. The findings toml is the source of
   truth; the md is generated (`--emit-md`).
6. **The goldens at stake** (the light corpus + the dark rows if the
   sampler changes): `board-light-*`, `focus-overlay-light-1.0-1000`,
   `review-empty-light-1.0-1000`, `settings-light-1.0-1000`,
   `task-view-light-1.0-1000`, `today-light-1.0-1000`,
   `today-two-column-light-1.0-1600` under
   `crates/taskboard-ui-slint/tests/goldens/`; the golden harness
   regenerates with an explicit review-the-diff gate
   (`tests/journeys/golden_visuals.rs:95` "goldens regenerated —
   review the PNG diff before landing").
7. **The inventories touched**: `ui_purity_inventory.rs` (only if a
   fix moves colour computation into slint — it must NOT; the purity
   gate asserts adapter-side colour math), `severing_census.rs` (no
   layout change — assert unchanged),
   `widget_policy_inventory.rs`/`view_mount_inventory.rs`/
   `seam_inventory.rs`/`modal_dismiss_reachability.rs`/
   `focus_coverage.rs` — **no-delta expected** (byte-identical
   baseline check).

**UNVERIFIED (Stage 2 pins first):**

- U-1: per-finding-class attribution (hypothesis A alpha site vs
  hypothesis B sampler artifact) for all 17 light rows + the 6
  settings dark rows.
- U-2: the 26 scrim-recovered 1.0:1 rows' provenance (which golden
  regions, which dimming layer — the recovery predicate's blind
  spot) — decides whether the sampler gains a guard or the rows are
  real (real would mean genuinely invisible text — a serious find).
- U-3: exact re-baseline set after any accepted token/alpha change
  (the golden harness lists it).

## 1. Disposition

**INTERNAL / NO UX DECISION — implementation plan only** (see the
plan header's reasoning under AGENTS.md §7's wording), with ONE
acceptance gate: the §2 step-3 token table needs the operator's
sign-off before its sub-step dispatches (the issue's own triage
rule). Ruling-adjacent questions are recorded as §2's decision
points with recommendations, not as a separate UX plan.

**RULED (operator, 2026-12-04) — unchanged; attribution may
proceed.** The per-class remediation table still comes to the
operator for sign-off after attribution (stage 2b stays gated
exactly as written); the attribution stage (§2 step 1, with 2a if
U-2 confirms) is dispatchable now. Disposition status:
**attribution dispatchable; remediation gated on table sign-off**.

## 2. Stages (three-stage dispatch, TDD at the lowest layer)

1. **TDD step 1 — attribution (U-1/U-2), no production change**:
   re-run the analyzer on the corpus (the report's run command) into
   a WORK-tree copy; for each finding class, build the minimal probe
   golden that renders the suspected token at the suspected alpha vs
   the same token opaque; record per-class provenance in a table
   appended to the chunk's report
   (`.artifacts/reports/2026-12-04-m3b-light-palette-contrast-report.md`).
   Deliverable: the attribution table + the sampler-provenance
   verdict.
2. **Stage 2a — sampler corrections (the artifact half)**: if U-2
   confirms recovered-ink≈scrim misfires, fix
   `scripts/layout_review.py`'s recovery predicate (guard: a
   recovered pair whose ink matches the scrim within tolerance is
   un-recoverable → report as un-gradeable, never as fix-now), plus
   `--self-test` fixture rows for the new verdict class; regenerate
   the findings toml/md (the committed source of truth) and the
   count line on #1674. Tests: the analyzer's self-test + a
   regression fixture per the misfire class. No UI change, no golden
   change (the analyzer reads goldens; it does not alter them).
3. **Stage 2b — the palette/alpha remediation (the REAL-text half,
   GATED)**: present the decision table to the operator (the gate):
   per attributed class —
   - the class's role (e.g. "secondary text at 50% alpha =
     disabled/placeholder rendering");
   - **decision point D-1**: remove the alpha (render a new derived
     OPAQUE token, e.g. a `text-disabled` palette entry whose value
     passes the floor) — RECOMMENDED (identity-preserving: the
     visual weight barely moves, the floor passes, the token
     machinery gains one honest entry, and the token tests' pair
     completeness law holds) — vs lift the base token (changes ALL
     uses of the token — broader visual churn than the debt needs)
     vs scope the floor for the class (the issue's alternative; a
     recorded-evidence waiver, weakest outcome);
   - **decision point D-2** (only if new derived tokens): the exact
     hex values per token with their computed ratios (Stage 2
     proposes ≥ 4.5:1 with ≥ 0.5 margin; the table ships in the
     chunk report for sign-off — the values themselves are
     Stage-2-computed, this plan does not invent hex blind);
   - the golden re-baseline set (U-3) with the cause per golden
     (every re-baselined PNG names its token/alpha cause in the PR
     body — the golden_visuals review gate's law).
   The token-test suite (fact 4) is the acceptance gate: the new
   tokens carry contrast pairs; the completeness law passes; the
   ramp distinctness guard passes.
4. **Stage 3 — re-run + close the loop**: regenerate the analyzer
   corpus; the fix-now count for the touched classes drops to zero
   (the floor law: "if the code got strictly better, would this test
   still pass" — the remediation must survive a full re-run, not a
   cherry-picked one); comment the before/after counts on #1674.
5. **Inventories**: `ui_purity_inventory.rs` — if D-1 lands derived
   tokens, the values live in `palette.rs` (adapter-side data), the
   slint side reads Theme — purity holds, assert unchanged;
   `severing_census.rs` — assert unchanged (no layout delta);
   the rest — assert unchanged. Any movement is a defect (this chunk
   must not move layout or seams).
6. **mutation-accepted.txt impact**: none expected (analyzer scripts
   are outside cargo-mutants' workspace targets; token values are
   data). Assert; a surprise survivor follows the lane law.
7. **Schema/wire/`StateCommand` impact: NONE** — no merge hold.
8. **Verification gates**: pre-commit hooks + flock-wrapped
   `scripts/run-quality-gates.sh cargo nextest run --workspace`
   (never the coverage trio in-subagent; the dispatcher owns the
   full §10 suite); the analyzer runs are plain python (no memory
   gate needed — not a cargo command; they must not write into the
   goldens tree un-invited: run with `--out` into
   `.artifacts/reports/` and diff).

## 3. Risks

- **Attribution may split the 17 light rows across MORE than one
  site** (placeholder text, disabled rows, tone-derived captions):
  the table handles it per class; the remediation is per class, and
  the operator gate sees the full table at once.
- **A real sub-floor dark finding may hide in the 26 recovered
  rows** (if even one is genuine invisible ink, that is a serious
  accessibility bug): the sampler fix must PRESERVE real findings —
  the guard classifies un-recoverable, and the corpus re-run must
  show any real row still reported (never silenced).
- **Golden churn**: stage 2b re-baselines only the light goldens the
  touched classes render in; stacking with M3b-3a's (expected-zero)
  board migration would muddy the diff review — the round map keeps
  them in separate PRs.
- **The issue's "52" is a moving number**: PR #1806 (open) and any
  merged surface work regenerate the corpus; the chunk re-runs the
  analyzer at stage start and records ITS counts, reconciling against
  #1674's comment thread (the committed toml at `d4ef403c` says 52;
  later merges may shift it).
