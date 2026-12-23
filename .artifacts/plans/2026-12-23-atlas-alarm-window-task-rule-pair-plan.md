# [Plan] #2175 — the atlas corpus assertion pair-checks the alarm-window task-rule cell

- **Date**: 2026-12-23
- **Kind**: dispatch plan — three-stage agent prompts (planning →
  implementation → review) for ONE chunk: the corpus-level
  sidecar-pair assertion gains the Decision 26.5 task-rule pair row.
  No code in this commit.
- **Origin**: D4id4los/taskboard#2175 (labels `testing`, `p3`,
  `effort:low`, `scope:existing`; no comments as of 2026-12-23), the
  golden-coverage chunk C planning pass. Premises re-measured on
  today's `origin/main` @ `8a93bf642` (verified current at plan time —
  `git fetch` then `git rev-parse origin/main` returned
  `8a93bf6424adda622376ae06045f6be14b6587c3`).
- **Status**: READY — dispatchable now. Nothing in this chunk is
  gated on PR #2270 or PR #2273 (independence measured, §8); neither
  is to be pre-applied.

## 1. Measured premises (origin/main @ 8a93bf642, all read this session)

1. `every_atlas_remount_cell_commits_a_sidecar_pair`
   (`crates/taskboard-ui-slint/tests/atlas/harness_selftest.rs:275-314`,
   the `#[test]` at 275-276, the pair table at 277-313) feeds
   `every_cell_pair_table_commits_under` **eight** `(capture fn,
   CELLS table)` pairs under `ReachableLaw::AsComputed` (line 312):
   capture_overlay, plan_next_day, review_walk, action_menu,
   search_palette, settings, settings_enabled, alarm_window. The
   Decision 26.5 pair
   `("capture_alarm_window_task_rule_cells", crate::legacy_remount::ALARM_TASK_RULE_CELLS)`
   is **absent**. The issue's claim holds.
2. The shared assertion body `every_cell_pair_table_commits_under`
   (`harness_selftest.rs:336-425`) runs, per cell: hook agreement
   (344-348), committed PNG present (349-350), sidecar parses
   (351-353), sidecar name equals the cell name (354), reachability
   per law (370-385), axes equal the cell triple (386-390), the
   design-logical window recomputed here through `fmt_header_f32`
   (365-409), and the committed bytes re-render byte-identically from
   parsed content (410-422). None of these runs for
   `alarm-window-task-rule-1.0-351` today.
3. The settle row EXISTS:
   `("capture_alarm_window_task_rule_cells", SettleHook::Trivial)`
   (`crates/taskboard-ui-slint/tests/atlas/settle_hooks.rs:74`), so
   the settle bijection
   (`the_settle_hook_table_bijects_with_the_atlas_captures`,
   `harness_selftest.rs:570-579`) passes and the capture fn is
   registered; only the corpus pair-check misses the cell. The cell's
   own `hook` field is `Trivial` via the `remount_cells!` macro
   (`legacy_remount.rs:88-94`, `common::cell(..., Trivial, ...)`),
   so the hook-agreement check (344-348) will pass for it.
4. The cell table exists with ONE cell:
   `ALARM_TASK_RULE_CELLS = remount_cells![("alarm-window-task-rule-1.0-351", 351, 100, ALARM_TASK_RULE_STATE)]`
   (`legacy_remount.rs:172-177`), the #1390 content-sized stem law.
5. Both halves of the pair are committed:
   `crates/taskboard-ui-slint/tests/goldens/alarm-window-task-rule-1.0-351.png`
   and `.geometry.toml` (listed this session). The sidecar records
   `name = "alarm-window-task-rule-1.0-351"`, `axes = { scale = 1.0,
   width = 351, height = 100 }`, `window = { logical-width = 351.0,
   logical-height = 100.0 }`, **`reachable = false`** (sidecar line 5),
   `capture = "2026-12-19"`. The manifest row is
   `tests/goldens/manifest.toml:703-707`. Under the #1462 arithmetic
   (`support/atlas_dump.rs:24-25`:
   `MIN_LOGICAL_WIDTH = 480.0`, `MIN_LOGICAL_HEIGHT = 400.0`) the
   351×100 @ 1.0 cell computes `reachable = false`, so the sidecar is
   honest and **`ReachableLaw::AsComputed` is the correct law** for
   the added row — the issue's proposed direction confirmed.
6. The live capture job runs and verifies the cell today:
   `the_alarm_window_task_rule_remount_cell_holds`
   (`legacy_remount.rs:483-486`) → `run_capture_job`
   (`atlas/common.rs:94-108`) → `capture_alarm_window_task_rule_cells`
   (`legacy_remount.rs:467-479`) → `run_alarm_window_cell`
   (`legacy_remount.rs:497-545`), which pixel-compares against the
   committed PNG (`assert_cell_matches_committed`,
   `legacy_remount.rs:543`) and re-render-verifies the committed
   sidecar from the settled frame (`verify_sidecar_against_capture`,
   `legacy_remount.rs:544` → `atlas/common.rs:308-321`). The issue's
   narrowing claim ("the drift risk is narrow") holds.
7. The binary is `atlas_suites`
   (`tests/atlas_suites.rs:35-36` declares `mod harness_selftest`).
   The `structural` binary has NO test over the pair table: no
   reference to `ALARM_TASK_RULE_CELLS` or
   `every_atlas_remount_cell_commits_a_sidecar_pair` exists outside
   `tests/atlas/harness_selftest.rs` (grep over `tests/`, this
   session).
8. The test name `every_atlas_remount_cell_commits_a_sidecar_pair`
   is defined exactly once in the tree (single grep hit:
   `harness_selftest.rs:276`) — unique in the `atlas_suites` binary.

### 1.1 Stale details in the issue (reported, not scope)

- "enumerates seven pairs" → **eight** today: the
  `("capture_settings_enabled_cell", SETTINGS_ENABLED_CELLS)` row
  (`harness_selftest.rs:303-306`, the #2032 cell) landed after the
  issue was filed on 2026-12-22. The claim's substance survives.
- The cited ranges shifted: the test fn is now at 275-314 (issue:
  272-305); the settle row is now `settle_hooks.rs:74` (issue: 66).
  Pure line drift, no semantic change.

## 2. Verdict

The issue is **not** already resolved on main: on `origin/main` @
`8a93bf642` the corpus pair-check never runs for
`alarm-window-task-rule-1.0-351`, exactly as filed (premises 1-2).
The proposed direction (add the pair to the `AsComputed` invocation)
is correct as filed: the settle half passes today (premise 3), the
sidecar honestly records `reachable = false` (premise 5), and the
live capture job covers the pixel/pin half (premise 6) — what is
missing is precisely the corpus-level structural half this chunk
adds. Scope: unchanged from the issue.

## 3. The change (the whole allowed diff)

**Exactly one file**: `crates/taskboard-ui-slint/tests/atlas/harness_selftest.rs`.
Nothing else — no `ui/` file, no golden, no sidecar, no manifest, no
other test file, no script, no docs.

Hunk 1 — the pair row, inserted into the
`every_cell_pair_table_commits_under` array inside
`every_atlas_remount_cell_commits_a_sidecar_pair` as the **ninth**
pair, directly after the `("capture_alarm_window_cells",
crate::legacy_remount::ALARM_WINDOW_CELLS)` row (keeping the two
alarm families adjacent, matching the settle table's order,
`settle_hooks.rs:73-74`):

```rust
            (
                "capture_alarm_window_task_rule_cells",
                crate::legacy_remount::ALARM_TASK_RULE_CELLS,
            ),
```

Hunk 2 — the test's doc comment (`harness_selftest.rs:265-274`)
gains one sentence naming the newly covered cell so the comment does
not silently understate the law: the Decision 26.5 task-rule cell
(#1893's one-cell job, `alarm-window-task-rule-1.0-351`) is pair-
checked under the same law, its 351×100 stem recording
`reachable = false` honestly per the chunk-11 plan D5.

Decisions, with reasons:

- **No new test function; no new imports.** The row reuses the
  existing assertion body (one law, one place — the file's own
  duplication-gate law, `harness_selftest.rs:328-331`) and references
  `crate::legacy_remount::ALARM_TASK_RULE_CELLS` by full path like
  every sibling row. A separate test would duplicate the law and add
  SonarCloud new-code surface for nothing.
- **`AsComputed`, not `PinnedTrue`** (premise 5): the cell computes
  `reachable = false` (351×100 < 480×400 logical minimum); under
  `PinnedTrue` the added row would redden instantly and wrongly.
  This also keeps the chunk's own RED/GREEN story clean — the GREEN
  run proves the honest-false recording passes the arithmetic.
- **Row position after `alarm_window`**: family adjacency and the
  settle table's order; any position in the array is semantically
  equivalent (the body iterates), so this is a readability decision
  only.
- **Doc-comment update rides the same commit**: the comment
  enumerates the law's stems; landing the row without it leaves the
  comment claiming less than the code does (drift the next reader
  must re-derive).

Estimated diff size: **S** — one file, ~8 added lines, 0 deleted.

## 4. Proof protocol (TDD)

The "test" is the existing
`every_atlas_remount_cell_commits_a_sidecar_pair` gaining one checked
cell. The RED state is the **gap itself**: today the test passes while
the task-rule cell's corpus half is corruptible. The protocol proves
the gap, then the bite, then GREEN. Every cargo call below goes
through `scripts/memory-gate.sh`; the sidecar move is a throwaway tree
mutation restored byte-exact (verify `git status --short` shows no
`tests/goldens/` entry after each restore); never
`TASKBOARD_REGEN_GOLDENS=1`.

- **RED-1 (the gap, pre-change tree)**: temporarily move the
  committed sidecar out of the corpus
  (`mv crates/taskboard-ui-slint/tests/goldens/alarm-window-task-rule-1.0-351.geometry.toml /var/tmp/tbdisp-red1-sidecar.toml`),
  then run the single test:
  `scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test atlas_suites every_atlas_remount_cell_commits_a_sidecar_pair`.
  Expected: **PASS** — the assertion never looks at the cell, so a
  deleted corpus sidecar is invisible to it. Quote this passing run
  in the commit body as the RED evidence. Restore
  (`mv /var/tmp/tbdisp-red1-sidecar.toml crates/taskboard-ui-slint/tests/goldens/alarm-window-task-rule-1.0-351.geometry.toml`)
  and verify byte-exact restoration (`git status --short`,
  `git diff --stat` empty of `tests/goldens/`).
- **RED-2 (the fix bites, post-change tree)**: apply the §3 change;
  move the sidecar away again; run the same command. Expected:
  **FAIL** — the PNG/sidecar half-pair check names the cell
  (`sidecar alarm-window-task-rule-1.0-351 parses: …` / the read
  error typed through `read_sidecar`). Quote the failing output in
  the commit body. Leave the change in place; restore the sidecar.
- **Bite 2 (the reachability arithmetic bites, no recompile)**: with
  the §3 change in place, flip `reachable = false` → `true` in the
  committed sidecar (throwaway), run the same command. Expected:
  **FAIL** at the `AsComputed` arm ("atlas cell
  alarm-window-task-rule-1.0-351 records the #1462 reachability
  arithmetic as computed"). Restore byte-exact and verify.
- **GREEN**: with the §3 change in place and the corpus intact, run
  the same command. Expected: **PASS** (the eight prior pairs plus
  the ninth). Quote. Then run the UI-crate whole suite per §5.

Bite-proofs (which single revert re-reddens which test):

- With the row present, **deleting or renaming the committed sidecar
  `alarm-window-task-rule-1.0-351.geometry.toml` re-reddens
  `every_atlas_remount_cell_commits_a_sidecar_pair`** (RED-2 is that
  proof).
- With the row present, **hand-editing the sidecar's `reachable`
  away from the #1462 arithmetic re-reddens the same test** at the
  `AsComputed` arm (Bite 2 is that proof).
- The reverse revert — **removing the added pair row (the chunk's
  only semantic hunk) re-opens the gap**: the same corrupted corpus
  passes again (RED-1 is that proof). This is the point of the chunk:
  the row is what makes the cell watched.

## 5. Gates

- **Lowest layer** (the TDD loop, §4):
  `scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint
  --test atlas_suites every_atlas_remount_cell_commits_a_sidecar_pair`
  — the `atlas_suites` binary is where the changed test lives
  (premise 7). The `structural` binary carries no test over the pair
  table (premise 7), so no structural expectation changes; it is
  covered by the full suite below.
- **Stage-2 handoff gate** (the shared execution model's standard):
  `scripts/run-quality-gates.sh cargo nextest run --workspace`
  (~4–6 min warm; background + poll per the long-command discipline;
  commit landed work BEFORE the wait). The UI-crate whole-suite rule
  (AGENT-RULES "run the WHOLE UI-crate suite") exists for
  golden-ledger changes — this chunk changes no `ui/` file and no
  golden byte, so the rule is not triggered; the full workspace suite
  runs anyway as the standard gate and covers every
  `taskboard-ui-slint` test.
- Pre-commit hooks run automatically on the stage-2 commit (fmt +
  clippy through the memory gate); never `--no-verify`.
- The corpus oracle (`python3 -B scripts/layout_review.py
  crates/taskboard-ui-slint/tests/goldens --geometry`) is NOT part of
  this chunk: no sidecar byte changes, so no geometry-review input
  moves. Not required in stage 2 or 3.
- The local coverage trio is never run (CI's Code Coverage job is the
  oracle). `cargo mutants` is never run in stage 2/3 (§14).

## 6. Golden ledger

**Expected golden delta: zero bytes.** The chunk adds no PNG, no
`.geometry.toml`, no `manifest.toml` change. Proof: after the §3
change, `git diff origin/main...HEAD --name-only` lists exactly
`crates/taskboard-ui-slint/tests/atlas/harness_selftest.rs`, and
`git diff origin/main...HEAD --stat -- crates/taskboard-ui-slint/tests/goldens`
is empty. The §4 protocol's sidecar moves are restored byte-exact and
are never committed (`git status --short` verified between steps).
Stage 3 re-verifies both diff shapes before opening the PR. No golden
is re-baselined; the PR is therefore not held for render review (§9).

## 7. UX journey citation

**None — nothing a user sees.** A corpus assertion row is test
tooling: it changes no verb, badge, view, or setting a human can
perceive or act on, so the UX journey trigger rule
(`docs/ux_planning.org` §1: "Pure engine/storage/sync internals with
no surface delta are exempt"; the binding wording AGENTS.md §7) does
not apply, and `scripts/ux-coverage.sh` has no plan to gate against.

## 8. Independence from PR #2270 and PR #2273 (both open, queued; NOT pre-applied)

- **vs #2270** ("test(ui): the atlas dump's element walk drops its
  stacked descendants match (#2139)"; file list fetched this session:
  68 `.geometry.toml` sidecars + `tests/support/atlas_dump.rs` +
  `tests/support/driver.rs` + its plan doc): **disjoint file set** —
  this chunk touches only `tests/atlas/harness_selftest.rs`, which
  #2270 does not list. The pair-check reads NO element-row content:
  it reads PNG existence, the sidecar's identity fields (`name`),
  `reachable`, `axes`, `window` (`harness_selftest.rs:351-409`), and
  passes the parsed element rows **opaquely** to `render_sidecar` for
  the byte-identity round-trip (410-422). #2270's deltas survive all
  of those checks unchanged, measured on its actual patches: the
  task-rule sidecar's patch is a one-line capture-date bump
  (`"2026-12-19"` → `"2026-12-22"`, header facts untouched — fetched
  via the PR files API this session), and the row additions elsewhere
  (e.g. `board-1.0-1000`, `action-menu-1.0-1000`: one appended
  `id = "AppWindow::key-root"`, `type = "FocusScope"` row) ride
  inside the opaque element list and re-render byte-identically.
  Whichever lands first, the other stays green.
- **vs #2273** ("test(ui): the atlas regen's single-job guard
  (#2171)"; head `aea901ed`, file list includes THIS file
  `harness_selftest.rs`): **same file, disjoint hunks**. #2273's two
  hunks on `harness_selftest.rs` are (a) the import line at 15
  (`use crate::common::{Cell, RegenRefusal, regen_job_contract};`)
  and (b) an appended test at end-of-file
  (`the_regen_job_contract_refuses_every_spelling_but_the_named_single_job`,
  +57/-1 total on the file). This chunk's hunks sit at 265-314 — the
  doc comment and the pair table — untouched by #2273; git's 3-way
  merge lands both orders cleanly. Semantically independent: the
  pair-check calls neither `run_capture_job` nor
  `regen_job_contract` (#2273 changes `run_capture_job`'s signature
  and its call sites in the atlas members — none of which this chunk
  touches). #2273's other files (`atlas/common.rs`, `legacy_remount.rs`,
  `primary.rs`, `surfaces.rs`, `catalogue.rs`, `atlas_suites.rs`,
  `scripts/regen-atlas-goldens.sh`, `docs/testing_strategy.org`) are
  outside this chunk's allowed diff.
- **Not pre-applied**: stage 2 works off the then-current
  `origin/main` and applies only §3's diff. If either PR has already
  landed when stage 2 starts, nothing in §3 changes and the expected
  GREEN still holds (measured against #2270's actual sidecar
  patches; #2273's hunks do not intersect).

## 9. Merge class

**On green.** No golden PNG, sidecar, or manifest byte changes (§6),
no keyboard-interaction change, nothing user-visible (§7) — no render
review, no keyboard review, no hold.

## 10. Chunk table

| Chunk | Origin slice | Branch | Covers | UX coverage | Size |
|---|---|---|---|---|---|
| 1 | issue #2175 (whole) | `test/atlas-alarm-window-task-rule-pair-2026-12-23` | `harness_selftest.rs`: the remount corpus assertion gains the task-rule pair row; no golden, no `ui/` file | none — test tooling, no surface delta | S |

**Dependency graph**: single chunk, off `origin/main`; order-
independent of PR #2270 and PR #2273 (§8). Default dispatch order:
stage 2 → stage 3 as soon as a work-performing slot is free.

**Shared execution model** (binding for every stage of this chunk):

1. *The coverage trio never runs inside a subagent*: the gate is the
   pre-commit hooks (automatic) plus
   `scripts/run-quality-gates.sh cargo nextest run --workspace`
   (~4–6 min warm; background + poll with useful work between polls;
   commit landed work BEFORE any wait). CI's Code Coverage check is
   the authoritative run; nobody repeats the trio locally.
2. *Stage 3's scope ends at PR-open*: it rebases, reviews, fixes,
   pushes, opens the PR, reports — the dispatcher owns
   `gh pr checks --watch`, the `mergeStateStatus CLEAN` verification,
   teardown, and at-merge issue closures.
3. *Any command expected over ~5 minutes runs backgrounded* with
   short interleaved polls and useful work between polls. *Flock
   deferral*: when the gate lock is contended and no other useful
   work remains, never block — commit all landed work, report "gate
   deferred: lock held by <holder>", end the stage.
4. *Stage prompts restate this discipline verbatim* (§12/§13 do).
5. *The dispatcher verifies each stage's landed state in the worktree
   before dispatching the next* (commits present, tree clean, gate
   evidence re-runnable); a stalled stage is completed from its
   landed commits or resumed with context, never re-dispatched blind.
6. *Every cargo invocation routes through `scripts/memory-gate.sh`*
   (or `scripts/run-quality-gates.sh` for the full suite); at most 3
   concurrent work-performing agents per box, staggered ≥3 minutes;
   docs-only stages count toward the cap; long self-capped runs route
   `--preflight` only; mutations never run in stage 2/3.
0. *Every stage*: out-of-scope findings become `backlog:` GitHub
   issues (or comments on existing ones) the moment they are
   discovered, without asking (AGENTS §7 standing authorization).

## 11. Acceptance checklist (stage 3 reviews against)

- [ ] `git diff origin/main...HEAD --name-only` = exactly
      `crates/taskboard-ui-slint/tests/atlas/harness_selftest.rs`.
- [ ] The diff contains exactly the two §3 hunks: the ninth pair row
      and the doc-comment sentence; ~8 added lines, 0 deleted.
- [ ] The added row uses `ReachableLaw::AsComputed` (the invocation
      at `harness_selftest.rs:312` is unchanged — the law comes from
      the enclosing call, and `every_cell_pair_table_commits`
      (`PinnedTrue`) is NOT involved).
- [ ] No test function added, renamed, weakened, or deleted; the
      eight prior pairs intact; no test asserts message text; no
      `TASKBOARD_REGEN_GOLDENS=1` anywhere in the diff, the commit
      body, or the evidence.
- [ ] §4's four quoted runs are in the commit body (RED-1 passing
      under corruption; RED-2 failing, naming the cell; Bite 2
      failing at the AsComputed arm; GREEN passing) and the corpus is
      byte-identical to `origin/main` (§6's two diff shapes).
- [ ] Gate: `scripts/run-quality-gates.sh cargo nextest run
      --workspace` green (or flock-deferred per item 3 with the
      holder named); pre-commit hooks green.
- [ ] Duplication stand-in run and quoted:
      `python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10; echo "exit=$?"`
      — pass iff exit 0 AND no `counted:` line reporting more than 0
      new lines. (Expected to pass: the added row is a 5-line block,
      under the 12-line minimum flagged block, and its textual twins
      are the sibling rows' distinct identifiers.)
- [ ] The stage-2 report names any backlog issue filed or commented.

## 12. Stage-2 prompt (paste-ready)

```text
You are the stage-2 IMPLEMENTATION agent for chunk 1 of the #2175
dispatch ("the atlas corpus assertion pair-checks the alarm-window
task-rule cell", branch test/atlas-alarm-window-task-rule-pair-2026-12-23).

BINDING RULES (restated verbatim — they bind before anything else):
- THE CWD TRAP: your shell resets cwd on EVERY command; every command
  starts with `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-atlas-alarm-window-task-rule-pair-2026-12-23 && `.
  Check `git rev-parse --abbrev-ref HEAD` and `git status --short`
  before you touch anything. Never read or measure code in
  /home/viktoria/src/taskboard (the main checkout — stale main).
- EVERY cargo invocation goes through `scripts/memory-gate.sh <cmd>`;
  the full workspace suite ONLY as
  `scripts/run-quality-gates.sh cargo nextest run --workspace`.
  NEVER the coverage trio locally. NEVER `cargo mutants`.
  NEVER a `TASKBOARD_REGEN_GOLDENS=1` command (not for evidence, not
  for convenience — this chunk regenerates nothing).
- Commands that compile nothing run in preflight:
  `scripts/memory-gate.sh --preflight cargo fmt --all -- --check`.
  Anything that compiles keeps the default gated mode.
- Long-command discipline: a subagent is killed after ~600s without
  observable activity. Any command expected over ~5 minutes runs
  backgrounded with short interleaved polls and useful work between
  polls; commit all landed work BEFORE any wait. If the gate lock is
  contended and no useful work remains: commit, report "gate
  deferred: lock held by <holder>", end the stage — never block.
- Background hygiene: stop ONLY background commands YOU started, by
  the task id or PID your own tool call returned; never kill by
  command pattern (the dispatcher's tbdisp-* chains run here).
- Three-dot diffs only (`git diff origin/main...HEAD`). Read before
  Write; a throwaway edit is restored byte-exact; `git status
  --short` must show only your stage's deliverables. Never --no-verify.
- TDD law (AGENTS §5): a failing new test may be a production bug —
  evaluate both sides; never weaken a test; no text assertions; one
  behaviour, lowest layer; deterministic by construction.
- No push, no PR. Backlog duty: out-of-scope findings become
  `backlog:` issues (search first with `gh issue list --search`)
  without asking; report numbers.

WORK PLAN (the approved plan is
.artifacts/plans/2026-12-23-atlas-alarm-window-task-rule-pair-plan.md
in the worktree — read it first, plus AGENTS.md and the issue #2175;
its §3, §4, §5, §6 are normative for you):

1. RED-1 (prove the gap): move
   crates/taskboard-ui-slint/tests/goldens/alarm-window-task-rule-1.0-351.geometry.toml
   to /var/tmp/tbdisp-red1-sidecar.toml, run
   `scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test atlas_suites every_atlas_remount_cell_commits_a_sidecar_pair`,
   QUOTE the passing run (the gap: the cell is unchecked). Restore
   the sidecar with mv; verify `git status --short` and
   `git diff --stat` show no tests/goldens/ entry.
2. Apply the plan §3 change (hunks 1 and 2, exactly; one file;
   nothing else).
3. RED-2 (prove the bite): move the sidecar away again, run the same
   command, QUOTE the failing output naming alarm-window-task-rule-1.0-351.
   Restore the sidecar byte-exact; verify the tree.
4. Bite 2 (the arithmetic arm): flip `reachable = false` to `true` in
   the committed sidecar (throwaway), run the same command, QUOTE the
   AsComputed-arm failure. Restore byte-exact (verify).
5. GREEN: run the same command with the corpus intact; QUOTE the
   passing run (nine pairs).
6. Full gate: `scripts/run-quality-gates.sh cargo nextest run --workspace`
   (background + poll; commit landed work first). If deferred, name
   the holder and end the stage.
7. Duplication stand-in (binding, quote the exact lines):
   `python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10; echo "exit=$?"`
   Pass iff exit 0 AND no `counted:` line reports more than 0 new lines.
8. Commit EVERYTHING as ONE standalone commit (rebase-merge hygiene):
   `test(ui): the remount corpus assertion pair-checks the task-rule cell (#2175)`
   with a body carrying the four quoted runs (RED-1, RED-2, Bite 2,
   GREEN), the bite-proofs, and the golden-ledger zero-byte proof
   (`git diff origin/main...HEAD --name-only` +
   `git diff origin/main...HEAD --stat -- crates/taskboard-ui-slint/tests/goldens`
   empty). Ammend/reword rather than adding fixup commits.
9. `git status --short` clean; report per-gate results, the quoted
   evidence, any deviation from the plan and why, and any issue
   numbers filed or commented.
```

## 13. Stage-3 prompt (paste-ready)

```text
You are the stage-3 REVIEW agent for chunk 1 of the #2175 dispatch
(branch test/atlas-alarm-window-task-rule-pair-2026-12-23).

BINDING RULES (restated verbatim):
- THE CWD TRAP: every command starts with
  `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-atlas-alarm-window-task-rule-pair-2026-12-23 && `.
  Never read or measure code in /home/viktoria/src/taskboard.
- EVERY cargo invocation goes through `scripts/memory-gate.sh`; the
  full workspace suite ONLY as
  `scripts/run-quality-gates.sh cargo nextest run --workspace`.
  NEVER the coverage trio locally. NEVER `cargo mutants`. NEVER a
  `TASKBOARD_REGEN_GOLDENS=1` command.
- Long-command discipline: ~600s inactivity cutoff; background long
  commands with interleaved polls; commit landed work before any
  wait; flock deferral over blocking.
- Background hygiene: stop ONLY background commands YOU started, by
  task id or PID from your own tool call; never by pattern.
- Your scope ENDS AT PR-OPEN: rebase, review, fix, push, open the PR,
  report. The dispatcher owns `gh pr checks --watch`, the
  mergeStateStatus CLEAN verification, teardown, and at-merge issue
  closures. Never merge; never touch main.
- Three-dot diffs only. Never --no-verify. Fixes land as amend/reword
  on the chunk's commit — no duplicate-subject fixups. A plan
  correction is its own `docs(plan): ...` commit.
- Backlog duty without asking (AGENTS §7); report numbers.

REVIEW PROTOCOL:
1. Read AGENTS.md, the approved plan
   (.artifacts/plans/2026-12-23-atlas-alarm-window-task-rule-pair-plan.md
   — §11 is your acceptance checklist), the issue #2175, and stage 2's
   evidence block from the dispatcher. Begin by rebasing onto main:
   `git fetch origin --prune`, rebase the branch onto origin/main
   (drop already-merged duplicates; resolve only real conflicts);
   push `--force-with-lease` ONLY if the rebase rewrote history.
2. Review the full post-rebase branch diff against §11. This chunk's
   specific traps: (a) the diff is exactly one file, two hunks — any
   third hunk, any goldens/ entry, any second file is a finding;
   (b) the law must remain AsComputed via the enclosing
   every_cell_pair_table_commits_under call (harness_selftest.rs:312)
   — a switch to every_cell_pair_table_commits (PinnedTrue) would
   redden the suite AND is a scope change; (c) no test fn added or
   weakened; the eight prior pairs intact; (d) the four quoted runs
   in the commit body with the corpus byte-identical to origin/main;
   (e) no TASKBOARD_REGEN_GOLDENS=1 anywhere.
3. Code-quality mandate: naming and comment discipline (comments
   state constraints, not narration), no dead code or speculative
   generality, test quality per AGENTS §5, single level of
   abstraction per function body. Findings are fixed on the branch.
4. Re-run the gates yourself: preflight fmt check, then
   `scripts/run-quality-gates.sh cargo nextest run --workspace`
   (background + poll; commit landed work first; defer with the
   holder named if the lock is contended). Any failure is a finding.
5. Re-run the duplication stand-in and quote it:
   `python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10; echo "exit=$?"`
   Pass iff exit 0 AND no `counted:` line reports more than 0 new
   lines. Re-run before the PR opens.
6. Ship: push the branch, open the PR to main with `gh`,
   `Closes #2175` in the body (this chunk's own issue), the evidence
   summary and the golden-ledger zero-byte statement included. Then
   REPORT and STOP — the dispatcher watches CI.
7. Backlog issues: file/comment autonomously for out-of-scope
   findings; report numbers.

Report: verdict, findings (functional + mandate), what you fixed, PR
URL, the quoted dupscan lines, worktree state. Never merge; never
touch main.
```

## 14. Mutation hand-off note (a note only — no stage runs it)

Per the operator ruling 2026-12-16, stages 2 and 3 never run
`cargo mutants`; this section is a hand-off note for a dedicated
mutation chunk or mutation-issue work, not a deliverable. The added
row is data: its kill-power is exercised only through the shared body
already under mutation surface — e.g. a mutant flipping the
remount invocation's `ReachableLaw::AsComputed` to `PinnedTrue` is
killed by the pre-existing sub-minimum cells (351×64, 600×64,
1500×64), not by the new row; the new row's unique value is corpus
coverage (a deleted/corrupted task-rule pair reddens the test), which
mutation operators do not model. A dedicated mutation chunk that
scans this file may add the `every_cell_pair_table_commits_under`
coordinates via `cargo mutants --list` (a listing stays allowed) and
will find no row-specific surviving-mutant work here. No mutation
work is scheduled by this plan.

## 15. Needs a ruling

Nothing needs a ruling. The chunk is internal test tooling with one
mechanical shape (the issue's own proposed direction, confirmed by
measurement); no user-visible or design question is open, and no
recorded decision or tool policy is reversed. **The chunk changes
nothing a user can see** — the corpus assertion, the goldens, and the
app itself render exactly as before. Under the operator's standing
authorisation of 2026-12-23, the dispatcher may take the recommended
option (land §3 as specified, merge class on green) and record it on
the issue.

## 16. Completion bookkeeping

- The chunk's own issue #2175 is closed by the PR (`Closes #2175`);
  the dispatcher owns the closure at merge. No backlog entry is
  closed or annotated by this chunk; the golden-coverage chunk C plan
  cited in the issue's origin is untouched.
- Deliberately not dispatched here: PR #2270's and #2273's work
  (independent, queued), any mutation-lane work (§14), and any
  extension of the pair-check to read element-row content (nothing
  needs it; if a future ruling wants row-level corpus checks, that is
  a new `backlog:` issue, not this chunk).
