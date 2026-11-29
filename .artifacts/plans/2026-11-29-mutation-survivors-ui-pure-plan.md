# Mutation survivors — ui-slint pure modules (#1600, #1602) — plan

Test-only chunk on `test/mutation-survivors-ui-pure`. Kills the surviving
cargo-mutants in `crates/taskboard-ui-slint`'s pure modules that are not
already in `scripts/mutation-accepted.txt` (95 of the 150 total: 37
`presentation.rs`, 4 `resolver.rs`, 54 `view_state.rs`).

Binding rules: TEST-ONLY (no production change); a survivor that turns out
to be a real bug, dead code, or an equivalent mutant is a STOP on that item
— proposed `mutation-accepted.txt` line + proof goes to the PR, never
self-committed. Every mutant run:
`timeout 5400 scripts/memory-gate.sh cargo mutants --in-place --test-tool
nextest --test-workspace=false -p taskboard-ui-slint --file <path>
--timeout-multiplier 2.0`, one file at a time, only while no other
`cargo mutants` process exists.

## presentation.rs (#1600)

| Survivors (lines) | Disposition | Layer / shape |
|---|---|---|
| 1310 `banner_rows` snooze filter `>` | KILL | unit test: snooze ending exactly at `now` yields `snoozed_until: None`; strictly after yields `Some` |
| 1607 `task_menu_subject` `==` | KILL | unit test: open task in detail → `tracked_here` true, `tracking_elsewhere` false; open another task → `tracking_elsewhere` true |
| 2151–2180 `recur_field_flavours` 6 deleted arms | KILL | unit tests: for each field, a valid value under its pattern yields the `Ok` flavour, the same value under a foreign pattern yields `Neutral` (kills each arm deletion) |
| 2215/2216/2218 `weekday_of_slot` arms 2/3/5 | KILL | unit test: slots 0..=6 map to Mon..Sun exactly (slots 2,3,5 are the uncovered ones) |
| 2732 `timer_rows` `>` ×2 | KILL | unit test: future alarm → row present (`==` mutant drops it); effective == now + delivered → row absent (`>=` mutant keeps it) |
| 2775 `timer_chip` `<` | KILL (`==` mutant) | unit test: earlier-effective alarm with the larger id wins the chip; a `==` mutant keeps the first-iterated (larger-id) alarm |
| 2775 `timer_chip` `<`→`<=` | PROPOSED ACCEPTED (equivalent) | `(effective, id)` keys are unique per iteration (distinct alarm ids), so `<=` never differs from `<` |
| 2894 `parse_rule_when` `>` | KILL | unit test: `in 0m` parses to `None` (`>=` mutant accepts a zero duration) |
| 3569 ×2, 3571:73 ×3 `review_window` | PROPOSED ACCEPTED (text-only) | the mutated `total`/suffix arithmetic feeds only the `compared` display string; `empty` depends solely on `compared == 0` |
| 2238 `recur_badge_label` `<=` | PROPOSED ACCEPTED (text-only) | flips which UX copy the paused chip carries (paused-through vs next-in phrase); no empty/non-empty, count, order, or id flips |
| 387 `Direction::of` `<` | KILL | unit test: `Direction::of(TimeDelta::zero())` is `Future` (`<=` mutant says `Past`) |
| 690 `hex_to_hsl` `>=`, 723/732/735/738/740/742 `hsl_to_hex` | PROPOSED ACCEPTED (boundary-equivalent) | the branch boundaries are continuity points of the conversion (`l == 0.5` denominators coincide; `t == 0/1` both fall through to the same segment; `t == 1/6, 1/2, 2/3` endpoints agree); float ulp differences do not survive the ×255 byte quantization — brute-forced over a 1001×1001 `(s, l)` grid, no discriminating output |
| 902 `relative_luminance` `/`→`%` | KILL | unit test: `relative_luminance("ffffff") == 1.0` (`%` mutant yields ~255.0) |
| 8209 `habit_rows` `&&` | KILL | unit test: an open-ended time-log entry of a *different* habit must not mark this habit's row `running_here` |
| 8670/8671 `habit_history_month` ×4 | KILL | unit test: week-period month history for a month whose first day is a Monday — windows[0] == month floor, no window at/after month ceil, count == 5 |
| 8826 `habit_month_flipped` `<` | PROPOSED ACCEPTED (equivalent) | `delta == 0`: both arms apply zero months — identity either way |

## resolver.rs (#1600) — 4 KILLs

- 81:12 delete `!had_pending`: fresh (nothing pending) shift-arrow stroke
  must still resolve through the shift-fold fallback (Shift+Down fresh →
  `Action(Nav…)`; mutant routes only mid-chord).
- 85:21 delete `shift` field / 88:27 `!=`→`==`: the stripped stroke must
  differ from the original and resolve to the walk row (same test shape,
  a fresh shift-bearing stroke over a chain whose unshifted form binds
  NavNextItem/NavPrevItem).
- 110:9 `reset` → `()`: Pending, `reset()`, feed an unbound stroke →
  `Unhandled` (mutant: `Aborted`).

## view_state.rs (#1602) — 53 KILLs, 1 PROPOSED ACCEPTED

Clusters (all unit tests on `ViewState` + the existing `fixture()`
helpers, structural asserts on flow/selection/view/focus state):

| Cluster | Survivors | Shape |
|---|---|---|
| `picker_mut` 1080 | KILL | open a picker child, mutate through `picker_mut`, read back |
| `focused_stack` 1398 | KILL | focused task → its stack; no focus → None |
| `clear_break_rule_cursor` 1516 | KILL | set cursor, clear, read None |
| `rule_walk_owns_stroke` 1585 ×2 | KILL | armed+non-empty roster → true; disarmed → false |
| `switch_plan_pane` 1853 `+`→`-` | PROPOSED ACCEPTED (equivalent) | for pane ∈ {0,1} and direction ∈ {−1,0,1}, `pane + dir` and `pane − dir` land in the same match arm or toggle to the same value (case analysis in PR body) |
| `repair_restored_root` 1887 `!` | KILL | dead habit subject → root swaps to Board; live habit → root stays |
| `step_view` 1941 | KILL | direction 0 steps backward (`>=` mutant steps forward) |
| `board_live` 2078 | KILL | deleted board is not live → normalize/reconcile falls back |
| `step_focus` 2223 | KILL | direction 0 from a middle stack steps backward |
| `today_domain` 2447/2451 | KILL | kiosk mode keeps only the focused board's tasks; anchor tasks never kept |
| `follow_board` 2528 | KILL | following a task on another board retargets board + selected stack |
| `step_stack` 2578 | KILL | direction 0 steps backward |
| `selection_toggle` 2660 | KILL | toggling off the anchor promotes the remaining member; toggling a non-anchor keeps the anchor |
| `extend_selection_walk` 2723 | KILL | extend forward moves focus to the next task and inserts it |
| `reset_selection` 2738 | KILL | selection cleared to default |
| `resize_focused_stack` 3075 `/` | KILL | resize stores `(width / scale).round()` — non-unit scale divides (`*` mutant multiplies) |
| `commit_edit` guards ×4 | KILL | empty title commits nothing for EditTitle(task), CreateBoard, RenameStack, RenameBoard; non-empty commits |
| `begin_capture` 3301 | KILL | capture flow only when the top flow is the expected kind (read the exact `==` at implementation time) |
| `focus_mode_cursor` 3363 | KILL | `visible == 0` is inert (mutant would `rem_euclid(0)`-panic / corrupt) |
| `labels_mount_open` 3507 | KILL | Labels(Task t) mounted over task t's detail → true; over another subject → false |
| `back_review_walk` 3671/3673 ×4 | KILL | Prompts-back lands CarryForward only when carry > 0, else Inbox when inbox > 0, else Entry |
| `walk_tally_note` ×4 | KILL | notes accumulate exactly (filed/moved/left counts, recorded flag) |
| `drag_gap` 4275 | KILL | second identical drag-gap update returns no outcomes (idempotence) |
| `confirm_drag_move` 4309 | KILL | in-place confirm (gap == own idx) dispatches no move command and ends the flow |
| `settle_foreign` 4362 | KILL | two stacked flows: both settle (mutant pops the second silently, losing its settle outcomes) |
| `settle_board_reconcile_preview` 4821 | KILL | settled (Ready) preview re-invocation is inert; wrong board is inert |
| `reconcile` ×22 | KILL | per-arm: selection prune (dead member / dead anchor / emptied), selected_stack fallback, stale subject_stack pop under TaskDetail, CreateStack-all-boards-dead, RenameBoard/ConfirmDelete(Board) current-board guards, ceremony strips' board guards (Archive/Reset/Reconcile ×3 shapes), overlay chain drops (TrackEntries/Labels(Task)/Labels(Board) dead + view-left), `truncate_to(index + 1)` |

## Execution

1. Commit plan (this file).
2. Commit `test(presentation)` + `test(resolver)` (#1600).
3. Commit `test(view_state)` (#1602).
4. Fast gate via `scripts/run-quality-gates.sh cargo nextest run --workspace`
   (background + poll; flock deferral per dispatch law if contended).
5. Mutation measurement per the binding invocation, one file at a time,
   bounded; record measured vs claimed per file in the PR.
6. Stage 3 review, rebase, push, PR (Closes #1600 only if zero remaining;
   likewise #1602), worktree teardown by the dispatcher.
