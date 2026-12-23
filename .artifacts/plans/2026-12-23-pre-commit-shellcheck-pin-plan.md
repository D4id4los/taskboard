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
  spellchecking", 2026-12-22). **Ruled — decision 22** (operator,
  2026-12-23, 11:24 CET,
  [issuecomment-7988932744](https://github.com/D4id4los/taskboard/issues/2243#issuecomment-7988932744)):
  option 1 WITH the §11.1 **1b** bootstrap; quoted verbatim in §11. This
  revision is that plan.
- **Branch**: `ci/pre-commit-pinned-shellcheck-2026-12-23`, base
  `e7c9c9f4b` (fetched origin/main at lane creation), rebased 2026-12-23
  onto `origin/main` `49a9a77b8` (37 commits replayed, range-diff clean:
  `e1802177b = 4186afc83`). The replay touches none of this chunk's
  files' behaviour: the hook's shellcheck portion (`:40-60`) and the
  fixture-pattern anchors are byte-unchanged; landed sibling lanes moved
  line NUMBERS only (§2's re-verification note carries the current
  anchors).
- **Merge class**: **internal-only — RULED (decision 22); merges on
  green.** No ruling remains open (§11).
- **Status**: READY FOR STAGE 2 — revised 2026-12-23 for the ruled 1b
  bootstrap: offline probe first, one bounded online attempt when the
  cache is cold, skip-with-notice only when it cannot run at all (no
  uvx / no network), the notice naming which. Every technical decision
  is bound by measured facts (§2) and the recorded ruling (§11).

## 1 Scope

One deliverable commit (plus this plan) on
`ci/pre-commit-pinned-shellcheck-2026-12-23`:

1. **`.githooks/pre-commit`** — the shellcheck portion (`:40-60`) stops
   running whatever `shellcheck` binary is on PATH and instead runs CI's
   exact pinned oracle through uvx, offline from uv's cache; when the
   pinned wheel is not cached yet it bootstraps ONCE — a single bounded
   online uvx probe fetches it from PyPI with a printed notice, cached
   from then on (decision 22's 1b); findings abort the commit; skip with
   a notice ONLY when it cannot run at all (uvx absent, or both probes
   failed — no network), and the notice names which. The lint set widens
   to CI's exact glob set (adds `.githooks/*` — the hook starts linting
   itself, as CI already does).
2. **`tests/scripts/pre-commit-shellcheck-test.sh`** — new fixture test
   pinning the portion's behaviour law (stubbed `uvx`, the
   `commit-clippy-mode-test.sh` pattern): the pinned spelling is what
   runs, the cache is cold → one bootstrap then offline from then on,
   findings abort, skip only when it cannot run at all, and a PATH
   binary is never consulted.
3. **`.github/workflows/ci.yml`** — one new lint-job step registering the
   fixture test (`bash tests/scripts/pre-commit-shellcheck-test.sh`),
   inserted next to the Commit-Clippy-Mode Fixture Test step. CI's two
   pinned shellcheck steps (`ci.yml:130-166` post-rebase) stay
   **byte-equal**.
4. **`docs/testing_strategy.org`** — §15's best-effort sentence
   (`:963-964`) is amended: the dev-side hook now runs the same pinned
   spelling (cache-first law, the one-time bounded bootstrap, the
   skip-only-when-impossible conditions), not "whatever binary is on
   PATH".
5. **This plan** under `.artifacts/plans/`.

Effect: decision 18's "ONE ShellCheck version on both sides" stops
excluding the hook lane. On any box with `uvx` the commit gate runs the
same binary, version, and glob set CI runs — a warm cache resolves
offline, and a cold cache self-heals once (the ruled 1b bootstrap, one
bounded PyPI fetch) then stays offline; on a box without `uvx` the hook
says so loudly instead of silently linting with (or without) an
unrelated version. The recorded divergence class — 0.12 flags what
0.11 does not (#2173), 0.11 flags what 0.12 does not (PR #2236's six info
findings) — becomes structurally impossible *at commit time*, not only at
CI time.

## 2 Verified premises

All facts measured on THIS tree (base `e7c9c9f4b`, worktree
`taskboard-WT-ci-pre-commit-pinned-shellcheck-2026-12-23`) or quoted from
a landed record; nothing recalled. Measured 2026-12-23, 04:39–04:55 CET.

**Re-verified 2026-12-23 after the revision rebase onto `origin/main`
`49a9a77b8` (37 commits replayed; the plan commit replayed clean,
`e1802177b = 4186afc83`).** The hook's shellcheck portion (`:40-60`) and
the fixture-pattern anchors (`commit-clippy-mode-test.sh` `:41`,
`:166-171`, `:190-191`, `:206`) are byte-unchanged. The landed sibling
lanes (#2230's two arrival-order fixture steps, the step-name renames,
the a11y-read-law doc lane) moved line numbers only: ci.yml's pinned
shellcheck steps are now `:130-149` (install + assert) and `:151-166`
(run block; the `shellcheck -x scripts/*.sh tests/scripts/*.sh
.githooks/*` line at `:166`); the fixture-step cluster is `:188-295`
with the Commit-Clippy-Mode step at `:213-219` (its `run:` line `:219`;
PR-Watch at `:234` — the new Lane-Watch Self-Test and
Toolchain-Freshness Self-Test steps landed between the two anchors,
name-anchored insertion unaffected); docs/testing_strategy.org §15 now
starts at `:957`, its best-effort sentence is `:963-964`, and the
begin_src spelling block is `:969-971`. Rows 3, 5, 9 and 10's stale
numbers map to these; premise 12's disjointness claim was proven by the
clean replay. Nothing else touched `scripts/`, `tests/scripts/`, or
`.githooks/` since 03:00 UTC (checked: `git log --oneline origin/main
--since='2026-12-23 03:00' -- scripts/ tests/scripts/ .githooks/`).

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

- **D1 — The hook runs the pinned uvx spelling, cache-first with a
  one-time online bootstrap (decision 22's option 1 + 1b).** When `uvx`
  is on PATH AND `uvx --offline --from 'shellcheck-py==0.11.0.1'
  shellcheck --version` succeeds (the offline probe: a cached env
  resolves with zero network — 0.025 s re-measured today, premise 7),
  the hook runs the pinned lint over CI's exact glob set; a lint failure
  (any finding) aborts the commit — the gate is honest because the
  probes separate "cannot run" (skip) from "findings" (abort). When the
  offline probe fails (cold cache), the hook makes **ONE online
  attempt** — `uvx --from 'shellcheck-py==0.11.0.1' shellcheck
  --version`, bounded by `timeout` (bound and seam in §4a; `timeout` is
  coreutils here, measured `/usr/bin/timeout` uutils 0.8.0) — with a
  printed notice: one PyPI fetch, and the wheel it materializes serves
  every later commit offline (premise 7's online-then-offline pattern;
  stage 2 proves it end-to-end in a fixture-owned cache, §4f item 8).
  Only when `uvx` is absent, or BOTH probes fail (no network), does the
  hook skip — with a notice that names which (uvx absent vs. no
  network). Decisions the ruling required, recorded here:
  (i) *the time bound*: the online attempt runs under
  `timeout "${PRE_COMMIT_UVX_ONLINE_TIMEOUT_SECS:-15}"` — 15 s default;
  the env seam exists for the fixture's timeout row (the testing law's
  inject-a-clock-seam) and is never set in production;
  (ii) *never blocks*: both probes sit inside `if` conditions, so any
  nonzero exit — fetch error, `timeout`'s 124, a missing `timeout(1)`'s
  127 — lands in the skip branch; a failed or timed-out attempt never
  blocks the commit (on a cold+offline box the cost is one bounded
  attempt per commit until a networked run warms the cache — the
  ruling's accepted shape);
  (iii) *no credential leak*: the notices print fixed strings only —
  never an environment value, a path, or `$PIN_SPEC`-derived expansion
  beyond the literal pin;
  (iv) *the lint is always offline*: the lint invocations carry
  `--offline` on BOTH paths — the bootstrap probe just materialized the
  cache, so the offline lint resolves it (uniform argv: every lint
  carries `--offline`, the pin spec, and `-x`; §4f item 8 demonstrates
  the online-probe → offline-lint sequence with the real uv).
  Rationale, measured: (a) decision 18's law is one version on both
  sides; the hook now enforces it on the third surface; (b) the
  offline-first probe keeps the warm path deterministic — a normal
  commit never waits on, or fails on, a PyPI round-trip (premise 7);
  (c) the online attempt is bounded to once per cache state and never
  blocking; (d) a PATH `shellcheck` binary is never consulted — a
  distro 0.12 binary silently gating commits against the wrong oracle
  is exactly the class being closed (premise 8), and the PATH-binary
  options stay rejected (§10, unchanged by the ruling). Degradation
  note: on a box without `timeout(1)` (stock macOS) the bootstrap
  attempt degrades to the skip-with-notice path — safe, never blocking;
  the dev platform (Linux) and CI runners ship coreutils.
- **D2 — CI's two pinned shellcheck steps stay byte-equal**
  (`ci.yml:130-166` post-rebase). The chunk does not touch CI's oracle —
  it pulls the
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
  text assertions on notices, per AGENTS §5). Six rows, §4b (the four
  ruled paths, the bootstrap-once fetch-counter proof, and the timeout
  bound). The stub log is the bite-proof surface: any drift in the pin
  spec, the probe order, the bootstrap-once law, or the skip law
  re-reddens a row.
- **D5 — §15's best-effort sentence is amended, nothing else in docs.**
  The sentence `:963-964` becomes the new law (same pinned spelling as
  CI, cache-first offline, the one-time bounded online bootstrap with a
  printed notice, findings abort, skip-with-notice ONLY when uvx is
  absent or both probes failed, naming which); the `#+begin_src` block
  (`:969-971`) stays byte-equal — it is already the exact spelling the
  hook's lint runs. Landed plan artefacts (#2240's plan) keep their
  historical text (untouched, per the #2240 plan's own §10.5
  precedent).
- **D6 — One implementation commit, standalone-correct under rebase
  merges** (AGENTS §8 commit hygiene): hook + fixture test + ci.yml step
  + §15 amendment land together as `ci(hooks): pre-commit lints with the
  pinned shellcheck via uvx (#2243)`, body quoting the RED run (rows
  1-5 fail on the pre-change tree, row 6 passes), the GREEN run, and
  the §4d/§4f proofs.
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
# (docs/testing_strategy.org §15), cache first (#2243, decision 22):
# on a warm uv cache the whole run resolves OFFLINE and a normal
# commit never touches the network. When the pinned wheel is not
# cached yet, the hook bootstraps ONCE: a single bounded online uvx
# probe (PRE_COMMIT_UVX_ONLINE_TIMEOUT_SECS, default 15 s) fetches it
# from PyPI with a printed notice, and every later commit resolves
# from the cache again. The run is skipped with a notice only when it
# cannot run at all — uvx is absent, or both the offline and the
# online probe failed (no network) — and the notice names which; a
# failed or timed-out attempt never blocks the commit. Findings abort
# the commit exactly as CI fails the job. A PATH shellcheck binary is
# never consulted: a version the repo does not pin must not gate
# commits.
# NOTE for future edits: no comment line may START with the word
# "shellcheck" — the linter parses such a line as a directive and
# fails the whole file (SC1072). Always phrase the leading word
# differently ("the shellcheck step", "a shellcheck run", ...).
pin_spec='shellcheck-py==0.11.0.1'
run_pinned_lint() {
  echo "[pre-commit] pinned shellcheck lint (uvx, resolved offline)"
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
}
if command -v uvx >/dev/null 2>&1; then
  if uvx --offline --from "$pin_spec" shellcheck --version >/dev/null 2>&1; then
    run_pinned_lint
  elif timeout "${PRE_COMMIT_UVX_ONLINE_TIMEOUT_SECS:-15}" \
      uvx --from "$pin_spec" shellcheck --version >/dev/null 2>&1; then
    echo "[pre-commit] pinned shellcheck: fetched the pinned wheel once (one PyPI fetch); cached for every later commit"
    run_pinned_lint
  else
    echo "[pre-commit] pinned shellcheck unavailable (no network for the one-time fetch) — skipped (CI runs it)"
  fi
else
  echo "[pre-commit] uvx not installed — pinned lint skipped (CI runs it)"
fi
```

Mechanics (measured): the offline probe doubles as the materialization
check — cached env → exit 0 in ~0.03 s (premise 7; 0.025 s re-measured
2026-12-23); cold cache or uvx absent → nonzero → the bootstrap branch
or the skip branch. The online attempt is bounded by
`timeout "${PRE_COMMIT_UVX_ONLINE_TIMEOUT_SECS:-15}"`; the seam exists
for the fixture's timeout row (§4b row 5) and is never set in
production; a timeout kill (124), a fetch error, or a missing
`timeout(1)` (127) all land in the skip branch — a failed or timed-out
attempt never blocks the commit, and on a cold+offline box the cost is
one bounded attempt per commit until a networked run warms the cache.
The three lint invocations stay inside one function so each glob keeps
its guard and the two success paths share one body (no duplicated lint
block); the cost is three uvx re-resolutions (~0.03 s each, premise 7)
— negligible against the ~9 s lint itself (premise 6). The block must
pass `bash -n` and the pinned ShellCheck over `.githooks/*` (the hook
file is in CI's lint set — premise 3/§3 D3).

### 4b. `tests/scripts/pre-commit-shellcheck-test.sh` — new fixture test

Six rows, the `commit-clippy-mode-test.sh` shape (`set -euo pipefail`,
`mktemp -d` scratch, `new_fixture_repo` building a trimmed repo with
`scripts/` (two tiny `.sh` files plus the helper scripts the end-to-end
hook invokes by repo-relative path — `commit-clippy-mode.sh`,
`memory-gate.sh`, `gate-lock-liveness.sh`, `check_slint_tokens.py`, the
same copies the real pattern makes, `commit-clippy-mode-test.sh:38-43`),
`.githooks/pre-commit` copied from the real hook, `docs/`, **no
`tests/` dir**, initial commit; stub `uvx` and stub `cargo` on PATH):

```bash
#!/usr/bin/env bash
# Fixture test for the pre-commit hook's pinned-shellcheck portion
# (#2243, decision 22). Pins the law, not the notices: with a stub uvx
# on PATH the hook probes --offline first, bootstraps ONCE online when
# the cache is cold (bounded attempt), lints offline on both paths
# carrying shellcheck-py==0.11.0.1 and -x, aborts on findings, skips
# only when it cannot run at all (no uvx / no network), and a
# bootstrap never fetches twice. Asserted on the stub log and exit
# codes only (the machine interface, commit-clippy-mode-test.sh
# precedent) — never on notice text.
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
  # The hook runs end-to-end and invokes these by repo-relative path
  # (the commit-clippy-mode-test.sh pattern, :38-43).
  cp "$root/scripts/commit-clippy-mode.sh" \
     "$root/scripts/memory-gate.sh" \
     "$root/scripts/gate-lock-liveness.sh" \
     "$root/scripts/check_slint_tokens.py" \
     "$repo/scripts/"
  cp "$hook" "$repo/.githooks/"
  git -C "$repo" add -A
  git -C "$repo" commit -q -m init
  echo "$repo"
}

# Stub uvx: logs argv, then routes on the shape —
#   `--version` WITH `--offline` -> the offline probe: exits
#     UVX_STUB_OFFLINE_PROBE_EXIT for the first
#     UVX_STUB_OFFLINE_FAIL_TIMES invocations (row 3's cold->warm
#     model; invocation counter in the UVX_STUB_STATE file), 0 after;
#     UVX_STUB_OFFLINE_FAIL_TIMES unset -> always
#     UVX_STUB_OFFLINE_PROBE_EXIT.
#   `--version` WITHOUT `--offline` -> the online bootstrap attempt:
#     sleeps UVX_STUB_ONLINE_SLEEP seconds (default 0; row 5), then
#     exits UVX_STUB_ONLINE_PROBE_EXIT.
#   anything else (the `-x` lint) -> exits UVX_STUB_LINT_EXIT.
# The log is the assertion surface: the rows pin the ORDER (probe
# before lint) and every argv shape (--offline on probe and lint, the
# pin spec and -x on every lint). The hook must never reach the lint
# without a passing probe.
make_stub() { # make_stub <repo>
  cat >"$1/bin/uvx" <<'STUB'
#!/usr/bin/env bash
printf 'uvx-stub invoked: %s\n' "$*" >>"${UVX_STUB_LOG:?}"
is_offline=0; is_version=0
for a in "$@"; do
  case "$a" in --offline) is_offline=1 ;; --version) is_version=1 ;; esac
done
if [ "$is_version" = 1 ] && [ "$is_offline" = 1 ]; then
  if [ -n "${UVX_STUB_OFFLINE_FAIL_TIMES:-}" ] && [ -n "${UVX_STUB_STATE:-}" ]; then
    n=$(( "$(cat "$UVX_STUB_STATE" 2>/dev/null || echo 0)" + 1 ))
    printf '%s\n' "$n" >"$UVX_STUB_STATE"
    if [ "$n" -le "$UVX_STUB_OFFLINE_FAIL_TIMES" ]; then
      exit "${UVX_STUB_OFFLINE_PROBE_EXIT:-0}"
    fi
    exit 0
  fi
  exit "${UVX_STUB_OFFLINE_PROBE_EXIT:-0}"
fi
if [ "$is_version" = 1 ]; then
  sleep "${UVX_STUB_ONLINE_SLEEP:-0}"
  exit "${UVX_STUB_ONLINE_PROBE_EXIT:-0}"
fi
exit "${UVX_STUB_LINT_EXIT:-0}"
STUB
  chmod +x "$1/bin/uvx"
  # Stub cargo (the commit-clippy-mode-test.sh:166-171 pattern): logs
  # and exits 0 — it stands in for fmt, and the clippy step skips in a
  # docs-only never-built fixture lane (#2211), so the hook completes.
  cat >"$1/bin/cargo" <<'STUB'
#!/usr/bin/env bash
printf 'cargo-stub invoked: %s\n' "$*" >>"${CARGO_STUB_LOG:?}"
exit 0
STUB
  chmod +x "$1/bin/cargo"
}

run_hook() { # run_hook <repo> -> prints the hook's exit code; output to hook.out
  local repo="$1" rc=0
  (
    cd "$repo"
    PATH="$repo/bin:$PATH" \
      UVX_STUB_LOG="$repo/uv-stub.log" \
      CARGO_STUB_LOG="$repo/cargo-stub.log" \
      bash "$repo/.githooks/pre-commit"
  ) >"$repo/hook.out" 2>&1 || rc=$?
  echo "$rc"
}
```

Stage 2 completes the file per D4; the binding content is the six rows.
The offline/online distinction is observed ENTIRELY through the stub
(argv shapes and the state counter) — the real uvx never runs, the real
uv cache is never touched, and the rows are hermetic and CI-runnable:

- **Row 1 (RED on the pre-change tree) — warm cache offline → lint,
  zero network.** Stub uvx present; offline probe exits 0; lint exits 0.
  Assert: hook completes exit 0; the log shows the `--offline --version`
  probe BEFORE any lint; EVERY logged uvx invocation carries `--offline`
  (the zero-network proof — a non-offline invocation would be a FAIL);
  every lint invocation carries `--from shellcheck-py==0.11.0.1` and
  `-x`. On the pre-change tree the hook never invokes uvx → empty log →
  FAIL.
- **Row 2 (RED on the pre-change tree) — cold cache online → bootstrap
  once, then lint.** Offline probe exits 1 (pin not cached); online
  attempt (`--version` without `--offline`) exits 0; lint exits 0.
  Assert: hook completes exit 0; the log shows the exact order offline
  probe → online attempt → lint(s); the lint lines still carry
  `--offline` (the lint never goes online, even on the bootstrap path).
  On the pre-change tree the hook never invokes uvx → empty log → FAIL.
- **Row 3 (RED on the pre-change tree) — bootstrap once ⇒ the next
  commit takes the offline path with no second fetch.** The fetch
  counter: the stub's state file counts offline probes and fails the
  FIRST one only (`UVX_STUB_OFFLINE_FAIL_TIMES=1`), modelling "the
  bootstrap cached the wheel". Run the hook TWICE in the same fixture
  repo. Assert: run 1 logged the bootstrap sequence (offline probe
  failed → online attempt succeeded → lint); run 2's first uvx
  invocation is the offline probe, it succeeded, lint followed — and NO
  online attempt appears anywhere in run 2, i.e. the online-attempt
  count across both runs is exactly 1. This is the fetch-counter
  observable (chosen over reading uv's cache state because the stub log
  is hermetic and CI-runnable — CI runners have no uv — and it pins the
  hook's behaviour, the argv order, not uv's internal cache layout);
  the real-uv counterpart is §4f item 8. On the pre-change tree the
  hook never invokes uvx → empty log → FAIL.
- **Row 4 (RED on the pre-change tree) — cold cache offline → skip,
  never blocks; the notice names the network.** Offline probe exits 1;
  online attempt exits 1 (unreachable PyPI). Assert: hook completes
  exit 0; NO lint invocation in the log; the log shows the offline
  probe THEN the online attempt — the structural signature of the
  both-failed branch (a hook that skips without trying the online
  attempt, or lints despite failure, re-reddens this row). The branch
  structure is what makes the notice name the network (§4a's separate
  echo per branch); the fixture asserts the branch, never the text.
  On the pre-change tree the hook never invokes uvx → empty log → FAIL.
- **Row 5 (RED on the pre-change tree) — a hung online attempt never
  blocks the commit.** Offline probe exits 1; online attempt SLEEPS
  longer than the bound (`UVX_STUB_ONLINE_SLEEP=3` with the hook's
  bound overridden to 1 s via `PRE_COMMIT_UVX_ONLINE_TIMEOUT_SECS=1` —
  the inject-a-clock-seam; the real `timeout` binary kills the stub).
  Assert: hook completes exit 0 (the bound fired); no lint in the log;
  the log shows the offline probe then the killed online attempt. On
  the pre-change tree the hook never invokes uvx → empty log → FAIL.
- **Row 6 (GREEN on both trees) — no uvx on PATH → skip; the notice
  names uv.** PATH carries no uvx at all. Assert: hook completes exit 0
  and the stub log is absent or empty (zero stub invocations — the
  signature distinguishing "uvx absent" from row 4's "no network").
  Pins: absence never blocks a commit. (The pre-change hook also skips
  — no PATH shellcheck in the fixture — so GREEN on both trees.)

End line: `echo "pre-commit-shellcheck fixture: 6/6 ok"`. The script
itself must be shellcheck-clean under the pin and pass `bash -n` (it
lands in CI's lint glob, premise 9).

### 4c. `.github/workflows/ci.yml` — one new step in the fixture cluster

Inserted immediately AFTER the Commit-Clippy-Mode Fixture Test step's
`run:` line (`:219` on the rebased tree; that step is followed by the
newly landed Lane-Watch Self-Test and Toolchain-Freshness Self-Test
steps, then PR-Watch at `:234` — insert at the top of that gap; anchor
on the step NAME lines, never line numbers):

```yaml
      - name: Pre-Commit Pinned Shellcheck Fixture Test
        # Pins the hook's pinned-shellcheck portion (#2243, decision
        # 22): the offline probe-then-lint order, the one-time bounded
        # online bootstrap when the cache is cold (and that a bootstrap
        # never fetches twice), the pinned wheel spec with --offline
        # and -x in every lint invocation, findings-abort, and
        # skip-only-when-unavailable — exercised against a stub uvx in
        # a throwaway fixture repo (the commit-clippy-mode-test.sh
        # pattern). The runner has no uvx, which is row 6's PATH; the
        # stub makes rows 1-5 hermetic.
        run: bash tests/scripts/pre-commit-shellcheck-test.sh
```

Name carries no `#` (the step-name/comment-truncation trap; the sibling
lane `ci/step-names-without-comment-truncation-2026-12-23` has LANDED —
do not collide with its renames; §8).

### 4d. `docs/testing_strategy.org` — §15 amendment

Replace the sentence at `:963-964` ("the dev-side pre-commit run is
best-effort (skipped when no =shellcheck= binary is on PATH)") with:

```org
the dev-side pre-commit hook runs the SAME pinned spelling through uvx:
cache first — a warm cache resolves offline and a normal commit never
touches the network — and, when the pinned wheel is not cached yet, the
hook fetches it ONCE with a bounded online probe and a printed notice,
cached from then on (decision 22, #2243); only when uvx is absent or
the network is unreachable does the hook skip with a notice naming
which, and findings abort the commit exactly as CI fails the job. A
PATH shellcheck binary is never consulted — a version the repo does
not pin must not gate commits.
```

The `#+begin_src` block (`:969-971`) and everything else in §15 stay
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
   rows 1-5 FAIL (quote all five FAIL lines), row 6 passes. This is the
   RED evidence for the commit body.
2. **Apply §4a** (hook), §4c (ci.yml step), §4d (docs).
3. **GREEN**: re-run the fixture test → `pre-commit-shellcheck fixture:
   6/6 ok`, exit 0 (quote).
4. **The live hook, once, on this tree**: `uvx --from
   'shellcheck-py==0.11.0.1' shellcheck --version` → `version: 0.11.0`;
   then the documented spelling `uvx --from 'shellcheck-py==0.11.0.1'
   shellcheck -x scripts/*.sh tests/scripts/*.sh .githooks/*` → exit 0,
   captured without pipes (`echo exit=$?`). Baseline was green at plan
   time (premise 6); the post-edit run proves the CHANGED hook file and
   the new test script lint clean under the pin. (This box's cache is
   warm, so the live hook here takes the OFFLINE path; the bootstrap
   path's live proof is item 8.)
5. **`bash -n`** on `.githooks/pre-commit` and on
   `tests/scripts/pre-commit-shellcheck-test.sh` → silent exit 0 each.
6. **Structural lint**: `python3 scripts/check-workflows.py --self-test`
   → all-pass; `python3 scripts/check-workflows.py` → clean (one more
   step than `origin/main`'s count — the new fixture step; every other
   count equal).
7. **Sibling fixture stays green**: `bash
   tests/scripts/commit-clippy-mode-test.sh` → 10/10 ok (its hook runs
   now take the new lint path on boxes with uvx — the fixture files are
   lint-clean; on CI runners uvx is absent and row 6's no-uvx skip path
   holds, as today).
8. **The bootstrap-once law with the REAL uv, in a fixture-owned cache**
   (the ruled 1b branch's live proof; the real uv cache is never
   touched): `cache="$(mktemp -d)"`; then
   `UV_CACHE_DIR="$cache" uvx --from 'shellcheck-py==0.11.0.1'
   shellcheck --version` → fetches (one PyPI fetch) and exits 0; then
   `UV_CACHE_DIR="$cache" uvx --offline --from 'shellcheck-py==0.11.0.1'
   shellcheck --version` → exits 0 from the fixture-owned cache alone —
   proving the online-probe → offline-next-run sequence the hook relies
   on (D1 item iv); then `rm -rf "$cache"`. Runs once at stage 2 (not
   CI-registered — the CI proof of the law is the hermetic stub rows 2
   and 3); skipped with a note if the box has no network, and then §4b
   rows 2-3 remain the law's only proof for this round.
9. **Diff-scope proof**: `git diff origin/main...HEAD --stat` → exactly
   the five files of §4e.
10. **CI's own proof (the direct one)**: the PR's first `Code Quality &
   Linting` run must show the new `Pre-Commit Pinned Shellcheck Fixture
   Test` step green (the runner exercises rows 1-6 hermetically via the
   stub), and the two pinned shellcheck steps unchanged and green. CI
   cannot be run locally; stage 3 states this and the dispatcher's check
   watch reads the log.

## 5 Named tests (exact)

No Rust/UI test is added, changed, or weakened; no golden, sidecar, or
golden-ledger surface exists in the diff; `scripts/mutation-accepted.txt`
is untouched. The chunk's named checks (exact spellings, exact expected
outcomes) are §4f items 1-10, plus:

- `python3 scripts/check-workflows.py --self-test` and the plain run —
  pass/clean, with the step-count delta accounted (§4f item 6).
- `bash tests/scripts/commit-clippy-mode-test.sh` → 10/10 ok (§4f item
  7) — the neighbouring hook-behaviour fixture must not regress.
- The fixture-owned cold-cache bootstrap proof (§4f item 8): the first
  (online) run fetches and exits 0; the immediately following
  `--offline` run exits 0 — both inside a `UV_CACHE_DIR` the proof
  creates and deletes; the real uv cache is never touched.

## 6 Goldens and snapshots

None. The diff has no UI crate byte, no `.rs`, no golden PNG, no
`.geometry.toml` sidecar, no golden-ledger entry.

## 7 Gates

Stage 2 and stage 3 run, and quote in their reports:

1. The RED and GREEN fixture runs (§4f items 1, 3) — six rows; quote
   the five RED FAIL lines and the `6/6 ok` line.
2. The pinned-shellcheck proof pair (§4f item 4), quoting `version:
   0.11.0` and `exit=0` (captured without pipes).
3. The fixture-owned cold-cache bootstrap proof (§4f item 8): first run
   fetches and exits 0; second run `--offline` exits 0; the temp cache
   deleted; the real uv cache untouched.
4. `bash -n` on both changed shell files (§4f item 5).
5. Both `check-workflows.py` invocations (§4f item 6).
6. The commit-clippy-mode fixture (§4f item 7).
7. The workspace suite as `scripts/run-quality-gates.sh cargo nextest
   run --workspace` (background + poll; the diff has no `.rs` — the
   suite proves the tree stays whole). Flock deferral (#879): when the
   lock is contended and no other useful work remains, commit all landed
   work, report "gate deferred: lock held by <holder>", and end the
   stage.
8. The pre-commit hooks on every commit (automatic; never
   `--no-verify`). This lane's commits are docs-only per
   `commit-clippy-mode.sh`; in a never-built lane the clippy step SKIPS
   (#2211 decision 19 — premise 11), so the 16 GB floor does not gate
   them; if the suite ran first and warmed the branch target dir, the
   verdict becomes `preflight` (floor-checked, seconds) — the mode
   script's printed verdict in the commit output is the evidence either
   way. (From the implementation commit onward the hook's shellcheck
   portion runs too: on a uvx box with a warm cache it takes the
   offline lint path and must exit 0 — the corpus is lint-clean,
   premise 6; without uvx it takes row 6's skip path.)
9. Stage 3 additionally: the dupscan stand-in `python3 -I -B
   /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10` — the diff
   has no `.rs`, so expect vacuous-clean (exit 0, no `counted:` line
   above zero); anything else means the diff scope is wrong: stop and
   report.
10. No cargo command runs bare: everything through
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
4. **The bootstrap is the hook's ONLY network use** (decision 22): one
   bounded online probe when the cache is cold, printed notice, cached
   from then on (§3 D1, §4a) — never a per-commit fetch, never an
   unbounded attempt. (The pre-revision plan shipped "zero network,
   ever" as its default and left the bootstrap to the operator's
   sub-choice; the ruling reversed that default on 2026-12-23 —
   recorded in §11 — and this revision implements it.)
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

## 11 The tool policy — RULED (decision 22); none open

**None needs a ruling — the operator ruled on 2026-12-23, 11:24 CET.**
The chunk's first round asked what the pre-commit hook executes on every
developer's machine on every commit (a tool policy — the same class of
decision as CI's own pin, decision 18; per the dispatcher's law such a
question is never taken under the standing authorization for
internal-only chunks, which is why the first round carried this section
as an open question with a recommendation).

**Does a user see it: NO.** This is a developer-side git hook; nothing
in the shipped app changes; internal-only.

**The ruling, verbatim** (decision 22, operator, 2026-12-23,
[issuecomment-7988932744](https://github.com/D4id4los/taskboard/issues/2243#issuecomment-7988932744)):

> **Ruling — decision 22 (operator, 2026-12-23, 11:24 CET): option 1**,
> with the sub-choice answered as "if the required version is not
> installed, you may install it". The hook runs the pinned ShellCheck
> through `uvx`, cache first; when the pinned version is not installed
> it installs it once instead of skipping.
>
> The dispatcher's reading of the skip-with-notice: it remains only for
> the case where installing is impossible — no `uv`/`uvx` on the
> machine, or no network — and the notice says so. `needs-design` is
> removed; the plan of record is implemented.

**Mapping to the plan**: option 1 = §3 D1's cache-first pinned uvx run
(the pre-revision recommendation, now decided); the sub-choice answer =
§11.1's branch **1b** (one-time self-bootstrap) — the branch the
pre-revision plan left open and shipped without. This revision
implements exactly that: offline probe first; on failure ONE bounded
online attempt with a printed notice (one PyPI fetch, cached from then
on); skip with a notice ONLY when uvx is absent or both probes failed,
naming which (§3 D1 items i-iv, §4a). The revised §12 prompts carry the
ruling as their precondition.

**Still rejected (unchanged by the ruling)**: the PATH-binary options —
2 (version-compare with the pin), 3 (uvx-preferred, PATH fallback), 4
(keep today's behaviour) — and, per the brief and §10, no linter
changes, no CI change to the two pinned shellcheck steps, no change to
the documented local spelling. The ruling selected option 1, so those
stay rejected; the class argument stands.

**11.1 The sub-choice — RESOLVED: 1b.** The operator answered the
sub-choice with "if the required version is not installed, you may
install it" (quoted above). Branch 1a (zero network, ever) is retired
as the plan's default but survives as the WARM-path law: on a warm
cache the hook still never touches the network. Branch 1b's recorded
con — a commit may wait on a PyPI fetch — is accepted by the ruling and
bounded by the decisions in §3 D1 (i)-(ii): one attempt per cold-cache
commit, under `timeout`, never blocking.

## 12 Stage prompts

### 12a. Stage 2 prompt (implementer)

```text
You are the stage-2 IMPLEMENTATION agent for #2243 ("the pre-commit hook
runs the pinned ShellCheck via uvx") in the taskboard repo. The accepted
plan is .artifacts/plans/2026-12-23-pre-commit-shellcheck-pin-plan.md on
your branch; its §2 (verified premises), §3 (binding decisions D1–D6),
§4 (the whole allowed diff + proof protocol) are normative. Do not
redesign.

PRECONDITION (the ruling): the operator's ruling on #2243 selected
option 1 WITH the §11.1 1b bootstrap (decision 22, 2026-12-23, 11:24
CET, issuecomment-7988932744) — this revised plan IS that plan. Verify
the ruling on the issue matches plan §11's recorded quote; if it
differs, STOP and report; do not improvise a delta. Quote the ruling
in your report.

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
   stub-log assertions), .github/workflows/ci.yml:188-234 (the
   fixture-step cluster you insert into — the Commit-Clippy-Mode step
   at :213-219, the newly landed Lane-Watch and Toolchain-Freshness
   steps, PR-Watch at :234), and docs/testing_strategy.org §15
   (:957-975; the sentence you swap is :963-964).

2. TDD, in plan §4f's order: write
   tests/scripts/pre-commit-shellcheck-test.sh fully (plan §4b —
   six rows, stub uvx + stub cargo, stub-log assertions only, no text
   assertions); run `bash tests/scripts/pre-commit-shellcheck-test.sh`
   and QUOTE the RED (rows 1-5 FAIL today: the hook never invokes
   uvx; row 6 passes). Then apply plan §4a EXACTLY (the hook block,
   byte-for-byte including the SC1072 note), §4c EXACTLY (the ci.yml
   step, anchored on the Commit-Clippy-Mode step NAME and its run:
   line), §4d EXACTLY (the §15 sentence swap). Re-run the fixture
   test → QUOTE the GREEN (`pre-commit-shellcheck fixture: 6/6 ok`).

3. Proof protocol (plan §4f items 4-9), evidence quoted in your
   report: the pinned version line and the full-corpus lint (`exit=0`,
   captured without pipes — the CHANGED hook and the new test must
   lint clean under the pin), the fixture-owned cold-cache bootstrap
   proof (§4f item 8: first run fetches, second run `--offline`
   exits 0, temp cache deleted), `bash -n` on both changed shell
   files, both check-workflows invocations (clean; the step count is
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
   commits. Subject:
   `ci(hooks): pre-commit lints with the pinned shellcheck via uvx (#2243)`
   with a body recording: the operator's ruling (issue URL + date +
   option 1 with the 1b bootstrap), the RED run's five FAIL lines,
   the GREEN run's 6/6 line, the pinned lint exit=0 + version line,
   the cold-cache bootstrap proof's two runs, both bash -n results,
   both check-workflows verdicts, the commit-clippy-mode 10/10 line,
   and the diff-stat. Every commit must build and pass hooks standalone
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

PRECONDITION (the ruling): the operator's ruling on #2243 selected
option 1 WITH the §11.1 1b bootstrap (decision 22, 2026-12-23,
issuecomment-7988932744) — this revised plan IS that plan. Verify the
ruling on the issue matches plan §11's recorded quote; if it differs,
STOP and report — do not review against a different shape.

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
   (never plain `--force`). The sibling lanes named in plan §8 have all
   LANDED (the 2026-12-23 planning rebase already replayed clean over
   them); the remaining collision risk is any lane that lands after
   this revision — if git conflicts in ci.yml, re-anchor on the step
   NAME lines (`Commit-Clippy-Mode Fixture Test`, `Pre-Commit Pinned
   Shellcheck Fixture Test`), never line numbers. After the rebase,
   re-verify those two step NAME anchors and say so in your report.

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
       `command -v shellcheck` must appear nowhere; the offline probe
       is `uvx --offline --from 'shellcheck-py==0.11.0.1' shellcheck
       --version`; on its failure there is exactly ONE online attempt,
       bounded by `timeout` (the `PRE_COMMIT_UVX_ONLINE_TIMEOUT_SECS`
       seam, default 15), and BOTH success paths lint through the one
       shared function with `--offline`, the pin spec, and `-x` in
       every invocation, over CI's exact globs; the skip branch fires
       only when uvx is absent or both probes failed;
   (c) the `-d tests/scripts` and `-d .githooks` guards survive (the
       trimmed fixture repos depend on them — #2145's lesson);
   (d) no comment line in the hook starts with the word "shellcheck"
       (SC1072 — grep the added lines);
   (e) the fixture test asserts stub-log structure and exit codes
       only — no notice-text assertions (AGENTS §5); its six rows
       match plan §4b exactly (offline probe before lint, `--offline`
       + pin spec + `-x` in every lint line, findings-abort,
       bootstrap-once with no second fetch on the next run, cold-cache
       offline skip, a timed-out attempt never blocks,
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

5. Re-run the proofs yourself (plan §4f/§7): the fixture test 6/6, the
   pinned version line + full-corpus lint (exit=0 without pipes), the
   fixture-owned cold-cache bootstrap proof (§4f item 8), both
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
   body summarises: the ruling (option 1 WITH the 1b bootstrap —
   decision 22, the issue link and date), the shape (cache-first
   offline probe; one-time bounded online bootstrap when the cache is
   cold, printed notice, no second fetch afterwards; CI's exact globs
   now incl. .githooks/*; findings abort; skip-with-notice only when
   uvx is absent or both probes failed, naming which; PATH binary
   retired), the evidence (the §4f lines), and the note that the PR's
   own first Code Quality & Linting run is the direct CI proof (the
   new fixture step green; the two pinned steps unchanged and green).
   Close with exactly: `Closes #2243`. Do not link any other issue
   with a close keyword. main is branch-protected: never merge.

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
- The revision's stage-1 comment (2026-12-23, the decision-22 1b
  revision) likewise carries the plan permalink as a branch copy —
  same repoint-at-main rule; it records the revision commit and what
  changed. The issue's `needs-design` label was already removed by the
  ruling; nothing to relabel at landing.
- Nothing else: no ADR, no architecture.org/README amendment, no
  backlog annotation (the chunk closes the issue that documented the
  residual). The dispatcher's out-of-repo box-rules file already points
  agents at the pinned spelling — no dispatcher-side edit needed.
