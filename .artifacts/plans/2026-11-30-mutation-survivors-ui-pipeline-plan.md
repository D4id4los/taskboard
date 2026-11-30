# Mutation survivors — domain pipeline.rs + ui-slint view_state.rs/presentation.rs — Chunk Plan

- **Date**: 2026-11-30
- **Kind**: test-only mutation-survivor chunk (single agent, three issues in one PR).
- **Branch**: `test/mutation-survivors-ui-pipeline`, one PR.
- **Origins**: #1603 (pipeline.rs), #1602 (view_state.rs), #1600 (presentation.rs);
  prior waves #1651 (accepted baseline), #1653 (ui-pure kills), #1662 (wave-2
  accepted landing + resolver dead-code deletion).
- **Binding constraints**: TEST-ONLY (no production change); every
  `cargo mutants` invocation via
  `timeout 5400 scripts/mutants-gate.sh --in-place --test-tool nextest
  --test-workspace=false -p <crate> --file <path> --timeout-multiplier 2.0
  [--re <regex>]`, background + poll, one file at a time, never `--jobs`;
  `CARGO_INCREMENTAL=1` (the workflow's measured 79 s vs 282 s per-mutant
  figure); accepted baseline `scripts/mutation-accepted.txt` never re-killed;
  AGENTS §5 (no text assertions, no sleeps, typed/structural oracles,
  committed goldens untouched).

## Budget law

The two UI files hold 806 (view_state) + 919 (presentation) mutants — a
whole-file measurement of either is ~40+ hours at the box's per-mutant pace,
far beyond the ~6 h chunk budget. The chunk therefore measures in bounded
`--re`-scoped runs, prioritising (a) the functions whose survivors the
issues still claim open, (b) clusters never yet measured. Anything not
measured is reported as explicitly unmeasured with its function list; no
unmeasured kill is ever claimed as measured.

## #1603 — pipeline.rs `apply_sync_report`

Measurement: full `--re 'in apply_sync_report$'` sweep (81 mutants — the
only plausible survivor locus; every other survivor class in the file is
already accepted (wave 1/2) or killed in #1651/#1662's measured union).

Pre-measurement analysis (to be confirmed by the sweep):

| Site | Mutation class | Plan |
|---|---|---|
| 563:56 `ctx.task_by_ref.retain(... == board_id)` | behaviour | test: two boards, shared ref id space — inverted retain drops the reporting board's binding and §5 mis-adopts instead of merging |
| 566:41 `ctx.board_by_ref.retain(... == board_id)` | **suspected equivalent** | `board_by_ref` has no reader anywhere in the workspace (only inserts at 2379 + from_state 289) → dead maintenance; STOP: propose accepted line with proof, backlog issue for deleting the dead field |
| 757:22 echoed `o.op == entry.op_id` | behaviour | test: two create signatures, only one echoed — the pending one must still complete true in §4b |
| 758:21 echoed `&&` → `||` | behaviour | test: a pending create with a *foreign* op's Task echo must still complete (satisfied_op must stay Some) |
| 802:21 skip `||` → `&&` | behaviour | test: bound candidate (in `task_by_board_card`) must be skipped, not collapsed (a pending create must NOT complete via §4b against its own bound card) |
| 1100/1114/1225/1248/1319 `+=` counters (×2 variants each) | **log-only (class b)** | all five counters are consumed only by `tracing::debug!` fields (1142–1143, 1238, 1255, 1327) — propose 10 accepted lines with proof; no conforming test can observe them |

## #1602 — view_state.rs

806 mutants total. #1653 measured the reconcile cluster only (85 mutants —
still running at its PR-open; its result lands as a PR comment there).
Plan: re-measure reconcile first (authoritative for this branch), then the
largest unmeasured clusters as budget allows (commit_edit 20, step_view 14,
confirm_drag_move 12, step_today_rows 11, back_review_walk 10, step_focus 9…).
Kill measured survivors with unit tests at the ViewState layer; report the
unmeasured remainder explicitly.

## #1600 — presentation.rs

919 mutants total. #1653 measured 39 kills + 3 fixes (re-sweep cut short).
Wave 2 accepted the display-text producers. Plan: measure in function-group
bounds (`--re` alternations), prioritising the colour-math helpers and
remaining structural functions; kill measured survivors; report the rest.

## Commits

1. `docs(plan): …` — this plan.
2. `test(domain): … (#1603)` — pipeline kills (+ accepted-line proposals in
   the PR body, not self-committed).
3. `test(ui): … (#1602)` — view_state kills.
4. `test(ui): … (#1600)` — presentation kills.
5. Re-measurements per file after the kills; results in the PR body.
