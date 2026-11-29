# Mutation survivors — domain long tail, test-only chunk (plan)

Date: 2026-11-29 · Branch: `test/mutation-survivors-domain-longtail` · One PR.
Issues: #1608 (reminders.rs), #1609 (recur.rs), #1610 (habit.rs), #1612 (domain misc long tail).
Source lists: `.artifacts/reports/2026-11-28-first-complete-mutation-sweep-report.md`,
`/var/tmp/mutsweep/uniq.txt`. Baseline skips: `scripts/mutation-accepted.txt`
(recur.rs nth_token ×2, reminders.rs `at_due` ×1 — already accepted; skipped).

TEST-ONLY: no production-code edits. One commit per file/issue. Every cargo
invocation via `scripts/memory-gate.sh` / `scripts/run-quality-gates.sh`.
Kill verification: `scripts/run-quality-gates.sh cargo mutants --in-place
--test-tool nextest --test-workspace=false -p taskboard-domain --file <path>`
mirroring the lane args (all in-scope files are mutated by some lane: the
behavioural lane's `--file` list and the data lane's complement).

## Cluster map (survivors → killing test, layer = module test mod)

### habit.rs (#1610) — 12 test gaps + 1 finding
- WeekdaySet (199 empty-iter, 209 & →^ / | / <<→>> / != →==, 215 bits→0/1):
  `weekday_set_days_walks_the_wire_mask_monday_first` — mint via
  `From<u8>` for several masks ({Mon} only, {Tue}, all-7, gaps),
  assert `days()` collects the exact weekday sequence and `bits()`
  round-trips; includes the all-clear mask → empty.
- AdherenceRatio (1286 mint `<=`→> and →None, 1307 is_empty →true and
  `==`→!=): `adherence_ratio_mint_rejects_above_full_and_pins_empty_state`
  — mint(2,1)→None, mint(1,1)→Some non-empty, empty()→is_empty true.
- attribute_window 895 `<`→`<=`: `attribute_window_grace_ends_at_exactly_24h`
  — at == grace_end exactly, prev under quota, natural at quota →
  natural window (mutant returns prev).
- nudge_day 3269 guard `wd != Mon` → true: **equivalent** — `period_start`
  floors Week windows to Monday, so the newly-matched
  (Week, Weekday(Mon)) arm computes offset 0 → `start` verbatim.
  Proposed accepted-baseline line (proof in commit body); no test.
- per_period_totals 1500 (class d dead test bridge, sweep report says
  "delete (finding)"): no test (it is a cfg-visible chunk-5 bridge;
  testing it would test a test-helper). Comment on #1610 re-confirming
  the finding; no new issue (#1610 already records it).

### recur.rs (#1609) — 10 test gaps (nth_token ×2 already accepted)
All in the module test mod; `prev_on_or_before` is private but the
child test module may call it. Fixed dates only.
- `prev_on_or_before_daily_returns_anchor_when_today_equals_anchor`
  (1056 `<`→`<=`): today == anchor → Some(anchor); today > anchor →
  Some(latest member) (kills the `==` variant).
- `prev_on_or_before_weekly_finds_members_in_and_after_the_anchor_week`
  (1075 `<`→`<=`/`==`, 1079 `-`→`+`, 874 week_monday `-`→`+`): anchor
  Mon Jan 5 2026, on=[Mon]: today Wed Jan 7 → Some(Jan 5) (same week;
  kills `<=`); today Mon Jan 19 → Some(Jan 19) (later weeks; kills
  `==` and the `-`→`+` wi arithmetic).
- `prev_on_or_before_monthly_on_day_spans_anchor_and_later_months`
  (1107, 1129 for NthWeekday arm, 874 last_day_of `+`→`*`): Monthly
  OnDay(31), anchor Jan 31 2026: today Mar 15 → Some(Feb 28)? no —
  clamp: today Mar 31 → Some(Mar 31) (kills last_day_of: mutant clamps
  to Mar 28); today Jan 31 → Some(Jan 31) (same month; kills `<`→`<=`);
  today Mar 15 → Some(Feb 28) (later month; kills `<`→`==`).
- NthWeekday arm 1129: Monthly NthWeekday(1, Mon), anchor in Jan,
  today in Mar → Some(the March first-Monday) (kills `==` variant);
  same-month case kills `<=`.
- `schedule_inclusive_bounds_and_empty_when_reversed` (1190 `>`→`==`/`>=`):
  daily every-1 rule: schedule(d,d) == [d] (kills `>=`);
  schedule(d+1, d) == [] (kills `==`).

### reminders.rs (#1608) — 15 test gaps targeted (2 text-form
survivors proposed accepted; `at_due` already accepted)
Fixtures reuse the existing helpers (`live_task`, `at_rule`,
`tracker_habit`, `log_count`, `day5`, `stamp`).
- `reminder_kind_is_due_offset_splits_the_arms` (286): DueOffset →
  true, At → false.
- `remove_break_rule_prunes_only_its_own_rows` (943 `!=`→`==`): two
  break rules with deliveries/dismissals/snoozes; remove one; its rows
  gone, the sibling's intact.
- `delivery_prune_age_horizon_bounds_the_sweep` (987 →Default): with
  `horizon = delivery_prune_age()`, a row aged 89 days is not swept and
  a row aged 91 days is (structural age window, no constant assert).
- `stale_deliveries_adhoc_drift_and_alignment` (1027 `!=`→`==`): Adhoc
  alarm row at the *current* effective occurrence → not swept; drifted
  row → swept.
- `stale_deliveries_at_rule_consults_a_current_row` (1046 `!`, 1059
  `!=`→`==`): eligible At rule with row at current occurrence → not
  swept; moved occurrence → swept (existing test covers part; boundary
  case added for the exact-alignment arms).
- `stale_deliveries_tracker_paused_habit_row_ages_out` (1069 `!`):
  habit paused through today (quota unmet), row at the current anchor
  reading — paused rows are aged rows only via an old occurrence; the
  gate clause is the consulted-verdict for the *ineligible* habit: use
  a paused habit + old occurrence and assert swept (occurrence check
  agrees) AND assert `tracker_firings` empty — no: kill shape is the
  eligible row at the current reading not being swept while the gate
  is dead... see test body for the exact discriminating fixture
  (snooze-walked effective occurrence pinned to an old row via the
  snooze chain).
- `stale_deliveries_tracker_current_receipt_survives` (1084 `!=`→`==`):
  live anchored habit, quota unmet, row at the *current* effective
  occurrence but older than the horizon is impossible (current window
  is fresh) — the discriminator is an old row: swept; the mutant would
  call it consulted. Assert old row swept (mutant keeps it).
- `tracker_eligible_gates_on_live_anchor_and_pause` (1439 `||`→`&&`,
  1448 `>=`→`<`): tombstoned habit with anchor → false; live
  unanchored → false; live anchored unmet quota → true; paused through
  today → false; paused until yesterday → true (lapsed pause re-arms).
- `next_due_instant_ignores_already_delivered_occurrences_per_pass`
  (1685/1699/1712 `&&`→`||`): three deliveries-settled fixtures —
  task-side rule, At rule, adhoc alarm — each delivered at its
  occurrence but not dismissed → next_due_instant None (mutant wakes).
- AtInstant::text_form 228 ×2: no parser exists (display/receipt text
  only) — unkillable without banned text assertions. Proposed
  accepted-baseline lines ×2 (nth_token precedent #1600).

### entities.rs (#1612)
- `task_kind_text_form_roundtrips_both_kinds` (390/391/392/400): parse
  "standard"/"tracker"/unknown → None; text_form of each variant
  parse↔render round-trip.
- `stamp_moves_clock_and_author_together` (683): before/after clock +
  author slot.

### calibration.rs (#1612)
- `calibration_row_gap_requires_both_sides_and_subtracts` (66 ×2, 67,
  73): estimate None → None; untracked → None; tracked →
  Some(actual − estimate) with an exact signed value.

### days.rs (#1612)
- `today_sections_window_bounds_are_half_open` (349/358): scheduled /
  done instants at start (in), at end (out), before start (out); the
  `&&` mutant killed by a before-start scheduled task with the second
  conjunct true.

### tracking_stats.rs (#1612)
- `window_split_total_and_is_empty_pin_the_tile` (47 ×2, 53 ×3): work
  + respite both nonzero → total = sum; empty split → is_empty;
  work-only → not empty.
- `work_blocks_window_is_half_open` (153): entry starting exactly at
  window end excluded; at start included.

### tracking.rs (#1612)
- `work_threshold_parses_day_units` (360): parse "1d" → as_duration ==
  86_400 s (typed duration assert).
- `break_crossing_boundary_cases` (445 `>`→`>=`, 454 `&&`→`||`, 490
  `/`→`%`, 496 `/`→`*`, 500 `+`→`*`): single span below threshold →
  None; crossing exactly at span end / mid-span with exact arithmetic
  (threshold, slope chosen so quotient and remainder are both
  non-trivial); zero-length span ignored; two spans where the second
  touches exactly at the first's end (active_at boundary); threshold
  met exactly at `now` (open span).

### order.rs (#1612)
- `multi_move_commands_orders_by_ring_then_stack_order` (123): two
  members whose ring positions vs in-stack orders disagree on
  ordering; the sort key's equality arm pinned by a member already in
  the target stack.

### remote.rs (#1612)
- `remote_board_snapshot_accessors_split_the_variants` (144/153):
  Deck payload → as_deck Some / as_files None; Files payload →
  mirror image (pointee identity asserted via the snapshot contents).

### reflection.rs (#1612)
- `import_reflections_tombstone_settles_exactly_once` (429): live
  entry, incoming tombstone clock == updated_at → applied once (not
  "already"); already-tombstoned entry with the same clock → skipped
  (mutant `||` re-applies).
- `window_misses_anchors_strictly_inside_the_window_before_now` (675):
  task scheduled exactly at `now` → no miss; a minute earlier → miss.

### state.rs (#1612)
- `live_ownable_bindings_exist_requires_live_bound_and_owned` (601 ×2,
  602, 603): empty state → false; live board bound to an owned
  connector → true; deleted board with owned binding → false; live
  board bound to a non-owner → false.

### habit_event.rs (#1612)
- `window_mark_members_returns_newest_first` (352): several marks in
  one window → ids newest-first (the `.rev()` walk).
- `derived_window_views_splits_counts_and_posture` (418): mixed
  completion + skip events → both maps populated with the right keys.

### board_move.rs (#1612)
- `plan_board_adoption_refuses_wrong_binding_collision_and_self_rekey`
  (112, 151): unbound local → Err(NotBoundToMovedDeck); bound to a
  different deck → same; new_board == local → Ok (self re-adopt is
  legal); new_board = another existing board with no ref collisions →
  Err(Collision) (kills `!=`→`==`).
- `plan_board_adoption_maps_only_the_local_boards_rows` (157): task in
  another board's stack is not remapped; local task is.
- `rewrite_uuid_text_replaces_known_uuids_and_keeps_the_rest` (232
  `-`→`+`): **equivalent** — the `bytes.len() - at >= UUID_LEN` guard
  is redundant with `str::get`'s range check (get(at..at+36) is None
  whenever `len − at < 36`), so the mutation cannot change behavior.
  Proposed accepted-baseline line; test still added for the replace
  behavior (regression net, not the mutant).

### persistence.rs (#1612)
- `corruption_detail_splits_the_variants` (225 ×2): Corrupted →
  Some(detail) with the exact table/row; Unavailable → None.
- `apply_actions_delete_reminder_rule_cascades_only_its_rows` (642):
  two rules with deliveries/dismissals/snoozes; DeleteReminderRule
  removes only its own.
- `apply_actions_board_wipe_cascades_default_rows_only_for_that_board`
  (793/809): delete-board cascade removes the board's tasks' muted
  marks and Default deliveries, leaves another board's intact.
- `apply_actions_wipe_dooms_only_the_boards_ref_deletes` (851):
  queued DeleteRemoteCard/Stack outbox ops on the wiped board are
  dropped; another board's survive.

### push.rs (#1612)
- `plan_ref_card_and_stack_groups_one_group_per_ref` (859/876): direct
  unit call with two refs each → one group per ref, right idx/target/
  materialized shape, empty subsumed.

## Sequencing
1. `docs(plan)` commit (this file).
2. One `test(<module>)` commit per file, grouped per issue where a file
   maps to one issue; #1612 files get one commit per file.
3. Accepted-baseline additions land as their own commit
   `test(mutation): accept equivalent/display-text survivors (#1608
   #1609 #1612)` — lines: habit.rs:3269:61, board_move.rs:232:32,
   reminders.rs:228:9 ×2 (+ any empirically proven equivalent found
   during verification, reported in the PR).
4. Fast gate: `scripts/run-quality-gates.sh cargo nextest run
   --workspace` (background + poll).
5. Per-file mutants verification runs (bounded, backgrounded),
   `mutants.out/missed.txt` before/after; `git status` clean check
   after each `--in-place` run; delete `mutants.out/`.
6. Stage-3 review, rebase, push, PR with per-issue counts.
