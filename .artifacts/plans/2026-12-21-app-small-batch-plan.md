# [Plan] The app-crate small batch — `parse_cli` consolidation (#2124) and the `dispatch_line` future shape (#2128)

- **Date**: 2026-12-21
- **Kind**: stage-1 chunk plan (three-stage protocol, `docs/agent_dispatch.org`) — two
  Stage-1 low-tier issues, both in `crates/taskboard-app`, one branch, one PR.
- **Branch / worktree**: `fix/app-small-batch-2026-12-21` /
  `../taskboard-WT-fix-app-small-batch-2026-12-21` (base: `origin/main` at
  `1cf65246a` — already contains both prior batches these issues follow up on:
  the CLI low batch, PR #2130 / `949f6ecbf`, and the one-shot heap-boot batch,
  PR #2140 / #1899).
- **Merge class**: no pixel change, no CLI-output change, no REPL/IPC behaviour
  change, no UX surface change of any kind (no verb, badge, view, or setting —
  test/internal work only, so no UX journey plan is required per
  `docs/ux_planning.org`'s activation law, AGENTS §7). Merge on green.

## 1. Classification (binding)

| Issue | Labels | Verdict on `1cf65246a` | Evidence |
|---|---|---|---|
| #2124 `parse_cli` duplicated per CLI test binary | testing, p3 | **Real today, plan-able as chunk 1.** Exactly two copies of the `Command`-returning shim, **byte-identical including the doc comment** (verified: `sed -n '34,41p'` vs `sed -n '1241,1248p'`, `diff` empty). The rest of the shim family — 13 helpers across 9 files, all typed or group-narrowing (census §3a) — stays out of scope by the issue's own direction (different contracts, deliberate). | copies: `crates/taskboard-app/tests/cli/cli_tasks_show.rs:34-41`, `crates/taskboard-app/tests/cli/cli_repeat.rs:1241-1248`; typed variants kept: `tests/cli/cli_habits.rs:28`, `tests/cli/cli_pause_span.rs:26`, `tests/cli_habit_board.rs:25` (`-> HabitsInvocation`), `tests/cli/cli_journal.rs:38` (`-> ReflectionCmd`); narrowing: `tests/cli/cli_tasks_json.rs:25` (`-> Command`, Tasks-group-asserted) |
| #2128 `dispatch_line` has the one-shot dispatch's future-union shape | architecture, p3 | **Real today, plan-able as chunk 2.** The measurement #2128 asked for exists (5 504 bytes, recorded on the issue by the #1899 chunk's probe); this plan weighs the three directions honestly and decides one (§4b). Not a duplicate: #1899 deliberately did NOT touch `dispatch_line` (rust-small-batch plan §7a "Same-shape sibling … backlog #2128 owns its measurement … Its fix is NOT this chunk"). | `crates/taskboard-app/src/commands/mod.rs:2434-2604`; `CoreBoot`/`boot` law at `mod.rs:2130-2146` |

Neither issue is resolved on `main`; neither duplicates another open issue
(#1883/#1873 — the #2124 siblings named there — are already consolidated; the
typed `parse` variants are a recorded non-goal, §7).

## 2. Shared execution model (binding for stage 2 and stage 3)

**The CWD law**: the shell's cwd RESETS between commands. EVERY cargo (or
tree-reading) command starts
`cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-app-small-batch-2026-12-21 && …`
— no exceptions. The gate derives the per-branch build dir from the CURRENT
directory; run from the main checkout it silently builds the wrong tree. The
branch target dir is `/var/tmp/taskboard-target/fix-app-small-batch-2026-12-21`
(`scripts/target-dir-for-branch.sh` names it before the first gated run) and is
**COLD** — the first gated run pays the cold compile; expect minutes before the
first test output.

**Long-command discipline** *(binding for every chunk, every stage — full law:
`docs/agent_dispatch.org` §2; a subagent is killed after ~600 s without
observable activity)*:

1. *The coverage trio never runs inside a subagent*: the stage-2/stage-3 gate
   is the pre-commit hooks (fmt + clippy, automatic on every explicit commit,
   never `--no-verify`) plus the whole-suite run ONCE at the end as
   `scripts/run-quality-gates.sh cargo nextest run --workspace` (flock-safe,
   argument form only). The dispatcher runs the full AGENTS §10 suite between
   stage 2's landing and stage 3's ship; CI's Code Coverage check is the
   authoritative coverage oracle. NEVER the coverage trio locally.
2. *Stage 3's scope ends at PR-open*: rebase, review, fix, push, open the PR,
   report — no CI watch. The dispatcher owns `gh pr checks --watch`, the
   `mergeStateStatus CLEAN` verification, teardown, and at-merge issue
   closures. The DISPATCHER runs `scripts/worktree-doctor.sh` — never a stage
   agent.
3. *Any command expected over ~5 minutes runs backgrounded* with short
   interleaved polls and useful work between polls — and all landed work
   commits BEFORE any wait. *Flock deferral (#879)*: when the gate lock is
   contended and no other useful work remains, never block — commit all landed
   work, report "gate deferred: lock held by <holder>", and end the stage.
4. *Every cargo invocation routes through a gate*: never a bare `cargo`.
   Targeted runs (single-test filters, `cargo check`) use
   `scripts/memory-gate.sh <command…>`; whole-crate and whole-suite runs use
   `scripts/run-quality-gates.sh <command…>` (argument form only). ONE `-E`
   filter per invocation; binary selectors are separate arguments.
5. *Mutations only in dedicated mutation work* (operator ruling 2026-12-16):
   stage-2 and stage-3 agents never run `cargo mutants` — no shards, however
   small. No golden regen (`TASKBOARD_REGEN_GOLDENS=1` writes files); a golden
   diff is a STOP (§6). Never `--no-verify`; never push in stage 2; never
   touch `main`.
6. *Throwaway edits*: snapshot first (`git diff >
   /var/tmp/app-small-batch-<what>.patch`) and NEVER `git checkout -- <file>`
   while any live uncommitted work exists — commit (or stash after snapshot)
   before restoring a probe-touched file.
7. *SonarCloud's new-code duplication gate counts NEW Rust lines*: never paste
   a helper or a test leg to "make it local" — share it. Both chunks here are
   net-negative or flat on new lines (§3e, §4h).
8. *A newly failing test can be a production bug* (AGENTS §5): evaluate both
   sides; never weaken a correct test to pass. Flaky observation → comment on
   #1888, re-run, never change the test.
9. *Every stage, every agent*: out-of-scope findings become `backlog:` GitHub
   issues (or comments on existing ones) the moment they are discovered,
   without asking (AGENTS §7 standing authorization; search first with
   `gh issue list --search`). Full label set at filing: queue `backlog`; one
   or more category labels (architecture, refactoring, testing, performance,
   ui, dx, ci, security, documentation, bug, enhancement, accessibility,
   storage, sync, reliability, observability, scaling, design, chore); one
   priority `p1`/`p2`/`p3`; one effort `effort:low|medium|high`; one scope
   `scope:existing|scope:new`; existing labels only; body = summary plus a
   permalink to this plan. "No push" never means "no issues". List the
   numbers in the report.

**First step of the batch** (before chunk 1's edits): `git fetch origin
--prune && git rebase origin/main` — `main` may have moved past `1cf65246a`;
re-anchor every quoted line before editing (the anchors below carry base
line numbers, stated as such).

**Merge-class STOP conditions** (what would make this not merge-on-green):
any CLI-output delta in the app crate's handler suites (chunk 2 touches code
on the CLI/REPL/IPC-dispatched path and must be output-identical), any REPL
routing delta (`tests/core/repl.rs`), any IPC delta (`tests` covering
`src/ipc/server.rs`), any golden byte (§6).

## 3. Chunk 1 — #2124: one common home for the CLI tests' `parse_cli` (`test(app)`)

### 3a. The duplication today (measured, on `1cf65246a`)

Both copies live in MODULES of the merged `cli_tasks` binary
(`crates/taskboard-app/tests/cli_tasks.rs`, which declares the shared helpers
exactly once: `#[path = "common/mod.rs"] mod common;` at `cli_tasks.rs:16-17`;
members consume it via `use crate::common;`). The two members:

- `crates/taskboard-app/tests/cli/cli_tasks_show.rs:34-41` — doc comment at
  34, `fn parse_cli(argv: &[&str]) -> Command` at 35-40, trailing blank 41.
- `crates/taskboard-app/tests/cli/cli_repeat.rs:1241-1248` — doc comment at
  1241, fn at 1242-1247, trailing blank 1248.

Byte-identity (doc comment included) verified by extracting both 8-line
regions and diffing: identical. **No drift, no behavioural question — no
ruling needed.** Both bodies: build `["taskboard", …argv]`,
`Cli::try_parse_from`, unwrap the selected `Command`.

Call sites (all verified by grep; 7 per member, 14 total — every one must
compile **byte-identically** after this chunk):

- `cli_tasks_show.rs`: 268, 298, 342, 400, 452, 468, 496
- `cli_repeat.rs`: 1261, 1307, 1313, 1387, 1393, 1456, 1621

**The wider shim family (full census, `grep -rn "fn parse[a-z_]*("
crates/taskboard-app/tests/` minus `common/mod.rs`) — deliberately out of
scope.** 13 more helpers across 9 files, none a byte-twin of the generic
shim: typed-return shims (`cli_habits.rs:28`, `cli_pause_span.rs:26,38`,
`tests/cli_habit_board.rs:25` → `HabitsInvocation`/`RepeatInvocation`;
`cli_track.rs:40,51`, `cli_track_reopen.rs:27,39`, `it_restore_cli.rs:72,84`
→ `TrackInvocation`/`ExportQuery`/`LabelsCmd`; `cli_undo.rs:26`,
`it_undo_browse_cli.rs:27` → `TasksCmd`; `cli_journal.rs:38` →
`ReflectionCmd`, different parameter shape) and one group-narrowing shim
(`cli_tasks_json.rs:25` `parse_tasks -> Command`: same first three lines,
then `let Some(Command::Tasks { .. }) = command else { panic!(…) }` — a
different contract that *narrows*, not the general unwrap). Consolidating
those needs a generic-or-caller-closure design — the issue's recorded
non-goal, §7.

### 3b. The change (named files, the single home, the plumbing)

1. **The single home** — `crates/taskboard-app/tests/common/mod.rs`, beside
   `disk_config` (`common/mod.rs:369-375`), with the SAME doc comment (one
   copy from here on):

   ```rust
   /// Parses one `taskboard …` argv through the real clap surface.
   pub fn parse_cli(argv: &[&str]) -> taskboard_app::cli::Command {
       let mut cmdline = vec!["taskboard"];
       cmdline.extend_from_slice(argv);
       let cli = taskboard_app::cli::Cli::try_parse_from(&cmdline).expect("the argv parses");
       cli.command.expect("the argv selects a subcommand")
   }
   ```

   (fully-qualified paths inside `common/mod.rs` — that file imports from
   `taskboard_app::secrets` only, so no new top-of-file `use` lines are
   needed and no other shared fixture's import block moves. `common/mod.rs`
   carries module-level `#![allow(dead_code)]` (`:8`), so the other eleven
   binaries that compile `common` but don't call `parse_cli` stay
   warning-free — the established pattern, e.g. `booted_app`.)

2. **Delete both local copies** (`cli_tasks_show.rs:34-41` — doc through
   trailing blank; `cli_repeat.rs:1241-1248` likewise).

3. **Re-point the imports, not the call sites** — add `parse_cli` to each
   member's existing `use common::{…}` block, alphabetically between
   `one_json_line` and `session_pair`:
   `cli_tasks_show.rs:28-31` and `cli_repeat.rs:23-26` both become

   ```rust
   use common::{
       booted_app, disk_config, error_envelope, forbidden_store, one_json_line, parse_cli,
       session_pair, standalone_config, tempdir, vec_io,
   };
   ```

   All 14 call sites (§3a) stay byte-identical.

4. **Prune the imports the members no longer use** — the pre-commit clippy is
   the oracle; expected shape:
   - `cli_tasks_show.rs:14` `use taskboard_app::cli::{Cli, Command};` becomes
     fully unused (its only remaining uses were inside the deleted fn) —
     **delete the line**;
   - `cli_repeat.rs` still names `Command` (and/or `Cli`) widely elsewhere
     (~27 other matching lines) — prune exactly whichever of the two its
     remaining code no longer names, keeping the rest of the import line.
   No other file changes.

Net diff: ~−14 lines (two copies + the cli_tasks_show import line) and +7
(the shared fn) + 2 import tokens — **net-negative on new lines**; the
SonarCloud new-code duplication gate cannot trip on a single shared
definition.

### 3c. The pin

**No executable pin exists — stated plainly.** This is a move of an
unchanged helper: there is no behaviour that a RED-first test could see
before or after. The instruments are:

- **Structural census (fails before, passes after)**:
  `grep -rn "fn parse_cli" crates/taskboard-app/tests/` → **2 hits** before
  (the two copies), **exactly 1 hit after** (`tests/common/mod.rs`, `pub`).
  The census is a review-time grep, not a landed assertion.
- **Compile RED (trivial, self-evident)**: a wrong import spelling fails the
  build of the merged `cli_tasks` binary — nothing to demonstrate beyond the
  green build itself.
- **The green witness**: the existing suites that exercise all 14 call sites
  (`cli_tasks_show.rs`'s `tasks show`/`tasks list` journeys, `cli_repeat.rs`'s
  recur-preview legs — e.g. `shown_rule` at `cli_repeat.rs:1250-1271`) must
  run green UNTOUCHED. Any test edit in this chunk is a finding.

### 3d. Risk and exposure

No golden exposure — the goldens live only under
`crates/taskboard-ui-slint/tests/goldens/`; the app crate's CLI paths are not
golden-exposed. CLI text, exit codes, and REPL behaviour cannot change: the
helper's body is byte-identical, only its address moves; the test binaries'
runtime behaviour is unchanged (the shim runs inside test code, never in the
shipped binary). Proof the implementer runs: the whole affected binary green
(`scripts/run-quality-gates.sh cargo nextest run -p taskboard-app`) and
`git status --short` empty after the commit (no stray edits).

### 3e. Accept-list line deltas

None. `scripts/mutation-accepted.txt` pins production `file:line:col`
coordinates only (census on `1cf65246a`: 77 rows in
`crates/taskboard-ui-slint/src/presentation.rs`, 57 across
`crates/taskboard-domain/src/**`, 1 in
`crates/taskboard-storage-sqlite/src/rewind.rs` — **zero rows under
`crates/taskboard-app/**`**, and tests are never pinned). Record "no pinned
rows touched" in the commit body.

### 3f. Commit

```text
test(app): one common home for the CLI tests' parse_cli (#2124)

The Command-returning argv-parsing shim was copy-pasted byte-identically
into both members of the merged cli_tasks binary (cli_tasks_show.rs,
cli_repeat.rs; doc comment included — diff-verified). It lifts into
tests/common/mod.rs beside disk_config; both members import it through
their existing use-common block, so all 14 call sites are untouched. The
typed per-verb parse variants (HabitsInvocation, ReflectionCmd) stay
per-file by the issue's own direction: different return types, deliberate.
Structural census: fn parse_cli in tests/ 2 -> 1. No pinned accept-list
rows touched (none exist under crates/taskboard-app). No CLI output
change; no golden byte.

Closes #2124
```

## 4. Chunk 2 — #2128: `dispatch_line`'s future rides the heap (`refactor(app)`)

### 4a. The measured shape (read on `1cf65246a` — every child-future producer of `dispatch_line`)

`pub async fn dispatch_line(session: &(impl CoreSession + ?Sized), app:
&crate::App, command: Command, io: &mut CommandIo<'_>) -> u8`
(`crates/taskboard-app/src/commands/mod.rs:2434-2604`, doc 2423-2433,
`#[allow(clippy::too_many_lines)]` at 2433) is one large async fn whose
future unions a distinct child future per arm. The producers:

| Producer (`mod.rs`) | Arm | Kind |
|---|---|---|
| `run_remediation` inline await `:2468-2472` | `Unlock` | **inline child** |
| `boards_line` `:2490` | `Boards` | family future |
| `stacks_line` `:2491` | `Stacks` | family future |
| `labels_line` `:2492` | `Labels` | family future |
| `timers::timers_line` `:2501` | `Timers` | family future |
| `breaks::breaks_line` `:2505` | `Breaks` | family future |
| `track::track_line` `:2510` | `Track` | family future |
| `habits::habits_line` `:2520` | `Habits` | family future |
| `reflection::reflection_line` `:2523` | `Reflection` | family future |
| `capture::capture_on(...).await` inline in `emit_result` `:2584` | `Capture` | **inline child** |
| `tasks_line` `:2587` | `Tasks` | family future |
| `sync_line` `:2593` | `Sync` | family future |

(= 12 distinct child-future types. Futureless arms: the six intercepted
`unreachable!` arms `:2442-2455`, `Status` `:2480`, `Find` `:2493`, `Review`
`:2533`, `Export` `:2548-2581` — `track::export_line`/`export_pdf_line` are
sync, no `.await`.)

**Measurement on record** (the #1899 chunk's step-0 probe, commented on
#2128): `dispatch_line`'s future = **5 504 bytes** (debug profile, x86_64
Linux dev box, `RUST_MIN_STACK` unset), same tree as this batch's base. For
comparison, the one-shot `dispatch` future: 11 776 bytes **aborted**
`core/dispatch_routing.rs`'s end-to-end routing test with `fatal runtime
error: stack overflow` (SIGABRT) — the recorded historical runtime RED;
9 520 bytes after #1899's heap law, green. Do not re-run the abort; cite it.

**Poll contexts** (all verified): the REPL loop (`src/repl.rs`, 1 call
site), the daemon IPC server (`src/ipc/server.rs:682`, inside `run_argv` ←
`handle` ← `serve_connection` ← spawned at `:360`; the dispatcher task
spawned at `:231`), and the test tier (48 call sites across 12 test files:
cli_repeat ×9, cli_journal ×9, core/repl ×8, cli_tasks_show ×7,
cli_reminders ×4, cli_undo ×3, cli_track ×2, cli_timers ×2, cli_tasks_json
×2, cli_export_pdf ×1, cli_exit_codes ×1, cli_breaks ×1 — 49 total). The
spawned-task contexts prove the future is **`Send` today** (multi-thread
tokio spawn compiles), which is what makes the boxed alias of §4c compile
without any body change.

### 4b. The honest weighing (the three directions, as the issue and the dispatch framed them)

- **(a) Box the per-line arms the way #1899 boxed the one-shot arms.**
  Rejected. #1899's law worked because the boxing was pushed through ONE
  shared seam (`run_core`'s/`run_mutation`'s `body` closure type, `mod.rs:2156`,
  `:3243`) — an inline `async move` arm stopped type-checking. The line tier
  has **no such seam**: twelve arms call twelve differently-shaped family
  functions directly. Wrapping each call today (`boot_line(async move {
  boards_line(…).await })`) would shrink the union but add a
  not-compiler-enforced discipline — a new family inline-awaits and the union
  grows again, silently. Getting #1899-grade enforcement would require
  inventing a closure-generic `run_line` seam across heterogeneous
  signatures — exactly the machinery §2.1's A2–A4 stay-out clause excludes
  when simpler means suffice.
- **(c) Leave the shape, record the measurement (close as wont-fix with the
  number).** Rejected, with the reasoning stated. The size (5 504 B) IS
  comfortable today — under the 9 520 B the one-shot tier passes with, and
  far under the 11 776 B that aborted. But (c)'s own precondition — "no
  further arm growth is planned" — does not hold: the session tier grows
  with every new verb family (verbs are routinely added; `Capture` and
  `Review` are recent examples), each family adds one child future to this
  union, and the failure mode is a runtime stack abort in an unrelated test,
  not a compile error. (c)'s guard is a review-time census or nothing — a
  human-memory law, the "validate-and-forget" shape §2.1 rejects. With the
  fix costing one edit at one site (§4c), (c)'s only advantage is zero churn,
  and §2.1 rules churn out as a decision variable while the API is internal.
- **(b) A named type for the line-dispatch future — heap-resident by TYPE at
  the dispatcher boundary. ADOPTED.** One alias + one signature change at
  one site; every caller (all 49) compiles unchanged (`.await` on the
  returned future is source-identical); the union moves to the heap, so arm
  growth lands in a heap allocation instead of any stack frame — the
  stack-abort failure mode becomes structurally unreachable, which is the
  same "ceiling unreachable by type" class of law #1899 established for the
  one-shot tier. Direct precedent: `CoreBoot`/`boot` (`mod.rs:2130-2146`),
  merged yesterday as #2140. This is a plan-level type-shape decision within
  that standing law, not a new trait and not a concurrency-model change —
  the planner decides it here (§9 records the veto path).

### 4c. The design: the union moves to the heap at the dispatcher boundary

One alias beside `CoreBoot` + one signature change. The body — the entire
`match command { … }` — moves verbatim (modulo one indentation level) inside
a single `Box::pin(async move { … })` at the mint. In `mod.rs`:

1. **The alias** (place it directly after `boot`'s definition, `:2147`):

   ```rust
   /// The heap-resident session-line future. `dispatch_line`'s body
   /// unions one child future per verb family (twelve today) and still
   /// grows with every new family; the one-shot tier's stack-polled
   /// `dispatch` overflowed a routing test at a smaller union than that
   /// (#1899's recorded abort). The session tier parks the union on the
   /// heap BY TYPE: the dispatcher returns the box, so no arm's growth
   /// can reach a stack frame — the REPL loop, the IPC connection tasks,
   /// and the test tier all hold one handle and await it.
   type LineBoot<'a> = Pin<Box<dyn Future<Output = u8> + Send + 'a>>;
   ```

   (`Pin`/`Future` are already imported at `mod.rs:36`/`:38`. The lifetime
   parameter is what distinguishes it from `CoreBoot`: the line future
   borrows the session, the app, and the io sinks — it cannot be `'static`.)

2. **The signature** (`:2434`) — `async` disappears, the elided input
   lifetimes get a name, the return type is the alias:

   ```rust
   #[allow(clippy::too_many_lines)] // one arm per subcommand, kept flat for review
   pub fn dispatch_line<'a>(
       session: &'a (impl CoreSession + ?Sized),
       app: &'a crate::App,
       command: Command,
       io: &'a mut CommandIo<'_>,
   ) -> LineBoot<'a> {
       tracing::info!(?command, json = io.json, "session line");
       Box::pin(async move {
           match command {
               // …every arm VERBATIM from the current body…
           }
       })
   }
   ```

   Design notes the implementer must respect:
   - The `tracing::info!` line stays OUTSIDE the box (log at construction,
     before allocation). Semantic note: it moves from first-poll to
     call-time emission — unobservable, because all 49 call sites await
     immediately; no constructed-but-never-polled line dispatch exists.
   - The `#[allow(clippy::too_many_lines)]` attribute stays — the body's
     line count is unchanged and the attribute applies to the non-async fn
     the same way.
   - Spell the return type as the ALIAS, not the raw `Pin<Box<…>>` — the
     alias also keeps `clippy::type_complexity` quiet and carries the law
     comment's anchor.
   - **No minting helper.** #1899 needed `boot()` because 73 sites share one
     spelling; here there is exactly ONE construction site — a second fn
     would be speculative generality.
   - Every arm's awaits, ordering, and render calls are byte-identical. The
     only diff beyond the signature is one indentation level around the
     match.

**Effects**: all 49 call sites compile unchanged and get smaller futures of
their own (each caller's state drops ~5.4 KB of inline child to a 16-byte
handle — the compounding win #1899's plan called "wins twice"). One small
heap allocation per dispatched line (a user keystroke in the REPL, one IPC
request) — negligible against the kiosk budget, and the same cost class the
per-boot `CoreBoot` allocations already accepted.

**Why no size-budget assertion**: same ruling as #1899's §7c — a size pin
would assert an upper bound on success (AGENTS §5's no-quality-ceilings
litmus fails: a strictly better, smaller box could trip a stale budget), and
stack headroom is frame-layout- and profile-dependent while CI runs debug.
Here the law is stronger than a budget: the type itself removes the stack
from the equation.

### 4d. Step 0 — the measurement protocol (MANDATORY implementer steps; the planner ran no cargo)

The probe is a throwaway test — it NEVER lands; both numbers go into the
commit body. The planner's worktree was read-only (no cargo), so the
implementer produces every number.

1. **Pre-fix probe.** Drop this throwaway `#[test]` into
   `crates/taskboard-app/tests/core/repl.rs` (the fixtures it uses live in
   `tests/common`; chunk 1 has already landed the shared `parse_cli` this
   spellings uses — if chunk 2 ever runs first, inline the
   `Cli::try_parse_from` body instead):

   ```rust
   #[test]
   fn zz_throwaway_dispatch_line_future_size() {
       // The #1899 probe's shape: construct the future WITHOUT polling;
       // the async fn's future is one type for every command variant, so
       // one construction suffices. Deleted before commit; never lands.
       let rt = tokio::runtime::Builder::new_current_thread()
           .enable_all()
           .build()
           .expect("rt");
       rt.block_on(async {
           let dir = common::tempdir();
           let config = common::standalone_config(dir.path(), "probe.db");
           let app = common::booted_app(&config, dir.path()).await;
           let session = common::session_pair(&config);
           let mut out = Vec::new();
           let mut err = Vec::new();
           let mut io = common::vec_io(&mut out, &mut err);
           let fut = taskboard_app::commands::dispatch_line(
               &session,
               &app,
               common::parse_cli(&["--json", "tasks", "show", "probe"]),
               &mut io,
           );
           println!(
               "DIAG2128 dispatch_line future = {} bytes",
               std::mem::size_of_val(&fut)
           );
           drop(fut);
           app.shutdown().await;
       });
   }
   ```

   (If `tests/core/repl.rs` names `common` differently, adapt the paths —
   the file already builds session + app fixtures per the #2128 measurement
   comment.)

2. **Run it pre-fix**, gated:

   ```sh
   cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-app-small-batch-2026-12-21 && scripts/memory-gate.sh cargo nextest run -p taskboard-app -E 'test(zz_throwaway_dispatch_line_future_size)' --nocapture
   ```

   **Expected outcome: `DIAG2128 dispatch_line future = 5504 bytes`** — the
   number recorded on #2128, measured on this exact commit. A materially
   different number (>10% off) is a STOP: report it on #2128 and re-anchor
   §4a before editing anything.

3. **Land the change** (§4c), re-run the SAME probe command.
   **Expected outcome: `DIAG2128 dispatch_line future = 16 bytes`** — the
   `Pin<Box<dyn Future>>` handle (fat pointer: data pointer + vtable on
   x86_64). The heap allocation's size is deliberately NOT asserted
   anywhere: the union's byte size is no longer a stack-relevant fact.

4. **The compile-time RED demonstration** (§4e's pin, on the LANDED tree):
   snapshot first (`git diff > /var/tmp/app-small-batch-red.patch`; the tree
   must be clean of live work otherwise — commit lands first), make the
   throwaway edit of re-adding `async` to `dispatch_line` while keeping the
   alias return type, run
   `scripts/memory-gate.sh cargo check -p taskboard-app`, observe the
   mismatched-types failure (expected `LineBoot<'a>`, found the async fn's
   opaque return) — then restore the file byte-identically (from the
   snapshot / `git checkout -- crates/taskboard-app/src/commands/mod.rs`,
   which is safe only because the commit landed and the snapshot exists).

5. **Delete the probe test**; verify `git status --short` shows only the
   intended files; record BOTH numbers in the commit body (§4i).

### 4e. The pin

**No executable suite pin exists — stated plainly, and why that is correct
here.** The change is a pure type-shape move; no behaviour observable to a
test changes (§4g). The instruments:

- **The measurement probe (§4d) is the RED-first instrument**: 5 504 bytes
  before → 16 bytes after. It is evidence recorded in the commit body, NOT a
  landed assertion (AGENTS §5: a future-size ceiling would be a
  quality-ceiling assertion, and the number is profile-dependent).
- **The compile-time RED is the law's demonstration**: on the landed tree,
  re-adding `async` while returning `LineBoot<'a>` fails
  `cargo check -p taskboard-app` with mismatched types (§4d step 4). The
  signature itself forbids the old stack-resident shape from coming back.
- **The structural census (review-time grep, not landed)**:
  `grep -n "pub async fn dispatch_line" crates/taskboard-app/src/commands/mod.rs`
  → 1 hit before, **0 after**;
  `grep -n "pub fn dispatch_line"` → 1 hit after, returning `LineBoot`.
- **What stays guarding the shape after this chunk**: nothing needs to —
  that is the point of the type law. A new verb family grows the heap box,
  never a stack frame; the runtime-abort failure mode is gone by
  construction. Review's only obligation is that the body stays inside the
  single `Box::pin` mint (a future edit that re-inlines an arm into a new
  stack-polled sibling would be a new shape, visible in review by the census
  grep above).

### 4f. Verification (**to be measured by the implementer**)

```sh
cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-app-small-batch-2026-12-21 && scripts/run-quality-gates.sh cargo nextest run -p taskboard-app
```

Expected: the whole app suite green unchanged — the CLI handler suites pin
every verb's output, `tests/core/repl.rs` pins REPL routing, the IPC tests
pin the daemon path, `cli_exit_codes.rs` pins exit codes; only where the
future's state lives changes. Zero golden bytes; `git status --short` empty
after the commit.

### 4g. Risk and exposure

CLI text, exit codes, and REPL/IPC behaviour must be **byte-identical**: no
arm's awaits, ordering, or render changes; the output type `u8` is
unchanged; `Send`-ness is unchanged (the spawned IPC tasks prove it today).
The two semantic deltas are both unobservable (§4c's notes: the log line's
call-time emission; one small allocation per dispatched line). No golden
exposure — the app crate's CLI/REPL paths have no goldens (§3d). What the
implementer runs to prove it: §4f's whole-crate run, plus the final
batch-level suite (§5). A failure in any handler/REPL/IPC test after this
chunk is a production-shaped finding — evaluate the code change first
(AGENTS §5), never weaken the test.

### 4h. Accept-list line deltas

None. **Zero pinned rows under `crates/taskboard-app/**`** (census in §3e);
`src/commands/mod.rs` carries none. Record "no pinned rows touched" in the
commit body. (The dispatcher renumbers nothing.)

### 4i. Commit

```text
refactor(app): the session line dispatcher's future rides the heap (#2128)

dispatch_line's future unions one child future per verb family (twelve
today: the ten family *_line calls plus the inline Unlock run_remediation
and Capture capture_on awaits) and grows with every new family; the
one-shot tier's stack-polled dispatch aborted a routing test at a smaller
union (#1899's recorded 11776-byte abort). The session tier parks the
union on the heap by TYPE: LineBoot<'a> (Pin<Box<dyn Future<Output = u8>
+ Send + 'a>>, the lifetime-carrying sibling of CoreBoot — the line
future borrows session/app/io) becomes dispatch_line's return type, the
body rides one Box::pin at the single mint. All 49 call sites (REPL loop,
IPC server, test tier) compile unchanged. Measured: <pre-fix> ->
<post-fix> bytes (the post number is the box handle; the union's size is
no longer stack-relevant). No CLI output change; no pinned accept-list
rows touched (none exist under crates/taskboard-app).

Closes #2128
```

(both probe numbers fill the placeholders from §4d; the pre-fix number must
match the 5 504 recorded on #2128).

## 5. Commit shape (the batch)

Branch commit sequence, each commit standing alone (rebase-merge hygiene:

1. `docs(plan): the app-crate small batch (#2124 #2128)` — this file; the
   branch's FIRST commit. The planner leaves it UNCOMMITTED in the worktree
   (a dirty tree is never swept); stage 2 commits it verbatim before any
   other work.
2. Chunk 1 — #2124 (§3f). Test-only; file-disjoint from chunk 2; lands first
   because §4d's probe uses its shared `parse_cli`.
3. Chunk 2 — #2128 (§4i), including §4d's probe runs (never committed).

No commit may carry `--no-verify`; fmt + clippy run inside the pre-commit
hooks and are the per-commit evidence. Never a follow-up commit with a
duplicate subject — amend or reword before handoff.

## 6. Pixel / golden account

No golden, sidecar, or `manifest.toml` byte may change in any chunk — the
app crate has no goldens (they live under
`crates/taskboard-ui-slint/tests/goldens/`, untouched by both chunks'
file sets). After every chunk and before handoff:

```sh
cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-app-small-batch-2026-12-21 && git status --short crates/taskboard-ui-slint/tests/goldens/
```

must print nothing. A golden diff is a STOP — report it, never re-baseline.

## 7. Non-goals (batch level)

- No typed-`parse` consolidation (`cli_habits.rs:28`, `cli_pause_span.rs:26`,
  `tests/cli_habit_board.rs:25`, `cli_journal.rs:38` and the rest of the §3a
  census keep their per-file shims — different return types/contracts, the
  issue's own non-goal).
- No adoption of `common::parse_cli` beyond the two members:
  `cli_tasks_json.rs:25`'s `parse_tasks` keeps its Tasks-group-narrowing
  contract (it panics on non-Tasks argv — a different guarantee than the
  generic unwrap; folding it into the shared shim would weaken or split that
  contract) — minimal diff.
- No `run_line` seam, no per-family boxing, no re-split of `dispatch_line`
  (option (a) rejected in §4b; the flat one-arm-per-subcommand body stays —
  the `dispatch_line convention` comment at `mod.rs:2886` still names it).
- No size-budget assertion for any future (§4c's why).
- No one-shot-`dispatch` change of any kind (#1899's law stands as merged).
- No golden regen; no UX surface change; no `mutation-accepted.txt` edit (NO
  AGENT EVER EDITS THAT FILE; the dispatcher renumbers if ever needed —
  nothing needs it here, §3e/§4h).

## 8. Sibling lanes (verified 2026-12-21, read-only)

Four PRs open at planning time: #2141 (dev docs/scripts), #2117, #2107,
#2103 (all UI-crate). **None touches `crates/taskboard-app/**`** (verified
via `gh pr diff --name-only` per PR) — both chunks' file sets
(`crates/taskboard-app/tests/{common,cli}/**`,
`crates/taskboard-app/src/commands/mod.rs`) are conflict-free against every
in-flight lane. The three other agents on this box work in OTHER worktrees;
never touch their paths, never touch the main checkout
(`/home/viktoria/src/taskboard`) — its local `main` is stale; never read the
tree there.

## 9. Needs a ruling

**Nothing blocks dispatch.** The one borderline call is recorded with its
veto path, not gated:

- **#2128's direction (planner-decided, §4b): option (b)** — the dispatcher
  boundary returns `LineBoot<'a>`, the union parks on the heap. The planner
  judged this inside the standing #1899 type law (merged yesterday, same
  crate, same shape class), not a new trait or a concurrency-model change.
  If the operator prefers the zero-churn outcome, the honest alternative is
  the issue's own wont-fix-with-number: close #2128 citing the recorded
  5 504 bytes and the growth argument's rejection — in that case the
  dispatcher DROPS chunk 2 from the batch (chunk 1 dispatches
  unconditionally) and the plan's §4 stands as the record of why (c) was
  rejected. The dispatcher relabels nothing; #2128's labels already match
  either outcome.

## 10. Stage-2 prompt (paste-ready)

```text
You are the stage-2 IMPLEMENTATION agent for the app-crate small batch (branch fix/app-small-batch-2026-12-21) in the worktree /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-app-small-batch-2026-12-21. Sibling agents work in OTHER worktrees — never touch their paths; never touch the main checkout (/home/viktoria/src/taskboard), never main, never push, never open a PR.

0. FIRST COMMIT: the plan file is already in the worktree UNCOMMITTED (the planner left it so the dirty tree cannot be swept). Commit it first, verbatim, as the branch's first commit: docs(plan): the app-crate small batch (#2124 #2128). If the worktree is missing, recreate it on the branch (git fetch origin --prune; git worktree add -b fix/app-small-batch-2026-12-21 <path> origin/main — never `git worktree add <path> main`; if the branch name's PR already landed, work on fix/app-small-batch-2026-12-21-v2 per AGENTS §8). The DISPATCHER runs scripts/worktree-doctor.sh, not you — if the doctor has flagged the box, STOP and report. After committing the plan: git fetch origin --prune && git rebase origin/main, then re-anchor the plan's quoted line numbers before editing (the anchors carry base-commit line numbers, stated as such).

1. Read AGENTS.md, docs/testing_strategy.org (§6.1-6.2 clock discipline, §9 hard rules), docs/agent_dispatch.org, docs/coding_guidelines.org §2.1 (the type-driven policy chunk 2 applies), and the plan .artifacts/plans/2026-12-21-app-small-batch-plan.md in the worktree. Implement EXACTLY its §3 (chunk 1, #2124) then §4 (chunk 2, #2128). A deviation needs a recorded reason in the commit body.

2. THE CWD LAW: the shell's cwd RESETS between commands. EVERY command starts `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-app-small-batch-2026-12-21 && …`. Confirm `scripts/target-dir-for-branch.sh` names /var/tmp/taskboard-target/fix-app-small-batch-2026-12-21 before your first gated run. The target dir is COLD — the first gated build pays full compile.

3. GATE LAW: every cargo invocation routes through a wrapper — targeted runs (single -E filters, cargo check) as `scripts/memory-gate.sh <command…>`; whole-crate and the final whole-suite ONCE as `scripts/run-quality-gates.sh cargo nextest run --workspace` plus, through the same wrapper's argument form, `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --doc --workspace`, `cargo deny check`. NEVER a bare cargo, NEVER the coverage trio locally (CI's Code Coverage job is the oracle), NEVER `cargo mutants` (mutations live only in dedicated mutation work — operator ruling 2026-12-16), NEVER `--no-verify`, NEVER `TASKBOARD_REGEN_GOLDENS=1`. A newly failing test is a possible production bug first (AGENTS §5) — never weaken a correct test to pass; leave it failing and report if the fix is out of scope. Expected over ~5 minutes: background it with short polls, all landed work commits BEFORE any wait; when the gate lock is held and no useful work remains, commit everything, report "gate deferred: lock held by <holder>", end the stage.

4. Chunk 1 (#2124), plan §3b exactly: the shared fn into tests/common/mod.rs beside disk_config (byte-spelled in §3b.1), delete both copies (§3a's coordinates), fold parse_cli into both members' use-common blocks, prune what the pre-commit clippy flags (expected: cli_tasks_show.rs's whole `use taskboard_app::cli::{Cli, Command};` line). All 14 call sites byte-identical. NO test edit anywhere in this chunk. ONE standalone commit per §3f (subject verbatim, body records: the byte-identity verification, the census 2 -> 1, the accept-list record "no pinned rows touched", Closes #2124).

5. Chunk 2 (#2128), plan §4 in order: §4d step 1-2 FIRST (the throwaway probe, gated run, expect 5504 bytes — a materially different number is a STOP: report on #2128 and re-anchor before editing), then §4c's alias + signature + one Box::pin (every arm verbatim modulo indent; the tracing line stays outside the box; the too_many_lines allow stays; the return type spelled as the alias; NO minting helper), then §4d steps 3-5 (post-fix probe run, the compile-time RED demonstration with snapshot first — never `git checkout --` with live uncommitted work — then the probe DELETED, `git status --short` showing only intended files). ONE standalone commit per §4i (subject verbatim; body carries BOTH probe numbers — the pre number must match the 5504 on the issue — plus the accept-list record, Closes #2128). No executable pin lands; the probe never lands.

6. After the LAST commit, run the full gates ONCE from the worktree per item 3's spellings, backgrounded per §2.3's discipline. Zero golden bytes expected (plan §6): a golden diff is a STOP — report it, never re-baseline.

7. Known flake: it_restore_cli::us6_s2_nondelete_target_refuses_typed (#1888) — if you see it fail, comment on #1888 and re-run; never change the test.

8. Backlog issues: open/comment on `backlog:` GitHub issues autonomously for any out-of-scope finding (AGENTS §7 standing authorization) — search first (`gh issue list --search`), full label set at filing (queue backlog; category labels from the plan §2.9 list; one priority; one effort; one scope; existing labels only; body = summary + permalink to this plan). "No push" never means "no issues". List the numbers in your report.

Report: per-commit gate results (nextest summary lines), the two probe numbers, the RED demonstration outcome, any deviation from the plan and why, backlog issue numbers.
```

## 11. Stage-3 prompt (paste-ready)

```text
You are the stage-3 REVIEW agent for the app-crate small batch (branch fix/app-small-batch-2026-12-21) in the worktree /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-app-small-batch-2026-12-21. Your scope ENDS at PR-open: push, open the PR, report — the DISPATCHER owns CI watch, merge-state verification, teardown, and at-merge closures. Never merge, never touch main, never run scripts/worktree-doctor.sh (dispatcher-only).

1. Begin by rebasing: git fetch origin --prune, rebase the branch onto origin/main (AGENTS §8 rebase dance: drop already-merged duplicate commits, resolve only real conflicts, push --force-with-lease if history rewrote). Then read AGENTS.md, docs/testing_strategy.org §9, docs/agent_dispatch.org, docs/coding_guidelines.org §2.1, and the plan .artifacts/plans/2026-12-21-app-small-batch-plan.md; review the full branch diff versus the post-rebase base.

2. THE CWD LAW and the gate law (plan §2, restated): EVERY command starts with the worktree cd; targeted checks through `scripts/memory-gate.sh <command…>`; the full suite ONCE as `scripts/run-quality-gates.sh cargo nextest run --workspace` plus fmt/clippy/doc-test/deny through the same wrapper's argument form. NEVER the coverage trio, NEVER cargo mutants, NEVER --no-verify, NEVER a golden regen. Throwaway edits snapshot first; never `git checkout --` with live uncommitted work.

3. Functional focus — what could silently break:
   (a) the landed diff is EXACTLY the plan's three commits of §5 (plan + #2124 + #2128) — any other file, any test edit, any weakening is a finding; each commit standalone with its exact `Closes #N`; no `--no-verify` anywhere in the history;
   (b) chunk 1: exactly ONE `fn parse_cli` remains (grep crates/taskboard-app/tests/ — it must be `pub` in tests/common/mod.rs beside disk_config); the two member copies gone; both members' use-common blocks carry parse_cli; all 14 call sites byte-identical to the base (diff the call-site lines); the typed parse shims (cli_habits.rs:28, cli_pause_span.rs:26, cli_habit_board.rs:25, cli_journal.rs:38) UNTOUCHED; no test edited;
   (c) chunk 2: `pub async fn dispatch_line` is gone (`grep -n "pub async fn dispatch_line"` on src/commands/mod.rs = 0 hits); the fn returns LineBoot<'a> spelled as the alias, defined beside CoreBoot with the law comment; the body is one Box::pin(async move { match … }) with EVERY arm verbatim modulo indent (review with a whitespace-insensitive diff for semantics AND a strict diff for nothing-else-changed); the tracing::info! call is OUTSIDE the box; the too_many_lines allow survives; there is NO minting helper (a second fn beside boot/LineBoot is speculative generality — a finding); the throwaway probe test is NOT in the tree (`grep -rn "zz_throwaway" crates/` empty); the commit body carries BOTH measured numbers and the pre number matches the 5504 recorded on #2128; no size assertion landed anywhere in tests;
   (d) the batch's merge class holds: `git status --short crates/taskboard-ui-slint/tests/goldens/` empty; no CLI-output, REPL-routing, or IPC-behaviour delta can exist (no render or match-arm change — verify by the whitespace-insensitive arm diff in (c)).

4. Code-quality mandate: beyond functional review, evaluate (a) code quality: naming, comment discipline (comments state constraints, not narration), idiomatic use of the approved stack, no dead code or speculative generality, test quality per AGENTS §5; (b) the Single Responsibility Principle: the crate-role boundaries of AGENTS §2 are the SRP line — a boundary violation is an SRP violation; (c) a single level of abstraction per function body. The SonarCloud duplication gate counts NEW Rust lines — chunk 1's shared helper must be the only parse_cli definition (never a pasted copy). Findings are fixed on the branch (amend/reword — no duplicate-subject fixups).

5. Re-run the gates yourself per item 2; any failure is a finding. If you touch chunk code while fixing, re-run `scripts/run-quality-gates.sh cargo nextest run -p taskboard-app` before shipping.

6. Ship: push the branch, open the PR to main with gh (body: the two issues, the merge class — merge on green, zero golden bytes, the two probe numbers from §4i), and REPORT the URL. The dispatcher owns `gh pr checks --watch`, mergeStateStatus CLEAN, teardown, and at-merge issue closures. <main is branch-protected: the user merges on GitHub.>

7. Backlog issues: open/comment autonomously on out-of-scope findings (AGENTS §7 standing authorization; full label set, plan §2.9); list the numbers.

Report: verdict, findings (functional + mandate), what you fixed, PR URL. Never merge; never touch main; do not watch CI.
```

## 12. Completion bookkeeping

- Each chunk's commit closes exactly its issue (`Closes #N`); the dispatcher
  performs the at-merge closures in the batch's order: #2124, then #2128.
- The planner's pre-dispatch evidence is already on the issues: #2128
  carries the 5 504-byte measurement comment (posted by the #1899 chunk) and
  the #2140 context comment; nothing further needs posting before stage 2.
- **Deliberately not dispatched here**: the typed-`parse` consolidation and
  any wider adoption of `common::parse_cli` (§7 — both are the issue's own
  non-goals, no issues needed); a `run_line` seam would be new machinery
  only if a future shape demands it (file a `backlog:` issue then, don't
  pre-build).
- What opens next: nothing gated on this batch. The post-fix probe number
  (§4d step 3) lands in the #2128 commit body only; no report file is
  owed.
