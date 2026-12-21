# The settings chevron drift is not a defect — attribution record (#1804)

- **Date**: 2026-12-21
- **Issue**: #1804 (the 2026-12-06 render-drift audit's one unresolved
  4x4 chevron record in `settings-1.0-600.png`)
- **Verdict**: **not a defect — closed with evidence.** The settings
  cell renders deterministically today and reproduces the committed
  bytes; the historical drift was the M2b re-baseline's one-time
  layout-solve difference at that chevron, not an instability. A
  determinism guard (`the_settings_cell_renders_deterministically`,
  `crates/taskboard-ui-slint/tests/journeys/golden_visuals.rs`) pins
  this closed; the landings of this record and the guard are the same
  commit on `fix/dev-tooling-batch-2026-12-21`.
- **Origin**: the plan
  `.artifacts/plans/2026-12-21-dev-tooling-batch-plan.md` §5 (its §5c/
  §5d measurements are reproduced verbatim below; all probes ran on
  this tree at the batch's planning round — base `8f2f1baec`, the
  branch point, which lives in `main`'s history).

## 1. Today's determinism (the planner probe, §5c verbatim)

Inside ONE `support::driver::run(DriverOptions { headless_renderer:
true }, …)` closure, the settings cell was mounted twice (the
`capture_settings` flow: `bound_deck_enriched_state()` +
`settings_divergence_ui` + `settings_request_dance` +
`set_window_size(600, HEIGHT)` + `driver.snapshot()`), with the
then-planned #1846 markup line also in the tree. That line never
landed: the implementation stage measured it moving the committed
atlas sidecar corpus (declaring any `accessible-label` on the inner
input displaces the walk-side row's inherited label — recorded on
#1846; the open design question is #2129), so the landed tree is
markup-unchanged and the landed guard re-asserts the equality below
there — the pin holds without any markup change:

```text
DIAG1804 first=600x900 second=600x900 committed=600x900 double_identical=true first_vs_committed=Ok(()) second_vs_committed=Ok(())
```

`double_identical=true`: the two fresh renders are byte-equal.
`first_vs_committed=Ok(())` / `second_vs_committed=Ok(())`: both
match the committed `settings-1.0-600.png` bytes. The committed
corpus tests were green at every historical re-baseline landing, so
each historical tree was deterministic when its goldens landed — the
instability class this issue feared does not exist.

## 2. The historical drift, re-measured (§5d verbatim)

The two commits bounding the drift:

- Pre-drift bytes: `e83af7a19` (2026-12-03, "test(ui-slint): the M1a
  journeys and the golden re-baseline (#1697, #1698, #1699)").
- Post-drift bytes: `53b6ba5f6` (2026-12-04, "test(ui): re-baseline
  the M2b golden set; the labels-submenu golden") — the drift's
  landing.

Range `e83af7a19..53b6ba5f6`: **39 commits**, 15 of which touch
`crates/taskboard-ui-slint/ui/`.

Pixel diff of the two committed PNGs (PIL, planner run; both
600x900):

```text
pixels at delta>=2: 14
bbox: (588, 337, 591, 340)
pixels with any nonzero delta: 14
```

The 2026-12-06 audit's 4x4 chevron record re-measured exactly: 14
pixels inside a 4x4 bounding box, zero other nonzero deltas in the
whole 600x900 cell.

## 3. The bisect method, recorded but not run

A culprit-commit bisect over the 39-commit range would need
ceil(log2(39)) = **6 render steps** (at the dispatch's cap). No-cold-
build method: ONE shared branch-keyed target dir reused across steps
(`CARGO_TARGET_DIR=/var/tmp/taskboard-target/<bisect-slug>`; each
step is an incremental slint-codegen + ui-crate rebuild + test-binary
relink + one `run_capture_settings(600)` render — minutes per step,
~10–25 min total), driven by `git bisect run` over a throwaway probe
that renders the cell at each step and byte-compares against the
step's committed golden.

**Recommendation: do NOT bisect.** Today is deterministic and
reproduces the committed bytes (§1); each historical tree was
deterministic when its goldens landed; the drift is a one-time
layout-solve difference from SOME markup commit in the 39-commit M2b
range. The culprit's name changes no code action — the classification
is complete without it. This section names the method so a future
round CAN run the six steps if the operator ever wants the
attribution for its own sake.

## 4. Closure

Not a defect — deterministic today; the drift was the M2b re-baseline's
one-time sub-pixel solve difference at that chevron. The issue closes
at the batch PR's merge (`Closes #1804` in the chunk commit) with this
report as the evidence permalink; the landed determinism guard
re-asserts the §1 equality on every suite run.
