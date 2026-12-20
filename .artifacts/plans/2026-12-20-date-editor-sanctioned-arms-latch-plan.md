# Date Editor Sanctioned Arms' Stale Latch — Implementation Plan (#2045)

- **Date:** 2026-12-20
- **Branch:** `fix/ui-date-editor-sanctioned-arms-latch`
- **Worktree:**
  `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-ui-date-editor-sanctioned-arms-latch`
- **Issue:** `#2045` (closes it at merge); parent fix `#1854` (PR #2047, plan
  `.artifacts/plans/2026-12-20-date-editor-focus-steal-latch-plan.md` — this
  chunk is that plan's §1/§9 deliberately-untouched arms, now fixed).
- **UX Journey Plan (normative):**
  `.artifacts/plans/2026-12-04-m3b-overlay-stacking-contract-ux-plan.md` —
  US-1 ("editor + picker (the re-anchored pair)") owns the editor unit whose
  settle funnel this chunk repairs; the new tests join that plan's `us1_`
  journey family. This is a **bug fix, not a new capability** (AGENTS §7
  trigger rule; `docs/ux_planning.org` §1): no verb, badge, view or setting
  changes — the swallowed settle becomes a working settle. Secondary context
  (the D-6 arm's owner, untouched by the fix):
  `.artifacts/plans/2026-11-16-task-detail-editor-ux-plan.md` US-2/D-6.
- **Origin:** `#2045`, filed by the #1854 planning stage; premise measured on
  `origin/main` @ `70a2a0509` this session (§3 — a throwaway journey-harness
  probe, never committed, ran the real widget handlers through the null
  platform's real Slint input pipeline).
- **Worktree HEAD at planning:** `70a2a0509` = `origin/main` tip.

---

## 1. Scope

Exactly the #2045 bug: the one-shot `focus_steal` latch
(`crates/taskboard-ui-slint/src/level_state.rs:59`), armed at click time by
the sanctioned click arms to guard the click's focus grab (r4 D-3.4/D24,
round-5 F8, US-2/D-6), survives when the grab's funnel never fires, and
swallows the NEXT genuine settle once. Measured reachable through:

1. **The calendar toggle's reopen click** (r4 D-3.4,
   `due.rs:116-145`, arm at `:127`) — the close click's grab consumed the
   close arm (the designed path, still green); the REOPEN click lands on the
   already-focused button: the grab moves no focus, no funnel runs, the open
   arm strands.
2. **The quick-times chevron's open click** (round-5 F8,
   `due.rs:225-234`, arm at `:227`) — after the Tab walk (the field
   unfocused, the grid holds focus), the chevron's grab (grid → chevron)
   fires no funnel and the open arm strands.

**Not reachable by clicks, measured:** the intra-picker time-field arm
(US-2/D-6, `due.rs:192-198`, arm at `:194`). Its widget, the TimeField's
`arm-touch` overlay (`ui/widgets/time-field.slint:219-229`), is declared
BEFORE the row layout (`:251`) — beneath the field's `TextInput`, which takes
focus NATIVELY on pointer press (i-slint-core 1.18.1
`items/text.rs:915-919`, `ensure_focus_and_ime` on `MouseEvent::Pressed`).
The press-phase funnel therefore always runs BEFORE the release-phase arm
can fire, and the first click on the picker's HH:MM field **settles the
editor** (commit/discard) instead of keeping it open — the US-2/D-6 contract
is broken by clicks in the shipped UI, a different (worse) defect, filed as
a `backlog:` issue at planning time (§9). The stale-latch shape through this
arm is unreachable *because the arm is dead*; the fix still gates this site
uniformly so a future repair of the arm-touch cannot re-introduce the stale
latch.

**Same-law extension (recorded scope judgment):** the fourth click arm —
the `task-date-picker-key` click seam's grab guard (r4 D24, `due.rs:160-164`,
the #1854 fix's own narrowed site) — has the identical stale shape (a month
button's grab from the grid fires no funnel). Leaving it ungated keeps the
issue's bug reachable through a fourth site in the same file; the gate is
one expression at four sites, and the D-24 guard's letter is preserved
because the gate removes only arms whose grab cannot fire the funnel. The
plan fixes all four.

**Explicit non-goals:** the three keyboard arm sites stay byte-identical
(Down-in-field `sync.rs:833`, ruled Tab `sync.rs:875`, Escape step-back
`interpret.rs:211` — their grabs are programmatic hand-overs whose funnel
always fires; no measured defect); the funnel itself (`settle_date_editor`
`due.rs:627-664`, `drop_date_picker` `due.rs:603-617`) is untouched; the
walk cells and their clears (`sync.rs:892/:904`, `due.rs:446`) are
untouched; the timer-setter/pause-editor COMMIT closes (#2044), the
modal-takeover opener family (#1911/#1916/#2006) and the board bar strip
(#1932) are other lanes; the D-6 arm-touch's deadness is a separate defect
(§9's issue) — this chunk does not attempt to revive the arm.

## 2. The fix — DECIDED: arm only when the grab can actually fire the funnel

The issue offers two directions: (a) arm-with-expiry, (b) arming only when
the seam can prove the grab moves focus. **(b) wins**, implemented as one
live field-focus mirror plus one gate expression per arm site:

- **The mirror (new):** a one-property facts global
  `DateEditorFacts.field-focused`, published by the due-editor composition —
  the ONLY component that owns the editor unit's field — on both focus edges
  and at init (the D20 init-publish idiom: a field that mounts already
  holding focus never sees a `changed` for its gain, so the init publish is
  load-bearing, exactly `text-field.slint:180-187`'s recorded recipe). This
  is the house's existing pattern: the composition already watches the same
  property for the walk cursor (`due-editor.slint:63-68` pushes
  `MaskWalkFacts.cursor` on the gain), the settings view consumes per-field
  `changed field-focused` edges, and the grid mirror
  (`install_picker_grid_seam`, `due.rs:24-37`) is the adapter-side twin.
- **The gate:** each of the four click arms arms **iff the field held focus
  at click time**. The funnel's only click-path entry is the field's own
  focus loss (`due-editor.slint:107` → `app-window.slint:1337`), so an arm
  guards a real skip iff the grab can take focus from the field; if the
  field is not focused (focus already inside the panel, or the control
  already focused), the grab fires no funnel and the arm would be pure
  stale-maker. The adapter reads the mirror through the `window` handle it
  already holds in every seam body.

Why this shape beats (a) arm-with-expiry:

- **Expiry has no natural adapter clock.** A tick/wall-clock expiry is
  banned in tests (AGENTS §5) and the repaint cadence is too coarse (the
  deferred funnel fires within the arming event's flush — any expiry that
  could outrun it would also eat the designed consumption). An
  event-generation counter cannot distinguish "the grab's funnel" from any
  other funnel entry.
- **(b) makes the stale state unreachable by construction** — every armed
  latch is consumed by its own grab's funnel within the arming event's
  flush, so the last-rung and foreign-begin funnel entries never see a
  latch; no funnel-side change, no per-entry narrowing (impossible anyway:
  the dismissed ladder's last rung and the field's focus loss share the one
  `date-editor-focus-lost` callback, `app-window.slint:1308` vs `:1337`).
- **One home for the latch's lifecycle** (the dispatch brief's preference):
  the latch still arms, consumes and clears exactly where it does today
  (`due.rs:127/163/194/227` arm — now gated; `due.rs:632-635` consumes;
  `due.rs:446/:614`, `sync.rs:892/:904` clear). Only the arm gains a guard.
- **No ruling re-opens.** The D-3.4/F8/D-24 guards arm exactly when their
  grab will fire the funnel — the behaviour those rulings ruled is
  preserved instant-for-instant; the pinned guards stay green (§5). The
  only user-visible delta is the bug's own: the swallow disappears.

Deferred-callback ordering (verified by the probe, §3): the IconButton's
grab runs inside `clicked` BEFORE `root.clicked()` (the seam)
(`icon-button.slint:153-157`), the field's focus-loss funnel fires in the
flush AFTER the seam — so the arm-time mirror read sees the PRE-GRAB truth
(the field still focused → arm → the deferred funnel consumes). The same
ordering the D-3.4 design already relies on.

## 3. Verified premises — measured this session on `70a2a0509`

The probe (throwaway, never committed): a standalone journey target driving
the real `.slint` tree on the null platform — REAL pointer presses/clicks
(`WindowEvent::PointerPressed/Released` through `dispatch_event`) run the
real widget handlers and Slint's real input pipeline. Every leg ran twice
(the suite ran twice end-to-end, 40/40 green both times); every fact below
reproduced 2/2.

| # | Claim | Evidence (measured) |
|---|---|---|
| P1 | The funnel's only click-path entry is the field's own focus loss; a panel-inside, input-outside press never settles | diag2: press at the picker's padding — inert; release — the picker drops (`picker_open false`, `due_open true`, 0 commands). The ladder's drop never settles (`app-window.slint:1302-1310`) |
| P2 | The D-6 arm cannot guard a click: the press-phase native grab settles the editor | leg0: press at the time input — `due_open=false`, exactly 1 command (the UpdateTask commit) on PRESS, before any release-phase arm could run; the release adds nothing. The US-2/D-6 "keeps the editor open" contract is broken by clicks |
| P3 | The toggle's close click consumes its arm (the designed D-3.4 path — the funnel is deferred-after-the-seam) | legC0: close click — `due_open=true` (the editor survived), `focused="Calendar"` (the grab worked), 0 commands; the following funnel entry settles + commits (1 command) |
| P4 | The toggle's REOPEN click strands the latch → the next settle is swallowed once | legC: close click, reopen click (`picker_open=true`, `field_focus=true`, 0 commands) → funnel #1: `due_open=true`, 0 commands (SWALLOWED) → funnel #2: settles + commits (1 command) |
| P5 | The stranded latch eats a typed parseable buffer on a foreign begin | legF: legC's stale arm + typed `2030-03-01` → `invoke_task_scheduled_edit_opened` → `due_open=false`, **0 commands** — the buffer DISCARDED via `settle_flow` → `settle_foreign` → `end_edit_date` (`view_state.rs:4594→4640`) instead of the D-24 commit rule |
| P6 | The real keyboard settle over a stale arm is NOT self-healing | legS: stale arm + typed buffer → Shift+Tab #1: `due_open=true`, 0 commands, focus lands on "Mute reminders" (the traversal moved, the settle was eaten) → Shift+Tab #2: focus walks further ("Snooze reminder"), the editor STILL open, 0 commands. Each stroke walks further away; the user must return to the field and settle again |
| P7 | The chevron's open click after the Tab walk strands the latch | legQ: open → Tab (`focused="Calendar grid"`) → click "Quick times" (`quick_open=true`, 0 commands) → funnel #1: `due_open=true`, 0 commands (SWALLOWED) → funnel #2: settles + commits |
| P8 | The mirror's publication sites exist and are house-idiom | `due-editor.slint:63-68` (the composition already watches `field-has-focus` for the gain edge), `text-field.slint:144` (`field-focused` out), `text-field.slint:180-187` (the D20 init-publish idiom — a mount-time gain fires no `changed`) |
| P9 | The latch's lifecycle sites on this tree | arms `due.rs:127/:163/:194/:227` (click) + `sync.rs:833/:875`, `interpret.rs:211` (keyboard, untouched); consume `due.rs:632-635`; clears `due.rs:446/:614`, `sync.rs:892/:904`; field home `level_state.rs:59` |
| P10 | The funnel entries | the field's loss `due-editor.slint:107` → `app-window.slint:1337` → `due.rs:180-183`; the dismissed ladder `app-window.slint:1302-1315` (last rung `:1308`); foreign begins `board.rs:477-483`, `effects.rs:1316`; the ruled grid-Tab exit `sync.rs:906` (clears at `:904` first — never swallowed) |
| P11 | The grab mechanics per widget | IconButton grabs inside `clicked` before the seam (`icon-button.slint:153-157`); the arm-touch arms then grabs (`time-field.slint:225-227`) but sits beneath the field (`time-field.slint:219` before the layout at `:251`) and the TextInput press-grabs natively (i-slint-core `items/text.rs:915-919`) |
| P12 | The four test idioms the new tests reuse | `local_midnight`/`window_end_utc` (`journeys_support.rs:95-105`), `journey_state()` (`fixture.rs:463`), `click_field_centre` (`journeys_support.rs:132` — the real-pointer-click helper), the funnel-entry stand-in `invoke_date_editor_focus_lost` (`us2_s1`, `task_detail_card_and_overlay_journeys.rs:44-45`) |

## 4. Tasks — commits in order

1. **`docs(plan)`** — this file, before any code.
2. **`fix(ui): the date editor's click arms arm only when their grab can fire the settle funnel (#2045)`** — ONE atomic commit carrying the fix and
   its journeys (the RED state is demonstrated uncommitted first, TDD
   below; the journeys and the gate compile only together):
   - NEW `crates/taskboard-ui-slint/ui/date-editor-facts.slint` —
     `export global DateEditorFacts { in-out property <bool>
     field-focused: false; }` with the doc comment naming the law (#2045:
     the click arms' gate — the funnel's only click-path entry is the
     field's own focus loss). SPDX header
     `// SPDX-License-Identifier: AGPL-3.0-only`.
   - `ui/compositions/due-editor.slint` — import the global; in the
     existing `changed field-has-focus` handler (`:64-68`) add the publish
     of BOTH edges (`DateEditorFacts.field-focused = self.field-has-focus;`
     — the cursor push stays); add `init => { DateEditorFacts.field-focused
     = due-field.focused; }` (the D20 init publish — the mount autofocus's
     gain fires no `changed`). No layout, no geometry, no callback signature
     changes.
   - `src/adapter/seams/due.rs` — a private helper
     `fn click_grab_can_fire_funnel(window: &AppWindow) -> bool` (reads
     `window.global::<crate::DateEditorFacts>().get_field_focused()`, with
     the #2045 rationale comment), then gate the four arms:
     `:127` (the toggle, both arms — the gate read hoisted above the
     `take()`), `:160-164` (the picker-key click seam — the D-24 guard keeps
     its `picker.is_some()` conjunction), `:193-195` (the D-6 arm),
     `:226-229` (the chevron). Each site's comment states the law: the arm
     guards the grab's funnel skip iff the grab can take the field's focus;
     an ungated arm whose grab fires no funnel strands the one-shot latch
     and swallows the NEXT genuine settle once (#2045). No other change in
     the file: the keyboard arms, the clears, the funnel and
     `apply_picker_key`'s arity are untouched.
   - Tests: the four journeys of §5 in
     `tests/journeys/m3b_overlay_stacking_journeys.rs`, placed next to the
     parent fix's three `us1_*_leaves_no_stale_latch` tests.
   - TDD red/green: write the three RED journeys first (with the fix NOT
     yet applied), demonstrate RED with a targeted
     `scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test journey_suites us1_the_toggle_reopen_click_leaves_no_stale_latch_for_the_next_settle us1_the_quick_chevron_open_after_the_walk_leaves_no_stale_latch_for_the_next_settle us1_the_month_click_from_the_grid_leaves_no_stale_latch_for_the_next_settle`
     (each fails for the swallow reason: `due_open` stays true and no
     command dispatches at funnel #1), then apply the fix and re-run (all
     green, the D-3.4/D-24/D-6 pins green on both runs). The red is
     demonstrated uncommitted; the commit carries the green final state
     only.
   - No keyscope, no keymap, no callback signature changes (the global is
     read, not emitted), no seam inventory change.

## 5. Named tests (exact)

Home for all four: `tests/journeys/m3b_overlay_stacking_journeys.rs`
(the editor-unit walk/settle family — the parent fix's stale-latch tests
live there; `click_field_centre` is the suite's established real-pointer
idiom, `journeys_support.rs:132`; `invoke_date_editor_focus_lost` is the
committed funnel-entry stand-in, `us2_s1`'s idiom). All four seed
`fixture.task1.duedate = Some(local_midnight(2030, 1, 31))` (the pins'
pattern) so the commit expectations are wall-clock-free.

| Test | Status on HEAD | RED reason / typed oracle |
|---|---|---|
| `us1_the_toggle_reopen_click_leaves_no_stale_latch_for_the_next_settle` | RED | Journey: open the editor → `click_field_centre("Calendar")` (close: the grab's funnel consumes the close arm) → `click_field_centre("Calendar")` (reopen: the button already focused — no funnel; HEAD arms the latch) → type `2030-03-01` → `invoke_date_editor_focus_lost()`. HEAD: `due_open` stays true, 0 commands (the swallow). GREEN oracle (typed): `!due_open`, `!date_picker_open`, and exactly one `UpdateTask { duedate: Some(Some(window_end_utc(2030, 3, 1))) … }` — the typed buffer committed on the FIRST settle |
| `us1_the_toggle_close_click_still_guards_the_settle_funnel` (the D-3.4 guard's real-click pin, GREEN on both sides) | GREEN | Journey: open → `click_field_centre("Calendar")` (close). Oracle: `!date_picker_open` AND `due_open` stays true (the editor survived its own grab — the gate must NOT suppress this arm: the field held focus at the click) → `invoke_date_editor_focus_lost()` settles + commits `window_end_utc(2030, 1, 31)`. Guards the gate from over-suppression (if the mirror's init publish ever fails, this REDs) |
| `us1_the_quick_chevron_open_after_the_walk_leaves_no_stale_latch_for_the_next_settle` | RED | Journey: open → `Tab` (the walk to the grid; the walk's own arm is consumed by the grid grab's funnel) → `click_field_centre("Quick times")` (the open arm; HEAD arms ungated) → `invoke_date_editor_focus_lost()`. HEAD: `due_open` stays true, 0 commands. GREEN oracle: `!due_open` + exactly one `UpdateTask { duedate: Some(Some(window_end_utc(2030, 1, 31))) … }` (the seeded buffer, the `us1_tab_from_the_grid_settles_and_exits` mint) |
| `us1_the_month_click_from_the_grid_leaves_no_stale_latch_for_the_next_settle` (the fourth site — the same-law extension) | RED | Journey: open → `Tab` → `click_field_centre("Previous month")` (the picker-key click seam's grab from the grid; HEAD arms ungated) → `invoke_date_editor_focus_lost()`. HEAD: `due_open` stays true, 0 commands. GREEN oracle: as the chevron's |

Rules honoured: one behaviour / one test / lowest layer that can observe it
(the funnel + latch behaviour is adapter+widget integration — the journey
layer is the lowest that sees the whole click→flush sequence; the probe's
legS/legF manifestations are evidence, not tests — the funnel-entry stand-in
is the deterministic oracle); no text/label/status/log assertions — every
oracle is a typed outcome (the model flags, the command channel, the focus
mirror); the seeded dates are fixed constants (the clock discipline — no
wall-clock-read assertion); no upper bounds on success.

**Existing tests that must NOT change** (assertions byte-identical; none of
them may need a diff): `us2_s1_time_field_click_focuses_and_stays_open`
(`task_detail_card_and_overlay_journeys.rs:34` — the D-6 pin; LOAD-BEARING
for the init publish: its direct D-6 seam invocation must still arm, which
holds iff the init publish saw the autofocus gain),
`the_calendar_toggle_keeps_the_armed_editor_and_refocuses_the_field`
(`planner_and_flyouts_journeys.rs:828` — its `click_by_label` a11y invoke
moves no focus, so its arm still fires: the field held focus),
`us1_the_picker_key_click_seam_still_guards_the_settle_funnel` and the
parent fix's two shape journeys (the direct seam invocations run with the
field focused → the gate passes → byte-identical behaviour), the #1829 walk
pins (`us1_tab_walks_from_the_date_field_into_the_open_picker_grid`,
`us1_shift_tab_walks_from_the_grid_back_to_the_field`,
`us1_tab_from_the_grid_settles_and_exits_the_editor_unit`,
`us1_shift_tab_from_the_field_settles_backwards`,
`us1_the_ruled_walk_back_clears_the_grid_latch_for_the_next_settle`,
`us1_the_editor_unit_declares_two_walk_stops_with_the_picker_open`,
`us1_the_scheduled_editor_unit_walks_two_stops_too`),
`steppers_seed_and_step_from_empty` and
`the_due_picker_journeys_reach_the_boundary` (`task_editors_and_today_journeys.rs`).

## 6. Goldens

**NONE. Expected: no golden change.** The change adds a facts-global
publication (a non-rendered global) and a bool gate around existing arm
statements; no `.slint` layout, geometry, colour or text changes; no new
visual state. `tests/goldens/` and `manifest.toml` must show zero diff at
handoff (stage-3 checklist item).

## 7. UX journey law & gates

- Trigger rule (AGENTS §7, `docs/ux_planning.org` §1): bug fix — the
  journeys' verbs are unchanged; **no new UX journey plan**; the accepted
  owner is cited in the header. A pure latch-lifecycle fix adds no
  user-visible verb, badge, view or setting.
- Keyboard-first law (`docs/ux_planning.org` §2.7): no chord changes; the
  fix repairs where pointer clicks strand a latch that then eats keyboard
  settles.
- Gate command (stage 2 self-check, stage 3 re-run):
  `scripts/ux-coverage.sh .artifacts/plans/2026-12-04-m3b-overlay-stacking-contract-ux-plan.md --gate --root .`
- **Baseline on the UNCHANGED tree (measured this session, exit 0):**
  checks 40, FOUND 35, BOUND 5, **MISSING 0**, AMBIGUOUS 0, INVENTORY-MISS
  0, WAIVED 0, UNNOMINATED 0 — stage 2 must leave MISSING 0 (extra
  code-side tests never trip the gate: nominations resolve plan → code).
- Secondary context gate (informational, must not grow):
  `scripts/ux-coverage.sh .artifacts/plans/2026-11-16-task-detail-editor-ux-plan.md --gate --root .`
  (pre-existing MISSING/AMBIGUOUS debt of that pre-#920-format plan,
  untouched by this chunk).

## 8. Risks

1. **The init publish's ordering** (the parent composition's `init` must
   read the child's settled autofocus state — the D20 idiom says the grab
   is synchronous at the field's own init; Slint runs children's inits
   first). If the ordering ever disagreed, `us2_s1` and the new
   close-click pin RED together — stop and report, do not weaken.
2. **A hidden pin of the swallow** (a test asserting the swallowed
   once-behaviour as desired): none found by grep — the committed pins
   assert the opposite (the parent fix's shape journeys). The full nextest
   decides; if one surfaces it pins a limitation (AGENTS §5 no-pins law) —
   stop and report.
3. **The D-24 guard silently lost**: mitigated by
   `us1_the_picker_key_click_seam_still_guards_the_settle_funnel` (the
   direct-invoke pin stays green: the field is focused there) plus the new
   close-click pin plus `the_calendar_toggle_keeps_the_armed_editor_and_refocuses_the_field`;
   stage 3 names all of them.
4. **Gate-lock contention** at stage-2 start: the deferral law applies —
   commit landed work, report "gate deferred: lock held by <holder>", end
   the stage.
5. **Real-platform divergence** (the probe ran the null platform; the
   TextInput press-grab is i-slint-core behaviour, platform-independent,
   and the deferred-funnel ordering the D-3.4 design relies on is the same
   code path): a real-platform-only divergence would be a new finding —
   file, don't stretch this chunk.

## 9. Filed / related issues

- `#2045` — this chunk (closed at merge).
- NEW `backlog:` issue (filed at planning time, see the final report for
  the number): **the intra-picker HH:MM click settles the editor** — the
  D-6 arm-touch sits beneath the field's `TextInput`, whose native
  press-phase focus grab fires the funnel before the release-phase arm can
  fire (measured, §3 P2); the US-2/D-6 "keeps the editor open" contract is
  broken by clicks in the shipped UI. Needs design (the arm mechanism vs
  the native press grab — an overlay above the input would kill cursor
  placement; a press-phase arm needs a hook the widget tree lacks today).
  Filed with the full uniform label set and a permalink to this plan.

## 10. Acceptance checklist (stage 3 verifies each)

1. The three shape journeys exist in
   `tests/journeys/m3b_overlay_stacking_journeys.rs` with the exact §5
   names, assert only typed outcomes, and were RED pre-fix (stage 2's
   report quotes the RED output).
2. The close-click guard pin exists and is green.
3. Every §5 "must not change" test passes with assertions byte-identical
   (`git diff` on the journey files shows ONLY the four new tests).
4. `git diff` on `crates/taskboard-ui-slint/ui/` shows exactly the new
   facts file + the due-editor publication; `tests/goldens/` and its
   manifest show zero diff.
5. The adapter diff matches §4's helper + four gates + comments — nothing
   else; the keyboard arm sites (`sync.rs:833/:875`, `interpret.rs:211`),
   the clears (`sync.rs:892/:904`, `due.rs:446/:614`) and the funnel
   (`due.rs:627-664`) are still present and byte-identical.
6. Full gate green: pre-commit hooks + `scripts/run-quality-gates.sh
   cargo nextest run --workspace`; fmt/clippy/doc-tests/cargo-deny clean.
7. UX gates: the m3b plan's gate exit 0 with MISSING 0 (the §7 baseline);
   the task-detail-editor plan's gate not worse than its baseline.
8. The PR body's "Render review" section states the before → after and the
   in-app reproduction steps (click the calendar toggle twice, then
   Shift+Tab once — before: nothing happens; after: the editor settles).

## 11. Mutation hand-off note

`scripts/mutation-accepted.txt` pins sitting in the files this plan
touches: **NONE.** Verified this session (accept-list read in full, 290
lines): the `taskboard-ui-slint` entries are all `src/presentation.rs`
(text-producing class a/b survivors) and `src/view_state.rs:1952` — none in
`src/adapter/seams/due.rs`, `ui/compositions/due-editor.slint`, the new
`ui/date-editor-facts.slint`, or `tests/journeys/*`. The dispatcher carries
nothing for this chunk; per the 2026-12-16 operator ruling no mutation run
belongs to this chunk either (this note is the hand-off only).

## 12. Sibling overlap (lanes in flight)

| Lane | Files | Overlap with this plan's files |
|---|---|---|
| #1911 (queued, not pushed) | `adapter/sync.rs` (`settle_sibling_popovers`), `adapter/effects.rs` (the OpenMenu arm) | NONE — this plan touches neither file; its funnel entries (`board.rs:477-483`, `effects.rs:1316`) are read-only context |
| #2070/#1801 (open PR #2070, merging) | `adapter/sync.rs`, `adapter/seams/recur.rs`, `support/harness.rs`, pause journeys | NONE — no shared file; the branch base (`70a2a0509`) predates no required commit |
| #2044 (queued) | `adapter/seams/timer.rs` + the pause editor's commit closes | NONE |
| #2081 (open PR, board compact inset) | `ui/board-layout.slint` | NONE |

**Cut order: independent — before or after any of them.** No textual
overlap; a rebase onto a landed sibling touches none of this chunk's hunks.

## 13. Deliberately out of scope (with homes)

- The D-6 arm-touch's deadness / the HH:MM click settling the editor —
  §9's new backlog issue (needs design).
- The three keyboard arm sites' residual staleness (their grabs are
  programmatic and always fire the funnel; no measured defect) — no issue;
  re-derive only if a platform quirk makes a grid hand-over drop its grab.
- The board bar strip (#1932), the modal-takeover opener family
  (#1911/#1916/#2006), the COMMIT closes (#2044) — their own lanes.

---

## Stage-2 prompt (paste-ready)

You are the stage-2 IMPLEMENTATION agent for ONE single-issue chunk in
the taskboard repo (D4id4los/taskboard): GitHub issue #2045 "backlog: the
sanctioned focus-steal arms (toggle, quick chevron, time-field click) leave
the same stale one-shot latch when their click grab never fires the settle
funnel". Plan first:
`/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-ui-date-editor-sanctioned-arms-latch/.artifacts/plans/2026-12-20-date-editor-sanctioned-arms-latch-plan.md`
— read it, the issue (`gh issue view 2045 --repo D4id4los/taskboard`),
and `AGENTS.md` before writing code. The plan is normative; deviate only
with a reason recorded in your final report.

Worktree (created for you — never create, move, lock or delete it):
`/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-ui-date-editor-sanctioned-arms-latch`,
branch `fix/ui-date-editor-sanctioned-arms-latch` (off `origin/main` @
`70a2a0509`). Set
`CARGO_TARGET_DIR=/var/tmp/taskboard-target/fix-ui-date-editor-sanctioned-arms-latch`
explicitly for every cargo invocation; a pre-warm build may hold the gate
lock at your start — that is why a cargo command waits.

Implement exactly the plan's §4 task 2: the new facts global
`ui/date-editor-facts.slint`, the due-editor publication (the changed-edge
publish + the D20-style init publish), the gate helper + the four gated
arms in `src/adapter/seams/due.rs`, and the four journeys of §5 in
`tests/journeys/m3b_overlay_stacking_journeys.rs` (TDD: the three RED
journeys are written and demonstrated RED on the unchanged tree BEFORE the
fix lands; quote the RED output in your final report; the commit carries
the green state; the close-click guard pin is GREEN on both runs).

Traps — the invariants that could silently break:
- The D-3.4/D-24 guards' letters: the arms must still arm whenever the
  field held focus at the click — the gate reads the PRE-GRAB mirror state
  (the funnel is deferred-after-the-seam; the probe's §3 P3 proves it).
  `us1_the_toggle_close_click_still_guards_the_settle_funnel`,
  `us1_the_picker_key_click_seam_still_guards_the_settle_funnel`,
  `us2_s1_time_field_click_focuses_and_stays_open`, and
  `the_calendar_toggle_keeps_the_armed_editor_and_refocuses_the_field`
  must stay green with byte-identical assertions.
- The init publish is load-bearing (`us2_s1` decides it): the D20 idiom —
  a field that mounts already holding focus never sees a `changed` for its
  gain, so `init` publishes `due-field.focused` once. If `us2_s1` REDs,
  STOP and report (plan §8.1) — do not improvise a different mechanism.
- The keyboard arm sites (`sync.rs:833/:875`, `interpret.rs:211`), the
  clears (`sync.rs:892/:904`, `due.rs:446/:614`), `drop_date_picker`'s
  hazard doc, and `settle_date_editor` are byte-identical; no test
  weakened; no golden re-baselined; no keymap/keyscope change; no callback
  signature change; `apply_picker_key`'s arity unchanged; the track-form
  seam (`tracking.rs`) untouched.
- No text assertions; the seeded dates are the pinned constants
  (`local_midnight(2030, 1, 31)` / typed `2030-03-01` →
  `window_end_utc(…)`); no sleeps; deterministic by construction.

DISCIPLINE (binding — `docs/agent_dispatch.org` §2 is the law):
- A subagent is killed after ~600s without observable activity: no command may run silently for long. Anything expected over ~3 minutes runs with the Bash tool's `run_in_background`, polled with short checks and useful work between polls; no sleep-loop pollers. Commit all landed work BEFORE any wait.
- Every cargo invocation goes through `scripts/memory-gate.sh <command>` (full suites only through `scripts/run-quality-gates.sh cargo nextest run --workspace`); never a bare cargo command, never `--no-verify`. Set `CARGO_TARGET_DIR=/var/tmp/taskboard-target/<branch-slug>` explicitly (a slash in a branch name becomes `-`).
- Gate: the pre-commit hooks (automatic) plus `scripts/run-quality-gates.sh cargo nextest run --workspace` (flock-safe, ~4–6 min warm; background + poll). No coverage trio locally (`cargo llvm-cov …` is CI's oracle). Never run `cargo mutants` (a `--list` listing is allowed; no runs) — mutation testing is dedicated-chunk work only.
- Flock deferral (#879): when the gate lock is contended and no other useful work remains, never block — commit all landed work, report "gate deferred: lock held by <holder>", and end the stage; the dispatcher runs the gate.
- Work only inside the worktree named above, on its branch.
- Out-of-scope findings become `backlog:` GitHub issues in `D4id4los/taskboard` the moment they are found (search first: `gh issue list --repo D4id4los/taskboard --state open --search "<terms>"`; comment on the existing issue instead of duplicating). Every NEW issue gets, AT FILING TIME, the complete uniform label set (AGENTS.md §7): `backlog` + one or more category labels (`architecture`, `refactoring`, `testing`, `performance`, `ui`, `dx`, `ci`, `security`, `documentation`, `bug`, `enhancement`, `accessibility`, `storage`, `sync`, `reliability`, `observability`, `scaling`, `design`, `chore`) + exactly one of `p1`/`p2`/`p3` + exactly one of `effort:low`/`effort:medium`/`effort:high` + exactly one of `scope:existing`/`scope:new`; title prefixed `backlog:`; body a summary plus a permalink to the originating plan/report under `.artifacts/`. Use existing labels only; never act on another repository. Report the issue numbers.

Self-checks before handoff: the full gate above; the UX gate
`scripts/ux-coverage.sh .artifacts/plans/2026-12-04-m3b-overlay-stacking-contract-ux-plan.md --gate --root .`
(MISSING must stay 0). Report: commit sha(s), the RED output quote, the
gate results, the UX gate results, any issue numbers. Do NOT push, do NOT
open a PR, do NOT remove the worktree.

---

## Stage-3 prompt (paste-ready)

You are the stage-3 REVIEW agent for ONE single-issue chunk in the
taskboard repo (D4id4los/taskboard): GitHub issue #2045 "backlog: the
sanctioned focus-steal arms (toggle, quick chevron, time-field click) leave
the same stale one-shot latch when their click grab never fires the settle
funnel". Review the landed work on branch
`fix/ui-date-editor-sanctioned-arms-latch` in worktree
`/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-ui-date-editor-sanctioned-arms-latch`
against the plan
`/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-ui-date-editor-sanctioned-arms-latch/.artifacts/plans/2026-12-20-date-editor-sanctioned-arms-latch-plan.md`
(§10 is your acceptance checklist — verify every item; read the issue and
`AGENTS.md` first). Set
`CARGO_TARGET_DIR=/var/tmp/taskboard-target/fix-ui-date-editor-sanctioned-arms-latch`
explicitly for every cargo invocation.

Chunk-specific traps to verify explicitly:
- The four gated arms arm exactly when the field held focus at the click:
  the gate reads the pre-grab mirror state; the close-click guard pin
  (`us1_the_toggle_close_click_still_guards_the_settle_funnel`) proves the
  guard's real-click path survived; `us2_s1_time_field_click_focuses_and_stays_open`
  (the D-6 direct-invoke pin — the init publish is load-bearing),
  `us1_the_picker_key_click_seam_still_guards_the_settle_funnel`, and
  `the_calendar_toggle_keeps_the_armed_editor_and_refocuses_the_field` are
  green.
- The keyboard arm sites (`sync.rs:833/:875`, `interpret.rs:211`), the
  clears (`sync.rs:892/:904`, `due.rs:446/:614`), `drop_date_picker`'s
  hazard doc and `settle_date_editor` are byte-identical; the #1829 walk
  pins and the parent fix's three journeys are green with byte-identical
  assertions; the ONLY allowed diff in the journey files is the four new
  tests.
- The `.slint` diff is exactly the new facts file + the due-editor
  publication; no golden/manifest diff; no keymap/keyscope diff; no test
  weakened.
- The stage-2 report's RED quotes match the three shape journeys' stated
  RED reasons (the swallow, not an unrelated failure).
- Re-run the UX gate (plan §7) against the recorded baseline.

DISCIPLINE (binding — `docs/agent_dispatch.org` §2 is the law):
- A subagent is killed after ~600s without observable activity: no command may run silently for long. Anything expected over ~3 minutes runs with the Bash tool's `run_in_background`, polled with short checks and useful work between polls; no sleep-loop pollers. Commit all landed work BEFORE any wait.
- Every cargo invocation goes through `scripts/memory-gate.sh <command>` (full suites only through `scripts/run-quality-gates.sh cargo nextest run --workspace`); never a bare cargo command, never `--no-verify`. Set `CARGO_TARGET_DIR=/var/tmp/taskboard-target/<branch-slug>` explicitly (a slash in a branch name becomes `-`).
- Gate: the pre-commit hooks (automatic) plus `scripts/run-quality-gates.sh cargo nextest run --workspace` (flock-safe, ~4–6 min warm; background + poll). No coverage trio locally (`cargo llvm-cov …` is CI's oracle). Never run `cargo mutants` (a `--list` listing is allowed; no runs) — mutation testing is dedicated-chunk work only.
- Flock deferral (#879): when the gate lock is contended and no other useful work remains, never block — commit all landed work, report "gate deferred: lock held by <holder>", and end the stage; the dispatcher runs the gate.
- Work only inside the worktree named above, on its branch.
- Out-of-scope findings become `backlog:` GitHub issues in `D4id4los/taskboard` the moment they are found (search first: `gh issue list --repo D4id4los/taskboard --state open --search "<terms>"`; comment on the existing issue instead of duplicating). Every NEW issue gets, AT FILING TIME, the complete uniform label set (AGENTS.md §7): `backlog` + one or more category labels (`architecture`, `refactoring`, `testing`, `performance`, `ui`, `dx`, `ci`, `security`, `documentation`, `bug`, `enhancement`, `accessibility`, `storage`, `sync`, `reliability`, `observability`, `scaling`, `design`, `chore`) + exactly one of `p1`/`p2`/`p3` + exactly one of `effort:low`/`effort:medium`/`effort:high` + exactly one of `scope:existing`/`scope:new`; title prefixed `backlog:`; body a summary plus a permalink to the originating plan/report under `.artifacts/`. Use existing labels only; never act on another repository. Report the issue numbers.

Fix anything you find with its own commit (`fix(ui): …` / `test(ui): …`)
on the branch; a correct test that found a real bug is never weakened
(leave it failing and report if the fix is out of scope, with a proposed
fix prompt). Then hand off at PR-open:

Your scope ends at PR-open: `git push -u origin fix/ui-date-editor-sanctioned-arms-latch`, open the PR to `main` with `gh` (title `fix(ui): the date editor's click arms arm only when their grab can fire the settle funnel (#2045)`, body = summary + a 'Render review' section stating exactly what a human will experience differently (before → after) and how to see it in the running app + test evidence + `Closes #2045`), then STOP — do not watch checks, do not merge, do not comment on or close issues, do not remove the worktree; the dispatcher owns all of that.

Render review content to state: BEFORE — with a task's due editor open:
clicking the calendar toggle twice (close, reopen) arms a stale latch, so
the NEXT settle attempt silently does nothing once — a Shift+Tab walks
focus away while the editor stays stuck open, and opening another editor
while a date is typed DISCARDS the typed date; the same stale latch rides
the quick-times chevron and the picker's month buttons after focus moved
inside the panel. AFTER — every settle attempt commits/discards exactly
per the ruled funnel, first try. How to see it in the running app: open a
task's due editor, click the calendar toggle twice, press Shift+Tab —
before this fix the first Shift+Tab does nothing (and a second walks
further away); after it the editor settles immediately.
