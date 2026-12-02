# Second complete mutation sweep — triage report (2026-12-01/02)

Run: GitHub Actions run **46679934700**, 2026-12-01, against `origin/main`
(`32fbb5b4`). 63 shards (app-pdf 1, domain-behavioural 12, domain-data 18,
state 1, ui-pure 31). Triage completed 2026-12-02 by the domain-survivors
chunk (`test/sweep-2026-12-01-domain-survivors`); the UI survivors are the
sibling chunk's scope (`test/sweep-2026-12-01-ui-survivors`). Inputs and
normalized comparisons: `/var/tmp/sweep2/` (`all-missed.txt`,
`new.txt`, `new-nonpresentation.txt`, `new-presentation.txt`,
`new-view-state.txt`, `{missed,accepted,matched-exact,unmatched}.norm`).

## 1. Run facts and score

Per-shard `outcomes.json` totals, aggregated per family
(total / missed / caught / timeout / unviable):

| family | tested | missed | caught | timeout | unviable |
|---|---|---|---|---|---|
| app-pdf | 140 | 0 | 118 | 0 | 22 |
| domain-behavioural | 1389 | 19 | 1039 | 39 | 292 |
| domain-data | 1982 | 56 | 1483 | 2 | 441 |
| state | 190 | 0 | 141 | 5 | 44 |
| ui-pure | 1733 | 81 | 1356 | 0 | 296 |
| **total** | **5434** | **156** | **4137** | **46** | **1095** |

Score arithmetic (`caught + timeouts / tested − unviable`): caught 4137 +
timeouts 46 = 4183; tested 5434 − unviable 1095 = 4339; **score = 96.4 %**
(156 missed of 4339 effective). First sweep for comparison: 84.2 % (667
missed of 4215).

The 156 survivors by file: presentation.rs 75, pipeline.rs 25, undo.rs 10,
journal.rs 7, command.rs 6, reminders.rs 6, view_state.rs 6, merge.rs 5,
recur.rs 5, roster.rs 3, settings.rs 2, tracking.rs 2, appdata.rs 1,
board_move.rs 1, habit.rs 1, reconcile.rs 1.

## 2. The corrected split of the 156

The sweep-time accepted list (`scripts/mutation-accepted.txt` as of
`32fbb5b4`-era main, before this chunk's repairs) matched survivors like
this, comparing on `file:col: text` (line numbers normalized away —
`matched-exact.norm` / `unmatched.norm`):

- **122 survivors matched an accepted entry** — of these, **64 matched
  byte-exactly** and **58 matched only under a drifted line number**
  (54 `presentation.rs` entries at +63, 3 `command.rs plan_day_rolls`
  entries at +41, 1 `pipeline.rs apply_sync_report` entry at −1; zero
  ambiguous cases, re-verified independently — each drifted entry's
  normalized key matched exactly one survivor).
- **34 survivors matched nothing** — and those 34 are exactly:
  - **4** previously-ruled `pipeline.rs` helpers (2026-11-29 operator
    ruling, PR #1651 items 1/3/5/7) that wave 2 (#1662) had dropped
    because its local run never generated them — **restored under their
    current sweep-measured names** by this chunk (commit *chore(mutation): restore five ruled-accepted survivors under their current names (#1603)*),
    together with item 10's drifted spelling `597:17 → 596:17`);
  - **23** genuinely new domain survivors (this chunk — §4) — all 23
    resolved as of ruling Q32 (2026-12-02): 16 killable survivors killed
    by PR #1740 and 7 equivalent/log-only survivors accepted by the
    operator's ruling Q32 (`merge.rs` `max_ts`, `pipeline.rs`
    `log_report_applied` and `apply_push_outcomes` `*=`/`-=`,
    `roster.rs` `derive_tombstones` `deleted_entries` — `#1738`,
    `recur.rs` `prev_on_or_before`, `appdata.rs` `union_habit_events`)
    — accepted-baseline entries in §6;
  - **7** genuinely new UI survivors (6 `view_state.rs`, 1
    `presentation.rs` — `connector_row_status:6635:30 > → >=`) — all
    seven resolved as of ruling Q31 (2026-12-02): five killable
    `view_state.rs` survivors killed by the landed UI chunk (PR #1736,
    commit *test(ui): kill the 2026-12-01 sweep's five killable
    view_state.rs survivors*), and the two equivalents accepted by the
    operator's ruling Q31 (`switch_plan_pane` + → −, pane index ∈ {0,1}
    so the toggle operators coincide; `connector_row_status` > → >=,
    `phase_rank` injective so `>=` re-assigns the same variant) —
    accepted-baseline entries below.

After both baseline repairs (below) all 126 accepted entries match a
survivor byte-exactly; the accepted-check over `all-missed.txt` reports
NEW survivors only for the 30 not-yet-accepted ones (23 domain + 7 UI).

## 3. Baseline repairs (this chunk)

- **Repair A** (commit *chore(mutation): restore five ruled-accepted survivors under their current names (#1603)*): restore the five ruled-accepted
  `pipeline.rs` survivors under their current names — `op_task_id` 56:5,
  `op_stack_id` 66:5, `op_label_id` 76:5, `op_board_id` 83:5 (`-> None`),
  each verified to feed only a `tracing::debug!` field
  (pipeline.rs:2344/2365/2393/2412, no other call sites), and
  `apply_sync_report` 596:17 (`&& → ||`, item 10, shifted −1 by #1680).
- **Repair B** (*chore(mutation): refresh the line numbers of 58 accepted survivors (2026-12-01 sweep)*): refresh the line numbers of 57
  accepted entries (54 presentation.rs +63, 3 command.rs +41 — the 58th,
  pipeline.rs −1, was already handled by repair A). The line numbers
  refer to the sweep-measured tree, `origin/main` @ `32fbb5b4` — the tree
  the accepted check compares against. `ce55e54c` (#1659) inserted +12
  lines into presentation.rs (@620) and +13 into command.rs (@255) after
  the sweep, so current-HEAD lines differ by that offset; the next sweep
  re-measures and the list refreshes with it.

## 4. The 23 new domain survivors — triage and kills (this chunk)

Class taxonomy as the first sweep's: **(a)** text-producing (§5
no-text-assertions), **(b)** log-only (feeds only `tracing` fields),
**(c)** equivalent (provably behaviour-preserving), **(gap)** real test
gap — killed by a typed lowest-layer test in this chunk.

| # | survivor (sweep-measured name) | verdict | kill / proposal |
|---|---|---|---|
| 1 | `journal.rs:623:9 delete match arm UpdateTask in command_payload` | gap | killed: `sparse_edit_arms_report_the_edited_title_as_the_payload` |
| 2 | `journal.rs:629:9 delete match arm RenameStack in command_payload` | gap | killed: `rename_stack_reports_its_new_title_as_the_payload` |
| 3 | `journal.rs:630:9 delete match arm UpdateLabel in command_payload` | gap | killed: `sparse_edit_arms_…` |
| 4 | `journal.rs:631:9 delete match arm UpdateHabit in command_payload` | gap | killed: `sparse_edit_arms_…` |
| 5 | `journal.rs:632:9 delete match arm CreateAdhocAlarm \| CreateBreakRule in command_payload` | gap | killed: `alarm_and_break_rule_arms_report_their_label_as_the_payload` |
| 6 | `journal.rs:634:9 delete match arm UpdateReflection in command_payload` | gap | killed: `update_reflection_reports_its_new_text_as_the_payload` |
| 7 | `journal.rs:773:41 replace < with <= in evict_journal_ids` | gap | killed: `a_leaf_exactly_the_age_floor_away_is_evictable` (boundary: a leaf aged exactly `JOURNAL_AGE_FLOOR` is evictable) |
| 8 | `merge.rs:186:33 replace != with == in diff_baseline (title)` | gap | killed: `the_changed_field_diff_flags_a_field_exactly_when_it_differs_from_the_baseline` |
| 9 | `merge.rs:188:27 replace != with == in diff_baseline (duedate)` | gap | killed: same test (both polarities of both fields) |
| 10 | `merge.rs:196:10 replace > with >= in max_ts` | **equivalent** | §5, §6 — accepted under ruling Q32 (2026-12-02) |
| 11 | `merge.rs:439:21 replace += with *= in apply_label_events` | gap | killed: `apply_label_events_reports_the_mapped_event_counts` (the documented return contract `(adds, removes)`) |
| 12 | `pipeline.rs:1640:9 replace SectionFolds::fold_break_dismissals with ()` | gap | killed: `the_reserved_break_dismissals_entry_folds_into_state_and_batch` (reserved "break" entry → state + `RecordReminderDismissal` batch action) |
| 13 | `pipeline.rs:1792:5 replace log_report_applied with ()` | **log-only** | §6 — accepted under ruling Q32 (2026-12-02) (the body is one `tracing::debug!` event) |
| 14 | `pipeline.rs:2446:47 replace += with *= in apply_push_outcomes` | **log-only** | §6 — accepted under ruling Q32 (2026-12-02) (`cancelled_ops` feeds only the "remote missing, task tombstoned" debug field) |
| 15 | `pipeline.rs:2446:47 replace += with -= in apply_push_outcomes` | **log-only** | §6 — accepted under ruling Q32 (2026-12-02) (i32 counter: `0 - 1 = -1`, no overflow panic; consumer is the same debug field — CI ground truth: all 1710 domain tests pass under the mutant, shard `domain-data-14of18`) |
| 16 | `pipeline.rs:336:40 replace match guard b == board with true in pending_board_intent` | gap | killed: `pending_board_intent_answers_only_the_queried_board` (cross-board, window and pre-read faces) |
| 17 | `roster.rs:161:9 replace RestoreRoster::derive -> Self with Default::default()` | gap | killed: `derive_reads_the_app_state_tables_and_the_journal` |
| 18 | `roster.rs:175:9 replace RestoreRoster::derive_tombstones -> Self with Default::default()` | gap | killed: `derive_tombstones_carries_only_the_tombstone_sections` |
| 19 | `roster.rs:182:13 delete field deleted_entries from struct Self expression in derive_tombstones` | **equivalent** | §6 — accepted under ruling Q32 (2026-12-02), `#1738` (`derive_parts` over `JournalState::default()` derives an empty `deleted_entries` — the explicit `Vec::new()` write is redundant) |
| 20 | `settings.rs:389:9 replace RoamingSettingValue::decode -> Option<Self> with None` | gap | killed: `a_roam_set_name_decodes_its_body_an_off_roam_set_name_is_rejected` |
| 21 | `settings.rs:389:12 delete ! in RoamingSettingValue::decode` | gap | killed: same test (the inverted gate rejects a roam-set name and accepts an off-roam-set body) |
| 22 | `recur.rs:1079:43 replace - with + in prev_on_or_before` | **equivalent** | §6 — accepted under ruling Q32 (2026-12-02) |
| 23 | `appdata.rs:2042:37 replace > with >= in union_habit_events` | **equivalent** | §6 — accepted under ruling Q32 (2026-12-02) |

**16 killed** by PR #1740 (one `test(<module>)` commit per file: merge,
journal, pipeline, roster, settings), **7 accepted under operator ruling
Q32 (2026-12-02)** (§6 has the exact accepted lines and proof sketches;
`roster.rs:182:13` resolves `#1738`).

All kill tests obey the §5 discipline: typed outcomes only
(`matches!`/`is_some`/`is_none`/value equality of domain state), no text
assertions (the payload/label text is never asserted — only its typed
presence), no sleeps, deterministic fixtures (the evict test sorts ids
itself instead of assuming mint order — v7 ids mint from the wall clock).

## 5. Why `merge.rs max_ts` was "reported caught locally" yet survived on CI

The survivor is `merge.rs:196:10: replace > with >= in max_ts`, where

```rust
fn max_ts(a: DateTime<Utc>, b: DateTime<Utc>) -> DateTime<Utc> {
    if a > b { a } else { b }
}
```

**The mutant is genuinely equivalent (class c).** `>=` differs from `>`
only when `a == b`; the original returns `b`, the mutant returns `a`, and
`a == b` — the returned value is identical for every input
(`DateTime<Utc>` has no NaN-like trap). No conforming test can kill it.

The false "killed" report (PR #1651's per-issue table: *"`max_ts` killed
empirically"*, and the first sweep report's "(c) test gap: pin at lowest
layer" triage) has two stacked causes:

1. **Name-level conflation at line 196.** The line carries three operator
   mutants and four function-body replacements: `replace > with ==` and
   `replace > with <` (both genuinely caught — they change the winner on
   `a > b` and were caught in both sweeps), and `replace max_ts ->
   DateTime<Utc> with …` (all four unviable — they don't compile). Every
   max_ts-named mutant except `>=` therefore dies, so any caught/missed
   scan keyed on the function name reads "killed".
2. **Stale local evidence.** PR #1651 states its merge.rs evidence is
   "from the run before the final guard-test amendment"; the amended
   local run was never re-checked against the `>=` spelling. Both CI
   sweeps refute the claim: the first sweep's CI log (2026-11-28
   16:39Z, `mutsweep/141037360652.log` line 664) shows `MISSED …
   replace > with >= in max_ts`, and sweep 2's `domain-data-9of18`
   shard has `196:10 >=` in missed.txt with `196:10 ==` / `196:10 <` in
   caught.txt.

Resolution: the same pattern recurred across the wave-2 report's
"killed by the sweep" claims for the `cancelled_ops` counters and
`log_report_applied` — the fourth-wave acceptance commit (`790e7fb2`,
#1603) already re-measured and accepted those as log-only. The sweep-2
names missing from that acceptance are exactly the wave-2 generation gap
(the local run never generated them), same as the four helpers: repair A
restored the ruled ones; §6 proposes the three new log-only/equivalent
ones for the operator's ruling.

## 6. Accepted `scripts/mutation-accepted.txt` lines (accepted under operator ruling Q32, 2026-12-02)

All seven proposed entries below were accepted by operator ruling Q32
(2026-12-02) and appended to `scripts/mutation-accepted.txt` (commit
*chore(mutation): accept the seven Q32-ruled second-sweep domain
survivors (#1738)*). All seven coordinates match both sweep 2's
`all-missed.txt` (`32fbb5b4`) and live `HEAD` with zero line/column
drift; accepting `roster.rs:182:13` closes `#1738`.

```
crates/taskboard-domain/src/merge.rs:196:10: replace > with >= in max_ts # equivalent (class c): operator ruling Q32 2026-12-02 — `if a > b { a } else { b }`: at a == b both branches return equal values, no input distinguishes them; CI missed the >= spelling in both sweeps while == and < were caught (PR #1651's "killed empirically" conflated the caught siblings) — issue #1607
crates/taskboard-domain/src/pipeline.rs:1792:5: replace log_report_applied with () # log-only (class b): operator ruling Q32 2026-12-02 — the body is a single tracing::debug! closing-summary event; no test-observable behaviour — issue #1603
crates/taskboard-domain/src/pipeline.rs:2446:47: replace += with *= in apply_push_outcomes # log-only (class b): operator ruling Q32 2026-12-02 — the cancelled-sibling counter feeds only a tracing::debug! field (pipeline.rs:2453); no test-observable behaviour — issue #1603
crates/taskboard-domain/src/pipeline.rs:2446:47: replace += with -= in apply_push_outcomes # log-only (class b): operator ruling Q32 2026-12-02 — i32 counter, 0 - 1 = -1 never panics (overflow checks untriggered) and the counter feeds only a tracing::debug! field (pipeline.rs:2453); CI ground truth: all 1710 domain tests pass under the mutant (shard domain-data-14of18) — issue #1603
crates/taskboard-domain/src/roster.rs:182:13: delete field deleted_entries from struct Self expression in RestoreRoster::derive_tombstones # equivalent (class c): operator ruling Q32 2026-12-02 — derive_parts over JournalState::default() derives an empty deleted_entries (the section scans only journal DeleteTimeEntry pre-images), so the explicit Vec::new() write is redundant and `Self { ..whole }` is value-identical for every input — issue #1612, #1738
crates/taskboard-domain/src/recur.rs:1079:43: replace - with + in prev_on_or_before # equivalent (class c): operator ruling Q32 2026-12-02 — the Weekly loop descends by `step` from the too-high start; every week above `wi_today` yields only days strictly after `today` (the filter drops them), and the descent lands exactly on the original start (same residue class mod `step`), so the returned Option is identical for every input — issue #1609
crates/taskboard-domain/src/appdata.rs:2042:37: replace > with >= in union_habit_events # equivalent (class c): operator ruling Q32 2026-12-02 — the branch is gated by rows_equal_ignoring_deleted (habit/kind/at/by equal); at equal `deleted` stamps the overlay row equals the base row in every field, so the mutant's insert is a no-op on the map value — issue #1606
```

## 7. Remaining NEW list after this chunk (and post-Q32 resolution)

At PR #1740 time, the accepted-check over sweep 2's `all-missed.txt`
(the static sweep output, which predates the kills) reported NEW for
the 30 survivors that were on no accepted line: the 23 domain survivors
of §4 and the 7 UI survivors of §2. As of ruling Q32 (2026-12-02),
**zero unkilled, unaccepted second-sweep survivors remain**:

- **16 of the 23** domain survivors were verified killed by PR #1740
  (scoped mutants evidence, §8) — a future sweep will not see them;
- **7 of the 23** domain survivors are now accepted under operator
  ruling Q32 (2026-12-02, §6) — `#1738` closes with the Q32 PR;
- **the 7 UI survivors** are fully resolved: five killed by the landed
  UI chunk (PR #1736) and two accepted under ruling Q31 — the checker's
  UI-crate remainder over the *static* sweep file is only the five
  killed `view_state.rs` entries (kills do not rewrite the sweep's
  missed.txt; the next sweep will not see them). #1600/#1602 closed
  with PR #1740.

Against the static `/var/tmp/sweep2/all-missed.txt` (`32fbb5b4`),
`scripts/mutation-accepted-check.sh` drops from **98** to **91**
`NEW-SURVIVOR` entries after Q32: the 21 already-killed entries (16
domain from PR #1740 + 5 `view_state.rs` from PR #1736) plus 70
`presentation.rs` lines whose accepted entries were intentionally
refreshed to `HEAD` in PR #1749 (`#1718`). Zero duplicates; zero new
stale entries.

## 8. Verification evidence

Scoped cargo-mutants verification via `scripts/mutants-gate.sh`
(`--in-place --timeout-multiplier 2.0 --test-tool nextest
--test-workspace=false -p taskboard-domain --file <file> -F <regex>`;
one run at a time, no other `cargo mutants` process live; tree committed
before every run; afterwards `mutants.out/` deleted,
`crates/*/proptest-regressions/` unmodified,
`git grep "changed by cargo-mutants" -- crates` empty, tree clean):

| run | scope (`--file` + `-F`) | mutants | caught | missed (as triaged) |
|---|---|---|---|---|
| merge.rs | diff_baseline, apply_label_events, max_ts | 15 | 14 | 1 — `max_ts 196:10 >=` (§5 equivalent) |
| journal.rs | command_payload, evict_journal_ids | 18 | 16 (+2 unviable) | 0 |
| pipeline.rs | fold_break_dismissals, log_report_applied, pending_board_intent | 16 | 15 | 1 — `log_report_applied 1792:5 → ()` (§6 log-only) |
| roster.rs | RestoreRoster::derive | 4 | 3 | 1 — `182:13 field delete` (§6 equivalent) |
| settings.rs | RoamingSettingValue::decode | 3 | 2 (+1 unviable) | 0 |

Every one of the 16 claimed kills is verified caught; the only local
escapes are exactly the triaged equivalents/log-only proposals. The
`apply_push_outcomes` 2446:47 counter pair (`*=`/`-=`) was not re-run
locally (out of the regex scope on purpose — hundreds of mutants in that
function); its log-only verdict rests on the sweep's own CI ground truth
(shard `domain-data-14of18`: all 1710 domain tests pass under the `-=`
mutant; the counter's only consumer is the debug event field).
`recur.rs prev_on_or_before` and `appdata.rs union_habit_events`
likewise rest on the sweep CI evidence plus the proof sketches in §6.

Bonus regression signal from the scoped runs: `roster.rs derive_parts
96:9`, `days.rs today_sections 335:9`, `pipeline.rs assemble_state
1731/1734/1737`, and `undo.rs WalkMirror::seed 3628-3634` mutants were
caught locally (consistent with sweep 2, where they are not survivors);
`undo.rs 3628/3630` landed TIMEOUT locally — a timeout is not a kill
and is the known load flake the accepted-baseline comments already
annotate (#1603 flap note).

**Lane finding (cargo-mutants 27.1.0):** a bare `--re`/`-F` cannot
exclude StructField-genre mutants — 12 `delete field … from struct …`
mutants across days/pipeline/roster/undo matched *every* probe pattern,
including file-path-anchored ones (`^crates/...roster.rs`). Scoped runs
must therefore pair `--file` with `--re` (the CI shards' spelling);
also note `$`-anchored patterns miss the FnValue genre (`replace fn
with ()` does not end with the function name) — use unanchored
function-name patterns. Filed as a backlog issue for the lane docs.

Checker evidence (pre-Q31/Q32/PR-#1749 snapshot at PR #1740 time):
`scripts/mutation-accepted-check.sh --self-test` exited 0; the checker
over sweep 2's static `all-missed.txt` reported 30 NEW survivors — the
23 domain survivors of §4 (16 verified killed by PR #1740's tests, 7
then awaiting the operator's §6 ruling) plus the 7 UI survivors of §2.
See §7 for the post-Q32 static checker count (98 → 91 `NEW-SURVIVOR`,
zero duplicates, zero new stale entries).

## 9. Pointers

- First sweep report: `.artifacts/reports/2026-11-28-first-complete-mutation-sweep-report.md`
- Family issues: #1600 (presentation/resolver), #1601 (command),
  #1602 (view_state), #1603 (pipeline), #1605 (reconcile), #1606
  (appdata), #1607 (merge), #1609 (recur), #1612 (long tail).
- Lane law: `AGENTS.md` §7 (flaky-triage and acceptance rules),
  `scripts/mutation-accepted-check.sh` (the checker and its self-test).
