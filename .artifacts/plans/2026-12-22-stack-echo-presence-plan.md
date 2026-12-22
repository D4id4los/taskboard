# Chunk plan — the stacks and labels lanes of R3 count a create echo as present (#2232)

Issue: https://github.com/D4id4los/taskboard/issues/2232. Branch:
`fix/stack-echo-presence-2026-12-22` (off `origin/main` `d919d3fb5`).
Pure-domain chunk: mirror the card lane's create-echo presence
augmentation (pipeline.rs:1176–1183) into the stacks lane and the labels
lane of R3, so a stack or label this cycle's push echo carried is not
tombstoned — and, for stacks, not cascade-destroyed — by its first
cycle's presence reconciliation when the post-push listing lags the
write (ADR 0007's fourth force).

## 1. Premise check

**HOLDS — confirmed by reading this tree and reproduced by a run** (the
run's quote is in §2). The trace, every step read on this tree:

- Processing order is normative: push outcomes first (R9 establishes
  baselines/binding), then board → stacks → labels → tasks adoption,
  then presence reconciliation (ADR 0004 §Processing order,
  `docs/adr/0004-sync-conflict-policy.org:106-112`; the module doc,
  `crates/taskboard-domain/src/pipeline.rs:9-14`). So a created stack's
  echo is **already bound** (`adopt_stack_after_push`,
  `crates/taskboard-domain/src/merge.rs:2532-2554` — `remote:
  Some(echo.id)`, `deleted: false`) when R3 runs, and the stacks lane
  reads the post-R9 map (`pipeline.rs:1271-1275`).
- The card lane counts echo presence:
  `present_refs` = the snapshot's refs **plus** every
  `PushResult::Applied { echo: Some(RemoteEcho::Task(_)) }` ref
  (`pipeline.rs:1171-1183`), pinned by
  `create_echo_survives_a_stale_same_cycle_listing`
  (`pipeline.rs:4043-4089`; the fix landed 2026-10-28 in the #130
  chunk).
- The stacks lane has no twin: `present_stack_refs` is built from
  `snapshot.stacks` alone (`pipeline.rs:1184-1185`), and the lane
  tombstones every bound, live stack absent from it (`!local.deleted`
  guard, `pipeline.rs:1276-1283`), pushing the dead ref into
  `newly_tombstoned_stack_refs` (`pipeline.rs:1280`).
- R6 then cascade-tombstones every live task whose remote ref points
  into the dead stack and cancels its queued ops
  (`pipeline.rs:1343-1373`). A card whose **own** create echo landed in
  the same cycle is present in `present_refs` (so it survives the task
  lane, `pipeline.rs:1199-1270`), but R6 does not consult
  `present_refs` — the cascade kills it anyway. That compound harm is
  the "and cascades" of the issue title.
- The labels lane is the same shape: `present_label_refs` from the
  snapshot alone (`pipeline.rs:1284-1285`), tombstone at
  `pipeline.rs:1291-1294`, and the tombstone carries the entity-death
  dominance block — live `Added` memberships are force-removed and
  queued assign/unassign ops are cancelled
  (`pipeline.rs:1295-1331`, ADR 0004's labels amendment,
  `docs/adr/0004-sync-conflict-policy.org:274-277`). A created label
  absent from a lagging listing dies in its first cycle **and strips
  its same-cycle assignments**.
- Boards are **refuted** as a hazard: `LocalOp` has no create variant
  for boards at all (`crates/taskboard-domain/src/outbox.rs:23-63` —
  boards only `UpdateBoard`/`DeleteBoard`; a board becomes bound by R1
  adoption on pull, never by a pushed create), and a bound board's
  absence is confirmed by a detail read before anything is synthesized
  (ADR 0007, `docs/adr/0007-sync-actor-push-first-cycle.org:124-137`).
  There is no board create-echo to count.

The law this chunk implements is already accepted policy: ADR 0004's
same-cycle corollary (amendment 2026-10-28, #130) — "the echo counts as
presence evidence, and the fresh card is neither tombstoned nor
resurrected in its first cycle"
(`docs/adr/0004-sync-conflict-policy.org:313-316`) — generalized to
every echoed entity kind. Note for the dispatcher: the issue brief
mentions a "2026-12-22 correction paragraph" of that corollary in ADR
0004; no such paragraph exists in the file on this tree (grep for
`2026-12-22` in both sync ADRs returns nothing). The 2026-12-22
artefact behind that date is the #2198 gloss plan (on its own branch;
the issue body links it) — #2198's stale-gloss lines are **untouched**
by this chunk (§3).

## 2. Measured reality (binding decisions, each read or run on this tree)

### 2a. Read facts (file:line read on this tree)

- Card augmentation to mirror: `pipeline.rs:1176-1183` — the loop
  dispatches on the **echo kind alone** (`RemoteEcho::Task`), not on
  the op kind.
- Stacks/labels present-sets: `pipeline.rs:1184-1185`, `1284-1285`.
- R9 stack echo arm handles `CreateStack | RenameStack | MoveStack`
  (`pipeline.rs:2426-2446`); R9 label echo arm handles
  `CreateLabel | UpdateLabel` (`pipeline.rs:2475-2493`).
- **Delete pushes never reach the echo arms**: R9c finalizes
  `DeleteTask`/`DeleteStack`/`DeleteLabel` immediately (tombstone +
  binding clear) and `continue`s before the echo match
  (`pipeline.rs:2340-2364`). Consequence: a `RemoteEcho::Stack` /
  `RemoteEcho::Label` arriving under `PushResult::Applied` can only
  ever represent a create, rename/move, or update of a resource the
  server accepted a write to in this cycle — never a confirmed delete.
- R9e (`PushResult::RemoteMissing`) tombstones independently
  (`pipeline.rs:2508-2559`) — untouched by this chunk.
- The tombstone helpers clear the binding
  (`tombstone_stack`, `merge.rs:2922-2942`;
  `tombstone_label`, `merge.rs:2946+`), so the keep-green absence pins
  (`stack_absent_from_snapshot_is_finalized` `pipeline.rs:6648`,
  `label_absent_from_snapshot_is_finalized` `pipeline.rs:6681`) are
  echo-free listings and their verdicts are unchanged by the
  augmentation.
- The repo-side mechanism that produces a lagging listing is measured
  in the actor: the three conditional reads fill from the in-memory
  cache slot on a `304` (`fill`, `crates/taskboard-sync-nextcloud/src/actor.rs:1595-1614`;
  `fetch_stacks_listing`, `actor.rs:1561-1591`; `pull_snapshot`,
  `actor.rs:1318`), and the tier-2 notes record that Deck's listings
  lag its own write cache (`actor.rs:551-552`, `actor.rs:1480-1496`).
- The wiremock tier models listings as **complete**: the a1 fixture
  mounts the pull listing WITH the created card
  (`a1_nudge_pushes_the_create_and_pulls_it_back`,
  `crates/taskboard-sync-nextcloud/tests/suite/actor_wiremock.rs:128-170`),
  and v22 pushes a populated board and pulls it back
  (`crates/taskboard-app/tests/cli/cli_attach.rs:958`). Neither can go
  red from this fix: the augmentation only *adds* refs to the present
  sets, and a listing that already contains the entity is unaffected.
- The stale cycle-order gloss sits in the R3 preamble comment
  (`pipeline.rs:1165-1170` — "The listing is read *before* the cycle's
  pushes"), which is #2198's finding; the actor and a1 pin
  push-before-pull. **This chunk does not touch those comment bytes**
  (#2198 is related, untouched by this PR); the new mirror loops carry
  their own comment stating the law correctly (the post-push listing
  can lag the write; the echo is fresher evidence).

### 2b. The measurement (stage-1 run, throwaway test, never committed)

A throwaway unit test in `pipeline.rs`'s tests module (removed
byte-identically after the run; restore proof in §12) fed the full
compound scenario through `apply_sync_report`: an unbound stack, a
`CreateStack` op, a `CreateTask` op for a card in that stack, a listing
containing neither, and both `Applied` echoes (`RemoteEcho::Stack` +
`RemoteEcho::Task`), through
`scripts/memory-gate.sh cargo nextest run -p taskboard-domain -E 'test(throwaway_stack_echo_hazard_measurement)'`
(2026-12-22 18:16 CET, gate held 137 s behind a sibling lane; the test
panicked with the measured values by design — a throwaway never lands):

```
MEASURED: stack_b.deleted=true stack_b.remote=None task.deleted=true task.remote=None enqueues=0
```

Every question of the dispatch brief answered, measured not read:

- **Is the stack tombstoned?** Yes — `deleted=true`, and the binding is
  cleared (`remote=None`) despite the cycle's applied
  `RemoteEcho::Stack` (R9 bound it at `merge.rs:2532-2554`; R3's stacks
  lane then tombstoned it at `pipeline.rs:1276-1283` because
  `present_stack_refs` knew only the snapshot).
- **Does the R6 cascade fire?** Yes — the card whose own
  `RemoteEcho::Task` landed in the same cycle is `deleted=true,
  remote=None`: R6 cascade-tombstoned a card that `present_refs` held
  present (`pipeline.rs:1176-1183`), because the cascade consults only
  `newly_tombstoned_stack_refs` (`pipeline.rs:1343-1373`) and never
  `present_refs`.
- **enqueues=0** — the destroyed task had no unsynced work, so no
  resurrect carve-out fired; the card is simply gone (synced card,
  cascade territory is tombstone-wins, ADR 0004
  `docs/adr/0004-sync-conflict-policy.org:303-305`).

The hazard is real, reproduced end-to-end in the pure pipeline.

### 2c. Decisions (each within stage-1 authority; recorded)

1. **Fix shape — echo-kind mirror, not op-scoped.** Both lanes mirror
   the card lane exactly: insert every `PushResult::Applied` echo ref
   of the lane's kind (`RemoteEcho::Stack` → `present_stack_refs`,
   `RemoteEcho::Label` → `present_label_refs`). Rationale: (a) the card
   lane precedent dispatches on echo kind alone (`pipeline.rs:1176-1183`);
   (b) no delete echo can ever arrive (R9c finalizes and `continue`s
   first, §2a), so op-scoping to `CreateStack`/`CreateLabel` would add
   a lookup for no behavioural difference; (c) rename/move/update
   echoes are push-time presence evidence strictly fresher than a
   listing that can lag the write — counting them is harmless when the
   listing already has the ref and protective when it lags.
2. **Scope — stacks AND labels; boards refuted.** The label fix is the
   same one-line mirror with a cheap RED (fixtures exist in
   `merge_testutil.rs`), so it rides this chunk per the dispatch brief;
   its blast radius is strictly worse than stacks' (dominance strips
   memberships, §1). Boards need nothing (§1). The PR subject therefore
   names both lanes (the measured subject differs from the brief's
   default title — §11).
3. **Test catalogue — one mirror test per lane, placed after the card
   twin.** `create_stack_echo_survives_a_stale_same_cycle_listing` and
   `create_label_echo_survives_a_stale_same_cycle_listing` (§4a). The
   echo-bound-card-in-a-created-stack fate is implied by the stacks pin
   (R6 iterates `newly_tombstoned_stack_refs`, which only gains entries
   in the tombstone branch `pipeline.rs:1280`; no tombstone ⇒ no
   cascade) and was demonstrated by §2b's run; a second named test
   would duplicate the stacks-lane behaviour at the same layer (one
   behaviour, one test, lowest layer — AGENTS §5).
4. **Smallest diff, pure domain.** Two loops + two tests + comments in
   `crates/taskboard-domain/src/pipeline.rs`; no other file, no
   manifest byte, no golden byte, no actor or UI change
   (`taskboard-domain` has zero IO — AGENTS §2).

## 3. The whole allowed diff

Exactly two files in `git diff origin/main...HEAD`:

1. `crates/taskboard-domain/src/pipeline.rs`:
   - `present_stack_refs` (today `pipeline.rs:1184-1185`) becomes
     `mut` and gains the mirror loop:

     ```rust
     let mut present_stack_refs: std::collections::BTreeSet<RemoteStackRef> =
         snapshot.stacks.iter().map(|s| s.id).collect();
     for outcome in pushes {
         if let PushResult::Applied {
             echo: Some(RemoteEcho::Stack(echo)),
         } = &outcome.result
         {
             present_stack_refs.insert(echo.id);
         }
     }
     ```

     with a short comment above the loop: the post-push listing can lag
     the write (ADR 0007's fourth force); an applied stack echo is
     push-time presence evidence; no delete echo exists (R9c
     finalizes first). **Do not edit lines 1165–1170** — the stale
     cycle-order gloss belongs to #2198, untouched by this PR.
   - `present_label_refs` (today `pipeline.rs:1284-1285`) becomes
     `mut` and gains the same mirror for `RemoteEcho::Label` /
     `present_label_refs.insert(echo.id)`, comment analogous.
   - Two tests immediately after `create_echo_survives_a_stale_same_cycle_listing`
     (today ends `pipeline.rs:4089`), under a section comment naming
     #2232. Fixtures all exist in `merge_testutil.rs`: an unbound stack
     = `local_stack()` with `remote: None`, `remote_seen: None`
     (`merge_testutil.rs:126-143`); an unbound label = `bound_label(n)`
     with `remote: None`, `remote_seen: None` (`merge_testutil.rs:236-255`);
     echoes `remote_stack(n, ts)` / `remote_label(n, ts)`
     (`merge_testutil.rs:50-59`, `257-268`); the snapshot without the
     created entity = `single_stack_snapshot(vec![], BASE + 60)`
     (labels always empty, `merge_testutil.rs:194-215`). Asserts (both
     tests, mirroring the card twin's shape): the entity is live
     (`!deleted`) and the echo binding survived R3
     (`remote == Some(<echo ref>)`). No text assertions, no clocks
     beyond the module's `ts()` fixtures, no `SystemEvent` asserts.
   - Nothing else in the file: no signature changes, no behaviour
     edits outside the two present-sets, no test weakened or removed.
2. `.artifacts/plans/2026-12-22-stack-echo-presence-plan.md` (this
   plan — the chunk's single plan commit, first created as an
   outline-only stub and amended in place with this filled content
   after stage 1's measuring; never a second plan commit unless a
   later correction is needed).

No `Cargo.toml`/`Cargo.lock` byte, no golden/sidecar byte, no actor or
UI byte.

## 4. Proof protocol

### (a) The RED tests (written first, on the unfixed tree)

Both tests exist with their final names and asserts while
`pipeline.rs` is still at HEAD; each must FAIL against HEAD, failing on
its `!deleted` assert (today the echo-bound entity is tombstoned).
Targeted run, ONE line:

```sh
scripts/memory-gate.sh cargo nextest run -p taskboard-domain -E 'test(create_stack_echo_survives_a_stale_same_cycle_listing) | test(create_label_echo_survives_a_stale_same_cycle_listing)'
```

Quote both failure blocks in the commit body.

### (b) The bite-proof (single revert per test)

After GREEN, demonstrate each test bites on its own line: comment out /
revert ONLY the stacks mirror loop → the stacks test RED (label test
still GREEN); restore; the same for the label loop (label test RED,
stacks test still GREEN). Restore byte-identically (`git checkout --
crates/taskboard-domain/src/pipeline.rs` between demonstrations is NOT
usable mid-edit — the loops live in the same file as the tests by then;
revert by re-applying the loop's deletion and re-adding it, or run the
two demonstrations in sequence with `git stash`-free manual edits).
Quote both RED runs. Criterion: each single revert re-reddens exactly
its own test.

### (c) GREEN + keep-green set

Apply the two loops; the targeted run goes GREEN (quoted). Then the
keep-green set on the clean tree — the pins that guard against
over-augmentation and the neighbours whose verdicts must not move:

- `create_echo_survives_a_stale_same_cycle_listing` (`pipeline.rs:4044`)
  — the card twin must stay byte-identical and green.
- The absence pins (genuinely-absent entities still tombstone):
  `stack_absent_from_snapshot_is_finalized` (`pipeline.rs:6648`),
  `label_absent_from_snapshot_is_finalized` (`pipeline.rs:6681`),
  `remote_absence_tombstones_and_cancels_pending_ops`
  (`pipeline.rs:3927`) — all three pass no push outcomes (`&[]`), so
  the augmentation cannot reach them.
- The label dominance pin (force-removal mechanics unchanged):
  `a_vanishing_label_force_removes_its_memberships_and_kills_queued_assignments`
  (`pipeline.rs:6708`).
- The cascade family (R6 mechanics unchanged for genuinely dead
  stacks): `stack_delete_cascade_cancels_cascaded_tasks_ops`
  (`pipeline.rs:6895`), `stack_cascade_spares_moved_out_and_offline_tasks`
  (`pipeline.rs:5071`), `cascade_card_present_under_dead_stack_never_resurrects`
  (`pipeline.rs:4187`), `cascade_both_card_and_stack_absent_never_resurrects`
  (`pipeline.rs:4215`), `newer_stack_delete_beats_older_local_rename_and_cascades`
  (`pipeline.rs:4408`), `a_live_stack_merge_does_not_re_cascade_its_tasks`
  (`pipeline.rs:8049`).
- Dead-board and board-cascade pins:
  `dead_board_pull_drains_queued_stack_and_label_ops`
  (`pipeline.rs:5327`), `board_cascade_finalizes_present_entities_and_spares_the_dead`
  (`pipeline.rs:5240`).
- Wiremock end-to-end: `a1_nudge_pushes_the_create_and_pulls_it_back`
  (`crates/taskboard-sync-nextcloud/tests/suite/actor_wiremock.rs:128`),
  `v22_publish_uploads_a_populated_local_board`
  (`crates/taskboard-app/tests/cli/cli_attach.rs:958`) — exercised by
  the whole-crate runs below; no wiremock test is added (the domain
  unit tests express the fact; AGENTS §5 lowest layer).

All of the above are covered by the whole-crate run; no separate
invocations are needed beyond the targeted RED/GREEN evidence.

## 5. Local gate

Stage 2's gate (the dispatcher runs the full AGENTS §10 suite between
stage 2 and stage 3; CI's Code Coverage job is the coverage oracle):

- Pre-commit hooks (fmt + workspace clippy through
  `scripts/memory-gate.sh`) — automatic; never `--no-verify`.
- BOTH targeted spellings, named for the dispatcher:
  - filters: `scripts/memory-gate.sh cargo nextest run -p taskboard-domain -E 'test(create_stack_echo_survives_a_stale_same_cycle_listing) | test(create_label_echo_survives_a_stale_same_cycle_listing)'`
  - whole crate: `scripts/memory-gate.sh cargo nextest run -p taskboard-domain`
- The stage gate: `scripts/run-quality-gates.sh cargo nextest run --workspace`
  (~4–6 min warm; background + poll; flock deferral per the discipline
  if held).
- Every cargo invocation routes through `scripts/memory-gate.sh`;
  `grep MemAvailable /proc/meminfo` ≥ 16000000 kB before the commit.
- SonarCloud duplication stand-in before reporting and before the PR:
  `python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10; echo "exit=$?"`
  — pass iff exit 0 AND no `counted:` line. Expected: each mirror loop
  is 7 lines (under the 12-line minimum; its unchanged twin, the card
  loop, is 8 lines); the two tests share only their `apply_sync_report`
  call tails with unchanged tests — under the minimum. If the gate
  flags a window anyway, factor a shared test-local fixture in the SAME
  commit; never restructure the card twin.
- Flock deferral: gates lock held and no useful work left — commit
  landed work, report "gate deferred: lock held by <holder>", end the
  stage.
- Never the coverage trio, never `cargo mutants`, never
  `scripts/mutation-accepted.txt` edits, never `scripts/worktree-doctor.sh`.

## 6. Accept-list inventory

- **No new accept-list need; an existing shift is expected.**
  `scripts/mutation-accepted.txt` carries class-b counter entries in
  the R3 region — `pipeline.rs:1235:39`, `1258:39`, `1329:35`
  (settled/cancelled-op counters feeding only `tracing::debug!`
  fields, issue #1603, "shifted 2026-12-19 … numbers only"). The two
  insertions (8 lines each, §3) shift those entry line numbers
  (~+8/+16). **Stage 2 and stage 3 never edit the file** — the
  dispatcher renumbers after the merge, matching content (its entries
  already say "numbers only; content matched").
- Zero `cargo mutants` runs in any stage (operator ruling 2026-12-16);
  `cargo mutants --list` not needed (no new accept-list coordinates).
- Hand-off note for a future dedicated mutation chunk: a mutant that
  drops either mirror loop or its `insert` should now be killed by the
  respective new pin — the pre-#2232 suite let it survive (that
  survival was the issue).

## 7. Golden ledger

**Zero bytes.** The chunk touches `taskboard-domain` only; no golden
PNG, no `.geometry.toml` sidecar, no golden-ledger byte, no named
element, no UI byte. Proof at stage-2 report and stage-3 handoff:

```sh
git diff origin/main...HEAD --stat
```

prints exactly two rows: `pipeline.rs` and this plan file. The
golden-related runs of the keep-green set need no separate invocation.

## 8. UX-gate statement

This chunk is a **sync-internal correctness fix**: it adds no verb,
badge, view, or setting a human can perceive or act on — the
user-visible-capability law exempts pure engine internals (AGENTS §7),
so **no UX journey plan is created or cited** and
`scripts/ux-coverage.sh` has no plan to gate (not run; no journey-step
rows are claimed). The observed effect is the absence of a wrong
tombstone: entities that exist server-side stop disappearing.

## 9. Stage 2 prompt (complete, paste-ready)

```text
You are the stage-2 IMPLEMENTATION agent for issue #2232 (the stacks
and labels lanes of R3 count a create echo as present), chunk plan
.artifacts/plans/2026-12-22-stack-echo-presence-plan.md (read it first;
it is binding).

LANE: worktree
/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-stack-echo-presence-2026-12-22,
branch fix/stack-echo-presence-2026-12-22. THE CWD TRAP: your shell
resets its cwd on EVERY command — every command starts with
`cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-stack-echo-presence-2026-12-22 && `.
Never cd to /home/viktoria/src/taskboard and never into another
worktree. Check `git rev-parse --abbrev-ref HEAD` and
`git status --short` before you touch anything. Three-dot diffs only:
`git diff origin/main...HEAD`.

DISCIPLINE (binding, verbatim — full law docs/agent_dispatch.org §2):
1. The coverage trio never runs inside a subagent: your gate is the
   pre-commit hooks (fmt + clippy through scripts/memory-gate.sh,
   automatic) plus `scripts/run-quality-gates.sh cargo nextest run
   --workspace` (~4-6 min warm; background + poll with useful work
   between polls if needed). The dispatcher runs the full AGENTS §10
   suite between stage 2 and stage 3; CI's Code Coverage check is the
   coverage oracle.
2. Any command you expect to exceed ~5 minutes runs backgrounded with
   short interleaved polls and useful work between polls — and you
   commit all landed work BEFORE any wait. No foreground sleep >= 25 s.
3. Flock deferral (#879): when the gates lock is contended and no other
   useful work remains, never block — commit all landed work, report
   "gate deferred: lock held by <holder>", and end the stage.
4. Resource law: EVERY cargo invocation — even a targeted cargo nextest
   run -p — routes through `scripts/memory-gate.sh <command>`, never
   bare cargo (the gate's `--preflight` mode only for
   `cargo fmt --all -- --check` and `cargo deny check`). Before your
   commit: `grep MemAvailable /proc/meminfo` must be >= 16000000.
5. Mutations only in dedicated mutation work: you never run
   `cargo mutants`, never edit `scripts/mutation-accepted.txt` (the
   dispatcher renumbers; your two insertions shift entries at
   pipeline.rs:1235/1258/1329 — plan §6). Never the coverage trio.
   Never `--no-verify`. Never signal a process you did not start. Do
   NOT run scripts/worktree-doctor.sh.
6. Every stage, every agent: out-of-scope findings become `backlog:`
   issues (search first with `gh issue list --repo D4id4los/taskboard
   --search "<keywords>" --state all --limit 20`); report the numbers.

DELIVERABLE (plan §3 — the whole allowed diff): exactly two files.
crates/taskboard-domain/src/pipeline.rs: (a) `present_stack_refs`
becomes mut + the RemoteEcho::Stack mirror loop (plan §3's code block;
comment above it per plan §3 — the post-push listing can lag the write;
an applied echo is push-time presence evidence; no delete echo exists,
R9c finalizes first); (b) `present_label_refs` becomes mut + the
RemoteEcho::Label mirror; (c) the two tests
create_stack_echo_survives_a_stale_same_cycle_listing and
create_label_echo_survives_a_stale_same_cycle_listing immediately after
create_echo_survives_a_stale_same_cycle_listing (today ends at
pipeline.rs:4089), fixtures from merge_testutil.rs per plan §3, asserts
= live + echo binding survived. DO NOT edit pipeline.rs lines 1165-1170
(the stale cycle-order gloss — #2198's, untouched by this PR). The card
twin test and every existing test keep their bytes. No manifest byte,
no other file. The plan file is already committed (stub dc80ed166,
amended with the filled plan) — do not re-edit it except for a recorded
plan correction (its own docs(plan) commit).

PROOF PROTOCOL (plan §4 — quote every run in your report):
1. RED FIRST: write both tests (final names, final asserts) while
   pipeline.rs is still at HEAD; run (ONE line — paste whole):
   scripts/memory-gate.sh cargo nextest run -p taskboard-domain -E 'test(create_stack_echo_survives_a_stale_same_cycle_listing) | test(create_label_echo_survives_a_stale_same_cycle_listing)'
   Both must FAIL on their !deleted assert. A failing new test may be a
   production bug — here the plan §1/§2 trace + measured run say it is;
   if either test fails DIFFERENTLY (not on !deleted), STOP and report.
2. Apply the two mirror loops; the same command goes GREEN (quoted).
3. Bite-proof (plan §4b): revert ONLY the stacks loop → stacks test RED
   / label test GREEN; restore; revert ONLY the label loop → label test
   RED / stacks test GREEN; restore byte-identically. Quote both runs.
4. Keep-green set on the clean tree (plan §4c) via the whole-crate run
   (item 6) — the named pins must all pass; do not weaken any.
5. Whole crate: scripts/memory-gate.sh cargo nextest run -p
   taskboard-domain (ONE line; quoted verdict).
6. Full stage gate: scripts/run-quality-gates.sh cargo nextest run
   --workspace (background + poll; flock deferral per item 3).
7. Duplication stand-in before reporting (ONE line):
   python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10; echo "exit=$?"
   — pass iff exit 0 AND no `counted:` line. If flagged, factor a
   shared test-local fixture in the SAME commit; never restructure the
   card twin (plan §5).

COMMIT: exactly one, `fix(domain): the stacks and labels lanes of R3
count a create echo as present (#2232)`, body in prose recording the
quoted runs (RED both; GREEN both; two bite REDs; keep-green verdict;
dupscan verdict). Hooks green (they run clippy through the memory gate;
a cold wait is normal; if the hook ends with "gave up after 3600s",
re-run the same `git commit`, never --no-verify).
`git status --short` empty afterwards. NO push, NO PR — stage 3 ships.

REPORT to the dispatcher: commit sha + subject; the quoted runs; the
dupscan verdict; gate outcome (or the deferral line); deviations;
backlog issue numbers.
```

## 10. Stage 3 prompt (complete, paste-ready)

```text
You are the stage-3 REVIEW agent for issue #2232 (the stacks and labels
lanes of R3 count a create echo as present), chunk plan
.artifacts/plans/2026-12-22-stack-echo-presence-plan.md (read it first;
it is binding).

LANE: worktree
/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-stack-echo-presence-2026-12-22,
branch fix/stack-echo-presence-2026-12-22. THE CWD TRAP: your shell
resets its cwd on EVERY command — every command starts with
`cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-stack-echo-presence-2026-12-22 && `.
Never cd to /home/viktoria/src/taskboard and never into another
worktree.

DISCIPLINE (binding, verbatim — full law docs/agent_dispatch.org §2):
1. The coverage trio never runs inside a subagent: your gate is the
   pre-commit hooks plus `scripts/run-quality-gates.sh cargo nextest
   run --workspace`; the dispatcher owns the full AGENTS §10 suite, the
   CI watch, the merge, teardown, and at-merge issue closures. Your
   scope ENDS at PR-open.
2. Any command you expect to exceed ~5 minutes runs backgrounded with
   short interleaved polls; commit all landed work BEFORE any wait. No
   foreground sleep >= 25 s.
3. Flock deferral (#879): gates lock contended and no useful work left
   — commit, report "gate deferred: lock held by <holder>", end the
   stage.
4. EVERY cargo invocation routes through `scripts/memory-gate.sh`;
   `grep MemAvailable /proc/meminfo` >= 16000000 before any commit.
5. You never run `cargo mutants`, never edit
   `scripts/mutation-accepted.txt`, never the coverage trio, never
   `--no-verify`, never signal a process you did not start, never
   scripts/worktree-doctor.sh.
6. Out-of-scope findings become `backlog:` issues (search first); report
   the numbers.

BEGIN by rebasing onto main: `git fetch origin --prune`, then rebase the
branch onto origin/main (AGENTS §8's rebase dance; drop already-merged
duplicates; resolve only real conflicts), push --force-with-lease ONLY
if the rebase rewrote history.

REVIEW the whole branch diff versus the post-rebase base against the
plan:
- Allowed diff (plan §3): exactly two files —
  crates/taskboard-domain/src/pipeline.rs and the plan file. Verify
  `git diff origin/main...HEAD --stat` (three-dot) prints exactly those
  two rows; no manifest byte, no golden byte, no UI byte, no actor
  byte.
- INVARIANTS that could silently break (chunk traps):
  a. BOTH mirror loops present and echo-kind-dispatched only
     (RemoteEcho::Stack -> present_stack_refs, RemoteEcho::Label ->
     present_label_refs), shape identical to the card loop at
     pipeline.rs:1176-1183 — no op-kind scoping, no extra lookup, no
     behaviour change outside the two present-sets.
  b. The stale gloss bytes at pipeline.rs:1165-1170 UNCHANGED (#2198 is
     related, untouched by this PR — `git diff origin/main...HEAD --
     crates/taskboard-domain/src/pipeline.rs` must show no hunk there).
  c. The card twin create_echo_survives_a_stale_same_cycle_listing and
     the keep-green set of plan §4c keep their bytes and pass; the
     absence pins (stack/label_absent_from_snapshot_is_finalized)
     still tombstone genuinely-absent entities — the augmentation must
     not have widened anything but the two present-sets.
  d. The commit body records the RED/GREEN/bite evidence (plan §4);
     subject is `fix(domain): the stacks and labels lanes of R3 count a
     create echo as present (#2232)`; no duplicate-subject fixups (a
     plan correction is its own docs(plan) commit).
  e. `scripts/mutation-accepted.txt` untouched (the dispatcher
     renumbers the shifted 1235/1258/1329 entries after the merge).
- Re-run the fast gate: `scripts/run-quality-gates.sh cargo nextest run
  --workspace` (background + poll; flock deferral per item 3).
- Re-run both targeted spellings (plan §5) and quote the verdicts.
- Re-run the duplication stand-in (ONE line):
  python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10; echo "exit=$?"
  — pass iff exit 0 AND no `counted:` line.
- Re-run the golden-ledger proof (plan §7) and paste its output.

Implement fixes for every finding on the branch (amend/reword into the
chunk's commit — never duplicate-subject fixups).

THEN ship — your scope ENDS at PR-open: push the branch and open the PR
to main with `gh`. PR title: `fix(domain): the stacks and labels lanes
of R3 count a create echo as present (#2232)`. Merge class: ON GREEN.
Body must carry: `Closes #2232` (no other close-verbs — name #2198,
#130, #695 as "related, untouched by this PR"), the RED/GREEN evidence
summary, the zero-byte golden ledger proof, and the one-line UX-gate
statement (plan §8). Do NOT watch CI (`gh pr checks --watch` is the
dispatcher's); report the PR URL. Do NOT remove the worktree (the
dispatcher owns teardown).

REPORT to the dispatcher: PR URL; rebase outcome; the re-run gate
evidence (workspace suite, targeted runs, dupscan, golden ledger);
findings and fixes; deviations; backlog issue numbers.
```

## 11. PR title, merge class, closes line

- **PR title**: `fix(domain): the stacks and labels lanes of R3 count a
  create echo as present (#2232)` — the measured subject names both
  lanes (decision §2c-2), replacing the brief's default stacks-only
  spelling.
- **Merge class: ON GREEN.** Reason: pure-domain correctness fix — zero
  golden PNG or sidecar bytes (no operator render review), no
  keyboard-interaction change, no user-visible surface (§8), no HELD
  trigger applies.
- **Closes line**: `Closes #2232` (the chunk's own issue; no other
  close-verbs in the body — #2198, #130, #695 named as "related,
  untouched by this PR").

## 12. Needs a ruling; completion bookkeeping

**No ruling needed.** The behaviour is accepted policy: ADR 0004's
same-cycle corollary (`docs/adr/0004-sync-conflict-policy.org:313-316`)
plus the card lane's landed precedent (`pipeline.rs:1176-1183`, pinned
since #130). The two in-plan decisions are within stage-1 authority and
recorded (§2c). Alternatives considered and rejected, for the record:
(1) op-scoping the augmentation to `CreateStack`/`CreateLabel` —
rejected by §2c-1's evidence; (2) re-reading the stacks/labels listings
after the push instead of trusting the echo — rejected: it breaks the
single-pull cycle law (ADR 0007,
`docs/adr/0007-sync-actor-push-first-cycle.org:35-46`), costs an extra
conditional round trip per create cycle, and the corollary already
establishes echo-as-evidence; if the operator ever wants that measured
instead, it is a new design round, not this chunk.

**Completion bookkeeping:**

- #2232 closes at merge; the dispatcher owns the at-merge closure.
- #2198 (the stale R3 cycle-order gloss at `pipeline.rs:1165-1170`)
  stays open and untouched — its bytes are excluded from this diff by
  plan §3 and reviewed by stage-3 trap (b).
- #130 (the card carve-out) and #695 (ETag retention) are related
  context only, untouched.
- Stage 1 posts the §2b measurement (hazard reproduced; cascade fate of
  the same-cycle echo-bound card) as a comment on #2232 — the standing
  authorization's "comment when you learn new information".
- Residue recorded, not dispatched: whether Deck's *stacks/labels*
  listings really lag a create on a real server is unmeasured (the
  wiremock tier models complete listings, §2a; the card twin has
  carried the same residue since #130). The fix does not depend on the
  measurement — an applied echo is proof of presence regardless. The
  residue lives on #2232's thread with this plan's permalink.
- Stage-1 throwaway proof of restore: after the measurement run
  (`git restore crates/taskboard-domain/src/pipeline.rs`), `git status
  --short` showed only the plan file modified and `git diff HEAD --stat`
  exactly one row (the plan); the throwaway test exists only in §2b's
  quoted output. The amend of the stub commit carries the plan and
  nothing else.
