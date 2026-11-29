# Mutation survivors — sync-side domain modules: kill plan

Chunk: `test/mutation-survivors-domain-sync` (one PR). TEST-ONLY: tests at
the lowest layer that can kill each surviving mutant of the four files;
no production-code changes. Sources: issues #1603/#1605/#1606/#1607,
`.artifacts/reports/2026-11-28-first-complete-mutation-sweep-report.md`,
`/var/tmp/mutsweep/uniq.txt` filtered per file. Verified counts against
`scripts/mutation-accepted.txt`: pipeline 48 (3 already accepted, class b
log-only keep-intent guards), reconcile 25, appdata 24, merge 20.

## Verification protocol

Per file: `scripts/run-quality-gates.sh cargo mutants --in-place
--timeout-multiplier 2.0 --test-tool nextest --test-workspace=false -p
taskboard-domain --file crates/taskboard-domain/src/<file>.rs` (the CI
shard flags from `.github/workflows/mutation-testing.yml`), background +
poll; compare `mutants.out/missed.txt` before/after; `rm -rf mutants.out`
before any commit; `git status` clean check after `--in-place` runs.

## Clusters and fix shapes

### pipeline.rs (#1603, 48 → 3 accepted + 45 to address)

- **op_*_id helpers (8)** — grep-verified: all four helpers are consumed
  ONLY as `tracing::debug!` field values (lines 2345/2366/2395/2414).
  Log-only (class b), unkillable by any conforming test → propose
  accepted-baseline lines (16 mutants), do not test.
- **log-only counter `+=` mutants (1100 ref_deletes, 1114 settled_ops,
  1225/1248/1319 cancelled_ops, 2448 cancelled_ops)** — each counter
  feeds only a `tracing::debug!` line → class b, propose accepted.
- **keep_task_intent debug guard `!=` (200:10)** — guards only a
  `tracing::debug!` span, same shape as the three already-accepted
  keep_{stack,board,label}_intent guards → propose accepted.
- **log_report_applied (1793)** — whole body is one `tracing::debug!` →
  class b, propose accepted.
- **597:17 `&&`→`||` (stack dup-create signature filter)** — equivalent:
  the loop body `continue`s on every non-CreateStack entry the mutant
  would add, and a CreateStack op_id can never map to
  `op_results == false` (every `false` insert targets task/assign ops;
  CreateStack arms only insert true or stay absent) → propose accepted
  with proof sketch.
- **Real gaps (≈36), kill with tests:**
  - pending-intent target guards (286 s==stack, 335/336 b==board, 388
    l==label): two-entity fixtures where only one target has the
    post-read op; assert only the target's fields survive the pull
    (structured state facts, existing `a_post_read_*` harness shape).
  - ref-index scoping retain (563): two boards on one connector; a
    foreign-owned ref must not merge the foreign row; assert the
    foreign row unchanged / fresh adoption.
  - crash-window stack dup clauses (620, 639-641): orphan/survivor
    fixtures per clause — title-normalization mismatch, board mismatch,
    stack mismatch, contested-card board/stack variants; assert
    EnqueueOp(DeleteRemoteStack) presence/absence.
  - card create-signature echo detection (757, 758): echoed vs
    non-echoed create in the same cycle; assert R-dup verdicts differ.
  - series-twin pass (1111): unrelated pending op survives the settle
    loop; assert it stays queued.
  - label-absence dominance filter (1296): a tombstoned task holding an
    Added membership is not force-removed.
  - SectionFolds with() (1584 habit_events, 1601 habit_time_entries,
    1641 break_dismissals): document fixtures carrying each section;
    assert folded state/actions. Files-arm entry
    (`apply_files_board_snapshot`) folds all sections in one call —
    tests there kill these plus 2013 (board_cards scope filter: a task
    on a foreign board's stack is not in the time-entry resolution map).
  - files snapshot (1865 whole-body, 1911 board binding find `==`):
    Deck-tagged identity in the files lane returns (current, []) —
    assert unchanged state; wrong-binding snapshot adopts rather than
    merges — assert adoption.
  - push outcomes (2443 sibling self-exclusion `!=`, 2445 settled-skip
    `!`): RemoteMissing on a task with (a) a sibling op targeting the
    same task → sibling cancelled, (b) a sibling already completed by an
    earlier outcome in the same slice → stays completed.
  - dead_letters_localdata arms (2551 RenameStack/MoveStack, 2554
    UpdateLabel): LocalData rejection on ref-less stack/label of a bound
    board → FailOp; via the `apply_push_report`/pipeline path used by
    the existing localdata tests.

### reconcile.rs (#1605, 25)

- any_bound `||` (110): label-only bound fixture (no bound stacks)
  still plans merges.
- live filters (96 label board/deleted `&&`, 103 task live/stack `&&`):
  foreign-board live label; deleted local task must not enter the
  candidate pool.
- candidate filters (204 deleted `!`, 204 matched `!`, 206 title `==`):
  plan-level successful task pairing test (kills 206 + 272
  task_bound_ids); deleted local task never pairs; a matched local is
  not re-absorbed by a second same-title bound task.
- cancel arms (240 CreateLabel, 241 CreateTask): merged label/task
  survivor + matching pending create-op → FailOp + cancelled_ops count.
- merge_stack_pair (291 order guard, 296 archived guard, 301 deleted
  `||`): tie→bound and local-newer fixtures; bound-deleted → merged
  deleted.
- merge_label_pair (363 deleted `||`): same shape.
- merge_task_pair (393 position `<`,`==`,`>=`; 404 duedate, 409
  scheduled, 414 done, 445 effort, 450 importance, 455 urgency, 460
  recur, 465 archived; 470 deleted): per-field local-newer test
  asserting every field resolves to the local value, plus a tie test
  asserting bound wins ties (kills the `>=`/`==` position variants).

### appdata.rs (#1606, 24)

- author accessors (1058 HabitRecord::by, 1533 BreakRuleEntry::by, 2630
  HabitTimeRecord::clock): codec round-trip preserves the accessor
  values.
- modeled_key (298): distinct records produce distinct/expected keys.
- LWW union guards (1880 rules, 1972 habits, 1999 habit_log, 2042
  habit_events, 2101 habit_time_entries (×6), 2127 break_rules):
  clock-permutation unit/prop tests — local newer wins, remote newer
  wins, tie semantics per guard (`>=` vs `>` differ on ties).
- rows_equal_ignoring_deleted (2065 body, 2081 conjunctions ×3):
  differing rows unequal; each ignored dimension verified.
- lane projections (2517/2519 files_time_entries_for, 2771
  habit_time_entries_for window, 2861 derive_time_entry_tombstones):
  filter-scope fixtures (foreign board/window rows excluded).

### merge.rs (#1607, 20)

- diff_baseline (186, 188): equal/differing field fixtures.
- max_ts (196): ordering property.
- merge_membership (216 tie law): add-wins-on-tie + strictly-newer
  removal wins.
- apply_label_events (439 counter): folded membership state structurally.
- copy_local_field (768 body, 774 importance, 779 urgency): guarded
  merge copies local effort/importance/urgency under guard.
- fold_habits (1466 clock `>`), has_unsynced_work (1735 rule clause):
  fixtures asserting the flag flips only on the right shapes.
- apply_remote_soft_delete delete `!` (2267): soft-delete guard
  direction fixture.
- merge_board (2557 ×3 deleted-clock), tombstone_stack (2706 ×3),
  tombstone_label (2731 ×3): clock permutations (remote older / equal /
  newer) asserting tombstone outcomes.

## Deliverables

One commit per file (`test(<module>): ... (#issue)`), plan commit first,
each standalone. Kill verification per file via cargo-mutants; counts in
the PR. Class-b/equivalent proposals collected in the PR body (not added
to `scripts/mutation-accepted.txt` unless the proof is airtight and the
format matches — operator decides).
