## Where you work

You work in the lane worktree the dispatch message names, on its branch —
the dispatcher created it; if it is missing, STOP and report, never
recreate it. THE CWD TRAP: your shell resets cwd on EVERY command — start
every command with `cd <the worktree> && `. Never read or measure code in
the main checkout and never run a script from there; scratch files go
under `/var/tmp`, never `/tmp`.
[src: docs/agent_dispatch.org §6]

## Long-command discipline

*(binding for every chunk, every stage;
full law `docs/agent_dispatch.org` §2)*

1. *The coverage trio never runs inside a subagent*; CI's Code
   Coverage job is the oracle (operator ruling 2026-12-04). No
   `cargo mutants` anywhere (operator ruling 2026-12-16).
2. *Stage 3's scope ends at PR-open*: shipping splits by world
   (ruling Q5, 2026-12-29; #2461) — in a harness-dispatched run no
   stage pushes or opens a PR: the orchestrator ships after the
   stage's local facts verify. In an interactive/by-hand protocol
   run the stage-3 agent pushes the branch (`--force-with-lease`
   when needed, never plain `--force`) and opens the PR. The
   dispatcher owns the CI watch, the `mergeStateStatus CLEAN`
   verification, the merge on green (operator ruling 2026-12-29),
   the teardown and the at-merge issue closures.
3. *Any command a subagent expects to exceed ~5 minutes runs
   backgrounded* with short interleaved polls and useful work between
   polls; the agent commits all landed work BEFORE any wait. *Flock
   deferral (#879)*: when the gate lock is contended and no useful
   work remains, commit, report "gate deferred: lock held by
   <holder>", end the stage.
4. *Stage prompts restate this discipline verbatim* (an agent that
   must find it in another file will not carry it).
5. *Dispatcher stage-exit verification*: before dispatching stage
   N+1 the dispatcher verifies stage N's landed state in the worktree
   (commits present, tree clean, gates re-runnable). A stalled or
   quota-cut stage is completed from its landed commits or resumed
   with a state-check message — never re-dispatched blind.
6. *Resource law*: at most **3 concurrent work-performing agents per
   box**, staggered ≥3 minutes apart; the dispatcher's own gate runs
   count toward the cap; docs-only stages count too. Every cargo
   invocation routes through `scripts/memory-gate.sh`; full suites
   through `scripts/run-quality-gates.sh`; never `--no-verify`.
7. *What is different about these chunks*: no chunk stages a
   Rust-relevant path (`.rs`, `Cargo.toml`, `Cargo.lock`,
   `.cargo/*.toml`), so the pre-commit hook admits every commit in
   `skip` or `preflight` mode and no clippy build is triggered
   (`.githooks/pre-commit:111-124`,
   `scripts/commit-clippy-mode.sh:72`). The harness's own gates take
   their place and are fast: from `harness/`, `uv run ruff check .`,
   `uv run ruff format --check .`, `uv run mypy .`, `uv run pytest .`
   — foreground is fine. A chunk that finds it must touch a
   Rust-relevant path STOPs and reports instead (design §1 fact 11).
[src: docs/agent_dispatch.org §2]

## Scope split

Interactive and by-hand protocol sessions: stage 2 does not push and
does not open a pull request; stage 3's scope ends at PR-open — it
rebases, reviews, fixes, pushes, opens the PR and reports.
Harness-dispatched sessions (ruling Q5, 2026-12-29; #2461): no stage
pushes or opens a PR — after a stage's local facts verify, the
orchestrator pushes the branch and opens the PR, and the unattended
merge (ruling A1) runs from there. Either way the dispatcher (the
harness on its behalf) owns the CI watch, the merge on green, the
teardown and the at-merge issue closures — a stage agent never watches
CI, never merges, never touches `main`.
[src: docs/agent_dispatch.org §2] [src: AGENTS.md §8]

## Backlog duty

The moment you find out-of-scope work, search first
(`gh issue list --repo D4id4los/taskboard --search "<keywords>" --state all --limit 20`),
then comment on the existing issue or file a `backlog:` one (full label
set at filing; existing labels only) — this needs no confirmation, and
"No push / no PR" governs git refs and pull requests only, never issues.
[src: AGENTS.md §7]

## Report contract

Your LAST message before you stop IS your report, and it ENDS with
exactly one fenced `yaml` block keyed `harness_stage_report`. The
block is data: the parser is typed, and one wrong type fails the
stage as `ReportMalformed` however good the landed work is. `v` is the
integer `1`; `chunk` and `stage` are NUMBERS — the chunk's and the
stage's integers as the dispatch prompt names them (`1`, never a name
like `test-infra-pins`); `status` is `done`, `blocked` or `deferred`;
`commits` a list of short shas; `gates` a list of rows `{cmd, exit,
passed, failed}` with integer counts; `tests_added` a list of test
ids; `goldens_touched` and `deviations` lists of strings;
`out_of_scope` a list of rows `{title, body}`; `blocker` one string,
or null. Every field present — the minimal shape:

```yaml
harness_stage_report:
  v: 1
  chunk: 1
  stage: 2
  status: done
  commits: [abc1234]
  gates:
    - cmd: "uv run pytest . -q -p no:cacheprovider"
      exit: 0
      passed: 120
      failed: 0
  tests_added: ["harness/tests/test_x.py::test_y"]
  goldens_touched: []
  deviations: []
  out_of_scope: []
  blocker: null
```

[src: docs/agent_dispatch.org §3]
