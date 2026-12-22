# Plan — the recur-task journey fixture recipe into ONE shared staging helper (#2189)

- **Date**: 2026-12-22
- **Kind**: stage-1 chunk plan (single-issue chunk, three-stage protocol:
  planning → implementation → review). One staging-only refactor commit
  is prescribed; no behaviour, no test names, no assertions change.
- **Issue**: [D4id4los/taskboard#2189](https://github.com/D4id4los/taskboard/issues/2189)
  — `backlog: the recur-task journey fixture recipe repeats inline four
  times in pause_span_journeys — factor a shared staging helper`
  (labels at filing: `backlog`, `testing`, `p3`, `effort:low`,
  `scope:existing`).
- **Branch / base**: `test/pause-span-recur-fixture-2026-12-22`, cut at
  `origin/main` = `72b57ae09` (worktree
  `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-pause-span-recur-fixture-2026-12-22`).
- **Related open PR**: #2188 (`fix/timer-setter-keyboard-takeover-2026-12-21`,
  merge-held) carries its own file-local copies of the same recipe. This
  plan's landing-order analysis covers both orders; §9 records the
  follow-up issue filed for PR #2188's post-landing migration.

## 1. The measured reality

All numbers below were measured in this worktree at `72b57ae09`. The
dispatch message's premise that main's `pause_span_journeys.rs` is
"678 lines" is stale: the file at this base is **936 lines**, and the
issue's four line citations (`:609`, `:691`, `:758`, `:841`) land
exactly on the four `RecurRule` literals. The issue's numbers are the
accurate ones.

**M1 — the recipe and its four inline copies.** The recipe is the
series-pause legs' staging preamble: `fixture::journey_state_at(fixture::PINNED_NOW)`
+ `let task = fx.task0;` + the daily `RecurRule` literal (fresh v7
series id, `anchor: pinned_today()`, `Daily { every: 1 }`, `bound:
None`, nothing paused) cloned onto task0's row + the frozen render-clock
`UiSettings { clock: Some(PINNED_NOW), ..default }` + the
`support::harness::run_journey_with_settings(state, settings, …)` call.
The four copies in
`crates/taskboard-ui-slint/tests/journeys/pause_span_journeys.rs`:

| # | test | staging lines (byte-identical block) | `RecurRule` literal |
|---|---|---|---|
| 1 | `the_series_picker_routes_the_staged_start` | 607–627 | :609 |
| 2 | `the_series_pause_past_through_refuses_and_holds_the_editor_open` | 689–709 | :691 |
| 3 | `the_series_pause_future_through_still_dispatches_and_closes` | 756–776 | :758 |
| 4 | `the_series_pause_disarm_resets_the_editing_facts` | 839–859 | :841 |

`diff`-verified: the four 21-line staging blocks are **byte-identical**
(`diff <(sed -n 607,627p) <(sed -n 689,709p)` etc. — all empty). What
varies between the copies: **only the leg closure** (and incidental
comment wording). The in-journey mount+arm sequence that follows the
staging in all four legs — `NavFocusBoard`, `NavFirstItem`, `TaskEdit`,
`advance_time(0)`, `invoke_task_recur_pause_asked()`,
`advance_time(0)`, `assert!(…recur_pause_open…)` — is also
code-identical across the four (copy 2 wraps it in a scoped block;
comments differ). No copy varies the task, the rule, the settings, or
the runner.

**M2 — the same recipe elsewhere in the workspace.** Grepping every
`RecurRule {` construction under `crates/taskboard-ui-slint/tests/`:
no other file carries THIS recipe at base.

- `tests/support/fixture.rs:783-798` — the fixture factory's own task2
  rule (fixed series id `0x5EED`, anchor `now.date_naive()`); substrate,
  not a test-local copy.
- `tests/journeys/golden_visuals.rs:2770-2790`
  (`stage_daily_series_on_first_task`) — the golden tier's byte-stable
  staging (fixed series id so the assembled echo's JSON is
  deterministic); a different recipe by documented design.
- `tests/journeys/task_detail_card_and_overlay_journeys.rs:159, 249,
  1167, 1632` — `golden_state()` + every-2/every-3 rules with fixed
  series ids/anchors + plain `run_journey`; different fixture, different
  runner.
- `tests/journeys/journeys_support.rs:801-814` (`seed_daily_recur`) —
  every-2, series 42, fixed anchor 2026-10-05; seeds a rule only (no
  state mint, no settings, no runner), so it is a *neighbour* of the
  recipe, not a copy, and stays untouched.

PR #2188's branch adds the recipe to
`m3b_overlay_stacking_journeys.rs` as file-local helpers
(`run_series_pause_journey` :1868, `daily_recur_rule` :1849, plus the
`series_pinned_today` twin :1843 and the `arm_series_pause` mount :1822
they consume; five call sites :1899/:1928/:1955/:1977/:2016). The
branch does **not** touch `pause_span_journeys.rs`
(`git diff origin/main...origin/fix/timer-setter-keyboard-takeover-2026-12-21
--name-only | grep pause_span` → empty), so this chunk is implementable
on today's main with no collision, exactly as the dispatcher verified.

**M3 — the support module today.** `tests/journeys/journeys_support.rs`
(923 lines) is the journeys binary's shared per-suite module (#1566)
and already houses promoted fixture helpers with recorded dedupe
reasons: `two_board_state_pinned` (shared by batch3a1 + m3b overlay,
`#1817`'s SonarCloud verdict), `weekly_habit_on` ("one builder, the
Sonar new-code dedupe"), `mount_alarm_window` ("hoisted from the two
verbatim member copies after the SonarCloud new-code duplication gate
flagged them", Decision 26.5/#1893), `mask_facts` ("promoted so the
quota walk's legs (#2102) call ONE definition"). It imports everything
the helper needs (`fixture`, `Harness`, `UiSettings`, `ActionId`,
`crate::support`). The procedural precedent is commit `361bb2127`
(`refactor(ui-slint): share the alarm-window mount helper and applier
(#2034)`): helper hoisted into `journeys_support.rs`, parameterised so
call sites pass what the deleted local copy built inside, one atomic
commit, "no behaviour change … byte-identical … no test edited except
routing its calls through the shared helper".

There is **no existing helper the recipe can simply call**: the nearest
neighbours are `seed_daily_recur` (M2, different rule shape, no
staging) and the harness runners (`run_journey_with_settings`,
`tests/support/harness.rs:437`) which the recipe itself wraps. The
habit-twin staging in this same file — `pause_journey(seed, job)`
(:80-96) — is the file's own factored-recipe shape, but it mounts the
*habit* fixture with the no-escape runner; it is not this recipe.

**M4 — the anchor vocabulary.** The copies' anchor comes from this
file's `pinned_today()` (:98-102) =
`fixture::harness_calendar().today(fixture::PINNED_NOW)` — the
adapter-derived calendar, documented "the seeds' and expectations'
shared date vocabulary — never the wall clock". PR #2188's twin
`series_pinned_today()` = `fixture::PINNED_NOW.date_naive()`. The two
**coincide at the pin under the default calendar**: `PINNED_NOW` is
2026-11-06 12:00 UTC (`fixture.rs:628-634`), `SettingsSnapshot::default().day_start_time`
is `NaiveTime::MIN` (`settings.rs:758`), `UiSettings::default().boot_offset`
is UTC (`src/lib.rs:126-135`) — both spellings yield 2026-11-06. They
are different *vocabularies* (calendar-derived vs raw UTC date); the
chunk unifies on the calendar one (D4).

**M5 — the test inventory.** `cargo nextest list -p taskboard-ui-slint
--test journey_suites` (measured, through the memory gate): **1229
tests** listed for the binary; `pause_span_journeys` contributes **19**
(matches the file's 19 `#[test]` attributes; no cfg-gated tests in the
module). The full sorted list is the proof-protocol baseline (§5-i).

**M6 — duplication pre-check.** `python3 -I -B
/var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10` at plan time:
`changed .rs files: 0; added lines: 0` (clean baseline). The scanner
flags added 10-line runs that also occur in a *different* `.rs` file
under `crates/` — same-file duplication is invisible to it (which is
why the four same-file copies were never flagged until PR #2188 copied
the recipe across files). After the refactor the ONE helper body in
`journeys_support.rs` must not duplicate a 10-line run elsewhere: the
`RecurRule` literal's neighbouring lines all differ from the other
sites' (fresh v7 series id vs fixed ids, calendar anchor vs fixed
dates), and PR #2188's for-loop mount spelling was deliberately chosen
(D3) so the arm block matches its shape rather than a fresh variant.

**M7 — accept-list.** `scripts/mutation-accepted.txt` has 290 lines =
header/comments + 141 mutant rows, every row under `crates/*/src/…`
(62 domain, 1 storage-sqlite, 78 ui-slint); **zero rows under any
`tests/` path** (`grep -c "tests/"` → 0) and zero rows naming
`pause_span_journeys`, `journeys_support`, or `m3b_overlay_stacking`.
A test-only chunk shifts no pins.

**M8 — goldens.** The chunk's allowed diff touches no file under
`crates/taskboard-ui-slint/tests/goldens/`; the golden capture tests
(`golden_visuals.rs`) are untouched; no `TASKBOARD_REGEN_GOLDENS` run
happens. Zero golden bytes.

## 2. The decisions

**D1 — the helper's home: `tests/journeys/journeys_support.rs`.**
Reasons: (i) the issue asks for "the journeys' support module (or a
`pause_span_journeys` file-local helper)"; only the shared module
leaves exactly one copy of the recipe in the workspace under *both*
landing orders (§ below), because PR #2188's copies live in a
*different* module that cannot import another suite's private fn.
(ii) House precedent: `journeys_support.rs` is the recorded home for
exactly this promotion (four existing helpers carry dedupe provenance
comments; commit #2034 is the procedural template). (iii) The issue's
own framing — "every future recur-bearing journey family will copy it
again" — only the shared module answers.

**D2 — the helper signature: `run_series_pause_journey(leg)`, the leg
is the only parameter.**

```rust
pub(crate) fn run_series_pause_journey<R>(
    leg: impl FnOnce(&mut Harness) -> R + Send + 'static,
) -> R
where
    R: Send + 'static,
```

Measured (M1), the only fact that varies across the four copies is the
leg closure — the task, the rule, the settings, and the runner are
byte-identical in every copy. A `task`/`rule` parameter would be
re-stated identically at all four call sites, re-creating the very
duplication this chunk removes, and would be speculative generality
(the code-quality mandate: no dead code, no speculative generality).
The "never silently picks a task or a rule" requirement is met on the
proof side: the helper stages a **fresh** `fixture::journey_state_at(fixture::PINNED_NOW)`
per call (fresh UUIDs — every leg drives its own fixture instance,
exactly as the inline copies did), and the recipe's facts are the
helper's *documented constants* (task0; the daily every-1 rule via the
named `daily_recur_rule(anchor)` mint — itself `pub(crate)` so a
future family needing a different anchor or rule composes without
touching the staging). The signature is **identical to PR #2188's
`run_series_pause_journey`** so its five call sites migrate unchanged.

**D3 — the helper body: staging + the task-detail mount + the arm,
byte-equivalent to what the legs run today.** Body (semantics; exact
text at implementation time follows this shape):

1. `let (fx, mut state) = fixture::journey_state_at(fixture::PINNED_NOW);`
2. `let task = fx.task0;` — clone the row, `row.recur =
   Some(daily_recur_rule(pinned_today()));`, reinsert.
3. `let settings = UiSettings { clock: Some(fixture::PINNED_NOW),
   ..UiSettings::default() };`
4. `support::harness::run_journey_with_settings(state, settings,
   move |harness| { … })` where the closure runs the mount+arm
   (PR #2188's for-loop spelling: `for action in [ActionId::NavFocusBoard,
   ActionId::NavFirstItem, ActionId::TaskEdit] {
   harness.handle.dispatch_action(action); }`, then
   `harness.driver.advance_time(0);`, `invoke_task_recur_pause_asked()`,
   `advance_time(0)`, the `recur_pause_open` assert, then `leg(harness)`).

Two deliberate spelling choices, semantics identical either way: the
for-loop mount matches PR #2188's `arm_series_pause` shape (making its
migration mechanical); the arm assert carries the legs' current
failure label `"the editor mounted"` (all four pause_span copies say
exactly this), so THIS chunk's assertions move verbatim. PR #2188's
arms say `"the series pause editor armed"` — on its migration the
label unifies to the shared one (a failure-message label, not an
assertion oracle; the predicate `recur_pause_open` is identical —
AGENTS §5's no-text-assertions law puts no assertion weight on the
label).

**D4 — `pinned_today()` is promoted, not re-declared.** The file-local
`pinned_today()` (:98-102) moves to `journeys_support.rs` as
`pub(crate) fn pinned_today() -> chrono::NaiveDate` (body and doc
comment verbatim); `pause_span_journeys.rs` imports it. One definition
workspace-wide, on the calendar vocabulary (M4) — the adapter-derived
"never the wall clock" seam, which is also the fixture constructor's
own vocabulary. PR #2188's `date_naive()` twin dies on migration;
value-identical at the pin (M4).

**D5 — `daily_recur_rule(anchor)` is promoted with PR #2188's exact
name and signature.** `pub(crate) fn daily_recur_rule(anchor:
chrono::NaiveDate) -> taskboard_domain::RecurRule` — fresh v7 series
id, `Daily { every: 1 }`, `bound: None`, nothing paused. Byte-equal to
PR #2188's :1849 body, so that migration is delete-and-import.

**D6 — landing-order analysis (both orders stated).**

- **(a) This chunk lands first (today's reality).** PR #2188, when it
  lands, brings the recipe's second copy (its four file-local fns).
  The follow-up — migrating them onto the shared helper — is recorded
  as **issue #2193** (filed from this plan, §9) for the dispatcher to
  carry to PR #2188's landing: either PR #2188 rebases onto the new
  main and does the tiny migration itself before merge (preferred: one
  landing, zero second copy ever on main), or a small follow-up
  `refactor(ui-slint)` chunk runs it. The migration is mechanical **by
  construction**: same helper name, same generic signature, same rule
  mint name/signature, five call sites unchanged; the deleted
  `series_pinned_today`/`arm_series_pause` bodies are subsumed; the
  only textual deltas are the two unifications already ruled (D3/D4).

- **(b) PR #2188 lands first.** This chunk's stage 2 (or stage 3's
  rebase, if it lands mid-chunk) additionally migrates PR #2188's
  landed helpers onto the shared one as a **second commit** on this
  branch. The criterion for "trivially the same recipe": the landed
  form still has the five `run_series_pause_journey(|harness| …)`
  call sites taking exactly `&mut Harness` closures with the editor
  armed, and the helper body still matches the measured staging
  (same fixture mint, same task slot, same rule modulo the
  value-identical anchor spelling, same runner, same arm sequence).
  If the landed form drifted (new parameters, different arm, different
  runner), **do not adapt in this chunk** — migrate only
  `pause_span_journeys.rs`, and #2193 carries the m3b follow-up
  instead. The dispatcher states at stage-2 dispatch time which world
  holds (one `git fetch origin && git branch -r --contains
  <pr-2188-head>` or a check of `git log origin/main --oneline |
  head`).

No open PR touches `pause_span_journeys.rs` (M2 — verified against
#2188's branch, the only open UI PR relevant here). The chunk keeps
`pause_span_journeys.rs` as a leg file and `journeys_support.rs` as
the helper file; nothing else.

## 3. The exact allowed diff (the entire allowed diff)

Two code files, one implementation commit:

1. **`crates/taskboard-ui-slint/tests/journeys/journeys_support.rs`** —
   additions only:
   - `pub(crate) fn pinned_today() -> chrono::NaiveDate` (promoted
     verbatim from `pause_span_journeys.rs:98-102` + its doc comment,
     with a `#2189` promotion note).
   - `pub(crate) fn daily_recur_rule(anchor: chrono::NaiveDate) ->
     taskboard_domain::RecurRule` (D5; doc comment names the recipe).
   - `pub(crate) fn run_series_pause_journey<R>(leg: …) -> R` (D2/D3;
     doc comment states the recipe facts and the armed-harness
     contract).
   - No new imports needed (the module already has `fixture`,
     `Harness`, `UiSettings`, `ActionId`, `crate::support`).
2. **`crates/taskboard-ui-slint/tests/journeys/pause_span_journeys.rs`** —
   - add `use crate::journeys_support::{pinned_today,
     run_series_pause_journey};`; delete the file-local `pinned_today`
     (:98-102);
   - each of the four series tests (M1 table) loses its 21-line
     staging preamble and its in-closure mount+arm head, and calls
     `run_series_pause_journey(move |harness| { …leg body verbatim… })`;
     the leg bodies (everything after the `recur_pause_open` assert,
     through each test's final statement) move unchanged except for
     the enclosing-closure indentation; copy 2's scoped block
     (`{ let window = …; … }`) dissolves into its leg body — its
     statements and assertions are unchanged;
   - everything habit-side is untouched: `state_habit`,
     `seed_pause_span`, `pause_journey`, `day_open`, and all 15
     non-series tests keep their current bytes (modulo nothing).

Nothing else: no `src/` file, no other test file, no `.slint` file, no
script, no golden, no manifest. Expected shape: `journeys_support.rs`
+≈60 lines; `pause_span_journeys.rs` −≈130 / +≈8 lines; net negative.

The branch also carries this plan's `docs(plan)` commit (`.artifacts/`
only) ahead of the refactor commit — that is the whole branch.

## 4. Proof protocol

A pure refactor has no RED/GREEN. The proof is identity-of-inventory +
green + diff-shape + zero-goldens + clean-duplication:

1. **Inventory unchanged.** Before the edit:
   `scripts/memory-gate.sh cargo nextest list -p taskboard-ui-slint
   --test journey_suites > /var/tmp/journey-suites-list-before.txt`
   and after the edit the same into `-after.txt`. Proof:
   `diff <(sort /var/tmp/journey-suites-list-before.txt) <(sort
   /var/tmp/journey-suites-list-after.txt)` is **empty**, and
   `wc -l` on both is **1229** (M5). Same names, same count — no test
   renamed, none merged, none added.
2. **Every migrated leg still drives its own fixture.** Review
   criterion, checked in stage 3: the helper stages a fresh
   `journey_state_at(PINNED_NOW)` per call (fresh UUIDs per leg); the
   helper takes only the leg (D2); no call site passes or drops a
   task/rule fact; the four legs' bodies moved verbatim (§3).
3. **The journey binary is green.**
   `scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint
   --test journey_suites` — expect `1229` passed / `0` failed (the
   helper is shared by the whole binary, so the full binary is the
   right blast radius). Long command: background it and poll with
   short checks; commit all landed work BEFORE starting the wait.
4. **Diff shape.** `git diff --name-only 72b57ae09..HEAD -- crates/`
   lists exactly the two files of §3. (`git diff --stat
   72b57ae09..HEAD` additionally shows the plan file under
   `.artifacts/` — expected.)
5. **Zero golden bytes.** `git status --short
   crates/taskboard-ui-slint/tests/goldens/` → empty AND `git diff
   72b57ae09..HEAD --stat --
   crates/taskboard-ui-slint/tests/goldens/` → empty.
6. **No new duplicated runs.** `python3 -I -B
   /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10` → only the
   summary line (`changed .rs files: 2; added lines: N; window: 10
   lines`), **no per-file `new lines in duplicated runs` output**.
   If a duplicated run appears, the helper's wording changes to break
   the run (comment wording, statement order preserved) — never the
   semantics.

Plus the standing gates, automatic and manual: the pre-commit hook
(fmt + slint token lint + mockup-token check + stage-digest check +
shellcheck + `memory-gate.sh cargo clippy --workspace --all-targets
-- -D warnings`, gated mode because `.rs` files are staged) runs on
every commit; the dispatcher runs the full AGENTS §10 suite between
stage 2's landing and stage 3's ship; CI's Code Coverage job is the
coverage oracle. No `cargo mutants`, no coverage trio, no
`--no-verify`, no edits to `scripts/mutation-accepted.txt`.

## 5. Accept-list inventory

Measured (M7): the chunk touches only test files;
`scripts/mutation-accepted.txt` carries **0 rows** for
`pause_span_journeys`, `journeys_support`, or any `tests/` path (all
141 rows are `crates/*/src/…`). Expected rows touched by this chunk:
**0**. The file is never edited in this chunk.

## 6. Golden ledger

Zero goldens change (M8): the diff touches no file under
`crates/taskboard-ui-slint/tests/goldens/`, no capture test is edited,
no regen run happens. If any golden drift were ever observed in this
chunk it would be a STOP-and-report (a test-only staging refactor
cannot legitimately move a golden byte) — and the measurement shows
none.

## 7. UX-gate statement

No UX journey plan applies. docs/ux_planning.org (§ "user-visible
capability", lines 35-40) defines the mandate's trigger as "any new
verb, badge, view, or setting a human can perceive or act on" and
exempts internals with no surface delta. This chunk's entire diff is
test-staging code inside `crates/taskboard-ui-slint/tests/`: zero
production-code delta, zero surface delta, nothing a human can
perceive or act on. It is a testing internal — the exemption's
engine/storage/sync internals clause applies in spirit, and the
exemption's letter (no surface delta) applies outright. No
`scripts/ux-coverage.sh` gate runs (there is no UX journey plan in the
origin to gate; the gate is never CI).

## 8. Out-of-scope findings (issues filed from this plan)

Found during this plan's measurement sweep; both outside #2189's
scope; both filed per AGENTS §7's standing authorization after a
search for existing issues:

- **#2193** — `backlog: migrate PR #2188's file-local series-pause
  staging helpers onto the shared #2189 helper (post-landing
  follow-up)` (`backlog`, `testing`, `p3`, `effort:low`,
  `scope:existing`). The landing-order (a) follow-up (D6): mechanical
  steps, the anchor-spelling equivalence note, the proof shape.
  The dispatcher carries #2193 to PR #2188's landing.
- **#2194** — `backlog: the habit fixture recipe (state_habit family)
  repeats nine times across six journey suites with drifting clock
  discipline` (`backlog`, `testing`, `p3`, `effort:medium`,
  `scope:existing`). Nine `state_habit`-family definitions across six
  files; the copies split between `chrono::Utc::now()` and
  `fixture::PINNED_NOW` stamping — the exact drift class the
  clock-discipline law (docs/testing_strategy.org §6.1) makes
  load-bearing. Deliberately NOT touched by this chunk (different
  recipe; this chunk's diff stays the two files of §3).

Deliberately not pursued (not filed, recorded here only): the
file-local `day_open` two-liner (used by habit and series legs alike;
promotion would grow the shared module's surface for a one-expression
body — no duplication debt), and the dispatch message's stale
"678-line" figure (a report correction, §1 M1; no repo change).

## 9. Stage-2 prompt (paste-ready)

```text
You are the stage-2 IMPLEMENTATION agent for single-issue chunk #2189
("the recur-task journey fixture recipe into ONE shared staging
helper", branch test/pause-span-recur-fixture-2026-12-22) in the
taskboard repo.

THE WORKTREE IS THE ONLY PLACE YOU WORK. Every command starts with:
  cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-pause-span-recur-fixture-2026-12-22 && ...
(the Bash tool resets cwd between commands — EVERY command re-states
it). Branch test/pause-span-recur-fixture-2026-12-22, base
origin/main = 72b57ae09. The branch already carries the plan commit
(docs(plan): ...); your work adds exactly ONE refactor commit
(plus a second only under scenario (b) below).

FIRST: read your stage digest
.artifacts/templates/stage-digests/implementer.md, then AGENTS.md
(§2, §5, §7, §8, §10), docs/testing_strategy.org §7/§9, and the
approved plan .artifacts/plans/2026-12-22-pause-span-recur-fixture-plan.md
(its §2 decisions and §3 allowed diff are binding).

HARD RULES (all from AGENTS.md/docs/agent_dispatch.org, restated so
you never have to hunt for them):
- Every cargo invocation — ANY cargo command: fmt, list, test,
  clippy, whatever — routes through a wrapper and is NEVER bare:
    scripts/memory-gate.sh <cargo ...>
  or for the full workspace suite
    scripts/run-quality-gates.sh <cargo ...>
  The wrapper is NEVER invoked without a command argument: bare
  `scripts/run-quality-gates.sh` RUNS THE COVERAGE TRIO (#2086) —
  you must never run the coverage trio at all (CI's Code Coverage
  job is the oracle).
- Never run `cargo mutants`; never edit scripts/mutation-accepted.txt;
  never pass --no-verify to git.
- LONG-COMMAND DISCIPLINE (verbatim law): a subagent is killed after
  ~600s without observable activity, so any command you expect over
  ~3 minutes runs with the Bash tool's run_in_background and is
  polled with short checks (no sleep-loop pollers); commit all landed
  work BEFORE beginning any wait; when a gate lock is contended and
  no other useful work remains, never block — commit, report "gate
  deferred: lock held by <holder>", end the stage.
- COMMIT-TIME MEMORY RULE: start a commit only while
  MemAvailable >= 16000000 kB (check `grep MemAvailable /proc/meminfo`
  immediately before `git commit`), and never interrupt a commit
  mid-hook (the hook runs fmt + slint lint + stage-digest check +
  shellcheck + a workspace clippy through the memory gate — it can
  take minutes on a cold tree).
- UI-CRATE PATH RULE: paths are crates/taskboard-ui-slint/ui/... and
  crates/taskboard-ui-slint/tests/... — a bare `ui/...` pathspec from
  the worktree root matches nothing and reads as a clean scan. Always
  check diff shape with the full crates/-prefixed path.
- No push, no PR: stage 3 ships. Never touch main or another
  worktree; no worktree-doctor run, no worktree recreation.
- BACKLOG DUTY (AGENTS §7 standing authorization): any out-of-scope
  finding becomes a `backlog:` issue in D4id4los/taskboard the moment
  you find it (search first with `gh issue list --search`; comment on
  an existing issue rather than duplicating). "No push / no PR"
  governs git refs only — never issues. Report the numbers.

THE WORK (plan §3 is the entire allowed diff; §2 D1–D6 the decisions):

1. Baseline inventory (the binary is warm in
   /var/tmp/taskboard-target/test-pause-span-recur-fixture-2026-12-22;
   if the first command rebuilds, background it per the discipline):
     scripts/memory-gate.sh cargo nextest list -p taskboard-ui-slint --test journey_suites > /var/tmp/journey-suites-list-before.txt
   Expect 1229 lines; expect 19 of them naming pause_span_journeys
   (plan §1 M5).
2. Scenario check (plan §2 D6): git fetch origin; if PR #2188
   (fix/timer-setter-keyboard-takeover-2026-12-21) has ALREADY landed
   on origin/main, run scenario (b)'s second commit per the plan's
   criterion — otherwise (today's reality) scenario (a): do NOT touch
   m3b_overlay_stacking_journeys.rs; the follow-up lives in issue
   #2193.
3. Edit exactly the two files of plan §3:
   - journeys_support.rs: add pinned_today (promoted verbatim from
     pause_span_journeys.rs:98-102), daily_recur_rule(anchor), and
     run_series_pause_journey(leg) per plan §2 D2/D3 — the doc
     comment states the recipe facts (task0; daily every-1 anchored
     on pinned_today; frozen render clock; fresh series id per leg;
     the leg receives the harness with the recur-pause editor armed)
     and cites #2189.
   - pause_span_journeys.rs: delete the file-local pinned_today; add
     `use crate::journeys_support::{pinned_today, run_series_pause_journey};`;
     rewrite the four series tests (the_series_picker_routes_the_staged_start,
     the_series_pause_past_through_refuses_and_holds_the_editor_open,
     the_series_pause_future_through_still_dispatches_and_closes,
     the_series_pause_disarm_resets_the_editing_facts) to
     run_series_pause_journey(move |harness| { ...leg body verbatim... }).
     Leg bodies move unchanged (indentation only; copy 2's scoped
     block dissolves). NO test renamed, weakened, merged, or added;
     NO assertion predicate changed. Everything habit-side keeps its
     bytes (state_habit, seed_pause_span, pause_journey, day_open,
     the other 15 tests).
4. Format before committing: scripts/memory-gate.sh cargo fmt --all
5. Commit as ONE commit (subject + body in the #2034 style — see
   `git show 361bb2127 --stat` for the house template):
     refactor(ui-slint): share the series-pause journey staging helper (#2189)
   Body: what was hoisted into journeys_support (the three helpers),
   what the four call sites lost, the mechanical-migration statement
   for PR #2188 (#2193), and the no-behaviour-change sentence
   (byte-identical staging, fresh state per leg, no test edited
   except routing its staging through the shared helper).
   Memory rule above applies.
6. Proof protocol (plan §4), in order; each result lands in your
   evidence block:
   i.   scripts/memory-gate.sh cargo nextest list -p taskboard-ui-slint --test journey_suites > /var/tmp/journey-suites-list-after.txt
        then diff <(sort before) <(sort after) — EMPTY; wc -l both = 1229.
   ii.  (review criterion — restate in the evidence block: fresh
        state per leg; the leg is the only parameter.)
   iii. scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test journey_suites
        — background + poll; expect 1229 passed, 0 failed.
   iv.  git diff --name-only 72b57ae09..HEAD -- crates/ — exactly the
        two files (full crates/-prefixed paths).
   v.   git status --short crates/taskboard-ui-slint/tests/goldens/ —
        empty; git diff 72b57ae09..HEAD --stat -- crates/taskboard-ui-slint/tests/goldens/ — empty.
   vi.  python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10
        — summary line only; NO "new lines in duplicated runs" output.
7. Report: the evidence block (every command + its pass/fail or
   diff result, the inventory counts, the issue numbers you filed or
   commented), any deviation from the plan and why.

Do NOT watch CI, do NOT push, do NOT open a PR — PR-open is stage 3's
end; the dispatcher owns the CI watch, the merge, the teardown and
the at-merge issue closures.
```

## 10. Stage-3 prompt (paste-ready)

```text
You are the stage-3 REVIEW agent for single-issue chunk #2189 ("the
recur-task journey fixture recipe into ONE shared staging helper",
branch test/pause-span-recur-fixture-2026-12-22) in the taskboard repo.

THE WORKTREE IS THE ONLY PLACE YOU WORK. Every command starts with:
  cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-pause-span-recur-fixture-2026-12-22 && ...
(the Bash tool resets cwd between commands — EVERY command re-states
it). The dispatcher verifies the landed state before you start; your
first duty is the REBASE, then the review, then ship to PR-open.

FIRST: read your stage digest
.artifacts/templates/stage-digests/reviewer.md, then AGENTS.md
(§2, §5, §7, §8, §10), docs/testing_strategy.org §7/§9, and the
approved plan .artifacts/plans/2026-12-22-pause-span-recur-fixture-plan.md.
The plan's §4 proof protocol and §3 allowed diff are your review
checklist; the dispatcher forwards stage 2's evidence block with this
prompt — do not re-run a command whose evidence you hold unless you
doubt a specific result (then name the doubt and re-run that one
thing).

HARD RULES (restated verbatim; they bind you exactly as they bound
stage 2):
- Every cargo invocation routes through scripts/memory-gate.sh (or
  scripts/run-quality-gates.sh for the full workspace suite) with the
  command as argument — the wrapper is NEVER invoked bare (bare runs
  the coverage trio, #2086); you never run the coverage trio (CI's
  Code Coverage job is the oracle).
- Never run `cargo mutants`; never edit scripts/mutation-accepted.txt;
  never pass --no-verify.
- LONG-COMMAND DISCIPLINE: anything over ~3 minutes runs backgrounded
  (Bash run_in_background) and is polled with short checks (no
  sleep-loop pollers); commit all landed work BEFORE any wait; never
  block on a contended gate lock — report "gate deferred: lock held
  by <holder>" instead.
- COMMIT-TIME MEMORY RULE: commit only while MemAvailable >=
  16000000 kB; never interrupt a commit mid-hook.
- UI-CRATE PATH RULE: crates/taskboard-ui-slint/ui/... and
  crates/taskboard-ui-slint/tests/... — a bare `ui/...` pathspec
  matches nothing and reads as a clean scan.
- BACKLOG DUTY: out-of-scope findings become `backlog:` issues
  (search first), never silently dropped; report the numbers.

YOUR STEPS:

1. Rebase first (AGENTS §8): git fetch origin --prune; rebase the
   branch onto origin/main (drop already-merged duplicates; resolve
   only real conflicts). #1796 law: a replayed chain skips the
   pre-commit hook, so after ANY history rewrite re-run at the tip:
     scripts/memory-gate.sh cargo fmt --all -- --check
     scripts/memory-gate.sh cargo clippy --workspace --all-targets -- -D warnings
   (push --force-with-lease only if the rebase rewrote history;
   never plain --force).
2. Review the full branch diff versus the post-rebase base
   (git diff <post-rebase-base>..HEAD) against the chunk's criteria:
   - FUNCTIONAL FOCUS (this chunk's specific traps):
     * the test inventory is IDENTICAL (plan §4-i: 1229 names, sorted
       diff empty; 19 pause_span tests) — no rename, no merge, no
       addition;
     * every one of the four migrated legs still drives its OWN
       fixture: the helper stages a fresh journey_state_at(PINNED_NOW)
       per call, takes ONLY the leg, and the leg bodies moved
       verbatim (compare against 72b57ae09's copies — the assertion
       predicates are untouched, no assertion weakened, no drain/
       settle dropped);
     * the helper's doc comment states the recipe facts and the
       armed-harness contract; `pinned_today` exists ONCE in the
       workspace (promoted, not duplicated);
     * diff shape: only crates/taskboard-ui-slint/tests/journeys/
       {journeys_support.rs,pause_span_journeys.rs} under crates/
       (plus the plan file under .artifacts/) — nothing in src/,
       nothing under tests/goldens/ (zero golden bytes, plan §6);
     * no pin shift: scripts/mutation-accepted.txt untouched, and it
       has no rows for the touched files anyway (plan §5).
   - CODE-QUALITY MANDATE (in full): beyond functional review,
     evaluate (a) code quality: naming, comment discipline (comments
     state constraints, not narration), idiomatic use of the approved
     stack, no dead code or speculative generality, test quality per
     AGENTS §5; (b) the Single Responsibility Principle: the
     crate-role boundaries of AGENTS §2 are the SRP line — a
     boundary violation is an SRP violation; (c) a single level of
     abstraction per function body: a function either orchestrates
     named operations or works in primitive data, never mixes.
     Findings are fixed on the branch like any other finding.
3. Re-run what you doubt from stage 2's evidence, and in all cases the
   fast set that your fixes touch: the dupscan
     python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10
   (no per-file duplicated-run output) and the journey binary run
     scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test journey_suites
   (background + poll; 1229 passed / 0 failed expected).
4. Fix every finding ON THE BRANCH by AMENDING the chunk's single
   refactor commit (review fixes fold into it — commit hygiene for
   rebase merges; never a duplicate-subject fixup commit). If the
   rebase brought PR #2188 onto main and plan §2 D6(b)'s criterion
   holds, the m3b migration may land as the plan's sanctioned SECOND
   commit; anything else stays out (issue #2193 carries it).
5. SHIP — your scope ENDS at PR-open: push the branch
   (--force-with-lease when history was rewritten), open the PR to
   main with gh:
     title: refactor(ui-slint): share the series-pause journey staging helper (#2189)
   body: the issue reference (#2189), the hoist summary, the proof
   summary (inventory identity, binary green, zero goldens, dupscan
   clean), the landing-order note (#2193 for PR #2188's follow-up,
   #2194 for the habit-fixture finding), merge class "on green
   (test-only, zero golden bytes)". Then STOP.
   Do NOT watch CI. PR open is stage 3's end; the dispatcher owns the
   CI watch, the merge, the teardown and the at-merge issue closures.
   Never merge; never touch main.
6. Report: verdict; findings (functional + mandate); what you fixed
   and into which commit; the PR URL; the pushed head sha. (Checks
   green confirmation and teardown are the dispatcher's report, not
   yours.)
```

## 11. PR title and merge class

- **PR title**: `refactor(ui-slint): share the series-pause journey
  staging helper (#2189)`
- **Merge class**: **on green (test-only, zero golden bytes)**. The
  measurements (§1) show nothing user-visible and no golden drift, so
  the plan does not STOP: no ruling is needed. The branch carries the
  plan commit + the single refactor commit (a second only under D6(b));
  the user merges on GitHub after the required checks pass.
