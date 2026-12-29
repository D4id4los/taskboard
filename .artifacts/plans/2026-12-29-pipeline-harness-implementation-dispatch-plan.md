# [Plan] Pipeline Harness — Implementation Dispatch Plan & Agent Prompts

- **Date**: 2026-12-29
- **Kind**: dispatch plan — three-stage agent prompts (planning →
  implementation → review) for the **11 chunks** of the pipeline
  harness: a deterministic Python package (`harness/`) that takes
  over the mechanics of work selection support, worktree and cache
  preparation, the three-stage dispatch loop, PR watching and issue
  bookkeeping, leaving LLM agents only the bounded judgement work and
  the operator the acceptance gates. No code in this commit.
- **Origin**: the design round
  `.artifacts/plans/2026-12-29-pipeline-harness-design-plan.md`
  (normative sections cited per chunk below; its §17 carries the ten
  rulings Q1–Q10 and §18 the slicing this plan dispatches), the
  operator's 2026-12-28 request and same-session acceptance of the
  outline, and the evidence base
  `.artifacts/reports/2026-12-29-pipeline-harness-automation-analysis-report.md`.
- **Status**: READY — the operator accepted the design plan on
  2026-12-29 and answered all ten rulings (design §17). Three
  amendments of that review are folded into this revision: **the
  harness merges on green** (chunks 5 and 8; merge ownership in §1),
  **milestone management joins the scope** (chunks 2, 8, 9), and —
  after the documentation check the operator asked for — every GLM
  call stays inside an officially supported tool (chunk 7; design
  P10). The enforcement of Q5 and the `commit-msg` hook of Q9 are
  **chunk 11 — cutover** (#2395). Every prompt is paste-ready.
  Deliberately **not** dispatched here: the status GUI (#2393), the
  bash gate-port wave (#2394), extracting the harness to its own
  project (Q1 — after it is complete and tuned), and a second
  issue-tracker backend (no issue until a second project adopts the
  harness).

## 1. Chunks & ordering

| Chunk | Origin slice (design plan) | Branch | Covers | UX coverage | Size |
|---|---|---|---|---|---|
| 1 (#2383) | §4, §5 (exit codes), §6, §15; Q2/Q8/Q10 bookkeeping | `dx/harness-foundation` | `harness/` package skeleton, tri-mode typed output, JSONL log store, ruff/mypy/pytest gates, two CI steps, hook block, docs sections | no UX plan in origin — developer tooling, nothing ships | M |
| 2 (#2384) | §7 | `dx/harness-github` | repo-pinned `gh` client, label-schema validator, issue read and write verbs, the milestone verbs, idempotency markers, templates | no UX plan in origin | M |
| 3 (#2385) | §8 | `dx/harness-issue-store` | SQLite cache + enrichment, sync, ranking, due looks, outbox; read-before-write | no UX plan in origin | M |
| 4 (#2386) | §9 | `dx/harness-worktree-cache` | worktree table, doctor-checked create, gated pre-warm, guarded teardown, leases, cache table | no UX plan in origin | L |
| 5 (#2387) | §10 | `dx/harness-pr` | `pr-watch.sh` wrappers, `pr open`, the failure bundle, merge watch, the guarded `pr merge` | no UX plan in origin | M |
| 6 (#2388) | §11; Q9 | `dx/harness-commit-lint` | commit-message and diff lint, range lint, `commit make`, the disabled hook shim | no UX plan in origin | S |
| 7 (#2389) | §12, spike S3; Q3 | `dx/harness-llm-prompts` | LLM client, validated structured calls, capability probe, proposal loop, prompt assembly, hand-off block | no UX plan in origin | L |
| 8 (#2390) | §13, spikes S1 and S2; Q4 | `dx/harness-dispatch` | ledger, admission, headless agents and roster files, stage verification, the loop, fixup loop, the `merging` state (`--no-merge` parks), `--milestone`, at-merge closures | no UX plan in origin | L |
| 9 (#2391) | §5, §14, §18, §20 | `dx/harness-scheduling-status` | `--max-parallel`, `harness status` with `harness milestone progress`, `harness usage report`, the read skill, `--compressed`, unattended merging on, law retirement | no UX plan in origin | M |
| 10 (#2392) | §18 | `dx/harness-git-utils` | stacked-PR rebase dance, flaky-test bookkeeping | no UX plan in origin | S |
| 11 (#2395) | §14, §16, §20; Q5, Q9 | `dx/harness-cutover` | `commit-msg` hook on, the `PreToolUse` enforcement and its opencode counterpart, the `AGENTS.md` §7 re-rule, the trial run under enforcement | no UX plan in origin | M |

**Dependency graph.** 1 gates everything. After 1 lands, chunks 2
and 6 touch disjoint directories (`gh/`, `commitlint/`) and may run in
parallel off the then-current `main` (never stacked) within the box's
cap of three; after 2 lands, chunk 4 (`worktrees/` + `cache/` +
`gates/`) may run in parallel with 3 or with 5; 3 needs 2; 4 needs 1
and 2 (the repo-pinned client supplies the PR fact); 5 needs 1 and 2;
6 needs 1; 7 needs 3; 8 needs 4, 5, 6 and 7; 9 needs 8; 10 needs 2
and 5; 11 needs 8, 9 and 10 — the whole harness. **Default order:
serial, 1 → 11.** Every PR targets `main` alone.

**Dispatch mechanics.** One agent session per prompt, in order
(N.1 → N.2 → N.3 within a chunk); never two agents share a worktree.
Every chunk works in
`/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-<branch
with / replaced by ->` beside the project root (`/home/viktoria/src/taskboard`
resolves to `/home/viktoria/nextcloud/viktoria/programming/taskboard`;
the flat suffix is #395), branched off the then-current fetched
`origin/main`. **The dispatcher creates the lane; agents never do.**
A vanished worktree is a STOP-and-report, never a recreation. After
chunk 4 merges the dispatcher prepares lanes with `harness wt create`
+ `harness wt prewarm`; after chunk 5 merges it watches with `harness
pr status/wait/bundle`; after chunk 7 merges it builds prompts with
`harness prompt build`; after chunk 8 merges it may drive chunks 9–11
with `harness dispatch run` under the operator's supervision — the
harness's first real assignments are its own remaining chunks.
**Branch names are never reused after their PR lands** (`AGENTS.md`
§8, #415): a resume round works on `<branch>-v2` off the fetched
`origin/main`. Before creating any lane the dispatcher runs a
**current** copy of `scripts/worktree-doctor.sh` with
`WORKTREE_DOCTOR_ROOT` anchored at the main checkout (#2286); a
nonzero exit stops the chunk. **Merge ownership (operator ruling
2026-12-29 — merge on green).** For every chunk of this plan: once
all five required checks (Code Quality & Linting, Security & License
Audit, Test Execution, Code Coverage, MSRV Check — the ruleset
`protect-main`, strict up-to-date policy, no bypass actors) are green
and `mergeStateStatus` is `CLEAN`, the dispatcher merges with `gh pr
merge <n> --rebase` — never `--admin`, never past a failing or
pending check — then tears down and closes issues. For chunks 1–4
that is the dispatcher session by hand (the sanctioned watch is
`scripts/pr-watch.sh wait`); from chunk 5's merge it is `harness pr
wait` + `harness pr merge`; from chunk 9's merge the orchestrator
does it unattended. Chunk 8's own run watches with `--no-merge` and
the dispatcher performs that first harness merge by an explicit
`harness pr merge` (design §17, point B). Stage agents never merge.
**Milestones:** the `pipeline-harness` milestone exists and holds
#2383–#2392 and #2395 (Q7); from chunk 8, `dispatch run --milestone
pipeline-harness` keeps chunk issues assigned.

**Roster.** Chunks 1–8 under the interactive dispatcher: stage 1
`tb-plan-high`, stage 2 `tb-implement-high`, stage 3 `tb-review-high`
(`.zcode/agents/`). From chunk 8's merge, the Q4 roster drives
harness-dispatched stages; its files may be committed (Q4) — chunk 8
adds `.opencode/agents/harness-*.md` for the opencode runner beside
the existing zcode definitions.

**Shared execution model** (binding for every chunk, restated in every
prompt):

**Long-command discipline** *(binding for every chunk, every stage;
full law `docs/agent_dispatch.org` §2)*:

1. *The coverage trio never runs inside a subagent*; CI's Code
   Coverage job is the oracle (operator ruling 2026-12-04). No
   `cargo mutants` anywhere (operator ruling 2026-12-16).
2. *Stage 3's scope ends at PR-open*: the stage-3 agent rebases,
   reviews, fixes, pushes, opens the PR and reports. The dispatcher
   owns the CI watch, the `mergeStateStatus CLEAN` verification, the
   merge on green (operator ruling 2026-12-29), the teardown and the
   at-merge issue closures.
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

0. **Every stage, every agent**: out-of-scope findings become
   `backlog:` GitHub issues (or comments on existing ones) the moment
   they are discovered, without asking (`AGENTS.md` §7 standing
   authorization). "No push / no PR" governs git refs only — never
   issues.

1. **Stage 1 — planning agent**: works in the lane the dispatcher
   created, creates its deliverable file immediately (title and
   outline stub before any reading — a commit-less worktree looks
   abandoned to the doctor sweep, #2136), writes the TDD-first plan at
   `.artifacts/plans/<today>-harness-<chunk-slug>-plan.md` in the
   house `[Plan]` style, resolving every open question with a
   recorded decision, and commits it (`docs(plan): …`). The design
   plan's sections are normative; deviations need a recorded reason.
   No implementation, no push.
2. **Stage 2 — implementation agent**: continues in that worktree,
   executes per the stage-1 plan — TDD, every commit standalone
   (rebase-merge hygiene), commits `<type>(harness): <short-desc>
   (#<issue>)` with a body — and runs the harness gates plus the
   pre-commit hooks. Does **not** push or open a PR. Reports
   deviations. Ends with the stage hand-off block.
3. **Stage 3 — review agent**: begins by rebasing onto `main`
   (`git fetch origin --prune`, rebase onto `origin/main`, drop
   already-merged duplicates, `git push --force-with-lease` when
   history was rewritten, then the post-rebase verification pair
   `cargo fmt --all -- --check` and `scripts/memory-gate.sh cargo
   clippy --workspace --all-targets -- -D warnings` — #1796), reviews
   the entire branch diff versus the post-rebase base against the
   chunk's acceptance list and the mandate below, fixes every finding
   on the branch (amend/reword, never duplicate-subject fixups),
   re-runs the gates, then pushes and opens the PR to `main` with
   `Closes #<issue>` for the chunk's issue only. Reports a verdict and
   ends with the hand-off block. Never merges; never touches `main`.
   From chunk 6 on, stage 3 also runs `uv run harness commit lint
   --range origin/main..HEAD` and treats a violation as a finding.

**Code-quality mandate** (stage 3, every chunk): beyond functional
review, evaluate (a) code quality: naming, comment discipline
(comments state constraints, not narration), idiomatic use of the
approved stack, no dead code or speculative generality, test quality
per AGENTS §5; (b) the Single Responsibility Principle: the crate-role
boundaries of AGENTS §2 are the SRP line — a boundary violation is an
SRP violation; (c) a single level of abstraction per function body: a
function either orchestrates named operations or works in primitive
data, never mixes. Findings are fixed on the branch like any other
finding. *For this package the SRP line of (b) is the module law of
the design plan §4: `cli.py` contains no logic and no subprocess, a
domain module never spawns a process directly, `runner.py` never
knows what git is, and the project seam is `config.py` plus
`gh/labels.py` and nothing else.*

**Harness hard rules** (binding on every chunk that writes code;
design §3 P1–P9): a verb is a pure function over injected runners and
a clock, returning a frozen dataclass or a typed error; errors are
typed variants, never strings; argv is a list, never a shell string;
bodies come from files, never inline strings; every JSON document
carries `schema` and `v`; **no test touches the network** (`gh` and
the LLM are always fakes; git is real but only in throwaway
repositories under `tmp_path`); typed assertions only — never
message, log or table text; no sleeps and no wall-clock reads in
library code (`Clock`/`Sleeper` injected); fakes over mocks; no
quality ceilings; Python 3.12 syntax only; mypy strict clean with no
unjustified `type: ignore`; **runtime dependencies: none** until
chunk 7 adds the two the design names.

**The stage hand-off block** (design §12): every stage agent's last
message ends with exactly one fenced `yaml` block keyed
`harness_stage_report` with the fields `v, chunk, stage, status
(done | blocked | deferred), commits, gates (cmd, exit, passed,
failed), tests_added, goldens_touched, deviations, out_of_scope
(title, body), blocker`. From chunk 1 on it is data: chunk 7's parser
is tested against the real blocks of chunks 1–6, so the dispatcher
saves every stage's block.

## 2. Chunk 1 — Foundation (`dx/harness-foundation`, #2383)

- **Covers** (normative: design §4, §5 exit codes, §6, §15; rulings
  Q2, Q8, Q10 assumed answered as recommended):
  1. `harness/pyproject.toml` — a uv project named
     `taskboard-harness`, `requires-python = ">=3.12"`, entry point
     `harness = "harness.cli:main"`, dev dependencies ruff, mypy,
     pytest, hypothesis (pinned), `[tool.ruff]` and `[tool.mypy]`
     (`strict = true`); `harness/uv.lock` committed;
     `harness/.gitignore` (`.venv/`, `.mypy_cache/`, `.ruff_cache/`,
     `.pytest_cache/`).
  2. `harness/src/harness/{__init__,cli,config,clock,errors,runner,output,logstore}.py`
     exactly as the design's layout and module law describe: the
     exit-code contract and its typed errors, the `Clock` seam, the
     `SubprocessRunner` protocol with the real and the fake runner,
     tri-mode rendering (the `schema`/`v` envelope; colour only on a
     TTY without `NO_COLOR`; `--ascii`), the config seam (the main
     checkout resolved physically, the worktree parent, the
     repository slug, `HARNESS_HOME` default per Q6), and the log
     store (§6: JSONL events, large payloads as files with size and
     sha256, per-file flock for writers, the secret redactor).
  3. First verbs: `harness version`, `harness log show --run <id>`,
     `harness log tail`, each in all three modes; `--json` errors are
     a JSON error document on stdout plus the exit code — never a
     traceback.
  4. CI: the steps "Harness lint" and "Harness tests" in the existing
     `check` job, uv installed the way the shellcheck step installs
     its wheel (pipx), `uv sync --locked`; the workflow lint
     `python3 scripts/check-workflows.py` stays green.
  5. `.githooks/pre-commit`: a guarded block that runs `ruff check`
     and `ruff format --check` on staged `harness/` files, skipping
     with a notice when uv is absent; its fixture test
     `tests/scripts/pre-commit-harness-ruff-test.sh` and its CI step
     (#1675: every `tests/scripts/*-test.sh` runs in the `check`
     job).
  6. Docs: `harness/README.md` (the verbs table = design §5 and the
     exit-code contract); `docs/testing_strategy.org` gains §16
     "Harness package tests (Python)"; `docs/coding_guidelines.org`
     §7's category list gains `dx/` (developer tooling — the #2286
     lane precedent).
- **Explicit non-goals**: no `gh/`, no store, no git operation beyond
  reading paths (chunks 2–4); no change to the existing scripts'
  `--self-test` regime; no runtime dependency; no AGENTS.md edit.
- **Acceptance** (stage 3 reviews against this list):
  - [ ] `uv sync --locked` succeeds from a clean clone; `uv lock
        --check` exits 0.
  - [ ] From `harness/`: `uv run ruff check .`, `uv run ruff format
        --check .`, `uv run mypy .`, `uv run pytest .` all exit 0;
        quoted in the commit body.
  - [ ] Tests pin: the JSON envelope on success and on error; TTY
        gating through an injected `isatty`; the exit-code mapping
        for every typed error; logstore append, a concurrent-writer
        test under the fake flock seam, redaction of every secret
        pattern, a payload over 4 KiB becoming a file with size and
        sha256; config path resolution on a fixture whose main
        checkout is reached through a symlink (the path duality).
  - [ ] Two human tables are pinned by golden text files.
  - [ ] CI steps green; step names carry no ` #`; workflow lint green.
  - [ ] The hook block: pinned-shellcheck clean at the pinned version;
        the fixture test proves skip-when-uv-absent, skip-when-nothing-
        staged, and refuse-on-finding; a commit without staged
        `harness/` files is not measurably slower.
  - [ ] `scripts/stage-digest-check.sh` and the docs gates green;
        `docs/testing_strategy.org` §16 states the policy in the
        house style.

**Prompt 1.1 (planning):**

```text
You are the stage-1 PLANNING agent for chunk 1 of the pipeline-harness implementation dispatch plan ("foundation", branch dx/harness-foundation, issue #2383) in the taskboard repo.

Where you work: /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-foundation on branch dx/harness-foundation, created by the dispatcher off the fetched origin/main. THE CWD TRAP: your shell resets cwd on EVERY command — start every command with `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-foundation && `. If the worktree is missing, STOP and report — never recreate it. Never read or measure code in the main checkout /home/viktoria/src/taskboard and never run a script from there; scratch files go under /var/tmp, never /tmp.

Precondition: `git rev-parse --abbrev-ref HEAD` prints dx/harness-foundation and `git status --short` is empty. If not, STOP and report instead of planning.

1. FIRST action: create your deliverable with its title and outline stub before any further reading — .artifacts/plans/<today>-harness-foundation-plan.md (a commit-less clean worktree looks abandoned to the doctor sweep, #2136).
2. Read, in order: AGENTS.md; .artifacts/templates/stage-digests/planner.md; the design plan .artifacts/plans/2026-12-29-pipeline-harness-design-plan.md — §3 (principles, binding), §4 (layout and the module law), §5 (the CLI surface and the exit-code contract), §6 (log store), §15 (testing strategy), §17 (rulings; assume Q2, Q6, Q8 and Q10 answered as recommended); the dispatch plan .artifacts/plans/2026-12-29-pipeline-harness-implementation-dispatch-plan.md §1 and §2 (Covers, non-goals, Acceptance). The digest's Rust-only rules (goldens, CARGO_TARGET_DIR, nextest filters) are inert for this package; its discipline rules bind.
3. Read the seams you extend: .githooks/pre-commit (all 130 lines), tests/scripts/pre-commit-shellcheck-test.sh (the stub-binary fixture pattern you will imitate), .github/workflows/ci.yml lines 21–300 (the check job's steps and their comment style), scripts/check-workflows.py lines 1–40 (the workflow-lint rules), docs/testing_strategy.org §15 (the house style for a policy section), docs/coding_guidelines.org §7 (the branch-category list), scripts/lane-watch.sh lines 1–60 (the typed-verdict and exit-code idiom), scripts/process_smoke.py lines 1–60 (an existing argparse script's style). Tests you must not break: every tests/scripts/*-test.sh.
4. Write the TDD-first chunk plan in the house [Plan] style. Settle, with a recorded decision each: the exact ruff rule set and line length; the mypy strict flags; the pytest layout (tests/ mirroring src/harness/, tests/fixtures/) and the conftest fixtures that expose the fake runner, the fake clock and the fake sleeper; how cli.py dispatches verbs without containing logic (a declarative verb table) so that a test can prove it imports no subprocess module; the logstore event `kind` enum's members and the flock seam the concurrent-writer test uses; the redactor's pattern table; HARNESS_HOME resolution and the XDG default; how CI obtains Python (a uv-managed 3.12 versus the runner's system Python); the exact YAML of the two CI steps, uv installed through pipx with the #1671 retry discipline, and their comment text; the hook block's guard and skip notice; the fixture test's design; the text of docs/testing_strategy.org §16 and the coding-guidelines category edit. Name every test (file and function) at the lowest layer that observes the behaviour, with typed assertions and the injected seams — no network, no sleeps, no text assertions — and give the RED→GREEN order per behaviour. Python 3.12 syntax only. A deviation from the design needs a recorded reason. This plan does not write stage prompts — the dispatch plan §2 carries them verbatim; cite them.
5. Commit it: `docs(plan): <subject> (#2383)` with a body. No implementation; no push; never --no-verify. You need no cargo command; if you ever run one it goes through scripts/memory-gate.sh.
6. Backlog duty: the moment you find out-of-scope work, search first (`gh issue list --repo D4id4los/taskboard --search "<keywords>" --state all --limit 20`), then comment on the existing issue or file a `backlog:` one (full label set at filing: backlog, a category, p1–p3, effort:*, scope:*; existing labels only); report the numbers. "No push" never means "no issues".

REPORT CONTRACT: your LAST message before you stop IS your report, and it ENDS with exactly one fenced yaml block keyed `harness_stage_report` (design §12, the stage hand-off block) carrying: v: 1, chunk: 1, stage: 1, status (done | blocked | deferred), commits (shas), gates (a list of {cmd, exit, passed, failed}), tests_added, goldens_touched (an empty list for this package), deviations, out_of_scope (a list of {title, body}), blocker. The block is data — chunk 7's parser is tested against the real blocks of chunks 1–6 — so produce it exactly.

Report: plan path, decisions, risks, estimated diff size.
```

**Prompt 1.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk 1 of the pipeline-harness implementation dispatch plan ("foundation", branch dx/harness-foundation, issue #2383).

DISCIPLINE (binding — AGENTS.md and docs/agent_dispatch.org are the law; this is the restatement):
- Where you work: /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-foundation on branch dx/harness-foundation. THE CWD TRAP: your shell resets cwd on EVERY command — start every command with `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-foundation && `. The dispatcher created your worktree; if it is missing, STOP and report — never recreate it. Never read or measure code in the main checkout /home/viktoria/src/taskboard and never run a script from there; scratch files go under /var/tmp, never /tmp.
- Do not stage any Rust-relevant path (.rs, Cargo.toml, Cargo.lock, .cargo/*.toml) — that would turn the pre-commit hook into a gated clippy build. If you find the chunk needs one, STOP and report instead. If you ever run cargo it goes through scripts/memory-gate.sh — never bare, never --no-verify.
- The harness's own gates — which you create in this chunk — are, from harness/: `uv run ruff check .`, `uv run ruff format --check .`, `uv run mypy .`, `uv run pytest .`. From the moment each exists, run it after every change; all four are fast enough for the foreground. Quote every command you ran with its exit code.
- Long commands (>~5 min or >~600 s silent) run backgrounded with useful work between polls; no sleep-loop pollers; commit all landed work BEFORE any wait. Gate-lock deferral: when the lock is contended and no useful work remains, commit, report "gate deferred: lock held by <holder>", and end the stage. Never cargo mutants; never the coverage trio (CI's Code Coverage job is the oracle).
- Commits: `<type>(harness): <short-desc> (#2383)` plus a body; every commit stands alone; fixups are folded by amend/reword, never committed as duplicate-subject commits.
- Background hygiene: stop only background commands YOU started, by task id or PID — never by command pattern. Never print a token or credential.

1. Read, in order: .artifacts/templates/stage-digests/implementer.md; AGENTS.md; the design plan .artifacts/plans/2026-12-29-pipeline-harness-design-plan.md §3, §4, §5, §6, §15; the dispatch plan .artifacts/plans/2026-12-29-pipeline-harness-implementation-dispatch-plan.md §1 and §2; then the stage-1 plan .artifacts/plans/*-harness-foundation-plan.md in your worktree (its test catalogue, decisions and RED→GREEN order are binding; a deviation needs a recorded reason). The digest's Rust-only rules are inert for this package; its discipline rules bind.
2. Implement exactly per the stage-1 plan, TDD: write or flip the test first, see it fail for the expected reason, then implement. A failing new test is as likely a production bug as a test bug — judge both before changing anything. Never weaken a correct test to make it pass.
3. HARNESS HARD RULES (design §3, binding): a verb is a pure function over injected runners and a clock, returning a frozen dataclass or a typed error; errors are typed variants, never strings; argv is a list, never a shell string; every JSON document carries `schema` and `v`; no test touches the network; typed assertions only — never message, log or table text; no sleeps and no wall-clock reads in library code; fakes over mocks; no quality ceilings; Python 3.12 syntax only; mypy strict clean with no unjustified `type: ignore`; `[project] dependencies` stays empty.
4. Order of work: the package skeleton and the CI steps first (so CI can go green early), then config/clock/errors/runner, output, the log store, the verbs, the hook block and its fixture test, the docs sections last. Commit after each behaviour goes green; no WIP subjects.
5. Before every commit confirm `git diff --cached --name-only` contains no Rust-relevant path. The pre-commit hook's clippy step is expected to print the skip notice for this lane (#2211).
6. No push, no PR — shipping is stage 3's last task. Never merge; never touch main.
7. Backlog duty: the moment you find out-of-scope work, search first (`gh issue list --repo D4id4los/taskboard --search "<keywords>" --state all --limit 20`), then comment on the existing issue or file a `backlog:` one (full label set at filing; existing labels only); report the numbers. "No push" never means "no issues".

REPORT CONTRACT: your LAST message before you stop IS your report, and it ENDS with exactly one fenced yaml block keyed `harness_stage_report` (design §12) carrying: v: 1, chunk: 1, stage: 2, status (done | blocked | deferred), commits (shas), gates (a list of {cmd, exit, passed, failed}), tests_added, goldens_touched (an empty list), deviations, out_of_scope (a list of {title, body}), blocker. The block is data — chunk 7's parser is tested against the real blocks of chunks 1–6 — so produce it exactly.

Report before the block: every gate command verbatim with exit code and counts, the tests you added, each deviation from the plan with its reason, the issues filed or commented.
```

**Prompt 1.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk 1 of the pipeline-harness implementation dispatch plan ("foundation", branch dx/harness-foundation, issue #2383).

DISCIPLINE (binding — AGENTS.md and docs/agent_dispatch.org are the law; this is the restatement):
- Where you work: /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-foundation on branch dx/harness-foundation (recreate nothing; if missing, STOP and report). THE CWD TRAP: your shell resets cwd on EVERY command — start every command with `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-foundation && `. Never read or measure code in the main checkout /home/viktoria/src/taskboard and never run a script from there; scratch under /var/tmp.
- Do not stage any Rust-relevant path (.rs, Cargo.toml, Cargo.lock, .cargo/*.toml). The post-rebase verification pair below is the one sanctioned cargo use: it goes through scripts/memory-gate.sh — never bare, never --no-verify.
- The harness's own gates, from harness/: `uv run ruff check .`, `uv run ruff format --check .`, `uv run mypy .`, `uv run pytest .`. Quote every command you ran with its exit code.
- Long commands (>~5 min or >~600 s silent) run backgrounded with useful work between polls; no sleep-loop pollers; commit all landed work BEFORE any wait. Gate-lock deferral: when the lock is contended and no useful work remains, commit, report "gate deferred: lock held by <holder>", and end the stage. Never cargo mutants; never the coverage trio.
- Commits: `<type>(harness): <short-desc> (#2383)` plus a body; fix every finding by amend/reword — no duplicate-subject fixups; every commit still stands alone.
- Background hygiene: stop only background commands YOU started, by task id or PID — never by command pattern. Never print a token or credential.

1. Read .artifacts/templates/stage-digests/reviewer.md, AGENTS.md, the design plan .artifacts/plans/2026-12-29-pipeline-harness-design-plan.md §3–§6 and §15, the dispatch plan .artifacts/plans/2026-12-29-pipeline-harness-implementation-dispatch-plan.md §1 and §2 (the Acceptance list is your checklist; the code-quality mandate applies to you), and the stage-1 plan.

EVIDENCE BLOCK — stage 2's hand-off block, pasted by the dispatcher between the markers:
<<<EVIDENCE
(EVIDENCE)
EVIDENCE>>>
Do not re-run a command whose evidence you hold unless you doubt a specific result — then name the doubt and re-run that one thing.

2. Begin by rebasing onto main: `git fetch origin --prune`, rebase the branch onto origin/main (AGENTS §8's rebase dance; drop already-merged duplicates; resolve only real conflicts), then — because sequencer replays skip the pre-commit hook (#1796) — run `cargo fmt --all -- --check` and `scripts/memory-gate.sh cargo clippy --workspace --all-targets -- -D warnings` at the rewritten tip; push `--force-with-lease` only when history was rewritten. Then review the FULL branch diff versus the POST-rebase base (`git diff origin/main...HEAD`).
3. Functional focus — this chunk's specific traps: (a) `cli.py` imports no subprocess module and contains no logic beyond argument parsing and rendering (grep it); (b) a `--json` invocation that hits an internal error prints a JSON error document with the `schema`/`v` envelope and the mapped exit code — never a traceback (there is a test that forces it); (c) mypy strict is clean and every `type: ignore` carries a justifying comment — count them; (d) only Python 3.12 syntax is used; (e) `uv.lock` is committed and CI runs `uv sync --locked`; (f) the hook block guards on staged `harness/` paths, skips with a notice when uv is absent, and no comment line in the hook STARTS with the word "shellcheck" (SC1072 — the hook's own NOTE); (g) CI's pinned ShellCheck spelling is green: `uvx --from 'shellcheck-py==0.11.0.1' shellcheck -x scripts/*.sh tests/scripts/*.sh .githooks/*` (quote `shellcheck --version`); (h) the new fixture test has its own step in the check job (#1675) and no step name contains a space-hash; `python3 scripts/check-workflows.py --self-test && python3 scripts/check-workflows.py` exits 0; (i) `[project] dependencies` is empty; (j) the redactor covers every secret pattern the design §6 names, with one test per pattern; (k) the config seam resolves the main checkout through a symlink (the path-duality test); (l) no test touches the network and no library module reads the wall clock (grep `src/harness` for `datetime.now`, `time.time`).
4. Code-quality mandate: beyond functional review, evaluate (a) code quality: naming, comment discipline (comments state constraints, not narration), idiomatic use of the approved stack, no dead code or speculative generality, test quality per AGENTS §5; (b) the Single Responsibility Principle — for this package the SRP line is the design's module law (§4): cli.py contains no logic and no subprocess, a domain module never spawns a process directly, runner.py never knows what git is, the project seam is config.py and nothing else; (c) a single level of abstraction per function body. Findings are fixed on the branch like any other finding.
5. Test review is the core: no test weakened; new tests assert typed outcomes or structure, not text; no sleeps; each new test sits at the lowest layer that can observe its behaviour.
6. Ship — your scope ENDS at PR-open: push the branch, open the PR to main with `gh pr create` (body: summary, the gate evidence, `Closes #2383` and no other close keyword), and report the URL. Do NOT watch CI, do NOT tear down the worktree, do NOT close issues: the dispatcher owns the CI watch, teardown and at-merge closures. Never merge; never touch main.
7. Backlog duty: the moment you find out-of-scope work, search first (`gh issue list --repo D4id4los/taskboard --search "<keywords>" --state all --limit 20`), then comment on the existing issue or file a `backlog:` one (full label set at filing; existing labels only); report the numbers.

REPORT CONTRACT: your LAST message before you stop IS your report, and it ENDS with exactly one fenced yaml block keyed `harness_stage_report` (design §12) carrying: v: 1, chunk: 1, stage: 3, status, commits, gates, tests_added, goldens_touched (empty), deviations, out_of_scope, blocker.

Report before the block: verdict, findings (functional and mandate), what you fixed, the PR URL. Never merge; never touch main.
```

## 3. Chunk 2 — GitHub layer (`dx/harness-github`, #2384)

- **Covers** (normative: design §7; extends the package of chunk 1):
  1. `gh/client.py` — the repo-pinned `gh` client: argv lists, the
     bounded retry policy with the typed `RateLimited(reset_at)`, the
     idempotency key and the HTML-comment marker, every call logged.
  2. `gh/labels.py` — the label schema and its typed violations; the
     drift test against the `AGENTS.md` §7 table.
  3. `gh/issues.py` — reads (`label_list`, `issue_list`, `issue_get`,
     `issue_search`) and writes (`issue_create` with the
     search-before-create refusal, `issue_close` evidence-first,
     `issue_reopen` with new information, `issue_comment`,
     `issue_edit`, label add/remove/set, `issue_link` with the
     comment marker); `gh/pulls.py` — `pull_get`, `pull_checks` only.
  4. `gh/milestones.py` — the milestone verbs (operator amendment
     2026-12-29; design §7): list, create (idempotent by title),
     edit, close, and `issue_milestone_set`; the typed
     `MilestoneNotFound`.
  5. Verbs: `harness milestone list · create · edit · close`, `issue
     milestone-set <n> <title|none>`, `harness issue search <q>`,
     `issue show <n>`, `issue labels check [--all]`, and the write
     verbs — live reads for now (the cache arrives in chunk 3); a
     transport failure after the retries is the typed
     `Transport(cause)`, exit 5 (the outbox is chunk 3's).
  6. `templates/gh/`: issue body, evidence comment, closure comment.
- **Explicit non-goals**: no SQLite, no ranking, no due looks (chunk
  3); no PR orchestration (chunk 5); no wait loop on a rate limit.
- **Acceptance**:
  - [ ] A recording fake `gh` backs every test; **every write argv
        contains the pinned repository** (one property test over all
        write verbs); no write verb has a repository parameter.
  - [ ] The validator returns each typed violation variant; the
        `AGENTS.md` §7 drift test passes and goes red on a one-word
        edit of the table (demonstrated in the commit body).
  - [ ] `issue_create` refuses with `PossibleDuplicate(candidates)`
        without `--confirm-not-duplicate`; `issue_close` posts the
        evidence comment before closing (call order pinned);
        `issue_reopen` refuses without `--new-information`.
  - [ ] Retry policy under the fake clock and sleeper: five attempts
        on 5xx/transport, none on a rate limit, typed errors on other
        4xx; the replay of a marked write is a no-op (call count
        pinned).
  - [ ] Bodies are read from files; a token in any logged argv or
        body is redacted.
  - [ ] `harness issue labels check --all` exits 0 / 1 / 5 for
        all-conforming / violations / could-not-check.
  - [ ] Milestone verbs: `milestone_create` is idempotent by title
        (the fake counts one create for two calls);
        `issue_milestone_set` produces the repo-pinned `gh issue edit
        --milestone` argv and refuses `MilestoneNotFound` for an
        unknown title with zero calls; every milestone write argv
        carries the pinned repository.
  - [ ] Live smoke (only with `HARNESS_SMOKE=1`, never CI):
        `harness issue search "worktree" --json` and `labels check
        --all` against the real repository.

**Prompt 2.1 (planning):**

```text
You are the stage-1 PLANNING agent for chunk 2 of the pipeline-harness implementation dispatch plan ("GitHub layer", branch dx/harness-github, issue #2384) in the taskboard repo.

Where you work: /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-github on branch dx/harness-github, created by the dispatcher off the fetched origin/main. THE CWD TRAP: your shell resets cwd on EVERY command — start every command with `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-github && `. If the worktree is missing, STOP and report — never recreate it. Never read or measure code in the main checkout /home/viktoria/src/taskboard and never run a script from there; scratch files go under /var/tmp, never /tmp.

Precondition: `git rev-parse --abbrev-ref HEAD` prints dx/harness-github, and chunk 1 has landed — `ls harness/pyproject.toml harness/src/harness/logstore.py` succeeds and `git log --oneline -5 -- harness/` shows chunk 1's commits. If not, STOP and report instead of planning.

1. FIRST action: create your deliverable with its title and outline stub before any further reading — .artifacts/plans/<today>-harness-github-layer-plan.md (#2136).
2. Read, in order: AGENTS.md (§7's issue conventions and label table, §8's no-other-repositories rule); .artifacts/templates/stage-digests/planner.md; the design plan .artifacts/plans/2026-12-29-pipeline-harness-design-plan.md — §3, §4 (module law), §6 (the log store your client writes to), §7 (normative for this chunk), §16 (safety posture); the dispatch plan .artifacts/plans/2026-12-29-pipeline-harness-implementation-dispatch-plan.md §1 and §3. The digest's Rust-only rules are inert for this package; its discipline rules bind.
3. Read the seams you extend — all from chunk 1: harness/src/harness/runner.py, errors.py, logstore.py, output.py, config.py, cli.py and their tests under harness/tests/. Read scripts/lane-watch.sh lines 1–60 (how it classifies from gh output without ever touching GitHub in its tests) and scripts/pr-watch.sh lines 95–200 (its `gh … --json` field list and exit-code contract). Tests you must not break: every test under harness/tests/.
4. Measure before deciding (read-only `gh` calls against D4id4los/taskboard are fine; no writes): the exact `gh` subcommand and `--json` field set for each read verb (`gh issue list --json` offers body, closedAt, createdAt, labels, milestone, number, state, title, updatedAt — confirm on the installed gh); for each write verb whether `gh issue <verb>` or `gh api` is the better carrier, with the criterion that a verb needing the HTTP status or the rate-limit headers uses `gh api --include` so the classification is structural; how a transport failure, an HTTP error and a usage error are told apart from the process result WITHOUT matching message text.
5. Write the TDD-first chunk plan in the house [Plan] style. Settle, with a recorded decision each: the per-verb carrier and field sets above; the milestone verbs' carriers (REST for milestones, `gh issue edit --milestone` for assignment) and create's idempotency by title (operator amendment 2026-12-29; design §7); the client's error classification (typed variants from exit code and structured output); the retry and backoff constants as configuration; the similarity metric and threshold for search-before-create; the marker format and its placement in a body; the label schema table and the parser for the AGENTS.md §7 markdown table; the fake `gh` design (a recording fake through the runner, with canned JSON per call); the template files' exact text; the CLI wiring of each verb. Name every test (file and function) at the lowest layer that observes the behaviour — typed assertions, the recording fake, the injected clock and sleeper, no network, no sleeps, no text assertions — and give the RED→GREEN order per behaviour. The search-before-create test, the evidence-before-close ordering test and the AGENTS.md drift test each need their fixtures described. Resolve every open question with a recorded decision; a deviation from the design needs a recorded reason. This plan does not write stage prompts — the dispatch plan §3 carries them verbatim; cite them.
6. Commit it: `docs(plan): <subject> (#2384)` with a body. No implementation; no push; never --no-verify. You need no cargo command; if you ever run one it goes through scripts/memory-gate.sh.
7. Backlog duty: the moment you find out-of-scope work, search first (`gh issue list --repo D4id4los/taskboard --search "<keywords>" --state all --limit 20`), then comment on the existing issue or file a `backlog:` one (full label set at filing: backlog, a category, p1–p3, effort:*, scope:*; existing labels only); report the numbers. "No push" never means "no issues".

REPORT CONTRACT: your LAST message before you stop IS your report, and it ENDS with exactly one fenced yaml block keyed `harness_stage_report` (design §12) carrying: v: 1, chunk: 2, stage: 1, status (done | blocked | deferred), commits (shas), gates (a list of {cmd, exit, passed, failed}), tests_added, goldens_touched (an empty list), deviations, out_of_scope (a list of {title, body}), blocker. The block is data — chunk 7's parser is tested against the real blocks of chunks 1–6 — so produce it exactly.

Report: plan path, decisions (the per-verb carrier table in particular), risks, estimated diff size.
```

**Prompt 2.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk 2 of the pipeline-harness implementation dispatch plan ("GitHub layer", branch dx/harness-github, issue #2384).

DISCIPLINE (binding — AGENTS.md and docs/agent_dispatch.org are the law; this is the restatement):
- Where you work: /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-github on branch dx/harness-github. THE CWD TRAP: your shell resets cwd on EVERY command — start every command with `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-github && `. The dispatcher created your worktree; if it is missing, STOP and report — never recreate it. Never read or measure code in the main checkout /home/viktoria/src/taskboard and never run a script from there; scratch files go under /var/tmp, never /tmp.
- Do not stage any Rust-relevant path (.rs, Cargo.toml, Cargo.lock, .cargo/*.toml) — that would turn the pre-commit hook into a gated clippy build. If you find the chunk needs one, STOP and report instead. If you ever run cargo it goes through scripts/memory-gate.sh — never bare, never --no-verify.
- The harness's own gates, from harness/: `uv run ruff check .`, `uv run ruff format --check .`, `uv run mypy .`, `uv run pytest .` — fast enough for the foreground; run them after every change. Quote every command you ran with its exit code.
- Long commands (>~5 min or >~600 s silent) run backgrounded with useful work between polls; no sleep-loop pollers; commit all landed work BEFORE any wait. Gate-lock deferral: when the lock is contended and no useful work remains, commit, report "gate deferred: lock held by <holder>", and end the stage. Never cargo mutants; never the coverage trio (CI's Code Coverage job is the oracle).
- Commits: `<type>(harness): <short-desc> (#2384)` plus a body; every commit stands alone; fixups are folded by amend/reword, never committed as duplicate-subject commits.
- Background hygiene: stop only background commands YOU started, by task id or PID — never by command pattern. Never print a token or credential.

1. Read, in order: .artifacts/templates/stage-digests/implementer.md; AGENTS.md §7 and §8; the design plan .artifacts/plans/2026-12-29-pipeline-harness-design-plan.md §3, §4, §7, §16; the dispatch plan .artifacts/plans/2026-12-29-pipeline-harness-implementation-dispatch-plan.md §1 and §3; then the stage-1 plan .artifacts/plans/*-harness-github-layer-plan.md in your worktree (its per-verb carrier table, test catalogue, decisions and RED→GREEN order are binding; a deviation needs a recorded reason). The digest's Rust-only rules are inert for this package; its discipline rules bind.
2. Implement exactly per the stage-1 plan, TDD: write or flip the test first, see it fail for the expected reason, then implement. A failing new test is as likely a production bug as a test bug — judge both before changing anything. Never weaken a correct test to make it pass.
3. HARNESS HARD RULES (design §3, binding): a verb is a pure function over injected runners and a clock, returning a frozen dataclass or a typed error; errors are typed variants, never strings; argv is a list, never a shell string; bodies come from files, never inline strings; every JSON document carries `schema` and `v`; no test touches the network — `gh` is always the recording fake; typed assertions only; no sleeps and no wall-clock reads in library code; fakes over mocks; no quality ceilings; Python 3.12 syntax only; mypy strict clean with no unjustified `type: ignore`; `[project] dependencies` stays empty.
4. Order of work: the client and its error classification first, the label schema and validator (with the AGENTS.md drift test) next, then the read verbs, then each write verb with its guard, then the templates and the CLI wiring. Commit after each behaviour goes green; no WIP subjects.
5. THIS CHUNK'S OWN LAW (design §7): write verbs take no repository parameter and every write argv carries the pinned repository — by construction, not by convention; the label validator runs BEFORE the call, so a violation produces zero `gh` calls; `issue_close` posts the evidence comment first; `issue_reopen` refuses without new information; `issue_create` refuses on a similar open title unless confirmed; `milestone_create` is idempotent by title and an unknown milestone title is a typed refusal with zero `gh` calls; a replay of a marked write is a no-op; you never call `gh auth` in any form and never match gh's stderr text to classify an outcome.
6. Before every commit confirm `git diff --cached --name-only` contains no Rust-relevant path.
7. No push, no PR — shipping is stage 3's last task. Never merge; never touch main.
8. Backlog duty: the moment you find out-of-scope work, search first (`gh issue list --repo D4id4los/taskboard --search "<keywords>" --state all --limit 20`), then comment on the existing issue or file a `backlog:` one (full label set at filing; existing labels only); report the numbers. "No push" never means "no issues".

REPORT CONTRACT: your LAST message before you stop IS your report, and it ENDS with exactly one fenced yaml block keyed `harness_stage_report` (design §12) carrying: v: 1, chunk: 2, stage: 2, status (done | blocked | deferred), commits (shas), gates (a list of {cmd, exit, passed, failed}), tests_added, goldens_touched (an empty list), deviations, out_of_scope (a list of {title, body}), blocker. The block is data — chunk 7's parser is tested against the real blocks of chunks 1–6 — so produce it exactly.

Report before the block: every gate command verbatim with exit code and counts, the tests you added, each deviation from the plan with its reason, the issues filed or commented.
```

**Prompt 2.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk 2 of the pipeline-harness implementation dispatch plan ("GitHub layer", branch dx/harness-github, issue #2384).

DISCIPLINE (binding — AGENTS.md and docs/agent_dispatch.org are the law; this is the restatement):
- Where you work: /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-github on branch dx/harness-github (recreate nothing; if missing, STOP and report). THE CWD TRAP: your shell resets cwd on EVERY command — start every command with `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-github && `. Never read or measure code in the main checkout /home/viktoria/src/taskboard and never run a script from there; scratch under /var/tmp.
- Do not stage any Rust-relevant path (.rs, Cargo.toml, Cargo.lock, .cargo/*.toml). The post-rebase verification pair below is the one sanctioned cargo use: it goes through scripts/memory-gate.sh — never bare, never --no-verify.
- The harness's own gates, from harness/: `uv run ruff check .`, `uv run ruff format --check .`, `uv run mypy .`, `uv run pytest .`. Quote every command you ran with its exit code.
- Long commands (>~5 min or >~600 s silent) run backgrounded with useful work between polls; no sleep-loop pollers; commit all landed work BEFORE any wait. Gate-lock deferral: when the lock is contended and no useful work remains, commit, report "gate deferred: lock held by <holder>", and end the stage. Never cargo mutants; never the coverage trio.
- Commits: `<type>(harness): <short-desc> (#2384)` plus a body; fix every finding by amend/reword — no duplicate-subject fixups; every commit still stands alone.
- Background hygiene: stop only background commands YOU started, by task id or PID — never by command pattern. Never print a token or credential.

1. Read .artifacts/templates/stage-digests/reviewer.md, AGENTS.md §7 and §8, the design plan .artifacts/plans/2026-12-29-pipeline-harness-design-plan.md §3, §4, §7, §16, the dispatch plan .artifacts/plans/2026-12-29-pipeline-harness-implementation-dispatch-plan.md §1 and §3 (the Acceptance list is your checklist; the code-quality mandate applies to you), and the stage-1 plan.

EVIDENCE BLOCK — stage 2's hand-off block, pasted by the dispatcher between the markers:
<<<EVIDENCE
(EVIDENCE)
EVIDENCE>>>
Do not re-run a command whose evidence you hold unless you doubt a specific result — then name the doubt and re-run that one thing.

2. Begin by rebasing onto main: `git fetch origin --prune`, rebase the branch onto origin/main (AGENTS §8's rebase dance; drop already-merged duplicates; resolve only real conflicts), then — because sequencer replays skip the pre-commit hook (#1796) — run `cargo fmt --all -- --check` and `scripts/memory-gate.sh cargo clippy --workspace --all-targets -- -D warnings` at the rewritten tip; push `--force-with-lease` only when history was rewritten. Then review the FULL branch diff versus the POST-rebase base (`git diff origin/main...HEAD`).
3. Functional focus — this chunk's specific traps: (a) no write verb has a repository parameter (read every signature) and a property test proves every write argv carries the pinned repository; (b) the label validator runs before any `gh` call — the test pins zero calls on a violation; (c) `issue_close` posts the evidence comment before closing and `issue_reopen` refuses without new information (call-order tests present and unweakened); (d) `issue_create` refuses on a similar open title without the confirm flag; (e) the idempotency marker is an HTML comment, and the replay of a marked write makes no second call; (f) a rate limit is a typed outcome and is not retried; 5xx and transport errors are retried up to the configured bound under a fake clock; (g) gh's stderr text is never matched to classify an outcome — read the classification path line by line; (h) no call to `gh auth` in any form (grep); (i) every logged argv and body passes the redactor; (j) `harness issue labels check --all` exits 0 / 1 / 5 for conforming / violations / could-not-check; (k) the AGENTS.md §7 drift test is real — the commit body shows it going red on a one-word table edit; (l) bodies come from files; no inline body strings in the client; (m) the milestone verbs — create is idempotent by title (one create for two calls), assignment produces the repo-pinned `gh issue edit --milestone` argv, and an unknown title refuses with zero calls.
4. Code-quality mandate: beyond functional review, evaluate (a) code quality: naming, comment discipline (comments state constraints, not narration), idiomatic use of the approved stack, no dead code or speculative generality, test quality per AGENTS §5; (b) the Single Responsibility Principle — for this package the SRP line is the design's module law (§4): cli.py contains no logic and no subprocess, a domain module never spawns a process directly, runner.py never knows what git or gh is, the project seam is config.py and gh/labels.py and nothing else; (c) a single level of abstraction per function body. Findings are fixed on the branch like any other finding.
5. Test review is the core: no test weakened; new tests assert typed outcomes or structure, not text; no sleeps; each new test sits at the lowest layer that can observe its behaviour; no test reaches the network.
6. Ship — your scope ENDS at PR-open: push the branch, open the PR to main with `gh pr create` (body: summary, the gate evidence, `Closes #2384` and no other close keyword), and report the URL. Do NOT watch CI, do NOT tear down the worktree, do NOT close issues: the dispatcher owns the CI watch, teardown and at-merge closures. Never merge; never touch main.
7. Backlog duty: the moment you find out-of-scope work, search first (`gh issue list --repo D4id4los/taskboard --search "<keywords>" --state all --limit 20`), then comment on the existing issue or file a `backlog:` one (full label set at filing; existing labels only); report the numbers.

REPORT CONTRACT: your LAST message before you stop IS your report, and it ENDS with exactly one fenced yaml block keyed `harness_stage_report` (design §12) carrying: v: 1, chunk: 2, stage: 3, status, commits, gates, tests_added, goldens_touched (empty), deviations, out_of_scope, blocker.

Report before the block: verdict, findings (functional and mandate), what you fixed, the PR URL. Never merge; never touch main.
```

## 4. Chunk 3 — Issue store (`dx/harness-issue-store`, #2385)

- **Covers** (normative: design §8): `issues/store.py` (schema v1 and
  versioned migrations), `sync.py` (full dump, then incremental by
  `updatedAt` with the boundary second re-fetched), `rank.py` (pure),
  `due.py`, `outbox.py`; the verbs `issue sync`, cache-aware `issue
  show` / `issue search`, `issue rank [--top N]`, `issue due [--now]`,
  `issue snooze`, `issue look`, `issue outbox list` / `retry`;
  read-before-write wired into every acting verb of chunk 2; the
  outbox wired into chunk 2's write path.
- **Explicit non-goals**: no mirror semantics (no local edit of an
  issue's GitHub-owned fields); no merge of conflicting writes; no
  UI beyond a table; no second backend.
- **Acceptance**:
  - [ ] Every store test runs on a throwaway SQLite file under
        `tmp_path`; WAL and `busy_timeout` set; a fixture at schema v0
        is migrated forward in a test.
  - [ ] Sync: full then incremental with a recording fake `gh`; the
        cursor is the max `updatedAt`; a re-sync is idempotent (row
        counts and `fetched_at` semantics pinned).
  - [ ] Property tests (hypothesis) on `rank`: a total order,
        invariant under input permutation, tier precedence, the
        within-tier key order.
  - [ ] `issue due` under a `FrozenClock` with `--now`; unsnoozed
        `blocked-upstream` issues are listed as due.
  - [ ] Outbox: a transport failure queues exactly one row keyed by
        the idempotency key; `retry` replays it once (the fake counts
        calls) and a marked comment is not posted twice.
  - [ ] Read-before-write: `issue close` calls `issue_get` before
        anything else (call order pinned).
  - [ ] `issue show --json` carries `fetched_at`; `--refresh` forces
        a sync first.
  - [ ] No `datetime.now()`/`time.time()` in any library module
        (the reviewer greps `src/harness`).
  - [ ] Live smoke: `harness issue sync` then `harness issue rank
        --top 20 --json` against the real repository.

  - [ ] Live smoke: `harness issue sync` then `harness issue rank
        --top 20 --json` against the real repository.

**Prompt 3.1 (planning):**

```text
You are the stage-1 PLANNING agent for chunk 3 of the pipeline-harness implementation dispatch plan ("issue store", branch dx/harness-issue-store, issue #2385) in the taskboard repo.

Where you work: /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-issue-store on branch dx/harness-issue-store, created by the dispatcher off the fetched origin/main. THE CWD TRAP: your shell resets cwd on EVERY command — start every command with `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-issue-store && `. If the worktree is missing, STOP and report — never recreate it. Never read or measure code in the main checkout /home/viktoria/src/taskboard and never run a script from there; scratch files go under /var/tmp, never /tmp.

Precondition: `git rev-parse --abbrev-ref HEAD` prints dx/harness-issue-store, and chunk 2 has landed — `ls harness/src/harness/gh/client.py harness/src/harness/gh/issues.py` succeeds and `git log --oneline -5 -- harness/src/harness/gh/` shows chunk 2's commits. If not, STOP and report instead of planning.

1. FIRST action: create your deliverable with its title and outline stub before any further reading — .artifacts/plans/<today>-harness-issue-store-plan.md (#2136).
2. Read, in order: AGENTS.md §5 (the testing hard rules you apply to Python) and §7 (the issue conventions); .artifacts/templates/stage-digests/planner.md; the design plan .artifacts/plans/2026-12-29-pipeline-harness-design-plan.md — §3, §4, §8 (normative for this chunk), §15; the dispatch plan .artifacts/plans/2026-12-29-pipeline-harness-implementation-dispatch-plan.md §1 and §4. The digest's Rust-only rules are inert for this package; its discipline rules bind.
3. Read the seams you extend — from chunks 1 and 2: harness/src/harness/clock.py, runner.py, errors.py, config.py, logstore.py, output.py, cli.py, gh/client.py, gh/issues.py and their tests. Tests you must not break: every test under harness/tests/.
4. Measure before deciding (read-only `gh` calls against D4id4los/taskboard are fine; no writes): whether `gh issue list --search "updated:>=<timestamp>"` accepts an ISO-8601 timestamp and returns the boundary issue; record the answer and the fallback (all open plus recently closed) either way.
5. Write the TDD-first chunk plan in the house [Plan] style. Settle, with a recorded decision each: the DDL of schema v1 and the migration mechanism (a schema-version table and an ordered, idempotent migration list); sync's batch limits and the incremental query; the ranking key's milestone-order source (configuration); the tier names and their order; the default look cadence as configuration; the comment-marker grammar (`Blocked by: #12, #34` and `Relates: #7`) and a parser that is total on malformed input; the outbox states and the replay's transaction boundary; the one helper that performs read-before-write for every acting verb of chunk 2; how the recording fake `gh` serves paged sync fixtures. Name every test (file and function) at the lowest layer that observes the behaviour — typed assertions, throwaway SQLite files under tmp_path, the recording fake, the injected clock, no network, no sleeps, no text assertions — and give the RED→GREEN order per behaviour. The hypothesis properties of `rank` (a total order, invariant under permutation, tier precedence, the within-tier key) and the outbox exactly-once test need their strategies and fixtures described. Resolve every open question with a recorded decision; a deviation from the design needs a recorded reason. This plan does not write stage prompts — the dispatch plan §4 carries them verbatim; cite them.
6. Commit it: `docs(plan): <subject> (#2385)` with a body. No implementation; no push; never --no-verify. You need no cargo command; if you ever run one it goes through scripts/memory-gate.sh.
7. Backlog duty: the moment you find out-of-scope work, search first (`gh issue list --repo D4id4los/taskboard --search "<keywords>" --state all --limit 20`), then comment on the existing issue or file a `backlog:` one (full label set at filing: backlog, a category, p1–p3, effort:*, scope:*; existing labels only); report the numbers. "No push" never means "no issues".

REPORT CONTRACT: your LAST message before you stop IS your report, and it ENDS with exactly one fenced yaml block keyed `harness_stage_report` (design §12) carrying: v: 1, chunk: 3, stage: 1, status (done | blocked | deferred), commits (shas), gates (a list of {cmd, exit, passed, failed}), tests_added, goldens_touched (an empty list), deviations, out_of_scope (a list of {title, body}), blocker. The block is data — chunk 7's parser is tested against the real blocks of chunks 1–6 — so produce it exactly.

Report: plan path, decisions (the search-timestamp answer in particular), risks, estimated diff size.
```

**Prompt 3.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk 3 of the pipeline-harness implementation dispatch plan ("issue store", branch dx/harness-issue-store, issue #2385).

DISCIPLINE (binding — AGENTS.md and docs/agent_dispatch.org are the law; this is the restatement):
- Where you work: /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-issue-store on branch dx/harness-issue-store. THE CWD TRAP: your shell resets cwd on EVERY command — start every command with `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-issue-store && `. The dispatcher created your worktree; if it is missing, STOP and report — never recreate it. Never read or measure code in the main checkout /home/viktoria/src/taskboard and never run a script from there; scratch files go under /var/tmp, never /tmp.
- Do not stage any Rust-relevant path (.rs, Cargo.toml, Cargo.lock, .cargo/*.toml) — that would turn the pre-commit hook into a gated clippy build. If you find the chunk needs one, STOP and report instead. If you ever run cargo it goes through scripts/memory-gate.sh — never bare, never --no-verify.
- The harness's own gates, from harness/: `uv run ruff check .`, `uv run ruff format --check .`, `uv run mypy .`, `uv run pytest .` — fast enough for the foreground; run them after every change. Quote every command you ran with its exit code.
- Long commands (>~5 min or >~600 s silent) run backgrounded with useful work between polls; no sleep-loop pollers; commit all landed work BEFORE any wait. Gate-lock deferral: when the lock is contended and no useful work remains, commit, report "gate deferred: lock held by <holder>", and end the stage. Never cargo mutants; never the coverage trio (CI's Code Coverage job is the oracle).
- Commits: `<type>(harness): <short-desc> (#2385)` plus a body; every commit stands alone; fixups are folded by amend/reword, never committed as duplicate-subject commits.
- Background hygiene: stop only background commands YOU started, by task id or PID — never by command pattern. Never print a token or credential.

1. Read, in order: .artifacts/templates/stage-digests/implementer.md; AGENTS.md §5 and §7; the design plan .artifacts/plans/2026-12-29-pipeline-harness-design-plan.md §3, §4, §8, §15; the dispatch plan .artifacts/plans/2026-12-29-pipeline-harness-implementation-dispatch-plan.md §1 and §4; then the stage-1 plan .artifacts/plans/*-harness-issue-store-plan.md in your worktree (its DDL, test catalogue, decisions and RED→GREEN order are binding; a deviation needs a recorded reason). The digest's Rust-only rules are inert for this package; its discipline rules bind.
2. Implement exactly per the stage-1 plan, TDD: write or flip the test first, see it fail for the expected reason, then implement. A failing new test is as likely a production bug as a test bug — judge both before changing anything. Never weaken a correct test to make it pass.
3. HARNESS HARD RULES (design §3, binding): a verb is a pure function over injected runners and a clock, returning a frozen dataclass or a typed error; errors are typed variants, never strings; every JSON document carries `schema` and `v`; no test touches the network; typed assertions only; no sleeps and no wall-clock reads in library code; fakes over mocks; no quality ceilings; Python 3.12 syntax only; mypy strict clean with no unjustified `type: ignore`; `[project] dependencies` stays empty (the store is the standard library's sqlite3).
4. THIS CHUNK'S OWN LAW (design §8): GitHub stays authoritative — the store is a pull cache plus private enrichment and never edits a GitHub-owned field; every cached read carries `fetched_at`; every acting verb refreshes its target rows before it builds its request; `rank.py` is pure (it imports no IO); `now` reaches every function only through the injected clock, and the CLI's `--now` exists for tests and reports; a store write that fails on transport is queued, not retried in place, and its replay is a no-op when the marker is already on GitHub.
5. Before every commit confirm `git diff --cached --name-only` contains no Rust-relevant path.
6. No push, no PR — shipping is stage 3's last task. Never merge; never touch main.
7. Backlog duty: the moment you find out-of-scope work, search first (`gh issue list --repo D4id4los/taskboard --search "<keywords>" --state all --limit 20`), then comment on the existing issue or file a `backlog:` one (full label set at filing; existing labels only); report the numbers. "No push" never means "no issues".

REPORT CONTRACT: your LAST message before you stop IS your report, and it ENDS with exactly one fenced yaml block keyed `harness_stage_report` (design §12) carrying: v: 1, chunk: 3, stage: 2, status (done | blocked | deferred), commits (shas), gates (a list of {cmd, exit, passed, failed}), tests_added, goldens_touched (an empty list), deviations, out_of_scope (a list of {title, body}), blocker. The block is data — chunk 7's parser is tested against the real blocks of chunks 1–6 — so produce it exactly.

Report before the block: every gate command verbatim with exit code and counts, the tests you added, each deviation from the plan with its reason, the issues filed or commented.
```

**Prompt 3.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk 3 of the pipeline-harness implementation dispatch plan ("issue store", branch dx/harness-issue-store, issue #2385).

DISCIPLINE (binding — AGENTS.md and docs/agent_dispatch.org are the law; this is the restatement):
- Where you work: /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-issue-store on branch dx/harness-issue-store (recreate nothing; if missing, STOP and report). THE CWD TRAP: your shell resets cwd on EVERY command — start every command with `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-issue-store && `. Never read or measure code in the main checkout /home/viktoria/src/taskboard and never run a script from there; scratch under /var/tmp.
- Do not stage any Rust-relevant path (.rs, Cargo.toml, Cargo.lock, .cargo/*.toml). The post-rebase verification pair below is the one sanctioned cargo use: it goes through scripts/memory-gate.sh — never bare, never --no-verify.
- The harness's own gates, from harness/: `uv run ruff check .`, `uv run ruff format --check .`, `uv run mypy .`, `uv run pytest .`. Quote every command you ran with its exit code.
- Long commands (>~5 min or >~600 s silent) run backgrounded with useful work between polls; no sleep-loop pollers; commit all landed work BEFORE any wait. Gate-lock deferral: when the lock is contended and no useful work remains, commit, report "gate deferred: lock held by <holder>", and end the stage. Never cargo mutants; never the coverage trio.
- Commits: `<type>(harness): <short-desc> (#2385)` plus a body; fix every finding by amend/reword — no duplicate-subject fixups; every commit still stands alone.
- Background hygiene: stop only background commands YOU started, by task id or PID — never by command pattern. Never print a token or credential.

1. Read .artifacts/templates/stage-digests/reviewer.md, AGENTS.md §5 and §7, the design plan .artifacts/plans/2026-12-29-pipeline-harness-design-plan.md §3, §4, §8, §15, the dispatch plan .artifacts/plans/2026-12-29-pipeline-harness-implementation-dispatch-plan.md §1 and §4 (the Acceptance list is your checklist; the code-quality mandate applies to you), and the stage-1 plan.

EVIDENCE BLOCK — stage 2's hand-off block, pasted by the dispatcher between the markers:
<<<EVIDENCE
(EVIDENCE)
EVIDENCE>>>
Do not re-run a command whose evidence you hold unless you doubt a specific result — then name the doubt and re-run that one thing.

2. Begin by rebasing onto main: `git fetch origin --prune`, rebase the branch onto origin/main (AGENTS §8's rebase dance; drop already-merged duplicates; resolve only real conflicts), then — because sequencer replays skip the pre-commit hook (#1796) — run `cargo fmt --all -- --check` and `scripts/memory-gate.sh cargo clippy --workspace --all-targets -- -D warnings` at the rewritten tip; push `--force-with-lease` only when history was rewritten. Then review the FULL branch diff versus the POST-rebase base (`git diff origin/main...HEAD`).
3. Functional focus — this chunk's specific traps: (a) `rank.py` imports no IO module and is covered by the four hypothesis properties (total order, permutation invariance, tier precedence, within-tier key) — read the properties, not just their names; (b) no library module reads the wall clock (grep `src/harness` for `datetime.now`, `time.time`, `date.today`); `--now` is plumbed from the CLI into every function that needs an instant; (c) the SQLite file's default location is outside the checkout (a config test pins it) and every test injects a tmp_path store; WAL and busy_timeout are set on connect; (d) the migration test upgrades a v0 fixture and a second run is a no-op; (e) the sync cursor is the max `updatedAt` and a re-sync changes nothing (row-count and field assertions, not text); (f) every acting verb of chunk 2 calls the read-before-write helper first (a call-order test exists for close and for label-set); (g) the outbox queues exactly one row per idempotency key and the replay posts a marked comment at most once (the fake's call count is the assertion); (h) unsnoozed `blocked-upstream` issues appear in `issue due`; (i) the marker parser is total on malformed input (a fuzz-style property or an explicit malformed corpus); (j) no code path edits a GitHub-owned column locally.
4. Code-quality mandate: beyond functional review, evaluate (a) code quality: naming, comment discipline (comments state constraints, not narration), idiomatic use of the approved stack, no dead code or speculative generality, test quality per AGENTS §5; (b) the Single Responsibility Principle — for this package the SRP line is the design's module law (§4): cli.py contains no logic and no subprocess, a domain module never spawns a process directly, runner.py never knows what git or gh is, the project seam is config.py and gh/labels.py and nothing else; (c) a single level of abstraction per function body. Findings are fixed on the branch like any other finding.
5. Test review is the core: no test weakened; new tests assert typed outcomes or structure, not text; no sleeps; each new test sits at the lowest layer that can observe its behaviour; no test reaches the network.
6. Ship — your scope ENDS at PR-open: push the branch, open the PR to main with `gh pr create` (body: summary, the gate evidence, `Closes #2385` and no other close keyword), and report the URL. Do NOT watch CI, do NOT tear down the worktree, do NOT close issues: the dispatcher owns the CI watch, teardown and at-merge closures. Never merge; never touch main.
7. Backlog duty: the moment you find out-of-scope work, search first (`gh issue list --repo D4id4los/taskboard --search "<keywords>" --state all --limit 20`), then comment on the existing issue or file a `backlog:` one (full label set at filing; existing labels only); report the numbers.

REPORT CONTRACT: your LAST message before you stop IS your report, and it ENDS with exactly one fenced yaml block keyed `harness_stage_report` (design §12) carrying: v: 1, chunk: 3, stage: 3, status, commits, gates, tests_added, goldens_touched (empty), deviations, out_of_scope, blocker.

Report before the block: verdict, findings (functional and mandate), what you fixed, the PR URL. Never merge; never touch main.
```

## 5. Chunk 4 — Worktrees & build cache (`dx/harness-worktree-cache`, #2386)

- **Covers** (normative: design §9; extends the packages of chunks 1
  and 2 — independent of chunk 3):
  1. `worktrees/collect.py` — the per-worktree facts (git, upstream,
     the PR through chunk 2's client (`pull_get`); lease; `/proc/*/cwd`;
     the branch target dir from `target-dir-for-branch.sh --slug` and
     `--print-only` with size, break-down and warmth markers).
  2. `worktrees/status.py` — the pure classification and the table;
     `worktrees/leases.py` — the lease registry; `worktrees/doctor.py`
     — the current-copy doctor seam; `worktrees/lifecycle.py` —
     `create`, `prewarm`, `teardown`, `prune`.
  3. `cache/status.py` and `cache/target_dir.py`;
     `gates/memory_gate.py`, `gates/status.py` (wraps both gates'
     `--status`).
  4. Verbs: `harness wt status [--watch]`, `wt create`, `wt prewarm`,
     `wt teardown`, `wt prune [--apply]`, `harness cache status`,
     `cache prune [--apply]`, `harness gates status`.
- **Explicit non-goals**: no port of the doctor, no eviction logic of
  the harness's own, no dispatch (chunk 8), no cross-branch cache
  sharing (#1052), no change to any existing script.
- **Acceptance**:
  - [ ] Every class has one classification test in a throwaway
        fixture repository, and `leased` wins over `dirty`.
  - [ ] Each teardown guard has a RED test that proves the refusal
        and that no removal argv was produced; the guards are
        evaluated twice (the recording runner shows two evaluations,
        and a tree made dirty between them is refused).
  - [ ] `create` runs the doctor first; a fake doctor exiting 1
        produces `Refused(DoctorFloor)` and zero `git worktree add`
        calls; the doctor copy is written under `/var/tmp` and run
        with `WORKTREE_DOCTOR_ROOT` anchored at the main checkout.
  - [ ] `prewarm`'s argv and environment are exactly the law's §6
        spelling with `CARGO_TARGET_DIR` set (recorded; never
        executed for real in a test).
  - [ ] The only removal call in the package is
        `git -C <main checkout> worktree remove --force <absolute
        path>` followed by a `git worktree list` confirmation (the
        reviewer greps for `rm -rf`, `rmtree`, `os.remove`).
  - [ ] Leases: liveness from pid, boot_id and startticks with a fake
        `/proc`; a stale lease does not block teardown.
  - [ ] `wt status --json` and `cache status --json` carry their
        schema strings; one golden table each.
  - [ ] `gates status` composes both `--status` outputs (fakes).
  - [ ] No test touches a real worktree or
        `/var/tmp/taskboard-target`; every path is injected.
  - [ ] Live smoke (only with `HARNESS_SMOKE=1`): `harness wt status`,
        `harness cache status`, `harness gates status` on the real
        repository — reads only.

**Prompt 4.1 (planning):**

```text
You are the stage-1 PLANNING agent for chunk 4 of the pipeline-harness implementation dispatch plan ("worktrees and build cache", branch dx/harness-worktree-cache, issue #2386) in the taskboard repo.

Where you work: /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-worktree-cache on branch dx/harness-worktree-cache, created by the dispatcher off the fetched origin/main. THE CWD TRAP: your shell resets cwd on EVERY command — start every command with `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-worktree-cache && `. If the worktree is missing, STOP and report — never recreate it. Never read or measure code in the main checkout /home/viktoria/src/taskboard and never run a script from there; scratch files go under /var/tmp, never /tmp.

Precondition: `git rev-parse --abbrev-ref HEAD` prints dx/harness-worktree-cache, and chunks 1 and 2 have landed — `ls harness/pyproject.toml harness/src/harness/runner.py harness/src/harness/gh/client.py` succeeds and `git log --oneline -5 -- harness/src/harness/gh/` shows chunk 2's commits. If not, STOP and report instead of planning.

1. FIRST action: create your deliverable with its title and outline stub before any further reading — .artifacts/plans/<today>-harness-worktree-cache-plan.md (#2136).
2. Read, in order: AGENTS.md §5 and §8 (the worktree rules this chunk turns into code); .artifacts/templates/stage-digests/planner.md; docs/agent_dispatch.org §2 (the memory gate and the resource law) and §6 (worktree hygiene, the pre-warm ruling); the design plan .artifacts/plans/2026-12-29-pipeline-harness-design-plan.md — §1 facts 1, 8, 9, 10, 11; §3; §4; §9 (normative for this chunk); §15; §16; the dispatch plan .artifacts/plans/2026-12-29-pipeline-harness-implementation-dispatch-plan.md §1 and §5. The digest's Rust-only rules are inert for this package; its discipline rules bind.
3. Read the seams you wrap — READ them from your worktree, never run the main checkout's copies: scripts/worktree-doctor.sh (lines 1–130 and every KEEP/REMOVE decision; the env knobs), scripts/target-dir-for-branch.sh (all 198 lines), scripts/memory-gate.sh lines 1–110, scripts/run-quality-gates.sh lines 1–75, scripts/commit-clippy-mode.sh lines 77–125 (the warmth markers you will reuse), tests/scripts/worktree-doctor-test.sh lines 1–80 (the throwaway-repository fixture idiom you will imitate). Read the seams you extend from chunk 1: harness/src/harness/runner.py, clock.py, errors.py, config.py, logstore.py, output.py, cli.py and their tests. Tests you must not break: every test under harness/tests/.
4. Write the TDD-first chunk plan in the house [Plan] style. Settle, with a recorded decision each: the exact git command behind each collected fact and how facts are batched; the `/proc/*/cwd` scan's handling of unreadable entries; the `du` invocation and where the byte counts come from; the lease file format and the liveness predicate; the classification function's signature and the precedence table; the doctor seam's temp-file naming under /var/tmp and its cleanup; the teardown guard list as data — each guard a named function returning a typed refusal, evaluated twice; the prewarm argv and environment; the fakes (real git in tmp_path fixture repositories for classification, create and teardown; a fake doctor script; prewarm recorded, never executed); how `gates status` composes the two `--status` outputs. Name every test (file and function) at the lowest layer that observes the behaviour — typed assertions, the recording runner, the injected clock, no network, no sleeps, no text assertions — and give the RED→GREEN order per behaviour. Each teardown guard's RED test and the double-evaluation test need their fixtures described. Resolve every open question with a recorded decision; a deviation from the design needs a recorded reason. This plan does not write stage prompts — the dispatch plan §5 carries them verbatim; cite them.
5. Commit it: `docs(plan): <subject> (#2386)` with a body. No implementation; no push; never --no-verify. You need no cargo command; if you ever run one it goes through scripts/memory-gate.sh.
6. Backlog duty: the moment you find out-of-scope work, search first (`gh issue list --repo D4id4los/taskboard --search "<keywords>" --state all --limit 20`), then comment on the existing issue or file a `backlog:` one (full label set at filing: backlog, a category, p1–p3, effort:*, scope:*; existing labels only); report the numbers. "No push" never means "no issues".

REPORT CONTRACT: your LAST message before you stop IS your report, and it ENDS with exactly one fenced yaml block keyed `harness_stage_report` (design §12) carrying: v: 1, chunk: 4, stage: 1, status (done | blocked | deferred), commits (shas), gates (a list of {cmd, exit, passed, failed}), tests_added, goldens_touched (an empty list), deviations, out_of_scope (a list of {title, body}), blocker. The block is data — chunk 7's parser is tested against the real blocks of chunks 1–6 — so produce it exactly.

Report: plan path, decisions, risks, estimated diff size.
```

**Prompt 4.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk 4 of the pipeline-harness implementation dispatch plan ("worktrees and build cache", branch dx/harness-worktree-cache, issue #2386).

DISCIPLINE (binding — AGENTS.md and docs/agent_dispatch.org are the law; this is the restatement):
- Where you work: /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-worktree-cache on branch dx/harness-worktree-cache. THE CWD TRAP: your shell resets cwd on EVERY command — start every command with `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-worktree-cache && `. The dispatcher created your worktree; if it is missing, STOP and report — never recreate it. Never read or measure code in the main checkout /home/viktoria/src/taskboard and never run a script from there; scratch files go under /var/tmp, never /tmp.
- Do not stage any Rust-relevant path (.rs, Cargo.toml, Cargo.lock, .cargo/*.toml) — that would turn the pre-commit hook into a gated clippy build. If you find the chunk needs one, STOP and report instead. If you ever run cargo it goes through scripts/memory-gate.sh — never bare, never --no-verify.
- The harness's own gates, from harness/: `uv run ruff check .`, `uv run ruff format --check .`, `uv run mypy .`, `uv run pytest .` — fast enough for the foreground; run them after every change. Quote every command you ran with its exit code.
- Long commands (>~5 min or >~600 s silent) run backgrounded with useful work between polls; no sleep-loop pollers; commit all landed work BEFORE any wait. Gate-lock deferral: when the lock is contended and no useful work remains, commit, report "gate deferred: lock held by <holder>", and end the stage. Never cargo mutants; never the coverage trio (CI's Code Coverage job is the oracle).
- Commits: `<type>(harness): <short-desc> (#2386)` plus a body; every commit stands alone; fixups are folded by amend/reword, never committed as duplicate-subject commits.
- Background hygiene: stop only background commands YOU started, by task id or PID — never by command pattern. Never print a token or credential.

1. Read, in order: .artifacts/templates/stage-digests/implementer.md; AGENTS.md §5 and §8; docs/agent_dispatch.org §2 and §6; the design plan .artifacts/plans/2026-12-29-pipeline-harness-design-plan.md §3, §4, §9, §15, §16; the dispatch plan .artifacts/plans/2026-12-29-pipeline-harness-implementation-dispatch-plan.md §1 and §5; then the stage-1 plan .artifacts/plans/*-harness-worktree-cache-plan.md in your worktree (its per-fact command table, guard list, test catalogue, decisions and RED→GREEN order are binding; a deviation needs a recorded reason). The digest's Rust-only rules are inert for this package; its discipline rules bind.
2. Implement exactly per the stage-1 plan, TDD: write or flip the test first, see it fail for the expected reason, then implement. A failing new test is as likely a production bug as a test bug — judge both before changing anything. Never weaken a correct test to make it pass.
3. HARNESS HARD RULES (design §3, binding): a verb is a pure function over injected runners and a clock, returning a frozen dataclass or a typed error; errors are typed variants, never strings; argv is a list, never a shell string; every JSON document carries `schema` and `v`; typed assertions only; no sleeps and no wall-clock reads in library code; fakes over mocks; no quality ceilings; Python 3.12 syntax only; mypy strict clean with no unjustified `type: ignore`; `[project] dependencies` stays empty.
4. THIS CHUNK'S OWN LAW (design §9 and §16 — read both before writing a line): wrap, never port — the doctor, the target-dir helper and the memory gate are CALLED, never re-implemented, and no lock, floor, grace window or eviction rule gets a second copy in Python. The only removal your code performs is `git -C <main checkout> worktree remove --force <absolute path>` followed by a `git worktree list` confirmation — there is no `rm -rf`, no `rmtree`, no bulk loop, anywhere. `teardown` evaluates every named guard twice, immediately before the removal, and logs each guard's value. `create` runs a CURRENT copy of the doctor — `git show origin/main:scripts/worktree-doctor.sh` into a file under /var/tmp, with `WORKTREE_DOCTOR_ROOT` anchored at the main checkout — never the main checkout's on-disk file (#2286), and refuses on its nonzero exit before any worktree is created. Reads of the branch target dir use `target-dir-for-branch.sh --print-only`, never `--auto`. `prewarm` is the law's §6 spelling verbatim, under the memory gate. No test touches a real worktree or /var/tmp/taskboard-target: every path is injected, git runs only in throwaway fixture repositories under tmp_path, the doctor is a fake script, and prewarm is recorded, never executed.
5. Order of work: collect, status (pure classification), leases, doctor seam, lifecycle, cache, gates status; the golden tables last. Commit after each behaviour goes green; no WIP subjects.
6. Before every commit confirm `git diff --cached --name-only` contains no Rust-relevant path.
7. No push, no PR — shipping is stage 3's last task. Never merge; never touch main.
8. Backlog duty: the moment you find out-of-scope work, search first (`gh issue list --repo D4id4los/taskboard --search "<keywords>" --state all --limit 20`), then comment on the existing issue or file a `backlog:` one (full label set at filing; existing labels only); report the numbers. "No push" never means "no issues".

REPORT CONTRACT: your LAST message before you stop IS your report, and it ENDS with exactly one fenced yaml block keyed `harness_stage_report` (design §12) carrying: v: 1, chunk: 4, stage: 2, status (done | blocked | deferred), commits (shas), gates (a list of {cmd, exit, passed, failed}), tests_added, goldens_touched (an empty list), deviations, out_of_scope (a list of {title, body}), blocker. The block is data — chunk 7's parser is tested against the real blocks of chunks 1–6 — so produce it exactly.

Report before the block: every gate command verbatim with exit code and counts, the tests you added, each deviation from the plan with its reason, the issues filed or commented.
```

**Prompt 4.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk 4 of the pipeline-harness implementation dispatch plan ("worktrees and build cache", branch dx/harness-worktree-cache, issue #2386).

DISCIPLINE (binding — AGENTS.md and docs/agent_dispatch.org are the law; this is the restatement):
- Where you work: /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-worktree-cache on branch dx/harness-worktree-cache (recreate nothing; if missing, STOP and report). THE CWD TRAP: your shell resets cwd on EVERY command — start every command with `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-worktree-cache && `. Never read or measure code in the main checkout /home/viktoria/src/taskboard and never run a script from there; scratch under /var/tmp.
- Do not stage any Rust-relevant path (.rs, Cargo.toml, Cargo.lock, .cargo/*.toml). The post-rebase verification pair below is the one sanctioned cargo use: it goes through scripts/memory-gate.sh — never bare, never --no-verify.
- The harness's own gates, from harness/: `uv run ruff check .`, `uv run ruff format --check .`, `uv run mypy .`, `uv run pytest .`. Quote every command you ran with its exit code.
- Long commands (>~5 min or >~600 s silent) run backgrounded with useful work between polls; no sleep-loop pollers; commit all landed work BEFORE any wait. Gate-lock deferral: when the lock is contended and no useful work remains, commit, report "gate deferred: lock held by <holder>", and end the stage. Never cargo mutants; never the coverage trio.
- Commits: `<type>(harness): <short-desc> (#2386)` plus a body; fix every finding by amend/reword — no duplicate-subject fixups; every commit still stands alone.
- Background hygiene: stop only background commands YOU started, by task id or PID — never by command pattern. Never print a token or credential.

1. Read .artifacts/templates/stage-digests/reviewer.md, AGENTS.md §5 and §8, docs/agent_dispatch.org §6, the design plan .artifacts/plans/2026-12-29-pipeline-harness-design-plan.md §3, §4, §9, §15, §16, the dispatch plan .artifacts/plans/2026-12-29-pipeline-harness-implementation-dispatch-plan.md §1 and §5 (the Acceptance list is your checklist; the code-quality mandate applies to you), and the stage-1 plan.

EVIDENCE BLOCK — stage 2's hand-off block, pasted by the dispatcher between the markers:
<<<EVIDENCE
(EVIDENCE)
EVIDENCE>>>
Do not re-run a command whose evidence you hold unless you doubt a specific result — then name the doubt and re-run that one thing.

2. Begin by rebasing onto main: `git fetch origin --prune`, rebase the branch onto origin/main (AGENTS §8's rebase dance; drop already-merged duplicates; resolve only real conflicts), then — because sequencer replays skip the pre-commit hook (#1796) — run `cargo fmt --all -- --check` and `scripts/memory-gate.sh cargo clippy --workspace --all-targets -- -D warnings` at the rewritten tip; push `--force-with-lease` only when history was rewritten. Then review the FULL branch diff versus the POST-rebase base (`git diff origin/main...HEAD`).
3. Functional focus — this chunk's specific traps, each of which has destroyed real work in this repository's history: (a) grep the package for `rm -rf`, `rmtree`, `os.remove`, `unlink` and for any loop that removes more than one worktree — the only removal is `git -C <main checkout> worktree remove --force <absolute path>` plus the `git worktree list` confirmation (#395, #415, #1103); (b) every teardown guard is evaluated twice immediately before the removal, and the double-evaluation test really makes the tree dirty between the two (read the test); a live lease, a dirty tree, an unpushed commit, the branch `main`, and a path outside the worktree parent each refuse with a typed reason and zero removal argv; (c) the doctor seam runs a CURRENT copy (`git show origin/main:…` into /var/tmp, `WORKTREE_DOCTOR_ROOT` anchored) — never the main checkout's on-disk file (#2286) — and a nonzero exit produces no `git worktree add`; (d) no second copy of a lock, floor, grace window or eviction rule exists in Python: grep for `8192`, `200`, `WORKTREE_DOCTOR_`, `flock` in src/harness/worktrees and src/harness/cache — a number that must exist comes from the script's output or from config, never re-derived; (e) reads of the target dir use `--print-only`; `--auto` appears in no read path; (f) `prewarm`'s recorded argv and env equal docs/agent_dispatch.org §6's spelling; (g) the classification table's precedence is pinned by tests, `leased` over `dirty` included; an unregistered `*-WT-*` directory is reported as foreign and never touched; (h) physical path resolution is tested through a symlink (the path duality); (i) no test touches a real worktree or /var/tmp/taskboard-target — grep the tests for those paths; (j) `/proc/*/cwd` scanning is total on unreadable entries; sizes come from one `du` per directory, not from a Python walk.
4. Code-quality mandate: beyond functional review, evaluate (a) code quality: naming, comment discipline (comments state constraints, not narration), idiomatic use of the approved stack, no dead code or speculative generality, test quality per AGENTS §5; (b) the Single Responsibility Principle — for this package the SRP line is the design's module law (§4): cli.py contains no logic and no subprocess, a domain module never spawns a process directly, runner.py never knows what git is, the project seam is config.py and nothing else; status.py is pure; (c) a single level of abstraction per function body. Findings are fixed on the branch like any other finding.
5. Test review is the core: no test weakened; new tests assert typed outcomes or structure, not text; no sleeps; each new test sits at the lowest layer that can observe its behaviour; no test reaches the network or a real worktree.
6. Ship — your scope ENDS at PR-open: push the branch, open the PR to main with `gh pr create` (body: summary, the gate evidence, `Closes #2386` and no other close keyword), and report the URL. Do NOT watch CI, do NOT tear down the worktree, do NOT close issues: the dispatcher owns the CI watch, teardown and at-merge closures. Never merge; never touch main.
7. Backlog duty: the moment you find out-of-scope work, search first (`gh issue list --repo D4id4los/taskboard --search "<keywords>" --state all --limit 20`), then comment on the existing issue or file a `backlog:` one (full label set at filing; existing labels only); report the numbers.

REPORT CONTRACT: your LAST message before you stop IS your report, and it ENDS with exactly one fenced yaml block keyed `harness_stage_report` (design §12) carrying: v: 1, chunk: 4, stage: 3, status, commits, gates, tests_added, goldens_touched (empty), deviations, out_of_scope, blocker.

Report before the block: verdict, findings (functional and mandate), what you fixed, the PR URL. Never merge; never touch main.
```

## 6. Chunk 5 — PR management (`dx/harness-pr`, #2387)

- **Covers** (normative: design §10; extends chunks 1 and 2):
  1. `pr/watch.py` — `status` (wraps `scripts/pr-watch.sh status <pr>
     --json`, parses its document), `wait`, `rebase`; the typed
     outcome per exit code.
  2. `pr/open.py` — push with `-u`, then the repo-pinned `gh pr
     create` through chunk 2's client; returns an existing PR for the
     head instead of duplicating; `templates/pr/body.md`.
  3. `pr/bundle.py` — the failure dossier: failed checks with
     excerpts, full logs from `gh run view <run> --log-failed` (the
     last 400 lines of each in `bundles/bundle-<n>.md`, the complete
     logs beside it), state, base and head SHAs, diffstat, commits.
  4. `pr/merge_watch.py` — polls to `MERGED`/`CLOSED`; never merges.
  5. `pr/merge.py` — the guarded merge on green (operator ruling
     2026-12-29; design §10): the seven typed refusals, the required
     contexts read from the repository ruleset, `gh pr merge --rebase`
     and nothing else, confirmation through `watch-merge`.
  6. Verbs: `harness pr status · wait · rebase · open · bundle ·
     watch-merge · merge`.
- **Explicit non-goals**: no re-derivation of a check state (the
  script's `--json` document is the contract); no merge other than
  through `pr merge`'s guards (never `--admin`, never `--auto`, never
  past a failing or pending check); no issue writes (the at-merge
  closures are chunk 8's); no fix of the flaky
  `pr-watch-test.sh` case (#1966); no edit to `scripts/pr-watch.sh`.
- **Acceptance**:
  - [ ] `pr status` parses a canned `pr-watch.sh status --json`
        document (the field set of `scripts/pr-watch.sh:179-193`)
        into the typed status; the exit mapping 0/1/2/3/4/5 is pinned
        by one test per code.
  - [ ] `wait` yields each outcome (`Green`, `Failing`,
        `BehindOrDirty`, `PendingTimeout`, `PrClosed`) from a fake
        `pr-watch.sh` under the fake clock and sleeper.
  - [ ] `rebase` exit 5 → `RebaseConflict`.
  - [ ] `open` pushes with `-u` BEFORE creating (order pinned) and
        returns the existing PR when one exists (no second create);
        the create argv carries the pinned repository.
  - [ ] `bundle` builds the dossier from canned check rows and a fake
        `gh run view --log-failed`: truncation to the last 400 lines
        in the `.md`, the full log beside it, both referenced by the
        returned object; numbering is monotonic per run; the text is
        redacted.
  - [ ] `watch-merge` stops at `MERGED` and at `CLOSED` under the
        fake clock.
  - [ ] Exactly one argv builder can produce `gh pr merge`; it lives
        in `pr/merge.py`; its output is always `gh pr merge <n> --repo
        D4id4los/taskboard --rebase`; each of the seven refusals has
        a test that pins zero merge argv; the required contexts come
        from a faked ruleset read; every force flag in the package is
        `--force-with-lease`.
  - [ ] `tests/scripts/pr-watch-test.sh` is untouched by the diff.
  - [ ] Live smoke (only with `HARNESS_SMOKE=1`): `harness pr status
        <an open PR>` — a read.

**Prompt 5.1 (planning):**

```text
You are the stage-1 PLANNING agent for chunk 5 of the pipeline-harness implementation dispatch plan ("PR management", branch dx/harness-pr, issue #2387) in the taskboard repo.

Where you work: /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-pr on branch dx/harness-pr, created by the dispatcher off the fetched origin/main. THE CWD TRAP: your shell resets cwd on EVERY command — start every command with `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-pr && `. If the worktree is missing, STOP and report — never recreate it. Never read or measure code in the main checkout /home/viktoria/src/taskboard and never run a script from there; scratch files go under /var/tmp, never /tmp.

Precondition: `git rev-parse --abbrev-ref HEAD` prints dx/harness-pr, and chunks 1 and 2 have landed — `ls harness/pyproject.toml harness/src/harness/gh/client.py harness/src/harness/gh/pulls.py` succeeds and `git log --oneline -5 -- harness/src/harness/gh/` shows chunk 2's commits. If not, STOP and report instead of planning.

1. FIRST action: create your deliverable with its title and outline stub before any further reading — .artifacts/plans/<today>-harness-pr-management-plan.md (#2136).
2. Read, in order: AGENTS.md §5 and §8 (the PR and push rules this chunk turns into code); .artifacts/templates/stage-digests/planner.md; docs/agent_dispatch.org §2 (the dispatcher owns the CI watch) and §8; the design plan .artifacts/plans/2026-12-29-pipeline-harness-design-plan.md — §1 fact 7; §3; §4; §10 (normative for this chunk); §15; §16; the dispatch plan .artifacts/plans/2026-12-29-pipeline-harness-implementation-dispatch-plan.md §1 and §6. The digest's Rust-only rules are inert for this package; its discipline rules bind.
3. Read the seams you wrap and extend — from your worktree, never the main checkout's copies: scripts/pr-watch.sh (all 366 lines — its usage block, the exit contract at line 46, the `--json` document at lines 179–193 and its flag at 223, the `GH`/`GIT` seams), tests/scripts/pr-watch-test.sh (the fake-gh fixture idiom; its case 1 is a known flaky observation, #1966 — you do not touch it), and from chunks 1 and 2: harness/src/harness/runner.py, clock.py, errors.py, config.py, logstore.py, output.py, cli.py, gh/client.py, gh/pulls.py and their tests. Tests you must not break: every test under harness/tests/ and every tests/scripts/*-test.sh.
4. Write the TDD-first chunk plan in the house [Plan] style. Settle, with a recorded decision each: the merge verb's guard list as data — the seven typed refusals, how the required contexts are read from the repository ruleset (faked in tests), the `HeadDrifted` comparison against the verified SHA — and the exact `gh pr merge` argv (operator ruling 2026-12-29; design §10); the parser for the script's `--json` document and the typed status it produces; the outcome type per exit code for `wait`; `wait`'s timeout and interval defaults (the script's own are 90 minutes and 30 seconds); `open`'s existing-PR detection (`gh pr list --head`), its push step, and the body template's exact text; the bundle's dataclass, the `gh run view --log-failed` invocation, the truncation rule and the file layout under the run directory; `watch-merge`'s defaults; the fakes (a fake `pr-watch.sh` driven through the recording runner with canned JSON and exit codes; the recording `gh` fake). Name every test (file and function) at the lowest layer that observes the behaviour — typed assertions, the fakes, the injected clock and sleeper, no network, no sleeps, no text assertions — and give the RED→GREEN order per behaviour. The one-test-per-exit-code mapping and the push-before-create ordering test need their fixtures described. Resolve every open question with a recorded decision; a deviation from the design needs a recorded reason. This plan does not write stage prompts — the dispatch plan §6 carries them verbatim; cite them.
5. Commit it: `docs(plan): <subject> (#2387)` with a body. No implementation; no push; never --no-verify. You need no cargo command; if you ever run one it goes through scripts/memory-gate.sh.
6. Backlog duty: the moment you find out-of-scope work, search first (`gh issue list --repo D4id4los/taskboard --search "<keywords>" --state all --limit 20`), then comment on the existing issue or file a `backlog:` one (full label set at filing: backlog, a category, p1–p3, effort:*, scope:*; existing labels only); report the numbers. "No push" never means "no issues".

REPORT CONTRACT: your LAST message before you stop IS your report, and it ENDS with exactly one fenced yaml block keyed `harness_stage_report` (design §12) carrying: v: 1, chunk: 5, stage: 1, status (done | blocked | deferred), commits (shas), gates (a list of {cmd, exit, passed, failed}), tests_added, goldens_touched (an empty list), deviations, out_of_scope (a list of {title, body}), blocker. The block is data — chunk 7's parser is tested against the real blocks of chunks 1–6 — so produce it exactly.

Report: plan path, decisions, risks, estimated diff size.
```

**Prompt 5.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk 5 of the pipeline-harness implementation dispatch plan ("PR management", branch dx/harness-pr, issue #2387).

DISCIPLINE (binding — AGENTS.md and docs/agent_dispatch.org are the law; this is the restatement):
- Where you work: /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-pr on branch dx/harness-pr. THE CWD TRAP: your shell resets cwd on EVERY command — start every command with `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-pr && `. The dispatcher created your worktree; if it is missing, STOP and report — never recreate it. Never read or measure code in the main checkout /home/viktoria/src/taskboard and never run a script from there; scratch files go under /var/tmp, never /tmp.
- Do not stage any Rust-relevant path (.rs, Cargo.toml, Cargo.lock, .cargo/*.toml) — that would turn the pre-commit hook into a gated clippy build. If you find the chunk needs one, STOP and report instead. If you ever run cargo it goes through scripts/memory-gate.sh — never bare, never --no-verify.
- The harness's own gates, from harness/: `uv run ruff check .`, `uv run ruff format --check .`, `uv run mypy .`, `uv run pytest .` — fast enough for the foreground; run them after every change. Quote every command you ran with its exit code.
- Long commands (>~5 min or >~600 s silent) run backgrounded with useful work between polls; no sleep-loop pollers; commit all landed work BEFORE any wait. Gate-lock deferral: when the lock is contended and no useful work remains, commit, report "gate deferred: lock held by <holder>", and end the stage. Never cargo mutants; never the coverage trio (CI's Code Coverage job is the oracle).
- Commits: `<type>(harness): <short-desc> (#2387)` plus a body; every commit stands alone; fixups are folded by amend/reword, never committed as duplicate-subject commits.
- Background hygiene: stop only background commands YOU started, by task id or PID — never by command pattern. Never print a token or credential.

1. Read, in order: .artifacts/templates/stage-digests/implementer.md; AGENTS.md §5 and §8; docs/agent_dispatch.org §2; the design plan .artifacts/plans/2026-12-29-pipeline-harness-design-plan.md §3, §4, §10, §15, §16; the dispatch plan .artifacts/plans/2026-12-29-pipeline-harness-implementation-dispatch-plan.md §1 and §6; then the stage-1 plan .artifacts/plans/*-harness-pr-management-plan.md in your worktree (its parser design, outcome table, test catalogue, decisions and RED→GREEN order are binding; a deviation needs a recorded reason). The digest's Rust-only rules are inert for this package; its discipline rules bind.
2. Implement exactly per the stage-1 plan, TDD: write or flip the test first, see it fail for the expected reason, then implement. A failing new test is as likely a production bug as a test bug — judge both before changing anything. Never weaken a correct test to make it pass.
3. HARNESS HARD RULES (design §3, binding): a verb is a pure function over injected runners and a clock, returning a frozen dataclass or a typed error; errors are typed variants, never strings; argv is a list, never a shell string; bodies come from files, never inline strings; every JSON document carries `schema` and `v`; no test touches the network — `gh` and `pr-watch.sh` are always fakes; typed assertions only; no sleeps and no wall-clock reads in library code; fakes over mocks; no quality ceilings; Python 3.12 syntax only; mypy strict clean with no unjustified `type: ignore`; `[project] dependencies` stays empty.
4. THIS CHUNK'S OWN LAW (design §10 and §16): wrap, never port — `scripts/pr-watch.sh` is CALLED and its `--json` document is the contract; a field you need and it does not offer is a `backlog:` issue against the script, never a local re-derivation of a check state, and the script itself is not edited in this chunk. The package merges in exactly one place — `pr merge` — and only through its guards: every required check green against the ruleset's own list, `mergeStateStatus` `CLEAN`, the verified head, base `main`; the argv is `gh pr merge <n> --repo D4id4los/taskboard --rebase` and never `--admin`, `--auto` or `--force` (operator ruling 2026-12-29; design §10). Every other force flag is `--force-with-lease` — a plain `--force` exists nowhere in src/. `pr create` carries the pinned repository. `open` pushes with `-u` before it creates and never creates a second PR for the same head. The bundle's text passes the redactor before it is written.
5. Order of work: the status parser and the exit mapping first, then `wait`, `rebase`, `open`, the bundle, `merge_watch`. Commit after each behaviour goes green; no WIP subjects.
6. Before every commit confirm `git diff --cached --name-only` contains no Rust-relevant path and does not contain tests/scripts/pr-watch-test.sh.
7. No push, no PR — shipping is stage 3's last task. Never merge; never touch main.
8. Backlog duty: the moment you find out-of-scope work, search first (`gh issue list --repo D4id4los/taskboard --search "<keywords>" --state all --limit 20`), then comment on the existing issue or file a `backlog:` one (full label set at filing; existing labels only); report the numbers. "No push" never means "no issues".

REPORT CONTRACT: your LAST message before you stop IS your report, and it ENDS with exactly one fenced yaml block keyed `harness_stage_report` (design §12) carrying: v: 1, chunk: 5, stage: 2, status (done | blocked | deferred), commits (shas), gates (a list of {cmd, exit, passed, failed}), tests_added, goldens_touched (an empty list), deviations, out_of_scope (a list of {title, body}), blocker. The block is data — chunk 7's parser is tested against the real blocks of chunks 1–6 — so produce it exactly.

Report before the block: every gate command verbatim with exit code and counts, the tests you added, each deviation from the plan with its reason, the issues filed or commented.
```

**Prompt 5.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk 5 of the pipeline-harness implementation dispatch plan ("PR management", branch dx/harness-pr, issue #2387).

DISCIPLINE (binding — AGENTS.md and docs/agent_dispatch.org are the law; this is the restatement):
- Where you work: /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-pr on branch dx/harness-pr (recreate nothing; if missing, STOP and report). THE CWD TRAP: your shell resets cwd on EVERY command — start every command with `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-pr && `. Never read or measure code in the main checkout /home/viktoria/src/taskboard and never run a script from there; scratch under /var/tmp.
- Do not stage any Rust-relevant path (.rs, Cargo.toml, Cargo.lock, .cargo/*.toml). The post-rebase verification pair below is the one sanctioned cargo use: it goes through scripts/memory-gate.sh — never bare, never --no-verify.
- The harness's own gates, from harness/: `uv run ruff check .`, `uv run ruff format --check .`, `uv run mypy .`, `uv run pytest .`. Quote every command you ran with its exit code.
- Long commands (>~5 min or >~600 s silent) run backgrounded with useful work between polls; no sleep-loop pollers; commit all landed work BEFORE any wait. Gate-lock deferral: when the lock is contended and no useful work remains, commit, report "gate deferred: lock held by <holder>", and end the stage. Never cargo mutants; never the coverage trio.
- Commits: `<type>(harness): <short-desc> (#2387)` plus a body; fix every finding by amend/reword — no duplicate-subject fixups; every commit still stands alone.
- Background hygiene: stop only background commands YOU started, by task id or PID — never by command pattern. Never print a token or credential.

1. Read .artifacts/templates/stage-digests/reviewer.md, AGENTS.md §5 and §8, docs/agent_dispatch.org §2, the design plan .artifacts/plans/2026-12-29-pipeline-harness-design-plan.md §3, §4, §10, §15, §16, the dispatch plan .artifacts/plans/2026-12-29-pipeline-harness-implementation-dispatch-plan.md §1 and §6 (the Acceptance list is your checklist; the code-quality mandate applies to you), and the stage-1 plan.

EVIDENCE BLOCK — stage 2's hand-off block, pasted by the dispatcher between the markers:
<<<EVIDENCE
(EVIDENCE)
EVIDENCE>>>
Do not re-run a command whose evidence you hold unless you doubt a specific result — then name the doubt and re-run that one thing.

2. Begin by rebasing onto main: `git fetch origin --prune`, rebase the branch onto origin/main (AGENTS §8's rebase dance; drop already-merged duplicates; resolve only real conflicts), then — because sequencer replays skip the pre-commit hook (#1796) — run `cargo fmt --all -- --check` and `scripts/memory-gate.sh cargo clippy --workspace --all-targets -- -D warnings` at the rewritten tip; push `--force-with-lease` only when history was rewritten. Then review the FULL branch diff versus the POST-rebase base (`git diff origin/main...HEAD`).
3. Functional focus — this chunk's specific traps: (a) exactly one builder produces `gh pr merge` (grep src/ for `pr merge`, `merge`, `--merge`, `--auto`, `--admin`): it is `pr/merge.py`, its argv is always repository-pinned with `--rebase`, and each of the seven refusals is pinned to produce zero merge argv — read the guard code line by line; (b) every force flag in src/ is `--force-with-lease` — grep for `--force` and read each hit; (c) the exit mapping is pinned one test per code 0–5 and matches scripts/pr-watch.sh:46; (d) `pr-watch.sh`'s `--json` document is the only source of a check state — grep src/harness/pr for any second derivation (a `gh pr checks`, `gh run list`, or a mergeStateStatus computation of its own besides what the script returns); (e) `open` pushes with `-u` before creating, returns the existing PR for a head, and its create argv carries the pinned repository; (f) the bundle truncates to the last 400 lines in the `.md` and keeps the full log beside it, numbers monotonically per run, and is redacted; (g) `wait`'s outcomes are produced from the fake script's exit codes under a fake clock — no real time passes in the test suite (grep tests for `sleep`); (h) scripts/pr-watch.sh and tests/scripts/pr-watch-test.sh are byte-unchanged (`git diff origin/main...HEAD --stat -- scripts/pr-watch.sh tests/scripts/pr-watch-test.sh` is empty); (i) `watch-merge` stops at MERGED and at CLOSED and performs no write.
4. Code-quality mandate: beyond functional review, evaluate (a) code quality: naming, comment discipline (comments state constraints, not narration), idiomatic use of the approved stack, no dead code or speculative generality, test quality per AGENTS §5; (b) the Single Responsibility Principle — for this package the SRP line is the design's module law (§4): cli.py contains no logic and no subprocess, a domain module never spawns a process directly, runner.py never knows what gh or pr-watch is, the project seam is config.py and nothing else; the parser is pure over the document; (c) a single level of abstraction per function body. Findings are fixed on the branch like any other finding.
5. Test review is the core: no test weakened; new tests assert typed outcomes or structure, not text; no sleeps; each new test sits at the lowest layer that can observe its behaviour; no test reaches the network.
6. Ship — your scope ENDS at PR-open: push the branch, open the PR to main with `gh pr create` (body: summary, the gate evidence, `Closes #2387` and no other close keyword), and report the URL. Do NOT watch CI, do NOT tear down the worktree, do NOT close issues: the dispatcher owns the CI watch, teardown and at-merge closures. Never merge; never touch main.
7. Backlog duty: the moment you find out-of-scope work, search first (`gh issue list --repo D4id4los/taskboard --search "<keywords>" --state all --limit 20`), then comment on the existing issue or file a `backlog:` one (full label set at filing; existing labels only); report the numbers.

REPORT CONTRACT: your LAST message before you stop IS your report, and it ENDS with exactly one fenced yaml block keyed `harness_stage_report` (design §12) carrying: v: 1, chunk: 5, stage: 3, status, commits, gates, tests_added, goldens_touched (empty), deviations, out_of_scope, blocker.

Report before the block: verdict, findings (functional and mandate), what you fixed, the PR URL. Never merge; never touch main.
```

## 7. Chunk 6 — Commit lint (`dx/harness-commit-lint`, #2388)

- **Covers** (normative: design §11; ruling Q9 assumed "not yet"):
  1. `commitlint/lint.py` — the pure message lint (the measured
     subject rules, `MissingBody`, duplicate subjects in a range) and
     the pure diff lint (the SPDX tier of a new `.rs` file by crate;
     the `forbid(unsafe_code)` warning).
  2. `commitlint/range.py` — enumerating a commit range and reading
     each commit's message and added files through the runner.
  3. Verbs: `harness commit lint --message-file <f>`, `harness commit
     lint --range <base>..<head>`, `harness commit make
     --message-file <f> -- <paths…>`.
  4. `harness/hooks/commit-msg` — the shim, built and tested but
     living OUTSIDE `.githooks/` until ruling Q9.
- **Explicit non-goals**: no enabling of the hook; no change to
  `.githooks/`; no rule that lands below the measured 99 % conformance
  (a rule that would reject real history is wrong, not history); no
  body-length or case rules.
- **Acceptance**:
  - [ ] The stage-1 plan and the first implementation commit quote
        the conformance table: every candidate rule against the
        landed subjects of `origin/main`, with its rate.
  - [ ] One test per violation variant and per warning; warnings
        never change the exit code; the fixture subject
        `fix(ui): Tab walks into the staged track-entry calendar
        (#2277)` passes (no case rule).
  - [ ] `lint_commit_diff` on fixture trees: a new `.rs` under
        `crates/taskboard-app` without the AGPL header →
        `MissingSpdx(taskboard-app, agpl)`; under
        `crates/taskboard-domain` with `MIT OR Apache-2.0` → clean.
  - [ ] `--range` on a fixture repository with a duplicated subject
        → `DuplicateSubject`; merge commits are skipped.
  - [ ] `commit make` commits with hooks on: in a fixture repository
        whose pre-commit hook fails, the commit is refused and the
        exit code propagates; no argv in the package contains
        `--no-verify`.
  - [ ] The shim skips with a notice when uv is absent (a stub-`uv`
        fixture test in the `tests/scripts/pre-commit-shellcheck-test.sh`
        idiom) and is not installed by this chunk.
  - [ ] Stage 3 runs `uv run harness commit lint --range
        origin/main..HEAD` on this very branch and it exits 0.

**Prompt 6.1 (planning):**

```text
You are the stage-1 PLANNING agent for chunk 6 of the pipeline-harness implementation dispatch plan ("commit lint", branch dx/harness-commit-lint, issue #2388) in the taskboard repo.

Where you work: /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-commit-lint on branch dx/harness-commit-lint, created by the dispatcher off the fetched origin/main. THE CWD TRAP: your shell resets cwd on EVERY command — start every command with `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-commit-lint && `. If the worktree is missing, STOP and report — never recreate it. Never read or measure code in the main checkout /home/viktoria/src/taskboard and never run a script from there; scratch files go under /var/tmp, never /tmp.

Precondition: `git rev-parse --abbrev-ref HEAD` prints dx/harness-commit-lint, and chunk 1 has landed — `ls harness/pyproject.toml harness/src/harness/runner.py` succeeds and `git log --oneline -5 -- harness/` shows chunk 1's commits. If not, STOP and report instead of planning.

1. FIRST action: create your deliverable with its title and outline stub before any further reading — .artifacts/plans/<today>-harness-commit-lint-plan.md (#2136).
2. Read, in order: AGENTS.md §5, §6 (the licensing tiers) and §8 (commit hygiene, the rebase dance); .artifacts/templates/stage-digests/planner.md; docs/coding_guidelines.org §7 (the commit message format and branch categories); the design plan .artifacts/plans/2026-12-29-pipeline-harness-design-plan.md — §1 fact 12; §3; §4; §11 (normative for this chunk) and §17 Q9; §15; the dispatch plan .artifacts/plans/2026-12-29-pipeline-harness-implementation-dispatch-plan.md §1 and §7. The digest's Rust-only rules are inert for this package; its discipline rules bind.
3. MEASURE FIRST — the rules are data-driven (design §11): run `git -C /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-commit-lint log --format=%s origin/main` and count, for each candidate rule (type in the seven; a non-empty scope; the `: ` separator; no WIP marker; subject length), how many landed subjects conform. Record the table in the plan BEFORE any rule; a rule enters only at ≥ 99 % conformance, and the non-conforming outliers are listed as the evidence for why a weaker rule is wrong. Note that real subjects start with upper and lower case, so there is no case rule.
4. Read the seams you extend from chunk 1: harness/src/harness/runner.py, errors.py, output.py, cli.py and their tests; and tests/scripts/pre-commit-shellcheck-test.sh (the stub-binary fixture idiom for the shim's test). Tests you must not break: every test under harness/tests/.
5. Write the TDD-first chunk plan in the house [Plan] style. Settle, with a recorded decision each: the final rule set and the conformance table behind it; the violation and warning types; the exact crate-to-SPDX table and the two exact header strings; how the diff lint obtains a commit's added files (`git diff-tree --no-commit-id --name-status --diff-filter=A -r <sha>`) and its body (`git show -s --format=%B <sha>`); the range enumeration and merge-commit skipping; `commit make`'s path handling (explicit paths; `--all` required for `-A`) and its refusal when the lint fails; the shim's exact text, its location under harness/hooks/, and its skip-when-uv-absent behaviour. Name every test (file and function) at the lowest layer that observes the behaviour — typed assertions, throwaway fixture repositories under tmp_path, the recording runner, no network, no sleeps, no text assertions — and give the RED→GREEN order per behaviour. Resolve every open question with a recorded decision; a deviation from the design needs a recorded reason. This plan does not write stage prompts — the dispatch plan §7 carries them verbatim; cite them.
6. Commit it: `docs(plan): <subject> (#2388)` with a body that includes the conformance table. No implementation; no push; never --no-verify. You need no cargo command; if you ever run one it goes through scripts/memory-gate.sh.
7. Backlog duty: the moment you find out-of-scope work, search first (`gh issue list --repo D4id4los/taskboard --search "<keywords>" --state all --limit 20`), then comment on the existing issue or file a `backlog:` one (full label set at filing: backlog, a category, p1–p3, effort:*, scope:*; existing labels only); report the numbers. "No push" never means "no issues".

REPORT CONTRACT: your LAST message before you stop IS your report, and it ENDS with exactly one fenced yaml block keyed `harness_stage_report` (design §12) carrying: v: 1, chunk: 6, stage: 1, status (done | blocked | deferred), commits (shas), gates (a list of {cmd, exit, passed, failed}), tests_added, goldens_touched (an empty list), deviations, out_of_scope (a list of {title, body}), blocker. The block is data — chunk 7's parser is tested against the real blocks of chunks 1–6 — so produce it exactly.

Report: plan path, the conformance table, decisions, risks, estimated diff size.
```

**Prompt 6.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk 6 of the pipeline-harness implementation dispatch plan ("commit lint", branch dx/harness-commit-lint, issue #2388).

DISCIPLINE (binding — AGENTS.md and docs/agent_dispatch.org are the law; this is the restatement):
- Where you work: /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-commit-lint on branch dx/harness-commit-lint. THE CWD TRAP: your shell resets cwd on EVERY command — start every command with `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-commit-lint && `. The dispatcher created your worktree; if it is missing, STOP and report — never recreate it. Never read or measure code in the main checkout /home/viktoria/src/taskboard and never run a script from there; scratch files go under /var/tmp, never /tmp.
- Do not stage any Rust-relevant path (.rs, Cargo.toml, Cargo.lock, .cargo/*.toml) — that would turn the pre-commit hook into a gated clippy build. If you find the chunk needs one, STOP and report instead. If you ever run cargo it goes through scripts/memory-gate.sh — never bare, never --no-verify.
- The harness's own gates, from harness/: `uv run ruff check .`, `uv run ruff format --check .`, `uv run mypy .`, `uv run pytest .` — fast enough for the foreground; run them after every change. Quote every command you ran with its exit code.
- Long commands (>~5 min or >~600 s silent) run backgrounded with useful work between polls; no sleep-loop pollers; commit all landed work BEFORE any wait. Gate-lock deferral: when the lock is contended and no useful work remains, commit, report "gate deferred: lock held by <holder>", and end the stage. Never cargo mutants; never the coverage trio (CI's Code Coverage job is the oracle).
- Commits: `<type>(harness): <short-desc> (#2388)` plus a body; every commit stands alone; fixups are folded by amend/reword, never committed as duplicate-subject commits.
- Background hygiene: stop only background commands YOU started, by task id or PID — never by command pattern. Never print a token or credential.

1. Read, in order: .artifacts/templates/stage-digests/implementer.md; AGENTS.md §5, §6, §8; docs/coding_guidelines.org §7; the design plan .artifacts/plans/2026-12-29-pipeline-harness-design-plan.md §3, §4, §11, §15; the dispatch plan .artifacts/plans/2026-12-29-pipeline-harness-implementation-dispatch-plan.md §1 and §7; then the stage-1 plan .artifacts/plans/*-harness-commit-lint-plan.md in your worktree (its conformance table, final rule set, test catalogue, decisions and RED→GREEN order are binding; a deviation needs a recorded reason). The digest's Rust-only rules are inert for this package; its discipline rules bind.
2. Implement exactly per the stage-1 plan, TDD: write or flip the test first, see it fail for the expected reason, then implement. A failing new test is as likely a production bug as a test bug — judge both before changing anything. Never weaken a correct test to make it pass.
3. HARNESS HARD RULES (design §3, binding): the lints are pure functions returning typed violations and typed warnings; argv is a list, never a shell string; every JSON document carries `schema` and `v`; typed assertions only; no sleeps and no wall-clock reads; fakes over mocks (real git only in throwaway fixture repositories under tmp_path); no quality ceilings; Python 3.12 syntax only; mypy strict clean with no unjustified `type: ignore`; `[project] dependencies` stays empty.
4. THIS CHUNK'S OWN LAW (design §11): a rule exists only if the stage-1 plan's conformance table shows ≥ 99 % of landed subjects conform — you add no rule the plan did not admit; there is no case rule and no length violation (length is a warning); the two SPDX strings are exactly `AGPL-3.0-only` for crates/taskboard-app and crates/taskboard-ui-slint and `MIT OR Apache-2.0` for every other crate. Warnings never change an exit code. `commit make` passes explicit paths to `git add` (never `-A` without `--all`) and runs `git commit -F` with hooks on; no argv you build contains `--no-verify`. The shim lands under harness/hooks/commit-msg — NOT under .githooks/ (ruling Q9 is "not yet") — and skips with a notice when uv is absent.
5. Order of work: the message lint, the diff lint, the range verb, `commit make`, the shim and its fixture test. Commit after each behaviour goes green; no WIP subjects. Then run `uv run harness commit lint --range origin/main..HEAD` on your own branch and fix anything it finds before you report.
6. Before every commit confirm `git diff --cached --name-only` contains no Rust-relevant path.
7. No push, no PR — shipping is stage 3's last task. Never merge; never touch main.
8. Backlog duty: the moment you find out-of-scope work, search first (`gh issue list --repo D4id4los/taskboard --search "<keywords>" --state all --limit 20`), then comment on the existing issue or file a `backlog:` one (full label set at filing; existing labels only); report the numbers. "No push" never means "no issues".

REPORT CONTRACT: your LAST message before you stop IS your report, and it ENDS with exactly one fenced yaml block keyed `harness_stage_report` (design §12) carrying: v: 1, chunk: 6, stage: 2, status (done | blocked | deferred), commits (shas), gates (a list of {cmd, exit, passed, failed}), tests_added, goldens_touched (an empty list), deviations, out_of_scope (a list of {title, body}), blocker. The block is data — chunk 7's parser is tested against the real blocks of chunks 1–6 — so produce it exactly.

Report before the block: every gate command verbatim with exit code and counts, the tests you added, each deviation from the plan with its reason, the issues filed or commented.
```

**Prompt 6.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk 6 of the pipeline-harness implementation dispatch plan ("commit lint", branch dx/harness-commit-lint, issue #2388).

DISCIPLINE (binding — AGENTS.md and docs/agent_dispatch.org are the law; this is the restatement):
- Where you work: /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-commit-lint on branch dx/harness-commit-lint (recreate nothing; if missing, STOP and report). THE CWD TRAP: your shell resets cwd on EVERY command — start every command with `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-commit-lint && `. Never read or measure code in the main checkout /home/viktoria/src/taskboard and never run a script from there; scratch under /var/tmp.
- Do not stage any Rust-relevant path (.rs, Cargo.toml, Cargo.lock, .cargo/*.toml). The post-rebase verification pair below is the one sanctioned cargo use: it goes through scripts/memory-gate.sh — never bare, never --no-verify.
- The harness's own gates, from harness/: `uv run ruff check .`, `uv run ruff format --check .`, `uv run mypy .`, `uv run pytest .`. Quote every command you ran with its exit code.
- Long commands (>~5 min or >~600 s silent) run backgrounded with useful work between polls; no sleep-loop pollers; commit all landed work BEFORE any wait. Gate-lock deferral: when the lock is contended and no useful work remains, commit, report "gate deferred: lock held by <holder>", and end the stage. Never cargo mutants; never the coverage trio.
- Commits: `<type>(harness): <short-desc> (#2388)` plus a body; fix every finding by amend/reword — no duplicate-subject fixups; every commit still stands alone.
- Background hygiene: stop only background commands YOU started, by task id or PID — never by command pattern. Never print a token or credential.

1. Read .artifacts/templates/stage-digests/reviewer.md, AGENTS.md §5, §6, §8, docs/coding_guidelines.org §7, the design plan .artifacts/plans/2026-12-29-pipeline-harness-design-plan.md §3, §4, §11, §15, §17 Q9, the dispatch plan .artifacts/plans/2026-12-29-pipeline-harness-implementation-dispatch-plan.md §1 and §7 (the Acceptance list is your checklist; the code-quality mandate applies to you), and the stage-1 plan with its conformance table.

EVIDENCE BLOCK — stage 2's hand-off block, pasted by the dispatcher between the markers:
<<<EVIDENCE
(EVIDENCE)
EVIDENCE>>>
Do not re-run a command whose evidence you hold unless you doubt a specific result — then name the doubt and re-run that one thing.

2. Begin by rebasing onto main: `git fetch origin --prune`, rebase the branch onto origin/main (AGENTS §8's rebase dance; drop already-merged duplicates; resolve only real conflicts), then — because sequencer replays skip the pre-commit hook (#1796) — run `cargo fmt --all -- --check` and `scripts/memory-gate.sh cargo clippy --workspace --all-targets -- -D warnings` at the rewritten tip; push `--force-with-lease` only when history was rewritten. Then review the FULL branch diff versus the POST-rebase base (`git diff origin/main...HEAD`).
3. Functional focus — this chunk's specific traps: (a) every rule in the lint traces to a row of the stage-1 plan's conformance table at ≥ 99 % — a rule with no row is a finding; there is no case rule (the fixture `fix(ui): Tab walks into the staged track-entry calendar (#2277)` passes) and length is a warning; (b) warnings never change an exit code (one test pins a warnings-only result as exit 0); (c) the two SPDX strings are the exact bytes of AGENTS.md §6 and the crate-to-tier table covers both AGPL crates; (d) the diff lint looks only at ADDED files (`--diff-filter=A`) — a pre-existing file without a header is not this lint's business; (e) `--range` skips merge commits and catches a duplicated subject; (f) no argv in the package contains `--no-verify` (grep src/); `commit make` never passes `-A` without `--all`; (g) the shim is under harness/hooks/ and .githooks/ is byte-unchanged (`git diff origin/main...HEAD --stat -- .githooks/` is empty) — ruling Q9 is "not yet"; (h) the shim's fixture test proves skip-with-notice when uv is absent; (i) run `uv run harness commit lint --range origin/main..HEAD` yourself after your rebase and fixes — it must exit 0 on this very branch; quote it.
4. Code-quality mandate: beyond functional review, evaluate (a) code quality: naming, comment discipline (comments state constraints, not narration), idiomatic use of the approved stack, no dead code or speculative generality, test quality per AGENTS §5; (b) the Single Responsibility Principle — for this package the SRP line is the design's module law (§4): cli.py contains no logic and no subprocess, a domain module never spawns a process directly, runner.py never knows what git is, the project seam is config.py and nothing else; lint.py is pure; (c) a single level of abstraction per function body. Findings are fixed on the branch like any other finding.
5. Test review is the core: no test weakened; new tests assert typed outcomes or structure, not text; no sleeps; each new test sits at the lowest layer that can observe its behaviour; no test reaches the network.
6. Ship — your scope ENDS at PR-open: push the branch, open the PR to main with `gh pr create` (body: summary, the gate evidence, the conformance table, `Closes #2388` and no other close keyword), and report the URL. Do NOT watch CI, do NOT tear down the worktree, do NOT close issues: the dispatcher owns the CI watch, teardown and at-merge closures. Never merge; never touch main.
7. Backlog duty: the moment you find out-of-scope work, search first (`gh issue list --repo D4id4los/taskboard --search "<keywords>" --state all --limit 20`), then comment on the existing issue or file a `backlog:` one (full label set at filing; existing labels only); report the numbers.

REPORT CONTRACT: your LAST message before you stop IS your report, and it ENDS with exactly one fenced yaml block keyed `harness_stage_report` (design §12) carrying: v: 1, chunk: 6, stage: 3, status, commits, gates, tests_added, goldens_touched (empty), deviations, out_of_scope, blocker.

Report before the block: verdict, findings (functional and mandate), what you fixed, the PR URL. Never merge; never touch main.
```

## 8. Chunk 7 — LLM layer, proposals, prompt assembly, hand-off block (`dx/harness-llm-prompts`, #2389)

- **Covers** (normative: design §12; spike S3; ruling Q3 assumed
  answered for the live probe — the chunk is complete without it):
  1. `llm/providers.py`, `llm/client.py`, `llm/runner_backend.py`,
     `llm/http_backend.py` — one `ChatClient` protocol with two
     backends (design §12 under P10): a supported tool in
     non-interactive mode (`zcode-cli --prompt … --output-format
     json` or `opencode run --format json`) makes the GLM call with
     that tool's own credentials, and a standard-library HTTP backend
     serves the local LMStudio server and **refuses a Coding Plan
     endpoint by construction**; bounded backoff; every call an
     `llm.call` event with prompt and output files and the usage.
  2. `llm/structured.py` — `ask_typed`: JSON extraction, typed
     construction, the validator, a bounded retry that feeds the typed
     violations back, `Rejected` with every attempt kept.
  3. The capability probe (`harness llm probe`; spike S3) and its
     report — the local server's rungs and each runner's JSON output.
  4. `planning/proposal.py` and `planning/propose.py` — the chunking
     proposal and its structural validator; the verb `harness plan
     propose`.
  5. `prompts/dispatch_plan.py` (the parser), `prompts/discipline.py`
     and `templates/prompts/discipline.md` (the single source),
     `prompts/assemble.py`, `templates/prompts/fixup.md`; the verb
     `harness prompt build`.
  6. `dispatch/report_block.py` — the parser of the stage hand-off
     block.
  7. The package's single runtime dependency lands here and only
     here: PyYAML (the hand-off block is YAML; the repository's
     workflow lint already depends on PyYAML). The HTTP backend is
     standard library.
- **Explicit non-goals**: no agent is spawned (chunk 8); a proposal
  never becomes a dispatch plan and never writes to GitHub; no
  credential is read from any store; no unbounded retry; no
  credential-store path appears anywhere in the package; the harness
  never holds or sends the z.ai Coding Plan key (z.ai's published
  terms limit the plan to supported tools — design fact 22, P10).
- **Acceptance**:
  - [ ] Capability-probe report under `.artifacts/reports/` — one
        line per backend × model per rung with the command and the
        observed outcome — or the typed `ProviderUnavailable`
        recorded in the commit body as an operator action (a runner
        not yet configured for GLM is an operator action inside the
        supported tool, never a reason to take a key).
  - [ ] The HTTP backend refuses a base URL containing `/api/coding/`
        or `/api/anthropic` with the typed
        `CodingPlanEndpointRefused` (one test per form), and no code
        path in the package reads a z.ai credential.
  - [ ] `ask_typed` with a fake client: valid on the first attempt;
        invalid then valid (the second prompt carries the typed
        violations); exhausted → `Rejected` listing every attempt.
  - [ ] JSON extraction (fenced, raw, trailing prose, nested braces)
        is property-tested.
  - [ ] One validator test per violation variant; hypothesis: every
        cycle and every issue reuse is rejected.
  - [ ] `plan propose` end-to-end against the fake client writes the
        `.json` and the `.md` with numbered ruling questions, and
        makes no write verb call and writes no `*-dispatch-plan.md`.
  - [ ] The dispatch-plan parser reads the template and THIS
        repository's dispatch plan: ten chunks, thirty prompts, the
        evidence markers (a drift gate both ways).
  - [ ] The discipline template's every `§n` citation resolves in
        `docs/agent_dispatch.org` (test); assembled prompts are
        [discipline + verbatim chunk prompt + dynamic sections] with
        the markers preserved byte-for-byte.
  - [ ] The hand-off-block parser is tested against the REAL blocks
        of chunks 1–6 (the dispatcher provides them) and against a
        malformed corpus → typed errors, never a crash.
  - [ ] No path under `~/.zcode`, `~/.config/gh` or similar appears in
        `src/`; the `ProviderUnavailable` path makes no network call;

**Prompt 7.1 (planning):**

```text
You are the stage-1 PLANNING agent for chunk 7 of the pipeline-harness implementation dispatch plan ("LLM layer, proposals, prompt assembly, hand-off block", branch dx/harness-llm-prompts, issue #2389) in the taskboard repo.

Where you work: /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-llm-prompts on branch dx/harness-llm-prompts, created by the dispatcher off the fetched origin/main. THE CWD TRAP: your shell resets cwd on EVERY command — start every command with `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-llm-prompts && `. If the worktree is missing, STOP and report — never recreate it. Never read or measure code in the main checkout /home/viktoria/src/taskboard and never run a script from there; scratch files go under /var/tmp, never /tmp.

Precondition: `git rev-parse --abbrev-ref HEAD` prints dx/harness-llm-prompts, and chunks 1–3 have landed — `ls harness/pyproject.toml harness/src/harness/gh/client.py harness/src/harness/issues/rank.py` succeeds and `git log --oneline -5 -- harness/src/harness/issues/` shows chunk 3's commits. If not, STOP and report instead of planning.

1. FIRST action: create your deliverable with its title and outline stub before any further reading — .artifacts/plans/<today>-harness-llm-prompts-plan.md (#2136).
2. Read, in order: AGENTS.md §5 and §7 (the standing authorization the hand-off block must keep intact); .artifacts/templates/stage-digests/planner.md; docs/agent_dispatch.org §2–§5 (the discipline text your template will cite) and §3 (the evidence hand-off your assembler renders); the design plan .artifacts/plans/2026-12-29-pipeline-harness-design-plan.md — §1 facts 5, 6, 15; §3; §4; §12 (normative for this chunk, under P10); §15; §16; §17 Q3 with its documentation check; §1 fact 22; the dispatch plan .artifacts/plans/2026-12-29-pipeline-harness-implementation-dispatch-plan.md §1 and §8. The digest's Rust-only rules are inert for this package; its discipline rules bind.
3. Read the seams you extend: harness/src/harness/issues/rank.py and issues/store.py (the dossier's source), logstore.py, clock.py, runner.py, config.py, output.py, cli.py and their tests; .artifacts/templates/dispatch-plan.md (the document format you parse) and this repository's own dispatch plan (the second fixture); scripts/stage-digest-check.sh (the citation-resolution idiom you imitate for the discipline template); the stage hand-off blocks the dispatcher saved from chunks 1–6, placed for you under /var/tmp/harness-stage-reports/ (real parser fixtures — copy them into tests/fixtures/ unchanged). Tests you must not break: every test under harness/tests/.
4. SPIKE S3 — the capability probe (`harness llm probe`) comes first in the plan, under P10: the harness never holds or sends the z.ai Coding Plan key, because z.ai's published terms limit the plan to officially supported tools (design §1 fact 22). Against the local LMStudio server the probe records, per model, the exact request for each rung (plain completion; response_format json_object; response_format json_schema; tool-call-forced JSON), whether usage fields come back, and latency, over the standard-library HTTP backend. For each runner backend (zcode-cli per design fact 6; opencode run per fact 5) it records that a JSON-only prompt returns extractable JSON and which usage fields the tool's output carries — the model call happens inside the supported tool, with that tool's own credentials. An unreachable server, or a runner not yet configured for GLM, is the typed ProviderUnavailable and the plan says so as an operator action. The probe never reads a credential store, never takes a key, and never prints one.
5. Write the TDD-first chunk plan in the house [Plan] style. Settle, with a recorded decision each: the two backends behind the `ChatClient` protocol and the standard-library HTTP request; PyYAML as the package's single runtime dependency; the `CodingPlanEndpointRefused` rule; the provider configuration file format under the state home; ask_typed's extraction, typed construction and feedback format, and its attempt bound; the proposal dataclasses, the validator's variants, and the dossier's size bounds; the dispatch-plan parser's grammar (chunk headings, the Prompt labels, fences of three or four backticks, the Covers and Acceptance lists, the evidence markers); the discipline template's exact text and its citation test; the assembled prompt's section markers; the report-block grammar and its typed errors; the CLI wiring. Name every test (file and function) at the lowest layer that observes the behaviour — typed assertions, the fake client, the real stage-report fixtures plus a malformed corpus, no network in tests, no sleeps, no text assertions — and give the RED→GREEN order per behaviour. The extraction and validator property tests need their strategies described. Resolve every open question with a recorded decision; a deviation from the design needs a recorded reason. This plan does not write stage prompts — the dispatch plan §8 carries them verbatim; cite them.
6. Commit it: `docs(plan): <subject> (#2389)` with a body. No implementation; no push; never --no-verify. You need no cargo command; if you ever run one it goes through scripts/memory-gate.sh.
7. Backlog duty: the moment you find out-of-scope work, search first (`gh issue list --repo D4id4los/taskboard --search "<keywords>" --state all --limit 20`), then comment on the existing issue or file a `backlog:` one (full label set at filing: backlog, a category, p1–p3, effort:*, scope:*; existing labels only); report the numbers. "No push" never means "no issues".

REPORT CONTRACT: your LAST message before you stop IS your report, and it ENDS with exactly one fenced yaml block keyed `harness_stage_report` (design §12) carrying: v: 1, chunk: 7, stage: 1, status (done | blocked | deferred), commits (shas), gates (a list of {cmd, exit, passed, failed}), tests_added, goldens_touched (an empty list), deviations, out_of_scope (a list of {title, body}), blocker. The block is data — YOUR chunk's parser is tested against the real blocks of chunks 1–6 — so produce it exactly.

Report: plan path, decisions, the probe's design, risks, estimated diff size.
```

**Prompt 7.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk 7 of the pipeline-harness implementation dispatch plan ("LLM layer, proposals, prompt assembly, hand-off block", branch dx/harness-llm-prompts, issue #2389).

DISCIPLINE (binding — AGENTS.md and docs/agent_dispatch.org are the law; this is the restatement):
- Where you work: /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-llm-prompts on branch dx/harness-llm-prompts. THE CWD TRAP: your shell resets cwd on EVERY command — start every command with `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-llm-prompts && `. The dispatcher created your worktree; if it is missing, STOP and report — never recreate it. Never read or measure code in the main checkout /home/viktoria/src/taskboard and never run a script from there; scratch files go under /var/tmp, never /tmp.
- Do not stage any Rust-relevant path (.rs, Cargo.toml, Cargo.lock, .cargo/*.toml) — that would turn the pre-commit hook into a gated clippy build. If you find the chunk needs one, STOP and report instead. If you ever run cargo it goes through scripts/memory-gate.sh — never bare, never --no-verify.
- The harness's own gates, from harness/: `uv run ruff check .`, `uv run ruff format --check .`, `uv run mypy .`, `uv run pytest .` — fast enough for the foreground; run them after every change. Quote every command you ran with its exit code.
- Long commands (>~5 min or >~600 s silent) run backgrounded with useful work between polls; no sleep-loop pollers; commit all landed work BEFORE any wait. Gate-lock deferral: when the lock is contended and no useful work remains, commit, report "gate deferred: lock held by <holder>", and end the stage. Never cargo mutants; never the coverage trio (CI's Code Coverage job is the oracle).
- Commits: `<type>(harness): <short-desc> (#2389)` plus a body; every commit stands alone; fixups are folded by amend/reword, never committed as duplicate-subject commits.
- Background hygiene: stop only background commands YOU started, by task id or PID — never by command pattern. Never print a token or credential.

1. Read, in order: .artifacts/templates/stage-digests/implementer.md; AGENTS.md §5 and §7; docs/agent_dispatch.org §2–§5; the design plan .artifacts/plans/2026-12-29-pipeline-harness-design-plan.md §3, §4, §12, §15, §17 Q3; the dispatch plan .artifacts/plans/2026-12-29-pipeline-harness-implementation-dispatch-plan.md §1 and §8; then the stage-1 plan .artifacts/plans/*-harness-llm-prompts-plan.md in your worktree (its probe design, grammars, test catalogue, decisions and RED→GREEN order are binding; a deviation needs a recorded reason). The digest's Rust-only rules are inert for this package; its discipline rules bind.
2. Implement exactly per the stage-1 plan, TDD: write or flip the test first, see it fail for the expected reason, then implement. A failing new test is as likely a production bug as a test bug — judge both before changing anything. Never weaken a correct test to make it pass.
3. HARNESS HARD RULES (design §3, binding): a verb is a pure function over injected runners and a clock, returning a frozen dataclass or a typed error; errors are typed variants, never strings; every JSON document carries `schema` and `v`; no test touches the network — the LLM is always the fake client; typed assertions only; no sleeps and no wall-clock reads in library code; fakes over mocks; no quality ceilings; Python 3.12 syntax only; mypy strict clean with no unjustified `type: ignore`. THIS IS THE ONE CHUNK that adds a runtime dependency: exactly the one the stage-1 plan names — PyYAML — pinned, with uv.lock refreshed; nothing else (the HTTP backend is standard library).
4. THIS CHUNK'S OWN LAW (design §12): the harness never holds or sends the z.ai Coding Plan key — GLM calls run inside a supported tool (the runner backends) and the HTTP backend refuses a Coding Plan endpoint by construction (tests pin `/api/coding/` and `/api/anthropic`); no path under ~/.zcode, ~/.config/gh or any other credential store appears in src/, and the ProviderUnavailable path makes no network call; every call is logged with its usage or an explicit null; the attempt bound is never exceeded and there is no unbounded loop; the proposal never writes a dispatch plan and never calls a write verb; prompt assembly is pure text composition — nothing is spawned (chunk 8); the discipline template is the single source of the restated discipline and a test proves each of its citations resolves.
5. Order of work: the probe (S3) and its report first — run it live against the local LMStudio server and against whichever runner is configured for GLM; where neither is available commit the ProviderUnavailable result and name the operator action; then the client and structured calls, the proposal validator and loop, the report-block parser against the real fixtures, the dispatch-plan parser, the assembler. Commit after each behaviour goes green; no WIP subjects.
6. Before every commit confirm `git diff --cached --name-only` contains no Rust-relevant path.
7. No push, no PR — shipping is stage 3's last task. Never merge; never touch main.
8. Backlog duty: the moment you find out-of-scope work, search first (`gh issue list --repo D4id4los/taskboard --search "<keywords>" --state all --limit 20`), then comment on the existing issue or file a `backlog:` one (full label set at filing; existing labels only); report the numbers. "No push" never means "no issues".

REPORT CONTRACT: your LAST message before you stop IS your report, and it ENDS with exactly one fenced yaml block keyed `harness_stage_report` (design §12) carrying: v: 1, chunk: 7, stage: 2, status (done | blocked | deferred), commits (shas), gates (a list of {cmd, exit, passed, failed}), tests_added, goldens_touched (an empty list), deviations, out_of_scope (a list of {title, body}), blocker. Your own parser will be run against this block after the merge — produce it exactly.

Report before the block: every gate command verbatim with exit code and counts, the tests you added, the probe's outcome (live or ProviderUnavailable), each deviation from the plan with its reason, the issues filed or commented.
```

**Prompt 7.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk 7 of the pipeline-harness implementation dispatch plan ("LLM layer, proposals, prompt assembly, hand-off block", branch dx/harness-llm-prompts, issue #2389).

DISCIPLINE (binding — AGENTS.md and docs/agent_dispatch.org are the law; this is the restatement):
- Where you work: /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-llm-prompts on branch dx/harness-llm-prompts (recreate nothing; if missing, STOP and report). THE CWD TRAP: your shell resets cwd on EVERY command — start every command with `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-llm-prompts && `. Never read or measure code in the main checkout /home/viktoria/src/taskboard and never run a script from there; scratch under /var/tmp.
- Do not stage any Rust-relevant path (.rs, Cargo.toml, Cargo.lock, .cargo/*.toml). The post-rebase verification pair below is the one sanctioned cargo use: it goes through scripts/memory-gate.sh — never bare, never --no-verify.
- The harness's own gates, from harness/: `uv run ruff check .`, `uv run ruff format --check .`, `uv run mypy .`, `uv run pytest .`. Quote every command you ran with its exit code.
- Long commands (>~5 min or >~600 s silent) run backgrounded with useful work between polls; no sleep-loop pollers; commit all landed work BEFORE any wait. Gate-lock deferral: when the lock is contended and no useful work remains, commit, report "gate deferred: lock held by <holder>", and end the stage. Never cargo mutants; never the coverage trio.
- Commits: `<type>(harness): <short-desc> (#2389)` plus a body; fix every finding by amend/reword — no duplicate-subject fixups; every commit still stands alone.
- Background hygiene: stop only background commands YOU started, by task id or PID — never by command pattern. Never print a token or credential.

1. Read .artifacts/templates/stage-digests/reviewer.md, AGENTS.md §5 and §7, docs/agent_dispatch.org §2–§5, the design plan .artifacts/plans/2026-12-29-pipeline-harness-design-plan.md §3, §4, §12, §15, the dispatch plan .artifacts/plans/2026-12-29-pipeline-harness-implementation-dispatch-plan.md §1 and §8 (the Acceptance list is your checklist; the code-quality mandate applies to you), and the stage-1 plan. If the capability-probe report exists, apply the evidence and artefact mandate to it too: every claim carries the command and the observed outcome.

EVIDENCE BLOCK — stage 2's hand-off block, pasted by the dispatcher between the markers:
<<<EVIDENCE
(EVIDENCE)
EVIDENCE>>>
Do not re-run a command whose evidence you hold unless you doubt a specific result — then name the doubt and re-run that one thing.

2. Begin by rebasing onto main: `git fetch origin --prune`, rebase the branch onto origin/main (AGENTS §8's rebase dance; drop already-merged duplicates; resolve only real conflicts), then — because sequencer replays skip the pre-commit hook (#1796) — run `cargo fmt --all -- --check` and `scripts/memory-gate.sh cargo clippy --workspace --all-targets -- -D warnings` at the rewritten tip; push `--force-with-lease` only when history was rewritten. Then review the FULL branch diff versus the POST-rebase base (`git diff origin/main...HEAD`).
3. Functional focus — this chunk's specific traps: (a) no credential-store path in src/ (grep for `.zcode`, `.config/gh`, `credentials`, `hosts.yml`); the `ProviderUnavailable` test proves zero network calls; the `CodingPlanEndpointRefused` tests exist for `/api/coding/` and `/api/anthropic`, and no code path can send a request to those hosts (read the backend's URL check); (b) the attempt bound is a parameter with a ceiling and a test proves it is never exceeded; no `while True` without a bound in llm/ or planning/; (c) every call is logged with usage or an explicit null — usage is never silently dropped; (d) pyproject.toml gains exactly the one named runtime dependency (PyYAML) and uv.lock is refreshed; nothing else changed in the dependency set; (e) the proposal verb makes no write-verb call and writes no file matching *-dispatch-plan.md (grep the code path and the test); (f) each validator variant has its own test; the cycle and reuse properties exist and are not vacuous (read the strategies); (g) the dispatch-plan parser's two fixtures are the template and THIS repository's plan, and the test asserts eleven chunks and thirty-three prompts — run it and quote the counts; (h) the discipline template's citation test resolves every §n against docs/agent_dispatch.org and the template carries no rule the law file does not state; (i) the report-block parser is tested against the real blocks of chunks 1–6 under tests/fixtures/ (unchanged bytes) and against a malformed corpus with typed errors — run the parser (whatever CLI spelling the stage-1 plan gave it) on YOUR OWN stage-2 evidence block and quote the result; (j) the assembler preserves the evidence, landed-state and bundle markers byte-for-byte (a test pins the markers).
4. Code-quality mandate: beyond functional review, evaluate (a) code quality: naming, comment discipline (comments state constraints, not narration), idiomatic use of the approved stack, no dead code or speculative generality, test quality per AGENTS §5; (b) the Single Responsibility Principle — for this package the SRP line is the design's module law (§4): cli.py contains no logic and no subprocess, a domain module never spawns a process directly, runner.py never knows what an LLM is, the project seam is config.py, gh/labels.py and llm/providers.py and nothing else; the parsers and the validator are pure; (c) a single level of abstraction per function body. Findings are fixed on the branch like any other finding.
5. Test review is the core: no test weakened; new tests assert typed outcomes or structure, not text; no sleeps; each new test sits at the lowest layer that can observe its behaviour; no test reaches the network.
6. Ship — your scope ENDS at PR-open: push the branch, open the PR to main with `gh pr create` (body: summary, the gate evidence, the probe's outcome, `Closes #2389` and no other close keyword), and report the URL. Do NOT watch CI, do NOT tear down the worktree, do NOT close issues: the dispatcher owns the CI watch, teardown and at-merge closures. Never merge; never touch main.
7. Backlog duty: the moment you find out-of-scope work, search first (`gh issue list --repo D4id4los/taskboard --search "<keywords>" --state all --limit 20`), then comment on the existing issue or file a `backlog:` one (full label set at filing; existing labels only); report the numbers.

REPORT CONTRACT: your LAST message before you stop IS your report, and it ENDS with exactly one fenced yaml block keyed `harness_stage_report` (design §12) carrying: v: 1, chunk: 7, stage: 3, status, commits, gates, tests_added, goldens_touched (empty), deviations, out_of_scope, blocker.

Report before the block: verdict, findings (functional and mandate), what you fixed, the PR URL. Never merge; never touch main.
```

## 9. Chunk 8 — Dispatch orchestrator (`dx/harness-dispatch`, #2390)

- **Covers** (normative: design §13; spikes S1 and S2; rulings Q4 and
  Q5 assumed answered as recommended):
  1. `dispatch/ledger.py` — the SQLite ledger (runs, stage runs,
     events) and the state machine with its transition table.
  2. `dispatch/admission.py` — the doctor, the memory floor, the
     live-session cap, the 180-second stagger; typed refusals.
  3. `dispatch/agents.py` — the `AgentRunner` protocol,
     `OpencodeRunner` (the verified flag set; the S2 findings), and
     `ZcodeRunner` only if spike S1 succeeds.
  4. `dispatch/verify.py` — the typed findings per stage; the
     package gates re-run by the harness itself; the Rust-relevant
     path through `scripts/run-quality-gates.sh`.
  5. `dispatch/orchestrator.py` — the loop, the fixup loop, the
     `merging` state (`--no-merge` parks at `ready_for_merge`;
     design §13, §17 point B), `--milestone <title>` (ensure the
     milestone, assign it to chunk issues without one), `finish`
     (at-merge closures through the GitHub layer, then teardown),
     `resume`, `abort`; `gates/quality.py`.
  6. The roster files — `.opencode/agents/harness-{planner,implementer,
     reviewer,fixer}.md` with the frontmatter of design fact 23 and
     the Q4 models (committed; `.opencode/` is not gitignored).
  7. Verbs: `harness dispatch run · status · resume · finish · abort`.
- **Explicit non-goals**: no unattended merging yet — this chunk's
  supervised run uses `--no-merge` and the dispatcher performs the
  first harness merge by an explicit `harness pr merge` (design §17,
  point B); unattended merging switches on in chunk 9; no parallel
  scheduling across chunks (chunk 9); no compressed mode (chunk 9);
  no credential scrubbing of the agent environment (Q5: the switch-off
  is chunk 11, the cutover); no re-implementation of anything the
  wrapped scripts do.
- **Acceptance**:
  - [ ] A property test: every walk through the transition table ends
        in a terminal state or in `ready_for_merge`; no transition
        reaches a merge.
  - [ ] Admission under fakes (a fake `/proc/meminfo`, a fake doctor,
        a ledger with N live sessions): each refusal typed; the
        stagger wait advances the fake sleeper to exactly the 180 s
        mark.
  - [ ] `verify.py`: one fixture-repository test per finding; the
        recording runner shows the four package-gate commands re-run
        at HEAD.
  - [ ] `OpencodeRunner` builds its argv from the verified flag set
        only; the S2 findings (prompt passing, session id, usage,
        final text) are recorded in the stage-1 plan, and a field
        the events do not carry is stored as `null` and said so.
  - [ ] `ZcodeRunner` exists only with a passing S1 record; otherwise
        a `backlog:` issue carries the spike's findings.
  - [ ] End-to-end in a fixture repository with a scripted fake
        runner: the happy path reaches `ready_for_merge`; the fixup
        path (FAIL → bundle → fixup → green) and its cap →
        `failed(fixup_exhausted)`; the conflict path (exit 5 → fixup
        → green); `finish` after a fake merge issues the closures
        (evidence comment, then close, per the `Closes #N` grammar)
        and the guarded teardown; `abort` stops only recorded pids;
        `resume` from every non-terminal state continues without
        re-running a verified stage.
  - [ ] The merge is reached only through `pr merge`'s guards: a
        property test shows no path merges with a failing or pending
        check, and `--no-merge` parks at `ready_for_merge`; children
        are stopped by pid only; every transition is written before
        it is applied.
  - [ ] `--milestone` creates a missing milestone once and assigns it
        only to chunk issues without one (the recording fake counts
        the calls).
  - [ ] The four roster files under `.opencode/agents/` are present,
        parse (frontmatter with `description`, `mode`, `model`,
        `permissions`), and name the Q4 models; `git check-ignore`
        exits 1 for each.
  - [ ] **Supervised real run (stage 3):** `harness dispatch run
        --plan .artifacts/plans/2026-12-29-pipeline-harness-implementation-dispatch-plan.md
        --chunk 8 --from pr_open --no-merge` watches THIS chunk's own
        PR and parks at `ready_for_merge`, started in the background
        so no agent waits; the dispatcher reads `harness dispatch
        status` and performs the first harness merge by an explicit
        `harness pr merge` (design §17, point B).

**Prompt 8.1 (planning):**

```text
You are the stage-1 PLANNING agent for chunk 8 of the pipeline-harness implementation dispatch plan ("dispatch orchestrator", branch dx/harness-dispatch, issue #2390) in the taskboard repo.

Where you work: /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-dispatch on branch dx/harness-dispatch, created by the dispatcher off the fetched origin/main. THE CWD TRAP: your shell resets cwd on EVERY command — start every command with `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-dispatch && `. If the worktree is missing, STOP and report — never recreate it. Never read or measure code in the main checkout /home/viktoria/src/taskboard and never run a script from there; scratch files go under /var/tmp, never /tmp.

Precondition: `git rev-parse --abbrev-ref HEAD` prints dx/harness-dispatch, and chunks 4–7 have landed — `ls harness/src/harness/worktrees/lifecycle.py harness/src/harness/pr/bundle.py harness/src/harness/commitlint/lint.py harness/src/harness/prompts/assemble.py harness/src/harness/dispatch/report_block.py` all succeed. If not, STOP and report instead of planning.

1. FIRST action: create your deliverable with its title and outline stub before any further reading — .artifacts/plans/<today>-harness-dispatch-orchestrator-plan.md (#2136).
2. Read, in order: AGENTS.md §5, §7 and §8; .artifacts/templates/stage-digests/planner.md; docs/agent_dispatch.org in full (it is the specification you are turning into a state machine — cite a section for every state and every guard); the design plan .artifacts/plans/2026-12-29-pipeline-harness-design-plan.md — §1 facts 5, 6, 8, 9, 17; §3; §4; §9, §10, §12 (the seams you call); §13 (normative for this chunk); §15; §16; §17 Q4 and Q5; §20; the dispatch plan .artifacts/plans/2026-12-29-pipeline-harness-implementation-dispatch-plan.md §1 and §9. The digest's Rust-only rules are inert for this package; its discipline rules bind.
3. Read the seams you call — every module of chunks 1–7 under harness/src/harness/ and their tests, in particular worktrees/lifecycle.py and doctor.py, pr/watch.py, bundle.py and merge_watch.py, gates/, prompts/assemble.py, dispatch/report_block.py, gh/issues.py, logstore.py, clock.py, runner.py, config.py; and the headers of scripts/run-quality-gates.sh and scripts/memory-gate.sh (usage, --status, the two modes). Tests you must not break: every test under harness/tests/.
4. SPIKES — both are recorded in the plan before any runner is designed:
   S1 (zcode on this box): the contract is documented — design §1 fact 6: `zcode-cli --prompt <text> --cwd <dir> --mode yolo --disallowed-tools "<list>" --output-format json|stream-json --no-color`, `--resume <session>`, an isolated data directory, in /home/viktoria/src/ZCode/apps/zcode-cli/docs/usage/13-automation.md. Verify it on Linux from the installed AppImage (/home/viktoria/bin/ZCode-4.2.1-linux-x64.appimage, which runs as `--no-sandbox` and spawns a `zcode-cli` child whose executable is the mount's `zcode` under that argv[0]): how the CLI entry point is reached outside the desktop app, where the CLI reads its model credentials (never print them), and the JSON output's shape (session id, usage, final text). Record the exact commands and their outcomes — that guide was verified on macOS arm64 only. If the entry point cannot be reached from a script, the plan records that, the chunk ships without a ZcodeRunner, and you file one `backlog:` issue carrying the findings (full label set).
   S2 (opencode event shapes): `opencode run --help` is the flag contract (v1.18.32: --agent, --model, --variant, --format json, --session, --continue, --title, --dir). Against a throwaway directory under /var/tmp, establish with one minimal prompt how a multi-KB prompt is passed (a positional argument or stdin) and which fields of the JSON events carry the session id, the token usage and the final text. Record the field names — never a credential, never the content of any auth file. If opencode is not usable from your shell, record that and design the runner against the flag contract with tolerant parsing (a missing field is stored as null and said so).
5. Write the TDD-first chunk plan in the house [Plan] style. Settle, with a recorded decision each: the ledger DDL and the transition table (state × event → state, with the law section each row cites); how a transition is written before it is applied and how `resume` reconciles the ledger against the worktree and PR facts before continuing; the admission's data sources (an injectable /proc/meminfo path, the doctor through doctor.check(), live sessions from the ledger plus pid liveness) and what it waits for versus what it fails on; the process model (the planner's choice, with the constraint that every wait goes through the injected sleeper and every child pid is recorded before it is waited on); the timeouts as configuration; the `Closes #N` grammar; the fixup prompt's exact text; the roster as configuration and the committed roster files `.opencode/agents/harness-*.md` (design fact 23; ruling Q4); the `merging` state and `--no-merge` (design §13, §17 point B); `--milestone`'s ensure-and-assign (operator amendment 2026-12-29); the `--from <state>` entry points; the fakes (a scripted fake runner that plays a stage's transcript and exit per attempt; fixture repositories for verify; a fake gh for the closures). Name every test (file and function) at the lowest layer that observes the behaviour — typed assertions, the fakes, the injected clock and sleeper, no network, no sleeps, no text assertions — and give the RED→GREEN order per behaviour. The transition-table property, the admission refusals, the three end-to-end paths, `finish`, `abort` and `resume` each need their fixtures described. Resolve every open question with a recorded decision; a deviation from the design needs a recorded reason. This plan does not write stage prompts — the dispatch plan §9 carries them verbatim; cite them.
6. Commit it: `docs(plan): <subject> (#2390)` with a body. No implementation; no push; never --no-verify. You need no cargo command; if you ever run one it goes through scripts/memory-gate.sh.
7. Backlog duty: the moment you find out-of-scope work, search first (`gh issue list --repo D4id4los/taskboard --search "<keywords>" --state all --limit 20`), then comment on the existing issue or file a `backlog:` one (full label set at filing: backlog, a category, p1–p3, effort:*, scope:*; existing labels only); report the numbers. "No push" never means "no issues".

REPORT CONTRACT: your LAST message before you stop IS your report, and it ENDS with exactly one fenced yaml block keyed `harness_stage_report` (design §12) carrying: v: 1, chunk: 8, stage: 1, status (done | blocked | deferred), commits (shas), gates (a list of {cmd, exit, passed, failed}), tests_added, goldens_touched (an empty list), deviations, out_of_scope (a list of {title, body}), blocker. From chunk 7 on the block is parsed by the harness — produce it exactly.

Report: plan path, the S1 and S2 findings, decisions, risks, estimated diff size.
```

**Prompt 8.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk 8 of the pipeline-harness implementation dispatch plan ("dispatch orchestrator", branch dx/harness-dispatch, issue #2390).

DISCIPLINE (binding — AGENTS.md and docs/agent_dispatch.org are the law; this is the restatement):
- Where you work: /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-dispatch on branch dx/harness-dispatch. THE CWD TRAP: your shell resets cwd on EVERY command — start every command with `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-dispatch && `. The dispatcher created your worktree; if it is missing, STOP and report — never recreate it. Never read or measure code in the main checkout /home/viktoria/src/taskboard and never run a script from there; scratch files go under /var/tmp, never /tmp.
- Do not stage any Rust-relevant path (.rs, Cargo.toml, Cargo.lock, .cargo/*.toml) — that would turn the pre-commit hook into a gated clippy build. If you find the chunk needs one, STOP and report instead. If you ever run cargo it goes through scripts/memory-gate.sh — never bare, never --no-verify.
- The harness's own gates, from harness/: `uv run ruff check .`, `uv run ruff format --check .`, `uv run mypy .`, `uv run pytest .` — fast enough for the foreground; run them after every change. Quote every command you ran with its exit code.
- Long commands (>~5 min or >~600 s silent) run backgrounded with useful work between polls; no sleep-loop pollers; commit all landed work BEFORE any wait. Gate-lock deferral: when the lock is contended and no useful work remains, commit, report "gate deferred: lock held by <holder>", and end the stage. Never cargo mutants; never the coverage trio (CI's Code Coverage job is the oracle).
- Commits: `<type>(harness): <short-desc> (#2390)` plus a body; every commit stands alone; fixups are folded by amend/reword, never committed as duplicate-subject commits.
- Background hygiene: stop only background commands YOU started, by task id or PID — never by command pattern. Never print a token or credential.

1. Read, in order: .artifacts/templates/stage-digests/implementer.md; AGENTS.md §5, §7, §8; docs/agent_dispatch.org in full; the design plan .artifacts/plans/2026-12-29-pipeline-harness-design-plan.md §3, §4, §13, §15, §16; the dispatch plan .artifacts/plans/2026-12-29-pipeline-harness-implementation-dispatch-plan.md §1 and §9; then the stage-1 plan .artifacts/plans/*-harness-dispatch-orchestrator-plan.md in your worktree (its transition table, spike findings, test catalogue, decisions and RED→GREEN order are binding; a deviation needs a recorded reason). The digest's Rust-only rules are inert for this package; its discipline rules bind.
2. Implement exactly per the stage-1 plan, TDD: write or flip the test first, see it fail for the expected reason, then implement. A failing new test is as likely a production bug as a test bug — judge both before changing anything. Never weaken a correct test to make it pass.
3. HARNESS HARD RULES (design §3, binding): a verb is a pure function over injected runners and a clock, returning a frozen dataclass or a typed error; errors are typed variants, never strings; argv is a list, never a shell string; every JSON document carries `schema` and `v`; no test touches the network — agents, gh and the gates are fakes, git is real only in throwaway fixture repositories under tmp_path; typed assertions only; no sleeps and no wall-clock reads in library code — every wait goes through the injected sleeper; no quality ceilings; Python 3.12 syntax only; mypy strict clean with no unjustified `type: ignore`; the dependency set is unchanged in this chunk.
4. THIS CHUNK'S OWN LAW (design §13 and §16): the harness merges only through chunk 5's `pr merge` guards — never around them, never with a pending or failing check — and this chunk's supervised run uses `--no-merge` (the dispatcher performs the first merge by hand; design §17 point B); it waits where an agent would have been killed (a floor, a stagger, a CI watch) and never asks an agent to wait; every state transition is written to the ledger before it is applied, so a crash resumes from the written state after reconciling it against the worktree and the PR; children are stopped by their recorded pid only — never by command pattern — and `abort` removes nothing; the fixup attempts are bounded; the evidence block forwarded to stage 3 is the stage-2 hand-off block's gates, tests_added, goldens_touched and deviations verbatim; the package gates are re-run by the harness itself at HEAD; a `scripts/run-quality-gates.sh` run counts as a slot toward the cap; the agent environment is inherited unchanged in v1 (ruling Q5) — no credential scrubbing; `wt teardown` is the only removal and it runs through chunk 4's guarded code, never around it.
5. Order of work: the ledger and the transition table, admission, verify, the agents (S2's runner first; the zcode runner only on a passing S1), the orchestrator's happy path, the fixup loop, `finish`, `resume`, `abort`. Commit after each behaviour goes green; no WIP subjects. Do NOT start the supervised real run — it is stage 3's task.
6. Before every commit confirm `git diff --cached --name-only` contains no Rust-relevant path.
7. No push, no PR — shipping is stage 3's last task. Never merge; never touch main.
8. Backlog duty: the moment you find out-of-scope work, search first (`gh issue list --repo D4id4los/taskboard --search "<keywords>" --state all --limit 20`), then comment on the existing issue or file a `backlog:` one (full label set at filing; existing labels only); report the numbers. "No push" never means "no issues".

REPORT CONTRACT: your LAST message before you stop IS your report, and it ENDS with exactly one fenced yaml block keyed `harness_stage_report` (design §12) carrying: v: 1, chunk: 8, stage: 2, status (done | blocked | deferred), commits (shas), gates (a list of {cmd, exit, passed, failed}), tests_added, goldens_touched (an empty list), deviations, out_of_scope (a list of {title, body}), blocker. The harness parses this block — produce it exactly.

Report before the block: every gate command verbatim with exit code and counts, the tests you added, the runner the chunk ships (and the zcode outcome), each deviation from the plan with its reason, the issues filed or commented.
```

**Prompt 8.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk 8 of the pipeline-harness implementation dispatch plan ("dispatch orchestrator", branch dx/harness-dispatch, issue #2390).

DISCIPLINE (binding — AGENTS.md and docs/agent_dispatch.org are the law; this is the restatement):
- Where you work: /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-dispatch on branch dx/harness-dispatch (recreate nothing; if missing, STOP and report). THE CWD TRAP: your shell resets cwd on EVERY command — start every command with `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-dispatch && `. Never read or measure code in the main checkout /home/viktoria/src/taskboard and never run a script from there; scratch under /var/tmp.
- Do not stage any Rust-relevant path (.rs, Cargo.toml, Cargo.lock, .cargo/*.toml). The post-rebase verification pair below is the one sanctioned cargo use: it goes through scripts/memory-gate.sh — never bare, never --no-verify.
- The harness's own gates, from harness/: `uv run ruff check .`, `uv run ruff format --check .`, `uv run mypy .`, `uv run pytest .`; and `uv run harness commit lint --range origin/main..HEAD` — a violation is a finding. Quote every command you ran with its exit code.
- Long commands (>~5 min or >~600 s silent) run backgrounded with useful work between polls; no sleep-loop pollers; commit all landed work BEFORE any wait. Gate-lock deferral: when the lock is contended and no useful work remains, commit, report "gate deferred: lock held by <holder>", and end the stage. Never cargo mutants; never the coverage trio.
- Commits: `<type>(harness): <short-desc> (#2390)` plus a body; fix every finding by amend/reword — no duplicate-subject fixups; every commit still stands alone.
- Background hygiene: stop only background commands YOU started, by task id or PID — never by command pattern. Never print a token or credential.

1. Read .artifacts/templates/stage-digests/reviewer.md, AGENTS.md §5, §7, §8, docs/agent_dispatch.org in full, the design plan .artifacts/plans/2026-12-29-pipeline-harness-design-plan.md §3, §4, §13, §15, §16, §20, the dispatch plan .artifacts/plans/2026-12-29-pipeline-harness-implementation-dispatch-plan.md §1 and §9 (the Acceptance list is your checklist; the code-quality mandate applies to you), and the stage-1 plan with its transition table and spike findings.

EVIDENCE BLOCK — stage 2's hand-off block, pasted by the dispatcher between the markers:
<<<EVIDENCE
(EVIDENCE)
EVIDENCE>>>
Do not re-run a command whose evidence you hold unless you doubt a specific result — then name the doubt and re-run that one thing.

2. Begin by rebasing onto main: `git fetch origin --prune`, rebase the branch onto origin/main (AGENTS §8's rebase dance; drop already-merged duplicates; resolve only real conflicts), then — because sequencer replays skip the pre-commit hook (#1796) — run `cargo fmt --all -- --check` and `scripts/memory-gate.sh cargo clippy --workspace --all-targets -- -D warnings` at the rewritten tip; push `--force-with-lease` only when history was rewritten. Then review the FULL branch diff versus the POST-rebase base (`git diff origin/main...HEAD`).
3. Functional focus — this chunk's specific traps, each of which is a law with an incident behind it: (a) the only merge call under src/harness/dispatch goes into `pr merge`'s guarded function — grep for `pr merge`, `--merge`, `--auto`, `--admin` and read every hit; `ready_for_merge` has exactly two outgoing edges, `merging` through the guards and the `--no-merge` park; (b) the transition-table property test is not vacuous — read the walk generator; every row cites a law section; (c) a transition is written before it is applied, and `resume` reconciles the ledger against the worktree and the PR before it continues — a test covers a ledger that says `stage2_running` for a session whose pid is dead and whose commits are landed, and proves the resume message rather than a blind re-dispatch (docs/agent_dispatch.org §4); (d) children are stopped by recorded pid only — grep for `pkill`, `killall`, `pgrep` and for any pattern-based kill; `abort` issues no removal argv; (e) admission waits on the floor and the stagger through the injected sleeper and fails on the doctor; a `run-quality-gates.sh` run is counted as a slot; (f) the fixup attempts are bounded and the bound is asserted on the exhaustion path; (g) the evidence forwarded to stage 3 is the stage-2 block's fields verbatim (a test pins it); (h) the package gates are re-run by the harness at HEAD — the recording runner shows all four commands; (i) no library sleep or wall-clock read (grep src/harness/dispatch for `time.sleep`, `asyncio.sleep` outside the injected sleeper, `time.time`, `datetime.now`); (j) the OpencodeRunner's argv uses only the verified flags and every S2 field the events do not carry is stored as null, never invented; the zcode runner exists only with a passing S1 record; (k) the at-merge closures post the evidence comment before the close and act only on numbers matched by the Closes/Fixes grammar of the PR body; (l) the teardown at `finish` goes through chunk 4's guarded code — there is no second removal path.
4. SUPERVISED REAL RUN — after your review and fixes, with the PR open: start, in the background, `uv run harness dispatch run --plan .artifacts/plans/2026-12-29-pipeline-harness-implementation-dispatch-plan.md --chunk 8 --from pr_open --no-merge` from harness/, so that the orchestrator watches its own PR and parks at `ready_for_merge` (the operator's 2026-12-29 ruling stages the first harness merge: the dispatcher performs it by an explicit `harness pr merge`; design §17 point B). You do NOT wait for it, you do NOT watch CI, and you do NOT merge: record the run id, then end your stage. If the command refuses (a typed refusal is a legitimate result), record the refusal verbatim in your report — that is a finding about the harness, not a reason to wait.
5. Code-quality mandate: beyond functional review, evaluate (a) code quality: naming, comment discipline (comments state constraints, not narration), idiomatic use of the approved stack, no dead code or speculative generality, test quality per AGENTS §5; (b) the Single Responsibility Principle — for this package the SRP line is the design's module law (§4): cli.py contains no logic and no subprocess, a domain module never spawns a process directly (only agents.py does, through the runner), runner.py never knows what a process is for, the project seam is config.py and nothing else; orchestrator.py orchestrates named operations and works in no primitive data; (c) a single level of abstraction per function body. Findings are fixed on the branch like any other finding.
6. Test review is the core: no test weakened; new tests assert typed outcomes or structure, not text; no sleeps; each new test sits at the lowest layer that can observe its behaviour; no test reaches the network or a real worktree.
7. Ship — your scope ENDS at PR-open plus the started supervised run: push the branch, open the PR to main with `gh pr create` (body: summary, the gate evidence, `Closes #2390` and no other close keyword), start the supervised run as in step 4, and report the PR URL and the run id. Do NOT watch CI yourself, do NOT tear down the worktree, do NOT close issues: the dispatcher owns the CI watch, teardown and at-merge closures. Never merge; never touch main.
8. Backlog duty: the moment you find out-of-scope work, search first (`gh issue list --repo D4id4los/taskboard --search "<keywords>" --state all --limit 20`), then comment on the existing issue or file a `backlog:` one (full label set at filing; existing labels only); report the numbers.

REPORT CONTRACT: your LAST message before you stop IS your report, and it ENDS with exactly one fenced yaml block keyed `harness_stage_report` (design §12) carrying: v: 1, chunk: 8, stage: 3, status, commits, gates, tests_added, goldens_touched (empty), deviations, out_of_scope, blocker.

Report before the block: verdict, findings (functional and mandate), what you fixed, the PR URL, the supervised run id or its refusal. Never merge; never touch main.
```

## 10. Chunk 9 — Scheduling, status view, usage report, read skill (`dx/harness-scheduling-status`, #2391)

- **Covers** (normative: design §5, §14, §18, §20; the law-retirement
  rows the operator rules):
  1. `--max-parallel N` across chunks under the unchanged cap of three
     live sessions, with the 180-second stagger; a chunk is "ready"
     when its dependencies are `done` runs in the ledger or merged
     PRs.
  2. Unattended merging: `dispatch run` merges through `pr merge`'s
     guards at `ready_for_merge` unless `--no-merge` — the staging of
     design §17 point B ends here.
  3. `harness status` — the one-screen project state, composed from
     the existing read functions only: issues due and the top of the
     ranked queue, milestones with their open and closed counts
     (`harness milestone progress`; operator amendment 2026-12-29),
     worktrees with class and cache warmth, runs in flight with their
     state, PRs and their check state.
  4. `harness usage report [--since <t>]` — tokens and retries per
     chunk, stage and model from the ledger; unknown usage is reported
     as unknown, never as zero.
  5. `--compressed` — stage 2 only, for a chunk row the dispatcher
     marks docs-only explicitly (the law's §7); never inferred.
  6. `.agents/skills/harness-read/SKILL.md` — the agent-facing
     read-only surface as a workspace skill (the cross-tool location;
     `.agents/` is not gitignored). An MCP server is a later issue if
     the skill proves insufficient — not this chunk.
  7. Bookkeeping: the dispatch-plan template gains one line naming the
     agent-facing read-only verbs; `AGENTS.md` and
     `docs/agent_dispatch.org` gain a pointer section ("The pipeline
     harness"); the law-retirement rows of design §20 that the
     operator has ruled (the dispatcher pastes them into the prompt).
- **Explicit non-goals**: no new git or `gh` call inside `status.py`
  (composition only); no GUI (#2393); no MCP server; no law edit
  beyond the ruled rows; no change to the stage digests' rule text.
- **Acceptance**:
  - [ ] Scheduler property tests: the live-session count never exceeds
        the cap under random completion orders; the stagger holds
        between consecutive starts.
  - [ ] `harness status --json` is one document with one schema string
        and the parts' data; one golden one-screen table; no function
        in `status.py` calls git or `gh` (the reviewer greps).
  - [ ] The usage report's null policy is pinned: a stage with unknown
        usage is reported as unknown, not as 0.
  - [ ] `harness milestone progress` lists each milestone's open and
        closed counts as typed rows from the cache; in the end-to-end
        fixture `dispatch run` merges at `ready_for_merge` without
        `--no-merge` and parks with it (one test each).
  - [ ] `--compressed` refuses a chunk the dispatcher did not mark
        docs-only.
  - [ ] The skill's frontmatter carries `name` and `description`; it
        lists read verbs only (no write verb appears in it);
        `git check-ignore .agents/skills/harness-read/SKILL.md` exits
        1.
  - [ ] `scripts/stage-digest-check.sh --self-test` and the run are
        green after the law edits; every law edit traces to a ruled
        row (the PR body lists them).
  - [ ] The template amendment is one line and the template's
        guidance comment stays accurate.

**Prompt 9.1 (planning):**

```text
You are the stage-1 PLANNING agent for chunk 9 of the pipeline-harness implementation dispatch plan ("scheduling, status view, usage report, read skill", branch dx/harness-scheduling-status, issue #2391) in the taskboard repo.

Where you work: /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-scheduling-status on branch dx/harness-scheduling-status, created by the dispatcher off the fetched origin/main. THE CWD TRAP: your shell resets cwd on EVERY command — start every command with `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-scheduling-status && `. If the worktree is missing, STOP and report — never recreate it. Never read or measure code in the main checkout /home/viktoria/src/taskboard and never run a script from there; scratch files go under /var/tmp, never /tmp.

Precondition: `git rev-parse --abbrev-ref HEAD` prints dx/harness-scheduling-status, and chunk 8 has landed — `ls harness/src/harness/dispatch/orchestrator.py harness/src/harness/dispatch/ledger.py` succeeds and `git log --oneline -5 -- harness/src/harness/dispatch/` shows chunk 8's commits. If not, STOP and report instead of planning.

LAW-RETIREMENT RULINGS — the operator's ruled rows of design §20, pasted by the dispatcher between the markers (only these law texts may be edited; an empty slot means "no law edit in this chunk"):
<<<RULINGS
(RULINGS)
RULINGS>>>

1. FIRST action: create your deliverable with its title and outline stub before any further reading — .artifacts/plans/<today>-harness-scheduling-status-plan.md (#2136).
2. Read, in order: AGENTS.md §5, §7, §8 and §10; .artifacts/templates/stage-digests/planner.md; docs/agent_dispatch.org in full; .artifacts/templates/dispatch-plan.md (the template you amend by one line); the design plan .artifacts/plans/2026-12-29-pipeline-harness-design-plan.md — §1 fact 15 (ZCode workspace skill locations); §3; §4; §5; §14; §18; §20 (normative for this chunk); §15; the dispatch plan .artifacts/plans/2026-12-29-pipeline-harness-implementation-dispatch-plan.md §1 and §10. The digest's Rust-only rules are inert for this package; its discipline rules bind.
3. Read the seams you extend: harness/src/harness/dispatch/orchestrator.py, ledger.py and admission.py; every read function the status view composes — issues/rank.py, issues/due.py, worktrees/status.py, cache/status.py, pr/watch.py, gates/status.py; cli.py, output.py, clock.py and their tests; scripts/stage-digest-check.sh (the gate your law edits must keep green). Tests you must not break: every test under harness/tests/.
4. Write the TDD-first chunk plan in the house [Plan] style. Settle, with a recorded decision each: the scheduler's loop and its readiness rule; the status document's schema and the one-screen table's columns; the usage report's aggregation and its unknown-usage policy; `harness milestone progress` (open and closed counts per milestone, from the cache — operator amendment 2026-12-29); switching unattended merging on inside `dispatch run` (the `--no-merge` flag stays as the opt-out; design §17 point B ends here); `--compressed`'s explicit marker and its refusal; the skill file's exact text (frontmatter with name and description; read verbs only); the template's one-line amendment; the pointer section's text in AGENTS.md and docs/agent_dispatch.org; the exact edit for each ruled law-retirement row between the markers above — no other law text changes. Name every test (file and function) at the lowest layer that observes the behaviour — typed assertions, the fakes, the injected clock and sleeper, no network, no sleeps, no text assertions — and give the RED→GREEN order per behaviour. The scheduler's two properties and the unknown-usage test need their strategies and fixtures described. Resolve every open question with a recorded decision; a deviation from the design needs a recorded reason. This plan does not write stage prompts — the dispatch plan §10 carries them verbatim; cite them.
5. Commit it: `docs(plan): <subject> (#2391)` with a body. No implementation; no push; never --no-verify. You need no cargo command; if you ever run one it goes through scripts/memory-gate.sh.
6. Backlog duty: the moment you find out-of-scope work, search first (`gh issue list --repo D4id4los/taskboard --search "<keywords>" --state all --limit 20`), then comment on the existing issue or file a `backlog:` one (full label set at filing: backlog, a category, p1–p3, effort:*, scope:*; existing labels only); report the numbers. "No push" never means "no issues".

REPORT CONTRACT: your LAST message before you stop IS your report, and it ENDS with exactly one fenced yaml block keyed `harness_stage_report` (design §12) carrying: v: 1, chunk: 9, stage: 1, status (done | blocked | deferred), commits (shas), gates (a list of {cmd, exit, passed, failed}), tests_added, goldens_touched (an empty list), deviations, out_of_scope (a list of {title, body}), blocker. The harness parses this block — produce it exactly.

Report: plan path, decisions, risks, estimated diff size.
```

**Prompt 9.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk 9 of the pipeline-harness implementation dispatch plan ("scheduling, status view, usage report, read skill", branch dx/harness-scheduling-status, issue #2391).

DISCIPLINE (binding — AGENTS.md and docs/agent_dispatch.org are the law; this is the restatement):
- Where you work: /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-scheduling-status on branch dx/harness-scheduling-status. THE CWD TRAP: your shell resets cwd on EVERY command — start every command with `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-scheduling-status && `. The dispatcher created your worktree; if it is missing, STOP and report — never recreate it. Never read or measure code in the main checkout /home/viktoria/src/taskboard and never run a script from there; scratch files go under /var/tmp, never /tmp.
- Do not stage any Rust-relevant path (.rs, Cargo.toml, Cargo.lock, .cargo/*.toml) — that would turn the pre-commit hook into a gated clippy build. If you find the chunk needs one, STOP and report instead. If you ever run cargo it goes through scripts/memory-gate.sh — never bare, never --no-verify.
- The harness's own gates, from harness/: `uv run ruff check .`, `uv run ruff format --check .`, `uv run mypy .`, `uv run pytest .`; and `uv run harness commit lint --range origin/main..HEAD` — a violation is a finding. Quote every command you ran with its exit code.
- Long commands (>~5 min or >~600 s silent) run backgrounded with useful work between polls; no sleep-loop pollers; commit all landed work BEFORE any wait. Gate-lock deferral: when the lock is contended and no useful work remains, commit, report "gate deferred: lock held by <holder>", and end the stage. Never cargo mutants; never the coverage trio (CI's Code Coverage job is the oracle).
- Commits: `<type>(harness): <short-desc> (#2391)` plus a body; every commit stands alone; fixups are folded by amend/reword, never committed as duplicate-subject commits.
- Background hygiene: stop only background commands YOU started, by task id or PID — never by command pattern. Never print a token or credential.

1. Read, in order: .artifacts/templates/stage-digests/implementer.md; AGENTS.md §5, §7, §8, §10; .artifacts/templates/dispatch-plan.md; the design plan .artifacts/plans/2026-12-29-pipeline-harness-design-plan.md §3, §4, §5, §14, §15, §18, §20; the dispatch plan .artifacts/plans/2026-12-29-pipeline-harness-implementation-dispatch-plan.md §1 and §10; then the stage-1 plan .artifacts/plans/*-harness-scheduling-status-plan.md in your worktree (its schema, scheduler design, skill text, the exact law edits per ruled row, test catalogue and RED→GREEN order are binding; a deviation needs a recorded reason). The digest's Rust-only rules are inert for this package; its discipline rules bind.
2. Implement exactly per the stage-1 plan, TDD: write or flip the test first, see it fail for the expected reason, then implement. A failing new test is as likely a production bug as a test bug — judge both before changing anything. Never weaken a correct test to make it pass.
3. HARNESS HARD RULES (design §3, binding): a verb is a pure function over injected runners and a clock, returning a frozen dataclass or a typed error; every JSON document carries `schema` and `v`; no test touches the network; typed assertions only; no sleeps and no wall-clock reads in library code — every wait goes through the injected sleeper; fakes over mocks; no quality ceilings; Python 3.12 syntax only; mypy strict clean with no unjustified `type: ignore`; the dependency set is unchanged.
4. THIS CHUNK'S OWN LAW (design §14 and §20): the status view COMPOSES the existing read functions — status.py calls no git and no gh itself; the usage report never turns an unknown usage into a zero; the scheduler never exceeds the cap of three live sessions and keeps the 180-second stagger; `--compressed` runs only for a chunk the dispatcher marked docs-only and refuses otherwise; the skill file lists read verbs only — no write verb appears in it; a law text is edited ONLY where the operator ruled a retirement row, and `scripts/stage-digest-check.sh --self-test && scripts/stage-digest-check.sh` stays green after the edit.
5. Order of work: the scheduler, the usage report, the status view and its golden table, `--compressed`, the skill, the template line, the pointer section and the ruled law edits last — each law edit its own commit whose body names the ruled row. Commit after each behaviour goes green; no WIP subjects.
6. Before every commit confirm `git diff --cached --name-only` contains no Rust-relevant path.
7. No push, no PR — shipping is stage 3's last task. Never merge; never touch main.
8. Backlog duty: the moment you find out-of-scope work, search first (`gh issue list --repo D4id4los/taskboard --search "<keywords>" --state all --limit 20`), then comment on the existing issue or file a `backlog:` one (full label set at filing; existing labels only); report the numbers. "No push" never means "no issues".

REPORT CONTRACT: your LAST message before you stop IS your report, and it ENDS with exactly one fenced yaml block keyed `harness_stage_report` (design §12) carrying: v: 1, chunk: 9, stage: 2, status (done | blocked | deferred), commits (shas), gates (a list of {cmd, exit, passed, failed}), tests_added, goldens_touched (an empty list), deviations, out_of_scope (a list of {title, body}), blocker. The harness parses this block — produce it exactly.

Report before the block: every gate command verbatim with exit code and counts, the tests you added, the law edits you made (one line each, naming its ruled row), each deviation from the plan with its reason, the issues filed or commented.
```

**Prompt 9.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk 9 of the pipeline-harness implementation dispatch plan ("scheduling, status view, usage report, read skill", branch dx/harness-scheduling-status, issue #2391).

DISCIPLINE (binding — AGENTS.md and docs/agent_dispatch.org are the law; this is the restatement):
- Where you work: /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-scheduling-status on branch dx/harness-scheduling-status (recreate nothing; if missing, STOP and report). THE CWD TRAP: your shell resets cwd on EVERY command — start every command with `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-scheduling-status && `. Never read or measure code in the main checkout /home/viktoria/src/taskboard and never run a script from there; scratch under /var/tmp.
- Do not stage any Rust-relevant path (.rs, Cargo.toml, Cargo.lock, .cargo/*.toml). The post-rebase verification pair below is the one sanctioned cargo use: it goes through scripts/memory-gate.sh — never bare, never --no-verify.
- The harness's own gates, from harness/: `uv run ruff check .`, `uv run ruff format --check .`, `uv run mypy .`, `uv run pytest .`; and `uv run harness commit lint --range origin/main..HEAD` — a violation is a finding. Quote every command you ran with its exit code.
- Long commands (>~5 min or >~600 s silent) run backgrounded with useful work between polls; no sleep-loop pollers; commit all landed work BEFORE any wait. Gate-lock deferral: when the lock is contended and no useful work remains, commit, report "gate deferred: lock held by <holder>", and end the stage. Never cargo mutants; never the coverage trio.
- Commits: `<type>(harness): <short-desc> (#2391)` plus a body; fix every finding by amend/reword — no duplicate-subject fixups; every commit still stands alone.
- Background hygiene: stop only background commands YOU started, by task id or PID — never by command pattern. Never print a token or credential.

1. Read .artifacts/templates/stage-digests/reviewer.md, AGENTS.md §5, §7, §8, §10, docs/agent_dispatch.org in full, .artifacts/templates/dispatch-plan.md, the design plan .artifacts/plans/2026-12-29-pipeline-harness-design-plan.md §3, §4, §5, §14, §15, §18, §20, the dispatch plan .artifacts/plans/2026-12-29-pipeline-harness-implementation-dispatch-plan.md §1 and §10 (the Acceptance list is your checklist; the code-quality mandate applies to you), and the stage-1 plan with its per-row law edits.

EVIDENCE BLOCK — stage 2's hand-off block, pasted by the dispatcher between the markers:
<<<EVIDENCE
(EVIDENCE)
EVIDENCE>>>
Do not re-run a command whose evidence you hold unless you doubt a specific result — then name the doubt and re-run that one thing.

2. Begin by rebasing onto main: `git fetch origin --prune`, rebase the branch onto origin/main (AGENTS §8's rebase dance; drop already-merged duplicates; resolve only real conflicts), then — because sequencer replays skip the pre-commit hook (#1796) — run `cargo fmt --all -- --check` and `scripts/memory-gate.sh cargo clippy --workspace --all-targets -- -D warnings` at the rewritten tip; push `--force-with-lease` only when history was rewritten. Then review the FULL branch diff versus the POST-rebase base (`git diff origin/main...HEAD`).
3. Functional focus — this chunk's specific traps: (a) `git diff origin/main...HEAD -- AGENTS.md docs/agent_dispatch.org .artifacts/templates/dispatch-plan.md .artifacts/templates/stage-digests/` shows ONLY the edits the stage-1 plan lists for ruled rows plus the pointer section and the one template line — any other law-text change is a finding and is reverted; `scripts/stage-digest-check.sh --self-test && scripts/stage-digest-check.sh` exits 0 (quote it); (b) `status.py` contains no subprocess, git or gh call (grep) — it composes the existing read functions; (c) the unknown-usage test pins an unknown as unknown, and no aggregation in the report coerces None to 0 (read the aggregation); (d) the scheduler's cap property is not vacuous — read the generator and the completion-order strategy; (e) `--compressed` refuses an unmarked chunk with a typed refusal; (f) the skill file's frontmatter has name and description, it lists read verbs only, and `git check-ignore .agents/skills/harness-read/SKILL.md` exits 1 (quote it); (g) the golden one-screen table matches the rendered output byte-for-byte; (h) the template's guidance comment still describes the amended template truthfully.
4. Code-quality mandate: beyond functional review, evaluate (a) code quality: naming, comment discipline (comments state constraints, not narration), idiomatic use of the approved stack, no dead code or speculative generality, test quality per AGENTS §5; (b) the Single Responsibility Principle — for this package the SRP line is the design's module law (§4): cli.py contains no logic and no subprocess, a domain module never spawns a process directly, runner.py never knows what git or gh is, the project seam is config.py and nothing else; status.py composes and computes nothing of its own; (c) a single level of abstraction per function body. Findings are fixed on the branch like any other finding.
5. Test review is the core: no test weakened; new tests assert typed outcomes or structure, not text; no sleeps; each new test sits at the lowest layer that can observe its behaviour; no test reaches the network.
6. Ship — your scope ENDS at PR-open: push the branch, open the PR to main with `gh pr create` (body: summary, the gate evidence, the list of law edits with their ruled rows, `Closes #2391` and no other close keyword), and report the URL. Do NOT watch CI, do NOT tear down the worktree, do NOT close issues: the dispatcher owns the CI watch, teardown and at-merge closures. Never merge; never touch main.
7. Backlog duty: the moment you find out-of-scope work, search first (`gh issue list --repo D4id4los/taskboard --search "<keywords>" --state all --limit 20`), then comment on the existing issue or file a `backlog:` one (full label set at filing; existing labels only); report the numbers.

REPORT CONTRACT: your LAST message before you stop IS your report, and it ENDS with exactly one fenced yaml block keyed `harness_stage_report` (design §12) carrying: v: 1, chunk: 9, stage: 3, status, commits, gates, tests_added, goldens_touched (empty), deviations, out_of_scope, blocker.

Report before the block: verdict, findings (functional and mandate), what you fixed, the PR URL. Never merge; never touch main.
```

## 11. Chunk 10 — Git utilities (`dx/harness-git-utils`, #2392)

- **Covers** (normative: design §18's chunk row; `AGENTS.md` §8 for
  the dance; `docs/agent_dispatch.org` §2 for #1796; `AGENTS.md` §7
  for the flaky conventions):
  1. `harness git rebase-stack --landed <tip> --branch <b>
     [--worktree <w>]` — `git fetch origin --prune`, `git rebase
     --onto origin/main <tip> <branch>`, the post-rebase verification
     pair through the memory gate, `git push --force-with-lease`.
  2. `harness issue flaky-record --test "<test id>"
     [--observation-file <f>]` — search-first over the
     `flaky-test` issues; append the observation or file it with
     exactly `{flaky-test, watchlist, testing}`.
- **Explicit non-goals**: no fix of any flaky test and no change to
  any product test file; no plain `--force`; no automatic resolution
  of a conflict.
- **Acceptance**:
  - [ ] In a fixture repository with a landed upstream branch and a
        stacked branch, `rebase-stack` drops the duplicate commits
        (the count is pinned), runs the verification pair through the
        memory gate (recorded argv, never executed), and pushes with
        `--force-with-lease` only.
  - [ ] A conflict is the typed `RebaseConflict`: no push, the branch
        restored to its pre-rebase state, a human takes over.
  - [ ] `flaky-record` on an existing issue appends the observation
        comment (no second issue); with none it creates exactly one
        issue with exactly the three labels (the validator's exception
        set exercised end to end) under the title convention
        `flaky-test: <test name> (<context>)`.
  - [ ] No file under `crates/` or `tests/` changes in the diff.
  - [ ] Live smoke (only with `HARNESS_SMOKE=1`): `harness issue
        search "flaky:" --json` — a read.

**Prompt 10.1 (planning):**

```text
You are the stage-1 PLANNING agent for chunk 10 of the pipeline-harness implementation dispatch plan ("git utilities", branch dx/harness-git-utils, issue #2392) in the taskboard repo.

Where you work: /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-git-utils on branch dx/harness-git-utils, created by the dispatcher off the fetched origin/main. THE CWD TRAP: your shell resets cwd on EVERY command — start every command with `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-git-utils && `. If the worktree is missing, STOP and report — never recreate it. Never read or measure code in the main checkout /home/viktoria/src/taskboard and never run a script from there; scratch files go under /var/tmp, never /tmp.

Precondition: `git rev-parse --abbrev-ref HEAD` prints dx/harness-git-utils, and chunks 1, 2 and 5 have landed — `ls harness/pyproject.toml harness/src/harness/gh/issues.py harness/src/harness/gh/labels.py harness/src/harness/pr/watch.py harness/src/harness/gates/memory_gate.py` all succeed. If not, STOP and report instead of planning.

1. FIRST action: create your deliverable with its title and outline stub before any further reading — .artifacts/plans/<today>-harness-git-utils-plan.md (#2136).
2. Read, in order: AGENTS.md §5, §7 (the flaky-test conventions) and §8 (the stacked-PR rebase dance); .artifacts/templates/stage-digests/planner.md; docs/agent_dispatch.org §2 (the #1796 sequencer rule and the post-rebase verification pair); the design plan .artifacts/plans/2026-12-29-pipeline-harness-design-plan.md — §3; §4; §7 (the client and the validator you reuse); §10 (the rebase wrapper's existing refusal); §15; §18; the dispatch plan .artifacts/plans/2026-12-29-pipeline-harness-implementation-dispatch-plan.md §1 and §11. The digest's Rust-only rules are inert for this package; its discipline rules bind.
3. Read the seams you extend: harness/src/harness/gh/client.py, gh/labels.py, gh/issues.py, pr/watch.py (the existing `pr-watch.sh rebase` wrapper and its `RebaseConflict`), gates/memory_gate.py, runner.py, errors.py, cli.py, output.py and their tests; templates/gh/ (the comment templates you extend). Tests you must not break: every test under harness/tests/.
4. Write the TDD-first chunk plan in the house [Plan] style. Settle, with a recorded decision each: the exact `rebase-stack` command sequence (fetch, `git rebase --onto origin/main <tip> <branch>` in the named worktree, the verification pair's argv through the memory gate, the push) and its handling of a conflict (abort so the branch is exactly as it was, then the typed outcome); the landed-tip argument's validation (it must be an ancestor of origin/main — refuse otherwise); how the dropped duplicate commits are counted and reported; the flaky title grammar and the observation comment template; the search-first query; the fakes (a fixture repository with a landed upstream and a stacked branch; the recording runner; the recording gh fake with an existing and with no existing flaky issue). Name every test (file and function) at the lowest layer that observes the behaviour — typed assertions, the fakes, no network, no sleeps, no text assertions — and give the RED→GREEN order per behaviour. Resolve every open question with a recorded decision; a deviation from the design needs a recorded reason. This plan does not write stage prompts — the dispatch plan §11 carries them verbatim; cite them.
5. Commit it: `docs(plan): <subject> (#2392)` with a body. No implementation; no push; never --no-verify. You need no cargo command; if you ever run one it goes through scripts/memory-gate.sh.
6. Backlog duty: the moment you find out-of-scope work, search first (`gh issue list --repo D4id4los/taskboard --search "<keywords>" --state all --limit 20`), then comment on the existing issue or file a `backlog:` one (full label set at filing: backlog, a category, p1–p3, effort:*, scope:*; existing labels only); report the numbers. "No push" never means "no issues".

REPORT CONTRACT: your LAST message before you stop IS your report, and it ENDS with exactly one fenced yaml block keyed `harness_stage_report` (design §12) carrying: v: 1, chunk: 10, stage: 1, status (done | blocked | deferred), commits (shas), gates (a list of {cmd, exit, passed, failed}), tests_added, goldens_touched (an empty list), deviations, out_of_scope (a list of {title, body}), blocker. The harness parses this block — produce it exactly.

Report: plan path, decisions, risks, estimated diff size.
```

**Prompt 10.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk 10 of the pipeline-harness implementation dispatch plan ("git utilities", branch dx/harness-git-utils, issue #2392).

DISCIPLINE (binding — AGENTS.md and docs/agent_dispatch.org are the law; this is the restatement):
- Where you work: /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-git-utils on branch dx/harness-git-utils. THE CWD TRAP: your shell resets cwd on EVERY command — start every command with `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-git-utils && `. The dispatcher created your worktree; if it is missing, STOP and report — never recreate it. Never read or measure code in the main checkout /home/viktoria/src/taskboard and never run a script from there; scratch files go under /var/tmp, never /tmp.
- Do not stage any Rust-relevant path (.rs, Cargo.toml, Cargo.lock, .cargo/*.toml) — that would turn the pre-commit hook into a gated clippy build. If you find the chunk needs one, STOP and report instead. If you ever run cargo it goes through scripts/memory-gate.sh — never bare, never --no-verify.
- The harness's own gates, from harness/: `uv run ruff check .`, `uv run ruff format --check .`, `uv run mypy .`, `uv run pytest .`; and `uv run harness commit lint --range origin/main..HEAD` — a violation is a finding. Quote every command you ran with its exit code.
- Long commands (>~5 min or >~600 s silent) run backgrounded with useful work between polls; no sleep-loop pollers; commit all landed work BEFORE any wait. Gate-lock deferral: when the lock is contended and no useful work remains, commit, report "gate deferred: lock held by <holder>", and end the stage. Never cargo mutants; never the coverage trio (CI's Code Coverage job is the oracle).
- Commits: `<type>(harness): <short-desc> (#2392)` plus a body; every commit stands alone; fixups are folded by amend/reword, never committed as duplicate-subject commits.
- Background hygiene: stop only background commands YOU started, by task id or PID — never by command pattern. Never print a token or credential.

1. Read, in order: .artifacts/templates/stage-digests/implementer.md; AGENTS.md §5, §7, §8; docs/agent_dispatch.org §2 (the #1796 rule); the design plan .artifacts/plans/2026-12-29-pipeline-harness-design-plan.md §3, §4, §7, §10, §15, §18; the dispatch plan .artifacts/plans/2026-12-29-pipeline-harness-implementation-dispatch-plan.md §1 and §11; then the stage-1 plan .artifacts/plans/*-harness-git-utils-plan.md in your worktree (its command sequences, title grammar, template, test catalogue, decisions and RED→GREEN order are binding; a deviation needs a recorded reason). The digest's Rust-only rules are inert for this package; its discipline rules bind.
2. Implement exactly per the stage-1 plan, TDD: write or flip the test first, see it fail for the expected reason, then implement. A failing new test is as likely a production bug as a test bug — judge both before changing anything. Never weaken a correct test to make it pass.
3. HARNESS HARD RULES (design §3, binding): a verb is a pure function over injected runners and a clock, returning a frozen dataclass or a typed error; errors are typed variants, never strings; argv is a list, never a shell string; bodies come from files; every JSON document carries `schema` and `v`; no test touches the network — gh is always the recording fake, git is real only in throwaway fixture repositories under tmp_path, the verification pair is recorded and never executed; typed assertions only; no sleeps and no wall-clock reads; fakes over mocks; no quality ceilings; Python 3.12 syntax only; mypy strict clean with no unjustified `type: ignore`; the dependency set is unchanged.
4. THIS CHUNK'S OWN LAW: the rebase dance is AGENTS.md §8's sequence exactly — `--onto origin/main` past the landed tip, duplicates dropped, the post-rebase verification pair (`cargo fmt --all -- --check` and `scripts/memory-gate.sh cargo clippy --workspace --all-targets -- -D warnings`) because sequencer replays skip the hook (#1796), and a push that is `--force-with-lease` and nothing else; a conflict aborts the rebase so the branch is exactly as it was and returns the typed `RebaseConflict` — a human takes over, nothing is pushed. `flaky-record` is bookkeeping around a judgement that stays human: you NEVER fix a flaky test and no file under crates/ or tests/ changes; search first; a new issue carries exactly the three labels of the exception set and the title convention `flaky-test: <test name> (<context>)`.
5. Order of work: `rebase-stack` (the happy path, then the refusal of a tip that is not an ancestor of origin/main, then the conflict), then `flaky-record` (existing issue, then none). Commit after each behaviour goes green; no WIP subjects.
6. Before every commit confirm `git diff --cached --name-only` contains no Rust-relevant path and nothing under crates/ or tests/.
7. No push, no PR — shipping is stage 3's last task. Never merge; never touch main.
8. Backlog duty: the moment you find out-of-scope work, search first (`gh issue list --repo D4id4los/taskboard --search "<keywords>" --state all --limit 20`), then comment on the existing issue or file a `backlog:` one (full label set at filing; existing labels only); report the numbers. "No push" never means "no issues".

REPORT CONTRACT: your LAST message before you stop IS your report, and it ENDS with exactly one fenced yaml block keyed `harness_stage_report` (design §12) carrying: v: 1, chunk: 10, stage: 2, status (done | blocked | deferred), commits (shas), gates (a list of {cmd, exit, passed, failed}), tests_added, goldens_touched (an empty list), deviations, out_of_scope (a list of {title, body}), blocker. The harness parses this block — produce it exactly.

Report before the block: every gate command verbatim with exit code and counts, the tests you added, each deviation from the plan with its reason, the issues filed or commented.
```

**Prompt 10.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk 10 of the pipeline-harness implementation dispatch plan ("git utilities", branch dx/harness-git-utils, issue #2392).

DISCIPLINE (binding — AGENTS.md and docs/agent_dispatch.org are the law; this is the restatement):
- Where you work: /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-git-utils on branch dx/harness-git-utils (recreate nothing; if missing, STOP and report). THE CWD TRAP: your shell resets cwd on EVERY command — start every command with `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-git-utils && `. Never read or measure code in the main checkout /home/viktoria/src/taskboard and never run a script from there; scratch under /var/tmp.
- Do not stage any Rust-relevant path (.rs, Cargo.toml, Cargo.lock, .cargo/*.toml). The post-rebase verification pair below is the one sanctioned cargo use: it goes through scripts/memory-gate.sh — never bare, never --no-verify.
- The harness's own gates, from harness/: `uv run ruff check .`, `uv run ruff format --check .`, `uv run mypy .`, `uv run pytest .`; and `uv run harness commit lint --range origin/main..HEAD` — a violation is a finding. Quote every command you ran with its exit code.
- Long commands (>~5 min or >~600 s silent) run backgrounded with useful work between polls; no sleep-loop pollers; commit all landed work BEFORE any wait. Gate-lock deferral: when the lock is contended and no useful work remains, commit, report "gate deferred: lock held by <holder>", and end the stage. Never cargo mutants; never the coverage trio.
- Commits: `<type>(harness): <short-desc> (#2392)` plus a body; fix every finding by amend/reword — no duplicate-subject fixups; every commit still stands alone.
- Background hygiene: stop only background commands YOU started, by task id or PID — never by command pattern. Never print a token or credential.

1. Read .artifacts/templates/stage-digests/reviewer.md, AGENTS.md §5, §7, §8, docs/agent_dispatch.org §2, the design plan .artifacts/plans/2026-12-29-pipeline-harness-design-plan.md §3, §4, §7, §10, §15, §18, the dispatch plan .artifacts/plans/2026-12-29-pipeline-harness-implementation-dispatch-plan.md §1 and §11 (the Acceptance list is your checklist; the code-quality mandate applies to you), and the stage-1 plan.

EVIDENCE BLOCK — stage 2's hand-off block, pasted by the dispatcher between the markers:
<<<EVIDENCE
(EVIDENCE)
EVIDENCE>>>
Do not re-run a command whose evidence you hold unless you doubt a specific result — then name the doubt and re-run that one thing.

2. Begin by rebasing onto main: `git fetch origin --prune`, rebase the branch onto origin/main (AGENTS.md §8's rebase dance; drop already-merged duplicates; resolve only real conflicts), then — because sequencer replays skip the pre-commit hook (#1796) — run `cargo fmt --all -- --check` and `scripts/memory-gate.sh cargo clippy --workspace --all-targets -- -D warnings` at the rewritten tip; push `--force-with-lease` only when history was rewritten. Then review the FULL branch diff versus the POST-rebase base (`git diff origin/main...HEAD`).
3. Functional focus — this chunk's specific traps: (a) the rebase sequence is AGENTS.md §8's exactly — `git rebase --onto origin/main <tip> <branch>` — and the fixture proves the duplicate commits are gone by count; (b) a conflict aborts the rebase (the branch's HEAD is byte-identical to before), returns the typed `RebaseConflict`, and produces no push argv; (c) a landed tip that is not an ancestor of origin/main is refused before anything runs; (d) the verification pair's argv goes through scripts/memory-gate.sh and is recorded, never executed, in tests; (e) every force flag in the diff is `--force-with-lease` (grep the diff for `--force`); (f) `flaky-record` creates exactly one issue with exactly the labels {flaky-test, watchlist, testing} and no other (assert the argv), appends to an existing issue without creating, and its title follows the convention; (g) `git diff origin/main...HEAD --stat -- crates/ tests/` is empty — no product or test file changed, no flaky test was "fixed" (AGENTS.md §7); (h) no test reaches the network.
4. Code-quality mandate: beyond functional review, evaluate (a) code quality: naming, comment discipline (comments state constraints, not narration), idiomatic use of the approved stack, no dead code or speculative generality, test quality per AGENTS §5; (b) the Single Responsibility Principle — for this package the SRP line is the design's module law (§4): cli.py contains no logic and no subprocess, a domain module never spawns a process directly, runner.py never knows what git or gh is, the project seam is config.py and nothing else; the command sequences live in one module each; (c) a single level of abstraction per function body. Findings are fixed on the branch like any other finding.
5. Test review is the core: no test weakened; new tests assert typed outcomes or structure, not text; no sleeps; each new test sits at the lowest layer that can observe its behaviour; no test reaches the network.
6. Ship — your scope ENDS at PR-open: push the branch, open the PR to main with `gh pr create` (body: summary, the gate evidence, `Closes #2392` and no other close keyword), and report the URL. Do NOT watch CI, do NOT tear down the worktree, do NOT close issues: the dispatcher owns the CI watch, teardown and at-merge closures. Never merge; never touch main.
7. Backlog duty: the moment you find out-of-scope work, search first (`gh issue list --repo D4id4los/taskboard --search "<keywords>" --state all --limit 20`), then comment on the existing issue or file a `backlog:` one (full label set at filing; existing labels only); report the numbers.

REPORT CONTRACT: your LAST message before you stop IS your report, and it ENDS with exactly one fenced yaml block keyed `harness_stage_report` (design §12) carrying: v: 1, chunk: 10, stage: 3, status, commits, gates, tests_added, goldens_touched (empty), deviations, out_of_scope, blocker.

Report before the block: verdict, findings (functional and mandate), what you fixed, the PR URL. Never merge; never touch main.
```

## 12. Chunk 11 — Cutover (`dx/harness-cutover`, #2395)

- **Covers** (normative: design §14 enforcement, §16, §20; rulings
  Q5 and Q9; facts 25 and 26). Added from the operator's 2026-12-29
  answers: "Then we will switch this authorisation off (explicitly
  forbid gh commands if possible) and see if everything still works"
  (Q5) and "We enable it once the whole harness has been implemented
  to test its full functionality" (Q9):
  1. `.githooks/commit-msg` — chunk 6's shim, switched on; it skips
     with a notice when uv is absent; its fixture test moves with it
     and runs in the `check` job (#1675).
  2. `harness/src/harness/enforce.py` and the verb `harness enforce
     check` — the `PreToolUse` decision as a pure function over the
     hook's stdin payload: exit 2 with a deny reason for a `Bash`
     command whose invoked program is `gh`, a bare `cargo`, or a
     `git push`; exit 0 otherwise; typed verdicts.
  3. `<repo>/.zcode/config.json` — the workspace hook block
     (`hooks.enabled: true`; a `PreToolUse` entry with the `Bash`
     matcher; a `process` hook calling `harness enforce check`),
     force-added past the `.gitignore` like the agent definitions.
  4. The opencode counterpart — the same policy as permission rules
     on the roster agents of chunk 8 (`.opencode/agents/harness-*.md`)
     where that tool supports them, otherwise a recorded limitation in
     `harness/README.md`.
  5. The law re-rule — `AGENTS.md` §7's standing authorization and
     §10, `docs/agent_dispatch.org`'s corresponding bullets, the
     dispatch-plan template's "Backlog duty" lines and the three
     stage digests: stage agents no longer call `gh`; out-of-scope
     findings travel in the hand-off block's `out_of_scope` and the
     harness files them (`AGENTS.md` §7's rule for the dispatcher and
     the harness stays). Each edit names ruling Q5.
  6. The filing step in `dispatch` — `out_of_scope` entries of a
     verified stage report are filed through the GitHub layer
     (search-first, full label set) and recorded in the run's events.
  7. The trial run — one real docs-only chunk dispatched under
     enforcement (`harness dispatch run … --compressed`), its hook
     denials and its `out_of_scope` filing observed end to end.
- **Explicit non-goals**: no change to what `pr merge`'s guards
  accept; no new gate; no edit to a law text not named above; and no
  weakening of the deny list to make the trial pass — a false positive
  is a finding about the classifier, fixed in the classifier.
- **Acceptance** (stage 3 reviews against this list):
  - [ ] `.githooks/commit-msg` is installed once; the fixture test
        proves refuse-on-violation and skip-when-uv-absent; pinned
        ShellCheck clean at the pinned version.
  - [ ] `enforce check`'s decision table is pinned row by row: deny
        for `gh …` in each spelling the classifier covers
        (path-qualified, env-prefixed, inside `sh -c`, as any segment
        of a `&&`/`;`/pipe chain), for a bare `cargo …`, for
        `git push …`; allow for `scripts/memory-gate.sh cargo …`,
        `scripts/run-quality-gates.sh cargo …`, every `harness …`
        verb, and a line that merely mentions those words without
        invoking them — typed assertions only.
  - [ ] The hook's stdin payload schema is taken from the ZCode
        source (`~/src/ZCode`) with `file:line` citations, and a
        by-hand run on a sample payload is quoted in the commit body
        (the command, the exit code).
  - [ ] The workspace config parses; `hooks.enabled` is `true`; the
        matcher is exactly `Bash`; a dry hook run denies a
        `gh issue list` call and allows a `harness issue rank` call.
  - [ ] Every law edit traces to ruling Q5 or Q9 (the PR body lists
        them); `scripts/stage-digest-check.sh --self-test` and the run
        are green.
  - [ ] The filing step: a verified stage report's `out_of_scope`
        entries become issues or comments through the wrapper (the
        recording fake shows search-then-create), and an empty list
        makes zero calls.
  - [ ] The trial run is started by stage 3 and observed by the
        dispatcher; its record (the run id, the denials observed, the
        issues filed from the hand-off block) lands in the at-merge
        closure comment on #2395.

**Prompt 11.1 (planning):**

```text
You are the stage-1 PLANNING agent for chunk 11 of the pipeline-harness implementation dispatch plan ("cutover", branch dx/harness-cutover, issue #2395) in the taskboard repo.

Where you work: /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-cutover on branch dx/harness-cutover, created by the dispatcher off the fetched origin/main. THE CWD TRAP: your shell resets cwd on EVERY command — start every command with `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-cutover && `. If the worktree is missing, STOP and report — never recreate it. Never read or measure code in the main checkout /home/viktoria/src/taskboard and never run a script from there; scratch files go under /var/tmp, never /tmp.

Precondition: `git rev-parse --abbrev-ref HEAD` prints dx/harness-cutover, and chunks 8–10 have landed — `ls harness/src/harness/dispatch/orchestrator.py harness/src/harness/status.py .opencode/agents harness/hooks/commit-msg` all succeed. If not, STOP and report instead of planning.

1. FIRST action: create your deliverable with its title and outline stub before any further reading — .artifacts/plans/<today>-harness-cutover-plan.md (#2136).
2. Read, in order: AGENTS.md §7 (the standing authorization this chunk re-rules for stage agents) and §10; all three stage digests under .artifacts/templates/stage-digests/ (their backlog-duty lines); .artifacts/templates/dispatch-plan.md (its "Backlog duty" lines); docs/agent_dispatch.org §2 and §5; the design plan .artifacts/plans/2026-12-29-pipeline-harness-design-plan.md — §1 facts 25 and 26; §3; §12 (the hand-off block whose out_of_scope entries the harness will file); §14 (normative for this chunk); §16; §17 Q5 and Q9; §20; the dispatch plan .artifacts/plans/2026-12-29-pipeline-harness-implementation-dispatch-plan.md §1 and §12. The digest's Rust-only rules are inert for this package; its discipline rules bind — and note that this chunk changes what two of those lines will say after it lands.
3. Read the seams you extend: .githooks/pre-commit (its guarded blocks and its NOTE about comment lines that must not start with the word "shellcheck"), harness/hooks/commit-msg and tests/scripts/pre-commit-shellcheck-test.sh (chunk 6's shim and the stub-binary fixture idiom), harness/src/harness/dispatch/orchestrator.py, dispatch/report_block.py, gh/issues.py, config.py, cli.py and their tests. For the hook's input contract read the ZCode source, never a guess: /home/viktoria/src/ZCode/apps/zcode-cli/docs/design/v2/hooks.md and /home/viktoria/src/ZCode/apps/zcode-cli/docs/usage/09-hooks.md, and the parser they cite — record the stdin payload's field names with file:line. For the opencode counterpart read what the installed opencode (1.18.32) supports for bash permission rules on an agent (frontmatter `permissions` with action, resource and effect) and cite the page or the binary's own help. Tests you must not break: every test under harness/tests/ and every tests/scripts/*-test.sh.
4. Write the TDD-first chunk plan in the house [Plan] style. Settle, with a recorded decision each: the payload schema and how `enforce check` reads it (stdin, typed parse errors); the classifier — how a Bash command line is segmented (`&&`, `;`, pipes, `sh -c` bodies, env prefixes, path-qualified programs) and the rule that a segment denies only when the INVOKED program is `gh`, a bare `cargo`, or `git push`; the decision table's rows; the exact workspace config block; the opencode rules or the recorded limitation; the commit-msg hook's installation; the filing step (search-first, full label set, run events); the exact text of every law edit, each citing ruling Q5 or Q9; the trial run's design — a real docs-only chunk the dispatcher will name, run with `harness dispatch run … --compressed --milestone pipeline-harness`. Name every test (file and function) at the lowest layer that observes the behaviour — typed assertions, the recording fakes, sample hook payloads as fixtures, no network, no sleeps, no text assertions — and give the RED→GREEN order per behaviour. Resolve every open question with a recorded decision; a deviation from the design needs a recorded reason. This plan does not write stage prompts — the dispatch plan §12 carries them verbatim; cite them.
5. Commit it: `docs(plan): <subject> (#2395)` with a body. No implementation; no push; never --no-verify. You need no cargo command; if you ever run one it goes through scripts/memory-gate.sh.
6. Backlog duty: the moment you find out-of-scope work, search first (`gh issue list --repo D4id4los/taskboard --search "<keywords>" --state all --limit 20`), then comment on the existing issue or file a `backlog:` one (full label set at filing: backlog, a category, p1–p3, effort:*, scope:*; existing labels only); report the numbers. "No push" never means "no issues".

REPORT CONTRACT: your LAST message before you stop IS your report, and it ENDS with exactly one fenced yaml block keyed `harness_stage_report` (design §12) carrying: v: 1, chunk: 11, stage: 1, status (done | blocked | deferred), commits (shas), gates (a list of {cmd, exit, passed, failed}), tests_added, goldens_touched (an empty list), deviations, out_of_scope (a list of {title, body}), blocker. The harness parses this block — produce it exactly.

Report: plan path, the payload schema with citations, the opencode finding, decisions, risks, estimated diff size.
```

**Prompt 11.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk 11 of the pipeline-harness implementation dispatch plan ("cutover", branch dx/harness-cutover, issue #2395).

DISCIPLINE (binding — AGENTS.md and docs/agent_dispatch.org are the law; this is the restatement):
- Where you work: /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-cutover on branch dx/harness-cutover. THE CWD TRAP: your shell resets cwd on EVERY command — start every command with `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-cutover && `. The dispatcher created your worktree; if it is missing, STOP and report — never recreate it. Never read or measure code in the main checkout /home/viktoria/src/taskboard and never run a script from there; scratch files go under /var/tmp, never /tmp.
- Do not stage any Rust-relevant path (.rs, Cargo.toml, Cargo.lock, .cargo/*.toml) — that would turn the pre-commit hook into a gated clippy build. If you find the chunk needs one, STOP and report instead. If you ever run cargo it goes through scripts/memory-gate.sh — never bare, never --no-verify.
- The harness's own gates, from harness/: `uv run ruff check .`, `uv run ruff format --check .`, `uv run mypy .`, `uv run pytest .`; and `uv run harness commit lint --range origin/main..HEAD` — a violation is a finding. Quote every command you ran with its exit code.
- Long commands (>~5 min or >~600 s silent) run backgrounded with useful work between polls; no sleep-loop pollers; commit all landed work BEFORE any wait. Gate-lock deferral: when the lock is contended and no useful work remains, commit, report "gate deferred: lock held by <holder>", and end the stage. Never cargo mutants; never the coverage trio (CI's Code Coverage job is the oracle).
- Commits: `<type>(harness): <short-desc> (#2395)` plus a body; every commit stands alone; fixups are folded by amend/reword, never committed as duplicate-subject commits.
- Background hygiene: stop only background commands YOU started, by task id or PID — never by command pattern. Never print a token or credential.

1. Read, in order: .artifacts/templates/stage-digests/implementer.md; AGENTS.md §7 and §10; .artifacts/templates/dispatch-plan.md; docs/agent_dispatch.org §2 and §5; the design plan .artifacts/plans/2026-12-29-pipeline-harness-design-plan.md §3, §4, §12, §14, §16, §17 Q5 and Q9, §20; the dispatch plan .artifacts/plans/2026-12-29-pipeline-harness-implementation-dispatch-plan.md §1 and §12; then the stage-1 plan .artifacts/plans/*-harness-cutover-plan.md in your worktree (its payload schema with citations, decision table, law-edit texts, test catalogue, decisions and RED→GREEN order are binding; a deviation needs a recorded reason). The digest's Rust-only rules are inert for this package; its discipline rules bind.
2. Implement exactly per the stage-1 plan, TDD: write or flip the test first, see it fail for the expected reason, then implement. A failing new test is as likely a production bug as a test bug — judge both before changing anything. Never weaken a correct test to make it pass.
3. HARNESS HARD RULES (design §3, binding): `enforce check` is a pure function over the payload returning a typed verdict; argv is a list, never a shell string; no test touches the network; typed assertions only — never message text; no sleeps and no wall-clock reads; fakes over mocks; Python 3.12 syntax only; mypy strict clean with no unjustified `type: ignore`; the dependency set is unchanged.
4. THIS CHUNK'S OWN LAW (design §14, §16; rulings Q5 and Q9): the classifier denies a command segment only when its INVOKED program is `gh`, a bare `cargo`, or `git push` — a line that merely mentions those words is allowed, and `scripts/memory-gate.sh cargo …` is allowed; you never widen or narrow the deny list to make a test or the trial pass — a wrong verdict is fixed in the classifier with a new row. The hook reads its payload schema from the ZCode source citations in the plan, never from a guess. `.githooks/commit-msg` is installed exactly once and still skips with a notice when uv is absent. The workspace config under .zcode/ is force-added past the .gitignore (as the agent definitions were). Every law edit is the plan's text, cites its ruling in the commit body, and touches nothing else: no merge guard changes, no new gate. The filing step runs search-first with the full label set and makes zero calls for an empty out_of_scope list.
5. Order of work: the classifier and its decision table, the hook config and its dry run on sample payloads, the opencode rules, the filing step, the commit-msg hook, the law edits last — each law edit its own commit naming its ruling. Do NOT start the trial run: it is stage 3's task. Commit after each behaviour goes green; no WIP subjects.
6. Before every commit confirm `git diff --cached --name-only` contains no Rust-relevant path, and run `scripts/stage-digest-check.sh --self-test && scripts/stage-digest-check.sh` after any digest or law edit.
7. No push, no PR — shipping is stage 3's last task. Never merge; never touch main.
8. Backlog duty: the moment you find out-of-scope work, search first (`gh issue list --repo D4id4los/taskboard --search "<keywords>" --state all --limit 20`), then comment on the existing issue or file a `backlog:` one (full label set at filing; existing labels only); report the numbers. "No push" never means "no issues".

REPORT CONTRACT: your LAST message before you stop IS your report, and it ENDS with exactly one fenced yaml block keyed `harness_stage_report` (design §12) carrying: v: 1, chunk: 11, stage: 2, status (done | blocked | deferred), commits (shas), gates (a list of {cmd, exit, passed, failed}), tests_added, goldens_touched (an empty list), deviations, out_of_scope (a list of {title, body}), blocker. The harness parses this block — produce it exactly.

Report before the block: every gate command verbatim with exit code and counts, the tests you added, the law edits you made (one line each, naming its ruling), the by-hand dry run of the hook (command and exit code), each deviation from the plan with its reason, the issues filed or commented.
```

**Prompt 11.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk 11 of the pipeline-harness implementation dispatch plan ("cutover", branch dx/harness-cutover, issue #2395).

DISCIPLINE (binding — AGENTS.md and docs/agent_dispatch.org are the law; this is the restatement):
- Where you work: /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-cutover on branch dx/harness-cutover (recreate nothing; if missing, STOP and report). THE CWD TRAP: your shell resets cwd on EVERY command — start every command with `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-cutover && `. Never read or measure code in the main checkout /home/viktoria/src/taskboard and never run a script from there; scratch under /var/tmp.
- Do not stage any Rust-relevant path (.rs, Cargo.toml, Cargo.lock, .cargo/*.toml). The post-rebase verification pair below is the one sanctioned cargo use: it goes through scripts/memory-gate.sh — never bare, never --no-verify.
- The harness's own gates, from harness/: `uv run ruff check .`, `uv run ruff format --check .`, `uv run mypy .`, `uv run pytest .`; and `uv run harness commit lint --range origin/main..HEAD` — a violation is a finding, and from this branch's first commit the commit-msg hook is live: a non-conforming subject is refused. Quote every command you ran with its exit code.
- Long commands (>~5 min or >~600 s silent) run backgrounded with useful work between polls; no sleep-loop pollers; commit all landed work BEFORE any wait. Gate-lock deferral: when the lock is contended and no useful work remains, commit, report "gate deferred: lock held by <holder>", and end the stage. Never cargo mutants; never the coverage trio.
- Commits: `<type>(harness): <short-desc> (#2395)` plus a body; fix every finding by amend/reword — no duplicate-subject fixups; every commit still stands alone.
- Background hygiene: stop only background commands YOU started, by task id or PID — never by command pattern. Never print a token or credential.

1. Read .artifacts/templates/stage-digests/reviewer.md, AGENTS.md §7 and §10, .artifacts/templates/dispatch-plan.md, docs/agent_dispatch.org §2 and §5, the design plan .artifacts/plans/2026-12-29-pipeline-harness-design-plan.md §3, §4, §12, §14, §16, §17 Q5 and Q9, §20, the dispatch plan .artifacts/plans/2026-12-29-pipeline-harness-implementation-dispatch-plan.md §1 and §12 (the Acceptance list is your checklist; the code-quality mandate applies to you), and the stage-1 plan with its decision table and law-edit texts.

EVIDENCE BLOCK — stage 2's hand-off block, pasted by the dispatcher between the markers:
<<<EVIDENCE
(EVIDENCE)
EVIDENCE>>>
Do not re-run a command whose evidence you hold unless you doubt a specific result — then name the doubt and re-run that one thing.

TRIAL TARGET — the docs-only chunk the dispatcher names for the trial run, pasted between the markers (its dispatch-plan path and chunk id):
<<<TRIAL
(TRIAL)
TRIAL>>>

2. Begin by rebasing onto main: `git fetch origin --prune`, rebase the branch onto origin/main (AGENTS §8's rebase dance; drop already-merged duplicates; resolve only real conflicts), then — because sequencer replays skip the pre-commit hook (#1796) — run `cargo fmt --all -- --check` and `scripts/memory-gate.sh cargo clippy --workspace --all-targets -- -D warnings` at the rewritten tip; push `--force-with-lease` only when history was rewritten. Then review the FULL branch diff versus the POST-rebase base (`git diff origin/main...HEAD`).
3. Functional focus — this chunk's specific traps: (a) the decision table has a typed row for every deny spelling and every allow named in the Acceptance list, and the classifier denies only on the INVOKED program — read the segmentation code and try three adversarial command lines by hand (`FOO=1 gh issue list`, `sh -c "git push"`, `echo "do not run gh"`): the first two deny, the third allows; (b) the payload schema's field names trace to file:line in the ZCode source; the by-hand dry run's command and exit code are quoted in a commit body; (c) the workspace config parses as JSON, `hooks.enabled` is `true`, the matcher is exactly `Bash`, the hook type and its fields match (no `command`/`process` mixing), and `git check-ignore -v .zcode/config.json` shows the ignore rule it was force-added past; (d) `.githooks/commit-msg` exists once, is not executable-dependent (it runs through an interpreter or is mode 755 — state which), skips with a notice when uv is absent, and no comment line in any hook STARTS with the word "shellcheck"; CI's pinned ShellCheck spelling is green: `uvx --from 'shellcheck-py==0.11.0.1' shellcheck -x scripts/*.sh tests/scripts/*.sh .githooks/*` (quote `shellcheck --version`); (e) `git diff origin/main...HEAD -- AGENTS.md docs/agent_dispatch.org .artifacts/templates/` shows ONLY the law edits the stage-1 plan lists, each traceable to ruling Q5 or Q9 — any other law-text change is a finding and is reverted; `scripts/stage-digest-check.sh --self-test && scripts/stage-digest-check.sh` exits 0 (quote it); (f) the filing step is search-first with the full label set and makes zero calls on an empty list (read the test); (g) `pr merge`'s guards and every gate are byte-unchanged; (h) the opencode counterpart is either real permission rules on the roster agents or an explicit recorded limitation — not a silent gap.
4. Code-quality mandate: beyond functional review, evaluate (a) code quality: naming, comment discipline (comments state constraints, not narration), idiomatic use of the approved stack, no dead code or speculative generality, test quality per AGENTS §5; (b) the Single Responsibility Principle — for this package the SRP line is the design's module law (§4): cli.py contains no logic and no subprocess, enforce.py is a pure function over the payload, the filing step composes the GitHub layer and re-implements none of it; (c) a single level of abstraction per function body. Findings are fixed on the branch like any other finding.
5. Test review is the core: no test weakened; new tests assert typed outcomes or structure, not text; no sleeps; each new test sits at the lowest layer that can observe its behaviour; no test reaches the network.
6. Ship — your scope ENDS at PR-open plus the started trial: push the branch, open the PR to main with `gh pr create` (body: summary, the gate evidence, the list of law edits with their rulings, `Closes #2395` and no other close keyword), and report the URL. Then start, in the background, the trial run the TRIAL markers name: `uv run harness dispatch run --plan <the named plan> --chunk <id> --compressed --milestone pipeline-harness` from harness/. You do NOT wait for it and you do NOT watch CI: record the trial's run id and end your stage. If the command refuses, record the refusal verbatim — that is a finding about the harness, not a reason to wait. Do NOT tear down the worktree, do NOT close issues, do NOT merge: the dispatcher owns the CI watch, the merge on green, the teardown and the at-merge closures. Never touch main.
7. Backlog duty: the moment you find out-of-scope work, search first (`gh issue list --repo D4id4los/taskboard --search "<keywords>" --state all --limit 20`), then comment on the existing issue or file a `backlog:` one (full label set at filing; existing labels only); report the numbers.

REPORT CONTRACT: your LAST message before you stop IS your report, and it ENDS with exactly one fenced yaml block keyed `harness_stage_report` (design §12) carrying: v: 1, chunk: 11, stage: 3, status, commits, gates, tests_added, goldens_touched (empty), deviations, out_of_scope, blocker.

Report before the block: verdict, findings (functional and mandate), what you fixed, the PR URL, the trial run id or its refusal. Never touch main.
```

## 13. Completion bookkeeping

- **Each chunk archives its own issue**: the PR's `Closes #<issue>`
  is the close (closing is the archive — nothing is deleted, nothing
  is reopened without new information). #2383 through #2392 close
  with chunks 1 through 10, and #2395 with chunk 11.
- **Nothing is annotated-only**: no open issue is left half-addressed
  by this round. The deferred homes stay open and untouched by these
  PRs: #2393 (the status GUI) and #2394 (the bash gate-port wave —
  which is also where #1820 and #2125 are settled). A second
  issue-tracker backend has no issue until a second project adopts
  the harness (design §19).
- **Docs land with the chunk that earns them**, never in a tail
  chunk: the testing-strategy section and the `dx/` category with
  chunk 1; the pointer section in `AGENTS.md` /
  `docs/agent_dispatch.org` and the ruled law retirements with chunk
  9; the `AGENTS.md` §7 re-rule and the `commit-msg` hook with chunk
  11 — each earned where it lands. No ADR: the harness is developer tooling beside the product,
  not an architecture decision of the product; the design plan is its
  record.
- **Deliberately not dispatched here**: the GUI (#2393), the gate
  ports (#2394), extracting the harness to its own project (Q1 —
  after it is complete and tuned), an MCP server (a later issue only
  if the read skill proves insufficient), the zcode runner (inside
  chunk 8 only if spike S1 verifies it on this box; otherwise the
  issue the planner files).
- **What opens next**:
  1. The operator's acceptance of the design plan and the ten
     rulings (design §17) — then chunk 1 dispatches from this
     document alone.
  2. After chunk 8 merges, chunks 9–11 may be the first
     harness-dispatched chunks — chunk 11's trial run is the proof
     that everything still works under enforcement; after chunk 11, a
     short report under
     `.artifacts/reports/` measures the harness-driven chunks from
     `harness usage report` (tokens, retries, gate deferrals per
     stage) — the improvement loop the logging store exists for.
  3. The steady state: `harness plan propose` → the operator's
     ruling on the proposal → a planning agent writes the dispatch
     plan → `harness dispatch run` — the pipeline applied to the
     ordinary backlog.
- **Merge class**: one PR per chunk, the five required checks green,
  `mergeStateStatus CLEAN`, **merged on green by the dispatcher**
  (operator ruling 2026-12-29; `gh pr merge --rebase`, never
  `--admin`, never past a failing or pending check); nothing is
  stacked. The dispatcher owns the CI watch, the merge, the teardown
  and the at-merge closures for every chunk of this plan — by hand
  (`scripts/pr-watch.sh wait`, then `gh pr merge --rebase`) for
  chunks 1–4, through `harness pr` from chunk 5's merge, and through
  `harness dispatch` from chunk 9's merge; chunk 8's own PR is merged
  by an explicit `harness pr merge` after its `--no-merge` run parks
  (design §17, point B).
