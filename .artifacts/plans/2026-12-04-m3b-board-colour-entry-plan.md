# M3b Board Colour Entry — Stage 1 Plan (#1446, chunk M3b-3a/3b)

- **Date**: 2026-12-04
- **Kind**: Stage 1 implementation plan (planning only; Stage 2
  implements under the three-stage dispatch protocol)
- **Issue**: `#1446` (free-form board colour entry — picker/HEX on the
  board colour strip); prerequisite `#1620` (mirror
  `ColourPickerAssembly` onto the board colour picker)
- **Branch**: `feat/ui-m3b-board-colour-entry` (two stacked slices per
  the ruled sequencing, §Stages)
- **Worktree**: `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-feat-ui-m3b-board-colour-entry`
- **Base**: `origin/main` @ `d4ef403c`
- **UX journey plan**: `.artifacts/plans/2026-12-04-m3b-board-colour-entry-ux-plan.md`
  (DRAFT — this chunk is **gated on the operator accepting it**,
  rulings R-1…R-4; dispatch waits for the acceptance, unlike M3b-1's
  stage A and M3b-2)
- **Round map**: M3b design round, chunk **M3b-3** (user-visible
  verbs), slices 3a (#1620 migration) + 3b (free-form entry). Siblings:
  M3b-1 (overlay stacking + menu key scope, #1254/#870), M3b-2
  (light-palette contrast, #1674).
- **Operator standing direction honored**: no new bespoke surface —
  the strip's body becomes the shared `ColourPickerAssembly`
  (`grid-only` → `both`) plus the labels form's `TippedField` hex
  pattern; zero new colour widgets.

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
   `crates/taskboard-ui-slint/ui/app-window.slint:1698–1751`
   (`board-color-host := AnchoredOverlayHost` with the inline swatch
   `Rectangle` + per-swatch `TouchArea` row);
   `crates/taskboard-ui-slint/tests/inventory/widget_policy_inventory.rs:46`
   and `:95` pin the count at 1 with exactly this waiver-shaped note —
   the #1620 migration drives it to 0 and the pin moves with it.
5. **The shared assembly exists with the board posture planned in.**
   `crates/taskboard-ui-slint/ui/widgets/colour-pickers.slint:31–36`
   (`PickMode { grid-only, free-only, both }` — the header comment
   names the board strip as the `grid-only` consumer (#1620)),
   `:55+` (`ColourPickerAssembly`: `swatches`, `swatch-selected`,
   `hue/sat/val/hue-colour` projection inputs, `swatch-clicked` /
   `hue-picked` / `sat-val-picked` seams).
6. **The labels form is the hex-entry precedent.**
   `crates/taskboard-ui-slint/ui/compositions/labels-overlay.slint:279–308`
   (the `TippedField` with placeholder "Colour (six hex digits)",
   `colour-edited(text)` seam, mount-only `form-colour` read);
   `crates/taskboard-ui-slint/src/models.rs:3324–3381` (the pushed
   halves: draft string, `Color::parse` validity, low-contrast fact
   via `presentation::label_surface_contrast_low`, preview echo via
   `swatch_hex`, the `hex_to_hsv` projection with the no-clobber
   law).
7. **The strip's mount condition and models push exist.**
   `crates/taskboard-ui-slint/src/models.rs:2346–2365`
   (`set_board_color_strip_open` over the armed-selected board;
   `board-color-swatches`; `board-color-strip-selected` lenient ring).
8. **The strip arms from the board context menu.**
   `crates/taskboard-ui-slint/src/menu.rs:668` (`ActionId::BoardColorEdit`
   row) → `src/router.rs:2222` (`UiEffect::BoardColorEdit`). The menu
   closes on invoke, so the strip never stacks on the menu host.
9. **The journeys tree has no band-24 members** (decade-band sampling
   per the #1250 convention; bands 1–15, 17–19, 21–23, 27–43,
   50–54, 57, 59–65, 71–72, 81–84 are taken) — the UX plan claims
   band 24 for `tests/journeys/m3b_board_colour_entry_journeys.rs`.

**UNVERIFIED (Stage 2 pins first, TDD step 1):**

- U-1: the exact slint layout behavior of `ColourPickerAssembly` in
  `grid-only` posture inside the strip's explicit-size host panel
  (the strip pins an explicit height law — `app-window.slint:1725–1735`
  — the assembly's ≥2/3 and 32px-target laws must reproduce the
  24px-ish strip or the host's height law grows; a
  `colour_picker_assembly_probe.slint` probe variant settles it).
- U-2: whether the board goldens change at 1.0 scale from the
  migration (the strip is transient — no committed golden holds it
  open — but the board-bar probe pixels could differ if the strip's
  closed-state geometry moves; expected: none).
- U-3: `Color::parse`'s exact accepted grammar (six hex digits? `#`?)
  — read `crates/taskboard-domain/src/` `Color` before writing the
  field's validation law (R-4's option (a) mirrors whatever parse
  does).

## 1. Disposition

**NEEDS AN OPERATOR RULING** — user-visible new verb (free-form
colour entry), so the UX journey plan above must be accepted before
this chunk dispatches (AGENTS.md §7; docs/ux_planning.org §1
mandatory mode). The ruling questions are the UX plan's R-1…R-5;
the implementation follows the ruled shape.

## 2. Stages (three-stage dispatch, TDD at the lowest layer)

### Slice 3a — the #1620 assembly mirror (dispatchable the moment the
UX plan is accepted under ANY R-1 outcome — it is behavior-preserving)

1. **TDD step 1 (pin U-1/U-2 first)**: extend
   `colour_picker_assembly_probe.slint` with the strip's geometry
   (explicit host height law) and run the existing G-4 probe laws;
   pin the byte-identical board goldens.
2. Replace the strip's inline swatch `Rectangle`+`TouchArea` body
   (`app-window.slint:1725–1750`) with `ColourPickerAssembly {
   mode: PickMode.grid-only; swatches: …; swatch-selected: …;
   swatch-clicked(index) => root.board-color-picked(index); }`.
   The seams (board.rs:158–186), the flow, the models pushes are
   untouched — the W-1 row re-points.
3. **Inventory updates** (each with its recorded cause):
   - `widget_policy_inventory.rs:46/:95`: the `TouchArea {` pin 1 → 0
     (the waiver note retires with the last site).
   - `view_mount_inventory.rs`: the strip's mount row re-names the
     body widget (mechanical).
   - `focus_coverage.rs`: the strip's walk stops ride the assembly's
     roving-cursor model — re-run `menu_has_no_pointer_only_controls`'s
     strip sibling if one exists; add the assembly's keyboard
     activation to the covered set (the labels overlay's precedent
     rows are the template).
   - `seam_inventory.rs`, `modal_dismiss_reachability.rs`,
     `severing_census.rs`, `ui_purity_inventory.rs`: no-op expected —
     no seam rename, no modal change, no layout severing, no purity
     delta; Stage 2 asserts each unchanged (the byte-identical
     baseline check).
4. **Golden impact**: expected zero changed goldens (U-2). Any drift
   is a migration bug to fix, not a re-baseline; if a drift proves
   intentional (the assembly's shadow/border tokens differ), the
   re-baseline names the cause per golden in the PR body and the
   stage-3 walkthrough judges it.
5. **mutation-accepted.txt impact**: none expected — no surviving
   mutant covers the strip's body (the seams' bodies are unchanged).
   Stage 2's mutants shard confirms; a NEW survivor gets a backlog
   issue, never an accepted entry, unless it is the text-producing
   class (then the entry lands with the reason + reference).
6. **Schema/wire/`StateCommand` impact: NONE** (fact §0.1) — no merge
   hold.
7. **Verification gates**: pre-commit hooks + flock-wrapped
   `scripts/run-quality-gates.sh cargo nextest run --workspace`
   (the coverage trio NEVER runs in-subagent — the dispatcher owns
   the full §10 suite); `scripts/ux-coverage.sh <ux plan> --gate`
   is NOT green-able at 3a alone (the P1 entry stories are 3b) —
   the P1-slice rule binds 3a+3b jointly; 3a's report states the
   coverage ledger's expected MISSING set.

### Slice 3b — free-form entry (the ruled shape)

1. **TDD step 1**: journey tests first, per the UX plan §8
   (`us2_s1…`, `us2_s2…`, `us3_s1…`, `us5_s1…`; `us1_s2…` re-pins on
   the new mount; `us4_s1…` only under R-3(a)).
2. UI: grow the strip's assembly to the ruled `PickMode` (R-1(a) →
   `both`, R-1(b) → `grid-only` + a `TippedField`), add the hex field
   (the labels `TippedField` pattern verbatim: mount-only draft read,
   `board-color-typed(string)` callback), the preview echo, the
   caption row (R-3(a) only).
3. Adapter: the new seams beside `install_board_color_seams`
   (`on_board_color_typed`, the picker projection pair under R-1(a));
   the draft lives in the adapter beside the flow (the labels form's
   draft shape — presentation state, never a `StateCommand`); the
   pushed halves (validity/preview/low-contrast) in the refresh fold
   (models.rs pattern).
4. Keyboard: the strip's host `walk-stops` grows by the field's stop;
   the field's modal grammar (Return commits, Escape disarms) is the
   §2.7-compliant keyboard path; no new `ActionId`.
5. **Inventory updates**: `seam_inventory.rs` (+3 seam rows),
   `widget_policy_inventory.rs` (no new `TouchArea` — the field and
   assembly carry none), `view_mount_inventory.rs` (the strip's body
   rows), `focus_coverage.rs` (the field's focusable row);
   `modal_dismiss_reachability.rs` (the strip is an anchored overlay,
   not a modal — unchanged, assert it);
   `severing_census.rs` (the strip's height law change — if the
   assembly's preferred height severs the host panel, the census row
   records it; U-1 decides);
   `ui_purity_inventory.rs` (no UI-side logic — the draft/validity
   arithmetic lives adapter-side; the purity gate asserts it).
6. **Golden impact**: the transient strip holds no golden; zero
   re-baselines expected. The light-palette contrast chunk (M3b-2)
   may re-baseline the light goldens independently — do NOT stack
   those PNG changes here.
7. **mutation-accepted.txt impact**: the draft/validity arithmetic is
   pure and test-covered — no accepted survivors expected; the
   standard new-survivor law applies.
8. **Schema/wire/`StateCommand` impact: NONE** (§7 of the UX plan) —
   no merge hold.
9. **Verification gates**: as slice 3a plus
   `scripts/ux-coverage.sh .artifacts/plans/2026-12-04-m3b-board-colour-entry-ux-plan.md --gate`
   exiting 0 (every P1 story's §6 row resolves); the walkthrough
   protocol is stage 3's mandate.

## 3. Non-goals (boundaries stage 2 does not re-derive)

- No blocking contrast floor (R-3(c) rejected in the plan's
  recommendation; if ruled otherwise, this plan is amended, not
  improvised).
- No `#rrggbb`/three-digit shorthand unless R-4(b) is ruled (then the
  normalization law gains tests + a doc line).
- No kiosk surface (R-5).
- No board-bar visual re-style beyond the assembly mount (#1620's
  own scope note).

## 4. Risks

- **R-1(c) outcome** (keep swatch-only): #1446 closes, 3b never
  dispatches, 3a may still ride #1620 independently (it is that
  issue's own scope) — the chunk's plan survives as #1620's
  implementation plan with the entry slices struck.
- The assembly's `both` posture in the strip's narrow host (the
  labels dialog is `body-preferred-width: Theme.menu-max-width` — the
  strip is narrower; the narrow-regime compression is designed
  (design report §3.7) but U-1 pins it for THIS host).
- The draft's lifetime vs the flow: the labels draft dies with the
  form; the strip's draft must die with the flow (the settle law's
  "no stale draft resurrection") — the adapter-owned mirror's
  self-heal pattern (`editor_scope_arm`'s doc, sync.rs:583–589) is
  the house template.
