# First complete mutation sweep — triage report (2026-11-28)

Run: GitHub Actions run **46163985749**, 2026-11-28, taken after the lane redesign (#1591). 63 shards, all inside the 240-min cap. Triage performed 2026-11-28 against `origin/main` (`2d2eaf46`). The operator ruled: NOT one issue per survivor — this report lists every survivor; one `backlog:` issue per file/module group carries the fix shape (issues #1600–#1612, plus the pre-existing #1587/#1588 for the two `taskboard-app` survivors).

## 1. Run facts and score

| family | tested | missed |
|---|---|---|
| app-pdf | 124 | 2 |
| domain-behavioural | 1273 | 69 |
| domain-data | 2065 | 428 |
| state | 189 | 15 |
| ui-pure | 1610 | 153 |
| **total** | **5261** | **667** |

Score arithmetic (`caught + timeouts / tested − unviable`): caught 3471 + timeouts 77 = 3548; tested 5261 − unviable 1046 = 4215; **score = 84.2 %** (667 missed of 4215 effective).

## 2. Excluded: the Kani proof harness (158 mutants)

All 158 survivors in `crates/taskboard-domain/src/verify.rs` are the Kani proof-harness file, compiled only under `cfg(kani)` and never by `cargo test` — cargo-mutants can never kill anything in it. The `domain-data 18/18` shard is entirely this file: 110 mutants tested, 110 missed, 0 caught, 0 unviable — a whole-shard zero score with no signal (a shard of pure data-constructor shapes whose only reachable tests are the harness's own proofs). These are **not** real gaps. The file is now excluded from the sweep: the `--exclude crates/taskboard-domain/src/verify.rs` entry on the `domain-data` shard in `.github/workflows/mutation-testing.yml`, landed alongside this report in the `ci/mutation-lane-baseline-and-report` PR (#1480). Listed here for completeness, not triaged.

Excluding them leaves **490 real survivors** (667 shard hits; 648 unique by name; 19 shard duplicates collapse under `uniq`).

## 3. Class taxonomy and overall split

- **(a) text-producing / unkillable by design** — the mutation only changes a user-visible string, which the test discipline (AGENTS §5's no-text-assertions rule) forbids asserting. Accepted baseline (`scripts/mutation-accepted.txt`).
- **(b) equivalent / unkillable** — provably behaviour-preserving or test-unobservable (documented-dead guard arm, tracing-only predicate, literal `Self::default()`). Accepted baseline with proof sketch.
- **(c) real test gap** — a pinnable behaviour no test pins; each cluster gets a named lowest-layer test in its group issue.
- **(d) design smell** — the mutant survives because the code is unused or its result discarded; fix is deletion.

**Split of the 490: (a) 57 · (b) 7 · (c) 425 · (d) 1.** Proposed accepted-baseline additions: **64 lines** (57 a + 7 b) — appendix A; the exact file-format version is in `accepted-additions.txt` alongside this report.

## 4. By-file table

| file | survivors | a | b | c | d | issue |
|---|---|---|---|---|---|---|
| `taskboard-ui-slint/src/presentation.rs` | 93 | 55 | 0 | 38 | 0 | #1600 |
| `taskboard-ui-slint/src/resolver.rs` | 4 | 0 | 0 | 4 | 0 | #1600 |
| `taskboard-domain/src/command.rs` | 60 | 0 | 3 | 57 | 0 | #1601 |
| `taskboard-ui-slint/src/view_state.rs` | 53 | 0 | 0 | 53 | 0 | #1602 |
| `taskboard-domain/src/pipeline.rs` | 48 | 0 | 3 | 45 | 0 | #1603 |
| `taskboard-domain/src/undo.rs` | 44 | 0 | 0 | 44 | 0 | #1604 |
| `taskboard-domain/src/reconcile.rs` | 25 | 0 | 0 | 25 | 0 | #1605 |
| `taskboard-domain/src/appdata.rs` | 24 | 0 | 0 | 24 | 0 | #1606 |
| `taskboard-domain/src/merge.rs` | 20 | 0 | 0 | 20 | 0 | #1607 |
| `taskboard-domain/src/reminders.rs` | 18 | 0 | 1 | 17 | 0 | #1608 |
| `taskboard-domain/src/recur.rs` | 14 | 2 | 0 | 12 | 0 | #1609 |
| `taskboard-domain/src/habit.rs` | 13 | 0 | 0 | 12 | 1 | #1610 |
| `taskboard-state/src/actor.rs` | 10 | 0 | 0 | 10 | 0 | #1611 |
| `taskboard-state/src/core.rs` | 5 | 0 | 0 | 5 | 0 | #1611 |
| `taskboard-domain/src/journal.rs` | 7 | 0 | 0 | 7 | 0 | #1612 |
| `taskboard-domain/src/entities.rs` | 7 | 0 | 0 | 7 | 0 | #1612 |
| `taskboard-domain/src/tracking_stats.rs` | 6 | 0 | 0 | 6 | 0 | #1612 |
| `taskboard-domain/src/tracking.rs` | 6 | 0 | 0 | 6 | 0 | #1612 |
| `taskboard-domain/src/persistence.rs` | 6 | 0 | 0 | 6 | 0 | #1612 |
| `taskboard-domain/src/board_move.rs` | 5 | 0 | 0 | 5 | 0 | #1612 |
| `taskboard-domain/src/state.rs` | 4 | 0 | 0 | 4 | 0 | #1612 |
| `taskboard-domain/src/calibration.rs` | 4 | 0 | 0 | 4 | 0 | #1612 |
| `taskboard-domain/src/days.rs` | 3 | 0 | 0 | 3 | 0 | #1612 |
| `taskboard-domain/src/remote.rs` | 2 | 0 | 0 | 2 | 0 | #1612 |
| `taskboard-domain/src/reflection.rs` | 2 | 0 | 0 | 2 | 0 | #1612 |
| `taskboard-domain/src/push.rs` | 2 | 0 | 0 | 2 | 0 | #1612 |
| `taskboard-domain/src/habit_event.rs` | 2 | 0 | 0 | 2 | 0 | #1612 |
| `taskboard-domain/src/order.rs` | 1 | 0 | 0 | 1 | 0 | #1612 |
| `taskboard-app/src/commands/mod.rs` | 2 | 0 | 0 | 2 | 0 | #1587/1588 |

## 5. Per-file survivor listings

Every survivor grouped by the function/predicate it touches, with its class and a one-line note. Names are byte-equal to cargo-mutants' output (the accepted-baseline format).

### `taskboard-ui-slint/src/presentation.rs` — 93 survivors (a 55 / b 0 / c 38 / d 0), issue #1600

**rule_created_phrase**
- (a) `crates/taskboard-ui-slint/src/presentation.rs:1248:5: replace rule_created_phrase -> String with String::new()` — display text; accepted (AGENTS §5)
- (a) `crates/taskboard-ui-slint/src/presentation.rs:1248:5: replace rule_created_phrase -> String with "xyzzy".into()` — display text; accepted (AGENTS §5)

**snoozed_phrase**
- (a) `crates/taskboard-ui-slint/src/presentation.rs:1278:5: replace snoozed_phrase -> String with "xyzzy".into()` — display text; accepted (AGENTS §5)

**banner_rows**
- (c) `crates/taskboard-ui-slint/src/presentation.rs:1310:39: replace > with >= in banner_rows` — test gap: pin at lowest layer

**blank_record_notice_phrase**
- (a) `crates/taskboard-ui-slint/src/presentation.rs:1431:5: replace blank_record_notice_phrase -> String with String::new()` — display text; accepted (AGENTS §5)
- (a) `crates/taskboard-ui-slint/src/presentation.rs:1431:5: replace blank_record_notice_phrase -> String with "xyzzy".into()` — display text; accepted (AGENTS §5)

**flow_replacement_notice_phrase**
- (a) `crates/taskboard-ui-slint/src/presentation.rs:1439:5: replace flow_replacement_notice_phrase -> String with String::new()` — display text; accepted (AGENTS §5)
- (a) `crates/taskboard-ui-slint/src/presentation.rs:1439:5: replace flow_replacement_notice_phrase -> String with "xyzzy".into()` — display text; accepted (AGENTS §5)

**habit_log_notice_phrase**
- (a) `crates/taskboard-ui-slint/src/presentation.rs:1447:5: replace habit_log_notice_phrase -> String with String::new()` — display text; accepted (AGENTS §5)
- (a) `crates/taskboard-ui-slint/src/presentation.rs:1447:5: replace habit_log_notice_phrase -> String with "xyzzy".into()` — display text; accepted (AGENTS §5)

**habit_skip_notice_phrase**
- (a) `crates/taskboard-ui-slint/src/presentation.rs:1455:5: replace habit_skip_notice_phrase -> String with String::new()` — display text; accepted (AGENTS §5)
- (a) `crates/taskboard-ui-slint/src/presentation.rs:1455:5: replace habit_skip_notice_phrase -> String with "xyzzy".into()` — display text; accepted (AGENTS §5)

**habit_pause_invalid_phrase**
- (a) `crates/taskboard-ui-slint/src/presentation.rs:1466:5: replace habit_pause_invalid_phrase -> String with String::new()` — display text; accepted (AGENTS §5)
- (a) `crates/taskboard-ui-slint/src/presentation.rs:1466:5: replace habit_pause_invalid_phrase -> String with "xyzzy".into()` — display text; accepted (AGENTS §5)

**adhoc_alarm_notice_phrase**
- (a) `crates/taskboard-ui-slint/src/presentation.rs:1476:5: replace adhoc_alarm_notice_phrase -> String with String::new()` — display text; accepted (AGENTS §5)
- (a) `crates/taskboard-ui-slint/src/presentation.rs:1476:5: replace adhoc_alarm_notice_phrase -> String with "xyzzy".into()` — display text; accepted (AGENTS §5)

**task_menu_subject**
- (c) `crates/taskboard-ui-slint/src/presentation.rs:1607:39: replace == with != in task_menu_subject` — test gap: pin at lowest layer

**recur_field_flavours**
- (c) `crates/taskboard-ui-slint/src/presentation.rs:2151:13: delete match arm RecurPatternKind::Weekly in recur_field_flavours` — test gap: pin at lowest layer
- (c) `crates/taskboard-ui-slint/src/presentation.rs:2157:13: delete match arm RecurPatternKind::Weekly in recur_field_flavours` — test gap: pin at lowest layer
- (c) `crates/taskboard-ui-slint/src/presentation.rs:2161:13: delete match arm (RecurPatternKind::Monthly, MonthlyMode::OnDay) in recur_field_flavours` — test gap: pin at lowest layer
- (c) `crates/taskboard-ui-slint/src/presentation.rs:2167:13: delete match arm (RecurPatternKind::Monthly, MonthlyMode::NthWeekday) in recur_field_flavours` — test gap: pin at lowest layer
- (c) `crates/taskboard-ui-slint/src/presentation.rs:2173:13: delete match arm RecurBoundKind::Until in recur_field_flavours` — test gap: pin at lowest layer
- (c) `crates/taskboard-ui-slint/src/presentation.rs:2180:13: delete match arm RecurBoundKind::Count in recur_field_flavours` — test gap: pin at lowest layer

**recur_field_hint**
- (a) `crates/taskboard-ui-slint/src/presentation.rs:2191:5: replace recur_field_hint -> String with String::new()` — display text; accepted (AGENTS §5)
- (a) `crates/taskboard-ui-slint/src/presentation.rs:2191:5: replace recur_field_hint -> String with "xyzzy".into()` — display text; accepted (AGENTS §5)

**weekday_of_slot**
- (c) `crates/taskboard-ui-slint/src/presentation.rs:2215:9: delete match arm 2 in weekday_of_slot` — test gap: pin at lowest layer
- (c) `crates/taskboard-ui-slint/src/presentation.rs:2216:9: delete match arm 3 in weekday_of_slot` — test gap: pin at lowest layer
- (c) `crates/taskboard-ui-slint/src/presentation.rs:2218:9: delete match arm 5 in weekday_of_slot` — test gap: pin at lowest layer

**recur_badge_label**
- (c) `crates/taskboard-ui-slint/src/presentation.rs:2238:66: replace <= with > in recur_badge_label` — test gap: pin at lowest layer

**timer_rows**
- (c) `crates/taskboard-ui-slint/src/presentation.rs:2732:38: replace > with == in timer_rows` — test gap: pin at lowest layer
- (c) `crates/taskboard-ui-slint/src/presentation.rs:2732:38: replace > with >= in timer_rows` — test gap: pin at lowest layer

**timer_chip**
- (c) `crates/taskboard-ui-slint/src/presentation.rs:2775:42: replace < with <= in timer_chip` — test gap: pin at lowest layer
- (c) `crates/taskboard-ui-slint/src/presentation.rs:2775:42: replace < with == in timer_chip` — test gap: pin at lowest layer

**parse_rule_when**
- (c) `crates/taskboard-ui-slint/src/presentation.rs:2894:34: replace > with >= in parse_rule_when` — test gap: pin at lowest layer

**disabled_menu_notice_phrase**
- (a) `crates/taskboard-ui-slint/src/presentation.rs:2937:5: replace disabled_menu_notice_phrase -> String with String::new()` — display text; accepted (AGENTS §5)
- (a) `crates/taskboard-ui-slint/src/presentation.rs:2937:5: replace disabled_menu_notice_phrase -> String with "xyzzy".into()` — display text; accepted (AGENTS §5)

**review_card_body**
- (a) `crates/taskboard-ui-slint/src/presentation.rs:3303:43: replace == with != in review_card_body` — display text; accepted (AGENTS §5)

**walk_entry_intro**
- (a) `crates/taskboard-ui-slint/src/presentation.rs:3389:5: replace walk_entry_intro -> &'static str with ""` — display text; accepted (AGENTS §5)
- (a) `crates/taskboard-ui-slint/src/presentation.rs:3389:5: replace walk_entry_intro -> &'static str with "xyzzy"` — display text; accepted (AGENTS §5)

**walk_stage_position**
- (a) `crates/taskboard-ui-slint/src/presentation.rs:3407:42: replace == with != in walk_stage_position` — display text; accepted (AGENTS §5)
- (a) `crates/taskboard-ui-slint/src/presentation.rs:3409:9: replace + with * in walk_stage_position` — display text; accepted (AGENTS §5)

**walk_summary_lines**
- (a) `crates/taskboard-ui-slint/src/presentation.rs:3418:5: replace walk_summary_lines -> Vec<String> with vec![]` — display text; accepted (AGENTS §5)
- (a) `crates/taskboard-ui-slint/src/presentation.rs:3418:5: replace walk_summary_lines -> Vec<String> with vec![String::new()]` — display text; accepted (AGENTS §5)
- (a) `crates/taskboard-ui-slint/src/presentation.rs:3418:5: replace walk_summary_lines -> Vec<String> with vec!["xyzzy".into()]` — display text; accepted (AGENTS §5)

**walk_prev_label**
- (a) `crates/taskboard-ui-slint/src/presentation.rs:3451:5: replace walk_prev_label -> &'static str with ""` — display text; accepted (AGENTS §5)
- (a) `crates/taskboard-ui-slint/src/presentation.rs:3451:5: replace walk_prev_label -> &'static str with "xyzzy"` — display text; accepted (AGENTS §5)

**walk_next_label**
- (a) `crates/taskboard-ui-slint/src/presentation.rs:3456:5: replace walk_next_label -> &'static str with "xyzzy"` — display text; accepted (AGENTS §5)

**walk_plan_label**
- (a) `crates/taskboard-ui-slint/src/presentation.rs:3461:5: replace walk_plan_label -> &'static str with ""` — display text; accepted (AGENTS §5)
- (a) `crates/taskboard-ui-slint/src/presentation.rs:3461:5: replace walk_plan_label -> &'static str with "xyzzy"` — display text; accepted (AGENTS §5)

**walk_complete_label**
- (a) `crates/taskboard-ui-slint/src/presentation.rs:3466:5: replace walk_complete_label -> &'static str with ""` — display text; accepted (AGENTS §5)
- (a) `crates/taskboard-ui-slint/src/presentation.rs:3466:5: replace walk_complete_label -> &'static str with "xyzzy"` — display text; accepted (AGENTS §5)

**review_window**
- (c) `crates/taskboard-ui-slint/src/presentation.rs:3569:36: replace + with * in review_window` — test gap: pin at lowest layer
- (c) `crates/taskboard-ui-slint/src/presentation.rs:3569:68: replace + with * in review_window` — test gap: pin at lowest layer
- (a) `crates/taskboard-ui-slint/src/presentation.rs:3571:38: replace > with < in review_window` — display text; accepted (AGENTS §5)
- (a) `crates/taskboard-ui-slint/src/presentation.rs:3571:38: replace > with == in review_window` — display text; accepted (AGENTS §5)
- (a) `crates/taskboard-ui-slint/src/presentation.rs:3571:38: replace > with >= in review_window` — display text; accepted (AGENTS §5)
- (a) `crates/taskboard-ui-slint/src/presentation.rs:3571:42: replace || with && in review_window` — display text; accepted (AGENTS §5)
- (c) `crates/taskboard-ui-slint/src/presentation.rs:3571:73: replace > with < in review_window` — test gap: pin at lowest layer
- (c) `crates/taskboard-ui-slint/src/presentation.rs:3571:73: replace > with == in review_window` — test gap: pin at lowest layer
- (c) `crates/taskboard-ui-slint/src/presentation.rs:3571:73: replace > with >= in review_window` — test gap: pin at lowest layer

**Direction::of**
- (c) `crates/taskboard-ui-slint/src/presentation.rs:387:18: replace < with <= in Direction::of` — test gap: pin at lowest layer

**due_phrase**
- (a) `crates/taskboard-ui-slint/src/presentation.rs:443:14: replace < with <= in due_phrase` — display text; accepted (AGENTS §5)

**connector_row_status**
- (c) `crates/taskboard-ui-slint/src/presentation.rs:6572:30: replace > with >= in connector_row_status` — test gap: pin at lowest layer

**hex_to_hsl**
- (c) `crates/taskboard-ui-slint/src/presentation.rs:690:18: replace > with >= in hex_to_hsl` — test gap: pin at lowest layer

**hsl_to_hex**
- (c) `crates/taskboard-ui-slint/src/presentation.rs:723:18: replace < with <= in hsl_to_hex` — test gap: pin at lowest layer
- (c) `crates/taskboard-ui-slint/src/presentation.rs:732:14: replace < with <= in hsl_to_hex` — test gap: pin at lowest layer
- (c) `crates/taskboard-ui-slint/src/presentation.rs:735:14: replace > with >= in hsl_to_hex` — test gap: pin at lowest layer
- (c) `crates/taskboard-ui-slint/src/presentation.rs:738:14: replace < with <= in hsl_to_hex` — test gap: pin at lowest layer
- (c) `crates/taskboard-ui-slint/src/presentation.rs:740:21: replace < with <= in hsl_to_hex` — test gap: pin at lowest layer
- (c) `crates/taskboard-ui-slint/src/presentation.rs:742:21: replace < with <= in hsl_to_hex` — test gap: pin at lowest layer

**habit_rows**
- (c) `crates/taskboard-ui-slint/src/presentation.rs:8209:55: replace && with || in habit_rows` — test gap: pin at lowest layer

**habit_target_phrase**
- (a) `crates/taskboard-ui-slint/src/presentation.rs:8258:5: replace habit_target_phrase -> String with String::new()` — display text; accepted (AGENTS §5)
- (a) `crates/taskboard-ui-slint/src/presentation.rs:8258:5: replace habit_target_phrase -> String with "xyzzy".into()` — display text; accepted (AGENTS §5)

**habit_quota_error_hint**
- (a) `crates/taskboard-ui-slint/src/presentation.rs:8347:5: replace habit_quota_error_hint -> &'static str with "xyzzy"` — display text; accepted (AGENTS §5)

**habit_history_month**
- (c) `crates/taskboard-ui-slint/src/presentation.rs:8670:26: replace < with <= in habit_history_month` — test gap: pin at lowest layer
- (c) `crates/taskboard-ui-slint/src/presentation.rs:8670:26: replace < with == in habit_history_month` — test gap: pin at lowest layer
- (c) `crates/taskboard-ui-slint/src/presentation.rs:8670:26: replace < with > in habit_history_month` — test gap: pin at lowest layer
- (c) `crates/taskboard-ui-slint/src/presentation.rs:8671:27: replace >= with < in habit_history_month` — test gap: pin at lowest layer

**habit_month_label**
- (a) `crates/taskboard-ui-slint/src/presentation.rs:8792:9: delete match arm 1 in habit_month_label` — display text; accepted (AGENTS §5)
- (a) `crates/taskboard-ui-slint/src/presentation.rs:8793:9: delete match arm 2 in habit_month_label` — display text; accepted (AGENTS §5)
- (a) `crates/taskboard-ui-slint/src/presentation.rs:8794:9: delete match arm 3 in habit_month_label` — display text; accepted (AGENTS §5)
- (a) `crates/taskboard-ui-slint/src/presentation.rs:8795:9: delete match arm 4 in habit_month_label` — display text; accepted (AGENTS §5)
- (a) `crates/taskboard-ui-slint/src/presentation.rs:8796:9: delete match arm 5 in habit_month_label` — display text; accepted (AGENTS §5)
- (a) `crates/taskboard-ui-slint/src/presentation.rs:8797:9: delete match arm 6 in habit_month_label` — display text; accepted (AGENTS §5)
- (a) `crates/taskboard-ui-slint/src/presentation.rs:8798:9: delete match arm 7 in habit_month_label` — display text; accepted (AGENTS §5)
- (a) `crates/taskboard-ui-slint/src/presentation.rs:8799:9: delete match arm 8 in habit_month_label` — display text; accepted (AGENTS §5)
- (a) `crates/taskboard-ui-slint/src/presentation.rs:8800:9: delete match arm 9 in habit_month_label` — display text; accepted (AGENTS §5)
- (a) `crates/taskboard-ui-slint/src/presentation.rs:8801:9: delete match arm 10 in habit_month_label` — display text; accepted (AGENTS §5)
- (a) `crates/taskboard-ui-slint/src/presentation.rs:8802:9: delete match arm 11 in habit_month_label` — display text; accepted (AGENTS §5)

**habit_nudge_anchor_phrase**
- (a) `crates/taskboard-ui-slint/src/presentation.rs:8813:5: replace habit_nudge_anchor_phrase -> String with String::new()` — display text; accepted (AGENTS §5)
- (a) `crates/taskboard-ui-slint/src/presentation.rs:8813:5: replace habit_nudge_anchor_phrase -> String with "xyzzy".into()` — display text; accepted (AGENTS §5)

**habit_month_flipped**
- (c) `crates/taskboard-ui-slint/src/presentation.rs:8826:14: replace < with <= in habit_month_flipped` — test gap: pin at lowest layer

**relative_luminance**
- (c) `crates/taskboard-ui-slint/src/presentation.rs:902:15: replace / with % in relative_luminance` — test gap: pin at lowest layer

### `taskboard-ui-slint/src/resolver.rs` — 4 survivors (a 0 / b 0 / c 4 / d 0), issue #1600

**KeymapResolver**
- (c) `crates/taskboard-ui-slint/src/resolver.rs:110:9: replace KeymapResolver::reset with ()` — test gap: pin at lowest layer

**KeymapResolver::feed**
- (c) `crates/taskboard-ui-slint/src/resolver.rs:81:12: delete ! in KeymapResolver::feed` — test gap: pin at lowest layer
- (c) `crates/taskboard-ui-slint/src/resolver.rs:85:21: delete field shift from struct Stroke expression in KeymapResolver::feed` — test gap: pin at lowest layer
- (c) `crates/taskboard-ui-slint/src/resolver.rs:88:27: replace != with == in KeymapResolver::feed` — test gap: pin at lowest layer

### `taskboard-domain/src/command.rs` — 60 survivors (a 0 / b 3 / c 57 / d 0), issue #1601

**plan_day_rolls**
- (c) `crates/taskboard-domain/src/command.rs:1100:41: replace match guard target > until with true in plan_day_rolls` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/command.rs:1100:48: replace > with >= in plan_day_rolls` — test gap: pin at lowest layer
- (b) `crates/taskboard-domain/src/command.rs:1103:37: replace match guard count_done_in_series(app, rule.series) >= n.get() with false in plan_day_rolls` — equivalent/log-only; accepted with proof
- (b) `crates/taskboard-domain/src/command.rs:1103:37: replace match guard count_done_in_series(app, rule.series) >= n.get() with true in plan_day_rolls` — equivalent/log-only; accepted with proof
- (b) `crates/taskboard-domain/src/command.rs:1103:76: replace >= with < in plan_day_rolls` — equivalent/log-only; accepted with proof

**plan_command**
- (c) `crates/taskboard-domain/src/command.rs:1424:17: replace || with && in plan_command` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/command.rs:1429:17: replace || with && in plan_command` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/command.rs:1430:17: replace || with && in plan_command` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/command.rs:1591:41: replace && with || in plan_command` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/command.rs:1860:25: replace && with || in plan_command` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/command.rs:2037:49: replace && with || in plan_command` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/command.rs:2043:41: replace && with || in plan_command` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/command.rs:2049:37: replace == with != in plan_command` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/command.rs:2049:49: replace && with || in plan_command` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/command.rs:2049:52: delete ! in plan_command` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/command.rs:2109:77: replace == with != in plan_command` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/command.rs:2133:37: replace == with != in plan_command` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/command.rs:2145:37: replace == with != in plan_command` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/command.rs:2151:56: replace == with != in plan_command` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/command.rs:2168:69: replace == with != in plan_command` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/command.rs:2175:17: replace || with && in plan_command` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/command.rs:2189:17: replace || with && in plan_command` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/command.rs:2191:17: replace && with || in plan_command` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/command.rs:2192:17: replace && with || in plan_command` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/command.rs:2193:17: replace && with || in plan_command` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/command.rs:2194:17: replace && with || in plan_command` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/command.rs:2257:49: replace && with || in plan_command` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/command.rs:2263:57: replace != with == in plan_command` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/command.rs:2265:32: replace += with *= in plan_command` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/command.rs:2289:37: replace == with != in plan_command` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/command.rs:2289:49: replace && with || in plan_command` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/command.rs:2289:52: delete ! in plan_command` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/command.rs:2293:57: replace != with == in plan_command` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/command.rs:2295:32: replace += with *= in plan_command` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/command.rs:2865:37: replace != with == in plan_command` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/command.rs:2917:73: replace && with || in plan_command` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/command.rs:3156:41: replace == with != in plan_command` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/command.rs:3197:43: replace != with == in plan_command` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/command.rs:3207:37: replace != with == in plan_command` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/command.rs:3260:45: replace && with || in plan_command` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/command.rs:3399:23: replace < with <= in plan_command` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/command.rs:3449:25: replace - with + in plan_command` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/command.rs:3598:26: replace < with <= in plan_command` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/command.rs:3598:26: replace < with == in plan_command` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/command.rs:3849:45: replace && with || in plan_command` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/command.rs:3849:56: replace == with != in plan_command` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/command.rs:3923:40: replace + with * in plan_command` — test gap: pin at lowest layer

**plan_restore_bulk**
- (c) `crates/taskboard-domain/src/command.rs:4139:25: replace != with == in plan_restore_bulk` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/command.rs:4140:22: replace += with *= in plan_restore_bulk` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/command.rs:4144:17: replace == with != in plan_restore_bulk` — test gap: pin at lowest layer

**mint_capture_stack**
- (c) `crates/taskboard-domain/src/command.rs:4294:38: replace && with || in mint_capture_stack` — test gap: pin at lowest layer

**bind_wipe_forecast**
- (c) `crates/taskboard-domain/src/command.rs:4406:21: replace == with != in bind_wipe_forecast` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/command.rs:4406:30: replace && with || in bind_wipe_forecast` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/command.rs:4406:33: delete ! in bind_wipe_forecast` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/command.rs:4406:44: replace && with || in bind_wipe_forecast` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/command.rs:4406:80: replace != with == in bind_wipe_forecast` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/command.rs:4416:13: delete match arm LocalOp::RenameStack(id) | LocalOp::MoveStack(id) in bind_wipe_forecast` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/command.rs:4417:13: delete match arm LocalOp::UpdateLabel(id) in bind_wipe_forecast` — test gap: pin at lowest layer

**all_task_authors**
- (c) `crates/taskboard-domain/src/command.rs:4424:5: replace all_task_authors -> crate::entities::TaskAuthors with Default::default()` — test gap: pin at lowest layer

**task_reorder_plan**
- (c) `crates/taskboard-domain/src/command.rs:890:33: replace && with || in task_reorder_plan` — test gap: pin at lowest layer

### `taskboard-ui-slint/src/view_state.rs` — 53 survivors (a 0 / b 0 / c 53 / d 0), issue #1602

**ViewState**
- (c) `crates/taskboard-ui-slint/src/view_state.rs:1080:9: replace ViewState::picker_mut -> Option<&mut crate::level_state::PickerState> with None` — test gap: pin at lowest layer
- (c) `crates/taskboard-ui-slint/src/view_state.rs:1398:9: replace ViewState::focused_stack -> Option<StackId> with None` — test gap: pin at lowest layer
- (c) `crates/taskboard-ui-slint/src/view_state.rs:1516:9: replace ViewState::clear_break_rule_cursor with ()` — test gap: pin at lowest layer
- (c) `crates/taskboard-ui-slint/src/view_state.rs:1585:9: replace ViewState::rule_walk_owns_stroke -> bool with false` — test gap: pin at lowest layer
- (c) `crates/taskboard-ui-slint/src/view_state.rs:2078:9: replace ViewState::board_live -> bool with true` — test gap: pin at lowest layer
- (c) `crates/taskboard-ui-slint/src/view_state.rs:2738:9: replace ViewState::reset_selection with ()` — test gap: pin at lowest layer
- (c) `crates/taskboard-ui-slint/src/view_state.rs:3723:9: replace ViewState::walk_tally_note with ()` — test gap: pin at lowest layer

**ViewState::rule_walk_owns_stroke**
- (c) `crates/taskboard-ui-slint/src/view_state.rs:1585:9: delete ! in ViewState::rule_walk_owns_stroke` — test gap: pin at lowest layer

**ViewState::switch_plan_pane**
- (c) `crates/taskboard-ui-slint/src/view_state.rs:1853:72: replace + with - in ViewState::switch_plan_pane` — test gap: pin at lowest layer

**ViewState::repair_restored_root**
- (c) `crates/taskboard-ui-slint/src/view_state.rs:1887:20: delete ! in ViewState::repair_restored_root` — test gap: pin at lowest layer

**ViewState::step_view**
- (c) `crates/taskboard-ui-slint/src/view_state.rs:1941:33: replace > with >= in ViewState::step_view` — test gap: pin at lowest layer

**ViewState::step_focus**
- (c) `crates/taskboard-ui-slint/src/view_state.rs:2223:34: replace > with >= in ViewState::step_focus` — test gap: pin at lowest layer

**ViewState::today_domain**
- (c) `crates/taskboard-ui-slint/src/view_state.rs:2447:17: replace && with || in ViewState::today_domain` — test gap: pin at lowest layer
- (c) `crates/taskboard-ui-slint/src/view_state.rs:2451:80: replace == with != in ViewState::today_domain` — test gap: pin at lowest layer

**ViewState::follow_board**
- (c) `crates/taskboard-ui-slint/src/view_state.rs:2528:32: replace != with == in ViewState::follow_board` — test gap: pin at lowest layer

**ViewState::step_stack**
- (c) `crates/taskboard-ui-slint/src/view_state.rs:2578:30: replace > with >= in ViewState::step_stack` — test gap: pin at lowest layer

**ViewState::selection_toggle**
- (c) `crates/taskboard-ui-slint/src/view_state.rs:2660:45: replace == with != in ViewState::selection_toggle` — test gap: pin at lowest layer

**ViewState::extend_selection_walk**
- (c) `crates/taskboard-ui-slint/src/view_state.rs:2723:45: replace + with - in ViewState::extend_selection_walk` — test gap: pin at lowest layer

**ViewState::resize_focused_stack**
- (c) `crates/taskboard-ui-slint/src/view_state.rs:3075:44: replace / with * in ViewState::resize_focused_stack` — test gap: pin at lowest layer

**ViewState::commit_edit**
- (c) `crates/taskboard-ui-slint/src/view_state.rs:3170:44: replace match guard !title.is_empty() with true in ViewState::commit_edit` — test gap: pin at lowest layer
- (c) `crates/taskboard-ui-slint/src/view_state.rs:3194:34: replace match guard !title.is_empty() with true in ViewState::commit_edit` — test gap: pin at lowest layer
- (c) `crates/taskboard-ui-slint/src/view_state.rs:3211:44: replace match guard !title.is_empty() with true in ViewState::commit_edit` — test gap: pin at lowest layer
- (c) `crates/taskboard-ui-slint/src/view_state.rs:3220:44: replace match guard !title.is_empty() with true in ViewState::commit_edit` — test gap: pin at lowest layer

**ViewState::begin_capture**
- (c) `crates/taskboard-ui-slint/src/view_state.rs:3301:47: replace == with != in ViewState::begin_capture` — test gap: pin at lowest layer

**ViewState::focus_mode_cursor**
- (c) `crates/taskboard-ui-slint/src/view_state.rs:3363:24: replace > with >= in ViewState::focus_mode_cursor` — test gap: pin at lowest layer

**ViewState::labels_mount_open**
- (c) `crates/taskboard-ui-slint/src/view_state.rs:3507:65: replace == with != in ViewState::labels_mount_open` — test gap: pin at lowest layer

**ViewState::back_review_walk**
- (c) `crates/taskboard-ui-slint/src/view_state.rs:3671:40: replace > with >= in ViewState::back_review_walk` — test gap: pin at lowest layer
- (c) `crates/taskboard-ui-slint/src/view_state.rs:3673:38: replace > with < in ViewState::back_review_walk` — test gap: pin at lowest layer
- (c) `crates/taskboard-ui-slint/src/view_state.rs:3673:38: replace > with == in ViewState::back_review_walk` — test gap: pin at lowest layer
- (c) `crates/taskboard-ui-slint/src/view_state.rs:3673:38: replace > with >= in ViewState::back_review_walk` — test gap: pin at lowest layer

**ViewState::walk_tally_note**
- (c) `crates/taskboard-ui-slint/src/view_state.rs:3727:49: replace += with *= in ViewState::walk_tally_note` — test gap: pin at lowest layer
- (c) `crates/taskboard-ui-slint/src/view_state.rs:3728:49: replace += with *= in ViewState::walk_tally_note` — test gap: pin at lowest layer
- (c) `crates/taskboard-ui-slint/src/view_state.rs:3729:47: replace += with *= in ViewState::walk_tally_note` — test gap: pin at lowest layer

**ViewState::drag_gap**
- (c) `crates/taskboard-ui-slint/src/view_state.rs:4275:20: replace == with != in ViewState::drag_gap` — test gap: pin at lowest layer

**ViewState::confirm_drag_move**
- (c) `crates/taskboard-ui-slint/src/view_state.rs:4309:66: replace && with || in ViewState::confirm_drag_move` — test gap: pin at lowest layer

**ViewState::settle_foreign**
- (c) `crates/taskboard-ui-slint/src/view_state.rs:4362:47: replace == with != in ViewState::settle_foreign` — test gap: pin at lowest layer

**ViewState::settle_board_reconcile_preview**
- (c) `crates/taskboard-ui-slint/src/view_state.rs:4821:27: replace || with && in ViewState::settle_board_reconcile_preview` — test gap: pin at lowest layer

**ViewState::reconcile**
- (c) `crates/taskboard-ui-slint/src/view_state.rs:5007:12: delete ! in ViewState::reconcile` — test gap: pin at lowest layer
- (c) `crates/taskboard-ui-slint/src/view_state.rs:5010:29: replace || with && in ViewState::reconcile` — test gap: pin at lowest layer
- (c) `crates/taskboard-ui-slint/src/view_state.rs:5041:28: replace == with != in ViewState::reconcile` — test gap: pin at lowest layer
- (c) `crates/taskboard-ui-slint/src/view_state.rs:5083:34: replace match guard state.boards.values().all(|b| b.deleted) with false in ViewState::reconcile` — test gap: pin at lowest layer
- (c) `crates/taskboard-ui-slint/src/view_state.rs:5098:44: replace match guard self.board != Some(board) with false in ViewState::reconcile` — test gap: pin at lowest layer
- (c) `crates/taskboard-ui-slint/src/view_state.rs:5120:64: replace match guard self.board != Some(board) with false in ViewState::reconcile` — test gap: pin at lowest layer
- (c) `crates/taskboard-ui-slint/src/view_state.rs:5127:20: replace match guard self.board != Some(board) || !Self::board_live(state, board) with false in ViewState::reconcile` — test gap: pin at lowest layer
- (c) `crates/taskboard-ui-slint/src/view_state.rs:5127:46: replace || with && in ViewState::reconcile` — test gap: pin at lowest layer
- (c) `crates/taskboard-ui-slint/src/view_state.rs:5132:20: replace match guard self.board != Some(board) || !Self::board_live(state, board) with false in ViewState::reconcile` — test gap: pin at lowest layer
- (c) `crates/taskboard-ui-slint/src/view_state.rs:5132:46: replace || with && in ViewState::reconcile` — test gap: pin at lowest layer
- (c) `crates/taskboard-ui-slint/src/view_state.rs:5137:20: replace match guard self.board != Some(board) || !Self::board_live(state, board) with false in ViewState::reconcile` — test gap: pin at lowest layer
- (c) `crates/taskboard-ui-slint/src/view_state.rs:5137:46: replace || with && in ViewState::reconcile` — test gap: pin at lowest layer
- (c) `crates/taskboard-ui-slint/src/view_state.rs:5172:21: delete match arm Some(Flow::TrackEntries{task} | Flow::TrackEntryForm{task, ..}) in ViewState::reconcile` — test gap: pin at lowest layer
- (c) `crates/taskboard-ui-slint/src/view_state.rs:5175:21: delete match arm Some(Flow::Labels{subject:LabelOverlaySubject::Task(task),}) in ViewState::reconcile` — test gap: pin at lowest layer
- (c) `crates/taskboard-ui-slint/src/view_state.rs:5178:21: delete match arm Some(Flow::Labels{subject:LabelOverlaySubject::Board(board),}) in ViewState::reconcile` — test gap: pin at lowest layer
- (c) `crates/taskboard-ui-slint/src/view_state.rs:5196:59: replace + with * in ViewState::reconcile` — test gap: pin at lowest layer

### `taskboard-domain/src/pipeline.rs` — 48 survivors (a 0 / b 3 / c 45 / d 0), issue #1603

**apply_sync_report**
- (c) `crates/taskboard-domain/src/pipeline.rs:1100:29: replace += with *= in apply_sync_report` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/pipeline.rs:1111:59: replace && with || in apply_sync_report` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/pipeline.rs:1114:33: replace += with *= in apply_sync_report` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/pipeline.rs:1225:39: replace += with *= in apply_sync_report` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/pipeline.rs:1248:39: replace += with *= in apply_sync_report` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/pipeline.rs:1296:25: replace && with || in apply_sync_report` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/pipeline.rs:1319:35: replace += with *= in apply_sync_report` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/pipeline.rs:563:56: replace == with != in apply_sync_report` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/pipeline.rs:566:41: replace == with != in apply_sync_report` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/pipeline.rs:597:17: replace && with || in apply_sync_report` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/pipeline.rs:620:17: replace || with && in apply_sync_report` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/pipeline.rs:639:31: replace == with != in apply_sync_report` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/pipeline.rs:640:21: replace && with || in apply_sync_report` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/pipeline.rs:640:38: replace == with != in apply_sync_report` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/pipeline.rs:641:21: replace && with || in apply_sync_report` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/pipeline.rs:757:22: replace == with != in apply_sync_report` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/pipeline.rs:758:21: replace && with || in apply_sync_report` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/pipeline.rs:802:21: replace || with && in apply_sync_report` — test gap: pin at lowest layer

**SectionFolds**
- (c) `crates/taskboard-domain/src/pipeline.rs:1584:9: replace SectionFolds<'a>::fold_habit_events with ()` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/pipeline.rs:1601:9: replace SectionFolds<'a>::fold_habit_time_entries with ()` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/pipeline.rs:1641:9: replace SectionFolds<'a>::fold_break_dismissals with ()` — test gap: pin at lowest layer

**log_report_applied**
- (c) `crates/taskboard-domain/src/pipeline.rs:1793:5: replace log_report_applied with ()` — test gap: pin at lowest layer

**apply_files_board_snapshot**
- (c) `crates/taskboard-domain/src/pipeline.rs:1865:5: replace apply_files_board_snapshot -> (AppState, Vec<PersistenceAction>) with (Default::default(), vec![])` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/pipeline.rs:1911:37: replace == with != in apply_files_board_snapshot` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/pipeline.rs:2013:67: replace == with != in apply_files_board_snapshot` — test gap: pin at lowest layer

**keep_task_intent**
- (c) `crates/taskboard-domain/src/pipeline.rs:200:10: replace != with == in keep_task_intent` — test gap: pin at lowest layer

**apply_push_outcomes**
- (c) `crates/taskboard-domain/src/pipeline.rs:2443:44: replace != with == in apply_push_outcomes` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/pipeline.rs:2445:36: delete ! in apply_push_outcomes` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/pipeline.rs:2448:47: replace += with *= in apply_push_outcomes` — test gap: pin at lowest layer

**dead_letters_localdata**
- (c) `crates/taskboard-domain/src/pipeline.rs:2551:9: delete match arm LocalOp::RenameStack(id) | LocalOp::MoveStack(id) in dead_letters_localdata` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/pipeline.rs:2554:9: delete match arm LocalOp::UpdateLabel(id) in dead_letters_localdata` — test gap: pin at lowest layer

**pending_stack_intent**
- (c) `crates/taskboard-domain/src/pipeline.rs:286:40: replace match guard s == stack with true in pending_stack_intent` — test gap: pin at lowest layer

**keep_stack_intent**
- (b) `crates/taskboard-domain/src/pipeline.rs:301:15: replace || with && in keep_stack_intent` — equivalent/log-only; accepted with proof

**pending_board_intent**
- (c) `crates/taskboard-domain/src/pipeline.rs:335:40: replace match guard b == board with true in pending_board_intent` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/pipeline.rs:336:40: replace match guard b == board with false in pending_board_intent` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/pipeline.rs:336:40: replace match guard b == board with true in pending_board_intent` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/pipeline.rs:336:42: replace == with != in pending_board_intent` — test gap: pin at lowest layer

**keep_board_intent**
- (b) `crates/taskboard-domain/src/pipeline.rs:351:15: replace || with && in keep_board_intent` — equivalent/log-only; accepted with proof

**pending_label_intent**
- (c) `crates/taskboard-domain/src/pipeline.rs:388:40: replace match guard l == label with true in pending_label_intent` — test gap: pin at lowest layer

**keep_label_intent**
- (b) `crates/taskboard-domain/src/pipeline.rs:403:15: replace || with && in keep_label_intent` — equivalent/log-only; accepted with proof

**op_task_id**
- (c) `crates/taskboard-domain/src/pipeline.rs:56:5: replace op_task_id -> Option<TaskId> with None` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/pipeline.rs:57:9: delete match arm LocalOp::CreateTask(id) | LocalOp::UpdateTask(id) | LocalOp::MoveTask(id) | LocalOp::DeleteTask(id) in op_task_id` — test gap: pin at lowest layer

**op_stack_id**
- (c) `crates/taskboard-domain/src/pipeline.rs:66:5: replace op_stack_id -> Option<StackId> with None` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/pipeline.rs:67:9: delete match arm LocalOp::CreateStack(id) | LocalOp::RenameStack(id) | LocalOp::MoveStack(id) | LocalOp::DeleteStack(id) in op_stack_id` — test gap: pin at lowest layer

**op_label_id**
- (c) `crates/taskboard-domain/src/pipeline.rs:76:5: replace op_label_id -> Option<LabelId> with None` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/pipeline.rs:77:9: delete match arm LocalOp::CreateLabel(id) | LocalOp::UpdateLabel(id) | LocalOp::DeleteLabel(id) in op_label_id` — test gap: pin at lowest layer

**op_board_id**
- (c) `crates/taskboard-domain/src/pipeline.rs:83:5: replace op_board_id -> Option<BoardId> with None` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/pipeline.rs:84:9: delete match arm LocalOp::UpdateBoard(id) | LocalOp::DeleteBoard(id) in op_board_id` — test gap: pin at lowest layer

### `taskboard-domain/src/undo.rs` — 44 survivors (a 0 / b 0 / c 44 / d 0), issue #1604

**pre_images**
- (c) `crates/taskboard-domain/src/undo.rs:1002:13: delete match arm PersistenceAction::UpsertBoard(entity) in pre_images` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/undo.rs:1046:13: delete match arm PersistenceAction::UpsertHabitEvent(event) in pre_images` — test gap: pin at lowest layer

**watermark_of**
- (c) `crates/taskboard-domain/src/undo.rs:1081:13: delete match arm PersistenceAction::UpsertBoard(board) in watermark_of` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/undo.rs:1099:13: delete match arm PersistenceAction::UpsertHabitEvent(event) in watermark_of` — test gap: pin at lowest layer

**plan_undo**
- (c) `crates/taskboard-domain/src/undo.rs:1250:20: replace match guard restored_labels.contains(label) with true in plan_undo` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/undo.rs:1258:13: delete match arm event_inverse @(StateCommand::TombstoneHabitEvent{..} | StateCommand::RestoreHabitEvent{..}) in plan_undo` — test gap: pin at lowest layer

**synthesize_undo**
- (c) `crates/taskboard-domain/src/undo.rs:1781:54: replace match guard key.habit == habit with true in synthesize_undo` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/undo.rs:1881:33: replace || with && in synthesize_undo` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/undo.rs:1940:39: replace || with && in synthesize_undo` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/undo.rs:2109:33: replace || with && in synthesize_undo` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/undo.rs:2190:33: replace || with && in synthesize_undo` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/undo.rs:2237:21: delete match arm PreImage::Habit{id, before:Some(_), ..} in synthesize_undo` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/undo.rs:2258:41: replace != with == in synthesize_undo` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/undo.rs:2264:21: delete match arm PreImage::Label{id, before:Some(_), ..} in synthesize_undo` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/undo.rs:2279:49: replace != with == in synthesize_undo` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/undo.rs:2282:49: replace != with == in synthesize_undo` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/undo.rs:2804:17: delete match arm StateCommand::SkipHabit{..} in synthesize_undo` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/undo.rs:2896:62: replace != with == in synthesize_undo` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/undo.rs:2960:22: replace match guard *image_key == key with false in synthesize_undo` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/undo.rs:2960:22: replace match guard *image_key == key with true in synthesize_undo` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/undo.rs:2960:33: replace == with != in synthesize_undo` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/undo.rs:2980:62: replace != with == in synthesize_undo` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/undo.rs:3004:22: replace match guard *image_id == id with false in synthesize_undo` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/undo.rs:3004:22: replace match guard *image_id == id with true in synthesize_undo` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/undo.rs:3004:32: replace == with != in synthesize_undo` — test gap: pin at lowest layer

**journaled_habit_event_images**
- (c) `crates/taskboard-domain/src/undo.rs:281:63: replace match guard event.habit == *habit with true in journaled_habit_event_images` — test gap: pin at lowest layer

**check_label_clock**
- (c) `crates/taskboard-domain/src/undo.rs:3073:5: replace check_label_clock -> Result<(), CommandError> with Ok(())` — test gap: pin at lowest layer

**WalkMirror::seed**
- (c) `crates/taskboard-domain/src/undo.rs:3183:13: delete field boards from struct crate::persistence::PersistedState expression in WalkMirror::seed` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/undo.rs:3186:13: delete field labels from struct crate::persistence::PersistedState expression in WalkMirror::seed` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/undo.rs:3187:13: delete field reminders from struct crate::persistence::PersistedState expression in WalkMirror::seed` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/undo.rs:3188:13: delete field tracking from struct crate::persistence::PersistedState expression in WalkMirror::seed` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/undo.rs:3189:13: delete field habits from struct crate::persistence::PersistedState expression in WalkMirror::seed` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/undo.rs:3190:13: delete field reflection from struct crate::persistence::PersistedState expression in WalkMirror::seed` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/undo.rs:3191:13: delete field roaming from struct crate::persistence::PersistedState expression in WalkMirror::seed` — test gap: pin at lowest layer

**WalkMirror**
- (c) `crates/taskboard-domain/src/undo.rs:3217:9: replace WalkMirror::outbox -> Vec<PendingOp> with vec![]` — test gap: pin at lowest layer

**walk_budget**
- (c) `crates/taskboard-domain/src/undo.rs:3230:27: replace + with * in walk_budget` — test gap: pin at lowest layer

**plan_redo_to**
- (c) `crates/taskboard-domain/src/undo.rs:3374:15: replace += with *= in plan_redo_to` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/undo.rs:3375:18: replace > with == in plan_redo_to` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/undo.rs:3375:18: replace > with >= in plan_redo_to` — test gap: pin at lowest layer

**journaled_time_entry_pre_image**
- (c) `crates/taskboard-domain/src/undo.rs:394:18: replace match guard pre_id == id with true in journaled_time_entry_pre_image` — test gap: pin at lowest layer

**habit_event_snapshots**
- (c) `crates/taskboard-domain/src/undo.rs:442:14: replace match guard *image_habit == habit with true in habit_event_snapshots` — test gap: pin at lowest layer

**habit_event_row_guard**
- (c) `crates/taskboard-domain/src/undo.rs:503:5: replace habit_event_row_guard -> Result<(), CommandError> with Ok(())` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/undo.rs:505:9: delete match arm Some(EntityStamps::HabitEvent(row)) in habit_event_row_guard` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/undo.rs:513:35: replace != with == in habit_event_row_guard` — test gap: pin at lowest layer

### `taskboard-domain/src/reconcile.rs` — 25 survivors (a 0 / b 0 / c 25 / d 0), issue #1605

**plan_reconcile**
- (c) `crates/taskboard-domain/src/reconcile.rs:103:33: replace && with || in plan_reconcile` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/reconcile.rs:110:9: replace || with && in plan_reconcile` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/reconcile.rs:204:47: delete ! in plan_reconcile` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/reconcile.rs:204:61: delete ! in plan_reconcile` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/reconcile.rs:206:52: replace == with != in plan_reconcile` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/reconcile.rs:240:13: delete match arm LocalOp::CreateLabel(id) in plan_reconcile` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/reconcile.rs:241:13: delete match arm LocalOp::CreateTask(id) in plan_reconcile` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/reconcile.rs:96:38: replace && with || in plan_reconcile` — test gap: pin at lowest layer

**task_bound_ids**
- (c) `crates/taskboard-domain/src/reconcile.rs:272:5: replace task_bound_ids -> Vec<TaskId> with vec![]` — test gap: pin at lowest layer

**merge_stack_pair**
- (c) `crates/taskboard-domain/src/reconcile.rs:291:28: replace >= with < in merge_stack_pair` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/reconcile.rs:296:31: replace >= with < in merge_stack_pair` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/reconcile.rs:301:32: replace || with && in merge_stack_pair` — test gap: pin at lowest layer

**merge_label_pair**
- (c) `crates/taskboard-domain/src/reconcile.rs:363:32: replace || with && in merge_label_pair` — test gap: pin at lowest layer

**merge_task_pair**
- (c) `crates/taskboard-domain/src/reconcile.rs:393:43: replace > with < in merge_task_pair` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/reconcile.rs:393:43: replace > with == in merge_task_pair` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/reconcile.rs:393:43: replace > with >= in merge_task_pair` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/reconcile.rs:404:32: replace >= with < in merge_task_pair` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/reconcile.rs:409:36: replace >= with < in merge_task_pair` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/reconcile.rs:414:26: replace >= with < in merge_task_pair` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/reconcile.rs:445:38: replace >= with < in merge_task_pair` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/reconcile.rs:450:32: replace >= with < in merge_task_pair` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/reconcile.rs:455:28: replace >= with < in merge_task_pair` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/reconcile.rs:460:26: replace >= with < in merge_task_pair` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/reconcile.rs:465:34: replace >= with < in merge_task_pair` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/reconcile.rs:470:32: replace || with && in merge_task_pair` — test gap: pin at lowest layer

### `taskboard-domain/src/appdata.rs` — 24 survivors (a 0 / b 0 / c 24 / d 0), issue #1606

**HabitRecord**
- (c) `crates/taskboard-domain/src/appdata.rs:1058:9: replace HabitRecord::by -> Option<crate::ids::AuthorId> with None` — test gap: pin at lowest layer

**BreakRuleEntry**
- (c) `crates/taskboard-domain/src/appdata.rs:1533:9: replace BreakRuleEntry::by -> Option<crate::ids::AuthorId> with None` — test gap: pin at lowest layer

**union_rules_entry**
- (c) `crates/taskboard-domain/src/appdata.rs:1880:45: replace match guard bc >= oc with false in union_rules_entry` — test gap: pin at lowest layer

**union_habits**
- (c) `crates/taskboard-domain/src/appdata.rs:1972:45: replace match guard bc > oc with false in union_habits` — test gap: pin at lowest layer

**union_habit_log**
- (c) `crates/taskboard-domain/src/appdata.rs:1999:48: replace > with >= in union_habit_log` — test gap: pin at lowest layer

**union_habit_events**
- (c) `crates/taskboard-domain/src/appdata.rs:2042:37: replace > with >= in union_habit_events` — test gap: pin at lowest layer

**rows_equal_ignoring_deleted**
- (c) `crates/taskboard-domain/src/appdata.rs:2065:5: replace rows_equal_ignoring_deleted -> bool with true` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/appdata.rs:2081:23: replace && with || in rows_equal_ignoring_deleted` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/appdata.rs:2081:35: replace && with || in rows_equal_ignoring_deleted` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/appdata.rs:2081:47: replace && with || in rows_equal_ignoring_deleted` — test gap: pin at lowest layer

**union_habit_time_entries**
- (c) `crates/taskboard-domain/src/appdata.rs:2095:5: replace union_habit_time_entries with ()` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/appdata.rs:2101:45: replace match guard bc > oc with false in union_habit_time_entries` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/appdata.rs:2101:45: replace match guard bc > oc with true in union_habit_time_entries` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/appdata.rs:2101:48: replace > with < in union_habit_time_entries` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/appdata.rs:2101:48: replace > with == in union_habit_time_entries` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/appdata.rs:2101:48: replace > with >= in union_habit_time_entries` — test gap: pin at lowest layer

**union_break_rules**
- (c) `crates/taskboard-domain/src/appdata.rs:2127:48: replace > with >= in union_break_rules` — test gap: pin at lowest layer

**files_time_entries_for**
- (c) `crates/taskboard-domain/src/appdata.rs:2517:5: replace files_time_entries_for -> BTreeMap<String, TimeEntryRecord> with BTreeMap::new()` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/appdata.rs:2519:24: replace != with == in files_time_entries_for` — test gap: pin at lowest layer

**HabitTimeRecord**
- (c) `crates/taskboard-domain/src/appdata.rs:2630:9: replace HabitTimeRecord::clock -> Option<DateTime<Utc>> with None` — test gap: pin at lowest layer

**habit_time_entries_for**
- (c) `crates/taskboard-domain/src/appdata.rs:2771:28: replace < with <= in habit_time_entries_for` — test gap: pin at lowest layer

**derive_time_entry_tombstones**
- (c) `crates/taskboard-domain/src/appdata.rs:2861:23: replace < with <= in derive_time_entry_tombstones` — test gap: pin at lowest layer

**modeled_key**
- (c) `crates/taskboard-domain/src/appdata.rs:298:5: replace modeled_key -> &'static str with ""` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/appdata.rs:298:5: replace modeled_key -> &'static str with "xyzzy"` — test gap: pin at lowest layer

### `taskboard-domain/src/merge.rs` — 20 survivors (a 0 / b 0 / c 20 / d 0), issue #1607

**fold_habits**
- (c) `crates/taskboard-domain/src/merge.rs:1466:38: replace > with >= in fold_habits` — test gap: pin at lowest layer

**has_unsynced_work**
- (c) `crates/taskboard-domain/src/merge.rs:1735:61: replace > with >= in has_unsynced_work` — test gap: pin at lowest layer

**diff_baseline**
- (c) `crates/taskboard-domain/src/merge.rs:186:33: replace != with == in diff_baseline` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/merge.rs:188:27: replace != with == in diff_baseline` — test gap: pin at lowest layer

**max_ts**
- (c) `crates/taskboard-domain/src/merge.rs:196:10: replace > with >= in max_ts` — test gap: pin at lowest layer

**merge_membership**
- (c) `crates/taskboard-domain/src/merge.rs:216:51: replace > with >= in merge_membership` — test gap: pin at lowest layer

**apply_remote_soft_delete**
- (c) `crates/taskboard-domain/src/merge.rs:2267:23: delete ! in apply_remote_soft_delete` — test gap: pin at lowest layer

**merge_board**
- (c) `crates/taskboard-domain/src/merge.rs:2557:30: replace > with < in merge_board` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/merge.rs:2557:30: replace > with == in merge_board` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/merge.rs:2557:30: replace > with >= in merge_board` — test gap: pin at lowest layer

**tombstone_stack**
- (c) `crates/taskboard-domain/src/merge.rs:2706:20: replace > with < in tombstone_stack` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/merge.rs:2706:20: replace > with == in tombstone_stack` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/merge.rs:2706:20: replace > with >= in tombstone_stack` — test gap: pin at lowest layer

**tombstone_label**
- (c) `crates/taskboard-domain/src/merge.rs:2731:20: replace > with < in tombstone_label` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/merge.rs:2731:20: replace > with == in tombstone_label` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/merge.rs:2731:20: replace > with >= in tombstone_label` — test gap: pin at lowest layer

**apply_label_events**
- (c) `crates/taskboard-domain/src/merge.rs:439:21: replace += with *= in apply_label_events` — test gap: pin at lowest layer

**copy_local_field**
- (c) `crates/taskboard-domain/src/merge.rs:768:5: replace copy_local_field with ()` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/merge.rs:774:9: delete match arm "importance" in copy_local_field` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/merge.rs:779:9: delete match arm "urgency" in copy_local_field` — test gap: pin at lowest layer

### `taskboard-domain/src/reminders.rs` — 18 survivors (a 0 / b 1 / c 17 / d 0), issue #1608

**stale_deliveries**
- (c) `crates/taskboard-domain/src/reminders.rs:1027:66: replace != with == in stale_deliveries` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/reminders.rs:1046:21: delete ! in stale_deliveries` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/reminders.rs:1059:35: replace != with == in stale_deliveries` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/reminders.rs:1069:16: delete ! in stale_deliveries` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/reminders.rs:1084:34: replace < with <= in stale_deliveries` — test gap: pin at lowest layer

**tracker_eligible**
- (c) `crates/taskboard-domain/src/reminders.rs:1439:25: replace || with && in tracker_eligible` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/reminders.rs:1448:53: replace >= with < in tracker_eligible` — test gap: pin at lowest layer

**next_due_instant**
- (c) `crates/taskboard-domain/src/reminders.rs:1638:22: replace > with >= in next_due_instant` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/reminders.rs:1638:68: replace < with <= in next_due_instant` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/reminders.rs:1685:17: replace && with || in next_due_instant` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/reminders.rs:1699:17: replace && with || in next_due_instant` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/reminders.rs:1712:38: replace && with || in next_due_instant` — test gap: pin at lowest layer

**AtInstant**
- (c) `crates/taskboard-domain/src/reminders.rs:228:9: replace AtInstant::text_form -> String with String::new()` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/reminders.rs:228:9: replace AtInstant::text_form -> String with "xyzzy".into()` — test gap: pin at lowest layer

**ReminderKind**
- (c) `crates/taskboard-domain/src/reminders.rs:286:9: replace ReminderKind::is_due_offset -> bool with false` — test gap: pin at lowest layer

**ReminderOffset**
- (b) `crates/taskboard-domain/src/reminders.rs:65:9: replace ReminderOffset::at_due -> Self with Default::default()` — equivalent/log-only; accepted with proof

**remove_break_rule**
- (c) `crates/taskboard-domain/src/reminders.rs:943:52: replace != with == in remove_break_rule` — test gap: pin at lowest layer

**delivery_prune_age**
- (c) `crates/taskboard-domain/src/reminders.rs:987:5: replace delivery_prune_age -> chrono::TimeDelta with Default::default()` — test gap: pin at lowest layer

### `taskboard-domain/src/recur.rs` — 14 survivors (a 2 / b 0 / c 12 / d 0), issue #1609

**nth_token**
- (a) `crates/taskboard-domain/src/recur.rs:104:9: delete match arm 1 in nth_token` — display text; accepted (AGENTS §5)
- (a) `crates/taskboard-domain/src/recur.rs:106:9: delete match arm 3 in nth_token` — display text; accepted (AGENTS §5)

**prev_on_or_before**
- (c) `crates/taskboard-domain/src/recur.rs:1056:14: replace < with <= in prev_on_or_before` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/recur.rs:1056:14: replace < with == in prev_on_or_before` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/recur.rs:1075:34: replace < with <= in prev_on_or_before` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/recur.rs:1075:34: replace < with == in prev_on_or_before` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/recur.rs:1079:43: replace - with + in prev_on_or_before` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/recur.rs:1107:27: replace < with <= in prev_on_or_before` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/recur.rs:1107:27: replace < with == in prev_on_or_before` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/recur.rs:1129:27: replace < with <= in prev_on_or_before` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/recur.rs:1129:27: replace < with == in prev_on_or_before` — test gap: pin at lowest layer

**schedule**
- (c) `crates/taskboard-domain/src/recur.rs:1190:13: replace > with == in schedule` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/recur.rs:1190:13: replace > with >= in schedule` — test gap: pin at lowest layer

**last_day_of**
- (c) `crates/taskboard-domain/src/recur.rs:874:38: replace + with * in last_day_of` — test gap: pin at lowest layer

### `taskboard-domain/src/habit.rs` — 13 survivors (a 0 / b 0 / c 12 / d 1), issue #1610

**AdherenceRatio::mint**
- (c) `crates/taskboard-domain/src/habit.rs:1286:16: replace <= with > in AdherenceRatio::mint` — test gap: pin at lowest layer

**AdherenceRatio**
- (c) `crates/taskboard-domain/src/habit.rs:1286:9: replace AdherenceRatio::mint -> Option<Self> with None` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/habit.rs:1307:9: replace AdherenceRatio::is_empty -> bool with true` — test gap: pin at lowest layer

**per_period_totals**
- (d) `crates/taskboard-domain/src/habit.rs:1500:5: replace per_period_totals -> BTreeMap<WindowStart, u32> with BTreeMap::new()` — dead test bridge: delete (finding)

**WeekdaySet**
- (c) `crates/taskboard-domain/src/habit.rs:199:9: replace WeekdaySet::days -> impl Iterator<Item = chrono::Weekday> with ::std::iter::empty()` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/habit.rs:215:9: replace WeekdaySet::bits -> u8 with 0` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/habit.rs:215:9: replace WeekdaySet::bits -> u8 with 1` — test gap: pin at lowest layer

**WeekdaySet::days**
- (c) `crates/taskboard-domain/src/habit.rs:209:50: replace & with ^ in WeekdaySet::days` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/habit.rs:209:50: replace & with | in WeekdaySet::days` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/habit.rs:209:55: replace << with >> in WeekdaySet::days` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/habit.rs:209:63: replace != with == in WeekdaySet::days` — test gap: pin at lowest layer

**nudge_day**
- (c) `crates/taskboard-domain/src/habit.rs:3269:61: replace match guard wd != chrono::Weekday::Mon with true in nudge_day` — test gap: pin at lowest layer

**attribute_window**
- (c) `crates/taskboard-domain/src/habit.rs:895:23: replace < with <= in attribute_window` — test gap: pin at lowest layer

### `taskboard-state/src/actor.rs` — 10 survivors (a 0 / b 0 / c 10 / d 0), issue #1611

**ingest_sync_report**
- (c) `crates/taskboard-state/src/actor.rs:1098:24: replace match guard taskboard_domain::ownership::holder_of( &core.app(), &connector, &snapshot.board.id, ) .is_none() && core.is_retired_deck(&taskboard_domain::RemoteBoardBinding { connector: connector.clone(), board: snapshot.board.id, }) with false in ingest_sync_report` — test gap: pin at lowest layer
- (c) `crates/taskboard-state/src/actor.rs:1197:74: replace + with - in ingest_sync_report` — test gap: pin at lowest layer
- (c) `crates/taskboard-state/src/actor.rs:1297:17: delete field pushes from struct SyncCounters expression in ingest_sync_report` — test gap: pin at lowest layer

**ingest_user_data_report**
- (c) `crates/taskboard-state/src/actor.rs:1385:61: replace + with * in ingest_user_data_report` — test gap: pin at lowest layer

**mark_bound_syncing**
- (c) `crates/taskboard-state/src/actor.rs:1464:5: replace mark_bound_syncing -> bool with false` — test gap: pin at lowest layer
- (c) `crates/taskboard-state/src/actor.rs:1464:5: replace mark_bound_syncing -> bool with true` — test gap: pin at lowest layer

**sync_status_action**
- (c) `crates/taskboard-state/src/actor.rs:1577:9: delete field sidecar from struct SyncStatus expression in sync_status_action` — test gap: pin at lowest layer
- (c) `crates/taskboard-state/src/actor.rs:1578:9: delete field features from struct SyncStatus expression in sync_status_action` — test gap: pin at lowest layer

**run_loop**
- (c) `crates/taskboard-state/src/actor.rs:514:25: delete ! in run_loop` — test gap: pin at lowest layer
- (c) `crates/taskboard-state/src/actor.rs:520:37: replace && with || in run_loop` — test gap: pin at lowest layer

### `taskboard-state/src/core.rs` — 5 survivors (a 0 / b 0 / c 5 / d 0), issue #1611

**EngineCore**
- (c) `crates/taskboard-state/src/core.rs:101:9: replace EngineCore::track_retired_bindings with ()` — test gap: pin at lowest layer
- (c) `crates/taskboard-state/src/core.rs:249:9: replace EngineCore::tracking -> &taskboard_domain::TrackingState with Box::leak(Box::new(Default::default()))` — test gap: pin at lowest layer
- (c) `crates/taskboard-state/src/core.rs:97:9: replace EngineCore::is_retired_deck -> bool with false` — test gap: pin at lowest layer

**EngineCore::track_retired_bindings**
- (c) `crates/taskboard-state/src/core.rs:103:17: delete match arm PersistenceAction::UpsertBoard(row) in EngineCore::track_retired_bindings` — test gap: pin at lowest layer
- (c) `crates/taskboard-state/src/core.rs:104:17: delete match arm PersistenceAction::AdoptMovedBoard(rekey) in EngineCore::track_retired_bindings` — test gap: pin at lowest layer

### `taskboard-domain/src/journal.rs` — 7 survivors (a 0 / b 0 / c 7 / d 0), issue #1612

**command_payload**
- (c) `crates/taskboard-domain/src/journal.rs:562:9: delete match arm StateCommand::UpdateTask{changes, ..} in command_payload` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/journal.rs:568:9: delete match arm StateCommand::RenameStack{new_title, ..} in command_payload` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/journal.rs:569:9: delete match arm StateCommand::UpdateLabel{changes, ..} in command_payload` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/journal.rs:570:9: delete match arm StateCommand::UpdateHabit{changes, ..} in command_payload` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/journal.rs:571:9: delete match arm StateCommand::CreateAdhocAlarm{label, ..} | StateCommand::CreateBreakRule{label, ..} in command_payload` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/journal.rs:573:9: delete match arm StateCommand::UpdateReflection{text, ..} in command_payload` — test gap: pin at lowest layer

**evict_journal_ids**
- (c) `crates/taskboard-domain/src/journal.rs:712:41: replace < with <= in evict_journal_ids` — test gap: pin at lowest layer

### `taskboard-domain/src/entities.rs` — 7 survivors (a 0 / b 0 / c 7 / d 0), issue #1612

**TaskKind**
- (c) `crates/taskboard-domain/src/entities.rs:390:9: replace TaskKind::parse_text_form -> Option<Self> with None` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/entities.rs:390:9: replace TaskKind::parse_text_form -> Option<Self> with Some(Default::default())` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/entities.rs:400:9: replace TaskKind::text_form -> &'static str with ""` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/entities.rs:400:9: replace TaskKind::text_form -> &'static str with "xyzzy"` — test gap: pin at lowest layer

**TaskKind::parse_text_form**
- (c) `crates/taskboard-domain/src/entities.rs:391:13: delete match arm "standard" in TaskKind::parse_text_form` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/entities.rs:392:13: delete match arm "tracker" in TaskKind::parse_text_form` — test gap: pin at lowest layer

**stamp**
- (c) `crates/taskboard-domain/src/entities.rs:683:5: replace stamp with ()` — test gap: pin at lowest layer

### `taskboard-domain/src/tracking_stats.rs` — 6 survivors (a 0 / b 0 / c 6 / d 0), issue #1612

**work_blocks**
- (c) `crates/taskboard-domain/src/tracking_stats.rs:153:89: replace < with <= in work_blocks` — test gap: pin at lowest layer

**WindowSplit::total**
- (c) `crates/taskboard-domain/src/tracking_stats.rs:47:19: replace + with - in WindowSplit::total` — test gap: pin at lowest layer

**WindowSplit**
- (c) `crates/taskboard-domain/src/tracking_stats.rs:47:9: replace WindowSplit::total -> chrono::TimeDelta with Default::default()` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/tracking_stats.rs:53:9: replace WindowSplit::is_empty -> bool with false` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/tracking_stats.rs:53:9: replace WindowSplit::is_empty -> bool with true` — test gap: pin at lowest layer

**WindowSplit::is_empty**
- (c) `crates/taskboard-domain/src/tracking_stats.rs:53:22: replace == with != in WindowSplit::is_empty` — test gap: pin at lowest layer

### `taskboard-domain/src/tracking.rs` — 6 survivors (a 0 / b 0 / c 6 / d 0), issue #1612

**WorkThreshold::parse_text_form**
- (c) `crates/taskboard-domain/src/tracking.rs:360:17: delete match arm Some(b'd') in WorkThreshold::parse_text_form` — test gap: pin at lowest layer

**break_crossing**
- (c) `crates/taskboard-domain/src/tracking.rs:445:36: replace > with >= in break_crossing` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/tracking.rs:454:44: replace && with || in break_crossing` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/tracking.rs:490:33: replace / with % in break_crossing` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/tracking.rs:496:46: replace / with * in break_crossing` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/tracking.rs:500:22: replace + with * in break_crossing` — test gap: pin at lowest layer

### `taskboard-domain/src/persistence.rs` — 6 survivors (a 0 / b 0 / c 6 / d 0), issue #1612

**RepositoryError**
- (c) `crates/taskboard-domain/src/persistence.rs:225:9: replace RepositoryError::corruption_detail -> Option<CorruptionDetail> with None` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/persistence.rs:225:9: replace RepositoryError::corruption_detail -> Option<CorruptionDetail> with Some(Default::default())` — test gap: pin at lowest layer

**apply_actions**
- (c) `crates/taskboard-domain/src/persistence.rs:642:44: replace != with == in apply_actions` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/persistence.rs:793:55: replace != with == in apply_actions` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/persistence.rs:809:55: replace != with == in apply_actions` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/persistence.rs:851:91: replace == with != in apply_actions` — test gap: pin at lowest layer

### `taskboard-domain/src/board_move.rs` — 5 survivors (a 0 / b 0 / c 5 / d 0), issue #1612

**plan_board_adoption**
- (c) `crates/taskboard-domain/src/board_move.rs:112:18: replace != with == in plan_board_adoption` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/board_move.rs:151:31: replace != with == in plan_board_adoption` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/board_move.rs:157:35: replace != with == in plan_board_adoption` — test gap: pin at lowest layer

**rewrite_uuid_text**
- (c) `crates/taskboard-domain/src/board_move.rs:232:32: replace - with + in rewrite_uuid_text` — test gap: pin at lowest layer

**apply_adoption**
- (c) `crates/taskboard-domain/src/board_move.rs:290:37: replace == with != in apply_adoption` — test gap: pin at lowest layer

### `taskboard-domain/src/state.rs` — 4 survivors (a 0 / b 0 / c 4 / d 0), issue #1612

**AppState**
- (c) `crates/taskboard-domain/src/state.rs:601:9: replace AppState::live_ownable_bindings_exist -> bool with false` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/state.rs:601:9: replace AppState::live_ownable_bindings_exist -> bool with true` — test gap: pin at lowest layer

**AppState::live_ownable_bindings_exist**
- (c) `crates/taskboard-domain/src/state.rs:602:13: delete ! in AppState::live_ownable_bindings_exist` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/state.rs:603:17: replace && with || in AppState::live_ownable_bindings_exist` — test gap: pin at lowest layer

### `taskboard-domain/src/calibration.rs` — 4 survivors (a 0 / b 0 / c 4 / d 0), issue #1612

**CalibrationRow**
- (c) `crates/taskboard-domain/src/calibration.rs:66:9: replace CalibrationRow::gap -> Option<chrono::TimeDelta> with None` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/calibration.rs:66:9: replace CalibrationRow::gap -> Option<chrono::TimeDelta> with Some(Default::default())` — test gap: pin at lowest layer

**CalibrationRow::gap**
- (c) `crates/taskboard-domain/src/calibration.rs:67:12: delete ! in CalibrationRow::gap` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/calibration.rs:73:26: replace - with + in CalibrationRow::gap` — test gap: pin at lowest layer

### `taskboard-domain/src/days.rs` — 3 survivors (a 0 / b 0 / c 3 / d 0), issue #1612

**today_sections**
- (c) `crates/taskboard-domain/src/days.rs:349:58: replace && with || in today_sections` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/days.rs:349:63: replace < with <= in today_sections` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/days.rs:358:54: replace < with <= in today_sections` — test gap: pin at lowest layer

### `taskboard-domain/src/remote.rs` — 2 survivors (a 0 / b 0 / c 2 / d 0), issue #1612

**RemoteBoardSnapshot**
- (c) `crates/taskboard-domain/src/remote.rs:144:9: replace RemoteBoardSnapshot::as_deck -> Option<&DeckBoardSnapshot> with None` — test gap: pin at lowest layer
- (c) `crates/taskboard-domain/src/remote.rs:153:9: replace RemoteBoardSnapshot::as_files -> Option<&FilesBoardSnapshot> with None` — test gap: pin at lowest layer

### `taskboard-domain/src/reflection.rs` — 2 survivors (a 0 / b 0 / c 2 / d 0), issue #1612

**import_reflections**
- (c) `crates/taskboard-domain/src/reflection.rs:429:45: replace && with || in import_reflections` — test gap: pin at lowest layer

**window_misses**
- (c) `crates/taskboard-domain/src/reflection.rs:675:78: replace < with <= in window_misses` — test gap: pin at lowest layer

### `taskboard-domain/src/push.rs` — 2 survivors (a 0 / b 0 / c 2 / d 0), issue #1612

**plan_ref_card_groups**
- (c) `crates/taskboard-domain/src/push.rs:859:5: replace plan_ref_card_groups -> Vec<(usize, PushGroup)> with vec![]` — test gap: pin at lowest layer

**plan_ref_stack_groups**
- (c) `crates/taskboard-domain/src/push.rs:876:5: replace plan_ref_stack_groups -> Vec<(usize, PushGroup)> with vec![]` — test gap: pin at lowest layer

### `taskboard-domain/src/habit_event.rs` — 2 survivors (a 0 / b 0 / c 2 / d 0), issue #1612

**window_mark_members**
- (c) `crates/taskboard-domain/src/habit_event.rs:352:5: replace window_mark_members -> Vec<HabitEventId> with vec![]` — test gap: pin at lowest layer

**derived_window_views**
- (c) `crates/taskboard-domain/src/habit_event.rs:418:5: replace derived_window_views -> (BTreeMap<WindowStart, u32>, BTreeMap<WindowStart, bool>) with (BTreeMap::new(), BTreeMap::new())` — test gap: pin at lowest layer

### `taskboard-domain/src/order.rs` — 1 survivors (a 0 / b 0 / c 1 / d 0), issue #1612

**multi_move_commands**
- (c) `crates/taskboard-domain/src/order.rs:123:49: replace == with != in multi_move_commands` — test gap: pin at lowest layer

### `taskboard-app/src/commands/mod.rs` — 2 survivors (a 0 / b 0 / c 2 / d 0), issue #1587/1588

**tasks_line**
- (c) `crates/taskboard-app/src/commands/mod.rs:2640:21: replace |= with &= in tasks_line` — test gap: pin at lowest layer

**CommandError::error_detail**
- (c) `crates/taskboard-app/src/commands/mod.rs:766:21: delete match arm taskboard_domain::CommandError::TargetNotInLine in CommandError::error_detail` — test gap: pin at lowest layer

## Appendix A — proposed `scripts/mutation-accepted.txt` additions

64 lines (57 class-a + 7 class-b), each byte-equal to the cargo-mutants name with its reason and owning issue in the trailing comment. Also delivered verbatim in `accepted-additions.txt`.

```
# --- 2026-11-28 first complete mutation sweep: accepted additions (see .artifacts/reports/2026-11-28-first-complete-mutation-sweep-report.md) ---
#
# Class (a) — unkillable by design: display-text producers. AGENTS.md §5
# forbids asserting user-visible string content, so an exact-string
# mutation of these functions cannot be killed by any conforming test.
crates/taskboard-ui-slint/src/presentation.rs:1248:5: replace rule_created_phrase -> String with String::new() # text-producing (class a): display phrase/label; exact string not assertable per AGENTS §5 — issue #1600
crates/taskboard-ui-slint/src/presentation.rs:1248:5: replace rule_created_phrase -> String with "xyzzy".into() # text-producing (class a): display phrase/label; exact string not assertable per AGENTS §5 — issue #1600
crates/taskboard-ui-slint/src/presentation.rs:1278:5: replace snoozed_phrase -> String with "xyzzy".into() # text-producing (class a): display phrase/label; exact string not assertable per AGENTS §5 — issue #1600
crates/taskboard-ui-slint/src/presentation.rs:1431:5: replace blank_record_notice_phrase -> String with String::new() # text-producing (class a): display phrase/label; exact string not assertable per AGENTS §5 — issue #1600
crates/taskboard-ui-slint/src/presentation.rs:1431:5: replace blank_record_notice_phrase -> String with "xyzzy".into() # text-producing (class a): display phrase/label; exact string not assertable per AGENTS §5 — issue #1600
crates/taskboard-ui-slint/src/presentation.rs:1439:5: replace flow_replacement_notice_phrase -> String with String::new() # text-producing (class a): display phrase/label; exact string not assertable per AGENTS §5 — issue #1600
crates/taskboard-ui-slint/src/presentation.rs:1439:5: replace flow_replacement_notice_phrase -> String with "xyzzy".into() # text-producing (class a): display phrase/label; exact string not assertable per AGENTS §5 — issue #1600
crates/taskboard-ui-slint/src/presentation.rs:1447:5: replace habit_log_notice_phrase -> String with String::new() # text-producing (class a): display phrase/label; exact string not assertable per AGENTS §5 — issue #1600
crates/taskboard-ui-slint/src/presentation.rs:1447:5: replace habit_log_notice_phrase -> String with "xyzzy".into() # text-producing (class a): display phrase/label; exact string not assertable per AGENTS §5 — issue #1600
crates/taskboard-ui-slint/src/presentation.rs:1455:5: replace habit_skip_notice_phrase -> String with String::new() # text-producing (class a): display phrase/label; exact string not assertable per AGENTS §5 — issue #1600
crates/taskboard-ui-slint/src/presentation.rs:1455:5: replace habit_skip_notice_phrase -> String with "xyzzy".into() # text-producing (class a): display phrase/label; exact string not assertable per AGENTS §5 — issue #1600
crates/taskboard-ui-slint/src/presentation.rs:1466:5: replace habit_pause_invalid_phrase -> String with String::new() # text-producing (class a): display phrase/label; exact string not assertable per AGENTS §5 — issue #1600
crates/taskboard-ui-slint/src/presentation.rs:1466:5: replace habit_pause_invalid_phrase -> String with "xyzzy".into() # text-producing (class a): display phrase/label; exact string not assertable per AGENTS §5 — issue #1600
crates/taskboard-ui-slint/src/presentation.rs:1476:5: replace adhoc_alarm_notice_phrase -> String with String::new() # text-producing (class a): display phrase/label; exact string not assertable per AGENTS §5 — issue #1600
crates/taskboard-ui-slint/src/presentation.rs:1476:5: replace adhoc_alarm_notice_phrase -> String with "xyzzy".into() # text-producing (class a): display phrase/label; exact string not assertable per AGENTS §5 — issue #1600
crates/taskboard-ui-slint/src/presentation.rs:2191:5: replace recur_field_hint -> String with String::new() # text-producing (class a): display phrase/label; exact string not assertable per AGENTS §5 — issue #1600
crates/taskboard-ui-slint/src/presentation.rs:2191:5: replace recur_field_hint -> String with "xyzzy".into() # text-producing (class a): display phrase/label; exact string not assertable per AGENTS §5 — issue #1600
crates/taskboard-ui-slint/src/presentation.rs:2937:5: replace disabled_menu_notice_phrase -> String with String::new() # text-producing (class a): display phrase/label; exact string not assertable per AGENTS §5 — issue #1600
crates/taskboard-ui-slint/src/presentation.rs:2937:5: replace disabled_menu_notice_phrase -> String with "xyzzy".into() # text-producing (class a): display phrase/label; exact string not assertable per AGENTS §5 — issue #1600
crates/taskboard-ui-slint/src/presentation.rs:3303:43: replace == with != in review_card_body # text-producing (class a): display phrase/label; exact string not assertable per AGENTS §5 — issue #1600
crates/taskboard-ui-slint/src/presentation.rs:3389:5: replace walk_entry_intro -> &'static str with "" # text-producing (class a): display phrase/label; exact string not assertable per AGENTS §5 — issue #1600
crates/taskboard-ui-slint/src/presentation.rs:3389:5: replace walk_entry_intro -> &'static str with "xyzzy" # text-producing (class a): display phrase/label; exact string not assertable per AGENTS §5 — issue #1600
crates/taskboard-ui-slint/src/presentation.rs:3407:42: replace == with != in walk_stage_position # text-producing (class a): display phrase/label; exact string not assertable per AGENTS §5 — issue #1600
crates/taskboard-ui-slint/src/presentation.rs:3409:9: replace + with * in walk_stage_position # text-producing (class a): display phrase/label; exact string not assertable per AGENTS §5 — issue #1600
crates/taskboard-ui-slint/src/presentation.rs:3418:5: replace walk_summary_lines -> Vec<String> with vec![] # text-producing (class a): display phrase/label; exact string not assertable per AGENTS §5 — issue #1600
crates/taskboard-ui-slint/src/presentation.rs:3418:5: replace walk_summary_lines -> Vec<String> with vec![String::new()] # text-producing (class a): display phrase/label; exact string not assertable per AGENTS §5 — issue #1600
crates/taskboard-ui-slint/src/presentation.rs:3418:5: replace walk_summary_lines -> Vec<String> with vec!["xyzzy".into()] # text-producing (class a): display phrase/label; exact string not assertable per AGENTS §5 — issue #1600
crates/taskboard-ui-slint/src/presentation.rs:3451:5: replace walk_prev_label -> &'static str with "" # text-producing (class a): display phrase/label; exact string not assertable per AGENTS §5 — issue #1600
crates/taskboard-ui-slint/src/presentation.rs:3451:5: replace walk_prev_label -> &'static str with "xyzzy" # text-producing (class a): display phrase/label; exact string not assertable per AGENTS §5 — issue #1600
crates/taskboard-ui-slint/src/presentation.rs:3456:5: replace walk_next_label -> &'static str with "xyzzy" # text-producing (class a): display phrase/label; exact string not assertable per AGENTS §5 — issue #1600
crates/taskboard-ui-slint/src/presentation.rs:3461:5: replace walk_plan_label -> &'static str with "" # text-producing (class a): display phrase/label; exact string not assertable per AGENTS §5 — issue #1600
crates/taskboard-ui-slint/src/presentation.rs:3461:5: replace walk_plan_label -> &'static str with "xyzzy" # text-producing (class a): display phrase/label; exact string not assertable per AGENTS §5 — issue #1600
crates/taskboard-ui-slint/src/presentation.rs:3466:5: replace walk_complete_label -> &'static str with "" # text-producing (class a): display phrase/label; exact string not assertable per AGENTS §5 — issue #1600
crates/taskboard-ui-slint/src/presentation.rs:3466:5: replace walk_complete_label -> &'static str with "xyzzy" # text-producing (class a): display phrase/label; exact string not assertable per AGENTS §5 — issue #1600
crates/taskboard-ui-slint/src/presentation.rs:3571:38: replace > with < in review_window # text-producing (class a): display phrase/label; exact string not assertable per AGENTS §5 — issue #1600
crates/taskboard-ui-slint/src/presentation.rs:3571:38: replace > with == in review_window # text-producing (class a): display phrase/label; exact string not assertable per AGENTS §5 — issue #1600
crates/taskboard-ui-slint/src/presentation.rs:3571:38: replace > with >= in review_window # text-producing (class a): display phrase/label; exact string not assertable per AGENTS §5 — issue #1600
crates/taskboard-ui-slint/src/presentation.rs:3571:42: replace || with && in review_window # text-producing (class a): display phrase/label; exact string not assertable per AGENTS §5 — issue #1600
crates/taskboard-ui-slint/src/presentation.rs:443:14: replace < with <= in due_phrase # text-producing (class a): display phrase/label; exact string not assertable per AGENTS §5 — issue #1600
crates/taskboard-ui-slint/src/presentation.rs:8258:5: replace habit_target_phrase -> String with String::new() # text-producing (class a): display phrase/label; exact string not assertable per AGENTS §5 — issue #1600
crates/taskboard-ui-slint/src/presentation.rs:8258:5: replace habit_target_phrase -> String with "xyzzy".into() # text-producing (class a): display phrase/label; exact string not assertable per AGENTS §5 — issue #1600
crates/taskboard-ui-slint/src/presentation.rs:8347:5: replace habit_quota_error_hint -> &'static str with "xyzzy" # text-producing (class a): display phrase/label; exact string not assertable per AGENTS §5 — issue #1600
crates/taskboard-ui-slint/src/presentation.rs:8792:9: delete match arm 1 in habit_month_label # text-producing (class a): display phrase/label; exact string not assertable per AGENTS §5 — issue #1600
crates/taskboard-ui-slint/src/presentation.rs:8793:9: delete match arm 2 in habit_month_label # text-producing (class a): display phrase/label; exact string not assertable per AGENTS §5 — issue #1600
crates/taskboard-ui-slint/src/presentation.rs:8794:9: delete match arm 3 in habit_month_label # text-producing (class a): display phrase/label; exact string not assertable per AGENTS §5 — issue #1600
crates/taskboard-ui-slint/src/presentation.rs:8795:9: delete match arm 4 in habit_month_label # text-producing (class a): display phrase/label; exact string not assertable per AGENTS §5 — issue #1600
crates/taskboard-ui-slint/src/presentation.rs:8796:9: delete match arm 5 in habit_month_label # text-producing (class a): display phrase/label; exact string not assertable per AGENTS §5 — issue #1600
crates/taskboard-ui-slint/src/presentation.rs:8797:9: delete match arm 6 in habit_month_label # text-producing (class a): display phrase/label; exact string not assertable per AGENTS §5 — issue #1600
crates/taskboard-ui-slint/src/presentation.rs:8798:9: delete match arm 7 in habit_month_label # text-producing (class a): display phrase/label; exact string not assertable per AGENTS §5 — issue #1600
crates/taskboard-ui-slint/src/presentation.rs:8799:9: delete match arm 8 in habit_month_label # text-producing (class a): display phrase/label; exact string not assertable per AGENTS §5 — issue #1600
crates/taskboard-ui-slint/src/presentation.rs:8800:9: delete match arm 9 in habit_month_label # text-producing (class a): display phrase/label; exact string not assertable per AGENTS §5 — issue #1600
crates/taskboard-ui-slint/src/presentation.rs:8801:9: delete match arm 10 in habit_month_label # text-producing (class a): display phrase/label; exact string not assertable per AGENTS §5 — issue #1600
crates/taskboard-ui-slint/src/presentation.rs:8802:9: delete match arm 11 in habit_month_label # text-producing (class a): display phrase/label; exact string not assertable per AGENTS §5 — issue #1600
crates/taskboard-ui-slint/src/presentation.rs:8813:5: replace habit_nudge_anchor_phrase -> String with String::new() # text-producing (class a): display phrase/label; exact string not assertable per AGENTS §5 — issue #1600
crates/taskboard-ui-slint/src/presentation.rs:8813:5: replace habit_nudge_anchor_phrase -> String with "xyzzy".into() # text-producing (class a): display phrase/label; exact string not assertable per AGENTS §5 — issue #1600
crates/taskboard-domain/src/recur.rs:104:9: delete match arm 1 in nth_token # text-producing (class a): display phrase/label; exact string not assertable per AGENTS §5 — issue #1600
crates/taskboard-domain/src/recur.rs:106:9: delete match arm 3 in nth_token # text-producing (class a): display phrase/label; exact string not assertable per AGENTS §5 — issue #1600
#
# Class (b) — equivalent / unkillable, with proof:
crates/taskboard-domain/src/command.rs:1103:37: replace match guard count_done_in_series(app, rule.series) >= n.get() with false in plan_day_rolls # equivalent (class b): guard arm documented unreachable-in-practice (count-exhausted series suppress at completion upstream) — issue #1601
crates/taskboard-domain/src/command.rs:1103:37: replace match guard count_done_in_series(app, rule.series) >= n.get() with true in plan_day_rolls # equivalent (class b): guard arm documented unreachable-in-practice (count-exhausted series suppress at completion upstream) — issue #1601
crates/taskboard-domain/src/command.rs:1103:76: replace >= with < in plan_day_rolls # equivalent (class b): guard arm documented unreachable-in-practice (count-exhausted series suppress at completion upstream) — issue #1601
crates/taskboard-domain/src/pipeline.rs:301:15: replace || with && in keep_stack_intent # log-only (class b): the mutated predicate guards only a tracing::debug! span; no test-observable behaviour — issue #1603
crates/taskboard-domain/src/pipeline.rs:351:15: replace || with && in keep_board_intent # log-only (class b): the mutated predicate guards only a tracing::debug! span; no test-observable behaviour — issue #1603
crates/taskboard-domain/src/pipeline.rs:403:15: replace || with && in keep_label_intent # log-only (class b): the mutated predicate guards only a tracing::debug! span; no test-observable behaviour — issue #1603
crates/taskboard-domain/src/reminders.rs:65:9: replace ReminderOffset::at_due -> Self with Default::default() # equivalent (class b): at_due() is literally Self::default() — issue #1608
```

## Wave 2 (2026-11-30) — accepted-survivor landing, `chore/mutation-accepted-wave2`

Operator ruling 2026-11-29/30 (items 1–36 minus the resolver trio, which
was retired by deletion instead). Every accepted name was re-derived from
a real post-landing `cargo mutants` measurement (one file per run, lane
flags, `scripts/memory-gate.sh`); names must appear byte-exact in the
run's `missed.txt`.

### Deletions

- **`KeymapResolver::feed` shift-fold fallback (resolver.rs), DELETED**
  (#1652): no preset binds `NavNextItem`/`NavPrevItem`; an override of an
  unbound action lands in `Global` only, where the D9 `MaskedContext`
  check drops it (`Global` ∉ ITEM_WALK). Retires resolver items 18–20.
  Commit `2ad0fb9d`.
- **`habit.rs` `per_period_totals` (5a), NOT DELETED — not dead.** The
  #1610 comment called it a test bridge, but it has two production
  consumers: `taskboard-app/src/commands/habits.rs:1396` (the stats
  command handler) and `presentation.rs:8679` `habit_statistics`
  (production, above the first `#[cfg(test)]` at 7040), plus the
  `lib.rs` re-export and 3 test call sites. Deleting it would have to
  inline a passthrough into production call sites — out of scope. The
  finding is re-recorded on #1610; `habit.rs` lines did not shift.

### Accepted lines per source PR (ruled → measured surviving → added)

| Source | Ruled | Verified surviving (current name) | Added / dropped |
|---|---|---|---|
| #1651 (2a) | pipeline.rs 56:5 | not generated in the post-merge run | dropped (not in missed.txt) |
| #1651 (2a) | pipeline.rs 57:9 / 67:9 / 77:9 / 84:9 | same names | 4 added (#1603) |
| #1651 (2a) | pipeline.rs 200:10, 597:17 | same names | 2 added (#1603) |
| #1651 (2a) | reconcile.rs 103:33 | same name | 1 added (#1605) |
| #1651 (2a) | merge.rs 2267:23 | same name | 1 added (#1607) |
| #1649 (2b) | habit.rs 3269:61 | same name | 1 added (#1610) |
| #1649 (2b) | reminders.rs 1069:16 | same name | 1 added (#1608) |
| #1649 (2b) | reminders.rs 228:9 ×2 | same names | 2 added (#1608) |
| #1649+rec | reminders.rs 1638:68 | same name | 1 added (#1608) |
| #1649 (2b) | board_move.rs 232:32 | same name | 1 added (#1612) |
| #1653 (2c) | presentation.rs 2238:66 | 2301:66 (`<=`→`>`) | 1 added (#1600) |
| #1653 (2c) | 3569:36 / 3569:68 | 3632:36 / 3632:68 (`+`→`*`; the `+`→`-` variants were caught) | 2 added (#1600) |
| #1653 (2c) | 3571:73 | 3634:73 (all three variants survive) | 3 added (#1600) |
| #1653 (2c) | 690:18 hex_to_hsl | 753:18 (`>`→`>=`) | 1 added (#1600) |
| #1653 (2c) | 723:18 / 732:14 / 735:14 / 738:14 / 740:21 / 742:21 | 786:18 / 795:14 / **798:14 (`>`→`>=`)** / 801:14 / 803:21 / 805:21 — one surviving variant each; 798:14 survives as `>`→`>=`, not `<`→`<=` | 6 added (#1600) |
| #1653 (2c) | 8826:14 | 8889:14 (`<`→`<=`) | 1 added (#1600) |
| #1653 (2c) | 2775:42 | 2838:42 (`<`→`<=`) | 1 added (#1600) |
| #1656 (2d) | command.rs 2175:17 / 2189:17 / 3399:23 | 2216:17 / 2230:17 / 3440:23 (same mutants; file shifted +41 above the probe since the #1656 measurement) | 3 added (#1601) |

Total: **30 accepted lines added** (8 + 5 + 14 + 3); 4 ruled lines
dropped (the pipeline `-> None` helpers, no longer generated);
`mutation-accepted-check.sh --self-test` exits 0.

### Still-open survivors seen in the measurements (not ruled → not added)

- pipeline.rs `apply_sync_report`: 563:56, 566:41, 757:22, 758:21, 802:21,
  and the `+=` counters 1100/1114/1225/1248/1319 — issue #1603.
- reminders.rs `stale_deliveries` 1027:66, 1046:21, 1059:35, 1084:34;
  `next_due_instant` 1638:22, 1685:17, 1699:17, 1712:38 — issue #1608.
- board_move.rs `plan_board_adoption` 112:18, 151:31, 157:35;
  `apply_adoption` 290:37 — issue #1612.

(These are the mutants a scoped measurement of the touched functions
found still missed on current `origin/main`; the sibling test chunks'
open PRs target some of them.)

### Gates

Pre-commit hooks green on both commits;
`scripts/run-quality-gates.sh cargo nextest run --workspace`:
**6153 run / 6153 passed, 65 skipped**. `/tmp` clean (only the tool's
2.5 MB install cache). Full §10 suite and CI watch: dispatcher-owned.

## Wave 3 (2026-11-30) — accepted-survivor landing, `chore/mutation-accepted-wave3`

Scope (operator ruling 2026-11-30): the five long-tail proposed-accepted
survivors of PR #1649, the ten equivalence survivors of `undo.rs`
(issue #1604 items 1–10), the ruled deletion of the two unread
`WalkMirror::seed` carry fields (items 11–12), and the #1610
`per_period_totals` test gap.

### Production change (the deletion, #1604 items 11–12)

`WalkMirror::seed` no longer carries `reflection` and `roaming` into
the walk mirror's `PersistedState` — nothing in undo.rs, command.rs,
or any walk-reachable planner reads them. Compile check and the full
`taskboard-domain` suite (1706 tests) pass unchanged, confirming the
dead-carry proof. The `PersistedState` struct fields themselves stay
(production readers exist outside the walk path). The deletion is
net-line-neutral for the seed block (two seed lines replaced by the
explanatory comment), which shifted the undo.rs mutants below the seed
by +1: `outbox` 3650→3651, `walk_budget` 3663→3664,
`plan_redo_to` 3810/3811→3811/3812.

### Test addition (#1610)

`per_period_totals` is production-used (commands/habits.rs,
presentation.rs::habit_statistics), so its survivor
`habit.rs:1500:5: replace per_period_totals -> BTreeMap<WindowStart,
u32> with BTreeMap::new()` was a real gap: new lowest-layer unit test
`per_period_totals_is_the_per_window_counts_map` (two distinct windows,
counts 3 and 1, exact map equality) kills it — the scoped re-measure
reports 1 caught, 0 missed for the function. No production change.

### Accepted lines per source (ruled → measured surviving post-change → added)

| Source | Ruled | Verified surviving (current name) | Added / dropped |
|---|---|---|---|
| #1649 (Q8) | recur.rs 874:38 (`+`→`-`, `+`→`*`) | same names (scoped `last_day_of` run: 2 missed / 3 caught) | 2 added (#1609) |
| #1649 (Q8) | reminders.rs 1638:22 (`>`→`>=`) | same name (`next_due_instant` run: 2 missed — the other is the wave-2 1638:68) | 1 added (#1608) |
| #1649 (Q8) | tracking.rs 445:36 (`>`→`>=`), 454:44 (`&&`→`||`) | same names (`break_crossing` run: 29 mutants, 2 missed) | 2 added (#1612) |
| #1604 (Q11) | undo.rs 343 guard→true | 343:63, same name | 1 added (#1604) |
| #1604 (Q11) | undo.rs 1377 delete event_inverse arm | 1377:13, same name | 1 added (#1604) |
| #1604 (Q11) | undo.rs 1501, 1519 (`!=`→`==`) | 1501:72, 1519:84, same names | 2 added (#1604) |
| #1604 (Q11) | undo.rs 3650 outbox→vec![] | 3651:9 (post-deletion shift) | 1 added (#1604) |
| #1604 (Q11) | undo.rs 3663 ×2 (`+`→`-`, `+`→`*` in walk_budget) | 3664:27 ×2 (post-deletion shift) | 2 added (#1604) |
| #1604 (Q11) | undo.rs 3810/3811 (stall guards: `+=`→`*=`, `>`→`==`/`>=`) | 3811:15 `+=`→`*=`, 3812:18 `>`→`==`, 3812:18 `>`→`>=` (post-deletion shift) | 3 added (#1604) |

Total: **15 accepted lines added**; 0 ruled lines dropped — every ruled
mutant survived the post-change measurement. The scoped undo.rs run
(`journaled_habit_event_images|plan_undo|walk_budget|plan_redo_to|outbox`)
found 58 mutants: 10 missed (all ten above, nothing unruled), 42 caught,
6 unviable. `mutation-accepted-check.sh --self-test` exits 0; the
checker over the union of the four measured missed.txt sets is green
(no NEW survivors).

### Remaining NEW survivors per still-open issue (this chunk's measurements)

None. The union of this chunk's measured survivor sets contains only
accepted-baseline lines; the open issues #1600, #1602, #1603 keep
their pre-existing survivors untouched (not re-measured here — those
files were out of scope).

### Gates

Pre-commit hooks green on all commits; `cargo nextest run -p
taskboard-domain`: 1706/1706 passed. Full workspace gate and CI watch:
dispatcher-owned.

## Wave 4 (2026-11-30) — accepted-survivor landing, `chore/mutation-accepted-wave4`

Scope (operator ruling 2026-11-30): the ruled deletion of the unread
`RemoteIndex::board_by_ref` index (#1680, its own commit) and the seven
log-only counter survivors of `apply_sync_report` (PR #1688 "Proposed
accepted lines" items 2–8, issue #1603).

### Production change (the deletion, #1680)

`RemoteIndex::board_by_ref` had zero readers anywhere in the workspace:
populated by `from_state`, initialized empty in `from_bindings`, and
maintained at two pipeline.rs sites (`apply_sync_report`'s board-scope
retain at 566 and `apply_push_outcomes`' UpdateBoard echo insert at
2379). Dropped with the unused `BoardId` import in remote.rs. Pure
dead-code removal; retires the behaviorally invisible `566:41` retain
mutant (the #1652 precedent). The deletion removed pipeline.rs line 566
and shifted every `apply_sync_report` line below it by **−1**:
1100→1099, 1114→1113, 1225→1224, 1248→1247, 1319→1318.

### Post-deletion measurement

Scoped run (2026-12-01, on top of #1688's killing tests merged locally
for the measurement only — the PR branch itself stays based on
`origin/main`): `cargo mutants --re 'in apply_sync_report$'` — 80
mutants: **7 missed, 69 caught, 2 unviable, 2 timeouts**.

| Source (ruled line) | Post-deletion verified | Added / dropped |
|---|---|---|
| 1100:29 (`+=`→`*=`) | 1099:29, same name, MISSED | added (#1603) |
| 1114:33 (`+=`→`*=`) | 1113:33, same name, MISSED | added (#1603) |
| 1225:39 (`+=`→`-=`) | 1224:39, TIMEOUT (not a kill) | added (#1603) |
| 1225:39 (`+=`→`*=`) | 1224:39, MISSED | added (#1603) |
| 1248:39 (`+=`→`-=`) | 1247:39, MISSED | added (#1603) |
| 1248:39 (`+=`→`*=`) | 1247:39, MISSED | added (#1603) |
| 1319:35 (`+=`→`*=`) | 1318:35, TIMEOUT (not a kill; MISSED in the pre-deletion sweeps — the known MISSED↔TIMEOUT flap on log-only sites) | added (#1603) |

All seven ruled lines verified and added; none dropped. The already
accepted `597:17` survives post-deletion as `596:17` (same name,
shifted — baseline entry unchanged, wave 2's `!=`/`==` note: the wave-2
entry spells `replace && with ||`, byte-identical pre- and
post-deletion).

### Remaining NEW survivors

`pipeline.rs:801:21: replace || with && in apply_sync_report` — the
pre-deletion `802:21`, a known first-complete-sweep survivor (issue
#1603, "test gap: pin at lowest layer") that #1688's tests do not kill.
Not ruled accepted; NOT added — the lane stays red on it until #1603
fixes or an operator ruling accepts it. With that line, `pipeline.rs`'s
`apply_sync_report` scope is fully accounted: the 7 missed = 6 of this
wave's accepted lines + 596:17 (wave 2) + the unruled 801:21; the two
timeouts are the ruled 1224:39 `-=` and 1318:35 `*=`.

### Gates

`mutation-accepted-check.sh --self-test` exit 0. Workspace fast gate:
see the PR description (dispatcher-owned full §10 and CI watch).

## Wave 5 (2026-12-01) — accepted-survivor landing, `chore/mutation-accepted-wave5-and-cache-budget`

Scope (operator ruling Q20, 2026-12-01): the two OD-4 consent-caption
survivors the scheduled weekly delta run surfaced in
`presentation.rs` (run 46445588268, 2026-11-30, red on the two NEW
survivors): `board_delete_caption` and `board_archive_caption` — the
armed board-delete / board-archive strips' phrase tables from PR #1661.

Post-ruling scoped measurement (2026-12-01, ui-pure shard flags:
`--in-place --test-tool nextest --test-workspace=false -p
taskboard-ui-slint --file crates/taskboard-ui-slint/src/presentation.rs
--timeout-multiplier 2.0`): 6 mutants, **2 missed / 4 caught /
0 timeouts / 0 unviable**. Missed (byte-exact):
`601:5: replace board_delete_caption -> String with "xyzzy".into()` and
`613:5: replace board_archive_caption -> String with "xyzzy".into()`.
The `String::new()` twins of both functions are killed by the
`actions_tests.rs` presence checks (`assert_ne!(caption, "")`) —
consistent with class (a): the strings are display text only, no
empty/non-empty decision, count, length, ordering, or id depends on
them (the delete caption's sole production consumer is the
`board-delete-caption` window property push in `models.rs`; the archive
caption's helper is test-only today — filed as `backlog:` issue #1718).
Both missed lines added to `scripts/mutation-accepted.txt` as wave 5
(issue #1600); the checker over the measured `missed.txt` exits 0.
