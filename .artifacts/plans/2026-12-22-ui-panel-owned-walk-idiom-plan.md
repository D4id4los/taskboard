# [Plan] The Panel-Owned Walk Idiom — Pattern Note + Shared Census Oracle (#2113)

- **Date**: 2026-12-22
- **Kind**: stage-1 chunk plan (three-stage dispatch; branch
  `refactor/ui-panel-owned-walk-idiom-2026-12-22`, off `origin/main` @
  `717482384`). Effort:low; labels `refactoring`, `dx`; scope:existing.
- **Origin**: `gh issue view 2113` (the whole brief, normative); the
  #2109 precedent (closed, consolidated in PR #2133); the #2102
  originating artefact `.artifacts/plans/2026-12-21-habit-quota-popover-walk-plan.md`
  (§3.6/§10 prescribe the labels idiom verbatim).
- **Merge class**: test-only + docs → merges on green. **Zero golden
  bytes** (no production `.slint` edit — §2/D2). **Zero keymap-snapshot
  rows** (no keymap/keyscope edit). Any golden diff on this branch is a
  plan-vs-code defect: STOP and report.
- **Status**: READY.

## 0. Facts inventory (every claim read on this tree, `717482384`)

### 0.1 The idiom and its global

`crates/taskboard-ui-slint/ui/mask-walk-facts.slint:12-30` — the
`MaskWalkFacts` global: `armed` is adapter-derived (the site table),
`extent`/`cursor` are the mounted host's pushes, `focus-index`/`nonce`
carry the adapter's clamped stop back (the `mask-focus` seam,
`app-window.slint:2958-2963`). The adapter's armed-site table is
`mask_armed` (`src/adapter/sync.rs:1968-1986`): Palette, Capture,
TimerSetter, HabitQuota, FocusOverlay, TrackEntries, DueEditor,
ScheduledEditor, RecurEditor, LabelsOverlay, BoardColorPick. The Tab
hand-off arms per panel (`src/adapter/sync.rs:788-793` setter,
`:834-840` quota; `:2188-2191` publishes `armed` every pass).

### 0.2 Copy census — the FULL four-leg idiom (panel-owned extent push +
armed consumption edge → grab map + per-stop cursor pushes) lives in
exactly THREE compositions, matching the issue:

**Copy 1 — `LabelsOverlay`, `crates/taskboard-ui-slint/ui/compositions/labels-overlay.slint`** (the idiom's origin)
- Leg 1 extent push: `out property <int> watch-extent: root.form-open ? 9 : 3;` `:149`; init seed (extent + cursor 0) `:150-153`; `changed watch-extent` re-seed `:154-156`.
- Leg 2 consumption edge: `:176-181` — `changed watch-mask-nonce` gated on `MaskWalkFacts.armed` → `root.grab-mask-control(MaskWalkFacts.focus-index)`.
- Leg 3 grab map: root map `function grab-mask-control` `:167-174` (0 → `panel-scope.focus()`, else `close-btn.grab()`), PLUS the conditional mounts' own edges/maps: the add button `:210-219` (index 1 + its cursor push) and the form's 7-index map `:252-262` (indices 1..7 → title-field/colour-field/sv/hue/grid/commit/discard).
- Leg 4 cursor pushes: close via `watch-close-focused` → `watch-extent - 1` `:157-163`; panel scope via `watch-panel-focused` → 0 `:164-166`; add button in-element → 1 `:218-219`. (The form's stops 1..7 push no in-panel cursor — the host clamp covers them; the push set is per-row data, not a fixed law.)
- Host bindings: `app-window.slint:1926` (`walk-stops: labels-panel-detail.watch-extent;`) and `:1987` (`labels-panel-board.watch-extent;`) — the panel mounts twice.

**Copy 2 — `TimerSetter`, `crates/taskboard-ui-slint/ui/compositions/timer-setter.slint`** (#2090/PR #2110)
- Leg 1: `out property <int> watch-extent: preset-count + 11;` `:92`; init seed `:94-97`; `changed watch-extent` re-seed `:98-100`.
- Leg 2: `:107-112` — same normalized edge block as copy 1. The comment `:104-106` records WHY the map dispatch is law: "never a blanket panel-scope re-grab (the old degenerate clamp this replaces; it pinned every walked Tab onto the scope and made the commit unreachable)".
- Leg 3: `function grab-mask-control` `:113-133` (0 → scope; presets `1..preset-count`; label `+1`; time-row `+2..+5`; day `+6/+7`; insist `+8/+9`; commit `+10`).
- Leg 4: seven push sites `:135-176` — scope 0 `:136-141`, presets `:142-147`, label `:148-153`, time-row `:154-159`, day `:160-165`, insist `:166-171`, commit `:172-176`.
- Host binding: `app-window.slint:1513` (`timer-setter-panel.watch-extent;`).

**Copy 3 — `HabitQuotaEditor`, `crates/taskboard-ui-slint/ui/compositions/habits.slint`** (#2102)
- Leg 1: `out property <int> watch-extent: 4;` `:779`; `changed watch-extent` re-seed `:780-782`; init seed + mount grab `:822-826` (the init grab is THIS panel's recorded mount-cure — the height-transition grab is dead on a panel born at final height; the plan's §2.3 comment `:810-821` records the measurement).
- Leg 2: `:786-792` — same normalized edge block.
- Leg 3: `function grab-mask-control` `:793-803` (0 minus, 1 plus, 2 kind-phrase, 3 save-quota).
- Leg 4: four in-element pushes — `:836-840` (→0), `:852-856` (→1), `:861-865` (→2), `:875-879` (→3).
- Host binding: `app-window.slint:1480` (`quota-editor.watch-extent;`).

### 0.3 The fourth masked panel — a VARIANT, not a fourth full copy

The board colour strip (inline in `app-window.slint`, the `board-color-host`
mount) carries legs 2-4 with leg 1 spelled HOST-side:
- Consumption edge + inline 5-stop map: `app-window.slint:2106-2115` (0 → `strip-panel-scope.focus()`, 1-4 → `strip-assembly.focus-colour-field()/focus-sv()/focus-hue()/focus-grid()`).
- Scope cursor push: `:2119-2123` (`watch-panel-focused` → 0).
- Arm-focus landing (one-shot latch + `changed height`): `:2126-2141`.
- Extent: HOST-declared literal `walk-stops: 5;` `:2078` — no panel-owned `out property watch-extent`. The comment `:2098-2105` names it "the walk clamp's host half (US-2/W-2, D-W2; the labels panel's landing shape)".
It defines no `grab-mask-control` function, so the census's
exhaustiveness key (§2.2) does not reach it. Its drift risk is carried by
the m3b board-colour journeys (`tests/journeys/m3b_board_colour_entry_journeys.rs:64`,
`:447`).

### 0.4 The non-idiom families (classified, deliberately outside the census)

Armed-gated edges WITHOUT a grab map — single-stop or fixed-grab shapes,
each with its own behavioural pins: `date-picker.slint:168-174` (self.focus +
cursor 0, the mask-stop mount arm `:158-163`), `recur-editor.slint:117-122`,
`focus-overlay.slint:34-39`, `capture-overlay.slint:30-35`,
`search-palette.slint:53-57`, `due-editor.slint:72` (cursor push only),
`track-entries.slint:213-219` (bounds check) and its per-row edges
`:456-468`/`:554-565` (the list variant). The GENERIC HOST CLAMP is shared
infrastructure, pinned once each: `AnchoredOverlayHost`
(`widgets/anchored-overlay.slint:230-248`, `arm()` + clamp edge) and
`ModalDialogHost` (`widgets/modal-dialog-host.slint:187-208`). `ui/views/`
has no `MaskWalkFacts` use at all (grep over `ui/`).

### 0.5 Behavioural coverage map (what pins the semantics today)

- The SHARED behavioural walk oracle already exists: `assert_modal_walk_stays_inside`
  (`tests/journeys/focus_coverage.rs:1145-1194` — mount focus parity, Tab/Shift+Tab
  never escape the subtree, every visible stop visited, reading order, mirrored).
  Applied to SearchPalette/CaptureOverlay/ActionMenu/TimerSetter/FocusOverlay/
  TrackEntriesPanel/DatePicker (`:1759-1930`). It does NOT cover the labels
  overlay, the quota popover, or the strip.
- Labels: `tests/journeys/labels_palette_journeys.rs:296-336` — `us40_s5_the_host_walk_tracks_the_panel_extent_through_the_form_flip` pins the #854 single-source law behaviourally (3 → 9 through the form flip, full ladder, wrap; "a host literal drifting from the panel's law clamps the cursor at its stale extent minus one").
- Quota: `tests/journeys/habit_family_journeys.rs:524-691` — `us4_s1` stay-inside+wrap, `us4_s1` backwards face, `us4_s2` commit pair, escape/census rebaseline legs.
- Setter: focus_coverage `timer_setter_walk_stays_inside` `:1827-1828` + the #2090 commit-walk legs (`board_drag_and_timers_journeys.rs:1668+`).
- Shared typed oracle: `mask_facts(harness) -> (armed, extent, cursor)`
  `tests/journeys/journeys_support.rs:539-547` (promoted so the quota legs
  call ONE definition), plus `step_tab`/`step_shift_tab` `:549-563`.

### 0.6 Docs landscape (the note's home decision)

- **Neither the #854 extent law nor the #2109 census-latch note exists in
  ANY docs file today.** `grep -rn "854\|2109" docs/` → zero hits. The
  walk law's living home is `docs/widget_interactions.org`:
  "Base implementations & the mount checklist" (six steps; step 5
  "Declare `walk-stops` and the `initial-focus` index; delete any
  per-widget mask ritual" — ~`:1103-1110`) and the host-integration line
  "the host owns extent/cursor; the composition keeps only its own focus
  grab" (~`:1088-1090`). Both carry the D-W1-4 HOST spelling; the #854
  PANEL spelling (the panel owns `watch-extent`, the host binds it)
  lives only in `.slint` comments (`labels-overlay.slint:144-148`,
  `timer-setter.slint:90-91`, `habits.slint:776-778`,
  `app-window.slint:1512`) and journey comments. `docs/coding_guidelines.org`
  §5 ("State Sharing and Synchronization", `:179-195`) carries UI-idiom
  bullets (the section-gating-mounts rule, `:186-190`) — precedent for a
  pointer.
- The mount checklist's step 5 as written actively MISLEADS for the
  panel case: "delete any per-widget mask ritual" is true for generic
  hosts and false for panels with scope-local stops (the ritual IS the
  idiom, structured). The note must sit adjacent to the checklist.

### 0.7 The keyboard-takeover branch — overlap verdict

`fix/timer-setter-keyboard-takeover-2026-12-21` (tip `a282a7d95`, local,
read via `git -C <that worktree> diff --name-only origin/main...HEAD`):
`.artifacts/plans/*.md` (2), `src/{actions,adapter/mod,adapter/sync,
keymap/chain_oracle,keymap/mod,keymap/presets,keyscope,shell}.rs`,
`tests/inventory/overlay_host_stacking_inventory.rs`,
`tests/journeys/m3b_overlay_stacking_journeys.rs`. **No `.slint` file is
touched** — the dispatch brief's claim that it edits
`timer-setter.slint`/`habits.slint`/`task-view.slint` is stale. **File
overlap with this chunk: ZERO** — this chunk touches
`docs/widget_interactions.org`, `docs/coding_guidelines.org`,
`tests/structural.rs` (one mod line), and the NEW
`tests/inventory/mask_walk_idiom_census.rs`. Both branches land in
either order; a rebase touches nothing shared. Substantively: the
takeover arms the setter's keymap `TimerSetter` total mask
(`keymap/presets.rs`) — the keymap-mask system, not `MaskWalkFacts` (the
Tab-walk clamp); the walk idiom's legs are untouched by it. Its journey
edits re-verdict chord-over-walk scenarios (walk cursor seating BEFORE
arming), not walk-idiom legs.

### 0.8 #2109 state (checked as briefed)

CLOSED — the three briefed census-latch copies (task-view done-box,
icon-button, timer-setter) consolidated onto `ActivationLatch.edge`
(`ui/editing-facts.slint`) in PR #2133 (`f51723cd8`). Its second comment
records the review's aftermath: FOUR MORE hand-replicated latch sites
survive (`widgets/activation-stop.slint:43-61`, `widgets/dropdown.slint:483-496`,
`widgets/text-field.slint:90-109`, `widgets/multi-line-editor.slint:246-292`)
with a spelled follow-up shape — and no OPEN issue carries them (closed
issues are not schedulable queue). Filed this chunk: see §8.

### 0.9 UX journey plan gates (baselines, `scripts/ux-coverage.sh <plan> --gate --root .`, exit codes captured without pipes)

- Labels overlay: `.artifacts/plans/2026-11-28-labels-palette-ux-journey-plan.md`
  → exit 0; `checks: 21, FOUND: 20, MISSING: 0, AMBIGUOUS: 0, BOUND: 1,
  INVENTORY-MISS: 0, WAIVED: 0, UNNOMINATED: 0`.
- Timer setter: `.artifacts/plans/2026-11-14-timers-alarms-ux-plan.md`
  (retrofit) → exit 1; `checks: 54, FOUND: 23, MISSING: 14, AMBIGUOUS:
  17, BOUND: 0, INVENTORY-MISS: 0, WAIVED: 0, UNNOMINATED: 0`.
- Quota popover: `.artifacts/plans/2026-11-21-habit-family-ux-plan.md`
  → exit 1; `checks: 103, FOUND: 92, MISSING: 8, AMBIGUOUS: 0, BOUND: 3,
  INVENTORY-MISS: 0, WAIVED: 0, UNNOMINATED: 0`.
The two non-green states are the retrofit-era posture (phase-4 plans;
findings homed in the accepted 2026-11-15 triage report per
`docs/ux_planning.org:431`) — pre-existing, NOT this chunk's obligation.
This chunk adds NO user-visible capability (no new verb, badge, view or
setting): no UX journey plan is owed, and none of the three baselines
can move (no production `.slint`, no wiring, no adapter edit).

### 0.10 Resource facts

Free disk on `/` at planning time: 135 GiB (below the brief's 170 GiB
cargo threshold) — **no cargo command was run for this plan**; every
fact above is read-only. The branch's scheme-D target dir is cold; the
full-suite build is stage 2's, through
`scripts/run-quality-gates.sh cargo nextest run --workspace`. The
pre-commit hook's clippy runs in preflight (no cross-worktree lock); a
cold dir makes it a full workspace clippy (~6 GiB) — commit the plan
ONCE, when everything else is done.

## 1. Decisions (each with its recorded reason)

- **D1 — Copy census**: three FULL copies (§0.2) + one VARIANT panel
  (§0.3). The issue's count is confirmed on this tree; the strip is
  named in the census's doc comment as the recorded non-table variant,
  not a fourth row (its extent is host-declared and it has no grab-map
  function — rowing it would need a second schema for one member).
- **D2 — No production `.slint` edit lands in this chunk** (the issue's
  default holds). Slint 1.18.1 has no seam to host the consumption edge
  once (a `global` cannot carry a `changed` edge over another
  component's local property; the grab map needs the panel's own
  scope-local ids — the #2109/#2113 recorded limit). The one partial
  dedup the language DOES allow is assessed and DECLINED: a
  `MaskWalkFacts.seed(extent: int)` global function could collapse the
  three init/changed seed bodies (2 lines → 1 call each) exactly the
  way #2133 collapsed the census latch — but the seeds are the idiom's
  least costly leg, the benefit is 3 net lines, and it would fork the
  census's shape checks (seed-block match vs call match) for zero
  semantic gain. Raised as dispatcher question Q2 (§7) with
  recommendation "decline"; NOT part of this chunk. "Refactoring" here
  means shrinking the copies' COST (a note that prevents wrong copies +
  a census that forces registration), not rewriting them.
- **D3 — The note's home** (deviation from the issue's letter,
  recorded): the issue names `docs/coding_guidelines.org`, and the
  dispatch brief says to find "the section that already carries the
  #854 extent law and the #2109 census-latch note" there. Neither note
  exists in ANY docs file (§0.6). The walk law's living home — where a
  new masked-panel author actually reads — is
  `docs/widget_interactions.org`'s mount-checklist section, whose step
  5 currently misstates the panel case. The note lands THERE (a titled
  section directly after the mount checklist), and a one-line pointer
  bullet lands in `coding_guidelines.org` §5 so the issue's named
  document carries the entry too. One full statement, one pointer — no
  duplicated law text to drift.
- **D4 — The oracle is a STRUCTURAL census, not a behavioural
  extension**: a new inventory member in the `structural` binary
  (house pattern — `source_scan.rs` is "the structural Slint source
  scanner shared by the inventory members"; the binary has no platform
  init, so the census is cheap and deterministic). NOT
  `assert_modal_walk_stays_inside` runs for labels/quota: their walk
  semantics are already pinned by bespoke journeys (§0.5) and adding
  the shared-oracle runs would duplicate those pins (AGENTS §5,
  one-behavior-one-test-lowest-layer). The census's job is the forcing
  function the issue asks for: a FOURTH copy cannot land without
  registering (the exhaustiveness scan reddens), and registering
  forces the legs (the row's checks).
- **D5 — Two-sided proofs are stage-2 deliverables** (the #2082
  lesson: a scanner that cannot fail pins nothing): four throwaway
  edits, each verified red through a targeted nextest filter, then
  reverted (§3.2). They ride stage 2's warm build; nothing runs before
  it.
- **D6 — Merge class** (restated): test-only + docs → merges on green;
  zero goldens; zero keymap-snapshot rows. A red golden or keymap
  snapshot on the branch is a STOP.
- **D7 — Mutation accept-list**: no touched file carries a pinned row
  (`grep -n "structural\|journeys_support\|coding_guidelines\|
  widget_interactions" scripts/mutation-accepted.txt` → only unrelated
  production rows; the file's rows are all `crates/…src/…` paths).
  Nothing to hand the dispatcher; agents never edit the file regardless.
- **D8 — UX coverage**: no UX journey plan owed (§0.9); the three
  baselines are recorded as the chunk's "gate unchanged" steady state.
  Stage 3 re-runs ONLY the labels plan's gate (the green one touching a
  census row's panel) to prove no drift.

## 2. Deliverables (the entire allowed diff)

1. `docs/widget_interactions.org` — new section, directly after the
   "Base implementations & the mount checklist" section (before
   "Testing"). Title: "The panel-owned walk idiom (masked compositions
   with scope-local stops)". **Constraints, not narration** — the
   section states the four laws and the language limit; it does not
   walk the reader through the labels file:
   1. *The extent law lives on the panel and nowhere else* (the #854
      letter): a masked panel with scope-local stops declares
      `out property <int> watch-extent` computed from its own state;
      the host mount binds `walk-stops: <panel>.watch-extent`; the
      panel seeds `MaskWalkFacts.extent` (+ cursor 0) in `init` and
      re-publishes on `changed watch-extent`. Never a host-side literal
      where the panel owns the stops (a stale literal amputates or
      overgrants the walk).
   2. *The consumption-edge shape*: `property <int> watch-mask-nonce:
      MaskWalkFacts.nonce;` + `changed watch-mask-nonce` gated on
      `MaskWalkFacts.armed`, dispatching
      `root.grab-mask-control(MaskWalkFacts.focus-index)`. Never a
      blanket panel-scope re-grab (the degenerate clamp lands every
      walked Tab on the scope — the commit stop becomes unreachable;
      recorded on the setter fix). Never ungated (an unarmed nonce edge
      steals focus).
   3. *The per-stop cursor-push law*: every walk stop publishes the
      cursor its own focus gain means (in-element `changed focused` or
      a derived watch proxy), so the walk arithmetic reads the control
      holding focus whatever moved it. A stop without a push desyncs
      the walk's wrap point.
   4. *The language limit and the drift guard*: Slint 1.18.1 cannot
      host the edge once (no `changed` edge over another component's
      local property from a `global`; the grab map needs the panel's
      own ids) — the idiom is hand-replicated per panel BY DESIGN;
      every `grab-mask-control` definition MUST be registered in
      `tests/inventory/mask_walk_idiom_census.rs` (the census reddens
      on an unregistered copy). The census's row list is the idiom's
      registry.
   5. *The named variants* (not the idiom, each with its own pins):
      the generic host clamp (`AnchoredOverlayHost`/`ModalDialogHost`),
      the board colour strip's inline map (host-declared extent), the
      single-stop fixed-grab family (date-picker, recur-editor,
      focus-overlay, capture, palette), and the track-entries row
      edges.
2. `docs/coding_guidelines.org` §5 — one pointer bullet after the
   section-gating bullet: the masked panel's walk idiom (extent on the
   panel, the armed consumption edge, per-stop cursor pushes) is
   specified in `docs/widget_interactions.org` ("The panel-owned walk
   idiom") and enforced by `tests/inventory/mask_walk_idiom_census.rs`.
3. `crates/taskboard-ui-slint/tests/inventory/mask_walk_idiom_census.rs`
   — NEW member (§2.2 below). SPDX header
   `// SPDX-License-Identifier: AGPL-3.0-only` (application/UI crate).
4. `crates/taskboard-ui-slint/tests/structural.rs` — one `#[path]` mod
   line for the new member (alphabetical placement among the mods).

No other file changes. No `.slint` edit. No adapter edit. No journey
edit.

### 2.2 The census member — design

Data: a PANEL TABLE, one row per registered full copy:

```
struct MaskWalkPanelRow {
    file: &'static str,            // ui/compositions/labels-overlay.slint …
    component: &'static str,       // LabelsOverlay | TimerSetter | HabitQuotaEditor
    extent_decl: &'static str,     // the exact out-property source line
    init_seed_extent: &'static str,   // "MaskWalkFacts.extent = self.watch-extent;"
    init_seed_cursor: &'static str,   // "MaskWalkFacts.cursor = 0;"
    changed_reseed: &'static str,     // "changed watch-extent => { MaskWalkFacts.extent = self.watch-extent; }" (whitespace-normalized)
    edge_block: &'static str,         // the normalized armed-gated grab-mask-control block
    grab_map_fn: &'static str,        // "function grab-mask-control(index: int) {"
    host_bindings: &'static [&'static str],  // app-window.slint binding lines, per instance
    cursor_pushes: &'static [&'static str],  // the exact push expressions
}
```

Rows (data transcribed from §0.2 — the implementer copies these, then
verifies each against the cited lines):

- labels-overlay.slint / LabelsOverlay:
  extent_decl = `out property <int> watch-extent: root.form-open ? 9 : 3;`;
  host_bindings = [`walk-stops: labels-panel-detail.watch-extent;`,
  `walk-stops: labels-panel-board.watch-extent;`];
  cursor_pushes = [`MaskWalkFacts.cursor = self.watch-extent - 1;`,
  `MaskWalkFacts.cursor = 0;`, `MaskWalkFacts.cursor = 1;`].
- timer-setter.slint / TimerSetter:
  extent_decl = `out property <int> watch-extent: preset-count + 11;`;
  host_bindings = [`walk-stops: timer-setter-panel.watch-extent;`];
  cursor_pushes = [`MaskWalkFacts.cursor = 0;`,
  `MaskWalkFacts.cursor = 1 + root.watch-presets-slot;`,
  `MaskWalkFacts.cursor = preset-count + 1;`,
  `MaskWalkFacts.cursor = preset-count + 2 + root.watch-time-stop;`,
  `MaskWalkFacts.cursor = preset-count + 6 + root.watch-day-slot;`,
  `MaskWalkFacts.cursor = preset-count + 8 + root.watch-insist-slot;`,
  `MaskWalkFacts.cursor = preset-count + 10;`].
- habits.slint / HabitQuotaEditor:
  extent_decl = `out property <int> watch-extent: 4;`;
  host_bindings = [`walk-stops: quota-editor.watch-extent;`];
  cursor_pushes = [`MaskWalkFacts.cursor = 0;`,
  `MaskWalkFacts.cursor = 1;`, `MaskWalkFacts.cursor = 2;`,
  `MaskWalkFacts.cursor = 3;`].

Normalized edge_block (all three copies carry it verbatim modulo
whitespace — §0.2 lines cited):

```
changed watch-mask-nonce => { if (MaskWalkFacts.armed) { root.grab-mask-control(MaskWalkFacts.focus-index); } }
```

Checks (five `#[test]` fns, structural — no platform init):

1. `masked_panels_own_the_extent_law` — per row: the extent_decl line
   appears in the rowed file's BLANKED source within the rowed
   component's declaration body (use `source_scan::Blanked` +
   `declared_components`); a normalized `init =>` block inside the
   component contains both seed strings; the normalized
   `changed watch-extent` re-seed block appears; each host_bindings
   string appears in `ui/app-window.slint`'s blanked source.
2. `masked_panels_carry_the_armed_consumption_edge` — per row: the
   normalized edge_block appears in the rowed component's blanked
   source.
3. `masked_panels_map_stops_through_grab_mask_control` — per row:
   `function grab-mask-control(index: int) {` appears in the rowed
   component. (The map's branch semantics are the bespoke journeys'
   job — §0.5; the census pins existence and shape, not branches.)
4. `masked_panels_push_their_stop_cursors` — per row: each
   cursor_pushes string appears at least once INSIDE a `changed`
   handler body of the rowed component (byte-offset-in-block check via
   `Blanked::depth` — the census locates each expression hit and walks
   out to the enclosing block's header). Presence-only would let an
   init seed satisfy an in-element push; the in-changed constraint is
   the point.
5. `every_grab_map_lives_in_a_registered_panel` — THE exhaustiveness
   scan: over every `.slint` file under
   `crates/taskboard-ui-slint/ui/` (recursive walk), every
   `function grab-mask-control(` occurrence's file must be a
   registered row's file. A fourth copy reddens with a message that
   names the registration duty ("register the new masked panel in
   MASK_WALK_PANELS — the panel-owned walk idiom,
   docs/widget_interactions.org").

Doc comment of the member (the drift guard's own letter): cites
`docs/widget_interactions.org` ("The panel-owned walk idiom"), names
the variant families as deliberately outside the table (§0.3/§0.4),
states the two-sided proof protocol (§3.2), and states the
"constraints not narration" rule for the note.

Deliberate non-goals (so the boundary is not re-derived): no row for
the strip, the hosts, or the single-stop/list families; no branch-level
map coverage (behavioural journeys own semantics); no behavioural
journey additions; no `journeys_support.rs` edit; no
`assert_modal_walk_stays_inside` extension.

## 3. Test plan

### 3.1 New tests (names are binding)

The five fns in §2.2, in the `structural` binary. They are structural
source assertions (AGENTS §5: assert structural facts, no text
assertions of UI strings — the matched strings here are the idiom's own
law-bearing source shapes, not test oracles of behaviour).

### 3.2 The two-sided proofs (stage 2 runs all four; each is edit →
targeted red → revert; never `git checkout -- <file>` over live work —
edit back by hand or revert the working file deliberately)

Each proof: apply the throwaway edit, run
`scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test
structural <filter>` (disk floor permitting; the dispatcher's pre-warm
makes this warm), observe the named test red with the named assertion,
revert the edit by hand, re-run green.

1. labels edge proof — in `labels-overlay.slint:179` replace
   `root.grab-mask-control(MaskWalkFacts.focus-index);` with
   `panel-scope.focus();` → `masked_panels_carry_the_armed_consumption_edge`
   reddens (the normalized edge block no longer matches). Proves the
   edge's dispatch shape is pinned (the degenerate clamp cannot return).
2. setter push proof — delete the `changed watch-insist-slot` block
   (`timer-setter.slint:166-171`) →
   `masked_panels_push_their_stop_cursors` reddens on
   `MaskWalkFacts.cursor = preset-count + 8 + root.watch-insist-slot;`.
   Proves the push list is load-bearing.
3. quota extent proof — in `habits.slint:779` change `: 4;` to `: 5;`
   → `masked_panels_own_the_extent_law` reddens on the extent_decl
   match. Proves the declared extent law is pinned (and, through the
   host binding, would drift the walk — the behavioural side is
   us40_s5's already-recorded shape).
4. exhaustiveness proof — append a throwaway component carrying a
   verbatim `function grab-mask-control(index: int) { }` to any
   non-registered `.slint` file (e.g. `ui/compositions/timers.slint`)
   → `every_grab_map_lives_in_a_registered_panel` reddens with the
   registration message. Proves a FOURTH copy cannot land silently.
   Revert.

All four redds are stage-2 report evidence (test name + red line).

### 3.3 Gates

Pre-commit hooks (fmt + clippy preflight + slint lint) on every commit;
`scripts/run-quality-gates.sh cargo nextest run --workspace` green
before handoff; `cargo test --doc --workspace` unchanged (no doc tests
touched); `cargo deny check` unchanged. No coverage run locally (CI's
Code Coverage job is the oracle). Mutation testing: NOT this chunk's
work (operator ruling 2026-12-16 — stage 2/3 never run cargo mutants;
`cargo mutants --list` stays allowed for coordinates only, and none are
needed here).

## 4. Commit plan

1. `docs(plan): the panel-owned walk idiom pattern note + census chunk (#2113)`
   — this plan file, committed by stage 1 (me), once, when everything
   else is done.
2. ONE implementation commit (stage 2):

```
test(ui): pin the panel-owned walk idiom — census + pattern note (#2113)

The masked-panel walk idiom (panel-owned extent push, armed
consumption edge, per-stop grab map, per-stop cursor pushes) is
hand-replicated in three compositions (labels overlay, timer setter,
habit quota editor) and Slint 1.18.1 has no seam to host it once. The
cost shrinks the #2109 way: the law lands as constraints in
docs/widget_interactions.org ("The panel-owned walk idiom", with a
pointer from coding_guidelines.org §5), and a structural census
(tests/inventory/mask_walk_idiom_census.rs) registers the three
copies and reddens on any unregistered grab-map definition, so a
fourth copy cannot drift the consumption-edge semantics. Two-sided
proofs: the armed-gate, push-list, extent-law and registration edits
each redden the census (evidence in the stage-2 report).

Closes #2113
```

Every commit standalone (rebase-merge hygiene); no fixup commits;
amend/reword before handoff instead.

## 5. Stage-2 prompt (paste-ready)

```text
You are the stage-2 IMPLEMENTATION agent for chunk #2113 ("the panel-owned walk idiom — pattern note + shared census oracle", branch refactor/ui-panel-owned-walk-idiom-2026-12-22) in the taskboard repo.

THE CWD TRAP: the Bash tool resets its working directory between calls. EVERY command starts with `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-refactor-ui-panel-owned-walk-idiom-2026-12-22 && …`. Never run git or cargo in /home/viktoria/src/taskboard (the main checkout — its local main is stale; read origin/main).

Discipline (binding, verbatim): the coverage trio never runs inside a subagent — your gate is the pre-commit hooks (automatic) plus `scripts/run-quality-gates.sh cargo nextest run --workspace` (flock-safe; background + interleaved polls if long; commit all landed work BEFORE any wait; if the lock is contended and no useful work remains, report "gate deferred: lock held by <holder>" and end the stage — never block silently). Every cargo invocation routes through `scripts/memory-gate.sh <command>` — never bare; the full suite keeps `run-quality-gates.sh`. No cargo mutants in any form (operator ruling 2026-12-16); `cargo mutants --list` stays allowed. No push, no PR — shipping is stage 3's. Never `git checkout -- <file>` over live work (revert throwaway proof edits by hand). Out-of-scope findings become `backlog:` issues on D4id4los/taskboard the moment they are found (AGENTS §7 standing authorization — "no push" governs git refs only, never issues). Worktree rules: never recreate on a landed branch (`<branch>-v2` instead per AGENTS §8); never `git worktree add <path> main`.

1. Read AGENTS.md, then the stage-1 plan `.artifacts/plans/2026-12-22-ui-panel-owned-walk-idiom-plan.md` IN THE WORKTREE (normative: §0 facts with their file:line citations, §1 decisions D1–D8, §2 deliverables and the census design, §3.2 the four two-sided proofs, §4 the commit subject+body). Read the cited idiom lines in the three compositions and `docs/widget_interactions.org`'s mount-checklist section before writing.
2. Implement exactly the plan's deliverables (§2): (a) the note section in docs/widget_interactions.org after the mount checklist — constraints, not narration, the four laws + the language limit + the named variants; (b) the pointer bullet in docs/coding_guidelines.org §5; (c) tests/inventory/mask_walk_idiom_census.rs with the MASK_WALK_PANELS table and the five test fns (names binding, §3.1) using source_scan::Blanked (+ depth for the in-changed push check) and a recursive ui/ walk for the exhaustiveness scan; (d) the one mod line in tests/structural.rs. NO production .slint edit, no adapter edit, no journey edit — the allowed diff is exactly those four files.
3. Run the four two-sided proofs (§3.2): each is edit → `scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test structural <filter>` red with the named assertion → revert BY HAND → green re-run. Record test name + red line per proof in the report. If free disk on `/` is below 120 GiB at any point, STOP and report.
4. Run `scripts/run-quality-gates.sh cargo nextest run --workspace` and make it green (background + polls; the dispatcher pre-warms the branch target dir — if the dir is cold anyway, the first build pays it once). cargo fmt --all -- --check and clippy ride the pre-commit hooks.
5. Verify the diff shape: `git diff origin/main...HEAD --stat` is exactly the four files of §2 plus the plan file. Zero golden bytes, zero keymap-snapshot rows, no .slint delta.
6. Commit ONCE as the plan §4 spelling: subject `test(ui): pin the panel-owned walk idiom — census + pattern note (#2113)` + the plan's body verbatim + `Closes #2113`. Every commit standalone; no fixups (amend/reword instead).
7. No push, no PR. Backlog issues for any out-of-scope finding; list numbers in the report.

Report format: per-gate results (hooks, nextest workspace, fmt/clippy), the four proof redds (test name + red line each), the exact diff --stat, any deviation from the plan with its reason, issue numbers opened/commented.
```

## 6. Stage-3 prompt (paste-ready)

```text
You are the stage-3 REVIEW agent for chunk #2113 ("the panel-owned walk idiom — pattern note + shared census oracle", branch refactor/ui-panel-owned-walk-idiom-2026-12-22) in the taskboard repo.

THE CWD TRAP: the Bash tool resets its working directory between calls. EVERY command starts with `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-refactor-ui-panel-owned-walk-idiom-2026-12-22 && …`. Never run git or cargo in /home/viktoria/src/taskboard (the main checkout — its local main is stale; read origin/main).

Discipline (binding, verbatim): the coverage trio never runs inside a subagent — your gate is the pre-commit hooks plus `scripts/run-quality-gates.sh cargo nextest run --workspace`; every cargo invocation routes through `scripts/memory-gate.sh <command>`; no cargo mutants in any form; the dispatcher owns the CI watch, teardown, and at-merge issue closures — your scope ENDS at PR-open. Commit all landed work BEFORE any wait; never block silently on a contended gate lock (report "gate deferred: lock held by <holder>" and end). Out-of-scope findings become `backlog:` issues immediately (AGENTS §7). Never `git checkout -- <file>` over live work.

1. BEGIN by rebasing onto main: `git fetch origin --prune` then rebase the branch onto `origin/main` (drop already-merged duplicate commits per AGENTS §8's rebase dance; resolve only real conflicts); if history rewrote, re-run the pre-commit-equivalent pair at the rewritten tip (`cargo fmt --all -- --check` + `scripts/memory-gate.sh cargo clippy --workspace --all-targets -- -D warnings`) BEFORE handoff — a replayed chain lands exactly the latent gaps a hook would have caught.
2. Read AGENTS.md, the stage-1 plan `.artifacts/plans/2026-12-22-ui-panel-owned-walk-idiom-plan.md` (normative: §1 D1–D8, §2 the allowed diff, §3.2 the two-sided proofs), and review the full branch diff versus the POST-REBASE base. Chunk-specific traps (from the plan's facts — not generic advice): (a) the diff must be exactly docs/widget_interactions.org + docs/coding_guidelines.org + tests/inventory/mask_walk_idiom_census.rs + tests/structural.rs (+ the plan file) — ANY .slint or adapter delta is a plan violation; (b) the note states constraints, not narration (no per-file narration of the labels overlay; the four laws + language limit + variants only); (c) the census's exhaustiveness scan must walk ALL of ui/ recursively and key on `function grab-mask-control(` — verify a verbatim-copied grab map outside the three registered files redds it (the plan §3.2 proof 4 evidence must be in the stage-2 report; if absent, re-run that one proof yourself); (d) the in-changed push check must use Blanked::depth block logic, not substring presence (an init seed must not satisfy an in-element push); (e) the merge class is test-only + docs — zero golden bytes, zero keymap-snapshot rows; a red golden or snapshot is a STOP, not a re-baseline.
3. Evidence handoff: the stage-2 report's evidence block rides with you — do not re-run a command whose evidence it holds unless you doubt a specific result; then name the doubt and re-run that one thing.
4. Code-quality mandate (this chunk's kind): (a) code quality — naming, comment discipline (constraints not narration), no dead code or speculative generality in the census member (the table is data, the checks are five fns — nothing more); (b) the test names match the plan §3.1 verbatim and no pre-existing test was weakened or deleted; (c) the docs edits carry no invented ruling (every cited law traces to a file:line in the plan's §0).
5. Re-run what applies: pre-commit hooks on any amended commit; `scripts/run-quality-gates.sh cargo nextest run --workspace` green; `scripts/ux-coverage.sh .artifacts/plans/2026-11-28-labels-palette-ux-journey-plan.md --gate --root .` still exit 0 with `checks: 21, FOUND: 20, MISSING: 0, AMBIGUOUS: 0, BOUND: 1, INVENTORY-MISS: 0, WAIVED: 0, UNNOMINATED: 0` (the recorded baseline — unchanged proves no drift).
6. Fix every finding on the branch (amend/reword — no duplicate-subject fixups).
7. Ship: push the branch, open the PR to main with `gh`, report the URL — do NOT watch CI (the dispatcher owns `gh pr checks`, merge-state CLEAN verification, teardown, at-merge closures). main is branch-protected: never merge, never touch main.
8. Backlog issues for any out-of-scope finding; list numbers in the report.

Report format: verdict; findings (functional + mandate) with what you fixed; the post-rebase commit list; per-gate results incl. the UX gate line; PR URL; proof that the diff shape held (diff --stat). Never merge; never touch main.
```

## 7. Operator / dispatcher questions

- **Q1 (to the OPERATOR — none):** no user-visible or architectural
  decision is owed by this chunk; the note records existing, landed
  behaviour and existing rulings (#854's letter, the setter's
  degenerate-clamp fix, the #2102 mount-grab measurement). Nothing here
  needs a new ruling.
- **Q2 (to the DISPATCHER — the declined seed dedup, for the record):**
  a `MaskWalkFacts.seed(extent: int)` global function could collapse
  the three seed bodies (2 lines → 1 call each; behaviour-preserving,
  Slint globals carry functions — the #2133 precedent). Recommendation:
  DECLINE — 3 net lines for a schema fork in the census and a second
  shape to document; the consumption edge (the semantic heart) stays
  per-panel either way. If the operator ever wants it, it is its own
  tiny chunk landing TOGETHER with a census row-schema change, never
  separately.

## 8. Out-of-scope findings → backlog issues

1. The four surviving census-latch sites recorded on CLOSED #2109's
   review comment (`activation-stop.slint:43-61`, `dropdown.slint:483-496`,
   `text-field.slint:90-109`, `multi-line-editor.slint:246-292`, with
   the spelled collapse shape) have no OPEN queue home — filed this
   chunk as **#2179** (`backlog`, `refactoring`+`dx`, `p3`,
   `effort:medium`, `scope:existing`).
2. No other out-of-scope findings. The retrofit UX plans' non-green
   gate states (§0.9) are the documented phase-4 posture (findings homed
   in the accepted 2026-11-15 triage report) — not re-filed.

## 9. Deliberately not dispatched here

- Any generated-component-wrapper future (the issue's "if the language
  gains the seam" arm) — no seam exists in 1.18.1; nothing to plan.
- Any behavioural walk-oracle extension (assert_modal_walk_stays_inside
  runs for labels/quota/strip) — the bespoke journeys own those
  semantics (§0.5); the census is the chunk's oracle (D4).
- The strip's host-declared extent (§0.3) — its drift risk rides the
  m3b board-colour journeys; re-homing its extent onto the panel would
  be a production `.slint` change, outside this chunk's class. If the
  dispatcher ever schedules it, it rides a chunk that already touches
  app-window.slint for cause.
