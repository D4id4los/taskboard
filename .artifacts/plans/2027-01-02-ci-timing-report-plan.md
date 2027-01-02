# [Plan] CI Timing Report — "hold the line" (phase 4 item 1)

- **Date**: 2027-01-02
- **Kind**: implementation plan for a by-hand chunk (one script, one
  workflow job, one fixture test — no dispatch round; the dispatcher's
  interactive session implements and ships it beside the merge-queue
  chain).
- **Origin**: the CI cycle-time strategy plan
  `.artifacts/plans/2027-01-01-ci-cycle-time-strategy-plan.md` §6 phase
  4 item 1 — "`scripts/ci-timing-report.py` (the §1 method) on the
  lane-watch cadence; a comment on the timing issue when the PR lane's
  p50 exceeds 15 min two weeks running" — and its §1 (the method);
  tracking #2500.
- **Branch**: `ci/ci-timing-report`.
- **Rust**: none.

## 1. Scope

**Lands**: `scripts/ci-timing-report.py`; the `ci-timing` job in
`.github/workflows/lane-watch.yml` (Mondays 06:00 UTC, with the
lane-watch dead-man's switch); `tests/scripts/ci-timing-report-test.sh`
and its step in the `Code Quality & Linting` job (every
`tests/scripts/*-test.sh` runs there, #1675).

**Does not land**: any change to the CI workflow's jobs, caches or
triggers (the optionals of phase 4 item 2 are each their own measured
chunk); any issue comment made by this commit (the job comments only
when its verdict says slow); the harness.

## 2. Decisions

- **D1 — The window is ISO weeks.** The last `--weeks` (2) COMPLETE ISO
  weeks are judged; the current partial week is reported and never
  judged. On the Monday cadence the current week is hours old — judging
  it would make the verdict depend on the run's time of day.
- **D2 — Two lanes.** `pr` = the `CI` workflow's `pull_request` runs;
  `main` = its `push` runs on `main` (the post-merge authority since
  2027-01-01). Every other run (workflow_dispatch, branch pushes) is
  ignored.
- **D3 — Wall clock over completed runs only.** A run's wall is
  `updatedAt − createdAt` for `status == completed`; queued or running
  runs are counted in `runs` and nowhere else. Percentiles are
  nearest-rank (`ceil(q·n) − 1`), reproducible by hand.
- **D4 — The verdict.** `slow` when the wall p50 exceeds
  `--threshold-minutes` (15) in every judged week; `ok` when every
  judged week has data and one is under; `insufficient` when a judged
  week has no completed run. A lane with no run in the window has no
  verdict row (nothing to judge).
- **D5 — The job-level columns are a sample.** Two weeks carry several
  hundred PR runs (570 on 2027-01-02); the wall clock reads the whole
  listing (`--limit 1000` per event), the queue delay and the per-job
  medians read the newest `--jobs-limit` (100) completed runs per event.
  A row's `sampled` says how many.
- **D6 — Could-not-check never reads green.** gh missing or failing,
  wire drift → exit 2 and no verdict file. Each gh read is retried at
  most 3 times with a doubling backoff (`CI_TIMING_BACKOFF`, 0 in the
  fixture test): three dial timeouts in 400 reads were observed on
  2027-01-02.
- **D7 — The exit contract.** Without `--verdict-out`: 0 under, 1 slow
  (the by-hand signal). With `--verdict-out`: always 0 unless exit 2 —
  the verdict rows (`<lane> <verdict> <reason>`) are the weekly job's
  input, as `lane-watch.sh --record-verdict` (#1737's law: the watcher
  must not poison its own liveness check).
- **D8 — The wrapper owns the comment.** The script never comments. The
  `ci-timing` job comments on a scheduled run only (never on
  `workflow_dispatch`), search-first, on ONE standing issue titled
  `backlog: CI timing — the PR lane's wall p50 exceeds 15 min` (labels
  `backlog ci performance p2 effort:medium scope:existing`), carrying
  the report.
- **D9 — The red count rides along.** A row carries `green` and `red`
  (completed and not success): the PR lane's red rate is the fix-up
  loop's load. Attributing a red run to the affected-crates selector is
  not attempted here.

## 3. Tests

- `--self-test` (inside the tool): the pure core over a fixed fixture
  clock (a Wednesday in ISO week 2026-W53): lanes, nearest-rank
  percentiles, the queue delay, the judged weeks, the verdict table
  (`slow` / `ok` / `insufficient` / empty), the document's shape, the
  wire-drift refusals.
- `tests/scripts/ci-timing-report-test.sh`: the CLI's exit contract
  over a fake `gh` (the `GH` seam) that serves the fixture weeks
  (filtered by `--event`), fails, or drifts; the verdict rows; `--out`;
  the `--json` document's structure; the sampling bound; usage guards.
  Typed outcomes only.

## 4. Out of scope

Phase 4 item 2's optionals (each its own measured chunk); red-run
attribution to the selector; a `harness` verb for the report.
