# Chunk-1 plan — account-removal cascade, app half (#700 dispatch chunk 1)

- **Date**: 2026-12-13
- **Kind**: stage-1 chunk plan (dispatch stage 1 of
  `.artifacts/plans/2026-12-07-account-removal-cascade-dispatch-plan.md`
  §C.3, Prompt 1.1).
- **Branch**: `feat/sync-account-cascade-remove`
  (worktree
  `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-feat-sync-account-cascade-remove`,
  branched off `origin/main` b581f33a).
- **Scope**: `remove_connection`
  (`crates/taskboard-app/src/ui_requests.rs:1528-1572`) replaces its
  `BindRefused` guard (`ui_requests.rs:1549-1551`) with Phase 0 derive
  + Phase 1 unbind-all + abort law; Phase 2
  (`ui_requests.rs:1552-1569`) stays byte-for-byte. All rulings are
  recorded (dispatch plan rulings block, 2026-12-12): Q2
  unbinds-first, Q3 boards-stay, Q4 one adaptive verb, Q5 race-abort
  carrier = reuse `Gone`. No UI/adapter/slint edits, no request-shape
  change, no new `SettingsError` variant, no engine changes
  (`UnbindBoard` reused verbatim), no touch to the attach/publish/
  move `BindRefused` mints (`ui_requests.rs:1643,1847,2153,2191,2306`).
- **Status**: READY for stage 2.

## 1. Design (exact, current facts read at b581f33a)

### 1.1 Phase 0 — the derived affected set (new seam, replaces the guard)

Delete `any_live_board_bound_through`
(`crates/taskboard-app/src/ui_requests.rs:1588-1602`): its only caller
is the guard this chunk removes. In its place, the derive seam — the
predicate VERBATIM (`!deleted && !archived && binding.connector in
names`), returned as a set instead of a bool:

```rust
/// The live (not deleted, not archived) boards bound through one of
/// the named connectors — the cascade's Phase-0 derivation (the
/// account-removal guard's former predicate, verbatim).
pub fn live_boards_bound_through(state: &taskboard_domain::AppState,
                                 names: &[String]) -> Vec<taskboard_domain::BoardId> {
    state.boards.values()
        .filter(|b| {
            !b.deleted && !b.archived
                && b.remote.as_ref()
                    .is_some_and(|binding| names.iter().any(|n| n == binding.connector.as_str()))
        })
        .map(|b| b.id)
        .collect()
}
```

- Takes `&AppState` (pure, no workspace) so it is unit-testable
  without a booted workspace; the caller loads it:
  `let state = workspace.engine.shared_state().load();` —
  `shared_state()` is the `ArcSwap<AppState>` (engine handle,
  `ui_requests.rs:1590-1591` and the detach path's re-read at
  `ui_requests.rs:1785`). The guard must be dropped before any
  `.await`.
- `pub` visibility: the dispatch plan's abort/derive tests
  (Part B §8) drive these seams directly from
  `crates/taskboard-app/tests/services/ui_settings.rs`; the precedent
  is `pub fn spawn_ui_request_forwarder`
  (`ui_requests.rs:241`) — test-facing pub on an internal orchestrator
  crate.
- Ordering of the returned `Vec` follows `AppState.boards`'
  `BTreeMap` order (state.rs:28) — deterministic by key. The unbind
  order is not load-bearing (each unbind is independent), but the
  determinism keeps the abort test's prefix reasoning exact.

### 1.2 Phase 1 — the unbind-all seam with the abort law

```rust
/// The cascade's Phase 1: unbind every derived board through the
/// engine. Typed abort on the FIRST refusal — this seam performs no
/// config, actor, or secret mutation, so a refusal leaves the
/// account fully intact (the abort law; carrier `Gone` per ruling
/// Q5: a mid-flight tombstone is `CommandError::BoardDeleted`, which
/// `map_execute_error` already maps to `SettingsError::Gone`).
pub async fn cascade_unbind_all(workspace: &ConnectionWorkspace,
                                boards: &[taskboard_domain::BoardId])
                               -> Result<(), SettingsError> {
    for board in boards {
        workspace.engine
            .execute(StateCommand::UnbindBoard { board: *board })
            .await
            .map_err(|e| map_execute_error(&e))?;
    }
    Ok(())
}
```

- The engine mechanism is the detach choreography's exact execute
  (`crates/taskboard-app/src/ui_requests.rs:1778-1782`); no settle —
  the `UnbindBoard` receipt already implies durability
  (`ui_requests.rs:1767-1769`).
- Refusal classes the engine can surface here
  (`crates/taskboard-domain/src/command.rs:2515-2542` +
  `live_board_of`, `command.rs:648-655`): absent id → `UnknownBoard`,
  tombstoned → `BoardDeleted` (both → `Gone` via
  `map_execute_error`, `ui_requests.rs:1876-1884`); already-unbound →
  accepted no-op (`command.rs:2530-2532`). The derive excludes
  deleted/archived boards, so a typed refusal means a mid-flight
  race — the abort law's only trigger.
- **Abort law by construction**: `cascade_unbind_all` contains no
  config write, no `detach_connector_named`, no secret delete. The
  mutation sequence in `remove_connection` starts only after `Ok`.
  Phase-1 abort partial state: boards 1..k-1 unbound, the account +
  config + secret fully intact; recovery is re-run Remove (derive
  recomputes the smaller set; unbind of an already-unbound board is a
  no-op, `messages.rs:376-377`).

### 1.3 `remove_connection` rewrite (Phase 0 + 1 spliced in; Phase 2 untouched)

At `crates/taskboard-app/src/ui_requests.rs:1528-1572`, after the
`names` derivation (kept as-is, `:1533-1543` — identity expansion via
`account_connector_names` (`:1576-1584`) stays the single source):

1. Replace the guard block (`:1549-1551`) with:

```rust
let state = workspace.engine.shared_state().load();
let affected = live_boards_bound_through(&state, &names);
drop(state);
cascade_unbind_all(workspace, &affected).await?;
```

2. The Phase-2 body (`:1552-1569` — per-connector
   `overlay_remove_connector`
   (`crates/taskboard-app/src/connections.rs:292`), idempotent named
   detach (`:1558-1560`), best-effort secret delete
   (`:1562-1569`)) stays BYTE-FOR-BYTE. No "harmless cleanup", no
   extra logging beyond the existing spans.
3. The doc comment (`:1521-1527`) is rewritten: the choreography is
   now derive → unbind-all (typed abort on the first refusal, carrier
   `Gone`) → remove; `BindRefused` no longer minted here.

### 1.4 Contract doc update (allowed, behavior-neutral)

`UiRequest::RemoveConnection`'s doc comment
(`crates/taskboard-ui-slint/src/requests.rs:792-799`): replace the
"Refuses typed (`BindRefused`) while any live board is bound through
one of them" sentence with the cascade contract (derives, unbinds all,
then removes; race abort typed `Gone`). Shape and payload unchanged.

### 1.5 What must NOT change

- `SettingsError::BindRefused`
  (`crates/taskboard-ui-slint/src/requests.rs:156-158`) and its
  status copy (`crates/taskboard-ui-slint/src/settings_status.rs:70-72`)
  survive — minted by attach/publish/move paths.
- The engine (`crates/taskboard-domain`), the slint UI, the adapter —
  untouched. Diff shape: `crates/taskboard-app/src/ui_requests.rs`,
  `crates/taskboard-app/tests/services/ui_settings.rs`,
  `crates/taskboard-ui-slint/src/requests.rs` (doc comment only).
- No golden changes (no UI change).

## 2. TDD test list (red-first order)

Each test is written first and watched failing for the right reason
before its production change. Order chosen so each red test maps to
exactly one production edit.

1. **`cascade_derivation_excludes_tombstoned_and_foreign_identities`**
   (new, `crates/taskboard-app/tests/services/ui_settings.rs`) — RED
   against `live_boards_bound_through` (compile-fail first: the fn
   does not exist; then red on behavior if a stubbed version drifts).
   Fixture: a hand-built `AppState` (`taskboard_domain::AppState {
   boards: .. }`, `state.rs:28`) with five boards minted via the id
   constructors (`crates/taskboard-domain/src/ids.rs`; `Board`
   fields at `entities.rs:723-744`, `RemoteBoardBinding { connector,
   board }` at `ids.rs:391-396`):
   - live, bound through "work" → IN;
   - live, bound through "work-2" (same identity, second connector)
     → IN;
   - live, bound through "other" (foreign identity) → OUT;
   - `archived = true`, bound through "work" → OUT;
   - `deleted = true`, bound through "work" → OUT;
   - live, `remote: None` → OUT.
   Assert the exact derived id set (order-insensitive compare).
   `account_connector_names(&raw, "http://127.0.0.1:9", "alice")`
   may be reused for the names fixture.
2. **`account_removal_cascades_unbinds_all_and_removes_the_identity`**
   (REWRITES
   `account_removal_is_guarded_by_bindings_and_removes_the_identity`,
   `crates/taskboard-app/tests/services/ui_settings.rs:1793-1858`) —
   RED: with the old code, the `remove("work")` call at :1836 returns
   `BindRefused`, so the new success assertions fail for the right
   reason. Same fixture (work / work-2 / other connectors, one board
   bound through "work-2", `:1797-1825`), rewritten assertions:
   - `remove("work")` SUCCEEDS (the refusal half dies — the behavior
     #700 replaces; not a weakening: the desired semantics changed by
     the accepted design, AGENTS §5);
   - the surviving connector list is exactly `["other"]` (the whole
     identity left, both `work` AND `work-2` gone — trap (a);
     keeps the :1849-1850 assertion's untouched-identity property);
   - the stored secret for the identity is deleted (`:1851-1854`
     assertion kept verbatim);
   - the config file no longer contains `work`/`work-2` entries
     (config-byte read, as :1838 did);
   - the bound board STILL EXISTS as a local board with its content
     (title survives; `bound_connector_of` reads `None`,
     `ui_settings.rs:1055`) — Q3 ruled boards-stay. (The :1836-1842
     BindRefused/config-equal/secret-kept assertions are DELETED with
     the behavior they pinned; their untouched-account property is
     carried by test 3.)
   - A second, unbound local board created in the fixture is
     untouched (the cascade never touches unbound boards).
3. **`the_cascade_abort_leaves_config_and_secret_untouched`**
   (new, `crates/taskboard-app/tests/services/ui_settings.rs`) — RED
   against `cascade_unbind_all` (does not exist yet). Deterministic:
   the seam takes the derived set as INPUT, so the test passes a set
   containing a tombstoned board id directly — no sleeps, no races,
   no clock dependence (AGENTS §5; clock discipline §6.1-6.2 not
   engaged: no wall-clock fixture, no clock-derived assertion).
   Fixture: the booted-workspace harness
   (`booted_workspace`, `ui_settings.rs:68`) with the work-identity
   config; create a board, bind it, tombstone it via the engine
   (`StateCommand::DeleteBoard` — the tombstone ceremony,
   `messages.rs:260`); snapshot config bytes + secret presence; call
   `cascade_unbind_all(&workspace, &[that_board_id])` and assert:
   - `matches!(err, SettingsError::Gone)` (typed outcome, Q5 carrier
     — `DeleteBoard`'s tombstone makes `UnbindBoard` refuse
     `BoardDeleted`, `command.rs:648-655` + `:2520-2521`);
   - config bytes EQUAL the snapshot (no overlay write ran);
   - the secret is still present (no delete ran);
   - a control board bound through the same identity, listed BEFORE
     the tombstoned id, IS unbound by the time of the abort (the
     honest prefix — the abort law claims intact CONFIG/ACTOR/SECRET,
     not untouched prior unbinds; dispatch plan §C.5 ledger).
   Recovery-by-re-run is asserted by test 2's semantics (derive
   recomputes) and needs no extra test (one behavior, one test,
   lowest layer).

Existing-test dispositions:
- `the_remove_choreography_persists_detaches_and_deletes_the_secret`
  (`ui_settings.rs:909-955`) stays green UNMODIFIED (US-2 AC-2: the
  choreography past the removed guard is the existing path).
- `us2_s1_remove_arms_then_confirm_sends_exact_request_once`
  (`crates/taskboard-ui-slint/tests/journeys/files_roster_and_sync_journeys.rs:186-227`)
  untouched — the UI arm/confirm grammar is out of chunk 1's diff.

## 3. Commit sequence (each standalone, rebase-merge hygiene)

1. `feat(settings): derive the cascade's affected-board set` — the
   `live_boards_bound_through` seam + test 1 (test red-first within
   the working tree; the commit contains both, green). Deleting the
   guard fn happens here only if the tree still builds — otherwise it
   dies in commit 2 (the guard's caller lives until then). DECISION:
   commit 1 adds the seam + test; `any_live_board_bound_through`
   stays (still called by the guard) so the commit is green.
2. `feat(settings): cascade unbind-all before account removal` — the
   `cascade_unbind_all` seam + the `remove_connection` splice + the
   guard deletion + tests 2 and 3 + the `requests.rs` doc-comment
   update. Green standalone.
   (Two commits total: a third split would strand commit 1 with a
   dead fn or commit 2 without its red tests' seams; each commit
   builds, hooks pass, and the subject names its deliverable.)

## 4. Traps carried over from the dispatch plan (§C.6, with citations)

- **Identity expansion** must use `account_connector_names`
  (`ui_requests.rs:1576-1584`) — removing "work" also unbinds boards
  bound through "work-2" (the test-2 fixture pins this). The
  `None => vec![name.to_owned()]` fallback at `:1542` stays.
- **Predicate fidelity** — exactly `!deleted && !archived &&
  binding.connector in names` (`ui_requests.rs:1595-1601`). Loosened:
  unbinds tombstoned boards and strands the R9c tombstone push
  (`command.rs:2518-2521`). Tightened: leaves boards bound through a
  "removed" account.
- **Abort before any mutation** — the FIRST unbind refusal must
  leave config bytes, live actors, and the stored secret untouched;
  `cascade_unbind_all` contains no mutation code at all (§1.2) and
  Phase 2 starts only after `Ok`.
- **Phase 2 byte-for-byte** (`ui_requests.rs:1552-1569`) — no
  cleanup, no extra span.
- **The rewritten test keeps the untouched-identity assertions** —
  `["other"]` survives, secret assertions carried.
- **`BindRefused` survives for other mints** — removing the variant
  or its copy (`settings_status.rs:70-72`) is a finding; chunk 1
  touches only the `:1549-1551` mint.
- **Engine untouched** — `UnbindBoard` reused verbatim
  (`messages.rs:369-377` contract).
- **No sleeps, typed assertions only** — test 3 is deterministic by
  construction (set passed as input).

## 5. Seams chunk 2 consumes from chunk 1

Chunk 2 (UI confirmation overlay) does NOT depend on chunk 1's code
landing first — its journey fixtures answer the request lane
hermetically. The seams it consumes, all of which exist or are
stabilized by chunk 1:

1. **The request contract**: `UiRequest::RemoveConnection { name,
   reply }` unchanged (`requests.rs:792-799`) — chunk 1 updates only
   the doc comment; chunk 2's Confirm dispatches the identical shape.
2. **The adapter send seam**: `settings_send_remove`
   (`crates/taskboard-ui-slint/src/adapter/settings.rs:1577-1593`)
   unchanged.
3. **`Gone` as the stale-account status**: after chunk 1, a bound
   account removed through the overlay can only fail typed with
   `Gone` on a mid-flight race — chunk 2's UI renders the existing
   status carrier (`settings_status.rs:66-67`), no new variant.
4. **The affected-set predicate shape**: chunk 2's fold
   (`connection_items_model`,
   `adapter/settings.rs:421-497`) must mirror chunk 1's
   `live_boards_bound_through` predicate exactly (dispatch plan trap:
   UI/app drift). Chunk 1's fn is the named reference; chunk 2 cites
   it.
5. **No seams removed**: `BindRefused` and its copy stay (chunk 2's
   zero-bound strip and the other paths still reference the status
   grammar).

## 6. Evidence the stage-2 report must carry

- The three tests of §2 with their red-then-green story (what each
  failed with before its production edit).
- `the_remove_choreography_persists_detaches_and_deletes_the_secret`
  green UNMODIFIED (diff shows no touch, or explicitly why).
- Per-gate results: pre-commit hooks (fmt, clippy `-D warnings`
  through the memory gate) and
  `scripts/run-quality-gates.sh cargo nextest run --workspace` —
  plus `cargo test --doc --workspace` and `cargo deny check` are the
  DISPATCHER's full suite, not stage 2's (discipline item 1); stage 2
  reports the nextest gate and hook results only.
- Diff-shape proof: only `crates/taskboard-app/src/ui_requests.rs`,
  `crates/taskboard-app/tests/services/ui_settings.rs`, and the doc
  comment of `crates/taskboard-ui-slint/src/requests.rs` changed.
- A statement that no golden changed and no `BindRefused` mint
  outside `:1549-1551` was touched.

## 7. Open operator questions

None — all four rulings (Q2–Q5) are recorded in the dispatch plan's
rulings block (2026-12-12) and every planning question above is
resolved with a recorded decision (§1.1 seam visibility, §1.2 carrier
mapping, §2 test placement, §3 commit split).

## 8. Decisions & deviations ledger

| # | Decision / deviation | Reason |
|---|---|---|
| D-1 | Derive seam returns `Vec<BoardId>` from `&AppState`, named `live_boards_bound_through`; guard fn `any_live_board_bound_through` DELETED | The bool form's only caller is the removed guard; the set is the cascade's input. The predicate is verbatim (`ui_requests.rs:1595-1601`). |
| D-2 | Both new seams are `pub` | Part B §8's tests drive them from the integration suite; precedent `spawn_ui_request_forwarder` (`ui_requests.rs:241`). |
| D-3 | Abort carrier rides the EXISTING `map_execute_error` mapping (`BoardDeleted`/`UnknownBoard` → `Gone`, `ui_requests.rs:1878-1881`) — no new mapping code | Q5 ruled reuse `Gone`; the mapping already exists and is unit-pinned in-file. |
| D-4 | Tests 1 and 3 live in `crates/taskboard-app/tests/services/ui_settings.rs` as the dispatch plan §8 nominates (not the in-file `mod tests`) | Follows the dispatch plan literally; enabled by D-2. Recorded as a placement decision, not a deviation. |
| D-5 | Two commits, not one-per-test | Each commit must build standalone; the splice (commit 2) is the only unit that can carry the guard deletion. |
| D-6 | `requests.rs` doc-comment update lands in commit 2 | It describes the behavior commit 2 introduces; behavior-neutral either way. |

Estimated diff size: ~+150/−60 lines across three files (seams + docs
+60, test rewrite/expansion +90/−40, `requests.rs` doc ±6).
