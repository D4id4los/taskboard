# [Plan] The env-override diff's collapsed-table repair (#1887)

**Verdict: PLANNED — a one-function producer fix with two RED-first
test legs.** Shape 1 (the collapsed parent key) reproduces on today's
tree by reading; every citation below is read on this tree at
`origin/main` @ `9fd15b466`. The repair is a depth-guarded explode in
`collect_diffs` — generic over every whole-table-skipped section
(web, ipc, focus, files_sync, export), no per-section list, no
frontend change. Shape 2 **as spelled in the issue is re-scoped**: its
mechanical premise holds but its consequence ("misses the override")
does not — a pin whose value equals the file layer's is, under the
producer's pinned value-diff contract, correctly not a diff; the
presence-vs-deviation semantics question is filed as **#2147**
(`needs-design`), out of this chunk. Zero committed golden bytes
change (grep, §6). One chunk, one PR, behaviour-only, merges on
green. Covering UX gate recorded (§7).

Origin: issue #1887 (filed from the CLI-read-only-twins chunk-3
review); the origin plans
`.artifacts/plans/2026-12-07-cli-read-only-twins-dispatch-plan.md`
(Part II US-4 + W-6) and
`.artifacts/plans/2026-12-13-cli-twin-config-facts-plan.md` (D3, risk
§10). Branch `fix/env-override-diff-2026-12-21`, cut from
`origin/main` @ `9fd15b466`.

---

## 1. Verified premise (read on this tree, `9fd15b466`)

### 1a. The producer (`crates/taskboard-app/src/config.rs`)

- `AppConfig::env_overridden_keys` (`:1670-1675`): file-only decode
  (`extract_file_only`, `:1617-1634` — defaults → the TOML string, no
  env provider) vs effective decode (`extract_raw`, `:1584-1604` —
  defaults → TOML → env), then `diff_keys`.
- The provider chain (`figment()`, `:2383-2388`):
  `Serialized::defaults(AppConfig::default())` → `Toml::file(path)` →
  `Env::prefixed("TASKBOARD_").split("__")` — **env wins over the
  file**, regardless of value.
- `diff_keys` (`:2586-2592`) serializes both sides to serde JSON and
  walks them with `collect_diffs` (`:2597-2622`): objects diff
  key-wise; **anything else that differs is one dotted leaf**
  (`:2616-2621`).
- The whole-table skips on `AppConfig`'s own fields — exactly five,
  grep-verified: `web` (`:159`), `ipc` (`:164`), `focus` (`:176`),
  `files_sync` (`:181`), `export` (`:188`). `kiosk` (`:154-155`),
  `app`, `nextcloud`, `storage`, `sync`, `reminders`, `ui`,
  `preferences` have **no** table-level skip — their tables always
  serialize on both sides, so a collapse can never happen at their
  top-level key.

### 1b. Shape 1 — the collapse (reproduces; trace by reading)

Fixture: a config file **without** `[web]` (the default install —
`DIFF_SEED`, `:2747-2749`, is exactly this), env
`TASKBOARD_APP__MODE=kiosk` + `TASKBOARD_WEB__REFRESH_SECS=15`.

- File side: `WebSection::default()` (`:1027-1036`) → `is_default()`
  (`:1042-1045`) → the whole table skipped (`:159`) → **the JSON has
  no `web` key**.
- Effective side: the env provider contributes the dict
  `web: {refresh_secs: 15}`, so `WebSection` deserializes **inside a
  present table** — `enabled` takes its in-table serde default
  `default_web_enabled()` = **`true`** (`:1000-1004`, `:1048-1050`),
  `refresh_secs` = 15. Not default → the table serializes as
  `{"enabled": true, "refresh_secs": 15}` (bind/refresh/token's
  field-level skips, `:1008-1024`). This is the issue's probe verbatim.
- `collect_diffs` at path `["web"]`: `Null` vs `Object` → the `_` arm
  (`:2616-2621`) inserts the **collapsed parent key `"web"`**.
- Consumers: `locked.contains(fact.key)` — CLI
  `commands/config.rs::fact_row` (`:151`) and the GUI fold
  (`adapter/settings.rs:1283` for facts rows; `:1094` for general
  fields) — check `"web.refresh_secs"`, miss, and the badge reads
  **false despite a live override**. Expected set for the probe is
  `{"app.mode", "web.enabled", "web.refresh_secs"}`; today's actual is
  `{"app.mode", "web"}`.

**The `web.enabled` appearance is correct, not over-reporting.** The
effective `enabled` (`true`) deviates from the file layer's decoded
value (`false` — the absent-table struct default). This is a real,
user-visible deviation: pinning *any* web key via env introduces the
table's presence, whose in-table default turns the dashboard ON. The
badge honestly says so.

### 1c. Shape 2 — as spelled, re-scoped (premise verified, consequence not a defect)

The issue's spelling: `TASKBOARD_WEB__ENABLED=false` over a table-less
file "leaves both sides' JSON without the table — the diff misses the
override entirely".

- **Mechanical premise: TRUE.** File side: struct default → skipped.
  Effective side: env pins `enabled = false` explicitly (overriding
  the in-table serde default `true`, `:1000-1004`), so the struct
  **equals `WebSection::default()`** (`:1027-1036`) → `is_default()`
  (`:1042-1045`) → the whole table skipped (`:159`) → **both sides'
  JSON lack `web`**. Verified by reading.
- **Consequence premise: FALSE under the producer's contract.** The
  set is a **value** diff, pinned by
  `env_overridden_keys_truth_table`'s "Identical values are not a
  diff" row (`:2802-2809`). Here the effective value (`enabled=false`)
  *equals* the file layer's decoded value (`enabled=false` — the
  absent-table default is off, `:1030`). There is no deviation to
  report; the diff honestly reports nothing. The badge is specified as
  "the env-locked badge **where overridden**" (settings-connections UX
  plan US-8/S1) and US-4 AC-1 says "an env-**overridden** key" —
  implemented-and-pinned throughout as *deviates from the file layer*.
  No behavior difference exists between the pin and the pin-less file
  (the dashboard does not spawn either way), so nothing user-visible
  is hidden.
- **The value-deviation twins of shape 2 ARE broken today** — same
  collapse, fixed by the same change:
  - `TASKBOARD_IPC__ENABLED=false` over a table-less file: the file
    layer decodes `ipc.enabled = true` (`IpcSection::Default`,
    `:1123-1130`; the in-table default is also `true`, `:1102-1105`),
    the pin moves it to `false` — a **real deviation** whose diff
    today emits the collapsed `"ipc"` (`effective` ≠ default →
    `{"enabled": false}` serializes; file side skipped). Consumers
    miss `ipc.enabled`.
  - `TASKBOARD_WEB__ENABLED=false` over a file whose `[web]` table is
    non-default (e.g. `enabled = true`): file side serializes
    `{"enabled": true}`, effective side collapses to default and skips
    → `(Object, Null)` at depth 1 → collapsed `"web"` today.
- The genuinely-open question — "is a value-equal pin an override?"
  (badge semantics: *deviates* vs *editing won't take effect*; the
  write-guard hole for value-equal pins on **every** section) — is
  **out of scope** and filed as **#2147** (`needs-design`). The truth
  table's pinned row stays untouched here; this fix must NOT change
  value-equal-pin semantics for any section (coherence).

### 1d. The consumers — all inherit the producer fix, zero frontend change

| Consumer | Site | Check |
|---|---|---|
| CLI `config facts` row flag | `commands/config.rs::fact_row` `:151` | `locked.contains(fact.key)` |
| CLI `config set` env guard | `commands/config.rs::set_with_locked` `:761` (the `unset`/`batch`/roam arms re-check at `:872`, `:915`, `:1006`, `:1250`, `:1286`) | `locked.contains(key)` → typed `EnvLocked` refusal |
| GUI facts-row badges | `adapter/settings.rs:1283` | `env_overridden.contains(fact.key)` |
| GUI general-field badges | `adapter/settings.rs:1094` (theme/scale `:912-916`, reminders `:1241`/`:1255`, focus `:1262-1272`) | `contains(gf.key())` |
| GUI write-refusal guard | `ui_requests.rs:995`, `:1283` | same set |
| GUI Files-card pin bits | `presentation.rs:278-286` | `contains("files_sync.enabled" / "files_sync.anchor")` |

The facts vocabulary's web/ipc spellings (`ui.rs::settings_facts`,
`:1008-1056`): `web.enabled`, `web.bind`, `web.refresh_secs`,
`web.token`, `ipc.enabled`, `ipc.client_read_timeout_secs` — dotted
lowercase leaves, **exactly the diff's spelling** (`collect_diffs`
joins the serde JSON keys verbatim). The GUI carries the same 17-row
inventory (`INVENTORY_KEYS`, `tests/cli/cli_config_facts.rs:28-46`;
the GUI folds it at `settings.rs:1275-1286`). A fix yielding the right
leaf in the wrong spelling is impossible here: one producer, one
vocabulary.

**Focus and files_sync are the same bug class, GUI-side:**
`TASKBOARD_FOCUS__WORK_MINS=30` over a table-less file collapses to
`"focus"` today (the GUI's focus badges at `settings.rs:1199-1226`
miss); `TASKBOARD_FILES_SYNC__ENABLED=true` collapses to
`"files_sync"` (the Files card's pin bits miss). The depth-guarded
explode is generic — they inherit without their own tests (one
behavior, one test; the truth table pins the class, the CLI pin pins
the routing).

### 1e. Routing pins that already exist

- **GUI**: `tests/journeys/settings_general_and_focus_journeys.rs`
  injects `env_overridden` directly (`:844-845`, `:453`, `:900`,
  `:991` — the UI crate has no producer; `settings_snapshot_from_config`
  hands the set over empty and `resolve_settings_snapshot` fills it,
  `ui.rs:415-422`) and asserts the fold maps membership → badge
  (`:857-859`, `:465`). The fold's routing is pinned GREEN before and
  after — the GUI never had the bug; the set did. **No new GUI test.**
- **CLI**: `us4_s2_env_overridden_row_carries_the_env_flag`
  (`tests/cli/cli_config_facts.rs:159-207`) pins app.mode +
  sync.http_connect flags through the real in-process dispatch — and
  its doc comment (`:153-157`) **documents this very bug** ("a section
  whose whole table skips at its default (`web`/`ipc`) diffs as the
  collapsed parent key … (#1887)"), deliberately riding `[sync]`
  instead. Stage 2 adds the web leg and rewords that stale premise
  (§3 leg 2; the us4_s2 assertions themselves stay untouched).

## 2. The fix (exact production change) and why this shape

### 2a. The depth-guarded explode (`config.rs::collect_diffs`, `:2616-2621`)

In the `_` arm, when the mismatch is `(Object, Null)` or
`(Null, Object)` **at exactly depth 1** (`path.len() == 1`), re-recurse
with the Null side replaced by an empty JSON object, so the present
side's serialized leaves register under the section prefix:

```rust
_ => {
    if left != right {
        // The whole-table-skipped sections' collapse (#1887): the
        // absent-table default's `skip_serializing_if` omits the
        // table outright, so a section at its default on one side
        // diffs as the collapsed parent key ("web"), which no
        // per-key consumer contains-matches. Whole-table skips
        // exist only on `AppConfig`'s own fields, so a depth-1
        // (object, absent) mismatch is exactly that class: re-diff
        // against an empty object so the present side's serialized
        // leaves register per key. Deeper collapses (`kiosk.rotation`,
        // `ui.stack_widths`, `ui.window_geometry`,
        // `ui.keymap.overrides`, `sync.connectors`) are themselves
        // the fact keys — whole leaves, never exploded. Sound
        // because every field of every table-skipped section skips
        // exactly at its struct-default value (verified field-wise
        // in the 2026-12-21 plan §2b), so a serialized leaf is
        // exactly a deviation from the absent side's default.
        match (left, right) {
            (serde_json::Value::Object(_), serde_json::Value::Null)
            | (serde_json::Value::Null, serde_json::Value::Object(_))
                if path.len() == 1 =>
            {
                let empty = serde_json::Value::Object(serde_json::Map::new());
                collect_diffs(
                    if left.is_null() { &empty } else { left },
                    if right.is_null() { &empty } else { right },
                    path,
                    keys,
                );
            }
            _ => {
                keys.insert(path.join("."));
            }
        }
    }
}
```

Invariants stage 2 must preserve:

1. **Depth 1 only.** The depth guard is load-bearing: without it, the
   deeper (Null, Object) collapses shatter into
   `kiosk.rotation.modes` / `ui.stack_widths.<uuid>` /
   `ui.window_geometry.x` — keys no fact row contains-matches, a
   regression worse than the bug. At depth ≥ 2 the whole-leaf rule
   stands.
2. **Recursion, not a leaf loop** — the object arm's own logic
   enumerates the present side; a future nested-struct field inside a
   skipped section then degrades to a depth-2 whole leaf, the same
   rule `sync.connectors` rides today (documented at `:2583-2585`),
   not a new policy.
3. **No ordering or dedup change** — the `BTreeSet` stands.
4. **`diff_keys` stays pure over the two decodes** — no new inputs.

### 2b. Why explode and not the typed field-wise diff (alternatives evaluated)

1. **Typed field-wise diff over `AppConfig`** (the issue's or-branch):
   a hand-rolled comparison over ~60 fields plus nested keymap/map/
   geometry subtrees, re-implementing serde's skip logic as a second
   source of truth that drifts on every new field, and still needing
   the whole-leaf rule for `sync.connectors`/`ui.stack_widths`/
   `kiosk.rotation`. Rejected: two definitions of "what differs".
2. **Blanket explode of every (Null, Object)**: breaks §2a invariant 1
   (the depth-2/3 fact keys). Rejected.
3. **A hand-listed table-skipped-section name list** feeding a
   per-section fix: drifts silently when a seventh section gains a
   table-level skip. Rejected — the depth-1 rule needs no list
   because table-level skips exist only on `AppConfig`'s own fields
   (grep-verified, §1a); a future seventh skipped section is covered
   automatically.
4. **Frontend-side fallback** (contains(prefix) matching in
   `fact_row`/the GUI fold): forks the semantics the issue itself
   forbids ("a CLI-only fix would fork the semantics") and leaves the
   write guards broken. Rejected.

**Soundness of the explode's key property** — "a serialized leaf of
the present side is exactly a deviation from the absent side" —
verified field-wise by reading: for every field of all five
table-skipped sections, the field-level skip predicate is exactly
"value == struct-default value": web `enabled` skips at `false`
(= struct default, `:1000-1004` + `:1030` + `:1061-1064`), `bind` at
`DEFAULT_WEB_BIND` (`:1066-1068`), `refresh_secs` at
`DEFAULT_WEB_REFRESH_SECS` (`:1070-1073`), `token` at `None`; ipc
`enabled` skips at `true` (= struct default `:1126`, `:1147-1150`),
`client_read_timeout_secs` at `None`; focus — all six predicates at
struct defaults (`:226-264`, `:311-335`); files_sync — `enabled` at
`false`, `poll_secs`/`anchor` at `None` (`:353-369`); export —
`pdf_dir`/`pdf_layout` at `None`, `open_after_export` at `true`
(`:391-404`). Hence, with the absent side at the struct default
(the only way its table is skipped), each serialized leaf of the
present side deviates and each skipped field does not. No
over-report, no under-report.

### 2c. Design-ruling verdict

**Pure bug fix under existing law — no ruling needed for this chunk.**
The value-diff contract is pinned (`:2802-2809`) and specified
(US-4 AC-1, US-8/S1); the collapse is its granularity defect; the
explode restores per-key granularity without changing any reported
key's meaning. The genuinely open semantics question (value-equal
pins) is **#2147**, filed with `needs-design` — the dispatcher relabels
and asks there, not here.

## 3. The TDD shape (legs RED first, on the unfixed tree)

**Leg 1 — the truth table gains the collapse rows**
(`config.rs::env_overridden_keys_truth_table`, `:2773-2830`; the
existing fixtures `DIFF_SEED`/`file_only()`/`effective_with(env)` at
`:2747-2771` already give the web-less/ipc-less file — no new fixture
for these three rows):

- Row (a) — **RED**: env `{web: {refresh_secs: 15}}` →
  `assert_eq!(keys, ["web.enabled", "web.refresh_secs"]…collect())`.
  Today's actual: `{"web"}` (the collapse). Predicted failure text:
  `left: {"web"} · right: {"web.enabled", "web.refresh_secs"}`.
- Row (b) — **RED**: env `{ipc: {enabled: false}}` →
  `assert_eq!(keys, ["ipc.enabled"]…collect())`. Today's actual:
  `{"ipc"}`. (This is shape 2's value-deviation twin — the file layer
  decodes `ipc.enabled = true`.)
- Row (c) — **GREEN by design, the contract row**: env
  `{web: {enabled: false}}` over the table-less seed →
  `assert!(keys.is_empty(), …)` — a pin whose value equals the file
  layer's is not a diff (the `:2802-2809` contract, now pinned for the
  collapsed class too; this is the desired semantics, not a
  limitation pin — no `_currently_pins_` name).

**Leg 1b — the mirror sibling** (new test beside the truth table,
`config.rs` tests module):

```rust
/// A pin that returns a whole-table-skipped section to its default,
/// over a file whose table is non-default, reports the FILE side's
/// deviating leaves — the (present, absent) mirror of the truth
/// table's collapse rows (#1887).
#[test]
fn a_pin_back_to_the_default_reports_the_file_side_leaves() {
    let seed = format!("{DIFF_SEED}[web]\nenabled = true\n");
    let file = AppConfig::decode_file_only_str(&seed).expect("the file decodes");
    let mut env = Dict::new();
    env.insert("web".into(), Dict::from([("enabled".into(), false.into())]).into());
    let mut effective: AppConfig =
        Figment::from(Serialized::defaults(AppConfig::default()))
            .merge(Toml::string(&seed))
            .merge(Serialized::defaults(env))
            .extract()
            .expect("the injected chain decodes");
    if effective.storage.db_path.is_none() {
        effective.storage.db_path = default_db_path();
    }
    let keys = diff_keys(&file, &effective);
    assert_eq!(
        keys,
        ["web.enabled".to_owned()].into_iter().collect::<BTreeSet<_>>()
    );
}
```

RED today: actual `{"web"}`. (Stage 2 may instead generalize
`file_only()`/`effective_with()` to take the seed with thin wrappers
keeping existing call sites — either spelling, same assertions.)

**Leg 2 — the CLI routing pin**
(`tests/cli/cli_config_facts.rs`, next free suffix s8; the file's
harness — `run_facts`/`facts_of`/`row_of`, `:51-85`, and
`EnvOverride`/`taskboard_env_lock` from `tests/common/mod.rs:219`/
`:249`; `disk_config`'s fixture toml is `[storage]`-only
(`common/mod.rs:369-376`), i.e. table-less):

```rust
/// US-4/S8 (#1887): a pin on a whole-table-skipped section's key
/// registers PER KEY — the `web.refresh_secs` row carries the flag
/// (and the `web.enabled` deviation the table-presence artifact
/// honestly reports), where the collapsed parent key used to hide
/// both.
#[tokio::test]
async fn us4_s8_a_web_pin_registers_per_key_on_a_tableless_section() {
    let _env = taskboard_env_lock();
    let dir = tempdir();
    let (_config, config_path) = disk_config(dir.path(), "us4s8.db");
    let pinned;
    {
        let _web = EnvOverride::set("TASKBOARD_WEB__REFRESH_SECS", "15");
        let (code, out, _err) = run_facts(&config_path).await;
        assert_eq!(code, 0);
        pinned = facts_of(&out);
    }
    let refresh = row_of(&pinned, "web.refresh_secs");
    assert_eq!(refresh["env_locked"], true, "the pin registers per key");
    assert_eq!(refresh["value"], "15", "the effective value");
    let enabled = row_of(&pinned, "web.enabled");
    assert_eq!(
        enabled["env_locked"], true,
        "the table-presence deviation is honest too"
    );
    assert_eq!(enabled["value"], "true", "the in-table default applied");
    // The pin dropped: the flags clear (the escape column).
    let (code, out, _err) = run_facts(&config_path).await;
    assert_eq!(code, 0);
    let cleared = facts_of(&out);
    assert_eq!(row_of(&cleared, "web.refresh_secs")["env_locked"], false);
    assert_eq!(row_of(&cleared, "web.enabled")["env_locked"], false);
}
```

RED today: both pinned-run assertions fail (`env_locked` reads
`false`). Also in leg 2: **reword `us4_s2`'s doc comment**
(`:147-157`) — the "deliberately rides the `[sync]` table … the
shared env truth's granularity, not this projection's (#1887)"
premise is stale after the fix; state the collapse is fixed and the
sync pin now just adds a second section. **The us4_s2 assertions
themselves stay untouched** (nothing is weakened).

**Stage 2 measures the RED itself** (this planning stage runs no
cargo): the predictions above are trace-derived, not measured; the
landed RED quotes are stage 2's evidence. If leg 1 row (a) or leg 2
passes on the unfixed tree, STOP — the defect is fixed upstream;
report instead of changing anything.

**Bite-proof**: revert the explode arm (back to `keys.insert`), watch
both legs go RED again, restore.

**Order of landing**: legs first (RED), then §2a's arm, then GREEN,
then the us4_s2 comment reword rides the same commit.

## 4. Files touched (the entire allowed diff)

1. `crates/taskboard-app/src/config.rs` — the §2a arm + the §3 leg-1
   rows + the §3 leg-1b sibling (and, if chosen, the seed-taking
   helper generalization). Nothing else: no serde-attr change, no
   `validate` change, no new public API.
2. `crates/taskboard-app/tests/cli/cli_config_facts.rs` — the §3
   leg-2 test + the `us4_s2` doc-comment reword. Nothing else.

~80 lines. **Commit shape**: exactly ONE green commit

```
fix(app): the env-override diff explodes collapsed-table sections into per-key leaves (#1887)
```

with a body stating: the depth-guarded explode is generic over all
five table-skipped sections (web/ipc/focus/files_sync/export); shape
2-as-spelled re-scoped (value-equal pins are the pinned contract;
#2147 owns the semantics question); both legs RED→GREEN; zero golden
bytes. PR body carries `Closes #1887` and references #2147 as the
filed follow-up.

## 5. Mutation accept-list

`grep -n 'taskboard-app/src/config.rs\|taskboard-app/src/commands/config.rs\|adapter/settings.rs' scripts/mutation-accepted.txt`
→ **no matches** (the file's 290 lines contain no `config` row at
all, grep-verified). The accept list pins **zero coordinates** in any
file this chunk touches: 0 shifts, 0 additions, 0 removals for the
dispatcher to carry. (Per the 2026-12-16 operator ruling, stage 2/3
never run `cargo mutants` and never edit `scripts/mutation-accepted.txt`;
this section is the hand-off note for a future dedicated mutation
chunk.)

## 6. Golden ledger — MEASURED by grep, not argued

`grep -rn 'TASKBOARD_WEB__\|TASKBOARD_IPC__\|TASKBOARD_FOCUS__\|TASKBOARD_FILES_SYNC__\|TASKBOARD_EXPORT__' crates/taskboard-ui-slint/tests/`
→ **empty**. The settings journeys seed `env_overridden` only with
`reminders.tick_secs` / `ui.theme` / `ui.scale` / `focus.*`
(`settings_general_and_focus_journeys.rs:453`, `:900`, `:991`,
`:844-845`) or the empty set (`:90`) — never a web/ipc facts key —
and the fold lights badges from the injected set, which this chunk
does not touch. No committed golden captures any collapsed-section
badge state; the CLI has no golden lane over `config facts`.

**Merge class: behaviour-only — merges on green.** No golden,
sidecar, or manifest byte changes; no render review owed.

## 7. UX coverage

A display-correctness fix adds no verb, badge, view, or setting — no
new UX journey plan is needed; the badge's covering journey plan is
`.artifacts/plans/2026-11-14-settings-connections-ux-plan.md`
(`settings.env_override_display` US-8; the CLI twin US-4 in the
2026-12-07 dispatch plan). Planning-time gate, run on this tree:

```
scripts/ux-coverage.sh .artifacts/plans/2026-11-14-settings-connections-ux-plan.md --gate
→ checks: 73, FOUND: 55, MISSING: 1, AMBIGUOUS: 0, BOUND: 17,
  INVENTORY-MISS: 0, WAIVED: 0, UNNOMINATED: 0 — exit 1
```

The one MISSING (`W-8 no-commands reason`) is the covering plan's own
recorded steady state, unrelated to this chunk. Stage 2 re-runs the
gate as its self-check and stage 3 re-runs it plus the walkthrough
protocol over US-8/S1 (the facts display) — the line must stay
byte-identical (this chunk adds no journey step). BLOCKER/MAJOR
findings fixed on the branch; MINOR become backlog issues.

## 8. Risks (stage 2 verifies each)

1. **Figment env coercion**: the real `Env` provider yields strings
   ("15", "false") that figment coerces at extract — leg 2 exercises
   that real path; leg 1 injects typed values through
   `Serialized::defaults(env)` (the house deterministic rule,
   `:2751-2754`), avoiding process env (edition-2024 `set_var` is
   unsafe; the crate forbids `unsafe`). Both layers covered without
   duplicating a row.
2. **The env lock**: leg 2 holds `taskboard_env_lock()` for the whole
   test and `EnvOverride` inside it (the `us4_s2` recipe verbatim).
   Any env use outside the guard is a finding.
3. **Over-reporting review trap**: `web.enabled` joining the set for a
   refresh-only pin is CORRECT (§1b — the in-table default is a real
   deviation). A reviewer flagging it should be pointed at §2b's
   field-wise soundness table; the truth-table row asserts the exact
   two-key set so the semantics cannot drift silently.
4. **The depth guard**: the trap that turns this fix into a worse bug
   is dropping `path.len() == 1` (shattering `kiosk.rotation`,
   `ui.stack_widths`, `ui.window_geometry`, `ui.keymap.overrides` —
   §2a invariant 1). Stage 3 verifies the guard by reading the diff
   and by the untouched-suite green.
5. **Known-flake rule**: comment-and-re-run, never change the test
   (the watchlist labels' law). None known in the touched filters
   today; if one appears, follow the law.
6. **Line drift**: all `file:line` citations are from `9fd15b466`;
   stage 2 locates by symbol when the tree has moved (the 2026-12-13
   plan §12 precedent).

## 9. Out of scope / traps (stage 2 and stage 3 verify each)

1. **No semantics change**: a value-equal pin still produces no diff
   (row (c) pins it). Any urge to "also fix" value-equal pins goes to
   #2147 — do not fold it in.
2. **No frontend edit**: `commands/config.rs`, `adapter/settings.rs`,
   `presentation.rs`, `ui.rs`, `requests.rs`, and every `.slint` file
   are outside the allowed diff (§4). The badges inherit.
3. **No serde-attr change**: the five `skip_serializing_if`s and every
   field-level skip stay byte-identical (they are the write path's
   byte-stability contract).
4. **No accept-list edit, no `cargo mutants`, no coverage trio
   locally, never `--no-verify`, never a bare `cargo` command.**
5. **Snapshot before throwaway edits**: the bite-proof (§3) reverts
   cleanly — check `git status --short` before the throwaway, restore
   byte-identically, never commit a throwaway state.
6. **One commit** (§4) — no WIP noise; the subject's `(#1887)` closes
   the issue at merge.

## Stage-2 prompt (paste-ready)

You are the stage-2 IMPLEMENTATION agent for ONE issue chunk in the
taskboard repo (D4id4los/taskboard): GitHub issue #1887 "backlog: the
env-override diff collapses whole-table-skipped sections — web/ipc
rows under-report the env-locked flag". Plan first:
`/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-env-override-diff-2026-12-21/.artifacts/plans/2026-12-21-env-override-diff-plan.md`
— read it, the issue WITH its comments (`gh issue view 1887
--comments`), and `AGENTS.md` before writing code. The plan is
normative; deviate only with a reason recorded in your final report.

Worktree (created for you — never create, move, lock or delete it;
never run `scripts/worktree-doctor.sh`):
`/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-env-override-diff-2026-12-21`,
branch `fix/env-override-diff-2026-12-21` (cut from `origin/main` @
`9fd15b466`; the plan commit is already on it). FIRST: `git fetch
origin --prune` and rebase the branch onto the fetched `origin/main`
if it has moved. The scheme-D branch target dir
`/var/tmp/taskboard-target/fix-env-override-diff-2026-12-21` may be
warm from the planner's commit; every cargo invocation below routes
through the memory gate, which exports `CARGO_TARGET_DIR` for you —
never set it yourself.

THE CWD TRAP: the shell tool resets its working directory between
commands. EVERY command starts with
`cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-env-override-diff-2026-12-21 && `.
Read files by absolute path under the worktree.

Implement exactly the plan, TDD order:
1. The legs: the three truth-table rows (a)(b)(c) in
   `env_overridden_keys_truth_table`, the sibling
   `a_pin_back_to_the_default_reports_the_file_side_leaves` (plan §3
   — full bodies to paste), and
   `us4_s8_a_web_pin_registers_per_key_on_a_tableless_section` in
   `tests/cli/cli_config_facts.rs`.
2. RED (nextest spelling: binary selectors separate, test-name
   filters together in ONE `-E`):
   `scripts/memory-gate.sh cargo nextest run -p taskboard-app -E 'test(env_overridden_keys_truth_table) | test(a_pin_back_to_the_default_reports_the_file_side_leaves)'`
   must FAIL at rows (a)/(b) and the sibling (the plan's predicted
   failure shapes are trace-derived — quote the ACTUAL assertion
   blocks), and
   `scripts/memory-gate.sh cargo nextest run -p taskboard-app --test cli_tasks us4_s8_a_web_pin_registers_per_key_on_a_tableless_section`
   must FAIL at the pinned-run flag assertions. Row (c) passing is
   EXPECTED (the contract row). If (a) or the CLI pin passes on the
   unfixed tree, STOP — the defect is fixed upstream; report instead
   of changing anything.
3. The fix: the §2a depth-guarded explode arm in
   `crates/taskboard-app/src/config.rs::collect_diffs` (plan §2a
   shape + comment; invariants 1-4 binding). Nothing else in
   production code.
4. GREEN: both runs pass. Bite-proof (plan §3): check
   `git status --short` is clean, revert the arm to
   `keys.insert(path.join("."))`, watch both runs go RED again,
   restore byte-identically — throwaway edits are never committed.
5. Reword `us4_s2`'s doc comment (`tests/cli/cli_config_facts.rs`
   :147-157 region) per plan §3 leg 2; the us4_s2 assertions stay
   untouched.
6. UX gate (plan §7):
   `scripts/ux-coverage.sh .artifacts/plans/2026-11-14-settings-connections-ux-plan.md --gate`
   — the counts line must be byte-identical to the plan's (exit 1 is
   the recorded steady state).
7. Full gate:
   `scripts/run-quality-gates.sh cargo nextest run --workspace`
   (~4-6 min warm; background + poll).
8. Commit exactly ONE green commit (plan §4 subject + body; never
   `--no-verify`; the pre-commit clippy runs through the gate — that
   wait is expected).

Traps (plan §9 — all binding): no semantics change for value-equal
pins (#2147 owns that); no frontend edit (the allowed diff is TWO
files: `config.rs` + `tests/cli/cli_config_facts.rs`); no
serde-attr change; the depth guard stays; never edit
`scripts/mutation-accepted.txt`; never run `cargo mutants` (not even
`--list` beyond accept-list coordinates); never the coverage trio
locally.

DISCIPLINE (binding — `docs/agent_dispatch.org` §2 is the law):
- A subagent is killed after ~600s without observable activity: no
  command may run silently for long. Anything expected over ~3
  minutes runs with the Bash tool's `run_in_background`, polled with
  short checks and useful work between polls; no sleep-loop pollers.
  Commit all landed work BEFORE any wait.
- Every cargo invocation goes through `scripts/memory-gate.sh
  <command>` (full suites only through
  `scripts/run-quality-gates.sh cargo nextest run --workspace`, the
  argument form — never the wrapper bare, whose default block runs
  the coverage trio); never a bare cargo command, never `--no-verify`.
- Gate: the pre-commit hooks (automatic) plus
  `scripts/run-quality-gates.sh cargo nextest run --workspace`. No
  coverage trio locally (`cargo llvm-cov …` is CI's oracle). Never
  run `cargo mutants` — mutation testing is dedicated-chunk work only.
- Flock deferral (#879): when the gate lock is contended and no other
  useful work remains, never block — commit all landed work, report
  "gate deferred: lock held by <holder>", and end the stage; the
  dispatcher runs the gate.
- Work only inside the worktree named above, on its branch.
- Out-of-scope findings become `backlog:` GitHub issues in
  `D4id4los/taskboard` the moment they are found (search first: `gh
  issue list --repo D4id4los/taskboard --state open --search
  "<terms>"`; comment on the existing issue instead of duplicating).
  Every NEW issue gets, AT FILING TIME, the complete uniform label
  set (AGENTS.md §7): `backlog` + one or more category labels + one
  `p1`/`p2`/`p3` + one `effort:*` + one `scope:*`; title prefixed
  `backlog:`; body a summary plus a permalink to the originating
  plan. Use existing labels only; never act on another repository.
  Report the issue numbers.

Self-checks before handoff: the full gate; the actual RED quotes for
rows (a)/(b)/the sibling and the CLI pin; the GREEN summaries; the
bite-proof; the UX gate line. Report: commit sha, the RED output
quotes, per-gate results, any deviation and why. Do NOT push, do NOT
open a PR, do NOT remove the worktree.

## Stage-3 prompt (paste-ready)

You are the stage-3 REVIEW agent for ONE issue chunk in the taskboard
repo (D4id4los/taskboard): issue #1887. Review the landed work on
branch `fix/env-override-diff-2026-12-21` in worktree
`/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-env-override-diff-2026-12-21`
against the plan
`/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-env-override-diff-2026-12-21/.artifacts/plans/2026-12-21-env-override-diff-plan.md`
(read the plan, the issue with its comments, and `AGENTS.md` first).
FIRST: `git fetch origin --prune` and rebase the branch onto the
fetched `origin/main` if it has moved, then review the full diff
`git diff origin/main...HEAD`.

Chunk-specific traps to verify explicitly (plan §9):
- The diff is EXACTLY two files: `crates/taskboard-app/src/config.rs`
  (the §2a arm in `collect_diffs` + the truth-table rows + the
  sibling test) and `crates/taskboard-app/tests/cli/cli_config_facts.rs`
  (the s8 test + the us4_s2 doc-comment reword). No frontend file, no
  `.slint` file, no serde-attr change, no `Cargo.toml` change.
- The explode arm: the depth guard `path.len() == 1` present (§2a
  invariant 1 — without it `kiosk.rotation`/`ui.stack_widths`/
  `ui.window_geometry`/`ui.keymap.overrides` shatter; verify by
  reading and by the suite's green); recursion reuses the object arm;
  the `BTreeSet` ordering untouched; `diff_keys` still pure.
- Row (c) pins the value-equal contract (empty set for a pin equal to
  the file value) — its presence is REQUIRED; a stage-2 "fix" that
  reports value-equal pins is a semantics violation (#2147 owns that
  ruling).
- No accept-list edit (`git diff origin/main...HEAD --
  scripts/mutation-accepted.txt` empty); no mutants run (no
  mutants.out artifacts); the stage-2 report carries actual RED
  quotes for rows (a)/(b)/the sibling and the CLI pin.
- Re-run the UX gate (plan §7) — byte-identical counts line — and the
  walkthrough protocol over US-8/S1 (facts display): BLOCKER/MAJOR
  findings fixed on the branch, MINOR become backlog issues.

DISCIPLINE (binding — `docs/agent_dispatch.org` §2 is the law):
- A subagent is killed after ~600s without observable activity: no
  command may run silently for long. Anything expected over ~3
  minutes runs with the Bash tool's `run_in_background`, polled with
  short checks and useful work between polls; no sleep-loop pollers.
  Commit all landed work BEFORE any wait.
- Every cargo invocation goes through `scripts/memory-gate.sh
  <command>` (full suites only through
  `scripts/run-quality-gates.sh cargo nextest run --workspace`, the
  argument form — never the wrapper bare); never a bare cargo
  command, never `--no-verify`.
- Gate: the pre-commit hooks (automatic) plus
  `scripts/run-quality-gates.sh cargo nextest run --workspace`. No
  coverage trio locally. Never run `cargo mutants`. Never edit
  `scripts/mutation-accepted.txt`.
- Flock deferral (#879): never block on a held gate lock — commit all
  landed work, report "gate deferred: lock held by <holder>", end the
  stage.
- Work only inside the worktree named above, on its branch. THE CWD
  TRAP: every command starts with
  `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-env-override-diff-2026-12-21 && `.
- Out-of-scope findings become `backlog:` GitHub issues (search
  first; complete label set at filing; report the numbers).

Fix anything you find with its own commit (`fix(app): …` / `test(app):
…`) on the branch; a correct test that found a real bug is never
weakened. Then hand off at PR-open: `git push -u origin
fix/env-override-diff-2026-12-21`, open the PR to `main` with `gh`
(title `fix(app): the env-override diff explodes collapsed-table
sections into per-key leaves (#1887)`, body = summary + the mechanism
(the absent-table default's whole-table `skip_serializing_if` makes a
deviating pin diff as the collapsed parent key; the depth-guarded
explode registers the present side's serialized leaves per key —
generic over web/ipc/focus/files_sync/export; shape 2-as-spelled was
a value-equal pin, correctly not a diff under the pinned contract —
re-scoped, semantics question filed as #2147) + test evidence (the
RED quotes → GREEN, bite-proof, the UX gate line, zero golden bytes)
+ `Closes #1887`), then STOP — do not watch checks, do not merge, do
not comment on or close issues, do not remove the worktree; the
dispatcher owns the CI watch, the merge-state verification, the
teardown, and the at-merge issue closures.

This is a behaviour-only fix (plan §6 — zero golden bytes): the PR
merges on green; no render review is owed.

## Needs a ruling

**No.** The collapse is a clear bug with an obvious fix under the
pinned value-diff contract; shape 2-as-spelled is re-scoped by
evidence (§1c), not by invention. The genuinely open semantics
question — is a value-equal env pin an override (badge semantics,
write-guard reach) — is filed as **#2147** with `needs-design`; the
dispatcher relabels and asks there if and when it is scheduled. This
chunk must not preempt that ruling (row (c) pins today's contract).
