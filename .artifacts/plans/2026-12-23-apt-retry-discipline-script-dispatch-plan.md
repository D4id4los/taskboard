# [Plan] One ShellCheck-gated apt-retry script shared by both composite actions (#2227) — Dispatch Plan & Agent Prompts

- **Date**: 2026-12-23
- **Kind**: dispatch plan — three-stage agent prompts for ONE chunk: extracting
  the #1671 apt-get retry discipline out of the two composite actions into a
  single `scripts/apt-retry-install.sh`, pinned by fixture tests. No code in
  this planning commit.
- **Origin**: issue #2227 (this chunk's own issue), carrying the #1671
  discipline as an operator decision; decision 18 on #2240 (ONE pinned
  ShellCheck version on both sides, landed as PR #2247); #2207's landed
  consolidation (which left the two composite copies this chunk removes).
- **Status**: READY — single chunk, no gating merges. PR #2279 (two step-name
  renames in the same ci.yml job) is OPEN tonight; this plan's hunks are
  located so they cannot collide with it (§1.7).

## 1. Measured facts (re-measured on origin/main 2d9cc285b, 2026-12-23)

### 1.1 How many copies exist today

Exactly **TWO** copies of the discipline remain on origin/main; the issue's
title says "four copies" but its own body records that #2207 collapsed the two
ci.yml inline blocks onto the `install-apt-packages` composite. Verified
repo-wide (`grep -rn 'Acquire::Retries|install_once|fix-missing'` over
`.github/ scripts/ tests/ .githooks/`):

1. `.github/actions/install-build-deps/action.yml:29-59` — the `run:` block of
   the step "Install system deps (keyring sync-secret-service links libdbus-1)".
   The discipline proper (apt_opts + install_once + bounded retry) sits at
   lines 31-35 and 45-59.
2. `.github/actions/install-apt-packages/action.yml:39-70` — the `run:` block
   of the step "Install apt packages (with #1671 retry discipline)". The
   discipline proper sits at lines 51-55 and 56-70.

The two `install_once` blocks (the apt_opts array, the
update && --fix-missing-install && strict-install chain, the
`::warning::` + `sleep 15` + single retry) are **byte-identical** between the
two files (verified with `diff` over the extracted regions — exit 0 for lines
45-59 vs 56-70). The ci.yml mentions left today are comments only
(`ci.yml:189`, inside the fixture-test step's comment); the ShellCheck install
step moved to pipx (#2240) and the python3-yaml step moved onto the composite
(#2207) — no fourth copy exists.

### 1.2 How the two copies differ (drift findings)

The discipline is identical; the *surroundings* differ, all of it intentional:

- Package set: install-build-deps assembles a 9-package base array
  (`lld libdbus-1-dev libasound2-dev pkg-config libgl1-mesa-dev
  libegl1-mesa-dev libxkbcommon-dev libwayland-dev libfontconfig1-dev`,
  action.yml:36-40) plus an optional `extra-packages` input merged via
  `read -r -a extra` (action.yml:41-44). install-apt-packages takes a required
  `packages` input parsed via `read -r -a pkgs <<< "${PACKAGES:?...}"`
  (action.yml:50).
- Probe branch: install-apt-packages has the #2207 skip-when-shipped probe
  (action.yml:46-49); install-build-deps has no probe.
- **Pin asymmetry (the drift that is a finding)**: install-apt-packages has a
  behaviour fixture (`tests/scripts/install-apt-packages-test.sh`, 6 cases)
  registered in ci.yml:186-195; install-build-deps has **no fixture test at
  all** — its discipline is unpinned today. This chunk pins both.

No unintentional drift exists between the copies, so no separate
drift-fix issue is filed; the pin asymmetry is closed by this chunk itself.

### 1.3 Blast radius (callers, all local-action users)

- `install-build-deps` (10 call sites): ci.yml:32, 292, 355, 443, 466, 553
  (the last with `extra-packages: gcc-aarch64-linux-gnu gcc-mingw-w64-x86-64`,
  the foreign-target smoke), benchmark.yml:41, nextcloud-integration.yml:66,
  mutation-testing.yml:359, release.yml:86.
- `install-apt-packages` (16 call sites): ci.yml:110 and 171 (the probe
  steps), kani.yml:30, 53, mutation-testing.yml:352, miri.yml (11 sites,
  86-327).

Every caller is `uses: ./.github/actions/...` — a *local* action, which GitHub
only resolves when the calling workflow has checked the repository out first
(checkout precedes the composite in every caller, e.g. ci.yml:30→32,
benchmark.yml:39→41, nextcloud-integration.yml:59→66). Therefore
`$GITHUB_WORKSPACE/scripts/apt-retry-install.sh` is guaranteed present
wherever either composite runs; no checkout-order risk is introduced.

### 1.4 What "shellcheck-gated" means here

The pinned ShellCheck step (ci.yml:150-165) runs exactly
`shellcheck -x scripts/*.sh tests/scripts/*.sh .githooks/*` with the pinned
`shellcheck-py==0.11.0.1` wheel (docs/testing_strategy.org §15; info-level
findings fail CI — no severity filter). Consequences:

- A new `scripts/apt-retry-install.sh` is **covered automatically** by the
  first glob — no lint-step change needed.
- The composites' inline `run:` blocks are **linted by nothing today** — that
  is the gap the issue names. After extraction the discipline's shell lives in
  the linted script; the residual unlinted shell shrinks to the thin
  caller blocks (package assembly + probe branch, ~10 lines each). That
  residual gap is filed as its own backlog issue (see the report; linked from
  §7).

### 1.5 Composite→script call mechanics

- A composite `run:` step declares `shell: bash`; check-workflows.py enforces
  a non-empty `shell` on every composite run step
  (`composite-run-missing-shell`, scripts/check-workflows.py:437-444) — the
  shrunken blocks keep `shell: bash`.
- The runner starts each step with cwd = `GITHUB_WORKSPACE` and
  `GITHUB_WORKSPACE` exported; the call is spelled
  `bash "$GITHUB_WORKSPACE/scripts/apt-retry-install.sh" "${pkgs[@]}"` —
  explicit `bash` so the exec bit is not load-bearing, absolute-ish path so no
  cwd assumption, and `set -euo pipefail` in the caller block makes an unset
  `GITHUB_WORKSPACE` fail loudly instead of silently running
  `bash /scripts/...`.
- Exit-code propagation: the invocation is the block's last command; a nonzero
  child exit fails the step with that code (runner wraps with
  `bash -eo pipefail`; the block's own `set -euo pipefail` is kept). The
  `::warning::` line still reaches stderr → Actions annotation. `sudo` stays
  inside the script (passwordless on hosted runners), so env inheritance,
  apt options, and output text are unchanged.

### 1.6 check-workflows.py constraints on the new shape

The lint (registered in the `check` job, ci.yml:176-184, PyYAML-based) checks
composite steps for: known keys only (name/env/shell/run are all known —
scripts/check-workflows.py:157-170), exactly one of uses/run, non-empty run
string, non-empty shell. It does NOT constrain step names today (the
step-name lint rule is issue #2280, held for the operator). The changed
composites pass as-is; the new ci.yml fixture-registration step is a known
shape (`name` + comment + `run:`).

### 1.7 Collision map with PR #2279 (open tonight)

PR #2279 ("two lint-job step names lose the hash that truncated them",
#2245) is OPEN and touches exactly two lines in ci.yml: the `- name:` lines at
**ci.yml:106** (`Install python3-numpy + python3-pil (probe + #1671 retry)`)
and **ci.yml:167** (`Install python3-yaml (probe + #1671 retry)`) plus their
comment lines (≈107-109, 168-170). This chunk's only ci.yml hunk is a NEW
step inserted after the Install-Apt-Packages Composite Fixture Test step
(after ci.yml:195, before the Worktree Doctor step at 197) — disjoint lines,
no textual overlap. If #2279 lands first, the rebase is a no-op; if this PR
lands first, #2279 rebases cleanly. Stage 3 must still rebase onto the
then-current origin/main as usual.

### 1.8 Local proof tooling (measured on this box)

- `uvx` at `/home/viktoria/.local/bin/uvx`; no bare `shellcheck` on PATH — the
  pinned spelling is the only sanctioned local run (once per stage, ≤5 min,
  backgrounded if slow: first run downloads the wheel).
- `python3` 3.x with the repo's lint needing PyYAML (installed here —
  `python3 scripts/check-workflows.py` runs; CI installs python3-yaml via the
  composite itself, the very step this chunk modifies).
- `bash` 5.3.9 locally (runners ship ≥5.x; the script uses nothing newer than
  the existing blocks).
- Fixture house style: `tests/scripts/install-apt-packages-test.sh` — mktemp
  scratch, `$fakebin` PATH shims for sudo/apt-get/sleep, numbered
  `ok N - <contract>` lines, `fail()` exits 1. The fake apt-get records
  `"$*"` to `$APT_LOG` and fails while the log holds ≤ `$APT_FAIL_FIRST`
  lines; the fake sleep records `$1` to `$SLEEP_LOG` and never waits. This is
  the no-real-apt proof model: **the plan deliberately does NOT add a
  `--dry-run` mode to the extracted script** (dead code in production for a
  test need the shims already cover) and never installs anything anywhere.

### 1.9 Commit mechanics for this lane (measured)

- `/var/tmp/taskboard-target/ci-apt-retry-discipline-script-2026-12-23`
  does NOT exist tonight (verified by listing) — the lane is never-built.
- `scripts/commit-clippy-mode.sh` verdict table (lines 40-45, 72): only
  `*.rs`, `Cargo.toml`, `Cargo.lock`, `.cargo/*.toml` are Rust-relevant.
  `.sh`/`.yml`/`.md` are not. Never-built + no-Rust-relevant ⇒ verdict
  `skip` (#2211, operator decision 19): the hook's clippy step is skipped,
  the 16 GB floor never applies, the hook's other steps still run. **No cargo
  command exists anywhere in this chunk** — not in stage 1, not in stage 2,
  not in stage 3; the workspace Rust suite is CI's job on the PR and its
  verdict power over a shell-only diff is zero.

## 2. Design (decisions recorded; the WHAT stays byte-for-byte #1671)

### 2.1 The invariant list the extraction must preserve

The #1671 discipline is an operator decision; this chunk changes WHERE it
lives, never WHAT it does. The extracted script reproduces, in effect:

1. apt options exactly `-o Acquire::Retries=5 -o Acquire::http::Timeout=30
   -o Acquire::https::Timeout=30`, applied to the update and to both installs;
2. the `install_once` chain — `update && install -y --fix-missing PKGS &&
   install -y PKGS` — as one unit, `&&`-chained so `set -e` suspension inside
   `if ! install_once` never skips a pass;
3. exactly ONE bounded retry of the whole chain, preceded by `sleep 15`
   (a real sleep in production; only the fixtures shim it);
4. the warning `::warning::apt-get install failed on attempt 1/2 — retrying
   once after 15s` on stderr, same text;
5. `set -euo pipefail` posture — the second failure exits nonzero and fails
   the step (real failures loud);
6. package parsing semantics unchanged: the composites keep their own
   `read -r -a` parsing, `EXTRA_PACKAGES` merge, and (apt-packages only) the
   #2207 probe branch, byte-unchanged;
7. the `sudo apt-get` prefix unchanged.

### 2.2 New file `scripts/apt-retry-install.sh`

Shebang + SPDX header (MIT OR Apache-2.0 — the newest house style,
cf. scripts/toolchain-freshness.sh:1-2), a header comment naming #1671/#2227
and both composite callers, `set -euo pipefail`, then:

- **argv contract**: `apt-retry-install.sh PACKAGE...` — packages arrive as
  arguments, never re-parsed from an env string (the composite's
  `read -r -a` split already produced exactly one argv element per package;
  passing `"${pkgs[@]}"` preserves them byte-exactly). Zero-package input is
  unreachable from both composites (build-deps always has the 9-package
  base; apt-packages has the `${PACKAGES:?}` guard) — the script guards it
  explicitly with a usage message on stderr and exit 64 (EX_USAGE), a
  documented new behaviour only reachable by direct callers.
- the `apt_opts` array (byte-identical options), the `install_once()`
  function taking the packages as function args (`install_once "$@"`), and
  the `if ! install_once; then warn >&2; sleep 15; install_once; fi` tail —
  text byte-identical to today's blocks, comments carried over.

ShellCheck-clean under the pinned 0.11.0 (`-x`, no severity filter): the
block is today's already-lint-free shape moved verbatim; no waivers expected.
Executable bit set (`chmod +x`), though callers spell `bash` explicitly.

### 2.3 Composite deltas (shrink, keep inputs/env/probe byte-unchanged)

- `install-build-deps/action.yml`: the run block keeps `set -euo pipefail`,
  the base `pkgs=(...)` array, and the `EXTRA_PACKAGES` merge; the
  apt_opts/install_once/retry tail is replaced by one call line + a one-line
  pointer comment (`# #1671 discipline lives in scripts/apt-retry-install.sh
  (#2227).`). The step `name`, `env:`, and `shell: bash` are untouched.
- `install-apt-packages/action.yml`: same shrink; the `PROBE` branch
  (action.yml:46-49), its comment, and the `PACKAGES` parse line stay
  byte-identical; the discipline tail is replaced by the same call line.
- Both `description:` blocks gain one sentence each: "The discipline's shell
  lives in scripts/apt-retry-install.sh (#2227); this composite only
  assembles the package list." — the descriptions' #1671 prose stays true.

### 2.4 Existing fixture: `tests/scripts/install-apt-packages-test.sh` (3 edits)

1. The block self-check (line 60) changes from
   `grep -q 'install_once'` to `grep -q 'scripts/apt-retry-install.sh'` —
   the composite must now delegate, not inline. This is a strengthening: the
   six behavioural cases (unconditional discipline, probe-skip, quoted-probe
   handoff, probe-fall-through, bounded retry with exactly one shimmed
   sleep 15, loud terminal failure) survive VERBATIM because the shims
   intercept the script's `sudo`/`apt-get`/`sleep` through PATH — the fixture
   now pins the composite AND the script end-to-end.
2. `run_composite()` gains `export GITHUB_WORKSPACE="$root"` so the extracted
   block resolves the real script.
3. The header comment gains one line noting the block now delegates to the
   script (#2227). No assertion text is weakened anywhere.

### 2.5 New fixture: `tests/scripts/apt-retry-install-test.sh`

House style copied from install-apt-packages-test.sh (same shim construction,
same `ok N` lines, same fail()). Cases:

1. **Success**: packages as argv → exactly 3 apt-get calls (update,
   `install -y --fix-missing pkg-a pkg-b`, `install -y pkg-a pkg-b`), all
   three calls carry the three Acquire opts, no sleep recorded.
2. **Bounded retry** (`APT_FAIL_FIRST=1`): 4 calls total, exactly one sleep
   recorded and its value is exactly `15`.
3. **Terminal failure** (`APT_FAIL_FIRST=9999`): nonzero exit, 2 calls
   (update failed on both attempts, the `&&` chain stopped), exactly one
   sleep 15 — real failures stay loud.
4. **Usage guard**: zero arguments → nonzero exit, zero apt-get calls, zero
   sleeps.
5. **Drift guards** (the pinned `git grep` counts, run as
   `git -C "$root" grep ...`):
   - `git grep -q 'scripts/apt-retry-install.sh' --` each of the two
     composite action.yml paths — both composites call the one script;
   - `git grep -l 'install_once' -- '*.sh' '*.yml' '*.yaml'` must return
     EXACTLY `scripts/apt-retry-install.sh` — no copy of the discipline
     block remains anywhere else (workflows, composites, hooks, fixtures).
     The fixture itself never contains the token outside this check's
     expected value;
   - `git grep -F -- '-o Acquire::Retries=5'` must return EXACTLY
     `scripts/apt-retry-install.sh` — the apt options exist in exactly one
     file (the composite descriptions' prose says `Acquire::Retries=5`
     without the `-o ` prefix, so prose lines do not match this pinned
     pattern).
   A test asserting a `git grep` count requires a git checkout — true in CI
   (the check job runs inside `actions/checkout`) and on every dev box; the
   fixture fails loudly if `$root` is not inside a git work tree.

### 2.6 ci.yml registration (the chunk's only workflow hunk)

A new step after the Install-Apt-Packages Composite Fixture Test step
(currently ending ci.yml:195):

```yaml
      - name: Apt-Retry-Install Script Fixture Test
        # Pins scripts/apt-retry-install.sh (#2227): the #1671 discipline
        # (update + --fix-missing + strict install, the three Acquire opts,
        # one bounded sleep-15 retry, loud terminal failure, zero-arg usage
        # guard) plus the drift guards — both composites call the one script
        # and no copy of the discipline block survives anywhere else. Fake
        # sudo/apt-get/sleep shims; no real apt runs. Every
        # tests/scripts/*-test.sh must run here (#1675).
        run: bash tests/scripts/apt-retry-install-test.sh
```

The step name carries no ` #` token (the truncation class #2279 fixes /
#2280 will gate) and is disjoint from #2279's two lines (§1.7). The
neighbouring fixture step's comment keeps its text; only if the implementer
finds its "Extraction + fake sudo/apt-get/sleep shims" wording now misleading
may they append "(the discipline itself is pinned directly by
apt-retry-install-test.sh)" — nothing else.

### 2.7 Explicit non-goals

No probe input on install-build-deps; no retry-count/timeout change (the
2026-12-21 exhaustion observation on #1671 stays recorded there — the
discipline is an operator decision and is NOT altered here); no `--dry-run`
mode; no linting of composite run blocks beyond the extraction (backlog
issue); no change to the ShellCheck step, to check-workflows.py, or to any
caller workflow; no Rust/cargo anything.

## 3. Proof plan

### 3.1 Local proof (all of it re-runnable without CI)

RED first, on the unmodified tree:

- `bash tests/scripts/apt-retry-install-test.sh` → FAILS: the script does not
  exist (cases 1-4) and neither composite references it (case 5). Quote the
  failing line(s) in the commit body.
- `bash tests/scripts/install-apt-packages-test.sh` after edit §2.4 → FAILS:
  the extracted block still lacks the script reference (the composite still
  inlines `install_once`). Quote it.

GREEN, after the change:

- both fixtures pass (`apt-retry-install-test.sh`: 5/5 ok lines;
  `install-apt-packages-test.sh`: 6/6 ok lines — identical numbers to today's
  run, same assertions);
- `bash -n scripts/apt-retry-install.sh` (and `bash -n` on both fixtures);
- `python3 scripts/check-workflows.py --self-test` (9 fixture suites pass)
  and `python3 scripts/check-workflows.py` (clean — proves the shrunken
  composite steps and the new ci.yml step lint);
- the pinned ShellCheck spelling, run ONCE per stage working on scripts:
  `uvx --from 'shellcheck-py==0.11.0.1' shellcheck -x scripts/*.sh
  tests/scripts/*.sh .githooks/*` — quote `shellcheck --version`
  (`version: 0.11.0`). Zero findings on the new script and fixtures.
- Bite-proof: reverting exactly `scripts/apt-retry-install.sh` re-reddens
  both fixtures (cases 1-4 of the new one; every behavioural case of the
  updated one); reverting exactly
  `.github/actions/install-build-deps/action.yml` re-reddens the new
  fixture's drift guard for that composite.
- No cargo command exists in the proof (§1.9): the staged diff has no
  Rust-relevant path (scripts/commit-clippy-mode.sh:40-45), the pre-commit
  hook's clippy step takes the #2211 `skip` verdict in this never-built lane,
  and the hooks' other steps run normally. Commit with hooks on, never
  `--no-verify`.

### 3.2 What only a real CI run proves

The PR's own `check` job is the first live proof: its second step
(ci.yml:32) installs the 9-package base through install-build-deps → the new
script → real `sudo apt-get` on a real runner; the python3-numpy/pil and
python3-yaml probe steps (ci.yml:106-113, 167-174) exercise
install-apt-packages → script with the probe branch. If the discipline's
effect had drifted (options dropped, retry lost, probe broken), those steps
fail on the PR — nothing else in the job depends on their internals. The
PR's ShellCheck step additionally proves the pinned-version lint on the
runner image. Rollback if the check job fails on the apt steps: `git revert`
the single implementation commit on the branch (restoring the byte-identical
inline blocks; the fixtures revert with it in the same commit) and push
`--force-with-lease` after rebase, or close the PR — main is untouched either
way. `main` is branch-protected; no merge happens from the lane.

## 4. Allowed diff (complete file set)

1. NEW `scripts/apt-retry-install.sh` (~45 lines);
2. `.github/actions/install-build-deps/action.yml` (run block shrink +
   one description sentence);
3. `.github/actions/install-apt-packages/action.yml` (same);
4. `tests/scripts/install-apt-packages-test.sh` (3 edits, §2.4);
5. NEW `tests/scripts/apt-retry-install-test.sh` (~120 lines);
6. `.github/workflows/ci.yml` (one new step registration, §2.6; optionally
   one appended comment line per §2.6);
7. `.artifacts/plans/2026-12-23-apt-retry-discipline-script-dispatch-plan.md`
   (this file).

Anything else (check-workflows.py, the ShellCheck step, caller workflows,
docs/*.org) is out of scope. No `.rs` file is touched — the SonarCloud
duplication gate analyses `.rs` only and is unaffected.

## 5. Needs a ruling

Nothing here reverses a recorded decision: the #1671 discipline's WHAT is
preserved byte-for-byte in effect (§2.1), and decision 18's ShellCheck pinning
is consumed as-is (§1.4). Two internal micro-decisions are listed so the
dispatcher may adopt the recommendations under the 2026-12-23 standing
authorisation (internal-only chunk) and record them on #2227:

1. **Package-passing convention** — (a) argv (`install PACKAGE...`,
   recommended: the composite's `read -r -a` output is passed positionally,
   no re-parse, byte-exact elements); (b) an env var re-split inside the
   script (duplicates the parse and moves the required-input error). **(a)**.
2. **Zero-argument guard** — (a) explicit usage error, exit 64 (recommended:
   loud and self-describing; unreachable from both composites today);
   (b) no guard, mirroring whatever `apt-get install -y` with no packages
   does (unspecified, quietly odd). **(a)**.

**Does a user see it: no** — CI configuration and shell scripts only; no
verb, badge, view, or setting a human can perceive changes (no UX journey
plan required; `scripts/ux-coverage.sh` does not apply).

## 6. Chunk & prompts

| Chunk | Origin slice | Branch | Covers | UX coverage | Size |
|---|---|---|---|---|---|
| 1 | issue #2227 (whole), #1671 discipline as operator decision, decision 18 (#2240) | `ci/apt-retry-discipline-script-2026-12-23` | §2 file set: 1 new script, 2 composites shrunk, 1 fixture updated, 1 fixture added, 1 ci.yml step | n/a — no surface delta | M |

**Dependency graph**: single chunk off `origin/main` (fetched); no gating
merges; PR #2279 overlap is disjoint by construction (§1.7). This plan is
stage 1's deliverable; prompts below cover stages 2 and 3.

**Stage 1 (done)**: this plan, committed `docs(plan): ... (#2227)` in the
lane worktree, hooks on, docs-only `skip` verdict (§1.9).

**Prompt 6.1 (implementation — paste-ready):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk 1 of the #2227 dispatch
("one ShellCheck-gated apt-retry script shared by both composites"), branch
ci/apt-retry-discipline-script-2026-12-23, worktree
/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-ci-apt-retry-discipline-script-2026-12-23
(recreate it on the branch if missing: git fetch origin --prune; git worktree
add -b <branch> ../taskboard-WT-<flat-branch-suffix> origin/main — explicit
fetched start point, flat path suffix, never on main; if that branch's PR
already landed, work <branch>-v2 instead, per AGENTS.md §8). First action in
the worktree: run scripts/worktree-doctor.sh from the main checkout
/home/viktoria/src/taskboard (it is the main checkout's ONLY sanctioned use
here, and only as the doctor; a nonzero exit = a resource floor is breached:
STOP and report).

Read first: AGENTS.md; docs/agent_dispatch.org §2; your stage digest
.artifacts/templates/stage-digests/implementer.md; the plan
.artifacts/plans/2026-12-23-apt-retry-discipline-script-dispatch-plan.md
(§1 facts, §2 design — binding, §3 proof, §4 allowed diff, §5 rulings with
the dispatcher-recorded answers if any).

Long-command discipline (verbatim, binding): a subagent is killed after ~600s
without observable activity, so any command you expect over ~5 minutes runs
backgrounded with short interleaved polls and useful work between polls, and
you commit all landed work BEFORE any wait; when a gate lock is contended and
no other useful work remains, never block — commit, report "gate deferred:
lock held by <holder>", and end the stage. THE COVERAGE TRIO NEVER RUNS
LOCALLY (CI's Code Coverage job is the oracle). Mutations are never run in
stage 2 or 3 (operator ruling 2026-12-16). Chunk-specific routing: this diff
has NO Rust-relevant staged path (scripts/commit-clippy-mode.sh:40-45), so
the pre-commit hook's clippy step takes the #2211 skip verdict in this
never-built lane and NO cargo command exists anywhere in this chunk — do not
run cargo in any form; the workspace Rust suite runs on the PR's CI.

Execute exactly per the plan, TDD order (RED before GREEN, quote both runs):
1. Edit tests/scripts/install-apt-packages-test.sh per plan §2.4 (3 edits;
   no assertion weakened) and write the new
   tests/scripts/apt-retry-install-test.sh per §2.5 (all 5 cases incl. the
   git-grep drift guards). Run BOTH on the unmodified tree — both must FAIL;
   quote the exact failing lines (RED evidence).
2. Create scripts/apt-retry-install.sh per §2.2 (byte-identical discipline
   text; argv contract; exit 64 zero-arg guard; SPDX header; chmod +x) and
   shrink both composites per §2.3 (inputs, env, probe branch, step names,
   shell: bash untouched). Touch ONLY the §4 file set.
3. GREEN: bash tests/scripts/apt-retry-install-test.sh (5/5 ok),
   bash tests/scripts/install-apt-packages-test.sh (6/6 ok — same counts as
   the pre-change run), bash -n on the script and both fixtures,
   python3 scripts/check-workflows.py --self-test (9/9) and
   python3 scripts/check-workflows.py (clean).
4. ShellCheck, the pinned spelling, once:
   uvx --from 'shellcheck-py==0.11.0.1' shellcheck -x scripts/*.sh
   tests/scripts/*.sh .githooks/*
   (background it if the first wheel download is slow; quote
   `shellcheck --version` = 0.11.0 and the zero-findings exit). Info-level
   findings fail CI — fix on the branch, never waive without recorded
   rationale (docs/testing_strategy.org §15).
5. Add the ci.yml registration step per §2.6 (insert after the
   Install-Apt-Packages Composite Fixture Test step; do NOT touch
   ci.yml lines 106-113 or 167-174 — PR #2279 owns those lines tonight).
6. Commit everything as ONE standalone commit (rebase-merge hygiene):
   fix(ci): extract the #1671 apt retry discipline into scripts/apt-retry-install.sh (#2227)
   with a body recording the RED and GREEN evidence, the fixture counts, the
   shellcheck version line, and the bite-proof (which single revert re-reddens
   which test). Hooks on, never --no-verify; expect the hook's clippy step to
   print the #2211 skip line (no Rust-relevant path, never-built lane).
7. No push, no PR — shipping is stage 3's job. Never touch main or another
   worktree. Stop only background commands you started, by task id — never by
   command pattern.
8. Backlog issues (standing authorization): comment or file for any
   out-of-scope finding, search first (gh issue list --search); report
   numbers. The residual composite-run-block lint gap is ALREADY filed by the
   planner (see the plan §1.4 note) — do not duplicate it.

Report: the two RED quotes, the GREEN counts, the shellcheck version + exit,
the commit sha + subject, any deviation from the plan with its reason.
```

**Prompt 6.2 (review — paste-ready):**

```text
You are the stage-3 REVIEW agent for chunk 1 of the #2227 dispatch (branch
ci/apt-retry-discipline-script-2026-12-23), worktree
/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-ci-apt-retry-discipline-script-2026-12-23.
Read first: AGENTS.md; docs/agent_dispatch.org §2-§3; your stage digest
.artifacts/templates/stage-digests/reviewer.md; the plan
.artifacts/plans/2026-12-23-apt-retry-discipline-script-dispatch-plan.md;
the stage-2 evidence block forwarded by the dispatcher (do not re-run what it
proves; re-run one thing only if you name a doubt).

Begin by rebasing onto main: git fetch origin --prune; git rebase origin/main
onto the branch (drop already-merged duplicates per the AGENTS.md §8 rebase
dance; resolve only real conflicts; if the rebase rewrote history, re-run the
pre-commit-equivalent pair at the tip — cargo fmt --all -- --check via
scripts/memory-gate.sh --preflight, and scripts/memory-gate.sh cargo clippy
--workspace --all-targets -- -D warnings — per docs/agent_dispatch.org §2
#1796; then push --force-with-lease). Review the full post-rebase diff
(git diff origin/main...HEAD) against §4's allowed file set — ANY other
touched file is a finding.

Long-command discipline (verbatim, binding): background anything expected
over ~5 minutes with interleaved polls; commit all landed work before any
wait; never block on a contended gate lock (report "gate deferred: lock held
by <holder>" instead); the coverage trio never runs locally; never run cargo
mutants in stage 3 (operator ruling 2026-12-16). Chunk-specific routing: no
cargo command exists in this chunk — the diff has no Rust-relevant path and
the workspace Rust suite is the PR's CI to watch, not yours to run locally.

Functional focus (this chunk's specific traps):
- Byte-for-byte discipline equivalence: diff the extracted script's
  install_once/opts/retry/warning text against the pre-change blocks
  (git show origin/main:.github/actions/<both>/action.yml) — any drift in
  options, chain order, sleep value, warning text, or set -euo pipefail
  posture is a BLOCKER (the #1671 discipline is an operator decision; this
  chunk moves it, never edits it).
- The probe branch and PACKAGES parse in install-apt-packages must be
  byte-unchanged; install-build-deps's base array + EXTRA_PACKAGES merge
  byte-unchanged; both callers must spell
  bash "$GITHUB_WORKSPACE/scripts/apt-retry-install.sh" with the parsed array
  quoted as "${pkgs[@]}".
- No weakened test: install-apt-packages-test.sh's six behavioural cases must
  be assertion-identical apart from plan §2.4's three named edits; the new
  fixture pins 5/5 cases incl. the exact one-sleep-15 and the git-grep drift
  guards returning exactly scripts/apt-retry-install.sh.
- ci.yml: the new step sits after the Install-Apt-Packages fixture step;
  lines 106-113/167-174 untouched by THIS branch (PR #2279's lines);
  step name carries no " #" token.
Re-run the local proof yourself (it is minutes, not the suite): both fixtures,
bash -n, check-workflows --self-test + plain, and the pinned ShellCheck
spelling once (uvx --from 'shellcheck-py==0.11.0.1' shellcheck -x scripts/*.sh
tests/scripts/*.sh .githooks/*; quote version 0.11.0 + zero findings). Any
failure is a finding — fix on the branch (amend/reword, no duplicate-subject
fixups), re-commit with hooks on.

Ship (your scope ends here): push with --force-with-lease if needed, open the
PR to main with gh, body = summary + proof (RED quote, GREEN counts,
shellcheck line) + "Closes #2227" (its own issue — no other close-keyword
references) + the note that the first live proof is the PR's own check job
installing through the new script, + any dispatcher-recorded ruling answers.
Report: verdict, findings (functional + process), what you fixed, PR URL,
worktree left in place for the dispatcher's teardown and CI watch. Never
merge; never touch main; never watch checks (the dispatcher owns that).
```

## 7. Completion bookkeeping

- The PR closes #2227 (`Closes #2227` in the body — its own issue).
- #1671 stays closed (its 2026-12-21 exhaustion observation remains recorded
  there as the candidate follow-up for a longer/third retry window — a
  discipline CHANGE, deliberately not dispatched here).
- The residual "composite run: blocks stay outside ShellCheck" gap is filed
  by the planner as its own `backlog:` issue (search performed first — no
  duplicate existed; the number is in the stage-1 report). If the planner's
  filing is unavailable, stage 2 files it instead of re-deriving it.
- Deliberately not dispatched: any behaviour change to the retry discipline
  (operator decision #1671); a step-name lint rule (#2280, held for the
  operator); step-name renames (#2279, its own PR); the general
  composite-run-block linting (the backlog issue above).
- Merge class: on green — CI configuration only, nothing user-visible; the
  dispatcher records the §5 ruling answers on #2227 under the 2026-12-23
  standing authorisation.
