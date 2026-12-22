# [Plan] One ShellCheck version on both sides — CI pins 0.11.0 via pipx, the local spelling matches via uvx (#2240)

- **Date**: 2026-12-22
- **Kind**: stage-1 chunk plan (three-stage protocol), single chunk. CI
  configuration + one docs section; no product byte.
- **Origin**: `D4id4los/taskboard` issue **#2240** (labels `backlog, ci,
  dx, p3, effort:low, scope:existing`). **Decision 18 (operator,
  2026-12-22, recorded in the #2240 comment): option 1 — pin one
  ShellCheck version on both sides.** CI stops relying on the runner
  image's apt package and uses one fixed version; the documented local
  spelling pins the same version through uvx. The operator has
  separately approved uvx for ShellCheck.
- **Branch**: `ci/shellcheck-pin-2026-12-22`, base `origin/main` at
  `c94a24af1` (fetched 2026-12-22; `origin/main` verified unmoved).
- **Merge class**: **ON GREEN** (CI wiring + docs; no `.rs`, no goldens,
  nothing held). `Closes #2240`. **#2226 is resolved by this chunk**
  (D4); the dispatcher closes it with the evidence at landing.
- **Status**: READY — no ruling needed (§11; every decision is bound by
  the recorded rulings + measured facts).

## 1 Scope

One deliverable commit (plus this plan) on
`ci/shellcheck-pin-2026-12-22`:

1. **`.github/workflows/ci.yml`** — the lint job's
   `Install shellcheck (#1671 retry)` step (the
   `install-apt-packages` composite call, `ci.yml:129-138`) is replaced
   by a pinned pipx install of `shellcheck-py==0.11.0.1` with a version
   assert; the `Shellcheck (scripts + git hooks)` run step
   (`ci.yml:140-151`) keeps its `run:` block byte-equal, its comment
   repointed at the pin and the local spelling.
2. **`docs/testing_strategy.org`** — a new §15 "Shell Script Linting":
   the durable in-repo home of the pinned version, both spellings, and
   the info-fails-CI fact.
3. **This plan** under `.artifacts/plans/`.

Effect: CI's authoritative ShellCheck run stops depending on whatever
ShellCheck the runner image's apt repo happens to ship and always runs
**0.11.0** — the exact version every landed CI round ran — while the
documented local stand-in (`uvx --from
'shellcheck-py==0.11.0.1' shellcheck`) resolves the same pinned wheel.
#2240's two failure directions (0.12-only findings on #2173,
0.11-only SC2030/SC2031 on PR #2236) both become structurally
impossible.

Out of scope (§10): any severity filter, the pre-commit hook's
shellcheck portion, uv adoption in CI, any other workflow.

## 2 Verified premises

All facts measured on THIS tree (base `c94a24af1`) or quoted from a
log/document; nothing recalled.

| # | Premise | Verdict + evidence |
|---|---|---|
| 1 | CI's authoritative ShellCheck run is the lint job's `Shellcheck (scripts + git hooks)` step | TRUE — `.github/workflows/ci.yml:140-151`; run block (`:149-151`): `shellcheck --version` then `shellcheck -x scripts/*.sh tests/scripts/*.sh .githooks/*`. **No severity filter** (no `-S`, no `--severity` anywhere in the step) |
| 2 | Provisioning today is the #2207 composite call, apt, unconditional | TRUE — `ci.yml:129-138`: `uses: ./.github/actions/install-apt-packages` with `packages: shellcheck`, no `probe:` input (the comment `:130-135` records the deliberate no-probe collapse and points at #2226) |
| 3 | CI actually runs ShellCheck **0.11.0**, and the apt install is a no-op | TRUE — lint job on THIS base commit: run `51127053203` (`c94a24af`), job `157887512130` ("Code Quality & Linting", success). `Install shellcheck (#1671 retry)` ends `0 upgraded, 0 newly installed, 0 to remove and 97 not upgraded` (2026-12-22T17:55:51Z); `Shellcheck (scripts + git hooks)` prints `version: 0.11.0` (17:55:52Z) |
| 4 | No other CI surface runs ShellCheck | TRUE — `grep -n -i shellcheck .github/workflows/*.yml` matches only `ci.yml` (`:129,138,140,150,151`); `benchmark.yml`, `kani.yml`, `lane-watch.yml`, `miri.yml`, `mutation-testing.yml`, `nextcloud-integration.yml`, `release.yml` have none. All other repo hits are `# shellcheck` lint *directives* inside scripts (`scripts/load-repro.sh:34`, `scripts/run-quality-gates.sh:2,90`, `scripts/memory-gate.sh:2,112`, `scripts/ux-coverage.sh:1444,1449,1484,1512`) or prose in `.githooks/pre-commit:40-60` — none is an invocation |
| 5 | The pre-commit hook's shellcheck portion is best-effort, PATH-binary | TRUE — `.githooks/pre-commit:49-60`: `if command -v shellcheck` → `shellcheck -x scripts/*.sh` (+ `tests/scripts/*.sh` when present), else "skipped (CI runs it)". **No `shellcheck` binary on this box at plan time** (`command -v shellcheck` empty), so the hook skips here |
| 6 | Where the local spelling is documented | The dispatch grep (`grep -rn -i shellcheck docs AGENTS.md .github scripts .githooks`) → living documentation = the hook (`:40-60`) and `ci.yml` (`:129-151`) ONLY. The unpinned uvx spelling (`uvx --from shellcheck-py shellcheck`) lives in two **landed** plan records (`.artifacts/plans/2026-12-22-scripts-small-batch-plan.md:88,90,94,298,703,786,827,831,845`; `.artifacts/plans/2026-12-22-probe-install-apt-composite-plan.md:101,105,176,555,597,662,700,756,813`) and in the dispatcher's out-of-repo box-rules file (`/var/tmp/tbdisp-verify/AGENT-RULES.md`). No `docs/*.org` section exists |
| 7 | `shellcheck-py==0.11.0.1` exists on PyPI and ships the `shellcheck` entry point for linux x64 | TRUE — PyPI JSON (fetched 2026-12-22): releases `…0.10.0.1, 0.11.0.1, 0.12.0.1` (latest `0.12.0.1`); `0.11.0.1` has `shellcheck_py-0.11.0.1-py2.py3-none-manylinux1_x86_64.manylinux2014_x86_64.manylinux_2_17_x86_64.manylinux_2_5_x86_64.whl` (3,800,600 bytes) whose zip listing contains `shellcheck_py-0.11.0.1.data/scripts/shellcheck` — the entry point both pipx and uvx expose. A technical obstacle against pinning 0.11.0 through shellcheck-py does NOT exist |
| 8 | The runner image has pipx but NOT uv | TRUE — `actions/runner-images` `Ubuntu2604-Readme.md` (fetched 2026-12-22; ubuntu-latest currently resolves to Ubuntu 26.04, first measured on a real runner in #2226): **no `uv` row anywhere**; `- Pipx 1.17.10` present; `- Pip 25.1.1`; apt table row `shellcheck 0.11.0-2` |
| 9 | Both candidate spellings verified on THIS box, end to end | TRUE — `uvx --from 'shellcheck-py==0.11.0.1' shellcheck --version` → `version: 0.11.0` (uvx 0.11.16, `~/.local/bin/uvx`); `pipx install 'shellcheck-py==0.11.0.1'` (`/usr/bin/pipx`) → "installed package shellcheck-py 0.11.0.1 … app `shellcheck` globally available" at `~/.local/bin/shellcheck`, `shellcheck --version` → `0.11.0`; **the box was restored afterwards** (pipx uninstall; symlink verified gone — the hook's `command -v` guard must keep skipping here) |
| 10 | The corpus is lint-clean under the pinned version today — the pin is zero-behaviour-change | TRUE — `uvx --from 'shellcheck-py==0.11.0.1' shellcheck -x scripts/*.sh tests/scripts/*.sh .githooks/*` → **exit 0** (30 files: 21 `scripts/*.sh` + 8 `tests/scripts/*.sh` + `.githooks/pre-commit`); the same globs under `0.12.0.1` → exit 0 as well. 0.11.0 is additionally the version every landed CI round already ran (premise 3) — the strict no-change choice |
| 11 | A `run:` step with a shell command satisfies the workflow linter | TRUE — `scripts/check-workflows.py:399-405`: a step must carry exactly one of non-empty `uses`/`run` (violation `step-missing-uses-or-run`); the replacement step is a plain `run:` step. No step-name uniqueness rule affects the edit |
| 12 | Sibling ci.yml overlap is hunk-disjoint | TRUE — `git diff origin/main...fix/memory-gate-arrival-order-2026-12-22 -- .github/workflows/ci.yml` is one hunk `@@ -252,6 +252,19 @@` adding the `Memory-Gate Arrival-Order Fixture Test` step; this chunk edits `:129-151` |
| 13 | Base-commit context: `c94a24af`'s CI has one failing job, not lint | NOTE — run `51127053203`: `SonarCloud Analysis` failed (job `157887512343`); `Code Quality & Linting` succeeded. Unrelated to this chunk; a red required check on the base commit is the dispatcher's watch, not stage 2/3's |

No premise failed. Premise 6 drives D5 (where the pinned spelling gets
documented); premise 8 kills the "same uvx spelling on CI" candidate
(D2); premise 10 keeps the version decision at CI's today-version (D1).

## 3 Decisions (binding)

- **D1 — The pinned version is 0.11.0**, expressed as
  `shellcheck-py==0.11.0.1` (PyPI's release packaging upstream
  ShellCheck 0.11.0; premise 7). This is the dispatch brief's default:
  the version CI runs today (premise 3), so the pin is a
  **zero-behaviour-change** on the CI side — the whole corpus has been
  CI-green under 0.11.0 on every landed round, and the local full-globs
  run under `0.11.0.1` is exit 0 today (premise 10). No technical
  obstacle exists for 0.11.0 through shellcheck-py (premise 7), so the
  alternative (pinning 0.12.0.1) is rejected on principle, not
  necessity: bumping the oracle to 0.12 would change the findings
  oracle relative to every landed CI round — a real behaviour change
  that deserves its own decision with a corpus run, not a piggyback on
  a determinism chunk. (If the operator later wants the oracle bumped,
  that is a new one-line pin change plus a corpus re-run.)
- **D2 — CI acquires the pinned version through pipx**: `pipx install
  'shellcheck-py==0.11.0.1'` (one bounded retry, the #1671 discipline
  carried to the PyPI fetch), then `command -v shellcheck` and the
  assert `shellcheck --version | grep -Fx 'version: 0.11.0'`. Candidate
  table, measured:
  - *Same pinned uvx spelling as local*: **rejected** — `uv` is not on
    the runner image (premise 8); adopting it needs a third-party
    `astral-sh/setup-uv` action or a curl-piped installer, i.e. a new
    supply-chain surface in the lint job purely to run a binary that
    pipx already delivers from the same wheel.
  - *pipx install shellcheck-py* (chosen): pipx 1.17.10 is preinstalled
    (premise 8); the manylinux x86_64 wheel exists and ships the
    `shellcheck` entry point (premise 7); the per-package venv
    sidesteps PEP 668 (the image's system python is externally
    managed); verified end-to-end on this box (premise 9). The version
    assert makes any future drift — a new image shipping its own
    ShellCheck and a PATH that stops preferring `~/.local/bin` — fail
    the install step loudly instead of silently linting with a drifted
    binary; the run step stays byte-equal.
  - *Pinned koalaman release tarball download*: viable but a second
    packaging channel (upstream tarball vs the PyPI wheel the local
    spelling uses), plus an unpinned-by-checksum URL; strictly more
    machinery for the same version. Rejected.
  - *apt version pin* (`apt-get install shellcheck=0.11.0-2`):
    impossible to keep across runner-image drift — the version string
    is distro-release-specific and the whole point of decision 18 is to
    stop depending on the image's apt repo. Rejected.
- **D3 — The `Shellcheck (scripts + git hooks)` run block stays
  byte-equal** (`shellcheck --version` + `shellcheck -x scripts/*.sh
  tests/scripts/*.sh .githooks/*`, `ci.yml:149-151`); only its comment
  changes (provisioning pointer #2207 → the pinned pipx install, the
  #2240 citation, the local spelling, the info-fails-CI fact). The
  first log line is CI's own version proof on every run.
- **D4 — #2226 is resolved by this chunk, not carried.** Decision 15
  (#2226, operator, 2026-12-22: option 1, "check first") carries its
  own interplay sentence: "if the install step is gone, this issue is
  closed as resolved by that chunk with the evidence, instead of
  carrying a probe for a step that no longer exists." This chunk's
  shape replaces the composite apt call (`ci.yml:129-138`) with the
  pipx step — there is no apt install left for a
  `probe: command -v shellcheck` to skip. **No probe is added
  anywhere; the dispatcher closes #2226 with this evidence at
  landing.** The `install-apt-packages` composite itself is untouched
  (its other 14 callers keep their contract; its fixture
  `tests/scripts/install-apt-packages-test.sh` stays green).
- **D5 — The durable in-repo documentation of the pinned spelling is
  `docs/testing_strategy.org` §15** ("Shell Script Linting") plus
  ci.yml's step comments. The dispatch grep's living-doc set is
  {hook, ci.yml} (premise 6); the hook is out of scope (D6), so without
  §15 the chunk would leave no in-repo place where a future script
  author finds the pinned spelling — the landed plan records are dated
  artefacts and keep their historical unpinned spellings (not edited).
  The dispatcher's out-of-repo box-rules file
  (`/var/tmp/tbdisp-verify/AGENT-RULES.md`, the "run BOTH versions"
  stand-in rule) is **flagged for a dispatcher-side update at landing**
  (§10) — not a diff of this chunk.
- **D6 — The pre-commit hook's shellcheck portion is NOT changed.** It
  is not "a one-line change of the same spelling": the portion is a
  PATH-binary guard + two invocations + a prose block
  (`.githooks/pre-commit:40-60`), and aligning it to the pinned uvx
  spelling would put a PyPI fetch inside every hook run (network
  dependency + double-digit seconds worst case in a pre-commit hook) —
  a regression against the hook's best-effort design (#1676: CI's
  pinned run is the authoritative oracle). The residual skew (a dev box
  with a non-pinned `shellcheck` binary runs that version locally while
  CI runs 0.11.0) is filed as a backlog issue (§10).
- **D7 — One implementation commit, standalone-correct under rebase
  merges** (AGENTS §8 commit hygiene): the ci.yml edit, the docs
  section, and this plan land as `docs(plan)` (stub → fill) + one
  `ci(workflows)` commit. Every commit builds and passes the hooks on
  its own; the `ci(workflows)` commit body records the proof evidence
  verbatim.

## 4 Tasks, the whole allowed diff, the proof protocol

### 4a. `.github/workflows/ci.yml` — replace the install step, repoint the run step's comment

**Before** (`ci.yml:129-151`, current `origin/main`):

```yaml
      - name: Install shellcheck (#1671 retry)
        # #2207: the Shellcheck step's inline apt block moved onto the
        # shared composite. No probe: the install stays unconditional —
        # byte-equal to the inline block it replaces (today's ubuntu-latest
        # image ships shellcheck 0.11.0-2, so the install is a no-op after
        # apt update; adding a probe would change when the package gets
        # installed — out of this chunk's scope — follow-up issue #2226).
        uses: ./.github/actions/install-apt-packages
        with:
          packages: shellcheck

      - name: Shellcheck (scripts + git hooks)
        # The authoritative shellcheck run (#1676): the dev-side
        # pre-commit run is best-effort (skipped when the linter is not
        # installed), so a red script must not sit unnoticed. `-x`
        # follows source statements; scripts/*.sh covers every
        # gate/harness script, .githooks/pre-commit the hook itself.
        # tests/scripts/*.sh lints the #1675 fixture scripts — they RUN in
        # this job, so they lint in the same step (#2145). Provisioning
        # lives in the step above (#2207).
        run: |
          shellcheck --version
          shellcheck -x scripts/*.sh tests/scripts/*.sh .githooks/*
```

**After** (the whole new text; anchor on the step NAME lines, never
line numbers):

```yaml
      - name: Install pinned shellcheck 0.11.0 (pipx)
        # #2240 (decision 18): one ShellCheck version on both sides. CI
        # stops relying on the runner image's apt package (0.11.0-2 on
        # today's ubuntu-26.04 image — whatever the next image ships)
        # and installs the same pinned PyPI wheel the documented local
        # uvx spelling resolves: shellcheck-py==0.11.0.1 (manylinux
        # x86_64 wheel, entry point `shellcheck`). pipx is preinstalled
        # on the runner image (uv is not); the per-package venv also
        # sidesteps PEP 668. The version assert keeps the resolution
        # loud: if a future image's PATH stops preferring ~/.local/bin,
        # this step fails on the version line instead of silently
        # linting with a drifted binary. One bounded retry carries the
        # #1671 discipline over to the PyPI fetch. #2226's
        # skip-when-shipped probe has nothing left to skip — the apt
        # install is gone; #2226 is resolved by this chunk.
        run: |
          pipx install 'shellcheck-py==0.11.0.1' \
            || { sleep 15; pipx install --force 'shellcheck-py==0.11.0.1'; }
          command -v shellcheck
          shellcheck --version | grep -Fx 'version: 0.11.0'

      - name: Shellcheck (scripts + git hooks)
        # The authoritative shellcheck run (#1676): the dev-side
        # pre-commit run is best-effort (skipped when the linter is not
        # installed), so a red script must not sit unnoticed. `-x`
        # follows source statements; scripts/*.sh covers every
        # gate/harness script, .githooks/pre-commit the hook itself.
        # tests/scripts/*.sh lints the #1675 fixture scripts — they RUN in
        # this job, so they lint in the same step (#2145). Provisioning
        # is the pinned pipx install above (#2240): CI pins ShellCheck
        # 0.11.0, and the documented local stand-in pins the same wheel
        # through uvx — `uvx --from 'shellcheck-py==0.11.0.1' shellcheck`
        # (docs/testing_strategy.org §15). Info-level findings fail here
        # (no severity filter — the PR #2236 SC2030/SC2031 round).
        run: |
          shellcheck --version
          shellcheck -x scripts/*.sh tests/scripts/*.sh .githooks/*
```

Shell-syntax note: the `run:` block executes under `bash -e`; the
`||`-group handles the failed first attempt, a failed retry fails the
step, `command -v shellcheck` fails the step when the app was not
exposed, and the `grep -Fx` assert is the pipeline's last command so
its status is the one `-e` sees. The three shell lines must pass
`bash -n` (stage 2 pastes them into a file and runs `bash -n`).

YAML-name gotcha (caught by parsing this plan's own blocks with
PyYAML at plan time): a ` #` sequence (space then hash) inside a step
name starts a YAML comment and truncates the name — the old name
`Install shellcheck (#1671 retry)` only survives because its `#`
directly follows `(`. The new name therefore carries the discipline
token in the comment body, not the name; `check-workflows.py` accepts
a truncated name, so the parser, not the linter, is the guard here.

### 4b. `docs/testing_strategy.org` — new §15, inserted before the trailing "* Instrumentation tiers for UI behavior (cross-reference)" section

```org
* 15. Shell Script Linting

Every =scripts/*.sh=, =tests/scripts/*.sh=, and =.githooks/*= file is
shellcheck-clean by policy (#907): deliberate idioms carry inline
=shellcheck disable= waivers with recorded rationale. CI's =Shellcheck
(scripts + git hooks)= step is the authoritative run (#1676); the
dev-side pre-commit run is best-effort (skipped when no =shellcheck=
binary is on PATH). Since #2240 the step pins ONE ShellCheck version on
both sides (decision 18): CI installs =shellcheck-py==0.11.0.1= through
pipx (preinstalled on the runner image; uv is not), and the documented
local stand-in pins the same wheel through uvx:

#+begin_src sh
uvx --from 'shellcheck-py==0.11.0.1' shellcheck -x scripts/*.sh tests/scripts/*.sh .githooks/*
#+end_src

Info-level findings fail CI (the step has no severity filter — the PR
#2236 SC2030/SC2031 round), so a script change is proven against the
pinned version before the push, never against whatever a dev box
happens to have. CI's version-assert line fails loudly if the runner's
PATH ever stops preferring =~/.local/bin=.
```

### 4c. The whole allowed diff

`git diff origin/main...HEAD` must name exactly:

```
.artifacts/plans/2026-12-22-shellcheck-pin-plan.md   (this plan)
.github/workflows/ci.yml                             (4a)
docs/testing_strategy.org                            (4b)
```

Nothing else. In particular: NO change to
`.github/actions/install-apt-packages/action.yml` or any of its other
callers (miri.yml ×10, kani.yml ×2, mutation-testing.yml ×1, the two
python steps in ci.yml), NO change to `.githooks/pre-commit`, NO change
to `scripts/`, NO `.rs`, no golden/sidecar, no workflow other than
`ci.yml`.

### 4d. Proof protocol (stage 2 executes in this order; stage 3 re-runs)

1. **Version proof**: `uvx --from 'shellcheck-py==0.11.0.1' shellcheck
   --version` → quote `version: 0.11.0`.
2. **Full-corpus lint under the pin**: `uvx --from
   'shellcheck-py==0.11.0.1' shellcheck -x scripts/*.sh
   tests/scripts/*.sh .githooks/*` → **exit 0** (capture
   `cmd; echo exit=$?` without pipes — agent_dispatch §5's
   exit-code trap). Baseline was green at plan time (premise 10); the
   post-edit run proves the tree lints.
3. **Run-block syntax**: paste the 4a `run:` block's three shell lines
   into a scratch file under `/var/tmp` and `bash -n` it → silent exit 0.
4. **Structural lint**: `python3 scripts/check-workflows.py
   --self-test` → all-pass; `python3 scripts/check-workflows.py` →
   clean, and its workflow/composite counts equal the same commands'
   output on a pristine `origin/main` checkout of the same commit
   (this chunk adds no workflow, no composite).
5. **Composite fixture regression**: `bash
   tests/scripts/install-apt-packages-test.sh` → all rows ok, exit 0
   (the composite is untouched; the fixture pins it).
6. **Diff-scope proof**: `git diff origin/main...HEAD --stat` → exactly
   the three files of §4c.
7. **CI's own proof (the direct one)**: the PR's first `Code Quality &
   Linting` run must show in the job log — the new install step's
   `command -v shellcheck` resolution line, the assert passing (step
   green), and the `Shellcheck (scripts + git hooks)` step printing
   `version: 0.11.0`, green. CI cannot be run locally; stage 3 states
   this and the dispatcher's check watch reads the log.

## 5 Named tests (exact)

No Rust/UI test is added, changed, or weakened; no golden, sidecar, or
golden-ledger surface exists in the diff; `scripts/mutation-accepted.txt`
is untouched. The chunk's named checks (exact spellings, exact
expected outcomes) are §4d items 1–7, plus:

- `bash tests/scripts/install-apt-packages-test.sh` → GREEN before and
  after (premise for D4: the composite's contract is untouched).
- `python3 scripts/check-workflows.py --self-test` and
  `python3 scripts/check-workflows.py` → same pass/clean verdicts as on
  `origin/main` (premise 11).

## 6 Goldens and snapshots

None. The diff has no UI crate byte, no `.rs`, no golden PNG, no
`.geometry.toml` sidecar, no golden-ledger entry. The UI-crate suite is
not specifically implicated; the workspace suite (§7) covers the
tree-stays-whole check per the house pattern for CI/docs chunks.

## 7 Gates

Stage 2 and stage 3 run, and quote in their reports:

1. The pinned-shellcheck proof pair (§4d items 1–2), quoting
   `version: 0.11.0` and `exit=0`.
2. `bash -n` on the pasted run block (§4d item 3).
3. Both `check-workflows.py` invocations (§4d item 4).
4. The composite fixture (§4d item 5).
5. The workspace suite as
   `scripts/run-quality-gates.sh cargo nextest run --workspace`
   (background + poll; the diff has no `.rs` — the suite proves the
   tree stays whole). Flock deferral (#879): when the lock is
   contended and no other useful work remains, commit all landed work,
   report "gate deferred: lock held by <holder>", and end the stage.
6. The pre-commit hooks on every commit (automatic; never
   `--no-verify`). On this fresh branch the first commit's clippy runs
   gated (cold scheme-D target dir warms it); later docs-only commits
   admit via preflight (`scripts/commit-clippy-mode.sh`).
7. Stage 3 additionally: the dupscan stand-in
   `python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main
   10` — the diff has no `.rs`, so expect vacuous-clean (exit 0, no
   `counted:` line above zero); anything else means the diff scope is
   wrong: stop and report.
8. No cargo command runs bare: everything through
   `scripts/memory-gate.sh` / `scripts/run-quality-gates.sh`. No
   coverage trio locally (CI's Code Coverage job is the oracle). Never
   `cargo mutants`.

## 8 Sibling overlap and cut order

- **`fix/memory-gate-arrival-order-2026-12-22`** (issue #2210, PR
  #2236's lane; plan at `3d1de7f94`:
  `.artifacts/plans/2026-12-22-memory-gate-arrival-order-plan.md`):
  adds `tests/scripts/memory-gate-test.sh`, registers it as the
  `Memory-Gate Arrival-Order Fixture Test` step in the same lint job —
  one ci.yml hunk at `@@ -252,6 +252,19 @@` (premise 12), disjoint from
  this chunk's `:129-151`. Expected rebase-clean; if git conflicts
  anyway, re-anchor on the step NAME lines (never line numbers). That
  chunk's new fixture script, once it lands, is covered by this chunk's
  pinned-lint glob (`tests/scripts/*.sh`) — no action needed here.
- **The landed sibling** `.artifacts/plans/2026-12-22-probe-install-apt-composite-plan.md`
  (PR #2229, on `origin/main`): its deliverable (the composite's
  optional `probe` input) is deliberately NOT used by this chunk (D4);
  the composite file and its fixture are untouched by this chunk.
- **`fix/commit-clippy-mode-docs-only-skip-2026-12-22`**: no commits
  beyond `origin/main` at plan time (empty `git diff
  origin/main...`), so no measured overlap; a watch item only.
- **Cut order**: no dependency on any sibling; this chunk may land
  before or after the memory-gate chunk. Stage 3 rebases onto the
  fetched `origin/main` at ship time and re-verifies both step-name
  anchors.

## 9 Mutation hand-off note

No mutation surface: the diff contains no Rust. No `cargo mutants`
shard, list, or accept-list entry belongs to this chunk, and the
standing ban holds — implementation and review agents never run
`cargo mutants` (operator ruling 2026-12-16, AGENTS §10); §12's prompts
restate it. Nothing to hand off.

## 10 Explicit non-goals and filed findings

Non-goals (deliberately, with reasons):

1. **No severity filter** on the Shellcheck step — #2240's body notes
   the absence, but decision 18 scopes the fix to the pin; info-level
   findings keep failing CI (documented as fact in §4b).
2. **The pre-commit hook's shellcheck portion stays as-is** (D6);
   residual version skew on dev boxes is filed, not fixed here.
3. **No uv adoption in CI, no `astral-sh/setup-uv`, no koalaman
   tarball, no apt version pin** (D2's candidate table).
4. **No probe on any step** (D4) — #2226 resolves instead.
5. **Landed plan artefacts keep their historical unpinned spellings**
   (premise 6) — dated records are not rewritten.
6. **The dispatcher's box-rules file is outside the repo**: after this
   lands, its "run BOTH versions locally" stand-in rule is obsolete and
   should become "run the pinned spelling" — a dispatcher-side edit at
   landing, flagged here and in the final report; not a diff of this
   chunk.
7. No other workflow, no runner-image change, no `install-build-deps`
   change.

Filed findings from this planning stage:

- **#2243** — `backlog: the pre-commit hook's shellcheck portion runs
  whatever binary is on PATH, not the pinned version` (the residual
  skew D6 leaves; labels `backlog, ci, dx, p3, effort:low,
  scope:existing`; body summarises + permalinks this plan).
- Comment posted on **#2240** (premise verification: CI's version line
  on `c94a24af`, the PyPI/image/pipx facts, the plan permalink — branch
  copy, repointed at main by the dispatcher after the merge).

## 11 Needs a ruling

**Nothing needs a ruling.** The two policy decisions were already made
by the operator: decision 18 (#2240) fixes the pin-one-version policy
and the local-uvx spelling; decision 15 (#2226) fixes the interplay and
authorizes the resolved-by-this-chunk shape when the apt install
disappears. The remaining choices are evidence-bound, not taste:

1. **Version = 0.11.0** is the dispatch brief's own default (CI's
   today-version) with no technical obstacle (premise 7) — the
   zero-behaviour-change pin. Bumping the oracle to 0.12 would be a
   behaviour change requiring its own decision; not a fork inside this
   chunk.
2. **Acquisition = pipx** follows from measured facts: uv absent from
   the image, pipx present, the wheel exists with the right entry
   point, both spellings verified locally (premises 7–9). The rejected
   candidates each carry a concrete, measured defect (D2).
3. **#2226's shape** is written by decision 15 itself (D4).

## 12 Stage prompts

### 12a. Stage 2 prompt (implementer)

```text
You are the stage-2 IMPLEMENTATION agent for #2240 ("one ShellCheck
version on both sides — CI pins 0.11.0 via pipx, the local spelling
matches via uvx") in the taskboard repo. The accepted plan is
.artifacts/plans/2026-12-22-shellcheck-pin-plan.md on your branch; its
§2 (verified premises), §3 (binding decisions D1–D7), §4 (the whole
allowed diff + proof protocol) are normative. Do not redesign.

THE CWD TRAP: the shell tool resets its working directory between
commands. EVERY command must start with
`cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-ci-shellcheck-pin-2026-12-22 && `
(the worktree exists on branch ci/shellcheck-pin-2026-12-22, base
c94a24af1; if it is missing, recreate it with
`git worktree add -b ci/shellcheck-pin-2026-12-22-v2 /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-ci-shellcheck-pin-2026-12-22-v2 origin/main`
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
SHELL SCRIPTS ARE SHELLCHECK-GATED: CI's Shellcheck step is
authoritative and this chunk pins it to 0.11.0; the local proof
spelling is `uvx --from 'shellcheck-py==0.11.0.1' shellcheck ...`
(plan §4b) — run it and quote the version line.

1. Read AGENTS.md (§5, §7, §8, §10), docs/agent_dispatch.org §2, and
   the plan §§2–4 + §7. Then read the seams you edit:
   .github/workflows/ci.yml:129-151 (the two steps you touch) and
   docs/testing_strategy.org (the §14 → "* Instrumentation tiers"
   boundary where §15 inserts), plus scripts/check-workflows.py's step
   rules (docstring + the exactly-one-of-uses-or-run rule) so you know
   what the linter enforces on your edit.

2. Apply plan §4a EXACTLY (ci.yml): replace the
   `Install shellcheck (#1671 retry)` composite step with the
   `Install pinned shellcheck 0.11.0 (pipx)` run step and
   repoint the `Shellcheck (scripts + git hooks)` step's comment;
   the run block of the Shellcheck step stays BYTE-EQUAL
   (`shellcheck --version` + `shellcheck -x scripts/*.sh
   tests/scripts/*.sh .githooks/*`). Anchor on step NAME lines, never
   line numbers.

3. Apply plan §4b EXACTLY (docs/testing_strategy.org): insert §15
   before the trailing "* Instrumentation tiers for UI behavior
   (cross-reference)" section, byte-for-byte as given.

4. Proof protocol (plan §4d), in order, evidence quoted in your report:
   the version line (`version: 0.11.0`), the full-corpus lint
   (`exit=0`, captured without pipes), `bash -n` on the pasted run
   block, both check-workflows invocations (clean; counts equal to a
   pristine origin/main run), the composite fixture (all rows ok),
   `git diff origin/main...HEAD --stat` naming exactly the plan file,
   ci.yml and testing_strategy.org.

5. Gates per the long-command discipline — binding, restated verbatim:
   no coverage trio outside CI (CI's Code Coverage check is the
   oracle); the dispatcher owns the CI watch and teardown, your scope
   ends before that; every cargo invocation routes through
   scripts/memory-gate.sh, the full suite only as
   scripts/run-quality-gates.sh cargo nextest run --workspace; any
   subagent command expected over ~5 minutes runs backgrounded with
   short interleaved polls and useful work between polls, and you
   commit all landed work BEFORE beginning any wait; flock deferral
   (#879) — when the gate lock is contended and no other useful work
   remains, never block: commit all landed work, report "gate deferred:
   lock held by <holder>", and end the stage. Before committing,
   `grep MemAvailable /proc/meminfo` must show ≥ 16000000 kB. Never
   `--no-verify`; the pre-commit hooks run on every commit (fmt, the
   slint token lint, the stage-digest check, best-effort shellcheck,
   clippy through the memory gate).

6. ONE implementation commit (plan D7) on top of the plan's docs(plan)
   commits. Subject:
   `ci(workflows): one ShellCheck version on both sides — CI pins 0.11.0 via pipx, local spelling matches via uvx (#2240)`
   with a body recording the §4d evidence verbatim (the version line,
   the lint exit, bash -n, both check-workflows lines, the fixture
   result, the diff-stat) and one sentence noting CI cannot be run
   locally — the PR's first check run is the direct proof (plan §4d
   item 7). Every commit must build and pass hooks standalone
   (rebase-merge hygiene).

7. Backlog issues: open/comment on `backlog:` GitHub issues
   autonomously for any out-of-scope finding (AGENTS §7 standing
   authorization — "no push" never means "no issues"; search first with
   `gh issue list --search`, run gh from inside the lane, report the
   numbers). #2243 (the hook's PATH-binary residual) is already filed
   by stage 1 — comment, do not duplicate.

Report: per-edit confirmation (§4a/§4b) or any deviation and why, the
§4d evidence quoted, the nextest summary line, the commit SHA.
```

### 12b. Stage 3 prompt (reviewer)

```text
You are the stage-3 REVIEW agent for #2240 (branch
ci/shellcheck-pin-2026-12-22, one ShellCheck version on both sides).
The accepted plan is .artifacts/plans/2026-12-22-shellcheck-pin-plan.md
on the branch; §3 (D1–D7), §4 (allowed diff + proof protocol), §5–§8
are the acceptance criteria. Review; do not redesign.

THE CWD TRAP: the shell tool resets its working directory between
commands. EVERY command must start with
`cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-ci-shellcheck-pin-2026-12-22 && `
Never touch the main checkout (/home/viktoria/src/taskboard is STALE)
or another worktree. NO push except your PR's head branch in the ship
step; never `--no-verify`; never edit scripts/mutation-accepted.txt;
NEVER run cargo mutants in any form (operator ruling 2026-12-16);
never run the coverage trio; scratch under /var/tmp; SHELL SCRIPTS ARE
SHELLCHECK-GATED and the local proof spelling is the PINNED one:
`uvx --from 'shellcheck-py==0.11.0.1' shellcheck ...` — quote the
version line. Do NOT run scripts/worktree-doctor.sh. Your scope ENDS
at PR-open: you do NOT watch CI — the dispatcher owns the check watch,
teardown, and at-merge issue closures (#2240 via the PR's Closes line;
#2226 closed by the dispatcher with the evidence — do NOT put a close
keyword on #2226).

1. Begin by rebasing: `git fetch origin --prune`, rebase onto
   origin/main (drop already-merged duplicates; resolve only real
   conflicts), push `--force-with-lease` only if history was rewritten
   (never plain `--force`). The plausible collision is the sibling
   lane fix/memory-gate-arrival-order-2026-12-22 (its ci.yml hunk adds
   the Memory-Gate Arrival-Order Fixture Test step around line 252;
   this chunk's lines are the two shellcheck steps at 129–151) — after
   the rebase, re-verify both step NAME anchors
   (`Install pinned shellcheck 0.11.0 (pipx)`,
   `Shellcheck (scripts + git hooks)`) and say so in your report.

2. Read AGENTS.md (§5, §7, §8, §10) and the plan. Review the full
   post-rebase diff `git diff origin/main...HEAD` against plan §4c:
   exactly three files (.artifacts/plans/2026-12-22-shellcheck-pin-plan.md,
   .github/workflows/ci.yml, docs/testing_strategy.org), nothing else.

3. Functional focus (this chunk's specific traps, not generic advice):
   (a) the Shellcheck step's run block is BYTE-EQUAL to origin/main
       (`shellcheck --version` + `shellcheck -x scripts/*.sh
       tests/scripts/*.sh .githooks/*`) — only its comment changed;
   (b) the new install step's assert is present and exact:
       `shellcheck --version | grep -Fx 'version: 0.11.0'` — a weaker
       assert (grep without -x, a different version, or no assert) is a
       finding;
   (c) NO `probe:` input anywhere in the diff and NO
       `.github/actions/install-apt-packages` change — the composite,
       its fixture, and its 14 other callers are untouched (D4);
   (d) `.githooks/pre-commit` and every `scripts/*.sh` are untouched
       (D6); no `.rs`, no golden, no sidecar anywhere in the diff;
   (e) docs §15 sits between §14 and the "* Instrumentation tiers"
       epilogue, and its uvx spelling is byte-equal to the plan's §4b
       (the pinned `'shellcheck-py==0.11.0.1'`, not the old unpinned
       spelling);
   (f) check-workflows acceptance: `--self-test` all-pass and the plain
       run clean, counts equal to origin/main's (no workflow/composite
       added);
   (g) no test weakened or deleted; no severity filter added to the
       Shellcheck step (non-goal §10.1).

4. Code-quality mandate (verbatim, binding): beyond functional review,
   evaluate (a) code quality: naming, comment discipline (comments
   state constraints, not narration), idiomatic use of the approved
   stack, no dead code or speculative generality; (b) the Single
   Responsibility Principle: ci.yml owns the wiring, the docs section
   owns the spelling's durable home, neither duplicates the other's
   content beyond the one cross-reference; (c) a single level of
   abstraction per body. Findings are fixed on the branch (amend into
   the chunk's commit — no duplicate-subject fixups), then the proofs
   re-run.

5. Re-run the proofs yourself (plan §4d/§7): the version line, the
   full-corpus pinned lint (exit=0 without pipes), bash -n on the run
   block, both check-workflows invocations, the composite fixture, the
   workspace suite `scripts/run-quality-gates.sh cargo nextest run
   --workspace` (background + poll; flock-defer per #879 if contended —
   report "gate deferred: lock held by <holder>" and end cleanly if
   so), and the dupscan stand-in
   `python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10`
   (no `.rs` in the diff: expect vacuous-clean — exit 0 and no
   `counted:` line above zero; anything else is a finding). Any failure
   is a finding.

6. Ship: push the branch, open the PR to main with gh — title
   `ci(workflows): one ShellCheck version on both sides — CI pins 0.11.0 via pipx, local spelling matches via uvx (#2240)`;
   body summarises: the pin shape (pipx install of
   `shellcheck-py==0.11.0.1` with the version assert; the apt
   composite call replaced; the run block byte-equal), the evidence
   (§4d lines), the #2226 resolution note ("its skip-when-shipped
   probe has nothing left to skip — the apt install step is replaced;
   the dispatcher closes it with this evidence at landing", NO close
   keyword), and the note that the PR's own first Code Quality &
   Linting run is the direct CI proof (the install step's resolution +
   version lines and the Shellcheck step's `version: 0.11.0` must show
   green in the log). Close with exactly: `Closes #2240`. Do not link
   any other issue with a close keyword (#2226 and #2243 are named as
   related, untouched-by-keyword). main is branch-protected: never
   merge.
   Linting run is the direct CI proof (the install step's resolution +
   version lines and the Shellcheck step's `version: 0.11.0` must show
   green in the log). Close with exactly: `Closes #2240`. Do not link
   any other issue with a close keyword (#2226 and #2243 are named as
   related, untouched-by-keyword). main is branch-protected: never
   merge.

7. Backlog issues: open/comment on `backlog:` GitHub issues
   autonomously for any out-of-scope finding (AGENTS §7 standing
   authorization); list the numbers in your report.

Report: verdict, findings (functional + mandate), what you fixed, PR
URL, the rebase outcome, worktree state.
```

## 13. Completion bookkeeping (dispatcher actions at landing)

- Merge closes **#2240** (`Closes #2240` in the PR body).
- **#2226** is closed by the dispatcher with the evidence (decision 15's
  interplay sentence + this plan's D4): the apt install step its probe
  targeted no longer exists.
- The dispatcher updates its out-of-repo box-rules file
  (`/var/tmp/tbdisp-verify/AGENT-RULES.md`): the "run BOTH versions"
  ShellCheck stand-in rule becomes the pinned spelling
  (`uvx --from 'shellcheck-py==0.11.0.1' shellcheck -x scripts/*.sh
  tests/scripts/*.sh .githooks/*`).
- The plan permalink in the #2240 comment is a branch copy until merge;
  the dispatcher repoints it at main.
