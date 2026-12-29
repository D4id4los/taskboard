# [Report] Which parts of the development pipeline a deterministic harness should take over

- **Date**: 2026-12-29
- **Origin**: the operator's 2026-12-28 request (dispatcher session):
  evaluate which parts of work selection, dispatch and review "could be
  usefully automated through python scripts", find gaps, settle the LLM
  integration, the CLI-versus-tools question and the coding-agent
  tooling question, and estimate the effort. The operator accepted the
  outline the same session and asked for a detailed plan; that plan is
  `.artifacts/plans/2026-12-29-pipeline-harness-design-plan.md` (the
  design round) and
  `.artifacts/plans/2026-12-29-pipeline-harness-implementation-dispatch-plan.md`
  (its chunks). This report is the evidence base both cite.
- **Method**: read-only measurement on `origin/main` @ `6f993e7f7`
  (2026-12-28/29): the script inventory, the two law files, the
  dispatch-plan template, the newest dispatch plan as the current
  prompt-style exemplar, the pre-commit hook, the CI `check` job, the
  label set, all 172 open issues (title scan), a closed-issue scan for
  prior art, the installed toolchain, and the headless interfaces of
  the two installed coding harnesses. Every number below is a command
  run in that session; nothing is estimated from memory except where a
  sentence says "estimate".
- **Does a user of the app see any of this**: no. Everything analysed
  is developer tooling.
- **Addendum — operator rulings of 2026-12-29**, recorded so this
  report is not read against them. The operator accepted the analysis
  and the design built on it with three changes. (1) **The merge is
  automated**: §6's "never automate … the merge click" is superseded —
  on a fully verified run with every required check green the
  dispatcher, and then the harness, merges (`AGENTS.md` §8; design
  §10, §13). (2) **Milestone management joins the harness's scope**
  (design §7). (3) A documentation check the operator asked for found
  that z.ai's published terms limit the GLM Coding Plan to officially
  supported tools, so §5's "plain API calls" are made inside a
  supported tool and the harness never holds that plan's key (design
  P10, fact 22). The enforcement of the scripted surface, deferred in
  §5, is scheduled as the cutover chunk. Effort is 31–45 days for
  eleven chunks.

## 1. The framing finding: the deterministic layer already exists

`scripts/` holds 15,145 lines. Counted by language, **8,493 lines are
already Python** (`layout_review.py` 4,554; `check-workflows.py` 1,516;
`mockup-tokens.py` 590; `process_smoke.py` 534;
`mutation-accepted-carry.py` 500; `check_slint_tokens.py` 370;
`changelog.py` 240; `package_release.py` 189) against 6,652 lines of
bash. The bash share is concentrated in exactly the gates and gates
wrappers a harness would orchestrate: `ux-coverage.sh` 1,798,
`worktree-doctor.sh` 612, `memory-gate.sh` 548,
`run-quality-gates.sh` 539, `lane-watch.sh` 414, `pr-watch.sh` 366.

So the operator's proposed "switch to Python" is not a switch — for
anything non-trivial the repository already chose Python. What is
missing is not the mechanisms but their **composition**: today each
script works only when an LLM remembers to call it with the right
spelling, which is why `AGENTS.md` §7–§10 and
`docs/agent_dispatch.org` §2–§7 are so long. Read as a requirements
document, `docs/agent_dispatch.org` already specifies a dispatcher:
staggered starts ≥3 minutes (§2 resource law), a concurrency cap that
counts every live session (§2), the pre-warm before stage 2 (§6), the
stage-exit verification that "never trusts reports" (§3), resume over
redo (§4), evidence forwarding (§3), teardown and at-merge closures
owned by the dispatcher (§2), and the compressed mode for tiny chunks
(§7).

A second consequence: a harness does not only enforce the law, it
**retires parts of it**. The inactivity cutoff (~600 s, §1), the
commit-before-any-wait rule, the flock-deferral rule and the
backgrounded-command-with-interleaved-polls rule all exist because the
entity that waits is an LLM with a kill timer. A Python dispatcher that
blocks on a subprocess or polls on a timer has none of those failure
modes. Those rules keep binding *agents'* own long commands; they stop
binding the *waiting*.

`scripts/lane-watch.sh` is the house template for a harness-grade
component and should be imitated package-wide: typed verdict rows, an
exit-code contract that separates "red" (1) from "could not check" (2),
a `--self-test` over synthetic fixtures, and injected seams (`GH`,
`LANE_WATCH_NOW`) so the classifier is unit-testable without touching
GitHub (header, lines 1–60).

## 2. The operator's list, item by item

Verdicts: **standalone** pays off the day it exists; **harness-only**
pays off once the pipeline drives it.

| Item | Verdict | Scope | Why |
|---|---|---|---|
| Issue-write wrapper | build | standalone | turns the uniform-categorisation ruling into a validator |
| Prioritisation + chunking loop | build | harness-only | bounded output + a validation gate; the acceptance gate stays human |
| Local issue database | rescope | both | a cache plus enrichment overlay, not a mirror (§3) |
| Worktree & cache manager + status | build first | standalone | a port of ruled behaviour plus read-only reporting |
| Three-stage dispatch orchestrator | build, last of the core | harness-only | `docs/agent_dispatch.org` §2–§7 is its specification |
| Commit script | build | standalone | cheap; it is a lint, not a guarantee |
| PR management | mostly exists | standalone | `scripts/pr-watch.sh` is ~70 % of it |
| Logging | build first | standalone | the harness's debuggability and its improvement loop |
| GUI | defer | harness-only | cheap once the JSON layer exists; expensive before |

**Issue-write wrapper.** The uniform-categorisation ruling
(`AGENTS.md` §7) exists because agents misfile labels; a wrapper that
validates "exactly one of each label kind, existing labels only,
search-before-create" is the same move as
`scripts/stage-digest-check.sh` for digests. Two facts the operator
asked for: GitHub **issues have no custom fields** — custom fields
exist only on Projects v2 (GraphQL); and harness-private state
(upstream last-checked, next look) should not live in a human-visible
surface that agents and the operator edit concurrently.

**Prioritisation + chunking.** The shape the operator described —
deterministic label-based ranking, an LLM proposal in validated JSON, a
sanity check that rejects and re-runs with feedback — is the
document-parser pattern already proven in the operator's other project,
and it transfers because the output is bounded and verifiable. Two
constraints from house law: the acceptance gate stays human (a dispatch
plan "is written after acceptance, never instead of it",
`AGENTS.md` §7), and the feasibility checks must be structural, not
judgements of plan quality.

**Worktree & cache manager.** The safest item on the list: it is a
wrapper around `worktree-doctor.sh` plus reporting that needs no
judgement. Every column of the operator's status table is derivable:
`git worktree list --porcelain`, containment (`git merge-base
--is-ancestor`, `git cherry`), `du` over `/var/tmp/taskboard-target/*`,
the gate lock state (`memory-gate.sh --status`,
`run-quality-gates.sh --status`), and the PR state. The eviction policy
is already ruled (#1654, restated in the doctor's header, lines 26–43).

**Dispatch orchestrator.** The core deliverable. Over today it gains:
no kill timer on the waiting side, stage verification in code, evidence
forwarding by construction, and resource laws enforced by refusing to
dispatch rather than by reminding.

**Commit script.** It can enforce subject grammar
(`docs/coding_guidelines.org` §7), body presence, SPDX headers on new
`.rs` files and no WIP subjects. Its limit is honest to state: the deep
guarantee ("each commit lands on `main` verbatim, so each must stand
alone — a correct build", `AGENTS.md` §8) costs a build per commit.

**PR management.** `scripts/pr-watch.sh` already provides `status`
with failed-log excerpts, `wait` with a per-poll progress line, `rebase`
with `--force-with-lease`, and the exit-code contract 0/1/2/3/4/5
(line 46) plus `status --json` (lines 188–193, 223). What is missing is
`open`, a failure bundle handed to a fixup agent in one piece, and a
merge watch that triggers the at-merge closures.

**Logging.** The highest ratio of importance to effort. It is also what
makes the operator's subscription economics measurable per chunk and
stage.

**Output tri-mode.** Endorsed without reservation, and already the
house idiom (`pr-watch.sh --json`, `lane-watch.sh` typed rows,
`memory-gate.sh --status`). In Python it falls out of one rule: a verb
is a pure function returning a typed object; the CLI layer only parses
arguments and renders.

## 3. The local issue database — viability

Viable, but **not as a mirror**. The mirror is the easy half; keeping a
mirror correct is a distributed-systems problem this repository knows
intimately — its own files-sync substrate (ADR 0020, conditional-PUT
discipline) exists because the product team already paid that price
once. The costs are conflict resolution under concurrent edits,
tombstones, partial sync, and — worst — a dispatcher that chunks work
from stale data.

What is actually needed decomposes into three pieces of very different
cost:

1. **A pull cache** (cheap): GitHub stays authoritative; a local
   snapshot carries `fetched_at`, plus the harness-private enrichment
   (next look, upstream last-checked, chunk links). Sync is pull-only
   and incremental. Authenticated GitHub allows 5,000 requests/hour;
   at this repo's scale (172 open issues) rate limits are a non-factor.
2. **Enrichment-driven surfacing** (cheap once (1) exists): "issues
   whose next upstream look is due" is a query plus a clock seam. This
   is the piece that makes "unlikely they get forgotten" real, and it
   needs no mirror semantics at all.
3. **An offline outbox** (later): writes queue as an append-only
   command journal with idempotency keys and replay on reconnect.
   Appends are tractable; general read-modify-write merges are not.
   Build it when a trip actually blocks work.

Storage: **SQLite, not JSON files** — still a single file and no
server, but atomic under the concurrent access that two or three agents
plus a dispatcher produce, and queryable. The store must live
**outside the checkout**: the main checkout resolves to
`/home/viktoria/nextcloud/viktoria/programming/taskboard`
(`readlink -f /home/viktoria/src/taskboard`), i.e. under a Nextcloud
folder, where a live SQLite file invites sync-client conflict copies.

Multi-backend (other issue trackers): design the seam, implement only
GitHub. The seam costs about a day; a second backend is speculative
until a second project adopts the harness.

## 4. Gaps — automation the operator's list did not name

1. **Prompt and material assembly.** The verbatim-prompt law plus the
   stage digests plus the evidence handoff mean a human or an LLM
   assembles long prompts by hand per stage; drift is a bug class.
2. **Admission control.** The worktree-doctor pre-check, the
   `MemAvailable` floor, the live-session cap and the stagger are rules
   today; as a precondition they become "dispatch refused" instead of
   "incident report" (the 2026-11-17 and 2026-11-23 OOM incidents).
3. **A structured stage hand-off block.** Stage reports are prose
   today; a typed block (commits, gates with exit codes, tests added,
   deviations, out-of-scope findings) makes "check the agent's output
   automatically" possible at all.
4. **At-merge issue closures**, already a dispatcher duty by ruling.
5. **The stacked-PR rebase dance** (`AGENTS.md` §8) and the
   post-rebase fmt/clippy re-verification (#1796).
6. **Flaky-test bookkeeping** — mapping a failing test to its
   `flaky-test` issue, search-first.
7. **Token and cost accounting per chunk, stage and model** — the
   measurement that decides whether a model roster is paying off.

## 5. LLM integration, CLI versus tools, and coding-agent tooling

**Two integration points, built differently.**

- *Bounded judgement calls* (label triage, a chunking proposal, a
  failure summary): plain OpenAI-compatible API calls from Python with
  local validation and a bounded retry-with-feedback loop. This is the
  document-parser loop unchanged in shape. Per-model structured-output
  behaviour is an empirical fact and must be probed, not assumed.
- *Coding agents*: **do not re-implement the loop.** It is an order of
  magnitude harder than a document-parser loop — unbounded context, a
  dozen side-effecting tools, feedback that arrives minutes later
  through builds. Keep the inner loop in the installed harnesses and
  drive them headlessly. Verified this session: `opencode run` (v1.18.32)
  exposes `--agent`, `--model provider/model`, `--format json`,
  `--variant`, `--session <id>`, `--continue`, `--title`, `--dir`.
  **Not verified:** zcode's non-interactive invocation — its PATH
  binary is the AppImage launcher and aborts from a sandboxed shell
  (`chrome-sandbox` SUID error), so it needs a spike before a runner is
  written for it.

**The CLI-versus-tools rule.** The deciding question is *who must
decide when the operation runs*. If the **agent** decides whether and
when, the operation is a tool — read-only, project-local queries
(issue search, status tables, PR state). If the **harness** decides,
the operation is a dispatcher-only function that agents never see —
everything that mutates shared box or repository state (worktree
create/remove, push, PR open, issue writes, gate invocation, eviction).
At two to three agents, documented read-only CLI commands work as well
as an MCP server; build MCP only when convenience demands it.

**Enforcement.** "Agents may only call the script" is a rule in v1. A
mechanical version exists for zcode — workspace `PreToolUse` hooks
(`<repo>/.zcode/config.json`, `hooks.enabled: true`) can deny a tool
call — but switching the standing authorisation (agents MUST open
backlog issues) from "via `gh`" to "via the wrapper" is an operator
ruling, not an implementation detail, so it is a deferred item.

**Local models.** A local 9B model is useful for cheap bulk
classification and as the offline path; it is not an implementer or a
reviewer. The operator's own low-versus-high reasoning comparisons are
the right oracle for that boundary, and the harness's usage report
(§4 item 7) makes future comparisons measurable.

**Fleet orchestrators.** The open-source harnesses the operator met
elsewhere target large fleets in complex topologies. For this box the
measured constraint is the opposite: at most three work-performing
agents, staggered, with one heavy build at a time
(`docs/agent_dispatch.org` §2). A ledger, an admission check and a
state machine of a few hundred lines cover that; a fleet framework adds
a second system to debug.

## 6. Recommendation and effort

Adopt nearly all of it, sequenced, with two rescopings (mirror → cache
plus overlay; GUI deferred) and one rejection for now (a second issue
backend). Build order: foundation and logging → worktree/cache → PR →
GitHub layer and issue store → LLM layer and prompt assembly → the
orchestrator (single chunk, then parallel) → utilities → GUI last.

Effort, in focused days, solo with LLM assistance (an estimate, not a
measurement; much of the work transcribes behaviour that is already
written down):

| Component | Days |
|---|---|
| Foundation (package, logging, output pattern, CI wiring) | 2–4 |
| Worktree/cache manager | 3–4 |
| PR manager (extends `pr-watch.sh`) | 2–3 |
| GitHub layer + issue store + enrichment | 5–7 |
| Commit lint, utilities | 2–3 |
| LLM layer, proposal loop, prompt assembly | 4–5 |
| Dispatch orchestrator | 5–7 |
| Scheduling, status view, usage report | 2–3 |
| Harness self-tests and CI (spread across the chunks) | included |
| GUI (after the JSON layer stabilises) | 3–5 |
| **Total to the full system** | **~28–41 days** |

The number moved from the outline's 21–35 because the outline
under-counted the issue store and the structured hand-off contract;
usability still arrives far earlier than completion — the first three
rows alone remove most hand-applied worktree and PR discipline.

Two transition cautions. **Wrap before port:** the flock semantics in
`memory-gate.sh` and `run-quality-gates.sh` are load-bearing and
subtle (kernel-owned locks, liveness classification, two-mode routing,
arrival-order tickets), so v1 calls them and ports nothing. **Never
automate the human gates:** design acceptance, UX-journey acceptance,
mockup rulings, milestone assignment and the merge click stay with the
operator; the harness enforces their presence and never substitutes
for them.

## 7. Neighbours in the issue tracker (checked, none duplicated)

- #1820 (two gate locks can overlap) and #2125 (no per-worktree
   in-place flock) are gate-script questions; a harness `gates` seam is
   the natural place to settle them, and the gate-port wave is their
   home.
- #1052 (revisit scheme D when sccache normalises its key) owns
   cross-branch cache sharing; the harness's cache table only measures.
- #1966 (flaky `pr-watch-test.sh` case 1) sits on the script the PR
   chunk extends — never fixed opportunistically.
- #2372 (plans cite pre-rebase SHAs) is why the new issues link paths
  on `main`, not commits.
- No open or closed issue covers a dispatcher, a work-selection script
  or a harness package (title scans over 172 open issues and six
  closed-issue queries).
