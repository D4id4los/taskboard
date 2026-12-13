# [Plan] Chunk 2 — `tasks repeat --preview` (the RC-4 CLI preview twin, #807)

- **Date**: 2026-12-13
- **Kind**: TDD-first chunk plan — stage 1 of the three-stage dispatch
  for chunk 2 of the CLI read-only twins round. No code in this
  commit.
- **Origin**: dispatch plan
  `.artifacts/plans/2026-12-07-cli-read-only-twins-dispatch-plan.md`
  §6 (chunk 2) + Part II US-3 + W-5 (ACCEPTED 2026-12-12, the
  operator's §13 rulings); ledger row 8 (`task.recur_preview`, RC-4);
  census `docs/ux-surface-census.org` `task.recur_preview` rows
  (TaskDetail "D — in-editor live echo `recur-editor.slint:54-57`";
  CLI cell "U (RC-4)"); backlog #807. Chunk 1 (`tasks show` +
  `tasks list` counts) has landed (PR #1872) — its idioms
  (`show_on` pure-read seam, `TaskShowView`, the shared
  `recur_rule_receipt` fold extracted in
  `commands/repeat.rs::recur_rule_receipt`) are this chunk's
  exemplars.
- **Status**: PLANNED (all questions resolved with recorded decisions
  below; no deviations from the dispatch plan — see §D).
- **Branch / worktree**: `feat/cli-twin-recur-preview` in
  `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-feat-cli-twin-recur-preview`
  (already created on `origin/main` 13853102).
- **Test-root**: `crates/taskboard-app/tests` (the dispatch plan's
  front-matter nomination).

## 1. Scope (what chunk 2 delivers)

A `--preview` flag on `RepeatArgs` (`crates/taskboard-app/src/cli.rs`,
`RepeatArgs` at :903 with the pattern group `RepeatModeFlags` at
:849): a pure-read projection mode of the existing `tasks repeat`
verb that prints the resolved rule's upcoming occurrences **without
dispatching any `StateCommand`** — the CLI twin of the recur editor's
in-editor live echo (`recur-editor.slint:54-57`, the GUI half the
census records as D).

- **In scope**: the clap flag + conflicts; the collapse split; the
  pure-read `preview_on` seam; the `RecurPreviewView` projection; the
  text render; one JSON line; the typed rule-less refusal; the test
  catalogue (§6); the #1230 exit-code row (§7).
- **Non-goals** (dispatch plan §6): no new subcommand; no mutation;
  no preview of a rule-less task (typed refusal instead); no new
  engine command or wire variant (`Request::Exec` relays the argv —
  dispatch plan §2 routing law); no census edits and no #807
  annotation (chunk 7 owns both); no goldens touched (dispatch plan
  §3: "Goldens: none").

## 2. Decisions (each recorded, none open)

### D1 — the clap conflicts for `--preview` (decision: group-id conflict, spelled on the flag)

`--preview` joins `RepeatArgs` as a bare `bool` flag carrying

```rust
#[arg(long, conflicts_with_all = ["repeat-mode", "every_weeks", "until", "count"])]
pub preview: bool,
```

The `repeat-mode` group id is the single conflict spelling — clap
resolves a conflict against a group id against every member
(`daily`/`weekly`/`monthly`/`off`/`pause`/`resume`), which is exactly
the dispatch plan §6 contract list plus the bounds family. The group
stays `required = true` (cli.rs:849): clap's validator removes a
requirement that a present, conflicting argument knocks out, so
`--preview` alone parses while any mode/bound flag beside `--preview`
is a usage error. This mirrors the house group-conflict law
(`TaskEditFlags` group comment, cli.rs:2111-2118; the bounds already
`requires = "repeat-mode"` on the same group id, cli.rs:920/928). The
conflicts are clap-enforced — exit 2 at the parse boundary; no
runtime string compare anywhere (dispatch plan §4.4). `collapse`
(`commands/repeat.rs::collapse`) gains a `preview` guard first: when
`args.preview` is set it returns a new
`RepeatInvocation::Preview { task }` (the exhaustive match arms gain
one variant — no wildcard).

*Recorded reason*: enumerating all nine member ids on `--preview`
instead of the group id would drift the day a mode flag is added; the
group id is the identity the file already documents ("clap-enforced
by the `repeat-mode` arg group", cli.rs:846-847). If stage 2 finds
clap 4's required-group + conflict interaction refuses `--preview`
alone (a usage error on the legal spelling), the fallback is
`required = false` on the group plus `requires = "repeat-mode"` on
each bound and an explicit `group(required)` semantics via
`ArgGroup::required` off — but the first spelling is the plan of
record, and a fallback flip is a recorded deviation in the stage-2
report, never a silent rewrite.

### D2 — the deterministic occurrence bound (decision: fixed `PREVIEW_OCCURRENCES = 5`, stop-early on `Until`)

The preview lists **at most 5** upcoming members, computed by the
domain's own fold — no wall-clock-open iteration, no user override:

- first member = `next_occurrence(rule, task, day, now).date`
  (`taskboard-domain/src/recur.rs:1315`) — the exact law the badge,
  the repeat receipt and `tasks show` already speak (one behaviour,
  one implementation);
- subsequent members = repeatedly
  `lift_to_live(rule, next_after(&pattern, anchor, prev))`
  (`recur.rs:957`, `recur.rs:1040`) from the previous member, pushing
  while the count is under the bound;
- an `Until` bound stops the fold early (`cand > until` ⇒ stop) —
  the list ends honestly before the series does;
- a `Count` bound is **not** projected into the list: the engine
  evaluates it from completion history (the schedule-truth law,
  `recur.rs:1292-1295` — "the badge shows schedule truth, not quota
  state"), and the dispatch contract already makes `--preview`
  conflict with `--count` (D1); the receipt's `bound` text form
  (`count N`) still names the quota so the human lane stays honest.

*Recorded reason*: a fixed bound is deterministic by construction and
matches the dispatch plan's "bounded occurrence list" and Part II
US-3 AC-1; a `--count-overrides` flag would (a) contradict the
accepted §7 contract row ("conflicts with … count"), (b) put a quota
semantic into a schedule projection, and (c) need its own clap
grammar for no demonstrated use. The constant is a named
`pub(crate) const PREVIEW_OCCURRENCES: usize = 5;` in
`commands/repeat.rs` with a doc comment stating the determinism law —
a stage-2 agent may tune the value only with a recorded reason.

### D3 — the projection type (decision: a new app-owned `RecurPreviewView` embedding the shared `RecurRuleReceipt`)

```rust
/// The `tasks repeat --preview` projection (US-3, chunk-2 D3): the
/// resolved rule in the shared `RecurRuleReceipt` shape plus the
/// bounded upcoming members. App-owned serde — never the domain's
/// shapes.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct RecurPreviewView {
    /// The task's local uuid.
    pub task_id: String,
    /// The task's title.
    pub task_title: String,
    /// The resolved rule (the shared fold; `paused_until` rides it).
    pub rule: RecurRuleReceipt,
    /// The bounded upcoming members, ascending, ≤
    /// `PREVIEW_OCCURRENCES`; `rule.next` (when `Some`) is the first.
    pub occurrences: Vec<chrono::NaiveDate>,
}
```

*Recorded reason*: `RecurRuleReceipt` (output.rs:878-895) is the
projection `tasks show` and the repeat receipt already share through
`recur_rule_receipt` (repeat.rs:334, "one projection, two frontends;
a second spelling of the fold would drift") — the preview embeds it
verbatim so there is still one fold. Extending `RecurRuleReceipt`
itself with `occurrences` was rejected: `tasks show` and the mutation
receipt would then carry an always-empty `occurrences` array — a
dishonest field under the honest-nulls law (output.rs TaskShowView
doc, :1247-1252). The view lives in `commands/output.rs` next to the
receipt, serde-derived, never the domain's shapes (dispatch plan
§4.3).

### D4 — the rule-less refusal class (decision: a new typed `CommandError::TaskNotRecurring`)

No existing variant names a series' absence (`UnknownTask` names the
selector, `TaskDone` names liveness; the engine's own rule-less
rejection only surfaces on `PauseSeries`, which the preview never
dispatches). New variant in `commands/mod.rs`'s `CommandError`:

```rust
/// The `--preview` target carries no recurring rule — there is
/// nothing to project (US-3/S2).
#[error("the task does not repeat")]
TaskNotRecurring {
    /// The rejected selector, verbatim.
    selector: String,
},
```

with `error_kind()` ⇒ `"task-not-recurring"` (mod.rs:654 table).
`matches!`-able and `error_kind`-typed exactly like its neighbours
(`TaskDone`, mod.rs:695). The preview path resolves the task with the
existing `resolve_task` classes first (`UnknownTask` /
`AmbiguousTask` keep their shapes), then checks `task.recur.is_some()`
on a live task — done heads get the same refusal (a done head's rule
is schedule history, not upcoming truth; the mutation path's
`TaskDone` guard, repeat.rs:307-310, is the analogue and `--preview`
is read-only, so it reports `task-not-recurring`, not `task-done`).

*Recorded reason*: reusing an existing class (e.g. `UnknownTask`)
would blur the selector-vs-state distinction the error-kind table
keeps crisp, and a silent success-with-empty-list would violate the
typed-refusal posture (Part II US-3/S2 names "the typed no-series
refusal, exit 1").

### D5 — paused-series preview semantics (decision: preview the live (post-pause) members; `paused_until` rides the projection and the text lane names the pause)

`lift_to_live` composes over the pause (#506's live-member lift,
`recur.rs:1330-1333` and :1040): every listed member is a genuinely
live member, never a pause-covered date. Honesty about the pause
itself comes free: `RecurRuleReceipt.paused_until` (output.rs:892-894)
rides D3's embedded rule, and `render_text_preview` appends the same
" — paused through {d}" phrase `render_text_repeat` uses
(repeat.rs:388-391). A paused series therefore previews as: rule with
`paused_until` set, occurrences = the first post-pause members. No
new phrase, no second spelling of the pause fact.

### D6 — routing and the pure-read posture (decision: inherit the family's `IpcOrLocal` lane; `preview_on` is the `&crate::App` seam)

`TasksCmd::Repeat` already rides `IpcOrLocal` (mod.rs routing, the
entity-family arm) — a flag-level addition inherits the lane with no
`route_for_ipc` change (dispatch plan §4.5). The read path:

- `preview_on(app: &crate::App, task: &str) ->
  Result<RecurPreviewView, CommandError>` — loads
  `app.engine.shared_state()`, resolves, projects with a single
  captured `Utc::now()` (the single-read capture law, output.rs
  task_show_view doc :1295-1300) and `app.config.resolved_day_calendar()`.
  It dispatches **nothing** — a `StateCommand` send anywhere in the
  path is a stage-3 finding (dispatch plan §4.2).
- one-shot lane: `preview(config, store, task)` over
  `with_core` (the repeat.rs:183 wrapper shape);
- session lane: `preview_line(app, io, task)` via `emit_result`
  (repeat.rs:419-425 shape);
- the dispatch arms: in `dispatch_line`'s `TasksCmd::Repeat` arm
  (mod.rs:2714) and the one-shot tier's mirror, the arm checks
  `args.preview` (through the collapsed
  `RepeatInvocation::Preview`) and routes to the preview fns instead
  of `repeat_on`/`repeat`.
- text lane: `render_text_preview(&RecurPreviewView) -> String` —
  the receipt sentence reused (`render_text_repeat`'s Some-arm
  grammar) plus the bounded members as ISO dates; UX text, never
  asserted (AGENTS §5).

## 3. Sequencing / TDD order (stage 2 implements in this order)

1. Tests first: `us3_s2` + `us3_s3` (the refusal and the clap
   conflicts — both red before any production change: the flag does
   not parse yet, so `us3_s3`'s *negative* legs and `us3_s2`'s
   missing flag are the TDD starting point), then `us3_s1` + the two
   supplemental tests.
2. Production: `CommandError::TaskNotRecurring` + `error_kind` row →
   `RepeatArgs::preview` + the D1 conflicts + the
   `RepeatInvocation::Preview` collapse arm → `RecurPreviewView` +
   `render_text_preview` → `preview_on`/`preview`/`preview_line` +
   the two dispatch arms.
3. The #1230 exit-code row (§7) and the pre-existing-suite re-run
   (§8).

Every commit standalone (rebase-merge hygiene, AGENTS §8): the
sequence below in §7 is ordered so each commit builds and its hooks
pass on its own.

## 4. Fixtures & clock discipline

- Harness: the `cli_repeat.rs` P-series shape (the file's own doc,
  :1-8): hermetic standalone tempdir db per test
  (`common::standalone_config` + `forbidden_store` + `tempdir`), the
  `seed` helper (:25-36) for board → stack → task.
- Clock law (AGENTS §5 2026-11-06; dispatch plan §4.7): every
  fixture anchors rule dates **relative to a captured
  `Utc::now()`** — the anchor date is `now`'s window-date (the same
  capture the assertions read back, mirroring
  `cli_tasks_show.rs::seed_decorated_task` :119-145 which returns
  `(now, …)`). Assertions are structural/self-consistent:
  occurrence count ≤ `PREVIEW_OCCURRENCES`, strictly ascending,
  `occurrences[0] == rule.next` when `next` is `Some`, the
  `pattern`/`bound` text forms equal the rule's canonical forms —
  never a pinned calendar date, never a free sleep. The one
  date-literal exception: an `Until`-bound leg anchors the bound
  date relative to the captured now and asserts only the structural
  stop (members all ≤ the bound; count < the unbounded leg's).
- The byte-identical-after invariant (US-3 AC-1): run the preview
  twice, assert the two JSON lines equal; assert the task's rule is
  unchanged via a `tasks show` projection compared to the
  pre-preview one; the journal-untouched leg uses the same shape
  `us6_s3` will (a second read equals the first) — no journal-length
  text or internal state poking.

## 5. Test catalogue (names fixed by the dispatch plan W-5 cell; plus two supplemental legs)

| Test (`tests/cli/cli_repeat.rs`) | Journey | One behavior |
|---|---|---|
| `us3_s1_preview_lists_the_bounded_occurrences` | US-3/S1 | a daily-rule task previews: exit 0, JSON `occurrences` non-empty, len ≤ 5, ascending, `occurrences[0] == rule.next`; a second preview is byte-identical and the `tasks show` rule is unchanged (pure read) |
| `us3_s2_preview_of_a_rule_less_task_refuses_typed` | US-3/S2 | a plain task: exit 1, `error_kind == "task-not-recurring"` (typed, `matches!`-able class), state untouched |
| `us3_s3_preview_conflicts_are_clap_usage_errors` | US-3/S3 | `Cli::try_parse_from(["taskboard","tasks","repeat","t","--preview","--daily"])` (and `--preview --off`, `--preview --count 3`) all Err — clap refuses at the parse boundary (exit 2 class), no boot occurs |
| `preview_of_a_paused_series_lists_live_members_and_names_the_pause` (supplemental) | D5 | a paused series previews only post-pause members; `paused_until` is `Some` in the projection |
| `preview_json_is_one_typed_line` (supplemental) | §4.3 | `--json` emits exactly one stdout line; fields typed (`occurrences` array of ISO dates, `rule` object with `series`/`pattern`/`bound`/`next`/`paused_until`) |

Plus one row in `tests/cli/cli_exit_codes.rs` (§7). Assert structural
facts only: `serde_json::Value` field checks, typed exit codes,
`error_kind` strings — no message/label text (AGENTS §5; the
rendered-text exception is unused here; the canonical *data forms*
(`pattern`/`bound` text forms, ISO dates) are typed projections, not
render assertions).

## 6. Exit-code rows (#1230 table, `tests/cli/cli_exit_codes.rs`)

| Invocation | Code | Class |
|---|---|---|
| `tasks repeat <task> --preview` on a repeating task | 0 | success receipt (`run_core` contract) |
| `tasks repeat <task> --preview` on a rule-less task | 1 | `CommandError::TaskNotRecurring` via `report_to` |
| `tasks repeat <task> --preview --daily` | 2 | clap usage error (parse boundary) |

The exit-2 row drives the real parse (the file's existing
`Cli::try_parse_from` idiom, :11) — no boot needed.

## 7. Commit sequence (each standalone; stage 2 executes)

1. `test(app): us3_s3 pins the preview clap conflicts` — the parse
   tests (red: the flag does not exist).
2. `feat(app): tasks repeat --preview parses as a pure-read mode` —
   the clap flag + conflicts + the collapse `Preview` arm (makes
   commit 1 green; no behaviour behind it yet beyond the parse).
3. `feat(app): the recur preview pure read and its typed refusal` —
   `TaskNotRecurring`, `RecurPreviewView`, the fold, the seams, the
   dispatch arms; `us3_s1`/`us3_s2` + the two supplemental tests
   green.
4. `test(app): the #1230 exit-code rows for recur preview` — the
   exit-code table rows.

(Bodies state the behaviour and cite this plan; no
duplicate-subject fixups — AGENTS §8.)

## 8. Gates & evidence stage 2 must carry

- Pre-commit hooks (automatic, memory-gated clippy —
  `CARGO_TARGET_DIR=/var/tmp/taskboard-target/feat-cli-twin-recur-preview`
  in the agent worktree) on every commit.
- Fast gate:
  `scripts/run-quality-gates.sh cargo nextest run --workspace`
  (background + poll per the long-command discipline; the stage-2
  prompt restates it verbatim). Suites that must stay green and
  **unweakened**: `tests/cli/cli_repeat.rs` (the receipt/mutation
  rows), `tests/cli/cli_tasks_json.rs`, `tests/cli/cli_output.rs`,
  `tests/cli/cli_exit_codes.rs`, `tests/cli/cli_tasks_show.rs`,
  `tests/cli/cli_ipc.rs`, `tests/cli/cli_standalone.rs`.
- UX gate:
  `scripts/ux-coverage.sh .artifacts/plans/2026-12-07-cli-read-only-twins-dispatch-plan.md --gate`
  — **W-5 + US-3 rows read FOUND/BOUND; every other chunk's rows
  stay MISSING** (the stated per-chunk steady state, Part II §8).
  The W-5 test-cell paths this chunk lands (workspace-root-relative,
  exactly as the dispatch plan's wiring row nominates):
  - `crates/taskboard-app/tests/cli/cli_repeat.rs::us3_s1_preview_lists_the_bounded_occurrences`
  - `crates/taskboard-app/tests/cli/cli_repeat.rs::us3_s2_preview_of_a_rule_less_task_refuses_typed`
  - `crates/taskboard-app/tests/cli/cli_repeat.rs::us3_s3_preview_conflicts_are_clap_usage_errors`
- Stage-3 evidence: the post-rebase diff, the fast-gate result, the
  ux-coverage verdict lines for W-5/US-3, and the walkthrough
  protocol (docs/ux_planning.org) over US-3 (the P1 story this
  chunk owns) — four questions per step, then the six-heuristic pass
  over `tasks repeat --preview`; BLOCKER/MAJOR fixed on the branch,
  MINOR as `backlog:` issues.

## 9. Risks

- **R1 — clap required-group × conflict interaction (D1's fallback
  clause)**: if clap 4 refuses `--preview` alone because the
  `repeat-mode` group is `required = true`, the recorded fallback is
  the group `required = false` + `requires = "repeat-mode"` on the
  bounds + an explicit empty-invocation refusal in `collapse`
  (typed, exit 2 via a clap-level `value_parser`-independent path or
  a `CommandError`-free clap error) — flagged as a deviation in the
  stage-2 report, never silent. `us3_s3`'s legs and the bare
  `tasks repeat <task>` usage-error leg (already pinned by the
  existing suite) catch either outcome.
- **R2 — `Until`-bound + pause composition in the fold**: the
  mid-pause lift over a stale reference is subtle (`recur.rs`
  #506 composition); mitigated by reusing `next_occurrence` for the
  first member verbatim and `lift_to_live` for the rest — no
  hand-rolled second fold. A domain-side gap discovered here is
  out-of-scope → `backlog:` issue, never an app-layer fork of the
  law.
- **R3 — concurrent chunks touching `output.rs`** (chunks 3-6 add
  projections there too): disjoint struct regions; rebase dance
  resolves at most trivially (AGENTS §8).

## 10. Estimated diff size

Small, as the dispatch plan sizes chunk 2 (S): roughly **+230 / -15
lines** across `cli.rs` (~25), `commands/repeat.rs` (~110 incl. the
fold and the collapse arm), `commands/output.rs` (~30),
`commands/mod.rs` (~20: the variant + kind row + dispatch arms),
`tests/cli/cli_repeat.rs` (~140), `tests/cli/cli_exit_codes.rs`
(~30). No new files except none — all edits land in existing files
(no new `.rs` file, so no fresh SPDX-header decision; the touched
files carry their existing headers).

## 11. Deviations from the dispatch plan

None. Every §6 non-goal is respected; the only judgment calls the
dispatch plan left open (D1's conflict spelling, D2's bound value,
D3's type shape, D4's new variant) are the ones Prompt 2.1 directs
this plan to settle, and each carries a recorded reason.
