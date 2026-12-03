# [Plan] Implementation Plan — Batch 3a-2: Day Review Polish (`#1433`, `#1434`, `#1765`)

- **Date**: 2026-12-03
- **Origin**: `.artifacts/plans/2026-12-03-batch3a2-day-review-polish-ux-plan.md` (operator rulings 21a, 22a, Q40a)
- **Branch**: `feat/ui-batch3a2-day-review-polish`
- **Schema / Wire / `StateCommand` Impact**: **NONE.** `ReflectionEntry.text` already stores free-form reflection text; `ReflectionAttributes` already stores `mood: Option<Rating>` and `energy: Option<Rating>`; `review_due` / `live_entries()` already provide everything needed for the durable post-review indicator. Zero SQLite migration, zero files-sync wire change, zero `StateCommand` change.

---

## 1. Detailed Design by Work Item

### 1.1 `#1433` (Ruling 21a) — Distinct Activity Heading per Walk Stage

- **Domain / Presentation** (`crates/taskboard-ui-slint/src/presentation.rs`):
  - Keep existing `walk_header(cadence, reference)` (line 3427) and `walk_stage_header(stage, template)` (line 3450) untouched so existing callers and `scripts/mutation-accepted.txt` line numbers below line 3450 do not shift.
  - Add a new helper **at the end of the non-test section of `presentation.rs` (below line 8920, before `#[cfg(test)]`)** to avoid shifting any of the 40+ `presentation.rs` entries in `scripts/mutation-accepted.txt`:
    ```rust
    #[must_use]
    pub fn walk_stage_title(
        stage: crate::view_state::WalkStage,
        cadence: taskboard_domain::ReviewCadence,
        template: &taskboard_domain::ReflectionTemplate,
    ) -> String {
        match stage {
            WalkStage::Entry => "Start your day review".to_owned(),
            WalkStage::Inbox => "Triage your inbox".to_owned(),
            WalkStage::CarryForward => "Carry forward unfinished work".to_owned(),
            WalkStage::Planner => "Plan tomorrow".to_owned(),
            WalkStage::Prompts => match cadence {
                ReviewCadence::Day => "Reflect on your day".to_owned(),
                _ => template.name.to_owned(),
            },
            WalkStage::Complete => "Day review complete".to_owned(),
        }
    }
    ```
- **Slint Model & View** (`crates/taskboard-ui-slint/ui/views/review-walk-overlay.slint`):
  - Add `stage-title: string` to `export struct ReviewWalkModel` (around line 46, right after `header: string`).
  - In `ReviewWalkOverlay` header block (lines 175–193):
    - Render `root.model.stage-title` in `RoleText { role: Typography.display; }` as the main heading.
    - Render `root.model.header` (`"Review — {date}"`) in `RoleText { role: Typography.caption; text-color: Theme.text-secondary; }` directly below (or alongside `stage-position`) so the reviewed date stays visible without competing with the stage activity title.
    - Keep `StripRow` (`root.model.strip`) and `root.model.stage-position` intact.
- **Model Push** (`crates/taskboard-ui-slint/src/models.rs`):
  - Populate `stage_title: SharedString::from(presentation::walk_stage_title(stage, cadence, template))` when building `ReviewWalkModel`.

---

### 1.2 `#1434` (Ruling 22a) — Durable Post-Review Feedback Indicator

- **Presentation** (`crates/taskboard-ui-slint/src/presentation.rs`, added below line 8920 before `#[cfg(test)]`):
  - Add pure helper `review_done_day(reflection: &ReflectionState, calendar: DayCalendar, now: DateTime<Utc>) -> Option<NaiveDate>`:
    - Computes `latest_closed = calendar.today(now).pred_opt()?`.
    - Returns `Some(latest_closed)` iff `reflection.live_entries().any(|e| e.cadence == ReviewCadence::Day && e.day == latest_closed)`.
  - Add `review_done_title() -> &'static str` (`"Day review: done ✓"`), `review_done_body(day: NaiveDate) -> String` (e.g. `format!("{} reviewed.", review_day_phrase(day))`).
- **Model Push** (`crates/taskboard-ui-slint/src/models.rs`, lines 4027–4044):
  - Derive card state:
    1. If `review_done_day(&state.reflection, calendar, day.now)` is `Some(done_day)`:
       - **Both desktop and kiosk**: `review_card_visible = true`, `review_card_done = true`, `review_card_title = review_done_title()`, `review_card_body = review_done_body(done_day)`, `review_card_action = ""`.
    2. Else if `!kiosk` and `review_due(&state.reflection, calendar, day.now)` is `Some(due)`:
       - **Desktop only**: `review_card_visible = true`, `review_card_done = false`, existing due title/body/action.
    3. Else:
       - `review_card_visible = false`, `review_card_done = false`.
- **Slint Properties & View**:
  - `crates/taskboard-ui-slint/ui/app-window.slint` (around line 567): add `in-out property <bool> review-card-done: false;` and forward `review-card-done: root.review-card-done;` to `TodayView` (around line 818).
  - `crates/taskboard-ui-slint/ui/views/today-view.slint`:
    - Add `in property <bool> review-card-done;` to `TodayView` (around line 568) and forward `card-done: root.review-card-done;` to both `ReviewCardBlock` mounts (lines 784 and 883).
    - Update `ReviewCardBlock` (lines 403–437):
      - Add `in property <bool> card-done: false;`.
      - When `card-done` is `true`: use `Semantic.success` (or muted `Theme.border-subtle` + `Semantic.success` title) instead of `Semantic.focus-ring`, gate `TouchArea { enabled: !root.card-done; clicked => { if (!root.card-done) { root.card-clicked(); } } }`, and set `accessible-role: root.card-done ? AccessibleRole.text : AccessibleRole.button`.

---

### 1.3 `#1765` (Ruling Q40a) — Reusable `RatingScale` Widget + Optional `"Notes"` `MultiLineEditor`

#### A. New Reusable Widget: `crates/taskboard-ui-slint/ui/widgets/rating-scale.slint`
- `export component RatingScale inherits FocusScope`:
  - **Properties**:
    - `in property <string> caption;`
    - `in property <string> low-label;`
    - `in property <string> high-label;`
    - `in property <int> value: 0;` (`0` = unrated, `1..=5` = rated)
    - `in property <bool> enabled: true;`
    - `callback rated(int);`
  - **Layout**:
    - `VerticalLayout` with `spacing: Theme.space-1`, `vertical-stretch: 0`:
      1. Caption row (`RoleText { role: Typography.caption; text: root.caption; }`).
      2. 5-circle row (`HorizontalLayout { spacing: Theme.space-2; }`) with 5 clickable numbered circles (`1`..`5`):
         - Each circle is a `Rectangle` with `width: 28px * Theme.base-scale`, `height: 28px * Theme.base-scale`, `border-radius: 14px * Theme.base-scale`, `border-width: 1px`, active fill `Semantic.accent` / `Theme.accent` with inverse text, inactive `Theme.surface` with `Theme.border` and `Theme.text-primary`.
         - Clicking circle `n` emits `root.rated(root.value == n ? 0 : n)` when `root.enabled`.
      3. Pole labels row (`HorizontalLayout`): `low-label` left-aligned, spacer (`horizontal-stretch: 1`), `high-label` right-aligned, both `Typography.caption` + `Theme.text-secondary`.
  - **Keyboard handling (`key-pressed(event)`)**:
    - Guarded by `if (!root.enabled) { return reject; }`.
    - `Key.LeftArrow`: if `value <= 1` emit `1` (or if `0`, emit `5`), else `value - 1`; return `accept`.
    - `Key.RightArrow`: if `value >= 5` emit `5`, else `value + 1` (if `0`, emit `1`); return `accept`.
    - `"1"`..`"5"`: emit `root.value == n ? 0 : n`; return `accept`.
    - `Key.Backspace` / `Key.Delete`: emit `0`; return `accept`.
  - **Accessibility**:
    - `accessible-role: AccessibleRole.slider;`
    - `accessible-label: root.caption;`
    - `accessible-value: root.value == 0 ? "unrated" : "" + root.value;`
    - `accessible-value-minimum: 0;` / `accessible-value-maximum: 5;` / `accessible-value-step: 1;`
    - `accessible-action-increment => { if (root.enabled && root.value < 5) { root.rated(root.value + 1); } }`
    - `accessible-action-decrement => { if (root.enabled && root.value > 0) { root.rated(root.value - 1); } }`

#### B. Mount 1: Day Review Walk Prompts Stage (`review-walk-overlay.slint`)
- Import `{ RatingScale } from "../widgets/rating-scale.slint";`.
- Add `in property <int> mood-value: 0;`, `in property <int> energy-value: 0;`, `in property <string> notes-seed;`, and `callback notes-edited(string);` on `ReviewWalkOverlay` (and forward from `AppWindow` as `walk-mood-value`, `walk-energy-value`, `walk-notes-seed`, `walk-notes-edited(string)`).
- Replace the two `TextField`s at lines 249–268 with:
  ```slint
  if (root.model.stage-kind == 2): HorizontalLayout {
      vertical-stretch: 0;
      spacing: Theme.space-3;
      RatingScale {
          horizontal-stretch: 1;
          caption: "Mood";
          low-label: "1 = Low";
          high-label: "5 = High";
          value: root.mood-value;
          rated(v) => { root.walk-rating-edited(0, v == 0 ? "" : "" + v); }
      }
      RatingScale {
          horizontal-stretch: 1;
          caption: "Energy";
          low-label: "1 = Exhausted";
          high-label: "5 = Energised";
          value: root.energy-value;
          rated(v) => { root.walk-rating-edited(1, v == 0 ? "" : "" + v); }
      }
  }
  ```
- Directly below the curated prompt `rows-clip` (or inside `stage-kind == 2` above the rating row), mount the optional `"Notes"` `MultiLineEditor`:
  ```slint
  if (root.model.stage-kind == 2): VerticalLayout {
      vertical-stretch: 0;
      spacing: Theme.space-1;
      RoleText {
          vertical-stretch: 0;
          role: Typography.caption;
          text: "Notes (optional)";
      }
      MultiLineEditor {
          vertical-stretch: 0;
          height: Theme.space-6 * 3;
          editing: true;
          text: root.notes-seed;
          initial-text: root.notes-seed;
          label: "Notes";
          edited(text) => root.notes-edited(text);
      }
  }
  ```

#### C. Mount 2: Review View T-15 Inline Editor (`review-view.slint`)
- Import `{ RatingScale } from "../widgets/rating-scale.slint";`.
- Add `in property <int> reflection-editor-mood-value: 0;` and `in property <int> reflection-editor-energy-value: 0;` on `ReviewView` and `AppWindow` (populated in `adapter/settings.rs` from `reflection_mood_draft` / `reflection_energy_draft`).
- Replace `reflection-mood-field` and `reflection-energy-field` (lines 551–571) with two `RatingScale` instances using the exact same captions (`"Mood"`, `"Energy"`) and pole labels (`"1 = Low"` / `"5 = High"`, `"1 = Exhausted"` / `"5 = Energised"`), forwarding `rated(v) => { root.reflection-editor-mood-edited(v == 0 ? "" : "" + v); }` and `rated(v) => { root.reflection-editor-energy-edited(v == 0 ? "" : "" + v); }`.

#### D. Domain & Adapter Notes Folding (`taskboard-domain/src/reflection.rs`, `view_state.rs`, `adapter/walk.rs`, `adapter/seams/review.rs`)
- `taskboard-domain/src/reflection.rs`:
  - Add `pub fn compose_reflection_text_with_notes(template: &ReflectionTemplate, answers: &[String], notes: &str) -> String`:
    - Starts with `compose_reflection_text(template, answers)`.
    - If `!notes.trim().is_empty()`, appends `format!("Notes\n{}", notes.trim())` separated by `"\n\n"` (or returns it alone when prompt answers are all blank).
    - Existing `compose_reflection_text` remains unchanged for backwards compatibility.
- `crates/taskboard-ui-slint/src/view_state.rs`:
  - Add `pub notes: String` to `ReviewWalkState` (initialized to `String::new()`, cleared on walk close/reset). **Important**: add the field cleanly without shifting `ViewState::switch_plan_pane` at line 1912 if `ReviewWalkState` is above it — if `ReviewWalkState` is above line 1912, update line 212 of `scripts/mutation-accepted.txt` by the exact line delta!
- `crates/taskboard-ui-slint/src/adapter/seams/review.rs`:
  - Install seam `window.on_walk_notes_edited` (`// slint: walk-notes-edited`) storing `walk.notes = text.to_string()`.
- `crates/taskboard-ui-slint/src/adapter/walk.rs` (lines 364–375):
  - Read `notes` from `self.view_state.walk()` alongside `answers` and call `taskboard_domain::compose_reflection_text_with_notes(template, &answers, &notes)`.
  - If `text.is_empty()` (both prompts and notes blank), keep the existing gentle-end path.

---

## 2. Structural Inventory & Mutation-Accepted Audit

1. **`widget_policy_inventory.rs`**:
   - `RatingScale` lives in `crates/taskboard-ui-slint/ui/widgets/rating-scale.slint` (the sanctioned widgets directory) and is reused across both `review-walk-overlay.slint` and `review-view.slint`. No bare `TouchArea` is added to any view file.
2. **`ui_purity_inventory.rs`**:
   - Zero business logic in Slint; `stage-title`, `review-card-done`, `mood-value`, `energy-value` are all pushed from Rust.
3. **`view_mount_inventory.rs` & `seam_inventory.rs`**:
   - New callback `walk-notes-edited` on `AppWindow` is paired with `install_seam!(window: window.on_walk_notes_edited, ... // slint: walk-notes-edited)` in `adapter/seams/review.rs`.
   - Existing callbacks `walk-rating-edited`, `reflection-editor-mood-edited`, `reflection-editor-energy-edited` keep their exact names and signatures.
4. **`scripts/mutation-accepted.txt` line-shift audit**:
   - **`presentation.rs`**: Adding `walk_stage_title`, `review_done_day`, `review_done_title`, `review_done_body` **below line 8920** (after `habit_month_flipped`, before `#[cfg(test)]`) shifts **zero** existing `presentation.rs` entries in `scripts/mutation-accepted.txt`.
   - **`view_state.rs`**: Line 212 of `scripts/mutation-accepted.txt` pins `view_state.rs:1912:72: replace + with - in ViewState::switch_plan_pane`. Adding `pub notes: String` to `ReviewWalkState` (which is above line 1912) will shift line 1912 down by the exact number of lines added (+1 or +2). Stage 2 MUST update that line number in `scripts/mutation-accepted.txt` and verify.

---

## 3. Golden PNG Impact Analysis

- **Expected to update**:
  - `crates/taskboard-ui-slint/tests/goldens/review-walk-1.0-600.png`
  - `crates/taskboard-ui-slint/tests/goldens/review-walk-1.0-1000.png`
  - `crates/taskboard-ui-slint/tests/goldens/review-walk-1.0-1500.png`
  (Because `#1433` promotes the stage activity heading into the main display header of `ReviewWalkOverlay`.)
- **Expected NOT to change** (verify during Stage 2):
  - `today-*.png` and `kiosk-today-*.png` (their fixtures have no live `Day` reflection for `latest_closed`, so `review-card-done` is `false`).
  - `review-ledger-1.0-1000.png` (T-15 inline editor is closed in the default ledger golden).

---

## 4. TDD Implementation Order (Stage 2)

1. **Domain unit tests & implementation** (`taskboard-domain/src/reflection.rs`):
   - Write unit tests for `compose_reflection_text_with_notes` (prompts only, notes only, both, all blank).
   - Implement `compose_reflection_text_with_notes`.
2. **Presentation unit tests & implementation** (`crates/taskboard-ui-slint/src/presentation.rs`):
   - Write unit tests for `walk_stage_title` (distinct non-empty title per `WalkStage`) and `review_done_day` (live Day entry matches `latest_closed`, tombstoned ignored, wrong cadence ignored).
   - Implement both below line 8920.
3. **Reusable `RatingScale` widget** (`crates/taskboard-ui-slint/ui/widgets/rating-scale.slint`):
   - Create `RatingScale` with 5 clickable circles, caption, pole labels, keyboard parity, and accessibility attributes.
4. **Wire `ReviewWalkOverlay`, `ReviewView`, `TodayView`, `AppWindow`, `view_state.rs`, `models.rs`, `adapter/walk.rs`, `adapter/settings.rs`, `adapter/seams/review.rs`**.
5. **Update `scripts/mutation-accepted.txt`** for any `view_state.rs` line shift.
6. **Journey tests** (`crates/taskboard-ui-slint/tests/journeys/review_walk_journeys.rs`):
   - Add the 5 step-ID-named journey tests from UX plan §8.
7. **Update affected golden PNGs** (`review-walk-*.png`) if pixel-diffed.
8. **Verification gates** (all cargo commands through `scripts/memory-gate.sh`):
   - `scripts/ux-coverage.sh .artifacts/plans/2026-12-03-batch3a2-day-review-polish-ux-plan.md --gate`
   - `scripts/memory-gate.sh cargo nextest run -p taskboard-domain -p taskboard-ui-slint`
   - Pre-commit hooks clean on commit.
