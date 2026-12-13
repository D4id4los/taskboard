# [Plan] Chunk 5 — `timers occurrences` (the TA-4 alarm-window CLI twin, #807)

- **Date**: 2026-12-13
- **Kind**: stage-1 chunk plan — TDD-first implementation spec for
  chunk 5 of the CLI read-only twins dispatch
  (`.artifacts/plans/2026-12-07-cli-read-only-twins-dispatch-plan.md`
  §9 + Part II US-6/W-8; accepted 2026-12-12). No code in this commit.
- **Branch**: `feat/cli-twin-timer-occurrences` (this worktree,
  `../taskboard-WT-feat-cli-twin-timer-occurrences`, off `origin/main`
  b5e72422). Chunks 1–3 landed on main (`tasks show`, `repeat
  --preview`, `config facts` — PRs #1872/#1878/#1889) and are the
  house-idiom reference (`crates/taskboard-app/tests/cli/cli_tasks_show.rs`,
  `tests/cli/cli_repeat.rs`, `tests/cli/cli_config_facts.rs`); chunk 4
  (`boards roster`) is in review.
- **Origin**: dispatch-plan §3 ledger row 14 (alarm.window_display —
  class R, chunk 5); census Alarm-window register
  (`docs/ux-surface-census.org` ~:1220 — `alarm.window_display`, CLI
  cell `U`; the D-P11 anchor-aware-shape ruling, triage T-32 #815,
  census ~:1162-1170). The UX journey plan is Part II of the dispatch
  plan (accepted); this chunk implements US-6 exactly: S1 (the
  reminder-anchored — i.e. alarm-window — row renders, exit 0), S2
  (the typed empty payload, exit 0), S3 (the display-only invariant:
  second read byte-identical, journal untouched).
- **Status**: READY FOR STAGE 2 — every question below is resolved
  with a recorded decision; no operator input needed.

## 1. Scope (what chunk 5 delivers)

One new verb, `taskboard timers occurrences`:

- `TimersCmd::Occurrences` (`crates/taskboard-app/src/cli.rs`, inside
  the existing `TimersCmd` enum, after `List`) — **no flags of its
  own**; the global `--json` flag applies (the emit lane, US-6/S3's
  byte-identical pin runs on the JSON lane).
- The alarm window's awaiting rows as a **display-only pure read**:
  it calls `taskboard_ui_slint::presentation::alarm_window_rows`
  (`presentation.rs:3275`) verbatim over the published snapshot —
  one fold, two frontends (the window mounts the same rows in
  `alarms.rs::run_alarm_pass:89`), zero divergence by construction.
- **It dispatches nothing and never records a delivery, dismissal,
  snooze, or mute**: no `StateCommand` is sent, so nothing can grow
  the deliveries set, the dismissals set, or the reflection journal.
  The window's ack verbs (Dismiss/Snooze/Cancel) are the mutation
  family's — explicitly out of scope (dispatch §9 non-goals).
- App-owned projection types in `commands/output.rs`
  (`TimerOccurrences` + `TimerOccurrenceRow`) — never the UI crate's
  `AlarmRow` on the wire (the app-owns-the-views law, ADR 0009
  §output; the `ConfigFactsView`/`BoardsRosterView` precedents from
  chunks 3–4).
- Routing: **no change**. `Command::Timers` already rides the
  `IpcOrLocal` arm of `route_for_ipc` (`commands/mod.rs:2933`, the
  D-TC1 comment), so a daemon-serving db answers the read; the new
  `TimersInvocation::Occurrences` variant is compiler-forced into
  both dispatch lanes (`timers_command` + `timers_line`, the
  collapse law, `commands/timers.rs`).

**Non-goals** (dispatch §9): no dismiss/snooze/cancel verbs (M-class,
ledger rows 35–36); no delivered-occurrence history (the window IS
the awaiting set; delivered rows are settlement's); no mute writes; no
`NotificationRow`-shaped payload (the notification surface is a
different census slice); no census edits and no #807 bookkeeping
(chunk 7 owns both); no golden changes (CLI-only — a golden diff in
this PR is a review finding by definition).

## 2. Decisions (each recorded, none open)

### D1 — the verb surface (decision: flag-less subcommand inside the existing `TimersCmd`)

```rust
/// Print the alarm window's awaiting occurrence rows: everything
/// that would alarm right now, with its fire instant and insistence.
/// A pure read — nothing is dismissed, snoozed, or marked delivered.
Occurrences,
```

Help-text law (binding for stage 2): the doc comment is the clap
help — user language only, no issue numbers, no internal vocabulary
(no "TA-4", no "US-6", no "AlarmRow"). No clap conflicts exist (zero
flags); clap usage errors are impossible beyond the global flag
grammar. The verb sits beside `List` because both are reads of the
standalone alarm family — `list` is the rule inventory (all live
alarms, future included), `occurrences` is the window's awaiting set
(delivered ∧ un-dismissed, alarm-insistent only). That distinction
goes in the `List`/`Occurrences` help texts, not in prose files.

### D2 — the projection types (decision: app-owned `TimerOccurrences` + `TimerOccurrenceRow`, fields are state truth only)

```rust
/// The `timers occurrences` payload: the alarm window's awaiting
/// rows, in the window's own canonical order. Built only from the
/// window's row fold — never re-derived — so a script sees exactly
/// what the window would show.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct TimerOccurrences {
    /// The awaiting rows, canonical `(occurrence, reminder)` order
    /// (the producer's own sort; this projection never re-sorts).
    pub occurrences: Vec<TimerOccurrenceRow>,
}

/// One awaiting alarm occurrence: the alarm it belongs to, the
/// reminder ref the window's ack commands carry, the fire instant,
/// the carried title snapshot, and the insistence rung.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct TimerOccurrenceRow {
    /// The adhoc alarm's local uuid (the window row's Cancel target).
    pub alarm_id: String,
    /// The reminder ref the window's Dismiss/Snooze commands carry
    /// (the domain's serde tag form — the `Insistence`-rides-verbatim
    /// precedent, `TimerRow.insistence`).
    pub reminder: taskboard_domain::ReminderRef,
    /// The effective occurrence that fired (state truth, absolute).
    pub occurrence: chrono::DateTime<chrono::Utc>,
    /// The title snapshot the domain view assembled (the alarm
    /// label) — carried, never re-derived.
    pub title: String,
    /// How loudly the occurrence insists (`normal`/`alarm`; every
    /// window row is `alarm` by the fold's filter — carried anyway
    /// per the dispatch contract table).
    pub insistence: taskboard_domain::Insistence,
}
```

**Anchor kind** (the dispatch contract table's "anchor kind" field):
the anchor rides as the `reminder` ref plus the `alarm_id` — that IS
the anchor datum, and the projection deliberately does **not** mint a
constant `"anchor": "alarm"` string field. Reason: the window's fold
(`presentation.rs:3291-3304`) is by derivation alarm-anchored only —
the filter is `Insistence::Alarm` ∧ `ReminderAnchor::Alarm`, and a
constant field would be decorative, not honest data. See D3 for the
"both anchor kinds" deviation and issue #1893 for the underlying
fold asymmetry this uncovered.

**Why no now-derived fields** (no `remaining`, no `overdue`, no
elapsed phrase): every field above is pure published-state truth, so
two reads of an unchanged state serialize byte-identically — S3's
invariant holds by construction instead of by luck (an elapsed phrase
would flake at a bucket boundary). The window's own rendered row adds
an elapsed phrase at render time (`notification_phrase`); that is a
text-lane concern and this verb's text lane deliberately omits it
(D5).

### D3 — the producer decision (decision: call `presentation::alarm_window_rows` verbatim; no re-house; "both anchor kinds" is recorded as a dispatch-plan wording deviation)

The dispatch plan §9 says to project "both anchor kinds
(reminder-anchored and standalone-alarm-anchored rows)". **Fact
check against the tree**: `alarm_window_rows`
(`presentation.rs:3275-3306`) is `active_notifications` filtered to
`Insistence::Alarm` **and** `ReminderAnchor::Alarm` — its comment
records the derivation ("an alarm-insistent payload is always
alarm-anchored … unreachable by derivation"), and the window it feeds
(`alarms.rs::run_alarm_pass:89`, `alarm-window.slint` Dismiss/
Snooze/Cancel-only rows per the D-P11 ruling, census T-32 #815) is
alarm-anchored only. Reminder-anchored awaiting rows belong to the
notification surface (`notification_rows`, `presentation.rs:1419`) —
a different census slice, not row 14. **A reminder-anchored row can
never come out of this fold**, so "both anchor kinds" is
unsatisfiable through the one-fold producer; widening the filter to
force it would fork the fold (exactly the second-derivation drift
dispatch §2 forbids: "one projection two frontends").

Decision: **call the producer verbatim** (`SRP` reasoning: the UI
crate owns the presentation fold; the app crate already reaches
`taskboard_ui_slint::presentation` types on read paths —
`files_sync_surface.rs:16`, `StatusRemediationAction` at
`commands/mod.rs:2253`, and chunk 4's roster reuses `files_board_roster`
the same way; re-housing into the app or domain would create a second
fold of the same facts whose divergence risk is precisely what the
chunk's cardinal review trap hunts). The row semantics therefore
match the window byte-for-byte in fact content, as §9 demands.

Deviations recorded: (a) this plan narrows "both anchor kinds" to
"the window's rows, each carrying its anchor datum (the reminder
ref)"; (b) the fact-check surfaced a real latent asymmetry — an
explicit reminder rule with `--insistence alarm` escalates through
`escalation.rs::awaiting_alarms` (anchor-blind, `escalation.rs:506`)
but never gets a window row (anchor-filtered) — out of read-only
scope, filed as **backlog issue #1893**; `timers occurrences` reads
the window's fold verbatim and is faithful to the window, which is
the chunk's contract.

### D4 — the read path (decision: session seam, one render instant, habits' calendar, published defaults)

- `TimersInvocation::Occurrences` joins `collapse` (the total-match
  law); both `timers_command` (one-shot) and `timers_line` (session)
  gain the arm — the compiler forces both.
- `occurrences_on(app) -> TimerOccurrences` (the session seam, the
  `list_on` shape, `commands/timers.rs:200`): one
  `chrono::Utc::now()` capture per invocation at the command layer
  (the app boundary may read clocks; the domain stays pure —
  `list_on`'s own documented law), then a single
  `app.engine.shared_state().load_full()`, then one call:

  ```rust
  let rows = alarm_window_rows(
      &state,
      &state.settings.reminder_defaults(),   // published settings, the window's own source
      app.config.resolved_day_calendar(),    // the CLI family's calendar seam (habits.rs:327 precedent)
      now,
  );
  ```

  The defaults come off the **published settings** (what
  `run_alarm_pass` reads, `alarms.rs:85-87`) so the fold is the
  window's fold, not a config re-read. The day calendar uses the
  `AppConfig::resolved_day_calendar()` seam the habits family
  established (`commands/habits.rs:327`); it is irrelevant to this
  fold's output (the calendar feeds only tracker nudges, which the
  Alarm filter drops) and is cited here so stage 3 does not hunt for
  a divergence.
- The one-shot lane wraps `occurrences_on` in `with_core` (the
  `list` shape). Nothing else: no `engine.execute`, no channel send,
  no write anywhere in the path.
- Mapping rows onto the projection is a pure `Vec` fold in
  `commands/timers.rs` (`occurrence_rows(&[AlarmRow]) ->
  Vec<TimerOccurrenceRow>`, `#[must_use]`, unit-testable without a
  core — the `timer_rows` precedent).

### D5 — the text lane (decision: the timers family's grammar, state-truth fields only)

`render_text_occurrences(&TimerOccurrences) -> String`, the
`render_text_list` idiom (`commands/timers.rs`): empty payload renders
its own single line (`"no occurrences awaiting"` — honest empty, not
a silence); one line per row:

```
{title}  fired at {occurrence RFC-3339} (alarm {alarm_id}) [alarm]
```

The `[alarm]` insistence suffix follows `render_text_list`'s existing
branch idiom. No elapsed phrase (D2's byte-identical law; the window
itself renders phrases at its own render time). Rendered-text
assertions stay within the canonical-data-form exception
(`cli_output.rs:123-171` precedent) and are structural only: line
arity and branch-distinguishment (`cli_timers.rs`'s
`timers_render_arity_and_distinguishment` pattern), never prose.

### D6 — the empty state (decision: typed payload, exit 0 — the `find`/`habits stats` posture)

`TimerOccurrences { occurrences: [] }` under `--json` (`"occurrences":[]`,
one line), `"no occurrences awaiting"` in the text lane, exit code 0
in both. No "0-of-nothing" posture (output.rs habits-stats precedent,
dispatch §4.4), no fabricated rows, no note field — an empty window
is the success shape (US-6/S2's escape column: "none").

### D7 — the typed refusal classes (decision: none new; the boot failures are the family's existing kinds)

`occurrences` takes no selector, so no unknown/ambiguous refusal can
exist at the verb layer — the only errors are the lane's boot errors
(`CommandError` kinds already carried by `timers list`: daemon-down,
config, storage). The plan adds **no** `CommandError` variant.
Clap usage errors: impossible beyond the global grammar (D1). This
matches US-6's journey table — its escape column is literally
"none".

### D8 — the display-only invariant (decision: S3 pins byte-identical JSON output AND whole-state equality)

US-6/S3's proof has two legs, both structural:

1. **Byte-identical reads**: dispatch `Occurrences --json` twice over
   the same booted session into two `Vec` sinks; both yield exactly
   one stdout line each and the two byte slices are `==`.
2. **Journal untouched**: capture `app.engine.shared_state().load_full()`
   after the first read and again after the second; the two
   `AppState` values are `==` (the domain derives `PartialEq` over
   the whole tree — reminders.deliveries/dismissals, reflection
   entries, `last_updated`, the derived undo/roster views). Whole-state
   equality is strictly stronger than "no journal entry grew" and
   needs no per-journal field inventory; it also covers
   `last_updated` (a hidden mutation would stamp it).

Why this cannot flake: the fold's inputs are published state and the
single `now` (D2/D4); the session's escalation driver cannot add a
delivery between the reads because the fixture's one alarm is already
delivered and deliveries are at-most-once (the E2 law,
`cli_reminders.rs:950-1014`: "a fresh boot's immediate first tick
adds nothing").

### D9 — fixture seeding: how a test produces an *awaiting* occurrence (decision: real engine tick delivery, deadline-polled — never a hand-minted delivery row)

`active_notifications` requires a delivery receipt
(`is_delivered`, domain `reminders.rs:1765+`), and there is no
`StateCommand` that records one (deliveries are the state actor's
tick batch, `taskboard-state/src/actor.rs:1817-1834`). The
deterministic hermetic path is the E-series' own
(`cli_reminders.rs:880+`):

1. Boot the session (`common::booted_app` + `common::session_pair`,
   hermetic `standalone_config` + `forbidden_store`, the T7 shape in
   `cli_timers.rs:354`).
2. `app.engine.execute(StateCommand::CreateAdhocAlarm { when:
   AdhocWhen::At(captured_now - 1 min), insistence: Alarm })` — the
   fixture's `now` is captured once at test start; the `--at`
   equivalent instant is anchored relative to it (the clock-seam law,
   testing_strategy §6.1: relative oracle, anchored fixture).
3. Poll
   `state.reminders.deliveries.contains(ReminderRef::Adhoc(id))`
   with `common::wait_until` (a deadline predicate — the sanctioned
   determinism tool; the engine's boot-first-tick/immediate-wake law,
   `actor.rs:497-530, 857-868`, delivers a past-due alarm without
   any sleep).
4. The alarm is now delivered ∧ un-dismissed ∧ `Insistence::Alarm` →
   an awaiting window row.

For S2 (empty) no seeding beyond the fresh boot; for the filter leg
of S1 seed a second `Insistence::Normal` alarm alongside and assert
it does not appear (the producer's own unit test already pins this,
`presentation.rs:5928`, but the CLI leg proves the projection's
wiring, not the fold — one behavior, layered tests per AGENTS §5's
routing law: this is the routing layer's test).

## 3. Sequencing / TDD order (stage 2 implements in this order)

1. **Red**: write the three `us6_*` tests in
   `crates/taskboard-app/tests/cli/cli_timers.rs` first. They do not
   compile against the current tree (`TimersCmd::Occurrences` and the
   projection types do not exist) — that compile failure is the red
   evidence. Run the suite once **before** the implementation
   (`scripts/memory-gate.sh cargo nextest -p taskboard-app
   --test cli_timers us6` spelling through the gate) and capture the
   failure output verbatim for the commit body.
2. **Green — one implementation commit**: `TimersCmd::Occurrences`
   (cli.rs) + `TimersInvocation::Occurrences` + `occurrences`/
   `occurrences_on`/`occurrence_rows`/`render_text_occurrences`
   (commands/timers.rs) + `TimerOccurrences`/`TimerOccurrenceRow`
   (commands/output.rs), with the tests, in ONE commit (the binding
   constraint: no deliberately-red commit; the red evidence lives in
   the commit body).
3. **Fast gate** (through `scripts/run-quality-gates.sh`): fmt,
   clippy `-D warnings`, nextest workspace, doc tests, cargo deny.
4. **ux-coverage self-check**:
   `scripts/ux-coverage.sh .artifacts/plans/2026-12-07-cli-read-only-twins-dispatch-plan.md --gate`
   must read W-8 + US-6 FOUND/BOUND, other chunks' rows MISSING (the
   stated steady state).
5. Bookkeeping: census and #807 are chunk 7's — untouched.

## 4. Fixtures & clock discipline

- **Hermetic session**: `common::tempdir()` +
  `common::standalone_config(dir, "us6.db")` + `common::forbidden_store()`;
  `common::booted_app` + `common::session_pair`; dispatch through the
  real `dispatch_line` after `Cli::try_parse_from` (the T7 /
  `cli_tasks_json.rs:24-34` convention — real argv through the real
  clap surface).
- **Clock anchoring** (the clock-seam law, testing_strategy §6.1–6.2):
  the only clock-dependent oracle is the fixture's past-due `--at`
  stamp — anchored relative to one captured `now` (`now - 1 min`,
  D9). The assertions are structural and state-truth-only (fire
  instant equality against the delivered receipt's occurrence, row
  arity, insistence equality, byte-identity) — no free sleep, no
  pinned today's date, no wall-clock window math. The one
  `wait_until` poll is the sanctioned deadline predicate, not a sleep
  (it waits on a delivery fact, then the state is terminal).
- **No new shared fixtures**: everything needed exists in
  `tests/common/mod.rs` (`booted_app`, `session_pair`, `vec_io`,
  `one_json_line`, `error_envelope`, `standalone_config`,
  `forbidden_store`, `tempdir`, `wait_until`). If anything looks
  copy-worthy between test binaries, it moves to `common/mod.rs` —
  never duplicated (the >3% duplication gate).

## 5. Test catalogue (names fixed by the dispatch plan's W-8 row; exact paths the ux-coverage gate reads)

All in `crates/taskboard-app/tests/cli/cli_timers.rs` (the acceptance
names the existing suite; no new test binary — the timers family's
suite is where these belong and the unweakened-suite list already
covers it):

| Test | Journey | Asserts (structural/typed only) |
|---|---|---|
| `us6_s1_occurrences_lists_the_awaiting_rows` | US-6/S1 | seeded awaiting Alarm alarm (D9): one JSON line, `occurrences.len()==1`; row's `alarm_id` == the created id, `occurrence` == the delivery's occurrence instant, `title` == the label, `insistence` == `"alarm"`; the Normal-insistence control alarm seeded alongside is absent (the filter rides the projection); text lane arity == 1 row line + no empty line. Exit 0. |
| `us6_s2_empty_awaiting_set_is_a_typed_empty` | US-6/S2 | fresh boot, no alarms: exit 0; `--json` one line with `occurrences == []`; text lane one line (the honest empty). |
| `us6_s3_second_read_is_identical_and_the_journal_untouched` | US-6/S3 | two `--json` dispatches: both exit 0, one line each, byte-equal; `AppState` equality across the reads (D8 leg 2) — deliveries, dismissals, reflection entries, `last_updated` all unchanged. |

Sub-legs deliberately **not** separate tests (one behavior, one test,
lowest layer): the producer's filter and ordering are already pinned
by `presentation.rs::alarm_window_rows_follow_the_domain_view_filtered_to_alarm`
(:5928) and the canonical-sort unit; the projection's pure mapping
gets its unit inside `commands/timers.rs`'s existing `#[cfg(test)]`
module only if stage 2 finds a branch worth pinning beyond the
integration rows (no speculative tests — do not re-test the fold).

Unweakened suites (dispatch §4.8): `cli_timers.rs` (this chunk's own
home — T1–T7 + render pins stay verbatim), `cli_breaks.rs`,
`cli_tasks_json.rs`, `cli_output.rs`, `cli_exit_codes.rs`,
`cli_repeat.rs`, `cli_ipc.rs` (the relay rows), `cli_standalone.rs`,
the `cli.rs` unit tests. A weakening of any is a stage-3 finding.

## 6. Exit-code rows (#1230 table)

- `timers occurrences` on a booted session: 0 (every state, including
  the empty one — D6).
- Boot/lane failure (daemon-down on the IpcOrLocal relay, config,
  storage): the family's existing typed `CommandError` kinds →
  `report_to` envelope on stderr, exit 1 (unchanged behavior, no new
  row needed in `cli_exit_codes.rs` — the read adds no new exit
  class; adding one would be a duplicate of the relay rows the
  ipc suite already pins).
- Clap usage error: 2 (global grammar only; no verb-level conflicts
  exist to pin).

## 7. Commit sequence (stage 2 executes; every commit green on its own)

1. `feat(cli): the timers occurrences read verb` — ONE commit
   carrying tests + implementation together (cli.rs variant, timers.rs
   read path + render + collapse arms + lanes, output.rs projection,
   the three `us6_*` tests). Body carries: the red-run evidence
   (verbatim compiler/test failure from step 1 of §3), the
   display-only law ("dispatches nothing, records no delivery"),
   the one-fold producer citation, and the journey tokens
   (US-6/S1..S3, W-8). Never `--no-verify`; hooks run the gated
   clippy.
2. No other commits. No docs commit, no census commit (chunk 7's),
   no plan amendment unless a deviation forces one (then
   `docs(plan): …` with a body, before the feat commit).

## 8. Gates & evidence stage 2 must carry

- The fast gate green through `scripts/run-quality-gates.sh` (fmt /
  clippy `-D warnings` / nextest workspace / doc tests / deny), with
  per-gate results quoted in the report — and any lock deferral
  reported as "gate deferred: lock held by <holder>", never bypassed.
- The red-run transcript (pre-implementation failure) quoted in the
  feat commit body — the TDD evidence the binding constraint demands.
- `scripts/ux-coverage.sh .artifacts/plans/2026-12-07-cli-read-only-twins-dispatch-plan.md --gate`
  verdict: W-8 + US-6 FOUND/BOUND.
- No sleeps anywhere in the diff (`grep -n "time::sleep" ` over the
  changed files returns nothing); no text assertions beyond canonical
  data forms; no rustfmt-vertical tables; no helper copied between
  test binaries.
- Help texts in user language (D1's law) — quoted once in the report
  so stage 3 can check without re-deriving.

## 9. Stage-3 traps (review's functional focus, from dispatch prompt 5.3 + this plan's decisions)

1. **The display-only invariant is the chunk's cardinal law**: a read
   that dispatches a `StateCommand`, records a delivery/dismissal,
   touches mute, or grows any state is the defect. Verify the S3 test
   proves whole-state equality (D8), not just "exit 0 twice".
2. **Exactly one window fold**: `alarm_window_rows` called verbatim.
   A re-derived/filter-copy of `active_notifications` in the app
   crate is the fork-drift finding (dispatch §2's one-projection
   law); so is any widening of the filter "to cover reminder anchors"
   (D3's deviation — the asymmetry lives in #1893, not here).
3. **One render instant**: a second `Utc::now()` inside the row fold
   or render is a finding (the DueContext law, output.rs:107-120;
   `list_on`'s capture-at-command-layer comment).
4. **Byte-identity by construction**: any now-derived field
   (`remaining`, `overdue`, an elapsed phrase) in the JSON projection
   breaks S3's construction argument — a finding even if the test
   happens to pass.
5. **Anchor honesty**: rows carry the reminder ref + alarm id; a
   constant decorative `anchor` field or a speculative anchor enum
   with one populated arm is dead-shape drift (D2).
6. **Fixture determinism**: the past-due stamp anchored to a captured
   `now`; the delivery wait is a `wait_until` deadline predicate; any
   `tokio::time::sleep` or fixed-duration wait in the diff is a
   finding (AGENTS §5).
7. **Suites unweakened**: `cli_timers.rs` T1–T7 + render pins,
   `cli_breaks.rs`, and the dispatch §4.8 list verbatim.
8. **Routing untouched but compiler-forced**: `Timers` stays in the
   `IpcOrLocal` arm; the new invocation variant must appear in BOTH
   `timers_command` and `timers_line` (a `collapse` variant missing
   from one lane cannot compile — verify no `_ =>` catch-all swallowed
   the new arm silently).
9. Code-quality mandate (prompt 5.3 §3): naming, constraint-stating
   comments, single level of abstraction per body, no speculative
   generality, AGPL-3.0-only SPDX (all touched files already carry
   it), `#![forbid(unsafe_code)]` untouched.

## 10. Risks

- **Tick-timing of the fixture delivery** (D9): the engine's
  immediate-wake law is pinned by the E-series, but if a hermetic
  standalone boot's first tick misses a *created-past-due* alarm
  (a path E1 exercises for rules, not alarms), the `wait_until`
  deadline fails loudly and the fix is fixture-side (create at `now`
  then set `fire_at` past via a second command) — never a sleep.
  Recorded so stage 2 does not reach for a timing band-aid.
- **`ReminderRef` serde on the wire** (D2): the external-tag form is
  stable within the repo's unversioned payload contract (ADR 0009:
  internal-but-scriptable, explicitly not versioned-guaranteed);
  scripts relying on it are accepted posture for every existing
  projection that rides domain enums.
- **Duplication gate**: the three tests share the seeding steps; keep
  the seed steps inline in the one test binary (cross-binary sharing
  is what the gate hunts; a same-binary local fn is fine — but prefer
  folding S1's seed into a small local helper over reaching into
  `common/mod.rs` for something only timers uses).

## 11. Estimated diff size

~330–400 lines total:

- `crates/taskboard-app/src/cli.rs`: ~10 (the variant + doc).
- `crates/taskboard-app/src/commands/timers.rs`: ~90 (invocation
  variant, collapse arm, `occurrences`, `occurrences_on`,
  `occurrence_rows`, `render_text_occurrences`, both lane arms).
- `crates/taskboard-app/src/commands/output.rs`: ~35 (the two
  projection types).
- `crates/taskboard-app/tests/cli/cli_timers.rs`: ~200–250 (the three
  journey tests + seeding).
- No other files. Zero goldens, zero `.slint`, zero domain/state
  crate changes.

## 12. Deviations from the dispatch plan (each with a recorded reason)

1. **"Both anchor kinds" narrowed to the window's alarm-anchored rows
   (D3)**: the window's fold is alarm-anchored by derivation
   (`presentation.rs:3291-3304`); forcing reminder-anchored rows
   would fork the fold the plan's own §2 law forbids. The underlying
   window-vs-ladder asymmetry is filed as backlog issue #1893.
2. **Projection carries no constant `anchor` field (D2)**: the
   contract table's "anchor kind" is carried as the reminder ref +
   alarm id — honest data, not a decorative constant.
3. **Tests land in the existing `cli_timers.rs`, not a new binary**
   (the dispatch's acceptance names `tests/cli/cli_timers.rs` for
   us6_s1..s3 — this is compliance, not deviation; recorded because
   chunk 4's W-7 row invented a new file and stage 2 might otherwise
   copy that pattern).
4. **No new exit-code row in `cli_exit_codes.rs`** (§6): the verb adds
   no new exit class; the relay/boot refusal rows already pin exit 1
   for the family. Adding a duplicate row would re-test routing at
   the wrong layer (AGENTS §5's one-behavior-one-test law).
