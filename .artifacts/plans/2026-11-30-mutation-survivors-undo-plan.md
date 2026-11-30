# Plan — kill the surviving mutants in `undo.rs` (#1604) and the state-actor drain-disarm survivor (#1655)

Chunk: `test/mutation-survivors-undo` · branch `test/mutation-survivors-undo` · one PR · TEST-ONLY (no production-code change).

## Goal

Reduce the surviving-mutant count of

1. `crates/taskboard-domain/src/undo.rs` — 44 survivors in the
   2026-11-28 sweep (#1604), but the file changed heavily since
   (board-verb undo wave 1: #1623/#1646/#1661 — new `InverseClass`
   variants, `DeletedBoard` composite, redo re-arm). The old list is
   a reference, not the oracle: a **fresh full-file measurement**
   produces today's survivor list, and tests are written per cluster
   against that.
2. `crates/taskboard-state/src/actor.rs:529:37` — `timer_armed`
   drain-disarm conjunct `&&`→`||` (#1655). Killing test in
   `crates/taskboard-state` `suite/reminders.rs`.

## Method

- Every `cargo mutants` invocation:
  `timeout 5400 scripts/memory-gate.sh cargo mutants --in-place --test-tool nextest --test-workspace=false -p <crate> --file <path> --timeout-multiplier 2.0`,
  background + poll, ONE FILE AT A TIME, only when no other
  `cargo mutants` process exists. The dispatcher's `habit.rs` run
  holds the lane at chunk start — wait for it, never bare, never
  `--jobs`.
- If the full-file `undo.rs` sweep cannot finish inside the 5400 s
  bound: measure by function (`--re 'in (fn_name)$'`) in bounded
  runs, and state exactly what was and was not measured in the PR.
- Before each run: all work committed; proptest-regression files
  restored/deleted; `mutants.out/` deleted before committing.
- After each run: `ls -d /tmp/cargo-mutants-*` (only the tool's own
  install cache may remain).

## Test clusters (from the 2026-11-28 report §undo.rs; refreshed by the new measurement)

| Cluster (function) | Old survivors | Killing shape (lowest layer, `tests.rs` harness) |
|---|---|---|
| `pre_images` | UpsertBoard / UpsertHabitEvent arms | drive a command whose plan upserts a board / a habit event; assert the pre-image list carries the matching `PreImage` variant with `before: Some(..)` |
| `watermark_of` | UpsertBoard / UpsertHabitEvent arms | same fixtures, assert the watermark stamp for `JournalEntity::Board(..)` / `HabitEvent(..)` |
| `plan_undo` | `restored_labels.contains` guard; `TombstoneHabitEvent/RestoreHabitEvent` arm | undo of a label restore where another label with the same name exists (guard distinguishes); undo of an event tombstone/restore (verbatim-row inverse) |
| `synthesize_undo` | ~19 guards/arms across label, habit, skip, image-key paths | per-arm fixtures asserting the synthesized inverse command batch (typed `StateCommand` equality) and refusals (`TargetNoLongerInvertible`) under interleaved writes |
| `journaled_habit_event_images` | `event.habit == *habit` guard | two-habit fixture: the mint lookup must pick the addressed habit's event |
| `journaled_time_entry_pre_image` | `pre_id == id` guard | two delete entries in the journal; undo must use the addressed entry's pre-image |
| `habit_event_snapshots` | `image_habit == habit` guard | two-habit window entries |
| `habit_event_row_guard` | whole-body stub, arm delete, `!=`→`==` | tombstone-then-mutate refusal (guard fires), tombstone-then-restore passes, missing watermark refuses |
| `check_label_clock` | body stub | a label clock ahead of the journal stamp refuses (typed error) |
| `WalkMirror::seed` / `outbox` / `walk_budget` | field deletes, `vec![]`, `+`→`*` | undo/redo across a seeded walk with a known outbox and a budget that distinguishes + from * |
| `plan_redo_to` | `+=`→`*=`, `>`→`==`/`>=` | redo iteration count mechanics at the boundary (exactly-at vs beyond) |

## #1655 (state actor)

`suite/reminders.rs` fixture: reminders-enabled engine, due reminder
scheduled, `SystemEvent::Shutdown` enters the drain; paused time
advanced past the due instant; assert no notifier fire / no reminder
deliveries occur during the drain (structural: the notifier fake
records nothing; terminal-state assertion). One behavior, one test.

## Gates

- Fast gate: `scripts/run-quality-gates.sh cargo nextest run --workspace`
  (background + poll). Full §10 suite and llvm-cov are the
  dispatcher's.
- Commit discipline: standalone commits — `docs(plan): …`,
  `test(undo): … (#1604)`, `test(state): … (#1655)`; no `--no-verify`;
  commit bodies via `-F` heredoc.

## Rules honoured

- TEST-ONLY. A survivor revealing a real bug / dead code / equivalent
  mutant → STOP on that item: propose the exact
  `scripts/mutation-accepted.txt` line + proof, or a `backlog:` issue
  (search first; #1625–#1660 exist). No accepted lines added here.
- AGENTS §5: no sleeps, no text assertions, typed outcomes,
  deterministic clocks, one behavior one test.
