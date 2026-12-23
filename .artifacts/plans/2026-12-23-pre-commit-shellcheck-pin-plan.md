# [Plan] The pre-commit hook runs the pinned ShellCheck via uvx (#2243)

- **Date**: 2026-12-23
- **Kind**: stage-1 chunk plan (three-stage protocol), single chunk. The
  pre-commit hook's shellcheck portion + one fixture test + one CI lint-job
  step + one docs amendment; no product byte.
- **Origin**: `D4id4los/taskboard` issue **#2243** (labels `backlog, ci, dx,
  p3, effort:low, scope:existing`), filed by the #2240 planning stage as the
  deliberate residual of **decision 18** (operator, 2026-12-22: ONE
  ShellCheck version on both sides; CI pins 0.11.0 via pipx, the documented
  local spelling matches via uvx; landed as PR #2247, `68b466285`). The
  operator separately allowed uvx for ShellCheck ("you may use uvx
  spellchecking", 2026-12-22). **This chunk ends in a ruling**: what the
  hook executes on every developer's machine is a tool policy (§11).
- **Branch**: `ci/pre-commit-pinned-shellcheck-2026-12-23`, base
  `e7c9c9f4b` (fetched origin/main at lane creation). `origin/main` has
  since moved (`2d9cc285b`, lane #2242); the delta touches **none** of this
  chunk's files (measured: `git diff e7c9c9f4b origin/main -- .githooks
  scripts .github docs/testing_strategy.org tests/scripts` is empty).
- **Merge class**: **internal-only — on green ONCE RULED.** The dispatcher
  holds the chunk for the operator's ruling on #2243 (§11); the stage
  prompts below are paste-ready for the morning the ruling lands.
- **Status**: READY FOR RULING — every technical decision is bound by
  measured facts (§2) and recorded rulings; the one open decision is the
  tool policy itself (§11, exactly one recommendation).

## 1 Scope

One deliverable commit (plus this plan) on
`ci/pre-commit-pinned-shellcheck-2026-12-23`:

1. **`.githooks/pre-commit`** — the shellcheck portion (`:40-60`) stops
   running whatever `shellcheck` binary is on PATH and instead runs CI's
   exact pinned oracle through uvx, offline from uv's cache; findings
   abort the commit; uvx absent or pin uncached → skip with a notice that
   names the warm-up command. The lint set widens to CI's exact glob set
   (adds `.githooks/*` — the hook starts linting itself, as CI already
   does).
2. **`tests/scripts/pre-commit-shellcheck-test.sh`** — new fixture test
   pinning the portion's behaviour law (stubbed `uvx`, the
   `commit-clippy-mode-test.sh` pattern): the pinned spelling is what
   runs, findings abort, unavailable skips, and a PATH binary is never
   consulted.
3. **`.github/workflows/ci.yml`** — one new lint-job step registering the
   fixture test (`bash tests/scripts/pre-commit-shellcheck-test.sh`),
   inserted next to the Commit-Clippy-Mode Fixture Test step. CI's two
   pinned shellcheck steps (`ci.yml:129-165`) stay **byte-equal**.
4. **`docs/testing_strategy.org`** — §15's best-effort sentence
   (`:942-943`) is amended: the dev-side hook now runs the same pinned
   spelling (offline-cache-first law, the skip conditions), not "whatever
   binary is on PATH".
5. **This plan** under `.artifacts/plans/`.

Effect: decision 18's "ONE ShellCheck version on both sides" stops
excluding the hook lane. On any box with `uvx` and a warm cache the commit
gate runs the same binary, version, and glob set CI runs; on every other
box the hook says so loudly instead of silently linting with (or without)
an unrelated version. The recorded divergence class — 0.12 flags what
0.11 does not (#2173), 0.11 flags what 0.12 does not (PR #2236's six info
findings) — becomes structurally impossible *at commit time*, not only at
CI time.

## 2 Verified premises

All facts measured on THIS tree (base `e7c9c9f4b`, worktree
`taskboard-WT-ci-pre-commit-pinned-shellcheck-2026-12-23`) or quoted from
a landed record; nothing recalled. Measured 2026-12-23, 04:39–04:55 CET.

| # | Premise | Verdict + evidence |
|---|---|---|
| 1 | The hook's shellcheck portion is a PATH-binary lookup over two globs | TRUE — `.githooks/pre-commit:49` `if command -v shellcheck >/dev/null 2>&1; then`; `:51` `shellcheck -x scripts/*.sh`; `:54-57` the `-d tests/scripts`-guarded second run (`shellcheck -x tests/scripts/*.sh`, the #2145 guard). The script runs under `set -euo pipefail` (`:7`), so a nonzero lint exit (any finding — no severity filter) aborts the commit: **a hard gate whenever a binary exists** |
| 2 | When no binary exists the hook skips with a notice | TRUE — `.githooks/pre-commit:58-60`: `else` → `echo "[pre-commit] shellcheck not installed — skipped (CI runs it)"`, commit proceeds. The skip-notice quote below is this box's live path |
| 3 | The hook does NOT lint `.githooks/*`; CI does | TRUE — the hook's two invocations cover `scripts/*.sh` and `tests/scripts/*.sh` only (`:51`, `:56`); CI's run block is `shellcheck -x scripts/*.sh tests/scripts/*.sh .githooks/*` (`ci.yml:165`). The SC1072 comment rule in the hook's own comments (`:45-48`: no comment line may START with the word "shellcheck") exists precisely because CI lints the hook file — the hook never does |
| 4 | No shellcheck binary on THIS box tonight; the skip path fires | TRUE — `command -v shellcheck` empty (2026-12-23 04:41 CET); the stage agents' reports ("shellcheck skipped (not installed; CI runs it)") match. `uvx` IS present: `~/.local/bin/uvx`, `uvx 0.11.16` |
| 5 | CI's side is pinned and asserted | TRUE — `ci.yml:129-148`: `pipx install 'shellcheck-py==0.11.0.1'` with one bounded retry, then `command -v shellcheck` and the assert `shellcheck --version \| grep -Fx 'version: 0.11.0'`; the run step `ci.yml:150-165` has no severity filter. Latest main run (`e7c9c9f4b`, 2026-12-23T03:14Z): success |
| 6 | The full corpus lints clean under the pin tonight | TRUE — `uvx --from 'shellcheck-py==0.11.0.1' shellcheck -x scripts/*.sh tests/scripts/*.sh .githooks/*` → **exit 0**, 10.4 s wall (timeout 300 guard unused); 31 files (21 `scripts/*.sh` + 9 `tests/scripts/*.sh` + `.githooks/pre-commit`). The raw binary from uv's cache over the same globs: 8.7 s — the lint itself, not uvx, dominates |
| 7 | A warm uvx run needs no network and costs ~nothing to resolve | TRUE — uv's cache holds both wheels (`~/.cache/uv/archive-v0/DH5GM7skg51QRNrn` = 0.11.0.1, `W0juCcuVMDhX9_tI` = 0.12.0.1, from the 2026-12-22 planning runs). Measured: `uvx --from 'shellcheck-py==0.11.0.1' shellcheck --version` → 0.033 s; the same with `--offline` → **exit 0, 0.031 s**. `--version` output: `version: 0.11.0` |
| 8 | No finding differs between versions on today's corpus — the gap is LATENT | TRUE — the pinned run is exit 0 (premise 6) and CI's identical run is green (premise 5), so the two sides agree by construction today; the predecessor plan additionally measured 0.12.0.1 exit 0 on the 2026-12-22 corpus (its §2 premise 10). The class has bitten twice in the recorded history, both directions: #2173 (0.12-only findings, nine spots) and PR #2236 (0.11-only SC2030/SC2031 info findings that PASSED a local 0.12 run and FAILED CI — #2240's issue body). Closing it is closing a class, not fixing a live defect |
| 9 | A hook-behaviour fixture harness already exists and is CI-registered | TRUE — `tests/scripts/commit-clippy-mode-test.sh` builds trimmed fixture repos that copy the real hook (`:41`), stub `cargo` on PATH (`:166-171`), run `bash $repo/.githooks/pre-commit` end-to-end (`:190-191`), and assert on the stub log — the machine-interface precedent (`:206` `grep -q '^cargo-stub invoked: clippy --workspace'`). Every `tests/scripts/*-test.sh` is registered as its own lint-job step (`ci.yml:186-279`; the commit-clippy-mode step at `:211-218`) |
| 10 | Where the hook's behaviour is documented | TRUE — `docs/testing_strategy.org` §15 (`:936-950`) is the ONLY living doc: `:942-943` "the dev-side pre-commit run is best-effort (skipped when no =shellcheck= binary is on PATH)", `:947-949` the pinned uvx spelling. AGENTS.md and `docs/agent_dispatch.org` carry no shellcheck-behaviour sentence (grepped). The dispatcher's out-of-repo box-rules file already points agents at the pinned spelling — no doc debt created |
| 11 | This chunk's commits skip the hook's clippy (docs-only law) | TRUE — none of the touched paths matches `commit-clippy-mode.sh`'s Rust-relevant regex (`scripts/commit-clippy-mode.sh:72`: `\.rs$`, `Cargo.(toml\|lock)`, `.cargo/*.toml` — `ci.yml` is not Rust-relevant), so the verdict is docs-only; this lane's target dir has never built (checked: `/var/tmp/taskboard-target/ci-pre-commit-pinned-shellcheck-2026-12-23` does not exist) → **skip** (`:119-124`, #2211 decision 19). The 16 GB commit floor does not apply to these commits; the mode script decides per commit |
| 12 | Sibling lanes overlap only line-disjointly | TRUE — `origin/ci/step-names-without-comment-truncation-2026-12-23` edits `ci.yml` at `@@ -103` and `@@ -164` (step renames, incl. the two shellcheck steps' names' neighbours — its hunk context touches `:164-175`); this chunk inserts a new step at the fixture cluster (~`:218-232`). `origin/docs/journey-a11y-read-law-2026-12-23` edits `testing_strategy.org` at `@@ -251`; §15 is at `:936-950`. Both disjoint; expected rebase-clean (§8) |

No premise failed. Premise 7 kills the "network in every commit" objection
(#2240 D6's reason for the original scope cut); premise 9 names the proof
vehicle; premise 8 sets the stakes (a class, not a defect).

## 3 Decisions (binding)

- **D1 — The hook runs the pinned uvx spelling, offline-cache-only.**
  When `uvx` is on PATH AND `uvx --offline --from
  'shellcheck-py==0.11.0.1' shellcheck --version` succeeds (the
  materialization probe: cached env resolves with zero network, 0.031 s
  measured — premise 7), the hook runs the pinned lint over CI's exact
  glob set; a lint failure (any finding) aborts the commit — the gate is
  honest because the probe separates "cannot run" (skip) from "findings"
  (abort). When the probe fails, the hook skips with a notice naming the
  warm-up command — **no network is ever touched by the hook** (the
  strongest form of #2240 D6's objection, honored). Rationale, measured:
  (a) decision 18's law is one version on both sides; the documented
  local spelling already IS the uvx pin, so the hook merely stops
  skipping it; (b) `--offline`-first makes the warm path deterministic —
  a normal commit never waits on, or fails on, a PyPI round-trip
  (premise 7); (c) a PATH `shellcheck` binary is never consulted again —
  a distro 0.12 binary silently gating commits against the wrong oracle
  is exactly the class being closed (premise 8), and "trusted only when
  it happens to be the pin" (option 2 in §11) decays with every image
  bump. The recorded alternative WITHIN this option (a one-time online
  bootstrap branch when the cache is cold) is the operator's sub-choice
  at ruling time (§11.1); the plan ships without it.
- **D2 — CI's two pinned shellcheck steps stay byte-equal**
  (`ci.yml:129-165`). The chunk does not touch CI's oracle — it pulls the
  same oracle forward to the hook. The new ci.yml content is exactly one
  fixture-test step (D4), placed in the fixture cluster after the
  Commit-Clippy-Mode step (name-anchored, never line-anchored).
- **D3 — The `.githooks/*` glob is added to the hook's lint set** behind
  the same guard style as the existing `-d tests/scripts` guard
  (`-d .githooks`): CI already lints the hook file (`ci.yml:165`), and a
  hook that lints itself catches the SC1072 comment mistake (`.githooks/
  pre-commit:45-48`) at commit time. Every glob the fixture repos cannot
  satisfy stays guarded (#2145's lesson, already encoded at `:53-57`);
  `scripts/*.sh` stays unguarded exactly as today (every repo copy has
  it).
- **D4 — The behaviour law is pinned by a new fixture test**,
  `tests/scripts/pre-commit-shellcheck-test.sh`, built on the
  `commit-clippy-mode-test.sh` pattern (premise 9): a trimmed fixture
  repo (scripts/, .githooks/, the real hook copied, NO tests/ dir —
  exercising the guard), a stub `uvx` on PATH whose argv-shape decides
  probe-vs-lint and whose exit codes are test-set, the hook run
  end-to-end, assertions on the stub log and exit codes only (the
  machine-interface precedent, `commit-clippy-mode-test.sh:206` — no
  text assertions on notices, per AGENTS §5). Four rows, §4c. The stub
  log is the bite-proof surface: any drift in the pin spec, the probe
  order, or the skip law re-reddens a row.
- **D5 — §15's best-effort sentence is amended, nothing else in docs.**
  The sentence `:942-943` becomes the new law (same pinned spelling as
  CI, offline-cache-first, findings abort, skip-with-notice when uvx is
  absent or the pin is uncached); the `#+begin_src` block (`:947-949`)
  stays byte-equal — it is already the exact spelling the hook now runs.
  Landed plan artefacts (#2240's plan) keep their historical text
  (untouched, per the #2240 plan's own §10.5 precedent).
- **D6 — One implementation commit, standalone-correct under rebase
  merges** (AGENTS §8 commit hygiene): hook + fixture test + ci.yml step
  + §15 amendment land together as `ci(hooks): pre-commit lints with the
  pinned shellcheck via uvx (#2243)`, body quoting the RED run (rows
  1/3 fail on the pre-change tree), the GREEN run, and the §4d proofs.
  The test is written FIRST and its RED is captured before the hook
  changes; the commit carries both sides so the tree is never
  red-on-main.

## 4 Tasks, the whole allowed diff, the proof protocol

### 4a. `.githooks/pre-commit` — replace lines `:40-60` (the whole shellcheck portion)

**Before** (current `origin/main`, `:40-60`):

```bash
# Shellcheck over scripts/*.sh (#907): every gate/harness script is
# lint-clean by policy; deliberate idioms carry inline `# shellcheck
# disable=` waivers with recorded rationale. Runs only when the
# linter is installed (the dev image may not have one; CI's dedicated
# lint step over scripts/ is the authoritative run — #1676).
# NOTE for future edits: no comment line may START with the word
# "shellcheck" — the linter parses such a line as a directive and
# fails the whole file (SC1072). Always phrase the leading word
# differently ("the shellcheck step", "a shellcheck run", ...).
if command -v shellcheck >/dev/null 2>&1; then
  echo "[pre-commit] shellcheck scripts/*.sh"
  shellcheck -x scripts/*.sh
  # Guarded like the template/digest blocks above: the trimmed
  # fixture repos carry no tests/ dir (#2145).
  if [ -d tests/scripts ]; then
    echo "[pre-commit] shellcheck tests/scripts/*.sh"
    shellcheck -x tests/scripts/*.sh
  fi
else
  echo "[pre-commit] shellcheck not installed — skipped (CI runs it)"
fi
```

**After** (the whole new text; SC1072 discipline kept — no comment line
starts with the word "shellcheck"):

```bash
# The dev-side run of CI's pinned ShellCheck oracle (#907 policy,
# #1676 authority): the hook runs the SAME pinned version CI installs
# (#2240, decision 18) through the documented uvx spelling
# (docs/testing_strategy.org §15), resolved OFFLINE from uv's cache so
# a normal commit never touches the network (#2243). Findings abort
# the commit exactly as CI fails the job; when uvx is absent or the
# pinned wheel is not cached yet, the run is skipped with a notice
# (CI's run stays the authoritative oracle) that names the one
# command which warms the cache. A PATH shellcheck binary is never
# consulted: a version the repo does not pin must not gate commits.
# NOTE for future edits: no comment line may START with the word
# "shellcheck" — the linter parses such a line as a directive and
# fails the whole file (SC1072). Always phrase the leading word
# differently ("the shellcheck step", "a shellcheck run", ...).
pin_spec='shellcheck-py==0.11.0.1'
if command -v uvx >/dev/null 2>&1 \
  && uvx --offline --from "$pin_spec" shellcheck --version >/dev/null 2>&1; then
  echo "[pre-commit] pinned shellcheck lint (uvx, offline cache)"
  uvx --offline --from "$pin_spec" shellcheck -x scripts/*.sh
  # Guarded like the template/digest blocks above: the trimmed
  # fixture repos carry no tests/ dir (#2145).
  if [ -d tests/scripts ]; then
    echo "[pre-commit] pinned shellcheck lint: tests/scripts/*.sh"
    uvx --offline --from "$pin_spec" shellcheck -x tests/scripts/*.sh
  fi
  # The hook itself is in CI's lint set (#2243): self-lint on the
  # same oracle (guarded like the tests/ block for trimmed fixtures).
  if [ -d .githooks ]; then
    echo "[pre-commit] pinned shellcheck lint: .githooks/*"
    uvx --offline --from "$pin_spec" shellcheck -x .githooks/*
  fi
else
  echo "[pre-commit] pinned shellcheck unavailable (uvx absent or pin not cached) — skipped (CI runs it)"
  echo "[pre-commit] to warm the cache once: uvx --from 'shellcheck-py==0.11.0.1' shellcheck --version"
fi
```

Mechanics (measured): the probe doubles as the materialization check —
cached env → exit 0 in ~0.03 s; uncached pin or uvx absent → nonzero →
the skip branch, zero network attempted anywhere in the hook. The three
`uvx` lint invocations are separate so each glob keeps its guard; the
cost is three uvx re-resolutions (~0.03 s each, premise 7) — negligible
against the ~9 s lint itself (premise 6). The block must pass `bash -n`
and the pinned ShellCheck over `.githooks/*` (the hook file is in CI's
lint set — premise 3/§3 D3).

### 4b. `tests/scripts/pre-commit-shellcheck-test.sh` — new fixture test

Four rows, the `commit-clippy-mode-test.sh` shape (`set -euo pipefail`,
`mktemp -d` scratch, `new_fixture_repo` building a trimmed repo with
`scripts/` (two tiny `.sh` files), `.githooks/pre-commit` copied from the
real hook, `docs/`, **no `tests/` dir**, initial commit):

```bash
#!/usr/bin/env bash
# Fixture test for the pre-commit hook's pinned-shellcheck portion
# (#2243). Pins the law, not the notices: with a stub uvx on PATH the
# hook runs the pinned spelling OFFLINE-first (probe `--version`, then
# the `-x` lint carrying `shellcheck-py==0.11.0.1`), findings abort,
# an unmaterializable pin skips, and no PATH binary is consulted.
# Asserted on the stub log and exit codes only (the machine interface,
# commit-clippy-mode-test.sh precedent) — never on notice text.
#
# Usage: tests/scripts/pre-commit-shellcheck-test.sh  (repo root or anywhere)
set -euo pipefail

root="$(cd "$(dirname "$0")/../.." && pwd)"
hook="$root/.githooks/pre-commit"

scratch="$(mktemp -d)"
trap 'rm -rf "$scratch"' EXIT

fail() {
  echo "FAIL: $1" >&2
  exit 1
}

new_fixture_repo() { # new_fixture_repo <name> -> prints repo path
  local repo="$scratch/$1"
  git init --quiet --initial-branch=main "$repo"
  git -C "$repo" config user.email test@example.invalid
  git -C "$repo" config user.name test
  mkdir -p "$repo/scripts" "$repo/.githooks" "$repo/bin"
  printf 'ok\n' >"$repo/scripts/tiny_a.sh"
  printf 'ok\n' >"$repo/scripts/tiny_b.sh"
  cp "$hook" "$repo/.githooks/"
  git -C "$repo" add -A
  git -C "$repo" commit -q -m init
  echo "$repo"
}

# Stub uvx: logs argv, then probe (`--version`) exits UVX_STUB_PROBE_EXIT,
# lint (`-x`) exits UVX_STUB_LINT_EXIT. The hook must never reach the
# lint without a passing probe (rows assert the order via the log).
make_stub() { # make_stub <repo>
  cat >"$1/bin/uvx" <<'STUB'
#!/usr/bin/env bash
printf 'uv-stub invoked: %s\n' "$*" >>"${UVX_STUB_LOG:?}"
case " $* " in
  *' --version '*) exit "${UVX_STUB_PROBE_EXIT:-0}" ;;
esac
exit "${UVX_STUB_LINT_EXIT:-0}"
STUB
  chmod +x "$1/bin/uvx"
}

run_hook() { # run_hook <repo> -> prints hook exit code; hook output to hook.out
  local repo="$1"
  (
    cd "$repo"
    PATH="$repo/bin:$PATH" \
      UVX_STUB_LOG="$repo/uv-stub.log" \
      bash "$repo/.githooks/pre-commit"
  ) >"$repo/hook.out" 2>&1 || true
  # The hook's own verdict, read structurally: fmt/clippy fail in a
  # trimmed fixture (no cargo), so only rows that isolate the
  # shellcheck branch assert exit 0 via the stub cargo below.
  ...
}
```

Stage 2 completes the file per D4; the binding content is the four rows:

- **Row 1 (RED on today's tree)** — stub uvx present, probe exit 0, lint
  exit 0 → hook completes; the log shows the `--version` probe BEFORE the
  lint invocation; EVERY lint invocation logged carries
  `--from shellcheck-py==0.11.0.1` and `-x`. The cargo stub
  (`commit-clippy-mode-test.sh:166-171` pattern) stands in for fmt/clippy
  so the hook's other steps pass in the trimmed repo. Today the hook
  never invokes uvx → no lint in the log → FAIL.
- **Row 2 (GREEN on both trees)** — stub probe exit 1 (pin not
  materializable offline) → hook completes exit 0 and the log contains
  NO lint invocation (a `-x` line would be a FAIL). Pins: cannot-run ⇒
  skip, never abort.
- **Row 3 (RED on today's tree)** — stub probe exit 0, lint exit 42 →
  hook exits nonzero (findings abort the commit). Today the hook never
  invokes uvx → completes 0 → FAIL.
- **Row 4 (GREEN on both trees)** — PATH carries no uvx at all → hook
  completes exit 0 (skip path). Pins: absence never blocks a commit.

End line: `echo "pre-commit-shellcheck fixture: 4/4 ok"`. The script
itself must be shellcheck-clean under the pin and pass `bash -n` (it
lands in CI's lint glob, premise 9).

### 4c. `.github/workflows/ci.yml` — one new step in the fixture cluster

Inserted immediately AFTER the Commit-Clippy-Mode Fixture Test step's
`run:` line (`:218`), BEFORE the PR-Watch Fixture Test step (anchor on
the step NAME lines, never line numbers):

```yaml
      - name: Pre-Commit Pinned Shellcheck Fixture Test
        # Pins the hook's pinned-shellcheck portion (#2243): the uvx
        # offline probe-then-lint order, the pinned wheel spec in every
        # lint invocation, findings-abort, and skip-when-unavailable —
        # exercised against a stub uvx in a throwaway fixture repo (the
        # commit-clippy-mode-test.sh pattern). The runner has no uvx,
        # which is row 4's PATH; the stub makes rows 1-3 hermetic.
        run: bash tests/scripts/pre-commit-shellcheck-test.sh
```

Name carries no `#` (the step-name/comment-truncation trap the sibling
lane `ci/step-names-without-comment-truncation-2026-12-23` is fixing;
do not collide with its renames — §8).

### 4d. `docs/testing_strategy.org` — §15 amendment

Replace the sentence at `:942-943` ("the dev-side pre-commit run is
best-effort (skipped when no =shellcheck= binary is on PATH)") with:

```org
the dev-side pre-commit hook runs the SAME pinned spelling through uvx,
resolved offline from uv's cache (a normal commit never touches the
network; #2243); when uvx is absent or the pinned wheel is not cached
yet the hook skips with a notice, and findings abort the commit exactly
as CI fails the job. A PATH shellcheck binary is never consulted — a
version the repo does not pin must not gate commits.
```

The `#+begin_src` block (`:947-949`) and everything else in §15 stay
byte-equal.

### 4e. The whole allowed diff

`git diff origin/main...HEAD` must name exactly:

```
.artifacts/plans/2026-12-23-pre-commit-shellcheck-pin-plan.md   (this plan)
.githooks/pre-commit                                            (4a)
tests/scripts/pre-commit-shellcheck-test.sh                     (4b)
.github/workflows/ci.yml                                        (4c)
docs/testing_strategy.org                                       (4d)
```

Nothing else. In particular: NO change to CI's two shellcheck steps
(D2), no `scripts/*.sh` change, no `.rs`, no golden/sidecar, no other
workflow, no AGENTS.md change.

### 4f. Proof protocol (stage 2 executes in this order; stage 3 re-runs)

1. **RED**: write §4b fully; run `bash
   tests/scripts/pre-commit-shellcheck-test.sh` on the pre-change tree →
   rows 1 and 3 FAIL (quote both FAIL lines), rows 2 and 4 pass. This is
   the RED evidence for the commit body.
2. **Apply §4a** (hook), §4c (ci.yml step), §4d (docs).
3. **GREEN**: re-run the fixture test → `pre-commit-shellcheck fixture:
   4/4 ok`, exit 0 (quote).
4. **The live hook, once, on this tree**: `uvx --from
   'shellcheck-py==0.11.0.1' shellcheck --version` → `version: 0.11.0`;
   then the documented spelling `uvx --from 'shellcheck-py==0.11.0.1'
   shellcheck -x scripts/*.sh tests/scripts/*.sh .githooks/*` → exit 0,
   captured without pipes (`echo exit=$?`). Baseline was green at plan
   time (premise 6); the post-edit run proves the CHANGED hook file and
   the new test script lint clean under the pin.
5. **`bash -n`** on `.githooks/pre-commit` and on
   `tests/scripts/pre-commit-shellcheck-test.sh` → silent exit 0 each.
6. **Structural lint**: `python3 scripts/check-workflows.py --self-test`
   → all-pass; `python3 scripts/check-workflows.py` → clean (one more
   step than `origin/main`'s count — the new fixture step; every other
   count equal).
7. **Sibling fixture stays green**: `bash
   tests/scripts/commit-clippy-mode-test.sh` → 10/10 ok (its hook runs
   now take the new lint path on boxes with uvx — the fixture files are
   lint-clean; on CI runners uvx is absent and row 4's skip path holds,
   as today).
8. **Diff-scope proof**: `git diff origin/main...HEAD --stat` → exactly
   the five files of §4e.
9. **CI's own proof (the direct one)**: the PR's first `Code Quality &
   Linting` run must show the new `Pre-Commit Pinned Shellcheck Fixture
   Test` step green (the runner exercises rows 1-4 hermetically via the
   stub), and the two pinned shellcheck steps unchanged and green. CI
   cannot be run locally; stage 3 states this and the dispatcher's check
   watch reads the log.

## 5 Named tests (exact)

No Rust/UI test is added, changed, or weakened; no golden, sidecar, or
golden-ledger surface exists in the diff; `scripts/mutation-accepted.txt`
is untouched. The chunk's named checks (exact spellings, exact expected
outcomes) are §4f items 1-9, plus:

- `python3 scripts/check-workflows.py --self-test` and the plain run —
  pass/clean, with the step-count delta accounted (§4f item 6).
- `bash tests/scripts/commit-clippy-mode-test.sh` → 10/10 ok (§4f item
  7) — the neighbouring hook-behaviour fixture must not regress.

## 6 Goldens and snapshots

None. The diff has no UI crate byte, no `.rs`, no golden PNG, no
`.geometry.toml` sidecar, no golden-ledger entry.

## 7 Gates

Stage 2 and stage 3 run, and quote in their reports:

1. The RED and GREEN fixture runs (§4f items 1, 3).
2. The pinned-shellcheck proof pair (§4f item 4), quoting `version:
   0.11.0` and `exit=0` (captured without pipes).
3. `bash -n` on both changed shell files (§4f item 5).
4. Both `check-workflows.py` invocations (§4f item 6).
5. The commit-clippy-mode fixture (§4f item 7).
6. The workspace suite as `scripts/run-quality-gates.sh cargo nextest
   run --workspace` (background + poll; the diff has no `.rs` — the
   suite proves the tree stays whole). Flock deferral (#879): when the
   lock is contended and no other useful work remains, commit all landed
   work, report "gate deferred: lock held by <holder>", and end the
   stage.
7. The pre-commit hooks on every commit (automatic; never
   `--no-verify`). This lane's commits are docs-only per
   `commit-clippy-mode.sh`; in a never-built lane the clippy step SKIPS
   (#2211 decision 19 — premise 11), so the 16 GB floor does not gate
   them; if the suite ran first and warmed the branch target dir, the
   verdict becomes `preflight` (floor-checked, seconds) — the mode
   script's printed verdict in the commit output is the evidence either
   way.
8. Stage 3 additionally: the dupscan stand-in `python3 -I -B
   /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10` — the diff
   has no `.rs`, so expect vacuous-clean (exit 0, no `counted:` line
   above zero); anything else means the diff scope is wrong: stop and
   report.
9. No cargo command runs bare: everything through
   `scripts/memory-gate.sh` / `scripts/run-quality-gates.sh`. No
   coverage trio locally (CI's Code Coverage job is the oracle). Never
   `cargo mutants`.

## 8 Sibling overlap and cut order

- **`ci/step-names-without-comment-truncation-2026-12-23`** (on
  origin): renames steps incl. hunks at `ci.yml @@ -103` and
  `@@ -164` (the latter's context neighbours the Shellcheck run step).
  This chunk adds one step in the fixture cluster (~`:218-232`) with a
  `#`-free name. Hunks line-disjoint (premise 12); expected rebase-clean.
  If git conflicts anyway, re-anchor on the step NAME lines (`Commit-
  Clippy-Mode Fixture Test`, `PR-Watch Fixture Test`), never line
  numbers, and keep this chunk's step name `#`-free.
- **`docs/journey-a11y-read-law-2026-12-23`** (on origin): one hunk in
  `testing_strategy.org` at `@@ -251`; §15 sits at `:936-950` — disjoint.
- **Dozens of other 2026-12-23 lanes exist** (branch list measured);
  none touches `.githooks/`, `tests/scripts/`, or this chunk's two doc/
  workflow regions (checked via `git diff --stat` per branch — only the
  two above produce a diff on this chunk's paths).
- **Cut order**: no dependency on any sibling; stage 3 rebases onto the
  fetched `origin/main` at ship time and re-verifies the two step-name
  anchors.

## 9 Mutation hand-off note

No mutation surface: the diff contains no Rust. No `cargo mutants`
shard, list, or accept-list entry belongs to this chunk, and the
standing ban holds — implementation and review agents never run
`cargo mutants` (operator ruling 2026-12-16, AGENTS §10); §12's prompts
restate it. Nothing to hand off.

## 10 Explicit non-goals and filed findings

Non-goals (deliberately, with reasons):

1. **CI's two shellcheck steps stay byte-equal** (D2) — the pin, the
   assert, and the run block are decision 18's landed shape; touching
   them would re-open a settled policy.
2. **No severity filter anywhere** — info findings keep failing CI and
   now the hook (the PR #2236 law).
3. **No PATH-shellcheck fallback or version-compare branch** (§11
   options 2/3, rejected) — the hook has exactly one oracle or none.
4. **No online bootstrap branch in the hook** (D1's default) — zero
   network ever; the operator may add it as §11.1's sub-choice.
5. **No diff-scoped linting** (linting only staged shell files) — the
   hook's and CI's oracle is the full corpus; scoping the hook's set
   would make the dev-side gate weaker than CI's, the opposite of this
   chunk's direction. The per-commit cost is bounded and measured
   (premise 6).
6. **No uv adoption in CI, no change to the pipx install** — the runner
   image has no uv (#2240 §2 premise 8; decision unchanged).
7. **Landed plan artefacts keep their historical text** (the #2240 plan
   records the original scope cut; dated records are not rewritten).

Filed findings from this planning stage: **none new.** The chunk IS
issue #2243; no out-of-scope work was discovered beyond what §10 already
records. (The #2240-planning-stage's other residuals were already filed:
#2240 closed by PR #2247, #2226 resolved by it, #2243 is this chunk.)

## 11 Needs a ruling

**This is a tool-policy question for the operator, and the dispatcher
holds the chunk until it is ruled.** What the pre-commit hook executes on
every developer's machine on every commit is the same class of decision
as CI's own pin (decision 18) — per the dispatcher's law, a tool-policy
change is never taken under the dispatcher's standing authorization, even
for an internal-only chunk. The stage prompts (§12) carry a precondition
line to that effect.

**Does a user see it: NO.** This is a developer-side git hook; nothing
in the shipped app changes; internal-only.

The options, with their measured costs:

1. **The hook runs the pinned uvx spelling, offline-cache-first, skip
   with notice when unavailable** (§3 D1; RECOMMENDED).
   - *Offline developer, warm cache*: works — measured 0.03 s
     resolution + ~9 s lint, zero network (`--offline`, premise 7).
   - *Offline developer, cold cache*: skip + notice naming the warm-up
     command; commit proceeds; CI still gates.
   - *Developer without uv*: skip + notice — the same shape as today's
     no-binary boxes; never blocks a commit.
   - *Developer with a distro shellcheck but no uv*: skipped — the
     version-agnostic binary is retired, not trusted (today such a box
     hard-gates commits against, e.g., apt's 0.12: the #2173 direction
     bites locally; option 2's only win is the transient case of a
     distro shipping exactly 0.11.0).
   - *CI*: unchanged.
   - *Cost*: ~9-10 s added to every commit on a uv box (0 s on this box
     tonight, which skips); ~0.1 s uvx overhead included.
   - *Sub-choice for the operator*: §11.1 — add a one-time online
     bootstrap branch (first-ever run may fetch from PyPI with a printed
     notice) instead of requiring the manual warm-up. Default: omitted
     (zero network ever).
2. **Keep the PATH lookup but compare `shellcheck --version` with the
   pin; skip with a loud notice on mismatch.** Offline: fine. No-uv dev
   with a 0.11.0 distro binary: keeps lint coverage (the one case option
   1 skips). No-uv dev with 0.12+ (today's common Linux shape, and every
   future image): skipped — same outcome as option 1 there, for more
   code (version parsing, compare, mismatch notice) and a second
   behaviour surface to test. The advantage decays with every distro and
   runner-image bump.
3. **Pinned uvx preferred, PATH binary fallback** (issue candidate 2).
   Preserves exactly the named skew on every no-uv box that has a
   distro binary — the most common Linux dev shape — plus two
   acquisition paths and two test surfaces. Rejected on the class
   argument: a fallback is the bug wearing a fallback's clothes.
4. **Keep today's behaviour** (optionally with issue candidate 3's
   version echo in the run line). Zero cost, zero closure; the latent
   class stays (two recorded bites: #2173, PR #2236). This was #2240's
   deliberate scope cut; filing #2243 was the documentation of the
   residual — keeping it means the issue stays open forever.

**Recommendation: option 1** (with the §11.1 sub-choice left to the
operator's ruling). It is the only option that makes decision 18's "ONE
ShellCheck version on both sides" true on all three surfaces (CI, the
documented local spelling, the hook), it is offline-safe by
construction, and its skip path degrades to exactly today's behaviour on
every box without uv.

**11.1 The sub-choice inside option 1** (rule on it with the main
question):

- **1a (default): zero network, ever.** The hook probes `--offline`
  only; a cold cache means skip-with-notice until the developer (or any
  agent run — the box rules already point agents at the pinned spelling)
  warms the cache once.
- **1b: one-time self-bootstrap.** When the offline probe fails but an
  online `uvx --from 'shellcheck-py==0.11.0.1' shellcheck --version`
  succeeds, run the lint online (one PyPI fetch, printed notice, cached
  from then on); only when both probes fail does the hook skip. Pro: a
  fresh uv install self-heals. Con: a commit may wait on a PyPI fetch —
  the very shape #2240's D6 rejected, though bounded to once per
  machine; one more branch in the hook and one more fixture row.

## 12 Stage prompts

### 12a. Stage 2 prompt (implementer)

```text
You are the stage-2 IMPLEMENTATION agent for #2243 ("the pre-commit hook
runs the pinned ShellCheck via uvx") in the taskboard repo. The accepted
plan is .artifacts/plans/2026-12-23-pre-commit-shellcheck-pin-plan.md on
your branch; its §2 (verified premises), §3 (binding decisions D1–D6),
§4 (the whole allowed diff + proof protocol) are normative. Do not
redesign.

PRECONDITION (the ruling): the operator's ruling on #2243 must be
recorded on the issue selecting plan §11 option 1 (and, if addressed,
the §11.1 sub-choice). If the ruling selected a different option, or
selected option 1 WITH the 1b bootstrap, STOP and report — the plan
needs a stage-1 revision first; do not improvise the delta. Quote the
ruling in your report.

THE CWD TRAP: the shell tool resets its working directory between
commands. EVERY command must start with
`cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-ci-pre-commit-pinned-shellcheck-2026-12-23 && `
(the worktree exists on branch ci/pre-commit-pinned-shellcheck-2026-12-23,
base e7c9c9f4b; if it is missing, recreate it with
`git worktree add -b ci/pre-commit-pinned-shellcheck-2026-12-23-v2 /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-ci-pre-commit-pinned-shellcheck-2026-12-23-v2 origin/main`
per AGENTS §8 — never reuse a landed branch name, never
`git worktree add <path> main`). Do NOT run scripts/worktree-doctor.sh.
Work only in this worktree; never the main checkout
(/home/viktoria/src/taskboard is STALE — never measure there), never
another worktree. NO push, NO pull request — stage 3 ships. Never
`--no-verify`. Never edit scripts/mutation-accepted.txt. NEVER run
cargo mutants in any form (operator ruling 2026-12-16, AGENTS §10). Any
cargo command goes through `scripts/memory-gate.sh`; the full suite
only as `scripts/run-quality-gates.sh cargo nextest run --workspace`.
Never the coverage trio (CI's Code Coverage job is the oracle, operator
ruling 2026-12-04). Scratch under /var/tmp, never /tmp (#1043).
SHELL SCRIPTS ARE SHELLCHECK-GATED: the local proof spelling is the
PINNED one — `uvx --from 'shellcheck-py==0.11.0.1' shellcheck ...`
(docs/testing_strategy.org §15) — run it over the changed shell bytes
and quote the version line (`version: 0.11.0`). No comment line in
.githooks/pre-commit may START with the word "shellcheck" (SC1072,
hook lines 45-48).

1. Read AGENTS.md (§5, §7, §8, §10), docs/agent_dispatch.org §2, and
   the plan §§2–4 + §7. Then read the seams you edit:
   .githooks/pre-commit:40-60 (the portion you replace), the
   #2145 guard and the #2211 clippy-mode case block below it (you
   touch neither), tests/scripts/commit-clippy-mode-test.sh (the
   fixture pattern you copy — new_fixture_repo, the cargo stub, the
   stub-log assertions), .github/workflows/ci.yml:186-232 (the
   fixture-step cluster you insert into), and
   docs/testing_strategy.org §15 (:936-950).

2. TDD, in plan §4f's order: write
   tests/scripts/pre-commit-shellcheck-test.sh fully (plan §4b —
   four rows, stub uvx, stub-log assertions only, no text
   assertions); run `bash tests/scripts/pre-commit-shellcheck-test.sh`
   and QUOTE the RED (rows 1 and 3 FAIL today: the hook never invokes
   uvx). Then apply plan §4a EXACTLY (the hook block, byte-for-byte
   including the SC1072 note), §4c EXACTLY (the ci.yml step, anchored
   on the Commit-Clippy-Mode / PR-Watch step NAME lines), §4d EXACTLY
   (the §15 sentence swap). Re-run the fixture test → QUOTE the GREEN
   (`pre-commit-shellcheck fixture: 4/4 ok`).

3. Proof protocol (plan §4f items 4-8), evidence quoted in your
   report: the pinned version line and the full-corpus lint (`exit=0`,
   captured without pipes — the CHANGED hook and the new test must
   lint clean under the pin), `bash -n` on both changed shell files,
   both check-workflows invocations (clean; the step count is
   origin/main's + 1 — say so), the commit-clippy-mode fixture
   (10/10 ok), `git diff origin/main...HEAD --stat` naming exactly the
   plan file, the hook, the fixture test, ci.yml and
   testing_strategy.org.

4. Gates per the long-command discipline — binding, restated verbatim:
   no coverage trio outside CI (CI's Code Coverage check is the
   oracle); the dispatcher owns the CI watch and teardown, your scope
   ends before that; every cargo invocation routes through
   scripts/memory-gate.sh, the full suite only as
   scripts/run-quality-gates.sh cargo nextest run --workspace (the
   diff has no .rs — the suite proves the tree stays whole; background
   + poll); any subagent command expected over ~5 minutes runs
   backgrounded with short interleaved polls and useful work between
   polls, and you commit all landed work BEFORE beginning any wait;
   flock deferral (#879) — when the gate lock is contended and no
   other useful work remains, never block: commit all landed work,
   report "gate deferred: lock held by <holder>", and end the stage.
   Your commits are docs-only per commit-clippy-mode.sh: in this
   never-built lane the hook's clippy step SKIPS (#2211 decision 19);
   quote the mode line from the commit output.

5. ONE implementation commit (plan D6) on top of the plan's docs(plan)
   commit. Subject:
   `ci(hooks): pre-commit lints with the pinned shellcheck via uvx (#2243)`
   with a body recording: the operator's ruling (issue URL + date +
   option), the RED run's two FAIL lines, the GREEN run's 4/4 line,
   the pinned lint exit=0 + version line, both bash -n results, both
   check-workflows verdicts, the commit-clippy-mode 10/10 line, and
   the diff-stat. Every commit must build and pass hooks standalone
   (rebase-merge hygiene).

6. Backlog issues: open/comment on `backlog:` GitHub issues
   autonomously for any out-of-scope finding (AGENTS §7 standing
   authorization — "no push" never means "no issues"; search first with
   `gh issue list --search`, run gh from inside the lane, report the
   numbers).

Report: per-edit confirmation (§4a/§4b/§4c/§4d) or any deviation and
why, the ruling quoted, the §4f evidence quoted, the suite summary line
(or the flock-deferral note), the commit SHA.
```

### 12b. Stage 3 prompt (reviewer)

```text
You are the stage-3 REVIEW agent for #2243 (branch
ci/pre-commit-pinned-shellcheck-2026-12-23, the pre-commit hook runs the
pinned ShellCheck via uvx). The accepted plan is
.artifacts/plans/2026-12-23-pre-commit-shellcheck-pin-plan.md on the
branch; §3 (D1–D6), §4 (allowed diff + proof protocol), §5–§8 are the
acceptance criteria. Review; do not redesign.

PRECONDITION (the ruling): the operator's ruling on #2243 must be
recorded on the issue selecting plan §11 option 1. If it selected
otherwise, STOP and report — do not review against an unruled shape.

THE CWD TRAP: the shell tool resets its working directory between
commands. EVERY command must start with
`cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-ci-pre-commit-pinned-shellcheck-2026-12-23 && `
Never touch the main checkout (/home/viktoria/src/taskboard is STALE)
or another worktree. NO push except your PR's head branch in the ship
step; never `--no-verify`; never edit scripts/mutation-accepted.txt;
NEVER run cargo mutants in any form (operator ruling 2026-12-16);
never run the coverage trio; scratch under /var/tmp; SHELL SCRIPTS ARE
SHELLCHECK-GATED and the local proof spelling is the PINNED one:
`uvx --from 'shellcheck-py==0.11.0.1' shellcheck ...` — quote the
version line. Do NOT run scripts/worktree-doctor.sh. Your scope ENDS
at PR-open: you do NOT watch CI — the dispatcher owns the check watch,
teardown, and at-merge issue closures (#2243 via the PR's Closes line).

1. Begin by rebasing: `git fetch origin --prune`, rebase onto
   origin/main (drop already-merged duplicates; resolve only real
   conflicts), push `--force-with-lease` only if history was rewritten
   (never plain `--force`). The plausible collision is the sibling lane
   ci/step-names-without-comment-truncation-2026-12-23 (its ci.yml
   hunks rename steps at ~:103 and ~:164; this chunk's step sits in the
   fixture cluster ~:218-232) — after the rebase, re-verify the two
   step NAME anchors (`Commit-Clippy-Mode Fixture Test`,
   `Pre-Commit Pinned Shellcheck Fixture Test`) and say so in your
   report.

2. Read AGENTS.md (§5, §7, §8, §10) and the plan. Review the full
   post-rebase diff `git diff origin/main...HEAD` against plan §4e:
   exactly five files (the plan, .githooks/pre-commit,
   tests/scripts/pre-commit-shellcheck-test.sh,
   .github/workflows/ci.yml, docs/testing_strategy.org), nothing else.

3. Functional focus (this chunk's specific traps, not generic advice):
   (a) CI's two shellcheck steps are BYTE-EQUAL to origin/main —
       the pipx install with its `grep -Fx 'version: 0.11.0'` assert
       and the `shellcheck -x scripts/*.sh tests/scripts/*.sh
       .githooks/*` run block; only the new fixture step was added;
   (b) the hook consults NO PATH shellcheck anywhere in the new block:
       `command -v shellcheck` must appear nowhere; the probe is
       `uvx --offline --from 'shellcheck-py==0.11.0.1' shellcheck
       --version` and the lint invocations carry the pin spec and `-x`
       with CI's exact globs;
   (c) the `-d tests/scripts` and `-d .githooks` guards survive (the
       trimmed fixture repos depend on them — #2145's lesson);
   (d) no comment line in the hook starts with the word "shellcheck"
       (SC1072 — grep the added lines);
   (e) the fixture test asserts stub-log structure and exit codes
       only — no notice-text assertions (AGENTS §5); its four rows
       match plan §4b exactly (probe-before-lint order, pin spec in
       every lint line, findings-abort, skip-when-unavailable,
       absence-never-blocks);
   (f) §15's amended sentence matches plan §4d and the begin_src
       block is byte-equal;
   (g) no test weakened or deleted; no severity filter anywhere;
       nothing outside §4e.

4. Code-quality mandate (verbatim, binding): beyond functional review,
   evaluate (a) code quality: naming, comment discipline (comments
   state constraints, not narration), idiomatic use of the approved
   stack, no dead code or speculative generality; (b) the Single
   Responsibility Principle: the hook owns the gate behaviour, the
   fixture test owns the law's proof, ci.yml owns the wiring, §15 owns
   the spelling's durable home — neither duplicates another's content
   beyond the one cross-reference; (c) a single level of abstraction
   per body. Findings are fixed on the branch (amend into the chunk's
   commit — no duplicate-subject fixups), then the proofs re-run.

5. Re-run the proofs yourself (plan §4f/§7): the fixture test 4/4, the
   pinned version line + full-corpus lint (exit=0 without pipes), both
   bash -n runs, both check-workflows invocations, the
   commit-clippy-mode fixture 10/10, the workspace suite
   `scripts/run-quality-gates.sh cargo nextest run --workspace`
   (background + poll; flock-defer per #879 if contended — report
   "gate deferred: lock held by <holder>" and end cleanly if so), and
   the dupscan stand-in
   `python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10`
   (no `.rs` in the diff: expect vacuous-clean — exit 0 and no
   `counted:` line above zero; anything else is a finding). Any
   failure is a finding.

6. Ship: push the branch, open the PR to main with gh — title
   `ci(hooks): pre-commit lints with the pinned shellcheck via uvx (#2243)`;
   body summarises: the ruling (option 1, §11.1 sub-choice as ruled,
   with the issue link and date), the shape (offline-cache-first probe,
   CI's exact globs now incl. .githooks/*, findings abort, skip with a
   warm-up notice, PATH binary retired), the evidence (the §4f lines),
   and the note that the PR's own first Code Quality & Linting run is
   the direct CI proof (the new fixture step green; the two pinned
   steps unchanged and green). Close with exactly: `Closes #2243`. Do
   not link any other issue with a close keyword. main is
   branch-protected: never merge.

7. Backlog issues: open/comment on `backlog:` GitHub issues
   autonomously for any out-of-scope finding (AGENTS §7 standing
   authorization); list the numbers in your report.

Report: verdict, findings (functional + mandate), what you fixed, PR
URL, the rebase outcome, worktree state.
```

## 13. Completion bookkeeping (dispatcher actions at landing)

- Merge closes **#2243** (`Closes #2243` in the PR body).
- The stage-1 comment on #2243 carries the plan permalink as a branch
  copy — the dispatcher repoints it at main after the merge.
- Nothing else: no ADR, no architecture.org/README amendment, no
  backlog annotation (the chunk closes the issue that documented the
  residual). The dispatcher's out-of-repo box-rules file already points
  agents at the pinned spelling — no dispatcher-side edit needed.
