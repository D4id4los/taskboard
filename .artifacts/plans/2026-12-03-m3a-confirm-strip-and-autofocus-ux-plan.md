# [Plan] UX Journey Plan — Medium Batch M3a: Unified `ConfirmStrip` + Window-Level Board-Delete Chrome (`#1463`, `#1777`) & `TippedField.autofocus` + `TaskView` Conditional Mounts (`#1464`, `#1576`)

<!--
Copy of `.artifacts/templates/ux-journey-plan.md` (the guidance comment
STAYS in the copy per the template's law). Sections 2, 4, 6, 7 use the
fixed table headers AND fixed level-2 heading titles —
scripts/ux-coverage.sh parses them. Step IDs are greppable tokens;
tests embed them in snake_case (US-81/S1 -> us81_s1). The story
numbering starts at US-81 deliberately: bands below US-80 are occupied
by earlier plans (ambient hits would read AMBIGUOUS at the gate —
docs/ux_planning.org §2.3). Cells avoid `|`.
-->

- **Date**: 2026-12-03
- **Kind**: UX journey plan — user stories, journeys, flows, wiring contract for Medium Batch M3a (`#1463` + `#1777` unified `ConfirmStrip` and window-level board-delete confirmation chrome; `#1464` + `#1576` `TippedField.autofocus` forwarding and `TaskView` conditional `if`-mount sweep). No implementation decisions beyond the command contract.
- **Origin**: Operator rulings **44b** (`#1463` unified `ConfirmStrip` with danger message tint + dynamic `min-height`, absorbing `#1777` window-level board-delete/redo confirmation chrome) and **45b** (`#1464` + `#1576` `TippedField.autofocus` forwarding defaulting to `false` + 8 `task-view.slint` `if`-mount conversions, leaving `section-header.slint` and `done-box` `visible:`-gated with accurate comments), 2026-12-03. Prior art: `.artifacts/reports/2026-11-25-ui-ux-design-report.md` (F-6, F-7), `.artifacts/plans/2026-11-28-ui-clip-fix-waves-plan.md` (D3), `.artifacts/plans/2026-12-02-batch2a-undo-tracking-polish-ux-plan.md` (US-51), commit `a965f833` (`#1712` Snooze autofocus fix).
- **Status**: ACCEPTED — dispatch may chunk from it
- **Surfaces touched**: `crates/taskboard-ui-slint/ui/widgets/confirm-strip.slint`, `crates/taskboard-ui-slint/ui/widgets/tipped-field.slint`, `crates/taskboard-ui-slint/ui/widgets/section-header.slint`, `crates/taskboard-ui-slint/ui/app-window.slint`, `crates/taskboard-ui-slint/ui/views/board-view.slint`, `crates/taskboard-ui-slint/ui/views/review-view.slint`, `crates/taskboard-ui-slint/ui/views/settings-view.slint`, `crates/taskboard-ui-slint/ui/views/task-view.slint`, `crates/taskboard-ui-slint/ui/compositions/recur-editor.slint`, `crates/taskboard-ui-slint/ui/compositions/habits.slint`, `crates/taskboard-ui-slint/ui/compositions/track-entries.slint`, `crates/taskboard-ui-slint/ui/compositions/labels-overlay.slint`, `crates/taskboard-ui-slint/ui/compositions/board-ceremony-letter.slint`, `crates/taskboard-ui-slint/ui/compositions/status-panel.slint`, `crates/taskboard-ui-slint/ui/compositions/due-editor.slint`, `crates/taskboard-ui-slint/ui/compositions/rule-list.slint`, `crates/taskboard-ui-slint/ui/compositions/export-dialog.slint`
- **Platform scope**: both (US-81/US-82 desktop confirmation flows — kiosk gates already prevent arming destructive actions, except read-only chrome where nothing arms; US-83/US-84 desktop keyboard/editor flows — kiosk renders read-only `TaskView` where the habit editor is unmountable and task-only `if` mounts render cleanly with zero dead bands)

## 1. Scope & goals

Four tracked UI defects close in one coherent polish batch with zero domain/storage/wire changes:

1. **Window-level board-delete & redo confirmation strip (`#1777`, absorbed into ruling 44b)**: today `board-delete-armed` mounts ONLY inside `BoardView` (`board-view.slint:174`). When a user triggers `Flow::ConfirmBoardDeleteRedo` from Today, Review, or TaskDetail (either via bare `AppRedo` or by picking a `DeleteBoard` branch row in `UndoBranchPicker`), `AppWindow.board-delete-armed` turns `true` while NO confirmation strip renders on screen until the user navigates to Board (or blindly presses Escape). Lifting the board-delete `ConfirmStrip` to window chrome in `AppWindow` (directly below `Toolbar`) makes the danger-tinted consequence prompt and Confirm/Cancel affordances immediately visible and clickable regardless of the active view, while Escape cancels in place without leaving the active view.
2. **One unified `ConfirmStrip` primitive across every armed-confirm anatomy (`#1463`, ruling 44b)**: today 4 sites use `ConfirmStrip` while 16 additional armed-confirm strips are hand-rolled across 3 divergent anatomies (bare `HorizontalLayout` + `IconButton`s, `TextButton`-pair strips in Settings/Status, and fixed-height bordered hover-rects with word-wrapping text in Habits/TrackEntries/LabelsOverlay — where `labels-overlay` even rendered a destructive delete caption in secondary grey instead of danger red, and every framed restore strip pinned a fixed `height: Theme.space-5 + Theme.space-2` that clips multi-line wraps). Growing `ConfirmStrip` with `shape: ConfirmStripShape` (`inline` / `framed`), `button-style: ConfirmButtonStyle` (`icon` / `text`), `confirm-enabled`, `confirm-visible`, `confirm-description`, `cancel-description`, consistent **danger message tint** (`Semantic.danger` for every `destructive: true` strip), and **dynamic `min-height`** (`max(Theme.space-5 + Theme.space-2, strip.preferred-height)` for `framed`) retires all 16 hand-rolled copies behind the single L1 primitive — closing the anti-ad-hoc law's largest standing violation (`docs/widget_interactions.org`).
3. **`TippedField.autofocus` forwarding defaulting to `false` (`#1464` + `#1576`, ruling 45b)**: `TippedField` previously omitted `autofocus`, silently inheriting `TextField`'s `autofocus: true` default. Any `TippedField` mounted conditionally (or inside a multi-field form such as `RuleList`, `RecurEditor`, or `ExportDialog`) immediately stole Slint focus on mount, incrementing `EditingFacts.text-focus-count` and breaking the task-detail keyboard control ladder (`#1576`) or landing focus on the last field (`ExportDialog` "Destination file"). Adding `in property <bool> autofocus: false;` on `TippedField` forwarded to its inner `TextField` makes non-theft the safe default; single-field inline prompts (`TaskView` `title-field` and `pause-field`, `DueEditor` `due-field`, `HabitsSection` `pause-field`) explicitly opt in with `autofocus: true`.
4. **Completing the `TaskView` §5 `visible:` → `if` sweep (`#1464` + `#1576`, ruling 45b)**: with `TippedField.autofocus: false` (covering `RuleList::custom-field`) and explicit `autofocus: false` on `TaskView::effort-field`, all 8 deferred `task-view.slint` sites (`nudge-preview` + the 7 `!root.task.is-habit` task-only rows: header, metadata, priority, effort, tracked-time, `RuleList`, `description-section`) convert cleanly from `visible:` to `if` mounts without breaking the task-detail keyboard control ladder, `F2` title-edit walk, or chord journeys — reclaiming the compounding dead vertical column on the habit-editor variant (`#1430`) and replacing root-level bindings to conditionally-mounted children with push-edge mirrors. Per ruling 45b, `ui/widgets/section-header.slint` (`count-role`/`awaiting-badge`) and `ui/views/task-view.slint` (`done-box`) stay `visible:`-gated with accurate comments documenting Slint 1.18.1's `HorizontalLayout` slot reservation and their observation/alignment contracts.

**Non-goals** (each with a home):
- Changing `TextField`'s own default `autofocus: true` across non-tipped single-line create/rename fields (`board-create`, `stack-create`, `capture`, `search-palette`) — those single-field mounts depend on `autofocus: true`; only `TippedField` defaults to `false` and `effort-field` opts out explicitly. Home: stays as-is; no issue needed.
- An automated source-scan lint enforcing "no armed-confirm triple outside `ui/widgets/confirm-strip.slint`" (`2026-11-25-ui-ux-design-report.md` §5 mechanisation candidate) — follow-up inventory work, out of scope for M3a. Home: backlog issue on demand; none filed here.
- Moving `BoardCeremonyLetter` (BoardArchive / BoardReset / BoardReconcile) to window-level chrome — ceremony verbs are Board-context actions only (cannot be armed from Today/Review/TaskDetail unlike `ConfirmBoardDeleteRedo` via `AppRedo`/`UndoBranchPicker`), so `BoardCeremonyLetter` stays inside `BoardView` while delegating its inner strip to `ConfirmStrip`. Home: stays as-is (R-2 below).
- Converting `track-entries.slint:423` two-click trash icon (`DeleteTimeEntry` single-button arm-on-first-click, confirm-on-second-click) into a separate strip — that row intentionally uses the two-click icon-button confirmation grammar (D-TS5), not a strip. Home: stays as-is.
- Any new `StateCommand`, `UiRequest`, `ActionId`, SQLite schema, or sync wire change — zero backend/domain delta in this batch. Home: none.

## 2. Capability × surface matrix

<!-- Rows: every verb on every entity this feature touches — CREATE VERBS
ENUMERATED BY DEFAULT. Cells: D display, E edit, C create, X remove +
story ID. "—" = deliberately absent; every "—" on a core verb needs a
ruling below. Platform-qualify where kiosk differs: "E (desktop)".
Header row is a parser contract — do not rename or reorder columns. -->

| Capability | Board | TaskDetail | Today | Review | Settings | Capture | CLI |
|---|---|---|---|---|---|---|---|
| board.delete-confirm-chrome | X (desktop) — US-81/S1, US-81/S2 | X (desktop) — US-81/S1, US-81/S2 | X (desktop) — US-81/S1, US-81/S2 | X (desktop) — US-81/S1, US-81/S2 | X (desktop) — US-81/S1, US-81/S2 | — (R-1) | — (R-3) |
| confirm-strip.unified-anatomy | X/E (desktop) — US-82/S1, US-82/S3 | X/E (desktop) — US-82/S1, US-82/S2, US-82/S3 | X/E (desktop) — US-82/S1, US-82/S2, US-82/S3 | X (desktop) — US-82/S1, US-82/S3 | X/E/C (desktop) — US-82/S1, US-82/S3 | — (R-1) | — (R-3) |
| tipped-field.autofocus-control | — (R-4) | E (desktop) — US-83/S1, US-83/S2 | E (desktop) — US-83/S2 | — (R-4) | E (desktop, ExportDialog) — US-83/S1 | — (R-4) | — (R-3) |
| task-detail.conditional-row-mount | — (R-5) | D/E — US-84/S1, US-84/S2, US-84/S3 | D (SectionHeader comment) — US-84/S3 | — (R-5) | — (R-5) | — (R-5) | — (R-3) |

**Rulings** (every deliberate absence):

| ID | Ruling | Reason | Home |
|---|---|---|---|
| R-1 | Capture overlay mounts no `ConfirmStrip` | Capture is a single-field quick-add modal (`Flow::Capture`) with no irreversible or armed-confirm verb; opening Capture settles any open `ConfirmDelete` / `ConfirmBoardDeleteRedo` flow before mounting (resolve matrix `(_, BeginCapture) => Replace`). | — (structural, no backlog) |
| R-2 | `BoardCeremonyLetter` stays in `BoardView` while delegating to `ConfirmStrip` | Archive/Reset/Reconcile are Board-context ceremonies and cannot be armed from Today, Review, or TaskDetail; only `board-delete-armed` (`ConfirmBoardDeleteRedo` via global `AppRedo`/`UndoBranchPicker`) arms cross-view and therefore lifts to `AppWindow` chrome (`#1777`). | — (ruling 44b + `#1777`) |
| R-3 | CLI has no GUI confirmation strip, `TippedField`, or Slint conditional-mount surface | Pure GUI presentation/widget polish batch; CLI confirmation flags and command grammar are untouched. | — (structural, no backlog) |
| R-4 | Board, Review, and Capture host no `TippedField` instances | Every `TippedField` consumer lives in `TaskView`, `RuleList`, `DueEditor`, `RecurEditor`, `HabitsSection` (Today), and `ExportDialog` (reachable from Settings/menu). Bare single-line `TextField`s on Board/Capture/Palette keep their existing `autofocus: true` contract. | — (structural, no backlog) |
| R-5 | The 8 `TaskView` conditional-mount conversions apply only to `TaskView` (plus `SectionHeader` comment in `ui/widgets/`) | Today's empty-section header, `ActionMenu`'s quick-bar delegate, and `SearchPalette`'s captions already landed in commit `b8978e50` (`#1464` phase 1); M3a completes the remaining task-view half deferred to `#1576` and documents the two kept `visible:` sites per ruling 45b. | — (ruling 45b, `#1464` + `#1576`) |
| R-6 | Kiosk posture never arms destructive confirmation strips and never mounts the habit editor | Existing kiosk gates block `BoardDelete`, `AppRedo`, `UndoBranchPicker`, Settings destructive mutations, and `HabitEdit`; `TaskView` on kiosk stays read-only (`is-habit == false`) where the 7 task-only `if` mounts render cleanly with zero dead bands. | — (standing kiosk law) |

## 3. User stories

### US-81 — Window-level board-delete & redo confirmation strip is visible from any view

- **Story**: When I trigger a board-delete redo (`AppRedo` or choosing a `DeleteBoard` branch row in `UndoBranchPicker`) while viewing Today, Review, TaskDetail, Settings, or Board, I want the board-delete confirmation strip to appear immediately in window chrome so I can see which board will be deleted and confirm or cancel without navigating to Board first.
- **Platforms**: desktop (kiosk blocks board delete and undo/redo — R-6)
- **Entry points**: `ActionId::AppRedo` when the redo head is a `DeleteBoard` entry; picking a `DeleteBoard` branch row in `UndoBranchPicker` (pointer click or `MenuInvoke`); `ActionId::BoardDelete` on Board; clicking `"Confirm delete board"` / `"Cancel delete board"` on the window-level `ConfirmStrip`; pressing `ActionId::BoardDelete` (repeat stroke) or raw `Escape`
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given `View::Today`, `View::Review`, or `View::TaskDetail` is active and `Flow::ConfirmBoardDeleteRedo` is armed (via `UndoBranchPicker` or bare `AppRedo`), When layout settles, Then the window-level `ConfirmStrip` is mounted directly below `Toolbar` with both `"Confirm delete board"` and `"Cancel delete board"` buttons present and clickable in the accessibility tree — verified by journey test (`us81_s1`).
  - AC-2: Given the window-level `ConfirmStrip` is mounted on Today, Review, TaskDetail, or Board, When the user clicks `"Confirm delete board"` (or invokes `board-delete-strip-confirmed`), Then the exact consented command (`StateCommand::RedoTo { target, consent: ForEntry(target) }`, `StateCommand::Redo { consent: ForEntry(entry) }`, or `StateCommand::DeleteBoard`) dispatches once and the strip unmounts — verified by journey test (`us81_s2`).
  - AC-3: Given the window-level `ConfirmStrip` is mounted on Today, Review, or TaskDetail, When the user clicks `"Cancel delete board"` or presses raw `Escape`, Then zero `StateCommand`s dispatch, `board-delete-armed` becomes `false`, the strip unmounts, and `current-view` stays unchanged — verified by journey test (`us81_s2`).

### US-82 — Every armed-confirm strip shares one `ConfirmStrip` primitive with danger message tint and dynamic `min-height`

- **Story**: As a desktop user arming any destructive or non-destructive two-step action across Board, TaskDetail, Today, Review, Settings, Status, or overlays, I want every confirmation strip to share one consistent visual and interaction grammar — danger-tinted consequence copy for destructive actions and non-clipping dynamic height for wrapped framed strips — so consequences are never visually muted or truncated.
- **Platforms**: desktop (kiosk blocks mutating arms — R-6)
- **Entry points**: every armed-confirm trigger across `AppWindow` (board delete/redo), `BoardView` (multi-delete, `BoardCeremonyLetter`), `BoardLayout` (stack delete), `ReviewView` (journal delete), `RecurEditor` (stop repeating), `SettingsView` (remove connection, Stop-Sync, disconnect remote, create-and-bind local copy), `StatusPanel` (remediation), `HabitsSection` (restore / restore all), `TrackEntriesPanel` (restore entry), `LabelsPanel` (delete label, restore / restore all), `RuleList` (clear all), `TaskView` (recur convert), `TimersSection` (remove break rule)
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given `ConfirmStrip` with `destructive: true` in either `ConfirmStripShape.inline` or `ConfirmStripShape.framed`, Then `message-color-out == Semantic.danger` and `confirm-color-out == Semantic.danger` (and framed `border-color-out == Semantic.danger`); with `destructive: false`, `message-color-out == Theme.text-secondary` and `confirm-color-out == Semantic.success` (and framed `border-color-out == Semantic.focus-ring`) — verified by probe (`us82_s1`).
  - AC-2: Given a `ConfirmStrip` with `shape: ConfirmStripShape.framed` carrying a long multi-line consequence message at narrow width, Then `wrapping-out == true` and `strip-min-height-out > Theme.space-5 + Theme.space-2` (dynamic `min-height` grows with wrapped text height instead of clipping at the old fixed `space-5 + space-2` cap) — verified by probe (`us82_s2`).
  - AC-3: Given `ConfirmStrip` with `button-style: ConfirmButtonStyle.text` (Settings / Status strips) and `confirm-enabled` / `confirm-visible` knobs (`BoardCeremonyLetter` pending mode), Then disabled confirm refuses clicks while Cancel stays active, and every migrated call site's confirm/cancel seams route their exact existing commands/disarms with zero hand-rolled strip copies remaining outside `ui/widgets/confirm-strip.slint` — verified by probe + journey test (`us82_s3`).

### US-83 — `TippedField.autofocus` defaults to `false` and forwards explicit opt-in

- **Story**: As a keyboard user navigating TaskDetail, RecurEditor, ExportDialog, or the habit editor, I want tipped input fields to never steal keyboard focus merely by mounting, while explicitly opened single-field prompts still receive immediate focus so I can type right away.
- **Platforms**: desktop (kiosk has no interactive edit prompts — R-6)
- **Entry points**: mounting `TaskView` (which mounts `RuleList::custom-field` and `TaskView::effort-field`), opening `RecurEditor` (6 branch `TippedField`s), opening `ExportDialog` (5 filter/destination `TippedField`s), opening `TaskView` title edit (`F2`) / recur pause (`Ctrl+Shift+y`) / `DueEditor` / `HabitsSection` pause
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given a `TippedField` instantiated with default properties (`autofocus` omitted, defaulting to `false`), When mounted, Then `focused == false` and `EditingFacts.text-focus-count` is NOT incremented; opening `TaskView`, `RecurEditor`, or `ExportDialog` leaves no unintended `TippedField` focused — verified by probe + journey test (`us83_s1`).
  - AC-2: Given a `TippedField` instantiated with `autofocus: true` (`TaskView::title-field`, `TaskView::pause-field`, `DueEditor::due-field`, `HabitsSection::pause-field`), When mounted, Then `focused == true` immediately on open and typing/Return/Escape works verbatim — verified by probe + journey test (`us83_s2`).

### US-84 — `TaskView` conditional `if` mounts reclaim habit-editor dead space and preserve the task-detail keyboard control ladder

- **Story**: When I open a habit in the shared `TaskView` editor, I want zero dead vertical bands from hidden task-only rows or a hidden nudge preview, and when I open a regular task, I want the task-detail keyboard control ladder, chord shortcuts, and overlay geometry anchors to keep working reliably.
- **Platforms**: both (habit editor is desktop-only; task variant renders on both desktop and kiosk)
- **Entry points**: opening a habit in `TaskView` (`ActionId::HabitEdit`, `HabitScheduleEdit`, `HabitReminderEdit`); opening a task in `TaskView` (`ActionId::TaskEdit`) and using `F2` title edit, rule-cursor arm/disarm (`Ctrl+Shift+a`), series pause/resume (`Ctrl+Shift+y` / `Ctrl+Shift+w`), tracker kind toggle, due/scheduled editor overlay, and `SectionHeader` on Today
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given `TaskView` mounted in habit mode (`is-habit == true`, `nudge-preview.visible == false`), Then none of the 7 task-only rows (`task-header-row`, `metadata-row`, `priority-row`, `effort-row`, `tracked-row`, `rule-list`, `description-section`) nor `nudge-preview` instantiate in the Slint element tree, and `detail-page-content-height` shrinks accordingly — verified by `gating_mount_probe` (`us84_s1`).
  - AC-2: Given `TaskView` mounted in task mode (`is-habit == false`), Then all 7 task-only rows mount with non-zero geometry pushed through `stack-rect-*` / `state-rect-*` / `effort-rect-*` / `description-rect-*` and `DatePickerFacts`, `EditingFacts.text-focus-count == 0` on open (neither `effort-field` nor `RuleList::custom-field` steals focus), and the `#1576` chord/walk regression set (`us10_s1`, `us11_s1`, `us11_s2`, `us12_s1`, `us1_s2`, `the_text_field_keeps_its_layout_cell_while_text_grows`) passes green — verified by `gating_mount_probe` + journey test (`us84_s2`).
  - AC-3: `SectionHeader` (`ui/widgets/section-header.slint`) and `TaskView::done-box` (`ui/views/task-view.slint`) remain `visible:`-gated with accurate comments per ruling 45b, `SectionHeader` probe assertions stay green, and `widget_policy_inventory.rs` records exactly `7` `visible:` matches in `views/task-view.slint` (down from `15`) — verified by structural inventory + probe (`us84_s3`).

## 4. Journey specs

### US-81 — Window-level board-delete & redo confirmation strip

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-81/S1 | `AppWindow` window chrome directly below `Toolbar` (`board-delete-confirm-strip`) on Today, Review, or TaskDetail | trigger `AppRedo` (with `DeleteBoard` redo head) or pick a `DeleteBoard` branch row in `UndoBranchPicker` | — display only (arming `Flow::ConfirmBoardDeleteRedo` dispatches zero commands) | `board-delete-armed` flips `true`; window-level `ConfirmStrip` mounts immediately below `Toolbar` with danger-tinted consequence caption naming the target board plus `"Confirm delete board"` and `"Cancel delete board"` buttons | if the target board is already deleted or missing, arming is an inert no-op and no strip mounts |
| US-81/S2 | Window-level `ConfirmStrip` (`"Confirm delete board"` / `"Cancel delete board"`, or `ActionId::BoardDelete` / raw `Escape`) | click `"Confirm delete board"` (or click `"Cancel delete board"` / press raw `Escape`) from Today, Review, TaskDetail, or Board | `StateCommand::RedoTo` / `StateCommand::Redo` / `StateCommand::DeleteBoard` on confirm; — on cancel/Escape | confirm dispatches exact consented command once and unmounts strip; cancel or raw `Escape` disarms with zero commands, unmounts strip, and keeps `current-view` unchanged | foreign flow settle or stale board reconcile disarms without dispatching |

### US-82 — Unified `ConfirmStrip` anatomy with danger message tint and dynamic `min-height`

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-82/S1 | `ConfirmStrip` (`ui/widgets/confirm-strip.slint`) in `inline` and `framed` shapes, `destructive: true` and `false` | arm destructive strip (e.g. label delete, board multi-delete, review journal delete, settings remove/stop/disconnect) or non-destructive strip (recur detach, restore habit/entry/label, settings create) | — display only (presentation grammar on mount) | `destructive: true` paints `Semantic.danger` message + danger confirm icon / framed danger border; `destructive: false` paints `Theme.text-secondary` message + `Tone.success` confirm / framed `Semantic.focus-ring` border | consumer `if (armed)` gate unmounts strip cleanly when disarmed |
| US-82/S2 | Framed `ConfirmStrip` (`ConfirmStripShape.framed`) with long wrapped consequence text at narrow width | arm restore or label-delete strip with a long title | — display only (layout height) | `RoleText` wraps (`word-wrap`) and `min-height` expands dynamically (`max(Theme.space-5 + Theme.space-2, strip.preferred-height)`) so no line clips | short single-line copy holds the `Theme.space-5 + Theme.space-2` floor without collapsing |
| US-82/S3 | Migrated inline, framed, and `ConfirmButtonStyle.text` strips across Board, Review, Settings, Status, RecurEditor, Habits, TrackEntries, LabelsOverlay | click Confirm or Cancel affordance (and test disabled confirm while `SettingsModel.busy` / `remediation-busy` or hidden confirm in `reconcile-pending`) | existing per-site commands (`DeleteTasks`, `DeleteReflection`, `RemoveLabel`, `RestoreLabel`, `RestoreHabit`, `RestoreTimeEntry`, etc.) or `UiRequest` on Confirm; — on Cancel | Confirm invokes site callback once; Cancel disarms with zero commands; `confirm-enabled: false` blocks Confirm clicks while keeping Cancel clickable; `confirm-visible: false` mounts Cancel only | pressing Cancel or Escape always disarms without dispatching even while busy/pending |

### US-83 — `TippedField.autofocus` forwarding

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-83/S1 | `TippedField` (`ui/widgets/tipped-field.slint`) with default `autofocus: false` (plus `RuleList::custom-field`, `RecurEditor`, `ExportDialog`) | mount a default `TippedField`, or open `TaskView` / `RecurEditor` / `ExportDialog` | — display only (focus posture) | `TippedField.focused` stays `false`; `EditingFacts.text-focus-count` stays `0`; user can immediately invoke view chords or press Escape to close modals | clicking or Tab-walking into the field focuses it normally |
| US-83/S2 | `TippedField` with explicit `autofocus: true` (`TaskView::title-field`, `TaskView::pause-field`, `DueEditor::due-field`, `HabitsSection::pause-field`) | open inline single-field prompt (e.g. `F2` title edit on TaskDetail) | — display only (focus hand-over; Return commits existing `UpdateTask` / `PauseSeries` / `PauseHabit`) | `TippedField.focused` becomes `true` immediately on mount; typing enters the field without an extra click | Escape discards the edit flow cleanly with zero commands |

### US-84 — `TaskView` conditional `if` mounts and kept `visible:` invariants

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-84/S1 | `TaskView` in habit-editor mode (`is-habit == true`) | open a habit in `TaskView` (with `nudge-preview.visible == false`) | — display only (mount tree & layout height) | all 7 task-only rows and `nudge-preview` unmount (`0` element matches in `gating_mount_probe`), reclaiming the dead vertical column above Save/Cancel | switching back to a regular task mounts all 7 rows cleanly |
| US-84/S2 | `TaskView` in task-detail mode (`is-habit == false`) | open a task in `TaskView`, read geometry seams, invoke `F2` title edit, rule-cursor arm + `Ctrl+Shift+a` disarm, `Ctrl+Shift+y` series pause, `Ctrl+Shift+w` resume | existing task-detail commands (`PauseSeries`, etc.) where chord commits; — for mode/focus chords | all 7 rows mount, push-edge mirrors publish non-zero `stack-rect-*` / `state-rect-*` / `effort-rect-*` / `description-rect-*` and `DatePickerFacts`, `effort-field` (`autofocus: false`) and `RuleList::custom-field` do not steal focus, and every `#1576` chord/walk journey passes | if `is-habit` flips to `true`, task rows unmount cleanly and push-edge properties do not panic or dangle |
| US-84/S3 | `SectionHeader` (`ui/widgets/section-header.slint`) and `TaskView::done-box` (`ui/views/task-view.slint`) + `widget_policy_inventory.rs` | run structural inventory and `SectionHeader` probe | — display only (structural policy & comment accuracy) | `views/task-view.slint` `visible:` count drops from `15` to `7` (`6` struct fields + `done-box`); `SectionHeader` probe passes; both retained `visible:` sites carry accurate Slint 1.18.1 slot-reservation comments | any new `visible:` introduced in `task-view.slint` fails `widget_policy_inventory` loudly |

## 5. Interaction flows

```mermaid
flowchart TD
  subgraph boardDelete["US-81: Window-level board-delete & redo ConfirmStrip (#1777 + #1463)"]
    E1[AppRedo over DeleteBoard head<br/>on Today / Review / TaskDetail / Board] -->|US-81/S1| F1[Flow::ConfirmBoardDeleteRedo]
    E2[UndoBranchPicker DeleteBoard row<br/>click or MenuInvoke] -->|US-81/S1| F1
    E3[BoardDelete on Board] -->|US-81/S1| F2[Flow::ConfirmDelete Board]
    F1 --> M1[AppWindow chrome below Toolbar<br/>ConfirmStrip shape=inline destructive=true]
    F2 --> M1
    M1 -->|US-81/S2 click Confirm / BoardDelete| D1[Dispatch RedoTo / Redo / DeleteBoard<br/>disarm strip]
    M1 -->|US-81/S2 click Cancel / Escape| D2[Zero commands, disarm strip<br/>stay on active view]
  end

  subgraph focusMount["US-83 + US-84: TippedField.autofocus & TaskView if-mounts (#1464 + #1576)"]
    T1[Open TaskView] --> G{task.is-habit?}
    G -->|true US-84/S1| H1[Mount habit-body only<br/>7 task rows + hidden nudge-preview UNMOUNTED]
    H1 --> H2[HabitAnchorFacts dispatch-anchor<br/>focuses title / schedule / reminder]
    G -->|false US-84/S2| K1[Mount 7 task rows via if<br/>effort-field autofocus=false<br/>RuleList custom-field default autofocus=false]
    K1 --> K2[TaskView keeps FocusScope focus<br/>EditingFacts.text-focus-count == 0]
    K2 --> K3[F2 title-field autofocus=true US-83/S2<br/>Rule chords & DueEditor anchors hold]
  end
```

```mermaid
stateDiagram-v2
  [*] --> Disarmed: board-delete-armed == false
  Disarmed --> ArmedRedo: AppRedo / UndoBranchPicker DeleteBoard (any view)
  Disarmed --> ArmedForward: BoardDelete (Board view)
  ArmedRedo --> Disarmed: Confirm -> Redo / RedoTo (ForEntry)
  ArmedRedo --> Disarmed: Cancel / Escape / foreign settle (0 cmds, view unchanged)
  ArmedForward --> Disarmed: Confirm -> DeleteBoard
  ArmedForward --> Disarmed: Cancel / Escape / foreign settle (0 cmds)
```

## 6. Wiring inventory

<!-- One row per NEW or CHANGED affordance. Row addressing: ItemAddr
kind for list rows (the UI is id-less; callbacks + action ids + command
variants are the contract, not element ids). A row with — in Commands
must say why in Journey steps (pure navigation/display). Test column:
file::name embedding the step-ID token.
Header row is a parser contract — do not rename or reorder columns. -->

| ID | Surface file | Widget | Callback | Adapter seam | ActionId | Commands | Row addressing | Journey steps | Test |
|---|---|---|---|---|---|---|---|---|---|
| W-1 | `crates/taskboard-ui-slint/ui/app-window.slint` | `ConfirmStrip` (`board-delete-confirm-strip`, mounted below `Toolbar` across all views) | `board-delete-strip-confirmed` | `seams/board.rs::on_board_delete_strip_confirmed` | `ActionId::BoardDelete` | `StateCommand::RedoTo` | — | US-81/S1 | `m3a_confirm_strip_and_autofocus_journeys.rs::us81_s1_board_delete_redo_strip_mounts_on_today_review_and_task_detail` |
| W-2 | `crates/taskboard-ui-slint/ui/app-window.slint` | `ConfirmStrip` (`board-delete-confirm-strip`, cancel + Escape leg) | `board-delete-strip-cancelled` | `seams/board.rs::on_board_delete_strip_cancelled` | — | — | — | US-81/S2 (cancel & Escape disarm without dispatching) | `m3a_confirm_strip_and_autofocus_journeys.rs::us81_s2_board_delete_redo_strip_confirms_and_cancels_from_non_board_views` |
| W-3 | `crates/taskboard-ui-slint/ui/widgets/confirm-strip.slint` | `ConfirmStrip` (`ConfirmStripShape.inline` / `ConfirmStripShape.framed`, danger message tint) | — | — | — | — | — | US-82/S1 (presentation tone & border grammar) | `small_widget_probe_tests.rs::us82_s1_confirm_strip_danger_tint_holds_in_inline_and_framed_shapes` |
| W-4 | `crates/taskboard-ui-slint/ui/widgets/confirm-strip.slint` | `ConfirmStrip` (`ConfirmStripShape.framed`, dynamic `min-height`) | — | — | — | — | — | US-82/S2 (display layout height grows for wrapped copy) | `small_widget_probe_tests.rs::us82_s2_framed_confirm_strip_grows_min_height_for_wrapped_copy` |
| W-5 | `crates/taskboard-ui-slint/ui/widgets/confirm-strip.slint` | `ConfirmStrip` (`ConfirmButtonStyle.text`, `confirm-enabled`, `confirm-visible`, migrated consumers) | `reflection-remove-confirmed` | `seams/review.rs::on_reflection_remove_confirmed` | — | `StateCommand::DeleteReflection` | — | US-82/S3 | `m3a_confirm_strip_and_autofocus_journeys.rs::us82_s3_migrated_confirm_strips_route_confirm_cancel_and_busy_gates` |
| W-6 | `crates/taskboard-ui-slint/ui/widgets/tipped-field.slint` | `TippedField` (`autofocus: false` default forwarded to `TextField`) | — | — | — | — | — | US-83/S1 (focus posture — no silent focus theft on mount) | `small_widget_probe_tests.rs::us83_s1_tipped_field_defaults_to_no_autofocus` |
| W-7 | `crates/taskboard-ui-slint/ui/widgets/tipped-field.slint` | `TippedField` (`autofocus: true` explicit opt-in on single-field prompts) | — | — | — | — | — | US-83/S2 (focus hand-over — explicit autofocus grabs input focus) | `small_widget_probe_tests.rs::us83_s2_tipped_field_forwards_explicit_autofocus_true` |
| W-8 | `crates/taskboard-ui-slint/ui/views/task-view.slint` | `TaskView` (8 `visible:` → `if` conversions: `nudge-preview` + 7 task-only rows) | — | — | — | — | — | US-84/S1 (habit-variant unmount & dead-column reclaim) | `gating_mount_probe_tests.rs::us84_s1_habit_variant_unmounts_all_seven_task_rows_and_hidden_nudge_preview` |
| W-9 | `crates/taskboard-ui-slint/ui/views/task-view.slint` | `TaskView` (`effort-field` `autofocus: false` + push-edge geometry mirrors + `RuleList` conditional mount) | — | — | — | — | — | US-84/S2 (task-variant mount, geometry seams & chord-ladder parity) | `m3a_confirm_strip_and_autofocus_journeys.rs::us84_s2_task_view_if_mounts_preserve_control_ladder_and_chords` |
| W-10 | `crates/taskboard-ui-slint/ui/widgets/section-header.slint` | `SectionHeader` (`visible:` retained with accurate Slint 1.18.1 comment) + `TaskView::done-box` (`visible:` retained) | — | — | — | — | — | US-84/S3 (structural inventory & retained-slot contract) | `widget_policy_inventory.rs::us84_s3_widget_policy_retains_only_done_box_and_struct_fields` |

W-2, W-3, W-4, W-6, W-7, W-8, W-9, and W-10 carry no `Commands` cell because they verify cancel/Escape disarms, widget presentation/layout geometry, focus posture, conditional-mount unmounting, or structural policy invariants (no new `StateCommand` is minted).

test-alias: us84_s3_widget_policy_retains_only_done_box_and_struct_fields -> widget_policy_inventory.rs::the_widget_policy_inventory_is_total_and_stale_free

## 7. Command-contract delta

<!-- Every new/changed StateCommand, UiRequest, ActionId the journeys
imply — enumerated here BEFORE engine chunks are planned. Header row is
a parser contract — do not rename or reorder columns. -->

| Kind | Name | Payload sketch | Journeys |
|---|---|---|---|
| StateCommand | `RedoTo` | UNCHANGED — existing consented targeted redo (`{ target, consent: RedoConsent::ForEntry(target) }`) now triggerable via the window-level `ConfirmStrip` from any view (`#1777`). | US-81 |
| StateCommand | `Redo` | UNCHANGED — existing consented bare redo (`{ consent: RedoConsent::ForEntry(entry) }`) now triggerable via the window-level `ConfirmStrip` from any view (`#1777`). | US-81 |
| StateCommand | `DeleteBoard` | UNCHANGED — existing forward board delete routed through the same window-level `ConfirmStrip`. | US-81 |
| StateCommand | `DeleteReflection` | UNCHANGED — existing review journal delete routed through migrated `ConfirmStrip`. | US-82 |
| UiRequest | (none) | — (zero new or changed `UiRequest` variants) | — |
| ActionId | `BoardDelete` | UNCHANGED — existing confirm action invoked by `board-delete-strip-confirmed`. | US-81 |

## 8. Verification plan

- **Journey tests** (step-ID-named; root `crates/taskboard-ui-slint/tests/`):
  - `m3a_confirm_strip_and_autofocus_journeys.rs::us81_s1_board_delete_redo_strip_mounts_on_today_review_and_task_detail` (US-81/S1 — mounts on Today, Review, TaskDetail with visible `"Confirm delete board"` / `"Cancel delete board"` elements in the a11y tree)
  - `m3a_confirm_strip_and_autofocus_journeys.rs::us81_s2_board_delete_redo_strip_confirms_and_cancels_from_non_board_views` (US-81/S2 — clicking `"Confirm delete board"` dispatches consented `RedoTo`/`Redo`; clicking `"Cancel delete board"` and pressing raw `Escape` disarm with zero commands and keep active view intact)
  - `m3a_confirm_strip_and_autofocus_journeys.rs::us82_s3_migrated_confirm_strips_route_confirm_cancel_and_busy_gates` (US-82/S3 — exercises migrated inline, framed, and text-button `ConfirmStrip` consumers: multi-delete, review journal delete, recur detach, settings remove/stop/disconnect/create, labels delete/restore, habits restore, track-entries restore, status remediation)
  - `m3a_confirm_strip_and_autofocus_journeys.rs::us84_s2_task_view_if_mounts_preserve_control_ladder_and_chords` (US-84/S2 — verifies `TaskView` task variant opens with `EditingFacts.text-focus-count == 0`, `F2` focuses `title-field`, rule-cursor & series chords work, and `RecurEditor` / `ExportDialog` do not steal focus onto trailing `TippedField`s)
- **Probe tests** (step-ID-named; `probe_composition` binary):
  - `small_widget_probe_tests.rs::us82_s1_confirm_strip_danger_tint_holds_in_inline_and_framed_shapes` (US-82/S1 — inline + framed destructive/non-destructive message color, confirm color, and border color, plus `ConfirmButtonStyle.text` + `confirm-enabled` / `confirm-visible`)
  - `small_widget_probe_tests.rs::us82_s2_framed_confirm_strip_grows_min_height_for_wrapped_copy` (US-82/S2 — framed strip with long message wraps and exceeds `Theme.space-5 + Theme.space-2`)
  - `small_widget_probe_tests.rs::us83_s1_tipped_field_defaults_to_no_autofocus` (US-83/S1 — default `TippedField` does not steal focus on mount)
  - `small_widget_probe_tests.rs::us83_s2_tipped_field_forwards_explicit_autofocus_true` (US-83/S2 — `TippedField { autofocus: true }` grabs focus on mount)
  - `gating_mount_probe_tests.rs::us84_s1_habit_variant_unmounts_all_seven_task_rows_and_hidden_nudge_preview` (US-84/S1 — T3(ii) structural pin: habit variant mounts 0 of the 7 task-only rows and 0 `nudge-preview` when hidden; task variant mounts all 7 and publishes non-zero `effort-rect-*` / `description-rect-*`)
- **Structural inventories & existing regression suites**:
  - `widget_policy_inventory.rs::the_widget_policy_inventory_is_total_and_stale_free` (aliased to US-84/S3 — `views/task-view.slint` `visible:` count tightened `15` → `7`)
  - `view_mount_inventory.rs`, `seam_inventory.rs`, `modal_dismiss_reachability.rs`, `severing_census.rs` — all green with zero stale exemptions
  - Existing `#1576` regression set (`us10_s1_disarm_chord_disarms_cursor`, `us11_s1_series_pause_chord_resolves`, `us11_s2_series_resume_chord_resolves`, `us12_s1_kind_toggle_chord_resolves`, `us1_s2_undo_restores_removed_rule_row`, `the_text_field_keeps_its_layout_cell_while_text_grows`, `overlay_migration_probe_tests`, `task_detail_fit_probe_tests`, `batch2b_keymap_history_polish_journeys::us2_s1..s3`) — all green unchanged
- **Kiosk gates**: `kiosk_and_account_cards_journeys.rs` and `batch2b_keymap_history_polish_journeys.rs` kiosk arms verify destructive strips and habit editor remain unarmable/unmountable on kiosk; `kiosk-board` and `kiosk-today` goldens remain byte-identical.
- **Manual**: Stage 3 cognitive walkthrough + 6-heuristic pass verifies visual consistency across inline/framed/text-button `ConfirmStrip` sites, window-level board-delete strip placement below `Toolbar` on Today/Review/TaskDetail/Board, and absence of dead vertical space on the habit editor.

## 9. Definition of done

- [ ] `scripts/ux-coverage.sh .artifacts/plans/2026-12-03-m3a-confirm-strip-and-autofocus-ux-plan.md --gate` exits 0
- [ ] Every P1 story's journey completes end-to-end including escapes
- [ ] Walkthrough protocol executed at stage 3; findings resolved or homed
- [ ] All matrix absences carry rulings; census updated (`docs/ux-surface-census.org` + `docs/widget_interactions.org`)
- [ ] Non-goals recorded with homes
