# Mutation survivors — app + state crates (+ domain command.rs longtail)

Chunk: `test/mutation-survivors-app-state` — one PR. TEST-ONLY: every
survivor gets a killing test at the lowest layer; no production change.
Survivor inventory: `/var/tmp/mutsweep/uniq.txt` (run 46163985749);
accepted baseline `scripts/mutation-accepted.txt` is respected — the
three `plan_day_rolls` Count-guard equivalents (command.rs:1103) are
already on it and are skipped. Issues: #1587, #1588, #1611, #1601.

Constraint: PR #1646 (open) touches `command.rs`, `actor.rs`-adjacent
undo paths, and app `commands/mod.rs`/`tasks.rs`. All new tests are
standalone, clearly named functions (`survivor_*` prefixes / new test
blocks) appended at file/module ends — no existing test is edited.

## Cluster 1 — #1587: `error_detail`'s `TargetNotInLine` arm (app)

Survivor: delete the `TargetNotInLine => None` arm in
`CommandError::error_detail` (`crates/taskboard-app/src/commands/mod.rs`;
sweep line 766, drifted — the arm is present on current `main`).
Mutant falls to `_ => unreachable!()` — a panic.

- Killing test (unit, lowest layer): construct
  `CommandError::Engine(Box::new(ExecuteError::Rejected(CommandError::TargetNotInLine)))`
  and assert `error_detail() == None` (typed structural outcome; the
  mutant panics). New `#[cfg(test)] mod tests` block at the end of
  `commands/mod.rs` (file currently has none).
- Command layer `tasks undo to`/`redo to` paths need no further test:
  this arm is the app's own mapping, and `domain_error_kind` is already
  covered.

## Cluster 2 — #1588: `tasks history --json` flag (app)

Survivor: `io.json |= json` → `&=` in `tasks_line`'s `History` arm
(sweep line 2640; current `mod.rs` ~2724).

- Killing test (integration, `tests/cli/cli_journal.rs` harness
  pattern): boot standalone in a tempdir, seed a task, run
  `dispatch_line` with `CommandIo { json: false }` for the argv
  `tasks history --json`; assert stdout parses as the JSON projection
  (`recent` array present — structural, no text). Complement: run
  without the flag with `json: false`; assert stdout does NOT parse as
  JSON (text lane). The `&=` mutant yields the text lane under `--json`
  → first assertion fails. Named `survivor_tasks_history_json_flag_*`.

## Cluster 3 — #1611: state crate `actor.rs` (10) + `core.rs` (5)

`core.rs` (unit tier, extend `mod tests` in `core.rs`):
- `track_retired_bindings -> ()`, delete `UpsertBoard` arm,
  `is_retired_deck -> false`: interpret an `UpsertBoard` action that
  drops a deck binding; assert `is_retired_deck(previous)`.
- delete `AdoptMovedBoard` arm: interpret an `AdoptMovedBoard` rekey
  whose binding is files-typed over a deck-bound old board; assert the
  old deck binding is retired.
- `tracking()` accessor leak: seed persisted state with a tracking
  entry; assert `core.tracking()` carries it after `interpret`.

`actor.rs` (suite tier, `tests/suite/engine.rs` harness + one unit
block where the function is private-only reachable):
- retired-binding drop guard (guard → false): engine bound to deck 42,
  unbind (interpret retires), then a `Completed` Deck report for the
  retired binding → assert no batch reaches the repo and no duplicate
  board materializes (mutant folds it).
- `SyncCounters` pulls arithmetic (`+ with -`) and `pushes` field
  deletion: send `counter_report` (2 stacks, 3 tasks, 1 label, 1 push);
  assert `pulls == 7` and `pushes == 1` off the published row's
  counters.
- `ingest_user_data_report` applied counter (`+ with *`): send a
  `UserDataReport` with one applicable journal row; assert the repo
  records a batch and the reflection home updates (mutant: applied is
  always 0, early return).
- `mark_bound_syncing -> false`: bound-board engine, `RequestSync` →
  assert the published row flips `Syncing`.
- `mark_bound_syncing -> true`: unbound-board engine, `RequestSync` →
  assert no repaint signal is emitted (mutant publishes).
- `sync_status_action` sidecar/features passthrough (2 deletions):
  seed the bound board's status row with non-default sidecar health and
  features; send a push-less `Failed` report; assert the persisted
  `UpsertSyncStatus` row keeps both (RecordingRepository witness).
- `run_loop` drain quiescence (`delete !`): Shutdown, drop the
  user-data lane only, deliver a sync report while the report lane is
  open → assert it is ingested during drain (mutant exits early).
- `run_loop` quiescence `&&`→`||`: close only the commands lane (not
  draining) → assert a subsequent sync report is still ingested
  (mutant breaks early).

## Cluster 4 — #1601: domain `command.rs` (60; 3 accepted, 57 to kill)

Unit tier in `command.rs`'s `mod tests`, appended as a bannered
`survivor_*` block using the existing `base()`/`task()`/`stack()`/
`label()` fixtures. Killing shapes per line (sweep numbering):

- 1100 (2, `Until` bound guard): roll target beyond/just-at `until` —
  task rolls when `target == until`, does not when `target > until`.
- 1424/1429/1430 (lane split `||`→`&&`): board without
  `card_startdate`, scheduled-only change → exactly the
  `UpdateAppData` op, no `UpdateTask` op; effort/urgency/recur-only
  changes likewise.
- 1591 (DeleteLabel cascade `==`→`!=`… actually stack filter of
  TaskMoveUp/Down rows): two stacks, move within one → only that
  stack's rows reorder (mutant computes over other stacks' tasks).
- 890: same `==`→`!=` in `task_reorder_plan` rows filter — covered by
  the same move-up fixture (stack A vs stack B).
- 1860 (`&&`→`||`, DeleteLabel cascade): tombstoned task carrying the
  label is not upserted by the delete.
- 2037/2043/2049 (DeleteBoard cascade filters): tombstoned stack/task/
  label survive the cascade untouched; live ones are tombstoned.
- 2109 (DeleteBoard ref-delete arm `==`): a foreign board's
  `DeleteRemoteCard` pending op is not FailedOp'd.
- 2133/2145 (ResetBoard stacks/labels filter `==`): foreign board's
  rows do not make an empty board non-empty (no_op stays no_op).
- 2151/2168 (ResetBoard outbox probe `==`): foreign board's
  `FlushBoardAppData`/`DeleteRemoteCard` ops do not turn the empty
  board's no_op into Applied.
- 2175 (`||`→`&&` reminders deliveries leg): empty board with one
  default-reminder delivery on a board task → Applied (ClearBoardContent).
- 2189 (`||`→`&&` muted leg): empty board with the task muted → Applied.
- 2191/2192 (`&&`→`||` emptiness conjuncts): board with a label but no
  stacks/tasks/ops/reminders → Applied (mutant: no_op).
- 2193 (`&&`→`||` board_ops leg): empty board with a pending
  `UpdateBoard` op → Applied (mutant: no_op).
- 2194 (`&&`→`||` reminders leg): empty board with muted task → Applied
  (mutant: no_op). Shares fixture with 2189 but asserts the other
  conjunct's failure mode; separate named tests.
- 2257 (BindBoard stack wipe filter `&&`): tombstoned stack keeps its
  foreign ref (no UpsertStack wipe).
- 2263 (stack remote `!=`): stack ref naming the bind target stays.
- 2265/2295 (`+=`→`*=` wiped_refs): receipt `Bound { wiped_refs: N }`
  with N ≥ 1 on each of stack/label wipe fixtures.
- 2289/2293 (label wipe filter + `!=`): mirror of 2257/2263 for labels.
- 2865 (StartTracking `retain` `!=`): the target task's flush op is
  emitted exactly once, last.
- 2917 (StartHabitTracking no-op guard `&&`): an open task tracker
  makes the repeat a switch, not a no-op (mutant no-ops).
- 3156 (ScheduledDaysOnDailyHabit gate `&&`): a daily habit refuses the
  scheduled_days edit; a weekly habit accepts it.
- 3197 (scheduled_days `!=`): setting the same value is the accepted
  no-op (clock not stamped); a new value stamps.
- 3207 (reminder `!=`): same-value reminder edit is a no-op; changed
  value stamps its clock.
- 3260 (PauseHabit? filter `row.is_live() && row.board == habit.board`):
  board_flush scope — dead/foreign rows not flushed. (region: habit
  op flush)
- 3399 (`<` vs `<=` down-correction): correction to a count below the
  derived count tombstones exactly `derived - count` newest members.
  NOTE: the `derived == *count` early return makes the `<=` mutant
  reach-equivalent on paper — the test pins the down-correction law;
  if measurement still shows it alive, it is proposed for the accepted
  baseline with this analysis as proof.
- 3449 (`-`→`+` backdated mint stamp): synthesized completions in a
  backdated window stamp just inside the window's end (period_end − 1s).
- 3598 (PauseHabit `until < today`, 2 mutants): pause until today is
  accepted; until yesterday is `InvalidHabitPause` (kills both `<=` and
  `==`).
- 3849 (2, ConvertTaskToHabit order source): live habits of the board
  only set the next order (dead habits / foreign boards excluded).
- 3923 (capture-stack head order `+`→`*`): minted head's order is
  `last.order + 1`.
- 4139/4140/4144 (plan_restore_bulk counting): mixed roster counts only
  non-NoOp outcomes (restored == 2, actions only from restored); all-
  NoOp roster is the no-op.
- 4294 (mint_capture_stack order filter): dead stacks excluded from the
  max-order source.
- 4406 (5, bind_wipe_forecast label closure): each conjunct pinned by a
  targeted fixture (foreign board label / deleted label / refless label /
  ref naming the target) against the stranded-op count.
- 4416/4417 (forecast outbox arms): `RenameStack`/`MoveStack`/`UpdateLabel`
  ops on wiped entities count as stranded.
- 4424 (`all_task_authors -> Default`): a rolled/day-roll successor (or
  spawn path) carries the author stamp on every authors field.

Layer law: `plan_day_rolls` and `bind_wipe_forecast` are the lowest
reachable layer for their mutants; everything else goes through
`plan_command` directly (pure, injected ids/clock — deterministic).

## Verification

- Per-issue commits: `test(<module>): kill <cluster> mutation survivors (#NNNN)`.
- Fast gate: `scripts/run-quality-gates.sh cargo nextest run --workspace`.
- Measurement: one `cargo mutants --file` run per touched file
  (app `commands/mod.rs`, state `actor.rs`, `core.rs`, domain
  `command.rs`), through `scripts/memory-gate.sh`, one at a time,
  `timeout 5400`, `--timeout-multiplier 2.0`, before/after missed.txt
  counts recorded in the PR body. Survivors that measurement shows
  alive despite the analysis get an explicit per-item note in the PR
  (proposed accepted line + proof, or backlog issue) — never an added
  baseline line.

## Out of scope / risks

- PR #1646 rebase: new tests only; no edits to tests #1646 touches
  (`cli_undo.rs`, `undo/tests.rs`, `snapshots.rs`, `journal` tests).
- Sibling chunks hold the heavy-command lock intermittently; each long
  run defers and reports the holder if it cannot proceed.
