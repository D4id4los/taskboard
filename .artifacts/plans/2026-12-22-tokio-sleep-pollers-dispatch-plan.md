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
