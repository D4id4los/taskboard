# Plan — The journey accessibility-read law (chunk #2276)

*Chunk class:* tiny docs-only, run **compressed** (`docs/agent_dispatch.org`
§7): the dispatcher acts as planner and implementer — this plan committed
first, the edit, the gates named below, then the PR. One coherent edit in one
file; nothing a user of the app can see.

Issue: https://github.com/D4id4los/taskboard/issues/2276

## Premises (measured on origin/main @ 8a93bf642)

1. The headless accessibility walk materialises accessible nodes only for
   rows inside the viewport. `SlintDriver::find_by_label` /
   `find_all_by_label` (`crates/taskboard-ui-slint/tests/support/driver.rs`)
   return nothing for a row below the fold of a scrollable surface. Measured
   in the #2152 chunk's stage 2: on a mounted settings view the below-fold
   day-start field matched zero elements while the above-fold Username row
   matched two.
2. The working idiom exists in exactly one place:
   `scroll_review_editor_into_view`
   (`crates/taskboard-ui-slint/tests/journeys/review_walk_journeys.rs`) — a
   bounded loop of twenty real `PointerScrolled` events, each followed by a
   mock-time tick, and only then the labelled read.
3. The law is written nowhere. Neither the testing strategy's journey tier
   (`docs/testing_strategy.org`, the Tier 2 bullets) nor the driver's
   `find_by_label` doc comment (line 127 on `main`) mentions the viewport
   dependency. A plan that predicts the bare `find_by_label` + filter idiom
   on a below-fold row is wrong by omission — #2152's was.

## Decisions

- **D1 — the home is the journey tier's dated bullet list** in
  `docs/testing_strategy.org`, beside "Journey key routing (#1216)",
  "Journey golden regeneration (#2182)" and "Walked subjects (#2098)". Not
  the driver's doc comment: `tests/support/driver.rs` is touched by two
  queued PRs (#2270, #2275), and a docs-only chunk should not queue behind
  them.
- **D2 — documentation only.** The shared `scroll_until_labelled` helper the
  issue proposes as optional is code and is not part of this chunk; it stays
  with the issue's follow-through if a later chunk wants it.

## Allowed diff

`docs/testing_strategy.org` — one bullet, inserted after the "Walked
subjects (#2098)" bullet. Plus this plan file.

## Proof

A documentation bullet cannot change a test outcome. The proof is structural:
`git diff --stat` shows the one `.org` file (and the plan); no `.rs`, golden,
sidecar or manifest byte moves.

## Gates (a compressed chunk)

`cargo fmt --all -- --check` and `cargo deny check` in the memory gate's
preflight mode; the pre-commit hook's clippy skips a docs-only commit in a
never-built lane (#2211). The workspace suite is not run locally — the
dispatcher's standing decision for docs-only chunks under box load; CI's Test
Execution job is the oracle.

## Merge class

On green (documentation only). `Closes #2276`.
