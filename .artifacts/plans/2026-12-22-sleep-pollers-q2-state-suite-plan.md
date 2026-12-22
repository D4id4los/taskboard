# [Plan] Sleep-pollers chunk 1 — the Q2 state suite advances the clock, and the workspace sleep-source guard (issue #2225)

- **Date**: 2026-12-22
- **Issue**: #2225 (related, not closed by this chunk's PR — the issue
  closes with chunk 6). Operator ruling: decision 14, **2 + 2**
  (comment 7962126850): both the Q1 real-process waits and the Q2
  paused-clock sleeps are REWRITTEN — "these changes make the intent
  clearer than simple sleep polling". This chunk is the Q2 state-suite
  half plus the workspace sleep-source guard every later chunk edits.
- **Dispatch plan**:
  `.artifacts/plans/2026-12-22-tokio-sleep-pollers-dispatch-plan.md`
  §0–§4 (branch `test/tokio-sleep-pollers-dispatch-plan-2026-12-22`,
  PR #2250, blob `b8237bd14`); chunk 1's planning prompt (dispatch
  lines 493–533) is the authoritative task list.
- **Branch**: `test/sleep-pollers-q2-state-suite-2026-12-22`
  (worktree `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-sleep-pollers-q2-state-suite-2026-12-22`),
  on `origin/main` = `cc3e7f675` (fetched and confirmed in the lane;
  the dispatch inventory was measured at `5c944fcea`, so every line
  number below is re-measured at `cc3e7f675` and supersedes §0 where
  they differ).
- **Kind**: chunk plan (three-stage protocol; stage 1 = this document).
  Plan commits only so far; stages 2–3 follow §12.

## 1. Scope

Chunk 1 does exactly two things, in this order:

1. **The guard** (TDD, true RED first): a new integration test
   `crates/taskboard-state/tests/sleep_source_guard.rs` — the one
   workspace home of the sleep-source inventory. It scans a registered
   file set (four test roots walked + three named `src` files),
   counts, per file, the occurrences of the two sleep-needle families
   (`tokio::time::sleep`, `std::thread::sleep`/bare `thread::sleep`)
   over comment-stripped text, and asserts the registered row table
   exactly (two-sided honesty: unregistered site fails, stale row
   fails, raised count fails; a file absent from the rows defaults to
   required-count 0). Landed with today's measured rows (§4 table),
   then the state rows drop to zero in the same commit as the
   migration itself (zero rows never land — the rows for the three
   state files are REMOVED, not zeroed).
2. **The migration**: the state suite's 15 paused-clock sleep sites
   (the suite-wide `eventually` helper with its 59 direct callers, 7
   `suite/engine.rs` sites, 7 `snapshots.rs` sites) rewrite
   mechanically from `tokio::time::sleep(d)` to
   `tokio::time::advance(d)` — loop structures, predicates, deadline
   constants, conviction messages and callers byte-identical (§3
   D1.1). A sleep on a paused runtime *is* a clock advance; the code
   now says what it means (the ruling's own words).

Everything else is a non-goal (§10): no caller edits, no app/sqlite/
sync files, no production byte, no insta snapshot content change, no
new wait primitive, no rule-text change.

## 2. Verified premises

All lines re-read in the lane at `cc3e7f675` (2026-12-22), not
recalled from the dispatch plan.

### 2.1 The 15 sites (exact, with what each waits for)

| # | Site | Enclosing fn / test | Paused? | Waits for | Yield today |
|---|---|---|---|---|---|
| 1 | `common/mod.rs:400` | `eventually` helper (`:393-405`, doc `:391-392`) | callers only (below) | predicate on shared state, virtual `timeout(60s)` | `sleep(5ms)` |
| 2 | `suite/engine.rs:213` | `wait_draining` helper (`:207-218`); callers `:979`, `:1488`, `:2414`, `:4801` | yes (4/4, engine.rs 84/84 paused) | `RequestSync` replies `EngineGone` (drain-mode signal), virtual `timeout(60s)` | `sleep(5ms)` |
| 3 | `suite/engine.rs:1917` | `engine_stays_a_daemon_when_commands_and_reports_close` | yes | shared state `phase == Offline` after `NetworkLost`, virtual `timeout(60s)` | `sleep(5ms)` |
| 4 | `suite/engine.rs:3285` | `a_quiet_day_is_a_full_no_op` (`:3252`) | yes | bounded NEGATIVE: no `StateUpdated` in 200 ms (`timeout` + `expect_err`) | `sleep(20ms)` |
| 5 | `suite/engine.rs:4052` | `quiesced_pointer` helper (`:4048-4059`); callers `:4175`, `:4254`, `:4274` | yes | shared `Arc` pointer stable across two samples (no timeout wrapper) | `sleep(5ms)` |
| 6 | `suite/engine.rs:4305` | `u3_closed_user_data_lane_keeps_serving_commands` (`:4299`) | yes | bare observation step after lane closure ("give the loop a chance", comment `:4302-4303`) | `sleep(20ms)` |
| 7 | `suite/engine.rs:4860` | `survivor_closing_only_the_commands_lane_keeps_the_loop_alive` (`:4824`) | yes | repo batch non-empty (landing witness), virtual `timeout(60s)` | `sleep(5ms)` |
| 8 | `suite/engine.rs:5022` | `survivor_a_settings_only_user_data_report_lands` (`:4993`) | yes | `UpsertRoamingSetting` batch lands, virtual `timeout(60s)` | `sleep(5ms)` |
| 9 | `snapshots.rs:516` | `s3_sync_ingestion_binds_and_pulls` (attr `:439` paused) | yes | remote binding visible in snapshot | `sleep(5ms)` |
| 10 | `snapshots.rs:609` | `s4_sync_resolution_drains_outbox` (attr `:527` paused) | yes | `last_success.is_some()` | `sleep(5ms)` |
| 11 | `snapshots.rs:708` | `s6_network_lost_restored_cycle` (attr `:682` paused) | yes | persisted `phase == Offline` | `sleep(5ms)` |
| 12 | `snapshots.rs:742` | same `s6` test | yes | persisted `Failed{Network}` phase | `sleep(5ms)` |
| 13 | `snapshots.rs:1108` | `s10_boards_reset` (attr `:1028` paused) | yes | validators non-empty | `sleep(5ms)` |
| 14 | `snapshots.rs:2124` | `wait_for_task` helper (`:2110`); 8 callers `:2149`, `:2175`, `:2219`, `:2273`, `:2281`, `:2317`, `:3063`, `:3221` — all inside paused tests (attrs `:2139`, `:2165`, `:2208`, `:2300`, `:2952`→`s_deck_full_sync_golden`, `:3085`→`s_files_board_sync_golden`) | yes (caller-verified) | task predicate on repo snapshot | `sleep(5ms)` |
| 15 | `snapshots.rs:3303` | `wait_for_outbox` helper (`:3297`); caller `:3223` (`s_files_board_sync_golden`, paused) | yes | outbox length equals expected | `sleep(5ms)` |

### 2.2 Pause posture of the touched suite (premise correction C3)

`engine.rs` 84/84 `#[tokio::test]` paused (+1 plain `#[test]` at
`:3720`, a JSON-decode pin with no sleep); `reminders.rs` 22/22;
`watch_metrics.rs` 3/3. `snapshots.rs` is **13/47 paused** — 34 tests
use bare `#[tokio::test]` — but **none of the 34 contains a sleep
site**; every one of the 15 sites runs only under a paused runtime
(the two snapshots helpers are caller-verified above). The dispatch's
"suite fully paused" holds at every touched line; per-site pause
status is pinned in the table above so stage 3 never relies on the
loose sentence.

### 2.3 Premise corrections vs the dispatch plan (recorded reasons)

- **C1 — the common `eventually` has 59 direct callers, not 77**
  (`engine.rs` 56 + `watch_metrics.rs` 3). The dispatch's remaining 18
  "reminders" callers go through `reminders.rs`'s **own local**
  `eventually` (`reminders.rs:144`), which is **already migrated**:
  it loops `tokio::time::advance(Duration::from_millis(1))` under
  `timeout(60s)` and its doc names the idiom ("advancing paused time
  in 1 ms turns — the sanctioned primitive"); its `wait_draining`
  (`:156-172`) is likewise already `advance`-based, and the file does
  not import the common helper (its `use` at `:36` imports only
  `CountingRepository, FixedClock, FlakyRepository, T0, ts`).
  **Consequence: `reminders.rs` is untouched by this chunk** — it is
  the in-crate exemplar of the target idiom, not a work item. The
  migration scope stays 15 sites.
- **C2 — the helper doc comment sits at `common/mod.rs:391-392`**,
  not `:398-399` (the dispatch's "until-adjacent" range). Text: "Polls
  `predicate` against the shared state with a (paused-time) deadline —
  never a fixed sleep." This is the one doc line pair the migration
  updates.
- **C3** — see §2.2: "fully paused" is true only at the touched sites.
- **C4 — registered-set counts re-measured at `cc3e7f675`** (§4.3
  table; 22 distinct (file, needle) rows covering 62 sites: 54
  `tokio::time::sleep` + 8 `std::thread::sleep`) — the dispatch's
  total is confirmed; per-file rows are now exact.
- **C5 — a doc comment carries a needle literal**:
  `crates/taskboard-app/tests/common/mod.rs:740` ("The wait yields to
  the runtime (`tokio::time::sleep`)…"). A raw-substring guard would
  count it. **The guard strips comments before counting** (the UI
  inventory precedent's own posture). With stripping, that file's
  code-site count is 2 (`:593` backoff, `:746` `wait_until`), which
  matches the dispatch's chunk-4 arithmetic.
- **C6 — the brief's "wrappers" question**: no other sleep spelling
  exists in the registered set. The 4 `RetrySleep` fake impls are
  trait-method *definitions* (`fn sleep(`, e.g.
  `sync-nextcloud/tests/suite/timeout_wiremock.rs:28`) — neither
  needle matches them, and they are the sanctioned seam (dispatch §0).
  All 8 `std::thread::sleep` sites are full-path spelled; no
  `use std::thread` exists in any registered file. The thread needle
  is pinned as `thread::sleep` (matches the `std::`-prefixed spelling
  once, and future-proofs a bare `thread::sleep` import spelling at
  zero false-positive cost today) — §3 D1.6.
- **C7 — no `sleep_until`, no `interval` in any registered file**
  (grepped; zero hits). The two needle families are the complete
  live-spelling inventory.

### 2.4 The shape the rewrite imitates (all in-tree, read)

- `reminders.rs:144-157` — the in-crate exemplar: `advance(1ms)` turns
  inside `timeout(60s)`, conviction `expect` unchanged.
- `e2e_hermetic.rs:181-196` (`taskboard-sync-nextcloud`) — the I2
  precedent the dispatch cites: predicate first, then
  `tokio::time::advance(Duration::from_millis(5)).await`.
- `ui_purity_inventory.rs` + `inventory_common.rs`
  (`taskboard-ui-slint/tests/inventory/`) — the two-sided honesty
  shape the guard mirrors (patterns const, single-line tuple rows,
  reasons in prose, count-mismatch both ways), structurally diverged
  per §3 D1.7 for the Sonar gate.
- `#2231` plan (`.artifacts/plans/2026-12-22-eventually-deadline-wait-plan.md`
  §4) — the proof-protocol shape (preservation + bites + timing note)
  this chunk's §4.5 follows.

## 3. Decisions (binding)

- **D1.1 — the mechanical spelling** (dispatch D1.1, verified):
  `tokio::time::sleep(d)` → `tokio::time::advance(d)` at all 15 sites;
  loop structure, predicate, deadline constant, `.expect(...)`
  conviction message, and every caller unchanged. Per-file duration
  style follows each file's existing text: `engine.rs` keeps its
  imported `Duration` (`use std::time::Duration;` at `:15` →
  `tokio::time::advance(Duration::from_millis(5)).await`); `common/mod.rs`
  and `snapshots.rs` keep the fully-qualified
  `tokio::time::advance(std::time::Duration::from_millis(5)).await`.
  **No new `use` line anywhere** — `advance` is always spelled by
  full path. The virtual `timeout(60s)`/`timeout(200ms)` wrappers stay
  virtual: on a paused runtime the sleep *was* already a virtual-clock
  step, so the deadline's meaning is unchanged (ruling Q2→2; §6 of
  testing_strategy).
  **Trailing-edge note (stage-3 trap (a) answered)**: no site needs
  the §6 `window + 1ms` rule — no migrated loop depends on a timer
  edge landing exactly at an advanced instant; every loop re-polls its
  predicate after each step, so a missed edge is caught by the next
  step. The bounded negatives (`:3285`) assert *absence*, where a
  delayed edge cannot flip the verdict. The explicit `advance` fires
  every timer in `(now, now+step]`, identical to what the
  auto-advance-on-park chain it replaces fired; the virtual timeline
  (and therefore every insta snapshot) is unchanged.
- **D1.2 — `engine.rs:4305`**: becomes
  `tokio::time::advance(Duration::from_millis(20)).await;` and the
  comment at `:4302-4303` names the step explicitly (one comment line
  rewritten: the step *is* the observation opportunity the closed lane
  gets; the following `CreateStack` assertion is unchanged).
- **D1.3 — `engine.rs:3285`**: `timeout(200ms)` + `expect_err` kept
  verbatim; only the yield spelling changes. A negation flipped here
  is a wrong test (vacuous pass) — stage 3 trap (b).
- **D1.4 — the guard lands RED-first** (dispatch §3): zero-rows form
  against the untouched tree → RED output quoted (all 22 findings,
  §4.2); rows added (today's counts) → GREEN quoted. One commit
  (`test(state): the workspace sleep-source guard (#2225 chunk 1)`).
  Then the migration commit drops the three state rows (removal, not
  zero-count rows) in the same commit as the 15-site rewrite
  (`test(state): the state suite steps virtual time explicitly
  (#2225 chunk 1)`).
- **D1.5 — guard mechanics**:
  - Scan roots (paths relative to
    `PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")`, i.e.
    the workspace root from the state crate's manifest):
    walk `crates/taskboard-state/tests`, `crates/taskboard-app/tests`,
    `crates/taskboard-sync-nextcloud/tests`,
    `crates/taskboard-sync-files-nextcloud/tests` (recursive, `.rs`
    only, sorted for determinism; skips `.snap`/`.toml` by extension);
    named files `crates/taskboard-app/src/bootstrap.rs`,
    `crates/taskboard-app/src/commands/sync.rs`,
    `crates/taskboard-storage-sqlite/src/connect.rs`.
  - Counted text: **comments stripped** (line + block, string-aware),
    strings counted (the UI inventory's posture; zero string-literal
    needle hits in the registered set today). No `#[cfg(test)]`
    stripping anywhere — walked files are entirely test code; the
    three named `src` files are counted raw because chunks 2–3 must
    drive even their `cfg(test)`-module sleeps to zero.
  - Needles (D1.6): built at compile time so the guard's own source
    (inside the walked set) never carries a matchable literal —
    `concat!("tokio::time", "::sleep")` and
    `concat!("thread", "::sleep")`. The second needle matches the
    full-path `std::thread::sleep` spelling exactly once per site and
    also covers a bare `thread::sleep` future spelling (C6). The
    guard's doc comments never spell the needles either (belt and
    braces; comments are stripped anyway).
  - Row shape: single-line `(path, needle, count)` tuples in a
    `const ROWS` (the `ExemptionRow` shape), with the per-row reason
    prose in the doc comment above it — never a verbose struct table
    (Sonar posture, dispatch §1 item 6).
  - **Unregistered file rule**: every walked/named file defaults to
    required-count 0 — a new file carrying any needle occurrence
    REDs the guard (bite C). A file with zero occurrences needs no
    row (zero rows are never written).
  - **Collected failure report**: the test accumulates ALL violations
    into one list and panics once — the RED run lists every finding
    (better RED evidence; the UI inventory's first-panic shape stops
    at the first row). Three pinned message classes:
    - unregistered: "unregistered: {count} {needle} site(s) in {path}
      — no registered row covers this; remove the sleep or land a
      reason-backed row in the same commit"
    - raised: "raised: {path} [{needle}] registered {n}, tree has {m}
      — a new sleep needs its own reason-backed row (this is how new
      violations surface)"
    - stale: "stale: {path} [{needle}] registered {n}, tree has {m}
      — the row (and its reason) must leave in the same commit that
      removed the sites"
- **D1.7 — Sonar divergence from the UI inventory** (the plan's one
  duplication-risk spot): the guard is one self-contained file — its
  walk is recursive (the UI's is two-level), its comment stripper is a
  single line-oriented string-aware pass (the UI's is a
  find()-indexing two-function char walk), its needles are
  `concat!`-built (the UI's are plain literals — impossible here, C5's
  cousin: the guard scans a set containing itself), its report is a
  collected-violations panic (the UI's is per-check `panic!`/
  `assert_eq!`), and no `inventory_common` sharing exists (different
  crate; deliberately not moved to a shared crate — that would add a
  test-only cross-crate dependency for one consumer). Different
  identifiers, different decomposition, different message texts. If
  the dupscan stand-in still flags a window, restructure the guard
  (fold the stripper into the walk), never weaken the scan.
- **D1.8 — bites A/A2/B/C are scratch patches** (never committed; each
  restored byte-exact; outputs quoted in the commit body and stage
  report), exactly per dispatch §3. Ordering keeps every bite
  compilable and honest:
  - **Bite B (stale row) runs on the guard-commit tree**, where rows
    still exist: scratch-migrate `snapshots.rs:516` sleep→advance
    without touching its row (registered 7, tree now 6) → the guard
    FAILS stale. Restore byte-exact. (Run it before the migration
    commit removes the rows.)
  - **Bite A (unregistered site) runs on the final tree**:
    scratch-revert `common/mod.rs:400`'s advance back to sleep (the
    state rows are gone by then, so there is no row to "raise") → the
    guard FAILS with the **unregistered** message on
    `common/mod.rs` — the raised-count scenario in its post-chunk-1
    shape (any re-added sleep lands on a file with no row). Restore
    byte-exact.
  - **Bite A2 (raised count) runs on the final tree**: scratch-edit
    one existing nonzero row's count one below the tree (e.g.
    `crates/taskboard-app/tests/common/mod.rs` tokio 2 → 1; the tree
    has 2) → the guard FAILS with the **raised** message ("registered
    1, tree has 2"). This bites the row-vs-tree mismatch arm directly;
    restore byte-exact.
  - **Bite C (unregistered file) runs on the final tree**: create
    `crates/taskboard-app/tests/zz_bite_c_scratch.rs` with a minimal
    `#[test]` fn carrying one `std::thread::sleep` (sync fn — a tokio
    sleep cannot `.await` there; the thread needle exercises the same
    walk path) → the guard FAILS unregistered on the new file. Delete
    the scratch file, restore, quote.
- **D1.9 — the guard's own test name** (exact):
  `the_sleep_source_inventory_is_total_and_stale_free` in
  `crates/taskboard-state/tests/sleep_source_guard.rs` (mirrors
  `the_ui_purity_inventory_is_total_and_stale_free`, distinct text).
  SPDX header `// SPDX-License-Identifier: MIT OR Apache-2.0`
  (library crate). The test file is its own crate root: std-only code,
  no unsafe, no new dependency — `[dev-dependencies]` untouched.
- **D1.10 — rows landed after this chunk** (19 rows / 47 sites; the
  15 state sites have no rows — migrated in this chunk): §4.3 table.
  Every row's reason names the chunk that will migrate it or the
  registered-forever reason, so later chunks' row edits are
  mechanical deletions.
- **D1.11 — no CI wiring**: the guard is an ordinary `nextest` test in
  the state crate's suite; it rides the existing Test Execution job.
  No new workflow step, no script, no pre-commit hook (hooks stay
  fmt+clippy+lints; the guard is stronger and CI-run for free).

## 4. Tasks — the whole allowed diff, and the proof protocol

### 4.1 The whole allowed diff (stage 2)

1. `crates/taskboard-state/tests/sleep_source_guard.rs` — NEW (one
   test, D1.5/D1.7/D1.9; ~150 lines).
2. `crates/taskboard-state/tests/common/mod.rs` — lines `:400` (sleep
   → advance) and doc `:391-392` (mechanism prose names the advance).
3. `crates/taskboard-state/tests/suite/engine.rs` — lines `:213`,
   `:1917`, `:3285`, `:4052`, `:4305` (+ its comment `:4302-4303`),
   `:4860`, `:5022` (sleep → advance; the `:4305` comment per D1.2).
4. `crates/taskboard-state/tests/snapshots.rs` — lines `:516`, `:609`,
   `:708`, `:742`, `:1108`, `:2124`, `:3303` (sleep → advance).

Nothing else. Zero caller edits (the 59 `eventually` callers, 4
`wait_draining` callers, 3 `quiesced_pointer` callers, 8
`wait_for_task` callers, 1 `wait_for_outbox` caller keep their lines
byte-identical). Zero import lines. Zero `snapshots/*.snap` bytes.

### 4.2 Stage-2 order of work (TDD)

1. Write the guard in **zero-rows form** (empty `ROWS`).
2. `scripts/memory-gate.sh cargo nextest run -p taskboard-state
   --test sleep_source_guard` → **RED**. The panic must list exactly
   22 findings (all live (file, needle) pairs; the counts below are
   the plan's measured expectation — stage 2 diffs its output against
   this list):
   - `crates/taskboard-state/tests/common/mod.rs` tokio 1;
     `suite/engine.rs` tokio 7; `snapshots.rs` tokio 7 (15 state
     sites)
   - `crates/taskboard-app/tests/cli/cli_lock.rs` tokio 1;
     `cli/cli_ipc.rs` tokio 3; `cli/cli_reminders.rs` tokio 2;
     `it_cli.rs` tokio 1 + thread 1; `it_docker.rs` tokio 5;
     `common/mod.rs` tokio 2; `services/files_sync_convergence.rs`
     tokio 5; `services/ipc.rs` tokio 1; `services/web_dashboard.rs`
     tokio 1; `core/daemon_signals.rs` thread 4; `cli/cli_tty.rs`
     thread 3 (21 app-test sites)
   - `crates/taskboard-app/src/bootstrap.rs` tokio 5;
     `crates/taskboard-app/src/commands/sync.rs` tokio 1;
     `crates/taskboard-storage-sqlite/src/connect.rs` tokio 1
   - `crates/taskboard-sync-nextcloud/tests/it_docker.rs` tokio 6;
     `common/mod.rs` tokio 3; `common/sync_pair.rs` tokio 1;
     `crates/taskboard-sync-files-nextcloud/tests/common/mod.rs`
     tokio 1
   Total: 15 + 21 + 7 + 11 + 8 = **62 sites / 22 findings**.
3. Add `ROWS` (today's counts = the 22 findings verbatim) with the
   reason prose (§4.3) → same command → **GREEN**. Quote both runs
   verbatim in the commit body.
4. Commit `test(state): the workspace sleep-source guard (#2225 chunk 1)`
   (RED + GREEN quotes in the body).
5. **Bite B on this tree** (scratch patch): migrate
   `snapshots.rs:516` sleep→advance without touching its row → the
   guard FAILS stale ("snapshots.rs … registered 7, tree has 6").
   Restore byte-exact. Quote.
6. The migration: the 15 sites per D1.1–D1.3 + doc lines; REMOVE the
   three state rows (`common/mod.rs`, `suite/engine.rs`,
   `snapshots.rs`) from `ROWS` in the same edit.
7. **Bites A, A2 and C on the final tree** (scratch patches, restored
   byte-exact each): A — revert `common/mod.rs:400`'s advance back to
   sleep → guard FAILS **unregistered** on `common/mod.rs` (no row
   covers it any more); A2 — scratch-lower one nonzero row's count
   below the tree (`crates/taskboard-app/tests/common/mod.rs` tokio
   2 → 1, tree 2) → guard FAILS **raised** ("registered 1, tree has
   2"); C — create `crates/taskboard-app/tests/zz_bite_c_scratch.rs`
   with a minimal `#[test]` fn carrying one full-path
   `std::thread::sleep` (a sync fn cannot `.await` a tokio sleep; the
   thread needle exercises the same walk path; the scratch file is
   never compiled by the `-p taskboard-state` guard run — it only
   needs to exist on disk) → guard FAILS **unregistered** on the new
   file. Delete the scratch file, restore, quote all three.
8. Commit `test(state): the state suite steps virtual time explicitly
   (#2225 chunk 1)` (preservation + bites + timing evidence in the
   body, §4.5).

### 4.3 The landed ROWS table (19 rows / 47 sites) and reasons

Reason prose goes in the doc comment above `ROWS`, one line per row,
citing the migrating chunk or the registered-forever reason:

| Row (path, needle, count) | Reason |
|---|---|
| `app/tests/cli/cli_lock.rs`, tokio, 1 | child-exit wait; chunk 4 rewrites (I3), row leaves there |
| `app/tests/cli/cli_ipc.rs`, tokio, 3 | daemon/successor exit waits; chunk 4 (I3) |
| `app/tests/cli/cli_reminders.rs`, tokio, 2 | sink poll + quiet window; chunk 4 (I3/I4) |
| `app/tests/cli/cli_tty.rs`, thread, 3 | `:1008`/`:1094` flock+socket polls chunk 4 (I4); `:2064` signal-pacing gap registered forever |
| `app/tests/core/daemon_signals.rs`, thread, 4 | `:110`/`:146`/`:233` exit+negative waits chunk 4 (I3); `:154` pacing gap registered forever |
| `app/tests/it_cli.rs`, tokio, 1 | done-state read-back poll; chunk 4 (I4) |
| `app/tests/it_cli.rs`, thread, 1 | `wait_for_socket`; chunk 4 (I4) |
| `app/tests/it_docker.rs`, tokio, 5 | live-tier polls; chunk 5 (I1/I4) |
| `app/tests/common/mod.rs`, tokio, 2 | `:593` Server(500) backoff registered forever (protects the live Deck; nothing observable signals recovery); `:746` the registered process-tier poll helper's yield (I4) |
| `app/tests/services/files_sync_convergence.rs`, tokio, 5 | paused-clock waits; chunk 2 (I2) → zero |
| `app/tests/services/ipc.rs`, tokio, 1 | boot-settle poll; chunk 5 (I4) |
| `app/tests/services/web_dashboard.rs`, tokio, 1 | port-close poll; chunk 5 (I4) |
| `app/src/bootstrap.rs`, tokio, 5 | connector_module_tests waits (cfg(test)); chunk 3 → zero |
| `app/src/commands/sync.rs`, tokio, 1 | publish-spam cadence loop (cfg(test)); chunk 2 (I2) → zero |
| `storage-sqlite/src/connect.rs`, tokio, 1 | pool-size probe (cfg(test), mutant-world); chunk 3 (yield_now) → zero |
| `sync-nextcloud/tests/it_docker.rs`, tokio, 6 | server read-back polls; chunk 6 (I4) → zero |
| `sync-nextcloud/tests/common/mod.rs`, tokio, 3 | `:528`/`:590` chunk 6; `:116` backoff registered forever |
| `sync-nextcloud/tests/common/sync_pair.rs`, tokio, 1 | `eventually` helper; chunk 6 (I1) → zero |
| `sync-files-nextcloud/tests/common/mod.rs`, tokio, 1 | `:79` backoff registered forever |

Steady state after chunk 6: 6 rows / 6 sites remain (3 backoff
helpers, 2 pacing gaps, 1 poll-helper yield), everything else zero or
absent; any new sleep anywhere in the registered set fails CI loudly.

### 4.4 What stage 2 must NOT do

No caller edits; no signature changes; no deadline or expect-message
tweaks; no "improvements" to loop shapes (no `while let`, no
restructured closures) — the diff is line-level spelling; no extra
doc-comment rewrites beyond `common/mod.rs:391-392` and
`engine.rs:4302-4303`; no touching `reminders.rs` (already migrated,
C1); no snapshot file edits; no `Cargo.toml` change.

### 4.5 Proof protocol (stage 2 quotes verbatim in commit bodies)

The #2231 D4/D6 shape — preservation proof plus the guard's true
RED/GREEN plus bites; no behavioural RED/GREEN pair exists for the
migration itself (no behaviour change).

1. **Guard RED** (zero-rows vs untouched tree): the collected panic
   listing 22 findings / 62 sites (§4.2's list) — quote whole.
2. **Guard GREEN** (rows added): pass line — quote whole.
3. **Preservation**: `scripts/memory-gate.sh cargo nextest list -p
   taskboard-state` before (the guard commit's tree) and after (the
   migration tree): identical test sets; **232** test fns expected
   before (85 engine + 51 snapshots + 22 undo + 22 reminders + 11
   reminders_deadline + 10 habits + 7 settings + 5 reflection + 3
   watch_metrics + 3 tracking + 3 sqlite_smoke + 3 manifest_routing +
   3 journal_degraded + 3 proptest + 1 persist_span) and **233**
   after (the guard adds one). Names byte-identical otherwise.
4. **Suite green both sides**: `scripts/run-quality-gates.sh cargo
   nextest run -p taskboard-state` pass/fail counts on the guard tree
   and the final tree.
5. **Bites A/A2/B/C** outputs (D1.8's ordering: B on the guard tree;
   A, A2, C on the final tree) — all three pinned message classes
   proven directly (unregistered, raised, stale).
6. **Snapshot bit-identity**: `git diff origin/main...HEAD --
   crates/taskboard-state/tests/snapshots/` is EMPTY (the state
   content is bit-identical; any `.snap` diff is a BUG — stop and
   investigate, do not regenerate).
7. **Caller preservation**: `grep -c "eventually(&" crates/taskboard-state/tests/`
   before/after (56 engine + 3 watch_metrics = 59); same for
   `wait_draining(&` (4), `quiesced_pointer(&` (3), `wait_for_task(&`
   (8), `wait_for_outbox(&` (1).
8. **Timing sanity** (recorded, never asserted): the touched tests'
   nextest wall times before/after — `advance` is never slower than
   the auto-advance it replaces (both drive the same virtual clock;
   the observation goes in the stage report, not an assertion).

### 4.6 Commits (exact subjects)

1. `docs(plan): sleep pollers chunk 1 — the state suite advances the
   clock, and the sleep-source guard (#2225)` — this plan (landed:
   `bb072e854`; any plan correction gets its own `docs(plan):`
   commit).
2. `test(state): the workspace sleep-source guard (#2225 chunk 1)`
3. `test(state): the state suite steps virtual time explicitly
   (#2225 chunk 1)`
Every commit standalone (rebase-merge hygiene: correct build, hooks
pass, no WIP, no duplicate-subject fixups).

## 5. Named tests (exact)

- **New** (the dispatch's only new test):
  `crates/taskboard-state/tests/sleep_source_guard.rs` ::
  `the_sleep_source_inventory_is_total_and_stale_free` — RED against
  the zero-rows form (§4.2 step 2), GREEN with rows, bites A/A2/B/C
  prove all three pinned failure classes directly (unregistered site,
  raised count, stale row).
- **Preservation set** (names and count unchanged; verified by
  `nextest list -p taskboard-state` before/after, §4.5 item 3): the
  whole `taskboard-state` suite — 232 test fns — including the
  touched tests reachable through the helpers:
  - through `eventually` (59 callers): 56 `suite/engine.rs` tests +
    3 `suite/watch_metrics.rs` tests;
  - through `wait_draining` (4), `quiesced_pointer` (3),
    `wait_for_task` (8), `wait_for_outbox` (1): their engine.rs /
    snapshots.rs callers;
  - directly containing a site: `engine_stays_a_daemon_when_commands_and_reports_close`,
    `a_quiet_day_is_a_full_no_op`,
    `survivor_closing_only_the_commands_lane_keeps_the_loop_alive`,
    `survivor_a_settings_only_user_data_report_lands`,
    `u3_closed_user_data_lane_keeps_serving_commands`,
    `s3_sync_ingestion_binds_and_pulls`,
    `s4_sync_resolution_drains_outbox`,
    `s6_network_lost_restored_cycle`, `s10_boards_reset`,
    `s_deck_full_sync_golden`, `s_files_board_sync_golden`.
- **Not touched** (premise C1): every `reminders.rs` test — its local
  `eventually`/`wait_draining` are already advance-based.

## 6. Goldens and snapshots

- No golden PNG, `.geometry.toml` sidecar, or golden-ledger change
  (the state crate has none). **PR class: NOT held.**
- Insta snapshots (`crates/taskboard-state/tests/snapshots/*.snap`):
  the diff must be **byte-empty** (§4.5 item 6). The virtual timeline
  is unchanged by construction (D1.1's trailing-edge note); a changed
  snapshot is a bug in the migration, not a golden to re-record.
- `proptest.proptest-regressions` must not change (no property test
  is touched; if a regression file changes, something behavioural
  happened — stop).

## 7. Gates

Stage 2 and stage 3 both run, in this order:

1. Pre-commit hooks on every commit (fmt + workspace clippy through
   the memory gate + slint/stage-digest/mockup checks) — never
   `--no-verify`.
2. `scripts/memory-gate.sh --preflight cargo fmt --all -- --check`
   (compiles nothing — preflight mode per the dispatcher rule).
3. `scripts/memory-gate.sh --preflight cargo deny check` (no new
   dependency; still run — it is the dependency audit's standing
   spelling).
4. The chunk gate (hermetic, whole crate, never a subset):
   `scripts/run-quality-gates.sh cargo nextest run -p taskboard-state`
   — expected ~2–4 min warm through the scheme-D target dir
   `/var/tmp/taskboard-target/test-sleep-pollers-q2-state-suite-2026-12-22`.
5. Targeted guard runs for the RED/GREEN quotes:
   `scripts/memory-gate.sh cargo nextest run -p taskboard-state
   --test sleep_source_guard`.
6. **The dispatcher's standing decision (binding, restated in both
   stage prompts): no local workspace suite.** CI's Test Execution
   and Code Coverage jobs are the oracle; the coverage trio never
   runs locally; a stage that cannot get the chunk gate green due to
   a contended lock commits its landed work, reports "gate deferred:
   lock held by <holder>", and ends the stage (flock-deferral rule).

No docker tier, no env-law step (this chunk touches no config/env/
settings handling — the `TASKBOARD_PTY_TEST_GAP_LOG` rule does not
apply), no UI-crate suite (no UI file is touched), no doc tests
affected (no doc-example code changes).

Sonar duplication stand-in before stage 2 reports and again before
the PR opens (stage 3):
`python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10; echo "exit=$?"`
— pass iff exit 0 AND no `counted:` line reports more than 0 new
lines; quote the exact lines. `informational:` lines never count.

## 8. Sibling overlap and cut order

- Chunks run **strictly serial 1 → 2 → 3 → 4 → 5 → 6** (dispatch §1):
  every later chunk edits THIS chunk's guard file (`ROWS` + reason
  prose), so no parallelism is available even where files are
  disjoint.
- This chunk is the only writer of `crates/taskboard-state/tests/**`
  in the whole dispatch (dispatch §4 "Sibling overlap: none"). The
  guard file becomes the serially-owned shared file from the moment
  this chunk's PR lands.
- Files this chunk owns outright: the four paths in §4.1. No other
  chunk touches them except through the guard's `ROWS` — which lives
  in a file this chunk creates.
- If this chunk's PR has not landed when a later chunk's stage 1
  starts, that stage 1 must STOP and report — the dispatch plan makes
  chunk 1 a hard predecessor (the later chunks would otherwise plan
  rows against a table that does not exist).

## 9. Mutation hand-off note

- **No `cargo mutants` in stages 2 or 3** (operator ruling
  2026-12-16; AGENTS §10) — not even a shard. `cargo mutants --list`
  stays allowed for accept-list coordinates but is not needed here.
- The touched files are test files; `cargo-mutants` mutates library
  source, so this chunk's diff is invisible to mutation testing except
  through the suite that guards it. The relevant accept-list pins sit
  on `crates/taskboard-domain/src/*.rs` coordinates only (dispatch
  §11 confirms at `5c944fcea`); this chunk adds no production line,
  so no pinned coordinate can shift. Hand-off to the dispatcher:
  nothing at risk, no note for a future mutation chunk.

## 10. Explicit non-goals and filed findings

### 10.1 Non-goals (binding)

- No caller edits (the 75 helper call sites keep lines byte-identical
  — 59 `eventually` + 4 `wait_draining` + 3 `quiesced_pointer` + 8
  `wait_for_task` + 1 `wait_for_outbox`).
- No app, sqlite, sync-nextcloud, sync-files-nextcloud, or UI crate
  file changes (the guard *scans* them; it does not edit them).
- No production byte (the three named `src` files are only counted;
  their sleeps are chunks 2–3's work).
- No insta snapshot content change; no golden change; no test renamed
  or deleted; no new wait primitive; no CI/script/hook wiring; no
  rule-text change in AGENTS.md or docs/testing_strategy.org (the
  sharper sentence is the dispatcher's post-chunk-6 follow-up).
- `reminders.rs` is not touched (C1 — already migrated).
- The five registered-forever sleeps (3 backoffs, 2 pacing) stay as
  rows; this chunk does not judge them (dispatch §12).

### 10.2 Filed findings

- **Comment on #2225** (issuecomment-7965723761, 2026-12-22): the C1
  caller-count correction (59 not 77; `reminders.rs` already migrated
  and untouched), the C3 pause-posture precision (13/47 in
  `snapshots.rs`, all 15 sites caller-verified paused), and the C5
  comment-literal fact behind the guard's comment stripping. No new
  issue filed: the corrections are inventory facts about work this
  dispatch already owns, not new out-of-scope ideas. #2249 (the
  signal-pacing observability idea) already exists and covers the
  registered-forever pacing rows' future.

## 11. Needs a ruling

None. The operator's decision 14 settles the rewrite-vs-exempt
question for both classes; the dispatch plan's §12 records that the
residual calls (honesty rows for non-wait sleeps; the guard's single
home in `taskboard-state`) are binding. Stage 1's two remaining
judgment calls are recorded as binding decisions, not rulings:
- the thread needle spelling `thread::sleep` (covers today's
  `std::thread::sleep` sites once and future-proofs the bare
  spelling; D1.6/C6),
- the collected-violations RED shape (better evidence; D1.5),
and neither changes user-visible behaviour, workflow cost, a type
rule, or tool policy — the dispatch plan's own criteria for §11.

## 12. Stage prompts (paste-ready)

(restated verbatim at the top of both prompts — the long-command
discipline, the gate spellings, the no-local-workspace-suite ruling,
the mutation ban, the backlog duty, and this chunk's scope split.)

### 12.1 Stage 2 (implementation) — paste-ready

```text
You are the stage-2 IMPLEMENTATION agent for chunk 1 of the tokio-sleep
pollers rewrite (#2225, "Q2 state suite + the guard") in the worktree
/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-sleep-pollers-q2-state-suite-2026-12-22
(branch test/sleep-pollers-q2-state-suite-2026-12-22). If the worktree is
missing, recreate it from the MAIN checkout only:
git fetch origin --prune && git worktree add -b
test/sleep-pollers-q2-state-suite-2026-12-22
/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-sleep-pollers-q2-state-suite-2026-12-22 origin/main
(if that branch or worktree path's PR already landed, use <branch>-v2 per
AGENTS §8 and report the rename). Your shell's cwd resets on EVERY
command: start every command with an explicit cd into the worktree. Never
read or measure code in /home/viktoria/src/taskboard (stale checkout).

READ FIRST: .artifacts/templates/stage-digests/implementer.md, then
AGENTS.md, docs/testing_strategy.org §6/§6.1/§6.2/§9, the dispatch plan
.artifacts/plans/2026-12-22-tokio-sleep-pollers-dispatch-plan.md §0-§4
(chunk 1; branch copy b8237bd14 / PR #2250), and the chunk plan
.artifacts/plans/2026-12-22-sleep-pollers-q2-state-suite-plan.md — the
chunk plan's §3 decisions D1.1-D1.11, §4 tasks, and §4.5 proof protocol
are binding; deviations need a recorded reason in your report.

LONG-COMMAND DISCIPLINE (binding, verbatim): a subagent is killed after
~600s without observable activity — any command expected to exceed ~5
minutes runs backgrounded with short interleaved polls and useful work
between polls; commit all landed work BEFORE any wait; if the gate lock
is contended and no useful work remains, commit and report "gate
deferred: lock held by <holder>" and end the stage. NEVER kill by
pattern; kill only a PID you spawned.

GATES (exact spellings): EVERY cargo invocation routes through
scripts/memory-gate.sh (never bare cargo). Compiles-nothing commands run
--preflight: scripts/memory-gate.sh --preflight cargo fmt --all -- --check
and scripts/memory-gate.sh --preflight cargo deny check. The suite gate
is scripts/run-quality-gates.sh cargo nextest run -p taskboard-state.
Targeted guard runs: scripts/memory-gate.sh cargo nextest run -p
taskboard-state --test sleep_source_guard. THE DISPATCHER'S STANDING
DECISION: no local workspace suite, no coverage trio, ever — CI's Test
Execution and Code Coverage jobs are the oracle. Never cargo mutants
(operator ruling 2026-12-16); never edit scripts/mutation-accepted.txt;
never --no-verify. Before any commit: grep MemAvailable /proc/meminfo
must be >= 16000000 kB (poll with a background until-loop; no foreground
sleeps).

ORDER OF WORK (TDD; the chunk plan §4.2 is the authoritative order):
(a) write crates/taskboard-state/tests/sleep_source_guard.rs in ZERO-ROWS
form (empty ROWS) per chunk-plan D1.5/D1.6/D1.7/D1.9 — needles built with
concat! ("tokio::time" + "::sleep", "thread" + "::sleep"), comments
stripped string-aware before counting, recursive sorted walk over
crates/taskboard-state/tests, crates/taskboard-app/tests,
crates/taskboard-sync-nextcloud/tests,
crates/taskboard-sync-files-nextcloud/tests plus the three named src
files (crates/taskboard-app/src/bootstrap.rs,
crates/taskboard-app/src/commands/sync.rs,
crates/taskboard-storage-sqlite/src/connect.rs), violations COLLECTED and
panicked once with the three pinned message classes (unregistered /
raised / stale), test fn the_sleep_source_inventory_is_total_and_stale_free,
SPDX header // SPDX-License-Identifier: MIT OR Apache-2.0;
(b) run the targeted guard command — RED — the panic must list exactly
22 findings / 62 sites matching chunk-plan §4.2 step 2's measured list;
quote the whole RED output;
(c) add ROWS with today's counts (the 22 findings verbatim) + the
per-row reason prose per chunk-plan §4.3 — same command — GREEN; quote it;
(d) commit: test(state): the workspace sleep-source guard (#2225 chunk 1)
with the RED and GREEN outputs in the body;
(e) bite B ON THIS TREE (scratch patch, never committed, restored
byte-exact): migrate snapshots.rs:516 sleep->advance without touching its
row — expected FAIL stale ("registered 7, tree has 6" on snapshots.rs);
restore; quote;
(f) the migration per chunk-plan D1.1-D1.3: exactly the 15 sites listed
in chunk-plan §2.1 (common/mod.rs:400 + doc :391-392; engine.rs :213,
:1917, :3285, :4052, :4305 + comment :4302-4303, :4860, :5022;
snapshots.rs :516, :609, :708, :742, :1108, :2124, :3303), mechanical
spelling tokio::time::sleep(d) -> tokio::time::advance(d), per-file
duration style per D1.1 (engine.rs bare Duration; the other two files
std::time::Duration full path), NO new use lines, NO caller edits, NO
other doc/comment edits beyond the two named, AND remove the three state
rows from ROWS in the same edit (rows for migrated-to-zero files are
removed, never kept at 0);
(g) bites A, A2 and C ON THE FINAL TREE (scratch patches, restored
byte-exact): A — revert common/mod.rs:400's advance back to sleep —
expected FAIL unregistered on common/mod.rs (no row covers it any
more); A2 — scratch-lower one existing nonzero row's count below the
tree (app/tests/common/mod.rs tokio 2 -> 1, tree has 2) — expected
FAIL raised ("registered 1, tree has 2"); C — create a scratch file
crates/taskboard-app/tests/zz_bite_c_scratch.rs containing a minimal
#[test] fn with one full-path std::thread::sleep (a sync fn cannot
.await a tokio sleep; the scratch file is never compiled by the
-p taskboard-state guard run — it only needs to exist on disk) —
expected FAIL unregistered on the new file; delete it, restore, quote
all three;
(h) preservation proof per chunk-plan §4.5: scripts/memory-gate.sh cargo
nextest list -p taskboard-state before/after (232 fns before, 233 after,
names otherwise identical); suite green via scripts/run-quality-gates.sh
cargo nextest run -p taskboard-state on the guard tree AND the final tree
(quote pass/fail counts); git diff origin/main...HEAD --
crates/taskboard-state/tests/snapshots/ must be EMPTY (a changed .snap is
a BUG: stop and report, never regenerate);
(i) commit: test(state): the state suite steps virtual time explicitly
(#2225 chunk 1) with the preservation + bite + timing evidence in the
body.
COMMITS: every commit standalone (rebase-merge hygiene) — correct build,
hooks pass, <type>(<module>): <short desc> (#2225 chunk 1) + evidence
body, no WIP, no duplicate-subject fixups (amend/reword instead). The
pre-commit hooks run a gated workspace clippy; docs are already landed
before you wait on anything.

SCOPE GUARD: the whole allowed diff is chunk-plan §4.1 (four paths,
nothing else). reminders.rs is NOT touched (its local helpers are already
advance-based — chunk-plan C1). If you believe any premise in the chunk
plan is wrong at the current tree, STOP on that point, verify, and report
— do not improvise a fifth wait shape or a guard redesign.

NO PUSH, NO PR — shipping is stage 3's last task. Never touch main or any
other worktree.

BACKLOG DUTY: the moment you find out-of-scope work, search first
(gh issue list --repo D4id4los/taskboard --search "<keywords>" --state
all --limit 20), then comment on the existing issue or file a new
backlog: issue with the FULL label set at filing (queue backlog; category;
p1/p2/p3; effort:low|medium|high; scope:existing|new; existing labels
only). gh works only from inside a git repo — run it from the worktree
and check it prints the issue URL. Report the numbers.

REPORT: per-gate results with counts, the whole RED and GREEN outputs,
bite outputs A/A2/B/C, preservation numbers, timing sanity note, any
deviation from the chunk plan and why, issues filed or commented.
```

### 12.2 Stage 3 (review) — paste-ready

```text
You are the stage-3 REVIEW agent for chunk 1 of the tokio-sleep pollers
rewrite (#2225, branch test/sleep-pollers-q2-state-suite-2026-12-22) in
the worktree
/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-sleep-pollers-q2-state-suite-2026-12-22.
Your scope ENDS at PR-open: you do NOT watch CI, do NOT merge, do NOT do
teardown (the dispatcher owns gh pr checks --watch, mergeStateStatus
verification, worktree teardown, and at-merge issue closures).

READ FIRST: .artifacts/templates/stage-digests/reviewer.md, then
AGENTS.md, docs/testing_strategy.org §6/§6.1/§6.2/§9, the dispatch plan
.artifacts/plans/2026-12-22-tokio-sleep-pollers-dispatch-plan.md §0-§4
(chunk 1; branch copy b8237bd14 / PR #2250), and the chunk plan
.artifacts/plans/2026-12-22-sleep-pollers-q2-state-suite-plan.md. Your
shell's cwd resets on EVERY command: start every command with an explicit
cd into the worktree. Never read or measure code in
/home/viktoria/src/taskboard.

BEGIN BY REBASING: git fetch origin --prune; rebase the branch onto
origin/main (AGENTS §8 rebase dance if an earlier chunk of this dispatch
landed under you: drop already-merged duplicate commits, resolve only
real conflicts); --force-with-lease push ONLY if history was rewritten
(plain --force is never acceptable). Then review the full post-rebase
diff: git diff origin/main...HEAD.

FUNCTIONAL FOCUS — this chunk's specific traps (each one checked
explicitly, named in your report):
(a) an advance that steps PAST a re-armed timer's deadline is needed
nowhere in this chunk (chunk-plan D1.1's trailing-edge note) — verify
every migrated loop re-polls its predicate after each step and none
depends on an exact-timer-edge landing;
(b) the bounded negative (engine.rs:3285) keeps timeout(200ms) +
expect_err semantics EXACTLY — a negation flipped is a vacuous-pass test;
(c) every commit's tree is row-consistent: the guard-commit tree has
today's 22 rows; the migration commit removes the three state rows IN
THE SAME commit as the sites' rewrite (an intermediate red commit under
rebase merges is a finding);
(d) no caller of eventually/wait_draining/quiesced_pointer/wait_for_task/
wait_for_outbox changed a byte — predicates, deadlines, expect messages
byte-identical (chunk-plan §4.5 item 7's greps, re-run);
(e) no insta snapshot content changed: git diff origin/main...HEAD --
crates/taskboard-state/tests/snapshots/ is EMPTY;
(f) the guard's mechanics per chunk-plan D1.5-D1.7: comments stripped
(string-aware) so app/tests/common/mod.rs:740's doc-comment literal does
not vote; needles concat!-built (the guard's own source must never
contain a matchable literal); thread needle matches std::thread::sleep
exactly once; walked sets + three named src files; unregistered file
defaults to 0; violations collected into ONE panic with the three
pinned message classes;
(g) reminders.rs untouched; the whole diff equals chunk-plan §4.1's four
paths and nothing else.

CODE-QUALITY MANDATE (binding): beyond functional review, evaluate
(a) code quality: naming, comment discipline (comments state
constraints, not narration), idiomatic use of the approved stack, no
dead code or speculative generality, test quality per AGENTS §5;
(b) the Single Responsibility Principle: the crate-role boundaries of
AGENTS §2 are the SRP line — a boundary violation is an SRP violation;
(c) a single level of abstraction per function body. A review finding
that a migrated wait can still miss its condition (lost wakeup,
predicate re-read gaps) is a BLOCKER, not style. A review finding that
the guard's scan can be bypassed (a spelling that evades both needles,
a file-set hole) is a BLOCKER.

GATES you re-run (evidence block from stage 2 held — re-run the gates
themselves, not the whole investigation): scripts/run-quality-gates.sh
cargo nextest run -p taskboard-state; scripts/memory-gate.sh --preflight
cargo fmt --all -- --check; scripts/memory-gate.sh --preflight cargo
deny check. LONG-COMMAND DISCIPLINE applies to you verbatim: any command
expected over ~5 minutes runs backgrounded with short interleaved polls;
commit landed work BEFORE any wait; if the gate lock is contended and no
useful work remains, commit and report "gate deferred: lock held by
<holder>" and end the stage. EVERY cargo invocation routes through
scripts/memory-gate.sh; never bare cargo; never the coverage trio (CI's
Code Coverage job is the oracle — THE DISPATCHER'S STANDING DECISION: no
local workspace suite); never cargo mutants; never
scripts/mutation-accepted.txt; never --no-verify. NEVER kill by pattern.

FIX every issue directly on the branch (amend/reword into the owning
commit — no duplicate-subject fixups; every commit standalone).

SHIP (your last tasks, in order):
1. Sonar duplication stand-in: python3 -I -B
/var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10; echo "exit=$?"
— pass iff exit 0 AND no counted: line reports more than 0 new lines;
quote the exact lines in your report (informational: lines never count).
If it flags the guard's stripper/assert, restructure the guard per
chunk-plan D1.7 — never weaken the scan.
2. Push the branch to origin.
3. Open the PR to main with gh. TITLE: test(state): the state suite
steps virtual time and the sleep-source guard lands (#2225 chunk 1).
BODY must contain: the chunk's scope (the four paths of chunk-plan
§4.1); the proof evidence (RED/GREEN quotes condensed, preservation
232->233, bites A/A2/B/C, snapshot-diff-empty, gate counts, dupscan lines);
a line naming issue #2225 as "related, untouched by this PR" — NEVER
after a close keyword; NO Closes line of any kind (the issue closes
with chunk 6; the dispatcher checks closingIssuesReferences). Merge
class: ordinary single-PR targeted at main, rebase-merge, no stack;
ON GREEN.
4. Report: verdict, findings (functional + mandate), what you fixed,
PR URL, the dupscan lines. NO CI watch, NO teardown.

BACKLOG DUTY: unchanged — search first, then comment/file with the full
label set; report numbers (gh only from inside the worktree; check the
URL prints).
```

### 12.3 PR body skeleton (stage 3 fills the evidence)

```markdown
test(state): the state suite steps virtual time and the sleep-source guard lands (#2225 chunk 1)

Chunk 1 of the tokio-sleep pollers rewrite (dispatch plan
.artifacts/plans/2026-12-22-tokio-sleep-pollers-dispatch-plan.md, PR #2250).

Scope (the whole diff, four paths):
- NEW crates/taskboard-state/tests/sleep_source_guard.rs — the one
  workspace sleep-source inventory: two needles, comment-stripped scan,
  four walked test roots + three named src files, 19 reason-backed rows,
  two-sided honesty (unregistered / raised / stale all bite).
- crates/taskboard-state/tests/common/mod.rs — the suite-wide
  `eventually` helper steps the paused clock explicitly (advance, 5 ms
  turns under the virtual 60 s deadline); doc names the mechanism.
- crates/taskboard-state/tests/suite/engine.rs — 7 sites sleep -> advance
  (mechanical; loop/predicate/deadline/conviction unchanged).
- crates/taskboard-state/tests/snapshots.rs — 7 sites sleep -> advance
  (mechanical; the insta snapshots are byte-identical).

Evidence: <stage 2/3 fill — RED 22 findings / 62 sites; GREEN; preservation
232->233; bites A/A2/B/C; snapshot diff empty; gate counts; dupscan lines>

Issue #2225 is related, untouched by this PR (it closes with chunk 6;
this PR carries no Closes line by design).
```
