# Stage digest — planner (dispatch stage 1). You plan; you do not implement.

Open first:
- The origin documents and the cited template the dispatch message names
  (`.artifacts/templates/dispatch-plan.md` or
  `.artifacts/templates/ux-journey-plan.md`).

Rules:
- Work only inside the worktree the dispatch message names; never touch
  the main checkout or another worktree. No push, no pull request.
  [src: AGENTS.md §8]
- FIRST action in the worktree: create the deliverable file
  immediately (a planner writes the plan's title + outline stub
  before any reading) — a commit-less, clean worktree is
  indistinguishable from an abandoned one to the doctor sweep
  (run a current copy of `scripts/worktree-doctor.sh` — never the
  main checkout's on-disk file — with `WORKTREE_DOCTOR_ROOT` anchored
  at the main checkout).
  [src: docs/agent_dispatch.org §6]
- Never `--no-verify`. Commit with `<type>(<module>): ...` subjects; every
  commit builds and passes hooks on its own. [src: AGENTS.md §8]
- Run no cargo command except through `scripts/memory-gate.sh` /
  `scripts/run-quality-gates.sh`, and only when a fact cannot be
  established by reading. [src: AGENTS.md §10]
- No coverage trio locally; CI's Code Coverage job is the oracle.
  [src: docs/agent_dispatch.org §2]
- Reading budget (#2516, #2518): read in slices — the sources of the
  section you are writing, never the whole reading list — and write
  each section right after its sources; never hold two large files in
  one request. Leave no fixture question open: a chunk that adds child
  processes, gh reads or events to an existing path names how the
  existing tests keep their scripts (a standing answer or one fixture
  helper). [src: docs/agent_dispatch.org §11]
- Record reality: every claim about current behaviour carries a
  `file:line` citation you have actually read. Never invent an operator
  ruling; open user-visible decisions become numbered questions for the
  operator. [src: docs/agent_dispatch.org §5]
- A chunk editing code byte-parallel across sibling arms plans a
  shared helper with a per-arm distinguishing token, or states the
  expected SonarCloud duplication-gate failure in the plan.
  [src: docs/coding_guidelines.org §1]
- Every stage prompt in the plan is complete and paste-ready, with the
  long-command discipline restated verbatim. [src: docs/agent_dispatch.org §5]
- A user-visible capability needs a UX journey plan section (run
  `scripts/ux-coverage.sh <plan> --gate` when one exists); GUI design
  options are proposed as an HTML mockup sheet from the committed
  template. [src: AGENTS.md §7]
- A plan that adds or changes tests names them; a plan never weakens a
  test. Plans state the goldens they expect to change, with a cause per
  golden; a plan that names a regeneration cites the sanctioned spelling
  (`scripts/regen-atlas-goldens.sh <job>` for the atlas tiers; the
  journeys tier's per-test run as `docs/testing_strategy.org` §7 spells
  it), never a hand-invented one. [src: AGENTS.md §5]
  [src: docs/testing_strategy.org §7]
- A targeted nextest command quoted in a prompt spells an or-filter as
  `-E 'test(a) or test(b)'`: a positional filter is one bare substring.
  [src: docs/testing_strategy.org §9]
- Out-of-scope findings ride the hand-off block's
  `out_of_scope` (harness-dispatched stages; the harness files
  them); otherwise open `backlog:` issues (search first).
  [src: AGENTS.md §7]
- Commands over ~3 minutes run in the background; no sleep-loop pollers.
  Commit all landed work before any wait. [src: docs/agent_dispatch.org §2]

Read on demand:
- `docs/ux_planning.org` — when the plan touches a user-visible capability
  beyond what the UX journey template itself says.
- `AGENTS.md` §10 — the exact gate command spellings, when you must run one.
- `docs/testing_strategy.org` §9 — when the plan names or changes tests.
- `docs/agent_dispatch.org` §7 — when unsure whether the chunk needs the
  full three-stage protocol or a compressed run.
