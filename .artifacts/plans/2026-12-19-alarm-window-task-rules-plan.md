# Alarm Window Lists Task Reminder Rules — Plan (Decision 26.5, #1893)

- **Date:** 2026-12-19
- **Branch:** `feat/alarm-window-task-rules`
- **Worktree:** `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-feat-alarm-window-task-rules`
- **Issues:** `#1893` (Decision 26.5 — closes it)
- **UX Journey Plan (normative):**
  `.artifacts/plans/2026-12-17-rulings-wave-1-alarm-task-rules-ux-plan.md`
  (US-1; W-1–W-4; R-1, R-2)
- **Dispatch origin:** chunk 8 of
  `.artifacts/plans/2026-12-17-rulings-wave-1-dispatch-plan.md` §9,
  run COMPRESSED per `docs/agent_dispatch.org` §7 — planner and
  implementer in one session; this plan commits before any code.

---

## 1. Scope & Ruling

Operator ruling 2026-12-16 (Decision 26.5, comment on #1893 — FINAL):
**Option A, as drawn in the sheet's A** — the alarm window LISTS
alarm-insistent task reminder rules (with Done / Mute). Origin:
`.artifacts/reports/2026-12-16-design-batch-needs-design-rulings-report.md`
(Q-1893, recommendation A); sheet §2-2 option A
(`2026-12-16-design-batch-needs-design-mockups.html`). Report option A
verbatim: "let the window show them (drop the anchor filter leg; render
task-anchored rows with the reminder-anchor affordance shape —
Done/Mute)."

**Drawing vs normative texts (disagreement note):** the sheet's
approximated task row draws three action glyphs (`✓ · ⏻ · ✕`), but the
sheet's own states-differ note under option A, the ruling comment, the
report option A, and the accepted UX journey plan (US-1/S2–S3, §7
command contract) are unanimous: the task-anchored row carries exactly
**Done and Mute** (the D-P11 shape; alarm-anchored rows keep their
landed Dismiss / Snooze / Cancel). The glyph row is an HTML
approximation artifact (the sheet labels it "HTML approximation, not a
render of the real widget"; its caption even mislabels the
alarm-anchored row's Dismiss as "Done"). This plan implements Done /
Mute — the unanimous normative shape — and records the glyph
discrepancy for the operator's merge-hold render review, where the REAL
widget renders decide.

### The rules (exact)

1. **Listing:** the alarm window's row fold `alarm_window_rows` keeps
   its first filter leg (`Insistence::Alarm`) and DROPS the anchor leg.
   An alarm-insistent payload anchored `ReminderAnchor::Task(task)` now
   yields a row carrying `task: Some(task)` and `alarm: None`; an
   alarm-anchored payload yields `alarm: Some(id)`, `task: None` —
   exactly as today. Break/tracker anchors still never appear (they
   cannot carry `Insistence::Alarm`; the insistence leg filters them).
2. **Ordering:** unchanged — the canonical `(occurrence, reminder)`
   order of `taskboard_domain::active_notifications`; mixed kinds
   interleave by that order, no kind grouping.
3. **Affordances:** a task-anchored row renders Done (`IconKind.check`,
   "Mark task done") and Mute (`IconKind.mute`, "Mute reminders") — the
   D-P11 labels verbatim. An alarm-anchored row renders exactly today's
   Dismiss / Snooze / Cancel (R-1: no Done/Mute leak).
4. **Commands:** Done dispatches `StateCommand::SetTaskDone { id,
   done: true }` (the D-P11 toast-row Done seam, `notification.rs`
   `notification_done`); Mute dispatches `StateCommand::
   SetTaskRemindersMuted { task, muted: true }` (the domain's mute
   command, `messages.rs:287-291`). One command per press, typed
   constructors shared by click and key.
5. **Appearance/disappearance:** the window opens iff the awaiting set
   is non-empty (`alarm_window_open`) — task rows now count (the
   window is the management surface the ruling names). A row leaves
   the awaiting set by the fold's own re-derivation when the task
   completes (`is_remindable`'s `is_open` gate) or its firings mute
   (`task_side_candidates`' muted gate) — domain law, unchanged.
6. **Keyboard:** no new ActionIds, no new keymap rows (the UX plan's
   wiring rows carry ActionId `—`). The existing `d`/`s`/`c` ladder
   routes through the same constructors the buttons use (click ≡ key),
   so on a task-anchored row the three timer verbs degrade to the typed
   no-op the constructors now return — a key never does more than the
   row's visible buttons.
7. **Kiosk:** no divergence — the alarm window is a window-level
   surface on both platforms (UX plan §2 platform scope "both"; no
   kiosk gate rows).

### Explicit non-goals

- The rule grammar is unchanged — `alarm` insistence on task rules
  stays accepted (ruling option B rejected).
- Alarm-anchored rows' affordances unchanged (R-1) — Dismiss / Snooze /
  Cancel only, same icons, same labels, same geometry.
- No escalation change — the ladder already escalates these payloads;
  a diff touching `taskboard-app` escalation is out of scope.
- No Board/Today/Review inline alarm affordance (R-2) — the window
  stays the single management surface.
- No unmute affordance in the window (the UX plan's US-1/S3 escape
  note); no snooze/dismiss on task rows (the ruling names Done / Mute
  only for this window; the toast surface's extra task buttons are that
  surface's own D-P11 table).
- No keyboard bindings for Done/Mute (no ActionId in the plan's
  contract).
- `scripts/mutation-accepted.txt` is NOT edited (dispatch law); the
  shifted pin lines are reported old→new for the operator-approved
  numbers-only renumber (the PR #1974 precedent).

## 2. Verified Premises — re-located on current main (worktree base
`78a6853f6` = `origin/main`)

| Claim | Current anchor (verified this session) |
|---|---|
| The fold filters Alarm AND Alarm-anchor | `crates/taskboard-ui-slint/src/presentation.rs:3493-3501` (`alarm_window_rows`; the `ReminderAnchor::Alarm(alarm) = note.anchor else return None` leg at 3499) |
| The escalation ladder is anchor-blind (premise, NOT touched) | `crates/taskboard-app/src/escalation.rs` `awaiting_alarms` |
| The rule's insistence reaches task-anchored payloads | `crates/taskboard-domain/src/reminders.rs:804-821` (`notifications_for`'s `ReminderRef::Rule` leg reads `rule.insistence`) |
| The Done seam's exact command (D-P11 toast rows) | `crates/taskboard-ui-slint/src/adapter/seams/notification.rs:77-84` (`notification_done` → `SetTaskDone { id, done: true }`) |
| The domain mute command | `crates/taskboard-domain/src/messages.rs:287-291` (`SetTaskRemindersMuted { task, muted }`) |
| Done drops the row | `crates/taskboard-domain/src/reminders.rs:1848-1850` (`is_remindable`: live ∧ open ∧ due-dated) and `:1526` (`task_side_candidates` skips not-remindable) |
| Mute drops the row | `crates/taskboard-domain/src/reminders.rs:1526` (`reminders.muted.contains(&task.id)` skips the task) |
| The window's open predicate | `presentation.rs:4045-4047` (`alarm_window_open` = non-empty rows) |
| The row model + row template | `crates/taskboard-ui-slint/ui/alarm-window.slint:36-39` (`AlarmRowModel { title, phrase }`), `:189-264` (three hardcoded IconButtons) |
| The index-keyed applier convention | `crates/taskboard-ui-slint/src/alarms.rs:586-640` (`on_row` + the three verb closures) |
| The keyboard ladder (click ≡ key) | `alarms.rs:659-701` (keymap resolve → the same `invoke_*` callbacks) |
| The D-P11 button vocabulary (icons + labels) | `crates/taskboard-ui-slint/ui/compositions/notification-surface.slint:126-131` (check/"Mark task done"), `:153-158` (mute/"Mute reminders") |
| The atlas staging (shared, ONE definition) | `crates/taskboard-ui-slint/tests/support/legacy_walks.rs:299-353` (`alarm_board_state`, `stage_alarm_window` — builds `AlarmRowModel` by hand) |
| The committed goldens' fixture stages no task rule | `tests/goldens/manifest.toml:242-245,338-341,380-383` (`alarm-window-1.0-{351,600,1500}` fixture `golden_state_enriched_at + add_alarm/deliver_alarm` — alarm-only) |
| No mutation pin inside the edit region | `scripts/mutation-accepted.txt` presentation.rs pins: none between 3424 and 3577 (first pin below the fold: 3577 in `review_card_body`) |

## 3. Design Decisions

1. **Row shape — option-carrying ids** (the dispatch plan's "row kind
   enum or option-carrying ids — decide"): `AlarmRow` widens to
   `alarm: Option<AdhocAlarmId>` + `task: Option<TaskId>` (exactly one
   is `Some` by fold construction). The `NotificationRow` precedent
   (`task: Option<TaskId>`) is the house shape for an anchor-split row;
   a kind enum plus two optional payloads would carry the same
   information twice.
2. **Verbs become kind-total constructors:** `alarm_command` and
   `alarm_command_with_snooze` return `Option<StateCommand>` — `None`
   for a task-anchored row (the row kind does not afford the timer
   verbs; the guard lives in the ONE constructor so click ≡ key by
   construction). New twin constructors
   `alarm_row_done_command` / `alarm_row_mute_command` return
   `Option<StateCommand>` — `None` for an alarm-anchored row (R-1's
   typed half; no Done/Mute can leak).
3. **The appliers' home — `adapter/seams/alarm_window.rs` (new):** the
   two new callbacks install in a new adapter seams module, called from
   `alarms.rs::install_alarm_callbacks_with_sink` (one line; the public
   installer's shape unchanged). Reason: the ux-coverage gate's wiring
   check resolves a §6 Callback cell only against an `adapter/`-path
   file (`on_<callback>`) plus the seam inventory manifest; the
   `adapter/seams/` family is the established home for exactly this
   seam shape (the notification surface's done/mute twins live there).
   The appliers stay index-keyed over the shared rows cell (the
   window's existing command-target convention — the UX plan's W-1/W-2
   "adapter seam" cell verbatim in spirit: the same applier body, in
   the seam family's home). `alarms.rs`'s three timer verbs and the
   keyboard ladder stay where they are (landed code, untouched beyond
   the Option plumbing).
4. **Model widening — one bit:** `AlarmRowModel` gains
   `task-anchored: bool` (the `TimerRowModel.alarm-rung` convention);
   the row template wraps the landed triple in `if (!row.task-anchored)`
   and adds the Done/Mute pair under `if (row.task-anchored)`. The
   alarm-anchored branch is byte-identical layout (the committed
   alarm-window goldens must stay byte-identical).
5. **Selection walk:** unchanged — index-keyed and kind-blind; the
   shrinking-roster clamp law already lives Rust-side (`alarms.rs`
   clamp) and holds for mixed kinds.
6. **Seam inventory:** the two new callbacks join `SEAM_INVENTORY`
   (the `#760` manifest) with the install site named in the comment;
   `ADAPTER_MODULES` gains the new seams module. The "deliberately
   unlisted" alarm-window block gains a carve-out note for the two
   adapter-side task-rule seams (the manifest's honesty rule: an added
   install is listed in the same commit).

## 4. Tasks — self-standing commits in compile order

Each task compiles, passes the memory-gated check, and is committed on
its own (`scripts/memory-gate.sh cargo fmt --all` before each commit;
hooks on; no `--no-verify`).

- **T1 (test first, red): the fold lists task-anchored payloads.**
  Unit test `us1_s1_rows_list_task_anchored_alarm_insistent_payloads`
  in `presentation.rs`'s test module: a state with an alarm-insistent
  explicit rule + delivered firing yields a row with `task: Some`,
  `alarm: None`; the alarm-anchored twin keeps `alarm: Some`,
  `task: None`; canonical order holds for a mixed roster; completion
  and mute (the domain's own gates applied to the fixture) drop the
  row on re-derivation. Also updates the two AlarmRow-construction
  tests (`attention_is_the_gained_edge`,
  `the_configured_alarm_snooze_routes_the_typed_postpone`) and the
  router test for the Option constructors. Then the fold edit
  (T1's code): drop the anchor leg, widen `AlarmRow`, Option-returning
  `alarm_command` / `alarm_command_with_snooze`, the two new
  constructors, and the router arms' `map_or(NoTarget, Command)`
  adaptation. Red first: the new test fails on the current fold (the
  task row is absent — the exact defect #1893 names).
- **T2: the window's surface.** `AlarmRowModel` widens
  (`task-anchored: bool`); `alarm-window.slint`'s row template grows
  the conditional Done/Mute pair and `alarm-row-done(int)` /
  `alarm-row-mute(int)` callbacks; the live pass (`alarms.rs` model
  map) projects the bit; every AlarmRowModel construction site gains
  the field (max probe, ring probe, drag probe, batch2b journey,
  task-detail journeys, `stage_alarm_window`). Contrast-twin unit +
  journey test `us1_s4_alarm_anchored_rows_keep_dismiss_snooze_cancel`
  (the alarm rows' three buttons still dispatch the three timer verbs;
  the task row's Done/Mute constructors refuse an alarm row — typed
  `None`). Structural inventory (`alarm_window_structural.rs`) gains
  the fold's honesty row (the Done/Mute conditional exists; the timer
  triple is conditional).
- **T3 (test first, red): the Done seam.**
  `adapter/seams/alarm_window.rs` installs `on_alarm_row_done` +
  `on_alarm_row_mute` (index-keyed, typed constructors, full-inbox
  logged drop — the `on_row` convention); `alarms.rs` calls it;
  `seams/mod.rs` declares it; `SEAM_INVENTORY` + `ADAPTER_MODULES`
  updated. Journey test
  `us1_s2_done_dispatches_set_task_done_and_drops_the_row` in the new
  `tests/journeys/alarm_window_task_rule_journeys.rs` (registered in
  `journey_suites.rs`): mixed roster, Done on the task row lands
  `SetTaskDone { id, done: true }` exactly, nothing else lands; the
  engine-gate applied to the fixture state drops the row on
  re-derivation (frozen clock `fixture::PINNED_NOW` for the elapsed
  phrase — no wall clock in the fixture).
- **T4 (test first, red): the Mute seam.** Journey test
  `us1_s3_mute_dispatches_set_task_reminders_muted_and_drops_the_row`:
  Mute lands `SetTaskRemindersMuted { task, muted: true }` exactly; the
  muted-gate re-derivation drops the row; the window's mute is
  mute-only (no unmute — R-1 scope).
- **T5: the new golden.** Fixture mint `alarm_task_rule_board_state()`
  in `legacy_walks.rs` (the enriched base + the tea alarm + one
  Alarm-insistent task rule delivered — the mixed roster) and the new
  atlas cell `alarm-window-task-rule-1.0-<realized>` (content-sized,
  the #1390 law; realized dimensions pinned after a probe run), staged
  through the shared `stage_alarm_window` (one definition), its own
  capture job in `legacy_remount.rs`, manifest row, sidecar. The three
  committed `alarm-window-1.0-{351,600,1500}` PNGs must stay
  byte-identical (hash-verified vs origin/main); the #1879 remount
  re-verify runs over the stem (no PNG change ⇒ no sidecar re-mint
  needed; a dump change ⇒ sidecars re-minted, PNGs still identical).
- **T6: gates + evidence.** ux-coverage gate exit 0; fmt, clippy
  `-D warnings`, nextest workspace, doc tests, deny, slint tokens;
  render sheet captured into `/var/tmp/alarm-window-task-rules-review/`
  from the real widget through the journey-harness snapshot path
  (frozen clock, both palettes, 1.0 and 0.5 scales, the differing
  states), README.txt per cell.

## 5. Tests — the named set (ux-coverage nominations verbatim)

| Test | Layer | Nominated by |
|---|---|---|
| `presentation.rs::us1_s1_rows_list_task_anchored_alarm_insistent_payloads` | fold unit (W-3) | UX plan §6 W-3 |
| `tests/journeys/alarm_window_task_rule_journeys.rs::us1_s2_done_dispatches_set_task_done_and_drops_the_row` | journey (W-1) | UX plan §6 W-1 |
| `tests/journeys/alarm_window_task_rule_journeys.rs::us1_s3_mute_dispatches_set_task_reminders_muted_and_drops_the_row` | journey (W-2) | UX plan §6 W-2 |
| `tests/journeys/alarm_window_task_rule_journeys.rs::us1_s4_alarm_anchored_rows_keep_dismiss_snooze_cancel` | journey (W-4, the contrast twin) | UX plan §6 W-4 |

Assertions are typed outcomes only (command equality, `matches!`,
roster facts) — no window-copy text assertions (AGENTS §5); the elapsed
phrase rides the frozen clock (`UiSettings::clock` /
`fixture::PINNED_NOW` convention the atlas staging already uses).

## 6. Goldens

| Golden | Change | Cause |
|---|---|---|
| `alarm-window-1.0-351.png`, `alarm-window-1.0-600.png`, `alarm-window-1.0-1500.png` | none (byte-identical, hash-verified) | no current fixture stages an alarm-insistent task rule; the alarm-anchored template branch is layout-identical |
| `alarm-window-task-rule-1.0-<realized>.png` + `.geometry.toml` + manifest row | NEW | the new row kind (additive; the mixed roster shows both kinds in one window — the operator's merge-hold render subject) |
| the three alarm stems' `.geometry.toml` sidecars | expected unchanged (the dumped element set — texts, grip dots, row-info — is kind-blind); re-mint ONLY if the dump changes, and then no PNG may change | the #1879 remount law |

Regen is the sanctioned scoped path: `TASKBOARD_REGEN_GOLDENS=1`
scoped to the atlas alarm tests only, never a corpus-wide re-baseline.

## 7. Serialisation (sibling chunks)

`presentation.rs` is free (PR #2009 landed). In flight, NOT merged:
#1902 (`anchored-overlay.slint`, `child-overlay-panel.slint`,
`m3b_overlay_stacking_journeys.rs`), #1926 (`toolbar.slint`,
`editing-facts.slint`, `keyscope.rs`, `adapter/sync.rs`,
`toolbar_activation_journeys.rs`), #1968 (habit editor picker +
projection). This chunk touches NONE of those files; `adapter/sync.rs`
is untouched (the ctx fill is router-side and this chunk adds no
ActionId). Rebases stay trivial.

**Mutation pins:** no pin sits inside the edit region (3424–3577 is
pin-free; the fold edit region's own lines carry none). Every
presentation.rs pin BELOW the last inserted line shifts by the net
inserted lines; pins ABOVE the region do not move. The exact old→new
table is computed after the final edit and reported (the
mutation-accepted.txt file itself is not touched).

## 8. Acceptance

- The fold returns task-anchored rows (typed; `task: Some`).
- Done/Mute journey legs land the exact typed commands; the row leaves
  the awaiting set under the domain's own gates.
- The alarm-anchored affordances pinned unchanged (the contrast twin).
- Existing alarm journeys + goldens stay green; the three committed
  alarm-window PNGs byte-identical.
- `bash scripts/ux-coverage.sh
  .artifacts/plans/2026-12-17-rulings-wave-1-alarm-task-rules-ux-plan.md
  --gate --root .` exits 0, every row FOUND.
- Closes #1893 (PR body; the PR itself is the dispatcher's/stage-3's).
