# [Plan] The Focus Overlay's Note Commit Gets a Keyboard Route (#2190)

- **Date**: 2026-12-22
- **Kind**: single-chunk implementation plan (three-stage dispatch:
  planning → implementation → review) for issue #2190 — the
  concentration overlay's quick-note commit funnel
  (`focus-note-accepted`) has no keyboard route.
- **Branch / worktree**: `fix/focus-note-commit-keyboard-route-2026-12-22`
  at
  `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-focus-note-commit-keyboard-route-2026-12-22`,
  created from `origin/main` `02073809cbef8b48b0de442b3b0d2567e1f14275`
  (#2154). Every `file:line` below was read at that commit in that
  worktree.
- **Status**: READY EXCEPT ONE OPERATOR RULING — the plan's
  recommended shape (Option A) is fully specified and dispatchable
  the moment the operator picks it (§12); Options B and C are spelled
  as alternatives. Per the `needs-design` label, stage 2 must not
  start before the ruling.
- **Cited UX journey plan (accepted)**:
  `.artifacts/plans/2026-11-14-capture-search-ux-plan.md` — US-7/S2
  (the focus overlay's note commit is an accepted capability) and
  W-6 (the seam wiring). Gate measured 2026-12-22 at `02073809c` (§8).
- **Origin documents**: `.artifacts/plans/2026-10-31-pomodoro-focus-plan.md`
  (the #496 origin — D-F9 vs D-F10, the recorded contradiction §2
  below); `.artifacts/plans/2026-12-21-text-field-paint-sites-plan.md`
  §1b/§3 (the #2114 plan whose leg staging measured the dead funnel,
  on `main` since PR #2196).

## 1. Premise check — every issue claim re-measured at `02073809c`

| # | Issue claim | Verdict | Measured at |
|---|---|---|---|
| 1 | The funnel is wired to exactly one trigger: the note field's `accepted()` (`focus-overlay.slint:181` → `app-window.slint:2719` → `on_focus_note_accepted`, `src/adapter/seams/focus.rs`) | TRUE, lines moved. The field block starts at `crates/taskboard-ui-slint/ui/compositions/focus-overlay.slint:181`; the `accepted()` wiring is at `:186` (`accepted() => root.note-accepted();`). The app-window wiring is at `crates/taskboard-ui-slint/ui/app-window.slint:2724` (`note-accepted() => root.focus-note-accepted();`; the issue's 2719 was measured before the #2114 leg landed). The seam is `crates/taskboard-ui-slint/src/adapter/seams/focus.rs:44-65`. The one-trigger claim holds: no other call site invokes the seam except the #2114 leg's test-only `invoke_focus_note_accepted` (`tests/journeys/m3b_overlay_stacking_journeys.rs:4121,4143`) and the seam inventory pin (`tests/inventory/seam_inventory.rs:286`). | read |
| 2 | `ContextId::FocusMode` binds Return to `MenuInvoke` (`presets.rs`, the #496 block: "Return starts the selected task") | TRUE in all three presets: `crates/taskboard-ui-slint/src/keymap/presets.rs:1055` (Standard, inside the #496 comment block `:1046-1048`), `:1765` (Emacs), `:2104` (Vi). `FocusMode` is a total mask (`presets.rs:123` in every preset's `masks()`). | read |
| 3 | The keymap consumes the stroke before the focused field's `accepted` | TRUE. `app-window.slint:768-771`: `key-root := FocusScope { capture-key-pressed(event) => root.intercept-key(...) ? accept : reject }` — capture-phase tunneling visits the focused item's ancestors before the focused element itself, and an accept consumes the event (`:755-757`'s comment states the law). The resolver's `Resolution::Action` arm consumes (`src/adapter/sync.rs:511-560`); only `Resolution::Unhandled` yields to the focused widget (`sync.rs:599-607`, final `false`). | read |
| 4 | Measured: typed text paints, a Return stroke routes NOTHING to the accept seam (engine drains zero commands); "with switcher rows present the stroke would start the selected task instead" | TRUE for the funnel (zero commands) and **CORRECTED — stronger**: the stroke routes nothing AT ALL, with or without switcher rows. `route(MenuInvoke)` lands `UiEffect::InvokeSelected` (`src/router.rs:1713`), whose arm (`src/adapter/effects.rs:149-167`) checks palette → picker → menu-entry → else `apply_close_menu`; under FocusMode the menu is closed and the switcher cursor lives in `Flow::FocusMode { selected }`, not the shell, so every arm declines and `apply_close_menu` (`effects.rs:653`) is presentation-only hygiene on a closed menu. The #496 comment's "Return starts the selected task" (`presets.rs:1046-1048`) documents a binding whose effect arm was never implemented — the switcher's arrows arm exists (`effects.rs:333-346`) but no invoke arm. **The issue's parenthetical is false**: Return is consumed-and-inert in every FocusMode state today. | read |
| 5 | The seam doc describes a funnel no key can reach | TRUE: `focus.rs:40-43` ("clears the buffer and KEEPS the overlay open (rapid-fire capture semantics…)"). The footer hint the UI itself renders promises the same dead funnel: `focus-overlay.slint:198` ("Return notes into the inbox and stays open · Escape closes the overlay"). | read |
| 6 | The capture overlay's twin funnel works because `begin_capture` arms `Mode::Insert` (which masks the view context) while `open_focus_mode` arms no mode | TRUE as to the arming facts, FALSE as to the mechanism. `begin_capture` pushes `SetMode(Mode::Insert)` (`src/view_state.rs:3554`); `open_focus_mode` pushes only `RefreshNow` (`view_state.rs:3603-3608`). But insert arming is NOT what delivers Return to the capture field: `Flow::Capture`'s scope head is DECLARED EMPTY (`src/surfaces.rs:489` — the `_ => &[]` arm; the census pins it `Capture → DeclaredEmpty`, `tests/inventory/fielded_popover_mask_census.rs:475`), so the capture chain is `[ViInsert, Global]` with Return bound NOWHERE → `Resolution::Unhandled` → yield → the field's `accepted` (`ui/compositions/capture-overlay.slint:50` → `app-window.slint:2410` → `src/adapter/seams/board.rs:593-594`). The focus overlay's chain is `[FocusMode, ViInsert, Global]` (`surfaces.rs:511`; `src/keyscope.rs:301-304` returns it regardless of the mode), so **insert-arming the focus overlay would NOT fix the funnel while the head binds Return**. The capture idiom's Return-commit works because its head binds NOTHING — exactly the fielded-popover family idiom (`MODAL_DISMISS_ROWS`, `presets.rs:496+`, binds dismissal keys only; the recur editor's six `accepted` fields and the series-pause editor's field commit through the same yield). | read |
| 7 | The palette block documents the idiom verbatim | TRUE: `presets.rs:1036-1039` ("Return is bound in the head context so the capture layer consumes it before the field's `accepted` — Activate is jump-to"). The palette is the one masked fielded surface where the head DOES bind Return, with a recorded reason: its field has no commit semantics — typing is the whole interaction. The focus overlay's field HAS commit semantics (the funnel + the hint). | read |
| 8 | (implied) the census's classification | MEASURED: the census classifies the focus overlay **`fielded: false`** — `tests/inventory/fielded_popover_mask_census.rs:431-435` ("The focus overlay: not fielded, masked by the flag"). Side A classifies `focus_overlay` as a masked flag (`:70-73`); HEAD_ROWS pins `FocusMode → Masked` (`:474`). See §12 for what this does and does not decide. | read |

No premise was invented; every correction above is cited to a line read
at `02073809c` in this worktree.

## 2. Measured reality — the full mechanism at `02073809c`

**The scope stack.** `keyscope::scope_stack` (`src/keyscope.rs:274`)
returns `[FocusMode, ViInsert, Global]` whenever
`shell.focus_overlay` is armed (`:301-304`), via
`FlowTag::FocusMode.scope_head()` (`src/surfaces.rs:509-511`). The arm
returns before the mode arms at the function's tail, so the stack is
mode-independent: while the note field holds focus and the intercept's
mode-flip arm has flipped the shell to Insert (`sync.rs:415-427` —
`text_focus > 0 && mode != Insert` flips, no flow exclusion), the
chain's HEAD is still `FocusMode` and the head's bindings still win.

**Where Return is bound for FocusMode.** Three rows, one per preset
(`presets.rs:1055`, `:1765`, `:2104`). The head also binds Escape →
`FocusModeToggle` (`:1047` etc. — one stroke closes the overlay while
typing or not; the #496 origin's D-F10 two-stage "Escape leaves insert
first" never landed, and the rendered hint documents the one-stroke
close — no defect claimed, noted as context for §12).

**The order of delivery.** `app-window.slint:755-771`: the window's
single key path — `forward-focus: key-root` and the root FocusScope's
`capture-key-pressed`, whose accept consumes the event before any
focused element sees it. `on_intercept_key` → `Adapter::intercept`
(`sync.rs:373`) → `intercept_inner` (`sync.rs:386`): walk-reentry
guard → stroke mint → editor-rest facts → the mode-flip arm
(`:415-427`) → the printable monopoly (`:441-452`, predicate
`keyscope.rs:458-470`: Insert + text focus + no chord + printables and
Space ONLY — Return never declines) → editor-Normal arm →
`editor_scope_arm` / `special_scope_arms` (`sync.rs:811+`: the
switcher flyout, dropdown ladders, timer-setter dismissal/walk, the
fielded-popover Escape-dismissal and Tab-walk arms — none claims
Return) → `sync_view_context` → `chain_with` → the activation
reservation (`:476-495` — activation stops and toolbar segments, not
TextFields) → `resolver.feed`. Under FocusMode the chain's head binds
Return, so the resolver answers `Action(MenuInvoke)` and the Action
arm consumes (`:511-560`); the field's `accepted` cannot fire.

**What MenuInvoke then does (today).** `router.rs:1713` →
`UiEffect::InvokeSelected` → `effects.rs:149-167`: palette arm (not
armed), `picker_selected` (`shell.rs:530-536`, the undo picker — not
armed), `selected_entry` (`shell.rs:510-516`, the closed menu — None),
else `apply_close_menu` (`effects.rs:653`) — a presentation-only
hygiene pass on an already-closed menu. Zero commands, zero UI change;
the stroke is consumed. This is why the measured engine drain is empty
in every FocusMode state, and why the #496 comment's switcher-start
claim is unimplemented grammar, not working code.

**The seam and its consumers.** `on_focus_note_accepted`
(`focus.rs:44-65`): empty-trimmed buffer → no-op return (overlay stays
as-is); non-empty → `FlowOutcome::Command(StateCommand::CaptureTask {
title, board: None })` + `RefreshNow`, buffer cleared, the mirror
property pushed synchronously (`focus.rs:56-61`, the #2114
LOAD-BEARING clear), outcomes applied, mutation finished. Wired at
`app-window.slint:2724`; declared `pure callback` at `:3017`; pinned
by `seam_inventory.rs:286`; behavior-tested at the seam level by the
#2114 leg F test `the_focus_note_commit_repaints_the_field_empty`
(`tests/journeys/m3b_overlay_stacking_journeys.rs:4083-4153`), which
drives the funnel through `window.invoke_focus_note_accepted()`
because no key can reach it — that window-invoke idiom is exactly the
gap this chunk closes.

**The capture overlay's twin.** `capture-overlay.slint:50` →
`app-window.slint:2410` → `seams/board.rs:593-594` (`commit_capture`).
Reachable because `Flow::Capture`'s head is empty
(`surfaces.rs:489`) — the insert chain binds no Return, the resolver
answers `Unhandled`, `intercept_inner` returns `false`
(`sync.rs:599-607`), and Slint delivers the key to the focused field,
firing `accepted`. The notification fallback cannot intercept Return
(`notification_grammar_stroke`, `keyscope.rs:514+`, classifies only
arrows and the d/e/s/m/c/t/o verb letters) and the editor-Normal inert
consume only covers printables and bare deletion keys — the yield path
to a TextField's `accepted` is total.

**The census.** Side A (`fielded_popover_mask_census.rs:65-128`)
classifies `focus_overlay` masked (the flag + `FocusMode` in every
`masks()` + `scope_stack` heads with it — all true today). Side B
classifies the overlay's host mount **`fielded: false`** (`:431-435`).
The census is a classification net, not an intent oracle — its own doc
says so (`:130-134`: "the census does not — cannot — read intent; the
author classifies").

**The recorded contradiction at the origin.** The #496 origin plan
(`.artifacts/plans/2026-10-31-pomodoro-focus-plan.md`) wrote BOTH
meanings for the same stroke: D-F9 binds "`MenuInvoke` to `Return`
(start the selected task)" (`:456`, ruling table `:582`) and D-F10
specs the quick-note "Commit (`Return`/accepted)" with "Typing
auto-engages `ViInsert` (the capture precedent)" (`:476`). Only D-F9's
BINDING landed (the presets rows); D-F9's EFFECT arm and D-F10's
delivery both never did. One stroke, two recorded intents, zero
working routes — that contradiction is the operator ruling §12 asks
for.

## 3. The whole allowed diff (recommended shape: Option A)

**Recommended shape — one sentence**: the FocusMode head stops binding
Return in all three presets, so — exactly like every other fielded
popover and the capture overlay — the focused note field's `accepted`
owns bare Return through the Unhandled yield, while the overlay's
other keys (Escape/toggle close, arrows walk) are untouched; the dead
"Return starts the selected task" claim comes out of the code and the
keymap documentation snapshot.

The diff is four files, no `.slint` bytes:

1. **`crates/taskboard-ui-slint/src/keymap/presets.rs`**
   - DELETE the three rows `(ActionId::MenuInvoke, ContextId::FocusMode,
     &["Return"])` at `:1055` (STANDARD_S1), `:1765` (EMACS_S1),
     `:2104` (VI_S0B).
   - REPLACE the Standard block's comment `:1046-1048` (the sentence
     "arrows walk the switcher, Return starts the selected task") with
     the corrected grammar statement — roughly: "Escape and the toggle
     stroke close, arrows walk the switcher; the focused note field's
     `accepted` owns bare Return (the fielded-popover family idiom —
     the head binds no Return, the resolver's Unhandled yield delivers
     it), recorded 2026-12-22 (#2190)." The Emacs (`:1754-1755`) and
     Vi (`:2098-2100`) block comments never mention Return — untouched.
   - Expected shape: net deletion of 3 code lines; a 4-6 line comment
     swap. Nothing else in the file.
2. **`crates/taskboard-ui-slint/tests/inventory/snapshots/structural__keymap_snapshots__resolved_preset_keymaps.snap`**
   - Regen (targeted spelling in §5). Three `context: focus-mode`
     sections — `:603` (standard), `:1539` (emacs), `:2083` (vi) —
     each lose exactly the `- sequence: [Return] / action: menu.invoke`
     binding row. **CAUSE, per file: the unbind.** This is the chunk's
     one golden-ledger change. The registry snapshot
     (`structural__keymap_snapshots__registry.snap`) documents the
     ACTION registry, not preset rows — byte-identical.
3. **`crates/taskboard-ui-slint/tests/journeys/focus_coverage.rs`**
   (the overlay's keyboard-journey home; `Mounted = Harness` at
   `:336`, `focus_overlay_fixture` at `:672-690`, the production
   stroke parser imported at `:40` — `use taskboard_ui_slint::keymap::stroke::parse;`)
   - NEW TEST `focus_overlay_return_commits_the_focused_note_field`:
     `focus_overlay_fixture()` → find the field by its a11y label
     "Note" (`Element::is_text_input` filter — the #2114 leg's
     addressing) → `centre` + `click_at` → `type_text("buy milk")` →
     assert the draft paints → `press_stroke(parse("Return"))` →
     `advance_time(0)` twice (the step idiom, `:1039-1049`) →
     `assert_commands(&[StateCommand::CaptureTask { title: "buy
     milk".into(), board: None }])` (StateCommand derives PartialEq,
     `taskboard-domain/src/messages.rs:22`) → assert
     `get_focus_overlay_open()` (the commit keeps the overlay open) →
     assert the field repaints empty (the mirror-clear face).
     **RED first**: on the un-edited tree the Return stroke is
     consumed inertly (§1 premise 4), so `assert_commands` fails —
     expected one `CaptureTask`, drained `[]`. GREEN after the unbind
     (the Unhandled yield reaches the field's `accepted`).
   - NEW TEST `focus_overlay_return_without_field_focus_is_inert`:
     `focus_overlay_fixture()` → `press_stroke(parse("Return"))`
     directly (the field never clicked) → overlay still open,
     `assert_commands(&[])`. Pins the yield's inertness: the unbind
     must not turn no-field-focus Return into a close (Escape is the
     close key) or a task start. GREEN before AND after on Option A —
     this is a guard, not a RED/GREEN proof; it is **Option-A-shaped**
     and flips under Option B (§12). Named without the
     `currently_pins` debt marker because it asserts the desired
     semantics, not a limitation.
   - Test-shape constraints: no text assertions (the typed string
     appears only as the `CaptureTask` payload comparison and the
     field's `value()`, both typed facts); the fixture is the file's
     existing `focus_overlay_fixture` (config-enabled focus + a live
     session, `:672-688`) — NOT a copy of leg F's inline construction
     (`m3b_overlay_stacking_journeys.rs:4083-4102`), keeping the new
     code's twin-distance from the UNCHANGED leg F body out of the
     duplication gate's reach (§4).
4. **Nothing else.** No `.slint` file (goldens byte-identical, §7), no
   census row change (the classification stands; the conditional
   census edit IF the ruling says `fielded: true` is spelled in §12),
   no `view_state.rs`/`sync.rs`/`effects.rs` change (no new arm, no
   new predicate — the yield path already exists and is total, §2),
   no mutation-accepted.txt edit (§6: no pins in the touched files),
   no hint-text change (`focus-overlay.slint:198` becomes TRUE — it
   promised this exact behavior).

**Named tests that prove each claim:**

| Claim | Proof |
|---|---|
| The Return stroke reaches the accept seam | `focus_overlay_return_commits_the_focused_note_field` (RED → GREEN) |
| The unbind does not arm a close/start on no-field-focus Return | `focus_overlay_return_without_field_focus_is_inert` (guard) |
| The preset documentation matches the binding tables | `resolved_preset_keymaps_are_documented` (`tests/inventory/keymap_snapshots.rs:88-107`) after regen — the three focus-mode sections lose the Return row |
| Every other FocusMode key keeps working | the existing suite: `focus_overlay_item_walk_visits_every_row` (`focus_coverage.rs`), the Escape dismissal pins (`tests/inventory/modal_dismiss_reachability.rs` — `FocusMode → [FocusModeToggle, MenuDismiss]`, `:261`), the menu-arrow isolation leg (`tests/journeys/action_menu_arrow_nav_journeys.rs:717-746` — zero commands, overlay stays open), and the seam-level leg F (`m3b_overlay_stacking_journeys.rs:4083-4153`) |
| The census still holds | `fielded_popover_census_side_a_classifies_every_arming_flag` + `side_b` (FocusMode stays in `masks()`; no row moves) |

**Explicit non-goals**: no insert-mode arming change
(`open_focus_mode` stays mode-free — arming Insert would change
nothing, §1 premise 6); no MenuInvoke effect arm (that is Option B's
work); no commit button (Option C's work); no Escape/toggle/arrows
grammar change; no Tab-walk work (#668 stays ignored); no census
reclassification unless the ruling directs it.

## 4. Proof protocol

**RED/GREEN.**
1. RED: on the un-edited tree (worktree clean at `02073809c` + this
   plan commit), run the named test:
   `scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test journey_suites focus_coverage::focus_overlay_return_commits_the_focused_note_field`
   → FAIL at the `assert_commands` line: drained `[]`, expected one
   `CaptureTask`. Quote the failure in the commit body.
2. GREEN: apply §3 edits 1 (row deletions + comment) and 3 (tests),
   re-run the same filter → PASS. Then the snapshot regen (§5) and the
   full UI-crate suite.
3. The guard test runs GREEN in both states (§3).

**Bite proofs (which single revert re-reddens which test).**
- Re-adding the Standard row
  `(ActionId::MenuInvoke, ContextId::FocusMode, &["Return"])` at
  `presets.rs` (anywhere in STANDARD_S1) re-reddens
  `focus_overlay_return_commits_the_focused_note_field` (the head
  consumes Return again; the drain is empty). The journeys run the
  Standard preset (the default), so this is the observable bite.
- Re-adding the Emacs or Vi rows re-reddens nothing journey-level
  (no journey runs those presets) — their proof is the snapshot:
  `resolved_preset_keymaps_are_documented` fails against the
  committed `.snap` until it is regenerated, and the regenerated diff
  shows each preset's focus-mode section losing exactly the Return
  row. That snapshot diff IS the emacs/vi bite evidence.
- Reverting the comment swap re-reddens nothing (comments carry no
  test) — it is review-checked against the snapshot's new shape.

**The inventory diff method.** `git diff origin/main...HEAD` must
show exactly the four-file shape of §3 (three files — the snapshot is
the regen artifact). Any extra file is a finding. The keymap-layer
censuses that must stay green: `fielded_popover_mask_census` (both
sides), `modal_dismiss_reachability` (FocusMode's dismiss rows
unchanged), `mask_walk_idiom_census`, `seam_inventory` (286 pin
unchanged).

**The duplication stand-in command** (run in the worktree before
reporting, again before the PR opens; pass iff exit 0 AND every
`counted:` line reports 0 new lines):

```
python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10; echo "exit=$?"
```

Expected result for this diff: the additions are the comment swap
(4-6 lines, below the 12-line gate floor) and the two journey tests.
The tests reuse the file's fixture/helper calls (no copied blocks);
their closest UNCHANGED relative is leg F
(`m3b_overlay_stacking_journeys.rs:4083-4153`), which shares the
type-and-drain CONCEPT but not a 12-line byte-window (different
fixture construction, different addressing imports already present in
focus_coverage.rs, `assert_commands` instead of the leg's match
block). The three preset edits are DELETIONS (invisible to the gate —
only added lines count). If dupscan reports any counted block, the
fix is to reword the test's duplicated window, never to weaken it.

## 5. Local gate

The chunk compiles only the UI crate (presets.rs is
`taskboard-ui-slint`; no other crate's bytes change). Commands, in
order, all through the wrappers — on this congested box the ONLY
compiles are the pre-commit hook's clippy and these:

```
scripts/memory-gate.sh --preflight cargo fmt --all -- --check
INSTA_UPDATE=always scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test structural keymap_snapshots::resolved_preset_keymaps
scripts/memory-gate.sh cargo clippy --workspace --all-targets -- -D warnings
scripts/run-quality-gates.sh cargo nextest run -p taskboard-ui-slint --no-fail-fast
scripts/memory-gate.sh cargo test --doc -p taskboard-ui-slint
scripts/memory-gate.sh --preflight cargo deny check
python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10; echo "exit=$?"
```

- The snapshot regen is the targeted per-test spelling (AGENT-RULES:
  golden regen targeted only); review the `.snap` diff by hand (the
  snapshot header's law: reviewed by hand, never blindly accepted)
  and record the regen in the commit body.
- **The whole UI-crate suite** (`run-quality-gates.sh ... -p
  taskboard-ui-slint --no-fail-fast`) is REQUIRED, never a subset:
  the keymap tables feed every preset's resolved snapshot, the
  censuses, and every journey that presses a key — a subset would
  hide a cross-preset or cross-survey break.
- **The workspace suite is NOT a stage-2 gate here**: the only `.rs`
  bytes that change live in `taskboard-ui-slint`; no domain/state/app
  surface is touched, so no non-UI test's inputs move. The
  dispatcher's inter-stage full §10 suite
  (`scripts/run-quality-gates.sh cargo nextest run --workspace`)
  runs anyway per the protocol and is the workspace's oracle.
- `cargo test --doc` is scoped `-p taskboard-ui-slint` for the same
  reason (the only crate whose `.rs` changes; the edit is `//`
  comment + row lines — no doctest surface). The dispatcher's
  inter-stage run covers the rest of the workspace's doc tests.
- Long-command discipline (binding, restated for stage 2 in §9):
  anything expected over ~5 minutes runs backgrounded with useful
  work between polls, all landed work committed BEFORE any wait;
  when the `run-quality-gates.sh` flock is contended and no other
  useful work remains, commit, report "gate deferred: lock held by
  <holder>", end the stage — never block silently.

## 6. Accept-list inventory (read-only — stage 1 never edits it)

`scripts/mutation-accepted.txt` (290 lines) contains ZERO entries
whose coordinates reference `keymap/presets.rs`, the snapshot file,
or `tests/journeys/focus_coverage.rs` (`grep -c 'presets'` → 0;
the only keymap-family coordinates are domain/adapter files outside
this diff). Nothing to renumber, nothing to prune. Per the operator
ruling 2026-12-16, stage 2 and stage 3 run NO `cargo mutants` shard;
the mutation section of any future sweep hand-off may treat the
deleted rows' mutants as extinguished and the two new journey tests
as the covering tests for the unbind behavior.

## 7. Golden ledger

| Artifact | Verdict | Cause |
|---|---|---|
| `tests/goldens/focus-overlay-1.0-1000.png` | byte-identical | no `.slint` bytes change; the overlay's tree is untouched |
| `tests/goldens/focus-overlay-light-1.0-1000.png` | byte-identical | same |
| Atlas sidecars (`.geometry.toml`, 66-file corpus) | byte-identical | no element is added, removed, or renamed — the named-elements law never fires |
| `tests/inventory/snapshots/structural__keymap_snapshots__resolved_preset_keymaps.snap` | **CHANGES** | the unbind: each preset's `focus-mode` section (`:603`, `:1539`, `:2083`) loses exactly the `Return → menu.invoke` row. Reviewed by hand; regen spelling in §5; recorded in the commit body |
| `tests/inventory/snapshots/structural__keymap_snapshots__registry.snap` | byte-identical | the registry dump lists ACTIONS (id/label/contexts/description), not preset binding rows — no action changes |
| All other goldens (115 PNGs) | byte-identical | no `.slint` bytes change |

This is the same proof method the #2111/#2150/#2154 chunks used,
inverted: those chunks bound zero keymap rows and could claim total
byte-identity; this chunk unbinds three rows and states the snapshot
change as its one golden-ledger delta, with the per-section cause
above. `golden_visuals.rs` mounts the overlay at `:1059` and `:1523`
for those two PNGs — both render identical trees. The PR's merge
class (§11) is HELD for the operator's keyboard review because this is
a keyboard-interaction change with a named test per key claim — not
for a render review (no pixels move).

## 8. UX-gate statement

**The user-visible change**: the quick-note's Return-commit inside the
concentration overlay becomes actually reachable from the keyboard —
an EXISTING, documented affordance (the rendered hint
`focus-overlay.slint:198` promises it; the accepted journey plan
documents it) whose delivery mechanism was dead. No new verb, badge,
view, or setting: the funnel, the command, and the copy all exist.
The only keyboard grammar delta is the REMOVAL of a never-functional
binding claim.

**Cited accepted UX journey plan**:
`.artifacts/plans/2026-11-14-capture-search-ux-plan.md` (Status:
ACCEPTED, `:18`) — US-7/S2 (`:294`: "`focus-note-accepted` commits the
note into the inbox … the note lands like a capture") and W-6 (`:340`:
the seam wiring row with `StateCommand::CaptureTask`). The chunk
edits no journey-plan artifact and adds no surface row; the wiring
row's anchors (the seam, the action, the commands) all stay FOUND.

**Gate run** (this worktree, `02073809c`, 2026-12-22):

```
scripts/ux-coverage.sh .artifacts/plans/2026-11-14-capture-search-ux-plan.md --gate --root .
→ checks: 69, FOUND: 24, MISSING: 32, AMBIGUOUS: 13, BOUND: 0,
  INVENTORY-MISS: 0, WAIVED: 0, UNNOMINATED: 0   (exit 1)
```

The exit-1 is the plan's PRE-EXISTING baseline debt (the census-side
MISSING rows — `capture.quick cites US-1` etc. — and the generic
US-n/S-m name AMBIGUOUS matches), the same debt the #2044 plan
recorded verbatim for this same plan family (informational mode; the
counts are byte-identical under `--gate`, which fails on any
MISSING/AMBIGUOUS row by the script's exit law). **Stage 2 leaves
every gate line unchanged** (no `.slint` change, no verb change): the
byte-identical-baseline check is the steady state — re-run the gate
after the edits and the totals must be exactly
`checks: 69, FOUND: 24, MISSING: 32, AMBIGUOUS: 13` with the same
exit 1. A different total is a finding.

If the operator's §12 ruling instead picks Option C (a commit
button), THAT adds a user-visible affordance and requires the UX
journey plan amendment (US-7/S2 gains the button's story + a wiring
row) BEFORE the dispatch chunk — noted in §12's consequences.

## 9. Stage 2 prompt (paste-ready)

```text
You are the stage-2 IMPLEMENTATION agent for issue #2190 ("the focus
overlay's note commit funnel has no keyboard route"), branch
fix/focus-note-commit-keyboard-route-2026-12-22, worktree
/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-focus-note-commit-keyboard-route-2026-12-22.
The operator has RULED §12's question: the ruling is <PASTE THE
OPERATOR'S PICK — Option A / B / C, or "as recommended: Option A">.
If the ruling is NOT Option A, STOP and report — this prompt
implements Option A only.

LONG-COMMAND DISCIPLINE (binding, verbatim): a subagent is killed
after ~600s without observable activity, so long silent commands kill
working agents. The coverage trio never runs inside a subagent (CI's
Code Coverage job is the oracle). Your gate is the pre-commit hooks
(automatic) plus scripts/run-quality-gates.sh cargo nextest run -p
taskboard-ui-slint --no-fail-fast. Any command you expect over ~5
minutes runs backgrounded with short interleaved polls and useful
work between polls — and you commit all landed work BEFORE any wait.
When the run-quality-gates.sh flock is contended and no other useful
work remains, never block: commit all landed work, report "gate
deferred: lock held by <holder>", and end the stage. Every cargo
invocation routes through scripts/memory-gate.sh (or the
run-quality-gates.sh wrapper) — never bare cargo, never --no-verify.
The box is congested: your ONLY compiles are the pre-commit hook's
clippy and the gate commands in plan §5; establish every other fact
by reading.

1. Read AGENTS.md, the stage digest
   .artifacts/templates/stage-digests/implementer.md, then the plan
   .artifacts/plans/2026-12-22-focus-note-commit-keyboard-route-plan.md
   IN THE WORKTREE (all sections; §3 is your exact diff, §4 your
   proof protocol, §5 your gate, §7 your golden ledger, §8 your
   UX-gate steady state).
2. RED: run plan §4's step 1 (the named test through the memory gate)
   on the un-edited tree; quote the failure.
3. Implement exactly plan §3: delete the three Return rows in
   crates/taskboard-ui-slint/src/keymap/presets.rs (:1055 standard,
   :1765 emacs, :2104 vi — re-measure the lines first), swap the
   standard block's comment (:1046-1048) per §3, add the two named
   journey tests to crates/taskboard-ui-slint/tests/journeys/focus_coverage.rs
   per §3's shapes (fixture focus_overlay_fixture, parse() from
   keymap::stroke, assert_commands; no text assertions; no new
   fixture copies of leg F). Touch NOTHING else — no .slint file, no
   census row, no view_state/sync/effects change, no
   mutation-accepted.txt.
4. Regenerate the snapshot with the targeted spelling in plan §5,
   review the .snap diff by hand (exactly the three focus-mode
   sections lose the Return→menu.invoke row), and record the regen in
   the commit body.
5. GREEN: re-run the RED test; then the full plan §5 gate list (fmt
   preflight, clippy, the WHOLE UI-crate suite via run-quality-gates,
   doc tests -p taskboard-ui-slint, deny preflight, the dupscan
   stand-in with its pass law). Quote per-gate results.
6. UX gate: re-run scripts/ux-coverage.sh
   .artifacts/plans/2026-11-14-capture-search-ux-plan.md --gate
   --root . — the totals must be byte-identical to the baseline
   recorded in plan §8 (checks 69, FOUND 24, MISSING 32, AMBIGUOUS
   13, exit 1). A different total is a finding to fix or report.
7. Commit (one commit or amend-folded; rebase-merge hygiene — no WIP,
   no duplicate subjects): fix(ui): the focus overlay's note commit
   gets its keyboard route (#2190) — body: one-paragraph summary, the
   RED and GREEN evidence lines, the snapshot-regen note, "Closes
   #2190" is NOT a commit-body line (PR-body law is stage 3's).
8. Backlog issues: open/comment on backlog: GitHub issues
   autonomously for any out-of-scope finding (AGENTS §7 standing
   authorization — "no push" never means "no issues"; search first
   with gh issue list --repo D4id4los/taskboard --search, check the
   neighbouring numbers, full label set, report the numbers).
9. No push, no PR — shipping is stage 3's last task. Never push to or
   merge main. Report: per-gate results, the RED/GREEN quotes, any
   deviation from the plan and why, issue numbers.
```

## 10. Stage 3 prompt (paste-ready)

```text
You are the stage-3 REVIEW agent for issue #2190 ("the focus overlay's
note commit funnel has no keyboard route"), branch
fix/focus-note-commit-keyboard-route-2026-12-22, worktree
/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-focus-note-commit-keyboard-route-2026-12-22.

LONG-COMMAND DISCIPLINE (binding, verbatim): a subagent is killed
after ~600s without observable activity. The coverage trio never runs
inside a subagent. Your gate is the pre-commit hooks plus
scripts/run-quality-gates.sh cargo nextest run -p taskboard-ui-slint
--no-fail-fast. Any command expected over ~5 minutes runs
backgrounded with useful work between polls; commit all landed work
BEFORE any wait; when the flock is contended and no other useful work
remains, commit, report "gate deferred: lock held by <holder>", and
end — never block silently. Every cargo invocation routes through
scripts/memory-gate.sh or the run-quality-gates.sh wrapper — never
bare cargo, never --no-verify. Your scope ENDS at PR-open: the
dispatcher owns gh pr checks --watch, the mergeStateStatus CLEAN
verification, the teardown, and at-merge issue closures.

1. Begin by rebasing onto main: git fetch origin --prune, rebase the
   branch onto origin/main (drop already-merged duplicates; resolve
   only real conflicts), push --force-with-lease if history was
   rewritten.
2. Read AGENTS.md, the stage digest
   .artifacts/templates/stage-digests/reviewer.md, then the plan
   .artifacts/plans/2026-12-22-focus-note-commit-keyboard-route-plan.md
   (§3 is the allowed diff; §4 the bite proofs; §7 the golden
   ledger; §8 the UX steady state; §12 the recorded ruling).
3. Review the full branch diff (git diff origin/main...HEAD) against
   THIS chunk's specific traps:
   - The diff is EXACTLY three files (presets.rs, the .snap, 
     focus_coverage.rs). Any fourth file is a finding — especially a
     .slint edit (goldens must stay byte-identical), a census-row
     flip (that was the ruling's to direct, and the recorded ruling
     is Option A: no flip), or a sync.rs/effects.rs/view_state.rs
     arm (Option B's machinery must NOT appear).
   - Exactly three deleted rows, all (MenuInvoke, FocusMode,
     ["Return"]), one per preset table; the standard comment swap
     names the field-owned Return; the emacs/vi comments untouched.
   - The .snap diff: exactly three focus-mode sections, each losing
     exactly the Return→menu.invoke row; nothing else moved.
   - The two named tests exist with those exact names, use
     focus_overlay_fixture + parse + assert_commands, carry NO text
     assertions, and did not weaken or duplicate leg F (the m3b test
     must be untouched).
   - The tests that must not have been weakened or deleted: leg F
     (the_focus_note_commit_repaints_the_field_empty), the arrow-walk
     and isolation journeys, modal_dismiss_reachability's FocusMode
     rows, the census pair.
4. CODE-QUALITY MANDATE (verbatim, binding): beyond functional
   review, evaluate (a) code quality: naming, comment discipline
   (comments state constraints, not narration), idiomatic use of the
   approved stack, no dead code or speculative generality, test
   quality per AGENTS §5; (b) the Single Responsibility Principle:
   the crate-role boundaries of AGENTS §2 are the SRP line — a
   boundary violation is an SRP violation; (c) a single level of
   abstraction per function body: a function either orchestrates
   named operations or works in primitive data, never mixes.
   Findings are fixed on the branch like any other finding.
5. Re-run the plan §5 gate list yourself; any failure is a finding.
   Re-run the dupscan stand-in and quote its lines (pass iff exit 0
   and no counted: line above 0).
6. Re-run the UX gate (plan §8) — totals byte-identical to the
   baseline (69/24/32/13, exit 1); a different total is a finding.
7. Fix every issue directly on the branch (amend/reword — no
   duplicate-subject fixups). Re-run the gates after fixes.
8. Ship: push the branch, open the PR to main with gh.
   - Title: fix(ui): the focus overlay's note commit gets its
     keyboard route (#2190)
   - Body law: `Closes #2190` and NOTHING else close-linked — related
     issues (#2114 origin, #2154's type rule, #668's Tab trap) are
     named WITHOUT any close/fixes/resolves verb ("related, untouched
     by this PR"). Body includes: the one-paragraph mechanism summary
     (head unbind → Unhandled yield → the field's accepted; the
     fielded-popover family idiom), the named-test-per-claim list,
     the snapshot-regen note with its cause, the ruling reference
     (the operator's §12 pick), and the merge-class note below.
   - MERGE CLASS: HELD — a keyboard-interaction change; the operator
     reviews the keyboard before merge (every key claim in the PR is
     backed by a named test: return_commits_the_focused_note_field,
     return_without_field_focus_is_inert, the untouched
     Escape/arrows/walk pins).
9. Backlog issues: open/comment on backlog: issues autonomously for
   any out-of-scope finding; search first; full label set; report
   numbers.
10. Report: verdict, findings (functional + mandate), what you fixed,
    PR URL, the green-checks confirmation request handed to the
    dispatcher. Do NOT watch CI; do NOT remove the worktree (the
    dispatcher owns teardown); never merge; never touch main.
```

## 11. PR title, merge class, closes line

- **PR title**: `fix(ui): the focus overlay's note commit gets its keyboard route (#2190)`
- **Merge class**: **HELD** — keyboard-interaction change; the
  operator's keyboard review gates the merge (every key claim backed
  by a named test). NOT render-held: no pixel, sidecar, or element
  changes.
- **Closes line**: `Closes #2190` — the only close-linked issue;
  #2114 (origin), #2154 (the type rule), #668 (the Tab trap) are
  named related, untouched.
- Stage agents hand off at "PR open + checks green"; the user merges
  on GitHub.

## 12. Needs a ruling

**The question for the operator, in plain terms**: inside the
concentration overlay, what should the Return key do? Today it does
nothing at all (consumed silently), while the UI's own footer text
promises "Return notes into the inbox and stays open" and the keymap's
internal comment claims "Return starts the selected task" — both
claims are dead (§1 premises 4-6, §2's origin contradiction). The
original design (#496, October) recorded BOTH meanings for the same
stroke; only the binding of one of them landed, and its effect was
never written. Exactly one decision is needed; the mask question is
NOT open (the overlay already takes the keyboard over completely —
`FocusMode` is a total mask, `presets.rs:123`, and no key reaches the
running session beneath it, satisfying the #2111/#2154 rulings'
letter).

**What the census/type rule does and does not decide** (measured, not
assumed): the `fielded_popover_mask_census` classifies the focus
overlay `fielded: false` (`fielded_popover_mask_census.rs:431-435`),
so mechanically the overlay is NOT a member of the #2154
fielded-popover family and the type rule does not bind it. The
classification is an author entry in a net that "cannot read intent"
(`:130-134`); the overlay does have a field (the note TextField), so
the classification is revisable — but flipping it changes nothing
compiled (the overlay already masks). What the family DOES establish
is an idiom, not a ruling: every masked surface whose field commits
on Return binds NO Return in its mask head (the recur editor's six
fields, the series-pause editor, the capture overlay's empty head) and
lets the Unhandled yield deliver the key to the field. The palette is
the one masked fielded surface whose head binds Return, with a
recorded reason: its field has no commit semantics. The focus
overlay's field HAS commit semantics. Narrowed ruling: who owns
Return inside the FocusMode grammar — the note field (A), or the
switcher (B/C)?

**Option A — the note field owns Return (RECOMMENDED).**
Delete the three dead `Return → MenuInvoke` rows; the focused field's
`accepted` commits via the existing Unhandled yield (the family
idiom); without field focus Return is inert. Consequences: the hint
text becomes true with zero edits; the funnel is reachable exactly as
promised; the #496 "Return starts the selected task" intent stays
unimplemented — as it already factually is (premise 4: inert with or
without rows) — and its dead comment + snapshot row are removed with
a cause; the keymap snapshot changes in three sections (§7); tests:
two named journey tests, RED first (§3). User cost: none (nothing
that worked stops working — Return never did anything); switcher
start stays pointer/arrows-only (rows are click-activated via
`switcher-activated`, `focus-overlay.slint:175`; arrow-walk +
some other invoke affordance would be a separate future ask).
Diff size: three files, ~3 deleted lines + comment swap + two tests.

**Option B — both intents live (the capture idiom, full form).**
Keep the head binding; add a pre-resolver decline arm (while the
overlay holds AND the note field holds text focus, bare Return yields
to the field — the activation-reservation idiom, `sync.rs:476-495`
shape) AND implement the MenuInvoke FocusMode arm (start the selected
row: the `focus_switcher_invoked` seam's route, click ≡ key).
Consequences: Return commits the note while typing and starts the
selected task when the field is not focused — D-F9 and D-F10 both
live; the keymap snapshot stays byte-identical; the hint text stays
true. Costs: the largest diff of the three (a keyscope predicate + a
sync.rs arm + an effects.rs arm + the arm's tests, including a
keyboard test for the NEW task-start route — new keyboard surface =
keyboard-review weight); a context-sensitive Return (same stroke, two
meanings keyed on focus state) is a grammar the house has resisted —
the palette resolved the same collision by giving the LIST the key;
the review surface includes a brand-new route that today has zero
coverage.

**Option C — the switcher owns Return; the note gets a button.**
Implement the MenuInvoke FocusMode arm (as B's second half) and move
the note commit to a visible commit affordance beside the field (a
TextButton; Return on the focused button would work via the activation
reservation). Consequences: the hint text must be REWRITTEN (it
currently promises Return-notes — now false); the switcher gets a
working keyboard invoke; the commit gains a pointer affordance. Costs:
a UI change → goldens for the overlay view change (§7's
byte-identity claim inverts) → render review AND keyboard review;
a UX journey plan amendment (US-7/S2 gains the button) is required
BEFORE the dispatch chunk per the UX law; the largest user-visible
delta for the smallest fix.

**Recommendation: Option A.** It is the only option whose user-visible
delta is "the documented behavior starts working" with no new
surface, no copy change, no grammar invention; it matches the
fielded-popover family idiom and the capture twin exactly; the
alternative intents it retires have never worked anywhere in the code
(effect arm absent — premise 4), so nothing regresses; and it fits
the issue's effort:low. If the operator wants the switcher's
keyboard-start eventually, that is a separate feature ask (a new
binding or arm with its own journey coverage), not a reason to keep a
dead row claiming it.

**Ruling questions, numbered:**

1. Who owns bare Return inside the concentration overlay's grammar —
   the focused quick-note field (Option A), or the switcher's selected
   task (Options B/C)?
2. If the field owns it (A): confirm removing the dead
   `Return → menu.invoke` rows from all three presets and the
   resulting keymap-snapshot change (three focus-mode sections), with
   "Return starts the selected task" retiring as unimplemented
   grammar.
3. If the switcher owns it (B or C): confirm the new machinery
   (pre-resolver decline arm and/or the MenuInvoke effect arm; C adds
   the button + UX plan amendment + goldens), accepting the larger
   review surface and, for C, a rewritten hint text.

**Per-stage duty**: stage 2 and stage 3 report the operator's pick at
the top of their report and stop on that point if it is missing.
If the ruling picks Option A, the census row stays `fielded: false`
(no reclassification is claimed); if the operator ALSO rules the
overlay is a fielded popover of the #2154 type, the conditional
follow-up edit is: flip the census row's `fielded` to `true` for the
`if (root.focus-overlay-open)` key, add the
`key.contains("focus-overlay-open") => Arming::Flag("focus_overlay")`
arm to `arming_of` (`fielded_popover_mask_census.rs:697-730`), and
flip the comment — compiled behavior identical (the overlay already
masks), census-only.
