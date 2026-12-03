# [Plan] UX Journey Plan — Batch 3a-2: Day Review Polish (`#1433`, `#1434`, `#1765`)

<!--
How to use: copy this file to
`.artifacts/plans/YYYY-MM-DD-<topic>-ux-plan.md`, and fill every
`<...>` placeholder. This guidance comment STAYS in the copy — it
instructs future readers; only the `<...>` placeholders go unfilled.

A UX journey plan is written BEFORE the dispatch plan that chunks the
feature (the dispatch plan's Origin must cite this file). It plans the
user-visible capability: stories, journeys, flows, and the wiring
contract. No implementation decisions beyond the command contract.
Full law: docs/ux_planning.org; trigger rule: AGENTS.md §7.

Sections 2, 4, 6, 7 use fixed table headers AND fixed level-2 heading
titles — scripts/ux-coverage.sh parses them. Do not rename columns or
section headings. Step IDs are greppable tokens; tests embed them in
snake_case (US-1/S2 -> us1_s2). Cells avoid `|`.
-->

- **Date**: 2026-12-03
- **Kind**: UX journey plan — user stories, journeys, flows, wiring contract for Design Batch 3a-2 (Day Review Polish). No implementation decisions beyond the command contract.
- **Origin**: Operator rulings 21a (`#1433`), 22a (`#1434`), and Q40a (`#1765`, 2026-12-02) extending `.artifacts/plans/2026-11-18-day-review-ux-plan.md` and `.artifacts/plans/2026-11-19-day-review-journey-plan.md`.
- **Status**: ACCEPTED — dispatch may chunk from it
- **Surfaces touched**: `crates/taskboard-ui-slint/ui/widgets/rating-scale.slint` (new), `crates/taskboard-ui-slint/ui/views/review-walk-overlay.slint`, `crates/taskboard-ui-slint/ui/views/review-view.slint`, `crates/taskboard-ui-slint/ui/views/today-view.slint`, `crates/taskboard-ui-slint/ui/app-window.slint`
- **Platform scope**: both (US-1 and US-3 desktop-only; US-2 both desktop and kiosk)

## 1. Scope & goals

This batch polishes three high-friction gaps in the Day Review experience:

1. **Distinct per-stage main heading (`#1433`, ruling 21a)**: Promote each `WalkStage`'s activity-oriented heading (`"Start your day review"`, `"Triage your inbox"`, `"Carry forward unfinished work"`, `"Plan tomorrow"`, `"Reflect on your day"`, `"Day review complete"`) into the Day Review walk overlay's main `Typography.display` header, while keeping the cadence/date context (`"Review — {date}"`) as a secondary caption and keeping the progress strip as the compact position indicator.
2. **Durable post-review feedback (`#1434`, ruling 22a)**: Replace the ambiguous "due card silently vanishes" signal on the Today view with a durable `"Day review: done ✓"` state for the most recent closed day whenever a live `ReviewCadence::Day` entry exists for that day. Both desktop and kiosk show the read-only completed status card (kiosk still never shows the interactive due-card prompt).
3. **Labelled 5-step Mood/Energy rating widget + optional free-form Notes (`#1765`, ruling Q40a)**:
   - Replace the unlabelled raw `TextField`s for Mood and Energy in both the Day Review walk Prompts stage and Review view's T-15 inline reflection editor with one reusable `RatingScale` widget: visible `"Mood"` / `"Energy"` captions, 5 clickable numbered circles (`1`–`5`, clicking the active value unrates), keyboard `Left`/`Right`/`1`–`5`/`Backspace`/`Delete` parity, and explicit pole captions (`Mood: 1 = Low … 5 = High`; `Energy: 1 = Exhausted … 5 = Energised`).
   - Add an optional free-form `"Notes"` `MultiLineEditor` in the Day Review walk Prompts stage alongside the curated prompt editors, folded into `ReflectionEntry.text` with zero schema or wire changes.

**Non-goals**:
- Streak-style multi-day review history badges or calendar heatmaps (single latest-closed-day window only; out of scope for `#1434`).
- Separate structured `notes` column in SQLite or files-sync wire format (notes fold into `ReflectionEntry.text` per Q40a).
- Interactive review walk on kiosk (kiosk remains read-only appliance; existing ruling).

## 2. Capability × surface matrix

<!-- Rows: every verb on every entity this feature touches — CREATE VERBS
ENUMERATED BY DEFAULT. Cells: D display, E edit, C create, X remove +
story ID. "—" = deliberately absent; every "—" on a core verb needs a
ruling below. Platform-qualify where kiosk differs: "E (desktop)".
Header row is a parser contract — do not rename or reorder columns. -->

| Capability | Board | TaskDetail | Today | Review | Settings | Capture | CLI |
|---|---|---|---|---|---|---|---|
| review_walk.stage_heading | — | — | D (desktop) US-1 | D (desktop) US-1 | — | — | — |
| review_status.completed_badge | — | — | D (both) US-2 | D (both) US-2 | — | — | — |
| reflection.rate_mood_energy | — | — | E (desktop) US-3 | E (desktop) US-3 | — | — | — |
| reflection.write_freeform_notes | — | — | C (desktop) US-3 | E (desktop) US-3 | — | — | — |

**Rulings** (every deliberate absence):

| ID | Ruling | Reason | Home |
|---|---|---|---|
| R-1 | `review_walk.stage_heading` absent on Board/TaskDetail/Settings/Capture/CLI and kiosk | The Day Review walk overlay is a desktop-only modal launched from Today or Review; CLI has no interactive walk. | `.artifacts/plans/2026-11-18-day-review-ux-plan.md` |
| R-2 | `review_status.completed_badge` absent on Board/TaskDetail/Settings/Capture/CLI | Today view owns the daily review surfacing slot; Review view owns the journal ledger. | `#1434` |
| R-3 | `reflection.rate_mood_energy` and `reflection.write_freeform_notes` absent on Board/TaskDetail/Settings/Capture/CLI and kiosk | Ratings and notes belong exclusively to the Day Review walk Prompts stage and Review view's T-15 inline editor; kiosk is read-only. | `#1765` |

## 3. User stories

### US-1 — Distinct activity heading per Day Review walk stage (`#1433`)

- **Story**: As a desktop user stepping through a Day Review walk, I want the overlay's main heading to describe the current stage's activity so that I immediately know what I am doing at every step without squinting at the progress strip.
- **Platforms**: desktop
- **Entry points**: Today view review card (`review-card-clicked`), `ActionId::ReviewOpen`, menu item "Day review"
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given a live Day Review walk, When the user advances across `Entry`, `Inbox`, `CarryForward`, `Planner`, `Prompts`, and `Complete`, Then `model.stage-title` (rendered in the main `Typography.display` header) changes to a distinct activity-oriented heading for each stage while `model.header` (`"Review — {date}"`) remains visible as secondary context and the progress strip remains the position indicator — verified by journey test.

### US-2 — Durable post-review feedback on Today view (`#1434`)

- **Story**: When I have completed my Day Review for the most recent closed day, I want a durable visible "Day review: done" indicator on the Today view (on both desktop and kiosk) so that I can distinguish "already reviewed" from "not yet due".
- **Platforms**: both
- **Entry points**: Today view (`today-view.slint`) after recording a `ReviewCadence::Day` reflection for the latest closed day
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given a live `ReviewCadence::Day` entry exists for `latest_closed`, When Today view renders on desktop or kiosk, Then `review-card-visible` is `true` and `review-card-done` is `true` (rendering the non-urgent completed state rather than vanishing silently) — verified by journey test.
  - AC-2: Given no live `ReviewCadence::Day` entry exists for `latest_closed`, When Today view renders on desktop, Then `review-card-visible` is `true` and `review-card-done` is `false` (interactive due card); on kiosk `review-card-visible` is `false` — verified by journey test.

### US-3 — Labelled 5-step Mood/Energy rating scale and optional Notes (`#1765`)

- **Story**: As a desktop user reflecting on my day or editing a past journal entry, I want clearly labelled 1–5 visual rating scales for Mood and Energy (clickable circles with pole labels and keyboard parity) plus an optional free-form Notes editor in the walk so that I can record ratings and thoughts without guessing which box is which.
- **Platforms**: desktop
- **Entry points**: Day Review walk Prompts stage (`review-walk-overlay.slint`), Review view T-15 inline reflection editor (`review-view.slint`)
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given the Day Review walk is on the Prompts stage, When the user clicks a Mood or Energy circle `1..=5`, Then the rating updates and clicking the active circle again clears it to unrated (`0`); keyboard `Left`/`Right`/`1`–`5`/`Backspace` produce identical typed outcomes — verified by journey test.
  - AC-2: Given the Review view T-15 inline reflection editor is open, When the user rates or clears Mood/Energy via `RatingScale` and commits, Then `StateCommand::UpdateReflection` dispatches with the exact `Option<u8>` change mask — verified by journey test.
  - AC-3: Given the Day Review walk is on the Prompts stage, When the user types into the optional `"Notes"` `MultiLineEditor` (with or without curated prompt answers) and clicks Record, Then `StateCommand::RecordReflection` dispatches with the notes folded into `text` — verified by journey test.

## 4. Journey specs

### US-1 — Distinct activity heading per Day Review walk stage

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-1/S1 | `review-walk-overlay.slint` main header (`stage-title`) | Open Day Review walk (`ActionId::ReviewOpen`) | `ActionId::ReviewOpen` | Walk opens on `Entry`; main `Typography.display` header shows Entry activity heading; secondary caption shows `"Review — {date}"` | `Escape` on `Entry` closes walk silently |
| US-1/S2 | `review-walk-overlay.slint` main header + Next button | Advance through `Inbox` → `CarryForward` → `Planner` → `Prompts` → `Complete` | `WalkIntent::Advance` / `WalkIntent::Planner` | Each stage updates `stage-title` to a distinct activity heading while `strip` and `stage-position` track position | `Escape` arms abort-confirm; `Prev` steps back and restores prior stage heading |

### US-2 — Durable post-review feedback on Today view

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-2/S1 | `today-view.slint` `ReviewCardBlock` (desktop) | Record a `ReviewCadence::Day` reflection for `latest_closed` and return to Today | `StateCommand::RecordReflection` | `review_due` returns `None`, `review_done` returns `Some(latest_closed)`; Today view keeps `ReviewCardBlock` visible in its `done` state (`review-card-done == true`) | Clicking the done card is inert (or no-op); tombstoning the entry reverts the card to `due` state |
| US-2/S2 | `today-view.slint` `ReviewCardBlock` (kiosk) | Render Today view in kiosk mode with a live `Day` entry for `latest_closed` | — display only | Kiosk renders the read-only `done` status card (`review-card-visible == true`, `review-card-done == true`); without an entry, `review-card-visible == false` | Kiosk never dispatches `ReviewOpen` even if activated |

### US-3 — Labelled 5-step Mood/Energy rating scale and optional Notes

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-3/S1 | `review-walk-overlay.slint` `RatingScale` (Mood & Energy) | Click circle `1..=5` (or press `1`–`5`/`Left`/`Right`), then click active circle (or `Backspace`) to clear | `walk-rating-edited(kind, text)` | Adapter mirrors rating draft (`"1"`..`"5"` or `""`), refreshes `mood-value`/`energy-value` (`0..=5`) | Escape disengages focus / arms abort-confirm; unrated (`0`) records `None` |
| US-3/S2 | `review-walk-overlay.slint` `"Notes"` `MultiLineEditor` + Record button | Type free-form notes into `"Notes"` editor and click Record | `walk-notes-edited(text)` then `StateCommand::RecordReflection` | Adapter stores `walk.notes` and folds non-blank notes into `RecordReflection.text` alongside any prompt answers | All-blank prompts + blank notes triggers gentle end (`recorded: no`, no command) |
| US-3/S3 | `review-view.slint` T-15 inline editor `RatingScale` (Mood & Energy) | Open T-15 editor, select/clear Mood and Energy via `RatingScale`, click Commit | `reflection-editor-mood-edited(text)` / `reflection-editor-energy-edited(text)` then `StateCommand::UpdateReflection` | Adapter computes exact `Option<u8>` change mask and dispatches `UpdateReflection` | Cancel closes editor without dispatching; unchanged commit is no-op |

## 5. Interaction flows

```mermaid
flowchart LR
    TodayDue["Today: Review Due Card"] -->|US-1/S1| Entry["Walk: Entry (stage-title)"]
    Entry -->|US-1/S2| Inbox["Walk: Inbox (stage-title)"]
    Inbox -->|US-1/S2| Carry["Walk: CarryForward (stage-title)"]
    Carry -->|US-1/S2| Planner["Walk: Planner (stage-title)"]
    Carry -->|US-1/S2| Prompts["Walk: Prompts (RatingScale + Notes)"]
    Planner -->|US-1/S2| Prompts
    Prompts -->|US-3/S1, US-3/S2| Complete["Walk: Complete (stage-title)"]
    Complete -->|US-2/S1| TodayDone["Today: Review Done Card (desktop & kiosk)"]
```

```mermaid
stateDiagram-v2
    [*] --> Unrated: value = 0
    Unrated --> Rated: click(n) / key(1..5) / Right(1) / Left(5)
    Rated --> Rated: click(m != n) / key(m) / Left / Right
    Rated --> Unrated: click(n) / Backspace / Delete
```

## 6. Wiring inventory

| ID | Surface file | Widget | Callback | Adapter seam | ActionId | Commands | Row addressing | Journey steps | Test |
|---|---|---|---|---|---|---|---|---|---|
| W-1 | `crates/taskboard-ui-slint/ui/views/review-walk-overlay.slint` | `RoleText` (`stage-title`) | — | — | `ActionId::ReviewOpen` | — | — | US-1/S1, US-1/S2 | `review_walk_journeys.rs::us1_s1_s2_walk_stage_title_changes_per_stage` |
| W-2 | `crates/taskboard-ui-slint/ui/views/today-view.slint` | `ReviewCardBlock` (`card-done`) | `review-card-clicked` | `on_review_card_clicked` | `ActionId::ReviewOpen` | — | — | US-2/S1, US-2/S2 | `review_walk_journeys.rs::us2_s1_s2_today_review_card_shows_done_state_desktop_and_kiosk` |
| W-3 | `crates/taskboard-ui-slint/ui/views/review-walk-overlay.slint` | `RatingScale` (Mood & Energy) | `walk-rating-edited` | `on_walk_rating_edited` | `ActionId::ReviewRecord` | `StateCommand::RecordReflection` | — | US-3/S1 | `review_walk_journeys.rs::us3_s1_walk_rating_scale_select_toggle_and_record` |
| W-4 | `crates/taskboard-ui-slint/ui/views/review-walk-overlay.slint` | `MultiLineEditor` (Notes) | `walk-notes-edited` | `on_walk_notes_edited` | `ActionId::ReviewRecord` | `StateCommand::RecordReflection` | — | US-3/S2 | `review_walk_journeys.rs::us3_s2_walk_notes_editor_folds_into_reflection_text` |
| W-5 | `crates/taskboard-ui-slint/ui/views/review-view.slint` | `RatingScale` (T-15 Mood & Energy) | `reflection-editor-mood-edited` | `on_reflection_editor_mood_edited` | — | `StateCommand::UpdateReflection` | `ItemAddr::ReflectionRow` | US-3/S3 | `review_walk_journeys.rs::us3_s3_review_inline_editor_rating_scale_updates_entry` |

## 7. Command-contract delta

| Kind | Name | Payload sketch | Journeys |
|---|---|---|---|
| StateCommand | (none — unchanged) | Existing `RecordReflection` and `UpdateReflection` carry `text`, `mood`, `energy` verbatim. | US-2, US-3 |

## 8. Verification plan

- **Journey tests** (step-ID-named, in `crates/taskboard-ui-slint/tests/journeys/review_walk_journeys.rs`):
  - `us1_s1_s2_walk_stage_title_changes_per_stage`
  - `us2_s1_s2_today_review_card_shows_done_state_desktop_and_kiosk`
  - `us3_s1_walk_rating_scale_select_toggle_and_record`
  - `us3_s2_walk_notes_editor_folds_into_reflection_text`
  - `us3_s3_review_inline_editor_rating_scale_updates_entry`
  - Multi-step test bindings (`US-1/S2` and `US-2/S2` are verified in the paired `us1_s1_s2_*` and `us2_s1_s2_*` journey tests above):
    bound-test: US-1/S2 -> review_walk_journeys.rs::us1_s1_s2_walk_stage_title_changes_per_stage
    bound-test: US-2/S2 -> review_walk_journeys.rs::us2_s1_s2_today_review_card_shows_done_state_desktop_and_kiosk
- **Seam tests**: `on_walk_notes_edited`, `on_walk_rating_edited`, `on_reflection_editor_mood_edited`, `on_reflection_editor_energy_edited` covered by `seam_inventory.rs` and journey tests.
- **Fold/presentation tests**:
  - `taskboard_domain::reflection`: `compose_reflection_text_with_notes` (prompts only, notes only, both, all blank).
  - `presentation.rs`: `walk_stage_title` distinct across all 6 `WalkStage` variants; `review_card_state` returns `Due` vs `Done` cleanly.
- **Kiosk gates**: `us2_s1_s2_today_review_card_shows_done_state_desktop_and_kiosk` verifies kiosk shows `done` card when reviewed, hides `due` card when unreviewed, and never opens the walk.
- **Manual**: Stage 3 walkthrough verifies visual hierarchy of the stage heading vs date caption, circle legibility and pole alignment in `RatingScale` (light + dark themes), and `"Day review: done ✓"` card visual weight on Today view.

## 9. Definition of done

- [ ] `scripts/ux-coverage.sh .artifacts/plans/2026-12-03-batch3a2-day-review-polish-ux-plan.md --gate` exits 0
- [ ] Every P1 story's journey completes end-to-end including escapes
- [ ] Walkthrough protocol executed at stage 3; findings resolved or homed
- [ ] All matrix absences carry rulings; census updated
- [ ] Non-goals filed as backlog issues
