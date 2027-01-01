# [Plan] CI Cycle-Time Strategy — research, evaluation, and a tiered-lane proposal for operator acceptance

- **Date**: 2027-01-01
- **Kind**: design round — **no code in this commit**. Measures the
  current CI and local pipeline, researches how other teams live with a
  suite this size, evaluates every option (the operator's four
  brainstorm ideas first), and proposes a phased implementation. The
  phases (§6) are chunked from here once the operator answers §9.
- **Origin**: the operator's 2027-01-01 request ("we need a new strategy
  for managing our local tests required for committing / pushing, CI
  jobs, merges into main, feature branches … better suited to the
  current size of the test suite, the length that runs take, and the
  unreliability of GitHub jobs"), with four brainstorm ideas to
  evaluate and an explicit ask to research what other teams do.
- **Target**: `.github/workflows/ci.yml`, `benchmark.yml`,
  `dependabot.yml`, the `protect-main` ruleset (operator-owned),
  `scripts/coverage-quarantine-profraw.sh`, new gate scripts under
  `scripts/`, the `harness/` package's PR/merge verbs, and the law
  files (`AGENTS.md` §7–§10, `docs/agent_dispatch.org`,
  `docs/testing_strategy.org`). No crate is touched.
- **Branch / worktree**: none. This plan is written in the main
  checkout as an untracked artefact beside the other 2027-01-01
  artefacts; it lands with the first implementation PR or a `docs/`
  PR. The measurement scripts were scratch (`/tmp/tb-ci-analysis/`,
  not committed); §1 states the method so every number is reproducible
  with `gh` alone.
- **Status**: RULED 2027-01-01 (§9) — Q2, Q3, Q4, Q5, Q6, Q8 and
  Q10 accepted as recommended; Q7 and Q9 amended; **Q1 accepted after
  the fuller rationale** (§5.2): option (a) now — non-strict required
  checks with `main`'s post-merge run as the authority — and the
  harness merge queue as phase 5. Phases 0–3 are implemented in #2501
  (phase 3's `harness gates affected` verb is the one item left for a
  follow-up: the harness command classifier already allows the
  script form `scripts/run-quality-gates.sh cargo nextest run
  $(scripts/affected-crates.sh)`, so the verb is a convenience, not a
  gate).
- **Does a user see it**: no. **Does any option change what CI or a
  hook rejects**: yes — Q1 (the merge policy), Q2 (which checks are
  required), Q3 (what a stage agent must run locally) each change a
  gate by design; everything else only changes how much CI runs.

## 0. Summary

**The problem is not the test suite.** The 7,522 tests run in 4–5
minutes on a 4-vCPU runner. The time goes to *compiling*, to
*queueing for runners*, and to *re-running CI that answers a question
nobody is waiting on*:

- Whole CI-run wall clock (59 runs, 2026-12-22 → 2027-01-01): median
  **27 min**, p75 **48**, p90 **87**, max **301**. The tail is queue
  delay: jobs waited 17–95 minutes for a runner in 16 of the 59 runs.
  The Free plan allows **20 concurrent jobs**; a weekly burst of ~10
  Dependabot PRs × 8 jobs = 80 jobs queues behind itself by arithmetic.
- **57 of the last 100 merged PRs touched no Rust at all** (harness,
  docs, CI scripts) and still ran all 8 jobs, including the 20–30 min
  coverage job. 19 of the 22 PRs merged between 12-29 and 01-01 were
  non-Rust.
- Warm, the required *Test Execution* job spends ~8.5 min compiling
  workspace test targets, ~4.5 min running tests, ~2 min on doctests.
  The required *Code Coverage* job (19–31 min, the critical path)
  spends only 12–16 min building and running under instrumentation and
  **6–14 min merging 7,840 profile files — twice**.
- The Actions cache is at its **10.26 GB ceiling**. PR runs save
  entries only their own PR can read (3.5 GB of them at the time of
  measurement), which pushes `main`'s entries out of the budget; and
  any run whose Cargo.lock differs from the newest saved entry — every
  Dependabot PR — rebuilds all **570** third-party crates, because
  `rust-cache` discards a prefix-restored `target/` by design. In the 8
  sampled runs, 5 rebuilt all 570.
- Strict "branch must be up to date" + merge-on-green means **1.88 CI
  runs per PR** (201 runs for 107 PRs; every run maps to a distinct
  pushed head, i.e. a rebase push), plus a duplicate 8-job run after
  every merge, plus a 14–19 min benchmark job after every merge.

**The proposal — four lanes, each answering one question for one
waiter** (§5):

| Lane | Question | Who waits |
|---|---|---|
| L0 local, per commit / hand-off | "is this commit sane?" | the agent (seconds–minutes) |
| L1 PR, **required**, target ≤ 15 min warm | "does this change build, lint and pass the full suite?" | merge-on-green |
| L2 `main`, post-merge, **the authority** | "is the integrated result healthy?" | nobody — failures file issues and pause merges |
| L3 release gate / L4 scheduled | "is this releasable?" / deep checks | the release / nobody |

Concretely: shed demand first (Dependabot grouping, path-aware build
jobs, non-required jobs off the PR lane, main-only cache saves,
benchmark only when Rust changes), fix the coverage job's double
merge, drop "up to date" from the ruleset so a PR merges on its own
green L1, make the post-merge `main` run the authority with automatic
issue filing and a "no merges while `main` is red" guard, and replace
the local full-suite gate with clippy + the tests of the affected
crates (the full suite stays the CI oracle).

Expected effect (estimates, basis in §7): runner demand roughly
**−65 %**, PR runs per PR 1.88 → ~1.0–1.2, non-Rust PR wall time
18–31 min → ~8 min on 2 jobs, Rust PR wall time 19–31 min → ~15 min
when the cache is warm, and the queue tail gone with the demand.

**Your four brainstorm ideas, verdicts** (§4.1): (1) local coverage
runs — *already done* by the 2026-12-04 ruling; only §10's text still
prints the trio. (2) local affected-tests gate — *adopt*, with the
honest caveat that the saving is minutes, not tens of minutes: compile
and lock contention dominate locally, not test-run time. (3) milestone
branch — *not needed*: it adds a branch level to the same rule change
(§5.2); the speed comes from the rule change alone (Q1a), and a fully
verified `main` comes back through the harness merge queue ruled for
in Q7. (4) a process that turns integration-branch CI
results into issues — *adopt*: `lane-watch` already does exactly this
for the scheduled lanes; extend it to `main`'s CI and add the merge
guard.

## 1. Measurements

Method: `gh run list --workflow CI` (300 runs) and
`gh api repos/D4id4los/taskboard/actions/runs/<id>/jobs` for per-job
`started_at`/`completed_at` (queue delay = job start − run creation);
`gh run view --job <id> --log` for compile/test markers;
`gh api repos/…/actions/caches` for the cache inventory;
`gh pr list --state merged --json …` + `gh pr view --json files` for
the PR mix; `gh api repos/…/rulesets/24679930` for the protection
rules. Window 2026-12-22 → 2027-01-01 unless stated.

### 1.1 Whole-run wall clock and queue (59 completed `CI` runs)

| statistic | minutes |
|---|---|
| min / p25 | 18.0 / 20.4 |
| **median** | **26.6** |
| p75 / p90 | 47.5 / 86.9 |
| max | 301.2 |

Runs above 40 min wall: 16 of 59. In every one of them the slowest
job spent 20–95 min *queued* (one outlier: 279 min). The queue
windows coincide with (a) the weekly Dependabot burst — 9–10 cargo PRs
opened within minutes, each spawning 8 jobs — and (b) several chunks
in flight at once. Median queue delay is ≤ 0.3 min; the tail is our
own demand against the 20-job cap, not a GitHub outage.

### 1.2 Per-job run time (all 59 runs; medians)

| job | required? | median run | observed range |
|---|---|---|---|
| Code Coverage | yes | **21.8 min** | 1.4 – 33.0 |
| Test Execution | yes | 16.2 min | 3.2 – 21.7 |
| Code Quality & Linting | yes | 11.7 min | 3.0 – 45.1 |
| Foreign-target compile smoke | no | 5.8 min | 3.3 – 45.1 |
| MCP Harness Smoke | no | 3.4 min | 2.4 – 45.1 |
| MSRV Check | yes | 2.4 min | 1.6 – 5.6 |
| SonarCloud Analysis | no | 1.6 min | ≤ 2.3 |
| Security & License Audit | yes | 0.5 min | 0.3 – 0.6 |

Three of eight jobs (37.5 % of every PR's queued jobs) are not
required.

### 1.3 Inside the jobs (step timings, 8 runs read line by line)

- **Test Execution** (warm-cache runs): *Run Tests* 12.8–14.8 min, of
  which `nextest` reports **184–332 s** (median ~270 s) of test
  execution — the other **~8.5 min is compiling** the workspace's test
  targets (8 libs + lib unittest harnesses, 40 integration-test
  binaries, 3 examples, 3 benches). *Run Doc Tests* a further 1.6–2.2
  min for **6 doctests**. Setup + cache restore ~1 min.
- **Test run shape** (one warm run): 7,522 tests, per-test sum 1,005 s
  vs 252 s wall (4.0× on 4 vCPUs); median 12 ms; 137 tests ≥ 1 s
  account for 50 % of test time, 19 tests ≥ 5 s for 28 %. By binary:
  `taskboard-ui-slint` 529 s + `taskboard-app` 268 s = 79 % of all
  test time. The 10 s shutdown-budget quantization found on 2026-11-19
  is largely gone (8 tests ≥ 9.9 s remain, 207 s).
- **Code Coverage**: *Run Coverage Test Phase* 12.4–16.1 min (nextest
  under instrumentation 269–333 s); *Quarantine Corrupt Profile Files*
  **2.7–10.5 min**; *Generate Coverage Report* 3.0–3.6 min. The
  quarantine step is a full `llvm-profdata merge` of **7,838–7,926
  `.profraw` files** used as a validity probe; the report step then
  merges the same files again inside `cargo llvm-cov report`.
- **Code Quality & Linting**: *Run Clippy* 3.5–6.5 min; *sqlx Offline
  Cache Freshness* (`scripts/sqlx-prepare.sh --check`) **3.1–4.9 min**
  — a second check-build on every PR; the ~20 script/harness fixture
  tests ~6–7 min in total.

### 1.4 Cache inventory and hit classes

- 783 cache entries, **10.26 GB** total (the per-repository limit is
  10 GB; GitHub evicts least-recently-used entries above it). By owner:
  coverage 4 entries / 4.49 GB, check 3 / 1.83 GB, ui-mcp-smoke 0.90,
  test 0.83, benchmark 0.69, msrv 0.64, mutants 0.24, sccache 771
  entries / 0.65 GB (the benchmark lane).
- Of those, **3 coverage + 2 check entries (3.5 GB) are scoped to open
  Dependabot PRs** (`refs/pull/…/merge`). GitHub's documented scoping:
  a PR run reads caches of its branch and the default branch; a cache
  a PR run *writes* is visible only to that PR's own re-runs. They
  still count against the 10 GB budget — they only evict.
- `Swatinem/rust-cache` keys are `<prefix>-<job>-<os>-<arch>-<env
  hash>-<lock hash>`; the restore key is everything except the lock
  hash, and **on a non-exact (prefix) restore the action pre-cleans
  the restored `target/` before the build** — by design it does not
  trust artifacts built against a different lock (`src/restore.ts`,
  read 2027-01-01). In 8 sampled Test Execution jobs: a **full-key
  restore rebuilt 0 third-party crates** (3 runs); a **prefix restore
  or a miss rebuilt all 570** (5 runs, +~3 min; the coverage job's
  cold variant rebuilds 621). Prefix restores come in two shapes:
  Dependabot PRs (their lock never has an entry) and same-lock PRs that
  ran in the ~20-minute window before `main`'s post-merge run had saved
  the new lock's entry. The `main` push at 2027-01-01 18:15 was an
  outright miss in all four build jobs — eviction.
- No `rust-cache` use carries `save-if`; only one CI job has a
  `timeout-minutes` (the default is 360).

### 1.5 PR mix, runs per PR, latency

- 100 merged PRs (12-22 → 01-01): **43 Rust-touching, 57 not**. The
  non-Rust share is recent and structural (the harness work): 19 of 22
  in the last four days.
- 201 PR CI runs over 107 PR branches: mean **1.88**, 75 branches
  with exactly 2; 12 cancelled, 8 failed. Every run maps to a distinct
  head SHA — the second run follows a re-pushed head (the harness's
  "rebase first" reconcile, or a fix-up), not a re-run of the same
  SHA. PR runs consumed 5,765 wall-minutes; 99 `main`-push runs 2,616.
- Open → merge, 120 merged PRs: median **187 min**, p75 412, p90 634,
  min 20 (includes operator/dispatcher waiting, not only CI; the floor
  is one CI run).
- Merge density: 26 / 46 / 26 PRs on 12-22 / 12-23 / 12-24 — each
  merge invalidated every other open PR under the strict policy.

### 1.6 Local lane (from the law files and the 2026-11-19 reports)

- Box: 16 cores, 30 GiB; heavy-command concurrency is exactly 1 (the
  memory gate's lock); ≤ 3 agents.
- Per Rust commit: `cargo clippy --workspace --all-targets` through the
  gate. Per stage hand-off: `cargo nextest run --workspace` under the
  gates lock — 4–6 min warm; a never-built branch target dir costs
  **7.5–8.5 min** of cold compile (the dispatcher's pre-warm, 27–33 GB
  per lane, #2436).
- Local coverage runs are already banned (operator ruling 2026-12-04,
  `docs/agent_dispatch.org` §2); `AGENTS.md` §10 still prints the
  three-command trio as a "diagnose only" block.
- Already landed from the 2026-11-19 runtime analysis: lld
  (`.cargo/config.toml`), test-binary consolidation 98 → 40,
  `debug = "line-tables-only"`, scheme-D branch target dirs
  (`.artifacts/plans/2026-11-19-build-cache-ruling.md`).

## 2. Diagnosis — the causal chain, ranked

1. **Demand against a 20-job cap.** 8 jobs/PR × (57 % non-Rust PRs
   that need none of the build jobs) + Dependabot bursts (80 jobs) +
   duplicate post-merge runs + a benchmark per merge + 1.88 runs per
   PR. This produces the p75–p90 tail that makes the pipeline
   "unworkable"; it is also self-reinforcing: queued jobs hold their
   cache entries longer and more PRs run cold.
2. **Cache eviction and rust-cache's design.** PR-scoped entries at a
   10 GB ceiling evict `main`'s; and `rust-cache` discards a
   prefix-restored `target/` (a lock that differs from the saved
   entry's) before the build, by design. Result: prefix hits and
   misses → 570-crate rebuilds (+3 min per build job, +5 in coverage)
   → longer jobs → more queueing.
3. **Compile-bound jobs on 4 vCPUs.** Inherent at this workspace size
   (~360k LOC src, ~200k LOC tests, ~55 codegen units for a test
   build); the remaining levers are modest (§4.3).
4. **The coverage job's duplicated profile merge** — 6–14 min of the
   critical path answers nothing twice.
5. **Strict up-to-date + merge-on-green** — every merge costs each
   in-flight PR a rebase push and a full re-run.
6. **Everything is required, so nothing can be skipped** — a docs PR
   waits for an instrumented test build.

## 3. Research brief — what other teams do

Sources and verification level are in §3.1. The short version:

- **Batched or non-strict merging is the industry's answer to "every
  merge invalidates every PR."** Bors (the Rust project) batches
  approved PRs into rollups and tests the *merged result* once; Zuul
  speculatively tests each change on top of the queue ahead of it;
  GitLab merge trains and GitHub's merge queue do the same
  commercially. GitHub documents its merge queue as giving "the same
  benefits as *Require branches to be up to date* … but does not
  require a pull request author to update their pull request branch."
- **Fast presubmit, exhaustive postsubmit.** Google runs small, fast
  tests before submission and the expensive suites after
  (SWE book ch. 23; Potvin & Levenstein 2016). Meta's predictive test
  selection runs about a third of tests presubmit and relies on
  **postsubmit testing as the safety net** (Machalica et al., ICSE-SEIP
  2019). Chromium auto-reverts culprit changes found postsubmit.
  The recurring shape is: *fast required PR checks + authoritative
  post-merge CI + automatic issue/revert — not "every PR waits for
  everything."*
- **Integration branches have a documented failure mode.** GitFlow's
  `develop` drifts from `main` and finds conflicts late; the
  mitigations are a short cycle, automatic issue filing on red, and
  revert-first — i.e. exactly the properties a merge queue gives for
  free.
- **Test selection at our scale is crate-level.** Build-graph-boundary
  selection (Bazel target determination, Pants `--changed-since`, Uber's
  affected-target computation) is the cheap, reliable form; for Cargo
  the boundary is the crate and its workspace dependents. ML-style
  selection (Meta, Salesforce) is not worth building for 7,500 tests.
- **Dependency updates are a batched train** (Dependabot groups,
  Renovate batching) so dependency PRs never compete with feature CI.
- **Flakes are quarantined, not retried ad hoc**: Google marks a test
  flaky, pulls it from presubmit, and reserves reruns for tests
  explicitly marked flaky (~1.5 % of runs flaked in 2016). `nextest`
  has first-class support (`retries`, FLAKY as a distinct outcome).
- **GitHub platform facts that bound the design**: Free plan = 20
  concurrent jobs; `ubuntu-latest` on public repos = 4 vCPU / 16 GB;
  larger runners need Team/Enterprise; **the merge queue is available
  only for org-owned public repos** (this is a user-owned repo);
  skipped jobs satisfy required checks (a workflow skipped by `paths:`
  does not); PR-run cache writes are PR-scoped.
- **Rust tooling facts that bound the design** (read in the tools'
  sources and docs): `rust-cache` keys on Cargo.lock + manifests and
  pre-cleans on a prefix restore; `cargo llvm-cov report` always
  re-merges and has no pre-merged-profile input; the `%m` profile
  pattern collapses per-process files (cargo-llvm-cov #456); nextest
  has no doctest support and no native "changed tests" filter — the
  community pattern is changed crates + workspace dependents from
  `cargo metadata`, then `-p`/`deps()` selection; `cargo nextest
  archive` exists for build-once-run-elsewhere; sccache's GitHub-cache
  backend is GA but caches rlibs only and writes one cache entry per
  object.

### 3.1 Sources

- GitHub docs, read 2027-01-01: [Actions limits](https://docs.github.com/en/actions/reference/limits),
  [GitHub-hosted runners](https://docs.github.com/en/actions/reference/runners/github-hosted-runners),
  [Dependency caching](https://docs.github.com/en/actions/reference/workflows-and-actions/dependency-caching),
  [Events that trigger workflows](https://docs.github.com/en/actions/using-workflows/events-that-trigger-workflows),
  [Managing a merge queue](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/configuring-pull-request-merges/managing-a-merge-queue),
  [Troubleshooting required status checks](https://docs.github.com/en/pull-requests/how-tos/merge-and-close-pull-requests/troubleshooting-required-status-checks),
  [Dependabot options reference](https://docs.github.com/en/code-security/working-with-dependabot/dependabot-options-reference),
  [Optimizing PR creation](https://docs.github.com/en/code-security/tutorials/secure-your-dependencies/optimizing-pr-creation-version-updates).
- Merge-queue availability (org-owned only), quoted from the docs in
  [community discussion #51483](https://github.com/orgs/community/discussions/51483)
  — the sentence did not render in a direct fetch of the docs page;
  confirm with GitHub before relying on it for Q7.
- Rust Forge, [Rollups](https://forge.rust-lang.org/release/rollups.html)
  (read); Machalica et al., [Predictive Test Selection](https://arxiv.org/abs/1810.05286)
  (read); Google SWE book, [ch. 11 Testing Overview](https://abseil.io/resources/swe-book/html/ch11.html),
  [ch. 23 Continuous Integration](https://abseil.io/resources/swe-book/html/ch23.html)
  (cited via search excerpts — figures marked UNVERIFIED in the
  research notes); [Test Sizes](https://testing.googleblog.com/2010/12/test-sizes.html)
  and [Flaky Tests at Google](https://testing.googleblog.com/2016/05/flaky-tests-at-google-and-how.html)
  (second-hand); Zuul, [pipeline docs](https://acmegating.com/docs/zuul/latest/config/pipeline.html);
  nextest, [retries](https://nexte.st/docs/features/retries).
- Tooling, read 2027-01-01: [Swatinem/rust-cache](https://github.com/Swatinem/rust-cache)
  (`src/config.ts`, `src/restore.ts`, `src/cleanup.ts`, README);
  [cargo-llvm-cov README](https://github.com/taiki-e/cargo-llvm-cov) and
  [issue #456](https://github.com/taiki-e/cargo-llvm-cov/issues/456)
  (`%m` profile sizes); nextest, [selecting tests](https://nexte.st/docs/selecting),
  [archiving](https://nexte.st/docs/ci-features/archiving),
  [doctest issue #16](https://github.com/nextest-rs/nextest/issues/16);
  [cargo profiles](https://doc.rust-lang.org/cargo/reference/profiles.html)
  and [environment overrides](https://doc.rust-lang.org/cargo/reference/environment-variables.html);
  [llvm-profdata](https://llvm.org/docs/CommandGuide/llvm-profdata.html);
  [sccache Rust notes](https://github.com/mozilla/sccache/blob/main/docs/Rust.md);
  [Codecov carryforward flags](https://docs.codecov.com/docs/carryforward-flags).
- In-repo evidence: `.artifacts/reports/2026-11-19-build-test-runtime-analysis-report.md`,
  `.artifacts/plans/2026-11-19-build-cache-ruling.md`,
  `.artifacts/reports/2026-12-30-pipeline-harness-dispatch-handoff-report.md`.

## 4. Options and evaluation

Effect estimates are for this repository's measured mix (§1); "cost"
is implementation effort; "risk" is what could make it worse than
today.

### 4.1 The operator's four brainstorm ideas

| # | idea | evaluation | verdict |
|---|---|---|---|
| 1 | drop local coverage runs; CI only | Already law since 2026-12-04 (`docs/agent_dispatch.org` §2; `AGENTS.md` §10 "CI's, not a local gate"). The only residue is §10 printing the trio inline, which invites a copy-paste run (12–15 min, 15–47 GB). | **Done** — finish it: move the trio behind a `scripts/coverage-diagnose.sh` pointer (§6, phase 3) |
| 2 | local gate = tests of the changed files + integration tests touching them | Works at crate granularity (touched crates ∪ workspace dependents, from `cargo metadata`). Honest saving: test-run time only, 4–6 → ~3–4 min in the common case and none for domain-touching chunks, because `cargo nextest run --workspace` already compiles only changed crates and `ui-slint` + `app` hold 79 % of test time. The larger local win is retiring the *obligation* to run the full suite per hand-off (it duplicates L1 and occupies the box's single heavy slot, which is what other agents queue behind). Risk: more L1 reds → measure the first-run red rate and reinstate if it exceeds ~15 %. | **Adopt** (Q3) |
| 3 | milestone branch: features merge into a milestone branch, not `main` | It works and has precedent (integration/`develop` branches, release trains). With the harness automating merges it would be harness-run too — my earlier "hand-run" was imprecise — but two things decide it. First, it changes *which* branch carries the rule, not the rule: strict on the milestone branch just moves the cascade there; non-strict there is Q1's option (a) plus a branch level. Second, the branch level's costs are structural regardless of automation: commits rebased twice (SHA churn, #2372 doubles), harness rework (`pr open --base`, the `BaseNotMain` merge guard, the reconcile target, at-merge closures, the worktree-doctor's "landed = contained in `origin/main`" predicate and target-dir eviction, the start-point law), per-PR attribution on the milestone branch (needs L1 anyway), and a promotion PR whose required checks run the full tier once more. Effort high. Its one genuine extra — every `main` commit fully verified — is bought more cheaply by the harness merge queue (§5.2, phase 5). | **Not needed** — Q1(a) for the rule; the harness merge queue (ruling Q7) for a fully verified `main` |
| 4 | a regular process evaluates the integration-branch CI and files issues | `lane-watch.yml` + `scripts/lane-watch.sh` already classify the scheduled lanes weekly, search-first comment-or-create with the full label set. Extend it to `main`'s `CI` runs and add the missing half — a merge guard so a red `main` pauses merges, not development. | **Adopt** (§5.3) |

### 4.2 Additional ideas — CI demand

| option | effect | cost | risk | verdict |
|---|---|---|---|---|
| Dependabot: group all cargo version updates (`patterns: ["*"]`), `rebase-strategy: "disabled"`, optional `cooldown` | 10 PRs × 8 jobs weekly → 1 PR × 8 jobs; no auto-rebase re-triggers; 1 lock change/week instead of 10 | one file | a grouped PR that fails needs manual un-bundling (rare; `cargo deny` failures are the usual cause and name the crate) | **adopt** (phase 0) |
| `rust-cache` saves from `main` pushes only (`save-if`) | removes PR-scoped entries from the 10 GB budget; stable full-match restores for every PR with `main`'s lock | five `with:` blocks | a lock-changing PR runs cold once (it does today anyway) | **adopt** (phase 0) |
| Benchmark lane off the per-merge trigger (`paths:` on push) | −1 job of 14–19 min per merge (≈ 9/day), −~770 sccache cache entries/week | one trigger block | a Rust merge with no benchmark data until Thursday (the Bencher trend tolerates it) | **adopt** (phase 0) |
| `timeout-minutes` on every CI job | a wedged job frees its runner in ≤ its budget instead of 360 min | eight lines | none | **adopt** (phase 0) |
| **Path-aware build jobs**: a `changes` gate job computes "Rust-relevant?"; build steps in the five cargo jobs run only then (the jobs still report, so required checks go green) | non-Rust PR: 8 jobs → 2, ~65 → ~9 job-minutes; 57 % of PRs | gate script + fixture test + step conditions | misclassifying a Rust-affecting path — mitigated by a generous always-run list (workflows, actions, CI scripts, `tests/`, `crates/`, `Cargo.*`, `.cargo/`, `.sqlx/`, `rust-toolchain.toml`, `deny.toml`) and a `ci-full` label escape hatch | **adopt** (phase 1) |
| Non-required jobs off the PR lane: SonarCloud on `main` only (its own comment: the main-push analysis is the authoritative record); foreign-target smoke and MCP smoke as L2 | Rust PR: 8 jobs → 5 | trigger edits | a foreign-cfg or MCP regression is seen post-merge instead of pre-merge (both are rare, compile-only or smoke class) | **adopt** (Q5, phase 1) |
| `sqlx-prepare --check` only when its inputs changed | −3–5 min on the lint job for most PRs | one step condition | a query change that slips the path list — the list includes the whole storage crate, `migrations/`, `.sqlx/`, `Cargo.*` | **adopt** (phase 1) |
| Post-merge `main` run trimmed to reporting jobs | −8 jobs per merge | trigger edits | **only valid under strict**; under the recommended non-strict policy the `main` run *is* the authority and must stay full (path-aware: 5 jobs for non-Rust merges) | adopt the path-aware form (phase 1) |

### 4.3 Additional ideas — job runtime (compile and test time on CI)

| option | effect | cost | risk | verdict |
|---|---|---|---|---|
| Coverage: fewer `.profraw` files — `LLVM_PROFILE_FILE` with the `%m` (merge-by-binary-signature) pattern instead of one file per process | the merge reads one counter map per process today; cargo-llvm-cov issue #456 reports ~100 GB / 3–4 min → ~700 MB / ~30 s with `%m`. Here 7,840 files → roughly the ~55 binaries' worth; both the probe and the report get faster | a measurement spike: set the pattern in the job env, count files, time the steps, diff the coverage total | concurrent processes of one binary share a file (the runtime merges under a lock); adopt only if the total is unchanged and the torn-file quarantine still has work to do | **spike, then adopt** (phase 1) |
| Coverage: merge the profiles **once**. `cargo llvm-cov report` has no option to consume a pre-merged profile (it always re-merges), so the documented path is `cargo llvm-cov show-env` + one `llvm-profdata merge` + `llvm-cov export -format=lcov` in place of the probe's merge and the `report` step | −3 to −11 min on the critical path as measured (the probe 2.7–10.5, the report's own merge ~3 of its 3.4); with `%m` the merge becomes cheap enough that this matters less | script change + a fixture test with a fake `llvm-profdata`/`llvm-cov` | the manual export must use the object list cargo-llvm-cov would use — verify with a coverage-total diff on one run; the pinned cargo-llvm-cov version (0.9.1) defines `show-env`'s contract | **adopt** (phase 1), after the spike says which half is worth it |
| Coverage not a required PR check: runs on Rust PRs as advisory patch coverage and on `main` as the oracle | critical path moves from coverage (19–31 min) to tests (14–21) | ruleset edit + a law sentence | a PR can merge with worse coverage — note that the job has no threshold today (`fail_ci_if_error: false`, no `--fail-under-lines`), so as a *gate* it only re-ran the suite under `--all-features` | **adopt** (Q2, phase 2) |
| Doctests off the test job's critical path (a parallel non-required job; nextest cannot take them — doctest support is still open upstream, nextest#16) | −1.6 to −2.2 min on the test job | a job | an extra runner job for 6 doctests | optional (phase 4) |
| Split the lint job's ~20 script/harness fixture tests into a parallel non-required job | required lint job 12–17 → ~7–8 min | a job move | the required context name stays on the clippy job; the fixture job is not required | optional (phase 4) |
| `mold` instead of `lld` | link-bound compile steps get faster (third-party reports 2–4× over lld; unmeasured here) | one linker flag + an apt package | compatibility with instrumented builds; measure with `--timings` first | optional, measure (phase 4) |
| Less debuginfo in CI's test build (`CARGO_PROFILE_TEST_DEBUG` env override, or 0 via `[profile.test]`) | research estimates 0.5–2 min on the 48 test binaries; unmeasured here | one env var in the job | panic backtraces in CI failures lose file:line — the trade `line-tables-only` was chosen to avoid | optional, measure (phase 4) |
| Cache workspace-crate artifacts / `sccache` with the GitHub cache backend / build-once-test-many across jobs (`cargo nextest archive`) / nextest partitions | would attack the remaining 8.5 min compile | medium to high | feature sets differ per job (test vs `--all-features` coverage vs MSRV vs cross), so cross-job sharing is thin; rust-cache strips workspace artifacts by default and cargo's mtime-based fingerprints make them stale on restore anyway; sccache (v0.23, GitHub-cache backend GA) caches only rlibs/staticlibs, needs `CARGO_INCREMENTAL=0`, and writes one cache entry per object (the benchmark lane alone wrote 771) against the same 10 GB budget; `nextest archive` is documented (build once, run elsewhere without cargo) but the test run it would shard is 4–5 min against ~1–2 min of artifact overhead per side; the 2026-11-19 evaluation rejected sccache locally | **parked** — #1052 already tracks the re-evaluation trigger |
| Larger GitHub runners | ~3–4× faster jobs | — | not offered on Free/personal accounts (Team/Enterprise only; Linux 16-core $0.042/min) | not available |
| Self-hosted runner on the dev box or a second machine | ~4× faster compile (16 cores), a persistent warm `target/` with no restore at all | medium | on the dev box it competes with the agents for the same RAM that already produced OOM incidents unless routed through the memory gate (then CI queues on the local lock instead); a public repo must never run fork PR code on it; a second box is new infrastructure to run | **later**, if phase 0–2 is not enough (phase 4) |

### 4.4 Additional ideas — merge policy

| option | effect | cost | risk | verdict |
|---|---|---|---|---|
| **Non-strict required checks** ("Require branches to be up to date" off): a PR merges on its own green L1; `main`'s post-merge run is the authority | 1.88 runs/PR → ~1.0–1.2; no rebase cascade on dense days; `pr-watch` stops returning `BEHIND`; the harness guard `MergeStateNotClean` needs no change | ruleset toggle + one harness change (reconcile on conflict only) + the L2 authority in §5.3 | *semantic* merge skew: two PRs green alone, red together, land on `main` and are caught by L2 minutes later instead of before merge. Textual conflicts are still caught by git's mergeability check | **adopt** (Q1a) |
| GitHub merge queue (batches PRs, tests the merged group once, no per-PR update) | the same, with `main` green by construction | adding `merge_group` to the workflows + enqueue semantics in `pr merge` | **not available** to a user-owned repository; would require moving the repository into a (free) organization — a migration touching the harness's pinned slug, rulesets, secrets, SonarCloud/Bencher/Codecov projects, remotes, and the "no actions outside `D4id4los/taskboard`" law | **ruled out** (Q7): no organization transfer — the queue is built in the harness instead |
| **Harness merge queue** — batches queued PRs, tests `main` + the batch once, lands the members in order with `main` frozen in between | tested tree == landed tree *without* per-PR updates: runs ≤ 1 per PR (one per batch), no rebase cascade, `main` green by construction for the batched checks; degrades to option (a)'s evidence when the queue is empty | high — a new harness subsystem (phase 5) | batching only pays when PRs arrive faster than one CI run; a red batch costs a bisect; one batch owner among the ≤ 3 concurrent dispatch walks | **adopt as phase 5** (ruling Q7) |
| Keep strict, shed load only (phases 0–1) | the tail shrinks with demand; semantics unchanged | lowest | the cascade stays: every merge still costs each in-flight PR a full re-run | fallback if Q1 is declined |

### 4.5 Additional ideas — local lane

| option | effect | cost | risk | verdict |
|---|---|---|---|---|
| Affected-crate test selection at hand-off (`scripts/affected-crates.sh` → `cargo nextest run -p …`); the full suite + doctests move to L1 | −1 to −3 min per hand-off and, more importantly, no full-suite claim on the box's single heavy slot per stage | script + fixture test + a `harness gates affected` wrapper + law/digest edits | more L1 reds (measured, reversible); selection must include dependents — a domain edit selects the whole workspace | **adopt** (Q3, phase 3) |
| Keep clippy per commit | the cheapest place to catch a lint error (a CI red costs a 15+ min round trip) | — | — | keep |
| Clippy scoped to touched crates in the hook (`-p`) | seconds saved on small commits | a `commit-clippy-mode.sh` extension | dependents' lints are not re-run until CI | optional |
| Pre-warm diet (#2436: 27–33 GB per lane vs 6.4 GB for a clippy-only warm) | disk and gate time per new branch | tracked | — | tracked in #2436 |
| sccache / shared target dirs locally | rejected on evidence 2026-11-19 (churn tax 106 s/switch, 0 % hybrid hit rate) | — | — | parked (#1052) |

### 4.6 Additional ideas — flake handling and holding the line

| option | effect | cost | risk | verdict |
|---|---|---|---|---|
| `nextest` `retries` for tests on the flaky watchlist (config overrides), FLAKY reported as its own outcome | a known flake stops costing a 20–30 min re-run | config rows, one per quarantined test | masks new flakes if applied broadly — scope it to the watchlist label query | hand-off to the flaky-test lane (its own pass) |
| Infra-failure vs test-failure rule: a job that failed without a failed step (runner lost, "the runner has received a shutdown signal") is re-run once automatically before anyone is told | fewer false reds | a small `workflow_run` re-run job or a harness rule | masking a genuine intermittent infra problem | phase 2 (triage job) |
| CI timing report (per-job queue/run medians, runs per PR, cache hit class, PR open→merge) on the lane-watch cadence, with a budget ("PR lane p50 ≤ 15 min, p90 ≤ 30") | regressions become visible in weeks, not months | a script + one lane-watch step | none | **adopt** (phase 4) |

### 4.7 Rejected or parked, with the reason

- Milestone branch (§4.1 #3, §5.2); merge queue via an organization
  transfer (ruled out, Q7 — built in the harness instead, phase 5);
  larger runners (unavailable); sccache/artifact sharing on CI (thin,
  budget-hostile, #1052); local sccache (rejected on evidence); ML
  test selection (out of proportion).

## 5. The recommended design

### 5.1 Four lanes

| lane | trigger | contents | who waits | on failure |
|---|---|---|---|---|
| **L0 local** | every commit; every stage hand-off | per commit: fmt, token/digest lints, shellcheck, harness ruff, **clippy** (as today). Per hand-off: **the tests of the affected crates** (touched crates ∪ workspace dependents; `--workspace` when shared roots change) | the agent | commit refused / hand-off refused |
| **L1 PR** (required) | PR push | *Code Quality & Linting* (cargo steps and `sqlx-prepare` path-aware), *Test Execution* (build + **full** suite + doctests; skipped when no Rust changed), *MSRV Check*, *Security & License Audit*. *Code Coverage* runs on Rust PRs but is not required (patch coverage stays available) | merge-on-green | the existing PR fix-up loop |
| **L2 `main` authority** (post-merge) | push to `main` | everything L1 plus coverage, foreign-target smoke, MCP smoke, SonarCloud, codecov upload — path-aware (non-Rust merges run the lint + deny + SonarCloud jobs only) | nobody | **automatic issue** (search-first), and **merges pause** until `main` is green again (fix-forward first, revert if not fixed within the operator's budget) |
| **L3 release gate** | release PR / tag | `Validate Release Metadata` additionally checks that `main`'s latest completed L2 run is green | the release only | the release PR stays blocked |
| **L4 scheduled** | weekly / monthly | mutation, miri, kani, benchmark, Nextcloud docker, lane-watch, toolchain freshness — unchanged, plus the timing report | nobody | lane-watch issues, as today |

Why the full suite stays in L1 while the local gate shrinks: in CI
the run is 4–5 minutes next to ~8.5 of compile that happens anyway,
so selection would weaken the gate for a small gain; locally the
compile also happens anyway, so selection saves only run time — but
retiring the full-suite *obligation* frees the box's heavy slot.

### 5.2 Merge policy — the Q1 rationale

**Q1 decides the evidence an automated merge waits for.** Four
candidate rules:

| rule | evidence the merge waits for | guarantee | price |
|---|---|---|---|
| (c) today: strict | the PR's checks on a tree that is *up to date* with `main` | the tested tree is the landed tree | every merge invalidates every other PR's evidence: rebase + full re-run — measured 1.88 runs per PR |
| (a) non-strict + `main` authority | the PR's checks on *some recent* `main` | each PR was green alone; the combination is verified on `main` minutes after landing | possible semantic skew between concurrent PRs, caught by L2; `MainRed` stops further landings |
| (b) milestone branch | whichever of the two rules that branch is given | (a)'s or (c)'s, one branch up | (a)'s or (c)'s price, plus a branch level |
| (d) harness merge queue | checks on a batch branch — `main` + the queued PRs — landed in that order with `main` frozen in between | the tested tree is the landed tree, **and** no PR re-runs because another PR merged | the queue subsystem (phase 5); a red batch costs a bisect |

Three observations decide the order.

1. **The cascade is caused by strictness, not by which branch is
   protected.** A milestone branch under strict rules pays (c)'s price
   on the milestone branch instead of on `main` — the 46 merges of
   2026-12-23 would have invalidated each other exactly as they did.
   Under non-strict rules it *is* (a), with the integration role moved
   to the milestone branch and the release gate played by the
   promotion PR. So (b) is never an alternative to (a): it is (a) plus
   a branch level, and its one genuine extra — every `main` commit
   fully verified — is bought more cheaply by (d).

2. **Merge automation cuts both ways, and it decides the
   sequencing.** It makes (c) worse than it looks: a human merging a
   few PRs a day pays strictness as an occasional manual rebase,
   whereas the harness lands every green PR within minutes, so each
   landing mechanically invalidates the others all day — 1.88 runs per
   PR is that price, measured. It also makes (a) and (d) cheaper than
   for a human team: the landing rule lives in one place (the WATCHING
   reconcile and the `pr merge` guard list), so changing the evidence
   rule is a contained change, and the queue is a smarter `pr merge`
   path in the same walk. On that point the operator is right, and my
   earlier "overkill" was a judgement of *now versus later*, not of
   feasibility. Automation executes whichever rule it is given; it is
   orthogonal to (b)'s structural costs (base parametrisation, the
   landed predicate, eviction, the start-point law, promotion).

3. **(a) is the empty-queue limit of (d), and (d) removes (a)'s one
   real risk.** With an empty queue the batch is a single PR and its
   branch is that PR's merge ref — the same tree (a) already trusts.
   When PRs arrive faster than one CI run, (d) additionally amortizes
   the run and eliminates the skew. Nothing built for (a) is thrown
   away: the `main` authority, the `MainRed` guard, the triage filing
   and the conflict-only reconcile are what (d) needs too — the batch
   run is an L1-full run, L2 confirms after landing, and `MainRed`
   stops the queue when `main` is red.

**Recommendation.** Adopt (a) now (phase 2): the ruleset toggle plus
the conflict-only reconcile give the relief while phases 0–1 land.
The risk it takes on — skew between concurrent PRs — is bounded by the
pipeline's shape: at most three chunks in flight, mostly sequential
chunks of one plan (each built on the last one landed), plus
Dependabot and fix PRs. Then build (d) as phase 5 (ruling Q7); when it
lands, "tested == landed" is restored by construction and L2 becomes
the confirmation layer. Measure the L2 reds attributable to skew in
the meantime; if they exceed a few percent of merges, pull phase 5
forward. The conservative alternative keeps (c) until phase 5 lands —
phases 0–1 still cut the tail, but the cascade persists for the
interim.

One harness change makes (a) pay off: the WATCHING entry reconcile
(`_reconcile_base` in `harness/src/harness/dispatch/orchestrator.py`)
rebases whenever `main` moved; under non-strict it should rebase only
on a conflict (`DIRTY`), because a PR that is merely behind no longer
needs a re-run. The `MergeStateNotClean` merge guard needs no change —
GitHub reports `CLEAN` for a mergeable PR that is merely behind once
the setting is off.

### 5.3 Failure handling — who is told, what pauses

- **L1 red**: the PR fix-up loop (today's behaviour).
- **L2 red**: a triage job (triggered by the `CI` workflow completing
  on `main`, or on the lane-watch cadence) files or comments on
  `backlog: main CI red (<job>)` — search-first, full label set, the
  failure bundle attached — exactly the `lane-watch` recipe.
- **Merge guard `MainRed`**: `harness pr merge` refuses while the most
  recent *completed, non-cancelled* `CI` run on `main` is `failure` or
  `timed_out`, unless the PR carries the `ci-fix` label. Development
  branches keep working; only landings pause. An in-progress `main`
  run does not block (it would serialize every merge behind the
  previous one's L2).
- **Fix-forward first; reverting is strictly operator-initiated**
  (ruling Q9). The triage issue is filed as `p1` — a red `main` pauses
  landings, a severe workflow blocker — and the harness ranking orders
  a `p1` row before every `p2`/`p3` row of the actionable tier
  (`harness/src/harness/issues/rank.py`: tier, milestone, priority,
  effort, created, number); the dispatcher dispatches the `ci-fix`
  chunk before any other work. Nothing in the harness reverts: when
  the operator calls for a revert, the dispatcher prepares it as a
  `ci-fix` PR through the normal gates. The ledger's landed order gives
  the candidate range when L2's `cancel-in-progress` collapsed several
  pushes into one run.

## 6. Implementation phases

Each phase is one dispatch chunk (or, for phase 0, one `ci/` PR). No
phase touches a crate. Phases 0 and 1 are independent of the rulings
except where marked and can start first.

### Phase 0 — CI demand hygiene (effort: low; config only)

1. `.github/dependabot.yml`: replace the `dev-dependencies` group with
   a wildcard version-update group; add `rebase-strategy: "disabled"`;
   leave security updates ungrouped. *(Q4)*
2. `Swatinem/rust-cache@v2` in `ci.yml` (5 uses): `save-if:
   github.ref == 'refs/heads/main'`. *(Q8)*
3. `benchmark.yml`: `paths:` filter on the push trigger (Rust-relevant
   list, the same list the phase-1 gate script exports). *(Q6)*
4. `timeout-minutes` on every `ci.yml` job (check 30, msrv 20, deny
   10, test 45, ui-mcp-smoke 20, coverage 75, sonarcloud 15).
5. Verification: over the following week, the Actions cache stays
   below 7 GB; same-lock PR runs show `full match: true` and zero
   third-party `Compiling` lines; Dependabot opens one cargo PR.
6. Rollback: revert.

### Phase 1 — Path-aware jobs and the coverage job (effort: medium)

1. `scripts/ci-changed-paths.sh` — pure `git diff --name-only
   <merge-base>…HEAD` classification with outputs `rust`, `storage`,
   `force`; `tests/scripts/ci-changed-paths-test.sh` (#1675 pattern).
   The always-run list is deliberately a superset.
2. A `changes` gate job (5 s) in `ci.yml`; the cargo steps of
   `check`, `msrv`, `test`, `coverage` get `if:` on its outputs so the
   jobs still report; `sqlx-prepare --check` on `storage`. *(Q5)*
3. SonarCloud on `main` pushes only; foreign-target smoke and MCP
   smoke move to L2 (`main` pushes, Rust-changed). *(Q5)*
4. Coverage job, two independent steps in one chunk. (a) **Spike**:
   set `LLVM_PROFILE_FILE` to the `%m` pattern in the job env, count
   the `.profraw` files, time the quarantine and report steps, and
   diff the Codecov total against the previous `main` run. (b)
   **Single merge**: today the quarantine probe's `llvm-profdata merge`
   result is discarded and `cargo llvm-cov report` merges again; since
   `report` cannot consume a pre-merged profile, replace both with
   `cargo llvm-cov show-env` → the probe's merge (its torn-file
   quarantine logic unchanged) → `llvm-cov export -format=lcov` over
   the same object files. A fixture test with fake `llvm-profdata` /
   `llvm-cov` pins the quarantine behaviour. Adopt whichever of (a),
   (b) the spike shows paying.
5. Verification: a non-Rust PR shows all required checks green in
   under 10 min with the build steps skipped; a Rust PR runs them;
   the coverage job's wall time and the Codecov total before/after.

### Phase 2 — Merge policy and the `main` authority (effort: high)

*Sequencing under the rulings (2027-01-01):* Q1 was ruled after the
rationale round, so every item proceeds; 1a and 1b were applied the
same day, by the agent, on the operator's explicit instruction.

1. **Operator action** (repository settings):
   - 1a. Remove `Code Coverage` from the required contexts. *(Q2,
     ruled 2027-01-01 — applied.)*
   - 1b. Set "Require branches to be up to date" off. *(Q1, ruled
     2027-01-01 — applied: the ruleset's strict policy is off and the
     required contexts are the four PR-lane jobs.)*

   Each is recorded as a dated ruling in `AGENTS.md` §8 as it happens.
2. Harness: the WATCHING entry reconcile rebases on conflict only
   *(Q1)*; the `MainRed` merge guard; the triage filing
   (`harness issue` verbs through the GitHub layer, search-first),
   the red-`main` issue filed as `p1` so the ranking puts it first
   *(ruling Q9)*.
3. A `Main CI Triage` job (`workflow_run` after `CI` on `main`) or
   the `lane-watch` extension — one of the two, chosen in the chunk
   plan. *(Chosen: the workflow —
   `.github/workflows/main-ci-triage.yml` over
   `scripts/main-ci-triage.sh`.)*
4. `release.yml` `validate`: the tagged commit's own `CI` run on
   `main` completed green (`scripts/ci-main-last-run-green.sh
   --commit`).
5. Law edits: `AGENTS.md` §7 (merge-on-green paragraph), §8, §10;
   `docs/agent_dispatch.org` §2, §10; `docs/testing_strategy.org` §13,
   §16; the stage digests (`scripts/stage-digest-check.sh` gate).
6. Tests: harness pytest rows for the reconcile policy and `MainRed`
   (fakes); `tests/scripts/lane-watch-test.sh` rows for the `main`
   lane.

### Phase 3 — Local lane (effort: medium)

1. `scripts/affected-crates.sh --base origin/main` — the `-p` set from
   `cargo metadata` (touched crates ∪ workspace dependents;
   `--workspace` on shared roots); `tests/scripts/affected-crates-test.sh`.
2. `harness gates affected` — wraps the script (wrap, never port).
3. Law: the stage hand-off gate is the pre-commit hooks plus
   `scripts/run-quality-gates.sh cargo nextest run $(scripts/affected-crates.sh …)`;
   the full `--workspace` suite and doctests are L1's job;
   `run-quality-gates.sh`'s bare block stays for the dispatcher's
   optional use (its drift test is unchanged). *(Q3)*
4. `AGENTS.md` §10: the coverage trio becomes a pointer to a new
   `scripts/coverage-diagnose.sh` (memory-gated, off-tmpfs TMPDIR).
5. Measure for one month: L1 first-run red rate; reinstate the local
   full suite if it exceeds ~15 %.

### Phase 4 — Hold the line (effort: low), then the optionals

1. `scripts/ci-timing-report.py` (the §1 method) on the lane-watch
   cadence; a comment on the timing issue when the PR lane's p50
   exceeds 15 min two weeks running.
2. Optionals, each its own small chunk, each measured first: the
   doctest job, the fixture-test split, `mold`, less debuginfo in the
   CI test profile, the infra-failure re-run rule. (`CARGO_INCREMENTAL`
   needs no step: rust-cache already sets it to 0.)

### Phase 5 — The harness merge queue (effort: high; ruling Q7)

A design round of its own precedes the dispatch plan — this adds a
harness capability — but the shape is bounded well enough to plan
around. The queue replaces phase 2's *landing rule*: a PR no longer
lands on its own evidence but as a member of a tested batch.

- **Batch branch.** `queue build`: from the fetched `origin/main`,
  replay the queued PRs' commits in landing order (the
  `git rebase-stack` utilities in `harness/git/stack.py` already do the
  equivalent dance for stacked PRs); a conflict ejects that member to
  the fix-up round. Push `queue/<n>`.
- **Evidence.** One CI run on the batch branch — an L1-full run under
  the phase-1 path-aware gating. Two ways to make it the evidence the
  ruleset accepts; the design round picks one:
  - *(i) batch PR* — open `queue/<n>` as a PR into `main` (no new
    trigger; the required checks are real Actions runs on that PR),
    land it through the existing guarded `pr merge`; the member PRs
    are closed as "landed via queue PR #N" (their branches stay
    recognised as landed by the doctor's `git cherry` equivalence) and
    the at-merge bookkeeping is re-keyed to the queue PR.
  - *(ii) reported contexts* — keep per-PR landing through `pr merge`;
    after a green batch the harness reports the required contexts on
    each member's head SHA through the Checks API (one new write
    verb). Member PRs keep their `MERGED` state and every existing
    guard; the ruleset's trust then rests on the harness's tests, as
    it rests on GitHub for the native queue's `merge_group` checks.
- **Landing.** In order, immediately, with `main` verified unmoved
  since the batch was built — the harness is the only merger; a moved
  `main` rebuilds the batch. `MainRed` still applies.
- **A red batch.** Eject and re-queue as single-member batches. The
  measured first-run red rate is 4 % (8 of 201 PR runs), so bisect
  machinery is not worth its complexity at first.
- **Policy knobs for the design round.** Batching (dispatch at once
  when the queue is empty; accumulate arrivals while a run is in
  flight); PR-level CI in the queue world (advisory L1, or none —
  Bors' "try" model; none is what makes runs ≤ 1 per PR); the gate set
  (L1 only, or L1 + coverage — the latter puts a fully verified `main`
  back at about +10–15 min per batch); entry for PRs the harness did
  not dispatch (a label the queue polls); where the queue state lives
  (the ledger, with a single batch owner among the ≤ 3 concurrent
  dispatch walks — the existing lease machinery).
- **Non-strict stays off in either design.** A queue is what makes
  "up to date" the queue's job instead of the author's — GitHub's own
  one-line justification for its merge queue.

### Later, not scheduled

A self-hosted runner on a second machine. A milestone branch (§5.2)
only if its one extra is ever wanted on top of the queue.

## 7. Expected effect

Estimates for the measured PR mix (57 % non-Rust, 9–10 merges/day,
~8 job-minutes for the lint job without cargo steps, warm cache).

| metric | today | after phases 0–2 | basis |
|---|---|---|---|
| jobs per non-Rust PR | 8 | 2 | path-aware gating |
| wall, non-Rust PR | 18–31 min | ~8 min | the lint job without cargo steps + deny |
| jobs per Rust PR | 8 | 5 (4 required + advisory coverage) | L2 moves three jobs off the PR lane |
| wall, Rust PR, warm cache | 19–31 min | ~15 min | test job 14, lint 12–14; coverage off the critical path |
| PR CI runs per PR | 1.88 | ~1.0–1.2 | non-strict: no rebase re-run |
| CI runs per PR after phase 5 | 1.88 | ≤ 1 (one per batch) | the queue tests batches; a PR never re-runs because another merged |
| same-lock PRs rebuilding all dependencies | 5 of 8 sampled | ~0 | main-only cache saves, no eviction |
| runner demand (job-minutes/day) | ~1,900 | ~650 | demand arithmetic on the mix, benchmark gated |
| `main` red detection | before merge only | ≤ one L2 run after merge | L2 authority + `MainRed` |
| local hand-off gate (Rust change) | full suite, 4–6 min + lock wait | clippy + affected crates, 2–4 min | Q3 |

## 8. Risks and mitigations

- **Semantic merge skew under non-strict** (the one real trade): two
  PRs green alone but red together land on `main`. Mitigation: L2
  minutes later, `MainRed` stopping further landings, fix-forward with
  the fix ranked first (Q9), and the ledger's landed order for
  attribution. Measure the rate; if it exceeds a few percent of
  merges, pull phase 5 forward — the merge queue removes the skew
  structurally — or re-enable strictness in the interim. The rest of
  the plan is unaffected.
- **A misclassified path skips a needed build**: the always-run list
  is a superset and includes every workflow, action, CI script and
  `tests/` path; a `ci-full` PR label forces every job.
- **Coverage no longer gates**: the job had no threshold; the Codecov
  patch comment stays on Rust PRs; `main`'s run is the oracle and its
  failure files an issue. A threshold can be added later as a `main`
  check.
- **More L1 reds after the local gate shrinks**: measured (phase 3.5),
  reversible by one law sentence.
- **A grouped Dependabot PR fails on one crate**: un-bundle by hand
  for that week; `cargo deny` names the crate.
- **A red `main` pauses merges longer than the operator tolerates**:
  the fix is ranked first (Q9) and `ci-fix` PRs are exempt from the
  guard; a revert is prepared only when the operator calls for one.

## 9. Rulings — answered by the operator on 2027-01-01

The ten questions of the proposal were answered in the operator's
review; the answers are recorded here in substance, quoted where the
words carry a rule. None is visible to a user of the app.

| # | Question | The operator's answer | What it changes |
|---|---|---|---|
| Q1 | How does a finished change land? | Round 1: "This seems to be a key decision, and I would like to see more of a rational for your recommendation. I will also note that part of the harness script plan include automating the merges, as part of fully implementing the harness. I don't know if that has an influence on the decision, but it partially contradicts your assertion." Round 2: "OK, I accept your rational for pursuing path of allowing a red main, temporarily. 1.) Q1: implement now with queue as phase 5" | Option (a) adopted (§5.2): non-strict required checks, `main`'s post-merge run as the authority (§5.3). The ruleset edits were applied by the agent on the operator's explicit instruction (2027-01-01). The harness merge queue is phase 5 and restores tested == landed. |
| Q2 | Must the coverage job pass before a merge? | "accept recommendation" | `Code Coverage` leaves the required contexts (phase 2, item 1a); it runs on Rust PRs for information and on `main` as the oracle. |
| Q3 | What must an agent run locally before handing off? | "affected crates" | Phase 3 as designed: clippy per commit plus the affected crates' tests; the full suite is L1's job. |
| Q4 | Dependabot as one grouped cargo PR per week, no automatic rebases? | "accept recommendation" | Phase 0, item 1; #2494. |
| Q5 | Move the three non-required jobs off pull requests to `main`? | "accept recommendation" | Phase 1, item 3; #2497. |
| Q6 | Run the benchmark only when Rust changes land on `main`? | "accept recommendation" | Phase 0, item 3; #2498. |
| Q7 | Move the repository into an organization to unlock GitHub's merge queue? | "No, for this project size, it should be eminently implementable in a harness script" | No organization transfer. The merge queue becomes **phase 5**, a harness capability with its own design round (§6). |
| Q8 | Let only `main` pushes write CI caches? | "accept recommendation" | Phase 0, item 2; #2495. |
| Q9 | How long may `main` stay red before a revert instead of a fix-forward? | "I would leave reverting as a strictly human operator initiated action, but have the harness's prioritisation give a high priority to fixing red main." | No automatic revert anywhere in the harness (§5.3). The red-`main` issue is filed as `p1`, which the ranking orders first; the fix is dispatched before other work; a revert is prepared only on the operator's word. |
| Q10 | Which phases to dispatch, and in which order? | "I accept your phases." | The suggested order stands: phase 0 immediately, phase 1 next, phase 2 in full (Q1 ruled), phase 3; phase 5 after its design round. |

**No point remains open.** Every question is ruled. Phase 5 (the
harness merge queue) needs its own design round before a dispatch plan
chunks it (ruling Q7).

## 10. What stays operator-only, and follow-ups

- Repository settings: the ruleset edits (Q1, Q2), the Dependabot
  security-update setting. An agent changes them only on an explicit
  instruction.
- The rulings above, recorded as dated decisions in `AGENTS.md`.
- Out-of-scope findings of this analysis, filed as `backlog:` issues on
  2027-01-01 (search-first; no duplicates existed): #2493 the coverage
  job's double merge; #2494 the Dependabot burst; #2495 PR-scoped
  cache entries; #2496 non-Rust PRs running every job (path-aware
  jobs); #2497 the three non-required jobs on the PR lane; #2498 the
  per-merge benchmark job; #2499 missing job timeouts; #2500 this
  strategy as the tracking issue. New cache/sccache facts were
  commented on #1052; the queue measurements on #2444.
