# Plan — CI's Shellcheck step comment names the dev-side hook's real posture (#2331)

*Chunk class:* tiny workflow-comment-only, run **compressed**
(`docs/agent_dispatch.org` §7): the dispatcher acts as planner and
implementer — this plan is committed first, then the edit, the gates
named below, then the PR. Nothing a user of the app can see, and no
step's `run:` block changes.

Issue: https://github.com/D4id4los/taskboard/issues/2331

## Premises (measured on origin/main @ ae0035efd)

1. The comment of the step `Shellcheck (scripts + git hooks)`
   (`.github/workflows/ci.yml:151`) opens at `:152-154` with: "The
   authoritative shellcheck run (#1676): the dev-side pre-commit run is
   best-effort (skipped when the linter is not installed), so a red
   script must not sit unnoticed."
2. The hook's real posture since #2243 (decision 22) is written at
   `.githooks/pre-commit:40-55` and decided at `:77-89`: the hook runs
   the SAME pinned wheel CI installs, through uvx; "findings abort the
   commit exactly as CI fails the job" (`:52-53`); it skips with a
   notice only when uvx is absent (`:88`) or when both the offline and
   the online probe failed — no network for the one-time fetch (`:85`);
   "a PATH shellcheck binary is never consulted" (`:53-55`).
3. The living documentation already says so: `docs/testing_strategy.org`
   §15, `:1077-1087`, amended by #2243 (its decision D5). The step's
   comment is the one stale copy: #2243's decision D2 kept CI's two
   pinned shellcheck steps byte-equal
   (`.artifacts/plans/2026-12-23-pre-commit-shellcheck-pin-plan.md:174`,
   its §10 non-goal 1 at `:716-718`) so that the chunk would not touch
   them, and filed the drift as #2331.
4. Nothing pins the sentence: `git grep -n 'skipped when the linter'`
   finds it at `ci.yml:153` only. The hook's fixture test
   (`tests/scripts/pre-commit-shellcheck-test.sh`) exercises the hook,
   not the workflow file.

## Decisions

- **D1** — the three stale comment lines are replaced by a wording that
  states the hook's posture in the documentation's own terms (§15;
  `.githooks/pre-commit:40-55`). "The authoritative shellcheck run"
  stays: the hook can skip on a machine without uvx or without network,
  which is the reason this step exists. The step's `name:` and `run:`
  blocks (`:151`, `:164-166`), the install step above (`:130-149`) and
  the fixture-test step (`:236-246`) are byte-equal before and after.
- **D2** — no linter. A check that compares a workflow comment with the
  hook's behaviour would be a new repository gate — a tool-policy
  decision a compressed chunk never takes (the line #2271's plan took
  for its templates).

## Allowed diff

`.github/workflows/ci.yml` (the comment lines of one step) and this
plan file.

## Proof

`git diff origin/main -- .github/workflows/ci.yml` shows comment lines
only — every added or removed line starts with whitespace and `#`.
`python3 -B scripts/check-workflows.py` prints clean for the 8
workflows and 3 composite actions, and its `--self-test` passes its 10
fixture suites (both measured on the unedited tree before the edit).

## Gates (a compressed chunk)

The workflow lint and its self-test on the edited file; the pre-commit
hooks on each commit (format check, the token lints, the pinned
ShellCheck lint over unchanged scripts). The hook's clippy step skips
both commits: no staged path is Rust-relevant and this lane's target
dir has never built (`scripts/commit-clippy-mode.sh`, #2211). The
workspace suite is not run locally — no Rust byte and no shell byte
change; CI's Test Execution job is the oracle. The chunk was made under
the operator's resource pause (2026-12-23), so no local clippy or
suite ran at any point.

## Merge class

On green — a comment in a workflow file. `Closes #2331`.
