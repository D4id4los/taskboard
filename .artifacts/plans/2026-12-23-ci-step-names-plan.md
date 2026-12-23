# Plan — Two CI step names lose the " #" that truncated them (chunk #2245)

*Chunk class:* tiny CI-configuration-only, run **compressed**
(`docs/agent_dispatch.org` §7): the dispatcher acts as planner and
implementer — this plan committed first, the edit, the gates named below,
then the PR. One coherent edit in one file; nothing a user of the app can
see.

Issue: https://github.com/D4id4los/taskboard/issues/2245

## Premises (measured on origin/main @ 8a93bf642)

1. In `.github/workflows/ci.yml`'s lint job two step names carry a ` #`:
   `Install python3-numpy + python3-pil (probe + #1671 retry)` (line 106)
   and `Install python3-yaml (probe + #1671 retry)` (line 167). YAML
   starts a comment at an unquoted ` #`, so a parser sees
   `Install python3-numpy + python3-pil (probe +` and
   `Install python3-yaml (probe +` (PyYAML on this tree); GitHub's
   Actions UI shows the same cut-off names. A grep for
   `^\s+- name: .* #` over the file finds exactly these two.
2. `scripts/check-workflows.py` has no step-name rule, so nothing flags
   it. The steps themselves run; this is a naming and visibility defect
   only.
3. The third such name (`Install shellcheck (#1671 retry)`) left the
   file with PR #2247 (decision 18), whose pinned install step shows the
   shape used here.

## Decisions

- **D1 — rename both to `#`-free names** — `Install python3-numpy +
  python3-pil (probe, with retry)` and `Install python3-yaml (probe,
  with retry)` — and carry the `#1671` discipline token into each step's
  comment (one added comment line).
- **D2 — no new linter rule in this chunk.** A "no ` #` inside a step
  name" rule in `scripts/check-workflows.py` would change what CI's
  workflow lint rejects — a tool-policy decision, which a compressed
  chunk never takes. It is filed as its own backlog issue for the
  operator.

## Allowed diff

`.github/workflows/ci.yml` — two step names and two comment lines. Plus
this plan file.

## Proof

Before: PyYAML parses both names truncated (quoted above). After: both
parse in full, and a grep for `^\s+- name: .* #` over the file finds
zero. `python3 scripts/check-workflows.py` clean and
`python3 scripts/check-workflows.py --self-test` ALL PASS — CI's own
workflow gate.

## Gates (a compressed chunk)

`check-workflows.py` and its self-test; fmt and deny in the memory gate's
preflight mode; the hook's clippy skips a commit with no Rust-relevant
path in a never-built lane (#2211). The workspace suite is not run
locally (no Rust byte); CI's Test Execution job is the oracle. The PR's
own lint job proves that the renamed steps still run.

## Merge class

On green (CI configuration only). `Closes #2245`.
