# Mutation survivors — ui-slint remeasure plan (#1602, #1600)

Chunk branch `test/mutation-survivors-ui-remeasure` (retry of the
#1688-era UI chunk). Test-only; no production change.

## Why a retry

The previous attempt measured 280–600 s/mutant in `view_state.rs` under
sibling-chunk contention (#1688/#1602 comment 2026-11-30) — whole-file
runs were infeasible. Since then #1678 (PR #1687) fixed the build script
that forced a ~67 s rebuild of `taskboard-ui-slint` on every zero-edit
build; each mutant build paid that tax. This chunk first measures the
new per-mutant cost, then proceeds only if it is well under a minute.

## Phase 0 — cost sample (decision gate)

```
timeout 5400 scripts/mutants-gate.sh --in-place --test-tool nextest \
  --test-workspace=false -p taskboard-ui-slint \
  --file crates/taskboard-ui-slint/src/view_state.rs \
  --timeout-multiplier 2.0 \
  --re 'in (ViewState::reset_selection|ViewState::board_live|ViewState::picker_mut)$'
```

5–8 mutants, wall time recorded. Decision:

- **< ~60 s/mutant** → proceed with bounded whole-function-group shards
  (below), budget ~6 h measurement wall clock.
- **>= minutes/mutant** → STOP after the sample; report numbers and the
  next lever (e.g. shard across CI's 31 ui-pure slices instead of
  locally, or a prebuilt target reuse lever).

Run discipline (binding, #1650): one `cargo mutants` at a time, no
sibling process (`ps -eo args | grep -E "cargo[ -]mutants"`), never
bare (always `scripts/mutants-gate.sh`), never `--jobs`, background +
poll, `CARGO_INCREMENTAL=1` (the workflow's env; incremental cache is
what makes `--in-place` sequential mutants cheap), `--in-place` hygiene
(commit first; restore/delete `proptest-regressions/*.txt`; delete
`mutants.out/` before committing).

## Phase 1 — view_state.rs (#1602)

Remaining unmeasured: the `--re 'in ViewState::reconcile'` scope of 89
(7 measured in the interrupted 2026-11-30 run — all caught), plus any
sweep-survivor clusters from #1602 not yet covered by #1653's 36
measured kills + 2 hand-verified fixes. Groups, each a bounded shard:

1. reconcile first half (`--shard` over the 89-mutant scope or split by
   sub-range),
2. reconcile second half,
3. the small clusters still surviving per #1602 (only those not already
   killed/measured in #1653 — checked against `scripts/mutation-accepted.txt`
   and the issue thread before each run).

New tests go into the existing `mod tests` at view_state.rs:5324:
per-cluster unit tests asserting structurally on `ViewState` after
feed/reconcile sequences (typed/structural oracles; no text asserts; no
sleeps; frozen clock per AGENTS §5 / #1622 — no `Utc::now()` in
fixtures). One standalone commit `test(view_state): … (#1602)`.
Re-measure touched scopes after the kills.

A surviving mutant that reveals a real bug / dead code / equivalent →
STOP on it: propose the exact accepted line with a proof sketch (never
self-commit accepted lines) or comment a `backlog:` issue (search first).

## Phase 2 — presentation.rs (#1600)

Claimed-but-unmeasured #1653 fixes, to be measured now:

- `relative_luminance` linear branch — 26 mutants scoped
  (`--re 'in relative_luminance$'`-shaped runs; the accepted baseline
  already carries the boundary-equivalent hsl/hex lines, skipped by the
  checker, and accepted lines are naturally reported as missed/accepted).
- `task_menu_subject` rules lens — 8 mutants.

Tests already exist (presentation.rs:11725, :12020). Measurement either
confirms them measured-killed or produces survivors to analyse. Resolver's
`feed`/`reset` (4 mutants) were resolved by the fallback deletion
(#1653) — verify via the sweep report numbers only; do not re-measure a
deleted function's mutants unless a run scoped to resolver.rs is cheap
(it is, 389 lines — fold in only if a presentation run is open anyway).

Class (a) display-string survivors: accepted-line proposals only, never
tests.

## Phase 3 — gates + ship

- `scripts/run-quality-gates.sh cargo nextest run --workspace` once at
  the end (background + poll; flock deferral law if contended).
- No §10 suite, no llvm-cov (dispatcher-owned).
- Stage 3 review pass over the diff, rebase onto fetched `origin/main`,
  push, `gh pr create` with per-file measured table (before → after,
  measured vs unmeasured explicit), cost sample numbers, proposed
  accepted lines with proofs, "Review outcome" section; `Closes` only
  issues with zero remaining non-accepted survivors, `Refs` otherwise.
  Poll `gh pr checks`, fix red on the branch, leave the worktree.

## Budget

~6 h measurement wall clock. Whatever does not fit is reported with its
exact function list and per-run numbers, never claimed measured.
