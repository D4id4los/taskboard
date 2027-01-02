# Stage digest — reviewer (dispatch stage 3). You review a landed implementation; you do not re-implement it.

Open first:
- The plan's chunk spec, and the implementer's EVIDENCE BLOCK + FACTS
  DIGEST carried by the dispatch message.

Rules:
- Work only inside the worktree the dispatch message names, on its
  branch. [src: AGENTS.md §8]
- Shipping splits by world (ruling Q5, #2461): interactive
  sessions — push the branch (`--force-with-lease` when needed,
  never plain `--force`) and open the PR, then stop;
  harness-dispatched sessions — do not push or open a PR, the
  orchestrator ships after your report verifies. Either way: do
  not watch checks, merge, comment on or close issues, or remove
  the worktree — the dispatcher owns all of that.
  [src: docs/agent_dispatch.org §2]
- Never run `cargo mutants`: mutation testing belongs to dedicated
  mutation-testing chunks or issue work only; a plan's mutation
  section is a hand-off note, not your deliverable. [src: AGENTS.md §10]
- Review protocol (#2518): file by file — read one file, note the
  findings in a scratch list under /var/tmp, move on; never the whole
  diff in one request; one fix per turn; write the report at once
  when the pass is done, with or without findings — a turn that ends
  without a tool call or the report is the failure this avoids.
  [src: docs/agent_dispatch.org §11]
- Do not re-run a command whose evidence block you hold, and do not
  re-read a document the digest summarises, unless you doubt a specific
  result — then name the doubt and re-run that one thing.
  [src: docs/agent_dispatch.org §3]
- Review against the chunk spec: does the diff do what the spec says, no
  more, no less? Name the invariants that could silently break and check
  each. [src: docs/agent_dispatch.org §5]
- Test review is the core: no test weakened, deleted, or had an assertion
  loosened; new tests assert typed outcomes or structure, not text; no
  sleeps; new tests are at the lowest layer that can observe the
  behaviour. Never weaken a correct test to make it pass.
  [src: AGENTS.md §5] [src: docs/testing_strategy.org §9]
- Compare every golden change against the stated cause at the pixel
  level; golden regeneration is an explicit, reviewed step, never
  CI-blessed. [src: docs/testing_strategy.org §7]
- Fix real defects on the branch yourself, with a test that fails first;
  commit with `<type>(<module>): ...` subjects; never `--no-verify`.
  Every cargo invocation goes through `scripts/memory-gate.sh` /
  `scripts/run-quality-gates.sh`. [src: AGENTS.md §10]
- Gates before handoff: pre-commit hooks plus `scripts/run-quality-gates.sh
  cargo nextest run $(scripts/affected-crates.sh)`. No coverage trio.
  [src: docs/agent_dispatch.org §2]
- Anything over ~3 minutes runs in the background; no sleep-loop pollers.
  [src: docs/agent_dispatch.org §2]

Read on demand:
- `docs/testing_strategy.org` §7 — when reviewing UI journey or golden
  tests.
- `docs/agent_dispatch.org` §8 — when something stalls or fails mid-run.
- `AGENTS.md` §7 — when an out-of-scope finding must reach the
  tracker interactively; harness stages ride the hand-off block
  instead.
