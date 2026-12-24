# Plan — The workflow lint's self-test asserts every violation code it emits (#2323) — Dispatch Plan & Agent Prompts

- **Date**: 2026-12-24
- **Kind**: dispatch plan — three-stage agent prompts (planning →
  implementation → review) for ONE chunk: extending `_self_test` in
  `scripts/check-workflows.py` with five fixture suites so all 16
  violation codes that currently have no fixture become
  self-test-asserted (issue #2323). No production-code change; no code
  in this commit.
- **Origin**: issue #2323 (backlog, `ci`/`testing`/`p3`/`effort:low`/
  `scope:existing`) — "check-workflows.py's self-test asserts 11 of its
  26 violation codes — 15 codes have no fixture". The newest
  fixture-suite model is the #2280 plan
  (`.artifacts/plans/2026-12-23-workflow-lint-step-name-space-hash-plan.md`,
  merged as `33e53b3fb`); issue #2324 (widening the space-hash rule to
  more name-like keys) is a DIFFERENT chunk and stays out of scope
  (§2 premise 8).
- **Status**: **READY** — dispatchable immediately. Nothing gates; the
  worktree
  `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-ci-workflow-lint-self-test-uncovered-codes-2026-12-24`
  (branch `ci/workflow-lint-self-test-uncovered-codes-2026-12-24`, cut
  from fetched `origin/main` = `ae0035efd`) already exists; stage 2
  continues in it. Deliberately **not** dispatched here: the computed
  suite count (backlog #2340) and the space-hash widening (#2324).

## Needs a ruling

**None.** Audited (§2 premises 2, 7): every one of the 16 uncovered
codes is emitted by a syntactically VALID YAML file, so every fixture
is a plain broken-semantics file; no two codes need to co-occur in one
file (the `run_case` harness takes multi-file fixtures, and the two
early-return pairs — missing-jobs/invalid-jobs vs the job-level codes —
live in separate files of the same suite); `no-workflows` is a
whole-suite property (the synthetic repo must contain zero workflow
files) and rides in the one suite whose file set is actions-only.
Nothing here changes what CI rejects or what the lint emits — it only
pins existing emissions. No UX surface (internal test gap in a
developer tool): no UX journey plan, no mockup sheet.

## 1. Chunk & ordering

| Chunk | Origin slice | Branch | Covers | UX coverage | Size |
|---|---|---|---|---|---|
| 1 | #2323 (whole issue) + §2–§5 here | `ci/workflow-lint-self-test-uncovered-codes-2026-12-24` (exists, off `ae0035efd`) | `scripts/check-workflows.py` `_self_test` only: five new `run_case` suites + the suite-count literal. Explicit non-goals: no rule, loader, or emission-site change; no ci.yml change; no #2324 widening; no computed suite count (#2340). | no UX plan in origin — CI-only, no user-visible surface | S |

**Dependency graph**: single chunk, no ordering constraints. **#2324
lands after this one**: the two chunks share exactly one line — the
suite-count literal at `scripts/check-workflows.py:1027` (a one-line
textual conflict, trivial rebase) — and #2324 would add suites in the
same region of `_self_test`; this chunk is dispatched first, #2324 is
open and unscheduled.

**Dispatch mechanics**: one agent session per prompt, stage 2 → stage 3
(stage 1 is this plan, already landed). Stage prompts restate the
long-command discipline verbatim. The dispatcher verifies each stage's
landed state in the worktree before dispatching the next
(`docs/agent_dispatch.org` §3), owns the CI watch, the teardown, and
the at-merge closure of #2323. Worktree/doctor rules per AGENTS §8 and
`docs/agent_dispatch.org` §6 apply unchanged (branch names never
reused after landing; resume rounds take `<branch>-v2`; the dispatcher
runs a current copy of `scripts/worktree-doctor.sh` before recreating
a worktree).

## 2. Premises (measured 2026-12-24, `origin/main` @ `ae0035efd`; no cargo run — every fact by reading, `git grep`, or the pure-Python lint)

All citations are `scripts/check-workflows.py` at `ae0035efd` unless
stated. Planner ran `python3 -B scripts/check-workflows.py --self-test`
→ `check-workflows self-test: ALL PASS (10 fixture suites)`, exit 0,
and `python3 -B scripts/check-workflows.py` →
`workflow lint: clean (8 workflow(s), 3 composite action(s))`, exit 0.

1. **The lint emits 29 distinct violation codes.** Mechanical
   cross-check: `grep -oE '"[a-z][a-z-]{4,}"' scripts/check-workflows.py
   | sort -u` plus a full read. Emitting lines:

   | # | Code | Emitted at (line) | Emitter |
   |---|---|---|---|
   | 1 | `duplicate-key` | 227 | `_load_yaml_mapping` |
   | 2 | `yaml-error` | 230 | `_load_yaml_mapping` |
   | 3 | `root-not-mapping` | 233–239 | `_load_yaml_mapping` |
   | 4 | `missing-local-uses` | 258, 268, 282, 291 | `_check_local_uses` |
   | 5 | `duplicate-on` | 301 | `_check_on_trigger` |
   | 6 | `missing-on` | 304 | `_check_on_trigger` |
   | 7 | `unknown-on-event` | 311, 321, 331 | `_check_on_trigger` |
   | 8 | `invalid-on` | 316, 326, 357, 366 | `_check_on_trigger` |
   | 9 | `invalid-schedule` | 339, 349 | `_check_on_trigger` |
   | 10 | `invalid-steps` | 383 | `_check_steps` |
   | 11 | `step-not-mapping` | 391–397 | `_check_steps` |
   | 12 | `unknown-step-key` | 402 via `unknown_code` (387) | `_check_steps` (workflow) |
   | 13 | `unknown-composite-step-key` | 402 via `unknown_code` (387) | `_check_steps` (composite) |
   | 14 | `step-missing-uses-or-run` | 410, 430, 441 | `_check_steps` |
   | 15 | `step-both-uses-and-run` | 415–423 | `_check_steps` |
   | 16 | `composite-run-missing-shell` | 444–451 | `_check_steps` |
   | 17 | `name-space-hash` | 551–558 | `_check_name_space_hash` (#2280) |
   | 18 | `unknown-top-level-key` | 570–574 | `lint_workflow` |
   | 19 | `missing-jobs` | 579–581 | `lint_workflow` |
   | 20 | `invalid-jobs` | 582–586 | `lint_workflow` |
   | 21 | `job-not-mapping` | 591–597 | `lint_workflow` |
   | 22 | `unknown-job-key` | 599–603 | `lint_workflow` |
   | 23 | `invalid-job-uses` | 605–608 | `lint_workflow` |
   | 24 | `job-uses-and-steps` | 611–618 | `lint_workflow` |
   | 25 | `missing-runs-on` | 620–623 | `lint_workflow` |
   | 26 | `missing-steps` | 624–627 | `lint_workflow` (job) |
   | 27 | `unknown-action-top-level-key` | 642–646 | `lint_action` |
   | 28 | `invalid-action-runs` | 649–653 | `lint_action` |
   | 29 | `missing-steps` (composite; same string as 26) | 656–659 | `lint_action` |
   | 30 | `no-workflows` | 678–681 | `lint_repo` |

   (30 rows, 29 distinct codes — `missing-steps` is one code string
   emitted from two sites: 624–627 workflow, 656–659 composite.)

2. **The ten existing fixture suites assert 13 distinct codes** (read
   of `_self_test`, lines 689–1021): suite 1 valid-tree negative; 2
   `step-missing-uses-or-run`; 3 `step-both-uses-and-run`; 4
   `composite-run-missing-shell` + `step-missing-uses-or-run`; 5
   `unknown-top-level-key` + `unknown-job-key`; 6 `unknown-on-event` +
   `invalid-on` + `missing-on`; 7 `missing-local-uses` ×3; 8 negative
   (quoted `"on":`, list `on:`, valid local reusable call); 9
   `yaml-error` + `duplicate-key`; 10 `name-space-hash` ×4 (#2280).
   Asserted set: {1, 2, 4, 6, 7, 8, 12, 14, 15, 16, 17, 18, 22} by the
   table above's numbering = 13 codes. The 16 uncovered codes, named:
   `duplicate-on`, `invalid-action-runs`, `invalid-job-uses`,
   `invalid-jobs`, `invalid-schedule`, `invalid-steps`,
   `job-not-mapping`, `job-uses-and-steps`, `missing-jobs`,
   `missing-runs-on`, `missing-steps`, `no-workflows`,
   `root-not-mapping`, `step-not-mapping`,
   `unknown-action-top-level-key`, `unknown-composite-step-key`.

3. **Issue #2323's counts are stale and undercount by the
   `unknown_code` indirection.** The issue's cross-reference (at
   `64b12ea4e`) counted 26 emitted / 11 asserted / 15 uncovered and its
   15-code list matches today's 16-code set minus
   `unknown-composite-step-key`. Codes 12 and 13 never appear as
   literals inside a `Violation(...)` call — `_check_steps` assigns the
   code string to the `unknown_code` variable at lines 386–387 and
   emits it at 402 — so a Violation-literal scan misses both:
   `unknown-step-key` was wrongly dropped from the asserted set (it IS
   asserted by suite 5) and `unknown-composite-step-key` was wrongly
   dropped from the uncovered set. True counts: at `64b12ea4e` 28
   emitted / 12 asserted / 16 uncovered; today 29 / 13 / 16. Recorded
   on the issue
   (https://github.com/D4id4los/taskboard/issues/2323#issuecomment-8016007190,
   2026-12-24) per the AGENTS §7 standing authorization.

4. **The self-test's mechanics a fixture must respect.** `run_case`
   (lines 693–712) writes each fixture file into a
   `tempfile.TemporaryDirectory` under `/var/tmp` (line 690), creates
   `.github/workflows/` and `.github/actions/`, runs `lint_repo(root)`,
   and compares `Counter((path, code))` EXACTLY against the
   expectation (`got_counts != exp_counts`, lines 707–712) — any extra
   or missing `(path, code)` tuple fails the suite. The success line is
   a hand-maintained literal: `print("check-workflows self-test: ALL
   PASS (10 fixture suites)")` at line 1027 — **this chunk must bump it
   to 15** (and the drift trap itself is backlog #2340; fixing it here
   is out of scope per the issue's "no production-code change" shape).
   CI runs both commands in job `check`, step "Workflow & Composite-Action
   Lint": `.github/workflows/ci.yml:186-187` (self-test, then the repo
   lint), provisioned by the python3-yaml probe-install at ci.yml:168–176.

5. **Fixture-critical YAML facts — all probed with the system PyYAML
   (`python3 -I -c`, 2026-12-24)**: bare `on: push` + quoted `"on":
   workflow_dispatch` in one document parse to two DISTINCT keys
   (`True` and `'on'`) with no loader error — distinct under
   `_UniqueKeySafeLoader`'s `(type(k), k)` duplicate check (lines
   207–209), so `duplicate-on` (298–302) is reachable by a parseable
   file; `on: {schedule: [{remains: "*/5 * * * *"}]}` parses to a
   non-empty list whose entry is a dict with no `cron` key → the second
   `invalid-schedule` emission (344–353); `jobs: []` parses to a list
   (not `None`) → `invalid-jobs` (582–586) not `missing-jobs`; a
   top-level sequence parses to `list` → `root-not-mapping`
   (232–240); `uses: ""` parses to `''` → `invalid-job-uses`
   (605–608); `j: {}` parses to an empty dict → both `missing-runs-on`
   (620–623) and `missing-steps` (624–627); `steps: [- echo hi]` parses
   to a list whose item is a plain string → `step-not-mapping`
   (391–397).

6. **Every fixture below emits EXACTLY its expected tuples** — traced
   through the control flow by reading: early returns were checked
   (missing-jobs at 579–581 and invalid-jobs at 582–586 return before
   job iteration; `_load_yaml_mapping` returning `None` skips
   `_check_name_space_hash`, which sits behind the doc-None guard at
   565–567 / 637–640); the compose-based name walk was checked for
   every file shape (`_mapping_value_node` returns `None` on non-mapping
   nodes at 454–461, `_iter_step_name_nodes` guards
   `isinstance(..., SequenceNode)` at 464–470 — no fixture crashes or
   emits a stray `name-space-hash`); job-level `uses:` handling
   `continue`s at 619 so no `missing-runs-on`/`missing-steps` leaks
   into a uses-fixture; non-local `uses:` (`org/repo/…@v1`) returns
   from `_check_local_uses` at 251–252 so no `missing-local-uses`
   leaks into the `job-uses-and-steps` fixture. Stage 2's GREEN run is
   the authoritative emission proof (exact Counter equality); if a
   fixture's observed output differs from §3, that is a FINDING (this
   plan's emission model is wrong) — resolve it by reading the check
   and fixing the FIXTURE, never by editing the expectation to fit.

7. **Emitability audit (why no ruling is needed)**: each uncovered code
   fires on a syntactically valid file (premise 5 probes); no code
   requires invalid syntax; no code requires a file that cannot exist
   (e.g. `no-workflows` needs an empty workflow SET — a suite-level
   property, satisfied by suite 15's actions-only file set, and pinned
   positively: a valid composite action does not suppress the report).

8. **#2324 is a different chunk**: it would widen `_name_candidates` /
   `_scan_name_scalar` (473–525) to workflow top-level
   `name:`/`run-name:` and action `name:`/`description:` and add its
   own suites. This chunk touches neither function and adds only
   `run_case` suites 11–15 after suite 10 (953–1021) plus the count
   literal at 1027 — the shared line named in §1.

9. **Chunk class**: code change → the full three-stage protocol
   (`docs/agent_dispatch.org` §7: "Feature chunks (any code) always get
   the full protocol"; compression is reserved for tiny docs-only
   chunks). Stage-2 work is ~150–200 added lines in one file plus a
   one-line literal bump; the stage-3 review carries real
   verification value (the bite matrix and the no-massaged-expectations
   check below).

## 3. The five new fixture suites (the whole deliverable)

House pattern: several codes per suite, multi-file fixtures (suites
6/9/10 already do this). Expected self-test line after the chunk:
**`check-workflows self-test: ALL PASS (15 fixture suites)`**. Expected
repo lint line (unchanged tree): `workflow lint: clean (8 workflow(s),
3 composite action(s))`.

### Suite 11 — `11-jobs-structure` (codes: `missing-jobs`, `invalid-jobs`, `job-not-mapping`)

| File | Content | Emits |
|---|---|---|
| `.github/workflows/no-jobs.yml` | `name: NoJobs` / `on: push` (no `jobs:` key) | (`missing-jobs` ×1; early return 579–581) |
| `.github/workflows/empty-jobs.yml` | `name: EmptyJobs` / `on: push` / `jobs: []` | (`invalid-jobs` ×1; early return 582–586) |
| `.github/workflows/job-not-mapping.yml` | `name: JobNotMapping` / `on: push` / `jobs:` + `  j: just a string` | (`job-not-mapping` ×1) |

### Suite 12 — `12-job-uses-vs-steps` (codes: `invalid-job-uses`, `job-uses-and-steps`, `missing-runs-on`, `missing-steps`)

| File | Content | Emits |
|---|---|---|
| `.github/workflows/empty-uses.yml` | `on: push`; job `j:` with `uses: ""` only | (`invalid-job-uses` ×1; the `continue` at 619 suppresses missing-runs-on/steps) |
| `.github/workflows/uses-with-runs-on.yml` | job `j:` with `uses: org/repo/.github/workflows/reusable.yml@v1` AND `runs-on: ubuntu-latest` | (`job-uses-and-steps` ×1 — one violation even though both `runs-on` and `steps` would offend; non-local uses skips `_check_local_uses`) |
| `.github/workflows/idle-job.yml` | `on: push`; `jobs:` + `  j: {}` | (`missing-runs-on` + `missing-steps`, ×1 each — the house two-codes-one-file pattern of suite 4) |

### Suite 13 — `13-steps-shape` (codes: `invalid-steps`, `step-not-mapping`, `unknown-composite-step-key`)

| File | Content | Emits |
|---|---|---|
| `.github/workflows/empty-steps.yml` | job with `runs-on: ubuntu-latest` + `steps: []` | (`invalid-steps` ×1) |
| `.github/workflows/step-not-mapping.yml` | job with `steps:` containing one plain scalar item `- echo hi` | (`step-not-mapping` ×1) |
| `.github/actions/unknown-composite-key/action.yml` | composite action; step carries `run: echo hi` / `shell: bash` / `bogus: 1` | (`unknown-composite-step-key` ×1 — proves the composite branch, not `unknown-step-key`) |

### Suite 14 — `14-trigger-and-root-shapes` (codes: `duplicate-on`, `invalid-schedule`, `root-not-mapping`)

| File | Content | Emits |
|---|---|---|
| `.github/workflows/duplicate-on.yml` | bare `on: push` AND quoted `"on": workflow_dispatch`; valid jobs | (`duplicate-on` ×1; `_check_on_trigger` returns 302 before reading either trigger) |
| `.github/workflows/bad-schedule.yml` | `on:` mapping with `schedule:` → list entry `- remains: "*/5 * * * *"` (no `cron`); valid jobs | (`invalid-schedule` ×1) |
| `.github/workflows/root-list.yml` | top-level YAML sequence (`- just` / `- a list`) | (`root-not-mapping` ×1; doc-None guard skips the name walk) |

### Suite 15 — `15-action-structure-and-no-workflows` (codes: `invalid-action-runs`, `unknown-action-top-level-key`, `no-workflows`)

| File | Content | Emits |
|---|---|---|
| `.github/actions/missing-runs/action.yml` | `name:` + `description:` only, no `runs:` | (`invalid-action-runs` ×1) |
| `.github/actions/unknown-top-key/action.yml` | valid composite runs, plus top-level `bogus: true` | (`unknown-action-top-level-key` ×1) |
| *(no workflow files in this suite's file set)* | the synthetic repo's `.github/workflows/` is created empty by `run_case` (line 700) | (`no-workflows` ×1, path `.github/workflows`, lines 678–681) |

Exact `expected_codes` lists (stage 2 types these verbatim; the
docstring's "Checks enforced" list and every other rule stay
byte-untouched):

- Suite 11:
  `[(".github/workflows/no-jobs.yml", "missing-jobs"),
  (".github/workflows/empty-jobs.yml", "invalid-jobs"),
  (".github/workflows/job-not-mapping.yml", "job-not-mapping")]`
- Suite 12:
  `[(".github/workflows/empty-uses.yml", "invalid-job-uses"),
  (".github/workflows/uses-with-runs-on.yml", "job-uses-and-steps"),
  (".github/workflows/idle-job.yml", "missing-runs-on"),
  (".github/workflows/idle-job.yml", "missing-steps")]`
- Suite 13:
  `[(".github/workflows/empty-steps.yml", "invalid-steps"),
  (".github/workflows/step-not-mapping.yml", "step-not-mapping"),
  (".github/actions/unknown-composite-key/action.yml",
  "unknown-composite-step-key")]`
- Suite 14:
  `[(".github/workflows/duplicate-on.yml", "duplicate-on"),
  (".github/workflows/bad-schedule.yml", "invalid-schedule"),
  (".github/workflows/root-list.yml", "root-not-mapping")]`
- Suite 15:
  `[(".github/actions/missing-runs/action.yml", "invalid-action-runs"),
  (".github/actions/unknown-top-key/action.yml",
  "unknown-action-top-level-key"), (".github/workflows",
  "no-workflows")]`

Style: match the existing suites' comment-and-heredoc shape (suite
10's comment cites its issue; each new suite's comment cites #2323 and
names its codes).

## 4. The whole allowed diff

1. `scripts/check-workflows.py`, `_self_test` only: five `run_case`
   suites per §3 (inserted after suite 10, lines 953–1021) + the count
   literal at line 1027 → `ALL PASS (15 fixture suites)`. Nothing else
   in the file changes: no rule, no loader, no emission site, no
   docstring line (no new check is introduced).
2. This plan file (already landed by stage 1).

**Non-goals**: no ci.yml change (the step already runs both commands);
no computed suite count (backlog #2340); no #2324 widening; no new
violation code; no fix for any check a fixture cannot reach (none
found — §2 premise 7); no Rust byte anywhere.

## 5. Proof protocol (each new fixture must be shown to bite)

The suites pin EXISTING checks, so the #2280 RED-first order does not
apply — the new suites pass from birth. The proof obligation is the
inverse, and the exact-Counter harness makes it cheap and complete:

1. **Liveness (all 16 codes at once)**: the GREEN run
   (`python3 -B scripts/check-workflows.py --self-test` → `ALL PASS
   (15 fixture suites)`) with exact Counter equality proves every
   expected `(path, code)` tuple is really emitted by its fixture — a
   vacuous fixture (emitting nothing, or something else) would fail the
   suite. Stage 2 quotes the run in the commit body.
2. **Bite matrix (one disable per suite, 5 cycles)**: after COMMITTING
   the suites (so restoration is `git checkout --
   scripts/check-workflows.py`, never a hand-reverted edit), stage 2
   performs five cycles. Each cycle renames ONE code-string literal at
   its emission site to a value no suite expects (single-line edit, no
   structural risk), runs the self-test, captures the FAIL line naming
   THAT suite, restores with `git checkout --`, and confirms the next
   cycle starts from the committed state:
   - suite 11: line 580 `"missing-jobs"` → `"missing-jobs-x"` → FAIL
     names `11-jobs-structure`;
   - suite 12: line 615 `"job-uses-and-steps"` →
     `"job-uses-and-steps-x"` → FAIL names `12-job-uses-vs-steps`;
   - suite 13: line 394 `"step-not-mapping"` → `"step-not-mapping-x"`
     → FAIL names `13-steps-shape`;
   - suite 14: line 301 `"duplicate-on"` → `"duplicate-on-x"` → FAIL
     names `14-trigger-and-root-shapes`;
   - suite 15: line 680 `"no-workflows"` → `"no-workflows-x"` → FAIL
     names `15-action-structure-and-no-workflows`.
   Each failing run's output shows the renamed code under "got" — the
   cycle doubles as a per-suite emission proof. Together with exact
   Counter equality this is complete: any future regression that
   silences ANY of the 16 codes changes some suite's counter and
   reddens the self-test.
3. **No weakening, nothing left behind**: no existing suite or
   expectation is touched; the bite edits are never committed (final
   `git status` clean, final diff == §4, final self-test ALL PASS).
   Alternative spelling if a neutralization ever proves awkward (it
   should not — the five above are concrete): drop that code's tuple
   from the expectation instead and capture the mirrored FAIL; never
   weaken an assertion to make it pass.

## 6. Gates

Stage 2 runs, and stage 3 re-runs after the rebase:

- `python3 -B scripts/check-workflows.py --self-test` →
  `check-workflows self-test: ALL PASS (15 fixture suites)`;
- `python3 -B scripts/check-workflows.py` →
  `workflow lint: clean (8 workflow(s), 3 composite action(s))`;
- pre-commit hooks on every commit, never `--no-verify`. The hook's
  clippy step **skips by design**: the staged diff carries no
  Rust-relevant path (`.py` fails the `\.rs$|Cargo\.(toml|lock)$|`
  grep, `scripts/commit-clippy-mode.sh:72-75`) and this lane's scheme-D
  target dir has never built, so the #2211 skip verdict applies
  (`scripts/commit-clippy-mode.sh:29-39` and `:119-125`);
- `scripts/memory-gate.sh --preflight cargo fmt --all -- --check`
  (compiles nothing; uniform gate spelling, mirrors #2280 §7);
- ShellCheck: **n/a** (no `.sh`/`.githooks` byte); `cargo deny
  check`: **n/a** (no `Cargo.toml`/`Cargo.lock` byte);
- **the workspace suite is NOT run locally and no coverage trio runs**
  — this chunk has no Rust byte, so CI's Test Execution and Code
  Coverage jobs are the oracle. Rule relied on: `docs/agent_dispatch.org`
  §2 (the coverage trio never runs inside a subagent; CI's Code
  Coverage check is authoritative on the PR) plus the house precedent
  wording — `.artifacts/plans/2026-12-23-plan-regen-helper-citation-plan.md`
  §"Gates (a compressed chunk)": "The workspace suite is not run
  locally (no Rust byte); CI's Test Execution job is the oracle", and
  the #2280 plan §7 (same lane, also Python-only);
- **no `cargo mutants`** — mutations only in dedicated mutation work
  (operator ruling 2026-12-16, AGENTS §10; also pointless on a
  fixture-only diff).

## 7. Merge class & completion bookkeeping

On green: stage 3 opens the PR; the dispatcher watches checks,
verifies `mergeStateStatus CLEAN`, tears the worktree down, and closes
#2323 at merge (`Closes #2323` in the PR body — this chunk's own issue
only). #2340 (computed suite count) and #2324 (space-hash widening)
stay open — deliberately not dispatched here (§1). Nothing else moves:
no ADR, no docs/architecture.org or README amendment (the lint is
documented only in its module docstring and the ci.yml step comment,
neither of which changes).

## 8. Stage prompts

### Prompt 2 (implementation) — paste-ready

```text
You are the stage-2 IMPLEMENTATION agent for the single chunk of the
workflow-lint self-test coverage dispatch (issue #2323), worktree
/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-ci-workflow-lint-self-test-uncovered-codes-2026-12-24
(branch ci/workflow-lint-self-test-uncovered-codes-2026-12-24). Your
shell's cwd resets after EVERY command: start each command with
cd <that worktree> && . Never read or measure in
/home/viktoria/src/taskboard (stale checkout, stale scripts). Read
first: .artifacts/templates/stage-digests/implementer.md, AGENTS.md,
docs/agent_dispatch.org (§2 long-command discipline, §6 worktree
hygiene, §7 chunk sizing), then the plan
.artifacts/plans/2026-12-24-workflow-lint-self-test-uncovered-codes-plan.md
— its premises (§2), suites (§3), allowed diff (§4), proof protocol
(§5) and gates (§6) are normative.

Long-command discipline (verbatim, binding): a subagent is killed after
~600s without observable activity. The coverage trio NEVER runs inside
a subagent (CI's Code Coverage job is the oracle). Any command expected
over ~5 minutes runs backgrounded with short interleaved polls, and all
landed work is committed BEFORE any wait. When
scripts/run-quality-gates.sh's flock is contended and no other useful
work remains, never block: commit, report "gate deferred: lock held by
<holder>", end the stage. Every cargo invocation routes through
scripts/memory-gate.sh (this chunk needs only the §6 preflight spelling).
Never --no-verify. Never cargo mutants. No tokio sleeps anywhere (no
Rust changes at all here).

Work in this order:
1. git rev-parse --abbrev-ref HEAD && git status --short (expect the
   branch and a clean tree carrying the stage-1 plan commit).
2. Add the five run_case suites to _self_test EXACTLY per plan §3
   (file paths, content, expected_codes lists — expectations come from
   the plan; do NOT adjust any expectation to fit observed output. If a
   fixture's observed output differs from the plan, STOP on that
   fixture: it is a finding about the plan's emission model or the
   check — resolve it by reading the check and fixing the FIXTURE, and
   report the finding), each with a one-line comment citing #2323.
   Bump the count literal at the _self_test tail to
   "ALL PASS (15 fixture suites)". Touch NOTHING else in the file
   (plan §4 is the whole allowed diff).
3. GREEN: run python3 -B scripts/check-workflows.py --self-test
   (expect exactly "check-workflows self-test: ALL PASS (15 fixture
   suites)") and python3 -B scripts/check-workflows.py (expect
   "workflow lint: clean (8 workflow(s), 3 composite action(s))").
   Quote both runs — they are the liveness evidence (exact Counter
   equality proves every expected tuple is emitted).
4. Gates per plan §6: memory-gate --preflight cargo fmt --all --
   --check. The commit stages no Rust-relevant path, so the pre-commit
   hook's clippy step skips per #2211 — never bypass it.
5. Commit as ONE standalone commit (rebase-merge hygiene):
   test(ci): the workflow lint's self-test asserts every violation code (#2323)
   with a body quoting the GREEN runs.
6. BITE MATRIX (after the commit, per plan §5 item 2): five cycles;
   each renames one emission-site literal (580 missing-jobs,
   615 job-uses-and-steps, 394 step-not-mapping, 301 duplicate-on,
   680 no-workflows — each to <code>-x), runs the self-test, captures
   the FAIL line naming that one suite, restores with
   git checkout -- scripts/check-workflows.py (safe: everything
   precious is committed). Verify after the last cycle: git status
   clean, git diff origin/main..HEAD == plan §4, self-test ALL PASS
   again.
7. No push, no PR — shipping is stage 3's job. Backlog duty: any
   out-of-scope finding becomes a backlog: issue or a comment on an
   existing one (search first with gh issue list --search), report the
   numbers. Known and already filed: #2340 (computed suite count) —
   do not re-file it.

Report: GREEN outputs, the five bite FAIL lines, gate results, the
exact diff shape vs plan §4, any deviation or emission-model finding
with its reason. Your last message before stopping IS the evidence
handoff for stage 3.
```

### Prompt 3 (review + ship) — paste-ready

```text
You are the stage-3 REVIEW agent for the single chunk of the
workflow-lint self-test coverage dispatch (issue #2323), worktree
/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-ci-workflow-lint-self-test-uncovered-codes-2026-12-24
(branch ci/workflow-lint-self-test-uncovered-codes-2026-12-24). Your
shell's cwd resets after EVERY command: start each command with
cd <that worktree> && . Never read or measure in
/home/viktoria/src/taskboard. Read first:
.artifacts/templates/stage-digests/reviewer.md, AGENTS.md,
docs/agent_dispatch.org, the plan
.artifacts/plans/2026-12-24-workflow-lint-self-test-uncovered-codes-plan.md
(§2 premises, §3 suites, §4 allowed diff, §5 proof protocol, §6 gates),
and stage 2's evidence handoff (quoted in the dispatcher's message to
you) — do not re-run what it proves unless you doubt a specific result;
then name the doubt and re-run that one thing.

Long-command discipline (verbatim, binding): the coverage trio never
runs inside a subagent; any command expected over ~5 minutes runs
backgrounded with landed work committed first; never block on a
contended flock — report "gate deferred" and end the stage; every
cargo invocation routes through scripts/memory-gate.sh (only the §6
preflight spelling applies here); never --no-verify; never cargo
mutants. Your scope ENDS at PR-open: you do NOT watch CI, do NOT tear
the worktree down, do NOT touch main — the dispatcher owns
checks-watch, mergeStateStatus CLEAN, teardown, and the #2323 closure.

Work in this order:
1. git fetch origin --prune, then rebase the branch onto origin/main
   (AGENTS §8 rebase dance; drop already-merged duplicates, resolve
   only real conflicts; the sequencer replays skip the pre-commit hook
   — re-run the hook-equivalent pair at the rewritten tip:
   scripts/memory-gate.sh --preflight cargo fmt --all -- --check and
   the plan §6 Python gates). If history rewrote, push
   --force-with-lease.
2. Review the full branch diff (git diff origin/main...HEAD after the
   rebase) against the plan: the diff is EXACTLY plan §4 (five suites
   + the count literal in _self_test, plus the plan file); no
   expectation was massaged to fit observed output (expectations equal
   plan §3's lists verbatim); no rule, loader, emission site, or
   docstring line changed; no text assertion beyond the harness's
   existing (path, code) Counter comparison; no Rust byte anywhere.
3. Chunk-specific traps (from plan §2): a suite that asserts a code
   under the WRONG branch of a dual emitter — missing-steps has two
   sites (624-627 workflow, 656-659 composite); suite 13's composite
   fixture must fail on unknown-composite-step-key, never
   unknown-step-key (the unknown_code indirection at 386-387 is what
   hid both codes from issue #2323's cross-reference); suite 15 must
   contain NO workflow file (no-workflows is a whole-suite property,
   678-681); suite 12's uses fixture must keep the non-local
   org/repo/...@v1 spelling (a local ./ path would add
   missing-local-uses and break exact-Counter equality); suite 14's
   duplicate-on fixture needs BOTH the bare on: and the quoted "on":
   keys in one document.
4. Verify the bite evidence: stage 2's five FAIL lines each name a
   DIFFERENT suite (11-15) and show the renamed code under got; the
   committed tree contains no -x literal (git grep -- '-x"' or read
   the diff). Spot-verify one bite yourself if any doubt.
5. Re-run the §6 gates; any failure is a finding — fix on the branch
   (amend the single commit; no duplicate-subject fixups), re-quote
   evidence.
6. Ship: push the branch, open the PR to main with gh. PR body:
   summary, the GREEN evidence block (stage 2's, verified), the bite
   matrix, "Closes #2323" (this chunk's own issue ONLY — name #2340
   and #2324 as related, untouched by this PR), and a pointer to the
   plan path.
7. Report: verdict, findings (functional + code-quality mandate
   below), what you fixed, PR URL, pushed sha. Do not wait for checks;
   do not remove the worktree.

Code-quality mandate (applies to you): beyond functional review,
evaluate (a) code quality: naming, comment discipline (comments state
constraints, not narration), idiomatic use of the existing _self_test
idiom (run_case fixtures, exact Counter expectations), no dead code or
speculative generality, test quality per AGENTS §5 (structural facts,
not text assertions — the harness asserts (path, code) counters only);
(b) the Single Responsibility Principle: a fixture suite pins one
coherent slice of the lint's contract (§3's groupings) — a suite that
sneaks in a rule change or a new emission is an SRP violation of plan
§4's allowed diff; (c) a single level of abstraction: fixtures are
data, expectations are data, the harness is logic — never mix. Findings
are fixed on the branch like any other finding.
```

## 9. Deliberately not dispatched here

- The computed self-test suite count — backlog #2340 (filed from this
  planning stage, 2026-12-24).
- The space-hash widening to workflow top-level `name:`/`run-name:`
  and action `name:`/`description:` — backlog #2324 (lands after this
  chunk; §1).
- Any change to the lint's rules, loader, or emission sites — none
  needed; every uncovered code proved emitable (§2 premise 7).
