# taskboard-harness

The taskboard pipeline harness: the scripted dispatch pipeline's CLI,
typed seams, and log store. It lives beside the product (a uv project at
the repository root, *not* a Cargo workspace member) and never ships
with it — developer tooling only. Chunk 1 ("foundation") carries the
seams every later verb is a pure function over (`Clock`,
`SubprocessRunner`, the exit-code contract), tri-mode rendering under
the `schema`/`v` envelope, the JSONL log store, and the first three
verbs.

## Running

```sh
cd harness
uv sync --locked          # byte-identical tool versions from uv.lock
uv run harness version    # the smoke verb
```

Global flags, all verbs: `--json` (machine envelope), `--ascii` (ASCII
table symbols), `--no-color`.

## Verbs (chunk 1)

| Verb | Does | Writes to | Actor |
|---|---|---|---|
| `harness version` | the package version and the resolved config seam (repository slug, main checkout, `HARNESS_HOME`) — the smoke verb in all three modes | — | agent, operator |
| `harness log show --run <id>` | read the event log, filtered to one run | — | agent |
| `harness log tail [--count <n>]` | the last *n* events (default 20) | — | agent |

The full surface this package grows into is the design plan's §5 verb
table (`.artifacts/plans/2026-12-29-pipeline-harness-design-plan.md`).

## The JSON envelope

Every `--json` document is one object carrying
`"schema": "harness/<noun>/<verb>"` and `"v": 1`; consumers match on
the schema string. On a typed error the same envelope carries
`"error": {"kind": "<ErrorVariant>"}` and the process exits with the
mapped code — never a traceback.

## Exit-code contract (every verb)

| Code | Meaning |
|---|---|
| 0 | the verb's checked condition holds / the action succeeded |
| 1 | a checked condition is unmet (red) |
| 2 | pending or timed out (neither green nor red) |
| 3 | refused: a precondition or guard did not hold; nothing was changed |
| 4 | usage error |
| 5 | tooling or transport failure — could not check |

"Red" and "could not check" are never conflated (the `lane-watch.sh`
law).

## Log store

`${HARNESS_HOME:-${XDG_STATE_HOME:-$HOME/.local/state}/taskboard-harness}`
holds `logs/events-YYYY-MM-DD.jsonl` — append-only JSONL, one event per
line, written `O_APPEND` under a per-file flock, secret-redacted before
the write (`ghp_…`, `github_pat_…`, `sk-…`, `Bearer …`). Payloads over
4 KiB spill to files the event references by `path`/`bytes`/`sha256`.
Mutable state lives outside the checkout by design: it survives
worktree teardown and a re-clone.

## The GitHub layer (chunk 2)

`harness gh`-backed verbs over the repo-pinned client
(`src/harness/gh/`). Repository pinning is by construction: **write
verbs take no repository parameter** — every write argv carries
`D4id4los/taskboard` (spliced into the REST path or the `--repo`
value), and a property test plus an `inspect.signature` pin hold that
line. Errors are typed variants (`Transport`, `HttpError`, `RateLimited`,
`PossibleDuplicate`, `LabelSchemaViolation`, `MilestoneNotFound`);
`gh`'s stderr is never parsed — classification reads only `--include`'s
structured artifacts (status line, header block, first empty line).

Transport failures and 5xx back off with bounded exponential delay
(five attempts, base 2 s) through the injected sleeper; a rate limit
(`X-RateLimit-Remaining: 0` → typed `RateLimited(reset_at)`) and other
4xx never retry. Every attempt logs one `gh.read`/`gh.write` event; a
guard refusal logs one `refusal` event and makes zero `gh` calls.

Writes are guarded before any call: the label validator (the schema
table lives in `gh/labels.py`, drift-gated against `AGENTS.md` §7 by a
test), search-before-create for `issue create` (Jaccard similarity over
the open-issue corpus, `--confirm-not-duplicate` to proceed), and the
`<!-- harness:<key> -->` idempotency marker — the replay of a marked
write is a no-op returning the existing receipt. `issue close` posts
its evidence comment before the state change; `issue reopen` requires
new information. Milestones ride the REST carrier (`milestone list ·
create · edit · close`, create idempotent by title) and assignment
resolves the name before `gh issue edit --milestone` so an unknown
title refuses with zero writes.

Live reads against the real repository run only with `HARNESS_SMOKE=1`
(`tests/smoke/`, never CI):

```sh
HARNESS_SMOKE=1 uv run pytest tests/smoke
```

## The pr verbs (chunk 5)

`harness pr status · wait · rebase · open · bundle · watch-merge ·
merge` over `src/harness/pr/`. **Wrap, never port**: `pr status`/`wait`/
`rebase` call `scripts/pr-watch.sh` as children (`["bash", <script>,
…]`); the script's `--json` document is the *only* check-state source
and its exit contract (0 ok / 1 red / 2 pending / 3 behind / 4 usage /
5 conflict) passes through unmapped — `pr status` prints the typed
table and exits with the script's code. The script's human output is
never parsed. Script children and the two writes (the rebase child,
which pushes with `--force-with-lease`, and `pr open`'s `git push -u`)
log `gate.run` events — intent before a writing child, outcome after.

**Only the ruleset's required checks decide** (#2521, ruling Q2). The
walk's watch reads the required contexts live (the merge verb's
`required_contexts`) and hands them to both verb children as one
`--required <ctx,…>` flag: every other check is advisory — listed in the
document with `"required": false` and tallied under `advisory`, a
pending one never holding `wait`, a failed one never failing `status`.
A green watch with failed advisory checks is green (`Green` carries
their names; one `dispatch.watch` NOTE records them), and the fixup
round's task read counts required failures only. An unreadable ruleset
is not a park: the filter falls back to "every check counts" under a
NOTE, and `pr merge`'s own live read still guards the merge.

`pr open` is idempotent by detection: an open PR for the head is
returned without a push or a second create; otherwise push with `-u`
first, then the repo-pinned `gh pr create --base main` (the body rides
`--body-file`, never argv), then a read-back of the head listing.

`pr bundle` is the one-call failure dossier: failed checks with
excerpts, per Actions-linked failure the full `gh run view
--log-failed` log (redacted; the last 400 lines in
`<HARNESS_HOME>/runs/<run>/bundles/bundle-<n>.md`, the complete log
beside it, numbering monotonic per run directory).

`pr watch-merge` polls `gh pr view --json state,mergeCommit` until
`MERGED` or `CLOSED` (60 s interval, 600 s timeout — typed
`WatchTimedOut`, exit 2). It **never merges**.

`pr merge <pr> --verified-sha <sha>` is the only code in the package
that merges (operator ruling 2026-12-29). Snapshot first (status
document, draft/labels read, required contexts read live from the
repository rulesets — never hard-coded, and since 2027-01-01 the
`gh run list` snapshot of main's latest completed CI push run), then
the guard list, first match wins, each a typed refusal with zero merge
argv and one `refusal` event: `PrNotOpen`, `Draft`, `BaseNotMain`,
`RequiredChecksUnknown`, `HeadDrifted`, `ChecksFailing`, `ChecksPending`
(pending rows *or* a required context with no check row), `MainRed`
(main's latest completed push run is not `success` — the post-merge run
is the authority for the integrated result under the non-strict policy;
a PR carrying the `ci-fix` label bypasses it, the fix-forward path),
`MergeStateNotClean`. The argv is
exactly `gh pr merge <n> --repo D4id4los/taskboard --rebase` — never
`--admin`, never `--auto`, never another method; a GitHub refusal is
the typed `MergeRefused` and is never retried; the merge is confirmed
through `watch-merge`. Known debt: the script's `wait` can exit 0 in
the seconds after a push before any check has registered (#2415) —
`pr wait` inherits that false green (wrap, never port); `pr merge` is
immune (the zero-check snapshot refuses above).

Exit codes: `status` passes the script's 0/1/2/3 through (4 usage, 5
tooling); `wait` 0 green/closed, 1 failing, 2 pending-timeout, 3
behind-or-dirty; `rebase` 0, 4 (usage), 5 (`RebaseConflict`, the
script's conflict contract); `open` 0 (3 refusing main); `bundle` 0;
`watch-merge` 0 terminal / 2 timed out; `merge` 0 confirmed / 3
refused / 2 confirmation timed out / 5 transport.

The dispatch walk's base reconcile is CONFLICT-ONLY under the
non-strict ruleset (2027-01-01: "require branches to be up to date
before merging" OFF, `Code Coverage` no longer required;
`.artifacts/plans/2027-01-01-ci-cycle-time-strategy-plan.md` §5.2–§5.3):
every entry to the walk's watching state is one checked, retried
`status --json` read and the walk rebases NOTHING — a PR that is
merely behind needs no rebase and no re-run — and only a `DIRTY` merge
state routes to the fixup round, exactly as a `RebaseConflict` used to.
`pr rebase` and `git rebase-stack` stay available as the manual tools
(stacked branches are not detected by the walk). A red `MainRed`
refusal is a wait, not a failure: the orchestrator notes the deciding
run, sleeps 300 s through the injected sleeper and re-enters the
watch, bounded at 24 consecutive polls (two hours) into the pending
park that `dispatch resume` continues; a `ci-fix` PR merges through.
An unknown main-CI verdict (no completed run, an unreadable listing)
is the parkable transport class — could-not-check is never conflated
with green and never typed as a refusal.

## The merge queue

Under the non-strict ruleset a pull request merges on its own green
when nothing has merged into `main` since its evidence run; otherwise
it waits for a batch branch `queue/<n>` whose green run tests the
combination, and lands as its member — tested == landed, without
re-running a PR because another PR merged. The walk's `merging` state
runs the queue step; `harness queue status` shows the queue;
`harness queue add <pr> [--force-batch]` enters a PR the harness did
not dispatch; `harness queue run [--once]` drives walk-less entries
(0 drained · 2 parked · 1 an entry was ejected · 3 aborted);
`harness queue abort <batch>` stops a batch. `QUEUE_MODE`
(`harness/src/harness/config.py`) is the operator's switch: `shadow`
logs every decision and merges as before; `enforce` acts on it.

## The commit verbs (chunk 6)

The commit-message and commit-diff lints (design §11) over the
measured commit grammar — every rule was admitted only at >= 99 %
conformance over the landed subjects of `origin/main` (the table and
its outliers live in the chunk plan,
`.artifacts/plans/2026-12-29-harness-commit-lint-plan.md`). Violations
and warnings are separate typed channels; **warnings never change an
exit code**. There is no case rule and no subject-length violation
(length over 72 warns).

```sh
cd harness
uv run harness commit lint --message-file <message-file>   # one message, zero subprocesses
uv run harness commit lint --range origin/main..HEAD       # a whole branch
uv run harness commit make --message-file <f> -- <paths…>  # lint, add, commit
uv run harness commit make --message-file <f> --all        # lint, add --all, commit
```

Exit codes for both verbs (`<verb>` in the JSON envelope is
`harness/commit/lint` or `harness/commit/make`):

| Code | `commit lint` | `commit make` |
|---|---|---|
| 0 | no violations (warnings allowed) | committed (hooks on) |
| 1 | at least one violation | — |
| 3 | — | refused: lint findings (`committed: false` + documents), a nonzero `git add` (`stage: "git-add"`), or a nonzero `git commit` (`stage: "git-commit"`, the hooks' verdict) |
| 4 | neither or both of `--message-file`/`--range`; unreadable message file | no paths and no `--all`, `--all` with paths, missing/unreadable `--message-file` |
| 5 | git failed or missing (unresolvable range included) | git failed or missing |

Rule highlights: a new `.rs` file under `crates/taskboard-app/` or
`crates/taskboard-ui-slint/` carries
`// SPDX-License-Identifier: AGPL-3.0-only` as its line 1, every other
crate `// SPDX-License-Identifier: MIT OR Apache-2.0`
(`MissingSpdx`); a crate root without `#![forbid(unsafe_code)]`
warns (`taskboard-ui-slint` is carved out). Merge commits are skipped
by a range lint; a subject carried by more than one commit of the
range is one `DuplicateSubject` finding naming all its shas.

**Branch-range only.** The `MissingBody` rule (AGENTS §8: subjects
carry a body) is law-derived, not subject-measured — a full-history
range run would flood it with historical subject-only plan commits.
Keep the documented spellings branch-local
(`origin/main..HEAD`); the orchestrator's `dispatch verify` does the
same.

The verbs inherit the caller's cwd for git: run them from inside the
worktree (the agent's normal posture).

### The `commit-msg` hook — LIVE

`.githooks/commit-msg` lints every commit message in every worktree
(ruling Q9: switched on at the cutover, #2395; installed exactly once —
`harness/hooks/` no longer carries a copy). It runs
`uv run harness commit lint --message-file <message-file>` from the
repository root's `harness/`. Its posture (pinned by the bash fixture
test, CI's "Commit-Msg Shim Fixture Test" step): a lint finding (exit
1) blocks; uv absent or a lint that cannot run skips with a notice and
never blocks.

## Worktrees & build cache (chunk 4)

`harness wt` and `harness cache` wrap — never port — the repository's
own guards (`scripts/worktree-doctor.sh`,
`scripts/target-dir-for-branch.sh`, `scripts/memory-gate.sh`,
`scripts/run-quality-gates.sh`): no lock, floor, grace window or
eviction rule has a second copy in Python, and the only removal the
package performs is `git -C <main checkout> worktree remove --force
<absolute path>` confirmed by a `git worktree list` — there is no
`rm -rf`, no bulk loop.

- `wt status [--watch]` — the lane table: facts, the pure
  classification (leased over dirty over unpushed over the PR states
  over stale, `active` the fallback), target-dir size and warmth;
  `--json` carries every fact per row.
- `wt create --branch <b> [--resume]` — a CURRENT copy of the doctor
  (`git show origin/main:…`, `WORKTREE_DOCTOR_ROOT` anchored; #2286)
  runs first and a nonzero exit refuses before any worktree is created;
  the explicit start point (`#1185`), the lease mint.
- `wt prewarm --branch <b>` — the dispatch law's §6 spelling verbatim
  (`env CARGO_TARGET_DIR=<dir> scripts/memory-gate.sh cargo nextest run
  --workspace --no-run`); typed `Warmed`/`AlreadyWarm`/`GateTimeout`/
  `BuildFailed`.
- `wt teardown --path <p> [--force --reason <text>] [--delete-branch]
  [--pr <n>]` — the named guard list (branch, path, lease, tree,
  unpushed) evaluated twice over freshly collected facts, every guard's
  value logged; removal only after both evaluations pass.
- `wt prune [--apply]` — without `--apply` the table with the `pr_merged`
  sweep candidates marked (the doctor is never run for information
  alone); with `--apply` the doctor runs and the before/after tables
  render.
- `cache status` / `cache prune [--apply]` — the scheme-D target-dir
  table (branch marker, `du -sk` size, warmth markers, the surviving
  worktree, the doctor-class display mirror); `--apply` IS the doctor
  run — the harness adds no eviction code.
- `gates status` — both gate scripts' `--status` documents parsed into
  typed statuses; a status query never refuses and never acquires a
  lock.

Leases (`<harness home>/leases/<slug>.json`) are advisory to status and
binding to teardown: live = pid alive ∧ same `boot_id` ∧ same
`startticks` (#2210) — a stale lease never blocks teardown, and nothing
in the package steals or kills a live holder (#1110).

## The LLM layer, proposals and prompt assembly (chunk 7)

`harness llm probe · plan propose · prompt build · prompt parse-report`
over `src/harness/llm/`, `planning/`, `prompts/` and
`dispatch/report_block.py`. **P10 shapes the layer**: the harness never
holds or sends the z.ai Coding Plan key — a GLM call runs inside a
supported tool (`opencode run` / `zcode-cli`) with that tool's own
credentials, and the stdlib HTTP backend (the local LMStudio server or a
pay-as-you-go key) refuses a Coding Plan endpoint *by construction*
(`CodingPlanEndpointRefused` at client construction and config load, so
no transport object ever exists for one). The provider file
`<harness home>/config.toml` is the whole llm seam (`llm/providers.py`);
`key_file`, when configured, must exist with mode 0600 and its content
is never logged. Its optional `[roster]` table overrides a stage kind's
reasoning variant on this machine — `planner`/`implementer`/`reviewer`/
`fixer` = a `--variant` name — and nothing else: the model and the
agent file stay the committed roster's (`harness/config.py: ROSTER`,
the operator's ruling), and a kind the roster does not know is
`ConfigInvalid` at load (#2518: a model whose `high` bursts end turns
empty is lowered locally, not by editing the ruling).

When a forward stage agent dies a classified opencode death (`output_cap`
— last `step-finish` carrying `reason: "length"` — or `provider` — a
trailing retryable or `Provider*` error event) before writing its
hand-off report block, the walk evaluates the trigger before
verification (so a died stage never runs the package gates) and re-spawns
it fresh on the untouched lane up to `STAGE_RETRY_MAX` (2) times per
stage and walk, pausing `STAGE_RETRY_DELAY_SECONDS` (60 s) through the
injected sleeper and carrying the `STAGE_RETRY` prompt part (plus
`LANDED_STATE` when the stage landed). Every retry decision logs one
`NOTE` event with `verb: "dispatch.stage_retry"` (`outcome: "respawn"`
or `"exhausted"`); exhaustion fails typed with
`error_reason: "agent_death:<kind>"` (`agent_death:output_cap` or
`agent_death:provider`), and re-entry is `dispatch run --from <state>`,
which starts the walk-local retry count afresh and clears `error_reason`
via `force_state` (#2514, #2517).

Its optional `[opencode]` table is the stage runner's two provider-side
levers (2027-01-02, #2514/#2515/#2518), each unset by default — opencode
runs its own defaults and the child's environment overlay is empty:

```toml
[opencode]
output_token_max = 65536          # OPENCODE_EXPERIMENTAL_OUTPUT_TOKEN_MAX
header_timeout_seconds = 900      # OPENCODE_CONFIG_CONTENT: headerTimeout
chunk_timeout_seconds = 900       # OPENCODE_CONFIG_CONTENT: chunkTimeout
```

- `output_token_max` — opencode clamps every model's output to its own
  hard-coded 32 000 tokens whatever the catalog says
  (`OUTPUT_TOKEN_MAX`, `packages/opencode/src/provider/transform.ts` at
  1.18.32), and a stage agent whose interleaved reasoning reaches the
  clamp ends its turn with `finish: "length"` and no text (the #2518
  death). A higher value gives the reasoning room (z.ai's GLM models
  allow 128k); the cost is that a runaway deliberation then runs longer
  instead of failing fast — experiment with the value, the deaths are
  counted in `harness log show` (`agent.exit`/`verify:ReportMissing`).
- `header_timeout_seconds` / `chunk_timeout_seconds` — opencode waits
  300 s for the response headers and 300 s between stream chunks; a
  planner whose context reached ~185k tokens stopped getting a first
  byte inside that (#2515). The harness passes them as the spawn's own
  provider's options (the `<provider>/<model>` of the roster entry), in
  milliseconds, through `OPENCODE_CONFIG_CONTENT` (opencode's inline
  config, merged after every file). The flip side: a truly stuck request
  blocks for the configured time instead of five minutes.

Unknown keys, non-integers and values below the floors (1 000 tokens,
1 s) are `ConfigInvalid` at load, exit 5.

- `llm probe` — the capability evidence: one row per backend × model ×
  rung with the exact request body (HTTP rungs) or the exact argv
  (runner rows), the observed status, extractability, usage fields and
  latency; an unreachable provider is a typed `unavailable` row, exit 2
  when nothing verified (pending — never a red). The report lands under
  `.artifacts/reports/`.
- `plan propose` — the ranked dossier over the local cache, one
  `ask_typed` call (bounded: `MAX_ATTEMPTS = 4`, violations fed back
  verbatim), then the `.json` envelope and the `.md` table with numbered
  ruling questions. A proposal is an input to the operator's acceptance
  — a `-dispatch-plan` basename is Usage-refused before anything runs,
  and the verb's signature cannot call a write verb (no `GhClient`
  parameter).
- `prompt build --plan <p> --chunk <n> --stage <n>` — the assembled
  stage prompt: the discipline template (the single source, its `[src:]`
  citations resolution-tested) + the chunk prompt byte-for-byte + the
  dynamic sections (`<<<EVIDENCE`/`EVIDENCE>>>` and the
  `LANDED_STATE`/`FAILURE_BUNDLE` twins); `--log` appends a `note`
  event. Pure text composition — nothing is spawned (chunk 8).
- `prompt parse-report --file <f>` — the stage hand-off block parser:
  the last fenced `yaml` block must carry the `harness_stage_report`
  mapping; a missing or malformed block is the typed
  `ReportMissing`/`ReportMalformed` finding, never a crash. Tested
  against the real blocks of chunks 1–6 (byte-identical fixtures) and a
  malformed corpus; total over arbitrary text.

Exit codes: `probe` 0 any verified row / 2 all unavailable; `propose` 0
written / 3 no provider configured / 4 usage (including the
dispatch-plan name) / 5 `Rejected`; `build` 0 / 3 unknown chunk-stage /
4 usage / 5 unreadable plan; `parse-report` 0 valid / 1 finding / 4
missing file.

`pyyaml` is the package's single runtime dependency (the hand-off block
is YAML); the HTTP backend is stdlib `urllib`.

## Enforcement (chunk 11, rulings Q5 and Q9)

From the cutover, stage sessions rooted in this checkout lose `gh`, a
bare `cargo`, and `git push`:

- **ZCode**: the committed workspace hook (`.zcode/config.json`,
  force-added past the `.gitignore` `.zcode/` rule) runs
  `uv run --directory harness harness enforce check` on every `Bash`
  tool call (`PreToolUse`, matcher exactly `Bash`). A command whose
  invoked program is `gh`, `cargo`, or `git push` is denied with exit
  2; everything else — every `harness …` verb, `uv run …`, `git
  status`/`commit`, the gate wrappers (`scripts/memory-gate.sh cargo
  …`) — exits 0. A line that merely mentions those words is allowed:
  the classifier decides on the INVOKED program, never a substring
  scan. Recorded coverage limits (backlog #2454): command substitution
  `$(…)`, `sudo`, process substitution and leading redirects are not
  expanded. The decision table is pinned row by row in
  `tests/test_enforce_classify.py`.
- **opencode**: the harness roster agents
  (`.opencode/agents/harness-*.md`) carry the same policy as the
  classic `permission.bash` map — the form opencode 1.18.32 reads:
  `"*": allow` first, then `deny` for `gh *`, `cargo *` and
  `git push *` (last match wins, so ordering is load-bearing). The V2
  `permissions:` list in agent frontmatter is ignored by 1.18.32 —
  carrying it resolves the agent to the built-in permission set with
  no `bash` entries at all (#2477). Verify live: `opencode debug agent
  harness-implementer` from the repository root lists the four `bash`
  entries in order, and a one-shot
  `opencode run --format json --agent harness-implementer --model
  zai-coding-plan/glm-5.3-flash --variant high --dir <scratch> "…"`
  refuses `gh --version` and `cargo --version` while `git --version`
  runs. Measured limitation (#2455): the matcher is a literal prefix
  match on the command string — `FOO=1 gh --version`,
  `/usr/bin/gh --version`, `env gh --version`,
  `bash -c "gh --version"`, `sh -c "cargo --version"` and
  `git -C . push --dry-run` all run; only the plain spellings are
  refused. Under opencode the rules are a guardrail against the
  plainest accidents; the ZCode classifier covers env-prefixed and
  path-qualified spellings, and the shell-wrapped spellings stay in
  #2454's class.
- **Never `ask` under opencode**: a headless `opencode run` auto-rejects
  every permission ask, and under 1.18.32 a rejected ask ends the whole
  session — exit 0, no final text, the harness sees an empty hand-off
  (#2488; measured: one outside `read` left 3 events and nothing after
  it). Every roster rule is therefore an explicit `allow` or `deny`,
  and the built-in default that is `ask` and reachable from a lane —
  `external_directory` — is settled in the same classic map: `"*":
  deny` first, then `"/var/tmp/*": allow` (the discipline's scratch
  dir). Order is load-bearing here as in the bash map: opencode takes
  the last matching rule and `"*"` matches everything. The permission
  covers every path a tool call names outside the lane — file tools and
  bash commands alike, a redirect into scratch included — so with the
  deny first, any other outside path is an ordinary tool error the
  agent can work around (measured: a nested `/var/tmp` read and a
  two-deep redirect pass, `/etc/os-release` is refused and the session
  continues). `opencode debug agent harness-planner` lists the two
  `external_directory` rules after the built-in `ask`; the remaining
  asks (`doom_loop`, `read *.env`) are opencode's and stay.
- **Fail-open posture**: a payload the verb cannot parse exits 5
  (could-not-check), and ZCode's default `onError: allow` lets the
  call through — enforcement is a guardrail against accidents, not an
  adversarial boundary; "could not check" is never conflated with red.
  An absent `uv` rides the same path.
- **Trust (operator step, once)**: a workspace hook is untrusted by
  default; until the grant it silently does not run. Grant it with
  `zcode hooks trust review --workspace <repo> --json` then
  `zcode hooks trust grant --workspace <repo> --hook-digest <sha>`;
  any later edit of `.zcode/config.json` re-binds the digest and needs
  a re-grant.
- **The dispatcher is under the hook too** (no exemption exists): its
  duties all have harness verbs (`pr wait`, `pr merge`, `dispatch
  finish`, the `issue` verbs), whose Bash spellings invoke
  `uv`/`harness` and classify allowed.

## Development

The dev-side gates, from `harness/` (CI's `Harness lint` / `Harness
tests` steps are the oracle; the policy is
`docs/testing_strategy.org` §16):

```sh
uv run ruff check .
uv run ruff format --check .
uv run mypy .
uv run pytest .
```

Tests never touch the network (`gh` and the LLM are fakes; git is real
only in throwaway fixture repositories), never sleep, and assert typed
outcomes — the human tables are pinned byte-for-byte by
`tests/goldens/` (fixed ids/shas and fixed fixture paths in the
fixtures).
