# Mutation sweep triage — the 2026-12-16 sweep's 36 enforced-family survivors + app-core re-slice

Chunk of issue #1993 (items 1–2; items 3–4 remain). Sweep input: GitHub
Actions run 49837802860, 2026-12-16, complete, `main` @ `ec7afbe24`.
Branch `test/mutation-sweep-triage` (at `origin/main` `8c7e783bf`); plan
`.artifacts/plans/2026-12-17-mutation-sweep-triage-plan.md` (committed
`1caddebc5` before any code or mutants work). Prior-triage format:
`.artifacts/reports/2026-12-01-second-complete-mutation-sweep-report.md`.

## 1. Relocation (ec7afbe24 → 8c7e783bf)

All 36 relocated by description via the sanctioned scoped spelling
(`scripts/memory-gate.sh cargo mutants --list --file <path> --re '<fn>'`):

- `days.rs`, `merge.rs`, `command.rs`, `presentation.rs`,
  `view_state.rs`: byte-identical coordinates to the issue's.
- `undo.rs`: uniform **+8** (2127→2135, 2217→2225, 2454→2462, 2584→2592,
  3305→3313, 3330→3338, 3352→3360), each read and verified at its new
  coordinate.

## 2. Verdict tally

| verdict | count | scoped-run verification |
|---|---|---|
| killed by new test | 30 | all 30 verified caught (§6.1; stage 2's 29 + the stage-3 kill of `view_state.rs:2621:77`, §3/§5b) |
| proposed-equivalent / unreachable (operator to rule) | 6 (§4) | all 6 verified as their scope's only misses (§6.1) |
| real bug (production fix landed) | 2 (§5 keyboard landing, §5b pointer twins — the stage-3 extension) | failing-on-clean-code demonstration + full package run |
| unresolved | 0 | |

30 + 6 = 36. Every one of the 36 has run-level ground truth: each kill
claim verified caught by a scoped mutants run; each accept proposal
verified as the ONLY miss in its run's scope (plus its proof sketch).

Per-survivor table: §3. The accept-list proposals, verbatim: §4.

## 3. Per-survivor verdicts (coordinates at `8c7e783bf`)

Legend: **K** = killed by a new typed test (name cited); **A** =
proposed-accept (§4 carries the entry verbatim; NOT applied to
`scripts/mutation-accepted.txt`).

### `domain-behavioural` — days.rs `today_sections_with_horizon`

| survivor | verdict | evidence |
|---|---|---|
| `days.rs:387:39 > → >=` | A | equivalent: `horizon_on` at horizon 0 gates an empty half-open band — `horizon_end == end` (days.rs:388–390), the candidate filter `s >= end && s < horizon_end` (days.rs:409–410) is unsatisfiable, so the block is a no-op for every input; negative horizons fail `>=` like `>`. Verified MISSED by the scoped run in §6 |
| `days.rs:410:55 && → ||` | K | `a_duedate_at_the_horizon_ceiling_is_not_upcoming` — the plan's equivalence hypothesis was WRONG and the scoped run refuted it: the `||` mutant's extra disjunct matters on the BEYOND side, not the below side — a duedate ≥ `horizon_end` passes the original's `d >= end && d < horizon_end` as FALSE but the mutant's `d >= end || …` as TRUE, so the ceiling task (duedate == `horizon_end`) lands in Upcoming under the mutant and the ceiling assertion kills it. The plan's below-side analysis (duedate < end unreachable at line 410) is correct but moot — recorded here because the same wrong-side trap is worth flagging for future equivalence claims |
| `days.rs:410:61 < → <=` | K | `a_duedate_at_the_horizon_ceiling_is_not_upcoming` (days.rs) — the band's ceiling instant is excluded; the existing half-open pin (days.rs:1444) only exercises the scheduled leg |

### `domain-data` — merge.rs / undo.rs / command.rs

| survivor | verdict | evidence |
|---|---|---|
| `merge.rs:1294:29 |= → &=` (`fold_time_entries`) | K | `fold_a_won_start_leg_from_a_lost_row_still_reports_the_upsert` — the walk-1 shape (row duel lost, start leg wins) must still report the upsert with the max rank (merge.rs:1313–1319); existing tests dropped the `TrackingFoldChanges` return |
| `merge.rs:1430:29 |= → &=` (`fold_habit_time_entries`) | K | `fold_habit_time_a_won_start_leg_from_a_lost_row_still_reports_the_upsert` — the habit-log twin (merge.rs:1449–1452) |
| `undo.rs:2135:14 guard *pre_id == habit → true` | K | `the_pause_restore_resolves_only_the_addressed_habits_pre_image` — a foreign habit's pre-image refuses with `NothingToUndo`; under the mutant it restores the foreign pause triple |
| `undo.rs:2225:5 habit_time_entry_stamp_guard → Ok(())` | K | `a_reopened_habit_entry_edited_since_refuses_the_reopen_undo` — the habit-log twin of the task guard's pin (undo/tests.rs:6857); a moved `updated_at` refuses `TargetNoLongerInvertible{UpdatedAt}` |
| `undo.rs:2462:71 < → >` (`DeletedStack` stack leg) | K | `undo_of_a_deleted_stack_succeeds_when_the_tombstone_advanced` — the guard is a floor, not equality (2026-12-14 law, undo.rs:2440–2444): a stack tombstoned strictly ABOVE the recorded stamp still undoes. Equality does NOT distinguish `<` from `>`, which is why the existing pins missed it |
| `undo.rs:2592:63 < → >` (`DeletedBoard` label leg) | K | `undo_of_a_deleted_board_succeeds_when_a_child_labels_tombstone_advanced` — same floor law at the label child; the composite restore must keep `RestoreLabel` |
| `undo.rs:3313:22 guard *pre_id == id → true` (`ReopenTimeEntry`) | K | `the_reopen_restore_resolves_only_the_addressed_rows_pre_image` — a foreign entry's pre-image refuses with `NothingToUndo` |
| `undo.rs:3338:22 guard *pre_id == id → true` (`ReopenHabitTimeEntry`) | K | `the_habit_reopen_restore_resolves_only_the_addressed_rows_pre_image` — the habit-log twin |
| `undo.rs:3360:17 delete arm PreImage::TimeEntry{id, ..}` (`RestoredTimeEntryVerbatim`) | K | `undo_of_a_verbatim_restore_redeletes_the_restored_row` — the totality row's law: a line carrying `RestoreTimeEntryVerbatim` inverts to `DeleteTimeEntry{id}` (undo.rs:3352–3371); arm deletion answers `NothingToUndo` |
| `command.rs:1079:27 || → &&` (`task_reorder_plan`) | A | unreachable: the ONLY call site is `TaskMoveUp`/`TaskMoveDown` (command.rs:1898) whose mint is `position − 1` or `position + 2` (command.rs:1890–1894) — both strictly off the mover's own edges, so the gate is false for every reachable input. The in-place-drop pin (command.rs:6435) exercises the `TaskReorder` alias, which delegates to `move_tasks_to_gap_plan`, never this gate |
| `command.rs:1079:49 + → *` | A | same unreachable gate: `position * 1 == position` only duplicates the dead first condition |
| `command.rs:1918:41 && → ||` (`TaskReorder` row source) | K | `task_reorder_resolves_over_the_movers_own_stack_only` — a live task on ANOTHER stack must not inflate the mover's position; under the mutant the excluded-gap translation lands the mover below the crossed row (`Applied`) where the original holds the identity splice (`no_op()`) |
| `command.rs:3539:43 != → ==` (`ReopenTimeEntry` ops) | K | `reopen_time_entry_flushes_every_task_the_close_all_touched` — the `StartTracking` flush shape (one op per touched task, target last, command.rs:3534–3541): the close-all victim on another task keeps its flush op; the mutant drops it |

### `ui-pure` — presentation.rs / view_state.rs

| survivor | verdict | evidence |
|---|---|---|
| `presentation.rs:2496:27 < → <=` (`recur_pause_standing`) | K | the ceiling-instant pin in `recur_pause_standing_keys_on_the_span` — `now == span.until` is inert |
| `presentation.rs:2522:16 < → ==` (`recur_badge_label`) | K | `the_span_pause_phrase_keys_on_the_half_open_gate` — the standing/lapsed renderings are distinct classes; the mutant renders the lapsed class for a standing span |
| `presentation.rs:2522:16 < → >` | K | same test |
| `presentation.rs:2522:16 < → <=` | K | same test's ceiling leg: `now == span.until` renders the lapsed class (day-granularity determinism) |
| `presentation.rs:9420:21 && → ||` (`snooze_span_phrase`) | K | the ladder distinctness test extended with 1500 min (25 h): the coarsest EXACT unit law — the mutant day-buckets it to the 1440 label and the set collides |
| `presentation.rs:9438:13 >= → <` (`timer_preset_phrase`) | A | class-a text producer whose arms differ only in the number inside the label; both the original and mutant label functions are injective over distinct inputs, so the suite's distinctness/presence patterns cannot see the flip, and the label's only consumer is the model's 1:1 mapping (models.rs:891) — no re-parse. A kill would assert label text (AGENTS.md §5) |
| `presentation.rs:9439:26 / → *` | A | same class: `hours * 60` changes only the number inside the label |
| `presentation.rs:9475:9 || → &&` (`label_surface_contrast_low`) | K | the invalid-surface pin in `label_surface_contrast_low_flags_below_three_to_one` — a 6-char non-hexdigit surface must answer `false` (the documented contract, presentation.rs:9469); the mutant gates past the check and panics in `relative_luminance` (`u8::from_str_radix(…).expect`, presentation.rs:961) |
| `presentation.rs:9479:38 < → <=` | A | distinguishable only by a valid hex pair whose f64 contrast ratio computes to exactly 3.0: exhaustive 256×256 gray-lattice scan — zero hits (closest 3.000004265562698 at `242424`/`6d6d6d`); black pairs reduce to an exact-0.1 relative luminance that no 8-bit triple reaches (targeted reduction over the 16.7M grid); sRGB 2.4-power luminances are irrational. The `<=` arm is unreachable on the representable input grid. Stage 3 upgraded the proof to an EXHAUSTIVE full-grid scan — all 16 777 216 valid colours, zero exact-3.0 pairs (§4's entry carries the method) |
| `presentation.rs:9957:5 audio_posture_note → "xyzzy"` | K | `the_enabled_posture_renders_no_caption_note` — the Enabled posture renders NO note (the ruled silence, presentation.rs:9959); presence/absence only, never the sentences |
| `presentation.rs:616:5 board_delete_redo_caption → "xyzzy".into()` | K | `the_redo_caption_binds_the_armed_boards_title` — the #1659 wire law: two different armed titles render two different captions (input-sensitivity distinctness, never wording) |
| `presentation.rs:1641:42 > → >=` (`tracking_chip`) | K | `tracking_chip_resolves_an_identical_rank_to_the_task_entry` — the duel is STRICT: an identical `(start, id)` rank lands on the task entry; existing tests never tie both fields |
| `presentation.rs:2011:19 < → <=` (`pause_span_posture`) | K | `an_empty_span_is_inert_at_its_own_instant` — `PauseSpan` is invariant-free (habit.rs:518–526): the empty span (`from == until`) at its own instant is `None`, never `Scheduled` |
| `view_state.rs:2619:13 delete Habit arm` (`row_carries`) | K | `a_habit_focused_walk_retargets_when_the_habits_section_collapses` — the retarget law over the habit family; arm deletion reads `previous_position: None` and never retargets |
| `view_state.rs:2620:13 delete BreakRule arm` | K | `a_roster_focused_walk_clears_when_the_timers_section_collapses` — the roster family (§5's bug surfaced writing this test) |
| `view_state.rs:2619:77 == → !=` | K | `the_habit_walks_retarget_lands_the_nearest_remaining_row` (stage 3) — the plan's A-classification and stage 2's equivalence proof were BOTH refuted: the proof's clamp argument ("both positions exceed the `min(pos, len−1)` cap") holds only while NO rows follow the collapsed family in `today_rows` order (tasks, then habits, then roster, view_state.rs:2701–2720). With ≥ 2 break-rule rows present (desktop, Timers expanded), the retarget fires with remaining roster rows after the tasks: original `position()` = the cursor habit's index T, mutant's first `!=` match = the NEXT habit at T+1, and `focused_rows.get(min(·, T+R−1))` lands roster[0] vs roster[1] respectively — a typed `WalkFocus::roster` difference. Stage 2's scoped run missed it because its fixture carried no break rules (R = 0 → the cap clamps both positions to the same task) |
| `view_state.rs:2625:20 == → !=` | K | the roster-retarget test |
| `view_state.rs:2633:9 clear_today_walk → ()` | K | the roster-retarget test's retarget leg exercises the landing write whose cursor demotion the clear branch depends on; the clear branch itself is pinned by `the_walk_landing_clears_both_twin_cursors` + the roster test's end state |
| `view_state.rs:2715:19 && → ||` (`today_rows` Timers gate) | K | `the_kiosk_walk_never_carries_the_break_rule_roster` — the kiosk roster absence (R-2's read-side guard) |
| `view_state.rs:5477:52 && → ||` (`reconcile` targeted redo leg) | K | `the_targeted_redo_strip_disarms_when_only_half_the_pair_is_published` — the armed subject is the exact `(entry, board)` pair (view_state.rs:5460–5466); a one-half branch match must disarm; the positive control keeps the exact pair armed |

## 4. Proposed `scripts/mutation-accepted.txt` entries (verbatim, FOR THE OPERATOR)

NOT applied — accept-list edits are the operator's alone (chunk scope).
The entries follow the file's exact one-line format, with coordinates at
the CURRENT tree (post-chunk — the coordinates the next complete sweep's
`missed.txt` will carry). Only days.rs:387:39, command.rs:1079:27/49
are unchanged from the sweep's coordinates; the presentation.rs entries
carry this chunk's shifted coordinates.

**The matching rule (stage-3 correction — this draft's earlier
"normalizes line numbers away" claim was WRONG):**
`scripts/mutation-accepted-check.sh` matches byte-for-byte on the whole
comment-stripped line — `file:LINE:COL: description` INCLUDED
(`parse_entries` strips only leading/trailing whitespace and `#…`
comments, then `comm -23` compares; the workflow pins this contract at
`.github/workflows/mutation-testing.yml:363` — "matched byte-for-byte by
the accepted-baseline checker" — and the checker's own self-test case
"partial overlap is a new survivor" proves differing line numbers do not
match). Stale line numbers are therefore NOT harmless: the 15 existing
presentation.rs entries in this chunk's +77 region (old lines 8809,
8898, 9343–9353, 9364, 9377) drift to +77 and would read as
NEW-SURVIVOR on the next ui-pure sweep. Applying this list MUST also
rewrite those 15 numbers (each +77: 8886, 8975, 9420–9430, 9441, 9454),
the list's own 2026-12-14 "line carry" procedure (numbers rewritten,
entries byte-identical otherwise). No other file's existing entries
drift: view_state.rs's highest accepted line is 1952 (below the +2
region), undo.rs was not touched at all (this chunk's undo tests live in
the separate `src/undo/tests.rs`), command.rs's highest accepted line is
3975 (both inserts at 6461+/11852+ are below it), merge.rs's highest is
2508 (inserts at 7088+), days.rs has none.

Six entries (was seven: the `view_state.rs:2621:77` proposal is
WITHDRAWN — refuted and killed, §3):

crates/taskboard-domain/src/days.rs:387:39: replace > with >= in today_sections_with_horizon # equivalent (class c): operator ruling pending #1993 2026-12-17 — horizon_on at an exactly-zero horizon gates a block that admits nothing: horizon_end == end (days.rs:388–390), the candidate filters `s >= end && s < horizon_end` / `d >= end && d < horizon_end` (days.rs:409–410) form the empty half-open band, so `candidate` is None for every input and the mutant only flips the flag where the gated block is a no-op; negative horizons fail `>=` exactly like `>` — issue #1993
crates/taskboard-domain/src/command.rs:1079:27: replace || with && in task_reorder_plan # equivalent (class c): operator ruling pending #1993 2026-12-17 — the gate is unreachable at the only call site: TaskMoveUp/TaskMoveDown mint `target = position − 1` or `target = position + 2` (command.rs:1890–1898), both strictly off the mover's own edges, so `target == position || target == position + 1` is false for every reachable input; the in-place-drop pin (command.rs tests::task_reorder_gap_grammar_clamps_and_no_ops_in_place) exercises the TaskReorder alias, which delegates to move_tasks_to_gap_plan and never reaches this gate — issue #1993
crates/taskboard-domain/src/command.rs:1079:49: replace + with * in task_reorder_plan # equivalent (class c): operator ruling pending #1993 2026-12-17 — same unreachable gate as the || sibling: `position * 1 == position` only duplicates the dead first condition for the TaskMoveUp/TaskMoveDown mint (command.rs:1890–1898, targets strictly off the own edges) — issue #1993
crates/taskboard-ui-slint/src/presentation.rs:9515:13: replace >= with < in timer_preset_phrase # equivalent (class c): operator ruling pending #1993 2026-12-17 — the two arms differ only in the number inside the label, and the mutant's hour branch admits only mins < 60 multiples of 60 — for u32 that is mins == 0 alone, which the ONLY producer of the input excludes: `TimerPresets::new` rejects zero ("1..=1440", settings.rs:608–624), so the mutant is value-identical at every REACHABLE input; the label's only consumer is the model's 1:1 mapping (models.rs:891) with no re-parse, and a kill over the function's full u32 domain would have to assert label text, which AGENTS.md §5 forbids — issue #1993
crates/taskboard-ui-slint/src/presentation.rs:9516:26: replace / with * in timer_preset_phrase # equivalent (class c): operator ruling pending #1993 2026-12-17 — same class-a text producer as the >= sibling: `hours * 60` changes only the number inside the label (60 → a distinct label, no collision), every sample set stays distinct under the mutant, and there is no re-parse consumer (models.rs:891) — unassertable without pinning the wording — issue #1993
crates/taskboard-ui-slint/src/presentation.rs:9556:38: replace < with <= in label_surface_contrast_low # equivalent (class c): operator ruling pending #1993 2026-12-17 — distinguishable only by a valid hex pair whose f64 contrast ratio computes to exactly 3.0: an EXHAUSTIVE full-grid scan (stage 3) over all 16 777 216 valid colours found zero pairs at exactly 3.0 — for each distinct lower luminance the sorted-window search enumerated every candidate within 16 ulps of 3 × (lo + 0.05) and evaluated the production op order (channel/255, `c <= 0.03928` branch, powf 2.4, 0.2126/0.7152/0.0722 left-associated sum, `(hi+0.05)/(lo+0.05)` division) exactly; the sub-family results agree (256×256 gray lattice: zero, closest 3.000004265562698 at 242424/6d6d6d; black pairs: an exact-0.1 luminance no 8-bit triple reaches) — the `<=` arm is unreachable on the representable input grid, no NaN exists (lo ≥ 0 always) — issue #1993

## 5. Real bug found and fixed (production change)

**`focus_today_row` left a stale roster cursor behind on task/habit
landings** (`crates/taskboard-ui-slint/src/view_state.rs`, fix commit
`b17699e10`). The Task and Habit arms cleared each other but never
`break_rule_cursor`, so any landing on a task or habit row while a
roster cursor was armed left BOTH families set — violating the
documented exclusivity law twice over (`WalkFocus`'s "the fields are
mutually exclusive while the walk sits on a today row",
view_state.rs:49–52, and the landing write's own doc "the twin cursor
clears on every landing, whichever half moves", view_state.rs:2460–2462).
`walk_focus()` then reported two families at once and the roster
highlight model (models.rs:1543) read the stale K4 cursor. Surfaced by
the roster-collapse kill test failing on CLEAN code (the triage's
BreakRule-arm mutants pointed at the law's home); fixed by clearing
`break_rule_cursor` in the Task and Habit arms, pinned by
`the_walk_landing_clears_both_twin_cursors` (all three landings, lowest
layer). No existing test pinned the stale state; the full ui package run
passes with the fix.

Stage-3 scrutiny of the fix: all four `focus_today_row` call sites were
read (the step-walk's entry landing and advance view_state.rs:2434/2453,
`jump_focus`'s first/last view_state.rs:2544, the toggle stranded
retarget view_state.rs:2609) — none relies on the roster cursor
surviving a task/habit landing; the retarget path is the fix's
beneficiary (the retarget's own contract is that the cursor never
survives its section's collapse). The user-visible effect is exactly
the documented law: landing on a task/habit no longer keeps a
break-rule cursor/highlight armed (the Timers K4 highlight drops;
`BreakRuleRemoveArm` answers the typed cursorless refusal until a
roster row is landed again). Zero goldens touched.

## 5b. Real bug found by the stage-3 review, fixed (production change)

**The landing write's POINTER twins kept the same stale roster cursor**
(same file, stage-3 commit). `activate_today_row` and
`activate_habit_row` are documented as the exclusivity law at the click
seam — "the walk's own twin of the stepper's landing write" and
"`focus_today_row`'s Habit arm verbatim" (view_state.rs:2765–2767,
2774–2776) — but neither cleared `break_rule_cursor`, so a pointer
landing on a task/habit row (today-row click, habit-row click) left the
stale roster cursor armed exactly as §5's keyboard bug did. Reachable
from shipped seams: the Timers break-row click arms the cursor
(adapter/seams/timer.rs:164), then a today task/habit click strands it.
Stage 2's fix also made both twins' doc claims ("verbatim") false. Fixed
by clearing `break_rule_cursor` in both twins (their doc comments now
match the arms they mirror), pinned by
`the_pointer_landings_demote_the_roster_cursor_too` (lowest layer).
Same user-visible category as §5 — a pointer landing no longer keeps a
stale roster highlight armed — the documented law, not new design.

## 6. Verification evidence (scoped mutants runs)

### 6.1 Completed runs (12 runs, 2026-12-17 12:34–14:10 UTC)

All through `scripts/mutants-gate.sh --in-place --timeout-multiplier 2.0
--test-tool nextest --test-workspace=false -p <pkg> --file <path> --re
'<pattern>'`, sequential, tree committed before every run, `mutants.out`
deleted after, `git grep "changed by cargo-mutants" -- crates` empty and
`git status --porcelain` clean at the end. Raw log:
`/var/tmp/mutants-verify/results.log` (session scratch; the per-run
`missed-*.txt` copies carry the evidence quoted below). Every kill test
also passes on clean code (the nextest runs in §8).

| run (scope: `--file` + `--re`) | mutants | caught | missed (as triaged) |
|---|---|---|---|
| days.rs: `> → >=` ∨ `&& → ||` ∨ `< → <=` in today_sections_with_horizon | 12 | 11 | **1** — `387:39 > → >=` (§4 accept). Verifies kills 410:55 + 410:61 (410:55's kill REFUTES the plan's equivalence hypothesis — the `||` mutant leaks duedates ≥ `horizon_end` into Upcoming, caught by the new ceiling task) |
| merge.rs: `|= → &=` in fold_time_entries ∨ fold_habit_time_entries | 4 | 4 | 0 — kills 1294:29 + 1430:29 verified |
| undo.rs: the two resolution guards + habit_time_entry_stamp_guard + the two `< → >` + the TimeEntry delete-arm | 22 | 20 (+2 unviable) | 0 — kills 2135:14, 2225:5, 2462:71, 2592:63, 3313:22, 3338:22, 3360:17 verified. (The 2 unviable are the WalkMirror::seed StructField mutants every `--re` drags in — the #1739 caveat; not compile-viable, no escape) |
| command.rs: `in task_reorder_plan` | 12 | 10 | **2** — `1079:27 || → &&` + `1079:49 + → *` (§4 accepts; the unreachable-gate proof's ground truth) |
| command.rs: `&& → ||` in plan_command, shards 0–2 | 57 | 47 (+10 unviable) | 0 — kill 1918:41 verified, no regression among the 46 already-caught siblings |
| command.rs: `!= → ==` in plan_command | 20 | 20 | 0 — kill 3539:43 verified |
| presentation.rs: `< → <=` in recur_pause_standing | 3 | 3 | 0 — kill 2496:27 verified |
| presentation.rs: `< → ==/ >/ <=` in recur_badge_label | 5 | 5 | 0 — kills 2522:16 ×3 verified |
| presentation.rs: `&& → ||` in snooze_span_phrase | 4 | 4 | 0 — kill 9420:21 verified (the 1500-minute sample) |
| presentation.rs: `in timer_preset_phrase` | 6 | 4 | **2** — `9515:13 >= → <` + `9516:26 / → *` (§4 accepts — at their CURRENT-tree coordinates; the plan's 9438/9439 shifted +77 by this chunk's test inserts above the function, see §8) |
| presentation.rs: `|| → &&` in label_surface_contrast_low | 5 | 5 | 0 — kill 9475:9 verified (the invalid-surface pin: the mutant panics in `relative_luminance` instead of returning false) |
| presentation.rs: `< → <=` in label_surface_contrast_low | 3 | 2 | **1** — `9556:38` (§4 accept; old 9479:38, +77) — the equivalence ground truth |
| presentation.rs: `in audio_posture_note` | 2 | 2 | 0 — kill 9957:5 verified |
| presentation.rs: `in board_delete_redo_caption` | 2 | 2 | 0 — kill 616:5 verified |
| presentation.rs: `> → >=` in tracking_chip | 3 | 3 | 0 — kill 1641:42 verified |
| presentation.rs: `< → <=` in pause_span_posture | 4 | 4 | 0 — kill 2011:19 verified |
| view_state.rs: `in ViewState::clear_today_walk` | 4 | 4 | 0 — kill 2633:9 verified |
| view_state.rs: `&& → ||` in ViewState::today_rows | 5 | 5 | 0 — kill 2715:19 verified |
| view_state.rs: `&& → ||` in ViewState::reconcile | 9 | 6 (+3 unviable) | 0 — kill 5477:52 verified |
| view_state.rs: `in ViewState::row_carries` | 10 | 9 | **1** — `2621:77 == → !=` (stage 2 reclassified to §4 accept; **stage 3 REFUTED that classification and KILLED it**, see §3 and the stage-3 runs below — the roster twin 2625:20 among the caught, the asymmetry argument that survives) |

**Stage-3 verification runs (2026-12-17 evening).** All six surviving
§4 entries' exact `file:line:col: description` re-verified against the
post-chunk tree via `scripts/memory-gate.sh cargo mutants --list --file
<path> --re '<fn>'` — all byte-exact (days.rs:387:39, command.rs:1079:27
+ 1079:49, presentation.rs:9515:13 + 9516:26 + 9556:38; the withdrawn
view_state.rs:2621:77 equally confirmed at its coordinate before the
kill). The `view_state.rs:2621:77` accept proposal was refuted by code
reading (roster rows after the collapsed family break the clamp
argument, §3) and then killed by
`the_habit_walks_retarget_lands_the_nearest_remaining_row`:

| stage-3 run (scope: `--file` + `--re`) | mutants | caught | missed |
|---|---|---|---|
| view_state.rs: `in ViewState::row_carries` (post-`8ee774daf`) | 12 | **12** | **0** — `2621:77 == → !=` now CAUGHT by the retarget kill test; the 11 siblings stay caught (run log: "12 mutants tested in 42m: 12 caught") |
| view_state.rs: `activate_today_row` scope (the §5b fix's added lines) | 6 | 5 (+1 unviable) | **0** — the demotion statements' mutants caught by `the_pointer_landings_demote_the_roster_cursor_too`; the function's FnValue replacement (`vec![Default::default()]`) unviable (the #1739 genre) |
| view_state.rs: `activate_habit_row` scope (the §5b fix's added lines) | 6 | 5 (+1 unviable) | **0** — the same shape as the activate_today_row run: the demotion statements' mutants caught, the function's FnValue replacement unviable |

The activate_* rows verify the §5b production lines introduce no new
survivors (their only viable mutants are the demotion statements'
deletions, caught by `the_pointer_landings_demote_the_roster_cursor_too`;
the functions' FnValue replacements are unviable, the #1739 genre).

### 6.2 Suite mechanics

21 scopes ran in total, sequential, one mutants process at a time,
tree committed before every run and verified clean after (two batch
runs were killed mid-`Build` when the box fell below the memory floor
under a parallel agent's suite — the memory-gate preflight refused
correctly twice; every affected scope was re-run individually after
the box recovered, 12:34–18:35 UTC). The unviables are the
StructField-genre mutants every `--re` drags in (the #1739 caveat) —
not compile-viable, no escape. Zero unexpected misses anywhere: no
regression, no tautological kill.
## 7. The app-core re-slice (#1993 item 2)

`.github/workflows/mutation-testing.yml` SPECS row: `app-core|22|…` →
`app-core|32|…` (commit `6e2981345`); selector args untouched; only the
sizing comment and the row changed.

Justification from the sweep data (run 49837802860): 22 slices × ~153
mutants (3359 listed); 19 finished at 2h05–2h35 (≤ 155 min ⇒ ≤ ~51
s/mutant incl. overhead); slices 20–22 (the source-order tail — the
heaviest test closures) were killed at ~2h30–2h40 without a report, so
the tail's true per-mutant cost is bounded only below (> ~53 s/mutant at
the kill point). Planning bound: **100 s/mutant** (an explicit 2× safety
factor over the observed finished average — the honest envelope one
kill data point supports), **+25 min overhead** (the workflow's standard
figure, consistent with app-pdf's measured sizing). Per-shard: 3359/32 ≈
105 mutants × 100 s ≈ 175 min + 25 = **~200 min** vs the 204-min budget
(240 − the 15 % sizing bar) ⇒ 16.7 % headroom ✓.

- Expected per-shard time after the change: **~200 min worst-case bound**
  (the observed finished slices suggest ~100–140 min typical).
- Total workflow shards: 12+18+1+31+1+1+2+3+3+32 = **104** (was 94).
- Total-statement consistency: `docs/testing_strategy.org` §13 states
  the family LIST and the 240-min cap but NO shard total (checked) — the
  workflow's SPECS arithmetic comment is the only live sizing record and
  carries the re-slice note. Dated artifacts (the lane-redesign plan)
  are historical and untouched.
- Accepted cost: 10 extra full-chain baseline builds per complete sweep;
  a killed tail instead voids the whole sweep's delta value (no swept
  markers ⇒ the baseline ref refuses to advance, the #1480 contract) —
  over-sizing is the cheap error direction.

## 8. Gates, commits, shifted pins

**Gates — ALL GREEN.** `cargo fmt --all -- --check` + `cargo clippy
--workspace --all-targets -- -D warnings`: green on every commit via
the pre-commit hooks (six hook runs, each gate-wrapped). The three
suite gates ran after the box recovered (2026-12-17 14:47–15:05 UTC):

- `scripts/run-quality-gates.sh cargo nextest run --workspace` → exit 0,
  **7178 tests run: 7178 passed**, 65 skipped (16 min wall);
- `scripts/memory-gate.sh cargo test --doc --workspace` → exit 0;
- `scripts/memory-gate.sh cargo deny check` → exit 0.

Clean-code evidence for every touched test on top: the targeted nextest
runs passed (domain: 13/13; ui: 128/128 incl. the us3 families).
Zero golden-image changes (no goldens touched).

**Shifted pins.** `scripts/mutation-accepted.txt` NOT edited (zero
edits, zero renames). Line-shift report for the dispatcher: this
chunk's test inserts shift presentation.rs lines as follows
(`git diff 8c7e783bf..HEAD` hunk origins) — every accepted
presentation.rs entry in these regions drifts by:

Per-hunk net deltas (`git diff 8c7e783bf..HEAD`, old-file coordinates;
measured ground truth anchors the +77):

| old line range | cumulative shift | cause |
|---|---|---|
| ≤ 8145 | 0 | (all mutant sites above the test modules: 616, 1641, 2011, 2496, 2522 are UNSHIFTED) |
| 8146–8435 | +67 | the recur-badge span-gate test |
| 8436–9437 | +77 | + the empty-span posture test (MEASURED: timer_preset_phrase 9438→9515, 9439→9516) |
| 9438–13607 | +77 | (unchanged through the timer region) |
| 13608–13682 | +133 | + the tracking-chip tie test |
| 13683–13837 | +137 | + the contrast invalid-surface pin |
| 13838–14216 | +140 | + the ladder 1500 sample (net +3: one array line replaced) |
| 14217–14243 | +152 | + the audio note silence test |
| 14244–end | +182 | + the caption module |

view_state.rs: **+2 for old lines ≥ ~2470** (the §5 fix's two inserted
`break_rule_cursor = None` lines — mutant sites 2619/2620/2625/2633/
2715/5477 shift to 2621/2622/2627/2635/2717/5479), **+201 for old lines
≥ ~11355** (the file-tail test block; below every mutant site). The
domain files' accepted entries are all above this chunk's test inserts
(days.rs tests at 1475+, merge.rs at 7090+, undo/tests.rs at 9912+,
command.rs at 6464+ — each entry's line sits before the insert region
in its file) → the domain accepted entries are UNSHIFTED ✓.

No accepted entry's TEXT or COLUMN changes — only line numbers drift in
the listed regions. **The matching rule (stage-3 correction — an
earlier draft of this section claimed the checker "normalizes line
numbers away", which is FALSE):** `scripts/mutation-accepted-check.sh`
matches byte-for-byte on the whole comment-stripped mutant name,
`file:LINE:COL: description` INCLUDED (`parse_entries` strips only
whitespace and `#…` comments, then `comm -23` compares the sorted
lines); the workflow states the same contract
(`.github/workflows/mutation-testing.yml:363` — "matched byte-for-byte
by the accepted-baseline checker") and the checker's self-test
("partial overlap is a new survivor") proves differing line numbers do
not match. Stale numbers are therefore NOT harmless, and the shift
above is NOT purely editorial:

- **15 EXISTING presentation.rs entries drift by +77** (old lines 8809,
  8898, 9343–9353, 9364, 9377 → 8886, 8975, 9420–9430, 9441, 9454).
  Applying this chunk's §4 list to `scripts/mutation-accepted.txt` MUST
  rewrite those 15 numbers in the same edit (the list's own
  2026-12-14 "line carry" procedure: numbers rewritten, entries
  byte-identical otherwise), or the next ui-pure sweep fails on them
  as NEW-SURVIVORs.
- No other file's existing entries drift: days.rs has no accepted
  entries; merge.rs's highest accepted line is 2508 (inserts at
  7088+); undo.rs was NOT modified at all — this chunk's undo tests
  live in the separate `src/undo/tests.rs` file (an earlier draft of
  this section reasoned about undo.rs-internal inserts; the
  unshifted conclusion stands for the simpler reason); command.rs's
  highest accepted line is 3975 (inserts at 6461+/11852+, deeper in
  the file); view_state.rs's highest accepted line is 1952 (below the
  §5/§5b +2 region at ~2470).

Commits (this branch — SHAs are the POST-rebase spellings: the branch
was cut at `8c7e783bf`, and the stage-3 rebase onto `origin/main`
(`48cc1cb80` + `dac1a6ec1`, docs-only upstream) rewrote every hash;
messages and diffs are unchanged):

- `c852fa8a7` docs(artifacts): the chunk plan
- `7cfc0b84f` test(domain): the 11 domain kills
- `b17699e10` fix(ui): the walk-landing exclusivity fix (+ pins)
- `be1afe9ab` test(ui): the presentation kills
- `6e2981345` ci(mutation): the app-core re-slice
- `3087f248c` / `902682f37` docs(artifacts): the triage report
- `8ee774daf` fix(ui): the pointer twins demote the roster cursor too —
  the stage-3 §5b fix + the §3 `row_carries` kill test
- (this report's stage-3 corrections: the commit this file lands in)

`scripts/mutation-accepted.txt`: NOT edited — the full pin analysis is §8.

## 9. What was not done (out of scope, per the chunk)

- Item 3: measurement-window triage of `app-core`, `sync-files-nextcloud`,
  `sync-nextcloud`, `sync-files`, `storage-sqlite` survivors (377 + 102 +
  46 + 12 + 30) — the later wave that also flips `measure` → `enforce`.
- Item 4: the complete re-sweep + baseline ref.
- No `measure → enforce` flip, no `scripts/mutation-accepted.txt` edit,
  no push/PR (the dispatcher owns the PR, CI watch, and teardown).

## 10. Pointers

- Issue: #1993 (the sweep's coordinates, `ec7afbe24`).
- Plan: `.artifacts/plans/2026-12-17-mutation-sweep-triage-plan.md`.
- Prior triage: `.artifacts/reports/2026-12-01-second-complete-mutation-sweep-report.md`.
- Lane law: `docs/testing_strategy.org` §13; `scripts/mutants-gate.sh`;
  `scripts/mutation-accepted-check.sh`.
