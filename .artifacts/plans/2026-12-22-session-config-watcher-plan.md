# [Dispatch plan] Session config watcher on the bare-desktop and REPL session boots (#1998)

- **Date**: 2026-12-22
- **Kind**: stage-1 chunk plan (three-stage protocol) — one chunk: the two
  remaining session-shaped boots (`run_desktop`, `run_session_with_parts`)
  gain the config live-reload watcher + roaming re-merge observer pair
  through one session-bootstrap helper, closing the #1998 asymmetry.
- **Origin**: issue #1998 (labels `p3` `architecture` `backlog`
  `effort:medium` `scope:existing`); stage-3 review of #701 chunk 1
  (`.artifacts/plans/2026-12-17-roaming-settings-consumption-dispatch-plan.md`).
- **Status**: READY — one operator question open (§12 Q1, the ruled entry
  set); the chunk implements the recommended set so the answer is a
  one-line flip. Merges on green (§11).
- **All `file:line` citations verified on this tree**
  (`fix/session-config-watcher-2026-12-22` @ `6728cb784` = origin/main) by
  this planner. The ux-coverage gate line in §8 was run to produce its
  quoted steady state.

## 1. Premise check

The issue's claim is **accurate on HEAD — not stale**. The spawn state of
the config watcher (`bootstrap::spawn_config_watcher` →
`config_watcher::spawn`) and the roaming re-merge observer
(`settings_merge::spawn`), per session entry:

| Session entry | Enters via | Config watcher | Re-merge observer |
|---|---|---|---|
| Daemon lifecycle | `serve` → `boot_and_serve` (`crates/taskboard-app/src/main.rs:620`, :638) | YES — `main.rs:669` | YES — `main.rs:675-679` |
| Kiosk appliance | `run_kiosk` → `boot_and_serve` (`main.rs:946`, :952) | YES — the same `boot_and_serve` pair (the issue's "daemon + kiosk do": verified) | YES — same |
| Bare desktop GUI | `run_desktop` (`crates/taskboard-app/src/ui.rs:1291`) | **NO** — no `spawn_config_watcher` call anywhere in `ui.rs` | YES — `ui.rs:1315-1316` (the chunk-1 stage-3 fix) |
| REPL session | `run_session_with_parts` (`crates/taskboard-app/src/repl.rs:1195`) | **NO** — no watcher call anywhere in `repl.rs` | YES — `repl.rs:1233-1237` (the chunk-1 stage-3 fix) |
| One-shot verbs | per-verb boot inside `commands::dispatch` (`main.rs:229-236`; the ctx build + `dispatch(command, ctx)`) | NO | NO |

Consequences as filed: on the bare desktop and REPL boots a foreign
config-file edit is not folded live at all (no `ConfigReload` apply), the
#701 foreign-edit publish leg (US-7/S1's config-file entry point) cannot
fire, and the mid-session fleet-ingest re-merge apply works only because
chunk 1's stage-3 fix already spawned the observer on those two entries.
The one-shot verb boots have neither actor and must keep it that way.

**Premise correction (documentation pointers only, not behaviour):** the
accepted UX journey plan governing this capability is
`.artifacts/plans/2026-12-16-roaming-settings-consumption-ux-plan.md`
(named normative by the origin dispatch plan §2). The dispatch message's
pointer to `.artifacts/plans/2026-11-14-settings-connections-ux-plan.md`
names a plan whose US-2/US-7 are *different stories* (connection removal /
knob editing, lines 128/250 of that file) — the foreign-edit and
live-apply rulings read in §8 below live in the 2026-12-16 plan.

## 2. Measured reality (file:line)

**The spawn pair.**

- `crates/taskboard-app/src/bootstrap.rs:2011` —
  `pub fn spawn_config_watcher(app: &App, config_path: Option<PathBuf>) ->
  Option<JoinHandle<()>>`: resolves through `AppConfig::write_path`
  (bootstrap.rs:2015) and calls `config_watcher::spawn`. Production
  callers: exactly one (`main.rs:669`). Test callers: its own two seam
  tests (bootstrap.rs:3543, :3570).
- `crates/taskboard-app/src/config_watcher.rs:284` —
  `pub(crate) fn spawn(system, engine, resolved_path) ->
  Option<JoinHandle<()>>`: builds the platform `notify` watcher on the
  config file's parent (non-recursive, config_watcher.rs:315), bridges
  events into a tokio channel, spawns the actor. Setup failure is the
  typed fallback: no task, ONE `ConfigReloadOutcome::WatcherDisabled`
  broadcast (config_watcher.rs:289-295, :307-319).
- `crates/taskboard-app/src/settings_merge.rs:131` — `pub fn spawn(system,
  engine, resolved_path) -> JoinHandle<()>`: the observer; exits on the
  graceful `SystemEvent::Shutdown` or bus close (`wait_shutdown`,
  settings_merge.rs:118-125). The watcher's spawn doc states the same
  shutdown contract (bootstrap.rs:1998-2009).
- The single path-resolution rule: `AppConfig::write_path`
  (`crates/taskboard-app/src/config.rs:1563`) over `config_path`
  (config.rs:1546); `write_path(Some(p))` returns `p` unchanged
  (config.rs:1549-1551) — `run_desktop`'s pre-resolved
  `config_write_path` (main.rs:263, :315) round-trips through it.

**The fold the watcher runs** (`config_watcher.rs:90`
`pub(crate) async fn reload_once(path, engine, last_explicit, clock)`):
decode + validate gates (:101-120), the effective chain (:117-121), the
**foreign-edit publish leg** — a roam-set key whose file delta changed
against `last_explicit` publishes `StateCommand::PublishRoamingSetting`
with a fresh stamp BEFORE the apply (:125-154), then the merged mint folds
the post-publish home and applies `UpdateSettings` (:159-180). Typed
outcomes only (`ConfigReloadOutcome`: `Applied` / `Unchanged` /
`SkippedTransient` / `RefusedDecode` / `RefusedValidate` /
`WatcherDisabled`). The `run` actor loop debounces over a
`QUIET_WINDOW` timer (:255-260) — `tokio::time::pause`/`advance`-friendly
(us1_s2 proves it).

**Existing tests (the models — none may be weakened).**

- `config_watcher.rs:774`
  `us7_s1_foreign_config_edit_publishes_on_the_reload_pass` — **the
  daemon-path model**: a foreign edit of the roam-set key
  (`[ui] due_soon_days = 7`) → `reload_once` → `Applied` + the published
  settings carry the merged value + the roaming home gains the row + the
  publish stamped the pass's fresh clock (`FrozenClock::from_secs(5_000)`).
  This is the fold behaviour's lowest-layer tester; the new entry tests
  must NOT duplicate its stamp-exactness assertion (AGENTS §5,
  one-behaviour-one-test-lowest-layer) — above this layer the clock is the
  actor's `SystemClock` and only the row's *value* is asserted.
- `config_watcher.rs:718` `us1_s5_reloaded_snapshot_reaches_the_published_settings`
  (the two-lane parity pin), `:381` `us1_s1_watcher_filter_skips_foreign_events`,
  `:437` `us1_s2_rename_storm_coalesces_into_one_reload` (the
  pause/advance model over the actor's timers: boot on the live clock
  FIRST, then pause — the storage-pool connect-timeout caveat is recorded
  in its comment), `:561`/`:610`/`:670` the prove/partial-write/self-write
  legs.
- `bootstrap.rs:3541`
  `us1_s1_watcher_spawns_with_engine_handle_and_shutdown_ordering` —
  spawn + `Shutdown` broadcast + `tokio::time::timeout(10s, handle)` join.
  **This test name is BOUND**: it is the W-3 evidence of the config-reload
  round's UX plan (`.artifacts/plans/2026-11-18-config-reload-batch-ux-plan.md:279`,
  `crates/taskboard-app/src/bootstrap.rs::us1_s1_watcher_spawns_with_engine_handle_and_shutdown_ordering`).
  The ux-coverage gate resolves exact fn names in the nominated file — the
  name must survive this chunk verbatim or that row goes MISSING.
- `bootstrap.rs:3566` `a_setup_failure_degrades_typed_with_one_watcher_disabled_broadcast`
  — the typed fallback pin (no task, exactly one broadcast; drained by
  `try_recv` loop, asserted by count). Unbound name (verified: no plan
  cites it).
- `ui.rs:2371` `us2_s2_changed_roaming_home_remerges_and_applies` — the
  observer's apply model: `settings_merge::spawn` on a
  `standalone_boot_fixture`, an engine-side `PublishRoamingSetting`, the
  applied snapshot polled by a bounded yield loop (0..2_000, no sleep),
  the posture asserted typed (`RoamingOnly`), the shutdown join.
- `crates/taskboard-app/src/test_support.rs:245`
  `standalone_boot_fixture(tag)` — a full `bootstrap_in` core on a
  tempdir: seeds a roam-less config file, `storage.db_path` set,
  `sync.backend = Standalone`, `config.source_path = Some(config_path)`
  (:251-258 — the source_path is load-bearing: the merge inputs read the
  toml-explicit set from the decode's provenance), spawns **no** config
  actors. The new desktop journey constructs its config the same way.
- `clean_ambient()` (config_watcher.rs:364-366, the #1113 dated-pin gate):
  lib-crate watcher tests skip when a `TASKBOARD_*` ambient is present —
  the lib crate forbids the env mutation `taskboard_env_lock` needs. The
  integration crate (`tests/`) CAN pin env (the c-lane guards,
  tests/core/config.rs:758, :778).

**The entry seams' testability.**

- REPL: fully hermetic. `tests/core/repl.rs` drives
  `run_session_with_parts` (:1228) and `run_session_with_lines`
  (`crates/taskboard-app/src/repl.rs:1160` — the store-resolving wrapper
  that delegates to `run_session_with_parts` at :1177) with an injected
  `EditorIo` over an mpsc of `LineEvent` (`Line`/`Eof`/`Interrupted`,
  repl.rs:83-90); `run_with` (tests/core/repl.rs:1206) is the
  config-path-carrying harness; `seeded_config_file` (:1252) writes a
  tempdir toml with a `%DB%` db path; `JOURNEY_DEADLINE` = 120s (:1188)
  bounds every journey. The session idles at its readline while `tx` is
  held open and shuts the core down before returning (repl.rs:1288-1291:
  `repl_loop(app, …)` consumes the app; `run_session_with_parts` returns
  the code) — so the persisted home is terminal-assertion-clean after the
  join, and concurrently readable (read-only open) while the session
  idles.
- Desktop: `run_desktop` cannot run in a test — the slint mount
  (`ui.rs:1393-1403`) needs a display, and a developer box HAS one (a
  naive `run_desktop`-in-a-test would open a real window). The house
  precedent for exactly this problem is the REPL's D5 seam
  (`repl.rs:1189-1194`: "The full seam of one session … Hermetic journeys
  inject …"), and the desktop tail is already ruled thin main-glue
  ("deliberately untested; the forwarder and config carry the tests",
  ui.rs:1405-1408). The chunk therefore extracts `run_desktop`'s pre-UI
  boot half into a testable seam (§3) — the same shape the #701 round's
  `us2_s2` test uses for the app lane.
- Daemon/kiosk: `boot_and_serve` is main-glue (`std::process::exit` on
  boot failure, main.rs:661; the IPC socket; the lifecycle watcher) — no
  entry-level test exists or is added; the pair behaviour is carried by
  the actor-layer tests above and the helper seam test below.

**Hazards measured for the new tests.**

- The `eventually` helper at `tests/core/bootstrap.rs:157-168` polls with
  `tokio::time::sleep(10ms)` — grandfathered debt from before the
  no-sleep law's enforcement; new tests must NOT copy it. The sanctioned
  wait shapes used here: an event-source `recv` under
  `tokio::time::timeout` (the `us1_s1` join precedent, bootstrap.rs:553),
  and a deadline poll whose iterations await real IO (the REPL db
  read-back), never a bare sleep.
- Duplication gate (§4's sharing rule): `us7_s1`'s staging is UNCHANGED
  code — a new test that copies its write/assert blocks creates a
  twin-of-unchanged block that COUNTS on the SonarCloud PR gate (smallest
  flagged block: 12 lines / ~91 tokens; identifiers and literals are NOT
  normalized). The new journeys share their staging through a
  `test_support` helper so every new block's only twins are other new
  lines of the same PR (invisible to the gate).

## 3. The whole allowed diff

One chunk (the seam and its two consumers are one reviewable behaviour;
splitting them would strand the helper mid-stack). **One stage-2 commit**
(`fix(app): … (#1998)`, the dispatcher's rule) whose body records the
RED/GREEN evidence; review fixes fold into it. Files, complete:

1. **`crates/taskboard-app/src/bootstrap.rs`** — replace
   `spawn_config_watcher` (:1998-2017) with the session seam:

   ```rust
   /// The pair of config actors one session-shaped boot runs (#909 the
   /// watcher, #701 the re-merge observer): one resolved write path, the
   /// same graceful `Shutdown` subscription. Called by the three session
   /// entries (`boot_and_serve`, `boot_desktop_core`,
   /// `run_session_with_parts`); the one-shot verb boots never call it.
   #[must_use]
   pub fn spawn_session_config_actors(app: &App, resolved_config_path: std::path::PathBuf)
       -> SessionConfigActors
   ```

   returning a small `pub struct SessionConfigActors { pub watcher:
   Option<JoinHandle<()>>, pub remerge: JoinHandle<()> }` that holds both
   handles (the entries bind `let _session_config_actors = …`, exactly
   like today's `let _watcher` / `let _settings_merge` bindings — dropping
   a tokio join handle detaches, so hold-or-drop is behaviourally
   identical; the handles exist for the shutdown-ordering tests). The
   helper resolves the path ONCE and calls `config_watcher::spawn` +
   `settings_merge::spawn` directly (both are crate-visible;
   `config_watcher.rs` and `settings_merge.rs` are NOT edited). The
   removed wrapper's doc contract (single path rule, shutdown ordering,
   the typed fallback) moves onto the helper verbatim in intent.
   The tests module `config_watcher_tests` (:3528-3593) re-homes onto the
   helper: `us1_s1_watcher_spawns_with_engine_handle_and_shutdown_ordering`
   KEEPS ITS NAME (the §2 binding) and extends to join both handles;
   `a_setup_failure_degrades_typed_with_one_watcher_disabled_broadcast`
   keeps its assertions (watcher handle `None`, exactly ONE
   `WatcherDisabled` broadcast) and gains the observer-half fact (the
   remerge handle still spawns — the observer does not depend on the
   watcher's platform setup). The `app_dir_missing_config` fixture helper
   stays.

2. **`crates/taskboard-app/src/main.rs`** — `boot_and_serve`
   (:666-679): the two spawn statements become one
   `let _session_config_actors = taskboard_app::bootstrap::spawn_session_config_actors(&app, AppConfig::write_path(config_path.clone()));`
   at the same position (before the IPC gate at :684 — ordering
   preserved). The IPC session's `AppConfig::config_path(config_path)`
   (:688) is untouched. Daemon + kiosk behaviour byte-equal.

3. **`crates/taskboard-app/src/ui.rs`** — (a) extract `run_desktop`'s
   head (:1295-1316: the escape hatch, `resolve_ui_settings` +
   findings, credential store, notifier sink, `bootstrap`, the config
   actors) into

   ```rust
   pub(crate) struct DesktopCore { pub app: App, pub ui_settings: UiSettings }
   pub(crate) async fn boot_desktop_core(config: AppConfig, config_write_path: std::path::PathBuf)
       -> color_eyre::Result<DesktopCore>
   ```

   — the D5 session-seam precedent (`repl.rs:1189`); the tail of
   `run_desktop` (:1318 onward: command channel, forwarders, published
   snapshot, request workspace, mount, run, retire, shutdown) consumes
   `core.app` / `core.ui_settings` and is unchanged line-for-line except
   the renames. The post-D13 comment (the env var read before anything
   slint-side) moves with the line it describes. (b) The direct
   `settings_merge::spawn` at :1315-1316 is replaced by the helper call
   inside `boot_desktop_core` (the `#701 US-2/S2` comment updates: the
   pair, not just the observer). (c) the new desktop journey test (§4
   T2) lands in the existing `mod tests`.

4. **`crates/taskboard-app/src/repl.rs`** — `run_session_with_parts`
   (:1229-1237): the direct `settings_merge::spawn` becomes the helper
   call with `AppConfig::write_path(config_path.clone())` at the same
   position (before `configured_connectors` re-read and the boot-pull
   wait). Comment updated symmetrically.

5. **`crates/taskboard-app/tests/core/repl.rs`** — the new REPL journey
   test (§4 T3) plus the minimal held-session harness variant it needs
   (spawn the session body as a task, keep the `LineEvent` tx open, join
   under `JOURNEY_DEADLINE`; the existing `run_with` shape minus the
   upfront send-all).

6. **`crates/taskboard-app/src/test_support.rs`** — the shared
   foreign-edit staging helper the new journeys call (seeded roam-less
   config + the typed getters for the published settings value and the
   home row), so no new block twins `us7_s1`'s UNCHANGED staging (§4's
   sharing rule).

7. **`CHANGELOG.md`** — one `### Fixed` bullet under `[Unreleased]` in
   the house shape (bolded lead sentence + `(#1998)`; the §11 phrasing).

NOT touched: `config_watcher.rs`, `settings_merge.rs` (their spawn
signatures are the helper's building blocks), any `.slint`/adapter file,
`docs/ux-surface-census.org` (the `settings.roaming_publish` row at
:1771 stays accurate — the chunk widens where the ruled behaviour holds,
not the capability grammar), `docs/` generally, any snapshot or golden,
`scripts/mutation-accepted.txt`. No persisted-state shape change of any
kind (the actors and their command surface already exist).

**The ruled entry set is a one-line choice.** If §12 Q1 is ruled
"desktop only", stage 2 drops the `repl.rs` call site (item 4) and the
REPL journey (item 5) from the diff — everything else is identical. The
plan below is written for the recommended set (both entries).

## 4. Proof protocol (RED before / GREEN after; bite-proofs)

TDD, AGENTS §5: the RED outputs are captured verbatim and pasted into the
commit body; no commit lands red. Because stage 2 lands ONE commit, the
RED runs happen mid-staging on a worktree state where the new symbols
exist (compile-clean) but the entries still lack the watcher — the plan's
staging order below makes that state exact; the commit itself is green.

**Staging order.**

1. Stage items 1 + 3(a) (the helper + `boot_desktop_core` extraction) and
   stage items 3(c) + 5 + 6 (the three new/extended tests). The two
   entries still call `settings_merge::spawn` directly — exactly today's
   behaviour, compile-clean tree.
2. RED: run T1/T2/T3's commands (§5 spellings). Expected: T1 passes (the
   helper exists); T2 and T3 FAIL — the fold never lands because no
   watcher spawns at the entries (T2: the `ConfigReload` recv times out;
   T3: the db poll deadline expires). Capture both failures verbatim.
3. Stage items 2 + 3(b) + 4 + 7 (the entry repoints + CHANGELOG). GREEN:
   re-run the same commands — all pass. Commit once.

**T1 — the helper seam (lands green; extends, never weakens).**

- `us1_s1_watcher_spawns_with_engine_handle_and_shutdown_ordering`
  (bootstrap.rs, name kept for the §2 binding): drives the helper on a
  `standalone_boot_fixture`; asserts the watcher handle is `Some`; sends
  `SystemEvent::Shutdown`; joins BOTH handles under the existing
  10s-timeout shape; `app.shutdown()`. The assertion set is a strict
  superset of today's (the observer join is added).
- `a_setup_failure_degrades_typed_with_one_watcher_disabled_broadcast`:
  same fixture + `app_dir_missing_config`; asserts the watcher handle is
  `None`, the remerge handle spawned, and the drained broadcast count is
  exactly 1 (typed `ConfigReloadOutcome::WatcherDisabled` match, count
  asserted — today's shape).

**T2 — the bare-desktop journey (RED→GREEN).**
`desktop_session_boot_folds_a_foreign_config_edit_and_publishes_live`
(ui.rs `mod tests`, `#[tokio::test]`; deliberately NO journey token in
the name — an extra `us7_s1_*` fn in ui.rs could flip the 2026-12-16
plan's US-7/S1 row AMBIGUOUS under the gate's k-candidate rule, and the
step is already bound to the existing test).

- Fixture: a tempdir config file seeded roam-less
  (`[reminders]\ntick_secs = 30`) + `AppConfig::default()` with
  `storage.db_path`, `sync.backend = Standalone`, `source_path =
  Some(path)` — the `standalone_boot_fixture` construction
  (test_support.rs:251-258) built by hand because the entry under test is
  `boot_desktop_core`, not the fixture's `bootstrap_in` path. Subscribe
  `app.system` BEFORE the edit.
- Act: `std::fs::write(&path, "[ui]\ndue_soon_days = 7\n")` (the foreign
  edit — the real inotify bridge + quiet window run for real).
- Await: `tokio::time::timeout(30s, recv ConfigReload)` → assert
  `ConfigReloadOutcome::Applied` (typed, `matches!`/equality — never
  text). This is the us1_s1 real-time-budget precedent applied to an
  event the code under test produces (deadline-bounded wait for an
  OS-timed delivery; a miss fails the test honestly).
- Assert (typed, structural): `published.settings.due_soon_days.get() ==
  7`; the home row `published.roaming.0["due_soon_days"].value` equals
  `RoamingSettingValue::DueSoonDays(DueSoonDays::new(7))`. NO exact-stamp
  assertion (the entry journey runs the actor's `SystemClock`; stamp
  exactness stays pinned at `us7_s1` with `FrozenClock` — the lowest
  layer's job).
- End: `app.system.send(Shutdown)`; join both handles under timeout;
  `app.shutdown()`.
- Clock/env discipline: this is a lib-crate test — the `clean_ambient()`
  dated-pin gate (config_watcher.rs:364) is copied by reference (the
  same fn, called from ui.rs's mod — hoist it into `test_support` if
  visibility demands, still gate-skip semantics); no sleeps, no wall
  clock. RED shape on the staging tree: the 30s recv times out.

**T3 — the REPL journey (RED→GREEN).**
`a_foreign_config_edit_folds_and_publishes_live_during_a_repl_session`
(tests/core/repl.rs, `#[tokio::test]`).

- Fixture: `seeded_config_file(dir, db, minimal_toml(""))` — the existing
  helper (:1252, :1262) — path passed as `Some(config_path)` into the
  held-session variant of `run_with` (tx held open, no events sent: the
  session boots, spawns the pair, and idles at its readline; no
  connectors configured → the boot-pull wait is skipped, repl.rs:1262-1267).
- Env discipline: this is an integration test — pin the ambient with the
  config.rs guard pattern (tests/core/config.rs:758/:778 clear the
  `TASKBOARD_*` family and restore on drop) so the fold's effective chain
  is deterministic and the test ALWAYS runs (stronger than a gate-skip;
  available only here, not in the lib crate).
- Act: the foreign edit (`std::fs::write` the roam key into the seeded
  file).
- Await: deadline poll of the persisted home —
  `taskboard_storage_sqlite::open(db_path, ConnectorId::from_kebab(DEFAULT_CONNECTOR_NAME))`
  then `repo.load()` (the us7_s2 read-back shape, ui.rs:2294-2306),
  treating open/query errors as "not yet", the whole poll under
  `tokio::time::timeout(30s, …)`; each iteration awaits real IO (no
  sleep). Assert the row value typed
  (`RoamingSettingValue::DueSoonDays(…7)`). The publish leg persisted the
  row mid-session (store-and-forward commits regardless of connectivity —
  the fixture runs no transport).
- End: `LineEvent::Eof` + drop tx → join the session under
  `JOURNEY_DEADLINE` → assert the exit code and re-load the store once
  more (the terminal-state read; the row is already proven mid-session).
- RED shape on the staging tree: the poll deadline expires.

**Bite-proofs.**

- *One-shot verb boots stay watcher-free*: pinned structurally, and said
  so honestly — the helper's callers after the diff are exactly the three
  session entries (`boot_and_serve`, `boot_desktop_core`,
  `run_session_with_parts`); `commands::dispatch`'s per-verb boot
  (main.rs:229-236) never enters one. A runtime negative test cannot
  distinguish "never spawned" from "spawned and silent" inside a
  one-shot's process lifetime, and engineering one (forcing
  `WatcherDisabled` through a contrived path) would be a fake — the
  stage-3 check is the diff's call-site set plus the helper doc's
  contract sentence. Cited existing evidence: the c-lane one-shot verb
  tests (tests/core/config.rs) run that surface today with no watcher and
  no `ConfigReload` leg anywhere in it.
- *No double spawn*: the diff REPLACES each entry's direct
  `settings_merge::spawn` (ui.rs:1315, repl.rs:1233) with the helper — a
  stage-3 reading check that no entry ends up with both the direct call
  and the helper.
- *Kiosk untouched*: `run_kiosk` enters `boot_and_serve` (main.rs:952);
  the helper call sits inside `boot_and_serve` — the appliance inherits
  the pair exactly as today.

**Sharing rule (the duplication gate).** T2/T3 stage the foreign edit and
read the results through the ONE `test_support` staging helper (item 6) —
never a copied `us7_s1` block (its lines are unchanged code; a twin COUNTS
on the SonarCloud PR gate). New blocks whose only twins are other new
lines of the same PR are invisible to the gate; keep it that way by
routing every shared shape through the helper. Local stand-in before
reporting (pass iff exit 0 AND no line containing `counted:`):

```
python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10; echo "exit=$?"
```

## 5. Local gate

Every cargo call through the gate; the workspace suite is CI's to demand
but stage 2 runs it once via the wrapper (backgrounded per the
long-command discipline; on flock contention with no other useful work:
commit all landed work, report "gate deferred: lock held by <holder>",
end the stage — the dispatcher runs it).

```
# Targeted (RED and GREEN runs; binary selectors separate, test names in ONE -E):
scripts/memory-gate.sh cargo nextest run -p taskboard-app --lib \
  -E 'test(us1_s1_watcher_spawns_with_engine_handle_and_shutdown_ordering) | test(a_setup_failure_degrades_typed_with_one_watcher_disabled_broadcast) | test(desktop_session_boot_folds_a_foreign_config_edit_and_publishes_live)'
scripts/memory-gate.sh cargo nextest run -p taskboard-app --test app_core \
  -E 'test(a_foreign_config_edit_folds_and_publishes_live_during_a_repl_session)'

# The full suite (backgrounded, commit landed work first):
scripts/run-quality-gates.sh cargo nextest run --workspace

# Pre-commit hooks carry fmt + clippy -D warnings + slint lint on the commit;
# never --no-verify. No coverage trio locally (CI's Code Coverage job is the
# oracle). No cargo mutants; scripts/mutation-accepted.txt is never edited.
```

The duplication-gate stand-in (§4) and the ux-coverage gate (§8) are the
two non-cargo checks stage 2 runs before reporting.

## 6. Accept-list inventory

`grep -n 'app/src' scripts/mutation-accepted.txt` → **no matches** (the
list's taskboard rows sit in `taskboard-ui-slint/src/presentation.rs`
and `view_state.rs`, `taskboard-domain/*`, and
`taskboard-storage-sqlite/src/rewind.rs:270` — none in
`taskboard-app`). **Zero pinned rows
on any file this chunk touches; nothing shifts.** Agents never edit the
accept list; the dispatcher carries any future coordinate shifts (none
expected from this diff).

## 7. Golden ledger

**Zero golden or sidecar bytes.** No `.slint` change, no
`tests/goldens/manifest.toml` entry touched, no UI surface change of any
kind; no insta snapshot gains or moves (no persisted-state, journal, or
presentation shape change — the chunk spawns existing actors at new
call sites). The PR is NOT golden-held.

## 8. UX-gate statement

This chunk IS user-visible: a running bare-desktop or REPL session
reacts to foreign config-file edits live (fold + publish + apply without
a restart) where today it needs a restart to see them.

- **Governing accepted journey plan**:
  `.artifacts/plans/2026-12-16-roaming-settings-consumption-ux-plan.md` —
  US-2 "A fleet-set value arrives mid-session and applies live"
  (Platforms: **both**, :277-293), US-7 "A local edit publishes to the
  fleet" (Platforms: **both**; entry points include "an external
  config-file edit folded by the landed live reload", :370-398), and
  ruling R-5 (:250): "the CLI/file paths are the kiosk's write surface
  and they ride the ruled publish path". The chunk cites this accepted
  plan; it does not change WHAT a user can do — it widens WHERE the
  ruled behaviour holds (which session boots). **No new journey step is
  needed and no `docs/ux_planning.org` amendment is required**: US-2/S2
  and US-7/S1's steps apply verbatim on the new boots; the census row
  (`docs/ux-surface-census.org:1771`) stays accurate.
- **Stage-2 self-check line** (expected today, and expected after the
  chunk: 44 checks, all FOUND, exit 0 — measured on this tree):
  ```
  scripts/ux-coverage.sh .artifacts/plans/2026-12-16-roaming-settings-consumption-ux-plan.md --gate --root .
  ```
  The chunk adds no row; every row must stay FOUND. The kept
  `us1_s1_watcher_spawns_with_engine_handle_and_shutdown_ordering` name
  also preserves the 2026-11-18 config-reload plan's W-3 binding.
- **Stage 3 re-runs the same gate** and treats any MISSING/AMBIGUOUS flip
  as a finding.

## Stage 2 prompt

```text
You are the stage-2 IMPLEMENTATION agent for the #1998 chunk ("session
config watcher on the bare-desktop and REPL boots", branch
fix/session-config-watcher-2026-12-22) of the taskboard repo.

THE CWD TRAP: your worktree is
/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-session-config-watcher-2026-12-22
(branch fix/session-config-watcher-2026-12-22). The shell tool resets its
working directory between commands: EVERY command must start with
`cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-session-config-watcher-2026-12-22 && `
and every file path is absolute under that worktree. Never touch the main
checkout /home/viktoria/src/taskboard (its local main is STALE), another
worktree, or main itself.

Read first: AGENTS.md (§2 crate boundaries, §5 testing directives, §10
gates), docs/agent_dispatch.org, the stage-1 plan at
.artifacts/plans/2026-12-22-session-config-watcher-plan.md (binding:
§3 the whole allowed diff, §4 the proof protocol and staging order, §5
the gate spellings, §8 the UX-gate line), and the model tests it cites
(config_watcher.rs us7_s1/us1_s1, bootstrap.rs watcher seam tests,
ui.rs us2_s2).

Implement exactly per the plan §3 (7 files) and §4's staging order:
1. Stage the helper seam (bootstrap.rs spawn_session_config_actors +
   SessionConfigActors replacing spawn_config_watcher; the kept
   us1_s1_watcher_spawns_with_engine_handle_and_shutdown_ordering name is
   BOUND by the 2026-11-18 UX plan — never rename it — plus the fallback
   test's adjusted assertions) and the boot_desktop_core extraction in
   ui.rs, WITH the two entries still on their direct settings_merge::spawn.
2. Write the three new/extended tests (§4 T1/T2/T3 — exact names, exact
   staging; T2 carries the clean_ambient dated-pin gate, T3 pins the
   TASKBOARD_* ambient via the tests/core/config.rs guard pattern; no
   sleeps anywhere — waits are recv/poll under tokio::time::timeout; no
   text assertions; no exact-stamp assertion above the reload_once layer).
3. RED: run the §5 targeted commands, capture T2/T3's failures verbatim.
4. Stage the entry repoints (main.rs boot_and_serve, ui.rs
   boot_desktop_core's helper call, repl.rs run_session_with_parts), the
   test_support staging helper, and the CHANGELOG ### Fixed bullet.
5. GREEN: re-run the §5 targeted commands — all pass. Run
   `scripts/ux-coverage.sh .artifacts/plans/2026-12-16-roaming-settings-consumption-ux-plan.md --gate --root .`
   (expect 44/44 FOUND, exit 0) and
   `python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10`
   (pass iff exit 0 AND no line containing `counted:`).
6. Commit ONCE: `fix(app): bare-desktop and REPL session boots gain the
   config watcher (#1998)`, body records the RED and GREEN outputs
   verbatim plus the gate results. Review fixes later AMEND this commit.

Hard rules, restated: TDD; the commit is standalone and green (rebase-
merge hygiene). No tokio::time::sleep in tests (tokio::time::pause/
advance or deadline waits only); assert typed outcomes or structural
facts, never error/status/log/label text; no quality ceilings; one
behaviour one test at the lowest layer — do not duplicate us7_s1's
stamp-exactness assertion; do not weaken or move any existing test; the
us1_s1 test extends, never shrinks. SPDX headers on any new .rs file
(MIT OR Apache-2.0 for taskboard-app is WRONG — taskboard-app is an
application crate: AGPL-3.0-only per AGENTS §6) and
#![forbid(unsafe_code)] stays. Any throwaway edit state is restored
byte-exact before you finish — `git status --short` shows only the plan
file's commit, nothing else.

Long-command discipline (binding): a subagent is killed after ~600s
without observable activity, so EVERY cargo run routes through
scripts/memory-gate.sh <command> (it exports the branch-keyed
CARGO_TARGET_DIR automatically — never set CARGO_TARGET_DIR yourself,
never cargo clean), and scripts/run-quality-gates.sh is used ONLY in its
argument form (`scripts/run-quality-gates.sh cargo nextest run
--workspace`) for the full suite, backgrounded with short interleaved
polls and useful work between polls, with all landed work committed
BEFORE any wait. If the gate lock is contended and no useful work
remains, commit all landed work, report "gate deferred: lock held by
<holder>", and end the stage. The coverage trio NEVER runs locally —
CI's Code Coverage job is the oracle. Never run `cargo mutants`; never
edit scripts/mutation-accepted.txt (zero app rows exist today — report
only). NO doctor (the dispatcher owns resource checks — do not run
scripts/worktree-doctor.sh, do not recreate the worktree). NO push, NO
PR, NO merge — shipping is stage 3's. Never `--no-verify`.

If the dispatcher has ruled §12 Q1 "desktop only" by the time you start,
drop the repl.rs call site and the T3 journey from the diff (the plan
§3 names them) — everything else is identical.

Backlog issues: open/comment on `backlog:` GitHub issues autonomously for
any out-of-scope finding (AGENTS §7 standing authorization) — "no push"
never means "no issues"; list the numbers.

Report: per-gate results, the RED/GREEN evidence locations (the commit
body), the dupscan and ux-coverage outcomes, any deviation from the plan
and why.
```

## Stage 3 prompt

```text
You are the stage-3 REVIEW agent for the #1998 chunk ("session config
watcher on the bare-desktop and REPL boots", branch
fix/session-config-watcher-2026-12-22) of the taskboard repo.

THE CWD TRAP: your worktree is
/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-session-config-watcher-2026-12-22.
The shell tool resets its working directory between commands: EVERY
command must start with
`cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-session-config-watcher-2026-12-22 && `
and every file path is absolute under that worktree. Never touch the main
checkout /home/viktoria/src/taskboard, another worktree, or main.

1. BEGIN by rebasing onto main: `git fetch origin --prune`, rebase the
   branch onto origin/main (the AGENTS §8 rebase dance: drop
   already-merged duplicates; resolve only real conflicts); push
   --force-with-lease if history moved (never plain --force). Replayed
   commits skip the pre-commit hook — after any rebase re-run
   `scripts/memory-gate.sh cargo fmt --all -- --check` and
   `scripts/memory-gate.sh cargo clippy --workspace --all-targets -- -D warnings`
   at the tip before handoff.
2. Read AGENTS.md, the stage-1 plan
   .artifacts/plans/2026-12-22-session-config-watcher-plan.md (its §3
   allowed diff and §4 proof protocol are the acceptance criteria), and
   docs/agent_dispatch.org; then review the full branch diff versus the
   post-rebase base.
3. Functional focus — the invariants that could silently break:
   (a) the helper's callers are EXACTLY boot_and_serve (main.rs),
   boot_desktop_core (ui.rs), and run_session_with_parts (repl.rs) —
   zero calls anywhere in commands/ or the one-shot dispatch; no entry
   ends up with BOTH a direct settings_merge::spawn and the helper;
   (b) the helper resolves the write path once and passes the SAME path
   to both spawns; (c) the kept
   us1_s1_watcher_spawns_with_engine_handle_and_shutdown_ordering name is
   intact in bootstrap.rs (the 2026-11-18 plan W-3 binding) and its
   assertions are a superset of the old watcher-only ones; no existing
   test was weakened or moved; (d) T2/T3 exist with the plan's exact
   names, T2 gated by clean_ambient, T3 pinning the TASKBOARD_* ambient,
   no sleeps, no text assertions, no exact-stamp assertion in T2/T3, no
   quality ceiling; (e) run_desktop's tail consumes DesktopCore with no
   behavioural delta (read the extraction hunk line by line); (f) the
   kiosk path inherits the pair through boot_and_serve with ordering
   unchanged (the helper call sits before the IPC gate); (g) zero
   golden/snapshot/census bytes in the diff; (h) the commit body carries
   the verbatim RED and GREEN outputs; (i) the CHANGELOG bullet matches
   §11's phrasing class.
4. Code-quality mandate: beyond functional review, evaluate (a) code
   quality: naming, comment discipline (constraints, not narration),
   idiomatic use of the approved stack, no dead code or speculative
   generality, test quality per AGENTS §5; (b) the Single Responsibility
   Principle: the crate-role boundaries of AGENTS §2 are the SRP line
   (the actor spawn glue stays in bootstrap.rs; no business logic in the
   UI layer); (c) a single level of abstraction per function body. The
   shared test_support staging helper must be the ONLY twin-able block
   — copied staging across T2/T3 is a finding. Findings are fixed on
   the branch by AMENDING the single commit (no duplicate-subject
   fixups; every landed commit standalone).
5. Re-run every gate yourself, independently:
   - the two §5 targeted nextest commands (through
     scripts/memory-gate.sh),
   - scripts/run-quality-gates.sh cargo nextest run --workspace
     (backgrounded; on flock contention with no useful work left,
     commit nothing new, report "gate deferred: lock held by <holder>"
     — the dispatcher runs it),
   - `scripts/ux-coverage.sh .artifacts/plans/2026-12-16-roaming-settings-consumption-ux-plan.md --gate --root .`
     (44/44 FOUND, exit 0),
   - `python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10`
     (pass iff exit 0 AND no line containing `counted:`).
   Any failure is a finding. NO doctor. NO coverage trio (CI's Code
   Coverage job is the oracle). Never `cargo mutants`; never edit
   scripts/mutation-accepted.txt; never `--no-verify`.
6. Long-command discipline (binding): every cargo run routes through
   scripts/memory-gate.sh or scripts/run-quality-gates.sh (argument
   form only); anything over ~5 minutes runs backgrounded with short
   polls and useful work between; commit all landed work BEFORE any wait.
7. Fix every issue directly on the branch (amend the one commit).
8. Ship — your scope ENDS at PR-open: push the branch, open the PR to
   main with gh. Title: `fix(app): bare-desktop and REPL session boots
   gain the config watcher (#1998)`. Body: the one-paragraph root cause
   from plan §1, the RED/GREEN evidence, the gate results, and EXACTLY
   `Closes #1998` as the only issue-linking line — GitHub links ANY of
   close/closes/closed/fix/fixes/fixed/resolve/resolves/resolved before
   a number, so name #701 (the consumption round) only as "related,
   untouched by this PR" if referenced at all. Do NOT watch CI, do NOT
   merge (main is protected; the user merges on GitHub), do NOT run the
   teardown (the dispatcher owns the watch, the merge-state check, and
   the worktree removal).
9. Backlog issues: open/comment on `backlog:` GitHub issues autonomously
   for any out-of-scope finding (AGENTS §7 standing authorization);
   list the numbers.

Report: verdict, findings (functional + mandate), what you fixed, PR
URL, and the rebase/push state.
```

## 11. PR title + merge class

- **PR title**: `fix(app): bare-desktop and REPL session boots gain the config watcher (#1998)`
- **Merge class**: **ON GREEN** — a behaviour change with journey proof
  (T2/T3), zero golden bytes (§7), no keyboard/binding change, no new
  setting or surface; the required checks (including CI's Code Coverage)
  are the merge gate.
- **Closes line (exact)**: `Closes #1998`
- Related, NOT closed (named in the body only as "related, untouched by
  this PR"): #701 — the roaming settings consumption round whose
  foreign-edit publish leg this chunk extends to the remaining session
  boots.

## Needs a ruling

**Q1 — the ruled entry set: do BOTH remaining session boots gain the
watcher, or the bare desktop only?** This is the one decision the
accepted stories do not literally settle: US-2 and US-7 say "Platforms:
both" (desktop + kiosk as product platforms) and US-2's story says "while
the app is running" with no boot-mode qualifier, but neither names boot
modes, and the REPL appears in no UX story. The evidence on both sides:

- For BOTH (recommended): the landed chunk-1 stage-3 fix already treats
  the two entries as session-shaped boots for the OBSERVER ("the desktop
  session is a session-shaped boot — the daemon/kiosk tail spawns the
  same actor in `boot_and_serve`; a fleet ingest applies live here too,
  no restart" — ui.rs:1311-1314, and the mirrored comment at
  repl.rs:1229-1232); the watcher is the remaining asymmetry. R-5's
  principle ("the CLI/file paths are the kiosk's write surface and they
  ride the ruled publish path") covers the REPL exactly: its only
  roam-set write surfaces are the config file and `config set`, and a
  foreign file edit there is dead until restart today (a `config set`
  REPL line publishes already — the C10 write lane; only the FOREIGN
  edit leg is missing). Recommended set: **both entries gain the pair**.
- For DESKTOP ONLY: the REPL is a TTY front-end of daemon mode
  (main.rs:245) whose deployments might always sit beside a daemon
  lifecycle owning the watcher; the desktop GUI is the story-facing
  surface.

Options: **(a) both entries (Recommended)** — implemented by the plan as
written; **(b) desktop only** — stage 2 drops the `repl.rs` call site and
the T3 journey (§3 names them; a one-line flip).

Nothing else needs a ruling: the helper shape is an internal extraction
with one obvious shape (§3; both spawns exist, the entries already spawn
the observer half adjacently), the desktop seam extraction follows the
landed D5 precedent, and the merge class is proposed ON GREEN per §11.
