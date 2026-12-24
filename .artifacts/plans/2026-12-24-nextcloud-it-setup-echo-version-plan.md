# [Plan] The Nextcloud IT setup script echoes the resolved versions (#2361) — Dispatch Plan & Agent Prompts

- **Date**: 2026-12-24
- **Kind**: dispatch plan — three-stage agent prompts (planning →
  implementation → review) for the single chunk of issue #2361
  ("`scripts/nextcloud_it_setup.sh` never echoes the resolved Nextcloud
  version — red runs leave the NC point release unknown"). No code in
  this commit.
- **Origin**: issue #2361 and its comment thread (the 2026-12-24
  reproduction: local tier resolved Nextcloud 35.0.1 / Deck 1.19.0 while
  CI resolved Deck 1.19.3 on 2026-12-16 — the pointers move both ways);
  `docs/testing_strategy.org` §8 (the docker tier contract and the
  known-server matrix), §9 (suite discipline), §15 (pinned shellcheck);
  `docs/agent_dispatch.org` §2 (long-command discipline), §5 (prompt
  organisation); AGENTS.md §7 (artefacts, backlog duty), §8 (git), §10
  (quality gates).
- **Status**: READY — one chunk, dispatchable now. Deliberately **not**
  dispatched: the wider fixture coverage of the setup script (the
  `--ci` GITHUB_ENV branch, the pinned-deck mismatch `die`, the
  poll-timeout path, `cmd_down`) — filed as backlog issue #2375 and
  untouched by this chunk.

## 1. The measured gap (every claim read on the tree)

- The setup script polls readiness but throws the version away:
  `poll_ready` (`scripts/nextcloud_it_setup.sh:49-65`) fetches
  `<BASE_URL>/status.php` through a python heredoc and checks only
  `.get("installed") is True` (line 59); `versionstring` and `version`
  — the two fields that identify the resolved point release — are
  never read, never printed.
- The Deck version is equally unprintable on the default leg:
  `install_deck` (`scripts/nextcloud_it_setup.sh:78-89`, the empty
  `DECK_VERSION` app-store path) installs and returns; only the
  pinned variant `install_deck_pinned` reads the installed version
  (`scripts/nextcloud_it_setup.sh:114`,
  `got="$(occ app:list | awk '/ - deck:/{print $3; exit}')"`) and only
  to compare it against `DECK_VERSION`. On the weekly `stable` leg
  (`DECK_VERSION` empty), no line in the log states what the app store
  actually served.
- The consequence, measured: the weekly lane's red runs cannot be
  compared with green ones by server version (issue #2361 body; the
  #2358 planning round lost its environment-change evidence to exactly
  this). `docs/testing_strategy.org` §8's known-server matrix (§8
  "Known-server matrix", the "Tier 2 docker" row) records resolved
  versions by hand today ("nextcloud:35 (35.0.1), Deck app 1.19.0, as
  of 2026-10-08") — CI resolved Deck 1.19.3 on 2026-12-16 — the hand
  record drifts because no log line ever carries the resolution.
- The stream contract the change must respect (quoted,
  `scripts/nextcloud_it_setup.sh:162`, inside `cmd_up`):
  `# Everything noisy goes to stderr: stdout is eval'd as an export
  block.` `emit_exports` (`scripts/nextcloud_it_setup.sh:143-157`)
  prints exactly three `export <prefix>_URL/_USER/_TOKEN` lines on
  stdout (heredoc, lines 145-149) and, under `--ci`, appends the same
  three to `$GITHUB_ENV` (lines 150-156). Every other call in `cmd_up`
  redirects to stderr: compose `up … >&2`, `poll_ready >&2`,
  `install_deck >&2`, `create_it_user >&2`
  (`scripts/nextcloud_it_setup.sh:165-169`). A version line on stdout
  would be `eval`'d by consumers — it must not go there.
- Verified, not assumed: a stderr line reaches the CI log. The weekly
  step "Start dockerized Nextcloud (Deck, test user, app password)"
  runs `scripts/nextcloud_it_setup.sh up --ci` with no output
  redirection (`.github/workflows/nextcloud-integration.yml:77-82`),
  and GitHub Actions streams both stdout and stderr into the step log.
  The channel is already proven in-lane: the occ "deck <version>
  installed" echo the issue cites rides `occ` stdout redirected to
  stderr by `install_deck >&2` and is exactly what the 2026-12-16 CI
  log showed (Deck 1.19.3). So stderr is the destination, and no
  workflow change is needed on the runtime lane.
- The two legs whose resolution the log must carry
  (`.github/workflows/nextcloud-integration.yml:42-57`): `stable` =
  `nextcloud:35-apache` + app-store Deck latest (moving pointers);
  `floor` = `nextcloud:33-apache` + Deck pinned `v1.17.5`. CI already
  guarantees lane teardown (`Teardown` step, `if: always()`,
  `.github/workflows/nextcloud-integration.yml:102-104`).
- Where a new fixture test would run: every `tests/scripts/*-test.sh`
  has its own step in the script-fixture block of ci.yml (steps named
  "… Fixture Test", `.github/workflows/ci.yml:196-328`; the #1675 law
  quoted in those comments: "every tests/scripts/*-test.sh must run
  here" — a red script test that only fails on dev boxes sat unnoticed
  on main). A new test file therefore brings exactly one ci.yml step.
- `nextcloud_it_setup.sh` has no fixture test today
  (`tests/scripts/` holds eleven tests, none for it; verified by
  listing and by searching ci.yml).

## 2. Chunk & branch

| Chunk | Origin slice | Branch | Covers | UX coverage | Size |
|---|---|---|---|---|---|
| 1 | issue #2361 | `ci/nextcloud-it-setup-echo-version` (already created by the dispatcher off the fetched `origin/main`) | `scripts/nextcloud_it_setup.sh` echoes the resolved Nextcloud (`versionstring` + `version`) and Deck versions to stderr in the `up` path; new stub-docker fixture test; one ci.yml step. Non-goals: no `nextcloud-integration.yml` change, no `--ci`/GITHUB_ENV change, no export-block change, no `down`-path change, no fixture coverage beyond `cmd_up`'s output contract (#2375 owns the rest) | no UX plan in origin — internal-only, nothing a user sees | S |

**Dependency graph**: single chunk, off `origin/main`, no stacking.
**Dispatch mechanics**: one agent session per prompt, stage 2 then
stage 3, same worktree
`/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-ci-nextcloud-it-setup-echo-version`
(created by the dispatcher; stages never create or remove it — stage 3
leaves it in place, the dispatcher owns teardown).

## 3. The allowed diff (the whole diff)

1. `scripts/nextcloud_it_setup.sh` — +~16 lines: two tiny helpers
   (`report_nc_version`, `report_deck_version`) plus their two `>&2`
   call sites in `cmd_up` (see §4 D2/D3). Nothing else in the file
   moves; `emit_exports`, `poll_ready`, `install_deck*`,
   `create_it_user`, `mint_app_password`, `cmd_down` are untouched.
2. `tests/scripts/nextcloud-it-setup-test.sh` — new file, ~140-170
   lines, the house fixture pattern (see §5) with ONE documented
   departure (stage-3 correction, post-dispatch: matches the landed
   test): rows collect their verdicts and report together instead of
   aborting at the first failure — the house fail-fast `fail()` cannot
   show §5's ONE RED run with the version row failing while the
   stdout-contract row passes; the summary still exits nonzero on any
   failed row (`nextcloud-it-setup fixture: N/3 failed`; `3/3 ok` on
   green). Otherwise the house shape: `mktemp -d` scratch with `trap`
   cleanup set before anything can exit, numbered `ok N -` lines, all
   assertions typed/structural.
3. `.github/workflows/ci.yml` — +7-9 lines: one step in the fixture
   block (`.github/workflows/ci.yml:196-328`), named
   `Nextcloud-IT-Setup Fixture Test`, `run: bash
   tests/scripts/nextcloud-it-setup-test.sh`, with the #1675 comment
   pattern.

Total ~165-195 lines across three files. One behaviour commit (§9).

## 4. Recorded decisions (D1-D4; open variants are §7's ruling questions)

- **D1 — destination stream: stderr.** Verified, not assumed (§1): the
  eval contract is quoted at `scripts/nextcloud_it_setup.sh:162`; the
  stderr→CI-log channel is proven by the lane's existing `>&2`
  diagnostics. Not stdout, not GITHUB_ENV (the export block and its
  `--ci` branch keep exactly the three credential exports; a version
  export would change the eval contract every consumer has).
- **D2 — echo placement: two call sites, split per event.**
  `report_nc_version >&2` immediately after `poll_ready >&2` succeeds
  (`cmd_up`, right after `scripts/nextcloud_it_setup.sh:167`), and
  `report_deck_version >&2` immediately after `install_deck >&2`
  (after line 168). Reason: the issue's exact red-run case is an
  `install_deck` failure — split placement still leaves the NC point
  release in the log when the Deck leg of `cmd_up` dies; a single
  combined report after `install_deck` would leave both unknown there.
- **D3 — line format (the machine interface the test pins):**
  ```
  it-setup: resolved Nextcloud <versionstring> (version <version>)
  it-setup: resolved Deck <version>
  ```
  e.g. `it-setup: resolved Nextcloud 35.0.1 (version 35.0.1.1)` /
  `it-setup: resolved Deck 1.19.3`. `it-setup:` is the greppable
  contract token (low-collision, matches the script's role).
  `report_nc_version` re-fetches `status.php` (one `urllib` call — the
  server just passed readiness) and prints both fields;
  `report_deck_version` reads `occ app:list` with the exact awk idiom
  already proven by `install_deck_pinned`
  (`scripts/nextcloud_it_setup.sh:114`), via the two-step
  `local deck; deck="$(…)"` spelling (mirrors lines 113-114; avoids
  shellcheck SC2155 masking an exit code).
- **D4 — failure posture: die-loud (the house posture).** A failed
  `status.php` fetch seconds after readiness passed, or an empty Deck
  read after `install_deck` returned, is the "silently wrong-tier
  instance" the script's own comments refuse
  (`install_deck_pinned` dies at `scripts/nextcloud_it_setup.sh:110`
  and `:115-116`); `set -euo pipefail` propagates the failure.
  The integration tests would hit the same broken server anyway.

## 5. Proof protocol (TDD at the shell boundary)

The oracle is a new fixture test, `tests/scripts/nextcloud-it-setup-test.sh`,
built on the house stub-binary pattern (the precedent:
`tests/scripts/install-apt-packages-test.sh` and
`tests/scripts/apt-retry-install-test.sh` use fake sudo/apt-get shims;
the typed-outcome precedent statement is in
`tests/scripts/commit-clippy-mode-test.sh:1-15`). It runs
`bash scripts/nextcloud_it_setup.sh up` end-to-end with:

- a stub `docker` first on PATH answering only the invocations `cmd_up`
  makes: `compose … up -d --wait` → exit 0; `compose … exec -T …
  nextcloud php occ <args>` → dispatching on the occ args —
  `app:list` (no deck line before install, `  - deck: 1.19.3` after,
  flipped via a scratch state file), `app:install deck` (prints an
  install line, flips the state file), `user:info taskboard-it`
  (prints a body without the bare username), `user:add
  --password-from-env taskboard-it` (exit 0), `list` (a command list
  containing `user:add-app-password`), `user:add-app-password
  taskboard-it` (consumes stdin, prints an `app password:` line then a
  ≥20-char alphanumeric stub token);
- a local status.php stand-in (python http.server on 127.0.0.1 at the
  test's chosen port) serving
  `{"installed": true, "versionstring": "35.0.1", "version":
  "35.0.1.1"}`, polled alive with a deadline before the setup script
  runs;
- the script's own env seams: `TASKBOARD_IT_PORT` (the stand-in's
  port), `EXPORT_PREFIX=TASKBOARD_IT_TEST`,
  `TASKBOARD_IT_USER_PASSWORD` (a throwaway constant),
  `DECK_VERSION` empty (the stable-leg shape).

Assertions (typed/structural; the version line is the machine
interface, so its contract tokens + the injected values are asserted
exactly, per the commit-clippy-mode precedent):

1. **RED-first (the gap)**: stderr carries
   `it-setup: resolved Nextcloud 35.0.1 (version 35.0.1.1)` and
   `it-setup: resolved Deck 1.19.3`. **RED before the script change**
   (the lines do not exist — this is the measured gap reproduced at
   the boundary), GREEN after.
2. **The eval contract (guard row, already GREEN before and after)**:
   stdout is exactly three lines, each matching
   `^export TASKBOARD_IT_TEST_(URL|USER|TOKEN)=`; `eval`-ing the
   captured stdout sets URL/USER to the seam values and TOKEN to a
   ≥20-char alphanumeric; stdout contains neither `35.0.1` nor
   `1.19.3` (the change must not pollute the eval'd stream).
3. The whole `up` run exits 0.

**One bite**: revert the two `report_*` call sites in `cmd_up` → row 1
goes red; re-point either report's output to stdout (drop its `>&2`) →
row 2 goes red (stdout is no longer exactly the export block) and row 1
goes red with it — the same hunk moves the version line off stderr, so
the two-row red is one hunk's direct consequence, not a second defect
(stage-3 correction, post-dispatch: matches the landed evidence). Each
asserted behaviour has exactly one reverting hunk.

**The live docker tier (stage 2's real-server verification, after the
commit)**: `scripts/nextcloud_it_setup.sh up` (default singleton:
compose project `taskboard-it`, port 8370, empty `DECK_VERSION` — the
stable-leg shape) run ONCE, in the background, output captured under
`/var/tmp/` (never host `/tmp`), with the teardown
(`scripts/nextcloud_it_setup.sh down`, which removes the project and
volumes) guaranteed even on failure — mirrored on CI's own
`if: always()` teardown step. Facts the run must confirm: the two
`it-setup: resolved` lines appear with the true resolved pair (the
issue comment's manual `status.php` curl and `occ app:list` are the
expected values to compare against); the log carries no new stdout
noise. **Never touch the container named `competent_cerf` (foreign);
never set a `TASKBOARD_IT_SUFFIX` (that is another lane's instance
scoping).** The minted app password and export block are throwaway
credentials: they live in the captured log under `/var/tmp` only —
never in a committed file, a comment, a plan, or a report (quote only
the `it-setup: resolved` lines). If the docker daemon is unavailable
at stage-2 time, the live run is skipped and named as skipped in the
report — the fixture test remains the RED/GREEN oracle; the live run
is confirmation, not the gate.

## 6. Gates (this chunk compiles nothing)

- Pre-commit hooks, automatic on every commit: the pinned shellcheck
  lint over `scripts/*.sh tests/scripts/*.sh .githooks/*` (the hook's
  `run_pinned_lint`, `.githooks/pre-commit`), fmt + the
  commit-clippy-mode admission — in this never-built lane the staged
  set carries no `*.rs`, so clippy is skipped (the committed precedent:
  `commit-clippy-mode-test.sh` tests 4b/4c). Never `--no-verify`.
- The fixture test itself: `bash
  tests/scripts/nextcloud-it-setup-test.sh` — RED quoted before the
  change, GREEN after, both quoted in the commit body (not a cargo
  command; no memory gate needed).
- `bash -n scripts/nextcloud_it_setup.sh` and `bash -n
  tests/scripts/nextcloud-it-setup-test.sh` (a syntax parse, nothing
  executed).
- The pinned shellcheck spelling, run explicitly before handoff (CI's
  `Shellcheck (scripts + git hooks)` step has no severity filter;
  `docs/testing_strategy.org` §15):
  `uvx --from 'shellcheck-py==0.11.0.1' shellcheck -x scripts/*.sh
  tests/scripts/*.sh .githooks/*`, quoting `shellcheck --version`
  (`version: 0.11.0`) with the result.
- **NO cargo command of any kind, NO coverage trio, NO `cargo
  mutants`** — shell-only chunk; CI's Code Coverage job remains the
  coverage oracle. Every cargo invocation goes through
  `scripts/memory-gate.sh` — this chunk runs none.
- The SonarCloud duplication stand-in (`dupscan.py`) does **not**
  apply: only `.rs` is analysed; this diff is `.sh`/`.yml`/`.md`.

## 7. Needs a ruling (internal-only — this chunk changes nothing a
user can see; the dispatcher may take the recommended option under the
operator's standing authorisation and record it on #2361)

- **Q1 — echo placement.** (a) *Split per event* (recommended): NC
  line after `poll_ready`, Deck line after `install_deck` — the NC
  point release survives a Deck-install failure, the issue's exact
  red-run case (D2). (b) Single combined report after `install_deck`
  — one call site, but both facts lost when the Deck leg dies.
- **Q2 — failure posture of the version reads.** (a) *Die-loud*
  (recommended, D4): a versionless instance is the wrong-tier case the
  script already dies for; matches the house posture. (b) Tolerate:
  print `unknown` placeholders and let `up` succeed — diagnostics
  never block, but a red-log line then coexists with a version the log
  cannot name.
- **Q3 — line format.** (a) `it-setup: resolved Nextcloud
  <versionstring> (version <version>)` + `it-setup: resolved Deck
  <version>` (recommended, D3): both status.php fields, greppable
  token, human-scannable. (b) `nextcloud_it_setup:` prefix (longer,
  unambiguous but noisy). (c) Bare values (no token — hostile to
  grep).
- **Q4 — test policy.** (a) *Stub-docker fixture test + one ci.yml
  step* (recommended): the eval contract and the version data flow are
  exactly what a shell boundary test can assert honestly, docker-free,
  hermetic in CI; the #1675 law then wires it
  (`.github/workflows/ci.yml:196-328` pattern). (b) No fixture test;
  the docker tier is the only honest oracle — then ci.yml is untouched
  but the contract (stdout purity) has no regression guard and the
  chunk's behaviour is unverifiable until the next weekly CI run.

## 8. Sequencing

1. Stage 2 (implementation): read → fixture test RED (quote the run) →
   script change → fixture test GREEN (quote) → `bash -n` + pinned
   shellcheck → one behaviour commit (subject/body per §9) → the live
   docker run in the background with guaranteed teardown (§5) → amend
   only if the live run exposes a defect (no duplicate-subject
   fixups) → report. No push, no PR.
2. Dispatcher verifies stage 2's landed state in the worktree (commits
   present, tree clean) before dispatching stage 3.
3. Stage 3 (review): rebase-first onto `origin/main` → review the full
   post-rebase branch diff against §2's covers/non-goals and §10's
   mandate → re-run the shell gates (fixture test, `bash -n`, pinned
   shellcheck) → fix findings on the branch → push, open the PR →
   **stop at PR-open** (the dispatcher owns the CI watch, the
   merge-state verification, teardown, and the at-merge closure of
   #2361). Worktree stays; the dispatcher removes it.

## 9. Commit & PR shape

- The chunk's ONE behaviour commit (script + fixture test + ci.yml
  step together — it must stand alone under rebase merges):
  subject `ci(nextcloud-it): the setup script echoes the resolved
  Nextcloud and Deck versions (#2361)`; body records the RED run, the
  GREEN run, the shellcheck result, and (when available) the live-run
  confirmation. **No closing keyword in any commit message** (no
  `closes`/`fixes`/`resolves` before a number); the plain `(#2361)`
  reference is fine. Never cite a commit by sha in any message or
  artefact — this repo merges by rebase.
- PR (opened by stage 3, targeted at `main`): title exactly
  `ci(nextcloud-it): the setup script echoes the resolved Nextcloud
  and Deck versions (#2361)`; body carries `Closes #2361` and nothing
  else with a closing keyword — #2375 is named only as related and
  untouched by this PR.

## 10. Prompt 2 (stage 2 — implementation)

```text
You are the stage-2 IMPLEMENTATION agent for issue #2361 in D4id4los/taskboard ("the Nextcloud IT setup script echoes the resolved versions", branch ci/nextcloud-it-setup-echo-version). Your approved plan is .artifacts/plans/2026-12-24-nextcloud-it-setup-echo-version-plan.md in the worktree — read it first, then AGENTS.md, docs/testing_strategy.org §8/§9/§15, docs/agent_dispatch.org §2.

DISCIPLINE (binding, verbatim):
- THE CWD TRAP: your shell resets its working directory on EVERY command — every command starts with `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-ci-nextcloud-it-setup-echo-version && `. Your ONLY worktree is that one; never create or remove a worktree; never read or run anything under /home/viktoria/src/taskboard (a stale checkout — its on-disk scripts are stale too).
- Long-command discipline (docs/agent_dispatch.org §2): a subagent is killed after ~600s without observable activity; any command expected over ~5 minutes runs backgrounded, with short interleaved polls and useful work between polls; commit all landed work BEFORE any wait; the coverage trio never runs inside a subagent; when a gate lock is contended and no useful work remains, never block — commit all landed work, report "gate deferred: lock held by <holder>", end the stage.
- Every cargo invocation goes through `scripts/memory-gate.sh` — this chunk runs none.
- Never `--no-verify`; the pre-commit hooks gate every commit.
- The commit's message carries no closing keyword; the PR body carries `Closes #2361`.
- Background hygiene: stop ONLY background commands YOU started, by the task id or PID your own tool call returned — never by command pattern (`pkill -f`, `pgrep -f | xargs kill`); other agents' and the dispatcher's processes run on this box. A leaked poller of yours is harmless; report it instead of hunting it.
- Out-of-scope findings become `backlog:` GitHub issues (or comments on existing ones) immediately — "no push" never means "no issues" (AGENTS §7 standing authorization); search first (`gh issue list --repo D4id4los/taskboard --search "<keywords>" --state all --limit 20`). #2375 already owns the setup-script coverage expansion; do not duplicate it.

START: check `git rev-parse --abbrev-ref HEAD` (= ci/nextcloud-it-setup-echo-version) and `git status --short` (clean; one docs(plan) commit over origin/main). Then read the plan §1-§9 and the three files you will touch.

IMPLEMENT exactly per the plan, TDD order:
1. Write tests/scripts/nextcloud-it-setup-test.sh per plan §5 (stub docker on PATH, local status.php stand-in, env seams TASKBOARD_IT_PORT / EXPORT_PREFIX=TASKBOARD_IT_TEST / TASKBOARD_IT_USER_PASSWORD, DECK_VERSION empty). Run it against the UNCHANGED script: `bash tests/scripts/nextcloud-it-setup-test.sh` — it MUST fail on the version-line assertions (row 1) while the stdout-contract row passes. Quote that RED output.
2. Change scripts/nextcloud_it_setup.sh per plan §3/§4 (report_nc_version after poll_ready, report_deck_version after install_deck, both >&2, die-loud posture, the two-step local spelling to avoid SC2155, the install_deck_pinned awk idiom for the Deck read). Re-run the fixture test — GREEN; quote the run.
3. Add the ci.yml step per plan §3 (Nextcloud-IT-Setup Fixture Test, the #1675 comment pattern, `run: bash tests/scripts/nextcloud-it-setup-test.sh`). Do NOT touch .github/workflows/nextcloud-integration.yml.
4. Gates: `bash -n` both shell files; run exactly the pinned spelling `uvx --from 'shellcheck-py==0.11.0.1' shellcheck -x scripts/*.sh tests/scripts/*.sh .githooks/*` and quote `shellcheck --version` (version: 0.11.0) — info-level findings fail CI too. NO cargo command, no coverage trio, no cargo mutants; the SonarCloud duplication stand-in does not apply (shell/yaml only). Before committing: `grep MemAvailable /proc/meminfo` must be ≥ 16000000 kB.
5. Commit ONE standalone commit: subject `ci(nextcloud-it): the setup script echoes the resolved Nextcloud and Deck versions (#2361)`; body records the RED run, the GREEN run, the shellcheck result. No closing keyword in the message. Never `--no-verify`. Never cite a commit sha anywhere.
6. Live docker-tier verification (after the commit; one run, in the background): `cd <lane> && scripts/nextcloud_it_setup.sh up > >(tee /var/tmp/taskboard-it-echo-verify.out) 2> >(tee /var/tmp/taskboard-it-echo-verify.err >&2)` — or a simpler two-file capture; poll the log; then GUARANTEE teardown `scripts/nextcloud_it_setup.sh down` even if `up` failed (run it unconditionally in your cleanup path; it removes compose project taskboard-it + volumes). NEVER touch the container named `competent_cerf` (foreign); never set TASKBOARD_IT_SUFFIX. The minted app password and export block are throwaway: they live under /var/tmp only — never in a committed file, comment, or report (quote only the `it-setup: resolved` lines). If the docker daemon is unavailable, SKIP the live run and name it skipped in your report — the fixture test is the oracle. If the live run exposes a defect (bad parse, wrong stream), fix it and amend the behaviour commit (no duplicate-subject fixups), re-run the gates, quote the corrected evidence.
7. No push, no PR — shipping is stage 3's task. Never push to or merge main.
8. Backlog issues per the standing authorization (above); list the numbers in your report.

Report: per-gate results (fixture RED + GREEN quoted, bash -n, shellcheck + version), the live-run evidence (the two it-setup: resolved lines, or the skip named), any deviation from the plan and why.
```

## 11. Prompt 3 (stage 3 — review)

```text
You are the stage-3 REVIEW agent for issue #2361 in D4id4los/taskboard (branch ci/nextcloud-it-setup-echo-version). Your approved plan is .artifacts/plans/2026-12-24-nextcloud-it-setup-echo-version-plan.md — read it first, then AGENTS.md, docs/testing_strategy.org §8/§9/§15, docs/agent_dispatch.org §2/§3; the code-quality mandate below applies to you.

DISCIPLINE (binding, verbatim):
- THE CWD TRAP: your shell resets its working directory on EVERY command — every command starts with `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-ci-nextcloud-it-setup-echo-version && `. Your ONLY worktree is that one; never create or remove a worktree (teardown is the dispatcher's); never read or run anything under /home/viktoria/src/taskboard (a stale checkout — its on-disk scripts are stale too).
- Long-command discipline (docs/agent_dispatch.org §2): a subagent is killed after ~600s without observable activity; any command expected over ~5 minutes runs backgrounded, with short interleaved polls and useful work between polls; commit all landed work BEFORE any wait; the coverage trio never runs inside a subagent; when a gate lock is contended and no useful work remains, never block — commit all landed work, report "gate deferred: lock held by <holder>", end the stage.
- Every cargo invocation goes through `scripts/memory-gate.sh` — this chunk runs none.
- Never `--no-verify`; the pre-commit hooks gate every commit.
- The commit's message carries no closing keyword; the PR body carries `Closes #2361`.
- STAGE 3'S SCOPE ENDS AT PR-OPEN: push the branch, open the PR, report the URL — the dispatcher owns `gh pr checks --watch`, the mergeStateStatus CLEAN verification, the worktree teardown, and the at-merge issue closures.
- Background hygiene: stop ONLY background commands YOU started, by the task id or PID your own tool call returned — never by command pattern (`pkill -f`, `pgrep -f | xargs kill`); a leaked poller of yours is harmless; report it instead of hunting it.
- Out-of-scope findings become `backlog:` GitHub issues (or comments on existing ones) immediately — "no push" never means "no issues" (AGENTS §7 standing authorization); search first. #2375 owns the setup-script coverage expansion; comment it, never duplicate it.

BEGIN: `git fetch origin --prune`; rebase the branch onto origin/main (the AGENTS §8 rebase dance — resolve only real conflicts; push `--force-with-lease` only if the rebase rewrote history). The sequencer-replay law (docs/agent_dispatch.org §2) binds rewritten commits: at the rewritten tip re-run `scripts/memory-gate.sh --preflight cargo fmt --all -- --check` (the fmt pair; preflight mode — it compiles nothing and this lane never builds); clippy adds no information here because the diff carries no `.rs` file — state that reasoning in your report rather than silently skipping. Then review the ENTIRE branch diff (`git diff origin/main...HEAD`) against the post-rebase base.

FUNCTIONAL FOCUS (this chunk's specific traps, from the plan):
- The eval contract: EVERY new output line in cmd_up's path is on stderr (`>&2` present at both call sites); emit_exports, poll_ready, install_deck*, create_it_user, mint_app_password, cmd_down are byte-identical; .github/workflows/nextcloud-integration.yml is untouched; no version value reaches stdout anywhere in the new code.
- The fixture test actually pins the contract: the RED-first assertion is the version line (and would fail on a revert of the call sites), the stdout-contract row asserts exactly three export lines + eval'd values, and the stub docker + status.php stand-in answer ONLY the invocations cmd_up makes (no real docker, no real network beyond 127.0.0.1).
- The diff shape: only the three planned files; the ci.yml step sits in the fixture block with the #1675 comment pattern; no sha citations anywhere; no credentials in any committed file; no text assertions beyond the machine-interface tokens the plan's D3 defines.
- The commit body quotes RED and GREEN evidence and carries no closing keyword.
- The rulings §7: stage 2 implemented the recommended options; any deviation is named in its report — verify each deviation is either recorded in the plan or flagged back to the dispatcher.

CODE-QUALITY MANDATE (stage 3, every chunk): beyond functional review, evaluate (a) code quality: naming, comment discipline (comments state constraints, not narration), idiomatic use of the approved stack, no dead code or speculative generality, test quality per AGENTS §5; (b) the Single Responsibility Principle: the crate-role boundaries of AGENTS §2 are the SRP line — a boundary violation is an SRP violation (here: no business logic beyond the diagnostic echo enters the script; the UI/UI-adjacent layers are untouched); (c) a single level of abstraction per function body: a function either orchestrates named operations or works in primitive data, never mixes. Findings are fixed on the branch like any other finding.

RE-RUN THE GATES yourself: `bash tests/scripts/nextcloud-it-setup-test.sh` (green), `bash -n` both shell files, the pinned shellcheck spelling `uvx --from 'shellcheck-py==0.11.0.1' shellcheck -x scripts/*.sh tests/scripts/*.sh .githooks/*` (quote `shellcheck --version`, version: 0.11.0), `scripts/memory-gate.sh --preflight cargo fmt --all -- --check`. Any failure is a finding. NO cargo beyond that one preflight fmt; no coverage trio; no cargo mutants. Before committing: `grep MemAvailable /proc/meminfo` ≥ 16000000 kB.

FIX every issue directly on the branch (amend/reword into the chunk's commit — no duplicate-subject fixups; a plan correction is its own docs(plan) commit).

SHIP: push the branch (the rebase dance's `--force-with-lease` if history was rewritten; never plain `--force`), open the PR to main with gh — title EXACTLY `ci(nextcloud-it): the setup script echoes the resolved Nextcloud and Deck versions (#2361)`, body carries `Closes #2361` and nothing else with a closing keyword (name #2375 only as related, untouched by this PR). Then STOP: no `gh pr checks --watch`, no merge-state polling, no worktree removal — the dispatcher owns all three.

Backlog issues per the standing authorization; list the numbers in your report.

Report: verdict; findings (functional + mandate); what you fixed; PR URL; the worktree left in place for the dispatcher's teardown. Never merge; never touch main.
```

## 12. Completion bookkeeping

- The dispatcher closes #2361 at the merge (its record; the PR body's
  `Closes #2361` links it). The dispatcher repoints #2375's and the
  #2361 comment's branch-copy links at `main` after the merge.
- **Deliberately not dispatched here**: the setup script's remaining
  fixture coverage (`--ci` GITHUB_ENV branch, pinned-deck mismatch
  `die`, poll-timeout path + a possible `READY_DEADLINE` seam,
  `cmd_down`) — backlog #2375, untouched by this chunk.
- Follow-up value this chunk feeds: the known-server matrix in
  `docs/testing_strategy.org` §8 ("Tier 2 docker" row) can henceforth
  cite the `it-setup: resolved` lines from a run's log instead of a
  manual `status.php` curl; updating that dated row is future
  documentation work, not part of this chunk.
