# Habit Board Deleted Suffix — Implementation Plan (Decision 49, #2026)

- **Date:** 2026-12-19
- **Branch:** `fix/habit-board-deleted-suffix`
- **Worktree:** `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-habit-board-deleted-suffix`
- **Issues:** `#2026` (closes it at merge)
- **Ruling:** Decision 49, option a, FINAL (operator 2026-12-19): a habit
  whose current board was DELETED reads "Title (deleted)". Verbatim
  record: the issue comment on #2026 (the rulings-report block itself
  is still on open PR #2037, `docs/decision-26-wave-rulings-47-59` —
  the issue comment is the authoritative statement; Decision 48 on the
  same PR re-confirms Decision 26.1's "current board with its status"
  reading this chunk extends).
- **UX Journey Plan (normative):**
  `.artifacts/plans/2026-12-17-rulings-wave-1-habit-move-dropdown-ux-plan.md`
  — this change is copy inside US-2/S1's already-accepted step row (W-5
  family: "The closed field reads the board title with the archived
  status visible" — Decision 49 widens WHICH statuses compose, not the
  step's shape). The accepted UX plan is not edited mid-flight; the
  gate's inventory needs **no new row** (the gate resolves plan
  nominations → code, so extra code-side tests never trip it, and
  W-5's nomination `us2_s1_archived_current_board_flag` keeps its fn).
- **Worktree HEAD at planning:** `0965f73fb` = `origin/main` tip
  (fetched 2026-12-19).

---

## 1. Scope & Ruling

Exactly the ruled suffix: a deleted TOMBSTONE current board (the #2000
transient — a live habit whose board row is tombstoned, reachable only
in race/undo windows since Decision 46) reads its title plus the
" (deleted)" status suffix in the habit edit form's closed Board field.
The `habit_edit_board_projection_deleted_current_currently_pins_bare_title`
tolerance pin is REPLACED by a pin of the desired semantics (a
currently-pins test never survives its fix — AGENTS §5). Live and
archived postures unchanged; a dead board is still never an open-list
option; the missing/unknown board's empty-label posture unchanged.

## 2. The typed fact — DECIDED: widen to a small enum, through the boundary

`CurrentBoardStatus { Live, Archived, Deleted, Missing }` in
`presentation.rs` REPLACES `current_board_archived: bool` on
`HabitEditBoardProjection`; it crosses to the row as a new slint enum
`HabitBoardCurrentStatus` property replacing the bool property.

Why the enum (the dispatch's "decide in the plan and say why"):

1. **Illegal states the bools cannot rule out.** A paired-bool status
   admits both-true and neither-true shapes; the tri/quad-state fact is
   the canonical enum shape and the house ladder starts there (AGENTS
   §2 type-driven policy — enums-with-data suffice, and this is exactly
   their case).
2. **The precedence is REAL, not hypothetical.** `DeleteBoard`
   tombstones by clone-with-`deleted = true` and leaves `archived`
   untouched (`crates/taskboard-domain/src/command.rs:2350-2356`), so
   an archived-then-deleted board carries both bits — and TODAY's
   flag (`presentation.rs:10421-10422` reads `b.archived` only) composes
   " (archived)" on a DELETED board, contradicting Decision 49. The enum
   puts Deleted-over-Archived precedence in ONE derivation. The second
   bool would leave this bug's shape representable.
3. **Churn is comparable, not larger.** The window property already
   exists (a type swap + one import); the composition stays one row
   statement; the adapter keeps exactly three push sites (a 4-arm match
   helper). Two bools would ADD a property, two setter calls per arm,
   and a second suffix ternary — strictly more surface.

The `Missing` variant (beyond the dispatch's 3-variant sketch) names the
fold's fourth posture — current id absent from state, the empty-label
posture (`habit_edit_board_projection_missing_current_board_renders_empty_label`)
— so the typed fact pins it too, and a suffix can structurally never
attach to an empty label (only `Archived`/`Deleted` compose).

## 3. Verified premises — re-located on this worktree's HEAD

| Claim | Anchor (verified this session) |
|---|---|
| The fold + flag | `crates/taskboard-ui-slint/src/presentation.rs:10375-10430`; the flag derivation `:10420-10422` |
| The projection struct + bool field | `presentation.rs:10330-10368` (field `:10358`, doc `:10349-10357` names the deleted copy "unruled" — that question IS Decision 49, doc rewritten) |
| The row composition | `crates/taskboard-ui-slint/ui/views/task-view.slint:1033-1034` (the one-line ternary); property decl `:312`, block doc `:1016-1020` |
| Window property + forward | `ui/app-window.slint:475` (decl), `:1075` (forward), import block `:53` |
| Adapter push/reset (3 sites) | `crates/taskboard-ui-slint/src/adapter/refresh.rs:1320` (reset false), `:1373` (read-only arm), `:1396` (picker arm); the fold calls `:1345-1346`, `:1360-1361` |
| The currently-pins test | `presentation.rs:14507-14523` — the module's LAST test (replaced in place: no new lines above the module) |
| Flag asserts to migrate (names unchanged) | `presentation.rs:14448` (`us1_s1_hides_picker_when_no_alternative_exists`), `:14466` (`us2_s1_archived_current_board_flag`), `:14482` (`us2_s2_live_current_board_no_flag`), `:14502` (`habit_edit_board_projection_staged_live_pick_clears_the_archived_flag`) |
| Journey flips | `tests/journeys/habit_board_reassign_journeys.rs:502`, `:518` (`us1_s3_pick_stages_the_draft`) — the only test-file references to the property (grep verified) |
| Dead board never offered (stays green untouched) | `presentation.rs::habit_edit_board_projection_lists_live_boards_only` (`:14248`, seeds a deleted row) + `::us1_s2_open_list_active_boards_only` (`:14412`) |
| Tombstone keeps `archived` | `crates/taskboard-domain/src/command.rs:2350-2356` |
| Kiosk | `adapter/interpret.rs` `UiEffect::HabitEdit` no-op — the editor is unmountable; no kiosk divergence |
| Mutation pins | 77 `presentation.rs` entries, highest line **9779** (`grep -oE … | sort -n | tail -1`); every edit sits at ≥ 10322 — **no pin shifts** (re-verified after the final commit) |
| Goldens | none captures the editor form (`tests/goldens/` holds only habit-history/today habit surfaces) — no golden change, `manifest.toml` untouched |
| Census | the Decision-26.1 prose block `docs/ux-surface-census.org:831-847` and the `habit.board_edit` capability row `:634`; "bare title" appears NOWHERE in `docs/` (grep), but `:832`'s "a deleted or unknown current board renders an EMPTY label" is stale on the deleted leg since #2000 (the tombstone keeps its title; only the unknown id renders empty) — corrected inside the same amendment |

## 4. Tasks — commits in order

1. **`docs(plan)`** — this file, before any code.
2. **`feat(ui-slint): the habit edit board row composes the deleted status from a typed CurrentBoardStatus (Decision 49, #2026)`** — ONE atomic commit (the widening crosses fold → adapter → slint → journeys; the property type swap compiles only whole):
   - `presentation.rs`: `pub enum CurrentBoardStatus { Live, Archived, Deleted, Missing }` (Debug/Clone/Copy/PartialEq/Eq), placed right before `HabitEditBoardProjection`'s doc block (≥ 10322 — no pin moves); field `current_board_status` replaces the bool; the derivation: a staged-live pick displayed → `Live` (the suffix never attaches to a staged board's title — preserved); else the current row: absent → `Missing`, `deleted → Deleted` (precedence), `archived → Archived`, else `Live`. Struct/fold doc comments rewritten (the "deleted suffix copy is unruled" sentence yields to Decision 49; `current_board_archived` mentions in `picker_offered`'s neighbourhood checked and updated).
   - `task-view.slint`: `export enum HabitBoardCurrentStatus { live, archived, deleted, missing }`; `in property <HabitBoardCurrentStatus> habit-board-current-status` replaces the bool; the composition becomes
     `field-text: root.habit-board-label + (root.habit-board-current-status == HabitBoardCurrentStatus.archived ? " (archived)" : "") + (root.habit-board-current-status == HabitBoardCurrentStatus.deleted ? " (deleted)" : "");` (one statement, the established enum-equality pattern `app-window.slint:2782`); block doc `:1016-1020` updated.
   - `app-window.slint`: import the enum at `:53`; `in-out property <HabitBoardCurrentStatus> habit-board-current-status: HabitBoardCurrentStatus.live;` replaces the bool (`:475`); forward `:1075`.
   - `refresh.rs`: a private `habit_board_current_status` mapping fn (4 arms) + the three sites set the new property (reset → `Live`; both push arms → the projection's value verbatim).
   - Tests (fold module): the four migrated asserts flip to `CurrentBoardStatus` equality (names unchanged); the currently-pins test REPLACED by `us2_s1_deleted_current_board_status` (tombstone posture: label stays the title as DATA, `current_board_status == Deleted`, picker offered, no selection) and the new `us2_s1_deleted_status_precedence_over_archived` (archived+deleted tombstone → `Deleted`, never `Archived`); `habit_edit_board_projection_missing_current_board_renders_empty_label` gains the `Missing` status assert (the typed half of the same single posture). No text assertions: the copy is presentation formatting, the fact is the enum.
   - Journey: `us1_s3_pick_stages_the_draft`'s two asserts read the typed getter `== HabitBoardCurrentStatus::Archived` / `!= …::Archived` (staged-pick drop) — `journeys_support.rs`/`tests/support/` untouched (no shared helper changes).
   - TDD red/green: the swap lands in-tree FIRST with the derivation staged WITHOUT the deleted arm (exactly today's semantics) — the two new tests run BEHAVIORALLY RED (`scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint habit_edit_board_projection_tests` → 2 failed), then the deleted arm turns them green (same command, 0 failed). The red is demonstrated uncommitted; the commit carries the green final state only.
   - `python3 scripts/check_slint_tokens.py` stays clean (no colours/fonts/px — text and enum comparisons only).
3. **`docs(census): the habit edit Board row block gains the deleted status (Decision 49, #2026)`** — `docs/ux-surface-census.org`: the prose block `:831-847` amended (the deleted tombstone names itself with the typed status composing " (deleted)"; Deleted-over-Archived precedence; the unknown-id empty label unchanged; the stale empty-label claim corrected with cause) and the capability row `:634` gains an `AMENDED 2026-12-19 (Decision 49, #2026)` phrase in the census's established style.

## 5. Named tests (exact)

| Test | Home | Status |
|---|---|---|
| `us2_s1_deleted_current_board_status` | `presentation.rs` fold module | NEW (replaces `habit_edit_board_projection_deleted_current_currently_pins_bare_title`, which is DELETED — a currently-pins test never survives) |
| `us2_s1_deleted_status_precedence_over_archived` | same | NEW |
| `us1_s1_hides_picker_when_no_alternative_exists`, `us2_s1_archived_current_board_flag`, `us2_s2_live_current_board_no_flag`, `habit_edit_board_projection_staged_live_pick_clears_the_archived_flag`, `habit_edit_board_projection_missing_current_board_renders_empty_label` | same | MIGRATED (assert flip only, names unchanged, greens preserved) |
| `us1_s3_pick_stages_the_draft` | `tests/journeys/habit_board_reassign_journeys.rs` | MIGRATED (two getter asserts → enum equality) |

Red→green: the two NEW tests are the behavioral reds (shown failing against the archived-only derivation); everything else must stay green at every step.

## 6. Goldens

None re-baselined — no committed golden captures the habit EDIT form
(verified `tests/goldens/`; the previous chunk's §6 ledger stands). No
PNG, manifest, or `.geometry.toml` change.

## 7. Mutation pins

NOT edited (the dispatcher renumbers if ever needed). Analysis: all 77
`presentation.rs` entries sit at lines ≤ 9779 (verified by sort); the
earliest edit is the enum placement at ~10322 and every other edit
(struct, fold, tests ≥ 14229, other files carry no pins) sits below
nothing — **no pin shifts**. Re-verified by content after the final
commit (`grep -oE` + line-count diff against origin/main's pin lines).

## 8. Render evidence (merge-hold support)

After the code lands, a TEMPORARY uncommitted test (deleted before
handoff, never committed) drives the journey harness's real-window
snapshot path (`driver.snapshot()` → `golden_compare::encode_png`) with
the frozen clock (`UiSettings.clock = fixture::PINNED_NOW`), writing
`/var/tmp/habit-board-deleted-suffix-review/`:

- cell 1: deleted-tombstone current board (the ruled posture —
  "Title (deleted)"), dark 1.0;
- cell 2: archived twin ("Title (archived)"), dark 1.0;
- cell 3: live twin (bare title), dark 1.0;
- cells 4-6: the same three postures, light 1.0;
- 0.5-scale optional cells if cheap (the dispatch marks them optional);
- `README.txt` lists the cells and states the kiosk non-cell (editor
  unmountable).

No committed golden shows the editor form, so no golden changes.

## 9. Gates

Every cargo invocation via `scripts/memory-gate.sh`; the FULL suite only
as `scripts/run-quality-gates.sh cargo nextest run --workspace`; before
each commit `scripts/memory-gate.sh cargo fmt --all` (never
`--no-verify`); handoff block: fmt check, clippy `-D warnings`, full
nextest, `cargo test --doc --workspace`, `cargo deny check`,
`python3 scripts/check_slint_tokens.py`, and
`scripts/ux-coverage.sh .artifacts/plans/2026-12-17-rulings-wave-1-habit-move-dropdown-ux-plan.md --gate --root .` (exit 0).

## 10. Explicit non-goals

- The create-habit picker, the offer rule, the staged-pick death law,
  the adapter self-heal: untouched.
- The missing/unknown empty-label posture: unchanged (`Missing` names
  it; composes no suffix).
- No CLI, no tokens, no seam inventory, no `mutation-accepted.txt`, no
  committed golden, no UX-plan edit.
