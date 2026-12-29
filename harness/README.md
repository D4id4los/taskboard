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

### The `commit-msg` hook shim — DISABLED

`harness/hooks/commit-msg` is built and tested but **not installed**:
ruling Q9 is "not yet", so `.githooks/` is unchanged and the hook does
not run on commits. Its posture (pinned by the bash fixture test,
CI's "Commit-Msg Shim Fixture Test" step): a lint finding (exit 1)
blocks; uv absent or a lint that cannot run skips with a notice and
never blocks. Cutover — moving it into `.githooks/commit-msg` — is
chunk 11 (#2395).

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
outcomes — the two human tables are pinned byte-for-byte by
`tests/goldens/`.
