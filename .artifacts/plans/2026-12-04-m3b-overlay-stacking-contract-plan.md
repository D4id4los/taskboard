# M3b Overlay Stacking Contract — Stage 1 Plan (#1254, chunk M3b-1a)

- **Date**: 2026-12-04
- **Kind**: Stage 1 implementation plan (planning only; Stage 2
  implements under the three-stage dispatch protocol)
- **Issue**: `#1254` (stacked window-level overlay hosts have no
  cross-host stacking contract)
- **Branch**: stage A runs on `feat/ui-m3b-1a-overlay-stacking-sweep`
  (sibling worktree, first commit `468c78e7` — the stage-3 SHA after
  the ruling-branch rebase); stage B runs one
  branch/PR per chunk off `feat/ui-m3b-round-plans` after the
  stage-A journeys commit lands — the per-chunk branch names are in
  §2 stage B
- **Worktree**: stage A:
  `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-feat-ui-m3b-1a-overlay-stacking-sweep`;
  stage B: per-chunk worktrees created off the round-plans branch
  per AGENTS.md §8
- **Base**: `origin/main` @ `d4ef403c`
- **UX journey plan**: `.artifacts/plans/2026-12-04-m3b-overlay-stacking-contract-ux-plan.md`
  (DRAFT — carries rulings R-1…R-3)
- **Round map**: M3b design round, chunk **M3b-1** (overlay/focus
  architecture), slice 1a. Siblings: slice 1b (#870, the sibling
  plan), M3b-2 (#1674), M3b-3 (#1446/#691). 1a and 1b share the
  overlay/focus surface but touch disjoint files (1a: hosts/pointer
  path; 1b: key path + menu) — they may run in parallel.
- **Dispatch posture**: **stage A (the sweep + pins) dispatches
  WITHOUT operator input**; the contract-changing stage B waits on
  the R-1/R-3 rulings. This plan is written so a stage-A dispatch can
  start today.

## 0. Verified facts (exact `file:line` anchors, `origin/main` @ `d4ef403c`)

1. **Every non-`on-anchor` host mounts a full-window absorbing
   underlay.** `crates/taskboard-ui-slint/ui/widgets/anchored-overlay.slint:244–262`
   (`dismissal := TouchArea { width: 100%; height: 100%; … }` with the
   comment stating the hit-test law: "the later sibling is hit-tested
   first, so the panel absorbs its own clicks"). The `on-anchor`
   placement (`:270–300`, the `DismissStrip` four-strip ring from PR
   #1800) bands only the anchor complement.
2. **`ModalDialogHost` carries its own dismissal TouchArea** (inside
   the scrim rectangle, or invisible when `scrim: false`):
   `crates/taskboard-ui-slint/ui/widgets/modal-dialog-host.slint:186–210`
   (`kind == DialogKind.edit` routes outside clicks to `accepted()`,
   else `dismissed()`).
3. **The #1206 fix is the re-anchor keep-alive.**
   `crates/taskboard-ui-slint/ui/app-window.slint:1166–1219` (M1
   editor overlay; the `AnchorMirror` at `:1183–1198` publishes the
   realized panel rect into `DatePickerFacts.picker-anchor-*`), the
   M2 picker host at `:1221–1259` (mounted AFTER the editor, anchored
   on the published rect — the comment at `:1222–1226` states the
   sanction: "the picker's underlay receives exactly the clicks
   neither editor field nor picker panel absorb").
4. **The host mount order** (siblings inside `key-root`,
   `app-window.slint` — key-root spans `:713–:2355`; later mount =
   hit-tested first): editor-overlay `:1166`, date-picker `:1227`,
   habits-pause (on-anchor) `:1287`, habits-quota `:1299`,
   timer-setter `:1318`, track-entries-host `:1374`,
   track-entries-modal-host `:1447`, track-grid-host `:1512`,
   labels modal (detail) `:1554`, labels modal (board) `:1616`,
   board-color-host `:1698`, flyout-host `:1753`, menu-host `:1814`,
   fly-out `ActionMenu` (NOT a host) `:1876`, undo-picker (scrim:
   false) `:1903`, capture `:1945`, palette `:1976+`, focus-overlay
   `:2231`, dropdown-host (deliberately last, #813) `:2258`.
5. **The sanctioned modal-over-dropdown stack is an ordering law.**
   `app-window.slint:1684–1686` ("dropdown-host … mounted after all
   ModalDialogHost / FocusOverlay mounts below (#813) so dropdown
   flyouts hosted inside modal dialogs paint and hit-test above the
   modal scrim") and `:2254–2256`.
6. **The known stacked pairs on `origin/main`:**
   - editor + picker (live stack, sanctioned via re-anchor — fact 3);
   - track-entries panel (`:1374`) + track-form grid (`:1512`): the
     grid anchors at `TrackPanelFacts.form-grid-anchor-*` mirrored
     from a field INSIDE the panel (`ui/compositions/track-entries.slint:230–252`)
     — the grid's underlay covers the rest of the panel: a click on
     the uncovered panel area dismisses the grid only. This is the
     same mechanism #1254 names, in its second live instance, with
     NO re-anchor remedy (the grid must sit on its field);
   - modal dialogs + dropdown-host (sanctioned order, fact 5);
   - menu-host + fly-out (the fly-out is underlay-free, shares the
     menu host's underlay — sanctioned by construction).
7. **Candidate-exclusive pairs to sweep (UNVERIFIED adapter-side):**
   habits-quota (`:1299`) vs timer-setter (`:1318`) (two toolbar-area
   popovers); undo-picker (`:1903`) vs any open host (invoked from
   the menu/chord — the invoke closes the menu first, but a chord
   path may not); capture/palette/focus-overlay (flow-XOR modals —
   exclusive by the flow machine's XOR rule).
8. **The inventories that watch the surface:**
   `tests/inventory/widget_policy_inventory.rs:94–97` (the
   `TouchArea {` pin is 1 — the board-color swatch; a host-layer
   forwarding TouchArea under R-1(b) would move it),
   `tests/journeys/focus_coverage.rs` (the backdrop-exemption
   patterns `:1167`, the menu law `:1737`),
   `tests/inventory/view_mount_inventory.rs`,
   `tests/inventory/seam_inventory.rs`,
   `tests/inventory/modal_dismiss_reachability.rs`,
   `tests/inventory/severing_census.rs`,
   `tests/inventory/ui_purity_inventory.rs`.

**UNVERIFIED (Stage 2 pins first):**

- U-1: the simultaneity truth table for every host pair (which
  presentation states/flows can be open together — derived from the
  mount conditions + the adapter's arming seams; the sweep's
  deliverable).
- U-2: whether the track pair's two-click behavior is what users get
  TODAY on a real pointer (the null-platform journey asserts the
  hit-test; the walkthrough judges the feel).

## 1. Disposition

**SPLIT DISPOSITION.**

- **Stage A (sweep + pins + the law doc) — INTERNAL / NO UX DECISION
  NEEDED**: it changes nothing a user can perceive (facts, tests, and
  a documentation annex). No UX journey plan is required for stage A
  itself under AGENTS.md §7's wording — no new verb, badge, view, or
  setting; pure pinning of existing pointer behavior. (The UX plan
  above exists because the CONTRACT choice R-1 can change perceivable
  behavior; stage A only feeds that ruling.)
- **Stage B (the ruled contract, if it changes anything perceivable —
  R-1(b) forwarding or R-1(a) exclusivity) — NEEDS THE OPERATOR
  RULING**: dispatch only after the UX plan is accepted; the UX plan's
  stories/journeys are the stage-B acceptance contract.

**Ruling status (operator, 2026-12-04) — R-1 DECIDED: THE HYBRID.
C-4 DECIDED: OPTION (A), CLOSE ONLY THE CHILD.** The operator ruled
on the strength of the UX plan's R-1 preface + the option-(d)
evaluation: **R-1 = the hybrid** — nest the five child surfaces
(editor + date picker; track panel/modal + grid; time field + quick
list; capture dialog + target dropdown; menu + fly-out — the last
already nested) inside the parent's host via ONE standard no-underlay
child panel (the menu fly-out's construction promoted to the standard
widget library), declared after the parent host; for the independent
surfaces (undo picker, menu opened over an overlay, timer-setter /
habit-quota / habit-pause twins): one independent overlay at a time.
**C-4 = (a)**: a click on the parent's empty space while a child is
open closes ONLY the child (outside click closes the topmost), via a
child-first dismissal ladder in the existing adapter seams. The
operator additionally asked to SEE A MOCKUP FIRST of a
translucent/blurred backdrop for the independent overlays (e.g. the
undo picker) before that VISUAL change is decided — the mockup sheet
lives at
`.artifacts/reports/2026-12-04-independent-overlay-scrim-mockups.html`
(mockup only; not part of stage B's scope). R-2 stands (the stage-A
sweep feeds the annex); R-3 is amended by the ruling ("one named
child-panel pattern"; the `AnchorMirror` carve retires). **Stage B is
dispatchable** — the chunk map is §2 stage B below (B1–B4). Stage A
(this plan's §2 stage A, untouched) proceeds on its sibling branch
(`feat/ui-m3b-1a-overlay-stacking-sweep`, first commit `468c78e7` —
the mount-order inventory + the stacked-pair truth table landed; the
behavior-pin journeys commit follows); stage B branches off
`feat/ui-m3b-round-plans` after the stage-A journeys commit lands, so
the pins it flips exist.

## 2. Stages (three-stage dispatch, TDD at the lowest layer)

### Stage A — the sweep + the pins (dispatchable now, no ruling)

1. **TDD step 1**: the simultaneity truth table as a failing test —
   a structural test enumerating every host mount in
   `app-window.slint` (source-order assertion, the mount list of fact
   4) and asserting each pair's sanctioned relation from a
   data-table-in-test (pair → relation: re-anchored / order-sanctioned
   / exclusive-by-flow / exclusive-by-adapter (TO VERIFY) / stacked-
   accepted). The test FAILS on any adapter-exclusivity row the sweep
   cannot substantiate — driving the sweep's adapter reads.
2. **The sweep**: for each of the ~20 mounts, read the mount
   condition + the adapter arming seam; record the pair table in the
   contract doc (`docs/widget_interactions.org`, a new "Stacked
   window-level overlay hosts" section naming #1254 as the intake and
   the ruled R-1 option as the law once accepted — stage A lands the
   section marked "the law: pending R-1" with the pair table filled).
3. **The behavior pins**: the four journeys of the UX plan §8 that
   are ruling-independent (US-1's #1206 pin, US-3's #813 pin, US-4's
   exclusivity rows per the swept truth, US-2's TODAY-behavior pin —
   pinned as `..._currently_pins_...` ONLY IF the ruled outcome
   differs from today; under R-1(c) today IS the ruled outcome and
   the pin is permanent).
4. **Inventories**: expected no-delta across
   `widget_policy_inventory.rs`, `focus_coverage.rs`,
   `view_mount_inventory.rs`, `seam_inventory.rs`,
   `modal_dismiss_reachability.rs`, `severing_census.rs`,
   `ui_purity_inventory.rs` — stage A asserts each unchanged against
   the byte-identical baseline (no code change lands in stage A
   beyond tests + docs; any inventory movement is a stage-A defect).
5. **mutation-accepted.txt impact**: none (tests + docs only).
6. **Schema/wire/`StateCommand` impact: NONE** — no merge hold.
7. **Verification gates**: pre-commit hooks + flock-wrapped
   `scripts/run-quality-gates.sh cargo nextest run --workspace`
   (never the coverage trio in-subagent; the dispatcher owns the
   full §10 suite). The UX gate is NOT run at stage A (the UX plan is
   DRAFT; stage B runs it).

### Stage B — the ruled contract (DECIDED: the hybrid + C-4(a)) — dispatchable chunks

**Ruling recorded (2026-12-04): R-1 = the hybrid, C-4 = option (a)**
(see §1's ruling-status block). Stage B is written as four
dispatchable chunks for the three-stage protocol; B3 is
adapter-only and may run parallel to B2, everything else sequences
B1 → B2a → B2b → B2c → B2d → B2e → B4. Each chunk = one branch/PR
(`<category>/<scope>-<desc>`), pre-commit hooks + flock-wrapped
`scripts/run-quality-gates.sh cargo nextest run --workspace` inside
the subagent (never the coverage trio in-subagent — the dispatcher
owns the full §10 suite, the CI watch, and teardown per
`docs/agent_dispatch.org`). Shared invariants for every chunk:

- **Golden impact: ZERO expected everywhere** (the contract is
  hit-routing + mount grammar — pixel-inert when each child panel
  renders at the same rect its window-level host rendered at).
  Assert with the byte-identical golden baseline, NEVER
  re-baseline. Per-chunk canaries named below; a shifted canary is
  a defect (anchor-binding divergence), fixed on the branch.
- **Schema/wire/`StateCommand` impact: NONE** (UX plan §7) — no
  merge hold, no `messages.rs`/`requests.rs`/`actions.rs` change.
- **mutation-accepted.txt impact: none expected** — the child panel
  re-uses the `AnchoredOverlay` geometry helper (no new pure
  placement math) and every new adapter arm is test-covered. Any
  real survivor follows the lane law (exact line + reason + issue
  ref); coverage gaps are NEVER accepted to go green.
- **The scrim question is OUT OF SCOPE for all chunks** — it is an
  undecided visual (`2026-12-04-independent-overlay-scrim-mockups.html`);
  no chunk may paint it.

#### B1 — the standard child-panel widget (`feat/ui-m3b-b1-child-panel`)

The C-1 condition: the fly-out construction promoted into the
standard library, plus the C-4(a) knob on the parent host.

1. **API** — new `crates/taskboard-ui-slint/ui/widgets/child-overlay-panel.slint`:
   `ChildOverlayPanel` — a window-space anchored panel that mounts
   **no dismissal underlay** (the no-underlay law: unlike
   `AnchoredOverlayHost`, no full-window `TouchArea`; a click that
   does not land on the child's own rows falls through to whatever
   sits beneath — the parent panel's dead-space TouchArea or the
   parent host's underlay), re-uses the `AnchoredOverlay` geometry
   helper (anchor-x/y/width/height, viewport-width/floor,
   below/above flip identical to the host's law 4), properties
   `panel-preferred-width` / `panel-max-width`, an optional
   `scrim` arm kept for the modal-child shape (P6 never uses it —
   the abort-confirm keeps its two-host modal form; the arm exists
   so a future modal-child needs no new widget). The panel body is
   `@children` (the mount site's rows), chrome owned by the mount
   site exactly as today.
2. **The parent-host knob (C-4a)** — `anchored-overlay.slint`'s
   `AnchoredOverlayHost` gains `in property <bool> child-open:
   false;` and `callback child-dismissed();`; the panel's absorbing
   dead-space TouchArea routes `clicked => { if (root.child-open)
   { root.child-dismissed(); } }` (absorbs silently when
   `child-open` is false — byte-identical default). No underlay
   change, no forwarding.
3. **The mount grammar (C-2)** — declared directly after its parent
   host, under the parent's presentation gate AND'd with the
   child's own open flag (so the unmount can never linger). Written
   into the widget header comment (the law text lands in B4).
4. **TDD steps** (probe tests at the lowest layer — new
   `tests/probes/child_panel_probe_tests.rs`, the
   `overlay_migration_probe_tests.rs` template): (i) the no-underlay
   law — a click landing outside the child panel but inside the
   parent host resolves on the PARENT's underlay/seams (never
   swallowed by a child-owned layer); (ii) the hit-test order — the
   child declared after the parent paints and hit-tests above the
   parent panel (a click on an overlapping pixel reaches the child's
   rows); (iii) the knob — with `child-open` true a dead-space click
   emits `child-dismissed` and NOT the parent's `dismissed`; with it
   false the dead space absorbs silently (the default posture);
   (iv) the geometry — the placed rect equals `AnchoredOverlay`'s
   output for the same anchor (byte-equal to the host's placement
   law). Write (i)–(iv) red, implement, green.
5. **Golden impact**: zero — B1 mounts nothing (the widget is
   additive; the knob defaults false). Canary: the whole golden set
   byte-identical.
6. **Inventories**: `widget_policy_inventory.rs` — the new panel's
   dead-space TouchArea and the host knob join the sanctioned
   host-family list (update the exemption list with the widget
   named; the `TouchArea {` pin at `:94–97` moves only if the
   inventory counts ui/widgets/ globally — reconcile on the branch,
   the delta is a test-file edit, not a policy change).
   `seam_inventory.rs` — register the host's `child-dismissed`
   callback (handled at the mount sites from B2 on; until then it
   has no Rust seam — register with the "host-layer knob, routed at
   mount sites" note the inventory's shape provides). Others
   no-delta expected.
7. **Gates**: pre-commit hooks + flock-wrapped
   `scripts/run-quality-gates.sh cargo nextest run --workspace`.

#### B2 — migrate the four child pairs + the P5 C-4 face (five commits)

Each commit: declare the child per the B1 grammar, route the
child-first ladder adapter-side (the parent's existing dismissal
seam resolves child-open first: close the child via its EXISTING
dismiss seam, else the parent's own resolution — C-3, no new Rust
seams), flip that pair's pins, keep goldens byte-identical.

**B2a erratum (stage-2/3 finding, 2026-12-05)**: for the editor
pair the ladder is routed AT THE MOUNT SITE, per the B1 mount
grammar — the editor host's `dismissed` resolves child-first in
Slint (picker open → `date-picker-dismiss-requested()`, else
`date-editor-focus-lost()`); the Rust `date-editor-focus-lost`
seam is ALSO the `DueEditor` field's own focus-lost, so routing
adapter-side there dropped the default-open picker on every field
focus move. B2b–e take their route from the B1 widget header
("the mount site routes `child-dismissed` to the child's dismiss
seam"): a parent whose dismissal seam is its own alone may route
adapter-side; one that shares a focus-lost seam routes at the mount.
Two more B1-grammar facts B2a established: the unit carries the
parent's gate and the child its own open bit (the B1 header — not
"the editor's gate AND the picker flag" on one element), and a
child rooted at a click-to-focus `FocusScope` turns that off at the
mount (`DatePicker.grid-focus-on-click: false`) so its dead-space
press falls through to the parent's layers instead of moving focus
and settling the parent.

- **B2a — P1 editor + picker (`fix/ui-m3b-b2a-editor-picker-child`)**:
  declare the picker as `ChildOverlayPanel` directly after
  `editor-overlay` (gate: the editor's gate AND
  `task-model.date-picker-open`); bind the anchor to
  `editor-overlay.panel-x/y/width/height` DIRECTLY; **retire the
  #1206 carve** — delete the `AnchorMirror` element
  (`app-window.slint:1183–1198`) and the
  `DatePickerFacts.picker-anchor-*` round trip; the editor host gets
  `child-open: task-model.date-picker-open` +
  `child-dismissed => root.date-picker-dismiss-requested()`; the
  adapter routes the editor host's `dismissed`
  (`date-editor-focus-lost`) child-first. **Tests to flip**: the
  probe pin at `overlay_migration_probe_tests.rs:525–530` (the raw
  pointer path with the picker open reads "dismissal by design" —
  re-pinned to the nested one-click outcome, test renamed off
  `..._currently_pins_...` wording if the stage-A journeys commit
  used it); the landed stage-A inventory rows
  (`the_reanchored_and_inside_older_pairs_read_their_anchor_mirrors`
  — the editor pair's mirror read becomes the direct sibling
  binding; `the_stacked_pair_truth_table_carries_the_swept_relations`
  — the ReAnchored row becomes NestedChild; the mount-order list
  loses the date-picker host head); the journey `us1_s1` renames to
  `..._mounts_nested_child` with §6 amended by the same-commit
  erratum (the nomination stays in
  `tests/journeys/m3b_overlay_stacking_journeys.rs`). **Golden
  canary**: `due-editor-datepicker-1.0-1000.png` byte-identical
  (the child renders at the editor panel's realized rect — the same
  rect the mirror published; a shift = anchor-binding divergence,
  fix the binding). UNVERIFIED: none load-bearing.
- **B2b — P2 track panel/modal + grid
  (`fix/ui-m3b-b2b-track-grid-child`)**: the same child declared
  after `track-entries-host` (task-detail face) AND after
  `track-entries-modal-host` (centered face) — two declarations,
  one widget, the grid's open flag
  (`track-form-grid-open`) AND'd per face; the field-rect anchor
  mirrors (`track-entries.slint:225–252`) stay (C-5); both parent
  hosts get the knob + `child-dismissed =>
  root.track-form-grid-dismiss-requested()`; the adapter routes both
  parents' `dismissed` seams child-first. **Tests to flip**: the
  stage-A two-click pin (`us2_s2_..._currently_pins_...` — exact
  name per the stage-A journeys commit, UNVERIFIED until it lands;
  the flip renames it to the ruled one-click outcome
  `us2_s2_panel_click_reaches_panel_one_click`), the stage-A
  AnchoredInsideOlder rows (both instances → NestedChild). **Golden
  canary**: `track-entries-1.0-1000.png` byte-identical (no golden
  captures the grid open; the panel's own pixels unchanged).
- **B2c — P3 time-field quick lists
  (`refactor/ui-m3b-b2c-quicklist-child`)**: per-parent
  `ChildOverlayPanel` mounts for the four sites (picker host,
  timer host, track panel host, track modal host), anchored on the
  per-parent field bindings; **retires the site-keyed single
  `flyout-host`** (`app-window.slint:1753–1796`) and the
  `TimeFieldFacts.site` discrimination (the four-site mirror at
  `time-field.slint:106–132` simplifies to per-parent bindings);
  each parent gets the knob routed to the site's existing
  quick-list dismissal ladder seam. **Tests to flip**: the
  flyout-host site-key tests and the mount-order rows that list
  `flyout-host` (the stage-A SWEPT_ORDER updates); the quick-list
  ladder tests re-pin child-first. **Golden impact**: zero — no
  golden captures a quick list open; the fields' pixels unchanged.
  UNVERIFIED: none (the evaluation verified no modal-embedded
  TimeField consumer exists today — keep as a pinned structural
  fact, the quick-list child is only declared under overlay-host
  parents).
- **B2d — P4 capture dialog + target dropdown
  (`fix/ui-m3b-b2d-capture-dropdown-child`)**: the one
  modal-embedded dropdown consumer (`capture-overlay.slint:60–70`
  → `DropdownFacts.capture-target`) becomes a `ChildOverlayPanel`
  declared directly after the capture mount — a window-space
  sibling that may overflow the dialog panel (verified: the capture
  body has no `Flickable`/`clip`), no scrim (light-dismiss family);
  the adapter's capture seams re-route child-first
  (`DropdownFacts.open = false` ladder). **Tests to flip**: the
  journey `us3_s1` for the capture face (mounts as the dialog's
  child, not the above-scrim window-level host); the stage-A
  OrderSanctioned row for the modal+dropdown pair re-worded
  (modal-embedded consumers are nested children; `dropdown-host`
  keeps its mount position for the view-level consumers). **Golden
  canaries**: `capture-overlay-1.0-{600,1000,1500}.png`
  byte-identical (none captures the dropdown open; the dialog's
  pixels unchanged).
- **B2e — P5 menu + fly-out: the C-4 face
  (`fix/ui-m3b-b2e-menu-flyout-deadspace`)**: the fly-out's mount
  already conforms (SharedUnderlay, the sanctioned non-host shape —
  no re-mount). The C-4(a) law applied uniformly gives the menu root
  panel's dead space the child-first route: `menu-host` gets
  `child-open: menu-active-group >= 0 && !compact` +
  `child-dismissed => root.menu-level-back()`. **This is the law's
  one perceivable regression-risk delta**: today the root panel's
  dead space absorbs the click (fly-out stays); under the law it
  closes only the fly-out (level-back — the same semantics as
  Escape and the fly-out's own back row). Pinned by a new journey
  test (`us5_s1_menu_root_deadspace_level_back`, UX plan §US-5);
  the walkthrough judges the feel, a MAJOR finding routes back to
  the operator. **Golden impact**: zero — no golden clicks; the
  `action-menu-1.0-*.png` goldens capture no dead-space click.
  UNVERIFIED: the compact face replaces the fly-out inside the
  panel (no separate child) — the knob is compact-inert by its
  gate.
- Every B2 commit carries: the byte-identical golden assertion, the
  stage-A inventory row updates named above, and §6 erratum edits
  for any renamed journey nomination.

#### B3 — the modality rule for the independent surfaces (`fix/ui-m3b-b3-modality`)

Adapter-only; may run parallel to B2 (disjoint files: `src/adapter/`
vs B2's `ui/`). **The per-surface rule, decided from the adapter
code: CLOSES-THE-OTHER everywhere** (never refuse) — the takeover
convention is already the adapter's built shape for the two
modal-takeover surfaces (same verb = same behaviour across surfaces,
the doctrine bar's consistency row), and refusals would mint a new
typed notice path per opener for no user value:

| Surface | Opener site (evidence) | Already closes | B3 adds |
|---|---|---|---|
| Menu | `UiEffect::OpenMenu` (`src/adapter/effects.rs:105–137`): settles foreign flows, kills the tooltip + dropdowns, resets editing facts | flows, dropdown flyouts, tooltip | the settle disarms the open VM modals (habit-quota, timer-setter, habits-pause, export-dialog, habit-history shell booleans) — the stage-3 sweep revision proved the chord route LIVE over the mask-less surfaces (`timer-setter + menu-host` StackedAccepted: the setter arms no key head, so the Global chord resolves over it; the habit-quota's own total mask already blocks its row — `habits-quota + menu-host` is ExclusiveByMask, the settle's quota disarm is defensive) |
| Undo picker | `UiEffect::UndoBranchesOpen` (`effects.rs:81–110`): the same trio; already closes the shell menu (sweep-asserted in `shell.rs`) | flows, tooltip, menu, editing facts | the same VM-modal disarm (the stage-3 revision's `timer-setter + undo-picker` StackedAccepted row; the quota's row is ExclusiveByMask — its total mask already blocks the chord) |
| Timer-setter | `on_timers_setter_opened` (`src/adapter/seams/timer.rs:210`) flips only its own flag | nothing | disarm habits-quota + habits-pause on open |
| Habit-quota | the `(Flow::None, UiEffect::HabitQuotaEdit)` arm (`src/adapter/interpret.rs:805–830`) arms only itself | nothing | disarm timer-setter + habits-pause on arm |
| Habit-pause | the `(_, UiEffect::HabitPauseOpen)` arm (`interpret.rs:524–536`) + the `on_habits_pause_asked` seam (`seams/habit.rs:177`) arm only themselves | nothing | disarm timer-setter + habit-quota on arm |

Pointer-grammar note (amended by the stage-3 sweep revision): the
sweep's stage-A verdict scoped quota vs timer-setter as pointer-
exclusive — the DIRECT openers are pointer clicks outside the other
popover's panel, so the first underlay eats the second opener's
click and they cannot co-open by direct pointer today. The stage-3
revision found the co-open route LIVE already: the setter arms no
key mask, so the Global menu/undo-picker chords resolve over it
(the timer-setter StackedAccepted rows; the menu row's quota arm
then interposes the quota over the armed setter), and the row is
re-verdicted StackedAccepted in the inventory. The cross-close
converts the accidental exclusion into a structural adapter
invariant and retires exactly those live non-pointer routes — which
is why B3's settle must cover the timer-setter on every opener row
of the table above.

**B3 erratum (Decision 27, issue #1825, operator ruling
2026-12-16; recorded 2026-12-17)**: the Menu and Undo-picker rows'
"B3 adds" cells above name export-dialog and habit-history among
the shells the settle disarms ("habit-quota, timer-setter,
habits-pause, export-dialog, habit-history shell booleans") — the
LANDED `settle_sibling_popovers`
(`crates/taskboard-ui-slint/src/adapter/sync.rs:1052-1069`) disarms
the three popovers ONLY. The dialogs stayed out deliberately: both
arming heads (`ContextId::ExportDialog`, `ContextId::HabitHistory`)
are total masks (the presets' masks list, `keymap/presets.rs`;
`keyscope.rs` returns the mask head + `ViInsert` + `Global` over
each armed dialog), so a settle over them is unreachable by any
chord — unreachable-by-construction code, the exact shape Decision
27 rejects. The ruling records both dialogs as modal OUTSIDERS of
the independent-overlay family, and the pair table
(`tests/inventory/overlay_host_stacking_inventory.rs`) carries the
verdicts: the four `ExclusiveByMask` rows (each dialog ×
menu-host / undo-picker), the B3b `ExclusiveByAdapter` row for
habits-pause × export-dialog, and — the UNVERIFIED block's first
half, resolved — habit-history's opener
(`open_habit_history_from_subject`) joined NO settle and stays out
per the ruling, so its Today-bound `Ctrl+Shift+i` chord over the
mask-less setter and pause editor remains a live co-open route,
recorded as two `StackedAccepted` rows (today's grammar, not a
defect).

1. **TDD steps**: flip the landed stage-A test
   `the_quota_and_setter_families_carry_no_adapter_cross_close` to
   assert the cross-close EXISTS (red) → implement the three
   cross-close arms + the two settle extensions (green); add the
   journey pins `us4_s1_exclusive_pair_opener_pinned` and
   `us4_s2_chord_takeover_closes_armed_vm_modal` (UX plan §4 US-4);
   the stage-A StackedAccepted rows re-pin as ExclusiveByAdapter in
   the pair table.
2. **Golden impact**: zero (adapter presentation flags only — no
   pixel change on any surface).
3. **Inventories**: `overlay_host_stacking_inventory.rs` (the pair
   table rows), `modal_dismiss_reachability.rs` (the popover
   dismissal paths unchanged — verify no-delta), `seam_inventory.rs`
   (no new seams — the arms live inside existing effect/seam
   handlers).
4. **Gates**: as the shared invariants above.
5. **UNVERIFIED** (extended by the stage-3 sweep revision): whether
   the export-dialog/habit-history/other VM-modal OPENERS need
   symmetric settles (opening export over an armed quota), and —
   the revision's addition — the REST of the Global-bound opener
   family over the armed TIMER-SETTER: the setter arms no key
   mask, so every Global chord resolves over it (the table pins
   menu-host and undo-picker; export/palette/the flow chords ride
   the same route) — B3's settle scope must decide whether those
   openers join closes-the-other or the two-click stack is
   accepted for them. The stage-A truth table owns the complete
   row set; B3 implements exactly the rows the table marks live,
   and the table's post-B3 re-pin records any row left
   ExclusiveByPointerGrammar deliberately.

#### B4 — the law docs (`docs/ui-m3b-b4-overlay-law`)

1. `docs/widget_interactions.org`: the stage-A "Stacked window-level
   overlay hosts" annex section (law-pending-R-1) is finalized as
   THE overlay law section, replacing the ad-hoc notes: (i) the
   nesting clause (C-2's mount grammar: child sibling directly after
   the parent host, same gate AND the child's open flag); (ii) the
   no-underlay child-panel law (one host, one underlay, both
   surfaces in one mount unit; the fly-out construction is that
   widget — the sanctioned non-host ad-hoc shape retires into the
   library); (iii) the C-4(a) dead-space law (close only the child;
   the child-first ladder routed in the existing adapter seams); (iv)
   the modality rule for the independent surfaces (one at a time,
   closes-the-other, the per-surface table from B3); (v) the pair
   annex = the stage-A truth table re-written to the ruled relations
   (NestedChild joins the vocabulary; ReAnchored/AnchoredInsideOlder
   retire; StackedAccepted chord rows become ExclusiveByAdapter).
2. **The #813 `dropdown-host`-last law: the mount POSITION survives
   unchanged; the WORDING changes.** Old reason: "mounted after all
   ModalDialogHost/FocusOverlay mounts so dropdown flyouts hosted
   inside modal dialogs paint and hit-test above the modal scrim" —
   after B2d no modal-embedded window-level dropdown consumer
   remains. New wording: dropdown-host stays a window-level mount
   (and keeps its late position) FOR THE VIEW-LEVEL dropdown
   consumers — the settings rows inside the settings `Flickable`,
   the board-bar switcher, the task-view importance/urgency pickers
   — whose parent is the view, not an overlay host; a parent that
   scrolls or clips cannot host an overflowing child (the round-5
   D6 F9/F14 history is the boundary's proof), so those consumers
   keep the window-level host and its #813 order. Modal-embedded
   dropdowns are nested child panels from B2d on.
3. `docs/ux-surface-census.org`: the census slice for the ruled
   contract (the child-pair pointer outcomes + the modality rule).
4. **Golden impact**: zero (docs-only). **Gates**: pre-commit hooks
   (the tree's clippy/fmt hooks run on the docs commit; no cargo
   test delta).

## 3. Risks

- **Stage-B dispatch ordering depends on stage A's journeys commit**:
  the two-click pins B2 flips (`..._currently_pins_...`) live in that
  commit (UNVERIFIED exact names until it lands on
  `feat/ui-m3b-1a-overlay-stacking-sweep`); B2 must not start before
  it lands, or the flips re-create pins stage A owns.
- **The C-4(a) P5 delta (menu root dead space → level-back) is the
  one deliberate perceivable regression risk**: today the click
  absorbs; the law closes only the fly-out. Pinned by
  `us5_s1_menu_root_deadspace_level_back`; the walkthrough judges the
  feel, a MAJOR finding routes back to the operator (as with any
  ruling, never improvised away on the branch).
- **The golden canaries are load-bearing**: every B2 commit asserts
  the byte-identical golden baseline; a shifted canary
  (`due-editor-datepicker-1.0-1000.png` above all) means the child
  anchor binding diverges from the retired mirror's rect — fix the
  binding on the branch, never re-baseline.
- **B1's inventory reconciliation** (`widget_policy_inventory.rs`'s
  TouchArea pin, `seam_inventory.rs`'s callback manifest) may move
  counts when the child panel + knob land: the deltas are test-file
  edits naming the sanctioned widget, never policy weakening — if a
  delta cannot be expressed as a sanctioned-family addition, STOP and
  route back to the plan.
- **Stage A's source-order assertion couples the test to
  `app-window.slint`'s formatting** — keep the matcher
  whitespace-tolerant (the inventory's existing source-scan patterns
  are the template); B2's mount-order updates inherit the same
  tolerance.
- **The scrim question stays out**: a stray scrim paint in any B
  chunk is a scope defect — the operator has not ruled the visual
  (`2026-12-04-independent-overlay-scrim-mockups.html` awaits the
  ruling).
