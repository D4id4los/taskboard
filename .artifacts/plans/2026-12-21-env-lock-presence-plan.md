# [Plan] The env-lock guard reports the keys the environment provides (#2147)

**Verdict: PLANNED — one producer swap (value diff → presence enumeration),
the #1887 diff machinery retires with it, both frontends and both write
guards inherit unchanged.** The operator's ruling (2026-12-21, on #2147)
is binding: *option 1 — "this setting comes from the environment",
regardless of value.* Every env-pinned setting carries the env-locked
badge and refuses edits, even when the pinned value equals the config
file's; the reported set becomes **the keys the env layer provides**.

The presence source is **direct figment-provider introspection**: the
same `Env` provider object the merge chain installs (one shared
constructor, so drift from the merge order is impossible by
construction), asked for its own data dict, walked to dotted paths —
never a decode-and-reserialize of the env layer (that would re-collapse
pins at their default values: the #1887 artifact, §1c). `diff_keys` /
`collect_diffs` — including #1887's depth-1 explode — have **no caller
outside `config.rs`'s own producer and tests** (grep, §1d) and are
deleted here; each #1887 truth-table row either flips to a presence
expectation or retires (§1e, one by one). Zero committed golden bytes
(measured grep, §6); behaviour-only → **merges on green**. One chunk,
two commits. Covering UX gate recorded before amendment (§7).

**Sequencing (binding): stage 2 of this chunk starts only after the
#1887 PR (`fix/env-override-diff-2026-12-21`, fix commit `bce670032`)
has landed; stage 2 rebases onto the fetched `origin/main` first.**

Citations: `config.rs` and `tests/cli/cli_config_facts.rs` line numbers
are read on the **#1887 branch tip** `d18509774` (3 commits: plan
`6c21b66a2`, fix `392b4c206`, review pin `d18509774`; queued to land
merge-on-green after #2153 — the tree this chunk rebases onto). The fix
commit was rewritten after the dispatch was written (`bce670032` →
`392b4c206`, rebased onto the newer `main`): every producer line this
plan cites is line-identical on both spellings (verified:
`env_overridden_keys` :1671, `figment()` :2383, `diff_keys` :2586,
`collect_diffs` :2597, truth table :2807 on both); the tip ADDS one
reviewer pin, `a_deeper_collapse_stays_a_whole_leaf` (:2948-2970),
whose disposition §1e row 9b owns. Everything else is read on
this worktree at `origin/main` @ `9d438540f` (the consumers'
`commands/config.rs`, `ui.rs`, `ui_requests.rs`, `settings.rs`,
`ui_requests.rs` guard internals, `presentation.rs` are byte-identical
across the two trees — #1887 touched only `config.rs` +
`cli_config_facts.rs`, verified by `git show bce670032 --stat`). Figment
citations are the pinned source, `~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/figment-0.10.19/`
(`Cargo.lock`: figment 0.10.19).

Origin: issue #2147 with its comments (the ruling, second comment);
#1887's plan `.artifacts/plans/2026-12-21-env-override-diff-plan.md`
(§1a producer/consumer map; §7 gate line); the covering journey plan
`.artifacts/plans/2026-11-14-settings-connections-ux-plan.md`
(settings.env_override_display inventory row, US-8/S1, W-6); the
literal truth-table contract the ruling replaces:
`.artifacts/plans/2026-11-03-gui-settings-editor-plan.md` W-10
("identical values → not in the set", :422-425).

---

## 1. Verified premise

### 1a. The producer is a value diff, and the value diff is the defect

`AppConfig::env_overridden_keys` (#1887 tree, `config.rs:1671-1675`):
file-only decode (`extract_file_only`, `:1618-1634`) vs effective decode
(`extract_raw`, `:1585-1604` — defaults → TOML → env), then
`diff_keys(&file_only, &effective)`. `diff_keys` (`:2586-2592`)
serializes both decodes to serde JSON and walks them with
`collect_diffs` (`:2597-2655`, #1887's explode arm at `:2635-2647`).
The merge chain (`figment()`, `:2383-2389`) merges env **over** the file
regardless of value (`:2388`). So a pin whose value equals the file's
shadows every later file edit while producing no diff — the #2147
defect: `TASKBOARD_SYNC__POLL_INTERVAL_SECS=30` (`DEFAULT_POLL_INTERVAL_SECS
= 30`, `config.rs:53` on this tree) over a `[sync]`-less file reports an
empty set, `config set sync.poll_interval_secs 45` passes the guard
(`commands/config.rs:761`), writes 45, and the effective value stays 30.

The pinned contract that produces the empty set is the truth table's
"Identical values are not a diff" row (#1887 tree,
`config.rs:2835-2842`) and its collapsed-class contract row
`:2895-2907` — both replaced by this chunk. The doc contract predating
the code: the gui-settings-editor plan W-10 ("identical values → not in
the set"), amended here (§7).

### 1b. The presence source — direct provider introspection, why it cannot drift

**Decision: enumerate the `Env` provider's own data dict — the same
provider construction the merge chain installs — not the process env by
hand, and not a decoded-and-reserialized config.**

- The chain: `figment()` merges `Env::prefixed(ENV_PREFIX).split("__")`
  (`ENV_PREFIX = "TASKBOARD_"`, `config.rs:33`; construction
  `:2388`). Figment 0.10.19's `Env` implements `Provider::data()`
  returning `Map<Profile, Dict>` (env.rs:614-625): it walks
  `std::env::vars_os()`, strips the prefix case-insensitively
  (`UncasedStr`, env.rs:509), drops keys with empty dot-segments
  (env.rs:511), lowercases (default `lowercase: true`, env.rs:128,
  :513-516), replaces `__` with `.` (`split`, env.rs:409-412), nests on
  `.` (`util.rs:271-284`), and stores under the provider's profile
  (`Profile::Default` by construction — env.rs:128-140 default,
  `Profile::collect` profile.rs:207-211). `data()`'s `Result` is
  **unconditionally Ok** (no error path in env.rs:614-625; the value
  parse is `.expect("infallible")` — `Value: FromStr` cannot fail).
- **Drift-proofing is by construction**: this chunk extracts the
  provider construction into one shared function
  `fn env_provider() -> Env { Env::prefixed(ENV_PREFIX).split("__") }`
  called by BOTH `figment()` (`:2388` becomes `.merge(env_provider())`)
  and the presence producer. The presence set then IS the merge chain's
  env layer — the same object, the same `data()` call figment's merge
  performs — so casing, splitting, prefix, and filtering rules cannot
  drift. A hand-rolled `std::env::vars()` walk would fork all four
  rules (the #1887 plan §2b rejected exactly this class: "two
  definitions of what differs").
- **Why not decode-and-reserialize the env layer** (extract `AppConfig`
  over defaults+env, walk the serialized tree): a pin AT its default
  value would serialize away (`skip_serializing_if`) — e.g. env-pinned
  `web.refresh_secs = 30` (= default) over defaults produces a
  `WebSection` whose table skips and the pin vanishes from the reported
  set while figment still shadows the file. Presence must be computed
  from the RAW env data, before any serde skip logic runs. This is
  precisely how #1887's collapse class recurs if presence were decoded;
  walking the raw dict it cannot recur — **the whole-table-skipped
  sections (web/ipc/focus/files_sync/export) report their leaf keys
  under presence regardless of table serialization, because no
  serialization happens.**

**The walk** (the entire new core, private + pure so lib tests can
drive it without process env — the crate forbids `unsafe`, and
edition-2024 `set_var` is unsafe; the CLI harness's `EnvOverride`
(common/mod.rs:205-236) covers the real-env path end-to-end):

```rust
/// The dotted keys an env-provided dict makes available. Every leaf
/// contributes its dotted path; a leaf nested at depth >= 3 (a
/// map/struct subtree entry — `ui.keymap.overrides.<uuid>`) also
/// contributes its immediate container's path — the whole-subtree
/// spelling the facts vocabulary uses (`ui.rs:1076-1096`). Section
/// containers (depth 1) are never emitted: no consumer spells one.
fn keys_env_provides(dict: &figment::Dict) -> BTreeSet<String>
```

Walking `figment::Value` (value/value.rs:27-40): `Value::Dict` →
recurse; `Value::Array` and every scalar → leaf (arrays report as the
whole leaf — the same whole-leaf rule the value diff pinned for
`sync.connectors`; env cannot express arrays today, but the walk is
total). Examples, all figment-normalized:

| Variable | Set contribution |
|---|---|
| `TASKBOARD_WEB__REFRESH_SECS` | `web.refresh_secs` (leaf depth 2 — no container) |
| `TASKBOARD_UI__KEYMAP__OVERRIDES__<uuid>` | `ui.keymap.overrides` + `ui.keymap.overrides.<uuid>` |
| `TASKBOARD_UI__STACK_WIDTHS__<uuid>` | `ui.stack_widths` + `ui.stack_widths.<uuid>` |
| `TASKBOARD_UI__WINDOW_GEOMETRY__X` | `ui.window_geometry` + `ui.window_geometry.x` |
| `TASKBOARD_KIOSK__ROTATION__MODES` / `…__DWELL_SECS` | `kiosk.rotation` + the per-field leaves — a depth-2 subtree pin lights the subtree's own fact spelling (the container rule carries the #1887 depth pin's invariant; §1e row 9b) |
| `TASKBOARD_UI_THEME` (the near-miss, `config.rs:2401`) | `ui_theme` — inert, no consumer matches it |

**Non-config `TASKBOARD_*` variables** (grep over the source, all
read via `std::env` directly, never through figment):
`TASKBOARD_CONFIG` (`config.rs:1550`, the path override),
`TASKBOARD_CONSOLE` (`main.rs:43`), `TASKBOARD_LOG_FORMAT`
(`main.rs:60`), `TASKBOARD_APP_PASSWORD` (`secrets.rs:28`),
`TASKBOARD_TEST_SANDBOX` (`config.rs:43`), `TASKBOARD_TEST_SANDBOX_HOME`
(`platform_dirs.rs:47`); in the UI test crate, `TASKBOARD_REGEN_GOLDENS`.
The prefix rule puts each of these into the env layer's data as a
depth-1 leaf (`config`, `console`, `log_format`, `app_password`,
`test_sandbox`, …). **Policy: they stay.** The set is the env LAYER's
key set; every consumer exact-membership-matches a config spelling
(fact keys, editable field keys, `ConfigKey` set targets, roam keys —
§1c), so non-config entries are inert, and filtering them out would
need a second copy of the config vocabulary in the producer — the
fork the house rejects (documented leniency at the function, per the
A1 policy). Verified inert: no consumer key is a bare section name.

> **Amendment (stage 3, 2026-12-22, PR #2212's CI round 2 — supersedes
> the leniency policy above):** CI's "Run Tests" step exports
> `TASKBOARD_PTY_TEST_GAP_LOG` (`.github/workflows/ci.yml`), the whole
> workspace suite runs under it, and the raw-prefix set reported
> `pty.test.gap_log` — the settings-snapshot fixture that plants no
> pins pinned `snapshot.env_overridden.is_empty()` (`ui.rs:1534`) and
> went red on CI while the suite was green locally twice (the dev box
> sets no `TASKBOARD_*` variable; the consumer-inertness analysis held,
> but the RAW set itself is asserted too — the plan's inertness argument
> covered consumers only). **The re-chosen registry: the set is the
> walked paths that decode as settings of the config schema** —
> `KNOWN_SECTIONS` (13 names, the schema's own section spellings,
> drift-pinned by `every_known_section_decodes_a_real_field`) plus ONE
> decode probe per env-pinned section subtree (`section_names_settings`:
> defaults + the section's subdict → `extract::<AppConfig>()`; every
> section and every nested value struct denies unknown fields, and
> `AppConfig` itself drops unknown roots — hence the registry). The
> leniency keys (`ui_theme`, the secrets/bootstrap pair, the sandbox
> sentinels, CI's `pty.*`) leave the set, exactly as the pre-#2147
> value diff ignored them — and no second hand-written vocabulary was
> needed: the registry is the schema's own decode, which is why this
> variant was chosen over the plan's filtering objection. **Leaf
> granularity was rejected**: the acceptance unit is the section
> SUBTREE because three subtrees carry required fields
> (`kiosk.rotation` needs both keys, `ui.window_geometry` four,
> `ui.alarm_window_placement` two) — a lone-leaf fragment fails its own
> decode, so per-leaf acceptance would darken those fact spellings even
> for full pins; a successful subtree decode vouches for every leaf
> under it, and an error verdict is boot-breaking (the whole config
> extracts from the merged chain), so the rejection class is
> unobservable on a booted app. **Accepted corner (#2221, needs a
> ruling — do not decide here):** a lone-leaf pin over a FILE-complete
> required-fields subtree boots via figment's deep merge while the
> defaults-only probe rejects it, so the fact spelling stays dark
> (display-only: no `config set` knob and no editor field writes these
> subtrees); the pre-#2147 value diff reported that corner because it
> read the file. New test: `a_non_setting_variable_is_not_reported`
> (its own test — the extended truth table hit
> `clippy::too_many_lines`).

**Map-key container rule rationale**: the fact rows spell map subtrees
WHOLE — `ui.keymap.overrides` (`ui.rs:1076`), `ui.stack_widths`
(`:1084`), `ui.window_geometry` (`:1089`) — and match by exact
membership (`commands/config.rs:151`, `settings.rs:1283`). Leaves-only
presence would darken those badges for a single-entry pin (a regression
against today's common case, where the value diff emits the whole-leaf
`ui.keymap.overrides` for Null-vs-Object at depth 3); the container
emission keeps them lit. The container path is emitted only from
depth ≥ 3 leaves so the common depth-2 pin contributes no bare
`"web"` noise to the exact-set assertions. No false positives are
possible: every consumer key is a leaf spelling or one of the three
subtree spellings above; a container path equals a consumer key only
for those three (and only when the env actually provides entries
under them).

**A pin with an invalid value** (`TASKBOARD_WEB__REFRESH_SECS=abc`):
presence reports `web.refresh_secs` (the key IS provided); the
effective decode fails at load (`ConfigError::Decode` via
`extract_raw` → `AppConfig::load`) — the app refuses to boot with a
typed error, exactly as today. No guard or badge decision is ever made
on an undecodable config (no boot, no settings UI). Out of scope,
noted; nothing in the code handles it today.

**Performance**: presence replaces two full config decodes
(figment build + serde extract each), two whole-tree JSON serializations
and a recursive JSON diff with one `vars_os()` walk + small dict
nesting — microseconds, and `resolve_settings_snapshot` (`ui.rs:415-422`)
and the write guards sample it no more often than they sampled the diff.
Strictly cheaper on every call site.

**Signature**: `env_overridden_keys` becomes infallible and path-free —
`pub fn env_overridden_keys() -> BTreeSet<String>` (`#[must_use]`).
Rationale: presence does not read the file at all (the path parameter
existed to locate the file layer for the value diff), the provider's
data is unconditionally `Ok` (figment 0.10.19, env.rs:614-625), and
keeping the `Result` would be a dead error class. Every consumer keeps
its own file access for its other needs (the write paths decode/probe
the file in `run_settings_write`, `commands/config.rs:767-782`;
`fact_row`'s caller decodes for the values). The error-degradation
wrappers collapse mechanically (§1c).

### 1c. The consumers — one producer, all inherit

All matching is **exact membership** (`contains`), so the consumers
need no edit beyond the signature's mechanical fallout:

| Consumer | Site | Check |
|---|---|---|
| CLI facts wrapper | `commands/config.rs:95-104` (`env_locked_keys`: Err → empty + warn) | collapses to a direct call |
| CLI fact row | `commands/config.rs:151` (`fact_row`) | `locked.contains(fact.key)` |
| CLI `config set` guard | `commands/config.rs:738` + `:761` (`set` → `set_with_locked`) | `locked.contains(key)` → typed `ConfigSetError::EnvLocked` (`:368`, kebab kind `config-env-locked`, `commands/mod.rs:672`) |
| CLI `unset`/`adopt`/`set_batch` guards | `commands/config.rs:813`, `:962`, `:1216` | same, `ConfigBatchEditError::EnvLocked` |
| daemon arm's env lock | `commands/config.rs:1381-1387` (`env_lock_set`) | `.map_err` → `CommandError` — collapses |
| write-port re-check | `ui_requests.rs:1148-1150` (`run_settings_write`) | `guard_keys.iter().any(\|key\| locked.contains(*key))` |
| GUI snapshot hand-over | `ui.rs:415-422` (`resolve_settings_snapshot`), `ui.rs:678` (`roaming_merge_inputs`) | fills `snapshot.env_overridden` |
| GUI write refusals | `ui_requests.rs:995`, `:1283` | `.map_err(map_config_error)?` — collapses |
| GUI facts-row badges | `adapter/settings.rs:1283` | `env_overridden.contains(fact.key)` |
| GUI general-field badges | `adapter/settings.rs:1094` (+ `:912-916`, `:1241`, `:1255`, `:1262-1272`) | `contains(gf.key())` / literal dotted keys |
| GUI Files-card pin bits | `presentation.rs:278-286` | `contains("files_sync.enabled" / "files_sync.anchor")` |

The facts vocabulary's spellings (`ui.rs::settings_facts`, `:972-1098`):
17 dotted keys (`INVENTORY_KEYS`, #1887-tree
`cli_config_facts.rs:28-46`) — all leaf-level except the three subtree
spellings (§1b). One producer, one vocabulary: a key in the set is in
the consumers' spelling by construction.

The roaming merge (`ui.rs:673-688`) gains strictness by the ruling:
a value-equal pin now counts as env-locked there too — correct (the env
shadows merges for that key regardless of value).

### 1d. What remains of the #1887 diff machinery — nothing, with proof

`grep -rn 'env_overridden_keys\|diff_keys\|collect_diffs\|extract_file_only'
--include='*.rs' crates/` on BOTH trees (measured): `diff_keys` and
`collect_diffs` are referenced ONLY inside `crates/taskboard-app/src/config.rs`
(the producer `:1674` + the test module). No config-diff verb, no other
caller. `extract_file_only` keeps its many callers (the prove gate,
connections, migration, ui) and stays.

**Therefore: once the producer switches to presence, `diff_keys`,
`collect_diffs` (including #1887's depth-1 explode arm), and the test
fixtures that exist only to drive them (`effective_with`,
`file_only`, the DIFF_SEED diff rows) are dead code and are removed in
this chunk (AGENTS.md: no dead code). The #1887 explode is NOT kept: it
is unreachable the moment `diff_keys` dies. The #1887 commit itself is
never touched; the removal happens on this branch, on top of the landed
#1887.** `decode_file_only_str` stays (`extract_file_only` and the
prove gate use it); the W-11 decode-equivalence invariant is kept as a
test (§1e row 11) because it still pins the two provider chains'
agreement, which the prove gate rides.

### 1e. The #1887 test rows — disposition, one by one

(#1887 branch tip `d18509774` line numbers; `cli_config_facts.rs` line
numbers are identical on the fix commit `392b4c206` and the pre-rewrite
`bce670032` — verified.)

| # | Row / test | Line | Disposition under presence |
|---|---|---|---|
| 1 | truth table: no env → empty | `:2808-2810` | RE-EXPRESSED — walk over an empty dict → empty. Same expectation. |
| 2 | env override of a file key names exactly that key (`sync.poll_interval_secs` = 90) | `:2812-2822` | RE-EXPRESSED — dict `{sync:{poll_interval_secs}}` → `{sync.poll_interval_secs}`. Same expectation (leaf depth 2, no container). |
| 3 | env key absent from the file is in the set (`app.shutdown_timeout_secs`) | `:2824-2833` | RE-EXPRESSED — same expectation (`contains`). |
| 4 | **"Identical values are not a diff"** (`sync.poll_interval_secs` = 30) | `:2835-2842` | **FLIPS — the ruling row**: presence reports it; asserted `contains("sync.poll_interval_secs")`. RED leg B on the #1887 tree (measured through `diff_keys`, §3). |
| 5 | nested-section keys, several at once (`ui.scale` 2.0 + `reminders.tick_secs` 60) | `:2844-2862` | RE-EXPRESSED — `{reminders.tick_secs, ui.scale}` exactly, sorted. Same expectation. |
| 6 | web `{refresh_secs: 15}` → `["web.enabled","web.refresh_secs"]` | `:2864-2881` | **FLIPS** — presence reports `["web.refresh_secs"]` EXACTLY. `web.enabled` was the table-presence artifact of the value diff; the env does not provide it, so it leaves the set (its VALUE still flips to true via the in-table default — the value column stays honest; `us4_s8` pins it, row 14). RED leg B on the #1887 tree. |
| 7 | ipc `{enabled: false}` → `["ipc.enabled"]` | `:2883-2893` | RE-EXPRESSED — same expectation (presence provides the key regardless of value; depth-2 leaf). |
| 8 | **the contract row**: "a value-equal pin over the skipped table is not a diff" (`web.enabled` = false over the table-less seed → empty) | `:2895-2907` | **FLIPS — the second ruling row**: presence reports `["web.enabled"]`. RED leg B on the #1887 tree (the old assertion `is_empty()` becomes `contains`). |
| 9 | sibling `a_pin_back_to_the_default_reports_the_file_side_leaves` | `:2915-2938` | **RETIRES** — its premise (the FILE side's deviating leaves of a value diff) does not exist under presence (presence never reads the file); the scenario (a pin restoring a default over a non-default file) contributes the same set as any pin of that key, covered by rows 2-4. Deleted with `diff_keys`. |
| 9b | reviewer pin `a_deeper_collapse_stays_a_whole_leaf` (depth-2 `kiosk.rotation` stays ONE leaf) | `:2948-2970` | **REMOVED with the machinery; its invariant TRANSFERS**: the walk's container rule (§1b) keeps the consumer spelling — a depth-2 subtree pin contributes `kiosk.rotation` (plus its inert per-field leaves). Stage 2 adds the replacement presence row using THIS fixture (dict `kiosk→rotation→{modes, dwell_secs}` → exact set `{kiosk.rotation, kiosk.rotation.dwell_secs, kiosk.rotation.modes}`), so the guard the reviewer pinned (never lose the fact spelling one level down) is pinned again under presence. |
| 10 | `a_db_path_override_diffs_like_any_key` | `:2975-2986` | RE-EXPRESSED — walk contains `storage.db_path`. |
| 11 | `file_only_equals_effective_when_env_is_empty` (W-11) | `:2988-2996` | REWORK — keep the JSON-equality halves (they still pin `extract_file_only` ≡ `extract_raw` under empty env — the invariant the prove gate rides); drop the `diff_keys` assertion (row 1 covers the empty walk). |
| 12 | CLI `us4_s1` (no env → no row locked) | `:113-145` | UNCHANGED — empty env → empty set. |
| 13 | CLI `us4_s2` (deviating pins register; escape column) | `:147-208` | Assertions UNCHANGED (deviating pins are reported under both semantics). Doc comment `:147-158` reworded: the "used to diff as the collapsed parent key — repaired per key (#1887)" sentence becomes history; state the producer now reports the keys the env provides (#2147). |
| 14 | CLI `us4_s8` (web pin per key on a table-less section) | `:210-246` | **FLIPS partially**: `refresh["env_locked"] == true` STAYS; `enabled["env_locked"] == true` FLIPS to `false` (presence: the env does not provide `web.enabled`); `enabled["value"] == "true"` STAYS (the in-table default still applies — see §1g). The cleared-run assertions (`:237-246`) stay all-false. Doc comment `:210-214` reworded (the "table-presence artifact honestly reported" sentence retires). Test name keeps ("registers per key" is still true). |
| 15 | NEW CLI pin `us4_s9` (the value-equal refusal routing) | — | NEW — §3 leg 2 (RED leg A). |
| 16 | `tests/core/config.rs` sync-http + anchor pins | `:619-658`, `:725-748` | Mechanical: the `env_overridden_keys(Some(&file)).expect("diffs")` shapes become direct infallible calls; both use `contains` assertions over DEVIATING pins → expectations unchanged, still green through the new producer. |
| 17 | GUI journey J-4 (`env_overridden_keys_render_locked_and_refuse_the_seam`) | this tree `settings_general_and_focus_journeys.rs:450-470` | UNCHANGED — injects `snapshot.env_overridden` directly (the UI crate has no producer); pins the badge + refusal routing, which is untouched. |
| 18 | services pin `an_env_locked_field_is_refused_and_nothing_moves` | `tests/services/ui_live_settings.rs:66-101` | UNCHANGED — deviating pin; the typed refusal route is untouched. |

### 1f. Routing pins — what exists, what is new

- **CLI value-equal refusal**: NO existing pin covers it (grep: the only
  `EnvLocked` test pins are `ui_live_settings.rs:85` (GUI, deviating)
  and the hand-built-set unit tests in `commands/config.rs:1591+`).
  NEW `us4_s9` (§3 leg 2) — the issue's verbatim corner: `config set`
  under a value-equal pin must refuse.
- **GUI refusal journey**: covered — J-4 (badge + absorb, routing only)
  and `an_env_locked_field_is_refused_and_nothing_moves` (the real
  forwarder path, typed `SettingsError::EnvLocked`, file byte-identical,
  engine unmoved). The value-equal corner differs only in the producer's
  output, pinned at the lowest layer (the truth table). Per AGENTS §5
  (higher layers test routing only): **no new GUI journey.**
- **Badge journey**: covered — J-4 pins the facts-row badge; the
  general-field fold (`settings.rs:1094`) and Files-card bits
  (`presentation.rs:278-286`) ride the same hand-over set. No new test.

### 1g. The `web.enabled` inherit-and-light asymmetry — answered by the ruling, no new question

The #1887 review verified (and this plan re-verified on its own base,
`origin/main` @ `9d438540f`) the production-chain behaviour: the five
whole-table skips sit on `AppConfig`'s own fields (`web` :159, `ipc`
:164, `focus` :176, `files_sync` :181, `export` :188); the absent-table
struct default has `enabled = false` (`WebSection::default`,
`config.rs:1027-1036`), but a section made PRESENT by any web pin takes
the in-table serde default `default_web_enabled() = true` (:1048-1050,
field attr `:1002`). So `TASKBOARD_WEB__REFRESH_SECS=15` over a
table-less file really turns the dashboard on — an inherited side
effect the value diff reported by badging `web.enabled`, and presence
does NOT badge (the env provides no `TASKBOARD_WEB__ENABLED` variable;
§1e row 14 flips that pin to `false`).

**The ruled semantics answer this unambiguously; no operator question
is owed.** The ruling defines the badge as "this setting comes from the
environment", with the recorded rationale that the badge exists to
explain a change that will not take effect ("the app never silently
ignores a write"). `web.enabled` under a refresh-only pin is provided
by no variable and its edit TAKES EFFECT — writing `[web] enabled =
false` to the file moves the effective value back (the coordinator's
#1887-review finding; re-derived here from the serde defaults: the pin
makes the table present, and the file layer's own `enabled` then wins
the merge for that field). A badge on `web.enabled` would therefore
claim a lock that does not exist — false under the ruled meaning. The
inherited side effect is reported where it belongs: the facts row's
VALUE column (`us4_s8` keeps pinning `enabled["value"] == "true"`
through the real `Env::prefixed` chain, §1e row 14), so the display
shows the switch moved without claiming the environment owns it. The
value-column display is the facts inventory's existing mechanism for
every non-env state change; presence changes only the badge's contract.

## 2. The production change (exact shape)

1. **`config.rs`** — the only production logic:
   - Extract `fn env_provider() -> Env` (§1b); `figment()` at `:2388`
     merges it. `warn_theme_env_near_miss()` (`:2384`) stays where it is
     (a decode-time UX nicety; presence stays side-effect-free).
   - Replace `env_overridden_keys` (`:1657-1675`, doc + body): the new
     doc states presence-regardless-of-value (#2147 ruling), the
     figment-normalized spelling, the inert non-config keys (§1b), and
     the container rule. Body: `env_provider().data()` (unconditionally
     `Ok` — `.expect("figment 0.10.19's Env::data is unconditionally
     Ok (env.rs:614-625)")`), take the `Profile::Default` dict, return
     `keys_env_provides(&dict)`.
   - Add `fn keys_env_provides(&Dict) -> BTreeSet<String>` (§1b shape:
     recurse `Value::Dict`; leaves emitted; container emitted for leaf
     depth ≥ 3; `BTreeSet` dedup+sort).
   - **Delete** `diff_keys` (`:2580-2592`) and `collect_diffs`
     (`:2594-2655`) with their doc comments.
   - New imports: `figment::Profile`, `figment::Provider` (for
     `data()`), `figment::Dict`/`Value` as needed (`Env` already
     imported, `config.rs:21`).
2. **`commands/config.rs`** — six mechanical sites (§1c table): the
   `env_locked_keys` wrapper body, `set`/`unset`/`adopt`/`set_batch`
   `.map_err(...)?` lines, `env_lock_set`. The wrappers lose their
   error arms (no `Result` anymore); `ConfigSetError::Io` /
   `ConfigBatchEditError::Io` stay (their other IO uses remain).
3. **`ui.rs`** — `:415-422` (the match collapses to a direct
   assignment) and `:678` (`.ok()?` drops).
4. **`ui_requests.rs`** — `:995` and `:1283` (`.map_err(...)?` drops).
5. Tests per §1e.

Nothing else: no serde-attr change, no `validate` change, no frontend
`.slint` change, no accept-list edit.

## 3. The TDD shape (legs RED first, on the POST-#1887 rebased tree)

**Stage 2 measures the RED itself** (this planning stage runs no cargo);
the predictions are trace-derived. If a leg that should fail passes,
STOP — the semantics already changed upstream; report instead of
editing.

**Leg B first — the truth-table rows, through the only lib seam that
exists pre-swap (`diff_keys`, typed dict injection — never process
env)**: rewrite rows 4, 6, 8 to their presence expectations (§1e),
keeping the `diff_keys(&file_only(), &effective_with(env))` plumbing,
ADD rows re-expressing 1-3, 5, 7, 10, and ADD the row-9b replacement
(the `kiosk.rotation` container-rule row over the reviewer's own
fixture — expected to FAIL on the post-#1887 tree: the value diff
reports exactly `{kiosk.rotation}`, the presence expectation adds the
two per-field leaves). Predicted RED on the post-#1887 tree:
- row 4: `assert!(keys.contains("sync.poll_interval_secs"))` — actual
  set empty (`left == right` for the equal pin) → fails.
- row 6: `assert_eq!(keys, ["web.refresh_secs"])` — actual
  `{"web.enabled", "web.refresh_secs"}` (the #1887 explode) → fails.
- row 8: `assert!(keys.contains("web.enabled"))` — actual empty (the
  #1887 contract row) → fails.
Rows 1-3, 5, 7, 10 pass on the old tree (expectations coincide) —
expected, they are re-expressions, not flips. The row-9b replacement
fails (the old producer reports the whole leaf only).

**Leg A — the CLI value-equal refusal (`us4_s9`,
`tests/cli/cli_config_facts.rs`, next free suffix s9 — verify on the
rebased tree)**: under `taskboard_env_lock()` +
`EnvOverride::set("TASKBOARD_SYNC__POLL_INTERVAL_SECS", "30")` (30 =
`DEFAULT_POLL_INTERVAL_SECS`, `config.rs:53`) over the `[storage]`-only
`disk_config` fixture (`common/mod.rs:369-376`; no `[sync]` table):
1. the typed seam: `commands::config::set(Some(config_path),
   "sync.poll_interval_secs", "45")` must return
   `Err(ConfigSetError::EnvLocked { key })` — asserted with
   `matches!` (typed outcome, no text), and the file
   byte-identical after the refusal;
2. the dispatch lane: `dispatch(Command::Config { cmd:
   ConfigCmd::Set { pairs: vec!["sync.poll_interval_secs".into(),
   "45".into()] } }, ctx)` exits 1 and the JSON error envelope's
   typed kind is `config-env-locked` (the stable kebab discriminator,
   `commands/mod.rs:672` — the typed outcome vocabulary
   `cli_verbs.rs:89` uses; NOT message text).
RED prediction: today the value-equal pin reports an empty set, the
guard passes, the write lands — leg A.1 gets `Ok` (the file gains
`poll_interval_secs = 45`), A.2 exits 0. Both fail.

**Then the swap** (§2) — under the unchanged assertions, the lib rows
move from `diff_keys` plumbing to the walk seam (`keys_env_provides`
dicts for the pure rows; the ruling row additionally through the real
`env_overridden_keys()` is NOT possible in lib tests — the CLI pin
covers the process-env path). GREEN: both legs pass.

**Bite-proof**: `git status --short` clean; temporarily make
`keys_env_provides` return an empty set (one-line throwaway); legs A
and B go RED again; restore byte-identically (`git diff` empty);
never commit a throwaway state.

**Order of landing**: legs B+A (RED, measured) → §2's swap → GREEN →
the us4_s2/us4_s8 doc-comment rewords ride the same commit.

## 4. Files touched (the entire allowed diff) + commits

1. `crates/taskboard-app/src/config.rs` — §2.1.
2. `crates/taskboard-app/src/commands/config.rs` — §2.2.
3. `crates/taskboard-app/src/ui.rs` — §2.3.
4. `crates/taskboard-app/src/ui_requests.rs` — §2.4.
5. `crates/taskboard-app/tests/core/config.rs` — rows 16.
6. `crates/taskboard-ui-slint/tests/journeys/…` — NO (unchanged, §1e).
7. `crates/taskboard-app/tests/cli/cli_config_facts.rs` — rows 13-15.

~150-200 lines net (the diff machinery's ~90 lines leave).

**Commit shape:**
- The PLANNER's commit (this one) carries this plan plus the two §7
  AC amendments (`docs(plan): …`).
- Stage 2 lands exactly **ONE green commit**:

```
fix(app): the env-lock guard reports the keys the environment provides (#2147)
```

carrying §2 + §3 (producer swap, consumers, all test rows, the #1887
machinery's removal). The PR title = that subject; body: the ruling
(option 1, value-regardless presence), the mechanism (direct provider
introspection, one shared `env_provider()` constructor — cannot drift
from the merge order), the #1887 machinery's retirement with the
per-row disposition (§1e, including the depth-pin transfer), the §1g
asymmetry resolution, test evidence (RED quotes → GREEN, bite-proof,
UX gate lines), zero golden bytes, `Closes #2147`, and a nod that
#1887's contract row is superseded (its PR may land first; this chunk
rebases and replaces the row it pinned).

## 5. Mutation accept-list — MEASURED

`grep -n 'taskboard-app/src/config.rs\|commands/config.rs\|adapter/settings.rs\|ui_requests.rs' scripts/mutation-accepted.txt`
→ **no matches** (exit 1). Additional precise greps for the other
touched files: `app/src/ui.rs` → no matches; `ui_requests` → no
matches; `adapter/settings` → no matches. **Zero pinned coordinates in
every file this chunk touches: 0 shifts, 0 additions, 0 removals for
the dispatcher to carry.** (The 2026-12-16 operator ruling: stage 2/3
never run `cargo mutants` and never edit the accept list; this section
is the hand-off note for a future dedicated mutation chunk.)

## 6. Golden ledger — MEASURED

`grep -rn 'TASKBOARD_WEB__\|TASKBOARD_IPC__\|…' crates/taskboard-ui-slint/tests/`
over every config-section prefix (web/ipc/focus/files_sync/export/
sync/ui/reminders/app/storage/nextcloud/kiosk/preferences) → **empty**
(exit 1). The only `TASKBOARD_` hits under `crates/taskboard-ui-slint/tests/`
are `TASKBOARD_REGEN_GOLDENS` (the golden-regen escape hatch: docs and
`atlas/common.rs:282`) — a harness var, not a config pin; no golden
fixture or manifest seeds any env override, and the chunk does not
touch the UI crate's rendering.

**Merge class: behaviour-only, no UI layout change → merges on green.**
No golden, sidecar, or manifest byte changes; no render review owed.

## 7. UX coverage — the AC amendments + the gate

The badge's covering journey plan is
`.artifacts/plans/2026-11-14-settings-connections-ux-plan.md`
(`settings.env_override_display` inventory row, US-8/S1, W-6). The
literal value-diff contract the ruling replaces lives in
`.artifacts/plans/2026-11-03-gui-settings-editor-plan.md` W-10
(:422-425) — **the dispatch's pointer named the journey plan; the AC
text itself sits in the editor plan, so BOTH are amended** (a deviation
from the dispatch letter, recorded here):

1. **settings-connections-ux-plan** (DONE in this planner commit):
   the US-8 story wording now states presence ("which knobs the
   environment provides … whatever the config file says"), a dated
   AC-2 records the ruled badge contract (presence, regardless of
   value; value-equal pins still badged and refused), and the
   US-8/S1 system-response cell reads "the env-locked badge where the
   environment provides the key (presence, regardless of value — the
   #2147 ruling, 2026-12-21)". No row added or removed; shapes
   unchanged.
2. **gui-settings-editor-plan W-10** (DONE in this planner commit): a
   dated amendment note appended — the "identical values → not in the
   set" clause is SUPERSEDED by the #2147 ruling; the clause text is
   kept for the record with the superseding plan's pointer.

Gate, planning-time, BOTH measured on this tree (before / after the
amendments — byte-identical, exit 1 is the recorded steady state; the
one MISSING is W-8's no-commands reason):

```
scripts/ux-coverage.sh .artifacts/plans/2026-11-14-settings-connections-ux-plan.md --gate --root .
BEFORE: checks: 73, FOUND: 55, MISSING: 1, AMBIGUOUS: 0, BOUND: 17,
        INVENTORY-MISS: 0, WAIVED: 0, UNNOMINATED: 0 — exit 1
AFTER:  checks: 73, FOUND: 55, MISSING: 1, AMBIGUOUS: 0, BOUND: 17,
        INVENTORY-MISS: 0, WAIVED: 0, UNNOMINATED: 0 — exit 1
```

byte-identical to the #1887 plan's recorded steady state. Stage 2
re-runs the gate as its self-check and stage 3 re-runs it plus the
walkthrough protocol over US-8/S1 — **the counts line must stay
byte-identical** (this chunk rewords cells; it adds no journey step).
BLOCKER/MAJOR findings fixed on the branch; MINOR become backlog
issues.

## 8. Risks (stage 2 verifies each)

1. **Non-UTF-8 or hostile env entries**: figment's `iter()` uses
   `to_string_lossy` (env.rs:508) — presence inherits exactly what the
   decode sees. The `taskboard_env_lock` harness scrubs all
   `TASKBOARD_*` vars for every CLI test, so the CLI pins see exactly
   the vars they plant.
2. **Operator-shell ambient vars** (`TASKBOARD_CONFIG=…` in a dev
   shell): they now appear in the set as inert keys — no consumer
   matches them (§1b). The CLI pins are hermetic regardless.
3. **Map-key casing**: figment lowercases variable names, so an env
   pin of `…OVERRIDES__<UUID>` lands as the lowercased uuid — the same
   key the decode merges under (one source of truth: the provider).
   An upper-cased file map key would ALREADY mismatch at decode time
   today; presence changes nothing there (pre-existing figment
   behavior, out of scope).
4. **The depth-≥3 container rule**: the trap that would regress the
   exact-set assertions is emitting depth-1 section names (every pin
   would add `"web"`-style noise) or forgetting the container (the
   map-subtree badges go dark). The truth-table rows assert EXACT sets
   including the container spelling for a depth-4 example — add one row
   for `ui.keymap.overrides.<uuid>` + its container when authoring the
   walk rows (stage 2; the fixture dict is 4 levels deep).
5. **Infallible-signature fallout**: every `Result`-shaped consumer
   site must lose its error arm in the same commit (a leftover
   `map_err` on an infallible call is a compile error — the compiler
   finds them all; the sites are enumerated in §1c).
6. **Line drift**: citations are from `9d438540f` / `bce670032`; after
   the rebase, locate by symbol when the tree has moved (the
   2026-12-13 plan §12 precedent).
7. **Known-flake rule**: comment-and-re-run, never change the test.
   None known in the touched filters today.

## 9. Out of scope / traps (stage 2 and stage 3 verify each)

1. **No visual badge distinction** between "equals the file" and
   "differs" — the ruling is one badge, one rule; a two-state badge is
   a new UX capability nobody asked for (would need its own UX journey
   plan + HTML mockup sheet; not filed — speculative).
2. **No frontend edit beyond the two call-site files** (`ui.rs`,
   `ui_requests.rs` signature fallout): `adapter/settings.rs`,
   `presentation.rs`, every `.slint` file are outside the allowed diff.
3. **No serde-attr change** — the whole-table and field-level skips are
   the write path's byte-stability contract.
4. **Never touch the #1887 branch** (`fix/env-override-diff-2026-12-21`);
   read it via `git show bce670032:…` only.
5. **No accept-list edit, no `cargo mutants`, no coverage trio
   locally, never `--no-verify`, never a bare `cargo` command.**
6. **Snapshot before throwaway edits** (§3 bite-proof): restore
   byte-identically; throwaway states are never committed.
7. **The dead-code removal is not negotiable**: `diff_keys` with no
   caller is a `dead_code` warning → `-D warnings` fails — the swap
   and the removal are one atomic change.
8. One PR for the two commits; the PR closes #2147 at merge.

## Stage-2 prompt (paste-ready)

You are the stage-2 IMPLEMENTATION agent for ONE issue chunk in the
taskboard repo (D4id4los/taskboard): GitHub issue #2147 "backlog: an
env pin equal to the file value escapes the env-lock guard — the
value-diff semantics under-reports presence". Plan first:
`/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-env-lock-presence-2026-12-21/.artifacts/plans/2026-12-21-env-lock-presence-plan.md`
— read it, the issue WITH its comments (`gh issue view 2147 --comments`),
and `AGENTS.md` before writing code. The plan is normative; deviate only
with a reason recorded in your final report.

SEQUENCING (binding): this chunk starts only after the #1887 PR
(branch `fix/env-override-diff-2026-12-21`) has LANDED. FIRST: `git
fetch origin --prune` and rebase this branch onto the fetched
`origin/main` (AGENTS §8 rebase dance: drop already-merged duplicate
commits — #1887's commit will appear duplicated; drop it, resolve only
real conflicts), then re-run the pre-commit-equivalent pair at the
rewritten tip (`cargo fmt --all -- --check` plus
`scripts/memory-gate.sh cargo clippy --workspace --all-targets -- -D
warnings` — docs/agent_dispatch.org §2, the replay rule). If #1887 is
NOT landed, STOP and report.

Worktree: `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-env-lock-presence-2026-12-21`,
branch `fix/env-lock-presence-2026-12-21` (never create, move, lock or
delete it; never run `scripts/worktree-doctor.sh`). The scheme-D branch
target dir `/var/tmp/taskboard-target/fix-env-lock-presence-2026-12-21`
may be warm from the planner's commit; every cargo invocation routes
through the memory gate, which exports `CARGO_TARGET_DIR` for you —
never set it yourself, never `cargo clean`.

THE CWD TRAP: the shell tool resets its working directory between
commands. EVERY command starts with
`cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-env-lock-presence-2026-12-21 && `.
Read files by absolute path under the worktree.

Implement exactly the plan, TDD order (plan §3):
1. Legs RED first on the rebased tree: the truth-table rows rewritten
   to presence expectations through the pre-swap `diff_keys` seam (plan
   §1e rows 1-10 plus the row-9b replacement; rows 4, 6, 8 and 9b must
   FAIL), plus the new CLI pin
   `us4_s9_a_value_equal_pin_still_refuses_config_set` in
   `tests/cli/cli_config_facts.rs` (next free suffix; plan §3 leg A —
   typed `matches!` + file byte-identical + dispatch exit 1 + JSON kind
   `config-env-locked`). nextest spelling: binary selectors separate,
   test-name filters together in ONE `-E`:
   `scripts/memory-gate.sh cargo nextest run -p taskboard-app -E 'test(env_overridden_keys_truth_table) | test(a_value_equal_pin_still_reports_presence)'`
   and `scripts/memory-gate.sh cargo nextest run -p taskboard-app --test cli_tasks us4_s9_a_value_equal_pin_still_refuses_config_set`.
   Quote the ACTUAL assertion blocks. If a must-fail leg passes, STOP —
   the semantics changed upstream; report instead of editing.
2. The swap (plan §2): the shared `env_provider()` constructor; the new
   infallible presence producer `env_overridden_keys()` +
   `keys_env_provides` walk (exact §1b shape: leaves; container for
   leaf depth ≥ 3; `BTreeSet`); DELETE `diff_keys`/`collect_diffs`
   with their fixtures (plan §1d — no dead code); the ten mechanical
   consumer sites (plan §1c table); move the lib rows onto the walk
   seam (assertions unchanged); rows 11 (W-11 rework), 9 (retire), and
   the §1e row-13/14 doc-comment rewords.
3. GREEN: both runs pass; then the full gate:
   `scripts/run-quality-gates.sh cargo nextest run --workspace`
   (~4-6 min warm; background + poll). Bite-proof (plan §3): `git
   status --short` clean, make `keys_env_provides` return an empty set,
   watch both legs go RED, restore byte-identically.
4. UX gate (plan §7):
   `scripts/ux-coverage.sh .artifacts/plans/2026-11-14-settings-connections-ux-plan.md --gate --root .`
   — the counts line must be byte-identical to the plan's (exit 1 is
   the recorded steady state).
5. Commit exactly ONE green commit (plan §4 subject; never
   `--no-verify`; the pre-commit clippy runs through the gate — that
   wait is expected).

Traps (plan §9 — all binding): no badge visual distinction; no
frontend edit beyond `ui.rs`/`ui_requests.rs` call sites; no
serde-attr change; never touch the #1887 branch; the depth-≥3
container rule stays; never edit `scripts/mutation-accepted.txt`;
never run `cargo mutants`; never the coverage trio locally.

DISCIPLINE (binding — `docs/agent_dispatch.org` §2 is the law):
- A subagent is killed after ~600s without observable activity: no
  command may run silently for long. Anything expected over ~3 minutes
  runs with the Bash tool's `run_in_background`, polled with short
  checks and useful work between polls; no sleep-loop pollers. Commit
  all landed work BEFORE any wait.
- Every cargo invocation goes through `scripts/memory-gate.sh
  <command>` (full suites only through
  `scripts/run-quality-gates.sh cargo nextest run --workspace`, the
  argument form — never the wrapper bare); never a bare cargo command,
  never `--no-verify`.
- Gate: the pre-commit hooks (automatic) plus
  `scripts/run-quality-gates.sh cargo nextest run --workspace`. No
  coverage trio locally (`cargo llvm-cov …` is CI's oracle). Never run
  `cargo mutants` — mutation testing is dedicated-chunk work only.
- Flock deferral (#879): when the gate lock is contended and no other
  useful work remains, never block — commit all landed work, report
  "gate deferred: lock held by <holder>", and end the stage; the
  dispatcher runs the gate.
- Work only inside the worktree named above, on its branch.
- Out-of-scope findings become `backlog:` GitHub issues in
  `D4id4los/taskboard` the moment they are found (search first: `gh
  issue list --repo D4id4los/taskboard --state open --search
  "<terms>"`; comment on the existing issue instead of duplicating).
  Every NEW issue gets, AT FILING TIME, the complete uniform label set
  (AGENTS.md §7): `backlog` + one or more category labels + one
  `p1`/`p2`/`p3` + one `effort:*` + one `scope:*`; title prefixed
  `backlog:`; body a summary plus a permalink to the originating plan.
  Use existing labels only; never act on another repository. Report
  the issue numbers.

Self-checks before handoff: the full gate; the actual RED quotes for
rows 4, 6, 8, 9b and the CLI pin; the GREEN summaries; the bite-proof; the UX
gate line. Report: commit shas, the RED output quotes, per-gate
results, any deviation and why. Do NOT push, do NOT open a PR, do NOT
remove the worktree.

## Stage-3 prompt (paste-ready)

You are the stage-3 REVIEW agent for ONE issue chunk in the taskboard
repo (D4id4los/taskboard): issue #2147. Review the landed work on
branch `fix/env-lock-presence-2026-12-21` in worktree
`/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-env-lock-presence-2026-12-21`
against the plan
`/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-env-lock-presence-2026-12-21/.artifacts/plans/2026-12-21-env-lock-presence-plan.md`
(read the plan, the issue with its comments, and `AGENTS.md` first).

SEQUENCING (binding): this review starts only after the #1887 PR has
landed. FIRST: `git fetch origin --prune`, rebase the branch onto the
fetched `origin/main` (the rebase dance; drop merged duplicates; then
re-run the pre-commit-equivalent pair at the rewritten tip:
`cargo fmt --all -- --check` plus `scripts/memory-gate.sh cargo clippy
--workspace --all-targets -- -D warnings`), then review the full diff
`git diff origin/main...HEAD`.

Chunk-specific traps to verify explicitly (plan §9):
- The diff is EXACTLY six files (plan §4): `config.rs` (the shared
  `env_provider()`; the infallible presence producer + the
  `keys_env_provides` walk with the depth-≥3 container rule;
  `diff_keys`/`collect_diffs` DELETED — including #1887's explode arm —
  with no leftover caller), `commands/config.rs`, `ui.rs`,
  `ui_requests.rs` (mechanical infallible call sites only — no
  behaviour edits beyond the signature fallout),
  `tests/core/config.rs`, `tests/cli/cli_config_facts.rs` — all in the
  single stage-2 commit, on top of the planner's plan commit (which
  carries the two §7 plan amendments). No `.slint` file, no
  serde-attr change, no `adapter/settings.rs`/`presentation.rs` edit.
- Presence semantics: a value-equal pin IS reported (the ruling row);
  a pin at a default value IS reported (the raw-dict walk — a decoded
  walk would lose it; verify the walk never decodes); the non-config
  `TASKBOARD_*` keys stay (documented leniency, inert for every
  consumer — spot-check that no consumer key is a bare section name);
  the container emission only from depth ≥ 3 leaves (no `"web"` noise
  in the exact-set rows).
- The truth table's ruling rows assert EXACT sets; the us4_s8
  `enabled["env_locked"]` flip to `false` is REQUIRED (a "fix" that
  keeps it `true` is the old semantics); us4_s2's assertions untouched.
- No accept-list edit (`git diff origin/main...HEAD --
  scripts/mutation-accepted.txt` empty); no mutants run; the stage-2
  report carries actual RED quotes for rows 4, 6, 8, 9b and the CLI pin.
- Re-run the UX gate (plan §7) — byte-identical counts line — and the
  walkthrough protocol over US-8/S1 (facts display): BLOCKER/MAJOR
  findings fixed on the branch, MINOR become backlog issues.

DISCIPLINE (binding — `docs/agent_dispatch.org` §2 is the law):
- A subagent is killed after ~600s without observable activity: no
  command may run silently for long. Anything expected over ~3 minutes
  runs with the Bash tool's `run_in_background`, polled with short
  checks and useful work between polls; no sleep-loop pollers. Commit
  all landed work BEFORE any wait.
- Every cargo invocation goes through `scripts/memory-gate.sh
  <command>` (full suites only through
  `scripts/run-quality-gates.sh cargo nextest run --workspace`, the
  argument form — never the wrapper bare); never a bare cargo command,
  never `--no-verify`.
- Gate: the pre-commit hooks (automatic) plus
  `scripts/run-quality-gates.sh cargo nextest run --workspace`. No
  coverage trio locally. Never run `cargo mutants`. Never edit
  `scripts/mutation-accepted.txt`.
- Flock deferral (#879): never block on a held gate lock — commit all
  landed work, report "gate deferred: lock held by <holder>", end the
  stage.
- Work only inside the worktree named above, on its branch. THE CWD
  TRAP: every command starts with
  `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-env-lock-presence-2026-12-21 && `.
- Out-of-scope findings become `backlog:` GitHub issues (search first;
  complete label set at filing; report the numbers).

Fix anything you find with its own commit (`fix(app): …` / `test(app):
…`) on the branch; a correct test that found a real bug is never
weakened. Then hand off at PR-open: `git push -u origin
fix/env-lock-presence-2026-12-21`, open the PR to `main` with `gh`
(title `fix(app): the env-lock guard reports the keys the environment
provides (#2147)`, body = summary + the ruling (option 1,
value-regardless presence) + the mechanism (direct figment-provider
introspection via one shared `env_provider()` constructor — cannot
drift from the merge order; the raw-dict walk never decodes, so pins at
default values report and the #1887 collapse class cannot recur) + the
#1887 machinery's retirement (no other caller; per-row disposition) +
test evidence (the RED quotes → GREEN, bite-proof, the UX gate lines,
zero golden bytes) + `Closes #2147`), then STOP — do not watch checks,
do not merge, do not comment on or close issues, do not remove the
worktree; the dispatcher owns the CI watch, the merge-state
verification, the teardown, and the at-merge issue closures.

This is a behaviour-only fix (plan §6 — zero golden bytes): the PR
merges on green; no render review is owed.

## Needs a ruling

**No.** The semantics are given (the operator's 2026-12-21 option-1
ruling on #2147); every design decision here is mechanical fallout of
that ruling plus one producer-shaped fact (the figment provider's own
data). The `web.enabled` inherit-and-light asymmetry raised by the
#1887 review is examined in §1g and answered by the ruling itself (the
badge's ruled meaning is "comes from the environment"; the side-effect
key's edit takes effect, so badging it would be false; the value column
carries the truth) — no question is owed. The other candidate question
— should the badge visually distinguish "equals the file" from
"differs" — is answered by the ruling's shape (one badge, one rule) and
would be a new UX capability requiring its own journey plan and mockup
sheet; recorded as a non-goal (§9.1), not a question.

**Ruling on the accepted corner (2026-12-22, decision 13 on #2221).**
The operator picked "accept and document": the presence producer keeps
its defaults-only, file-less probe, and the corner is stated at the
probe itself (the `section_names_settings` doc comment in
`crates/taskboard-app/src/config.rs`; the chunk's plan is
`.artifacts/plans/2026-12-22-env-lock-presence-limitation-note-plan.md`).
The two alternatives — handing the probe the file's subtree, or a
per-leaf acceptance with a required-fields table — were not taken. One
precision recorded with the ruling: for `ui.window_geometry` and
`ui.alarm_window_placement` the app itself writes the file's table (the
device-local forwarder in `ui_requests.rs`), so a single-leaf variable
shadows that persisted field as well; what goes missing is the badge on
that row, nothing else.
