# [Plan] Chunk 3 — `config facts` (the SC-2 CLI facts twin, #807)

- **Date**: 2026-12-13
- **Kind**: stage-1 chunk plan — TDD-first implementation spec for
  chunk 3 of the CLI read-only twins dispatch
  (`.artifacts/plans/2026-12-07-cli-read-only-twins-dispatch-plan.md`
  §7 + Part II US-4/W-6; accepted 2026-12-12). No code in this commit.
- **Branch**: `feat/cli-twin-config-facts` (this worktree,
  `../taskboard-WT-feat-cli-twin-config-facts`, off `origin/main`
  72fc9053). Chunks 1–2 (`tasks show`, `tasks repeat --preview`)
  already landed on main and are the house-idiom reference
  (`crates/taskboard-app/tests/cli/cli_tasks_show.rs`,
  `tests/cli/cli_repeat.rs`).
- **Origin**: dispatch-plan §3 ledger rows 9–11 (settings.facts_display,
  settings.env_override_display, settings.env_lock_captions — all
  class R, chunk 3); census Settings register
  `docs/ux-surface-census.org` (settings.facts_display row — the
  read-only `SettingsFact` inventory, `crates/taskboard-app/src/ui.rs::settings_facts`;
  settings.env_override_display row — the per-row env-locked badge;
  settings.env_lock_captions row — the Files captions fold). The UX
  journey plan is Part II of the dispatch plan (accepted); this chunk
  implements US-4 exactly: S1 (rows render, exit 0), S2 (env-locked
  flag typed), S3 (`--json` one typed line).
- **Status**: READY FOR STAGE 2 — every question below is resolved
  with a recorded decision; no operator input needed.

## 1. Scope (what chunk 3 delivers)

One new verb, `taskboard config facts`:

- `ConfigCmd::Facts` (`crates/taskboard-app/src/cli.rs`, inside the
  existing `ConfigCmd` enum after `Path`) — **no flags of its own**;
  the global `--json` flag applies (emit lane, Part II US-4/S3).
- The secret-free facts inventory as a **pure, file-authoritative
  read**: it reuses the GUI settings' facts producer
  `settings_facts` (`crates/taskboard-app/src/ui.rs:631`) verbatim —
  one behavior, one implementation, two frontends (the O-5 law) —
  and extends the CLI row projection with the per-key env-locked
  flag computed from the same env truth the settings hand-over
  samples (`AppConfig::env_overridden_keys`, `config.rs:1659`, via
  the `resolve_settings_snapshot` sampling law, `ui.rs:400-414`).
- App-owned projection types in `commands/output.rs`
  (`ConfigFactsView` + `ConfigFactRow`) — never the UI crate's
  `SettingsFact`/`SectionApply` on the wire (the app-owns-the-views
  law, ADR 0009 §output).
- The `config print` posture (`commands/config.rs::print`,
  `config.rs:26-47`): decode-only read, validity travels *in* the
  payload, exit 0 even when the config decodes-but-fails-validation;
  only an undecodable config is a typed failure (exit 1), exactly
  `print`'s refusal class.
- Text lane `render_facts_text` + one JSON line under `--json`.

**Non-goals** (dispatch §7): no write path, no env overrides of its
own, no new facts sources, no `config get`, no census edits (chunk 7
owns `docs/ux-surface-census.org` and #807), no golden changes (CLI
only — a golden diff in this PR is a review finding by definition).

## 2. Decisions (each recorded, none open)

### D1 — the verb surface (decision: flag-less subcommand inside the existing `ConfigCmd`)

```rust
/// Print the read-only deployment facts inventory: one row per
/// read-only config key, each carrying its dotted key, its
/// secret-free effective value, when it applies, and whether the
/// environment pins it. Decodes the config file directly — the same
/// file-authoritative diagnostic posture as `config print`.
Facts,
```

Help-text law (binding for stage 2): the doc comment above is the
clap help — user language only, no issue numbers, no internal
vocabulary (no "SC-2", no "US-4", no "SettingsFact"). No clap
conflicts exist (zero flags); clap usage errors are impossible beyond
the global flag grammar. The word "secret-free" stays in the help
because it is the user-facing guarantee.

### D2 — the projection types (decision: app-owned `ConfigFactsView` + `ConfigFactRow`, apply as a string enum field, env-locked as a typed bool)

```rust
/// The `config facts` payload: the read-only deployment facts
/// inventory plus the same validity diagnosis `config print`
/// reports. Built only from the facts producer's rows — never the
/// raw config — so the payload is secret-free by construction.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct ConfigFactsView {
    /// The resolved config file path, or `None` (defaults only).
    pub config_path: Option<String>,
    /// `false` when the decoded config failed validation.
    pub valid: bool,
    /// The `ConfigError::kind` discriminant when invalid.
    pub invalid_kind: Option<String>,
    /// One row per read-only config key (the GUI settings
    /// inventory's exact same rows).
    pub facts: Vec<ConfigFactRow>,
}

/// One read-only fact row: the dotted key, its secret-free display
/// value, when the value applies, and whether an environment
/// override pins it (the env-locked badge).
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct ConfigFactRow {
    /// The dotted config key (the settings editor's vocabulary).
    pub key: String,
    /// The secret-free display value (presence-only for the one
    /// secret-adjacent key).
    pub value: String,
    /// When the value applies: `"live"` or `"on-restart"`.
    pub apply: ConfigFactApply,
    /// `true` when a `TASKBOARD_*` environment override pins the
    /// key's effective value away from the file layer.
    pub env_locked: bool,
}

/// When a fact's value applies (the settings inventory's two
/// verdicts; the serialization names are the user-facing words).
#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
pub enum ConfigFactApply {
    /// The forwarder-owned subtrees apply as they change.
    #[serde(rename = "live")]
    Live,
    /// Everything else takes effect at the next process boot.
    #[serde(rename = "on-restart")]
    OnRestart,
}
```

Reasons, per field:

- The view mirrors the print payload's diagnosis header
  (`config_path`/`valid`/`invalid_kind`, output.rs:925-937) because
  the dispatch plan's invalid-config posture (§7 chunk 3) is
  `print`'s posture verbatim; US-4/S1's failure column ("an invalid
  config still exits 0 with validity in the payload") is this header.
- `ConfigFactRow` is `SettingsFact` (`requests.rs:386-391`) plus the
  env flag — field names `key`/`value`/`apply` carry over so the JSON
  scripter sees the same vocabulary the GUI inventory speaks.
- `SectionApply` (`requests.rs:344-349`) is a UI-crate type; the wire
  carries the app-owned `ConfigFactApply` string enum instead
  (`"live"`/`"on-restart"` — the words the GUI badge uses). The UI
  type is consumed inside the app crate only.
- `env_locked` is a typed bool on the row (dispatch §3 ledger row 10;
  review trap (d): structural, never caption text).

### D3 — the read path (decision: `config::facts`, decode-only, reuse `settings_facts` verbatim, env truth from the write path)

```rust
/// The facts read: the same decode-only posture as `print` (no
/// validation gate — validity travels in the payload), the GUI
/// settings' facts producer verbatim, and the env-override set
/// sampled over the write path (the settings hand-over's sampling
/// law: env is boot state, sampled once here; a failed env read
/// degrades to the empty set, loud in the log — the facts are a
/// display surface, never a boot gate).
pub fn facts(config_path: Option<std::path::PathBuf>) -> Result<ConfigFactsView, CommandError>
```

Body (single level of abstraction — it orchestrates three named
reads):

1. `let path = AppConfig::config_path(config_path);`
2. `let config = AppConfig::extract_raw(path.as_deref())?;` — the
   `print` precedent (`config.rs:29`): decode + db-path fill, no
   validation gate; a provider failure is the `CommandError::Config`
   kind (exit 1), the chunk's one runtime refusal class.
3. `let invalid_kind = config.validate().err().map(|e| e.kind().to_owned());`
   (`print`'s exact fold, `config.rs:30-33`).
4. Rows: `ui::settings_facts(&config)` — **verbatim, no forked
   producer** (dispatch §4.6; the §7 chunk text: "reuse the
   `settings_facts` producer verbatim, one behavior, one
   implementation"). `settings_facts` is today private
   (`ui.rs:631`); stage 2 widens it to `pub(crate)` — the app crate's
   internal reuse, no API churn beyond the crate.
5. Env truth: `let write_path = AppConfig::write_path(config_path);`
   then
   `AppConfig::env_overridden_keys(Some(&write_path))` — Ok(set) or,
   on Err, `tracing::warn!` + the empty set (the
   `resolve_settings_snapshot` degradation law, `ui.rs:405-412`,
   D1/plan-quoted). The write path is the same path the mutation
   arms' `env_lock_set` samples (`config.rs:1028-1034`) and the
   hand-over samples (`ui.rs:400`) — one env truth, one path rule.
   Each row's `env_locked = env_set.contains(row.key)`.
6. Map `SettingsFact.apply` → `ConfigFactApply` (a two-arm match —
   no `From` impl; the mapping is the projection's job, stated once).

`handle` gains the arm (after `Path`, before `Set`):

```rust
ConfigCmd::Facts => match facts(ctx.config_path.clone()) {
    Ok(view) => {
        emit_to(&mut ctx.io, &view, &render_facts_text(&view));
        0
    }
    Err(err) => report_to(&mut ctx.io, &err),
},
```

and `handle_daemon`'s defensive arm widens to
`ConfigCmd::Print | ConfigCmd::Path | ConfigCmd::Facts` with the
comment updated ("Print/Path/Facts stay `IpcRoute::Local` — the
file-authoritative diagnostics never relay"). Nothing else moves:
`dispatch_line`'s `Command::Config` unreachable arm already covers
the session lane, and the IPC server refuses `Config` pre-dispatch —
both invariants hold unchanged.

### D4 — the routing lane (decision: `Local`, joining the print/path pin — recorded reason)

`route_for_ipc`'s pinned arm
(`commands/mod.rs:2881-2886`, `ConfigCmd::Print | Path` → `Local`)
gains `Facts`:

```rust
| Command::Config {
    cmd: crate::cli::ConfigCmd::Print
        | crate::cli::ConfigCmd::Path
        | crate::cli::ConfigCmd::Facts,
}
```

Reason (the recorded one the dispatch plan §7 demands): `config
facts` is a **file-authoritative diagnostic** — it answers from the
config file on *this* machine, exactly `print`/`path` (journey R-2's
law, the routing comment is the authority). Relaying it to a daemon
would answer from the daemon's env/process state (the env-override
set is boot state of whichever process samples it) — the honest
answer is the local one. The Local pin also keeps the verb
pre-core (no actor graph, no db, no lock — the module's own doc
law, `config.rs:1-4`). The pin is unit-pinned in `commands/mod.rs`'s
route unit tests (`mod.rs:3159-3165` shape): stage 2 adds the Facts
row beside Print/Path.

### D5 — the text lane (decision: print's `key: value` grammar plus the two badges)

`render_facts_text(&ConfigFactsView) -> String`, deterministic lines:

- Header: `config_path: …`, `valid: …` (+ `invalid_kind: …` when
  present) — `render_text`'s exact header grammar (`config.rs:55-64`).
- One line per row: `key = value (apply: on-restart; env-locked)`
  — the badges render only the words the GUI badge uses
  (`env-locked` only when the flag is true; `apply: live` /
  `apply: on-restart` always). Canonical data forms in a render fn
  are the assertable exception (AGENTS §5; `cli_output.rs:123`
  shape) — but the journey tests assert the JSON lane structurally,
  not this text.

### D6 — the redaction rules (decision: secret-free by construction, proven by the known-key set — never by redaction string matching)

What is NEVER printed, and how:

1. **The projection never sees the raw config.** `ConfigFactsView`
   is built only from `settings_facts`'s rows (the producer's own
   contract: `requests.rs:381-391` — "the value is the secret-free
   display string"). The verb has no `config` field, unlike
   `ConfigView` (which carries `AppConfig` and is itself
   documented secret-free by construction). The facts payload's
   type system is the redaction proof: there is no field a
   credential could ride.
2. **The one secret-adjacent key renders presence only**:
   `web.token` → `"true"`/`"false"` (the producer's own comment,
   `ui.rs:678-684`). Passwords/tokens (Nextcloud app passwords, the
   web token, the credential store's contents) appear nowhere —
   they are not in `settings_facts`'s vocabulary at all.
3. **The structural test is a known-key-set test, not string
   matching**: every row's `key` must be a member of the inventory's
   exact 17-key set (below), and the row for `web.token` must carry
   a boolean-word value. We never grep the output for "password" —
   that proves nothing. The set is asserted as data, so a future
   producer row that smuggled a new key fails the test until the
   set is deliberately extended (the review reads the diff).

The 17-key inventory (read from `ui.rs:646-756`, the test's oracle):
`app.mode`, `app.shutdown_timeout_secs`, `storage.db_path`,
`nextcloud.credential_store`, `web.enabled`, `web.bind`,
`web.refresh_secs`, `web.token`, `kiosk.fixed_board`,
`kiosk.rotation`, `ipc.enabled`, `ipc.client_read_timeout_secs`,
`sync.http_connect_timeout_secs`, `sync.http_read_timeout_secs`,
`ui.keymap.overrides`, `ui.stack_widths`, `ui.window_geometry`.

### D7 — set-vs-unset display without leaking (decision: presence words, the producer's own idiom)

The producer already speaks presence for every ambiguous field:
`web.token` → `true`/`false`; `kiosk.fixed_board` → the board uuid
or `unset`; `kiosk.rotation` → `configured`/`absent`;
`ui.window_geometry` → `stored`/`absent`;
`ipc.client_read_timeout_secs` → the seconds or `derived`;
`storage.db_path` → the path or the empty string. The CLI projection
copies these strings verbatim — it introduces **no** new
set/unset vocabulary of its own, so set-vs-unset is shown without
any secret material ever entering the row. An empty-string value
(the unset `db_path`) stays the empty string on the wire; the text
lane renders `key = (unset)` for it — the same word `render_text`
already uses (`config.rs:73`).

### D8 — the typed refusal classes (decision: exactly one, reused)

| Class | Trigger | Exit | Shape |
|---|---|---|---|
| `CommandError::Config` (the `print` class, `mod.rs:169`/`config.rs:26-29`) | the config file cannot be decoded (provider failure) | 1 | the standard `{"error":{"kind":"config-…"}}` envelope via `report_to` |
| — (no refusal) | decodes-but-invalid config | 0 | `valid: false` + `invalid_kind` in the payload |

No new `CommandError` variant, no new error kind string — the
invalid-config leg is not a refusal at all (the print posture:
"validity is reported in the payload, not via the exit code",
`config.rs:1-4`). There are no selector or flag refusals: the verb
takes nothing.

### D9 — the invalid-config posture (decision: exit 0, validity in the payload — the print precedent, dispatch §7's own text)

A config that decodes but fails validation still prints every row
the decoded config yields and exits 0; `valid: false` and the typed
`invalid_kind` discriminant ride the payload. Only an undecodable
file exits 1 (D8). This is dispatch §7 chunk 3's explicit posture
and review trap (c): a nonzero exit on the decodes-but-invalid leg
is a finding.

## 3. Sequencing / TDD order (stage 2 implements in this order)

House lesson carried as a **binding constraint** (both prior chunks
of this round failed the SonarCloud gate, 3% duplicated lines on new
code — do not repeat): every commit is standalone AND green on its
own; tests and their implementation land in the SAME commit
(green-first would need the verb to exist to compile the tests, so
same-commit it is); a deliberately red commit is NOT allowed in the
history — the TDD red-run evidence goes into the commit body.

Stage 2 order within the single implementation commit:

1. **Red run** (before writing the impl): write
   `crates/taskboard-app/tests/cli/cli_config_facts.rs` (§5
   catalogue) plus the route-pin unit row; `scripts/memory-gate.sh
   cargo nextest -p taskboard-app -F 'cli_config_facts'` (compile
   fails or tests fail — either is the red run); capture the
   failing output verbatim for the commit body.
2. **Green**: implement `ConfigCmd::Facts` (cli.rs), the projection
   (output.rs), `config::facts` + the `handle` arm + the widened
   daemon unreachable arm (config.rs), the `pub(crate)` widening of
   `ui::settings_facts` (ui.rs), the routing pin + its unit row
   (mod.rs), `render_facts_text`. Re-run the same targeted nextest —
   green; record both outputs.
3. Whole-suite fast gate:
   `scripts/run-quality-gates.sh cargo nextest run --workspace`
   (background + poll per the long-command discipline; on a
   contended lock with no useful work left: commit, report "gate
   deferred: lock held by <holder>", end the stage).
4. `scripts/ux-coverage.sh .artifacts/plans/2026-12-07-cli-read-only-twins-dispatch-plan.md --gate`
   — W-6 and the US-4 matrix rows must read FOUND/BOUND; the other
   chunks' rows stay MISSING (the stated per-chunk steady state).
5. Bookkeeping: do NOT touch `docs/ux-surface-census.org`, #807, or
   the mutation-twin issue #1842 (chunk 7 owns them).

**Shared-fixture law (binding)**: no helpers copied between test
binaries. `crates/taskboard-app/tests/common/mod.rs` already holds
`booted_app`, `session_pair`, `vec_io`, `one_json_line`,
`error_envelope`, `forbidden_store`, `standalone_config`, `tempdir`,
`set_env`/`remove_env`, and the env/xdg locks
(`common/mod.rs:37-349`) — `cli_config_facts.rs` uses them and adds
only its own local `parse_cli`/`disk_config` shims **if** (and only
if) they are not already common; if a second test binary needs the
same shim this chunk adds, it moves to `common/` in the same commit.
`disk_config` exists locally in `cli_tasks_show.rs` and
`cli_exit_codes.rs` — a third copy is a SonarCloud duplicate: lift
the shared shape into `common::disk_config(dir, db)` **in this
commit** and use it from `cli_config_facts.rs` (refactoring the two
existing copies is out of scope; note the duplication as a backlog
candidate if the gate flags it — do not widen this chunk's diff).

**No rustfmt-vertical tables (binding)**: where a fixture needs a
table of rows (e.g. the expected 17-key inventory), spell it one row
per cell via a small local macro or a `const` array of `&str` — a
hand-formatted multi-column table is a formatting-drift magnet and
a review finding.

**Test environment law (binding)**: the us4_s2 env override uses
`common::set_env`/`remove_env` under the existing env guards
(`common::taskboard_env_lock()`, `common/mod.rs:249`) — never a
bare `std::env::set_var` (parallel-test poisoning); the env var
spelling is the figment `__`-nesting law (`config.rs:4-5`,
`TASKBOARD_APP__MODE` → `app.mode`).

## 4. Fixtures & clock discipline

No clock-dependent assertion exists in this chunk: every fact value
is a config decode (mode words, seconds, presence words). The
fixtures therefore need no captured `now` and no frozen render
clock — the clock-seam law (testing_strategy §6.1) is satisfied
vacuously, and the plan records that so stage 3 does not hunt for a
missing anchor.

Fixtures:

- **Hermetic config**: `common::tempdir()` +
  `common::standalone_config(dir, "facts.db")` mirrored to a real
  `taskboard.toml` (the `disk_config` shape, §3's common-lift
  decision) — the verb is file-authoritative, so the test must write
  a real file, not an injected `AppConfig`.
- **Env pin fixture (us4_s2)**: under `common::taskboard_env_lock()`,
  `common::set_env("TASKBOARD_APP__MODE", "kiosk")`; assert the
  `app.mode` row's `env_locked == true`, and (the honest negative)
  assert at least one unpinned row's `env_locked == false`. Clear
  the env in the guard's drop (S2's escape column).
- **Invalid-config fixture**: write a toml that decodes but fails
  validation (e.g. a `shutdown_timeout_secs` outside the predicate —
  pick one the `ConfigError::kind` discriminants name; stage 2 picks
  the smallest one `AppConfig::validate` refuses and asserts the
  typed `invalid_kind` string is `Some`, never its prose).
- **Undecodable fixture**: a toml whose syntax does not parse →
  exit 1 + `error_envelope` kind assertion (typed class, no text).

## 5. Test catalogue (names fixed by the dispatch plan W-6 cell; plus the chunk's own legs)

File: `crates/taskboard-app/tests/cli/cli_config_facts.rs`
(AGPL-3.0-only SPDX header; the `cli_tasks_show.rs` harness law:
real argv through `Cli::try_parse_from`, structural assertions
only, `dispatch` into `Vec` sinks). The W-6-nominated names are
exact — the ux-coverage gate reads them:

| Test | Journey | One behavior |
|---|---|---|
| `us4_s1_facts_rows_carry_key_value_apply` (`crates/taskboard-app/tests/cli/cli_config_facts.rs::us4_s1_facts_rows_carry_key_value_apply`) | US-4/S1 | the verb over a hermetic standalone config exits 0 and the payload's rows are typed `{key, value, apply, env_locked}` — the header carries `config_path`/`valid: true`; every row key ∈ the D6 17-key inventory set; the `apply` field is `"on-restart"` or `"live"`; no row is `env_locked` without env (S1's render leg is the same payload's text emission — asserted structurally only as "exit 0 + rows present"). |
| `us4_s2_env_overridden_row_carries_the_env_flag` (`crates/taskboard-app/tests/cli/cli_config_facts.rs::us4_s2_env_overridden_row_carries_the_env_flag`) | US-4/S2 | with `TASKBOARD_APP__MODE=kiosk` set, the `app.mode` row's `env_locked` is `true` and the value reads the effective (`"kiosk"`); an unpinned row stays `false`; after the guard drops the flag is gone (the escape column's "clear the env to clear the flag"). |
| `us4_s3_facts_json_is_one_typed_line` (`crates/taskboard-app/tests/cli/cli_config_facts.rs::us4_s3_facts_json_is_one_typed_line`) | US-4/S3 | `--json` emits exactly one stdout line (`common::one_json_line`), parsed as `serde_json::Value` whose `facts` array rows carry the four typed fields; no stderr payload. |

Supplemental legs (same file, same law, chunk-owned names):

| Test | One behavior |
|---|---|
| `us4_s4_facts_are_secret_free_by_construction` | the D6 structural proof: over a config whose `[web] token` is set (a value a naive print would echo), every payload row key ∈ the 17-key set, the `web.token` row's value is the presence word (`"true"`), and no row's value contains the token material — asserted as *set membership + the presence word*, never as a redaction grep. |
| `us4_s5_decodes_but_invalid_config_still_exits_zero` | the D9 leg: decodes-but-invalid fixture → exit 0, `valid == false`, `invalid_kind` is `Some` (the typed discriminant), rows still present. |
| `us4_s6_undecodable_config_refuses_typed` | exit 1 + the `error_envelope` carries a typed kind; no stdout payload. |
| `us4_s7_facts_pins_the_local_lane` | `route_for_ipc(&Command::Config { cmd: ConfigCmd::Facts })` is `IpcRoute::Local` — the D4 pin, asserted as data (the unit-test mirror lives in `commands/mod.rs`'s route unit rows too; this is the integration-side twin so the W-6 journey stays in one file). |

Unweakened suites (dispatch §4.8, chunk-3 scope): the `config
print`/`config path` rows in `tests/cli/cli_exit_codes.rs` and
`tests/cli/cli_ipc.rs` and the route unit rows in
`commands/mod.rs`/`tests/core/dispatch_routing.rs`
(`dispatch_routing.rs:476,494`) must land untouched; a diff hunk in
their assertions is a finding. `cli_tasks_show.rs`, `cli_repeat.rs`,
`cli_tasks_json.rs`, `cli_output.rs` stay green (the landed chunks'
suites).

## 6. Exit-code rows (#1230 table, `tests/cli/cli_exit_codes.rs`)

No new rows are required: the verb introduces no new exit posture —
success receipt 0 (including the decodes-but-invalid leg, which is
`print`'s existing row's posture) and the typed refusal 1 ride
classes the table already carries. The acceptance names the
invalid-config leg as `us4_s5`'s job instead. If stage 2 finds the
table's config family has no decodes-but-invalid row for `print`
itself, that is a pre-existing gap — a `backlog:` issue, not this
chunk's diff.

## 7. Commit sequence (each standalone; stage 2 executes)

1. `feat(cli): the config facts read verb` — everything in §3's
   order 2, plus the full test file of §5, in ONE commit (the
   SonarCloud lesson: tests and implementation land together, the
   commit is green on its own). Commit body carries:
   - the TDD red-run evidence (the captured failing output from §3
     order 1),
   - the fast-gate green line,
   - the ux-coverage verdict lines for W-6 + US-4.
   The pre-commit hook runs the cold workspace clippy through the
   memory gate — set
   `CARGO_TARGET_DIR=/var/tmp/taskboard-target/feat-cli-twin-config-facts`
   (exported automatically by the gate scripts; never
   `--no-verify`), run the commit backgrounded with bounded polls.
2. No second commit is planned. If stage 2's gate run forces a fix,
   it amends commit 1 (never a duplicate-subject fixup — rebase-merge
   hygiene).

## 8. Gates & evidence stage 2 must carry

- `cargo fmt --all -- --check` clean; `cargo clippy --workspace
  --all-targets -- -D warnings` clean (via the gates wrapper / the
  pre-commit hook, never bare).
- `scripts/run-quality-gates.sh cargo nextest run --workspace`
  green (or the flock-deferral report with the holder's name).
- `scripts/ux-coverage.sh <dispatch-plan> --gate`: W-6 FOUND/BOUND
  and the three US-4 matrix rows (settings.facts_display,
  settings.env_override_display, settings.env_lock_captions)
  FOUND; all other chunks' rows MISSING (steady state).
- The report lists: per-gate results, the ux-coverage verdict lines,
  the red-run evidence trail, any deviation with its reason, the
  backlog issue numbers.

## 9. Stage-3 traps (review's functional focus, from dispatch prompt 3.3 + this plan's decisions)

- (a) **Secret-free by construction**: the projection is built only
  from `settings_facts`'s fields — if `facts()` reads any config
  field directly (`config.web.token` etc. outside the producer), it
  is a finding. The wire type must not re-export the UI crate's
  `SettingsFact`/`SectionApply` (app-owns-the-views law).
- (b) **The Local lane**: `route_for_ipc` pins `Facts` with
  Print/Path; an `IpcOrLocal` routing is a finding (the routing
  comment `commands/mod.rs:2881-2886` is the authority), and
  `handle_daemon` must answer Facts with its defensive
  `unreachable!` arm, never a relay implementation.
- (c) **The invalid-config leg exits 0** with `valid`/`invalid_kind`
  in the payload; a nonzero exit there is a finding (the
  `ConfigView` posture). Only undecodable → exit 1.
- (d) **The env-locked flag is structural**: a typed bool tested by
  setting `TASKBOARD_*` env in the fixture (`common::set_env` under
  the env lock), never by matching caption text.
- (e) **The unweakened rows**: cli_exit_codes.rs / cli_ipc.rs config
  rows and the route unit rows untouched.
- (f) **One producer**: `settings_facts` is called verbatim — a
  forked row list in `config.rs` (even a "CLI-shaped" one) is a
  finding (the O-5 law, dispatch §4.6).
- (g) **Code-quality mandate** (dispatch §1): naming, comments state
  constraints not narration, single level of abstraction per body
  (`facts()` orchestrates three named reads; the row mapping is its
  own tiny fn), no dead code, no speculative generality; the
  crate-role boundaries of AGENTS §2 are the SRP line (everything
  here is app-crate presentation; no domain/UI churn beyond the
  `pub(crate)` widening).
- (h) **The SonarCloud lessons are review checkpoints**: no test
  helper duplicated into the new binary (the `disk_config` lift per
  §3), no rustfmt-vertical tables, help texts carry no issue
  numbers or internal vocabulary, every commit standalone-green.

## 10. Risks

- **The env-override fixture's reach**: `env_overridden_keys` diffs
  file-only vs effective decode; if the standalone fixture's toml
  sets `app.mode` itself, the env pin must *differ* from the file
  layer to register. Mitigation: the fixture's toml omits `app.mode`
  (defaults only), so the env alone moves the effective value.
- **Env parallelism**: `TASKBOARD_APP__MODE` is process-global; the
  `common::taskboard_env_lock()` guard serializes. Any new env use
  outside the guard is a finding.
- **`settings_facts` visibility widening**: `pub(crate)` on
  `ui.rs:631` — zero public-API churn; the crate-internal dependency
  direction (commands → ui) already exists (`ui_requests`).
- **Lock contention**: the pre-commit clippy is a cold ~10-min
  build; backgrounded with polls, `CARGO_TARGET_DIR` keyed to the
  branch (survives worktree teardown per AGENTS §8 scheme D).

## 11. Estimated diff size

~370 lines: `cli.rs` +8, `commands/config.rs` +70,
`commands/output.rs` +45, `ui.rs` +2 (visibility + doc word),
`commands/mod.rs` +8 (routing pin + unit row),
`tests/cli/cli_config_facts.rs` +230, `tests/common/mod.rs` +12
(the `disk_config` lift).

## 12. Deviations from the dispatch plan

- **None functional.** The verb, lane, posture, producer reuse, and
  test catalogue follow §7/Prompt 3.1 exactly.
- **Additions beyond the letter** (recorded, not deviations): the
  three supplemental legs (`us4_s4`..`us4_s7`) — the dispatch §7
  acceptance lists `us4_s1..s3` as the floor, and the secret-free
  structural proof + invalid-config leg + lane pin are named in the
  same section's posture sentences; they needed their own named
  tests. The `common::disk_config` lift is the SonarCloud
  no-duplication lesson applied before it can fail again.
- **Line-number drift**: the dispatch plan cites
  `cli.rs:1986-2047`/`mod.rs:2854-2860`/`ui.rs:631` from 5e170d19;
  current symbols read at 72fc9053 sit at `cli.rs:2001`,
  `mod.rs:2881-2886`, `ui.rs:631` (unchanged) — all located by
  symbol, no behavior moved.
