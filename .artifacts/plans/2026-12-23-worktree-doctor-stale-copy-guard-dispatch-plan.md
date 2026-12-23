# Worktree Doctor Stale-Copy Guard — Dispatch Plan (chunk #2286)

- **Date**: 2026-12-23
- **Kind**: dispatch plan — three-stage agent prompts (planning →
  implementation → review) for the ONE chunk of #2286: make a stale
  on-disk copy of `scripts/worktree-doctor.sh` fail safe (report-only
  sweep) and point every "run the doctor" instruction at a
  current copy. No Rust, no code beyond shell + its fixture test +
  agent-facing docs. No code in this commit beyond the plan file.
- **Origin**: https://github.com/D4id4los/taskboard/issues/2286 (the
  whole body is the accepted problem statement; its three "suggested
  directions" are measured in §5 below). Neighbours: #1185 (the
  branch-birth grace, landed) and #2136 (the registration grace,
  landed 2026-12-21) — both closed; #2286 is their deployment-gap
  sequel. The dispatcher's interim (2026-12-23 night: lane creation
  runs `origin/main`'s doctor copy with `WORKTREE_DOCTOR_ROOT` anchored
  at the main checkout; stage agents told never to run a script from
  the main checkout) is already in force and is the operational seed of
  option B.
- **Status**: READY — nothing upstream gates this chunk; it is
  internal-only (developer hygiene script + fixture test + docs;
  nothing a user of the app can see). Deliberately **not** dispatched
  here: any rework of the grace windows themselves (#1185/#2136 are
  landed and pinned), the `#2136 case` test pin the issue suggests
  (direction 3) — **already present on origin/main** as fixture cases
  13–14 (`tests/scripts/worktree-doctor-test.sh:378-430`); this chunk
  only has to keep them green.

## 0. Measured facts (all re-measured tonight, 2026-12-23)

Stale copy = the main checkout's on-disk `scripts/worktree-doctor.sh`
at HEAD `a33b4aaa4` (2026-12-19), extracted read-only with
`git -C /home/viktoria/src/taskboard show HEAD:scripts/worktree-doctor.sh`
to `/var/tmp/tb-2286-stale-doctor.sh` (never executed). Current copy =
the lane's `scripts/worktree-doctor.sh` at `origin/main` =
`3b94713b5` (2026-12-23 05:30). Stale = 535 lines; current = 562.

**F1 — the only behavioural difference is the missing #2136 grace.**
`diff` shows 33 changed lines (11 removed + 22 added) in exactly three
hunks: (i) the header's known-limitation paragraph gains the
registration-grace sentence; (ii) the `WORKTREE_DOCTOR_GRACE_HOURS`
env-override doc line; (iii) the 22-line code block (current
`scripts/worktree-doctor.sh:213-234`) that emits
`KEEP   (registered recently)`. Nothing else differs — scrub, target-dir
eviction, floor checks and both grace windows are byte-identical.

**F2 — the 04:47 removal, precisely.** The removed lane
(`refactor/atlas-goldens-dir-helper-2026-12-23`, #2274) was created
07 minutes earlier, zero commits, clean tree, based on `e7c9c9f4b`
(author date the day before). The branch-birth oracle
(`git log -g --format=%at`, current `scripts/worktree-doctor.sh:205`)
therefore read as aged; origin/main had moved past the lane's base; the
stale copy has no registration signal (F1), so nothing fired KEEP and
`git worktree remove` ran (stale copy line 218; current line 245).
Cases 13–14 of the fixture pin exactly this shape as KEEP on the
current copy — the gap was purely deployment (the wrong copy ran).

**F3 — the doctor already fetches.** Both copies run
`git -C "$ROOT" fetch origin --prune --quiet` (stale line 123, current
line 128); fetch failure is contained (one `WARN`, execution
continues). After that fetch, comparing the running copy's bytes with
`git show origin/main:scripts/worktree-doctor.sh` is a local
object-store read (~20 KB blob), no network. Failure modes: (a) fetch
fails but the `origin/main` ref exists → the comparison uses the last
fetched blob — a copy differing from it is not provably current →
report-only is the correct posture; (b) `origin/main` unresolvable
(fresh clone, no network) or the blob absent (renamed upstream) → same
fail-closed posture, which is exactly the #1185 "unresolvable
origin/main" shape the sweep already takes
(`scripts/worktree-doctor.sh:148-152` and the per-worktree
`KEEP (origin/main unresolvable — report-only)` at line 180).

**F4 — what can stay live under a stale-copy guard.** Only the Step-1
worktree-removal sweep reasons from predicates whose correctness depends
on the running copy's version. The coverage-tree scrub, the per-branch
target-dir eviction and all four floor exits (checkout disk free,
`MemAvailable`, tmpfs `/tmp`, target-dir filesystem floor) decide from
the freshly fetched `origin/main`, `/proc/meminfo`, `df`, `du` — none
of it derived from the script's bytes. Suppressing the floors on a
stale copy would flip resource safety fail-open (worktrees created into
a starved box); suppressing eviction would turn a budget breach the
doctor could self-heal into a hard nonzero stop. So the guard gates
**the sweep only**; everything else stays live.

**F5 — invocation sites and instruction sources** (what points agents
at the stale copy): `AGENTS.md:356` ("Any agent creating (or recreating)
a worktree first runs `scripts/worktree-doctor.sh` from the main
checkout"); the doctor's own usage line
(`scripts/worktree-doctor.sh:5-7`, "from the main checkout, or set
WORKTREE_DOCTOR_ROOT"); the planner digest's doctor-sweep mention
(`.artifacts/templates/stage-digests/planner.md:15`, context only);
`docs/agent_dispatch.org:272-274` (grace-window context, worth one
clause). `scripts/memory-gate.sh:95,457` only align floor constants —
no change. CI runs the fixture test (`.github/workflows/ci.yml:204`,
step "Worktree Doctor Fixture Test") but never the doctor; no git hook
invokes it (grep over `.githooks/` is empty).

**F6 — the fixture harness.** `tests/scripts/worktree-doctor-test.sh`
(430 lines, 14 cases, all green on origin/main) builds a throwaway temp
repo, fakes the fetched tip with `git update-ref
refs/remotes/origin/main` (line 42), and `run_doctor()` (lines 48–55)
always executes **the checkout's own copy** (`bash "$doctor"`) with
`WORKTREE_DOCTOR_ROOT` aimed at the fixture repo and floors zeroed.
Simulating "the on-disk copy differs from origin/main's" is therefore
direct: make the fixture's fetched tip carry a *different* doctor blob
(and, for the existing cases to keep passing under the guard, carry
*identical* bytes by default — today the fixture's `origin/main` has no
doctor file at all, so an always-on fail-closed guard would break every
REMOVE/EVICT case: 2, 8, 9, 10, 14).

**F7 — constraint set for the design.** The guard needs no env opt-out
(a disable switch would reopen the hole; the tests drive both paths
through fixture bytes instead, the same way cases 13–14 drive the grace
through `WORKTREE_DOCTOR_GRACE_HOURS`). Byte comparison, not commit
ancestry: an agent lane branched days ago whose doctor file is
unchanged upstream must NOT trip the guard, and bytes are exactly the
signal that gets this right. The interim spelling (run a fetched-tip
worktree's copy with `WORKTREE_DOCTOR_ROOT` at the main checkout)
passes the guard naturally: `$ROOT`'s fetched `origin/main` blob equals
that copy's bytes.

## 1. Chunks & ordering

| Chunk | Origin slice | Branch | Covers | UX coverage | Size |
|---|---|---|---|---|---|
| 1 | #2286 directions 1+2 (direction 3 already landed) | `dx/worktree-doctor-stale-copy-guard-2026-12-23` | `scripts/worktree-doctor.sh` (guard + docs hunks), `tests/scripts/worktree-doctor-test.sh` (cases 15–16 + fixture-byte amendment), `AGENTS.md`/`docs/agent_dispatch.org`/digests/CI-comment spelling amendments | n/a — no user-visible surface | S/M |

**Dependency graph**: single chunk, no ordering constraints. Branch
already exists off fetched `origin/main` `3b94713b5` (the dispatcher
created the lane); the PR targets `main` alone, nothing stacked.

**Dispatch mechanics**: one agent session per prompt (1.2 → 1.3) in the
existing worktree
`/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-worktree-doctor-stale-copy-guard-2026-12-23`.
Agents never create worktrees (the dispatcher does); a vanished
worktree is a STOP-and-report, not a recreation (dispatcher rules). If
the branch's PR has landed and a resume round is needed, the dispatcher
re-lanes as `<branch>-v2` off the fetched `origin/main` (AGENTS §8,
#415). The dispatcher verifies each stage's landed state before
dispatching the next, owns the CI watch, teardown and at-merge issue
closures; a stage-3 agent's scope ends at PR-open (AGENTS §7
sub-agent dispatch discipline, 2026-11-16).

**Shared execution model** (binding for every stage, restated in both
prompts): long commands (>~5 min or >~600 s silent) run backgrounded
with useful work between polls, and all landed work is committed BEFORE
any wait; when the gate lock is contended and no useful work remains,
commit, report "gate deferred: lock held by <holder>", end the stage.
Every cargo invocation routes through `scripts/memory-gate.sh` (the
pre-commit hook's clippy step already does); `scripts/run-quality-gates.sh`
only in argument form. Before any commit:
`grep MemAvailable /proc/meminfo` ≥ 16000000 kB (poll with a background
until-loop; no foreground sleeps ≥ 25 s). Never `--no-verify`. No
`cargo mutants` anywhere (operator ruling 2026-12-16). Out-of-scope
findings become `backlog:` issues the moment they are found (AGENTS §7
standing authorization) — "no push" never means "no issues". Stop only
background commands you started, by task id or PID, never by command
pattern. Your last message before you stop IS your report.

## 2. Chunk 1 — the guard + the spelling (`dx/worktree-doctor-stale-copy-guard-2026-12-23`)

- **Covers** (normative):
  1. `scripts/worktree-doctor.sh` — after the fetch (line 128) and the
     `origin_main` resolution (lines 148–152), detect staleness of the
     RUNNING copy: canonicalise the script's own path
     (`cd "$(dirname "$0")" && pwd -P` — the #1425 pwd-P discipline),
     read `git -C "$ROOT" show 'origin/main:scripts/worktree-doctor.sh'`
     and `cmp` it against the running file. Guard trips on: blob
     unresolvable, or bytes differ. No env override, fail closed.
  2. Guard posture (F4): when tripped, print one `WARN` notice naming
     the up-to-date spelling (current copy via `WORKTREE_DOCTOR_ROOT`
     anchored at the main checkout — the same spelling the docs below
     prescribe), and make the sweep report-only: every worktree entry
     that would otherwise reach the removal decision instead emits a
     `KEEP` row with a distinct reason marker (house style: the
     decision column is the script's typed-outcome vocabulary, cf.
     `(registered recently)` at line 230, `(origin/main unresolvable —
     report-only)` at line 180). The removal call must be unreachable
     while tripped. Scrub, target-dir eviction, budget enforcement and
     all floor exits stay live and unchanged.
  3. Header + usage-line + env-override docs inside the script gain the
     stale-copy paragraph (what trips, what stays live, the notice).
  4. `tests/scripts/worktree-doctor-test.sh` — per §3.
  5. Spelling amendments (docs): `AGENTS.md:356` and the doctor's
     usage line state the safe spelling — run a **current** copy
     (`origin/main`'s, e.g. from any worktree at the fetched tip, or a
     fresh `git show origin/main:scripts/worktree-doctor.sh >` into a
     temp path) with `WORKTREE_DOCTOR_ROOT` anchored at the main
     checkout; running the main checkout's on-disk copy is deprecated.
     One clause in `docs/agent_dispatch.org` (the §"the rule, not the
     backstop" bullet at line 272) and one in the planner digest
     (`.artifacts/templates/stage-digests/planner.md:15` context);
     the CI step comment (`.github/workflows/ci.yml:197-203`) gains the
     stale-copy row mention so the comment stays accurate.
- **Explicit non-goals**: no change to grace windows, budgets, floors,
  eviction order, or any Rust/test outside the named files; no env
  opt-out for the guard; no UX journey plan (internal-only chunk, no
  surface delta); no dispatcher-side tooling changes (its interim
  already operates option B); no #1185/#2136 rework.
- **Acceptance** (stage 3 reviews against this list):
  - [ ] Fixture 16/16 green locally: cases 1–14 unchanged and green;
        new case 15 (stale-copy lane kept, report-only, marker row);
        new case 16 (unresolvable blob → report-only KEEP); RED→GREEN
        evidence quoted in the commit body.
  - [ ] `bash -n scripts/worktree-doctor.sh tests/scripts/worktree-doctor-test.sh`
        clean; CI's pinned ShellCheck clean (info-level findings fail).
  - [ ] The guard never enables a removal: the only decision-column
        delta versus origin/main's doctor is additional KEEP rows.
  - [ ] Docs say exactly one spelling everywhere they mention running
        the doctor (grep `worktree-doctor` across `AGENTS.md`,
        `docs/`, `.artifacts/templates/stage-digests/` — no stale
        "run it from the main checkout" instruction survives).
  - [ ] No `.rs` touched (so the SonarCloud duplication gate cannot
        fire: only `.rs` is analysed); pre-commit hooks green.

## 3. Test catalogue (TDD; the fixture is the only test layer needed)

Existing layer: `tests/scripts/worktree-doctor-test.sh`, typed outcomes
only (KEEP/REMOVE/EVICT row prefixes; decision-column markers, cf. the
`(registered recently)` grep at line 409). No sleeps; ages are stamped
deterministically (`GIT_AUTHOR_DATE` seed, `touch -d` on the admin
gitdir). No wall-clock assertions.

- **T0 (fixture-byte amendment, pre-guard, keeps 1–14 green)**: build
  the fixture's fetched-tip commit with a byte-identical copy of the
  running doctor (`cp "$doctor" scripts/worktree-doctor.sh; git add;
  commit` before `git update-ref refs/remotes/origin/main`). Without
  the guard this file is inert (all 14 cases stay green — verify); with
  the guard it makes the default path "current copy" so cases 2, 8, 9,
  10 and 14 keep their REMOVE/EVICT outcomes (F6).
- **T1 — RED first, case 15 "stale copy → report-only sweep"**: a
  second mini fixture repo (the file already has a two-repo precedent:
  `$trepo` at line 196) whose `origin/main` carries a *modified* doctor
  blob (e.g. the running copy plus one comment line); register a
  commit-less, clean worktree off the aged seed (the case-13 recipe,
  lines 388–396). Assert: the lane's decision row is `^KEEP`, carries
  the stale-copy marker, and the directory survives; assert
  structurally that a `WARN` line was emitted (presence, not prose —
  the no-text-assertion rule; the decision-column marker is the
  fixture's established typed vocabulary). RED on the current tree
  (today the sweep removes the lane — F2), GREEN after the guard.
- **T2 — case 16 "blob unresolvable → report-only"**: in the same mini
  repo, point `origin/main` at a commit with no doctor file (the
  renamed/absent mode of F3). Same assertions as T1 (KEEP + marker +
  dir survives). RED today (removal proceeds), GREEN after.
- **T3 — the guard does not over-fire (implicit in T0)**: cases 2 and
  14 still REMOVE with byte-identical copies — the existing assertions,
  unchanged, prove the guard passes a current copy.
- **T4 — the #2136 pin (already landed, keep green)**: cases 13–14
  (`tests/scripts/worktree-doctor-test.sh:378-430`) pin
  registered-recently → KEEP with aged birth, aged registration →
  REMOVE. This chunk must not weaken them; they run under T0's
  byte-identical amendment.
- **Gates**: `bash -n` on both changed scripts; CI's pinned ShellCheck
  spelling verbatim —
  `uvx --from 'shellcheck-py==0.11.0.1' shellcheck -x scripts/*.sh tests/scripts/*.sh .githooks/*`
  (quote `shellcheck --version` → `version: 0.11.0`; info-level
  findings fail CI — the SC2030/SC2031 export-in-subshell trap). The
  fixture run itself is seconds — foreground is fine; it is not cargo,
  so no memory-gate routing (the gate is for cargo; the hook's clippy
  routes itself).

## 4. Spelling & docs amendments (the complete list)

| Site | Today | After |
|---|---|---|
| `AGENTS.md:356` | "first runs `scripts/worktree-doctor.sh` from the main checkout" | "first runs a **current** copy of `scripts/worktree-doctor.sh` (a worktree at the fetched `origin/main`, or `git show origin/main:scripts/worktree-doctor.sh` written to a temp path) with `WORKTREE_DOCTOR_ROOT` anchored at the main checkout; the main checkout's on-disk copy may be stale" |
| `scripts/worktree-doctor.sh:5-7` (usage) + header | "from the main checkout, or set WORKTREE_DOCTOR_ROOT" | the usage line gains the current-copy spelling (§2 item 3's normative wording — the review sharpened stage 2's keep-as-is reading), plus the header notice paragraph |
| `docs/agent_dispatch.org:272-274` | grace window "is the backstop, not the rule" | one clause: so is the stale-copy guard — run a current copy |
| `.artifacts/templates/stage-digests/planner.md:15` | "the doctor sweep" context | one clause: current-copy spelling (stage agents also carry the dispatcher's never-run-a-main-checkout-script rule) |
| `.artifacts/templates/dispatch-plan.md:81-85` (Dispatch mechanics) | "runs `scripts/worktree-doctor.sh` from the main checkout first" | the safe spelling — found by stage-3 review; the template is copied into every future dispatch plan and restated into stage prompts |
| `.github/workflows/ci.yml:197-203` | step comment lists grace rows | gains the stale-copy rows so the comment matches the fixture |

`scripts/memory-gate.sh:95,457` (floor-constant comments) and
`docs/agent_dispatch.org:163` (bench-worktree layout) need no change.

## 5. Needs a ruling

Always present per the dispatcher rules. **Does a user see it: no** —
every touched file is a developer hygiene script, its fixture test, and
agent-facing docs; nothing in the shipped app changes. **Does any
option change what CI or a hook REJECTS, or what the doctor removes by
itself: no** — CI already runs this fixture test (the step only gains
rows); hooks are untouched; and the guard's only possible effect on a
removal decision is to turn a REMOVE into a KEEP (report-only). Under
the operator's standing authorisation (2026-12-23, internal-only
chunks) the dispatcher may take the recommended option and record it on
the issue.

| Option | What | Would it have saved the 04:47 lane? | Cost / risk |
|---|---|---|---|
| **A** | Guard in the doctor (report-only sweep when the running copy is not byte-identical to `origin/main`'s; notice names the spelling; floors/eviction stay live per F4) | **No** — the copy that ran at 04:47 predates the guard (283 commits stale), so nothing would have fired; A only fail-safes *future* stale copies that carry it | ~40 script lines + ~80 test lines + doc hunks; risk: false trips only cost sweep coverage (fail closed, notice names the remedy) |
| **B** | Docs only (the §4 spelling everywhere) | **Yes, if followed** — the dispatcher would have run a current copy; its interim already enforces this operationally | docs-only; risk: instruction drift — docs rot back to muscle memory, no in-band protection |
| **C** | Both (A + B) | **Yes** — B prevents stale copies being run at all; A makes every post-landing stale copy fail safe instead of removing | sum of A and B; no interaction risk |

**Recommendation: C.** A and B are complements, not alternatives: B
fixes the root cause (the instruction points every agent at the copy
most likely to be stale), A buys the fail-safe for the copies that will
inevitably be stale again. Direction 3 of the issue needs no ruling —
it is already landed (cases 13–14, `tests/scripts/worktree-doctor-test.sh:378-430`).

## 6. Paste-ready stage prompts

**Prompt 1.1 (planning)** — executed; this document is its deliverable
(commit `docs(plan): … (#2286)` on the lane branch, hooks on).

**Prompt 1.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk #2286 ("worktree
doctor stale-copy guard") in the taskboard repo.

Where you work: /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-worktree-doctor-stale-copy-guard-2026-12-23
on branch dx/worktree-doctor-stale-copy-guard-2026-12-23 (created from
fetched origin/main 3b94713b5). THE CWD TRAP: your shell resets cwd on
EVERY command — start every command with `cd <that worktree> && `. The
dispatcher created your worktree; if it is missing, STOP and report —
never recreate it. Check `git rev-parse --abbrev-ref HEAD` and
`git status --short` before touching anything. NEVER read or measure
code in /home/viktoria/src/taskboard (its main is stale) and NEVER run
any script from there; read its doctor copy only via
`git -C /home/viktoria/src/taskboard show HEAD:scripts/worktree-doctor.sh`
(read-only, never executed). Work only in your worktree; scratch files
under /var/tmp.

Read first, in order: /var/tmp/tbdisp-verify/AGENT-RULES.md (binding),
.artifacts/templates/stage-digests/implementer.md, AGENTS.md,
docs/agent_dispatch.org, then the stage-1 plan
.artifacts/plans/2026-12-23-worktree-doctor-stale-copy-guard-dispatch-plan.md
(§0 facts, §2 design, §3 test catalogue, §4 spelling amendments are
normative; deviations need a recorded reason in your report).

Implement exactly per the plan, TDD:
1. T0 — fixture-byte amendment (plan §3 T0): fetched-tip commit carries
   a byte-identical doctor copy; run
   `bash tests/scripts/worktree-doctor-test.sh` and confirm 14/14 green
   unchanged BEFORE the guard exists.
2. T1+T2 RED — add cases 15 and 16 (plan §3); run the fixture and
   record the RED output (case 15/16 fail with a REMOVE row on today's
   tree). A failing new test may be a production bug — here it is the
   planned gap; record both readings.
3. GREEN — implement the guard per plan §2 (staleness detect, WARN
   notice, report-only sweep with a distinct KEEP marker, floors/
   eviction/scrub untouched, no env opt-out), plus the script's header/
   usage doc hunks. Fixture must go 16/16.
4. Spelling amendments per plan §4 (AGENTS.md, agent_dispatch.org,
   planner digest, ci.yml step comment).
5. Gates: `bash -n scripts/worktree-doctor.sh
   tests/scripts/worktree-doctor-test.sh`; then CI's pinned ShellCheck
   spelling EXACTLY:
   `uvx --from 'shellcheck-py==0.11.0.1' shellcheck -x scripts/*.sh tests/scripts/*.sh .githooks/*`
   — quote `shellcheck --version` (must print `version: 0.11.0`);
   info-level findings fail CI (SC2030/SC2031 on export inside
   `( ... )` groups). Re-run the full fixture after every script edit.
6. Commit hygiene: every commit standalone with
   `<type>(<module>): <short-desc> (#2286)` plus a body quoting the
   RED and GREEN fixture runs. NEVER `--no-verify`. Before each commit
   `grep MemAvailable /proc/meminfo` must be >= 16000000 kB — poll with
   a background until-loop, no foreground sleeps >= 25 s. The
   pre-commit hook's clippy routes through scripts/memory-gate.sh
   automatically; EVERY cargo invocation goes through
   `scripts/memory-gate.sh <command>` (never bare cargo);
   `scripts/run-quality-gates.sh` only in argument form; the full
   workspace suite never runs in your stage (the dispatcher owns it).
   Long commands (>~5 min or >~600 s silent) run backgrounded with
   useful work between polls; commit all landed work BEFORE any wait;
   if the gate lock is contended and no useful work remains, commit,
   report "gate deferred: lock held by <holder>", end the stage.
7. SonarCloud: this chunk touches no .rs files, so the duplication gate
   (which analyses only .rs) cannot fire; run no dupscan.
8. No push, no PR — shipping is stage 3's task. Never merge; never
   touch main. No `cargo mutants` (operator ruling 2026-12-16).
9. Backlog duty: the moment you find out-of-scope work, search first
   (`gh issue list --repo D4id4los/taskboard --search "<keywords>"
   --state all --limit 20`), then comment on the existing issue or file
   a `backlog:` one (full label set at filing, existing labels only);
   report the numbers.
10. Background hygiene: stop only background commands YOU started, by
    task id or PID — never kill by command pattern (`tbdisp-*`
    processes are the dispatcher's). Never print `$SONAR_TOKEN`.

Your LAST message before you stop IS your report: per-gate results,
RED/GREEN evidence, the 16/16 line, ShellCheck version + result, every
deviation from the plan with its reason, issues filed or commented.
```

**Prompt 1.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk #2286 ("worktree doctor
stale-copy guard", branch dx/worktree-doctor-stale-copy-guard-2026-12-23).

Where you work: /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-worktree-doctor-stale-copy-guard-2026-12-23
(recreate nothing; if missing, STOP and report). THE CWD TRAP: start
every command with `cd <that worktree> && `. NEVER read or measure code
in /home/viktoria/src/taskboard; never run any script from there (the
one allowed read: `git -C /home/viktoria/src/taskboard show
HEAD:scripts/worktree-doctor.sh`). Scratch under /var/tmp.

1. Read AGENTS.md, .artifacts/templates/stage-digests/reviewer.md, and
   the stage-1 plan
   .artifacts/plans/2026-12-23-worktree-doctor-stale-copy-guard-dispatch-plan.md
   (the code-quality mandate below applies to you).
2. Begin by rebasing onto main: `git fetch origin --prune`, rebase the
   branch onto origin/main (AGENTS §8 rebase dance; drop already-merged
   duplicates; resolve only real conflicts), push `--force-with-lease`
   if history was rewritten. Then review the FULL branch diff versus
   the POST-rebase base (three-dot discipline:
   `git diff origin/main...HEAD`).
3. Functional focus — this chunk's specific traps: (a) the guard must
   be fail closed in every failure mode (blob unresolvable, fetch
   failed, renamed upstream) and have NO env opt-out; (b) the ONLY
   decision-column delta versus origin/main's doctor is additional KEEP
   rows — diff the branch's doctor against
   `git show origin/main:scripts/worktree-doctor.sh` and verify no
   removal path is reachable while tripped; (c) floors, tmpfs ceiling,
   coverage scrub and target-dir eviction are byte-unchanged in
   behaviour (plan §0 F4); (d) cases 13–14 (#2136's pin) and 2 (aged
   REMOVE) are NOT weakened; (e) every doc that mentions running the
   doctor carries the ONE safe spelling (plan §4 table — grep
   `worktree-doctor` across AGENTS.md, docs/, .artifacts/templates/
   stage-digests/); (f) no .rs touched; no text assertions beyond the
   fixture's established decision-column markers.
4. Code-quality mandate: beyond functional review, evaluate (a) code
   quality: naming, comment discipline (comments state constraints, not
   narration), no dead code or speculative generality, test quality per
   AGENTS §5; (b) the Single Responsibility Principle: the guard lives
   in the doctor, the spelling lives in the docs, the fixture tests
   behaviour — no boundary blur; (c) a single level of abstraction per
   function body. Findings are fixed on the branch (amend/reword — no
   duplicate-subject fixups; every commit still stands alone).
5. Re-run every gate that applies yourself: `bash -n` on both scripts;
   the full fixture `bash tests/scripts/worktree-doctor-test.sh`
   (16/16); CI's pinned ShellCheck spelling EXACTLY:
   `uvx --from 'shellcheck-py==0.11.0.1' shellcheck -x scripts/*.sh tests/scripts/*.sh .githooks/*`
   quoting `shellcheck --version` (`version: 0.11.0`). Any failure is a
   finding. These are not cargo — no gate routing needed; but EVERY
   cargo invocation (including the pre-commit hook's clippy) routes
   through `scripts/memory-gate.sh`, never bare cargo, never
   `--no-verify`; before each commit check
   `grep MemAvailable /proc/meminfo` >= 16000000 kB (background
   until-loop poll, no foreground sleeps >= 25 s). Long commands
   backgrounded with useful work between polls; commit landed work
   BEFORE any wait; gate-deferral rule as in the stage-2 prompt.
6. Ship — your scope ENDS at PR-open: push the branch, open the PR to
   main with `gh`, body summarising the guard + spelling + RED/GREEN
   evidence, `Closes #2286` (that number ONLY — name #1185/#2136 as
   "related, untouched by this PR" without a close keyword), and
   report the URL. Do NOT watch CI, do NOT tear down the worktree, do
   NOT close issues: the dispatcher owns the CI watch, teardown and
   at-merge closures. Never merge; never touch main.
7. Backlog duty and background hygiene as in the stage-2 prompt (search
   first; never kill by pattern; never print `$SONAR_TOKEN`).

Your LAST message before you stop IS your report: verdict, findings
(functional + mandate), what you fixed, PR URL. Never merge; never
touch main.
```

## 7. Completion bookkeeping & merge class

- The PR's `Closes #2286` archives the issue at merge (closing is the
  archive; nothing to annotate beyond it). #1185 and #2136 stay closed
  and untouched. The dispatcher repoints the issue comment's plan link
  from the branch copy to `main` after the merge.
- **Deliberately not dispatched here**: nothing. Direction 3 of the
  issue is already landed (§0 F2); the dispatcher's interim tooling is
  already in force and needs no chunk.
- **Merge class**: on green — single PR, required checks green,
  `mergeStateStatus CLEAN`, user merges on GitHub. Nothing stacked.
