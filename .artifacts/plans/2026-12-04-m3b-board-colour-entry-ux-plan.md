# M3b Board Colour Entry UX Journey Plan — free-form colour on the board colour strip (#1446)

- **Date**: 2026-12-04
- **Kind**: UX journey plan — user stories, journeys, flows, wiring
  contract for free-form board colour entry (typed hex + the shared
  picker assembly on the board colour strip). No implementation
  decisions beyond the command contract.
- **Origin**: backlog issue #1446 (the home `schedule-colour` UX plan
  R-3 named for this extension:
  `.artifacts/plans/2026-11-25-sound-today-colour-journeys-schedule-colour-ux-plan.md`
  §Rulings R-3); the labels-palette design round's shared widget
  (`.artifacts/reports/2026-11-28-labels-palette-design-report.md`
  §3.7); the M3b design round (round map in the sibling implementation
  plan).
- **Status**: DRAFT — carries the operator rulings R-1…R-4 below; the
  dispatch plan may chunk from it only after acceptance.
- **Surfaces touched**: `ui/app-window.slint` (`board-color-host`
  mount), `ui/widgets/colour-pickers.slint` (`ColourPickerAssembly`,
  the shared widget), `ui/widgets/tipped-field.slint` (the hex field),
  board-bar composition (the armed strip's host surface).
- **Platform scope**: desktop (the board colour strip exists on the
  desktop board bar only today; no kiosk colour surface — matrix
  ruling R-5).

## 1. Scope & goals

What the user can do that they couldn't: give a board any colour —
type six hex digits, or pick one on the shared SV/hue picker — instead
of choosing only among the five derived-palette swatches on the board
colour strip. The strip becomes the labels form's colour section's
twin: one shared `ColourPickerAssembly` consumer, the same six-hex
grammar, the same draft-validity/preview halves.

Non-goals (each with a home):

- **No new colour engine.** `SetBoardColor { board, color }` already
  accepts any lenient `Color`; the command contract gains nothing
  (§7 has no `StateCommand` rows). The delta is the entry surface and
  its validation wiring.
- **No runtime contrast gate beyond the ruled warning** (R-3): a
  blocking contrast floor on user-picked board colours is not planned;
  if the operator wants it, that is a fresh UX plan, not this one.
- **No board-bar strip re-styling** beyond the assembly's mount:
  strip sizing stays the mount-site decision #1620 already owns.
- **No kiosk colour surface** (R-5): kiosk boards render read-only;
  colour editing stays desktop-only.
- **No per-swatch keyboard re-design**: the assembly's roving-cursor
  keyboard model (design report §3.7) lands with the #1620 migration
  this plan rides; this plan adds no new keyboard grammar of its own
  beyond the field's modal grammar (Return commits, Escape arms
  Normal/leaves — the vi ladder plan governs the editor, not this
  field).

**Ruling supersession (census-visible).** The `schedule-colour` UX
plan's R-3 ("No picker on the board colour strip — swatch-only
stays") is the standing ruling this plan formally overturns; per
`docs/ux_planning.org` §2.4 the overturn is recorded here at UX-plan
level and lands as a census diff when accepted. If the operator rules
R-1(c) (keep swatch-only), #1446 closes and this plan is rejected —
that is the honest outcome the triage asked for ("no requested need").

## 2. Capability × surface matrix

| Capability | Board | TaskDetail | Today | Review | Settings | Capture | CLI |
|---|---|---|---|---|---|---|---|
| board.color.pick-swatch | C (US-1, desktop) | — | — | — | — | — | — |
| board.color.type-hex | C (US-2, desktop) | — | — | — | — | — | — |
| board.color.pick-free | C (US-3, desktop) | — | — | — | — | — | — |
| board.color.see-warning | D (US-4, desktop) | — | — | — | — | — | — |
| board.color.cancel | E (US-1/S4, desktop) | — | — | — | — | — | — |

**Rulings** (every deliberate absence):

| ID | Ruling | Reason | Home |
|---|---|---|---|
| R-1 | Adopt free-form board colour (hex + free picker) — or not | The standing R-3 kept the strip swatch-only over the derived palette ("no requested need"); only the operator can overturn a census ruling. Option (a) hex + free picker (recommended — full labels parity, one shared assembly consumer more); option (b) hex only (assembly stays `grid-only` per #1620, a `TippedField` joins the strip); option (c) keep swatch-only → close #1446, reject this plan | this plan §1 |
| R-2 | Sequencing vs #1620 (the assembly migration lands first) | The #1446 triage binds this item to "ride or follow" the migration. Option (a) follow — one chunk lands the #1620 mirror (behavior-preserving, retires the last hand-rolled swatch `TouchArea`), a second chunk adds entry on top (recommended: independently reviewable, each green alone); option (b) ride — one chunk does both (bigger diff, one review) | sibling implementation plan §Stages |
| R-3 | Contrast handling for a user-picked board colour | Option (a) non-blocking warning caption beside the preview when the typed fill contrasts < 3:1 against the surface it renders on (the #1445 labels precedent, operator ruling 2026-12-02 — recommended, parity); option (b) no warning (free-form, honest); option (c) blocking floor (commit refused — hostile to free-form, not recommended) | this plan US-4 |
| R-4 | Typed-hex validation law | Option (a) mirror the labels field verbatim: six hex digits, no leading `#`, `Color::parse` validity, invalid draft = preview transparent + commit seam inert (recommended — one grammar across both consumers); option (b) additionally accept `#rrggbb` and three-digit shorthand (a second normalization law to test and document) | this plan US-2 |
| R-5 | Kiosk: no board-colour entry surface | Kiosk renders read-only; the strip is a desktop board-bar affordance; a kiosk editing surface would be a new capability this round does not design | docs/ux-surface-census.org (this slice, when accepted) |

## 3. User stories

### US-1 — Swap a board among the palette swatches through the shared assembly

- **Story**: As a desktop user I want the board colour strip to present
  the shared swatch grid so that recolouring a board works exactly like
  picking a label colour.
- **Platforms**: desktop
- **Entry points**: board context menu → "Change colour" row
  (`ActionId::BoardColorEdit`, `ui/menu.rs` board group); the strip's
  host mounts on `board-color-host` (`ui/app-window.slint`, the
  `board-color-strip-open` arm).
- **Priority**: P1 (this story is the #1620 migration's journey face;
  it must land in the first slice even under R-2(a), where it is the
  whole first chunk).
- **Acceptance**:
  - AC-1: Given a board with an armed colour flow, When a swatch is
    clicked, Then the exact `StateCommand::SetBoardColor { board,
    color: swatch-hex }` dispatches and the strip closes — verified by
    journey test (the existing seam's law, re-pinned on the assembly
    mount).

### US-2 — Type a hex colour onto a board

- **Story**: As a desktop user I want to type six hex digits on the
  board colour strip so that a board can carry an exact brand colour
  the palette doesn't offer.
- **Platforms**: desktop
- **Entry points**: the strip's hex field (`TippedField`, mounted by
  the strip when R-1(a)/(b) lands); keyboard: focus walks to the field
  (the strip's walk-stops grow by one — the host's `walk-stops` row).
- **Priority**: P1 (under R-1(b): P1 without US-3).
- **Acceptance**:
  - AC-1: Given the strip armed with a valid draft, When the commit
    affordance fires (Return in the field), Then the exact
    `StateCommand::SetBoardColor { board, color: draft }` dispatches
    and the strip closes — verified by journey test.
  - AC-2: Given an invalid draft (`Color::parse` fails), When Return
    fires, Then nothing dispatches and the strip stays armed —
    verified by journey test (typed outcome: no command on the
    channel, flow unchanged).

### US-3 — Pick a free colour on the shared picker

- **Story**: As a desktop user I want to drag the SV area and hue bar
  on the board strip so that I can explore colours visually instead of
  typing hex.
- **Platforms**: desktop
- **Entry points**: the strip's picker pair (the assembly's
  `free-only`/`both` half per R-1(a)); drags/nudges re-mint the draft
  (the labels projection: the draft string is the single truth, the
  picker is a projection of the last valid draft).
- **Priority**: P1 under R-1(a); not shipped under R-1(b).
- **Acceptance**:
  - AC-1: Given the strip armed, When a picker nudge re-mints the
    draft, Then the hex field's text and the preview echo update and
    no command dispatches until the commit affordance — verified by
    journey test (dispatch-timing assertion).

### US-4 — See the contrast warning on a low-contrast pick

- **Story**: When I pick or type a board colour whose fill would sit
  under 3:1 against the surface it renders on, I want a non-blocking
  caption beside the preview so that I can choose an informed colour
  without being refused.
- **Platforms**: desktop
- **Entry points**: the strip's caption row (the labels form's
  low-contrast caption twin).
- **Priority**: P2 — ships only under R-3(a); P2 defers it one slice
  behind US-1/2/3 with its home this plan.
- **Acceptance**:
  - AC-1: Given a draft whose contrast computes < 3:1, When the draft
    mints, Then the caption fact pushes true (typed outcome: the
    adapter's fact, never caption text) — verified by seam test on the
    push.

### US-5 — Leave the strip without changing anything

- **Story**: As a desktop user I want Escape or an outside click to
  close the strip with nothing dispatched so that exploring colours
  never commits by accident.
- **Platforms**: desktop
- **Entry points**: Escape (the flow's dismiss funnel); the host's
  dismissal underlay (outside click / right-click).
- **Priority**: P1 (the escape path is part of every slice — the P1
  slice rule).
- **Acceptance**:
  - AC-1: Given the strip armed with a half-typed draft, When Escape
    fires, Then the flow ends (`cancel_board_color`) with zero
    commands dispatched — verified by journey test (the existing
    settle law, re-pinned on the new surface).

## 4. Journey specs

### US-1 — swatch pick through the shared assembly

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-1/S1 | Board context menu, "Change colour" row | click row (or `board.color-edit` keybinding) | `ActionId::BoardColorEdit` → `UiEffect::BoardColorEdit` | `Flow::BoardColorPick { board }` arms; `board-color-host` mounts the strip | Menu closes first (the invoke funnel); a dead board row is inert |
| US-1/S2 | Strip, shared swatch grid (assembly `grid-only`/`both`) | click a swatch cell | `board-color-picked(index)` seam → `commit_board_color(hex)` | exact `StateCommand::SetBoardColor` dispatches; flow ends; strip unmounts | A stale index (palette moved between push and click) is absorbed silently — the seam's existing guard |
| US-1/S3 | Board bar | read the recoloured board segment | — display only | the board's colour echo updates on the next refresh fold | Re-opening the strip re-arms over the live colour (the ring index) |
| US-1/S4 | Strip underlay | outside click / right-click | `board-color-strip-dismissed` seam → `cancel_board_color()` | nothing dispatches; flow ends; strip unmounts | Re-arm is free (the menu row again) |

### US-2 — typed hex

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-2/S1 | Strip, hex `TippedField` | focus and type six hex digits | `board-color-typed(text)` seam (new, §6 W-2) → draft write | validity fact + preview echo push on each mint; nothing dispatches | Invalid text: preview goes transparent, commit seam inert (AC-2) |
| US-2/S2 | Strip, the field | press Return | the field's `accepted` funnel → `commit_board_color(draft)` | exact `StateCommand::SetBoardColor { board, color: draft }`; strip closes | Invalid draft: seam refuses, flow stays armed (US-5 exits) |
| US-2/S3 | Board bar | read the recoloured board | — display only | colour echo updates | US-1/S4's disarm path |

### US-3 — free picker

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-3/S1 | Strip, hue bar / SV area | drag or keyboard-nudge | `hue-picked(h)` / `sat-val-picked(s, v)` seams → draft re-mint | the hex field's text updates to the re-minted draft; nothing dispatches | The projection reads the last VALID draft — an invalid typed draft is never clobbered (the labels D-3 law) |
| US-3/S2 | Strip, the field | Return (commit the picked colour) | as US-2/S2 | exact `SetBoardColor`; strip closes | as US-2/S2 |

### US-4 — contrast warning

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-4/S1 | Strip, preview + caption row | type/pick a low-contrast draft | — display only | the low-contrast fact pushes true; caption shows beside the preview | Warning is non-blocking: commit still allowed (R-3a semantics) |

### US-5 — disarm

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-5/S1 | Strip armed, any draft state | press Escape | the flow's dismiss funnel (`keyscope::habit_pause_dismisses`-family doorway arm the strip already rides) | `cancel_board_color()`; nothing dispatches; strip unmounts | This step IS the escape path (the journey's own extension row) |

## 5. Interaction flows

```mermaid
flowchart TD
    MenuRow[Board context menu: Change colour] -->|BoardColorEdit| Armed[Flow::BoardColorPick armed / strip mounts]
    Armed -->|swatch click| Commit[SetBoardColor dispatches / flow ends]
    Armed -->|typed hex + Return| Commit
    Armed -->|picker nudge| DraftMint[draft re-mints / no dispatch]
    DraftMint -->|Return| Commit
    Armed -->|Escape / outside click| Cancel[cancel_board_color / nothing dispatches]
    Invalid[invalid draft] -->|Return| Armed
```

State machine (the strip is the `BoardColorPick` flow's surface; the
flow machinery is existing — the delta is the draft surface inside the
panel):

```mermaid
stateDiagram-v2
    [*] --> Armed : BoardColorEdit (menu row)
    Armed --> Armed : draft mints (typed / picked) — nothing dispatches
    Armed --> Committing : Return with valid draft
    Armed --> Armed : Return with invalid draft (refused)
    Committing --> [*] : SetBoardColor dispatched, flow ends
    Armed --> [*] : Escape / outside click (cancel_board_color)
```

## 6. Wiring inventory

| ID | Surface file | Widget | Callback | Adapter seam | ActionId | Commands | Row addressing | Journey steps | Test |
|---|---|---|---|---|---|---|---|---|---|
| W-1 | ui/app-window.slint | `ColourPickerAssembly` (inside `board-color-host`) | swatch-clicked | `install_board_color_seams` (existing `on_board_color_picked`, re-pointed from the hand strip) | — | StateCommand::SetBoardColor | the armed board rides `Flow::BoardColorPick { board }` (no list row) | US-1/S1, US-1/S2, US-1/S3 | tests/journeys/m3b_board_colour_entry_journeys.rs::us1_s1_menu_row_arms_the_board_colour_strip; tests/journeys/m3b_board_colour_entry_journeys.rs::us1_s2_swatch_click_dispatches_exact_set_board_color; tests/journeys/m3b_board_colour_entry_journeys.rs::us1_s3_board_bar_echoes_the_recolour |
| W-2 | ui/app-window.slint | `TippedField` (hex) in the strip | board-color-typed | new `on_board_color_typed` arm beside `install_board_color_seams` | — | — draft write only (the commit is W-3) | the armed board rides the flow | US-2/S1 | tests/journeys/m3b_board_colour_entry_journeys.rs::us2_s1_typed_draft_pushes_validity_and_preview |
| W-3 | ui/app-window.slint | `TippedField` accepted funnel | accepted | `commit_board_color(draft)` through the existing `on_board_color_picked` funnel's commit half (the seam grows a text arm) | — | StateCommand::SetBoardColor | the armed board rides the flow | US-2/S2, US-2/S3, US-3/S2 | tests/journeys/m3b_board_colour_entry_journeys.rs::us2_s2_return_with_valid_draft_dispatches_exact_command; tests/journeys/m3b_board_colour_entry_journeys.rs::us2_s3_board_bar_echoes_the_typed_recolour; tests/journeys/m3b_board_colour_entry_journeys.rs::us3_s2_return_commits_the_picked_colour |
| W-4 | ui/widgets/colour-pickers.slint | assembly picker pair (hue bar) | hue-picked | new `on_board_color_hue_picked` (the labels projection arm re-pointed at the board draft) | — | — draft re-mint only (nothing dispatches) | the armed board rides the flow | US-3/S1 | tests/journeys/m3b_board_colour_entry_journeys.rs::us3_s1_picker_nudge_remints_draft_without_dispatch |
| W-5 | ui/widgets/colour-pickers.slint | assembly picker pair (SV area) | sat-val-picked | new `on_board_color_sat_val_picked` (twin of W-4) | — | — draft re-mint only (nothing dispatches) | the armed board rides the flow | US-3/S1 | tests/journeys/m3b_board_colour_entry_journeys.rs::us3_s1_picker_nudge_remints_draft_without_dispatch |
| W-6 | ui/app-window.slint | strip caption row | — display only (a pushed fact, no callback) | `refresh.rs` push: `board-color-low-contrast` fact (new, only under R-3a) | — | — display only | n/a | US-4/S1 | tests/journeys/m3b_board_colour_entry_journeys.rs::us4_s1_low_contrast_draft_pushes_warning_fact |
| W-7 | ui/app-window.slint | strip underlay + Escape funnel | board-color-strip-dismissed | `install_board_color_seams` (existing) | — | — cancel (no command dispatched) | n/a | US-5/S1, US-1/S4 | tests/journeys/m3b_board_colour_entry_journeys.rs::us5_s1_escape_disarms_with_zero_commands; tests/journeys/m3b_board_colour_entry_journeys.rs::us1_s4_outside_click_cancels_with_nothing_dispatched |

W-1's reason for `—` in ActionId: the swatch click is the grid cell's
own gesture (the assembly's roving-cursor model covers its keyboard
half — the keyboard path exists through the assembly's walk, not a new
`ActionId`). W-2…W-5 likewise carry no new `ActionId`: the field's
modal grammar (Return/Escape) and the assembly's gestures are the
keyboard contract, per §2.7's modal-grammar clause.

## 7. Command-contract delta

| Kind | Name | Payload sketch | Journeys |
|---|---|---|---|
| — | — | No new or changed `StateCommand` / `UiRequest` / `ActionId`. `SetBoardColor { board, color }` already accepts the free-form value (messages.rs:240–245, "lenient domain value; boundary layers validate"); the flow's `commit_board_color(&str)` already carries a hex string verbatim. The delta is UI-side only: three new slint callbacks (W-2, W-4/W-5) and one new pushed fact (W-6, R-3a only). | US-1…US-5 |

## 8. Verification plan

- **Journey tests** (step-ID-named, per-plan file
  `tests/journeys/m3b_board_colour_entry_journeys.rs`, decade band 24 —
  sampled unused per the #1250 convention):
  `us1_s1_menu_row_arms_the_board_colour_strip`,
  `us1_s2_swatch_click_dispatches_exact_set_board_color`,
  `us1_s3_board_bar_echoes_the_recolour`,
  `us1_s4_outside_click_cancels_with_nothing_dispatched`,
  `us2_s1_typed_draft_pushes_validity_and_preview`,
  `us2_s2_return_with_valid_draft_dispatches_exact_command`,
  `us2_s3_board_bar_echoes_the_typed_recolour`,
  `us3_s1_picker_nudge_remints_draft_without_dispatch`,
  `us3_s2_return_commits_the_picked_colour`,
  `us4_s1_low_contrast_draft_pushes_warning_fact`,
  `us5_s1_escape_disarms_with_zero_commands`.
- **Seam tests**: the exact `SetBoardColor` payload on the mpsc
  receiver for US-1/S2 and US-2/S2 (the T26 forwarder-boundary
  pattern); the stale-index absorption guard; the invalid-draft
  refusal.
- **Fold/presentation tests**: the strip's pushed halves
  (`board-color-strip-open` over the armed-selected board; the ring
  index's lenient echo) — `view_state`/`models` unit tests, typed
  outcomes only.
- **Kiosk gates**: the strip never mounts on kiosk (R-5) — the
  existing mount-condition structure asserts it implicitly; the
  walkthrough records it.
- **Golden impact**: the board goldens change ONLY if the strip is
  open in a committed golden (it is not — the strip is transient);
  the #1620 migration half is pixel-identical by design (the
  assembly's grid-only posture reproduces the strip's grid); any
  pixel drift is a migration bug, not a re-baseline. Name the
  per-golden cause in the implementation plan's golden table.
- **Manual**: the picker's drag feel and the caption's wording —
  the walkthrough protocol judges both at stage 3 (labels form is
  the consistency anchor).

## 9. Definition of done

- [ ] `scripts/ux-coverage.sh <this file> --gate` exits 0
- [ ] Every P1 story's journey completes end-to-end including escapes
  (US-1…US-3, US-5 under the ruled R-1 shape; US-4 only under R-3a)
- [ ] Walkthrough protocol executed at stage 3; findings resolved or
  homed
- [ ] All matrix absences carry rulings; the census diff records the
  R-3 supersession (or the R-1(c) closure)
- [ ] Non-goals filed as backlog issues (none needed beyond the
  ruling homes above unless stage 2 finds drift)
