# Date Editor Focus-Steal Latch — Implementation Plan (#1854)

- **Date:** 2026-12-20
- **Branch:** `fix/ui-date-editor-focus-steal-latch`
- **Worktree:** `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-ui-date-editor-focus-steal-latch`
- **Issues:** `#1854` (closes it at merge); originating ruling context `#1829`
- **UX Journey Plan (normative):**
  `.artifacts/plans/2026-12-04-m3b-overlay-stacking-contract-ux-plan.md` —
  US-1 ("editor + picker (the re-anchored pair)", plan §4 story table at
  line 373) owns the editor unit whose walk/settle journey this chunk
  repairs. This is a **bug fix, not a new capability** (AGENTS §7 trigger
  rule; `docs/ux_planning.org` §1): the verbs and steps are unchanged, the
  fix corrects one outcome of an already-ruled journey, so no new UX plan
  is written and the accepted plan is not edited. The #1829 walk cells this
  chunk extends were ruled on issue #1829 (operator ruling 2026-12-12,
  "PR #1855 as reviewed") and their journeys bind the `us1_` family of
  this plan. Secondary context (untouched by the fix):
  `.artifacts/plans/2026-11-16-task-detail-editor-ux-plan.md` US-2/D-6
  owns the intra-picker time-field click arm.
- **Origin:** `#1854`, filed from the #1829 stage-3 review; found
  pre-existing on `origin/main`.
- **Worktree HEAD at planning:** `a33b4aaa4` = `origin/main` tip.

---

## 1. Scope

Exactly the #1854 bug: the one-shot `focus_steal` latch, armed at
`apply_picker_key`'s entry for **every** picker key (including the
keyboard-only ones), survives grid-phase exits that run through neither
consuming funnel (`settle_date_editor` / `drop_date_picker`) and swallows
the NEXT genuine settle once — the "click does nothing" moment. Two
reachable shapes, both fixed here:

1. **Grid arrows, then a genuine settle** — the per-key arm (keyboard
   arrows move no focus; the grid already holds it) is never consumed and
   poisons the next funnel call (the field-focus-loss funnel or a foreign
   begin's `settle_pointer_conflict`).
2. **Grid-Enter (`K::Commit` → `FocusHandover::Field`)** — the entry-set
   arm rides the programmatic hand-over back to the field (a focus GAIN
   fires no funnel) and poisons the next settle that does not first drop
   the picker.

Out of scope: the sanctioned arm sites themselves (`task-date-picker-toggled`
D-3.4, `task-date-time-field-armed` D-6, `task-date-quick-toggled` F8, the
Escape step-back `interpret.rs`) — their arms stay exactly as ruled; only
their *ride-through residue* is addressed (§2, Move 2). The residual
stale-latch variant of the sanctioned arms themselves (an arm whose click
grab never fires the funnel) is a separate, accepted-trade finding — filed
as a `backlog:` issue at planning time (see §9).

## 2. The fix — DECIDED: narrow the entry-set to the click seam AND clear at the field hand-over

Two one-site moves, both in
`crates/taskboard-ui-slint/src/adapter/seams/due.rs` (+ comment
touch-ups in `sync.rs` and one test doc sentence):

**Move 1 — narrow the entry-set (issue candidate (b)).** Delete the
unconditional `editor.focus_steal = true` at `apply_picker_key`'s entry
(due.rs:405-407) and set it in the `task-date-picker-key` **click seam**
body (due.rs:147-157), gated exactly like today's arm
(`date_editor_mut()` live AND `picker.is_some()` — the same guard shape
the other sanctioned arms at due.rs:127/184/217 use).

**Move 2 — clear at the Commit hand-over (issue candidate (a), the #1829
cells' precedent).** In `apply_picker_key`'s `hand_over` branch
(due.rs:431-435), clear `editor.focus_steal = false` before the
`FocusHandover::Field` push — the exact shape of the ruled grid Shift+Tab
cell (`sync.rs:876-879`).

Why this shape (both halves; neither alone is complete):

- **(a) alone is incomplete.** The shape-1 arrows arm has NO hand-over to
  clear at — the user stays in grid phase and the poisoned funnel call
  comes later (a foreign begin through `settle_pointer_conflict`,
  `board.rs:482`, or the field-focus-loss funnel after a click into the
  field). Only narrowing kills it.
- **(b) alone is incomplete.** The Commit hand-over can still carry a
  latch armed by an EARLIER sanctioned source (e.g. a picker-panel click
  whose grab never fired the funnel: the click arm survives into grid
  phase, then `K::Commit` hands the field back with the latch set). The
  hand-over is programmatic and fires no settle — any latch alive at it is
  stale by definition. The #1829 cells already cleared at their two
  programmatic field returns (`sync.rs:877`, `:889`); Move 2 completes the
  law: **every programmatic return of focus to the field clears the
  latch.**
- **D24 cannot regress.** The guard's real purpose is the panel's click
  grabs. After Move 1 the click seam arms exactly as before (same codes,
  same guard, same instant in the click sequence). The keyboard path
  cannot need the arm: the `DatePicker` context arms exactly while the
  grid holds focus (`seams/due.rs:24-37`), its keys move no focus except
  Commit's hand-over (which fires no funnel and now clears). Commit has
  **no click source** — the only `picker-key` click sites are codes 4, 5,
  9, 10 (`ui/compositions/date-picker.slint:200,211,238`); day cells
  commit directly via `task-date-day-clicked`. So clearing at the hand-over
  can never eat a click-grab skip.
- **Track form untouched.** The track form's grid seam has its own body
  (`seams/tracking.rs:240-276`), never calls `apply_picker_key`, never
  touches `focus_steal`, and its picker lives on a separate child level
  (`view_state.picker_mut()`).
- **Structural, not exit-enumeration.** Two sites in one funnel family;
  no new state, no new seam, no `.slint` change, no signature change
  (`apply_picker_key` keeps its arity; the rejected alternative — a
  `from_click: bool` parameter — would churn both call sites to express
  what the two dispatch sites already say by existing).

## 3. Verified premises — re-located on this worktree's HEAD

| Claim | Anchor (verified this session) |
|---|---|
| The per-key arm (the bug's entry-set) | `crates/taskboard-ui-slint/src/adapter/seams/due.rs:405-407` — inside `apply_picker_key`, after the stale-stroke guards, for every key incl. `K::Commit` |
| Grid-Enter is the phase hand-over, never a commit | `due.rs:408-435` (`K::Commit => hand_over` at `:429`; the branch at `:431-435` sets `FocusHandover::Field` + refresh + early return — no latch clear, no `sync_buffer_from_picker`) |
| The one-shot consume | `due.rs:616-621` — `settle_date_editor` sees `focus_steal`, clears it, returns false (no settle) |
| The drop's clear + recorded hazard | `due.rs:583-602` (`drop_date_picker` doc names "a latch left armed would swallow the NEXT genuine settle"; clear at `:599`) |
| Sanctioned arm sites (stay) | toggle both arms `due.rs:116-145` (`:127`), time-field click `due.rs:175-188` (`:184`), quick chevron `due.rs:210-224` (`:217`), field-phase Escape step-back `adapter/interpret.rs:203-223` (`:211`), Down-in-field `adapter/sync.rs:807-827` (`:819`), ruled Tab field→grid `sync.rs:847-865` (`:860`) |
| The #1829 clears (precedent, stay) | grid Shift+Tab→field `sync.rs:866-882` (clear at `:877`); grid Tab settle exit `sync.rs:883-895` (clear at `:889` before `settle_date_editor` at `:891`) |
| The settle funnel's entries | field focus loss `due.rs:170-173` (slint `ui/app-window.slint:1337` ← `ui/compositions/due-editor.slint:107`), host dismissed last rung `ui/app-window.slint:1302-1310` (picker-closed only), foreign begins `seams/board.rs:477-483` (`settle_pointer_conflict` → `settle_date_editor`), ruled grid-Tab exit `sync.rs:891` |
| The swallow's worst residue | a foreign begin's skip falls through to `settle_flow` → `settle_foreign` → `settle_by_rule` → `Flow::EditDate => end_edit_date` (`adapter/walk.rs:64-66`, `view_state.rs:4594-4609`, `:4640`) — a parseable buffer DISCARDED instead of the r4 D24 commit/discard rule (`board.rs:477-480`'s own comment) |
| Keyboard-only picker keys | `src/keymap/presets.rs:1079-1096` (arrows/Home/End/PageUp/PageDown/**Return** on `ContextId::DatePicker`, armed exactly while the grid holds focus); router resolves them to `UiEffect::PickerKey` (`router.rs:2285-2305`); the effect funnel `adapter/effects.rs:379` |
| Click-only picker-key codes | `ui/compositions/date-picker.slint:200` (code 4), `:211` (5), `:238` (9/10) — codes 0-3, 6-8 have NO click source; day cells commit via `task-date-day-clicked` (`due.rs:280-330`) |
| `apply_picker_key` has exactly two dispatchers | `adapter/effects.rs:379` (keyboard) + `due.rs:155` (click seam) — grep-verified, no third caller |
| Track-form isolation | `seams/tracking.rs:240-276` — own body, its own child level, no `focus_steal` touch |
| Keyboard grammar + Grid-Enter pin | `tests/journeys/task_editors_and_today_journeys.rs:930-986` (Down hand-over, month click codes, Return → hand-over: nothing dispatches, `date_field_focus` true, buffer keeps the seeded date) |
| The composed pin (must not change) | `tests/journeys/m3b_overlay_stacking_journeys.rs:2153-2233` — Down, Left, Shift+Tab, Shift+Tab commits `window_end_utc(2030, 1, 30)` (Left is the only cursor move: anchor Jan 31 → Jan 30; `DuePickerState::open` seeds `cursor = anchor`, `due_edit.rs:373-385`) |
| The other #1829 pins (must not change) | `m3b_overlay_stacking_journeys.rs:1785` (two-stop census), `:1844` (rule 1 Tab→grid), `:1905` (rule 3 Shift+Tab→field), `:1976` (rule 2 grid-Tab exit), `:2040` (rule 4 field Shift+Tab), `:2088` (scheduled parity) |
| The D-6 / D-3.4 pins (must not change) | `tests/journeys/task_detail_card_and_overlay_journeys.rs:37` (`us2_s1_time_field_click_focuses_and_stays_open`), `tests/journeys/planner_and_flyouts_journeys.rs:828` (`the_calendar_toggle_keeps_the_armed_editor_and_refocuses_the_field`) |
| The click-path stepper pin (must not change) | `tests/journeys/task_editors_and_today_journeys.rs:197` (`steppers_seed_and_step_from_empty` — codes 9/10 via the seam) |
| Fixture helpers for the new tests | `local_midnight` / `window_end_utc` already imported (`m3b_overlay_stacking_journeys.rs:23-24`); `journey_state()` (`tests/support/fixture.rs:463`) |
| Goldens | NONE captures anything this touches — the change is one bool's lifetime in the adapter (no `.slint`, no layout, no colour); no committed golden reads `focus_steal`-derived pixels |

## 4. Tasks — commits in order

1. **`docs(plan)`** — this file, before any code.
2. **`fix(ui): the date editor's picker keys stop arming the settle-steal latch (#1854)`** — ONE atomic commit carrying the fix and its journeys (the narrowed arm and the journeys compile only together; the RED state is demonstrated uncommitted first, TDD below):
   - `seams/due.rs`, click seam `task-date-picker-key` (`:147-157`): before
     `a.apply_picker_key(&window, key)`, arm with the same guard the other
     sanctioned arms use — `if let Some(editor) = a.view_state.date_editor_mut() && editor.picker.is_some() { editor.focus_steal = true; }` —
     comment: the click seams' grab guard (r4 D24), the keyboard path arms
     nothing (#1854: a left latch swallows the next genuine settle).
   - `seams/due.rs`, `apply_picker_key`: delete `:405-407` (the comment +
     the unconditional arm); in the `hand_over` branch (`:431-435`) add
     `editor.focus_steal = false;` with the #1829 cell-3 rationale (a
     programmatic hand-over fires no settle; a latch left riding would
     swallow the NEXT genuine settle).
   - `adapter/sync.rs`: the two ruled cells' comments (`:833-835`, `:869-875`,
     `:883-886`) reworded to the narrowed truth — the clears stay (any live
     arm source — the click seams' — is stale at a programmatic return);
     the "the grid keys' per-key steal latch (r4 D24's entry set)" clause
     yields ("a latch left armed by a picker-panel click grab ..."). No
     code change in `sync.rs`.
   - Tests: the three journeys of §5 in
     `tests/journeys/m3b_overlay_stacking_journeys.rs`, placed next to the
     composed pin (`:2153-2233`); the composed pin's doc comment (`:2154-2155`,
     "a grid arrow leaves the per-key focus-steal latch armed") yields to
     the narrowed entry-set — **comment only; the pin's assertions stay
     byte-identical**.
   - TDD red/green: write the two RED journeys first (with the fix NOT yet
     applied), demonstrate RED with a targeted
     `scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test m3b_overlay_stacking_journeys us1_grid_enter_leaves_no_stale_latch_for_the_next_settle us1_grid_arrows_leave_no_stale_latch_for_the_next_settle`
     (both fail for the swallow reason: `due_open` still true / no
     `UpdateTask` dispatched), then apply the fix and re-run (both green,
     the D24 pin green on both runs). The red is demonstrated uncommitted;
     the commit carries the green final state only.
   - No `keyscope`, no keymap, no `.slint`, no seam inventory change (the
     touched seams all exist in `tests/inventory/seam_inventory.rs` already).

## 5. Named tests (exact)

Home for all three: `tests/journeys/m3b_overlay_stacking_journeys.rs`
(the editor-unit walk/settle family, `us1_` story prefix of the cited UX
plan; the null-platform driver's seam invocations are the suite's
established typed stand-ins for pointer events — the
`us2_s1_time_field_click_focuses_and_stays_open` idiom).

| Test | Layer | Status on HEAD | RED reason / typed oracle |
|---|---|---|---|
| `us1_grid_enter_leaves_no_stale_latch_for_the_next_settle` (shape 2) | journey (harness, null driver) | RED | Journey: click "Edit due date" (buffer seeds "2030-01-31") → `Down` (grid phase; mirror true) → `Return` (`PickerCommit`, presets.rs:1096 → the hand-over; assert `date_picker_open` stays true, `date_field_focus` true — the task_editors pin's idiom) → `Shift+Tab` (ruled cell 4's native fall-through → the field's focus-loss funnel). RED: the Commit stroke's own `:407` arm rides the hand-over; the funnel consumes it and settles nothing → `due_open` stays true, no command. GREEN oracle (typed): `!due_open`, `!date_picker_open`, and `assert_commands(&[UpdateTask { duedate: Some(Some(window_end_utc(2030, 1, 31))) … }])` (the seeded buffer, no cursor move — Commit syncs nothing, due.rs:431-435 returns before the buffer sync) |
| `us1_grid_arrows_leave_no_stale_latch_for_the_next_settle` (shape 1) | journey (harness, null driver) | RED | Journey: click "Edit due date" → `Down` (grid phase) → `Left` (cursor Jan 31 → Jan 30; buffer live-syncs — assert `due_text == "2030-01-30"`) → `invoke_date_editor_focus_lost()` (the typed stand-in for the genuine settle the issue names: "the click's field focus loss → settle_date_editor"; the funnel needs no focus precondition). RED: the Left stroke's `:407` arm survives (no funnel fires in grid phase) → consumed by the funnel call → nothing settles → `due_open` stays true, no command. GREEN oracle (typed): `!due_open`, `!date_picker_open`, `assert_commands` carries `UpdateTask { duedate: Some(Some(window_end_utc(2030, 1, 30))) … }` — the same instant the composed pin derives for the same strokes |
| `us1_the_picker_key_click_seam_still_guards_the_settle_funnel` (the D24 pin Move 1 must preserve) | journey (harness, null driver) | GREEN (both sides) | Journey: click "Edit due date" (field phase, picker open) → `invoke_task_date_picker_key(4)` (the month-prev CLICK code — the seam path) → `invoke_date_editor_focus_lost()`. Oracle (typed): `due_open` stays true, `assert_commands(&[])`, the picker stays open — the click seam's grab guard consumes the funnel once, exactly the r4 D24 letter. Pins the regression surface of Move 1 (dropping the seam arm entirely would otherwise be invisible to the suite) |

Rules honoured: one behaviour / one test / lowest layer that can observe
it (the funnel + latch behaviour is adapter+widget integration — the
journey layer is the lowest that sees the whole hand-over; the fold's
pure halves have their own unit layers and are not duplicated here); no
text/label/status/log assertions — every oracle is a typed outcome
(model flags, the command channel, the focus mirror).

**Existing tests that must NOT change** (assertions byte-identical; the
one doc-comment sentence of the composed pin yields as specified in §4):

`us1_the_ruled_walk_back_clears_the_grid_latch_for_the_next_settle`,
`us1_the_editor_unit_declares_two_walk_stops_with_the_picker_open`,
`us1_tab_walks_from_the_date_field_into_the_open_picker_grid`,
`us1_shift_tab_walks_from_the_grid_back_to_the_field`,
`us1_tab_from_the_grid_settles_and_exits_the_editor_unit`,
`us1_shift_tab_from_the_field_settles_backwards`,
`us1_the_scheduled_editor_unit_walks_two_stops_too`
(all `m3b_overlay_stacking_journeys.rs`),
`us2_s1_time_field_click_focuses_and_stays_open`
(`task_detail_card_and_overlay_journeys.rs`),
`the_calendar_toggle_keeps_the_armed_editor_and_refocuses_the_field`
(`planner_and_flyouts_journeys.rs`),
`steppers_seed_and_step_from_empty` and
`the_due_picker_journeys_reach_the_boundary`
(`task_editors_and_today_journeys.rs`).

## 6. Goldens

**NONE. Expected: no golden change.** The change alters one boolean's
lifetime inside the adapter (`focus_steal`) and the comment text around
it; no `.slint` file, no layout, no colour token, no rendered surface
changes. `tests/goldens/` and `manifest.toml` must show zero diff at
handoff (stage-3 checklist item).

## 7. UX journey law & gates

- Trigger rule (AGENTS §7, `docs/ux_planning.org` §1): bug fix — the
  journeys' verbs are unchanged; **no new UX journey plan**; the accepted
  owner is cited in the header.
- Keyboard-first law (`docs/ux_planning.org` §2.7): the fix repairs
  keyboard-driven behaviour (the walk's stale latch), no verb loses a
  chord; `PickerCommit` keeps its Return binding.
- Gate command (stage 2 self-check, stage 3 re-run):
  `scripts/ux-coverage.sh .artifacts/plans/2026-12-04-m3b-overlay-stacking-contract-ux-plan.md --gate --root .`
- **Baseline on the UNCHANGED tree (measured this session):** checks 40,
  FOUND 35, BOUND 5, **MISSING 0**, AMBIGUOUS 0, INVENTORY-MISS 0,
  WAIVED 0, UNNOMINATED 0 — stage 2 must leave MISSING 0 (extra code-side
  tests never trip the gate: nominations resolve plan → code).
- Secondary context gate (informational, must not grow):
  `scripts/ux-coverage.sh .artifacts/plans/2026-11-16-task-detail-editor-ux-plan.md --gate --root .`
  — baseline checks 30, FOUND 20, **MISSING 6, AMBIGUOUS 4** (pre-existing,
  a pre-#920-format plan, untouched by this chunk).

## 8. Risks

1. **An unknown pin of the keyboard-path arm.** If the full suite carries
   a test asserting the KEYBOARD arrows' swallow (the bug as desired
   behaviour), it fails after the fix. None found by grep (the composed
   pin asserts the opposite); the full nextest decides. If one surfaces:
   it pins a limitation, not a contract (AGENTS §5 no-pins law) — stop
   and report to the dispatcher, do not weaken it silently.
2. **The D24 guard silently lost.** Mitigated by the new click-seam pin
   (`us1_the_picker_key_click_seam_still_guards_the_settle_funnel`) plus
   the existing D-3.4/D-6 pins; stage 3 names all of them.
3. **Gate lock contention** (the branch target dir's pre-warm build holds
   the flock at stage-2 start): the deferral law applies — commit landed
   work, report "gate deferred: lock held by <holder>", end the stage.
4. **Focus mechanics divergence** (the driver's native traversal vs real
   platforms): the journeys reuse strokes the #1829 pins already prove in
   this driver; the funnel-stand-in invocation is the suite's established
   idiom. A real-platform-only divergence would be a new finding — file,
   don't stretch this chunk.

## 9. Filed / related issues

- `#1854` — this chunk (closed at merge).
- NEW `backlog:` issue (filed at planning time, see the final report for
  the number): the **sanctioned arm sites' own stale variant** — a toggle
  (D-3.4), quick-chevron (F8) or time-field (D-6) click whose grab never
  fires the settle funnel leaves the one-shot latch armed, and the next
  genuine settle is swallowed once. Same root mechanism, different arm
  sites, accepted one-shot trade around those clicks; explicitly out of
  this chunk's scope (the fix must not touch the sanctioned arms).

## 10. Acceptance checklist (stage 3 verifies each)

1. The two shape journeys exist in
   `tests/journeys/m3b_overlay_stacking_journeys.rs` with the exact §5
   names, assert only typed outcomes, and were RED pre-fix (stage 2's
   report quotes the RED output).
2. The D24 click-seam pin exists and is green.
3. Every §5 "must not change" test passes with assertions byte-identical
   (`git diff` on those test files shows only the composed pin's one doc
   sentence).
4. `git diff` on `crates/taskboard-ui-slint/ui/` is EMPTY (no `.slint`
   change); `crates/taskboard-ui-slint/tests/goldens/` and its manifest
   show zero diff.
5. The adapter diff matches §4's two moves + comment rewording — nothing
   else; `apply_picker_key`'s arity unchanged; the sanctioned arm sites
   (`due.rs:127/184/217`, `interpret.rs:211`, `sync.rs:819/860`) and the
   clears (`sync.rs:877/889`, `due.rs:599`) are still present.
6. Full gate green: pre-commit hooks + `scripts/run-quality-gates.sh
   cargo nextest run --workspace`; fmt/clippy/doc-tests/cargo-deny clean.
7. UX gates: the m3b plan's gate exit 0 with MISSING 0 (the §7 baseline);
   the task-detail-editor plan's gate not worse than its §7 baseline.
8. The PR body's "Render review" section states the before → after and
   the in-app reproduction steps.

---

## Stage-2 prompt (paste-ready)

You are the stage-2 IMPLEMENTATION agent for ONE single-issue chunk in
the taskboard repo (D4id4los/taskboard): GitHub issue #1854 "backlog:
stale per-key focus-steal latch swallows the next genuine date-editor
settle when no picker drop intervenes". Plan first:
`/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-ui-date-editor-focus-steal-latch/.artifacts/plans/2026-12-20-date-editor-focus-steal-latch-plan.md`
— read it, the issue (`gh issue view 1854 --repo D4id4los/taskboard`),
and `AGENTS.md` before writing code. The plan is normative; deviate only
with a reason recorded in your final report.

Worktree (created for you — never create, move, lock or delete it):
`/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-ui-date-editor-focus-steal-latch`,
branch `fix/ui-date-editor-focus-steal-latch` (off `origin/main` @
`a33b4aaa4`). Set `CARGO_TARGET_DIR=/var/tmp/taskboard-target/fix-ui-date-editor-focus-steal-latch`
explicitly for every cargo invocation (a slash in a branch name becomes
`-`); a pre-warm build may hold the gate lock at your start — that is
why a cargo command waits.

Implement exactly the plan's §4 task 2: the two adapter moves in
`crates/taskboard-ui-slint/src/adapter/seams/due.rs` (Move 1: the arm
migrates from `apply_picker_key`'s entry, due.rs:405-407, into the
`task-date-picker-key` click seam body, due.rs:147-157, gated on
`date_editor_mut()` live AND `picker.is_some()`; Move 2: the `hand_over`
branch at due.rs:431-435 clears `editor.focus_steal = false` before the
`FocusHandover::Field` push), the `sync.rs` comment rewording (§4), and
the three journeys of §5 in
`crates/taskboard-ui-slint/tests/journeys/m3b_overlay_stacking_journeys.rs`
(TDD: the two RED journeys are written and demonstrated RED on the
unchanged tree BEFORE the fix lands; quote the RED output in your final
report; the commit carries the green state).

Traps — the invariants that could silently break:
- The D24 click-grab guard must keep working: the click seam's arm is the
  r4 D24 guard's surviving home. `us1_the_picker_key_click_seam_still_guards_the_settle_funnel`,
  `us2_s1_time_field_click_focuses_and_stays_open`, and
  `the_calendar_toggle_keeps_the_armed_editor_and_refocuses_the_field`
  must stay green.
- The #1829 ruled-walk cells and their pins must stay green with
  assertions byte-identical:
  `us1_the_ruled_walk_back_clears_the_grid_latch_for_the_next_settle`,
  `us1_the_editor_unit_declares_two_walk_stops_with_the_picker_open`,
  `us1_tab_walks_from_the_date_field_into_the_open_picker_grid`,
  `us1_shift_tab_walks_from_the_grid_back_to_the_field`,
  `us1_tab_from_the_grid_settles_and_exits_the_editor_unit`,
  `us1_shift_tab_from_the_field_settles_backwards`,
  `us1_the_scheduled_editor_unit_walks_two_stops_too` — the ONLY allowed
  diff in that file outside your new tests is the composed pin's one doc
  sentence (plan §4). The `drop_date_picker` hazard documented in its doc
  comment must not re-open: do not touch `drop_date_picker` or the
  sanctioned arm sites (`due.rs:127/184/217`, `interpret.rs:211`,
  `sync.rs:819/860`).
- No test weakened, no golden re-baselined, no `.slint` change (the
  adapter does it all), no keymap/keyscope change, `apply_picker_key`
  keeps its arity, the track-form seam (`tracking.rs`) untouched.

DISCIPLINE (binding — `docs/agent_dispatch.org` §2 is the law):
- A subagent is killed after ~600s without observable activity: no command may run silently for long. Anything expected over ~3 minutes runs with the Bash tool's `run_in_background`, polled with short checks and useful work between polls; no sleep-loop pollers. Commit all landed work BEFORE any wait.
- Every cargo invocation goes through `scripts/memory-gate.sh <command>` (full suites only through `scripts/run-quality-gates.sh cargo nextest run --workspace`); never a bare cargo command, never `--no-verify`. Set `CARGO_TARGET_DIR=/var/tmp/taskboard-target/<branch-slug>` explicitly (a slash in the branch name becomes `-`).
- Gate: the pre-commit hooks (automatic) plus `scripts/run-quality-gates.sh cargo nextest run --workspace` (flock-safe, ~4–6 min warm; background + poll). No coverage trio locally (`cargo llvm-cov …` is CI's oracle). Never run `cargo mutants` (a `--list` listing is allowed; no runs) — mutation testing is dedicated-chunk work only.
- Flock deferral (#879): when the gate lock is contended and no other useful work remains, never block — commit all landed work, report "gate deferred: lock held by <holder>", and end the stage; the dispatcher runs the gate.
- Work only inside the worktree named above, on its branch.
- Out-of-scope findings become `backlog:` GitHub issues in `D4id4los/taskboard` the moment they are found (search first: `gh issue list --repo D4id4los/taskboard --state open --search "<terms>"`; comment on the existing issue instead of duplicating). Every NEW issue gets, AT FILING TIME, the complete uniform label set (AGENTS.md §7): `backlog` + one or more category labels (`architecture`, `refactoring`, `testing`, `performance`, `ui`, `dx`, `ci`, `security`, `documentation`, `bug`, `enhancement`, `accessibility`, `storage`, `sync`, `reliability`, `observability`, `scaling`, `design`, `chore`) + exactly one of `p1`/`p2`/`p3` + exactly one of `effort:low`/`effort:medium`/`effort:high` + exactly one of `scope:existing`/`scope:new`; title prefixed `backlog:`; body a summary plus a permalink to the originating plan/report under `.artifacts/`. Use existing labels only; never act on another repository. Report the issue numbers.

Self-checks before handoff: the full gate above; the UX gate
`scripts/ux-coverage.sh .artifacts/plans/2026-12-04-m3b-overlay-stacking-contract-ux-plan.md --gate --root .`
(MISSING must stay 0) and
`scripts/ux-coverage.sh .artifacts/plans/2026-11-16-task-detail-editor-ux-plan.md --gate --root .`
(must not grow past MISSING 6 / AMBIGUOUS 4). Report: commit sha(s), the
RED output quote, the gate results, the UX gate results, any issue
numbers. Do NOT push, do NOT open a PR, do NOT remove the worktree.

---

## Stage-3 prompt (paste-ready)

You are the stage-3 REVIEW agent for ONE single-issue chunk in the
taskboard repo (D4id4los/taskboard): GitHub issue #1854 "backlog: stale
per-key focus-steal latch swallows the next genuine date-editor settle
when no picker drop intervenes". Review the landed work on branch
`fix/ui-date-editor-focus-steal-latch` in worktree
`/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-ui-date-editor-focus-steal-latch`
against the plan
`/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-ui-date-editor-focus-steal-latch/.artifacts/plans/2026-12-20-date-editor-focus-steal-latch-plan.md`
(§10 is your acceptance checklist — verify every item; read the issue and
`AGENTS.md` first). Set
`CARGO_TARGET_DIR=/var/tmp/taskboard-target/fix-ui-date-editor-focus-steal-latch`
explicitly for every cargo invocation.

Chunk-specific traps to verify explicitly:
- The D24 click-grab guard still works: the click seam's arm survived
  Move 1 (same guard, same instant in the click sequence), and
  `us1_the_picker_key_click_seam_still_guards_the_settle_funnel`,
  `us2_s1_time_field_click_focuses_and_stays_open`,
  `the_calendar_toggle_keeps_the_armed_editor_and_refocuses_the_field`,
  and `steppers_seed_and_step_from_empty` are green.
- The #1829 ruled-walk cells and their pins are green with assertions
  byte-identical (list in plan §5); only the composed pin's one doc
  sentence may differ; the `drop_date_picker` hazard doc must be intact
  and the funnel/clear sites (`due.rs:599`, `sync.rs:877/889`) present.
- No `.slint` diff, no golden/manifest diff, no keymap/keyscope diff, no
  test weakened, `apply_picker_key`'s arity unchanged, the sanctioned
  arm sites untouched, `tracking.rs` untouched.
- The stage-2 report's RED quotes match the two shape journeys' stated
  RED reasons (the swallow, not an unrelated failure).
- Re-run the UX gates (plan §7) against the recorded baselines.

DISCIPLINE (binding — `docs/agent_dispatch.org` §2 is the law):
- A subagent is killed after ~600s without observable activity: no command may run silently for long. Anything expected over ~3 minutes runs with the Bash tool's `run_in_background`, polled with short checks and useful work between polls; no sleep-loop pollers. Commit all landed work BEFORE any wait.
- Every cargo invocation goes through `scripts/memory-gate.sh <command>` (full suites only through `scripts/run-quality-gates.sh cargo nextest run --workspace`); never a bare cargo command, never `--no-verify`. Set `CARGO_TARGET_DIR=/var/tmp/taskboard-target/<branch-slug>` explicitly (a slash in the branch name becomes `-`).
- Gate: the pre-commit hooks (automatic) plus `scripts/run-quality-gates.sh cargo nextest run --workspace` (flock-safe, ~4–6 min warm; background + poll). No coverage trio locally (`cargo llvm-cov …` is CI's oracle). Never run `cargo mutants` (a `--list` listing is allowed; no runs) — mutation testing is dedicated-chunk work only.
- Flock deferral (#879): when the gate lock is contended and no other useful work remains, never block — commit all landed work, report "gate deferred: lock held by <holder>", and end the stage; the dispatcher runs the gate.
- Work only inside the worktree named above, on its branch.
- Out-of-scope findings become `backlog:` GitHub issues in `D4id4los/taskboard` the moment they are found (search first: `gh issue list --repo D4id4los/taskboard --state open --search "<terms>"`; comment on the existing issue instead of duplicating). Every NEW issue gets, AT FILING TIME, the complete uniform label set (AGENTS.md §7): `backlog` + one or more category labels (`architecture`, `refactoring`, `testing`, `performance`, `ui`, `dx`, `ci`, `security`, `documentation`, `bug`, `enhancement`, `accessibility`, `storage`, `sync`, `reliability`, `observability`, `scaling`, `design`, `chore`) + exactly one of `p1`/`p2`/`p3` + exactly one of `effort:low`/`effort:medium`/`effort:high` + exactly one of `scope:existing`/`scope:new`; title prefixed `backlog:`; body a summary plus a permalink to the originating plan/report under `.artifacts/`. Use existing labels only; never act on another repository. Report the issue numbers.

Fix anything you find with its own commit (`fix(ui): …` / `test(ui): …`)
on the branch; a correct test that found a real bug is never weakened
(leave it failing and report if the fix is out of scope, with a proposed
fix prompt). Then hand off at PR-open:

Your scope ends at PR-open: `git push -u origin fix/ui-date-editor-focus-steal-latch`, open the PR to `main` with `gh` (title `fix(ui): the date editor's picker keys stop arming the settle-steal latch (#1854)`, body = summary + a 'Render review' section stating exactly what a human will experience differently (before → after) and how to see it in the running app + test evidence + `Closes #1854`), then STOP — do not watch checks, do not merge, do not comment on or close issues, do not remove the worktree; the dispatcher owns all of that.

Render review content to state: BEFORE — with a task's due/scheduled
date editor open and its calendar picker showing, after using the
grid's arrow keys (or after Grid-Enter hands focus back to the text
field), the NEXT attempt to settle the editor (a Shift+Tab away, or a
click that moves focus off the text field) silently does nothing once;
the user must try again (or click away twice) before the entry commits
or discards. AFTER — the first settle attempt commits/discards exactly
per the ruled funnel. How to see it in the running app: open a task's
due editor, press Down then Left (the grid phases in and an arrow
steps the date), click into the text field, press Shift+Tab — before
this fix the first Shift+Tab does nothing, after it the editor settles
immediately (the same steps demonstrate the Grid-Enter shape with
Return in place of Left + the click).
