# The popover-walk batch — every fielded-popover close path runs the D20 reset seam; the time-entries walk regains its `rows + 1` inventory and never lands on the hidden grid

- **Date:** 2026-12-21
- **Kind:** stage-1 implementation plan (three-stage dispatch) for three
  medium-tier p2 keyboard bugs, grouped by shape: fielded popovers and
  their masked walks.
- **Branch / worktree:** `fix/popover-walk-batch-2026-12-21` in
  `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-popover-walk-batch-2026-12-21`,
  created at `origin/main` = `15b7afa99` (the planning HEAD; every
  `file:line` below was opened and read on it unless the citation names
  another tree explicitly).
- **Issues:** #2065 (the close-path sweep), #2074 (the pinned walk), #2075
  (the hidden-grid landing). Each closes at its commit.
- **Verdict:** `PLANNED` — all three defects reproduced by reading on
  today's tree; none is already fixed; the remedies follow laws the
  house already pinned (#1801's settle funnel, #2117's census idiom, the
  #1852 note's ruled options). **Needs a ruling: no** (§12 records why).

## 0. Read-first artefacts and the two landing PRs

- Issues read with comments: `gh issue view 2065|2074|2075 --comments`.
  #2065's nine comments are the row ledger this plan's §3.1 table
  reconciles against; nothing below contradicts them.
- `.artifacts/plans/2026-12-20-recur-pause-disarm-reset-seam-plan.md`
  (#1801) — the settle funnel's design and the D20 law table.
- `.artifacts/plans/2026-12-20-host-walk-stops-rearm-plan.md` — the
  #1852 NEEDS-DESIGN note; **on local branch `fix/ui-host-walk-stops-rearm`
  (commit `bbc584d20`), never merged; read via
  `git show bbc584d20:.artifacts/plans/2026-12-20-host-walk-stops-rearm-plan.md`.**
  Its §6 options + recommendation are the remedy source for §5; this
  plan adopts its recommended shape.
- `.artifacts/plans/2026-12-21-timer-setter-keyboard-takeover-plan.md`
  (#2111, commit `109f7fe3e`, branch
  `fix/timer-setter-keyboard-takeover-2026-12-21` — local-only; read via
  `git show 109f7fe3e:<path>`) — the `ContextId::TimerSetter` total mask;
  cross-checked in §6.
- **PR #2117** (`fix/ui-habit-quota-popover-walk`, head `4f8bc631e`,
  OPEN): the quota walk. Read on its tree
  (`git show 4f8bc631e:<path>`): `keyscope.rs` (`popover_walks`,
  `mask_walk_next` doc), `adapter/sync.rs` (the quota Tab arm,
  `disarm_habit_quota` + settle, `open_focus_site`'s `HabitQuota` row,
  `mask_armed`'s census row), `adapter/interpret.rs`
  (`step_mask_walk`), `adapter/mod.rs` (`FocusSeam::HabitQuota` = 19),
  `seams/habit.rs` (the quota commit-close settle),
  `ui/compositions/habits.slint` (the quota panel's extent law, the
  per-stop cursor pushes, the init mount grab),
  `habit_family_journeys.rs` (six legs), `journeys_support.rs`
  (`mask_facts`, `step_tab`, `step_shift_tab`).
- **PR #2107** (`test/ui-track-entries-goldens`, head `d489f6a1f`,
  OPEN, stacked on open PR #2103): adds
  `track-entries-form-1.0-1000.png` (+ geometry sidecar) and
  re-baselines `track-entries-1.0-1000.png` onto the walked-into task;
  §7 states the golden exposure.

## 1. Scope and batch shape

**Two chunks, one branch, one PR** (`fix/popover-walk-batch-2026-12-21`),
one commit per issue:

| Chunk | Issue | Kind | Files | Why separable |
|---|---|---|---|---|
| A | #2065 | Rust seam work: the settle funnel at 12 close-path sites + 12 journey legs | `src/adapter/{sync.rs, refresh.rs, seams/recur.rs, seams/habit.rs, seams/timer.rs, seams/tracking.rs, seams/task.rs, seams/review.rs}` + journeys | Entirely adapter-side; no `.slint` change; no walk-facts change |
| B | #2074 + #2075 | Slint walk-facts work: the closed grid child stops arming/grabbing; the track units re-push the inventory + 4 journey legs | `ui/compositions/date-picker.slint`, `ui/app-window.slint` + journeys | Entirely presentation-side; zero pixels (§7); disjoint from chunk A's files |

Independently reviewable: disjoint files, disjoint test homes, disjoint
laws (chunk A = the D20 census law; chunk B = the walk-facts law).
Commit order on the branch: A's commit, then #2074's, then #2075's
(the #2075 guard's leg stays RED after #2074 — §5.3 states the split).

**Non-goals (both chunks):** no keymap/action/shell change (nothing is
consumed or bound); no `keyscope.rs` edit; no `FocusSeam` table edit; no
golden change; no UX-plan row addition; no `walk-stops` host-level
`changed` generalization (the #1852 note's non-goal 1 — the labels
pair's cursor policy and the editor unit's local push stay out); no
ChildOverlayPanel instantiation-grammar change (option 3 stays recorded
for the widget-grammar round).

## 2. The two laws this batch applies (the evidence framework)

1. **The D20 census law** (`adapter/refresh.rs:246-257`,
   `reset_editing_facts`): all three focus counts to 0 "wherever the
   tree changes without delivering loss events"; a field that mounts
   focused re-publishes on init, so a reset never strands an engaged
   field. The count latch re-baselines on the generation bump
   (`ui/widgets/text-field.slint:90-109`), making every reset
   order-free against the unmounting push.
2. **The settle funnel** (`adapter/sync.rs:982-987` on this tree;
   `:990-996` on the #2117 tree): `reset_editing_facts` +
   `exit_focus_handoff` else `invoke_refocus_view` — the popover
   spelling of the D20 seam (#1801). The one-home: #1801 (recur cancel,
   pause disarm), #2044 (the commit closes), #2090
   (`disarm_timer_setter`), #2117 (the quota disarm + commit) all call
   it; this batch extends it to the remaining paths.
3. **The walk-facts law** (US-2/W-2, D-W2; `ui/widgets/anchored-overlay.slint:230-233`
   `arm()`): a masked host pushes `extent = walk-stops, cursor = 0`;
   each mounted stop consumes its own `focus-index` landing
   (guarded) and re-publishes the cursor on focus gain; the adapter
   clamps (`keyscope.rs:534` `mask_walk_next`; degenerate extent ≤ 1
   pins `next = 0`).

## 3. Chunk A — #2065: every fielded close path runs the reset seam

### 3.1 The close-path classification (every fielded surface, every close path, read on today's tree)

Legend: **COVERED** = a funnel already resets; **RESOLVED** = a landed
chunk's settle already runs; **ROW n** = this batch's fix site.

| Surface (mount) | Close path | Route | Verdict |
|---|---|---|---|
| Capture overlay (`Flow::Capture`, census site) | scrim / Escape / commit | `seams/board.rs:656-661` → `close_capture` → `apply_outcomes`' flow-end funnel (`refresh.rs:216-230`; batch-deferred twin `:74-97`) | COVERED — `reset_editing_facts` + handback. The #2065 comment-4 retraction is confirmed by this read |
| Focus overlay (`Flow::FocusMode`, census site) | scrim / Escape / toggle | `seams/focus.rs:21-28` → `close_focus_mode` → the same flow-end funnel | COVERED. The note-commit face (`focus.rs:38-53`) keeps the overlay open — not a close |
| Board colour strip (`Flow::BoardColorPick`, census site) | commit / dismiss | `Flow` variant → the flow-end funnel | COVERED (no field-unmount close bypasses a flow) |
| Labels overlay, overlay close (`Flow` via `close_labels`, `view_state.rs:3806-3810`) | Escape / outside / close | `seams/task.rs:184-188` → `LabelOverlayDismiss` → `interpret.rs:646-663` → `close_labels` → flow-end funnel | COVERED |
| Labels form child (title `TextField` `labels-overlay.slint:264`, palette hex field) | **form commit** | `seams/task.rs:353-405` (`label_form = None`, overlay STAYS open; flow not ended → funnel skipped) | **ROW 9** |
| | **form cancel** | `seams/task.rs:407-411` (same shape) | **ROW 10** |
| Track-entries overlay, list-face close (`Flow::TrackEntries`) | Escape / outside | `seams/tracking.rs:80-99` → `close_track_entries` (`view_state.rs:3732`) / `interpret.rs:637-640` → flow-end funnel | COVERED |
| Track-entries form child (date field `track-entries.slint:308`, two `TimeField`s `:334/:360`) | **commit close** (overlay stays) | `refresh.rs:1803-1840` `commit_track_form` → `complete_track_entry_form` pops to `TrackEntries` → `flow_ended` false | **ROW 7** |
| | **ladder close** (outside click / Escape on the form face; the child ends, the overlay stays) | `seams/tracking.rs:80-99` → `cancel_top_child` (`view_state.rs:4230`) | **ROW 8** |
| Reflection editor (inline, review view; text field `review-view.slint:532`, `autofocus: false`; adapter-side `reflection_active`, not a flow, not a census site) | **commit** | `seams/review.rs:109-176` (drafts cleared + `refresh_forced`; no reset, no handback) | **ROW 11** |
| | **cancel** | `seams/review.rs:189-200` (same shape) | **ROW 12** |
| Habit quota popover | Escape/Ctrl+g funnel; outside click; commit | `disarm_habit_quota` + the commit-close settle | RESOLVED by #2117 (on its tree: `sync.rs:1219-1224`, `seams/habit.rs:427-441`) |
| Timer setter | Escape funnel; take-over; **commit close** | `disarm_timer_setter` (`sync.rs:1109-1115`, settle landed #2090); the commit seam's settle (#2044, `seams/timer.rs:358-361`); the commit-close echo through the dismiss seam is harmless (the settle precedes the echo) | RESOLVED |
| | **scrim / `close-requested` seam-side dismissal** | `seams/timer.rs:223-234`: `clear_timer_setter` + flag drop + the inline handback pair — **no reset** (both counts can strand: the #2090 walked stops' activation count + a user-focused field's text count) | **ROW 4** |
| Habit pause editor (THROUGH field `autofocus: true`, `habits.slint:454`) | accept; Escape; cancel; take-over | accept settle (#2044, `seams/habit.rs:244-249`); `disarm_habit_pause` settle (#1801, `sync.rs:961-968`) | RESOLVED |
| | **subject-death absorb (mid-pass)** | `refresh.rs:763-773` — flags drop, NO reset | **ROW 6** |
| Series pause editor (THROUGH field `autofocus: true`, `task-view.slint:1917-1920`) | cancel | `seams/recur.rs:208-218` (settle landed #1801) | RESOLVED |
| | **accept (commit)** | `seams/recur.rs:169-201`: flag drop + `route(SeriesPauseCommit)`, NO settle — the field unmounts at the outcome pass with no loss event | **ROW 1** (the issue's most-reachable row: Return-in-field is the natural gesture) |
| | **subject-death absorb (mid-pass)** | `refresh.rs:709-718` — NO reset | **ROW 5** |
| Habit create form (title/quota `autofocus: false`, `habits.slint:297/:315`) | **Escape arm; Cancel seam; toggle discard** | all three funnel into `disarm_habit_create` (`sync.rs:944-960`) — NO settle | **ROW 2** |
| | **commit close** | `seams/habit.rs:279-357`: flag drop + `route(HabitCreateCommit)`, NO settle | **ROW 3** |
| Due/scheduled editor unit, recur editor modal, palette, undo picker, export dialog, cascade confirm, quick-capture create row | their closes | flows (`EditDate`/`EditRecur`/`Palette`) → the flow-end funnel; the fieldless surfaces cannot hold text focus | COVERED / not-applicable |

**Summary: 24 classified paths; 14 covered or resolved; 12 remaining
fix sites (rows 1-12) across 7 files.** Every row's strand bite is the
same: the count sticks, the key doorway forces `SetMode(Insert)`
(`sync.rs:408-427` on this tree) and the printable monopoly swallows
bare printables (`:429-446`) until some unrelated reset seam fires.

### 3.2 The fix shape (decided)

**The one-home funnel at each site — never a new mechanism.** Three
spellings, by what the close leaves mounted:

- **`settle_popover_disarm_facts`** (reset + handback) where the close
  unmounts the whole popover/editor and nothing re-grabs: ROW 1 (after
  the `route`, the #2044 placement — `seams/habit.rs:244-249` verbatim),
  ROW 2 (the funnel's last line, the `disarm_habit_pause` verbatim
  shape — covers all three entries at once), ROW 3 (after the route,
  #2044's placement), ROW 4 (replaces the seam's inline handback pair —
  the funnel carries it; the `disarm_timer_setter` #2090 shape),
  ROW 5/6 (guarded, below), ROW 11/12 (the reflection editor's seams;
  the whole editor closes and the review view has no height-edge grab —
  the handback's view-scope refocus is the restore).
- **`reset_editing_facts` only** (the modal-takeover arms' direct-call
  spelling) where the parent surface stays open and its own height-edge
  grab restores focus: ROW 7 (in `commit_track_form`, after
  `finish_mutation`, success path only — the panel-scope's
  `changed height` grab `track-entries.slint:176` takes the keyboard
  back; a settle's `invoke_refocus_view` here would yank focus to the
  view scope BEHIND the still-open overlay), ROW 8 (same, only on the
  `cancel_top_child` arm — bind the match result first), ROW 9/10 (the
  labels form faces — the labels panel's `changed height` grab
  `labels-overlay.slint:137-139` is the restore; the palette leg's
  no-handback precedent, `effects.rs:557-561`).
- **The absorbs, guarded on the flip** (ROWS 5/6): the absorb blocks run
  on every derive pass where the subject lacks the flag — an
  unconditional settle would fire a spurious reset + refocus on every
  pass. Shape:
  `let was_open = self.recur_pause_open; self.recur_pause_open = false; … if was_open { self.settle_popover_disarm_facts(window); }`
  (the habit twin mirrors it over `habit_pause_open`). The settle runs
  mid-pass before the push unmounts the editor — order-free by the
  generation latch, and the view-scope refocus lands before the field
  dies (no stranded focus window).

**Duplication-gate note:** twelve one-line funnel calls + two-line
comments are not a SonarCloud duplication block (the gate counts
≥10-line duplicate segments; #1801/#2117 landed the same idiom at five
sites). No shared-helper-with-token machinery is warranted for
one-line calls.

**Why not a lower-layer single test for the law:** the law's instances
ARE the paths (each seam is a distinct site with distinct staging); a
structural "every close funnel calls the settle" scan would be a
source-text assertion in disguise (AGENTS §5 no-text-assertions) and
would pin today's file layout, not behaviour. The twelve legs below are
the law's lowest-layer pins, one per path; #2117's review verified its
rows exactly this way (remove the settle row, the leg fails).

### 3.3 The RED/GREEN leg catalogue (all journey_suites legs; every leg RED on the un-edited tree, GREEN after the row's settle lands)

Staging recipes cite existing helpers: `reopen_journey` +
`add_closed_entry` (`track_entry_reopen_journeys.rs:25/:57`),
`invoke_habits_create_asked` + the `Habit title` field click
(`habit_family_journeys.rs:552/:566`), the series staging
(`pause_span_journeys.rs:602-646`), `harness.text_focus_count()` /
`harness.activation_focus_count()` (`tests/support/harness.rs:343/:351`),
`click_field_centre` (`journeys_support.rs:132`), the chord-survival
face `Ctrl+Shift+m` → `KeyboardState.menu_open` (the #2117 leg's
`habit_family_journeys.rs` shape). Each census leg asserts:
count stuck (RED) → after the fix 0, plus one keyboard-survival
proposition (the chord resolves right after).

| Leg (home file) | Staging → close | RED reads |
|---|---|---|
| `us5_s4_series_pause_accept_close_rebaselines_the_census` (`pause_span_journeys.rs`) | series editor mount (THROUGH field autofocus → count 1) → `invoke_task_recur_pause_accepted(legal date)` | `text_focus_count() == 0` after the close; stuck 1 today; chord survives |
| `us2_s3_create_disarm_escape_rebaselines_the_census` (`habit_family_journeys.rs`) | create form → `click_field_centre("Habit title")` → Escape | count 0 after; stuck 1 |
| `us2_s3_create_commit_close_rebaselines_the_census` (`habit_family_journeys.rs`) | create form → click title → type → Return (the `us1_s2` route) | count 0 after the commit; stuck 1 |
| `us4_s5_setter_scrim_dismissal_rebaselines_the_census` (`m3b_overlay_stacking_journeys.rs`) | setter open → walk to a preset stop (activation count 1, the #2090 walk) → `invoke_timer_setter_dismiss_requested()` | both counts 0 after; stuck |
| `us5_s7_series_pause_subject_death_rebaselines_the_census` (`pause_span_journeys.rs`) | series editor, field focused → delete the task (the remove route) → the pass absorbs | count 0 after the editor unmounts; stuck 1 |
| `us2_s1_habit_pause_subject_death_rebaselines_the_census` (`habit_family_journeys.rs`) | habit pause editor, field focused → the habit dies (the remove grammar) | count 0; stuck 1 |
| `us1_s1_track_form_commit_close_rebaselines_the_census` (`track_entry_reopen_journeys.rs`) | overlay + one seeded row → form open → click the date field → type a legal span → `invoke_track_form_commit_requested()` | count 0 after (overlay stays open); stuck 1 |
| `us1_s1_track_form_ladder_close_rebaselines_the_census` (`track_entry_reopen_journeys.rs`) | overlay + form open → field focused → `invoke_track_entries_dismiss_requested()` (the ladder arm) | count 0 after (overlay stays on the list face); stuck 1 |
| `us1_s1_labels_form_commit_close_rebaselines_the_census` (`labels_and_keymap_parity_journeys.rs`) | labels overlay → `invoke_labels_overlay_add_requested()` → click the title field → type → `invoke_labels_overlay_form_commit_requested()` | count 0 after; stuck 1 |
| `us1_s1_labels_form_cancel_close_rebaselines_the_census` (same file) | same staging → `invoke_labels_overlay_form_cancelled()` | count 0 after; stuck 1 |
| `us4_s2_reflection_commit_close_rebaselines_the_census` (`notifications_clicks_and_review_journeys.rs`, reuse `seeded_reflection_entry` :1034) | review view → open the reflection editor (the row-activated seam) → click the text field → `invoke_reflection_editor_committed()` | count 0 after; stuck 1 |
| `us4_s2_reflection_cancel_close_rebaselines_the_census` (same file) | same staging → `invoke_reflection_editor_cancelled()` | count 0 after; stuck 1 |

The existing legs that touch these paths (`us1_s2_create_title_draft…`,
`us1_s3_create_target_pick…`, the m3b scrim leg, the labels form legs)
are asserted-additive: none is weakened; none currently reads the
census, so all stay GREEN unchanged.

### 3.4 Chunk A TDD order

1. Write the twelve legs FIRST; run them RED on the un-edited tree
   (§10's filter spelling); paste the RED output into the commit body.
2. Land the twelve fix lines (one commit, `fix(ui):` subject per §15).
3. Re-run the twelve legs GREEN; run the throwaway reddening per the
   most load-bearing rows (remove ROW 2's settle →
   `us2_s3_create_disarm_escape…` RED again; remove ROW 7's reset →
   the track commit leg RED; snapshot nothing — Rust-only, revert by
   `git checkout -- <file>` after each).
4. Fast gate + the UX gate lines (§8) byte-identical.

## 4. Chunk B, part 1 — #2074: the inventory reaches the mask

### 4.1 Mechanism (re-verified on today's tree — the #1852 note's anatomy holds at every cite)

The overlay opens on a fresh unit mount: the host arms
(`anchored-overlay.slint:235-237` / the modal twin
`modal-dialog-host.slint:192-194`) with `walk-stops = rows + 1`
(`app-window.slint:1639-1641` detail, `:1785-1787` modal) — then the
grid child, instantiated CLOSED inside its `ChildOverlayPanel`
(`child-overlay-panel.slint:179-180`: `visible: root.open`, init runs
at the parent unit's mount), overwrites the facts: the DatePicker's
self-hosted arm fires at init (`date-picker.slint:161-164`,
`mask-stop: 0` default `:83` — neither track mount passes it,
`app-window.slint:1710/:1854`), writing `extent = 1; cursor = 0` AFTER
the host's arm (declaration order: host `:1623/:1783`, child
`:1701/:1845`). The walk is degenerate-pinned (`mask_walk_next`, extent
≤ 1 → `next = 0`): Tab re-lands row 0 forever; the add affordance
(stop `rows.length`, `track-entries.slint:547/:557-566`) is
unreachable. The editor unit is unaffected because its picker mounts
`mask-stop: 1` (`app-window.slint:1373`) — its init is silent and its
host's arm lands (pinned `us1_the_editor_unit_declares_two_walk_stops_with_the_picker_open`,
`m3b_overlay_stacking_journeys.rs:2264`).

### 4.2 The fix (decided: the #1852 note's Option 1 + the init half of Option 2)

1. **The `walk-live` knob on the shared DatePicker** (`in property <bool>
   walk-live: true;` beside `mask-stop` at `date-picker.slint:83`,
   default byte-identical): the grid-scope's init arm becomes
   `if (root.mask-stop == 0 && root.walk-live) { … }`. The two track
   mounts bind `walk-live: root.track-form-grid-open`
   (`app-window.slint:1710/:1854`) — the closed-instantiated grid never
   arms at mount; the editor unit (unbound → default true) is
   untouched.
2. **The mount-side re-push at the two track units** (the note's
   Option-1 sketch verbatim, backward id reference, declared AFTER the
   host in each unit):
   ```slint
   property <int> watch-panel-walk: track-entries-host.panel-height;
   changed watch-panel-walk => {
       MaskWalkFacts.extent = track-entries-host.walk-stops;
       MaskWalkFacts.cursor = 0;
   }
   ```
   (`app-window.slint`, inside `track-unit` after the host; the modal
   twin over `track-entries-modal-host`.) The realized-height edge
   fires after the mount cascade (the grid's init has already run —
   with the knob the init no longer writes), on every form↔list flip
   and every rows change (delete/commit) — exactly the flip set. Grid
   open/close does not change the host panel's height (the grid is a
   sibling panel), so the open grid's own face stays untouched.
   Precedent: the editor unit's `watch-picker-walk`
   (`app-window.slint:1275-1279`) and the labels/quota panels' extent
   laws (`labels-overlay.slint:149-156`, #2117's
   `quota-editor.watch-extent` + the #854 binding).

**Result:** the list face reads `(armed, rows + 1, 0)` at mount and
after every flip; the form face reads `(armed, 1, 0)` by law (not by
the accident of the overwrite); the walk advances and the add
affordance is reachable. The host-level `changed walk-stops`
generalization stays out (the note's non-goal 1).

### 4.3 The RED/GREEN legs (all in `track_entry_reopen_journeys.rs`, the time-storage plan's nominated home)

| Leg | Asserts | RED today |
|---|---|---|
| `us1_s1_the_entries_overlay_declares_rows_plus_one_walk_stops` | overlay open with ONE seeded row + settle ticks → `mask_facts()` == `(true, 2, 0)` (the #2117 helper, available post-#2117; else the m3b file-local triple) | reads `(true, 1, 0)` |
| `us1_s2_the_list_walk_reaches_the_add_affordance` | overlay + one row → `step_tab()` hops: row 0 (`focused_label()` = the row's label) → `"Add time entry"`; then activate → `get_track_form_open()` | step 2 re-lands row 0; the affordance unreachable |
| `us1_s2_the_form_face_keeps_the_degenerate_clamp` (stays-GREEN guard, must STAY passing after the fix) | overlay → form open → `mask_facts() == (true, 1, 0)`; walk steps: `focus-index` never exceeds 0 AND `KeyboardState.date_picker_grid` never flips true | passes today by accident; §5's landing guard is what keeps the second clause green — it goes GREEN-only after #2075's commit (stated in §5.3) |

## 5. Chunk B, part 2 — #2075: the landing edge never grabs the hidden grid

### 5.1 Mechanism (re-verified)

The grid-scope's landing edge is unguarded —
`date-picker.slint:168-174`: `changed watch-mask-nonce => { if
(MaskWalkFacts.armed) { self.focus(); MaskWalkFacts.cursor = 0; } }` —
no open/visibility guard and no `focus-index == mask-stop` check
(every other consumer guards its index: the rows
`track-entries.slint:465-470`, the add affordance `:557-566`, the
labels panel's `grab-mask-control`, the quota's
`grab-mask-control`). Under the form (rows unmounted, extent 1 → the
degenerate landing `focus-index = 0`) the always-instantiated closed
grid grabs: focus lands on an unpainted, unhittable widget — the
probe's `focused = Some("Calendar grid")` (#2075 body; the
`KeyboardState.date_picker_grid` bit is the typed mirror,
`app-window.slint:3192`).

### 5.2 The fix (decided: the note's Option 2 landing half)

The same `walk-live` knob guards the landing edge, plus the index
check the other consumers carry:

```slint
changed watch-mask-nonce => {
    if (MaskWalkFacts.armed && root.walk-live
            && MaskWalkFacts.focus-index == root.mask-stop) {
        self.focus();
        MaskWalkFacts.cursor = 0;
    }
}
```

- Track grids (`walk-live` bound to the panel bit): closed → no grab
  (the degenerate landing stays put — the panel-scope's unaddressed
  edge `track-entries.slint:214-220` declines too since
  `focus-index 0 < extent 1`, so nothing steals; the walk step is a
  no-op, which is the note's §5 target state "grabs a painted stop or
  stays put"); open → grabs only when the landing IS its stop (index 0
  == mask-stop 0), the painted, hittable calendar.
- Editor unit (default `walk-live: true`, `mask-stop: 1`): the edge now
  fires only when the walk lands exactly on the grid's stop. Verified
  non-regression by read: under the editor unit the bare Tab pair is
  consumed by the `due_tab_walks` arm before the walk tail
  (`special_scope_arms`, `sync.rs` on the #2117 tree ~`:859-950`), so
  the mask walk's nonce bumps under the unit arrive only at the
  grid-phase hand-over — the ruled `us1_*` pins (`m3b…:2264/:2343/:2419/:2470`)
  hold. The note's non-goal 3 (the editor back-step's participation)
  stays recorded, untouched.

### 5.3 Commit/leg split

#2074's commit carries the knob + init guard + the two watchers +
§4.3's legs; #2075's commit carries the landing-edge guard + its leg.
After #2074 alone, §4.3's third leg's second clause (the grid bit never
flips) is still RED — the degenerate landing still grabs the closed
grid; the clause's leg is written in #2075's commit as
`us1_s2_form_face_walk_never_lands_on_the_hidden_grid`:
overlay → form open → walk steps → assert
`!KeyboardState.get_date_picker_grid()` after every step and the
panel-scope keeps focus (`focused_label()` stays the form scope, with
the #1846 caveat: text-input readings may be `None` — the grid-bit
assert is the typed oracle, never the label). RED on the un-edited tree
(the probe's `Some("Calendar grid")` alternation) and RED after #2074
alone; GREEN after #2075.

## 6. Sibling cross-checks

- **PR #2117 (lands first):** overlaps `keyscope.rs`, `adapter/sync.rs`,
  `seams/habit.rs` — chunk A's edit lines are disjoint symbols
  (`disarm_habit_create`, the recur/timer/labels/review/tracking seams;
  #2117 touches `disarm_habit_quota`, the quota Tab arm, the census
  rows). **Stage 2 starts only after #2117 has landed; rebase onto
  `origin/main` first.** All chunk-A `sync.rs`/`keyscope.rs` line
  numbers in this plan are taken on the #2117 tree where the files
  overlap; the my-tree numbers for those two files shift by #2117's
  hunks (+7 net lines before `disarm_habit_quota`).
- **PR #2111 (the timer-setter total mask):** shared files
  `keyscope.rs` (its `scope_stack` arm), `adapter/sync.rs` (its
  `sync_view_context` mirror pull), `actions.rs`/`shell.rs`/`presets.rs`
  (untouched by this batch). Chunk A's sites are different functions —
  **no textual conflict in either landing order**; recommended order:
  #2111 lands before stage 2's chunk-A commit (it rebases cleanly either
  way; #2111's plan itself cites #2117's tree, so #2117 → #2111 → this
  batch is the clean chain). #2111 does not touch
  `on_timer_setter_dismiss_requested` (its decision 2 keeps the
  doorway arm; the scrim seam stays mine).
- **PR #2107:** re-baselines the two track-entries goldens (§7). Stage 2
  must rebase onto a `main` that already carries #2107, or verify the
  committed PNG bytes it must keep identical are the post-#2107 ones —
  byte-identical either way because chunk B writes no pixels.

## 7. Golden ledger — NONE may change (STOP rule)

Committed goldens capturing the touched surfaces (post-#2107 set):
`track-entries-1.0-1000.png` (the LIST face), `track-entries-form-1.0-1000.png`
(+ `.geometry.toml`, the FORM face — both added by #2107),
`labels-overlay-1.0-1000.png`, `labels-form-open-1.0-1000.png`,
`labels-form-open-light-1.0-1000.png`, `capture-overlay-1.0-{600,1000,1500}.png`,
`focus-overlay-1.0-1000.png`, `focus-overlay-light-1.0-1000.png`,
`recur-editor-modal-1.0-1000.png`, `recur-editor-detach-armed-1.0-1000.png`,
`today-habits-1.0-1000.png`, `today-habits-kiosk-0.5-1000.png`,
`habit-history-1.0-1000.png`, plus #2107/#2103's `habit-edit-*.png` cells.
Chunk A writes only Rust seam statements (no mount/facts change at rest);
chunk B writes only facts globals and landing guards — at-rest pixels and
geometry are untouched. **The comparator must show every golden
byte-identical; any golden/geometry diff is a design question, a STOP**
(the #1852 note §9's rule, restated). The PR review must extract the
goldens from the single commit trees and compare against the parents —
there must be zero golden-touching commits.

## 8. UX journey law

User-visible keyboard behaviour changes (walk reachability, landing
target, census survival) — all are restorations of already-specified
steps, like #1801: "adds NO verb, badge, view, or setting, so no plan
gains a row and no gate number moves". Governing plans, cited not
edited:

- `.artifacts/plans/2026-12-14-time-storage-unification-ux-plan.md` —
  US-1/S1–S2/S5 (the overlay's mount, the row walk's keyboard twin, the
  walk's re-read), US-5 (the series pause editor's steps). Gate
  measured TODAY on this tree (planning HEAD):
  `checks: 66, FOUND: 62, MISSING: 0, AMBIGUOUS: 0, BOUND: 4,
  INVENTORY-MISS: 0, WAIVED: 0, UNNOMINATED: 0`, exit 0.
- `.artifacts/plans/2026-12-04-m3b-overlay-stacking-contract-ux-plan.md` —
  US-2/S1–S3 (the track panel + grid pair), US-4 (the setter/quota
  faces; #2111 will amend the US-4/S2 row's wording, not the count).
  Gate measured TODAY: `checks: 40, FOUND: 35, MISSING: 0, AMBIGUOUS: 0,
  BOUND: 5, INVENTORY-MISS: 0, WAIVED: 0, UNNOMINATED: 0`, exit 0.
- `.artifacts/plans/2026-12-03-m3a-confirm-strip-and-autofocus-ux-plan.md`
  (US-84's count-oracle record — the census legs' oracle blessing).
  `.artifacts/plans/2026-11-03-habit-ux-trio-plan.md` (the create/pause
  legs' home; predates the gate — cited as journey home only).

Stages 2 and 3 re-run BOTH gated plans (`bash scripts/ux-coverage.sh
<plan> --gate` — note: the script is bash, not python) and require the
identical lines. New legs use existing step tokens as name prefixes
(`us1_s1_…`, `us4_s5_…`), so no nomination drifts (the gate resolves
nominations by fn-boundary; additions cannot turn FOUND into
MISSING/AMBIGUOUS).

## 9. Accept-list inventory

`grep -n 'taskboard-ui-slint/src' scripts/mutation-accepted.txt` → 78
rows: `presentation.rs` ×76 (text-producing phrase pins, #1600) +
`view_state.rs:1970` ×1 (the pane-toggle ± equivalence, #1602; shifted
2026-12-21 by the UI/dx batch #2133). **Zero rows in any file this
batch touches** (`sync.rs`, `refresh.rs`, `seams/*`,
`date-picker.slint`, `app-window.slint`, the journey files); no `.slint`
row exists anywhere in the list. Agents never edit the list; the
dispatcher carries shifted rows.

## 10. Measurement protocol (what stage 2 pastes, verbatim, into commit bodies)

1. **Per-leg RED output on the un-edited tree** (chunk A: all twelve;
   chunk B: #2074's two RED + the third's first clause, then #2075's
   leg RED post-#2074). Filter spelling (binary separate, names in ONE
   `-E`):
   ```sh
   scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint \
     --test journey_suites \
     -E 'test(us1_s1_the_entries_overlay_declares_rows_plus_one_walk_stops) | test(us1_s2_the_list_walk_reaches_the_add_affordance)'
   ```
   (the branch target dir is exported by the gate; never set
   `CARGO_TARGET_DIR` by hand).
2. **GREEN after the fix** — the same filter, the pass lines.
3. **The throwaway reddening** of the load-bearing rows (§3.4 step 3,
   §4/§5's guard removals) with the resulting RED line, then revert
   (`git checkout -- <file>`; for chunk B snapshot the two `.slint`
   files before each throwaway edit).
4. **Gate summaries:** the pre-commit hook output (fmt + gated clippy)
   per commit; `scripts/run-quality-gates.sh cargo nextest run
   --workspace` (backgrounded, short polls; flock deferral per the
   long-command discipline); `cargo test --doc --workspace` via the
   same wrapper; `cargo deny check`; the two UX gate lines (§8).
5. Stage 3 re-runs the fast gate post-rebase; CI owns the coverage trio
   and the goldens (the PR's Golden job is the pixel oracle — a diff
   there is a STOP, never a re-baseline).

## 11. Risk register

- **R1 — the absorbs' guarded settle fires mid-pass** (ROWS 5/6): the
  settle's `invoke_refocus_view` runs before the push unmounts the
  editor. Mitigation: the generation latch makes the reset order-free;
  the refocus targets the ever-mounted `key-root`. The legs drive a
  real subject death mid-editor; if the leg proves the mid-pass refocus
  fights the unmount (a flake or a wrong-focus assert), the fallback is
  a `pending`-style consume at the pass end — decide only on leg
  evidence, record the choice in the commit body.
- **R2 — the track/labels reset-only rows leave focus stranded if the
  height-edge grab does not fire** (a zero-height list face, e.g. the
  last row deleted via the form commit): the legs stage the populated
  faces; stage 2 verifies the unaddressed-landing edge still holds the
  panel-scope on the empty list (the degenerate landing stays put — §5.2)
  and notes it in the commit body if a face needs the panel grab.
- **R3 — the `walk-live` knob's default-ture consumers**: only three
  DatePicker instantiations exist (the census, note §4): the editor unit
  (ruled pins hold) and the two track grids (bound false-when-closed).
  No other consumer can drift.
- **R4 — chunk B's third leg depends on #2117's `mask_facts`/`step_tab`**
  helpers: stage 2 starts post-#2117, so they exist; if the rebase
  renamed them, use the m3b file-local triple (the legs' imports are
  mechanical).
- **R5 — the label staging on the create-form legs** (`click_field_centre`
  needs the field addressable at 1000×900): the `us1_s2` recipe already
  does exactly this; copy its `set_window_size(1000, 900)` preamble.
- **R6 — stage-2 quota:** twelve legs + four slint edits is the batch's
  full width; if the stage stalls, the dispatcher completes from landed
  commits (the discipline's stage-exit verification), never re-dispatches
  blind.

## 12. Needs a ruling: no

The dispatch instructed the remedy decision with evidence against the
house precedent; the design note's recommendation (Option 2 = Option 1 +
the default-preserving knob), the #854/#2117 panel-owned extent idiom,
and the recorded stop inventory (list `rows + 1`, form 1 —
`app-window.slint:1636-1641`'s recorded intent + the time-storage
plan's US-1 rows) settle every question this batch raises. #1852's
parked ruling question ("where a walk-stops re-arm belongs") is
answered by this plan's §4.2 — the operator reviews that answer at the
PR (the merge class below already holds the PR for keyboard review);
the dispatcher may comment the resolution on #1852 at merge. No GUI
mockup sheet is required (no visual/UX option is proposed — keyboard
behaviour only, zero pixels).

## 13. Gate commands (the exact spellings stages 2-3 run)

```sh
cargo fmt --all -- --check
scripts/memory-gate.sh cargo clippy --workspace --all-targets -- -D warnings
scripts/run-quality-gates.sh cargo nextest run --workspace
scripts/run-quality-gates.sh cargo test --doc --workspace
cargo deny check
bash scripts/ux-coverage.sh .artifacts/plans/2026-12-14-time-storage-unification-ux-plan.md --gate
bash scripts/ux-coverage.sh .artifacts/plans/2026-12-04-m3b-overlay-stacking-contract-ux-plan.md --gate
```

The pre-commit hook runs fmt + gated clippy automatically. No coverage
trio locally (CI's Code Coverage job is the oracle). No `cargo mutants`
(operator ruling 2026-12-16). Never `--no-verify`.

## 14. Stage prompts

### Prompt 2.A — chunk A (#2065)

```text
You are the STAGE-2 IMPLEMENTATION agent for chunk A of the popover-walk batch (issue #2065), branch fix/popover-walk-batch-2026-12-21, worktree /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-popover-walk-batch-2026-12-21. The CWD TRAP: the shell tool resets cwd between commands — EVERY command starts with `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-popover-walk-batch-2026-12-21 && `. Read files by absolute path under the worktree. Do NOT run scripts/worktree-doctor.sh; do not recreate the worktree; never touch the main checkout or another worktree.

GATE: this stage starts only after PR #2117 has landed — `git fetch origin --prune` and rebase the branch onto origin/main FIRST (drop already-merged duplicates per AGENTS §8's rebase dance; PR #2107 must also be in, or verify the two track-entries goldens it re-baselines are the committed ones). If PR #2111 has landed too, expect zero conflicts (its sync.rs hunks are sync_view_context, not the disarm sites).

1. Read AGENTS.md, docs/agent_dispatch.org, docs/testing_strategy.org §6, and the plan .artifacts/plans/2026-12-21-popover-walk-batch-plan.md — §3 is your normative spec (the 12-row classification table, the three fix spellings, the leg catalogue). The plan's line numbers were read on origin/main @ 15b7afa99 + the #2117 tree; re-locate every anchor before editing.
2. TDD: write the TWELVE legs of §3.3 first, in the named journey files (all are modules of the journey_suites binary). RED-demonstrate each on the un-edited tree and paste the RED output into the commit body. Filter spelling — binary selector separate, test names together in ONE -E:
   `scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test journey_suites -E 'test(leg_a) | test(leg_b)'`
   Restate of the long-command discipline: any command you expect to exceed ~5 minutes runs backgrounded with short polls and useful work between polls; commit all landed work BEFORE any wait; if the gate lock is contended and no useful work remains, commit and report "gate deferred: lock held by <holder>" — never block. NEVER run cargo bare: every cargo invocation routes through scripts/memory-gate.sh (targeted) or scripts/run-quality-gates.sh (the suite). The coverage trio NEVER runs locally (CI's Code Coverage job is the oracle). No sleep-loop pollers; poll a predicate with a deadline.
3. Land the TWELVE fix sites of §3.2 in ONE commit — the exact spellings: settle_popover_disarm_facts at rows 1/2/3/4/11/12 (row 4 REPLACES the inline handback pair; rows 5/6 GUARD the settle on the flag flip); reset_editing_facts only at rows 7/8/9/10 (row 8 binds the cancel_top_child result first). Two-line comments name the law and the row number. No other file changes. Every commit standalone (rebase-merge hygiene): the legs and the fix land in ONE commit (the RED intermediates are pasted, not committed).
4. HARD RULES: never --no-verify; never cargo mutants; never edit scripts/mutation-accepted.txt; no push, no PR; SPDX headers already exist (no new files planned — if you must add one, MIT OR Apache-2.0 + #![forbid(unsafe_code)]); no text assertions (typed outcomes only); no tokio::time::sleep; the #1846 caveat: never assert focused_label() on text inputs — the census counts are the oracle.
5. Throwaway reddening (§3.4 step 3): remove row 2's settle → its leg RED; remove row 7's reset → its leg RED; `git checkout -- <file>` to revert; note the RED lines in the commit body.
6. Gates: the pre-commit hooks (automatic), then `scripts/run-quality-gates.sh cargo nextest run --workspace` and `cargo test --doc --workspace` and `cargo deny check` (backgrounded, short polls; flock deferral per item 2). cargo fmt --all -- --check clean.
7. Backlog issues: open/comment on `backlog:` GitHub issues the moment you find out-of-scope work (AGENTS §7 standing authorization; "no push" never means "no issues"); complete label set at filing; search first. Report the numbers.
8. No push, no PR — shipping is stage 3's task. Report: per-leg RED/GREEN evidence, the gate summaries, any deviation from the plan and why.
```

### Prompt 2.B — chunk B (#2074 + #2075)

```text
You are the STAGE-2 IMPLEMENTATION agent for chunk B of the popover-walk batch (issues #2074 + #2075), branch fix/popover-walk-batch-2026-12-21, worktree /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-popover-walk-batch-2026-12-21 (chunk A's commit already landed here). The CWD TRAP: EVERY command starts with `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-popover-walk-batch-2026-12-21 && `. Do NOT run scripts/worktree-doctor.sh; never touch the main checkout or another worktree.

GATE: starts after PR #2117 has landed (chunk A's gate); rebase onto origin/main first. PR #2111 may land any time — no conflict (you touch no keymap file).

1. Read AGENTS.md, docs/testing_strategy.org §6, the plan §4-§5 (normative), and the #1852 design note: `git show bbc584d20:.artifacts/plans/2026-12-20-host-walk-stops-rearm-plan.md` (§2 anatomy, §6 options, §14 sketch). Re-locate every anchor on the current tree before editing.
2. TDD, TWO commits:
   - Commit 1 (#2074): the walk-live knob (in property <bool> walk-live: true, at date-picker.slint beside mask-stop) + the init-arm guard (mask-stop == 0 && walk-live) + the two track mounts bind walk-live: root.track-form-grid-open + the two panel-height watchers (the plan §4.2 sketch verbatim, declared AFTER each host). Write §4.3's three legs FIRST; demonstrate the two RED legs on the un-edited tree and paste the RED output; the third leg's first clause (form face reads (true, 1, 0)) must stay GREEN through this commit.
   - Commit 2 (#2075): the landing-edge guard (armed && walk-live && focus-index == mask-stop) at date-picker.slint:168-174. §4.3's third leg's second clause and the new leg us1_s2_form_face_walk_never_lands_on_the_hidden_grid are RED after commit 1 and GREEN after commit 2 — demonstrate both states, paste both outputs.
3. Filter spelling and the long-command discipline: EXACTLY as prompt 2.A items 2-3 state (memory-gate/run-quality-gates routing, backgrounded waits, flock deferral, never bare cargo, no coverage trio, no sleep pollers).
4. GOLDENS ARE A STOP: chunk B must move zero pixels. The committed track-entries/labels/habit goldens (plan §7) must come out byte-identical; if any golden or geometry diff appears, STOP and report — never re-baseline (the PR's Golden job is the oracle).
5. HARD RULES: never --no-verify; never cargo mutants; never edit scripts/mutation-accepted.txt; no push, no PR; snapshot the two .slint files before each throwaway edit; the editor unit's us1_* m3b pins must stay GREEN (run them: -E 'test(us1_the_editor_unit_declares_two_walk_stops_with_the_picker_open) | test(us1_tab_walks_from_the_date_field_into_the_open_picker_grid) | test(us1_shift_tab_walks_from_the_grid_back_to_the_field) | test(us1_tab_from_the_grid_settles_and_exits_the_editor_unit)').
6. Gates: hooks + run-quality-gates.sh nextest/doc/deny + fmt; then BOTH UX gates byte-identical to the plan §8 lines: `bash scripts/ux-coverage.sh .artifacts/plans/2026-12-14-time-storage-unification-ux-plan.md --gate` and `bash scripts/ux-coverage.sh .artifacts/plans/2026-12-04-m3b-overlay-stacking-contract-ux-plan.md --gate` (bash, not python).
7. Backlog issues per the standing authorization; report numbers. No push, no PR. Report: RED/GREEN evidence per commit, the gate + UX-gate lines, golden byte-identity statement, deviations.
```

### Prompt 3 — stage 3 (both chunks, one review)

```text
You are the STAGE-3 REVIEW agent for the popover-walk batch (chunk A #2065 + chunk B #2074/#2075), branch fix/popover-walk-batch-2026-12-21, worktree /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-popover-walk-batch-2026-12-21. The CWD TRAP: EVERY command starts with `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-popover-walk-batch-2026-12-21 && `.

1. Begin by rebasing onto main: git fetch origin --prune; rebase the branch onto origin/main (AGENTS §8's rebase dance: drop already-merged duplicates; resolve only real conflicts). PR #2117 AND the dispatcher-verified stage-2 landing precede you. Push --force-with-lease if the rebase rewrote history (never plain --force).
2. Read AGENTS.md, the plan .artifacts/plans/2026-12-21-popover-walk-batch-plan.md, then review the full branch diff versus the post-rebase base. Functional focus (the plan's traps, not generic advice): (a) the twelve settle/reset rows of §3.1-§3.2 — right site, right spelling (settle vs reset-only), the absorbs' flip guards present (a pass-constant settle is a finding); (b) no inline handback pair left at the timer dismiss seam; (c) the walk-live default is byte-identical for the editor unit and its four m3b pins stay GREEN; (d) the watchers sit INSIDE the two track units, declared after the hosts; (e) zero golden diffs in any commit (git log --stat; a golden-touching commit is a STOP finding); (f) the legs were not weakened (diff the journey hunks against the plan §3.3/§4.3/§5.3 catalogue); (g) no test asserts text.
3. Code-quality mandate: evaluate (a) code quality — naming, comment discipline (comments state constraints, not narration), idiomatic stack use, no dead code or speculative generality, test quality per AGENTS §5; (b) SRP — the crate-role boundaries of AGENTS §2 are the line; (c) one abstraction level per function body. Findings are fixed on the branch (amend/reword, never duplicate-subject fixups).
4. Re-run the fast gate yourself (the plan §13 block; the long-command discipline: backgrounded, short polls, flock deferral, never bare cargo, no coverage trio, no mutants) plus BOTH UX gate lines byte-identical (§8). Any failure is a finding.
5. Ship: push the branch, open the PR to main with gh, and report the URL — your scope ENDS at PR-open. The dispatcher owns gh pr checks --watch, the mergeStateStatus CLEAN verification, teardown, and at-merge issue closures. Never merge; never touch main.
6. Merge class: merge-HELD for the operator's keyboard review. Paste this "what to try" list into the PR body, each claim naming its test:
   - Habit create form: click the title field, press Escape — the very next letter reaches the view (us2_s3_create_disarm_escape_rebaselines_the_census). Commit the form by Return in the title field — same recovery (us2_s3_create_commit_close_rebaselines_the_census).
   - Series pause: open Pause series on a recurring task's detail, press Return in the through-date field — the keyboard survives the accept (us5_s4_series_pause_accept_close_rebaselines_the_census).
   - Timer setter: walk onto a preset, then click the scrim outside the panel — the walked-to stop's Return still commits the NEXT popover you open (us4_s5_setter_scrim_dismissal_rebaselines_the_census).
   - Delete a habit or a recurring task while its pause editor holds a focused field — the editor vanishes and the keyboard stays alive (us2_s1_habit_pause_subject_death…, us5_s7_series_pause_subject_death…).
   - Time-entries overlay (task detail): Tab walks the entries rows AND reaches "Add time entry" (us1_s1_the_entries_overlay_declares_rows_plus_one_walk_stops, us1_s2_the_list_walk_reaches_the_add_affordance); the form face's Tab never vanishes onto a hidden calendar (us1_s2_form_face_walk_never_lands_on_the_hidden_grid, us1_s2_the_form_face_keeps_the_degenerate_clamp).
   - Labels overlay: stage the create form, focus the title field, commit or cancel — typing still reaches the board (us1_s1_labels_form_commit/cancel_close_rebaselines_the_census).
   - Review view: open a reflection entry, focus its text field, commit or cancel — typing still reaches the board (us4_s2_reflection_commit/cancel_close_rebaselines_the_census).
   - Track form: focus a field, commit — the keyboard lands on the refreshed list face and typing works (us1_s1_track_form_commit_close_rebaselines_the_census); same for the outside-click ladder step (us1_s1_track_form_ladder_close_rebaselines_the_census).
7. Backlog issues per the standing authorization; report numbers. Teardown is the DISPATCHER's (your scope ends at PR-open).

Report: verdict, findings (functional + mandate), what you fixed, PR URL, green-checks confirmation.
```

## 15. Commit subjects, PR title, merge class

- Chunk A: `fix(ui): the fielded popovers' close paths run the D20 reset settle (#2065)`
- Chunk B commit 1: `fix(ui): the time-entries overlay's walk inventory reaches the mask (#2074)`
- Chunk B commit 2: `fix(ui): the date grid's walk landing never grabs a closed panel (#2075)`
- Plan commit (this file): `docs(plan): the popover-walk batch — the fielded-popover close paths run the reset seam, the time-entries walk stops pinning at row 0 and never lands on the hidden grid (#2065, #2074, #2075)`
- **PR title:** `fix(ui): the popover-walk batch — the fielded-popover close paths run the reset seam; the time-entries walk regains its inventory (#2065, #2074, #2075)`
- **Merge class:** keyboard-interaction PRs → **merge-HELD for the
  operator's keyboard review**; stage 3's PR body carries the §14
  prompt-3 "what to try" list with each claim naming its test.
