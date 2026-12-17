# Mutation sweep triage — 36 enforced-family survivors + app-core re-slice (chunk plan)

Date: 2026-12-17. Owner: dedicated mutation-test chunk (issue #1993, items
1–2 only; items 3–4 are later waves). Worktree:
`taskboard-WT-test-mutation-sweep-triage`, branch `test/mutation-sweep-triage`
(at `origin/main` `8c7e783bf`). Inputs: sweep run
[49837802860](https://github.com/D4id4los/taskboard/actions/runs/49837802860)
(2026-12-16, complete, `main` @ `ec7afbe24`); lane law
`docs/testing_strategy.org` §13; prior triage format
`.artifacts/reports/2026-12-01-second-complete-mutation-sweep-report.md`.

## Scope

1. Triage the 36 new survivors of the three ENFORCED families
   (`domain-behavioural` 3, `domain-data` 13, `ui-pure` 20): per survivor
   exactly one of
   - **(a) kill** — a new typed lowest-layer test, verified TDD-style: the
     scoped mutants run shows the test failing under the mutant and the
     full clean suite passing;
   - **(b) propose-accept** — equivalent / log-only / unkillable-by-the-no-text-assertions-law:
     the proposed `scripts/mutation-accepted.txt` entry text goes into the
     chunk report verbatim for the OPERATOR; this chunk never edits the
     accept list;
   - **(c) real bug** — production fix + test, reported prominently.
2. Re-slice the `app-core` family: edit ONLY the SPECS row's slice count
   (and its sizing comment) in `.github/workflows/mutation-testing.yml`,
   same selector args; keep every doc that states a total consistent.

Out of scope: measurement-window triage of the three new families (item 3),
the complete re-sweep (item 4), any `measure → enforce` flip, any accept-list
edit, any push/PR (dispatcher owns those).

## Relocation (ec7afbe24 → 8c7e783bf)

All 36 relocated by description via
`scripts/memory-gate.sh cargo mutants --list --file <path> --re '<fn>'`
(the sanctioned scoped spelling). Result:

- `days.rs`, `merge.rs`, `command.rs`, `presentation.rs`,
  `view_state.rs`: coordinates byte-identical to the issue's.
- `undo.rs`: uniform **+8 lines** (an insert above line 2127 at
  `ec7afbe24`): 2127→2135, 2217→2225, 2454→2462, 2584→2592,
  3305→3313, 3330→3338, 3352→3360. Each current coordinate was read and
  verified to carry the described replacement.

## Method per family

- **domain-behavioural / domain-data** (`days.rs`, `merge.rs`, `undo.rs`,
  `command.rs`): lowest-layer unit tests in the file's existing
  `#[cfg(test)]` modules (days tests, merge `per_field_fold_tests`,
  undo `tests.rs` via the `Harness` + direct `synthesize_undo` calls,
  command planner tests). Kills assert typed outcomes only
  (`matches!(err, CommandError::…)`, plan `CommandOutcome`, section
  membership, `TrackingFoldChanges` contents, returned `StateCommand`
  enum shapes). Where a survivor proves equivalent, the proof sketch with
  `file:line` evidence goes into the report.
- **ui-pure** (`presentation.rs`, `view_state.rs`): kills ride the
  established structural patterns — typed enum asserts
  (`PauseBadgePosture`, `RowSubject`), the ladder-label distinctness
  pattern ("distinct spans render distinct labels", never wording),
  flow-level `Flow::…` asserts after `reconcile`, walk-cursor facts after
  `toggle_today_section`. Text producers are killed ONLY where a branch
  SELECTION (not wording) is observable through distinctness/presence;
  arithmetic-inside-text survivors are propose-accept candidates.
- **TDD**: every new kill test first demonstrated to fail under its
  mutant (scoped `scripts/mutants-gate.sh --in-place --timeout-multiplier
  2.0 --test-tool nextest --test-workspace=false -p <pkg> --file <path>
  --re '<unanchored fn>'`, one run at a time, tree committed, mutants.out
  deleted after) and to pass on clean code (nextest package run through
  the memory gate).
- No tautological kills, no text assertions, no weakening of existing
  tests, no `mutation-accepted.txt` edits, no golden-image changes (a
  forced golden change = STOP and report).

## Time caps

- Each scoped mutants run: single `--file` + one-function `--re`,
  self-capped minutes (`--jobs` default sequential, `--timeout-multiplier
  2.0`); run via `scripts/mutants-gate.sh` only, one at a time.
- Any gate or mutants run that would contend (>1 queued heavy command) or
  blow the session budget: commit, report `deferred: <reason>`, end turn.

## The 36 survivors — coordinates, hypotheses, kill homes

Legend: K = planned kill (test), A = planned propose-accept (operator),
evidence `file:line` refers to the current tree.

### `domain-behavioural` — days.rs (`today_sections_with_horizon`)

| # | survivor (current coords) | verdict | plan |
|---|---|---|---|
| 1 | `days.rs:387:39 > → >=` | A | equivalent: `horizon_on` at `upcoming_horizon == 0` turns on but the band `[end, end)` is empty (days.rs:388–390, 409–410) — `candidate` is `None` for every input, same fallthrough (proof in report) |
| 2 | `days.rs:410:55 && → ||` | A | equivalent: a duedate `< end` cannot reach line 410 — `[now, end)` is captured by the due-today leg (days.rs:400) and `< now` is excluded by the overdue skip (days.rs:392; `overdue_tasks` = live ∧ open ∧ d < now, reminders.rs:1822) — the mutant's extra disjunct is unreachable |
| 3 | `days.rs:410:61 < → <=` | K | boundary: a duedate exactly at `horizon_end` must not land in Upcoming. Existing `upcoming_band_is_half_open_on_the_window_edges` (days.rs:1444) only exercises the SCHEDULED filter leg (409); add the duedate leg |

### `domain-data` — merge.rs / undo.rs / command.rs

| # | survivor | verdict | plan |
|---|---|---|---|
| 4 | `merge.rs:1294:29 |= → &=` (`fold_time_entries`) | K | the documented return contract: a leg-only adoption (row duel lost, start leg wins via a newer leg stamp) must still report the upsert + keep `updated_at` at the max (merge.rs:1313–1319). Existing tests drop the `TrackingFoldChanges` return (e.g. merge.rs:6570) |
| 5 | `merge.rs:1430:29 |= → &=` (`fold_habit_time_entries`) | K | the habit-log twin of #4 (same shape, merge.rs:1449–1452) |
| 6 | `undo.rs:2135:14 guard *pre_id == habit → true` | K | resolution scope: another habit's `PreImage::Habit` does not satisfy `plan_habit_pause_triple_restore` — feed one pause entry's images under a different habit's entry, expect `CommandError::NothingToUndo` |
| 7 | `undo.rs:2225:5 habit_time_entry_stamp_guard → Ok(())` | K | the guard's law: a habit-log row whose `updated_at` moved since the recorded stamp refuses `TargetNoLongerInvertible{UpdatedAt}` through the `ReopenHabitTimeEntry` inverse |
| 8 | `undo.rs:2462:71 < → >` (`DeletedStack` stack leg) | K | the at-or-above law's ABOVE leg (undo.rs:2440–2444 "a lower bound, not equality; 2026-12-14"): a stack tombstoned on a stamp strictly above the recorded one still undoes (`Ok(inverses)`); equality does NOT distinguish `<` from `>` |
| 9 | `undo.rs:2592:63 < → >` (`DeletedBoard` label leg) | K | same law at the label child: a label tombstoned above recorded keeps the composite restore (`RestoreLabel` rides); mutant refuses the whole line |
| 10 | `undo.rs:3313:22 guard *pre_id == id → true` (`ReopenTimeEntry`) | K | resolution scope: a foreign entry's pre-image does not satisfy the reopen inverse — expect `NothingToUndo` |
| 11 | `undo.rs:3338:22 guard *pre_id == id → true` (`ReopenHabitTimeEntry`) | K | the habit-log twin of #10 |
| 12 | `undo.rs:3360:17 delete arm PreImage::TimeEntry{id, ..}` (`RestoredTimeEntryVerbatim`) | K | totality row's law: undoing a verbatim restore re-deletes the restored row — synthetic `RestoreTimeEntryVerbatim` journal line + `TimeEntry` pre-image → `Ok([DeleteTimeEntry{id}])`; arm deletion → `NothingToUndo` |
| 13 | `command.rs:1079:27 || → &&` (`task_reorder_plan`) | K | the mover's own edges are accepted in-place drops (command.rs:1075–1078): `target == position` → `no_op()` with zero actions; the mutant falls through to the splice and emits the unconditional board flush with `Applied` (command.rs:1109–1115) |
| 14 | `command.rs:1079:49 + → *` | K | the same law at the `position + 1` edge (`*` duplicates the `== position` condition, so the below-self drop stops being a no-op) |
| 15 | `command.rs:1918:41 && → ||` (`plan_command` TaskReorder row source) | K | the row source is the mover's own stack's live rows; a live task from another stack must not inflate `position` (command.rs:1913–1930) — with a cross-stack row sorting between, the excluded-gap translation must still land the identity splice (`NoOp`) |
| 16 | `command.rs:3539:43 != → ==` (`ReopenTimeEntry` ops) | K | the `StartTracking` flush shape: one op per touched task, target last (command.rs:3534–3541) — a second open entry on another task, closed by the close-all, keeps its own `UpdateAppData` flush op |

### `ui-pure` — presentation.rs / view_state.rs

| # | survivor | verdict | plan |
|---|---|---|---|
| 17 | `presentation.rs:2496:27 < → <=` (`recur_pause_standing`) | K | boundary: `now == span.until` is inert (`false`) — the existing `recur_pause_standing_keys_on_the_span` covers lapsed-strictly-before only |
| 18 | `presentation.rs:2522:16 < → ==` (`recur_badge_label`) | K | distinctness pattern: a standing span renders the pause phrase, distinct from the lapsed/no-span rendering (the span gate branch flips; wording never asserted) |
| 19 | `presentation.rs:2522:16 < → >` | K | same test: strictly-inside `now` must take the pause branch |
| 20 | `presentation.rs:2522:16 < → <=` | K | boundary determinism: at `now == span.until` the label renders the lapsed class — equal to the past-until rendering at the same `today` (day-granularity determinism), unequal under the mutant |
| 21 | `presentation.rs:9420:21 && → ||` (`snooze_span_phrase`) | K | extend the ladder distinctness test with a ≥1440 non-multiple sample (1500 min = 25 h): the coarsest EXACT unit law — the mutant day-buckets it ("1 day") and collides with 1440's label |
| 22 | `presentation.rs:9438:13 >= → <` (`timer_preset_phrase`) | A (expected) | class-a text producer whose branches differ only in the number inside the text — distinctness cannot see it (every sample set stays distinct under the mutant), no parser consumer exists (models.rs:891 maps labels 1:1). Confirm during implementation; else propose accept |
| 23 | `presentation.rs:9439:26 / → *` | A (expected) | same class: `hours = mins * 60` changes only the number inside the label; every sample set stays distinct; no re-parse consumer |
| 24 | `presentation.rs:9475:9 || → &&` (`label_surface_contrast_low`) | K | contract "invalid hex returns false" (presentation.rs:9469): a 6-char non-hexdigit SURFACE must answer `false`; the mutant gates past the check and panics in `relative_luminance` (`u8::from_str_radix(…).expect`, presentation.rs:961). Existing tests only pass invalid first args |
| 25 | `presentation.rs:9479:38 < → <=` | A (expected) | distinguishable only by a pair whose f64 contrast ratio is exactly 3.0 — none exists on the representable grid (exhaustive gray-lattice scan: zero hits, closest 3.0000043 at `242424`/`6d6d6d`; black-pairs reduce to an exact-0.1 luminance no 8-bit triple reaches; powf irrationality). Proof + scan method in the report |
| 26 | `presentation.rs:9957:5 audio_posture_note → "xyzzy"` | K | presence/absence structural fact: the Enabled posture renders NO note (the ruled silence, presentation.rs:9959) — `is_empty()` on the `&'static str`; the mutant is never empty. Judgment call flagged for review |
| 27 | `presentation.rs:616:5 board_delete_redo_caption → "xyzzy".into()` | K | distinctness pattern: the caption binds the armed subject's title (#1659 law, presentation.rs:609–614) — two different titles must render two different captions |
| 28 | `presentation.rs:1641:42 > → >=` (`tracking_chip`) | K | tie law: identical `(start, uuid)` ranks across families land on the TASK entry (strict `>` → equal falls to the else) — typed `RowSubject::Task` assert; the existing `tracking_chip` tests never tie both fields |
| 29 | `presentation.rs:2011:19 < → <=` (`pause_span_posture`) | K | `PauseSpan` is invariant-free (habit.rs:518–526): an empty span (`from == until`) at its own instant is `None`, never `Scheduled` — typed enum assert |
| 30 | `view_state.rs:2619:13 delete Habit arm` (`row_carries`) | K | walk retarget: a habit-focused cursor whose section collapses lands on a still-visible row (`toggle_today_section` path); arm deletion reads `previous_position: None` and never retargets |
| 31 | `view_state.rs:2619:77 == → !=` | K | same test (equal ids must carry) |
| 32 | `view_state.rs:2620:13 delete BreakRule arm` | K | roster-focused cursor + Timers collapse with no remaining rows → the cursor clears (roster walk family) |
| 33 | `view_state.rs:2625:20 == → !=` | K | same test |
| 34 | `view_state.rs:2633:9 clear_today_walk → ()` | K | same test (the clear branch: cursors all `None` after the collapse) |
| 35 | `view_state.rs:2715:19 && → ||` (`today_rows` Timers gate) | K | the kiosk roster absence: kiosk + Timers expanded → `today_rows` carries no `BreakRule` rows |
| 36 | `view_state.rs:5477:52 && → ||` (`reconcile` targeted redo leg) | K | the armed subject is the exact `(entry, board)` pair (view_state.rs:5460–5466): a branch row carrying only one half (foreign entry, right board) must NOT keep the strip armed — `Flow::None` after `reconcile` |

Expected tally at plan time: kills 30, propose-accept 6 (#1, #2, #22, #23,
#25 — and #26 only if the emptiness kill is rejected during
implementation; it is currently planned as a kill). The tally restates
per-verdict counts in the final report.

## app-core re-slice (scope item 2)

Sweep data: 22 slices × ~153 mutants (3359 total); 19 finished at
2h05–2h35 (≤ 155 min ⇒ ≤ ~51 s/mutant incl. overhead); slices 20–22 (the
source-order tail — the heaviest test closures) were killed at
~2h30–2h40 without a report, so the tail's true per-mutant cost is
unbounded above (only > ~53 s/mutant at the kill point).

New count: **32** slices.

Arithmetic (workflow sizing law: mutants × s/mutant + overhead vs the
240-min cap, ≥ 15% headroom ⇒ per-shard budget 204 min):
- planning bound for the tail: **100 s/mutant** (an explicit 2× safety
  factor over the observed finished average — the only honest envelope
  the one kill data point supports);
- overhead: **25 min** (the workflow's standard figure, consistent with
  app-pdf's measured sizing; app-core shares the full apt + GL chain);
- per-shard work: 3359 / 32 ≈ 105 mutants × 100 s ≈ 175 min + 25 =
  **~200 min ≤ 204** (16.7% headroom ✓).

After the change: app-core row `22 → 32`, total workflow shards
12+18+1+31+1+1+2+3+3+32 = **104** (was 94). The sizing comment above the
SPECS table gains the re-slice note with this arithmetic; selector args
unchanged. The next complete dispatch is the true measurement (the
workflow's own law) — if the finished per-shard wall drops far under the
budget, the count is adjusted DOWN at that re-slice, never here.

Risk accepted: 10 extra shards cost ~10 full-chain baseline builds per
complete sweep; a killed tail instead voids the entire sweep's delta
value (no swept markers ⇒ the baseline ref refuses to advance, #1480
contract) — over-sizing is the cheap error direction.

## Acceptance

- [ ] Every planned kill: test named for the behaviour, typed/structural
      asserts only, passes clean, fails under its mutant (scoped run
      evidence in the report).
- [ ] Every propose-accept: proposed entry text verbatim in the report,
      same format as existing entries, one-paragraph justification with
      file:line evidence — NOT applied to `scripts/mutation-accepted.txt`.
- [ ] Any real bug found: production fix + test, prominent in the report.
- [ ] app-core SPECS row re-sliced, selector args untouched, comment +
      totals consistent everywhere a total is stated.
- [ ] Gates green: fmt, clippy `-D warnings`, full nextest workspace,
      doc tests, cargo deny. Zero golden changes.
- [ ] No edits to `scripts/mutation-accepted.txt`; any pin shifts in it
      reported as old→new lines for the dispatcher.
- [ ] Out-of-scope discoveries → `backlog:` issues (search first).
- [ ] Report at `.artifacts/reports/2026-12-17-mutation-sweep-triage-report.md`.
