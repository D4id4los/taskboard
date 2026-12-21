# [Plan] The dx scripts batch — three backlog issues (#2136, #2055, #2137)

- **Date**: 2026-12-21
- **Branch**: `dx/scripts-batch-2026-12-21` — one branch, one PR, one
  standalone commit per issue (three commits, §3–§5 order).
- **Worktree**:
  `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-scripts-batch-2026-12-21`
- **Base**: `origin/main` = `30bfe9a5c` (verified: `git rev-parse HEAD` in
  the worktree). Every `file:line` anchor below was read on THIS head;
  every measured output below was produced by this planning session on
  THIS tree.
- **Issues in commit order**: #2136 → #2055 → #2137. #2136 first: the
  incident is from today, the chunk protects this batch's own worktree
  (this plan's first action was exactly the stopgap its process rule
  codifies — the plan file was created before any reading, dirtying the
  tree against the very sweep it fixes). #2055 is self-contained new
  tooling; #2137 is a one-prose-block docs repair with no CI surface.
- **Merge class**: docs and scripts only — merge on green, no render
  review, no keyboard review.
- **Golden account**: no golden, sidecar, or manifest byte may change.
  Zero bytes under `crates/taskboard-ui-slint/tests/goldens/` are
  expected in the entire diff; any golden diff is a STOP (report, never
  re-baseline). Nothing in this batch reads or writes the corpus.
- **No Rust surface changes**: no `.rs` file, no `Cargo.toml`/lock byte,
  no workflow `run:` over cargo changes. One shell script changes
  (`worktree-doctor.sh`), its existing fixture test extends, one new
  Python script plus its new shell fixture test land, `ci.yml` gains one
  non-cargo step (and one comment line on an existing step), and three
  docs files gain rules/corrections (`docs/agent_dispatch.org`, the
  planner stage digest, `docs/testing_strategy.org` §13, `AGENTS.md`
  §10) plus one accepted plan's prose repair
  (`.artifacts/plans/2026-11-14-board-stack-management-ux-plan.md`).
- **Scripts/docs-only batch law**: NO local `cargo test` anywhere in
  stage 2 or stage 3 — the pre-commit hook's gated clippy is the only
  cargo run in the whole batch; CI is the oracle. Every cargo-free gate
  that exists for scripts is run (§2 item 4).

## 0. Ground-truth discoveries this planning session made

- **The main checkout's local `main` is stale-behind the fetched tip**:
  local `main` = `a33b4aaa48`, verified strict ancestor of
  `origin/main` = `30bfe9a5c` (`git merge-base --is-ancestor`). Any
  bare command run without an explicit `cd` (the CWD trap) executed
  against the stale tree during planning and produced shifted
  `view_state.rs` line numbers — this is how #2137's own body came to
  cite the live law test at `view_state.rs:10635`: that number was
  measured on the stale checkout; on THIS base the test is at
  `view_state.rs:10653`. All anchors below are `30bfe9a5c`-based.
- **Git worktree metadata audit (#2136 option (a) feasibility)**,
  measured live on this box's nine registered worktrees:
  `git worktree list --porcelain` records NO timestamp (only
  worktree/HEAD/branch lines — read, 2026-12-21). But the per-worktree
  admin file `<repo>/.git/worktrees/<id>/gitdir` is written once at
  `git worktree add` and NOT rewritten by later activity: the
  dev-docs-scripts worktree shows `gitdir` mtime 07:54:29 while its
  `HEAD` moved 12:03:22, `FETCH_HEAD` 11:42:01, and `index` 12:06:10
  the same morning; the fix-ui-habit-quota worktree shows `gitdir`
  00:42:48 vs `HEAD` 05:27:10. So a stable registration timestamp
  exists one `stat` away. `commondir` carries the same creation mtime
  and would serve equally; `gitdir` is chosen because its content is
  never rewritten except by `worktree move`/`repair` (where a fresher
  mtime is still a valid recency signal, fail-safe toward KEEP).
- **Locked-worktree git fact (#2136 option (b) cost)**: git-worktree(1),
  verbatim: "remove refuses to remove an unclean worktree unless
  --force is used. To remove a locked worktree, specify --force twice."
  The AGENTS §8 teardown spelling is single `--force` — adopting a
  lock-based liveness marker would BREAK the documented teardown law
  (see §12).

## 1. Classification (binding on pick)

| Issue | Class | Reason |
|---|---|---|
| #2136 | **PLAN-ABLE NOW — real defect** | The removal path is read end to end: `scripts/worktree-doctor.sh:178-181` keeps only HEAD-at-tip, `:182-189` keeps only unique-commit branches, `:198-207` is the #1185 grace window keyed on the BRANCH reflog birth alone (default 2 h), `:210-222` re-checks dirty and removes. A commit-less worktree whose branch was born >2 h ago and whose HEAD is a contained pre-tip commit (a fetched tip that moved mid-session) hits REMOVE — exactly today's incident. The header itself documents the residual hole at `:71-81` ("Known limitation (#1185)"). The registration-time signal measured in §0 closes it with no new env var and no workflow change. |
| #2055 | **PLAN-ABLE NOW — real gap (`scope:new`)** | The reference implementations live OUTSIDE the repo (`/var/tmp/tb-pin-carry.py`, `/var/tmp/tb-carry-apply.py` — read in full, not copied): unversioned, untested, hardcoded `repo = "/home/viktoria/src/taskboard"`, keyed on `-U0` hunk arithmetic with NO verification that the mapped line holds the pinned content, and they accept any rev spelling (the wrong-checkout `HEAD` rewrite). The issue's 2026-12-20 comment sharpens the requirement: derive scope from the merge-range diff, content-match every pin, refuse on a changed pinned line. All planned in §4. |
| #2137 | **PLAN-ABLE NOW — stale citation (plus two siblings found)** | The phantom `an_empty_board_create_buffer_commits_nothing` appears EXACTLY once in the tree (grep, 2026-12-21): `.artifacts/plans/2026-11-14-board-stack-management-ux-plan.md:137`. On THIS base the live law test is `view_state.rs::commit_edit_with_an_empty_buffer_commits_nothing` (`crates/taskboard-ui-slint/src/view_state.rs:10653`; docstring `:10648-10650`: "The sparse-commit rule is subject-blind and flow-kind blind: an empty buffer commits nothing (discard, never a command) across the whole TEXT family") and the production site is `view_state.rs::commit_edit` (`view_state.rs:3383`, the `!title.is_empty()` flow arms). The same sweep found the issue's cited anchor class twice MORE in the same plan: the US-1/S1 journey row at `:385` cites BOTH `view_state.rs:2803-2813` (today: task-state field assignments — dead anchor) AND the same dead `view_state.rs:1906` (today: the `close_settings` docstring at `:1906`, fn at `:1910`); the US-1/S2 row at `:386` cites `view_state.rs:2803-2813` too. All three anchors are repaired in one commit (issue comment posted). No census entry, no coverage gate, no other plan references the phantom or the dead anchors (grep clean). |

No DUPLICATE, ALREADY-RESOLVED, or MISLABELLED verdicts. No label
changes filed.

## 2. Shared execution model (binding for stage 2 and stage 3)

**THE CWD TRAP**: the shell's cwd RESETS between commands. EVERY command
starts `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-scripts-batch-2026-12-21 && …`
— no exceptions. During planning, commands that skipped this prefix ran
against the STALE main checkout (`a33b4aaa48`) and produced shifted line
numbers (§0) — the trap is real and this batch's own evidence proves it.

**Long-command discipline** (full law: `docs/agent_dispatch.org` §2;
restate verbatim in every stage prompt):

1. The coverage trio NEVER runs inside a subagent — CI's Code Coverage
   job is the oracle (operator ruling 2026-12-04). This chunk needs NO
   cargo test at all (no Rust surface changes). The only cargo run in
   the entire batch is the pre-commit hook's gated clippy, which fires
   automatically on every commit and is never invoked by hand. If any
   cargo invocation were ever needed, it goes through
   `scripts/run-quality-gates.sh <cmd>` (argument form) or
   `scripts/memory-gate.sh <command>` — argument forms only; never the
   wrapper bare; never the coverage trio; never `cargo mutants`
   (operator ruling 2026-12-16 — a `cargo mutants --list` listing stays
   allowed, but this batch never needs one); never
   `TASKBOARD_REGEN_GOLDENS=1`; never `--no-verify`.
2. **The build directory is COLD**: the pre-commit hook's clippy step is
   a real build even on a docs-only diff (docs-only commits admit via
   `memory-gate.sh --preflight` — the #1274 admission mode — but the
   workspace still compiles). The scheme-D branch target dir
   `/var/tmp/taskboard-target/dx-scripts-batch-2026-12-21` may be cold;
   the dispatcher's pre-warm (agent_dispatch §6) may or may not have
   run — the first commit pays the hook queue either way. Budget for
   it; background the commit if the hook build exceeds ~5 minutes
   (commit all landed work before any wait).
3. The pre-commit hook runs on EVERY explicit commit and never with
   `--no-verify`: `cargo fmt --all -- --check`, the slint token lint,
   the mockup token check, `scripts/stage-digest-check.sh`, shellcheck
   over `scripts/*.sh` (when installed), clippy via
   `scripts/memory-gate.sh` (the #1274 admission mode picks preflight
   for docs-only diffs).
4. **Non-cargo gates this batch actually exercises** (the real test
   suite for a docs/scripts diff):
   - `bash tests/scripts/worktree-doctor-test.sh` — after the #2136
     edit (RED first: case 13 fails on the un-edited doctor);
   - `bash tests/scripts/mutation-accepted-carry-test.sh` — new file,
     after the #2055 tool lands (RED first: the fixture test fails
     while `scripts/mutation-accepted-carry.py` does not exist);
   - `python3 scripts/check-workflows.py` — after EVERY `ci.yml` edit
     (chunk 1's comment line, chunk 2's new step); the same script runs
     in CI's check job;
   - `scripts/stage-digest-check.sh` — after the planner-digest and
     `agent_dispatch.org` edits (chunk 1); it also runs in the
     pre-commit hook whenever the digests dir exists;
   - `scripts/ux-coverage.sh .artifacts/plans/2026-11-14-board-stack-management-ux-plan.md --gate --root .`
     — after the #2137 prose edit; the counts line must stay
     byte-identical (§5c baseline measured this session);
   - every other existing fixture test (`bash tests/scripts/pr-watch-test.sh`,
     `bash tests/scripts/target-dir-for-branch-test.sh`,
     `bash tests/scripts/commit-clippy-mode-test.sh`) runs once before
     handoff as tripwires — none is expected to move.
5. `cargo fmt --check` and clippy still execute mechanically inside the
   hook on every commit; they are not this batch's review target.
6. `git status --short` empty at the end of the stage (everything
   committed, no scratch). Python probes run with `-B`; scratch lives
   under `/var/tmp/`, never the tree.
7. `main` will have moved before stage 2 starts: **the first step is
   `git fetch origin --prune && git rebase origin/main`** (§6), and the
   main checkout's LOCAL main is stale (§0) — anchors are re-derived by
   quoted text on the post-rebase tree, never by bare line number.
8. Every stage, every agent: out-of-scope findings become `backlog:`
   GitHub issues (or comments on existing ones) the moment they are
   discovered, without asking (AGENTS §7 standing authorization).
   Flaky-test observations are comments on #1888 (the flaky-test
   family issue), never opportunistic fixes.
9. Watch pipe exit codes (`set -o pipefail`; capture `cmd; echo exit=$?`
   without pipes — agent_dispatch §5's false-green law).
10. **The dispatcher — never a stage agent — runs
    `scripts/worktree-doctor.sh`.** Stage agents neither run the doctor
    nor create/remove worktrees; if the worktree is missing at stage
    start, report to the dispatcher and STOP (the dispatcher recreates
    it per AGENTS §8 after a doctor run).

## 3. Chunk 1 — #2136: a registered-recently commit-less worktree survives the sweep

### 3a. The candidate fixes, weighed (the issue's four, plus the ruling-grade facts)

- **(a) Grace window keyed on worktree creation time** — feasible, and
  better than the issue feared: `git worktree list --porcelain` does
  NOT record a creation timestamp (measured, §0), but the per-worktree
  admin file `gitdir` does, stably (measured on three worktrees with
  hours of intervening activity, §0). Failure modes examined: clock
  skew — not applicable, same-host `stat` vs `date` (the existing birth
  check makes the same assumption); a crashed agent — the worktree
  still gets swept once the window passes, so NO permanent leak; `git
  worktree move`/`repair` rewrite the file — a moved worktree reads
  fresher, i.e. errs toward KEEP, which is the correct direction for a
  live-worktree question; unreadable evidence — cannot trigger the
  grace (the same posture the birth check documents at `:194-197`),
  so today's removal behaviour is preserved for anything unusual.
  **RECOMMENDED.** No new env var: the existing
  `WORKTREE_DOCTOR_GRACE_HOURS` (default 2, `:87-89`) gains a second
  signal — "branch born recently OR worktree registered recently"; `0`
  still disables both.
- **(b) A liveness marker the dispatch protocol writes** (a file in the
  worktree's admin dir, or `git worktree lock`) — rejected as the
  recommendation, recorded for the operator (§12): the git-native
  spelling (`git worktree add --lock --reason …`) survives every sweep
  (`worktree remove` refuses locked trees; the doctor's `:218` remove
  would print `KEEP (remove refused)`), but a crashed agent leaves the
  lock forever, AND the AGENTS §8 teardown spelling `git worktree
  remove --force` CANNOT remove a locked worktree (git-worktree(1):
  "specify --force twice") — adopting (b) silently breaks the
  documented teardown law or forces `--force --force` everywhere. A
  workflow-cost ruling, for a weaker guarantee than (a).
- **(c) Never sweeping a zero-commit worktree unless its directory
  mtime is older than N hours** — rejected: the worktree root's mtime
  moves only when DIRECT children appear/disappear, and a planning
  session that writes only `.artifacts/plans/<file>` (a nested dir)
  may never bump it; mtimes here are also copy/checkout-dependent. A
  strictly worse version of (a)'s signal.
- **(d) Never sweeping any worktree an agent could be using unless it
  was created by a landed branch** — rejected: makes
  crashed-fresh-worktree leftovers unsweepable, defeating the doctor's
  purpose (disk hygiene, the 43–70G-per-target-dir economics of AGENTS
  §8); the contained+clean+zero-commit class is exactly the one where
  a wrong KEEP costs ~nothing and a wrong REMOVE costs a live session.
- The **process half** of the fix (the issue's mitigation 1) is already
  operating practice — this plan's own first action was the mandated
  early stub-file creation — but it is written nowhere durable. Chunk 1
  lands it in `docs/agent_dispatch.org` §6 and the planner stage digest
  (one bullet each), so the discipline survives this batch. The two
  halves are complementary: the tooling covers the pre-first-file
  window (hours 0–2 by default), the process rule covers every session
  length after it (an untracked file dirties the tree → the doctor's
  uncommitted-changes KEEP at `:166-169`).

### 3b. The exact edits

1. **`scripts/worktree-doctor.sh`** — inside the sweep loop, insert
   between the branch-birth grace block (ends `:207`) and the
   re-check comment (`:208`):

   ```sh
   # #2136: second liveness signal — the worktree's own registration
   # time. The branch reflog birth ages out on long planning sessions
   # whose branch was born at dispatch time, but the per-worktree admin
   # dir records registration directly: <ROOT>/.git/worktrees/<id>/gitdir
   # is written once at `git worktree add` and not rewritten afterwards
   # (measured 2026-12-21: HEAD/index/FETCH_HEAD move, gitdir does not).
   # Unreadable evidence cannot trigger the grace (same posture as the
   # birth check above) — today's removal behaviour is preserved.
   if [ "$grace_hours" -gt 0 ]; then
     if wt_admin="$(sed -n 's/^gitdir: //p' "$wt/.git" 2>/dev/null | head -n 1)" \
        && [ -n "$wt_admin" ] \
        && registered="$(stat -c '%Y' -- "$wt_admin/gitdir" 2>/dev/null)" \
        && [ -n "$registered" ]; then
       now="$(date +%s)"
       if [ "$now" -ge "$registered" ] \
          && [ $(( (now - registered) / 3600 )) -lt "$grace_hours" ]; then
         echo "KEEP   (registered recently): $wt"
         continue
       fi
     fi
   fi
   ```

   (`<wt>/.git` is a FILE whose content is `gitdir: <ROOT>/.git/worktrees/<id>`;
   `$wt_admin/gitdir` is that admin dir's stable registration record.
   Integer-hour granularity matches the birth check's existing math.)

2. **`scripts/worktree-doctor.sh` header** — two comment edits:
   - the known-limitation paragraph (`:71-81`) gains, after "Mitigations:
     the tip guard covers the same-tip window; a GRACE WINDOW
     (WORKTREE_DOCTOR_GRACE_HOURS, default 2) keeps a contained,
     zero-unique-commit worktree whose branch was born recently":
     "… or whose worktree REGISTRATION is recent (the per-worktree
     `gitdir` mtime, #2136) — the commit-less mid-session planner
     worktree the branch-birth signal alone kept missing; uncommitted
     or untracked files make removal refused (KEEP);" (the rest of the
     paragraph stands);
   - the env-overrides line (`:87-89`) becomes:
     `WORKTREE_DOCTOR_GRACE_HOURS grace window in hours for a contained,`
     / `#                               zero-unique-commit worktree whose`
     / `#                               branch was born recently OR whose`
     / `#                               registration (gitdir mtime) is`
     / `#                               recent (default: 2; 0 disables)`.

3. **`tests/scripts/worktree-doctor-test.sh`** — two new cases appended
   after the #1654 section (tests 13 and 14; the file's per-test prints
   are fixture-local cosmetics — extend the numbering, don't renumber
   existing prints). A fresh zero-commit worktree off the stale local
   main (the test-1 shape) named `reg-grace`:
   - **Case 13 (RED-first, the incident shape)**: backdate ONLY the
     branch birth past the grace window — rewrite the single reflog
     line's epoch in `<repo>/.git/logs/refs/heads/reg-grace` to
     `now − 7200` via `sed` (deterministic; no sleeps, no clock
     waiting; if the sed's field addressing proves brittle the
     implementer may instead recreate the branch under
     `GIT_COMMITTER_DATE='2 hours ago'` — both are clock-free) —
     while registration stays now. Run the doctor with the DEFAULT
     grace (`run_doctor 2`): expect `^KEEP` for `WT-reg-grace` and the
     directory to exist. On TODAY's tree this is REMOVE (RED).
   - **Case 14 (hygiene preserved)**: ALSO backdate the registration
     evidence — `touch -d '3 hours ago'` on
     `<repo>/.git/worktrees/<id>/gitdir` (id located by grepping the
     admin dirs for the worktree path; do not hardcode the id
     spelling). Run with the default grace: expect `^REMOVE` and the
     worktree gone.
   Both cases reuse the existing `run_doctor` env reductions
   (`MIN_FREE_G=0`, `MIN_AVAIL_MIB=0`, target-root overrides).
4. **`.github/workflows/ci.yml`** — extend the Worktree Doctor Fixture
   Test step's comment (`:154-156`) with one pair of lines naming the
   new pinned rows (`registered recently → KEEP`, `aged registration +
   aged branch → REMOVE`). The `run:` line is UNCHANGED — the file
   already runs in CI at `:158`; no new step for chunk 1.
5. **`docs/agent_dispatch.org` §6** — a new bullet after the Start
   point law bullet (ends `:286`, "…is the backstop, not the rule."):

   - *Commit-less worktrees are the sweep's blind spot (#2136)*: a
     planning stage is commit-less BY DESIGN between worktree creation
     and its first on-disk file — the doctor cannot distinguish it
     from an abandoned leftover once the branch-birth grace ages out
     (observed live 2026-12-21: a mid-reading planner's worktree was
     swept as `REMOVE (HEAD merged)` and recreated with zero loss).
     Two standing mitigations: a stage agent creates its deliverable
     file in the worktree IMMEDIATELY at start (a planner writes the
     plan's title-and-outline stub before any reading — an untracked
     file dirties the tree and the uncommitted-changes KEEP covers
     every session length); and the doctor keeps a contained,
     zero-unique-commit worktree whose registration (the per-worktree
     `gitdir` mtime) is inside the grace window.

6. **`.artifacts/templates/stage-digests/planner.md`** — one Rules
   bullet after the worktree rule (`:9-11`):

   - FIRST action in the worktree: create the deliverable file
     immediately (a planner writes the plan's title + outline stub
     before any reading) — a commit-less, clean worktree is
     indistinguishable from an abandoned one to the doctor sweep.
     [src: docs/agent_dispatch.org §6]

   Size: 2347 B now; +≈250 B keeps it under the 3584 B cap
   (`scripts/stage-digest-check.sh` enforces it; run it on the commit).
   Home picked by reading path: the planner digest is the stage-1
   planner's mandated first read (#1832) and the role that hit the
   incident.

### 3c. RED recipe and verification

- RED-first: write test case 13 BEFORE the doctor edit; run
  `bash tests/scripts/worktree-doctor-test.sh` on the un-edited doctor —
  case 13 fails (`WT-reg-grace` REMOVEd, `FAIL:` + exit 1). Then apply
  §3b.1; re-run: all cases green, final prints `13/13`/`14/14`-shaped
  plus the existing `12/12` block (exact output measured by the
  implementer).
- `scripts/stage-digest-check.sh` → `stage-digest-check: OK`, exit 0
  (the new `[src: docs/agent_dispatch.org §6]` citation must resolve —
  it does: `* 6. Worktree & environment hygiene` is a top-level
  section; the size cap holds).
- `python3 scripts/check-workflows.py` → exit 0 after the ci.yml
  comment edit.
- The doctor's other invariants untouched: `--help`/usage text
  unchanged except the two documented comment lines; the target-dir
  half (tests 7–13) byte-identical behaviour.

### 3d. Commit

`fix(worktree-doctor): keep a registered-recently commit-less worktree past the branch-birth grace (#2136)` —
body: the incident (planner swept mid-reading, recreated, zero loss),
the §0 metadata audit (porcelain has no timestamp; `gitdir` mtime is
the stable registration record), why (a) and not (b)/(c)/(d) (the
locked-teardown conflict; the mtime weakness; the hygiene defeat), the
new test cases, the process rule's two homes, `Closes #2136`.

## 4. Chunk 2 — #2055: the content-matched accept-list carry tool

### 4a. The facts

- The scratch reference pair (`/var/tmp/tb-pin-carry.py` report,
  `/var/tmp/tb-carry-apply.py` apply) was read in full. What the
  in-repo tool adds: repo root as a flag (no hardcoded path),
  content verification of every mapped coordinate (the scratch tools
  trust hunk arithmetic blindly), symbolic-rev rejection (today's
  wrong-checkout `HEAD` lesson), a refusal contract with distinct exit
  codes, byte-preservation guarantees, a dirty-file guard, and a test
  suite. What it KEEPS: the `-U0` hunk walk (correct and cheap), the
  row grammar (one exact mutant name per line, byte-equal to the
  `cargo mutants --list` form, trailing `#` comment allowed — the
  header of `scripts/mutation-accepted.txt:1-9` and
  `scripts/mutation-accepted-check.sh:4-10`), and the `; <note>`
  suffix convention on carried rows (the list's own 2026-12-14 carry
  header documents the practice; the checker treats `#` as the comment
  start, so a `;` suffix inside the comment never affects the lane).
- No mutation run is needed or allowed to build or test this
  (operator ruling 2026-12-16): the tool reads git blobs and the
  accept-list TEXT only; its tests run in a constructed fixture repo.
  It never runs `mutants-gate.sh` either — it PRINTS the per-file
  confirmation command; running it stays the dispatcher's hand step
  (and keeps the tool cargo-free).

### 4b. The exact edits

1. **New `scripts/mutation-accepted-carry.py`** (Python 3 stdlib only;
   `subprocess.run(["git", "-C", repo, …])`, never `shell=True`):

   ```
   usage: scripts/mutation-accepted-carry.py <old-rev> <new-rev>
                                             [--repo <path>] [--apply <note>]
   ```

   - `<old-rev> <new-rev>` MUST be hex commit SHAs (`^[0-9a-fA-F]{7,64}$`,
     resolved via `git rev-parse --verify <arg>^{commit}`); anything
     symbolic (`HEAD`, `main`, `origin/main`, branch names) is REJECTED
     with exit 64 — the documented reason (tool docstring + §13 rule):
     a symbolic `HEAD` once resolved in the wrong checkout produced a
     bogus rewrite. Both resolved full SHAs are printed on every run.
   - `--repo <path>` defaults to the checkout containing the script
     (`Path(__file__).resolve().parents[1]`); the fixture test drives
     it at a temp repo. The accept list lives at
     `<repo>/scripts/mutation-accepted.txt`.
   - Row grammar: `^\s*(crates/[^\s:]+):(\d+):(\d+):\s*(.+?)\s*$`;
     identity key = (path, column, description-up-to-the-first-` # `)
     — the description is the mutant name the checker matches; the
     trailing comment (which a carry extends) is excluded. Two
     byte-identical rows (same key) = malformed input, exit 2.
   - **Report mode** (default) — for every pin whose file changed in
     `<old-rev>..<new-rev>` (`git diff --name-only`):
     1. `base_line = git show <old>:<path>` at the pin's line; file
        gone in `<new>`, line past EOF, or empty content → `REFUSED`
        (a pre-stale row is input corruption, never auto-fixed);
     2. walk the range's `-U0` hunks for the file; the pin's old line
        INSIDE a hunk's old range → `REFUSED` (the pinned line itself
        changed in the range — a real content change needs a
        mutation-lane ruling, never a silent renumber; a
        delete-then-re-add "move" also refuses, correctly);
     3. `cand = line + offset`; `git show <new>:<path>` at `cand` must
        equal the base line byte-for-byte → else `REFUSED` (the
        content-match guarantee: never a blind offset);
     4. classify `OK` (offset 0, or the accept list at `<new>` already
        records `cand`), else `SHIFT old→cand`. One output line per
        affected pin + a summary, plus a per-affected-file hint
        `verify with: scripts/mutants-gate.sh --file <path> --list`
        (printed, not run).
     Exit 0 when no REFUSED pin exists; exit 1 otherwise; exit 2
     malformed input (duplicate identical rows, missing accept list in
     a mode that needs it); exit 64 usage.
   - **`--apply <note>`** — computes the same classification FIRST; any
     REFUSED pin → exit 1 and NO write. Guards: the working-tree
     accept list must exist and be CLEAN
     (`git status --porcelain -- scripts/mutation-accepted.txt` empty,
     else exit 2 — a carry never mixes with uncommitted edits). Then
     rewrites ONLY the shifted rows' line numbers and appends
     `; <note>` to each rewritten row's trailing comment; every other
     byte preserved (build the full new text, write once). The note
     must be dated — the caller passes it, the DOC rule (§4b.3) says
     so (e.g. `2026-12-21 carry to <sha>`). After the write, re-parse
     the written file and assert the only diffs vs the original text
     are the rewritten rows (self-check, exit 1 on violation).
   - `git` failures (rev-parse, show, diff) are typed exits: a missing
     rev → 64 (usage), a git plumbing error mid-run → 2 with the
     command named on stderr (tests assert codes and file bytes,
     never stderr text).

2. **New `tests/scripts/mutation-accepted-carry-test.sh`** — the house
   fixture genre (a throwaway temp git repo; typed outcomes: exit
   codes + file bytes + decision-column words, never error-text
   assertions). Fixture: `crates/demo/src/lib.rs` (~40 distinct
   numbered lines), `crates/demo/src/other.rs`, and
   `scripts/mutation-accepted.txt` with pins on both files plus
   comment/blank lines; committed as the base rev. Cases, each a
   separate commit/rev pair:
   1. clean shift — insert 2 lines above one pin: report exit 0 with a
      `SHIFT` row; `--apply '2026-12-21 test carry'` exit 0; the
      rewritten row carries the note and the `lib.rs:<old+2>:<col>:`
      prefix; all other rows byte-identical (diff = exactly the
      rewritten lines);
   2. multi-band shift (today's −11/−120 shape from PRs #2131/#2140) —
      two inserts at different depths: the two pins shift by
      independent offsets, both rewritten coordinates verified;
   3. changed pinned line — edit a pinned line's text: report AND
      apply exit 1, file byte-identical after the apply attempt
      (`cmp` before/after);
   4. deleted pinned file — delete `other.rs`: exit 1, no write;
   5. symbolic revisions — `HEAD` and `main` each: exit 64, no write
      (the fixture HAS a valid `main`, so this tests rejection, not
      absence);
   6. pre-stale pin — a row recording line 999 (past EOF): exit 1;
   7. duplicate byte-identical rows: exit 2;
   8. dirty working-tree accept list in apply mode: exit 2, no write;
   9. byte-preservation — after a 3-pin apply, `git diff` over the
      fixture's accept list shows ONLY line-number hunks + `; <note>`
      suffixes (comments, blanks and untouched rows byte-identical);
   10. already-carried classification — the accept list at `<new>` already
       records the shifted number: report row classifies `OK`, exit 0.
   RED-first: the test file is written BEFORE the tool exists — every
   case fails (missing script) for the expected reason; the tool then
   lands and turns them green. `bash -n` over the test passes (the
   pre-commit shellcheck covers `scripts/*.sh` only; the test file is
   covered by its CI step, matching the other four tests).

3. **`.github/workflows/ci.yml`** — a new step after PR-Watch Fixture
   Test (`:178-184`), per the #1675 law (every `tests/scripts/*-test.sh`
   runs in CI):

   ```yaml
      - name: Mutation Accept-Carry Fixture Test
        # Pins scripts/mutation-accepted-carry.py (#2055): the
        # content-matched line carry for the accept list — report/apply
        # modes, the refusal contract (changed pinned line, deleted
        # file, pre-stale/duplicate rows), symbolic-rev rejection, and
        # byte preservation against a throwaway fixture repo — python +
        # git, invisible to the cargo gates; every tests/scripts/
        # *-test.sh must run here (#1675).
        run: bash tests/scripts/mutation-accepted-carry-test.sh
   ```

4. **`docs/testing_strategy.org` §13** — a sibling sub-bullet after the
   "Scoped local runs (#1739)" block (`:755-772` on this base; the
   dev-docs lane may move it — re-anchor by quoted text):

   - *Accept-list line carries (#2055):* after a stage-3 review opens
     the PR and BEFORE it lands, the DISPATCHER carries
     =scripts/mutation-accepted.txt= rows whose files the chunk
     touched — never a stage agent. The tool is
     =scripts/mutation-accepted-carry.py=; both revisions are
     EXPLICIT hex SHAs (a symbolic =HEAD= once resolved in the wrong
     checkout produced a bogus rewrite — the tool rejects symbolic
     names). The carry is content-matched: a row is renumbered only
     when the pinned source line is found unchanged at the mapped
     coordinate; a pin whose own line changed in the range refuses
     with a nonzero exit (a real content change needs a mutation-lane
     ruling, never a silent renumber). Report mode (no =--apply=) is
     the pre-flight check. Verify each carried file with
     =scripts/mutants-gate.sh --file <path> --list= (a listing, not a
     run — AGENTS.md §10's mutation ban is untouched).

5. **`AGENTS.md` §10** — one sentence inside the mutations-only
   paragraph (`:539`; anchor: "…`cargo mutants --list` (a listing, not
   a run) stays allowed for accept-list coordinates."), before "CI's
   mutation lane is unchanged.": "Stage agents never edit
   `scripts/mutation-accepted.txt` either — line carries are the
   dispatcher's, run through `scripts/mutation-accepted-carry.py`
   (#2055; rule home: `docs/testing_strategy.org` §13)."

### 4c. Verification, and the honest no-pin note

- RED → GREEN per §4b.2; the CI step's command is exactly the fixture
  test; `python3 scripts/check-workflows.py` exit 0 after the workflow
  edit; the pre-commit shellcheck passes (the tool is `.py`, outside
  its glob; `bash -n` covers the test file's syntax).
- **Honest no-executable-pin**: the "mapped line does not hold the
  matched content" refusal (§4b.1 step 3) has NO constructible fixture
  case — when hunk arithmetic and the two revs are consistent, the
  verified coordinate always holds the content; the branch exists as a
  defensive post-condition (and as the tripwire for future tool bugs).
  Documented here and in the tool's docstring as such; the REFUSED
  paths that ARE constructible (changed pinned line, deleted file,
  pre-stale row, duplicates) are all pinned (cases 3, 4, 6, 7).
- The tool never touches the LIVE accept list: its only write target
  is `<--repo>/scripts/mutation-accepted.txt`, and the tests run
  against fixtures. `scripts/mutation-accepted-check.sh` is unaffected
  (it runs in the mutation lane, `mutation-testing.yml:553`; a carried
  row's mutant-name portion is byte-identical, so the checker's match
  is unchanged).

### 4d. Commit

`feat(mutants): the content-matched accept-list carry tool (#2055)` —
body: the scratch-tool lineage (today's #2131/#2140 carries; the
#2061 miss that sharpened the requirement), the content-match +
refusal contract, the symbolic-rev lesson encoded as exit 64, the ten
fixture cases, the doc rule's two homes (dispatcher runs it after
PR-open, before landing; agents never edit the list), `Closes #2055`.

## 5. Chunk 3 — #2137: the board-stack plan cites the live empty-buffer law

### 5a. The facts (all measured on `30bfe9a5c`)

- Phantom name: ONE occurrence in the tree, plan `:137` (grep,
  2026-12-21; census and coverage gate clean — no other plan, no
  census report, no gate input contains it).
- Live evidence for AC-2's claim: `view_state.rs::commit_edit_with_an_empty_buffer_commits_nothing`
  at `crates/taskboard-ui-slint/src/view_state.rs:10653` on this base
  (NOT :10635 — the issue's number was measured on the stale local
  main `a33b4aaa48`, §0; the fn NAME is stable, which is exactly why
  the corrected citation embeds names, not line numbers). Its
  docstring (`:10648-10650`) states the law; the test body asserts the
  CreateBoard leg explicitly ("an empty board title discards", zero
  commands, flow ends `Flow::None`).
- Production site: `view_state.rs::commit_edit` at `:3383` on this
  base — the `!title.is_empty()` flow arms are the sparse-commit rule.
- Two sibling dead anchors in the SAME plan, found by this sweep (the
  issue's scope said "check whether the same phantom name appears
  anywhere else"; these are the same anchor-rot class, same file, and
  riding in the same one-commit repair):
  - `:385` (US-1/S1 journey row) cites `view_state.rs:2803-2813`
    (today: `focused_task`/`break_rule_cursor` field assignments —
    dead) and `view_state.rs:1906` (today: the `close_settings`
    docstring; the fn at `:1910` — dead);
  - `:386` (US-1/S2 row) cites `view_state.rs:2803-2813` (dead).
- Gate baseline, measured this session on THIS tree:
  `scripts/ux-coverage.sh .artifacts/plans/2026-11-14-board-stack-management-ux-plan.md --gate --root .`
  → exit 0, verbatim counts line
  `checks: 86, FOUND: 58, MISSING: 0, AMBIGUOUS: 0, BOUND: 28, INVENTORY-MISS: 0, WAIVED: 0, UNNOMINATED: 0`.
  The gate does not parse the AC/journey prose being edited; the
  counts line must stay byte-identical after the edit.

### 5b. The exact edits (one file:
`.artifacts/plans/2026-11-14-board-stack-management-ux-plan.md`)

1. **`​:135-139`, US-1 AC-2** — replace verbatim:

   ```
     - AC-2: Given an empty buffer, When the flow settles, Then nothing
       dispatches — verified by
       `view_state.rs::an_empty_board_create_buffer_commits_nothing`
       (empty-buffer law, `view_state.rs:1906`).
   ```

   with (correction-note style per the plan's own AC-1 precedent,
   corrected 2026-11-15):

   ```
     - AC-2 (citation corrected 2026-12-21, #2137 — the originally
       cited `an_empty_board_create_buffer_commits_nothing` never
       existed anywhere and the `view_state.rs:1906` anchor rotted;
       line coordinates are deliberately dropped): Given an empty
       buffer, When the flow settles, Then nothing dispatches —
       verified by
       `view_state.rs::commit_edit_with_an_empty_buffer_commits_nothing`
       (the subject-blind, flow-kind-blind empty-buffer law; production
       site `view_state.rs::commit_edit`).
   ```

2. **`:385`, US-1/S1 row** — replace the fragment
   ``(`view_state.rs:2803-2813`, the empty-buffer law `view_state.rs:1906`)``
   with ``(the empty-buffer law
   `view_state.rs::commit_edit_with_an_empty_buffer_commits_nothing`)``.
   The row stays one line (the org/plan table grammar).
3. **`:386`, US-1/S2 row** — replace ``(`view_state.rs:2803-2813`)``
   with ``(`view_state.rs::commit_edit`)``.

### 5c. Verification — and the honest no-pin statement

- Greps (structural, all must hold on the edited tree):
  `grep -rn an_empty_board_create_buffer_commits_nothing .` (excluding
  `.git/`) → zero hits; `grep -n 'view_state.rs:1906\|2803-2813'
  .artifacts/plans/2026-11-14-board-stack-management-ux-plan.md` →
  zero hits; `grep -c 'commit_edit_with_an_empty_buffer_commits_nothing'
  <plan>` → 2; `grep -c 'view_state.rs::commit_edit'` → 1.
- The gate: the §5a command re-run → exit 0 with the counts line
  BYTE-IDENTICAL.
- **No executable pin lands**: the gate does not parse this prose (the
  issue says so), and a new drift gate over plan prose is #2135's
  census-class scope, deliberately not built here. The chunk's pin is
  the greps + the byte-identical gate line, recorded in the commit
  body. (A test asserting plan prose would be a text assertion —
  AGENTS §5 forbids it in Rust tests; the same discipline applies to
  inventing a shell gate for one line.)

### 5d. Commit

`docs(ux-plan): the board-stack plan's AC-2 cites the live empty-buffer law test (#2137)` —
body: the phantom's single occurrence, the never-existed evidence
(`git log -S` shows only the plan's own landing commit `95590214f` —
from the issue, re-verified by the tree-wide grep), the two sibling
dead anchors and their repairs, the name-not-line-number form (the
stale-local-main lesson of §0), the byte-identical gate baseline,
`Closes #2137`.

## 6. Conflicts — sibling lanes in flight

- **The dev-docs lane** (`docs/dev-docs-scripts-batch-2026-12-21`,
  base `18e15a0a2`, PR open) edits `docs/testing_strategy.org` §13
  (#1942/#1934 sub-bullets land near this batch's §4b.4 anchor),
  `AGENTS.md` §8/§10, `docs/agent_dispatch.org` §2, the dispatch
  template, and `ci.yml` (its own new test step). If it lands before
  stage 2's rebase: re-derive the §13, AGENTS §10, and ci.yml anchors
  by quoted text; ci.yml step INSERTION order may shift (insert by
  name-adjacency, not line number).
- **The rust/ui lanes** (`fix/rust-small-batch-2026-12-21`,
  `fix/ui-small-batch-2026-12-21`) touch Rust and Slint only — no file
  of this batch overlaps; note #2137's evidence lives in
  `view_state.rs`, which those lanes may MOVE — the chunk's citations
  are fn names precisely so a moved fn stays findable; re-grep the
  names on the post-rebase tree before committing.
- **In-batch**: none — the three commits touch disjoint files except
  none shared (chunk 1: doctor + its test + ci.yml comment + org §6 +
  planner digest; chunk 2: new tool + new test + ci.yml step + §13 +
  AGENTS §10; chunk 3: the UX plan). ci.yml is touched by chunks 1
  and 2 — comment-only then step-insert, ordered, re-anchor by quoted
  text.
- Worktree paths of sibling lanes are untouched; never another
  worktree, never the main checkout (its local `main` is stale anyway,
  §0), never `main`.

## 7. Accept-list line deltas — expected none (verified)

No chunk touches any file under `crates/` — the only scope the accept
list pins (141 `crates/` rows in `scripts/mutation-accepted.txt`,
290 lines total on this base). The live accept list is never edited in
this batch: the #2055 tool's tests run in fixture repos, and the
dispatcher's real carries happen after stage 3 opens the PR, outside
this batch's stages. No pin coordinate moves. Verified 2026-12-21.

## 8. Out of scope (filed or owned elsewhere)

- **#2135** — the census-class gates (a gate that would have CAUGHT
  the #2137 phantom at authoring time). Not built here (§5c).
- The #2136 **marker/lock protocol** (option (b)) — not recommended;
  if the operator ever wants it, it needs the ruling recorded in §12
  (the teardown-law conflict).
- A `--list` auto-run flag on the carry tool — the tool stays
  cargo-free by design; the dispatcher runs the printed
  `mutants-gate.sh --file <path> --list` hints by hand (a listing, not
  a run — allowed, but not this batch's job).
- Widening `WORKTREE_DOCTOR_GRACE_HOURS`'s default — the 2 h default
  stands (same value as the birth grace); an operator who wants longer
  sessions covered by tooling alone sets the env var; no code change.

## 9. Completion bookkeeping (dispatcher-owned)

- Each commit carries its `Closes #N`; at merge verify all three
  closed: #2136, #2055, #2137.
- Planning-stage comments posted by this session (2026-12-21), one per
  issue: #2136 (the metadata audit + the candidate-fix weighing + the
  locked-teardown git fact; issuecomment-7910344078), #2055 (the tool
  contract distilled from the scratch pair + the symbolic-rev lesson;
  issuecomment-7910350092), #2137 (the two sibling dead anchors at
  `:385`/`:386`, the true-on-base line numbers, the green gate
  baseline; issuecomment-7910350601).
- The plan file itself is UNCOMMITTED in the worktree (this lane is
  read-only by dispatch order); the dispatcher commits it as
  `docs(plan): the dx scripts batch (#2136, #2055, #2137)` before
  dispatching stage 2.
- Deliberately not dispatched: everything in §8.

## 10. Stage-2 implementer prompt

```text
You are the stage-2 IMPLEMENTATION agent for the dx scripts batch (branch
dx/scripts-batch-2026-12-21) in D4id4los/taskboard. Your worktree is
/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-scripts-batch-2026-12-21.
Plan: .artifacts/plans/2026-12-21-dx-scripts-batch-plan.md (chunks = §3 #2136, §4 #2055, §5 #2137, in that commit order).

THE CWD TRAP: the shell's cwd RESETS between commands. EVERY command starts
`cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-scripts-batch-2026-12-21 && …`
— no exceptions. (During planning, commands that skipped this ran against the
STALE main checkout and produced wrong line numbers.)

This is a SCRIPTS/DOCS-ONLY batch. NO local cargo test anywhere:
- the pre-commit hook's gated clippy is the only cargo run in the whole batch;
- CI is the oracle (the coverage trio NEVER runs locally — operator ruling
  2026-12-04);
- never `cargo mutants` (operator ruling 2026-12-16), never
  TASKBOARD_REGEN_GOLDENS=1, never `--no-verify`.
Every cargo-free gate that exists for scripts is run by you:
- bash tests/scripts/worktree-doctor-test.sh        (§3; RED first — case 13 fails before the doctor edit)
- bash tests/scripts/mutation-accepted-carry-test.sh (§4; RED first — fails while the tool does not exist)
- python3 scripts/check-workflows.py                (after EVERY ci.yml edit)
- scripts/stage-digest-check.sh                     (after the digest/org edits)
- scripts/ux-coverage.sh .artifacts/plans/2026-11-14-board-stack-management-ux-plan.md --gate --root .
  (§5; the counts line `checks: 86, FOUND: 58, ...` must stay BYTE-IDENTICAL)
- the other fixture tests once before handoff as tripwires.

First steps: git fetch origin --prune && git rebase origin/main (main has
moved; re-anchor every quoted-text anchor, never a bare line number — the
dev-docs lane edits §13/AGENTS §10/ci.yml and the rust/ui lanes may move
view_state.rs; the #2137 citations are fn names precisely so they survive).
Then implement exactly per the approved plan, TDD where code is involved
(write the failing test first: §3b.3 case 13, then the doctor edit; the
whole carry-test file, then the tool), every commit standalone
(rebase-merge hygiene): one commit per issue in §3d/§4d/§5d order with the
exact subjects given there, each with its Closes #N and body.

Hard rules: never edit the LIVE scripts/mutation-accepted.txt — the carry
tool's tests use fixture repos only; never run scripts/worktree-doctor.sh
(the dispatcher owns it — if the worktree is missing, report and STOP);
scratch under /var/tmp, never the tree; python probes with -B; no sleeps
or wall-clock waits in tests (the doctor-test backdating uses sed on a
reflog line / touch -d, both deterministic); assert typed outcomes — exit
codes, file bytes, decision columns — never error-message text. Anything
over ~3 minutes runs with run_in_background; commit all landed work before
any wait. No push, no PR — shipping is stage 3's last task.

Backlog issues: open/comment on `backlog:` GitHub issues autonomously for
any out-of-scope finding (AGENTS §7 standing authorization) — complete
label set each: queue `backlog`; category labels only from architecture,
refactoring, testing, performance, ui, dx, ci, security, documentation,
bug, enhancement, accessibility, storage, sync, reliability,
observability, scaling, design, chore; exactly one p1/p2/p3; exactly one
effort:low/medium/high; exactly one scope:existing/scope:new; existing
labels only, never create one. Flaky-test observations are comments on
#1888. List the issue numbers in your report.

Report: per-gate results verbatim with exit codes, the RED→GREEN account
per chunk, any deviation from the plan and why.
```

## 11. Stage-3 reviewer prompt

```text
You are the stage-3 REVIEW agent for the dx scripts batch (branch
dx/scripts-batch-2026-12-21). Worktree:
/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-scripts-batch-2026-12-21.
Plan: .artifacts/plans/2026-12-21-dx-scripts-batch-plan.md. You receive the
stage-2 evidence block with your dispatch message; do not re-run a command
it holds unless you doubt a specific result — then name the doubt and re-run
that one thing.

THE CWD TRAP: the shell's cwd RESETS between commands. EVERY command starts
`cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-scripts-batch-2026-12-21 && …`.

Begin by rebasing onto main: git fetch origin --prune, rebase the branch
onto origin/main (drop already-merged duplicates; resolve only real
conflicts), push --force-with-lease if history was rewritten. Then review
the full branch diff versus the post-rebase base against §1–§7 of the plan.
This is a SCRIPTS/DOCS-ONLY batch: NO local cargo test — CI is the oracle;
the pre-commit hook's gated clippy is the only cargo run; never --no-verify;
never cargo mutants. Re-run the cargo-free gates yourself:
bash tests/scripts/worktree-doctor-test.sh;
bash tests/scripts/mutation-accepted-carry-test.sh;
python3 scripts/check-workflows.py; scripts/stage-digest-check.sh;
scripts/ux-coverage.sh .artifacts/plans/2026-11-14-board-stack-management-ux-plan.md
--gate --root . (counts line byte-identical: `checks: 86, FOUND: 58,
MISSING: 0, AMBIGUOUS: 0, BOUND: 28, INVENTORY-MISS: 0, WAIVED: 0,
UNNOMINATED: 0`).

Chunk-specific traps (from the plan's facts — check each):
- §3: the doctor's new signal must NOT widen removal (case 14 REMOVEs an
  aged-registration worktree); the birth-grace behaviour is unchanged
  (existing cases 1–6 green, unmodified); the digest bullet's size cap and
  citation resolve (stage-digest-check green).
- §4: the tool never runs cargo or touches the live accept list; refusals
  leave the file byte-identical; the exit-code table is 0/1/2/64 as
  specified; no error-text assertions in the fixture test; the CI step
  spelling matches the #1675 law (every tests/scripts/*-test.sh in CI).
- §5: the phantom name is gone tree-wide; the two sibling dead anchors at
  :385/:386 are repaired with fn-name citations (NO new line numbers
  embedded in the plan prose); the gate counts line byte-identical; the
  diff touches ONLY that one plan file.
- Whole diff: no golden/sidecar/manifest byte, no crates/ byte, no Rust
  file, accept-list line deltas NONE (§7).

Fix every finding directly on the branch (amend/reword — no
duplicate-subject fixups, never --no-verify; every cargo invocation through
scripts/memory-gate.sh — the hook's clippy is the only expected one).
Your scope ENDS at PR-open: push the branch, open the PR to main with gh,
report the URL — do NOT watch checks, merge, comment on or close issues, or
remove the worktree; the dispatcher owns the CI watch, merge-state
verification, teardown (worktree-doctor is the dispatcher's tool), and
at-merge issue closures.

Backlog issues: open/comment on `backlog:` GitHub issues autonomously for
any out-of-scope finding (AGENTS §7 standing authorization) — complete
label set each: queue `backlog`; category labels only from architecture,
refactoring, testing, performance, ui, dx, ci, security, documentation,
bug, enhancement, accessibility, storage, sync, reliability,
observability, scaling, design, chore; exactly one p1/p2/p3; exactly one
effort:low/medium/high; exactly one scope:existing/scope:new; existing
labels only. Flaky-test observations are comments on #1888. List the issue
numbers in your report.

Report: verdict, findings (functional + diff-shape), what you fixed, PR
URL, the push confirmation. Never merge; never touch main.
```

## 12. Needs a ruling

**None required for this batch as planned.** The recommended #2136 fix
(option (a), the registration-recency grace signal) keeps the doctor's
interface, env vars, and every existing workflow unchanged — no
dispatch-time cost, nothing new for agents or the dispatcher to do
beyond the process rule this batch codifies (which is already today's
operating practice, ordered by the dispatcher's own stage prompts).

Recorded for the operator, NOT planned: option (b) — a lock/marker
liveness protocol — would be a workflow-cost ruling, because git's
native lock survives sweeps (`worktree remove` refuses locked trees)
but AGENTS §8's teardown spelling `git worktree remove --force`
CANNOT remove a locked worktree (git-worktree(1): "specify --force
twice"); adopting it means changing the teardown law (unlock-then-remove
or `--force --force`) and adds a crashed-agent lock leak. The planned
option (a) dominates it on every axis here: same KEEP safety for the
live class, automatic expiry for the abandoned class, zero workflow
change. The grace default stays 2 h (one env var if the operator ever
wants longer tooling-only coverage).
