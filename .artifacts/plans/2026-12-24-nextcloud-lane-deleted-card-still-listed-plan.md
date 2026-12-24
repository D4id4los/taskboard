# Plan — nextcloud-integration lane RED: `it_nextcloud_docker_cli_editing_push` sees the deleted card still listed after a successful sync (issue #2358)

- **Date**: 2026-12-24 (planning round; times CET from `date`)
- **Kind**: planning round on the lane branch
  `fix/nextcloud-lane-deleted-card-listed-2026-12-24` (created by the
  dispatcher from `origin/main` = `ce4c28f11b153afcb5faad0797897b6e91c03a8c`).
  One dispatch chunk is cut below (§7) with paste-ready stage prompts
  (§8, §9). Nothing is implemented in this round; no push, no PR.
- **Origin**: issue #2358 (`gh api repos/D4id4los/taskboard/issues/2358`);
  failed run <https://github.com/D4id4los/taskboard/actions/runs/51318943076>
  (2026-12-23, `main` at `e2e39548a`); last green scheduled run
  49829783958 (2026-12-16, `main` at `f1d61fa58`); saved red-run log at
  `/var/tmp/tbdisp-verify/lane-nci/run-51318943076.log` (2699 lines;
  contains one CI-ephemeral login token — never reproduce that value in
  any file, comment or report); green-run log fetched to
  `/var/tmp/tbdisp-verify/lane-nci/green-49829783958.log` (5143 lines,
  same token discipline).
- **Status**: READY for one chunk (§7) — a reproduce-then-fix chunk with
  a pre-authorized decision tree (§5/§6). The product-defect arm (§5,
  candidate B) STOPS stage 2 for a ruling before any product byte
  changes (§ Needs a ruling).
- **Correction (2026-12-24, after the reproduction)**: neither
  candidate confirmed — the delete applied and the listing does not lag;
  the second card is the publish-created app-data anchor card. The fix
  arms of §5–§9 are SUPERSEDED by §11, which re-cuts the chunk as a
  test-side re-derivation of the journey's oracle (internal-only).

Every claim below carries the `file:line` it was read at, in this
worktree, at `ce4c28f11` unless a commit is named.

## 0. Measured premises

| # | Premise | Evidence (read at `ce4c28f11` unless noted) |
|---|---|---|
| P1 | The stable leg's failing step is "Docker-tier integration tests (app daemon + CLI journeys)": `cargo nextest run -p taskboard-app --run-ignored only -E 'test(it_nextcloud_docker)' --no-tests=fail`; the floor leg runs only `-p taskboard-sync-nextcloud` with filter `test(it_nextcloud_docker_deck1175)` and `run_app_journeys: false` — the floor's green verdict never covers the app journeys. | `.github/workflows/nextcloud-integration.yml` (matrix + steps) |
| P2 | Red run 51318943076: `it_nextcloud_docker_cli_editing_push` FAILed in **2.649s** (5/13) at `it_docker.rs:632` — `assertion left == right failed: the doomed card is gone, left: 2, right: 1`; nextest cancelled the remaining 8 tests (4 passed, 1 failed). | saved log lines 2621–2650 (ANSI-stripped); `crates/taskboard-app/tests/it_docker.rs:632` |
| P3 | Green run 49829783958 (2026-12-16, `f1d61fa58`): the same journey PASSED in **4.749s** (5/13); the red run was 2.1s faster end-to-end. | green log, stable job, `15:22:37Z` line |
| P4 | Both runs ran the SAME server pair: stable leg env `TASKBOARD_IT_NC_IMAGE: nextcloud:35-apache`, `DECK_VERSION:` (empty), and the setup echoed **`deck 1.19.3 installed`** in BOTH the green (15:15:12Z) and red (11:18:41Z) logs. Deck app-store versions are immutable; the Deck version did not move between the runs. | both logs' setup-step lines; `scripts/nextcloud_it_setup.sh:24-26,83-88` (empty `DECK_VERSION` = `occ app:install deck` = app-store latest) |
| P5 | The environment files did not change between the green and red commits: `scripts/nextcloud_it_setup.sh`, `.github/workflows/nextcloud-integration.yml`, `docker/nextcloud-test/` have **zero** commits in `f1d61fa58..e2e39548a`. The whole window is 461 commits. | `git log --oneline f1d61fa58..e2e39548a -- <path>` (empty for all three) |
| P6 | `crates/taskboard-sync-nextcloud/src/` has **zero** diff in the window (only its `tests/common/sync_pair.rs` gained 1 line): the push planner and executor are byte-identical between the green and red runs. `crates/taskboard-app/tests/it_docker.rs` is unchanged too; `tests/common/mod.rs` gained the 10-line env-lock-guard message change (`6e230e620`, #2147). | `git diff --stat f1d61fa58..e2e39548a -- crates/taskboard-sync-nextcloud crates/taskboard-app/tests/it_docker.rs crates/taskboard-app/tests/common/mod.rs` |
| P7 | Nothing in the sync/delete path landed on `main` AFTER the red run either: `git log e2e39548a..origin/main` over `taskboard-sync-nextcloud`, `domain/{pipeline,push,command,outbox}.rs`, `app tests/{it_docker,common}`, `app commands/{boards,sync}.rs` is empty. The defect, whatever it is, is live at `ce4c28f11`. | `git log --oneline e2e39548a..origin/main -- <paths>` (empty) |
| P8 | The window's only behaviour-bearing changes on the journey's path: the **#1770 publish-upload series** (`1117d6918` BindBoard grows `upload_local`; `4b3c7be46` the bind fan-out enqueues create-class ops for unbound descendants; `043111cc9` `publish_on` flips to `upload_local: true` — all dated 2026-12-22, one day before the red run) and **`ec60cb3c3`** (R3's stacks/labels lanes count a create echo as presence; the comment truthing: "Deck's listings lag the server's own cache, and a conditional read answered 304 would fill from the cached pre-create listing"). Also in-window on boots/wakes: `99d8d5cef` (#1998 config watcher on bare-desktop/REPL boots) and `3c1bdaf4e` (#2011 tick-cadence fallback) — timing-relevant, behaviour-adjacent. | `git log --oneline f1d61fa58..e2e39548a -- <path>` per path; `git show` of the four commits; `crates/taskboard-domain/src/pipeline.rs` window hunks at `apply_sync_report_with_index` |
| P9 | The deck listing the oracle reads is a **plain unconditional GET** `boards/{id}/stacks` mapped straight through — no client-side card filtering; the `Card` model has **no `deleted` field at all** (a trashed card in a listing would be indistinguishable), and `StackFilter::Active` is just the path segment `stacks`. | `crates/taskboard-sync-nextcloud/src/client.rs:692-710`; `model.rs:59-75,103-152` |
| P10 | Deck's server-side listing lag is a DOCUMENTED, characterized behaviour in this repo: the `delete_board` docstring ("the response … unlike the listing, which can lag behind Deck's board cache"), the pipeline's echo-presence law ("Deck's listings lag the server's own cache … a conditional read answered 304 would fill from the cached pre-create listing"), the delete re-resolve ("the write path outranking a lagging listing"), and the known-server matrix ("a cross-stack move can lag Deck's cache"; "write endpoints answer sporadic 500s under load"). | `client.rs:659-662`; `pipeline.rs:1162-1183` (window hunk); `push_exec/execute.rs:1083-1086`; `docs/testing_strategy.org:511-517` |
| P11 | `sync::run` returns `Succeeded` at the FIRST fresh settled cycle: `fresh_outcome` fires when the cycle counter advanced and the watched phase is `Idle` — there is **no drained-outbox requirement and no listing-settled requirement**. The cycle itself is per-board **push → pull → flush → report**, so a report implies that cycle's pushes executed — but nothing about Deck's listing cache having settled, nor about ops queued by the report ingestion itself (e.g. a pull-side reconcile plan). | `crates/taskboard-app/src/commands/sync.rs:216-237` (`fresh_outcome`), `:23-37` (`SyncOutcome` docs); `crates/taskboard-sync-nextcloud/src/actor.rs:439-443,630-668,809,909-926` |
| P12 | The oracle `common::retry` retries **only `DeckError::Server(_)` (sporadic 500s), at most 4 attempts** — an unsatisfied expectation (a 200 listing still containing the doomed card) returns immediately and fails the assertion. It is a single-read oracle, not an event-driven wait. | `crates/taskboard-app/tests/common/mod.rs:585-604` |
| P13 | The engine's `DeleteTask` arm picks on a snapshot: `task.remote.is_some()` ⇒ enqueue `LocalOp::DeleteTask`; `remote == None` ⇒ **cancel the target's queued ops via `FailOp` and enqueue NO delete** ("the server never knew the entity"). The cancel selector `op_targets_task` matches `CreateTask` too. Both arms read verbatim-identical at the GREEN commit `f1d61fa58` (checked with `git show f1d61fa58:crates/taskboard-domain/src/command.rs`). | `crates/taskboard-domain/src/command.rs:2063-2094`; `outbox.rs:298-320` |
| P14 | The journey's phase-1 standalone adds **enqueue create ops unconditionally** (`CreateStack`/`CreateTask` arms enqueue regardless of binding): at publish time the outbox already holds `CreateStack(col)`, `CreateTask(survivor)`, `CreateTask(doomed)`. The #1770 fan-out (`plan_bind_upload_population`) dedups against exactly those queued ops — the op SET is the same pre- and post-#1770; what changed is the posture and the timing machinery around it. | `command.rs:1490-1561` (fan-out dedup `queued()`), `CreateStack`/`CreateTask` arms (`command.rs:~2100-2180`); verified at `f1d61fa58` for `CreateTask` |
| P15 | `publish_on` ends in `bind_nudge_wait_reconcile` → `wait_for_adoption`, which waits only for a **fresh settled cycle (phase Idle) + binding present** — NOT for the upload's echoes to fold into the task rows, and NOT for Deck's listing cache. The ceremony's cycle(s) execute the creates server-side during the publish window. | `crates/taskboard-app/src/commands/boards.rs:768-875` (`publish_on`, `upload_local: true` at `:826`), `:1253-1290`, `:1409-1466` |
| P16 | The push executor completes a `DeleteTask` group WITHOUT the server applying it in two arms: (a) `overlay.card_of(task)` → `None` ⇒ `all_applied` (silent success); (b) delete-path 404 whose one re-resolve finds the card absent from the fresh listings ⇒ `RemoteMissing`, "which for a delete converges rather than loses". Both report `Applied` up the stack. Also: a task bucket holding BOTH a create and a delete collapses into ONE `DeleteTask` group with the create **subsumed** (never executed). | `push_exec/execute.rs:88-91,1037-1135`; `crates/taskboard-domain/src/push.rs:744-790` |
| P17 | The lane is BY DESIGN the drift detector for the floating pair (workflow header: "stable: nextcloud:35-apache + app-store Deck latest — the drift detector for the current pair"); a red here is the lane working as designed. The #1770 series landed 2026-12-22 and the 2026-12-23 scheduled run was the **first live exercise** of the publish-upload posture (the lane runs weekly only). | `.github/workflows/nextcloud-integration.yml` header comments; P8 dates |
| P18 | The dev box runs the docker tier locally by design (tier 2: "started via `docker/nextcloud-test/compose.yaml` both locally and as a CI job step"; loopback-only, throwaway, port 8370 default, `--ci` for CI). The journeys serialize via the `docker-tier` nextest group (`max-threads = 1`). | `docs/testing_strategy.org:440-456,643-645`; `scripts/nextcloud_it_setup.sh:1-30` |

## 1. The journey under test

`it_nextcloud_docker_cli_editing_push` (`it_docker.rs:435`, journey body
`:446-672`, "J5: the editing surface lands server-side"), step by step:

1. Phase 1, standalone config (no connector, tempdir db): `boards::create`,
   `stacks::add("col")`, `tasks::add("survivor")`, `tasks::add("doomed")`
   (`:457-488`). Per P14 each enqueues its create op in the local outbox.
2. Phase 2 attach: `connect::run` (login/verify) → `boards::publish`
   (creates the remote board via `DeckClient`, `BindBoard` with
   `upload_local: true`, W2 orphan sweep, then the adoption wait — P15)
   → the captured `remote_board_id` (`:490-521`).
3. The edit verbs against the bound core: `boards::rename`,
   `stacks::rename`, `stacks::move_(…, 4)`, `labels::add("urgent")`,
   `labels::edit`, `tasks::edit(survivor …)`, `tasks::label(survivor,
   "critical")`, then `tasks::delete(doomed)` (`:523-607`).
4. **One** `sync::run(…, 120s)`; the test asserts
   `Succeeded | NoWait` (`:609-622`).
5. Server-side truth via the raw `DeckClient`:
   `common::retry(|| client.stacks(remote_board_id, StackFilter::Active))`
   (`:625-628`), then the assertions: exactly 1 stack (`:629`), its title
   and order (`:630-631`), **exactly 1 card — "the doomed card is gone"**
   (`:632`), the survivor's title/duedate (`:633-635`), the card detail's
   label attachment (`:638-662`), then the local `tasks::list` shape
   (`:665-671`).

How a delete travels (measured): `tasks::delete`
(`crates/taskboard-app/src/commands/tasks.rs:712-775`) resolves the task,
snapshots the receipt, and executes `StateCommand::DeleteTask` on the
engine; the engine arm (P13) either enqueues `LocalOp::DeleteTask` (bound
arm) or cancels the target's queued ops and enqueues nothing (unbound
arm). At sync time the actor's per-board cycle plans groups
(`plan_pushes`, boards → stacks → labels → tasks → documents; a bucket
holding create+delete collapses to the delete group, P16), executes them
(push → pull → flush → report, P11), and the `DeleteTask` group executor
deletes at the overlay's ref with a one-shot 404 re-resolve tail (P16).

What `Succeeded` guarantees (P11): one cycle's report landed and no
watched board is Failed/Syncing. It does NOT guarantee: a drained outbox,
a settled Deck listing cache, or that a pull-side reconcile plan from
that cycle's pull has been executed. `NoWait` guarantees even less (a
nudge, no awaited cycle) — the test accepts it (`:619-622`) but the
`sync::run` call passes `no_wait: false` (`:613`), so in practice the
outcome here is `Succeeded`.

## 2. The oracle

`common::retry` (P12) retries 500-class errors only. The failing
assertion consumes the FIRST successful listing. So the oracle is
structurally a **single read**: if Deck answers 200 with the doomed card
still listed, the test fails immediately, no matter whether Deck's
listing cache settles a second later. Combined with P10 (Deck's listings
lag writes — documented in four places in this repo) and P11 (Succeeded
says nothing about listing settlement), the assertion at `:632` can fail
without any component being wrong about the write itself. The same
single-read pattern reads stacks at `:158` (J2) and `:397` (J4); only
`:626`-fed `:632` failed in this run.

Deck trash-model check (the brief's question): `StackFilter::Active` is
the plain `stacks` path (P9); the client filters nothing and the `Card`
model cannot even represent a `deleted` flag. Deck's card DELETE is
soft (the board-delete docstring documents the soft-delete model for
boards; the card executor's `RemoteMissing`-converges language assumes
it). If a Deck build ever began returning trashed cards inside the
active-stack listing, this exact assertion would fail with the same
shape — but P4 rules that out for THIS red (same Deck 1.19.3 both runs);
it remains a long-term fragility (backlog issue filed, §10).

## 3. The environment

- The workflow (P1) runs weekly (cron Wed 04:00 UTC) + `workflow_dispatch`,
  two legs, `fail-fast: false`. Stable = `nextcloud:35-apache` +
  app-store-latest Deck (the drift detector, P17). Floor =
  `nextcloud:33-apache` + pinned `v1.17.5`, sync-actor tests only.
- The image tag floats within major 35 (`35-apache`); Deck floats over
  the app store. The setup script (P4) installs Deck via `occ app:install`
  when `DECK_VERSION` is empty and echoes `deck <version> installed`.
- Version delta between the runs (P4): NONE observable — identical Deck
  1.19.3 string, identical NC major. The NC **point** release is NOT
  printed anywhere in either log (`status.php` is polled but its version
  is not echoed; `occ app:list` output is not dumped) — a real
  observability gap this diagnosis paid for (backlog issue filed, §10).
  A NC 35.x point bump is therefore not fully excluded, but Deck's card
  listing behaviour lives in the Deck app (identical), and the workflow
  and compose files are byte-stable across the window (P5), so the
  environment-change candidate is ranked last.
- The red run's stable job ran on `ubuntu-26.04` runner image
  `20261214.36.1`; the green run's floor job on `20261129.15.1` (the
  green stable job's runner image was not re-extracted — the jobs log
  separately; runner-image drift is generic Azure churn, not Deck).

## 4. The delta on main between the runs

Window `f1d61fa58..e2e39548a`, 461 commits (P5). On the journey's path
(P6, P7, P8):

- `crates/taskboard-sync-nextcloud/src/`: **unchanged** (planner,
  executor, client byte-identical).
- `crates/taskboard-app/tests/it_docker.rs`: **unchanged**;
  `tests/common/mod.rs`: +10 lines (typed env-lock-guard message,
  `6e230e620`).
- `crates/taskboard-app/src/commands/boards.rs`: ONLY the four
  `upload_local:` flag spellings (`043111cc9`).
- `crates/taskboard-domain/src/command.rs`: the `BindBoard` field +
  `plan_bind_upload_population` (the #1770 series, P8).
- `crates/taskboard-domain/src/pipeline.rs`: the report-fold hunks —
  dead-board habits sweep, R3 stacks/labels echo-presence, comment
  truthing (`ec60cb3c3`, `4b3c7be46`); the task-ref fold arms themselves
  did not change shape.
- `crates/taskboard-state/src/actor.rs` (+715 in the window) and the
  boot/wake commits (`99d8d5cef` #1998, `3c1bdaf4e` #2011): timing
  machinery around every verb boot — relevant to a race flip, not to a
  byte in the delete path.
- After the red run: **nothing** on this path (P7) — no fix has landed.

## 5. Ranked diagnosis candidates

### Candidate A (rank 1) — test-oracle defect: a single read racing Deck's listing-cache lag

**Claim**: every write applied correctly (the delete reached Deck); the
assertion's single listing read (P12) sampled Deck's listing before the
server's cache settled (P10), so the doomed card still appeared.

- **For**: P10 documents Deck listing lag in four independent places in
  this repo, including exactly the "listing still shows a freshly
  deleted entity" shape (the soft-deleted board "the listing may still
  list it"); P11 (Succeeded ⇒ nothing about listing settlement); P12
  (single-read oracle); the failing read happens milliseconds-to-seconds
  after the delete inside the same test process.
- **Against**: the cycle's own pull reads the listings AFTER the push
  (P11) — giving the cache one settle opportunity before the test's
  read; four consecutive green weeks then a red needs a timing flip —
  which P3 (2.649s vs 4.749s) and P8's boot/wake timing commits
  (`99d8d5cef`, `3c1bdaf4e`) plausibly supply, but nothing proves it.
- **Deciding observation** (§6): an event-driven poll on the same
  predicate settles within a bounded deadline ⇒ A confirmed. Never
  settles ⇒ B.
- **Fix shape if confirmed** (test-side, per the #2225 decision-14
  spirit the brief names): replace the single read at `:625-628` with a
  bounded predicate poll — "exactly one card and its title is
  `{run}-edited`" (equivalently: no card carries the doomed identity)
  — deadline-bounded, sleep-interval polling like the live-tier helpers
  already do (`common::retry`'s 200·attempt ms pattern; the journey is
  a real-server test, `tokio::time::pause` cannot apply). This
  **strengthens** the test under the house law ("assert terminal state,
  never transient intermediates", docs/testing_strategy.org §6.1/§9);
  it does not weaken it — if the card never disappears the test still
  fails, now with a deadline-shaped failure instead of a racy one.

### Candidate B (rank 2) — product defect: the delete converged or was never enqueued, and sync still reported success

**Claim**: the doomed card persists because no successful `DELETE` ever
happened, while every layer above reported success. Three concrete
mechanisms, all consistent with the symptom and all ending in a drained
outbox + `Succeeded`:

- **B1 — the unbound-arm race (P13, P15)**: the ceremony's adoption
  cycle(s) executed `CreateTask(doomed)` server-side during publish;
  the fold that sets `task.remote` had not landed in the engine's state
  when `tasks::delete` read its snapshot; the delete took the unbound
  arm, its `FailOp` hit an already-dequeued op (no-op), and NO
  `DeleteTask` was enqueued. The card survives forever (the pull-side
  reconcile that would clean it plans a ref-delete for a LATER cycle —
  but `sync::run` already returned, and the test's App shuts down at
  the read).
- **B2 — the silent-apply arms (P16)**: at push time the delete group's
  `card_of` missed (fold gap) ⇒ silent `all_applied`; or the DELETE
  404'd, the re-resolve's fresh listings ALSO missed the card (listing
  lag again, this time on the write path) ⇒ `RemoteMissing` converged.
- **B3 — create-echo fold gap under the new posture**: the window's
  pipeline hunks touched report application (P8); if the doomed task's
  create echo never folded into a ref under the #1770 posture, B1's
  precondition holds deterministically, not racily.
- **For**: the symptom (card present + success reported) is exactly
  what B1/B2/B3 produce; the #1770 posture landed one day before the
  red run and this lane was its first live exercise (P17); P16's arms
  exist as read.
- **Against**: B1 requires `wait_for_adoption` (phase Idle ⇒ the
  report ingested ⇒ refs folded) to have returned before the refs were
  visible — which contradicts the plain reading of P15 unless the
  fold and the phase stamp are not atomic in the engine; B2's re-resolve
  miss requires the fresh listings to miss a card the test's own read
  then finds — possible only via the same lag as A; B3 has no positive
  evidence — the window's hunks I read touch presence evidence and
  habits, not the task-ref fold.
- **Deciding observation** (§6): the sync actor's tracing in a repro
  run — whether a `deck card deleted` info line (`client.rs:1290-1296`)
  appears for the doomed card id, and whether any `DeleteTask` group
  executes at all. Never settles under poll + no delete line ⇒ B.
- **Fix shape if confirmed**: a product byte (engine delete arm or
  executor convergence rule) — **user-visible sync behaviour**, so a
  design question: stage 2 STOPS at the diagnosis and the dispatcher
  takes the ruling (§ Needs a ruling, question 2). A stage-2
  continuation on the B arm is pre-authorized ONLY for the diagnosis
  artefact (tracing evidence + a written mechanism note), never for
  the fix.

### Candidate C (rank 3) — environment change (effectively ruled down, not fully excluded)

- **For**: the lane is the drift detector (P17); the stable leg floats
  (P4); NC point releases are unobservable in the logs (§3).
- **Against**: identical Deck version string both runs (P4 — Deck owns
  card-listing behaviour); workflow/setup/compose byte-stable across
  the window (P5); the floor leg's green is uninformative for this
  surface (P1) but the stable leg ran the same pair green one week
  earlier; a NC-core point release changing Deck's card listing is
  implausible on its face.
- **Deciding observation** (§6): the repro container's resolved versions
  (`status.php` + `occ app:list`) compared against 35.0.1/1.19.x-class
  baselines, and a digest-pinned re-run if the repro contradicts A and
  B.

## 6. Reproduction protocol for stage 2

**Can the docker tier run on the dev box?** Yes — by design (P18):
tier 2 is the loopback-only throwaway compose stack, run locally and in
CI from the same files. Nothing in it needs secrets; the credentials are
throwaway values the setup mints and prints as an `export` block.

**Cost**: a test-profile compile of `taskboard-app` + its integration
harness (7.5–8.5 min on a cold scheme-D target dir per
docs/agent_dispatch.org §6 — this branch's target dir state is unknown,
check with a first incremental build); containers ~1–3 min (the
`nextcloud:35-apache` pull is warm on this box only if previously
pulled — CI pulls fresh each week); the journey itself ~3–5 s per run;
port **8370** must be free (`TASKBOARD_IT_PORT` overrides). The heavy
slot (the box's compiling concurrency) is the dispatcher's to schedule —
this planning round ran no cargo and started no container.

**Before it may run** (all binding): the dispatcher scheduled the slot;
every cargo command goes through `scripts/memory-gate.sh` (never bare);
`grep MemAvailable /proc/meminfo` respects the gate's floor; the
container named `competent_cerf` on this box is NOT ours — never touch
it; scratch never under `/tmp`.

**The deciding sequence** (stage 2 runs it; each step's verdict feeds
the next):

1. **Tier up** (from the worktree):
   `scripts/nextcloud_it_setup.sh up` (no `--ci`; it prints the export
   block — eval it into the step's shell only, never commit values).
   Record `status.php`'s version and `occ app:list`'s deck line NOW (the
   deciding observation for candidate C — the runs' logs lack them):
   `curl -s http://127.0.0.1:8370/status.php` and the setup's echoed
   deck version.
2. **Reproduce**: with the `TASKBOARD_IT_DOCKER_*` exports set and
   `RUST_LOG=debug` (the app's tracing carries the sync actor's
   `deck card deleted`/`deck stacks listed` info lines —
   `client.rs:692-710,1277-1296`):
   `scripts/memory-gate.sh cargo nextest run -p taskboard-app --run-ignored only -E 'test(it_nextcloud_docker_cli_editing_push)'`
   — up to 5 repetitions (the journeys are serialized; each ~3-5 s plus
   shared build). Capture the full output per run.
   - 0 reproductions in 5 runs ⇒ report, stop; the dispatcher decides
     (a `workflow_dispatch` run of the lane on this branch is the
     fallback environment — a tool-policy question, § Needs a ruling,
     question 4).
3. **Discriminate A vs B** on a reproduced failure (in order):
   a. From the tracing capture: did a `deck card deleted` line appear
      for the doomed card id, and did the final cycle's push execute a
      `DeleteTask` group? Yes ⇒ the delete applied ⇒ A's territory
      (listing lag). No ⇒ B's territory (never enqueued or converged
      silently).
   b. The bounded-poll probe (a TEMPORARY diagnostic — as a test-local
      change, clearly marked, or a `#[ignore]`d probe test that stage 2
      removes or converts before handoff): after the failing point, poll
      `client.stacks(remote_board_id, StackFilter::Active)` every
      500 ms up to 30 s and record when (or whether) the doomed card
      disappears. Settles ⇒ A confirmed. Never settles within 30 s ⇒
      B confirmed.
   c. For B's sub-mechanism: the same capture answers it — B1 shows the
      journey's `tasks delete` BEFORE any delete push with no
      `DeleteTask` op; B2 shows a 404 + re-resolve trace; B3 shows the
      create echo landing without the ref folding (the pull-side
      reconcile would then plan a ref-delete for a next cycle — visible
      in the planner trace).
4. **Fix per the decided arm**:
   - A: convert the probe into the fix (the event-driven predicate wait
     at `:625-628`, §5-A's shape), prove RED/GREEN: RED = revert the
     wait (single read) on the same tier and watch the failure
     reproduce (if it does not reproduce in 3 single-read runs, note
     the flake rate honestly — the RED leg may need repetition);
     GREEN = 5 consecutive passes with the wait.
   - B: NO fix lands. Stage 2 writes the mechanism note (file:line per
     step), commits the diagnostic evidence under
     `.artifacts/reports/`, and STOPS for the ruling.
5. **Teardown**: `scripts/nextcloud_it_setup.sh down`; confirm via
   `docker compose -p taskboard-it ps` (or `docker ps --filter name=taskboard-it`) that nothing remains.

## 7. Chunk cut, allowed files, gates, PR shape

ONE chunk on this lane's branch
`fix/nextcloud-lane-deleted-card-listed-2026-12-24` (already created by
the dispatcher from `origin/main` = `ce4c28f11`).

- **Covers**: the §6 reproduction + decision; the test-side fix if A
  confirms; the diagnosis artefact + stop if B confirms; the version
  evidence for C.
- **Allowed files**:
  - `crates/taskboard-app/tests/it_docker.rs` (the wait at `:625-628`
    and, if needed, a test-local poll helper next to the journey);
  - `crates/taskboard-app/tests/common/mod.rs` (ONLY if the poll helper
    is shared by more than one journey site — the sibling single-read
    sites at `:158` and `:397` are NOT in scope for this chunk unless A
    reproduces there too; a broader sweep is a follow-up issue);
  - `.artifacts/reports/2026-12-24-<topic>-report.md` (the diagnostic
    evidence note, B arm or a reproducing-run log digest);
  - NO product crate, NO workflow file, NO setup script in this chunk.
- **Tests named**: the modified journey `it_nextcloud_docker_cli_editing_push`
  (assertion mechanics at `:625-632` change; the asserted semantics do
  not — §5-A). No new test is required; if stage 2 adds a probe it is
  temporary and removed/converted before handoff. No test is weakened:
  the predicate is identical, held over a deadline.
- **Goldens**: none — no UI surface, no goldens change.
- **Gates** (in order, all through the wrappers):
  1. The docker-tier command (§6 step 2/4 spellings) — the RED/GREEN
     evidence block quotes counts and durations.
  2. If any `.rs` changed: `scripts/run-quality-gates.sh cargo nextest
     run --workspace` (~4–6 min warm; flock-defer per the discipline if
     contended). The pre-commit hooks run fmt + clippy automatically.
  3. The SonarCloud stand-in before the PR opens:
     `python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10; echo exit=$?`
     — pass iff exit 0 and no `counted` line reports >0 new lines; a
     new poll helper shaped like `common::retry` is exactly the twin
     trap (literals are normalized, identifiers are not — give the
     helper a shape no 12-line run of the existing retry shares).
- **PR shape**: one PR from this branch to `main`
  (`fix(nextcloud-lane): …` / `test(app): …` per the decided arm),
  `Closes #2358` ONLY if the chunk actually resolves it (the A arm
  does; the B arm does NOT — the PR then says "related, untouched").
  Merge class: A = tests-only, **internal-only** (nothing a user of the
  app can see) — under the operator's 2026-12-23 standing authorisation
  the dispatcher may take the recommended ruling and record it on the
  issue. B = a product byte a user can see (sync behaviour) — a design
  question, never self-served. C = tool policy (the image pin) — named
  as such in the ruling.

## 8. Stage-2 prompt (paste-ready)

> You are the stage-2 IMPLEMENTATION agent for issue #2358 on the lane
> branch `fix/nextcloud-lane-deleted-card-listed-2026-12-24`, worktree
> `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-nextcloud-lane-deleted-card-listed-2026-12-24`
> (created from origin/main = ce4c28f11). Read, in order:
> `/var/tmp/tbdisp-verify/AGENT-RULES.md`, then your stage digest
> `.artifacts/templates/stage-digests/implementer.md`, then
> `docs/agent_dispatch.org`, `AGENTS.md`, and the plan
> `.artifacts/plans/2026-12-24-nextcloud-lane-deleted-card-still-listed-plan.md`
> — the plan's §6 protocol and §7 file list bind you. THE CWD TRAP:
> your shell resets cwd on EVERY command — every command starts with
> `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-nextcloud-lane-deleted-card-listed-2026-12-24 && `.
> Never read or run anything under /home/viktoria/src/taskboard. Never
> create a worktree. Three-dot diffs only. The container named
> `competent_cerf` is not yours — never touch it. Never print, copy or
> quote the CI-ephemeral token that appears in the saved lane logs
> under /var/tmp/tbdisp-verify/lane-nci/.
>
> Long-command discipline (binding, verbatim): a subagent is killed
> after ~600s without observable activity, so long silent commands kill
> working agents. (1) The coverage trio never runs inside a subagent: a
> stage-2/stage-3 agent's gate is the pre-commit hooks (automatic) plus
> `scripts/run-quality-gates.sh cargo nextest run --workspace` (flock-safe,
> ~4–6 min; background + poll with useful work between polls if needed).
> (2) Stage 3's scope ends at PR-open. (3) Any command a subagent
> expects to exceed ~5 minutes runs backgrounded with short interleaved
> polls and useful work between polls — and you commit all landed work
> BEFORE any wait. Flock deferral (#879): when the gate lock is
> contended and no other useful work remains, never block — commit all
> landed work, report "gate deferred: lock held by <holder>", and end
> the stage. Every cargo invocation routes through
> `scripts/memory-gate.sh` — never bare cargo.
>
> Your job, per the plan §6: (1) bring the docker tier up
> (`scripts/nextcloud_it_setup.sh up`), record the resolved server
> versions (`status.php`, the echoed deck version) — the plan's
> candidate-C evidence; (2) reproduce the journey failure per §6 step 2
> with `RUST_LOG=debug` captured, up to 5 runs; (3) discriminate
> candidate A vs B per §6 step 3 (tracing first, then the bounded-poll
> probe); (4) on A: implement the plan §5-A fix (the event-driven
> predicate wait in `crates/taskboard-app/tests/it_docker.rs:625-628`,
> deadline-bounded, same asserted semantics — never weaken the test),
> prove RED/GREEN per §6 step 4, run the gates per §7, commit with
> RED/GREEN evidence in the body; (5) on B: NO product byte changes —
> write the mechanism note under `.artifacts/reports/`, commit it, and
> STOP your report at the ruling point. Allowed files: exactly the
> plan §7 list. Out-of-scope findings become `backlog:` issues (search
> first); report numbers. Report faithfully: reproduction counts,
> settle latencies, the exact commands, anything you could not
> determine. Your LAST message before you stop is your report to the
> dispatcher.

## 9. Stage-3 prompt (paste-ready)

> You are the stage-3 REVIEW agent for issue #2358 on the lane branch
> `fix/nextcloud-lane-deleted-card-listed-2026-12-24`, worktree
> `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-nextcloud-lane-deleted-card-listed-2026-12-24`.
> Read, in order: `/var/tmp/tbdisp-verify/AGENT-RULES.md`, your stage
> digest `.artifacts/templates/stage-digests/reviewer.md`,
> `docs/agent_dispatch.org`, `AGENTS.md`, and the plan
> `.artifacts/plans/2026-12-24-nextcloud-lane-deleted-card-still-listed-plan.md`
> (§7 binds your scope). THE CWD TRAP: every command starts with
> `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-nextcloud-lane-deleted-card-listed-2026-12-24 && `.
> Never read or run anything under /home/viktoria/src/taskboard. The
> container named `competent_cerf` is not yours. Never print, copy or
> quote the CI-ephemeral token in /var/tmp/tbdisp-verify/lane-nci/.
>
> Long-command discipline (binding, verbatim): a subagent is killed
> after ~600s without observable activity, so long silent commands kill
> working agents. (1) The coverage trio never runs inside a subagent: a
> stage-2/stage-3 agent's gate is the pre-commit hooks (automatic) plus
> `scripts/run-quality-gates.sh cargo nextest run --workspace` (flock-safe,
> ~4–6 min; background + poll with useful work between polls if needed).
> (2) Your scope ENDS at PR-open: you rebase, review, fix, push, open
> the PR, and report — you do NOT watch CI; the dispatcher owns
> `gh pr checks --watch`, teardown, and at-merge issue closures. (3)
> Any command expected over ~5 minutes runs backgrounded with short
> interleaved polls; commit all landed work BEFORE any wait. Flock
> deferral (#879): never block on a held lock — commit, report "gate
> deferred: lock held by <holder>", end the stage. Every cargo
> invocation routes through `scripts/memory-gate.sh` — never bare.
>
> Chunk-specific traps (from the plan): (a) the test must NOT be
> weakened — the predicate at `it_docker.rs:625-632` is identical
> (exactly one card, the survivor's identity), now held over a
> deadline; a change that widens the predicate, raises the deadline
> past the journey's 300 s wall, or swallows a never-settling listing
> as a pass is a review REJECT; (b) allowed files are exactly the plan
> §7 list — any product-crate, workflow or setup-script hunk is a
> REJECT (the B arm never landed a fix by design); (c) the single
> revert that re-reddens the test is reverting the wait to the old
> single read — name it in the PR body; (d) run the SonarCloud stand-in
> before the PR opens (`python3 -I -B /var/tmp/tbdisp-verify/dupscan.py
> "$PWD" origin/main 10; echo exit=$?` — pass iff exit 0 and no
> `counted` line above 0 new lines; quote the lines); (e) the PR body
> carries the stage-2 evidence block (reproduction counts, settle
> latency, RED/GREEN commands) and `Closes #2358` only on the A arm;
> on a B-arm handoff there is no PR — your scope is the diagnosis
> artefact's review only. Your LAST message before you stop is your
> report to the dispatcher.

## 10. Backlog duty (filed this round)

- New issue: the DeckClient `Card` model cannot represent Deck's
  soft-delete flag (`model.rs:103-152` has no `deleted` field; the
  client filters nothing, P9) — if a Deck build ever lists trashed cards
  in the active-stack listing, nothing can distinguish them. (Search
  first found no duplicate; filed after this plan lands — numbers in
  the stage report.)
- New issue: the nextcloud-it setup/CI step never echoes the resolved
  Nextcloud version (`status.php` is polled for readiness only;
  `occ app:list` is not dumped) — the NC point release behind a red run
  is unrecoverable from the log, which cost this diagnosis its
  candidate-C evidence. (No duplicate found; filed after this plan
  lands — numbers in the stage report.)

## Needs a ruling

Numbered options; ONE recommended each; the dispatcher/operator decides.

1. **The chunk's fix shape on the A arm** (recommended: option 1a).
   - 1a. Test-side event-driven wait in `it_docker.rs` (the plan §5-A
     shape), tests-only PR closing #2358. Recommended: it removes the
     single-read race, matches the house determinism law, and needs no
     product byte.
   - 1b. Also sweep the sibling single-read sites (`:158`, `:397`) in
     the same PR. Recommended against for THIS chunk: no observed
     failure there; a follow-up issue keeps the chunk small.
   - 1c. Wait for a second red occurrence before fixing anything.
     Recommended against: the mechanism is evidenced and the fix is
     small; leaving the weekly lane red re-cancels 8 tests per week.
   - **User visibility**: none — 1a changes nothing a user of the app
     can see (test-only).
2. **If the B arm confirms** (a product defect in the delete
   convergence path): the fix is a design question — it changes what a
   user can see (a deleted task's card on the server). Options: (2a)
   fix the engine's delete arm to enqueue the delete op regardless of
   the fold race; (2b) fix the executor's silent-apply arms to fail the
   cycle instead of converging; (2c) both. NOT decided here; stage 2
   stops at the diagnosis and the dispatcher carries the mechanism note
   to the operator. **User visibility: yes** — any 2x changes
   user-visible sync behaviour.
3. **The workflow image pin** (tool policy — named as such): whether to
   digest-pin `nextcloud:35-apache` (and the Deck version) on the
   stable leg. Recommended: do NOT pin — the floating pair IS the leg's
   drift-detector design (P17); if version control is wanted, ADD a
   third pinned control leg instead (a workflow cost change — the
   operator's call). This would reverse a recorded design decision if
   done as a plain pin, hence a ruling. **User visibility**: none
   (CI-only either way).
4. **A `workflow_dispatch` run of the lane on this branch** if the
   local repro cannot reproduce (tool policy — CI usage beyond the
   weekly schedule). Recommended: allowed, one dispatch run, before any
   wider debugging — it is the cheapest environment-faithful
   reproduction. **User visibility**: none.

## 11. Correction after the reproduction (2026-12-24, dispatcher) — supersedes the fix arms of §5–§9

**What the reproduction found** (the report
`.artifacts/reports/2026-12-24-nextcloud-lane-deleted-card-still-listed-diagnosis-report.md`,
which landed on `main` in PR #2367 as the commit
`docs(report): the lane red is the publish-created app-data anchor card`;
cited by subject because the landing rebases invalidated every sha this
section had named): the failure
is deterministic — 5 of 5 runs — and confirms neither candidate. The doomed card's delete reached the server
and applied (the final cycle executed its `DeleteTask` group, logged
`deck card deleted`, and folded under rule R9), and the listing does not
lag (55 polls over 30 s, two cards on every one). The second card is the
product-created `[taskboard] app-data` anchor card
(`taskboard_domain::appdata::ANCHOR_CARD_TITLE`): since #1770's
`043111cc9` (2026-12-22, inside the green→red window) the publish
posture uploads the board's app-data sidecar
(`plan_bind_upload_population`, `crates/taskboard-domain/src/command.rs`,
the `has_live_task || has_habit` gate; the plan
`.artifacts/plans/2026-12-21-bind-board-populate-plan.md`, step 6), and
the flush's `Create` ladder makes the anchor card that carries it
(`flush.rs`, `appdata.rs`). The board has held two cards since the
journey bound it; `it_docker.rs:632` counts them and fails.

So the product behaves as designed and the journey's oracle is stale: "a
published board holds exactly one card" was true only before the publish
started uploading the sidecar.

**The ruling** (dispatcher, under the operator's standing authorisation
of 2026-12-23; recorded on #2358): the fix is a test-side re-derivation
of the server-truth block — no product byte. The journey asserts the
USER's cards: the cards whose title is not `ANCHOR_CARD_TITLE`. That is
the exclusion the file's own sibling journey applies (`it_docker.rs`, the
`live_titles` closure of the move-to-files journey) and the app's task
list applies (`crates/taskboard-app/src/commands/tasks.rs`). The anchor
card's presence is neither asserted nor forbidden here: it is the
publish posture's contract, not this journey's subject, so the corrected
journey stays right whichever way that contract evolves.

**§7 as corrected.**

- **Allowed files**: `crates/taskboard-app/tests/it_docker.rs` — the
  server-truth block of `it_nextcloud_docker_cli_editing_push` (the
  listing read, the stack assertions, the card assertions and the
  card-detail read). The journey's local-truth block reads `tasks::list`,
  which already filters the anchor, and stays byte-identical. Plus this
  plan's corrections and the report. NO product crate, NO workflow file,
  NO setup script. Any other site in the file is out of scope (an issue).
- **Tests named**: the modified journey. No new test; no test weakened:
  the stack must still hold exactly one user card — the survivor, with
  its pushed due date and its attached label — and a lingering doomed
  card still fails it.
- **The corrected block asserts, in order**: one active stack, titled
  `{run}-col2`, order 4; exactly one card whose title is not the anchor
  title; that card's title is `{run}-edited` and its due date is set; the
  card-detail read uses THAT card's id — never `cards[0]`, because the
  anchor may sort on either side of the survivor; the label assignment on
  the detail read, unchanged. Each assertion message says what it guards
  (the stale "the doomed card is gone" on a count that included the
  anchor is replaced).
- **RED**: `main`'s form on the local tier — 5 of 5 already (the stage-2
  logs under `/var/tmp/tbdisp-2358-impl/run1.log` … `run5.log`); stage 2
  re-runs it once at the tip before the fix and quotes it.
- **Bite**: with the journey's `tasks::delete` call removed (throwaway;
  restored byte-exact, sha256-verified), the corrected assertion fails on
  a second user card — the doomed one — proving the oracle still catches
  the failure this issue is named for. One run; quote the line.
- **GREEN**: 5 consecutive passes with the corrected block.
- **Gates**: unchanged (§7); gate 1 is the RED / bite / GREEN block.
- **PR shape**: `test(app): the lane journey counts user cards, not the
  app-data anchor (#2358)`; `Closes #2358`. Test-only and internal-only —
  merges on green, not held. The PR carries this plan, the diagnosis
  report and the fix.

**§9 as corrected (stage 3).** The reviewer's RED revert is restoring
`main`'s server-truth block; its "no test weakened" verdict is made
against the corrected block's assertion list above; the PR body names the
diagnosis in two sentences (the delete applied; the second card is the
publish's anchor) and carries `Closes #2358`.

**Recorded for the operator, not decided here.** Since `043111cc9`,
publishing a board that holds live tasks or habits puts a visible
`[taskboard] app-data` card on the user's board in Nextcloud Deck. The
card is the sidecar's designed carrier and was already visible on every
board that used a sidecar field; the #1770 plan ordered the upload on
publish and classified that fix as "no user-visible surface change" for
taskboard's own surfaces, which filter the card. If its visibility in
Deck is unwanted, that is a separate design question; this chunk opens
none.
