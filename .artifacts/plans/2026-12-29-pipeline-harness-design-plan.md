# [Plan] Pipeline Harness — Design Round (the scripted dispatch pipeline)

- **Date**: 2026-12-29
- **Kind**: design round — **no code in this commit**. Produces the
  design the operator reviews before implementation is planned; its
  slicing (§18) is dispatched by
  `.artifacts/plans/2026-12-29-pipeline-harness-implementation-dispatch-plan.md`.
  Nothing a user of the app can see: the harness is developer tooling
  that lives beside the product and never ships with it.
- **Origin**: the operator's 2026-12-28 request (evaluate which parts
  of work selection, dispatch and review a deterministic Python harness
  should take over), the analysis that answered it —
  `.artifacts/reports/2026-12-29-pipeline-harness-automation-analysis-report.md`
  — and the operator's same-session acceptance of its outline
  ("your general outline of a plan sounds good … something I want to
  focus on implementing right now").
- **Target**: a new package `harness/` at the repository root (not a
  Cargo workspace member), its CI steps in the existing `check` job,
  and pointer amendments in `AGENTS.md` / `docs/agent_dispatch.org` /
  `docs/testing_strategy.org` as chunks land. No crate is touched.
- **Branch / worktree**: `docs/pipeline-harness-design-2026-12-29` in
  `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-docs-pipeline-harness-design-2026-12-29`,
  off `origin/main` @ `6f993e7f7`.
- **Goal**: one decision-ready design for a deterministic harness that
  takes over work selection support, worktree and cache preparation,
  the three-stage dispatch loop's mechanics, PR watching and issue
  bookkeeping — leaving to LLM agents only the bounded judgement work
  (plan, implement, review, propose a chunking) and to the operator
  every human gate.
- **Status**: DRAFT FOR REVIEW — implementation is gated on the
  operator's acceptance of this document and on the ten rulings
  requested in §17. The dispatch plan that chunks it is drafted
  alongside (same commit) and is dispatchable the moment this is
  accepted.
- **Does a user see it**: no. **Does any option change what CI or a
  hook rejects**: yes in two places, both raised as rulings — Q9
  (a `commit-msg` hook) and Q10 (ruff in the pre-commit hook).

## 0. Summary

Today the repository's deterministic mechanisms exist — 15,145 lines
under `scripts/`, 8,493 of them Python — but each fires only when an
LLM remembers the spelling, so the law files carry the memory instead
(`AGENTS.md` §7–§10, `docs/agent_dispatch.org` §2–§7). The harness
makes the composition deterministic:

- **One Python package** (`harness/`, a uv project) whose every verb is
  a pure function returning a typed object, rendered three ways: a
  human table, a versioned JSON document, or a direct Python import.
- **It wraps, it does not port.** `memory-gate.sh`,
  `run-quality-gates.sh`, `worktree-doctor.sh`, `pr-watch.sh` and
  `target-dir-for-branch.sh` keep their semantics; the harness calls
  them and never re-implements a lock, a floor or a removal.
- **It waits so no agent has to.** A script that blocks on a
  subprocess has no inactivity cutoff, which is why the dispatcher's
  duties — CI watch, teardown, at-merge closures, stage verification,
  resume-over-redo — move into a state machine.
- **GitHub stays authoritative.** A local SQLite file is a pull cache
  plus the harness's private enrichment (when an upstream was last
  checked, when to look again), never a mirror. State lives outside
  the checkout.
- **LLMs do bounded work only.** Bounded calls (a chunking proposal, a
  failure summary) are plain API calls with local validation and a
  bounded retry. Coding agents run inside the installed harnesses,
  driven headlessly; the agent loop is not re-implemented.
- **Human gates are enforced, never substituted.** Plan acceptance,
  design and UX rulings, milestone assignment and the merge click stay
  with the operator; the harness refuses to proceed without them.

Ten chunks, about 28–41 focused days (the report's §6 estimate). The
first three utility chunks are useful on the day they land, before any
dispatch is automated.

## 1. Context & verified facts (anchored, do not re-derive)

Measured 2026-12-28/29 on `origin/main` @ `6f993e7f7` unless a line
says otherwise. Line numbers are read on that tree.

1. **Path duality.** `/home/viktoria/src/taskboard` resolves
   (`readlink -f`) to
   `/home/viktoria/nextcloud/viktoria/programming/taskboard`. Eleven
   worktrees are registered beside it as
   `…/taskboard-WT-<branch with / replaced by ->`; `git worktree list`
   shows all ten agent lanes as never-pushed local-only branches
   (doctor run, exit 0). The main checkout sits under a `nextcloud/`
   path — a reason to keep mutable state out of it (D4).
2. **Script inventory** (`wc -l scripts/*`): 15,145 lines; Python
   8,493 (`layout_review.py` 4,554; `check-workflows.py` 1,516; …),
   bash 6,652 (`ux-coverage.sh` 1,798; `worktree-doctor.sh` 612;
   `memory-gate.sh` 548; `run-quality-gates.sh` 539;
   `lane-watch.sh` 414; `pr-watch.sh` 366; `target-dir-for-branch.sh`
   198; `commit-clippy-mode.sh` 125). Existing Python scripts are
   single-file, `#!/usr/bin/env python3`, stdlib plus at most
   `yaml`/`numpy`/`PIL` (import scan).
3. **No Python toolchain is configured.** No `pyproject.toml`, ruff,
   mypy or pytest configuration exists anywhere in the repository
   (`ls` over the usual names). Python scripts self-test through
   `--self-test` flags run as CI steps (`.github/workflows/ci.yml:104`,
   `:128`, `:193`); bash scripts have fixture tests under
   `tests/scripts/*-test.sh` (13 files), each its own step in the
   `check` job (ci.yml:197–290), with the rule that every one of them
   runs there (#1675, step comments).
4. **Dev box** (`--version`): Python 3.14.4, uv 0.11.16, ruff 0.15.19,
   pytest 9.0.2, mypy 2.5.0, gh 2.102.0, sqlite3 3.46.1, opencode
   1.18.32. CI runners have pipx but not uv (ci.yml:135 comment).
5. **`opencode run` is a verified headless interface** (`opencode run
   --help`, v1.18.32): positional message; `--agent`, `--model
   provider/model`, `--variant`, `--format json`, `--session <id>`,
   `--continue`, `--fork`, `--title`, `--file`, `--dir`, `--auto`.
6. **zcode's headless invocation is NOT verified.** Its PATH binary is
   the AppImage launcher (`/tmp/.mount_ZCode-*/zcode`); `--version`
   from a sandboxed shell aborts on the `chrome-sandbox` SUID check.
   The desktop app's session tools (`CompatListSessions`,
   `CompatReadSession`) exist but are not a CLI contract. → spike S1
   (§13).
7. **`scripts/pr-watch.sh`** is ~70 % of the PR manager: `status`,
   `wait`, `rebase`; exit contract 0 ok / 1 fail / 2 pending / 3
   behind-or-dirty / 4 usage / 5 rebase-conflict (`:46`); `status
   --json` builds a document with pr, state, mergeStateStatus and
   per-check rows with failed-log excerpts (`:179-193`, flag `:223`);
   repository pinned; env seams `GH`, `GIT` (`:48-49`).
8. **`scripts/memory-gate.sh`**: hold mode, `--preflight`, `--status`
   (`:76-79`, `:105-106`, branches `:185`, `:382`); floors and waits
   `MEMORY_GATE_MIN_AVAIL_MIB` (8192) and `MEMORY_GATE_TIMEOUT` (3600 s)
   (`docs/agent_dispatch.org` §2). **`scripts/run-quality-gates.sh`**:
   bare = the full §10 block, `<cmd>` = under the same lock,
   `--status` (`:19-24`). The two locks are distinct by design; #1820
   holds the overlap question.
9. **`scripts/worktree-doctor.sh`** is the only sanctioned bulk-removal
   tool. Env knobs `WORKTREE_DOCTOR_ROOT` (`:8`),
   `_TARGET_ROOT` (`:27`), `_MIN_AVAIL_MIB` (`:45`), `_TMPFS_MAX_USED_PCT`
   (`:58`), `_GRACE_HOURS` (`:79`), `_MIN_FREE_G` (`:107`),
   `_TARGET_MAX_TOTAL_G` (`:119`), `_TARGET_MIN_FREE_G` (`:123`). It
   sweeps merged worktrees and evicts landed target dirs itself, exits
   nonzero only on a floor, and has NO dry-run switch (grep). Its
   stale-copy guard turns the sweep report-only when the running copy
   is not byte-identical to `origin/main`'s (`:182-194`, `:290-292`),
   so the harness must run a **current** copy (`git show
   origin/main:scripts/worktree-doctor.sh` to a temp path) with
   `WORKTREE_DOCTOR_ROOT` anchored at the main checkout (#2286).
10. **`scripts/target-dir-for-branch.sh`**: `--slug <b>`, `--print-only`,
    `--auto` (`:24-33`); base `TASKBOARD_TARGET_ROOT`, default
    `/var/tmp/taskboard-target`; records the verbatim branch in
    `<dir>/.taskboard-branch` (`:5-16`).
11. **Pre-commit hook** (`.githooks/pre-commit`, 130 lines): fmt
    (`:12`), Slint token lint (`:15`), mockup tokens (`:26`), stage
    digest (`:37`), pinned shellcheck, then the clippy mode from
    `scripts/commit-clippy-mode.sh` (`:111-124`): `gated` when a staged
    path matches `\.rs$|Cargo\.(toml|lock)$|\.cargo/*.toml`
    (`commit-clippy-mode.sh:72`), else `preflight` on a warm lane, else
    `skip` on a lane whose target dir never built (`:117`, `:124`;
    warmth markers `:96-110`). **A Python-only commit therefore never
    triggers clippy.**
12. **Commit grammar** (`docs/coding_guidelines.org` §7):
    `<type>(<module/workspace-scope>): <short-desc>` plus a body;
    types feat, fix, refactor, test, docs, ci, chore. Real subjects
    start with upper or lower case (`git log`: "fix(ui): Tab walks
    into …"), so no case rule is enforceable.
13. **`scripts/check-workflows.py`** (1,516 lines) lints every
    workflow: known keys only, each step exactly one of `uses`/`run`,
    and no ` #` inside any name-like value (`:25-35`) — a step named
    "Harness tests (#N)" fails it.
14. **`scripts/lane-watch.sh`** is the house idiom for a harness-grade
    component: typed verdict rows, exit 0 green / 1 red / 2
    could-not-check, `--self-test` over fixtures, seams `LANE_WATCH_NOW`
    and `GH` (header, `:1-60`).
15. **ZCode workspace configuration** (the `zcode-configuration-guide`
    skill): skills in `<repo>/.zcode/skills/` or `<repo>/.agents/skills/`;
    MCP servers in `<repo>/.zcode/config.json → mcp.servers`
    (auto-connected); hooks in `<repo>/.zcode/config.json → hooks`
    with `hooks.enabled: true`, events including `PreToolUse`.
    `.gitignore` ignores `.zcode/` (the four `tb-*.md` agent
    definitions were force-added) but not `.agents/`.
16. **Stage agents** `.zcode/agents/tb-{plan-high,plan-low,implement-high,review-high}.md`
    are tracked, pointer-sized, and name their model; each reads its
    digest under `.artifacts/templates/stage-digests/` first.
17. **The dispatcher's duties are already specified**:
    `docs/agent_dispatch.org` — inactivity cutoff (`:16`), dispatcher
    owns CI watch and teardown (`:41`), flock deferral (`:73`),
    stage-exit verification (§3, `:192`), resume over redo (§4,
    `:217`), pre-warm before stage 2 (§6, `:292`), chunk sizing and
    compression (§7, `:326`).
18. **Issue tracker**: 172 open issues; 41 labels, among them the
    uniform-categorisation set (`backlog`, `p1`–`p3`,
    `effort:low|medium|high`, `scope:new|existing`, `needs-design`,
    `blocked-upstream`, `under-watch`, `watchlist`, `flaky-test`).
    Milestones: `v0.2` (4 open), `nextcloud-files-sync` (0 open).
    No open or closed issue covers a dispatcher, a work-selection
    script or a harness package.
19. **Neighbours**: #1820 (two gate locks overlap), #2125 (no
    per-worktree in-place flock), #1052 (scheme-D revisit when sccache
    normalises its key), #1966 (flaky `pr-watch-test.sh` case 1),
    #2372 (plans cite pre-rebase SHAs — link paths, not commits),
    #2207 (CI python deps provisioned ad hoc per step).
20. **GitHub issues have no custom fields**; they exist only on
    Projects v2 (GraphQL). Whether `gh issue view --json` exposes the
    native blocked-by relation is unverified → the design carries a
    comment-marker fallback (§8).

## 2. Problem statement

1. **Dispatch is an LLM performing bookkeeping.** The dispatcher session
   hand-assembles prompts, waits on CI (7–16 silent minutes,
   `docs/agent_dispatch.org` §2), verifies landed state by running git
   commands, and tears down — each step a place to stall at the
   inactivity cutoff, and none of it judgement.
2. **Waiting is the dominant failure mode, and it is self-inflicted.**
   Every rule in §1–§2 of the dispatch law exists because the waiter
   is an agent with a kill timer.
3. **Laws substitute for mechanisms.** "Run a current copy of the
   doctor", "pre-warm before stage 2", "at most three, three minutes
   apart" are prose an agent must carry; each has an incident behind
   it (`.artifacts/reports/2026-12-21-agent-law-incident-narratives-report.md`).
4. **Work selection has no memory.** Upstream-blocked issues are
   re-noticed when someone reads them; there is no "look again on
   date X" surface.
5. **Nothing is measured.** Token usage, retry rates and gate-deferral
   rates per chunk and stage are unknown, so model-roster decisions
   rest on feel.
6. **`gh` is called directly by agents.** Label sets drift from the
   uniform-categorisation ruling; duplicate issues are prevented by
   discipline, not by a check.

## 3. Principles (binding on every chunk)

- **P1 — Who decides when, owns the verb.** If an agent must decide
  whether and when something runs, it is a read-only tool exposed to
  agents. If the harness must decide, agents never see it. Every verb
  in §5 names its actor.
- **P2 — Wrap before port.** v1 calls the existing bash gates; no lock,
  floor, eviction or removal is re-implemented. A later wave ports one
  gate per PR behind the same verbs with parity against the existing
  fixture tests (§19).
- **P3 — Scripts wait; agents never do.** The harness may block, poll
  and sleep. It never asks an agent to wait for anything.
- **P4 — Every verb is tri-mode and typed.** A verb is a pure function
  over injected runners and a clock, returning a frozen dataclass or a
  typed error. The CLI parses arguments and renders; it contains no
  logic.
- **P5 — Log before act.** Every outward effect (a GitHub write, a
  removal, a push, an agent spawn, a gate run) is written to the log
  store with its full payload before it happens and its outcome after.
- **P6 — GitHub is authoritative; the store is a cache plus private
  enrichment.** Every cached read shows its `fetched_at`; every
  acting verb refreshes its target first.
- **P7 — Human gates are enforced, never substituted.** The harness
  checks that an acceptance exists and refuses otherwise; it never
  supplies one.
- **P8 — Mechanisms retire laws.** Each landed chunk names the law
  text it makes redundant (§20); retiring the text is part of that
  chunk's bookkeeping, with the operator's ruling where the law is
  binding prose.
- **P9 — Typing over text.** Errors are typed variants, never string
  matching; tests assert typed outcomes and structure, never message
  text (`AGENTS.md` §5 applied to Python).

## 4. Package layout & toolchain

**D1 — Location.** `harness/` at the repository root, a standalone uv
project. It is not added to `[workspace.members]`; no `Cargo.toml`
changes. Rejected: a separate repository — the harness wraps this
repository's scripts version-locked to the same commit and encodes its
dispatch law, and no second project exists yet. The project-specific
facts (paths, repository slug, label schema, floors, caps, roster) sit
in exactly one module (`config.py`) and one data table
(`gh/labels.py`), which is the whole extraction seam.

**D2 — Toolchain.** `uv` project, `requires-python = ">=3.12"`;
`uv.lock` committed. Quality gates, all pinned as dev dependencies and
run from `harness/`: `ruff check`, `ruff format --check`, `mypy`
(strict), `pytest`. **Runtime dependencies: none** through §11. §12
adds the OpenAI-compatible client library (Q3). `hypothesis` is a dev
dependency for the pure-logic property tests (§15). §12 adds the
package's two runtime dependencies: the
OpenAI-compatible client library (Q3) and PyYAML (the stage hand-off
block is YAML; the repository's workflow lint already depends on
PyYAML). The repository's
existing Python scripts are untouched by this toolchain (their own
`--self-test` regime stays).

**D3 — Output and exit codes.** Every JSON document is an object
carrying `"schema": "harness/<noun>/<verb>"` and `"v": 1`; consumers
match on the schema string. Human output goes to stdout, diagnostics to
stderr; colour only when stdout is a TTY and `NO_COLOR` is unset;
`--ascii` replaces symbols. Exit-code contract for every verb (the
`lane-watch.sh` law — never conflate "red" with "could not check"):

| Code | Meaning |
|---|---|
| 0 | the verb's checked condition holds / the action succeeded |
| 1 | a checked condition is unmet (red) |
| 2 | pending or timed out (neither green nor red) |
| 3 | refused: a precondition or guard did not hold; nothing was changed |
| 4 | usage error |
| 5 | tooling or transport failure — could not check |

```
harness/
├── pyproject.toml  uv.lock  README.md  .gitignore
├── src/harness/
│   ├── cli.py            argparse entry: `harness <noun> <verb>`; global --json/--ascii/--no-color
│   ├── config.py         paths, repository slug, floors, caps, roster (the project seam)
│   ├── clock.py          Clock protocol; SystemClock, FrozenClock
│   ├── errors.py         Refused(reason) · Usage · Tooling(cause); the exit-code mapping
│   ├── runner.py         SubprocessRunner protocol (argv lists, never shell strings); real + fake
│   ├── output.py         tri-mode rendering; redaction helpers
│   ├── logstore.py       §6
│   ├── gh/               client.py labels.py issues.py pulls.py        §7
│   ├── issues/           store.py sync.py rank.py due.py outbox.py      §8
│   ├── worktrees/        collect.py status.py lifecycle.py leases.py doctor.py  §9
│   ├── cache/            status.py target_dir.py                        §9
│   ├── gates/            memory_gate.py quality.py status.py            thin wrappers (§9, §13)
│   ├── pr/               watch.py open.py bundle.py merge_watch.py      §10
│   ├── commitlint/       lint.py range.py                                §11
│   ├── llm/              providers.py client.py structured.py            §12
│   ├── planning/         proposal.py propose.py                          §12
│   ├── prompts/          dispatch_plan.py discipline.py assemble.py     §12
│   ├── dispatch/         report_block.py ledger.py admission.py agents.py verify.py orchestrator.py  §13
│   ├── status.py         the aggregate view                              §18 chunk 9
│   └── templates/        gh/*.md  pr/*.md  prompts/*.md   (plain files; a drift test pins citations)
└── tests/                pytest; mirrors src/; fixtures/ (fake gh, fake git, canned JSON)
```

**Module law.** One level of abstraction per function body; a module
either orchestrates named operations or works in primitive data, never
both (the code-quality mandate of the dispatch-plan template, applied
to Python). `cli.py` never imports a subprocess; `runner.py` never
knows what git is.

## 5. The CLI surface (the contract every chunk implements a slice of)

Actor: **agent** = read-only, safe to expose in a stage prompt;
**harness** = the orchestrator calls it, agents never do;
**operator** = a human runs it by hand.

| Verb | Does | Writes to | Actor |
|---|---|---|---|
| `harness log show --run <id>` · `tail` | read the event log | — | agent |
| `harness issue sync [--since <date>]` | refresh the cache | local store | harness, operator |
| `harness issue search <q>` · `show <n>` | read issues (cache-aware, `fetched_at` shown) | — | agent |
| `harness issue labels check [--all]` | validate label sets | — | agent |
| `harness issue rank [--top N]` | deterministic actionable ranking | — | agent |
| `harness issue due [--now <iso>]` | issues whose next look is due | — | agent |
| `harness issue snooze <n> --until <date\|+Nd> --reason <t>` | set next look | local enrichment | operator |
| `harness issue look <n> [--found <note>] [--until <t>]` | record an upstream check | local enrichment | operator, harness |
| `harness issue create · close · reopen · comment · edit · label-add · label-remove · label-set · link` | the scripted `gh` surface | GitHub | harness; agents during the transition (Q5) |
| `harness issue outbox list · retry` | replay queued writes | GitHub | harness, operator |
| `harness wt status [--watch]` | the worktree table | — | agent |
| `harness wt create --branch <b>` | doctor check → worktree → lease | git, local | harness |
| `harness wt prewarm --branch <b>` | gated `nextest --no-run` into the branch target dir | disk | harness |
| `harness wt teardown --path <p> [--pr <n>]` | guarded removal, anchored at the main checkout | git | harness, operator |
| `harness wt prune [--apply]` | runs a current doctor copy; prints before/after | git, disk | operator |
| `harness cache status` · `prune [--apply]` | target-dir table · doctor eviction | disk | agent (status) · operator (prune) |
| `harness gates status` | both gates' `--status`, one screen | — | agent |
| `harness pr open · status · wait · rebase · bundle · watch-merge` | §10 | GitHub | harness (status: agent) |
| `harness commit lint [--range r] [--message-file f]` | §11 | — | agent |
| `harness commit make --message-file f -- <paths…>` | lint → add paths → commit (hooks on) | git | operator, harness |
| `harness plan propose [--top N] --out <path>` | ranked dossier → LLM → validated proposal | a file under `.artifacts/plans/` | operator |
| `harness prompt build --plan <p> --chunk <n> --stage <s> […]` | the complete stage prompt on stdout | — (log with `--log`) | harness, operator |
| `harness dispatch run · status · resume · finish · abort` | §13 | everything below it | operator |
| `harness status` | the one-screen project state | — | operator, agent |
| `harness usage report [--since <t>]` | tokens and retries per chunk, stage, model | — | operator |

## 6. Logging store (D4)

- **Home.** `${HARNESS_HOME:-${XDG_STATE_HOME:-$HOME/.local/state}/taskboard-harness}`.
  Outside the checkout and outside the synced tree (fact 1); it
  survives worktree teardown and a re-clone.
- **Layout.** `logs/events-YYYY-MM-DD.jsonl` (append-only, one JSON
  object per line); `runs/<run_id>/prompts/`, `transcripts/`,
  `bundles/`, `reports/` (large payloads as files); `issues.db`,
  `ledger.db`; `leases/`.
- **Event envelope.** `ts` (UTC ISO-8601 from the injected clock),
  `v`, `event_id`, `run_id?`, `chunk_id?`, `stage?`, `kind`, `actor`
  (`harness` or `agent:<kind>`), `data`. Kinds are an enum in
  `logstore.py`: `gh.read`, `gh.write`, `llm.call`, `agent.spawn`,
  `agent.exit`, `gate.run`, `state.transition`, `refusal`, `note`.
  A payload over 4 KiB is written to a file; the event carries
  `path`, `bytes`, `sha256`.
- **Writers.** `O_APPEND` writes of whole lines; a per-file `flock`
  for cross-process safety (the house idiom). Readers never lock.
- **Secrets.** A redactor runs before anything is written (token
  prefixes, `Bearer …`, `ghp_…`, `github_pat_…`, `sk-…`); a unit test
  pins it. Credential stores (`~/.zcode`, `~/.config/gh`) are never
  read by the harness.
- **Readers.** `harness log show --run <id> [--kind k]`, `harness log
  tail`. No retention policy in v1.

## 7. GitHub layer (D6)

- **Transport.** The `gh` CLI through the runner (it already carries
  auth and paging; the bash fixtures already fake it through `GH`).
  `GhClient.call(argv: list[str], *, write: bool)`.
- **Repository pinning by construction.** Write verbs take no
  repository argument: the client appends `--repo D4id4los/taskboard`
  (or the REST path `/repos/D4id4los/taskboard/…`) itself. Read verbs
  accept `--repo` with the pinned default. `AGENTS.md` §8's "no
  actions on other repositories" becomes a type-level fact.
- **Retry policy.** Transport errors and 5xx: bounded exponential
  backoff (base 2 s, five attempts). `X-RateLimit-Remaining: 0` → the
  typed `RateLimited(reset_at)`, no retry. Other 4xx: no retry, typed
  error. Every attempt is a `gh.read`/`gh.write` event.
- **Idempotency.** Each write computes a key `uuid5(verb, number,
  canonical payload)`. Comments and bodies embed an HTML comment
  `<!-- harness:<key> -->`; before a write or a replay the client
  looks for the marker and skips if present. Label sets are absolute
  (set semantics), so they replay naturally.
- **Label schema** (`gh/labels.py`, one table): kinds `queue
  {backlog}`, `category {architecture, refactoring, testing,
  performance, ui, dx, ci, security, documentation, bug, enhancement,
  accessibility, storage, sync, reliability, observability, scaling,
  design, chore}`, `priority {p1, p2, p3}`, `effort {effort:low,
  effort:medium, effort:high}`, `scope {scope:existing, scope:new}`;
  optional `needs-design`, `under-watch`, `watchlist`; the single
  exception set `{flaky-test, watchlist, testing}`. The validator
  returns typed violations — `MissingKind(kind)`, `MultipleOfKind(kind,
  labels)`, `UnknownLabel(label)`, `FlakyLabelSet(labels)`,
  `ForbiddenCombination(labels)` — and runs **before** every create
  and label write; a violation is exit 3 with the list. **Drift
  gate:** a unit test parses the markdown table in `AGENTS.md` §7 and
  fails when the two disagree (the `stage-digest-check.sh` move).
- **Write verbs.** `issue_create` always runs a title-similarity
  search over open issues and refuses with `PossibleDuplicate(
  candidates)` unless `--confirm-not-duplicate` — "search first" as a
  mechanism. `issue_close(n, evidence)` posts the evidence comment
  first. `issue_reopen(n)` requires `--new-information <text>`.
  `issue_link(a, b, kind)` with `kind ∈ {related, blocked-by, blocks}`
  posts one structured comment line on `a` (`Blocked by: #b`) that the
  store parses back (fact 20's fallback).
- **Templates.** `templates/gh/`: issue body (Summary / Proposed
  change / Origin), evidence comment, at-merge closure comment. Bodies
  are files, never inline shell strings.

## 8. Issue store: cache, enrichment, ranking, due looks (D5, D7, D8)

**Schema v1** (SQLite, `journal_mode=WAL`, `busy_timeout=5000`,
migrations versioned in `store.py`):

```
issue(number PK, title, body, state, labels_json, milestone, created_at,
      updated_at, closed_at, fetched_at)
enrichment(number PK, next_look_at, upstream_last_checked_at, upstream_note,
           triage_state, updated_at)
issue_link(number, other, kind)            -- parsed from the comment markers
chunk_link(run_id, chunk_id, number)       -- written by the orchestrator (§13)
outbox(id PK, idempotency_key UNIQUE, verb, payload_json, state, attempts,
       created_at, sent_at, last_error)
sync_cursor(key PK, value)
```

- **Sync.** No cursor → one full dump (`gh issue list --state all
  --limit 5000 --json …`). Then incremental: `--search "updated:>=<cursor>"`,
  cursor = the max `updatedAt` of the previous batch, re-fetching the
  boundary second (idempotent upserts). A `sync_cursor` records it.
- **Cache-aware reads.** `issue show/search/rank/due` read the store
  and carry `fetched_at`; `--refresh` forces a sync first. Every
  acting verb (close, label, …) refreshes its target rows before it
  builds the request (P6).
- **Ranking** (`rank.py`, pure, a total order pinned by property
  tests). Tiers in order: `actionable`, `needs_ruling` (has
  `needs-design`), `blocked_upstream`, `watch` (`under-watch` or
  `watchlist`), `needs_triage` (incomplete label set), `snoozed`
  (`next_look_at` in the future, relative to the injected clock).
  Actionable = open ∧ has `backlog` ∧ none of `needs-design`,
  `under-watch`, `watchlist`, `flaky-test`, `blocked-upstream` ∧ a
  complete label set ∧ not snoozed. Within a tier the key is
  `(milestone_rank, priority, effort, created_at, number)`: issues
  with a milestone sort first (milestones ordered by the configured
  list), then p1 < p2 < p3, then low < medium < high effort, then
  oldest first.
- **Due looks.** `snooze` sets `next_look_at`. `look <n>` stamps
  `upstream_last_checked_at = now` and, without `--until`, sets
  `next_look_at = now + 30 d` (config). `due` = open ∧
  `next_look_at <= now`, with `now` always the injected clock
  (`--now` on the CLI for tests and reports). A `blocked-upstream`
  issue gets its first `next_look_at` when it is first snoozed or
  looked at; the rank command lists unsnoozed `blocked-upstream`
  issues as due as well, so nothing waits for a first manual step.
- **Outbox.** A write that fails on transport after its retries is
  queued (`state=pending`) and the verb exits 3 with the outbox id;
  `outbox retry` replays pending entries through the same idempotent
  client. This is the whole of v1's offline story: appends replay;
  no read-modify-write is ever merged (the report's §3).

## 9. Worktrees & build cache (D9)

**Facts collected per worktree** (`collect.py`, read-only, all git
through the runner): path, branch, HEAD, dirty (tracked changes),
untracked count, locked; `unique_commits` (`git rev-list --count
origin/main..HEAD`), `contained` (`git merge-base --is-ancestor HEAD
origin/main`), cherry-equivalence (`git cherry origin/main HEAD`);
upstream SHA, ahead/behind, hence `pushed = upstream_sha == HEAD`;
the PR for the head branch (number, state, mergeStateStatus, checks
roll-up) through the GitHub layer; the lease (below); whether any
process has its cwd under the path (`/proc/*/cwd` scan; cheap at ≤ 20
worktrees); the branch target dir from `target-dir-for-branch.sh
--slug` (`--print-only`, no writes) with total bytes, a top-level
break-down (`debug/deps`, `debug/build`, `debug/incremental`,
`debug/.fingerprint`, `tmp`), the warmth markers
`commit-clippy-mode.sh:96-110` reads, and the mtime.

**Classification** (`status.py`, pure; first match wins):
`leased` (live lease) → `dirty` → `unpushed` (unique commits on no
remote) → `pr_open` → `pr_merged` (the teardown candidate) →
`pr_closed` (kept — the operator's call) → `stale` (contained or
zero-unique, clean, older than the doctor's grace window) → `foreign`
(path outside the worktree parent or not flat-named). The table shows
the class, the facts it rests on, and the target-dir size and warmth;
`--json` returns the rows.

**Leases** (`leases.py`). One file per worktree under
`<home>/leases/<slug>.json`: `run_id, stage, pid, boot_id,
startticks, heartbeat_at`. Live = pid alive ∧ same `boot_id` ∧ same
`startticks` — the memory gate's ticket discipline (#2210). Leases
are advisory to status and binding to teardown; nothing ever steals or
kills a live holder (the #1110 law).

**Lifecycle** — the only code in the package that removes a worktree,
and it never removes in bulk:

- `create --branch <b>`: `doctor.check()` (§ below; nonzero →
  `Refused(doctor)`), `git fetch origin --prune`, refuse when the
  branch exists locally or on the remote unless `--resume`, then
  `git worktree add -b <b> <parent>/taskboard-WT-<flat> origin/main`
  (the explicit start point, #1185), write a lease, return
  `WorktreeCreated(path, branch, head, target_dir)`.
- `prewarm --branch <b>`:
  `CARGO_TARGET_DIR=<dir> scripts/memory-gate.sh cargo nextest run
  --workspace --no-run` — the dispatch law's §6 spelling, held under
  the gate lock; records the warm mark in the ledger. Outcomes:
  `Warmed(seconds)`, `AlreadyWarm`, `GateTimeout`, `BuildFailed(log)`.
- `teardown --path <p> [--pr <n>]`: guards, each evaluated twice —
  once on entry and once immediately before the removal (the doctor's
  own discipline): the path is under the worktree parent and flat-named;
  the branch is not `main`; no live lease; the tree is clean (tracked
  and untracked) unless `--force --reason <text>`; nothing unpushed
  (`contained` or `upstream_sha == HEAD`). Then `git -C <main checkout>
  worktree remove --force <absolute path>` and a `git worktree list`
  confirmation that exactly that path is gone (`AGENTS.md` §8). The
  branch ref is left alone by default; `--delete-branch` removes it
  only when contained. Logged with every guard's value.
- `prune [--apply]`: runs a **current** doctor copy (the only
  sanctioned bulk tool) and prints the status table before and after.
  Without `--apply` it only prints the table with the doctor's
  would-remove rows marked.

**The doctor seam** (`doctor.py`): `git -C <main> show
origin/main:scripts/worktree-doctor.sh` → a temp file under
`/var/tmp` (never `/tmp`); run with `WORKTREE_DOCTOR_ROOT=<main
checkout>`; return `DoctorRun(exit_code, output_path)`; exit ≠ 0 →
`Refused(DoctorFloor(output))`. The doctor has no dry-run switch
(fact 9), so the harness never runs it for information alone — only as
the precondition of `create` and as the actor of `prune --apply`.

**Cache** (`cache/`): `cache status` is the target-dir table — dir,
branch (`.taskboard-branch`), bytes, warm, used by which worktree, and
the doctor's own class (`landed` = evictable, `active`, `never
proven`). `cache prune --apply` runs the doctor, which already evicts
landed dirs oldest-first under both budgets (#1654); the harness adds
no eviction code. Cross-branch cache sharing stays with #1052.

## 10. PR management (D10)

All of it wraps `scripts/pr-watch.sh` or `gh`; nothing re-derives a
check state.

- `status <pr>`: runs `pr-watch.sh status <pr> --json`, parses the
  document into `PrStatus(state, merge_state, checks: [Check(name,
  status, conclusion, url, excerpt)])`, and maps the script's exit
  contract onto §4's (0/1/2/3 as is; 4 → 4; 5 → 5).
- `wait <pr> [--timeout 90m] [--interval 30s]`: `pr-watch.sh wait` as
  a child the harness simply waits for (P3). Outcomes: `Green`,
  `Failing(checks)`, `BehindOrDirty`, `PendingTimeout`, `PrClosed`.
- `rebase <pr> <worktree> [--branch <b>]`: `pr-watch.sh rebase`; exit
  5 → `RebaseConflict`.
- `open --worktree <w> --title <t> --body-file <f> [--draft]`: `git
  push -u origin <branch>`, then `gh pr create --repo
  D4id4los/taskboard --base main --head <branch> …`. If a PR already
  exists for the head it is returned, not duplicated. The body
  template (`templates/pr/body.md`) carries Summary, `Closes #N`
  lines, the stage-2 evidence block, and the "no UX surface delta"
  line.
- `bundle <pr>` — the one-call failure dossier: `FailureBundle(pr,
  state, merge_state, failed: [Check + excerpt + full-log path],
  behind, base_sha, head_sha, diffstat, commits)`. Full failed logs
  come from `gh run view <run> --log-failed`: the last 400 lines of
  each go into `bundles/bundle-<n>.md`, the complete logs beside it.
- `watch-merge <pr> [--interval 60s] [--timeout <duration>]`: polls
  until `MERGED` or `CLOSED`; returns `MergeOutcome(merged,
  merge_commit_sha)`. It never merges.

## 11. Commit lint (D11)

`commitlint/lint.py` is pure: `lint_commit_message(text) ->
list[CommitViolation]` and `lint_commit_diff(tree) ->
list[CommitViolation]`.

- **Subject rules** are data-driven, not invented: the chunk's planner
  first measures `git log --format=%s origin/main` and admits a rule
  only when ≥ 99 % of landed subjects conform. The candidates:
  `BadType` (type outside the seven), `MissingScope`, `EmptyScope`,
  `MissingSeparator`, `WipSubject`. Length over 72 characters is a
  warning, not a violation (real subjects exceed it). No case rule
  (fact 12). Duplicate subjects inside a range: `DuplicateSubject`.
- **Body rule**: `MissingBody` (`AGENTS.md` §8: "plus a body").
- **Diff rules**: a new `.rs` file carries its crate's SPDX header —
  `AGPL-3.0-only` for `taskboard-app` and `taskboard-ui-slint`,
  `MIT OR Apache-2.0` for every other crate (`AGENTS.md` §6) — else
  `MissingSpdx(crate, tier)`; a new library-crate root without
  `#![forbid(unsafe_code)]` is a warning.
- **Three callers.** `harness commit lint --message-file <f>` (a
  message before commit); `harness commit lint --range origin/main..HEAD`
  (a whole branch — the stage-3 and `dispatch verify` spelling; the
  one that matters because sequencer replays skip hooks, #1796);
  `harness commit make --message-file <f> -- <paths…>` — lint, `git
  add -- <paths>` (never `-A` without `--all`), `git commit -F <f>`
  with hooks on.
- **The `commit-msg` hook** (`.githooks/commit-msg`, a thin shim that
  calls the lint through uv and skips with a notice when uv is
  absent — the pinned-shellcheck block's posture) is built in the
  chunk but **enabled only on ruling Q9**.

## 12. LLM layer, proposals, prompt assembly, the hand-off block (D12–D14)

**Providers and client** (`llm/`). Providers are declared in
`<home>/config.toml` (never committed): `[providers.zai] base_url =
…, api_key_env = "ZAI_API_KEY"`, `[providers.lmstudio] base_url =
"http://127.0.0.1:1234/v1"`. Keys come from the environment only.
`ChatClient.complete(messages, *, model, json_mode: bool) ->
Completion(text, usage: TokenUsage | None, finish_reason)` with
bounded backoff on 429/5xx/transport; every call is an `llm.call`
event with prompt and output files and the usage.

**Structured calls** (`llm/structured.py`): `ask_typed(prompt, type,
validator, attempts=2) -> T | Rejected(violations, attempts)`.
Extract the JSON (a fenced block or the first balanced object),
construct the dataclass with typed errors, run the validator; on
violations and attempts left, retry with the violations rendered as
feedback. Bounded, logged, never unbounded (a model that cannot meet
a schema must escalate, not spin).

**Capability probe** (the chunk's first task; spike S3). For every
configured provider × model, record in a report under
`.artifacts/reports/`: plain completion; `response_format
json_object`; `response_format` json_schema; tool-call-forced JSON;
whether usage fields are returned; latency. The structured layer uses
the highest verified rung and always validates locally. Without a
credential the probe returns the typed `NoCredential` and the chunk
reports an operator action — it never reads a credential store.

**The proposal loop** (`planning/`). `ProposedChunk(id, title, kind,
issues, depends_on, effort, risks, acceptance, ux_journey)` and
`ChunkProposal(chunks, notes)`; the validator returns
`UnknownIssue`, `IssueReuse`, `EmptyChunk`, `ChunkTooLarge`,
`UnknownDependency`, `DependencyCycle`, `RuledOutIssue` (a
`needs-design` or blocked issue was proposed), `MissingUxJourney`
(user-visible work with no accepted journey plan cited), `OrderNotTopological`.
`harness plan propose` builds the dossier from the ranked actionable
issues plus the due looks (number, title, labels, body, enrichment),
runs `ask_typed`, and writes `<out>.json` and `<out>.md` — a table and
numbered ruling questions. The proposal is an input to the operator
and then to a planning agent; **it is not a dispatch plan** and never
dispatches anything (`AGENTS.md` §7: a dispatch plan is written after
acceptance).

**Prompt assembly** (`prompts/`). `dispatch_plan.py` parses a house
dispatch plan — chunk headings `## <K>. Chunk <N> — <name>
(\`<branch>\`)`, the `**Prompt <N>.<M> (<role>)**` fenced blocks, the
`Covers`/`Acceptance` lists — into a typed document; its test
fixtures are the template and this repository's own dispatch plan
(a drift gate in both directions). `assemble.py`:
`build_prompt(plan, chunk, stage, *, evidence, landed, bundle) ->
Prompt(text, parts)` = the discipline preamble (generated from
`templates/prompts/discipline.md`, the single source — never
hand-copied) + the chunk's verbatim prompt + the dynamic sections
(EVIDENCE BLOCK from the stage-2 hand-off, LANDED STATE for a resume,
FAILURE BUNDLE for a fixup). `--log` writes the assembled prompt to
the store, so even an interactive dispatcher that pastes it into an
Agent tool leaves a record. A unit test asserts every section number
the discipline template cites exists in `docs/agent_dispatch.org` (the
`stage-digest-check.sh` move, again).

**The stage hand-off block** (`dispatch/report_block.py`) — the
contract that makes "check the agent's output automatically" possible.
A stage agent's **last** message ends with one fenced `yaml` block:

```yaml
harness_stage_report:
  v: 1
  chunk: 4
  stage: 2
  status: done          # done | blocked | deferred
  commits: ["<sha>", "…"]
  gates: [{cmd: "<verbatim>", exit: 0, passed: 12, failed: 0}]
  tests_added: ["tests/worktrees/test_status.py::test_leased_wins"]
  goldens_touched: []
  deviations: ["<what and why>"]
  out_of_scope: [{title: "…", body: "…"}]
  blocker: null         # set when status is blocked or deferred
```

`parse_stage_report(text) -> StageReport | ReportBlockError(variant)`.
A missing or malformed block is a typed verification finding
(`ReportMissing`, `ReportMalformed`), never a crash. `out_of_scope`
entries are filed by the harness through the GitHub layer — the
standing authorization of `AGENTS.md` §7 kept intact even for an
agent that can no longer reach `gh` (Q5).

## 13. Dispatch orchestrator (D15)

**Ledger** (`ledger.db`): `run(run_id PK, plan_path, plan_sha256,
chunk_id, branch, worktree, target_dir, pr, state, attempts,
created_at, updated_at)`; `stage_run(id PK, run_id, stage, attempt,
agent_kind, model, session_id, pid, started_at, ended_at, exit_code,
usage_json, transcript_path, report_path)`; `event` (mirrored into the
JSONL log). **States:** `admitted → prepared → stage1_running →
stage1_verified → stage2_running → stage2_verified → stage3_running →
pr_open → watching → fixup_running → ready_for_merge → merged →
finishing → done`, plus the terminal `failed(reason)` and `aborted`.
`ready_for_merge` is a **human gate**: the run parks there and prints
the PR URL; nothing in the harness ever merges.

**Admission** (`admission.py`): `check() -> AdmissionReport(refusals)`.
Doctor (current copy) exit 0; `MemAvailable` ≥ the gate's floor; live
stage sessions in the ledger plus the dispatcher's own gate runs < the
cap (3 — the §2 resource law, unchanged); the last live start ≥ 180 s
ago. A floor or stagger refusal makes the orchestrator **wait** (P3);
a doctor refusal fails the run before anything is created.

**Agents** (`agents.py`). `AgentRunner.spawn(prompt, worktree, *,
kind, model, attempt) -> AgentHandle`, `AgentHandle.wait() ->
AgentExit(exit_code, final_text, session_id, usage, transcript_path)`,
`AgentRunner.resume(session_id, message) -> AgentHandle`.
`OpencodeRunner` uses the verified flags: `opencode run --format json
--dir <worktree> --agent <a> --model <provider/model> --variant <v>
--title <t>`, `--session <id>` to resume. `ZcodeRunner` exists only
after **spike S1** (fact 6): determine zcode's non-interactive
invocation, its session-id capture and its output format; if the
launcher refuses to start from an agent shell, record that and leave
the runner to an operator-side run. **Spike S2:** how a multi-KB
prompt is passed to `opencode run` (positional vs stdin) and which
fields of its JSON events carry session id, usage and the final text
— recorded in the chunk plan before the runner is written; a field
that does not exist is stored as `null` and said so. The roster
(planner, implementer, reviewer → agent kind, model, variant) is
configuration (Q4), not code.

**Stage verification** (`verify.py`): `verify_stage(run, stage) ->
Verification(findings)`, typed: `NoCommits`, `DirtyTree(files)`,
`PlanFileMissing`, `ReportMissing`, `ReportMalformed`, `GatesFailed(
cmd, exit)`, `BranchNotPushed`, `PrMissing`, `PrBodyEmpty`. Stage 1:
the chunk plan exists and is committed. Stage 2: commits in
`origin/main..HEAD`, clean tree, and the harness **re-runs the
package's own gates at HEAD itself** (`ruff`, `mypy`, `pytest` —
seconds, so it always re-runs instead of trusting the report). A chunk
that touched Rust-relevant paths additionally gets
`scripts/run-quality-gates.sh cargo nextest run --workspace` (counted
as a slot). Stage 3: branch pushed (`upstream == HEAD`), the PR
exists, its body is non-empty. The evidence block forwarded to stage 3
is the stage-2 hand-off block's `gates`, `tests_added`, `goldens_touched`
and `deviations`, verbatim (`docs/agent_dispatch.org` §3).

**The loop.** `dispatch run --plan <p> --chunk <n>` (or
`--all-ready`): admit → `wt create` + `prewarm` → stage 1 → verify →
stage 2 → verify → stage 3 → verify → `pr watch` → fixup loop →
`ready_for_merge`. `dispatch finish --run <id>` runs after the human
merge: `pr watch-merge` → at-merge closures (every `Closes #N` /
`Fixes #N` in the PR body gets the evidence comment and is closed
through the wrapper) → `wt teardown` → `done`. `dispatch resume
<id>` continues from the ledger; a dead session with landed commits is
resumed with a landed-state message (`docs/agent_dispatch.org` §4)
when the runner supports it, else a fresh agent seeded with the
landed-state summary. `dispatch abort <id>` stops only the children
the harness itself started (by pid) and removes nothing.

**The fixup loop.** `Failing(bundle)` → a fixup agent whose prompt is
the bundle plus the discipline block plus the scope line ("fix only
what the bundle names; re-run the gates; `git push --force-with-lease`;
no PR-description edits, no issue writes, no merge") → `pr watch`
again; at most three attempts, then `failed(fixup_exhausted)`.
`BehindOrDirty` → `pr rebase` → `RebaseConflict` → a fixup agent with
the rebase task → `pr watch`. `PendingTimeout` → `failed(
watch_timeout)` with the PR URL; `dispatch resume` re-enters at
`watching`.

**Compressed mode** (§7 of the law): `--compressed` runs stage 2
only, for a chunk whose plan row is marked docs-only. Chunk 9.

## 14. The agent-facing surface: CLI or tools (D16)

The rule is P1. In v1 the agent-facing surface is **documented
read-only CLI verbs** named in the stage prompts: `harness issue
show/search/rank/due`, `harness wt status`, `harness cache status`,
`harness gates status`, `harness pr status`, `harness log show`. At
two to three agents this is as good as an MCP server and far cheaper
to build and to debug; every verb already speaks `--json`.

Chunk 9 adds a workspace skill, `.agents/skills/harness-read/SKILL.md`
— the cross-tool location (fact 15; `.agents/` is not gitignored) —
documenting those verbs and the JSON contract, so a coding harness
loads the surface as a skill instead of a paragraph in every prompt.
An MCP server (`harness mcp serve`, the same read-only functions over
stdio, registered in `<repo>/.zcode/config.json`) follows only if the
skill proves insufficient.

**Enforcement** of "agents may only call the script" is a deferred
item with its own issue and `needs-design`: a workspace `PreToolUse`
hook can deny a `gh` write call from a stage session mechanically, but
switching `AGENTS.md` §7's standing authorization from "via `gh`" to
"via the wrapper" is the operator's ruling (Q5), not an implementation
detail.

## 15. Testing strategy

`AGENTS.md` §5 and `docs/testing_strategy.org` §9 applied to Python:

- **Seams, not mocks.** A `SubprocessRunner` protocol with a fake; a
  `Clock` (`FrozenClock`); a `Sleeper` that advances a virtual clock
  in tests (the `tokio::time::advance` analogue); a `ChatClient` fake.
  No test sleeps, no wall-clock assertions; polls are predicates with
  deadlines.
- **Real git in throwaway repos.** The worktree, commit-lint and
  dispatch-verification tests build fixture repositories with `git
  init` under `tmp_path`, the idiom of `tests/scripts/worktree-doctor-test.sh`.
  `gh` is always the fake (a recording stub returning canned JSON);
  the LLM is always the fake. **No test touches the network.**
- **Typed assertions only.** Assert dataclass fields, enum variants,
  exit codes, and structure — never message, log or table text
  (`AGENTS.md` §5). Human renderers are pinned by a small set of
  golden text files compared byte-for-byte.
- **Property tests** (`hypothesis`) for the pure cores: the ranking is
  a total order and independent of input order; the proposal validator
  rejects every cycle and every reuse; JSON extraction round-trips.
- **No quality ceilings** (`AGENTS.md` §5): floors on what must work;
  ceilings only on garbage input.
- **A live smoke tier, never in CI:** `tests/smoke/`, run only with
  `HARNESS_SMOKE=1`, exercises `harness wt status --json`, `cache
  status --json` and `issue rank --json` against the real repository
  and cache. It is the operator's check after a chunk lands, not a
  gate.
- **CI.** Two steps in the existing `check` job (fact 3): "Harness
  lint" (`ruff check`, `ruff format --check`, `mypy`) and "Harness
  tests" (`pytest`), uv installed the way the shellcheck step installs
  its wheel (pipx is on the runner, uv is not — fact 4); `uv.lock`
  makes both sides run the same versions. Step names carry no ` #`
  (fact 13). The policy is recorded as a new `docs/testing_strategy.org`
  §16.

## 16. Safety and security posture

- **Repository pinning** on every write by construction (§7).
- **Destructive verbs** — `wt teardown`, `wt prune --apply`, `cache
  prune --apply`, `dispatch abort` — each has a named guard list,
  evaluated twice, logged with its values; bulk removal is never
  re-implemented (P2).
- **Credentials** only from the environment; credential stores are
  never read; a redactor runs before every log write; agent
  subprocesses inherit the environment unchanged in v1 (Q5).
- **The harness never:** merges; force-pushes without a lease; commits
  with `--no-verify`; runs `cargo mutants`; runs the coverage trio
  locally (the 2026-12-04 ruling); kills or steals from a live gate
  holder (#1110); acts on another repository.
- **It runs on the dev box**, never in CI, except its own tests.

## 17. Rulings requested (implementation is gated on these)

Plain-language questions for the operator; each names the
recommendation. None is visible to a user of the app.

| # | Question | Recommendation |
|---|---|---|
| Q1 | Where does the harness live — inside this repository as `harness/`, or in a repository of its own? | **Inside** (D1). It wraps this repository's scripts at the same commit; the extraction seam is two files. |
| Q2 | May the repository gain a Python toolchain — uv, ruff, mypy (strict), pytest, `uv.lock` — for the new package only? | **Yes** (D2). The existing scripts keep their `--self-test` regime untouched. |
| Q3 | Which LLM credential may the harness use for its bounded calls — the z.ai coding-plan key, or a separate pay-as-you-go z.ai key — and does the subscription's terms permit scripted use? The harness reads the key only from `ZAI_API_KEY`. May the local LMStudio model be used for bulk classification? | Operator-only. Until answered, chunk 7's probe runs in its `NoCredential` mode and the LLM-dependent verbs are not exercised live. |
| Q4 | Which headless runner and roster drives harness-dispatched stages? | **opencode `run` first** (verified), zcode after spike S1; default `--max-parallel 2` implementers under the unchanged cap of 3 live sessions; roster = planner and reviewer on GLM-5.4 (high), implementer on GLM-5.3-Flash (high), i.e. today's `.zcode/agents` split. |
| Q5 | While the harness takes over the writes, may stage agents keep calling `gh` directly? | **Keep it in v1** (the standing authorization stays literally true); the `PreToolUse` enforcement is its own later ruling. |
| Q6 | Does the harness's mutable state live outside the checkout (`~/.local/state/taskboard-harness`)? | **Yes** (D4): the main checkout resolves under a Nextcloud path, where a live SQLite file invites sync conflict copies. |
| Q7 | May a `pipeline-harness` milestone be created for the chunk issues? | Operator-only; creating a milestone is outside the standing authorization for issues. Say the word and it is assigned. |
| Q8 | Branch and commit scope for the chunks: `dx/harness-…` (the #2286 lane precedent; `dx/` is not in the coding-guidelines category list) or `feat/`/`chore/`? | **`dx/`**, with the category list in `docs/coding_guidelines.org` §7 gaining `dx/` (developer tooling) in chunk 1's bookkeeping. |
| Q9 | Does a `commit-msg` hook start rejecting non-conforming commit messages for everyone? | **Not yet.** The chunk builds the hook shim and leaves it disabled; `harness commit lint --range` is the v1 spelling. Re-ruling once the measured conformance rate of landed subjects is known. |
| Q10 | May the pre-commit hook run ruff (check + format) on staged `harness/` files, skipping with a notice when uv is absent? | **Yes** — fast, memory-trivial, the pinned-shellcheck block's own posture. |

## 18. Implementation slicing (what the dispatch plan chunks)

| Chunk | Covers | Depends on | Size | Days |
|---|---|---|---|---|
| 1 Foundation | §4, §5 exit codes, §6, §15 CI steps + policy section; Q8/Q10 bookkeeping | — | M | 2–3 |
| 2 GitHub layer | §7 | 1 | M | 2–3 |
| 3 Issue store | §8 | 2 | M | 3–4 |
| 4 Worktrees & cache | §9 | 1, 2 | L | 3–4 |
| 5 PR management | §10 | 1, 2 | M | 2–3 |
| 6 Commit lint | §11 | 1 | S | 1–2 |
| 7 LLM, proposals, prompts, hand-off block | §12 (+ S3) | 3 | L | 4–5 |
| 8 Dispatch orchestrator | §13 (+ S1, S2) | 4, 5, 6, 7 | L | 5–7 |
| 9 Scheduling, status, usage, skill, compressed mode | `--max-parallel`, `harness status`, `harness usage report`, §14 skill | 8 | M | 2–3 |
| 10 Git utilities | stacked-PR rebase dance; flaky-test bookkeeping | 2, 5 | S | 1–2 |

Chunks 2 and 6 may run in parallel
off `main` after chunk 1, and chunk 4 after
chunk 2; the default order is serial. **Dogfooding:**
from chunk 4's merge the dispatcher prepares lanes with `harness wt
create` / `prewarm`; from chunk 5's, it watches with `harness pr
status/wait/bundle`; from chunk 7's, it builds prompts with `harness
prompt build`; from chunk 8's, `harness dispatch run` drives the
remaining chunks — the orchestrator's first real assignment is
watching its own PR (`--from pr_open`).

## 19. Deliberately out of scope, and where each lives

- **The status GUI** — its own issue, `needs-design`; after the JSON
  layer has been stable for some weeks it is a thin read-only view.
- **Porting the bash gates into the package** — its own issue; one gate
  per PR with parity against the existing fixture tests; #1820 and
  #2125 are settled first or inside it.
- **Enforcing the wrapper with a `PreToolUse` hook** — its own issue,
  `needs-design`, gated on Q5.
- **A second issue-tracker backend** — the seam is §4's `gh/` package
  boundary; no issue is filed until a second project adopts the
  harness.
- **Offline merging of conflicting edits** — never (§8).

## 20. What each landed chunk retires (P8)

Retiring law text is bookkeeping in the chunk that makes it
redundant, and binding prose is retired only on the operator's ruling.

| Chunk | Law text it makes redundant | The mechanism |
|---|---|---|
| 4 | `docs/agent_dispatch.org` §6 "pre-warm before stage 2" as a dispatcher duty; AGENTS §8's "check with a first incremental build rather than assuming" | `wt create` + `prewarm`, warm marks in the ledger |
| 4 | "run a current copy of the doctor" as an instruction to the dispatcher | `doctor.check()` inside `wt create` |
| 5 | "the dispatcher owns `gh pr checks --watch`" as a manual duty | `pr wait` / `bundle` |
| 7 | "stage prompts restate this discipline verbatim (an agent that must find it in another file will not carry it)" | generated prompts from one template |
| 8 | `docs/agent_dispatch.org` §3 (stage-exit verification) and §4 (resume over redo) as prose | `verify.py`, the ledger's resume branch |
| 8 | §2's "the dispatcher owns the CI watch and teardown" | the orchestrator's `watching` → `finishing` states |
| — | The inactivity-cutoff rules (§1, §2) **keep binding agents' own long commands**; they stop binding the waiter, which is now a script | — |
