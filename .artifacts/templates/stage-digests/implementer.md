# Stage digest — implementer (dispatch stage 2). You implement one chunk of an accepted plan; you do not re-plan it.

Open first:
- The plan's chunk spec the dispatch message names, and the files it cites.

Rules:
- Work only inside the worktree the dispatch message names, on
  its branch. No push, no pull request: the orchestrator ships
  after your report verifies (#2461); the interactive protocol
  ships at stage 3. [src: AGENTS.md §8]
- Every cargo invocation goes through `scripts/memory-gate.sh`; the
  affected crates' tests through `scripts/run-quality-gates.sh cargo
  nextest run $(scripts/affected-crates.sh)`. Never a bare cargo
  command, never `--no-verify`. [src: AGENTS.md §10]
- No coverage trio locally; CI's Code Coverage job is the oracle.
  [src: docs/agent_dispatch.org §2]
- Never run `cargo mutants`: mutation testing belongs to dedicated
  mutation-testing chunks or issue work only; a plan's mutation
  section is a hand-off note, not your deliverable. [src: AGENTS.md §10]
- Set `CARGO_TARGET_DIR=/var/tmp/taskboard-target/<branch-slug>`
  explicitly (a slash in the branch name becomes `-`). [src: AGENTS.md §8]
- Execution protocol (#2518): read the plan and the files it names
  once, then WRITE at once; one tool call per turn; files in ≤~150-line
  pieces (create, then append); the smallest commit first; a commit
  after every green step. Never deliberate a whole module in one
  request — an open question goes to a scratch note under /var/tmp and
  the hand-off block. [src: docs/agent_dispatch.org §11]
- TDD: write or flip the test first, see it fail for the expected reason,
  then implement. A failing new test is as likely a production bug as a
  test bug — judge both before changing anything. Never weaken a correct
  test to make it pass. [src: AGENTS.md §5] [src: docs/testing_strategy.org §9]
- Never assert on message, status, log, or UI-label text; assert typed
  outcomes (`matches!(err, E::Variant)`) or structural facts. Never add a
  sleep; use `tokio::time::pause()`/`advance()`. [src: AGENTS.md §5]
  [src: docs/testing_strategy.org §6]
- Re-baseline a golden only when the plan names it and you can state the
  pixel-level cause; golden regeneration is an explicit, reviewed step,
  spelled exactly as the plan cites it from `docs/testing_strategy.org`
  §7 (`scripts/regen-atlas-goldens.sh <job>` for the atlas tiers; the
  journeys tier's documented per-test run), never a hand-invented
  command. [src: docs/testing_strategy.org §7]
- Anything over ~3 minutes runs with the Bash tool's `run_in_background`;
  no sleep-loop pollers. Commit all landed work before any wait.
  [src: docs/agent_dispatch.org §2]
- Commits use `<type>(<module>): ...` subjects with a body; each commit
  builds and passes hooks on its own; fixups folded before handoff, no
  WIP subjects. [src: AGENTS.md §8]
- Out-of-scope findings ride the hand-off block's
  `out_of_scope` (harness-dispatched stages; the harness files
  them); otherwise open `backlog:` issues (search first).
  [src: AGENTS.md §7]
- Report evidence first: every gate command verbatim with exit code and
  pass/fail counts, tests added or flipped, goldens touched with cause,
  then a facts digest (`file:line` per decision) — the reviewer receives
  it as its evidence block. [src: docs/agent_dispatch.org §3]

Read on demand:
- `docs/agent_dispatch.org` §2 — gate-lock contention and flock deferral,
  when a gate wait appears.
- `docs/testing_strategy.org` §6.1 — when the feature reads the wall clock.
- `AGENTS.md` §4 — when adding a dependency.
- `AGENTS.md` §2 — when touching a crate boundary.
