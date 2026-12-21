# [Plan] The mutants-gate post-in-place-shard audits — tree-dirt + proptest-regressions (#2126)

- **Date**: 2026-12-21
- **Kind**: stage-1 chunk plan (three-stage protocol), single chunk.
  No code in this commit.
- **Origin**: `D4id4los/taskboard` issue **#2126** (labels
  `backlog, testing, dx, effort:low, p3, scope:existing` — correct, do
  not change); the operator's 2026-12-15 comment on #1942 (all three
  in-place failure shapes observed live); the documentation half of
  #1942 landed in PR **#2141** (merged 2026-12-21T11:51:46Z, base
  `9fd15b466` = this worktree's HEAD): recovery notes now live in
  `docs/testing_strategy.org` §13 (lines 780–797) and
  `scripts/mutants-gate.sh` usage text (lines 30–32, 43–44). This
  chunk owns the **automated audits only**.
- **Status**: READY — no ruling needed; the only external dependency
  is the in-flight `dx/scripts-batch-2026-12-21` batch (see §8): stage
  2 starts only after that batch's PR has landed on `main`.

## 1. Classification (binding)

| | |
|---|---|
| Chunk | **1** (the only one): `feat(scripts): the mutants gate audits the tree after an in-place shard (#2126)` |
| Branch / worktree | `dx/mutants-gate-audits-2026-12-21` at `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-mutants-gate-audits-2026-12-21` (exists, base `9fd15b466`) |
| Files | `scripts/mutants-gate.sh` (edit), `tests/scripts/mutants-gate-test.sh` (**new**), `.github/workflows/ci.yml` (one step), `AGENTS.md` (one sentence, §10), `docs/testing_strategy.org` §13 (two phrase flips + one clause) |
| Non-goals | no `scripts/mutants-gate.sh` behaviour beyond the audits; no restore/automation of tree recovery; no change to the `/tmp` scratch audit; no `scripts/run-quality-gates.sh` or `scripts/memory-gate.sh` edits; no `scripts/mutation-accepted.txt` edit; no live `cargo mutants` run anywhere in stages 2–3 |
| Merge class | scripts + fixture + CI step + docs only — no Rust, no goldens; merge on green |
| Proposed PR title | `feat(scripts): the mutants gate audits the tree after an in-place shard (#2126)` |
| UX journey plan | n/a — no user-visible surface (dev tooling only; AGENTS §7 exemption for engine/storage-adjacent internals extends to dev-tooling audits) |

## 2. Measured facts (all verified on THIS tree, base `9fd15b466`, 2026-12-21)

1. **The gate's post-run block exists and preserves status.**
   `scripts/mutants-gate.sh:59-60` runs
   `"$gate_dir/memory-gate.sh" --preflight -- cargo mutants "$@" ||
   status=$?`; `:62-70` is the existing report-only `/tmp` scratch
   audit (WARNING to stderr, exit untouched); `:72` is
   `exit "$status"`. The audits slot between `:70` and `:72`.
2. **The gate survives the inner run's death.** `memory-gate.sh`
   `--preflight` runs as a CHILD process of the gate and
   `exec "$@"`-es into cargo mutants inside that child
   (`scripts/memory-gate.sh:173-191`, `:190`), so when cargo mutants
   terminates — any exit code, including a signal kill of the mutant
   run itself — the gate bash continues at `|| status=$?` and reaches
   the audit block. A timeout-killed shard therefore *is* auditable
   **when `timeout` wraps the inner run or cargo-mutants' own caps kill
   it**; a `timeout` wrapped around the GATE process signals the
   exec-chain and no gate bash survives (R2, filed as #2144).
3. **Firing condition.** `--in-place` is a boolean flag in
   cargo-mutants 27.1.0 (`cargo mutants --help`: "Test mutations in
   the source tree, rather than in a copy"; version verified via
   `cargo mutants --version` through the memory gate this session) —
   an exact-token scan of the wrapped argv is the whole detection.
4. **"The tree" = the gate's cwd.** Neither `mutants-gate.sh` nor the
   preflight path of `memory-gate.sh` changes directory, so
   cargo-mutants' in-place tree is the caller's cwd; the audit
   resolves `git rev-parse --show-toplevel` ONCE pre-run and reuses
   that path post-run.
5. **`git diff --quiet` alone is the WRONG oracle** (the dispatch's
   open question, settled by measurement): `proptest-regressions/`
   directories are TRACKED in five crates (`git ls-files`:
   `taskboard-domain`, `taskboard-state`, `taskboard-storage-sqlite`,
   `taskboard-sync-files`, `taskboard-ui-slint`) and `.gitignore`
   (whole file read) has **no** proptest-regressions entry. So a NEW
   regression file in an existing tracked dir is untracked (`??`) and
   invisible to `git diff --quiet`; an APPENDED case to an existing
   tracked regression file is a ` M` entry that diff sees. The oracle
   must be `git status --porcelain=v1 --untracked-files=all`, which
   sees both, excludes ignored files (`mutants.out/` is ignored —
   `.gitignore` mutation section — so sweep output never trips the
   audit), and survives any future gitignore drift of the dir (the
   fixture would fail loudly if someone ignores the dir — a wanted
   tripwire).
6. **CI exposure: none.** `.github/workflows/mutation-testing.yml`
   runs `cargo mutants … --in-place --timeout-multiplier 2.0
   --test-tool nextest --test-workspace=false` directly
   (`:479-481`); `mutants-gate.sh` appears there only in a provenance
   comment (`:173-174`). A dirty tree on a killed CI shard dies with
   the ephemeral runner. The audits are local-only; the only CI change
   in this chunk is wiring the new fixture (see 7).
7. **Fixture wiring precedent.** The ci `check` job ("Code Quality &
   Linting", `ci.yml:21-22`) carries the script fixtures at
   `:153-191` under the #1675 rule ("every tests/scripts/*-test.sh
   must run here"); `shellcheck` covers `scripts/*.sh` and
   `.githooks/*` only (`ci.yml:127`, `.githooks/pre-commit:51`) —
   fixtures are executed but not linted (gap filed as #2145). Five
   fixtures exist today; `tests/scripts/mutants-gate-test.sh` does
   **not** exist. Hermeticity levers, measured:
   `MEMORY_GATE_MIN_AVAIL_MIB` overrides the preflight floor
   (`scripts/memory-gate.sh:115`; default 8192 would refuse on a
   small CI runner), an explicit `CARGO_TARGET_DIR` is honored
   untouched (`:149-151`), and an explicit non-`/tmp` `TMPDIR` is
   honored untouched (`:128-142`).
8. **Doc anchors.** `docs/testing_strategy.org:793-794` says
   "restore-and-warn (automated audits proposed: #2126)" and
   `:796-797` "(automated audit: #2126)" — both flip to "automated"
   wording. `AGENTS.md:541-542` is the `/tmp`-audit sentence in §10's
   mutants paragraph (`:536-548`) — the one-sentence addition anchors
   immediately after it. The mutants-gate usage heredoc already has
   the #1942 in-place line at `:43-44` — the audit line appends below
   it (same pattern).
9. **Accept-list inventory (measured).**
   `scripts/mutation-accepted.txt` is 290 lines;
   `grep -n 'scripts/' scripts/mutation-accepted.txt` → **exactly one
   hit, line 7 — a header comment naming
   `scripts/mutation-accepted-check.sh`; 0 pinned survivor rows**
   under `scripts/`. `scripts/mutants-gate.sh` is not a mutation
   target, so this chunk cannot shift any pinned row; the accept list
   is never edited by agents.

## 3. Binding design decisions

- **D1 — Firing condition.** The audits run only when the wrapped
  argv contains the exact token `--in-place`; otherwise they are
  no-ops (a copy-mode run never writes the source tree — fixture case
  6 pins this). The audit block runs after ANY exit status of the
  wrapped run (fact 2) — success, survivors, and the killed/nonzero
  shapes alike. A gate killed from outside is not auditable (R2,
  #2144); the landed human recovery note covers that residual.
- **D2 — The tree.** Resolve `git rev-parse --show-toplevel` in the
  gate's cwd pre-run; reuse the resolved path post-run (fact 4). If
  the cwd is not a git worktree, print one
  `mutants-gate: in-place tree audit skipped (not a git worktree)`
  warning and skip both audits; never fail the run for audit
  machinery.
- **D3 — Oracle.** `git status --porcelain=v1 --untracked-files=all`
  post-run vs the same command's output captured pre-run (fact 5).
  An entry byte-equal to a pre-run entry is the agent's own WIP —
  never flagged, never touched. Every other entry is new dirt from
  the run's window and is classified by path
  (`${entry:3}` containing `proptest-regressions/`):
  `AUDIT-REGRESSION`, else `AUDIT-DIRT`. Recorded simplification: a
  rename entry (`R  old -> new`) classifies as DIRT on the whole
  entry string — cargo-mutants never renames files.
- **D4 — Report-only; no auto-restore (recommendation, binding).**
  The issue states report-only twice; the sibling `/tmp` audit
  (`mutants-gate.sh:62-70`) sets the house precedent — attribution
  uncertainty means report. Auto-restore is REJECTED on the work-loss
  risk: the in-place constraint forbids concurrent *cargo* commands,
  not editor saves; a file the agent saves mid-shard into a path that
  was clean pre-run is byte-identical, to this audit, to a
  left-behind mutant, and an automatic `git restore` would destroy
  real work (the same class the doctor's #415 tree-safety rules
  guard). Instead the audit prints exact recovery instructions per
  finding (see D6), and a closing line: fix or restore before the
  next cargo command in this worktree (the #1942 phantom-compile
  hazard).
- **D5 — Exit posture (recommendation, binding).** The audits never
  change the gate's exit: `exit "$status"` stays the wrapped run's
  own status. Reasons: (a) the mutants result is orthogonal to
  leftover tree state the agent must judge — failing a GREEN sweep
  because of a leftover artifact inverts the report-only contract;
  (b) consistency with the `/tmp` audit's non-fatal WARNING posture;
  (c) CI is unaffected (fact 6), so there is no lane that needs a
  machine-readable red. The warnings go to stderr, matching the
  existing audit's style.
- **D6 — Output contract (the fixture's grep anchors; typed outcomes,
  same pattern as the doctor's KEEP/REMOVE rows).** All to stderr,
  after the existing `/tmp` block, before `exit "$status"`:
  - `mutants-gate: AUDIT-DIRT <porcelain entry>` lines under a
    WARNING header naming the killed-shard shape (#1942), followed by
    the restore instructions (tracked → `git restore <file>`,
    untracked → delete, after confirming they are not the agent's own
    edits);
  - `mutants-gate: AUDIT-REGRESSION <entry>` lines under a WARNING
    header naming the mutant-discovered-seeds law, followed by the
    recovery (verify the case passes on the clean tree, delete the
    file — regression files gain only genuinely discovered cases);
  - `mutants-gate: in-place post-run tree audit: clean` on no
    findings (positive evidence in the log);
  - the D2 skip line when there is no worktree.
  Audit-machinery errors degrade to a WARNING, never to a nonzero
  exit. The fixture pins the markers and exit codes only, never the
  prose (markers are the contract; wording stays editable).
- **D7 — One commit for code.** The fixture rides the SAME commit as
  the audit behaviour it witnesses (the golden-rides-behaviour rule
  by analogy; a standalone RED fixture commit would fail the new CI
  step as a standalone landing, violating rebase-merge commit
  hygiene). TDD order is preserved inside the work session: write the
  fixture, watch it fail on the un-edited gate, apply the gate edit,
  watch it pass, commit once.
- **D8 — No live mutants run anywhere in stages 2–3** (operator
  ruling 2026-12-16, AGENTS §10). Everything the audits do is
  git-state inspection, fully exercised by the fake-`cargo` fixture;
  nothing in this chunk requires a dedicated mutation chunk. The
  claims that rest on cargo-mutants' restoration behaviour (that a
  killed shard leaves exactly one mutated file, that caught-mutant
  proptest failures write the regression file into the tree) are the
  operator's live 2026-12-15 observations (#1942 comment) — recorded
  evidence, not re-verified by a run.

## 4. The exact edits (chunk spec)

### 4a. `scripts/mutants-gate.sh`

After the `/tmp` audit block (`:62-70`), before `exit "$status"`
(`:72`):

1. Scan `"$@"` for the exact token `--in-place` → `in_place` flag.
2. When set: pre-run-resolve the toplevel (D2) — note this runs AFTER
   the wrapped run here, but the SNAPSHOT must be pre-run: hoist the
   resolution + `git status --porcelain=v1 --untracked-files=all`
   snapshot to BEFORE the `memory-gate.sh --preflight` invocation
   (`:60`), gated on `in_place`, into a `mktemp` file (the gate's
   TMPDIR already lands off-tmpfs once the gate's own redirection is
   active — but the snapshot happens before that: create it with
   `mktemp` respecting the caller's TMPDIR; a fixture sets TMPDIR to
   scratch). A `trap` on EXIT removes the temp files.
3. Post-run: same porcelain command to a second temp file; classify
   per D3/D6; print the blocks; never fail (D4/D5).
4. Usage heredoc (`:35-46`): append below the #1942 line
   (`:43-44`): `post-run for --in-place: the gate also audits the
   tree — a mutant left in the tree and proptest-regressions files
   written under caught mutants are reported (report-only; exit
   status preserved) (#2126)`.
5. Header comment: one short paragraph mirroring the `/tmp` audit's.

### 4b. `tests/scripts/mutants-gate-test.sh` (new)

Modeled on `tests/scripts/worktree-doctor-test.sh` (throwaway mktemp
repo, env-driven outcomes, one PASS line per case, `set -euo
pipefail`) and `tests/scripts/run-quality-gates-test.sh` (`bash -n`
first, `ok N - …` lines). Mechanics (binding):

- Fixture repo: commit `src/lib.rs` (base content),
  `src/other.rs`, and `crates/demo/proptest-regressions/existing.txt`
  (tracked, non-empty).
- Fake `cargo` at `$scratch/bin/cargo` (prepended to PATH): accepts
  `mutants` as `$2` (no-op otherwise), then performs its
  env-programmed action — `MUTANTS_FAKE_DIRTY` (append the
  `/* ~ changed by cargo-mutants ~ */` marker line to each listed
  tracked file), `MUTANTS_FAKE_REGRESSION` (write this new file),
  `MUTANTS_FAKE_APPEND` (append a seed line to this tracked file),
  `MUTANTS_FAKE_EXIT` (its exit status; default 0).
- Gate invocation env (hermeticity, fact 7):
  `MEMORY_GATE_MIN_AVAIL_MIB=0`, `MEMORY_GATE_TIMEOUT=5`,
  `MEMORY_GATE_POLL=1`, `CARGO_TARGET_DIR="$scratch/target"`,
  `TMPDIR="$scratch/tmp"` (explicit, honored untouched),
  `PATH="$scratch/bin:$PATH"`, cwd = the fixture repo.
- Assertions: exit-status equality + `grep -F` for the D6 markers
  (and `! grep -qF` for their absence); prose never asserted.

Case catalogue (names are binding; the dispatch's (a)–(d) matrix
plus two beyond it):

| # | Case (name suffix) | Setup | Expects | RED on un-edited gate? |
|---|---|---|---|---|
| 1 | `dirtied_tracked_file_flagged_and_status_preserved` | fake appends the mutants marker to `src/lib.rs`, exits 137 (the killed-shard shape) | `AUDIT-DIRT` line naming `src/lib.rs`; gate exit = 137 | YES |
| 2 | `new_untracked_regression_file_flagged` | fake writes `crates/demo/proptest-regressions/new_seed.txt`, exit 0 | `AUDIT-REGRESSION` naming the file; exit 0 | YES |
| 3 | `appended_tracked_regression_flagged` | fake appends to the existing tracked regression file, exit 0 | `AUDIT-REGRESSION` naming it; exit 0 | YES |
| 4 | `preexisting_dirt_not_flagged` | `src/lib.rs` modified BEFORE the gate runs; fake dirties `src/other.rs`, exit 0 | `AUDIT-DIRT` names `src/other.rs`; no audit line names `src/lib.rs` | YES |
| 5 | `clean_run_reports_clean` | fake no-op, exit 0 | the `… tree audit: clean` line; no DIRT/REGRESSION markers | YES |
| 6 | `copy_mode_no_tree_audit` | same fake as case 1, gate argv WITHOUT `--in-place` | no tree-audit markers at all (audits gated on the flag); exit preserved | pin — vacuously green on RED, binds D1 against over-matching |
| 7 | `non_git_cwd_skips_audit` | gate run in a plain dir under `$scratch` (fake still dirties cwd) | the skip line; no findings; exit preserved | YES (the skip line is new) |

Final line: `mutants-gate fixture: 7/7 ok` (mirrors the doctor's
`6/6 ok` style; case 6 reported as a pin, not a RED).

### 4c. `.github/workflows/ci.yml`

One step in the `check` job after the last fixture step present at
implementation time (today `Quality-Gates Wrapper Drift Test` at
`:186-191`; after the dx batch lands, their `Mutation Accept-Carry
Fixture Test` — §8). Comment in the house style, naming #2126 and the
#1675 rule; run line: `bash tests/scripts/mutants-gate-test.sh`.

### 4d. Docs

- `AGENTS.md` §10 mutants paragraph: ONE sentence appended right
  after the `/tmp`-audit sentence (`:541-542`), e.g.: "After an
  `--in-place` run it also audits the worktree — a mutant left in the
  tree by a killed shard and `proptest-regressions/` files written
  under caught mutants are reported with their recovery (report-only;
  the exit status is preserved) (#2126)." (#2142 cap respected: one
  sentence, no restructure.)
- `docs/testing_strategy.org` §13 in-place-constraints bullet:
  flip `:793-794` "(automated audits proposed: #2126)" →
  "(automated: `scripts/mutants-gate.sh` reports it post-run,
  report-only, #2126)" and `:796-797` "(automated audit: #2126)" →
  "(automated the same way, #2126)"; extend the shard-spellings
  bullet's killed-shard clause (`:804-809`) with half a sentence
  noting the gate audits the tree post-run and that a gate killed by
  an external `timeout` bypasses the audits (#2144).

## 5. TDD order, RED recipe, measurement protocol

1. Stage 2 writes `tests/scripts/mutants-gate-test.sh` FIRST and runs
   it against the un-edited gate: cases 1–5 and 7 must FAIL (no
   audit markers exist), case 6 passes vacuously. The RED output
   (the per-case FAIL lines) is pasted verbatim into the stage-2
   report.
2. Apply §4a; re-run: `mutants-gate fixture: 7/7 ok`.
3. `bash -n scripts/mutants-gate.sh && bash -n
   tests/scripts/mutants-gate-test.sh`;
   `shellcheck -x scripts/mutants-gate.sh` (hook-gated; fixtures are
   not CI-linted, #2145, but the new fixture is still written
   shellcheck-clean).
4. Wire the ci.yml step (§4c) and the docs (§4d).
5. Fast gate per the long-command discipline (§11 prompts carry it
   verbatim): pre-commit hooks (automatic) +
   `scripts/run-quality-gates.sh cargo nextest run --workspace`
   (backgrounded, poll; flock-defer if contended).
6. **Measurement protocol — pasted verbatim into the commit body:**
   the RED per-case FAIL lines (step 1), the GREEN
   `mutants-gate fixture: 7/7 ok` line (step 2), the `bash -n` +
   `shellcheck` clean lines (step 3), and the nextest summary line
   from step 5.
7. Commit (single, D7): `feat(scripts): the mutants gate audits the
   tree after an in-place shard (#2126)` — fixture + gate + ci step +
   docs together, standalone-correct under rebase merges.

## 6. Risk register

- **R1 — Fixture hermeticity on CI.** Without the env overrides the
  gate's preflight floor (8192 MiB, `memory-gate.sh:115`) could
  refuse on a small runner and the branch-target-dir/TMPDIR
  machinery would touch `/var/tmp`. Mitigated: all three overrides
  measured to exist (fact 7) and are part of the binding mechanics.
- **R2 — A gate killed from outside bypasses the audits** (`timeout`
  wrapped around `mutants-gate.sh` signals the exec-chain; fact 2).
  Inherent to any post-run block; the live 2026-12-15 case may be
  exactly this shape. Filed as **#2144** (spelling/flag/trap options
  recorded there, none decided); the landed human recovery note
  covers the residual for agents; §4d names it in the docs.
- **R3 — Overlap with the in-flight dx scripts batch** on
  `ci.yml`, `AGENTS.md`, `docs/testing_strategy.org` (§8). Sequencing
  directive stands (stage 2 starts only after it lands); stage 3
  rebases and keeps both sides. No byte collision:
  `scripts/mutants-gate.sh` is untouched by that branch (measured
  diff-stat of `d68311101` vs `9fd15b466`).
- **R4 — Porcelain rename-entry classification simplification** (D3):
  documented; cargo-mutants never renames; a future rename-class
  finding is still flagged (as DIRT), so nothing slips silently.
- **R5 — Audit machinery failure must not fail runs**: every git/
  mktemp call in the audit path is guarded; degradation is a WARNING
  (D6). The fixture exercises the skip path (case 7); the
  guarded-snapshot path (git missing) is code-reviewed in stage 3,
  not fixture-tested (a broken `git` in PATH breaks everything else
  too — accepted, recorded).
- **R6 — `--in-place` detection drift**: exact-token match; clap
  boolean flag on 27.1.0 (verified). If upstream ever adds a valued
  spelling, fixture case 6 still guards the copy-mode path; the
  detection line is the only thing to amend.

## 7. Accept-list inventory

Measured (fact 9): `grep -n 'scripts/' scripts/mutation-accepted.txt`
→ 1 hit (line 7, header comment naming the checker), **0 pinned
survivor rows** under `scripts/`. Agents never edit the accept list;
no row shifts are possible from this chunk (the gate script is not a
mutation target).

## 8. Overlap & sequencing with the dx scripts batch

The dispatch names `dx/scripts-batch-2026-12-21` (PR for
#2136/#2055/#2137) as "in review right now". Measured at planning
time: the branch is NOT on the remote (`git ls-remote origin
refs/heads/dx/scripts-batch-2026-12-21` → empty), no PR is open for
it (open PRs: 2117, 2107, 2103), and the branch is live in the
sibling worktree `…/taskboard-WT-dx-scripts-batch-2026-12-21` (HEAD
`d68311101`, shared git dir — diff-stat read through MY worktree
only). Its files: `scripts/worktree-doctor.sh`,
`scripts/mutation-accepted-carry.py` (new),
`tests/scripts/mutation-accepted-carry-test.sh` (new),
`tests/scripts/worktree-doctor-test.sh`, `AGENTS.md`,
`docs/agent_dispatch.org`, `docs/testing_strategy.org`,
`.github/workflows/ci.yml`, the planner digest, and its own plan
(`.artifacts/plans/2026-12-21-dx-scripts-batch-plan.md`, which does
not mention #2126).

**This chunk's overlapping files** (both sides edit, different
regions): `.github/workflows/ci.yml` (both add steps to the same
fixture block — theirs lands `Mutation Accept-Carry Fixture Test`
after the Quality-Gates step), `AGENTS.md` §10 (their 5-line change,
my one sentence in the mutants paragraph), `docs/testing_strategy.org`
(their +15 lines, my two phrase flips + clause in §13). **Disjoint**:
`scripts/mutants-gate.sh`, `tests/scripts/mutants-gate-test.sh`.

**Binding sequencing** (dispatcher directive, restated): stage 2
starts only after the batch PR has landed on `main`. Stage 2 verifies
before starting: `git fetch origin --prune` in the worktree, then
`gh pr list --repo D4id4los/taskboard --state open --json
headRefName --jq '.[].headRefName'` contains no
`dx/scripts-batch-2026-12-21` AND `git ls-remote origin
refs/heads/dx/scripts-batch-2026-12-21` is empty AND `git merge-base
--is-ancestor` of the batch tip in `origin/main` — if the batch is
still in flight (branch present remotely or PR open), STOP and
report to the dispatcher. Stage 3 rebases onto `origin/main` (the
rebase dance) and keeps BOTH sides in the three overlapping files.

## 9. Gate commands (exact)

Stage 2/3 fast gate (no coverage trio locally — CI's Code Coverage
job is the oracle, operator ruling 2026-12-04):

```sh
scripts/run-quality-gates.sh cargo nextest run --workspace
bash tests/scripts/mutants-gate-test.sh
bash -n scripts/mutants-gate.sh && bash -n tests/scripts/mutants-gate-test.sh
shellcheck -x scripts/mutants-gate.sh
```

Pre-commit hooks run automatically at commit (shellcheck
`scripts/*.sh`; clippy via `scripts/commit-clippy-mode.sh` through
the memory gate). No cargo mutants, no cargo build/test/clippy by
hand, no `cargo mutants --list` needed (no accept-list coordinates
involved). Every cargo invocation routes through
`scripts/memory-gate.sh`; never set `CARGO_TARGET_DIR` by hand in
the live worktree; never `cargo clean`.

## 10. Needs a ruling

**No.** Both genuinely open-looking decisions have conservative,
evidence-grounded answers: report-only vs restore is stated by the
issue itself and reinforced by the sibling `/tmp` audit precedent
(D4); exit posture follows from report-only + CI non-exposure (D5).
Neither changes a UX surface, a gate's green/red semantics on CI, or
an accepted design. #2144 (the killed-gate residual) records its own
possible directions and stays out of this chunk.

## 11. Stage prompts (paste-ready)

### Prompt 2.1 — implementation

```text
You are the stage-2 IMPLEMENTATION agent for chunk 1 of the #2126
mutants-gate audits ("the post-in-place-shard tree + proptest-regressions
audits") in the taskboard repo.

THE CWD TRAP: the shell tool resets its working directory between
commands. EVERY command must start with
`cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-mutants-gate-audits-2026-12-21 && `
(the worktree already exists on branch dx/mutants-gate-audits-2026-12-21
at base 9fd15b466; if it is missing, recreate it with
`git worktree add -b dx/mutants-gate-audits-2026-12-21-v2 <path> origin/main`
per AGENTS §8 — never reuse a landed branch name, never
`git worktree add <path> main`). Do NOT run scripts/worktree-doctor.sh.
Work only in this worktree; never the main checkout, never another
worktree; no push, no PR; never `--no-verify`; never edit
scripts/mutation-accepted.txt; NEVER run cargo mutants in any form —
not a run, not a shard, not a real gate invocation (operator ruling
2026-12-16, AGENTS §10); if you need to try a destructive experiment,
snapshot the file to /var/tmp scratch first (copy, then edit the copy).

SEQUENCING GATE (do this first): the dx scripts batch
(#2136/#2055/#2137, branch dx/scripts-batch-2026-12-21) must have
landed. Verify: `git fetch origin --prune`, then
`gh pr list --repo D4id4los/taskboard --state open --json headRefName --jq '.[].headRefName'`
must not contain dx/scripts-batch-2026-12-21, AND
`git ls-remote origin refs/heads/dx/scripts-batch-2026-12-21` must be
empty. If the batch is still in flight: STOP and report instead of
implementing.

1. Read AGENTS.md (§5, §7, §8, §10), docs/testing_strategy.org §13
   (the in-place constraints + recovery notes), docs/agent_dispatch.org
   §2, the stage-1 plan
   .artifacts/plans/2026-12-21-mutants-gate-audits-plan.md (§§2-5 are
   normative: measured facts, decisions D1-D8, the exact edits, the
   fixture catalogue), and the seams:
   scripts/mutants-gate.sh (whole file — your edit slots between the
   /tmp audit block and `exit "$status"`), scripts/memory-gate.sh
   (--preflight path, env overrides), tests/scripts/worktree-doctor-test.sh
   and tests/scripts/run-quality-gates-test.sh (the fixture patterns).

2. TDD exactly per the plan §5: write tests/scripts/mutants-gate-test.sh
   first (the 7 binding cases, the hermeticity env, fake cargo), run it
   RED against the un-edited gate (cases 1-5,7 fail; 6 passes
   vacuously), then apply the gate edit (§4a: pre-run snapshot gated on
   the exact --in-place token, post-run porcelain compare with the
   pre-run exclusion, DIRT/REGRESSION classification, typed markers,
   report-only, exit preserved, usage + header lines), run GREEN
   (7/7), then the ci.yml step (§4c) and docs (§4d: one AGENTS §10
   sentence, two §13 phrase flips + the killed-gate clause). ONE
   commit: `feat(scripts): the mutants gate audits the tree after an
   in-place shard (#2126)` — standalone-correct, measurement protocol
   output pasted verbatim into the body (plan §5 item 6).

3. Gates, per the long-command discipline — binding, restated: any
   command a subagent expects to exceed ~5 minutes runs backgrounded
   with short interleaved polls and useful work between polls, and you
   commit all landed work BEFORE any wait. Flock deferral (#879): when
   the gate lock is contended and no other useful work remains, never
   block — commit all landed work, report "gate deferred: lock held by
   <holder>", and end the stage; the dispatcher runs the gate. The
   coverage trio never runs inside a subagent; your gate is the
   pre-commit hooks (automatic) plus
   `scripts/run-quality-gates.sh cargo nextest run --workspace`
   (flock-safe; background + poll). Never set CARGO_TARGET_DIR by
   hand; never cargo clean.

4. Backlog issues: open/comment on `backlog:` GitHub issues
   autonomously for any out-of-scope finding (AGENTS §7 standing
   authorization) — "no push" never means "no issues"; list the
   numbers in your report. #2144 and #2145 are already filed from
   planning; comment, do not duplicate.

Report: the RED lines, the GREEN 7/7 line, the nextest summary,
per-decision confirmation (D1-D8) or any deviation and why, and the
commit SHA.
```

### Prompt 3.1 — review

```text
You are the stage-3 REVIEW agent for chunk 1 of the #2126 mutants-gate
audits (branch dx/mutants-gate-audits-2026-12-21).

THE CWD TRAP: the shell tool resets its working directory between
commands. EVERY command must start with
`cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-mutants-gate-audits-2026-12-21 && `
Never touch the main checkout or another worktree; no push to any
remote except your PR's head branch in the ship step; never
`--no-verify`; never edit scripts/mutation-accepted.txt; NEVER run
cargo mutants in any form (operator ruling 2026-12-16); snapshot a
file to /var/tmp scratch before any throwaway edit; do NOT run
scripts/worktree-doctor.sh.

1. Begin by rebasing: `git fetch origin --prune`, rebase the branch
   onto origin/main (drop already-merged duplicates; resolve only real
   conflicts). If the dx scripts batch landed while stage 2 worked,
   keep BOTH sides in the three overlapping files
   (.github/workflows/ci.yml fixture steps, AGENTS.md §10 mutants
   paragraph, docs/testing_strategy.org §13) — verify their step and
   your step, their sentences and yours, all survive. Push
   --force-with-lease only after the rebase rewrote history (never
   plain --force).

2. Read AGENTS.md (§5, §7, §8, §10), the stage-1 plan
   .artifacts/plans/2026-12-21-mutants-gate-audits-plan.md (§§3-6 are
   the acceptance criteria: D1-D8, the fixture catalogue, the risk
   register), then review the full post-rebase branch diff
   (git diff origin/main...HEAD).

3. Functional focus (this chunk's specific traps, not generic advice):
   (a) the snapshot is genuinely PRE-RUN (taken before the
   memory-gate --preflight invocation, not after) and gated on the
   exact --in-place token; (b) the pre-run exclusion is byte-equality
   on full porcelain entries — an agent's WIP can never be flagged,
   and nothing is ever restored or deleted by the gate; (c) exit
   status is preserved through every path, including audit-machinery
   failure (all guarded calls degrade to WARNING); (d) the oracle is
   `git status --porcelain=v1 --untracked-files=all`, not
   `git diff --quiet` (untracked regression files are invisible to
   diff; proptest-regressions/ is tracked in 5 crates and not
   gitignored — the plan's fact 5); (e) the fixture's hermeticity env
   (MEMORY_GATE_MIN_AVAIL_MIB=0, explicit CARGO_TARGET_DIR + TMPDIR)
   is present in every gate invocation, or CI's check job will flake
   on the preflight floor; (f) the fixture never invokes a real cargo
   mutants and never touches the live tree — everything under mktemp;
   (g) no weakened or vacuous tests: case 6 is the only pin, by name;
   (h) docs: the AGENTS §10 addition is ONE sentence; the §13 flips
   match the landed wording; the usage heredoc line matches the
   behaviour.

4. Code-quality mandate (verbatim, binding): beyond functional
   review, evaluate (a) code quality: naming, comment discipline
   (comments state constraints, not narration), idiomatic use of the
   approved stack, no dead code or speculative generality, test
   quality per AGENTS §5; (b) the Single Responsibility Principle:
   the crate-role boundaries of AGENTS §2 are the SRP line — a
   boundary violation is an SRP violation; (c) a single level of
   abstraction per function body: a function either orchestrates
   named operations or works in primitive data, never mixes. Findings
   are fixed on the branch like any other finding. (For this shell
   chunk: the crate-role line is the gate's — the audits live in
   mutants-gate.sh, no logic leaks into memory-gate.sh or
   run-quality-gates.sh.)

5. Re-run the gates yourself (AGENTS §10 fast gate + the plan §9
   block): the fixture 7/7, bash -n both, shellcheck the gate,
   `scripts/run-quality-gates.sh cargo nextest run --workspace` —
   background + poll per the long-command discipline (restated in
   prompt 2.1; the same binding text applies to you); flock-defer if
   contended. Any failure is a finding.

6. Fix every issue on the branch (amend/reword — no
   duplicate-subject fixups). Ship: push the branch, open the PR to
   main with gh — title `feat(scripts): the mutants gate audits the
   tree after an in-place shard (#2126)`, body summarising the
   audits, the fixture, the measured accept-list count (0 pinned
   scripts/ rows), and Closes #2126. Your scope ENDS at PR-open: you
   do NOT watch CI — the dispatcher owns gh pr checks --watch, the
   mergeStateStatus CLEAN verification, teardown, and the at-merge
   issue closure. main is branch-protected: never merge.

7. Backlog issues: open/comment on `backlog:` GitHub issues
   autonomously for any out-of-scope finding (AGENTS §7 standing
   authorization); list the numbers in your report.

8. Teardown (everything is pushed): from the worktree run
   `git worktree list` to confirm the path, then the dispatcher or you
   remove the worktree with an ABSOLUTE path:
   `git -C /home/viktoria/nextcloud/viktoria/programming/taskboard worktree remove --force /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-mutants-gate-audits-2026-12-21`
   — confirm via `git worktree list` that the removed path was the
   intended one. (The common git dir is
   /home/viktoria/nextcloud/viktoria/programming/taskboard/.git —
   measured; the branch target dir under /var/tmp/taskboard-target/
   survives teardown by design.)

Report: verdict, findings (functional + mandate), what you fixed,
PR URL, the exact rebase outcome (was the batch in your history?),
worktree-removed confirmation.
```

## 12. Completion bookkeeping

- The dispatcher closes **#2126** at merge (PR body carries
  `Closes #2126`); at-merge closure is the dispatcher's, not stage 3's.
- **#2144** (killed-gate audit bypass) and **#2145** (tests/scripts
  shellcheck gap) are filed by this planning stage (§6 R2, §2 fact 7)
  and stay open — neither is scheduled by this chunk.
- Deliberately not dispatched here: any wall-clock-cap gate flag
  (#2144's option 2), the per-worktree in-place flock (#2125,
  needs-design), CI-side proptest persistence (#857). Nothing opens
  next from this chunk.
