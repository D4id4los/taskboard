# M3b Board Colour Entry — Stage 1 Plan (#1446, chunk M3b-3a/3b)

- **Date**: 2026-12-04 (revised same day for the operator's ruling)
- **Kind**: Stage 1 implementation plan (planning only; Stage 2
  implements under the three-stage dispatch protocol)
- **Issue**: `#1446` (free-form board colour entry — picker/HEX on the
  board colour strip). **RULED — DISPATCHABLE** (operator, 2026-12-04).
- **The ruling's binding constraint (one-to-one assembly law)**: the
  board colour picker must be **essentially a one-to-one copy of the
  colour picker assembly used for labels/tags — the same widget, no
  duplication**: if the look of one changes, the other changes for
  free; any future element getting a colour picker must reuse the same
  assembly from the widget library.
- **#1620 relationship — SUBSUMED.** #1620 (operator ruling verbatim
  2026-11-28) is the assembly mirror: "the whole colour picking
  assembly from the labels onto the board colour picker… defined in
  one place in the widget/ folder and re-used in both places". Its
  presupposition — the assembly existing as a shared widget — is
  already on `origin/main` (`ui/widgets/colour-pickers.slint`, landed
  by the labels-palette dispatch chunk 1). What remains of #1620 is
  exactly this plan's **chunk 2** (the board strip mounts the shared
  assembly); #1620 closes when chunk 2 lands. There is no separate
  #1620 dispatch anymore — dispatching #1446's chunks delivers it.
- **Branches** (stacked, one PR per chunk; the rebase dance applies
  between them): chunk 1 `refactor/ui-m3b-colour-entry-assembly`;
  chunk 2 `feat/ui-m3b-board-colour-entry` stacked on chunk 1.
- **Worktrees**: `…/taskboard-WT-refactor-ui-m3b-colour-entry-assembly`,
  `…/taskboard-WT-feat-ui-m3b-board-colour-entry`
- **Base**: `origin/main` @ `d4ef403c`
- **UX journey plan**: `.artifacts/plans/2026-12-04-m3b-board-colour-entry-ux-plan.md`
  (**RULED 2026-12-04** — R-1…R-5 decided below; the dispatch gate is
  satisfied by the recorded rulings)
- **Round map**: M3b design round, chunk **M3b-3** (user-visible
  verbs), slices 3a + 3b re-cut by the ruling into chunk 1 (shared
  assembly) + chunk 2 (board mount). Siblings: M3b-1 (overlay stacking
  + menu key scope, #1254/#870), M3b-2 (light-palette contrast,
  #1674), M3b-3c (vi ladder, #691).
- **Operator standing direction honored**: the 2026-12-04 one-to-one
  law above supersedes the earlier "grid-only mirror first" posture —
  the strip mounts the SAME assembly the labels form mounts, in the
  SAME `both` posture, with only data differing.

## 0. Verified facts (exact `file:line` anchors, `origin/main` @ `d4ef403c`)

1. **The command already accepts free-form colour.**
   `crates/taskboard-domain/src/messages.rs:240–245`:
   `SetBoardColor { board: BoardId, color: Color }` — "lenient domain
   value; boundary layers validate". No `StateCommand` delta.
2. **The flow already carries a hex string.**
   `crates/taskboard-ui-slint/src/view_state.rs:594` (`Flow::BoardColorPick
   { board }`), `:4950–4990` (`begin_board_color` / `commit_board_color(&str)`
   / `cancel_board_color`; re-arm guard at `:4955`; the settle arm at
   `:4694`).
3. **The strip's seams are swatch-only today.**
   `crates/taskboard-ui-slint/src/adapter/seams/board.rs:158–186`
   (`install_board_color_seams`: `on_board_color_picked` maps the
   index through `presentation::derived_swatches()` and commits;
   `on_board_color_strip_dismissed` cancels).
4. **The strip's body is the LAST hand-rolled `TouchArea` in
   `app-window.slint`.**
   `crates/taskboard-ui-slint/ui/app-window.slint:1698–1744`
   (`board-color-host := AnchoredOverlayHost` with the inline swatch
   `Rectangle` + per-swatch `TouchArea` row and the explicit
   space-4+2·space-2 height law, `:1711`);
   `crates/taskboard-ui-slint/tests/inventory/widget_policy_inventory.rs`
   pins `app-window.slint × TouchArea { × 1` with the waiver note
   naming "the remaining site is the board-color swatch" — the chunk-2
   mount drives it to 0 and the pin moves with it. The same block
   carries the `drop-shadow-blur: Theme.space-2` waiver (`:1716–1724`,
   #1416: "the 24px-tall inline board-colour strip") — the waiver
   retires with the mount (the full assembly is a floating overlay
   carrying the tokenized shadow).
5. **The shared assembly exists, is the ONE layout home, and is
   labels-mounted in `both` posture.**
   `crates/taskboard-ui-slint/ui/widgets/colour-pickers.slint:1–19`
   (the header: "the ONE place that owns the layout of every
   colour-picking element … re-used wherever colour is picked"),
   `:31–37` (`PickMode { grid-only, free-only, both }`), `:55+`
   (`ColourPickerAssembly`: `swatches`, `swatch-selected`,
   `hue/sat/val/hue-colour` projection inputs, `swatch-clicked` /
   `hue-picked` / `sat-val-picked` callbacks, the roving-cursor grid +
   nonce focus hand-offs). The labels form mounts it at
   `ui/compositions/labels-overlay.slint:340–351`
   (`palette := ColourPickerAssembly { mode: PickMode.both; … }`).
6. **The labels colour SECTION = assembly + a hand-composed entry row
   beside it — the row is the remaining duplication the ruling kills.**
   `labels-overlay.slint:275–327`: the hex field
   (`colour-field := TextField`, placeholder "Colour (six hex digits)",
   mount-only `initial-text: root.form-colour` read, `validity:` echo,
   `accepted/edited` seams, the `watch-swatch-selected` re-seed edge
   `:302–305`), the preview `Rectangle` (`:312–320`), the conditional
   low-contrast caption (`:321–326`). This row's markup is labels-only
   today — chunk 1 moves it INTO the assembly so both consumers mount
   one component.
7. **One mount-site string is hardcoded inside the assembly.**
   `colour-pickers.slint:306`: the grid's
   `accessible-label: "Label colour palette"` — chunk 1 makes it data
   (an in-property defaulted to the labels value) so the board mount
   passes board wording without forking the widget.
8. **The hex grammar is `Color::parse` — verified (U-3 resolved).**
   `crates/taskboard-domain/src/entities.rs:55–72`: exactly six ASCII
   hex digits, any case, normalized lowercase; `#` not accepted. R-4(a)
   (mirror the labels field verbatim) IS this grammar.
9. **The board's data pushes exist.**
   `crates/taskboard-ui-slint/src/models.rs:2346–2365`
   (`set_board_color_strip_open` over the armed-selected board;
   `board-color-swatches`; `board-color-strip-selected` lenient ring).
   The labels-side push law (draft string, `Color::parse` validity,
   low-contrast fact via `presentation::label_surface_contrast_low`,
   preview echo via `swatch_hex`, `hex_to_hsv` projection no-clobber)
   is `models.rs:3324–3381` — the template for the board's draft
   halves.
10. **The strip arms from the board context menu.**
    `crates/taskboard-ui-slint/src/menu.rs:668` (`ActionId::BoardColorEdit`
    row) → `src/router.rs:2222` (`UiEffect::BoardColorEdit`). The menu
    closes on invoke, so the strip never stacks on the menu host.
11. **The journeys tree has no band-24 members** (decade-band sampling
    per the #1250 convention; verified again 2026-12-04 — bands 1–15,
    17–19, 21–23, 27–43, 50–54, 57, 59–65, 71–72, 81–84 are taken) —
    the UX plan claims band 24 for
    `tests/journeys/m3b_board_colour_entry_journeys.rs`.

**UNVERIFIED (Stage 2 pins first, TDD step 1):**

- U-1: the exact slint layout behavior of the generalised assembly in
  `both` posture inside the strip's host (the strip today pins an
  explicit 24px-ish height law — `app-window.slint:1711` — which chunk
  2 REPLACES with the assembly's preferred height; the SV area's
  space-8 + hue bar's space-5 + the grid + the entry row must fit the
  board-bar anchor's viewport floor without severing; a
  `colour_picker_assembly_probe.slint` probe variant settles it).
- U-2: whether the board goldens change from the mount (the strip is
  transient — no committed golden holds it open — but the board-bar
  probe pixels could differ if the strip's closed-state geometry
  moves; expected: none).
- U-4 (new, chunk 1): whether the labels overlay's form-flip walk and
  the `watch-swatch-selected` re-seed edge survive the entry row
  moving inside the assembly (the field's text re-seed contract moves
  with the field — the labels journeys `us40_s1` pin it; the nonce
  focus hand-off gains a field stop).

## 1. Disposition

**RULED — DISPATCHABLE** (operator, 2026-12-04):

| Decision | Ruling | Authority |
|---|---|---|
| R-1 adopt free-form board colour | **DECIDED (a)** — hex + free picker, via the shared assembly, under the one-to-one constraint quoted in the header | operator, 2026-12-04 |
| R-2 sequencing | **DECIDED** — two chunks with the boundary at the shared assembly: chunk 1 = the assembly generalisation (entry row into the widget; labels re-mounts, behavior-preserving), chunk 2 = the board strip mount (delivers #1620) | operator, 2026-12-04 |
| R-3 contrast caption | **DECIDED (a)** — non-blocking low-contrast caption (the #1445 labels precedent); kept per the ruling ("remaining sub-rulings … keep the planner's recommendations") | operator, 2026-12-04 |
| R-4 hex grammar | **DECIDED (a)** — mirror the labels field verbatim (six hex digits, `Color::parse` — fact 8); kept per the ruling | operator, 2026-12-04 |
| R-5 kiosk | **DECIDED** — no board-colour entry surface (the plan's existing posture) | operator, 2026-12-04 |

The schedule-colour UX plan's standing R-3 ("no picker on the board
colour strip") is superseded by the 2026-12-04 ruling; the census diff
records it when the chunks land.

## 2. Chunks (three-stage dispatch, TDD at the lowest layer)

### Chunk 1 — the shared colour-entry assembly (the extraction/generalisation)

Behavior-preserving for labels. Deliverable: the ENTIRE colour-picking
section — free picker pair + swatch grid + hex entry field + preview
echo + low-contrast caption — is ONE component in the widget library
(`ui/widgets/colour-pickers.slint`), mounted by the labels form; zero
bespoke colour UI outside it.

1. **TDD step 1**: the no-duplication structural inventory test FIRST
   (it fails on today's tree: the entry row markup lives in
   `labels-overlay.slint`, not the widget file). The test
   (`tests/inventory/colour_assembly_structural.rs`, new, the
   `alarm_window_structural.rs` precedent) asserts:
   - `ColourPickerAssembly` is declared exactly once, in
     `ui/widgets/colour-pickers.slint`;
   - its mount sites are exactly the sanctioned consumers (after the
     two chunks: the labels overlay + the board strip host) — a new
     consumer must add an explicit row, which is how the ruling's
     "any future element … must reuse the same assembly" becomes
     test-enforced;
   - zero colour-picking markup outside `colour-pickers.slint`: no
     picker-token/HSV-gradient/swatch-grid patterns
     (`picker-hue-*`/`picker-sv-*` gradient fills, per-swatch
     `TouchArea` activation rows) in `ui/app-window.slint`,
     `ui/views/`, `ui/compositions/` (the `widget_policy_inventory.rs`
     app-window `TouchArea {` pin dropping to 0 is the sibling
     half of this law).
   Plus: the labels goldens pinned byte-identical (the generalisation
   is pixel-identical by construction — same markup, moved); the
   entry-row data halves' adapter tests re-run unchanged (the models
   arithmetic does not move).
2. **Generalise the widget**: move the entry row
   (`labels-overlay.slint:275–327`) into `ColourPickerAssembly` —
   - new data inputs: `draft-text` (mount-only initial), `draft-valid`,
     `preview-colour`, `low-contrast` (each pushed adapter-side; the
     widget holds no truth — its purity header extends to the row);
   - new callbacks: `colour-typed(string)` (the `edited` half) and
     `colour-commit-requested()` (the `accepted` funnel), beside the
     existing three gesture callbacks;
   - mount-site strings become data with labels defaults: the grid's
     accessible-label (fact 7), the field's label/placeholder/
     description, the caption's semantics stay internal (typed fact in,
     warning display out — no text assertion law respected);
   - the swatch re-seed edge (`watch-swatch-selected` → field text)
     moves with the field (U-4's pin).
3. **Re-mount the labels form**: `labels-overlay.slint`'s entry row +
   palette block collapse into ONE `ColourPickerAssembly` mount
   forwarding the data properties and the five callbacks. Pixel-identical
   target.
4. **Inventory updates** (each with its recorded cause):
   - `view_mount_inventory.rs`: the assembly's callback set grows
     (two new callbacks) — the labels mount forwards them (totality
     law); mechanical rows.
   - `widget_policy_inventory.rs`: labels-overlay's counts can only
     drop (the entry row's markup left the covered composition dir —
     the `visible:`/pattern residue moves into the exempt widget dir);
     each drop removes its exemption row in the same commit (the
     no-stale-exemptions law).
   - `focus_coverage.rs`: the entry field's focus stop now rides the
     assembly's nonce hand-off family (`focus-colour-field()` joins
     `focus-grid/focus-sv/focus-hue`); the labels mask-walk rows
     re-pin.
   - `seam_inventory.rs`: NO Rust seam delta (chunk 1 is labels-only,
     and the labels seams already exist) — assert unchanged
     (byte-identical baseline).
   - `modal_dismiss_reachability.rs`, `severing_census.rs` (the dialog
     body's preferred-height fold — the row collapses into the
     assembly; assert the census row unchanged or record the cause),
     `ui_purity_inventory.rs` (the widget receives data, emits
     gestures; no colour math in slint) — assert each.
5. **Golden impact**: labels goldens — expected ZERO changed (the
   generalisation is pixel-identical by construction). Per-golden
   cause law: any drift names its exact cause (a moved token, a
   spacing difference between the composed row and the widget row) in
   the PR body; a drift without a cause is a migration bug to fix, not
   a re-baseline.
6. **mutation-accepted.txt impact**: none expected — markup moves; the
   models arithmetic (`models.rs:3324–3381`) is untouched. Assert; a
   new survivor follows the lane law (backlog issue, never a silent
   accept, unless it is the text-producing class).
7. **Schema/wire/`StateCommand` impact: NONE** (fact 1) — no merge
   hold.
8. **Verification gates**: pre-commit hooks + flock-wrapped
   `scripts/run-quality-gates.sh cargo nextest run --workspace`
   (the coverage trio NEVER runs in-subagent — the dispatcher owns
   the full §10 suite). The ux gate is NOT green-able at chunk 1 alone
   (the P1 entry stories are chunk 2's) — the P1-slice rule binds
   chunks 1+2 jointly; chunk 1's report states the coverage ledger's
   expected MISSING set against the pre-chunk baseline (byte-identical
   baseline check).

### Chunk 2 — the board strip mount (free-form entry; delivers #1620)

1. **TDD step 1**: journey tests first, per the UX plan §8
   (`us2_s1…`, `us2_s2…`, `us3_s1…`, `us5_s1…`; `us1_s2…` re-pins on
   the mount; `us4_s1…` — the caption rides the mount as the
   assembly's own row, so its seam test lands here too, not deferred:
   the P2 slice collapses into this chunk because the widget already
   owns the caption). Plus the U-1 probe (assembly `both` posture in
   the strip's host — the height law settles) and the byte-identical
   closed-state board goldens pin (U-2).
2. UI: the strip's panel body (`app-window.slint:1698–1744`) becomes
   ONE `ColourPickerAssembly` mount in `PickMode.both` posture —
   the identical widget the labels form mounts. What differs is ONLY
   data (the ruling's law): the board's swatch roster
   (`board-color-swatches`), the armed ring (`board-color-strip-selected`),
   the projection inputs, the draft/validity/preview/low-contrast
   pushes, the board strings (accessible label etc.), and the
   callbacks (`swatch-clicked` → `board-color-picked`; `hue-picked`/
   `sat-val-picked`/`colour-typed`/`colour-commit-requested` → the new
   board seams). The hand-rolled `Rectangle`+`TouchArea` row, the
   explicit height law, and the #1416 shadow waiver retire (fact 4).
3. Adapter: the new seams beside `install_board_color_seams`
   (`on_board_color_typed`, `on_board_color_hue_picked`,
   `on_board_color_sat_val_picked`, the commit funnel through the
   existing `commit_board_color(&str)`); the draft lives in the
   adapter beside the flow (the labels form's draft shape —
   presentation state, never a `StateCommand`); the pushed halves
   (validity/preview/low-contrast via
   `presentation::label_surface_contrast_low`'s board twin) in the
   refresh fold (`models.rs` pattern, the labels push law fact 9).
4. Keyboard: the strip's host `walk-stops` grows by the entry row's
   stops (the assembly's nonce hand-offs); the field's modal grammar
   (Return commits, Escape disarms) is the §2.7-compliant keyboard
   path; no new `ActionId`.
5. **Inventory updates**: `widget_policy_inventory.rs` (the
   app-window `TouchArea {` pin 1 → 0 — the waiver note retires with
   the last site, recorded cause), `seam_inventory.rs` (+3 seam rows),
   `view_mount_inventory.rs` (the strip's mount rows re-name the body
   to the assembly; the new callbacks forwarded at the board site),
   `focus_coverage.rs` (the entry row's focusable rows under the
   assembly's roving model), `modal_dismiss_reachability.rs` (the
   strip is an anchored overlay, not a modal — unchanged, assert it),
   `severing_census.rs` (the strip's height law change — U-1 decides;
   the census row records the new preferred-height law),
   `ui_purity_inventory.rs` (no UI-side logic — the draft/validity
   arithmetic lives adapter-side; assert unchanged).
6. **Golden impact**: the transient strip holds no golden; zero
   re-baselines expected (U-2 pins the closed-state probes
   byte-identical). Any drift names its per-golden cause; a drift
   without a cause is a mount bug. The light-palette contrast chunk
   (M3b-2) may re-baseline light goldens independently — do NOT stack
   those PNG changes here (separate PRs, the round map's law).
7. **mutation-accepted.txt impact**: the draft/validity arithmetic is
   pure and test-covered — no accepted survivors expected; the
   standard new-survivor law applies.
8. **Schema/wire/`StateCommand` impact: NONE** (facts 1–2; the UX
   plan §7) — no merge hold.
9. **Verification gates**: as chunk 1 plus
   `scripts/ux-coverage.sh .artifacts/plans/2026-12-04-m3b-board-colour-entry-ux-plan.md --gate`
   exiting 0 (every P1 story's §6 row resolves once stage 2 lands the
   band-24 journeys); the walkthrough protocol is stage 3's mandate
   (the labels form is the consistency anchor).

### The no-duplication acceptance test (chunks 1+2 jointly)

`tests/inventory/colour_assembly_structural.rs` (lands failing-first
in chunk 1, its consumer set completes in chunk 2) is the acceptance
test proving the ruling's law: the board strip and the label picker
mount THE SAME component (`ColourPickerAssembly`, declared once in the
widget file), with zero bespoke colour UI outside it — no swatch grid,
HSV surface, hex field, preview swatch, or caption markup anywhere
else in `ui/`, and the widget-policy `TouchArea` pin at 0 in
`app-window.slint`. If a future element grows a colour picker, this
test fails until that element mounts the assembly and is added to the
sanctioned-consumer rows — the "changes for free" property is
structural, not aspirational.

## 3. Non-goals (boundaries stage 2 does not re-derive)

- No blocking contrast floor (R-3(c) was rejected at planning; the
  ruled outcome is (a), the non-blocking caption — inherited from the
  assembly).
- No `#rrggbb`/three-digit shorthand (R-4(b) not taken — the ruled
  grammar is the labels grammar, `Color::parse`, fact 8).
- No kiosk surface (R-5).
- No board-bar visual re-style beyond the assembly mount: the strip's
  sizing is now the assembly's preferred-height law inside the host —
  the #1620 scope note's "mode recorded at stage 1" is answered by the
  ruling: `both`.
- `PickMode::grid-only`/`free-only` keep zero consumers after chunk 2;
  they stay (library postures, the header documents the consumer set)
  — removal is a widget-library decision outside this plan.

## 4. Risks

- **The generalisation's blast radius (chunk 1)**: the labels overlay
  is the consistency anchor AND the migration's first consumer — the
  form-flip walk, the swatch re-seed edge, and the entry-row pixel law
  all move (U-4). Mitigation: the labels journeys re-run unchanged as
  the behavior pin; the goldens' byte-identical baseline is the pixel
  pin; any drift is a migration bug.
- **The assembly's `both` posture in the strip's host (U-1)**: the
  labels dialog is `body-preferred-width: Theme.menu-max-width`; the
  strip host is narrower. The narrow-regime compression is designed
  (design report §3.7) but U-1 pins it for THIS host; the probe
  variant settles before the mount lands.
- **The draft's lifetime vs the flow**: the labels draft dies with the
  form; the strip's draft must die with the flow (the settle law's
  "no stale draft resurrection") — the adapter-owned mirror's
  self-heal pattern (`editor_scope_arm`'s doc, sync.rs:583–589) is
  the house template.
- **Golden churn coupling with M3b-2**: chunk 2's expected-zero
  golden delta must not stack with M3b-2's light-golden re-baselines
  in one PR — separate branches/PRs (the round map).
