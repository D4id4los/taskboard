# Chunk 6 plan — `review status` + `review stats` (the CLI read-only twins, US-7)

- **Date**: 2026-12-13
- **Branch**: `feat/cli-twin-review-stats` (chunk 6 of
  `.artifacts/plans/2026-12-07-cli-read-only-twins-dispatch-plan.md`,
  §10; Part II US-7 + W-9..W-11; ledger rows 15–17)
- **Worktree**: `../taskboard-WT-feat-cli-twin-review-stats`
- **Status**: PLANNED (stage-1 output; stage 2 implements, stage 3
  reviews and opens the PR)
- **Precondition**: satisfied — the operator accepted dispatch plan
  Part II in full (2026-12-12 rulings, dispatch plan header).

## 1. Scope

A new top-level clap group `review` (`Command::Review` holding
`ReviewCmd`) with exactly two read verbs:

- `review status` — today-view surfacing card's facts (ledger row 17,
  `review.walk_preview`): is the latest closed day window reviewed?
- `review stats` — the effort-calibration aggregates (ledger rows
  15–16, `review.ledger_display` + `review.stats_display`): the two
  configured trailing windows' estimated/actual/gap aggregates over
  one per-task ledger (the wider window's rows).

Non-goals (dispatch plan §10, binding): no walk verbs, no planner
verbs, no ledger mutations, no reflection edits (the `journal` family
exists — `ReflectionCmd`, cli.rs:1832+), no new engine command, no
wire change (`Request::Exec` relays the argv, commands/mod.rs
`route_for_ipc` comment), no GUI golden touched, no census edit
(chunk 7's).

## 2. Recorded decisions

**D1 — verb placement and names.** `Command::Review { cmd: ReviewCmd
}` slots in the `Command` catalogue after `Habits`/`Reflection`
(cli.rs, before `Export`), clap name `review` (default — equals the
symbol; no D-J1-style rename needed). `ReviewCmd::{Status, Stats}`,
no flags on either: the windows ride the live
`[ui] review_window_*_days` settings (`state.settings.review_window_short_days`
/`_long_days`, settings.rs:718-721 — the #1698 law the GUI follows,
models.rs:1636-1643) and the day selection is "the latest closed day
window" (domain law, reflection.rs:739 `review_due`). No `--days`
flag: a caller-tunable window would break the one-fold parity
contract (D3) and invites wall-clock-open windows. *Reason*: the
dispatch plan §4 item 1 names `review` as the dispatch's single new
top-level group; the census cell is the *facts*, not a window
editor.

**D2 — deterministic day/window selection.** `now` is captured once
at the read seam (`Utc::now()`, single-read capture per the clock law
— the same posture as `habits stats`, commands/habits.rs:1367); the
short/long windows derive via `taskboard_domain::trailing_days_window(now,
calendar.day_start_time, calendar.offset, days)` (days from the live
settings, `NonZeroU32` from the `ReviewWindowDays` mint) and the
status window via `taskboard_domain::review_due(&state.reflection,
calendar, now)` — both pure, bounds as data, never a wall-clock-open
range. Empty state on the floor cases (`review_due`'s `pred_opt`
None) is the typed empty, exit 0.

**D3 — producer decision: call-through, zero re-derivation.** The
aggregates come from `taskboard_domain::calibrate(state, window, now)`
(calibration.rs:122) — the *exact* fold the GUI's review pass calls
(models.rs:1656-1657). This is not the chunk-4 situation: chunk 4's
`files_board_roster` was card-relative GUI code and had to be
re-housed (commands/boards.rs roster_on doc); here the GUI's producer
is already a pure domain function, so calling it *is* the parity
guarantee — the window math cannot drift because there is one fold in
the tree. The status card's done-check is
`taskboard_ui_slint::presentation::review_done_day(&state.reflection,
calendar, now)` (presentation.rs:9354) called through, not copied —
the app already reaches UI-crate presentation items on read paths
(the `SettingsFact`/`StatusRemediationAction` precedent, dispatch
plan §2). The text lane renders the GUI's own phrase fns
(`presentation::review_window` :3641, `review_seconds_phrase` :3607,
`review_gap_phrase` :3619, `effort_phrase` :486) over the typed
seconds — the human lane speaks the GUI's ruled vocabulary without a
second formatter. `review_card_title`/`review_card_body`'s ruled
strings (spelled count words etc.) are NOT carried: those are the GUI
card's copy; the CLI's typed projection carries the facts the card
derives from (`done`, the window's day label, the cadence noun as a
canonical word). *Divergence risk*: none for stats (same fn); for
status, the done-check lives presentation-side — if it ever moves
into the domain, stage 3 should retarget the call, not duplicate it.

**D4 — calendar source.** The calendar handed to `calibrate` /
`review_due` / `review_done_day` derives from the published settings
snapshot's live day-start time with the device's current fixed UTC
offset — `state.settings.day_calendar(offset)` (settings.rs:791, the
`escalation.rs:515` pattern), offset from `chrono::Local::now()
.offset()` (the `resolved_day_calendar` convention, config.rs:2249).
*Reason*: the GUI's review pass receives exactly this calendar (live
settings day-start + boot-fixed offset); `resolved_day_calendar()`
reads the boot-time config preferences instead and would disagree
with the GUI after a live `config set ui.day_start_time`.

**D5 — projections (app-owned serde, never domain shapes).** In
`commands/output.rs`:

- `ReviewStatusView`: `done: bool`, `cadence: String` (the canonical
  cadence word, always `"day"` — the card is Day-cadence only per the
  #1434 ruling 22a), `window_day: Option<String>` (the latest closed
  window's ISO date label — present both when reviewed and when due;
  `None` only at chrono's date floor), `reviewed_day: Option<String>`
  (the recorded entry's day when `done`; `None` otherwise — equals
  `window_day` by the label-match law, kept as an explicit field so
  the JSON states the fact rather than implying it).
- `ReviewLedgerRow`: `task: String` (uuid), `title: String`,
  `completed: String` (ISO date of the `done` stamp, the GUI ledger's
  date-column form, models.rs:1669), `estimate_seconds: Option<i64>`,
  `actual_seconds: u64`, `tracked: bool`, `gap_seconds: Option<i64>`
  (`None` when not compared — never zero-counted, calibration.rs
  D-5).
- `ReviewWindowStats`: `estimated_seconds: u64`, `actual_seconds:
  u64`, `gap_seconds: i64`, `compared: usize`,
  `skipped_unestimated: usize`, `skipped_untracked: usize`,
  `empty: bool` (the domain aggregate verbatim plus the GUI's
  `empty` collapse flag — no fabricated percentages, the
  `habits stats` empty precedent output.rs:1516-1534).
- `ReviewStatsView`: `short: ReviewWindowStats`, `long:
  ReviewWindowStats`, `short_days: u32`, `long_days: u32` (echo of
  the configured window lengths — the scripting consumer's window
  bounds without recomputing), `ledger: Vec<ReviewLedgerRow>` (the
  wider window's rows, the D-8 law, newest-completion-first as
  `calibrate` sorts).

**D6 — text lane.** `render_text_review_status` /
`render_text_review_stats` in `commands/output.rs` render canonical
data forms (ISO dates, uuids, the GUI phrase fns' outputs,
`skipped` counts) — no new prose vocabulary, no obligation language
(the P9 rule the presentation vocabulary guard pins). `emit_to`
picks the lane; `--json` is exactly one line per verb.

**D7 — routing.** `Command::Review { .. }` joins the `IpcOrLocal`
arm of `route_for_ipc` (commands/mod.rs:2944-3003) with a D-TC1
comment in the family's voice: a one-shot local boot would report a
*different* database's review history when a daemon serves the db.
`verb_timeout_secs` needs no arm (the default ceiling is correct for
an instant read; the match's `_` arm covers it). The route unit pin
gains the Review row — a new pinned test in
`tests/cli/cli_review_stats.rs` asserting
`route_for_ipc(Command::Review{Status})` and `{Stats}` are
`IpcOrLocal` (the cli_repeat.rs:922-940 shape).

**D8 — exit codes.** 0 on both verbs always except typed refusals:
both verbs have no refusal path (no selectors, no emptiness errors —
the typed empty states ARE success shapes); clap usage errors are
clap's (exit 2). No `--json`-envelope exception (the D-T15 export
exception does not apply).

**D9 — file layout.** New `crates/taskboard-app/src/commands/review.rs`
(AGPL-3.0-only header; `taskboard-app` keeps its existing crate-level
attributes — no new crate, `#![forbid(unsafe_code)]` unaffected).
`status`/`stats` one-shots via `crate::commands::tasks::with_core`
(the roster shape, commands/boards.rs:88-94); `status_on(app)` /
`stats_on(app)` are the pure `&crate::App` seams reading
`app.engine.shared_state().load_full()` and dispatching nothing — a
`StateCommand` send anywhere in the read path is a stage-3 finding.
`mod.rs` gains the `review` module declaration, the `dispatch_line`
arms, and the routing arm.

**D10 — common test code.** All fixtures live in
`tests/common/mod.rs` if shared; the chunk plans to need NO new
common helper: seeding rides the real verbs (`journal add` via
`dispatch` for the reflection entry — the cli_journal.rs:26
`run_add` shape re-declared locally as a 5-line closure is still
*per-binary* duplication, so if `cli_journal.rs`'s `run_add` is
reusable verbatim it is lifted into `common` in the SAME commit and
`cli_journal.rs` retargeted — one helper, one home; stage 3 verifies
no helper is copied between test binaries, the round's SonarCloud
>3% duplication trap). Task/effort/track seeding rides real
`tasks add` (+`--effort`), `tasks done`, `track log` dispatches.

## 3. Test catalogue (exact gate-addressable paths)

All in `crates/taskboard-app/tests/cli/cli_review_stats.rs`; names
are the dispatch plan W-row cells verbatim (the ux-coverage gate
reads them):

- `crates/taskboard-app/tests/cli/cli_review_stats.rs::us7_s1_status_reflects_a_recorded_day_reflection`
  (US-7/S1, W-9): record `journal add --day <yesterday>` (yesterday
  computed as `calendar.today(captured now).pred_opt()` — anchored,
  never a pinned date), run `review status`, assert the typed fields
  structurally (`done == true`, `window_day == Some(yesterday ISO)`,
  exit 0); then the escape half: a fresh install's `review status`
  asserts `done == false` with `window_day == Some(yesterday ISO)`
  (the un-reviewed window renders due honestly) — in the same test,
  two hermetic installs.
- `crates/taskboard-app/tests/cli/cli_review_stats.rs::us7_s2_stats_carry_the_window_aggregates`
  (US-7/S2, W-9, W-11): seed a task with effort, done it (the done
  stamp lands inside the trailing short window by construction), and
  a second unestimated tracked task; assert the JSON's
  `short`/`long` aggregate fields typed (estimated/actual/gap
  seconds, compared/skipped counts, `empty == false`) and the ledger
  rows' order and `gap_seconds` typing (the unestimated row's gap is
  `null`). The second read is byte-identical (the pure-read
  invariant).
- `crates/taskboard-app/tests/cli/cli_review_stats.rs::us7_s3_empty_history_renders_typed_empties`
  (US-7/S3, W-10, W-11): both verbs on a fresh install; typed empty
  states (`empty == true`, `ledger == []`, status's
  `reviewed_day == null`), exit 0, no fabricated percentages.
- `crates/taskboard-app/tests/cli/cli_review_stats.rs::us7_s4_review_json_is_one_typed_line`
  (the §10 acceptance's `--json` row): each verb under `--json`
  produces exactly one stdout line (`one_json_line`).
- `crates/taskboard-app/tests/cli/cli_review_stats.rs::route_pin_review_rides_the_ipc_or_local_lane`
  (the D7 unit pin; not a journey step — the dispatch plan §10
  acceptance names the routing pin explicitly).

Harness law: parse through the real clap surface where grammar is
under test; drive `dispatch`/`dispatch_line` into `vec_io` sinks over
`disk_config` tempdirs (`taskboard_env_lock` held); structural
assertions only — JSON as `serde_json::Value`, typed exit codes,
byte-identity; no text assertions beyond canonical data forms in the
render fns; no sleeps; nothing shared copied from another binary.

## 4. Commit sequence

1. `docs(plan): the review-stats chunk plan` — this plan (landed by
   stage 1; the pre-commit hooks' cold clippy runs through the memory
   gate).
2. `feat(cli): the review status and stats read verbs` — the ONE
   standalone GREEN implementation commit carrying cli.rs +
   commands/review.rs + output.rs views + mod.rs routing + the whole
   test file (+ any `common/mod.rs` lift per D10) together; its body
   carries the TDD red-run evidence (the failing-first run of
   us7_s1..us7_s4 recorded as command + failure summary, tests then
   green), per the round's no-deliberately-red-commit rule. No
   fixups; amend/reword before the PR opens.

No other commits. No push, no PR from stage 2; stage 3 ships.

## 5. Stage-2 report evidence (required)

- Per-gate results: pre-commit hooks green on the implementation
  commit; `scripts/run-quality-gates.sh cargo nextest run
  --workspace` green (or the exact "gate deferred: lock held by
  <holder>" line); no local coverage trio (CI's job is the oracle).
- `scripts/ux-coverage.sh
  .artifacts/plans/2026-12-07-cli-read-only-twins-dispatch-plan.md
  --gate`: W-9..W-11 + US-7 read FOUND/BOUND; every other chunk's
  rows still MISSING (the stated steady state).
- The TDD red-run summary (which tests failed first, on what).
- Deviations from this plan, each with a reason; backlog issue
  numbers.

## 6. Stage-3 traps (the chunk-specific review focus)

(a) Window-math parity: exactly one `calibrate` call path in the
tree — the verb calls `taskboard_domain::calibrate`; any re-derived
window bound or second fold is the cardinal defect. Verify the tests
pin anchored windows against the typed fields and pin no wall-clock
date. (b) The typed empty states exit 0 and carry no fabricated
percentages. (c) `route_for_ipc`'s Review arm sits in the
`IpcOrLocal` group with the D-TC1 comment and the unit pin — a
wrongly-lane'd arm compiles and is a finding. (d) No walk/planner
verb smuggles in: any `ReviewCmd` variant beyond `Status`/`Stats`,
or any `StateCommand` send in the read path, is a finding. (e)
`cli_journal.rs` unweakened (and un-duplicated-into: the D10 helper
lift is the only permitted touch there). (f) The app→ui-slint
call-through (`review_done_day`, the phrase fns) is the recorded D3
decision — flag a copy of any of those bodies into the app crate as
a drift fork. (g) No rustfmt-vertical tables; help texts in user
language; SPDX header on the new module; AGENTS §10 gates green
post-rebase.

## 7. Deviations from the dispatch plan (recorded)

- **`us7_s4`**: dispatch plan §10's acceptance names `us7_s1..s4`
  but the Part II journey table (§4 US-7) defines only S1–S3.
  Decision: implement the three journey-step tests with the W-row
  cell names verbatim, plus `us7_s4_review_json_is_one_typed_line`
  as the `--json`-per-verb row the §10 acceptance describes. The
  ux-coverage gate's W-cells name only s1–s3; s4 is additive.
- **No `cli_ipc.rs` row**: §8 says relay rows join cli_ipc "where the
  family already has one" — cli_ipc.rs carries no per-verb rows for
  the landed chunks 1–4 verbs (grep: no Roster/Facts/Show/Occurrences
  rows); the relay is verb-agnostic (`Request::Exec` carries argv).
  The lane is pinned by the route unit pin (D7) instead.

## 8. Estimated diff size

cli.rs ~+30, commands/review.rs ~+200, commands/output.rs ~+90,
commands/mod.rs ~+12, tests/cli/cli_review_stats.rs ~+330,
tests/common/mod.rs ~+0–30 (only if the D10 lift fires): **roughly
660–690 lines**, one implementation commit.
