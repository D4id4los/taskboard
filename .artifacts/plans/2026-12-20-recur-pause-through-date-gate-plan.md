# Recur Pause Through-Date Draft Gate — Implementation Plan (#1973)

- **Date:** 2026-12-20
- **Branch:** `fix/ui-recur-pause-through-date-gate`
- **Worktree:** `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-ui-recur-pause-through-date-gate`
- **Issues:** `#1973` (closes it at merge); related, kept OUT of scope:
  `#1801` (the recur-pause **disarm** is not a D20 reset seam — a
  different seam, `on_task_recur_pause_cancelled`, and this chunk's
  refusal path keeps the editor MOUNTED, so no unmount-without-loss
  window is added), and the held PR `#2048` (branch
  `fix/ui-timer-setter-escape-refocus`, issue `#1821`) which appends a
  focus hand-off tail to the `habits-pause-cancelled` seam — a
  different function from the ones this chunk touches; that seam stays
  byte-identical here.
- **UX Journey Plan (normative citations, no new plan):**
  `.artifacts/plans/2026-12-14-time-storage-unification-ux-plan.md`
  owns the pause picker's journeys — the affected steps are
  **US-5/S4**'s failure column ("Past start: the typed refusal
  surfaces as the notice, nothing applies") and **US-6/S2**'s failure
  column (the extend-the-end edit's typed refusal); the series picker
  is that plan's W-7 twin (its wiring row already lists
  `the_series_picker_routes_the_staged_start`). The refusal posture
  itself is the habit-family plan's accepted row
  `.artifacts/plans/2026-11-21-habit-family-ux-plan.md` **US-2/S2**
  ("Past date → typed notice; editor stays open"). This chunk is a
  bug fix (a silent miss) INSIDE those accepted rows: no new verb,
  badge, view, or setting exists after it → the trigger rule
  (`docs/ux_planning.org` §1) does not fire and no new UX plan is
  written. The accepted plans are not edited.
  Gate: `scripts/ux-coverage.sh .artifacts/plans/2026-12-14-time-storage-unification-ux-plan.md --gate --root .`
  — pre-chunk baseline on the UNCHANGED tree (run 2026-12-20, worktree
  HEAD `d95fba2e4`): `checks: 66, FOUND: 62, MISSING: 0, AMBIGUOUS: 0,
  BOUND: 4, INVENTORY-MISS: 0, WAIVED: 0, UNNOMINATED: 0` (exit 0).
  **Stage 2 must leave MISSING = 0** (no wiring row changes: the gate
  lives inside the already-inventoried `task-recur-pause-accepted` /
  `habits-pause-until-picked` seams — no new callback, no new
  `ActionId`, no census row).
- **Worktree HEAD at planning:** `d95fba2e4` = `origin/main` tip.
- **Origin:** stage-3 review of the time-storage unification chunk 4
  (2026-12-16); plan
  `.artifacts/plans/2026-12-16-time-storage-unification-chunk4-ui-plan.md`
  (C4-3) and the stage-3 fix commit `c9b0726df`.

---

## 1. Scope

The series (recur) pause picker gains the through-date draft gate its
habit twin already holds: a typed through-date before today arms the
typed notice, the editor stays open with the draft intact, and nothing
dispatches — instead of today's silent miss (the editor closes, the
command fires and is refused engine-side where nobody sees it, because
this verb's UI command lane is fire-and-forget). The habit picker's
gate and every journey around it stay behavior-identical. Engine law
is untouched: the planner stays the authority across a rollover.

## 2. Verified premises — re-located on this worktree's HEAD (`d95fba2e4`)

| Claim | Anchor (read this session) |
|---|---|
| The habit picker's commit seam carries the through-date draft gate | `crates/taskboard-ui-slint/src/adapter/seams/habit.rs:211-249` — strict `%Y-%m-%d` parse `:212-216` (unparseable → silent return, nothing dispatches); the shared START staging `:222-230`; the THROUGH gate `:236-243`: `if date < a.calendar().today(a.day_ctx().now)` → arms `Notice { text: habit_pause_invalid_phrase(), until: Utc::now() + MENU_NOTICE_HORIZON }`, `push_notice`, return — `habit_pause_open` is NOT touched, so the editor stays open and `pause_draft` is never set (the draft intact posture) |
| The gate's "today" reads the injected clock seam | `crates/taskboard-ui-slint/src/adapter/refresh.rs:306-318` — `day_ctx()` = `self.frozen_now.unwrap_or_else(chrono::Utc::now)` + the window/calendar from the held `day_start` pair; `frozen_now` is the `UiSettings::clock` seam (#660, `crates/taskboard-ui-slint/src/adapter/mod.rs:413`); `calendar()` = the same pair as `DayCalendar` `refresh.rs:285-290`. Journeys freeze it with `clock: Some(fixture::PINNED_NOW)` |
| The recur picker's commit seam has NO through-date gate (the bug) | `crates/taskboard-ui-slint/src/adapter/seams/recur.rs:169-195` — same strict parse `:172-174`, same shared START staging `:180-189` (`stage_pause_start` over `series_target`'s stored `recur.pause_span`), then UNCONDITIONALLY `pause_draft = Some(date)` `:190`, `recur_pause_open = false` `:192`, `route(SeriesPauseCommit)` `:193` |
| Both commits resolve the same span shape | `crates/taskboard-ui-slint/src/router.rs:1662-1675` (`resolve_planned_pause`): `from` = staged start's `day_first_instant`, else today's window start; `until` = the through-date's SUCCESSOR's `day_first_instant` (the exclusive end). Router arms: `HabitPauseCommit` → `StateCommand::PauseHabit` `router.rs:2027-2040`; `SeriesPauseCommit` → `StateCommand::PauseSeries` `router.rs:2090-2103`; the one-shot consumption table `router.rs:1615-1618` / `:1622-1625` |
| The UI command lane is fire-and-forget for BOTH verbs | `crates/taskboard-ui-slint/src/adapter/sync.rs:1673-1684` — `DispatchOutcome::Command(command)` → optional outcome notice → `self.commands.try_send(command)`, full/closed inbox logged and dropped; no outcome path back into the UI. (The lane-wide law is stated at `sync.rs:1278-1290`: "the UI command lane is fire-and-forget … the engine's refusal can never come back") |
| The engine's pause validation law (the authority) | `crates/taskboard-domain/src/command.rs:868-897` (`validate_pause`, run by BOTH handlers — `PauseHabit` `:4223-4231`, `PauseSeries` `:4434-4446`): `until <= from` → `CommandError::InvalidPauseSpan` `:887-889`; a from-date before today without the D-e5 unchanged-start exception → `CommandError::PauseStartInThePast` `:892-896`. There is NO past-until refusal beyond span positivity |
| The issue's `InvalidHabitPause` name is STALE | No such variant exists on HEAD (grep: only UI comments and historical plans). Chunk 2 renamed it: the enum carries `InvalidPauseSpan` (`command.rs:193-199`) and `PauseStartInThePast` (`:201-216`); the messages doc names both (`crates/taskboard-domain/src/messages.rs:775-777`). Two live comments still carry the dead name — `crates/taskboard-ui-slint/src/presentation.rs:1521` and `crates/taskboard-ui-slint/src/adapter/seams/habit.rs:235` — both sit inside hunks this chunk rewrites, so the correction folds into the fix commit |
| The typed refusal copy EXISTS and is surface-neutral | `crates/taskboard-ui-slint/src/presentation.rs:1519-1528` — `habit_pause_invalid_phrase()` = "The pause date is before today — nothing would be covered."; the doc states the quota-validity posture ("refused client-side AND the planner still validates"). No habit/series-specific wording — it reads correctly for the series picker verbatim |
| The shared notice funnel ALREADY exists | `crates/taskboard-ui-slint/src/adapter/sync.rs:1033-1039` — `Adapter::arm_pause_draft_notice` arms exactly the notice the habit seam's THROUGH gate inlines (same struct, same phrase, same horizon, same `push_notice`); `stage_pause_start` already routes both its refusals through it (`sync.rs:1012-1026`). The habit seam's inline body at `habit.rs:236-243` is a verbatim duplicate of the funnel |
| The START gate's pure decision + unit table (the shape to mirror) | `crates/taskboard-ui-slint/src/presentation.rs:2094-2112` (`pause_start_draft_legal` + the D-e5 doc) and its decision-table unit test `:14736-14771` (`pause_start_gate_tests`) |
| The series editor is an inline row with a SELF-CLEARING through field | `crates/taskboard-ui-slint/ui/views/task-view.slint:1825-1910` — the row mounts under `if (root.task.recur-pause-open)` `:1825`; the STARTS field mirrors per keystroke `:1855-1871`; the through field fires `recur-pause-accepted(text)` then sets `pause-field.text = ""` in BOTH arms `:1890-1893` (accepted) and `:1899-1902` (the check IconButton) |
| The habit picker's through field does NOT self-clear | `crates/taskboard-ui-slint/ui/compositions/habits.slint:450-467` — `accepted(text) => { root.pause-until-picked(text); }` `:460`, the IconButton click `:466` — no `.text = ""` anywhere; the typed draft stays in the field on refusal |
| The clears are dead on success (leftovers of the pre-reshape editor) | The row unmounts when `recur-pause-open` drops (the `if` at `task-view.slint:1825`) — the commit seam sets it false (`recur.rs:192`) before the refresh; the clears were carried verbatim from the habit-ux-trio editor (`0ed205bb6`) through the chunk-2 reshape (`c371e584e`); `initial-text` is consumed at mount `init` only (`crates/taskboard-ui-slint/ui/widgets/text-field.slint:166-167`), and every open re-seeds the mirrors (`interpret.rs:367-387` → `seed_series_pause_editor`, `sync.rs:971-995`) |
| The adapter cannot preserve the typed through-date adapter-side | The through field has NO edited-mirror seam (only `task-recur-pause-start-edited` exists, `recur.rs:161-168`); the commit arg is the only path the typed text takes; the adapter's `pause_through_text` mirror is written by the seeds only (`sync.rs:965`, `:994`) |
| The open flows seed and arm consistently | Habit opener `habit.rs:167-188` (`seed_habit_pause_editor` `:184`, `habit_pause_open = true`); series opener routes `SeriesPause` → the effect arm `interpret.rs:367-387` (`clear_rule_cursor`, `series_target`, seed, `recur_pause_open = true`, forced refresh); kiosk is structurally inert (`interpret.rs:366`) — the editor never mounts on kiosk, the gate is unreachable there |
| The engine accepts SOME past through-dates (the divergence case) | A standing pause's aged start (`stored_from_matches`, `command.rs:890-891`) with a through-date in `(stored_from, today)` is a positive span → engine-ACCEPTED, while both pickers refuse it adapter-side (deliberate strictness, documented at `habit.rs:231-235` and `presentation.rs:1519-1524`: a past through "covers nothing and reads as a stale badge") |
| The habit THROUGH gate's journey pin (must stay green) | `crates/taskboard-ui-slint/tests/journeys/habit_family_journeys.rs:246-270` — `us2_s2_pause_past_date_refuses_and_stays_open` (typed "2000-01-01", `drain().is_empty()`, `habits_pause_open`, `notice_visible`) |
| The START gate's journey pins (must stay green) | `crates/taskboard-ui-slint/tests/journeys/pause_span_journeys.rs:575-600` (`the_past_start_commit_refuses_and_holds_the_editor_open`) and the commit journeys `:203-236`, `:379-418`, `:423-455`, `:606-678` |
| The series picker's existing journey (the contrast anchor) | `crates/taskboard-ui-slint/tests/journeys/pause_span_journeys.rs:606-678` — `the_series_picker_routes_the_staged_start` mounts the task detail (NavFocusBoard → NavFirstItem → TaskEdit), opens via `invoke_task_recur_pause_asked`, asserts `recur_pause_open`, commits a FUTURE start + FUTURE through → `PauseSeries` with the exact span. Nothing anywhere pins `recur_pause_open == false` after ACCEPT (grep: `recur_pause_open` in tests only at `pause_span_journeys.rs:644` open-assert, `m3a_confirm_strip_and_autofocus_journeys.rs:473/:491` open/cancel, `keymap_consistency_wave1_journeys.rs:115`, `small_gated_journeys.rs:766` open-asserts) |
| Typed command oracle | `crates/taskboard-ui-slint/tests/support/harness.rs:334-337` — `Harness::assert_commands(&[StateCommand])` drains the fake engine and asserts the exact slice |
| Seam inventory pins names, not bodies | `crates/taskboard-ui-slint/tests/inventory/seam_inventory.rs:556-561` — the four `task_recur_pause_*` callbacks listed by name; the gate adds none |
| Goldens do not mount either pause editor | `crates/taskboard-ui-slint/tests/goldens/manifest.toml` — grep "pause": ZERO hits (all captures listed are board/action-menu/recur-editor-modal/settings cells); the `recur-editor-modal-*` entries (`:320-334`) are the RECURRENCE editor modal, a different surface this chunk never opens; no notice-armed capture exists on any surface |
| The mutation accept-list has no entries for the touched files | `scripts/mutation-accepted.txt` — grep `seams/recur.rs` / `seams/habit.rs` / `presentation.rs` pause gate: no name-based entries to carry |

## 3. Decisions

1. **Root cause (HEAD):** the recur commit seam (`recur.rs:169-195`)
   stages the START leg through the shared gate (chunk 4's C4-3) but
   has NO through-date leg, so a past through-date flows to
   `resolve_planned_pause`, mints a `PlannedPause` whose `until <=
   from`, sets `recur_pause_open = false`, and routes
   `SeriesPauseCommit` into the fire-and-forget lane (`sync.rs:1674-1684`).
   The engine refuses it typed (`InvalidPauseSpan`, `command.rs:887-889`)
   but no outcome path exists — the user sees the editor close and
   nothing else. The habit twin refuses the same draft at the seam
   (`habit.rs:236-243`) with a typed notice and the editor held open.
2. **Fix shape — (a), the adapter-side draft gate; NOT (b):** (a) is
   correct and minimal because for every start the START gate lets
   through (the empty field = today, or a staged today/future start),
   the adapter predicate `through < today` is EXACTLY the engine's
   refusal mirrored at the draft: `resolve_planned_pause` mints
   `until = through.succ day-open` and `from >= today day-open`
   (`router.rs:1666-1674`), so `through < today ⇒ until <= from ⇒
   InvalidPauseSpan`. Equality (`through == today`) is legal on both
   sides (the gate passes it; the engine gets a positive span). The
   day boundary and the calendar are the SAME vocabulary on both sides
   (`DayCalendar` from the held `day_start` pair adapter-side,
   `refresh.rs:285-290`; the engine's `validate_pause` receives the
   same-shaped calendar, `command.rs:880-896`), and the same clock
   seam feeds both (`day_ctx()`/`frozen_now`). **One divergent class,
   deliberate:** a standing pause's aged seeded start with a typed
   through-date between the stored from and today — the engine would
   ACCEPT (positive span + D-e5), the picker refuses (a past through
   covers nothing forward and reads as a stale badge). That strictness
   is the habit picker's landed posture (`habit.rs:231-235`'s
   comment; `presentation.rs:1519-1524`'s doc) and the recur twin
   inherits it verbatim; the engine stays the authority across a
   rollover and for the CLI (which has no such gate — engine-side
   `validate_pause` decides there). Option (b) (surfacing engine
   refusals on this channel) would need an outcome path on a lane that
   is fire-and-forget by design (`sync.rs:1232-1239`'s D16
   convention) — a cross-cutting change no single-issue chunk should
   carry, and it would still leave the editor closed unless a second
   mechanism re-opened it.
3. **Helper verdict — one pure predicate, reused funnel, no new
   Adapter method:** the two THROUGH gates are genuinely the same
   predicate (`through >= today`), so it mints ONCE as
   `pause_through_draft_legal(through, today)` in
   `crates/taskboard-ui-slint/src/presentation.rs` beside
   `pause_start_draft_legal` (`:2101-2112`), with its own
   decision-table unit test beside `pause_start_gate_tests`
   (`:14736-14771`) and a doc stating the engine law it mirrors and
   the deliberate aged-start strictness. The notice arm reuses the
   EXISTING `Adapter::arm_pause_draft_notice` funnel (`sync.rs:1033-1039`)
   — the habit seam's inlined body (`habit.rs:236-243`) is its
   verbatim duplicate and collapses onto the funnel (behavior-identical:
   same `Notice`, same phrase, same horizon, same push). `stage_pause_start`
   and `pause_start_draft_legal` are untouched.
4. **The one .slint delta — the two dead clears come out:** the
   dispatch's default is no `.slint` change, and the notice arms
   adapter-side without one — but the "draft intact" half of the twin
   posture is unreachable adapter-side, because the adapter never
   receives the typed through-date (no edited-mirror seam; the commit
   arg is the only path) while the field drops it itself
   (`task-view.slint:1892`, `:1901`). Both clears are dead on success
   (the row unmounts when `recur-pause-open` drops — the `if` at
   `:1825`; the next open re-seeds fresh mirrors, `interpret.rs:376`)
   and harmful on refusal. Removing the two statements completes the
   twin posture (the habit field keeps its text, `habits.slint:450-467`)
   with a two-statement deletion of provably dead-on-success code.
   **Goldens: NONE change** (§6) — no capture mounts this row. If the
   operator rules otherwise at PR review, dropping this hunk degrades
   gracefully: the gate alone still fixes the silent miss, the field
   merely blanks on refusal (the pre-#1973 shape minus the close).
5. **Copy verdict — EXISTING notice, no new wording, no operator
   question:** the recur gate arms the same
   `habit_pause_invalid_phrase()` notice through the same funnel.
   The phrase is surface-neutral ("The pause date is before today —
   nothing would be covered." — it names "the pause date", not the
   surface), and its doc (`presentation.rs:1519-1524`) already claims
   the exact posture this chunk extends. No user-visible sentence is
   invented.
6. **Clock seam — the same one:** the gate reads today ONLY through
   `a.calendar().today(a.day_ctx().now)` — the `frozen_now` seam
   (`UiSettings::clock`, #660; `refresh.rs:306-318`, `mod.rs:413`) —
   the exact expression the habit gate uses (`habit.rs:236`). The
   journeys freeze it (`clock: Some(fixture::PINNED_NOW)`, the file's
   `pause_journey`/settings idiom, `pause_span_journeys.rs:80-96`,
   `:623-626`), so "past" is deterministic; the notice's expiry keeps
   the wall-clock horizon every existing notice arm uses (the pinned
   habit tests read `notice_visible` immediately after the push, within
   the 6 s horizon).
7. **Test layer:** the journey harness is the lowest layer that can
   observe the defect — the miss is the seam's routing decision plus
   the pushed flags (`recur_pause_open`, `notice_visible`) plus the
   typed command slice at the fake-engine boundary; a presentation
   unit test covers only the pure predicate. The legs live in
   `tests/journeys/pause_span_journeys.rs` beside their twin tests,
   reusing the file's fixture idioms (`journey_state_at(PINNED_NOW)`,
   the frozen `UiSettings`, the task-detail mount recipe of
   `:627-641`, `pinned_today()`, `day_open()`).
8. **Typed outcomes only:** every leg asserts the editor flag, the
   notice-visible bit, and the drained `StateCommand` slice — never
   the notice text, never a label. The draft-retention face (the
   typed date still in the field) is a negative property of the
   .slint change itself (nothing clears it) and is reviewed, not
   asserted — the habit twin's journeys assert the same three facts
   and no more.

## 4. Tasks — commits in order

1. **`docs(plan): the recur pause picker's through-date draft gate plan (#1973)`**
   — this file, before any code.
2. **`fix(ui): the series pause picker refuses a past through-date typed (#1973)`**
   — ONE atomic commit (the journeys compile and demonstrate RED on
   the unchanged tree without the arms; the unit test needs the
   predicate, so the reds are demonstrated uncommitted and the commit
   carries the green final state — the model plan's TDD pattern):
   - `presentation.rs`: `pause_through_draft_legal(through, today)`
     beside `pause_start_draft_legal` (Decision 3's doc: the
     `InvalidPauseSpan` mirror, the equality-is-legal line, the aged-start
     strictness, the engine-stays-the-authority line) + the
     `pause_through_gate_tests::the_through_gate_refuses_any_past_date`
     decision table.
   - `seams/recur.rs` (`:187-193`): between the START staging and the
     commit, the gate — `if !crate::presentation::pause_through_draft_legal(date, a.calendar().today(a.day_ctx().now)) { a.arm_pause_draft_notice(&window); return; }`
     — with a short comment naming #1973, the habit twin
     (`habit.rs:231-243`), and the engine-still-validates line.
   - `seams/habit.rs` (`:231-243`): the inlined notice body collapses
     onto `a.arm_pause_draft_notice(&window)` behind the same
     `pause_through_draft_legal` call — behavior byte-identical
     (Decision 3); the comment's stale `InvalidHabitPause` name
     becomes the current `InvalidPauseSpan`/`PauseStartInThePast`
     (§2's stale-name row; both corrected names sit inside this hunk).
   - `presentation.rs:1521`: the phrase's doc comment names the
     current variants (same fold).
   - `ui/views/task-view.slint` (`:1890-1893`, `:1899-1902`): delete
     the two `pause-field.text = "";` statements (Decision 4) — the
     arms keep firing the seam verbatim.
   - Journeys (§5): the two legs into
     `tests/journeys/pause_span_journeys.rs`.
   - TDD red/green: write the three tests FIRST, demonstrate journey
     1's RED on the unchanged tree with a targeted uncommitted run
     (`scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint
     the_series_pause_past_through` — CARGO_TARGET_DIR is the branch
     dir; the pre-warm may still be queued behind a sibling lane under
     the gate lock — if the lock is held, commit landed work and defer
     per the flock-deferral law), then add the arms and re-run the
     same filter green, then the full gate (§7). Expected reds:
     journey 1 only (all three asserts); journey 2 is a PIN — green on
     the unchanged tree by design (the close-on-accept and the
     dispatched span are today's behavior; the plan says so here so
     stage 2 does not mistake it for a missed red); the unit test is
     red-as-compile-error until the predicate exists.

No census edit: `docs/ux-surface-census.org` gains nothing (no
capability row changes — the verb, the surface, the seams, and the
notice lane are identical; the fix repairs the accepted US-5/S4
failure posture's missing half on one of its two surfaces).

## 5. Named tests (exact)

| Test | Home | Layer | RED reason on the unchanged tree | Typed outcome |
|---|---|---|---|---|
| `the_series_pause_past_through_refuses_and_holds_the_editor_open` | `crates/taskboard-ui-slint/tests/journeys/pause_span_journeys.rs` (beside `the_series_picker_routes_the_staged_start`, `:606`) | journey (null-platform, real `AppWindow`, frozen `UiSettings::clock = PINNED_NOW`, daily-recur task, task-detail mount `:627-641`) | the accept with `pinned_today() - 1 day` dispatches `PauseSeries` into the fire-and-forget lane (the drained slice is non-empty → `assert_commands(&[])` fails) AND sets `recur_pause_open = false` (stay-open assert fails) AND arms no notice (`notice_visible` false) — the issue's silent miss, now pinned | `harness.assert_commands(&[])` (typed empty slice, `harness.rs:334-337`); `window.get_task_model().recur_pause_open == true`; `window.get_notice_visible() == true` |
| `the_series_pause_future_through_still_dispatches_and_closes` | same file | journey (same mount; STARTS untouched — the empty field's today default) | NONE — this is the contrast PIN (green before and after; stated here so stage 2 does not hunt a red): nothing today pins `recur_pause_open == false` after ACCEPT, and the default-start span shape rides only the staged-start test | drained slice == `[StateCommand::PauseSeries { pause: Some(p), .. }]` with `p.from == day_open(pinned_today())` and `p.until == day_open(through.succ_opt())` (through = `pinned_today() + 9 days`); `window.get_task_model().recur_pause_open == false` |
| `the_through_gate_refuses_any_past_date` | `crates/taskboard-ui-slint/src/presentation.rs`, new `pause_through_gate_tests` mod beside `pause_start_gate_tests` (`:14736-14771`) | unit (pure decision fn) | compile-red until `pause_through_draft_legal` exists (lands with the arms in the same commit) | `pause_through_draft_legal(today, today)`, `(future, today)` true; `(today - 1 day, today)` false — refused with AND without a stored span argument (the predicate takes none: the strictness is unconditional) |

Contrast pins that must stay green UNTOUCHED (no edit, no re-pin):
`us2_s2_pause_past_date_refuses_and_stays_open` (`habit_family_journeys.rs:246`),
`the_past_start_commit_refuses_and_holds_the_editor_open` (`pause_span_journeys.rs:575`),
`us5_s4_commit_plans_the_scheduled_span` (`:203`),
`us6_s2_extend_end_re_derives` (`:379`), `us6_s3_scheduled_start_moves` (`:423`),
`us6_s1_editor_shows_current_span` (`:345`), `us5_s1_pause_editor_opens_with_today_default` (`:115`),
`the_series_picker_routes_the_staged_start` (`:606`),
`us11_s1_series_pause_chord_resolves` (`small_gated_journeys.rs:755`),
the m3a focus legs (`m3a_confirm_strip_and_autofocus_journeys.rs:470-494`),
`us35_s1_series_pause_resume_new_spellings` (`keymap_consistency_wave1_journeys.rs:112`),
and the static inventories (`seam_inventory.rs:556-561`,
`modal_dismiss_reachability.rs` — no dismissal routing changes). No
existing test is weakened, deleted, or re-pinned.

## 6. Goldens

NONE — expected and verified against the capture manifest. No golden
mounts either pause editor (manifest grep "pause": zero hits; the
`recur-editor-modal-*` cells are the recurrence editor modal, a
different surface), and no notice-armed capture exists on any surface.
The change is behavior on an invalid draft (which row stays mounted,
which notice arms, which command dispatches); the committed frames
capture none of those states. No PNG, `manifest.toml`, or
`.geometry.toml` change; no golden re-baseline.

## 7. Gates

Every cargo invocation through `scripts/memory-gate.sh`; the FULL
suite only as `scripts/run-quality-gates.sh cargo nextest run
--workspace` (background + short polls, ~4-6 min warm; never the bare
`scripts/run-quality-gates.sh`, whose no-argument mode appends the
coverage trio). `CARGO_TARGET_DIR=/var/tmp/taskboard-target/fix-ui-recur-pause-through-date-gate`
— the pre-warm (test profile, then clippy) was queued behind a sibling
lane at dispatch time; if the gate lock is held, commit all landed
work, report "gate deferred: lock held by <holder>", and end the
stage (the dispatcher runs the gate). Before each commit the hooks run
automatically (never `--no-verify`); `cargo fmt` via the gate before
committing. Handoff block: `cargo fmt --all -- --check`, `cargo
clippy --workspace --all-targets -- -D warnings`,
`scripts/run-quality-gates.sh cargo nextest run --workspace`, `cargo
test --doc --workspace`, `cargo deny check`, and
`scripts/ux-coverage.sh .artifacts/plans/2026-12-14-time-storage-unification-ux-plan.md --gate --root .`
(exit 0, MISSING must read 0). No coverage trio locally; no
`cargo mutants` (a `--list` listing is allowed; no runs).

## 8. Explicit non-goals

- Engine/domain: NO change of any kind — `validate_pause`,
  `PauseHabit`/`PauseSeries`, the error enum, and the messages stay
  byte-identical; the planner stays the authority (the divergence case
  of Decision 2 is documented, not "fixed").
- The `habits-pause-cancelled` seam (`seams/habit.rs:250-253`) and the
  whole `seams/timer.rs` — PR #2048's territory; byte-identical here.
- The recur-pause DISARM (#1801: `on_task_recur_pause_cancelled`,
  `recur.rs:196-202`) — untouched; the refusal path keeps the editor
  mounted, so it adds no unmount-without-loss window.
- Option (b) (an outcome path on the command lane) — rejected
  (Decision 2); the D16 fire-and-forget convention stands.
- The CLI pause verbs — engine-side validation already owns them; no
  adapter gate applies there (the picker-side strictness is a picker
  posture).
- Kiosk — the series pause editor is structurally inert on kiosk
  (`interpret.rs:366`); the gate is unreachable; no kiosk leg.
- The recur START-refusal wiring on the series side has no dedicated
  journey — deliberate layering, not a gap: the funnel's behavior is
  owned by the habit-side journey (`pause_span_journeys.rs:575`) and
  the unit table (`presentation.rs:14736`); a series-side duplicate
  would re-test the funnel at a higher layer (one behavior, one test,
  lowest layer).
- The stale `InvalidHabitPause` name in ACCEPTED HISTORICAL plans
  (`2026-11-21-habit-family-ux-plan.md` etc.) — archive, never edited
  retroactively; the two LIVE comment refs are corrected in the fix
  commit (§4), so nothing out-of-scope remains to file.

## 9. Acceptance checklist (stage 3)

- [ ] The recur commit seam gates the through-date before staging the
      commit: notice armed via `arm_pause_draft_notice`, `recur_pause_open`
      untouched on refusal, nothing dispatched, return before
      `pause_draft`/`pause_start_draft` are set.
- [ ] `pause_through_draft_legal` exists in `presentation.rs` with the
      Decision-3 doc and its unit table; `pause_start_draft_legal` and
      `stage_pause_start` byte-identical to `origin/main`.
- [ ] The habit seam's gate body is the funnel call behind the same
      predicate — behavior identical; every habit pause journey green
      UNTOUCHED (`git diff` shows no test-file edits outside the two
      added legs in `pause_span_journeys.rs`).
- [ ] The engine/domain crates untouched (`git diff --stat` names only
      `taskboard-ui-slint` paths).
- [ ] The two `pause-field.text = ""` clears are the ONLY `.slint`
      delta; no other `ui/` change; no keymap/keyscope change; no new
      seam/callback/ActionId (`seam_inventory.rs` unchanged).
- [ ] The three new tests exist with the §5 names and assert only the
      §5 typed outcomes (no text assertions; no weakening of any
      existing test).
- [ ] Full gate green per §7, including the ux-coverage gate with
      MISSING = 0.
- [ ] No golden file touched.
- [ ] The stale `InvalidHabitPause` name is gone from the two live
      comments (`habit.rs`, `presentation.rs:1521`); historical plans
      untouched.
- [ ] #1801's disarm seam and PR #2048's seams byte-identical to
      `origin/main`.

## 10. Stage-2 prompt (paste-ready)

You are the stage-2 IMPLEMENTATION agent for ONE single-issue chunk in
the taskboard repo (D4id4los/taskboard): GitHub issue #1973 "backlog:
the recur pause picker has no through-date draft gate — a past
through-date closes the series editor silently (the habit picker
refuses typed and holds it open)". Read
`.artifacts/templates/stage-digests/implementer.md` FIRST and follow
it, then AGENTS.md. The accepted plan is
`.artifacts/plans/2026-12-20-recur-pause-through-date-gate-plan.md` —
follow its §4 tasks, §5 test catalogue, §7 gates, and §8 non-goals
exactly; it carries the verified `file:line` anchors and the decided
fix shape, so do not re-litigate them.

## Where you work (the dispatcher created it — never create, move, lock or delete it)

- Worktree path: `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-ui-recur-pause-through-date-gate`
- Branch: `fix/ui-recur-pause-through-date-gate` (off `origin/main` @ `d95fba2e4`)
- Branch target dir: `CARGO_TARGET_DIR=/var/tmp/taskboard-target/fix-ui-recur-pause-through-date-gate` — the pre-warm (test profile, then clippy) was QUEUED behind a sibling lane at dispatch time; if a cargo command waits on the gate lock, that is why (see flock deferral below).
- The main checkout `/home/viktoria/src/taskboard` is NOT yours: never touch it, never touch another worktree.

## What you build (from the plan — summary)

The series pause picker's commit seam gains the habit twin's
through-date draft gate; the habit seam's duplicate notice body
collapses onto the existing funnel. TDD: the three tests of plan §5
FIRST (two journey legs into
`crates/taskboard-ui-slint/tests/journeys/pause_span_journeys.rs`,
one unit table into `crates/taskboard-ui-slint/src/presentation.rs`
beside `pause_start_gate_tests`), journey 1 demonstrated RED on the
unchanged tree (uncommitted targeted run through the memory gate),
then ONE atomic commit `fix(ui): the series pause picker refuses a
past through-date typed (#1973)` carrying:

1. `presentation.rs`: the pure predicate `pause_through_draft_legal(through, today)`
   + doc + `pause_through_gate_tests::the_through_gate_refuses_any_past_date`
   (plan §4/§5); the `:1521` doc comment's stale `InvalidHabitPause`
   name becomes `InvalidPauseSpan`/`PauseStartInThePast`.
2. `crates/taskboard-ui-slint/src/adapter/seams/recur.rs:187-193`:
   after the shared START staging, the gate —
   `if !crate::presentation::pause_through_draft_legal(date, a.calendar().today(a.day_ctx().now)) { a.arm_pause_draft_notice(&window); return; }`
   — before `pause_draft`/`recur_pause_open`/the route are touched.
3. `crates/taskboard-ui-slint/src/adapter/seams/habit.rs:231-243`:
   the inlined notice body becomes
   `if !crate::presentation::pause_through_draft_legal(date, a.calendar().today(a.day_ctx().now)) { a.arm_pause_draft_notice(&window); return; }`
   — behavior byte-identical (the body WAS the funnel,
   `sync.rs:1033-1039`); the stale variant name in the comment corrected.
4. `crates/taskboard-ui-slint/ui/views/task-view.slint:1890-1893` and
   `:1899-1902`: delete the two `pause-field.text = "";` statements —
   the ONLY `.slint` change (plan Decision 4: the adapter cannot
   preserve the typed date; the clears are dead on success — the row
   unmounts at `:1825` when `recur-pause-open` drops).

Chunk-specific traps:

- The habit picker's OBSERVABLE behavior and ALL its journeys stay
  green byte-identically — no test file may be edited except the two
  added legs in `pause_span_journeys.rs`; the habit gate's collapse
  onto the funnel must be behavior-identical (same `Notice`, same
  phrase `habit_pause_invalid_phrase()`, same `MENU_NOTICE_HORIZON`,
  same `push_notice`).
- The engine stays the authority: ZERO changes under
  `crates/taskboard-domain/` (or any non-UI crate) — the gate is
  picker-side strictness; `stage_pause_start`/`pause_start_draft_legal`
  byte-identical.
- The same clock seam ONLY: today reads
  `a.calendar().today(a.day_ctx().now)` — never a bare `chrono::Utc::now()`
  date (the notice's expiry horizon keeps its existing wall-clock
  spelling, exactly as every existing arm does).
- The gate is `date < today` refused, equality (today) legal — mirror
  the habit twin exactly; do not "fix" the aged-start divergence
  (plan Decision 2 documents it as deliberate).
- No test weakened; no text assertions (the notice asserts via
  `get_notice_visible()`, the commands via `assert_commands(&[])`,
  the editor via `get_task_model().recur_pause_open`).
- Do NOT touch the `habits-pause-cancelled` seam
  (`crates/taskboard-ui-slint/src/adapter/seams/habit.rs:250-253`)
  or `seams/timer.rs` — the held PR #2048 edits them. Do NOT touch
  `on_task_recur_pause_cancelled` (`recur.rs:196-202`, #1801's seam).
- The contrast journey (`the_series_pause_future_through_still_dispatches_and_closes`)
  is a PIN — green on the unchanged tree BY DESIGN (plan §5 states
  it); only journey 1 is expected RED. If journey 1 is unexpectedly
  GREEN on the unchanged tree, STOP and report — do not invent a fix
  for a green leg.
- No golden file touched; no census row; no UX-plan edit; no new
  seam/callback/ActionId; no kiosk leg.

DISCIPLINE (binding — `docs/agent_dispatch.org` §2 is the law; copy it verbatim into the plan's stage prompts)

- A subagent is killed after ~600s without observable activity: no command may run silently for long. Anything expected over ~3 minutes runs with the Bash tool's `run_in_background`, polled with short checks and useful work between polls; no sleep-loop pollers. Commit all landed work BEFORE any wait.
- Every cargo invocation goes through `scripts/memory-gate.sh <command>` (full suites only through `scripts/run-quality-gates.sh cargo nextest run --workspace` — never the bare `scripts/run-quality-gates.sh`, whose no-argument mode appends the coverage trio); never a bare cargo command, never `--no-verify`. Set `CARGO_TARGET_DIR=/var/tmp/taskboard-target/<branch-slug>` explicitly (a slash in the branch name becomes `-`).
- Gate: the pre-commit hooks (automatic) plus `scripts/run-quality-gates.sh cargo nextest run --workspace` (flock-safe, ~4–6 min warm; background + poll). No coverage trio locally (`cargo llvm-cov …` is CI's oracle). Never run `cargo mutants` (a `--list` listing is allowed; no runs) — mutation testing is dedicated-chunk work only.
- Flock deferral (#879): when the gate lock is contended and no other useful work remains, never block — commit all landed work, report "gate deferred: lock held by <holder>", and end the stage; the dispatcher runs the gate.
- Work only inside the worktree named above, on its branch.
- Out-of-scope findings become `backlog:` GitHub issues in `D4id4los/taskboard` the moment they are found (search first: `gh issue list --repo D4id4los/taskboard --state open --search "<terms>"`; comment on the existing issue instead of duplicating). Every NEW issue gets, AT FILING TIME, the complete uniform label set (AGENTS.md §7): `backlog` + one or more category labels (`architecture`, `refactoring`, `testing`, `performance`, `ui`, `dx`, `ci`, `security`, `documentation`, `bug`, `enhancement`, `accessibility`, `storage`, `sync`, `reliability`, `observability`, `scaling`, `design`, `chore`) + exactly one of `p1`/`p2`/`p3` + exactly one of `effort:low`/`effort:medium`/`effort:high` + exactly one of `scope:existing`/`scope:new`; title prefixed `backlog:`; body a summary plus a permalink to the originating plan/report under `.artifacts/`. Use existing labels only; never act on another repository. Report the issue numbers.

## 11. Stage-3 prompt (paste-ready)

You are the stage-3 REVIEW agent for ONE single-issue chunk in the
taskboard repo (D4id4los/taskboard): GitHub issue #1973 "backlog: the
recur pause picker has no through-date draft gate — a past through-date
closes the series editor silently (the habit picker refuses typed and
holds it open)". Read
`.artifacts/templates/stage-digests/reviewer.md` FIRST and follow it,
then AGENTS.md. The accepted plan is
`.artifacts/plans/2026-12-20-recur-pause-through-date-gate-plan.md` —
review the landed branch AGAINST it (§2 verified premises, §3
decisions, §4 tasks, §5 named tests, §6 goldens, §8 non-goals, §9
acceptance checklist); the checklist is your review spine.

## Where you work (the dispatcher created it — never create, move, lock or delete it)

- Worktree path: `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-ui-recur-pause-through-date-gate`
- Branch: `fix/ui-recur-pause-through-date-gate` (off `origin/main` @ `d95fba2e4`)
- Branch target dir: `CARGO_TARGET_DIR=/var/tmp/taskboard-target/fix-ui-recur-pause-through-date-gate` — pre-warmed by stage 2's runs.
- The main checkout `/home/viktoria/src/taskboard` is NOT yours: never touch it, never touch another worktree.

## What you review (from the plan — summary)

One atomic fix commit (plus this plan commit) on
`fix/ui-recur-pause-through-date-gate`: the recur pause picker's
through-date draft gate (`seams/recur.rs`), the habit seam's notice
body collapsed onto the existing `arm_pause_draft_notice` funnel
(`seams/habit.rs`), the pure predicate + unit table
(`presentation.rs`), the two dead field-clears removed
(`ui/views/task-view.slint`), and two journey legs +
`the_through_gate_refuses_any_past_date` (plan §5). Verify each §9
checklist item with evidence (file:line you read, commands you ran),
not assumption:

- The habit picker's journeys and behavior stay green byte-identically;
  no test file edited outside the two added legs.
- The engine/domain untouched; `stage_pause_start`/`pause_start_draft_legal`
  byte-identical; the gate is picker-side strictness with the engine
  still authoritative.
- The ONLY `.slint` delta is the two `pause-field.text = "";` deletions.
- No text assertions; no weakened test; the contrast leg is a stated
  PIN (plan §5) — do not demand a red from it.
- The `habits-pause-cancelled` seam and `seams/timer.rs` byte-identical
  (held PR #2048); `on_task_recur_pause_cancelled` untouched (#1801).
- No golden touched; the stale `InvalidHabitPause` name gone from the
  two live comments only.
- UX gate re-run: `scripts/ux-coverage.sh .artifacts/plans/2026-12-14-time-storage-unification-ux-plan.md --gate --root .`
  → exit 0, MISSING = 0 (baseline `checks: 66, FOUND: 62, MISSING: 0,
  AMBIGUOUS: 0, BOUND: 4, INVENTORY-MISS: 0, WAIVED: 0, UNNOMINATED: 0`
  on the unchanged tree). This chunk cites accepted UX plans
  (time-storage unification US-5/S4, US-6/S2; habit-family US-2/S2) —
  it adds no new UX journey plan and the walkthrough protocol applies
  only to new UX journey plans; the PR is GUI-visible and merge-held
  for the operator's review.

DISCIPLINE (binding — `docs/agent_dispatch.org` §2 is the law; copy it verbatim into the plan's stage prompts)

- A subagent is killed after ~600s without observable activity: no command may run silently for long. Anything expected over ~3 minutes runs with the Bash tool's `run_in_background`, polled with short checks and useful work between polls; no sleep-loop pollers. Commit all landed work BEFORE any wait.
- Every cargo invocation goes through `scripts/memory-gate.sh <command>` (full suites only through `scripts/run-quality-gates.sh cargo nextest run --workspace` — never the bare `scripts/run-quality-gates.sh`, whose no-argument mode appends the coverage trio); never a bare cargo command, never `--no-verify`. Set `CARGO_TARGET_DIR=/var/tmp/taskboard-target/<branch-slug>` explicitly (a slash in the branch name becomes `-`).
- Gate: the pre-commit hooks (automatic) plus `scripts/run-quality-gates.sh cargo nextest run --workspace` (flock-safe, ~4–6 min warm; background + poll). No coverage trio locally (`cargo llvm-cov …` is CI's oracle). Never run `cargo mutants` (a `--list` listing is allowed; no runs) — mutation testing is dedicated-chunk work only.
- Flock deferral (#879): when the gate lock is contended and no other useful work remains, never block — commit all landed work, report "gate deferred: lock held by <holder>", and end the stage; the dispatcher runs the gate.
- Work only inside the worktree named above, on its branch.
- Out-of-scope findings become `backlog:` GitHub issues in `D4id4los/taskboard` the moment they are found (search first: `gh issue list --repo D4id4los/taskboard --state open --search "<terms>"`; comment on the existing issue instead of duplicating). Every NEW issue gets, AT FILING TIME, the complete uniform label set (AGENTS.md §7): `backlog` + one or more category labels (`architecture`, `refactoring`, `testing`, `performance`, `ui`, `dx`, `ci`, `security`, `documentation`, `bug`, `enhancement`, `accessibility`, `storage`, `sync`, `reliability`, `observability`, `scaling`, `design`, `chore`) + exactly one of `p1`/`p2`/`p3` + exactly one of `effort:low`/`effort:medium`/`effort:high` + exactly one of `scope:existing`/`scope:new`; title prefixed `backlog:`; body a summary plus a permalink to the originating plan/report under `.artifacts/`. Use existing labels only; never act on another repository. Report the issue numbers.

Hand-off (your scope ends at PR-open): Your scope ends at PR-open:
`git push -u origin fix-ui-recur-pause-through-date-gate`, open the PR
to `main` with `gh` (title `fix(ui): the series pause picker refuses a
past through-date typed (#1973)`, body = summary + a 'Render review'
section stating exactly what a human will experience differently
(before → after) and how to see it in the running app + test evidence
+ `Closes #1973`), then STOP — do not watch checks, do not merge, do
not comment on or close issues, do not remove the worktree; the
dispatcher owns all of that.

Render review copy for the PR body (verbatim-ready): BEFORE — opening
a recurring task's detail, clicking "Pause series", typing a date
before today, and accepting closed the inline editor with no notice
and no pause applied (the dispatch was refused unseen inside the
engine). AFTER — the same action keeps the editor open with the typed
date still in the field, a status-bar notice explains ("The pause date
is before today — nothing would be covered."), and nothing is applied;
a today-or-future date behaves exactly as before. To see it: run the
app, open any recurring task's detail (the recur row), click the
pause (timer) icon, type yesterday's date in the "Pause through date"
field, press Enter — the row must stay open with the notice showing;
repeat with tomorrow's date — the pause applies and the row closes.
