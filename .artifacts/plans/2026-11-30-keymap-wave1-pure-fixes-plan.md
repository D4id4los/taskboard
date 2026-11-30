# Keymap wave 1 chunk 1 — "pure fixes" plan (TDD-first)

- **Date**: 2026-11-30. **Kind**: chunk-1 stage-1 plan (planning +
  implementation by one agent, per the dispatcher's brief).
- **Branch**: `feat/keymap-wave1-pure-fixes` (worktree
  `../taskboard-WT-feat-keymap-wave1-pure-fixes`, branched off the
  fetched `origin/main` at `5525ee7a`).
- **Origin (normative)**:
  `.artifacts/reports/2026-11-30-keymap-consistency-wave1-design-report.md`
  (ACCEPTED 2026-11-30 — D-3, D-4, D-6 and the #1635 section; the
  before/after tables are the stroke contract),
  `.artifacts/plans/2026-11-30-keymap-consistency-wave1-ux-journey-plan.md`
  (ACCEPTED — US-35, US-36/S4, US-42, US-43; W-5, W-6, W-10-claim,
  W-11, W-12),
  `.artifacts/plans/2026-11-30-keymap-consistency-wave1-dispatch-plan.md`
  §1/§2.
- **Precondition verified**: both artefacts carry "ACCEPTED
  2026-11-30" and are present on `origin/main` (commit `5525ee7a`).

## Scope — exactly 17 row changes, nothing else

| # | Decision | Rows |
|---|---|---|
| 1 | D-3 (#1629) | `SeriesPause` → `Ctrl+Shift+y`, `SeriesResume` → `Ctrl+Shift+w` ×3 presets (6 rows) |
| 2 | D-4 (#1628/#1633/#1634) | emacs: `BoardCreate` → `C-c N`; `TaskReopen` Board → `Ctrl+Space`; `TaskDueEdit` → `C-c Ctrl+D`; `SeriesEdit` → `C-c Ctrl+R` (4 rows) |
| 3 | D-6 (#1630) | `HabitLog` → `Ctrl+Alt+l` — one shared-block row, 3 presets (3 rows) |
| 4 | #1635 | standard `NavFocusUp/Down` `Up`/`Down` at PlanNextDay; emacs `C-n`/`C-p` at PlanNextDay (4 new rows) |

Non-goals (chunks 2–3): D-1/D-2/D-7/D-8/D-9 verb families, D-5
re-keys, D-10 guard rail, no ActionId changes, no adapter dispatch
changes, no new commands.

## Chain-replay verification (pre-edit, recorded 2026-11-30)

Replayed with the design report's method: a temporary test over
`Preset::rows()`-composed `Keymap::from_preset` resolving each
candidate sequence against every view chain `[View, ViNormal,
Global]` of all three presets (exact + the resolver's identity
folding). Output summary (full transcript in the commit-recorded
final report):

- `Ctrl+Shift+y` — free in every chain of all three presets (occupied
  only at Today → `habit.pause`, the same verb family, the endorsed
  pair). FREE for all three TaskDetail re-keys.
- `Ctrl+Shift+w` at TaskDetail — currently `series.pause` itself in
  all three presets; free at every other chain. FREE after the vacate
  (`series.resume` lands). Today keeps `habit.resume` (same verb).
- `Ctrl+Shift+u` at TaskDetail — currently `series.resume`; frees at
  TaskDetail after the move. Today keeps `habit.unlog` (unchanged).
- `Ctrl+Alt+l` — free in EVERY chain of all three presets. FREE.
- emacs `C-c N` (`["Ctrl+c","N"]`) — free in every emacs chain. The
  rejected `C-c Ctrl+N` candidate identity-folds onto
  `TaskScheduleTomorrow`'s `C-c Ctrl+n` (re-confirmed on this HEAD).
  `C-c Ctrl+b` currently resolves `board.create` at Board and
  `reminder.mute` everywhere else — the shadow D-4 kills.
- emacs `Ctrl+Space` at Board — free (bound at Today/TaskDetail to
  `task.reopen`, the same verb; the unification is exact).
- emacs `C-c Ctrl+D` / `C-c Ctrl+R` at TaskDetail — free (the chorded
  case-fold identities are unbound as second strokes;
  `C-c Ctrl+d`/`C-c r` currently carry `task.due-edit`/`series.edit`
  at TaskDetail and vacate; `stack.rename` keeps bare `C-c r` at
  Board, `board.delete` keeps `C-c Ctrl+d` at Board).
- `Up`/`Down` at PlanNextDay (standard) and `C-n`/`C-p` at PlanNextDay
  (emacs) — free in both presets' planner chains (other view contexts'
  `nav.focus-*` rows are different-context, no contact).

**Stale-premise note (recorded deviation, no action beyond the row
comment)**: the design report says the planner verticals are
"unbound"; since HEAD `bca6d2a0` the departure-axis rows (#1257, D3)
bind `NavFocusUp/Down` at PlanNextDay spelled `Alt+Up`/`Alt+Down`
(standard, `ALT_AXIS_ROWS`) and `Alt+p`/`Alt+n` (emacs,
`EMACS_ALT_QUARTET_ROWS`). The #1635 rows are therefore additional
spellings in the same (context, action), not first bindings — the
added rows are still additive and free; the row comment states the
true premise.

## TDD order (test red → row edit → green → snapshot regen, per commit)

Every commit is standalone (builds, tests green, snapshot in sync —
the rebase-merge hygiene rule). Snapshot regeneration is always
`scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test
structural resolved_preset_keymaps_are_documented` with
`INSTA_UPDATE=always` (never hand-edited), run inside the same commit
as the rows it documents.

1. **Commit A — `docs(plan)`**: this plan.
2. **Commit B — `feat(ui): re-key the series pause/resume rows onto the habit trio (#1629)`**
   - Rows (presets.rs): standard `SeriesPause`/`SeriesResume`
     TaskDetail (S0D block, `["Ctrl+Shift+w"]`→`["Ctrl+Shift+y"]`,
     `["Ctrl+Shift+u"]`→`["Ctrl+Shift+w"]`), emacs EMACS_S0B pair,
     vi VI_S1 pair — same spellings all three. Comments rewritten to
     the true chain reasoning (the HabitHistory comment model): y/w
     join the habit trio's pause/resume scheme; `Ctrl+Shift+u` frees
     at TaskDetail; the old "the free `w` carries the pair" premise
     is replaced.
   - Tests re-pinned (never weakened):
     - `tests/journeys/small_gated_journeys.rs::us11_s1_series_pause_chord_resolves`
       — `Ctrl+Shift+w` → `Ctrl+Shift+y`, same assertion (recur
       pause editor opens).
     - `::us11_s2_series_resume_chord_resolves` — `Ctrl+Shift+u` →
       `Ctrl+Shift+w`, same `PauseSeries { until: None }` assertion.
     - `keymap/mod.rs::the_series_and_kind_toggle_rows_resolve_in_the_detail_chains`
       — stroke-agnostic (resolves-any + distinctness), passes
       unchanged; it is named in the dispatch mandate and is re-run,
       not edited.
   - New journey tests (UX plan nominations, new file
     `tests/journeys/keymap_consistency_wave1_journeys.rs` +
     `journey_suites.rs` registration):
     - `us35_s1_series_pause_resume_new_spellings` (W-5's nominated
       name): detail, recurring task, `Ctrl+Shift+y` arms the pause
       editor, `Ctrl+Shift+w` dispatches `PauseSeries { until: None }`.
     - `us35_s2_habit_pause_chord_unchanged_at_today`: Today habit
       row, `Ctrl+Shift+y` still routes the habit pause (the habit
       side does not move).
3. **Commit C — `feat(ui): re-key the emacs bundle rows (#1628,#1633,#1634)`**
   - Rows (presets.rs EMACS_S1/EMACS_S0B): `BoardCreate` Board
     `["Ctrl+c","Ctrl+b"]`→`["Ctrl+c","N"]`; `TaskReopen` Board
     `["Ctrl+c","Ctrl+Space"]`→`["Ctrl+Space"]`; `TaskDueEdit`
     TaskDetail `["Ctrl+c","Ctrl+d"]`→`["Ctrl+c","Ctrl+D"]`;
     `SeriesEdit` TaskDetail `["Ctrl+c","r"]`→`["Ctrl+c","Ctrl+R"]`.
     Comments state the true premises (the bare-shift-twin precedent,
     the mute shadow's end, the shifted-twin second strokes).
   - New journey tests: `us43_s1_...` (C-c Ctrl+b routes
     reminder.mute at Board), `us43_s2_board_create_moves_to_c_c_N`
     (W-12's nominated name), `us43_s3_...` (Ctrl+Space reopens at
     Board), `us43_s4_...` (C-c Ctrl+D opens the due editor) — all
     emacs-preset harness journeys (`JourneyHarness::mount(state,
     Preset::Emacs)` pattern, per `board_move_journeys.rs`).
4. **Commit D — `feat(ui): move the habit-log chord to Ctrl+Alt+l (#1630)`**
   - Row (presets.rs HABIT_TODAY_ROWS shared block, one edit → three
     presets in the snapshots): `["Ctrl+Shift+l"]`→`["Ctrl+Alt+l"]`;
     comment states the LabelManage cross-context identity keeps
     `Ctrl+Shift+l` and the `Ctrl+Alt` family is the ratified
     secondary-opener home.
   - Tests re-pinned:
     - `tests/journeys/habit_surface_journeys.rs::us3_s3_log_chord_resolves_over_focused_row`
       — `Ctrl+Shift+l` → `Ctrl+Alt+l`, same `LogHabit` assertion.
     - `keymap/mod.rs::every_preset_resolves_the_habit_keyboard_rows_in_the_today_chain`
       — stroke-agnostic, re-run unchanged.
   - New journey test: `us36_s4_...` (Ctrl+Alt+l routes LogHabit at a
     focused habit row). US-36/S1–S3 are chunk 3's bindings — no
     tests here.
5. **Commit E — `feat(ui): bind the planner vertical rows (#1635)`**
   - Rows: standard PlanNextDay `NavFocusUp`/`NavFocusDown`
     `["Up"]`/`["Down"]` (beside the J3 R-5 left/right rows);
     emacs PlanNextDay `NavFocusDown`/`NavFocusUp`
     `["Ctrl+n"]`/`["Ctrl+p"]` (mirroring the five-view emacs
     vertical grammar; the Alt-axis spellings remain as the
     alternates). vi: no rows (motions are modal).
   - New journey tests: `us42_s1_planner_verticals_step_the_cursor`
     (W-11's nominated name; standard Up/Down walk the plan cursor)
     and `us42_s2_...` (emacs C-n/C-p same reading).
   - `keymap/mod.rs::every_preset_covers_the_core_verbs` —
     stroke-agnostic, re-run unchanged.
6. **Commit F — `docs(ui): census + CHANGELOG keybinding migration note (keymap wave1 chunk 1)`**
   - `docs/ux-surface-census.org`: the touched verbs' rows
     (`habit.log`, `task.due_edit`, `board.create` emacs note,
     `nav.focus_directional` planner-vertical spellings,
     series/reopen rows that name the old strokes).
   - `CHANGELOG.md`: Unreleased → "Keybindings" migration note, old →
     new per preset (D-3 six rows, D-4 four rows, D-6 three presets'
     chord, #1635 additions), plus the honesty line (bindings moved
     for users who learned the old strokes; planner rows purely
     additive).

## Decisions (recorded)

- **D1**: the journey-test file `keymap_consistency_wave1_journeys.rs`
  is created in commit B (first use) and registered in
  `journey_suites.rs`; tests use the shared harness (no new support
  code). Emacs tests mount `Preset::Emacs` per the
  `board_move_journeys.rs` precedent.
- **D2**: chunk-1 journey tests cover exactly the steps whose rows
  this chunk lands: US-35/S1–S2, US-36/S4, US-42/S1–S2, US-43/S1–S4
  (nine tests, incl. the three plan-nominated names). US-36/S1–S3
  (chunk 3) and US-39/S1–S2 (chunk 2) are NOT created here — the
  `ux-coverage` gate reads MISSING on those rows until their chunks
  land, per the dispatcher's brief. W-10 and W-6's non-HabitLog rows
  land with chunks 2–3 (their nominated tests travel there).
- **D3**: the in-app keybinding reference is the D19 projected-hint
  projection (derived from the resolved keymaps; no file to edit) —
  "verify it regenerates" is served by the snapshot regeneration and
  the projected-hint contract test. The user docs key table is the
  census's touched rows (the README carries none of the changed
  strokes — verified by grep).
- **D4**: the stale-premise note above is recorded in the plan and
  the row comments; the design report's "unbound" wording is left as
  written (the report is an accepted artefact; the correction rides
  the census row + comment).
- **D5**: no backlog issues opened at planning time: no out-of-scope
  finding beyond D4's stale premise, which is a wording drift in an
  accepted report, recorded here per the dispatch plan's deviation
  protocol rather than an issue (the wave's own artefacts are the
  record).

## Gates

- Per-commit: pre-commit hooks (fmt + clippy via the memory gate).
- Targeted runs: `scripts/memory-gate.sh cargo nextest run -p
  taskboard-ui-slint --test structural --test journey_suites` (and
  `-E` filters while iterating).
- Fast gate: `scripts/run-quality-gates.sh cargo nextest run
  --workspace` — background + poll; flock deferral per the
  long-command discipline (commit landed work first, report the
  holder, end) if contended.
- UX gate: `scripts/ux-coverage.sh
  .artifacts/plans/2026-11-30-keymap-consistency-wave1-ux-journey-plan.md
  --gate` — chunk-1 rows must read FOUND; chunk-2/3 rows stay MISSING
  until their chunks.
- Never: `--no-verify`, full §10 suite, llvm-cov, mutants, push, PR.
