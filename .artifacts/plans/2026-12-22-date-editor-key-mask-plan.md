# The due and scheduled date editors take the keyboard over while they are open — plan (#2158)

- Issue: #2158 — `backlog: the due and scheduled date editors arm no key
  mask — the #2154 fielded-popover type rule's fifth member` (labels
  `backlog` `bug` `p2` `ui` `effort:medium` `scope:existing`; no
  `needs-design` — the posture is ruled, only the work was unscheduled).
- Branch: `fix/date-editor-key-mask-2026-12-22` (base `origin/main` =
  `c94a24af1`; the plan's own commits ride this branch).
- Worktree:
  `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-date-editor-key-mask-2026-12-22`.
- Sibling layout and method copied from: the #2157 capture-dialog key-mask
  plan (`e2a2e78a1`, not yet on main) — same twelve sections, same RED/flip/
  bite protocol, same held-class PR.

**Line-number provenance (binding):** every `file:line` below is cited on
THIS tree (branch head `e976d1cb8` = `c94a24af1` + the plan commits; the
code state is `c94a24af1`'s = fetched `origin/main`). The #2157 sibling
lane is implementing against the same surfaces in a parallel worktree —
§8 carries the overlap and cut order. Stage 2 re-verifies every
coordinate before editing — the SHAPES cited are the contract, not the
numbers.

## 1. Scope

While a due or scheduled date editor holds (`Flow::EditDate` — one flow
serving both fields through one `editor-overlay := AnchoredOverlayHost`),
NO key resolves against the surface beneath it — the #2154 type rule's
letter ("every fielded popover takes the keyboard over while it is open
— no key reaches the surface underneath; only the popover's own keys
work", operator ruling 2026-12-21, GENERAL for the type; law paragraph
`docs/widget_interactions.org:829-845`, Decision 55, which names the
date editors among "the known declared-head members awaiting their
masks"). The editor's own keys keep working exactly as ruled today:

- typed text rides the printable monopoly (the field holds the insert
  phase — the engage pull `adapter/sync.rs:422-424` forces Insert while
  `text_focus > 0`);
- bare Return commits through the field's own `accepted` seam
  (`ui/app-window.slint:1336` → `task-date-accepted`) — bare Return is
  unbound in the mask head, so the resolver's Unhandled tail yields to
  the focused widget's raw-key half;
- bare Escape rides the ruled r4-D25 ladder
  (`adapter/interpret.rs:191-224`): field-with-picker → the phase step
  back (grid takes focus, buffer survives); field-only or grid phase →
  the clean close (`discard_edit`). The ladder is downstream of the
  `ModeNormal` action, so it survives the mask byte-equal — §3.1d;
- the Tab/Down arms stay unchanged (`due_tab_walks`,
  `keyscope.rs:585-591`; `due_down_arms`, `:570-572`; the stateful cells
  `adapter/sync.rs:900-1000` — the #1829 ruled walk and its four cells);
- the picker's keyboard grammar keeps working in both picker phases
  (grid mirror `shell.date_picker_grid`; field phase with picker open,
  minus the bare Return/Escape exemption — the D25/D-δ1 facts
  `keyscope.rs:60-99`). THIS is the one member-specific mechanism:
  §3.1c's phase-aware head insertion.

The Global chords that today resolve OVER the armed editor in every
phase (menu `AppMenu` Ctrl+Shift+m, `presets.rs:586`; `AppUndo`,
`AppSettings`, `AppHelp`, `CaptureQuick`, the view flips — the whole
`ContextId::Global` table) become ExclusiveByMask; the menu opens
STACKED over the armed editor today.

Merge class: **keyboard-interaction → the PR is HELD for the operator's
keyboard review** after it opens (AGENT-RULES §UI-crate specifics);
every key claim in the PR is backed by a named test (§5). **No `.slint`
file changes** (§4's allowed diff has none), so no golden PNG, no atlas
sidecar, no golden-ledger change, and no render hold applies (§6).

One commit at the end of stage 2:
`fix(ui): the date editors take the keyboard over while they are open (#2158)`.

## 2. Verified premises

### 2.1 The editor today (all read on this tree, `c94a24af1`)

- The overlay: `editor-overlay := AnchoredOverlayHost`
  (`crates/taskboard-ui-slint/ui/app-window.slint:1281`), gated
  `root.current-view == View.task-detail && (root.task-model.due-open ||
  root.task-model.scheduled-open)` (`:1264-1265`), hosting the
  `DueEditor` TippedField ("Due date entry"/"Start date entry",
  `:1319-1339`) plus the picker as a `ChildOverlayPanel` child
  (`:1347+`). The unit's walk extent is pushed at `:1276-1280`
  (`watch-picker-walk` → `MaskWalkFacts.extent =
  editor-overlay.walk-stops`, cursor re-seeds 0) and the host declares
  `walk-stops: root.task-model.date-picker-open ? 2 : 1` (`:1295`).
- The flow truth: `Flow::EditDate { task, field }`
  (`src/view_state.rs:423-429`), mapped to `FlowTag::EditDate`
  (`surfaces.rs:103`), which rides `chain_tags()`
  (`view_state.rs:1253-1260`) into every `scope_stack` call. The picker
  is NOT a flow level — it lives INSIDE the level state
  (`DateEditorState.picker: Option<DuePickerState>`,
  `level_state.rs:53-69`), so the chain for the editor is exactly ONE
  flow tag in every phase; the phases are key-scope facts, not chain
  shapes.
- **No mask**: `FlowTag::EditDate` falls into `scope_head()`'s
  `_ => &[]` arm (`surfaces.rs:508-535`); no `KeymapShell` boolean
  exists for it (`src/shell.rs:20-169` — the bools run
  `palette…date_picker_grid`; the arming family ends at `series_pause`
  `:119`); no `masks()` entry (`presets.rs:115-179`).
- The phase facts that DO exist: `shell.date_picker_grid` (the grid
  focus mirror, `seams/due.rs:24-36`), `shell.picker_open` (the
  adapter's `due_picker.is_some()`), and the D-δ1 field-phase head
  (`keyscope.rs:60-99`: `picker_field_phase()` = EditDate flow +
  picker open + grid NOT focused; `field_phase_head_exempt()` = bare
  Return/Escape; `field_phase_head_arms()` = doorway ∧ phase ∧
  ¬exempt). The D25/D-δ1 push sits at `keyscope.rs:394-399`
  (`shell.date_picker_grid || inputs.field_phase_head_arms()` →
  `ContextId::DatePicker`).
- The census/seam posture is already in place: `FocusSeam::DueEditor`/
  `ScheduledEditor` in `open_focus_site` (`sync.rs:1991/:2002`) and in
  `mask_armed`'s host set (`sync.rs:2080-2100`); `ModalSurface::DueEditor`
  in `ALL_MODAL_SURFACES` (`tests/inventory/modal_dismiss_reachability.rs:207`)
  with `dismiss_actions == [ActionId::ModeNormal]` (`:268-270`) and the
  2-phase live-harness probe (`:982-1008`); the census rows
  `HostRow { key: "editor-overlay :=", fielded: true }`
  (`tests/inventory/fielded_popover_mask_census.rs:334-337`, "armed by
  the DECLARED `Flow::EditDate` head (empty today …)"), `HEAD_ROWS`
  `("EditDate", FlowHead::DeclaredEmpty)` (`:476`), and
  `arming_of` → `Arming::Head("EditDate")` (`:698-710`). This chunk
  adds nothing on the seam side — the editor is the setter's §2.4
  posture, plus the picker phases.

### 2.2 The leak faces (measured)

- **The mode shape** (the premise the issue misstates — the §10
  precision): the D20 flip-back pull is gated
  `text_focus == 0 && mode == Insert && !shell.date_picker_grid &&
  matches!(flow, Flow::None)` (`sync.rs:425-432`) — while the EditDate
  flow holds, the mode NEVER falls back to Normal, and the engage pull
  (`:422-424`) forces Insert whenever the field focuses. So the
  editor's chain is the INSERT shape in every phase:
  `[DatePicker?, ViInsert, Global]` — NOT the issue's
  `[TaskDetail, ViNormal, Global]`. The beneath-VERB face the issue
  describes (the detail's own Space=TaskComplete `presets.rs:868`,
  Return=TaskTitleEdit `:1376` resolving under the open editor) does
  not exist as a stable state — `TaskDetail` never enters the chain
  while the flow holds. The REAL faces are the **Global chords**, which
  resolve in every phase today (nothing masks; `Global` is in every
  chain shape): the menu opens stacked over the armed editor in the
  field AND the walked phases.
- **Global chords**: `AppMenu` Ctrl+Shift+m (`presets.rs:586`),
  `AppUndo` Ctrl+Shift+z, `AppSettings`, `AppHelp`, `CaptureQuick`,
  the view flips — with the field focused the chain is
  `[ViInsert, Global]` (mode Insert skips the view push,
  `keyscope.rs:400-404`), and in the walked phases
  `[DatePicker, ViInsert, Global]`; the monopoly claims only bare
  printables+Space with a field focused (`sync.rs:441-452`), so every
  chord resolves.
- **Escape today** (the clean-close law's exact route): all three
  presets bind raw Escape → `ModeNormal` on `ContextId::ViInsert`
  (`presets.rs:1058/:1768/:2076`); the interpret ladder
  (`interpret.rs:191-224`) decides by phase: `!picker_open ||
  date_picker_grid` → `discard_edit()` (the clean close); otherwise the
  step-back (`FocusHandover::Grid`, buffer survives, mode held Insert
  `:218`). The ladder is pinned by
  `the_due_picker_journeys_reach_the_boundary`
  (`tests/journeys/task_editors_and_today_journeys.rs:874-1067` —
  field-Escape steps back to the grid, the second Escape collapses the
  editor, a reopen starts default-open, two Escapes close again, the
  view's back binding still works after the cycle).
- **The picker grammar** rides `ContextId::DatePicker` rows: arrows/
  Home/End/PageUp/PageDown + `PickerCommit` Return
  (`presets.rs:1105-1121` Standard; the Emacs Ctrl/Alt spellings
  `:1844-1860`; the vi letters `:2221+`) — **no Escape row** (grid
  Escape resolves through ViInsert's row into the ladder = the clean
  close today). `ContextId::DatePicker` is NOT in `masks()` (asserted
  non-masking at `src/keymap/mod.rs:1182`) and its doc is the
  clean-close law's record (`actions.rs:55-61`: "non-masking — Escape
  still resolves `ModeNormal` from `ViInsert` (the editor's clean
  close)").

### 2.3 The mask law that shapes the head (measured)

- `Keymap::visible_chain` truncates at the FIRST masking context:
  "contexts up to and including the first masking context"
  (`src/keymap/mod.rs:71-80`). So a declared head
  `[DateEditor, ViInsert, Global]` makes the VISIBLE chain
  `[DateEditor]` alone — every stroke the head context does not bind
  starves (the #1742 comment at `presets.rs:497-499` states the
  consequence: "`ContextId::RecurEditor` masks `ViInsert`/`Global`, so
  raw Escape must be bound directly in the head context").
- Therefore: (a) the head context must carry the dismiss row
  (`MODAL_DISMISS_ROWS`, §3.1d) or the editor is inescapable by
  keyboard; (b) any child grammar that must stay reachable must sit in
  the chain BEFORE the mask context — `ContextId::DatePicker` must
  precede `ContextId::DateEditor` in the head whenever the picker
  phases arm, and must be ABSENT when they do not (the picker's arrow
  rows would otherwise resolve over the closed picker and eat the
  field's caret keys). A static `scope_head()` cannot express that
  phase condition — §3.1c inserts the picker context under the SAME
  predicate the D25/D-δ1 push uses today
  (`shell.date_picker_grid || inputs.field_phase_head_arms()`,
  `keyscope.rs:397`), which already carries the Return/Escape
  exemption inside `field_phase_head_arms()`.
- The census's synthetic-state truth (`fielded_popover_mask_census.rs:219-241`):
  every `MASKED_FLAGS` row runs `scope_stack` with `chain: &[]`,
  `flow: &Flow::None`, `stroke: None` and demands
  `stack.first() == Some(&row.context)` — the boolean fallback arm
  must head with `DateEditor` on those facts (the insertion's
  predicate is false there → the bare head). The reverse truth
  (`:243-270`) keeps `date_picker_grid` classifiable
  `NotAPopover` (its head context is not in `masks()`).

### 2.4 The idiom and the tables that pin its spelling

The landed members of the class are PR #2188's commits (setter, pause+
create, series pause) — all PRESENTATION-STATE popovers, so their
dismissal needed pre-resolver doorway arms (`timer_setter_dismisses`
`keyscope.rs:524-526`, `habit_create_dismisses` `:536-538`,
`habit_pause_dismisses` `:546-548`, `series_pause_dismisses`
`:559-561`). The date editor is **flow-backed**, so its twins are the
flow-masked modals (Palette, FocusMode, TrackEntries, ReviewWalk,
Labels, EditRecur, BoardColorPick): those declare a `scope_head()` head
AND keep a `KeymapShell` boolean fallback arm ("the boolean arms below
stay as the fallback for the legacy synthetic states the chain facts
don't describe (the T-S1 checklist)", `keyscope.rs:283-296`), with the
mirror pulled `chain_has_flow`-style (`sync.rs:2396-2412`, the palette
precedent).

Six committed tables pin the spelling and flip in the same commit:

1. `fielded_popover_mask_census.rs` — `MASKED_FLAGS` (:65-128), the
   `shell_with` flag match (`:283-309`, `unreachable!` tail),
   `HEAD_ROWS` `("EditDate", FlowHead::DeclaredEmpty)` (`:476`) with
   the flip-forward comments (`:332-333`, `:455-463`, `:682-685`),
   `arming_of`'s `Arming::Head("EditDate")` (`:698-710`).
2. `modal_dismiss_reachability.rs` — `classify_flow_tag` classes
   `FlowTag::EditDate` as `NonMaskingOverlay` (`:90`) and
   `inventory_flow_tag_classification_matches_scope_head` (`:143-162`)
   demands the class move to `MaskingModal` in lockstep with the head
   declaration; the synthetic `DueEditor` stack arm (`:365-369`) feeds
   `chain = &[FlowTag::EditDate]` with `Mode::Insert` +
   `date_picker_grid = true`; `dismiss_actions` already
   `[ActionId::ModeNormal]` (`:268-270`); `HARNESS_EXEMPTIONS` is
   EMPTY (`:238`) and `EMACS_CTRL_G_EXEMPTIONS` is EMPTY (`:242`) —
   the live-harness probe (`:982-1008`) already walks the 2-phase
   ladder, so the masked head MUST carry the dismiss row.
3. `surfaces.rs`'s own
   `scope_head_declares_the_masking_modals_and_nothing_else`
   (`:1093-1133`) pins `FlowTag::EditDate.scope_head() == &[]`
   (`:1127-1131`).
4. `keymap/mod.rs`'s `presets_mask_only_the_modal_contexts`
   (`:1746+`) asserts the FULL masks vec per preset — the entry joins
   positionally.
5. `overlay_host_stacking_inventory.rs` has NO `editor-overlay`
   ExclusiveByMask rows (the name appears only in the host lists,
   `:194/:316/:364` and the source-scan probes `:791/:829/:1729`);
   the quota/cascade/export/setter/pause pattern is two rows per
   masked host (`:465-564`).
6. The snapshot
   `tests/inventory/snapshots/structural__keymap_snapshots__resolved_preset_keymaps.snap`
   — each preset's section gains a `date-editor` context block once
   the head binds the dismiss row (the #1742-family change class).
   `projected_hint_bindings_per_preset`
   (`tests/inventory/keymap_snapshots.rs:136-148`) projects the
   `[Board, ViNormal, Global]` chain only — UNCHANGED.

### 2.5 The ruled posture and the UX plans

The operator's #2154 ruling (2026-12-21, GENERAL for the type) covers
the date editors "with no new ruling needed" (the issue's own verdict;
Decision 55's awaiting-members list agrees). The governing UX journey
plans, cited with NO row change (§7):

- `.artifacts/plans/2026-12-04-m3b-overlay-stacking-contract-ux-plan.md`
  — US-1 owns the editor unit's walk/settle journeys (the #1854 chunk's
  normative plan); the mask legs of this chunk land in the same m3b
  file beside the `us4_s2_*` family.
- `.artifacts/plans/2026-11-16-task-detail-editor-ux-plan.md` — US-2
  owns the date editor's own open/type/commit/cancel flow (the
  quick-options/time-field context, the latch plan's secondary
  citation). This chunk claims NO journey-step row in either plan: the
  editor's own steps keep every outcome cell; the ruled posture
  governs keys that were never journey rows (chords) — the #2154
  precedent verbatim ("its rows describe the editor's own
  open/type/commit/cancel flow… cited, no row change").

## 3. Decisions (binding)

1. **The mechanism is the flow-modal idiom plus ONE member-specific
   phase-aware completion — a structural, scope-level truncation, not
   a list of swallowed keys.**
   - a. `src/actions.rs`: `ContextId::DateEditor` — the variant
     **after `SeriesPause`** (`:124`, the fielded-popover family's
     tail in the enum) with the total-mask doc comment naming #2158
     and the ruling; `name()` gains `Self::DateEditor =>
     "date-editor"` beside `:208`. No new `ActionId` (the dismiss row
     reuses `ModeNormal`; the registry dump is untouched).
   - b. `src/surfaces.rs`: `FlowTag::EditDate` LEAVES the `_ => &[]`
     arm — `scope_head()` declares
     `&[ContextId::DateEditor, ContextId::ViInsert, ContextId::Global]`
     (a dedicated arm beside `BoardColorPick`'s, `:528-532`). This is
     what the census row demands ("armed by the DECLARED
     `Flow::EditDate` head") and it serves every real state through
     the chain walk (`keyscope.rs:287-292`).
   - c. `src/keyscope.rs`: **the phase-aware head completion** — the
     walk (and the boolean fallback arm) completes the DateEditor head
     with `ContextId::DatePicker` INSERTED AT THE FRONT exactly while
     `shell.date_picker_grid || inputs.field_phase_head_arms()` (the
     D25/D-δ1 predicate verbatim, `:397`; the exemption rides inside
     `field_phase_head_arms()`), spelled as one small private helper
     over `ScopeInputs` consumed by both call sites:
     - grid phase: head `[DatePicker, DateEditor, ViInsert, Global]` →
       visible `[DatePicker, DateEditor]` — the picker grammar
       resolves, then the mask cuts;
     - field phase with picker open: same head on non-exempt strokes
       (the F11 month-nav/chord phase); bare Return/Escape exempt →
       head `[DateEditor, ViInsert, Global]` → visible `[DateEditor]`
       — Return falls to the field's `accepted`, Escape to the dismiss
       row → the ladder's step-back;
     - field-only: head `[DateEditor, ViInsert, Global]` → visible
       `[DateEditor]` — typing rides the monopoly, caret keys ride the
       Unhandled tail, Return the `accepted`, Escape the clean close.
     The old D25/D-δ1 push at `:394-399` STAYS BYTE-UNCHANGED: for
     every state whose chain carries the EditDate flow the walk now
     returns at EditDate first, so the push is shadowed there; it
     still serves the chain-empty legacy states (the census's
     synthetic `date_picker_grid` truth, `shell_with("date_picker_grid")`
     with `chain: &[]`). The helper repeats the ONE-LINE predicate for
     the head path (append vs insert are different shapes) — both
     sites carry the D25/D-δ1 doc names so the twin spellings are
     greppable; deleting the push is FORBIDDEN (its synthetic-state
     truth tables would shift). The `DatePicker` context stays
     non-masking and out of `masks()`.
   - d. `src/keymap/presets.rs`: `masks()` gains
     `ContextId::DateEditor` (after the `SeriesPause` entry `:149-155`,
     with the type-rule comment) AND `MODAL_DISMISS_ROWS` (`:496`)
     gains `(ActionId::ModeNormal, ContextId::DateEditor, &["Escape"])`
     — the RecurEditor spelling (`:497-499`). **This row is the Escape
     face's whole fix**: the visible chain truncates at `DateEditor`,
     so without the row the editor is inescapable by keyboard and the
     reachability census (`HARNESS_EXEMPTIONS` empty) plus the ladder
     boundary journey go RED as a REGRESSION. The row resolves to the
     SAME `ModeNormal` funnel the ViInsert twin resolves to today, so
     the ladder (`interpret.rs:191-224`) keeps byte-equal semantics:
     step-back in field-with-picker, clean close otherwise. The issue's
     dismissal-contract need resolves here — see decision 3.
   - e. `src/shell.rs`: `KeymapShell.date_editor: bool` (after
     `series_pause`, `:119`, the mirror-spelling doc) + the boolean
     FALLBACK arm in `scope_stack` — placed in the flow-mirrored
     group's tail (after the `review_walk` arm at `:310-314`, before
     `notification_surface` at `:315`), returning the completed
     DateEditor head through the same helper. It is NOT a member of
     `independent_popover_mask_arm` — the editor is flow-backed, not
     an independent popover. The arm serves the legacy synthetic
     states (the census's Side-A truth, §2.3).
   - f. `src/adapter/sync.rs`: the mirror pull
     `self.shell.date_editor = self.view_state.chain_has_flow(|flow|
     matches!(flow, crate::view_state::Flow::EditDate { .. }))`
     beside the chain_has_flow group (`:2396-2412`, after
     `review_walk`; the palette precedent's chain-wide truth — a child
     level on the chain top must not unmask). **The walk arms stay
     unchanged**: `due_down_arms` (`:906-927`) and `due_tab_walks`
     (`:947-1000`) keep their four ruled cells byte-identical — they
     are pre-resolver arms and the mask does not touch them; the
     editor unit's walk extent facts (`app-window.slint:1276-1280`)
     stay.
2. **No Emacs Ctrl+g twin.** `emacs_has_ctrl_g_dismiss` stays false
   for DueEditor — no `EMACS_MODAL_DISMISS_ROWS` entry. Precedent: the
   whole fielded-popover class dismisses on Escape only, the census's
   `EMACS_CTRL_G_EXEMPTIONS` is empty and `DueEditor` is not in
   `emacs_has_ctrl_g_dismiss`'s matches today
   (`modal_dismiss_reachability.rs:279-297`), and the flow-masked
   twins without Ctrl+g (`DueEditor`'s own family) set the class norm.
3. **No `date_editor_dismisses` doorway arm.** The issue anticipated
   one ("a `date_editor_dismisses`-class doorway arm routed to the
   flow's existing close funnel"), but the twins needed doorway arms
   because they are PRESENTATION STATE — their `ModeNormal` would
   settle flows BENEATH them (`habit_pause_dismisses`'s doc,
   `keyscope.rs:540-548`). The date editor is FLOW-BACKED: its own
   flow is the settle target (`view_state.rs:4658`
   `Flow::EditDate { .. } => self.end_edit_date()`), so the resolver
   route IS the clean close, and the head's dismiss row (§3.1d) is
   the census-mandated spelling of the same route — the #2157
   sibling's identical resolution ("no new pre-resolver arm; the row
   is shared keymap data re-binding the route that already exists").
   The pinned clean-close journeys re-pin to the ruled posture WITHOUT
   weakening — they run the same ladder through the same funnel
   (§5 keep-green).
4. **The editor's own grammar is untouched**: the commit-and-commit
   Return stays the field's own `accepted`; the quick-list
   grandchild's ladder rides the chain-independent
   `dropdown_ladder_declines` arm; typed text rides the monopoly; the
   D25 grid-phase facts and the D-δ1 field-phase exemption are the
   SAME predicates they were (re-homed into the helper, §3.1c). No
   `.slint` change; no pointer-path change.
5. **Supersedes nothing.** No recorded decision rejects a date-editor
   mask; the census rows have anticipated it since #2154 (Decision 55
   names the editors as awaiting exactly this work).

## 4. Tasks — commits in order (ONE code commit), the whole allowed diff, the proof protocol

Stage 2 lands exactly one code commit:
`fix(ui): the date editors take the keyboard over while they are open (#2158)`
(the legs, the arms and the flips together; the commit body carries
§4's RED/GREEN evidence verbatim + the bite REDs + the gate summaries +
the snapshot regeneration note). Allowed files — NOTHING else:
`src/actions.rs`, `src/surfaces.rs`, `src/keyscope.rs`,
`src/keymap/presets.rs`, `src/shell.rs`, `src/adapter/sync.rs`,
`src/adapter/mod.rs` (added 2026-12-22, stages 2+3: the
compiler-forced join — `set_view_context`'s exhaustive
`Option<ContextId>` match is E0004-non-exhaustive once
`ContextId::DateEditor` exists (`error[E0004]: non-exhaustive
patterns: Some(ContextId::DateEditor) not covered`, reproduced at
review); the arm joins the non-routable-mask group with the
`SeriesPause` spelling verbatim — no alternative keeps the compiler's
totality short of a wildcard arm, a strictly worse spelling),
`src/keymap/chain_oracle.rs` (added 2026-12-22, stages 2+3: the
oracle-forced join — `chain_enumeration_covers_every_bound_context`
panics `bound context date-editor is missing from
all_reachable_chains()` while the new bound `DateEditor` context is
unreachable, reproduced at review; the landed spelling is
`MODAL_FLOW_TAGS` gaining `FlowTag::EditDate` 7→8, the enumeration's
own completeness law — a first draft's extra `date-editor` row in
`shell_modal_chains` was REMOVED in stage-3 review as unforced: its
chain dedupes byte-identically against the tag enumeration and the
flow-backed twins (palette, focus overlay, track entries, review
walk) carry no rows),
`src/keymap/mod.rs` (the mask-list test flip F5 only),
`tests/journeys/m3b_overlay_stacking_journeys.rs`,
`tests/inventory/fielded_popover_mask_census.rs`,
`tests/inventory/modal_dismiss_reachability.rs`,
`tests/inventory/overlay_host_stacking_inventory.rs`,
`tests/inventory/snapshots/structural__keymap_snapshots__resolved_preset_keymaps.snap`
(regenerated), `docs/widget_interactions.org` (the awaiting-members
sentence `:843-845` and the settle-table posture notes `:674-675`).
NO `ui/` file.

**RED first** (on the un-edited tree, uncommitted, gated targeted runs
— each RED is the ruled posture failing, not a weakening: the pinned
"today" behaviour is the defect the operator ruled against):

- R1 `us4_s2_the_menu_chord_over_the_armed_due_editor_is_inert` —
  open the due editor (`TaskDueEdit` or the "Edit due date" click; the
  picker is default-open on entry, round-3 D10 — the F11 field phase),
  stroke `Ctrl+Shift+m` through the driver; assert the menu did NOT
  open (`!menu_open`), the editor still holds (`due_open`), and no
  command drained. RED today: the chord resolves over
  `[DatePicker, ViInsert, Global]` — `AppMenu` on Global
  (`presets.rs:586`) — and the menu opens STACKED over the armed
  editor. Fixture mirrors the sibling legs in the same file (the
  series-pause `run_series_pause_journey` shape and the m3b editor-unit
  helpers — `us1_tab_walks_from_the_date_field_into_the_open_picker_grid`
  is the open/walk fixture precedent).
- R2 `us4_s2_the_menu_chord_over_the_walked_date_editor_is_inert` —
  same fixture, then `Down` (the field→grid hand-over, the walked
  phase), then `Ctrl+Shift+m`; assert `!menu_open`, the editor still
  holds with the grid armed (`date_picker_open`), no command drained.
  RED today: the chord still resolves (chain
  `[DatePicker, ViInsert, Global]` — mode held Insert by the flip-back
  guards, `sync.rs:425-432`; `Global` unmasked).
- R3 unit pins (`--lib`, keyscope tests) — RED by COMPILATION until
  the §3.1 arms exist (the honest proof the pin is new surface; the
  sibling's R4 precedent; the shape twins at `keyscope.rs:1629+`
  `series_pause_arms_its_masking_scope_head`):
  - `date_editor_arms_its_masking_scope_head` — boolean form:
    `KeymapShell { date_editor: true, view: Some(ContextId::Today),
    ..default }` → `[DateEditor, ViInsert, Global]`;
  - `the_date_editor_chain_declares_its_masking_head` — chain form:
    `chain = &[FlowTag::EditDate]`, default shell → the same triple;
  - `the_date_editor_head_carries_the_picker_grammar_in_grid_phase` —
    `chain = &[FlowTag::EditDate]`, `shell.date_picker_grid = true` →
    `[DatePicker, DateEditor, ViInsert, Global]` (the picker context
    precedes the mask — the visible-chain law §2.3);
  - `the_date_editor_field_phase_exempts_bare_return_and_escape_from_the_picker_head`
    — `chain = &[FlowTag::EditDate]`, `shell.date_editor = true`,
    `shell.picker_open = true`, `flow = &Flow::EditDate{..}`,
    `at_key_doorway = true`, `stroke = Some(parse("Return"))` → NO
    `DatePicker` in the head; the same facts with `stroke =
    Some(parse("Left"))` → the head leads with `DatePicker`.

Then GREEN: the §3.1 arms (a-f), the flips below, and the journeys
pass. Then the flips (already-green tests whose pinned truth changes —
each amendment is the ruled posture, never a weakening):

- F1 `surfaces.rs:1127-1131` — the EditDate assertion joins the
  declared masking modals (the head triple, byte-equal to §3.1b);
  `Capture` and `Flow::None` stay empty (their pins untouched).
- F2 `fielded_popover_mask_census.rs` — `MASKED_FLAGS` gains the
  `date_editor → ContextId::DateEditor` row (beside `series_pause`,
  with the family comment updated); `shell_with` gains the
  `"date_editor"` arm; `HEAD_ROWS`:
  `("EditDate", FlowHead::DeclaredEmpty)` →
  `("EditDate", FlowHead::Masked(ContextId::DateEditor))`; the three
  comments update to the landed truth (`:332-333`, `:455-463`,
  `:682-685`) — `Capture` remains the declared-empty pin for #2157.
  `arming_of` stays `Arming::Head("EditDate")`. The census then
  enforces all three presets' masks carry the context and the
  synthetic boolean state heads with it.
- F3 `modal_dismiss_reachability.rs` — `classify_flow_tag`:
  `FlowTag::EditDate` moves from the `NonMaskingOverlay` arm (`:90`)
  to the `MaskingModal` arm (join `EditRecur`/`BoardColorPick`,
  `:87-88`); the synthetic `DueEditor` arm (`:365-369`) additionally
  sets `shell.date_editor = true` so the oracle exercises the
  fallback arm too (byte-equal result — the chain walk returns the
  completed head either way). `dismiss_actions` (`:268-270`) and both
  empty exemption ledgers stay untouched — the head row (§3.1d) is
  what keeps `check_scope_and_keymap` and the live-harness 2-phase
  probe green in all three presets.
- F4 `overlay_host_stacking_inventory.rs` — add the editor-overlay
  pair (the setter twin's wording, `:548-564`):
  `("editor-overlay", "menu-host", "ExclusiveByMask", …)` and
  `("editor-overlay", "undo-picker", "ExclusiveByMask", …)` — the
  mask truncation retires the menu-over-editor and
  undo-picker-over-editor chord routes.
- F5 `keymap/mod.rs::presets_mask_only_the_modal_contexts` (`:1746+`)
  — the masks vec gains `ContextId::DateEditor` at the position the
  `masks()` list puts it (after `SeriesPause`), comment naming #2158
  and the ruling.
- F6 the snapshot
  `tests/inventory/snapshots/structural__keymap_snapshots__resolved_preset_keymaps.snap`
  — regenerate (`INSTA_UPDATE=always` through the memory gate,
  recorded in the commit body): each preset's section gains the
  `date-editor` context block with the single `Escape →
  task.mode.normal` row. The registry snapshot and
  `projected_hint_bindings_per_preset` stay byte-identical (§2.4 item
  6).

Then the bite proofs (single reverts on a THROWAWAY basis, restored
byte-exact after each — `git status --short` clean between proofs;
quote each RED):

- B1 revert the `masks()` entry → R1/R2 RED + F2's masks-list
  assertions RED + F4 rows RED + F5 RED (the chord resolves again).
  MEASURED (stage 2, 2026-12-22): the F4 claim over-states — the
  F4 pair-table rows are inert data with no masks-reading validator
  and stay GREEN; the measured REDs are R1/R2 (`:2231`/`:2278`), the
  census masks-list assertions (side A `:217`, side B `:684`) and F5
  (`:1749`). Reported honestly; no test weakened.
- B2 revert the `scope_head()` declaration (EditDate back to `_`) →
  `inventory_flow_tag_classification_matches_scope_head` RED (a
  MaskingModal classed tag declaring empty) + the chain-form pin R3b
  RED.
- B3 remove the phase-aware insertion (the helper returns the bare
  head) → the R3c/R3d pins RED + the boundary journey's grid legs RED
  (the picker arrows starve behind the mask — the picker becomes
  keyboard-unreachable; `the_due_picker_journeys_reach_the_boundary`
  fails at its Down/arrows legs). THE proof the insertion is
  load-bearing and the member-specific mechanism.
- B4 remove the `MODAL_DISMISS_ROWS` row → the reachability census RED
  (`NoReachableDismissBinding` for DueEditor in all three presets —
  the visible chain `[DatePicker, DateEditor]` binds no Escape) + the
  live-harness probe RED + the boundary journey's ladder legs RED
  (inescapable editor = regression, the proof the row is
  load-bearing).
- B5 remove the mirror pull (`sync_view_context`) → the boolean-form
  pin R3a RED (the synthetic-state fallback starves). MEASURED
  (stage 2, 2026-12-22): the predicted RED does NOT exist — removing
  the pull keeps every oracle green (the pin constructs the shell
  directly and the journeys arm via the chain walk; no test drives
  the production pull, so the synthetic-state fallback's starvation
  is unobserved). This is the mirror pulls' missing removal oracle,
  shared by the whole pull family; filed as #2251.

**Docs**: `docs/widget_interactions.org` — the awaiting-members
sentence (`:843-845`, "the known declared-head members awaiting their
masks: the capture dialog #2157, the due/scheduled date editors
#2158") updates to the landed truth (the date editors masked; #2157
per the tree's state at edit time), and the two settle-table rows'
defensive-arms lists (`:674-675`) gain "the date editors (#2158)" in
the same mechanical pattern the #2154 chunk used. Minimal, mechanical,
same commit.

## 5. Named tests (exact)

New (RED first, §4):
- `journey_suites` → `m3b_overlay_stacking_journeys.rs`:
  `us4_s2_the_menu_chord_over_the_armed_due_editor_is_inert`,
  `us4_s2_the_menu_chord_over_the_walked_date_editor_is_inert`.
- `--lib` keyscope: `date_editor_arms_its_masking_scope_head`,
  `the_date_editor_chain_declares_its_masking_head`,
  `the_date_editor_head_carries_the_picker_grammar_in_grid_phase`,
  `the_date_editor_field_phase_exempts_bare_return_and_escape_from_the_picker_head`.

New guard pin (GREEN on both sides — a no-regression claim, not a RED;
named so stage 3 verifies it as such):
- `us4_s2_bare_space_over_the_walked_date_editor_never_completes_the_beneath_task`
  (`m3b_overlay_stacking_journeys.rs`) — open → Down → bare Space;
  assert no command drained and the editor still holds. Green today
  for the reason §2.2 measures (the flip-back guards hold Insert, so
  `TaskDetail` never joins the chain); green after through the mask.
  It pins the type rule's beneath-key letter for this editor against
  future chain regressions (the issue's expected beneath-key face).

Amended (flips, §4 F1-F6): `surfaces.rs::scope_head_declares_the_masking_modals_and_nothing_else`;
`fielded_popover_mask_census.rs` (MASKED_FLAGS row + `shell_with` arm
+ HEAD_ROWS row + comments);
`modal_dismiss_reachability.rs::inventory_flow_tag_classification_matches_scope_head`
(class move) + its synthetic-stack `date_editor` bit;
`overlay_host_stacking_inventory.rs` (two new ExclusiveByMask rows);
`keymap/mod.rs::presets_mask_only_the_modal_contexts`; the
`resolved_preset_keymaps` snapshot.

Keep-green (named so stage 3 verifies them as no-regression claims;
assertions byte-identical):
- `the_due_picker_journeys_reach_the_boundary`
  (`task_editors_and_today_journeys.rs:874-1067`) — THE clean-close
  law proof: the Escape ladder (step-back → clean close → reopen →
  two-Escape close), the Return commits, the typed path, the
  default-open picker, and the view's back binding — all byte-equal
  through the mask via the dismiss row (§3.3).
- The m3b editor-unit walk family (the #1829 cells + the #1854 latch
  family): `us1_the_editor_unit_declares_two_walk_stops_with_the_picker_open`,
  `us1_tab_walks_from_the_date_field_into_the_open_picker_grid`,
  `us1_shift_tab_walks_from_the_grid_back_to_the_field`,
  `us1_tab_from_the_grid_settles_and_exits_the_editor_unit`,
  `us1_shift_tab_from_the_field_settles_backwards`,
  `us1_the_scheduled_editor_unit_walks_two_stops_too`,
  `us1_the_ruled_walk_back_clears_the_grid_latch_for_the_next_settle`,
  `us1_grid_enter_leaves_no_stale_latch_for_the_next_settle`,
  `us1_grid_arrows_leave_no_stale_latch_for_the_next_settle`,
  `us1_the_picker_key_click_seam_still_guards_the_settle_funnel` (all
  `m3b_overlay_stacking_journeys.rs:2922-3648`) — the walk arms are
  pre-resolver and byte-unchanged.
- The reachability census's DueEditor live-harness probe (all three
  presets, 2-phase ladder, `modal_dismiss_reachability.rs:982-1008`)
  — stays GREEN only through §3.1d.
- The field-phase month-nav chord legs of the boundary journey (the
  F11 facts) — stay green through the insertion (the picker context
  precedes the mask).

Every key claim in the PR names one of the above.

## 6. Goldens and keymap snapshots

- Keymap snapshots: `structural__keymap_snapshots__resolved_preset_keymaps.snap`
  changes exactly by F6 (three `date-editor` context blocks, one per
  preset — Escape → `task.mode.normal`).
  `structural__keymap_snapshots__registry.snap` is UNCHANGED (no new
  `ActionId`; the registry's static context lists in `actions.rs:3186+`
  are untouched); `projected_hint_bindings_per_preset`
  (`keymap_snapshots.rs:136-179`) is UNCHANGED (it projects the Board
  chain only).
- Golden PNGs / atlas sidecars: **none change — measured, not
  assumed**: the allowed diff contains NO `.slint` file (§4), so no
  accessible element is added, removed or renamed (the atlas-sidecar
  law has no trigger), and nothing renders differently (the mask is
  keymap-layer state; the walk facts move no pixel at rest). The PR is
  NOT render-held; it is keyboard-held (§1). Stage 2 runs the WHOLE
  UI-crate suite (§7) which would catch any golden drift; if any
  golden file shows up in `git status` anyway, STOP and report —
  that would falsify this premise.

## 7. Gates

- Every cargo invocation through `scripts/memory-gate.sh <command…>`;
  the full suite ONLY as `scripts/run-quality-gates.sh cargo nextest
  run --workspace` (the argument form — never bare); never the
  coverage trio locally (CI's Code Coverage job is the oracle); never
  `cargo mutants` in stage 2/3 (AGENTS §10, the 2026-12-16 ruling — §9
  is a hand-off note); never `--no-verify`; never push in stage 2.
- Targeted RED/GREEN runs name the binary (measured wiring:
  `tests/structural.rs:29-42` wires the censuses into `structural`;
  `tests/journey_suites.rs:98-105` wires the m3b journeys AND
  `modal_dismiss_reachability` into `journey_suites`):
  `scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint
  --test journey_suites -E 'test(us4_s2_the_menu_chord_over_the_armed_due_editor_is_inert) | test(us4_s2_the_menu_chord_over_the_walked_date_editor_is_inert)'`
  for the journeys and the reachability inventory;
  `scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint
  --lib -E 'test(date_editor_arms_its_masking_scope_head) | test(the_date_editor_chain_declares_its_masking_head) | test(the_date_editor_head_carries_the_picker_grammar_in_grid_phase) | test(the_date_editor_field_phase_exempts_bare_return_and_escape_from_the_picker_head)'`
  for the pins and the `surfaces.rs` unit test; the census/stacking
  flips run `scripts/memory-gate.sh cargo nextest run -p
  taskboard-ui-slint --test structural -E 'test(<census name>)'`; the
  boundary keep-green run:
  `scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint
  --test journey_suites -E 'test(the_due_picker_journeys_reach_the_boundary)'`.
- Handoff block: `scripts/memory-gate.sh --preflight cargo fmt --all
  -- --check`; `cargo clippy` runs inside the pre-commit hook (gated);
  `scripts/run-quality-gates.sh cargo nextest run -p taskboard-ui-slint
  --no-fail-fast` (the WHOLE UI-crate suite — named elements surface in
  every atlas sidecar of their view; never a subset, never deferred) +
  `scripts/run-quality-gates.sh cargo nextest run --workspace`;
  `cargo test --doc --workspace` (gated);
  `scripts/memory-gate.sh --preflight cargo deny check`; the
  duplication stand-in
  `python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10`
  (pass = exit 0 and no `counted:` line above 0 new lines — the diff is
  appended arms with distinguishing tokens plus ONE shared helper
  consumed twice, so the risk is low, but the scan runs anyway; quote
  the lines).
- **UX journey law statement**: the user-visible keyboard posture
  cites the two accepted plans of §2.5. Gate baselines recorded on
  THIS tree (planner run 2026-12-22, branch head `e976d1cb8`):
  - `bash scripts/ux-coverage.sh
    .artifacts/plans/2026-12-04-m3b-overlay-stacking-contract-ux-plan.md
    --gate --root .` → `checks: 40, FOUND: 35, MISSING: 0, AMBIGUOUS:
    0, BOUND: 5, INVENTORY-MISS: 0, WAIVED: 0, UNNOMINATED: 0` (exit
    0 — stage 2 re-runs it and leaves the count lines byte-identical).
  - `bash scripts/ux-coverage.sh
    .artifacts/plans/2026-11-16-task-detail-editor-ux-plan.md --gate
    --root .` → `checks: 30, FOUND: 20, MISSING: 6, AMBIGUOUS: 4,
    BOUND: 0, INVENTORY-MISS: 0, WAIVED: 0, UNNOMINATED: 0`
    (informational — its pre-existing MISSING/AMBIGUOUS rows are
    baseline debt the #1854 plan already recorded byte-identically;
    stage 2 leaves every line unchanged).
  This plan itself is NOT a ux-coverage input (the gate exits 2 on
  dispatch plans).

## 8. Sibling overlap and cut order

- **The #2157 capture-dialog lane is LIVE** (its implementer is
  compiling in
  `…/taskboard-WT-fix-capture-dialog-key-mask-2026-12-22` against
  `e2a2e78a1`'s plan). The two chunks touch the SAME files with
  appended, adjacent arms: `actions.rs` (adjacent variants after
  `SeriesPause`), `surfaces.rs` (adjacent `scope_head` arms + the
  census test's pins), `keyscope.rs` (the boolean arms' neighbourhood),
  `keymap/presets.rs` (`masks()` entries + `MODAL_DISMISS_ROWS`),
  `shell.rs` (adjacent booleans), `adapter/sync.rs` (mirror pulls),
  `keymap/mod.rs` (F5), the three inventories, the snapshot, and the
  `widget_interactions.org` awaiting-members sentence. The edits are
  append-append with distinct tokens — trivial conflicts at worst;
  the snapshot regen must RE-RUN after any rebase.
- **Cut order**: the dispatcher owns it. Expected order: #2157 first
  (it started earlier), this branch rebases onto fetched
  `origin/main` before stage 2 edits (`git fetch origin --prune`,
  rebase, re-verify the §2 coordinates — the §3 anchors are stated by
  SHAPE so the re-anchor is mechanical: the new variant/arm/row goes
  after the LAST landed family member, whether that is `SeriesPause`
  or `CaptureDialog`). If this chunk lands first, the #2157 branch
  does the same dance. If a sibling PR lands mid-chunk and touches an
  allowed file, STOP, rebase onto fetched `origin/main`, re-verify,
  and report the drift to the dispatcher before continuing.
- The inventories this chunk edits were written by PR #2188 ON
  `main` — no open branch extends them besides #2157's.
- #2228 (queued; `ui/widgets/text-button.slint` + probe files) is
  disjoint. The two other compiling lanes (the popover batch) touch no
  keymap surface.

## 9. Mutation hand-off note (accept-list inventory)

Per the 2026-12-16 operator ruling, stage 2 and stage 3 never run
`cargo mutants`. Hand-off note for a future dedicated mutation chunk:
`scripts/mutation-accepted.txt` carries NO pin under any file this
diff touches (measured 2026-12-22: the ui-slint pins live in
`src/presentation.rs` and `src/view_state.rs:1970` — none of
`actions.rs`, `surfaces.rs`, `keyscope.rs`, `keymap/presets.rs`,
`keymap/mod.rs`, `shell.rs`, `adapter/sync.rs`; the dispatcher carries
nothing and renumbers nothing for this chunk). The new surface is six
small data entries/predicates — the `scope_head()` arm, the `masks()`
entry, the `MODAL_DISMISS_ROWS` row, the boolean ladder arm, the
phase-aware insertion predicate, the mirror pull. Natural accept-list
candidates, should survivors appear: the const `name()` arm (a literal
mapping) and the census table cells (data, pinned by the scans
themselves). `cargo mutants --list` (a listing, not a run) stays
allowed for coordinates.

## 10. Explicit non-goals and filed findings

- The capture dialog's mask (#2157 — the type rule's other
  `DeclaredEmpty` member) — untouched; its census rows stay
  `DeclaredEmpty` on this branch unless the sibling landed first
  (§8).
- The focus overlay's Return route (#2190) — a different surface,
  awaiting the operator's ruling; nothing here touches it.
- No Emacs Ctrl+g for the date editor (§3.2); no pointer-path change;
  no `.slint` change; no new `ActionId`; no journey-row amendment
  (§7); the quick-list grandchild's ladder and the D-3 dismissal
  seams untouched; the track form's picker (`seams/tracking.rs`)
  untouched.
- **Filed finding — a PRECISION, commented on #2158 (not a
  contradiction):** the issue's beneath-key face ("beneath keys
  resolve over `[TaskDetail, ViNormal, Global]` in the walked phases —
  the detail's own verbs beneath the open editor") does not exist as a
  stable state: the D20 flip-back pull is gated
  `!shell.date_picker_grid && flow == None` (`sync.rs:425-432`), so
  the walked phases hold the insert chain shape
  `[DatePicker, ViInsert, Global]` and the detail's verbs never enter
  the chain while the flow holds. The REAL faces are the Global
  chords in every phase (measured §2.2) — the fix closes exactly
  those; the beneath-key letter is pinned by the new guard leg (§5)
  rather than flipped. Same class of precision as the #2157 plan's
  §10 finding; the fix shape is otherwise exactly the issue's.
- No other new findings — the issue's remaining premises checked out
  on every point measured (overlay coordinates, the empty head, no
  boolean, no masks entry, the census/seam posture, the walk arms).

## 11. Needs a ruling

**None.** The posture is the ruled letter (Decision 55 names the date
editors as awaiting exactly this work; the type rule is GENERAL), and
every mechanism choice follows an existing twin or a measured law:

- the declared head + boolean fallback + mirror pull: the flow-masked
  twins' idiom (§2.4), demanded by the census's own row comments;
- the dismiss row: the `visible_chain` truncation law
  (`keymap/mod.rs:71-80`) plus the empty `HARNESS_EXEMPTIONS` ledger
  make it mandatory — the RecurEditor spelling (`presets.rs:497-499`)
  is its precedent;
- the phase-aware `DatePicker` insertion: forced by the same law (the
  picker grammar must precede the mask) and gated by the SAME
  D25/D-δ1 predicates already in the tree (`keyscope.rs:60-99`) —
  byte-equal membership with today's chains in all three phases;
- no doorway arm and no Ctrl+g: the flow-backed settle route
  (§3.3) and the class's unanimous Escape-only precedent (§3.2).

The clean-close law — the issue's flagged sensitive part — is settled
by derivation, not by choice: the ladder
(`interpret.rs:191-224`) is downstream of the `ModeNormal` action, the
head's dismiss row routes to the SAME action the ViInsert twin routes
to today, and the boundary journey that pins the ladder stays
byte-identical (§5 keep-green). No genuine fork remains.

## 12. Stage prompts (paste-ready)

### 12.1 Stage 2 — implementation

```text
You are the stage-2 IMPLEMENTER for #2158 in worktree
/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-date-editor-key-mask-2026-12-22
(branch fix/date-editor-key-mask-2026-12-22). Read, in order:
/var/tmp/tbdisp-verify/AGENT-RULES.md,
.artifacts/templates/stage-digests/implementer.md, the plan
.artifacts/plans/2026-12-22-date-editor-key-mask-plan.md
(every section normative), AGENTS.md.

0. THE CWD LAW: the shell's cwd RESETS between commands. EVERY command
   starts `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-date-editor-key-mask-2026-12-22 && …`
   — no exceptions. Read files by absolute path under the worktree.
   This chunk does NOT run scripts/worktree-doctor.sh and does NOT
   recreate the worktree (the dispatcher owns it); if the worktree is
   missing or anomalous, STOP and report.

1. FIRST `git fetch origin --prune`; rebase onto fetched origin/main if
   it moved (§8: the #2157 sibling may have landed — its appended arms
   sit beside yours; re-anchor by SHAPE per §8 and re-run the snapshot
   regen). Re-verify every plan file:line before editing — the SHAPES
   cited are the contract, not the numbers.

2. DISCIPLINE (binding — docs/agent_dispatch.org §2 is the law): every
   cargo invocation routes through scripts/memory-gate.sh <command…>;
   the full suite ONLY as scripts/run-quality-gates.sh cargo nextest
   run --workspace (the argument form — never bare); never the
   coverage trio locally (CI's Code Coverage job is the oracle); never
   cargo mutants (AGENTS §10, the 2026-12-16 ruling — §9 is a
   hand-off note, never a deliverable); never --no-verify; never push;
   never touch main; never edit scripts/mutation-accepted.txt; never
   set CARGO_TARGET_DIR by hand and never cargo clean (the gates
   export the scheme-D branch dir). Commands expected over ~5 minutes
   run backgrounded with short interleaved polls, and all landed work
   commits BEFORE any wait. Snapshot (save a copy of) any file before
   a throwaway edit and restore it byte-identically after.

3. TDD — implement exactly the plan §4, in its order: the §4 RED legs
   (R1-R2 journeys in tests/journeys/m3b_overlay_stacking_journeys.rs,
   R3 unit pins in src/keyscope.rs's test module) FIRST, RED on the
   un-edited tree with targeted uncommitted gated runs — journeys:
   scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint
   --test journey_suites -E 'test(us4_s2_the_menu_chord_over_the_armed_due_editor_is_inert) | test(us4_s2_the_menu_chord_over_the_walked_date_editor_is_inert)'
   pins: scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint
   --lib -E 'test(date_editor_arms_its_masking_scope_head) | test(the_date_editor_chain_declares_its_masking_head) | test(the_date_editor_head_carries_the_picker_grammar_in_grid_phase) | test(the_date_editor_field_phase_exempts_bare_return_and_escape_from_the_picker_head)'
   (the pins RED by compilation until the §3.1 arms exist — quote the
   failure). Then the §3.1 arms (actions.rs variant + name; surfaces.rs
   declared head; keyscope.rs the phase-aware head helper + boolean
   fallback arm; presets.rs masks() entry + MODAL_DISMISS_ROWS row;
   shell.rs the date_editor boolean; sync.rs the mirror pull), then
   GREEN on all legs, then the §4 F1-F6 flip amendments, then the
   §4 bite proofs B1-B5 (single throwaway reverts, restored
   byte-exact, each RED quoted, git status clean between proofs).

4. Snapshot regen (F6) is INSTA_UPDATE=always through the memory gate,
   recorded in the commit body; ONLY the resolved_preset_keymaps
   snapshot may change — the registry snapshot and the
   projected-hints test stay byte-identical (§6); any other snapshot
   or golden change STOPS the chunk (report to the dispatcher).

5. GATES (§7, all of it): the whole UI-crate suite
   scripts/run-quality-gates.sh cargo nextest run -p taskboard-ui-slint
   --no-fail-fast; then scripts/run-quality-gates.sh cargo nextest run
   --workspace; cargo test --doc --workspace (gated); the --preflight
   fmt and deny checks; the dupscan
   python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10
   (pass = exit 0, no counted: line above 0 — quote the lines); the UX
   gate re-runs with §7's baselines byte-identical:
   bash scripts/ux-coverage.sh
   .artifacts/plans/2026-12-04-m3b-overlay-stacking-contract-ux-plan.md
   --gate --root .
   bash scripts/ux-coverage.sh
   .artifacts/plans/2026-11-16-task-detail-editor-ux-plan.md --gate
   --root .

6. ONE commit: `fix(ui): the date editors take the keyboard over while
   they are open (#2158)` — the commit body carries the plan §4
   protocol verbatim (RED lines, GREEN summary, bite REDs, gate
   summaries, the snapshot-regen note). Commit hygiene for rebase
   merges: the commit must stand alone (build + hooks green).

7. Report to the dispatcher: the commit sha + subject; the RED/GREEN
   evidence; the bite REDs; the gate outputs (suite counts, dupscan
   lines, UX counts); every deviation from the plan with its reason;
   anything needing a ruling; issues filed or commented.
```

### 12.2 Stage 3 — review

```text
You are the stage-3 REVIEWER for #2158 in worktree
/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-date-editor-key-mask-2026-12-22
(branch fix/date-editor-key-mask-2026-12-22). Read, in order:
/var/tmp/tbdisp-verify/AGENT-RULES.md,
.artifacts/templates/stage-digests/reviewer.md, the plan
.artifacts/plans/2026-12-22-date-editor-key-mask-plan.md
(every section normative), AGENTS.md.

0. THE CWD LAW: every command starts `cd
   /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-date-editor-key-mask-2026-12-22 && …`.
   No worktree-doctor, no worktree recreation.

1. DISCIPLINE: identical to stage 2's §2 (memory gate on every cargo
   call; the full suite only through run-quality-gates.sh; no coverage
   trio; no mutants; no --no-verify; no push beyond what PR-open
   requires below; never touch main).

2. Verify the landed state against the plan §4: the diff touches ONLY
   the allowed files; the RED/GREEN/bite evidence is in the commit
   body; the named tests of §5 exist and pass (re-run the two journey
   legs + four pins + the boundary keep-green through the memory
   gate); the snapshot delta is exactly F6; no golden file moved; the
   keep-green set of §5 is green (the #1829 walk family and the #1854
   latch family with assertions byte-identical — `git diff` on
   task_editors_and_today_journeys.rs must be EMPTY); the UX-gate
   counts are byte-identical to §7's baselines; the dupscan passes
   (quote the lines).

3. Keyboard-review readiness (the merge class is HELD): every key
   claim in the PR names a test — check each claim in the PR body
   against §5's list; the PR body carries the ruled posture (the #2154
   ruling quote + Decision 55), the mechanism summary INCLUDING the
   phase-aware picker insertion (§3.1c — the member-specific
   mechanism and its B3 bite), the clean-close derivation (§3.3), the
   snapshot delta with its cause, and the HELD note for the operator's
   keyboard review.

4. Open the PR: title `fix(ui): the date editors take the keyboard
   over while they are open (#2158)`; body ends `Closes #2158` (the
   chunk's own issue ONLY — name #2157 related, untouched by this PR,
   with no close keyword). PR-open is this stage's LAST action: CI
   watch, teardown and at-merge closures are the dispatcher's
   (docs/agent_dispatch.org). Do NOT remove the worktree; do NOT run
   the coverage trio; do NOT run cargo mutants.

5. Report to the dispatcher: the PR number + URL; the verification
   results (each §2 item, pass/fail); any plan deviation found; any
   issue filed or commented.
```

### 12.3 PR title, merge class, closes line

- Title: `fix(ui): the date editors take the keyboard over while they
  are open (#2158)`
- Merge class: **HELD** — keyboard-interaction PR, held for the
  operator's keyboard review after it opens (every key claim backed by
  a named test, §5); no golden changes, so no render hold.
- Closes line: `Closes #2158`. Related, untouched by this PR: #2157
  (the capture dialog — the type rule's other open member; named
  WITHOUT any close keyword).
