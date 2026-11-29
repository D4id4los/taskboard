# Labels palette grid — chunk-2 plan (labels palette round)

- **Date**: 2026-11-29
- **Kind**: `[Plan]` — TDD-first implementation plan for dispatch chunk 2
  of the labels-palette round (the palette grid integration), from
  `.artifacts/plans/2026-11-28-labels-palette-dispatch-plan.md` §1/§3
  (prompts 2.1/2.2) against the accepted origins
  `.artifacts/reports/2026-11-28-labels-palette-design-report.md`
  (§2 normative, §3.4/§3.6/§3.7) and
  `.artifacts/plans/2026-11-28-labels-palette-ux-journey-plan.md`
  (US-40/S1–S3, W-1, W-2, W-5).
- **Status**: READY — every open question resolved below with a
  recorded decision (D-1…D-7). Branch: `feat/labels-palette-grid`,
  worktree `../taskboard-WT-feat-labels-palette-grid`, based on
  `origin/main` @ ebc4de04 (chunk 1's landed widget).
- **Scope**: ONE file edited
  (`crates/taskboard-ui-slint/ui/compositions/labels-overlay.slint`)
  plus new tests (`tests/journeys/labels_palette_journeys.rs` NEW,
  `tests/probes/labels_palette_probe_tests.rs` NEW, registered in
  `tests/journey_suites.rs` / `tests/probe_composition.rs`). No picker
  mount change (chunk 3), no adapter/model/domain diff, no goldens
  regen (D-5: the D7 golden is not owed one).

## 1. The mount (labels-overlay.slint)

Inside the `if (root.form-open)` mount, the overflowing swatch row
(`HorizontalLayout`: the 27-cell `for swatch[index] in root.swatches`
loop + stretch spacer + `commit-btn`/`discard-btn`, the #1598 defect)
is **replaced**, not shadowed:

1. **The grid mount** — `ColourPickerAssembly` (import from
   `../widgets/colour-pickers.slint`, with `PickMode`) in the
   `grid-only` posture:

   ```slint
   ColourPickerAssembly {
       mode: PickMode.grid-only;
       swatches: root.swatches;
       swatch-selected: root.swatch-selected;
       swatch-clicked(index) => root.swatch-clicked(index);
   }
   ```

   The `hue`/`sat`/`val`/`hue-colour` properties stay UNSET (defaults)
   — the picker pair is unmounted by the mode, so the projection is
   dead surface here; binding it would imply the pair is live (it is
   chunk 3's mount). `swatch-clicked` forwards **verbatim** (the flat
   `col·3+row` int; no adapter seam invented in the overlay).

2. **The commit/discard row** — a `HorizontalLayout` holding the
   stretch spacer + `commit-btn` + `discard-btn` verbatim (same ids,
   labels, descriptions, callbacks; the mask-walk consumption grabs
   `commit-btn`/`discard-btn` by id at indices 3/4, unchanged).

**The widget owns the geometry** — no cell length, gap, or grid width
binding appears in the overlay (a length binding at the mount site is
a stage-3 finding). The overlay keeps: the colour field's
`watch-swatch-selected` changed-handler (the re-seed edge — the
adapter still updates `swatch-selected` + `form-colour`, so the edge
fires unchanged on grid selections), the picker's old `ColourPicker`
mount (chunk 3 replaces it), every other form element.

## 2. The mask walk extent — D-1 (decision): stays 6 in this chunk

Design §3.5's end-state extent 9 (panel, title, colour, SV, hue,
grid, commit, discard, close) counts the picker pair's stops — chunk
3's territory ("the extent 6→9 lands in the SAME commit as the new
tab stops", dispatch §4). Chunk 2 adds exactly ONE new tab stop (the
grid's FocusScope, `focus-on-tab-navigation` — real Tab reaches it)
while the mask walk's arithmetic is index-explicit (`focus-index == 3
→ commit-btn.grab()`), so the 6-stop extent and every existing walk
probe stay green untouched. The grid's interim absence from the
mask-walk stop list is recorded here as deliberate chunk-3 debt; the
dispatch table's "the form-open extent may legitimately change only
if the stage-1 plan recorded it" clause is satisfied by this
recording: it does NOT change in chunk 2.

## 3. The tests (TDD order)

### 3.1 Journey tests — `tests/journeys/labels_palette_journeys.rs` (NEW)

Registered as `mod labels_palette_journeys;` in `tests/journey_suites.rs`.
Harness style copied from `schedule_colour_journeys.rs` (the
`open_label_form` preamble over `fixture::golden_state()`). The grid
is addressed by its accessible label `"Label colour palette"` — a
label is an element ADDRESS (the house discipline), never assertion
text.

- **T-J1 `us40_s1_grid_cell_click_reseeds_the_draft`** (W-1,
  US-40/S1, AC-2): form open → find the grid scope, click cell
  `(col, row)` at `origin + (col·36 + 16, row·36 + 16)` (the full
  32 px/4 px lattice; at every reachable dialog width ≥ 336 px inner
  the cells sit at their max tokens — the compression only bites
  below) → assert `get_label_overlay_form_colour()` equals
  `derived_swatches()[col·3+row]` EXACTLY (the typed re-seed oracle;
  a row-major transpose fails it by construction). Two cells clicked
  (a middle cell and cell (8,2)) — the second also proves the re-seed
  edge fires twice (the colour field's `watch-swatch-selected`
  handler refreshes the text per selection).
- **T-J2 `us40_s2_grid_keyboard_reseeds_the_draft`** (W-2, US-40/S2,
  AC-3): form open → drive real Tab strokes, bounded loop, until
  `focused_label()` addresses `"Label colour palette"` (deterministic:
  strokes + `advance_time(0)` between, a hard iteration cap instead
  of any sleep) → the cursor initialises to `swatch-selected` (the
  armed index, resolved Rust-side from the seeded draft's own hex —
  recognition over recall is thereby *exercised*, not assumed) → one
  `→` arrow stroke (flat +3) → Return stroke → assert the draft hex
  equals `derived_swatches()[armed + 3]` exactly. The keyboard path
  rides the identical `swatch-clicked` seam (the widget's
  `activate-cursor`), so the seam semantics need no separate pin.

D-4 (journey keyboard drive): raw strokes through
`harness.driver.press_stroke` (the probe-tier grammar, which chunk 1
proved drivable) with the bounded focused-label walk replacing
hard-coded tab counts — the walk count is layout-dependent (the old
picker's two stops sit between the colour field and the grid) and a
count pin would be exactly the "current behavior" debt AGENTS §5
bans.

### 3.2 The #1598 probe — `tests/probes/labels_palette_probe_tests.rs` (NEW)

Registered as a `#[path = "probes/labels_palette_probe_tests.rs"] mod`
in `tests/probe_composition.rs`. W-5's named test
`us40_s3_grid_stays_inside_the_panel_at_min_width` lands HERE (D-2:
the dispatch table allows chunk 2 or 3; this chunk owns the #1598
fix, so its verifier ships with it — US-40/S3 FOUND after this
chunk). Shape: `support::driver::run` +
`Harness::mount_on_driver_no_escape_with_settings` over
`fixture::golden_state()` (the real AppWindow — the dialog host's
width law is the subject, a synthetic probe window would not exercise
it), `invoke_labels_manage_asked` + `invoke_labels_overlay_add_
requested` to open the form, `set_window_size(300, 800)` (below the
376 px regime — the dialog bottoms at its 280 px floor, inner 264 px,
the narrowest reachable posture, §2.5), then the typed geometry
oracle: the grid scope's (`"Label colour palette"`)
`absolute_position + size` right edge ≤ the panel's (`"Labels"`
region) right edge − `Theme.space-2` (8 px, the inner padding — the
"inner right edge" letter). Fails against the old swatch row by
construction (that row's min content 656 px overflows any dialog).

D-3 (the 8 px constant in the probe): the px literal is the panel's
own `padding: Theme.space-2` read at base-scale 1 — the same literal
convention the probe tier already uses (chunk 1's 36.0 pitch), not a
magic number.

### 3.3 Verbatim survivors — must pass untouched

- `us29_s1_swatch_row_shows_the_tone_ladder_grid` (the 27-row model
  count + `swatch_clicked(3)` exact-hex re-seed): passes because the
  mount forwards the model and the flat index verbatim. NOT touched.
- `us28_s1–s4`: the old picker mount is untouched; the projection
  seams are unchanged. NOT touched.
- The D7 golden `the_labels_overlay_golden_holds`: see D-5.

## 4. Open questions — all resolved

| # | Question | Decision |
|---|---|---|
| D-1 | Does chunk 2 bump the mask-walk extent? | No — stays 6; the grid is a real Tab stop but joins the walk's stop list in chunk 3's extent edit (§2) |
| D-2 | Which chunk lands W-5's `us40_s3` probe? | Chunk 2 (this one) — the fix and its verifier ship together (§3.2) |
| D-3 | px literals in the probe | allowed at the probe tier (§3.2) |
| D-4 | How the journey drives the grid keyboard path | bounded Tab walk to the accessible-label address + raw arrow/Return strokes (§3.1) |
| D-5 | Does the D7 golden need regen? | Determined by running the compare after the change; predicted NO — the golden captures the form-CLOSED roster render and the changed mount sits inside the `if (root.form-open)` conditional, so no form-closed pixel can move. If the compare fails, the committed golden cannot ship failing: regenerate ONLY that golden (`TASKBOARD_REGEN_GOLDENS=1 cargo nextest run -p taskboard-ui-slint --test journey_suites the_labels_overlay_golden_holds`, second `--no-fail-fast` pass per the regen protocol — the post-write failure is by design), commit as its own `test(ui): …` commit, review the PNG diff |
| D-6 | TDD commit shape | the chunk-1 D-6 precedent: the acceptance tests are authored first and driven red→green in the worktree (red = the journey/probe fails against the un-mounted overlay), then tests + mount land as ONE standalone `feat(ui)` commit — a commit whose tree fails `nextest` cannot stand alone |
| D-7 | `swatch-selected` defaults / unset projection props | grid-only leaves `hue`/`sat`/`val`/`hue-colour` at their widget defaults; the pair is unmounted, binding them would be dead surface implying a live picker (§1) |

## 5. Gates & commit plan

1. `feat(ui): the labels form mounts the palette grid — the #1598 swatch-row overflow repaired (#1598)`
   — the overlay mount + both new test files + registrations, tests
   authored red first (D-6).
2. (conditional, only if D-5's compare fails) `test(ui): the labels-overlay golden re-baselines for the grid mount (#1598)`.

Gates: pre-commit hooks on every commit; then
`scripts/run-quality-gates.sh cargo nextest run --workspace`
backgrounded + poll (flock deferral per the dispatch discipline);
`scripts/ux-coverage.sh .artifacts/plans/2026-11-28-labels-palette-ux-journey-plan.md --gate`
— expected post-chunk counts: 19 checks, 16 FOUND (W-1, W-2, W-5 /
US-40/S1–S3 newly FOUND), 2 MISSING (W-3, W-4 — chunk 3), 1 BOUND
(US-41/S3), 0 AMBIGUOUS, 0 INVENTORY-MISS. Known foreign failure
tolerated per the dispatcher: `taskboard-app::cli_tasks
cli_habits::h08_history_renders_the_grid_vocabulary_chronologically`
(#1622). No full §10 suite, no llvm-cov (dispatcher-owned).

Estimated diff: ~30 lines slint (the mount swap) + ~230 lines test
Rust + 2 registration lines.

## 6. Implementation addendum (recorded deviations, 2026-11-29)

- **D-5 verdict — the D7 golden does NOT drift**: the compare run is
  green against the committed PNG (the golden's subject is the
  form-closed roster render; the changed mount sits inside the
  form-open conditional). No regen is owed in this chunk; the
  form-open golden belongs to chunk 3.
- **The widget's grid needed two geometry seams to stretch** (both in
  the widget — no length is bound at the mount site): the grid
  FocusScope binds `width: 100%` (content-sizing left it at its min
  248 px), and the cells gained `preferred-width/height:
  Theme.space-6` — the dialog host sizes the body by the panel's
  PREFERRED width, and min/max-only cells read preferred = min (the
  24 px floor), so the full 32 px posture was unreachable. Recorded
  as a chunk-1 API amendment (D-5-of-chunk-1's observation-seam
  precedent).
- **The board-mount dialog is materially narrower than the design's
  360 px prose**: its ModalDialogHost container resolves to the 280 px
  floor (inner 264 px), so the grid renders at its compression
  posture there (the §2.5 law working as designed — nothing
  overflows, the #1598 defect is repaired by construction; the old
  row's 656 px overflowed exactly this host). The task-detail mount's
  dialog is the wide posture. Filed as a backlog finding (the 32 px
  #1460 targets materialize only where the host allows ≥ 336 px
  inner).
- **Journey click lattice**: cell width and height are derived
  SEPARATELY from the realized rect (the narrow host mixes a 24 px
  column floor with 32 px rows); a single-pitch assumption clicks
  into row gaps.

- **D-1 revised — the walk extent grows 6→7 in THIS chunk.** The red
  run disproved the original decision: raw Tab inside the labels
  overlay routes through the adapter-driven mask walk, whose stop
  inventory is the host's declared extent — with the grid absent from
  that inventory, US-40/S2's keyboard reachability does not exist
  (the walk steps over it entirely). Chunk 2 therefore mounts the
  grid as walk stop 3 (panel 0, title 1, colour 2, **grid 3**, commit
  4, discard 5, close 6; extent 7), and chunk 3 still owns the
  remaining 7→9 growth (the picker pair's two stops, in the same
  commit as their tab stops). Because the grid's FocusScope lives
  inside the widget's conditional mount, it is unnamed from the
  overlay — the widget gained one consumer-facing focus seam:
  `in-out property <int> grid-focus-nonce` + `public function
  focus-grid()` (the overlay's `changed watch-mask-nonce`
  stop-consumption shape; the nonce bump lands focus on the scope).
  No existing test pinned the labels form-open extent, so no probe
  edit was owed; the detail-focus walk probes are entries-overlay
  scope.
- **Journey geometry seam**: the form is a conditional mount, so its
  element-query geometry reads stale (#1023's law — the red run's
  first symptom: clicks at queried origins landed nowhere). The
  journeys read the grid's rect through `driver::focused_rect()`
  after walking Tab to the stop (the focus-ring probes' proven seam)
  instead of any conditional-mount element query.

- **Journey-plan nomination paths corrected (factual, not semantic)**:
  the ACCEPTED journey plan's §6 Test column spelled the evidence
  paths repo-root-relative (`tests/journeys/…`), which never resolves
  (the files live under `crates/taskboard-ui-slint/tests/…`) — the
  ux-coverage gate's nominating reader read the landed US-40 rows
  MISSING on the spelling alone. The §6 paths (and the §6 test-alias
  target) are corrected to the crate-qualified spellings; no story,
  step, wiring, or test identity changed.
