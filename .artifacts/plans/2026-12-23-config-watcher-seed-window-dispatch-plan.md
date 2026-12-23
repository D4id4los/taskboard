# [Dispatch plan] Config watcher seed window (#2267) — chunk plan & agent prompts

- **Date**: 2026-12-23
- **Kind**: stage-1 chunk plan of the three-stage dispatch protocol
  (planning → implementation → review), one chunk: the config
  live-reload watcher's foreign-edit seed becomes the boot's own
  capture, closing the [boot decode, first poll] publish window.
  No code in this commit.
- **Origin**: issue #2267 (`backlog:` `bug` `p3` `effort:low`
  `scope:existing`), filed by the #1998 chunk's entry journeys; the
  #1998 chunk plan (`.artifacts/plans/2026-12-22-session-config-watcher-plan.md`,
  on PR #2269's branch `fix/session-config-watcher-2026-12-22`) §4
  T2/T3 is the discovering journeys; the accepted UX journey plan
  governing the repaired behaviour is
  `.artifacts/plans/2026-12-16-roaming-settings-consumption-ux-plan.md`
  (US-7/S1's config-file leg).
- **Status**: READY — dispatchable now. Merge class: **on green** (§5).
  Sequencing: PR #2269 (the session boots gain the watcher) is open,
  all checks green, queued to land first; this chunk is independent of
  it (the window exists on the daemon/kiosk boots on today's main) and
  composes with it — §2.4 prescribes the single-line rebase adaptation
  into #2269's `spawn_session_config_actors` seam.

## 1. Premises — measured on origin/main @ `8a93bf6424adda622376ae06045f6be14b6587c3`

Every claim below was re-measured on this tree by this planner; each
carries the `file:line` actually read.

| # | The issue's claim | Measured verdict | Evidence |
|---|---|---|---|
| P1 | `run` seeds its foreign-edit memory with a FRESH read of the file at the actor's first poll, not the boot decode's map | **Holds.** `run`'s first statement is `let mut last_explicit = crate::ui::roaming_merge_inputs(Some(&watched)).map(\|inputs\| inputs.explicit);` — a fresh file read at the task's first poll, before the event loop arms | `crates/taskboard-app/src/config_watcher.rs:231-232` |
| P2 | The `run` head doc over-promises ("seeded from the boot decode … diffs against the file as the boot read it") | **Holds.** The doc comment (228-230) claims the boot decode; the code two lines below re-reads. Comment-vs-code divergence, the fix makes the doc true | `config_watcher.rs:228-232` |
| P3 | The window is [boot decode, first poll] | **Holds, and is wider than the issue's estimate** (see P6) | — |
| P4 | The damage is publish-only; the applied leg converges | **Holds.** `reload_once`'s apply half re-reads and re-merges from fresh per-pass inputs (`inputs` at :124, the mint at :159-170), so a later reload applies the merged snapshot; only the foreign-edit publish pass (:134-154, the `PublishRoamingSetting` loop) is skipped, and the home row never gains the edit until a later delta | `config_watcher.rs:124, 134-154, 159-186` |
| P5 | On a current-thread test runtime the window is deterministic and wide — the seed defers until the test's first await, after the edit | **Holds.** `#[tokio::test]` is current-thread; a `tokio::spawn`ed task body is first polled when the test task first awaits, so the edit written after spawn but before the first await is provably inside the seed. The #1998 entry journeys hit exactly this (origin plan §4 T2: "the desktop journey failed its home-row assert on exactly this ordering until the test forced seed-before-edit") | origin plan §4 T2; `config_watcher.rs:774-783` (the workaround: `us7_s1_…` hand-captures `seen` before the write) |
| P6 | "a window of microseconds-to-milliseconds in production (multi-thread runtime)" | **Corrected: the production window is the whole boot tail**, not the spawn-to-poll slice. The boot's own merge-inputs read — the anchor the seed should be pinned to — happens mid-bootstrap at `bootstrap.rs:1567`; the watcher spawns only after the entire boot tail completes (`bootstrap_in_inner` spawns engine :1581, notifier :1639, escalation, connectors, sync, IPC, web; `boot_and_serve` then returns and `spawn_config_watcher` runs at `main.rs:669`), plus the spawn-to-first-poll scheduler gap. On a low-power kiosk boot that is tens-to-hundreds of milliseconds, not microseconds. The issue's headline claim stands; its window-width parenthetical understates it — this strengthens the case for the repair | `bootstrap.rs:1567, 1581, 1639, 1866`; `main.rs:620, 662-669` |
| P7 | The hole predates #1998 (landed with #909/#701 code) | **Holds.** The fresh-read seed is #909's actor shape; the publish pass is #701's | `config_watcher.rs:1-23` (module doc), :90-89 area |
| P8 | PR #2269 is open/queued and does not edit `config_watcher.rs` | **Holds.** `gh pr diff 2269 --name-only`: bootstrap.rs, main.rs, repl.rs, test_support.rs, ui.rs, tests/core/repl.rs, CHANGELOG, the origin plan — no `config_watcher.rs`. All 10 checks green at planning time. #2269 REPLACES `spawn_config_watcher` with `spawn_session_config_actors` (§2.4) | `gh pr diff 2269`; `gh pr checks 2269` |

**Path-coherence note (measured, not a defect):** the boot's merge
inputs read `config.source_path` (the decode's probe path —
`config.rs:1591`, resolution via `AppConfig::load` → `config_path` at
`config.rs:1528-1538`), while the watcher watches `write_path` (`bootstrap.rs:2015`).
The two coincide whenever a config resolves anywhere (`config.rs:1546-1571`);
they diverge only in the no-config-anywhere first-run corner
(source: the CWD default; watch target: the XDG first-run target).
The repair hands the boot's map across regardless — in the divergent
corner a later-created watched file's roam keys ARE foreign edits
relative to what the boot served, so publishing them is the accepted
semantics, not a spurious publish.

## 2. Decision — the repair, with recorded reasons

### 2.1 The candidates weighed (as the dispatch brief names them)

- **(a) The boot hands the watcher the config it decoded** — the seed
  becomes the boot's own `roaming_merge_inputs` capture, handed in as
  a value.
- **(b) Construct so that no await can sit between the boot's decode
  and the seed** — infeasible without restructuring the boot: awaits
  necessarily sit between the decode section and the spawn call (the
  engine, notifier, escalation, connector, IPC, web mounts all await —
  `bootstrap.rs:1581-1866`, `main.rs:662-669`). The closest cheap
  variant, capturing the seed synchronously inside `spawn` (or in
  `spawn_config_watcher` from `app.config.source_path`), only *narrows*
  the window to [spawn call, first poll]: an edit landing during the
  boot tail is still inside the seed. Not correct.
- **(c) Accept and document the window** — leaves a multi-hundred-ms
  publish hole on exactly the low-power kiosk boots the project
  targets (P6), and leaves `run`'s head doc (P2) permanently
  over-promising. Rejected.

**Decision: (a), via a boot-stashed field on `App`.** It is the
smallest CORRECT change: the seed is captured at the boot's own read
point (`bootstrap.rs:1567` — the exact inputs the boot merge already
consumes), so no await can interleave between the capture and the
boot's view, and the window is closed by construction. It changes no
call-site signature of `bootstrap::spawn_config_watcher` (the glue
reads the field from `&App`, which every session boot already holds),
and every future boot — including #2269's bare-desktop and REPL
entries — inherits the fix through the glue with zero extra wiring.

### 2.2 The exact allowed diff (the whole file set; nothing else)

Two production files, both in `taskboard-app`:

1. **`crates/taskboard-app/src/bootstrap.rs`**
   - At the settings-seed block (:1567): hoist the read —
     `let boot_inputs = crate::ui::roaming_merge_inputs(config.source_path.as_deref());`
     and match on `&boot_inputs` (borrowing; `merge_roaming_settings`
     already takes `&inputs.explicit`). The `settings_seed` value is
     unchanged.
   - `pub struct App` (:605): one new private field
     `config_watcher_seed: Option<std::collections::BTreeMap<String, taskboard_domain::RoamingSettingValue>>`
     with a doc comment stating the #2267 contract: the boot's own
     merge-inputs capture (`None` on read failure), taken at the
     settings-seed block so no await sits between the boot's read and
     the seed; `spawn_config_watcher` hands it to the actor.
   - `App::shutdown`'s exhaustive destructure (:843-876): add
     `config_watcher_seed: _,` (inert map, dies with the process).
   - The `Ok(App { … })` literal (:1866): `config_watcher_seed: boot_inputs.map(|inputs| inputs.explicit),`
     (preserving the `None`-on-read-failure vs `Some(empty)` distinction —
     `reload_once`'s `None` posture at :131-133 and :190-192 depends on it).
   - `spawn_config_watcher` (:2011-2017): pass
     `app.config_watcher_seed.clone()` as the new trailing argument to
     `config_watcher::spawn`; doc comment gains the seed hand-off sentence.
2. **`crates/taskboard-app/src/config_watcher.rs`**
   - `run` (:220): new trailing parameter
     `seed: Option<std::collections::BTreeMap<String, taskboard_domain::RoamingSettingValue>>`;
     the body's seed line becomes `let mut last_explicit = seed;`,
     replacing the fresh read (:231-232). The head doc (:228-230) is
     rewritten to state the truth: the seed IS the boot decode's map,
     handed in by the spawn glue; a foreign edit that lands after the
     boot's capture publishes on the first reload pass.
   - `spawn` (:284): the same trailing parameter, forwarded to `run`;
     its doc (:271-283) gains the seed contract sentence.
   - `us1_s2_rename_storm_coalesces_into_one_reload` (:454-461): the
     `run(...)` call gains the seed argument — the pre-storm capture
     `crate::ui::roaming_merge_inputs(Some(&watched)).map(|i| i.explicit)`
     (behaviour-identical: the test never edits the file mid-storm, so
     the capture equals what the fresh read returned). No assertion is
     touched.
   - The NEW test of §3 (in the same `mod tests`).

**Non-goals (do not touch):** `reload_once`'s body; the manual
`ConfigCmd::Reload` lane (`commands/config.rs:1432-1448`) — its
per-call fresh seed is within the accepted postures (a live session's
foreign edits are already published by the watcher before any manual
invocation; with the watcher disabled the session's publishes are
degraded typed by design, `WatcherDisabled`); `settings_merge.rs` (its
per-wake fresh reads have no seed memory, no window); the one-shot
verb boots (no watcher, unchanged); `scripts/mutation-accepted.txt`.

### 2.3 Semantics recorded for review

- **`None` seed preserved:** a boot whose merge-inputs read failed
  hands `None`; the first reload pass publishes nothing and advances
  the memory (`reload_once` :131-133, :190-192) — the existing typed
  posture, now anchored at the boot instead of the actor.
- **No spurious publishes:** the boot's map equals the file the boot
  served; an unchanged file diffs to nothing. The self-write guard's
  home check (:137-139) is seed-independent, so the stale seed cannot
  double-publish a self-write; and the memory advances on the first
  good pass (:190-192), confining any seed-delta fire to the first
  pass — precisely the window's repair.
- **Type-driven policy (coding_guidelines §2.1):** no new trust
  boundary, no mint needed — the map's values are already minted
  `RoamingSettingValue`s and the shape is `reload_once`'s existing
  internal parameter type; A2-A4 triggers absent.

### 2.4 The #2269 interaction (prescribed rebase adaptation)

#2269 replaces `spawn_config_watcher` (:1998-2017) with
`spawn_session_config_actors(app, resolved_config_path) -> SessionConfigActors`
which calls `config_watcher::spawn(&app.system, &app.engine, resolved_config_path.clone())`.
Post-rebase, stage 3 carries the seed hand-off as exactly ONE line in
that helper: `config_watcher::spawn(&app.system, &app.engine,
resolved_config_path.clone(), app.config_watcher_seed.clone())`.
Everything else of this chunk is untouched by #2269's diff
(`config_watcher.rs` is not in its file set — P8; the settings-seed
block, `App` struct, literal and destructure hunks are disjoint
regions of `bootstrap.rs`). Land order either way works; if #2269
lands first, the rebase performs §2.4's adaptation; if this chunk
lands first, #2269's helper needs the same one line when it lands
(its author/dispatcher owns that — note it on #2269 or the PR).

## 3. Proof protocol (TDD)

### 3.1 The RED test — binding name

`foreign_edit_landing_between_boot_decode_and_first_poll_still_publishes`
(grep-verified unique across `crates/`; lives in `config_watcher.rs`'s
`mod tests`). **Deliberately no `us7_s1_` journey token**: US-7/S1 is
already bound by the gate (FOUND at `ui.rs:2210`), and an extra
`us7_s1_*` name risks flipping the row AMBIGUOUS under
`scripts/ux-coverage.sh`'s k-candidate rule — the recorded precedent
is the origin plan's T2 naming decision (§4 T2, "deliberately NO
journey token in the name").

Lowest layer that proves the change: the actor level (`run` itself)
in the `taskboard-app` unit tier — the window is a property of the
actor's seed origin, and the layer below (`reload_once`) already
diffs correctly against whatever memory it is handed (`us7_s1_foreign_config_edit_publishes_on_the_reload_pass`,
:774-813). A journey at the session layer would duplicate the same
assertion through boot routing only.

**RED shape (on the pre-change tree, quoted into the commit body):**
the test calls `run` with TODAY's signature (no seed parameter) —
that absence is the bug's mechanism: the caller cannot hand the boot
map because the seam does not exist. Deterministic window staging,
never a sleep, never wall-clock timing:

1. `let fixture = crate::test_support::standalone_boot_fixture("seed-window").await;`
   — the boot decodes the roam-less file on the live clock (§6.1's
   #1134 boot exception; the storm test's ordering precedent at :446).
2. Capture the boot's view BEFORE the edit (the production capture's
   shape, `bootstrap.rs:1567`):
   `let boot_seed = crate::ui::roaming_merge_inputs(Some(&fixture.config_path)).map(|i| i.explicit);`
   (this line exists only in the GREEN form — in the RED form there is
   no parameter to pass; the capture documents the intent).
3. `tokio::time::pause()`; subscribe `app.system`; build the unbounded
   event channel; `tokio::spawn(run(path.clone(), event_rx, app.engine.clone(),
   app.system.clone(), app.system.subscribe(), std::sync::Arc::new(
   taskboard_domain::test_support::FrozenClock::from_secs(6_000))))`.
   On the current-thread runtime the actor body has NOT polled (P5).
4. `std::fs::write(&fixture.config_path, "[ui]\ndue_soon_days = 7\n")`
   — the foreign edit lands INSIDE the window: after the boot capture,
   before the actor's first poll. No await sits between spawn and
   write (`std::fs`, not `tokio::fs`).
5. Send one matching synthetic event (`raw_event(Modify(Data(Any)), &path)`
   — the storm test's helper, :371-375).
6. `tokio::time::advance(QUIET_WINDOW + Duration::from_millis(1)).await`
   — strictly past the deadline (§6's #1046 rule; the storm test :514).
7. Early-break yield-spin (the storm test's :515-531 precedent for the
   `tokio::fs`/spawn_blocking leg — `yield_now` only, never a sleep):
   spin until the first `SystemEvent::ConfigReload` arrives or the
   spin budget (2_000) expires, then assert it arrived. The broadcast
   is sent after the engine writes land (`run` :263-267), so receipt
   implies terminal state (deterministic-by-construction law).
   Keep the loop structurally different from the storm test's
   accumulate-all shape and at most ~11 lines — see §7.
8. Assert, typed/structural, no text: the published home row EXISTS —
   `state.roaming.0.get("due_soon_days")` with value
   `RoamingSettingValue::DueSoonDays(DueSoonDays::new(7).unwrap())`
   (this is the load-bearing assert; RED today because the row is
   absent) — and, as the context that makes it non-vacuous, the merged
   snapshot applied: `state.settings.due_soon_days.get() == 7`.
   NO stamp assert: stamp exactness is `us7_s1_…`'s pin at
   `reload_once` (one behaviour, one test, lowest layer; `run` merely
   forwards `clock.as_ref()`).
9. Shutdown ordering: send `SystemEvent::Shutdown`, bounded join under
   timeout, `app.shutdown().await` (the storm test's :546-553 shape).
10. Gate on `clean_ambient()` (:364-366) — the reload legs compose the
    process env and this lib crate forbids env mutation; the test
    reads env through `roaming_merge_inputs`' `env_locked`.

**Expected RED output (stage 2 quotes verbatim):** the home-row assert
fails — the row is absent — while the applied-settings assert passes
(P4: the applied leg converges). Any other RED shape (timeout, no
broadcast at all) means the staging is wrong, not the bug.

**GREEN:** the same test, now passing `boot_seed` as `run`'s new
trailing argument (the RED form's only difference). The publish fires:
the first pass diffs the edited file against the boot's pre-edit map.

### 3.2 Bite-proof

Reverting exactly ONE hunk re-reddens the test: `run`'s seed
consumption — `let mut last_explicit = seed;` back to the fresh read
`crate::ui::roaming_merge_inputs(Some(&watched)).map(|inputs| inputs.explicit)`
(today's `config_watcher.rs:231-232`). With that revert the actor
seeds from the post-edit file again and
`foreign_edit_landing_between_boot_decode_and_first_poll_still_publishes`
fails on the home-row assert. The plumbing hunks (App field, glue
line, `spawn` parameter) are the delivery of that consumption; no
other test changes colour under the fix or the revert (the storm test
is edit-free; `us1_s5`/`us7_s1`/glue tests keep their hand-captured
memories and assertions byte-identical).

### 3.3 Tests that must NOT be weakened

`us1_s1_watcher_filter_skips_foreign_events`,
`us1_s2_rename_storm_coalesces_into_one_reload` (call-site update
only — every assertion byte-identical),
`us1_s3_reload_proves_the_file_layer_before_apply`,
`us1_s4_partial_write_keeps_last_good_and_retries`,
`us1_s4_self_write_snapshot_equality_is_a_noop`,
`us1_s5_reloaded_snapshot_reaches_the_published_settings`,
`us7_s1_foreign_config_edit_publishes_on_the_reload_pass`,
`us1_s1_watcher_spawns_with_engine_handle_and_shutdown_ordering`,
`a_setup_failure_degrades_typed_with_one_watcher_disabled_broadcast`,
plus the #1998 journeys when the rebase brings them
(`desktop_session_boot_folds_a_foreign_config_edit_and_publishes_live`,
`a_foreign_config_edit_folds_and_publishes_live_during_a_repl_session`).

## 4. Gates

- Stage 2: pre-commit hooks (fmt + clippy through the memory gate,
  automatic) + the fast workspace suite —
  `scripts/run-quality-gates.sh cargo nextest run --workspace`
  (backgrounded per the long-command discipline; flock deferral per
  #879). Every cargo call routes through
  `scripts/memory-gate.sh`; docs-only-quality expectation does not
  apply — this chunk compiles.
- **Lowest layer that proves the change:** the actor-level test of
  §3.1 (unit tier, `config_watcher.rs`). The bootstrap glue tests pin
  spawn/shutdown routing, not the seed; the session journeys pin the
  live fold, not the window.
- CI's Code Coverage job is the coverage oracle — nobody runs the
  trio locally (operator ruling 2026-12-04).
- No mutants in stages 2 or 3 (operator ruling 2026-12-16); §8 is the
  hand-off note.

## 5. Golden ledger (measured) & merge class

- **Zero golden bytes move.** The chunk touches only
  `crates/taskboard-app` (bootstrap + the watcher actor): no Slint
  element is added, removed or renamed, no a11y markup changes, no
  committed artifact embeds clock-derived text from this path.
  Expectation for review: `git diff origin/main...HEAD --
  crates/taskboard-ui-slint/tests/goldens` is EMPTY; any diff there is
  a finding, not a re-baseline.
- **Merge class: on green.** No golden change (no render review hold),
  no keyboard/binding change (no keyboard review hold), no a11y
  census change. The repaired publish timing has no review-hold class.

## 6. UX journey citation & coverage gate baseline

- The repaired behaviour is the accepted UX journey's US-7/S1
  config-file leg (`.artifacts/plans/2026-12-16-roaming-settings-consumption-ux-plan.md`,
  wired by the 2026-12-17 consumption dispatch plan's chunk 1). This
  chunk adds NO new verb, badge, view or setting — it restores the
  accepted publish semantics inside the boot window — so no NEW
  journey plan is required (docs/ux_planning.org's trigger: a new
  user-visible capability).
- **Measured baseline (this planner, this worktree @ `8a93bf642`):**
  `./scripts/ux-coverage.sh .artifacts/plans/2026-12-16-roaming-settings-consumption-ux-plan.md --gate --root .`
  → `checks: 44, FOUND: 44, MISSING: 0, AMBIGUOUS: 0, BOUND: 0,
  INVENTORY-MISS: 0, WAIVED: 0, UNNOMINATED: 0`, exit 0.
- Stage 3 re-runs the same command and expects the IDENTICAL line
  (the new test deliberately carries no journey token, §3.1). Any
  flip is a finding.

## 7. SonarCloud duplication gate (the plan's sharing rule)

The only copied shape at risk is the yield-spin drain (the storm test's
:515-531 block — UNCHANGED code in the SAME file, so a twin COUNTS on
the PR gate; smallest flagged block: 12 lines / ~91 tokens). Rule for
stage 2: the new test's spin is an EARLY-BREAK loop (stop at the first
ConfigReload receipt; bounded at 2_000 spins; different accumulator
shape) kept at most ~11 lines so no 12-line window matches; if the
stage-2 dupscan still counts it, extract a two-user helper
(`async fn wait_for_config_reload_receipt(...)` used by BOTH the storm
test and the new test — refactoring the storm test's counting loop
into the helper keeps every assertion byte-identical and is not a
weakening). Local stand-in before reporting and again before the PR:
`python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10; echo "exit=$?"`
— pass iff exit 0 AND no `counted:` line reporting more than 0 new lines.

## 8. Mutation hand-off note (a note only — nobody runs mutants)

For a future dedicated mutation-testing chunk (operator ruling
2026-12-16; runs only via `scripts/mutants-gate.sh`; scoped runs pair
`--file <path>` with an unanchored `--re`, docs/testing_strategy.org
§13): the seed hand-off's killable surface is (i) `run`'s seed
consumption (`config_watcher.rs`, `--re 'last_explicit = seed'`) —
a `seed → None` mutant leaves the first pass silent and is killed by
§3.1's home-row assert; (ii) the App literal's
`config_watcher_seed: boot_inputs.map(...)` (`bootstrap.rs`) — a
`→ None` mutant breaks only the production hand-off, which no test
journeys end-to-end (the routing is pinned structurally, §3.1's
lowest-layer rationale), so it is an expected survivor unless a future
chunk adds routing coverage; `cargo mutants --list` (a listing, not a
run) is allowed for coordinates.

## 9. Stage 2 prompt (paste-ready)

```text
You are the stage-2 IMPLEMENTATION agent for chunk #2267 ("config watcher seed window", branch fix/config-watcher-seed-window-2026-12-23) of the taskboard repo (D4id4los/taskboard).

BINDING DISCIPLINE (restated verbatim — the full law is docs/agent_dispatch.org §2 and /var/tmp/tbdisp-verify/AGENT-RULES.md): a subagent is killed after ~600s without observable activity, so any command expected over ~5 minutes runs backgrounded with short interleaved polls and useful work between polls, and you commit all landed work BEFORE any wait. The coverage trio never runs in a subagent — CI's Code Coverage job is the oracle. Your gate is the pre-commit hooks (automatic, never --no-verify) plus scripts/run-quality-gates.sh cargo nextest run --workspace (flock-safe; background + poll). EVERY cargo invocation routes through scripts/memory-gate.sh (it execs the command); scripts/run-quality-gates.sh only in its argument form; the full workspace suite only as scripts/run-quality-gates.sh cargo nextest run --workspace. When the gate lock is contended and no other useful work remains: never block — commit, report "gate deferred: lock held by <holder>", end the stage. You never run cargo mutants (operator ruling 2026-12-16). Stop only background commands YOU started, by the task id or PID your own tool call returned — never kill by a command pattern (the dispatcher's tbdisp-* landing chains run on this box).

THE CWD TRAP: your shell resets its working directory on EVERY command — every command starts with `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-config-watcher-seed-window-2026-12-23 && `. Never read or measure code in /home/viktoria/src/taskboard. Check `git rev-parse --abbrev-ref HEAD` and `git status --short` before you touch anything.

1. Read /var/tmp/tbdisp-verify/AGENT-RULES.md, then .artifacts/templates/stage-digests/implementer.md (first read), then AGENTS.md, docs/testing_strategy.org §5/§6/§9, the plan .artifacts/plans/2026-12-23-config-watcher-seed-window-dispatch-plan.md (ALL of it — §2 is the exact allowed diff, §3 is the proof protocol), and the issue's measured premises §1.
2. TDD, in this order:
   a. RED: write the test foreign_edit_landing_between_boot_decode_and_first_poll_still_publishes in crates/taskboard-app/src/config_watcher.rs's mod tests per plan §3.1 (steps 1-10), calling run with TODAY'S signature (no seed argument). Run it targeted: scripts/memory-gate.sh cargo nextest run -p taskboard-app foreign_edit_landing_between_boot_decode (nextest 0.9.148: no --no-fail-fast with --no-run). Quote the failing output verbatim — expected: the home-row assert fails while the applied-settings assert passes (plan §3.1 RED shape). If anything else fails, the staging is wrong — fix the staging, not the assertion.
   b. GREEN: apply the plan §2.2 diff exactly (bootstrap.rs: hoist boot_inputs at the settings-seed block, the App field, the shutdown destructure line, the App literal, the glue line; config_watcher.rs: run's seed parameter + `let mut last_explicit = seed;` + doc rewrite, spawn's parameter + doc, the storm test's call-site argument). Update the RED test to pass boot_seed (the GREEN form, §3.1 step 2's capture). Re-run the targeted test: green.
   c. No sleep, no wall-clock, no text assertions, no exact-stamp assert; clean_ambient() gate; pause AFTER the boot; advance QUIET_WINDOW + 1ms; early-break yield-spin kept at most ~11 lines and structurally different from the storm test's accumulate loop (plan §7); keep every §3.3 test's assertions byte-identical.
3. Run the duplication stand-in: python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10; echo "exit=$?" — pass iff exit 0 AND no counted: line reporting more than 0 new lines. If the spin block counts, apply plan §7's two-user-helper rule (the storm test's assertions stay byte-identical) and re-run.
4. Run scripts/run-quality-gates.sh cargo nextest run --workspace (backgrounded; commit first). If #2269 already landed on origin/main, rebase onto fetched origin/main and apply plan §2.4's one-line adaptation in spawn_session_config_actors BEFORE the suite run; re-run the pre-commit-equivalent pair at the rewritten tip (docs/agent_dispatch.org §2 sequencer-replay rule): scripts/memory-gate.sh --preflight cargo fmt --all -- --check and scripts/memory-gate.sh cargo clippy --workspace --all-targets -- -D warnings.
5. Commit ONE standalone commit (rebase-merge hygiene): fix(app): the config watcher seeds from the boot decode's map (#2267), body carrying the RED output quote, the GREEN result, the bite-proof (plan §3.2), and the diff summary. Never --no-verify. Before committing: grep MemAvailable /proc/meminfo must be >= 16000000 kB — poll with a background until-loop, no foreground sleep.
6. No push, no PR — shipping is stage 3's job. Do not touch scripts/mutation-accepted.txt.
7. Backlog duty (standing authorization): any out-of-scope finding becomes a backlog: issue the moment you find it — search first (gh issue list --repo D4id4los/taskboard --search "<keywords>" --state all --limit 20), full label set at filing, existing labels only; report the numbers.

Report: the RED quote, the GREEN result, per-gate results, the dupscan lines, any deviation from the plan and why, issues filed or commented.
```

## 10. Stage 3 prompt (paste-ready)

```text
You are the stage-3 REVIEW agent for chunk #2267 ("config watcher seed window", branch fix/config-watcher-seed-window-2026-12-23) of the taskboard repo (D4id4los/taskboard).

BINDING DISCIPLINE (restated verbatim — the full law is docs/agent_dispatch.org §2 and /var/tmp/tbdisp-verify/AGENT-RULES.md): your scope ENDS at PR-open — you rebase, review, fix, push, open the PR, and report; you do NOT watch CI (the dispatcher owns gh pr checks --watch, mergeStateStatus CLEAN verification, teardown, and at-merge issue closures). Any command expected over ~5 minutes runs backgrounded with interleaved polls; commit all landed work BEFORE any wait. The coverage trio never runs locally. EVERY cargo invocation routes through scripts/memory-gate.sh; the workspace suite only as scripts/run-quality-gates.sh cargo nextest run --workspace. You never run cargo mutants. Stop only background commands YOU started, by task id or PID — never kill by a command pattern. Your LAST message before you stop is the report.

THE CWD TRAP: your shell resets its working directory on EVERY command — every command starts with `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-config-watcher-seed-window-2026-12-23 && `. Never read or measure code in /home/viktoria/src/taskboard. Check `git rev-parse --abbrev-ref HEAD` and `git status --short` before you touch anything.

1. Read /var/tmp/tbdisp-verify/AGENT-RULES.md, .artifacts/templates/stage-digests/reviewer.md (first read), AGENTS.md, the plan .artifacts/plans/2026-12-23-config-watcher-seed-window-dispatch-plan.md, and the issue #2267 via gh api repos/D4id4los/taskboard/issues/2267.
2. Rebase FIRST: git fetch origin --prune; rebase the branch onto origin/main (the rebase dance, AGENTS §8 — drop already-merged duplicates, resolve only real conflicts). IF PR #2269 landed: apply the plan §2.4 one-line adaptation (spawn_session_config_actors passes app.config_watcher_seed.clone() to config_watcher::spawn; spawn_config_watcher no longer exists — drop the glue hunk if the rebase left it), re-run the pre-commit-equivalent pair at the rewritten tip (scripts/memory-gate.sh --preflight cargo fmt --all -- --check; scripts/memory-gate.sh cargo clippy --workspace --all-targets -- -D warnings), and push --force-with-lease only after the branch is reviewed below.
3. Review the full post-rebase diff (git diff origin/main...HEAD) against plan §2.2's exact allowed diff — NOTHING else may appear in the diff. Specific traps: (a) run's seed consumption is `let mut last_explicit = seed;` — a fresh read re-born anywhere (run, spawn, the glue) is the bug's return and re-reddens the bite (plan §3.2); (b) the None-vs-Some(empty) distinction must survive the plumbing (bootstrap.rs App literal uses boot_inputs.map(|inputs| inputs.explicit), not .unwrap_or_default()); (c) every §3.3 test's assertions byte-identical — the storm test differs ONLY by its new call-site argument; (d) the new test's staging: no sleep, no wall clock, clean_ambient gate, pause AFTER the boot, advance QUIET_WINDOW + 1ms, early-break spin at most ~11 lines, no text assertions, no stamp assert; (e) the head doc of run states the boot-decode hand-off truthfully (plan §2.2); (f) the diff touches no UI crate file — the golden ledger expectation (§5) is an empty goldens diff.
4. Functional checks: run the targeted test scripts/memory-gate.sh cargo nextest run -p taskboard-app foreign_edit_landing_between_boot_decode (green); run the duplication stand-in python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10; echo "exit=$?" (pass iff exit 0 AND no counted: line reporting more than 0 new lines — quote the exact lines); re-run the UX baseline ./scripts/ux-coverage.sh .artifacts/plans/2026-12-16-roaming-settings-consumption-ux-plan.md --gate --root . and expect the IDENTICAL line the plan §6 quotes (checks: 44, FOUND: 44, MISSING: 0, AMBIGUOUS: 0, ...) — any flip is a finding. CI's environment is not the dev box's: before the PR opens, run the workspace suite once with CI's variable exported: TASKBOARD_PTY_TEST_GAP_LOG=/var/tmp/pty-gap scripts/run-quality-gates.sh cargo nextest run --workspace (backgrounded, commit first).
5. Fix every finding on the branch (amend/reword into the chunk's commit — no duplicate-subject fixups). The commit subject stays fix(app): the config watcher seeds from the boot decode's map (#2267).
6. Ship: push (--force-with-lease if history was rewritten), open the PR to main with gh. PR body: `Closes #2267` (the chunk's own issue ONLY — name related issues "related, untouched by this PR": #1998, #2269, #909, #701), the RED/GREEN evidence, the bite-proof, the golden-ledger zero-delta expectation, and the UX baseline line. Report the URL — then STOP (the dispatcher watches CI and tears the worktree down).
7. Backlog duty (standing authorization): any out-of-scope finding becomes a backlog: issue (search first, full label set, existing labels only); report the numbers.

Report: verdict, findings (functional + code-quality mandate: naming, comment discipline, idiomatic stack use, no dead code, test quality per AGENTS §5; SRP at the AGENTS §2 crate boundaries; single level of abstraction per body), what you fixed, the dupscan and ux-coverage quotes, PR URL. Never merge; never touch main.
```

## 11. Needs a ruling

The chunk changes **nothing a user can see**: no verb, badge, view, or
setting is added or altered — the accepted US-7/S1 publish semantics
are restored inside the boot window (internal-only chunk; the
dispatcher may take the recommended option under the 2026-12-23
standing authorisation).

1. **Repair approach** — options:
   - (a) *(Recommended)* The boot hands the watcher its own
     `roaming_merge_inputs` capture (App field → glue → `run`
     parameter). Closes the window by construction at the boot's own
     read point; smallest correct diff (two files, six hunks + tests).
   - (b) Capture the seed synchronously at spawn time (no App field).
     Smaller still, but NOT correct: awaits necessarily sit between the
     boot's decode section and the spawn call, so the boot tail stays
     inside the seed (§2.1).
   - (c) Accept and document the window. Leaves a multi-hundred-ms
     publish hole on kiosk-class boots (§1 P6) and the head doc
     permanently over-promising (§1 P2).
2. No question here reverses a recorded decision or changes a tool
   policy; nothing else needs a ruling.

## 12. Completion bookkeeping

- The PR closes #2267 (stage 3's body carries `Closes #2267`). No
  backlog entries are edited by this chunk; nothing is annotated.
- The planner commented on #2267 with the plan path and the verdict;
  the dispatcher owns the at-merge closure.
- Deliberately not dispatched here: the manual-reload seed question
  (measured non-goal, §2.2), the source_path/write_path first-run
  corner (measured, coherent, §1 note), #2269's own landing (queued,
  green).
