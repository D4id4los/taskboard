# Capture dialog: keyboard reach of the board picker — plan (#2282, absorbs #2239)

- **Date**: 2026-12-23
- **Kind**: single-chunk fix plan — three-stage agent prompts (planning
  → implementation → review) for ONE chunk. The planner's commit is
  this document only; no product change rides it.
- **Origin**: issue
  [#2282](https://github.com/D4id4los/taskboard/issues/2282) (the
  product defect, `bug`/`accessibility`/`p2`/`ui`/`effort:low`/`scope:existing`),
  absorbing [#2239](https://github.com/D4id4los/taskboard/issues/2239)
  (the stale-ignore disposition — the dispatcher's 2026-12-23 ruling:
  the #2239 re-word plan is NOT dispatched as its own PR; this chunk
  un-ignores the pin instead). Recorded rulings that bind the shape:
  the #2154 general type rule (one fielded-popover type, one keyboard
  behaviour; the capture dialog is a ruled member, landed by PR
  #2157), #813 (the second stop), the keyboard-first law
  (`docs/ux_planning.org` §2.7). Decision 21 on #2277 is OPEN with the
  operator — see §12: this fix neither depends on it nor pre-empts it.
- **Status**: READY. Every premise below was re-read on THIS tree
  (branch base `e7c9c9f4b`; the issue and the #2239 plan measured on
  `8a93bf642` — `git diff 8a93bf642 e7c9c9f4b -- crates/` is empty, so
  the two bases carry identical UI code). No cargo was run in
  planning: the two RED runs are written as "to be measured at stage
  2" with their exact commands and expected failing assertions (§6).

## 1. Measured facts (every claim read on this tree)

| # | Fact | Evidence (file:line) |
|---|---|---|
| F1 | The bare Tab pair over the armed capture dialog is claimed ahead of the resolver as the dialog's mask walk | `crates/taskboard-ui-slint/src/adapter/sync.rs:823-834` (`window.get_capture_open()` in `popover_walk_arms`); the predicate `crate::keyscope::popover_walks` (`crates/taskboard-ui-slint/src/keyscope.rs:663-665`: bare Tab/Shift+Tab while open) |
| F2 | The claim dispatches through the shared clamp | `Self::step_mask_walk` (`crates/taskboard-ui-slint/src/adapter/interpret.rs:1464-1469`) → `keyscope::mask_walk_next` (`crates/taskboard-ui-slint/src/keyscope.rs:675-683`: `(cursor + 1) % extent` forward, mirrored backward, degenerate extent ≤ 1 stays 0) → the one dispatch site `dispatch_mask_focus` (`interpret.rs:1452-1454`) |
| F3 | The mask is armed while capture holds | `mask_armed`'s host set (`crates/taskboard-ui-slint/src/adapter/sync.rs:2115-2135`, `FocusSeam::Capture` at `:2120`); `MaskWalkFacts.armed` pushed at `sync.rs:2340` |
| F4 | The clamp crosses as `focus-index` + a nonce bump | `mask-focus(index)` (`crates/taskboard-ui-slint/ui/app-window.slint:2992-2996`: `MaskWalkFacts.focus-index = index; MaskWalkFacts.nonce += 1`); the global (`crates/taskboard-ui-slint/ui/mask-walk-facts.slint`) |
| F5 | The extent is 2, armed by the host | `walk-stops: 2` on `capture-host` (`crates/taskboard-ui-slint/ui/app-window.slint:2402`); `ModalDialogHost::arm()` seeds `MaskWalkFacts.extent/cursor` on init/open (`crates/taskboard-ui-slint/ui/widgets/modal-dialog-host.slint:187-194`); the host's clamp republishes the cursor from `focus-index` on every nonce change (`modal-dialog-host.slint:202-208`) |
| F6 | The CONSUMPTION edge re-grabs the capture field on every mask-nonce change, regardless of the clamped stop | `crates/taskboard-ui-slint/ui/compositions/capture-overlay.slint:34-38`: `property <int> watch-mask-nonce: MaskWalkFacts.nonce; changed watch-mask-nonce => { if (MaskWalkFacts.armed) { capture-field.grab-focus(); } }`; `TextField::grab-focus()` → `input.focus()` (`crates/taskboard-ui-slint/ui/widgets/text-field.slint:137-139`) |
| F7 | The second stop is a live, enabled, tab-navigable FocusScope: the capture-target dropdown's field scope | `field-scope := FocusScope` with `focus-on-tab-navigation: true`, `enabled: root.field-enabled && root.rows.length > 0` (`crates/taskboard-ui-slint/ui/widgets/dropdown.slint:391-398`); the capture mount binds the rows and the field's a11y label "Capture target" (`capture-overlay.slint:63-72`) |
| F8 | The picker's rows are never empty in a real capture state (the Inbox row is always pushed), so the stop is never the F14 disabled shape | `push_capture_target` (`crates/taskboard-ui-slint/src/adapter/refresh.rs:1260-1288`) calls `target_board_options(state, selected, true)` — `include_inbox: true` pushes the Inbox row unconditionally (`crates/taskboard-ui-slint/src/presentation.rs:10196-10204`) |
| F9 | The flyout opens only from the focused field (Return/Space) or a pointer click; no keymap row or adapter route opens it from the text field | the field's open arm `dropdown.slint:453-462` (Return/Space while closed); the a11y default action (`dropdown.slint:404-413`); no `ActionId` or keymap row targets the capture target picker (searched `src/keymap/presets.rs`, `src/adapter/interpret.rs`, `src/surfaces.rs` — nothing) |
| F10 | The family idiom is the index-mapped grab; the degenerate blanket re-grab is the defect shape it replaced | `crates/taskboard-ui-slint/ui/compositions/timer-setter.slint:101-129` — the consumption edge dispatches `root.grab-mask-control(MaskWalkFacts.focus-index)` and the comment names "the old degenerate clamp this replaces; it pinned every walked Tab onto the scope and made the commit unreachable"; the idiom's law: `docs/widget_interactions.org` §"The panel-owned walk idiom" (laws 1–4) |
| F11 | The idiom copies are registered and structurally enforced; an unregistered `grab-mask-control` function REDDENS the census | `crates/taskboard-ui-slint/tests/inventory/mask_walk_idiom_census.rs` — law 4's drift guard `every_grab_map_lives_in_a_registered_panel` (`:596-674`: every `function grab-mask-control(` occurrence must sit in a registered `(file, component)`), law 1 `masked_panels_own_the_extent_law` (`:405-454`), law 2 `masked_panels_carry_the_armed_consumption_edge` (`:461-487`), law 3 `masked_panels_push_their_stop_cursors` (`:520-570`), law 2/4 `masked_panels_map_stops_through_grab_mask_control` (`:493-510`); the registry `MASK_WALK_PANELS` (`:158-310`) |
| F12 | The acceptance test exists and is dormant: `capture_walk_stays_inside` carries a stale `#[ignore]` citing the closed #668 | `crates/taskboard-ui-slint/tests/journeys/focus_coverage.rs:1825-1829` (`#[ignore = "#668: no modal focus trap — Tab leaves the capture field into the key root and the board"]`); the test name is unique (grep over `crates/`: only `focus_coverage.rs`) |
| F13 | Its forced run FAILS on this base at the skipped-stop assertion (measured by the #2239 planner on `8a93bf642`; crates identical here) | the quoted run in issue #2282 and the #2239 plan §Verdict: `FAIL focus_coverage::capture_walk_stays_inside … "stops the modal walk skipped: [\"FocusScope:Dropdown::field-scope\"]"` at `focus_coverage.rs:1210`; the test body (`assert_modal_walk_stays_inside`, `focus_coverage.rs:1181-1219`) — the containment half passes (no escape), the cycle leg skips the dropdown field scope |
| F14 | The walk helper terminates on wrap-back, so with BOTH stops landed the un-ignored pin passes end-to-end (forward, reading order, mirror) | `walk()` (`focus_coverage.rs:1018-1033`) returns when focus returns to the start address — the visited list is `[field, picker-field]`, the reading-order pair holds (field above, picker below), the Shift+Tab leg mirrors |
| F15 | The two #2157 containment journeys stay green under the fix | `us4_s2_bare_space_after_a_raw_tab_over_the_armed_capture_never_completes_the_beneath_task` (`crates/taskboard-ui-slint/tests/journeys/m3b_overlay_stacking_journeys.rs:2077-2119`) and the Return twin (`:2130-2176`): each hop asserts `text_focus_count() == 1 || focused_label() == Some("Capture target")` — the mapped walk alternates field ↔ picker field, both arms pass |
| F16 | #813 added the second stop without extending the consumption | `git show a2c8f566c` — "Add DropdownConsumer::capture-target and inline target Dropdown in CaptureOverlay … and walk-stops: 2"; the diff flips capture's `walk-stops: 1` → `walk-stops: 2` (the degenerate re-grab predates it: `5a5d87b3e`, 2026-11-16, #668's closure) |
| F17 | The host-binds-panel-extent spelling is proven in production (the labels mounts) | `walk-stops: labels-panel-detail.watch-extent;` + `labels-panel-detail := LabelsPanel { … }` (`crates/taskboard-ui-slint/ui/app-window.slint:1959/:1963` and the board twin `:2020/:2024`) — a host property binding referencing a child declared inside the same host element |
| F18 | The census exhaustiveness counts copies per component; a Function row needs the full needle set | the row fields (`mask_walk_idiom_census.rs:109-148`): `extent_decl`, `init_seed_extent`, `init_seed_cursor`, `changed_reseed`, `edge_block` (Function spelling verbatim modulo whitespace: `changed watch-mask-nonce => { if (MaskWalkFacts.armed) { root.grab-mask-control(MaskWalkFacts.focus-index); } }`), `grab_map_fn`, `host_bindings` (needles searched in `app-window.slint`), `cursor_pushes` (needles inside `changed` handlers) |

## 2. Root-cause verdict (the traced walk, end to end)

The issue's mechanism is **correct — verified, not corrected**. When the
armed capture dialog receives a bare Tab/Shift+Tab, the adapter claims
the stroke ahead of the resolver and hands it to the shared clamp
(F1/F2); the clamp cycles the walk cursor correctly across the declared
extent — `mask_walk_next(2, cursor, …)` alternates 0↔1 — and pushes the
stop through the one `mask-focus` seam (F4); the host clamps and
republishes the cursor (F5). The defect is the consumption half: the
capture overlay's nonce edge (F6) unconditionally re-grabs
`capture-field` on **every** mask-nonce change, so whatever clamped
stop the adapter names — 0 or 1 — focus lands on the capture field. The
second stop, the capture-target dropdown's field scope (F7 — enabled
and tab-navigable because the Inbox row keeps the rows non-empty, F8),
is never visited: the walk pin's cycle leg fails at
`focus_coverage.rs:1210` with `stops the modal walk skipped:
["FocusScope:Dropdown::field-scope"]` (F13), and the board picker is
keyboard-unreachable — its flyout opens only from the focused field
(Return/Space, F9) or a pointer click. The degenerate re-grab was
correct when the clamp landed (capture was a single-stop host, #668's
closure day); #813 added the second stop without extending the
consumption (F16, the commit itself shows `walk-stops: 1` → `2`).

## 3. Decisions (binding)

| # | Decision | Reason |
|---|---|---|
| D1 | The fix is the family's **mapped consumption in the full panel-owned idiom**: panel-owned extent, the census's Function-spelling consumption edge, a two-stop grab map, per-stop cursor pushes, the host binding switched to the panel's extent, and the census row registered in the SAME change | Law 1's letter (`docs/widget_interactions.org` §"The panel-owned walk idiom": "Never a host-side literal where the panel owns the stops"); the census's law 4 reddens any `grab-mask-control` outside the registry (F11), so the mapped grab and its registration land together; the labels precedent proves the host-binding spelling (F17) |
| D2 | **Un-ignore `capture_walk_stays_inside`** (delete the `#[ignore]` line and its reason at `focus_coverage.rs:1826`) — the #2239 disposition is absorbed here; the #2239 one-line re-word plan is NOT dispatched as its own PR (the dispatcher's 2026-12-23 ruling, recorded on #2239) | With the mapped consumption landed, the pin passes end-to-end (F13/F14); the PR closes BOTH issues |
| D3 | The tight journey `capture_walk_lands_the_target_picker_field` is a NEW test next to the un-ignored pin — both land; neither weakens | Two behaviours, two tests (AGENTS §5): the tight journey pins the mapped landing itself (one hop forward, one hop back); the pin pins the full-cycle contract (containment + every stop + mirror + reading order). Reverting the consumption re-reddens both (§6 bite-proofs) |
| D4 | No enable-guard on the grab map's index-1 arm — the family spelling verbatim | `target-rows` always carries the Inbox row (F8), so stop 1 is never the F14 disabled shape in a real state; the timer-setter's map guards nothing either (F10). Documented leniency: a hypothetically-empty row set would make the grab a no-op and the two-stop cycle self-corrects on the next hop |
| D5 | The UX journey plan is **cited with NO row change** (the #2157 precedent) | The dialog's own journey steps (US-1/S1-S3, US-2/S1) keep every outcome cell; the restored ladder is the #2157 plan §1's landed scope, not a new journey step — §8 |
| D6 | No new keymap row, no new `ActionId`, no new callback, no adapter change | The walk grammar already provides the reach; the defect is one consumption edge in the presentation layer (§4's file set is the smallest such set) |
| D7 | ONE stage-2 commit: `fix(ui): the capture walk lands the capture-target picker (#2282)` — the RED/GREEN evidence in the body | Rebase-merge commit hygiene (AGENTS §8); the #2157/#2239 one-commit shape |

## 4. The fix (the exact allowed diff)

**Five files + this plan. Nothing else. Non-goals: no keymap/adapter
change, no flyout or dropdown-behaviour change, no dismissal or
Escape change, no golden PNG re-baseline, no other ignore line in the
suite (the palette/setter/menu/focus-overlay/track/date ignores stay
byte-identical), no `scripts/`, no CI.**

**Stage-3 correction (2026-12-23, measured on the rebased tip):** the
allowed diff grows by two review-stage paths, both folded into the
chunk commit — `tests/journeys/m3b_overlay_stacking_journeys.rs`
(the `us4_s2_bare_return_after_a_raw_tab_...` twin's tail pinned the
defect-era field landing; the measured walk seats the picker's field
at hop 5, so the twin re-pins the ruled landing — the dialog's OWN
flyout open, the dialog still armed — structurally, beneath-face
asserts byte-identical, per AGENTS §5's no-pins law and this file's
own §12 wording) and `docs/widget_interactions.org` (#2298's
one-sentence roster truth-fix: the capture overlay left the
single-stop fixed-grab family this chunk retires it from).

### 4.1 `crates/taskboard-ui-slint/ui/compositions/capture-overlay.slint`

The CaptureOverlay converts to the panel-owned walk idiom (Function
spelling — the HabitQuotaEditor row is the constant-extent precedent,
`mask_walk_idiom_census.rs:202-219`):

- name the Dropdown instance (`capture-overlay.slint:63`):
  `target-picker := Dropdown { … }` (no property changes on it);
- declare the panel-owned extent (a constant — the stops are fixed):
  `out property <int> watch-extent: 2;`;
- seed the facts in `init` and re-publish on change:
  ```slint
  init => {
      MaskWalkFacts.extent = self.watch-extent;
      MaskWalkFacts.cursor = 0;
  }
  changed watch-extent => {
      MaskWalkFacts.extent = self.watch-extent;
  }
  ```
  (the host's own `arm()` runs in addition and agrees by construction —
  the host's `walk-stops` binds this panel's extent, §4.2);
- replace the consumption edge's body (F6) with the census's Function
  needle, verbatim modulo whitespace:
  ```slint
  changed watch-mask-nonce => {
      if (MaskWalkFacts.armed) {
          root.grab-mask-control(MaskWalkFacts.focus-index);
      }
  }
  ```
- add the two-stop grab map (the public seam exists, `dropdown.slint:265-267`):
  ```slint
  function grab-mask-control(index: int) {
      if (index == 0) {
          capture-field.grab-focus();
      } else if (index == 1) {
          target-picker.grab-field();
      }
  }
  ```
- add the per-stop cursor pushes (law 3; the out properties exist:
  `TextField::field-focused` `text-field.slint:144`,
  `Dropdown::field-focused` `dropdown.slint:287`), the labels/setter
  watch-proxy spelling (`timer-setter.slint:135-139`):
  ```slint
  property <bool> watch-field-focused: capture-field.field-focused;
  changed watch-field-focused => {
      if (root.watch-field-focused) {
          MaskWalkFacts.cursor = 0;
      }
  }
  property <bool> watch-picker-focused: target-picker.field-focused;
  changed watch-picker-focused => {
      if (root.watch-picker-focused) {
          MaskWalkFacts.cursor = 1;
      }
  }
  ```
- update the file header comment: the composition now carries the
  panel-owned walk idiom's consumption half (the degenerate single-stop
  clamp retired — #2282; the census row registers the copy).

### 4.2 `crates/taskboard-ui-slint/ui/app-window.slint`

- name the CaptureOverlay instance (`app-window.slint:2431`):
  `capture-body := CaptureOverlay { … }`;
- replace the host-side literal (`app-window.slint:2402`)
  `walk-stops: 2;` with `walk-stops: capture-body.watch-extent;` —
  the labels spelling verbatim (F17), the census's law-1 host binding.
  Nothing else in the mount changes.

### 4.3 `crates/taskboard-ui-slint/tests/inventory/mask_walk_idiom_census.rs`

Add the registry row to `MASK_WALK_PANELS` (after the `HabitQuotaEditor`
row, `mask_walk_idiom_census.rs:202-219`):

```rust
MaskWalkPanelRow {
    file: "ui/compositions/capture-overlay.slint",
    component: "CaptureOverlay",
    map_kind: MapKind::Function,
    extent_decl: "out property <int> watch-extent: 2;",
    init_seed_extent: "MaskWalkFacts.extent = self.watch-extent;",
    init_seed_cursor: Some("MaskWalkFacts.cursor = 0;"),
    changed_reseed: "changed watch-extent => { MaskWalkFacts.extent = self.watch-extent; }",
    edge_block: "changed watch-mask-nonce => { if (MaskWalkFacts.armed) { root.grab-mask-control(MaskWalkFacts.focus-index); } }",
    grab_map_fn: Some("function grab-mask-control("),
    host_bindings: &["walk-stops: capture-body.watch-extent;"],
    cursor_pushes: &[
        CursorPush::Changed("MaskWalkFacts.cursor = 0;"),
        CursorPush::Changed("MaskWalkFacts.cursor = 1;"),
    ],
},
```

Needle provenance: every needle is a byte-exact substring of §4.1's
spelling (whitespace-normalized matching per `normalized()`,
`mask_walk_idiom_census.rs:328-331`); `host_bindings` is searched in
`app-window.slint` (`:445-452`). The row registers the copy that lands
in the same change — law 4's drift guard requires it (F11). The #2113
closure comment's survey correction ("capture counts as the
degenerate-shape member") becomes concrete here.

### 4.4 `crates/taskboard-ui-slint/tests/journeys/focus_coverage.rs`

1. Delete the `#[ignore = "#668: no modal focus trap — Tab leaves the
   capture field into the key root and the board"]` line above
   `capture_walk_stays_inside` (`:1826`) — the un-ignore (D2). The test
   body stays byte-identical.
2. Add the tight journey (next to the pin; the file's own seams:
   `capture_fixture` `:650-654`, `ids_of` `:817-824`, `focused`
   `:1003-1008`, `parse`, `mounted.driver.press_stroke` as `walk()`
   uses them `:1020-1023`):

```rust
/// The capture walk's consumption maps the clamped stops (#2282): one
/// raw Tab hop from the mount-seated field lands the capture-target
/// picker's field scope (the second stop, `walk-stops: 2` since #813),
/// and Shift+Tab walks back to the field — the mapped consumption's
/// own pin (the full-cycle contract is `capture_walk_stays_inside`).
#[test]
fn capture_walk_lands_the_target_picker_field() {
    let mut mounted = capture_fixture();
    let seated = focused(&mounted.handle).expect("the field seats at mount");
    assert!(
        ids_of(&seated).iter().any(|id| id.contains("capture-field")),
        "mount focus parity: the capture field seats at open (holder: {:?})",
        ids_of(&seated)
    );
    mounted.driver.press_stroke(parse("Tab").expect("tab"));
    mounted.driver.advance_time(0);
    let hop = focused(&mounted.handle).expect("a tab lands on a stop");
    assert!(
        ids_of(&hop).iter().any(|id| id.contains("field-scope")),
        "the walked Tab lands the capture-target picker's field (the \
         mapped consumption), got {:?}",
        ids_of(&hop)
    );
    mounted.driver.press_stroke(parse("Shift+Tab").expect("shift-tab"));
    mounted.driver.advance_time(0);
    let back = focused(&mounted.handle).expect("a shift-tab lands on a stop");
    assert!(
        ids_of(&back).iter().any(|id| id.contains("capture-field")),
        "Shift+Tab walks back to the capture field, got {:?}",
        ids_of(&back)
    );
}
```

Assertion discipline: the element-id identity of the focused stop is a
structural address, not UI-label text (the walk pin's own vocabulary —
the measured RED names `FocusScope:Dropdown::field-scope`); no sleeps
(the hop's delivery tick is the walk family's one-hop step, the
`step_tab` shape `journeys_support.rs:549-552`, inlined here against
the file's own driver idiom); typed outcomes throughout.

## 5. What must NOT break (the keep-green inventory)

- The two #2157 containment journeys (F15) — the mapped walk keeps
  every hop on the dialog's own stops.
- The capture grammar journeys that commit/dismiss (batch3a1
  `us51_s1`-`us51_s5`, the outside-click commit, the sticky pick) —
  pointer and Return paths untouched (D6).
- The census's five tests with the new row (F11) — every needle
  byte-matches §4's spelling.
- The structural inventories that read `capture-overlay.slint`
  (`overlay_host_stacking_inventory.rs:1684-1746` — the Dropdown-mount
  and capture-unit counts) — the fix adds no mount, no consumer.
- The other `#[ignore]`d walk pins in the file (palette `:1793`,
  setter `:1862`, menu `:1844`, focus overlay `:1883`, track `:2076`,
  date `:2104`) — byte-identical (the #2239 plan D4's family boundary).

## 6. Proof protocol (TDD; both RED runs measured at stage 2)

The planner ran no cargo (the dispatcher's disk/build law). Stage 2
executes, in order:

1. **RED A — the tight journey** (after §4.4's test edits, BEFORE any
   product edit):

   ```sh
   scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint \
     capture_walk_lands_the_target_picker_field
   ```

   Expected FAIL — the hop-1 assertion: `the walked Tab lands the
   capture-target picker's field (the mapped consumption), got
   [… "TextField:CaptureOverlay::capture-field" …]` (today's
   consumption re-grabs the field, F6). Quote the run in the commit
   body.
2. **RED B — the un-ignored pin** (the same tree state):

   ```sh
   scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint \
     capture_walk_stays_inside
   ```

   Expected FAIL — the skipped-stop assertion at `focus_coverage.rs:1210`
   (`stops the modal walk skipped: ["FocusScope:Dropdown::field-scope"]`),
   the #2239 planner's measured run (issue #2282's quote) reproduced on
   the branch. Quote the run in the commit body.
3. **GREEN** (after §4.1–4.3's product + census edits):

   ```sh
   scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint \
     capture_walk_lands_the_target_picker_field capture_walk_stays_inside
   ```

   Expected: both pass; the pin now walks `[field, picker-field]`
   (F14), visits every stop, mirrors.
4. **The whole UI-crate suite — the lowest proving gate** (the
   consumption edge is a pure presentation concern; no engine/storage
   test can see it; named-element/named-instance changes require the
   whole crate's journeys + goldens + censuses, never a subset —
   AGENT-RULES §UI-crate specifics):

   ```sh
   scripts/run-quality-gates.sh cargo nextest run -p taskboard-ui-slint --no-fail-fast
   ```

   Expected green (any sidecar drift is handled per §7 BEFORE this run
   is quoted as green — the re-baseline rides the SAME commit, §7).
5. **The workspace suite** (the dispatcher's stage-2 gate):

   ```sh
   scripts/run-quality-gates.sh cargo nextest run --workspace
   ```

   Expected green; backgrounded with polls and useful work between
   (the long-command discipline).
6. **Bite-proofs** (which single revert re-reddens which test):
   - Reverting §4.1's consumption edge back to the blanket
     `capture-field.grab-focus()` re-reddens RED A (the hop-1 landing)
     and RED B (the skipped stop) — and re-reddens the census law 2
     (`masked_panels_carry_the_armed_consumption_edge`, the Function
     needle no longer matches).
   - Deleting §4.1's `grab-mask-control` function while keeping the
     census row re-reddens `masked_panels_map_stops_through_grab_mask_control`
     (law 2/4) and `every_grab_map_lives_in_a_registered_panel`'s
     pair-count leg (law 4).
   - Reverting §4.2's host binding back to the literal `walk-stops: 2`
     re-reddens law 1 (`masked_panels_own_the_extent_law`, the
     `host_bindings` needle).
   The journey tests cannot go green by any other single revert: the
   mapped consumption IS the fix.
7. **The duplication stand-in** (before reporting; again before any PR):

   ```sh
   python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10; echo "exit=$?"
   ```

   Pass iff exit 0 AND no `counted:` line reports more than 0 new
   lines. Expected clean: `.slint` is not scanner-analysed; the added
   Rust is the census row (its needle strings differ per row, so no
   12-line window twins an unchanged row) and the journey test (its
   assertion lines differ from every neighbour's). Quote the exact
   lines.

## 7. Golden ledger

- **PNGs: zero movement.** The mount posture, geometry, and paint are
  unchanged: the field still seats at open via its autofocus
  (`text-field.slint:181-186`), the picker's rect is untouched, the
  capture-time focus state is identical. Proof: `git diff
  origin/main...HEAD -- 'crates/taskboard-ui-slint/tests/goldens/*.png'`
  is empty.
- **Geometry sidecars: possibly one row, measured at stage 2.** The fix
  names one new instance (`target-picker := Dropdown`) and one
  (`capture-body := CaptureOverlay`). Precedent is split: named
  elements inside widget definitions surface
  (`ModalDialogHost::body`, role None, appears in
  `capture-overlay-1.0-1000.geometry.toml:209`; `CaptureOverlay::capture-field`
  `:193`), while named instances under app-window's conditional mounts
  do not (`capture-host`, `capture-unit`, `labels-panel-detail` appear
  in no sidecar). `target-picker` is an unconditional named instance
  inside the composition — the atlas harness either mints a
  `CaptureOverlay::target-picker` row in the three capture-overlay
  sidecars (1.0-600/1000/1500) or it does not; this can only be
  measured by running the suite. Both outcomes are planned for:
  - **If a sidecar moves**: the re-baseline rides the SAME commit as
    the behaviour change (never split); regen is the targeted per-test
    spelling only — `TASKBOARD_REGEN_GOLDENS=1 scripts/memory-gate.sh
    cargo nextest run -p taskboard-ui-slint --test journey_suites
    the_capture_overlay` (the two capture tests:
    `the_capture_overlay_golden_holds` `golden_visuals.rs:2089`,
    `the_capture_overlay_goldens_hold_across_the_breakpoints` `:2098`;
    the regen run is expected to FAIL at the regen marker — the PR's
    diff is the review artefact); then the corpus oracle
    `python3 -B scripts/layout_review.py
    crates/taskboard-ui-slint/tests/goldens --geometry` with its totals
    quoted at the commit. A moved sidecar ALSO puts the PR in the
    HELD-for-render class (in addition to §9's keyboard hold).
  - **If no sidecar moves**: zero golden movement; stage 3 proves the
    ledger with the path list (`git diff origin/main...HEAD
    --name-only` shows no path under `tests/goldens/`).
- **No snapshot (`.snap`) or inventory table change**: no model push
  changes; the census gains a row INSIDE its own test file (not an
  inventory artefact).

## 8. UX journey citation

- **Cited plan**: `.artifacts/plans/2026-11-14-capture-search-ux-plan.md`
  (the capture dialog's own accepted journey plan — the same citation
  #2157's plan §2.5/§7 carried, "cited with NO row change"), plus the
  accepted behaviour statement the fix restores: the landed #2157 plan
  §1 (`.artifacts/plans/2026-12-22-capture-dialog-key-mask-plan.md`,
  line 28): "bare Tab/Shift+Tab walk the dialog's existing 2-stop mask
  ladder" — the ladder's second stop is the picker; the walk must land
  it. The keyboard-first law (`docs/ux_planning.org` §2.7, operator
  acceptance 2026-11-23) states the standing consequence: every
  user-visible verb is keyboard-reachable at minimum via focus
  navigation. This chunk changes NO journey wiring the scanner reads
  (no callback, no `ActionId`, no command variant — D6), so no §6
  `Test` nomination is added and no matrix cell moves.
- **Coverage-gate baseline** (planner run, 2026-12-23, THIS tree:
  `scripts/ux-coverage.sh .artifacts/plans/2026-11-14-capture-search-ux-plan.md
  --gate --root .`):
  `checks: 69, FOUND: 24, MISSING: 32, AMBIGUOUS: 13, BOUND: 0,
  INVENTORY-MISS: 0, WAIVED: 0, UNNOMINATED: 0` (exit 1 —
  informational; the gate is never CI). Byte-identical to the #2157
  plan §7's recorded baseline. **Stage 2 re-runs the gate and leaves
  the count line byte-identical** (a delta means the fix touched
  journey wiring it must not touch — stop and report).

## 9. Merge class

**HELD for the operator's keyboard review** (a keyboard-interaction
PR — AGENT-RULES §UI-crate specifics): the stage-3 prompt requires the
PR body to carry a "what to try" list (§11.3's steps, in plain words)
and every key claim backed by a named test. IF §7's sidecar branch
fires, the PR is additionally HELD for the operator's render review
(PNG review extracts the before/after sidecars from the single
commit's tree). No other hold class applies.

## 10. Gates

- Pre-commit hooks on the stage-2 commit (fmt + clippy through the
  memory gate + the slint lint — a `.slint`-plus-`.rs` commit builds).
- §6's probes: the two RED runs, the GREEN pair, the whole UI-crate
  suite through the wrapper, the workspace suite through the wrapper,
  the dupscan.
- Not run: the coverage trio (CI's Code Coverage job is the oracle),
  `cargo mutants` (operator ruling 2026-12-16 — never in stage 2/3).

## 11. Stage prompts (paste-ready)

### 11.1 Stage 2 — implementation

```text
You are the stage-2 IMPLEMENTATION agent for chunk #2282 ("the capture
walk lands the capture-target picker — the mapped consumption; absorbs
#2239's un-ignore"), branch
fix/capture-board-picker-keyboard-reach-2026-12-23, worktree
/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-capture-board-picker-keyboard-reach-2026-12-23
in the taskboard repo (D4id4los/taskboard). The stage-1 plan is
.artifacts/plans/2026-12-23-capture-board-picker-keyboard-reach-plan.md
in that worktree; your first reads are
/var/tmp/tbdisp-verify/AGENT-RULES.md, your stage digest
(.artifacts/templates/stage-digests/implementer.md), AGENTS.md, and the
plan. THE CWD TRAP: your shell resets cwd on EVERY command — every
command starts with `cd <your worktree> && `. Never read or measure
code in /home/viktoria/src/taskboard (stale main). Check `git
rev-parse --abbrev-ref HEAD` and `git status --short` before you touch
anything. Your lane is yours: never create, move, lock or delete it.

BINDING DISCIPLINE (restated verbatim — an agent that must find it in
another file will not carry it): EVERY cargo invocation goes through
scripts/memory-gate.sh <command> — never bare cargo. The full workspace
suite only as `scripts/run-quality-gates.sh cargo nextest run
--workspace`; the whole UI-crate suite only as `scripts/run-quality-gates.sh
cargo nextest run -p taskboard-ui-slint --no-fail-fast`. Commands that
compile nothing run in the gate's --preflight mode; everything that
compiles keeps the default gated mode. Never the coverage trio locally
(CI's Code Coverage job is the oracle). NEVER cargo mutants (operator
ruling 2026-12-16: mutations only in dedicated mutation work — not
stage 2). Any command you expect over ~5 minutes runs backgrounded
with short interleaved polls and useful work between polls; commit all
landed work BEFORE any wait. Flock deferral: when a gate lock is
contended and no other useful work remains, never block — commit,
report "gate deferred: lock held by <holder>", end the stage. No
foreground sleeps of 25 s or more (you are killed after ~600 s without
observable activity). Never --no-verify. BACKGROUND HYGIENE: stop only
background commands YOU started, by the task id or PID your own tool
call returned; never kill by a command pattern — the dispatcher's
landing chains (tbdisp-*) and other agents' commands run on this box.
Before committing, `grep MemAvailable /proc/meminfo` must be >=
16000000 kB. Out-of-scope findings become backlog: issues at once
(search first) — "no push" never means "no issues".

THE CHANGE (the plan §4 is the contract — five files, nothing else):
1. tests/journeys/focus_coverage.rs — delete the #[ignore] line above
   capture_walk_stays_inside (:1826) and add the tight journey
   capture_walk_lands_the_target_picker_field (the plan §4.4's body
   VERBATIM). No other line of the file changes; the six sibling
   ignores stay byte-identical.
2. ui/compositions/capture-overlay.slint — the panel-owned walk idiom
   conversion (the plan §4.1: name target-picker, the constant
   watch-extent, the init seed + changed reseed, the Function-spelling
   consumption edge, the two-stop grab map, the two cursor pushes, the
   header comment). No behavioural property on the Dropdown changes.
3. ui/app-window.slint — name capture-body and replace the
   walk-stops: 2 literal with the panel binding (the plan §4.2).
   Nothing else in the mount changes.
4. tests/inventory/mask_walk_idiom_census.rs — add the CaptureOverlay
   registry row (the plan §4.3's block VERBATIM) after the
   HabitQuotaEditor row.

PROOF PROTOCOL (the plan §6, followed literally, in order):
1. RED A first, BEFORE any product edit:
   `scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint capture_walk_lands_the_target_picker_field`
   — expect the hop-1 landing FAIL (the plan quotes the shape). Quote
   your run in the commit body.
2. RED B on the same tree state:
   `scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint capture_walk_stays_inside`
   — expect the skipped-stop FAIL at focus_coverage.rs:1210. Quote it.
3. After the product + census edits, GREEN:
   `scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint capture_walk_lands_the_target_picker_field capture_walk_stays_inside`
   — both pass.
4. The whole UI-crate suite — but FIRST handle the plan §7 sidecar
   branch: if the run moves a capture-overlay .geometry.toml sidecar,
   re-baseline with the targeted spelling
   `TASKBOARD_REGEN_GOLDENS=1 scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test journey_suites the_capture_overlay`
   (expected to FAIL at the regen marker — that is the re-record), run
   the corpus oracle
   `python3 -B scripts/layout_review.py crates/taskboard-ui-slint/tests/goldens --geometry`
   and quote its totals, and note the render-hold consequence; the
   re-baseline rides the SAME commit as the fix. Then:
   `scripts/run-quality-gates.sh cargo nextest run -p taskboard-ui-slint --no-fail-fast`
   — green.
5. The workspace suite:
   `scripts/run-quality-gates.sh cargo nextest run --workspace` —
   green (background it; poll with useful work; ~4-6 min warm).
6. The duplication stand-in:
   `python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10; echo "exit=$?"`
   — pass iff exit 0 AND no `counted:` line reports more than 0 new
   lines. Quote the exact lines.
7. The UX gate re-run — the plan §8's count line BYTE-IDENTICAL:
   `scripts/ux-coverage.sh .artifacts/plans/2026-11-14-capture-search-ux-plan.md --gate --root .`
   A different count is a finding — stop and report.

COMMIT: exactly one commit,
`fix(ui): the capture walk lands the capture-target picker (#2282)`,
body: the RED A and RED B runs (trimmed to the assertions), the GREEN
summary, the UI-crate suite counts, the workspace suite counts, the
dupscan lines, the UX-gate count line, the sidecar outcome (moved +
regen + oracle totals, or zero movement), and one sentence naming the
absorbed #2239 disposition. No push, no PR — shipping is stage 3's
task. Never merge or touch main.

Report: the gate results (both REDs trimmed, GREEN, both suites,
dupscan, UX gate, golden outcome), any deviation from the plan and
why, and the MemAvailable reading at commit time.
```

### 11.2 Stage 3 — review

```text
You are the stage-3 REVIEW agent for chunk #2282 ("the capture walk
lands the capture-target picker — the mapped consumption; absorbs
#2239's un-ignore"), branch
fix/capture-board-picker-keyboard-reach-2026-12-23, worktree
/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-capture-board-picker-keyboard-reach-2026-12-23.
Your first reads: /var/tmp/tbdisp-verify/AGENT-RULES.md, your stage
digest (.artifacts/templates/stage-digests/reviewer.md), AGENTS.md, and
the stage-1 plan
(.artifacts/plans/2026-12-23-capture-board-picker-keyboard-reach-plan.md).
THE CWD TRAP: every command starts with `cd <your worktree> && `. Never
read or measure code in /home/viktoria/src/taskboard.

BINDING DISCIPLINE (restated verbatim): EVERY cargo invocation goes
through scripts/memory-gate.sh <command> — never bare cargo; the
workspace suite runs only as `scripts/run-quality-gates.sh cargo
nextest run --workspace` and the whole UI-crate suite only as
`scripts/run-quality-gates.sh cargo nextest run -p taskboard-ui-slint
--no-fail-fast`; commands that compile nothing run --preflight; the
coverage trio never runs locally (CI's Code Coverage job is the
oracle); NEVER cargo mutants in stage 3 (operator ruling 2026-12-16);
any command over ~5 minutes runs backgrounded with polls and useful
work between polls; commit all landed work BEFORE any wait; flock
deferral — never block on a contended gate lock (commit, report "gate
deferred: lock held by <holder>", end the stage); no foreground sleeps
of 25 s or more; never --no-verify. BACKGROUND HYGIENE: stop only
background commands YOU started, by task id or PID; never kill by
command pattern. Backlog duty stands: findings become issues, "no
push" never means "no issues".

BEGIN by rebasing onto main: `git fetch origin --prune`, then rebase
the branch onto origin/main (AGENTS §8's rebase dance — drop
already-merged duplicates, resolve only real conflicts; rebase replays
skip the pre-commit hook, so re-run the pre-commit-equivalent pair at
the rewritten tip BEFORE pushing: `scripts/memory-gate.sh --preflight
cargo fmt --all -- --check` and `scripts/memory-gate.sh cargo clippy
--workspace --all-targets -- -D warnings`), push --force-with-lease if
history was rewritten. Then review the whole post-rebase branch diff
(git diff origin/main...HEAD) against the plan.

FUNCTIONAL FOCUS (this chunk's specific traps — the invariants that
could silently break):
- The branch diff is EXACTLY six paths: the stage-1 plan plus five
  code/test files (capture-overlay.slint, app-window.slint,
  mask_walk_idiom_census.rs, focus_coverage.rs, and — only on the §7
  sidecar branch — the capture-overlay geometry sidecars). A seventh
  path, a PNG, a keymap/preset change, an adapter/src change, or
  another #[ignore] line touched is a BLOCKER — revert it on the
  branch, not in review prose.
- The consumption edge must be the census's Function needle VERBATIM
  (modulo whitespace) and gated on MaskWalkFacts.armed; the grab map's
  index arms are exactly 0 -> capture-field.grab-focus(), 1 ->
  target-picker.grab-field(); no enable-guard is added (plan D4). A
  blanket re-grab surviving anywhere is the defect restored.
- The census row's needles must byte-match the landed slint (law 1-3
  needles; host_bindings searched in app-window.slint); the row is in
  the SAME commit as the slint change (law 4's registration law).
- The un-ignore removed the #[ignore] line entirely — the #2239
  re-word string must NOT appear anywhere; the test body is
  byte-identical to origin/main's; the six sibling ignores are
  byte-identical to origin/main.
- The #2157 containment journeys (m3b_overlay_stacking_journeys.rs:2077,
  :2130) and the batch3a1 us51_s* capture journeys must be
  untouched and green (the plan §5 keep-green inventory).
- Re-run what the evidence block does not already settle: the two
  named journeys (the plan §6.3 spelling) and the UX gate
  (`scripts/ux-coverage.sh .artifacts/plans/2026-11-14-capture-search-ux-plan.md --gate --root .`
  — the count line byte-identical to the plan §8 baseline). If you
  doubt the suites, run the ONE focused command that resolves the
  doubt — never the whole suite twice.
- Walkthrough protocol over the one P1 face (docs/ux_planning.org
  §2.4, the keyboard-first law's focus-navigation reach): (1) see —
  the picker field is the ladder's stop 2 (walk-stops: 2 via the panel
  extent); (2) recognize — the field carries the "Capture target"
  a11y label (capture-overlay.slint:68); (3) feedback — the flyout
  anchors on open (the dropdown's own grammar, unchanged); (4) recover
  — Escape dismisses the flyout (dropdown.slint:440-442), Tab walks on
  with the flyout closed first (dropdown.slint:443-449), Escape
  discards the dialog (the action layer, unchanged). Then the
  six-heuristic pass over the touched surface (keyboard/mouse parity
  is the law this fix restores — pointer paths unchanged). BLOCKER/
  MAJOR findings fixed on the branch; MINOR findings become backlog
  issues.

FIX every finding on the branch (amend into the chunk's commit — no
duplicate-subject fixups). Then SHIP: push the branch, open the PR to
main with `gh`, body: `Closes #2282` and `Closes #2239` (both are this
chunk's own issues — the #2239 disposition is absorbed), the measured
verdict in two sentences, the "what to try" list for the operator's
keyboard review (plain words: open capture (Ctrl+Shift+k), press Tab —
focus lands on the capture-target board picker; press Return or Space —
the board flyout opens; arrows + Return pick a board; Shift+Tab walks
back to the title field; Escape dismisses the flyout, Escape again
discards the dialog; pointer behaviour unchanged), the golden-ledger
outcome (zero movement, or the moved sidecars + the render hold), and
the named tests backing each key claim
(capture_walk_lands_the_target_picker_field,
capture_walk_stays_inside, the two m3b us4_s2 journeys). YOUR SCOPE
ENDS AT PR-OPEN: do NOT watch CI — the dispatcher owns gh pr checks
--watch, the merge-state verification, teardown, and at-merge issue
closures. Never merge; never touch main.

Report: verdict, findings (functional + mandate), what you fixed, the
PR URL, the pushed sha, the dupscan lines.
```

## 12. Needs a ruling

**Does a user see it? Yes** — a keyboard user's Tab over the armed
capture dialog now lands on the capture-target board picker's field
(from which Return/Space open the flyout and arrows + Return pick a
board), and Shift+Tab walks back to the title field; pointer paths,
the flyout's own grammar, Escape, Return-commit, and everything painted
are unchanged.

**The fix itself needs no new operator ruling: it restores the
already-accepted behaviour.** Citations: the landed #2157 plan §1
(`.artifacts/plans/2026-12-22-capture-dialog-key-mask-plan.md:28`) —
"bare Tab/Shift+Tab walk the dialog's existing 2-stop mask ladder" (the
ladder's second stop is the picker; today it is skipped); the #2154
general type rule (operator ruling 2026-12-21, quoted in the #2157 plan
§2.5 — "every fielded popover takes the keyboard over while it is open
… only the popover's own keys work", "a member found or added later
inherits the posture with no new ruling"); the keyboard-first law
(`docs/ux_planning.org` §2.7: "Every user-visible verb is
keyboard-reachable at minimum via focus navigation"). The PR still
ships keyboard-HELD (§9) — the operator's try-list review IS the
recorded check.

**Decision 21 on #2277 (Tab over the staged track-entry calendar) is
OPEN with the operator — this fix neither depends on it nor pre-empts
it.** Decision 21 asks what Tab should do over the track-entries
calendar (a foreign-settle tear-down there, a different surface and a
different mechanism — the walk never lands the grid because a foreign
flow's settle full-folds the stack, #2277's body). The capture fix
changes one consumption edge inside the capture composition; it touches
no settle, no fold, and no other surface. If Decision 21 lands option 1
("walk into the calendar"), it extends the same #2154 type rule this
fix already follows; nothing here assumes its outcome.

Numbered options (the disposition check this section exists for):

1. **Recommended — land the mapped consumption as the plain bug fix
   that restores the accepted ladder (citations above), keyboard-HELD,
   closing #2282 and #2239 together.** The smallest set of files that
   fixes the re-grab; the census row registers the copy the idiom's law
   demands.
2. Keep today's field-pinned walk and rule the picker pointer-only —
   rejected: it violates the keyboard-first law's letter (§2.7) and
   the #2154 rule's ("only the popover's own keys work" — the ladder
   must reach its own stops), and the acceptance test stays red.
3. Add a dedicated chord that opens the flyout from the title field —
   rejected: it coins a NEW verb (a real operator ruling this plan
   must not pre-make), leaves the walk still skipping the second stop
   (the acceptance test stays red), and duplicates reach the walk
   grammar already provides.

## 13. Mutation hand-off note

A note only — nobody runs mutants in this chunk (operator ruling
2026-12-16; AGENTS §10). If a dedicated mutation chunk ever takes this
surface: the acceptance test is the un-ignored `capture_walk_stays_inside`
plus `capture_walk_lands_the_target_picker_field`; the kill-coordinate
is the consumption edge in `capture-overlay.slint` (a mutant that
degrades the mapped grab back to the blanket `capture-field.grab-focus()`
must be killed by both journeys); scoped-run spelling per
`docs/testing_strategy.org` §13 (pair `--file` with an unanchored
`--re`).

## 14. Completion bookkeeping

- The PR closes **#2282** (this chunk's product defect) and **#2239**
  (the stale-ignore disposition — absorbed; the dispatcher's 2026-12-23
  ruling: the re-word plan is not dispatched as its own PR).
- #2113's 2026-12-23 comment ("the idiom's survey here should count
  capture as the degenerate-shape member, not a hand-copy") is
  satisfied by §4.3's registration — no new issue needed; the census
  counts capture as a registered copy from this chunk on.
- No other backlog entry opens or closes from this plan (the §1 trace
  produced no out-of-scope finding; F8's Inbox guarantee and F14's
  wrap-termination are recorded facts, not debts).
- Deliberately NOT in this chunk: the other five ignored walk pins
  (palette, setter, menu, focus overlay, track/date — #2239's family
  record carries them, each with its own per-host facts); the
  track-entry calendar's Tab semantics (#2277, Decision 21 — the
  operator's); the walk-idiom's shared-component consolidation
  (#2113's "future pass" — the language-limit note stands).
