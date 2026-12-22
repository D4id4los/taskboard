# Capture dialog takes the keyboard over while it is open — plan (#2157)

Issue: https://github.com/D4id4los/taskboard/issues/2157 — the capture dialog
arms no key mask; the #2154 fielded-popover type rule's fourth member.
Branch: `fix/capture-dialog-key-mask-2026-12-22` (base `origin/main` =
`f06d77e72`; the plan's own commit rides first).
Worktree:
`/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-capture-dialog-key-mask-2026-12-22`.

**Line-number provenance (binding):** every `file:line` below is cited on
THIS tree (branch head `7e6db8eee` = `f06d77e72` + the plan stub; the code
state is `f06d77e72`'s). The dispatcher confirmed nothing in flight touches
the keymap surfaces (the two sibling lanes are a gate-script planner and a
test-helper review; the queued #2228 touches `ui/widgets/text-button.slint`
and probe files only). Stage 2 re-verifies every coordinate before editing —
the SHAPES cited are the contract, not the numbers.

## 1. Scope

While the capture dialog holds, NO key resolves against the surface
beneath it — the #2154 type rule's letter ("every fielded popover takes
the keyboard over while it is open — no key reaches the surface
underneath; only the popover's own keys work", operator ruling
2026-12-21, GENERAL for the type). The dialog's own keys keep working:
typed title text rides the monopoly; bare Return commits
(commit-and-continue — the field's own `accepted`, untouched); bare
Escape discards (re-bound in the mask head — see §3.1d); bare
Tab/Shift+Tab walk the dialog's existing 2-stop mask ladder; the
capture-target dropdown's ladder keeps working (its decline arm is
chain-independent). The Global chords that today resolve OVER the armed
dialog (menu, undo-picker, view flips, settings, help — the whole
`ContextId::Global` table) become ExclusiveByMask, and the raw-Tab D20
leak (bare Space/Return reaching `[Today, ViNormal, Global]` beneath)
closes. No pointer path changes; **no `.slint` file changes** (the
mount, the walk extent, and the dismissal seams already exist — §2.4).

Merge class: **keyboard-interaction → the PR is HELD for the operator's
keyboard review** after it opens (AGENT-RULES §UI-crate specifics);
every key claim in the PR is backed by a named test (§5). No golden
bytes move (§6), so no render hold applies.

One commit at the end of stage 2:
`fix(ui): the capture dialog takes the keyboard over while it is open (#2157)`.

## 2. Verified premises

### 2.1 The dialog today (all read on this tree)

- `capture-host := ModalDialogHost` (`crates/taskboard-ui-slint/ui/app-window.slint:2368`),
  gated `root.capture-open` (`:2363`), `walk-stops: 2` (`:2381`), kind
  `DialogKind.edit`, hosting `CaptureOverlay` (`:2403` — the title text
  field + the capture-target rows) with the target dropdown as a nested
  `ChildOverlayPanel` (M3b B2d). The host carries NO key handlers by
  law (`ui/widgets/modal-dialog-host.slint:23` — "Escape resolves
  through the root capture + action layer").
- The flow truth: `Flow::Capture` (`src/view_state.rs:469`), opened by
  `begin_capture` (`:3509`, XOR-replaces flows, sets `Mode::Insert`),
  mapped to `FlowTag::Capture` (`src/surfaces.rs:108`), which rides
  `chain_tags()` (`view_state.rs:1253`) into every `scope_stack` call
  (`adapter/sync.rs:2356-2376`). The slint bit is the adapter's own
  mirror (`sync.rs:98-100`, `set_capture_open` from the flow).
- **No mask**: `FlowTag::Capture` falls into `scope_head()`'s
  `_ => &[]` arm (`src/surfaces.rs:536-537`); no `KeymapShell` boolean
  exists for it (the booleans live in `src/shell.rs` — the struct's
  home — ending at `series_pause`; stage-3 measured 2026-12-22: this
  bullet's `src/keyscope.rs:35-140` citation was wrong, that range is
  `ScopeInputs`/the fallback-arm region); no `masks()` entry
  (`src/keymap/presets.rs:115-192`).

### 2.2 The leak faces (measured)

- **Global chords**: with the title field focused, mode is Insert and
  the chain is `[ViInsert, Global]` (`keyscope.rs:415-419`); the
  monopoly claims only unmodified printable strokes, so every Global
  chord resolves — `AppMenu` Ctrl+Shift+m (`presets.rs:586`),
  `AppUndo` Ctrl+Shift+z (`:575`), `AppUndoBranches`, `AppSettings`
  Ctrl+, (`:588`), `AppHelp` F1 (`:597`), `CaptureQuick` itself
  Ctrl+Shift+k (`:598`), the view flips Ctrl+Shift+t/v (`:617/:623`).
  The menu opens STACKED over the armed dialog.
- **The raw-Tab leak** (stage-3 measured correction 2026-12-22 — the
  D20 face below was the SETTER's; capture's is the focus walk): the
  insert chain binds no Tab, so a raw Tab traverses natively; the D20
  disengage pull is flowless-only, so it never fires under the
  flow-backed capture dialog and the beneath KEYMAP verbs cannot
  resolve beneath it. The measured face: the raw Tabs walk focus OUT
  of the dialog into the key root and the view beneath (the #668
  record), and the next bare stroke reaches that surface — the
  measured RED: the bare Space closed the armed dialog.
- **Escape today**: `ViInsert` binds raw Escape to `ModeNormal` in all
  three presets (`presets.rs:1058` Standard, `:1768` Emacs, `:2076`
  Vi); `ModeNormal`'s funnel settles the top flow by rule and
  `Flow::Capture => close_capture()` (`view_state.rs:4678`) =
  `discard_edit()` (`:3590-3595`). The discard route is a ROUTED FLOW
  VERB, not a host route (the host's `accepted`/`dismissed` at
  `app-window.slint:2383-2402` are the pointer seams).

### 2.3 The census/seam posture is already in place (no seam work)

`FocusSeam::Capture` is in `open_focus_site` (`sync.rs:2015-2018`) and
in `mask_armed`'s host set (`:2080-2100`); the host declares
`walk-stops: 2`; `capture_walk_stays_inside`
(`tests/journeys/focus_coverage.rs:1791-1793`) already walks the dialog
with REAL Tab strokes via native traversal (its `walk()` helper,
`:982-999`, presses `Tab`/`Shift+Tab`). This chunk adds nothing on the
seam side — the capture dialog is the setter's §2.4 posture exactly.

### 2.4 The idiom and the tables that pin its spelling

The landed members of the class are PR #2188's three commits
(`3ae23e773` setter, `ba2139885` pause+create, `02073809c` series
pause; plan commit `17bdcbed1`) — all non-flow popovers, so they arm
via `independent_popover_mask_arm` (`keyscope.rs:201ff`) with
adapter/window-flag mirrors. The capture dialog is **flow-backed**, so
its twins are the flow-masked modals (Palette, FocusMode, TrackEntries,
ReviewWalk, Labels, EditRecur, BoardColorPick): those declare a
`scope_head()` head AND keep a `KeymapShell` boolean fallback arm
("the boolean arms below stay as the fallback for the legacy synthetic
states the chain facts don't describe (the T-S1 checklist)",
`keyscope.rs:285-296`), with the mirror pulled `chain_has_flow`-style
(`sync.rs:2403-2406`, the palette precedent).

Four committed tables pin the capture spelling and flip in the same
commit:

1. `fielded_popover_mask_census.rs`: the `capture-host :=` row is
   already `fielded: true` (`:389-397`, "armed by the DECLARED
   `Flow::Capture` head (empty today — the mask + the raw-Tab arm are
   that chunk's)"); `arming_of` routes it to `Arming::Head("Capture")`
   (`:705-706`); `HEAD_ROWS` pins `("Capture", FlowHead::DeclaredEmpty)`
   (`:475`) with the comment "the #2157/#2158 chunks flip these rows'
   classification when they land their masks" (`:461-462`). The
   `DeclaredEmpty` arm's own comment names the row "the type rule's
   known unscheduled members (#2157/#2158)" (`:684-687`).
2. `modal_dismiss_reachability.rs`: `classify_flow_tag` classes
   `FlowTag::Capture` as `NonMaskingOverlay` (`:94-95`) and
   `inventory_flow_tag_classification_matches_scope_head` (`:144-163`)
   demands the class move to `MaskingModal` in lockstep with the head
   declaration; `ModalSurface::Capture` already sits in
   `ALL_MODAL_SURFACES` (`:213`), its `dismiss_actions` already
   `[ActionId::ModeNormal]` (`:283-286`), its synthetic
   `scope_stack_over_board` arm already feeds `chain =
   &[FlowTag::Capture]` with `Mode::Insert` (`:350-353`), and
   `HARNESS_EXEMPTIONS` is EMPTY (`:238`) — raw-Escape dismissal is
   enforced in the live window across all three presets
   (`:1291-1352`), so the masked head MUST carry the dismiss row.
3. `surfaces.rs`'s own `scope_head_declares_the_masking_modals_and_nothing_else`
   (`:1093`) pins `FlowTag::Capture.scope_head() == &[]` (`:1131`).
4. `overlay_host_stacking_inventory.rs` has NO `capture-host`
   ExclusiveByMask rows yet (the name appears only in the host lists,
   `:200/:408`); the quota/cascade/export/setter/pause pattern is two
   rows per masked host (`menu-host` + `undo-picker`, `:470-660`).

### 2.5 The ruled posture and the UX plan

The operator's #2154 ruling (issue comment, 2026-12-21): "my rule
covers the series pause editor also, and it also covers any other
popovers you find or create in the future. That this is to be a
general rule, so there is consistent behaviour for all UI elements of
a specific type." The capture dialog's keyboard posture is therefore
ruled; only the work is unscheduled (issue #2157). The governing UX
journey plan is `.artifacts/plans/2026-11-14-capture-search-ux-plan.md`
(US-1/S1-S3 open/type/Return-commit, US-2/S1 Escape-dismiss) — cited
with NO row change (§7).

## 3. Decisions (binding)

1. **The mechanism is the flow-modal idiom — a structural,
   scope-level truncation, not a list of swallowed keys.** Add
   `ContextId::CaptureDialog` and arm it exactly as the flow-masked
   twins are armed:
   - a. `src/actions.rs`: the variant **after `SeriesPause`**
     (`:124`, the fielded-popover family's tail — the type rule's
     fourth member) with the total-mask doc comment naming #2157 and
     the ruling; `name()` gains `Self::CaptureDialog =>
     "capture-dialog"` beside `:208`.
   - b. `src/surfaces.rs`: `FlowTag::Capture` LEAVES the `_ => &[]`
     arm — `scope_head()` declares
     `&[ContextId::CaptureDialog, ContextId::ViInsert, ContextId::Global]`
     (a dedicated arm beside `BoardColorPick`'s, `:528-535`). This is
     what the census row demands ("armed by the DECLARED
     `Flow::Capture` head") and it serves every real state through the
     chain walk (`keyscope.rs:283-292`).
   - c. `KeymapShell.capture_dialog: bool` in `src/shell.rs` (the
     struct's home — stage-3 measured 2026-12-22: this item cited
     `src/keyscope.rs`, but its `:112-119` range is shell.rs's
     `series_pause` field; the field lands after `series_pause`, the
     mirror-spelling doc) + the boolean FALLBACK arm in
     `scope_stack` — placed in the
     flow-mirrored group's tail (after the `review_walk` arm at
     `:310-314`, before `notification_surface` at `:315`), returning
     `crate::surfaces::FlowTag::Capture.scope_head().to_vec()`. It is
     NOT a sixth member of `independent_popover_mask_arm` — capture is
     flow-backed, not an independent popover. The arm serves the
     legacy synthetic states (the T-S1 checklist pattern, `:285-296`).
   - d. `src/keymap/presets.rs`: `masks()` gains
     `ContextId::CaptureDialog` (after the `SeriesPause` entry
     `:147-155`, with the type-rule comment) AND `MODAL_DISMISS_ROWS`
     (`:496`) gains
     `(ActionId::ModeNormal, ContextId::CaptureDialog, &["Escape"])` —
     the RecurEditor spelling (`:499-501`). **This row is the Escape
     face's whole fix**: masked heads starve unbound strokes, so
     without it the dialog becomes inescapable by keyboard and the
     reachability inventory (`HARNESS_EXEMPTIONS` empty) plus the
     existing Escape journey (`focus_restore_and_board_interaction_journeys.rs:203-209`)
     go RED as a REGRESSION. The issue's "the Escape face needs no new
     arm" holds in the arm sense — no new pre-resolver arm; the row is
     shared keymap data re-binding the route that already exists
     (`ModeNormal` → settle → `close_capture`, §2.2).
   - e. `src/adapter/sync.rs`: the mirror pull
     `self.shell.capture_dialog = self.view_state.chain_has_flow(|flow|
     matches!(flow, crate::view_state::Flow::Capture))` beside the
     series-pause mirror (`:2456`; the palette precedent's
     chain-wide truth, `:2403-2406` — a child level on the chain top
     must not unmask), and `popover_walk_arms` (`:793-805`) gains
     `window.get_capture_open()` in its open-bits list. The bare-Tab
     pair is then claimed ahead of the resolver and dispatched through
     the shared `step_mask_walk` clamp (#2090's law: "the clamp is the
     containment mechanism" — without the arm the mask alone does NOT
     close the Tab face: the unbound Tab still traverses natively and
     the D20 flip still leaks; bite B3 pins this).
2. **No Emacs Ctrl+g twin.** `emacs_has_ctrl_g_dismiss` stays false for
   capture — no `EMACS_MODAL_DISMISS_ROWS` entry. Precedent: the whole
   fielded-popover class dismisses on Escape only (none of the five
   landed members has a Ctrl+g route), and the `ModeNormal` twins
   `DueEditor`/`DescriptionEditor` carry no Ctrl+g either (only
   `RecurEditor` does). Adding Ctrl+g would ADD a key to the dialog's
   own vocabulary beyond the ruled posture; not this chunk.
3. **No new `ActionId`.** The dismiss row reuses `ModeNormal`; the walk
   arm reuses `NavNextControl`/`NavPrevControl` through
   `popover_walks` — the ids are the existing families' (the #1446
   plan's law). The registry dump is therefore untouched.
4. **The dialog's own grammar is untouched**: the commit-and-continue
   Return stays the field's own `accepted` (bare Return is unbound in
   `[CaptureDialog]` — the resolver's Unhandled tail yields to the
   focused widget's raw-key half); the capture-target dropdown's keys
   ride the chain-independent `dropdown_ladder_declines` arm
   (`sync.rs:746-762`); typed text rides the monopoly.
5. **Supersedes nothing.** Unlike the setter (whose #2090 decision 3
   had rejected a masking head), no recorded decision rejects a
   capture mask; the census rows have anticipated it since #2154.

## 4. Tasks — commits in order (ONE commit), the whole allowed diff, the proof protocol

Stage 2 lands exactly one commit:
`fix(ui): the capture dialog takes the keyboard over while it is open (#2157)`
(the legs and the arms together; the commit body carries §4's RED/GREEN
evidence verbatim + the bite REDs + the gate summaries + the snapshot
regeneration note). Allowed files — NOTHING else:
`src/actions.rs`, `src/surfaces.rs`, `src/keyscope.rs`,
`src/keymap/presets.rs`, `src/adapter/sync.rs`,
`tests/journeys/m3b_overlay_stacking_journeys.rs`,
`tests/inventory/fielded_popover_mask_census.rs`,
`tests/inventory/modal_dismiss_reachability.rs`,
`tests/inventory/overlay_host_stacking_inventory.rs`,
`tests/inventory/snapshots/structural__keymap_snapshots__resolved_preset_keymaps.snap`
(regenerated), `docs/widget_interactions.org` (the capture rows' posture
notes — see below). NO `ui/` file.

**RED first** (on the un-edited tree, uncommitted, gated targeted runs —
each RED is the ruled posture failing, not a weakening: the pinned
"today" behaviour is the defect the operator ruled against):

- R1 `us4_s2_the_menu_chord_over_the_armed_capture_is_inert` — open
  capture (`CaptureQuick`, field focused), stroke `Ctrl+Shift+m`
  through the driver; assert the menu did NOT open
  (`!KeyboardState.menu_open`) and the dialog still holds. RED today:
  the chord resolves over `[ViInsert, Global]` and the menu opens
  stacked over the armed dialog (§2.2). Fixture and stroke plumbing
  mirror the sibling legs in the same file (the setter's
  `us4_s2_*` journeys — `run_with_preset`-style harness or the
  journey harness the file already uses).
- R2 `us4_s2_bare_space_after_a_raw_tab_over_the_armed_capture_never_completes_the_beneath_task`
  — seat the Today walk cursor (`NavLastItem`-style, the timer plan's
  §2.1 protocol), open capture, press raw `Tab` (focus leaves the
  field), press bare `Space`; assert NO engine command drained and the
  dialog still holds. RED today: the D20 pull flips to Normal and
  `TaskComplete` completes the walk-focused task beneath (`:732`).
  (Stage-3 measured 2026-12-22: the RED mechanism is §2.2's corrected
  focus-walk face, not a D20 flip — the walk leaked out of the dialog
  and the next bare stroke reached the beneath surface, closing the
  armed dialog; the landed legs pin the walk containment per hop plus
  the beneath-outcome asserts.)
- R3 `us4_s2_bare_return_after_a_raw_tab_over_the_armed_capture_never_opens_the_beneath_editor`
  — same fixture, bare `Return` instead of Space; assert no
  habit-editor open beneath (the view does not flip; no editor
  command/effect drained) and the dialog still holds. RED today:
  `HabitEdit` Return (`:312`) opens the editor beneath (the timer
  plan's DIAG2111R face). (Stage-3 measured 2026-12-22: same §2.2
  correction — beneath verbs cannot resolve beneath capture; the
  landed leg pins the walk containment and, on the mask-walk field
  landing, the dialog's own accept taking the Return — the empty
  draft never reaches the commit, the pause twin's shape; the
  beneath editor never opens and the view never flips.)
- R4 unit pins (`--lib`, keyscope tests): `capture_dialog_arms_its_masking_scope_head`
  (boolean form: `KeymapShell { capture_dialog: true, view:
  Some(ContextId::Today), ..default }` → `[CaptureDialog, ViInsert,
  Global]`) and `the_capture_chain_declares_its_masking_head` (chain
  form: `chain = &[FlowTag::Capture]`, default shell → the same
  triple). RED today: no variant, no boolean — they do not compile
  until the arms exist, so stage 2 writes them against §3.1's shapes
  FIRST, confirms RED by compilation failure + the first Green-ward
  run, then lands the arms (the compilation RED is the honest proof
  the pin is new surface; the two sibling pins at `keyscope.rs:1572/:1591`
  are the shape).

Then GREEN: the §3.1 arms (a-e), the flips below, and the journeys
pass. Then the flips (already-green tests whose pinned truth changes —
each amendment is the ruled posture, never a weakening):

- F1 `surfaces.rs:1131` — the Capture assertion joins the declared
  masking modals (the head triple); `EditDate` and `Flow::None` stay
  empty (their pins untouched).
- F2 `fielded_popover_mask_census.rs` — `HEAD_ROWS`:
  `("Capture", FlowHead::DeclaredEmpty)` →
  `("Capture", FlowHead::Masked(ContextId::CaptureDialog))`; update the
  two comments (`:389-397` "empty today" note and the `:461-462`
  "#2157/#2158 chunks flip" doc — `EditDate` remains the declared-empty
  pin for #2158). The census then enforces all three presets' masks
  carry the context (its `:680-690` loop).
- F3 `modal_dismiss_reachability.rs` — `classify_flow_tag`:
  `FlowTag::Capture` moves from the `NonMaskingOverlay` arm to
  `MaskingModal` (`:78-100`); `scope_stack_over_board`'s Capture arm
  (`:350-353`) additionally sets `shell.capture_dialog = true` so the
  oracle exercises the fallback arm too (byte-equal result — the chain
  walk returns the declared head either way). `dismiss_actions`
  (`:283-286`) and the empty exemption ledgers stay untouched — the
  head row (§3.1d) is what keeps `inventory_modal_surfaces_arm_context_head_with_dismiss_binding`
  and the live-harness probe green.
- F4 `overlay_host_stacking_inventory.rs` — add the capture-host pair
  (the export-dialog twin's wording, `:520-545`):
  `("capture-host", "menu-host", "ExclusiveByMask", …)` and
  `("capture-host", "undo-picker", "ExclusiveByMask", …)` — the mask
  truncation retires the menu-over-capture and undo-picker-over-capture
  chord routes.
- F5 the snapshot
  `tests/inventory/snapshots/structural__keymap_snapshots__resolved_preset_keymaps.snap`
  — regenerate (`INSTA_UPDATE=always` through the memory gate, recorded
  in the commit body): each preset's section gains the `capture-dialog`
  context block with the single `Escape → task.mode.normal` row (the
  context appears because the head now BINDS a row — the setter twins'
  "snapshots byte-identical" note does not apply here; this is the
  #1742-family change class).

Then the bite proofs (single reverts on a THROWAWAY basis, restored
byte-exact after each — `git status --short` clean between proofs;
quote each RED):

- B1 revert the `masks()` entry → R1 RED + F2's masks-list assertion
  RED + the F4 rows RED (the chord resolves again).
- B2 revert the `scope_head()` declaration (Capture back to `_`) →
  `inventory_flow_tag_classification_matches_scope_head` RED (a
  MaskingModal classed tag declaring empty) + the chain-form pin RED.
- B3 remove the `popover_walk_arms` capture bit → R2/R3 RED again (the
  unbound Tab traverses natively, the D20 flip leaks — the mask alone
  does not contain Tab; #2090's law).
- B4 remove the `MODAL_DISMISS_ROWS` entry → the reachability
  inventory RED (`NoReachableDismissBinding` for Capture in all three
  presets + the live-harness Escape probe) + the
  `focus_restore` Escape journey RED (inescapable dialog = regression,
  the proof the row is load-bearing).
- B5 remove the mirror pull (`sync_view_context`) → the boolean-form
  pin R4a RED (the synthetic-state fallback starves).
  (Stage-3 measured 2026-12-22: NO RED exists at that layer — the pin
  sets the boolean directly and real states arm through the chain walk
  byte-equal; the pull stays as defense-in-depth.)

**Docs**: `docs/widget_interactions.org` — the capture rows' posture
notes follow the chunk-2/3 pattern (the settle-table rows at `:674-675`
name the popovers whose chord faces their own total masks already
block — "the capture dialog (#2157)" joins those lists; the P4 pair
note at `:628-629` and the unit list at `:719-720` gain the mask
half-sentence). Minimal, mechanical, same commit.

## 5. Named tests (exact)

New (RED first, §4):
- `journey_suites` → `m3b_overlay_stacking_journeys.rs`:
  `us4_s2_the_menu_chord_over_the_armed_capture_is_inert`,
  `us4_s2_bare_space_after_a_raw_tab_over_the_armed_capture_never_completes_the_beneath_task`,
  `us4_s2_bare_return_after_a_raw_tab_over_the_armed_capture_never_opens_the_beneath_editor`.
- `--lib` keyscope: `capture_dialog_arms_its_masking_scope_head`,
  `the_capture_chain_declares_its_masking_head`.

Amended (flips, §4 F1-F5): `surfaces.rs::scope_head_declares_the_masking_modals_and_nothing_else`;
`fielded_popover_mask_census.rs` (HEAD_ROWS row + comments);
`modal_dismiss_reachability.rs::inventory_flow_tag_classification_matches_scope_head`
(class move) + its synthetic-stack Capture arm; `overlay_host_stacking_inventory.rs`
(two new ExclusiveByMask rows); the `resolved_preset_keymaps` snapshot.

Keep-green (named so stage 3 verifies them as no-regression claims):
- `focus_coverage.rs::capture_walk_stays_inside` (`:1791`) — the walk's
  observable behaviour is unchanged (the mask walk grab visits the same
  2 stops, mirrored); it stays GREEN both without (native traversal)
  and with the arm, and is NOT a bite proof for B3 (the beneath-verb
  journeys R2/R3 are). (Stage-3 measured 2026-12-22: the test has been
  `#[ignore]`d since #563e9df6d, 2026-11-06, citing #668 — it stays
  ignored, untouched; backlog #2239.)
- `focus_restore_and_board_interaction_journeys.rs:203-209` — the
  Escape-discard focus-origin journey stays GREEN via the head row.
- `batch3a1_pickers_create_schedule_journeys.rs` US-51 capture journeys
  and `view_state.rs`'s commit-and-continue unit tests (`:6181-6194`) —
  callback-driven, unaffected.
- The reachability inventory's Capture probe (live harness, three
  presets) — stays GREEN only through §3.1d.

Every key claim in the PR names one of the above.

## 6. Goldens and keymap snapshots

- Keymap snapshots: `structural__keymap_snapshots__resolved_preset_keymaps.snap`
  changes exactly by F5 (three `capture-dialog` context blocks, one per
  preset — Escape → `task.mode.normal`). `structural__keymap_snapshots__registry.snap`
  is UNCHANGED (no new ActionId; `TaskMoveCancel`/`ModeNormal` registry
  `contexts` fields are menu-availability lists, untouched);
  `projected_hint_bindings_per_preset` (`keymap_snapshots.rs:136-179`)
  is UNCHANGED (it projects the Board chain and the Menu/Palette stops
  only — a new mask context touches none of its assertions).
- Golden PNGs / atlas sidecars: **none change — measured, not assumed**:
  the allowed diff contains NO `.slint` file (§4), so no accessible
  element is added, removed or renamed (the atlas-sidecar law has no
  trigger), and nothing renders differently (the mask is keymap-layer
  state; the walk grab moves no pixel at rest). The PR is NOT
  render-held; it is keyboard-held (§1). Stage 2 runs the WHOLE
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
  `tests/journey_suites.rs:99/:104` wires the m3b journeys AND
  `modal_dismiss_reachability` into `journey_suites`):
  `scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint
  --test journey_suites -E 'test(<name>) | test(<name>)'` for the
  journeys and the reachability inventory; `scripts/memory-gate.sh
  cargo nextest run -p taskboard-ui-slint --lib -E 'test(<name>)'` for
  the pins and the `surfaces.rs` unit test; the census/stacking
  flips run
  `scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint
  --test structural -E 'test(<census name>)'`.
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
  appended arms with distinguishing tokens, so the risk is low, but the
  scan runs anyway; quote the lines).
- **UX journey law statement**: the user-visible keyboard posture cites
  the accepted plan `.artifacts/plans/2026-11-14-capture-search-ux-plan.md`
  (the capture dialog's own journey plan; the landed members cite their
  flow plans the same way — the #2154 chunk cited the recurrence-family
  plan with NO row change). This chunk claims NO journey-step row: the
  dialog's own steps (US-1/S1 open, S2 type, S3 Return-commit,
  US-2/S1 Escape-dismiss) keep every outcome cell; the ruled posture
  governs keys that were never journey rows (chords, the Tab-flip
  verbs) — the #2154 precedent verbatim ("its rows describe the
  editor's own open/type/commit/cancel flow… cited, no row change").
  Gate baseline recorded on THIS tree (planner run 2026-12-22 17:17
  CET): `bash scripts/ux-coverage.sh
  .artifacts/plans/2026-11-14-capture-search-ux-plan.md --gate
  --root .` → `checks: 69, FOUND: 24, MISSING: 32, AMBIGUOUS: 13,
  BOUND: 0, INVENTORY-MISS: 0, WAIVED: 0, UNNOMINATED: 0` (exit 1 —
  informational). **Stage 2 re-runs the gate and leaves the count
  lines byte-identical** (the chunk changes no journey wiring the
  scanner reads). This plan itself is NOT a ux-coverage input (the
  gate exits 2 on dispatch plans).

## 8. Sibling overlap and cut order

- The two sibling lanes (a gate-script planner; a test-helper review)
  touch no keymap surfaces; the queued PRs and #2228 (button padding,
  `ui/widgets/text-button.slint` + probe files) are disjoint from this
  chunk's allowed files (§4). No rebase-first gate applies (no stacked
  sibling in front of this branch); stage 2 still fetches
  `origin/main` first and rebases if it moved (the commit-hygiene law
  makes each commit standalone, so a rebase is clean or loudly
  conflicted).
- The inventories this chunk edits (`fielded_popover_mask_census`,
  `modal_dismiss_reachability`, `overlay_host_stacking_inventory`) were
  written by PR #2188 ON `main` — no open branch extends them.
- If a sibling PR lands mid-chunk and touches an allowed file (none is
  known to), STOP, rebase onto fetched `origin/main`, re-verify the
  §2 coordinates, and report the drift to the dispatcher before
  continuing.

## 9. Mutation hand-off note (accept-list inventory)

Per the 2026-12-16 operator ruling, stage 2 and stage 3 never run
`cargo mutants`. Hand-off note for a future dedicated mutation chunk:
the new surface is five small predicates/data entries — the
`scope_head()` arm (survivors would be caught by the flipped
classification test), the `masks()` entry, the boolean ladder arm, the
`popover_walks` list bit, and the `MODAL_DISMISS_ROWS` row. Natural
accept-list candidates are the const `name()` arm (a literal mapping)
and the census table cells (data, pinned by the scans themselves).
`cargo mutants --list` (a listing, not a run) stays allowed for
coordinates.

## 10. Explicit non-goals and filed findings

- The date editors' masks (#2158 — the type rule's remaining
  `DeclaredEmpty` member, `EditDate`) — untouched; its census row stays
  `DeclaredEmpty`.
- The focus overlay's Return route (#2190) — a different surface,
  awaiting the operator's ruling; nothing here touches it.
- No Emacs Ctrl+g for the capture dialog (§3.2); no pointer-path
  change; no `.slint` change; no new `ActionId`; no journey-row
  amendment (§7).
- Filed findings: none new — the issue's premise checked out on every
  point I could measure. One PRECISION is commented on #2157 (not a
  contradiction): "the Escape face needs no new arm" is true for
  pre-resolver arms, but the mask makes the head's dismiss ROW
  load-bearing (§3.1d) — without it the dialog is inescapable by
  keyboard and the reachability inventory + the existing Escape journey
  regress. The plan's §3.1d lands that row.

## 11. Needs a ruling

**None.** The change is mechanical under the #2154 type rule: the
posture is the ruled letter (no key reaches beneath; the dialog's own
keys work), every arm follows an existing twin (the flow-modal head
declaration per the census's own row comment; the boolean fallback per
the T-S1 checklist; the walk arm per `popover_walks`; the dismiss row
per `MODAL_DISMISS_ROWS`' RecurEditor spelling, which the empty
`HARNESS_EXEMPTIONS` ledger effectively mandates), and the one
vocabulary choice (no Ctrl+g) follows the fielded-popover class's
unanimous precedent. The issue's fix shape named "no new arm" for
Escape — this plan honours it in the arm sense and adds the head's
keymap row instead, which is the same spelling the flow-masked twins
use; that is a premise precision, recorded in §10, not an open design
question.

## 12. Stage prompts (paste-ready)

### 12.1 Stage 2 — implementation

```text
You are the stage-2 IMPLEMENTER for #2157 in worktree
/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-capture-dialog-key-mask-2026-12-22
(branch fix/capture-dialog-key-mask-2026-12-22). Read, in order:
/var/tmp/tbdisp-verify/AGENT-RULES.md,
.artifacts/templates/stage-digests/implementer.md, the plan
.artifacts/plans/2026-12-22-capture-dialog-key-mask-plan.md
(every section normative), AGENTS.md.

0. THE CWD LAW: the shell's cwd RESETS between commands. EVERY command
   starts `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-capture-dialog-key-mask-2026-12-22 && …`
   — no exceptions. Read files by absolute path under the worktree.
   This chunk does NOT run scripts/worktree-doctor.sh and does NOT
   recreate the worktree (the dispatcher owns it); if the worktree is
   missing or anomalous, STOP and report.

1. FIRST `git fetch origin --prune`; rebase onto fetched origin/main if
   it moved (no stacked sibling is expected). Re-verify every plan
   file:line before editing — the SHAPES cited are the contract, not
   the numbers.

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
   (R1-R3 journeys in tests/journeys/m3b_overlay_stacking_journeys.rs,
   R4 unit pins in src/keyscope.rs's test module) FIRST, RED on the
   un-edited tree with targeted uncommitted gated runs — journeys:
   scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint
   --test journey_suites -E 'test(us4_s2_the_menu_chord_over_the_armed_capture_is_inert) | test(us4_s2_bare_space_after_a_raw_tab_over_the_armed_capture_never_completes_the_beneath_task) | test(us4_s2_bare_return_after_a_raw_tab_over_the_armed_capture_never_opens_the_beneath_editor)'
   pins: scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint
   --lib -E 'test(capture_dialog_arms_its_masking_scope_head) | test(the_capture_chain_declares_its_masking_head)'
   (the pins RED by compilation until the §3.1 arms exist — quote the
   failure). Then the §3.1 arms (actions.rs variant + name; surfaces.rs
   declared head; keyscope.rs boolean + fallback arm; presets.rs masks()
   entry + MODAL_DISMISS_ROWS row; sync.rs mirror pull + popover_walk_arms
   bit), then GREEN on all five legs, then the §4 F1-F5 flip amendments,
   then the §4 bite proofs B1-B5 (single throwaway reverts, restored
   byte-exact, each RED quoted, git status clean between proofs).

4. Snapshot regen (F5) is INSTA_UPDATE=always through the memory gate,
   recorded in the commit body; ONLY the resolved_preset_keymaps snapshot
   may change — the registry snapshot and the projected-hints test stay
   byte-identical (§6); any other snapshot or golden change STOPS the
   chunk (report to the dispatcher).

5. GATES (§7, all of it): the whole UI-crate suite
   scripts/run-quality-gates.sh cargo nextest run -p taskboard-ui-slint
   --no-fail-fast; then scripts/run-quality-gates.sh cargo nextest run
   --workspace; cargo test --doc --workspace (gated); the --preflight
   fmt and deny checks; the dupscan
   python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10
   (pass = exit 0, no counted: line above 0 — quote the lines); the UX
   gate re-run bash scripts/ux-coverage.sh
   .artifacts/plans/2026-11-14-capture-search-ux-plan.md --gate --root .
   with the §7 baseline counts byte-identical.

6. ONE commit: `fix(ui): the capture dialog takes the keyboard over
   while it is open (#2157)` — the commit body carries the plan §4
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
You are the stage-3 REVIEWER for #2157 in worktree
/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-capture-dialog-key-mask-2026-12-22
(branch fix/capture-dialog-key-mask-2026-12-22). Read, in order:
/var/tmp/tbdisp-verify/AGENT-RULES.md,
.artifacts/templates/stage-digests/reviewer.md, the plan
.artifacts/plans/2026-12-22-capture-dialog-key-mask-plan.md
(every section normative), AGENTS.md.

0. THE CWD LAW: every command starts `cd
   /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-capture-dialog-key-mask-2026-12-22 && …`.
   No worktree-doctor, no worktree recreation.

1. DISCIPLINE: identical to stage 2's §2 (memory gate on every cargo
   call; the full suite only through run-quality-gates.sh; no coverage
   trio; no mutants; no --no-verify; no push beyond what PR-open
   requires below; never touch main).

2. Verify the landed state against the plan §4: the diff touches ONLY
   the allowed files; the RED/GREEN/bite evidence is in the commit
   body; the named tests of §5 exist and pass (re-run the three
   journey legs + two pins through the memory gate); the snapshot
   delta is exactly F5; no golden file moved; the keep-green set of §5
   is green; the UX-gate counts are byte-identical to §7's baseline;
   the dupscan passes (quote the lines).

3. Keyboard-review readiness (the merge class is HELD): every key
   claim in the PR names a test — check each claim in the PR body
   against §5's list; the PR body carries the ruled posture (#2154
   ruling quote), the mechanism summary, the snapshot delta with its
   cause, and the HELD note for the operator's keyboard review.

4. Open the PR: title `fix(ui): the capture dialog takes the keyboard
   over while it is open (#2157)`; body ends `Closes #2157` (the
   chunk's own issue ONLY — name #2158/#2190 related, untouched by
   this PR, with no close keyword). PR-open is this stage's LAST
   action: CI watch, teardown and at-merge closures are the
   dispatcher's (docs/agent_dispatch.org). Do NOT remove the
   worktree; do NOT run the coverage trio; do NOT run cargo mutants.

5. Report to the dispatcher: the PR number + URL; the verification
   results (each §2 item, pass/fail); any plan deviation found; any
   issue filed or commented.
```

### 12.3 PR title, merge class, closes line

- Title: `fix(ui): the capture dialog takes the keyboard over while it is open (#2157)`
- Merge class: **HELD** — keyboard-interaction PR, held for the
  operator's keyboard review after it opens (every key claim backed by
  a named test, §5); no golden changes, so no render hold.
- Closes line: `Closes #2157`. Related, untouched by this PR: #2158
  (the date editors), #2190 (the focus overlay's Return route, awaiting
  a ruling) — named WITHOUT any close keyword.
