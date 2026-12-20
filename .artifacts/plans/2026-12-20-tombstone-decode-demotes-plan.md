# Tombstone Decode Arms Demote (Not Panic) on a Clockless Row — Implementation Plan (#1955)

- **Date:** 2026-12-20
- **Branch:** `fix/domain-tombstone-decode-demotes`
- **Worktree:**
  `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-domain-tombstone-decode-demotes`
- **Issues:** `#1955` (closes it at merge); supervision fallout filed as
  `#2053` (out of scope here, see §10)
- **Ruling:** none required — the fix shape is settled by the issue's own
  suggested direction (get-or-null on the clock leg), which is verbatim
  the file's already-dominant decode idiom (§2), and the demote outcome is
  forced by the type law (no modeled clockless tombstone exists, §2.3).
- **UX Journey Plan:** exempt — pure domain/sync internals with no
  surface delta (`docs/ux_planning.org:36-38`: "Pure engine/storage/sync
  internals with no surface delta are exempt"). No verb, badge, view, or
  setting changes; the wire vocabulary, section keys, and
  `APPDATA_FORMAT` are untouched.
- **Worktree HEAD at planning:** `d95fba2e4` (= `origin/main` as
  dispatched by the dispatcher).
- **Origin:** the chunk-3 stage report on `feat/sync-habit-move-wire`
  (W-1), plan
  `.artifacts/plans/2026-12-14-habit-board-move-chunk3-wire-plan.md`; the
  stage-3 verification comment on #1955 (2026-12-15) binding the blast
  radius and the "lane keeps folding" expectation.

---

## 1. Scope

Exactly the #1955 defect: five row-record `deserialize_verbatim` tombstone
arms in `crates/taskboard-domain/src/appdata.rs` index the clock leg with
`map["clock"]`, and `serde_json::Map`'s `Index<&str>` **panics** ("no
entry found for key") when the key is absent — so a wire row
`{"deleted": true}` with no `clock` key panics the whole document decode
instead of demoting the one row to `Verbatim`. That contradicts each
family's own documented tolerant-boundary law ("an unmodelable shape
stays `Verbatim` … never an error" — e.g. the doc comments at
`appdata.rs:521-522`, `:889-892`, `:1207-1209`, `:1729-1731`,
`:2842-2845`) and the shape-growth posture: a truncated or corrupt
tombstone is exactly the input the demote exists for.

Reachability (stage-3 verification on #1955, confirmed on HEAD): the five
arms sit on the peer-document decode path — a fetched board snapshot /
Deck sidecar decodes as `AppDataDocument` via `fold_sections`
(`crates/taskboard-sync-files/src/board_fold.rs:219-234`) — so any peer
(or a truncated/corrupt server file) carrying `{"<key>": {"deleted":
true}}` in any of the five sections reaches the panicking index inside the
sync actor's pull task. The panic fires inside a `tokio::spawn`ed task;
Tokio catches it at the task boundary and the affected lane's sync
silently stops for the rest of the process lifetime (unsupervised — the
second half of the blast radius, filed as #2053, **not** fixed here).

The fix: read the clock leg through the file's established get-or-null
idiom in each tombstone arm, so a clockless (or null / garbage) clock
demotes the one row to a byte-preserving `Verbatim`. One self-standing
commit; the domain fix plus the fold-level pin test.

## 2. The fix shape — DECIDED: per-arm get-or-null on the clock leg, no shared helper

### 2.1 The change

In each of the five tombstone arms, replace

```rust
(serde_json::from_value(map["clock"].clone()), decode_by(map))
```

with

```rust
(
    serde_json::from_value(map.get("clock").cloned().unwrap_or(Value::Null)),
    decode_by(map),
)
```

(wrapped per rustfmt). Nothing else in the arms changes: the
`map.get("deleted") == Some(&Value::Bool(true))` discriminator, the tuple
position of `decode_by` (an unparseable `by` still demotes), and the
`Verbatim(raw)` fall-through all stay verbatim.

### 2.2 Why get-or-null per arm, not a `clock_leg(&map)` helper

The replacement expression is **already this file's dominant idiom**:
every non-tombstone clock leg in the same `deserialize_verbatim` functions
reads exactly `map.get("clock").cloned().unwrap_or(Value::Null)` —
`appdata.rs:538` (`RuleEntry` live arm), `:935` (`TimeEntryRecord`),
`:1232` (`HabitRecord` `Moved` arm), `:1760` (`BreakRuleEntry`),
`:2886` (`HabitTimeRecord`), plus the `created`/`start`/`title` legs use
the same `.get().cloned().unwrap_or(Value::Null)` shape. The five
tombstone arms are the odd ones out. Aligning them to the file's existing
idiom is a five-line diff that introduces no new abstraction and no
parallel spelling. A helper would either refactor the ~9 existing call
sites (scope creep for a one-line fix) or add a second spelling beside the
idiom it wraps. The expression is not non-obvious *in this file* — it is
its established convention (the dispatch's "no five-fold copy-paste of a
non-obvious expression" concern does not arise: the expression is already
copy-pasted nine times by house choice).

### 2.3 The demote contract, traced

- `{"deleted": true}` (clock **missing**) → `.get("clock")` yields `None`
  → `Value::Null` → `serde_json::from_value::<DateTime<Utc>>(Value::Null)`
  errors → the `if let (Ok(clock), Ok(by))` tuple fails →
  `Self::Verbatim(raw)` with the original value preserved. **This is the
  panic site turning into the demote.**
- `{"deleted": true, "clock": null}` → same `Null` path → `Verbatim`.
- `{"deleted": true, "clock": "not-a-time"}` → Err → `Verbatim` (already
  legal today — pinned by the existing `deleted-bad-clock` rows, e.g.
  `appdata.rs:5205`, `:4298`).
- `{"deleted": true, "clock": <valid>, "by": <garbage>}` → clock Ok,
  `decode_by` Err (`appdata.rs:326-336`) → `Verbatim`.
- `{"deleted": true, "clock": <valid>}` (by absent/null) →
  `Tombstone { clock, by: None }` — **unchanged**.

There is **no modeled clockless tombstone** and the helper cannot "succeed"
into a wrong arm: every `Tombstone` variant requires
`clock: DateTime<Utc>` (`appdata.rs:502`, `:870`, `:1150`, `:1697-1699`,
`:2824`), and every serializer always emits `clock` beside `deleted`
(`:602`, `:1071`, `:1393`, `:1816`, habit-time `:2964`). So the demote is
the only correct outcome for a clockless tombstone; the fix turns the
panic into exactly that. No new variant, no synthesized default clock (a
synthesized clock would corrupt LWW ordering — never suggested).

Non-object rows (`7`, `null`, arrays) already demote at each arm's
`let Value::Object(map) = &raw else` head (`appdata.rs:524-526` et al.) —
untouched, and covered by the existing `non-object-row` pins (`:5204`).

## 3. Verified premises — re-located on this worktree's HEAD (`d95fba2e4`)

| Claim | Anchor (verified this session) |
|---|---|
| `RuleEntry` tombstone arm indexes `map["clock"]` — panics on missing key | `crates/taskboard-domain/src/appdata.rs:527-533` (index at `:529`) |
| `TimeEntryRecord` tombstone arm — panics | `appdata.rs:897-904` (index at `:899`) |
| `HabitRecord` tombstone arm — panics | `appdata.rs:1214-1221` (index at `:1216`) |
| `BreakRuleEntry` tombstone arm — panics | `appdata.rs:1741-1748` (index at `:1743`) |
| `HabitTimeRecord` tombstone arm — panics | `appdata.rs:2850-2857` (index at `:2852`) |
| All five arms' text is byte-identical: `(serde_json::from_value(map["clock"].clone()), decode_by(map))` | the five lines above |
| None was fixed since the issue was filed | issue #1955 names exactly these five families; the five lines match HEAD |
| `HabitRecord` `Moved` arm is safe (`moved_to` contains_key-guarded, clock get-or-null) | `appdata.rs:1229-1238` (guard `:1229`, clock `:1232`) |
| `HabitLogRecord` is safe (`count`/`clock` via `.get()`, `deleted` guarded by `contains_key`) | `appdata.rs:1470-1503` (`:1481-1499`) |
| `DismissalEntry` is safe (no tombstone arm, everything via `.get()`) | `appdata.rs:761-772` |
| `HabitEventRecord`'s `map["window"]` is safe — the exact-shape fence requires the key when `window_required` | `appdata.rs:1580` (fence), `:1590-1592` (guarded index) |
| `merge.rs:368` `map[&id]` is a filter-guarded `HashMap` index in the fold, not a decode path | `crates/taskboard-domain/src/merge.rs:360-368` |
| No other production `serde_json::Map` indexing exists in the domain crate's decode code; `taskboard-sync-files`/`taskboard-state` have only a test assertion | sweep `map\[` over both crates' `src/` (only `settings.rs:234`, a test) |
| `decode_by`: absent/null → `Ok(None)`, unparseable → `Err` (row demotes) | `appdata.rs:326-336` |
| Every `Tombstone` variant requires `clock: DateTime<Utc>`; every serializer always emits `clock` | `appdata.rs:502`, `:602`; `:870`, `:1071`; `:1150`, `:1393`; `:1697-1699`, `:1816`; `:2824`, `:2964` |
| Existing bad-clock demote pins (must stay green unmodified) | `appdata.rs:4287-4300` (`deleted_row_decodes_tombstone_and_bad_clock_demotes`), `:5205` + `:5239-5260` (`deleted-bad-clock` verbatim relay) |
| Byte-preserving demote oracle convention: `assert_eq!(decoded, X::Verbatim(original))` | `appdata.rs:6937-6962` (`malformed_moved_row_demotes_verbatim_preserving_bytes`, legs at `:6947`, `:6952-6953`, `:6960-6961`) |
| Per-family test homes (existing regions) | reminder-rules `:3749-3786`; break-rules `:4274-4318`; time-entries `:5184-5290`; `mod habit_section_tests` `:6540` (Moved demote `:6937`); `mod author_by_tests` `:7358` (habit-time serde `:7584`) |
| Proptest region in `mod tests` ends at `:6538` (`mod habit_section_tests` starts `:6540`) | `appdata.rs:6536-6540` |
| `proptest_config` helper | `crates/taskboard-domain/src/test_support/mod.rs:174` |
| The peer-document decode path (what panics on a hostile section today) | `crates/taskboard-sync-files/src/board_fold.rs:219-234` (`fold_sections`, decode `:223`) |
| Fold-level test home + neighbour test | `board_fold.rs:236-305` (`mod sections_tests`, `fold_sections_unions_by_row_clock_counts_garbage_and_folds_empty_to_none` `:278-305`, `doc()` fixture `:243-272`) |
| Board string form in raw section documents | `board_fold.rs:319` (`"board": "00000000-0000-0000-0000-000000000193"`) |
| Supervision gap (out of scope) — join handles held only for the shutdown join | `crates/taskboard-app/src/bootstrap.rs:270`, `:570`, `:946`, `:1096`; filed as #2053 |
| Mutation pins in the edited file | `scripts/mutation-accepted.txt:269` → `appdata.rs:2235:37` (only pin in `appdata.rs`) |
| UX exemption wording | `docs/ux_planning.org:36-38` |

## 4. Tasks — commits in order

1. **`docs(plan)`** — this file, before any code (committed by the
   planner).
2. **`fix(domain): tombstone decode arms demote instead of panicking on a clockless {"deleted": true} row (#1955)`**
   — ONE self-standing commit, two files:
   - `crates/taskboard-domain/src/appdata.rs` (production + tests):
     the five one-expression replacements of §2.1 (`:529`, `:899`,
     `:1216`, `:1743`, `:2852` as of HEAD — re-locate by the arm shape,
     rustfmt will re-wrap), plus the six NEW tests of §5 (five per-family
     demote tests + one proptest) in their named homes.
   - `crates/taskboard-sync-files/src/board_fold.rs` (test module only):
     the ONE fold-level pin of §5 in `mod sections_tests`.
   - TDD red/green: all seven NEW tests run BEHAVIORALLY RED against the
     unmodified tree — five fail by panic (`no entry found for key`), the
     proptest fails by panic in an absent-clock case, the fold test fails
     by panic through `fold_sections` (`scripts/memory-gate.sh cargo
     nextest run -p taskboard-domain missing_its_clock` → 5 failed;
     `-p taskboard-domain missing_any_leg_subset` → 1 failed;
     `-p taskboard-sync-files a_hostile_tombstone_row` → 1 failed). The
     red is demonstrated uncommitted and recorded in the stage-2 report;
     the commit carries the green final state only (same commands, 0
     failed).
   - No `.slint`, no goldens, no new dependency, no serializer change, no
     `APPDATA_FORMAT` bump, no section-key change, no third file.

No other commits. The five arms are one behavior fix landing once; the
fold-level pin is its downstream evidence, not a second fix.

## 5. Named tests (exact)

| Test | Home | Status |
|---|---|---|
| `a_deleted_rule_row_missing_its_clock_demotes_verbatim` | `appdata.rs` `mod tests`, reminder-rules region — after `rule_shapes_decode_and_tombstones_keep_the_boolean_tag` (`:3786`) | NEW |
| `a_deleted_break_rule_row_missing_its_clock_demotes_verbatim` | `appdata.rs` `mod tests`, break-rules region — after `deleted_row_decodes_tombstone_and_bad_clock_demotes` (`:4300`) | NEW |
| `a_deleted_time_entry_row_missing_its_clock_demotes_verbatim` | `appdata.rs` `mod tests`, time-entries region — after `time_entry_rows_round_trip_and_unknown_shapes_stay_verbatim` (`~:5290`) | NEW |
| `a_deleted_habit_row_missing_its_clock_demotes_verbatim` | `appdata.rs` `mod habit_section_tests` — after `malformed_moved_row_demotes_verbatim_preserving_bytes` (`:6962`) | NEW |
| `a_deleted_habit_time_row_missing_its_clock_demotes_verbatim` | `appdata.rs` `mod author_by_tests` — after `habit_time_record_serde_roundtrips_and_tolerates_unknown_shapes` (`~:7617`) | NEW |
| `a_tombstone_row_missing_any_leg_subset_decodes_typed_or_demotes_across_the_clocked_families` | `appdata.rs` `mod tests`, appended inside the existing `proptest!` block of the "---- proptest: verbatim preservation is the load-bearing property ----" region (block ends `:6538`) | NEW (proptest) |
| `a_hostile_tombstone_row_demotes_and_the_lane_keeps_folding` | `crates/taskboard-sync-files/src/board_fold.rs` `mod sections_tests` — after `fold_sections_unions_by_row_clock_counts_garbage_and_folds_empty_to_none` (`:305`) | NEW |

The seven existing/newer pins that must stay green unmodified (the
well-formed-tombstone law): `deleted_row_decodes_tombstone_and_bad_clock_demotes`
(`:4287`, the good leg pins `Tombstone` decode), the
`deleted-bad-clock` verbatim-relay row (`:5205`/`:5248`), `rule_shapes_decode_and_tombstones_keep_the_boolean_tag`
(`:3749`), `malformed_moved_row_demotes_verbatim_preserving_bytes`
(`:6937`), `habit_time_record_serde_roundtrips_and_tolerates_unknown_shapes`
(`:7584`), `a_future_deleted_log_row_decodes_verbatim_the_leniency_boundary`
(`:6735`), `fold_sections_unions_by_row_clock_counts_garbage_and_folds_empty_to_none`
(`board_fold.rs:278`).

### Fixture math (spelled so stage 2 need not re-derive)

- **The five per-family tests** (identical shape, one per family): decode
  the raw row through the family's `Deserialize`:
  `let raw = serde_json::json!({ "deleted": true });` then
  `let decoded: <Family> = serde_json::from_value(raw.clone()).unwrap();`
  and assert `assert_eq!(decoded, <Family>::Verbatim(raw));` — the typed
  variant AND the value identity in one assertion (the
  `malformed_moved_row_demotes_verbatim_preserving_bytes` convention,
  `appdata.rs:6947`). One comment citing the #1955 law (a truncated
  tombstone is the input the demote exists for).
  - RED reason (each): today `serde_json::from_value` panics at the arm's
    `map["clock"]` index (`:529` / `:899` / `:1216` / `:1743` / `:2852`)
    — "no entry found for key".
- **The proptest**: strategy legs —
  `clock in proptest::option::of(proptest::sample::select(vec![Value::String(ts(9).to_rfc3339()), Value::String("x".into()), Value::Null]))`
  and
  `by in proptest::option::of(proptest::sample::select(vec![Value::String(uuid::Uuid::from_u128(7).to_string()), Value::String("junk".into()), Value::Null]))`
  (`ts(9)` = the module's existing helper, `:3402`). Row body:
  `{"deleted": true}` plus each `Some(leg)` inserted under its key. Then
  decode the SAME raw through all five families and assert, per family:
  `prop_assert!(matches!(&decoded, Ok(_)))` (never an error) and
  `matches!(decoded.unwrap(), <Family>::Tombstone { .. } | <Family>::Verbatim(_))`
  (always a typed outcome — a panic fails the case by itself). Config:
  `#![proptest_config(crate::test_support::proptest_config(256))]` (the
  region's own convention). Five plain `let`/`prop_assert!` blocks (one
  per family) — no macro needed.
  - RED reason: any case whose `clock` leg is absent (~25% of cases under
    `option::of`'s default weighting) panics at a `map["clock"]` index
    pre-fix; stage 2 records at least one such case name from the failure
    output.
  - Verdict recorded (dispatch decision 3): the harness is **not
    contrived** — the five tombstone arms share the identical shape
    contract (`deleted: true` + optional `clock`/`by` legs) and identical
    demote semantics, so one generic harness expresses the shared law
    without per-family special-casing. It complements, never replaces,
    the per-family tests (those pin the exact defect input and the byte
    identity deterministically; the proptest pins "any subset",
    including `by`-leg combinations the per-family tests do not
    enumerate).
- **The fold-level test** (`board_fold.rs` `sections_tests`): build the
  hostile document as raw JSON (hand-written, not through `doc()`, since
  the hostile row must be injected verbatim):
  ```rust
  let hostile = json!({
      "format": 1,
      "board": "00000000-0000-0000-0000-000000000193",
      "sections": {
          "habits": { "h1": { "deleted": true } },
          "time-entries": { "e1": { "task": null, "title": "kept",
              "start": "2026-11-08T09:00:00Z", "end": null,
              "created": "2026-11-08T09:00:00Z",
              "clock": "2026-11-08T09:00:00Z" } }
      }
  });
  ```
  Fold it together with the module's existing `doc("peer",
  "2026-11-08T10:00:00Z")` (`:243-272`; its `e1` carries clock 10:00) —
  `let fold = fold_sections([&hostile, &peer]);`. Typed assertions:
  `assert_eq!(fold.rejected, 0)` (the hostile document itself is never a
  rejection — only the one row demotes);
  `fold.merged` is `Some`; `merged.sections.habits["h1"]` matches
  `HabitRecord::Verbatim(_)` and equals `json!({ "deleted": true })`
  (value identity); `merged.sections.time_entries["e1"]` matches
  `TimeEntryRecord::Entry { title, .. }` with `title == "peer"` — the
  peer's 10:00 clock beats the hostile document's 09:00 row by LWW in
  both read orders (deterministic, order-free). The lane folded BOTH
  documents end-to-end: that is the "keeps folding" pin.
  - RED reason: today `fold_sections` panics inside the `HabitRecord`
    arm (`appdata.rs:1216` reached through the `AppDataDocument` decode
    at `board_fold.rs:223`) — the hostile section kills the whole fold.
  - NOT tested through the sync actor or wiremock: the pull task's
    routing is unchanged by this fix; the fold layer is the lowest layer
    that observes a whole-document decode + fold (AGENTS §5, one
    behavior / one test / lowest layer).

Typed outcomes only, everywhere: `matches!` on enum variants, `assert_eq!`
against the original `Value`, and the `rejected` counter — never message,
status, log, or label text, never wall-clock reads (AGENTS §5).

## 6. Goldens

None — no UI surface changes (no `.slint` file, no presentation code).
`tests/goldens/` holds UI surfaces only; no PNG, manifest, or
`.geometry.toml` change. The domain/codec change is invisible to every
UI golden by construction.

## 7. Mutation pins

NOT edited by stage 2/3 (the dispatcher renumbers after the PR is green,
per the dispatch; the 2026-12-16 ruling's lane discipline). Analysis:
`scripts/mutation-accepted.txt` pins exactly ONE `appdata.rs` coordinate —
line `269`: `crates/taskboard-domain/src/appdata.rs:2235:37` (replace `>`
with `>=` in `union_habit_events`). Relative to the planned edits:
- `:2235` sits BELOW the tombstone fixes at `:529`, `:899`, `:1216`,
  `:1743` and ABOVE the `:2852` fix. Each one-line replacement re-wraps
  to ~3–4 lines under rustfmt (the replaced line exceeds max_width), so
  the pin shifts down by the wrapped-line delta of the four edits above
  it (estimated +9 to +12 lines; exact delta is whatever fmt produces).
- The `:2852` fix and all test-module edits are below the pin — no
  further effect on it.
Stage 2/3 never renumber or touch the corpus; the checker is
content-matched at the next dedicated mutation chunk per the corpus's own
"numbers only" shift convention (the same convention the pin's trailing
comment records for #1957/#1965). No `cargo mutants` run in any stage
(AGENTS §10).

## 8. Interplay notes (each verified, no change needed)

- **Wire/format bytes unchanged**: the fix touches decode only. Every
  serializer already emits `clock` beside `deleted` (`appdata.rs:602`,
  `:1071`, `:1393`, `:1816`, `:2964`), so modeled rows round-trip
  identically; a demoted row re-serializes its original value verbatim
  (the `Verbatim(Value)` variant, pinned value-identically by the new
  tests). No `APPDATA_FORMAT` bump (the envelope's own law), no section
  key change, no new key.
- **Union/fold behavior unchanged**: a demoted row loses its clock leg
  and never competes by clock (each family's `clock()` returns `None`
  for `Verbatim`, e.g. `appdata.rs:514-519`) — exactly today's posture
  for any other unmodelable row. The `union`/`fold_sections` machinery is
  untouched.
- **Tombstone derivation/GC untouched**: `derive_*_tombstones` always
  emits `{ "deleted": true, "clock": <derived> }` (they mint the clock),
  so no producer ever creates a clockless tombstone — the hostile input
  is strictly peer/truncation-shaped, which is why the tolerant decode is
  the whole fix.
- **Safe siblings stay untouched**: `DismissalEntry` (no tombstone arm),
  `HabitLogRecord` (all `.get()`), the `HabitRecord::Moved` arm
  (contains_key-guarded), and the `HabitEventRecord` shape fence are
  already correct — no drive-by "consistency" edits. The `moved_to` index
  at `:1231` stays as-is (guarded; not this defect).
- **Supervision is a separate issue (#2053)**: this fix removes the one
  known reachable panic from the pull task but does not add supervision;
  the lane-stop blast radius is tracked with its own labels and body.

## 9. Gates

Every cargo invocation via `scripts/memory-gate.sh`; the FULL suite only
as `scripts/run-quality-gates.sh cargo nextest run --workspace` (warm
~4–6 min, background + poll); before each commit
`scripts/memory-gate.sh cargo fmt --all` (never `--no-verify`). Handoff
block: `cargo fmt --all -- --check`, clippy `-D warnings`, full nextest,
`cargo test --doc --workspace`, `cargo deny check`. No coverage trio
locally (CI's Code Coverage job is the oracle); no `cargo mutants` run
(a `--list` listing stays allowed; none needed here).
`CARGO_TARGET_DIR` is pre-warmed at
`/var/tmp/taskboard-target/fix-domain-tombstone-decode-demotes`.

## 10. Explicit non-goals

- **No supervision/restart work**: the unsupervised-actor silent-stop
  gap is filed as `#2053` (`backlog`, `reliability`+`sync`, `p2`,
  `effort:medium`, `scope:new`) with the `bootstrap.rs:270`/`:570`/
  `:946`/`:1096` evidence; the stage-1 planner also cross-referenced it
  from #1955. This chunk does not touch `taskboard-app`.
- No wire/format change: no serializer change, no `APPDATA_FORMAT` bump,
  no section key change, no new row key.
- No new `Tombstone` variant, no default/synthesized clock for clockless
  tombstones — the demote is the law.
- No change to the already-safe decode sites (`DismissalEntry`,
  `HabitLogRecord`, the `Moved` arm, the `HabitEventRecord` fence) and no
  `moved_to`/`window` index "consistency" cleanup.
- No `.slint`, golden, dependency, snapshot-acceptance, or UI change; no
  production change outside `appdata.rs` (the only `taskboard-sync-files`
  diff is the new `sections_tests` test).
- No test weakened or deleted; no "current behavior" pins added.

## 11. Acceptance checklist (stage 3 reviews against exactly this)

1. The diff is exactly: the plan commit + ONE fix commit touching
   `crates/taskboard-domain/src/appdata.rs` and
   `crates/taskboard-sync-files/src/board_fold.rs` (test module only in
   the latter) — `git diff --stat origin/main..HEAD` shows those two
   files and nothing else.
2. Each of the five tombstone arms reads the clock through
   `.get("clock").cloned().unwrap_or(Value::Null)`; the `deleted`
   discriminator, `decode_by`'s tuple position, and the `Verbatim(raw)`
   fall-through are unchanged in all five.
3. The seven NEW tests of §5 exist with exactly those names and homes;
   each per-family test asserts `assert_eq!(decoded, <Family>::Verbatim(raw))`
   on the `{"deleted": true}` row; the proptest covers all five families
   and can generate absent-clock rows; the fold test asserts
   `rejected == 0`, the `Verbatim` value identity, and the LWW-typed
   surviving `Entry`.
4. No pre-existing test modified or weakened — in particular the
   §5 well-formed-tombstone pins are green unmodified.
5. Gates green per §9 (or the deferral line); the commit message subject
   is `fix(domain): tombstone decode arms demote instead of panicking on
   a clockless {"deleted": true} row (#1955)` with a body.
6. No serializer/format/`.slint`/golden/snapshot diff anywhere in the
   branch.

---

## Stage-2 prompt (paste-ready)

You are the stage-2 IMPLEMENTATION agent for ONE single-issue chunk in
the taskboard repo (D4id4los/taskboard): GitHub issue #1955 "backlog:
tombstone decode arms panic (not demote) on a {"deleted": true} row
missing its clock key". Read
`.artifacts/templates/stage-digests/implementer.md` first and follow it,
then AGENTS.md. Your plan is
`.artifacts/plans/2026-12-20-tombstone-decode-demotes-plan.md` on your
branch — read it FIRST; it carries every file:line premise, the exact
fix shape, the demote contract trace, the exact fixture math, and the
named tests. Implement it exactly; do not redesign.

## Where you work (the dispatcher created it — never create, move, lock or delete it)

- Worktree path:
  `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-domain-tombstone-decode-demotes`
- Branch: `fix/domain-tombstone-decode-demotes` (off `origin/main` @
  `d95fba2e4`; the plan commit is already on it)
- Branch target dir (pre-warmed):
  `CARGO_TARGET_DIR=/var/tmp/taskboard-target/fix-domain-tombstone-decode-demotes`
  — export it explicitly on every cargo invocation.
- The main checkout `/home/viktoria/src/taskboard` is NOT yours: never
  touch it, never touch another worktree.

## DISCIPLINE

- A subagent is killed after ~600s without observable activity: no command may run silently for long. Anything expected over ~3 minutes runs with the Bash tool's `run_in_background`, polled with short checks and useful work between polls; no sleep-loop pollers. Commit all landed work BEFORE any wait.
- Every cargo invocation goes through `scripts/memory-gate.sh <command>` (full suites only through `scripts/run-quality-gates.sh cargo nextest run --workspace` — never the bare `scripts/run-quality-gates.sh`, whose no-argument mode appends the coverage trio); never a bare cargo command, never `--no-verify`. Set `CARGO_TARGET_DIR=/var/tmp/taskboard-target/<branch-slug>` explicitly (a slash in the branch name becomes `-`).
- Gate: the pre-commit hooks (automatic) plus `scripts/run-quality-gates.sh cargo nextest run --workspace` (flock-safe, ~4–6 min warm; background + poll). No coverage trio locally (`cargo llvm-cov …` is CI's oracle). Never run `cargo mutants` (a `--list` listing is allowed; no runs) — mutation testing is dedicated-chunk work only.
- Flock deferral (#879): when the gate lock is contended and no other useful work remains, never block — commit all landed work, report "gate deferred: lock held by <holder>", and end the stage; the dispatcher runs the gate.
- Work only inside the worktree named above, on its branch.
- Out-of-scope findings become `backlog:` GitHub issues in `D4id4los/taskboard` the moment they are found (search first: `gh issue list --repo D4id4los/taskboard --state open --search "<terms>"`; comment on the existing issue instead of duplicating). Every NEW issue gets, AT FILING TIME, the complete uniform label set (AGENTS.md §7): `backlog` + one or more category labels (`architecture`, `refactoring`, `testing`, `performance`, `ui`, `dx`, `ci`, `security`, `documentation`, `bug`, `enhancement`, `accessibility`, `storage`, `sync`, `reliability`, `observability`, `scaling`, `design`, `chore`) + exactly one of `p1`/`p2`/`p3` + exactly one of `effort:low`/`effort:medium`/`effort:high` + exactly one of `scope:existing`/`scope:new`; title prefixed `backlog:`; body a summary plus a permalink to the originating plan/report under `.artifacts/`. Use existing labels only; never act on another repository. Report the issue numbers.

## The work (plan §4 task 2 — ONE commit)

- TDD: write the seven NEW tests of plan §5 first, in their named homes,
  and show them RED against the unmodified tree (targeted nextest via
  the memory gate, red output recorded in your report — five unit tests
  + the proptest fail by panic "no entry found for key"; the fold test
  fails by panic through `fold_sections`). Then implement the five
  get-or-null replacements of plan §2.1 and turn all seven green (same
  commands, 0 failed). The commit carries the green final state only.
- The production change lives ENTIRELY in
  `crates/taskboard-domain/src/appdata.rs`: the five tombstone arms'
  clock leg becomes
  `map.get("clock").cloned().unwrap_or(Value::Null)`; the `deleted`
  discriminator, `decode_by`'s tuple position, and the `Verbatim(raw)`
  fall-through stay verbatim in all five. The only other file is the
  `mod sections_tests` addition in
  `crates/taskboard-sync-files/src/board_fold.rs` (test module only).
  Commit message:
  `fix(domain): tombstone decode arms demote instead of panicking on a clockless {"deleted": true} row (#1955)`
  with a body explaining the tolerant-boundary law and the traced demote
  contract (plan §2.3).

## This chunk's traps (the invariants that could silently break)

- **The tolerant-boundary law of every family**: one malformed row
  demotes, the document never fails. The fix must not turn the demote
  into an `Err`, a panic, or a lossy rewrite — the demoted row's
  `Verbatim` value must equal the original row value (asserted by
  `assert_eq!` against the original `Value`, the
  `malformed_moved_row_demotes_verbatim_preserving_bytes` convention).
- **A well-formed tombstone still decodes `Tombstone` with its clock**:
  `{"deleted": true, "clock": <valid>}` →
  `Tombstone { clock, by }` exactly as before (by absent/null → `None`,
  by garbage → demote). The existing pins
  (`deleted_row_decodes_tombstone_and_bad_clock_demotes`,
  `rule_shapes_decode_and_tombstones_keep_the_boolean_tag`, the
  `deleted-bad-clock` verbatim relay, and the rest of plan §5's preserved
  list) must stay green UNMODIFIED.
- **No wire/format change**: no serializer line changes, no
  `APPDATA_FORMAT` bump, no section key change, no new row key. The
  five replacements are decode-side only.
- **No production change outside `appdata.rs`**: the only permitted
  `taskboard-sync-files*` diff is the new test in `board_fold.rs`'s
  `mod sections_tests`; no Files-lane production line changes, no
  uploaded-document byte change, no `.slint`, no golden, no dependency.
  If you believe another file must change, STOP and report instead.
- **No new variant, no synthesized clock**: do not add a clockless
  tombstone variant or default the missing clock — the demote IS the
  law (plan §2.3). Do not "fix" the `moved_to`/`window` index sites or
  the already-safe siblings (`DismissalEntry`, `HabitLogRecord`) — they
  are guarded and out of scope.
- **Do not weaken any test; typed outcomes only**: `matches!` on enum
  variants, `assert_eq!` against the original `Value`, the `rejected`
  counter — never message/status/log text, never wall-clock (AGENTS §5).
- **The proptest must be able to generate absent-clock rows** (that is
  its RED mechanism and its coverage of the defect input); do not
  hard-code a present clock.
- rustfmt re-wraps the five replaced lines: re-locate the arms by their
  shape (`map.get("deleted") == Some(&Value::Bool(true))` followed by the
  `map["clock"]` tuple), not by stale line numbers.
- Do NOT comment on or close #1955 or #2053, do not push, do not open a
  PR — the dispatcher owns all of that.

## Handoff

Run the full gate (`scripts/run-quality-gates.sh cargo nextest run
--workspace`, background + poll), then `scripts/memory-gate.sh cargo
fmt --all -- --check`, clippy `-D warnings` (both via the memory gate),
`scripts/memory-gate.sh cargo test --doc --workspace`, and
`scripts/memory-gate.sh cargo deny check`. Commit all landed work
BEFORE any wait. If the gate lock is contended with no useful work
left: commit, report "gate deferred: lock held by <holder>", end the
stage. Report: the red evidence (with one panic case name per family),
the commit sha, the exact diff (`git diff --stat origin/main..HEAD`
minus the plan commit), gate results, and any `backlog:` issue numbers.

---

## Stage-3 prompt (paste-ready)

You are the stage-3 REVIEW agent for ONE single-issue chunk in the
taskboard repo (D4id4los/taskboard): GitHub issue #1955 "backlog:
tombstone decode arms panic (not demote) on a {"deleted": true} row
missing its clock key". Read
`.artifacts/templates/stage-digests/reviewer.md` first and follow it,
then AGENTS.md. The plan is
`.artifacts/plans/2026-12-20-tombstone-decode-demotes-plan.md` on the
branch — read it first; it carries the verified premises, the decided
fix shape (per-arm get-or-null), the demote contract trace, and the
acceptance checklist (§11). Review the landed state against the plan;
do not redesign.

## Where you work (the dispatcher created it — never create, move, lock or delete it)

- Worktree path:
  `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-domain-tombstone-decode-demotes`
- Branch: `fix/domain-tombstone-decode-demotes`
- Branch target dir (pre-warmed):
  `CARGO_TARGET_DIR=/var/tmp/taskboard-target/fix-domain-tombstone-decode-demotes`
  — export it explicitly on every cargo invocation.
- The main checkout `/home/viktoria/src/taskboard` is NOT yours: never
  touch it, never touch another worktree.

## DISCIPLINE

- A subagent is killed after ~600s without observable activity: no command may run silently for long. Anything expected over ~3 minutes runs with the Bash tool's `run_in_background`, polled with short checks and useful work between polls; no sleep-loop pollers. Commit all landed work BEFORE any wait.
- Every cargo invocation goes through `scripts/memory-gate.sh <command>` (full suites only through `scripts/run-quality-gates.sh cargo nextest run --workspace` — never the bare `scripts/run-quality-gates.sh`, whose no-argument mode appends the coverage trio); never a bare cargo command, never `--no-verify`. Set `CARGO_TARGET_DIR=/var/tmp/taskboard-target/<branch-slug>` explicitly (a slash in the branch name becomes `-`).
- Gate: the pre-commit hooks (automatic) plus `scripts/run-quality-gates.sh cargo nextest run --workspace` (flock-safe, ~4–6 min warm; background + poll). No coverage trio locally (`cargo llvm-cov …` is CI's oracle). Never run `cargo mutants` (a `--list` listing is allowed; no runs) — mutation testing is dedicated-chunk work only.
- Flock deferral (#879): when the gate lock is contended and no other useful work remains, never block — commit all landed work, report "gate deferred: lock held by <holder>", and end the stage; the dispatcher runs the gate.
- Work only inside the worktree named above, on its branch.
- Out-of-scope findings become `backlog:` GitHub issues in `D4id4los/taskboard` the moment they are found (search first: `gh issue list --repo D4id4los/taskboard --state open --search "<terms>"`; comment on the existing issue instead of duplicating). Every NEW issue gets, AT FILING TIME, the complete uniform label set (AGENTS.md §7): `backlog` + one or more category labels (`architecture`, `refactoring`, `testing`, `performance`, `ui`, `dx`, `ci`, `security`, `documentation`, `bug`, `enhancement`, `accessibility`, `storage`, `sync`, `reliability`, `observability`, `scaling`, `design`, `chore`) + exactly one of `p1`/`p2`/`p3` + exactly one of `effort:low`/`effort:medium`/`effort:high` + exactly one of `scope:existing`/`scope:new`; title prefixed `backlog:`; body a summary plus a permalink to the originating plan/report under `.artifacts/`. Use existing labels only; never act on another repository. Report the issue numbers.

## Review checklist (plan §11 — verify each in the landed diff)

1. The diff is exactly: the plan commit + ONE fix commit touching
   `crates/taskboard-domain/src/appdata.rs` and
   `crates/taskboard-sync-files/src/board_fold.rs` (test module only in
   the latter) — `git diff --stat origin/main..HEAD` shows those two
   files and nothing else.
2. Each of the five tombstone arms reads the clock through
   `.get("clock").cloned().unwrap_or(Value::Null)`; the `deleted`
   discriminator, `decode_by`'s tuple position, and the `Verbatim(raw)`
   fall-through are unchanged in all five. Re-locate by arm shape —
   rustfmt re-wrapped the lines (plan §3 anchors are as-of-HEAD).
3. The seven NEW tests of §5 exist with exactly those names and homes;
   each per-family test asserts the `Verbatim` value identity on the
   `{"deleted": true}` row; the proptest covers all five families and
   generates absent-clock rows; the fold test asserts `rejected == 0`,
   the hostile row's `Verbatim` value identity, and the LWW-typed
   surviving `Entry`.
4. The tolerant-boundary traps (the invariants that could silently
   break): the tolerant-boundary law of every family holds (one
   malformed row demotes, the document never fails — no `Err` leg, no
   lossy rewrite); a well-formed tombstone still decodes `Tombstone`
   with its clock; `Verbatim` rows keep their bytes (value identity);
   no wire/format change (no serializer change, no `APPDATA_FORMAT`
   bump, no section key); no `.slint`/golden change and no Files-lane
   production byte change (the `board_fold.rs` diff is the new test
   only); no test weakened; typed outcomes only.
5. The safe siblings are untouched: `DismissalEntry`, `HabitLogRecord`,
   the `HabitRecord::Moved` arm, the `HabitEventRecord` fence, the
   `moved_to`/`window` index sites — no drive-by edits. No new variant,
   no synthesized clock.
6. The named preserved pins (plan §5's preserved list) are green
   unmodified. Re-run the gates yourself per plan §9 spellings unless
   deferred per DISCIPLINE; verify the commit subject matches
   `fix(domain): tombstone decode arms demote instead of panicking on a
   clockless {"deleted": true} row (#1955)` with a body.
7. Begin by rebasing onto `main`: `git fetch origin --prune`, rebase the
   branch onto `origin/main` (AGENTS §8's rebase dance: drop
   already-merged duplicate commits; resolve only real conflicts), push
   `--force-with-lease` if the rebase rewrote history.

## Handoff and STOP

Your scope ends at PR-open: `git push -u origin
fix-domain-tombstone-decode-demotes`, open the PR to `main` with `gh`
(title `fix(domain): tombstone decode arms demote instead of panicking
on a clockless {"deleted": true} row (#1955)`, body = summary + test
evidence + `Closes #1955`), then STOP — do not watch checks, do not
merge, do not comment on or close issues, do not remove the worktree;
the dispatcher owns all of that.

Report: the review verdict per checklist item, gate results (or the
deferral line), the PR URL, and any `backlog:` issue numbers.
