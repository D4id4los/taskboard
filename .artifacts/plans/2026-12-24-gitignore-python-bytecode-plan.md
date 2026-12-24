# [Plan] gitignore Python bytecode directories (#2349) — dispatch plan

- Date: 2026-12-24
- Kind: dispatch plan — three-stage agent prompts (planning →
  implementation → review) for the one chunk of issue #2349
  (repository hygiene). No code in this commit.
- Origin: issue #2349 (filed 2026-12-24 from the #2310 chunk
  verification; labels `backlog` `dx` `p3` `effort:low`
  `scope:existing`). The #2310 plan (branch
  `fix/layout-review-q1-single-component-lines-2026-12-23`, plan file
  `.artifacts/plans/2026-12-23-layout-review-q1-single-component-lines-plan.md`,
  §10) names the byte-compiling gate.
- Status: READY — one chunk, dispatchable now. Nothing deferred.

## 1. Premises (measured 2026-12-24, worktree at `origin/main` = `cd16b4d4e`)

- **P1 — no Python entry in `.gitignore`.** The root `.gitignore`
  (47 lines, read in full) covers Rust builds, coverage, mutants,
  secrets, config, SQLite, insta, Editors/OS and org exports — no
  `__pycache__/`, no `*.pyc`. `git check-ignore -q
  scripts/__pycache__/x.pyc; echo exit=$?` → `exit=1`; no tracked
  `.py` is ignored either.
- **P2 — fifteen tracked `.py` files in exactly two directories**
  (`git ls-files '*.py'`): `scripts/` (8) and
  `.artifacts/reports/2026-12-07-subagent-timing-scripts/` (7). An
  unanchored `__pycache__/` rule covers both at any depth and any
  future script location. No tracked `.pyc`/`__pycache__` path exists
  (`git ls-files '*.pyc' '*__pycache__*'` → empty), so a new rule
  shadows nothing. The only nested `.gitignore` is
  `.artifacts/.gitignore` (Emacs backups, #851) — no interaction.
- **P3 — the byte-compiling spellings named in the tree.**
  `git grep -n "py_compile\|python -m compileall\|PYTHONPYCACHEPREFIX"`:
  **zero matches outside `.artifacts/`** (no code, script, doc, test
  or `.github/` file names one), **36 matching lines in 7 files, all
  under `.artifacts/plans/`** (4/6/5/7/5/5/4: modal-mask,
  chip-scale-solids, em-estimator, q1-subscale-posture,
  swatch-chip-as-line, swatch-ink-sampler, peel-multilevel-aa) —
  historical chunk records, not this chunk's to edit. The #2310 plan
  itself (PR #2353, OPEN at measurement, `mergeStateStatus BLOCKED`)
  carries `python3 -m py_compile scripts/layout_review.py` in its §10
  gates (branch copy lines 587 and 804); that plan is not yet tracked
  on `origin/main`.
- **P4 — nothing relies on in-tree bytecode.** (a)
  `git grep -n "__pycache__\|PYTHONDONTWRITEBYTECODE\|dont_write_bytecode\|\.pyc" -- ':!.artifacts'`
  → zero matches. (b) No tracked script imports another: the
  non-stdlib imports across `scripts/*.py` are site-packages only
  (`yaml` check-workflows.py:55; `numpy`/`PIL` layout_review.py:67–68;
  the suspect hit at layout_review.py:1383 is a docstring line), and
  Python never caches the `__main__` script itself — even
  `python3 scripts/layout_review.py` without `-B` writes nothing
  in-tree. (c) The two live Python invocations outside `.artifacts/`
  already use `-B` (`.github/workflows/ci.yml:128` — the corpus-oracle
  self-test — and `tests/scripts/mutation-accepted-carry-test.sh:72`).
  The only tree-dirtying spelling is an explicit
  `py_compile`/`compileall` against a tracked path — exactly the gate
  spelling the plans name.
- **P5 — reproduction, quoted.** On the clean-at-`cd16b4d4e` tree
  (status showing only this plan stub):
  `python3 -m py_compile scripts/layout_review.py` exits 0 and creates
  `scripts/__pycache__/layout_review.cpython-314.pyc` (Python 3.14.4);
  `git status --short` then prints `?? scripts/__pycache__/`;
  `git check-ignore -q scripts/__pycache__/x.pyc` exits 1 (RED). After
  `rm -rf scripts/__pycache__` the status is clean again and
  `find . -name "__pycache__" -not -path "./target/*"` is empty — the
  lane was left with no bytecode.

## 2. Needs a ruling

Tool policy (what the repository ignores; whether gate spellings
change) — the operator's to decide. **Nothing a user of the app can
see changes under any option: repository hygiene only.** Under the
operator's standing authorisation (2026-12-23, AGENT-RULES.md "Design
questions are not yours"), the dispatcher may take the recommended
option and record it on #2349.

- **Option A (RECOMMENDED): ignore the bytecode in `.gitignore`; keep
  every gate spelling as it is.** Append one new section:

  ```gitignore
  # Python bytecode (py_compile gates and stray compiler output)
  __pycache__/
  *.pyc
  ```

  Grounds: the conventional fix; covers both measured script
  directories and any future one, at any depth; `*.pyc` also covers
  stray output that skips the directory layout (`compileall -b`,
  editor tooling); zero dependence on wrapper discipline — ad-hoc
  invocations, old plan-record spellings and future chunks stay
  harmless. The issue's "re-spell the gates that name py_compile"
  clause is **not needed** under A: the gate remains a valid syntax
  check whose byproduct becomes ignored (P3, P4). Trade-off: the
  `.pyc` files are still written to disk (a few KB) — only
  `git status` is silent.
- **Option B: scratch-location convention** (`PYTHONPYCACHEPREFIX`
  exported by the gate wrappers), gate spellings left alone. Grounds:
  keeps the filesystem tree byte-clean (nothing written in-tree).
  Trade-offs: depends on EVERY invocation going through a wrapper —
  an ad-hoc `py_compile`, or any invocation following an old plan
  record, still dirties the tree; touches more files (wrappers/docs)
  for the same visible outcome.
- **Option C: both.** Belt and braces; B's unique benefit (no `.pyc`
  on disk) is required nowhere and its wrapper dependency remains.
  Not recommended.

## 3. Allowed diff (the exact file set — nothing else)

- **Stage 1 (this commit)**: this plan file
  (`.artifacts/plans/2026-12-24-gitignore-python-bytecode-plan.md`).
- **Stage 2**: `.gitignore` only — the §2 Option A section (comment +
  `__pycache__/` + `*.pyc`) appended at the end of the file. Nothing
  else: no script, no doc, no CI workflow, no `.artifacts/` record, no
  test file, no gate re-spelling anywhere.
- **Stage 3**: fixes amend the same files; the PR adds nothing else.
- Explicit non-goals: editing the 36 `.artifacts/plans/` record lines
  (P3); re-spelling any gate (§2 — not needed under A); any `python3`
  invocation change (P4: already `-B` or non-dirtying); a Rust- or
  CI-side test asserting the ignore rule (git's own semantics; §4's
  commands are the oracle).

## 4. Proof protocol (RED-first, command-level)

- **RED** (unmodified tree, before stage 2's edit) [both measured, P5]:
  1. `git check-ignore -q scripts/__pycache__/x.pyc; echo exit=$?` →
     `exit=1` (path not ignored).
  2. `python3 -m py_compile scripts/layout_review.py && git status
     --short` → prints `?? scripts/__pycache__/` (tree dirtied).
- **GREEN** (after the `.gitignore` edit, before the commit):
  1. The same check-ignore command → `exit=0`.
  2. `git check-ignore -v scripts/__pycache__/x.pyc` names the new
     rule line (proves which rule matched).
  3. The same byte-compile → `git status --short` clean of the
     bytecode line (empty once the chunk's own files are committed).
- **Hygiene, both stages, always**: after any byte-compiling
  invocation run `rm -rf scripts/__pycache__` and confirm
  `find . -name "__pycache__" -not -path "./target/*"` is empty — the
  ignore rule makes git silent, not the disk clean. **Stage 2 must
  leave no bytecode directory in the lane.**
- **Bite-proof**: removing the "Python bytecode" section from
  `.gitignore` re-reddens both RED commands. No test file exists to
  bite — the repository rule lives in `.gitignore`; §4's commands are
  its oracle.

## 5. Gates (a `.gitignore`-only chunk)

**No Rust byte changes** — cargo-side suites are not this chunk's
local gates; CI's jobs are the oracle.

- **Pre-commit hook** (automatic on the commit; never `--no-verify`):
  a diff with no Rust-relevant path takes the docs-only clippy mode
  per #2211 — and this lane's target dir has never built, so the
  hook's clippy step skips by design.
- `scripts/memory-gate.sh --preflight cargo fmt --all -- --check`
  (compiles nothing → preflight mode per AGENT-RULES.md).
- **NOT this chunk's gates**: nextest, clippy, doc tests, cargo deny
  (CI runs them authoritatively on the PR), the coverage trio (never
  locally — CI's Code Coverage job is the oracle), cargo mutants
  (never in stage 2/3 — operator ruling 2026-12-16), the SonarCloud
  duplication gate (analyses `.rs` only; no `.rs` bytes staged —
  stage 3 names it in the PR body's gate list as not applicable with
  this reason).

## 6. Merge class and completion bookkeeping

- **Merge class**: internal-only, merged on green — the operator's
  standing authorisation of 2026-12-23 lets the dispatcher record the
  §2 ruling on the issue.
- **PR body**: `Closes #2349` — the ONLY close-keyword line. Related,
  untouched by this PR: #2310 (its plan's §10 names the py_compile
  gate this chunk leaves untouched; PR #2353 carries it).
- **Deliberately not dispatched**: the 36 `.artifacts/plans/` record
  lines naming byte-compiling spellings (P3) are historical chunk
  records, never edited by this chunk.
- **Commit subjects**: stage 1 `docs(plan): ignore Python bytecode
  directories (#2349)`; stage 2 `chore(gitignore): ignore Python
  bytecode directories (#2349)`. Each commit stands alone
  (rebase-merge hygiene).

## 7. Stage prompts

**Prompt 7.1 (implementation — stage 2):**

```text
You are the stage-2 IMPLEMENTATION agent for the gitignore-python-bytecode chunk (issue #2349, branch chore/gitignore-python-bytecode-2026-12-24) in the taskboard repo. Worktree: /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-chore-gitignore-python-bytecode-2026-12-24 (recreate it on that branch if missing; if the branch's PR already landed, use <branch>-v2 per AGENTS §8 — never reuse a landed branch name). THE CWD TRAP: your shell resets its cwd on EVERY command — start every command with cd <that worktree> && . NEVER read or measure in /home/viktoria/src/taskboard (a stale checkout with stale scripts); never enter or modify another worktree.

1. Read AGENTS.md, docs/agent_dispatch.org, /var/tmp/tbdisp-verify/AGENT-RULES.md, and the stage-1 plan .artifacts/plans/2026-12-24-gitignore-python-bytecode-plan.md (its §§1–6 are binding; §2 carries the ruling the dispatcher records on #2349).
2. Allowed diff (plan §3): .gitignore ONLY — append the "Python bytecode" section per plan §2 Option A (comment line, __pycache__/, *.pyc) at the end of the file. Nothing else: no script, no doc, no CI workflow, no .artifacts/ record, no test file, no gate re-spelling.
3. Proof protocol (plan §4), RED first on the unmodified tree: git check-ignore -q scripts/__pycache__/x.pyc; echo exit=$? must print exit=1, and python3 -m py_compile scripts/layout_review.py && git status --short must print ?? scripts/__pycache__/. Then edit .gitignore; GREEN: the same check-ignore command prints exit=0, git check-ignore -v names the new rule, and the byte-compile leaves git status --short clean of the bytecode line. Quote the RED and GREEN runs for the commit body.
4. LEAVE NO BYTECODE (plan §4 hygiene): after every byte-compiling invocation run rm -rf scripts/__pycache__ and confirm find . -name "__pycache__" -not -path "./target/*" is empty. The ignore rule makes git silent, not the disk clean; the lane must hold no bytecode directory when you report.
5. Gates (plan §5): the pre-commit hook (automatic; never --no-verify — the .gitignore-only diff takes the docs-only clippy mode per #2211) and scripts/memory-gate.sh --preflight cargo fmt --all -- --check. NO other cargo command: no nextest, no clippy, no doc tests, no cargo deny, never the coverage trio (CI's Code Coverage job is the oracle), never cargo mutants (operator ruling 2026-12-16).
6. Commit exactly one commit: chore(gitignore): ignore Python bytecode directories (#2349), body recording the RED/GREEN quotes and the removal proof. NEVER git commit --amend with an empty index (the hook's clippy admission would fall back to a cold workspace clippy build); amend/reword only with the change staged. Before committing: grep MemAvailable /proc/meminfo must be >= 16000000 kB.
7. No push, no PR — shipping is stage 3's last task. Never push to or merge main.
8. Backlog issues: open/comment on backlog: GitHub issues autonomously for any out-of-scope finding (AGENTS §7 standing authorization) — "no push" never means "no issues"; list the issue numbers in your report.

LONG-COMMAND DISCIPLINE (binding, verbatim): a subagent is killed after ~600s without observable activity — any command expected over ~5 minutes runs backgrounded with short interleaved polls and useful work between polls; commit all landed work BEFORE any wait. Gate-lock contention: never block — commit, report "gate deferred: lock held by <holder>", end the stage. Every cargo invocation routes through scripts/memory-gate.sh (preflight for the fmt check). Poll waits with a background until-loop; no foreground sleeps of 25 s or more. BACKGROUND HYGIENE (binding): stop only background commands YOU started, by the task id or PID your own tool call returned; never kill by a command pattern — the dispatcher's tbdisp-* landing chains and other agents' commands run on this box.

Report: per-gate results, the RED/GREEN quotes, the no-bytecode confirmation, any deviation from the plan and why.
```

**Prompt 7.2 (review — stage 3):**

```text
You are the stage-3 REVIEW agent for the gitignore-python-bytecode chunk (issue #2349, branch chore/gitignore-python-bytecode-2026-12-24) in the taskboard repo. Your scope ends at PR-open: the dispatcher owns gh pr checks --watch, the mergeStateStatus CLEAN verification, teardown, and at-merge issue closures. Worktree: /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-chore-gitignore-python-bytecode-2026-12-24. THE CWD TRAP: your shell resets its cwd on EVERY command — start every command with cd <that worktree> && . NEVER read or measure in /home/viktoria/src/taskboard (a stale checkout with stale scripts); never enter or modify another worktree.

1. Read AGENTS.md, docs/agent_dispatch.org, /var/tmp/tbdisp-verify/AGENT-RULES.md, and the stage-1 plan .artifacts/plans/2026-12-24-gitignore-python-bytecode-plan.md (§§1–6; the §2 ruling is recorded on #2349). Then review the full branch diff versus the post-rebase base (git diff origin/main...HEAD).
2. Begin by rebasing onto main: git fetch origin --prune, rebase the branch onto origin/main (AGENTS §8's rebase dance — drop already-merged duplicate commits; resolve only real conflicts), push --force-with-lease if the rebase rewrote history.
3. Diff shape (the chunk's specific traps): the diff is EXACTLY .gitignore plus the plan file. Inside .gitignore: one new "Python bytecode" section (comment, __pycache__/, *.pyc) appended at the end — no reordering, no deletion, no whitespace churn in untouched lines. Verify tracked .py files are NOT newly ignored (git check-ignore scripts/layout_review.py .artifacts/reports/2026-12-07-subagent-timing-scripts/active.py exits 1 for both) and the file's negation blocks still hold (git check-ignore .artifacts/templates/mockup-sheet.html exits 1). No gate spelling was re-spelled anywhere (Option A keeps the py_compile spellings as they are); no .artifacts/ record line was edited. Any other path in the diff is a finding.
4. Re-run the proof yourself (plan §4): git check-ignore -q scripts/__pycache__/x.pyc exits 0 and -v names the new rule; python3 -m py_compile scripts/layout_review.py leaves git status --short clean of the bytecode line; then rm -rf scripts/__pycache__ — LEAVE NO BYTECODE in the lane, confirmed by find . -name "__pycache__" -not -path "./target/*" empty.
5. Gates (plan §5): the pre-commit hook on any amended commit (never --no-verify) and scripts/memory-gate.sh --preflight cargo fmt --all -- --check. NOT yours: nextest, clippy, doc tests, cargo deny, the coverage trio (CI's Code Coverage job is the oracle), cargo mutants (never — operator ruling 2026-12-16). The SonarCloud duplication gate is NOT APPLICABLE (analyses .rs only; no .rs bytes staged) — name it in the PR body's gate list with this reason.
6. Fix every issue directly on the branch (amend/reword the chunk's commits — no duplicate-subject fixups). NEVER git commit --amend with an empty index (the hook's clippy admission would fall back to a cold workspace clippy build); amend only with the fix staged. Before committing: grep MemAvailable /proc/meminfo must be >= 16000000 kB.
7. Ship: push the branch (git push --force-with-lease origin chore/gitignore-python-bytecode-2026-12-24), open the PR to main with gh: title matching the landed commit subject; body Closes #2349 (the ONLY close-keyword line) plus related-not-closed: #2310 (its plan names the py_compile gate this chunk leaves untouched). Do NOT watch CI — the dispatcher owns it.
8. Backlog issues: open/comment on backlog: GitHub issues autonomously for any out-of-scope finding (AGENTS §7 standing authorization) — "no push" never means "no issues"; list the issue numbers in your report.

LONG-COMMAND DISCIPLINE (binding, verbatim): a subagent is killed after ~600s without observable activity — any command expected over ~5 minutes runs backgrounded with short interleaved polls and useful work between polls; commit all landed work BEFORE any wait. Gate-lock contention: never block — commit, report "gate deferred: lock held by <holder>", end the stage. Every cargo invocation routes through scripts/memory-gate.sh (preflight for the fmt check). Poll waits with a background until-loop; no foreground sleeps of 25 s or more. BACKGROUND HYGIENE (binding): stop only background commands YOU started, by the task id or PID your own tool call returned; never kill by a command pattern — the dispatcher's tbdisp-* landing chains and other agents' commands run on this box.

Report: verdict, findings (diff shape + proof re-run), what you fixed, PR URL, the no-bytecode confirmation. Never merge; never touch main.
```
