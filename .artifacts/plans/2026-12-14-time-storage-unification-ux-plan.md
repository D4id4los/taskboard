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
- **Status**: ACCEPTED (as amended 2026-12-14) — the operator ruled
  on the sheet and the issues: **Q1 = A** (the reopen control on the
  closed row), **Q2 = A** (the span badge wording), **Q4 = A** (close
  the runner, then reopen), **Q3 AMENDED** — the pause start is
  **user-settable** ("not for backdating, but for being able to say
  'next week I am going on vacation, so this habit will be paused in
  one week to three weeks'"), the **default start is always now**,
  and a span whose start lies in the future is a **scheduled pause**;
  the reflection drops ruled yes; this plan accepted as amended.
  US-5/US-6 and the scheduled-posture journeys below are the
  amendment; dispatch chunks from it. Q5 (the picker's start-control
  layout) RULED **A** 2026-12-14 (#1524): a second, always-visible
  date field "Starts" beside "Through"; no "Schedule for later"
  toggle. Every question of the round is now ruled.
  **AMENDED 2026-12-16 (operator ruling on the chunk-4 render review,
  the Decision 15 amendment): the picker's two date fields carry
  VISIBLE labels** — a lead-in naming the verb ("Pause habit" /
  "Pause series") and `from:` immediately before the start field,
  `to:` immediately before the through field (the stage-2 tree had
  the names only as a11y labels + tip content; the ruled mockup's
  visible captions were not implemented — the stage-3 review flagged
  it, the operator ruled the labels in). "to:" replaces any visible
  "through" wording in the picker row; the badge/phrase vocabulary
  ("pauses … · through …", Q2-A/R-8) is unchanged. Q5-A's
  always-visible start field stands.
  The engine/storage slice of the round (#1522 reflection instant,
  the per-endpoint stamps, the encoding unification, the migration
  itself) is engine-internal — see §1's invisibility ledger; it
  needs no journey and no matrix row.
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
2. **A pause remembers when it began — and can begin later.** The
   habit and series pause becomes a stored span (start instant + end
   instant) alongside the engine-derived through-date. The badge
   gains a "since" half ("paused since Dec 10 · through Dec 24" —
   ruled Q2-A), and the pause picker gains a **start field, default
   today** (ruled Q3 as amended): committing without touching it
   pauses now; setting a future start **schedules** the pause — the
   habit keeps counting, streaks/quotas accrue, and nudges keep
   firing until the start instant passes, then the pause takes hold
   automatically (nothing sweeps; "is this habit paused at instant
   t?" is one containment read). The engine plan (D18–D24) owns the
   predicate, the editing laws, and the fold rule. A scheduled pause
   renders its own badge ("pauses Dec 20 · through Dec 27" — D22's
   decision, shown on the sheet): a commitment the user should see
   before it fires.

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
- No backdating of a pause start (the ruled Q3: the start is
  settable for scheduling, never for the past — the engine refuses a
  start before today, typed). Home: this plan R-4; the picker's
  prevention choice (refuse-the-commit vs clamp-the-field) is the
  UI chunk's stage-1 decision backed by the same typed refusal.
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
| habit.pause (verb) | — (R-6) | — (R-6) | E (desktop; kiosk greyed — unchanged picker entry, the form gains the start field — R-4) US-3, US-5, US-6 | — (R-6) | — (R-6) | — (R-6) | E (--from, R-4) US-5/S7 |
| series.pause (verb) | E (the recur picker gains the start field) US-5, US-6 | E (the recur picker gains the start field) US-5, US-6 | — (R-6) | — (R-6) | — (R-6) | — (R-6) | E (--from, R-4) US-5/S7 |
| habit.pause_display | — (R-2) | — (R-2) | D (both platforms; active + scheduled postures) US-3, US-5/S5 | — (R-2) | — (R-2) | — (R-2) | — (R-1) |
| series.pause_display | D (both platforms; active + scheduled postures) US-3, US-5/S5 | D (both platforms; active + scheduled postures) US-3, US-5/S5 | — (R-2) | — (R-2) | — (R-2) | — (R-2) | — (R-1) |

**Rulings** (every deliberate absence):

| ID | Ruling | Reason | Home |
|---|---|---|---|
| R-1 | `habit_time_entry.reopen` has no GUI cells; `*_pause_display` has no CLI cell | No GUI list surface for habit time entries exists (the fold renders only the running chip, `models.rs` habit_card); the CLI is that family's only management surface, and a CLI badge display would be a text lane with no consumer (`track list` already prints spans). | Backlog issue for habit-entry management surfaces (filed this round) |
| R-2 | reopen absent on Board/Today/Review/Settings/Capture; display absent outside the owning rows | The entries overlay mounts over the task detail only (census `task.track_entries_open`); pause badges render where habit/recur rows render (Today / Board cards / task detail). | This plan; census rows land with the UI chunk |
| R-3 | Kiosk: no new gate, no new affordance | The overlay already refuses on kiosk at the view intent's gate (D-TS6); the CLI is the kiosk reopen path (the restore precedent — "the CLI carries the kiosk path"). Zero kiosk-specific code. | This plan |
| R-4 | The pause picker gains a start field (default **today**); a start before today is refused, typed; a future start schedules the pause | RULED Q3 as amended (2026-12-14): "not for backdating … 'next week I am going on vacation'". The default start (today) is whole-window-identical to "now" (the window grain excuses whole windows), so one field serves both postures. The scheduled pause's semantics live in the engine plan D18–D24. | This plan; the UI chunk's stage-1 records the picker's prevention choice (refuse-the-commit vs clamp-the-field) backed by the same typed refusal |
| R-5 | Reopening while another entry runs closes the runner at the same `now` | RULED Q4-A (2026-12-14): the `StartTracking` close-all law verbatim (one running timer app-wide, D-3); a refusal would add a step with no benefit. | This plan |
| R-6 | Coverage is span containment; the whole-window grain survives | AMENDED with Q3: which windows a pause excuses is now decided by the span (a window is excused only when it lies WHOLLY inside the span — the recorded D-H5 whole-window law, `habit.rs:700-708`), so a scheduled pause does not excuse today's windows and "paused through Sunday" still ends at Monday's day-start. While the start lies in the future nothing is paused: counts, streaks, quotas and nudges run; containment at `t` is a pure read (no sweep). Series members follow the same rule. `PauseHabit`/`PauseSeries` carry the adapter-resolved span (`PlannedPause`); the engine derives the through-date leg for display and the legacy wire key. | This plan; the engine plan D18–D21 is the normative form |
| R-7 | Undo of a reopen, a close-by-adjust, AND every pause edit becomes possible; undo of start/stop tracking stays refused | The reopen is one row (pre-image restore — exact); a pause is one row's field triple (pre-image restore — exact, restoring none/scheduled/active postures alike). A stop closes N rows across two families plus dismissal side effects — a composite no single-inverse-command synthesis expresses (the #506 precedent); `NotUndoableReason::TrackingSurface` keeps its serde variant with a re-worded doc, and the pause verbs leave `HabitPolicy` (the fence keeps only the convert composites). | This plan; the engine plan's ledger carries the classification |
| R-8 | A scheduled pause renders its own badge ("pauses Dec 20 · through Dec 27") rather than nothing | Decided (shown on the amended sheet): a scheduled pause is a real commitment — recognition-over-recall demands it be visible before it fires; a storage-only schedule would ambush the user the morning it activates. Display-only; renders on kiosk (D-P13). | This plan; the sheet renders the posture |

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

### US-3 — The pause badge shows the span (active and scheduled postures)

- **Story**: When I pause a habit or series — now or for later — I
  want the badge to show the span so that a long-running or
  upcoming pause explains itself without opening the editor.
- **Platforms**: both (display renders on kiosk — D-P13)
- **Entry points**: the pause picker (US-5) + the habit/recur badge
  display.
- **Priority**: P2
- **Acceptance**:
  - AC-1: Given a freshly minted pause (default start), When the
    badge renders, Then it carries the active posture (since + the
    picked through-day) — verified by presentation fold test (typed
    fields, never label text).
  - AC-2: Given a scheduled pause (future start), When the badge
    renders, Then it carries the scheduled posture (pauses-from +
    through) — verified by presentation fold test.
  - AC-3: Given a pause minted before this upgrade (backfilled
    span), When the badge renders, Then the "since" half shows the
    approximated backfill start — verified by presentation fold
    test.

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

### US-5 — Schedule a pause for later (the picker's start field)

- **Story**: When I know I'll be away ("next week I am going on
  vacation"), I want to set a pause that starts by itself in a week
  so that the habit stops nudging me and stops counting misses only
  while I am actually away — without me having to remember to pause
  it on the day.
- **Platforms**: desktop (the picker; the CLI twin carries kiosk and
  automation)
- **Entry points**: the existing pause editor opener (`ActionId::HabitPause`
  / the recur row's pause affordance); CLI `habits pause --from
  <date> --until <date>` and `repeat --pause <task> <date> --from
  <date>`.
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given the picker, When it opens, Then the start field
    defaults to today and committing without touching it pauses now
    (the ruled default) — verified by journey test.
  - AC-2: Given a future start date, When the user commits, Then the
    scheduled span stores, the habit keeps counting/streaking and
    its nudges keep firing until the start instant, and the badge
    shows the scheduled posture — verified by journey test + domain
    command test.
  - AC-3: Given a start date before today, When the user commits,
    Then the engine refuses typed (the picker prevents per its
    stage-1 choice) and nothing applies — verified by domain command
    test.
  - AC-4 (CLI): Given `--from`, When the CLI pause runs, Then the
    same scheduled span routes — verified by CLI exact-command test.

### US-6 — Edit or cancel a pause (scheduled or active)

- **Story**: When my plans change ("the vacation runs long", "the
  trip moved", "I'm back early"), I want to move the pause's start
  or end — or cancel a scheduled pause — so that the pause tracks
  reality instead of a stale plan.
- **Platforms**: desktop (the picker); the CLI twin
- **Entry points**: the pause editor (opener as US-5) over an
  existing pause; CLI `habits pause` / `repeat --pause` re-issued
  with the new span, or `habits resume` / `repeat --resume`.
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given an active pause, When the user extends the end, Then
    the newly-inside windows re-derive as covered (misses dissolve,
    streaks heal — derived at read, nothing attributed is rewritten)
    — verified by domain test.
  - AC-2: Given a scheduled pause, When the user moves its start,
    Then the span updates with no stats effect (it never covered
    anything) — verified by domain test.
  - AC-3: Given a pause whose start would move before today, When
    the user commits, Then the engine refuses typed — verified by
    domain command test.
  - AC-4: Given any pause, When the user cancels/resumes (clear),
    Then the span and through-date clear together and the badge
    clears — verified by journey test.
  - AC-5: Given any pause edit or cancel, When the user undoes, Then
    the previous posture (none / scheduled / active) restores exactly
    — verified by domain undo test + journey test.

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
| US-3/S1 | Habit row / task card pause picker | Pick a through-date (start untouched = today), commit | `StateCommand::PauseHabit { habit, pause }` / `StateCommand::PauseSeries { head, pause }` (the adapter-resolved `PlannedPause`; default from = today's day-start, whole-window-identical to now) | The engine derives the through-date leg, stores the span, one clock leg stamps the triple; the badge renders the active posture | Refusals unchanged (rule-less/tombstoned head typed-rejected; unchanged span the accepted no-op; a past start the typed refusal — R-4) |
| US-3/S2 | Habit badge / series chip | Observe | — display only | The badge renders the posture: active = "since <start> · through <picked day>", scheduled = "pauses <from> · through <through>" (Q2-A, R-8) | A lapsed pause re-arms as today; the display derivation is total (no failure state) |
| US-3/S3 | Habit row / card | Resume / cancel (clear) | `PauseHabit { pause: None }` / `PauseSeries { pause: None }` | Span and through-date clear together (one posture, badge hygiene as today) | Resume with nothing set: the accepted no-op |

### US-4 — Undo a reopen exactly

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-4/S1 | Overlay (US-1) | Reopen a closed entry | `StateCommand::ReopenTimeEntry { id }` | Applied (US-1/S3–S4); one journal entry with the pre-image | Refusals as US-1/S3 |
| US-4/S2 | Global undo | Undo | `ActionId::Undo` inverse | The row restores closed with exact pre-reopen values and stamps; if the reopen closed a runner, that closure is NOT resurrected by this undo (it was a separate command's fact — undo it separately) | Undo past the entry: nothing-to-undo notice |
| US-4/S3 | Global undo | Undo an adjust that closed an open entry | `ActionId::Undo` inverse | The pre-image restores the open row (end `None`, stamps exact) — the D23 fence retired (R-7) | Start/stop tracking entries keep refusing (R-7): the picker rows project `undoable == false` |

### US-5 — Schedule a pause for later

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-5/S1 | Habit row / card pause affordance | Open the pause editor | — view intent (the existing opener) | The editor mounts showing **Starts** (default today) and **Through** fields (the ruled layout; Q5's pick renders it) | Editor not mountable: the typed refusal posture as today |
| US-5/S2 | The editor's fields | Read the defaults | — display only | Starts = today, Through = the draft's through-date; nothing dispatched | — |
| US-5/S3 | The start field | Set a future start date | — nothing (staged) | The draft stages the start; no command, no state change | A past date: the picker's prevention choice (stage-1 recorded) blocks or arms the refusal |
| US-5/S4 | The editor's commit | Commit | `StateCommand::PauseHabit { habit, pause: PlannedPause }` / `PauseSeries { head, pause }` (the adapter resolved both instants via this device's calendar) | The engine validates (`until > from`; from's first covered date not before today), stores the span, derives the through-date leg, one clock leg stamps the triple; **the habit keeps counting, streaks/quotas accrue, nudges keep firing** (nothing is paused yet) | Past start: the typed refusal surfaces as the notice, nothing applies; unchanged span: the accepted no-op |
| US-5/S5 | Habit badge / series chip | Observe | — display only | The scheduled badge renders ("pauses <from> · through <through>", R-8); coverage is unchanged until the start instant | The display derivation is total (no failure state) |
| US-5/S6 | The badge, after the start instant | Observe | — display only (containment at `t`; no sweep) | The badge flips to the active posture; coverage begins (windows inside the span excuse); nudges disarm automatically | — |
| US-5/S7 | CLI `habits pause` / `repeat --pause` | Run with `--from <date>` | `StateCommand::PauseHabit` / `PauseSeries` (the same adapter resolution) | The scheduled span routes; the receipt/list phrase carries the span | Unknown subject or a past `--from`: typed error, nothing applies |

### US-6 — Edit or cancel a pause

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-6/S1 | The pause editor over an existing pause | Open it | — view intent | The editor shows the current span (start and through fields populated) | Editor not mountable: the typed refusal posture as today |
| US-6/S2 | The through field (active pause) | Extend the end; commit | `PauseHabit { pause: PlannedPause }` (new `until`) | The span updates; newly-inside windows re-derive as covered (misses dissolve, streaks heal — derived at read) | A past start in the same edit: the typed refusal (R-4) — nothing applies |
| US-6/S3 | The start field (scheduled pause) | Move the start; commit | `PauseHabit { pause: PlannedPause }` (new `from`) | The span updates; no stats effect (it never covered anything) | A start before today: the typed refusal |
| US-6/S4 | The editor's clear affordance (or `habits resume` / `repeat --resume`) | Cancel / resume | `PauseHabit { pause: None }` / `PauseSeries { pause: None }` | Span and through-date clear together; the badge clears; a scheduled pause's countdown simply never fires | Nothing set: the accepted no-op |
| US-6/S5 | Global undo | Undo any pause edit or cancel | `ActionId::Undo` inverse | The previous posture (none / scheduled / active) restores exactly (the row pre-image; R-7) | Undo past the entry: nothing-to-undo notice |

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
    Picker[Pause picker - Starts default today + Through] -->|US-5/S4 commit| SpanMint[Engine validates - stores span - derives through-date]
    Picker -->|US-5/S3 future start staged| Scheduled[Scheduled span - nothing paused yet]
    Scheduled -->|US-5/S5 display| SchedBadge[Badge: pauses from - through]
    Scheduled -->|US-5/S6 start instant passes| Active[Containment at t - coverage begins - nudges disarm]
    SpanMint -->|US-3/S2 display| Badge[Badge: paused since - through]
    SpanMint -->|US-6/S2 extend end| ReDerived[Newly-inside windows re-derive - misses dissolve]
    SpanMint -->|US-6/S4 clear| Cleared[Span and through-date clear together]
    SpanMint -->|US-6/S5 undo| RestoredPosture[Previous posture restored - pre-image exact]
    CliPause[CLI pause --from --until] -->|US-5/S7| SpanMint
```

## 6. Wiring inventory

| ID | Surface file | Widget | Callback | Adapter seam | ActionId | Commands | Row addressing | Journey steps | Test |
|---|---|---|---|---|---|---|---|---|---|
| W-1 | ui/compositions/track-entries.slint | `PressableRow` inline control (the armed delete's sibling; only on closed rows) | track-entry-reopen-clicked | `adapter/seams/tracking.rs` new `on_track_entry_reopen_clicked` | — | — seam resolves the row's id then routes W-2's ActionId | the row's pushed index mirror (the adapter holds the id; the index seam resolves it — the delete grammar) | US-1/S1, US-1/S2 | crates/taskboard-ui-slint/tests/journeys/track_entry_reopen_journeys.rs::us1_s1_overlay_rows_carry_reopen_on_closed_rows; crates/taskboard-ui-slint/tests/journeys/track_entry_reopen_journeys.rs::us1_s2_reopen_control_resolves_the_row_id |
| W-2 | src/adapter/seams/tracking.rs | — | — | the adapter's route arm (new id, existing `route` path) | TaskTrackEntryReopen | StateCommand::ReopenTimeEntry | one-shot row target (the delete's target law) | US-1/S3, US-1/S4 | crates/taskboard-ui-slint/tests/journeys/track_entry_reopen_journeys.rs::us1_s3_reopen_dispatches_the_command; crates/taskboard-ui-slint/tests/journeys/track_entry_reopen_journeys.rs::us1_s4_running_timer_closes_first |
| W-3 | src/models.rs + src/presentation.rs | rows projection | — display only (a projection push, no callback) | the fold gains the per-row reopen affordance flag (closed && not tombstoned) | — | — display only | row model flag | US-1/S1, US-1/S5 | crates/taskboard-ui-slint/tests/journeys/track_entry_reopen_journeys.rs::us1_s1_overlay_rows_carry_reopen_on_closed_rows; crates/taskboard-ui-slint/tests/journeys/track_entry_reopen_journeys.rs::us1_s5_reopened_row_renders_running |
| W-4 | crates/taskboard-app/src/commands/track.rs | — | — | CLI arg routing only | — | StateCommand::ReopenTimeEntry; StateCommand::ReopenHabitTimeEntry | CLI `track reopen <id>` (id resolves both families) | US-2/S1, US-2/S2 | crates/taskboard-app/tests/cli/cli_track_reopen.rs::us2_s1_cli_reopen_routes_by_family; crates/taskboard-app/tests/cli/cli_track_reopen.rs::us2_s2_unknown_id_typed_error |
| W-5 | src/models.rs + src/presentation.rs | habit badge + recur chip | — display only (a projection push, no callback) | the badge gains the span's posture legs (active "since · through" per ruled Q2-A; scheduled "pauses · through" per R-8; the containment gates at presentation.rs:8307/:2327 and models.rs:3095 ride chunk 2's predicate) | — | — display only | badge fields | US-3/S1, US-3/S2, US-3/S3, US-5/S5, US-5/S6 | crates/taskboard-ui-slint/tests/journeys/pause_span_journeys.rs::us3_s2_badge_carries_span_start; crates/taskboard-ui-slint/tests/journeys/pause_span_journeys.rs::us5_s5_scheduled_badge_renders; crates/taskboard-ui-slint/tests/journeys/pause_span_journeys.rs::us5_s6_badge_flips_active_at_start; crates/taskboard-ui-slint/tests/journeys/habit_family_journeys.rs::us3_s1_pause_commit_unchanged; crates/taskboard-ui-slint/tests/journeys/habit_family_journeys.rs::us3_s3_resume_unchanged |
| W-6 | adapter (global undo route) | — | — | the existing undo inverse route (no new seam) | — | — inverse of W-2/W-4/W-7's commands (no new command) | n/a | US-1/S6, US-4/S1, US-4/S2, US-4/S3, US-6/S4, US-6/S5 | crates/taskboard-ui-slint/tests/journeys/track_entry_reopen_journeys.rs::us4_s2_undo_restores_closed_row_exactly; crates/taskboard-ui-slint/tests/journeys/track_entry_reopen_journeys.rs::us1_s6_undo_after_overlay_reopen; crates/taskboard-ui-slint/tests/journeys/track_entry_reopen_journeys.rs::us4_s1_reopen_applied_in_undo_walk; crates/taskboard-ui-slint/tests/journeys/pause_span_journeys.rs::us6_s4_cancel_clears_the_triple; crates/taskboard-ui-slint/tests/journeys/pause_span_journeys.rs::us6_s5_undo_restores_the_posture; crates/taskboard-domain/src/undo/tests.rs::us4_s3_undo_of_a_closing_adjust_restores_the_open_row |
| W-7 | the pause editor composition + src/adapter seams | the picker's Starts field (the ruled layout; default today) | habits-pause-start-edited | the pause draft's new staged field + the amended pause-commit routing (`PlannedPause`; the adapter resolves both instants via the days.rs helpers — the start field is draft-only, the commit is the existing pause-commit affordance re-routed) | — | StateCommand::PauseHabit; StateCommand::PauseSeries | draft field | US-5/S1, US-5/S2, US-5/S3, US-5/S4, US-6/S1, US-6/S2, US-6/S3 | crates/taskboard-ui-slint/tests/journeys/pause_span_journeys.rs::us5_s1_pause_editor_opens_with_today_default; crates/taskboard-ui-slint/tests/journeys/pause_span_journeys.rs::us5_s2_picker_shows_start_and_through_fields; crates/taskboard-ui-slint/tests/journeys/pause_span_journeys.rs::us5_s3_future_start_stages_without_dispatch; crates/taskboard-ui-slint/tests/journeys/pause_span_journeys.rs::us5_s4_commit_plans_the_scheduled_span; crates/taskboard-ui-slint/tests/journeys/pause_span_journeys.rs::us6_s1_editor_shows_current_span; crates/taskboard-ui-slint/tests/journeys/pause_span_journeys.rs::us6_s2_extend_end_re_derives; crates/taskboard-ui-slint/tests/journeys/pause_span_journeys.rs::us6_s3_scheduled_start_moves |
| W-8 | crates/taskboard-app/src/commands/habits.rs + repeat.rs | — | — | CLI arg routing only (the pause verbs' `--from`, default today; the receipts' span fields) | — | StateCommand::PauseHabit; StateCommand::PauseSeries | CLI `habits pause --from --until`; `repeat --pause --from` | US-5/S7 | crates/taskboard-app/tests/cli/cli_pause_span.rs::us5_s7_cli_pause_from_plans_the_scheduled_span |

W-3/W-5's reason for `—` in Commands: pure display projections —
the pause verbs (W-7's commit, US-3/S3, US-6/S4) and the reopen
commit (W-2) are the only dispatchers. W-6 carries no new command:
the undo inverse restores the journaled pre-image (R-7's
classification change lives in the engine plan). W-7's start field
is draft-only — the commit is the existing pause-commit affordance
re-routed to the reshaped payload.

## 7. Command-contract delta

| Kind | Name | Payload sketch | Journeys |
|---|---|---|---|
| StateCommand | `ReopenTimeEntry` (new) | `id: TimeEntryId`. Planner: unknown id the accepted no-op (the delete's absent law) or typed refusal — the engine plan's ledger decides (delete uses no-op; adjust uses typed); already-open target the typed no-op; stamps `end = None` + fresh `end_stamp`, bumps `updated_at`, applies the close-all law (R-5) to any runner, journals `PreImage::TimeEntry`. Undoable. | US-1, US-2, US-4 |
| StateCommand | `ReopenHabitTimeEntry` (new) | `id: HabitTimeEntryId`. The twin over the habit family; journals a new `PreImage::HabitTimeEntry` variant (the journal's additive serde law). Undoable. | US-2, US-4 |
| StateCommand | `PauseHabit` (payload reshaped) | `habit: HabitId`, `pause: Option<PlannedPause>` with `PlannedPause { from, until }` — the adapter resolves both instants (start default today; the ruled Q3), the engine validates (`until > from`; from's first covered date not before today — R-4), stores the span, derives the through-date leg (display + the legacy wire key), one clock leg stamps the triple; `pause: None` resumes/cancels. Undoable (pre-image; R-7). | US-3, US-5, US-6 |
| StateCommand | `PauseSeries` (payload reshaped) | `head: TaskId`, `pause: Option<PlannedPause>` — the twin over the recurring series; the same validation, derivation and undo law; the recurrence walks apply the same containment (R-6). | US-3, US-5, US-6 |
| ActionId | `TaskTrackEntryReopen` (new) | Slug `task.track-entry-reopen` (the `TaskTrackEntry*` family's naming); pointer route via W-1's seam; keyboard parity through the row walk (no preset chord — the family is pointer-driven with walk stops, D-P13 posture). | US-1 |

No new `UiRequest`. The reflection command's payload reshape (legs the
walk supplied removed) is engine-internal — the implementation plan's
decision ledger carries it; it implies no journey.

## 8. Verification plan

- **Journey tests** (step-ID-named,
  `crates/taskboard-ui-slint/tests/journeys/track_entry_reopen_journeys.rs`
  and `crates/taskboard-ui-slint/tests/journeys/pause_span_journeys.rs`):
  `us1_s1_overlay_rows_carry_reopen_on_closed_rows`,
  `us1_s2_reopen_control_resolves_the_row_id`,
  `us1_s3_reopen_dispatches_the_command`,
  `us1_s4_running_timer_closes_first`,
  `us1_s5_reopened_row_renders_running`,
  `us3_s2_badge_carries_span_start`,
  `us4_s2_undo_restores_closed_row_exactly`,
  `us5_s1_pause_editor_opens_with_today_default`,
  `us5_s2_picker_shows_start_and_through_fields`,
  `us5_s3_future_start_stages_without_dispatch`,
  `us5_s4_commit_plans_the_scheduled_span`,
  `us5_s5_scheduled_badge_renders`,
  `us6_s1_editor_shows_current_span`,
  `us6_s2_extend_end_re_derives`,
  `us6_s3_scheduled_start_moves`,
  `us6_s4_cancel_clears_the_triple`,
  `us6_s5_undo_restores_the_posture`;
  domain undo test (`crates/taskboard-domain/src/undo/tests.rs` test
  module — the citation path amended 2026-12-16 at stage 2 per the
  chunk-4 plan's C4-9: the test lives in the `undo` module's
  `tests.rs`, not `src/undo.rs`; a factual path correction of a
  plan-invented citation, not a design change):
  `us4_s3_undo_of_a_closing_adjust_restores_the_open_row`;
  CLI tests (`crates/taskboard-app/tests/cli/` — the paths amended
  2026-12-16 at stage 2 per the chunk-4 plan's C4-9: the CLI suite's
  house layout is `tests/cli/`, where every `cli_*` test file lives):
  `us2_s1_cli_reopen_routes_by_family`, `us2_s2_unknown_id_typed_error`,
  `us5_s7_cli_pause_from_plans_the_scheduled_span`.

  Plan-invented names bound to the behavior-bearing tests (#1285 law —
  the invented names exist only to give the narrative steps evidence
  cells; a dead target reads MISSING at plan time, never a pass):

test-alias: us1_s6_undo_after_overlay_reopen -> crates/taskboard-ui-slint/tests/journeys/track_entry_reopen_journeys.rs::us4_s2_undo_restores_closed_row_exactly
test-alias: us4_s1_reopen_applied_in_undo_walk -> crates/taskboard-ui-slint/tests/journeys/track_entry_reopen_journeys.rs::us1_s3_reopen_dispatches_the_command
test-alias: us3_s1_pause_commit_unchanged -> crates/taskboard-ui-slint/tests/journeys/habit_family_journeys.rs::us2_s2_pause_commit_routes_the_exact_command
test-alias: us3_s3_resume_unchanged -> crates/taskboard-ui-slint/tests/journeys/habit_family_journeys.rs::us2_s3_resume_routes_the_none_clear_leg

  (The two habit-family bindings target existing tests on purpose:
  the picker's ENTRY affordance and the resume/clear leg keep their
  existing evidence; the picker's NEW start field carries its own
  names above.)
- **Seam tests**: exact-command assertions on the W-2 route (the
  `ReopenTimeEntry` payload's id), the W-7 commit (the `PlannedPause`
  payload's resolved instants), and the CLI routing tests in W-4/W-8
  (workspace-root resolution contract, `crates/taskboard-app/tests/`).
- **Fold/presentation tests**: the row-affordance flag and the
  badge's posture fields assert typed model facts (flags, an
  active/scheduled enum, instants) — never label text; the domain
  fold proptests, the two-device walks, and the containment proptest
  family live in the implementation plan's chunks.
- **Kiosk gates**: the overlay stays unmountable on kiosk (R-3, the
  existing D-TS6 gate); no journey step claims kiosk dispatch; the
  CLI is the kiosk path (US-2, US-5/S7); the pause display renders
  on kiosk (D-P13).
- **Manual**: the reopened row's rendered span copy, the badge's
  active/scheduled phrasings, and the picker's start-field placement
  — judged only by the stage-3 walkthrough protocol (no text
  assertions anywhere).

## 9. Definition of done

- [x] Operator rulings recorded (2026-12-14): Q1 = A, Q2 = A, Q3
      amended (user-settable start, default now), Q4 = A, the
      reflection drops = yes; this plan ACCEPTED as amended — the
      journeys reflect the rulings
- [x] Q5 (the picker's start-control layout) RULED **A** 2026-12-14
      (#1524) — the second, always-visible "Starts" date field; the
      picker journeys render the ruled layout (sheet §2.3, layout A)
- [ ] `scripts/ux-coverage.sh .artifacts/plans/2026-12-14-time-storage-unification-ux-plan.md --gate --root .` exits 0
- [ ] Every P1 story's journey completes end-to-end including escapes
- [ ] Walkthrough protocol executed at stage 3; findings resolved or homed
- [ ] All matrix absences carry rulings; census slice lands with the UI
      chunk (`task.track_entry_reopen` new row; `habit.pause`,
      `task.recur_pause`, `task.track_entries_open` cells amended)
- [ ] Non-goals filed as backlog issues
