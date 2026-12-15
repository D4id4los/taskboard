# [Plan] Chunk 4 — UI: the Board row in the habit edit form (#1766)

- **Date**: 2026-12-14 (stage-1 plan written 2026-12-15)
- **Kind**: stage-1 implementation plan for chunk 4 of the #1766 habit
  target-board reassign dispatch (`feat/ui-habit-board-edit-row`,
  **MERGE HOLD — user-visible visual change; operator render
  approval**). Planning only; no code in this commit.
- **Origin**:
  `.artifacts/plans/2026-12-14-habit-target-board-reassign-ux-plan.md`
  (ACCEPTED 2026-12-14, operator ruling on issue #1766 — §2 matrix,
  §3 stories US-1…US-4, §4 journeys, §6 wiring W-1…W-5/W-7/W-8, §8
  verification; §7's command delta is chunk 1's, already landed) and
  `.artifacts/plans/2026-12-14-habit-target-board-reassign-plan.md`
  §0 D9–D11 (binding) and §5 (this chunk). The operator's 2026-12-14
  acceptance rulings on #1766: a dropdown row inside the habit edit
  form; a READ-ONLY board label on kiosk; the read-only label is ALSO
  shown on single-board setups ("to minimize special cases").
- **Facts that moved since the parent plan text** (all verified on
  this branch, rebased onto `origin/main` at `9681c33dd`; chunks 1–3
  merged via PRs #1941, #1951, #1957): (a) `HabitChanges.board` exists
  — plain single option
  (`crates/taskboard-domain/src/messages.rs:1252-1263`), the planner's
  typed refusal `CommandError::HabitBoardNotLive { habit, board }`
  (`command.rs:231`, fired at `command.rs:3605`); (b) storage
  `ck_board` landed (migration `0034_habit_board_clock.sql`, per
  chunk 3's plan record — the parent's `0033` numbering is retired);
  (c) the `Moved` wire record + fold landed (chunk 3); (d) the parent
  plan's seam anchors drifted: `src/seam_inventory.rs` does not exist
  — the inventory is the test-side manifest `SEAM_INVENTORY` in
  `crates/taskboard-ui-slint/tests/inventory/seam_inventory.rs:66`;
  the habit-body rows moved from the parent's `:586-996` prose to the
  same region on the rebased tree (`task-view.slint:586-997`, all
  seams re-verified below); (e) the parent plan's D10 "reuse
  `presentation::target_board_options`" needs a deviation — the
  create picker's index-0 fallback is wrong for the edit row's
  archived-current posture (§2 W-3a records the decision).
- **Status**: READY. No operator question blocks dispatch: every open
  point is resolved with a recorded decision in §2, and the two
  genuinely operator-owned items (§9 Q-1/Q-2) are non-blocking
  recommendations. Stage 2 can dispatch on this plan as committed.

## 0. Scope and non-goals

`taskboard-ui-slint` only, plus one census row. Exact files:

1. `crates/taskboard-ui-slint/ui/widgets/dropdown.slint` — one
   `DropdownConsumer` enum arm (W-5). No widget-logic change.
2. `crates/taskboard-ui-slint/ui/views/task-view.slint` — the Board
   row inside `habit-body` (W-1), its new root in-properties, and the
   `habit-edit-board-picked(int)` callback.
3. `crates/taskboard-ui-slint/ui/app-window.slint` — the AppWindow
   properties (`habit-edit-board-rows/index/label/picker-mounted`),
   the TaskView mount's property bindings + callback binding, and ONE
   row-activated dispatch arm inside the existing generic dropdown
   flyout mount (the `habit-create-board` arm's twin at
   `app-window.slint:2739-2740`). No new mount site.
4. `crates/taskboard-ui-slint/src/router.rs` — `HabitEditDraft.board`
   (W-4): the field, `from_habit` init, the `changes()` leg, the
   `changes_is_empty` leg.
5. `crates/taskboard-ui-slint/src/presentation.rs` — the pure
   projection `habit_edit_board_projection` + its test module (W-3a).
6. `crates/taskboard-ui-slint/src/adapter/refresh.rs` —
   `push_habit_edit_board`, the `push_habit_create_board` twin
   (W-3b), called from the derive pass beside
   `push_habit_create_board` (`refresh.rs:1202`).
7. `crates/taskboard-ui-slint/src/adapter/seams/habit.rs` —
   `on_habit_edit_board_picked` (W-1's seam) and the save gate's
   stale-pick reconciliation in `on_habit_save_clicked` (W-2).
8. `crates/taskboard-ui-slint/tests/inventory/seam_inventory.rs` —
   the `SEAM_INVENTORY` manifest gains `habit_edit_board_picked`
   (both census sides apply: one new install + one new list entry).
9. `crates/taskboard-ui-slint/tests/journeys/habit_board_reassign_journeys.rs`
   (new) + registration in `tests/journey_suites.rs` (`#[path ...]`
   mod, the file's listed pattern).
10. `docs/ux-surface-census.org` — the `habit.board_edit` row (§6).

**Non-goals** (re-stated so the boundary is not re-derived): no CLI
flag (chunk 5 — `habits update --board`, R-3 confirmed); no domain
changes (`HabitChanges.board`, the refusal, the undo, the wire record
are all landed); no new `ActionId`, no new `StateCommand`, no new
`UiRequest` (UX plan §7's last line); no new seam callback beyond
`habit-edit-board-picked`; no drag/inline board move on habit cards
(UX plan §1 non-goal); no new visual treatment (the accepted ruling
is the #1314 create-picker anatomy mirrored exactly — a genuinely new
visual need would STOP and go to a mockup sheet, and none did); no
committed golden changes (§4 — none re-baselines, none is added); no
`widget_interactions.org` edit (no new interaction grammar appears —
the row mounts the existing `Dropdown` widget; the taxonomy's
"one enum arm" consumer law already covers this addition).

## 1. Reachability classification (the #1938 question, answered)

**The habit edit form is NOT modal.** `TaskView` mounts window-level
in the app window
(`crates/taskboard-ui-slint/ui/app-window.slint:1036`, `if
(root.current-view == View.task-detail): TaskView { ... }`), not
inside a `ModalDialogHost`. The #1938 limit (content inside
`ModalDialogHost` unreachable via pointer/a11y-action/raw keys — the
capture-target precedent, recorded in the census header and
`docs/widget_interactions.org`) does **not** apply to this chunk's
surfaces. Journeys reach everything through the standard channels:

- The editor opens via the typed action
  (`harness.handle.dispatch_action(ActionId::HabitEdit)` over the
  row-activated focus fact) — the `us5_s1` precedent
  (`tests/journeys/habits_journey.rs:917-963`).
- Field seams are plain window callbacks
  (`window.invoke_habit_*`) — the `us5_s2` precedent asserts the
  sparse `UpdateHabit` off `harness.engine.drain()` typed.
- The dropdown flyout renders window-level (`AnchoredOverlayHost`,
  `app-window.slint:2703`); journeys drive the pick through the SAME
  seam the flyout's row-activated routes
  (`window.invoke_habit_edit_board_picked(idx)`) and read posture
  through typed getters — the `us52_s2`/`us52_s3` precedent
  (`tests/journeys/batch3a1_pickers_create_schedule_journeys.rs:243-330`,
  which also sets `DropdownFacts` directly for the close-law leg).
- No raw-key ladder choreography is needed (and
  `modal_dismiss_reachability.rs` is untouched: the editor's Escape
  funnel is already enrolled there via `ContextId::HabitEditor`).

The kiosk leg needs no journey at all: the editor is structurally
unmountable on kiosk (`adapter/interpret.rs:747`, `(_, 
UiEffect::HabitEdit(_)) if self.kiosk => Vec::new()`; census D7/R-2).
The existing kiosk refusal tests must pass unmodified:
`tests/journeys/habit_surface_journeys.rs::us2_s2_kiosk_double_click_typed_refusal`
(`:288`), `us11_s1_kiosk_push_steps_view_back` (`:1103`),
`kiosk_gates_the_redesigned_card` (`:1484`).

## 2. Design decisions (binding for stage 2)

### W-4 — the draft field (`router.rs`)

`HabitEditDraft` gains `pub board: Option<taskboard_domain::BoardId>`
with the D9 contract: `None` = untouched (initialized in
`from_habit`, `router.rs:820` — the current board is display data
read fresh from state, never cached in the draft);
`changes(&stored)` maps `board` into `HabitChanges.board` only when
`Some` (the plain single option, `messages.rs:1252`). **The
`changes_is_empty` enumeration (`router.rs:1123-1131`) gains the
board leg** — without it a board pick alone would leave `can_save`
greyed, violating D9's "a board pick alone is a valid changeset".
`can_save`'s other clauses are untouched. The `nudge_preview`
projection (`router.rs:968-1009`) does NOT apply the board leg — the
nudge day is board-agnostic and the preview's effective-row assembly
is explicit-field by design. No size tripwire touches: no new
`StateCommand` variant exists
(`state_command_stays_boxed_small`,
`messages.rs:1809`, is chunk 1's pin and is unaffected).

### W-3a — the pure projection (`presentation.rs`), and the option-list decision

**Decision (the dispatch's named question): the dropdown lists LIVE
boards only; non-live boards are not offered, and the engine's typed
refusal is the save-time backstop, never the UX.** Reasons, recorded:
R-4 is the operator's 2026-12-13 ruling ("Dropdown lists live boards
only; the archived-current-board case shows the archived board's name
as the read-only current selection until the user picks another") —
showing dead options and surfacing `HabitBoardNotLive` on pick would
invert the accepted flow; the #1314 stale-pick law (D10's
"re-validated against fresh live boards at save") is the accepted
reconciliation; and the engine refusal exists for the races the UI
cannot see (a board deleted between the pick and the save's state
read), not for options the UI can simply not render.

The parent's D10 said "reusing `presentation::target_board_options`".
That function's contract falls `selected` back to **index 0** when it
is not among the live options (`presentation.rs:9563-9565`; its test
pins the archived→index-0 fallback at `:13263-13266`) — exactly wrong
for US-3/S2, where the archived current board must show as the label
with NO live row selected. **Decision: a new pure projection beside
it, `habit_edit_board_projection`; `target_board_options` is
untouched** (its capture/create consumers keep their D-4 fallback
law; changing it would ripple the #813/#1314 contracts for no gain).
Shape:

```rust
pub struct HabitEditBoardProjection {
    /// Live boards only, `live_boards` order (R-4).
    pub options: Vec<TargetBoardOption>,
    /// `Some(i)` when a live option is the selection (the staged pick
    /// if any, else the habit's live current board); `None` = no live
    /// option matches (archived/missing current board) — no row is
    /// selected, the label still names the current board.
    pub selected: Option<usize>,
    /// The field text: the staged pick's title if staged-and-live,
    /// else the current board's title read from `AppState.boards`
    /// INCLUDING archived rows (R-4/US-3/S2), else "" (a deleted
    /// current board with no staged pick).
    pub label: String,
    /// The dropdown is offered only when more than one live board
    /// exists; the adapter ANDs its kiosk bit in (the twin's
    /// `picker_visible` law, `refresh.rs:1277`).
    pub picker_offered: bool,
}
pub fn habit_edit_board_projection(
    state: &taskboard_domain::AppState,
    current: Option<taskboard_domain::BoardId>,
    staged: Option<taskboard_domain::BoardId>,
) -> HabitEditBoardProjection;
```

Tier-1 tests assert `options[].board` ids, `selected` flags/positions,
`picker_offered`, and `label` as DATA (the fixture board's own
`title` field — a deterministic mapping assertion, the same class as
the sibling tests' empty-label check at
`presentation.rs:13275-13280`; journeys never assert it). The
staged-pick revalidation against fresh live boards is the projection
pulling `staged` through `live_boards` — a staged pick that died
since yields no selection and no label change; the ADAPTER-side draft
reset is W-3b's.

### W-3b — the push (`adapter/refresh.rs`)

`push_habit_edit_board(&mut self, window, state)`, called from the
derive pass beside `push_habit_create_board` (`refresh.rs:1202`),
mirrors the twin's lifetime law exactly (`refresh.rs:1261-1293`):

- No `habit_edit_draft` on this pass → reset the staged pick (it dies
  with the draft anyway, `refresh.rs:776-778`), close `DropdownFacts`
  if open for `HabitEditBoard` (the twin's `:1264-1268` guard), push
  empty rows/label/picker-false.
- Draft present → read the habit's current board from
  `state.habits.habits`, run the projection, then the twin's
  revalidation: a staged pick no longer among the live options resets
  `self.habit_edit_draft.board = None` and re-runs the projection
  (the `:1272-1276` law — a display-side self-heal so a stale pick
  can never render as selected).
- Push the four window properties (below); `picker-mounted =
  !self.kiosk && projection.picker_offered` — the ONE read-only
  posture bit (R-2: the kiosk case shares the single-board anatomy;
  no platform branch beyond this one AND, which the create twin
  already spells at `refresh.rs:1277`).
- Maintain the index→BoardId table `self.tables.habit_edit_boards`
  (the `habit_create_boards` precedent, `refresh.rs:1288`) for the
  pick seam's resolution.

The UI's board-count knowledge is exactly this: live boards via
`taskboard_domain::order::live_boards(state)` (the seam's existing
read, `seams/habit.rs:257`; the projection's, `presentation.rs:9544`)
and the kiosk bit via `self.kiosk` (`adapter/mod.rs:411`, set at
`:1309`). The census D7 kiosk posture stays the editor-opener refusal
at `adapter/interpret.rs:747` — untouched, and extended by nothing.

### W-1 — the row (`task-view.slint`) and the seam (`seams/habit.rs`)

The row sits at the BOTTOM of `habit-body` — after the
`nudge-preview` conditional (`task-view.slint:973-979`), before the
save/cancel row (`:980-996`). Recorded reasons: the create form
mounts its board picker as the tail form row
(`habits.slint:324-343`), so the two pickers read alike; inserting
anywhere earlier would interleave into the schedule/reminder block
the HF4 journeys walk; and the `HabitAnchorFacts.focused-control`
slots are semantic (0 title / 1 weekday / 2 month-day / 3 time / 4
reminder-base / 5 snooze — `task-view.slint:597-616`), so a new row
claiming no anchor slot can join at either end without anchor churn;
the tail keeps the section blocks reading as one unit. Anatomy — the
#1314 grammar verbatim (caption + shared `Dropdown` in a
`HorizontalLayout`, `habits.slint:324-343`):

```slint
habit-board-row := HorizontalLayout {
    spacing: Theme.space-2;
    RoleText {
        role: Typography.caption;
        text-color: Theme.text-secondary;
        text: "Board";
        vertical-alignment: center;
    }
    Dropdown {
        horizontal-stretch: 1;
        rows: root.habit-board-rows;
        selected-index: root.habit-board-index;
        field-text: root.habit-board-label;
        field-label: "Habit board";
        field-description: "Board that owns the habit.";
        field-enabled: root.habit-board-picker-mounted;
        consumer: DropdownConsumer.habit-edit-board;
        row-activated(index) => { root.habit-edit-board-picked(index); }
    }
}
```

**A11y names (contractual)**: `field-label: "Habit board"` — the
create picker's exact accessible-label spelling
(`habits.slint:337`), so both habit board pickers announce identically
(consistency heuristic; they can never co-mount — create lives on
Today, the editor on TaskDetail — so the address stays unique per
tree). `field-description: "Board that owns the habit."` mirrors the
create form's "Board that owns the new habit." (`habits.slint:338`).
The read-only posture keeps the SAME accessible-label on the disabled
field (the widget's `accessible-label` binding is unconditional,
`dropdown.slint:388`), so the row holds one stable a11y address
across postures; the value is the visible `field-text` (greyed by the
widget's disabled style, `dropdown.slint:517-519`). The widget's
empty-rows disabled shape is the F14 law
(`dropdown.slint:383-386`): the walk legitimately skips the disabled
control — the read-only row is display, not a dead stop.

**The read-only posture is the ONE anatomy**: the same `Dropdown`
widget, `field-enabled: false`, zero rows, `field-text` = the current
board's name (W-3b's push). No second widget, no `if` branch on
platform (R-2, the operator's "minimize special cases" ruling).

TaskView root gains: `in property <[DropdownRow]>
habit-board-rows`, `in property <int> habit-board-index`,
`in property <string> habit-board-label`, `in property <bool>
habit-board-picker-mounted`, and `callback
habit-edit-board-picked(int)`. app-window binds them at the TaskView
mount (`app-window.slint:1036ff`) onto the new AppWindow properties
(`habit-edit-board-rows/index/label/picker-mounted` — the
`habits-create-board-*` precedent at `app-window.slint:450`/`:913`).
The generic flyout's `row-activated` dispatch gains one arm before
the `priority-slot-clicked` else (`app-window.slint:2730-2743`):
`habit-edit-board → root.habit-edit-board-picked(index)` — the
`habit-create-board` arm's literal twin at `:2739-2740`. (The
taxonomy's "zero app-window mount edits" sentence in
`docs/widget_interactions.org` reads as "no new mount SITE"; the
dispatch chain per consumer is the landed pattern the create picker
already spells — no doc edit.)

**The adapter seam** `on_habit_edit_board_picked(index)`
(`seams/habit.rs`, beside the create twin `:236-244`): resolve the
`IdTables.habit_edit_boards` index (stale/out-of-range → no-op, the
twin's law), stage into `self.habit_edit_draft.board = Some(board)`,
`refresh_forced`. No dispatch, no engine contact — W-1's "draft write
only".

### W-2 — the save gate's stale-pick reconciliation (`seams/habit.rs`)

`on_habit_save_clicked` (`seams/habit.rs:649-696`) gains, before
`draft.changes(&stored)`: with the draft's habit row in hand (the
seam already clones it), resolve `live_boards` fresh from state; if
`draft.board` is `Some(picked)` and `picked` is not live, set the
LOCAL draft's `board = None` (the clone the seam works on) and
re-derive — the board leg silently withdraws, the remaining staged
edits save, the #1314 law (D10; UX plan US-1/S4's escape column). The
planner's `HabitBoardNotLive` is the backstop for the race window
between this read and the engine's plan, never the UX. A forced
refresh follows the drop so the label re-derives to the current board
(the twin's reset-and-refresh shape, `seams/habit.rs:267-271`).

### W-5 — the consumer variant (`dropdown.slint`)

One enum arm with the file's doc-comment convention:
`habit-edit-board` — "The habit edit form's target-board picker
(#1766)." Positioned after `habit-create-board` (`dropdown.slint:88`).

### W-7 / W-8 — the cancel funnel and the undo route (no code)

W-7's law already holds by construction: `cancel_habit_editor` is the
#1780 funnel (`seams/habit.rs:702-705`); a staged pick staged only in
the draft dies with it (the draft-never-outlives rule,
`refresh.rs:774-778`), and the flyout closes through W-3b's no-draft
reset. Zero new code; `us2_s2` pins it. W-8 is the existing undo
inverse route (`ActionId::AppUndo → StateCommand::Undo`,
`router.rs:1654`); `us4_s2` pins the routing, and the board/order
restore semantics stay owned by chunk 1's landed domain test
(`undo_of_a_move_restores_board_and_order`) — journeys assert
routing only (testing_strategy §7 Tier 2).

## 3. Test catalogue (TDD, contractual names — UX plan §8's list is the floor)

### Tier 1 — the pure projection (`src/presentation.rs`, new `mod habit_edit_board_projection_tests`)

The lowest layer for the option list and the read-only postures — no
Slint runtime, state built with the sibling `board(...)` fixture
helper's shape:

- `habit_edit_board_projection_lists_live_boards_only` — live +
  archived + deleted boards seeded; options carry exactly the live
  ids in `live_boards` order (R-4; the engine-refusal-vs-hide
  decision's test half).
- `habit_edit_board_projection_selects_the_staged_pick` — staged live
  board → `selected` names its index, label names the staged title
  (data), the current board does not influence the selection.
- `habit_edit_board_projection_selects_the_live_current_board` — no
  staged pick, current board live → `selected` names its index.
- `habit_edit_board_projection_labels_archived_current_without_selection`
  — current board archived (two other live boards seeded) → options
  = the live two, `selected == None`, `label ==` the archived
  board's `title` field (US-3/S2's exact posture, as data).
- `habit_edit_board_projection_single_board_never_offers_the_picker`
  — one live board → `picker_offered == false`, label names it
  (US-3/S1's posture half; the kiosk AND is the adapter's, outside
  the pure fn by construction).
- `habit_edit_board_projection_missing_current_board_renders_empty_label`
  — current id absent from `state.boards`, no staged pick →
  `selected == None`, `label == ""` (the deleted-current edge; typed,
  no invented name).
- `habit_edit_board_projection_stale_staged_pick_renders_unselected`
  — staged board archived after staging → no selection, label falls
  back to the current board's name (the projection's half of the
  stale-pick law; the draft reset half is the adapter's, journeyed in
  `us1_s5`).

### Tier 1 — the draft (`src/router.rs`, the existing draft test module)

- `habit_board_pick_lands_in_the_sparse_changeset` —
  `board: Some(b)` → `changes(&stored).board == Some(b)` and every
  other leg `None` (the sparse law over the new leg).
- `habit_board_pick_alone_arms_save` — `can_save(&stored)` true with
  only the board pick (the `changes_is_empty` board clause's owner).
- `untouched_board_stays_out_of_the_changeset` — `board: None` →
  `changes.board == None` even though the stored row carries a board
  (the title-only save never churns a board leg; US-2/W-2's sparse
  guarantee).

### Tier 2 — the journeys (`tests/journeys/habit_board_reassign_journeys.rs`, the eleven UX-plan §8 names verbatim)

Fixtures: `journeys_support::two_board_state_pinned()`
(`journeys_support.rs:782`) for multi-board; `golden_state()` for
single-board; a three-board extension (two live + the habit's current
archived) built locally for `us3_s2`. Every command assertion goes
through `harness.engine.drain()` typed (`matches!`/field equality —
the `us5_s2` shape, `habits_journey.rs:996-1017`); every posture
assertion through the typed window getters; the render clock rides
`run_journey_no_escape_with_settings` + `pinned_settings()` (no
journey reads a wall clock; no journey asserts label text — the
board-name mapping is Tier 1's).

1. `us1_s1_editor_opens_with_current_board_selected` — row-activate +
   `dispatch_action(ActionId::HabitEdit)`; view == TaskDetail; typed:
   `habit_board_picker_mounted` true, rows count == live count,
   `habit_board_index` == the current board's index; drain empty.
2. `us1_s2_board_row_lists_live_boards` — seed one board archived
   besides the two live; rows count == 2 (the archived absent — R-4's
   typed half); the dropdown opens (the field's accessible default
   action via `click_by_label("Habit board")`) and `DropdownFacts`
   names `HabitEditBoard` (the class-facts seam the widget mirrors —
   `dropdown.slint`'s open edge).
3. `us1_s3_pick_stages_without_dispatch` —
   `invoke_habit_edit_board_picked(target_idx)`; drain empty; label
   and index getters moved to the pick; a stale out-of-range index
   absorbed (the twin's `us52_s2` law, `:266-268`).
4. `us1_s4_save_moves_habit_and_appends_order` — pick + save; drain
   == exactly one `UpdateHabit` whose `changes.board == Some(target)`
   with the other staged edits riding the same payload and untouched
   legs `None` (the atomic-save law's UI half; the order-append
   semantics are chunk 1's domain tests — this journey asserts the
   ROUTED command, never engine outcomes).
5. `us1_s5_stale_pick_dropped_other_edits_survive` — pick board B +
   stage an anchor-time edit; `engine.replace_state` with B archived
   (the `us52_s3` replace pattern, `:313-318`); save; the dispatched
   `changes.board == None` and `changes.anchor_time == Some(Some(_))`
   (the #1314 law: the pick withdraws, the other edits save); the
   label getter re-derived to the current board.
6. `us2_s1_stage_never_dispatches` — the US-2 story's staging
   precondition as its own typed fact: pick, drain empty, staged pick
   visible in the getters.
7. `us2_s2_cancel_discards_zero_commands` — pick, cancel via
   `invoke_habit_editor_cancelled` (the funnel; raw-Escape parity is
   already enrolled in `modal_dismiss_reachability.rs`), view back at
   the recorded origin, drain empty, `DropdownFacts.open` false (the
   W-3b reset's observable).
8. `us3_s1_single_board_renders_read_only_label` — single-board
   fixture; editor open; `habit_board_picker_mounted` false, rows
   count == 0, label == the board's title (data, fixture-owned);
   drain stays empty across a save attempt with no other edits
   (nothing dispatches — the save affordance is greyed by the empty
   changeset; the "save dispatches no board change" AC is the drain
   assertion, the only reachable oracle).
9. `us3_s2_archived_current_shown_read_only_until_picked` —
   three-board fixture (two live, the habit's current archived);
   picker mounted true, rows count == 2, no row carries
   `selected: true` (read the pushed model rows' `selected` field —
   typed), label == the archived title; save with nothing staged →
   drain empty (the untouched leg).
10. `us4_s1_move_is_one_atomic_undo_step` — board pick + anchor-time
    edit in one save; drain == ONE `UpdateHabit` carrying both legs
    (the one-command-one-undo-step law's UI half; the journal
    atomicity is chunk 1's `update_habit_board_atomic_with_field_edits`).
11. `us4_s2_undo_restores_board_and_order` — after the move save,
    `dispatch_action(ActionId::AppUndo)`; drain carries
    `StateCommand::Undo` (the W-8 routing pin; the restore semantics
    stay chunk 1's landed domain test — cited, not duplicated).

Kiosk gate (existing, must pass unmodified):
`us2_s2_kiosk_double_click_typed_refusal`, `us11_s1_kiosk_push_steps_view_back`,
`kiosk_gates_the_redesigned_card`. Regression guards (existing, must
pass unmodified): `habits_journey.rs::us5_s1/us5_s2` (the editor's
open/cancel/save grammar), the `us52_s2/us52_s3` create-picker
journeys (the twin's laws), `us60_s1..s4` (the #1780 cancel
journeys), `batch2b_keymap_history_polish_journeys.rs::us2_s2/us2_s3`
(the section anchors — the new row claims no anchor slot, so these
prove it).

**Gate expectation (measured, not predicted)**: the gate on the
untouched tree exits **1** with exactly 16 MISSING rows (measured on
this branch: the 12 journey-step tokens, the two `habit.board_edit
cites US-x` matrix aggregations, and `W-1 callback
habit-edit-board-picked`). After chunk 4, exactly the eleven GUI
steps, the `cites US-1` aggregation, and the W-1/W-2/W-3/W-4/W-5/W-7/W-8
rows are FOUND; the residual open set is exactly
`US-3/S3 → MISSING` + `habit.board_edit cites US-3 → MISSING` — both
owned by chunk 5's `us3_s3_cli_update_board_routes_the_change`
(`crates/taskboard-app/tests/cli_habit_board.rs`, W-6). Stage 2
reports the gate output verbatim with those two rows named as chunk
5's; the gate reaches exit 0 when chunk 5 lands. Waiving
`US-3/S3` would be a lie (it is nominated, just not landed yet) — do
not waive.

## 4. Golden impact and the operator renders

**No committed golden re-baselines. Zero.** Verified, not assumed:
the golden corpus is produced solely by
`tests/journeys/golden_visuals.rs` (109 PNGs under
`crates/taskboard-ui-slint/tests/goldens/`; the harness's
`TASKBOARD_REGEN_GOLDENS=1` pass upserts `manifest.toml`). No capture
in that file dispatches `HabitEdit` — every `task-view-*` golden
walks into a TASK (`ActionId::TaskEdit`,
`golden_visuals.rs:1002-1004`) and renders `is-habit == false`, where
the new row does not mount (the `if (root.task.is-habit)` gate,
`task-view.slint:586`). The habit-adjacent goldens
(`today-habits-1.0-1000`, `today-habits-kiosk-0.5-1000`,
`habit-history-1.0-1000`, `kiosk-today-0.5-1000`) capture the Today
rows / the history dialog — none mounts the editor. The parent §5's
"expected set" (the `task-view-{...}` list) is therefore retired by
verification: those fixtures capture the task variant and must NOT
move — a diff there is a regression (the labels/caption/priority rows
share the view; diagnose, never re-baseline).

Must-NOT-move list (byte-identical): all 109 committed PNGs — named
sentinels for stage 2's PR: `task-view-1.0-900`,
`task-view-light-1.0-1000`, `task-view-focus-cell-1.0-900`,
`today-habits-1.0-1000`, `today-habits-kiosk-0.5-1000`,
`habit-history-1.0-1000`. The manifest test
(`the_manifest_bijects_with_the_golden_corpus`) must pass untouched.

**Operator renders (the MERGE HOLD's evidence — a stage-2
deliverable, scratch, never committed).** Because no committed golden
captures the habit editor, the before/after renders are produced
through the journey harness's own capture path
(`driver.snapshot()` → `support::golden_compare::encode_png`), from
an UNTRACKED scratch test that stage 2 deletes before its final
commit (an untracked `tests/journeys/` file is a cargo test target —
run it, capture, `rm`; it never enters a commit, so the
every-commit-standalone law is not touched):

- BEFORE captures first, on the pristine worktree (stage 2 starts at
  the merge-base state), AFTER captures on the implemented branch;
  identical fixtures, `fixture::PINNED_NOW` frozen render clock,
  identical window sizes — the diff is exactly the Board row.
- Cells, written to `/var/tmp/habit-board-ui-review/compare/`:
  `habit-editor-multiboard-{1.0,0.5}-{light,dark}-{before,after}.png`
  (the dropdown row, `light_settings(scale)`'s theme push at 1.0 and
  the kiosk-legibility scale 0.5),
  `habit-editor-singleboard-1.0-{light,dark}-{before,after}.png` (the
  read-only posture), and `habit-editor-dropdown-open-1.0-light-{before,after}.png`
  (the flyout listing live boards). The kiosk posture itself has no
  renderable cell: the editor is structurally unmountable on kiosk
  (`interpret.rs:747`) — R-2's "zero kiosk-specific code" story, and
  the plan says so in the render note the dispatcher forwards.
- The scratch capture reuses the mounted-real-window journey rig
  (`run_journey_no_escape_with_settings`) with
  `two_board_state_pinned()` / `golden_state()` seeds; the
  non-renderer guard is not needed (the captures assert nothing —
  they only write files).

## 5. Mutation plan (bounded, changed-lines, ≤ 30 min total)

`taskboard-ui-slint` is mutation-tested in CI's `ui-pure` shard
(`-p taskboard-ui-slint --file src/resolver.rs --file src/view_state.rs
--file src/presentation.rs`, gate `enforce`,
`.github/workflows/mutation-testing.yml:209`). The chunk's new PURE
decision points all live in `src/presentation.rs` (the projection)
and `src/router.rs` (the draft's `changes()`/`changes_is_empty`
board legs). Two scoped shards through the sanctioned wrapper, the
dispatch-mandated flags, no `--jobs`, `--file` + unanchored `--re`
paired (the §13 law: bare `--re` widens to struct-field mutants;
`$`-anchored patterns miss `FnValue` mutants):

```sh
scripts/mutants-gate.sh -p taskboard-ui-slint --in-place --test-tool nextest \
  --test-workspace=false --file crates/taskboard-ui-slint/src/presentation.rs \
  --re 'habit_edit_board'
scripts/mutants-gate.sh -p taskboard-ui-slint --in-place --test-tool nextest \
  --test-workspace=false --file crates/taskboard-ui-slint/src/router.rs \
  --re 'changes_is_empty|can_save|HabitEditDraft'
```

If the second shard's mutant count threatens the 30-minute cap,
narrow `--re` to `changes_is_empty|can_save` and report the narrowing.
`.slint` files have no mutants (the mutator is Rust-only). The
adapter files (`refresh.rs`, `seams/habit.rs`) carry orchestration,
not decision points — their behaviour is journey-pinned; they sit
outside the lane's file list and get no shard. Survivors get boundary
tests from §3's catalogue. **Accept-list pins**: the chunk touches no
file on `scripts/mutation-accepted.txt`'s taskboard-domain/state
coordinates and inserts no code above any pinned line in
`presentation.rs`/`router.rs` (stage 2 verifies with a quick grep of
the accept list for the two files and reports the check — the
expected answer is "no pin moves").

## 6. Bookkeeping

- **Census** (`docs/ux-surface-census.org`): the `habit.board_edit`
  row lands directly after `habit.edit` (line 614, the closest family
  precedent), in the §2 matrix's column order, with these cells:
  - Board / Today / Review / Settings / Capture: `— (R-1; authority:
    2026-12-14-habit-target-board-reassign-ux-plan.md §2, 2026-12-14)`
    (habit editing lives exclusively on the shared task-detail
    editor; no inline card affordance — the `habit.edit` precedent).
  - TaskDetail: `E (desktop; kiosk: editor unmountable — D7) (US-1,
    2026-12-14, #1766) — Board row inside the shared habit editor
    (=ui/views/task-view.slint= habit-body, the #1314 create-picker
    anatomy: caption + shared =Dropdown=, consumer
    =DropdownConsumer.habit-edit-board=), staged in
    =HabitEditDraft.board= (=router.rs=), committed sparse on save
    (=adapter/seams/habit.rs::on_habit_save_clicked=; the stale-pick
    reconciliation drops a pick whose board died — the #1314 law);
    read-only label posture on single-board inside the ONE row
    anatomy (R-2, no kiosk branch); archived current board shows its
    name read-only while the dropdown lists live boards only (R-4);
    journeys =tests/journeys/habit_board_reassign_journeys.rs=
    =us1_s1=..=us3_s2=, =us4_s1=, =us4_s2=`.
  - CLI: `E (chunk 5 pending — R-3 confirmed 2026-12-14;
    =habits update --board= lands the cell amendment)`.
- **Seam inventory**: `habit_edit_board_picked` joins
  `SEAM_INVENTORY` (`tests/inventory/seam_inventory.rs:66ff`) in the
  same commit as the install — an unlisted install is an
  INVENTORY-MISS by the census's side-2 count.
- **`widget_interactions.org`**: no edit (no new grammar — §0
  non-goal).
- **Snapshots**: zero expected (no engine-state shape change; the
  draft is UI-internal). A shifting insta snapshot is a regression to
  diagnose, never a re-baseline.
- **Backlog**: the dispatch's standing authorization applies — stage
  2/3 open `backlog:` issues for out-of-scope findings and report the
  numbers. Known candidate recorded by this plan (NOT filed — the
  planner does not act on GitHub): the habit editor has NO committed
  golden coverage at all (§4) — if the operator wants the corpus to
  cover it (a Tier-S reference cell per the manifest header's
  pattern), that is a deliberate corpus extension to schedule, not a
  quiet add-on (Q-2).

## 7. Anchor verification record

Every seam cited re-read on this branch (`origin/main` at
`9681c33dd`): `HabitChanges.board`
`crates/taskboard-domain/src/messages.rs:1252-1263` ✓; `HabitBoardNotLive`
`command.rs:231` + the fire site `:3605` ✓; `state_command_stays_boxed_small`
`messages.rs:1809` ✓ (DispatchOutcome boxing note `router.rs:693-697` ✓);
`DropdownConsumer` `dropdown.slint:73-89` ✓; the widget's
`field-label`/`accessible-label`/`field-enabled`/empty-rows F14
`dropdown.slint:176-190`, `:383-393`, `:514-523` ✓; `anchor-highlight`
clamp `dropdown.slint:607-614` ✓; the create-picker anatomy
`habits.slint:324-343` ✓; `habit-body` mount discriminator
`task-view.slint:586` ✓; the save/cancel row `:980-996` ✓; the
nudge-preview row `:973-979` ✓; the anchor slots `:597-616` ✓;
TaskView window-level mount `app-window.slint:1036` ✓; the generic
flyout dispatch `:2703-2744` (the `habit-create-board` arm
`:2739-2740`) ✓; AppWindow property precedent `:450`/`:913` ✓;
`HabitEditDraft` `router.rs:781-814`, `from_habit` `:820-864`,
`changes` `:1069-1117`, `changes_is_empty` `:1123-1131`,
`can_save` `:1118-1121` ✓; `target_board_options`
`presentation.rs:9539-9569` + the index-0 fallback tests
`:13263-13266` ✓; `push_habit_create_board` `refresh.rs:1261-1293`
+ its call site `:1202` ✓; the draft-dies-with-subject law
`refresh.rs:774-778` ✓; the pick seam twin `seams/habit.rs:236-244`
✓; the save gate `:649-696` ✓; the cancel funnel `:702-705` ✓;
kiosk flag `adapter/mod.rs:411`/`:1309` ✓; the kiosk editor refusal
`adapter/interpret.rs:747` ✓; the draft arm `:748-794` ✓;
`live_boards` read at the seam `seams/habit.rs:257` ✓; seam
inventory `tests/inventory/seam_inventory.rs:25-44` (module list) +
`:66ff` (`SEAM_INVENTORY`) ✓; journey precedents `habits_journey.rs:917-1030`,
`batch3a1_pickers_create_schedule_journeys.rs:243-330` ✓; fixture
`two_board_state_pinned` `journeys_support.rs:782-797` ✓;
`golden_visuals.rs` task-view captures `:926-1024` (no `HabitEdit`
anywhere in the file — grep-verified) ✓; kiosk refusal journeys
`habit_surface_journeys.rs:288`, `:1103`, `:1484` ✓; the census
`habit.edit` row `docs/ux-surface-census.org:614` ✓. The parent §5's
anchors that no longer hold are listed in the header's facts block.

## 8. Operator questions

- **Q-1 (non-blocking)**: the habit editor has no committed golden.
  This chunk's renders are scratch by dispatch instruction; if the
  operator wants permanent corpus coverage for the new row (a Tier-S
  reference-cell golden like the manifest header's no-golden-surfaces
  pattern), say so and chunk 4-v2/5 adds ONE capture
  (`task-view-habit-edit-1.0-1000.png` + manifest entry). This plan
  recommends deferring the decision until the operator reviews the
  scratch renders (the M2c precedent: the render review rules the
  look first; a golden then pins the ruled look). Default if
  unanswered: no committed golden (this chunk's scope).
- **Q-2 (non-blocking, recorded for the walkthrough)**: the read-only
  posture's label carries no "(read-only)" suffix — the greying and
  the skipped walk stop are the only posture signals. The M2c ring
  language and the widget's disabled style govern; if the operator's
  render review wants an explicit suffix or hint text, it is a
  one-line consumer-copy change to fold into the render-approval
  round, not a new decision.

## Stage-2 prompt (implementation — paste-ready)

```text
You are the stage-2 IMPLEMENTATION agent for chunk 4 of the #1766 habit board reassign dispatch ("UI — the Board row in the habit edit form", branch feat/ui-habit-board-edit-row). MERGE-HOLD CHUNK (user-visible visual change): the PR description must state plainly that the dispatcher holds the merge for the operator's review of the before/after renders (paths below) — open the PR, report the URL, and stop; the dispatcher owns CI watch.

1. Read AGENTS.md, .artifacts/plans/2026-12-14-habit-target-board-reassign-ux-plan.md (§2-§6, §8 normative — the eleven journey names are binding verbatim), .artifacts/plans/2026-12-14-habit-target-board-reassign-plan.md (§0 D9-D11, §5), and the stage-1 plan (.artifacts/plans/2026-12-14-habit-board-move-chunk4-ui-plan.md — §2's decisions are binding; §3's test catalogue is the floor) in the worktree ../taskboard-WT-feat-ui-habit-board-edit-row (branch feat/ui-habit-board-edit-row). Recreate the worktree on that branch if missing (scripts/worktree-doctor.sh first from the main checkout; <branch>-v2 if the branch landed — AGENTS §8).
2. Implement exactly per the approved plan, TDD, every commit standalone (rebase-merge hygiene). NO deliberately red commits (2026-12-13 operator ruling): tests and implementation land together in green commits; red-run evidence (command + failing assertion summary) goes in the commit body. Hard rules: AGPL-3.0-only SPDX header on new .rs files; presentation logic only — no business logic or state mutation in the UI layer (AGENTS §1/§2); no text assertions in tests (typed getters, model fields, drain payloads; the board-name label is asserted only as Tier-1 fixture data); a11y names are contractual — "Habit board" on the field per the plan §2; no sleeps, deterministic by construction, frozen render clock for any capture; one behavior, one test, lowest layer.
3. Every cargo invocation routes through scripts/memory-gate.sh <command> — never bare cargo, never --no-verify on hooks. The full suite runs ONLY as: scripts/run-quality-gates.sh cargo nextest run --workspace (background + poll with useful work between polls; flock deferral: when the lock is contended and no useful work remains, commit all landed work, report "gate deferred: lock held by <holder>", end the stage — the dispatcher runs the gate). NEVER the bare llvm-cov wrapper; the coverage trio NEVER runs locally (CI's Code Coverage job is the oracle).
4. Golden discipline: ZERO committed goldens change (the plan §4 verification: no golden fixture mounts the habit editor). today-habits-*, habit-history-*, and every task-view-* PNG must stay byte-identical — a diff anywhere is a regression to diagnose, never a re-baseline; TASKBOARD_REGEN_GOLDENS=1 must not run. The operator renders are the plan §4's scratch captures under /var/tmp/habit-board-ui-review/compare/ from an UNTRACKED scratch test you delete before the final commit (BEFORE captures first on the pristine tree, then implement, then AFTER captures; the cell list is in the plan §4).
5. Run scripts/ux-coverage.sh .artifacts/plans/2026-12-14-habit-target-board-reassign-ux-plan.md --gate --root . and report its output verbatim: everything except US-3/S3 and the habit.board_edit-cites-US-3 aggregation must read FOUND; those two rows are chunk 5's (W-6) — name them in the report, never waive them.
6. Mutation: run the two bounded shards exactly as the stage-1 plan §5 spells them (scripts/mutants-gate.sh, --in-place --test-tool nextest --test-workspace=false, --file + unanchored --re, no --jobs, ≤30 min total); fix survivors with boundary tests; report the accept-list grep result for presentation.rs/router.rs (expected: no pin moves).
7. Bookkeeping this chunk owns: the docs/ux-surface-census.org habit.board_edit row exactly as the plan §6 spells it (TaskDetail cell per US-1; Board/Today/Review/Settings/Capture per R-1; CLI cell marked pending chunk 5) and the SEAM_INVENTORY manifest entry in the same commit as the install. No widget_interactions.org edit; no snapshot re-baselines.
8. No push, no PR is WRONG for your stage only in this sense: stage 3 opens the PR — you stop at green commits. Never push to or merge main. Kill every background poll/watch before you finish; no pollers survive your stage.
9. Backlog issues: open/comment on `backlog:` GitHub issues autonomously for any out-of-scope finding (AGENTS §7 standing authorization) — "no push" never means "no issues"; list the issue numbers in your report.

Report: per-gate results, the journey list with red-run evidence, the ux-coverage output with chunk-5's residual rows named, the scratch render paths (before/after cells), the mutation results + accept-list grep, the re-baseline confirmation (expected: none, with the byte-identical sentinels named), any deviation from the plan and why.
```

## Stage-3 prompt (review — paste-ready)

```text
You are the stage-3 REVIEW agent for chunk 4 of the #1766 habit board reassign dispatch (branch feat/ui-habit-board-edit-row). MERGE-HOLD CHUNK: the PR description must state plainly that this PR adds a user-visible Board row to the habit edit form (with a read-only single-board posture) and is held for the operator's review of the before/after renders at /var/tmp/habit-board-ui-review/compare/ (scratch, never committed) before merge — say that in the PR body.

1. Read AGENTS.md, .artifacts/plans/2026-12-14-habit-target-board-reassign-ux-plan.md (§2-§6, §8), .artifacts/plans/2026-12-14-habit-target-board-reassign-plan.md (§0 D9-D11, §5), and the stage-1 plan (.artifacts/plans/2026-12-14-habit-board-move-chunk4-ui-plan.md); review the full branch diff (git diff main...HEAD) in ../taskboard-WT-feat-ui-habit-board-edit-row. Begin by rebasing onto main (git fetch origin --prune; rebase onto origin/main; drop already-merged duplicates; push --force-with-lease only if history rewrote).
2. Functional focus (the invariants that could silently break): (a) the save gate dispatches ONE UpdateHabit whose board leg is sparse when untouched — a title-only save never churns clocks.board onto the wire; (b) the stale-pick reconciliation drops the pick and still saves other edits (the #1314 law — us1_s5 must not have been weakened); (c) the archived-current-board label reads from state including archived rows and the dropdown lists live boards only, with NO row selected (the projection's selected:None — an index-0 fallback here would silently highlight a wrong board); (d) the read-only posture is ONE anatomy (field-enabled false + zero rows), no kiosk/platform branch beyond the picker-mounted AND; (e) can_save arms on a board pick alone (the changes_is_empty board leg); (f) the pick seam stages only — zero engine contact; (g) goldens: ZERO PNGs changed on the branch — verify with git diff --stat on tests/goldens/; (h) the kiosk refusal journeys and the us5/us52/us60 family pass unmodified; (i) no test asserts label text; no sleeps; a11y names match the plan §2 contract; (j) SEAM_INVENTORY lists habit_edit_board_picked (an unlisted install is a finding).
3. UX completeness mandate: re-run scripts/ux-coverage.sh .artifacts/plans/2026-12-14-habit-target-board-reassign-ux-plan.md --gate --root .; the residual MISSING set must be exactly US-3/S3 and the cites-US-3 aggregation (chunk 5's W-6), everything else FOUND — anything else is a finding. Then execute the walkthrough protocol (docs/ux_planning.org §2.4) over every P1 story (US-1..US-4): the four cognitive-walkthrough questions per journey step with file:line or test evidence, then the six-heuristic pass over the touched surfaces (the Board row in all three postures: dropdown, archived-current, read-only). BLOCKER/MAJOR findings are fixed on the branch; MINOR findings become backlog issues (report the numbers).
4. Code-quality mandate: beyond functional review, evaluate (a) code quality: naming, comment discipline (comments state constraints, not narration), idiomatic use of the approved stack, no dead code or speculative generality, test quality per AGENTS §5; (b) the Single Responsibility Principle: presentation logic only in taskboard-ui-slint — the projection stays pure (no adapter/window types), the push stays orchestration, the seam stays staging (AGENTS §2); a boundary violation is an SRP violation; (c) a single level of abstraction per function body: a function either orchestrates named operations or works in primitive data, never mixes.
5. Re-run the gate yourself (pre-commit hooks + scripts/run-quality-gates.sh cargo nextest run --workspace, the long-command discipline: every cargo through scripts/memory-gate.sh, never the bare wrapper, never --no-verify); any failure is a finding.
6. Scan the branch's new TEST code for duplication against the Sonar new-code 3% gate before pushing (the shared journey fixture/builder pattern is the sanctioned shape — extract a helper, do not copy-paste fixture blocks; the task_detail_fit_probe's one-helper-many-arms precedent is the house answer).
7. Fix every issue directly on the branch (amend/reword — no duplicate-subject fixups; every commit standalone).
8. Ship: push the branch, open the PR to main with gh (the merge-hold + render-path wording in the body), report the URL. Do NOT watch CI — the dispatcher owns gh pr checks. main is protected: never merge; the user merges on GitHub.
9. Backlog issues: open/comment on `backlog:` GitHub issues autonomously (AGENTS §7 standing authorization); list the numbers.
10. Teardown: from the project root, git -C /home/viktoria/src/taskboard worktree remove --force ../taskboard-WT-feat-ui-habit-board-edit-row (everything is pushed; confirm with git worktree list that the removed path was the intended one). Kill every background poll/watch before you finish.

Report: verdict, walkthrough findings (per story, with evidence), gate + walkthrough-coverage outputs, what you fixed, PR URL (merge-hold wording confirmed), worktree-removed confirmation. Never merge; never touch main.
```
