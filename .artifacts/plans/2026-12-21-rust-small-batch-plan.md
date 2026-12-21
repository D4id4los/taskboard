# [Plan] The small Rust batch — four backlog issues (#1866, #1988, #1869, #1899)

- **Date**: 2026-12-21
- **Kind**: per-issue implementation plan for the four-issue small-Rust
  batch (`fix/rust-small-batch-2026-12-21`): one branch, one PR, one
  standalone commit per issue, each closing its issue (plus one
  `docs(plan)` measurement commit inside chunk 4 and this file as the
  branch's first commit). Every chunk is a pure internal change: no
  pixel, no keyboard, no CLI output.
- **Origin**: GitHub issues #1866, #1988, #1869, #1899, each read in
  full with its comments (the stage-3 verification comment on #1899 is
  quoted in §7). All quoted anchors below were read on the base commit
  `18e15a0a2` (this worktree's fresh cut of `origin/main`).
- **Status**: READY — every issue classified (§1); every design decided
  with the anchor quoted; every number the planner could take by
  reading/grep is recorded as *measured*; every cargo-dependent number
  is marked **to be measured by the implementer**, with the exact
  command that measures it (the planner ran no cargo — three
  implementer lanes hold the box's compile budget).

## 1. Classification (binding)

| Issue | Verdict | Reason |
|---|---|---|
| #1866 | **PLAN-ABLE NOW** (chunk 1) | Both folds verified on `main` (`taskboard_domain::tracked_total_seconds`, `tracking.rs:320-333`; `presentation::tracked_total`, `presentation.rs:2611-2630`). Pure re-point, arithmetic-preserving. The presentation split helper already exists (`part_total`, `presentation.rs:2748-2759`). No ruling: nothing user-visible, no boundary move — the app's phrase mirror **stays** (chunk-1 D7 boundary; recorded at §4g). Verified labels uniform (`p3/refactoring/backlog/effort:low/scope:existing`). |
| #1988 | **PLAN-ABLE NOW** (chunk 2) | The dead guard is real: the `chain` closure pushes `Some(target)` unconditionally (`undo.rs:4226-4229`), so `target_chain.is_empty()` (`undo.rs:4235`) can never fire. Both refusal paths the guard's *intent* names are already pinned at the lowest layer by two existing domain tests (§5c) — no new test needed. Verified labels uniform. |
| #1869 | **PLAN-ABLE NOW** (chunk 3) | The two `src/` call sites verified (`keymap_adapter_tests.rs:60`, `view_component_tests.rs:196`). Option 1 (the seam) chosen over option 2 (wording-only) with reasons at §6a; the seam's home `src/test_platform.rs` is structurally un-movable by the upcoming tests/support consolidation (§6b). No ruling: test infrastructure and documentation consistency only. Verified labels uniform. |
| #1899 | **PLAN-ABLE NOW** (chunk 4, **gated** on the CLI lane's PR landing) | Full arm inventory taken (§7a): 36 inline `run_core` boots, 7 inline `run_mutation` boots, 1 direct inline boot (`Tasks::List`), 2 boxed (`Review::Status`/`Stats`), 13 delegating arms, 3 futureless. The dispatcher's type-driven preference is adopted and spelled (§7c). No ruling: internal structure of one crate; the future layout is invisible to every CLI output. **effort:low kept** — one crate, one file cluster, mechanical wraps; but it is honestly the batch's *widest* edit (~73 call sites, §7e). Not mislabelled. |

No class-(C) STOP, no DUPLICATE, no ALREADY RESOLVED, no NEEDS AN
OPERATOR RULING among the four. All four carry the complete uniform
label set (queue `backlog` + category + `p2`/`p3` + effort + scope) —
no label changes proposed.

## 2. Shared execution model (binding for stage 2 and stage 3)

**The CWD law**: the shell's cwd RESETS between commands. EVERY cargo
(or tree-reading) command starts
`cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-rust-small-batch-2026-12-21 && …`
— no exceptions. The gate derives the per-branch build dir from the
CURRENT directory; run from the main checkout it silently builds the
wrong tree. The branch target dir is
`/var/tmp/taskboard-target/fix-rust-small-batch-2026-12-21` and is
**COLD** (first gated run pays the cold compile; expect 7.5–8.5 min
before the first test output).

**Long-command discipline** *(binding for every chunk, every stage —
full law: `docs/agent_dispatch.org` §2)*: a subagent is killed after
~600s without observable activity, so long silent commands kill working
agents.

1. *The coverage trio never runs inside a subagent*: the stage-2/stage-3
   gate is the pre-commit hooks (fmt + clippy + slint lint, automatic on
   every explicit commit, never with `--no-verify`) plus
   `scripts/run-quality-gates.sh cargo nextest run --workspace`
   (flock-safe, argument form only). The dispatcher runs the full
   AGENTS §10 suite between stage 2's landing and stage 3's ship; CI's
   Code Coverage check is the authoritative coverage oracle.
2. *Stage 3's scope ends at PR-open*: rebase, review, fix, push, open
   the PR, report — no CI watch. The dispatcher owns
   `gh pr checks --watch`, the `mergeStateStatus CLEAN` verification,
   teardown, and at-merge issue closures.
3. *Any command expected over ~5 minutes runs backgrounded* with short
   interleaved polls and useful work between polls — and all landed
   work commits BEFORE any wait. *Flock deferral (#879)*: when the gate
   lock is contended and no other useful work remains, never block —
   commit all landed work, report "gate deferred: lock held by
   <holder>", and end the stage.
4. *Every cargo invocation routes through a gate*: never a bare
   `cargo`. The whole-suite / whole-crate runs use
   `scripts/run-quality-gates.sh <command…>` (argument form only,
   never bare); every other cargo command (targeted nextest filters,
   checks, doc-tests) uses `scripts/memory-gate.sh <command…>`.
5. *Mutations only in dedicated mutation work* (operator ruling
   2026-12-16): stage-2 and stage-3 agents never run `cargo mutants`.
   `cargo mutants --list` (a listing, not a run) stays allowed only for
   the accept-list re-shifts §10 names. No golden regen
   (`TASKBOARD_REGEN_GOLDENS=1` writes files); a golden diff is a STOP
   (§9). Never `--no-verify`; never push in stage 2; never touch
   `main`.
6. *Dispatcher stage-exit verification*: before stage 3, the dispatcher
   verifies stage 2's landed state in the worktree (commits present,
   tree clean, gate evidence re-runnable).
7. *Every stage, every agent*: out-of-scope findings become `backlog:`
   GitHub issues (or comments on existing ones) the moment they are
   discovered, without asking (AGENTS §7 standing authorization). The
   planner already filed one: **#2128** (`dispatch_line`'s future-union
   shape) — chunk 4's step-0 probe comments its measured number there.

**First step of the batch** (before chunk 1): `git fetch origin --prune
&& git rebase origin/main` — `main` will have moved past `18e15a0a2`;
re-anchor every quoted line before editing (the anchors carry base
line numbers, stated as such).

**Per-chunk gate recipe** (the spelling is binding; binary selectors
are separate arguments; ONE `-E` filter per invocation):

```sh
cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-rust-small-batch-2026-12-21 && scripts/target-dir-for-branch.sh   # names /var/tmp/taskboard-target/fix-rust-small-batch-2026-12-21
# targeted runs (memory-gate wrapper):
scripts/memory-gate.sh cargo nextest run -p <crate> --lib -E 'test(a) | test(b)'
# whole affected crates, once each (quality-gates wrapper):
scripts/run-quality-gates.sh cargo nextest run -p taskboard-domain
scripts/run-quality-gates.sh cargo nextest run -p taskboard-ui-slint
scripts/run-quality-gates.sh cargo nextest run -p taskboard-app
# doc-tests of the affected crates:
scripts/run-quality-gates.sh cargo test --doc -p taskboard-domain -p taskboard-ui-slint -p taskboard-app
# the pre-handoff suite (quality-gates wrapper, backgrounded per §2.3):
scripts/run-quality-gates.sh cargo nextest run --workspace
```

fmt and clippy `-D warnings` run inside the pre-commit hook on every
commit — a clean `git status --short` plus green hooks at each commit
is the fmt/clippy evidence; never `--no-verify`.

**Merge class**: no pixel change, no keyboard change, no CLI output
change — merge on green, no render review, no keyboard review. What
would make it otherwise: any golden byte (§9 — a STOP), any CLI-output
delta in the app handler suites (a STOP: chunks 1 and 4 touch code on
CLI-rendered paths and must be output-identical), any behaviour delta
in the domain planner suites (chunk 2 deletes unreachable code only).

**Golden account**: no golden, sidecar, or `manifest.toml` byte may
change in any chunk. After every chunk and before handoff:

```sh
cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-rust-small-batch-2026-12-21 && git status --short crates/taskboard-ui-slint/tests/goldens/
```

must print nothing. Chunk 1 is the pixel-risk chunk (the tracked phrase
renders in the task view and the entries-overlay header), so it
additionally runs both golden corpora through the gate wrapper
(§4f). The planner measured no goldens (no cargo); the implementer's
green runs are the account.

**Non-goals (batch level)**: no `dispatch_line` change (backlog
#2128 owns it); no single-home for the phrase glue (chunk-1 D7
boundary stands; §4g); no per-family split of `dispatch` (option A of
#1899 — the delegate pattern already exists and stays); no size-budget
assertion for the dispatch future (§7c states why); no golden regen; no
UX surface change of any kind (no verb, badge, view, or setting —
test/internal work only, so no UX journey plan is required per
`docs/ux_planning.org`'s activation law, AGENTS §7).

## 3. Commit order (reordered from the dispatcher's proposal, with reason)

Branch commit sequence:

1. `docs(plan): the small-Rust batch plan (#1866 #1988 #1869 #1899)`
   — this file (the branch's FIRST commit, made by the implementer).
2. Chunk 1 — #1866 (§4).
3. Chunk 2 — #1988 (§5).
4. Chunk 3 — #1869 (§6).
5. Chunk 4 — #1899 (§7), including its `docs(plan)` measurement
   plan-note commit immediately before the refactor commit.

**Reason for the reorder**: the dispatcher's proposed order put #1899
first (it is the p2). Order within one branch does not affect merge
priority — the branch is one PR. But chunk 4 is **gated** on the CLI
lane's PR (it edits the same file, `commands/mod.rs`, §8): putting it
first stalls the whole batch behind another lane. Chunks 1–3 are
file-disjoint from all three in-flight lanes (verified against the
open PRs' file lists, §8) and can start immediately. Chunk 4 lands
last, so its re-anchor happens once, immediately before its commit.

## 4. Chunk 1 — #1866: the D17 tracked-total fold is the domain fold

### 4a. Intent

`presentation::tracked_total` stops re-expressing the D17 fold and
delegates to `taskboard_domain::tracked_total_seconds`, keeping only
the h/m/s split as presentation's own arithmetic — one fold, one home,
one law comment. The presentation fold-law tests (duplicates of the
domain law tests) are deleted; the split pins stay; no output byte
changes anywhere (CLI phrase, UI phrase, goldens).

### 4b. The two folds today (measured, on `18e15a0a2`)

Domain (`crates/taskboard-domain/src/tracking.rs:320-333`, law comment
`:301-318`):

```rust
pub fn tracked_total_seconds(
    state: &crate::state::AppState,
    subject: TaskId,
    now: DateTime<Utc>,
) -> u64 {
    let total_seconds: i64 = state
        .tracking
        .entries
        .values()
        .filter(|entry| entry.task == subject && entry.kind == TimeEntryKind::Work)
        .map(|entry| entry.duration(now).num_seconds())
        .sum();
    u64::try_from(total_seconds.max(0)).unwrap_or(u64::MAX)
}
```

Presentation (`crates/taskboard-ui-slint/src/presentation.rs:2611-2630`)
— the same filter/map/sum/clamp inline, plus the split:

```rust
pub fn tracked_total(state: &AppState, subject: TaskId, now: DateTime<Utc>) -> TrackedTotal {
    let total_seconds: i64 = state
        .tracking
        .entries
        .values()
        // The D-11 ruling (DR-5): respite counts against the work
        // streak, never toward it — the summary is Work-only (the
        // `work_in_window` semantics at lifetime scope).
        .filter(|entry| {
            entry.task == subject && entry.kind == taskboard_domain::TimeEntryKind::Work
        })
        .map(|entry| entry.duration(now).num_seconds())
        .sum();
    let total_seconds = u64::try_from(total_seconds.max(0)).unwrap_or(u64::MAX);
    TrackedTotal {
        hours: u32::try_from(total_seconds / 3600).unwrap_or(u32::MAX),
        minutes: u32::try_from((total_seconds % 3600) / 60).unwrap_or(u32::MAX),
        seconds: u32::try_from(total_seconds % 60).unwrap_or(u32::MAX),
    }
}
```

The split helper already exists
(`presentation.rs:2745-2759`) and duplicates the identical
saturating arithmetic:

```rust
/// `TrackedTotal` over a raw duration (the row phrase's glue — the
/// same second-finest parts [`tracked_total`] assembles, sourced from
/// a duration instead of the state).
#[must_use]
pub fn part_total(duration: TimeDelta) -> TrackedTotal {
    let seconds = u64::try_from(duration.num_seconds().max(0)).unwrap_or(u64::MAX);
    TrackedTotal {
        hours: u32::try_from(seconds / 3600).unwrap_or(u32::MAX),
        minutes: u32::try_from((seconds % 3600) / 60).unwrap_or(u32::MAX),
        seconds: u32::try_from(seconds % 60).unwrap_or(u32::MAX),
    }
}
```

### 4c. The exact edits

All line numbers are `18e15a0a2` coordinates — re-anchor after the
rebase.

1. **`presentation.rs:2604-2630`** — rewrite `tracked_total`'s doc
   comment and body to delegate. The doc keeps the D17 reference but
   cites the domain function as the law's home:

   ```rust
   /// The task's tracked-time total (r4 D17): the domain fold
   /// [`taskboard_domain::tracked_total_seconds`] — the law (Work-only
   /// per D-11/DR-5, open entries accrue to `now`, zero-clamped)
   /// lives there — plus this module's h/m/s split. `now` is data,
   /// nothing ticks. Pure, no UI types.
   #[must_use]
   pub fn tracked_total(state: &AppState, subject: TaskId, now: DateTime<Utc>) -> TrackedTotal {
       split_seconds(taskboard_domain::tracked_total_seconds(state, subject, now))
   }
   ```

2. **`presentation.rs:2748-2759`** — extract the split into one private
   body both functions delegate to, preserving the exact saturating
   arithmetic:

   ```rust
   /// The second-finest parts: the h/m/s split presentation adds to
   /// the domain fold (`tracked_total`) and to a raw duration
   /// (`part_total`, the row phrase's glue). The saturating
   /// conversions are the precision contract — identical arithmetic,
   /// one body.
   fn split_seconds(seconds: u64) -> TrackedTotal {
       TrackedTotal {
           hours: u32::try_from(seconds / 3600).unwrap_or(u32::MAX),
           minutes: u32::try_from((seconds % 3600) / 60).unwrap_or(u32::MAX),
           seconds: u32::try_from(seconds % 60).unwrap_or(u32::MAX),
       }
   }
   ```

   and `part_total` becomes:

   ```rust
   #[must_use]
   pub fn part_total(duration: TimeDelta) -> TrackedTotal {
       split_seconds(u64::try_from(duration.num_seconds().max(0)).unwrap_or(u64::MAX))
   }
   ```

   (Same conversions, same order, byte-identical outputs; `cargo fmt`
   settles the wrapping.)

3. **`presentation.rs:5502-5610`** — delete the four presentation
   fold-law tests, each a duplicate of the domain law test
   `tracked_total_seconds_sums_work_only_durations_to_now`
   (`tracking.rs:816-848`, whose single fixture covers all four
   aspects: Work-only filter incl. the respite exclusion, subject
   filter, open-entry accrual to `now`, inverted-span zero) and
   `tracked_total_seconds_clamps_an_all_inverted_sum_to_zero`
   (`tracking.rs:851-859`):
   - `tracked_total_applies_the_work_filter` (`:5503`)
   - `tracked_total_sums_only_the_subjects_entries` (`:5537`)
   - `tracked_total_includes_an_open_entrys_elapsed` (`:5569`)
   - `tracked_total_never_goes_negative_on_a_degenerate_span` (`:5594`)

   This is consolidation, not weakening (AGENTS §5): every deleted
   assertion's law stays pinned, at a strictly lower layer, by the
   domain tests named above. The two kept tests pin what presentation
   alone adds — the split:
   - `tracked_total_without_entries_is_the_zero` (`:5614`) — the
     split's zero identity (feeds the phrase's all-zero canonical).
   - `tracked_total_reduces_with_second_precision` (`:5624`) — the
     split's precision (3661 s → 1 h 1 m 1 s; 59 s stays seconds;
     90 s → 1 m 30 s). Their doc comments gain one line naming them
     the split pins.

4. **`crates/taskboard-domain/src/tracking.rs:311-318`** — the law
   comment's tail currently reads:

   ```rust
   /// The D17 law's presentation home is
   /// `taskboard-ui-slint/src/presentation.rs::tracked_total` (the
   /// h/m/s-glued `TrackedTotal`); this is the same fold at lifetime scope,
   /// re-homed to the domain because the CLI's `tasks show` needs it and
   /// an app→UI-presentation call for an engine-state fold would invert
   /// the presentation dependency. The consolidation of the two folds is
   /// tracked on backlog #1866 — keep their semantics aligned until it
   /// lands.
   ```

   Replace the last sentence with the landed state: "Consolidated by
   #1866: the presentation fn delegates here and adds only the h/m/s
   split (`split_seconds`)." Keep the edit line-count-neutral if
   trivially possible; if it is not neutral, apply the tracking.rs
   accept-list shift of §10 (two `break_crossing` rows at `:538` and
   `:547`).

5. **`crates/taskboard-app/src/commands/tasks.rs:966-973`** — the
   phrase mirror's comment currently ends "…the consolidation home is
   backlog #1866." Rewrite the comment (code untouched) to the landed
   state: the fold consolidated onto `taskboard_domain::
   tracked_total_seconds` (#1866); the phrase glue remains
   deliberately mirrored per chunk-1 D7 (a single phrase home would
   put UX copy in the domain crate, below the presentation layer).

### 4d. Consumers (all verified by grep on `18e15a0a2`; none needs an edit)

- UI models: `crates/taskboard-ui-slint/src/models.rs:3129` and
  `:3144` (`tracked_total_phrase(&tracked_total(state, t.id, now))` —
  the task view and the entries overlay header).
- Presentation render path: `presentation.rs:3853` (phrase over a
  `total`); `part_total` at `presentation.rs:2733` (row spent phrases).
- The reconciliation proptest `presentation.rs:12141` keeps its own
  inline fold as the independent oracle — test oracles may
  reimplement; it stays.
- Adapter-tier pins reading the Slint property:
  `src/flow_table_tests.rs:2498`, `:2511`, `:2517` — untouched.
- CLI: `crates/taskboard-app/src/commands/output.rs:1536` already calls
  the domain fn (`tracked_total_seconds: taskboard_domain::
  tracked_total_seconds(state, task.id, now)`); `tasks.rs:961` renders
  through the mirrored phrase — comment-only change per 4c.5.

### 4e. RED / bite recipe (planner-style proof instruments — run
throwaway, record, restore byte-identically; they never land)

- **The layering bite**: drop the Work filter in the DOMAIN fold
  (throwaway `tracking.rs:329` — delete `&& entry.kind ==
  TimeEntryKind::Work`). Expect `tracking.rs:816`
  (`tracked_total_seconds_sums_work_only_durations_to_now`) RED (the
  respite entry inflates the sum) while the two KEPT presentation tests
  stay green — demonstrating they pin the split, not the law, and that
  the law's only tests live at the lowest layer. Restore.
- **The drift honesty note**: reverting `tracked_total`'s body to the
  inline fold (throwaway) leaves every test green — two correct folds
  are observationally identical. That drift is review-detectable, not
  test-detectable; the doc comment at 4c.1 is the guard. State this in
  the commit body; do not invent a source-text test (text assertions
  are banned, and a structural scan for this one call site is
  disproportionate at p3).
- Both runs: **to be measured by the implementer** via
  `scripts/memory-gate.sh cargo nextest run -p taskboard-domain -E
  'test(tracked_total_seconds)'` and `… -p taskboard-ui-slint --lib -E
  'test(tracked_total)'`.

### 4f. Verification (all **to be measured by the implementer**)

```sh
scripts/run-quality-gates.sh cargo nextest run -p taskboard-domain
scripts/run-quality-gates.sh cargo nextest run -p taskboard-ui-slint
scripts/run-quality-gates.sh cargo nextest run -p taskboard-app
# the pixel account (chunk 1 only):
scripts/run-quality-gates.sh cargo nextest run -p taskboard-ui-slint --test journey_suites -E 'test(golden_visuals::)'
scripts/run-quality-gates.sh cargo nextest run -p taskboard-ui-slint --test atlas_suites
```

Expected: all green; zero golden deltas
(`git status --short crates/taskboard-ui-slint/tests/goldens/` empty);
the app suite's `tasks show` handler tests green with unchanged output
pins.

### 4g. Deliberate non-goal: the phrase glue stays mirrored

The app's private `tracked_total_phrase` (`tasks.rs:966-985`) and the
presentation `tracked_total_phrase` (`presentation.rs:2637-2647`)
remain two implementations of the glue, on the recorded chunk-1 D7
boundary (the CLI text lane must not reach into the UI crate). Unifying
them would move UX copy into the domain crate — a design choice nobody
has made. If the operator ever wants one phrase home, that is a fresh
`needs-design` question, not part of this chunk. The planner commented
this on #1866 (2026-12-21, comment
`1866#issuecomment-7904701874`).

### 4h. Commit

```text
refactor(ui): the D17 tracked-total fold is the domain fold (#1866)

presentation::tracked_total re-points onto
taskboard_domain::tracked_total_seconds and keeps only the h/m/s
split (split_seconds, shared with part_total — one arithmetic body).
The four presentation fold-law tests are deleted: the law's tests live
with the domain function (tracking.rs), one behaviour one test lowest
layer; the split's two pins stay. Byte-identical outputs everywhere
(CLI phrase, UI phrase, goldens). The app's phrase-glue mirror stays
per chunk-1 D7; its consolidation-home comment records the landed
state.

Closes #1866
```

## 5. Chunk 2 — #1988: plan_redo_to drops its dead empty-chain guard

### 5a. Intent

Delete the unreachable `target_chain.is_empty()` refusal in
`plan_redo_to` and record — in the commit body, not in new code — that
the guard's intent (a stale or foreign target id is refused typed) is
already pinned by two existing lowest-layer tests. No behaviour change:
the branch never fired.

### 5b. The dead code (measured, on `18e15a0a2`)

`crates/taskboard-domain/src/undo.rs:4224-4237`:

```rust
    let chain = |journal: &JournalState, mut id: Option<crate::ids::JournalId>| {
        let mut chain = Vec::new();
        while let Some(entry_id) = id {
            chain.push(entry_id);
            id = journal.entry(entry_id).and_then(|entry| entry.parent);
        }
        chain
    };
    let head = journal.head;
    let head_chain = chain(journal, head);
    let target_chain = chain(journal, Some(target));
    if target_chain.is_empty() {
        return Err(CommandError::TargetNotInLine);
    }
```

The closure pushes `Some(target)` unconditionally before any journal
lookup, so `target_chain` always carries at least the target itself —
the `is_empty()` branch (`:4235-4237`) is unreachable. **Delete exactly
those three lines.** No follow-on simplification exists: `target_chain`
still feeds the fork search (`:4238-4241`), so no binding becomes
unused and no allocation disappears — verified by reading; the chunk
resists the temptation to restructure the fork search (the issue asks
for the deletion, not a rewrite).

### 5c. The refusal pins (both exist — no new test)

The issue says "find the existing tests that already pin that refusal
at the lowest layer; add one only if none does". Both paths the guard's
intent names are pinned, in `crates/taskboard-domain/src/undo/tests.rs`
(the lib's `#[cfg(test)]` test module, `undo.rs:4021`):

- **Foreign id with head `Some`** — refused at `undo.rs:4247` (the fork
  search's `None => return Err(TargetNotInLine)` arm):
  `us2_ac2_stale_target_refuses_typed` (`tests.rs:7628-7680`) drives
  `plan_redo_to` directly with `stranger = h.ids.new_journal_id()`
  (never journaled) on the fork fixture and asserts
  `matches!(err, CommandError::TargetNotInLine)` with the head unmoved
  (`:7666-7679`).
- **Foreign id with head `None`** (the emptied line) — refused at
  `undo.rs:4301` (the phase-1 mid-chain
  `journal.entry(id).ok_or(CommandError::TargetNotInLine)?`):
  `redo_to_replans_a_root_target_from_the_emptied_line`
  (`tests.rs:5824-…`) drives `RedoTo` from the emptied line with
  `foreign = JournalId::from_uuid(uuid::Uuid::from_u128(77))` and
  asserts the typed refusal with the head still `None` (`:5854-5862`).

The deletion changes neither path's output (the guard was unreachable),
so both pins stay green through the chunk — they are the pin that keeps
the intent.

### 5d. RED / bite recipe (throwaway; restore byte-identically)

Prove each pin bites independently, one gated run, two throwaway
edits:

1. Weaken the fork search's refusal arm (`undo.rs:4246-4247`,
   `None => return Err(…)` → `None => None`):
   `us2_ac2_stale_target_refuses_typed`'s `plan_redo_to` leg
   (`tests.rs:7666-7679`) goes RED.
2. Fabricate past the mid-chain lookup (`undo.rs:4301`,
   `.ok_or(CommandError::TargetNotInLine)?` →
   `.map(|entry| entry.parent).unwrap_or(None)` as the cursor):
   the emptied-line foreign-id leg (`tests.rs:5854-5862`) goes RED.
3. The dead guard itself: delete it on a CLEAN tree → all domain tests
   green (it never fired — that is the issue's point, demonstrated).

All three: **to be measured by the implementer** via
`scripts/memory-gate.sh cargo nextest run -p taskboard-domain -E
'test(us2_ac2_stale_target_refuses_typed) |
test(redo_to_replans_a_root_target_from_the_emptied_line)'`.

### 5e. Verification (**to be measured by the implementer**)

```sh
scripts/run-quality-gates.sh cargo nextest run -p taskboard-domain
```

Expected green — the whole journal/undo family passes with the three
lines gone; the accept-list shift of §10 applied in the same commit.

### 5f. Commit

```text
refactor(domain): plan_redo_to drops its dead empty-chain guard (#1988)

The chain closure pushes Some(target) unconditionally, so
target_chain.is_empty() could never fire. The guard's intent — a
stale or foreign target id refuses TargetNotInLine typed — is already
pinned at the lowest layer: us2_ac2_stale_target_refuses_typed covers
the head-Some fork-search refusal and
redo_to_replans_a_root_target_from_the_emptied_line covers the
head-None mid-chain lookup refusal. No allocation or binding becomes
unused (target_chain still feeds the fork search).

Closes #1988
```

## 6. Chunk 3 — #1869: the backend-naming inventory pins the two-file churn set

### 6a. The choice: option 1 (the seam), with reasons

The issue offers: (1) re-route the two `mock_elapsed_time` calls
through a seam so `src/` names the backend in exactly one module, or
(2) narrow the recorded claim's wording. **Option 1**, because:

- The claim's purpose is churn prediction: "a Slint bump edits this
  file and nothing else in the harness". The two `src/` calls use
  exactly the API bumps touch (`mock_elapsed_time`, the #995-era
  surface). Wording-only (option 2) documents a three-file bump
  surface; the seam (option 1) makes it two files — one per tier — and
  a structural pin then ENFORCES the set, so the drift the issue found
  cannot silently return (the house style: two-sided source
  inventories, e.g. `colour_assembly_structural.rs`).
- The seam's home exists and is natural: `src/test_platform.rs`'s
  `NullPlatform::duration_since_start` comment already owns the clock
  relationship ("The animation driver's tick IS the test clock:
  `mock_elapsed_time` advances that tick", `test_platform.rs:164-171`)
  — the seam is the src-side spelling of that sentence, not a new
  concept.
- It is not a ruling: no user-visible surface, no crate boundary, no
  architecture law changes — the recorded claim gets *more* true, and
  enforced.

### 6b. Why the seam will not be moved

The upcoming batch that consolidates test-support files under
`tests/support/` cannot move `src/test_platform.rs`: it is the lib's
`#[cfg(test)]` module (`lib.rs:88-89`) that provides
`on_slint_thread`/the null platform to the lib's own `cfg(test)` test
modules — and `src/` test modules cannot call into `tests/support/`
(not compiled into the lib's `cfg(test)`). The seam sits where the
constraint binds; if a later round ever relocates it, it moves together
with its callers and the inventory fold names it by path, so the move
is a one-line table edit.

### 6c. The measured backend-naming map (grep on `18e15a0a2`, verbatim)

Underscore identifier `i_slint_backend_testing`, whole crate
(`grep -rEn 'i[-_]slint[-_]backend[-_]testing'
crates/taskboard-ui-slint/`):

- `src/keymap_adapter_tests.rs:60` — 1 live hit:
  `i_slint_backend_testing::mock_elapsed_time(std::time::Duration::ZERO);`
- `src/view_component_tests.rs:196` — 1 live hit: same call.
- `tests/support/driver.rs` — 11 textual hits: `:5` is the module doc
  (a comment), `:50`, `:51`, `:52`, `:209`, `:225`, `:233`, `:240`,
  `:248`, `:285`, `:912` are live code → **10 live**.
- Dash spelling only: `crates/taskboard-ui-slint/Cargo.toml:65` (the
  dev-dep) and `tests/pin_guard.rs:4,11,25,38` (doc comments + one
  string literal — all blanked by the scanner's rules).
- No other file under the crate names either spelling.

**Today: 3 files name it live (12 live hits). Post-chunk: exactly 2
files (`src/test_platform.rs` ×1, `tests/support/driver.rs` ×10).**

The word-boundary lesson (#2082): the scanner matches the underscore
identifier with a boundary on both sides — the byte before and after
must not be alphanumeric, `_`, or `-` (the `colour_echo_fills`
boundary rule, `colour_assembly_structural.rs:352`). For this
identifier the dash spelling can never substring-match, but the
boundary still rejects hypothetical superstrings
(`foo_i_slint_backend_testing`); blanking (comments + string
literals, the shared `Blanked::blank` in
`tests/inventory/source_scan.rs`) removes the pin_guard.rs
comment/string noise, and no raw string or char literal in the crate
names the backend (grep-verified).

### 6d. The exact edits (all anchors `18e15a0a2`)

1. **`src/test_platform.rs`** — add the seam beside
   `duration_since_start` (whose comment it fulfils):

   ```rust
   /// Advances the test clock by `ms` — the src-side spelling of the
   /// journey driver's `advance_probe_clock`
   /// (`tests/support/driver.rs`), the churn-isolation law's src
   /// half (#1869): the testing-backend API is named in exactly two
   /// files of this crate — this one and the driver — and
   /// `tests/inventory/backend_naming_inventory.rs` pins that set.
   /// The tick it advances is the same animation tick
   /// `NullPlatform::duration_since_start` anchors to above.
   pub(crate) fn advance_test_clock(ms: u64) {
       i_slint_backend_testing::testing_backend::mock_elapsed_time(
           std::time::Duration::from_millis(ms),
       );
   }
   ```

   (Fully-qualified call, no top-of-file `use`, so the file's single
   naming line is the seam itself. `test_platform` is `#[cfg(test)]`,
   and `i-slint-backend-testing` is a dev-dependency
   (`Cargo.toml:65`, exact-pinned `=1.18.1` with the whole slint
   stack) — production builds never see the name.)

2. **`src/keymap_adapter_tests.rs:60`** — inside `press` (the fn whose
   doc comment explains the event-loop turn, `:56-59`), replace

   ```rust
       i_slint_backend_testing::mock_elapsed_time(std::time::Duration::ZERO);
   ```

   with

   ```rust
       crate::test_platform::advance_test_clock(0);
   ```

3. **`src/view_component_tests.rs:196`** — same replacement inside its
   `press` (`:191-200`).

4. **New file `tests/inventory/backend_naming_inventory.rs`**
   (SPDX `// SPDX-License-Identifier: AGPL-3.0-only` — it joins the
   UI crate's test tree): module doc stating the two-file
   churn-isolation law (#1869, the driver doc's law) and one test,
   `the_testing_backend_is_named_in_exactly_the_two_seam_files`:
   - walk `src/**/*.rs` and `tests/**/*.rs` recursively (a directory
     walk, not a literal list — the `ui_purity_inventory.rs:77-…`
     walk shape, extended to both dirs), sort paths for
     determinism;
   - blank each source with the shared `crate::source_scan::Blanked::
     blank` (comments and string literals never vote);
   - match the identifier with the two-sided word-boundary rule of
     §6c;
   - assert the live FILE SET equals the sanctioned set exactly, both
     directions:

     ```rust
     const SANCTIONED_FILES: &[&str] = &[
         "src/test_platform.rs",
         "tests/support/driver.rs",
     ];
     ```

     File-set equality (not per-file hit counts): the drift law is
     about FILES; per-file counts would churn this table on every
     legitimate driver.rs addition (a false-positive tax the law does
     not need). A third file naming the backend fails; a sanctioned
     file dropping out fails.

5. **`tests/structural.rs`** — one wiring line after
   `#[path = "inventory/source_scan.rs"] mod source_scan;`:

   ```rust
   #[path = "inventory/backend_naming_inventory.rs"]
   mod backend_naming_inventory;
   ```

   (The merged structural binary's member list, `structural.rs:23-…`;
   members are verbatim moves, no extra link cost — the #1070 merge
   rationale.)

6. **`tests/support/driver.rs:2-7`** — the module doc currently claims:

   ```rust
   //! The journey-driver module (design §8.1, chunk decision D3) — the
   //! churn-isolation seam: the **only** file that names
   //! `i_slint_backend_testing` or Slint's platform event APIs. A Slint
   //! bump edits this file and nothing else in the harness.
   ```

   Consistent replacement:

   ```rust
   //! The journey-driver module (design §8.1, chunk decision D3) — the
   //! tests-side churn-isolation seam: the **only** file under `tests/`
   //! that names `i_slint_backend_testing` or Slint's platform event
   //! APIs; the src tree names the backend only through the test
   //! platform's clock seam (`src/test_platform.rs::advance_test_clock`,
   //! #1869). A Slint bump edits these two files and nothing else in
   //! the harness — `tests/inventory/backend_naming_inventory.rs` pins
   //! the file set.
   ```

7. **`.artifacts/plans/2026-12-07-layout-atlas-dispatch-plan.md:127-129`**
   — the recorded claim sentence ("`tests/support/driver.rs` is the
   only file naming `i_slint_backend_testing` (`driver.rs:1-7` module
   doc — the churn-isolation seam).") gains a dated amendment
   parenthetical after the sentence (the record keeps its original
   wording; the amendment carries the correction, the AGENTS.md-style
   dated note):
   "(amended 2026-12-21, #1869: the claim held under `tests/` only —
   two `cfg(test)` modules under `src/` named the backend directly;
   they now ride `src/test_platform.rs`'s clock seam, and
   `tests/inventory/backend_naming_inventory.rs` pins the crate-wide
   two-file set.)"

### 6e. RED / bite recipe (throwaway; restore byte-identically)

- **The fold bites**: temporarily revert ONE rewire (put
  `keymap_adapter_tests.rs:60` back to the direct backend call) — the
  fold goes RED naming `src/keymap_adapter_tests.rs` while
  `tests/support/driver.rs` and `src/test_platform.rs` remain
  sanctioned. Restore.
- **The seam works**: the two `press()` paths still pass — their suites
  live in the lib test binary; the structural binary carries the fold.
- Both: **to be measured by the implementer** via
  `scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint
  --lib -E 'test(press | keymap)'` (the rewired suites) and
  `scripts/run-quality-gates.sh cargo nextest run -p taskboard-ui-slint
  --test structural` (the fold, green clean / RED under the bite).

### 6f. Verification (**to be measured by the implementer**)

```sh
scripts/run-quality-gates.sh cargo nextest run -p taskboard-ui-slint --test structural
scripts/run-quality-gates.sh cargo nextest run -p taskboard-ui-slint
```

Expected: the new fold green on the clean tree (live set exactly the
two sanctioned files — the §6c measured numbers are its expectation);
no atlas/settle/seam-manifest delta (`settle_hooks.rs`'s bijection and
`seam_inventory.rs`'s exactly-once manifests see nothing: the chunk
adds no `capture_` fn and no adapter seam). If
`every_listed_seam_is_installed_exactly_once` complains about the new
fn, STOP and report — do not add rows without a recorded reason.

### 6g. Commit

```text
test(ui): the backend-naming inventory pins the two-file churn set (#1869)

The churn-isolation claim (driver.rs is the only file naming
i_slint_backend_testing) held under tests/ only: two cfg(test) src
modules called mock_elapsed_time directly. They now ride
src/test_platform.rs's clock seam (advance_test_clock, the src-side
twin of the driver's advance_probe_clock), so the crate names the
backend in exactly two files — the driver and the seam — and the new
structural inventory fold pins that file set two-sided. The driver
module doc and the atlas dispatch plan's §1.2 sentence carry the
consistent wording.

Closes #1869
```

## 7. Chunk 4 — #1899: every one-shot core-boot future rides the heap (GATED)

**GATE**: the CLI lane (in flight, editing
`crates/taskboard-app/src/commands/mod.rs`'s `error_detail()` at
`mod.rs:789` plus `crates/taskboard-app/tests/`) MUST have landed
before this chunk starts — the dispatcher confirms. Until then,
implement chunks 1–3. When starting: rebase onto the fetched
`origin/main` and re-anchor every §7 anchor.

### 7a. The measured shape (read on `18e15a0a2` — every arm of `dispatch`, `mod.rs:1235-2007`)

`pub async fn dispatch(command: Command, mut ctx: CommandCtx<'_>) -> u8`
(`mod.rs:1235`) is one large async fn whose future unions every arm's
child future; it is polled from the thread stack by the one-shot tier.
Arm-by-arm boot classification:

| Arm(s) (`mod.rs`) | Boot today |
|---|---|
| `Connect :1239`, `Login :1258`, `Logout :1261` | delegate to `connect_command` / `login_command` / `logout_command` (per-fn futures) |
| `Boards::{List :1262, Roster :1275, Select :1286, Create :1322, Rename :1335, Publish :1344 (2 sites), Color :1390, Archive :1403, Unarchive :1412, Delete :1421, Reset :1430, Move :1439 (2 sites), Unbind :1509, Reconcile :1518}` | **inline** `run_core` bodies (16 sites; the two `Move` bodies are the largest — they bootstrap the whole app inline) |
| `Boards::Use :1315` | no future (sync `report_to`) |
| `Stacks::{Add :1531, Rename :1549, Delete :1558, Move :1569}` | **inline** ×4 |
| `Labels::{List :1578, Add :1589, Edit :1607, Delete :1624, Restore :1635}` | **inline** ×5 |
| `Tasks::List :1646` | **inline direct boot** — `core_ctx` + `tasks::list(...).await` in the arm, no `run_core` |
| `Tasks::Show :1661`, `Tasks::Delete :1740`, `Tasks::Rules::Clear :1761`, `Tasks::Undo :1786`, `Tasks::Undo To :1795`, `Tasks::Redo :1807`, `Tasks::Redo To :1816`, `Tasks::History :1831`, `Find :1846` | **inline** `run_core` ×9 |
| `Capture :1672`, `Tasks::Add :1678`, `Tasks::Done :1690`, `Tasks::Move :1700`, `Tasks::Edit :1729`, `Tasks::Label :1962`, `Tasks::Unlabel :1970` | **inline** `run_mutation` ×7 |
| `Tasks::Remind :1753`, `Tasks::Repeat :1778`, `Timers :1861`, `Breaks :1867`, `Track :1873`, `Habits :1879`, `Reflection :1883`, `Export :1928`, `Sync :1978`, `Config :1992` | delegate to per-family `*_command` fns (10 arms) |
| `Review::Status :1901`, `Review::Stats :1914` | **boxed** `Pin<Box<dyn Future + Send>>` — the #1899 workaround, with the constraint comment at `:1891-1900` |
| `Status :1993` | no future (sync config read + emit) |
| `Daemon :2004`, `Gui :2005`, `Unlock :2006` | `unreachable!` |

Totals (grep-verified): `grep -c "run_core(" mod.rs` = **36** inline
sites; `grep -c "run_mutation(" mod.rs` = **7**; 1 direct inline boot;
2 boxed; 10 delegating arms + 3 ceremony delegates; 3 futureless. The
`run_core`/`run_mutation` shapes (`mod.rs:2032-2048`, `:3120-3137`)
are generic over `Fut` — **an inline `async move` block type-checks
today**, which is exactly how the ceiling stayed reachable.

**Same-shape sibling (out of scope, filed)**: `dispatch_line`
(`mod.rs:2316-2481`) unions one future per family (`*_line` calls)
plus an inline `Unlock` arm awaiting `run_remediation` (`:2350-2354`).
No overflow observed there; **backlog #2128** owns its measurement —
chunk 4's step-0 probe comments the number there. Its fix is NOT this
chunk.

### 7b. Step 0 — the measurement (the issue asks for a number first)

A throwaway probe (never lands), beside the existing routing test's
idiom (`tests/core/dispatch_routing.rs:546`, the `run!` macro builds a
`ctx` and awaits `dispatch`): construct the future WITHOUT polling and
print its size —

```rust
#[test]
fn zz_throwaway_dispatch_future_size() {
    let dir = tempdir();
    common::write_test_config(&dir.path().join("taskboard.toml"), None, None).expect("config");
    let mut out = Vec::new();
    let mut err = Vec::new();
    let fut = dispatch(Command::Tasks { cmd: TasksCmd::Undo { mode: None } },
                       ctx(dir.path(), &mut out, &mut err));
    println!("DIAG1899 dispatch future = {} bytes", std::mem::size_of_val(&fut));
    drop(fut);
}
```

(the async fn's future type is one type for every command variant —
one construction suffices). Record the number; extend the probe to
`dispatch_line`'s future the same way (a `CoreSession` + `App` —
`tests/core/repl.rs` builds both; best effort — if the fixture is
heavier than it looks, say so and leave #2128's number to its own
chunk). Also record `RUST_MIN_STACK` if set. Run gated:
`scripts/memory-gate.sh cargo nextest run -p taskboard-app -E
'test(zz_throwaway_dispatch_future_size)'`. Every number here is **to
be measured by the implementer**; the probe run happens twice (pre-fix
and post-fix) and both numbers go into the measurement plan-note
commit:

```text
docs(plan): record the dispatch future measurement (#1899)
```

which appends a short "Measurement (#1899)" section to THIS file (pre-
and post-fix bytes; the `dispatch_line` number commented on #2128).
The ceiling comparison stays qualitative (one more inline arm overflowed
— the stage-3 comment below); the plan makes no size-budget assertion.

### 7c. The design: the ceiling becomes unreachable by TYPE

The dispatcher's preference, adopted. One alias + one minting helper +
two signature changes make an inline arm a compile error:

1. **`type CoreBoot<T>`** (private, `mod.rs`, near `run_core`):

   ```rust
   /// The heap-resident core-boot future. The one-shot `dispatch`
   /// future is polled from the thread stack, and its inline-variant
   /// set sat near the box's stack ceiling: one more inline core-boot
   /// arm overflowed the routing test (#1899 — the `Review` arms'
   /// workaround, now the law). Every boot rides the heap through
   /// [`boot`]; an inline `async move` body no longer type-checks.
   type CoreBoot<T> = Pin<Box<dyn Future<Output = Result<T, CommandError>> + Send>>;
   ```

2. **`fn boot<T, F>`** — the single `Box::pin`, carrying the law
   comment (moved verbatim-in-spirit from the Review arm's comment,
   `mod.rs:1891-1900`, which the edit deletes):

   ```rust
   fn boot<T, F>(future: F) -> CoreBoot<T>
   where
       F: Future<Output = Result<T, CommandError>> + Send + 'static,
   {
       Box::pin(future)
   }
   ```

3. **`run_core` loses `F, Fut`** (`mod.rs:2032-2048`):

   ```rust
   async fn run_core<T, R>(
       io: &mut CommandIo<'_>,
       config_path: Option<PathBuf>,
       render: R,
       body: impl FnOnce(AppConfig, Arc<dyn CredentialStore>) -> CoreBoot<T>,
   ) -> u8
   where
       T: serde::Serialize,
       R: FnOnce(&T) -> String,
   ```

   body unchanged (`body(config, store).await`).

4. **`run_mutation` likewise** (`mod.rs:3120-3137`): `body: impl
   FnOnce(AppConfig, Arc<dyn CredentialStore>) -> CoreBoot<output::
   MutationReceipt>`, generics `F, Fut` dropped, body unchanged.

5. **Every call site wraps its body in `boot(...)`** — the mechanical
   rule, applied at all ~73 sites (36 `run_core` in `mod.rs`, 7
   `run_mutation` in `mod.rs`, and the per-family modules' 30
   `run_core` sites: `reflection.rs` ×5 `:663,672,681,690,699`,
   `reminders.rs` ×5 `:544,553,562,571,583`, `habits.rs` ×1 `:1271`,
   `repeat.rs` ×2 `:631,640`, `timers.rs` ×4 `:443,452,461,473`,
   `breaks.rs` ×3 `:328,337,351`, `track.rs` ×10
   `:1760,1767,1775,1784,1793,1807,1818,1827,1835,1850`):

   ```rust
   move |config, store| boot(async move { …existing body unchanged… })
   ```

   Boxing the per-family sites too is in scope by the issue's own
   direction ("box the core-boot futures uniformly") and shrinks the
   delegate futures `dispatch` holds as locals — the one-shot future
   wins twice.

6. **The `Review` arms simplify** (`mod.rs:1901-1926`): the verbose
   return-type spelling and `Box::pin` disappear —

   ```rust
   ReviewCmd::Status => {
       run_core(
           &mut ctx.io,
           ctx.config_path.clone(),
           output::render_text_review_status,
           move |config, store| boot(review::status(config, store)),
       )
       .await
   }
   ```

   (`ReviewCmd::Stats` the same with `review::stats` /
   `output::render_text_review_stats`), and the constraint comment
   `:1891-1900` moves to `CoreBoot`/`boot` (7c.1-7c.2).

7. **The `Tasks::List` arm** (`mod.rs:1646-1660`) — the one boot
   outside `run_core` — routes through the alias while keeping its
   pre-boot `standalone` computation:

   ```rust
   Command::Tasks { cmd: TasksCmd::List { stack } } => match core_ctx(ctx.config_path.clone()) {
       Ok((config, store)) => {
           let standalone = crate::connectors::configured_connectors(&config)
               .expect("connector names validated by AppConfig::load — core_ctx yields validated configs")
               .is_empty();
           emit_result(
               &mut ctx.io,
               boot(async move { tasks::list(config, store, stack.as_deref()).await }),
               |list| tasks::render_text_list(list, standalone),
           )
       }
       Err(err) => report_to(&mut ctx.io, &err),
   },
   ```

   (`emit_result` takes the awaited `Result`, so the boot is awaited at
   the call — on the heap.)

**Why no size-budget assertion**: a size pin would assert an upper
bound on success (AGENTS §5's no-quality-ceilings litmus fails — the
code getting strictly better, e.g. a smaller future after a refactor,
could trip a stale budget), and the number is profile-dependent (the
future's byte size is type-driven, but the stack HEADROOM the budget
must be derived from is frame-layout- and profile-dependent; CI runs
debug). The type law has none of those failure modes: it cannot pass a
worse future, and it cannot rot.

### 7d. RED evidence

- **Historical runtime RED (measured, on the record)** — the stage-3
  comment on #1899 (quoted verbatim): reverting one `Review` arm to
  the inline closure made
  `core/dispatch_routing.rs::one_shot_core_verbs_route_success_end_to_end`
  abort deterministically (`fatal runtime error: stack overflow`,
  SIGABRT); boxed, the same test passes in ~0.7s. Do not re-run; cite.
- **The new compile-time RED (the design's pin)** — on the LANDED
  post-fix tree, revert any ONE site (e.g. `Review::Status`) to the
  old inline spelling `move |config, store| async move { … }`:
  `scripts/memory-gate.sh cargo check -p taskboard-app` FAILS with
  mismatched types (expected `Pin<Box<dyn Future<…> + Send>>`, found
  async block) — the ceiling is now a compile error, not a runtime
  abort. **To be measured by the implementer.**
- **The routing test is the green witness**: after the fix,
  `scripts/memory-gate.sh cargo nextest run -p taskboard-app -E
  'test(one_shot_core_verbs_route_success_end_to_end)'` green.

### 7e. Verification (**to be measured by the implementer**)

```sh
scripts/run-quality-gates.sh cargo nextest run -p taskboard-app
scripts/run-quality-gates.sh cargo nextest run --workspace   # the batch's final gate, after this chunk
```

Expected: the whole app suite green (the CLI handler suites pin every
verb's output — unchanged, since only the future's storage moves);
zero golden bytes; `git status --short` empty after the final commit.
CLI output cannot change: no arm's awaits, ordering, or render changes
— only where the boot future lives.

### 7f. Commit

```text
refactor(app): every one-shot core-boot future rides the heap (#1899)

The one-shot dispatch future is polled from the thread stack and its
inline-variant set sat near the ceiling: one more inline core-boot arm
overflowed core/dispatch_routing.rs's end-to-end routing test with a
stack-overflow abort (the Review arms carried a boxed workaround with
a constraint comment). The ceiling is now unreachable by type:
CoreBoot (Pin<Box<dyn Future + Send>>) + boot() replace run_core's and
run_mutation's Fut generic, so an inline async-move body no longer
type-checks — the workaround's comment becomes the law, stated once
at the mint. All ~73 core-boot call sites (dispatch's 44, the
per-family commands' 30) wrap in boot(); the Review arms drop their
verbose spelling; the Tasks::List arm's direct boot rides the alias
too. Measured: <pre-fix> → <post-fix> bytes (plan note). No CLI
output change.

Closes #1899
```

(the two measured numbers fill the placeholders from §7b's plan-note).

## 8. Conflicts with the in-flight lanes (binding)

Three implementer lanes are in flight. The planner verified the open
PRs' file lists read-only (`gh pr diff --name-only`, 2026-12-21) and
the dispatcher's lane list; the union:

| Lane | PR / branch | Files (verified) | This batch's touch | Disjoint? |
|---|---|---|---|---|
| UI/dx | #2117 `fix/ui-habit-quota-popover-walk` | `src/adapter/{interpret,mod,sync}.rs`, `src/adapter/seams/habit.rs`, `src/keyscope.rs`, `tests/journeys/{habit_family_journeys,journeys_support}.rs`, `ui/app-window.slint`, `ui/compositions/habits.slint` (the dispatcher's list also names `src/view_state.rs`, `src/adapter/seams/today.rs`, `tests/support/harness.rs`, `tests/probes/virtualisation.rs`, several `ui/*.slint`) | none — chunks 1–3 touch no lane file; chunk 4 is app-crate only | **disjoint** |
| Dev-tooling (goldens/atlas) | #2107 `test/ui-track-entries-goldens`, #2103 `test/ui-golden-coverage-batch` | `tests/atlas/*`, `tests/goldens/*` (incl. `manifest.toml`), `tests/journeys/golden_visuals.rs` (the dispatcher's list also names `ui/widgets/text-field.slint`) | none — this batch touches NO golden and no atlas file | **disjoint** |
| CLI | in flight, not yet a visible PR | `crates/taskboard-app/src/commands/mod.rs` (a new arm in `error_detail()`, `mod.rs:789`) + `crates/taskboard-app/tests/` | **chunk 4** edits `mod.rs` heavily (44 call sites + 2 signatures) | **CONFLICT — chunk 4 MUST NOT start before the CLI lane's PR has landed** (dispatcher confirms); chunks 1–3 touch `crates/taskboard-app/src/commands/tasks.rs` (comment-only, 4c.5) — different file from the lane's `mod.rs`, safe |

`main` will have moved: the batch's first step is the fetch+rebase of
§2, and every chunk re-anchors its quoted lines before editing. The
implementer tells the dispatcher when chunk 4 is next so the gate is
checked, not assumed.

## 9. Pixel account (the golden ledger)

**Zero golden bytes expected for every chunk.** No chunk touches
paint, layout constants, or any captured surface: chunk 1's re-point
is arithmetic-preserving (the phrase bytes are identical by
construction — same saturating conversions in the same order), chunks
2–4 touch no rendering code. The proof per chunk:
`git status --short crates/taskboard-ui-slint/tests/goldens/` prints
nothing; chunk 1 additionally runs both golden corpora green (§4f).
A golden diff in any chunk is a STOP (report it; never re-baseline;
never `TASKBOARD_REGEN_GOLDENS=1`). The planner measured no goldens
(no cargo — the compile budget belongs to the three lanes); the
implementer's green runs are the account.

## 10. Accept-list notes (`scripts/mutation-accepted.txt`, 290 lines — numbers-only shifts only)

Read-only greps (measured, on `18e15a0a2`):

- **Chunk 2 (#1988)** deletes `undo.rs:4235-4237` → the three
  `plan_redo_to` rows BELOW the deletion shift −3: `:4261` → `:4258`,
  `:4262` → `:4259` (two rows share `:4262`). The rows above
  (`:4085`, `:4098` ×2, `walk_budget`/`WalkMirror`) are unaffected.
  Same-commit edit, house annotation "shifted 2026-12-21 by the
  dead-guard deletion (#1988); numbers only".
- **Chunk 1 (#1866)**: 21 `presentation.rs` rows sit below the edited
  regions (measured set: `:7066` `connector_row_status`; `:9101` ×2,
  `:9190` phrase rows; `:9635-9645` `habit_month_label` ×11;
  `:9656`, `:9669`, `:9760-9761`, `:9801`) — all shift by the uniform
  delta of the presentation.rs edit (deletions at `:5502-5610` + the
  `tracked_total` body shrink at `:2604-2630`; compute the delta from
  the actual diff, apply to all 21, annotate "shifted 2026-12-21 by
  the D17 fold consolidation (#1866); numbers only"). The two
  `tracking.rs` rows (`:538`, `:547` `break_crossing`) shift only if
  the 4c.4 comment edit is line-count-non-neutral — prefer neutral.
  (Amended 2026-12-21, stage-3 review: the file carries 77
  `presentation.rs` rows in three distanced bands, not 21 — 29 rows at
  `≤:2551` sit above every hunk and do not move; 27 rows at
  `:3091–3884` sit between the `split_seconds` hunk and the deleted
  tests and shift −11 (the hunks above them net −18 −1 +8); the 21
  rows at `≥:5626` shift the net −120. An at-merge carry applies all
  three bands, never one uniform delta.)
- **Chunks 3/4 (#1869, #1899)**: no accept rows at any coordinate
  these chunks touch (grep-verified: no `test_platform.rs`,
  `keymap_adapter_tests.rs`, `view_component_tests.rs`, or
  `taskboard-app/src/commands/mod.rs` rows at all). Chunk 4's
  per-family wraps move lines in files with no rows (`reflection.rs`,
  `reminders.rs`, `habits.rs`, `repeat.rs`, `timers.rs`, `breaks.rs`,
  `track.rs` — grep-verified zero rows). No shift needed.

Re-shifts are `cargo mutants --list`-verifiable (a listing, allowed)
or hand-matched by function name; never a mutants run.

## 11. Structural laws the chunks must not trip

- The `capture_` prefix reservation (`tests/support/legacy_walks.rs`
  settle-table subject): the batch adds no `capture_*` fn.
- The settle-hook bijection (`tests/atlas/settle_hooks.rs`) and the
  seam exactly-once manifests (`tests/inventory/seam_inventory.rs`
  `:688`, `:764`): no atlas capture, no adapter seam, no push function
  added — `advance_test_clock` is a cfg(test) helper in the lib's own
  test platform, not an adapter seam; if a manifest complains, STOP
  and report (§6f).
- The two-sided honesty rule for source inventories: chunk 3's fold
  asserts live == sanctioned exactly, both directions (§6d.4).
- No sleeps, no text assertions, typed outcomes only; one behaviour,
  one test, lowest layer (chunk 1's deletion is the consolidation
  reasoned at §4c.3; chunk 2 adds no test because both pins exist —
  §5c).
- SPDX header on the batch's one new file
  (`tests/inventory/backend_naming_inventory.rs`:
  `// SPDX-License-Identifier: AGPL-3.0-only`, the UI crate's tier).
  `#![forbid(unsafe_code)]` untouched everywhere (the batch adds no
  crate attributes).
- Known flake to expect in app-crate runs:
  `it_restore_cli::us6_s2_nondelete_target_refuses_typed` (#1888) —
  if seen, comment on #1888; never change the test.

## 12. Stage prompts

### Prompt 2 (implementation — one agent, all four chunks)

```text
You are the stage-2 IMPLEMENTATION agent for the small-Rust batch (branch fix/rust-small-batch-2026-12-21) in the worktree /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-rust-small-batch-2026-12-21. Sibling agents work in OTHER worktrees — never touch their paths; never touch the main checkout, never main, never push.

1. Read AGENTS.md, docs/testing_strategy.org (§9 hard rules), docs/agent_dispatch.org, and the plan .artifacts/plans/2026-12-21-rust-small-batch-plan.md in the worktree. Recreate the worktree on the branch if missing (git worktree add -b fix/rust-small-batch-2026-12-21 … off the fetched origin/main; never `git worktree add <path> main`); run scripts/worktree-doctor.sh from the main checkout first — nonzero exit means a resource floor is breached: STOP and report.

2. FIRST STEP: cd into the worktree; git fetch origin --prune && git rebase origin/main — main has moved past the plan's base 18e15a0a2; re-anchor every quoted line before editing. Commit this plan file FIRST: docs(plan): the small-Rust batch plan (#1866 #1988 #1869 #1899).

3. THE CWD LAW: the shell's cwd RESETS between commands. EVERY cargo (or tree-reading) command starts `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-rust-small-batch-2026-12-21 && …` — no exceptions. The build dir /var/tmp/taskboard-target/fix-rust-small-batch-2026-12-21 is COLD — the first gated run pays the cold compile; background it per the long-command discipline (§2 of the plan) and do useful work between polls.

4. Implement exactly the FOUR chunks in the plan's commit order (§3: #1866 → #1988 → #1869 → #1899), TDD where tests are involved, ONE standalone commit per issue with the exact subjects/bodies/Closes lines of §4h/§5f/§6g/§7f. CHUNK 4 IS GATED: it MUST NOT start before the CLI lane's PR (commands/mod.rs error_detail()) has landed — if the dispatcher has not confirmed the landing, implement chunks 1–3, report, and end; do not wait. The planner's bite recipes (§4e/§5d/§6e) are throwaway proof instruments: run them, record the output in your report, restore the tree byte-identically — they never land. `git status --short` must show nothing but your commits' files at each commit boundary.

5. Per-chunk gates exactly as the plan §2/§4f/§5e/§6f/§7e spell them: every cargo command through scripts/run-quality-gates.sh <command…> (whole crates, the final workspace suite) or scripts/memory-gate.sh <command…> (targeted filters; binary selectors like --lib / --test structural are separate arguments, ONE -E 'test(a) | test(b)' filter per run); the pre-commit hooks run on every explicit commit and never with --no-verify; cargo test --doc for the affected crates; NEVER the coverage trio, never cargo mutants (cargo mutants --list only for the §10 accept-list re-shifts), never TASKBOARD_REGEN_GOLDENS=1.

6. Golden account: zero golden bytes expected (plan §9). After every chunk: git status --short crates/taskboard-ui-slint/tests/goldens/ must print nothing. A golden diff is a STOP — report it, never re-baseline.

7. Hard rules: no sleeps; no text assertions (typed outcomes and structural facts only); one behaviour, one test, lowest layer; never weaken a test; SPDX AGPL-3.0-only header on the one new file (tests/inventory/backend_naming_inventory.rs); the workspace forbids unsafe in every crate except taskboard-ui-slint. Apply the §10 accept-list number-only shifts in the chunks that move those lines.

8. Chunk 4's step 0: the throwaway zz_throwaway_dispatch_future_size probe (plan §7b), run gated, numbers recorded in the docs(plan) measurement commit; comment the dispatch_line number on backlog #2128.

9. Known flake: it_restore_cli::us6_s2_nondelete_target_refuses_typed (#1888) — if you see it, comment on #1888; never change the test.

10. No push, no PR — shipping is stage 3's last task. Backlog issues: open/comment on `backlog:` GitHub issues autonomously for any out-of-scope finding (AGENTS §7 standing authorization) — "no push" never means "no issues"; list the numbers in your report.

Report: per-commit gate results (nextest summary lines), the measured numbers (dispatch future pre/post, the bite outputs), any deviation from the plan and why.
```

### Prompt 3 (review)

```text
You are the stage-3 REVIEW agent for the small-Rust batch (branch fix/rust-small-batch-2026-12-21).

1. Read AGENTS.md, docs/testing_strategy.org §9, docs/agent_dispatch.org, the dispatch discipline, and the plan .artifacts/plans/2026-12-21-rust-small-batch-plan.md; then begin by rebasing onto main — git fetch origin --prune, rebase the branch onto origin/main (drop already-merged duplicates; resolve only real conflicts; push --force-with-lease if history rewrote) — then review the full branch diff versus the post-rebase base in /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-rust-small-batch-2026-12-21.

2. Functional focus — the invariants that could silently break:
   (a) chunk 1: presentation::tracked_total delegates to taskboard_domain::tracked_total_seconds and the ONLY presentation-owned arithmetic left is split_seconds (shared with part_total, one body); the four deleted tests' laws are pinned by tracking.rs:815-859 (read them — a law left unpinned is a BLOCKER); the two kept tests pin the split; the app phrase mirror's comment records the landed state and the phrase CODE is untouched; zero CLI-output risk proven by the app suite green;
   (b) chunk 2: the diff is EXACTLY the three deleted lines (undo.rs is_empty guard) plus the accept-list −3 shift — any other undo.rs change is a finding; the two refusal pins (us2_ac2_stale_target_refuses_typed, redo_to_replans_a_root_target_from_the_emptied_line) are untouched and green;
   (c) chunk 3: the crate names i_slint_backend_testing in exactly src/test_platform.rs and tests/support/driver.rs (grep it yourself, word-boundary aware, comments/strings blanked); the fold's live set is asserted two-sided; the new inventory file carries the SPDX header and joins structural.rs; the atlas plan amendment is a dated parenthetical, not a rewrite;
   (d) chunk 4: CoreBoot + boot are the ONLY Box::pin spellings; every one of the ~73 wrapped sites compiles through the alias (an unwrapped inline body anywhere is a BLOCKER — the ceiling must be unreachable by type); the Review arms' constraint comment lives at CoreBoot/boot, not duplicated at the arms; the measurement plan-note records pre AND post numbers; no size-budget assertion exists;
   (e) every commit is standalone with its exact `Closes #N` (four commits + two docs(plan) commits, plan §3's order); the branch diff contains no throwaway probe (the §4e/§5d/§6e/§7b instruments must appear nowhere);
   (f) the golden ledger is empty (plan §9) and no test was weakened.

3. Code-quality mandate: beyond functional review, evaluate (a) code quality: naming, comment discipline (comments state constraints, not narration), idiomatic use of the approved stack, no dead code or speculative generality, test quality per AGENTS §5; (b) the Single Responsibility Principle: the crate-role boundaries of AGENTS §2 are the SRP line — a boundary violation is an SRP violation (chunk 1 keeps the fold in domain and the split in presentation — check no type moved crates); (c) a single level of abstraction per function body. Findings are fixed on the branch like any other finding.

4. Re-run the gate yourself per the long-command discipline (plan §2 — restate it verbatim; the CWD law included): pre-commit hooks + `scripts/run-quality-gates.sh cargo nextest run --workspace` FROM THE WORKTREE; any failure is a finding. Never the coverage trio, never mutants, never a golden regen.

5. Fix every issue directly on the branch (amend/reword — no duplicate-subject fixups).

6. Ship: push the branch, open the PR to main with gh (body: the four issues, the pixel account, the merge class — plan §2), and REPORT — your scope ENDS at PR-open. The dispatcher owns `gh pr checks --watch`, the mergeStateStatus CLEAN verification, teardown, and at-merge issue closures. <main is branch-protected: never merge; the user merges on GitHub.>

7. Backlog issues: open/comment on `backlog:` GitHub issues autonomously for any out-of-scope finding (AGENTS §7 standing authorization); list the numbers in your report.

Report: verdict, findings (functional + mandate), what you fixed, PR URL. Never merge; never touch main; do not watch CI.
```

## 13. Completion bookkeeping / out of scope

- Each chunk's commit closes exactly its issue (`Closes #N`); the
  dispatcher performs the at-merge closures.
- **Deliberately not dispatched here**:
  - **#2128** (`dispatch_line`'s future-union shape) — filed by the
    planner (2026-12-21): the session line dispatcher has #1899's
    shape class; unmeasured; chunk 4's step-0 probe comments its
    number there. Its fix (if any) is a future chunk after the same
    measure-first discipline.
  - **The phrase-glue single-home** — not an issue: the D7 mirror is
    deliberate and documented in-code (§4g); a unification would be a
    fresh design question for the operator.
  - **A dispatch per-family split** (option A of #1899) — the
    delegate pattern already covers 13 arms; extending it was
    weighed and rejected in favour of the uniform type law (§7c).
- **Follow-ups that open when this lands**: none new — #2128 waits on
  chunk 4's measurement comment; every other thread this batch touches
  (the #1869 claim, the #1866 consolidation note) is closed in place.

## 14. Measurement (#1899)

Measured on this branch (debug profile, x86_64 Linux dev box, the
`scheme-D` per-branch target dir, `RUST_MIN_STACK` unset in the
environment):

- The one-shot `dispatch` future (`zz_throwaway_dispatch_future_size`,
  constructed without polling, `size_of_val`): **11 776 bytes pre-fix
  → 9 520 bytes post-fix** (−2 256). The remaining bulk is the
  delegate futures `dispatch` still holds per delegating arm — the
  per-family boots now ride the heap too, so the inline-variant set
  that grew the union is gone.
- The session `dispatch_line` future (same probe shape, best effort):
  **5 504 bytes** — untouched by this chunk; recorded on backlog
  #2128, which owns its fix.
- The compile-time RED (`§7d`, measured as a throwaway on the fixed
  tree): reverting the `ReviewCmd::Status` site to the inline spelling
  fails `cargo check` with `error[E0308]: mismatched types` —
  "expected `Pin<Box<dyn Future<Output = _> + Send>>`, found `async`
  block" — the ceiling is a compile error, not a runtime abort.
- The historical runtime RED (§7d) stays cited, not re-run: the
  stage-3 comment on #1899 measured the inline revert aborting
  `one_shot_core_verbs_route_success_end_to_end` with a stack
  overflow (SIGABRT); boxed, the same test passes (~0.7 s — measured
  again green on this branch).
