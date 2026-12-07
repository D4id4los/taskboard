# [Plan] CLI Read-Only Twin Family (#807) — Dispatch Plan & Agent Prompts

- **Date**: 2026-12-07
- **Kind**: dispatch plan — three-stage agent prompts (planning →
  implementation → review) for the 5 chunks of the CLI read-only twin
  family (issue #807, ux-triage finding T-24): closing or explicitly
  waiving every census cell whose CLI column is `U` while the GUI cell
  is served. No code in this commit.
- **Origin**:
  - GitHub issue **#807** (`gh issue view 807`) — the family issue,
    triaged 2026-11-30 `needs-design` with three wait conditions, all
    addressed by this plan (scheduling = this dispatch; cell
    cut + priority = §2's table and operator questions Q1–Q3;
    output-grammar parity = §3).
  - `.artifacts/reports/2026-11-14-ux-retrofit-triage-report.md` §3
    row **T-24** (line 96) — the finding and its plan-id enumeration;
    §5 S3 mapping (lines 140–190) — the exactly-once cell→finding map.
  - `docs/ux-surface-census.org` — the per-cell `U` registers (line
    numbers cited per row in §2).
  - `.artifacts/reports/2026-11-18-round9-cli-parity-sweep-report.md`
    §4 (lines 61–69) — the operator ruling's "GUI-only in special
    cases" letter and the recorded pure-interaction waiver precedent.
- **Status**: **READY after operator answers to Q1–Q4** (§7). The
  chunks are dispatchable once the waiver set (Q1) and the command-twin
  scope (Q2) are confirmed; the recommended defaults are baked into the
  chunk definitions so a "yes to all defaults" answer dispatches
  immediately. §4 carries the UX journey plan the family needs
  (AGENTS §7: user-visible CLI verbs require one before a dispatch plan
  chunks the work); its acceptance is the operator's answer to the
  questions, recorded on #807.

## 1. Current state (recorded, with citations)

### 1.1 Where the CLI surface lives

- The clap surface is one file: `crates/taskboard-app/src/cli.rs`
  (3219 lines). Top-level `Command` enum at `cli.rs:28`; family
  sub-enums: `BoardsCmd` `cli.rs:299`, `StacksCmd` `cli.rs:491`,
  `TimersCmd` `cli.rs:961`, `BreaksCmd` `cli.rs:1010`,
  `TrackCmd` `cli.rs:1434`, `HabitsCmd` `cli.rs:1578`,
  `ReflectionCmd` `cli.rs:1823`, `ConfigCmd` `cli.rs:1986`,
  `LabelsCmd` `cli.rs:2068`, `TasksCmd` `cli.rs:2164` (list/add/done/
  move/edit/delete/label/…). The global `--json` flag is
  `cli.rs:20` (`Cli.json`).
- Dispatch is `commands::dispatch` (`crates/taskboard-app/src/commands/mod.rs:1172`),
  one arm per `Command` variant, returning a `u8` exit code.

### 1.2 How the CLI reaches the engine

- `route_for_ipc` (`mod.rs:2849`) classifies every command into three
  lanes: `IpcRoute::Local` (boots an in-process core; e.g.
  `boards list`, `config print/path` — `mod.rs:2854-2885`),
  `IpcRoute::IpcOnly` (`status`, `daemon stop`, `config reload` —
  `mod.rs:2886-2897`), and `IpcRoute::IpcOrLocal` (relay to the
  serving daemon when one exists, else boot local — the whole
  mutation lane plus `Find`, `Export`, `Capture`, `Sync`,
  `mod.rs:2898-2946`).
- **The D-TC1 law** (`mod.rs:2907-2912`): reads must answer *the
  serving database's* truth — "Export reads the same engine state;
  splitting the read off onto a local boot would report a *different*
  database's history when a daemon serves the db". Every new read
  twin therefore routes `IpcOrLocal`, exactly like `Find`.
- The read path over a booted core is the exemplar pair:
  `with_core` (`commands/tasks.rs:46`) boots/loads, then
  `app.engine.shared_state().load_full()` — the `ArcSwap<AppState>`
  lock-free read (AGENTS §3) — as `find_on` does
  (`commands/find.rs:63`).

### 1.3 Output, exit codes, and test conventions

- **Output contract (ADR 0009 §output)**: typed serde projections —
  never the domain's serde shapes — rendered as human text, or under
  `--json` as one JSON line on stdout; runtime failures print
  `{"error":{"kind":…}}` on stderr with kinds from
  `CommandError::error_kind` (`commands/output.rs:1-15`).
  `emit_to` (`mod.rs:~1888-1898`) is the single print seam.
- **Exit codes**: 0 clean / 1 runtime failure / 2 clap usage error /
  130 second-signal force exit (`main.rs:121-122`; the parse-time
  value-parser precedent `parse_board_id` `cli.rs:536` turns a
  malformed id into exit 2 before any dispatch).
- **Tests**: per-family integration files under
  `crates/taskboard-app/tests/cli/` (`cli_tasks_json.rs`,
  `cli_habits.rs`, `cli_exit_codes.rs`, `cli_output.rs`,
  `cli_standalone.rs`, …) plus top-level `tests/cli_output.rs` and
  `tests/cli_tasks.rs`. The render families have structural pins
  (arity + distinguishment, never text assertions — AGENTS §5):
  `cli_standalone.rs:712-719` is the board/label/stack/find render
  arity pin.

### 1.4 The exemplar read-only twin: `find`

`find` (cli.rs:94, `#[command(alias = "search")]` cli.rs:93) is the
house pattern every chunk copies:

1. **Parser arm** with doc-comment grammar and typed value parsers
   (`cli.rs:94-107`; `FindType` ValueEnum `cli.rs:257` — "validation
   is the parse").
2. **Projection struct** in the command module, owned by the CLI, not
   the domain (`FindRow`, `commands/find.rs:24-40`, with a doc
   comment stating the degradation posture — dangling parent renders
   `None`, data degradation not an error).
3. **Read over the shared state**: `find` → `with_core` →
   `find_on(app, …)` → `shared_state().load_full()` → a pure
   `project(state, …)` fn (`find.rs:47-97`) that the REPL/session
   seam reuses.
4. **Render split**: `render_text_list` (`find.rs:184`) for the human
   lane, the struct itself for `--json`; "no hits is the empty table
   (exit 0), never an error" (`find.rs:6-7`).
5. **Tests**: structural render pins (`cli_standalone.rs:956-976`)
   plus the core ranking tests (`tests/core/find.rs`); the alias pin
   `us4_ac1_search_alias_matches_find` (census line 730).

### 1.5 What is missing (the family)

The triage's T-24 row (triage report line 96) enumerates the family by
plan ids (BF-8, TF-2/TF-4, CF-1/CF-2/CF-3, HB-4, RC-3/RC-4, RW-2/4/5,
TA-2/TA-4, SC-2); the per-cell register lives in the census and is
extracted, classified, and dispositioned in §2 below. Three cells the
triage's S3 mapping additionally folds into T-24 (`task.due_today`
CLI, `task.track_total_display` CLI, `task.recur_convert_to_habit`
CLI — triage report lines 164, 180-181) are included.

## 2. The cell table (every missing cell, classified)

Classification key — **READ**: new read-only CLI verb (output only);
**CMD**: new command twin dispatching the same `StateCommand` the GUI
verb mints (a write — see Q2); **WAIVE**: recorded GUI-only waiver per
the 2026-11-18 ruling's "onerous-to-meaningless" letter (sweep §4
precedent, lines 61-69); **COVERED**: a CLI verb already serves the
capability — the chunk lands a dated census supersession note, no new
verb. Defaults below are the recommended dispositions (Q1–Q3).

| Census row (census.org line) | GUI counterpart (what the twin must mirror) | Default disposition | Proposed CLI spelling |
|---|---|---|---|
| board.default_preset (444) | empty-board CTA minting `CreateStack` payloads (`board_presets.rs::DEFAULT_KANBAN`) | CMD | `boards preset [name]` |
| stack.resize (449) | column-width drag — GUI view state, never synced | WAIVE (Q1) | — |
| stack.count_display (450) | per-stack card-count badges on board columns | READ | `stacks list` (per-stack count column) |
| task.open (454, 815) | TaskDetail view (all detail fields at once) | READ | `tasks show <task>` |
| task.back (816) | detail back-navigation (pure interaction) | WAIVE (Q1) | — |
| task.badges_display (459) | card/detail decoration chips (due banner, labels, reminder, recur, tracking) | READ | `tasks show` badge projection section |
| task.due_phrase_display (460) | due chip phrase on cards/detail | READ | `tasks show` (and the existing `DueMarker` in `tasks list` `--json`) |
| task.due_today (644) | Today "Due today (re-commit)" verb → `StateCommand::TaskDueToday` | CMD (Q2) | `tasks due-today <task>` |
| nav.item_walk (461, 650, 841, 1296) | subject/item walk — retired at TaskDetail 2026-11-19 (J3 R-2/R-3), pure GUI cursor motion | WAIVE (Q1) | — |
| habit.convert_to_series (558, HB-4) | conversion submenu minting the convert command (T-23 composite, no post-commit undo — `undo.rs:250-261` posture) | CMD (Q2) | `habits convert-to-series <habit>` |
| habit.track_toggle (559) | card track toggle | COVERED in part; the CLI twin is backlog **#1318** — stays there | — |
| habit.time_display (560) | statistics surfaces | backlog **#1317** — out of scope | — |
| capture.quick (726) | quick-capture popup landing in the Inbox | COVERED — `capture` exists (`cli.rs:110`, #347); census supersession | `capture` (exists) |
| capture.dismiss (728) | on-screen capture overlay dismiss | WAIVE (Q1) | — |
| capture.hint_display (729) | capture hint text | WAIVE (Q1) | — |
| palette.search (730) | palette results | COVERED (already `E` via `find`/`search`) | — |
| palette.jump (731) | navigate the GUI to a hit | WAIVE (Q1; `find` already prints the jump id) | — |
| palette.results_display (732) | results panel display | COVERED by `find` output; census supersession | — |
| app.menu (733) | command-palette menu | WAIVE (Q1; sweep §4 names it) | — |
| app.focus_toggle (737) | focus-mode window toggle | WAIVE (Q1; sweep §4 names it) | — |
| task.reminder_snooze (826) | reminder snooze verb | CMD (Q2) — exact spelling settled by chunk 4's stage 1 against `commands/reminders.rs` | `tasks snooze …` |
| task.track_toggle (829) | card tracking toggle | COVERED — `track start`/`track stop` (`TrackCmd` `cli.rs:1434`); census supersession | — |
| task.track_entries_open (830) | tracking entries view | READ | `track list --task <task>` (extend `TrackCmd`) |
| task.track_total_display (834) | running-timer badge / total | READ | `track status` extension + `tasks show` total line |
| task.recur_convert_to_habit (838, RC-3) | recur→habit conversion verb (T-20 composite) | CMD (Q2) | `tasks recur-convert <task>` |
| task.recur_preview (839, RC-4) | recurrence preview list in the detail editor | READ | `tasks recur-preview <task>` |
| task.recur_display (840) | recurrence chip in detail | READ | `tasks show` recurrence section |
| board.roster_display (960, SC-2) | Settings board roster | READ | `boards roster` (local boards + binding) |
| board.publish_picker_site (970) | publish picker re-anchor (GUI presentation) | WAIVE (Q1) | — |
| connection.auto_list_backoff (965) | auto-list backoff display | READ (status line) | `status` extension |
| settings.env_lock_captions (966) | env-locked key captions | COVERED — `config set` refuses env-locked keys typed (#801); census supersession | — |
| files.publish_phase_display (967) | files publish phase chip | READ (status line) | `status` extension |
| files.adoption_state_display (968) | adoption state chip | READ (status line) | `status` extension |
| connection.roster_display (979, SC-2) | Settings connection roster | READ | `config connections` (list connectors + identity) |
| app.settings (978, SC-2) | Settings view itself | COVERED — `config print` is the parity twin (sweep CP-11, sweep line 46); census supersession | — |
| settings.facts_display (980, SC-2) | resolved-config facts panel | COVERED — `config print` (CP-11) | — |
| settings.env_override_display (981, SC-2) | env-override display | READ | `config print --overrides` (env-layer diff) |
| review.open (1077, RW-4) | enters the Review view | WAIVE (Q1) | — |
| plan.open (1095) | enters the planner view | WAIVE (Q1) | — |
| review.walk_* / inbox_* / file_* / carry_* / finish (1078-1089, RW-2) | the Review walk flow (GUI cursor + file/carry verbs over a live Flow) | WAIVE (Q1) — except the display rows below | — |
| plan.begin/commit_place, box_earlier/later/remove (1096-1100, RW-2) | planner box placement (GUI Flow) | WAIVE (Q1) | — |
| review.walk_preview (656, RW-5) | the walk's preview pane | READ | `review preview` |
| review.ledger_display (1101, RW-5) | review ledger panel | READ | `review ledger` |
| review.stats_display (1102, RW-5) | review stats panel | READ | `review stats` |
| alarm.dismiss (1188), alarm.snooze (1189) | alarm-window buttons (TA-2) | CMD (Q2) | `alarms dismiss` / `alarms snooze` |
| alarm.window_reposition (1191), alarm.button_hint (1192), alarm.window_display (1193) | alarm window presentation | WAIVE (Q1) | — |
| notification.dismiss (1194), notification.snooze (1196), notification.open (1200) | notification-popup verbs | CMD (Q2) | `notifications dismiss` / `notifications snooze` / `notifications open` |
| tracking.pill_stop (1389) | tracking pill stop | COVERED — `track stop`; census supersession | — |
| task.label_toggle_menu (1391) | label toggle menu | COVERED — `tasks label`/`tasks unlabel`; census supersession | — |

Deliberately **not** in this family (already homed elsewhere — do not
re-derive): `label.*` CLI cells and `task.label_assign/unassign`
(T-6, triage line 180), `task.reminders_mute` (T-27, line 825),
`task.due_today`'s GUI row (T-13, closed #796), `journal.branch_pick`
(#1155), `habit.track_toggle` (#1318), `habit.time_display` (#1317),
`task.select` (R-2, sweep §4), `boards use` dead verb (#776).

## 3. Design decisions (the parity grammar)

These settle the issue's wait condition (3) "output-grammar parity
rules with the GUI facts". Chunk stage-1 plans may refine within
these constraints; deviations need a recorded reason.

- **D-1 Command grammar** — twins extend the *existing family enums*,
  never new top-level verbs: reads land as subcommands
  (`tasks show`, `stacks list`, `track list`, `review ledger`,
  `boards roster`, `config connections`), command twins as siblings of
  the family's mutating verbs (`tasks due-today`, `tasks snooze`,
  `tasks recur-convert`, `habits convert-to-series`,
  `alarms dismiss|snooze`, `notifications …`). Selectors reuse the
  house grammar: `uuid | unique ≥8-char uuid prefix | exact title`
  (the `Find`/`tasks` selector doc grammar, `cli.rs` `TasksCmd`).
- **D-2 Routing** — every new twin routes `IpcOrLocal` (the D-TC1 law,
  `mod.rs:2907-2912`): the twin must answer the serving database's
  truth. The `route_for_ipc` match is exhaustive; each new variant
  lands in the `IpcOrLocal` arm deliberately (the pinned-lane
  convention, `mod.rs:2861-2882`).
- **D-3 Output** — the ADR 0009 contract verbatim (`output.rs:1-15`):
  a typed projection struct per verb owned by the command module,
  human text via a `render_text_*` fn, one JSON line under `--json`,
  `{"error":{"kind":…}}` refusals on stderr. Empty results are the
  empty table at exit 0 (the `find` posture, `find.rs:6-7`). Derived
  display facts (due banners, badges) reuse the GUI's *domain*
  computations — `DueContext`/`overdue_tasks`/`due_soon`
  (`output.rs:73-96`) — never a CLI-local reimplementation (one
  behavior, one implementation).
- **D-4 Command twins dispatch the existing `StateCommand`** — no new
  engine command is minted for any twin (the GUI verb's command is the
  contract; the CLI is the second front of the one-vocabulary rule).
  Where the GUI mint is a *composite* (convert flows: T-23/T-20, the
  no-post-commit-undo posture `undo.rs:250-261`), the CLI twin
  dispatches the same composite entry the GUI seam routes; the chunk
  stage-1 plan names it exactly.
- **D-5 Exit codes** — 0/1/2/130 unchanged (`main.rs:121-122`);
  selector-grammar violations are clap usage errors (exit 2) via
  value parsers (the `parse_board_id` precedent, `cli.rs:536`).
- **D-6 Waivers are recorded, not silent** — each WAIVE cell gets a
  dated census supersession note citing the 2026-11-18 ruling's
  GUI-only letter and sweep §4, so the census cell converts from `U`
  to `— (waiver, dated)` instead of silently staying `U`.
- **D-7 Census refresh is per chunk** — each chunk lands the census
  row edits for the cells it closes/COVEREDs/waives, keeping
  `docs/ux-surface-census.org` truthful at every merge.
- **D-8 REPL parity** — `dispatch_line` (`mod.rs:2193`) serves the
  REPL; each new verb is reachable there for free by construction;
  chunk plans verify it with one structural test, not a duplicate
  behavior test (AGENTS §5 one-behavior-one-test).

## 4. UX journey plan (family-level)

*Written per `.artifacts/templates/ux-journey-plan.md`; the fixed
level-2 headings and table headers below are the parser contract.
Status ACCEPTED once the operator answers Q1–Q4 (§7); the CLI is the
only surface touched — all GUI columns are unchanged by this family
and their census cells stay as they are.*

# [Plan] UX Journey Plan — CLI read-only twins (#807)

- **Date**: 2026-12-07
- **Kind**: UX journey plan — user stories, journeys, wiring contract
  for the CLI read-only twin family. No implementation decisions
  beyond the command contract (§3 D-1..D-8).
- **Origin**: issue #807; triage T-24; census registers; sweep §4.
- **Status**: DRAFT (ACCEPTED on operator answers to §7 Q1–Q4)
- **Surfaces touched**: CLI only (`crates/taskboard-app/src/cli.rs`,
  `src/commands/*`, `docs/ux-surface-census.org` CLI cells). No GUI
  file changes.
- **Platform scope**: desktop CLI / headless scripting; kiosk
  unaffected (no kiosk surface delta).

## 1. Scope & goals

A scripting user (or an operator over ssh) can inspect and drive, from
the terminal, the same facts and verbs the GUI serves: see one task's
full detail incl. badges/recurrence/totals (`tasks show`), re-commit a
task due today, preview and convert recurrence, convert a habit to a
series, read review/ledger/stats previews, list stacks with counts,
read board/connection rosters, read the env-override layer, and
dismiss/snooze alarms and notifications — each answering the serving
database's truth under a running daemon. Non-goals (each homed): pure
GUI-interaction cells (waived per Q1, D-6); `habit.track_toggle` CLI
(#1318); habit statistics (#1317); label-family CLI cells (T-6);
`journal undo/redo-to` (#1155); JSON schema versioning (existing
backlog).

## 2. Capability × surface matrix

<!-- GUI columns unchanged by this family; shown as-is per the census.
CLI column: the twin disposition. Header row is a parser contract. -->

| Capability | Board | TaskDetail | Today | Review | Settings | Capture | CLI |
|---|---|---|---|---|---|---|---|
| task.show (twin of task.open/badges/due_phrase/recur_display/track_total) | E | E | E | E | E | E | D (US-1) |
| task.due_today | — | — | E | — | — | — | X (US-2) |
| task.recur_preview | — | E | — | — | — | — | D (US-2) |
| task.recur_convert_to_habit | — | E | — | — | — | — | X (US-2) |
| habit.convert_to_series | — | — | E | — | — | — | X (US-3) |
| reminder.snooze / alarm.dismiss / alarm.snooze / notification.dismiss/snooze/open | — | E | E | — | — | E | X (US-4) |
| stack.count_display | E | — | — | — | — | — | D (US-5) |
| board.roster / connection.roster / settings.env_override (SC-2) | — | — | — | — | E | — | D (US-5) |
| review.walk_preview / ledger_display / stats_display | — | — | — | E | — | — | D (US-6) |
| track.entries_open | — | E | — | — | — | — | D (US-1) |
| nav.item_walk / palette.jump / app.menu / app.focus_toggle / capture.dismiss / capture.hint_display / review.open / plan.open / walk+place interaction verbs | E | E | E | E | E | E | — (waived, R-1) |

**Rulings** (every deliberate absence):

| ID | Ruling | Reason | Home |
|---|---|---|---|
| R-1 | Pure GUI-interaction cells stay GUI-only on the CLI (nav walk, palette jump, app menu/focus, capture overlay dismiss/hint, review/plan view-entry verbs and Flow-interaction verbs, stack.resize, alarm-window presentation) | The 2026-11-18 parity ruling's own letter: "GUI-only in special cases where a CLI implementation proves too onerous" — these are cursor/overlay/window state with no persisted effect; sweep §4 already recorded the precedent class | Q1 + census supersession notes (D-6) |
| R-2 | COVERED cells get census supersession notes, not new verbs (capture.quick, palette.results_display, task.track_toggle, settings.env_lock_captions, app.settings, settings.facts_display, tracking.pill_stop, task.label_toggle_menu) | A CLI verb already serves the capability; a new twin would duplicate it (one behavior, one implementation) | census rows, per chunk |

## 3. User stories

### US-1 — Inspect one task's full detail from a script

- **Story**: As a scripting user I want `taskboard tasks show <task>`
  so that I can read the same facts the TaskDetail view shows without
  opening the GUI.
- **Platforms**: desktop CLI (headless-safe).
- **Entry points**: CLI `taskboard tasks show <task>`; REPL line.
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given a live task with due date, labels, a reminder rule, a
    recurrence, and an open time entry, When `tasks show`, Then the
    human render carries one line per section (identity, state, due
    phrase, badges, recurrence, tracking total) and the `--json` line
    carries the same facts as typed fields — verified by a
    journey test embedding us1_s1.
  - AC-2: Given a tombstoned/unknown selector, Then a typed error
    kind on stderr, exit 1 (never exit 0 with prose) — us1_s2.
  - AC-3: Given a running daemon on the same database, Then `tasks
    show --json` answers the daemon's truth (D-TC1) — us1_s3.

### US-2 — Drive task recurrence and due-today from the terminal

- **Story**: When I am triaging the board over ssh I want to re-commit
  a task due today and preview/convert its recurrence so that the
  board's Today facts move without the GUI.
- **Platforms**: desktop CLI.
- **Entry points**: CLI `tasks due-today <task>`; `tasks recur-preview
  <task>`; `tasks recur-convert <task>`.
- **Priority**: P1
- **Acceptance**:
  - AC-1: `tasks due-today` dispatches the same `StateCommand` the
    Today verb mints; the resulting state equals the GUI path's
    (snapshot-level equivalence, us2_s1).
  - AC-2: `tasks recur-preview` prints the next occurrences read-only
    (no state change — the snapshot is byte-identical before/after,
    us2_s2).
  - AC-3: `tasks recur-convert` lands the conversion composite with
    the same no-post-commit-undo posture as the GUI (us2_s3).

### US-3 — Convert a habit to a series from the terminal

- **Story**: As a scripting user I want `habits convert-to-series` so
  that the HB-4 conversion has its CLI front.
- **Platforms**: desktop CLI.
- **Entry points**: CLI; REPL.
- **Priority**: P2
- **Acceptance**:
  - AC-1: the command dispatches the GUI's conversion composite entry;
    typed refusal classes match the GUI's (us3_s1).

### US-4 — Dismiss/snooze alarms and notifications from the terminal

- **Story**: When an alarm fires while I am in a terminal session I
  want to dismiss or snooze it from the CLI so that I do not have to
  reach the GUI window.
- **Platforms**: desktop CLI.
- **Entry points**: CLI `alarms dismiss|snooze`; `notifications
  dismiss|snooze|open`.
- **Priority**: P2
- **Acceptance**:
  - AC-1: each verb dispatches the same command the window button
    mints; an unknown occurrence id is a typed refusal, exit 1
    (us4_s1).

### US-5 — Read rosters and counts from the terminal

- **Story**: As an operator I want `stacks list`, `boards roster`,
  `config connections`, and `config print --overrides` so that board
  structure, bindings, and config layering are scriptable.
- **Platforms**: desktop CLI.
- **Entry points**: CLI; REPL.
- **Priority**: P2
- **Acceptance**:
  - AC-1: each verb prints the typed projection; empty roster is the
    empty table at exit 0 (us5_s1).

### US-6 — Read review previews from the terminal

- **Story**: As a reviewing user I want `review preview|ledger|stats`
  so that the Review surfaces' facts are readable without entering the
  view.
- **Platforms**: desktop CLI.
- **Entry points**: CLI; REPL.
- **Priority**: P3
- **Acceptance**:
  - AC-1: each verb is a pure read over the shared snapshot
    (us6_s1).

## 4. Journey specs

### US-1 — tasks show

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-1/S1 | CLI `tasks show <task>` | run the verb | — display only (shared-state read) | projection rendered (text or `--json`) | unknown/tombstoned selector → typed error, exit 1 (US-1/S1e) |
| US-1/S2 | CLI under a running daemon | same | IPC relay (`Request::Exec` lane) | daemon answers its own state | no daemon → local boot fallback (IpcOrLocal), same output |

### US-2 — due-today / recur

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-2/S1 | CLI `tasks due-today <task>` | run | `StateCommand::TaskDueToday` (the GUI verb's command) | receipt per the mutation envelope | already-due-today → idempotent receipt; unknown selector → typed refusal exit 1 |
| US-2/S2 | CLI `tasks recur-preview <task>` | run | — display only | next occurrences table | non-recurring task → typed refusal |
| US-2/S3 | CLI `tasks recur-convert <task>` | run | the GUI's conversion composite entry | receipt naming the minted habit | conversion refusals typed (the T-20 class) |

### US-3 — habit convert

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-3/S1 | CLI `habits convert-to-series <habit>` | run | the GUI's HB-4 composite entry | receipt | typed refusal classes as the GUI's |

### US-4 — alarms/notifications

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-4/S1 | CLI `alarms dismiss <id>` or `alarms snooze <id>` | run | the window-button command | receipt | unknown occurrence → typed refusal exit 1 |
| US-4/S2 | CLI `notifications dismiss`, `notifications snooze`, or `notifications open <id>` | run | the popup-button command | receipt | unknown notification → typed refusal exit 1 |

### US-5 — rosters/counts

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-5/S1 | CLI `stacks list`, `boards roster`, `config connections`, `config print --overrides` | run | — display only | typed projections | empty roster → empty table exit 0 |

### US-6 — review reads

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-6/S1 | CLI `review preview`, `review ledger`, or `review stats` | run | — display only | typed projections | empty ledger → empty table exit 0 |

## 5. Interaction flows

Single-surface, single-step journeys (CLI verb → projection or
command receipt); no multi-surface flow diagrams are implied. The one
branch point — IpcOrLocal — is D-2/US-1/S2 and needs no diagram: it
is the existing `route_for_ipc` machinery, not new flow state.

## 6. Wiring inventory

| ID | Surface file | Widget | Callback | Adapter seam | ActionId | Commands | Row addressing | Journey steps | Test |
|---|---|---|---|---|---|---|---|---|---|
| W-1 | crates/taskboard-app/src/cli.rs | — | — | — | — | TasksCmd::Show | — | US-1/S1 | tests/cli/cli_tasks_json.rs::us1_s1_tasks_show_projects_all_sections |
| W-2 | crates/taskboard-app/src/commands/tasks.rs | — | — | — | — | StateCommand::TaskDueToday (existing) | — | US-2/S1 | tests/cli/cli_tasks_json.rs::us2_s1_due_today_twin_matches_gui_command |
| W-3 | crates/taskboard-app/src/commands/tasks.rs | — | — | — | — | TasksCmd::RecurPreview / RecurConvert | — | US-2/S2, US-2/S3 | tests/cli/cli_tasks_json.rs::us2_s2_recur_preview_is_a_pure_read |
| W-4 | crates/taskboard-app/src/commands/habits.rs | — | — | — | — | HabitsCmd::ConvertToSeries | — | US-3/S1 | tests/cli/cli_habits.rs::us3_s1_convert_to_series_twin_dispatches |
| W-5 | crates/taskboard-app/src/commands/reminders.rs | — | — | — | — | AlarmsCmd/NotificationsCmd (new family enums or TasksCmd siblings — chunk decides) | — | US-4/S1, US-4/S2 | tests/cli/cli_reminders.rs::us4_s1_alarm_snooze_twin_dispatches |
| W-6 | crates/taskboard-app/src/commands/stacks.rs | — | — | — | — | StacksCmd::List | — | US-5/S1 | tests/cli/cli_standalone.rs::us5_s1_stacks_list_counts_and_empty_table |
| W-7 | crates/taskboard-app/src/commands/config.rs | — | — | — | — | ConfigCmd::Connections / print --overrides; BoardsCmd::Roster | — | US-5/S1 | tests/cli/cli_output.rs::us5_s1_rosters_and_env_overrides_project |
| W-8 | crates/taskboard-app/src/commands/reflection.rs | — | — | — | — | ReviewCmd reads (preview/ledger/stats — home settled by chunk 5 stage 1) | — | US-6/S1 | tests/cli/cli_journal.rs::us6_s1_review_reads_are_pure |
| W-9 | crates/taskboard-app/src/commands/mod.rs | — | — | — | — | route_for_ipc arms (IpcOrLocal) | — | US-1/S2 | tests/cli/cli_ipc.rs::us1_s3_twin_answers_daemon_truth |

## 7. Command-contract delta

| Kind | Name | Payload sketch | Journeys |
|---|---|---|---|
| StateCommand | *(none new)* | every twin dispatches an existing StateCommand (D-4) | all |
| Cli variant | TasksCmd::Show / DueToday / RecurPreview / RecurConvert | selector + projection flags | US-1, US-2 |
| Cli variant | HabitsCmd::ConvertToSeries | selector | US-3 |
| Cli variant | alarm/notification dismiss-snooze-open siblings | occurrence id + span | US-4 |
| Cli variant | StacksCmd::List; BoardsCmd::Roster; ConfigCmd::Connections, print --overrides; review reads | none / projection flags | US-5, US-6 |

## 8. Verification plan

- **Journey tests** (step-ID-named, under `crates/taskboard-app/tests/cli/`):
  the W-1..W-9 test column names above.
- **Seam tests**: exact-command assertions that each twin dispatches
  the GUI's `StateCommand` (W-2/W-4/W-5 classes) — structural
  `matches!` assertions, never text (AGENTS §5).
- **Fold/presentation tests**: render arity + distinguishment pins in
  the `cli_standalone.rs:712` style; empty-table pins.
- **Kiosk gates**: n/a — no kiosk surface delta.
- **Manual**: none required; every acceptance is machine-verified.
  The stage-3 walkthrough covers the CLI help text discoverability
  (`taskboard help <family>`) as the only human-judged affordance.

## 9. Definition of done

- [ ] `scripts/ux-coverage.sh <this file> --gate` exits 0
- [ ] Every P1 story's journey completes end-to-end including escapes
- [ ] Walkthrough protocol executed at stage 3; findings resolved or
  homed
- [ ] All matrix absences carry rulings; census updated per chunk (D-7)
- [ ] Non-goals filed as backlog issues (#1317/#1318/#1155 already
  homed; new findings per AGENTS §7)

*(end of the UX journey plan section; the dispatch-plan sections
resume.)*

## 5. Chunks & ordering

| Chunk | Origin slice | Branch | Covers | UX coverage | Size |
|---|---|---|---|---|---|
| 1 | §2 rows: task.open, task.back(waive), badges, due_phrase, recur_display, track_total, track_entries_open, nav.item_walk(waive) | `feat/cli-twins-tasks-show` | `tasks show` + `track list --task` + `track status` total + the waived-cells census notes | US-1 (P1) + W-1, W-9 | M |
| 2 | §2 rows: task.due_today, recur_preview, recur_convert_to_habit | `feat/cli-twins-task-verbs` | `tasks due-today`, `tasks recur-preview`, `tasks recur-convert` | US-2 (P1) + W-2, W-3 | M |
| 3 | §2 row: habit.convert_to_series (HB-4) | `feat/cli-twins-habit-convert` | `habits convert-to-series` | US-3 + W-4 | S |
| 4 | §2 rows: reminder_snooze, alarm.dismiss/snooze, notification.dismiss/snooze/open; window cells waived | `feat/cli-twins-alarm-verbs` | alarm/notification dismiss/snooze/open siblings | US-4 + W-5 | M |
| 5 | §2 rows: stack.count_display, board.roster, connection.roster, env_override, auto_list_backoff, publish_phase/adoption displays, review.walk_preview/ledger/stats; all COVERED cells' census notes | `feat/cli-twins-rosters-reviews` | `stacks list`, `boards roster`, `config connections`, `config print --overrides`, `status` extension lines, `review preview|ledger|stats` | US-5, US-6 + W-6..W-8 | M |

**Dependency graph**: chunks 1–5 are mutually independent (disjoint
families; all branch off `origin/main`); chunk 2 depends on nothing
from chunk 1 (different verbs, same file `tasks.rs` — if run in
parallel expect a trivial rebase; serial 1→2 is the default).
Recommended order 1→2→3→4→5 (effort-ordered; 3 is the small one and
can ride anywhere). Waiver census notes (R-1) land with chunk 1 so the
census shows the family's cut earliest; Q1 must be answered before
chunk 1 dispatches.

**Dispatch mechanics**: (template verbatim) one agent session per
prompt, in order (N.1 → N.2 → N.3 within a chunk); independent chunks
may run concurrently as separate sessions; never two agents share a
worktree. Every chunk works in `../taskboard-WT-<branch>` next to the
project root (AGENTS §8), branched off the then-current `main`, no PR
ever stacked. **Branch names are never reused after their PR lands**
(AGENTS §8, issue #415): a resume/second round of a chunk works on
`<branch>-v2` (or re-branches off the fetched `origin/main`), never on
the landed branch. Create worktrees with `git worktree add -b <branch>
../taskboard-WT-<branch>`. Disk hygiene: any agent creating or
recreating a worktree runs `scripts/worktree-doctor.sh` from the main
checkout first — nonzero exit stops the chunk; stage 3 removes the
worktree as its final handoff task.

**Shared execution model** (binding for every chunk):

**Long-command discipline** *(binding for every chunk, every stage —
full law: `docs/agent_dispatch.org` §2)*:

1. *The coverage trio never runs inside a subagent*: a stage-2/stage-3
   agent's gate is the pre-commit hooks (automatic) plus
   `scripts/run-quality-gates.sh cargo nextest run --workspace`
   (flock-safe, ~4–6 min; background + poll with useful work between
   polls if needed). The dispatcher runs the full AGENTS §10 suite in
   its own session between stage 2's landing and stage 3's ship; CI's
   Code Coverage check runs it authoritatively on the PR.
2. *Stage 3's scope ends at PR-open*: the stage-3 agent rebases,
   reviews, fixes, pushes, opens the PR, and reports — it does NOT
   watch CI. The dispatcher owns `gh pr checks --watch`, the
   `mergeStateStatus CLEAN` verification, teardown, and at-merge issue
   closures.
3. *Any command a subagent expects to exceed ~5 minutes runs
   backgrounded* with short interleaved polls and useful work between
   polls — and the agent commits all landed work BEFORE any wait.
   *Flock deferral (#879)*: when the gate lock is contended and no
   other useful work remains, never block — commit all landed work,
   report "gate deferred: lock held by <holder>", and end the stage;
   the dispatcher runs the gate.
4. *Stage prompts restate this discipline verbatim* (an agent that
   must find it in another file will not carry it).
5. *Dispatcher stage-exit verification*: before dispatching stage N+1,
   the dispatcher verifies stage N's landed state in the worktree
   (commits present, tree clean, gate evidence re-runnable). A stalled
   or quota-cut stage is completed from its landed commits or resumed
   with a state-check message — never re-dispatched blind.
6. *Resource law*: at most **3 concurrent work-performing agents per
   box**, staggered ≥3 minutes apart; the dispatcher's full §10 suite
   counts as ONE slot toward the cap; every real build and the
   pre-commit hook's clippy step route through
   `scripts/memory-gate.sh`; self-capped long runs route
   `memory-gate.sh --preflight` only (two-mode routing). Gate
   deferral follows item 3. Evidence: the 2026-11-17 global OOM
   report; full law `docs/agent_dispatch.org` §2.

0. **Every stage, every agent**: out-of-scope findings become
   `backlog:` GitHub issues (or comments on existing ones) the moment
   they are discovered, without asking (AGENTS §7 standing
   authorization). "No push / no PR" governs git refs only — never
   issues.

1. **Stage 1 — planning agent**: creates the worktree
   `../taskboard-WT-<branch>` on a new branch off `origin/main`,
   writes the TDD-first plan at
   `.artifacts/plans/<today>-<topic>-plan.md`, resolving every open
   question with a recorded decision, commits it (`docs(plan): …`).
   No implementation, no push.
2. **Stage 2 — implementation agent**: continues in that worktree,
   implements per the approved plan — TDD, every commit standalone,
   fast gate green per the discipline above. Implements exactly the
   wiring inventory rows the chunk claims, embeds journey-step tokens
   in test names, and runs `scripts/ux-coverage.sh
   .artifacts/plans/2026-12-07-cli-read-only-twins-dispatch-plan.md
   --gate` before reporting done (MISSING on a claimed row is not
   done). Does **not** push or open a PR. Reports deviations.
3. **Stage 3 — review agent**: **begins by rebasing onto `main`**
   (`git fetch origin --prune`, rebase onto `origin/main`, the AGENTS
   §8 rebase dance; push `--force-with-lease` if history was
   rewritten), reviews the entire post-rebase branch diff against the
   chunk's acceptance criteria + AGENTS rules **plus the code-quality
   mandate below**, re-runs the fast gate, fixes every finding on the
   branch. **Its scope ends at PR-open**: push, open the PR to `main`
   with `gh`, report the URL — the *dispatcher* owns `gh pr checks
   --watch`, `mergeStateStatus CLEAN` verification, teardown (`git -C
   /home/viktoria/src/taskboard worktree remove --force
   ../taskboard-WT-<branch>`, absolute anchor, confirm via `git
   worktree list`), and at-merge issue closures. This family's origin
   cites a UX journey plan (§4), so stage 3 additionally carries the
   **UX completeness mandate**: re-run `scripts/ux-coverage.sh
   .artifacts/plans/2026-12-07-cli-read-only-twins-dispatch-plan.md
   --gate`; execute the walkthrough protocol (docs/ux_planning.org)
   over the chunk's stories — the four walkthrough questions per step
   with evidence, then the six-heuristic pass over the touched CLI
   surface (help text, error messages as typed kinds); BLOCKER/MAJOR
   findings fixed on the branch, MINOR findings become backlog issues.
   Never merges; never touches `main`.

**Code-quality mandate** (stage 3, every chunk — implementation
chunks): beyond functional review, evaluate (a) code quality: naming,
comment discipline (comments state constraints, not narration),
idiomatic use of the approved stack, no dead code or speculative
generality, test quality per AGENTS §5; (b) the Single Responsibility
Principle: the crate-role boundaries of AGENTS §2 are the SRP line — a
boundary violation is an SRP violation; (c) a single level of
abstraction per function body: a function either orchestrates named
operations or works in primitive data, never mixes. Findings are fixed
on the branch like any other finding.

## 6. Chunk prompts

## Chunk 1 — `tasks show` + tracking reads (`feat/cli-twins-tasks-show`)

- **Covers**: §2 rows task.open (READ), task.badges_display (READ),
  task.due_phrase_display (READ), task.recur_display (READ),
  task.track_total_display (READ), task.track_entries_open (READ),
  task.back + nav.item_walk (WAIVE census notes). Normative: §3
  D-1..D-8; §4 US-1 + R-1. Non-goals: no due-today/recur verbs
  (chunk 2), no `tasks list` changes beyond the existing DueMarker.
- **Acceptance**: `tasks show <task>` with the sectioned human render
  and the one-line `--json` projection; `track list --task` and the
  `track status`/`tasks show` total; journey tests
  `us1_s1_tasks_show_projects_all_sections`, `us1_s2_*` (typed
  refusal, exit 1), `us1_s3_twin_answers_daemon_truth`
  (W-1, W-9, plus a W-9-adjacent ipc pin); waived-cells census notes
  (D-6) for task.back and nav.item_walk; `scripts/ux-coverage.sh …
  --gate` green.

**Prompt 1.1 (planning):**

```text
You are the stage-1 PLANNING agent for chunk 1 of the CLI read-only twins dispatch ("tasks show + tracking reads", branch feat/cli-twins-tasks-show) in the taskboard repo at /home/viktoria/src/taskboard.

1. Read AGENTS.md, then: the dispatch plan .artifacts/plans/2026-12-07-cli-read-only-twins-dispatch-plan.md §1-§4 (D-1..D-8 are normative; §4 US-1/R-1 are this chunk's journey slice) and issue #807 (gh issue view 807 --repo D4id4los/taskboard).
2. Read the seams you extend: crates/taskboard-app/src/cli.rs (TasksCmd at :2164, the Find arm :94 as the read-twin exemplar, parse helpers ~:536), crates/taskboard-app/src/commands/tasks.rs (with_core :46, the list projection and DueContext use), crates/taskboard-app/src/commands/find.rs (FindRow :24, find_on :57, project :71, render_text_list :184), crates/taskboard-app/src/commands/mod.rs (dispatch :1172, route_for_ipc :2849 — your new variants must land in the IpcOrLocal arm per D-TC1 :2907), commands/output.rs:1-15 (the ADR 0009 contract). Tests you must not break: crates/taskboard-app/tests/cli/cli_tasks_json.rs, tests/cli/cli_standalone.rs (render-arity pins :712), tests/cli/cli_ipc.rs, tests/cli/cli_exit_codes.rs.
3. Run scripts/worktree-doctor.sh from /home/viktoria/src/taskboard first (nonzero exit = resource floor breached: STOP and report), then create the worktree: git worktree add -b feat/cli-twins-tasks-show ../taskboard-WT-feat-cli-twins-tasks-show origin/main (never without -b, never on main — AGENTS §8).
4. Write a detailed TDD-first plan at .artifacts/plans/<today>-cli-twin-tasks-show-plan.md settling: the exact TasksCmd::Show selector grammar (reuse the house uuid|prefix|title selector), the projection struct's fields per section (identity/state/due-phrase/badges/recurrence/tracking-total — derive badges and due phrases from the same domain computations the GUI uses, e.g. output.rs DueContext, never a CLI-local re-implementation, D-3), the render_text shape, the track list --task and total extensions, the exact StateCommand-free read path (find.rs pattern), the census supersession notes for task.back and nav.item_walk (waivers, D-6), and the test catalogue embedding us1_s1/us1_s2/us1_s3 tokens. Resolve every open question with a recorded decision; deviations from D-1..D-8 need a recorded reason.
5. Commit it as: docs(plan): chunk 1 tasks-show twin plan. Do not implement; do not push.
6. Backlog issues: open/comment on `backlog:` GitHub issues autonomously for any out-of-scope finding (AGENTS §7 standing authorization) — "no push" never means "no issues"; list the issue numbers in your report.

Long-command discipline (binding, from docs/agent_dispatch.org §2): the coverage trio never runs inside a subagent — your gate is the pre-commit hooks plus `scripts/run-quality-gates.sh cargo nextest run --workspace`; any command expected over ~5 minutes runs backgrounded with short interleaved polls, committing all landed work BEFORE any wait; when the gate lock is contended and no useful work remains, never block — commit, report "gate deferred: lock held by <holder>", end the stage; every cargo invocation routes through scripts/memory-gate.sh.

Report: plan path, decisions, risks, estimated diff size.
```

**Prompt 1.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk 1 of the CLI read-only twins dispatch ("tasks show + tracking reads", branch feat/cli-twins-tasks-show).

1. Read AGENTS.md, the dispatch plan .artifacts/plans/2026-12-07-cli-read-only-twins-dispatch-plan.md §1-§4, and the stage-1 plan (.artifacts/plans/*cli-twin-tasks-show*-plan.md) in the worktree ../taskboard-WT-feat-cli-twins-tasks-show (branch feat/cli-twins-tasks-show). Recreate the worktree on that branch if missing (worktree-doctor first; -b off origin/main).
2. Implement exactly per the approved plan, TDD, every commit standalone (rebase-merge hygiene). Hard rules: SPDX header AGPL-3.0-only on new files; #![forbid(unsafe_code)] stays; no tokio sleeps in tests — poll predicates or pause/advance; no text assertions — assert typed outcomes and structural render facts (the cli_standalone.rs:712 arity-pin style); no new StateCommand (D-4); route every new variant IpcOrLocal (D-2); empty result = empty table exit 0 (D-3); land the waived-cells census notes for task.back and nav.item_walk in docs/ux-surface-census.org (D-6).
3. Run the fast gate green: scripts/run-quality-gates.sh cargo nextest run --workspace (plus the pre-commit hooks on every commit). Then run scripts/ux-coverage.sh .artifacts/plans/2026-12-07-cli-read-only-twins-dispatch-plan.md --gate — MISSING on a claimed row is not done.
4. Bookkeeping owned here: none beyond the census notes (backlog #1318/#1317 stay open; do not touch them).
5. No push, no PR — shipping is stage 3's last task. Never push to or merge main.
6. Backlog issues: open/comment on `backlog:` GitHub issues autonomously for any out-of-scope finding (AGENTS §7 standing authorization); list the numbers.

Long-command discipline (binding, from docs/agent_dispatch.org §2): the coverage trio never runs inside a subagent — your gate is the pre-commit hooks plus `scripts/run-quality-gates.sh cargo nextest run --workspace`; any command expected over ~5 minutes runs backgrounded with short interleaved polls, committing all landed work BEFORE any wait; when the gate lock is contended and no useful work remains, never block — commit, report "gate deferred: lock held by <holder>", end the stage; every cargo invocation routes through scripts/memory-gate.sh.

Report: per-gate results, any deviation from the plan and why.
```

**Prompt 1.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk 1 of the CLI read-only twins dispatch (branch feat/cli-twins-tasks-show).

1. Read AGENTS.md, the dispatch plan .artifacts/plans/2026-12-07-cli-read-only-twins-dispatch-plan.md §1-§5 (the code-quality mandate and the UX completeness mandate apply to you), and the stage-1 plan; then review the full branch diff (git diff origin/main...HEAD) in ../taskboard-WT-feat-cli-twins-tasks-show. BEGIN by rebasing onto main: git fetch origin --prune; rebase the branch onto origin/main (AGENTS §8 rebase dance); push --force-with-lease only if history was rewritten.
2. Functional focus (chunk-specific traps): (a) the projection must derive badges/due phrases from the domain computations, not re-implement them — a CLI-local due-banner reimplementation is a blocker (D-3, one behavior one implementation); (b) no new StateCommand may have been minted (D-4); (c) route_for_ipc: the new variants must sit in the IpcOrLocal arm — a Local pin would answer a different database's truth under a daemon (D-TC1, mod.rs:2907); (d) the empty-table exit-0 posture (no "no hits"-as-error regressions); (e) the us1_s2 typed-refusal test must assert the error kind, not message text; (f) the census notes must be dated waivers citing the 2026-11-18 ruling, not silent cell deletions; (g) the tests the chunk touched in cli_tasks_json.rs/cli_standalone.rs/cli_ipc.rs must not have been weakened.
3. Code-quality mandate (verbatim from dispatch plan §5): beyond functional review, evaluate (a) code quality: naming, comment discipline (comments state constraints, not narration), idiomatic use of the approved stack, no dead code or speculative generality, test quality per AGENTS §5; (b) the Single Responsibility Principle: the crate-role boundaries of AGENTS §2 are the SRP line — a boundary violation is an SRP violation; (c) a single level of abstraction per function body: a function either orchestrates named operations or works in primitive data, never mixes. Findings are fixed on the branch like any other finding.
4. UX completeness mandate: re-run scripts/ux-coverage.sh .artifacts/plans/2026-12-07-cli-read-only-twins-dispatch-plan.md --gate; execute the walkthrough protocol (docs/ux_planning.org) over US-1 — the four walkthrough questions per step with evidence, then the six-heuristic pass over the CLI surface (help text discoverability via `taskboard help tasks`, typed error kinds). BLOCKER/MAJOR fixed on the branch; MINOR become backlog issues.
5. Re-run the fast gate yourself (scripts/run-quality-gates.sh cargo nextest run --workspace); any failure is a finding. Fix every issue directly on the branch (amend/reword — no duplicate-subject fixups).
6. Ship: push the branch, open the PR to main with gh, then report the URL — do NOT watch CI (the dispatcher owns gh pr checks --watch). main is protected: never merge; the user merges on GitHub.
7. Backlog issues: open/comment autonomously for out-of-scope findings (AGENTS §7); list the numbers.
8. Teardown is the dispatcher's (stage-3 scope ends at PR-open): do not remove the worktree yourself; report its path and that everything is pushed.

Long-command discipline (binding, from docs/agent_dispatch.org §2): the coverage trio never runs inside a subagent — your gate is the pre-commit hooks plus `scripts/run-quality-gates.sh cargo nextest run --workspace`; any command expected over ~5 minutes runs backgrounded with short interleaved polls, committing all landed work BEFORE any wait; when the gate lock is contended and no useful work remains, never block — commit, report "gate deferred: lock held by <holder>", end the stage; every cargo invocation routes through scripts/memory-gate.sh.

Report: verdict, findings (functional + mandates), what you fixed, PR URL, worktree path. Never merge; never touch main.
```

## Chunk 2 — task due-today / recurrence twins (`feat/cli-twins-task-verbs`)

- **Covers**: §2 rows task.due_today (CMD), task.recur_preview (READ),
  task.recur_convert_to_habit (CMD, RC-3). Normative: §3 D-1..D-8; §4
  US-2. Non-goals: no habit-side verbs (chunk 3), no `tasks show`
  changes.
- **Acceptance**: the three verbs; `us2_s1_due_today_twin_matches_gui_command`
  (exact-command assertion that the same `StateCommand::TaskDueToday`
  payload the GUI mint produces), `us2_s2_recur_preview_is_a_pure_read`
  (snapshot byte-identical before/after), `us2_s3` (conversion
  composite, the no-post-commit-undo posture named); census notes for
  the three rows; ux-coverage gate green.

**Prompt 2.1 (planning):**

```text
You are the stage-1 PLANNING agent for chunk 2 of the CLI read-only twins dispatch ("task due-today / recurrence twins", branch feat/cli-twins-task-verbs) in the taskboard repo at /home/viktoria/src/taskboard.

1. Read AGENTS.md, the dispatch plan .artifacts/plans/2026-12-07-cli-read-only-twins-dispatch-plan.md §1-§4 (D-1..D-8 normative; §4 US-2 is this chunk's slice), and issue #807.
2. Read the seams: crates/taskboard-app/src/cli.rs TasksCmd (:2164); crates/taskboard-app/src/commands/tasks.rs (the edit/due mint — the DueSpec grammar the bare-date law rides, census line 819); the domain StateCommand enum for TaskDueToday and the recurrence commands (grep taskboard-domain for TaskDueToday and the recur variants); the GUI mint sites for due-today and the recur conversion composite (grep taskboard-ui-slint adapter/actions for the TaskDueToday and recur-convert routings) — the CLI must dispatch the identical command payload (D-4). Tests you must not break: tests/cli/cli_tasks_json.rs, tests/cli/cli_editing.rs, tests/cli/cli_undo.rs (the conversion composite rides the undo journal).
3. Run scripts/worktree-doctor.sh from /home/viktoria/src/taskboard first (nonzero exit = STOP and report), then: git worktree add -b feat/cli-twins-task-verbs ../taskboard-WT-feat-cli-twins-task-verbs origin/main.
4. Write the TDD-first plan at .artifacts/plans/<today>-cli-twin-task-verbs-plan.md settling: the exact due-today selector + idempotency posture (already-due-today = receipt, not error — or a recorded deviation), the recur-preview projection (occurrence list — reuse the domain recurrence iterator the GUI preview uses), the recur-convert composite entry (name the exact function/StateCommand the GUI seam routes; the no-post-commit-undo posture must be stated), routing (IpcOrLocal), census notes for the three rows, test catalogue with us2_s1/us2_s2/us2_s3 tokens. Resolve every open question with a recorded decision.
5. Commit as: docs(plan): chunk 2 task verb twins plan. No implementation; no push.
6. Backlog issues autonomously per AGENTS §7; list numbers.

Long-command discipline (binding, from docs/agent_dispatch.org §2): the coverage trio never runs inside a subagent — your gate is the pre-commit hooks plus `scripts/run-quality-gates.sh cargo nextest run --workspace`; any command expected over ~5 minutes runs backgrounded with short interleaved polls, committing all landed work BEFORE any wait; when the gate lock is contended and no useful work remains, never block — commit, report "gate deferred: lock held by <holder>", end the stage; every cargo invocation routes through scripts/memory-gate.sh.

Report: plan path, decisions, risks, estimated diff size.
```

**Prompt 2.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk 2 of the CLI read-only twins dispatch ("task due-today / recurrence twins", branch feat/cli-twins-task-verbs).

1. Read AGENTS.md, the dispatch plan §1-§4, and the stage-1 plan in ../taskboard-WT-feat-cli-twins-task-verbs (recreate on the branch if missing; worktree-doctor first).
2. Implement per the approved plan, TDD, standalone commits. Hard rules: AGPL SPDX headers; no sleeps in tests; no text assertions (typed matches! on commands and error kinds); the due-today twin dispatches the identical StateCommand payload the GUI mints (D-4) — the exact-command test proves it; recur-preview never mutates (pure read over shared_state().load_full()); the conversion composite goes through the same entry the GUI seam routes, undo journal included; route IpcOrLocal; land the three census-row notes (D-6/D-7).
3. Fast gate green (scripts/run-quality-gates.sh cargo nextest run --workspace; hooks on every commit); then scripts/ux-coverage.sh .artifacts/plans/2026-12-07-cli-read-only-twins-dispatch-plan.md --gate.
4. Bookkeeping: none beyond census notes.
5. No push, no PR. Never touch main.
6. Backlog issues autonomously; list numbers.

Long-command discipline (binding, from docs/agent_dispatch.org §2): the coverage trio never runs inside a subagent — your gate is the pre-commit hooks plus `scripts/run-quality-gates.sh cargo nextest run --workspace`; any command expected over ~5 minutes runs backgrounded with short interleaved polls, committing all landed work BEFORE any wait; when the gate lock is contended and no useful work remains, never block — commit, report "gate deferred: lock held by <holder>", end the stage; every cargo invocation routes through scripts/memory-gate.sh.

Report: per-gate results, deviations and why.
```

**Prompt 2.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk 2 of the CLI read-only twins dispatch (branch feat/cli-twins-task-verbs).

1. Read AGENTS.md, the dispatch plan §1-§5 (code-quality + UX completeness mandates), the stage-1 plan; review git diff origin/main...HEAD in ../taskboard-WT-feat-cli-twins-task-verbs. BEGIN by rebasing onto origin/main (AGENTS §8 rebase dance; --force-with-lease only if rewritten).
2. Functional focus (traps): (a) payload identity — the us2_s1 test must assert the exact StateCommand payload equality with the GUI mint, not just the variant; (b) recur-preview purity — any state mutation in the read path is a blocker; (c) the conversion composite must carry the same undo-journal posture as the GUI (no post-commit undo — the T-23 posture) and must not invent a new composite; (d) idempotency/refusal classes typed, never textual; (e) routing IpcOrLocal; (f) census notes dated and citing authority; (g) cli_undo.rs / cli_editing.rs tests unweakened.
3. Code-quality mandate (verbatim from dispatch plan §5): beyond functional review, evaluate (a) code quality: naming, comment discipline (comments state constraints, not narration), idiomatic use of the approved stack, no dead code or speculative generality, test quality per AGENTS §5; (b) the Single Responsibility Principle: the crate-role boundaries of AGENTS §2 are the SRP line — a boundary violation is an SRP violation; (c) a single level of abstraction per function body: a function either orchestrates named operations or works in primitive data, never mixes. Findings are fixed on the branch like any other finding.
4. UX completeness mandate: re-run scripts/ux-coverage.sh .artifacts/plans/2026-12-07-cli-read-only-twins-dispatch-plan.md --gate; walkthrough protocol over US-2 (four questions per step with evidence; six-heuristic pass over the CLI surface). BLOCKER/MAJOR fixed on branch; MINOR to backlog.
5. Re-run the fast gate; fix findings on the branch (amend/reword, no fixup duplicates).
6. Ship: push, open the PR to main with gh, report the URL; do NOT watch CI (dispatcher owns it). Never merge.
7. Backlog issues autonomously; list numbers.
8. Teardown is the dispatcher's; report the worktree path and pushed state.

Long-command discipline (binding, from docs/agent_dispatch.org §2): the coverage trio never runs inside a subagent — your gate is the pre-commit hooks plus `scripts/run-quality-gates.sh cargo nextest run --workspace`; any command expected over ~5 minutes runs backgrounded with short interleaved polls, committing all landed work BEFORE any wait; when the gate lock is contended and no useful work remains, never block — commit, report "gate deferred: lock held by <holder>", end the stage; every cargo invocation routes through scripts/memory-gate.sh.

Report: verdict, findings, fixes, PR URL, worktree path. Never merge; never touch main.
```

## Chunk 3 — habit convert twin (`feat/cli-twins-habit-convert`)

- **Covers**: §2 row habit.convert_to_series (CMD, HB-4). Normative:
  §3 D-1..D-8; §4 US-3. Non-goals: no habit statistics (#1317), no
  track-toggle twin (#1318).
- **Acceptance**: `habits convert-to-series <habit>`; the exact-command
  assertion against the GUI's HB-4 composite entry; typed refusal
  classes; census note; ux-coverage gate green.

**Prompt 3.1 (planning):**

```text
You are the stage-1 PLANNING agent for chunk 3 of the CLI read-only twins dispatch ("habit convert twin", branch feat/cli-twins-habit-convert) in the taskboard repo at /home/viktoria/src/taskboard.

1. Read AGENTS.md, the dispatch plan §1-§4 (D-1..D-8 normative; §4 US-3), and issue #807.
2. Read the seams: crates/taskboard-app/src/cli.rs HabitsCmd (:1578); commands/habits.rs; the GUI's HB-4 conversion submenu mint (grep taskboard-ui-slint for the convert-to-series routing — census line 558) and the domain command it mints; the T-23 no-post-commit-undo posture (undo.rs:250-261). Tests you must not break: tests/cli/cli_habits.rs.
3. Run scripts/worktree-doctor.sh from /home/viktoria/src/taskboard first (nonzero = STOP), then: git worktree add -b feat/cli-twins-habit-convert ../taskboard-WT-feat-cli-twins-habit-convert origin/main.
4. Write the plan at .artifacts/plans/<today>-cli-twin-habit-convert-plan.md: selector grammar, the composite entry name, refusal classes, routing, census note, test catalogue (us3_s1 token). Recorded decisions for every open question.
5. Commit as: docs(plan): chunk 3 habit convert twin plan. No implementation; no push.
6. Backlog issues autonomously; list numbers.

Long-command discipline (binding, from docs/agent_dispatch.org §2): the coverage trio never runs inside a subagent — your gate is the pre-commit hooks plus `scripts/run-quality-gates.sh cargo nextest run --workspace`; any command expected over ~5 minutes runs backgrounded with short interleaved polls, committing all landed work BEFORE any wait; when the gate lock is contended and no useful work remains, never block — commit, report "gate deferred: lock held by <holder>", end the stage; every cargo invocation routes through scripts/memory-gate.sh.

Report: plan path, decisions, risks, estimated diff size.
```

**Prompt 3.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk 3 of the CLI read-only twins dispatch ("habit convert twin", branch feat/cli-twins-habit-convert).

1. Read AGENTS.md, dispatch plan §1-§4, stage-1 plan in ../taskboard-WT-feat-cli-twins-habit-convert (recreate if missing; worktree-doctor first).
2. Implement per plan, TDD, standalone commits. Hard rules: AGPL SPDX; no sleeps; typed assertions only; dispatch the GUI's composite entry identically (D-4); route IpcOrLocal; census note (D-6).
3. Fast gate green; then scripts/ux-coverage.sh .artifacts/plans/2026-12-07-cli-read-only-twins-dispatch-plan.md --gate.
4. Bookkeeping: none beyond the census note.
5. No push, no PR. Never touch main.
6. Backlog issues autonomously; list numbers.

Long-command discipline (binding, from docs/agent_dispatch.org §2): the coverage trio never runs inside a subagent — your gate is the pre-commit hooks plus `scripts/run-quality-gates.sh cargo nextest run --workspace`; any command expected over ~5 minutes runs backgrounded with short interleaved polls, committing all landed work BEFORE any wait; when the gate lock is contended and no useful work remains, never block — commit, report "gate deferred: lock held by <holder>", end the stage; every cargo invocation routes through scripts/memory-gate.sh.

Report: per-gate results, deviations and why.
```

**Prompt 3.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk 3 of the CLI read-only twins dispatch (branch feat/cli-twins-habit-convert).

1. Read AGENTS.md, dispatch plan §1-§5 (both mandates), stage-1 plan; review git diff origin/main...HEAD in ../taskboard-WT-feat-cli-twins-habit-convert. BEGIN with the rebase onto origin/main (rebase dance; --force-with-lease only if rewritten).
2. Functional focus (traps): (a) exact-command identity with the GUI HB-4 composite (variant + payload), not a CLI-invented command; (b) the no-post-commit-undo posture preserved verbatim — no CLI-only undo affordance invented; (c) typed refusal classes match the GUI's; (d) routing IpcOrLocal; (e) cli_habits.rs tests unweakened.
3. Code-quality mandate (verbatim from dispatch plan §5): beyond functional review, evaluate (a) code quality: naming, comment discipline (comments state constraints, not narration), idiomatic use of the approved stack, no dead code or speculative generality, test quality per AGENTS §5; (b) the Single Responsibility Principle: the crate-role boundaries of AGENTS §2 are the SRP line — a boundary violation is an SRP violation; (c) a single level of abstraction per function body: a function either orchestrates named operations or works in primitive data, never mixes. Findings are fixed on the branch like any other finding.
4. UX completeness mandate: re-run scripts/ux-coverage.sh .artifacts/plans/2026-12-07-cli-read-only-twins-dispatch-plan.md --gate; walkthrough over US-3 (four questions per step; six-heuristic pass on the CLI surface). BLOCKER/MAJOR fixed; MINOR to backlog.
5. Re-run the fast gate; fix on branch.
6. Ship: push, open the PR, report the URL; do NOT watch CI. Never merge.
7. Backlog issues autonomously; list numbers.
8. Teardown is the dispatcher's; report worktree path + pushed state.

Long-command discipline (binding, from docs/agent_dispatch.org §2): the coverage trio never runs inside a subagent — your gate is the pre-commit hooks plus `scripts/run-quality-gates.sh cargo nextest run --workspace`; any command expected over ~5 minutes runs backgrounded with short interleaved polls, committing all landed work BEFORE any wait; when the gate lock is contended and no useful work remains, never block — commit, report "gate deferred: lock held by <holder>", end the stage; every cargo invocation routes through scripts/memory-gate.sh.

Report: verdict, findings, fixes, PR URL, worktree path. Never merge; never touch main.
```

## Chunk 4 — alarm/notification occurrence twins (`feat/cli-twins-alarm-verbs`)

- **Covers**: §2 rows task.reminder_snooze, alarm.dismiss,
  alarm.snooze (CMD); notification.dismiss/snooze/open (CMD);
  alarm-window presentation cells waived. Normative: §3 D-1..D-8; §4
  US-4. Non-goals: no reminder-rule CRUD (exists), no alarm-window
  display work.
- **Acceptance**: the dismiss/snooze/open siblings; exact-command
  assertions against the window/popup button mints; unknown-id typed
  refusals exit 1; census notes; ux-coverage gate green.

**Prompt 4.1 (planning):**

```text
You are the stage-1 PLANNING agent for chunk 4 of the CLI read-only twins dispatch ("alarm/notification occurrence twins", branch feat/cli-twins-alarm-verbs) in the taskboard repo at /home/viktoria/src/taskboard.

1. Read AGENTS.md, dispatch plan §1-§4 (D-1..D-8 normative; §4 US-4), issue #807.
2. Read the seams: commands/reminders.rs and commands/notifications.rs (existing verbs — establish first what already exists before minting new family enums; D-1 says extend existing enums where a family exists); the GUI alarm-window/notification-popup button mints (grep taskboard-ui-slint for the dismiss/snooze/open routings — census lines 1188-1200); the TA-2/TA-4 plan ids in the triage report §3. CAUTION: alarm/notification occurrences may be device-local ephemeral state, not AppState rows — establish where the occurrence ids live before designing the selector; if a verb has no honest CLI-reachable target (a notification living only in the GUI process's memory), propose the waiver with evidence instead of forcing a verb (Q2's boundary). Tests you must not break: tests/cli/cli_reminders.rs.
3. Run scripts/worktree-doctor.sh from /home/viktoria/src/taskboard first (nonzero = STOP), then: git worktree add -b feat/cli-twins-alarm-verbs ../taskboard-WT-feat-cli-twins-alarm-verbs origin/main.
4. Write the plan at .artifacts/plans/<today>-cli-twin-alarm-verbs-plan.md: per-verb disposition (verb / waiver with evidence), selector grammar (occurrence ids), routing, census notes, test catalogue (us4_s1 token). Recorded decisions for every open question.
5. Commit as: docs(plan): chunk 4 alarm occurrence twins plan. No implementation; no push.
6. Backlog issues autonomously; list numbers.

Long-command discipline (binding, from docs/agent_dispatch.org §2): the coverage trio never runs inside a subagent — your gate is the pre-commit hooks plus `scripts/run-quality-gates.sh cargo nextest run --workspace`; any command expected over ~5 minutes runs backgrounded with short interleaved polls, committing all landed work BEFORE any wait; when the gate lock is contended and no useful work remains, never block — commit, report "gate deferred: lock held by <holder>", end the stage; every cargo invocation routes through scripts/memory-gate.sh.

Report: plan path, decisions, risks, estimated diff size.
```

**Prompt 4.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk 4 of the CLI read-only twins dispatch ("alarm/notification occurrence twins", branch feat/cli-twins-alarm-verbs).

1. Read AGENTS.md, dispatch plan §1-§4, stage-1 plan in ../taskboard-WT-feat-cli-twins-alarm-verbs (recreate if missing; worktree-doctor first).
2. Implement per plan, TDD, standalone commits. Hard rules: AGPL SPDX; no sleeps (alarm timing tests use tokio pause/advance); typed assertions only; each verb dispatches the GUI button's command identically (D-4); unknown occurrence id = typed refusal exit 1; route IpcOrLocal; land the census notes including any evidenced waivers the stage-1 plan recorded (D-6).
3. Fast gate green; then scripts/ux-coverage.sh .artifacts/plans/2026-12-07-cli-read-only-twins-dispatch-plan.md --gate.
4. Bookkeeping: none beyond census notes.
5. No push, no PR. Never touch main.
6. Backlog issues autonomously; list numbers.

Long-command discipline (binding, from docs/agent_dispatch.org §2): the coverage trio never runs inside a subagent — your gate is the pre-commit hooks plus `scripts/run-quality-gates.sh cargo nextest run --workspace`; any command expected over ~5 minutes runs backgrounded with short interleaved polls, committing all landed work BEFORE any wait; when the gate lock is contended and no useful work remains, never block — commit, report "gate deferred: lock held by <holder>", end the stage; every cargo invocation routes through scripts/memory-gate.sh.

Report: per-gate results, deviations and why.
```

**Prompt 4.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk 4 of the CLI read-only twins dispatch (branch feat/cli-twins-alarm-verbs).

1. Read AGENTS.md, dispatch plan §1-§5 (both mandates), stage-1 plan; review git diff origin/main...HEAD in ../taskboard-WT-feat-cli-twins-alarm-verbs. BEGIN with the rebase onto origin/main.
2. Functional focus (traps): (a) exact-command identity with the GUI button mints; (b) occurrence-id selectors must be typed at the parse boundary where an id type exists (the parse_board_id precedent, exit 2), runtime-refused typed where ephemeral; (c) any waiver recorded by stage 1 must carry its evidence in the census note — a waiver without evidence is a blocker; (d) no sleeps in the alarm tests — pause/advance only; (e) cli_reminders.rs tests unweakened.
3. Code-quality mandate (verbatim from dispatch plan §5): beyond functional review, evaluate (a) code quality: naming, comment discipline (comments state constraints, not narration), idiomatic use of the approved stack, no dead code or speculative generality, test quality per AGENTS §5; (b) the Single Responsibility Principle: the crate-role boundaries of AGENTS §2 are the SRP line — a boundary violation is an SRP violation; (c) a single level of abstraction per function body: a function either orchestrates named operations or works in primitive data, never mixes. Findings are fixed on the branch like any other finding.
4. UX completeness mandate: re-run scripts/ux-coverage.sh .artifacts/plans/2026-12-07-cli-read-only-twins-dispatch-plan.md --gate; walkthrough over US-4 (four questions per step; six-heuristic pass on the CLI surface). BLOCKER/MAJOR fixed; MINOR to backlog.
5. Re-run the fast gate; fix on branch.
6. Ship: push, open the PR, report the URL; do NOT watch CI. Never merge.
7. Backlog issues autonomously; list numbers.
8. Teardown is the dispatcher's; report worktree path + pushed state.

Long-command discipline (binding, from docs/agent_dispatch.org §2): the coverage trio never runs inside a subagent — your gate is the pre-commit hooks plus `scripts/run-quality-gates.sh cargo nextest run --workspace`; any command expected over ~5 minutes runs backgrounded with short interleaved polls, committing all landed work BEFORE any wait; when the gate lock is contended and no useful work remains, never block — commit, report "gate deferred: lock held by <holder>", end the stage; every cargo invocation routes through scripts/memory-gate.sh.

Report: verdict, findings, fixes, PR URL, worktree path. Never merge; never touch main.
```

## Chunk 5 — rosters, counts, review reads, status lines (`feat/cli-twins-rosters-reviews`)

- **Covers**: §2 rows stack.count_display (READ), board.roster_display,
  connection.roster_display, settings.env_override_display (READ),
  connection.auto_list_backoff / files.publish_phase_display /
  files.adoption_state_display (READ status lines),
  review.walk_preview / ledger_display / stats_display (READ); the
  COVERED census notes (capture.quick, palette.results_display,
  task.track_toggle, settings.env_lock_captions, app.settings,
  settings.facts_display, tracking.pill_stop, task.label_toggle_menu).
  Normative: §3 D-1..D-8; §4 US-5/US-6. Non-goals: no new mutation
  verbs in this chunk.
- **Acceptance**: `stacks list` (counts), `boards roster`,
  `config connections`, `config print --overrides`, the `status`
  extension lines, `review preview|ledger|stats`; empty-table exit-0
  pins; the eight COVERED census supersession notes; journey tests
  `us5_s1_*`, `us6_s1_*`; ux-coverage gate green.

**Prompt 5.1 (planning):**

```text
You are the stage-1 PLANNING agent for chunk 5 of the CLI read-only twins dispatch ("rosters, counts, review reads", branch feat/cli-twins-rosters-reviews) in the taskboard repo at /home/viktoria/src/taskboard.

1. Read AGENTS.md, dispatch plan §1-§4 (D-1..D-8 normative; §4 US-5/US-6), issue #807.
2. Read the seams: commands/stacks.rs (264 lines — the add/rename/delete/move family; List is new), commands/boards.rs (List exists — Local-routed; Roster is a different projection: the LOCAL boards + binding, not the server list), commands/config.rs (print/path/set; Connections and print --overrides are new), commands/status.rs (the diagnostic line — where the backoff/publish-phase/adoption lines extend), commands/reflection.rs (the journal family — decide whether review reads live here or in a new home; D-1 says extend the existing family where one exists), commands/output.rs (DueContext :73, render machinery). Tests you must not break: tests/cli/cli_standalone.rs, tests/cli/cli_output.rs, tests/cli/cli_journal.rs, tests/cli/cli_lock.rs (status posture).
3. Run scripts/worktree-doctor.sh from /home/viktoria/src/taskboard first (nonzero = STOP), then: git worktree add -b feat/cli-twins-rosters-reviews ../taskboard-WT-feat-cli-twins-rosters-reviews origin/main.
4. Write the plan at .artifacts/plans/<today>-cli-twin-rosters-reviews-plan.md: per-verb projection shapes, the review-read home decision, the status-line extension contract, routing per verb (note: `stacks list`/`boards roster` read engine state → IpcOrLocal; `config connections`/`print --overrides` are file-authoritative → follow the config print Local precedent, mod.rs:2854-2860), the eight COVERED census notes, test catalogue (us5_s1/us6_s1 tokens). Recorded decisions for every open question.
5. Commit as: docs(plan): chunk 5 rosters and review reads plan. No implementation; no push.
6. Backlog issues autonomously; list numbers.

Long-command discipline (binding, from docs/agent_dispatch.org §2): the coverage trio never runs inside a subagent — your gate is the pre-commit hooks plus `scripts/run-quality-gates.sh cargo nextest run --workspace`; any command expected over ~5 minutes runs backgrounded with short interleaved polls, committing all landed work BEFORE any wait; when the gate lock is contended and no useful work remains, never block — commit, report "gate deferred: lock held by <holder>", end the stage; every cargo invocation routes through scripts/memory-gate.sh.

Report: plan path, decisions, risks, estimated diff size.
```

**Prompt 5.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk 5 of the CLI read-only twins dispatch ("rosters, counts, review reads", branch feat/cli-twins-rosters-reviews).

1. Read AGENTS.md, dispatch plan §1-§4, stage-1 plan in ../taskboard-WT-feat-cli-twins-rosters-reviews (recreate if missing; worktree-doctor first).
2. Implement per plan, TDD, standalone commits. Hard rules: AGPL SPDX; typed assertions and structural render pins only (the cli_standalone.rs:712 style); every read over shared_state().load_full() or the file-authoritative config path per the stage-1 routing decisions; empty roster/ledger = empty table exit 0; land the eight COVERED census supersession notes plus this chunk's own row notes (D-6/D-7).
3. Fast gate green; then scripts/ux-coverage.sh .artifacts/plans/2026-12-07-cli-read-only-twins-dispatch-plan.md --gate.
4. Bookkeeping: none beyond census notes.
5. No push, no PR. Never touch main.
6. Backlog issues autonomously; list numbers.

Long-command discipline (binding, from docs/agent_dispatch.org §2): the coverage trio never runs inside a subagent — your gate is the pre-commit hooks plus `scripts/run-quality-gates.sh cargo nextest run --workspace`; any command expected over ~5 minutes runs backgrounded with short interleaved polls, committing all landed work BEFORE any wait; when the gate lock is contended and no useful work remains, never block — commit, report "gate deferred: lock held by <holder>", end the stage; every cargo invocation routes through scripts/memory-gate.sh.

Report: per-gate results, deviations and why.
```

**Prompt 5.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk 5 of the CLI read-only twins dispatch (branch feat/cli-twins-rosters-reviews).

1. Read AGENTS.md, dispatch plan §1-§5 (both mandates), stage-1 plan; review git diff origin/main...HEAD in ../taskboard-WT-feat-cli-twins-rosters-reviews. BEGIN with the rebase onto origin/main.
2. Functional focus (traps): (a) `boards roster` (local boards + binding) must not have been conflated with `boards list` (the server's remote list) — two different projections, two verbs; (b) config reads stay file-authoritative Local-routed (the mod.rs:2854 print/path precedent) while engine reads ride IpcOrLocal — a misroute answers a different database's truth; (c) all eight COVERED census notes present and dated; (d) empty-table exit-0 pins exist for every new read; (e) no new mutation verb slipped into this chunk.
3. Code-quality mandate (verbatim from dispatch plan §5): beyond functional review, evaluate (a) code quality: naming, comment discipline (comments state constraints, not narration), idiomatic use of the approved stack, no dead code or speculative generality, test quality per AGENTS §5; (b) the Single Responsibility Principle: the crate-role boundaries of AGENTS §2 are the SRP line — a boundary violation is an SRP violation; (c) a single level of abstraction per function body: a function either orchestrates named operations or works in primitive data, never mixes. Findings are fixed on the branch like any other finding.
4. UX completeness mandate: re-run scripts/ux-coverage.sh .artifacts/plans/2026-12-07-cli-read-only-twins-dispatch-plan.md --gate; walkthrough over US-5 and US-6 (four questions per step; six-heuristic pass on the CLI surface). BLOCKER/MAJOR fixed; MINOR to backlog.
5. Re-run the fast gate; fix on branch.
6. Ship: push, open the PR, report the URL; do NOT watch CI. Never merge.
7. Backlog issues autonomously; list numbers.
8. Teardown is the dispatcher's; report worktree path + pushed state.

Long-command discipline (binding, from docs/agent_dispatch.org §2): the coverage trio never runs inside a subagent — your gate is the pre-commit hooks plus `scripts/run-quality-gates.sh cargo nextest run --workspace`; any command expected over ~5 minutes runs backgrounded with short interleaved polls, committing all landed work BEFORE any wait; when the gate lock is contended and no useful work remains, never block — commit, report "gate deferred: lock held by <holder>", end the stage; every cargo invocation routes through scripts/memory-gate.sh.

Report: verdict, findings, fixes, PR URL, worktree path. Never merge; never touch main.
```

## 7. Operator questions (numbered, each with a recommended default)

- **Q1 — the waiver set.** Fourteen cells are pure GUI-interaction
  state (cursor walks, palette jump, app menu/focus toggle, capture
  overlay dismiss/hint, view-entry verbs, the Review/planner Flow
  verbs, stack.resize, alarm-window presentation). The 2026-11-18
  parity ruling explicitly permits "GUI-only in special cases where a
  CLI implementation proves too onerous" (sweep §4, lines 61-69, which
  already recorded this exact class). Recommend: **waive them with
  dated census notes** (D-6/R-1) rather than build echo stubs.
- **Q2 — command twins inside a "read-only" family.** #807 is titled
  read-only twins, but the census cells it enumerates include real GUI
  write verbs (due-today, habit convert, recur convert,
  reminder/alarm/notification dismiss-snooze). Recommend: **include
  them as command twins** dispatching the identical `StateCommand`s
  (D-4) — that is what makes the CLI a full second front. Alternative:
  reads only, writes stay on a follow-up issue.
- **Q3 — COVERED cells.** Eight census cells already have serving CLI
  verbs (`capture`, `find`, `track start/stop`, `config set`'s env
  refusal, `config print`, `track stop`, label verbs). Recommend:
  **census supersession notes, no new verbs** (R-2).
- **Q4 — `tasks show` breadth.** One verb with all sections (identity,
  state, due, badges, recurrence, tracking total) vs. per-facet flags.
  Recommend: **all sections by default, no flags in chunk 1** — the
  TaskDetail parity posture; section flags can be added later without
  breaking the shape (the JSON payload is explicitly not
  version-guaranteed, output.rs:8-10).

## 8. Completion bookkeeping

- Each chunk lands its own census-row updates (D-7); #807 is closed by
  the dispatcher after the last chunk merges, with a per-cell
  disposition summary (verb / waived / covered) posted as the closing
  comment.
- **Deliberately not dispatched here**: `habit.track_toggle` CLI
  (#1318), `habit.time_display` (#1317), label-family CLI cells (T-6's
  home), `journal UndoTo/RedoTo` (#1155), `boards use` (#776), JSON
  schema versioning (existing backlog entry). Any new out-of-scope
  finding discovered mid-chunk goes to a fresh `backlog:` issue per
  AGENTS §7.
- Once all five chunks merge: the census's T-24 references get a
  supersession note pointing at this plan; the UX journey plan (§4)
  status flips to ACCEPTED-with-evidence in the closing comment.
