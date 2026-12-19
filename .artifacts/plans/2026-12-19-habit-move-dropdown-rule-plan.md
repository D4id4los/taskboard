# Habit Move Dropdown Rule — Implementation Plan (Decision 26.1, #1968)

- **Date:** 2026-12-19
- **Branch:** `feat/habit-move-dropdown-rule`
- **Worktree:** `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-feat-habit-move-dropdown-rule`
- **Issues:** `#1968` (Decision 26.1 — closes it)
- **UX Journey Plan (normative):**
  `.artifacts/plans/2026-12-17-rulings-wave-1-habit-move-dropdown-ux-plan.md`
  (US-1, US-2; W-1–W-7 as tabled in §6 there — the IDs are W-1, W-2
  twice, W-3, W-5, W-6, W-7; R-1, R-2).
- **Dispatch origin:** chunk 6 of
  `.artifacts/plans/2026-12-17-rulings-wave-1-dispatch-plan.md` §7,
  run COMPRESSED per `docs/agent_dispatch.org` §7 — this session is
  planner and implementer in one; this plan commits first, then the
  code tasks, then the gates.

---

## 1. Scope & Ruling

Implement exactly the recorded ruling (verbatim origin: comment on
issue #1968, 2026-12-16; restated identically in the Decision 26 row of
`.artifacts/reports/2026-12-16-design-batch-needs-design-rulings-report.md`
and dispatch plan §7):

> **Option B (amend the offer rule), restated as ONE rule with no
> extra exception:** show the board dropdown when at least one ACTIVE
> board exists that the habit is not in. Caveat: in its unactivated
> state the dropdown shows the CURRENT board including its status
> (e.g. "Home renos (archived)") so the system state is clear; when
> opened, it lists ONLY the active boards as options.

Scope = the ruling + the sheet's option-B drawing
(`2026-12-16-design-batch-needs-design-mockups.html` §6.1/§6.2: an
enabled field with the dropdown chevron where today a disabled
read-only field renders). **Sheet-vs-prose disagreement, noted not
silently resolved:** the sheet's 6.1 option-B specimen draws the closed
field naming the live TARGET ("Inbox ▾"); the recorded ruling text (the
issue comment, the Decision 26 row, dispatch §7, and the ACCEPTED UX
journey plan's US-2) all spell the closed field naming the CURRENT
board with its status. The ruling is the operator's own later restatement
("restated as ONE rule") and is implemented; the sheet cell is a
pre-ruling approximation.

## 2. Verified Premises — re-located on this worktree's HEAD

Worktree HEAD `52efe58de` = `origin/main` tip (fetched 2026-12-19). The
dispatch plan's line anchors predate #2000 (PR #2016, the board-delete
habit cascade), which moved everything by +38 lines; every anchor below
was re-opened on this HEAD.

| Claim | Current anchor (verified this session) |
|---|---|
| The old offer rule | `crates/taskboard-ui-slint/src/presentation.rs:10171` — `let picker_offered = options.len() > 1;` |
| Options are live boards only | `presentation.rs:10142-10150` — the fold maps `taskboard_domain::order::live_boards(state)`; `crates/taskboard-domain/src/order.rs:134-140` filters `!deleted && !archived` over the boards `BTreeMap` (canonical order) |
| Closed label is the bare title | `presentation.rs:10165-10170` — staged-and-live title, else the current board's title from full state, else `""` |
| The staged-pick death law (unchanged) | `presentation.rs:10151-10161` selection resolution + the adapter's self-heal `crates/taskboard-ui-slint/src/adapter/refresh.rs:1344-1359` |
| The push/reset arms | `refresh.rs::push_habit_edit_board` (1331-1392), `refresh.rs::reset_habit_edit_board` (1310-1320) |
| The ONE anatomy row | `crates/taskboard-ui-slint/ui/views/task-view.slint:1012-1031` — caption + shared `Dropdown`, `field-enabled: picker-mounted`, `row-activated → habit-edit-board-picked` |
| Properties and forwarding | `ui/app-window.slint:465-470` (property block), `:1070` (TaskView forward) |
| The seam (unchanged) | callback `habit-edit-board-picked` at `task-view.slint:309`; inventory entry `crates/taskboard-ui-slint/tests/inventory/seam_inventory.rs:402` |
| Existing pins that must stay green | `presentation.rs::habit_edit_board_projection_lists_live_boards_only` (13995), `::..._selects_the_staged_pick` (14025), `::..._selects_the_live_current_board` (14042), `::..._labels_archived_current_without_selection` (14060), `::..._single_board_never_offers_the_picker` (14082), `::..._missing_current_board_renders_empty_label` (14098), `::..._stale_staged_pick_renders_unselected` (14115) |
| Existing journeys that must stay green | `crates/taskboard-ui-slint/tests/journeys/habit_board_reassign_journeys.rs` — all eight (`us1_s1`…`us4_s2`, incl. the `us3_s1` single-board read-only pin at :342 and `us3_s2` archived-current at :379) |
| #2000 cascade (context (a)) | `crates/taskboard-domain/src/command.rs:2402-2421` — `DeleteBoard` tombstones the board's live habits in the same command; the tombstoned board row STAYS in `state.boards` with `deleted = true` (:2350-2356), so the fold's label lookup still names it |
| Kiosk posture | `crates/taskboard-ui-slint/src/adapter/interpret.rs:755` — `UiEffect::HabitEdit` is a no-op on kiosk: the editor is structurally unmountable, the row's `!self.kiosk` AND (`refresh.rs:1360`) is the second guard |

## 3. The Exact Rule — every state

The fold `habit_edit_board_projection(state, current, staged)` with
`options` = live boards in canonical order:

1. **Offer (W-2 fold row):** `picker_offered = options.iter().any(|opt| opt.board != current)`.
   "At least one ACTIVE board the habit is not in", verbatim.
   - current live, n live boards ≥ 2 → offered (the old law's behavior preserved — exactly one option equals `current`);
   - current live, sole live board → NOT offered (R-1; the old law's behavior preserved);
   - current archived/deleted/missing, n live ≥ 1 → offered (the rescue arm — the ruled change; n = 1 included);
   - zero live boards → not offered (nothing to move to).
2. **Closed field per current-board status (W-5/W-6 rows):**

   | Current board | Field shows | `current_board_archived` flag |
   |---|---|---|
   | live | bare title; that row selected | `false` |
   | archived (row in state) | bare title **data** + the row composes `" (archived)"` from the flag | `true` |
   | deleted (tombstone row in state, habit live — transient per #2000) | bare title, NO suffix (archived-only flag scope) | `false` — numbered operator question Q1 |
   | missing/unknown (id absent from state) | `""` — the existing empty-label posture, no suffix | `false` |
   | a live staged pick is displayed (any of the above) | staged title; suffix never attaches to a live staged board | `false` |
   | a staged pick died since staging | selects nothing; the field re-derives to the current board's row above | per that row |

   The flag's composition: `!(staged live pick displayed) && current row present && row.archived`.
   "Staged live pick displayed" ⟺ `staged.is_some() && selected.is_some()` (the fold's
   staged-first selection already resolves a dead pick to `None`).
3. **Open list (W-3 row, R-2):** unchanged — exactly the live boards, canonical `live_boards`
   order; the current archived board is never an option. Re-pinned in the rescue shape.
4. **Keyboard:** no new law. The field is the shared `Dropdown`: when
   `field-enabled` (picker mounted) it inherits the widget's existing
   keyboard behavior (open/arrows/enter/escape per
   `docs/widget_interactions.org` §"Flyouts, dropdowns, menus"); when
   read-only (R-1, or zero live boards) it stays inert as today.
5. **Kiosk:** no divergence — the editor is structurally unmountable
   (`interpret.rs:755`); the `!self.kiosk` AND in the mount bit is kept.
   No kiosk render cell (the render README records this).

## 4. Tasks — self-standing commits in compile order

1. **`docs(plan)`** — this file. Committed before any code.
2. **`feat(ui-slint): the habit edit board fold offers a single live alternative and flags the archived current`**
   - `presentation.rs`: new `pub current_board_archived: bool` on
     `HabitEditBoardProjection`; the offer predicate (§3.1); the flag
     computation (§3.2); doc updates (`picker_offered`'s doc states the
     ruled rule; the new field's doc states the composition contract).
   - TDD: the five new fold tests land FIRST and are shown red
     (behavioral reds: `us1_s1_picker_offered_for_single_live_alternative`
     and `us2_s1_archived_current_board_flag` and `us1_s2_open_list_active_boards_only`
     fail against the old rule/absent flag; `us1_s1_hides_picker_when_no_alternative_exists`
     and `us2_s2_live_current_board_no_flag` are green pre-change —
     they pin the PRESERVED half), then the fold change turns them
     green. Supporting pins in the same commit:
     `habit_edit_board_projection_staged_live_pick_clears_the_archived_flag`
     (the suffix never attaches to a staged live board) and
     `habit_edit_board_projection_deleted_current_currently_pins_bare_title`
     (Q1's tolerance, named per AGENTS §5's currently-pins law).
   - Compiles and tests green alone (pure fold + unit tests).
3. **`feat(ui-slint): the habit edit board row composes the archived status suffix and offers the rescue move`**
   - `ui/app-window.slint`: `in-out property <bool> habit-board-current-archived: false;`
     + TaskView forward.
   - `ui/views/task-view.slint`: `in property <bool> habit-board-current-archived;`
     and the row composition `field-text: root.habit-board-label + (root.habit-board-current-archived ? " (archived)" : "");`
   - `adapter/refresh.rs`: push the flag verbatim in both arms of
     `push_habit_edit_board`; reset it `false` in `reset_habit_edit_board`.
   - `tests/journeys/habit_board_reassign_journeys.rs`: the two plan-nominated
     journey tests (fixture = `two_board_with_habit` + `with_board_archived`
     on the habit's board A — one archived current + exactly one live
     alternative; the `us52_s3` replace channel opens the editor over the
     live state first, since an archived board's habits render nowhere).
   - Red: compile-level red (the property/getter does not exist before
     this commit's code — the behavioral red for the offer rule was
     demonstrated at the fold level in task 2); green after.
   - `scripts/check_slint_tokens.py` must stay clean (no token changes).

## 5. Named tests (the ux-coverage nominations, exact)

| Plan row | Test (exact fn name) | Home |
|---|---|---|
| W-2 fold (US-1/S1) | `us1_s1_picker_offered_for_single_live_alternative` | `presentation.rs` `habit_edit_board_projection_tests` |
| W-3 (US-1/S2, R-2) | `us1_s2_open_list_active_boards_only` | same |
| W-7 (US-1/S1 escape, R-1) | `us1_s1_hides_picker_when_no_alternative_exists` | same |
| W-5 (US-2/S1) | `us2_s1_archived_current_board_flag` | same |
| W-6 (US-2/S2) | `us2_s2_live_current_board_no_flag` | same |
| W-1 (US-1/S3) | `us1_s3_pick_stages_the_draft` | `tests/journeys/habit_board_reassign_journeys.rs` |
| W-2 journey (US-1/S4) | `us1_s4_save_re_homes_via_update_habit` | same |

Note: the UX plan's §8 prose names one combined test
`us1_s3_pick_stages_the_draft_and_us1_s4_save_re_homes_via_update_habit`;
§6 — the parsed table the gate resolves — nominates the two separate
names, and the gate's `fn <name>(_|\()` boundary match cannot credit a
`us1_s4…` nomination from inside a `us1_s3_…_and_us1_s4_…` fn (no `fn `
immediately precedes the inner token). Two separate tests it is; the
split also matches "one behavior, one test" (S3 = staging is
display-only, S4 = save routes the command). §8's prose staleness is
reported, not patched (the accepted plan is not edited mid-flight).

No text assertions anywhere: the flag and offer bits are typed bools,
options contents are id vectors, save outcomes are
`StateCommand::UpdateHabit` legs, staging is the index getter + empty
drain. Label asserts follow the module's existing label-as-data pattern
(the fixture board's own title field), which the plan blesses
("the label equals the board title … asserted structurally").

## 6. Goldens

None re-baselined — verified `crates/taskboard-ui-slint/tests/goldens/`
holds `habit-history-1.0-1000.png`, `today-habits-1.0-1000.png`,
`today-habits-kiosk-0.5-1000.png` (habit-adjacent) and none captures
the habit EDIT form (a transient state; also the mockups report's
ledger: "Q-1968 — none: transient states no committed golden
captures"). No PNG is added or removed, so `tests/goldens/manifest.toml`
and the `the_manifest_bijects_with_the_golden_corpus` test are
untouched. No `.geometry.toml` sidecar work (no #1879 atlas remount
cell renders this surface). The #1879 atlas cells are not affected:
this chunk touches no committed-golden surface.

## 7. Inventory rows

- Callback `habit-edit-board-picked`: unchanged, already in
  `seam_inventory.rs:402` — no inventory edit.
- The new `habit-board-current-archived` property is a display
  property, not a callback — no seam inventory row (the inventory
  tracks callbacks; the #760 cross-check greps callbacks only).
- `scripts/mutation-accepted.txt`: NOT edited. Shift analysis: all 79
  `presentation.rs` pin coordinates sit at lines ≤ 9556
  (`grep -oE 'presentation.rs:[0-9]+' … | sort -t: -k2 -n | tail -1`
  → 9556), strictly above the earliest edited line (10099); both code
  commits' insertions (fold ~10099-10178, tests appended inside the
  13976-14134 module, journeys/tests/support files) therefore shift no
  pin. `view_state.rs` (pinned at :1952) is not touched; `refresh.rs`
  and the `.slint` files carry no pins (mutation runs Rust lib crates;
  slint is not mutated). Re-verified after the final commit.

## 8. Explicit non-goals

- The create-habit picker's `options.len() > 1` law: untouched
  (`push_habit_create_board` / `target_board_options` are not edited —
  the diff touches only the edit-row fold + row + tests).
- The staged-pick death law: untouched (selection resolution and the
  adapter self-heal keep their shape; pinned still green).
- The empty-label posture for a missing current board: unchanged.
- No CLI work (`habits update --board` already exists).
- No token changes; no new callbacks; no seam inventory edit;
  `scripts/mutation-accepted.txt` untouched; no committed golden.
- No R-1 relaxation: a habit on the sole active board keeps the
  read-only row (existing `us3_s1` journey stays exact).

## 9. Render evidence (merge-hold support)

After the code lands: real-window renders through the journey harness
snapshot path (`driver.snapshot()` → `golden_compare::encode_png`), via
a temporary throwaway test file run once and removed (never committed;
the dispatcher mints the fresh merge-hold render per dispatch §7 —
these cells are the implementer's evidence):

- dir `/var/tmp/habit-move-dropdown-rule-review/` + `README.txt` cell list;
- states × palettes (dark, light) × scales (1.0, 0.5), frozen clock:
  1. closed field, current board live, two live boards (pre-existing posture twin);
  2. closed field, current board archived, one live alternative (the ruled rescue posture — the suffix visible);
  3. closed field, current board deleted-tombstoned, habit live (Q1's cell — bare title);
  4. closed field, current board missing (empty-label posture);
  5. dropdown open on the rescue posture (only the live board lists — R-2);
  6. no-affordance: habit on the sole active board (read-only, no chevron);
  7. kiosk: not applicable (editor unmountable, §3.5) — recorded in the README.

## 10. Gates

`scripts/memory-gate.sh cargo fmt --all` before each commit; then the
full block: fmt check, clippy `-D warnings`, the FULL suite only as
`scripts/run-quality-gates.sh cargo nextest run --workspace`,
doc tests, `cargo deny check`, `python3 scripts/check_slint_tokens.py`,
and `scripts/ux-coverage.sh <the ux plan> --gate --root .` exit 0 with
the six step rows + two citations FOUND.
