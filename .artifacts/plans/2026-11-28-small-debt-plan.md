# Plan — the small gate, engine and docs debt chunk (#1594, #1585, #1558, #1567, #1579)

> **Stage-2 outcome log (2026-11-28)** — all five issues implemented,
> one commit each, hooks green on every commit:
> plan `8072230c`; #1594 `26625baa`; #1585 `6f50e246`; #1558
> `5971bbc8`; #1567 `7d405c05`; #1579 `15934612`.
> Environment note: the dispatched worktree vanished mid-stage under
> another agent's doctor sweep (it was clean, zero commits — nothing
> lost); it was re-created per AGENTS §8 off the fetched `origin/main`
> `2d2eaf46` (four commits ahead of the dispatched `aaee4b3c`; none
> touch this chunk's files). Red/green evidence:
> - #1585: self-test 32 RED pre-fix (the unescaped pattern matched the
>   `FixtureXTap` witness in the new `plan-tokmetachar.md` fixture —
>   proven against the witness symbol line, not fixture prose), GREEN
>   post-fix; self-test cases 1–31 **byte-identical** between the
>   pre-fix script (run beside a HEAD-fixture copy under /var/tmp) and
>   the post-fix run (`diff` of the 31 lines: empty); full `--self-test`
>   exit 0, 32/32 PASS.
> - #1558: `k8_completed_report_from_a_restarted_actor_reaps_the_stale_offline_episode`
>   RED pre-fix (phase read `SyncPhase::Offline`, expected
>   `Failed { Network }`), GREEN post-fix; full taskboard-state suite
>   225/225 PASS. No `SystemEvent` change — the stop condition never
>   fired.
> - #1567: property GREEN on current production code (test-only commit;
>   the first draft's law-(d) length assert was itself wrong — the
>   converged count equals the *in-window subset* count, fixed before
>   commit). Not run under miri here.
> - #1579: probe tests pass unchanged; today golden matrix compares
>   clean (`git status` on `tests/goldens/`: empty); 23 timer-named
>   journey/probe tests PASS. Deviation recorded: the extraction unit
>   is `TimerWhenField` (the commit seam), not the issue's whole-block
>   `TimerCreationFields` — Slint layouts have no runtime direction, so
>   a single whole-block component would re-introduce the duplication
>   it removes (details in the commit body).
> Gate: `scripts/run-quality-gates.sh cargo nextest run --workspace`
> (the stage-2 flock gate) — see the stage-2 report for its result; the
> full AGENTS §10 suite is the dispatcher's between stage 2 and
> stage 3.

Stage 1+2 (planning + implementation, compressed), branch
`chore/gate-engine-small-debt` off `origin/main` `2d2eaf46` (re-created
mid-stage after the first worktree vanished under another agent's doctor
sweep; the branch carried zero commits, nothing was lost; doctor run —
resources green: 138G disk, 21.4G MemAvailable).

One commit per issue, standalone, through the hooks. No push, no PR
(stage 3 owns that). Gate inside this stage: pre-commit hooks +
`scripts/run-quality-gates.sh cargo nextest run --workspace`; the full
AGENTS §10 suite is the dispatcher's, between stage 2 and stage 3.

## #1594 (docs, ui): state the icon policy — the IconKind set is OPEN

- Recorded reality: `docs/architecture.org:538` "the closed =IconKind=
  enum" (no icon font, D19/r4 §2 d1); `docs/widget_interactions.org:283`
  "the =IconKind= vocabulary gate". `docs/ux_planning.org` has **no**
  icon-vocabulary clause (grep over icon/vocabular on `2d2eaf46`) — per
  the issue's conditional, no edit there.
- Decision: use the issue body's policy text verbatim in substance — the
  set is open by default: an icon is added whenever it improves the
  visual result; additions go through the existing vocabulary gate
  (vendored asset + `IconKind` variant + asset/lint checks) with the
  improvement named in the commit body; "closed" describes the type
  shape, never a design constraint. One or two sentences per doc; no
  history rewrites in old plans. Cite the 2026-11-28 operator ruling.
- Test: docs only; grep gate that the stale "closed" phrasing no longer
  reads as a prohibition.
- Stop conditions: none expected.

## #1585 (ci): `tok_match` must escape ERE metacharacters like `adapter_match`

- Recorded reality: `scripts/ux-coverage.sh` `tok_match` (line ~265)
  builds `re=${tok//_/[-_]}` unescaped; `ere_sep_widen` (line ~289,
  #1577, self-test 31) escapes every non-`[A-Za-z0-9_-]` char before the
  same widening. Same latent over-match class: a token carrying `.` (or
  `+`, `(`) widens into the any-char wildcard and can match a `.slint`
  symbol that differs beyond separator drift.
- Decision: route `tok_match`'s pattern through `ere_sep_widen` exactly
  as `adapter_match` does; update `tok_match`'s stale comment ("no regex
  escaping is needed" is no longer true).
- Test (RED first): new fixture plan `plan-tokmetachar.md` + self-test
  32 — a wiring callback cell carrying `.` (`habit-edit.asked`) must
  stay MISSING against a slint tree that holds a separator-drifted
  symbol the unescaped pattern would falsely match; with the current
  code the case is RED (match found), with the fix GREEN (MISSING).
  Self-test cases 1–31 must stay byte-identical (`--self-test` full
  run, all PASS). The slint fixture tree gets the minimal extra symbol
  only if the existing tree cannot produce the over-match; otherwise
  reuse `tree/` untouched.
- Stop conditions: none expected.

## #1558 (architecture): reap the offline-episode set on positive evidence

- Recorded reality: `crates/taskboard-state/src/actor.rs` —
  `lost_connectors: HashSet<ConnectorId>` (~:484) inserted on
  `SystemEvent::ConnectorLost` (~:683), removed only on
  `ConnectorRestored` (~:699). The sync actor emits `ConnectorRestored`
  only from its own `was_offline` latch
  (`crates/taskboard-sync-nextcloud/src/actor.rs` ~:906): an actor that
  dies mid-outage and is re-attached starts `offline: false`, its first
  successful cycle emits no `ConnectorRestored`, and the stale entry
  then over-holds `Offline` on later `Failed { Network }` verdicts
  (`ingest_sync_report` ~:1232 keys the Offline hold off the set).
- Decision: **no new `SystemEvent` is needed** — the engine-side stop
  condition does not fire. A successful cycle (`SyncReport::Completed`)
  from a connector is already decisive evidence that its transport is
  up; the engine reaps the connector's episode entry when it ingests a
  `Completed` report from it. Soundness: during a genuine outage no
  `Completed` reports arrive, so live episodes are untouched; when
  transport genuinely recovers the actor emits `ConnectorRestored`
  anyway (its latch is set), so the two paths are idempotent. This
  resolves the stale-restart shape (new instance's first success clears
  the orphaned entry) without a domain-crate change.
- Test (TDD, RED first): engine-suite test — seed a bound board, settle
  Idle, deliver `ConnectorLost` (rows hold `Offline`), then deliver a
  `Completed` report **without** `ConnectorRestored` (the actor-died-
  and-restarted shape), then a `Failed { Network }` report. RED: phase
  reads `SyncPhase::Offline` (stale entry over-holds). GREEN: phase
  reads `SyncPhase::Failed { last_error: Network }` — typed outcomes,
  paused time, `eventually` polling only.
- Stop conditions: if the honest fix had required a new `SystemEvent`
  variant, STOP on that part, record the finding + design on #1558 and
  leave the issue open — not triggered.

## #1567 (testing): the habit-events lane's union+GC convergence proptest

- Recorded reality: `crates/taskboard-domain/src/appdata.rs` —
  `union_habit_events` (~:2021, per-key set-union, tombstone slot keeps
  the greater `deleted`, Verbatim never displaced),
  `lane_gc_old_habit_events` (~:3029), `habit_event_cutoff` (~:2893);
  deterministic convergence test
  `the_events_lanes_union_gc_converge_to_the_in_window_set` (~:7921);
  legacy randomized form `the_retention_window_is_one_window_across_union_and_gc`
  (~:6744) runs the shape over `habit_log`, not `habit_events`.
  Conventions: `crate::test_support::proptest_config(n)`,
  `habit_strategy()`, `naive_date_strategy()`, regressions under
  `crates/taskboard-domain/proptest-regressions/`.
- Decision: mirror the legacy property over `habit_events`, expressing
  exactly the deterministic test's law: for 2–4 random documents
  (random events with random offsets around `today`, mixed
  tombstoned/untombstoned), (a) `union` is commutative, associative and
  idempotent over the section; (b) `lane_gc_old_habit_events` is
  wire-only (input untouched); (c) union-then-GC equals GC-then-union
  (`gc(a ∪ b) == gc(gc(a) ∪ b) == gc(a ∪ gc(b))` — GC never resurrects,
  union never arbitrates); (d) the converged map is exactly the
  in-window set of the union. Config: `proptest_config(64)` like the
  legacy property; deterministic seeds only (the workspace convention —
  no RNG seed pinning; failure persistence via the regressions file).
- Test: the property itself, RED is not applicable (pure test-only
  addition — it must pass on current production code; if it fails, that
  is a production bug and the AGENTS §5 rules apply).
- Stop conditions: none expected.

## #1579 (ui): timers creation-row duplicated field block

- Recorded reality: `crates/taskboard-ui-slint/ui/compositions/timers.slint`
  — the stacked arm (~:417) and the wide arm (~:461) each carry a
  TextField pair + SegmentedControl + validity caption with
  byte-identical bindings (deliberate, #1578). Probe ids are seams:
  `TimersSection::stacked-*` / `::wide-*` / `::label-field`
  (`tests/probes/timers_row_probe_tests.rs`). Conflict check: `git diff
  origin/main...fix/ui-ux-review-polish -- .../timers.slint` is EMPTY —
  no overlap; proceed.
- Decision: the issue's single `component TimerCreationFields` serving
  both arms is not reachable in Slint — the arms differ in *layout
  direction* (VerticalLayout vs HorizontalLayout) and Slint layouts have
  no runtime direction, so one component cannot be the whole block
  without re-introducing an inner conditional (the same duplication).
  The honest extraction unit is the duplicated *commit seam*: a private
  `component TimerWhenField inherits TextField` (the large duplicated
  block: placeholder/label/validity bindings, the `accepted` commit
  callback that clears both fields and re-seats the rung, the `edited`
  seam) with the arm-specifics as properties — `label-text` two-way
  bridged to the sibling field at the instantiation site,
  `create-accepted` / `when-edited` callback properties wired to the
  section, `when-validity` property. Element ids are assigned at the
  instantiation site (`stacked-when-field := TimerWhenField { ... }`),
  so every probe id and both arms' renders stay identical.
- Test: goldens must NOT change (golden compare run; a changed golden is
  a finding); `timers_row_probe_tests` pass unchanged.
- Stop conditions: if the goldens change or the probe seams break, STOP
  and record on the issue instead of forcing it.

## Discipline (binding — docs/agent_dispatch.org; restated verbatim in the stage-3 prompt)

A subagent is killed after ~600s without observable activity.
**Long-command discipline**: (1) *The coverage trio never runs inside a
subagent*: a stage-2/stage-3 agent's gate is the pre-commit hooks
(automatic) plus `scripts/run-quality-gates.sh cargo nextest run
--workspace` (flock-safe; background + poll with useful work between
polls if needed); the dispatcher runs the full AGENTS §10 suite between
stage 2's landing and stage 3's ship. *Flock-deferral rule: when the
gate lock is contended and no other useful work remains, never block —
commit all landed work, report "gate deferred: lock held by <holder>",
and end the stage; the dispatcher runs the gate.* (2) *Stage 3's scope
ends at PR-open*: push, open the PR, report — the dispatcher owns
`gh pr checks --watch`, `mergeStateStatus CLEAN`, teardown, and
at-merge issue closures. (3) *Any command expected over ~5 minutes runs
backgrounded* with short interleaved polls and useful work between
polls — commit all landed work BEFORE any wait. Large scratch under
/var/tmp, never /tmp. (4) *Every agent-launched cargo invocation routes
through `scripts/memory-gate.sh`* — nothing bare. (5) *Stage prompts
restate this discipline verbatim.* **Never commit with `--no-verify` or
any hook bypass.** Never let a test or binary you run touch the user's
real taskboard data (isolated config/data dir under /var/tmp; the
helpers plant `TASKBOARD_TEST_SANDBOX`). **The required SonarCloud
quality gate fails a PR whose NEW code has more than 3 % duplicated
lines.** Out-of-scope findings become `backlog:` GitHub issues (or
comments) immediately (AGENTS §7; search first).

## Stage-3 REVIEW prompt (paste-ready, verbatim)

You are the STAGE 3 (REVIEW) agent for the chunk "small gate, engine
and docs debt" in the taskboard repo (GitHub: D4id4los/taskboard),
branch `chore/gate-engine-small-debt`, five commits, one per issue:
#1594 (docs icon policy), #1585 (ux-coverage `tok_match` ERE escaping +
self-test 32), #1558 (engine offline-episode reap on `Completed`
reports), #1567 (habit-events union+GC convergence proptest), #1579
(timers.slint `TimerWhenField` extraction). The plan is
`.artifacts/plans/2026-11-28-small-debt-plan.md`; read it first.

Your job: review each landed commit against the plan, verify with your
own eyes, fix nothing silently — findings either block the PR (report
back) or become comments/issues.

Per issue, verify:
- #1594: the two docs edits state the open-set policy with the 2026-11-28
  ruling attributed; `docs/ux_planning.org` untouched (no icon clause
  exists); no old plan files rewritten.
- #1585: self-test 32 is RED against the pre-fix `tok_match` (check out
  the parent commit of the `fix(ci)` commit and run
  `bash scripts/ux-coverage.sh --self-test` — case 32 must FAIL there,
  all others PASS) and GREEN on the branch tip; cases 1–31 byte-identical
  between the two runs (diff the full self-test outputs).
- #1558: read the new engine test, confirm it is RED on the parent of
  the `fix(state)` commit (`scripts/memory-gate.sh cargo nextest run -p
  taskboard-state <the test>`) and GREEN on the tip; verify the reap is
  on `SyncReport::Completed` evidence only and cannot drop a live
  episode (no `Completed` reports arrive mid-outage); verify no
  `SystemEvent` change was made.
- #1567: the proptest expresses commutativity/associativity/idempotence,
  wire-only GC, union-then-GC == GC-then-union, and exact in-window
  convergence; runs under `proptest_config(64)`; regressions file
  unchanged except as proptest itself wrote it.
- #1579: `git diff` the `refactor(ui)` commit — the arms' rendered
  bindings unchanged; the golden compare run and unchanged; the probe
  tests pass unchanged (ids live at instantiation sites).

Gates you run (subagent discipline): pre-commit hooks (automatic),
`scripts/run-quality-gates.sh cargo nextest run --workspace`, the
ux-coverage self-test, the golden compare. Then: push the branch, open
ONE PR to `main` (`<type>(<module>)`-clean commits already on the
branch), report the PR URL and `gh pr checks` state, and STOP — the
dispatcher owns the watch, teardown, and at-merge issue closures.

Discipline (binding — docs/agent_dispatch.org): A subagent is killed
after ~600s without observable activity. **Long-command discipline**:
(1) *The coverage trio never runs inside a subagent*: a stage-2/stage-3
agent's gate is the pre-commit hooks (automatic) plus
`scripts/run-quality-gates.sh cargo nextest run --workspace` (flock-safe;
background + poll with useful work between polls if needed); the
dispatcher runs the full AGENTS §10 suite between stage 2's landing and
stage 3's ship. *Flock-deferral rule: when the gate lock is contended
and no other useful work remains, never block — commit all landed work,
report "gate deferred: lock held by <holder>", and end the stage; the
dispatcher runs the gate.* (2) *Stage 3's scope ends at PR-open*: push,
open the PR, report — the dispatcher owns `gh pr checks --watch`,
`mergeStateStatus CLEAN`, teardown, and at-merge issue closures. (3)
*Any command expected over ~5 minutes runs backgrounded* with short
interleaved polls and useful work between polls — commit all landed
work BEFORE any wait. Large scratch under /var/tmp, never /tmp. (4)
*Every agent-launched cargo invocation routes through
`scripts/memory-gate.sh`* — nothing bare. (5) *Stage prompts restate
this discipline verbatim.* **Never commit with `--no-verify` or any
hook bypass.** Never let a test or binary you run touch the user's real
taskboard data (isolated config/data dir under /var/tmp; the helpers
plant `TASKBOARD_TEST_SANDBOX`). **The required SonarCloud quality gate
fails a PR whose NEW code has more than 3 % duplicated lines.**
Out-of-scope findings become `backlog:` GitHub issues (or comments)
immediately (AGENTS §7; search first).
