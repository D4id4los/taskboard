# [Plan] `tasks show` + `tasks list` counts — chunk 1 of the CLI read-only twins dispatch

- **Date**: 2026-12-12
- **Kind**: stage-1 implementation plan for chunk 1 (`feat/cli-twin-tasks-show`)
  of the dispatch plan
  `.artifacts/plans/2026-12-07-cli-read-only-twins-dispatch-plan.md`
  (§5 chunk 1; Part II US-1/US-2 + W-1..W-4, ACCEPTED 2026-12-12).
  Covers ledger rows 1–4, 6–7 (task.open, task.badges_display,
  task.due_phrase_display, task.track_total_display task leg,
  stack.count_display, task.recur_display).
- **Origin**: the dispatch plan (normative for scope: its §2 current
  state, §4 conventions 1–8, §5 chunk 1, Part II US-1/US-2/W-1..W-4);
  backlog #807 (T-24).
- **Status**: DRAFT → the stage-2 agent implements this as approved.
- **Goldens**: none — CLI-only; `crates/taskboard-ui-slint/tests/goldens/`
  untouched (a golden diff in this PR is a review finding by definition).

## 0. Recorded facts (all read at this branch's base, origin/main 514f62b4)

- `TasksCmd` lives at `crates/taskboard-app/src/cli.rs:2163`; `List` is
  the first variant (cli.rs:2165). `Show` slots after `List`.
- The pure-read exemplars: `tasks::list` / `list_on`
  (`commands/tasks.rs:178` / `:191` — `list_on` loads
  `app.engine.shared_state().load_full()` and projects without sending
  any `StateCommand`); the dispatch arm is `commands/mod.rs:2633`
  (`TasksCmd::List` → `emit_result(io, tasks::list_on(..), render)`).
- The live-task resolver is `resolve_task`
  (`commands/tasks.rs:711`): exact uuid, then unique ≥8-char prefix,
  then exact title; unknown → `CommandError::UnknownTask`, ambiguous →
  `CommandError::AmbiguousTask { candidates }` (the `title - uuid`
  `AmbiguousCandidate` idiom, `mod.rs:126-155`). Tombstones resolve
  only by exact uuid through `resolve_task_exact_any`
  (`tasks.rs:754`) — that is the delete-repeat affordance, **not**
  show's law.
- The row builder is `output::task_row`
  (`commands/output.rs:1207-1237`): id/title/done/order/duedate/
  due_marker/stack_id/stack_title/labels/scheduled/effort/importance/
  urgency. `due_marker` comes from `DueContext::compute(state, now)`
  (`output.rs:111`) — one captured render instant, `Utc::now()` at the
  list projection site (`tasks.rs:143-144`).
- `RecurRuleReceipt` (`output.rs:878-897`): series/anchor/pattern/
  bound/next/paused_until; built from a domain rule by `repeat_receipt`
  (`commands/repeat.rs:339-348`, `rule.pattern.text_form()` etc., with
  `next` from the domain's next-occurrence law).
- Reminder mute: `state.reminders.muted: BTreeSet<TaskId>`
  (`taskboard-domain/src/reminders.rs:695`); the existing read is
  `state.reminders.muted.contains(&task.id)`
  (`commands/reminders.rs:348`, the `task_muted` field).
- Tracked total (the D17 law, `taskboard-ui-slint/src/presentation.rs:2394-2418`):
  Σ over `state.tracking.entries` where `entry.task == subject` **and
  `entry.kind == TimeEntryKind::Work`** (the D-11/DR-5 respite ruling),
  each `entry.duration(now)` (open entries accrue to `now`; `duration`
  zero-clamps inverted skew), negative sums clamp to 0.
- `Task` fields (`taskboard-domain/src/entities.rs:774-844`):
  `description: String` (Markdown, always present — empty string is the
  honest null), `recur: Option<RecurRule>`, `live_labels()`, plus the
  fields `task_row` already projects.
- Stack header render: `render_text_list`
  (`commands/tasks.rs:768-827`) pushes `format!("== {} ==", group.title)`.
- Zero-live-board list behavior today: `stack_groups` filters stacks to
  an empty vec and the payload renders with exit 0. Part II US-2/S2
  changes that to the typed refusal (decision D5 below).
- Exit-code table rows live in `tests/cli/cli_exit_codes.rs` (the
  #1230/#1175 law, header comment lines 1-9): success 0, typed error 1,
  clap usage 2.
- Test harness law: `tests/cli/*.rs` parse real argv through
  `Cli::try_parse_from`, seed a hermetic standalone db
  (`common::standalone_config` + `forbidden_store` + `tempdir`), drive
  `dispatch_line` into `Vec` sinks, assert structural facts only.

## 1. Decisions (each settled here; stage 2 implements, not re-derives)

### D1 — The projection: `TaskShowView` in `commands/output.rs`

App-owned serde view (§4.3; never the domain's shapes). Fields, with
the precedent each copies:

| Field (serde name) | Type | Source | Precedent |
|---|---|---|---|
| `id` | `String` | `task.id.as_uuid().to_string()` | `TaskRow::id` (output.rs:144) |
| `title` | `String` | `task.title` | `TaskRow::title` |
| `done` | `bool` | `task.done.is_some()` | `TaskRow::done` |
| `order` | `i64` | `task.order` | `TaskRow::order` |
| `stack_id` | `String` | `task.stack.as_uuid()` | `TaskRow::stack_id` |
| `stack_title` | `String` | the stack lookup | `task_row`'s `stack_title` (output.rs:1208) |
| `labels` | `Vec<String>` | `task.live_labels()` → label titles | `task_row`'s labels fold (output.rs:1219) |
| `description` | `String` | `task.description` verbatim (Markdown) | `entities.rs:781` — always present; the empty string IS the honest null (no `Option` wrap: the field is never absent, only empty) |
| `duedate` | `Option<DateTime<Utc>>` | `task.duedate` | `TaskRow::duedate` |
| `due_marker` | `Option<DueMarker>` (kebab) | `DueContext::marker_of` | `TaskRow::due_marker` + `DueMarker` kebab serde (output.rs:90) |
| `scheduled` | `Option<DateTime<Utc>>` | `task.scheduled` | `TaskRow::scheduled` |
| `effort` | `Option<u64>` seconds | `task.effort.map(Effort::seconds)` | `task_row` (output.rs:1224) |
| `importance` / `urgency` | `Option<String>` canonical hyphenated | `text_form()` | `task_row` (output.rs:1225-1232) |
| `rule` | `Option<RecurRuleReceipt>` | the `repeat_receipt` fold (repeat.rs:339), **reused, not forked** — extract its per-rule projection into a `pub(crate) fn recur_rule_receipt(rule, task, day, now) -> RecurRuleReceipt` in `repeat.rs` that both `repeat_receipt` and `show_on` call | §5 non-goal "the `RecurRuleReceipt` shape, `None` when not repeating" |
| `reminders_muted` | `bool` | `state.reminders.muted.contains(&task.id)` | `reminders.rs:348` (`task_muted`) |
| `tracked_total_seconds` | `u64` | the D2 fold below | US-1 row 4 |

Derive `Debug, Clone, Serialize, PartialEq` (the `TaskRow` set).

### D2 — The tracked-total fold: one pure domain fn

The D17 law (Work-only, `duration(now)`, zero-clamp) is currently
implemented in the UI crate (`presentation.rs:2394`) — the app crate
calling into a UI-crate presentation fn for an engine-state fold would
invert the presentation dependency. `AppState` and `TimeEntry` are
domain types (`taskboard-domain/src/state.rs`), so:

- Add `taskboard_domain::tracked_total_seconds(state: &AppState,
  subject: TaskId, now: DateTime<Utc>) -> u64` — the exact D17 fold,
  doc-cited to presentation.rs:2394 and the D-11/DR-5 respite ruling.
  Zero network/UI/async — domain-crate discipline holds.
- `show_on` calls it with the same captured `now` as the
  `DueContext::compute` instant (one read, one `now`).
- `tracked_total_seconds` is whole seconds (US-1 "tracked total
  seconds"); the h/m/s phrase split stays presentation's business.
- Consolidating `presentation::tracked_total` onto the domain fn is
  **out of scope here** (it would touch GUI snapshot-adjacent code) —
  filed as `backlog:` issue
  [#1866](https://github.com/D4id4los/taskboard/issues/1866); `show`'s
  doc comment cites the law so the two folds cannot drift silently.

### D3 — Selector resolution: the live resolver, tombstones refuse

`show_on` uses `resolve_task` (`tasks.rs:711`) — the same classes as
`done`/`edit`: exact uuid (live or tombstone-by-exact-uuid is the
**typed unknown** refusal per the dispatch plan's non-goal: "no
tombstone leg — an unknown/tombstoned selector is the typed refusal"),
unique prefix, exact title. Ambiguous title → `AmbiguousTask` with the
`title - uuid` candidate rows, exit 1. No new error variant.

### D4 — `show_on` is the pure seam; `show` boots

Exactly the `list`/`list_on` shape (`tasks.rs:178-197`): `pub async fn
show(config, store, task: &str) -> Result<TaskShowView, CommandError>`
wrapping `pub fn show_on(app: &crate::App, task: &str) -> ...`.
`show_on` loads `shared_state().load_full()`, resolves the selector,
computes `DueContext::compute(&state, now)` with a single captured
`Utc::now()`, and projects. **No `StateCommand` is sent anywhere in
the read path** (§4.2). Dispatch arm: a `TasksCmd::Show` arm in
`tasks_line` (`mod.rs:2633` shape) → `emit_result(io,
tasks::show_on(app, &task), render_text_show)`; routing inherits the
Tasks family's `IpcOrLocal` lane (§4.5, compile-checked). The IPC
relay carries the argv (`Request::Exec`) — no wire change.

### D5 — `tasks list` with zero live boards becomes the typed refusal

Part II US-2/S2: the no-live-board `tasks list` run gets the typed
no-board refusal, exit 1. Decision: `list_on` (and only `list_on`'s
board-resolution prologue) returns the existing zero-board refusal
class — the `AmbiguousBoard { candidates: vec![] }` idiom `tasks::add`
already uses for exactly this state (`tasks.rs:245`), rendered by the
typed error lane; no new variant. Risk R1 below covers the existing
suite.

### D6 — The text-lane count segment

In `render_text_list` (`tasks.rs:768`), the stack header becomes
`== {title} ({n}) ==` where `n = group.tasks.len()` — the live count,
because the anchor-card filter already sits at the row source
(`tasks.rs:160-167` comment). Digit form (US-2 AC-1: "canonical digit
form"). JSON unchanged: `StackGroup` keeps deriving its count from the
tasks array — **the count is text-lane only** (§5 non-goal: no JSON
schema change to `TaskRow`/`StackGroup`).

### D7 — `render_text_show` grammar: canonical data forms only

One `field: value` line per present field, in `TaskShowView` field
order; absent optionals are omitted lines (the field-family segment
law, the `render_text_list` precedent's "omitted when absent"). The
canonical domain text forms, never re-spelled:

- identity block always: `task: {id}`, `title: {title}`, `state:
  open|done`, `stack: {stack_title} ({stack_id})`, `order: {order}`.
- `labels: a, b` (omitted when empty — the empty set is the honest
  null, US-1/S4).
- `description:` followed by the Markdown verbatim on the following
  lines (omitted when empty).
- `due: {iso}` + the marker glyph suffix exactly as `render_text_list`
  renders it (` !` overdue, ` ~` due-soon, tasks.rs:786-794); `starts:
  {iso}`; `effort: {Effort::text_form()}`; `importance:`/`urgency:` in
  the canonical hyphenated form.
- the rule block reuses `render_text_repeat`'s rule phrasing shapes
  (pattern/bound/next/paused — repeat.rs:362+) — the same canonical
  forms, not a second spelling.
- `reminders: muted|on`, `tracked: {tracked_total_phrase}` — the
  phrase glue may reuse the presentation `TrackedTotal` phrase shapes
  only if the app can do so without a UI-crate dependency; otherwise
  the line renders the canonical `{h}h {m}m {s}s` glue mirroring
  presentation.rs:2420 with a doc cite. (Decision for stage 2: check
  the dependency edge; the app crate must not gain a UI-crate
  dependency for a phrase — mirror-with-cite is acceptable, the text
  is a canonical data form.)

The rendered-text exception applies: tests may assert these canonical
data forms inside `render_text_show`'s output (the
`cli_output.rs:123` shape) but never assert help text, error prose, or
log lines.

### D8 — Exit-code rows (join the #1230 table in `cli_exit_codes.rs`)

| Case | Code | Mechanism |
|---|---|---|
| `tasks show <live task>` (decorated and bare) | 0 | the receipt including honest nulls |
| `tasks show <unknown/tombstoned selector>` | 1 | `report_to` (`UnknownTask`) |
| `tasks show <ambiguous title>` | 1 | `report_to` (`AmbiguousTask`, candidates in the structural detail) |
| `tasks show` clap usage error | 2 | clap (no positional) |
| `tasks list` zero live boards | 1 | D5's typed refusal |
| `tasks list` normal | 0 | unchanged |

### D9 — Test catalogue (TDD; one behavior per test; tokens in names)

New file `crates/taskboard-app/tests/cli/cli_tasks_show.rs`
(SPDx header `// SPDX-License-Identifier: AGPL-3.0-only`; harness per
`cli_tasks_json.rs:24-61`):

1. `us1_s1_show_projects_the_decorated_task` — seed a task decorated
   with labels, due date, scheduled, effort, importance, urgency, a
   recur rule, a muted reminder, and Work-kind tracked entries; run
   `tasks show <title>`; assert the projection carries each badge fact
   typed (structural field asserts on the JSON value / typed view) —
   US-1 AC-1.
2. `us1_s2_ambiguous_title_refuses_with_candidate_rows` — two live
   tasks sharing a title; run `tasks show <title>`; assert exit 1 and
   the structural detail carries both `title - uuid` candidate rows;
   the full uuid of one then resolves to that task (US-1/S2 escape).
3. `us1_s3_show_json_is_one_typed_line` — `--json` under the global
   flag; assert exactly one stdout line, fields typed: `labels` array,
   canonical hyphenated `importance`/`urgency`, `due_marker` kebab or
   null, `rule` object or null, `reminders_muted` bool,
   `tracked_total_seconds` unsigned (US-1/S3).
4. `us1_s4_show_of_a_bare_task_renders_honest_nulls` — a plain task:
   `rule` null, `reminders_muted` false, `tracked_total_seconds` 0,
   `labels` empty, exit 0 (US-1/S4 — the empty facts are the success
   shape; no quality ceiling).
5. `us2_s2_list_without_a_board_refuses_typed` — zero live boards;
   `tasks list` → exit 1, typed no-board refusal (US-2/S2).
6. `us1_show_unknown_selector_refuses_typed` — exit 1, typed unknown
   (no text assert); a tombstoned task's uuid also refuses.

Existing file `tests/cli/cli_output.rs`:

7. `us2_s1_stack_headers_carry_the_live_count` — the
   `render_text_list` render-row shape (`cli_output.rs:123` law):
   two stacks, 2 and 0 live tasks; headers read `== A (2) ==` and
   `== B (0) ==` (canonical digit forms; US-2 AC-1). This is a pure
   render-fn test — no engine, no clock.

Existing file `tests/cli/cli_exit_codes.rs`: the D8 rows join the
table (the success leg kills `-> 1` mutants; the failure legs kill
`-> 0` mutants).

Clock discipline (§4.7 + the clock-seam law): every fixture that sets
a due date anchors it relative to a captured `now: DateTime<Utc>`
passed through the projection's captured instant — a test asserts the
marker that follows from `(task.due, captured_now)`, never today's
date. No sleep, no wall-clock pin; `us1_s1`'s tracked-total leg uses
closed entries (deterministic durations) plus one open entry whose
expected accrual is computed from the same captured `now` the
projection received (single-read capture).

### D10 — Non-goals (from §5, restated so stage 2/3 can enforce)

No tombstone leg; no edits; no new engine command or `StateCommand`;
no JSON schema change to `TaskRow`/`StackGroup`; no census edits
(chunk 7); no #807 annotation (chunk 7).

## 2. Implementation order (TDD)

1. `tracked_total_seconds` in `taskboard-domain` + unit test (pure,
   proptest-eligible but the fixed-fixture unit suffices for the fold;
   the D17 law is the oracle).
2. `recur_rule_receipt` extraction in `repeat.rs` (behavior-neutral
   refactor; `cli_repeat.rs` stays green unweakened).
3. `TaskShowView` + `show_on`/`show` + dispatch arm + routing
   (inherit), with `cli_tasks_show.rs` tests 1–4, 6 red→green.
4. `render_text_show` (D7) green within tests 1–4.
5. The `list_on` zero-board refusal (D5) + test 5 + the exit-code rows.
6. The count segment (D6) + test 7 + `cli_tasks_json.rs` stays green
   byte-stable.
7. Fast gate: `scripts/run-quality-gates.sh cargo nextest run
   --workspace` (background + poll per the long-command discipline);
   then `scripts/ux-coverage.sh
   .artifacts/plans/2026-12-07-cli-read-only-twins-dispatch-plan.md
   --gate`: W-1..W-4 + US-1/US-2 FOUND/BOUND, chunks 2–7's rows
   MISSING (the stated steady state).

## 3. Risks

- **R1 (D5 behavior change)**: if any existing test exercises `tasks
  list` on a zero-board state expecting exit 0, it will now fail —
  the dispatch plan's Part II mandates the refusal, so such a pin is
  updated *as part of this chunk's intent* (named in the commit body),
  never silently weakened. Stage 2 greps
  `cli_tasks_json.rs`/`cli_standalone.rs` for the empty-board leg
  first.
- **R2 (rule extraction)**: moving the `RecurRuleReceipt` fold out of
  `repeat_receipt` must keep `next` computed with the same
  `day`/`now` arguments — a pure signature-preserving extraction;
  `cli_repeat.rs` is the tripwire.
- **R3 (tracked-total duplication)**: until the backlog consolidation
  lands, two folds express D17. Mitigation: the domain fn's doc cites
  presentation.rs:2394; the backlog issue names both sites.
- **R4 (pre-commit build contention)**: the dispatcher is pre-warming
  this branch's target dir; the plan commit's hook may wait on the
  build lock — expected, backgrounded per the long-command discipline.

## 4. Estimated diff size

~450–600 lines: domain fn + test (~40), repeat.rs extraction (~15
moved), `TaskShowView` + builders (~90), `render_text_show` (~70),
`cli.rs` variant (~10), dispatch arm (~10), `list_on` prologue (~10),
`cli_tasks_show.rs` (~200), `cli_output.rs` row (~25), exit-code rows
(~30).
