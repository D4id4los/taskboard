# [Plan] Time-storage unification — chunk 2: engine (reopen, reflection, scheduled pause) — Stage-1 Plan

- **Date**: 2026-12-15
- **Kind**: stage-1 chunk plan (three-stage dispatch, chunk 2) — the
  engine-side command, undo, and containment-reader slice of the
  accepted time-storage unification round. No code in this commit.
- **Branch**: `feat/engine-reopen-reflection-pause`, worktree
  `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-feat-engine-reopen-reflection-pause`,
  cut at `origin/main` `2a780979a` (chunk 1 MERGED as PR #1948,
  `1ccf26625` — its migration 0033, row shapes, `FieldStamp`,
  `PauseSpan`, the `effective_*` helpers and the interim reflection
  mint are all on this branch's base; every anchor below was read at
  this tip).
- **Origin**: the parent plan
  `.artifacts/plans/2026-12-14-time-storage-unification-plan.md` §0
  decisions **D7's command half, D8's reopen clause, D9–D11, D18–D24**
  and §3 (chunk 2's covers; RULED — nothing here re-opens a ruling);
  chunk 1's landed plan
  `.artifacts/plans/2026-12-14-time-storage-unification-chunk1-storage-migration-plan.md`
  (its §10 amendments included); the UX journey plan
  `.artifacts/plans/2026-12-14-time-storage-unification-ux-plan.md`
  (US-1…US-6 engine-level rows, §7 command-contract delta, R-4…R-7);
  the operator rulings recorded on #1522/#1524 (2026-12-14: rulings
  1–8, the Q3 amendment, Q5 = Option A — all read on the issues);
  issue **#1944** (this chunk owns the durable `large_enum_variant`
  resolution); AGENTS.md §5/§7/§10; `docs/testing_strategy.org`
  §6.1–6.2, §9, §13.
- **Status**: READY — every open question resolved below with a
  recorded decision (§1 D-e1…D-e17). **No operator question blocks
  stage 2** (§9): three scope deltas are recorded deviations forced by
  verified code facts (D-e1, D-e9, D-e10), each with its reason.

## 0. Verified anchors (all read in this worktree at the branch tip)

The parent plan's §8 anchor record was taken at `6def4d20c`/`5defa55d8`
(pre-chunk-1). **Chunk 1's landing moved nearly every anchor below**;
these are the current numbers, read at `2a780979a` + chunk 1
(`1ccf26625` is an ancestor of the branch tip).

| Fact | Anchor |
|---|---|
| `StateCommand` enum | `messages.rs:23` |
| Tracking payloads (the reopen verbs' family pattern) | `StartTracking` `messages.rs:441`, `StopTracking` `:453`, `StartHabitTracking` `:465`, `StopHabitTracking` `:475`, `LogTime` `:484`, `AdjustTimeEntry` `:504` (the no-clear-an-end doc `:497-499`), `DeleteTimeEntry` `:520` |
| Pause payloads (pre-reshape) | `PauseSeries { head, until: Option<NaiveDate> }` `messages.rs:534-539`; `PauseHabit { habit, until: Option<NaiveDate> }` `:683-688` |
| Reflection payload (pre-reshape) | `RecordReflection { cadence, day, window, text, mood, energy, flags }` `messages.rs:701-719`; `UpdateReflection` `:728` |
| `UpdateSettings { settings: SettingsSnapshot }` — the enum's size driver | `messages.rs:864-880` ("Never journaled, never persisted" in its doc); `SettingsSnapshot` measures **216** bytes |
| `AddReminderRule` payload (serde `#[serde(default)]` precedent) | `messages.rs:319-339` |
| `CommandOutcome` enum (externally tagged, serde-pinned #993) | `command.rs:363-364` |
| Planner signature (`now`, `author`, `day: DayCalendar` all injected) | `plan_command` `command.rs:1371-1380` |
| Close-all helpers (the reopen arm's reuse) | `close_all_open` `command.rs:785-802` (stamps `end = Some(now)` + `updated_at = now`, entry-id ascending, touched tasks ascending); `close_all_open_habits` `:809-824` |
| Tracking arms (close-all posture, idempotent repeat, flush order) | `StartTracking` `command.rs:3001-3098` (the no-op gate `:3021-3027`, dismissal reuse `:3063-3084`, target op last `:3085-3090`), `StopTracking` `:3099-3141`, `StartHabitTracking` `:3142`, `StopHabitTracking` `:3207` |
| Adjust/Delete arms (the no-op laws the reopen mirrors) | `AdjustTimeEntry` `command.rs:3288-3332` (mask law `:3301-3310`, `ClosedSpan::try_new` `:3318`), `DeleteTimeEntry` absent-law `:3333-3348` |
| Pause arms (pre-reshape) | `PauseHabit` `command.rs:3913-3941` (validate-then-no-op order `:3919-3930`, one clock leg `:3933`), `PauseSeries` `:4119-4151` (RMW under `clocks.recur`/`authors.recur` `:4136-4141`) |
| Reflection arms (the interim mint chunk 1 landed) | `RecordReflection` `command.rs:3965-4029` — the interim mint `at = now` with the legs ignored `:4004-4009`, the `try_new` validation chunk 2 removes `:3974-3982` |
| `CommandError::InvalidReviewWindow` | `command.rs:228`; sole producer `:3981-3982`; domain test `:14466`; app slug map `crates/taskboard-app/src/commands/mod.rs:985` |
| `CommandError::InvalidHabitPause` | `command.rs:194-198`; sole producer `:3922-3925`; domain test `:16583`; same slug map |
| The completion live-member law (D18 reader 9) | `command.rs:1665` (`next_live_after(&rule, series_reference_date(task, day, now))`) |
| `HabitClocks.paused_until` — the ONE pause clock leg | `habit.rs:465` |
| `PauseSpan` (chunk 1 landed; chrono `DateTime<Utc>` pair, measures 24 B) | `habit.rs:526-537` |
| `Habit.pause_span: Option<PauseSpan>` (chunk 1 inert) | `habit.rs:609` (doc `:596-608` names chunk 2 as the writer); legacy `paused_until: Option<NaiveDate>` `:595` |
| `RecurRule.pause_span: Option<Box<PauseSpan>>` (chunk 1 inert) | `recur.rs:699`; legacy `paused_until` `:679` |
| `pause_covers_window` (the D-H5 grain law's home) | `habit.rs:738-751` — date-based `(kind, start, until)` today |
| The walk readers (D18 readers 2–4) | `streak` covered arm `habit.rs:1019-1032` (the termination law `:1025-1031`), quota walk `:1464`, `best_streak` `:1518`, the proptest reference walk `hf1_reference_walk` `:2314` (`:2326` covered arm) |
| The nudge gate (D18 reader 6) | `tracker_eligible` `reminders.rs:1433`; the date gate `:1448` (`paused_until.is_some_and(|until| until >= today)`); the no-stored-arm-state doc `:1443-1447` |
| `next_live_after` (D18 reader 7) | `recur.rs:1042-1075` (`:1048` fn, `:1062` the `paused_until` match); the live-members walk `:1216`/`:1281` ride it unchanged |
| The mint walk's skip/jump (D18 reader 8) | `recur.rs:2399-2401` (`rule.paused_until.is_some_and(|p| cursor <= p)` + `next_after`) |
| Calendar vocabulary (NOT chrono dates — the crate's `time` types) | `days::window_start(date, day_start_time, offset)` `days.rs:19`; `DayCalendar` `days.rs:212-218` with `today` `:222`, `calendar_date` `:232`, `instant` `:236`, `day_first_instant` `:244`, `day_end` `:250` |
| `entry_window` (chunk 1's derivation; the mint reshape's consumer-side twin) | `reflection.rs:335` |
| `TimeEntry` (chunk 1's stamps in place) | `tracking.rs:52-86` (`start_stamp`/`end_stamp` fields; the minting-vs-leniency doc `:38-50`); `FieldStamp` `:25`; `effective_start_stamp` `:109`, `effective_end_stamp` `:121`; habit twins `habit_time.rs:91`/`:99` |
| `PreImage` enum | `journal.rs:161-250` (`TimeEntry` `:182-185`; **no `HabitTimeEntry` variant**); the retired-variant decode-only precedent `:186-194` |
| `JournalEntity` / `EntityStamps` / `UndoField` | `journal.rs:275-302` / `:305+` / `:340-388` (each appended-last law stated in place) |
| `JournalEntry` (what the journal persists: command + facts; NOT outcomes) | `journal.rs:51-79` |
| The classifier | `undo.rs:640-903`: `PauseSeries` already journaled `:697-700`, the `AdjustTimeEntry` fence `:768-789`, start/stop refusals `:808-819`, `PauseHabit` → `HabitPolicy` `:847-855`, reflection refusals `:856-864`, convert composites keep `HabitPolicy` `:865-878` |
| The arm-agnostic capture (no `UpsertHabitTimeEntry` arm today) | `journaled_pre_images` `undo.rs:286`; the capture match `:1061-1156` (the `_ => continue` `:1149`) |
| The watermark (no `UpsertHabitTimeEntry` arm today) | `watermark_of` `undo.rs:1161-1196` |
| The board-scope tag map (no reopen arms today) | `undo.rs:940-1035` (`PauseSeries` `:949`, the habit arm group `:1023-1032`) |
| The inverse-class decision | `undo.rs:1879-1963` (`PauseSeries => UpdateTask` `:1886`, `AdjustTimeEntry` `:1913`) |
| The inverse syntheses | `UpdateTask` `undo.rs:2118-2130` (the changeset path), `DeletedTimeEntry` `:2545-2565` (the absent-row guard law), `UpdateHabit` `:3075+` (per-field diffs — no pause leg), `AdjustTimeEntry` `:3002-3027` (**its `pre.end: None` divergence is "unreachable" only while the fence stands** — comment `:3021-3023`) |
| `task_changes_from_pre`'s recur leg (the series pause-undo's restore path, unchanged) | `undo.rs:3623-3626` under `UndoField::Recur` |
| `plan_undo`'s action-level restore slots (the verbatim-restore precedent) | the DeletedBoard board-row block `undo.rs:1340-1383`; the #900 rule-resurrect "verbatim — a re-stamp would forge a different stored fact" `:1426-1438`; the catalogue-inheritance law `:1321-1323` |
| The `LogHabit` close-all-omission precedent (undo restores the command's row, not the side-effect rows) | `undo.rs:831-837` |
| The synthesis-only catalogue-verb precedent | `TombstoneHabitEvent`/`RestoreHabitEvent` `messages.rs:660-675` ("catalogue verb only — never surfaced as a UI/CLI surface") |
| UI pause dispatch sites (compile-forced patch) | `router.rs:1955-1965` (`HabitPauseCommit`/`HabitResume`), `:2011-2021` (`SeriesPauseCommit`/`SeriesResume`), `ctx.pause_draft: Option<NaiveDate>` `:1338`, test sites `:3703-3713` |
| UI `RecordReflection` construction (compile-forced patch) | `adapter/walk.rs:445` |
| UI `DispatchOutcome` + the #1944 allow | `router.rs:693-716` (comment `:695-702`, `#[allow(clippy::large_enum_variant)]` `:704`) |
| CLI pause sites (compile-forced patch) | `commands/habits.rs:348-370` (`pause_on`, the `until` arg, receipt reads `paused_until`), `commands/repeat.rs:257-263` |
| CLI reflection construction (compile-forced patch) | `commands/reflection.rs:141` |
| CLI error-slug map (compile-forced patch) | `commands/mod.rs:985` |
| `UpdateSettings` construction sites (the #1944 boxing patch) | `taskboard-app/src/config_watcher.rs:109`, `commands/sync.rs:778`, `focus.rs:933`, `:1011`, `ui_requests.rs:1053`; destructure `taskboard-state/src/actor.rs:974`; tests `taskboard-state/tests/suite/settings.rs:101`, `suite/reminders_deadline.rs:459` |
| Measured sizes (probe test in this worktree, deleted after) | `size_of::<StateCommand>()` = **224**; `SettingsSnapshot` **216**; `HabitEvent` **104**; `ReminderRule` **104**; `TimeEntry` **192**; `HabitTimeEntry` **192**; `TaskChanges` **200**; `HabitChanges` **128**; `PauseSpan` **24**; `Option<PauseSpan>` **24** (niche); `Option<NaiveDate>` **4**; `(DateTime, DateTime)` **24**; `RestoreTask`/`RestoreTimeEntry` payloads are `Box`ed (`messages.rs:859-861`, `:914-917`) |
| State snapshot corpus | `crates/taskboard-state/tests/snapshots.rs` (`snap()` `:147-185`: the persisted dump includes the **journal** — commands verbatim — and the memory≡disk asserts `:150-170`); scenarios embedding `RecordReflection` journal entries: `s39a`/`s39b`/`s39c`/`u4` `_persisted_state.snap` (fixture dispatches at `snapshots.rs:1399`, `:2837`); **no** snapshot scenario dispatches a pause today |
| Mutations pins at risk (§5 carries the full shift table) | `scripts/mutation-accepted.txt` |

## 1. Decisions register

The parent's D7-command-half/D8/D9–D11/D18–D24 are RULED and restated
only where this plan adds mechanics. Numbered `D-e*`, each with its
reason.

### D-e1. #1944's durable resolution: box `UpdateSettings.settings`, delete the allow (measured, not assumed)

`size_of::<StateCommand>()` is **224** today, and its driver is
`UpdateSettings { settings: SettingsSnapshot }` (payload 216 + 8-byte
tag) — **not** the pause payloads. Chunk 1's comment premise
(`router.rs:695-702`: "the pause-payload reshape grows the enum
further") is measured false: the reshaped `PauseHabit`/`PauseSeries`
payloads (`habit/task id` + `Option<PlannedPause>` = 24 B niche)
land ~170 B below the ceiling; the new reopen variants land ~200 B
below it; `RecordReflection` **shrinks** ~28 B (the `day` +
`window` legs go). The `#[allow]` would stay "needed" forever while
suppressing a live signal whose cause chunk 2 can kill at the source.

Decision (issue #1944's option "box the large payloads in
`messages.rs`", corrected target):
1. `UpdateSettings` gains `settings: Box<SettingsSnapshot>`. Serde
   transparent (Box delegates to T); the variant is never journaled,
   never persisted (`messages.rs:864-871` doc) — zero
   persisted-format impact.
2. The ~9 mechanical construction/destructure sites (§0 table) wrap
   in `Box::new(...)` / deref through the destructure.
3. The enum drops to the next-largest unboxed payload (`HabitEvent` /
   `ReminderRule`, both 104) + 8 = **112**. `DispatchOutcome::Command`
   follows it down; the ≥200 B variant difference that fires clippy
   disappears → the `#[allow(clippy::large_enum_variant)]` at
   `router.rs:704` is **removed** and the constraint comment
   (`:693-702`) replaced with a short note naming #1944 and the
   boxing decision.
4. A domain test pins the layout: an exact
   `assert_eq!(size_of::<StateCommand>(), <measured>)` (expected 112;
   stage 2 records the actual compiled value) with a comment naming
   #1944 and the re-measure procedure — a tripwire, not a ceiling (a
   legitimate variant growth must re-run the measure and re-pin with
   cause, never silently).
5. Rejected: boxing `DispatchOutcome::Command` (~98 construction
   sites — chunk 1 measured and rejected the churn), keeping the
   allow (leaves the live lint suppressed forever on a premise the
   probe falsified).

### D-e2. The reopen commands (parent D9, mechanics)

`StateCommand::ReopenTimeEntry { id: TimeEntryId }` and
`StateCommand::ReopenHabitTimeEntry { id: HabitTimeEntryId }`
(appended near the tracking family in `messages.rs`, the additive
enum law — old journals decode unchanged). Planner law per arm
(the arms sit beside the tracking family in `command.rs`, after
`DeleteTimeEntry` `:3333-3348`):

1. Unknown id → the accepted no-op (the `DeleteTimeEntry` absent law,
   `command.rs:3334-3339`). Habit twin over `app.habits.time_log`.
2. Already-open target → the typed no-op (the idempotent-repeat law).
3. Otherwise, in order: **close-all first** (R-5/Q4-A) —
   `close_all_open(app, now)` + `close_all_open_habits(app, now)`
   (`command.rs:785`/`:809`) close every open entry of BOTH families
   at the same `now`; the target's row is among them when open — it
   is not (guarded by 2), so the target keeps its closed identity;
   then the target's row: `end = None`, `end_stamp = Some(FieldStamp {
   clock: now, by: author })` (**fresh**, never the old stamp — the
   tombstone-per-field law, D8's reopen clause), `updated_at = now`;
   `start`/`start_stamp` untouched.
4. Actions: the closed rows' upserts (both families, entry-id
   ascending), the reopened row's upsert, `flush_ops` for the touched
   tasks and `board_flush` for the touched habit boards (the
   `StopTracking` shape `:3113-3133`); the outcome is
   `CommandOutcome::EntryReopened { entry }` /
   `HabitTimeEntryReopened { entry }` (new outcomes; `CommandOutcome`
   is not journaled — `journal.rs:51-79` carries only command+facts —
   so the additions are in-memory additive).
5. **Chunk-3 boundary note**: the reopen mint writes the fresh
   `end_stamp` (parent §3's acceptance pins it) while the pre-existing
   planners still mint `start_stamp`/`end_stamp: None` (their stamp
   writes are chunk 3's D8 slice — `close_all_open` likewise keeps
   stamping `end`/`updated_at` only). Interim rows synthesize via the
   `effective_*` helpers (`tracking.rs:109`/`:121`) — consistent,
   convergent, and chunk 3 unifies the writers.
6. Undo: D-e5 below. Serde: new variants are additive; old journals
   decode (the additive enum law).

### D-e3. The reflection payload reshape (parent D7's command half)

`RecordReflection` loses the `day` and `window` legs
(`messages.rs:701-719` → `{ cadence, text, mood, energy, flags }`);
the mint (`command.rs:3965-4029`) drops the `try_new` validation and
the legs' destructuring, keeping `at = now`, the empty-record no-op,
and the rating mints verbatim. `CommandError::InvalidReviewWindow`
loses its only producer (`command.rs:3981-3982` verified; the domain
test `:14466` and the app slug map `commands/mod.rs:985` are the only
other references) → the variant is **removed together with the legs**
(chunk 1's D-c7 note), and the slug map arm goes with it
(compile-forced). Serde: old payloads carrying `day`/`window` decode
on new builds (no `deny_unknown_fields` anywhere — grep verified);
new payloads on old builds do not (the standing no-downgrade posture).
`UpdateReflection` untouched (`at` never moves). `ReviewWindow` and
`entry_window` (`reflection.rs:335`) stay — the read-side derivation.

### D-e4. The pause command reshape (parent D19/D4, mechanics)

`PlannedPause { from: DateTime<Utc>, until: DateTime<Utc> }` (plain
struct, `habit.rs` beside `PauseSpan` — the A1 posture: no invariant
beyond the instants). `PauseHabit { habit, pause:
Option<PlannedPause> }` and `PauseSeries { head, pause:
Option<PlannedPause> }` REPLACE the `until: Option<NaiveDate>` leg
(`#[serde(default)]` on the new leg — old payloads decode with
`pause = None`, the D19 serde pin; new payloads on old builds do not
decode, standing posture). `RecurRule.pause_span` is
`Option<Box<PauseSpan>>` — the write boxes (`recur.rs:699`).

Adapter-side resolution (the ruled D19 law; the **minimal
compile-forced patch** in this chunk, the real picker being chunk 4's):
the UI commit seams (`router.rs:1955-1965`/`:2011-2021`, test sites
`:3703-3713`) and the CLI (`habits.rs:348-370`, `repeat.rs:257-263`)
resolve both instants through their `DayCalendar` — `from` =
`window_start(today, day_start_time, offset)` (the ruled default;
`days.rs:19`), `until` = `window_start(through + 1, …)` (the D4
morning-instant law). The CLI receipts stay device-local shapes
(the chunk-1 D-c9 posture): they keep reading `paused_until` back.

Engine law per arm (validate → no-op → mint, the P-7 order; the
existing arm's order at `command.rs:3919-3930` is the shape):

1. Subject resolution unchanged (`live_habit` / `live_task` → rule).
2. **Validation** (typed, before the no-op check):
   a. `until > from` → new `CommandError::InvalidPauseSpan` (the
      `ClosedSpan` posture, `command.rs:3318`).
   b. The no-backdating floor → new
      `CommandError::PauseStartInThePast { habit-or-head, from }`:
      refuse when `day.today(from) < day.today(now)` **and** the
      commanded `from`-date is not exactly the stored span's
      from-date (see D-e5's exception). Date-granular on the engine's
      calendar (`day.today`, the existing arm's vocabulary
      `command.rs:3920`).
3. **No-op**: the commanded `Option<PlannedPause>` equal to the
   stored span (value-equal, both `None` and both `Some`) → the
   accepted no-op (the MoveTask posture; the existing
   `paused_until == *until` check `:3928` re-targets the span).
4. **Mint** — the D20 triple under ONE clock leg, atomically:
   `pause_span = pause`, `paused_until = derived_through_date(pause,
   day)` (D-e6), `clocks.paused_until = now` (habit) /
   `clocks.recur = now; authors.recur = author` (series, the existing
   RMW shape `command.rs:4136-4141`). `pause: None` clears span and
   date together and still bumps the clock leg (badge hygiene, the
   existing clear path's shape).
5. **Derived through-date** (D-e6): the engine derives the legacy
   date leg from the span at every pause write — never the adapter.

### D-e5. The no-backdating exception for unchanged-start edits (recorded deviation, forced by D19's own extend law)

D19 verbatim ("`from`'s first covered date not before today") collides
with D19's own editing laws: extending an active pause (US-6/AC-1,
`pause_extend_end_re_derives_coverage`) carries the stored span's
aged `from` — a from-date strictly before today — which the verbatim
rule would refuse. Resolution: the floor fires only when the
commanded span **newly asserts** a past start:

> refuse iff `today(from) < today(now)` **and** `today(from)` ≠
> `today(stored_span.from)` (no stored span ⇒ refuse any past from).

Ruled-case audit: fresh default today → passes; fresh future start →
passes; fresh yesterday → refuses (the ruling verbatim); extend with
unchanged start → passes (the exception); active start moved to
today/future → passes (D19's convert-to-scheduled); active start
moved to an *earlier but still past* date → refuses (D19's "an active
pause's start cannot be backdated"); scheduled start moved freely
among ≥ today dates → passes; scheduled start moved before today →
refuses. `pause: None` skips validation (nothing asserted). This is a
narrowing of D19's one-line form, not a new law — recorded so stage 3
reviews the boundary tests, not the ruling.

### D-e6. The through-date derivation and the span→window projection (parent D4/D18's boundary rules, exact formulas)

Two pure helpers live in `habit.rs` beside `PauseSpan` (single-source,
D15):

1. **Write-side derivation** (the engine, at every pause write):
   `derived_through_date(span, day) -> LocalDate` — the last local
   date whose day-interval intersects `[from, until)`: start at
   `d = day.calendar_date(span.until)`; if
   `days::window_start(d, day.day_start_time, day.offset) >= span.until`,
   step `d` back one day (`pred_opt`, floor `LocalDate` MIN).
   For every commanded shape (`until` = `window_start(through + 1)`,
   D19) this is exactly the picked through-day; a foreign mid-day
   `until` degrades gracefully and never matters — the date leg is
   display/legacy only, never authoritative (parent D4's leniency).
2. **Read-side projection** (the walks):
   `span_covers_window(kind, window_start_date, span, day) -> bool` —
   covered iff the window's `[first_day, last_day]` (the existing
   `period_after` arithmetic `habit.rs:747`) lies inside
   `[from_date, through_date]` where `from_date =
   day.calendar_date(span.from)` and `through_date` is formula 1 —
   the D18 whole-window grain pinned proptest-wide (a partially
   covered window counts normally; "paused through Sunday" ends at
   Monday's day-start).
3. **The instant predicate** (nudge gate, and chunk 4's badge gates
   via the same function):
   `habit_is_paused_at(habit, t) -> bool` =
   `habit.pause_span.is_some_and(|s| s.from <= t && t < s.until)` —
   the D18 one-question predicate verbatim.
4. **The legacy fallback (load-bearing for series)**: `RecurRule`
   spans are NOT backfilled (parent D6) — every rule paused before
   this chunk stores `paused_until` with **no span**. The projections
   therefore take both fields: span `Some` → containment; span
   `None` + date `Some` → **the legacy date law** (covered iff
   `last_day <= paused_until` — today's `pause_covers_window`
   semantics verbatim); both `None` → uncovered. Recorded deviation
   from parent D4's "the projections consult the span alone": that
   leniency governs span-vs-date *disagreement* on rows that carry
   both; D6's explicit promise ("the through-date keeps them fully
   functional — zero data risk") governs date-only rows, and chunk 2
   must honour it or every pre-chunk-2 series pause un-pauses. The
   migration backfills every paused habit row, so the fallback is
   unreachable for house-written habit rows (documented at the
   helper).

### D-e7. The D18 reader rewrite (current anchors, exact scope)

Every production reader changes from a date comparison to the D-e6
projection; each keeps its `day: DayCalendar` in scope already:

| Reader | Current anchor | Rewrite |
|---|---|---|
| `pause_covers_window` | `habit.rs:746` | re-signed to the projection+fallback helper (D-e6.2); the D-H5 doc stays |
| `streak` covered arm | `habit.rs:1019-1032` | the arm consults the projection; the stop-at-first-covered law stands (the covered set is contiguous — parent D18's termination argument; the scheduled case makes today simply live) |
| quota walk covered arm | `habit.rs:1464` | same |
| `best_streak` covered arm | `habit.rs:1518` | same |
| `hf1_reference_walk` | `habit.rs:2314`/`:2326` | the proptest reference walk calls the same helper (it must mirror production, never re-implement) |
| nudge gate | `reminders.rs:1444-1450` | `habit_is_paused_at(habit, now)` OR the legacy fallback (span-None rows keep today's `until >= today` disarm); a scheduled pause keeps nudges armed until the start instant, disarming with no sweep |
| `next_live_after` | `recur.rs:1048-1075` | signature grows `day: DayCalendar`; the resume jump computes the projected through-date (fallback per D-e6.4) then the existing `next_after` step |
| mint walk skip/jump | `recur.rs:2399-2401` | a member date inside the projected `[from_date, through_date]` is not minted; members before a scheduled start mint normally; callers pass their `day` |
| completion live-member law | `command.rs:1665` | rides `next_live_after`'s new signature (`day` in scope) |
| the live-members walk | `recur.rs:1216`/`:1281` | rides `next_live_after` unchanged otherwise |

Chunk-3/4 carry (not this chunk): the fold duel legs (`merge.rs`), the
wire keys (`appdata.rs`), the UI badge gates `presentation.rs:8307`/
`:2327-2338`/`:1966`/`:1991` and `models.rs:1006-1016`/`:1139-1142`/
`:3095-3104`. **Interim behaviour, recorded**: between chunk 2 and
chunk 4 those UI gates still read the date leg — an *active* pause
renders exactly as today (the derived date equals the picked day),
while a *scheduled* pause renders as active-paused (the D20
mixed-fleet cost, self-healing at chunk 4; nothing ships between
chunks). The reminder engine is engine-side and is rewritten here, so
nudges behave correctly from this chunk on.

### D-e8. The journal additions (parent D9/D11.iii, exact variant set)

1. `PreImage::HabitTimeEntry { id: HabitTimeEntryId, before:
   Option<Box<HabitTimeEntry>> }` (`journal.rs:161+`, appended,
   mirroring `PreImage::TimeEntry` `:182-185`).
2. `JournalEntity::HabitTimeEntry(HabitTimeEntryId)` (appended last —
   the `Ord` law, `journal.rs:275-302`).
3. `EntityStamps::HabitTimeEntry(DateTime<Utc>)` (the row's
   `updated_at`; appended).
4. `UndoField::PausedUntil` (appended — the pause-inverse guard's
   refusal leg).
5. The capture arm `PersistenceAction::UpsertHabitTimeEntry` joins
   `journaled_pre_images`' match (`undo.rs:1061-1156`) and
   `watermark_of` (`:1161-1196`). Scope note: `LogHabit`'s deliberate
   close-all omission is untouched — it captures through
   `journaled_habit_event_images` (`undo.rs:831-837`), a different
   function; the start/stop verbs journal `NotUndoable` facts (no
   pre-images at all, `undo.rs:808-819`), so the new arm changes
   journal content only for the new reopen-habit verb.
6. Serde: all additive-appended; old journals decode unchanged; new
   journals do not decode on old builds (the standing posture — §4).

### D-e9. The undo machinery: verbatim-restore synthesis verbs (recorded deviation — parent D10's "invertible via pre-image restore" needs a vehicle)

The pinned exactness (US-4/AC-1 "exact pre-reopen values and stamps";
`undo_of_a_reopen_restores_the_closed_row_exactly`) cannot ride the
mask verbs: `AdjustTimeEntry` structurally cannot express "clear an
end" (`messages.rs:497-499`) and re-stamps `updated_at`, and
`ReopenTimeEntry` re-mints fresh stamps — either would forge a
different stored fact, the exact harm the #900 rule-resurrect law
names (`undo.rs:1429-1433`: "a re-stamp … forging a different stored
fact"). The fence's retirement also un-ghosts
`InverseClass::AdjustTimeEntry`'s "unreachable `pre.end: None`"
comment (`undo.rs:3021-3023`) — the closing-adjust inverse needs the
same vehicle.

Decision — the `TombstoneHabitEvent`/`RestoreHabitEvent` precedent
(`messages.rs:660-675`: catalogue-only, never a UI/CLI surface), two
new synthesis-only verbs:

- `RestoreTimeEntryVerbatim { entry: Box<TimeEntry> }`
- `RestoreHabitTimeEntryVerbatim { entry: Box<HabitTimeEntry> }`

Planner arms (beside `RestoreTimeEntry`, mirroring its shape):
row-present guard (an update-restore, unlike the hard-delete
resurrect's absent-row guard `undo.rs:2559`), restore the payload
verbatim — stamps included, nothing re-derived, no span predicate
(the restore posture) — enqueue the row's op / habit board flush,
outcome `Applied`. Classification arms exist for match totality
(journaled passthrough, `undo.rs:879-888`'s shape). Inverse
syntheses:

- `InverseClass::ReopenTimeEntry` / `ReopenHabitTimeEntry` (new):
  resolve the target's `before: Some` pre-image, guard the row's
  `updated_at` against the watermark (`UndoField::UpdatedAt`), emit
  the verbatim verb. The close-all rows the reopen closed are NOT
  restored (their closures are separate facts — the `LogHabit`
  precedent `undo.rs:831-837`, UX US-4/S2's escape).
- `InverseClass::AdjustTimeEntry` gains the closing branch:
  `pre.end == None && current.end.is_some()` → emit the verbatim verb
  (the open row restored exact); the mask branch stays for
  value-edits (its re-stamp semantics are the house's update-inverse
  law, unchanged).
- `us4_s3` (the UX plan's nominated domain test) lands as
  `undo.rs`'s `us4_s3_undo_of_a_closing_adjust_restores_the_open_row`.

### D-e10. The pause-undo reclassification (parent D11.vi/D20/R-7; the verified asymmetry)

Verified: **`PauseSeries` is already journal-invertible** — its
classifier arm sits in the `journaled_pre_images` group
(`undo.rs:697-700`) and its inverse rides
`InverseClass::UpdateTask` (`:1886`) restoring the whole rule
(span included) through `TaskChanges.recur` under the
`clocks.recur` watermark (`undo.rs:3623-3626`). Only `PauseHabit`
carries the `HabitPolicy` fence (`:847-855`, fenced because
`HabitChanges` has no pause leg — the UpdateHabit synthesis
`:3075+` diffs mask fields only). Parent D19/D20's "the pause verbs
leave HabitPolicy" overstates: the series half already left.

Decision for the habit half — a new `InverseClass::PauseHabit`
whose synthesis: resolve the `PreImage::Habit` before-row, guard
row-live + `clocks.paused_until` against the watermark
(`UndoField::PausedUntil`), and restore **the pause triple only**
(field-scoped, never the whole row — a whole-row verbatim upsert
would revert concurrent non-pause field edits the per-field-clock
guards protect) via one more synthesis-only verb:

- `RestoreHabitPause { habit: HabitId, pause: Option<PauseSpan>,
  paused_until: Option<NaiveDate>, clock: DateTime<Utc> }` — sets
  exactly the triple, upserts, board-flushes; **no validation** (the
  restore posture: an undo is not a forward intent; D-e5's floor is a
  forward law and would otherwise refuse restoring every aged active
  posture — the pinned `undo_of_a_pause_restores_the_previous_posture`
  demands none/scheduled/active restore exactly, byte-exact including
  the pre's clock).

The classifier's `PauseHabit` arm → `journaled_pre_images(app,
actions)`; the HabitPolicy fence keeps exactly the convert composites
(`undo.rs:865-878`, D11.vi verbatim). `undo_of_a_pause_restores…`
pins the classification with a typed `matches!` on
`InverseClass`-observable behaviour (the journal facts are
`PreImages`, the inverse plans the restore verb).

### D-e11. Redo of an aged pause refuses typed — accepted, today's shape preserved (recorded consequence)

Redo re-plans the journaled forward command through `plan_command`
(`journal.rs:60`'s "redo re-plans it"), so the D-e5 floor applies at
redo time: a pause minted days ago (its `from` now before today, no
stored span to trigger the exception) refuses typed, nothing applied,
the redo head stays. Today's law already refuses long-aged pause
redos through the `until < today` floor (`command.rs:3919-3927`) —
chunk 2 widens an existing refusal shape, it does not introduce the
asymmetry (undo restores verbatim, redo re-asserts intent). If the
operator ever wants redo to bypass the floor, the fix is a scoped
validation carve-out in the redo path — recorded here so the
consequence is findable, not hidden.

### D-e12. The start/stop refusals stay, doc re-worded (parent D9's fence law)

`StartTracking`/`StopTracking`/`StartHabitTracking`/
`StopHabitTracking` keep `NotUndoableReason::TrackingSurface`
(`undo.rs:808-819`; serde variant untouched) with the doc re-worded
to the true surviving reason: the multi-row composite (a stop closes
N rows across two families plus dismissal side effects — the #506
one-inverse-command precedent), not structural impossibility now that
`ReopenTimeEntry`/`ReopenHabitTimeEntry` exist.
`start_stop_tracking_stay_refused_with_the_reworded_reason` pins the
variant with a typed `matches!` (never text). The classifier's
`AdjustTimeEntry` fence arm (`undo.rs:768-789`) is deleted to plain
`journaled_pre_images`.

### D-e13. ADR 0017 amendment note

A dated note in `docs/adr/0017-*.org`: the D23 asymmetry (a history
edit can never resurrect a running timer) is dead as of this chunk —
`ReopenTimeEntry`/`ReopenHabitTimeEntry` are the sanctioned
resurrection verbs and a closing adjust is undoable via pre-image
restore; the law that survives is narrower and stands: an
`AdjustTimeEntry` payload still offers no way to *clear* an end
(`messages.rs:497-499` unchanged) — a history edit never clears an
end; only the reopen verbs do. The arm comments that cite the dead
asymmetry (`command.rs:3311-3316`, `undo.rs:3021-3023`) are updated
in the same commit.

### D-e14. CommandError variant set (additions + removals together)

Add `InvalidPauseSpan` and `PauseStartInThePast { subject, from }`;
remove `InvalidReviewWindow` (D-e3) and `InvalidHabitPause` (its sole
producer `command.rs:3922-3925` dies with the reshape; the variant's
other references are the test `:16583` and the slug map — same
disposition as `InvalidReviewWindow`, the ruled D7 logic applied to
the twin). `CommandError` is serde-derived (`command.rs:363`) but
never journaled (`journal.rs:51-79`) — same-build receipts only, so
additive/ removal is safe within the round. The app slug map
(`commands/mod.rs:985`) gains the two new slugs and loses the two
dead ones (compile-forced).

### D-e15. Compile-forced consumer patches (the chunk-1 D-c9/§10 precedent, enumerated)

The parent §3 non-goal "no UI, no CLI" binds *new surface*; the
payload reshapes make four existing construction sites fail to
compile, and §7 of the UX plan requires the commit seams to route the
new payload. Sanctioned mechanical patches, nothing more:

1. `router.rs:1955-1965`, `:2011-2021`, `:3703-3713` — the pause
   commits resolve `PlannedPause` via the adapter's calendar (today's
   default, through + 1's window-start; the picker's start FIELD and
   its journeys are chunk 4's W-7).
2. `adapter/walk.rs:445` + `commands/reflection.rs:141` — drop the
   `RecordReflection` legs (the walks keep their window computation
   for gating; only the payload legs go).
3. `commands/habits.rs:348-370`, `commands/repeat.rs:257-263` —
   resolve `PlannedPause` via the CLI's resolved calendar; the
   `--from` flag stays chunk 4 (D23); the receipts read the derived
   `paused_until` back (device-local shape, free to change).
4. `commands/mod.rs:985` — the slug map arms (D-e14).
5. The `UpdateSettings` boxing sites (D-e1).

Any *behavioural* change beyond "the same pause intent now routes the
ruled payload" in these sites is a boundary violation — STOP and
report.

### D-e16. Chunk-2 vs chunk-3 boundary, exact

**Chunk 2 touches NO function in `merge.rs` or `pipeline.rs`.**
Verified roles: `pipeline.rs` composes `merge.rs` primitives and owns
no policy (its module doc, `pipeline.rs:2-16`); the fold duel
(`authored_doc_wins` `merge.rs:143`, `fold_time_entries` `:1182`,
`fold_habit_time_entries` `:1286`, `fold_habits` `:1386`), the wire
records/encode (`appdata.rs`), and `push.rs` are chunk 3's D8/D12/D13
slice. Chunk 2's file set: `messages.rs`, `command.rs`, `habit.rs`,
`reminders.rs` (the gate body only), `recur.rs`, `journal.rs`,
`undo.rs`, `docs/adr/0017-*.org`, plus D-e15's enumerated consumer
patches and D-e1's boxing sites. Nothing in chunk 2 changes a type a
fold reads (`PauseSpan` is chunk 1's; the fold adopts whole rows
today and per-field in chunk 3) — the wire carriage of
`pause_span`/stamps is untouched here. The storage crate is untouched
(no schema change, no codec change, `.sqlx/` regen not needed —
chunk 2 plans no query).

### D-e17. Merge-hold classification: **NOT held**

Chunk 2 changes no wire format and no migration: `appdata.rs` and the
storage crate are outside its file set (D-e16); `connect.rs`'s count
literal stays 33 (chunk 1 landed it). The journal IS local persisted
state, and a journal written by a chunk-2 build carries new
`StateCommand` variants (unknown-variant decode failure), the
reshaped `RecordReflection`/`PauseHabit`/`PauseSeries` payloads
(required-leg mismatch on old builds), and the new
`PreImage`/`JournalEntity`/`EntityStamps`/`UndoField` variants. An
**older build loading a newer journal fails at decode** — that is
exactly the already-ruled compatibility law: the standing
no-downgrade posture (parent D7 "new payloads on old builds do not
decode, the standing posture"; D11 "no journal retention or replay
change"; D19's serde pins), the same law every additive journal
variant has landed under (the retired-variant decode-only precedents,
`journal.rs:186-194`). Old journals on new builds decode unchanged
(additive serde + `#[serde(default)]` legs). Journals are
single-device local state — there is no cross-device reader to hold
the merge for. The PR body states this classification with the
evidence above; the dispatcher hands off at PR-green as normal.

## 2. Test catalogue (TDD; parent §3's acceptance list is the floor)

Every commit green (the 2026-12-13 ruling: no deliberately red
commits — where a test is written first and observed red, the command
+ failing-assertion summary goes into the green commit's body). No
sleeps (`tokio::time::pause`/`advance` where the actor clock
matters); typed `matches!`/structural assertions only; no text
assertions (the slug map is compile-covered, not string-asserted); no
quality ceilings; clock discipline — every fixture uses anchored
instants and constructed `DayCalendar`s (`FixedOffset`), never the
wall clock (`docs/testing_strategy.org` §6.1–6.2; the containment
proptest fixtures come from the injected calendar and a probe grid).

Domain (`crates/taskboard-domain`):

1. `reopen_time_entry_stamps_end_none_and_closes_the_runner` — exact
   `CommandPlan`: a running task entry and a running habit entry both
   close at the same `now` (both families), the target's `end = None`
   + fresh `end_stamp (now, author)` + `updated_at = now`, flush ops
   ride the touched rows (the `StartTracking` shape).
2. `reopen_time_entry_already_open_is_the_typed_noop` /
   `reopen_time_entry_unknown_id_is_the_accepted_noop`.
3. The habit twins (`ReopenHabitTimeEntry`): mirror both, plus the
   close-all-across-families observation (a running task entry closes
   when a habit entry reopens).
4. `undo_of_a_reopen_restores_the_closed_row_exactly` — values AND
   stamps (the pre-image's `end_stamp` byte-exact; the close-all
   rows' closures NOT resurrected — US-4/S2).
5. `undo_of_a_reopen_habit_entry_restores_exactly` (twin).
6. `us4_s3_undo_of_a_closing_adjust_restores_the_open_row` — the
   fence arm is gone; the inverse emits the verbatim restore
   (pre-adjust `end = None` + stamps exact).
7. `start_stop_tracking_stay_refused_with_the_reworded_reason` —
   typed `matches!(…, NotUndoableReason::TrackingSurface)` after the
   doc re-word.
8. `record_reflection_mints_at_and_no_window` — the reshaped payload
   plans exactly one upsert with `at == now`; the legs are gone from
   the enum; an old-shaped payload (with `day`/`window` keys) still
   decodes (the serde-compat pin).
9. `pause_habit_mints_span_and_derived_through_date` — exact plan:
   the span stored verbatim, the through-date derived by the engine's
   calendar matching the picked day (a constructed night-owl calendar
   included), one clock leg stamps the triple; the series twin boxes
   into `RecurRule.pause_span` and rides `clocks.recur`.
10. `pause_start_before_today_refused_typed` /
    `pause_end_before_start_refused_typed` /
    `pause_unchanged_span_is_the_noop`.
11. `pause_none_clears_the_triple` (cancel/resume; badge hygiene).
12. The edit laws: `pause_extend_end_re_derives_coverage` (the
    stored-from exception exercised: an aged active pause extends),
    `pause_scheduled_start_moved_freely`,
    `pause_active_start_to_future_converts_to_scheduled`,
    `pause_active_start_moved_to_earlier_past_date_refused` (D-e5's
    boundary), `pause_edit_with_unchanged_aged_start_passes` (the
    exception's exact equality pin).
13. `undo_of_a_pause_restores_the_previous_posture` — pre-images
    journaled; none/scheduled/active postures restore byte-exact
    (triple + clock); the HabitPolicy fence keeps only the convert
    composites (typed match).
14. `redo_of_an_aged_pause_refuses_typed` (D-e11's recorded
    consequence, pinned so it is a contract, not an accident).
15. Journal round-trips: a journal containing the new commands and
    `PreImage::HabitTimeEntry` decodes; an old journal decodes
    unchanged; an old `PauseHabit { until }` payload decodes
    pause-less; an old `RecordReflection` with the legs decodes.
16. `state_command_stays_boxed_small` — the D-e1 layout pin
    (`assert_eq!` on the measured post-boxing size; comment names
    #1944).
17. `update_settings_receipt_round_trip` — the boxed payload
    serializes identically to today's form (the #993 posture over
    `UpdateSettings`).

**The containment proptest family** (the D18 readers; every fixture
from constructed calendars + bounded strategies):

18. Whole-window grain: a window partially inside the span counts
    normally (D-H5 pinned, both period kinds).
19. The through-date boundary: `until` at a day-start ⇒ through = the
    previous day, across constructed `FixedOffset`s and a DST-gap
    fixture (the `days::window_start` transition-aware arithmetic).
20. `habit_is_paused_at` over a probe grid of instants ×
    scheduled/active/lapsed/none spans (scheduled: nothing paused
    before `from`).
21. The nudge gate: disarm-while-active, arm-while-scheduled (firing
    until the start instant), the legacy fallback (span-None rows
    keep today's date law).
22. The recur walk: skip/resume across scheduled and active spans;
    members before a scheduled start mint; `next_live_after` stays
    strictly-after `from` (the existing property, re-pinned with the
    new signature).
23. The streak walk's termination across a scheduled pause (today
    live ⇒ today's rules; the walk stops at its first covered window
    or first miss — never descends unbounded).
24. **The legacy-fallback characterization**: a date-only paused row
    (span `None`) walks byte-identically to today's date law
    (proptest-wide — the D6-compat guarantee for un-backfilled
    series).
25. The zero-drift companion (chunk 1's pin keeps holding): minted
    spans project the picked through-day for every calendar in the
    strategy.

State (`crates/taskboard-state`) — new snapshot sequences (new
`.snap` files only; §5):

26. A reopen + undo sequence (the runner closed first; the undo
    restores exact) — the engine-level journey for US-1/US-4.
27. A pause-span sequence (mint → edit-extend → undo) — the engine
    level of US-5/US-6.
28. The memory≡disk asserts (`snapshots.rs:150-170`) hold with the
    new journal shapes (no code change expected — the asserts are
    field-structural).

App (compile-forced surfaces, structural only):

29. The slug map compiles for the new/refused variants (covered by
    the suite; no text assertions).

Mutation boundary (the §13 pairing law: `--file` always with an
unanchored `--re`; `scripts/mutants-gate.sh` is the ONLY spelling;
`--in-place --test-tool nextest --test-workspace=false`, no
`--jobs`; a **bounded changed-lines pass ≤ 30 min total**; the
two-mode law — the gate's `--preflight` floor check + TMPDIR
redirection apply, a long shard never holds the quality-gate lock):

```sh
scripts/mutants-gate.sh -p taskboard-domain --file crates/taskboard-domain/src/command.rs --re 'reopen|pause'
scripts/mutants-gate.sh -p taskboard-domain --file crates/taskboard-domain/src/habit.rs --re 'pause|covers|paused_at'
scripts/mutants-gate.sh -p taskboard-domain --file crates/taskboard-domain/src/recur.rs --re 'pause|next_live'
scripts/mutants-gate.sh -p taskboard-domain --file crates/taskboard-domain/src/reminders.rs --re 'tracker_eligible|paused'
scripts/mutants-gate.sh -p taskboard-domain --file crates/taskboard-domain/src/undo.rs --re 'Reopen|Pause|AdjustTimeEntry|Verbatim'
scripts/mutants-gate.sh -p taskboard-domain --file crates/taskboard-domain/src/journal.rs --re 'HabitTimeEntry|PausedUntil'
```

Kill targets: the no-op laws, the close-all reuse, the D-e5 validation
boundaries, the projection boundaries (whole-window grain, the
day-start through-date rule), the fallback selection, the verbatim
restore's guards. New equivalent survivors are reported, never pinned
by an agent (§5).

## 3. Non-goals (hard boundaries; STOP and report if a build seems to force one)

No wire-record change (`appdata.rs` untouched); no fold change
(`merge.rs` untouched — D-e16); no `pipeline.rs`/`push.rs` change; no
storage change (no migration, no codec, no `.sqlx/` regen); no UI
surface (the picker's start field, the reopen control, the badge
legs, the census — chunk 4's W-1…W-8); no new CLI flag (`--from` is
chunk 4's D23); no `docs/ux-surface-census.org` edit; no
`scripts/mutation-accepted.txt` edit (stage 3 only reports shifts);
no `reminders.rs` touch beyond the `tracker_eligible` gate body and
its tests (the `AtInstant` type is untouched — the parent's chunk-3
warning); the coverage trio never runs locally (CI's Code Coverage
job is the oracle).

## 4. Merge-hold classification (the dispatcher's question, answered)

**NOT held** — evidence in D-e17. One paragraph for the PR body: this
chunk adds no wire key, no migration, no storage codec change; the
journal is single-device local state and its new variants ride the
ruled no-downgrade posture (old builds cannot read newer journals —
already true of chunk 1's rows; old journals decode unchanged here).

## 5. Snapshots and mutation pins (what legitimately moves)

**Insta snapshots** (`crates/taskboard-state/tests/snapshots/`):
- CHANGE (4 files, one cause): `s39a`/`s39b`/`s39c`/`u4`
  `_persisted_state.snap` — the journaled `RecordReflection` command
  blocks lose the `day`/`window` legs (the snapshot dumps the journal
  verbatim, `snapshots.rs:147-185`). Their `_published_tail` twins
  are unchanged (the tail carries sync/undo-view/last-updated only,
  no commands).
- Everything else unchanged: no existing scenario dispatches a pause
  (verified by grep), the reshaped pause payloads therefore enter the
  corpus only via the NEW sequences of catalogue items 26–27 (new
  `.snap` files, planned additions), and the `UpdateSettings` boxing
  is invisible (the variant is never journaled and settings are not
  in `PersistedState`).

**Mutation-accepted pins** (current numbers; stage 3 reports the
shifted survivors for the operator's editorial re-pin — no agent ever
edits the file; the parent §0 D16 chunk-2 list, corrected to
post-chunk-1 numbers):

| File | Pins | Chunk 2 effect |
|---|---|---|
| `command.rs` | `:1294` ×3, `:2396`, `:2410` | stay (all chunk-2 command.rs edits are below them in `plan_command`) |
| `command.rs` | `:3715` | **shifts** (the reopen arms land above it, in the tracking-family region `:3348+`) |
| `habit.rs` | `:3355` | **shifts** (the `:746` rework + the walk-arm edits + new helpers all sit above) |
| `recur.rs` | `:104`, `:106`, `:895` | stay (edits at `:1048+`/`:2400+` are below) |
| `recur.rs` | `:1100` | **shifts** (inside the `next_live_after` region's rewrite) |
| `reminders.rs` | `:65`, `:228` ×2, `:1069` | stay |
| `reminders.rs` | `:1638` ×2 | **shifts** (the gate edit at `:1444-1450` — a shift the parent D16 list missed; reported) |
| `undo.rs` | `:343` | stays (above every chunk-2 edit) |
| `undo.rs` | `:1403`, `:1527`, `:1545`, `:3703`, `:3716`, `:3863`, `:3864` | **all shift** (the classifier rewrite `:768-855`, the capture/watermark arms `:1091+`/`:1161+`, the scope map `:949+`, the class/synthesis additions) |
| `tracking.rs` | `:538`, `:547` | stay (decision: no `tracking.rs`/`habit_time.rs` edit — the reopen mint is inline in the command arms, the close-all helpers already exist, no extraction) |
| `merge.rs`/`pipeline.rs`/`appdata.rs`/others | — | stay (untouched files) |

## 6. Estimated diff

~450 domain (`messages.rs` ~90, `command.rs` ~140, `habit.rs` ~90,
`recur.rs` ~40, `reminders.rs` ~15, `journal.rs` ~30, `undo.rs` ~85)
+ ~25 consumer patches (D-e15) + ~600 test. The ADR 0017 note rides
the commit that retires the fence.

## 7. Risks

1. **The undo machinery's surface** — D-e9/D-e10 add two+one
   synthesis-only verbs and three inverse classes; the trap is
   re-deriving instead of restoring verbatim. The pinned exactness
   tests (catalogue 4–6, 13) are the net; a re-stamp is a finding.
2. **The D-e5 exception's boundary** — off-by-one on
   "stored-from-date equality" would refuse valid extends or accept
   backdating. Catalogue 12's boundary tests are the net.
3. **The legacy fallback** (D-e6.4) — getting it wrong un-pauses
   every pre-chunk-2 series (silent, data-visible). Catalogue 24's
   characterization proptest is the tripwire; stage 3 reviews the
   fallback selection first.
4. **The size pin** (D-e1.4) — if stage 2's measured value differs
   from the surveyed 112, the survey missed an unboxed payload >
   104 B: re-survey before widening the pin, and record which variant.
5. **Rebase onto chunk 3** — the chunks are order-independent but
   both edit `messages.rs`/`command.rs`; the rebase-dance law applies
   (AGENTS §8) if chunk 3 lands first.

## 8. Paste-ready Stage-2 prompt (implementation)

```text
You are the stage-2 IMPLEMENTATION agent for chunk 2 of the time-storage unification dispatch ("engine: reopen, reflection, and the scheduled pause", branch feat/engine-reopen-reflection-pause).

1. Read AGENTS.md, .artifacts/plans/2026-12-14-time-storage-unification-plan.md (§0 decisions D7's command half, D8, D9, D10, D11, D18-D24; §3), .artifacts/plans/2026-12-14-time-storage-unification-ux-plan.md (US-3..US-6, §7, R-4..R-7), and the stage-1 plan .artifacts/plans/2026-12-14-time-storage-unification-chunk2-engine-plan.md (ALL of it — its D-e1..D-e17 decisions, §2 test catalogue, §3 non-goals are binding) in the worktree /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-feat-engine-reopen-reflection-pause (branch feat/engine-reopen-reflection-pause). Recreate the worktree on that branch if missing (scripts/worktree-doctor.sh from /home/viktoria/nextcloud/viktoria/programming/taskboard first — nonzero exit: STOP and report; <branch>-v2 if the branch landed — AGENTS §8). The anchor checkout /home/viktoria/src/taskboard is STALE — never use it.
2. Implement exactly per the stage-1 plan, TDD, every commit standalone (rebase-merge hygiene). NO deliberately red commits (2026-12-13 operator ruling): tests and implementation land together in green commits; where a test was written first and observed red, the command + failing-assertion summary goes in the green commit's body. Hard rules: SPDX headers (MIT OR Apache-2.0), #![forbid(unsafe_code)] stays, no sleeps in tests (tokio::time::pause/advance where the actor clock matters), no text assertions (typed matches!/structural facts only), no quality ceilings, clock discipline (docs/testing_strategy.org §6.1-6.2) — every fixture uses anchored instants and constructed DayCalendars (FixedOffset), never the wall clock; typed matches! refusals.
3. Every cargo invocation routes through scripts/memory-gate.sh <command> — never bare cargo, never --no-verify on a hook. Your gate: the pre-commit hooks (automatic) plus the full suite ONLY as scripts/run-quality-gates.sh cargo nextest run --workspace (long-command discipline: backgrounded with interleaved polls and useful work between polls; commit all landed work BEFORE any wait; if the gate lock is contended and no useful work remains, commit, report "gate deferred: lock held by <holder>", and end the stage — the dispatcher runs the gate). NEVER run the bare quality-gate wrapper and NEVER the coverage trio locally (2026-12-04 operator ruling: CI's Code Coverage job is the oracle).
4. Run the scoped mutants shards via scripts/mutants-gate.sh exactly as §2's mutation-boundary block spells them (--file always paired with an unanchored --re; --in-place --test-tool nextest --test-workspace=false; no --jobs; the bounded ≤30 min changed-lines pass; the two-mode law: a long shard never holds the quality-gate lock). Kill survivors with boundary tests; NEVER edit scripts/mutation-accepted.txt — report shifted/new survivors instead.
5. Chunk boundaries are hard (stage-1 plan D-e16): do NOT touch appdata.rs, merge.rs, pipeline.rs, push.rs, anything under taskboard-storage-sqlite, docs/ux-surface-census.org, or scripts/mutation-accepted.txt. The ONLY sanctioned consumer patches are stage-1 plan D-e15's enumerated list (router.rs pause commits resolving PlannedPause via the calendar, walk.rs:445 + commands/reflection.rs:141 dropping the RecordReflection legs, habits.rs/repeat.rs pause resolution via the resolved calendar, commands/mod.rs:985 slug-map arms, the UpdateSettings boxing sites of D-e1) — no behavioural change beyond routing the ruled payload. If a build failure seems to force anything else, STOP and report instead of crossing the boundary.
6. No push, no PR — shipping is stage 3's task. Never push to or merge main.
7. Kill every background poller/waiter you started before you finish; commit all landed work before any wait.
8. Backlog issues: open/comment on `backlog:` GitHub issues autonomously for any out-of-scope finding (AGENTS §7 standing authorization) — "no push" never means "no issues"; list the issue numbers in your report.

Report: per-gate results, the named-test list with red-run evidence where applicable, the mutants shard results (incl. the measured state_command size pin value from D-e1.4), any deviation from the stage-1 plan and why.
```

## 9. Paste-ready Stage-3 prompt (review)

```text
You are the stage-3 REVIEW agent for chunk 2 of the time-storage unification dispatch (branch feat/engine-reopen-reflection-pause).

1. Read AGENTS.md, .artifacts/plans/2026-12-14-time-storage-unification-plan.md (§0, §3), the UX plan (US-3..US-6, §7, R-4..R-7), and the stage-1 plan .artifacts/plans/2026-12-14-time-storage-unification-chunk2-engine-plan.md; then review the full branch diff (git diff origin/main...HEAD) in /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-feat-engine-reopen-reflection-pause. Begin by rebasing onto origin/main (git fetch origin --prune; rebase onto origin/main dropping already-merged duplicates; push --force-with-lease only if history rewrote).
2. Functional focus (named traps from the origin): (a) the close-all law precedes the reopen stamp and closes BOTH families at one now (US-1/S4, R-5) — the runner's closure is NOT resurrected by the reopen's undo (US-4/S2); (b) unknown-id accepted no-op vs already-open typed no-op exactly per stage-1 D-e2; (c) the reopen stamps end=None with a FRESH end_stamp (never reuses the old one) and bumps updated_at; (d) undo of a reopen, of a closing adjust, and of a pause restores VERBATIM through the synthesis-only verbs (stage-1 D-e9/D-e10) — values AND stamps AND the pause triple's clock byte-exact; a re-stamp or a re-derived through-date at undo time is a finding; (e) the classifier fence at undo.rs's AdjustTimeEntry arm is gone, start/stop refusals remain with the re-worded TrackingSurface reason (variant name untouched — serde stability), and the HabitPolicy fence keeps ONLY the convert composites; (f) the reflection payload legs are removed together with InvalidReviewWindow (its disposition: sole producer, variant removed, slug-map arm removed), the mint stamps at=now, and an old-shaped payload still decodes; (g) the pause triple (span + derived through-date) mints under ONE clock leg, the engine derives the through-date (never the adapter), validation is ordered validate-then-no-op (P-7) with the D-e5 unchanged-start exception, and PauseSeries rides clocks.recur/authors.recur with the boxed span; (h) the containment rewrite preserves the whole-window grain (D-H5) and the day-start through-date boundary is proptest-pinned at constructed DST-gap fixtures; (i) every D18 reader of stage-1 D-e7 is rewritten and the scheduled posture keeps nudges armed and windows counting until the start instant; the legacy fallback (D-e6.4) keeps date-only series paused exactly as today (the characterization proptest is the pin); (j) the journal additions are exactly stage-1 D-e8's five items, additive-appended, old journals decode unchanged, and LogHabit's close-all omission is untouched; (k) an old PauseHabit { until } payload decodes pause-less and redo of an aged pause refuses typed (stage-1 D-e11's pin); (l) the #1944 resolution is exactly D-e1: UpdateSettings boxed, the allow REMOVED from router.rs, the size pin landed with the measured value; (m) the consumer patches are exactly D-e15's list — no UI/CLI surface, no behavioural change beyond routing the ruled payload; (n) no wire/storage/fold/UI-census changes leaked in (merge.rs, pipeline.rs, appdata.rs, taskboard-storage-sqlite untouched); (o) no test asserts text, sleeps, or pins wall-clock output — containment fixtures come from constructed calendars.
3. Code-quality mandate: beyond functional review, evaluate (a) code quality: naming, comment discipline (comments state constraints, not narration), idiomatic use of the approved stack, no dead code or speculative generality, test quality per AGENTS §5; (b) the Single Responsibility Principle: the crate-role boundaries of AGENTS §2 are the SRP line — a boundary violation is an SRP violation; (c) a single level of abstraction per function body: a function either orchestrates named operations or works in primitive data, never mixes. Findings are fixed on the branch like any other finding.
4. Re-run the gate yourself (pre-commit hooks + the full suite ONLY as scripts/run-quality-gates.sh cargo nextest run --workspace — long-command discipline: backgrounded with interleaved polls, commit all landed work before any wait, defer on a contended lock reporting the holder). NEVER the bare wrapper; the coverage trio never runs locally (CI's Code Coverage job is the oracle). Every cargo invocation routes through scripts/memory-gate.sh <command>; never --no-verify. Any failure is a finding.
5. Fix every issue directly on the branch (amend/reword — no duplicate-subject fixups).
6. Ship: push the branch, open the PR to main with gh, report the URL, and state the merge classification (stage-1 plan §4: NOT held — no wire/migration change; journals ride the ruled no-downgrade posture) in the PR body. Your scope ENDS at PR-open: do NOT watch CI (the dispatcher owns gh pr checks) and do NOT remove the worktree (the dispatcher owns teardown — AGENTS §7 dispatch discipline). main is protected: never merge.
7. Kill every background poller/waiter you started before you finish; commit all landed work before any wait.
8. Backlog issues: open/comment on `backlog:` GitHub issues autonomously for any out-of-scope finding; list the issue numbers in your report. Report the shifted mutation-accepted pins (stage-1 plan §5's table) for the operator's editorial re-pin — never edit the file yourself.

Report: verdict, findings (functional + mandate), what you fixed, the shifted-pins list, PR URL. Never merge; never touch main; never watch CI.
```

## 10. Operator questions

None block stage 2. Three recorded deviations are forced by verified
code facts, each with its reason in place: D-e1 (the #1944 resolution
targets `UpdateSettings`, the measured driver, not the pause payload
— #1944 itself delegates the choice to this plan), D-e9/D-e10 (the
verbatim-restore verbs — the #900/#1700 precedent applied; the parent
D10's "invertible via pre-image restore" needs a vehicle and the mask
verbs structurally cannot express it), D-e6.4 (the legacy fallback —
parent D6's own promise for un-backfilled series). One behavioural
consequence is recorded rather than asked (D-e11, redo of an aged
pause refuses typed — today's law already refuses long-aged pause
redos through the until floor; if the operator ever wants the redo
path exempt, it is a scoped carve-out in the redo validation). If the
operator disagrees with any of the three, the correction is small and
mechanical on the branch.
