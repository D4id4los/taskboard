# [Plan] Medium Batch M2a — Unified `MoveTasksToGap` (`#1695`+`#1355`, ruling 39a) & Board Scroll Polish (`#1365`, ruling 40a)

- **Date**: 2026-12-03
- **Kind**: TDD implementation plan (dispatch chunk work order). Origin (UX law): `.artifacts/plans/2026-12-03-m2a-move-to-gap-and-board-scroll-ux-plan.md` — ACCEPTED; chunk from it, never instead of it.
- **Base**: `origin/main` @ `ae364735` (worktree `taskboard-WT-feat-ui-m2a-move-to-gap-and-board-scroll-polish`, branch `feat/ui-m2a-move-to-gap-and-board-scroll-polish`). All `file:line` anchors below are against that SHA; re-anchor after each phase lands.
- **Issues**: `#1695` (cross-stack drops land at the stack bottom), `#1355` (multi-move splice fallback / the `gap == 0` panic), `#1365` (board columns overflow regime). Discovery filed during planning: **#1787** (same-stack reorders never push a Deck op — out of scope, wire surface preserved).
- **Command contract**: exactly one new variant — `StateCommand::MoveTasksToGap { tasks: Vec<TaskId>, stack: StackId, gap: usize }` (additive, serde externally tagged). `TaskReorder` stays as a legacy delegating alias (journal decode compatibility — the SQLite `journal` blob is serde externally tagged; removing the variant would turn every pre-M2a reorder entry into typed `Corrupted` at load, `crates/taskboard-storage-sqlite/src/codec.rs:505-528`). `MoveTask` untouched (CLI verb + undo inverse payload). No wire-format change: the outbox `LocalOp` vocabulary is untouched; the Deck/files connectors never see `StateCommand` (verified: zero `StateCommand` references under `crates/taskboard-sync-nextcloud/src/`, `crates/taskboard-sync-files-nextcloud/src/`, `crates/taskboard-sync-files/src/`).

## 0. Wire-impact statement (dispatcher's merge-hold review)

**NO new wire command variant reaches either connector.** The new `StateCommand::MoveTasksToGap`:
- is serialized ONLY into the LOCAL SQLite undo journal (`codec.rs` `JournalPayload`) — a local schema, additive (externally tagged enum gains a variant; old databases never contain the tag, new journals decode fine on old... readers only need the new binary, which this PR ships);
- plans the SAME persistence actions as today's paths: `UpsertTask` per changed row, `EnqueueOp(LocalOp::MoveTask(id))` per stack-changing member (identical to today's cross-stack `MoveTask` arm, `command.rs:1630`), and `EnqueueOp(LocalOp::FlushBoardAppData(board))` (identical to `task_reorder_plan`'s flush, `command.rs:1002-1004`);
- therefore the Deck REST wire calls and the files-sync documents are byte-shape-identical to today's per-path behavior. **The dispatcher's merge-hold review should confirm this paragraph against the landed diff** — the loud flag was requested, and the answer is: additive local journal variant, zero connector-visible delta. The same-stack Deck push gap stays open as #1787 (deliberately unchanged).

## 1. Phase 1 — Domain: the command + engine resolution (TDD)

### 1.1 The variant (`crates/taskboard-domain/src/messages.rs`)

Insert after the `TaskReorder` variant (lines 103-108) a documented variant:

```rust
/// Move one or more tasks to a (stack, gap) aim — the ONE move mint
/// (ruling 39a, 2026-12-03, #1695 + #1355): the UI's pointer drop, the
/// keyboard confirm and the multi-selection drop all build this command
/// (`order.rs::move_aim_command`), so command equivalence is by
/// construction and every aim — same-stack, cross-stack, interior, gap
/// 0, dense — is expressible. The engine resolves the gap over the
/// target stack's canonical `(order, id)` live rows EXCLUDING the moved
/// set, splices the set at the clamped gap in payload order, and
/// renumbers dense. Deliberate leniencies, documented here and pinned in
/// the tests: dead members are absorbed (dropped, the rest land), an
/// all-dead `tasks` is the accepted no-op, `gap` past the end clamps to
/// the append slot, duplicate members collapse to their first
/// occurrence. `MoveTask` stays the CLI's absolute verb and the undo
/// inverse's payload; `TaskReorder` stays as a legacy alias whose arm
/// delegates here (journal decode compatibility).
MoveTasksToGap {
    /// The moved tasks in the caller's anchor order (single move = one member).
    tasks: Vec<TaskId>,
    /// The target stack (same-stack aims included).
    stack: StackId,
    /// Gap index into the target stack's live sequence excluding the moved set.
    gap: usize,
},
```

### 1.2 The engine arm + helper (`crates/taskboard-domain/src/command.rs`)

New helper `move_tasks_to_gap_plan` placed directly after `task_reorder_plan` (which ends at line 1019; `no_op` is at 4565 for reference). Resolution — ONE arithmetic, no `remaining[gap - 1]` anywhere:

1. `let stack = live_stack(app, *stack)?` (the `MoveTask` arm's typed refusal, line 1620 precedent).
2. Filter `tasks` to live-at-apply members (`Task::is_live`, the absorb law; duplicates deduped via a `BTreeSet` keep-first-payload-order pass). Empty live set → `Ok(no_op())`.
3. `remaining`: the target stack's live rows NOT in the moved set, sorted `(order, id)` (the canonical row source, `task_reorder_plan` lines 946-953 verbatim).
4. `let gap = gap.min(remaining.len())` (the clamp; **gap 0 is trivially valid — the panic's root cause is structurally absent**).
5. Post sequence: `remaining[..gap] ++ members-in-payload-order ++ remaining[gap..]` — members whose CURRENT (stack, order) equals their payload position edges participate in the sequence computation normally; the no-op detection in step 6 handles the in-place aims.
6. No-op rule: build the target stack's full CURRENT live sequence (including members, `(order, id)`); if the post sequence's member-ordered id list equals the current one (i.e. the splice is the identity), return `Ok(no_op())`. (This subsumes the single-mover's `target == position || target == position + 1` edges — `task_reorder_plan` lines 964-967 — and the multi-set's identity splice, one rule instead of two.)
7. Renumber the target stack's live rows dense `0..n` over the post sequence; `UpsertTask` only rows whose `order` (or `stack`, for cross-stack members) changed, each stamping `clocks.position = now`, `authors.position = author` (the `MoveTask` stamp field law, `task_reorder_plan` lines 969-989 verbatim).
8. `EnqueueOp(LocalOp::MoveTask(id))` for every member whose stack changed (the Deck move primitive's trigger — byte-identical to today's `MoveTask` arm; same-stack reorders enqueue no task op exactly as today, #1787's recorded asymmetry).
9. `EnqueueOp(LocalOp::FlushBoardAppData(stack.board))` (the D-H9 flush, unconditional like `task_reorder_plan` line 1002).
10. `CommandOutcome::Applied`.

The `StateCommand::MoveTasksToGap` match arm (insert after the `TaskReorder` arm at line 1675) is a one-liner delegating to the helper.

### 1.3 The legacy alias (`TaskReorder`'s arm, `command.rs:1673-1675`)

Rewrite the `TaskReorder` arm to delegate: resolve the task's apply-time stack (`app.tasks.get(id)` → `stack`) and call `move_tasks_to_gap_plan(app, &[*id], stack, *target, ...)`. The `TaskMoveUp`/`TaskMoveDown` arm (lines 1647-1666) keeps calling `task_reorder_plan` — untouched arms, one reorder law per entity kind stays true.

### 1.4 Domain tests (write FIRST, watch them fail, then implement)

In `command.rs`'s `#[cfg(test)]` block (the TaskReorder pin section 5735-5996 is the shape template):

- `move_tasks_to_gap_cross_stack_interior_gap_lands_at_the_gap` — A[t0(0) t1(1)], B[c0(0) c1(1)]; move t0 to B gap 1 → post seq `[c0, t0, c1]`, dense `0..3`, position clocks stamped on the changed rows only.
- `move_tasks_to_gap_gap_zero_lands_before_the_first_row` — cross-stack AND same-stack legs (gap 0 with a non-member remaining — the exact arithmetic `multi_move_commands` panicked on).
- `move_tasks_to_gap_splices_dense_targets_at_the_gap` (the gate token `us72_s3_dense_target_splices_at_the_gap`) — dense orders `0..n`, no free integer; the aim lands (the #1355 fallback retired).
- `move_tasks_to_gap_multi_set_lands_in_anchor_order` — payload order governs the splice; the anchor-order law.
- `move_tasks_to_gap_in_place_aims_no_op` — single mover's own edges; a multi-set identity splice; assert `plan == no_op()`.
- `move_tasks_to_gap_dead_member_absorbed_and_all_dead_no_ops` (the gate token `us72_s4_dead_member_absorbed_and_all_dead_no_ops`) — one dead member dropped, the rest land; all-dead → `no_op()`.
- `move_tasks_to_gap_gap_clamps_to_the_append` — `gap > len(remaining)` lands the block at the tail.
- `move_tasks_to_gap_refuses_unknown_stack_and_dead_members_typed` — `UnknownStack` for a missing target; the absorb law covers dead MEMBERS (typed refusal only for a missing TARGET stack).
- `move_tasks_to_gap_enqueues_move_ops_for_stack_changers_only` — cross-stack member → one `LocalOp::MoveTask`; same-stack-only batch → none; the flush always rides.
- proptest `move_tasks_to_gap_permutes_exactly_and_renumbers_dense` — the `task_reorder_yields_exactly_one_row_permutation` shape (lines 5950-5996) generalized: k members, random gap, post sequence = the analytic splice, orders dense and duplicate-free.

### 1.5 Order mint collapse (`crates/taskboard-domain/src/order.rs`)

- `move_aim_command` (lines 59-82) becomes the ONE mint: same-stack and cross-stack alike return `StateCommand::MoveTasksToGap { tasks: vec![task], stack: target, gap: gap.unwrap_or_else(|) state.tasks_in_stack(target).len() }`. Update the doc comment (the B3 end-arm law text at 27-38/50-57 is superseded — the law now reads "every aim is a gap").
- DELETE `multi_move_commands` (lines 84-172) and `slot_order` (lines 27-48) — `slot_order`'s only consumers were the cross-stack end arms (deleted with the append mint) and a view_state doc mention; `append_order` STAYS (the CLI's `--order` default, `crates/taskboard-app/src/commands/tasks.rs:484`).
- Rewrite the pins: `slot_order_gap0_is_first_order_minus_one` and `slot_order_interior_gap_is_the_append` (357-389) DELETE with the function; `move_aim_same_stack_is_a_gap_index_and_cross_stack_is_the_end_arm` (392-439) becomes `move_aim_is_always_a_gap_index_command` (same-stack Some(k)/None/cross-stack Some(k)/None/Some(0) all mint `MoveTasksToGap` with the expected payload); the multi-move tests (443-594) and the two proptests (598-693) DELETE — their law re-homes to the engine pins in 1.4 (the splice proptest's collision-freedom is subsumed by the dense renumber; note the deletion in the test module doc).

## 2. Phase 2 — Undo, journal, strategy surfaces (TDD)

### 2.1 `crates/taskboard-domain/src/undo.rs`

- `record_entry` (line 637): add `| StateCommand::MoveTasksToGap { .. }` to the or-pattern ending `=> journaled_pre_images(app, actions)` at line 763 (the reorder arm's capture — the arm-agnostic pre-image reader gets cross-stack moved rows + renumbered neighbours for free).
- `command_class` (line 1857): add the variant to the `TaskReorder` or-pattern at line 1877 (the inverse synthesis at 3177-3208 needs NO change — one `MoveTask` per touched pre-image row, each guarded by its position watermark; `MoveTask` payloads carry absolute stacks, so the cross-stack restore is already expressible).
- `touched_board` (line 924): add the variant to the task-scoped or-pattern at 941-953 (`task_board(*id)` over the FIRST member is wrong for a multi-stack move — use the TARGET stack's board: a dedicated arm `StateCommand::MoveTasksToGap { stack, .. } => app.stacks.get(stack).map(|s| s.board)`).
- Test pins in `undo/tests.rs` (near the reorder block 1695-1790):
  - `us73_s1_move_tasks_to_gap_undo_restores_the_pre_move_arrangement` (the gate token): cross-stack move of 1 + renumbered neighbours in both stacks → `exec(&StateCommand::Undo)` restores every touched row's (stack, order); a second undo-protected interleaved write refuses typed (the watermark law).
  - `move_tasks_to_gap_redo_replays_the_same_aim` — undo then redo → the post sequence again (determinism).
  - `move_tasks_to_gap_labels_the_head_entry` — the journal entry exists with a label arm (presence, never the phrase).

### 2.2 `crates/taskboard-domain/src/journal.rs`

- `command_label` (line 680, EXHAUSTIVE — compile-driven): add `StateCommand::MoveTasksToGap { .. } => "Move tasks".into(),` next to the reorder arm (line 689). `command_payload` (line 656) needs nothing (no title payload).

### 2.3 `crates/taskboard-domain/src/test_support/messages.rs`

- `state_command_strategy` (line 76): add a `MoveTasksToGap` arm (vec of task ids up to 4, stack id, gap `0..=6`) so the engine-level fold proptests at `command.rs:16260` and `:16326` exercise the new verb's idempotence/convergence invariants for free.

## 3. Phase 3 — UI mint + tests re-point (TDD)

### 3.1 `crates/taskboard-ui-slint/src/view_state.rs`

- Import line 906: `move_aim_command` stays; `multi_move_commands`, `slot_order` drop out of the use list.
- `confirm_move` (4288-4295): the mint call is unchanged text (`move_aim_command(state, task, target, Some(slot))`) — only its RESULT type changed at the domain; update the doc comment (4279-4287: the "cross-stack keeps MoveTask" paragraph dies; the law reads "every aim mints the gap command").
- `confirm_drag_move` (4372-4407): the multi branch (4393-4397) collapses to ONE `FlowOutcome::Command(move_aim_command(state, task, target, gap))`-shaped mint for the SET — specifically: `members` (4388-4392) feed a new domain entry `move_set_aim_command(state, &members, target, gap)` added to `order.rs` next to `move_aim_command` (same clamp + append-gap default, payload = the anchor-ordered `members`); the single branch and multi branch become one call. The in-place guard (4376-4383) and the F8 settle paths are UNTOUCHED.
- Doc comment at 4362-4371 re-written to the unified law.
- Unit pins: `move_flow_confirms_the_aimed_slot_order` (7325+) and the drag pins (~7423) re-point their expected commands to `MoveTasksToGap` (structural equality).

### 3.2 Journey/test re-points (exact list)

- `tests/journeys/focus_restore_and_board_interaction_journeys.rs`:
  - `us2_s2_gap_drop_commits_the_insertion_order` (898): expected command becomes `MoveTasksToGap { tasks: vec![task1], stack: <a>, gap: 0 }`; extend with the cross-stack gap-0 leg + interior cross-stack landing (`board_shape()` assertion) → this is the renamed-evidence host for `us71_s1_cross_stack_interior_gap_drop_lands_at_the_gap` (new fn) and the alias target for `us71_s3`.
  - `us3_s2_compact_segment_drop_moves_the_card` (991): expected `MoveTasksToGap { tasks: vec![task0], stack: fixture.stack_b, gap: 1 }` (the append gap — landing byte-identical; W-17's witness).
  - `us4_s2_selection_drag_moves_all_in_anchor_order` (1174): the two `MoveTask` expectations collapse to ONE `MoveTasksToGap { tasks: vec![task0, task1], stack: fixture.stack_b, gap: 0 }`; `board_shape()` assertion stays.
  - NEW `us71_s1_cross_stack_interior_gap_drop_lands_at_the_gap` (arm, gap-hover (1,1), drop → the command; settle → shape `[c0, t, c1]`).
  - NEW `us72_s2_selection_drop_at_gap_zero_lands_the_block_at_the_top`: seed a 3-task stack A via the fixture helpers, select rows 1+2, arm from row 1, gap-hover (0,0), drop → ONE command, settle → block above the remaining row; the pre-fix code PANICS here (the regression's journey half).
- `tests/journeys/board_move_journeys.rs` (67, 112): the two confirm pins re-point (`matches!` on `MoveTasksToGap`); NEW `us71_s2_keyboard_move_confirms_interior_cross_stack_slot` (walk to a cross-stack interior slot, confirm, assert the command + settled shape).
- `tests/journeys/board_drag_and_timers_journeys.rs` (66, 249): re-point the drained-command matches.
- `src/flow_table_tests.rs` (2233): `matches!` re-point.
- `src/view_component_tests.rs` (1426-1461): the append `MoveTask` pin re-points to `MoveTasksToGap`.
- `tests/support/fake_engine.rs`: DELETE the `TaskReorder` arm (681-683) + `apply_task_reorder` (321-352) — the fake never receives the legacy alias; ADD a `MoveTasksToGap` arm calling a new `apply_move_tasks_to_gap` helper (the resolution mirrored: remaining-minus-members, clamp, splice, dense renumber — `apply_task_reorder`'s shape generalized; no ledger face, matching the reorder's posture).
- `tests/journeys/small_gated_journeys.rs` (1258), `planner_and_flyouts_journeys.rs` (717), `task_editors_and_today_journeys.rs` (1369), `review_walk_journeys.rs` (297, 1376), `core_session_and_menu_journeys.rs` (208): every `StateCommand::MoveTask`/`TaskReorder` literal in these files is re-pointed where the mint path changed (grep-guided; some pin the CLI's `MoveTask` verb and stay).
- `crates/taskboard-state/tests/snapshots.rs` (387) + `proptest.rs` (604): `MoveTask` literals STAY (the CLI verb remains); add one snapshot walk step exercising `MoveTasksToGap` (the engine snapshot stream's new variant coverage).

## 4. Phase 4 — Board scroll polish (`#1365`, ruling 40a)

All changes in `crates/taskboard-ui-slint/ui/compositions/board-layout.slint`, the `!compact-active` leg (lines 310-1100). Line anchors: the `columns-row := Flickable` at 350, the dead-zone viewport layer 359-364, the columns layout 365, the per-column `DropArea` 370, the seek block 388-426.

### 4.1 Structure change (the strip's positioning parent)

Wrap the Flickable in an unnamed `Rectangle` taking the layout slot (the Flickable keeps `width/height: 100%` implicitly; the wrap gives the strip absolute x/y coordinates): `Rectangle { columns-row := Flickable { ... }; <strip> }`. The dead-zone viewport layer and the columns layout stay inside the Flickable; NOTHING else moves. Verify `columns-row.width` semantics are unchanged (the seek reads it at 410).

### 4.2 The seek fix (replace lines 401-426's handler body)

```slint
changed column-seek-nonce => {
    if (self.column-seek-nonce >= 0) {
        // Window-space clip tests (ruling 40a): `left` is content-space;
        // the viewport's left edge in content space is `-content-x`
        // (content-x is <= 0 — the content's position relative to the
        // Flickable, per the builtin's contract). Both arms compute the
        // MINIMAL shift in window space and clamp to the reachable
        // range [view - content-width, 0].
        let left-w = self.absolute-position.x - columns.absolute-position.x
            + columns-row.content-x;
        let view = columns-row.width;
        let min-x = view - columns-row.content-width;
        if (left-w < 0) {
            columns-row.content-x = Math.clamp(
                columns-row.content-x - left-w, min-x, 0);
        } else if (left-w + self.width > view) {
            columns-row.content-x = Math.clamp(
                columns-row.content-x - (left-w + self.width - view),
                min-x, 0);
        }
    }
}
```

The two defects die together: the leftward arm's test now reads a window-space coordinate that CAN be negative (today `left < 0` is dead code — a layout child's content-space x is always ≥ the row's padding), and the rightward arm's shift subtracts the window-space overflow (today it subtracts the content-space overflow, correct only at rest).

### 4.3 The re-clamp (new handlers on the Flickable)

```slint
// The resize re-clamp (ruling 40a): Slint's Flickable clamps content-x
// only during input gestures (ensure_in_bound on drag/wheel/flick);
// geometry changes leave a stale offset — dead space right, unreachable
// columns. Both resize axes clamp the offset back into the reachable
// range; the clamp is idempotent (a converged value re-writes itself).
changed width => {
    columns-row.content-x = Math.clamp(columns-row.content-x,
        columns-row.width - columns-row.content-width, 0);
}
changed content-width => {
    columns-row.content-x = Math.clamp(columns-row.content-x,
        columns-row.width - columns-row.content-width, 0);
}
```

Binding-loop safety: the handlers write `content-x` from `width`/`content-width` — not from `content-x` — so no self-referential dependency edge exists (Slint's changed handlers re-fire only on value changes; the clamp converges in one write).

### 4.4 The horizontal scrollbar (the settings-view r2 D30 idiom's twin, `settings-view.slint:2002-2025`)

Inside the 4.1 wrapper Rectangle, after the Flickable (declared later = hit-tested first, but it is paint-only — no TouchArea — so nothing is stolen):

```slint
if (columns-row.content-width > columns-row.width): Rectangle {
    // ids: columns-scrollbar (the probe's query handle)
    x: Theme.space-2; y: parent.height - Theme.space-2 - self.height;
    width: parent.width - 2 * Theme.space-2;
    height: Theme.space-1;
    background: Theme.surface;
    border-radius: self.height / 2;
    Rectangle {
        width: max(Theme.space-4,
            parent.width * parent.width
                / max(1, columns-row.content-width / 1px));
        background: Theme.border;
        border-radius: parent.height / 2;
        height: 100%;
        x: (parent.width - self.width) * (-columns-row.content-x
            / max(1px, columns-row.content-width - columns-row.width));
    }
}
```

(Slint length arithmetic spelled to compile: keep the divisions length-safe per the settings-view precedent's `max(Theme.focus-ring-width / 4, ...)` guard idiom — exact spelling settled at implementation, structure fixed here.) The strip renders on BOTH desktop and kiosk (R-4) — it is passive paint.

### 4.5 Probe tests (`crates/taskboard-ui-slint/tests/probes/columns_seek_probe_tests.rs`)

The probe slint (`tests/columns_seek_probe.slint`) is UNCHANGED (it mounts the real BoardLayout; element queries reach new ids). Extend the suite:

- `us74_s1_a_landing_left_of_the_viewport_seeks_the_row_right` — 3×500 columns in the 1000px probe window: set `FocusScrollHint.target-a = 2` (nonce+1) — the row seeks right; then target column 0 (nonce+1) — assert the columns layout's window x returns to 0 (the pre-fix code never seeks left: x stays negative — the regression pin).
- `us74_s2_the_seek_is_a_minimal_shift_under_scroll` — after scrolling right, land column 1: assert the analytic minimal offset (structural: `0 <= column-window-x` AND `column-window-x + column-width <= view`, read via element queries) — the pre-fix code over/under-shoots once `content-x != 0`.
- `us75_s1_content_shrink_reclamps_the_offset_no_dead_space` — scroll right (land col 2), then shrink the model to 1 column of 300px: assert the rightmost content edge is inside the viewport (window x of the columns layout ≥ `view − content-width`); the pre-fix code leaves the stale offset.
- `us75_s2_viewport_growth_reclamps_toward_zero` — scroll right, then widen the window past the content: assert window x == 0.
- `us76_s1_the_overflow_regime_paints_the_scrollbar` — overflow fixture: `find_all_by_id_on(window, "BoardLayout::columns-scrollbar")` yields exactly 1; assert the strip carries no TouchArea child (the paint-only guard — structural child-type query).
- `us76_s2_the_fitting_regime_paints_no_scrollbar` — 3×300 fixture: the id query yields 0.
- The existing `a_landing_in_a_clipped_column_seeks_the_row` (74) stays (its bounds remain true); `a_landing_in_the_fitting_regime_rearms_nothing` (105) stays as `us74_s3`'s alias target.

Note: probe tests use the shared driver `advance_probe_clock(0)` turns between writes, exactly as the existing suite does (lines 76-81).

## 5. Phase 5 — Goldens, gates, mutation audit

### 5.1 Golden re-baseline

`TASKBOARD_REGEN_GOLDENS=1 cargo nextest run -E 'test(golden)'` (the regen protocol's designed post-write failure, `golden_visuals.rs:89-96`), then review the PNG diffs, then a clean run. Expected flips (the strip paints in the overflow regime — the fixture overflows at every regular-leg cell per the #1365 evidence comment):
- `board-0.5-1000`, `board-0.5-1500`, `board-1.5-1000`, `board-2.0-1000`, `board-3.0-1000`, `board-3.0-1500`, `board-light-1.0-1000`, `board-drag-indicator-1.0-1000`, `kiosk-board-0.5-1000` (the strip's track + thumb at the row's bottom edge).
- `board-*-600` cells are the COMPACT leg (no columns-row Flickable) — unchanged; `board-empty-*` unchanged. The regen diff is the oracle — any flip OUTSIDE the expected set is a defect to diagnose, not to re-baseline blindly.

### 5.2 Quality gates

```sh
scripts/run-quality-gates.sh   # the full §10 sequence, flock-wrapped
```

### 5.3 Mutation lane + `scripts/mutation-accepted.txt` line-shift audit

Run the domain + ui shards via `scripts/mutants-gate.sh` scoped to the touched files. Every NEW survivor dies by the phase 1-4 pins; anything provably equivalent goes to the dispatcher (never self-accepted). THEN the shift audit — the accepted list is byte-exact (`file:line:col` names; `scripts/mutation-accepted-check.sh` treats a stale line as informational but the same mutant at its NEW line is an unaccepted NEW survivor and fails the shard), so re-anchor in the same PR:

| Accepted entry (file) | Lines at `ae364735` | Shifts? | Why |
|---|---|---|---|
| `crates/taskboard-domain/src/command.rs` | 1152 (×3, `plan_day_rolls`), 2224, 2238, 3491 (`plan_command`) | YES | the `move_tasks_to_gap_plan` helper inserts ~90 lines after line 1019 (below 1152? NO — 1019 < 1152: **1152 shifts by +Δhelper**), and the new match arm inserts ~10 lines after 1675: entries at 2224/2238/3491 shift by `+Δhelper + Δarm`; 1152 shifts by `+Δhelper` only. Measure the exact deltas from the landed diff (`git diff --stat` per hunk) and re-anchor each entry's `line:col` — the column moves too if the mutated expression's line shifts. |
| `crates/taskboard-domain/src/undo.rs` | 343 | no | `journaled_habit_event_images` sits above every insertion. |
| `crates/taskboard-domain/src/undo.rs` | 1384, 1508, 1526 | YES (+1) | the `record_entry` or-pattern arm adds 1 line at ~763. |
| `crates/taskboard-domain/src/undo.rs` | 3658, 3671 (×2), 3818, 3819 (×2) | YES (+2) | +1 at `record_entry` (763) and +2 in `command_class`/`touched_board` region... exact drift = sum of inserted lines below each site: `touched_board`'s dedicated arm (+2 lines), `command_class`'s or-pattern (+1), `record_entry` (+1) — all three sit above 3658. Measure, don't estimate. |
| `crates/taskboard-ui-slint/src/view_state.rs` | 1912 (`switch_plan_pane`) | no | all view_state edits sit at 4200+. |
| `crates/taskboard-ui-slint/src/presentation.rs`, `recur.rs`, `pipeline.rs`, `merge.rs`, `roster.rs`, `appdata.rs` | various | no | untouched files. |

Audit procedure: after each landing phase, run the scoped shard; for every survivor whose FUNCTION matches an accepted entry's function but whose line drifted, re-anchor the line (the reason comment stays); for every survivor with no accepted entry, add the killing test. `scripts/mutation-accepted-check.sh --self-test` stays green (untouched).

### 5.4 Docs/census

- `docs/ux-surface-census.org`: the board `task.move` rows re-point to `MoveTasksToGap` (+ the seek/scrollbar rows per the UX plan's DoD).
- `docs/architecture.org`/`docs/coding_guidelines.org`: no law changes required (the reorder-law family already documented); the `order.rs` module doc IS the law text — updated in 1.5.

## 6. Structural inventory impacts (the checker-relevant facts)

- Slint callbacks: NONE added or removed (the seams stay; `board-gap-dropped` etc. keep their spellings — `seam_inventory.rs` untouched).
- Adapter seams: NONE changed (`seams/drag.rs` bodies only funnel; the interpret table's move arms call the same view-state methods).
- `LocalOpTag`/outbox vocabulary: untouched. SQLite schema: untouched (the journal payload is a JSON blob — additive enum tag only).
- ActionIds: untouched. Keymap: untouched.
- New slint element ids: `columns-scrollbar` (the probe's query handle — no seam, no inventory row).

## 7. Commit plan

One branch, stacked commits per phase (each stands alone: green build + meaningful subject):
1. `feat(domain): the unified MoveTasksToGap command resolves every move aim (ruling 39a)` — phases 1+2 (domain, undo, journal, strategy).
2. `refactor(ui): the move and drag confirms mint MoveTasksToGap; the gap-0 panic site is deleted (ruling 39a)` — phase 3.
3. `fix(ui): the board columns seek reads window space, re-clamps on resize, and paints the overflow scrollbar (ruling 40a)` — phase 4 + 5.1 goldens.
4. `test(domain): the move-geometry pins re-home to the unified resolution` — folded into 1/2 (no separate commit unless the hooks demand the split).

Pre-commit hooks run clippy via the memory gate — never `--no-verify`, never push, no `cargo llvm-cov` (dispatcher-owned).

## 8. Out-of-scope ledger (filed)

- **#1787** — same-stack reorders never enqueue a Deck push op (files boards fine via the flush; Deck boards lose same-stack reorders silently). The unified command preserves today's enqueue asymmetry exactly; the fix decision is that issue's call.
- **#1359** — the centralized ScrollBar widget (the board strip is inline consumer #2; revisit at #3).
- CLI cross-stack `--before/--after` — still refused; file on demand.
