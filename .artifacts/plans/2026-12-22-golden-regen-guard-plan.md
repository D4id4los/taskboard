# [Plan] The golden regen's single-job guard — Chunk #2171

- **Date**: 2026-12-22
- **Kind**: chunk plan — stage-1 planning for the #2171 chunk (branch
  `test/golden-regen-guard-2026-12-22`): make the full-binary
  `TASKBOARD_REGEN_GOLDENS` spelling fail fast with zero corpus damage,
  and make the targeted per-job spelling the only documented one.
  Optional section (§10) for #2176, gated on an operator ruling.
- **Origin** (normative): issue #2171 (the two measured hazards, the
  #2146 evidence, the proposed direction); `docs/testing_strategy.org`
  §7 Tier 3 (the golden law: regeneration is an explicit, reviewed
  step — never CI-blessed) and §6.1–6.2 (the clock-seam law the
  capture date rides); `docs/agent_dispatch.org` §2/§5 (the dispatch
  discipline); AGENTS §5 (testing directives). The chunk-C plan §1.1's
  regen-date law (read from
  `test/golden-coverage-chunk-c-2026-12-22:.artifacts/plans/2026-12-22-golden-coverage-chunk-c-plan.md`)
  is context, not an origin — this chunk does not change the
  one-cell-job pattern.
- **Status**: READY — every open question below carries a recorded
  decision; stage 2 implements in §2's order (all items land as one
  standalone, green commit).
- **Sequencing gate**: this chunk starts only after PR #2180
  (golden-coverage chunk C) has merged — see §5. The dispatcher
  verifies and rebases before dispatching stage 2.

## 0. Premises (measured on this tree @ 791b14832, file:line)

All line numbers are on this tree at planning time. Stage 2 re-locates
anchors by symbol, not by line number (§5 shifts them).

| # | Fact | Where |
|---|---|---|
| P1 | The regen gate: `regen_requested()` = `TASKBOARD_REGEN_GOLDENS` present and equal to `"1"` | `crates/taskboard-ui-slint/tests/atlas/common.rs:341-343` |
| P2 | Every capture job funnels through `run_capture_job(capture)`; it mints the capture date (per run), runs the driver job, then asserts `!regen` — the marker "atlas cells regenerated — review the PNG + sidecar diff before landing" | `common.rs:94-108` (marker assert `:104-107`) |
| P3 | The capture date is minted per run, once per job: `chrono::Utc::now().date_naive().to_string()` | `common.rs:97` call, `:351-353` mint |
| P4 | The sidecar's ONLY clock-derived byte is the `capture` header; everything else re-renders byte-identically from the dumped rows | `tests/support/atlas_dump.rs:162` (write), `:128-130` (the mint-law doc: "the document's one clock-derived byte, minted at the regen call site … never inside this module") |
| P5 | The regen write path rewrites PNG + manifest row + sidecar per cell; the PNG encoder is deterministic ("re-recording an unchanged attached cell rewrites the same bytes"); the manifest upsert is in-place, order-preserving (an identical row re-renders identical bytes) | `common.rs:277-300` (`write_cell`), encoder note `:271-275`; `tests/support/golden_manifest.rs:202-237` (`record`/`upsert`) |
| P6 | Sidecar determinism is proven LIVE on every suite run (re-render from fresh rows with the committed capture date substituted = byte-identity) and pinned on the committed corpus | `common.rs:308-321` (`verify_sidecar_against_capture`), `tests/atlas/harness_selftest.rs:402-414` |
| P7 | 19 capture jobs on this tree, all via `run_capture_job` (inventory in §2 table); corpus: 66 `*.geometry.toml` sidecars, 115 PNGs in `tests/goldens/` | grep `run_capture_job` over `tests/atlas/*.rs`; `ls tests/goldens` |
| P8 | The harness's own module doc prescribes the dangerous spelling verbatim | `tests/atlas_suites.rs:6-9`; repeated at `tests/atlas/primary.rs:21-24` |
| P9 | Under cargo-nextest, each test is its own process (`NEXTEST_EXECUTION_MODE` is always process-per-test); `NEXTEST_TEST_NAME` carries the running test's name; `NEXTEST=1`; **no variable carries the filter or the selected set** | nextest env-vars doc (nextest-rs/nextest `site/src/docs/configuration/env-vars.md`, fetched 2026-12-22); the process-per-test model is also stated in-repo at `common.rs:358-360` |
| P10 | Nextest default is fail-fast: after a failure it stops scheduling new tests (the #2146 unfiltered run: "35/63 tests were not run", issue #2171 body); `.config/nextest.toml` sets no fail-fast override (only the docker-tier test-group) | `.config/nextest.toml:1-12`; issue #2171 evidence |
| P11 | CI runs `cargo nextest run --workspace --no-tests=warn` with nextest 0.9.148 pinned and never sets `TASKBOARD_REGEN_GOLDENS` | `.github/workflows/ci.yml:323`, `:420` |
| P12 | The self-test file's guard pattern: a pure guard fn + a synthetic-fixture pin, no env writes, no goldens touched (the settle-guard precedent) | `tests/atlas/harness_selftest.rs:442-494` (`SettleGuardError`, `settle_guard`), `:582-660` (`the_settle_guard_pins_the_synthetic_module`) |
| P13 | The journeys golden tier has its own regen gate + marker, PNG-only (no sidecars, no date bytes), and its module doc blesses the whole-binary spelling as its protocol | `tests/journeys/golden_visuals.rs:38-40` (doc), `:86-96` (`regen_requested`/`assert_regen_marker`), `:215` (deterministic re-encode) |
| P14 | The icon-probe goldens likewise PNG-only with per-site regen flags | `tests/probes/icon_probe_tests.rs:264`, `:304` |
| P15 | `scripts/mutation-accepted.txt` carries no row for any path this chunk touches | `grep -n "tests/atlas\|tests/support\|atlas_suites\|regen-goldens" scripts/mutation-accepted.txt` → no match (exit 1), measured 2026-12-22 |
| P16 | The sanctioned spelling per the batch plans' stage-3 notes is the targeted per-test run; the chunk-C plan §1.1 records the regen-date law: a targeted regen rewrites EVERY cell of that job with the per-run date — hence one-cell jobs for new cells | chunk-C plan §1.1 (`git show test/golden-coverage-chunk-c-2026-12-22:.artifacts/plans/2026-12-22-golden-coverage-chunk-c-plan.md`), issue #2171 body |

## 1. Decisions (each with its recorded reason)

### D1 — The guard shape: REFUSE via a required companion env var + per-call-site job names + a nextest-name cross-check; the targeted spelling becomes a wrapper script (candidate (a) + wrapper). Candidates (b)/(c) rejected.

**The in-process signal question (answered, measured):** there is NO
in-process signal for "the run is unfiltered". Under nextest the run is
one process per test (P9) — a process cannot know what else was
selected; no env var carries the filter or the selected set. Under
plain `cargo test` the whole binary is one process, where a
process-global flag can catch the second-and-later capture jobs but
never the first (the first job would still render and rewrite its
cells). A wrapper alone cannot stop an agent from typing the raw
command (the #2171 root cause is precisely that agents copy commands
from plan prose). Therefore the guard must live in the harness as a
**required companion env var naming the single job**, matched against a
name the job itself registers at its call site.

**The mechanism (smallest change that makes the dangerous spelling
impossible to damage the corpus):**

1. `run_capture_job` gains a first parameter `job: &'static str` —
   the capture job's own test-fn name, passed as a literal at each of
   the 19 call sites (21 after #2180 lands). The signature change makes
   a nameless capture job a compile error, not a convention.
2. Before ANY capture work (`pin_utc_zone`, the date mint, and
   `support::driver::run` — i.e. no Slint platform init, no render, no
   write), when `regen_requested()` is true the job consults the pure
   contract:

   ```rust
   /// The typed regen refusals (the #2171 guard's pure half; the
   /// fixture pin is `the_regen_job_contract_refuses_...`).
   #[derive(Debug, thiserror::Error, PartialEq, Eq)]
   pub(super) enum RegenRefusal {
       #[error("TASKBOARD_REGEN_JOB is not set — a regen run must name its one capture job")]
       Unnamed,
       #[error("TASKBOARD_REGEN_JOB names {requested}, not this job ({job})")]
       Mismatch { requested: String, job: &'static str },
       #[error("the running test name ({running}) disagrees with this job's registered name ({job})")]
       RunningMismatch { running: String, job: &'static str },
   }

   /// The single-job regen contract (#2171): `requested` must name
   /// exactly this job. `running` is nextest's per-process test name
   /// (NEXTEST_TEST_NAME); deliberately None-tolerant — absent (plain
   /// `cargo test`, older nextest) the cross-check is skipped, because
   /// the registered name alone already scopes the run.
   fn regen_job_contract(
       job: &'static str,
       requested: Option<&str>,
       running: Option<&str>,
   ) -> Result<(), RegenRefusal>
   ```

   On `Err`, the job panics immediately with a message stating the
   refusal and the sanctioned spelling (one line naming
   `scripts/regen-atlas-goldens.sh <job>` and
   `docs/testing_strategy.org` §7). The panic text is for humans; no
   test asserts it (AGENTS §5 no-text-assertions).

3. `TASKBOARD_REGEN_JOB` is read only inside `run_capture_job`'s regen
   branch; compare runs never touch the contract. The regen predicate
   stays `regen_requested()` (P1) unchanged.

**Why this shape (recorded reasons):**
- *It makes the dangerous spelling harmless in the strongest sense:*
  an unfiltered run under fail-fast (P10) stops scheduling at the
  first refusal, and every refusal fires before any render or write —
  zero cells re-rendered, zero sidecars date-bumped, nothing to
  restore. The #2146 recovery dance (`git restore` + hand-audit)
  becomes unreachable.
- *The sanctioned spelling keeps working, unchanged in effect:* with
  `TASKBOARD_REGEN_GOLDENS=1 TASKBOARD_REGEN_JOB=<job>` and the filter
  `<job>`, exactly that job runs and fails at its marker after
  writing — the corpus's existing "a regen run can never pass"
  protocol (P2), exactly what the batch plans' stage-3 notes already
  do.
- *Why not candidate (b) "make it harmless" (deferred writes +
  non-per-run capture date):* rejected. (i) The sidecar's only
  run-to-run variant IS the capture date (P4); preserving the
  committed date when content is unchanged would shrink churn but
  CHANGES the regen contract (the chunk-C §1.1 law: a targeted regen
  date-bumps every cell of the job — reviewed as such) and imports a
  new ambiguity (content-unchanged judged at byte-identity or at the
  comparator's tolerance budget? P5/P6 give byte-identity for
  sidecars but only budget-match for PNGs). No driving incident needs
  that contract change once the guard exists. (ii) A tree-derived
  date (e.g. from `git log` on the goldens dir) runs git inside test
  processes and changes the date's meaning ("when this cell's content
  last changed" vs "when re-baselined") for no measured need.
  (iii) Deferring writes until the whole job succeeds adds a staging
  layer across `write_cell` call sites for a failure mode (mid-job
  failure during an INTENTIONAL regen) that is legitimate — the cells
  that did re-record carry correct new bytes and today's date is then
  true provenance. The guard removes the only UNintentional path.
- *Why the wrapper too:* the wrapper
  (`scripts/regen-atlas-goldens.sh`) is not the safety mechanism (the
  harness is) — it is the ergonomics and the single citable spelling,
  so plan prose and stage briefs cite a script instead of inlining a
  cargo command (the #2171 root cause). It sets both env vars, routes
  through `scripts/memory-gate.sh`, and refuses zero-arg invocation.
- *Type-driven policy:* `RegenRefusal` is a hand-rolled enum with
  `thiserror` (AGENTS §4 error handling; no derive crates). The env
  values never flow anywhere except equality checks and the refusal
  message — no newtype owed (no invariant to carry). Deliberate
  leniency documented at the contract: absent `NEXTEST_TEST_NAME`
  skips the cross-check (plain `cargo test` keeps working for a
  targeted run).

**What the guard protects / cannot protect (binding statement):**
- Protects: every capture job whose registered name does not equal
  `TASKBOARD_REGEN_JOB` refuses before rendering — an unfiltered run
  writes nothing, a wrong-named run writes nothing.
- Protects: the cross-check refuses a copy-pasted call-site literal
  under nextest (`NEXTEST_TEST_NAME` disagrees with the registered
  name).
- Cannot protect: the job whose name matches — by design, that is the
  sanctioned regen; its own cells legitimately re-record (today's
  date is true provenance), which for a multi-cell matrix job means
  sibling cells of the SAME job get date-bumped (the chunk-C §1.1
  law — reviewed as such, mitigated by the one-cell-job pattern for
  new cells, P16).
- Cannot protect: a copy-pasted literal under plain `cargo test` (no
  `NEXTEST_TEST_NAME` there — the cross-check is skipped).
- Cannot protect: a future capture path that bypasses
  `run_capture_job` (none exists today — all 19 funnel through it,
  P7; the docs' new-capture-job law states the requirement, §4).

### D2 — Docs: the normative homes are updated so the footgun cannot be rediscovered; `.artifacts/` prose is never retro-edited.

| Home | Change |
|---|---|
| `crates/taskboard-ui-slint/tests/atlas_suites.rs:6-9` | The module doc's regen spelling is replaced with the per-job contract + the wrapper spelling (the root-cause fix — this is where the plans copied the command from) |
| `crates/taskboard-ui-slint/tests/atlas/primary.rs:21-24` | The regen-protocol paragraph states the single-job contract and the marker-red expectation |
| `crates/taskboard-ui-slint/tests/atlas/common.rs` | `run_capture_job`'s doc states the contract and the refusal-before-any-capture-work order; `regen_requested`'s doc points to the contract |
| `docs/testing_strategy.org` §7 Tier 3 (the Tier 3 bullet ending "never CI-blessed") | One new paragraph: THE normative regen law — atlas regeneration is one targeted run per capture job via `scripts/regen-atlas-goldens.sh <job>`; the harness refuses unnamed/mismatched regen requests (#2171); a regen run is expected to fail at its marker (the protocol), followed by the diff review and an unfiltered compare-only verify |
| `.artifacts/plans/*.md`, `.artifacts/reports/*.md` | Point-in-time; never retro-edited. The batch plan's §3.1 stage-3 note and the chunk-C plan §1.1 keep their historical spellings |
| `tests/journeys/golden_visuals.rs:38-40` | DELIBERATELY untouched — the journeys tier's whole-binary spelling is its documented protocol (P13); its fail-fast stranding is filed as #2182, out of this chunk's scope |

### D3 — Named test (binding name): `the_regen_job_contract_refuses_every_spelling_but_the_named_single_job`

- Home: `crates/taskboard-ui-slint/tests/atlas/harness_selftest.rs`
  (the settle-guard's file and pattern, P12).
- Shape: the pure fixture pin over `regen_job_contract` —
  `Unnamed` (None), `Mismatch` (Some(other)), green path (Some(self)),
  the cross-check green (Some(self) + running Some(self)), and
  `RunningMismatch` (Some(self) + running Some(other)), each asserted
  via `matches!(..)` on the typed refusal (no text assertions).
- Writes NOTHING: no env mutation (values are parameters), no temp
  corpus, no Slint runtime, no goldens. Deterministic by construction.
- **RED on the un-edited tree**: the test references
  `common::regen_job_contract`/`RegenRefusal`, which do not exist —
  the RED line is a compile error of `--test atlas_suites`. Exact RED
  command and expected output in §6 (R1).
- Not a live pin of the 3-line wiring in `run_capture_job`
  (deliberate, recorded): the wiring is `if regen { contract-or-panic }`
  ahead of the driver call — a live pin would need env mutation
  (`std::env::set_var`) inside a test that can contaminate concurrent
  sibling tests under a plain one-process `cargo test` run, and
  `catch_unwind` cannot distinguish the refusal panic from the
  marker panic without text matching. The contract IS the behavior;
  dropping the wiring call is a 3-line diff any review sees, and any
  future unfiltered attempt exercises the refusal loudly. The settle
  guard made the same pure-half/live-half split (P12).
- Guard coverage completeness is compiler-enforced: the signature
  change makes every nameless call site a build error (§6 R2).

### D4 — Overlap verdict: this chunk is sequenced AFTER PR #2180 lands; PR #2177 is independent.

Measured (`git diff --stat origin/main...<ref> --
crates/taskboard-ui-slint/tests/atlas/`, 2026-12-22):

- **#2180** (`test/golden-coverage-chunk-c-2026-12-22`, OPEN): 4 files
  — `harness_selftest.rs` (+8), `legacy_remount.rs` (+140/−27),
  `primary.rs` (+33), `settle_hooks.rs` (+8). It adds two one-cell
  capture jobs (`the_task_view_mid_short_atlas_cell_holds` in
  `primary.rs`, `the_settings_enabled_atlas_cell_holds` in
  `legacy_remount.rs`) — call sites this chunk's signature change must
  also name. **Files collide (3 shared)** → per the dispatch brief the
  chunk runs after #2180 merges; stage 2's first steps rebase onto the
  fetched `origin/main` and count 21 call sites.
- **#2177** (`fix/habit-scheduled-days-labels-2026-12-21`, OPEN): zero
  files under `tests/atlas/` (its diff is `task-view.slint`, two
  habit-edit golden pairs, a journeys file) → no collision, no
  sequencing constraint.
- This chunk touches NO golden bytes — re-basing over #2177's
  re-baselined habit-edit goldens is conflict-free by disjunction.

### D5 — Class facts

- Harness/test-support only: no production file, no user-visible
  capability → **no UX journey plan owed**; `scripts/ux-coverage.sh`
  does not run (no UX plan exists for this chunk).
- Merge class: test-only → merges on green (CI's required checks; no
  special lane).
- Golden bytes: **zero** — nothing is re-baselined, no PNG, no
  sidecar, no manifest, no keymap snapshot changes.
- `scripts/mutation-accepted.txt`: no pinned row for any touched path
  (P15); the file is untouched. Mutation testing stays out of stages
  2/3 entirely (operator ruling 2026-12-16).
- SonarCloud duplication: the new code is single-definition (one enum,
  one contract fn, one script); the 19–21 call-site edits are one-line
  argument additions, not copied blocks — no shared-helper-with-token
  pattern owed, no expected gate failure.
- CI impact: zero on every existing job — CI never sets
  `TASKBOARD_REGEN_GOLDENS` (P11), so the guard never fires there.

## 2. The change inventory (stage-2 order)

### Item 1 — the guard + call sites (the named test first, TDD)

1. Write the named self-test (D3) against the not-yet-existing
   contract; record the RED (compile error) per §6 R1.
2. Implement in `common.rs`: `RegenRefusal`, `regen_job_contract`
   (both `pub(super)` — the sibling-module precedent is `Cell`
   itself, reached from harness_selftest as `crate::common::Cell`),
   the reads of `TASKBOARD_REGEN_JOB` and
   `NEXTEST_TEST_NAME` inlined in `run_capture_job`'s regen branch,
   the refusal panic before `pin_utc_zone()` and the driver job.
3. Add the `job: &'static str` parameter and update all call sites —
   **19 on this tree, 21 after #2180 lands** (stage 2 re-greps):

   | File | Test fn (the literal to pass) | capture fn |
   |---|---|---|
   | `primary.rs:157` | `the_board_atlas_cells_hold_across_the_primary_matrix` | `capture_board_cells` |
   | `primary.rs:164` | `the_today_atlas_cells_hold_across_the_primary_matrix` | `capture_today_cells` |
   | `primary.rs:171` | `the_task_view_atlas_cells_hold_across_the_scale_width_height_matrix` | `capture_task_view_cells` |
   | `catalogue.rs:72` | `the_widget_catalogue_cells_hold_across_the_three_scales` | `capture_catalogue_cells` |
   | `legacy_remount.rs:211` | `the_capture_overlay_remount_cells_hold` | `capture_capture_overlay_cells` |
   | `legacy_remount.rs:217` | `the_plan_next_day_remount_cells_hold` | `capture_plan_next_day_cells` |
   | `legacy_remount.rs:223` | `the_review_walk_remount_cells_hold` | `capture_review_walk_cells` |
   | `legacy_remount.rs:259` | `the_action_menu_remount_cells_hold` | `capture_action_menu_cells` |
   | `legacy_remount.rs:265` | `the_search_palette_remount_cells_hold` | `capture_search_palette_cells` |
   | `legacy_remount.rs:271` | `the_settings_remount_cells_hold` | `capture_settings_cells` |
   | `legacy_remount.rs:277` | `the_alarm_window_remount_cells_hold` | `capture_alarm_window_cells` |
   | `legacy_remount.rs:398` | `the_alarm_window_task_rule_remount_cell_holds` | `capture_alarm_window_task_rule_cells` |
   | `surfaces.rs:467` | `the_status_panel_atlas_cell_holds` | `capture_status_panel_cell` |
   | `surfaces.rs:473` | `the_export_dialog_atlas_cell_holds` | `capture_export_dialog_cell` |
   | `surfaces.rs:479` | `the_habit_history_atlas_cell_holds` | `capture_habit_history_cell` |
   | `surfaces.rs:485` | `the_stack_view_atlas_cell_holds` | `capture_stack_view_cell` |
   | `surfaces.rs:491` | `the_habit_edit_atlas_cell_holds` | `capture_habit_edit_cells` |
   | `surfaces.rs:497` | `the_habit_edit_readonly_atlas_cell_holds` | `capture_habit_edit_readonly_cell` |
   | `surfaces.rs:503` | `the_track_entries_form_atlas_cell_holds` | `capture_track_entries_form_cell` |
   | (after #2180) `primary.rs` | `the_task_view_mid_short_atlas_cell_holds` | `capture_task_view_mid_short_cell` |
   | (after #2180) `legacy_remount.rs` | `the_settings_enabled_atlas_cell_holds` | `capture_settings_enabled_cell` |

   The literal is always the ENCLOSING test fn's name, verbatim. A
   call-site completeness check without any regen run:
   `grep -rn -A2 'run_capture_job(' crates/taskboard-ui-slint/tests/atlas/`
   → every site carries the literal.

### Item 2 — the wrapper script `scripts/regen-atlas-goldens.sh`

Name decision: `regen-atlas-goldens.sh`, NOT the issue's example
`regen-goldens.sh` — the script covers the atlas binary only (the only
tier with the per-job contract; the journeys tier's protocol is
whole-corpus, #2182); a generic name would invite a "regen all goldens"
reading that matches nothing.

Shape (house script style: `set -uo pipefail`, usage heredoc to
stderr, header comment citing #2171):

- Zero args → usage + exit 2. No "all jobs" mode — per-job targeting
  is the point.
- Per job argument:
  `TASKBOARD_REGEN_GOLDENS=1 TASKBOARD_REGEN_JOB="$job" scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test atlas_suites "$job"`
  — the exact sanctioned spelling plus the new companion var.
- `set -e` is deliberately NOT set for the loop: a regen run fails BY
  DESIGN at its marker (P2); the script runs every requested job,
  tracks the worst status, prints the interpretive note (red at the
  marker is the regen protocol's expected shape; the diff is the
  review artefact), and exits with the propagated non-zero status — a
  regen is not a pass-shaped operation and must never look like one.
- Refuses to run outside the repo root (a `[ -f scripts/memory-gate.sh ]`
  check) — no `cd` magic.
- The multi-arg form IS the atlas half of an encoder-bump whole-corpus
  regen commit (`scripts/regen-atlas-goldens.sh <all 21 jobs>`,
  `golden_compare.rs:243-250`'s protocol) — one command, per-job runs.

### Item 3 — the docs (D2's table), in the same commit as Item 1+2

The atlas is the only tier whose docs prescribe a command; the
journeys doc is untouched (D2).

## 3. Named tests

| Test | Home | Kind | RED on un-edited tree | GREEN after |
|---|---|---|---|---|
| `the_regen_job_contract_refuses_every_spelling_but_the_named_single_job` | `tests/atlas/harness_selftest.rs` | pure fixture pin over `regen_job_contract` (`matches!` on `RegenRefusal` variants; no env writes, no corpus, no Slint runtime) | compile error: `regen_job_contract`/`RegenRefusal` not found in `common` (§6 R1) | 1/1 passed (§6 G1) |

No existing test changes shape; no test is weakened. The corpus
assertions, settle-guard bijection, sidecar determinism pins and
manifest bijection are untouched and must stay green (they are the
guard's neighbours in the same binary — the full binary is compiled
and run by every recipe below).

## 4. Docs the chunk updates

See D2. The testing_strategy.org paragraph is the normative home; the
harness module docs are the discoverable homes (where the plans copied
the command from — root cause P8). New-capture-job law added to the
`run_capture_job` doc: a new capture job passes its own test fn's name
at the call site — a nameless job is a compile error by construction.

## 5. Sequencing, rebase, and line-number drift

- **Precondition**: PR #2180 merged (D4). Stage 2 starts with
  `git fetch origin --prune`, rebases the branch onto the fetched
  `origin/main` (the only ancestor commit is this plan's docs commit),
  and then verifies the merged state by COUNT, not by ref existence:
  `grep -c 'run_capture_job(' crates/taskboard-ui-slint/tests/atlas/*.rs`
  must total **21** (19 plus #2180's two one-cell jobs). A count of 19
  means #2180 has NOT merged — STOP and report instead of
  implementing against the old base.
- All §0/§2 line numbers are planning-time (791b14832). After the
  #2180 rebase, anchors move — stage 2 locates by symbol
  (`run_capture_job`, `minted_capture_date`, `regen_requested`,
  `SETTLE_HOOKS`) and re-greps the call-site table.

## 6. Recipes (exact commands + expected results)

All commands run from the worktree root
`/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-golden-regen-guard-2026-12-22`
(the CWD trap: every shell starts there explicitly). Every cargo
invocation goes through `scripts/memory-gate.sh`. The dispatcher
pre-warms the branch target dir before stage 2
(`CARGO_TARGET_DIR=/var/tmp/taskboard-target/<branch-slug>
scripts/memory-gate.sh cargo nextest run --workspace --no-run`).

**R1 — RED (before implementing the guard):**

```sh
scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test atlas_suites \
  the_regen_job_contract_refuses_every_spelling_but_the_named_single_job
```

Expected on the un-edited tree: compile error, e.g.
`cannot find function regen_job_contract in module common` (any
spelling of the missing-symbol error counts; record the output
verbatim in the stage-2 report).

**R2 — call-site completeness (no regen, no corpus touch):**

```sh
grep -rn -A2 'run_capture_job(' crates/taskboard-ui-slint/tests/atlas/
```

Expected: 21 sites (post-#2180), each with the enclosing test fn's
name as the first argument literal.

**G1 — the named test green:**

```sh
scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test atlas_suites \
  the_regen_job_contract_refuses_every_spelling_but_the_named_single_job
```

Expected: `1/1 test passed` (warm target dir; seconds).

**G2 — the script's contract check (no nextest run):**

```sh
bash -n scripts/regen-atlas-goldens.sh && scripts/regen-atlas-goldens.sh
```

Expected: `bash -n` silent; the bare invocation prints usage and exits 2.

**G3 — the suite (the only full run):**

```sh
scripts/run-quality-gates.sh cargo nextest run --workspace
```

Expected: green (background + polls; ~4–6 min warm; the argument form,
never the wrapper bare — #2086). `cargo fmt --all -- --check` and
`cargo clippy --workspace --all-targets -- -D warnings` ride the
pre-commit hook (routed through the memory gate; never `--no-verify`).

**FORBIDDEN in this chunk (binding):** any `TASKBOARD_REGEN_GOLDENS=1`
command against the committed corpus — the guard's live refusal and
the marker path are exercised by the pure self-test and diff review
only. The wrapper is shipped, never executed with env vars set in
this chunk.

## 7. Commit plan

One branch, one PR. Each commit standalone and green (rebase-merge
hygiene):

1. **(stage 1, this commit)** `docs(plan): the golden regen's single-job guard (#2171)` — this plan file.
2. **(stage 2)** `test(ui): the atlas regen's single-job guard (#2171)` — the guard + call sites + the named self-test + the wrapper + the docs (D2), with an evidence body (R1's RED output, G1/G2/G3 results) and `Closes #2171`.
3. **(stage 2, ONLY IF the operator approves §9's question Q1)** `ci(test): run the layout analyzer's self-test on CI (#2176)` — the one ci.yml step, `Closes #2176`. If the ruling is "no", the PR carries commit 2 only and #2176 stays open with the ruling recorded as a comment (the dispatcher posts it after the ruling).

PR title: `test(ui): the atlas regen's single-job guard (#2171)`. The PR
body lists both commits when #2176 rides.

## 8. Stage prompts (paste-ready)

### Prompt 8.1 — stage 2 (implementation)

```text
You are the stage-2 IMPLEMENTATION agent for chunk #2171 ("the golden
regen's single-job guard") in the taskboard repo, branch
test/golden-regen-guard-2026-12-22, worktree
/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-golden-regen-guard-2026-12-22.

THE CWD TRAP (binding): the shell resets its working directory between
calls. EVERY command starts with
cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-golden-regen-guard-2026-12-22 && …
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
  --no-verify on any commit.
- NEVER a TASKBOARD_REGEN_GOLDENS=1 command against the committed
  corpus. The guard's self-test is pure (no env writes, no corpus
  writes). The wrapper is shipped, never executed with env vars set.
- Disk floor: df --output=avail -BG / | tail -1 must stay >= 115 GiB.
- The dispatcher pre-warms the branch target dir before this stage
  (a first incremental build should be warm; if cold, proceed through
  the memory gate regardless).
- Flaky tests are never fixed: on one, comment the observation on
  issue #1888 and re-run once; a second failure goes to the report.

SEQUENCING PRECONDITION (verify first): PR #2180 (chunk C) must have
merged. git fetch origin --prune; rebase the branch onto the fetched
origin/main (only the plan's docs commit precedes you); then
grep -c 'run_capture_job(' crates/taskboard-ui-slint/tests/atlas/*.rs
must total 21 (19 plus #2180's two one-cell jobs). A count of 19
means #2180 has NOT merged — STOP and report; do not implement
against the old base.

1. Read AGENTS.md, docs/testing_strategy.org §6-§7, docs/agent_dispatch.org
   §2/§5, and the stage-1 plan
   .artifacts/plans/2026-12-22-golden-regen-guard-plan.md — its §1
   decisions, §2 inventory, §3 named test, §6 recipes are binding.
   Line numbers in the plan are planning-time (791b14832): locate by
   symbol, re-grep the call-site table.
2. TDD exactly per the plan: write the named self-test FIRST
   (the_regen_job_contract_refuses_every_spelling_but_the_named_single_job,
   harness_selftest.rs, pure, matches! on RegenRefusal variants), record
   the RED (§6 R1 — compile error), then implement (RegenRefusal +
   regen_job_contract in common.rs; the refusal panic in
   run_capture_job's regen branch BEFORE pin_utc_zone() and the driver
   job; the job: &'static str parameter at all 21 call sites, each
   literal = its enclosing test fn's name), then the wrapper
   scripts/regen-atlas-goldens.sh (§2 Item 2), then the docs (§1 D2's
   table — atlas_suites.rs module doc, primary.rs paragraph,
   common.rs fn docs, docs/testing_strategy.org §7 Tier 3 paragraph).
   Do NOT touch tests/journeys/, tests/probes/, any golden byte, any
   .artifacts/plans|reports file, AGENTS.md, or the manifest.
3. Verify per §6: R2 (21 sites), G1 (the named test green), G2
   (script syntax + usage exit), G3 (full suite green via
   run-quality-gates). fmt/clippy ride the pre-commit hook.
4. Commit ONCE: test(ui): the atlas regen's single-job guard (#2171)
   with an evidence body (R1 RED output, G1/G2/G3 results) and
   Closes #2171. IF the dispatch message says the operator APPROVED
   plan §9 Q1 option 1, land plan §10's one ci.yml step as a SECOND
   standalone commit: ci(test): run the layout analyzer's self-test on
   CI (#2176) with Closes #2176 — never mixed into the #2171 commit.
5. Backlog issues: open/comment on backlog: GitHub issues autonomously
   for any out-of-scope finding (AGENTS §7 standing authorization —
   search first; full uniform label set at filing: exactly one
   backlog; >=1 category; p1/p2/p3; effort:low|medium|high;
   scope:existing|new; existing labels only, never create one). "No
   push / no PR" governs git refs only — never issues.
6. No push, no PR — shipping is stage 3's last task. Never push to or
   merge main.

Report: per-gate results (R1 RED output, G1/G2/G3), the 21 call-site
confirmation, any deviation from the plan and why.
```

### Prompt 8.2 — stage 3 (review)

```text
You are the stage-3 REVIEW agent for chunk #2171 ("the golden regen's
single-job guard"), branch test/golden-regen-guard-2026-12-22, worktree
/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-golden-regen-guard-2026-12-22.

THE CWD TRAP (binding): the shell resets its working directory between
calls. EVERY command starts with
cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-golden-regen-guard-2026-12-22 && …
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
command against the committed corpus (the guard's verification is the
pure self-test + diff review, not a live regen); disk floor 115 GiB;
flaky tests are never fixed — comment on #1888, re-run once.

YOUR SCOPE ENDS AT PR-OPEN: begin by rebasing onto main (git fetch
origin --prune; rebase the branch onto origin/main; drop
already-merged duplicates; push --force-with-lease if history
rewrote). Do NOT watch CI, do NOT merge, do NOT remove the worktree —
the dispatcher owns checks-watching, merge-state, teardown, and
at-merge issue closures.

1. Read AGENTS.md, docs/testing_strategy.org §6-§7, the stage-1 plan
   (.artifacts/plans/2026-12-22-golden-regen-guard-plan.md), then
   review the full branch diff vs the post-rebase base.
2. Functional focus (this chunk's specific traps):
   - The refusal fires BEFORE any capture work in run_capture_job —
     no pin_utc_zone, no date mint, no support::driver::run before the
     contract verdict (a refusal that rendered first would be the
     #2146 hazard again).
   - Every call-site literal equals its ENCLOSING test fn's name,
     verbatim, all 21 sites (grep -rn -A2 'run_capture_job(' ...
     tests/atlas/); a copied literal is the silent-wrong-job hazard —
     under nextest the RunningMismatch cross-check catches it, under
     plain cargo test nothing does.
   - The contract's leniency is only the documented one (absent
     NEXTEST_TEST_NAME skips the cross-check); absent
     TASKBOARD_REGEN_JOB is a refusal, never a pass-through.
   - The named self-test is pure: no env writes, no corpus reads or
     writes, no Slint runtime, matches! on typed variants (AGENTS §5:
     no text assertions, deterministic by construction, no sleeps).
   - Zero golden bytes in the diff: no PNG, no .geometry.toml, no
     manifest.toml, no keymap snapshot; no .artifacts/plans|reports
     retro-edits; scripts/mutation-accepted.txt untouched;
     tests/journeys/ and tests/probes/ untouched.
   - The docs say what the code does: atlas_suites.rs module doc,
     primary.rs paragraph, common.rs fn docs, and the
     docs/testing_strategy.org §7 paragraph name the wrapper and the
     single-job contract; NO doc prescribes the unguarded
     TASKBOARD_REGEN_GOLDENS-only spelling anywhere under crates/ or
     docs/.
   - The wrapper: refuses zero args (exit 2), loops jobs, sets BOTH
     env vars, routes through scripts/memory-gate.sh, does not set -e
     (a regen run fails by design at the marker), exits non-zero.
3. Code-quality mandate (this chunk): (a) code quality — naming,
   comment discipline (comments state constraints, not narration),
   idiomatic approved stack (thiserror for the typed refusals), no
   dead code or speculative generality, test quality per AGENTS §5;
   (b) SRP — the change stays inside the atlas test harness + one
   script + docs; no crate-boundary crossing; (c) a single level of
   abstraction per function body. Findings are fixed on the branch
   (amend/reword — no duplicate-subject fixups).
4. Re-run the gates yourself: §6 G1, G2, G3 of the plan (the plan's
   recipes are binding); any failure is a finding.
5. Ship: push the branch, open the PR to main with gh
   (title: test(ui): the atlas regen's single-job guard (#2171); body
   summarizing the guard, the evidence, and Closes #2171), and report
   the URL. If the branch carries the second #2176 commit, the body
   names it (that commit carries its own Closes #2176; its acceptance
   is plan §10). main is branch-protected — the user merges on
   GitHub.
6. Backlog issues: open/comment autonomously for out-of-scope findings
   (AGENTS §7 standing authorization — search first; full uniform
   label set at filing). List the numbers in your report.

Report: verdict, findings (functional + mandate), what you fixed, PR
URL, push confirmation.
```

### Dispatcher notes (between stages)

- Pre-warm before stage 2:
  `CARGO_TARGET_DIR=/var/tmp/taskboard-target/<branch-slug> scripts/memory-gate.sh cargo nextest run --workspace --no-run` from the worktree (docs/agent_dispatch.org §6).
- Verify stage-2's landed state before stage 3 (commits present, tree clean, §6 evidence re-runnable).
- After the operator rules on §9's question Q1: if approved, dispatch stage 2 with §10's step appended (commit 3 of §7); if declined, comment the ruling on #2176 and dispatch stage 2 without it.
- Dispatcher owns post-PR: `gh pr checks --watch`, `mergeStateStatus CLEAN`, teardown (absolute-anchored `git -C /home/viktoria/src/taskboard worktree remove --force ../taskboard-WT-test-golden-regen-guard-2026-12-22`, confirmed via `git worktree list`), and the at-merge closure of #2171 (and #2176 if riding).

## 9. Operator questions

**Q1 (the #2176 ruling — do NOT decide it yourself):** Issue #2176
asks for one CI step in `.github/workflows/ci.yml`'s "Code Quality &
Linting" (check) job — the same job that self-tests
`check_slint_tokens.py`, `mockup-tokens.py`, `stage-digest-check.sh`,
`changelog.py`, `check-workflows.py`, and `lane-watch.sh` — running
`python3 scripts/layout_review.py --self-test` (a few seconds, no
build). Chunk C (#2180) just doubled the analyzer's fixture-noise pin
family, and today's chunk-C review verified the self-test green
manually (`python3 -B scripts/layout_review.py --self-test`, exit 0,
2026-12-22) — until a CI step runs it, those pins are manual-evidence
only and a guard regression ships green.

Options:
1. **Add the step to the existing check job (recommended)** — one
   `run:` block per the #1675 pattern (one step, no added job);
   seconds of runner cost; the analyzer's pins (C1 bands, the
   #1462/#1837 fixture-noise re-grades, the #1836
   manifest-vs-filename seam, the geometry detectors) become CI-guarded
   the same way every other script's self-test already is.
2. **Do not add it** — the self-test stays stage-level manual
   evidence; #2176 stays open with the ruling recorded as a comment,
   and this chunk ships with the #2171 commit only.

Operator questions beyond Q1: none.

## 10. Optional section — #2176 CI self-test step (ONLY IF THE OPERATOR APPROVES)

Everything below lands as commit 3 (§7) ONLY on a "yes" to Q1 option 1.

**The edit** (one step in `.github/workflows/ci.yml`, check job,
after the "Stage digest check" step, following the #1675 one-step
pattern and the job's existing self-test step style):

```yaml
      - name: Layout review analyzer self-test
        # The #1675 pattern (one step in this job, no added job): the
        # analyzer's constructed-case pins (the C1 classification
        # bands, the #1462/#1837 fixture-noise re-grades, the #1836
        # manifest-vs-filename seam, the geometry detectors) are CI's
        # only execution of --self-test. A few seconds, no build.
        run: python3 -B scripts/layout_review.py --self-test
```

**Measured facts:** the check job already runs five script
self-tests in exactly this shape (ci.yml:43-71, :104, :150-151, :178,
:185); `python3 -B` avoids `__pycache__` writes on the runner (the
spelling today's chunk-C review used, exit 0, 2026-12-22); the step
is instant and build-free like the mockup-tokens step.

**Expected CI result:** the step exits 0 (the self-test is green
manually today); no other job changes; no new job is added.

**Named test:** none owed — the CI step IS the pin's runner; the
analyzer's own `--self-test` pins are the tests (issue #2176's
premise). The plan does not add or change any Rust test for this.

**Acceptance:** the diff is exactly the one step; `check-workflows.py`
(CI's own workflow gate) stays green; the PR's check job passes with
the new step visible in its log.

**If the ruling is "no":** this section does not execute; the
dispatcher comments the ruling on #2176 ("operator ruling
2026-12-22: option 2 — the self-test stays stage-level manual
evidence") and #2176 remains open.

## 11. Deliberately not dispatched here

- The journeys tier's whole-corpus regen fail-fast stranding — filed
  as #2182 during this planning pass (D2/D4; the tier's protocol is
  whole-corpus by design, PNG-only, no date hazard).
- The icon-probe regen sites (`tests/probes/icon_probe_tests.rs:264`,
  `:304`) — PNG-only, per-site flags, no sidecar hazard; untouched.
- Any regen-contract change for the sanctioned spelling's own sibling
  date-bumps inside a multi-cell job (the chunk-C §1.1 law) — D1
  records the rejection; the one-cell-job pattern remains the
  mitigation for new cells.
- Plan-template amendments ("stage briefs cite the helper instead of
  inlining a cargo command" — issue #2171's proposed follow-through
  for `.artifacts/templates/dispatch-plan.md`) — out of this chunk's
  file scope; the testing_strategy.org paragraph is the citable home.
  If the operator wants the template amended, that is a separate
  docs chunk.
