# Mutation lane red streak (#1850) — diagnosis and resolution plan

- **Date:** 2026-12-24
- **Kind:** diagnosis plan (planning round; records + CI logs only, nothing
  implemented) with ONE optional dispatchable CI chunk, gated on a ruling.
- **Issue:** #1850 (`backlog: scheduled lane mutation-testing.yml red (streak)`).
  Sibling triage issue: #1993. The two must not duplicate work — §6.
- **Branch:** `ci/mutation-lane-streak-diagnosis-2026-12-24`, base `origin/main`
  = 70f0b9340. Worktree:
  `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-ci-mutation-lane-streak-diagnosis-2026-12-24`.
- **Method:** `gh run list` / `gh run view` / `gh api` (read-only) for the 11
  runs of the streak, full job records (2 API pages per run — the Jobs list
  endpoint caps `per_page` at 100; single-page reads under-report 106-job runs
  by 6) and 24 failed/cancelled job logs (saved under `/var/tmp/tbdisp-1850-plan/`,
  never in the tree); `git blame` / `git log` for coordinates; no cargo, no
  workflow triggers.
- **Status:** READY for the no-code resolution path (§5 Chunk A + Chunk C).
  Chunk B (CI re-slice) is dispatchable ONLY after the operator ruling (§8 Q3).

## 1. Measured premises

Every number below was read from the cited run record, job log, or file at the
cited commit. All runs are `D4id4los/taskboard` Actions runs of
`.github/workflows/mutation-testing.yml` unless stated.

### 1.1 The lane's mechanics, as written

- Triggers: weekly Monday cron 04:00 UTC = **delta** sweep;
  1st-of-month cron 04:00 UTC = **complete** sweep; `workflow_dispatch` with a
  `scope` choice defaulting to delta
  (`.github/workflows/mutation-testing.yml:68-80`). Scope resolution at
  `:114-142` (dispatch input wins; no baseline ref ⇒ first run falls back to
  complete).
- Concurrency group `github.workflow-github.ref`, `cancel-in-progress: true`
  (`:82-84`): a newer run on `main` cancels an in-flight one — observed twice
  (§2, runs 49372786375 and the 2026-10/11 scheduled cancels).
- Shard matrix: 11 families / **104 shards** total
  (`:263-274`, count from the SPECS rows: 12+18+1+31+1+1+2+3+3+32). Gate
  column: `enforce` = a NEW survivor fails the shard; `measure` = the #1589
  first-sweep measurement window, survivors reported, never gating
  (`:145-153`). Enforced families: domain-behavioural (12), domain-data (18),
  state (1), ui-pure (31), app-commands (1). Measure families: sync-files (1),
  storage-sqlite (2), sync-files-nextcloud (3), sync-nextcloud (3), app-core
  (32).
- Per-job cap: `timeout-minutes: 240` (`:334`). The cap is a recorded
  sizing decision: "The cap is NOT raised (240 min per shard)" (`:13`),
  slices sized with a 15 % headroom bar (`:154-163`).
- cargo-mutants pinned 27.1.0 (`:373`); exit-code contract handled in-step,
  exit 3 (timeouts) is a **non-infra warning outcome** since 5a13dc1b9
  (`ci(mutation): treat timeout-only shards as a distinct non-infra outcome
  (#1717)`, commit dated 2026-12-01 14:54 +0100) — timeout-only shards go
  green, survivors still gate (`:495-524`).
- Accepted-baseline check: `scripts/mutation-accepted-check.sh` byte-matches
  `mutants.out/missed.txt` against `scripts/mutation-accepted.txt` (141
  entries across 16 files, measured 2026-12-24 at 70f0b9340); a survivor ON
  the list is an accepted report outcome, OFF it fails the shard loudly via
  the `Enforce the accepted baseline` step (`:536-618`). Nothing is ever
  added to the list by the workflow itself (`:27-30`); real gaps are never
  accepted (`:19-21`, accepted-list header).
- Swept markers + finalize: every shard that ran to completion uploads a
  per-shard `swept-<spec>-<k>of<n>.txt` marker (`:555-589`) — including
  shards red on survivors; finalize (complete scope, `refs/heads/main`,
  `!cancelled()`) pushes `refs/mutation-baseline/main` **only** when the
  marker count equals the shard count (`:651-703`, refusal at `:685-695`).
  A cap kill, infra failure, or cancellation produces no marker and the
  baseline refuses to move (`:58-66`).
- The weekly delta = `cargo mutants --in-diff delta.diff` over
  `git diff refs/mutation-baseline/main HEAD` (`:128-141`, `:375-412`,
  `:476-478`).
- lane-watch verdict: `scripts/lane-watch.sh:22` — `streak` = ≥2 consecutive
  **scheduled** runs not `success` (short cancels skipped,
  cap-shaped cancels classified `timeout-shape`; `:99-122`). The verdict
  "red streak" therefore means: genuine scheduled-run failures, not cap-shaped
  cancels.

### 1.2 The streak, run by run (job records: 2 API pages per run)

Last success anywhere: **46221455515** (2026-11-29 03:40 UTC, workflow_dispatch,
b3e14c568) — the last complete sweep that finished green.

| Run | Created (UTC) | Event | Scope | HEAD | Mutant shards | Red cause (from logs) |
|---|---|---|---|---|---|---|
| 50792123881 | 12-21 11:37 | schedule (weekly) | delta | 1cf65246a | 98 green, **2 red** | domain-data 12/18 + 14/18: 1 NEW survivor each (§3a) |
| 50515200464 | 12-19 17:07 | dispatch | complete | 0965f73fb | 96 green, 8 red | 5 enforced shards: 11 NEW survivors (§3a); app-core 29/30/32 runner-shutdown kills; finalize refused 101/104 |
| 50426009536 | 12-19 01:33 | dispatch | complete | bc474a9d5 | 100 green, 3 red, 1 cancelled | **all enforced shards green**; app-core 29/30/32 shutdown kills; ui-pure 16/31 cap-killed 4h00m41s; finalize refused 100/104 |
| 50204138900 | 12-18 01:47 | dispatch | complete | fe2aaa0c6 | 96 green, 6 red, 1 cancelled | state 1/1 (2 survivors + 5 timeouts), ui-pure 23/31 (1), app-pdf 1/1 (3); app-core 29/30/32 shutdown; ui-pure 13/31 cap-killed 4h00m23s; finalize refused 100/104 |
| 49837802860 | 12-16 15:49 | dispatch | complete | ec7afbe24 | 76 green, 17 red, 1 cancelled | 36 NEW enforced survivors (#1993's list); app-core 20/21/22 cap-killed at 22 slices; ui-pure 13/31 cap-killed 4h00m20s; finalize refused 93/94 |
| 49386309249 | 12-14 20:33 | schedule (weekly) | delta | 190caefb2 | 51 green, 16 red | survivors: domain-behavioural ×3, domain-data ×3, ui-pure ×10 shards |
| 49372786375 | 12-14 19:27 | dispatch | complete | 190caefb2 | 50 green, 14 red, 4 cancelled | same survivor set; run **cancelled by the 20:33 scheduled run** (concurrency supersede) |
| 47847284899 | 12-07 14:53 | schedule (weekly) | delta | ad268b9aa | 50 green, 14 red | survivors: domain-behavioural ×3, domain-data ×1, ui-pure ×10 |
| 46758023495 | 12-01 22:16 | schedule (monthly) | complete | 7e7f96188 | 38 green, 27 red | survivors; all 63 shards swept → **finalize SUCCEEDED — baseline advanced to 7e7f96188** (the last advance) |
| 46679934700 | 12-01 15:30 | dispatch | complete | 32fbb5b4e | 44 green, 21 red | survivors; all 63 swept → finalize succeeded → baseline 32fbb5b4e |
| 46445588268 | 11-30 15:02 | schedule (weekly) | delta | 9333968a7 | 58 green, 6 red | `undo.rs:1501/1519 plan_undo`, `presentation.rs:613 board_archive_caption`, state 1/1 exit-3 timeouts ×2 (pre-#1717) |

(At 12-01 the lane had 63 shards — 5 families; sync-files + storage-sqlite
landed 12-14 via 753014c62, the transport families + app-core 12-16 via
551f56095, app-core re-sliced 22→32 via 341e2efd9, app-pdf renamed
app-commands via 43a2f8c4b.)

### 1.3 The two survivors that are red TODAY

Latest scheduled run 50792123881 (delta, 1cf65246a): 106 jobs — 98 mutant
shards green, finalize skipped (delta scope), exactly 2 failures, both
`domain-data`, both the accepted-check refusing NEW survivors:

```
crates/taskboard-domain/src/undo.rs:108:37: replace == with != in delete_redo_scope_facts
crates/taskboard-domain/src/undo.rs:2632:63: replace < with > in synthesize_undo
```

- Shard 12/18 (job log, run 50792123881): 28 mutants — 1 missed / 18 caught /
  9 unviable (the `:108` one).
- Shard 14/18: 28 mutants — 1 missed / 24 caught / 3 unviable (the `:2632`
  one).
- `git blame` at 1cf65246a: `undo.rs:108` = e32e96610 ("fix(domain): the
  DeleteBoard cascade tombstones the board's live habits", 2026-12-19 03:13);
  `undo.rs:2632` = 351770914 ("fix(domain): the board-delete undo restores the
  cascaded habits", 2026-12-19 03:22). Both are the Decision 46 / #2000
  board-delete habit cascade pair, merged between bc474a9d5 and 0965f73fb.
- Neither coordinate is on `scripts/mutation-accepted.txt` (grepped
  2026-12-24) and neither is in #1993's 36-coordinate list (which predates
  them). They are real test gaps of the cascade pair — the lane doing its job.
- Both lines are inside the currently-stuck delta window (measured:
  `git diff 7e7f96188 70f0b9340 -- crates/taskboard-domain/src/undo.rs`
  contains both changed lines), so **every weekly delta until the baseline
  moves re-runs them** and re-reddens the lane until they are killed or
  accepted.

### 1.4 The stuck baseline and the growing delta

- `git ls-remote origin refs/mutation-baseline/main` (2026-12-24):
  **7e7f96188** — advanced last by run 46758023495, completed 2026-12-02
  00:56 UTC. Stuck for 23 days.
- Baseline→main distance at 70f0b9340: **949 commits**, `git diff --stat
  7e7f96188 70f0b9340 -- crates/` = 794 files changed, 216,861 insertions,
  42,349 deletions. Each weekly delta therefore re-tests a 3+-week window —
  the delta design is effectively degraded toward a partial complete sweep
  every Monday.
- Why it is stuck: every complete sweep since 12-01 lost ≥1 shard to
  (i) **ui-pure cap kills** — slices 13/31 and 16/31 killed at the 240-min
  job cap in 3 consecutive complete sweeps (12-16, 12-18, 12-19 01:33), while
  the same slices finished 2h47m–3h42m in other complete sweeps (run
  50515200464: ui-pure 13/31 = 3h42m20s SUCCESS, ui-pure 16/31 = 2h50m47s
  SUCCESS). Per-slice wall varies by >1 h between sweeps — slices straddle
  the cap with high variance. (ii) **app-core runner-shutdown kills** —
  slices 29/30/32 failed with `The runner has received a shutdown signal` in
  each of the three complete sweeps (27m16s–2h21m03s observed, never at the
  cap), GitHub-hosted-runner losses, never rerun. app-core is a `measure`
  family — these kills do not gate anything, but they deny markers, and the
  marker shortfall is what refuses finalize.
- Consequence chain (mechanics cited in §1.1): no completed complete sweep ⇒
  baseline stuck ⇒ deltas grow ⇒ survivor sets from any mid-window merge
  re-appear every Monday (exactly what happened 12-19 → 12-21) ⇒ the streak
  self-sustains until either the survivors are triaged or a complete sweep
  finishes.

### 1.5 Workflow lint baseline (for §5 Chunk B)

`python3 -B scripts/check-workflows.py` = `workflow lint: clean (8 workflow(s),
3 composite action(s))`, `--self-test` = `check-workflows self-test: ALL PASS
(18 fixture suites)`, both measured 2026-12-24 at 70f0b9340.

## 2. The streak's history — since when, cause stability

- **Since:** the first red is 46445588268 (2026-11-30 15:02, weekly delta
  after the 11-29 green complete sweep). lane-watch has read `red streak`
  since at least 2026-12-07 (issue #1850's body, verdict run 47894362148 — a
  lane-watch run, not a mutation run).
- **Cause stability:** every one of the 11 runs is red on the same class —
  NEW surviving mutants in enforced families refused by the accepted-check.
  The coordinates move as fixes/accept-waves land (e.g. the 11 refused at
  0965f73fb on 12-19 were down to 2 by 1cf65246a on 12-21: habit.rs
  best_streak, pipeline.rs cascade_dead_board_habits and actor.rs
  arm_next_wake killed; recur.rs nth_token ×2, habit.rs nudge_day,
  pipeline.rs log_report_applied + apply_push_outcomes ×2 ruled onto the
  accepted list as text/log-only classes — accepted-list grep, 2026-12-24).
  No run of the streak is red for a different reason; the only secondary
  redness is infra (cap kills + shutdown kills), which never gates the weekly
  verdict but blocks the baseline (§1.4).
- Complete sweep 50426009536 (bc474a9d5, 12-19 01:33) is the direct
  verification that the #1993 wave's kills landed: **every enforced shard
  that ran to completion was green** (domain-behavioural 12/12, domain-data
  18/18, state 1/1, ui-pure 30/31 with 16/31 cap-killed before completing,
  app-pdf 1/1).

## 3. Ranked diagnosis

### (a) RED because the lane FOUND something — survivors in enforced families. **PRIMARY. TRUE for all 11 runs including the latest scheduled one.**

Evidence: §1.3 (the two current coordinates, with blame), §2 (cause
stability), per-shard logs of all 11 runs. The lane is functioning exactly as
designed (`mutation-testing.yml:14-21`): a NEW survivor fails the shard
loudly and stays red until fixed or ruled equivalent.

**This plan's reading, stated plainly:** #1850's resolution is NOT a new
implementation chunk of its own. The triage of the two current survivors is
#1993's work (item 1 of that issue, authorized by operator Decision 31,
2026-12-17); the hand-off has been posted on #1993 (comment
8023947724, 2026-12-24). Once the kill-tests land, the next scheduled or
dispatched delta goes green and #1850 closes on that evidence (§5 Chunk C).
If the operator instead rules the two survivors equivalent, the resolution is
an accept-list change — which per AGENTS.md §7 and the workflow header is the
operator's to approve (§8 Q2). A relabel of #1850 (e.g. adding `bug`) is not
warranted: the issue is a lane-status issue, and its labels already carry
`ci`/`testing`.

### (b) The lane cannot finish its COMPLETE sweeps within the written limits. **SECONDARY. TRUE since 12-01; degrades the weekly deltas but has never itself red-reddened a scheduled delta.**

Evidence: §1.4. Two independent loss classes, both only in complete sweeps:
ui-pure slices 13/31 and 16/31 straddling the 240-min cap with >1 h run-to-run
variance, and app-core measure slices 29/30/32 dying to GitHub runner shutdown
signals (~3 per complete sweep, never rerun). Levers, each a **CI tool-policy
change and the operator's decision** (none decided here):
- re-slice ui-pure 31 → more slices (the precedented lever: app-core
  22→32 was exactly this, 341e2efd9, #1993 item 2);
- raise the 240-min cap (reverses the recorded 2026-11-28 sizing decision,
  `mutation-testing.yml:13`);
- a rerun policy for shutdown/cap losses (e.g. `gh run rerun --failed-jobs` —
  untested against the swept-marker accounting, §4);
- do nothing and accept the stuck baseline (the deltas keep growing).

The only dispatchable chunk this plan can offer is the re-slice (§5 Chunk B),
gated on §8 Q3.

### (c) A specific mutant class that hangs. **TERTIARY. Real, but warning-only since 5a13dc1b9 and never the lane's redness.**

The state actor has a hang-class mutant population: 2 timeouts
(`ingest_sync_report` ×2) on 11-30 (then job-failing under the pre-#1717
workflow); 5 timeouts on 12-18 (`forward_sync_now` ×2, `actor.rs:1199`,
`:1221`, + 1 more in the same shard). Under the current workflow these are
`::warning::` lines + a step summary, green when no survivors accompany them
(`mutation-testing.yml:495-524`). Diagnosing them (are they true hangs,
under-timed at 20 s, or equivalent?) is already #1993's 2026-12-18 comment
item ("diagnose the five state timeouts"). Not #1850's redness; no chunk here.

## 4. What the records can and cannot tell; what needs a run

**Settled by records alone** (this plan): the streak's extent and cause (§2),
the two current coordinates and their origin commits (§1.3), the stuck
baseline and its causes (§1.4), the lane mechanics and gates (§1.1), the
lint baseline (§1.5).

**Not determinable from records:**
1. The FULL survivor sets of the killed slices — ui-pure 13/31, 16/31 and
   app-core 29/30/32 were cut mid-run; only partial `missed.txt` lines exist
   in their logs (ui-pure 16/31 partial: habit_month_label arms,
   habit_nudge_anchor_phrase, habit_month_flipped, timer_preset_phrase —
   that partial set is now on the accepted list; app-core partials:
   `web/routes.rs:97 constant_time_eq`, `pdf/deliver.rs:99/177/210`,
   `pdf/layout.rs:328/721`, `ipc/server.rs:186`). A completed complete sweep
   re-lists whatever the partials hid (#1993 comment 8023947724).
2. Whether the runner-shutdown kills are retryable noise (3 per sweep,
   distinct windows — plausible) or systematic: nothing was ever rerun, so
   retry behaviour is unobserved, including whether a `--failed-jobs` rerun
   completes the marker set for an already-refused run (same run_id artifact
   accounting, untested).
3. The per-mutant cost distribution inside ui-pure slices (only per-slice
   walls observed; slices are source-order ranges, so slice cost ≠ mean cost).
4. Whether the two kill-tests (once written) actually kill the mutants.

**What needs a run, and where it may happen:**
- The verification sweep for #1850's closure: CI only — the Monday 04:00 UTC
  cron (2026-12-28) or a dispatcher-triggered delta dispatch. Nobody runs it
  in this round.
- The next complete sweep (to re-measure ui-pure slices and re-list the
  partial survivors): CI only, the dispatcher's to schedule — its dispatch is
  exactly the precedent in the SPECS comment (`:46-47`: "The first
  post-merge complete dispatch is the true measurement").
- Any local `cargo mutants` work (kill-test bite-proofing, triage) belongs
  ONLY to #1993's dedicated mutation chunk via `scripts/mutants-gate.sh`
  (AGENTS.md §10; operator ruling 2026-12-16) — never in this round, never in
  stages 2/3 of a feature chunk.

## 5. Chunk cut

### Chunk A — the two survivors' kill-tests (owned by #1993, not dispatched from this plan)

Already authorized (operator Decision 31 on #1993, 2026-12-17) and now
hand-off-complete (the two coordinates + origin commits posted on #1993,
comment 8023947724). Suggested shape for that issue's next triage PR:
- **Allowed files:** `crates/taskboard-domain/src/undo/tests.rs` (the undo
  test module, `mod tests` at `crates/taskboard-domain/src/undo.rs:4021`); no
  production-code change; NO accept-list edit unless §8 Q2 rules equivalence
  (accept-list entries are the operator's to approve).
- **Bite-proof spelling** (house TDD for kill-tests, no mutants run needed):
  hand-apply the single-token mutation to
  `crates/taskboard-domain/src/undo.rs:108` (resp. `:2632`) in the worktree,
  run the new tests RED via `scripts/memory-gate.sh cargo nextest run -p
  taskboard-domain`, restore the file byte-exact, quote both runs in the
  commit body. CI's own delta sweep is the kill confirmation.
- **Gates:** the standard §10 sequence (fmt/clippy/nextest/doc/deny) through
  `scripts/run-quality-gates.sh`; no `cargo mutants` required for this PR.
- **PR shape:** one `test(domain): kill the board-delete cascade's two
  mutation survivors (#1993)` PR against `main`; merge class: normal
  (internal-only, nothing user-visible, no golden/census sidecars touched).

### Chunk B — (CONDITIONAL: §8 Q3) ui-pure re-slice, CI tool-policy chunk

- **Allowed files:** `.github/workflows/mutation-testing.yml` ONLY — the
  `ui-pure` SPECS row's slice count (`:267`) and its sizing comment. Nothing
  else: not the cap, not the gate column, not `scripts/mutation-accepted.txt`.
- **The stage-2 measurement input:** the per-slice walls of complete sweeps
  50515200464 (ui-pure 13/31 = 3h42m20s, 3/31 = 3h27m05s, 19/31 = 3h06m30s,
  12/31 = 2h59m12s, 16/31 = 2h50m47s …) and the cap-kill bounds (13/31 ≥
  4h00m in two sweeps, 16/31 ≥ 4h00m41s in one). The chunk computes the slice
  count from these with the workflow's own sizing formula + 15 % bar
  (`:154-163`) and the app-core re-slice precedent (341e2efd9's 2× tail
  factor), and states the arithmetic in the plan-of-record comment.
- **Gates (workflow-only change):** `python3 -B scripts/check-workflows.py`
  (baseline §1.5) and `python3 -B scripts/check-workflows.py --self-test`;
  NO cargo command, NO `gh workflow run`/`gh run rerun` (never trigger; the
  first dispatch of a re-sliced complete sweep is the dispatcher's, per the
  ruling). No `.sh` change ⇒ no shellcheck step.
- **PR shape:** `ci(mutation): re-slice ui-pure <31> -> <N> (#1850)` — one
  commit, the arithmetic in the body. Merge class: normal; internal-only
  (under the operator's 2026-12-23 standing authorisation the dispatcher may
  take the plan's recommended option and record it on the issue).
- **Sequencing:** independent of Chunk A (disjoint files) but the ruling
  orders the next complete sweep AFTER both land, so the sweep measures the
  re-sliced lane on a tree that also carries the kill-tests.

### Chunk C — closure procedure for #1850 (no code, dispatcher-owned)

1. Chunk A's PR merges (and, if ruled, Chunk B's).
2. The dispatcher lets the next weekly cron run (2026-12-28 04:00 UTC) or
   dispatches an on-demand delta (scope=delta) once Chunk A is on `main`.
3. Green criterion: the run's 104 mutant shards all `success` — in
   particular domain-data 12/18 and 14/18 — with no NEW-survivor refusal; the
   lane-watch verdict flips to `green fresh`.
4. Close #1850 with the green run's ID + the two killed coordinates, linking
   the #1993 fix PR. (Do NOT close on a complete-sweep refusal just because
   the survivors are gone: the verdict the issue tracks is the scheduled
   lane.)

## 6. Division of labour with #1993 (one paragraph)

#1993 owns mutation triage: its item 1 now includes killing the two #2000
cascade survivors (coordinates + origin commits posted there, comment
8023947724), its existing items cover the state timeouts, the re-slice
re-measurement, and the next complete sweep; it is a dedicated
mutation-work issue whose agents MAY run `cargo mutants` under
`scripts/mutants-gate.sh`. #1850 owns nothing but the lane verdict: this plan
records WHY the lane is red (this document), hands the fix to #1993, and
closes on the green scheduled/dispatched delta (Chunk C) — it never edits
`scripts/mutation-accepted.txt` (the dispatcher alone does numbers-only
renumbers; content entries are the operator's), never duplicates a kill-test,
and its only optional code chunk is the CI re-slice, which #1993 item 2
explicitly left to "the next complete dispatch re-measures" — the same lever,
a different family.

## 7. Paste-ready stage prompts

If §8 Q3 declines Chunk B, NO stage 2/3 runs for #1850 — the dispatcher
performs Chunk C directly. The prompts below are for Chunk B only.

### 7.1 Stage-2 prompt (Chunk B — paste-ready)

```
You are the stage-2 IMPLEMENTATION agent for #1850 Chunk B (ui-pure re-slice;
ruling: <paste the operator's recorded option from §8 Q3>). Worktree:
/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-ci-mutation-ui-pure-reslice
(branch ci/mutation-ui-pure-reslice, created by the dispatcher from
origin/main). THE CWD TRAP: every command starts with
`cd <your worktree> && `. Read /var/tmp/tbdisp-verify/AGENT-RULES.md first,
then your stage digest (.artifacts/templates/stage-digests/implementer.md),
docs/agent_dispatch.org, AGENTS.md, and the origin plan
.artifacts/plans/2026-12-24-mutation-lane-streak-plan.md §5 Chunk B (and its
measured per-slice walls in §1.4).

Long-command discipline (non-negotiable): every cargo invocation routes
through scripts/memory-gate.sh <command> — never bare cargo; the full
workspace suite only as scripts/run-quality-gates.sh cargo nextest run
--workspace; never the coverage trio locally (CI's Code Coverage job is the
oracle); never cargo mutants (operator ruling 2026-12-16 — this chunk is CI
wiring, not mutation work); any command expected over ~5 minutes runs
backgrounded with interleaved polls; commit all landed work before any wait;
never --no-verify; never push to a remote; you never open a PR — stage 3
does.

Scope (hard): ONE file changes — .github/workflows/mutation-testing.yml.
Edit ONLY the ui-pure SPECS row's slice count (line ~267, "ui-pure|31|...")
and its sizing comment block. Compute N from the measured per-slice walls in
the origin plan §1.4 using the workflow's own sizing formula + 15 % bar
(mutation-testing.yml:154-163) and the app-core re-slice precedent
(commit 341e2efd9, 2× tail factor); quote the arithmetic line-by-line in your
report and in the commit body. Do not touch: the cap (240 min), any gate
column, scripts/mutation-accepted.txt, any other SPECS row.

Gates (workflow-only change; no cargo anywhere in this chunk):
python3 -B scripts/check-workflows.py        # must print: workflow lint: clean
python3 -B scripts/check-workflows.py --self-test
Quote both outputs. Never trigger a workflow run (no gh workflow run, no
gh run rerun) — the first dispatch of a re-sliced complete sweep is the
dispatcher's.

Deliverable: ONE commit `ci(mutation): re-slice ui-pure 31 -> N (#1850)`
with the arithmetic as body; `git status --short` clean afterwards. Report:
the commit sha + subject, the arithmetic, both lint outputs, and any
deviation.
```

### 7.2 Stage-3 prompt (Chunk B — paste-ready)

```
You are the stage-3 REVIEW agent for #1850 Chunk B (ui-pure re-slice).
Worktree:
/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-ci-mutation-ui-pure-reslice
(branch ci/mutation-ui-pure-reslice). THE CWD TRAP: every command starts with
`cd <your worktree> && `. Read /var/tmp/tbdisp-verify/AGENT-RULES.md first,
then your stage digest (.artifacts/templates/stage-digests/reviewer.md),
docs/agent_dispatch.org, AGENTS.md, and the origin plan
.artifacts/plans/2026-12-24-mutation-lane-streak-plan.md (§1.4, §5 Chunk B).

Review scope: verify the diff is EXACTLY the ui-pure SPECS row + its sizing
comment (git diff origin/main...HEAD — three dots; any second changed file is
a rejection); recompute the slice-count arithmetic from the plan's measured
per-slice walls and the workflow's sizing formula + 15 % bar
(mutation-testing.yml:154-163); re-run the gates and quote them:
python3 -B scripts/check-workflows.py
python3 -B scripts/check-workflows.py --self-test

Long-command discipline (non-negotiable): every cargo invocation routes
through scripts/memory-gate.sh <command> — never bare cargo; the full
workspace suite only as scripts/run-quality-gates.sh cargo nextest run
--workspace; never the coverage trio locally (CI's Code Coverage job is the
oracle); never cargo mutants (operator ruling 2026-12-16); any command
expected over ~5 minutes runs backgrounded with interleaved polls; commit all
landed work before any wait; never --no-verify; you never push and never
merge — your scope ENDS at PR-open (the dispatcher owns the CI watch,
teardown, and the first re-sliced complete-sweep dispatch). Never trigger a
workflow run (no gh workflow run, no gh run rerun).

Deliverable: open the PR `ci(mutation): re-slice ui-pure 31 -> N (#1850)` —
body = the arithmetic + the lint/self-test outputs + "Closes #1850 is NOT
claimed here (related, untouched by this PR: the closure rides the green
delta per the origin plan §5 Chunk C)"; hand off at PR-open + the
`gh pr checks` listing in your report. A SonarCloud duplication check is not
applicable (no .rs in the diff); state that you verified the diff has none.
```

## 8. Needs a ruling

Every question below is the operator's; nothing here is decided. No question
changes anything a user of the app can see — all four are internal CI /
test-infrastructure matters (tool policy where named).

**Q1 — Resolution path for #1850 (process).**
(a) *Adopt this plan's path (recommended):* the two survivors are triaged in
#1993's chunk; #1850 closes on the green scheduled/dispatched delta (§5
Chunk C); no new implementation chunk opens for #1850. (b) Open a separate
#1850 fix chunk duplicating the kill-tests — rejected: same file, same tests,
guaranteed collision with #1993. (c) Relabel/re-scope #1850 now — rejected:
the labels already carry `ci`/`testing`; nothing to relabel.
**Recommended: (a).**

**Q2 — The two current survivors: kill or accept? (accept-list policy — named
as such; the accept list is a tool-policy artefact).**
(a) *Kill with tests (recommended):* both look like real gaps in the
board-delete habit cascade's undo/redo paths (`delete_redo_scope_facts`'s
board filter, `synthesize_undo`'s resurrected-habit watermark guard) — real
gaps are never accepted (workflow header `:19-21`, accepted-list header).
(b) Accept as equivalent — only if the operator rules the mutants
unreachable/equivalent after reading the coordinates; the accept-list rows
are the operator's to approve, the dispatcher may renumber.
**Recommended: (a).**

**Q3 — The complete-sweep capacity problem (CI tool policy — named as such;
this is the only dispatchable chunk in this plan).**
(a) *Re-slice ui-pure 31 → N (recommended):* the precedented lever (app-core
22→32, 341e2efd9, #1993 item 2); N computed at stage 2 from the measured
per-slice walls (§1.4) under the workflow's own formula + 15 % bar; Chunk B
is ready to dispatch. (b) Raise the 240-min cap — reverses the recorded
2026-11-28 sizing decision (`mutation-testing.yml:13`); the >1 h
run-to-run variance (16/31: 2h50m success vs ≥4h kill) makes a bare raise a
coin flip, not a fix. (c) A rerun policy for shutdown/cap losses
(`gh run rerun --failed-jobs`) — cheap for the runner-shutdown class, but
untested against the swept-marker accounting (§4 item 2) and does nothing
for a slice that genuinely needs >240 min. (d) Do nothing — the baseline
stays stuck, deltas keep growing toward the cap themselves.
**Recommended: (a), with the first re-sliced complete sweep dispatched only
after Chunk A's kill-tests land, so the sweep measures the fixed tree.**

**Q4 — Verification timing for the closure (process).**
(a) *Wait for the Monday cron (recommended):* 2026-12-28 04:00 UTC covers
Chunk A if it merges before then — zero cost, and the delta will contain the
kill-tests. (b) Dispatch an on-demand delta immediately after Chunk A
merges — only if Chunk A lands after the cron fired Monday or the operator
wants the verdict sooner.
**Recommended: (a), falling back to (b) automatically if the cron fires
before Chunk A is on `main`.**

## 9. Deviations and records

- The Jobs list API caps `per_page` at 100: single-page reads under-report
  106-job runs by 6 records (all recent runs were re-read with page 2;
  the §1.2 table is from the merged pages).
- One job log is unretrievable: run 50426009536 job 155589660328
  (app-core 30/32) — `gh api .../jobs/155589660328/logs` returns HTTP 404
  (log expired); its outcome (failure, 2h11m07s, shutdown signal in the
  sibling logs of the same run) is taken from the job record.
- The lane worktree lives under
  `/home/viktoria/nextcloud/viktoria/programming/` (dispatcher-created);
  no worktree was created or removed by this agent; no cargo command was run
  (the brief's hard resource rule); all scratch lives under
  `/var/tmp/tbdisp-1850-plan/`.
- Comments posted under the standing authorization: #1850
  (issuecomment-8023940527) and #1993 (issuecomment-8023947724), both
  2026-12-24. No new backlog issue was filed: every out-of-scope finding of
  this round maps onto an existing issue (#1993 items 1–4; #1850 itself).
