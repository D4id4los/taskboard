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
