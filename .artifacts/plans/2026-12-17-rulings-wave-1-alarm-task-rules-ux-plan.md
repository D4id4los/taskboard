# [Plan] UX Journey Plan — alarm window lists task reminder rules (Decision 26.5, #1893)

<!--
How to use: written from `.artifacts/templates/ux-journey-plan.md`; the
guidance comment STAYS in the copy. Sections 2, 4, 6, 7 use fixed table
headers AND fixed level-2 heading titles — scripts/ux-coverage.sh parses
them. Step IDs are greppable tokens; tests embed them in snake_case
(US-1/S2 -> us1_s2). Cells avoid `|`.
-->

# [Plan] UX Journey Plan — alarm window lists task reminder rules (Decision 26.5, #1893)

- **Date**: 2026-12-17
- **Kind**: UX journey plan — user stories, journeys, flows, wiring
  contract for the alarm window listing alarm-insistent TASK reminder
  rules with Done / Mute affordances. No implementation decisions
  beyond the command contract.
- **Origin**: operator ruling 2026-12-16 (Decision 26.5, comment on
  issue #1893 — ACCEPTANCE: the operator approved the sheet's drawing
  on 2026-12-16); ruling material
  `.artifacts/reports/2026-12-16-design-batch-needs-design-rulings-report.md`
  Q-1893; sheet `2026-12-16-design-batch-needs-design-mockups.html` §2-2.
- **Status**: ACCEPTED — dispatch may chunk from it (the operator
  ruling is the acceptance).
- **Surfaces touched**: the alarm window
  (`crates/taskboard-ui-slint/ui/alarm-window.slint`), its row fold
  `alarm_window_rows`
  (`crates/taskboard-ui-slint/src/presentation.rs:3476-3506`), the
  alarm adapter (`crates/taskboard-ui-slint/src/alarms.rs`).
- **Platform scope**: both (the alarm window is a window-level surface;
  no kiosk divergence below)

## 1. Scope & goals

What the user can now do that they couldn't: manage an
alarm-insistent TASK reminder rule's firing from the alarm window —
Done or Mute it there. Today such a payload IS escalated (the
escalation ladder is anchor-blind, `taskboard-app/src/escalation.rs`
`awaiting_alarms`) but never listed: `alarm_window_rows` requires BOTH
`Insistence::Alarm` AND `ReminderAnchor::Alarm`
(`presentation.rs:3496-3500`), and a task rule's payload is
task-anchored. The user hears the alarm with no management surface.

Non-goals (each with a home):
- No change to the alarm-anchored rows' Dismiss / Snooze / Cancel
  affordances — they stay exactly as landed (`alarm-window.slint`
  header comment; D-P11).
- No change to the rule grammar — `alarm` insistence on task rules
  stays accepted (ruling option B rejected).
- No new escalation behaviour — the ladder already escalates these
  payloads; the window only gains the listing.

## 2. Capability × surface matrix

| Capability | Board | TaskDetail | Today | Review | Settings | Capture | CLI |
|---|---|---|---|---|---|---|---|
| reminder.done (alarm-insistent task rule firing) | — | — | X US-1 (the alarm window is a window-level surface; its rows are reached when it shows, not via a view) | — | — | — | — (no CLI verb is added) |
| reminder.mute (alarm-insistent task rule firing) | — | — | X US-1 (same window-level surface) | — | — | — | — (the CLI mute verb, if any, is out of scope) |

**Rulings** (every deliberate absence):

| ID | Ruling | Reason | Home |
|---|---|---|---|
| R-1 | Alarm-ANCHORED rows keep Dismiss / Snooze / Cancel only — no Done/Mute on those rows | An alarm anchor has no task to complete and no rule to mute (the landed D-P11 shape, `alarm-window.slint` header) | This plan; the existing tests pin it |
| R-2 | No Board/Today/Review inline alarm affordance is added — the alarm window stays the single management surface | The ruling scopes the fix to the window's rows (option A: "let the window show them") | Issue #1893 ruling comment |

## 3. User stories

### US-1 — Manage an alarm-insistent task rule's firing from the window

- **Story**: When an alarm-insistent task reminder rule escalates, I
  want its occurrence listed in the alarm window with Done and Mute
  buttons, so I can resolve it where the alarm told me about it.
- **Platforms**: both
- **Entry points**: the alarm window itself (always-on-top when
  awaiting alarms exist); no view verb arms it.
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given an alarm-insistent task rule whose firing is awaiting,
    When the window's rows are derived, Then a row for the occurrence
    exists with the task-anchored kind — verified by fold test
    (the existing alarm-window goldens stay byte-identical: no current
    fixture stages such a rule).
  - AC-2: Given a task-anchored row, When the user presses Done, Then
    the task's completion command lands (typed outcome) and the row
    leaves the awaiting set — verified by journey test.
  - AC-3: Given a task-anchored row, When the user presses Mute, Then
    `SetTaskRemindersMuted { task, muted: true }` (the domain's mute
    command, `taskboard-domain/src/messages.rs:287-291`) lands and the
    row leaves the awaiting set; the mute persists — verified by
    journey test.
  - AC-4: Given no task-anchored payloads, When the rows are derived,
    Then the roster is exactly today's (byte-identical goldens) —
    verified by the existing golden suite.

## 4. Journey specs

### US-1 — Task-rule row: listed, Done, Mute

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-1/S1 | Alarm window row list | — display only (the window shows when the escalation ladder arms) | — display only | A row for the task-anchored occurrence renders in the canonical `(occurrence, reminder)` order with the task-row kind (Done / Mute buttons present) | The task is completed or the firing lapses elsewhere: the row drops on the next derivation (the fold reads `active_notifications`) |
| US-1/S2 | Task-anchored row, Done button | Press Done | the task completion command (the D-P11 toast-row's Done seam, reused — the chunk plan pins the exact existing variant) | The task completes; the row leaves the awaiting set; the window shrinks or closes | Completion is rejected (typed): the row stays and the typed rejection surfaces through the existing engine feedback path |
| US-1/S3 | Task-anchored row, Mute button | Press Mute | `StateCommand::SetTaskRemindersMuted { muted: true }` | The rule's firings are muted; the row leaves the awaiting set | Un-mute later happens on the task's own reminder surfaces (existing); the window offers mute only — no unmute (R-1 scope) |
| US-1/S4 | Alarm-anchored row (the contrast twin) | Press Dismiss / Snooze / Cancel | the existing alarm seams (unchanged) | Exactly today's behaviour | Unchanged; this step pins that the new kind did not leak onto the old rows |

## 5. Interaction flows

```mermaid
flowchart TD
    A[Alarm-insistent task rule fires] --> B[escalation ladder arms: re-toast + sound, unchanged]
    B --> C[alarm window derives rows: alarm-anchored + task-anchored kinds]
    C -->|task row| D[Done: completion command, US-1/S2]
    C -->|task row| E[Mute: SetTaskRemindersMuted, US-1/S3]
    C -->|alarm row| F[Dismiss / Snooze / Cancel, unchanged, US-1/S4]
    D --> G[row leaves the awaiting set]
    E --> G
    F --> G
```

## 6. Wiring inventory

| ID | Surface file | Widget | Callback | Adapter seam | ActionId | Commands | Row addressing | Journey steps | Test |
|---|---|---|---|---|---|---|---|---|---|
| W-1 | ui/alarm-window.slint | task-anchored row | alarm-row-done | alarms.rs index-keyed applier (the window's existing command-target convention) | — | StateCommand::SetTaskDone | row index (`int`, the window's selected-row convention) | US-1/S2 | crates/taskboard-ui-slint/tests/journeys/alarm_window_task_rule_journeys.rs::us1_s2_done_dispatches_set_task_done_and_drops_the_row |
| W-2 | ui/alarm-window.slint | task-anchored row | alarm-row-mute | alarms.rs index-keyed applier (same convention) | — | StateCommand::SetTaskRemindersMuted | row index (`int`) | US-1/S3 | crates/taskboard-ui-slint/tests/journeys/alarm_window_task_rule_journeys.rs::us1_s3_mute_dispatches_set_task_reminders_muted_and_drops_the_row |
| W-3 | src/presentation.rs | alarm_window_rows fold (no callback: the fold only derives display rows) | — | the fold feeds the window's `rows` model | — | — | — | US-1/S1 | crates/taskboard-ui-slint/src/presentation.rs::us1_s1_rows_list_task_anchored_alarm_insistent_payloads |
| W-4 | ui/alarm-window.slint | AlarmRowModel + row template (display struct widen; no dispatch of its own) | — | the widened model rides the existing rows model publish | — | — | — | US-1/S4 | crates/taskboard-ui-slint/tests/journeys/alarm_window_task_rule_journeys.rs::us1_s4_alarm_anchored_rows_keep_dismiss_snooze_cancel |

## 7. Command-contract delta

| Kind | Name | Payload sketch | Journeys |
|---|---|---|---|
| StateCommand | SetTaskRemindersMuted | existing command reused for Mute — `{ task, muted: true }` | US-1/S3 |
| StateCommand | SetTaskDone | existing command reused for Done — the completion payload (`done: true`) for the row's task | US-1/S2 |

## 8. Verification plan

- **Journey tests** (step-ID-named):
  `crates/taskboard-ui-slint/tests/journeys/alarm_window_task_rule_journeys.rs`
  (new file; a fixture staging an alarm-insistent task rule; frozen
  clock via `UiSettings::clock: Some(fixture::PINNED_NOW)` for any
  clock-derived row text).
- **Seam tests**: the index-keyed appliers assert the landed
  `StateCommand` (typed outcome), never window copy.
- **Fold/presentation tests**: `alarm_window_rows` returns the
  task-anchored row (kind + ids asserted); the alarm-anchored twin
  keeps its shape.
- **Kiosk gates**: the alarm window is a window-level surface on both
  platforms; no affordance is desktop-only — no gate rows.
- **Manual**: row layout/legibility of the two row kinds in one
  window — judged at the stage-3 walkthrough and the operator's
  merge-hold render.

## 9. Definition of done

- [ ] `scripts/ux-coverage.sh <this file> --gate` exits 0
- [ ] Every P1 story's journey completes end-to-end including escapes
- [ ] Walkthrough protocol executed at stage 3; findings resolved or homed
- [ ] All matrix absences carry rulings; census updated
- [ ] Non-goals filed as backlog issues (none arose — the non-goals
  above all have existing homes)
