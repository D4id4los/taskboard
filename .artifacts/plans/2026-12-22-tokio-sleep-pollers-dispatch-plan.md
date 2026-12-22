# tokio::time::sleep pollers rewrite — Dispatch Plan & Agent Prompts

- **Date**: 2026-12-22
- **Kind**: dispatch plan — three-stage agent prompts (planning →
  implementation → review) for the 6 chunks of the workspace-wide
  rewrite of the remaining `tokio::time::sleep` / `std::thread::sleep`
  pollers in the test suites, per the operator's decision 14 (2 + 2,
  2026-12-22). No code in this commit.
- **Origin**: issue #2225 (backlog, labels `testing` `refactoring` `p3`
  `effort:medium` `scope:existing`) and its recorded ruling (decision
  14, comment 7962126850: both classes REWRITTEN, not exempted —
  "the reason being that these changes make the intent clearer than
  simple sleep polling"); the precedent plan
  `.artifacts/plans/2026-12-22-eventually-deadline-wait-plan.md`
  (#2231, landed as `c94a24af1`) and its landed helper
  (`crates/taskboard-app/tests/core/bootstrap.rs:163`); `AGENTS.md` §5;
  `docs/testing_strategy.org` §6, §6.1, §6.2, §8, §9.
- **Status**: READY — all six chunks are dispatchable now. No chunk is
  gated on a merge or a human decision (the ruling already landed);
  chunk 1 must land before the others because it introduces the
  workspace sleep-source guard every later chunk edits. Nothing is
  deliberately deferred except the two registered-not-rewritten sleep
  classes (§4 R5/R6) and the out-of-scope surfaces named in §12.

## 0. Measured inventory (the ruling's factual basis)

Measured 2026-12-22 on `origin/main` = `5c944fcea` (fetched and
confirmed in the lane before measuring; the issue body's "~45 sites at
`5277c7b20`" and the ruling comment's "~25 + ~75" both predate today's
landings). Method: `grep -rn` over every `.rs` test target of every
crate for `tokio::time::sleep`, bare `sleep(`/`sleep_until(`,
`thread::sleep`, `interval`, and the `RetrySleep`-seam fake impls —
plus an explicit `#[cfg(test)]`-module containment check for every
`src/` hit (each hit's enclosing module read, not assumed). Doc tests:
zero sleep sites (every `///` sleep mention is prose; the workspace-wide
grep over all `.rs` lines would have caught doc-example code lines).
`tokio::time::interval`: zero uses in test files.

**Counts.** 62 in-scope sleep sites:
54 `tokio::time::sleep` (47 in `crates/*/tests/`, 7 inside
`#[cfg(test)]` modules of `src/`) + 8 `std::thread::sleep` (all in
`crates/taskboard-app/tests/`). Out of scope and excluded: the UI
journey harness (`crates/taskboard-ui-slint/tests/support/golden_manifest.rs:215`
— harness pacing, brief-excluded), the string literal in
`crates/taskboard-ui-slint/tests/inventory/ui_purity_inventory.rs:48`
(the UI crate's own banned-pattern list, not a sleep site), all
production `src/` sleeps (21 sites: timers, backoff curves, retry
loops — `crates/taskboard-app/src/focus.rs:308,442`,
`escalation.rs:880`, `config_watcher.rs:260`, `ipc/client.rs:158`,
`ui.rs:1214`, `commands/sync.rs` none outside cfg(test),
`taskboard-state/src/actor.rs:782`,
`taskboard-sync-nextcloud/src/{client.rs:43,49,actor.rs:302}`,
`taskboard-sync-files-nextcloud/src/{client.rs:51,57,actor.rs:194}` —
the ban governs tests, not the actors), the 4 test fake
implementations of the `RetrySleep` clock seam
(`crates/taskboard-sync-nextcloud/tests/suite/contract.rs:142`,
`timeout_wiremock.rs:28`, `crates/taskboard-sync-files-nextcloud/tests/suite/{client_wiremock.rs:33,timeout_wiremock.rs:30}`
— these are the sanctioned seam that lets Tier-1 contract tests avoid
sleeps entirely), and script fixtures
(`scripts/nextcloud_it_setup.sh:62`).

**The classes** (every row was read at its line, not recalled):

**Q2 — sleeps inside a paused-clock runtime. 21 sites.** All migrate
to explicit `tokio::time::advance` (ruling Q2 → 2):

| File | Sites (line: what it waits for) |
|---|---|
| `crates/taskboard-state/tests/common/mod.rs` | `:400` — the suite-wide `eventually` helper (poll+sleep(5ms) under `timeout(60s)`); **77 callers**: `suite/engine.rs` 56, `suite/reminders.rs` 18, `suite/watch_metrics.rs` 3 |
| `crates/taskboard-state/tests/suite/engine.rs` | `:213` `wait_draining` (EngineGone probe poll), `:1917` (Offline phase poll), `:3285` (bounded negative: no `StateUpdated` on a quiet day), `:4052` `quiesced_pointer` (two-sample pointer stability), `:4305` (bare sleep(20ms) "give the loop a chance" after lane closure), `:4860` (repo batch poll), `:5022` (roaming-setting row poll) |
| `crates/taskboard-state/tests/snapshots.rs` | `:516` (binding settles), `:609` (sync last_success), `:708` (persisted Offline phase), `:742` (Failed/Network phase), `:1108` (validators non-empty), `:2124` (task predicate hit), `:3303` `wait_for_outbox` (outbox length) |
| `crates/taskboard-app/tests/services/files_sync_convergence.rs` | `:305` `until` helper, `:326` (device.json poll), `:348` `until_ready` (fake serves path), `:439` (quiescence window: 300ms of no new PUTs), `:584` (A's ops-PUT poll). All six tests in the file are `start_paused = true` (`:6` count), and the `until` doc (`:298-302`) already claims "no fixed sleeps" — the comment-vs-body contradiction #2225 names |
| `crates/taskboard-app/src/commands/sync.rs` | `:777` — the publish-spam cadence loop (`loop { sleep(50ms); execute(UpdateSettings) }`) in `#[cfg(test)]`, on a `start_paused` test (the loop's own doc says "virtual time" at `:766-770`) |

**Hermetic real-clock — the §6.1 boot-exception class. 6 sites.**
These tests open a real sqlx pool / real sqlite, so `start_paused` is
forbidden for them (the standing exception, `docs/testing_strategy.org`
§6.1: bootstrap-level tests that drive the real storage open "keep the
real wall clock with bounded, predicate-with-deadline polling"). The
ban still applies (AGENTS §5 covers every sleep); the rewrite is
event-driven where an event exists, else the poll idiom with a
non-sleep yield:

| File | Sites |
|---|---|
| `crates/taskboard-app/src/bootstrap.rs` (`#[cfg(test)] mod connector_module_tests`, `:2258-3220`) | `:2544` `wait_until` helper (state poll), `:2640` (inline duplicate of the helper: `module_b.cycles() < 2` poll), `:3064` (fake WebDAV gate's ticket-decrement spin), `:3145` (`origin.parked()` poll), `:3180` (`shutdown.is_finished()` join poll) |
| `crates/taskboard-storage-sqlite/src/connect.rs` | `:1795` (pool-size probe: `while pool.size() <= 1 { sleep(5ms) }` inside `timeout(2s)`, result deliberately discarded — fires only in the mutant world) |

**Q1 — real-IO waits. 30 sites.** Rewrites per §2's idioms (ruling
Q1 → 2):

| File | Sites |
|---|---|
| `crates/taskboard-app/tests/common/mod.rs` | `:746` `wait_until` (subprocess predicate poll, doc `:738-741` states the process-tier posture) |
| `crates/taskboard-app/tests/it_docker.rs` | `:291` `eventually` helper (**12 callers**; polls engine shared state on the live tier), `:738` (daemon-ready poll), `:790` (card-pull poll), `:808` (daemon-exit `try_wait` poll), `:1862` (rename-convergence poll, 1s cadence) |
| `crates/taskboard-app/tests/cli/cli_lock.rs` | `:110` (daemon-exit `try_wait` poll after SIGTERM) |
| `crates/taskboard-app/tests/cli/cli_ipc.rs` | `:171`, `:275`, `:887` (daemon/successor exit `try_wait` polls) |
| `crates/taskboard-app/tests/cli/cli_reminders.rs` | `:829` `wait_for` helper (**3 callers**, `:910`, `:977`, `:1086` — polls `sink.len()`, a test-owned channel), `:848` `await_quiet` (3s negative quiet window; the file's doc `:836-843` records why the E-series cannot run paused: sqlx pool-acquire timeout, the §6.1 exception) |
| `crates/taskboard-app/tests/it_cli.rs` | `:282` (done-state round-trip poll against the live Deck), `:633` `wait_for_socket` (`thread::sleep` poll of socket existence) |
| `crates/taskboard-app/tests/services/ipc.rs` | `:483` (boot auth-failure settle poll, driven **through the IPC surface** the test exists to exercise) |
| `crates/taskboard-app/tests/services/web_dashboard.rs` | `:273` (port-close poll after join — cross-process fact) |
| `crates/taskboard-app/tests/core/daemon_signals.rs` | `:110` `wait_ready` (`thread::sleep` status poll), `:146` `signal_and_wait` (`thread::sleep` `try_wait` poll), `:233` `signal_and_return_while_running` (one-shot 100ms negative window) |
| `crates/taskboard-app/tests/cli/cli_tty.rs` | `:1008` (`lock_is_held` flock poll), `:1094` (ipc socket existence poll) |
| `crates/taskboard-sync-nextcloud/tests/common/sync_pair.rs` | `:152` `eventually` helper (**~22 callers**: `it_docker.rs` 21, one internal), polls engine shared state on the live tier |
| `crates/taskboard-sync-nextcloud/tests/it_docker.rs` | `:301` (card-under-stack server poll), `:542`, `:554` (done+due-date read-back polls), `:844`, `:893`, `:964` (`anchor_exists_on_server` polls) |
| `crates/taskboard-sync-nextcloud/tests/common/mod.rs` | `:528` (wall-clock-second-advance poll), `:590` (card stamp-advance poll) |

**Registered, not rewritten — "other" class. 5 sites.** The ruling
rewrites *waits*; these five sleeps do not wait for any observable
state, so they have no event-driven or deadline-poll form. They stay,
but under the guard's two-sided honesty rows (§3) with their recorded
reasons — the rule's text is not loosened, and any *new* site of any
of these shapes still REDs the guard:

| Site | Reason it is not a wait |
|---|---|
| `crates/taskboard-app/tests/common/mod.rs:593` (`retry`), `crates/taskboard-sync-nextcloud/tests/common/mod.rs:116` + `crates/taskboard-sync-files-nextcloud/tests/common/mod.rs:79` (`retrying_server_errors`) | real-server write-path `Server(500)` backoff: the production client deliberately does not retry `Server`; the spacing protects the live Deck. Nothing observable signals "the server recovered" |
| `crates/taskboard-app/tests/core/daemon_signals.rs:154` (`pacing()`), `crates/taskboard-app/tests/cli/cli_tty.rs:2064` | signal-coalescing gaps: Unix coalesces pending standard signals, so ladder triggers need a gap to count as distinct events. Both carry explicit "not a wait-for-state sleep" docs (`daemon_signals.rs:151-153`, `cli_tty.rs:2061-2063`) |

## 1. Chunks & ordering

| Chunk | Origin slice | Branch | Covers | UX coverage | Size |
|---|---|---|---|---|---|
| 1 | §0 Q2 state rows + §3 guard | `test/sleep-pollers-q2-state-suite` | `taskboard-state` tests (`common/mod.rs`, `suite/engine.rs`, `snapshots.rs`) → `advance`; introduces the workspace sleep-source guard (§3) | no UX plan in origin | M |
| 2 | §0 Q2 app rows | `test/sleep-pollers-q2-app-paused` | `files_sync_convergence.rs` (5 sites) + `src/commands/sync.rs:777` → `advance`; guard rows updated | no UX plan in origin | S |
| 3 | §0 hermetic real-clock rows | `test/sleep-pollers-hermetic-src-unit` | `src/bootstrap.rs` connector_module_tests (5) + `src/connect.rs:1795` → signal-driven / `Notify` / timeout-on-join / `yield_now`; guard rows updated | no UX plan in origin | S |
| 4 | §0 Q1 process-tier rows | `test/sleep-pollers-q1-process-tier` | daemon_signals, cli_tty, cli_lock, cli_ipc, cli_reminders, it_cli, `common/mod.rs::wait_until` — exit waits event-driven, cross-process polls consolidated; pacing rows registered | no UX plan in origin | M |
| 5 | §0 Q1 services+docker rows | `test/sleep-pollers-q1-services-docker` | `it_docker.rs` (5) + `services/ipc.rs`, `services/web_dashboard.rs`; state polls → engine-signal wait, surface polls stay as registered helpers | no UX plan in origin | S |
| 6 | §0 Q1 sync-tier rows | `test/sleep-pollers-q1-sync-tiers` | `sync-nextcloud` (`common/mod.rs`, `sync_pair.rs`, `it_docker.rs`) + `sync-files-nextcloud` (`common/mod.rs`); `sync_pair::eventually` → engine-signal wait, server polls → one poll helper, backoff rows registered | no UX plan in origin | M |

**Site arithmetic**: 15 + 6 + 6 + 17 + 7 + 11 = 62 (chunk 4 = 17:
daemon_signals 4 + cli_tty 3 + cli_lock 1 + cli_ipc 3 + cli_reminders 2
+ it_cli 2 + common/mod.rs 2). Rewrites: 54 of 62; the other 8 become
or remain registered rows (3 backoffs, 2 pacing, plus the
already-poll-shaped yields that stay inside named helpers under rows —
§3).

**Dependency graph and cut order.** Strictly serial 1 → 2 → 3 → 4 →
5 → 6. Chunk 1 introduces the guard (§3) whose row table every later
chunk edits — no later chunk may start before it lands. After that,
chunks 2–6 are file-disjoint, but they all edit the same guard file,
so parallelizing them would manufacture merge conflicts for no
wall-clock gain; serial also keeps the guard's row table in one
writer's head at a time.

*Why Q2 first (the brief's order-by-risk question)*: the hermetic Q2
suites are the cheapest to gate (single hermetic crate, no docker, no
subprocesses), the migration is mechanical (`sleep` → `advance` with
the loop structure untouched), and the guard must exist before any
other chunk touches a file it registers. Q1 last: the process tier and
docker tiers have the slowest gates and the subtlest rewrites
(child-exit events, cross-process polls), so they run once the guard
machinery and the idiom vocabulary are landed and proven by two
already-merged chunks. Within Q1: process tier (4) before services +
docker (5) — the same crate, disjoint files, increasing gate cost —
and the sync crates (6) last as a self-contained family in two other
crates.

**Dispatch mechanics** (binding, from `.artifacts/templates/dispatch-plan.md`
§1, restated): one agent session per prompt, in order (N.1 → N.2 →
N.3 within a chunk); never two agents share a worktree. Every chunk
works in `../taskboard-WT-<branch>` next to the project root (AGENTS
§8), branched off the then-current `origin/main` with `git worktree
add -b <branch> ../taskboard-WT-<branch> origin/main` (explicit
fetched start point, #1185; never `git worktree add <path> main`).
Branch names are never reused after their PR lands (AGENTS §8,
#415): a resume/second round works on `<branch>-v2`. Any agent
creating or recreating a worktree runs `scripts/worktree-doctor.sh`
from the main checkout first — nonzero exit stops the chunk. Disk
hygiene: the stage-3 agent removes the worktree as its final handoff
task (`git -C /home/viktoria/src/taskboard worktree remove --force
../taskboard-WT-<branch>`, absolute anchor, confirm via `git worktree
list`); the scheme-D branch target dir under
`/var/tmp/taskboard-target/` survives teardown.

**Shared execution model** (binding for every chunk, restated from the
dispatch-plan template §1):

0. *Backlog duty*: out-of-scope findings become `backlog:` GitHub
   issues (or comments on existing ones) the moment they are
   discovered, without asking (AGENTS §7 standing authorization);
   search first (`gh issue list --repo D4id4los/taskboard --search`).
   "No push / no PR" governs git refs only — never issues.
1. *Stage 1 — planning agent*: recreates the worktree on the chunk's
   branch, verifies this plan's premises against the current tree
   (`file:line` may have shifted after earlier chunks land — re-grep,
   re-read, correct the chunk plan with a recorded reason), writes the
   chunk plan resolving every open question with a recorded decision,
   commits it (`docs(plan): … (#2225 chunk N)`). No implementation, no
   push.
2. *Stage 2 — implementation agent*: TDD where a new test is involved
   (the guard in chunk 1 has a true RED, §3); every commit standalone
   (rebase-merge hygiene, `<type>(<module>): <short desc> (#2225
   chunk N)` + body quoting the RED/GREEN or preservation evidence);
   fast gate green per the discipline below. Does **not** push or open
   a PR. Reports deviations.
3. *Stage 3 — review agent*: begins by rebasing onto `origin/main`
   (`git fetch origin --prune`; AGENTS §8 rebase dance if anything
   stacked landed — drop already-merged duplicate commits, resolve
   only real conflicts, `push --force-with-lease` if history was
   rewritten), reviews the full post-rebase branch diff against the
   chunk's acceptance criteria + AGENTS rules + the code-quality
   mandate (§ per chunk), re-runs the fast gates, fixes every finding
   on the branch (amend/reword, never duplicate-subject fixups).
   **Its scope ends at PR-open**: push, open the PR to `main` with
   `gh`, report the URL. The dispatcher owns `gh pr checks --watch`,
   the `mergeStateStatus CLEAN` verification, teardown, and at-merge
   issue closures. `Closes #N` only for the chunk's own issue — #2225
   itself is named "related, untouched by this PR" in every body (the
   dispatcher closes it after chunk 6).
4. *Long-command discipline* (verbatim, binding for every chunk, every
   stage): a subagent is killed after ~600s without observable
   activity, so long silent commands kill working agents. The coverage
   trio never runs inside a subagent — the gate is the pre-commit
   hooks plus `scripts/run-quality-gates.sh cargo nextest run -p
   <touched crates>`; the dispatcher runs the full workspace suite
   between stage 2's landing and stage 3's ship, and CI's Code
   Coverage check runs it authoritatively on the PR. Any command
   expected to exceed ~5 minutes runs backgrounded with short
   interleaved polls and useful work between polls — commit all landed
   work BEFORE any wait. Flock deferral (#879): when the gate lock is
   contended and no other useful work remains, never block — commit
   all landed work, report "gate deferred: lock held by <holder>",
   and end the stage; the dispatcher runs the gate.
5. *Resource law*: at most 3 concurrent work-performing agents per
   box; every cargo invocation routes through `scripts/memory-gate.sh`
   (the gate's `--preflight` mode for the two commands that compile
   nothing: `cargo fmt --all -- --check`, `cargo deny check`);
   `cargo nextest list` on a cold tree keeps the default gated mode;
   never the coverage trio locally; never `cargo mutants` (AGENTS §10,
   operator ruling 2026-12-16); never edit
   `scripts/mutation-accepted.txt`.
6. *SonarCloud duplication gate*: new `.rs` code counts against the 3%
   new-code duplication ceiling; the local stand-in is
   `python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main
   10` — pass iff exit 0 and no `counted:` line reports more than 0 new
   lines. Run it before reporting and again before the PR opens; quote
   the exact lines. Chunk 1's guard file is the plan's one
   duplication-risk spot — its row table is single-line tuples (the
   `ui_purity_inventory.rs` shape, chosen so the rows do not read as
   duplicated token runs), and §3 pins its structure.
7. *CI env law*: a PR's CI is the oracle for its own environment —
   before a PR that touches anything environment-sensitive opens, run
   the touched suite once with `TASKBOARD_PTY_TEST_GAP_LOG=/var/tmp/pty-gap`
   exported in front of the wrapper (dispatcher rule 2026-12-22, PR
   #2212's first round). The chunks here touch no config/env/settings
   handling, but chunk 4 (cli_tty, pty surfaces) runs this spelling
   once before stage 3 reports.

**Code-quality mandate** (stage 3, every chunk — implementation
chunks): beyond functional review, evaluate (a) code quality: naming,
comment discipline (comments state constraints, not narration),
idiomatic use of the approved stack, no dead code or speculative
generality, test quality per AGENTS §5; (b) the Single Responsibility
Principle: the crate-role boundaries of AGENTS §2 are the SRP line — a
boundary violation is an SRP violation; (c) a single level of
abstraction per function body: a function either orchestrates named
operations or works in primitive data, never mixes. Findings are fixed
on the branch like any other finding. Additionally for this dispatch:
a review finding that a migrated wait can still miss its condition
(lost wakeup, predicate re-read gaps) is a BLOCKER, not style — the
subscribe-before-first-read rule (§2 I1) exists precisely to prevent
that class.

## 2. The four landed idioms every chunk reuses (no new wait primitives)

The dispatch invents no helper semantics; each chunk picks from these
four, all already in the tree. Naming a new helper shape in stage 2 is
a deviation — report it, don't improvise it.

**I1 — engine-signal wait (state observation; #2231's landed shape).**
The canonical text is
`crates/taskboard-app/tests/core/bootstrap.rs:163-186`: subscribe to
the engine broadcast **before** the first predicate read (no lost
wakeup), loop `pred(shared_state().load_full())`, on each
`recv()` treat `Ok(_) | Err(Lagged(_))` as "re-read the whole state"
(a lagged window cannot miss the predicate going true), treat
`Err(Closed)` as immediate conviction ("engine stopped before the
predicate was satisfied"), all inside
`tokio::time::timeout(<deadline>, …).await.expect("predicate satisfied
within the deadline")`. Zero sleeps; works identically on paused and
real clocks; strictly faster than any poll (fires at publish time).
Used by: chunk 3 (`bootstrap.rs:2544/2640` — the connector tests drive
real `App` boots), chunk 5 (`it_docker.rs::eventually` and its 12
callers), chunk 6 (`sync_pair.rs::eventually` and its ~22 callers),
chunk 2 where a predicate reads engine state. Callers do not change —
the helpers' bodies change under the same signatures and predicates.

**I2 — explicit `advance` (paused-clock stepping; the
`e2e_hermetic.rs` precedent).** The canonical text is
`crates/taskboard-sync-nextcloud/tests/suite/e2e_hermetic.rs` — the
local `eventually` at `:181-196`: a **wall-clock** deadline
(`std::time::Instant::now() + WALL_DEADLINE`, because the sync actor's
progress rides real loopback I/O that virtual time must not
short-circuit — its doc `:175-178` is the ruling's own intent
spelled) around a loop that checks the predicate and then steps
virtual time (`tokio::time::advance`). Used by: chunk 1 (all 15 state
sites — the state suite is fully paused; the `timeout(60s)` deadlines
there are *virtual* and stay virtual, per today's semantics), chunk 2
(all 6 sites — including the quiescence window `:439`, which becomes
"advance a virtual 300ms window, then count PUTs", and `:4305`'s bare
sleep, which becomes `advance(20ms)`). §6's rule holds: advance
strictly *past* a deadline (`window + 1ms`) when a re-armed timer must
fire on the trailing edge (`testing_strategy.org` §6, the #1046
observation).

**I3 — bounded event wait on a process/join (exit and join waits).**
For `tokio::process::Child` exits:
`tokio::time::timeout(deadline, child.wait()).await` replaces every
`try_wait`-poll loop (chunk 4: `cli_lock.rs:110`, `cli_ipc.rs:171`,
`:275`, `:887`; chunk 5: `it_docker.rs:808`; chunk 4's
`daemon_signals.rs:146` and blocking-file equivalents use the std
shape: reap in a spawned thread over a `std::sync::mpsc::channel` and
`recv_timeout(deadline)` — event-driven with a real deadline, no
poll). For join handles: `tokio::time::timeout(DRAIN_WALL,
&mut handle)` replaces `while !shutdown.is_finished() { sleep }`
(chunk 3: `bootstrap.rs:3180`). For test-owned channels: awaiting the
receive replaces polling the length (chunk 4:
`cli_reminders.rs::wait_for`'s three callers — `sink.recv()` under
`timeout` replaces `wait_for(|| sink.len() == 1, …)`; the helper
either changes shape to take the receiver or the callers inline the
`timeout(recv)` — stage 1 of chunk 4 picks per the sink's actual type
and records it).

**I4 — the deadline-poll idiom (cross-process facts with no
observable; the strategy's named shape).** Quoted passage,
`docs/testing_strategy.org` §8 Tier 2: "readiness is polled on
status.php until `installed:true` /with a deadline/ (§9: poll a
predicate, never sleep)"; and §6.1's standing exception: boot-level
tests that open a real pool "keep the real wall clock with bounded,
predicate-with-deadline polling". The idiom: one named helper per file
family, predicate checked first, the yield inside the helper, a real
`Instant::now()` deadline that convicts with a message naming the
wait. What changes in this dispatch is *consolidation*, not
invention: the ~20 inline poll loops collapse onto the existing
helpers (app `common::wait_until`, `it_docker::eventually`'s
non-state polls, `cli_reminders::wait_for`/`await_quiet`,
`daemon_signals::wait_ready`, `it_cli::wait_for_socket`, `cli_tty`'s
two file loops, `sync-nextcloud`'s server-poll sites onto one
file-local `poll_until_server` helper). The helper's yield for
blocking (`#[test]`) files stays `std::thread::sleep` inside the
single named helper (registered row); for async files the yield stays
`tokio::time::sleep` inside the single named helper (registered row).
Used by: chunk 4 (socket/lock/status polls), chunk 5 (`it_docker.rs:738`,
`:790`, `:1862`; `services/ipc.rs:483`; `web_dashboard.rs:273`), chunk
6 (`common/mod.rs:528`, `:590`, `it_docker.rs` six server polls).

**Non-idiom (recorded so nobody "fixes" it):** `connect.rs:1795`'s
pool-size probe (chunk 3) becomes a `tokio::task::yield_now()` spin
inside its existing `timeout(2s)` — the pool size only changes when
another task in the same runtime opens a connection, so the honest
yield is the scheduler, not the clock; the probe's result stays
deliberately discarded (it exists for the mutant world).

## 3. The workspace sleep-source guard (RED-first, two-sided honesty)

**Found, not invented**: no existing lint covers Rust test sleeps.
The closest precedents are the UI crate's purity inventory
(`crates/taskboard-ui-slint/tests/inventory/ui_purity_inventory.rs` —
a substring-count scan with a two-sided honesty rule: "every live
pattern site is covered by an explicit, issue-linked exemption whose
recorded count matches the scan exactly; a dropped count is a stale
entry (remove it in the same commit), a raised count is a new
violation") and `crates/taskboard-domain/tests/vocabulary_guards.rs`.
The CI/scripts tree has no sleep lint (checked `.github/workflows/`,
`scripts/`, `.githooks/` — the only `sleep` hits are the gate/watch
tooling's own polling and the smoke scripts).

**G — one guard, one home** (`crates/taskboard-state/tests/sleep_source_guard.rs`,
chunk 1): a source scan test that counts, per registered file, the
literal occurrences of `tokio::time::sleep` and `std::thread::sleep`
and asserts the registered count exactly. Registered file set (read
via paths relative to `env!("CARGO_MANIFEST_DIR")` + `../..`; the
walk is an explicit sorted list so an unregistered new file cannot
slip past — a *new* test file defaults to required-count 0, so any
sleep it carries REDs the guard):

- `crates/taskboard-state/tests/**/*.rs` (walk; terminal state: zero)
- `crates/taskboard-app/tests/**/*.rs` (walk, including `cli/`,
  `core/`, `services/`, `common/`)
- `crates/taskboard-app/src/bootstrap.rs`,
  `crates/taskboard-app/src/commands/sync.rs` (named src files; their
  terminal state is zero — no production sleeps live in either)
- `crates/taskboard-storage-sqlite/src/connect.rs` (terminal zero)
- `crates/taskboard-sync-nextcloud/tests/**/*.rs` (walk)
- `crates/taskboard-sync-files-nextcloud/tests/**/*.rs` (walk)

Production `src/` files beyond the two named ones are deliberately
**not** registered (the ban governs tests; the actors' timers and
retry curves are production behaviour — §0). A registered row carries:
path, count, and a one-line reason naming the sanctioned shape (the
`ui_purity_inventory.rs:34-50` single-line-tuple table shape, so the
Sonar gate sees tuples, not duplicated prose blocks).

**RED-first protocol (chunk 1, in the guard's own commit).** Stage 2
writes the guard in its zero-rows form first, runs it against the
untouched tree, and quotes the RED output in the commit body (it
fails listing every unregistered site — 62 rows' worth of counts).
Then the same commit adds the honest rows (today's per-file counts)
and quotes the GREEN run. This is the brief's "RED first … GREEN when
the last site migrates" without ever leaving a landed commit red:
zero-assertion RED evidence first, rows GREEN second, rows shrinking
chunk by chunk, exemption table deleted in chunk 6 when every
registered file sits at its terminal count.

**Bite proofs (chunk 1 stage 2, scratch patches, never committed,
restored byte-exact; outputs quoted in the commit body and stage
report):**

- **Bite A — raised count**: re-add one `tokio::time::sleep` to
  `crates/taskboard-state/tests/common/mod.rs::eventually` (reverting
  chunk 1's own migration in the scratch patch). Expected: the guard
  FAILS with a raised-count mismatch on that file.
- **Bite B — stale row**: delete a site without deleting its row (e.g.
  advance-migrate `snapshots.rs:516` in the scratch patch while its
  row still says 7). Expected: FAIL with a dropped-count/stale-entry
  message — the two-sided rule bites in both directions.
- **Bite C — unregistered file**: add a new test file under
  `crates/taskboard-app/tests/` containing one `tokio::time::sleep`.
  Expected: FAIL as an unregistered count.

**The Q2 zero goal**: chunks 1–2 drive the Q2 surfaces to literal
zero (`advance` replaces every sleep in the state suite, the
convergence file, and `commands/sync.rs`), so after chunk 2 the guard
asserts those files at 0 with no rows. The Q1 surfaces carry
permanent rows only for the §0 "other" class (3 backoff helpers, 2
pacing sites) and the single-yield poll helpers (I4) — each with its
one-line reason. Steady state after chunk 6: every registered count
is either 0 or accounted by a reason row; any new sleep anywhere in
the registered set fails CI loudly.

## 4. Chunk 1 — Q2 state suite + the guard (`test/sleep-pollers-q2-state-suite`)

- **Covers**: §0 Q2 rows for `crates/taskboard-state/tests/`
  (`common/mod.rs:400`, `suite/engine.rs:213,1917,3285,4052,4305,4860,5022`,
  `snapshots.rs:516,609,708,742,1108,2124,3303`) — 15 sites; §3's
  guard (`crates/taskboard-state/tests/sleep_source_guard.rs`, new)
  with the full row table. **Non-goals**: no caller edits (the 77
  `eventually` call sites keep their signatures, predicates, deadlines
  and expect messages); no app/sqlite/sync files; no production
  files; no insta snapshot content change (the state content is
  bit-identical); no new wait helper.
- **Decisions (binding)**:
  - **D1.1**: every migrated site is the mechanical spelling
    `tokio::time::sleep(d)` → `tokio::time::advance(d)` (import path
    per file's existing style), loop structure, predicate, deadline
    constants and conviction messages unchanged. The state suite's
    `timeout(60s)` / `timeout(200ms)` guards stay *virtual* — that is
    today's semantics (a sleep on a paused runtime advances the same
    virtual clock the timeout measures).
  - **D1.2**: `engine.rs:4305` (the bare "give the loop a chance"
    sleep) becomes `advance(20ms)` plus one comment line naming the
    step as the observation step for the lane-closure; the assertion
    after it is unchanged.
  - **D1.3**: `engine.rs:3285` (bounded negative) keeps
    `timeout(200ms)` + `expect_err`; only the yield spelling changes.
  - **D1.4**: the guard lands here per §3 (RED-first protocol, rows =
    today's measured counts, bites A/B/C).
- **Allowed diff** (the whole diff): the three state test files'
  sleep lines (+ their `advance` import lines), the `until`-adjacent
  doc comments only where they describe the wait mechanism
  (`common/mod.rs:398-399` — "paused-time deadline" prose updated to
  name `advance`), and the new guard file. Nothing else.
- **Named tests**: new `crates/taskboard-state/tests/sleep_source_guard.rs`
  (the guard, §3). Preservation set (unchanged names and count,
  verified by `scripts/memory-gate.sh cargo nextest list -p
  taskboard-state` before and after): the whole `taskboard-state`
  suite — 15 touched files' tests included
  (`engine.rs`'s 84 paused tests, `snapshots.rs`' 13, the reminders
  and watch_metrics members through the helper).
- **Gates**: `scripts/run-quality-gates.sh cargo nextest run -p
  taskboard-state` (hermetic; the crate's whole suite, never a
  subset). Hooks carry fmt + clippy. No docker, no env law step.
- **Sibling overlap**: none — chunk 1 is the only writer of
  `crates/taskboard-state/tests/**` in this dispatch.
- **Proof protocol** (stage 2 quotes in the commit body; the #2231
  D4/D6 shape — preservation proof, no RED/GREEN pair except the
  guard's):
  1. Guard RED (zero-rows run against the untouched tree) then GREEN
     (rows added) — verbatim outputs.
  2. Preservation: `nextest list -p taskboard-state` before/after —
     identical test sets; quote both counts.
  3. Suite green before and after: `nextest run -p taskboard-state`
     pass/fail counts on the stub tree and the final tree.
  4. Bite A/B/C per §3 (scratch patches, restored byte-exact).
  5. One timing sanity note: the touched tests' wall times
     before/after (advance is never slower than auto-advance; record,
     don't assert).

**Prompt 1.1 (planning):**

```text
You are the stage-1 PLANNING agent for chunk 1 of the tokio-sleep
pollers rewrite (#2225, "Q2 state suite + the guard", branch
test/sleep-pollers-q2-state-suite) in the taskboard repo.

1. Read your stage digest .artifacts/templates/stage-digests/planner.md
   first, then AGENTS.md, docs/testing_strategy.org §6/§6.1/§6.2/§9,
   docs/agent_dispatch.org, the dispatch plan
   .artifacts/plans/2026-12-22-tokio-sleep-pollers-dispatch-plan.md
   §0-§4 (chunk 1), and the #2231 precedent plan
   .artifacts/plans/2026-12-22-eventually-deadline-wait-plan.md.
2. Run scripts/worktree-doctor.sh from the project root
   /home/viktoria/src/taskboard first (nonzero exit = a resource floor
   is breached: STOP and report instead of planning), then create the
   worktree: git fetch origin --prune && git worktree add -b
   test/sleep-pollers-q2-state-suite
   ../taskboard-WT-test-sleep-pollers-q2-state-suite origin/main
   (never without -b, never off local main). Verify the premises of
   dispatch-plan §0's chunk-1 rows by re-reading every cited line in
   the fresh worktree — line numbers may have shifted after later
   landings; re-grep "tokio::time::sleep" over
   crates/taskboard-state/tests/ and reconcile the count (15 expected).
3. Write the chunk plan at
   .artifacts/plans/2026-12-22-sleep-pollers-q2-state-suite-plan.md:
   the verified premise table (file:line as found), the exact
   sleep->advance mapping per site, the guard file's design (§3:
   registered file list, row tuples, walk-vs-named files, the
   RED-first protocol, bites A/B/C), and the preservation set. Resolve
   every open question with a recorded decision; deviations from the
   dispatch plan need a recorded reason.
4. Commit it: docs(plan): chunk 1 of the sleep-pollers rewrite
   (#2225). Do not implement; do not push.
5. Backlog issues: open/comment on `backlog:` GitHub issues
   autonomously for any out-of-scope finding (AGENTS §7 standing
   authorization) — search first with
   `gh issue list --repo D4id4los/taskboard --search`; list the issue
   numbers in your report.

Report: plan path, premise corrections if any, risks, estimated diff
size.
```

**Prompt 1.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk 1 of the
tokio-sleep pollers rewrite (#2225, "Q2 state suite + the guard") in
the worktree ../taskboard-WT-test-sleep-pollers-q2-state-suite
(branch test/sleep-pollers-q2-state-suite). Recreate the worktree on
that branch if missing (git fetch origin --prune; git worktree add -b
<branch> ../taskboard-WT-<branch> origin/main; if the branch or its
worktree path's PR already landed, use <branch>-v2 per AGENTS §8).

1. Read AGENTS.md, docs/testing_strategy.org §6/§6.1/§6.2/§9, the
   dispatch plan
   .artifacts/plans/2026-12-22-tokio-sleep-pollers-dispatch-plan.md
   §0-§4, and the chunk plan
   .artifacts/plans/2026-12-22-sleep-pollers-q2-state-suite-plan.md.
2. Implement exactly per the plans. LONG-COMMAND DISCIPLINE (binding):
   a subagent is killed after ~600s without observable activity — any
   command expected to exceed ~5 minutes runs backgrounded with short
   interleaved polls and useful work between polls; commit all landed
   work BEFORE any wait; if the gate lock is contended and no useful
   work remains, commit and report "gate deferred: lock held by
   <holder>" and end the stage. EVERY cargo invocation routes through
   scripts/memory-gate.sh (never bare cargo; --preflight only for the
   two no-compile commands: cargo fmt --all -- --check and cargo deny
   check); the suite gate is
   scripts/run-quality-gates.sh cargo nextest run -p taskboard-state.
   Never the coverage trio; never cargo mutants; never --no-verify.
3. Order of work (TDD where a new test is involved): (a) write the
   guard in zero-rows form; run it gated; quote the RED output
   listing today's unregistered counts. (b) Add the honest row table
   (today's per-file counts, single-line tuples per §3); quote the
   GREEN run. (c) Commit this as test(state): the workspace
   sleep-source guard (#2225 chunk 1) with the RED and GREEN outputs
   in the body. (d) Migrate the 15 Q2 sites sleep->advance per D1.1-
   D1.3, drop the state rows to zero in the same commit, run bites
   A/B/C as scratch patches (never committed; restore byte-exact;
   quote outputs), and commit as test(state): the state suite steps
   virtual time explicitly (#2225 chunk 1) with the preservation
   evidence (nextest list before/after, suite pass/fail before/after,
   bite outputs). Every commit standalone (rebase-merge hygiene).
4. Run the chunk gate (scripts/run-quality-gates.sh cargo nextest run
   -p taskboard-state) and make it green. Also
   scripts/memory-gate.sh --preflight cargo fmt --all -- --check.
5. No push, no PR — shipping is stage 3's last task. Never touch main.
6. Backlog issues: open/comment autonomously for any out-of-scope
   finding; list the numbers.

Report: per-gate results, the RED/GREEN quotes, bite outputs, any
deviation from the plan and why.
```

**Prompt 1.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk 1 of the tokio-sleep
pollers rewrite (#2225, branch test/sleep-pollers-q2-state-suite).

1. Read your stage digest .artifacts/templates/stage-digests/reviewer.md
   first, then AGENTS.md, docs/testing_strategy.org §6/§6.1/§6.2/§9,
   the dispatch plan §0-§4 (chunk 1), and the chunk plan; then begin
   by rebasing: git fetch origin --prune, rebase the branch onto
   origin/main (AGENTS §8 rebase dance if needed; --force-with-lease
   push only if history was rewritten), then review the full
   post-rebase diff (git diff origin/main...HEAD).
2. Functional focus — this chunk's specific traps: (a) an advance
   that steps PAST a re-armed timer's deadline only where a trailing
   edge must fire (testing_strategy §6, the +1ms rule) — check every
   migrated loop for a timer re-armed at now+window inside the loop;
   (b) negative waits (engine.rs:3285) must keep timeout+expect_err
   semantics exactly — a negation flipped is a wrong test that can
   pass vacuously; (c) the guard's row counts must match the tree at
   every commit (a row dropped in a later commit than its site's
   migration leaves an intermediate red commit under rebase merges);
   (d) no caller of `eventually` changed — predicates, deadlines,
   expect messages byte-identical; (e) no insta snapshot content
   changed.
3. Code-quality mandate (full text, binding): beyond functional
   review, evaluate (a) code quality: naming, comment discipline
   (comments state constraints, not narration), idiomatic use of the
   approved stack, no dead code or speculative generality, test
   quality per AGENTS §5; (b) the Single Responsibility Principle:
   the crate-role boundaries of AGENTS §2 are the SRP line — a
   boundary violation is an SRP violation; (c) a single level of
   abstraction per function body. A review finding that a migrated
   wait can still miss its condition (lost wakeup, predicate re-read
   gaps) is a BLOCKER, not style.
4. Re-run the chunk gate yourself
   (scripts/run-quality-gates.sh cargo nextest run -p
   taskboard-state) and the preflight fmt check; any failure is a
   finding. LONG-COMMAND DISCIPLINE applies to you verbatim (see the
   dispatch plan §1 item 4): background long commands, commit landed
   work before waits, defer on a contended lock.
5. Fix every issue directly on the branch (amend/reword — no
   duplicate-subject fixups).
6. Ship: run the duplication stand-in
   `python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main
   10; echo exit=$?` (pass iff exit 0 and no `counted:` line reports
   more than 0 new lines; quote the lines), push the branch, open the
   PR to main with gh (body: the chunk's scope, the proof evidence;
   `Closes` nothing — issue #2225 stays open until chunk 6; name it
   "related"), then report. Do NOT watch CI — the dispatcher owns
   `gh pr checks --watch`, the mergeStateStatus CLEAN verification,
   teardown, and at-merge issue closures.
7. Backlog issues: open/comment autonomously; list the numbers.
8. Teardown: from the project root, git -C /home/viktoria/src/taskboard
   worktree remove --force
   ../taskboard-WT-test-sleep-pollers-q2-state-suite (confirm via
   git worktree list).

Report: verdict, findings (functional + mandate), what you fixed, PR
URL, worktree-removed confirmation. Never merge; never touch main.
```

## 5. Chunk 2 — Q2 app surfaces (`test/sleep-pollers-q2-app-paused`)

- **Covers**: §0 Q2 rows `files_sync_convergence.rs:305,326,348,439,584`
  and `src/commands/sync.rs:777` — 6 sites; the guard's rows for
  those two files drop to 0. **Non-goals**: no fake
  (`FakeFilesTransport`) seam changes; no production app code; no
  wall-deadline removals; no other app test file.
- **Decisions (binding)**:
  - **D2.1**: the I2 shape (`e2e_hermetic.rs:175-196` precedent):
    each `until`/`until_ready`/inline poll keeps its
    `std::time::Instant` wall deadline (the actors' progress rides
    real loopback I/O — virtual time must not short-circuit it) and
    swaps its yield to `tokio::time::advance`.
  - **D2.2**: the quiescence window (`:439`) becomes an explicit
    virtual window — advance the window's duration in steps (stepping
    choice recorded by stage 1; e.g. `advance(10ms)` × 30), then
    count the PUTs; the assertion (no new PUTs across the window)
    unchanged. The wall-clock window loop disappears.
  - **D2.3**: `commands/sync.rs:777` spam loop: `sleep(50ms)` →
    `advance(50ms)`; the Err-break exit condition unchanged; its doc
    ("virtual time") becomes literally true.
  - **D2.4**: the `until` doc (`:298-302`) is rewritten to describe
    advance stepping under the wall deadline — the comment-vs-body
    contradiction #2225 names resolves itself.
- **Allowed diff**: those two files' wait lines + doc lines + the
  guard's two rows. Nothing else.
- **Named tests**: `files_sync_convergence`'s six tests and
  `commands/sync`'s tests keep identical names/counts (preservation
  set via `nextest list -p taskboard-app`).
- **Gates**: `scripts/run-quality-gates.sh cargo nextest run -p
  taskboard-app` (the crate's whole suite; the docker-tier members
  skip locally without their env and validate on CI).
- **Sibling overlap**: none (chunk 2 is the only writer of these two
  files; the guard file is chunk-1-landed and serially owned).
- **Proof protocol**: preservation (nextest list before/after,
  identical sets), suite green before/after (quote counts), one bite:
  scratch-revert one advance back to sleep → the guard REDs with a
  raised count on that file (quote), restore. No RED/GREEN pair
  otherwise (no behaviour change; #2231 D4/D6 shape).

**Prompt 2.1 (planning):**

```text
You are the stage-1 PLANNING agent for chunk 2 of the tokio-sleep
pollers rewrite (#2225, "Q2 app surfaces", branch
test/sleep-pollers-q2-app-paused).

1. Read your stage digest
   .artifacts/templates/stage-digests/planner.md first, then
   AGENTS.md, docs/testing_strategy.org §6/§6.1, the dispatch plan
   .artifacts/plans/2026-12-22-tokio-sleep-pollers-dispatch-plan.md
   §0-§5 (chunk 2), and the advance precedent
   crates/taskboard-sync-nextcloud/tests/suite/e2e_hermetic.rs:175-196.
2. PRECONDITION: chunk 1 must have landed (the guard file
   crates/taskboard-state/tests/sleep_source_guard.rs exists on
   origin/main). Verify with `git fetch origin --prune` and
   `git cat-file -e origin/main:crates/taskboard-state/tests/sleep_source_guard.rs`;
   if it does not hold, STOP and report instead of planning.
3. Run scripts/worktree-doctor.sh from /home/viktoria/src/taskboard
   (nonzero exit = STOP and report), then create the worktree:
   git worktree add -b test/sleep-pollers-q2-app-paused
   ../taskboard-WT-test-sleep-pollers-q2-app-paused origin/main.
   Verify §0's chunk-2 premises in the fresh worktree (re-read the
   six cited lines; line numbers may have shifted after chunk 1).
4. Write the chunk plan at
   .artifacts/plans/2026-12-22-sleep-pollers-q2-app-paused-plan.md:
   verified premises, the per-site advance mapping (D2.1-D2.4), the
   quiescence-window stepping choice with its rationale, the guard
   row updates, the preservation set. Resolve every open question
   with a recorded decision; deviations need a recorded reason.
5. Commit it: docs(plan): chunk 2 of the sleep-pollers rewrite
   (#2225). Do not implement; do not push.
6. Backlog issues per AGENTS §7 standing authorization (search
   first); list the numbers.

Report: plan path, premise corrections, risks, estimated diff size.
```

**Prompt 2.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk 2 of the
tokio-sleep pollers rewrite (#2225, "Q2 app surfaces") in
../taskboard-WT-test-sleep-pollers-q2-app-paused (branch
test/sleep-pollers-q2-app-paused). Recreate the worktree on that
branch if missing (never reuse a landed branch name — <branch>-v2 per
AGENTS §8).

1. Read AGENTS.md, docs/testing_strategy.org §6/§6.1, the dispatch
   plan §0-§5, and the chunk plan
   .artifacts/plans/2026-12-22-sleep-pollers-q2-app-paused-plan.md.
2. Implement exactly per the plans: migrate the six sites per
   D2.1-D2.4, drop the guard's rows for the two files to 0 in the
   SAME commit as their migrations (no intermediate red commit under
   rebase merges). LONG-COMMAND DISCIPLINE (binding): any command
   expected to exceed ~5 minutes runs backgrounded with short
   interleaved polls and useful work between polls; commit all landed
   work BEFORE any wait; defer on a contended gate lock ("gate
   deferred: lock held by <holder>") instead of blocking. EVERY cargo
   invocation routes through scripts/memory-gate.sh; the suite gate is
   scripts/run-quality-gates.sh cargo nextest run -p taskboard-app.
   Never the coverage trio; never cargo mutants; never --no-verify.
3. Proof (quote in the commit body): nextest list -p taskboard-app
   before/after (identical sets), suite pass/fail before/after, and
   the bite: scratch-revert one advance back to sleep, run the guard
   (cargo test -p taskboard-state --test sleep_source_guard through
   scripts/memory-gate.sh), quote the raised-count RED, restore
   byte-exact.
4. Run the chunk gate and make it green; also
   scripts/memory-gate.sh --preflight cargo fmt --all -- --check.
5. No push, no PR. Never touch main.
6. Backlog issues autonomously; list the numbers.

Report: per-gate results, proof quotes, any deviation and why.
```

**Prompt 2.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk 2 of the tokio-sleep
pollers rewrite (#2225, branch test/sleep-pollers-q2-app-paused).

1. Read your stage digest
   .artifacts/templates/stage-digests/reviewer.md first, then
   AGENTS.md, the dispatch plan §0-§5 (chunk 2), and the chunk plan;
   begin by rebasing onto origin/main (fetch --prune; AGENTS §8
   rebase dance if needed), then review the full post-rebase diff.
2. Functional focus: (a) the wall deadlines survived (Instant::now
   based) — an advance-only loop with no wall deadline hangs forever
   on an actor wedge instead of failing; (b) the quiescence window's
   stepping must actually let the actors run (advance awaits pending
   tasks — verify no busy-check between advances that could starve
   them); (c) the commands/sync.rs spam loop's Err-break unchanged;
   (d) guard rows for both files are 0 and the guard is green; (e) no
   test renamed, no predicate changed, no assertion weakened.
3. Code-quality mandate (full text, binding): see dispatch plan §1 —
   code quality, SRP crate boundaries, single level of abstraction;
   plus: a wait that can miss its condition is a BLOCKER.
4. Re-run the chunk gate yourself
   (scripts/run-quality-gates.sh cargo nextest run -p taskboard-app)
   and the preflight fmt check; any failure is a finding.
   LONG-COMMAND DISCIPLINE applies to you verbatim (dispatch plan §1
   item 4).
5. Fix every issue on the branch (amend/reword — no duplicate-subject
   fixups).
6. Ship: dupscan stand-in
   (`python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main
   10; echo exit=$?` — pass iff exit 0 and no counted line > 0; quote),
   push, open the PR (scope + evidence; no `Closes` — #2225 stays
   open; name it "related"), report. Do NOT watch CI — the dispatcher
   owns checks/teardown/closures.
7. Backlog issues autonomously; list the numbers.
8. Teardown: git -C /home/viktoria/src/taskboard worktree remove
   --force ../taskboard-WT-test-sleep-pollers-q2-app-paused (confirm
   via git worktree list).

Report: verdict, findings, fixes, PR URL, worktree-removed
confirmation. Never merge; never touch main.
```

## 6. Chunk 3 — hermetic real-clock src unit tests (`test/sleep-pollers-hermetic-src-unit`)

- **Covers**: §0 hermetic rows —
  `crates/taskboard-app/src/bootstrap.rs:2544,2640,3064,3145,3180`
  (inside `#[cfg(test)] mod connector_module_tests`) and
  `crates/taskboard-storage-sqlite/src/connect.rs:1795` — 6 sites;
  guard rows for both files drop to 0. **Non-goals**: no production
  code outside `#[cfg(test)]` blocks; no new crate; no change to the
  §6.1 exception itself (these tests stay on the real wall clock).
- **Decisions (binding)**:
  - **D3.1**: `:2544` `wait_until` → I1 (the tests drive real `App`
    boots; `app.engine.subscribe()` is the #2231 helper's exact
    seam). Predicates and deadlines unchanged.
  - **D3.2**: `:2640`'s inline poll reads the **fake module's**
    atomic cycle counter, not engine state — I1 does not apply.
    `FakeModule` (test-module code) gains a cycle-observation seam
    (`tokio::sync::watch` carrying the cycle count, or a `Notify`
    fired per cycle — stage 1 picks and records). The wait becomes
    `timeout(5s, watch-changed-until-cycles >= 2)`-shaped; the wall
    deadline and the `a ran no cycle` counter-assertion unchanged.
    Test-module code only — the "no production byte" law is not
    triggered; the bite (delete the seam's notify/send → the wait
    times out → test fails) carries the weight.
  - **D3.3**: `:3064` gate ticket spin and `:3145` parked poll: the
    gate/origin structs (test-module code) gain `Notify`/`watch`
    wakes fired at the park and release points; the guarded
    decrement's wrap-protection comment (`:3053-3061`) and the
    single-waiter semantics are preserved in the event-driven form
    (stage 1 spells the registration-before-check ordering to avoid
    the lost-wakeup: check, register, re-check, await).
  - **D3.4**: `:3180` → `tokio::time::timeout(DRAIN_WALL, &mut
    shutdown)` on the JoinHandle; the `elapsed < 1s` drain-budget
    assertion after it is unchanged (not weakened).
  - **D3.5**: `connect.rs:1795` → `tokio::task::yield_now()` spin
    inside the existing `timeout(2s)`; the discarded-result semantics
    (`let _ =`) unchanged — the probe exists for the mutant world.
  - **D3.6**: these files keep the real wall clock (§6.1); nothing
    here introduces `pause`/`advance`.
- **Allowed diff**: the two src files' `#[cfg(test)]` blocks + the
  guard's two rows. Nothing else.
- **Named tests**: `two_connectors_live_simultaneously_over_the_named_registry`
  and the connector_module_tests members; the sqlite suite's
  connection-probe test. Preservation set via `nextest list -p
  taskboard-app -p taskboard-storage-sqlite`.
- **Gates**: `scripts/run-quality-gates.sh cargo nextest run -p
  taskboard-app -p taskboard-storage-sqlite`.
- **Sibling overlap**: none (serial; chunks 4-6 do not touch these
  files).
- **Proof protocol**: preservation (list before/after, identical
  sets), suite green before/after, two bites: (B1) delete the
  FakeModule seam's wake → the cycles-2 wait times out, test fails;
  (B2) in connect.rs, scratch-revert yield_now to the old sleep —
  guard REDs raised-count (quote), restore. Note in the report: the
  sleeps' *timing* behaviour is preserved (the waits are faster or
  equal; wall deadlines unchanged).

**Prompt 3.1 (planning):**

```text
You are the stage-1 PLANNING agent for chunk 3 of the tokio-sleep
pollers rewrite (#2225, "hermetic real-clock src unit tests", branch
test/sleep-pollers-hermetic-src-unit).

1. Read your stage digest
   .artifacts/templates/stage-digests/planner.md first, then
   AGENTS.md, docs/testing_strategy.org §6/§6.1 (the boot-level
   standing exception — these tests STAY on the wall clock), the
   dispatch plan §0-§6 (chunk 3), and the #2231 landed helper
   crates/taskboard-app/tests/core/bootstrap.rs:156-186.
2. PRECONDITION: chunks 1-2 landed (the guard file exists on
   origin/main and its app rows show files_sync_convergence and
   commands/sync at 0). Verify in the fetched origin/main; if not,
   STOP and report.
3. Run scripts/worktree-doctor.sh from /home/viktoria/src/taskboard
   (nonzero = STOP and report), then create the worktree: git
   worktree add -b test/sleep-pollers-hermetic-src-unit
   ../taskboard-WT-test-sleep-pollers-hermetic-src-unit origin/main.
   Verify §0's chunk-3 premises (re-read the six cited lines and
   their enclosing modules).
4. Write the chunk plan at
   .artifacts/plans/2026-12-22-sleep-pollers-hermetic-src-unit-plan.md:
   verified premises; per-site mechanism (D3.1-D3.6); for D3.2/D3.3
   the exact seam shape (watch vs Notify) with the lost-wakeup
   ordering spelled (check, register, re-check, await); the bite
   experiments; the preservation set. Recorded decisions throughout;
   deviations need a recorded reason.
5. Commit it: docs(plan): chunk 3 of the sleep-pollers rewrite
   (#2225). Do not implement; do not push.
6. Backlog issues per standing authorization; list the numbers.

Report: plan path, premise corrections, risks, estimated diff size.
```

**Prompt 3.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk 3 of the
tokio-sleep pollers rewrite (#2225, "hermetic real-clock src unit
tests") in ../taskboard-WT-test-sleep-pollers-hermetic-src-unit
(branch test/sleep-pollers-hermetic-src-unit). Recreate the worktree
on that branch if missing (never a landed branch name — <branch>-v2).

1. Read AGENTS.md, docs/testing_strategy.org §6/§6.1, the dispatch
   plan §0-§6, and the chunk plan
   .artifacts/plans/2026-12-22-sleep-pollers-hermetic-src-unit-plan.md.
2. Implement exactly per the plans. Touch ONLY #[cfg(test)] blocks of
   the two src files (+ the guard's rows). Every seam (D3.2/D3.3)
   lands with its lost-wakeup ordering spelled. LONG-COMMAND
   DISCIPLINE (binding): background anything >~5 min, commit landed
   work before waits, defer on a contended lock. EVERY cargo
   invocation through scripts/memory-gate.sh; suite gate:
   scripts/run-quality-gates.sh cargo nextest run -p taskboard-app -p
   taskboard-storage-sqlite. Never the coverage trio; never cargo
   mutants; never --no-verify.
3. Proof (quote in commit bodies): nextest list before/after
   (identical sets); suite green before/after; bite B1 (delete the
   FakeModule wake — the wait times out, test fails; restore); bite
   B2 (scratch-revert yield_now — guard REDs; restore). Commits
   standalone; the guard row drops ride the same commits as their
   site migrations.
4. Run the chunk gate green; plus scripts/memory-gate.sh --preflight
   cargo fmt --all -- --check.
5. No push, no PR. Never touch main.
6. Backlog issues autonomously; list the numbers.

Report: per-gate results, proof quotes, deviations and why.
```

**Prompt 3.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk 3 of the tokio-sleep
pollers rewrite (#2225, branch test/sleep-pollers-hermetic-src-unit).

1. Read your stage digest
   .artifacts/templates/stage-digests/reviewer.md first, then
   AGENTS.md, docs/testing_strategy.org §6/§6.1, the dispatch plan
   §0-§6, and the chunk plan; rebase onto origin/main first, then
   review the full post-rebase diff.
2. Functional focus: (a) NO production byte outside #[cfg(test)]
   changed — diff every hunk against its enclosing module; (b) the
   Notify/watch seams cannot lose a wakeup: registration must precede
   the final condition check (check, register, re-check, await) at
   every seam; (c) the wrap-protection comment at bootstrap.rs
   :3053-3061 must still be true of the migrated gate (the guarded
   decrement's single-waiter contract preserved); (d) the drain-budget
   assertion (elapsed < 1s) unchanged; (e) connect.rs's probe still
   discards its result and still bounds at 2s; (f) no pause/advance
   introduced — §6.1 keeps these tests on the wall clock; (g) guard
   rows 0 and green.
3. Code-quality mandate (full text, binding): see dispatch plan §1 —
   code quality, SRP crate boundaries, single level of abstraction;
   plus: a wait that can miss its condition is a BLOCKER.
4. Re-run the chunk gate yourself (scripts/run-quality-gates.sh cargo
   nextest run -p taskboard-app -p taskboard-storage-sqlite) and the
   preflight fmt check; any failure is a finding. LONG-COMMAND
   DISCIPLINE applies to you verbatim (dispatch plan §1 item 4).
5. Fix every issue on the branch (amend/reword — no duplicate-subject
   fixups).
6. Ship: dupscan stand-in (quote), push, open the PR (scope +
   evidence; no `Closes`; #2225 named "related"), report. Do NOT
   watch CI — the dispatcher owns checks/teardown/closures.
7. Backlog issues autonomously; list the numbers.
8. Teardown: git -C /home/viktoria/src/taskboard worktree remove
   --force ../taskboard-WT-test-sleep-pollers-hermetic-src-unit
   (confirm via git worktree list).

Report: verdict, findings, fixes, PR URL, worktree-removed
confirmation. Never merge; never touch main.
```

## 7. Chunk 4 — Q1 process tier (`test/sleep-pollers-q1-process-tier`)

- **Covers**: §0 Q1 rows — `tests/core/daemon_signals.rs:110,146,233`
  (+ pacing row `:154`), `tests/cli/cli_tty.rs:1008,1094` (+ pacing
  row `:2064`), `tests/cli/cli_lock.rs:110`,
  `tests/cli/cli_ipc.rs:171,275,887`,
  `tests/cli/cli_reminders.rs:829,848`, `tests/it_cli.rs:282,633`,
  `tests/common/mod.rs:746` (+ backoff row `:593`) — 17 sites; guard
  rows updated to the terminal table (§3). **Non-goals**: no pty
  harness changes; no production daemon change (pacing stays); no
  docker-tier files (chunk 5); no new integration coverage.
- **Decisions (binding)**:
  - **D4.1**: child-exit waits go event-driven (I3): the async files
    (`cli_lock.rs:110`, `cli_ipc.rs:171,275,887`) become
    `tokio::time::timeout(<existing deadline>, daemon.wait())` — the
    exit-code extraction and conviction messages unchanged
    (`daemon.0` is `tokio::process::Child` in these files — verify in
    stage 1; if a site's child is std, use the reaper-thread +
    `mpsc::recv_timeout` blocking shape instead and record it).
  - **D4.2**: `daemon_signals.rs` is a blocking `#[test]` file:
    `signal_and_wait` (`:146`) becomes reaper-thread +
    `mpsc::recv_timeout(deadline)` (event-driven, no poll);
    `wait_ready` (`:110`) and the `cli_tty.rs:1008,1094` file polls
    are cross-process existence/status facts with no observable —
    they consolidate onto ONE file-local poll helper per file (I4),
    their `std::thread::sleep` yield living only inside the helper —
    registered row 1 per file.
  - **D4.3**: `signal_and_return_while_running` (`:233`): the one-shot
    100ms negative window becomes a bounded negative poll over the
    drain budget (deadline picked by stage 1 with the parked-pull
    rationale; the assertion — rung 1 must not exit — unchanged and
    now stronger: a longer window, not a fixed glance). It shares the
    file's poll helper (same registered row).
  - **D4.4**: pacing rows (`daemon_signals.rs:154`, `cli_tty.rs:2064`)
    stay, registered with the §0 coalescing rationale; both sites'
    existing docs stay.
  - **D4.5**: `cli_reminders.rs::wait_for` (`:829`) → I3: the sink is
    a test-owned channel — awaiting the receive under `timeout`
    replaces polling `sink.len()`; stage 1 records whether the helper
    changes shape (take the receiver) or the three callers inline the
    `timeout(recv)`. `await_quiet` (`:848`) stays a real-clock
    negative poll (no observable for absence); its helper remains the
    file's single registered yield.
  - **D4.6**: `it_cli.rs:282` (live Deck done-state poll) joins the
    app common idiom (I4) — the file gets/keeps one poll helper
    (`wait_for_socket` at `:633` already is one; `:282`'s inline loop
    consolidates onto a file-local helper next to it). Registered
    row: it_cli 1-2 helpers.
  - **D4.7**: `common/mod.rs`: `wait_until` (`:746`) stays as the
    process-tier poll helper (registered row; its doc updated to
    cite §8/§6.1's idiom); `retry` (`:593`) registered as the backoff
    row (§0 reason).
- **Allowed diff**: the seven named test files' wait lines/helpers/
  docs + the guard's rows. Nothing else.
- **Named tests**: the touched files' tests keep identical names and
  counts (preservation set via `nextest list -p taskboard-app`); the
  signal-ladder tests (`sigterm_during_a_wedged_drain…` family) and
  the pty ladder test must keep their exit-code assertions verbatim
  (`143`, `130`, the `124` hung-session distinction).
- **Gates**: `scripts/run-quality-gates.sh cargo nextest run -p
  taskboard-app`; plus ONE CI-env-law run before stage 3 reports:
  `TASKBOARD_PTY_TEST_GAP_LOG=/var/tmp/pty-gap
  scripts/run-quality-gates.sh cargo nextest run -p taskboard-app`
  (the pty surfaces are chunk 4's neighbourhood; the dispatcher rule
  2026-12-22, PR #2212).
- **Sibling overlap**: none (serial; chunk 5's files disjoint).
- **Proof protocol**: preservation (list before/after identical;
  suite green before/after with counts); bites: (B1) in cli_ipc,
  scratch-revert one timeout(child.wait()) back to the poll — guard
  REDs raised-count (quote), restore; (B2) strengthen-and-convict:
  scratch-shrink one migrated exit-wait deadline to 1s against a
  daemon whose drain takes longer — the wait must FAIL at the
  deadline (proving the event wait actually waits), restore. Timing
  sanity note: exit waits are faster (event at exit, not up to 50ms
  late) — recorded, not asserted.

**Prompt 4.1 (planning):**

```text
You are the stage-1 PLANNING agent for chunk 4 of the tokio-sleep
pollers rewrite (#2225, "Q1 process tier", branch
test/sleep-pollers-q1-process-tier).

1. Read your stage digest
   .artifacts/templates/stage-digests/planner.md first, then
   AGENTS.md, docs/testing_strategy.org §6.1/§8/§9 (the deadline-poll
   idiom quote and the boot-level exception), the dispatch plan §0-§7
   (chunk 4), and the #2231 precedent plan.
2. PRECONDITION: chunks 1-3 landed (guard file on origin/main; its
   rows show bootstrap.rs, connect.rs, files_sync_convergence.rs,
   commands/sync.rs all at 0). Verify in fetched origin/main; if not,
   STOP and report.
3. Run scripts/worktree-doctor.sh from /home/viktoria/src/taskboard
   (nonzero = STOP and report), then create the worktree: git
   worktree add -b test/sleep-pollers-q1-process-tier
   ../taskboard-WT-test-sleep-pollers-q1-process-tier origin/main.
   Verify §0's chunk-4 premises; in particular verify each exit-wait
   site's Child type (tokio vs std process) and the sinks' actual
   channel types in cli_reminders (D4.5's helper-shape choice needs
   them).
4. Write the chunk plan at
   .artifacts/plans/2026-12-22-sleep-pollers-q1-process-tier-plan.md:
   verified premises; per-site mechanism (D4.1-D4.7) with the Child/
   channel type evidence; the terminal guard-row table for the seven
   files; the blocking reaper-thread + recv_timeout shape spelled;
   the bites; the preservation set including the verbatim exit-code
   assertions. Recorded decisions; deviations need a recorded reason.
5. Commit it: docs(plan): chunk 4 of the sleep-pollers rewrite
   (#2225). Do not implement; do not push.
6. Backlog issues per standing authorization; list the numbers.

Report: plan path, premise corrections, risks, estimated diff size.
```

**Prompt 4.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk 4 of the
tokio-sleep pollers rewrite (#2225, "Q1 process tier") in
../taskboard-WT-test-sleep-pollers-q1-process-tier (branch
test/sleep-pollers-q1-process-tier). Recreate the worktree on that
branch if missing (never a landed branch name — <branch>-v2).

1. Read AGENTS.md, docs/testing_strategy.org §6.1/§8/§9, the dispatch
   plan §0-§7, and the chunk plan
   .artifacts/plans/2026-12-22-sleep-pollers-q1-process-tier-plan.md.
2. Implement exactly per the plans: exit waits event-driven (I3),
   cross-process polls consolidated onto one registered helper per
   file (I4), pacing and backoff rows registered with their §0
   reasons, guard rows updated in the same commits as their files'
   migrations. The signal-ladder exit-code assertions (143/130/124
   distinctions) stay verbatim. LONG-COMMAND DISCIPLINE (binding):
   background anything >~5 min, commit landed work before waits,
   defer on a contended lock. EVERY cargo invocation through
   scripts/memory-gate.sh; suite gate: scripts/run-quality-gates.sh
   cargo nextest run -p taskboard-app. Never the coverage trio; never
   cargo mutants; never --no-verify.
3. Proof (quote in commit bodies): preservation (nextest list
   before/after; suite green before/after with counts); bites B1 and
   B2 as scratch patches (never committed; restored byte-exact;
   outputs quoted).
4. Run the chunk gate green; plus ONE CI-env-law run:
   TASKBOARD_PTY_TEST_GAP_LOG=/var/tmp/pty-gap
   scripts/run-quality-gates.sh cargo nextest run -p taskboard-app
   (quote the result); plus scripts/memory-gate.sh --preflight
   cargo fmt --all -- --check.
5. No push, no PR. Never touch main.
6. Backlog issues autonomously; list the numbers.

Report: per-gate results, proof quotes, deviations and why.
```

**Prompt 4.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk 4 of the tokio-sleep
pollers rewrite (#2225, branch test/sleep-pollers-q1-process-tier).

1. Read your stage digest
   .artifacts/templates/stage-digests/reviewer.md first, then
   AGENTS.md, docs/testing_strategy.org §6.1/§8/§9, the dispatch plan
   §0-§7, and the chunk plan; rebase onto origin/main first, then
   review the full post-rebase diff.
2. Functional focus: (a) every exit wait now fires AT the exit —
   verify no migrated wait still samples on a timer (a timeout around
   a poll is not event-driven); (b) the reaper threads cannot leak:
   every spawned reaper joins or is dropped with the child killed
   (the Child drop-kill contract at common/mod.rs:752-758 must hold
   for the new shapes); (c) the negative windows got STRONGER, not
   weaker (daemon_signals :233's budget >= the old 100ms glance;
   await_quiet's 3s window intact); (d) pacing sites untouched with
   their docs; (e) the ladder exit-code assertions verbatim; (f) the
   registered-row table matches the tree file by file; (g) no test
   renamed; no production file touched.
3. Code-quality mandate (full text, binding): see dispatch plan §1 —
   code quality, SRP crate boundaries, single level of abstraction;
   plus: a wait that can miss its condition is a BLOCKER.
4. Re-run the chunk gate yourself (scripts/run-quality-gates.sh cargo
   nextest run -p taskboard-app) plus the CI-env-law spelling once
   (TASKBOARD_PTY_TEST_GAP_LOG=/var/tmp/pty-gap in front of the same
   wrapper) and the preflight fmt check; any failure is a finding.
   LONG-COMMAND DISCIPLINE applies to you verbatim (dispatch plan §1
   item 4).
5. Fix every issue on the branch (amend/reword — no duplicate-subject
   fixups).
6. Ship: dupscan stand-in (quote), push, open the PR (scope +
   evidence; no `Closes`; #2225 named "related"; note the docker-tier
   members validate on CI), report. Do NOT watch CI — the dispatcher
   owns checks/teardown/closures.
7. Backlog issues autonomously; list the numbers.
8. Teardown: git -C /home/viktoria/src/taskboard worktree remove
   --force ../taskboard-WT-test-sleep-pollers-q1-process-tier
   (confirm via git worktree list).

Report: verdict, findings, fixes, PR URL, worktree-removed
confirmation. Never merge; never touch main.
```

## 8. Chunk 5 — Q1 services + docker tier (`test/sleep-pollers-q1-services-docker`)

- **Covers**: §0 Q1 rows — `tests/it_docker.rs:291` (the `eventually`
  helper, 12 callers), `:738`, `:790`, `:808`, `:1862`,
  `tests/services/ipc.rs:483`, `tests/services/web_dashboard.rs:273`
  — 7 sites; guard rows to the terminal table. **Non-goals**: no
  compose/script changes; no docker fixture changes; no
  `tests/core/bootstrap.rs` changes (already clean post-#2231); no
  production app code.
- **Decisions (binding)**:
  - **D5.1**: `it_docker::eventually` → I1 (subscribe + recv +
    timeout under `LIVE_DEADLINE`); the 12 callers untouched; the
    wall-clock character of `LIVE_DEADLINE` preserved (the runtime is
    not paused here — timeout is real time).
  - **D5.2**: `:808` daemon-exit poll → I3
    `timeout(deadline, daemon.wait())`.
  - **D5.3**: `:738` (daemon `status --json` stdout), `:790` and
    `:1862` (server-side card state via client reads) are
    cross-process facts — they consolidate onto one file-local poll
    helper (I4) whose single `tokio::time::sleep` yield is the file's
    one registered row; predicates and deadlines unchanged
    (`:1862`'s 3-minute convergence deadline stays).
  - **D5.4**: `services/ipc.rs:483` stays a poll through the IPC
    surface (the test exists to exercise IPC; no in-process engine
    handle by design) — one registered row, the loop consolidated
    into a file-local helper.
  - **D5.5**: `web_dashboard.rs:273` stays a poll (cross-process port
    state) — one registered row.
- **Allowed diff**: those three test files + the guard's rows.
  Nothing else.
- **Named tests**: the J-series docker journeys and the two services
  files' tests keep identical names/counts (preservation set via
  `nextest list -p taskboard-app`).
- **Gates**: `scripts/run-quality-gates.sh cargo nextest run -p
  taskboard-app`. The docker-tier members skip locally without
  `TASKBOARD_IT_DOCKER_*`; stage 3's PR body states the docker leg
  validates on CI. Stage 2 SHOULD run the docker leg locally if
  `docker` and the compose env are available on the box
  (`TASKBOARD_IT_DOCKER_*` spelling per
  `docs/testing_strategy.org` §8 Tier 2) and record the outcome;
  skipping is a recorded deviation, not a silent one.
- **Sibling overlap**: none (serial).
- **Proof protocol**: preservation (list before/after; suite green
  before/after, counts quoted); bites: (B1) scratch-revert
  `eventually` to the sleep poll → guard REDs (quote), restore;
  (B2) scratch-break one predicate to `|_| false` in a docker-journey
  test with the deadline shortened — the signal-driven wait must fail
  at the deadline (proving it truly waits on publishes), restore.
  If the docker leg ran locally, its pass/fail counts are quoted;
  otherwise the skip is named.

**Prompt 5.1 (planning):**

```text
You are the stage-1 PLANNING agent for chunk 5 of the tokio-sleep
pollers rewrite (#2225, "Q1 services + docker tier", branch
test/sleep-pollers-q1-services-docker).

1. Read your stage digest
   .artifacts/templates/stage-digests/planner.md first, then
   AGENTS.md, docs/testing_strategy.org §6.1/§8 (Tier 2's docker
   posture and the idiom quote), the dispatch plan §0-§8 (chunk 5),
   and the #2231 landed helper
   crates/taskboard-app/tests/core/bootstrap.rs:156-186.
2. PRECONDITION: chunks 1-4 landed (guard rows show the process-tier
   files at their terminal table). Verify in fetched origin/main; if
   not, STOP and report.
3. Run scripts/worktree-doctor.sh from /home/viktoria/src/taskboard
   (nonzero = STOP and report), then create the worktree: git
   worktree add -b test/sleep-pollers-q1-services-docker
   ../taskboard-WT-test-sleep-pollers-q1-services-docker origin/main.
   Verify §0's chunk-5 premises (re-read the seven cited lines and
   the 12 eventually call sites).
4. Write the chunk plan at
   .artifacts/plans/2026-12-22-sleep-pollers-q1-services-docker-plan.md:
   verified premises; per-site mechanism (D5.1-D5.5); the terminal
   guard rows for the three files; whether the local docker leg is
   runnable on this box (check for docker + the TASKBOARD_IT_DOCKER_*
   env posture) and the resulting proof step; the bites; the
   preservation set. Recorded decisions; deviations need a recorded
   reason.
5. Commit it: docs(plan): chunk 5 of the sleep-pollers rewrite
   (#2225). Do not implement; do not push.
6. Backlog issues per standing authorization; list the numbers.

Report: plan path, premise corrections, risks, estimated diff size.
```

**Prompt 5.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk 5 of the
tokio-sleep pollers rewrite (#2225, "Q1 services + docker tier") in
../taskboard-WT-test-sleep-pollers-q1-services-docker (branch
test/sleep-pollers-q1-services-docker). Recreate the worktree on that
branch if missing (never a landed branch name — <branch>-v2).

1. Read AGENTS.md, docs/testing_strategy.org §6.1/§8, the dispatch
   plan §0-§8, and the chunk plan
   .artifacts/plans/2026-12-22-sleep-pollers-q1-services-docker-plan.md.
2. Implement exactly per the plans: eventually -> I1 signal-driven;
   exit wait -> I3; the three cross-process polls onto one registered
   helper; services rows registered; guard rows updated in the same
   commits. LONG-COMMAND DISCIPLINE (binding): background anything
   >~5 min, commit landed work before waits, defer on a contended
   lock. EVERY cargo invocation through scripts/memory-gate.sh; suite
   gate: scripts/run-quality-gates.sh cargo nextest run -p
   taskboard-app. Never the coverage trio; never cargo mutants; never
   --no-verify.
3. If the chunk plan says the local docker leg is runnable: run it
   (the TASKBOARD_IT_DOCKER_* env per docs/testing_strategy.org §8
   Tier 2, through the gates wrapper) and quote pass/fail; if not,
   record the skip as a named deviation.
4. Proof (quote in commit bodies): preservation (nextest list
   before/after; suite green before/after with counts); bites B1/B2
   as scratch patches (never committed; restored byte-exact; outputs
   quoted).
5. Run the chunk gate green; plus scripts/memory-gate.sh --preflight
   cargo fmt --all -- --check.
6. No push, no PR. Never touch main.
7. Backlog issues autonomously; list the numbers.

Report: per-gate results, docker-leg outcome, proof quotes,
deviations and why.
```

**Prompt 5.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk 5 of the tokio-sleep
pollers rewrite (#2225, branch test/sleep-pollers-q1-services-docker).

1. Read your stage digest
   .artifacts/templates/stage-digests/reviewer.md first, then
   AGENTS.md, docs/testing_strategy.org §6.1/§8, the dispatch plan
   §0-§8, and the chunk plan; rebase onto origin/main first, then
   review the full post-rebase diff.
2. Functional focus: (a) eventually's callers are untouched — the 12
   predicates and their messages byte-identical; (b) LIVE_DEADLINE's
   real-time character preserved everywhere (no virtual-time
   introduction on the live tier); (c) the file-local poll helper is
   the file's ONLY registered yield (no stray inline sleeps left);
   (d) services/ipc still drives ONLY the IPC surface (no in-process
   handle smuggled in); (e) web_dashboard's Ok/Err arm order and the
   port-close conviction unchanged; (f) guard rows match the tree;
   (g) no compose/script/fixture file touched.
3. Code-quality mandate (full text, binding): see dispatch plan §1 —
   code quality, SRP crate boundaries, single level of abstraction;
   plus: a wait that can miss its condition is a BLOCKER.
4. Re-run the chunk gate yourself (scripts/run-quality-gates.sh cargo
   nextest run -p taskboard-app) and the preflight fmt check; any
   failure is a finding. LONG-COMMAND DISCIPLINE applies to you
   verbatim (dispatch plan §1 item 4).
5. Fix every issue on the branch (amend/reword — no duplicate-subject
   fixups).
6. Ship: dupscan stand-in (quote), push, open the PR (scope +
   evidence; no `Closes`; #2225 named "related"; state the docker
   leg's validation path), report. Do NOT watch CI — the dispatcher
   owns checks/teardown/closures.
7. Backlog issues autonomously; list the numbers.
8. Teardown: git -C /home/viktoria/src/taskboard worktree remove
   --force ../taskboard-WT-test-sleep-pollers-q1-services-docker
   (confirm via git worktree list).

Report: verdict, findings, fixes, PR URL, worktree-removed
confirmation. Never merge; never touch main.
```

## 9. Chunk 6 — Q1 sync tiers (`test/sleep-pollers-q1-sync-tiers`)

- **Covers**: §0 Q1 rows — `crates/taskboard-sync-nextcloud/tests/common/mod.rs:528,590`
  (+ backoff row `:116`), `common/sync_pair.rs:152` (~22 callers),
  `it_docker.rs:301,542,554,844,893,964`,
  `crates/taskboard-sync-files-nextcloud/tests/common/mod.rs:79`
  (backoff row) — 11 sites; guard rows to the terminal table and the
  exemption-table deletion review (§3). **Non-goals**: no
  `e2e_hermetic.rs` changes (already clean — verify); no wiremock
  contract-suite changes (the `RetrySleep` fakes are the sanctioned
  seam); no transport/client production code; no compose changes.
- **Decisions (binding)**:
  - **D6.1**: `sync_pair::eventually` → I1
    (`EngineHandle::subscribe`; ~22 callers untouched;
    `LIVE_DEADLINE` timeout stays real-time).
  - **D6.2**: the six `it_docker.rs` server polls and
    `common/mod.rs:528,590` consolidate onto ONE poll helper in
    `common/mod.rs` (I4: predicate-first, `LIVE_DEADLINE` deadline,
    single `tokio::time::sleep` yield inside) — registered row 1;
    the callers pass their predicates. `:528`'s wall-clock-second
    wait and `:590`'s stamp-advance wait keep their exact predicates
    and the second-granularity comments.
  - **D6.3**: the two backoff helpers (`:116`, sfn `:79`) stay,
    registered with the §0 reason (production-sleeper semantics, no
    observable for server recovery).
  - **D6.4**: after this chunk every registered file sits at its
    terminal count; stage 2 deletes any now-empty exemption
    structure and the guard's final run is quoted in the PR body
    (the §3 steady state: every count 0 or reason-rowed).
- **Allowed diff**: the four named sync test files + the guard's
  rows/table. Nothing else.
- **Named tests**: `it_docker.rs`'s convergence journeys (C1/C2/
  scheduled-fallback families), `sync_pair`'s members, the sfn suite —
  identical names/counts (preservation via `nextest list -p
  taskboard-sync-nextcloud -p taskboard-sync-files-nextcloud`).
- **Gates**: `scripts/run-quality-gates.sh cargo nextest run -p
  taskboard-sync-nextcloud -p taskboard-sync-files-nextcloud`. The
  docker members skip without their env and validate on CI (the PR
  body states it); stage 2 runs the docker legs locally if available
  (recorded either way).
- **Sibling overlap**: none (serial; last chunk).
- **Proof protocol**: preservation (list before/after; suites green
  before/after, counts quoted); bites: (B1) scratch-revert
  `sync_pair::eventually` to the sleep poll → guard REDs (quote),
  restore; (B2) scratch-break one server-poll predicate — the
  deadline convicts (proving the consolidated helper still bounds),
  restore; (B3) guard final-state demonstration: zero-rows form
  would still RED on the 10 reason-rowed yields (quote the run — the
  guard's honesty rows are what keeps it green, proving the rows
  carry weight). If the docker legs ran locally, quote counts.

**Prompt 6.1 (planning):**

```text
You are the stage-1 PLANNING agent for chunk 6 of the tokio-sleep
pollers rewrite (#2225, "Q1 sync tiers", branch
test/sleep-pollers-q1-sync-tiers).

1. Read your stage digest
   .artifacts/templates/stage-digests/planner.md first, then
   AGENTS.md, docs/testing_strategy.org §8 (the four sync tiers and
   the idiom quote), the dispatch plan §0-§9 (chunk 6), and the
   #2231 landed helper.
2. PRECONDITION: chunks 1-5 landed (guard rows show the app files at
   their terminal table). Verify in fetched origin/main; if not, STOP
   and report.
3. Run scripts/worktree-doctor.sh from /home/viktoria/src/taskboard
   (nonzero = STOP and report), then create the worktree: git
   worktree add -b test/sleep-pollers-q1-sync-tiers
   ../taskboard-WT-test-sleep-pollers-q1-sync-tiers origin/main.
   Verify §0's chunk-6 premises; also verify e2e_hermetic.rs still
   contains zero sleeps (it must not need touching) and count
   sync_pair::eventually's callers fresh.
4. Write the chunk plan at
   .artifacts/plans/2026-12-22-sleep-pollers-q1-sync-tiers-plan.md:
   verified premises; per-site mechanism (D6.1-D6.4); the final
   guard-row table across ALL registered files (the §3 steady state);
   the bites including B3; docker-leg runnability; the preservation
   set. Recorded decisions; deviations need a recorded reason.
5. Commit it: docs(plan): chunk 6 of the sleep-pollers rewrite
   (#2225). Do not implement; do not push.
6. Backlog issues per standing authorization; list the numbers.

Report: plan path, premise corrections, risks, estimated diff size.
```

**Prompt 6.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk 6 of the
tokio-sleep pollers rewrite (#2225, "Q1 sync tiers") in
../taskboard-WT-test-sleep-pollers-q1-sync-tiers (branch
test/sleep-pollers-q1-sync-tiers). Recreate the worktree on that
branch if missing (never a landed branch name — <branch>-v2).

1. Read AGENTS.md, docs/testing_strategy.org §8, the dispatch plan
   §0-§9, and the chunk plan
   .artifacts/plans/2026-12-22-sleep-pollers-q1-sync-tiers-plan.md.
2. Implement exactly per the plans: eventually -> I1; the eight
   server-poll sites onto the one common helper; backoff rows
   registered; the final guard table landed (D6.4) with the
   steady-state run quoted. LONG-COMMAND DISCIPLINE (binding):
   background anything >~5 min, commit landed work before waits,
   defer on a contended lock. EVERY cargo invocation through
   scripts/memory-gate.sh; suite gate: scripts/run-quality-gates.sh
   cargo nextest run -p taskboard-sync-nextcloud -p
   taskboard-sync-files-nextcloud. Never the coverage trio; never
   cargo mutants; never --no-verify.
3. Docker legs: run locally if available (recorded either way, per
   the chunk plan).
4. Proof (quote in commit bodies): preservation (nextest list
   before/after; suites green before/after with counts); bites B1/B2
   (scratch patches, restored byte-exact, outputs quoted); B3 (the
   zero-rows guard run quoted — the honesty rows carry the green).
5. Run the chunk gate green; plus scripts/memory-gate.sh --preflight
   cargo fmt --all -- --check.
6. No push, no PR. Never touch main.
7. Backlog issues autonomously; list the numbers.

Report: per-gate results, docker-leg outcome, proof quotes,
deviations and why.
```

**Prompt 6.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk 6 of the tokio-sleep
pollers rewrite (#2225, branch test/sleep-pollers-q1-sync-tiers).

1. Read your stage digest
   .artifacts/templates/stage-digests/reviewer.md first, then
   AGENTS.md, docs/testing_strategy.org §8, the dispatch plan §0-§9,
   and the chunk plan; rebase onto origin/main first, then review the
   full post-rebase diff.
2. Functional focus: (a) sync_pair::eventually's ~22 callers
   untouched — predicates/messages byte-identical; (b) the common
   poll helper is the ONLY yield in the touched sync files (no stray
   inline sleeps); (c) :528/:590's second-granularity reasoning
   comments still describe what the code does; (d) the backoff rows'
   reasons match the code (no retry-count or backoff-curve change);
   (e) e2e_hermetic.rs untouched; (f) the guard's final table is the
   §3 steady state and its run is in the PR body; (g) across the
   WHOLE branch: grep the six registered surfaces for
   tokio::time::sleep and std::thread::sleep — every hit must sit in
   a reason-rowed helper or pacing/backoff site.
3. Code-quality mandate (full text, binding): see dispatch plan §1 —
   code quality, SRP crate boundaries, single level of abstraction;
   plus: a wait that can miss its condition is a BLOCKER.
4. Re-run the chunk gate yourself (scripts/run-quality-gates.sh cargo
   nextest run -p taskboard-sync-nextcloud -p
   taskboard-sync-files-nextcloud) and the preflight fmt check; any
   failure is a finding. LONG-COMMAND DISCIPLINE applies to you
   verbatim (dispatch plan §1 item 4).
5. Fix every issue on the branch (amend/reword — no duplicate-subject
   fixups).
6. Ship: dupscan stand-in (quote), push, open the PR (scope +
   evidence; no `Closes`; #2225 named "related" — the dispatcher
   closes it after this chunk's merge; state the docker legs'
   validation path and the guard's final run), report. Do NOT watch
   CI — the dispatcher owns checks/teardown/closures.
7. Backlog issues autonomously; list the numbers.
8. Teardown: git -C /home/viktoria/src/taskboard worktree remove
   --force ../taskboard-WT-test-sleep-pollers-q1-sync-tiers (confirm
   via git worktree list).

Report: verdict, findings, fixes, PR URL, worktree-removed
confirmation. Never merge; never touch main.
```

## 10. What must not change (all chunks)

1. **No production byte** outside `#[cfg(test)]` blocks and
   `test_support`-adjacent test-module code. The only seams this
   dispatch adds are test-owned (chunk 3's `FakeModule` cycle
   watcher and gate `Notify`s — inside `#[cfg(test)]`); the
   production `RetrySleep` seam and the engine broadcast already
   exist. If a stage believes a *production* seam is genuinely
   missing, it stops and reports the named, argued decision with its
   own RED — it does not add the seam on its own authority.
2. **No weakening of a correct test**: predicates, deadlines
   (except where a window explicitly strengthens: D4.3), conviction
   messages, exit-code assertions (143/130/124), drain budgets
   (`elapsed < 1s`), and negative-window semantics survive verbatim.
   A test whose wait was masking a real timing dependency is
   reported in the stage report, not deleted.
3. **No test renamed or deleted**; the preservation sets are
   byte-identical name sets. The one new test in the whole dispatch
   is the guard.
4. **No new wait primitive**: the four idioms of §2 are the entire
   vocabulary. A stage that needs a fifth shape reports a deviation
   and stops on that point.
5. **The rule's text is not loosened**: `AGENTS.md` §5 and
   `docs/testing_strategy.org` §6 keep their wording. A sharper
   sentence (naming the `advance`-on-paused-spelling and the
   registered-helper exception) MAY be proposed by the dispatcher as
   a follow-up docs commit after chunk 6 — not by the chunks
   themselves.
6. **No edits** to `scripts/mutation-accepted.txt`, no `--no-verify`,
   no pushes to remotes by stage agents, no actions on other
   repositories.

## 11. Completion bookkeeping

- **Backlog**: #2225 stays open through chunks 1–5 (PRs name it
  "related"); the dispatcher closes it when chunk 6's PR lands. Any
  `backlog:` issue a stage files is reported per stage; the ones this
  plan already knows about: the signal-pacing observability idea
  (expose drain state so the two pacing sleeps could become
  event-driven — filed by the planner, see the final report).
- **Accept-list pins at risk**: none. Every pin in
  `scripts/mutation-accepted.txt` coordinates on
  `crates/taskboard-domain/src/*.rs` files (pipeline.rs, command.rs,
  days.rs, merge.rs, models.rs, settings.rs — confirmed by reading
  the accept list at `5c944fcea`); no chunk touches
  `taskboard-domain`, and no chunk adds production lines that could
  shift pinned coordinates. Hand-off note for the dispatcher only;
  stages do not run mutation tooling.
- **Docs follow-up** (dispatcher, after chunk 6, not a chunk): one
  sentence in `docs/testing_strategy.org` §6 naming the landed
  spellings (sleep-on-paused is spelled as `advance`; real-IO yields
  live only in registered helpers under the guard) — sharpening, per
  the ruling ("the rule's text is not loosened; if anything it gets
  sharper once the last site is gone").
- **Deliberately not dispatched here**: the UI journey harness's
  `golden_manifest.rs:215` pacing sleep (brief-excluded); production
  sleeps (§0's 21 sites — the actors' timers and retry curves are
  behaviour, not test waits); the script fixtures
  (`nextcloud_it_setup.sh`); the Tier-1 `RetrySleep` fake impls (the
  sanctioned seam). Each stays out unless a future ruling pulls it
  in.

## 12. Needs a ruling

None. The operator's decision 14 settles both classes; the residual
judgment calls are recorded as binding decisions with their
rationale: D4.4/D6.3 keep the five non-wait sleeps (backoffs, pacing)
under the guard's honesty rows rather than rewriting them (they wait
for nothing observable; the ruling's own scope is "tests that wait on
real processes"), and §3 puts the single-workspace guard in
`taskboard-state` rather than per-crate guards (one row table, one
place to update, no Sonar-duplicated scan code across five crates).
If the operator disagrees with either, the fix is local to chunks
1/4/6 and does not change the chunk graph.
