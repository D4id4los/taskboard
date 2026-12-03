# [Plan] UX Journey Plan — Medium Batch M2a: Move-to-Gap Unification + Board Scroll Polish (`#1695`, `#1355`, `#1365`)

<!--
Copy of `.artifacts/templates/ux-journey-plan.md` (the guidance comment
STAYS in the copy per the template's law). Sections 2, 4, 6, 7 use the
fixed table headers AND fixed level-2 heading titles —
scripts/ux-coverage.sh parses them. Step IDs are greppable tokens;
tests embed them in snake_case (US-71/S1 -> us71_s1). The story
numbering starts at US-71 deliberately: the shared us<N>_s<M> test-name
space below US-70 is occupied (ambient hits would read AMBIGUOUS at the
gate — docs/ux_planning.org §2.3). Cells avoid `|`.
-->

- **Date**: 2026-12-03
- **Kind**: UX journey plan — user stories, journeys, flows, wiring contract for Medium Batch M2a (unified move-to-gap mint + board columns scroll polish). No implementation decisions beyond the command contract.
- **Origin**: Operator rulings 39a (`#1695` + `#1355`: a unified `MoveTasksToGap` command replaces the separate move/reorder paths AND fixes the `gap == 0` panic) and 40a (`#1365`: leftward seek fix + re-clamp on resize + a horizontal scrollbar affordance on the board columns row), 2026-12-03. Prior art: `.artifacts/plans/2026-11-24-move-geometry-trio-plan.md` (B3, `#1247`), `.artifacts/plans/2026-11-24-scroll-to-focused-plan.md` (A5a D-4), the `#1365` golden-corpus evidence comment (2026-11-25).
- **Status**: ACCEPTED — dispatch may chunk from it
- **Surfaces touched**: `crates/taskboard-ui-slint/ui/compositions/board-layout.slint`, `crates/taskboard-ui-slint/src/view_state.rs`, `crates/taskboard-ui-slint/src/adapter/seams/drag.rs` (command shapes only, no seam changes), `crates/taskboard-domain/src/messages.rs`, `crates/taskboard-domain/src/command.rs`, `crates/taskboard-domain/src/order.rs`, `crates/taskboard-domain/src/undo.rs`, `crates/taskboard-domain/src/journal.rs`
- **Platform scope**: both (US-71..US-73 desktop pointer + keyboard; US-74..US-75 desktop keyboard posture — the seek/re-clamp math is posture-independent; US-76 renders on desktop AND kiosk — a passive paint affordance, no interaction)

## 1. Scope & goals

Two gaps close in one batch:

1. **The move mint lands at the aimed gap, everywhere (`#1695` + `#1355`, ruling 39a)**: today a cross-stack drop or keyboard confirm at an interior position silently lands at the target stack's bottom — the B3 ruling (`order.rs:27-38`) collapsed every cross-stack aim except exactly gap 0 to the append, while the UI computes, paints (the insertion hairline) and arms the aimed gap. The multi-move block-splice shares the defect class: a dense target stack falls back to a deterministic tail append, and a multi-selection dropped at its own stack's gap 0 above a remaining neighbour **panics** (`order.rs:148`, `remaining[gap - 1]` with `gap == 0` — index-underflow panic in debug, out-of-bounds panic in release). One new engine command — `MoveTasksToGap { tasks, stack, gap }` — replaces the separate `TaskReorder`/`MoveTask`/per-member-`MoveTask` UI minting paths: the engine resolves the aim over the canonical row source, splices the moved set at the gap, and renumbers dense, so every aim (same-stack, cross-stack, interior, gap 0, dense) is expressible and the panic site is deleted by construction.
2. **The board columns row's overflow regime becomes fully navigable (`#1365`, ruling 40a)**: the horizontal `Flickable` wrap landed (re-land `5f181bd3`), but its seek is one-armed — the leftward arm's clip test (`left < 0`) compares a layout child's content-space x against the content origin and can never fire, so a keyboard focus landing in a column left of the current viewport never seeks; the rightward arm computes its shift as if the row were at rest, so once scrolled it over/under-shoots; and nothing re-clamps `content-x` when the viewport or the content resizes (Slint's `Flickable` clamps only during input gestures — `ensure_in_bound` in `i-slint-core`'s `items/flickable.rs` runs on drag/wheel/flick events only), leaving dead space after a divider drag, a window resize, or a stack deletion. The batch fixes the seek math (window-space tests, minimal shift, both directions), adds the re-clamp, and paints a horizontal scrollbar affordance (the settings-view r2 D30 vertical idiom's horizontal twin) so the overflow regime is legible.

**Non-goals** (each with a home):
- The CLI's absolute `task move --order` verb stays `MoveTask` (the documented CLI verb; `TaskReorder`'s doc pins this — the verb and the undo inverse payload are untouched). Home: stays as-is; no issue needed.
- The CLI's `--before/--after` leg keeps minting same-stack `TaskReorder` (a legacy alias whose engine arm delegates to the unified resolution); cross-stack `--before/--after` stays refused. Home: backlog issue on demand; none filed.
- The compact switcher's append-only segment drop (R-3, `seams/drag.rs:152-182`) is unchanged — a column-level aim mints the append gap of the unified command, byte-identical landing to today. Home: stays as-is.
- Same-stack reorders still enqueue no Deck push op on Deck-bound boards (the pre-existing files/Deck asymmetry discovered during planning — files boards sync reorders via the board-document flush, Deck boards only sync cross-stack moves). Home: **#1787** (filed 2026-12-03 during this plan's stage 1); the unified command's enqueue policy preserves today's wire surface exactly.
- A centralized `ScrollBar` widget (`#1359`'s subject) — the board strip is the second inline consumer (settings-view's r2 D30 note: revisit at the third consumer); this batch paints inline, matching the idiom. Home: **#1359**.
- Reflow/wrap as an alternative to horizontal scroll: rejected by ruling 40a (the Flickable is the accepted container). Home: none.

## 2. Capability × surface matrix

| Capability | Board | TaskDetail | Today | Review | Settings | Capture | CLI |
|---|---|---|---|---|---|---|---|
| task.move-gap-pointer | E — US-71/S1, US-71/S3, US-72/S1, US-72/S2 | — (R-1) | — (R-1) | — (R-1) | — (R-1) | — (R-1) | — (R-2) |
| task.move-gap-keyboard | E — US-71/S2 | — (R-1) | — (R-1) | — (R-1) | — (R-1) | — (R-1) | — (R-2) |
| task.move-gap-undo | E — US-73/S1 | — (R-1) | — (R-1) | — (R-1) | — (R-1) | — (R-1) | E — US-73/S1 (the `taskboard undo` surface, unchanged) |
| board.seek-focused-column | D — US-74/S1, US-74/S2, US-74/S3 | — (R-3) | — (R-3) | — (R-3) | — (R-3) | — (R-3) | — (R-3) |
| board.reclamp-offset | D — US-75/S1, US-75/S2 | — (R-3) | — (R-3) | — (R-3) | — (R-3) | — (R-3) | — (R-3) |
| board.horizontal-scrollbar | D — US-76/S1, US-76/S2 | — (R-3) | — (R-3) | — (R-3) | — (R-3) | — (R-3) | — (R-3) |

**Rulings** (every deliberate absence):

| ID | Ruling | Reason | Home |
|---|---|---|---|
| R-1 | The move-gap grammar exists only on the Board surface | A task's order is a board-stack concept; the other surfaces never rendered move affordances (the UX-R8 law this batch extends, not changes). | — (structural, no backlog) |
| R-2 | The CLI gains no new mint this batch | The CLI's absolute `--order` verb and the same-stack `--before/--after` leg already land correctly; cross-stack `--before/--after` stays refused (the target-stack neighbour guard). Widening the CLI is a separate surface decision. | Backlog issue on demand; none filed |
| R-3 | Seek, re-clamp and scrollbar are board-only | They are the columns row's geometry law; no other surface owns a horizontal column strip (the today page's seek is vertical and already correct — A5a). | — (structural, no backlog) |
| R-4 | The kiosk board renders the scrollbar and obeys the seek/re-clamp math | The kiosk board mode mounts the same `BoardLayout`; the strip is passive paint (no interaction), and an overflowing kiosk board is exactly the fixture the `#1365` golden evidence showed clipped. Kiosk never exercises the keyboard seek (no focus walk on the appliance) — the math is inert there, not gated. | — (ruling 40a's scope: on the board view) |

## 3. User stories

### US-71 — A single move lands at the aimed gap, same-stack or cross-stack

- **Story**: As a keyboard or pointer user I want a move aimed at an interior position of another stack (or my own) to land exactly there, so the drop location the UI paints is the location I get.
- **Platforms**: both (pointer on desktop; the keyboard slot walk on desktop; the compact switcher keeps its append reading on both)
- **Entry points**: card drag released on a gap-zone DropArea (`board-gap-dropped`); card drag released on a column DropArea (`board-card-dropped`, column-level aim); `Flow::Move` confirm (`ActionId::TaskEdit` mid-move); the walk verbs (`NavFocus*`, `StackNext/StackPrev`) that arm the slot
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given a task in stack A and stack B holding ≥ 2 live rows, When the task is dropped at stack B's interior gap k (`1 <= k < len(B)`), Then exactly one `StateCommand::MoveTasksToGap { tasks: [t], stack: B, gap: k }` dispatches and the settled board shape places the task at index k of B — verified by journey.
  - AC-2: The same aim confirmed through the keyboard move flow dispatches the identical command (one construction site, `move_aim_command`) and lands identically — verified by journey.
  - AC-3: A gap 0 cross-stack aim lands before the target stack's first row (today's one surviving end arm, now the same command shape) — verified by journey.
  - AC-4: The in-place release (the confirmed gap on the dragged card's own position edges) dispatches nothing and ends the flow, and a stale (column, gap) drop settles the flow dispatching nothing — the existing US-2/AC-2 and F8 laws, re-pinned unchanged — verified by journey.

### US-72 — A multi-selection move lands the block at the aimed gap, gap 0 included

- **Story**: When I drag a selection of tasks to any gap — including the top gap of a stack that keeps some of its own rows behind — I want the whole block spliced at that gap in the set's existing relative order, so the aimed insertion point always wins (never a silent tail append, never a crash).
- **Platforms**: desktop (the modifier-click selection grammar is desktop-only)
- **Entry points**: card drag armed from any selected member, released on a gap-zone DropArea
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given an N ≥ 2 selection, When the set drops at a cross-stack gap k, Then exactly ONE `StateCommand::MoveTasksToGap { tasks: <anchor-ordered members>, stack: B, gap: k }` dispatches (today's N commands collapse to one) and the settled shape splices the block at k in member order — verified by journey.
  - AC-2: Given a selection of 2 of a 3-task stack A and a drop at stack A's gap 0 (above the one remaining row), Then one command dispatches, the block lands above the remaining row, and nothing panics — the `#1695`/`#1355` ruling's named regression (`order.rs:148` `remaining[gap - 1]` under `gap == 0`) — verified by domain pin + journey.
  - AC-3: Given a dense same-stack target (no free integer between the bracketing neighbours), the block still splices at the aimed gap — the `#1355` "no-room append fallback" leniency is retired: the engine's dense renumber always expresses the aim — verified by domain pin.
  - AC-4: A member not live against the apply-time state is absorbed (dropped from the set, the rest land) — today's per-member absorb law carried onto the one-command shape; an all-dead member list is the accepted no-op — verified by domain pin.

### US-73 — Undoing a move restores the whole pre-move arrangement

- **Story**: As a user who just moved one or many tasks across stacks I want one undo to restore every touched row's stack and order, so a cross-stack insertion is as reversible as the move it came from.
- **Platforms**: both (the undo surfaces are posture-independent; the moved verb is desktop-minted)
- **Entry points**: `ActionId::Undo` / the undo picker / `taskboard undo` (all unchanged surfaces over the new command's journal entry)
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given a cross-stack `StateCommand::MoveTasksToGap` (the moved rows plus the renumbered neighbours of two stacks), When undone, Then every touched row's (stack, order) restores to its pre-move value in one step, guarded by each row's position watermark (the `InverseClass::TaskReorder` batch, whose `StateCommand::MoveTask` payloads already carry absolute stacks) — verified by domain fold test.
  - AC-2: The undo entry's head label presents the move (an arm in the journal's exhaustive label table; the exact phrase is never asserted) — verified by domain fold test.
  - AC-3: Redo re-applies the same aim deterministically (the resolution is a pure function of apply-time state) — verified by domain fold test.

### US-74 — A keyboard focus landing in an off-viewport column seeks the row, both directions

- **Story**: When the keyboard focus walk lands in a column that is outside the visible columns window — left or right of it — I want the columns row to scroll just enough to bring that column inside, so the focus ring is never hidden on an overflowing board.
- **Platforms**: desktop (the focus walk is a keyboard posture; the seek itself is posture-independent paint geometry)
- **Entry points**: `NavFocus*`/`TaskMove` walk strokes landing on a board card (the `FocusScrollHint` edge), the move-flow's aim strokes (the `push_move_scroll_hint` twin)
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given the row scrolled right (a left-clipped column exists), a landing in that column seeks the row RIGHT — the landed column's left edge enters the viewport — the `left < 0` dead arm fixed (a layout child's content-space x is never negative; the clip test must read window space) — verified by probe.
  - AC-2: A landing in a right-clipped column seeks LEFT by the minimal shift computed in window space (the current arm's at-rest arithmetic over/under-shoots once `content-x != 0`); no overshoot past either content edge — verified by probe.
  - AC-3: The fitting regime (Σ widths ≤ row width) still moves nothing — no dead scroll range — the existing law, re-pinned — verified by probe.

### US-75 — The scroll offset re-clamps when the viewport or content resizes

- **Story**: When the board's geometry changes under a scrolled row (window resize, a divider drag, a stack created or deleted, a scale change), I want the offset clamped back into the reachable range, so no dead space appears and no column becomes unreachable.
- **Platforms**: both (geometry, not input)
- **Entry points**: any viewport/content resize while `content-x != 0`
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given the row scrolled to its right end, When the content shrinks (a stack is removed or a column narrows), Then `content-x` re-clamps so the rightmost content edge sits inside the viewport — Slint's `Flickable` clamps only on input gestures, never on resize — verified by probe.
  - AC-2: Growing the viewport (a wider window) re-clamps toward 0 symmetrically; the fitting regime pins the offset at 0 — verified by probe.

### US-76 — The overflow regime paints a horizontal scrollbar affordance

- **Story**: As a user (or a kiosk viewer) looking at an overflowing board I want a horizontal scrollbar at the columns row so the clipped columns are discoverable as content rather than lost pixels.
- **Platforms**: both (passive paint; R-4)
- **Entry points**: mount/resize of the board view in the overflow regime (Σ resolved widths > row width)
- **Priority**: P2
- **Acceptance**:
  - AC-1: Given the overflow regime, the strip mounts at the viewport's bottom edge — track + proportional thumb + position, the settings-view r2 D30 vertical idiom's horizontal twin, house tokens only; the thumb's geometry tracks `content-x`; the strip is PAINT-ONLY (no TouchArea child) so it steals no click, no drag, no drop — the dead-zone layers and the gap DropAreas keep their hit-testing — verified by probe + golden cells.
  - AC-2: Given the fitting regime, no strip mounts — verified by probe (absence) + golden cells.

## 4. Journey specs

### US-71 — Single move lands at the aimed gap

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-71/S1 | Board gap-zone DropArea (`board-layout.slint` per-card delegate `gap-zone`) | drag card from stack A, release on stack B's interior gap k (the hairline arms) | `StateCommand::MoveTasksToGap` | settled board shape places t at index k of B; flow ends | stale (column, gap) drop settles, dispatches nothing (the F8 law); in-place gap releases silent (the in-place law) |
| US-71/S2 | Board keyboard move flow (`Flow::Move` confirm) | arm move, walk target/slot to a cross-stack interior slot, confirm | `StateCommand::MoveTasksToGap` | same landing as S1 — the one construction site, equivalence by construction | Escape, the cancel stroke, the toggle re-request and `SetMode(Normal)` end the flow dispatching nothing (the settle matrix law) |
| US-71/S3 | Board gap-zone, gap 0 cross-stack | release above stack B's first card | `StateCommand::MoveTasksToGap` | t lands before B's first row (today's end arm, same shape) | same stale-settle and in-place laws |

### US-72 — Multi-selection block lands at the aimed gap

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-72/S1 | Board gap-zone DropArea with an N ≥ 2 selection | drag from a member, release on a cross-stack gap k | `StateCommand::MoveTasksToGap` (ONE command for the set, anchor order) | block spliced at k in the set's existing relative order; selection clears with the flow | stale drop settles; Escape clears selection + flow (the selection settle law, unchanged) |
| US-72/S2 | Board gap-zone, own-stack gap 0 above a remaining neighbour | select 2 of 3 stack-A rows, drag from a non-first member, release at stack A gap 0 | `StateCommand::MoveTasksToGap` | block lands above the remaining row; NO panic (the ruling 39a regression: today this panics at `order.rs:148`) | an all-dead member list is the engine's accepted no-op (the absorb law) |
| US-72/S3 | Dense same-stack aim | drag a single card into a gap whose bracketing neighbours leave no integer room | `StateCommand::MoveTasksToGap` | the engine renumbers dense — the aim lands (the `#1355` append fallback retired) | the mover's own edges (gap == position or position+1) stay the accepted silent no-op |
| US-72/S4 | Any aim with a vanished member | apply-time member death (a race between arm and apply) | `StateCommand::MoveTasksToGap` | the dead member is absorbed; the live rest land (the documented leniency) | an all-dead member list dispatches nothing observable (the no-op) |

### US-73 — Undo restores the pre-move arrangement

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-73/S1 | Undo surface (stroke, picker, CLI) over a journaled cross-stack move | undo once | `StateCommand::MoveTask` per touched pre-image row (the synthesis batch) | every touched row's (stack, order) restores in one step; each row guarded by its position watermark (an interleaved write refuses typed) | `NothingToUndo` and the watermark refusal stay typed; redo re-applies deterministically |

### US-74 — Focus seek, both directions

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-74/S1 | Columns row `Flickable` (`columns-row`), overflow regime, row scrolled right | walk focus into a left-clipped column (the `FocusScrollHint` nonce edge) | — display only (slint-local geometry; no command) | the row seeks right the minimal shift; the landed column's left edge enters the viewport | fitting regime: no dead range, the seek inert (US-74/S3) |
| US-74/S2 | Columns row `Flickable`, row scrolled (either offset), landing in a right-clipped column | walk focus into it | — display only | the row seeks left the minimal window-space shift; no overshoot past the content's right edge | the seek clamps structurally to `[view − content-width, 0]` |
| US-74/S3 | Columns row `Flickable`, fitting regime | walk focus anywhere | — display only | nothing moves (the existing law) | — |

### US-75 — Re-clamp on resize

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-75/S1 | Columns row `Flickable` scrolled to the right end; content shrinks (stack deleted, column narrowed, window narrowed) | external resize while `content-x != 0` | — display only | `content-x` re-clamps into `[view − content-width, 0]` — the rightmost content edge inside the viewport; no dead space | the fitting regime clamps to 0 (US-75/S2's twin) |
| US-75/S2 | Columns row `Flickable` scrolled; viewport grows | widen the window while scrolled | — display only | the offset re-clamps symmetrically toward 0 | — |

### US-76 — Horizontal scrollbar affordance

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-76/S1 | Board columns row, overflow regime (desktop AND kiosk board mode) | none — passive paint | — display only | the strip (track + proportional thumb, position from `content-x`) mounts at the viewport's bottom edge; thumb geometry tracks the offset live; paint-only — no TouchArea, no click, drag or drop stolen | no strip in the fitting regime (US-76/S2); the dead-zone and gap-drop hit-testing laws stay green |
| US-76/S2 | Board columns row, fitting regime | none | — display only | no strip mounts | — |

## 5. Interaction flows

```mermaid
flowchart LR
  subgraph move["US-71..US-73 (one mint)"]
    A[pointer gap-zone drop] --> M[move_aim_command<br/>the one construction site]
    B[column-level drop +<br/>compact switcher twin] --> M
    C[keyboard Flow::Move confirm] --> M
    M --> D["StateCommand::MoveTasksToGap"]
    D --> E[engine: clamp gap over<br/>remaining = live rows − moved set]
    E --> F[splice + dense renumber<br/>position clocks + board flush]
    F --> G[journal PreImages<br/>InverseClass TaskReorder]
    G --> H[undo: MoveTask batch<br/>per touched pre-image row]
  end
  subgraph scroll["US-74..US-76 (slint-local)"]
    I[FocusScrollHint nonce edge] --> J[window-space clip test]
    J -->|left-clipped| K[seek right, minimal]
    J -->|right-clipped| L[seek left, minimal]
    J -->|inside| Z[inert]
    N[viewport or content resize] --> O[re-clamp content-x]
    P[overflow regime] --> Q[scrollbar strip paints]
    R[fitting regime] --> S[no strip]
  end
```

## 6. Wiring inventory

| ID | Surface file | Widget | Callback | Adapter seam | ActionId | Commands | Row addressing | Journey steps | Test |
|---|---|---|---|---|---|---|---|---|---|
| W-1 | `crates/taskboard-ui-slint/ui/compositions/board-layout.slint` | `DropArea` (`gap-zone`, per-card delegate) | `board-gap-dropped` | `on_board_gap_dropped` | — | `StateCommand::MoveTasksToGap` | — | US-71/S1 | `focus_restore_and_board_interaction_journeys.rs::us71_s1_cross_stack_interior_gap_drop_lands_at_the_gap` |
| W-2 | `crates/taskboard-ui-slint/src/view_state.rs` | `Flow::Move` confirm (`confirm_move`) | — | `interpret.rs::interpret_move` | `ActionId::TaskEdit` | `StateCommand::MoveTasksToGap` | — | US-71/S2 | `board_move_journeys.rs::us71_s2_keyboard_move_confirms_interior_cross_stack_slot` |
| W-3 | `crates/taskboard-ui-slint/ui/compositions/board-layout.slint` | `DropArea` (`gap-zone`), gap 0 aim | `board-gap-dropped` | `on_board_gap_dropped` | — | `StateCommand::MoveTasksToGap` | — | US-71/S3 | `focus_restore_and_board_interaction_journeys.rs::us71_s3_gap_zero_cross_stack_lands_before_the_first` |
| W-4 | `crates/taskboard-ui-slint/src/view_state.rs` | selection drag confirm (`confirm_drag_move`, the multi branch) | — | `seams/drag.rs::on_board_gap_dropped` | — | `StateCommand::MoveTasksToGap` | — | US-72/S1 | `focus_restore_and_board_interaction_journeys.rs::us72_s1_block_move` |
| W-5 | `crates/taskboard-ui-slint/ui/compositions/board-layout.slint` | `DropArea` (`gap-zone`), own-stack gap 0 | `board-gap-dropped` | `on_board_gap_dropped` | — | `StateCommand::MoveTasksToGap` | — | US-72/S2 | `focus_restore_and_board_interaction_journeys.rs::us72_s2_selection_drop_at_gap_zero_lands_the_block_at_the_top` |
| W-6 | `crates/taskboard-domain/src/command.rs` | — (engine resolution arm) | — | — | — | `StateCommand::MoveTasksToGap` | — | US-72/S3 | `command.rs::us72_s3_dense_target_splices_at_the_gap` |
| W-7 | `crates/taskboard-domain/src/command.rs` | — (engine resolution arm, absorb edge) | — | — | — | `StateCommand::MoveTasksToGap` | — | US-72/S4 | `command.rs::us72_s4_dead_member_absorbed_and_all_dead_no_ops` |
| W-8 | `crates/taskboard-domain/src/undo.rs` | — (undo synthesis over the new arm) | — | — | — | `StateCommand::MoveTask` | — | US-73/S1 | `crates/taskboard-domain/src/undo/tests.rs::us73_s1_move_tasks_to_gap_undo_restores_the_pre_move_arrangement` |
| W-9 | `crates/taskboard-ui-slint/ui/compositions/board-layout.slint` | `DropArea` seek handler (`column-seek-nonce` changed arm, window-space math) | — | — | — | — | — | US-74/S1 | `columns_seek_probe_tests.rs::us74_s1_a_landing_left_of_the_viewport_seeks_the_row_right` |
| W-10 | `crates/taskboard-ui-slint/ui/compositions/board-layout.slint` | `DropArea` seek handler (rightward arm, window-space minimal shift) | — | — | — | — | — | US-74/S2 | `columns_seek_probe_tests.rs::us74_s2_the_seek_is_a_minimal_shift_under_scroll` |
| W-11 | `crates/taskboard-ui-slint/ui/compositions/board-layout.slint` | `DropArea` seek handler (fitting-regime inert leg) | — | — | — | — | — | US-74/S3 | `columns_seek_probe_tests.rs::us74_s3_fitting` |
| W-12 | `crates/taskboard-ui-slint/ui/compositions/board-layout.slint` | `Flickable` (`columns-row`) re-clamp (`changed width` / `changed content-width` handlers) | — | — | — | — | — | US-75/S1 | `columns_seek_probe_tests.rs::us75_s1_content_shrink_reclamps_the_offset_no_dead_space` |
| W-13 | `crates/taskboard-ui-slint/ui/compositions/board-layout.slint` | `Flickable` (`columns-row`) re-clamp (viewport-growth leg) | — | — | — | — | — | US-75/S2 | `columns_seek_probe_tests.rs::us75_s2_viewport_growth_reclamps_toward_zero` |
| W-14 | `crates/taskboard-ui-slint/ui/compositions/board-layout.slint` | `Rectangle` strip (`columns-scrollbar`, paint-only, id for the probe) | — | — | — | — | — | US-76/S1 | `columns_seek_probe_tests.rs::us76_s1_the_overflow_regime_paints_the_scrollbar` |
| W-15 | `crates/taskboard-ui-slint/ui/compositions/board-layout.slint` | `Rectangle` strip (fitting-regime absence leg) | — | — | — | — | — | US-76/S2 | `columns_seek_probe_tests.rs::us76_s2_the_fitting_regime_paints_no_scrollbar` |
| W-16 | `crates/taskboard-ui-slint/tests/journeys/golden_visuals.rs` | golden corpus (overflow-regime board cell `board-overflow-1.0-1000.png` carries the strip) | — | — | — | — | — | the strip's committed pixels ride the named overflow golden test — no interactive step exists to cite | `golden_visuals.rs::the_board_overflow_scrollbar_golden_holds` |
| W-17 | `crates/taskboard-ui-slint/ui/compositions/board-layout.slint` | `DropArea` (`drop-zone`, per-column) and compact `switcher-card-dropped` (column-level aim = the append gap; the landing is byte-identical to today, R-3) | `board-card-dropped` | `on_board_card_dropped` | — | `StateCommand::MoveTasksToGap` | — | — | `focus_restore_and_board_interaction_journeys.rs::us3_s2_compact_segment_drop_moves_the_card` |

W-9, W-10, W-11, W-12, W-13, W-14 and W-15 carry no Commands cell because the seek, the re-clamp and the strip are slint-local geometry over the `FocusScrollHint` global and the `Flickable`'s own offset — display-only rows (the Journey steps cell names the surface behavior; no command exists to mint). W-16 is the golden-corpus witness for US-76's committed-artifact half (no step token: the strip's pixels ride the named golden tests' re-baseline).

test-alias: us71_s3_gap_zero_cross_stack_lands_before_the_first -> focus_restore_and_board_interaction_journeys.rs::us2_s2_gap_drop_commits_the_insertion_order
test-alias: us72_s1_block_move -> focus_restore_and_board_interaction_journeys.rs::us4_s2_selection_drag_moves_all_in_anchor_order
test-alias: us74_s3_fitting -> columns_seek_probe_tests.rs::a_landing_in_the_fitting_regime_rearms_nothing

## 7. Command-contract delta

| Kind | Name | Payload sketch | Journeys |
|---|---|---|---|
| StateCommand | `MoveTasksToGap` | `{ tasks: Vec<TaskId>, stack: StackId, gap: usize }` — the moved set in the caller's anchor order (single move = one member), the target stack (same-stack aims included), the gap index into the target stack's live sequence EXCLUDING the moved set, clamped `0..=len(remaining)`. Engine: resolve over the canonical `(order, id)` row source, splice the set at the gap in payload order, renumber dense `0..n`, stamp `clocks.position` on changed rows only, enqueue `LocalOp::MoveTask(id)` per stack-changing member (today's cross-stack wire surface preserved verbatim — the Deck reorder primitive; files boards ride the board flush as today), plus the board flush. In-place no-op: the spliced sequence equals the current sequence. Absorb: dead members dropped; an all-dead list is the no-op. | US-71, US-72 |
| StateCommand | `TaskReorder` | `{ id, target }` — LEGACY ALIAS: no UI path mints it any more; it stays in the enum because the SQLite journal blob is serde externally-tagged and removing the variant would turn every pre-M2a reorder entry into a typed `Corrupted` at load. The planner arm delegates to the unified resolution (the task's apply-time stack, `gap = target`); the undo class arm stays. The CLI `--before/--after` leg keeps minting it (same-stack, unchanged behavior). | — (compatibility surface; US-71 and US-72 no longer produce it) |
| StateCommand | `MoveTask` | `{ id, stack, order }` — UNCHANGED: the CLI's absolute verb and the undo inverse's payload, verbatim per the B3 law. | US-73 (inverse payloads) |
| UiRequest | (none) | — | — |
| ActionId | (none) | — | — |

## 8. Verification plan

- **Journey tests** (step-ID-named; root `crates/taskboard-ui-slint/tests/`):
  - `focus_restore_and_board_interaction_journeys.rs::us71_s1_cross_stack_interior_gap_drop_lands_at_the_gap` (US-71/S1)
  - `board_move_journeys.rs::us71_s2_keyboard_move_confirms_interior_cross_stack_slot` (US-71/S2)
  - `focus_restore_and_board_interaction_journeys.rs::us72_s2_selection_drop_at_gap_zero_lands_the_block_at_the_top` (US-72/S2 — the ruling's named panic regression, on a ≥ 3-task fixture variant)
  - `columns_seek_probe_tests.rs::us74_s1_a_landing_left_of_the_viewport_seeks_the_row_right` (US-74/S1)
  - `columns_seek_probe_tests.rs::us74_s2_the_seek_is_a_minimal_shift_under_scroll` (US-74/S2)
  - `columns_seek_probe_tests.rs::us75_s1_content_shrink_reclamps_the_offset_no_dead_space` (US-75/S1)
  - `columns_seek_probe_tests.rs::us75_s2_viewport_growth_reclamps_toward_zero` (US-75/S2)
  - `columns_seek_probe_tests.rs::us76_s1_the_overflow_regime_paints_the_scrollbar` (US-76/S1, incl. the paint-only guard)
  - `columns_seek_probe_tests.rs::us76_s2_the_fitting_regime_paints_no_scrollbar` (US-76/S2)
- **Bound/aliased evidence** (existing tests updated in place to the new command shapes — the names stay, the aliases bind them):
  - `focus_restore_and_board_interaction_journeys.rs::us2_s2_gap_drop_commits_the_insertion_order` → US-71/S3 (extended: cross-stack gap 0 + the unified command shape; the in-place and stale-settle legs stay)
  - `focus_restore_and_board_interaction_journeys.rs::us4_s2_selection_drag_moves_all_in_anchor_order` → US-72/S1 (ONE command now)
  - `columns_seek_probe_tests.rs::a_landing_in_the_fitting_regime_rearms_nothing` → US-74/S3 (unchanged law)
  - `focus_restore_and_board_interaction_journeys.rs::us3_s2_compact_segment_drop_moves_the_card` → W-17's append-reading witness (the command shape re-pointed, the landing identical)
- **Seam tests** (exact-command assertions): the remaining move/drag pins re-point from `TaskReorder`/`MoveTask` sequences to the single `MoveTasksToGap` shape (typed `matches!`/structural equality only): `board_move_journeys.rs`'s confirm pins, `view_state.rs`'s `move_flow_confirms_the_aimed_slot_order`, `flow_table_tests.rs`'s drained-command pin, `view_component_tests.rs`'s append pin.
- **Fold/presentation tests**: domain pins for the engine arm (splice, dense renumber, gap 0, absorb, no-op edges — the `order.rs` proptest pins re-homed to the engine resolution), the undo fold (`crates/taskboard-domain/src/undo/tests.rs::us73_s1_move_tasks_to_gap_undo_restores_the_pre_move_arrangement`), and the journal label table's new arm (presence, never phrase text).
- **Kiosk gates**: `golden_visuals.rs::the_kiosk_board_golden_holds` re-baselines with the strip (R-4); kiosk renders no keyboard-seek affordance (none exists — the seek is inert without focus hints).
- **Manual**: the walkthrough protocol at stage 3 covers feel: the hairline-to-landing correspondence on a dense board, the seek's minimal-shift feel, the strip's legibility at 0.5 scale.
- **Mutation lane**: every new engine arm mutant is killed by the domain pins above; the `scripts/mutation-accepted.txt` line-shift audit rides the implementation plan §9.

## 9. Definition of done

- [ ] `scripts/ux-coverage.sh .artifacts/plans/2026-12-03-m2a-move-to-gap-and-board-scroll-ux-plan.md --gate` exits 0
- [ ] Every P1 story's journey completes end-to-end including escapes
- [ ] Walkthrough protocol executed at stage 3; findings resolved or homed
- [ ] All matrix absences carry rulings; census updated (`docs/ux-surface-census.org` board task.move rows + the board seek/scrollbar rows)
- [ ] Non-goals filed as backlog issues (#1787 filed; #1359 carries the scrollbar-widget debt)
