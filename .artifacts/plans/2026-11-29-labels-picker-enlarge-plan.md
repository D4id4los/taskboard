# Labels picker enlargement + dialog body fill — chunk-3 plan (labels palette round)

- **Date**: 2026-11-29
- **Kind**: `[Plan]` — TDD-first implementation plan for dispatch chunk 3
  of the labels-palette round (the enlarged picker + integration), from
  `.artifacts/plans/2026-11-28-labels-palette-dispatch-plan.md` §1/§4
  (prompts 3.1/3.2) against the accepted origins
  `.artifacts/reports/2026-11-28-labels-palette-design-report.md`
  (§3 normative, §3.7, §4) and
  `.artifacts/plans/2026-11-28-labels-palette-ux-journey-plan.md`
  (US-41, W-3/W-4/W-6; W-5's probe row).
- **Status**: READY — every open question resolved below with a
  recorded decision (D-1…D-8), including the operator's 2026-11-29
  widen ruling (§1) and its empirical re-derivation. Branch:
  `feat/labels-picker-enlarge`, worktree
  `../taskboard-WT-feat-labels-picker-enlarge`, based on `origin/main`
  @ 7975d06f (chunk 1's widget and chunk 2's grid mount both landed).
- **Scope**: `ui/widgets/modal-dialog-host.slint` (the body-fill fix,
  §1), `ui/widgets/colour-pickers.slint` (the picker-pair focus seams,
  §2), `ui/compositions/labels-overlay.slint` (the picker mount, the
  echo growth, the walk extent 7→9, §3), `ui/app-window.slint` (no
  width-law change — see §1), DELETION of
  `ui/compositions/colour-picker.slint` (D-4), tests
  (`labels_palette_journeys.rs` +us41_s1/s2,
  `labels_palette_probe_tests.rs` +us40_s4, `golden_visuals.rs`
  +form-open golden), and the journey-plan amendment (§6).

## 1. The dialog width (the operator's 2026-11-29 widen ruling) — D-1

**The ruling**: the labels dialog (create and edit, every mount) gets
a width law such that the colour grid renders its full 32 px cells
(9·32 + 8·4 = 320 px) and the tone band + hue bar pair together span
the full inner width, with a minimum inner content width of ≥ 320 px
plus insets.

**Empirical re-derivation** (this chunk's planning diagnostics, all
through the honest seams — snapshot pixels and `focused_rect`; the
stale-geometry law #1023 makes conditional-mount a11y element queries
unreliable):

- The dialog's width LAW is fine and stays: both labels mounts bind
  `body-preferred-width: Theme.menu-max-width` (360 px), and the
  host's law (`min(viewport − 2·space-2, dialog-max-width,
  max(preferred, dialog-min-width))`) realizes **360 px** at every
  reachable viewport — the app window's `min-width` is 480 px
  (`app-window.slint` line 185), so the sub-376 px regime where the
  dialog would drop toward its 280 px floor is unreachable. Measured:
  host width 800, `body-preferred-width` 360 (read through a
  temporary `MaskWalkFacts` diagnostic, since reverted), and the
  software-renderer snapshot shows the ~355 px chrome dialog centered
  over the board.
- **The real defect** (what chunk 2 mis-diagnosed as "the board-mount
  dialog resolves to the 280 px floor"): the host's body wrapper is
  `body := Rectangle { HorizontalLayout { @children } }`. A
  `HorizontalLayout` sizes a child **at its preferred width** — the
  `LabelsPanel` has no width binding, so it renders at its content
  preferred ≈ 264 px, left-aligned inside the 344 px body: dead space
  on the right, and the palette grid inside it floors at its 24 px
  compression lattice (9·24 + 8·4 = 248 px). The snapshot and the
  focus-seam rect (grid 248 px wide inside a ~360 px dialog) both
  show it. Chunk 2's §6 addendum ("the ModalDialogHost container
  resolves to the 280 px floor") read the panel's *preferred-width
  shadow* off the stale a11y seam; the host itself was never narrow.
- **The fix, at the single place that owns the law** (the host): the
  body wrapper must give the body child the dialog's full inner
  width — the R-6 law sizes the *panel*; the body child fills it.
  Shape (no px literals, no new token):

  ```slint
  body := Rectangle {
      HorizontalLayout {
          width: 100%;
          height: 100%;
          Rectangle {
              horizontal-stretch: 1;
              min-width: 0;
              VerticalLayout { @children }
          }
      }
  }
  ```

  Every `ModalDialogHost` consumer passes exactly ONE body child
  (CaptureOverlay, RecurEditor, ExportDialog, the palette dialog,
  HabitHistoryView, ReviewWalkOverlay, the two LabelsPanel mounts,
  the framework probe's own single `HorizontalLayout` child), so the
  wrap changes no consumer's element count. Consumers that bind their
  own width (CaptureOverlay's dialog-max posture) are unchanged.
  The existing golden corpus (capture-overlay, recur-editor-modal,
  …) and the G-catalogue host probes verify no host-wide drift.

**Resulting geometry** (base-scale 1): dialog 360 → body inner 344 ≥
320 (the grid's full lattice, cells at their `space-6`
preferred/max) with 24 px slack; the picker pair (SV area + hue bar)
stretches to 344 by the widget's own layout stretch. **No width-law
or token change is owed**; `menu-max-width` remains the labels
mounts' preferred. The narrow-regime law (cells compress to the
`space-5` 24 px AA floor) stays intact and stays unreachable at the
app's 480 px minimum window width; the Flickable fallback remains the
non-goal it was. `us40_s3_grid_stays_inside_the_panel_at_min_width`
is untouched (it pins the inside-ness invariant, not the 280 px
floor, and still passes at the 300 px probe viewport).

## 2. The widget seams chunk 3 adds (`colour-pickers.slint`)

The mask walk's stop consumption cannot name the picker pair's
FocusScopes from the overlay (conditional mount inside the widget —
chunk 2's `focus-grid()` nonce precedent). The widget gains the same
seam for the pair:

- `in-out property <int> sv-focus-nonce` + `public function
  focus-sv()` (bumps the nonce; the SV scope's `changed
  watch-*-nonce` focuses itself),
- `in-out property <int> hue-focus-nonce` + `public function
  focus-hue()`.

Same shape as `grid-focus-nonce` verbatim (comment discipline: the
nonce-seam constraint, not narration). No callback, projection, or
geometry change — the picker pair's `us28`-semantics surface is
untouched.

## 3. The mount (`labels-overlay.slint`)

1. **The picker-pair mount** replaces the `ColourPicker` mount:
   `palette` (the existing `ColourPickerAssembly`) becomes
   `mode: PickMode.both`, binding `hue: root.picker-hue`,
   `sat: root.picker-sat`, `val: root.picker-val`,
   `hue-colour: root.picker-hue-colour`,
   `hue-picked(h) => root.hue-picked(h)`,
   `sat-val-picked(s, v) => root.sat-val-picked(s, v)` — the
   projection properties and callbacks forwarded verbatim (design
   §3.6: zero seam delta). The separate `ColourPicker { visible:
   root.form-open; … }` mount is **deleted**, and its import with it.
2. **The preview echo grows** `space-4` → `space-6` (16 → 32 px,
   design §3.3's stack item 2). Mount-only read: the growth never
   re-seeds the colour field (the `watch-swatch-selected` edge is
   untouched).
3. **The walk extent grows 7 → 9** in the SAME commit as the new tab
   stops (dispatch §4 trap): `watch-extent: root.form-open ? 9 : 3`;
   the stop order is panel 0, title 1, colour 2, **SV 3, hue 4**,
   grid 5, commit 6, discard 7, close 8; the conditional mount's
   consumption gains `else if (index == 3) { palette.focus-sv(); }`
   and `== 4 => palette.focus-hue()`, and the grid/commit/discard
   arms move to 5/6/7 (design §3.5).
4. The commit/discard row, the re-seed edge, and every other form
   element stay verbatim.

**D-4 — the fate of `colour-picker.slint`**: its ONLY consumer is the
labels overlay (grep: no other `.slint`, no test mounts it). The
mount's deletion orphans the file → **delete
`ui/compositions/colour-picker.slint`** (the dispatch trap names
leftover dead surface a finding). The board picker's hand-rolled
strip in `app-window.slint` is NOT touched (#1620 owns it).

## 4. The tests (TDD order)

### 4.1 Journey tests — `tests/journeys/labels_palette_journeys.rs`

Harness style unchanged (`open_label_form` preamble over
`fixture::golden_state()`; the `focus_grid`-shaped bounded Tab walk +
`focused_rect` seam — the #1023-safe geometry read). The pair's stops
are addressed by their accessible labels `"Shade"` (SV) and `"Hue"`
(bar) — element addresses, never assertion text.

- **T-J1 `us41_s1_sv_drag_writes_the_draft_hex`** (W-3, US-41/S1,
  AC-2): form open → walk to `"Shade"` → settled rect →
  `press_at` a point at a known fraction of the rect (e.g. ¼ across,
  ⅓ down), `drag_move_to` a second point past the 8 px slop,
  `release_at` → the draft hex equals
  `presentation::hsv_to_hex(seed_hue, sat(x), val(y))` where sat/val
  come from the FINAL pointer position mapped through the rect (the
  widget's own `sat-at`/`val-at` arithmetic), hue from the seeded
  draft. Also asserts the preview echo re-rendered via the already
  pinned `form-colour` single-truth oracle (typed, no pixel).
- **T-J2 `us41_s2_hue_drag_writes_the_draft_hex`** (W-4, US-41/S2,
  AC-2): same shape on `"Hue"`: expected hue =
  `clamp((x−x₀)/w, 0, 0.9999)·360`, untouched sat/val from the seed.
  A drag across the rect's midpoint exercises `moved`-gesture
  re-emission (the press point alone is not the oracle).
- **us40_s1/us40_s2 and the journey helper functions stand
  verbatim** — the walk grows by two stops and the bounded loop
  absorbs it by construction (that is why chunk 2 banned a
  hard-coded tab count).

### 4.2 The width/fill probe — `tests/probes/labels_palette_probe_tests.rs`

- **T-P1 `us40_s4_grid_and_picker_fill_the_dialog_body`** (new W-7,
  US-40/S4 — the operator's user-visible geometry fact): the real
  AppWindow (the host law is the subject), board-mount dialog, form
  open, DEFAULT test window (the reachable posture): walk to each
  stop and read `focused_rect`: the grid's rect width equals 320
  (9·32 + 8·4 at base-scale 1 — the probe-tier literal convention,
  chunk-2 D-3) and the `"Shade"`/`"Hue"` rects' width each equal 344
  (360 − 2·8, the body inner). Positive law: the cells are AT their
  32 px max, not merely inside (inside-ness is us40_s3's invariant).
- **`us40_s3_grid_stays_inside_the_panel_at_min_width`**: NOT
  touched (§1).

### 4.3 Verbatim survivors

- `us28_s1`–`us28_s4` (the picker seam semantics; they drive the
  adapter seams directly and never touch the mount) — pass
  verbatim.
- `us29_s1` — untouched (chunk 2's contract).
- The overlay walk probes (`detail_focus_journeys.rs`) are
  entries-overlay scope — untouched.

### 4.4 Goldens

- **The D7 golden** (`the_labels_overlay_golden_holds`): the form-
  closed roster render; the changed mount sits inside the
  form-open conditional → predicted unchanged. The compare decides
  (chunk-2 D-5's protocol); if it drifts, regenerate ONLY it.
- **The NEW form-open golden** (`the_labels_form_open_golden_holds`,
  wave-2 style): the labels overlay over the task detail with the
  CREATE FORM open (title + colour field + the enlarged picker pair
  + the grid + the commit/discard row) — the design §5 "After"
  mockup's pixel contract, and the stage-3 walkthrough's manual
  artefact. `pin_utc_zone` + `fixture::PINNED_NOW` + `scale_settings
  (1.0)` + width 1000, `headless_renderer: true`, typed preconditions
  (`labels_open`, `label_overlay_form_open`), same
  `capture_golden`/`GoldenMeta`/manifest-upsert machinery; regen via
  the standard protocol (`TASKBOARD_REGEN_GOLDENS=1 cargo nextest run
  -p taskboard-ui-slint --test journey_suites <both golden tests>
  --no-fail-fast`, two passes, the post-write failure is by design
  and never "fixed").
- **The committed PNGs are LOOKED AT** (Read tool) before landing:
  32 px cells in a 9×3 lattice filling the body; SV band above the
  full-width hue bar; the 32 px preview echo at the colour field; no
  clipping; the commit/discard pair on its own row. If it looks
  wrong, fix the layout — never the golden.

## 5. Open questions — all resolved

| # | Question | Decision |
|---|---|---|
| D-1 | Does the width law change? | No law/token change — the 360 preferred already lands (§1); the defect is the host body wrapper sizing the child at preferred. The host gains the stretch wrap; §1 records the arithmetic and the host analysis. Chunk 2's "280 floor" addendum is corrected here. |
| D-2 | Host-wide blast radius of the body wrap | Every consumer passes exactly one body child; self-sizing children (CaptureOverlay) unchanged; the golden corpus + G-catalogue probes verify. A consumer rendered narrower than its dialog by DESIGN is not known to exist; if a golden regressions appear, that dialog's child gains an explicit width binding (its own law), never a host carve-out. |
| D-3 | Does the walk extent land with the tab stops? | Yes — one commit (dispatch §4 trap); extent 9, consumption arms re-indexed (§3.3). |
| D-4 | `colour-picker.slint`'s fate | Deleted — no other consumer (§3.4). |
| D-5 | The picker's focus seams | The chunk-2 nonce pattern twice (`focus-sv`/`focus-hue`, §2) — the conditional mount cannot be named from the overlay. |
| D-6 | TDD commit shape | The chunk-2 D-6 precedent: acceptance tests authored red (us41_s1/s2 + us40_s4 fail against the un-mounted `ColourPicker`/compressed grid), then tests + mount + widget seams + host wrap land as ONE standalone `feat(ui)` commit. |
| D-7 | Goldens ownership | This chunk: D7 compare + the NEW form-open golden, its own `test(ui)` commit (§4.4). |
| D-8 | The journey-plan amendment | The operator's ruling names a new user-visible geometry fact; the ACCEPTED plan gains US-40/S4 (§4 table row), US-40/AC-5, and wiring row W-7 nominating the new probe — with a dated amendment note recording the ruling and the chunk-2 misdiagnosis correction. `scripts/ux-coverage.sh … --gate` exit 0 is this chunk's DoD. |

## 6. Journey-plan amendment (lands with this plan's commit)

`.artifacts/plans/2026-11-28-labels-palette-ux-journey-plan.md`:

- §3 US-40 gains **AC-5**: given the form open at any reachable
  window width, the grid renders its full 32 px lattice and the
  picker pair spans the dialog body's inner width (the operator's
  2026-11-29 widen ruling) — verified by probe test.
- §4 US-40 table gains step **US-40/S4** (display-only probe row: no
  dispatch; the grid + pair fill the dialog body; escape column: the
  sub-376 px viewport regime compresses to the 24 px floor and is
  unreachable at the app's minimum window size).
- §6 gains wiring row **W-7** (display/probe row like W-5, no
  callback/no command) nominating
  `crates/taskboard-ui-slint/tests/probes/labels_palette_probe_tests.rs::us40_s4_grid_and_picker_fill_the_dialog_body`.
- A dated amendment note (2026-11-29) records the ruling and the
  chunk-2 addendum correction (the dialog host was never 280 px; the
  body child was preferred-width-parked inside the 360 px dialog).

## 7. Gates & commit plan

1. `docs(plan): labels picker enlargement chunk plan (#1598, #1460)`
   — this plan + the journey-plan amendment.
2. `feat(ui): the labels form mounts the enlarged picker pair — the
   dialog body fills, the walk grows to nine stops (#1598)` — the
   host wrap, the widget seams, the overlay mount + echo + extent,
   the `colour-picker.slint` deletion, and the red→green tests
   (D-6).
3. `test(ui): the labels form-open golden joins the corpus (#1598)`
   — the goldens (conditional D7 re-baseline + the new form-open
   PNG + manifest), PNGs reviewed (D-7).

Gates: pre-commit hooks on every commit; then
`scripts/run-quality-gates.sh cargo nextest run --workspace`
backgrounded + poll (flock deferral per the dispatch discipline —
commit all landed work before any wait); every `cargo` invocation
through `scripts/memory-gate.sh`; then
`scripts/ux-coverage.sh .artifacts/plans/2026-11-28-labels-palette-
ux-journey-plan.md --gate` — expected post-chunk counts: 21 checks,
19 FOUND, 0 MISSING, 2 BOUND (US-41/S3's alias + …), 0 AMBIGUOUS,
0 INVENTORY-MISS, **exit 0**. No full §10 suite, no llvm-cov, no
mutants (dispatcher-owned). Known foreign failure tolerated per the
dispatcher: `taskboard-app::cli_tasks
cli_habits::h08_history_renders_the_grid_vocabulary_chronologically`
(#1622).

Estimated diff: ~60 lines slint (host wrap + widget seams + mount +
deletion) + ~260 lines test Rust + ~30 lines journey-plan/plan docs.

## 8. Implementation addendum (recorded deviations & discoveries, 2026-11-29)

- **The realizable inner is 328 px, not 344**: the design §3.2 prose
  counted one padding layer. The realized chain: 360 dialog − 2×8
  host body padding = 344 body; the `LabelsPanel` fills it, and its
  own `space-2` padding leaves **328** for the form rows — the band
  the picker pair and the grid's FocusScope actually span. The 320 px
  lattice fits with 8 px slack; `us40_s4` pins 328 with the token
  arithmetic and the lattice as a floor (never a ceiling — the scope
  may stretch).
- **The host body fill**: the first wrap draft (HorizontalLayout >
  stretch cell > VerticalLayout) still read the inner layout at
  preferred; the landed shape is the minimal honest fill —
  `body := Rectangle { VerticalLayout { width: 100%; @children } }`.
  `@children` count is unchanged (every consumer passes one child).
- **The labels hosts' `walk-stops` now track the form flip**
  (`root.label-overlay-form-open ? 9 : 3`, both mounts): the host's
  D-W1-4 clamp writes `cursor = min(focus-index, walk-stops − 1)`,
  so with the mount-time 3 the walk cursor could never advance past
  stop 2 — hue/grid/commit/discard were keyboard-unreachable. The
  dynamic value lands in the SAME commit as the extent 9 (dispatch
  §4's same-commit trap, host side).
- **Red evidence**: with the implementation stashed, all three new
  tests fail against the pre-change tree (us41_s1/s2: the "Shade"
  stop is unreachable — the old `ColourPicker`'s stops sat outside
  the mask-walk inventory; us40_s4: unreachable). Green: 13/13 over
  us40_s1–s4, us41_s1–s2, us28_s1–s4, us29_s1.
- **Deterministic viewport pinning**: the testing backend's window
  size leaks across tests within one process (an earlier run measured
  344, a later run 328, no width-code change between), so us41_s1/s2
  and us40_s4 pin an explicit 1024×800 viewport before measuring
  (the clock-discipline law's deterministic-by-construction, applied
  to geometry).
