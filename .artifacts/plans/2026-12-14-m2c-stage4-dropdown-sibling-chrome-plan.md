# [Plan] M2c Stage 4 — Dropdown + Sibling Panels: One Ring Language (Stage-1 Plan, Chunk 4 of #1708)

- **Date**: 2026-12-14
- **Kind**: TDD implementation plan (stage-1 plan for dispatch chunk 4 of
  the accepted M2c option-switcher chrome round). Origins, chunked from,
  never instead of:
  - Parent implementation plan §4:
    `.artifacts/plans/2026-12-04-m2c-option-switcher-chrome-plan.md`
    (decisions D-4, D-5, D-6 are this chunk's rulings).
  - UX journey plan US-94 / US-95 (stories S1–S6 / S1–S3, wiring rows
    W-15…W-23):
    `.artifacts/plans/2026-12-04-m2c-option-switcher-chrome-ux-plan.md`.
  - Operator rulings 2026-12-04 (Q4 = B grey flyout + blue cursor row;
    Q5 = yes field grey ring at rest; Q6 = siblings in the same pass),
    recorded on #1708; stage-2 renders approved 2026-12-14 (PR #1931);
    stage-3 renders approved 2026-12-14 (PR #1940).
- **Branch**: `feat/ui-m2c-dropdown-sibling-chrome` (cut from
  `origin/main` @ `edae02436`, which carries stages 1–3: tokens,
  segmented chrome #1931, ToggleStrip chips + short weekday labels
  #1940).
- **All `file:line` anchors below are against `edae02436`** (verified by
  reading this worktree; the parent plan's anchors were written against
  `d4ef403c` and have drifted — every staleness found is recorded in
  §1.2 below and re-anchored here).

## 0. SQLite, domain, wire & Rust-logic statement

**ZERO SQLite, domain, storage, sync, `StateCommand`/`UiRequest`/
`ActionId` changes.** Zero edits outside `taskboard-ui-slint` plus this
plan file. The production edits are `.slint` only (dropdown field ring,
MenuShell ring, MenuRow cursor border, date-picker panel ring, strip
panel ring, swatch ring re-point). **No Rust production file is
touched**, therefore **no `cargo mutants` run is required** for this
chunk; the contingency in §6 covers an unexpected Rust edit. The parent
plan's §0 statement holds verbatim for this stage.

## 1. Verified current-state facts (and parent-plan staleness)

### 1.1 Confirmed anchors (read at `edae02436`)

- **Dropdown closed-field border** —
  `crates/taskboard-ui-slint/ui/widgets/dropdown.slint:555-556`:
  `border-width: field-scope.has-focus && !root.open ? Theme.focus-ring-width : 0;`
  `border-color: Semantic.focus-ring;`. Today: no ring at rest, blue
  ring only while focused-and-closed. (Parent plan cited `:551` —
  drifted to `:555`.) Radius `:375` (`Theme.radius-small`), unchanged.
- **MenuShell panel ring** —
  `crates/taskboard-ui-slint/ui/widgets/menu-shell.slint:31-32`:
  `border-width: Theme.focus-ring-width; border-color: Semantic.focus-ring;`
  (permanently blue today). `DropdownFlyout` and `QuickListFlyout`
  inherit `MenuShell`; `ActionMenu` renders `MenuRow` internally with
  its own shell.
- **MenuRow cursor** —
  `crates/taskboard-ui-slint/ui/widgets/menu-row.slint:102`:
  `background: root.highlighted ? Theme.surface-hover : transparent;`
  — hover fill only, no cursor border (D-4's target).
- **Date-picker panel ring** —
  `crates/taskboard-ui-slint/ui/compositions/date-picker.slint:132-133`:
  `border-width: Theme.focus-ring-width; border-color: Semantic.focus-ring;`.
  The cell cursor (`:265-266`) already speaks the ruled language
  (`cursor ? Semantic.success : Semantic.focus-ring`) and is untouched
  (D-5).
- **Board colour strip panel** —
  `crates/taskboard-ui-slint/ui/app-window.slint:2043-2046` (inside
  `board-color-host := AnchoredOverlayHost` at `:2031`):
  `border-width: Theme.focus-ring-width; border-color: Semantic.focus-ring;`.

### 1.2 Parent-plan staleness found (re-anchored here)

1. **The board colour strip is no longer a hand-rolled swatch row.**
   D-6's cited sites (`app-window.slint:1714-1716` strip panel,
   `:1733-1735` selected swatch ring) are gone: under the one-to-one
   assembly law (#1446/#1620, operator ruling 2026-12-04) the strip's
   body is ONE mount of the shared `ColourPickerAssembly`
   (`app-window.slint:2031`, assembly in `mode: PickMode.both`), and
   the **selected-swatch ring now lives in the shared widget**
   `crates/taskboard-ui-slint/ui/widgets/colour-pickers.slint:485-490`:
   `border-color: cell-touch.has-hover || index == root.swatch-selected
   ? Semantic.focus-ring : Theme.border`. `ColourPickerAssembly` is
   **also mounted by the labels overlay/labels form**
   (`compositions/labels-overlay.slint`; see the labels-panel mounts at
   `app-window.slint:1890/1951`). Consequence, faithful to D-6's intent
   (the selection ink re-points off focus-blue wherever it renders):
   the re-point of `:488-490`'s selected arm to `Theme.text-primary`
   (hover keeps `Semantic.focus-ring`? — **no**: hover keeps the
   existing hover treatment, see §4.2) changes the labels panels'
   rendering too, which the parent plan's golden list did not predict
   (§5). The panel rectangle itself (`app-window.slint:2045-2046`)
   re-points to `Theme.border` exactly as D-6 planned. (The labels
   panel's own rectangle at `compositions/labels-overlay.slint:130-131`
   is already `Theme.border` — it already conforms.)
2. **The Dropdown probe mount question (parent §9 item 3) is answered:**
   `tests/small_widget_probe.slint` does **not** mount a `Dropdown`
   (grepped). But a dedicated probe window exists and is the sanctioned
   home: `crates/taskboard-ui-slint/tests/dropdown_probe.slint` mounts
   `Dropdown` derivatives (`FourRows`/`NineRows`/`SpikeA`/`SpikeB`,
   `:41/:60/:86/:107`) with typed seams (`:130-140`: `open`,
   `field-focused`, `highlight`, geometry) driven by
   `tests/probes/dropdown_probe_tests.rs` (raw-key/pointer helpers at
   `:39-77`). US-94's S1/S2 probe assertions belong there, NOT in
   `small_widget_probe.slint`. MenuRow/MenuShell's probe home is
   `tests/menu_shell_probe.slint` (`:47-53` `plain-row-*` out
   properties).
3. **Task-view goldens grew** since the parent plan's census: the
   corpus now carries ~21 `task-view-*.png` scenes (stage 2 re-baselined
   103 goldens; new atlas scenes landed). The parent plan's "task-view
   family (9)" is a subset. §5's list is therefore **diff-driven**: the
   firm causes are named, the exact scene set comes from the
   `golden_visuals` diff run.
4. **`widget-catalogue` goldens now exist** (3 scenes:
   `widget-catalogue-0.5-500`, `-1.0-1000`, `-3.0-3000`,
   `tests/atlas/catalogue.rs:52-54`; the catalogue probe
   `tests/widget_catalogue_probe.slint` mounts `MenuRow` `:192`,
   `MenuShell` `:342`, `DropdownFlyout` `:353`, and imports `Dropdown`
   `:66`): the catalogue atlas **instantiates every surface this stage
   re-chromes**, so all three catalogue goldens move (same
   outside-the-parent-plan prediction gap stage 3 hit with its atlas;
   recorded then on #1708 as expected).

### 1.3 Driver reachability per #1938 (journeys planned accordingly)

Issue #1938's finding: **no channel of `tests/support/driver.rs`
(pointer press/release, a11y default action, raw keys) routes into
content mounted inside an `AppWindow` `ModalDialogHost`**, even with a
walk stop holding focus. Modal surfaces are journey-asserted only via
window seams (`pure callback invoke_*` on `AppWindow`, routed in
`src/adapter/seams/*`) and typed actions (`dispatch_action`). Per-surface
verdicts for this chunk's journeys (hosts verified at `edae02436`):

| Journey surface | Host | Reachable through the driver's user channels? |
|---|---|---|
| Task-view importance/urgency dropdowns (`views/task-view.slint:1359,1391`) | plain view, no modal | **YES** — the sanctioned home for US-94/S3–S6 user-channel journeys |
| Due editor + its date-picker (`app-window.slint:1236 editor-overlay := AnchoredOverlayHost`, unit at `:1226`) | window-level anchored overlay, NOT `ModalDialogHost` | **YES** — US-95/S2 drives user channels |
| Time-field quick lists (`ChildOverlayPanel`, `app-window.slint:1684+`; task-detail and track faces) | window-level child panel | **YES** — US-95/S1 |
| Board colour strip (`app-window.slint:2031 AnchoredOverlayHost`) | window-level anchored overlay | **YES** — US-95/S3 |
| Capture overlay + its target dropdown (`app-window.slint:2298 capture-host := ModalDialogHost`) | **ModalDialogHost** | **NO** (pointer/a11y/raw keys all no-op, #1938) — US-94/S5's dispatch half, if asserted on the capture mount, must go through the existing capture seams/typed actions, or be re-homed to a task-view dropdown pick |

Plan-of-record: **the open/close/cursor/Escape/commit grammar
(US-94/S3–S6) is proven on the task-view dropdowns through the user
channels**; the capture-target dropdown's dispatch is either covered by
an existing seam or asserted seam-only if a journey touches it — no new
user-channel journey is nominated on any `ModalDialogHost` surface.
Probe-tier tests (`dropdown_probe.slint`) are a plain probe window and
free of the constraint either way.

## 2. Scope statement (what this chunk does NOT do)

- No `ActionMenu`, search-palette, or `ModalDialogHost` re-chrome — the
  three permanent-blue panels outside Q6's letter are backlog #1813.
- No hover affordance on the closed dropdown field — backlog #1810
  (R-3 of the parent plan), untouched.
- No behaviour change anywhere: every open/close/ladder/dismiss/
  dispatch path is byte-identical to `edae02436`; the chunk is display
  chrome only (UX plan: all US-94/95 rows are display-only except
  US-94/S5 and US-95/S3's pre-round dispatches, which are pinned, not
  changed).

## 3. Stage-2 deliverables mandated by the dispatcher (beyond the code)

The dispatcher mandates these four deliverables of the **stage-2
(implementation) agent**; they are acceptance criteria, not options:

1. **Before/after review renders for the operator** at 1.0 scale and
   kiosk 0.5 scale, light AND dark palettes, written to a scratch dir
   under `/var/tmp/` (e.g.
   `/var/tmp/m2c-stage4-renders/{before,after}/…`) and **never
   committed**. The "before" set includes crops of the committed golden
   PNGs being re-baselined (the exact pixels the operator approved
   before). Render via the golden harness's settings path
   (`TASKBOARD_REGEN_GOLDENS` is NOT used for this — render to the
   scratch dir with the harness's output override; the exact spellings
   are stage-local, precedent: stage 3's amended-render round). Each
   image is named `<scene>-<scale>-<palette>-{before,after}.png`.
2. **`scripts/layout_review.py` before/after**: run the analyzer over
   the committed corpus BEFORE the widget commit and after the golden
   re-baseline commit (`layout_review.py <goldens-dir> --geometry`);
   the two findings sets are compared — no NEW invariant finding may
   appear in "after" without either a fix or a written justification in
   the PR description (the tool is advisory-first, never gates).
3. **An explicit re-baseline list** — every golden PNG + geometry
   sidecar the stage re-baselines, with the cause for each — posted in
   the PR body (the §5 list below is the plan-time prediction; the
   diff-run result is the delivered list, with any delta explained).
4. **THE MERGE HOLD (unapproved visual change)**: the stage-3 (review)
   agent's scope **ends at PR-open**. The PR is opened with the renders
   referenced by path, `gh pr checks` green, and then **waits**: the
   dispatcher shows the before/after renders to the operator, and **no
   CI watcher runs and no merge request is made until the operator
   approves the renders** (precedent: the stage-2 and stage-3 approvals
   of 2026-12-14, recorded on #1708). If the operator asks for changes,
   they loop back to stage 2 with the ruling recorded on #1708.

## 4. Stage-2 implementation plan (TDD order)

### 4.1 Probe tests FIRST (RED)

- `crates/taskboard-ui-slint/tests/dropdown_probe.slint`: add
  out-properties mirroring the field's realized chrome —
  `field-border-width`, `field-border-color` (forward from the
  field Rectangle at `dropdown.slint:555-556`'s owner). In
  `tests/probes/dropdown_probe_tests.rs` add:
  - `us94_s1_closed_field_grey_ring_at_rest` — closed + unfocused:
    border width `Theme.focus-ring-width`, colour `Theme.border`
    (RED today: `dropdown.slint:555` yields width 0 at rest).
  - `us94_s2_closed_field_focus_swaps_grey_to_blue` — focused + closed:
    colour `Semantic.focus-ring`, **same width/geometry** (RED today:
    behaviour matches colour but only by accident of the same gate —
    after the change both are unconditional-width; the test pins the
    geometry invariance).
  - `us94_s3_open_field_keeps_grey_ring` — open (flyout up): field
    border colour stays `Theme.border` (RED today: the field shows NO
    ring when open — width 0; after the change the grey ring persists).
- `crates/taskboard-ui-slint/tests/menu_shell_probe.slint`: add
  `out property <color> shell-border-color` (and width) on its
  `MenuShell` mount; `menu_shell_probe_tests.rs`:
  - `us94_s4_shell_panel_ring_is_grey` — `Theme.border` (RED:
    `menu-shell.slint:32` is `Semantic.focus-ring`).
  - `us94_s5_cursor_row_carries_blue_border_over_hover_fill` —
    `highlighted` row: border width `Theme.focus-ring-width`, colour
    `Semantic.focus-ring`, background still `Theme.surface-hover`
    (RED: no border exists, `menu-row.slint:102`).
- The date-picker and strip/swatch re-points are asserted at the
  journey/atlas tier (their probe mounts already exist:
  `tests/colour_picker_assembly_probe.slint` — add a
  `swatch-selected-border-color` seam there and a RED assertion
  `us95_s4_selected_swatch_ring_is_selection_ink`).

### 4.2 Implement (the exact edits, token-pure)

1. `crates/taskboard-ui-slint/ui/widgets/dropdown.slint:555-556` →
   ```slint
   border-width: Theme.focus-ring-width;
   border-color: (field-scope.has-focus && !root.open)
       ? Semantic.focus-ring : Theme.border;
   ```
   (Q5 rest ring unconditional; focus swaps grey → blue; the ring stays
   grey while open — Q4. Radius `:375`, all grammar, untouched.) Module
   comment updated with the one-ring state table (rest grey / focus
   blue / open grey / cursor blue).
2. `crates/taskboard-ui-slint/ui/widgets/menu-shell.slint:32` →
   `border-color: Theme.border;` (width/radius/shadow unchanged;
   `DropdownFlyout` + `QuickListFlyout` inherit — Q4 + the quick-list
   half of Q6). Header comment gains the grey-ring law.
3. `crates/taskboard-ui-slint/ui/widgets/menu-row.slint` (at `:102`'s
   region): add `border-width: root.highlighted ? Theme.focus-ring-width : 0;`
   `border-color: Semantic.focus-ring;` over the unchanged hover fill
   (D-4's kept mapping; absorbed once for the dropdown flyout rows, the
   four quick-list flyouts, AND the action-menu rows per the header
   comment's one-anatomy law). NOTE: this repaints the action-menu's
   cursor row even though ActionMenu's own shell chrome is #1813's
   debt — that is D-4's explicit letter (the ROW anatomy absorbs the
   cursor language; the menu's panel chrome is a separate decision).
4. `crates/taskboard-ui-slint/ui/compositions/date-picker.slint:133` →
   `border-color: Theme.border;` (D-5; the grid, cells, cursor
   `:265-266` untouched).
5. `crates/taskboard-ui-slint/ui/app-window.slint:2046` →
   `border-color: Theme.border;` (the strip's panel rectangle; D-6
   panel half).
6. `crates/taskboard-ui-slint/ui/widgets/colour-pickers.slint:488-490`
   → the selected arm re-points off focus-blue to the selection ink:
   `border-color: cell-touch.has-hover ? Semantic.focus-ring
   : (index == root.swatch-selected ? Theme.text-primary :
   Theme.border);` — hover keeps the blue hover treatment, the
   SELECTED swatch wears `Theme.text-primary` (D-6's ruled ink: crisp
   on every swatch hue in both palettes; `Semantic.success` was
   rejected in D-6 — green is itself a swatch colour). Comment states
   the D-6 ruling and the shared-mount consequence (labels panels
   render it too, by the one-to-one assembly law).
7. Documentation, in the final commit of the stage:
   - `docs/widget_interactions.org`: the Dropdown section (~`:87-115`)
     gains the one-ring-language state table; the MenuShell/MenuRow
     section (~`:116-134`) gains the grey panel ring + blue cursor row;
     the colour-picker assembly's swatch-ring note gains D-6.
   - `docs/ux-surface-census.org`: annotate the option-switcher family
     slice with the ruled language and the 2026-12-14 stage-4 landing
     (mirror of the stage-2/3 census notes at `:12-44`).

### 4.3 Journeys (RED→GREEN, all on driver-reachable surfaces)

In `crates/taskboard-ui-slint/tests/journeys/m2c_option_switcher_chrome_journeys.rs`
(already registered in `tests/journey_suites.rs`):

- `us94_s3_open_state_grey_field_ring_and_grey_panel` — open a
  **task-view** dropdown (importance/urgency, `task-view.slint:1359/1391`)
  through the user channels; assert via the probe seams (the task-view
  mount's realized chrome read through the journey window's typed
  properties, or — if the view does not expose them — assert the open
  state through `DropdownFacts` + the probe-tier seam tests) that the
  field's ring is grey and the flyout panel's ring is grey, with blue
  appearing only on the cursor row. Reachable: task-view is not modal
  (§1.3).
- `us94_s4_cursor_row_carries_blue_focus_border` — ladder keys move the
  cursor; the highlighted row carries the 2px blue border over the
  hover fill.
- `us94_s5_pick_selects_closes_and_dispatches` — activating a row
  routes the exact pre-round command, select-close, field refocus
  (re-home: the task-view dropdown's pick, NOT the capture-target's —
  §1.3's modal verdict).
- `us94_s6_escape_closes_without_dispatch` — Escape closes, zero
  dispatches (the `modal_dismiss_reachability` inventory re-verifies
  green; expected 0 changes, §7).
- `us95_s1_quick_list_flyout_grey_ring_blue_cursor` — open a time-field
  quick-list (ChildOverlayPanel — reachable); panel FocusScope ladder
  unchanged.
- `us95_s2_date_picker_panel_grey_ring` — open the due editor's
  date-picker through the editor-overlay path (reachable); the panel
  ring is grey, the cell cursor grammar unchanged.
- `us95_s3_board_colour_strip_grey_ring_and_selected_swatch` — open the
  strip (AnchoredOverlayHost — reachable); pick a swatch → the exact
  pre-round colour request; the selected swatch's ring is
  `Theme.text-primary`.

All journeys assert the exact pre-round dispatches (UX plan §7
zero-delta rows) — the chunk changes chrome, not commands.

### 4.4 Golden re-baseline (diff-driven, cause per golden)

**Procedure** (identical to stage 2's landed precedent): run
`golden_visuals` WITHOUT regen first — every scene whose pixels move
must be explained by a cause below; regenerate ONLY those with
`TASKBOARD_REGEN_GOLDENS=1`; visually inspect via `Read` (grey rings at
rest, blue only under real focus/cursor, selection ink on the selected
swatch); confirm deterministic across a second run. Then run
`scripts/layout_review.py` before/after (§3.2). The re-baseline is its
own standalone commit.

**Plan-time predicted set** (the delivered list in the PR body is the
diff run's result; deltas from this prediction are explained):

- **Dropdown-field rest-ring cause** (every scene rendering a closed
  `Dropdown` field): the settings family (`settings-1.0-600`,
  `settings-1.0-1000`, `settings-1.0-1500`, `settings-light-1.0-1000`,
  `settings-account-cascade-overlay-1.0-1000` — `SettingsPicker`
  inherits `Dropdown`, `views/settings-view.slint:537`); the
  capture family (`capture-overlay-1.0-600/1000/1500`,
  `compositions/capture-overlay.slint:59`); the **full current**
  `task-view-*` family that renders the editor's importance/urgency
  dropdowns (`views/task-view.slint:1359,1391` — ~21 scenes in the
  current corpus, a superset of the parent plan's 9); the board-bar
  rows where `bar-dd` renders (`board-0.5-600`, `board-light-0.5-600`;
  `compositions/board-bar.slint:178` — VERIFY: the narrow-bar kiosk
  frame may hide it); the kiosk rows (`kiosk-board-0.5-1000`,
  `kiosk-today-0.5-1000`, `today-habits-kiosk-0.5-1000` — VERIFY); the
  three catalogue atlas scenes (§1.2.4).
- **Panel-chrome cause**: `due-editor-datepicker-1.0-1000` (date-picker
  ring → grey; the grid is open in this golden). The flyout grey ring
  alone moves ZERO goldens (no committed golden shows a flyout open —
  same finding as the parent plan's §4.4).
- **MenuRow cursor-border cause (VERIFY)**: the `action-menu-1.0-*`
  trio — if the captured state holds a highlighted row the cursor
  border moves them; if not, zero delta.
- **D-6 swatch-ring cause (VERIFY, NEW vs parent plan)**:
  `labels-overlay-1.0-1000`, `labels-form-open-1.0-1000` — if the
  captured states carry a selected swatch, the selection-ink re-point
  moves them (shared-assembly consequence, §1.2.1).
- Exempt (expected): `icon-probe-*`, `alarm-window-*` (no dropdowns);
  `recur-editor-*` (no dropdown field visible; chips already landed).

Commit: `test(ui): re-baseline the dropdown-field and panel goldens for
the ruled ring language (#1708)`.

### 4.5 Commits (each green, hooks passing, no `--no-verify`)

1. `feat(ui): the dropdown field wears the grey rest ring and the flyout family speaks one ring language (#1708, Q4/Q5/Q6 ruled)` —
   probes (RED first) + widget edits + journeys + docs.
2. `test(ui): re-baseline the dropdown-field and panel goldens for the ruled ring language (#1708)` —
   the diff-driven golden set + geometry sidecars + the PR-body
   re-baseline list.

## 5. Structural inventory expectations

| Inventory | Expected delta |
|---|---|
| `widget_policy_inventory.rs` | 0 (no new `TouchArea`/`FocusScope`/`key-pressed`/`visible:` — borders and colours only) |
| `view_mount_inventory.rs` | 0 (no callback-set changes) |
| `seam_inventory.rs` | 0 adapter-seam changes expected; probe out-properties are test-side. UNVERIFIED until the suite runs |
| `modal_dismiss_reachability.rs` | 0 (US-94/S6 re-verifies; escape grammar untouched) |
| `severing_census.rs`, `ui_purity_inventory.rs`, `source_scan.rs` | 0 |

## 6. `scripts/mutation-accepted.txt` impact

Verified: this chunk's production edits are `.slint`-only — **zero**
Rust production lines move, zero accepted-entry shifts, and **no
`cargo mutants` run is required**. Contingency (dispatcher law): any
unexpected Rust edit in `crates/taskboard-ui-slint/src` triggers a
bounded, changed-lines-only run —
`scripts/mutants-gate.sh -p taskboard-ui-slint --file <file> --re '<changed pattern>'`
(≤ 30 min; unanchored `--re` alongside `--file` per
`docs/testing_strategy.org` §13) — and any surviving mutant lands in
`scripts/mutation-accepted.txt` in the SAME commit (the #1718 law).

## 7. UX coverage gate

Stage 2 runs
`scripts/ux-coverage.sh .artifacts/plans/2026-12-04-m2c-option-switcher-chrome-ux-plan.md --gate`
and must clear its claimed rows: US-94/S1–S6 and US-95/S1–S3 FOUND
(W-15…W-23 nominated). MISSING on an unclaimed row is not this stage's
debt. Note: #1938's modal constraint is why US-94/S5's journey is
nominated on the task-view mount, not the capture mount; if the
coverage script's row text pins the capture surface, the stage records
the re-homing in the PR body rather than weakening the row.

## 8. Stage-2 prompt (paste-ready; dispatch verbatim)

> You are the STAGE 2 (implementation) agent for chunk 4 of the M2c
> option-switcher round (#1708). Worktree:
> `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-feat-ui-m2c-dropdown-sibling-chrome`,
> branch `feat/ui-m2c-dropdown-sibling-chrome` (stages 1–3 landed
> through `edae02436`). Your normative plan is
> `.artifacts/plans/2026-12-14-m2c-stage4-dropdown-sibling-chrome-plan.md`
> (§4 is your work order; §3's four deliverables are acceptance
> criteria), chunked from the parent plan §4 + UX plan US-94/US-95.
> Read AGENTS.md before anything else.
>
> Discipline (non-negotiable, restated verbatim):
> - EVERY cargo invocation routes through
>   `scripts/memory-gate.sh <command…>` — a targeted
>   `cargo test -p`, a build, clippy, anything. The gate must never see
>   an un-gated cargo command.
> - The full suite runs ONLY as
>   `scripts/run-quality-gates.sh cargo nextest run --workspace` —
>   never the bare command, never in parallel with other cargo work.
> - The local coverage trio is BANNED (operator ruling 2026-12-04):
>   CI's Code Coverage job is the coverage oracle. Never run
>   `cargo llvm-cov` locally.
> - Never `--no-verify`. Commit only green (hooks passing, clippy
>   `-D warnings` clean, fmt clean). Commit subjects
>   `<type>(<module>): …` per the plan §4.5.
> - TDD: probe/journey tests first (RED), then the widget edits
>   (GREEN), then goldens (diff-driven, §4.4's procedure and inspection
>   bar), then docs. No weakening of an existing test; a new failing
>   test is a bug candidate first.
> - Produce §3's four deliverables: the /var/tmp before/after renders
>   (1.0 + kiosk 0.5, light + dark, crops of the outgoing goldens in
>   "before"; never committed), the `scripts/layout_review.py`
>   before/after, the explicit golden re-baseline list with a cause per
>   scene (goes in the PR body), and respect the MERGE HOLD — your
>   scope and the reviewer's END at PR-open; the dispatcher owns the
>   operator render approval, the CI watch, teardown, and any at-merge
>   issue closures. Do not wait for or watch CI.
> - #1938 law: no user-channel journey is nominated on any
>   ModalDialogHost surface (plan §1.3 is the reachability verdict per
>   surface).
> - Before finishing: kill every poller/background watcher you spawned.
> - Do not push to any remote other than opening the PR branch push the
>   protocol prescribes; do not open or comment on GitHub issues —
>   report out-of-scope findings to the dispatcher instead.
>
> Hand off at: both commits landed, PR open, `gh pr checks` green,
> renders + re-baseline list + layout_review before/after referenced in
> the PR body.

## 9. Stage-3 prompt (paste-ready; dispatch verbatim)

> You are the STAGE 3 (review) agent for chunk 4 of the M2c round
> (#1708). Worktree and branch as dispatched. Review the landed stage-2
> work against
> `.artifacts/plans/2026-12-14-m2c-stage4-dropdown-sibling-chrome-plan.md`
> (§3's deliverables, §4's edit list, §5's inventory expectations, §7's
> coverage gate) and the origins it cites. Re-run
> `scripts/ux-coverage.sh <ux-plan> --gate` and the walkthrough protocol
> for the UX journey rows.
>
> Discipline (non-negotiable, restated verbatim):
> - EVERY cargo invocation routes through `scripts/memory-gate.sh`; the
>   full suite ONLY as
>   `scripts/run-quality-gates.sh cargo nextest run --workspace`; the
>   local coverage trio is BANNED (CI is the oracle).
> - Never `--no-verify`; green commits only.
> - Your scope ENDS AT PR-OPEN. The PR holds for the operator's render
>   approval (the MERGE HOLD, plan §3.4): you do NOT watch CI, do NOT
>   report check status as a gate, do NOT request merge. The dispatcher
>   owns the CI watch, the operator render approval, teardown, and
>   at-merge issue closures.
> - Kill all pollers/background watchers before finishing.
> - Do not open or comment on GitHub issues; report findings (including
>   any `backlog:` candidates) to the dispatcher.
