# Branch-Keyed `CARGO_TARGET_DIR` (Scheme D) & CI Apt Retry Plan — 2026-11-30 (#1654, #1671)

Branch `chore/branch-target-dirs-and-apt-retry`, single PR targeting `main`,
standalone commits per concern. No user-visible application behaviour changes.
Compressed execution (planning + implementation + review in one stage, per
`docs/agent_dispatch.org` §7's latitude for build/CI infrastructure work);
gated at the end by `scripts/run-quality-gates.sh cargo nextest run --workspace`
(no full §10 coverage suite or `cargo mutants` inside the subagent).

## 1. Item 1 — #1654: Scheme D rollout (branch-keyed `CARGO_TARGET_DIR`)

Origin: #890 (2026-11-19 build-cache ruling, ACCEPTED —
`.artifacts/plans/2026-11-19-build-cache-ruling.md`,
`.artifacts/reports/2026-11-19-build-cache-evaluation-report.md`),
`.artifacts/reports/2026-11-29-ui-feedback-loop-approaches-report.md` §9, and
operator budget rulings of 2026-11-30 on issue #1654.

### 1.1 Binding operator rulings

- Per-branch target dir for agent worktrees:
  `CARGO_TARGET_DIR=/var/tmp/taskboard-target/<branch-slug>` (no sccache, no
  shared machine-wide target dir, no daemon). The branch dir survives worktree
  teardown so recreated worktrees resume warm.
- **Dual disk budget**: at most **100 GiB total** across per-branch target dirs
  **AND** disk free space on the target-dir filesystem must stay at or above
  **100 GiB** at all times (future-proofing against the disk filling from other
  sources; note that on this host `/var/tmp` lives on `/` while the repo lives
  on `/home/viktoria`, so the target-dir filesystem is measured independently
  from `$ROOT`). Whichever limit is hit first triggers eviction.
- **Automatic oldest-first eviction of landed branches**: when either limit is
  hit, `scripts/worktree-doctor.sh` automatically evicts landed-branch dirs
  (branch fully contained in `origin/main`) oldest first, without asking,
  stopping as soon as both limits are satisfied.
- **Non-landed dirs are never evicted automatically**: uncommitted or unpushed
  work may depend on them. If both limits cannot be met with landed dirs alone,
  the doctor stops and exits nonzero per the existing fail-closed resource-floor
  contract.
- **CI unchanged**: CI runners never export a per-branch `CARGO_TARGET_DIR`;
  main checkout builds keep their default `./target`.

### 1.2 Single helper — `scripts/target-dir-for-branch.sh`

Chosen as the single spelling for branch slugging, agent-worktree detection,
directory creation, and mtime tracking:

- Base root: `${TASKBOARD_TARGET_ROOT:-/var/tmp/taskboard-target}`.
- Slug rule (`--slug <branch>`): replaces `/` and any character outside
  `[A-Za-z0-9._-]` with `-`; rejects empty, `.`, `..`, leading `.`, and `main`.
- Eligibility (`--auto` or no-arg invocation):
  1. Not on CI (`CI` and `GITHUB_ACTIONS` both unset/empty).
  2. Inside a git checkout whose canonical `git-dir` differs from its canonical
     `git-common-dir` (`realpath -m`, symlink-safe per #1425 — excludes the main
     checkout even when accessed through `/home/viktoria/src/taskboard`).
  3. On a named branch that is neither detached HEAD nor `main`.
- Modes:
  - `--auto`: silent empty stdout + exit 0 when ineligible (so wrappers leave
    `CARGO_TARGET_DIR` unset — never exporting `CARGO_TARGET_DIR=""`, which
    Cargo rejects); when eligible, creates the dir, records the exact branch
    name in `<dir>/.taskboard-branch`, touches `<dir>` to refresh last-use
    mtime, and prints the path. Unwritable target root warns on stderr and
    prints nothing (best-effort, matching `redirect_tmpdir`).
  - Default (no `--auto`): explicit `<branch>` or current eligible worktree;
    fails loudly (exit 1) when ineligible so manual `export CARGO_TARGET_DIR="$(...)"`
    never silently exports an empty string.
  - `--print-only`: computes the path without creating or touching directories
    (combinable with `--auto` for read-only probes).
  - `--slug <branch>`: pure slugging helper.

### 1.3 Wrapper integration (separate commit after the opt-in helper)

- `scripts/memory-gate.sh` (both hold mode and `--preflight`) and
  `scripts/run-quality-gates.sh` (both full §10 suite and arbitrary-command
  mode): when `CARGO_TARGET_DIR` is unset, invoke `target-dir-for-branch.sh
  --auto` and export the returned path if non-empty. An explicitly set
  `CARGO_TARGET_DIR` (including `CARGO_TARGET_DIR="$PWD/target"` to opt out) is
  honored untouched.
- `scripts/run-quality-gates.sh` full-suite coverage trio: resolve the coverage
  tree as `cov_target="${CARGO_TARGET_DIR:-target}/llvm-cov-target"` (verified
  against `cargo-llvm-cov 0.9.1`: when `CARGO_TARGET_DIR` is set, profraws and
  instrumented artifacts live in `$CARGO_TARGET_DIR/llvm-cov-target`, not
  `./target/llvm-cov-target`).
- `scripts/commit-clippy-mode.sh`: resolve its `#1424` cache-warmth probe
  (`debug/.fingerprint`) from `CARGO_TARGET_DIR` → `target-dir-for-branch.sh
  --print-only --auto` → `<toplevel>/target`, so warm scheme-D worktrees keep
  docs-only `--preflight` admission while cold branch dirs still gate.

### 1.4 `scripts/worktree-doctor.sh` eviction sweep & budget checks

All existing worktree removal/KEEP predicates, `#1425` symlink canonicalisation,
`#1185` grace window, `#1277` C-locale sort, `$ROOT` free floor, `MemAvailable`
floor, and `#1650` tmpfs `/tmp` ceiling remain intact. Additions:

- Env overrides:
  - `WORKTREE_DOCTOR_TARGET_ROOT` (default `${TASKBOARD_TARGET_ROOT:-/var/tmp/taskboard-target}`)
  - `WORKTREE_DOCTOR_TARGET_MAX_TOTAL_G` (default `100` GiB)
  - `WORKTREE_DOCTOR_TARGET_MIN_FREE_G` (default `100` GiB)
  - `WORKTREE_DOCTOR_TARGET_MAX_TOTAL_KIB` / `WORKTREE_DOCTOR_TARGET_MIN_FREE_KIB`
    (default `*_G * 1024 * 1024`; exact KiB comparisons avoid GiB integer
    truncation blind spots and allow deterministic MB-scale fixture tests)
- Coverage scrub extended: when no `llvm-cov` process is active, also scrubs
  `$d/llvm-cov-target` inside surviving branch target dirs before measuring the
  budget.
- Branch resolution & landed predicate (fail-closed toward KEEP):
  - Only real immediate subdirectories under `$TARGET_ROOT` (never symlinks).
  - Branch name comes from `$d/.taskboard-branch` if present, else unique
    reverse-slug match against `refs/heads/*` and `refs/remotes/origin/*`
    (ambiguous slug or missing ref → KEEP).
  - Primary branch `main`, any branch checked out in a surviving registered
    worktree (re-queried after Step 1 removals), or unresolvable `origin/main` →
    KEEP.
  - Landed check: every existing ref among `refs/heads/$branch` and
    `refs/remotes/origin/$branch` (at least one must exist) must be contained
    in `origin/main`, proved by either:
    1. `git merge-base --is-ancestor "$sha" "$origin_main"` (strict ancestry),
       OR
    2. `git cherry "$origin_main" "$sha"` succeeding with at least one `-` line
       and zero `+` lines (GitHub rebase-merge equivalence — measured 348 of
       358 landed local branches in this repo are rebase-merged with rewritten
       SHAs, while even `--allow-empty` unmerged commits emit `+`).
- Eviction loop:
  - Reports each branch dir's human-readable size and classification.
  - If `total_k > TARGET_MAX_TOTAL_KIB` or (free measurable and
    `free_k < TARGET_MIN_FREE_KIB`), evicts landed dirs ordered by directory
    mtime ascending (`stat -c '%Y'`, tie-broken by path in `LC_ALL=C`),
    re-checking both limits after each deletion and stopping as soon as both
    are satisfied.
  - Prints `target-dirs total:` and `target-dirs disk free:` summary lines;
    exits nonzero if either limit remains breached (or disk free is
    unmeasurable) after all landed dirs are exhausted.

### 1.5 `AGENTS.md` §8 and §10

- §8: update the disk-hygiene paragraph to state the scheme D branch-keyed
  `CARGO_TARGET_DIR`, survival across worktree teardown, automatic oldest-first
  doctor eviction under the 100 GiB total / 100 GiB disk-free limits, and
  preservation of non-landed dirs and all worktree refusal rules.
- §10: document automatic export via `scripts/target-dir-for-branch.sh` inside
  `scripts/memory-gate.sh` and `scripts/run-quality-gates.sh`, explicit
  opt-in/override spelling, `${CARGO_TARGET_DIR:-target}/llvm-cov-target` in
  the coverage trio, and unchanged CI semantics.

## 2. Item 2 — #1671: `apt-get` retry discipline in CI

- `.github/actions/install-build-deps/action.yml`:
  - Add optional `extra-packages` input (default `''`, passed via `env:` rather
    than shell interpolation).
  - Run `apt-get` with `-o Acquire::Retries=5 -o Acquire::http::Timeout=30
    -o Acquire::https::Timeout=30` under `set -euo pipefail`.
  - Chain `update && install -y --fix-missing "${pkgs[@]}" && install -y
    "${pkgs[@]}"` inside `install_once()` (the `&&` chain preserves short-circuit
    failure inside `if ! install_once`, and the trailing strict `install -y`
    prevents `--fix-missing` from silently holding back a genuinely broken or
    missing package while costing <1 s on a healthy run).
  - One bounded retry of the whole install command (`sleep 15; install_once`);
    a real failure still exits nonzero loudly.
- `.github/workflows/ci.yml`:
  - Route `foreign-target-smoke`'s apt step through
    `./.github/actions/install-build-deps` with
    `extra-packages: gcc-aarch64-linux-gnu gcc-mingw-w64-x86-64`.
  - Add `bash tests/scripts/target-dir-for-branch-test.sh` to the `check` job
    alongside `worktree-doctor-test.sh`.

## 3. Commit sequence

1. `docs(plan): scheme D per-branch target dirs and CI apt retry plan (#1654, #1671)`
2. `chore(scripts): add target-dir-for-branch helper and doctor target-dir eviction (#1654)`
3. `chore(scripts): auto-export per-branch CARGO_TARGET_DIR in gate wrappers (#1654)`
4. `docs(agents): codify scheme D per-branch CARGO_TARGET_DIR and doctor eviction (#1654)`
5. `ci(workflows): add apt-get retry discipline to install-build-deps and foreign-target smoke (#1671)`

## 4. Verification plan

- Shellcheck (`/var/tmp/shellcheck-bin/shellcheck -x`) and `bash -n` on every
  added/modified script.
- Fixture tests: `tests/scripts/worktree-doctor-test.sh` (extended for target
  eviction matrix) and `tests/scripts/target-dir-for-branch-test.sh` (helper +
  wrapper integration).
- Wrapper sanity: `scripts/memory-gate.sh --help`, `--preflight`, `--status`;
  `scripts/run-quality-gates.sh --status`.
- YAML parse check (Python `yaml.safe_load`) on `.github/workflows/ci.yml` and
  `.github/actions/install-build-deps/action.yml`.
- Scheme D empirical proofs (with idle-box load context recorded per
  `docs/agent_dispatch.org` §6):
  1. Time `scripts/memory-gate.sh -- cargo build -p taskboard-ui-slint` in the
     worktree (first build into branch dir), warm re-run, then remove and
     recreate the worktree (`git worktree remove --force` + `git worktree add`)
     and time the resumed build.
  2. Live eviction proof against real `/var/tmp/taskboard-target/` using a fake
     landed-branch dir (filler named after a branch contained in `origin/main`)
     and a fake non-landed dir, confirming landed is evicted and non-landed
     survives (then clean up our fake non-landed scratch dir).
- Fast gate once at the end:
  `scripts/run-quality-gates.sh cargo nextest run --workspace` (background +
  poll; flock deferral if contended).
- Stage 3: reviewer diff audit, rebase onto `origin/main`, push, open PR with
  measurement table and `Closes #1654, #1671`, watch `gh pr checks` until green,
  and remove the worktree.

## 5. Out-of-scope discoveries (filed as `backlog:` issues)

- `tests/scripts/commit-clippy-mode-test.sh` fails on `origin/main` after
  #1424 added the `debug/.fingerprint` warmth check without updating the test
  fixture, and the test is not wired into CI.
- Pre-existing `shellcheck -x scripts/*.sh` failures in `scripts/bump_version.sh`
  (SC2015) and `scripts/load-repro.sh` (SC2317), plus `ci.yml` not running
  `shellcheck` despite the comment in `.githooks/pre-commit`.
- Bare `apt-get` calls without retry discipline in `.github/workflows/miri.yml`,
  `.github/workflows/kani.yml`, and `.github/workflows/mutation-testing.yml`
  (`minimal` leg).

## Amendment (2026-12-01, operator ruling Q21)

The per-branch target-dir **total budget was raised from 100 GiB to 200 GiB**
(`WORKTREE_DOCTOR_TARGET_MAX_TOTAL_G` default and its exact-KiB companion).
The **free-disk floor is unchanged at 100 GiB**. Sections 1.1, 1.4, and 1.5
above still describe the original 100 GiB total; this note supersedes that
number only. Recorded on issue #1654.
