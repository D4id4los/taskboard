# [Plan] CLI read-only twin family (#807) — Dispatch Plan & Agent Prompts

- **Date**: 2026-12-07
- **Kind**: dispatch plan — three-stage agent prompts (planning →
  implementation → review) for the 7 chunks of the CLI read-only twin
  family: read/echo CLI twins for the census cells whose GUI half
  exists and whose CLI column is still `U` (triage finding T-24,
  backlog issue #807). No code in this commit.
- **Origin**: backlog issue #807 (the T-24 home; the ~30-cell family
  enumerated per-row in the census registers); the accepted triage
  report `.artifacts/reports/2026-11-14-ux-retrofit-triage-report.md`
  §3 MINOR table row T-24 and §5 reconciliation appendix (the S3
  mapping names the CLI cells); the round-9 sweep
  `.artifacts/reports/2026-11-18-round9-cli-parity-sweep-report.md` §1
  (the operator parity ruling — asymmetric: GUI-only is permitted where
  a CLI front is onerous; the reverse-direction `U` cells stay open on
  #807) and §4 (the pure-interaction waiver letter); the census
  `docs/ux-surface-census.org` registers (the per-row evidence of
  absence, cited per cell in §3 below). The user's scheduling decision
  is this dispatch itself (2026-12-07). **The UX journey plan
  requirement (AGENTS §7) is satisfied by Part II of this document**
  (written from `.artifacts/templates/ux-journey-plan.md`,
  `scripts/ux-coverage.sh`-parsable); it was DRAFT until the operator
  recorded the §13 rulings — accepted 2026-12-12 (see the rulings
  block below).
- **Status**: **ACCEPTED / dispatchable** (accepted 2026-12-12) —
  the operator answered §13's questions with the recommended
  defaults, which constitutes Part II's acceptance as the origin of
  record; all seven chunks are dispatchable. Chunk 7 additionally annotates #807 and the mutation-twin follow-up
  issue and is dispatched last. Deliberately **not** dispatched here:
  the mutation-shaped cells of the T-24 family (converts, occurrence
  dismiss/snooze, the walk/planner verbs, `due_today`, `track_toggle`,
  `default_preset` — §3 class M) — they need their own armed-confirm
  and receipt design and move to the new `backlog:` issue **#1842**
  (opened 2026-12-07 by this planning stage).

## Operator rulings (2026-12-12)

Recorded from the operator's comment on
[`D4id4los/taskboard#807`](https://github.com/D4id4los/taskboard/issues/807)
(2026-12-12): all seven questions answered with the recommended
defaults — which constitutes Part II's ACCEPTANCE as the origin of
record (§13's question 7). §13 below states each answer in place;
the plan text already chunks around the defaults, so nothing is
amended.

- **Q1 scope split: yes** — read/echo twins only; the
  mutation-shaped cells move to their own design round (#1842).
- **Q2 GUI-only waivers: accepted.**
- **Q3 `tasks show` grammar: the `tasks show <selector>`
  subcommand.**
- **Q4 `review`: a new top-level read group** (`review status`,
  `review stats`).
- **Q5 `timers occurrences`: both anchor kinds.**
- **Q6 `boards roster`: includes archived boards, flagged.**
- **Q7 Part II: ACCEPTED** (2026-12-12).

Permalink: https://github.com/D4id4los/taskboard/issues/807
(Operator rulings comment, 2026-12-12).

Test-root: crates/taskboard-app/tests

## 1. Chunks & ordering

| Chunk | Origin slice | Branch | Covers | UX coverage | Size |
|---|---|---|---|---|---|
| 1 | #807 TF-2/TF-4 + RC-4 display leg + BF-8 count leg + track_total task leg | `feat/cli-twin-tasks-show` | `tasks show <task>` (new selector+projection read over the published snapshot) and the `tasks list` per-stack count segment; `crates/taskboard-app/src/cli.rs`, `src/commands/tasks.rs`, `src/commands/output.rs`, `tests/cli/cli_tasks_show.rs`, `tests/cli/cli_output.rs` | US-1, US-2 (+W-1..W-4) | M |
| 2 | #807 RC-4 preview leg | `feat/cli-twin-recur-preview` | `tasks repeat --preview` (pure-read projection mode of the existing repeat verb); `src/cli.rs` (RepeatArgs), `src/commands/repeat.rs`, `src/commands/output.rs`, `tests/cli/cli_repeat.rs` | US-3 (+W-5) | S |
| 3 | #807 SC-2 facts cells | `feat/cli-twin-config-facts` | `config facts` (the secret-free SettingsFact inventory read: dotted key, value, apply badge, env-locked flag); `src/cli.rs` (ConfigCmd), `src/commands/config.rs`, `tests/cli/cli_config_facts.rs` | US-4 (+W-6) | S |
| 4 | #807 SC-2 roster cells | `feat/cli-twin-boards-roster` | `boards roster` (every live board once, channel/connection attribution — the settings roster's read twin); `src/cli.rs` (BoardsCmd), `src/commands/boards.rs`, `tests/cli/cli_boards_roster.rs` | US-5 (+W-7) | S |
| 5 | #807 TA-4 window cell | `feat/cli-twin-timer-occurrences` | `timers occurrences` (the alarm window's awaiting rows as a display-only read — reminder and standalone-alarm anchors alike); `src/cli.rs` (TimersCmd), `src/commands/timers.rs`, `tests/cli/cli_timers.rs` | US-6 (+W-8) | S/M |
| 6 | #807 RW-5 display cells | `feat/cli-twin-review-stats` | new `review` read group: `review status` (the walk-preview card's twin) + `review stats` (the 7/30-day effort-calibration aggregates); `src/cli.rs` (new `ReviewCmd`), new `src/commands/review.rs`, `tests/cli/cli_review_stats.rs` | US-7 (+W-9..W-11) | M |
| 7 | #807 bookkeeping + the waive/defer rulings | `docs/cli-twin-census-waivers` | the census conversion pass: implemented cells convert citing this dispatch's chunks; waived cells get GUI-only rulings (§3 class W); deferred cells cite the mutation-twin issue; #807 annotated; `docs/ux-surface-census.org` only | census conversion rows for R-1..R-8 (docs leg of the same journey plan) | S |

**Dependency graph**: chunks 1–6 are order-independent — each touches
disjoint command families and disjoint test files; all branch off the
then-current `origin/main` and may run concurrently (≤3 live sessions
per the resource law). Chunk 7 is gated on all of chunks 1–6 merging
(it converts the census cells their diffs make true). Default dispatch
order: 1 → 2 → 3 → 4 → 5 → 6 → 7.

**Dispatch mechanics**: one agent session per prompt, in order
(N.1 → N.2 → N.3 within a chunk); independent chunks may run
concurrently as separate sessions; never two agents share a
worktree. Every chunk works in `../taskboard-WT-<branch>` next to the
project root (AGENTS §8), branched off the then-current `main`,
no PR ever stacked. **Branch names are never reused after their PR
lands** (AGENTS §8, issue #415): a resume/second round of a chunk
works on `<branch>-v2` (or re-branches off the fetched `origin/main`),
never on the landed branch — the doctor treats any worktree whose
`HEAD` is fully contained in `origin/main` as disposable. Create
worktrees with `git worktree add -b <branch>
../taskboard-WT-<branch>` (never `git worktree add <path> main`).
Disk hygiene (AGENTS §8 worktree lifecycle): any
agent creating or recreating a worktree runs
`scripts/worktree-doctor.sh` from the main checkout first — nonzero
exit (free disk below the floor) stops the chunk; stage 3 removes the
worktree as its final handoff task.

**Shared execution model** (binding for every chunk):

**Long-command discipline** *(binding for every chunk, every stage —
added 2026-11-16 from the framework rollout; full law:
`docs/agent_dispatch.org`)*: a subagent is killed after ~600s without
observable activity, so long silent commands kill working agents.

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
6. *Resource law (concurrency cap + memory gate)*: at most **3
   concurrent work-performing agents per box**, staggered ≥3 minutes
   apart (cold pre-commit build peaks must not align); the
   **dispatcher's full §10 suite counts as ONE slot toward the ≤3
   cap** (agents + suite runs ≤ 3 total; `run-quality-gates.sh`'s
   flock still serializes suites; the memory gate still guards every
   agent build) — the suite is the heaviest single slot on the box, so
   stagger it ≥3 minutes from any agent start like any other slot. The
   strict **zero-agent free window is reserved for when
   `memory-gate.sh --status` shows pressure** (MemAvailable below the
   floor). Bench/measurement worktrees live outside the
   `taskboard-WT-*` glob. Docs-only stages count toward the cap (their
   commits trigger hook builds). Any real build (>~1 min) and the
   pre-commit hook's clippy step route through `scripts/memory-gate.sh`
   (cross-worktree flock + `MemAvailable` floor, bounded wait,
   `--status`); the full §10 suite keeps
   `scripts/run-quality-gates.sh`. *Two-mode routing*: builds and
   the hook's clippy step route gated-hold; self-capped long runs
   route `memory-gate.sh --preflight` only; never hold the gate lock
   across a multi-hour run. Gate deferral follows item 3.
   Evidence: the 2026-11-17 global OOM
   (`.artifacts/reports/2026-11-17-oom-incident-concurrency-learning-report.md`);
   full law: `docs/agent_dispatch.org` §2.

0. **Every stage, every agent**: out-of-scope findings become
   `backlog:` GitHub issues (or comments on existing ones) the moment
   they are discovered, without asking (AGENTS §7 standing
   authorization). "No push / no PR" governs git refs only — never
   issues.

1. **Stage 1 — planning agent**: creates the worktree
   `../taskboard-WT-<branch>` on a new branch off the current
   `main`, writes the TDD-first plan at
   `.artifacts/plans/<today>-<topic>-plan.md` in the house `[Plan]`
   style, resolving every open question with a recorded decision,
   commits it (`docs(plan): …`). No implementation, no push. Origin
   sections marked normative are binding; deviations need a recorded
   reason. When the chunk claims UX rows: the stage-1 plan cites this
   dispatch plan's Part II sections by ID and names the exact test
   files that will carry the W-row tokens.
2. **Stage 2 — implementation agent**: continues in that worktree
   (recreates it on the branch if missing — if the branch or the
   worktree path's PR already landed, create `<branch>-v2` instead per
   AGENTS §8; never `git worktree add <path> main`), implements per
   the approved plan — TDD, every commit standalone (rebase-merge
   hygiene), fast gate green per the long-command discipline above
   (the dispatcher owns the full suite). Because the origin cites a UX
   journey plan (Part II): implement exactly the wiring inventory rows
   this chunk claims, embed journey-step tokens in test names, and run
   `scripts/ux-coverage.sh .artifacts/plans/2026-12-07-cli-read-only-twins-dispatch-plan.md --gate`
   before reporting done — this chunk's rows must read FOUND/BOUND and
   the *other* chunks' rows stay MISSING (a MISSING row on a claimed
   row is not done; Part II §8 states the per-chunk steady state).
   Does **not** push or open a PR. Reports deviations.
3. **Stage 3 — review agent** *(protocol amended 2026-10-18; scope
   narrowed 2026-11-16 per the long-command discipline)*:
   **begins by rebasing onto `main`** — `git fetch origin --prune`,
   rebase the branch onto `origin/main` (AGENTS §8's rebase dance:
   drop already-merged duplicate commits; resolve only real
   conflicts), push `--force-with-lease` if the rebase rewrote
   history — then reviews the entire branch diff versus the
   **post-rebase** base against the chunk's acceptance criteria +
   AGENTS rules **plus the mandate below**, re-runs whatever gates
   apply (fast gate per the discipline above), implements fixes for
   every finding on the branch (amend/reword, never duplicate-subject
   fixups). **Its scope ends at PR-open**: push the branch, open the
   PR to `main` with `gh`, and report the URL — the *dispatcher* owns
   `gh pr checks --watch` (any failing check is a finding: the
   dispatcher sends it back or fixes it), the `mergeStateStatus CLEAN`
   verification (`BEHIND`/`DIRTY` ⇒ rebase, push `--force-with-lease`,
   repeat), **the teardown** — from the project root, `git -C
   /home/viktoria/src/taskboard worktree remove --force
   ../taskboard-WT-<branch>` (absolute anchor per AGENTS §8; confirm
   via `git worktree list`) — and at-merge issue closures. The handoff
   contract remains "PR open + checks green + merge state `CLEAN` +
   worktree removed" so the user's merge needs no additional rebase
   and the chunk leaves no 36–55G of build output behind. Because the
   origin cites a UX journey plan, stage 3 additionally carries the
   **UX completeness mandate**: re-run
   `scripts/ux-coverage.sh .artifacts/plans/2026-12-07-cli-read-only-twins-dispatch-plan.md --gate`
   and check this chunk's rows read FOUND (other chunks' rows stay
   MISSING — the per-chunk steady state, Part II §8); then execute the
   walkthrough protocol (docs/ux_planning.org) over this chunk's P1
   stories — the four walkthrough questions per step with evidence,
   then the six-heuristic pass over the touched CLI surface; BLOCKER/
   MAJOR findings are fixed on the branch, MINOR findings become
   backlog issues. Reports a verdict. Never merges; never touches
   `main`. (`main` is branch-protected — merges happen on GitHub by
   the user, after the required checks pass.)

**Code-quality mandate** (stage 3, every chunk): beyond functional
review, evaluate (a) code quality: naming, comment discipline
(comments state constraints, not narration), idiomatic use of the
approved stack, no dead code or speculative generality, test quality
per AGENTS §5; (b) the Single Responsibility Principle: the crate-role
boundaries of AGENTS §2 are the SRP line — a boundary violation is an
SRP violation; (c) a single level of abstraction per function body: a
function either orchestrates named operations or works in primitive
data, never mixes. Findings are fixed on the branch like any other
finding.

## 2. Current state (recorded facts, all read at 5e170d19)

**The CLI surface is one parser file plus per-family command modules.**

- The clap tree: `crates/taskboard-app/src/cli.rs:10-25` (`Cli` — the
  global `--config` and `--json` flags, `command: Option<Command>`);
  the catalogue `cli.rs:29-252` (`Connect`, `Login`, `Boards`,
  `Stacks`, `Tasks`, `Labels`, `Find` (alias `search`, cli.rs:93),
  `Capture`, `Timers`, `Breaks`, `Track`, `Habits`, `Reflection`
  (clap name `journal`, cli.rs:152), `Export`, `Logout`, `Sync`,
  `Config`, `Status`, `Unlock`, `Daemon`, `Gui`). Sub-enums:
  `BoardsCmd` cli.rs:299-486 (move/list/select/create/rename/publish/
  use/color/archive/unarchive/delete/reset/unbind/reconcile — no local
  roster/display verb), `StacksCmd` cli.rs:491-524 (add/rename/delete/
  move — no width, no count display), `TasksCmd` cli.rs:2163-2348
  (list/add/done/move/edit/delete/label/unlabel/remind/rules/repeat/
  history/undo/redo — **no `show`**), `TimersCmd` cli.rs:961-1005
  (add/list/cancel), `BreaksCmd` cli.rs:1010-1042 (add/list/remove),
  `TrackCmd` cli.rs:1434+ (start/stop/status/list/log/adjust/delete/
  restore; `track list --task` exists, cli.rs:1452-1461; `track
  status` prints the tracked-today total, cli.rs:1449-1453 doc),
  `HabitsCmd` cli.rs:1578-1815 (add/list/log/adjust/update/rm/skip/
  pause/resume/restore/history/stats — no convert verb), 
  `ReflectionCmd` cli.rs:1823-1908 (add/list/show/edit/delete),
  `ConfigCmd` cli.rs:1986-2047 (print/path/set/unset/reload — no
  facts verb), `LabelsCmd` cli.rs:2068-2110 (list/add/edit/delete/
  restore).
- Dispatch: `commands/mod.rs:2193` `dispatch_line` — the per-verb
  table over the booted session core (ADR 0011); the one-shot tier
  boots per verb via `run_core` (`mod.rs:1909`) /
  `with_core` (`commands/tasks.rs:46`); pure reads project the
  published snapshot without dispatching any engine command — the
  exemplar is `find` (`mod.rs:2252-2258`: "A pure read off the
  session's published state: exit 0 on every well-formed query, the
  empty table on no hits") and `tasks list` (`tasks.rs:178-202`:
  `list` boots, `list_on` reads `&crate::App`).
- Routing: `route_for_ipc` (`mod.rs:2849-2940`) is exhaustive — every
  `Command` variant picks `Local` / `IpcOrLocal` / `IpcOnly`; the
  entity families (Tasks/Stacks/Labels/Timers/Breaks/Track/Habits/
  Reflection/Find) ride `IpcOrLocal` (`mod.rs:2898-2938`) so the
  answer names the serving daemon's database, not a fresh boot's
  (the D-TC1 argument, `mod.rs:2907-2916`). New verbs inside an
  existing group inherit the lane; a new top-level group must pick one
  (compile-forced). The IPC relay carries the argv (`Request::Exec`,
  D2 — the daemon re-parses, `mod.rs:2932-2936`), so group-level
  additions need no wire change.
- Output contract (ADR 0009 §output,
  `commands/output.rs:1-10`): typed serde projections — never the
  domain's serde shapes — rendered as human text or, under `--json`,
  one JSON line on stdout; runtime failures print
  `{"error":{"kind":…}}` on stderr via `report_to` (always exit 1);
  `emit_to` (`mod.rs:3003-3011`) picks the lane. Payload shapes are
  internal-but-scriptable and explicitly not versioned-guaranteed;
  no projection carries a secret. Existing read payloads to imitate:
  `TaskRow`/`StackGroup`/`TaskList` (output.rs:143-195),
  `RecurRuleReceipt` (output.rs:878-895 — the canonical pattern/bound/
  next/paused projection the repeat receipt already speaks),
  `HabitRow` (output.rs:1432-1451), `TimerRow` (output.rs:800-824).
- Exit codes (the #1230/#1175 table, `tests/cli/cli_exit_codes.rs:1-9`):
  success receipt = 0, typed error = 1 (`report_to`), clap usage error
  = 2 (`cli.rs:1059` documents the convention on `ExportWhat`); a
  pure read exits 0 even on the empty state (find,
  `mod.rs:2252-2258`).
- Selector grammar (consistent everywhere): task/habit/entry =
  uuid | unique ≥8-char uuid prefix | exact title; stack/label =
  uuid | exact title; board = uuid (the `--board` flag, defaulting to
  the single live board). The ambiguous-selector idiom is
  `title - uuid` rows (`AmbiguousCandidate`, `mod.rs:126-155`).
- Test conventions: `tests/cli/*.rs` parse real argv through
  `Cli::try_parse_from` (`cli_tasks_json.rs:24-34`), seed a hermetic
  standalone db per step (`common::standalone_config` +
  `forbidden_store` + `tempdir`, `cli_tasks_json.rs:39-61`), drive
  `dispatch_line` into `Vec` sinks, and assert **structural** facts —
  JSON parsed as `serde_json::Value`, typed exit codes, never message
  or label text (AGENTS §5; the rendered-text exception is canonical
  *data forms* in a pure render fn,
  `cli_output.rs:123-171`). Exit-code rows drive the real
  `*_command` dispatchers over a tempdir toml (`cli_exit_codes.rs:30-45`).

**The state-backed producers the read twins reuse (no new engine
surface, one projection two frontends — the O-5 habit-window law).**

- Alarm-window rows: `taskboard-ui-slint/src/presentation.rs:3275`
  `alarm_window_rows(&AppState, defaults, calendar, now)` — the exact
  fold the window mounts from (`src/alarms.rs:77-96`,
  `run_alarm_pass`). The window is the display half; the rows are a
  pure function of the published state.
- Settings facts: `crates/taskboard-app/src/ui.rs:631` `settings_facts`
  → `Vec<taskboard_ui_slint::requests::SettingsFact>` (dotted key,
  secret-free value, apply badge; env facts ride the per-key captions
  fold, census Settings slice `settings.env_lock_captions`). The app
  crate already reaches UI-crate types on other read paths
  (`StatusRemediationAction`, `mod.rs:2225-2237`; `SettingsFact`).
- Board files roster: `presentation.rs:6840` `files_board_roster`
  ("every live board once per card, channel badge + per-account sort").
- Review aggregates: the estimated/actual/gap window vocabulary lives
  in `presentation.rs:3311` ("The review aggregate's window phrases
  (#214, D-8)"); the walk-preview card state derives from reflection
  cadence windows (`presentation.rs:3346-3370`).

**The census `U` cells (the authoritative per-row enumeration)** —
every cell below is read from `docs/ux-surface-census.org` registers
(Board 485/490/491, Today 495-501/644-680, Capture 753-760, Task
detail 871-905, Review 1077-1139, Settings 960-981, Alarm window
1220-1227) and mapped in the triage §5 S3 mapping (lines 169-187).

## 3. The missing-cell ledger (every `U` cell, its UI counterpart, and this dispatch's ruling class)

Classes: **R** = implement a read/echo twin in this dispatch (chunk in
parentheses); **W** = waive GUI-only-by-shape (record a census ruling
in chunk 7; the round-9 sweep §4 letter — pure interaction state, no
persisted effect a CLI front could honestly carry); **C** = convert
with a census supersession note (an existing CLI verb already carries
the capability; no code); **M** = mutation-shaped — NOT part of a
read-only dispatch; deferred to the mutation-twin backlog issue (chunk
7 cites it).

| # | Census cell (finding id) | UI counterpart (census evidence) | Class → twin | Chunk |
|---|---|---|---|---|
| 1 | task.open (TF-2) | card/row/palette activation opens the detail | R: `tasks show <task>` — the detail's state as a projection (US-1) | 1 |
| 2 | task.badges_display (TF-4; the TaskDetail GUI cell is TF-3's, not ours) | card decoration chips (importance/urgency, due banner, tracking, labels) | R: the `tasks show` badge fields (US-1) | 1 |
| 3 | task.due_phrase_display (TF-4) | due chip phrase on cards | R: `tasks show` carries duedate + due_marker; the text lane renders the canonical phrase forms (US-1) | 1 |
| 4 | task.track_total_display, task-detail leg | tracked-total row in the detail view | R: `tasks show` carries the task's tracked total seconds (US-1) | 1 |
| 5 | task.track_total_display, Today leg | tracked day summary | C: `track status` already prints the tracked-today total (`cli.rs:1449-1453`) — supersession note | 7 |
| 6 | stack.count_display (BF-8) | per-stack card-count badge | R: the `tasks list` stack header carries the live-task count in the text lane (US-2; JSON already derives it from the tasks array) | 1 |
| 7 | task.recur_display (RC-4) | card recur badge | R: `tasks show` carries the series rule (the `RecurRuleReceipt` shape, output.rs:878) (US-1) | 1 |
| 8 | task.recur_preview (RC-4) | in-editor live echo of projected occurrences | R: `tasks repeat --preview` prints the projected occurrences without mutating (US-3) | 2 |
| 9 | settings.facts_display (SC-2) | the read-only SettingsFact inventory | R: `config facts` (US-4) | 3 |
| 10 | settings.env_override_display (SC-2) | the env-locked badge per fact row | R: `config facts` rows carry the env-locked flag (US-4) | 3 |
| 11 | settings.env_lock_captions (SC-2) | the Files row's per-key env captions | R: same payload (US-4) | 3 |
| 12 | board.roster_display (SC-2) | the per-account files board roster | R: `boards roster` (US-5) | 4 |
| 13 | connection.roster_display (SC-2) | the rendered connections roster | R: `boards roster` carries the connection attribution (US-5) | 4 |
| 14 | alarm.window_display (TA-4) | the alarm window's awaiting-occurrence rows | R: `timers occurrences` — display-only read of `alarm_window_rows` (US-6) | 5 |
| 15 | review.ledger_display (RW-5) | the 30-day per-task effort ledger | R: `review stats` (US-7) | 6 |
| 16 | review.stats_display (RW-5) | the 7/30-day estimated/actual/gap phrases | R: `review stats` (US-7) | 6 |
| 17 | review.walk_preview (RW-5) | today's review due/done card | R: `review status` (US-7) | 6 |
| 18 | palette.results_display (CF-2) | the palette's ranked results | C: `find`/`search` is the twin (census itself records "`find` output is the CLI slice's row") — supersession note | 7 |
| 19 | capture.quick (CF-3) | Ctrl+K interactive overlay open | C: `capture <title>` is the commit twin (census records it on capture.commit); the *interactive-open* half waives (W, ruling R-1) | 7 |
| 20 | task.track_entries_open | the detail's track-entries overlay | C: `track list --task` (`cli.rs:1452-1461`) carries the data twin; the *open* half waives (W) | 7 |
| 21 | capture.dismiss (CF-1) | overlay Escape/dismiss | W | 7 |
| 22 | capture.hint_display (CF-1) | the overlay hint line | W | 7 |
| 23 | app.menu (CF-3) | the global/two-tier menu | W | 7 |
| 24 | app.focus_toggle (CF-3) | the focus overlay toggle | W | 7 |
| 25 | palette.jump (CF-2) | palette activation jumps a view | W | 7 |
| 26 | nav.item_walk (CF-2) | next/prev item walk (ITEM_WALK contexts) | W | 7 |
| 27 | task.back | the detail's back affordance | W | 7 |
| 28 | stack.resize (BF-8) | column divider drag (view-local width) | W | 7 |
| 29 | notification.open (TA-4) | notification opens the subject | W | 7 |
| 30 | board.default_preset (BF-8) | the empty-board preset CTA (mints DEFAULT_KANBAN stacks) | M | — |
| 31 | habit.convert_to_series (HB-4) | armed convert (a no-post-commit-undo composite) | M | — |
| 32 | task.recur_convert_to_habit (RC-3) | armed convert (composite) | M | — |
| 33 | task.due_today (TF-1's CLI cell, enumerated inside T-24's evidence) | the Today re-commit verb | M | — |
| 34 | task.track_toggle | the card play/pause smart toggle | M (both halves exist as `track start`/`track stop`; the *toggle idiom* is a new mutation verb) | — |
| 35 | alarm.dismiss / alarm.snooze (TA-2) | the window's occurrence buttons (engine `DismissReminder` exists, `messages.rs:302`) | M | — |
| 36 | notification.dismiss / notification.snooze (TA-4) | the notification surface's buttons | M | — |
| 37 | review.open / plan.open (RW-4) | open the walk/planner overlays | M | — |
| 38 | RW-2 walk verbs (walk_cursor/walk_back/walk_advance/inbox_file/inbox_keep/file_target/file_commit/carry_tomorrow/carry_pick/carry_leave/finish) | the walk overlay's step verbs | M | — |
| 39 | RW-2 planner verbs (begin_place/commit_place/box_earlier/box_later/box_remove) | the planner overlay's verbs | M | — |

Sum: 17 cells implemented or converted with code (rows 1–17, chunks
1–6), 4 cells converted by supersession note only (rows 5, 18–20,
chunk 7), 12 cells waived GUI-only (rows 19's open half, 21–29,
chunk 7), 16+ cells deferred as the mutation family (rows 30–39, the
follow-up issue).

**Goldens**: none. Every chunk is CLI-only (parser + command modules +
tests); `crates/taskboard-ui-slint/tests/goldens/` is untouched — a
golden diff in any chunk's PR is a review finding by definition.

## 4. Conventions the chunks bind to (decided here so chunks never re-derive them)

1. **Command grammar** follows the existing entity-group law: a read
   twin is a subcommand of the entity family that owns the data
   (`tasks show`, `boards roster`, `config facts`, `timers
   occurrences`, `tasks repeat --preview`) — never a new top-level
   verb where a family exists. The one new top-level group is
   `review` (chunk 6): no existing family owns the review aggregates
   (`journal`/Reflection records entries, it does not aggregate), and
   a matrix row of one cell defeats the surface-scoped grammar (the
   census chunk-2 D-10 letter, applied in reverse).
2. **Pure reads dispatch nothing**: a twin reads the published
   snapshot (the `find`/`tasks list_on` shape) and never sends a
   `StateCommand` — the command-contract delta (Part II §7) is
   clap-side only, so the IPC wire needs no new variants
   (`Request::Exec` relays the argv, `mod.rs:2932-2936`).
3. **Output**: typed projection structs live in
   `commands/output.rs` (or the family module), serde-derived, never
   the domain's serde shapes; `render_text_*` functions render the
   human lane with the canonical domain text forms; `emit_to` picks
   the lane. Under `--json` the payload is exactly one line.
4. **Exit codes**: 0 on the receipt including every typed empty state
   (no "0% of nothing" posture — the `habits stats` empty precedent,
   output.rs:1516-1534); 1 on a typed refusal (unknown/ambiguous
   selector via the `AmbiguousCandidate` idiom); 2 on clap usage
   errors (flag conflicts are clap's, never runtime string compares —
   the `FindType` ValueEnum precedent, cli.rs:254-267).
5. **Routing**: group-level additions inherit the group's
   `IpcOrLocal` lane (compile-checked); `ReviewCmd` joins the
   `IpcOrLocal` arm in `route_for_ipc` with the D-TC1 comment so a
   daemon's database answers.
6. **Secret-free**: no projection carries a credential or secret
   (output.rs:10) — `config facts` reuses the secret-free facts
   producer verbatim (ui.rs:631).
7. **Tests** embed their journey-step tokens (`US-1/S1` →
   `us1_s1_…`), parse through the real clap surface, run hermetic
   standalone sessions, assert structural facts and typed exit codes,
   and never sleep for state. Clock discipline: any assertion whose
   oracle is due-marker/occurrence timing anchors its fixture
   relative to a captured `now` (the `DueContext::compute` render
   instant, output.rs:107-120) — never free-sleeps, never pins
   today's date.
8. **No weakening**: the existing suites that must stay green are
   `tests/cli/cli_tasks_json.rs`, `tests/cli/cli_output.rs`,
   `tests/cli/cli_exit_codes.rs`, `tests/cli/cli_repeat.rs`,
   `tests/cli/cli_timers.rs`, `tests/cli/cli_ipc.rs` (the relay rows),
   `tests/cli/cli_standalone.rs`, and the `cli.rs` unit tests
   (cli.rs:563-830, 1322-1431).

## 5. Chunk 1 — `tasks show` + list counts (`feat/cli-twin-tasks-show`)

- **Covers**: ledger rows 1–4, 6–7 (US-1, US-2; W-1..W-4). New
  `TasksCmd::Show { task: String }` (`cli.rs`, after `List`),
  `tasks::show`/`show_on` (`commands/tasks.rs` — `show_on` is the
  pure `&crate::App` seam), the `TaskShowView` projection
  (`commands/output.rs`: identity, title, done, order, stack id/title,
  labels, due date + due_marker, scheduled, effort, importance,
  urgency, description, the series rule in the `RecurRuleReceipt`
  shape (`None` when not repeating), reminder-muted flag, tracked
  total seconds), `render_text_show`, and the per-stack count segment
  in `render_text_list` (`== title == (N)` with N the live-task
  count). Non-goals: no tombstone leg (an unknown/tombstoned selector
  is the typed refusal), no edits, no new engine command, no JSON
  schema change to `TaskRow`/`StackGroup` (the count rides the text
  lane only; the JSON derives it from the tasks array).
- **Acceptance**: `us1_s1`..`us1_s4` and `us2_s1`..`us2_s2` tests in
  `tests/cli/cli_tasks_show.rs` + the count render row in
  `tests/cli/cli_output.rs` (the `render_text_list_carries_the_field_segments`
  shape, cli_output.rs:123) all green; the full fast gate green;
  `tasks show --json` is one line whose fields are typed (labels
  array, canonical importance/urgency names, `due_marker` kebab or
  null, rule object or null); ambiguous selector exit 1 with the
  `title - uuid` candidates in the structural detail; exit-code rows
  added to the #1230 table in `cli_exit_codes.rs`; Part II W-1..W-4
  read FOUND under `scripts/ux-coverage.sh --gate` (other chunks' rows
  MISSING — the stated steady state).

**Prompt 1.1 (planning):**

```text
You are the stage-1 PLANNING agent for chunk 1 of the CLI read-only twins dispatch ("tasks show + list counts", branch feat/cli-twin-tasks-show) in the taskboard repo at /home/viktoria/src/taskboard.

Precondition: the operator has accepted the dispatch plan Part II (its Status line reads ACCEPTED or the §13 answers are recorded in the plan). If not, STOP and report instead of planning.

LONG-COMMAND DISCIPLINE (binding, restated verbatim — docs/agent_dispatch.org §5): a subagent is killed after ~600s without observable activity, so long silent commands kill working agents. (1) The coverage trio never runs inside a subagent — your gate is the pre-commit hooks (automatic) plus `scripts/run-quality-gates.sh cargo nextest run --workspace` (~4-6 min; background + poll with useful work between polls); CI's Code Coverage check is the coverage oracle, nobody repeats the trio locally. (2) Stage 3's scope ends at PR-open; the dispatcher owns the CI watch, teardown, and at-merge closures. (3) Any command expected to exceed ~5 minutes runs backgrounded with short interleaved polls and useful work between polls — commit all landed work BEFORE any wait; when the gate lock is contended and no useful work remains, never block — commit, report "gate deferred: lock held by <holder>", end the stage. (4) At most 3 concurrent work-performing agents per box; any real build routes through `scripts/memory-gate.sh`, never bare cargo. (5) Out-of-scope findings become `backlog:` GitHub issues the moment they are discovered (AGENTS §7 standing authorization); report the numbers.

1. Read AGENTS.md, then the dispatch plan .artifacts/plans/2026-12-07-cli-read-only-twins-dispatch-plan.md (normative: §2 current state, §4 conventions items 1-8, §5 chunk 1, Part II US-1/US-2 + W-1..W-4) and #807's T-24 cell list (the census rows cited in §3 rows 1-7).
2. Read the seams you extend: crates/taskboard-app/src/cli.rs (TasksCmd at :2163, TaskEditFlags group law at :2055-2064, the Find alias law at :89-93), src/commands/tasks.rs (list/list_on :178-202, resolve_task_exact_any :754, render_text_list :768, with_core :46), src/commands/output.rs (TaskRow :143, DueContext :102, RecurRuleReceipt :878), and the tests you must not break: tests/cli/cli_tasks_json.rs, tests/cli/cli_output.rs, tests/cli/cli_exit_codes.rs, tests/cli/cli_undo.rs.
3. Run scripts/worktree-doctor.sh from /home/viktoria/src/taskboard first (nonzero exit = a resource floor is breached: STOP and report), then create the worktree: git worktree add -b feat/cli-twin-tasks-show ../taskboard-WT-feat-cli-twin-tasks-show origin/main (never without -b, never on main — AGENTS §8 active-worktree safety).
4. Write a detailed TDD-first plan at .artifacts/plans/<today>-cli-twin-tasks-show-plan.md settling: the exact TaskShowView field list and serde names (cite output.rs precedents per field); the render_text_show line grammar (canonical domain text forms only); the description-field source on Task; the tracked-total fold (which entries count: the task's entries over which window — cite the detail view's rule and `track status`'s day_start window law); the ambiguous/unknown selector refusals (reuse resolve_task_exact_any's classes); the exit-code table rows; the full test catalogue named us1_s1..us2_s2 with one behavior each and their fixture-anchoring clock discipline. Resolve every open question with a recorded decision; deviations from the dispatch plan need a recorded reason.
5. Commit it as: docs(plan): the tasks-show chunk plan. Do not implement; do not push.
6. Backlog issues: open/comment on `backlog:` GitHub issues autonomously for any out-of-scope finding (AGENTS §7 standing authorization) — "no push" never means "no issues"; list the issue numbers in your report.

Report: plan path, decisions, risks, estimated diff size.
```

**Prompt 1.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk 1 of the CLI read-only twins dispatch ("tasks show + list counts").

LONG-COMMAND DISCIPLINE (binding, restated verbatim — docs/agent_dispatch.org §5): a subagent is killed after ~600s without observable activity, so long silent commands kill working agents. (1) The coverage trio never runs inside a subagent — your gate is the pre-commit hooks (automatic) plus `scripts/run-quality-gates.sh cargo nextest run --workspace` (~4-6 min; background + poll with useful work between polls); CI's Code Coverage check is the coverage oracle, nobody repeats the trio locally. (2) Stage 3's scope ends at PR-open; the dispatcher owns the CI watch, teardown, and at-merge closures. (3) Any command expected to exceed ~5 minutes runs backgrounded with short interleaved polls and useful work between polls — commit all landed work BEFORE any wait; when the gate lock is contended and no useful work remains, never block — commit, report "gate deferred: lock held by <holder>", end the stage. (4) At most 3 concurrent work-performing agents per box; any real build routes through `scripts/memory-gate.sh`, never bare cargo. (5) Out-of-scope findings become `backlog:` GitHub issues the moment they are discovered (AGENTS §7 standing authorization); report the numbers.

1. Read AGENTS.md, the dispatch plan .artifacts/plans/2026-12-07-cli-read-only-twins-dispatch-plan.md §2/§4/§5 + Part II US-1/US-2/W-1..W-4, and the stage-1 plan (.artifacts/plans/*cli-twin-tasks-show*-plan.md) in the worktree ../taskboard-WT-feat-cli-twin-tasks-show (branch feat/cli-twin-tasks-show). Recreate the worktree on that branch if missing (git worktree add -b feat/cli-twin-tasks-show ../taskboard-WT-feat-cli-twin-tasks-show origin/main; if the branch or its PR already landed, use feat/cli-twin-tasks-show-v2 per AGENTS §8).
2. Implement exactly per the approved plan, TDD, every commit standalone (rebase-merge hygiene). Hard rules: SPDX `// SPDX-License-Identifier: AGPL-3.0-only` on every new .rs file; no new StateCommand (pure reads dispatch nothing); typed projections in commands/output.rs, never domain serde shapes; `--json` is exactly one stdout line; no sleeps in tests; anchor clock-dependent fixtures relative to a captured now; no text assertions (the rendered-text exception: canonical data forms in render fns, cli_output.rs:123 shape); the ambiguous-selector refusal carries the title - uuid structural detail.
3. Run the fast gate and make it green: scripts/run-quality-gates.sh cargo nextest run --workspace (background + poll per the discipline; the pre-commit hooks run on every commit regardless). Then run scripts/ux-coverage.sh .artifacts/plans/2026-12-07-cli-read-only-twins-dispatch-plan.md --gate: W-1..W-4 and US-1/US-2 rows must read FOUND/BOUND; rows belonging to chunks 2-7 stay MISSING — that is the stated per-chunk steady state, not a failure.
4. Bookkeeping: do NOT touch docs/ux-surface-census.org (chunk 7 lands the census conversions); do NOT close or annotate #807 (chunk 7 owns it).
5. No push, no PR — shipping is stage 3's last task. Never push to or merge main.
6. Backlog issues: open/comment on `backlog:` GitHub issues autonomously for any out-of-scope finding (AGENTS §7 standing authorization); list the issue numbers in your report.

Report: per-gate results, the ux-coverage verdict lines for your rows, any deviation from the plan and why.
```

**Prompt 1.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk 1 of the CLI read-only twins dispatch (branch feat/cli-twin-tasks-show).

LONG-COMMAND DISCIPLINE (binding, restated verbatim — docs/agent_dispatch.org §5): a subagent is killed after ~600s without observable activity, so long silent commands kill working agents. (1) The coverage trio never runs inside a subagent — your gate is the pre-commit hooks (automatic) plus `scripts/run-quality-gates.sh cargo nextest run --workspace` (~4-6 min; background + poll); CI's Code Coverage check is the coverage oracle, nobody repeats the trio locally. (2) Your scope ENDS at PR-open: rebase, review, fix, push, open the PR, report — the dispatcher owns `gh pr checks --watch`, the mergeStateStatus CLEAN verification, teardown, and at-merge closures. (3) Any command expected to exceed ~5 minutes runs backgrounded with polls and useful work between polls — commit all landed work BEFORE any wait; when the gate lock is contended and no useful work remains, never block — commit, report "gate deferred: lock held by <holder>", end the stage. (4) At most 3 concurrent work-performing agents per box; any real build routes through `scripts/memory-gate.sh`, never bare cargo. (5) Out-of-scope findings become `backlog:` GitHub issues the moment they are discovered (AGENTS §7); report the numbers.

1. Read AGENTS.md, the dispatch plan §2/§4/§5 + Part II US-1/US-2/W-1..W-4, and the stage-1 plan; then git fetch origin --prune and rebase feat/cli-twin-tasks-show onto origin/main (the AGENTS §8 rebase dance: drop already-merged duplicates, resolve only real conflicts; push --force-with-lease if history rewrote); then review the full post-rebase branch diff (git diff origin/main...HEAD) in ../taskboard-WT-feat-cli-twin-tasks-show.
2. Functional focus — this chunk's specific traps: (a) show_on must read the published snapshot and dispatch NOTHING — a StateCommand send anywhere in the read path is a finding; (b) the JSON projection must never leak domain serde shapes and must stay one line; (c) the due_marker/tracked-total clock oracles: verify the tests anchor fixtures relative to a captured now (clock-seam law, docs/testing_strategy.org §6.1) — a test asserting today's date is a finding; (d) the ambiguous/unknown selector refusals keep the AmbiguousCandidate `title - uuid` idiom and exit 1; (e) no text assertions beyond canonical data forms in render fns; (f) tasks list's JSON shape is byte-stable (the count is text-lane only); (g) the tests that must not have been weakened: cli_tasks_json.rs, cli_output.rs, cli_exit_codes.rs, cli_undo.rs.
3. Code-quality mandate: beyond functional review, evaluate (a) code quality: naming, comment discipline (comments state constraints, not narration), idiomatic use of the approved stack, no dead code or speculative generality, test quality per AGENTS §5; (b) the Single Responsibility Principle: the crate-role boundaries of AGENTS §2 are the SRP line — a boundary violation is an SRP violation; (c) a single level of abstraction per function body: a function either orchestrates named operations or works in primitive data, never mixes. Findings are fixed on the branch like any other finding.
4. Re-run the fast gate yourself (scripts/run-quality-gates.sh cargo nextest run --workspace, per the discipline); any failure is a finding. Re-run scripts/ux-coverage.sh .artifacts/plans/2026-12-07-cli-read-only-twins-dispatch-plan.md --gate and check W-1..W-4 + US-1/US-2 read FOUND/BOUND.
5. Fix every issue directly on the branch (amend/reword — no duplicate-subject fixups).
6. Ship: push the branch, open the PR to main with gh, then STOP — report the PR URL. (The dispatcher watches checks, verifies mergeStateStatus CLEAN, tears down the worktree, and closes at-merge issues.) main is protected: never merge; never touch main.
7. Backlog issues: open/comment on `backlog:` GitHub issues autonomously for any out-of-scope finding (AGENTS §7); list the issue numbers in your report.
8. Do NOT remove the worktree yourself unless you opened the PR AND the dispatcher has confirmed checks green — teardown is the dispatcher's task per the 2026-11-16 scope split.

Report: verdict, findings (functional + mandate), what you fixed, PR URL, the ux-coverage verdict for your rows. Never merge; never touch main.
```

## 6. Chunk 2 — recur preview (`feat/cli-twin-recur-preview`)

- **Covers**: ledger row 8 (US-3; W-5). A `--preview` flag on
  `RepeatArgs` (`cli.rs:903-933`), conflicting with every mutation
  mode and bound flag (`daily`/`weekly`/`monthly`/`off`/`pause`/
  `resume`/`every_weeks`/`until`/`count` — clap-enforced, exit 2),
  routing to a pure read that projects the rule's upcoming occurrences
  (the domain's next-occurrence law; the payload is the
  `RecurRuleReceipt` shape plus a bounded occurrence list) without
  dispatching anything. Non-goals: no new subcommand, no mutation, no
  preview of a rule-less task (the typed refusal class names the
  series' absence).
- **Acceptance**: `us3_s1`..`us3_s3` in `tests/cli/cli_repeat.rs`
  green (preview lists the projected occurrences; rule-less target is
  the typed refusal exit 1; `--preview --daily` is a clap usage error
  exit 2 and the state is untouched in all legs); the existing
  cli_repeat.rs suite unweakened; W-5 reads FOUND.

**Prompt 2.1 (planning):**

```text
You are the stage-1 PLANNING agent for chunk 2 of the CLI read-only twins dispatch ("recur preview", branch feat/cli-twin-recur-preview) in the taskboard repo at /home/viktoria/src/taskboard.

Precondition: the operator has accepted the dispatch plan Part II (Status ACCEPTED or the §13 answers recorded). If not, STOP and report.

LONG-COMMAND DISCIPLINE (binding, restated verbatim — docs/agent_dispatch.org §5): a subagent is killed after ~600s without observable activity. (1) The coverage trio never runs inside a subagent — your gate is the pre-commit hooks plus `scripts/run-quality-gates.sh cargo nextest run --workspace`; CI's Code Coverage check is the oracle. (2) Stage 3's scope ends at PR-open. (3) Commands expected to exceed ~5 minutes run backgrounded with polls; commit all landed work BEFORE any wait; on a contended gate lock with no useful work left, commit and report "gate deferred: lock held by <holder>". (4) At most 3 concurrent work-performing agents; every real build routes through `scripts/memory-gate.sh`. (5) Out-of-scope findings become `backlog:` issues immediately (AGENTS §7); report the numbers.

1. Read AGENTS.md, the dispatch plan .artifacts/plans/2026-12-07-cli-read-only-twins-dispatch-plan.md (normative: §2, §4, §6, Part II US-3 + W-5) and the census RC-4 rows (docs/ux-surface-census.org :839, :890).
2. Read the seams: src/cli.rs (RepeatArgs :902-933, RepeatModeFlags :848-901, the arg-group conflict law on TaskEditFlags :2116-2118), src/commands/repeat.rs (the collapse + receipt shape), src/commands/output.rs (RecurRuleReceipt :878-895 — the canonical projection to extend or mirror), the domain recurrence fold (taskboard-domain's next-occurrence law), and tests/cli/cli_repeat.rs (the suite you must not break, :1-50 for the harness shape).
3. Run scripts/worktree-doctor.sh from /home/viktoria/src/taskboard (nonzero exit: STOP and report), then: git worktree add -b feat/cli-twin-recur-preview ../taskboard-WT-feat-cli-twin-recur-preview origin/main.
4. Write the TDD-first plan at .artifacts/plans/<today>-cli-twin-recur-preview-plan.md settling: the exact clap conflicts for --preview; the occurrence-count bound for the preview list (a fixed bounded window or a --count-overrides? decide with a recorded reason — the bound must be deterministic, never wall-clock-open); the projection type (extend RecurRuleReceipt vs a PreviewView — one decision, recorded); the rule-less refusal class (matches!-able, reusing repeat.rs's existing unknown-rule class if one exists); the paused-series preview semantics (a paused series previews honestly naming the pause, citing RecurRuleReceipt.paused_until); the test catalogue us3_s1..us3_s3 with anchored fixtures. Deviations from the dispatch plan need a recorded reason.
5. Commit: docs(plan): the recur-preview chunk plan. No implementation; no push.
6. Backlog issues per the standing authorization; list the numbers.

Report: plan path, decisions, risks, estimated diff size.
```

**Prompt 2.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk 2 of the CLI read-only twins dispatch ("recur preview").

LONG-COMMAND DISCIPLINE (binding, restated verbatim — docs/agent_dispatch.org §5): a subagent is killed after ~600s without observable activity. (1) The coverage trio never runs inside a subagent — your gate is the pre-commit hooks plus `scripts/run-quality-gates.sh cargo nextest run --workspace`; CI's Code Coverage check is the oracle. (2) Stage 3's scope ends at PR-open. (3) Long commands backgrounded with polls; commit before any wait; on a contended lock, commit and report "gate deferred: lock held by <holder>". (4) At most 3 concurrent agents; every real build routes through `scripts/memory-gate.sh`. (5) Out-of-scope findings become `backlog:` issues immediately; report the numbers.

1. Read AGENTS.md, the dispatch plan §2/§4/§6 + Part II US-3/W-5, and the stage-1 plan in ../taskboard-WT-feat-cli-twin-recur-preview (branch feat/cli-twin-recur-preview; recreate if missing; -v2 per AGENTS §8 if landed).
2. Implement per the approved plan, TDD, standalone commits. Hard rules: AGPL-3.0-only SPDX headers; --preview dispatches nothing (pure read over the published snapshot); the flag conflicts are clap's (exit 2), never runtime compares; no sleeps; anchored fixtures; no text assertions beyond canonical data forms; the projection is an app-owned serde view.
3. Run the fast gate green (scripts/run-quality-gates.sh cargo nextest run --workspace, background + poll). Then scripts/ux-coverage.sh .artifacts/plans/2026-12-07-cli-read-only-twins-dispatch-plan.md --gate: W-5 + US-3 rows FOUND/BOUND; other chunks' rows stay MISSING (the stated steady state).
4. Bookkeeping: do NOT touch the census; do NOT annotate #807 (chunk 7 owns both).
5. No push, no PR. Never push to or merge main.
6. Backlog issues per the standing authorization; list the numbers.

Report: per-gate results, the ux-coverage verdict for your rows, deviations.
```

**Prompt 2.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk 2 of the CLI read-only twins dispatch (branch feat/cli-twin-recur-preview).

LONG-COMMAND DISCIPLINE (binding, restated verbatim — docs/agent_dispatch.org §5): a subagent is killed after ~600s without observable activity. (1) The coverage trio never runs inside a subagent — your gate is the pre-commit hooks plus `scripts/run-quality-gates.sh cargo nextest run --workspace`; CI's Code Coverage check is the oracle. (2) Your scope ENDS at PR-open: rebase, review, fix, push, open the PR, report. (3) Long commands backgrounded with polls; commit before any wait; on a contended lock, commit and report "gate deferred: lock held by <holder>". (4) At most 3 concurrent agents; every real build routes through `scripts/memory-gate.sh`. (5) Out-of-scope findings become `backlog:` issues immediately; report the numbers.

1. Read AGENTS.md, the dispatch plan §2/§4/§6 + Part II US-3/W-5, the stage-1 plan; git fetch origin --prune; rebase onto origin/main (the §8 rebase dance; --force-with-lease if rewritten); review the full post-rebase diff (git diff origin/main...HEAD) in ../taskboard-WT-feat-cli-twin-recur-preview.
2. Functional focus — this chunk's traps: (a) the preview must be a pure read — assert the tests prove the state is byte-identical across a preview (no journal growth, second read equals first); (b) the occurrence bound must be deterministic (a fixed count from the rule, never wall-clock-open) and the paused-series leg honest (paused_until rides the projection); (c) `--preview` conflicts are clap-enforced (exit 2) — a runtime string check is a finding; (d) the rule-less refusal is the typed class, exit 1; (e) cli_repeat.rs's existing suite unweakened (the receipt/mutation rows).
3. Code-quality mandate: beyond functional review, evaluate (a) code quality: naming, comment discipline (comments state constraints, not narration), idiomatic use of the approved stack, no dead code or speculative generality, test quality per AGENTS §5; (b) the Single Responsibility Principle: the crate-role boundaries of AGENTS §2 are the SRP line — a boundary violation is an SRP violation; (c) a single level of abstraction per function body: a function either orchestrates named operations or works in primitive data, never mixes. Findings are fixed on the branch like any other finding.
4. Re-run the fast gate yourself; any failure is a finding. Re-run scripts/ux-coverage.sh .artifacts/plans/2026-12-07-cli-read-only-twins-dispatch-plan.md --gate; W-5 + US-3 must read FOUND/BOUND.
5. Fix every issue on the branch (amend/reword — no duplicate-subject fixups).
6. Ship: push, open the PR to main with gh, report the URL — then STOP (the dispatcher owns the checks watch, CLEAN verification, teardown, at-merge closures). Never merge; never touch main.
7. Backlog issues per the standing authorization; list the numbers.
8. Do NOT remove the worktree unless the dispatcher confirmed checks green — teardown is the dispatcher's task.

Report: verdict, findings, fixes, PR URL, ux-coverage verdict for your rows.
```

## 7. Chunk 3 — config facts (`feat/cli-twin-config-facts`)

- **Covers**: ledger rows 9–11 (US-4; W-6). `ConfigCmd::Facts`
  (cli.rs:1986 family): the secret-free facts inventory as a pure
  read — reuse the `settings_facts` producer (ui.rs:631) verbatim (one
  behavior, one implementation), extend the row projection with the
  per-key env-locked flag (the env facts fold the captions evidence
  cites), render text rows + one JSON line. Posture follows
  `config print` (`cli.rs:1987-1992`, route `Local`,
  `mod.rs:2854-2860`): file-authoritative diagnostic, validity
  travels in the payload, exit 0 either way. Non-goals: no write, no
  env overrides of its own, no new facts sources.
- **Acceptance**: `us4_s1`..`us4_s3` in `tests/cli/cli_config_facts.rs`
  green (rows carry key/value/apply-badge/env-flag typed fields; an
  env-overridden key row carries the env flag structurally; `--json`
  one line; exit 0 on the invalid-config leg with the validity field
  set); `config print`/`config path` rows in cli_ipc.rs/cli_exit_codes.rs
  unweakened; W-6 FOUND.

**Prompt 3.1 (planning):**

```text
You are the stage-1 PLANNING agent for chunk 3 of the CLI read-only twins dispatch ("config facts", branch feat/cli-twin-config-facts) in the taskboard repo at /home/viktoria/src/taskboard.

Precondition: the operator has accepted the dispatch plan Part II (Status ACCEPTED or §13 answers recorded). If not, STOP and report.

LONG-COMMAND DISCIPLINE (binding, restated verbatim — docs/agent_dispatch.org §5): a subagent is killed after ~600s without observable activity. (1) The coverage trio never runs inside a subagent — your gate is the pre-commit hooks plus `scripts/run-quality-gates.sh cargo nextest run --workspace`; CI's Code Coverage check is the oracle. (2) Stage 3's scope ends at PR-open. (3) Long commands backgrounded with polls; commit before any wait; on a contended lock, commit and report "gate deferred: lock held by <holder>". (4) At most 3 concurrent agents; every real build routes through `scripts/memory-gate.sh`. (5) Out-of-scope findings become `backlog:` issues immediately (AGENTS §7); report the numbers.

1. Read AGENTS.md, the dispatch plan .artifacts/plans/2026-12-07-cli-read-only-twins-dispatch-plan.md (normative: §2, §4, §7, Part II US-4 + W-6) and the census SC-2 rows (docs/ux-surface-census.org :966, :980-981).
2. Read the seams: src/cli.rs (ConfigCmd :1986-2047), src/commands/config.rs (the print/path arms and their ConfigView/ConfigPathView payloads), src/ui.rs (settings_facts :631 and the SettingsFact struct source in taskboard-ui-slint/src/requests.rs), src/commands/mod.rs (the config routing comments :2854-2860), tests/cli/cli_exit_codes.rs and tests/cli/cli_ipc.rs (the config rows you must not break).
3. Run scripts/worktree-doctor.sh from /home/viktoria/src/taskboard (nonzero: STOP), then: git worktree add -b feat/cli-twin-config-facts ../taskboard-WT-feat-cli-twin-config-facts origin/main.
4. Write the TDD-first plan at .artifacts/plans/<today>-cli-twin-config-facts-plan.md settling: the projection type (a CLI-owned ConfigFactView mirroring SettingsFact + the env flag — never re-export the UI type on the wire, the app-owns-the-views law); the env-locked source (which fold produces the per-key facts — cite it); the routing lane (Local, the config print precedent, with the recorded reason); the invalid-config posture (validity in payload, exit 0); the secret-free proof in the plan (a test asserting no credential material appears in the payload structurally — e.g. the known-key set, never redaction string matching); the test catalogue us4_s1..us4_s3. Deviations need recorded reasons.
5. Commit: docs(plan): the config-facts chunk plan. No implementation; no push.
6. Backlog issues per the standing authorization; list the numbers.

Report: plan path, decisions, risks, estimated diff size.
```

**Prompt 3.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk 3 of the CLI read-only twins dispatch ("config facts").

LONG-COMMAND DISCIPLINE (binding, restated verbatim — docs/agent_dispatch.org §5): a subagent is killed after ~600s without observable activity. (1) The coverage trio never runs inside a subagent — your gate is the pre-commit hooks plus `scripts/run-quality-gates.sh cargo nextest run --workspace`; CI's Code Coverage check is the oracle. (2) Stage 3's scope ends at PR-open. (3) Long commands backgrounded with polls; commit before any wait; on a contended lock, commit and report "gate deferred: lock held by <holder>". (4) At most 3 concurrent agents; every real build routes through `scripts/memory-gate.sh`. (5) Out-of-scope findings become `backlog:` issues immediately; report the numbers.

1. Read AGENTS.md, the dispatch plan §2/§4/§7 + Part II US-4/W-6, and the stage-1 plan in ../taskboard-WT-feat-cli-twin-config-facts (branch feat/cli-twin-config-facts; recreate if missing; -v2 per AGENTS §8 if landed).
2. Implement per the approved plan, TDD, standalone commits. Hard rules: AGPL-3.0-only SPDX headers; reuse settings_facts verbatim (no forked producer); the wire type is app-owned; secrets never appear; the invalid-config leg exits 0 with validity in the payload; no sleeps; no text assertions beyond canonical data forms.
3. Run the fast gate green; then scripts/ux-coverage.sh .artifacts/plans/2026-12-07-cli-read-only-twins-dispatch-plan.md --gate: W-6 + US-4 FOUND/BOUND, other chunks' rows MISSING (stated steady state).
4. Bookkeeping: census and #807 are chunk 7's — do not touch.
5. No push, no PR. Never push to or merge main.
6. Backlog issues per the standing authorization; list the numbers.

Report: per-gate results, the ux-coverage verdict for your rows, deviations.
```

**Prompt 3.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk 3 of the CLI read-only twins dispatch (branch feat/cli-twin-config-facts).

LONG-COMMAND DISCIPLINE (binding, restated verbatim — docs/agent_dispatch.org §5): a subagent is killed after ~600s without observable activity. (1) The coverage trio never runs inside a subagent — your gate is the pre-commit hooks plus `scripts/run-quality-gates.sh cargo nextest run --workspace`; CI's Code Coverage check is the oracle. (2) Your scope ENDS at PR-open: rebase, review, fix, push, open the PR, report. (3) Long commands backgrounded with polls; commit before any wait; on a contended lock, commit and report "gate deferred: lock held by <holder>". (4) At most 3 concurrent agents; every real build routes through `scripts/memory-gate.sh`. (5) Out-of-scope findings become `backlog:` issues immediately; report the numbers.

1. Read AGENTS.md, the dispatch plan §2/§4/§7 + Part II US-4/W-6, the stage-1 plan; rebase onto origin/main (the §8 dance); review the post-rebase diff in ../taskboard-WT-feat-cli-twin-config-facts.
2. Functional focus — this chunk's traps: (a) the payload must be secret-free by construction — verify the projection is built only from the facts producer's fields, never the raw config; (b) `config facts` rides the Local lane (the print/path precedent) — an IpcOrLocal routing is a finding (file-authoritative diagnostics must not answer a daemon's possibly-older applied snapshot; the routing comment mod.rs:2854-2860 is the authority); (c) the invalid-config leg exits 0 with the validity field set (the ConfigView posture, output.rs:897-915) — a nonzero exit there is a finding; (d) the env-locked flag is structural (a typed bool on the row), tested by setting TASKBOARD_* env in the fixture, never by matching caption text; (e) cli_exit_codes.rs and cli_ipc.rs config rows unweakened.
3. Code-quality mandate: beyond functional review, evaluate (a) code quality: naming, comment discipline (comments state constraints, not narration), idiomatic use of the approved stack, no dead code or speculative generality, test quality per AGENTS §5; (b) the Single Responsibility Principle: the crate-role boundaries of AGENTS §2 are the SRP line — a boundary violation is an SRP violation; (c) a single level of abstraction per function body: a function either orchestrates named operations or works in primitive data, never mixes. Findings are fixed on the branch like any other finding.
4. Re-run the fast gate yourself; any failure is a finding. Re-run scripts/ux-coverage.sh .artifacts/plans/2026-12-07-cli-read-only-twins-dispatch-plan.md --gate; W-6 + US-4 must read FOUND/BOUND.
5. Fix every issue on the branch (amend/reword — no duplicate-subject fixups).
6. Ship: push, open the PR to main with gh, report the URL — then STOP. Never merge; never touch main.
7. Backlog issues per the standing authorization; list the numbers.
8. Do NOT remove the worktree unless the dispatcher confirmed checks green.

Report: verdict, findings, fixes, PR URL, ux-coverage verdict for your rows.
```

## 8. Chunk 4 — boards roster (`feat/cli-twin-boards-roster`)

- **Covers**: ledger rows 12–13 (US-5; W-7). `BoardsCmd::Roster`:
  the local roster read — every live board once with its
  channel/connection attribution (the `files_board_roster` fold,
  presentation.rs:6840, re-owned as an app projection — do not fork
  the fold; if calling into the UI crate's presentation module from a
  command is wrong for the SRP line, the stage-1 plan records the
  re-housing decision and its reason). Standalone installs get the
  honest typed posture (the `standalone_note` precedent,
  output.rs:1180-1183) — exit 0, the note says why the roster is
  board-local. Non-goals: no remote listing (that is `boards list`),
  no binding mutations.
- **Acceptance**: `us5_s1`..`us5_s3` in `tests/cli/cli_boards_roster.rs`
  green (one row per live board; the connection-attribution field
  typed; the archived flag honest; the standalone leg exit 0 with the
  typed note; `--json` one line); the boards family suites
  (cli_standalone.rs, cli_ipc.rs, cli_attach.rs) unweakened; W-7 FOUND.

**Prompt 4.1 (planning):**

```text
You are the stage-1 PLANNING agent for chunk 4 of the CLI read-only twins dispatch ("boards roster", branch feat/cli-twin-boards-roster) in the taskboard repo at /home/viktoria/src/taskboard.

Precondition: the operator has accepted the dispatch plan Part II (Status ACCEPTED or §13 answers recorded). If not, STOP and report.

LONG-COMMAND DISCIPLINE (binding, restated verbatim — docs/agent_dispatch.org §5): a subagent is killed after ~600s without observable activity. (1) The coverage trio never runs inside a subagent — your gate is the pre-commit hooks plus `scripts/run-quality-gates.sh cargo nextest run --workspace`; CI's Code Coverage check is the oracle. (2) Stage 3's scope ends at PR-open. (3) Long commands backgrounded with polls; commit before any wait; on a contended lock, commit and report "gate deferred: lock held by <holder>". (4) At most 3 concurrent agents; every real build routes through `scripts/memory-gate.sh`. (5) Out-of-scope findings become `backlog:` issues immediately (AGENTS §7); report the numbers.

1. Read AGENTS.md, the dispatch plan .artifacts/plans/2026-12-07-cli-read-only-twins-dispatch-plan.md (normative: §2, §4, §8, Part II US-5 + W-7) and the census SC-2 rows (:960, :979).
2. Read the seams: src/cli.rs (BoardsCmd :299-486 — note `boards list` is the REMOTE listing and routes Local, mod.rs:2883-2885), src/commands/boards.rs (the family's harness), taskboard-ui-slint/src/presentation.rs (files_board_roster :6840 and its tests :7512-7601), src/ui_requests.rs (the bound_channel/attach_connection attribution source), tests/cli/cli_standalone.rs, tests/cli/cli_attach.rs, tests/cli/cli_ipc.rs.
3. Run scripts/worktree-doctor.sh from /home/viktoria/src/taskboard (nonzero: STOP), then: git worktree add -b feat/cli-twin-boards-roster ../taskboard-WT-feat-cli-twin-boards-roster origin/main.
4. Write the TDD-first plan at .artifacts/plans/<today>-cli-twin-boards-roster-plan.md settling: the projection type (BoardsRosterView with per-board channel/connection fields); the producer decision — call presentation::files_board_roster through the app crate's existing UI-crate reach (the SettingsFact/StatusRemediation precedents) vs re-house the fold (record the SRP reasoning one way or the other, with the divergence risk named); the archived-board leg (archived boards are commandable — the roster shows them flagged, the operator question 6 ruling of 2026-12-12); the standalone posture (exit 0 + typed note); the sort order (cite the producer's per-account sort); the test catalogue us5_s1..us5_s3. Deviations need recorded reasons.
5. Commit: docs(plan): the boards-roster chunk plan. No implementation; no push.
6. Backlog issues per the standing authorization; list the numbers.

Report: plan path, decisions, risks, estimated diff size.
```

**Prompt 4.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk 4 of the CLI read-only twins dispatch ("boards roster").

LONG-COMMAND DISCIPLINE (binding, restated verbatim — docs/agent_dispatch.org §5): a subagent is killed after ~600s without observable activity. (1) The coverage trio never runs inside a subagent — your gate is the pre-commit hooks plus `scripts/run-quality-gates.sh cargo nextest run --workspace`; CI's Code Coverage check is the oracle. (2) Stage 3's scope ends at PR-open. (3) Long commands backgrounded with polls; commit before any wait; on a contended lock, commit and report "gate deferred: lock held by <holder>". (4) At most 3 concurrent agents; every real build routes through `scripts/memory-gate.sh`. (5) Out-of-scope findings become `backlog:` issues immediately; report the numbers.

1. Read AGENTS.md, the dispatch plan §2/§4/§8 + Part II US-5/W-7, and the stage-1 plan in ../taskboard-WT-feat-cli-twin-boards-roster (branch feat/cli-twin-boards-roster; recreate if missing; -v2 per AGENTS §8 if landed).
2. Implement per the approved plan, TDD, standalone commits. Hard rules: AGPL-3.0-only SPDX headers; one producer (no forked fold); the wire type app-owned; the standalone leg exits 0 with the typed note; no sleeps; no text assertions beyond canonical data forms.
3. Run the fast gate green; then scripts/ux-coverage.sh .artifacts/plans/2026-12-07-cli-read-only-twins-dispatch-plan.md --gate: W-7 + US-5 FOUND/BOUND, other chunks' rows MISSING (stated steady state).
4. Bookkeeping: census and #807 are chunk 7's — do not touch.
5. No push, no PR. Never push to or merge main.
6. Backlog issues per the standing authorization; list the numbers.

Report: per-gate results, the ux-coverage verdict for your rows, deviations.
```

**Prompt 4.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk 4 of the CLI read-only twins dispatch (branch feat/cli-twin-boards-roster).

LONG-COMMAND DISCIPLINE (binding, restated verbatim — docs/agent_dispatch.org §5): a subagent is killed after ~600s without observable activity. (1) The coverage trio never runs inside a subagent — your gate is the pre-commit hooks plus `scripts/run-quality-gates.sh cargo nextest run --workspace`; CI's Code Coverage check is the oracle. (2) Your scope ENDS at PR-open: rebase, review, fix, push, open the PR, report. (3) Long commands backgrounded with polls; commit before any wait; on a contended lock, commit and report "gate deferred: lock held by <holder>". (4) At most 3 concurrent agents; every real build routes through `scripts/memory-gate.sh`. (5) Out-of-scope findings become `backlog:` issues immediately; report the numbers.

1. Read AGENTS.md, the dispatch plan §2/§4/§8 + Part II US-5/W-7, the stage-1 plan; rebase onto origin/main (the §8 dance); review the post-rebase diff in ../taskboard-WT-feat-cli-twin-boards-roster.
2. Functional focus — this chunk's traps: (a) exactly one roster producer — a second fold of the same facts is a finding (fork drift risk named in the dispatch plan §2); (b) `boards roster` must stay IpcOrLocal (it answers the serving core's board set — the D-TC1 argument), while `boards list` stays Local; the two must not swap lanes; (c) the archived flag rides every row honestly (archived boards are commandable, census board.archive evidence); (d) the standalone leg exits 0 (the standalone_note posture, output.rs:1180) — a refusal there is a finding; (e) the boards family suites unweakened (cli_standalone.rs, cli_attach.rs, cli_ipc.rs).
3. Code-quality mandate: beyond functional review, evaluate (a) code quality: naming, comment discipline (comments state constraints, not narration), idiomatic use of the approved stack, no dead code or speculative generality, test quality per AGENTS §5; (b) the Single Responsibility Principle: the crate-role boundaries of AGENTS §2 are the SRP line — a boundary violation is an SRP violation; (c) a single level of abstraction per function body: a function either orchestrates named operations or works in primitive data, never mixes. Findings are fixed on the branch like any other finding.
4. Re-run the fast gate yourself; any failure is a finding. Re-run scripts/ux-coverage.sh .artifacts/plans/2026-12-07-cli-read-only-twins-dispatch-plan.md --gate; W-7 + US-5 must read FOUND/BOUND.
5. Fix every issue on the branch (amend/reword — no duplicate-subject fixups).
6. Ship: push, open the PR to main with gh, report the URL — then STOP. Never merge; never touch main.
7. Backlog issues per the standing authorization; list the numbers.
8. Do NOT remove the worktree unless the dispatcher confirmed checks green.

Report: verdict, findings, fixes, PR URL, ux-coverage verdict for your rows.
```

## 9. Chunk 5 — timers occurrences (`feat/cli-twin-timer-occurrences`)

- **Covers**: ledger row 14 (US-6; W-8). `TimersCmd::Occurrences`: the
  alarm window's awaiting rows as a display-only read — call (or
  faithfully re-house) `presentation::alarm_window_rows`
  (presentation.rs:3275) over the published snapshot, project both
  anchor kinds (reminder-anchored and standalone-alarm-anchored rows —
  the D-P11 shapes, triage T-32 #815) with their fire instants and
  insistence. The read dispatches nothing and never marks deliveries
  (the window's ack verbs are the mutation family's). Non-goals: no
  dismiss/snooze (M-class), no history of delivered occurrences (the
  window is the awaiting set; delivered rows are settlement's).
- **Acceptance**: `us6_s1`..`us6_s3` in `tests/cli/cli_timers.rs` green
  (an anchored future reminder appears as a row; the empty state is
  the typed empty payload exit 0; a second read equals the first and
  no journal entry grows — the display-only invariant);
  cli_timers.rs/cli_breaks.rs existing rows unweakened; W-8 FOUND.

**Prompt 5.1 (planning):**

```text
You are the stage-1 PLANNING agent for chunk 5 of the CLI read-only twins dispatch ("timers occurrences", branch feat/cli-twin-timer-occurrences) in the taskboard repo at /home/viktoria/src/taskboard.

Precondition: the operator has accepted the dispatch plan Part II (Status ACCEPTED or §13 answers recorded). If not, STOP and report.

LONG-COMMAND DISCIPLINE (binding, restated verbatim — docs/agent_dispatch.org §5): a subagent is killed after ~600s without observable activity. (1) The coverage trio never runs inside a subagent — your gate is the pre-commit hooks plus `scripts/run-quality-gates.sh cargo nextest run --workspace`; CI's Code Coverage check is the oracle. (2) Stage 3's scope ends at PR-open. (3) Long commands backgrounded with polls; commit before any wait; on a contended lock, commit and report "gate deferred: lock held by <holder>". (4) At most 3 concurrent agents; every real build routes through `scripts/memory-gate.sh`. (5) Out-of-scope findings become `backlog:` issues immediately (AGENTS §7); report the numbers.

1. Read AGENTS.md, the dispatch plan .artifacts/plans/2026-12-07-cli-read-only-twins-dispatch-plan.md (normative: §2, §4, §9, Part II US-6 + W-8), the census alarm-window register (:1220-1227), and triage T-32 (the anchor-aware shapes, #815).
2. Read the seams: src/cli.rs (TimersCmd :961-1005), src/commands/timers.rs (list_on :200, timer_rows :209 — the render-instant law), taskboard-ui-slint/src/presentation.rs (alarm_window_rows :3275 and its unit test :5928 — read what the rows carry and what `now` does), taskboard-ui-slint/src/alarms.rs (run_alarm_pass :77-96 — how the window consumes the rows), tests/cli/cli_timers.rs (the suite you must not break).
3. Run scripts/worktree-doctor.sh from /home/viktoria/src/taskboard (nonzero: STOP), then: git worktree add -b feat/cli-twin-timer-occurrences ../taskboard-WT-feat-cli-twin-timer-occurrences origin/main.
4. Write the TDD-first plan at .artifacts/plans/<today>-cli-twin-timer-occurrences-plan.md settling: the projection type (anchor kind, label, fire instant, insistence — app-owned serde); the producer decision (call presentation::alarm_window_rows vs re-house — record the SRP reasoning and the divergence risk; the row semantics MUST match the window byte-for-byte in fact content); the `now` capture law (one render instant per invocation, the DueContext precedent); the empty-state shape (typed, exit 0); the display-only invariant test (second read equals first; no journal growth); the clock-anchoring discipline for the fixture (a future reminder anchored relative to a captured now); the test catalogue us6_s1..us6_s3. Deviations need recorded reasons.
5. Commit: docs(plan): the timer-occurrences chunk plan. No implementation; no push.
6. Backlog issues per the standing authorization; list the numbers.

Report: plan path, decisions, risks, estimated diff size.
```

**Prompt 5.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk 5 of the CLI read-only twins dispatch ("timers occurrences").

LONG-COMMAND DISCIPLINE (binding, restated verbatim — docs/agent_dispatch.org §5): a subagent is killed after ~600s without observable activity. (1) The coverage trio never runs inside a subagent — your gate is the pre-commit hooks plus `scripts/run-quality-gates.sh cargo nextest run --workspace`; CI's Code Coverage check is the oracle. (2) Stage 3's scope ends at PR-open. (3) Long commands backgrounded with polls; commit before any wait; on a contended lock, commit and report "gate deferred: lock held by <holder>". (4) At most 3 concurrent agents; every real build routes through `scripts/memory-gate.sh`. (5) Out-of-scope findings become `backlog:` issues immediately; report the numbers.

1. Read AGENTS.md, the dispatch plan §2/§4/§9 + Part II US-6/W-8, and the stage-1 plan in ../taskboard-WT-feat-cli-twin-timer-occurrences (branch feat/cli-twin-timer-occurrences; recreate if missing; -v2 per AGENTS §8 if landed).
2. Implement per the approved plan, TDD, standalone commits. Hard rules: AGPL-3.0-only SPDX headers; the read dispatches nothing and never records a delivery/ack; one render instant per invocation; the empty state typed exit 0; anchored fixtures; no sleeps; no text assertions beyond canonical data forms.
3. Run the fast gate green; then scripts/ux-coverage.sh .artifacts/plans/2026-12-07-cli-read-only-twins-dispatch-plan.md --gate: W-8 + US-6 FOUND/BOUND, other chunks' rows MISSING (stated steady state).
4. Bookkeeping: census and #807 are chunk 7's — do not touch.
5. No push, no PR. Never push to or merge main.
6. Backlog issues per the standing authorization; list the numbers.

Report: per-gate results, the ux-coverage verdict for your rows, deviations.
```

**Prompt 5.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk 5 of the CLI read-only twins dispatch (branch feat/cli-twin-timer-occurrences).

LONG-COMMAND DISCIPLINE (binding, restated verbatim — docs/agent_dispatch.org §5): a subagent is killed after ~600s without observable activity. (1) The coverage trio never runs inside a subagent — your gate is the pre-commit hooks plus `scripts/run-quality-gates.sh cargo nextest run --workspace`; CI's Code Coverage check is the oracle. (2) Your scope ENDS at PR-open: rebase, review, fix, push, open the PR, report. (3) Long commands backgrounded with polls; commit before any wait; on a contended lock, commit and report "gate deferred: lock held by <holder>". (4) At most 3 concurrent agents; every real build routes through `scripts/memory-gate.sh`. (5) Out-of-scope findings become `backlog:` issues immediately; report the numbers.

1. Read AGENTS.md, the dispatch plan §2/§4/§9 + Part II US-6/W-8, the stage-1 plan; rebase onto origin/main (the §8 dance); review the post-rebase diff in ../taskboard-WT-feat-cli-twin-timer-occurrences.
2. Functional focus — this chunk's traps: (a) the display-only invariant — a read that records a delivery, mutates mute state, or grows the journal is the chunk's cardinal defect; verify the test proves two reads are equal and the journal is untouched; (b) both anchor kinds ride the projection (reminder + standalone alarm — the D-P11 shapes; a reminder-only projection drops the window's alarm-anchor rows and is a finding); (c) the `now` capture is one instant per invocation (the DueContext/output.rs:107 law) — per-row `Utc::now()` calls are a finding; (d) fixture anchors are relative to a captured now (clock-seam law); (e) cli_timers.rs and cli_breaks.rs unweakened.
3. Code-quality mandate: beyond functional review, evaluate (a) code quality: naming, comment discipline (comments state constraints, not narration), idiomatic use of the approved stack, no dead code or speculative generality, test quality per AGENTS §5; (b) the Single Responsibility Principle: the crate-role boundaries of AGENTS §2 are the SRP line — a boundary violation is an SRP violation; (c) a single level of abstraction per function body: a function either orchestrates named operations or works in primitive data, never mixes. Findings are fixed on the branch like any other finding.
4. Re-run the fast gate yourself; any failure is a finding. Re-run scripts/ux-coverage.sh .artifacts/plans/2026-12-07-cli-read-only-twins-dispatch-plan.md --gate; W-8 + US-6 must read FOUND/BOUND.
5. Fix every issue on the branch (amend/reword — no duplicate-subject fixups).
6. Ship: push, open the PR to main with gh, report the URL — then STOP. Never merge; never touch main.
7. Backlog issues per the standing authorization; list the numbers.
8. Do NOT remove the worktree unless the dispatcher confirmed checks green.

Report: verdict, findings, fixes, PR URL, ux-coverage verdict for your rows.
```

## 10. Chunk 6 — review stats (`feat/cli-twin-review-stats`)

- **Covers**: ledger rows 15–17 (US-7; W-9..W-11). A new top-level
  `review` read group with `ReviewCmd::{Stats, Status}`: `review
  status` projects the walk-preview card's state (the current cadence
  windows' reviewed due/done facts — the `review_card_title`/`body`
  vocabulary's data, presentation.rs:3346-3370); `review stats`
  projects the effort-calibration aggregates (the 7/30-day
  estimated/actual/gap windows and the per-task 30-day ledger —
  presentation.rs:3311's vocabulary as typed fields). Both are pure
  reads over the published snapshot; both carry the typed empty state
  (the `habits stats` precedent, output.rs:1516-1534 — no
  0%-of-nothing posture). `ReviewCmd` joins the `IpcOrLocal` arm of
  `route_for_ipc` with the D-TC1 comment. Non-goals: no walk verbs,
  no ledger mutations, no reflection edits (the journal family
  exists).
- **Acceptance**: `us7_s1`..`us7_s4` in `tests/cli/cli_review_stats.rs`
  green (status reflects a recorded reflection entry; stats carry the
  window aggregates typed with the estimate/actual/gap fields; the
  typed empty states exit 0; `--json` one line per verb); the
  routing-table unit pins (route_for_ipc is unit-pinned — add the
  Review row) green; W-9..W-11 FOUND.

**Prompt 6.1 (planning):**

```text
You are the stage-1 PLANNING agent for chunk 6 of the CLI read-only twins dispatch ("review stats", branch feat/cli-twin-review-stats) in the taskboard repo at /home/viktoria/src/taskboard.

Precondition: the operator has accepted the dispatch plan Part II (Status ACCEPTED or §13 answers recorded). If not, STOP and report.

LONG-COMMAND DISCIPLINE (binding, restated verbatim — docs/agent_dispatch.org §5): a subagent is killed after ~600s without observable activity. (1) The coverage trio never runs inside a subagent — your gate is the pre-commit hooks plus `scripts/run-quality-gates.sh cargo nextest run --workspace`; CI's Code Coverage check is the oracle. (2) Stage 3's scope ends at PR-open. (3) Long commands backgrounded with polls; commit before any wait; on a contended lock, commit and report "gate deferred: lock held by <holder>". (4) At most 3 concurrent agents; every real build routes through `scripts/memory-gate.sh`. (5) Out-of-scope findings become `backlog:` issues immediately (AGENTS §7); report the numbers.

1. Read AGENTS.md, the dispatch plan .artifacts/plans/2026-12-07-cli-read-only-twins-dispatch-plan.md (normative: §2, §4, §10, Part II US-7 + W-9..W-11) and the census RW-5 rows (:656, :1101-1102, :1138-1139).
2. Read the seams: src/cli.rs (the Command enum :29-252 — where Review slots; the journal family's clap naming law :147-156 — user-facing verb vs code symbol), src/commands/mod.rs (dispatch_line :2193, route_for_ipc :2849-2940 and the exhaustive-lane compile law, the IPC relay comment :2932-2936), taskboard-ui-slint/src/presentation.rs (the review aggregates :3311+, review_card_title/body :3346-3370), the domain reflection/track folds the aggregates derive from, tests/cli/cli_journal.rs (the reflection seeding helpers the tests will reuse).
3. Run scripts/worktree-doctor.sh from /home/viktoria/src/taskboard (nonzero: STOP), then: git worktree add -b feat/cli-twin-review-stats ../taskboard-WT-feat-cli-twin-review-stats origin/main.
4. Write the TDD-first plan at .artifacts/plans/<today>-cli-twin-review-stats-plan.md settling: the ReviewCmd variant set and clap names; the projection types (ReviewStatusView, ReviewStatsView — app-owned serde, typed empty states); the producer decision (call the presentation folds vs re-house into app/domain — record the SRP reasoning and divergence risk; the aggregates' window math MUST match the GUI's, second-granular precision contract per census T-35); the routing lane (IpcOrLocal + the D-TC1 comment) and the route_for_ipc unit-pin update; the D-TC1 relay check (a daemon-serving db answers); the test catalogue us7_s1..us7_s4 with anchored fixtures. Deviations need recorded reasons.
5. Commit: docs(plan): the review-stats chunk plan. No implementation; no push.
6. Backlog issues per the standing authorization; list the numbers.

Report: plan path, decisions, risks, estimated diff size.
```

**Prompt 6.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk 6 of the CLI read-only twins dispatch ("review stats").

LONG-COMMAND DISCIPLINE (binding, restated verbatim — docs/agent_dispatch.org §5): a subagent is killed after ~600s without observable activity. (1) The coverage trio never runs inside a subagent — your gate is the pre-commit hooks plus `scripts/run-quality-gates.sh cargo nextest run --workspace`; CI's Code Coverage check is the oracle. (2) Stage 3's scope ends at PR-open. (3) Long commands backgrounded with polls; commit before any wait; on a contended lock, commit and report "gate deferred: lock held by <holder>". (4) At most 3 concurrent agents; every real build routes through `scripts/memory-gate.sh`. (5) Out-of-scope findings become `backlog:` issues immediately; report the numbers.

1. Read AGENTS.md, the dispatch plan §2/§4/§10 + Part II US-7/W-9..W-11, and the stage-1 plan in ../taskboard-WT-feat-cli-twin-review-stats (branch feat/cli-twin-review-stats; recreate if missing; -v2 per AGENTS §8 if landed).
2. Implement per the approved plan, TDD, standalone commits. Hard rules: AGPL-3.0-only SPDX headers; `#![forbid(unsafe_code)]` stays (no new crate is intended — if the stage-1 plan minted one, follow it); the read group dispatches nothing; ReviewCmd joins route_for_ipc's IpcOrLocal arm with the D-TC1 comment (compile-forced exhaustiveness is the guard, not a TODO); typed empty states exit 0; no sleeps; anchored fixtures.
3. Run the fast gate green; then scripts/ux-coverage.sh .artifacts/plans/2026-12-07-cli-read-only-twins-dispatch-plan.md --gate: W-9..W-11 + US-7 FOUND/BOUND, other chunks' rows MISSING (stated steady state).
4. Bookkeeping: census and #807 are chunk 7's — do not touch.
5. No push, no PR. Never push to or merge main.
6. Backlog issues per the standing authorization; list the numbers.

Report: per-gate results, the ux-coverage verdict for your rows, deviations.
```

**Prompt 6.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk 6 of the CLI read-only twins dispatch (branch feat/cli-twin-review-stats).

LONG-COMMAND DISCIPLINE (binding, restated verbatim — docs/agent_dispatch.org §5): a subagent is killed after ~600s without observable activity. (1) The coverage trio never runs inside a subagent — your gate is the pre-commit hooks plus `scripts/run-quality-gates.sh cargo nextest run --workspace`; CI's Code Coverage check is the oracle. (2) Your scope ENDS at PR-open: rebase, review, fix, push, open the PR, report. (3) Long commands backgrounded with polls; commit before any wait; on a contended lock, commit and report "gate deferred: lock held by <holder>". (4) At most 3 concurrent agents; every real build routes through `scripts/memory-gate.sh`. (5) Out-of-scope findings become `backlog:` issues immediately; report the numbers.

1. Read AGENTS.md, the dispatch plan §2/§4/§10 + Part II US-7/W-9..W-11, the stage-1 plan; rebase onto origin/main (the §8 dance); review the post-rebase diff in ../taskboard-WT-feat-cli-twin-review-stats.
2. Functional focus — this chunk's traps: (a) the aggregates' window math must equal the GUI's (second-granular precision contract, census T-35 #818) — a re-derived window boundary that disagrees is the chunk's cardinal defect; verify the tests pin an anchored window against the typed fields, and that the producer decision (call-through vs re-house) is whichever the stage-1 plan recorded with exactly one fold in the tree; (b) the typed empty states exit 0 and carry no fabricated percentages (the habits-stats precedent, output.rs:1516-1534); (c) route_for_ipc gains the Review row in the IpcOrLocal arm with the D-TC1 comment and the unit pin — an unrouted variant cannot compile, but a wrongly-lane'd one can, and that is a finding; (d) no walk/planner verb smuggles in (RW-2/RW-4 are the mutation family's — any ReviewWalk*/Plan* command variant is out of scope); (e) cli_journal.rs unweakened.
3. Code-quality mandate: beyond functional review, evaluate (a) code quality: naming, comment discipline (comments state constraints, not narration), idiomatic use of the approved stack, no dead code or speculative generality, test quality per AGENTS §5; (b) the Single Responsibility Principle: the crate-role boundaries of AGENTS §2 are the SRP line — a boundary violation is an SRP violation; (c) a single level of abstraction per function body: a function either orchestrates named operations or works in primitive data, never mixes. Findings are fixed on the branch like any other finding.
4. Re-run the fast gate yourself; any failure is a finding. Re-run scripts/ux-coverage.sh .artifacts/plans/2026-12-07-cli-read-only-twins-dispatch-plan.md --gate; W-9..W-11 + US-7 must read FOUND/BOUND.
5. Fix every issue on the branch (amend/reword — no duplicate-subject fixups).
6. Ship: push, open the PR to main with gh, report the URL — then STOP. Never merge; never touch main.
7. Backlog issues per the standing authorization; list the numbers.
8. Do NOT remove the worktree unless the dispatcher confirmed checks green.

Report: verdict, findings, fixes, PR URL, ux-coverage verdict for your rows.
```

## 11. Chunk 7 — census conversions + bookkeeping (`docs/cli-twin-census-waivers`)

- **Covers**: the ledger's docs leg — rows 5, 18–20 (supersession
  conversions), rows 21–29 (GUI-only waivers, ruling R-1), rows 30–39
  (the mutation deferral, ruling R-7), and the implemented rows 1–17's
  census conversions citing the landed chunk PRs; plus the #807
  annotation and the follow-up issue comment. Deliverable: the
  `docs/ux-surface-census.org` edits (matrix cells + dated register
  entries with authorities) and the two GitHub bookkeeping comments.
  Non-goals: no code, no plan edits beyond the citations, no new
  rulings beyond the accepted §13 answers.
- **Acceptance**: every converted cell cites its authority (the chunk
  PR or the census supersession law) with a date; the waived cells'
  rulings carry the round-9 §4 letter verbatim as their reason class;
  the mutation deferral names the follow-up issue; #807 carries the
  plan+split comment; the census tables stay well-formed (the
  8-column matrix shape); no cargo gate applies — the pre-commit hooks
  are the gate.

**Prompt 7.1 (planning):**

```text
You are the stage-1 PLANNING agent for chunk 7 of the CLI read-only twins dispatch ("census conversions + bookkeeping", branch docs/cli-twin-census-waivers) in the taskboard repo at /home/viktoria/src/taskboard.

Precondition: chunks 1-6 have landed (their PRs merged — verify with gh pr list / git log origin/main). If any has not, STOP and report which.

LONG-COMMAND DISCIPLINE (binding, restated verbatim — docs/agent_dispatch.org §5): a subagent is killed after ~600s without observable activity. (1) The coverage trio never runs inside a subagent — the pre-commit hooks are your gate (this is a docs-only chunk; hooks still run on commit). (2) Stage 3's scope ends at PR-open. (3) Long commands backgrounded with polls; commit before any wait; on a contended lock, commit and report "gate deferred: lock held by <holder>". (4) At most 3 concurrent agents. (5) Out-of-scope findings become `backlog:` issues immediately (AGENTS §7); report the numbers.

1. Read AGENTS.md, the dispatch plan .artifacts/plans/2026-12-07-cli-read-only-twins-dispatch-plan.md (normative: §3 ledger, §11, Part II §2 rulings R-1..R-8) and the census file's header conventions (docs/ux-surface-census.org :1-100 — the supersession-note format and the dated-conversion law).
2. Verify each landed chunk's census-relevant facts in the fetched origin/main (the verb spellings, the payload fields) — record reality, never cite from the plan alone: grep the merged src/cli.rs for TasksCmd::Show/RepeatArgs::preview/ConfigCmd::Facts/BoardsCmd::Roster/TimersCmd::Occurrences/ReviewCmd.
3. Run scripts/worktree-doctor.sh from /home/viktoria/src/taskboard (nonzero: STOP), then: git worktree add -b docs/cli-twin-census-waivers ../taskboard-WT-docs-cli-twin-census-waivers origin/main.
4. Write the edit plan at .artifacts/plans/<today>-cli-twin-census-waivers-plan.md: the exact matrix rows and register entries to convert (cell text + authority + date, one line each), the waiver rulings (the round-9 §4 letter as the reason class), the deferral entries naming the mutation-twin issue, and the #807 comment draft. Deviations need recorded reasons.
5. Commit: docs(plan): the census-conversion chunk plan. No census edits yet; no push.
6. Backlog issues per the standing authorization; list the numbers.

Report: plan path, decisions, the verified verb spellings, estimated diff size.
```

**Prompt 7.2 (execution):**

```text
You are the stage-2 EXECUTION agent for chunk 7 of the CLI read-only twins dispatch ("census conversions + bookkeeping").

LONG-COMMAND DISCIPLINE (binding, restated verbatim — docs/agent_dispatch.org §5): a subagent is killed after ~600s without observable activity. (1) The coverage trio never runs inside a subagent — the pre-commit hooks are your gate. (2) Stage 3's scope ends at PR-open. (3) Long commands backgrounded with polls; commit before any wait; on a contended lock, commit and report "gate deferred: lock held by <holder>". (4) At most 3 concurrent agents. (5) Out-of-scope findings become `backlog:` issues immediately; report the numbers.

1. Read AGENTS.md, the dispatch plan §3/§11 + Part II §2 rulings, and the stage-1 plan in ../taskboard-WT-docs-cli-twin-census-waivers (branch docs/cli-twin-census-waivers; recreate if missing; -v2 per AGENTS §8 if landed).
2. Execute per the plan: edit docs/ux-surface-census.org exactly as planned (matrix cells + dated register entries; the 8-column matrix shape stays well-formed; every cell cites its authority and date); post the two GitHub comments (the #807 annotation: what landed, what was waived, what moved to the mutation-twin issue; the mutation-twin issue comment recording the census row list). Standalone commits (rebase-merge hygiene). Note: the census row for `task.due_today` cites the TF-1 family — convert only the CLI cell's T-24 enumeration half, never TF-1's own finding text.
3. Gates: the pre-commit hooks run on every commit (docs-only; no cargo gate). Run scripts/ux-coverage.sh .artifacts/plans/2026-12-07-cli-read-only-twins-dispatch-plan.md --gate and confirm every W-row (W-1..W-11) now reads FOUND/BOUND — after chunks 1-6 + this chunk, the whole Part II gate must be green (zero MISSING, zero UNNOMINATED); any remaining MISSING is a finding to fix here (a citation typo) or to report as a defect.
4. Bookkeeping: this chunk IS the bookkeeping — #807 stays OPEN only if the mutation-twin issue now owns its remainder; otherwise close it with the at-merge note per AGENTS §7 (the closing comment cites this dispatch plan).
5. No push, no PR. Never push to or merge main.
6. Backlog issues per the standing authorization; list the numbers.

Report: the census diff summary (rows converted/waived/deferred), the issue numbers touched, the full ux-coverage gate verdict.
```

**Prompt 7.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk 7 of the CLI read-only twins dispatch (branch docs/cli-twin-census-waivers).

LONG-COMMAND DISCIPLINE (binding, restated verbatim — docs/agent_dispatch.org §5): a subagent is killed after ~600s without observable activity. (1) The coverage trio never runs inside a subagent — the pre-commit hooks are your gate. (2) Your scope ENDS at PR-open: rebase, review, fix, push, open the PR, report. (3) Long commands backgrounded with polls; commit before any wait; on a contended lock, commit and report "gate deferred: lock held by <holder>". (4) At most 3 concurrent agents. (5) Out-of-scope findings become `backlog:` issues immediately; report the numbers.

1. Read AGENTS.md, the dispatch plan §3/§11 + Part II §2, the stage-1 plan; rebase onto origin/main (the §8 dance); review the post-rebase diff (git diff origin/main...HEAD — it must be exactly the census file + nothing else) in ../taskboard-WT-docs-cli-twin-census-waivers.
2. Functional focus — this chunk's traps: (a) record-reality law: every converted cell's authority must cite a MERGED state (verify the cited verbs exist in origin/main, not just in the plan); (b) the waiver rulings must carry the round-9 §4 letter as their reason class with the sweep report as authority — a waived cell citing nothing is a finding; (c) the census matrix shape stays well-formed (8 columns, dated register rows, no broken pipes); (d) the due_today cell conversion must not touch TF-1's finding text; (e) the GitHub comments: #807's annotation matches the landed reality, and the mutation-twin issue owns exactly the §3 M-class rows.
3. Evidence & artefact mandate (docs chunk): every factual claim carries evidence (the command run + observed outcome, or a verifiable source + what it states); recommendations are decision-grade; repo hygiene (the PR diff is exactly the chunk's artefacts — the census file; scratch never lands); scope discipline (out-of-scope ideas go to the backlog, not into the census).
4. Re-run scripts/ux-coverage.sh .artifacts/plans/2026-12-07-cli-read-only-twins-dispatch-plan.md --gate — the FULL Part II gate must be green now (zero MISSING/AMBIGUOUS/INVENTORY-MISS/UNNOMINATED); a failure is a finding.
5. Fix every issue on the branch (amend/reword — no duplicate-subject fixups).
6. Ship: push, open the PR to main with gh, report the URL — then STOP. Never merge; never touch main.
7. Backlog issues per the standing authorization; list the numbers.
8. Do NOT remove the worktree unless the dispatcher confirmed checks green.

Report: verdict, findings, fixes, PR URL, the full ux-coverage verdict.
```

## 12. Completion bookkeeping

- **#807**: chunk 7 posts the annotation (what landed per chunk PR,
  what was waived with the R-1 ruling, what moved to the mutation-twin
  issue) and closes the issue only if the mutation remainder is fully
  homed; otherwise it stays open with the comment as the state
  record. The triage's T-24 row and the census register rows are the
  cells' authority trail — chunk 7 keeps them in sync.
- **The mutation-twin backlog issue #1842** (opened 2026-12-07 by
  this planning stage): owns ledger rows 30–39. Chunk 7's census entries and the #807 annotation cite
  it. Nobody re-derives the boundary from this plan after chunk 7
  lands.
- **Deliberately not dispatched here**: the mutation twins (rows
  30–39); the TF-3 GUI badge work (a GUI finding, not a CLI twin);
  JSON schema versioning (the standing output.rs:9 backlog note).
- **What opens next**: once chunk 7 merges, the census's CLI column is
  fully ruled (every cell D/E/—/M-deferred); the mutation-twin issue
  is the next design round's input, and it needs its own UX journey
  plan before any dispatch chunks it (AGENTS §7 — new user-visible
  verbs).

## 13. Operator questions (RULED 2026-12-12 — the Part II acceptance gate)

All seven questions were answered with the recommended defaults by
the operator on 2026-12-12 (issue #807 comment; see the "Operator
rulings (2026-12-12)" block at the top). The answers below are
recorded in place; nothing was amended.

1. **Scope split** — **RULED: YES.** This dispatch implements the
   read/echo twins only
   (ledger rows 1–17 + supersessions); the mutation-shaped cells
   (rows 30–39: the converts, occurrence dismiss/snooze, walk/planner
   verbs, `due_today`, `track_toggle`, `default_preset`) move to a new
   `backlog:` issue as their own design round (**#1842**) —
   they are not read-only twins (each needs armed-confirm/receipt
   design; the converts are the no-post-commit-undo composite class),
   and bundling them would triple this dispatch's design surface.
2. **The GUI-only waivers** — **RULED: ACCEPTED.** Rows 21–29 record
   census rulings
   (GUI-only-by-shape per the round-9 sweep §4 letter: pure
   interaction state — overlay/menu/navigation affordances with no
   persisted effect a CLI front could honestly carry); the sweep
   named this letter and no
   journey depends on any of them (the T-24 evidence row).
3. **`tasks show` grammar** — **RULED: the `tasks show <selector>`
   subcommand**
   (the `journal show` precedent, cli.rs:1865) rather than a
   `tasks list --task <selector>` mode —
   the projection is per-entity detail, the family's list verb stays
   the board inventory, and the selector grammar is identical either
   way.
4. **`review` as a new top-level read group** — **RULED: the new
   group** — `review status` +
   `review stats` (US-7), not folding into `journal`
   (which owns reflection entries) or `export` — `journal` records
   entries and does not aggregate (the
   census RW-4 evidence), and `export` is the byte-format family
   (D-T15), not a live-state read.
5. **`timers occurrences` scope** — **RULED: both anchor kinds**
   (reminder- AND
   standalone-alarm-anchored rows), matching the alarm window's
   D-P11 shapes — the twin must mirror the
   surface's exact row set (TA-4's cell) or the census conversion
   would be dishonest.
6. **`boards roster` includes archived boards** — **RULED: INCLUDE,
   flagged per row**
   (archived boards stay commandable, census board.archive evidence),
   matching the settings roster's "every live board once" plus the
   honest flag (it costs one field;
   omitting it hides commandable boards from scripts).
7. **Part II acceptance** — **RULED: ACCEPTED (2026-12-12).** The
   embedded UX journey plan (Part II) is the ACCEPTED origin of
   record for all seven chunks.

## Part II — UX journey plan: CLI read-only twins (#807 read half)

- **Date**: 2026-12-07
- **Kind**: UX journey plan — user stories, journeys, flows, wiring
  contract for the CLI read-only twin family (the #807 read/echo
  cells). No implementation decisions beyond the command contract;
  this part is the `scripts/ux-coverage.sh` contract for the whole
  dispatch (the parser anchors below are its sections).
- **Origin**: #807 (T-24); the triage report §3 T-24 row; the round-9
  sweep §1/§4; this dispatch plan §2–§4.
- **Status**: **ACCEPTED (2026-12-12)** — the operator answered §13
  (question 7, with the defaults); the journeys below expressed the
  RECOMMENDED options, which are exactly what was ruled.
- **Surfaces touched**: the CLI only (`crates/taskboard-app/src/cli.rs`,
  `src/commands/*`, `tests/cli/*`); no slint surface changes.
- **Platform scope**: the CLI is platform-neutral (terminal); no kiosk
  gating applies (kiosk gates the GUI surfaces; the CLI answers the
  same engine regardless of frontend).

## 2. Capability × surface matrix

| Capability | Board | TaskDetail | Today | Review | Settings | Capture | CLI |
|---|---|---|---|---|---|---|---|
| task.open | E (card click) | E (self) | E (row activation) | R-8 (scoping) | R-8 (scoping) | E (palette jump) | E (`tasks show` — the echo twin, US-1) |
| task.badges_display | E (card chips) | U (TF-3 — GUI work, not this dispatch) | E (card chips) | R-8 (scoping) | R-8 (scoping) | R-8 (scoping) | E (`tasks show` fields, US-1) |
| task.due_phrase_display | E (due chip) | E (due row) | E (due chip) | R-8 (scoping) | R-8 (scoping) | R-8 (scoping) | E (`tasks show` due fields + canonical phrase forms, US-1) |
| task.track_total_display | E (running badge) | E (tracked-total row) | E (day summary) | R-8 (scoping) | R-8 (scoping) | R-8 (scoping) | E (task leg rides `tasks show`; the today leg is covered by `track status` — R-5) |
| stack.count_display | E (count badge) | R-6 (scoping) | R-6 (scoping) | R-6 (scoping) | R-6 (scoping) | R-6 (scoping) | E (`tasks list` stack headers carry the live count, US-2) |
| task.recur_display | E (card badge) | E (pattern echo) | E (card badge) | R-8 (scoping) | R-8 (scoping) | R-8 (scoping) | E (`tasks show` series rule, US-1) |
| task.recur_preview | R-8 (scoping) | E (in-editor echo) | R-8 (scoping) | R-8 (scoping) | R-8 (scoping) | R-8 (scoping) | E (`tasks repeat --preview`, US-3) |
| settings.facts_display | R-8 (scoping) | R-8 (scoping) | R-8 (scoping) | R-8 (scoping) | E (the facts inventory) | R-8 (scoping) | E (`config facts`, US-4) |
| settings.env_override_display | R-8 (scoping) | R-8 (scoping) | R-8 (scoping) | R-8 (scoping) | E (per-row badge) | R-8 (scoping) | E (`config facts` env flag, US-4) |
| settings.env_lock_captions | R-8 (scoping) | R-8 (scoping) | R-8 (scoping) | R-8 (scoping) | E (Files row captions) | R-8 (scoping) | E (`config facts` env flag, US-4) |
| board.roster_display | R-8 (scoping) | R-8 (scoping) | R-8 (scoping) | R-8 (scoping) | E (files roster) | R-8 (scoping) | E (`boards roster`, US-5) |
| connection.roster_display | R-8 (scoping) | R-8 (scoping) | R-8 (scoping) | R-8 (scoping) | E (connections roster) | R-8 (scoping) | E (`boards roster` attribution, US-5) |
| alarm.window_display | R-8 (scoping) | R-8 (scoping) | R-8 (scoping) | R-8 (scoping) | R-8 (scoping) | R-8 (scoping) | E (`timers occurrences`, US-6) |
| review.ledger_display | R-8 (scoping) | R-8 (scoping) | R-8 (scoping) | E (the ledger) | R-8 (scoping) | R-8 (scoping) | E (`review stats`, US-7) |
| review.stats_display | R-8 (scoping) | R-8 (scoping) | R-8 (scoping) | E (stat sections) | R-8 (scoping) | R-8 (scoping) | E (`review stats`, US-7) |
| review.walk_preview | R-8 (scoping) | R-8 (scoping) | E (preview card) | R-8 (scoping) | R-8 (scoping) | R-8 (scoping) | E (`review status`, US-7) |
| palette.results_display | R-2 (scoping) | R-2 (scoping) | R-2 (scoping) | R-2 (scoping) | R-2 (scoping) | R-2 (scoping) | D (pre-existing `find` — R-2, supersession) |
| capture.quick | E (global chord) | E (global chord) | E (global chord) | E (global chord) | E (global chord) | E (overlay open) | R-1 (the commit twin is `capture`; the open half waives) |
| capture.dismiss / capture.hint_display | R-1 (scoping) | R-1 (scoping) | R-1 (scoping) | R-1 (scoping) | R-1 (scoping) | E (overlay lifecycle) | R-1 (GUI-only-by-shape) |
| app.menu / app.focus_toggle | E (global) | E (global) | E (global) | E (global) | E (global) | E (global) | R-1 (GUI-only-by-shape) |
| palette.jump / nav.item_walk | E (palette / walk) | E (palette / walk) | E (walk) | R-1 (scoping) | R-1 (scoping) | E (palette) | R-1 (GUI-only-by-shape) |
| task.back | R-1 (scoping) | E (back affordance) | R-1 (scoping) | R-1 (scoping) | R-1 (scoping) | R-1 (scoping) | R-1 (GUI-only-by-shape) |
| stack.resize | E (divider drag) | R-1 (scoping) | R-1 (scoping) | R-1 (scoping) | R-1 (scoping) | R-1 (scoping) | R-1 (GUI-only-by-shape) |
| task.track_entries_open | R-4 (scoping) | E (entries overlay) | R-4 (scoping) | R-4 (scoping) | R-4 (scoping) | R-4 (scoping) | D (pre-existing `track list --task` — R-4) |
| habit.convert_to_series | R-1 on GUI cells per census; CLI cell | R-7 (M-class deferral) | E (convert submenu) | R-7 (scoping) | R-7 (scoping) | R-7 (scoping) | R-7 (mutation-twin deferral) |
| task.recur_convert_to_habit | E (context menu) | E (recur row) | E (menu rows) | R-7 (scoping) | R-7 (scoping) | R-7 (scoping) | R-7 (mutation-twin deferral) |
| task.due_today | R-7 (scoping) | R-7 (scoping) | E (re-commit verb) | R-7 (scoping) | R-7 (scoping) | R-7 (scoping) | R-7 (mutation-twin deferral) |
| alarm.dismiss / alarm.snooze / notification.dismiss / notification.snooze | R-7 (scoping) | R-7 (scoping) | R-7 (scoping) | R-7 (scoping) | R-7 (scoping) | R-7 (scoping) | R-7 (mutation-twin deferral) |
| review.open / plan.open / RW-2 walk + planner verbs | R-7 (scoping) | R-7 (scoping) | R-7 (scoping) | E (the overlays' verbs) | R-7 (scoping) | R-7 (scoping) | R-7 (mutation-twin deferral) |

**Rulings** (every deliberate absence):

| ID | Ruling | Reason | Home |
|---|---|---|---|
| R-1 | capture.dismiss, capture.hint_display, capture.quick (interactive-open half), app.menu, app.focus_toggle, palette.jump, nav.item_walk, task.back, stack.resize, notification.open stay GUI-only | Pure interaction state — overlay/menu/navigation affordances with no persisted effect a CLI front could honestly carry; the round-9 sweep §4 letter ("a CLI front would be onerous-to-meaningless") | census rulings (chunk 7) + #807 comment |
| R-2 | palette.results_display converts to D (pre-existing) | `find`/`search` is the ranked-results twin (census: "`find` output is the CLI slice's row") | census supersession note (chunk 7) |
| R-3 | capture.quick's commit half converts (census already records the twin) | `capture <title>` commits directly; the census records it on capture.commit | census supersession note (chunk 7) |
| R-4 | task.track_entries_open converts to D (pre-existing) | `track list --task` (cli.rs:1452) carries the data twin | census supersession note (chunk 7) |
| R-5 | task.track_total_display's Today leg converts | `track status` prints the tracked-today total (cli.rs:1449-1453 doc); the task-detail leg rides `tasks show` (US-1) | census supersession note (chunk 7) |
| R-6 | stack.count_display converts via the `tasks list` count segment | counts are list output (the census's own words); chunk 1 adds the text-lane count | chunk 1 + census conversion (chunk 7) |
| R-7 | the mutation-shaped cells (ledger rows 30-39) defer to the mutation-twin backlog issue | they are not read-only twins; each needs armed-confirm/receipt design (the converts are the no-post-commit-undo composite class) | the mutation-twin issue #1842 |
| R-8 | non-CLI cells citing scoping keep the census's own rulings (R-Pattern scoping, TF-3's GUI cell) | this journey plan rules CLI cells only; the GUI columns restate the census's recorded cells verbatim | the census (unchanged) |

## 3. User stories

### US-1 — Inspect one task's full state from the terminal

- **Story**: As a script author I want `taskboard tasks show <task>`
  to print one task's whole stored state (badges, due, series, labels,
  tracking) so that I can inspect and chain on task facts without the
  GUI.
- **Platforms**: desktop (CLI is frontend-neutral)
- **Entry points**: CLI `taskboard tasks show <selector>` (uuid |
  unique ≥8-char prefix | exact title)
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given a decorated task When `tasks show` Then the projection
    carries each badge fact typed — verified by journey test.

### US-2 — Read per-stack task counts

- **Story**: As a script author I want `taskboard tasks list` stack
  headers to carry the live-task count so that board shape is
  scriptable without counting rows myself.
- **Platforms**: desktop
- **Entry points**: CLI `taskboard tasks list`
- **Priority**: P2
- **Acceptance**:
  - AC-1: Given a two-stack board When `tasks list` Then each stack
    header carries that stack's live count in canonical digit form —
    verified by render test.

### US-3 — Preview a recurring series' upcoming occurrences

- **Story**: As a planner I want `taskboard tasks repeat <task>
  --preview` to print the series' projected occurrences without
  mutating anything so that I can verify a rule before committing it.
- **Platforms**: desktop
- **Entry points**: CLI `taskboard tasks repeat <task> --preview`
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given a repeating task When `--preview` Then the bounded
    occurrence list prints and the state is byte-identical after —
    verified by journey test.

### US-4 — Read the settings facts inventory

- **Story**: As an operator I want `taskboard config facts` to print
  the secret-free effective-settings inventory with apply and
  env-locked badges so that I can audit a machine's configuration from
  a shell.
- **Platforms**: desktop
- **Entry points**: CLI `taskboard config facts`
- **Priority**: P2
- **Acceptance**:
  - AC-1: Given an env-overridden key When `config facts` Then that
    key's row carries the env-locked flag typed — verified by journey
    test.

### US-5 — Read the local board/connection roster

- **Story**: As an operator I want `taskboard boards roster` to print
  every live board once with its sync channel attribution so that I
  can audit bindings from a shell.
- **Platforms**: desktop
- **Entry points**: CLI `taskboard boards roster`
- **Priority**: P2
- **Acceptance**:
  - AC-1: Given two boards, one bound When `boards roster` Then both
    appear once each with the bound one attributed — verified by
    journey test.

### US-6 — List the alarm window's awaiting occurrences

- **Story**: As a script author I want `taskboard timers occurrences`
  to print the alarm window's awaiting rows (reminder and standalone
  anchors) so that automation can see what would alarm without
  opening the window.
- **Platforms**: desktop
- **Entry points**: CLI `taskboard timers occurrences`
- **Priority**: P2
- **Acceptance**:
  - AC-1: Given a future reminder When `timers occurrences` Then the
    row appears and a second read is byte-identical with no journal
    growth — verified by journey test.

### US-7 — Read the review aggregates

- **Story**: As a reviewer I want `taskboard review status` and
  `taskboard review stats` to print the review-due state and the
  effort-calibration aggregates so that the review view's facts are
  scriptable.
- **Platforms**: desktop
- **Entry points**: CLI `taskboard review status`, CLI `taskboard
  review stats`
- **Priority**: P2
- **Acceptance**:
  - AC-1: Given a recorded day reflection When `review status` Then
    the current cadence window reads reviewed — verified by journey
    test.

## 4. Journey specs

### US-1 — tasks show

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-1/S1 | terminal — `tasks show <selector>` | run the verb with a live task's selector | none — pure read off the published snapshot | the projection renders (identity, badges, due, series, labels, tracking), exit 0 | unknown or tombstoned selector: the typed unknown-task refusal, exit 1 |
| US-1/S2 | terminal — same-title collision | run the verb with an ambiguous title | none — pure read | the typed ambiguous-selector refusal listing `title - uuid` candidates | exit 1; the full uuid disambiguates |
| US-1/S3 | terminal — `--json` lane | run with `--json` | none — pure read | exactly one JSON line with typed fields (labels array, canonical level names, kebab due_marker or null, rule object or null) | a state that cannot project is the typed refusal, exit 1 — never a partial line |
| US-1/S4 | terminal — non-repeating, untracked task | run the verb | none — pure read | rule, tracking and due fields render as their honest nulls/empty set, exit 0 | none — the empty facts are the success shape |

### US-2 — tasks list counts

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-2/S1 | terminal — `tasks list` | run the verb on a two-stack board | none — pure read | each stack header carries its live count in digit form, exit 0 | none — an empty stack renders count 0 honestly |
| US-2/S2 | terminal — no live board | run the verb | none — pure read | the typed no-board refusal, exit 1 | create/bind a board first |

### US-3 — tasks repeat --preview

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-3/S1 | terminal — `tasks repeat <task> --preview` | run the verb on a repeating task | none — pure read | the rule's projection plus the bounded occurrence list; state byte-identical after | exit 0 |
| US-3/S2 | terminal — rule-less task | run the verb with `--preview` | none — pure read | the typed no-series refusal, exit 1 | set a rule first (`tasks repeat` mutation modes) |
| US-3/S3 | terminal — conflicting flags | run `tasks repeat <task> --preview --daily` | none — clap refuses at the parse boundary | the clap usage error, exit 2 | drop the mutation flags |

### US-4 — config facts

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-4/S1 | terminal — `config facts` | run the verb | none — file-authoritative read (the config print lane) | the fact rows render (dotted key, secret-free value, apply badge), exit 0 | none — an invalid config still exits 0 with validity in the payload |
| US-4/S2 | terminal — env-locked key | set a TASKBOARD_* override, run the verb | none — pure read | the overridden key's row carries the env-locked flag typed | clear the env to clear the flag |
| US-4/S3 | terminal — `--json` lane | run with `--json` | none — pure read | one JSON line; rows carry key/value/apply/env fields typed | none beyond S1's posture |

### US-5 — boards roster

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-5/S1 | terminal — `boards roster` | run the verb on a two-board install (one bound) | none — pure read off the published snapshot | one row per live board; the bound board carries its channel attribution; archived flagged; exit 0 | none — the honest empty roster is a success shape |
| US-5/S2 | terminal — standalone install | run the verb | none — pure read | the typed standalone note names the board-local posture; exit 0 | connect to gain the attribution facts |
| US-5/S3 | terminal — `--json` lane | run with `--json` | none — pure read | one JSON line; rows carry id/title/archived/channel fields typed | none beyond S1's posture |

### US-6 — timers occurrences

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-6/S1 | terminal — `timers occurrences` | run the verb with a future reminder anchored | none — display-only read of the alarm-window rows | the reminder-anchored row renders (label, fire instant, insistence); exit 0 | none — the typed empty set is a success shape |
| US-6/S2 | terminal — empty awaiting set | run the verb with nothing due | none — display-only read | the typed empty payload, exit 0 | none |
| US-6/S3 | terminal — display-only invariant | run the verb twice | none — display-only read | the second read is byte-identical and the journal is unchanged | a state change between reads is the typed finding, never a silent ack |

### US-7 — review status + stats

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-7/S1 | terminal — `review status` | run the verb with a recorded day reflection | none — pure read | the current cadence window renders reviewed (the walk-preview card's facts), exit 0 | the un-reviewed window renders due honestly |
| US-7/S2 | terminal — `review stats` | run the verb with tracked entries and estimates | none — pure read | the 7/30-day window aggregates render as typed fields (estimated/actual/gap), exit 0 | none — typed empties are success shapes |
| US-7/S3 | terminal — empty history | run both verbs on a fresh install | none — pure read | the typed empty states (no fabricated percentages), exit 0 | record entries and track time to fill the windows |

## 5. Interaction flows

Single-surface CLI reads only — every journey is entry point →
dispatch_line/`*_on` seam → projection → exit code, with the escape
column's typed refusals as the only branch. No multi-surface flow
exists; mermaid diagrams would restate the §4 tables one-to-one and
are deliberately omitted.

## 6. Wiring inventory

| ID | Surface file | Widget | Callback | Adapter seam | ActionId | Commands | Row addressing | Journey steps | Test |
|---|---|---|---|---|---|---|---|---|---|
| W-1 | crates/taskboard-app/src/cli.rs | — | — | — | — | — | — | pure read; dispatches nothing (US-1/S1, US-1/S2) | crates/taskboard-app/tests/cli/cli_tasks_show.rs::us1_s1_show_projects_the_decorated_task crates/taskboard-app/tests/cli/cli_tasks_show.rs::us1_s2_ambiguous_title_refuses_with_candidate_rows |
| W-2 | crates/taskboard-app/src/commands/tasks.rs | — | — | — | — | — | — | pure read; the show_on seam reads the published snapshot (US-1/S3) | crates/taskboard-app/tests/cli/cli_tasks_show.rs::us1_s3_show_json_is_one_typed_line |
| W-3 | crates/taskboard-app/src/commands/output.rs | — | — | — | — | — | — | pure read; the projection is app-owned serde (US-1/S4) | crates/taskboard-app/tests/cli/cli_tasks_show.rs::us1_s4_show_of_a_bare_task_renders_honest_nulls |
| W-4 | crates/taskboard-app/src/commands/tasks.rs | — | — | — | — | — | — | pure read; the text-lane count segment (US-2/S1, US-2/S2) | crates/taskboard-app/tests/cli/cli_output.rs::us2_s1_stack_headers_carry_the_live_count crates/taskboard-app/tests/cli/cli_tasks_show.rs::us2_s2_list_without_a_board_refuses_typed |
| W-5 | crates/taskboard-app/src/cli.rs | — | — | — | — | — | — | pure read; the preview mode conflicts at the clap boundary (US-3/S1, US-3/S2, US-3/S3) | crates/taskboard-app/tests/cli/cli_repeat.rs::us3_s1_preview_lists_the_bounded_occurrences crates/taskboard-app/tests/cli/cli_repeat.rs::us3_s2_preview_of_a_rule_less_task_refuses_typed crates/taskboard-app/tests/cli/cli_repeat.rs::us3_s3_preview_conflicts_are_clap_usage_errors |
| W-6 | crates/taskboard-app/src/commands/config.rs | — | — | — | — | — | — | file-authoritative read; dispatches nothing (US-4/S1, US-4/S2, US-4/S3) | crates/taskboard-app/tests/cli/cli_config_facts.rs::us4_s1_facts_rows_carry_key_value_apply crates/taskboard-app/tests/cli/cli_config_facts.rs::us4_s2_env_overridden_row_carries_the_env_flag crates/taskboard-app/tests/cli/cli_config_facts.rs::us4_s3_facts_json_is_one_typed_line |
| W-7 | crates/taskboard-app/src/commands/boards.rs | — | — | — | — | — | — | pure read; one producer for the roster fold (US-5/S1, US-5/S2, US-5/S3) | crates/taskboard-app/tests/cli/cli_boards_roster.rs::us5_s1_roster_lists_each_live_board_once_attributed crates/taskboard-app/tests/cli/cli_boards_roster.rs::us5_s2_standalone_roster_exits_zero_with_the_typed_note crates/taskboard-app/tests/cli/cli_boards_roster.rs::us5_s3_roster_json_is_one_typed_line |
| W-8 | crates/taskboard-app/src/commands/timers.rs | — | — | — | — | — | — | display-only read; never records a delivery (US-6/S1, US-6/S2, US-6/S3) | crates/taskboard-app/tests/cli/cli_timers.rs::us6_s1_occurrences_lists_the_awaiting_rows crates/taskboard-app/tests/cli/cli_timers.rs::us6_s2_empty_awaiting_set_is_a_typed_empty crates/taskboard-app/tests/cli/cli_timers.rs::us6_s3_second_read_is_identical_and_the_journal_untouched |
| W-9 | crates/taskboard-app/src/commands/mod.rs | — | — | — | — | — | — | the new group joins the IpcOrLocal lane; dispatches nothing (US-7/S1, US-7/S2) | crates/taskboard-app/tests/cli/cli_review_stats.rs::us7_s1_status_reflects_a_recorded_day_reflection crates/taskboard-app/tests/cli/cli_review_stats.rs::us7_s2_stats_carry_the_window_aggregates |
| W-10 | crates/taskboard-app/src/commands/review.rs | — | — | — | — | — | — | pure read; typed empty states (US-7/S3) | crates/taskboard-app/tests/cli/cli_review_stats.rs::us7_s3_empty_history_renders_typed_empties |
| W-11 | crates/taskboard-app/src/commands/output.rs | — | — | — | — | — | — | the review projections are app-owned serde views (US-7/S2, US-7/S3) | crates/taskboard-app/tests/cli/cli_review_stats.rs::us7_s2_stats_carry_the_window_aggregates crates/taskboard-app/tests/cli/cli_review_stats.rs::us7_s3_empty_history_renders_typed_empties |

## 7. Command-contract delta

| Kind | Name | Payload sketch | Journeys |
|---|---|---|---|
| Cli | TasksCmd::Show | positional task selector; the global --json flag applies; no new engine command | US-1 |
| Cli | tasks list count segment | text-lane only; StackGroup JSON unchanged (count derives from the tasks array) | US-2 |
| Cli | RepeatArgs::preview | conflicts with daily/weekly/monthly/off/pause/resume/every_weeks/until/count at the clap boundary | US-3 |
| Cli | ConfigCmd::Facts | no flags; file-authoritative (the print/path Local lane); secret-free rows with apply + env flags | US-4 |
| Cli | BoardsCmd::Roster | no flags (the single-install roster); rows carry id/title/archived/channel | US-5 |
| Cli | TimersCmd::Occurrences | no flags; display-only rows (anchor kind, label, fire instant, insistence) | US-6 |
| Cli | Command::Review with ReviewCmd::Status and ReviewCmd::Stats | new top-level read group; IpcOrLocal lane; typed empty states | US-7 |

(No `StateCommand`, `UiRequest`, or `ActionId` delta exists — the
whole dispatch is clap-side over existing engine state; that is the
§4.2 law and the reason every W-row's Commands cell is `—`.)

## 8. Verification plan

- **At plan time (2026-12-12, the rulings-recording pass)**:
  `scripts/ux-coverage.sh .artifacts/plans/2026-12-07-cli-read-only-twins-dispatch-plan.md --root <worktree>` (no
  `--gate`) reads **checks: 55, FOUND: 19, MISSING: 36,
  AMBIGUOUS: 0, BOUND: 0, INVENTORY-MISS: 0, WAIVED: 0,
  UNNOMINATED: 0**. The 36 MISSING rows are the journey-test and
  matrix rows whose evidence tests belong to chunks 1–6 and are not
  yet written — the expected pre-dispatch steady state (chunk 1's
  stage 2 begins turning its rows FOUND/BOUND); the 19 FOUND rows
  are the R-1..R-8 ruling reasons and the W-1..W-11 no-commands
  reasons. Zero UNNOMINATED/AMBIGUOUS/INVENTORY-MISS.
- **Test-root**: `crates/taskboard-app/tests` (this file's front-matter
  line nominates it; all W-row nominations are root-relative paths).
- **Journey tests** (step-ID-named): the W-1..W-11 Test cells —
  `cli_tasks_show.rs`, `cli_output.rs`, `cli_repeat.rs`,
  `cli_config_facts.rs`, `cli_boards_roster.rs`, `cli_timers.rs`,
  `cli_review_stats.rs`.
- **Seam tests**: the per-verb exit-code rows join
  `tests/cli/cli_exit_codes.rs` (the #1230 table law); the relay rows
  join `tests/cli/cli_ipc.rs` where the family already has one.
- **Fold/presentation tests**: enum/field assertions on the typed
  projections (`serde_json::Value` structural checks), never label
  text; the rendered-text exception is canonical data forms in
  `render_text_*` fns (the cli_output.rs:123 shape).
- **Kiosk gates**: none — the CLI has no kiosk posture (the kiosk
  gates bind GUI affordances; the census's CLI column is
  platform-neutral).
- **Steady state per chunk** (the gate's honest expectation, per
  docs/agent_dispatch.org §5): after chunk N's stage 2, exactly that
  chunk's W-rows and stories read FOUND/BOUND and every other
  chunk's rows read MISSING (not yet built); after chunk 7, the whole
  Part II gate is green — zero MISSING, zero UNNOMINATED, zero
  AMBIGUOUS. A parse error (exit 2) at any point is this plan's
  defect, never the code's.
- **Manual**: whether the human-lane text renders *read well* is the
  stage-3 walkthrough's judgment call (the six-heuristic pass over
  the touched verbs), not a test.

## 9. Definition of done

- [ ] `scripts/ux-coverage.sh .artifacts/plans/2026-12-07-cli-read-only-twins-dispatch-plan.md --gate` exits 0 with all W-rows FOUND/BOUND (after chunk 7)
- [ ] Every P1 story's journey completes end-to-end including escapes (US-1, US-3)
- [ ] Walkthrough protocol executed at stage 3 per chunk; findings resolved or homed
- [ ] All matrix absences carry rulings (R-1..R-8); the census converted (chunk 7)
- [ ] Non-goals filed as backlog issues (the mutation-twin issue; §12)
