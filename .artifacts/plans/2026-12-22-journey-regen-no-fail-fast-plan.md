# [Plan] The journey regen's whole-corpus spelling completes in one run — Chunk #2182

- **Date**: 2026-12-22
- **Kind**: chunk plan — stage-1 planning for the #2182 chunk (branch
  `test/journey-regen-no-fail-fast-2026-12-22`): make the journey
  goldens' documented regen protocol actually complete in one run —
  `--no-fail-fast` on the whole-corpus spelling, the targeted per-test
  spelling promoted to the normative docs.
- **Origin** (normative): issue #2182 (the stranding hazard, the three
  candidate directions); the sibling #2171 atlas-tier plan
  (`test/golden-regen-guard-2026-12-22:.artifacts/plans/2026-12-22-golden-regen-guard-plan.md`
  — this chunk is the journeys tier's twin and keeps its vocabulary:
  premises P*, decisions D*, recipes R/G); `docs/testing_strategy.org`
  §7 Tier 3 (the golden law: regeneration is an explicit, reviewed
  step — never CI-blessed); `docs/agent_dispatch.org` §2/§5; AGENTS §5.
- **Status**: READY — every open question below carries a recorded
  decision; stage 2 implements §2's order (all items land as one
  standalone, green commit).
- **Sequencing**: none required (D4) — this chunk is dispatchable
  immediately; the held PRs #2180/#2177 share no colliding hunks with
  it. §5 records the one known trivial rebase point (the §7 insert
  abuts #2180's).
- **Class**: test-harness/docs only — a docs-only chunk by effect (one
  doc-comment block, one drift-law doc comment, one assert-message
  literal, one org paragraph; zero behaviour change). The dispatcher
  may own the suite run (§6 G3) or stage 2 runs it once via the
  wrapper's argument form; both spellings are given.

## 0. Premises (measured on this tree @ 118489b42, file:line)

All line numbers are planning-time. Stage 2 locates anchors by symbol,
not by line number (§5).

| # | Fact | Where |
|---|---|---|
| P1 | The journeys golden tier's module doc prescribes the whole-binary regen spelling `TASKBOARD_REGEN_GOLDENS=1 cargo nextest run -p taskboard-ui-slint --test journey_suites` — no `--no-fail-fast` | `crates/taskboard-ui-slint/tests/journeys/golden_visuals.rs:36-46` (the command at `:38-40`) |
| P2 | The regen gate: `regen_requested()` = `TASKBOARD_REGEN_GOLDENS` present and equal to `"1"`; read by every capture test at its top | `golden_visuals.rs:86-88` (fn), call sites throughout (e.g. `:290`, `:352`) |
| P3 | Every capture test ends with the designed marker failure — "a regen run can never pass" | `assert_regen_marker` at `golden_visuals.rs:90-97` (doc `:90-91`; the assert `:93-96`); the board matrix's inline twin `:343-346`. Measured: **27** `assert_regen_marker();` call sites + **27** inline `assert!(!regen, "goldens regenerated…")` sites = **54 marker-ending capture tests** of the module's **59** `#[test]`s (the 5 non-capture tests: the corpus re-encode `:221`, the manifest bijection `:246`, the kiosk-scale pin `:649`, the extent channel `:560`, the settings determinism pin `:2553` — none reads the env var) |
| P4 | The regen write path is surgical: `capture_golden`'s regen branch writes exactly ONE PNG (`path`) + one manifest upsert — every regen write lands inside the running test's own goldens (matrix tests write their own fixed cell sets: 6/6/6 matrix cells, 4 sweep cells, 2 breakpoint-variant cells) | `golden_visuals.rs:193-199` (`capture_golden`'s regen branch); matrix loops `:353-364`, `:502-513`, `:912-923`; sweep `:291-342`; breakpoint variants e.g. `:2086-2091` |
| P5 | The tier is PNG-only with NO date hazard: unchanged cells re-encode byte-identically ("A regen over unchanged pixels can never produce different bytes than committed"), pinned live by the corpus re-encode test | `golden_visuals.rs:211-220` (the doc; the sentence `:215-216`); the test `:221-244` |
| P6 | The shared golden manifest carries NO clock-derived bytes (grep `Utc\|now()\|Local\|date\|clock` over `golden_manifest.rs` → no matches; entries are name/fixture/state/scale/width/height); `record` upserts in place, order-preserving, lock-serialized | `tests/support/golden_manifest.rs` (grep, 2026-12-22); `record` `:205`; the lock doc `:9-15` |
| P7 | The encoder-drift law prescribes a **whole-corpus regen commit**: "a `png`/`flate2`/`miniz_oxide`/`fdeflate` version bump that moves the bytes … requires a whole-corpus regen commit (`TASKBOARD_REGEN_GOLDENS=1`, one drift source, reviewed as its own PNG diff)" — also flagless | `tests/support/golden_compare.rs:231-249` (the prescription `:244-249`); the journeys corpus test's failure message repeats it flagless: "run a whole-corpus regen (TASKBOARD_REGEN_GOLDENS=1) in its own commit" `golden_visuals.rs:232-238` |
| P8 | The drift messages inside `golden_compare::matches` name the env var flagless, but are SHARED by every PNG tier (atlas, probes, pixel probes, usability) — tier-owned docs, not these messages, own the spellings | `golden_compare.rs:203-206`, `:212-217`; consumers grep: `atlas/common.rs`, `probes/icon_probe_tests.rs`, `probe_pixel.rs`, `small_widget_probe_tests.rs`, `journeys/usability_components.rs` |
| P9 | Nextest's default fail-fast strands later tests, measured three times in-repo: (a) #2171's atlas unfiltered run — "35/63 tests were not run" (issue #2171 body, quoted in #2182); (b) the batch plan's stage-3 record 2026-12-20 — "the full-binary regen spelling … fails fast at the FIRST regen marker (every capture test ends by asserting `!regen`), cancelling the remaining tests, so a run never reaches cells that sort after the first marker"; (c) the #2146/#2177 lane commit — "the full-binary regen fails fast at the first marker and never reaches the habit cells" | (b) `.artifacts/plans/2026-12-20-golden-coverage-batch-plan.md:302-321` (point-in-time prose; never retro-edited); (c) `git log -1 1f544e49b` (commit body, measured 2026-12-21) |
| P10 | `.config/nextest.toml` sets NO fail-fast override (only the docker-tier test-group) — the default applies to every house run | `.config/nextest.toml:1-9` |
| P11 | The WORKING targeted spelling is real but lives only in `.artifacts` prose: "the SAME env var, gate, and binary with a TARGETED per-test filter, one run per new capture — e.g. `TASKBOARD_REGEN_GOLDENS=1 scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test journey_suites the_labels_form_open_light_golden_holds`"; chunks A/B used it, #2146 used it | `.artifacts/plans/2026-12-20-golden-coverage-batch-plan.md:305-321`; `.artifacts/plans/2026-12-02-batch3a1-pickers-create-schedule-plan.md:384` (an `-E` filtered variant) |
| P12 | A single journey capture test's regen is SAFE: writes only its own PNG(s) (P4), the manifest upsert is order-preserving and date-free (P6), no sidecars exist — the atlas date-bump hazard (#2171 P4, the chunk-C §1.1 law) does not exist in this tier | P4+P6 composed; the #2146 commit body's contrast (atlas: "that abandoned run's date-header churn on 59 uninvolved sidecars was restored to HEAD") |
| P13 | The merged binary: `journey_suites` declares 144 path-modules (`journey_suites.rs:64-65` makes `golden_visuals` a member); the batch plan records 963 tests at the 2026-12-02 split, plus later additions. The whole-corpus spelling runs them ALL; only the 54 capture tests fail under regen | `tests/journey_suites.rs`; `.artifacts/plans/2026-12-02-split-journeys-monolith-plan.md:125` |
| P14 | The icon-probe tier is per-site env reads with NO whole-binary spelling documented ("Regeneration is the explicit failing step (the goldens' protocol)") — no flagless command anywhere to fix | `tests/probes/icon_probe_tests.rs:259-264`, `:298-305` |
| P15 | `scripts/mutation-accepted.txt` carries no row for any path this chunk touches (grep per exact path: `golden_visuals.rs`, `golden_compare.rs`, `testing_strategy.org` → no match, exit 1 each) | measured 2026-12-22 |
| P16 | CI runs nextest pinned (0.9.148) and never sets `TASKBOARD_REGEN_GOLDENS`; the docs change is CI-invisible | sibling plan P11 (`.github/workflows/ci.yml:323`, `:420`), unchanged on this tree |
| P17 | The house's source-scan pins are content pins, not doc-text pins: `pin_guard.rs:36` include_str!s `Cargo.toml`; `atlas/catalogue.rs:196` include_str!s a probe SOURCE; `structural.rs:8` include_str!s inventory fixtures. No precedent of scanning a doc comment's prose | grep `include_str!` over `tests/`, 2026-12-22 |

## 1. Decisions (each with its recorded reason)

### D1 — The shape: candidate (i), docs-only — `--no-fail-fast` in the whole-corpus spelling + the targeted per-test spelling promoted to the normative homes. No wrapper, no harness change. Candidates (ii)/(iii) rejected.

**The two-spelling protocol (what the docs will say):**

- *Single-cell / single-surface churn* (a content change re-recorded
  for review): the **targeted per-test spelling** —
  `TASKBOARD_REGEN_GOLDENS=1 cargo nextest run -p taskboard-ui-slint
  --test journey_suites <capture-test-name>` (through the memory
  gate). Exactly one marker fires; fail-fast is irrelevant for a
  one-test run; the run is red by design and the PNG diff is the
  review artefact. Verified safe (P12): the run writes only the
  target test's own goldens, byte-identically for unchanged cells,
  with no date bytes anywhere (P5/P6) — unlike the atlas tier, a
  targeted journey regen cannot churn neighbours' files, so no
  one-cell-job pattern is owed here.
- *Whole-corpus encoder churn* (the corpus re-encode test red, P7):
  the **whole-corpus spelling with `--no-fail-fast`** —
  `TASKBOARD_REGEN_GOLDENS=1 cargo nextest run -p taskboard-ui-slint
  --test journey_suites --no-fail-fast`. All ~54 capture tests write
  their cells and fail at their markers; every other test in the
  binary passes; the run exits red (the protocol), the PNG diff is
  the commit's review artefact. The flag is what makes the documented
  protocol complete in one run: without it, nextest stops scheduling
  at the first marker and strands every capture test after it (P9,
  P10) — the #2182 hazard verbatim. *Any* regen run expected to reach
  more than one capture test carries the flag (a multi-test `-E`
  filter strands identically — the batch3a1 plan's `:384` variant
  included).
- After the regen commit, the standing verify is the **unfiltered
  compare-only run** (no env var): the corpus re-encode, manifest
  bijection and every capture comparison prove the corpus consistent
  (the batch plan's `:305-321` record already ends its protocol this
  way).

**Why docs-only is the smallest complete change (recorded reasons):**
the stranding is not a harness defect — every harness element behaves
as designed (the marker fails by design, P3; nextest's default is
documented behaviour, P9/P10; the write path is surgical, P4). The
defect is that the NORMATIVE docs prescribe a command that cannot do
what its own section says ("rewrites the PNGs" — all of them). The
one-token fix in the docs plus one promoted paragraph makes the
protocol true. No harness edit, no new file, no behaviour change;
CI is unaffected (P16).

**Why not candidate (ii), a `scripts/regen-journey-goldens.sh`
wrapper (rejected):**
1. The atlas wrapper's reason does not exist here: it exists to carry
   the #2171 companion contract var (`TASKBOARD_REGEN_JOB`) and to
   refuse nameless runs. The journeys protocol has no contract var —
   a wrapper would wrap one env var + one command.
2. The journeys protocol is TWO spellings with a per-case choice
   (targeted vs whole-corpus); a single script would need mode flags
   to encode the choice — more surface than the raw commands.
3. A new script is a third home documenting the spelling (module doc,
   §7, script header) — drift surface without a new guarantee; it
   must also pass CI's shellcheck glob.
4. Smallest-change law: the flag makes the documented protocol
   complete; ergonomics parity with the atlas tier is a possible
   later want, not a need (recorded in §10, not dispatched).

**Why not candidate (iii), leave as-is and document repeated-run
reality (rejected):** repeated unfiltered regen runs make
non-deterministic progress — each run re-records only the capture
tests that complete before the first marker, and nextest's scheduling
order across ~963 parallel tests is not a stable contract, so
"rerun until the diff stops growing" enshrines non-determinism in the
protocol and still cannot complete the corpus in one run. The
measured evidence (P9) records the failure class three times; a
protocol known-broken at documentation time should not be blessed as
tolerable.

**Type-driven / AGENTS-conformance notes:** no new code paths, so no
newtype questions; the assert-message edit is human-facing text with
no test asserting it (AGENTS §5 no-text-assertions untouched); the
docs' commands are spelled for humans to copy — which is exactly why
each spelled command must carry its complete, working form (the
#2171 root cause: agents copy commands from prose).

### D2 — The docs: the normative homes are updated so the flagless spelling cannot be rediscovered; `.artifacts/` prose is never retro-edited.

| Home | Change |
|---|---|
| `crates/taskboard-ui-slint/tests/journeys/golden_visuals.rs:36-46` | The module doc's "Regeneration" section: the whole-corpus spelling gains `--no-fail-fast`; a new paragraph states the targeted per-test spelling, the more-than-one-marker rule, the stranding reason (#2182), and the PNG-only/no-date safety (P5/P6). Exact text in §2 Edit 1 |
| `crates/taskboard-ui-slint/tests/journeys/golden_visuals.rs:232-238` | The corpus re-encode test's failure message — the protocol's own discoverable surface, copied verbatim by whoever hits the encoder-drift red — gains the flag inside its parenthetical: `(TASKBOARD_REGEN_GOLDENS=1 --no-fail-fast)`. Exact text in §2 Edit 2 |
| `crates/taskboard-ui-slint/tests/support/golden_compare.rs:231-249` | The encoder-drift law's doc comment: the whole-corpus prescription names `--no-fail-fast` "whenever the run reaches more than one regen marker" and points at `docs/testing_strategy.org` §7 for the tier spellings (the doc is shared by every PNG tier — the pointer keeps it tier-neutral, P8). Exact text in §2 Edit 3 |
| `docs/testing_strategy.org` §7 | One new paragraph after the Tier 3 bullet (before Tier 4): THE normative journey regen law — the two spellings, both red by design, the flag rule, the no-date-hazard safety, the compare-only verify. Exact text in §2 Edit 4 |
| `tests/journeys/golden_visuals.rs` (everything else), `tests/atlas/**`, `tests/probes/**`, `scripts/**`, `AGENTS.md`, `.config/nextest.toml` | DELIBERATELY untouched — the atlas spellings are the sibling #2171 chunk's scope; the icon-probe tier documents no command (P14); the nextest config needs no override (the flag belongs to the regen invocation, not the runner config: a config-level `fail-fast = false` would change scheduling semantics for EVERY ordinary red run — a failing dev run would keep scheduling and running the whole suite instead of stopping — while the flag-at-invocation spelling keeps ordinary runs fail-fast) |
| `.artifacts/plans/*.md`, `.artifacts/reports/*.md` | Point-in-time; never retro-edited. The batch plan's stage-3 note keeps its historical spellings (it is cited by the new docs as the first measurement) |

### D3 — Named tests: NONE — a docs-only change has no test, stated honestly, with the mechanical verification that exists instead.

- The house's source-scan pins are content pins (P17): manifest
  pins, probe-source pins, inventory fixtures — no doc-text scan
  exists, and adding one to assert the module doc's new prose would
  be a text assertion over the house's own documentation
  (disproportionate drift-gating for two doc comments; the
  drift-gate class the house reserves for multi-hand files like the
  digests and the mockup template).
- **No Rust test is added or changed.** The changed Rust text is one
  assert message literal + doc comments: no behaviour, no coverage
  delta. No existing test is weakened or removed.
- The mechanical verification the shape admits (§6): R1 proves the
  pinned runner accepts `--no-fail-fast`; R2 proves the flag composes
  on a real zero-test run (`--no-tests pass` behind a no-match
  filter — the planned `--no-run` pairing is rejected at parse level
  on cargo-nextest 0.9.148, #2183; zero env var, zero corpus touch).
  The protocol's
  end-to-end proof is the next encoder churn: the corpus re-encode
  test's red then forces the whole-corpus regen, and the docs either
  work or don't — recorded then, not simulated now.
- The No-quality-ceilings law is not triggered (nothing asserts
  success bounds); the no-pins-of-today's-behavior law is respected
  (the docs state desired semantics, not a pin of a limitation).

### D4 — Overlap verdict: NO sequencing constraint; the held PRs share no colliding hunks with this chunk.

Measured (`git diff --stat origin/main...<ref> --
crates/taskboard-ui-slint/tests/` and the full-file hunks, 2026-12-22):

- **#2180** (`test/golden-coverage-chunk-c-2026-12-22`, OPEN, held for
  render review): 11 files. Its `golden_visuals.rs` hunks are
  `@@ -2777,6 +2777,25 @@` and `@@ -2795,6 +2814,35 @@` (the #2098
  walk-subject pin around `stage_daily_series_on_first_task` /
  `state_first_task`) — this chunk's hunks are at `:36-46` and
  `:232-238`: **same file, ~2540 lines apart, no collision**. Its
  `legacy_walks.rs` (+34, hunk at `:303`) is untouched here. Its
  atlas files and new goldens/manifest rows are untouched here (zero
  golden bytes in this chunk).
- **#2180's `docs/testing_strategy.org` hunk** (`@@ -226,6 +226,14 @@`)
  inserts the "Walked subjects (#2098)" bullet between the Tier 3
  bullet's last line ("never CI-blessed.") and the Tier 4 bullet —
  **this chunk's §7 paragraph targets the same insertion point**: the
  two inserts abut. Whoever lands second rebases and keeps both (the
  atlas/journeys regen paragraphs become adjacent siblings under
  Tier 3) — a trivial keep-both resolution, recorded as the
  dispatcher note in §8. This is coordination, not a gate: neither
  chunk's correctness depends on the other's landing order.
- **#2177** (`fix/habit-scheduled-days-labels-2026-12-21`, OPEN,
  held): 5 files — four habit-edit golden files +
  `journeys/habit_surface_journeys.rs` (+38). **Zero files in common
  with this chunk** → no constraint, no interaction.

This chunk touches NO golden bytes (P5/P15) — rebasing over
#2177's re-baselined habit goldens or #2180's new goldens is
conflict-free by disjunction.

### D5 — Class facts

- Harness/docs only: no production file, no user-visible capability →
  **no UX journey plan owed**; `scripts/ux-coverage.sh` does not run
  (no UX plan exists for this chunk).
- Merge class: docs/test-harness-text only → **merges on green** (CI's
  required checks; no special lane; zero CI change, P16).
- Golden bytes: **zero** — no PNG, no sidecar, no manifest, no keymap
  snapshot changes; no `TASKBOARD_REGEN_GOLDENS=1` command runs in
  any stage of this chunk.
- `scripts/mutation-accepted.txt`: no rows for the three touched
  paths (P15); the file is untouched. Mutation testing stays out of
  stages 2/3 entirely (operator ruling 2026-12-16).
- CI impact: zero on every job — nothing executable changes except
  one assert message literal, compiled and lints via the pre-commit
  hook.
- Backlog issues: none owed at planning time — the finding IS the
  dispatched chunk; the wrapper-symmetry idea is a recorded rejection
  (§10), not out-of-scope work.

## 2. The change inventory (stage-2 order, one commit)

### Edit 1 — `golden_visuals.rs` module doc (`:36-46`, the "Regeneration" section)

Replace the section's first sentence and add the protocol paragraph.
Target text (stage 2 may adjust wrapping for rustfmt; wording
near-verbatim):

```text
//! # Regeneration — an explicit, reviewed step
//!
//! `TASKBOARD_REGEN_GOLDENS=1 cargo nextest run -p taskboard-ui-slint
//! --test journey_suites --no-fail-fast` rewrites the PNGs and *fails*
//! the run afterwards, so a regen run can never be mistaken for a
//! pass. A single surface re-records through the targeted per-test
//! spelling instead — the same env var with the capture test's name
//! as the filter — which reaches exactly one marker. The
//! `--no-fail-fast` flag is required on any run expected to reach
//! more than one capture test: nextest's default stops scheduling new
//! tests after the first marker failure, stranding every capture test
//! that sorts after it (#2182; first measured in the 2026-12-20
//! golden-coverage batch plan's stage-3 record). The tier is
//! PNG-only: unchanged cells re-encode byte-identically (the encoder
//! contract on `support::golden_compare::encode_png`) and the
//! manifest carries no clock-derived bytes, so a re-recording run
//! never churns neighbours' files. CI never sets the variable: it
//! compares only. The PR's PNG diff **is** the review artefact
//! (GitHub renders the images). Each regen also upserts the golden's
//! `tests/goldens/manifest.toml` entry (`support::golden_manifest`,
//! wave plan §4): the checked-in manifest is harness-generated, and
//! the `the_manifest_bijects_with_the_golden_corpus` test verifies it
//! against the committed file set.
```

### Edit 2 — `golden_visuals.rs` corpus re-encode message (`:232-238`)

Old: `moved; run a whole-corpus regen (TASKBOARD_REGEN_GOLDENS=1) \
                 in its own commit",`
New: `moved; run a whole-corpus regen (TASKBOARD_REGEN_GOLDENS=1 \
                 --no-fail-fast) in its own commit",`

### Edit 3 — `golden_compare.rs` drift-law doc (`:244-249`)

Old: `…requires a
**whole-corpus regen commit** (`TASKBOARD_REGEN_GOLDENS=1`, one
drift source, reviewed as its own PNG diff).`
New: `…requires a
**whole-corpus regen commit** (`TASKBOARD_REGEN_GOLDENS=1` in the
tier's documented whole-corpus spelling — `--no-fail-fast` whenever
the run reaches more than one regen marker;
`docs/testing_strategy.org` §7 — one drift source, reviewed as its
own PNG diff).`

The `matches` drift messages (`:203-206`, `:212-217`) stay unchanged:
they are shared by every PNG tier (P8) and name the env var, not a
tier's spelling.

### Edit 4 — `docs/testing_strategy.org` §7, one paragraph after the Tier 3 bullet (by symbol: after the bullet ending "Golden regeneration is an explicit, reviewed step — never CI-blessed.", before the Tier 4 bullet)

```text
*Journey golden regeneration (#2182).* The tier is PNG-only and its
manifest carries no clock-derived bytes, so re-recording is safe and
surgical — unchanged cells re-encode byte-identically (the encoder
contract). Two documented spellings, both expected to FAIL at the
regen marker (a regen run can never pass; the PR's PNG diff is the
review artefact): a single surface re-records through the targeted
per-test run — =TASKBOARD_REGEN_GOLDENS=1= with the capture test's
name as the filter (=cargo nextest run -p taskboard-ui-slint --test
journey_suites <capture-test>=, through the memory gate); the
whole-corpus re-encode commit (encoder-graph drift, the drift law on
=support::golden_compare::encode_png=) runs the full binary WITH
=--no-fail-fast=. Nextest's default stops scheduling new tests after
the first marker failure and strands every capture test after it, so
the flagless whole-binary spelling never completes in one run
(#2182); any regen expected to reach more than one capture test
carries the flag. An unfiltered compare-only run (no env var)
verifies the corpus green afterwards.
```

Order: Edits 1-3 (Rust text), then Edit 4 (org), then §6's recipes,
then the single commit (§7). `cargo fmt --all -- --check` before the
commit — the Edit 2 rewrap must be fmt-stable.

## 3. Named tests

None (D3 — the honest statement and the mechanical substitutes are
the decision). No existing test changes shape, is weakened, or is
deleted. The corpus assertions (byte-identity re-encode, manifest
bijection), the settle pins and every capture comparison are
untouched and must stay green in the suite run (§6 G3).

## 4. Docs the chunk updates

D2's table. `docs/testing_strategy.org` §7 is the normative home; the
harness module doc and the drift-law doc are the discoverable homes
(where commands get copied from — the #2171 root-cause class). The
new-capture workflow's spelling (targeted per-test) becomes citable
from §7 — future golden plans cite §7 instead of inlining commands.

## 5. Sequencing, rebase, and line-number drift

- **No dispatch gate** (D4). Stage 2 starts with the standard
  `git fetch origin --prune` + rebase onto the fetched `origin/main`
  (only this plan's docs commit precedes), and re-locates every
  anchor by symbol: the module doc's "Regeneration" section heading,
  the `re-encodes to different bytes` message, the drift law's
  `whole-corpus regen commit` sentence, the §7 bullet ending
  "never CI-blessed".
- If #2180 or #2171 (atlas sibling) has landed, the §7 region carries
  their inserted paragraphs/bullets — keep them; this chunk's
  paragraph joins them (the keep-both resolution, D4).
- All §0/§2 line numbers are planning-time (118489b42).

## 6. Recipes (exact commands + expected results)

All commands run from the worktree root
`/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-journey-regen-no-fail-fast-2026-12-22`
(the CWD trap: every shell starts there explicitly). Every cargo
invocation goes through `scripts/memory-gate.sh`. The dispatcher
pre-warms the branch target dir before stage 2
(`CARGO_TARGET_DIR=/var/tmp/taskboard-target/<branch-slug>
scripts/memory-gate.sh cargo nextest run --workspace --no-run`).

**R1 — the flag exists on the pinned runner (before the docs commit; instant, no build):**

```sh
scripts/memory-gate.sh cargo nextest run --help | grep -- '--no-fail-fast'
echo exit=$?
```

Expected: a help line (or lines) naming `--no-fail-fast` (record them
verbatim in the stage-2 report); exit=0. A missing flag = STOP and
report (the plan's premise would be false on the pinned runner).

**R2 — `--no-fail-fast` composes on the pinned runner (no tests executed, no env var, corpus untouched):**

```sh
scripts/memory-gate.sh cargo nextest run -p taskboard-domain --lib --no-fail-fast zzz_no_such_test_filter_matches_nothing --no-tests pass
echo exit=$?
```

Expected: the lib builds (warm dir: seconds-to-minutes), nextest
accepts `--no-fail-fast`, the no-match filter runs zero tests
(`0 tests run: 0 passed, … skipped`), exit=0. Measured correction
(#2183): the originally planned `--no-fail-fast --no-run` pairing is
rejected at parse level on cargo-nextest 0.9.148 (`error: the
argument '--no-fail-fast' cannot be used with '--no-run'`, exit 2, no
build) — a compose-check with the flag must reach a real zero-test
run instead; the cheap `taskboard-domain` lib stands in for the
journey binary.

**R3 — fmt + clippy (ride the pre-commit hook; run the check spelling first to settle the Edit-2 rewrap):**

```sh
scripts/memory-gate.sh cargo fmt --all -- --check
```

Expected: silent, exit=0.

**G3 — the suite (the only full run):**

```sh
scripts/run-quality-gates.sh cargo nextest run --workspace
```

Expected: green (background + polls; ~4-6 min warm; the argument
form — never the wrapper bare, #2086). Stage 2 runs it (a `.rs`
message literal changed); if the gate lock is contended with no
useful work remaining: commit landed work, report "gate deferred:
lock held by <holder>", end the stage — the dispatcher runs the gate
(the docs-only-chunk allowance).

**FORBIDDEN in this chunk (binding):** any `TASKBOARD_REGEN_GOLDENS=1`
command; `cargo mutants` (operator ruling 2026-12-16); `--no-verify`;
`git checkout -- <file>` over live work.

## 7. Commit plan

One branch, one PR. Each commit standalone and green (rebase-merge
hygiene):

1. **(stage 1, this commit)** `docs(plan): the journey regen's whole-corpus spelling completes in one run (#2182)` — this plan file.
2. **(stage 2)** `docs(ui-tests): the journey regen's whole-corpus spelling completes in one run (#2182)` — Edits 1-4 (D2), with an evidence body (R1's help line, R2's result, R3, G3's pass counts) and `Closes #2182`. Subject scope: `docs(ui-tests)` per the tree's exact precedent for this class — 213ec928ea "docs(ui-tests): correct stale no-geometry-API comments" touched `.rs` comments under `crates/taskboard-ui-slint/tests/journeys/` (the `docs(ui)` scope is used for .org-only changes, e.g. #2168; the brief's `docs(test)` scope does not occur on main) — the touched `.rs` text is comments + a message literal, no behaviour, so the docs type is truthful.

PR title: `docs(ui-tests): the journey regen's whole-corpus spelling completes in one run (#2182)`. The PR body summarizes the two-spelling protocol, the stranding evidence (P9's three measurements), and `Closes #2182`.

## 8. Stage prompts (paste-ready)

### Prompt 8.1 — stage 2 (implementation)

```text
You are the stage-2 IMPLEMENTATION agent for chunk #2182 ("the
journey regen's whole-corpus spelling completes in one run") in the
taskboard repo, branch test/journey-regen-no-fail-fast-2026-12-22,
worktree /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-journey-regen-no-fail-fast-2026-12-22.

THE CWD TRAP (binding): the shell resets its working directory between
calls. EVERY command starts with
cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-journey-regen-no-fail-fast-2026-12-22 && …
Never run git or cargo in /home/viktoria/src/taskboard (the main
checkout — its local main is stale; read origin/main).

LONG-COMMAND DISCIPLINE (binding): a subagent is killed after ~600s
without observable activity, so any command expected to exceed ~5
minutes runs backgrounded with short interleaved polls and useful work
between polls — and all landed work is committed BEFORE any wait. When
the gate lock is contended and no useful work remains: commit landed
work, report "gate deferred: lock held by <holder>", end the stage.

RESOURCE LAWS (binding):
- Every cargo invocation runs through scripts/memory-gate.sh <command>
  — no bare cargo, ever.
- The full suite ONLY as:
  scripts/run-quality-gates.sh cargo nextest run --workspace
  (the argument form — never the wrapper bare, #2086).
- Never run cargo mutants (operator ruling 2026-12-16). Never
  --no-verify on any commit. Never `git checkout -- <file>` over live
  work.
- NEVER a TASKBOARD_REGEN_GOLDENS=1 command — it writes committed
  goldens. Every recipe in the plan is compare-only, help-only, or
  --no-run.
- Disk floor: df --output=avail -BG / | tail -1 must stay >= 110 GiB.
- The dispatcher pre-warms the branch target dir before this stage
  (a first incremental build should be warm; if cold, proceed through
  the memory gate regardless).
- Flaky tests are never fixed: on one, comment the observation on
  issue #1888 and re-run once; a second failure goes to the report.

START: git fetch origin --prune; rebase the branch onto the fetched
origin/main (only the plan's docs commit precedes you). No other
sequencing gate (the plan's D4).

1. Read AGENTS.md, docs/testing_strategy.org §7, docs/agent_dispatch.org
   §2/§5, and the stage-1 plan
   .artifacts/plans/2026-12-22-journey-regen-no-fail-fast-plan.md —
   its §1 decisions, §2 edits, §6 recipes are binding. Line numbers in
   the plan are planning-time (118489b42): locate by symbol.
2. Land exactly the plan's four edits (§2): Edit 1 (the module doc's
   Regeneration section — the --no-fail-fast spelling + the targeted
   per-test paragraph), Edit 2 (the corpus re-encode message gains the
   flag), Edit 3 (the drift-law doc comment — tier-neutral pointer to
   §7), Edit 4 (the testing_strategy.org §7 paragraph after the Tier 3
   bullet, before Tier 4). Touch NOTHING else: no atlas files (the
   sibling #2171 chunk owns them), no probes files, no golden byte, no
   manifest, no .artifacts/plans|reports file, no AGENTS.md, no
   .config/nextest.toml, no scripts/.
3. Verify per §6: R1 (the flag parses on the pinned runner — record
   the help line verbatim), R2 (the documented command composes with
   --no-run, zero tests executed), R3 (fmt clean), G3 (the full suite
   green via run-quality-gates, background + polls). clippy rides the
   pre-commit hook.
4. Commit ONCE: docs(ui-tests): the journey regen's whole-corpus
   spelling completes in one run (#2182) — with an evidence body (R1's
   line, R2/R3/G3 results) and Closes #2182.
5. Backlog issues: open/comment on backlog: GitHub issues autonomously
   for any out-of-scope finding (AGENTS §7 standing authorization —
   search first; full uniform label set at filing: exactly one
   backlog; >=1 category; p1/p2/p3; effort:low|medium|high;
   scope:existing|new; existing labels only, never create one). "No
   push / no PR" governs git refs only — never issues.
6. No push, no PR — shipping is stage 3's last task. Never push to or
   merge main.

Report: per-recipe results (R1's recorded line, R2/R3/G3), any
deviation from the plan's target wording and why.
```

### Prompt 8.2 — stage 3 (review)

```text
You are the stage-3 REVIEW agent for chunk #2182 ("the journey regen's
whole-corpus spelling completes in one run"), branch
test/journey-regen-no-fail-fast-2026-12-22, worktree
/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-journey-regen-no-fail-fast-2026-12-22.

THE CWD TRAP (binding): the shell resets its working directory between
calls. EVERY command starts with
cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-journey-regen-no-fail-fast-2026-12-22 && …
Never run git or cargo in /home/viktoria/src/taskboard (the main
checkout — its local main is stale; read origin/main).

LONG-COMMAND DISCIPLINE (binding): background anything expected to
exceed ~5 minutes with short interleaved polls; commit landed work
before any wait; on a contended gate lock with no useful work left,
report "gate deferred: lock held by <holder>" and end the stage.

RESOURCE LAWS (binding): every cargo invocation through
scripts/memory-gate.sh; the full suite ONLY as
scripts/run-quality-gates.sh cargo nextest run --workspace; never
cargo mutants; never --no-verify; NEVER a TASKBOARD_REGEN_GOLDENS=1
command against the committed corpus (the protocol's live exercise is
the next encoder churn, not this chunk); disk floor 110 GiB; flaky
tests are never fixed — comment on #1888, re-run once.

YOUR SCOPE ENDS AT PR-OPEN: begin by rebasing onto main (git fetch
origin --prune; rebase the branch onto origin/main; keep-both if the
§7 region gained sibling paragraphs from #2180/#2171; push
--force-with-lease if history rewrote). Do NOT watch CI, do NOT merge,
do NOT remove the worktree — the dispatcher owns checks-watching,
merge-state, teardown, and at-merge issue closures.

1. Read AGENTS.md, docs/testing_strategy.org §7, the stage-1 plan
   (.artifacts/plans/2026-12-22-journey-regen-no-fail-fast-plan.md),
   then review the full branch diff vs the post-rebase base.
2. Functional focus (this chunk's specific traps):
   - The diff is EXACTLY the plan's four edits (§2) and nothing else:
     golden_visuals.rs module doc + corpus-test message,
     golden_compare.rs drift-law doc comment, testing_strategy.org §7
     paragraph. Zero golden bytes, zero manifest bytes, zero keymap
     snapshots, no .artifacts/plans|reports retro-edits, no atlas or
     probes files, scripts/mutation-accepted.txt untouched.
   - Every spelled command in the new docs is COMPLETE and WORKING:
     the whole-corpus spelling carries --no-fail-fast; the targeted
     spelling names the capture test as the filter; both route the
     reader through the memory-gate law only by reference (the docs
     spell cargo commands, the AGENTS §10 gate law governs how agents
     run them — do not "fix" the docs by inlining scripts/memory-gate.sh
     into the rustdoc lines unless the surrounding house docs do).
   - The §7 paragraph says what the code does: the marker red, the
     PNG-only/no-date safety (golden_visuals.rs:211-220,
     golden_manifest.rs's date-free entries), the compare-only verify.
   - The drift-law doc comment stays tier-neutral (shared by every
     PNG tier — the matches() messages untouched).
   - No Rust behaviour changed: the only non-comment .rs text is the
     assert message literal (no test asserts it — AGENTS §5 holds).
3. Code-quality mandate (this chunk): (a) docs quality — the new
   prose states constraints and protocol, not narration; wording
   matches the sibling atlas plan's vocabulary (the twin chunk);
   (b) SRP — the change stays inside the journey golden docs + one
   shared-doc pointer; no crate-boundary crossing. Findings are fixed
   on the branch (amend/reword — no duplicate-subject fixups).
4. Re-run the recipes yourself: §6 R1, R2, G3 (the plan's recipes are
   binding; R3 rides the pre-commit hook on your re-amend); any
   failure is a finding.
5. Ship: push the branch, open the PR to main with gh (title:
   docs(ui-tests): the journey regen's whole-corpus spelling completes
   in one run (#2182); body per §7), and report the URL. main is
   branch-protected — the user merges on GitHub.
6. Backlog issues: open/comment autonomously for out-of-scope findings
   (AGENTS §7 standing authorization — search first; full uniform
   label set at filing). List the numbers in your report.

Report: verdict, findings (functional + mandate), what you fixed, PR
URL, push confirmation.
```

### Dispatcher notes (between stages)

- Pre-warm before stage 2:
  `CARGO_TARGET_DIR=/var/tmp/taskboard-target/<branch-slug> scripts/memory-gate.sh cargo nextest run --workspace --no-run` from the worktree (docs/agent_dispatch.org §6).
- Verify stage-2's landed state before stage 3 (commits present, tree
  clean, §6 evidence re-runnable).
- **§7-region coordination (D4)**: if #2180 and/or the #2171 sibling
  lands while this chunk is in flight, the second-landing chunk's
  rebase resolves the abutting §7 inserts by keeping both paragraphs;
  no re-dispatch needed for that conflict.
- The suite may be dispatcher-owned instead of stage-2-run (the
  docs-only allowance) — then forward G3's expectation to the stage-3
  prompt as an evidence-block gap to fill.
- Dispatcher owns post-PR: `gh pr checks --watch`, `mergeStateStatus
  CLEAN`, teardown (absolute-anchored
  `git -C /home/viktoria/src/taskboard worktree remove --force
  ../taskboard-WT-test-journey-regen-no-fail-fast-2026-12-22`,
  confirmed via `git worktree list`), and the at-merge closure of
  #2182.

## 9. Operator questions

None. The shape decision (docs-only, two-spelling protocol) is a
test-harness documentation fix inside the dispatched scope; no
user-visible capability, no design ruling, no new tooling. The
wrapper-symmetry idea was decided against with recorded reasons (D1)
and is revisitable as an ordinary follow-up if the operator wants
parity (§10).

## 10. Deliberately not dispatched here

- The atlas tier's regen spelling + guard + `scripts/regen-atlas-goldens.sh`
  — the sibling #2171 chunk's deliverable (this chunk never touches
  atlas files; its vocabulary stays consistent with that plan).
- The icon-probe tier (`tests/probes/icon_probe_tests.rs:259-264`,
  `:298-305`) — per-site env reads, no whole-binary spelling
  documented (P14); no flagless command exists to fix. A future
  wrapper-symmetry or probe-docs pass may cover it.
- A `scripts/regen-journey-goldens.sh` wrapper — decided against (D1);
  revisit only on operator want.
- A runner-config `fail-fast = false` override in
  `.config/nextest.toml` — rejected inside D2's table: the flag
  belongs to the regen invocation; a config override would change
  scheduling semantics for every ordinary red run.
- Any harness/guard code for the journeys tier — the marker, the
  write path and the gate behave as designed (P3/P4/P10); the defect
  was documentation, fixed by documentation.
