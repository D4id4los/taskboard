# Plan — one shared fixture builder for freshly stamped `Task` rows (#2191, chunk 1: taskboard-domain)

- **Date**: 2026-12-22
- **Kind**: stage-1 chunk plan (three-stage protocol) — one chunk: land the
  shared way to build a freshly stamped task row in `taskboard-domain`
  (the production constructor `TaskClocks::stamped(at)` plus the gated
  `test_support` row builder `stamped_task`), adopt it across the domain
  crate's own fixtures, and retire the domain's four private uniform-stamp
  helpers. The other crates' adoption is chunked into follow-up issues
  #2199 (state/storage/app/sync) and #2200 (ui-slint).
- **Origin**: issue #2191 (`p3` `refactoring` `testing` `backlog`
  `effort:medium` `scope:existing`); the #1770 precedent (its
  `stamped`/`seed_populated_task` lane-local workaround landed with PR
  #2195); the #2189 family precedent (one shared helper chunk + follow-up
  issues, #2193).
- **Status**: READY — test-infrastructure refactor plus one behaviour-neutral
  production constructor; no UI surface delta (§8); merges on green (§11).
- **All `file:line` citations verified on this tree**
  (`refactor/task-fixture-builder-2026-12-22` @ `6728cb784` = `origin/main`)
  by this planner. Every command named in §1 was run to produce the counts
  quoted.

## 1. Premise check (the inventory)

**Method.** `grep -rn 'TaskClocks {' crates/ --include='*.rs'` finds every
literal. A literal is **uniform** when all 13 field values are the same
expression (classifier: capture each literal's `field: value,` pairs; uniform
iff ≥10 fields captured and one distinct value). A literal is **test-side**
when it sits under a `#[cfg(test)]`/`#[cfg(any(test, feature =
"test-support"))]` module, in `tests/`, `benches/`, `examples/`,
`src/test_support/`, or in a file that is a test-only module of its parent
(`journal/tests.rs`, `undo/tests.rs`, `merge_testutil.rs`
(lib.rs:90), `*_tests.rs`). Everything else is production. A nested
start line (the inner capture of the same literal) is counted once.

**Premise correction.** The issue text says "40 files hold 64 literals";
measured at `6728cb784`: **135 literals across 69 files**. The per-crate
*file* counts quoted by the dispatcher reproduce exactly (app 8, domain 24,
state 7, storage-sqlite 6, sync-files 1, sync-files-nextcloud 1,
sync-nextcloud 4, ui-slint 18 files); the literal count is what was off.
Nothing else in the issue's claim changes: no shared builder exists (the
domain's `test_support` has `mint_task` with a *fixed epoch* stamp but
nothing parameterised by an instant — `test_support/entities.rs:301-340`),
and the live counted block the issue cites is real (`cli_verbs.rs:13-38` ↔
`cli_attach.rs:13-38`).

**The split** (outer sites; nested captures removed):

| Bucket | Count | Where |
|---|---|---|
| Uniform **test** stamps (plain literals) | **93** | domain 29, ui-slint 28, state 13, app 10, sync-nextcloud 5, storage-sqlite 5, sync-files-nextcloud 2, sync-files 1 |
| Uniform **helper/mint** shapes (test-side) | **3** | `clocks_at` (merge_testutil.rs:78), `clock_at` (test_support/contract.rs:544), the `mint_task` epoch literal (test_support/entities.rs:321) |
| Uniform **production** helpers/example | **3** | `all_task_clocks` (command.rs:5326), `clocks_from` (merge.rs:306), the `push.rs` doc example (:366) |
| Per-field stamps (production decode/merge — **out of scope**) | 5 | merge.rs:2353, reconcile.rs:619, repo.rs:679, board_cycle.rs:987, board_payload.rs:399 |
| Per-field **test** stamps (**out of scope**) | ~12 | appdata.rs:4265, reconcile.rs:2134/2154, snapshots.rs:1762/3249, storage benches 191/193, e2e_hermetic.rs:626/697/827, … |

**Whole-row literals.** The `Task { … }` row shape is hand-built around the
uniform stamp in ~30 fixtures; the app crate carries a near-twin pair
(`cli_verbs.rs:1708-1762` seeder vs `cli_attach.rs:639-670`
`seed_populated_task`), and the domain's own mints (`mint_task`,
test_support/entities.rs:301) already prove the row-builder shape the issue
asks to extend.

**In-domain duplication density (the decisive finding).** The domain crate
alone carries **four private uniform-stamp helpers** plus two inline copies:

- `crates/taskboard-domain/src/command.rs:5326` — `fn all_task_clocks(now:
  DateTime<Utc>) -> TaskClocks`, **production** code (before the test module
  at :5375), called at :1347 (task restore), :1634, :1759, :4721 (fresh
  task-create paths), and in test assertions at :5978, :17541, :20231
  (imported at :17415).
- `crates/taskboard-domain/src/merge.rs:306` — `fn clocks_from(ts:
  DateTime<Utc>) -> crate::entities::TaskClocks`, **production** code, called
  at :298 (remote adoption — exactly what the `TaskClocks` doc comment
  promises: entities.rs:407-410 "remote adoption stamps every clock with the
  remote `lastModified`").
- `crates/taskboard-domain/src/merge_testutil.rs:78` — `pub(crate) fn
  clocks_at(t: i64)` (test util, 9 call lines across merge.rs, pipeline.rs,
  contract.rs, merge_testutil.rs).
- `crates/taskboard-domain/src/test_support/contract.rs:544` — `fn
  clock_at(secs: i64)` (contract-harness fixture).
- `crates/taskboard-domain/src/test_support/entities.rs:321-335` —
  `mint_task`'s inline epoch-stamped `TaskClocks` literal.
- `crates/taskboard-domain/src/push.rs:366-380` — a doc example spelling the
  13-field uniform literal.

Production code itself hand-copies the shape; this settles the option A/B
question (§2, D1) from evidence rather than taste.

## 2. Measured reality (binding decisions)

### D1 — Option A: a production constructor `TaskClocks::stamped(at)` (not test-support-only)

Option B (test-support-only builder) cannot retire the two **production**
helpers (`all_task_clocks`, `clocks_from`): a test-only module cannot be
called from `command.rs`'s planner or `merge.rs`'s adoption path. Both
helpers are private one-call-site-shape copies of the same concept — "every
field written at one instant", the stamp a fresh local row carries
(command.rs:1347/1634/1759/4721) and the stamp remote adoption writes
(merge.rs:298, documented on the type at entities.rs:407-410). The house
policy picks option A outright:

- AGENTS.md §2 "Type-driven design policy": the A1 pattern is hand-rolled
  constructors at the boundary; and "the workspace API is internal … API
  churn … are *not* decision variables. If the change improves the code —
  cleaner, more elegant, more provably correct — make it."
- House style precedent on the sibling type: `impl BoardClocks { /// …
  #[must_use] pub fn epoch() -> DateTime<Utc> }` (entities.rs:563-571).
- The issue's own proposal names option A first, and the #1770 workaround
  (`stamped` in cli_attach.rs:618-636) already validated the name and shape.

A production constructor with real production callers (the two retired
helpers' five call sites) is not speculative API.

**Shape** (entities.rs, new `impl TaskClocks` block inserted after
`kind_clock_default`, entities.rs:446-449):

```rust
impl TaskClocks {
    /// The uniform write stamp: every field written at `at` — the stamp
    /// a freshly created local row carries (planner create/restore
    /// paths) and the stamp remote adoption writes (every clock set to
    /// the remote `lastModified`).
    #[must_use]
    pub fn stamped(at: DateTime<Utc>) -> Self {
        Self {
            title: at,
            description: at,
            duedate: at,
            scheduled: at,
            done: at,
            position: at,
            effort: at,
            importance: at,
            urgency: at,
            recur: at,
            kind: at,
            archived: at,
            deleted: at,
        }
    }
}
```

`TaskClocks` is re-exported at the crate root (lib.rs:118), so every crate
can call `taskboard_domain::TaskClocks::stamped` with no new import surface.
The parameter name `at` is safe against the SonarCloud duplication gate: no
unchanged file carries a 10+-line uniform run spelled `X: at,` in
`TaskClocks` field order (checked: the only `at`-stamped literals are
3–4-field `BoardClocks`/`StackClocks` fixtures at state.rs:1364/1378 and one
per-field TaskClocks at snapshots.rs:3250 — all under the 10-line window;
`title: instant,`/`title: when,`/`title: written_at,` have zero hits, so
`at` is the collision-free choice that also matches the codebase's fixture
idiom `let at = ts(100)`).

### D2 — The row builder: `test_support::entities::stamped_task(raw, stack, title, at)`

The domain's gated test-support module already owns deterministic entity
mints (#1269, `mint_board`/`mint_stack`/`mint_task`/`mint_label`,
test_support/entities.rs:257-360, re-exported at test_support/mod.rs:36-40).
The row builder joins that family, implemented as a functional-record-update
over `mint_task` so the defaults live in exactly one place:

```rust
/// A live, open, standard task of `stack` (the [`mint_task`] defaults)
/// whose clocks are uniformly stamped at `at` — the shape a freshly
/// written row carries.
#[must_use]
pub fn stamped_task(
    raw: u128,
    stack: crate::StackId,
    title: &str,
    at: chrono::DateTime<chrono::Utc>,
) -> crate::entities::Task {
    crate::entities::Task {
        clocks: crate::entities::TaskClocks::stamped(at),
        ..mint_task(raw, stack, title)
    }
}
```

Re-export it from `test_support/mod.rs`'s `entities` use list. Adoption of
the row builder inside chunk 1 is deliberately narrow: `mint_task` itself
(its inline literal becomes `clocks:
crate::entities::TaskClocks::stamped(epoch())`). The remaining in-domain
fixtures keep their per-site row literals and adopt only the *clocks*
constructor — each site's id/field variations are exactly what must NOT be
flattened into a mega-builder (the mechanical-edition guarantee, §4).

### D3 — Helper disposition: delete same-signature copies, delegate converting ones

- **Delete** `all_task_clocks` (command.rs:5326-5343) and `clocks_from`
  (merge.rs:306-323): both have the constructor's exact signature
  (`DateTime<Utc> -> TaskClocks`) — they are pure rename duplicates. Their
  call sites inline `TaskClocks::stamped(...)` byte-equivalently.
- **Delegate** `clocks_at` (merge_testutil.rs:78) and `clock_at`
  (contract.rs:544): both convert `i64` seconds → stamp, a real fixture
  semantic; each becomes a one-line body calling
  `TaskClocks::stamped(ts(t))` / `TaskClocks::stamped(Utc.timestamp_opt(..))`
  and their ~9 call sites stay untouched.

### D4 — Chunking: this plan is chunk 1 (domain); the rest is follow-up issues

`docs/agent_dispatch.org` §5 requires dispatch *plans* to carry verbatim
prompts per chunk; the house precedent for "one shared helper + per-crate
adoption later" is the #2189 → #2193 pair (helper chunk landed first,
follow-up issue carries the migration). Accordingly:

- **Chunk 1 (this plan, this branch)**: the constructor + row builder + full
  domain-crate adoption (25 files, §3). No manifest change (chunk 1 adds no
  dependency: the feature already exists, `taskboard-domain/Cargo.toml`
  `[features] test-support`).
- **Follow-up #2199** (filed by this planner): adoption in
  taskboard-state (13 sites), -storage-sqlite (5), -app (10), -sync-nextcloud
  (5), -sync-files-nextcloud (2), -sync-files (1) — 36 sites; all six already
  dev-depend on `taskboard-domain` with `features = ["test-support"]`
  (state Cargo.toml:20, storage-sqlite:26, app:121, sync-nextcloud:23,
  sync-files:26, sync-files-nextcloud:29), so their adoption is the same
  mechanical edit with zero manifest change. Sequencing inside that chunk:
  state+storage first; the app crate's `tests/cli/cli_attach.rs` LAST (the
  #2187 lane is in flight on that file — branch
  `test/cli-attach-wiremock-echo-2026-12-22`, no PR open yet as of
  2026-12-22; never edit the file in parallel with it).
- **Follow-up #2200** (filed by this planner): ui-slint (28 sites across 15
  files) — the one crate that must FIRST add the `test-support`
  dev-dependency (it currently has only the plain
  `taskboard-domain.workspace = true`, Cargo.toml:12; the feature's optional
  deps — proptest, tracing-subscriber — are pure, so the UI crate's no-IO
  boundary (AGENTS §2) is untouched, and dev-build feature unification
  changes nothing for the lib build since five crates already enable it in
  the workspace test graph).
- #2191 itself closes when #2199 and #2200 have landed (dispatcher's
  at-merge closure), not with chunk 1.

**Why this chunk is one PR**: the constructor, its two production adoptions,
and the domain's fixture adoption are one reviewable unit — splitting the
builder from all adoption would land dead API; splitting adoption per-file
would multiply review overhead for identical hunks.

## 3. The whole allowed diff (chunk 1 — 25 files, all under `crates/taskboard-domain/`)

Every edit is one of exactly four shapes: (i) the new `impl TaskClocks`
block + its test, (ii) the new `stamped_task` fn + re-export + its test,
(iii) a 13-line uniform literal replaced by one `TaskClocks::stamped(x),`
call (or `let`), (iv) a helper deleted or delegated. Per-field sites are
**never touched**.

**Production (4 files):**

1. `crates/taskboard-domain/src/entities.rs` — insert the `impl TaskClocks`
   block (§2 D1) after `kind_clock_default` (:446-449); add test
   `stamped_sets_every_field_to_the_instant` to the existing `mod tests`
   (:882): assert every one of the 13 fields equals `at` (typed field
   equality; one test, lowest layer).
2. `crates/taskboard-domain/src/command.rs` — delete `all_task_clocks`
   (:5326-5343); inline `clocks: TaskClocks::stamped(now)` at the four
   production call sites (:1347, :1634, :1759, :4721); the three test
   assertion call sites (:5978, :17541, :20231) become
   `assert_eq!(…, TaskClocks::stamped(now()))` (same oracle, same
   semantics); drop `all_task_clocks` from the test-module import (:17415);
   adopt the tests-module literal (:5397-5414).
3. `crates/taskboard-domain/src/merge.rs` — delete `clocks_from` (:306-323);
   inline `clocks: crate::entities::TaskClocks::stamped(remote.last_modified)`
   at :298; adopt the test literals (:3760-3774, :8694-8708).
4. `crates/taskboard-domain/src/push.rs` — the doc example (:366-380) becomes
   `/// let clocks = TaskClocks::stamped(t(100));` (the doctest still
   compiles and runs); adopt the tests-module literal (:939-957).

**Test support (4 files):**

5. `crates/taskboard-domain/src/test_support/entities.rs` — add
   `stamped_task` (§2 D2) beside the mints; `mint_task`'s literal
   (:321-335) → `clocks: crate::entities::TaskClocks::stamped(epoch())`; add
   `stamped_task_overrides_only_the_clocks` to `mint_tests` (:362): the
   builder's id is exactly `Uuid::from_u128(raw)`, clocks uniform at `at`,
   and every other field equals `mint_task`'s.
6. `crates/taskboard-domain/src/test_support/mod.rs` — add `stamped_task` to
   the `pub use entities::{…}` list (:36-40).
7. `crates/taskboard-domain/src/test_support/contract.rs` — `clock_at`
   (:544-562) becomes a one-line-body delegate over
   `TaskClocks::stamped(...)`.
8. `crates/taskboard-domain/src/merge_testutil.rs` — `clocks_at` (:78-95)
   becomes a one-line-body delegate over `TaskClocks::stamped(ts(t))`.

**Test modules (17 files — one or more uniform literals each):**

9. `appdata.rs` :9471
10. `board_move.rs` :429
11. `calibration.rs` :233
12. `days.rs` :1062, :1673
13. `find.rs` :290
14. `habit.rs` :3190
15. `journal/tests.rs` :235
16. `order.rs` :202
17. `outbox.rs` :406
18. `persistence.rs` :1068, :1380
19. `pipeline.rs` :2840
20. `reconcile.rs` :775, :1342, :1368, :1751
21. `recur.rs` :2902, :3292, :3580
22. `reflection.rs` :864, :1734
23. `reminders.rs` :2057
24. `state.rs` :1022
25. `undo/tests.rs` :3221

**Explicitly out of the diff (non-goals):** the per-field test literals
(appdata.rs:4265, reconcile.rs:2134/:2154, snapshots.rs:1762/:3249 belong to
the *state* crate anyway, e2e_hermetic.rs:626/697/827, storage benches
:191/:193); the production decode/merge sites (repo.rs:679, board_cycle.rs:987,
board_payload.rs:399, merge.rs:2353, reconcile.rs:619); `all_task_authors`
(command.rs:5308-5324 — same family, different type, 9 literals workspace-wide;
noted to #2191, not scoped); any Cargo.toml; any file outside
`crates/taskboard-domain/`.

## 4. Proof protocol (stage 2 pastes into the commit body)

The chunk changes fixture *spelling*, never test semantics. Proofs:

1. **Test inventory** (the sorted-diff proof). Before editing (the tree is
   at `origin/main`):

   ```sh
   scripts/memory-gate.sh cargo nextest list -p taskboard-domain --lib 2>&1 \
     | grep -v '^memory-gate:' | sort > /var/tmp/tb-nextest-before.txt
   ```

   After the commit, the same command into `…after.txt`; then
   `diff /var/tmp/tb-nextest-before.txt /var/tmp/tb-nextest-after.txt`.
   **Pass iff the diff contains exactly the two added lines** for
   `stamped_sets_every_field_to_the_instant` and
   `stamped_task_overrides_only_the_clocks`, **and zero removed or renamed
   lines.** (The `grep -v` strips the 4 `memory-gate:` banner lines the
   wrapper prints.)

2. **Zero production behaviour change.** The only production edits are the
   two helper deletions and same-value call-site inlines, plus the new
   constructor (no caller changes behaviour). Structural pins: no `.snap`
   or golden file changes (§7), and the domain suite green (§5) — the suite
   asserts the created rows' clocks against the same oracle values
   (`all_task_clocks(now())` → `TaskClocks::stamped(now())`).

3. **Duplication measure BEFORE/AFTER.** BEFORE (clean tree at
   `6728cb784`, recorded by this planner): `changed .rs files: 0; added
   lines: 0`, `exit=0`. AFTER the commit:

   ```sh
   python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10; echo "exit=$?"
   ```

   **Pass iff exit 0 AND no output line containing `counted:`.** Record the
   printed `added lines` totals in the commit body. The chunk deletes ~350
   lines and adds ~55, and the constructor's parameter spelling (`at`) was
   chosen precisely so its 13-line body has no unchanged twin (§2 D1).

4. **Literal-count delta** (the inventory's own before/after): re-run the
   §1 grep after the commit — domain-crate uniform shapes must go
   **35 → 0** (29 plain test literals + `clocks_at` + `clock_at` +
   `mint_task`'s literal + `all_task_clocks` + `clocks_from` + the doctest
   literal; the two delegated helpers' one-line bodies contain no literal),
   tree total **135 → 100**; the ~12 per-field test sites and 5 per-field
   production sites remain untouched.

5. **Uniformity re-check per site.** Before replacing a literal, stage 2
   verifies all 13 fields share one value at that site (the classifier's
   edge cases: `web/render.rs:502-520`-style overlaps live in other crates,
   but a domain site could drift). If a cited site is NOT uniform, leave it
   untouched and record the file:line as a premise correction in the
   report.

## 5. Local gate (touched crate; the workspace suite is CI's)

```sh
scripts/run-quality-gates.sh cargo nextest run -p taskboard-domain
scripts/run-quality-gates.sh cargo test --doc -p taskboard-domain
```

- Pre-commit hooks (fmt + clippy `-D warnings` + drift gates) run on the one
  commit automatically; never `--no-verify`.
- Every cargo invocation goes through `scripts/memory-gate.sh` (or
  `scripts/run-quality-gates.sh` in its argument form ONLY); another agent's
  suite may hold the flock — background anything over ~5 minutes, poll with
  useful work between polls; if the lock stays held and no useful work
  remains, commit all landed work and report "gate deferred: lock held by
  <holder>" (the dispatcher runs the gate).
- No coverage trio locally (CI's Code Coverage job is the oracle); no
  `cargo mutants`; `scripts/mutation-accepted.txt` is never edited by stage
  agents (§6 names the two shifted coordinates for the dispatcher).

## 6. Accept-list inventory (read-only; the dispatcher carries shifts)

`grep` over `scripts/mutation-accepted.txt` for every §3 file:

- **Shift (numbers only, dispatcher-owned): 2 rows.**
  - `crates/taskboard-domain/src/merge.rs:2508:23` (delete `!` in
    apply_remote_soft_delete) — sits BELOW the `clocks_from` deletion
    (:306-323, −15 lines); shifts to ≈`2493:23`.
  - `crates/taskboard-domain/src/habit.rs:3468:61` — sits BELOW the test
    edit at :3190-3204 (−14 lines); shifts to ≈`3454:61`.
  Stage 2 reports the exact post-commit numbers; the dispatcher edits the
  file.
- **Intact, no shift:** command.rs rows `:1086:27`, `:1086:49`, `:1433:37`,
  `:1433:37`, `:1433:76`, `:2648:17`, `:2662:17`, `:4142:23` — all sit ABOVE
  the `all_task_clocks` region (:5326) and the test-module edits; the
  :1347/:1634/:1759/:4721 call-site inlines are same-line-count
  replacements. merge.rs `:196:10` sits above :306. pipeline.rs's 23 rows
  (max `:2523:47`) sit above :2840. reminders.rs rows (max `:1644`) above
  :2057. recur.rs rows (max `:1140`) above :2902. reconcile.rs `:121:33`
  above :775. board_move.rs `:232:32` above :429. days.rs `:387:39` above
  :1062. appdata.rs `:2253:37` above :9471. undo.rs's 10 rows pin `undo.rs`,
  which the chunk does not touch (the edit is in `undo/tests.rs`).
- **No rows exist** for entities.rs, merge_testutil.rs,
  test_support/contract.rs, test_support/entities.rs, test_support/mod.rs,
  find.rs, order.rs, outbox.rs, persistence.rs, push.rs, state.rs,
  journal/tests.rs, calibration.rs, reflection.rs (grep returned none).
  **No pinned row sits on a function this chunk rewrites.**

## 7. Golden ledger

**Zero goldens.** The chunk touches no `.snap`, no `.png`, no
`tests/goldens/` asset: the domain crate owns no snapshot/golden fixtures
(verified: `find crates/taskboard-domain -name '*.snap' -o -name '*.png'` →
empty), and no serialised shape changes (the constructor writes the same
values the literals spelled). Proof line for the commit body:

```sh
git diff origin/main...HEAD --stat -- '*.snap' '*.png'   # must print nothing
```

## 8. UX-gate statement

**Not user-visible.** No verb, badge, view, setting, CLI output, or GUI
element changes: the production constructor is behaviour-neutral (same
values at the same call sites), everything else is test fixture spelling.
Per AGENTS §7's exemption ("pure engine/storage/sync internals exempt") no
UX journey plan is required; no UX journey plan exists in origin, so
`scripts/ux-coverage.sh` does not apply. **Merge class: ON GREEN** (§11).

## 9. Stage 2 prompt

```text
You are the stage-2 IMPLEMENTATION agent for the #2191 chunk 1 ("shared
stamped TaskClocks fixture builder — taskboard-domain", branch
refactor/task-fixture-builder-2026-12-22) of the taskboard repo.

THE CWD TRAP: your worktree is
/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-refactor-task-fixture-builder-2026-12-22
(branch refactor/task-fixture-builder-2026-12-22). The shell tool resets
its working directory between commands: EVERY command must start with
`cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-refactor-task-fixture-builder-2026-12-22 && `
and every file path is absolute under that worktree. Never touch the main
checkout /home/viktoria/src/taskboard (its local main is STALE), another
worktree, or main.

Read first, in order: your stage digest
.artifacts/templates/stage-digests/implementer.md; AGENTS.md (§2 crate
boundaries, §5 testing directives, §7 artefacts, §8 git, §10 gates); the
stage-1 plan .artifacts/plans/2026-12-22-task-fixture-builder-plan.md
(binding: decisions D1-D4, the allowed diff §3, proof protocol §4, gate
§5, accept-list §6); docs/agent_dispatch.org. Then verify the premise
before editing: `git rev-parse --abbrev-ref HEAD` and that `git log
--oneline origin/main..HEAD` is empty.

Implement exactly per the plan §3 — ONE commit, subject
`refactor(domain): share the uniform TaskClocks stamp via TaskClocks::stamped + stamped_task (#2191)`
with a body that records: the §4 proof outputs (test-inventory diff
exactly +2 named tests, dupscan BEFORE/AFTER lines, literal counts 35->0
domain / 135->100 tree, the golden-diff empty line), the two shifted
accept-list coordinates with their exact post-commit numbers, and any
premise correction (a cited site that turned out non-uniform and was left
untouched).

The edit shapes, and nothing else:
1. entities.rs: the impl TaskClocks { stamped(at) } block exactly as plan
   §2 D1 spells it (parameter name `at` — the duplication-gate choice),
   inserted after kind_clock_default; + the test
   stamped_sets_every_field_to_the_instant in the existing mod tests.
2. test_support/entities.rs: stamped_task(raw, stack, title, at) exactly
   as plan §2 D2 spells it; mint_task's literal becomes
   clocks: crate::entities::TaskClocks::stamped(epoch()); + the test
   stamped_task_overrides_only_the_clocks in mint_tests.
3. test_support/mod.rs: add stamped_task to the pub use entities list.
4. command.rs: delete all_task_clocks; inline TaskClocks::stamped(now) at
   its 4 production call sites (plan §3 item 2 has the line numbers); the
   3 assertion call sites become TaskClocks::stamped(now()) — the oracle
   value is identical; update the test-module import; adopt the
   tests-module literal at plan-cited lines.
5. merge.rs: delete clocks_from; inline
   crate::entities::TaskClocks::stamped(remote.last_modified); adopt the
   two test literals.
6. push.rs: the doc example and the test literal per plan §3 item 4.
7. merge_testutil.rs + test_support/contract.rs: one-line-body delegates
   per plan §2 D3 (keep the fn names and signatures; callers untouched).
8. The 17 test-module files: replace each cited 13-line uniform literal
   with one TaskClocks::stamped(<same value expression>) call. BEFORE
   each replacement verify all 13 fields share one value at that site;
   if any field differs, leave the site untouched and record it in the
   report as a premise correction. Clean up imports the replacements
   orphan (clippy -D warnings will fail otherwise).

Do NOT touch: per-field literals (plan §3 non-goals list), all_task_authors,
any Cargo.toml, any file outside crates/taskboard-domain/,
scripts/mutation-accepted.txt (report the two shifted coordinates — merge.rs
2508:23 and habit.rs 3468:61 — with exact new numbers; the dispatcher edits
the file).

Hard rules, restated: test names and assertions stay unchanged except the
two named additions; no test is weakened; no text assertions; no sleeps;
one behaviour one test lowest layer; every commit standalone and green
(rebase-merge hygiene). NO doctor (the dispatcher owns resource checks).
NO push, NO PR. Never `--no-verify`. Never run `cargo mutants`; never edit
scripts/mutation-accepted.txt.

Long-command discipline (binding): a subagent is killed after ~600s
without observable activity. EVERY cargo invocation routes through
scripts/memory-gate.sh (it execs the command; it exports the branch-keyed
CARGO_TARGET_DIR automatically — never set CARGO_TARGET_DIR yourself,
never cargo clean), and scripts/run-quality-gates.sh is used ONLY in its
argument form (scripts/run-quality-gates.sh cargo nextest run …). Anything
expected over ~5 minutes runs backgrounded with short interleaved polls
and useful work between polls; commit all landed work BEFORE any wait. If
the gate lock is contended and no useful work remains, commit all landed
work, report "gate deferred: lock held by <holder>", and end the stage.
The coverage trio never runs locally — CI's Code Coverage job is the
oracle. Before reporting, run the duplication stand-in and record its
verbatim output:
python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10; echo "exit=$?"
Pass iff exit 0 AND no output line containing `counted:`.

Finish with: scripts/run-quality-gates.sh cargo nextest run -p
taskboard-domain green; scripts/run-quality-gates.sh cargo test --doc -p
taskboard-domain green. Backlog duty: open/comment on `backlog:` GitHub
issues autonomously for any out-of-scope finding (AGENTS §7 standing
authorization — "no push" never means "no issues"); list the numbers.

Report: the commit sha; the §4 proof outputs verbatim; the literal-count
delta; the two accept-list shift numbers; any deviation from the plan and
why; issue numbers touched.
```

## 10. Stage 3 prompt

```text
You are the stage-3 REVIEW agent for the #2191 chunk 1 ("shared stamped
TaskClocks fixture builder — taskboard-domain", branch
refactor/task-fixture-builder-2026-12-22) of the taskboard repo.

THE CWD TRAP: your worktree is
/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-refactor-task-fixture-builder-2026-12-22.
The shell tool resets its working directory between commands: EVERY
command must start with
`cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-refactor-task-fixture-builder-2026-12-22 && `
and every file path is absolute under that worktree. Never touch the main
checkout /home/viktoria/src/taskboard, another worktree, or main.

0. Read first: your stage digest
   .artifacts/templates/stage-digests/reviewer.md; AGENTS.md (§5, §7, §8,
   §10); the stage-1 plan
   .artifacts/plans/2026-12-22-task-fixture-builder-plan.md (decisions
   D1-D4 and §3's allowed diff are the acceptance criteria);
   docs/agent_dispatch.org.
1. BEGIN by rebasing onto main: `git fetch origin --prune`, rebase the
   branch onto origin/main (AGENTS §8 rebase dance: drop already-merged
   duplicates; resolve only real conflicts), push --force-with-lease if
   history moved (never plain --force). A replayed commit does NOT run
   the pre-commit hook (docs/agent_dispatch.org §2): re-run at the
   rewritten tip — `cargo fmt --all -- --check` and
   `scripts/memory-gate.sh cargo clippy --workspace --all-targets -- -D
   warnings` — before any push.
2. Review the full branch diff versus the post-rebase base
   (git diff origin/main...HEAD). Functional focus — the invariants that
   could silently break:
   a. The diff touches ONLY the 25 files of plan §3, all under
      crates/taskboard-domain/; any other file is a finding (Cargo.toml,
      snapshots, goldens: automatic BLOCKER).
   b. Per-field sites are untouched: spot-check merge.rs:2353,
      reconcile.rs:619 (production) and reconcile.rs:2134/:2154,
      appdata.rs:4265 (test) — their literals must be byte-identical to
      origin/main's.
   c. Production behaviour: the four command.rs call sites (:1347, :1634,
      :1759, :4721) and merge.rs:298 pass the SAME instant they passed
      before; the deleted helpers had no other callers (grep
      all_task_clocks/clocks_from → zero hits).
   d. Test semantics: `git diff origin/main...HEAD --stat` shows only
      deletions and one-line replacements in test modules; the test
      inventory diff vs origin/main is exactly the two named additions
      (stamped_sets_every_field_to_the_instant,
      stamped_task_overrides_only_the_clocks) and zero removals/renames
      — re-derive it yourself:
      `scripts/memory-gate.sh cargo nextest list -p taskboard-domain --lib 2>&1 | grep -v '^memory-gate:' | sort`
      against the same command's output on a pristine
      origin/main worktree probe (or trust the commit body's BEFORE file
      only after re-running AFTER yourself).
   e. No test weakened: the three command.rs assertion sites (:5978,
      :17541, :20231) compare against TaskClocks::stamped(now()) — the
      identical oracle value all_task_clocks(now()) produced.
   f. The constructor and stamped_task match plan §2 D1/D2 verbatim
      (parameter `at`; #[must_use]; doc comments state the constraint:
      fresh-write stamp AND remote-adoption stamp).
   g. The duplication gate: re-run yourself
      `python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10; echo "exit=$?"`
      — pass iff exit 0 AND no `counted:` line. Re-derive the inventory
      with the plan §1 method (grep -rn 'TaskClocks {' crates/
      --include='*.rs' → 135 on main / 100 after; domain uniform shapes
      35 → 0).
   h. Accept-list content match: merge.rs:2508:23 and habit.rs:3468:61
      shifted (report the exact new numbers you verify); every other
      pinned row in a touched file sits above its file's edit region —
      verify three by hand (command.rs:4142:23, pipeline.rs:2523:47,
      reminders.rs:1644:22).
3. Code-quality mandate (binding, from the dispatch template): beyond
   functional review, evaluate (a) code quality: naming, comment
   discipline (comments state constraints, not narration), idiomatic use
   of the approved stack, no dead code or speculative generality, test
   quality per AGENTS §5; (b) the Single Responsibility Principle: the
   crate-role boundaries of AGENTS §2 are the SRP line — a boundary
   violation is an SRP violation (the constructor lives on the domain
   type; the row builder lives in the domain's gated test-support; no
   fixture logic leaks into production modules); (c) a single level of
   abstraction per function body. Findings are fixed on the branch like
   any other finding.
4. Re-run the gates yourself: scripts/run-quality-gates.sh cargo nextest
   run -p taskboard-domain and scripts/run-quality-gates.sh cargo test
   --doc -p taskboard-domain (backgrounded per the discipline below);
   any failure is a finding. NO coverage trio (CI's Code Coverage job is
   the oracle). Never `cargo mutants`; never edit
   scripts/mutation-accepted.txt; never `--no-verify`.
5. Long-command discipline (binding): EVERY cargo invocation routes
   through scripts/memory-gate.sh; scripts/run-quality-gates.sh ONLY in
   its argument form; anything over ~5 minutes runs backgrounded with
   short interleaved polls and useful work between polls; commit all
   landed work BEFORE any wait; if the gate lock is held and no useful
   work remains, report "gate deferred: lock held by <holder>" and stop
   there (the dispatcher runs the gate).
6. Fix every issue directly on the branch, folded into the chunk's ONE
   commit (amend/reword — no duplicate-subject fixups; the body keeps
   recording the before/after inventory and duplication numbers).
7. Ship — your scope ends at PR-open: push the branch, open the PR to
   main with gh. PR title:
   `refactor(domain): share the uniform TaskClocks stamp via TaskClocks::stamped + stamped_task (#2191)`.
   PR body: one-paragraph root cause from plan §1 (the 35 in-domain
   uniform shapes incl. 4 private helpers; SonarCloud's new-code
   duplication gate counting the pattern), the proof summary (inventory
   diff, dupscan BEFORE/AFTER, literal counts, zero goldens), and the
   related-issue line EXACTLY:
   `Related, not closed by this PR: #2191 — the per-crate adoption continues in #2199 and #2200 (chunk 1 delivers the builder + the domain crate).`
   PR BODY LAW: `Closes` appears NOWHERE in the body — GitHub links ANY
   close/closes/closed/fix/fixes/fixed/resolve(s/d) before a number;
   related issues are named only as "related, untouched by this PR".
   #2191 is closed later by the dispatcher's at-merge bookkeeping once
   #2199 and #2200 land. Do NOT watch CI, do NOT merge (main is
   protected; the user merges on GitHub), do NOT run the teardown (the
   dispatcher owns the watch, the merge-state check, and the worktree
   removal).
8. Backlog duty: open/comment on `backlog:` GitHub issues autonomously for
   any out-of-scope finding (AGENTS §7 standing authorization); list the
   numbers.

Report: verdict, findings (functional + mandate), what you fixed, the
final commit sha, PR URL, and the rebase/push state.
```

## 11. PR title, merge class, closes

- **PR title**: `refactor(domain): share the uniform TaskClocks stamp via
  TaskClocks::stamped + stamped_task (#2191)`
- **Merge class**: ON GREEN — test infrastructure plus one
  behaviour-neutral production constructor; no UI surface, no confirmation
  or progress or setting, zero goldens (§7).
- **Closes line**: none. Chunk 1 does not finish #2191 (the issue spans
  crates). The PR body says "Related, not closed by this PR: #2191 — the
  per-crate adoption continues in #2199 and #2200". **Follow-up chunks get
  their own issues** — filed by this planner as #2199 (state, storage-sqlite,
  app, sync-nextcloud, sync-files, sync-files-nextcloud: 36 uniform sites,
  all crates already carry the `test-support` dev-dependency; the app
  crate's `tests/cli/cli_attach.rs` sequences after #2187's in-flight lane
  lands) and #2200 (ui-slint: 28 sites + the one dev-dependency
  addition). The dispatcher closes #2191 at-merge once #2199 and #2200
  have landed.

## 12. Needs a ruling

**Nothing needs a ruling.** The option A/B question is settled by evidence,
not preference: the domain crate alone carries four private uniform-stamp
copies, two of them in production code with five production call sites
(§1, §2 D1) — a test-support-only builder (option B) could not retire
those, and AGENTS.md §2's churn posture ("API churn … are not decision
variables; if the change improves the code, make it") plus the house
constructor precedent (`BoardClocks::epoch`, entities.rs:563) pick option A
outright. The constructor name `stamped` is the issue's own proposal,
already validated by the #1770 workaround. The chunk split (one
single-plan chunk + follow-up issues #2199/#2200 instead of a full dispatch
plan) follows the #2189 → #2193 precedent and the dispatcher's delegation.
The remaining shape choices (delete-vs-delegate per helper, FRIS row
builder, `at` parameter for duplication-gate safety) are evidence-backed
code-shape calls with no user-visible consequence.
