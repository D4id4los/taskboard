# [Plan] UX Journey Plan — Time-storage unification: reopen + pause span (#1521, #1524)

<!-- Written from the ux-journey-plan.md template; guidance comment
retained per the template's own instruction. -->

- **Date**: 2026-12-14
- **Kind**: UX journey plan — user stories, journeys, flows, wiring
  contract for the user-visible slice of the time-storage unification
  round. No implementation decisions beyond the command contract.
- **Origin**: issues #1521 (reopen a closed time entry) and #1524 (the
  pause becomes a stored span); the operator rulings of 2026-12-14
  recorded on #1521/#1522/#1524 (the bundle scope); the inventory
  `.artifacts/reports/2026-12-14-persisted-time-field-inventory-report.md`;
  the GUI options are proposed on
  `.artifacts/reports/2026-12-14-time-storage-unification-mockups.html`
  (AGENTS §7 mockup-sheet ruling, 2026-12-04).
- **Status**: DRAFT — dispatch may chunk from it once the operator
  records (a) acceptance of this plan and (b) the four mockup picks
  Q1–Q4 (§1 below states the recommended posture each story currently
  encodes; a different pick amends the named story/journey rows, not
  the scope). The engine/storage slice of the round (#1522 reflection
  instant, the per-endpoint stamps, the encoding unification, the
  migration itself) is engine-internal — see §1's invisibility
  ledger; it needs no journey and no matrix row.
- **Surfaces touched**: `ui/compositions/track-entries.slint` (the
  closed-row reopen control), `src/adapter/seams/tracking.rs`,
  `src/models.rs` / `src/presentation.rs` (row projection + pause-badge
  "since" half), `crates/taskboard-app/src/commands/track.rs` (the CLI
  twin), `docs/ux-surface-census.org` (slice update, lands with the UI
  chunk).
- **Platform scope**: desktop for the overlay verb (the overlay refuses
  on kiosk today, unchanged); CLI covers kiosk; the pause display
  renders on both (display is not an edit verb, D-P13).

## 1. Scope & goals

Two user-visible capabilities ride an otherwise engine-internal
storage round:

1. **A closed time entry can run again.** A stopped entry (task or
   habit time entry) gains a Reopen verb: the entry's stamped end is
   cleared (`end = None` with a fresh `end_stamp` — the tombstone-per-
   field law) and the entry becomes the running timer. If another
   entry is running, it is closed at the same engine `now` first (the
   `StartTracking` close-all law — Q4-A, R-5). Undo of a reopen
   restores the closed row exactly; and the mirror-side fence also
   falls: undoing an *adjust that closed an open entry* becomes
   possible (the pre-image restores the open row — the ADR 0017 D23
   structural refusal dies; see R-7 for what stays refused). The
   recommended entry point (Q1-A on the mockup sheet) is a small
   control on the closed row itself in the entries overlay — the
   armed delete's sibling, the surface's existing per-row grammar —
   plus a CLI twin `track reopen <id>` which is also the kiosk path
   and the only path for habit time entries (no GUI list surface
   exists for them, R-1).
2. **A pause remembers when it began.** The habit and series pause
   becomes a stored span (start instant + end instant) alongside the
   kept through-date. The badge gains a "since" half
   ("paused since Dec 10 · through Dec 24" — Q2-A); the pause picker
   stays exactly as today (one through-date; the start is engine-
   minted at pause time and never user-set — Q3-A, R-4). Pause
   coverage semantics are unchanged (R-6): which days are excused is
   still decided by the stored through-day, so streaks and minted
   members behave identically; the span is the stored fact for
   display and for future attribution.

**Invisibility ledger** (engine/storage-internal items of this round
— each is exempt from the UX framework per AGENTS §7, "pure
engine/storage/sync internals"):

| Item | Why a user cannot perceive it |
|---|---|
| #1522 — `reflection_entries.at` (the journaling instant), window derived at read | Every existing entry's derived window equals its stored window byte-for-byte at migration time (the derivation reproduces the mint arithmetic); surfaces render the same windows. No new verb, badge, or view. The `RecordReflection` payload loses legs the user never set themselves (the walk supplied them). |
| #1521 — `start_stamp` / `end_stamp` per-endpoint clocks | Pure sync-fold machinery: cross-device concurrent edits converge per field instead of per row. Same-device behaviour is identical; the fold proptests own it. |
| Encoding unification — `reminder_rules.at` to RFC-3339 `TEXT`; one RFC-3339 precision policy | Lossless re-encodings of values already displayed as instants; no surface reads the storage encoding. |
| Migration B itself, wire stamps/spans keys | Persisted-format mechanics; the operator holds the merge (the implementation plan flags the chunks). |

Non-goals (each with a home):

- No GUI list/management surface for habit time entries (reopen reaches
  them via the CLI only). Home: backlog issue filed this round
  (habit-entry edit/delete/reopen surfaces).
- No backdating of a pause start (Q3-A). Home: this plan R-4; revisit
  only if a consumer asks.
- No undo for `StartTracking`/`StopTracking`/`StartHabitTracking`/
  `StopHabitTracking` (the multi-row composite reopen — R-7). Home:
  recorded on #1521's implementation; a future round may synthesize a
  composite inverse.
- No focus-mode marker, no habit-log (F-1) work, no recurrence-anchor
  conversion — the operator's rulings 1/2/6 keep them out. Home:
  #1519/#1520/#1523 and the ruling text on #1522.

## 2. Capability × surface matrix

| Capability | Board | TaskDetail | Today | Review | Settings | Capture | CLI |
|---|---|---|---|---|---|---|---|
| time_entry.reopen | — (R-2) | E (desktop; kiosk refuses with the overlay — R-3) US-1 | — (R-2) | — (R-2) | — (R-2) | — (R-2) | E US-2 |
| habit_time_entry.reopen | — (R-1) | — (R-1) | — (R-1) | — (R-1) | — (R-1) | — (R-1) | E US-2 |
| habit.pause (verb) | — (R-6) | — (R-6) | E (desktop; kiosk greyed — unchanged) US-3 | — (R-6) | — (R-6) | — (R-6) | U (unchanged) |
| series.pause (verb) | E (unchanged) US-3 | E (unchanged) US-3 | — (R-6) | — (R-6) | — (R-6) | — (R-6) | U (unchanged) |
| habit.pause_display | — (R-2) | — (R-2) | D (both platforms) US-3 | — (R-2) | — (R-2) | — (R-2) | — (R-1) |
| series.pause_display | D (both platforms) US-3 | D (both platforms) US-3 | — (R-2) | — (R-2) | — (R-2) | — (R-2) | — (R-1) |

**Rulings** (every deliberate absence):

| ID | Ruling | Reason | Home |
|---|---|---|---|
| R-1 | `habit_time_entry.reopen` has no GUI cells; `*_pause_display` has no CLI cell | No GUI list surface for habit time entries exists (the fold renders only the running chip, `models.rs` habit_card); the CLI is that family's only management surface, and a CLI badge display would be a text lane with no consumer (`track list` already prints spans). | Backlog issue for habit-entry management surfaces (filed this round) |
| R-2 | reopen absent on Board/Today/Review/Settings/Capture; display absent outside the owning rows | The entries overlay mounts over the task detail only (census `task.track_entries_open`); pause badges render where habit/recur rows render (Today / Board cards / task detail). | This plan; census rows land with the UI chunk |
| R-3 | Kiosk: no new gate, no new affordance | The overlay already refuses on kiosk at the view intent's gate (D-TS6); the CLI is the kiosk reopen path (the restore precedent — "the CLI carries the kiosk path"). Zero kiosk-specific code. | This plan |
| R-4 | The pause picker stays through-date-only; the start is engine-minted, display-only | Mockup Q3-A (recommended). Backdating a pause start has no current consumer; a second picker field would grow the editor for nothing. | This plan; amends US-3 if the operator picks Q3-B |
| R-5 | Reopening while another entry runs closes the runner at the same `now` | Mockup Q4-A (recommended): the `StartTracking` close-all law verbatim (one running timer app-wide, D-3); a refusal (Q4-B) would add a step with no benefit. | This plan; amends US-1/S4 if the operator picks Q4-B |
| R-6 | Pause coverage semantics unchanged; the pause verbs' surfaces unchanged | Which days a pause excuses is still decided by the stored through-day (today's law, DST-immune like the recurrence anchor); the span instants are stored facts for display and future attribution, never a second coverage oracle. `PauseHabit`/`PauseSeries` payloads stay date-based. | This plan; the engine plan's decision ledger pins the fold/mint law |
| R-7 | Undo of a reopen and of a close-by-adjust becomes possible; undo of start/stop tracking stays refused | The reopen is one row (pre-image restore — exact). A stop closes N rows across two families plus dismissal side effects — a composite no single-inverse-command synthesis expresses (the #506 precedent). `NotUndoableReason::TrackingSurface` keeps its serde variant with a re-worded doc. | This plan; the engine plan's ledger carries the classification |

## 3. User stories

### US-1 — Reopen a closed task time entry from the entries overlay

- **Story**: As a desktop user I want to reopen a closed time entry
  so that a mistimed stop does not force me to delete the entry and
  re-log it with a rewritten start.
- **Platforms**: desktop (kiosk refuses with the overlay — R-3)
- **Entry points**: `Flow::TrackEntries` opened by
  `ActionId::TaskTrackEntries` (the task detail's tracked section) —
  the closed row's Reopen control (Q1-A); `ActionId::TaskTrackEntryReopen`
  the row walk's keyboard twin.
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given a closed entry, When its Reopen control activates,
    Then `ReopenTimeEntry { id }` dispatches, the entry's end clears,
    and it renders as the running timer — verified by journey test.
  - AC-2: Given another entry running, When a closed entry reopens,
    Then the runner closed at the same `now` and the reopened entry is
    the one running timer — verified by journey test (R-5).
  - AC-3: Given an already-open target row, When Reopen is somehow
    invoked, Then the planner answers the typed no-op and nothing
    changes — verified by domain command test.

### US-2 — Reopen from the CLI (the kiosk path; the habit-entry path)

- **Story**: When I run the kiosk (or script the tracker) I want
  `taskboard track reopen <id>` to reopen a closed task or habit time
  entry so that the verb exists on every platform the app ships.
- **Platforms**: CLI (kiosk included)
- **Entry points**: CLI `taskboard track reopen <id>` (the id resolves
  across both entry families).
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given a closed habit time entry id, When the CLI reopen
    runs, Then `ReopenHabitTimeEntry { id }` routes and the entry
    opens — verified by CLI exact-command test.
  - AC-2: Given an unknown id, When the CLI reopen runs, Then a typed
    error exits nonzero and nothing applies — verified by CLI test
    (structural facts only, no text assertions).

### US-3 — The pause badge shows when the pause began

- **Story**: When I pause a habit or series, I want the badge to show
  since when the pause runs (as well as through when) so that a
  long-running pause explains itself without opening the editor.
- **Platforms**: both (display renders on kiosk — D-P13)
- **Entry points**: the existing pause picker (unchanged) + the
  habit/recur badge display.
- **Priority**: P2
- **Acceptance**:
  - AC-1: Given a freshly minted pause, When the badge renders, Then
    it carries the span's start (the pause instant) and the picked
    through-day — verified by presentation fold test (typed fields,
    never label text).
  - AC-2: Given a pause minted before this upgrade (backfilled span),
    When the badge renders, Then the "since" half shows the
    approximated backfill start — verified by presentation fold test.

### US-4 — Undo a reopen (and a close-by-adjust) exactly

- **Story**: When I reopen a closed entry by mistake (or undo the
  adjust that closed an open one), I want one undo to restore the row
  exactly as it was so that the tracking history never keeps a
  half-applied state.
- **Platforms**: desktop (the undo picker; CLI undo family)
- **Entry points**: the global undo verb (`ActionId::Undo` family).
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given a reopened entry, When the user undoes, Then the row
    is closed again with its exact pre-reopen values and stamps (the
    `PreImage::TimeEntry` restore) — verified by domain undo test +
    journey test.
  - AC-2: Given an adjust that closed an open entry, When the user
    undoes, Then the entry is open again with its pre-adjust stamps
    (the D23 fence retired) — verified by domain undo test.

## 4. Journey specs

### US-1 — Reopen a closed task time entry

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-1/S1 | Task detail tracked section | Open the entries overlay | `ActionId::TaskTrackEntries` | The overlay mounts; rows newest-first; closed rows carry the Reopen control, open rows carry none | Overlay refuses on kiosk (R-3, the D-TS6 gate); no subject: `NoTarget` notice |
| US-1/S2 | Closed row's Reopen control | Activate Reopen (click or the row walk's Return) | `ActionId::TaskTrackEntryReopen` | The adapter resolves the row's one-shot entry id | The row's entry vanished mid-walk (a sync fold): the adapter answers `NoTarget`, nothing dispatches |
| US-1/S3 | — | — | `StateCommand::ReopenTimeEntry { id }` | The planner stamps `end = None` with a fresh `end_stamp`, bumps `updated_at`, journals the `PreImage::TimeEntry` | Already-open target: the typed no-op (AC-3); unknown id: typed refusal, nothing applies |
| US-1/S4 | — | — | — engine side effect | Another open entry (task or habit family) closed at the same `now` first (R-5, the close-all law); the reopened entry is the one running timer; the board/flush ops ride the closed rows | The reopened entry's task is soft-deleted: legal — history outlives tasks (ADR 0017) |
| US-1/S5 | Overlay list + the task card's running badge | Observe | — display only | The row re-renders open (status dot, pushed running copy); the card/tracked-timer badges flip to running | A refresh races the dispatch: the pushed mirror re-publishes; the walk re-reads (the #1259 consumption half) |
| US-1/S6 | Global undo | Undo | `ActionId::Undo` inverse (`PreImage` restore) | The row is closed again exactly (US-4/AC-1) | Undo past the entry: nothing-to-undo notice |

### US-2 — Reopen from the CLI

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-2/S1 | CLI `track reopen <id>` | Run the verb | `StateCommand::ReopenTimeEntry { id }` or `StateCommand::ReopenHabitTimeEntry { id }` (the id's family resolves the arm) | The engine applies the US-1/S3–S4 semantics; a receipt prints the reopened row | Unknown id: typed error, nonzero exit, nothing applies (AC-2) |
| US-2/S2 | CLI receipt | Observe | — display only | The receipt's typed fields carry the entry's span state | Already-open target: the typed no-op receipt (idempotent repeat) |

### US-3 — The pause badge shows the span

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-3/S1 | Habit row / task card pause picker (unchanged) | Pick a through-date, commit | `StateCommand::PauseHabit { habit, until }` / `StateCommand::PauseSeries { head, until }` (payloads unchanged) | The planner mints the span (`from = now`, `until = end of the picked day on this device's calendar`) alongside the through-date; one clock leg (`clocks.paused_until`) stamps both | Refusals unchanged (rule-less/tombstoned head typed-rejected; unchanged date the accepted no-op) |
| US-3/S2 | Habit badge / series chip | Observe | — display only | The badge renders the span: "since <start> · through <picked day>" (Q2-A) | A lapsed pause re-arms as today; the display derivation is total (no failure state) |
| US-3/S3 | Habit row / card | Resume (through-date cleared) | `PauseHabit { until: None }` / `PauseSeries { until: None }` | Span and through-date clear together (one posture, badge hygiene as today) | Resume with nothing set: the accepted no-op |

### US-4 — Undo a reopen exactly

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-4/S1 | Overlay (US-1) | Reopen a closed entry | `StateCommand::ReopenTimeEntry { id }` | Applied (US-1/S3–S4); one journal entry with the pre-image | Refusals as US-1/S3 |
| US-4/S2 | Global undo | Undo | `ActionId::Undo` inverse | The row restores closed with exact pre-reopen values and stamps; if the reopen closed a runner, that closure is NOT resurrected by this undo (it was a separate command's fact — undo it separately) | Undo past the entry: nothing-to-undo notice |
| US-4/S3 | Global undo | Undo an adjust that closed an open entry | `ActionId::Undo` inverse | The pre-image restores the open row (end `None`, stamps exact) — the D23 fence retired (R-7) | Start/stop tracking entries keep refusing (R-7): the picker rows project `undoable == false` |

## 5. Interaction flows

```mermaid
flowchart TD
    Tracked[Task detail tracked section] -->|US-1/S1 TaskTrackEntries| Overlay[Entries overlay - closed rows carry Reopen]
    Overlay -->|US-1/S2 activate| ActionId[ActionId TaskTrackEntryReopen]
    ActionId -->|US-1/S3| Reopen[ReopenTimeEntry id]
    Reopen -->|US-1/S4 close-all law| Running[Reopened entry is the one running timer]
    Running -->|US-1/S6, US-4/S2 undo| Restored[Row closed again - pre-image exact]
    CLI[CLI track reopen id] -->|US-2/S1| Reopen
    HabitCLI[CLI track reopen id - habit family] -->|US-2/S1| ReopenHabit[ReopenHabitTimeEntry id]
    Picker[Pause picker - unchanged] -->|US-3/S1| SpanMint[Engine mints span + keeps through-date]
    SpanMint -->|US-3/S2 display| Badge[Badge shows since - through]
    SpanMint -->|US-3/S3 resume| Cleared[Span and through-date clear together]
```

## 6. Wiring inventory

| ID | Surface file | Widget | Callback | Adapter seam | ActionId | Commands | Row addressing | Journey steps | Test |
|---|---|---|---|---|---|---|---|---|---|
| W-1 | ui/compositions/track-entries.slint | `PressableRow` inline control (the armed delete's sibling; only on closed rows) | reopen-clicked | `adapter/seams/tracking.rs` new `on_track_entry_reopen_clicked` | — | — seam resolves the row's id then routes W-2's ActionId | the row's pushed index mirror (the adapter holds the id; the index seam resolves it — the delete grammar) | US-1/S1, US-1/S2 | crates/taskboard-ui-slint/tests/journeys/track_entry_reopen_journeys.rs::us1_s1_overlay_rows_carry_reopen_on_closed_rows; crates/taskboard-ui-slint/tests/journeys/track_entry_reopen_journeys.rs::us1_s2_reopen_control_resolves_the_row_id |
| W-2 | src/adapter/seams/tracking.rs | — | — | the adapter's route arm (new id, existing `route` path) | TaskTrackEntryReopen | StateCommand::ReopenTimeEntry | one-shot row target (the delete's target law) | US-1/S3, US-1/S4 | crates/taskboard-ui-slint/tests/journeys/track_entry_reopen_journeys.rs::us1_s3_reopen_dispatches_the_command; crates/taskboard-ui-slint/tests/journeys/track_entry_reopen_journeys.rs::us1_s4_running_timer_closes_first |
| W-3 | src/models.rs + src/presentation.rs | rows projection | — display only (a projection push, no callback) | the fold gains the per-row reopen affordance flag (closed && not tombstoned) | — | — display only | row model flag | US-1/S1, US-1/S5 | crates/taskboard-ui-slint/tests/journeys/track_entry_reopen_journeys.rs::us1_s1_overlay_rows_carry_reopen_on_closed_rows; crates/taskboard-ui-slint/tests/journeys/track_entry_reopen_journeys.rs::us1_s5_reopened_row_renders_running |
| W-4 | crates/taskboard-app/src/commands/track.rs | — | — | CLI arg routing only | — | StateCommand::ReopenTimeEntry, StateCommand::ReopenHabitTimeEntry | CLI `track reopen <id>` (id resolves both families) | US-2/S1, US-2/S2 | crates/taskboard-app/tests/cli_track_reopen.rs::us2_s1_cli_reopen_routes_by_family; crates/taskboard-app/tests/cli_track_reopen.rs::us2_s2_unknown_id_typed_error |
| W-5 | src/models.rs + src/presentation.rs | habit badge + recur chip | — display only (a projection push, no callback) | the badge derivation gains the span's start leg (R-4: display of the engine-minted start) | — | — display only | badge fields | US-3/S1, US-3/S2, US-3/S3 | crates/taskboard-ui-slint/tests/journeys/track_entry_reopen_journeys.rs::us3_s2_badge_carries_span_start; crates/taskboard-ui-slint/tests/journeys/habit_family_journeys.rs::us3_s1_pause_commit_unchanged; crates/taskboard-ui-slint/tests/journeys/habit_family_journeys.rs::us3_s3_resume_unchanged |
| W-6 | adapter (global undo route) | — | — | the existing undo inverse route (no new seam) | — | — inverse of W-2/W-4's commands (no new command) | n/a | US-1/S6, US-4/S1, US-4/S2, US-4/S3 | crates/taskboard-ui-slint/tests/journeys/track_entry_reopen_journeys.rs::us4_s2_undo_restores_closed_row_exactly; crates/taskboard-ui-slint/tests/journeys/track_entry_reopen_journeys.rs::us1_s6_undo_after_overlay_reopen; crates/taskboard-ui-slint/tests/journeys/track_entry_reopen_journeys.rs::us4_s1_reopen_applied_in_undo_walk; crates/taskboard-domain/src/undo.rs::us4_s3_undo_of_a_closing_adjust_restores_the_open_row |

W-3/W-5's reason for `—` in Commands: pure display projections —
the pause verbs (US-3/S1, US-3/S3) and the reopen commit (W-2) are
the only dispatchers. W-6 carries no new command: the undo inverse
restores the journaled pre-image (R-7's classification change lives
in the engine plan).

## 7. Command-contract delta

| Kind | Name | Payload sketch | Journeys |
|---|---|---|---|
| StateCommand | `ReopenTimeEntry` (new) | `id: TimeEntryId`. Planner: unknown id the accepted no-op (the delete's absent law) or typed refusal — the engine plan's ledger decides (delete uses no-op; adjust uses typed); already-open target the typed no-op; stamps `end = None` + fresh `end_stamp`, bumps `updated_at`, applies the close-all law (R-5) to any runner, journals `PreImage::TimeEntry`. Undoable. | US-1, US-2, US-4 |
| StateCommand | `ReopenHabitTimeEntry` (new) | `id: HabitTimeEntryId`. The twin over the habit family; journals a new `PreImage::HabitTimeEntry` variant (the journal's additive serde law). Undoable. | US-2, US-4 |
| ActionId | `TaskTrackEntryReopen` (new) | Slug `task.track-entry-reopen` (the `TaskTrackEntry*` family's naming); pointer route via W-1's seam; keyboard parity through the row walk (no preset chord — the family is pointer-driven with walk stops, D-P13 posture). | US-1 |

No new `UiRequest`. The reflection command's payload reshape (legs the
walk supplied removed) and the pause verbs' unchanged payloads are
engine-internal — the implementation plan's decision ledger carries
them; they imply no journey.

## 8. Verification plan

- **Journey tests** (step-ID-named,
  `crates/taskboard-ui-slint/tests/journeys/track_entry_reopen_journeys.rs`):
  `us1_s1_overlay_rows_carry_reopen_on_closed_rows`,
  `us1_s2_reopen_control_resolves_the_row_id`,
  `us1_s3_reopen_dispatches_the_command`,
  `us1_s4_running_timer_closes_first`,
  `us1_s5_reopened_row_renders_running`,
  `us3_s2_badge_carries_span_start`,
  `us4_s2_undo_restores_closed_row_exactly`;
  domain undo test (`crates/taskboard-domain/src/undo.rs` test module):
  `us4_s3_undo_of_a_closing_adjust_restores_the_open_row`.

  Plan-invented names bound to the behavior-bearing tests (#1285 law —
  the invented names exist only to give the narrative steps evidence
  cells; a dead target reads MISSING at plan time, never a pass):

test-alias: us1_s6_undo_after_overlay_reopen -> crates/taskboard-ui-slint/tests/journeys/track_entry_reopen_journeys.rs::us4_s2_undo_restores_closed_row_exactly
test-alias: us4_s1_reopen_applied_in_undo_walk -> crates/taskboard-ui-slint/tests/journeys/track_entry_reopen_journeys.rs::us1_s3_reopen_dispatches_the_command
test-alias: us3_s1_pause_commit_unchanged -> crates/taskboard-ui-slint/tests/journeys/habit_family_journeys.rs::us2_s2_pause_commit_routes_the_exact_command
test-alias: us3_s3_resume_unchanged -> crates/taskboard-ui-slint/tests/journeys/habit_family_journeys.rs::us2_s3_resume_routes_the_none_clear_leg

  (The two habit-family bindings target existing tests on purpose: the
  pause picker and resume surfaces are unchanged by this round — the
  alias is the pinned statement that no new picker test is written
  because no picker behaviour changes.)
- **Seam tests**: exact-command assertions on the W-2 route (the
  `ReopenTimeEntry` payload's id) and the CLI routing tests in W-4
  (workspace-root resolution contract,
  `crates/taskboard-app/tests/cli_track_reopen.rs`).
- **Fold/presentation tests**: the row-affordance flag and badge
  fields assert typed model facts (flags, instants) — never label
  text; the domain fold proptests and the two-device walks live in
  the implementation plan's chunks.
- **Kiosk gates**: the overlay stays unmountable on kiosk (R-3, the
  existing D-TS6 gate); no journey step claims kiosk dispatch; the
  CLI is the kiosk path (US-2).
- **Manual**: the reopened row's rendered span copy and the badge's
  "since" phrasing — judged only by the stage-3 walkthrough protocol
  (no text assertions anywhere).

## 9. Definition of done

- [ ] `scripts/ux-coverage.sh .artifacts/plans/2026-12-14-time-storage-unification-ux-plan.md --gate --root .` exits 0
- [ ] Operator picks Q1–Q4 recorded as rulings; the story/journey rows they amend updated
- [ ] Every P1 story's journey completes end-to-end including escapes
- [ ] Walkthrough protocol executed at stage 3; findings resolved or homed
- [ ] All matrix absences carry rulings; census slice lands with the UI
      chunk (`task.track_entry_reopen` new row; `habit.pause`,
      `task.recur_pause`, `task.track_entries_open` cells amended)
- [ ] Non-goals filed as backlog issues
