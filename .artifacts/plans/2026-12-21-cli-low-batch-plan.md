# [Plan] The CLI low batch — three low-effort CLI issues (#1883, #1886, #1978)

- **Date**: 2026-12-21
- **Kind**: per-issue implementation plan for the three-issue CLI low
  batch (`fix/cli-low-batch-2026-12-21`): one branch, one PR, one
  standalone commit per issue, each closing its issue. #1883 and #1886
  are test-only chunks (no production change lands); #1978 lands one
  additive production arm (`error_detail()`). The throwaway production
  edits named below are PLANNER PROOF INSTRUMENTS (they bite-proof the
  pins) and were restored byte-identically; they never land.
- **Origin**: GitHub issues #1883, #1886, #1978 (all `p3` /
  `effort:low` / `backlog` / `scope:existing`; #1883, #1886 `testing`,
  #1978 `dx`), with the origin artefacts each chunk cites:
  `.artifacts/plans/2026-12-13-cli-twin-config-facts-plan.md` §3 (the
  shared-fixture law that minted `common::disk_config`) and §6 (the
  recorded decision that #1886 is a pre-existing gap left out of chunk
  3's diff); ADR 0009 (the `--json` envelope contract); the #1766
  chunk-5 plan (the placement refusal's shape). The batch shape
  follows the low-tier testing batch plan on `main`
  (`.artifacts/plans/2026-12-21-low-tier-testing-batch-plan.md`).
- **Status**: READY — every issue classified (§1), every change
  anchored on this head `18e15a0a2`, every pin proven by planner
  probes on this tree (§3–§5 carry the verbatim outputs; the tree is
  byte-identically restored, `git status --short` empty).

## 1. Classification (binding)

| Issue | Class | Reason |
|---|---|---|
| #1883 | **(A)** plan-able — pure consolidation | Measured on this tree (§3a): the three per-binary `disk_config` copies are statement-identical — the diff shows exactly one textual difference (the `standalone_config` call's path qualification) and type-spelling/doc-comment variance, no db-name, setup, or return-shape deltas. The canonical `common::disk_config` (`tests/common/mod.rs:369-376`) already exists and is consumed by `cli_config_facts.rs`; the chunk deletes the three copies and widens three import lists. Zero call-site edits. |
| #1886 | **(A)** plan-able — GREEN-today gap pin | Measured on this tree (§4a): `cli_exit_codes.rs` carries no `config` family row; the decodes-but-invalid posture's view is owned by the core layer (`tests/core/config.rs:300` `c10_config_print_reports_validity_in_the_payload`, driving `config::print` directly), but the CLI *dispatch receipt* (the `config::handle` Print arm's exit-0, `commands/config.rs:1326-1332`) is unpinned. No existing test pins `config print` on an invalid config at the CLI layer (the duplicate check, §4a). The row is GREEN by design — the RED condition is the named throwaway bite, run by the planner (§4c). |
| #1978 | **(A)** plan-able — the additive JSON arm is the core | Measured on this tree (§5a): the refusal carries `habit`/`board` in the wrapped domain variant (`commands/mod.rs:1189-1191`, `crates/taskboard-domain/src/command.rs:231-243`), `error_detail()` has no arm (falls to `_ => None`, `commands/mod.rs:898`), and today's envelope is verbatim `{"error":{"kind":"habit-board-not-live"}}` — the `detail` key absent (planner probe E, §5e). The Display half is DECLINED with recorded reasons (§5c). |

No class-(B) (already-covered), class-(C) (design STOP), or class-(D)
(not effort:low) verdicts. Commit order **#1883 → #1886 → #1978**
(#1886's import list edits ride on #1883's consolidation; #1978 is
independent of both but lands last so the PR's review reads test-only
commits first).

## 2. Shared execution model (binding for stage 2 and stage 3)

**Long-command discipline** *(binding for every chunk, every stage —
full law: `docs/agent_dispatch.org` §2)*: a subagent is killed after
~600s without observable activity, so long silent commands kill
working agents.

1. *The coverage trio never runs inside a subagent*: the stage-2/stage-3
   gate is the pre-commit hooks (automatic) plus targeted gated nextest
   runs (§8's exact invocations, ~seconds warm). The dispatcher runs
   the full AGENTS §10 suite between stage 2's landing and stage 3's
   ship (`scripts/run-quality-gates.sh cargo nextest run --workspace`,
   flock-safe, ~4–6 min warm); CI's Code Coverage check is the
   authoritative coverage oracle.
2. *Stage 3's scope ends at PR-open*: rebase, review, fix, push, open
   the PR, report — no CI watch. The dispatcher owns
   `gh pr checks --watch`, the `mergeStateStatus CLEAN` verification,
   teardown, and at-merge issue closures.
3. *Any command expected over ~5 minutes runs backgrounded* with short
   interleaved polls and useful work between polls — and all landed
   work commits BEFORE any wait. *Flock deferral (#879)*: when the gate
   lock is contended and no other useful work remains, never block —
   commit all landed work, report "gate deferred: lock held by
   <holder>", and end the stage.
4. *THE CWD LAW*: the shell's cwd RESETS between commands. EVERY cargo
   (and `git commit`) command starts
   `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-cli-low-batch-2026-12-21 && …`
   — no exceptions; the gate derives the per-branch build dir from the
   CURRENT directory, and a command run elsewhere builds the wrong tree
   into another checkout's `./target` (this has happened). The branch
   target dir is
   `/var/tmp/taskboard-target/fix-cli-low-batch-2026-12-21` (warm from
   the planner probes).
5. *Every cargo invocation routes through the memory gate*: never a
   bare `cargo` — `scripts/memory-gate.sh <command…>` for targeted
   runs, `scripts/run-quality-gates.sh <command…>` for the full suite.
   Never the coverage trio, never `cargo mutants` (operator ruling
   2026-12-16: stage-2 and stage-3 agents never run mutants, no shards
   however small). Never `--no-verify`; never push in stage 2; never
   touch `main`. Foreground runs take a ten-minute timeout and repeat
   the same command on timeout — the sibling lanes hold the gate lock
   intermittently; never start background pollers.
6. *Dispatcher stage-exit verification*: before stage 3, the dispatcher
   verifies stage 2's landed state in the worktree (commits present,
   tree clean, gate evidence re-runnable).
7. *Every stage, every agent*: out-of-scope findings become `backlog:`
   GitHub issues (or comments on existing ones) the moment they are
   discovered, without asking (AGENTS §7 standing authorization).
   #2124 was filed this way at planning (§9).

**Merge class**: merge-on-green (#1883/#1886 test-only; #1978 one
additive arm on an existing typed surface — no operator design gate;
the UX classification is §11).

## 3. Chunk 1 — #1883: `disk_config` consolidates onto `tests/common`

### 3a. The gap, measured on this tree

The issue's measure-first order, executed. The three copies'
bodies, extracted and diffed (`diff` exit codes in evidence):

- `crates/taskboard-app/tests/cli/cli_exit_codes.rs:34-40` (doc
  `:30-33`) — calls `common::standalone_config(dir, db)` (qualified).
- `crates/taskboard-app/tests/cli/cli_tasks_show.rs:46-52` (doc
  `:42-45`) — calls `standalone_config(dir, db)` (bare).
- `crates/taskboard-app/tests/cli/cli_repeat.rs:1252-1259` (doc
  `:1249-1251`) — calls `standalone_config(dir, db)` (bare).
- Canonical: `crates/taskboard-app/tests/common/mod.rs:369-376`
  (`pub fn disk_config`, `#[must_use]`), already consumed by
  `cli_config_facts.rs` (import `:20`, call sites `:117, :165, :216,
  :258, :283, :313`).

```text
$ diff cli_exit_codes.body cli_tasks_show.body
2c2
<     let config = common::standalone_config(dir, db);
---
>     let config = standalone_config(dir, db);
$ diff cli_exit_codes.body cli_repeat.body
2c2
<     let config = common::standalone_config(dir, db);
---
>     let config = standalone_config(dir, db);
$ diff cli_tasks_show.body common.body
1c1
< fn disk_config(dir: &std::path::Path, db: &str) -> (AppConfig, std::path::PathBuf) {
---
> pub fn disk_config(dir: &Path, db: &str) -> (taskboard_app::config::AppConfig, std::path::PathBuf) {
```

Verdict: **the three copies are behaviourally identical today** —
every statement matches; the only textual differences are (i) the
`standalone_config` call's path qualification (the same function, the
same two arguments), (ii) the signature's type spellings
(`&std::path::Path` vs `&Path`; `AppConfig` vs the fully-qualified
`taskboard_app::config::AppConfig` — the same type), (iii) the doc
comments. No copy differs in db name, setup, or return shape: `db` is
a parameter at every call site, the toml is the same
`[storage]\ndb_path = '<dir>/<db>'` write, the return is the same
`(config, dir.join("taskboard.toml"))` pair. Consolidation changes no
test's setup.

### 3b. The change (exact, no call-site edits)

Per file — delete the doc comment + fn, widen the `use common::{…}`
list; every existing `disk_config(dir.path(), "<db>.db")` call site
then resolves through the import, untouched:

1. **`cli_exit_codes.rs`**: delete `:30-40` (doc + fn) and the blank
   line after; widen `:28`
   `use common::{forbidden_store, tempdir};` →
   `use common::{disk_config, forbidden_store, tempdir};`; **delete
   `:24`** `use taskboard_app::config::AppConfig;` — after the
   deletion the file has NO remaining `AppConfig` code use (verified:
   only the fn signature used it), and an unused import is a
   `-D warnings` failure. Call sites `:74, :164, :195, :268, :374,
   :433, :455` untouched.
2. **`cli_tasks_show.rs`**: delete `:42-52` (doc + fn) and the blank
   line after; add `disk_config` to the `use common::{…}` list
   (`:29-31`, keeping rustfmt's wrap). `standalone_config` STAYS
   imported (five other call sites `:253, :329, :400, :441, :499`);
   the `AppConfig` import stays (`:56, :80` fn params). Call site
   `:191` untouched.
3. **`cli_repeat.rs`**: delete `:1249-1259` (doc + fn) and the blank
   line after; add `disk_config` to the `use common::{…}` list
   (`:23-26`, same list text as cli_tasks_show's). `standalone_config`
   STAYS (fourteen other call sites); the `AppConfig` import stays
   (`:31, :567, :1262` fn params). Call site `:1517` untouched.

`tests/common/mod.rs` and `cli_config_facts.rs` are NOT touched (the
canonical definition and its first consumer already exist — the
2026-12-13 plan §3's lift landed in chunk 3).

### 3c. The proof, run on today's tree (planner, 2026-12-21)

The affected set (every test that consumes a `disk_config` call site,
one `-E` filter over the merged `cli_tasks` binary) — GREEN baseline
on the clean tree:

```text
$ scripts/memory-gate.sh cargo nextest run -p taskboard-app --test cli_tasks \
    -E 'test(exit_code_table) | test(repeat_off_on_seeded) | test(repeat_preview) | test(tasks_show_selector) | test(tasks_list_without) | test(session_lane_unknown) | test(us1_s1_show_projects) | test(preview_json_is_one_typed_line)'
     Summary [   0.647s] 10 tests run: 10 passed, 169 skipped
```

The same filter after applying §3b's exact edit (throwaway, restored
afterwards) — the consolidation is behaviour-preserving:

```text
$ scripts/memory-gate.sh cargo nextest run -p taskboard-app --test cli_tasks \
    -E 'test(exit_code_table) | test(repeat_off_on_seeded) | test(repeat_preview) | test(tasks_show_selector) | test(tasks_list_without) | test(session_lane_unknown) | test(us1_s1_show_projects) | test(preview_json_is_one_typed_line)'
     Summary [   0.695s] 10 tests run: 10 passed, 169 skipped
```

`cargo fmt --all -- --check` over the edited tree: exit 0 (the widened
import lists' wrap is fmt-stable). There is no RED leg for a pure
consolidation — the proof is the statement-identity diff (§3a) plus
the unchanged green set.

### 3d. Commit shape

- Subject: `test(cli): the disk_config shims consolidate onto tests/common (#1883)`
- Body: one paragraph (the statement-identity diff verdict §3a; the
  three deletions + three import widenings, zero call-site edits; the
  SonarCloud share-by-call law this batch exists for) + `Closes #1883`.

## 4. Chunk 2 — #1886: the exit-code table's `config print` row

### 4a. The gap, measured on this tree

- `crates/taskboard-app/tests/cli/cli_exit_codes.rs` (the #1230/#1175
  table, 523 lines) carries NO `config` family row — the file's rows
  cover breaks/timers/remind/habits/track/tasks/repeat/logout only.
- The posture's home: `crates/taskboard-app/src/commands/config.rs:26-47`
  (`print` — decode-only, no validation gate, `valid` +
  `invalid_kind` in the `ConfigView`), receipt at the
  `config::handle` Print arm `:1326-1332` (`Ok(view) => { emit_to(…);
  0 }`).
- The duplicate check (the dispatch order): the ONLY existing invalid-
  config print pin is the CORE layer's
  `crates/taskboard-app/tests/core/config.rs:300`
  `c10_config_print_reports_validity_in_the_payload` — it calls
  `config::print(...)` directly and asserts the VIEW (`!view.valid`,
  `invalid_kind == Some("invalid-server-url")`). It never exercises
  the dispatch receipt. `cli_ipc.rs` and `cli_exit_codes.rs` carry no
  `config print` drive at all; `tests/core/dispatch_routing.rs:476`
  pins the route, not the posture. **No duplicate — the CLI-layer
  receipt is the unpinned leg.** ("One behavior, one test, lowest
  layer": the view content is the core test's; the exit-0 receipt
  through the real `dispatch` is the table's — the same split as the
  tasks family's rows, `cli_exit_codes.rs:130-132`.)
- The facts verb's own leg (`cli_config_facts.rs:280`
  `us4_s5_decodes_but_invalid_config_still_exits_zero`) pins `config
  facts`, exactly as the issue says — `config print`, the posture's
  origin, remains unpinned at this layer.

### 4b. The row

**File**: `crates/taskboard-app/tests/cli/cli_exit_codes.rs`, inserted
after the logout leg (the file's end, after `:523`), one test:

- **Name**: `config_print_decodes_but_invalid_config_still_exits_zero`
  (the table's behaviour-descriptive naming, no journey prefix).
- **Fixture**: `disk_config(dir.path(), "exitprint.db")` (the
  consolidated helper — chunk 1's deliverable) + the invalid layer
  appended inline (three lines: read the toml, push
  `[sync]\nhttp_connect_timeout_secs = 0\n`, write — the
  `us4_s5` fixture verbatim, `cli_config_facts.rs:284-286`: the toml
  parses, the zero timeout is below the `[sync]` duration predicate,
  so `validate` refuses the decoded config). Not a shared helper —
  one use, inline.
- **Env lock**: `let _env = taskboard_env_lock();` — the config
  family's own law (`us4_s5:281`, core `c10:302`): the decode is
  env-sensitive and sibling tests set `TASKBOARD_*`.
- **Drive**: the table's `Vec`-sink idiom (`vec_io`, `json: true`)
  through the family's dispatcher entry — the tasks rows' twin
  (`dispatch_tasks_row`, `:54-66`): `dispatch(Command::Config { cmd:
  ConfigCmd::Print }, CommandCtx { config_path: Some(config_path), io
  })`. The config family has no `*_command` shim; `dispatch` is its
  entry (the row's inline comment says so, the tasks rows' comment
  shape).
- **Assertions** (typed/structural only): exit code `0`; the stdout
  payload parsed with `common::one_json_line`, then
  `projection["valid"] == false` and
  `projection["invalid_kind"].is_string()` (both serialized fields of
  `ConfigView`, `commands/output.rs:1041-1053` — the table's idiom
  allows the payload facts, as the dispatch message anticipated); the
  error lane empty (`err.is_empty()`, the us4_s5 twin's closing
  assert). **No stderr text assertion.**
- **Imports**: `ConfigCmd` joins the `taskboard_app::cli` use; `one_json_line`
  and `taskboard_env_lock` join the `use common::{…}` list (riding on
  chunk 1's `disk_config`).

### 4c. The proof, run on today's tree (planner, 2026-12-21)

Green leg — the row as a throwaway probe (`zz_throwaway_` name,
restored afterwards) on the clean tree, beside one existing row as the
no-cross-effect witness:

```text
$ scripts/memory-gate.sh cargo nextest run -p taskboard-app --test cli_tasks \
    -E 'test(zz_throwaway) | test(exit_code_table_read_modes)'
    PASS [   0.011s] (1/2) taskboard-app::cli_tasks cli_exit_codes::zz_throwaway_config_print_invalid_config_exits_zero
    PASS [   0.209s] (2/2) taskboard-app::cli_tasks cli_exit_codes::exit_code_table_read_modes_all_exit_zero
     Summary [   0.209s] 2 tests run: 2 passed, 178 skipped
```

The row is GREEN today **by design** — a gap pin, honestly named. The
RED condition: the throwaway production bite in
`crates/taskboard-app/src/commands/config.rs:1326-1332` — the Print
arm returns `if view.valid { 0 } else { 1 }` instead of `0` ("`print`
exits non-zero on an invalid config"), restored byte-identically
afterwards:

```text
$ scripts/memory-gate.sh cargo nextest run -p taskboard-app --test cli_tasks \
    -E 'test(zz_throwaway) | test(exit_code_table_read_modes)'
    thread 'cli_exit_codes::zz_throwaway_config_print_invalid_config_exits_zero' (1657728) panicked at crates/taskboard-app/tests/cli/cli_exit_codes.rs:535:5:
    assertion `left == right` failed: the decodes-but-invalid leg is not a refusal
      left: 1
     right: 0
        PASS [   0.227s] (2/2) taskboard-app::cli_tasks cli_exit_codes::exit_code_table_read_modes_all_exit_zero
     Summary [   0.228s] 2 tests run: 1 passed, 1 failed, 178 skipped
```

The bite discriminates cleanly: the row flips RED while the
valid-config read-modes row stays GREEN — the bite moves only the
invalid leg, so the row pins exactly the posture the issue names (a
future edit that turns the print receipt into a refusal is caught at
the table's own home).

### 4d. Commit shape

- Subject: `test(cli): the exit-code table gains the config print row (#1886)`
- Body: one paragraph (the table's missing config family; the core
  layer owns the view, the CLI receipt the table; the GREEN-today gap
  pin and the bite that proves it discriminates) + `Closes #1886`.

## 5. Chunk 3 — #1978: the `habit-board-not-live` envelope detail names the ids

### 5a. The mechanism (read)

- The refusal: `habits update --board` over an absent/tombstoned/
  archived target refuses pre-dispatch through
  `refuse_not_live_for_placement`
  (`crates/taskboard-app/src/commands/mod.rs:1180-1193`), wrapping
  `ExecuteError::Rejected(D::HabitBoardNotLive { habit, board })` in
  `CommandError::Engine`; the domain variant
  (`crates/taskboard-domain/src/command.rs:231-243`) carries both ids;
  `domain_error_kind` maps it to `"habit-board-not-live"`
  (`commands/mod.rs:968`).
- The envelope: `report_to` (`commands/mod.rs:3173-3188`) serializes
  `ErrorBody { kind, detail: err.error_detail() }`
  (`commands/output.rs:1390-1399`; `detail` is `Option<String>` with
  `skip_serializing_if = "Option::is_none"`). `error_detail()`
  (`commands/mod.rs:789-900`) has **no arm** for the variant — it
  falls to `_ => None` (`:898`), so the envelope omits `detail`
  entirely. The engine's backstop guard
  (`command.rs:3734`) produces the same wrapped shape, so one arm
  covers both legs (`From<ExecuteError>`, `commands/mod.rs:649-652`).
- The precedent: the engine-wrapped `BoardAlreadyBound` arm
  (`commands/mod.rs:791-817`) — a guarded `matches!` arm that
  destructures the wrapped variant and formats the ids
  (`"{board} (bound remote {bound})"`). The issue's `{"habit": …,
  "board": …}` names the payload fields to echo; the detail is a
  string, so the arm renders both ids labelled, following the
  precedent's `"<id> (<label> <id>)"` grammar:
  `Some(format!("{} (board {})", habit.as_uuid(), board.as_uuid()))`.
  (`as_uuid()` is the generated accessor on every id newtype,
  `crates/taskboard-domain/src/ids.rs:29`.)
- The doc contract: ADR 0009 (`docs/adr/0009-cli-surface-instance-lock-binary-e2e.org:94-102`)
  — errors carry the kebab kind "plus an optional structural `detail`
  (ids, nested …)". The arm is exactly the documented extension point;
  no committed schema, snapshot, or per-variant table pins `detail:
  null` for this kind. The ux-surface-census row `habit.board_edit`
  (`docs/ux-surface-census.org:634`) documents the refusal and its
  kind, not the detail — no census delta is forced.

### 5b. The change (the issue's core)

**Production** — one arm in `error_detail()`
(`crates/taskboard-app/src/commands/mod.rs`), inserted immediately
after the engine-wrapped `BoardAlreadyBound` arm (after `:817`'s
closing brace), following that arm's guard-and-destructure shape:

```rust
            Self::Engine(err)
                if matches!(
                    &**err,
                    taskboard_state::ExecuteError::Rejected(
                        taskboard_domain::CommandError::HabitBoardNotLive { .. }
                    )
                ) =>
            {
                let taskboard_state::ExecuteError::Rejected(
                    taskboard_domain::CommandError::HabitBoardNotLive { habit, board },
                ) = &**err
                else {
                    unreachable!("guarded above")
                };
                Some(format!("{} (board {})", habit.as_uuid(), board.as_uuid()))
            }
```

Additive only: no kind changes, no exit-code changes, no existing
field changes (the hard limit).

### 5c. The Display half — DECLINED, with reasons

The issue's optional human-lane wording (naming the id in the
variant's `Display`) is **not planned**, for two independent reasons:

1. **The house precedent is against it.** Every `#[error(...)]` in the
   domain's `CommandError` carries static prose — verified across all
   ~45 variants (`crates/taskboard-domain/src/command.rs:72-368`):
   "unknown task", "the board is already bound to a remote board",
   "the board is not deck-bound", "habit board target is not a live
   board" (`:230`) — none embeds the id. The ids ride the `--json`
   detail (ADR 0009's ErrorBody doc: "structural detail (ids …)").
   A sibling-refusal precedent for id-bearing Display text does not
   exist, so the dispatch message's own criterion ("if it does not,
   leave the Display text alone and record why") resolves to leave.
2. **The crate boundary.** The Display lives in
   `crates/taskboard-domain` — outside this batch's hard file boundary
   (`crates/taskboard-app/` plus the plan file). Crossing it would
   widen the PR into a second crate for a cosmetic lane the JSON arm
   already serves machine-readably.

If the operator later wants the human lane to name the id, that is a
one-line `#[error(...)]` reword plus a domain-crate commit — recorded
here as the pointer, not dispatched.

### 5d. The pin

**File**: `crates/taskboard-app/tests/cli_habit_board.rs` (the habit
board-move CLI journeys' home; its charter is exactly this surface),
inserted after `cli_update_board_refuses_deleted_target_before_dispatch`
(ends `:277`) so the three typed refusal legs and the envelope leg
read as one refusal section.

- **Name**: `cli_update_board_refusal_envelope_names_the_ids` (the
  file's `cli_update_board_*` naming).
- **Fixture**: `disk_config(dir.path(), "not-live-envelope.db")` (the
  chunk-1 consolidated helper — the one-shot lane resolves
  `config_path`, the h-series durability rides the shared db
  contract); one board via `boards::create`; one habit via
  `run_one(parse(&["habits", "add", "water", "--daily", "--board",
  &board.id]))`, capturing the habit's uuid from the add receipt
  (`HabitOutcome::Added(HabitAddReceipt { habit: Some(row) })` →
  `row.habit_id`, `commands/output.rs:1789-1792` + `:1763-1765`); the
  refused board is the well-formed absent const (the
  `cli_update_board_refuses_absent_target_before_dispatch` idiom,
  `:201-218`).
- **Drive**: the family's one-shot shim
  `habits::habits_command(&mut io, Some(config_path), parse(&["habits",
  "update", "water", "--board", ABSENT]))` over `vec_io(json: true)`
  — the exit-code table's idiom, so `report_to` builds the real
  envelope on the error sink. (`let mut io` — the shim takes `&mut`.)
- **Assertions** (typed/structural only): exit code `1`;
  `common::error_envelope(&err)["error"]["kind"] ==
  "habit-board-not-live"` (the kind's first CLI-layer pin); the
  `detail` field equals the exact string
  `format!("{habit_uuid} (board {ABSENT})")` — the house asserts
  detail strings exactly when they carry typed ids (the
  `error_detail_tests` idiom, `commands/mod.rs:3915-3938`; the O-series
  envelope shapes, `tests/cli/cli_output.rs:733-746`), never prose.
  **No env lock** — the host file's harness law has none (its decodes
  assert nothing env-dependent); recorded reason.
- **Imports**: `disk_config`, `error_envelope`, `vec_io` join the
  `use common::{…}` list.

### 5e. The proof, run on today's tree (planner, 2026-12-21)

Red leg — natural RED (no bite needed): the throwaway envelope probe
(`zz_throwaway_not_live_envelope_names_the_ids`, restored afterwards)
on the clean tree. The kind and exit-code asserts pass; the detail
assert finds the key absent — the panic line captures today's
envelope verbatim:

```text
$ scripts/memory-gate.sh cargo nextest run -p taskboard-app --test cli_habit_board -E 'test(zz_throwaway)'
    thread 'zz_throwaway_not_live_envelope_names_the_ids' (1664513) panicked at crates/taskboard-app/tests/cli_habit_board.rs:391:17:
    DIAG1978 the detail is absent: {"error":{"kind":"habit-board-not-live"}}
     Summary [   0.166s] 1 test run: 0 passed, 1 failed, 7 skipped
        FAIL [   0.165s] (1/1) taskboard-app::cli_habit_board zz_throwaway_not_live_envelope_names_the_ids
```

Green leg — the same probe with the §5b arm applied as a throwaway
(restored afterwards): PASS, and the success output shows the exact
detail string the landed test will assert:

```text
$ scripts/memory-gate.sh cargo nextest run -p taskboard-app --test cli_habit_board -E 'test(zz_throwaway)' --success-output=immediate
    DIAG1978 detail=01a2974e-66b3-71c4-ba84-e40880474b78 (board 0193b400-ffff-7c89-ab01-2345abcdef01)
        PASS [   0.175s] (1/1) taskboard-app::cli_habit_board zz_throwaway_not_live_envelope_names_the_ids
     Summary [   0.175s] 1 test run: 1 passed, 7 skipped
```

The pin discriminates: any future edit that drops the arm (or blanks
the payload) reverts the envelope to the RED leg's verbatim shape.

### 5f. Commit shape

- Subject: `fix(cli): the habit-board-not-live envelope names the refused ids (#1978)`
- Body: one paragraph (the arm following the BoardAlreadyBound
  precedent; the Display half declined — static-prose precedent, ids
  ride the detail, ADR 0009's documented extension point; the natural
  RED evidence with today's envelope) + `Closes #1978`.

## 6. Overlap with the in-flight branches (binding)

Two sibling lanes are in flight; this batch's landed diff is disjoint
by file from both:

| Branch | Files (from the dispatch brief) | This batch's touch | Disjointness |
|---|---|---|---|
| `fix/ui-dx-batch-2026-12-21` | `crates/taskboard-ui-slint/**` | `tests/cli/{cli_exit_codes,cli_tasks_show,cli_repeat}.rs`, `tests/cli_habit_board.rs`, `src/commands/mod.rs` (+ the plan file) | Disjoint by crate. |
| `fix/dev-tooling-batch-2026-12-21` | `crates/taskboard-ui-slint/**`, `.githooks/`, `docs/agent_dispatch.org` | same as above | Disjoint by file; this batch touches neither `.githooks/` nor any `docs/` file. |

Within the batch, commits 1 and 2 both edit `cli_exit_codes.rs`'s
import lines — sequential commits on ONE branch, no conflict; each
commit is standalone. The dispatcher orders the merges.

## 7. Golden + keyboard account

**Zero golden bytes expected for every chunk** — no chunk touches the
UI crate, any `.slint` file, any captured surface, or
`crates/taskboard-ui-slint/tests/goldens/`; no golden, sidecar,
`manifest.toml`, or atlas frame changes. A golden diff in any chunk is
a STOP (report it; never re-baseline). **No keyboard semantics** — no
keyscope, actions, keymap, or focus file is touched; the batch's
production delta is exactly one `error_detail()` arm. The settled
account: the PR diff is three commits — 3 test-file consolidations
(§3b), 1 test row + imports (§4b), 1 production arm + 1 envelope test
(§5b/§5d), and this plan file.

## 8. Gates

Apply (stage 2, per commit; stage 3 re-runs):

- Pre-commit hooks (fmt + clippy + slint lint) run automatically on
  every commit; never `--no-verify`.
- Targeted gated nextest (binary selectors, one `-E` filter
  expression each), FROM THE WORKTREE, foreground with a ten-minute
  timeout, repeat on timeout:
  - Commit 1 (`#1883`):
    `scripts/memory-gate.sh cargo nextest run -p taskboard-app --test cli_tasks -E 'test(exit_code_table) | test(repeat_off_on_seeded) | test(repeat_preview) | test(tasks_show_selector) | test(tasks_list_without) | test(session_lane_unknown) | test(us1_s1_show_projects) | test(preview_json_is_one_typed_line)'`
  - Commit 2 (`#1886`):
    `scripts/memory-gate.sh cargo nextest run -p taskboard-app --test cli_tasks -E 'test(config_print) | test(us4_s5) | test(exit_code_table) | test(us4_s6)'`
    (the new row, its facts twins, and the whole table's neighbour rows)
  - Commit 3 (`#1978`):
    `scripts/memory-gate.sh cargo nextest run -p taskboard-app --test cli_habit_board`
    (the whole 8-test binary — it is small and all of it is the
    touched surface's family) plus, for the arm's unit-tier
    neighbours:
    `scripts/memory-gate.sh cargo nextest run -p taskboard-app --lib -E 'test(error_detail)'`
- `cargo fmt --all -- --check` (hook-covered; re-run after the last
  commit if any hand-formatting happened).
- The dispatcher's full suite between stage 2 and stage 3:
  `scripts/run-quality-gates.sh cargo nextest run --workspace`.

Do NOT apply: the coverage trio (CI's Code Coverage job is the
oracle), `cargo mutants` (operator ruling 2026-12-16 — no shards in
stage 2 or 3), golden suites (no UI tier involved), `ux-coverage.sh`
(no UX journey plan in origin — §11).

**SonarCloud duplication gate**: the batch's reason for being. Chunk 1
strictly reduces duplicated lines (−33); chunks 2–3 add test code that
composes existing helpers by call (`disk_config`, `vec_io`,
`one_json_line`, `error_envelope`, `parse`, `run_one`, `tempdir`) —
no leg sequence or helper is copied between binaries.

## 9. Non-goals + backlog

- **`parse_cli` stays duplicated** (byte-identical in
  `cli_tasks_show.rs:33-40` and `cli_repeat.rs:1242-1248`; typed
  `parse` variants in `cli_habits.rs`, `cli_pause_span.rs`,
  `cli_habit_board.rs`, `cli_journal.rs` are per-family shapes).
  Filed as **#2124** during planning (the standing authorization) —
  not this batch: the issue #1883 scopes `disk_config`, and the typed
  variants need a design decision the issue does not ask for.
- **`settle_today_facts`** stays per-binary (#1873's subject,
  untouched here).
- **The Display rewording** stays undone (§5c; if ruled in later, it
  is a `taskboard-domain` one-liner with its own commit).
- **No `config path`/`config facts` exit rows** beyond the one
  `config print` row: facts' legs are pinned in `cli_config_facts.rs`
  (us4_s5/us4_s6) — a duplicate there would violate one-behavior-one-
  test-lowest-layer; `config path` is infallible by construction
  (`config.rs:231-238`) and has no refusal posture to pin.
- **No engine-backstop journey**: the CLI guard refuses pre-dispatch;
  the engine's identical guard (the race backstop,
  `commands/mod.rs:1164-1173`'s doc) is unreachable from a CLI test
  without a contrived race — the single arm covers its envelope shape.

## 10. Risks

- **The gate lock is held intermittently by the two sibling lanes**
  (observed live: `memory-gate: waiting … held by pid=1615891
  branch=fix/ui-dx-batch-2026-12-21`, 68 s wait during the planner
  probes). Mitigation: §2.5's foreground + repeat rule; flock deferral
  per §2.3 when no useful work remains.
- **Unused-import clippy traps** in chunk 1: `cli_exit_codes.rs`'s
  `AppConfig` import MUST die with the fn (§3b item 1 — verified no
  remaining use); the other two files keep theirs (fn params). A
  missed removal is a `-D warnings` CI failure, caught by the hook.
- **rustfmt wrap of the widened import lists** — the planner's probe
  wrap was fmt-check clean; stage 2 lets the hook's fmt step settle
  the final wrap (no hand-formatting).
- **The bite/arm throwaways must never land**: `git status --short`
  empty is the pre-commit assertion (planner tree verified clean
  after both probes); stage 2 re-verifies before each commit.
- **Chunk 2's row depends on chunk 1's helper** (the fixture calls
  `disk_config`) — hence the commit order; if the order is ever
  inverted the row's fixture must inline the two-line toml write
  instead (a recorded fallback, not the plan).
- **Flake watch**: `it_restore_cli::us6_s2_nondelete_target_refuses_typed`
  (#1888) is the standing known flake — not in this batch's binaries;
  if it appears in the dispatcher's full-suite run, comment on #1888,
  never change the test.

## 11. UX rule

No chunk adds a verb, badge, view, or setting: #1883/#1886 are
test-only; #1978's arm enriches an existing typed refusal's machine
lane within the envelope shape ADR 0009 documents ("optional
structural detail (ids …)"), on a surface the census already rows
(`habit.board_edit`, `docs/ux-surface-census.org:634` — the refusal
and its kind are documented; the detail arm changes neither the verb's
grammar nor its posture). No UX journey plan is required (AGENTS §7's
activation law exempts this shape); stage 3 verifies no census delta
is forced by the landed diff (the census cell need not change).

## 12. Stage prompts

### Prompt 2 (implementation — one agent, all three chunks)

```text
You are the stage-2 IMPLEMENTATION agent for the CLI low batch (branch fix/cli-low-batch-2026-12-21) in the worktree /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-cli-low-batch-2026-12-21. Sibling agents work in OTHER worktrees — never touch their paths; never touch the main checkout, never main, never push.

1. Read AGENTS.md, docs/testing_strategy.org §9, docs/agent_dispatch.org, and the plan .artifacts/plans/2026-12-21-cli-low-batch-plan.md in the worktree. Recreate the worktree on the branch if missing (git worktree add -b fix/cli-low-batch-2026-12-21 … off the fetched origin/main; never `git worktree add <path> main`); run scripts/worktree-doctor.sh from the main checkout first — nonzero exit means a resource floor is breached: STOP and report.

2. THE CWD LAW (binding): the shell's cwd RESETS between commands. EVERY cargo and git-commit command starts `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-cli-low-batch-2026-12-21 && …` — no exceptions; the memory gate derives the per-branch build dir from the CURRENT directory (a command run elsewhere builds the wrong tree into another checkout's ./target — this has happened). The branch target dir /var/tmp/taskboard-target/fix-cli-low-batch-2026-12-21 is warm.

3. Implement exactly the THREE chunks of the plan (§3, §4, §5), in the stated commit order (#1883 → #1886 → #1978), ONE standalone commit per issue (rebase-merge hygiene: each commit builds and passes hooks alone), subjects and bodies exactly as §3d/§4d/§5f prescribe, each with its `Closes #N`. The changes land EXACTLY as §3b/§4b/§5b/§5d spell them — file:line anchors, import lists, the detail string `"{habit} (board {board})"`, the test names, the fixture spellings; a deviation needs a recorded reason in the commit body. The planner's probe outputs in the plan (§3c, §4c, §5e) are your expected GREEN/RED shapes; do not re-derive the designs.

4. Hard rules: no sleeps; no text assertions (the row's payload facts and the envelope's detail string are typed/structural surface — the established idiom); one behaviour, one test, lowest layer (the core layer's c10 owns the view; you add no duplicate); never weaken a test; no new test files (edits to existing files only — the merged-binary law keeps `tests/cli/*.rs` members of `tests/cli_tasks.rs`); the #1978 production change is the ONE error_detail() arm — additive only, no kind/exit-code/field changes; the Display half stays UNDONE (plan §5c — do not "fix" it). The planner's throwaway bites are already restored — `git status --short` must show only your own edits; never commit a throwaway.

5. Gate per the long-command discipline: the pre-commit hooks run on every commit (never --no-verify); after each commit run the plan §8 targeted gated nextest invocation for that chunk FROM THE WORKTREE (foreground, ten-minute timeout, repeat on timeout; the sibling lanes hold the gate lock intermittently; flock deferral per §2.3 when no useful work remains). Every cargo invocation goes through `scripts/memory-gate.sh <command…>`. NEVER the coverage trio, never `cargo mutants` (operator ruling 2026-12-16), never a golden regen (zero golden bytes expected — a golden diff is a STOP), never a bare cargo.

6. Watch pipe exit codes (`set -o pipefail`); read nextest's own summary line. Known flake outside this batch's binaries: it_restore_cli::us6_s2_nondelete_target_refuses_typed (#1888) — if you see it in any wider run, comment on #1888; never change the test.

7. No push, no PR — shipping is stage 3's last task. Backlog issues: open/comment on `backlog:` GitHub issues autonomously for any out-of-scope finding (AGENTS §7 standing authorization) — "no push" never means "no issues"; list the numbers in your report (#2124 already covers parse_cli).

Report: per-commit gate results (nextest summary lines), any deviation from the plan and why.
```

### Prompt 3 (review)

```text
You are the stage-3 REVIEW agent for the CLI low batch (branch fix/cli-low-batch-2026-12-21).

1. Read AGENTS.md, docs/testing_strategy.org §9, docs/agent_dispatch.org, and the plan .artifacts/plans/2026-12-21-cli-low-batch-plan.md; then begin by rebasing onto main — git fetch origin --prune, rebase the branch onto origin/main (drop already-merged duplicates; resolve only real conflicts; push --force-with-lease if history rewrote) — then review the full branch diff versus the post-rebase base in /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-cli-low-batch-2026-12-21.

2. Functional focus — the invariants that could silently break:
   (a) the landed diff is EXACTLY three commits: (1) the three `disk_config` deletions + three `use common::{…}` widenings + the `AppConfig` import deletion in cli_exit_codes.rs — ZERO call-site edits, ZERO test-behaviour edits, `tests/common/mod.rs` and `cli_config_facts.rs` untouched; (2) one test row in cli_exit_codes.rs + its three import names — NO production file; (3) ONE error_detail() arm in src/commands/mod.rs + one test in tests/cli_habit_board.rs — the arm is additive only: any kind-table, exit-code, or existing-field change is a BLOCKER; the domain variant's Display text untouched (plan §5c — a Display edit is a finding);
   (b) no test was weakened: every pre-existing row/leg assertion is untouched; the new row's asserts are the typed exit 0 + payload facts + empty error lane; the envelope test's asserts are exit 1 + kind + exact detail string;
   (c) the detail string is exactly `"{habit uuid} (board {board uuid})"` — the BoardAlreadyBound precedent's grammar (plan §5b); a different grammar without a recorded reason is a finding;
   (d) the fixture spellings match §4b/§5d (db names, the us4_s5 invalid layer, the absent-board const idiom, the add-receipt habit uuid);
   (e) each commit is standalone with its exact `Closes #N` (three commits, plan's order #1883 → #1886 → #1978);
   (f) zero golden bytes (§7) — a golden diff is a STOP; no `.slint`, no keymap/actions file in the diff.

3. Code-quality mandate: beyond functional review, evaluate (a) code quality: naming, comment discipline (comments state constraints, not narration), idiomatic use of the approved stack, no dead code or speculative generality, test quality per AGENTS §5; (b) the Single Responsibility Principle: the crate-role boundaries of AGENTS §2 are the SRP line — a boundary violation is an SRP violation; (c) a single level of abstraction per function body. Findings are fixed on the branch like any other finding.

4. Re-run the gates yourself per the long-command discipline (plan §2 restated verbatim: THE CWD LAW included — every command starts `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-cli-low-batch-2026-12-21 && …`; foreground ten-minute timeout, repeat on timeout; flock deferral, never block): the plan §8 targeted invocations after your rebase; any failure is a finding. Never the coverage trio, never mutants, never a golden regen.

5. Fix every issue directly on the branch (amend/reword — no duplicate-subject fixups).

6. Ship: push the branch, open the PR to main with gh (body: the three issues, the golden/keyboard account §7, the merge class, the #2124 pointer), and REPORT — your scope ENDS at PR-open. The dispatcher owns `gh pr checks --watch`, the mergeStateStatus CLEAN verification, teardown, and at-merge issue closures. <main is branch-protected: never merge; the user merges on GitHub.>

7. Backlog issues: open/comment on `backlog:` GitHub issues autonomously for any out-of-scope finding (AGENTS §7 standing authorization); list the numbers in your report.

Report: verdict, findings (functional + mandate), what you fixed, PR URL. Never merge; never touch main; do not watch CI.
```

## 13. Completion bookkeeping

- Each chunk's commit closes exactly its issue (`Closes #N`); the
  dispatcher performs the at-merge closures (#1883, #1886, #1978).
- **Filed during planning**: #2124 (`backlog:` `parse_cli` duplication,
  full label set queue/category/priority/effort/scope) — stays open;
  it is this batch's recorded non-goal (§9), ready for a later
  effort:low chunk once the typed-`parse` family question is decided.
- **Deliberately not dispatched here**: the Display rewording (§5c —
  declined, with the one-line pointer if the operator rules it in
  later); `settle_today_facts` (#1873); any `config path` exit row
  (§9 — no refusal posture exists).
- The dispatcher's stage-exit verification (commits present, tree
  clean, the §8 gate evidence re-runnable) gates stage 3's dispatch.
