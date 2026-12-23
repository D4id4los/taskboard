# Plan — Tab walks into the staged track-entry calendar (#2277)

- **Issue**: #2277 (`Closes #2277` on the PR; the `backlog:` prefix drops at
  close — the chunk fixes it).
- **Branch**: `fix/track-entry-calendar-keyboard-walk-2026-12-23` (cut from
  `origin/main` at `49a9a77b8`; fetched and rebased 2026-12-23).
- **Date**: 2026-12-23
- **Stage**: 1 planner. This document is the deliverable; this stage changed
  no code.
- **Ruling**: operator decision 21 (2026-12-23, 11:24 CET, issue comment
  7988931671), **option 1** — "Tab walks into the staged track-entry
  calendar, as the due and scheduled date editors do." Recorded consequences
  that travel with the ruling: this issue's own chunk makes the walk land on
  the calendar; #2252's plan of record "applies as written once that walk
  exists"; both pull requests are **HELD for the operator's keyboard review**.

## 1 Scope

With the time-entries overlay open, the entry form open and the calendar
grid staged (the Calendar toggle's posture: overlay + form + the
`EntryDatePicker` child all armed), one raw Tab today tears down every flow
level — the child, the form and the overlay — and the walk never lands the
painted grid. This chunk makes the masked control walk land the staged
calendar instead, the ruled editor-face behaviour (decision 21), so the
grid becomes keyboard-reachable and #2252's date-picker context chunk can
apply as written.

Merge class: **keyboard-interaction → the PR is HELD for the operator's
keyboard review** (AGENT-RULES UI-crate specifics); every key claim in §2.6
is backed by a named test (§5). The diff is **three Rust regions and zero
`.slint` bytes** — no new element, no new seam, no preset row, no golden.

Not in scope (§10): the context arming and the preset keys on the focused
track grid (#2252 — this chunk's walk is what makes that chunk live), the
toggle-open focus hand-over (#2253), the form face's walk extent (#1852 —
which owns the Tab-exit question), the Escape ladder's grammar (today's
ruled D-TS2 letter, unchanged), any `.slint` byte, any visual change.

## 2 Verified premises

All line numbers are on `origin/main` at `49a9a77b8` in THIS lane's worktree
(read 2026-12-23). The issue's own anchors, measured at `64d98097b`, are
re-anchored here; the mechanism reproduces by reading on today's `main`.

### 2.1 The mechanism, re-anchored (the issue's anchors re-measured)

| Issue anchor (at `64d98097b`) | Today (`49a9a77b8`) | What it is |
|---|---|---|
| `interpret.rs:1374-1391` | `crates/taskboard-ui-slint/src/adapter/interpret.rs:1376-1396` | The mask's-own-walk row: `Flow::Palette | Capture | FocusMode | TrackEntries | TrackEntryForm | EditRecur | Labels | BoardColorPick` × `UiEffect::ControlNext | ControlPrev` → `Vec::new()` (kept). **`Flow::EntryDatePicker` is absent** — the gap the issue names. |
| — | `interpret.rs:1397-1408` | The wildcard arm: every pair the kept arms don't own goes through `resolve_conflict`. |
| `interpret.rs:2413` (resolver cell) | `interpret.rs:2539-2587` (the `resolve` matrix; the Nav cell at `:2560-2568`) | `(FlowKind::None, C::Nav)` → `R::SettleThenRun`. |
| — | `interpret.rs:2368-2439` | `flow_kind`: `Flow::EntryDatePicker` is in the child-levels group (`:2403-2409`) → `FlowKind::None` (`:2423`). |
| — | `interpret.rs:2488-2520` | `Resolve::SettleThenRun`: `self.settle_flow(window, state)` then the bounded re-run `self.interpret(window, effect)`. |
| — | `src/adapter/walk.rs:24-73` | **The adapter-side `settle_flow` is the fold funnel** — its own doc: "the resolver's CancelOnly/SettleThenRun/Replace cells (FOREIGN) — so the pure side applies the innermost-first fold (`ViewState::settle_foreign`)"; the call at `walk.rs:65`. The "at most one flow level live" degeneration note (`walk.rs:37-38`) is the stale premise the track child falsifies — the staged posture holds THREE flow levels. |
| — | `src/view_state.rs:4606-4628` | `settle_foreign`: the innermost-first `while` fold, each level by `settle_by_rule`. |
| — | `view_state.rs:4717-4722` | The fold's first level: `Flow::EntryDatePicker` → `end_top_flow_with(state, Cancelled)` (`view_state.rs:4130-4141` — the child truncates, the parent survives). |
| — | `view_state.rs:4694` → `:3732-3735` | The fold's second level: `Flow::TrackEntryForm` → `close_track_entries()` → `write_flow(Flow::None)` (`:1084-1099` ends the top level). Third level: `Flow::TrackEntries` → the same. **The overlay stack is gone after one Tab.** |

So the measured #2252 stage-2 finding (issue comment 7975881577) and the
issue body reproduce on today's `main` by reading: the pair falls to the
resolver's `(None, Nav)` cell, the foreign settle folds every level, and the
post-tail walk step (`interpret.rs:1440-1447` — `control_walk_step` →
`mask_armed` → `step_mask_walk`/`dispatch_traversal`) runs against a dead
posture.

### 2.2 The full walk as it is today (the staged-calendar posture)

State: overlay + form + calendar staged, top flow `EntryDatePicker`; the
visible keymap chain is `[TrackEntries]` alone (the chain walk
`src/keyscope.rs:301-326` stops at `TrackEntryForm`'s declared head
`[TrackEntries, ViInsert, Global]` — `src/surfaces.rs:512-516`, the child
declares nothing; `visible_chain` truncates at the first masking context —
`src/keymap/mod.rs:72-84`; `TRACK_ENTRIES_ROWS` binds exactly
`TaskTrackEntryDismiss ← Escape`, `NavNextControl ← Tab`,
`NavPrevControl ← Shift+Tab`, `src/keymap/presets.rs:369-385`). The stroke
resolves the same wherever focus sits inside the overlay — the chain is
flow-declared, not focus-declared; Tab is not a printable, so the text
monopoly never claims it.

| Stroke | Today | After this chunk |
|---|---|---|
| **Tab** (from a form field — insert engaged — or the form face) | `NavNextControl` → `UiEffect::ControlNext` → the kept row does not cover `EntryDatePicker` → `resolve_conflict` → `SettleThenRun` → the fold: child `Cancelled`, form closed, overlay dismissed. The re-run's tail fires the native traversal against the dead posture. **Everything closes in one stroke.** | The kept row covers the child → the walk tail (`interpret.rs:1440-1447`) sees `mask_armed` true (§2.3's clause) → `step_mask_walk` → `mask_walk_next(extent=1, cursor=0, false)` = 0 (`keyscope.rs:675-683`, the degenerate law) → `dispatch_mask_focus(0)` → the grid's consumption edge (`ui/compositions/date-picker.slint:176-190`: `armed && walk-live && focus-index == mask-stop`) grabs `grid-scope` — **the walk lands the calendar**; the form, the overlay and the typed buffer all survive; nothing dispatches. |
| **Tab** (from the focused calendar, post-landing) | unreachable today (the grid never holds focus) | kept → the clamp → `mask_walk_next(1, 0, false)` = 0 → re-lands stop 0. The walk cannot leak; **no Tab-exit exists on this face** (the form face keeps the degenerate extent 1 — `ui/app-window.slint:1646-1648`/`:1809-1811`; the exit is #1852's extent re-arm). |
| **Shift+Tab** (any posture at the staged calendar) | the ControlPrev twin of the Tab row — the same fold, everything closes | the twin kept cell → the clamp backwards → `mask_walk_next(1, 0, true)` = 0 — lands/re-lands the grid (the degenerate extent's backwards stop is also 0). |
| **Escape** (mode Insert — a typed field) | the D-TS2 ladder's first rung (`interpret.rs:633-639`): `SetMode(Normal)` — the field disengages, nothing closes | unchanged (this chunk touches no Escape path) |
| **Escape** (mode Normal) | the ladder's level-aware rungs (`interpret.rs:640-648`): `cancel_top_child` (`view_state.rs:4230-4238`) ends exactly the top child — the grid alone (the form stays); again the form (the list stays); again `close_track_entries` (the overlay). **One rung per stroke, never the fold.** | unchanged — and now reachable FROM the landed grid: Escape with the calendar focused steps the same ladder (the grid closes alone, the form and the overlay stay). This is the ruling's "Escape steps back" (decision 21's option-1 description), and it is today's landed D-TS2 letter — no new code, pinned by R5 (§5). |
| **Arrows / Return on the focused calendar** | unreachable today | **dead** after this chunk (the visible chain still lacks the `DatePicker` context; the grid FocusScope has no `Key.*` handlers — `date-picker.slint:69-75`). They gain their rows in #2252, not here. |
| **Day click / month buttons / dead-band press** | unchanged (pointer paths; `tracking.rs:240-320`) | unchanged |

The mask facts at the staged posture (`ui/mask-walk-facts.slint`; the host
pushes `ui/app-window.slint:1705-1716` detail face, `:1869-1873` modal twin):
`extent = 1`, `cursor = 0` (the form face's degenerate push — the form opened
last flipped the host's `walk-stops` to 1). The grid's own init arm stays
silent (`date-picker.slint:158-175` — `walk-live` was false at the child's
instantiation, #2074's closed-panel law), so the HOST's extent (1) stands and
the grid IS stop 0 (`mask-stop` defaults 0, `date-picker.slint:83`). Stop 0
has exactly one live consumer at this posture: the form surface is mounted,
so the list rows and the add affordance (whose edges grab at
`focus-index == row-index`/`rows.length`, `ui/compositions/track-entries.slint:444-560`)
are unmounted, and the panel-scope's unaddressed-landing guard
(`track-entries.slint:214-221`) only grabs OUT of range. `focus-index == 0`
addresses the grid alone.

### 2.3 The second gap the issue did not name: the mask is not armed at this posture

The walk tail clamps only when `mask_armed(window)` is true
(`interpret.rs:1441`). `mask_armed` (`src/adapter/sync.rs:2100-2135`) reads
`open_focus_site` and matches its `FocusSeam` against the clamp host census
— which deliberately EXCLUDES `FocusSeam::ReviewWalk` ("the review walk owns
its key grammars outright — its row walks are not the control walk").
`open_focus_site` (`sync.rs:1993-2007`) maps **any** child-bearing chain —
`ReviewWalk | WalkFilePick | WalkDatePick | EntryDatePicker` — to
`FocusSeam::ReviewWalk` ("child-bearing sites first"). So at the staged
posture the site reads `ReviewWalk` and **`mask_armed` returns false**: even
with the interpret row fixed, the tail would take the unmasked
`dispatch_traversal` branch (`interpret.rs:1443-1446`) and the landing edge
would never fire. The one-row fix is insufficient on its own; §3.2's clause
is the companion. (The coarse child-bearing arm is legacy: the review walk's
children genuinely ride the walk's own grammar; the track child does not —
it is the overlay family's level.)

Re-map alternative rejected (recorded decision, internal-only): returning
`FocusSeam::TrackEntries` from `open_focus_site` for the track-child posture
would also arm the mask, but it re-times the focus-origin mint/restore on
the toggle-open and child-close paths (`sync.rs:2328-2356` — the origin
re-mints on every site change; today the child's open re-mints a
`ReviewWalk`-seamed origin and the child's close fires a restore). Changing
restore behaviour is outside the ruling; the surgical clause touches only
the clamp's predicate and the `MaskWalkFacts.armed` push
(`sync.rs:2335-2340`) — both consumers want exactly this.

### 2.4 The ruled idiom (#1829) and what differs structurally

The editor face's ruled walk (decision for #1829, 2026-12-07; landed
`fix/exp-1829-tab-walk-high`) is the behaviour decision 21 names. Its
mechanism does NOT transfer, and the difference is the reason this chunk's
fix site is the interpret table:

- On the EDITOR face, Tab/Shift+Tab are **bound in no context of the
  insert-mode chain** (the #1829 issue + its stage-2 correction, comment
  7493820613): the stroke resolves `Unhandled`, the doorway declines it, and
  the fix lives in a special-scope arm — `due_tab_walks`
  (`keyscope.rs:628-645`) consumed in `special_scope_arms`
  (`sync.rs:958-1030`), four ruled cells (field→grid hand-over, grid→field
  hand-back, grid-Tab settle-and-exit, field-Shift+Tab native fall-through).
- On the TRACK face, Tab **resolves a real action** — `NavNextControl` in the
  visible `[TrackEntries]` head — reaches the interpret table, and dies in
  the resolver cell. A special-scope arm would be a second, redundant claim
  ahead of a resolver that already resolves the stroke; the house shape for
  "the mask's own walk consumes the resolved walk pair" is the interpret
  row's kept arm (`interpret.rs:1376-1396`, US-2/W-2/D-W2) plus the shared
  clamp (`step_mask_walk`, `interpret.rs:1455-1477` — "one spelling of the
  clamp, everywhere"). This chunk extends that row to the overlay family's
  child; no arm, no keymap row, no new predicate.
- The editor unit's walk extent is 2 (the field + the grid,
  `us1_the_editor_unit_declares_two_walk_stops_with_the_picker_open`,
  `tests/journeys/m3b_overlay_stacking_journeys.rs:3491-3560`). The track
  face's extent is 1 — the grid only — until #1852 re-arms the form face's
  stops. The ruled editor cells that need a second stop (the grid→field
  Shift+Tab hand-back, the grid-Tab settle-and-exit) have **no track
  analogue to spell**; the degenerate clamp's hold (both directions on stop
  0) is today's landed law (`keyscope.rs:675-683`).

### 2.5 The silent-commit hazard — measured claim corrected by reading

The issue body and the #2252 RED batch's commit message say "with a
parseable date typed, the closing form silently COMMITS the draft". By
reading, the fold's per-level rule **discards, it does not commit**:

- The only commit funnel is `commit_track_form`
  (`src/adapter/refresh.rs:1872-1921`), whose single production caller is
  the end field's Return seam (`tracking.rs:463-470`,
  `on_track_form_commit_requested`). It sets `track_entry_draft`
  (`refresh.rs:1898`) — no other writer exists.
- The fold's `settle_by_rule` for `TrackEntryForm` is `close_track_entries`
  (`view_state.rs:4694`) — the close-without-effect family ("the overlay
  exits that mean close-without-effect", `view_state.rs:3729-3735`). The
  text rule ("empty discards, typed COMMITS", `view_state.rs:4630-4657`)
  belongs to the Create/Title/Rename family only; `TrackEntryForm` is not in
  it. The draft (`TrackFormState`, the level's state) dies with the level —
  a silent DISCARD, which is still the data-loss bug the ruling names.
- `close_track_entries`' `FlowOutcome::SetMode(Normal)` is applied directly
  by `apply_outcomes` (`refresh.rs:175-178` — `shell.apply`, never the
  interpret table), so no text-commit arm can fire on the way down.

Stage 2 measures this: R3 (§5) types a date, walks in, and asserts
`harness.engine.drain()` empty **in the RED state too** — if the RED run
shows a dispatched `TaskTrackEntryLog`/`Adjust` on the Tab path, this
premise is falsified: STOP and report (the truth-table law). Under the
ruled posture the question is moot by construction: the kept arm never
settles, so nothing can commit or discard — **the typed date stays in the
form's buffer while the calendar has focus** (`TrackFormState` is the
form level's state; the level survives; the widget mirrors keep painting
it — `refresh.rs:1757-1778`).

### 2.6 The truth table (standard preset; Emacs/vi ride the same rows — the grammar is preset-shared)

| Stroke | Today (the staged calendar) | After this chunk | Verdict |
|---|---|---|---|
| Tab (form face or field) | the fold — child `Cancelled`, form closed, overlay dismissed; the typed draft dies with the level | kept → clamp → **the grid lands** (`focused_label` = the calendar grid; the mask cursor publishes 0); form + overlay + buffer survive; `drain()` empty | FIXED (the ruling) |
| Shift+Tab (staged calendar, any posture) | the same fold | kept → clamp backwards → stop 0 — lands/re-lands the grid | FIXED |
| Tab / Shift+Tab (from the landed grid) | unreachable | re-lands stop 0 — the degenerate hold; no Tab-exit until #1852 | NEW, today's clamp law |
| Escape (grid focused, mode Normal) | unreachable | the D-TS2 ladder: the grid closes alone; form + overlay stay; `drain()` empty | NEW, today's ruled letter (r4 chunk 10 D-TS2 + decision 21's "Escape steps back") |
| Escape (grid focused, mode Insert) | unreachable | the ladder's first rung: the mode flip only (nothing closes); the next Escape steps the grid | NEW, today's letter — measured at stage 2, recorded in the stage-2 report |
| Left/Right/Up/Down/PageUp/PageDown/Home/End/Return on the focused grid | unreachable | **dead** (no `DatePicker` context on the head; no `Key.*` handlers) — #2252's GAIN rows arm them | unchanged-by-this-chunk |
| Global chords | starve behind the mask | starve (the visible walk still cuts at `TrackEntries`) | unchanged |
| Pointer paths (day click, month buttons, dead space, toggle) | unchanged | unchanged (the diff is adapter-only) | unchanged |

### 2.7 Inventories, censuses and snapshots (measured — what the chunk must and must not touch)

- `tests/inventory/mask_walk_idiom_census.rs` — **unchanged**. The census
  registers panel-OWNED walk copies (grab maps / inline maps); this chunk
  adds no `.slint` byte. The date-picker sits in the census's recorded
  outside family ("the single-stop fixed-grab family", census header
  `:44-54`); the track-entries row edges are likewise outside.
- `tests/inventory/view_mount_inventory.rs` — **unchanged**: no new callback,
  no new binding (the `grid-focus-changed` exemption row is #2252's to
  remove).
- `tests/inventory/seam_inventory.rs` — **unchanged**: no new seam.
- `tests/inventory/fielded_popover_mask_census.rs` — **unchanged**: no mask
  context, no popover flag.
- `tests/inventory/modal_dismiss_reachability.rs` — **unchanged**: the
  synthetic track surfaces' dismissal resolution is untouched (Escape's
  arms are untouched).
- `tests/inventory/keymap_snapshots.rs` + the snapshot
  `snapshots/structural__keymap_snapshots__resolved_preset_keymaps.snap` —
  **unchanged**: no preset row, no context, no binding.
- `src/keymap/chain_oracle.rs` — **unchanged**: no new bound context; the
  kept row is not a chain fact.
- `src/keyscope.rs` — **unchanged by this chunk** (no special-scope arm, no
  head completion — that is #2252's). `due_tab_walks`/`popover_walks`
  (`keyscope.rs:628-665`) are the recorded contrast, not this chunk's shape.
- `src/flow_table_tests.rs` — **two variant-layer rows land** (§3.3): the
  #1037 variant table exists exactly for "two flows sharing a coarse FK kind
  may carry different kept arms" (`flow_table_tests.rs:836-848`); the
  harness's lookup is variant-first (`:1476-1498`), and the exhaustive pair
  driver `every_flow_effect_pair_resolves_to_its_matrix_row`
  (`:1978-2048`) will RED until the rows land.

## 3 Decisions (binding)

1. **The mechanism is the interpret row's kept arm extended to the overlay
   family's child + the mask-arming clause — two source regions, one test
   table, zero `.slint` bytes.** No special-scope arm (§2.4 — the stroke
   already resolves; the arm idiom is for strokes no context binds), no
   keymap row, no context, no mask, no preset change, no focus-origin
   change (§3.2's rejected alternative).
2. **The mask arms via a direct chain clause in `mask_armed`, not via
   re-mapping `open_focus_site`** (§2.3): the clamp predicate and the
   `MaskWalkFacts.armed` push are the only consumers that may see the track
   child; the focus-origin/restore machinery keeps today's letter
   byte-identically. The clause reads
   `chain_has_flow(|f| matches!(f, Flow::EntryDatePicker))` → true, with the
   comment citing #2277 and the site table's coarse child-bearing arm.
3. **The pair-table registration rides the variant layer** (§2.7): two rows
   — `(FlowTag::EntryDatePicker, ControlNext | ControlPrev) → exp(Z, keep =
   KChild)` — beside the existing `ReviewPlanner` variant rows
   (`flow_table_tests.rs:848-906`). The `FK::Child` class cell
   (`(Child, C::Nav)` → `exp(Z, N)`, `:719-721`) stays: every other Nav-class
   effect under the child still settles-then-runs (the modal discipline);
   only the walk pair is kept.
4. **Escape is untouched**: the D-TS2 ladder (level-aware, one rung per
   stroke) is today's ruled grammar and the ruling's own description
   ("Escape steps back"). From the newly reachable landed-grid posture the
   ladder steps the grid rung first. R5 pins it.
5. **The typed buffer is untouched by construction**: no settle runs on the
   walk pair — the draft survives in the form's level state (§2.5). The
   ruling's "the silent commit is fixed with it" is satisfied by the same
   kept arm: Tab can no longer destroy the draft at all.
6. **Both faces are covered by one fix**: the walk is adapter-side and
   face-blind; the detail face (`app-window.slint:1626-1752`) and the
   centered-modal face (`:1799-1899`) are twins (host `walk-stops`, the
   height re-push, the `walk-live` grid child). R6 pins the modal face.
7. **Supersedes nothing**: #2252's plan of record stays the plan of record
   for its chunk (§8 records the one correction its stage-2 gate forces);
   #2253 and #1852 stay filed, not fixed here.

## 4 Tasks, the whole allowed diff, the proof protocol

Stage 2 lands exactly ONE code commit:
`fix(ui): Tab walks into the staged track-entry calendar (#2277)`
(the two source regions, the two variant rows and the six journeys together;
the commit body carries §4's RED/GREEN evidence verbatim + the bite REDs +
the gate summaries). Allowed files — NOTHING else:

- `crates/taskboard-ui-slint/src/adapter/interpret.rs` — the kept row gains
  `| Flow::EntryDatePicker` (one pattern line) + the row's comment names the
  entries family's child (the comment already enumerates "the entries
  family"; extend it: the child rides the overlay's mask, §2.3).
- `crates/taskboard-ui-slint/src/adapter/sync.rs` — the `mask_armed` clause
  (§3.2) + its doc-comment census sentence extended ("the entries overlay's
  staged date-grid child clamps under the overlay's mask — #2277").
- `crates/taskboard-ui-slint/src/flow_table_tests.rs` — the two variant rows
  (§3.3).
- `crates/taskboard-ui-slint/tests/journeys/m3b_overlay_stacking_journeys.rs`
  — the six journeys (§5), using the file's existing helpers
  (`stage_track_form_grid` `:385-401`, `run_modal_face_journey` `:3218-3252`,
  `track_modal_with_grid_open` `:3358-3377`) and
  `journeys_support::{mask_facts, step_tab, step_shift_tab}`
  (`tests/journeys/journeys_support.rs:538-557`).

That is the whole diff: 2 source regions, 2 test-table rows, 6 journeys. NO
`.slint` file, NO preset/snapshot/census/inventory file, NO `keyscope.rs`,
NO `chain_oracle.rs`.

**RED first** (on the rebased tree, uncommitted, gated targeted runs — each
RED is the ruled posture failing, not a weakening):

- R1 (the pair driver, §5 test 1): `every_flow_effect_pair_resolves_to_its_matrix_row`
  REDs at `(EntryDatePicker, ControlNext)` and `(EntryDatePicker,
  ControlPrev)` — "expected (Zero, Child), observed (Zero, None)" (today the
  fold ends the fixture's depth-1 child). RED with the two variant rows
  written, GREEN with the interpret row.
- R2 (§5 test 2): `us2_s10_tab_walks_into_the_staged_track_calendar` — RED:
  the form-survives clause fails first (`track_form_open` false after one
  Tab — the #2252 batch's measured failure mode, comment 7975881577).
- R3 (§5 test 3): `us2_s11_the_walk_keeps_the_typed_date_in_the_form_buffer`
  — RED at the form-survives clause; its RED run ALSO quotes the drain
  (empty ⇒ the issue's commit clause is a discard — §2.5's correction
  measured; a dispatched log/adjust ⇒ STOP).
- R4 (§5 test 4): `us2_s12_shift_tab_stays_in_the_staged_walk` — RED at the
  same fold clause (Shift+Tab is the twin).
- R5 (§5 test 5): `us2_s13_escape_from_the_landed_grid_steps_one_rung` —
  RED: the landing never happens, so the posture is unreachable (the
  journey's precondition clause fails — the grid cannot hold focus today).
- R6 (§5 test 6): `us2_s14_the_modal_face_walk_lands_the_grid` — RED at the
  form-survives clause on the centered-modal face.

**GREEN order inside the commit** (each step re-runs its named REDs, gated):

1. The interpret row (R1's pairs go kept; R2/R3/R4/R6's fold clauses stop
   failing — the strokes keep the posture).
2. The `mask_armed` clause (the landing clauses go green — R2/R4/R6's
   `focused_label`, R5's whole ladder).
3. The variant rows are already written (R1's last red clears with step 1 —
   they are written FIRST so the driver reds from the start).

**Bite proofs** (which single revert re-reddens which test):

- Revert the interpret row → R1 (both pairs) + R2/R3/R4/R6 (the strokes
  settle again — the fold kills the posture) + R5 (the posture unreachable).
- Revert ONLY the `mask_armed` clause (keep the row) → R2/R4/R6 RED at the
  landing clause (`focused_label` never the grid — the tail takes the native
  traversal branch) and R5 RED at its precondition (the grid cannot take
  focus); R3 stays green (the buffer clause needs only the keep).
- Revert ONE variant row → R1 names exactly that pair.

**Proof protocol**: every RED run quoted in the commit body with its
gate-wrapped command line and the failing assertion; then the GREEN runs;
then §7's suites. The truth table's rows are witnessed: Tab/Shift+Tab land →
R2/R4/R6; the buffer survival → R3; the ladder rungs → R5; the unit layer →
R1; the modal face → R6. The UNCHANGED rows are witnessed by the existing
legs staying green byte-equal (§5's keep-green contract).

## 5 Named tests (exact)

Journeys (`tests/journeys/m3b_overlay_stacking_journeys.rs`; the `us2_sN_`
prefix continues the file's US-2 step tokens — #2252's batch took s6–s9 on
its lane, so this chunk takes s10–s14; the ux-coverage gate resolves by
fn-boundary and additions with an existing prefix cannot turn FOUND into
MISSING/AMBIGUOUS — #2252's plan §7 recorded the same posture):

1. `every_flow_effect_pair_resolves_to_its_matrix_row` (EXISTING — the two
   variant rows join `variant_table`; this is the chunk's unit-layer
   carrier). RED (R1).
2. `us2_s10_tab_walks_into_the_staged_track_calendar` — stage
   (`stage_track_form_grid`), `step_tab`; assert the driver's focus oracle
   reads the calendar grid (`harness.driver.focused_label() == Some("Calendar
   grid")` — the walk legs' established structural focus oracle, the
   `tab_to` helper's own idiom), `track_form_grid_open` still true,
   `track_form_open` still true, `task_model.track_entries_open` still true,
   `mask_facts` = `(true, 1, 0)`, `harness.engine.drain()` empty. RED (R2).
3. `us2_s11_the_walk_keeps_the_typed_date_in_the_form_buffer` — open the
   overlay + form, focus the Date field (`click_by_label("Date")`), type,
   read `track_form_date_text` (buffer_before), click Calendar, `step_tab`;
   assert the grid holds focus, `track_form_date_text` == buffer_before (the
   us1 buffer-survival idiom — a buffer compared to itself, never copy),
   form + overlay open, `drain()` empty (nothing committed, nothing
   discarded — the §2.5 guarantee). RED (R3; the RED run's drain line is the
   §2.5 measurement).
4. `us2_s12_shift_tab_stays_in_the_staged_walk` — stage + land
   (`step_tab`), then `step_shift_tab`; assert the focus oracle still reads
   the grid, the form + grid + overlay all open, `drain()` empty (the
   degenerate clamp holds — the walk cannot leak backwards). RED (R4).
5. `us2_s13_escape_from_the_landed_grid_steps_one_rung` — stage + land;
   assert the grid holds focus (precondition); `step` Escape; assert
   `!track_form_grid_open` (the grid rung), `track_form_open` still true,
   overlay still open, `drain()` empty, `focused_label().is_some()` (the
   window never strands focusless — the landing observation recorded in the
   stage-2 report, not asserted to a specific stop); a second Escape asserts
   the form rung (`!track_form_open`, overlay still open, `drain()` empty)
   — one rung per stroke, never the fold. RED (R5).
6. `us2_s14_the_modal_face_walk_lands_the_grid` —
   `run_modal_face_journey` + `track_modal_with_grid_open`, `step_tab`;
   assert the grid holds focus and form + grid + overlay survive,
   `drain()` empty (the centered-modal twin; the fix is face-blind, the leg
   proves it). RED (R6).

Duplication posture for the new rows (the SonarCloud law, AGENT-RULES):
identifiers and literal strings are NOT normalized apart — a structurally
identical assert cluster counts as a twin even when every message string
differs. The six journeys deliberately vary clause composition, order and
staging helper so no ≥12-line run is shared: test 2 (landing + facts +
survival), test 3 (buffer before/after — a unique shape), test 4
(land-then-backwards — two strokes), test 5 (two ladder rungs — closing
clauses), test 6 (the modal helpers' typed recipe). Stage 2 runs the
dupscan stand-in (§7) BEFORE reporting and reshapes any counted block; the
known #2252-batch trap (57 exactly-duplicated new lines in its keyscope
test rows) is that batch's shape, not this one — none of this chunk's rows
lives in `keyscope.rs`.

Keep-green contract (no weakening): `us2_s3_grid_day_click_lands_in_form_field`,
`us2_s4_grid_commit_key_drops_the_grid`, `us2_s5_picked_date_paints_in_the_field_buffer`
(the direct-seam grid legs), `us1_s5_right_press_on_modal_dead_band_closes_only_child`,
`us1_s7_modal_dead_band_answers_both_hands` (the dead-band legs — the grid
closes as before), the #1829 editor journeys
(`us1_tab_walks_from_the_date_field_into_the_open_picker_grid`,
`us1_shift_tab_walks_from_the_grid_back_to_the_field`,
`us1_tab_from_the_grid_settles_and_exits_the_editor_unit`,
`us1_the_editor_unit_declares_two_walk_stops_with_the_picker_open`),
the quota/setter/labels/capture walk legs (their `mask_armed` sites are
untouched — the new clause fires only on an `EntryDatePicker` chain), the
dismissal-seam ladder legs, and the pair driver's other ~thousand cells.

## 6 Goldens and keymap snapshots

- **Zero golden bytes** — the expected answer. The diff touches no `.slint`
  file: no element is added, removed or renamed, no accessible markup
  changes, no geometry moves. No atlas `.geometry.toml` sidecar can move,
  no golden-ledger row can move, no golden PNG can move. The corpus oracle
  (`python3 -B scripts/layout_review.py crates/taskboard-ui-slint/tests/goldens
  --geometry`) is NOT expected to move; if it does, STOP and report (a
  plan-vs-code defect).
- **No keymap snapshot change**: no binding, no context, no preset row (§2.7).
  Stage 2 verifies "my diff touches no `.snap`" (the #2252-plan posture).
- The PR class is still HELD (keyboard-interaction), not for render review.

## 7 Gates

Stage 2 (in the worktree, every cargo invocation through the wrappers;
long-command discipline restated in the stage prompts):

```sh
scripts/memory-gate.sh --preflight cargo fmt --all -- --check
scripts/run-quality-gates.sh cargo nextest run --workspace
scripts/run-quality-gates.sh cargo nextest run -p taskboard-ui-slint --no-fail-fast
scripts/memory-gate.sh cargo clippy --workspace --all-targets -- -D warnings
scripts/memory-gate.sh --preflight cargo deny check
scripts/memory-gate.sh cargo test --doc --workspace
```

(The UI-crate suite is spelled out per AGENT-RULES UI-crate specifics — the
chunk is UI-crate-internal; the workspace run and the `-p taskboard-ui-slint`
run together are the gate, never a subset.) No coverage trio locally (CI's
Code Coverage job is the oracle). No `cargo mutants` in stage 2 or 3 (§9 is
a hand-off note). The SonarCloud duplication stand-in before reporting and
again before the PR opens:

```sh
python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10; echo "exit=$?"
```

Pass iff exit 0 AND no `counted:` line reports more than 0 new lines; quote
the exact lines. Expected posture: the interpret row extension is one
pattern arm inside an existing row (its neighbours are the row's own new
lines); the `mask_armed` clause is ~8 lines with a unique needle; the two
variant rows are ~8 lines total; the journeys are shaped per §5. Expected:
exit 0, zero counted lines.

Stage 3 additionally: the PR body carries `Closes #2277`, names #2252,
#2253 and #1852 as related, untouched by this PR (never a close keyword
before their numbers), carries the HELD-for-keyboard-review flag, quotes
the truth table's FIXED rows with their witnessing test names and the
"What to try" list (§12.3), and links the plan. Both ux-coverage gates
re-run with the IDENTICAL numbers (measured on this tree at planning HEAD
`49a9a77b8`; stage 2 re-quotes whatever the current tree reports —
identical-or-better, never worse):

- `bash scripts/ux-coverage.sh .artifacts/plans/2026-12-04-m3b-overlay-stacking-contract-ux-plan.md --gate` → `checks: 40, FOUND: 35, MISSING: 0, AMBIGUOUS: 0, BOUND: 5, INVENTORY-MISS: 0, WAIVED: 0, UNNOMINATED: 0`, exit 0.
- `bash scripts/ux-coverage.sh .artifacts/plans/2026-12-14-time-storage-unification-ux-plan.md --gate` → `checks: 66, FOUND: 62, MISSING: 0, AMBIGUOUS: 0, BOUND: 4, INVENTORY-MISS: 0, WAIVED: 0, UNNOMINATED: 0`, exit 0.

New legs use the existing `us2_sN_…` prefix — no nomination drifts (§5).

## 8 Sibling overlap, cut order, and what #2252 needs

**Cut order**: this chunk lands FIRST; #2252's implementation follows on
`main` (its own recorded gate — both the popover-walk batch and #2158
merged — still applies; the batch and #2158 are IN `main` at `49a9a77b8`:
the `walk-live` bindings and the landing guards are landed code this plan
read directly, and `date_editor_scope_head` is landed at
`keyscope.rs:270-294`). Disjoint files with the #2252 lane except the two
named below; the lane itself is READ-ONLY for this stage (its RED batch
`e10b81ece` is unpushed work — never modify, rebase, commit in or clean it).

**What #2252's plan of record needs from this chunk** (its stage-2 gate —
"re-run the truth table's Today column BEFORE any edit; if a Today cell no
longer holds, STOP" — forces a plan correction before its re-cut):

1. **The walk landing exists.** After its `stage_and_land_track_grid`
   (stage + one `step_tab`), the grid FocusScope holds slint focus — its
   §2.1 premise ("the walk CAN land the open painted track calendar … the
   landing IS the grid") is TRUE again through this chunk. Its four GREEN
   regions are no longer inert: the landing is the live focus path the
   `grid-focus-changed` wiring needs.
2. **The Tab/Shift+Tab row's "Today" column is stale.** Its §2.6 Tab row's
   Today cell describes the SettleThenRun teardown; after this chunk the
   pair is kept and the walk lands. Its "After the change" cell ("the
   resolver still resolves Tab in TrackEntries — the `DatePicker` context
   binds no Tab") stays TRUE. Correction: a one-row docs commit on its lane
   updating the Today cell — otherwise its own stage-2 gate stops it.
3. **The Escape row and `us2_s9` need the same correction.** With the walk
   landed, Escape from the FOCUSED grid steps the D-TS2 ladder's grid rung —
   the grid closes ALONE, the overlay STAYS. #2252's §2.6 Escape row
   ("the overlay dismisses") and its `us2_s9` first clause
   (`!track_entries_open` after Escape from the landed grid) describe an
   outcome that is no longer reachable at that posture. The behaviour is
   NOT new — it is the ruled D-TS2 ladder (`interpret.rs:633-648`) plus
   decision 21's own words ("Escape steps back"); #2252's plan was written
   before the posture was reachable. The corrected `us2_s9` stages the
   overlay's death from the landed-grid posture through the dismissal seam
   (`track-entries-dismiss-requested` — the adapter funnel resolves
   child-first: the grid's rung, then the parent's close,
   `tracking.rs:80-111`) or the ladder's remaining rungs, keeping its
   subject (the retirement mirror's exactness on the overlay's death)
   intact. Its RED batch needs NO test edits for THIS correction — in the
   RED state the batch still fails at its intended clauses: us2_s6 at the
   bit assert (the landing works, the seam unwired), us2_s7 at the cursor
   (Left dead), us2_s8 at its FIRST clause now (the grid stays open — the
   intended R3 mode; its form-survives clause is GREEN through this chunk),
   us2_s9 at its arm clause (the bit never arms — the precondition fails
   before any Escape stroke), the keyscope pins and the inventory row
   unchanged.
4. **The duplication shape of its RED batch.** The dispatcher's stand-in
   reports 57 exactly-duplicated new lines in `keyscope.rs` (the batch's
   test-table rows shaped like their siblings). When that batch is
   committed at its re-cut, the rows must be shaped so no ≥12-line exact
   run exists (a helper or distinct per-row structure — literals do not
   break the match), or the SonarCloud gate fails. That is #2252's
   implementer's problem at its re-cut; this chunk's rows avoid the shape
   by construction (§5).

## 9 Mutation hand-off note

Implementation and review agents never run `cargo mutants` (operator ruling
2026-12-16). Hand-off note for a DEDICATED mutation chunk sweeping this
file set: (a) killing the interpret row's `Flow::EntryDatePicker` arm
re-reddens R1 + R2/R3/R4/R6 (the settle returns); (b) killing the
`mask_armed` clause re-reddens R2/R4/R6 at the landing clause and R5 at its
precondition (the walk goes native under an armed-elsewhere posture —
R3's buffer clause stays green); (c) deleting one variant row re-reddens
R1's named pair. Scoped-run spellings per `docs/testing_strategy.org` §13:
`--file` paired with an unanchored `--re`; `scripts/mutants-gate.sh` is the
only run spelling; `scripts/mutation-accepted.txt` is never edited by stage
agents.

## 10 Explicit non-goals and filed findings

- **NOT here**: the preset picker keys and the `DatePicker` context on the
  focused track grid (#2252 — its plan of record applies after this chunk's
  correction, §8). After this chunk the arrows/Return on the landed grid
  are still dead — the truth table says so, and the PR's "What to try" list
  tells the operator.
- **NOT here**: the Tab-exit from the calendar and the form face's walk
  stops (**#1852**, open — the extent re-arm owns the editor analogue's
  cells 2–3; until then the degenerate clamp holds both directions on stop
  0, today's landed law). Cited in the truth table; the keyboard review
  sees it.
- **NOT here**: the toggle-open focus hand-over (**#2253**, open — the dead
  `track-form-grid-focus` mirror). The walk is the ruled focus path; the
  toggle keeps its click semantics.
- **NOT here**: Escape's grammar in any posture (the D-TS2 ladder is today's
  ruled letter; §8 records #2252's plan correction, not a behaviour change).
- **NOT here**: the `open_focus_site` child-bearing arm's coarse
  `ReviewWalk` mapping (§3.2's rejected alternative — the focus-origin
  restore behaviour stays byte-identical). If a later chunk wants the
  mapping fixed, that is its own evidence round (the restore paths it would
  re-time are the toggle open/close and the child's death).
- **NOT here**: the issue body's "typed buffer COMMITS" clause as a
  behaviour to fix — §2.5 corrects it to a discard by reading, measured at
  stage 2 (R3's RED run); under the ruled posture no settle runs at all.
- Filed findings: none new — #2252, #2253, #1852 all exist; the §2.5
  correction is recorded in this plan and quoted on #2277 (the planner's
  comment), not filed separately.

## 11 Needs a ruling

**None.** Decision 21 settles the direction (option 1, walk-land the
calendar), and every leaving path follows today's landed behaviour or a
landed plan, each cited: Escape steps the D-TS2 ladder one rung per stroke
(`interpret.rs:633-648`, the r4 chunk-10 ruling; decision 21's own "Escape
steps back"); Shift+Tab lands stop 0 (the degenerate clamp law,
`keyscope.rs:675-683`); Tab has no exit on this face until #1852 re-arms
the form face's stops (filed, open — its ruling will decide the extent;
the walk-exit follows from it). The chunk changes something a user can see
— a keyboard route (the calendar becomes keyboard-reachable; the Tab
teardown stops); it changes no pixel, no label, no layout, so no HTML
mockup sheet is required. The PR is HELD for the operator's keyboard
review, where the degenerate-hold consequence (Tab/Shift+Tab keep the
focus on the calendar until Escape/Return-after-#2252/a click) is visible
with the rest of the route.

## 12 Stage prompts (paste-ready)

### 12.1 Stage 2 prompt (implementer)

```text
You are the STAGE 2 IMPLEMENTER for #2277 in the taskboard three-stage
dispatch protocol (repo D4id4los/taskboard). You implement; you do not open
a PR.

Read first, in this order:
1. .artifacts/templates/stage-digests/implementer.md (your stage digest — it
   governs how you work).
2. /var/tmp/tbdisp-verify/AGENT-RULES.md (the dispatcher's binding addenda;
   law).
3. The plan: .artifacts/plans/2026-12-23-track-entry-calendar-keyboard-walk-plan.md
   (branch copy on your branch) — §2 verified premises, §3 decisions, §4
   tasks and proof protocol, §5 named tests, §7 gates, §8 sequencing are
   BINDING.

Your lane:
- Worktree:
  /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-track-entry-calendar-keyboard-walk-2026-12-23
- Branch: fix/track-entry-calendar-keyboard-walk-2026-12-23
- The shell's cwd resets between commands: start every command with an
  explicit cd to the lane. NEVER measure code in /home/viktoria/src/taskboard
  (stale). The #2252 lane
  (/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-track-grid-date-picker-context-2026-12-22)
  is READ-ONLY: never modify, rebase, commit in or clean it or its build dir.

The work (the plan's §3-§5 are exact; do not redesign):
- git fetch origin --prune; rebase onto origin/main; re-verify the plan's §2
  premise groups BY SHAPE on the rebased tree (the interpret row at
  interpret.rs:1376-1396 lacking Flow::EntryDatePicker; flow_kind's child
  group; resolve's Nav cell; adapter settle_flow folding via
  view_state.settle_foreign; open_focus_site's child-bearing arm mapping
  EntryDatePicker to FocusSeam::ReviewWalk; mask_armed excluding it; the
  landing edge in date-picker.slint:176-190; both hosts' walk-stops) with
  fresh file:line cites. If a premise no longer holds, STOP and report.
- RED first: the two variant rows in flow_table_tests.rs + the six journeys
  (§5's exact names), gated targeted RED runs, quoted in full (R1-R6; R3's
  RED run must quote its drain observation — empty confirms the plan §2.5
  discard correction; a dispatched TaskTrackEntryLog/Adjust falsifies the
  premise: STOP and report).
- Then the GREEN order per §4: the interpret row, then the mask_armed
  clause. ONE code commit at the end:
  fix(ui): Tab walks into the staged track-entry calendar (#2277)
  — the commit body carries the RED/GREEN evidence verbatim + the bite REDs
  + gate summaries. Every commit builds and passes hooks on its own; never
  --no-verify.
- Allowed files EXACTLY: crates/taskboard-ui-slint/src/adapter/interpret.rs,
  crates/taskboard-ui-slint/src/adapter/sync.rs,
  crates/taskboard-ui-slint/src/flow_table_tests.rs,
  crates/taskboard-ui-slint/tests/journeys/m3b_overlay_stacking_journeys.rs.
  Nothing else. NO .slint file, NO .snap, NO preset/census/inventory file,
  NO keyscope.rs, NO chain_oracle.rs. Zero golden bytes is the expected
  answer (§6): if the corpus oracle moves, STOP and report.
- Shape the new test rows per §5's duplication posture; run the dupscan
  stand-in and reshape any counted block before reporting.

Long-command discipline (restated verbatim — binding):
- No coverage trio outside CI (operator ruling 2026-12-04). CI's Code
  Coverage check is the coverage oracle.
- Every cargo invocation routes through scripts/memory-gate.sh — not only
  the >1-minute ones. The full workspace suite only as
  scripts/run-quality-gates.sh cargo nextest run --workspace. Commands that
  compile nothing run the gate's preflight mode (scripts/memory-gate.sh
  --preflight cargo fmt --all -- --check; same for cargo deny check).
- Any command expected over ~5 minutes runs backgrounded, with short
  interleaved polls and useful work between polls — and you commit all
  landed work BEFORE beginning any wait.
- Flock deferral: when the run-quality-gates.sh flock is contended AND no
  other useful work remains, never block waiting for the lock — commit all
  landed work, report "gate deferred: lock held by <holder>", and end the
  stage cleanly.
- Never cargo mutants. Never tokio::time::sleep in tests. No text
  assertions (the focused_label oracle is the walk legs' established
  structural focus address, not copy). No quality ceilings. One behaviour,
  one test, lowest layer. A new test failing may be a bug — evaluate both
  sides before changing anything.
- Before committing: grep MemAvailable /proc/meminfo must be >= 16000000
  kB. Never kill by pattern; kill only a PID you spawned yourself.
- The build lock is non-FIFO: your own commit's hook runs one cold gated
  clippy and may wait many minutes. Commit landed writing BEFORE you wait.

Gates (the plan's §7): fmt (preflight), the full workspace suite
(scripts/run-quality-gates.sh cargo nextest run --workspace), the whole
UI-crate suite (scripts/run-quality-gates.sh cargo nextest run -p
taskboard-ui-slint --no-fail-fast), clippy, cargo deny (preflight), doc
tests, then the duplication stand-in (python3 -I -B
/var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10; echo "exit=$?" —
pass iff exit 0 AND no counted: line above 0 new lines; quote the lines).
Then re-run both ux-coverage gates and require the plan §7's numbers
(identical-or-better, never worse).

Report to the dispatcher: the commit sha + subject; the RED/GREEN evidence
including R3's drain measurement (the §2.5 verdict); the bite proofs; the
gate summaries; the rebase's by-shape re-verification cites; the
focused-label observation after the ladder rungs (R5's recorded
observation); the dupscan output; any deviation from the plan with its
reason; issues filed or commented (search first, gh from inside the lane).
```

### 12.2 Stage 3 prompt (reviewer)

```text
You are the STAGE 3 REVIEWER for #2277 in the taskboard three-stage dispatch
protocol (repo D4id4los/taskboard). You review; your scope ends at PR-open —
the dispatcher owns the CI watch, teardown, and at-merge issue closures.

Read first, in this order:
1. .artifacts/templates/stage-digests/reviewer.md (your stage digest — it
   governs how you work).
2. /var/tmp/tbdisp-verify/AGENT-RULES.md (the dispatcher's binding addenda;
   law).
3. The plan: .artifacts/plans/2026-12-23-track-entry-calendar-keyboard-walk-plan.md
   (§2-§8, §10, §11 binding) and the stage-2 evidence block the dispatcher
   forwards. Do not re-run a command whose evidence block you hold, and do
   not re-read a document the digest summarises, unless you doubt a specific
   result — then name the doubt and re-run that one thing.

Your lane:
- Worktree:
  /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-track-entry-calendar-keyboard-walk-2026-12-23
- Branch: fix/track-entry-calendar-keyboard-walk-2026-12-23
- The shell's cwd resets between commands: start every command with an
  explicit cd to the lane. NEVER measure code in /home/viktoria/src/taskboard
  (stale). The #2252 lane is READ-ONLY.

What this chunk is (the invariants that could silently break — the plan's
§3/§6/§8):
- The diff shape: EXACTLY the plan's §4 allowed files — two source regions
  (the interpret row's Flow::EntryDatePicker arm; the mask_armed chain
  clause), two variant rows in flow_table_tests.rs, six journeys. ANY other
  file in the diff (a .slint byte, a .snap, a preset, a census, an
  inventory, keyscope.rs, chain_oracle.rs) is a plan violation. Zero golden
  bytes; if the corpus oracle moved, that is a STOP.
- The rejected alternative stayed rejected: open_focus_site's mapping and
  the focus-origin/restore machinery are byte-identical to origin/main
  (diff them; any restore-path change is out of scope).
- The tests that must NOT have been weakened: the plan §5 keep-green
  contract (the direct-seam grid legs, the dead-band legs, the #1829 editor
  journeys, the popover walk legs, the ladder legs, the pair driver's other
  cells). Diff them against origin/main; a weakened assertion is a STOP.
- Escape untouched: the D-TS2 ladder arms and the cancel_top_child rung are
  byte-identical; the chunk only makes the landed-grid posture reachable.
- No new seam, no new callback, no context, no mask, no preset row.

Keyboard-review HELD (the merge class): every FIXED/NEW row of the truth
table is backed by a named test; quote the row → test mapping in the PR
body. The PR body: Closes #2277; names #2252, #2253 and #1852 as related,
untouched by this PR (never a close keyword before their numbers); carries
the HELD-for-keyboard-review flag; carries the "What to try" list verbatim
from the plan §12.3; quotes the dupscan lines; links the plan. Stage 3
re-runs the duplication stand-in before the PR opens (pass iff exit 0 AND
no counted: line above 0 new lines; quote the exact lines) and both
ux-coverage gates (the plan §7's numbers).

Long-command discipline (restated verbatim — binding):
- No coverage trio outside CI (operator ruling 2026-12-04). CI's Code
  Coverage check is the coverage oracle.
- Every cargo invocation routes through scripts/memory-gate.sh — not only
  the >1-minute ones. The full workspace suite only as
  scripts/run-quality-gates.sh cargo nextest run --workspace. Commands that
  compile nothing run the gate's preflight mode.
- Any command expected over ~5 minutes runs backgrounded, with short
  interleaved polls and useful work between polls — and you commit all
  landed work BEFORE beginning any wait.
- Flock deferral: when the flock is contended AND no other useful work
  remains, never block waiting for the lock — report "gate deferred: lock
  held by <holder>" and end the stage cleanly.
- Never cargo mutants (only a dedicated mutation chunk, via
  scripts/mutants-gate.sh). Never --no-verify. Never push without the
  explicit user instruction; PR-open here IS the sanctioned push (the
  three-stage protocol's hand-off), via the branch the dispatcher named.
- Before committing: grep MemAvailable /proc/meminfo must be >= 16000000
  kB.
- GitHub: gh is read-write on D4id4los/taskboard only; issue comments always
  permitted (search first). Closes #2277 ONLY.

Report to the dispatcher: the PR number + URL; the review findings (each
with file:line); the diff-shape verdict against the plan's §4; the
kept-green verdict; the dupscan + ux-coverage lines; anything needing a
ruling (the plan's §11 verdict stands unless the operator's keyboard review
says otherwise).
```

### 12.3 The PR's "What to try" (for someone who has not read the code)

```text
What to try (a keyboard route changed; nothing visual moved):
1. Open a task, choose "Time entries", press "Add entry", type a date in
   the Date field, then click the Calendar button — the month grid opens.
2. Press Tab. Focus moves INTO the calendar (the focus ring sits on the
   day grid). The form stays open, your typed date is untouched, nothing
   is saved, nothing closes. (Before this fix, this one Tab closed the
   calendar, the form and the whole overlay, and threw the typed draft
   away.)
3. Press Escape. Only the calendar closes — the form and the overlay stay,
   your date is still in the field. (One Escape used to risk everything;
   now each Escape steps exactly one thing: calendar, then form, then
   overlay.)
4. With the calendar focused, press Tab or Shift+Tab again — focus stays
   on the calendar. Leaving the calendar by Tab (the way the due-date
   editor walks out) arrives with #1852, which gives the form its own
   walk stops; until then Escape or a click leaves the calendar.
5. With a date typed, Tab into the calendar and press Escape three times:
   calendar closes, then the form steps back to the list, then the
   overlay closes — one rung per stroke.
6. Repeat steps 1-3 from a Today row's time entries (the centered dialog
   face) — same behaviour.
7. Not working yet, by design (next chunk, #2252): the arrow keys and
   Enter on the focused calendar. This fix only lands focus on it; #2252
   arms the calendar's key map so the arrows move the day and Enter picks
   it, exactly like the due-date editor's calendar.
```

## 13 Completion bookkeeping

- The PR's merge closes #2277 (the dispatcher owns at-merge closures).
- #2252's re-cut follows on `main` with the §8 corrections (its dispatcher
  comment records them; the lane's plan correction is its own docs commit).
- #2253 and #1852 stay open, cited related-untouched on the PR.
- Deliberately not dispatched here: everything in §10.
