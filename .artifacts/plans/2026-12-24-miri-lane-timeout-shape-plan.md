# Miri lane red (timeout-shape) — diagnosis & re-slice chunk plan

- **Date**: 2026-12-24
- **Kind**: single-chunk plan — three-stage agent prompts (planning done here →
  implementation → review) for one CI-workflow chunk: re-slice the
  `miri-domain-core-behavioural` job of `.github/workflows/miri.yml`, which its
  own 120-minute cap has killed in every scheduled run since 2026-11-30. No
  Rust code in this chunk.
- **Issue**: #1849 (`backlog: scheduled lane miri.yml red (timeout-shape)`,
  labels `ci`/`testing`/`p3`/`effort:medium`/`scope:existing`). Precedents:
  #1402 (the 2026-10-26…11-23 cap kills, re-sliced by 526be42a9) and #1479
  (the 2026-11-28 third triage, re-sliced by 1c3d76063). Measured-facts
  comment on the issue:
  https://github.com/D4id4los/taskboard/issues/1849#issuecomment-8023782394
- **Origin / normative sections**: `docs/testing_strategy.org` §10 (the weekly
  job's contract: per-family split, PROPTEST_CASES caps as budget statements,
  the ≈90-minute headroom bar, "move tests between jobs by editing ONLY the
  filter lists", "a cap that proves chronically over budget is lowered in a
  recorded follow-up, never quietly"); `.github/workflows/miri.yml` header
  comments (the re-slice law: measured, disjoint, easily-edited filter lists;
  the cap stays 120); `scripts/lane-watch.sh` lines 11–29 + 61–69 (the
  timeout-shape classifier this lane feeds: cap 120, ≥2 consecutive
  cap-shaped cancels ⇒ `red timeout-shape`).
- **Status**: READY — one chunk, dispatchable now after the ruling below.
  The chunk is a CI tool-policy change (job split + filter lists + a docs
  paragraph); it changes nothing a user of the app can see.

## 1. Measured premises (every number with its source)

All timings read from the GitHub run records and the cancelled jobs' logs
(`gh run list/view`, fetched 2026-12-24; raw JSON/logs under
`/var/tmp/tbdisp-1849-plan/`, scratch — never committed). Run wall = run
`updatedAt − createdAt`; job walls from `gh run view <id> --json jobs`.

### 1.1 The ten scheduled runs in the window

| run | date (UTC) | conclusion | wall | head sha | split era |
|---|---|---|---|---|---|
| 39224042342 | 10-19 08:37 | **success** | 92.1 min | 9bd4d1025 | 4-job (0e583d4f5) — **last green scheduled** |
| 40293786277 | 10-26 08:39 | failure | 120.4 min | f0b8d909a | 4-job |
| 41430933177 | 11-02 10:42 | failure | 121.2 min | 67c0b531e | 4-job |
| 42606161952 | 11-09 11:05 | cancelled | 120.3 min | ca961b3d7 | 4-job (#1402's five-week kill streak) |
| 43851995760 | 11-16 10:47 | cancelled | 120.3 min | 5c3c98d92 | 4-job |
| 45169987760 | 11-23 11:58 | cancelled | 120.3 min | f15711c6a | 4-job |
| 46425465774 | 11-30 13:08 | cancelled | 129.5 min | f898b6dcb | 10-job (1c3d76063) — first scheduled run of this split |
| 47824611601 | 12-07 12:52 | cancelled | 120.3 min | 473eb900f | 10-job |
| 49364234409 | 12-14 18:46 | cancelled | 120.3 min | 87f3d9a7e | 10-job |
| 50777988112 | 12-21 10:13 | cancelled | 120.4 min | aee8b932f | 10-job |

Dispatch runs that measure the current split: 46079491657 (11-27,
cancelled 120.3, 487e5f4d5 — the third-triage measurement) and
**46097759433 (11-28 02:22, success 103.1 min, cc25ec7af — the current
split's only green run)**.

### 1.2 The shape: one job, its own cap, every week

In each of 46425465774, 47824611601, 49364234409, 50777988112 exactly ONE of
the 10 jobs is `cancelled`; the other nine are `success`. The cancelled job
is always `miri-domain-core-behavioural`. Per-job walls, cancelled job
first (job JSON of each run):

| job | 11-30 | 12-07 | 12-14 | 12-21 |
|---|---|---|---|---|
| **core: behavioural** | **cancelled 120.2** | **cancelled 120.3** | **cancelled 120.3** | **cancelled 120.2** |
| state | 95.7 | 112.7 | 107.7 | 103.6 |
| core: persistence | 34.6 | 45.8 | 52.3 | 50.6 |
| core: days/find | 48.0 | 46.1 | 26.1 | 26.5 |
| core: command | 31.2 | 36.5 | 20.3 | 32.4 |
| core: data/substrate | 32.2 | 24.8 | 29.9 | 49.0 |
| core: undo substrate | 22.9 | 37.0 | 26.3 | 36.8 |
| remote/state props | 38.5 | 22.7 | 33.5 | 28.2 |
| core: board_move | 17.5 | 21.5 | 32.1 | 15.4 |
| pipeline | 2.8 | 4.0 | 4.7 | 2.2 |

Step-level shape of the killed job (steps JSON of all three runs in the
brief): setup steps 1–4 (checkout, apt, toolchain) succeed in ~20 s; step 5
"Run Miri on taskboard-domain (core, behavioural, capped)" runs from
e.g. 10:14:21Z to 12:14:13Z (run 50777988112) — 119.9 minutes — and is
then terminated by the job's `timeout-minutes: 120` (miri.yml:126); the
log's `##[error]The operation was canceled.` confirms. The same
12:14:13Z-shape kill on 49364234409 (step 5 18:46:37→20:46:25) and
47824611601 (step 5 12:53:21→14:53:06).

### 1.3 No hang: steady progress, the kill point moves

Test-activity lines extracted from the three cancelled job logs
(format `job\tstep\t<ts> test <name> ... ok`):

| run | declared | completed ok | last completion (UTC) | kill (UTC) |
|---|---|---|---|---|
| 47824611601 | 443 | 306 | 14:49:08 `reminders::tests::p13_mark_done_dismissal_rows_cover_the_active_surface` | 14:53:06 |
| 49364234409 | 445 | 305 | 20:39:12 `reminders::tests::p12_due_and_active_are_disjoint` | 20:46:25 |
| 50777988112 | 468 | 322 | 12:08:22 `reminders::tests::p12_due_and_active_are_disjoint` | 12:14:13 |

Individual test gaps are seconds-to-minutes with 6–8 min per `p1x` property
test — the interpreter's known 300–600 s-per-case cost (miri.yml:47–49
comment; testing_strategy.org §10). No stalled test. libtest runs
alphabetically, so the kill always lands in the `reminders::` property
block; the modules after it (roster, settings, time, tracking,
tracking_stats) **never started in any scheduled run since 2026-11-30** — a
real Miri coverage hole, not just a red lane.

### 1.4 Per-module interpreter cost (where the minutes go)

Per-module spans (first ok → last ok) in the cancelled logs, and the green
baseline (46097759433, job 140832948136, 402 passed, test wall ~101 min):

| module | Nov 28 green | 12-07 (partial) | 12-14 (partial) | 12-21 (partial) |
|---|---|---|---|---|
| habit | 68 tests, 7.6 min | 71, 42.4 min | 71, 47.2 min | 81, 47.0 min |
| reminders | 108 tests, 72.5 min | 70, 52.2 min | 69, 43.9 min | 69, 43.2 min |
| reflection | 49, 6.6 min | 53, 8.9 min | 53, 8.2 min | 55, 9.6 min |
| recur | 67, 3.5 min | 73, 4.9 min | 73, 4.8 min | 77, 5.4 min |
| habit_time | 5, 0.5 min | 5, 3.6 min | 5, 4.5 min | 6, 5.5 min |
| tracking | 26, 3.8 min | never ran | never ran | never ran |
| tracking_stats | 10, 1.7 min | never ran | never ran | never ran |
| settings | 20, 0.16 min | never ran | never ran | never ran |
| roster / time / order / focus / reflection_stats | seconds | never ran / ran / ran / ran / ran | | |

Reminders' per-test cost is flat across the whole window (0.67 min/test on
Nov 28; 0.63–0.75 in the kill windows) — the module is the structural cost
dominator. Habit's block jumped 7.6 → 42–47 min with only +3 tests between
Nov 28 and Dec 7 (a few heavy property tests; habit carries 18 proptest
blocks today), then +10 more tests (47.0 min) after the Dec 14 feature.

### 1.5 The scope growth, commit-by-commit

- Green baseline Nov 28 (`cc25ec7af`): behavioural job passes in 103.0 min
  (17 min under the cap; the split's only green).
- 2026-11-28…11-30, `cc25ec7af..f898b6dcb` (117 domain commits): the
  mutation-survivor wave — `5173bc7e4`/`f25ae6ca3` (habit #1610),
  `0b16949ec`/`bca6d2a0b`/`61ae68bb5` (reminders/domain #1608),
  `30d8af179` (recur #1609), `8b5b886bc` (reflection #1612), … — added tests
  to exactly the behavioural modules. The very next scheduled run (46425465774,
  Nov 30) blew the cap.
- 2026-12-14 `ab7c31cb0` "feat(domain): habit board move — clock slot,
  change leg, planner, undo": +10 habit tests by Dec 21 (declared count
  443 → 445 → 468 across the three red runs).
- Today's tree (counted at `70f0b9340` with a `#[test]`/`#[rstest]` scan of
  `crates/taskboard-domain/src`): behavioural filter modules carry 467 test
  attrs (habit 81, reminders 124, recur 77, reflection 55, settings 36,
  tracking 33, tracking_stats 12, order 9, reflection_stats 9, focus 16,
  habit_time 6, roster 6, time 3) — matching the Dec 21 log's declared 468
  (+1 test_support).

### 1.6 Environment check (refuted as cause)

Three different runner images across the window — ubuntu26/20261116.202
(Nov 28 green), ubuntu26/20261129.15 (Dec 7 + Dec 14), ubuntu26/20261214.36
(Dec 21) — while per-test costs stayed flat (§1.4). The toolchain floats on
`dtolnay/rust-toolchain@nightly` (miri.yml:138 in the behavioural job; one
per job), but a toolchain-wide
slowdown would move ALL jobs, and the sibling jobs' walls show no correlated
jump. The records attribute the failure to scope growth, not environment.

### 1.7 The classifier that calls this "timeout-shape"

`scripts/lane-watch.sh:19–21` defines it: ≥2 consecutive scheduled runs
whose conclusion is not `success`, ALL `cancelled` within ~2 min of the
lane's cap (miri's cap: 120, `lane-watch.sh:63`). Duration =
`updatedAt − createdAt` (lane-watch.sh:107–109); threshold
`cap*60 − 120 s`. The three runs in the brief (120.4/120.3/120.3 min) are
cap-shaped by 6–24 s of slack — the verdict is exact, and it will read
`red timeout-shape` again on 2026-12-28 unless the behavioural job's scope
is split or its budget changed.

### 1.8 Projection for the behavioural job if unchanged

Measured Dec 21 pre-reminders spans total ~68.1 min (focus 3 s + habit
47.0 + habit_time 5.5 + order 6 s + recur 5.4 + reflection 9.6 +
reflection_stats 23 s). Reminders at today's 124 test attrs × the measured
0.67–0.75 min/test ≈ 83–93 min. Tail after reminders ≈ 6–8 min (Nov 28
values + tracking's growth 26→33 attrs). **Projected total ≈ 160–170 min —
~35–40% over the 120 cap and ~80% over the ≈90-minute headroom bar.** The
job cannot be saved by window variance; it needs a re-slice.

## 2. Diagnosis (ranked candidates)

1. **CONFIRMED — the behavioural job's scope outgrew its 120-minute
   budget** (a CI tool-policy matter, not a code bug). Evidence: §1.2–1.5
   (one job killed at its own cap in all four 10-job-era scheduled runs;
   steady progress, no hang; declared counts 402 → 443 → 445 → 468; the
   growth commit waves identified; projected 160–170 min against a 120 cap).
   The house answer is the one §10 and the miri.yml header already record:
   a measured re-slice — "move tests between jobs by editing ONLY the
   filter lists", cap stays 120 (miri.yml:55–59), every job sized with
   headroom against the ≈90-minute bar. Precedents: 526be42a9 (#1402),
   1c3d76063 (#1479).
2. **REFUTED — one test hangs or stalls under Miri.** All three logs show
   continuous completions to the kill (§1.3); the kill point moves with the
   alphabet and the week; no test is "in flight" longer than the known
   6–8-min property-test cost. There is no bug-shaped coordinate to file.
3. **REFUTED — environment cause** (runner image, toolchain download,
   nightly drift). §1.6: images changed three times with no per-test cost
   movement; toolchain setup steps succeed in ~9 s every week; the failure
   correlates with commit waves, not with any image or date boundary.

### What is decided by the records alone vs what needs a run

Decided here: the shape, the root cause, the refuted alternatives, the
per-module costs, the projection. Needs a run (CI's, never this box's): the
true walls of the re-sliced jobs — per the miri.yml header law, "the first
post-merge CI run is the true measurement"; the never-run tail (roster,
settings, time, tracking, tracking_stats) has only the Nov 28 green
baseline as its prior (~6–8 min projected, unmeasured under today's tree).
Optional earlier measurement: a `workflow_dispatch` run of miri.yml on the
PR's head branch before merge — the workflow carries the trigger
(miri.yml:10); whether to spend ~2 h of runner time on it is the
dispatcher's call (folded into ruling Q2).

## 3. The chunk cut

**Deliverable**: the behavioural job split into three jobs along the
measured seams; disjointness and completeness preserved; the workflow's
self-documenting comment updated; one stale paragraph in
`docs/testing_strategy.org` §10 corrected. Nothing else.

- **Allowed files** (the entire diff):
  - `.github/workflows/miri.yml` — replace job `miri-domain-core-behavioural`
    (miri.yml:123–147) with three jobs cloned from it (same
    `runs-on`/`timeout-minutes: 120`/`PROPTEST_CASES: "16"` env, same
    install-apt/toolchain steps, same `cargo +nightly miri setup` +
    `cargo +nightly miri test -p taskboard-domain --lib --tests --` shape),
    differing only in name and filter list:
    - `miri-domain-core-behavioural-habit` — "cargo miri (domain — core:
      behavioural: habit/time)" — filter: `habit:: habit_time:: time::`
      (measured 52.5 min worst observed, Dec 21; `time::` (3 tests,
      seconds) rides here **by necessity**: as a bare substring a `time::`
      filter in the third job would re-match every `habit_time::` test —
      libtest filters are substring matches, so the two must share a job or
      be `--skip`ped apart. Co-locating them keeps the lists disjoint by
      construction.)
    - `miri-domain-core-behavioural-reminders` — "cargo miri (domain —
      core: behavioural: reminders)" — filter: `reminders::` (projected
      83–93 min; the tightest job on the lane after the split — sized with
      headroom against the cap, comment states the lane-watch drift law
      like persistence's does, miri.yml:230–233).
    - `miri-domain-core-behavioural-rest` — "cargo miri (domain — core:
      behavioural: recur/reflection/tracking)" — filter: `focus:: recur::
      reflection:: reflection_stats:: order:: roster:: settings::
      tracking:: tracking_stats::` (measured spans total ~26 min).
    - The comment block above the jobs (miri.yml:43–74) gets a dated
      fourth-triage paragraph: the Nov 28 measurement (402 tests/103 min)
      was obsoleted in the same weekend by the mutation-survivor wave
      (#1604/#1608/#1609/#1610/#1612) and again by `ab7c31cb0`; kill
      points and per-module costs from §1.4; the disjointness note about
      `time::`/`habit_time::` substring semantics; "the first post-merge
      CI run is the true measurement; move tests between jobs by editing
      ONLY the filter lists" carried over verbatim.
    - The data job's `--skip` complement list (miri.yml:172–184) is NOT
      touched: the behavioural union is unchanged, so the complement stays
      exact (skip list miri.yml:174–184). All other jobs unchanged.
  - `docs/testing_strategy.org` §10 "The weekly job's contract" — the
    paragraph that still says the workflow "splits the sweep into four
    parallel jobs" (stale since 526be42a9/1c3d76063, untouched by them) is
    brought current: ten→twelve per-family jobs, the PROPTEST_CASES caps
    table row for the behavioural family (16), and one line pointing at the
    2026-12-24 measurement as the fourth triage's basis.
- **Explicit non-goals**: no cap raised (the recorded decision "the cap
  stays 120 — a raise is the fallback and is not needed" stands); no
  PROPTEST_CASES change on any job; no change to the `miri-state`,
  persistence, board_move, undo-substrate, data, days/find, command,
  pipeline, props jobs or their env blocks; no lane-watch change (its
  classifier and cap table are correct as written); no test renamed,
  weakened, gated, or skipped; no Rust change of any kind; no
  mutation-testing work (AGENTS.md §10: mutations only in dedicated
  mutation chunks).
- **Verification gates** (all cargo-free except the union check; this lane
  never builds — the pre-commit hook's clippy step is skipped by design on
  it):
  1. `python3 -B scripts/check-workflows.py --self-test` — baseline ALL
     PASS (18 fixture suites), must stay ALL PASS.
  2. `python3 -B scripts/check-workflows.py` — baseline clean (8 workflows,
     3 composite actions), must stay clean.
  3. Filter-list union/disjointness check (the chunk's only Rust-adjacent
     step, native compile, no miri):
     `scripts/memory-gate.sh cargo test -p taskboard-domain --lib --tests -- --list`
     (through the gate: it compiles), then a throwaway check (never
     committed) that (a) every listed test matches at most one of the four
     behavioural-family filters — habit/time, reminders, rest, and the
     data-complement set — and (b) no test matches zero of all job filters
     except those the data job claims by complement. This is the mechanical
     stand-in for the "disjoint AND complete by construction" property the
     workflow comment promises (miri.yml:168–172), until CI's first run
     proves it on real walls.
  4. `bash scripts/lane-watch.sh --self-test` — baseline ALL PASS; guards
     the timeout-shape fixtures the lane's verdict depends on.
- **PR shape**: one branch = this lane's branch; one commit
  `ci(miri): re-slice the behavioural job along the 2026-12-24 measurement (#1849)`
  carrying both files (commit hygiene: a `ci` commit may carry its normative
  docs update — the paragraph is the budget justification §10 requires
  "recorded in the PR that moves it"). PR body: Closes #1849; relates to
  #2363 (state-job headroom, untouched by this PR). Merge class: normal —
  no goldens, no UX surface, no render review, no keyboard review; required
  CI checks apply as for any PR (the full ci.yml suite runs on the PR and
  is the real gate; SonarCloud sees no new `.rs` lines).
- **Post-merge validation**: the next scheduled run (Monday 2026-12-28
  03:00 UTC) or, if the dispatcher elects ruling Q2's option (a), a
  `workflow_dispatch` validation run on the PR head before merge. Expected
  green shape: twelve success jobs, habit/time ≈ 55 min, reminders ≈
  85–95 min, rest ≈ 30 min; lane-watch flips to `green fresh` on the
  following Monday 06:00 run.

## 4. Stage prompts

**Shared execution model — binding for every stage (verbatim):**

**Long-command discipline** *(binding for every chunk, every stage —
full law: `docs/agent_dispatch.org`)*: a subagent is killed after ~600s
without observable activity, so long silent commands kill working agents.

1. *The coverage trio never runs inside a subagent*: a stage-2/stage-3
   agent's gate is the pre-commit hooks (automatic) plus
   `scripts/run-quality-gates.sh cargo nextest run --workspace`
   (flock-safe, ~4–6 min; background + poll with useful work between
   polls if needed). The dispatcher runs the full AGENTS §10 suite in its
   own session between stage 2's landing and stage 3's ship; CI's Code
   Coverage check runs it authoritatively on the PR.
2. *Stage 3's scope ends at PR-open*: the stage-3 agent rebases, reviews,
   fixes, pushes, opens the PR, and reports — it does NOT watch CI. The
   dispatcher owns `gh pr checks --watch`, the `mergeStateStatus CLEAN`
   verification, teardown, and at-merge issue closures.
3. *Any command a subagent expects to exceed ~5 minutes runs
   backgrounded* with short interleaved polls and useful work between
   polls — and the agent commits all landed work BEFORE any wait.
   *Flock deferral (#879)*: when the gate lock is contended and no other
   useful work remains, never block — commit all landed work, report
   "gate deferred: lock held by <holder>", and end the stage; the
   dispatcher runs the gate.
4. *Stage prompts restate this discipline verbatim* (an agent that must
   find it in another file will not carry it).
5. *Dispatcher stage-exit verification*: before dispatching stage N+1,
   the dispatcher verifies stage N's landed state in the worktree
   (commits present, tree clean, gate evidence re-runnable). A stalled
   or quota-cut stage is completed from its landed commits or resumed
   with a state-check message — never re-dispatched blind.
6. *Resource law (concurrency cap + memory gate)*: at most **3 concurrent
   work-performing agents per box**, staggered ≥3 minutes apart; the
   **dispatcher's full §10 suite counts as ONE slot toward the ≤3 cap**;
   docs-only stages count toward the cap (their commits trigger hook
   builds). Any real build (>~1 min) and the pre-commit hook's clippy step
   route through `scripts/memory-gate.sh`; self-capped long runs route
   `--preflight` only; never hold the gate lock across a multi-hour run.
   Gate deferral follows item 3. *Mutations only in dedicated mutation
   work* (operator ruling 2026-12-16): stage-2 and stage-3 agents never
   run `cargo mutants`.
0. **Every stage, every agent**: out-of-scope findings become `backlog:`
   GitHub issues (or comments on existing ones) the moment they are
   discovered, without asking (AGENTS §7 standing authorization). "No
   push / no PR" governs git refs only — never issues.

**Chunk-specific discipline for THIS chunk (binding, restated in both
prompts)**: THIS CHUNK IS WORKFLOW+DOCS ONLY — NO `.rs` FILE MAY BE
EDITED, AND NO `cargo miri` RUN OF ANY SIZE MAY BE STARTED (the Miri lane
is CI-only; the true measurement is the first post-merge CI run). The one
allowed cargo command is the native, gate-wrapped `--list` union check of
§3 gate 3. Never `gh workflow run` / `gh run rerun` — triggering runs is
the dispatcher's alone.

### Prompt 4.1 (implementation)

```text
You are the stage-2 IMPLEMENTATION agent for the #1849 miri-lane chunk ("re-slice the behavioural job", branch ci/miri-lane-timeout-shape-2026-12-24) in the worktree /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-ci-miri-lane-timeout-shape-2026-12-24 (recreate it on that branch if missing; never on main; if that branch's PR already landed, use <branch>-v2 per AGENTS §8). THE CWD TRAP: your shell resets cwd on every command — every command starts with: cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-ci-miri-lane-timeout-shape-2026-12-24 &&

1. Read, in order: /var/tmp/tbdisp-verify/AGENT-RULES.md, .artifacts/templates/stage-digests/implementer.md, AGENTS.md, the plan .artifacts/plans/2026-12-24-miri-lane-timeout-shape-plan.md (§3 The chunk cut and §4 are normative), docs/testing_strategy.org §10, and .github/workflows/miri.yml (the whole file, including the comment blocks).

2. LONG-COMMAND DISCIPLINE (binding, from the plan §4 shared execution model): a subagent is killed after ~600s without observable activity. (i) The coverage trio never runs inside a subagent — your gate is the pre-commit hooks plus this chunk's §3 gates; the dispatcher owns the full §10 suite and CI's Code Coverage check is the oracle. (ii) Your scope ends at handoff — no push, no PR; stage 3 ships. (iii) Any command you expect to exceed ~5 minutes runs backgrounded with useful work between polls; commit all landed work BEFORE any wait; when the gate lock is contended and no other useful work remains, never block — commit, report "gate deferred: lock held by <holder>", end the stage. (iv) Every cargo invocation routes through scripts/memory-gate.sh — but for THIS chunk the ONLY allowed cargo command is the native union check of §3 gate 3; NO cargo miri, NO other build. (v) Never run cargo mutants (operator ruling 2026-12-16). (vi) Never trigger a workflow run (no gh workflow run, no gh run rerun) — the dispatcher owns run triggering.

3. CHUNK-SPECIFIC HARD RULES: this chunk edits EXACTLY TWO files — .github/workflows/miri.yml and docs/testing_strategy.org §10's "The weekly job's contract" paragraph. NO .rs file may be touched; NO test renamed/weakened/gated/skipped; NO change to any other job, to any timeout-minutes (all stay 120), to any PROPTEST_CASES (all stay as-is), to the data job's --skip complement list (miri.yml lines ~172–184), or to scripts/lane-watch.sh. Split the behavioural job into the three jobs exactly as the plan §3 spells them (names, filter lists, the time::-with-habit_time:: co-location, the dated fourth-triage comment block with the measured numbers). Quote the measurement in the YAML comments and the docs paragraph — every number with the run id it came from (plan §1).

4. Gates, in order, before committing: python3 -B scripts/check-workflows.py --self-test (ALL PASS); python3 -B scripts/check-workflows.py (clean); bash scripts/lane-watch.sh --self-test (ALL PASS); then the union check — scripts/memory-gate.sh cargo test -p taskboard-domain --lib --tests -- --list (native, through the gate; if the gate defers, commit landed work and report the deferral) — and a throwaway python check (scratch under /var/tmp, NEVER committed) proving every listed test matches at most one behavioural-family job's filter and no test matches zero filters outside the data job's complement. Report the check's numbers (total tests, per-job match counts).

5. Commit as ONE commit: ci(miri): re-slice the behavioural job along the 2026-12-24 measurement (#1849) — body summarising the diagnosis (one job at its 120-min cap in every scheduled run since 2026-11-30; steady progress, no hang; 402→468 declared tests; growth = the mutation-survivor wave + ab7c31cb0) and naming the gates that passed with their counts. Never --no-verify; in this never-built docs-only lane the hook's clippy step is skipped by design. git status --short must be clean afterwards.

6. Backlog issues: open/comment on `backlog:` GitHub issues autonomously for any out-of-scope finding (AGENTS §7 standing authorization) — list the numbers in your report. #2363 (state-job headroom) already exists — comment new facts there instead of duplicating.

Report: the diff shape (files + line counts), per-gate results with counts, the union check's numbers, any deviation from the plan and why.
```

### Prompt 4.2 (review)

```text
You are the stage-3 REVIEW agent for the #1849 miri-lane chunk (branch ci/miri-lane-timeout-shape-2026-12-24) in the worktree /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-ci-miri-lane-timeout-shape-2026-12-24. THE CWD TRAP: every command starts with: cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-ci-miri-lane-timeout-shape-2026-12-24 &&

1. Read /var/tmp/tbdisp-verify/AGENT-RULES.md, .artifacts/templates/stage-digests/reviewer.md, AGENTS.md, the plan .artifacts/plans/2026-12-24-miri-lane-timeout-shape-plan.md, and the stage-2 evidence block the dispatcher forwards to you. Do NOT re-run what the evidence block already proves unless you doubt a specific result — then name the doubt and re-run that one thing.

2. Begin by rebasing onto main: git fetch origin --prune; rebase the branch onto origin/main (resolve only real conflicts); push --force-with-lease if history was rewritten.

3. Review the full post-rebase diff (git diff origin/main...HEAD) against the plan §3. FUNCTIONAL TRAPS, named: (a) the filter lists must be disjoint AND complete — the union of the three new behavioural filters must equal the old single job's eight-module family exactly (focus recur habit habit_time tracking tracking_stats reflection reflection_stats reminders roster settings time order — every test of those modules matched by exactly one job, habit_time matched only by the habit/time job, nothing else matched); (b) the data job's --skip list and every other job's env/timeout/steps must be byte-identical to before (no PROPTEST_CASES drift, no timeout-minutes drift — all 120); (c) the time:: substring trap: a bare time:: filter must NOT appear in the rest job; (d) no .rs file in the diff; no test touched; (e) every measured number in the new YAML comments and the docs paragraph matches the plan §1 tables with its run id; (f) the workflow lint and self-tests pass on the post-rebase tip.

4. Evidence & artefact mandate (docs-only chunk): every factual claim in the diff carries evidence (the run id / file:line it was read from); no scratch, no logs, no throwaway scripts land — the PR diff is exactly the two allowed files. Repo hygiene: confirm git status --short is clean and /var/tmp scratch stayed out of the tree.

5. Re-run the gates that apply (all cargo-free for this chunk): python3 -B scripts/check-workflows.py --self-test; python3 -B scripts/check-workflows.py; bash scripts/lane-watch.sh --self-test. The workspace suite is NOT re-run locally: the diff touches no Rust; CI runs it authoritatively on the PR. If stage 2's union check is not in the evidence block, re-run it exactly as §3 gate 3 spells it (through scripts/memory-gate.sh; defer per the flock rule if the lock is held).

6. Fix every finding on the branch (amend/reword — never duplicate-subject fixups). Do NOT weaken the plan's constraints to make a finding go away; a real conflict between the measured numbers and the plan is reported, not papered over.

7. Ship: push the branch, open the PR to main with gh. PR body: title ci(miri): re-slice the behavioural job along the 2026-12-24 measurement; Closes #1849; names #2363 as related, untouched by this PR; quotes the diagnosis (one job at its cap; no hang; scope growth) and the expected first-post-merge shape. Then STOP — your scope ends at PR-open. The dispatcher owns gh pr checks --watch, the mergeStateStatus CLEAN verification, teardown (git -C /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-<branch> worktree removal is anchored at the main checkout by the dispatcher), and at-merge issue closures. Never merge; never touch main; never trigger a workflow run.

8. Backlog issues: open/comment on `backlog:` issues autonomously for any out-of-scope finding (AGENTS §7); list the numbers.

Report: verdict, findings (functional + mandate), what you fixed, PR URL, confirmation the diff is exactly the two allowed files, worktree state. Never watch CI.
```

## 5. Needs a ruling

**Q1 — the remedy shape (a CI tool-policy change: lane scope/wiring).**
1. (Recommended) Re-slice the behavioural job into the three jobs of §3
   (habit/time ≈ 55 min, reminders ≈ 85–95 min, rest ≈ 30 min; cap stays
   120; PROPTEST_CASES untouched). Consistent with the recorded decisions
   in miri.yml:55–59 and testing_strategy.org §10; kills the kill-point,
   restores the never-run tail's coverage; worst projected job ≈ 95 min
   holds ~21% margin — inside the precedent range the probe already
   accepted (pipeline's kept cap-2 worst was 111 min ≈ 7%).
2. Raise the behavioural job's `timeout-minutes` 120 → 180 only. One-line
   change, but it reverses the recorded decision "the cap stays 120 (a
   raise is the fallback and is not needed)" and rewards unbounded scope
   growth — the projected 160–170 min would leave ~8% margin at 180 and
   the lane-watch cap table (lane-watch.sh:63) would need the same edit.
   Named as a tool-policy reversal for the operator.
3. Lower `PROPTEST_CASES` 16 → 8 on the behavioural job. Halves property
   cost (~40 min saved) but weakens the sweep; §10 says caps are budget
   statements moved only with measured justification — and no measurement
   exists for 8 on these modules.
4. Narrow the scope (drop modules from the Miri sweep). Weakens the
   memory-safety sweep §10 exists for; rejected.
*Nothing in any option changes anything a user of the app can see — the
chunk is CI wiring and docs only.*

**Q2 — pre-merge validation run (dispatcher-owned; spend or not).**
1. (Recommended) Let the next scheduled run (Mon 2026-12-28 03:00 UTC) be
   the true measurement; merge on green CI as usual. Zero extra runner
   cost; risk: if the reminders projection is off, one more red week
   (lane-watch comments it on #1849 automatically).
2. A `workflow_dispatch` run of miri.yml on the PR head branch before
   merge (~2 h of hosted-runner time across the new jobs) proves the
   walls a week earlier. Costly but removes the last unknown (the
   never-run tail's real cost).
*No user-visible effect either way.*

**Q3 — the state-job headroom creep (already filed as #2363; scope
boundary only).**
1. (Recommended) Keep it out of this chunk; a measured follow-up per §10's
   own law decides between a state case-cap probe (128 vs 64) and a state
   re-slice. This chunk touches nothing in `miri-state`.
2. Fold a state fix into this chunk. Rejected: mixes two measured-budget
   decisions into one PR and hides each behind the other.
*No user-visible effect.*

## 6. Completion bookkeeping

- Stage 3's PR closes #1849 on merge (`Closes #1849` in the body); the
  dispatcher performs the at-merge closure and the lane-watch confirmation
  (the first Monday verdict table should read `miri.yml green fresh`).
- #2363 stays open (state-job headroom follow-up; explicitly not
  dispatched here).
- Deliberately not dispatched: any PROPTEST_CASES or timeout changes
  (rejected by §5 Q1/Q3), any mutation-testing work (AGENTS.md §10 ban for
  stage agents), any Rust/test change, any lane-watch change.
- Scratch discipline: the raw run JSONs and logs this plan was measured
  from live under `/var/tmp/tbdisp-1849-plan/` and must never be
  committed; the plan's tables are the durable record.
