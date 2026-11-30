# ui-pure mutation slice cost — nextest-filter lever measurement (#1590)

**Date:** 2026-11-30 · **Branch:** `test/infra-batch-t1` · **Tool:**
cargo-mutants 27.1.0 via `scripts/mutants-gate.sh` (preflight mode,
TMPDIR off tmpfs), `--in-place`, `CARGO_INCREMENTAL=1`, sequential
jobs (never `--jobs`), `--timeout-multiplier 2.0`,
`--test-tool nextest --test-workspace=false` — the CI shape verbatim.

## Sample

The whole ui-pure `resolver.rs` mutant set: **8 mutants** (7 tested +
1 unviable) — small, pure-logic-heavy, exactly the shard family the
issue targets. Full `resolver.rs` selection (no shard) for both arms;
kill parity comparable one-to-one.

## Arms

| arm | args | wall (8-mutant run) | mutant phase* | kill results |
|---|---|---|---|---|
| A — CI shape (baseline) | none extra | 20 m 01 s | ~14.6 m for 7 → **~125 s/mutant** | 7 caught, 1 unviable |
| B — lever: `--cargo-test-arg --lib` | lib unit tests only | 16 m 24 s | ~11.0 m for 7 → **~94 s/mutant** | 7 caught, 1 unviable |

\* mutant phase = total wall minus the unmutated-baseline build+test
(270 s + 55 s in A; 1 s + 5 s in B — B's baseline rode A's warm
incremental tree, which is also why B's absolute numbers lean
optimistic; the per-mutant delta is the honest signal).

## Reading

- The `--lib` filter saves **~31 s/mutant locally (~25 %)** with
  **identical kill results** on the sample — the pure-module mutants
  are indeed killed by the lib unit tests; nothing survives that only
  a journey/golden test would catch.
- The rebuild half (the CI-measured ~90 s incremental rebuild) is
  untouched, as the issue predicted: the filter cuts the test half
  only. Locally the test half was ~55 s (not CI's ~98 s), so the
  lever's CI saving is bounded by CI's longer test leg — roughly
  −50–60 s/mutant (190 → ~130–140 s/mutant, −25–30 %) if CI behaves
  like this sample.
- **The halving hypothesis does not hold**: a 28→15-slice re-shard
  needs −50 %, and the filter cannot reach it while the ~90 s rebuild
  stands. A ~28→20–21-slice adjustment (−25–30 %) is what this
  measurement justifies — worth taking only with the next complete
  sweep's CI numbers (the lane comment's rule: slice counts re-measure
  from the next complete sweep, never from a local sample).
- The second lever (a nextest profile with fewer retries) was not
  measured separately: the profile-default retry count on these runs
  already showed zero retries (all kills fail fast), so there is no
  measurable lever there for this slice family.

## Recommendation (no SPECS edit in this chunk)

1. Adopt `--cargo-test-arg --lib` on the ui-pure shards as the test
   filter — kill parity measured on the sample, strict win.
2. Re-derive the slice count from the FIRST complete CI sweep with the
   filter in place (expect −25–30 %, not −50 %; the arithmetic lives
   in the mutation-lane redesign plan §4).
3. Revisit the rebuild half only if cargo-mutants gains a
   shared-target/artifact-caching mode (the one-process-per-test
   isolation and the shared-driver constraint rule out naive
   parallelism).
