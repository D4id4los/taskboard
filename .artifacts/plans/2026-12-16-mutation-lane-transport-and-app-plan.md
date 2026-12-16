# [Plan] Mutation lane — the two Nextcloud transport crates (#1589) and the full taskboard-app widening (#1338)

- **Date**: 2026-12-16 (stage-1 plan; planning only, no code in this
  commit beyond this file).
- **Kind**: stage-1 implementation plan for ONE PR — CI workflow +
  docs only (`.github/workflows/mutation-testing.yml`,
  `docs/testing_strategy.org` §13). Dedicated mutation-issue work
  (operator ruling 2026-12-16, AGENTS.md §10): the only kind allowed
  to concern itself with mutation testing.
- **Origin**: GitHub issues #1589 (extend the lane to the sync/storage
  crates; operator ruling 2026-12-14 parked the two transport crates
  "until they have network-free tests") and #1338 (a full
  taskboard-app lane beyond the two-file pdf window; operator ruling
  2026-12-14: widening to be scheduled by the dispatcher, in this
  chunk). Recipe: `.artifacts/plans/2026-11-28-mutation-lane-redesign-plan.md`
  §4 (sizing arithmetic). The lane contract itself:
  `.github/workflows/mutation-testing.yml:1-66` (header comments:
  measurement window vs enforce, the #1589 guard, the delta baseline).
- **Status**: READY except the three numbered operator questions in
  §5 — Q-1 (sync-files-nextcloud inclusion) and Q-2 (sync-nextcloud
  inclusion) are recommendations with measured evidence, non-blocking
  by the same pattern the 2026-12-14 ruling set ("add the ready
  crates now"); Q-3 records the app widening shape. Stage 2 can
  dispatch on this plan as committed.
- **Closure mapping**: this PR closes #1338 outright (the app
  widening lands in Task 3). It closes #1589 **only if** the operator
  accepts Q-1 and Q-2 (both transport crates resolved — added on
  `gate=measure` with the recorded evidence, or scoped out with a
  reason). If the operator scopes either crate out instead, #1589
  closes with that reason recorded on the issue; the task list below
  drops the corresponding row edit but nothing else.

## 1. Measured facts (all on `main` @ `f1d61fa580713b17fc167c9dcbfad557a82a2e25`, this branch = origin/main)

### 1.1 Mutant counts

Measured with `scripts/memory-gate.sh cargo mutants --list --json -p
<crate>` (cargo-mutants listing only — builds nothing, kills
nothing; separate `CARGO_TARGET_DIR=/var/tmp/taskboard-target/planner-mutation-lane-counts`,
removed after; all figures counted from the saved `--json` lists):

| crate | mutants (--list) | notes |
|---|---|---|
| `taskboard-sync-files-nextcloud` | **522** | whole crate incl. `test_support.rs` (64) |
| `taskboard-sync-nextcloud` | **533** raw | **523** effective — `verify.rs` (10 mutants) excluded like `taskboard-domain/src/verify.rs` (#1480 follow-up precedent): it is the Kani harness, `cfg(kani)`-only (`crates/taskboard-sync-nextcloud/src/verify.rs:3-5`), never compiled by nextest, its mutants unkillable by unit tests |
| `taskboard-app` (`--list -p taskboard-app`, no feature flag) | **3506** | across 62 files; `--list` parses the whole crate AST, so `cfg(feature = "pdf-export")`-gated code is listed too — at runtime without the feature those mutants are unviable (the app-pdf row plans 124 runtime mutants against a 147 listing of the same two files, the delta being exactly such unviables). The new family runs WITH `--features pdf-export` (§2.3), so the listed count is the right sizing basis |
| of which the existing app-pdf window (`commands/mod.rs` 126 + `commands/output.rs` 21) | **147** | currently swept by `app-pdf` (124 runtime, measured 2026-11-28) |
| `app-core` scope (full crate minus the pdf-window two) | **3359** | 3506 − 147 |

Per-file breakdowns (from the same lists):

- sync-files-nextcloud: `cycle.rs` 150, `board_cycle.rs` 128,
  `extract.rs` 58, `test_support.rs` 64, `client.rs` 66, `actor.rs`
  22, `etag.rs` 21, remainder < 20 each.
- sync-nextcloud: `client.rs` 120, `flush.rs` 95,
  `push_exec/*` 62, `actor.rs` 64, `migrate.rs` 33, `model.rs` 33,
  `mapping.rs` 32, `anchor.rs` 29, `backoff.rs` 23, `move_marker.rs`
  11, `color.rs` 10, `verify.rs` 10 (excluded), remainder < 10.

### 1.2 Evidence: both transport crates HAVE network-free tests

The parking premise ("until they have network-free tests",
`.github/workflows/mutation-testing.yml:171-173` and
`docs/testing_strategy.org:719-720`) no longer matches either crate:

- **taskboard-sync-files-nextcloud** — already recorded on #1589
  (2026-12-14/15 comments) and re-verified here:
  `FakeFilesTransport` (`crates/taskboard-sync-files-nextcloud/src/test_support.rs:76`,
  `impl FilesTransport` at `:313`) drives the ~2,300-line
  `#[cfg(test)]` actor/cycle suite (`actor.rs:284`,
  `cycle.rs:1501`, `board_cycle.rs:1894`); the crate's full nextest
  suite runs in ~0.2 s locally with no network (recorded on #1589).
- **taskboard-sync-nextcloud** — the crate this plan newly verifies:
  every `#[cfg(test)]` module is either a pure-codec/actor test or a
  **wiremock loopback** test (`push_exec/tests.rs:15-16` imports
  `wiremock::{Mock, MockServer}`; `Mock::given(...)` harnesses at
  `tests.rs:348+`; wiremock also referenced in `client.rs` and
  `actor.rs` test docs at `actor.rs:216`). wiremock binds a
  loopback socket — no external network. Grep evidence: **zero**
  `https://` strings and **zero** `dotenv` uses in
  `crates/taskboard-sync-nextcloud/src/**` (both greps empty on
  `f1d61fa58`); the `dotenvy` dev-dependency exists in Cargo.toml but
  is unused in-tree (live-tier pins were removed/never wired in this
  crate's tests). Dev-deps: `wiremock`, `proptest`,
  `tokio[test-util]` (`crates/taskboard-sync-nextcloud/Cargo.toml`
  dev-dependencies block).
- **apt set**: the workspace reqwest is `default-features = false,
  features = ["json", "multipart", "rustls-tls"]` (root
  `Cargo.toml:73`) — rustls, no openssl-sys, so both transport
  families build on the `minimal` apt set (`lld pkg-config`), same as
  `sync-files`/`storage-sqlite` (`.github/workflows/mutation-testing.yml:291-294`).
- **Cost precedent** (from #1589's landed measurement notes, and the
  chunk-3 sample): sync-files planned at 20 s/mutant CI (4.8 s local
  × ~4); storage-sqlite at 40 s/mutant (9.2 s local × ~4). The
  transport crates' tests are heavier than sync-files' pure codecs —
  multi-`tokio::test` actor loops and per-test wiremock server
  spin-up — so this plan sizes them at **45 s/mutant** (one notch
  above the storage-sqlite figure; the first complete dispatch is the
  true measurement, adjusted ONLY in the SPECS table per the workflow
  header, `.github/workflows/mutation-testing.yml:44-47`).

## 2. Design decisions

### 2.1 New SPECS rows (all `measure` — a family's first sweep is a measurement window, never `enforce` before its first survivor triage)

Append after the `storage-sqlite` row (`.github/workflows/mutation-testing.yml:212`):

```
"sync-files-nextcloud|3|minimal|measure|-p taskboard-sync-files-nextcloud"
"sync-nextcloud|3|minimal|measure|-p taskboard-sync-nextcloud --exclude crates/taskboard-sync-nextcloud/src/verify.rs"
"app-core|22|full|measure|-p taskboard-app --features pdf-export --exclude crates/taskboard-app/src/commands/mod.rs --exclude crates/taskboard-app/src/commands/output.rs"
```

Sizing arithmetic (recipe §4: budget = 240 − 25 overhead = 215 min =
12,900 s/job; 15 % headroom bar ⇒ size to ≤ ~183 min):

| family | mutants | s/mutant (planned) | slices | mutants/job | expected/job | headroom |
|---|---|---|---|---|---|---|
| sync-files-nextcloud | 522 | 45 | 3 | 174 | 174 × 45 = 130 min + 25 = **155 min** | 85 min (35 %) |
| sync-nextcloud | 523 (verify.rs excluded) | 45 | 3 | ~174 | **155 min** | 85 min (35 %) |
| app-core | 3359 | 65 (between the app-pdf MEASURED 53 s/mutant — 135 min wall for 124 mutants incl. overhead, §4 of the redesign plan — and the conservative 80 s planning figure) | 22 | ~153 | 153 × 65 = 165 min + 25 = **190 min** | 50 min (21 %) |

app-core slice arithmetic shown: budget 12,900 s / 65 s = ≤ 198
mutants at zero headroom; at the 15 % bar, ≤ 169 min sweep ⇒ ≤ 156
mutants/job; 3359 / 156 = 21.5 ⇒ 22 slices ⇒ ~153/job ⇒ 190 min/job.
If the first complete dispatch measures ≤ 53 s/mutant, the honest
re-slice is DOWN to 18 slices (187 × 53 = 165 min + 25 = 190 min,
same headroom); if it measures ≥ 75 s/mutant, UP to 26 slices (129 ×
75 = 161 min + 25 = 186 min). Adjust ONLY the SPECS slice count.

The `--shard k/n` mechanics, the zero-based k, the gate-column guard
(`mutation-testing.yml:227-239`) and the measurement-window report
step (`:530-543`) all already handle new rows without code change —
this PR edits ONLY the SPECS table, the header comment block
(`:169-187`, the parking note), and `docs/testing_strategy.org` §13.
Nothing in the job steps changes.

### 2.2 Why whole-crate families (not `--file` windows) for the transports

Both crates are small enough for 3 slices of the whole crate;
`--sharding slice` gives disjoint+complete coverage by construction,
and the measure window exists precisely to measure the real per-mutant
cost before committing to a slice count. `test_support.rs` stays in
(sync-files-nextcloud): it is lib code behind `test-support`
(`src/lib.rs:56-57`) with its own `#[cfg(test)]` tests
(`test_support.rs:559`); its survivors are exactly what the
measurement window is for — if the triage wave finds fake-transport
mutants unkillable-by-design, the remedy is an `--exclude` edit in
the same SPECS row, not a pre-emptive carve-out.

### 2.3 #1338 widening: RECOMMEND a full `app-core` family, not windows

Option A (RECOMMENDED): one `app-core` family =
`-p taskboard-app --features pdf-export` with the two pdf-window
files excluded — the exact complement idiom of
`domain-behavioural`/`domain-data` (exclude-list complement,
`mutation-testing.yml:194-204`). `app-pdf` (unchanged) + `app-core`
together cover the FULL crate: `cli.rs` (54 mutants), `escalation.rs`
(160), `notifications.rs` (84), `web/*` (render 46 + mod 44 +
routes/token), `ipc/*`, `repl*`, `pdf/*` (the src/pdf tree —
`pdf/layout.rs` 197, `pdf/render.rs` 38, more — currently swept by
NOBODY), `snapshots/`, `ui.rs` (76), `ui_requests.rs` (199),
`bootstrap.rs` (124), `commands/*` beyond the window (`track.rs` 156,
`boards.rs` 150, `tasks.rs` 139, `config.rs` 131, `habits.rs` 93, …),
`config.rs` (300) — the biggest single file in the crate — and the
rest. Per-file listing: 62 files, 3506 mutants (§1.1).

Option B (rejected): additional windows (`cli_*`, `escalation`,
`notifications`, `web::render`). Sizing against the same cap: the
four window candidates are ~8,978 source lines
(`cli.rs` 3,315 + `escalation.rs` 2,105 + `notifications.rs` 1,996 +
`web/*` 1,562) ≈ N_APPMOST × 80 s — i.e. essentially the whole crate
minus `pdf/` plus nothing; per-window shard tables duplicate the
bookkeeping the exclude-complement gets for free, and windows would
still leave `pdf/`, `ipc/`, `repl*` unswept — the exact gap #1338
complains about. A full family also retires the surprise that
`src/pdf/` (deliver/layout/measure/render/snapshots) has never been
mutation-swept.

Feature flag: `--features pdf-export` on `app-core` — same as
`app-pdf` (`mutation-testing.yml:210`). Reason: the pdf code is
`cfg(feature = "pdf-export")`-gated *inside* non-excluded files too
(`cli.rs:193-203,1106,1125`, `ui_requests.rs:2597+`,
`ui.rs:371`); without the flag those mutants don't exist and
`ui_requests.rs`'s `cfg(not(pdf-export))` variants get mutated
instead (`ui_requests.rs:2661`) — the wrong half of the pair. Cost:
every app-core shard's baseline build includes the pdf chain —
accepted, it is the same build `app-pdf` already pays. apt `full`
(`install-build-deps`, `:298-300`) for the cpal/alsa + slint GL
chain, same as `app-pdf`.

### 2.4 What does NOT change

- `scripts/mutation-accepted.txt` — untouched (the workflow never
  adds to it; the triage wave owns it).
- The job steps, the guards, the swept-marker and finalize mechanics,
  `lane-watch.yml` (matched by workflow FILE name), the crons, the
  240-minute cap — all unchanged. New families inherit everything by
  being SPECS rows.

## 3. Task list — one PR, CI + docs only

Branch: this chunk's branch (`ci/mutation-lane-transport-and-app`).
No Rust changes anywhere.

### Task 1 — SPECS rows for the two transport families

Files: `.github/workflows/mutation-testing.yml` (SPECS table
`:205-213`: add the two rows from §2.1; header comment block
`:169-187`: replace the parking sentence "the two Nextcloud transport
crates stay parked until they have network-free tests" with the
dated evidence and the new counts, and extend the sizing-comment
list with the two families' arithmetic; the `#1589 guard` comment
`:224-226` stays). Supports #1589 closure (Q-1, Q-2).

### Task 2 — `app-core` family (#1338)

Files: `.github/workflows/mutation-testing.yml` (SPECS table: add
the `app-core` row from §2.1 with the measured N_SLICES; header
comment: the Option-A-over-B rationale in two lines + arithmetic).
Supports #1338 closure outright.

### Task 3 — docs: testing_strategy.org §13

Files: `docs/testing_strategy.org` (`:716-720`): the shard-family
list gains `sync-files-nextcloud`, `sync-nextcloud`, and `app-core`;
the parenthetical "(the two Nextcloud transport crates stay parked…)"
is replaced by the dated evidence sentence (wiremock loopback /
FakeFilesTransport, `f1d61fa58` counts) and the app widening note
(#1338: app-pdf + app-core = full crate). Supports both closures'
documentation trail.

### Task 4 — issue follow-ups + closure wiring

Files: none (GitHub). Comment on #1589: the measured counts, the
network-free evidence (§1.2 file:line), the chosen slice counts, and
the Q-1/Q-2 recommendations; comment on #1338: the Option-A ruling
with the arithmetic. PR body: `Closes #1338`; `Closes #1589` only
with the operator's Q-1/Q-2 acceptance (see §5). The PR description
lists each closure mapping explicitly.

### Task 5 — validation without running mutants (stage 2/3 checklist)

- YAML validity: `python3 -c "import yaml,sys;
  yaml.safe_load(open('.github/workflows/mutation-testing.yml'))"`
  (yamllint is installed locally; actionlint is NOT installed on this
  box and is not a CI gate — CI's shellcheck job covers
  `scripts/*.sh` only, `ci.yml:107-127`).
- Shell validity of the edited `matrix-setup` `run:` block: extract
  it and `bash -n` it (the step is plain bash with `set -euo
  pipefail`).
- Mirror the SPECS guard: run the row-parsing loop locally — feed the
  new SPECS array through the same `IFS='|' read` + case guards in a
  throwaway script (copy the loop body from `:216-247`, replace the
  `jq`/`GITHUB_OUTPUT` tail with an echo) and assert every row parses
  with the right slice count; total `shard_count` = 66 + N_SLICES +
  6 (the awk sum at `:254` must equal the matrix length).
- The workflow's own dry check: there is no dry-matrix flag; the
  local parse above IS the dry matrix print (it must emit 93 shard
  entries: 12+18+1+31+1+1+2 existing + 3+3+22 new).
- Docs drift gates: `scripts/stage-digest-check.sh` (CI,
  `ci.yml:69-70`) — unaffected but run it; org file renders (no lint
  gate beyond stage-digest-check in CI).
- Confirm the exclude-list complement property (already verified by
  the planner on `f1d61fa58`: 3506 full − 147 window = 3359; the
  stage-2 agent re-derives it from the saved listing arithmetic, not
  by re-running `--list` through the gate).

### Task 6 — first measurement dispatch (dispatcher, after merge)

The dispatcher owns every `gh workflow run` (agent_dispatch
discipline). Exact command:

```
gh workflow run mutation-testing.yml --ref main -f scope=complete
```

What to read from the run (artifacts + step logs):
- Per-shard job wall time vs the §2.1 expectations → re-slice by
  editing ONLY the SPECS table (workflow header law,
  `mutation-testing.yml:44-47`).
- `mutation-testing-report-<family>-<k>of<n>-<run_id>` artifacts:
  `mutants.out/missed.txt` (NEW-SURVIVOR lines) — the triage wave's
  input; the `Report the measurement-window survivors` step's
  `::notice::` annotations (`:530-543`).
- The `resolve scope + build shard matrix` job log echoes
  `shard mutants: <n>` per shard — the per-slice counts for the
  re-slice.
- `finalize` must show `swept markers: <total>/<total>` and push
  `refs/mutation-baseline/main` — a shortfall means a cap kill and a
  re-slice before the next weekly delta.

## 4. CI cost estimate

- **Weekly delta runs**: unchanged in expectation — every new shard
  pre-counts via `--list --in-diff` (no build) and skips at ~2 min
  when the week touched none of the new families' files
  (`mutation-testing.yml:321-351`).
- **Monthly complete sweep**: previously 65 jobs ≈ 72 compute-hours
  (measured: run 46758023495 — 65 jobs, 259,916 job-seconds; run
  46679934700 — 65 jobs, 260,757 s; both `gh run view --json jobs`).
  This PR adds 3 + 3 + 22 = 28 jobs ≈ 6 × 155 min + 22 × 190 min ≈
  **85 compute-hours** — the sweep goes ~72 h → ~157 compute-h
  (**+118 %**; 65 → 93 jobs). This is the runtime multiplication
  #1338's 2026-11-30 triage named as the wait condition — the
  operator's 2026-12-14 ruling ("widening eventually; the dispatcher
  schedules it") is the acceptance of exactly this number; it is
  restated here so the ruling is informed. Wall-clock per run is
  unchanged in shape (longest family ≤ 240 min + finalize; ~93
  parallel jobs vs 65 — GitHub-hosted concurrency permitting, the
  sweep wall grows modestly). Weekly delta runs are unaffected
  (pre-count skip).
- **Per-shard cap**: unchanged at 240 min; every new row is sized
  with ≥ 15 % headroom (§2.1) and the dead-man's switch
  (`lane-watch.yml`) catches drift.

## 5. Operator questions (numbered, with recommendations)

- **Q-1** — Add `sync-files-nextcloud` (522 mutants, 3 slices,
  `gate=measure`)? RECOMMEND yes: the crate has had network-free
  tests since the files-undo work (FakeFilesTransport, evidence
  §1.2); the 2026-12-14 parking ruling's premise is stale for it and
  this is recorded on #1589 by two separate comments already.
- **Q-2** — Add `sync-nextcloud` (523 effective mutants after the
  `verify.rs` Kani-harness exclusion, 3 slices, `gate=measure`)?
  RECOMMEND yes: its tests are pure-codec + wiremock-loopback (§1.2),
  never dial a real server; the same parking premise is stale here
  too. If the operator instead scopes it out (e.g. "wiremock tests
  don't count as network-free"), #1589 closes with that recorded
  reason and Task 1 drops the row.
- **Q-3** — `app-core` as the full-family complement (Option A) vs
  per-module windows (Option B)? RECOMMEND A (§2.3): it sweeps the
  currently-unswept `src/pdf/` tree and needs no new mechanics.

## 6. Out-of-scope findings

None new: both crates' network-free status was already recorded on
#1589 (2026-12-14/15 comments); the `src/pdf/` never-swept gap is
in-scope here (fixed by app-core). `gh issue list --search "mutation"
--state all` checked before commit (2026-12-16): the open items
(#1850/#1849/#1949 lane-watch, #1590 ui-pure cost, #1842 CLI twins,
#1970 a domain survivor triage) are unrelated to this chunk's scope —
no new `backlog:` issue opened.

## 7. Discipline (restated verbatim for stages 2–3)

A subagent is killed after ~600s without observable activity.
**Long-command discipline**: (1) *The coverage trio never runs inside
a subagent*: a stage-2/stage-3 agent's gate is the pre-commit hooks
(automatic) plus `scripts/run-quality-gates.sh cargo nextest run
--workspace` (flock-safe; background + poll with useful work between
polls if needed); the dispatcher runs the full AGENTS §10 suite
between stage 2's landing and stage 3's ship. *Flock-deferral rule*:
when the gate lock is contended and no other useful work remains,
never block — commit all landed work, report "gate deferred: lock
held by <holder>", and end the stage; the dispatcher runs the gate.
(2) *Stage 3's scope ends at PR-open*: push, open the PR, report —
the dispatcher owns `gh pr checks --watch`, `mergeStateStatus CLEAN`,
teardown, at-merge issue closures, and EVERY `gh workflow run`.
(3) *Any command expected over ~5 minutes runs backgrounded* with
short interleaved polls and useful work between polls — commit all
landed work before any wait.

For THIS chunk additionally: no stage other than a dedicated
mutation chunk runs `cargo mutants` (operator ruling 2026-12-16,
AGENTS.md §10); this plan's implementer runs NO mutation testing —
measurement is the post-merge dispatch in Task 6. Never edit
`scripts/mutation-accepted.txt` in this PR.
