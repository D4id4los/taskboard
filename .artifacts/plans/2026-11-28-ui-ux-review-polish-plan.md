# UI review polish (round 1) — Chunk Plan & Agent Prompts

- **Date**: 2026-11-28
- **Kind**: chunk plan — the nine p3 UI / accessibility findings of the
  UI/UX design review (`.artifacts/reports/2026-11-25-ui-ux-design-report.md`,
  findings F-2/F-3/F-8/F-9 plus five carried backlog items), dispatched as
  ONE chunk (branch `fix/ui-ux-review-polish`, worktree
  `/home/viktoria/src/taskboard-WT-fix-ui-ux-review-polish`, base `00375c98`).
  No code in this commit.
- **Origin**: the nine issues (#1466, #1459, #1465, #1460, #1474, #1483,
  #1495, #912, #1294 — bodies normative); the review report's §S1-C, §S2-B/C/D,
  §S3-E, §S8-E rows; the widget laws (`docs/widget_interactions.org` sizing
  table — the 32 px pointer-target law; the widget-framework base plan
  `.artifacts/plans/2026-11-18-widget-framework-base-plan.md` §5 gating law and
  the closed IconKind vocabulary r4 D10/D19; the blanket tooltip rule round-1
  D8).
- **Status**: READY. All nine are current at HEAD (none stale — the
  review-era fixes that DID land since the review, #1450/#1458 contrast in
  #1565 (`token_tests.rs:98,209,215,508`), the slider `enabled` primitive
  (#1545, `slider.slint:36`), #1548 board wrap/click-out and #1573 overlay
  stop inventory, are invariants this chunk must keep green, not overlap).
- **Staleness caveat**: the review report itself is currently untracked in
  the main checkout (not on `origin/main`); its findings rows were read from
  `/home/viktoria/src/taskboard/.artifacts/reports/2026-11-25-ui-ux-design-report.md`
  and every cited line was re-verified in this worktree at HEAD. The issues,
  not the report, are normative.

## 0. UX-plan decision (rule cited per issue)

The trigger rule (`docs/ux_planning.org` §1; AGENTS §7): a journey plan is
required when work "adds or changes a user-visible capability — any new
verb, badge, view, or setting". Applied per issue:

| Issue | Verdict | Rule application |
|---|---|---|
| #1466 | bug fix, **no journey plan** | swaps which existing glyph renders on an existing verb ("Take one habit log back"); no verb/badge/view/setting delta |
| #1459 | bug fix, **no journey plan** | arms the blanket tooltip rule (round-1 D8: icon-only ⇒ tooltip) on an existing control; the verb and its dispatch are untouched |
| #1465 | bug fix (visible look change), **no journey plan** | restores the CheckBox state grammar (check renders only when checked) on the ToggleStrip; the picked verb, options and labels are unchanged. Look change recorded under Rulings (§3) |
| #1460 | accessibility bug fix (visible geometry change), **no journey plan** | raises two pointer-target classes to the `docs/widget_interactions.org` sizing-table law (32 px = space-6) that the house itself declares; no verb delta |
| #1474 | **no journey plan** | adds the accessible-description/tooltip SEAM only; no call site changes (the issue records "no current journey demands the description"; the owning habit-repeat-editor plan's W-17 deliberately scoped it out) |
| #1483 | bug fix restoring an accepted contract, **no journey plan** | the habit-surface journey plan §US-12/S6 (accepted 2026-11-25 amendment, W-17) bought the compact labelled grammar; its acceptance clause "compaction must not remove a labelled control" is what the clipping breaks. Recorded as a defect inside W-17's landed shape, not an amendment |
| #1495 | bug fix, **no journey plan** | render-latency fix (the TextField "instant feedback never waits for focus" law); the refusal path is already typed and pinned |
| #912 | bug fix, **no journey plan** | the boards-publish journey plan US-1/S4 + W-3 row already claims the receipt shows "bound channel + files remote id"; the render under-delivers the accepted step (renders only the id). Restoring the accepted step needs no amendment |
| #1294 | **journey-plan amendment** (the only one) | the undo-family journey plan R-5 ("Kiosk: all three new affordances render absent") vs the landed disabled row; §3 ruling 4 resolves it. No code journey delta either way |

Net: one plan amendment (R-5 wording), zero new journey plans. The chunk's
stage 3 therefore runs the walkthrough protocol only over the touched
surfaces' existing steps (US-12/S2, US-1/S4, R-5/D-4) — no
`ux-coverage.sh --gate` is required (no wiring-inventory row changes; no
callback, command, or ActionId delta anywhere in the chunk).

## 1. Per-issue recorded reality & decisions

All `file:line` anchors verified in this worktree at `00375c98`.

### #1466 — habit −1 log renders the x glyph (F-9)

- **Reality**: `crates/taskboard-ui-slint/ui/compositions/habits.slint:441-447`
  — the "Take one habit log back" IconButton renders `IconKind.remove`.
  `crates/taskboard-ui-slint/ui/widgets/icon.slint:32-35`: `remove` = x.svg
  ("the remove affordance"), `minus` = minus.svg ("the time-step-back
  affordance, round-3 D9") with zero live consumers
  (`grep -rn IconKind.minus` → only the mapping arm at `icon.slint:112`).
  Current — not stale.
- **Decision**: swap the mount to `IconKind.minus`; label, tone
  (`Tone.neutral`), callback (`undo-log-clicked`) unchanged. One line. The
  icon mapping arm already exists — **no IconKind vocabulary growth** (r4
  D10 growth rule not exercised).
- **Verification**: no new unit test — the vocabulary identity is a visual
  fact the goldens carry (the icon-id oracle pattern applies where a typed
  seam reads the kind; the habits composition exposes none, and adding one
  for a one-line swap is speculative). The dispatch is untouched:
  `us*_s*` habit journeys and the today-habits probes stay green.
  **Goldens re-baselined** (class: glyph-swap, geometry/tone unchanged):
  `today-habits-1.0-1000.png`, `today-habits-kiosk-0.5-1000.png`,
  `kiosk-today-0.5-1000.png` (exactly those that diff; whole-corpus regen
  per the harness law — see §2 goldens procedure).

### #1459 — task-card track control has no tooltip (F-2)

- **Reality**: `crates/taskboard-ui-slint/ui/widgets/task-card.slint:244-281`
  (`track-control`): `track-hit := TouchArea` arms only `clicked`; the
  a11y label ("Track task"/"Stop tracking task") lives on `track-focus`.
  The card-level tooltip (`task-card.slint:170-178`, `touch := TouchArea`)
  is superseded at the control's rect (later sibling, hit-tested first).
  Current.
- **Decision**: arm the tooltip idiom on `track-hit` exactly per the
  CheckBox grammar (`check-box.slint:102-123`): a `changed has-hover` guard
  calling `TooltipState.hover(<the same shown-state label the a11y layer
  reads>, <description>, root.hint-keys, …)` on hover, `TooltipState.unhover()`
  on leave and on `clicked`. Label = the state-aware verb pair
  ("Track task" / "Stop tracking task"); description = a static presentation
  literal ("toggles time tracking on this task") — markup-literal, UI-pure
  (no adapter fact needed). The `task-track-hint` keymap projection rides
  the card's existing `hint-keys` property (the board already pushes it).
- **Verification**: extend the card hover probe family
  (`tests/task_card_hover_probe.slint` + `tests/probes/task_card_hover_*`):
  hover the track rect → the `TooltipState` global's armed/shown properties
  read the state-aware label; leave → disarmed. Typed/structural reads of
  the TooltipState seam, no label-text *assertions* beyond what the probe
  pushes (the tooltip's shown text IS the pushed state here — assert armed
  + which arm, via the state enum the label derives from, not prose).
- **Goldens**: none (tooltips do not render in the frozen goldens; no
  geometry change).

### #1465 — ToggleStrip renders the check glyph in both states (F-8)

- **Reality**: `crates/taskboard-ui-slint/ui/widgets/toggle-strip.slint:48-50,59-67`:
  `slot-icon` falls back to `IconKind.check` unconditionally; the state
  signal is only `tone: checked ? Tone.info : Tone.neutral` (text-primary
  #e8eaf0 vs text-secondary #a6abbd). Consumers: recur editor weekday
  strip, task-view habit anchor-day strip (`task-view.slint:649-676`),
  reminder-base mode strip (`task-view.slint:719-744`), plus the
  widget-framework probe's strip mount. Current.
- **Decision** (Ruling 1 default): mirror the CheckBox grammar — **the
  founding (state-toggle) posture renders the check glyph only in the
  checked arm; the unchecked slot is the empty IconButton square**. The
  `icons` (mode-selector) posture is UNCHANGED — those glyphs are semantic
  identities, not state signals. Implementation: `slot-icon(index)`
  becomes the pure typed oracle
  (`icons.length > index ? icons[index] : if checked-mask[index] { check } else { <none> }`);
  since the closed IconKind vocabulary has no `none` arm and grows only
  with a theme decision (r4 D10), the widget gate is a new
  `in property <bool> shows-icon: true` on IconButton (`icon-button.slint`,
  the `Icon` at `:128` renders `if root.shows-icon` inside the fixed
  icon-box so the 32 px slot geometry is invariant — the §5 gating law
  holds: the slot stays, only the glyph gates). ToggleStrip sets
  `shows-icon: root.icons.length > i || root.checked-mask[i]`. The tone
  flip stays as the secondary cue. Comment the decision at the property.
- **Verification**: extend the W3 ToggleStrip catalogue
  (`tests/probes/widget_framework_probe_tests.rs:921-989`): a probe seam
  reading the strip's per-slot icon visibility (`get_strip_slot_shows_icon(i)`
  or equivalent typed out-property) asserts the unchecked arm hides the
  glyph and the checked arm shows it, and that a slot with a pushed
  semantic icon shows it in BOTH states. Geometry assertion: the strip's
  preferred width/height is unchanged by the mask flip (the empty-square
  law). **The existing `g_strip_reports_picked_index` must NOT be weakened**
  (its geometry constants are the assertion).
- **Goldens re-baselined** (class: state-signal shape change — unchecked
  slots lose the glyph; no geometry change):
  `recur-editor-modal-1.0-1000.png`, `recur-editor-detach-armed-1.0-1000.png`
  (weekday strip), and every task-view-family golden whose habit variant
  shows the anchor-day / reminder-base strips (`task-view-*.png`,
  `task-view-focus-cell-1.0-900.png`, `task-view-light-1.0-1000.png`,
  `task-view-overdue-banner-1.0-1000.png` — re-baseline exactly the set
  that diffs; the harness reports it).

### #1460 — 16 px pointer targets below the 32 px law (F-3)

- **Reality**: `crates/taskboard-ui-slint/ui/widgets/check-box.slint:49-50`
  — the CheckBox's whole footprint is `Theme.space-4` (16 px) against the
  sizing-table law (`docs/widget_interactions.org:389`: 32 px = space-6
  pointer minimum). In-situ: task-card done slot (`task-card.slint:223`),
  task-view header done box (`task-view.slint:747`), the habit editor's
  seven scheduled-day CheckBoxes (`task-view.slint:630-638`). The label-form
  swatch cells: `crates/taskboard-ui-slint/ui/compositions/labels-overlay.slint:316-330`
  — `space-4` squares with a TouchArea, spaced `space-2` apart (the 24 px
  spacing-exception circles intersect). Current.
- **Decision** (Ruling 2 default): grow the CheckBox footprint to 32×32
  (`space-6`) with the visual anatomy unchanged at 16×16 centered — border,
  hover surface, focus ring and check Path all move onto an inner
  16×16 `box := Rectangle`; the outer element is the invisible hit pad
  (TouchArea + FocusScope at 100% of the pad). The a11y/keyboard grammar is
  untouched. Swatch cells grow to `space-6` (32 px) squares — the grid
  widens; the TouchArea rides the bigger cell; no invisible pads (the
  cells ARE the pads, the honest shape). Neither change touches any
  callback, property or adapter seam.
- **Consumers & tests affected**: every CheckBox mount inherits the pad
  (task-card done, task-view header done, habit editor scheduled days,
  the probe's two catalogue mounts). The W3 CheckBox catalogue's geometry
  seam (`check_center`, `tests/probes/widget_framework_probe_tests.rs:795-799`)
  re-derives center from `check_x/y/w/h` — it survives the pad (center is
  unchanged by symmetric growth); verify `g_check_keyboard_and_pointer_toggled`
  and `g_focus_and_hover_are_observable` pass unmodified — if the probe
  fixture's neighbouring mounts overlap the widened pads, fix the FIXTURE
  spacing, never weaken the tests. The swatch probe surface
  (`labels-overlay` composition probes) re-derives cell centers the same
  way.
- **Goldens re-baselined** (class: hit-pad geometry — the visible 16 px
  box and glyph are pixel-identical in the unhovered state; rows may shift
  where a mount's row height is content-driven):
  `task-view-*.png` family, `board-*.png` family (card done slot row
  metrics), `task-view-focus-cell`, `labels-overlay-1.0-1000.png` (swatch
  grid widening). Per-PNG justification: every diff must be attributable
  to pad-driven spacing; any diff that moves the 16 px box glyphs or text
  is a finding, not a re-baseline.
- **Doc**: the deliberate-posture stop-gap is NOT taken — the law is
  restored, so `docs/widget_interactions.org` needs no WCAG exception note.

### #1474 — SegmentedControl accessible-description seam

- **Reality**: `crates/taskboard-ui-slint/ui/widgets/segmented-control.slint:23-47`
  exposes `group-label` → `accessible-label` (role `radio-group`, `:46-47`)
  and per-segment `RadioStop` stop-labels, but no `description` property —
  a call site cannot give the control an accessible description or hover
  tip. Current (the #1430 chunk-B3 pass scoped it out of W-17).
- **Decision**: mirror the CheckBox/IconButton grammar —
  `in property <string> description: ""`, bound to
  `accessible-description: root.description` on the group Rectangle, plus
  a `changed has-hover` TooltipState arm on `seg-touch` gated on the
  non-empty description (blanket rule a: defaulting call sites stay
  tip-less). **Slint property evidence**: `accessible-description` is
  documented Slint 1.18 accessibility support and is already the house
  idiom — `icon-button.slint:72`, `text-button.slint:43,149`,
  `multi-line-editor.slint:444`, with the one-source-per-help-fact law
  recorded at `settings-view.slint:391`. No call site changes in this
  chunk (the seam is the deliverable; the habit editor's "Quota period"
  control stays name+role+value until a journey demands the description).
- **Verification**: add a SegmentedControl mount + typed seams to the
  widget-framework probe fixture (`tests/widget_framework_probe.slint` —
  currently absent) and a W3 catalogue test: with `description` set,
  hovering a segment arms `TooltipState` (read the global's armed state +
  the group role/description seams via `get_*` properties); with it empty
  (default), no arm. Assert `accessible-checked`/selection unchanged. New
  probe mounts go in the fixture with the same naming discipline as the
  CheckBox/strip seams (shared helper style — SonarCloud 3 % new-code
  duplication gate).
- **Goldens**: none (default posture renders nothing new).

### #1483 — habit editor captions share the strip's unwrapping row

- **Reality**: `crates/taskboard-ui-slint/ui/views/task-view.slint:636-676`
  (`anchor-caption` + weekday strip), `:689-716` (`scheduled-caption` + 7
  CheckBoxes), `:719-744` (`override-caption` + mode strip): each caption
  is an unwrapping `RoleText` in the same `HorizontalLayout` row as its
  control; at narrow editor widths the long captions can clip or compress
  the strip's day labels. Desktop-only surface (kiosk dispatch-refused).
  Current (landed with the W-17 amendment, 2026-11-25).
- **Decision** (Ruling 3 default): word-wrap the captions and pin the
  layout contract — each caption gets `wrap: word-wrap` +
  `horizontal-stretch: 0` (preferred-width driven), while the strip/control
  gets `horizontal-stretch: 1` and keeps its min-width. At narrow widths
  the caption wraps to a second line instead of squeezing the day labels;
  the row grows vertically (the editor already scrolls). This preserves
  US-12/S6's acceptance ("compaction must not remove a labelled control";
  every labelled control stays labelled) and the S2 step's
  distinct-titles requirement. No ellipsis/tooltip variant (recognition
  over recall: a truncated caption hides the purpose text the grammar
  bought).
- **Verification**: extend the detail fit probe family
  (`tests/task_detail_fit_probe.slint` + its tests) with a narrow-width
  structural assertion: at the probe's narrow cell, the weekday strip's
  rendered width ≥ its min (7 × 32 px + 6 × 4 px spacing) and the caption
  element's height exceeds its single-line height (wrap happened) —
  structural reads, no text. The `us12_s2_day_grammars_titled_and_distinguished`
  and `us12_s6_repeat_section_compact` journey tests must stay green
  unweakened.
- **Goldens**: none expected at the corpus's tested widths (0.5/1.0/1.5/3.0
  at the harness's window sizes) — if a golden diffs, the diff must show
  only the caption row's vertical growth (class: caption-wrap), and it is
  re-baselined with that justification.

### #1495 — validity flavour renders only on the next pass

- **Reality**: `crates/taskboard-ui-slint/src/adapter/seams/review.rs:321-326`
  (`on_walk_answer_edited`), `:328-343` (`on_walk_rating_edited`) and
  `:69-75` (`on_reflection_editor_mood_edited` / `_energy_edited`) are all
  `[bare_mut]` draft stores — no pass, no push. The flavours render in the
  push path (`src/adapter/settings.rs:842-871` `rating_validity` →
  `set_walk_mood_validity` / `set_reflection_editor_*_validity`; walk.rs:430),
  so an invalid keystroke shows Neutral until the next unrelated refresh.
  Current (found in #1431 round-8 B2).
- **Decision**: end the three validity-bearing seams with
  `refresh_forced(&window)` — the #1035 reminder-seam precedent, applied
  this round to the quota-kind seam (the banner.rs:36 /
  interpret.rs pattern). Mechanically: `[bare_mut] bind mut (a)` becomes
  the window-bound form (`bind mut (a, window)`) so the seam can force the
  pass. Scope: `on_walk_rating_edited`, `on_reflection_editor_mood_edited`,
  `on_reflection_editor_energy_edited`. **`on_walk_answer_edited` is out of
  scope**: the answer fields carry no `FieldValidity` flavour (the walk
  overlay pushes only mood/energy validity), so forcing a full refresh per
  keystroke there buys nothing — record that reason at the seam comment.
  The refusal path (invalid draft never dispatches) is untouched and
  stays pinned by the existing typed tests.
- **Verification**: adapter-level seam test (in the adapter tests' house
  style — `src/adapter/tests.rs` / the walk probe tests): drive the rating
  seam with an invalid draft through the test platform and assert the
  pushed validity property flips to invalid on THAT seam call (typed
  `FieldValidity` read, no repaint/wall-clock involvement — the push is
  synchronous in the seam). One behaviour, one test, lowest layer: the
  adapter seam is the layer; no journey-level duplicate.
- **Goldens**: none.

### #912 — files-publish receipt does not name the connector

- **Reality**: `crates/taskboard-app/src/commands/boards.rs:1494-1502`
  (`render_text_files_publish`) renders board id, `files_remote_id` (the
  board's own uuid), title, sync phase — never the connector string. The
  canonical connector constant exists:
  `crates/taskboard-app/src/bootstrap.rs:105`
  `pub const FILES_SYNC_CONNECTOR_NAME: &str = "files-sync"`. The owning
  journey plan's accepted step
  (`.artifacts/plans/2026-11-17-boards-publish-to-files-ux-plan.md` US-1/S4,
  wiring row W-3) claims the receipt shows "bound channel + files remote
  id" — the render under-delivers it. Current.
- **Decision**: name the bound connector in the receipt line using the
  existing constant — `… onto the files tier (files-sync) as <id> — "…"; sync: …`
  (format-argument insertion, no string building drift). AGENTS §2 purity
  holds trivially: the fact is a compile-time constant of the adapter
  family, not UI-computed, and the receipt render is already the CLI's
  presentation seam (`commands/mod.rs:1196,2354`).
- **Verification**: update the existing receipt render test
  (`crates/taskboard-app/tests/cli/cli_standalone.rs:782` fixture + its
  assertions). This is the sanctioned text-assertion exception: the thing
  under test IS the rendered receipt text (the journey plan's W-3 test row
  pins it the same way). The new assertion asserts the connector token's
  presence in the render, everything else in that test unchanged.
- **Goldens**: none (CLI surface).

### #1294 — kiosk: rule-list clear-all disabled, not absent (R-5)

- **Reality**: `crates/taskboard-ui-slint/ui/compositions/rule-list.slint:66-82`
  (`rules-clearable` property, D-2) and `:222-245` — the row gates on
  `clear-armed` only and greys via `enabled: root.rules-clearable`, with
  the honest "No reminder rules to clear" caption at zero rules. The task
  editor is not a kiosk surface, so the row is unreachable on kiosk in
  practice; the typed probe
  (`tests/journeys/undo_family_restore_clear_surfaces_journeys.rs:563-593,840`)
  asserts the `rules_clearable` verdict, not absence. The journey plan's
  R-5 letter (`.artifacts/plans/2026-11-22-undo-family-journeys-restore-clear-surfaces.md:157`)
  says "all three new affordances render **absent**". Current.
- **Decision** (Ruling 4 default): **amend the ruling letter to
  "absent or inert", keep the code as-is** — the issue itself records the
  greying as defense-in-depth on a surface kiosk never renders, the
  labels/habit/track affordances already satisfy the letter structurally,
  and platform-qualifying the row out would push a kiosk fact into a
  composition kiosk never mounts (a fact with no consumer — speculative
  generality). Concretely: append an amendment line to R-5 in
  `2026-11-22-undo-family-journeys-restore-clear-surfaces.md` ("AMENDMENT
  2026-11-28: the rule-list clear-all row renders **inert** (disabled +
  honest caption) where the other restore affordances render absent; the
  task editor is not a kiosk surface, so the inert row is unreachable on
  kiosk — recorded defense-in-depth per D-2, not an R-5 breach"), and
  mirror one constraint sentence in the composition's comment at
  `rule-list.slint:66`. No code change, no test change; the existing
  probe stands as the typed verdict.
- **Verification**: none beyond the comment + amendment (nothing
  observable changes). The probe must remain unweakened.

## 2. Chunk split & goldens procedure

**One chunk, one branch, one PR** — all nine are small, mutually
independent, and review best as one surface-diff. Three commits by risk,
each standalone (rebase-merge hygiene):

1. `fix(ui-widgets): the review-round glyph/grammar/pointer-target laws (#1466, #1465, #1460)`
   — habits.slint icon swap, toggle-strip + icon-button grammar, check-box
   hit pad, labels-overlay swatch cells; ALL golden re-baselines land here.
2. `fix(ui): the review-round presentation seams (#1459, #1474, #1483)`
   — task-card tooltip arm, segmented-control description seam + probe
   fixture mount, task-view caption wrap.
3. `fix(adapter): the review-round feedback-latency and receipt rulings (#1495, #912, #1294)`
   — the three seams' `refresh_forced`, the receipt connector token, the
   R-5 amendment + composition comment (docs row included so the amendment
   travels with the code).

**Goldens procedure** (binding): the harness law at
`golden_visuals.rs:38` — a whole-corpus regen
(`TASKBOARD_REGEN_GOLDENS=1 cargo nextest run -p taskboard-ui-slint
--test journeys` shape, through `scripts/memory-gate.sh`), NEVER
per-golden cherry-picking; every re-baselined PNG is listed in the commit
body with its justification class from §1; a diff NOT attributable to a
recorded class is a finding, fixed, not re-baselined. The regen is a
long command: background + poll, work committed before the wait.

**Invariants (all must stay green — none may be weakened)**:

- `token_tests.rs`: the #1565/#1450/#1458 contrast gates — the chunk
  changes no tone token, no fill, no ink (ToggleStrip keeps the info/neutral
  tone flip).
- The slider `enabled` primitive (#1545, `slider.slint:36`) is untouched.
- #1548 board columns wrap + click-out: untouched (no board-layout file in
  the diff).
- #1573 overlay stop inventory: the two new TooltipState arms add no focus
  stop, no tab stop, no overlay — the stop inventory tests stand.
- AGENTS §2 UI purity: no `.slint` file computes a fact — the only new
  strings are presentation literals (the track tooltip description) and the
  only new fact (#912's connector) comes from the existing adapter-family
  constant.
- Tests that must not have been weakened (named for stage 3):
  `widget_framework_probe_tests.rs::g_strip_reports_picked_index`,
  `::g_check_keyboard_and_pointer_toggled`, `::g_check_renders_model_bit_statelessly`,
  `habit_surface_journeys.rs::us12_s2_day_grammars_titled_and_distinguished`,
  `::us12_s6_repeat_section_compact`, `::us12_s4_every_control_named_role_value`,
  `undo_family_restore_clear_surfaces_journeys.rs::r5_kiosk_renders_the_affordances_absent`
  (and the `rules_clearable` verdict tests), the walk-draft typed refusal
  tests, and the publish receipt read-back test.
- **Diff-shape rules**: no new dependency; no new IconKind row; no new
  callback/UiRequest/ActionId/StateCommand (the gate would flag it — none
  is warranted); no `--no-verify`; every new/edited `.rs` file keeps its
  SPDX header; `#![forbid(unsafe_code)]` untouched; no `tokio::time::sleep`
  in tests; no text assertions except the #912 receipt render.

**Estimated size**: S/M — roughly 120–180 changed lines across ~12 files
plus ~10–14 re-baselined PNGs and the probe fixture/tests.

## 3. Rulings requested (proceeding on defaults)

1. **#1465 unchecked-slot look** (visible change). Before: every slot
   shows a grey or white check glyph. After: the checked slot shows the
   info-toned check; the unchecked slot is the empty 32 px IconButton
   square. Alternative considered: a distinct unchecked glyph — rejected:
   vocabulary growth without a theme decision (r4 D10) and a second glyph
   to learn. **Default: empty square.**
2. **#1460 pointer-target growth** (visible geometry change). Before: the
   done box and swatch cells are 16 px targets. After: both carry 32 px
   hit pads — the checkbox's visual box stays 16×16 inside an invisible
   pad; swatch cells become visible 32 px squares (their look changes).
   Alternatives: record-the-16px-posture (rejected — breaches the house
   law), invisible pads over the swatches (rejected — the honest shape is
   the grown cell). **Default: grow both to 32 px.**
3. **#1483 caption narrow-width behaviour**. Default: word-wrap the
   caption (row grows vertically). Alternative: width cap + ellipsis +
   tooltip (rejected — hides the purpose text). **Default: word-wrap.**
4. **#1294 R-5 letter**. Default: amend the ruling to "absent or inert",
   keep the disabled row (defense-in-depth on a never-mounted surface).
   Alternative: platform-qualify the row out of the composition
   structurally — requires pushing a kiosk fact into a composition kiosk
   never mounts. **Default: ruling amendment, no code.**

If the user overrides a default, only the named issue's commit changes;
the rest of the chunk dispatches unchanged.

## 4. Prompt 2.1 — stage-2 IMPLEMENTATION agent (paste-ready)

```text
You are the stage-2 IMPLEMENTATION agent for the UI review polish chunk (branch fix/ui-ux-review-polish) in the taskboard repo.

**Long-command discipline** (binding — docs/agent_dispatch.org; restate verbatim in all reports): A subagent is killed after ~600s without observable activity. (1) *The coverage trio never runs inside a subagent*: your gate is the pre-commit hooks (automatic) plus `scripts/run-quality-gates.sh cargo nextest run --workspace` (flock-safe; background + poll with useful work between polls if needed); the dispatcher runs the full AGENTS §10 suite between stage 2's landing and stage 3's ship. *Flock-deferral rule: when the gate lock is contended and no other useful work remains, never block — commit all landed work, report "gate deferred: lock held by <holder>", and end the stage; the dispatcher runs the gate.* (2) *Stage 3's scope ends at PR-open*: push, open the PR, report — the dispatcher owns `gh pr checks --watch`, `mergeStateStatus CLEAN`, teardown, and at-merge issue closures. (3) *Any command expected over ~5 minutes runs backgrounded* with short interleaved polls and useful work between polls — commit all landed work BEFORE any wait. Large scratch under /var/tmp, never /tmp. (4) *Every agent-launched cargo invocation routes through `scripts/memory-gate.sh`* — nothing bare. (5) *Stage prompts restate this discipline verbatim.* **Never commit with `--no-verify` or any hook bypass.** Never let a test or binary you run touch the user's real taskboard data (isolated config/data dir under /var/tmp; the test helpers plant `TASKBOARD_TEST_SANDBOX`). **The required SonarCloud quality gate fails a PR whose NEW code has more than 3% duplicated lines** — drive probe/test code from shared helpers, never copy-paste.

1. Read AGENTS.md, the stage-1 plan `.artifacts/plans/2026-11-28-ui-ux-review-polish-plan.md` (§1 per-issue decisions, §2 split/invariants/goldens procedure, §3 rulings — the recorded defaults are binding), `docs/ux_planning.org` §1, `docs/widget_interactions.org` (sizing table), and the design report rows if present. Work ONLY in /home/viktoria/src/taskboard-WT-fix-ui-ux-review-polish (branch fix/ui-ux-review-polish); never touch /home/viktoria/src/taskboard or any other taskboard-WT-* dir.
2. Implement exactly the nine decisions of plan §1, in the three commits of §2 (subjects verbatim; each commit standalone):
   - Commit 1 (#1466, #1465, #1460): ui/compositions/habits.slint (IconKind.minus swap), ui/widgets/toggle-strip.slint + ui/widgets/icon-button.slint (checked-arm-only glyph via the shows-icon gate; icons posture unchanged; §5 gating law — the slot geometry is invariant), ui/widgets/check-box.slint (32px pad, 16px visual box on an inner Rectangle), ui/compositions/labels-overlay.slint (swatch cells to space-6). Then the whole-corpus golden regen exactly per plan §2 (TASKBOARD_REGEN_GOLDENS=1 through scripts/memory-gate.sh, background + poll), listing every re-baselined PNG with its justification class in the commit body.
   - Commit 2 (#1459, #1474, #1483): ui/widgets/task-card.slint (TooltipState arm on track-hit, CheckBox-grammar shape, unhover on click/leave), ui/widgets/segmented-control.slint (description property + accessible-description + gated TooltipState arm) + tests/widget_framework_probe.slint + tests/probes/widget_framework_probe_tests.rs (new typed catalogue test, shared-helper style), ui/views/task-view.slint (caption word-wrap + stretch contract on the three caption rows).
   - Commit 3 (#1495, #912, #1294): src/adapter/seams/review.rs (refresh_forced at the end of on_walk_rating_edited, on_reflection_editor_mood_edited, on_reflection_editor_energy_edited — window-bound seam form; on_walk_answer_edited stays bare_mut with the recorded why-comment), crates/taskboard-app/src/commands/boards.rs (connector token via bootstrap::FILES_SYNC_CONNECTOR_NAME) + the receipt test in tests/cli/cli_standalone.rs, the R-5 amendment in .artifacts/plans/2026-11-22-undo-family-journeys-restore-clear-surfaces.md + the one-sentence constraint comment at rule-list.slint:66.
3. TDD where code is involved: the probe/seam/adapter tests of plan §1 land with their fixes. Typed outcomes only; no text assertions except the #912 receipt render; no sleeps; assert terminal state. The named invariants of plan §2 (token_tests, the listed must-not-weaken tests, the diff-shape rules: no new deps, no new IconKind row, no new callback/command/ActionId, SPDX headers, forbid(unsafe_code) untouched) are hard gates.
4. Run the gate: `scripts/run-quality-gates.sh cargo nextest run --workspace` (background + poll per the discipline). Deferral per the flock rule is acceptable and must be reported.
5. No push, no PR — shipping is stage 3's last task. Never push to or merge main.
6. Backlog issues: open/comment on `backlog:` GitHub issues autonomously for any out-of-scope finding (AGENTS §7 standing authorization) — "no push" never means "no issues"; list the issue numbers in your report.

Report: per-gate results, the re-baselined golden list with classes, any deviation from the plan and why, issue numbers.
```

## 5. Prompt 3.1 — stage-3 REVIEW agent (paste-ready)

```text
You are the stage-3 REVIEW agent for the UI review polish chunk (branch fix/ui-ux-review-polish).

**Long-command discipline** (binding — docs/agent_dispatch.org; restate verbatim in all reports): A subagent is killed after ~600s without observable activity. (1) *The coverage trio never runs inside a subagent*: your gate is the pre-commit hooks (automatic) plus `scripts/run-quality-gates.sh cargo nextest run --workspace` (flock-safe; background + poll with useful work between polls if needed); the dispatcher runs the full AGENTS §10 suite between stage 2's landing and stage 3's ship. *Flock-deferral rule: when the gate lock is contended and no other useful work remains, never block — commit all landed work, report "gate deferred: lock held by <holder>", and end the stage; the dispatcher runs the gate.* (2) *Stage 3's scope ends at PR-open*: push, open the PR, report — the dispatcher owns `gh pr checks --watch`, `mergeStateStatus CLEAN`, teardown, and at-merge issue closures. (3) *Any command expected over ~5 minutes runs backgrounded* with short interleaved polls and useful work between polls — commit all landed work BEFORE any wait. Large scratch under /var/tmp, never /tmp. (4) *Every agent-launched cargo invocation routes through `scripts/memory-gate.sh`* — nothing bare. (5) *Stage prompts restate this discipline verbatim.* **Never commit with `--no-verify` or any hook bypass.** Never let a test or binary you run touch the user's real taskboard data (isolated config/data dir under /var/tmp; the test helpers plant `TASKBOARD_TEST_SANDBOX`). **The required SonarCloud quality gate fails a PR whose NEW code has more than 3% duplicated lines** — probe/test code must be helper-driven, not copy-paste.

1. Read AGENTS.md, the stage-1 plan `.artifacts/plans/2026-11-28-ui-ux-review-polish-plan.md` (§1, §2, §3), `docs/ux_planning.org` §1; then BEGIN by rebasing onto main — `git fetch origin --prune`, rebase the branch onto origin/main (AGENTS §8 rebase dance: drop already-merged duplicate commits; resolve only real conflicts), push `--force-with-lease` if history was rewritten. Review the full post-rebase branch diff (git diff origin/main...HEAD) in /home/viktoria/src/taskboard-WT-fix-ui-ux-review-polish; never touch /home/viktoria/src/taskboard or other taskboard-WT-* dirs.
2. Functional focus (this chunk's specific traps): (a) #1465 — the mode-selector `icons` posture must render its semantic glyph in BOTH states; only the founding state-toggle posture gates the glyph; the strip's slot geometry must be invariant under the mask flip; the IconButton shows-icon gate must hold its layout slot (the §5 gating law). (b) #1460 — the CheckBox pad must be invisible: border, hover surface, focus ring and check Path stay 16px on the inner box; any golden diff that moves text or the 16px box glyphs is a finding, not a re-baseline; every re-baselined PNG in commit 1's body must carry a justification class from plan §1. (c) #1495 — the three seams must force the pass with refresh_forced; on_walk_answer_edited must remain bare_mut (no flavour to render — a forced refresh there is speculative); the typed refusal tests must be intact. (d) #912 — the connector token comes from bootstrap::FILES_SYNC_CONNECTOR_NAME, not a fresh literal; the receipt test is the only sanctioned text assertion. (e) #1294 — comment + journey-plan amendment only; zero code change; the r5 probe and the rules_clearable verdict tests must be unweakened. (f) The must-not-weaken list of plan §2 — verify each named test still asserts what it asserted (git diff on the test files is your evidence). (g) The diff-shape rules: no new dependency, no new IconKind row, no new callback/UiRequest/ActionId/StateCommand, SPDX headers, forbid(unsafe_code), no sleeps, token_tests green.
3. Walkthrough protocol (docs/ux_planning.org §2.4) over the touched steps only: US-12/S2 (the two day grammars still titled+distinguished at narrow width), US-12/S6 (no labelled control removed), US-1/S4 (the receipt now names the bound channel), R-5/D-4 (the amended letter matches the code). Four questions per step with file:line or test evidence, then the six-heuristic pass over the touched surfaces. BLOCKER/MAJOR fixed on the branch; MINOR become backlog issues. No ux-coverage --gate is required (no wiring row changed — plan §0).
4. **Code-quality mandate** (stage 3): beyond functional review, evaluate (a) code quality: naming, comment discipline (comments state constraints, not narration), idiomatic use of the approved stack, no dead code or speculative generality, test quality per AGENTS §5; (b) the Single Responsibility Principle: the crate-role boundaries of AGENTS §2 are the SRP line — the UI is a presentation client; (c) a single level of abstraction per function body. Findings are fixed on the branch.
5. Re-run the gate yourself per the discipline: `scripts/run-quality-gates.sh cargo nextest run --workspace`; any failure is a finding. Fix every issue directly on the branch (amend/reword — no duplicate-subject fixups).
6. Ship: push the branch, open the PR to main with gh, report the URL — then STOP (scope ends at PR-open). Do NOT run `gh pr checks --watch`; do NOT verify mergeStateStatus; do NOT remove the worktree — the dispatcher owns the watch, the CLEAN verification, the teardown, and at-merge issue closures. main is protected: never merge; never touch main.
7. Backlog issues: open/comment on `backlog:` GitHub issues autonomously for any out-of-scope finding (AGENTS §7 standing authorization) — "no push" never means "no issues"; list the issue numbers in your report.

Report: verdict, findings (functional + mandate), what you fixed, PR URL, issue numbers. Do not remove the worktree.
```

## 6. Completion bookkeeping

- Issues closed at merge (dispatcher-owned, per the at-merge closure law):
  #1466, #1459, #1465, #1460, #1474, #1483, #1495, #912, #1294 — each with
  the PR reference.
- **Deliberately not in this chunk**: the review report's carried set
  (#1450/#1458 contrast — landed via #1565; #1461 empty-board CTAs,
  #1462 golden-corpus semantics, #1463 armed-strip consolidation, #1464
  visible-slot leaks — their own chunks), and the swatch-hover
  labels-roster polish note (§S3-E polish list, no issue yet — stage 2/3
  file it if they touch that surface).
- What opens next: round 2 of the review-polish waves, seeded from the
  report's remaining MINOR findings once this chunk's verdict lands.
