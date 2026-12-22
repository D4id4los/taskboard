# [Plan] cli_attach: wiremock mount-precedence comment fix + array-shaped create echoes (#2187)

- **Date**: 2026-12-22
- **Kind**: stage-1 chunk plan (three-stage protocol) — one chunk: correct
  the v21 mount-precedence comment (wiremock is first-registered-wins),
  make the six array-shaped create-echo mounts in
  `crates/taskboard-app/tests/cli/cli_attach.rs` answer single objects,
  pin the create-echo binding where it is load-bearing, and give the v21
  sweep-failure fixture a bite. Fixtures only — zero production diff.
- **Origin**: issue #2187 (`p3` `testing` `backlog` `effort:low`
  `scope:existing`; dispatcher comment 7946536638); the v22 fixture notes
  of `.artifacts/plans/2026-12-21-bind-board-populate-plan.md` (landed
  with PR #2195).
- **Status**: READY — merges on green (§11). Every `file:line` citation
  below was read by this planner on this tree
  (`test/cli-attach-wiremock-echo-2026-12-22` @ `6728cb784` = origin/main);
  wiremock citations are against the vendored crate source
  `~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/wiremock-0.6.5/`
  (version confirmed in `Cargo.lock:8974-8975`).

## 1. Premise check

Every claim in the issue verified against sources; nothing taken on
trust.

**(a) Mount precedence — first-registered-wins, CONFIRMED from the
wiremock 0.6.5 source.** `MountedMockSet::handle_request`
(`src/mock_set.rs:57-91`) sorts the mock vector by `specification.priority`
(:63, a *stable* sort) and answers with the **first** matching mock,
`break`ing immediately (:64-72). `MountedMockSet::register` (:93-105)
appends to the end of the vector in mount order. Every `Mock::mount`ed
mock carries the default priority 5 (`src/mock.rs:281-282`: "`1` is the
highest priority, `255` the lowest, default to `5`. When priority is the
same, it fallbacks to insertion order"; `src/mock.rs:366`: "If two mocks
have the same priority, priority is defined by insertion order (first one
mounted has precedence over the others)"). So among equally-prioritized
matching mocks, **the first-registered one answers**. The issue's title
claim is correct and v21's comment states the opposite.

**(b) v21's fixture is mis-commented AND fragile.** The 500-once mock is
registered BEFORE the healthy listing (`cli_attach.rs:580-585` vs
`:586-592`), so the first GET to `BOARDS_PATH` (the sweep's listing read)
gets the 500 and the later reads (the cycle's boards pull) get the healthy
listing — the fixture behaves correctly *because of*
first-registered-wins, while the comment at `:577-579` claims the opposite
("wiremock prefers the latest mount"). Fragility: nothing observes the 500
firing — the mock carries no `.expect(...)`, and the test never calls
`server.verify()` (contrast v18-v20, which verify) — so reordering the two
mounts silently disables the sweep-failure scenario (the healthy listing
would answer everything, the sweep would find the same-title/same-color/
same-stamp orphan 31 and the v19 tie rule would keep board 30 anyway) and
the test still passes. The test's premise ("a sweep failure never fails
the publish") is currently unpinned. Fix: rewrite the comment to state the
real rule and add `.expect(1)` on the 500-once mock + `server.verify()`
(§3 item 7; bite-proof B3 in §4).

**(c) Echo shape — CONFIRMED.** The Deck client parses every create
response as a single object:
- `create_stack` → `Result<Stack, DeckError>` via `CallResult<Stack>`
  (`crates/taskboard-sync-nextcloud/src/client.rs:1160-1178`, the log
  closure typing at `:1172`), through `call` → `send_json` →
  `decode_envelope::<T>` (`client.rs:1546-1610`);
- `create_card` → `CallResult<Card>` (`client.rs:1228-1245`, `:1239`);
- `create_label` → `CallResult<Label>` (`client.rs:1422-1440`, `:1434`).

A JSON array body fails that decode. On a write, `classify_push` maps
`DeckError::Json(_)` to `PushResult::Applied { echo: None }`
(`crates/taskboard-sync-nextcloud/src/mapping.rs:166-169`: "2xx body that
failed to decode: the write succeeded") — the op **drains as applied**, no
remote binding is adopted, and no retry ever re-POSTs. Exactly the issue's
analysis.

**Tree-wide sweep (per dispatch instruction b):** the six array-shaped
create echoes in `cli_attach.rs` are the ONLY ones in the workspace's
test trees — v15 (`:174-187`, one-element array), v16 (`:254-267`,
one-element array), v18 (`:434-440`, `"[]"`), v19 (`:485-491`, `"[]"`),
v20 (`:540-546`, `"[]"`), v21 (`:594-600`, `"[]"`). Every other suite's
create-echo mounts already answer single objects: `contract.rs`
(`stack_json(8, "To do")` at `:6562`, `card_json(5, "new card")` at
`:6625`, `label_json(2, "urgent")` at `:6856`), `e2e_hermetic.rs`
(`:327-342` `set_body_json(stack)`, card create `:343-360`),
`actor_wiremock.rs` (`:685-696` stack object, `:697-706` card object,
`:139-141` `card_json(...)`), `move_marker.rs` (`:229-233` `card_json`),
`cli_verbs.rs` (`:261-270` `common::card_json(42, ...)`), and v22 itself
(`cli_attach.rs:851-894`, single objects with `.expect(1)` — the correct
spelling to copy). GET listing mounts legitimately answer arrays and are
untouched.

**Wrong-precedence comments (per dispatch instruction a):** grepping all
of `crates/*/tests` for "latest mount"/"prefer"/"last registered" finds
exactly ONE wrong comment — `cli_attach.rs:578`. (The two
`editor_viewport_probe_tests.rs` hits are unrelated UI "content-preferred"
probes.) v22's `mount_v22_pull_view` doc ("Registered BEFORE
[`mount_v22_writes`]", `:724`) is correct under first-registered-wins and
stays.

**(d) Dispatcher's measured facts — all re-verified:** file is 934 lines
(`wc -l`); test line numbers v15 `:169`, v16 `:238`, v17 `:298`, v18
`:408`, v19 `:464`, v20 `:512`, v21 `:567`, v22 `:904` — all exact;
`cli_sync.rs:17` declares `mod cli_attach;`; the shared seeders from
#2195 are at `apply_seed_rows` `:68-81`, `seed_board_stack_rows` `:89-139`,
`seed_local_board` `:150-162`, `stamped` `:619-635`,
`seed_populated_task` `:638-667`, `seed_populated_local_board` `:681-713`.

**(e) New mechanism facts this plan adds (all read on this tree):**

1. *Cycle order is push-then-pull*: the sync actor's cycle reads the
   engine state, PUSHES, then PULLS (`actor.rs:2-4`; the push block at
   `:587` is commented "push (before pull: the R3 hazard, ADR 0007)"; the
   pull block starts `:676`, `pull_snapshot` at `:681`; the a1 fixture's
   doc in `actor_wiremock.rs:125-127` pins "push-before-pull").
   Consequence: on a truthful server the stacks listing read AFTER the
   push **contains** the just-created stack.
2. *The create echo binds the local row*: the executor's `CreateStack`
   arm calls `client.create_stack` and on `Ok(created)` inserts
   `RemoteStackId::deck(created.id)` into the cycle overlay
   (`push_exec/execute.rs:101-120`) and returns `Applied { echo: Some(
   mapping::map_stack_echo(...)) }`; the pipeline adopts the echo
   unconditionally (rule R9, `merge.rs:88`): `adopt_stack_after_push`
   sets `remote: Some(echo.id)` and copies the echo's title/order/stamp
   (`merge.rs:2551-2566`), and the merged row persists via
   `PersistenceAction::UpsertStack` (`pipeline.rs:1865`).
3. *R3 absence tombstone*: a bound stack absent from the (effective)
   listing is tombstoned (`pipeline.rs:1277-1286`); only CARDS get an
   echo augmentation of the presence set (`pipeline.rs:1171-1176`);
   `present_stack_refs` is the snapshot's stacks only (`:1177-1178`).
   Consequence: an echo-bound stack whose pull body omits it gets
   tombstoned in the same cycle.
4. *R-dup duplicate collapse is binding-gated*: "No binding ⇒ no crash
   window" — the collapse needs `survivor.remote` (`pipeline.rs:594-596`),
   so with a broken (array) echo the pulled title-twin is NOT collapsed;
   it is adopted as a separate row by R1. Consequence: the RED state is
   deterministic (3 stack rows, not 2, plus the seeded row unbound).
5. *What tests can observe*: `tasks::list`'s `StackGroup` carries only
   the LOCAL uuid (`tasks.rs:154-176`, `id: s.id.as_uuid().to_string()`)
   — no remote binding is exposed by any public command view (the
   binding-bearing `BoardScope` is private, `boards.rs:268-276`). The
   existing in-crate idiom for reading persisted state is the repo
   reopen: `taskboard_storage_sqlite::open(&db, ConnectorId)` +
   `repo.load()` → `PersistedState` (`it_docker.rs:172-180`,
   `:255-266`; `PersistedState.stacks: BTreeMap<StackId, Stack>`,
   `persistence.rs:283`; `Stack.remote: Option<RemoteStackRef>`,
   `entities.rs:752`; `RemoteStackRef { board, stack }`, `ids.rs:412-417`;
   `RemoteStackId::as_deck() -> Option<u64>`, `ids.rs:164`).

## 2. Measured reality (file:line)

All in `crates/taskboard-app/tests/cli/cli_attach.rs` unless noted.

| Lines | What is there today | Verdict |
|---|---|---|
| `:40-63` | `mount_pull_with_remote_stack(server, stack_title)` — GET boards/board/stacks/archived; stacks body = one remote stack (id `common::STACK` = 8, title = param, one card) | shared by v15 (`:172`) + v16 (`:241`); needs the created-stack row added (§3 item 2) |
| `:150-162` | `seed_local_board` — unbound board + stack (order **0**, title `{run}-local-col`, clocks at `common::T`) + queued `CreateStack` | the content the create drains |
| `:173-187` | v15's POST `STACKS_PATH` mount — `json!([{ "id": 9, ..., "order": 1, ... }])` ARRAY | wrong shape; replace (§3 item 3) |
| `:253-267` | v16's POST `STACKS_PATH` mount — one-element ARRAY (`"order": 1`) | wrong shape; replace + the binding pin (§3 item 4) |
| `:341-401` | sweep fixtures: `created_board_json`, `orphan_board_json`, `mount_pull_for(server, board, last_modified)` (stacks body `"[]"`), `delete_expectation` | `mount_pull_for` needs the created-stack row (§3 item 5) |
| `:434-440` | v18 POST `/boards/31/stacks` → `"[]"` | wrong shape; replace (§3 item 6) |
| `:485-491` | v19 POST `/boards/30/stacks` → `"[]"` | wrong shape; replace |
| `:540-546` | v20 POST `/boards/30/stacks` → `"[]"` | wrong shape; replace |
| `:577-585` | v21 comment (`:577-579`, WRONG rule) + 500-once GET `BOARDS_PATH` mock (no `.expect`) | comment rewrite + `.expect(1)` (§3 item 7) |
| `:594-600` | v21 POST `/boards/30/stacks` → `"[]"` | wrong shape; replace |
| `:615` | end of v21 — no `server.verify()` | add (§3 item 7) |
| `:805-895` | `mount_v22_writes` — stack/label/card creates as single objects with `.expect(1)` (`:851-867`, `:868-877`, `:878-894`) | CORRECT spelling; **byte-untouched** |
| `:904-934` | `v22_publish_uploads_a_populated_local_board` | **untouched** |

Seed facts used by the fix: v15 seeds `seed_local_board(&db, 0x00DA_000E,
"v15", ...)` (`:189`) → stack id `from_u128(0x00DA_000E + 1)`, title
"v15-local-col"; v16 seeds `0x00DA_000E, "v16"` (`:269`) — same stack id
derivation, title "v16-local-col"; v18/v19/v20/v21 seed `0x00DA_0012..15`
with run **"v18"** (`:443`, `:494`, `:549`, `:603`) → all four title
"v18-local-col", order 0.

Out-of-scope finding filed while measuring: the R3 block's cycle-order
gloss (`pipeline.rs:1166-1170`) contradicts the pinned push-before-pull
order — **backlog issue #2198** (documentation), not touched here.

## 3. The whole allowed diff

**Exactly one file changes: `crates/taskboard-app/tests/cli/cli_attach.rs`.**
No production code, no other test file, no manifest, no fixture file, no
snapshot. The diff inside the file:

1. **New shared echo helper** (beside `mount_pull_with_remote_stack`):
   ```rust
   /// Mounts the create-POST echo for one stacks endpoint. The Deck
   /// client parses the create response as a single `model::Stack`
   /// (sync crate `create_stack` -> `CallResult<Stack>`), so the echo
   /// body is ONE object: an array body decodes as `DeckError::Json`,
   /// the write classifies `Applied { echo: None }` (mapping.rs), and
   /// the local row never binds. Mount-order note: wiremock answers a
   /// matching request with the FIRST-registered equal-priority mock,
   /// so these unpinned POST mounts must not share a path with any
   /// earlier-registered POST mock of the same test.
   async fn mount_stack_create_echo(
       server: &wiremock::MockServer,
       stacks_path: &str,
       echo: serde_json::Value,
   )
   ```
   Body: the `method("POST") + path(stacks_path)` mock with
   `ResponseTemplate::new(200).set_body_string(echo.to_string())`,
   mounted unpinned — the v22 shape minus `.expect(1)`.
2. **`mount_pull_with_remote_stack` grows the created-stack row**: a
   third parameter `created_stack: serde_json::Value`; the stacks body
   becomes `json!([{ ...remote stack, card... }, created_stack])`. The
   pull of a truthful server lists the stack the ceremony created
   (cycle is push-before-pull, §1(e)1); omitting it R3-tombstones the
   echo-bound row in the same cycle (§1(e)3).
3. **v15**: delete the 14-line array mount (`:174-187`); build
   `created_stack = json!({ "id": 9, "title": "v15-local-col",
   "boardId": 3, "order": 0, "lastModified": common::T, "deletedAt": 0,
   "archived": false, "cards": [] })` once; pass it to the extended pull
   helper AND to `mount_stack_create_echo(&server, STACKS_PATH, ...)`.
   (`order` 0 matches the seeded row and the wire truth — the client
   sends `row.order`, `push_exec/execute.rs:103-105`; the old literal's
   `1` was part of the same sloppiness.)
4. **v16**: same replacement (title "v16-local-col"); PLUS the **binding
   pin** appended after the existing list assertions:
   ```rust
   // The create echo binds: the seeded stack row carries its adopted
   // remote id, read from the persisted state — the fresh-invocation
   // views expose only the local uuid.
   let repo = taskboard_storage_sqlite::open(
       &db,
       taskboard_domain::ConnectorId::from("nextcloud"),
   )
   .await
   .expect("reopen");
   let persisted = repo.load().await.expect("reload");
   let seeded_stack =
       taskboard_domain::StackId::from_uuid(uuid::Uuid::from_u128(0x00DA_000E + 1));
   let pushed = persisted.stacks.get(&seeded_stack).expect("the pushed stack row");
   assert_eq!(
       pushed.remote.map(|r| r.stack.as_deck()),
       Some(Some(9)),
       "the create echo's remote id binds the local row",
   );
   ```
   (`StackId::from_uuid` is the seeder's own derivation,
   `cli_attach.rs:100`; the `open`+`load` idiom is `it_docker.rs:172-180`;
   `taskboard_storage_sqlite` is already a test dependency of this file —
   `apply_seed_rows` uses it at `:73`. No manifest change.)
5. **`mount_pull_for` grows the created-stack row**: third parameter
   `created_stack: serde_json::Value`; the stacks entry becomes
   `(format!("{base}/stacks"), json!([created_stack]).to_string())`.
6. **v18-v21**: each six-line `"[]"` POST mount becomes one
   `mount_stack_create_echo(&server, "<board-specific path>", created_stack)`
   call; the same `created_stack` value (id 9, title "v18-local-col",
   order 0, `lastModified: common::T`, `cards: []`, `boardId` 31 for v18 /
   30 for v19-v21) goes to the extended `mount_pull_for`. v18's path is
   `/index.php/apps/deck/api/v1.0/boards/31/stacks` (the adopted board),
   v19/v20/v21's is `.../boards/30/stacks`.
7. **v21**: (i) rewrite the comment (`:577-579`) to state the real
   constraint, e.g. "the sweep's listing read fails once; the later reads
   (the cycle's boards pull) answer fresh — wiremock answers a matching
   request with the FIRST-registered equal-priority mock, so the
   500-once mock is registered before the healthy listing and burns
   itself on the sweep's first read"; (ii) add `.expect(1)` to the
   500-once mock; (iii) add `server.verify().await;` after the receipt
   assertion — the sweep-failure premise becomes observable (bite B3).

**Explicit non-goals**: v17 (no mounts) untouched; v22 and its two mount
helpers byte-untouched (they are the correct spelling and are "old lines"
for the duplication gate — editing them would only create gate exposure);
`tests/common/mod.rs` untouched; no new test function, no new file, no
test *removed or weakened* — v15/v16 keep every existing assertion
(`titles.contains(...)`, `len == 2`, receipt ids), v18-v21 keep
receipt/verify.

## 4. Proof protocol (RED before GREEN, exact commands)

Every cargo command goes through `scripts/memory-gate.sh`. Test-name
filters travel in ONE `-E`. Outputs are pasted verbatim into the commit
body.

**Baseline (measured by this planner @ `6728cb784`, exit 0):**
`scripts/memory-gate.sh cargo nextest run -p taskboard-app --test cli_sync`
→ `104 tests run: 104 passed, 1 skipped`.

**Step A — RED (working-tree state: items 1, 3, 6 applied — the helper
+ the six object echoes; the two pull helpers still original, their
listings without the created stack):**

```sh
scripts/memory-gate.sh cargo nextest run -p taskboard-app --test cli_sync \
  -E 'test(v15_select_bind_local_board_migrates_and_refuses_without_the_flag) | test(v16_publish_creates_binds_and_reports)'
```

Expected RED via the R3 absence tombstone (§1(e)3): the object echo
binds the seeded row (R9), the pull listing does not contain the bound
stack, and the cycle's presence reconciliation tombstones it — v15
fails the union-titles assertion (only "remote col" survives), v16
fails `assert_eq!(list.stacks.len(), 2)` with 1. Paste both failure
blocks.

**Step B — GREEN (apply items 2, 4, 5, 7 — the pull-body twins + the
v16 pin + the v21 comment/`.expect(1)`/verify):**

```sh
scripts/memory-gate.sh cargo nextest run -p taskboard-app --test cli_sync
```

Expected: `104 tests run: 104 passed, 1 skipped` — same counts as the
baseline; any other count is a finding. Paste the summary line.

**Stage-2 correction (2026-12-22, dispatcher-approved; protocol as run
by commit `7fc61eea9`).** The Step-A mechanism this section originally
planned (array echo → unbound row → R1 adopts the pulled twin as a
third row) was FALSIFIED at implementation by a mechanism the planning
measurements missed: BOTH ceremonies end in
`bind_nudge_wait_reconcile` (`crates/taskboard-app/src/commands/
boards.rs:1281`), which runs the automatic post-adoption
`StateCommand::ReconcileByTitle` (`boards.rs:493` reduce →
`crates/taskboard-domain/src/reconcile.rs:84` `plan_reconcile`), and
its stacks pass pairs every BOUND stack with a same-normalized-title
UNBOUND local stack — survivor = the unbound row (which then carries
the twin's remote id), absorbed twin neutralized. The R1-adopted twin
never survives as a third row, and the array echo's end state
converges with the object echo's. Measured: a RED run in the original
Step-A working-tree state (items 2, 4, 5, 7 applied; the six echo
mounts still arrays) came back **2 passed / 0 failed, pin included**.
The Step A above is the plan's own §12-anchored mechanism (echo fixes
without the pull-body twins → the echo-bound stack is absent from the
listing → R3 tombstone); measured: `2 tests run: 0 passed, 2 failed,
103 skipped`, exit 100 (v15 at `cli_attach.rs:241`, v16 at `:296` on
the RED tree). The bite list below records B1/B2 as OBSERVED
NO-BITES, not bites.

**Bite proofs (each on the FINAL tree; revert → observe → restore
byte-exact → green):**

- **B1 (the plan's original "the pin bites") — OBSERVED NO-BITE**: in
  v16's `mount_stack_create_echo` call, pass
  `json!([created_stack])` (array) instead of the object → **PASS**
  (`1 test run: 1 passed, 104 skipped`). The reconcile-by-title
  convergence repairs the unbound row from the pull listing's twin;
  the pin passes via the reconcile binding. Restored byte-exact
  (cmp) → green again. The echo shape is end-state-invisible through
  every existing ceremony assertion.
- **B2 (the plan's original "v15 bites") — OBSERVED NO-BITE**: same
  array revert in v15 → **PASS** (`1 passed, 104 skipped`), same
  convergence. Restored byte-exact → green.
- **B-pull (the load-bearing bite: revert items 2+5 — the pull helpers
  lose the created-stack row — object echoes stay)** → v15+v16 RED via
  the R3 tombstone (`2 tests run: 0 passed, 2 failed, 103 skipped`;
  v16 `cli_attach.rs:294` len 1≠2, v15 `:239` the tombstone-union
  message). Restored byte-exact → green (`2 passed`). This is the
  executable statement that the pull-body twin is required (§1(e)3).
- **B3 (the precedence fact + v21's premise bite)**: in v21, move the
  healthy-listing mount ABOVE the 500-once mount (registration order
  flipped) → v21 RED at `server.verify()` (wiremock
  `exposed_server.rs:367`: the 500-once mock's `.expect(1)` unmet —
  0 matches; `1 test run: 0 passed, 1 failed, 104 skipped`). Restored
  byte-exact → green. This is the executable statement of
  first-registered-wins.
- **B4 (stated no-bite, not a vacuous assertion)**: v18-v21's echo
  corrections are NOT individually observable — their assertions are
  receipt/`server.verify()`-scoped — and, the stage-2 finding above,
  the echo SHAPE is not observable through ANY of the ceremony
  assertions (B1/B2): the reconcile-by-title makes both shapes
  converge. The object echoes are kept because they are the truthful
  wire shape (§1(c)); the load-bearing, bite-proven change is the
  pull-body twin. No new assertion is added where it cannot bite
  (dispatch instruction c; AGENTS §5 one-behavior-one-test). v18-v21
  prove only that the object echoes keep their ceremonies green.

## 5. Local gate

```sh
scripts/memory-gate.sh cargo nextest run -p taskboard-app --test cli_sync
```

- Before (this planner, @ `6728cb784`, warm branch target dir):
  **104 run / 104 passed / 1 skipped**, exit 0.
- After (stage 2 and stage 3 each re-run): the SAME counts — no test is
  added or removed; a different count is a finding.
- The workspace suite is CI's; stage 2 additionally runs
  `scripts/run-quality-gates.sh cargo nextest run --workspace`
  (flock-safe, backgrounded, commit all landed work first) once before
  reporting. No coverage trio locally (CI's Code Coverage job is the
  oracle). nextest 0.9.148 rejects `--no-fail-fast` with `--no-run` —
  not used here.

## 6. Accept-list inventory

`grep -n 'cli_attach' scripts/mutation-accepted.txt` → **no matches**.
Also no rows for `cli_sync`, `cli_verbs`, or ANY `taskboard-app/tests`
path among the file's 290 rows (the accept list pins production source
lines only). This chunk touches one test file and zero production files,
so **no row shifts and no carry is needed**. Agents never edit
`scripts/mutation-accepted.txt`.

## 7. Golden ledger

**Zero golden bytes.** No `.snap`, no PNG, no `tests/fixtures/` file
changes; `cli_attach.rs` carries no insta snapshots and renders nothing.
The only committed artifact beyond the test file is this plan.

## 8. UX-gate statement

**Not user-visible.** The chunk changes test fixtures, one test comment,
and one assertion inside `cli_attach.rs` — no verb, badge, view, setting,
receipt field, CLI output, or GUI element changes; production code is
byte-identical (§3). Per AGENTS §7 ("pure engine/storage/sync internals
exempt" — here, pure test internals) no UX journey plan exists, none is
required, and `scripts/ux-coverage.sh` has no journey plan to gate.

## 9. Stage 2 prompt

```text
You are the stage-2 IMPLEMENTATION agent for the #2187 chunk ("cli_attach
wiremock echo + precedence", branch test/cli-attach-wiremock-echo-2026-12-22)
of the taskboard repo.

THE CWD TRAP: your worktree is
/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-cli-attach-wiremock-echo-2026-12-22
(branch test/cli-attach-wiremock-echo-2026-12-22). The shell tool resets
its working directory between commands: EVERY command must start with
`cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-cli-attach-wiremock-echo-2026-12-22 && `
and every file path is absolute under that worktree. Never touch the main
checkout /home/viktoria/src/taskboard, another worktree, or main.

Read first: AGENTS.md (§5 testing directives, §10 gates), the stage-1
plan .artifacts/plans/2026-12-22-cli-attach-wiremock-echo-plan.md (its
§3 allowed diff and §4 proof protocol are binding), and
docs/agent_dispatch.org. Then implement exactly the plan:

1. Work ONLY in crates/taskboard-app/tests/cli/cli_attach.rs, exactly
   the seven items of plan §3 (shared echo helper; the two pull helpers
   grow the created-stack row; v15/v16 object echoes; the v16 binding
   pin; v18-v21 object echoes; the v21 comment rewrite + .expect(1) +
   server.verify()). v17, v22, tests/common/mod.rs, every other file,
   and all production code are byte-untouched.
2. Follow the plan's §4 proof protocol IN ORDER: apply the RED-state
   subset first, run the RED command, paste the output; then the GREEN
   subset, run the GREEN command (expect exactly 104 run / 104 passed /
   1 skipped), paste the summary; then run bite proofs B1-B3 (revert →
   red → restore → green) and note their outputs. The RED/GREEN/bite
   outputs go verbatim into the commit body.
3. Land ONE commit: subject `test(app): cli_attach create echoes answer
   single objects (#2187)` with a body (mechanism summary + the pasted
   evidence). Review fixes are folded into it (amend/reword) — never a
   duplicate-subject fixup commit. Never `--no-verify`: the pre-commit
   hooks (fmt + clippy + slint lint) run on the commit; if the hook's
   clippy needs to build, it routes through the memory gate by itself —
   be patient.
4. Before committing, verify `git status --short` names ONLY
   crates/taskboard-app/tests/cli/cli_attach.rs and the plan file (the
   plan file may already be committed by the planner; if your probe
   edits left anything else dirty, restore it byte-exact).
5. Run the gates: scripts/run-quality-gates.sh cargo nextest run
   --workspace (backgrounded per the discipline below; commit all
   landed work FIRST), and the plan's §5 targeted gate. Then run the
   duplication-gate stand-in and include its result in your report.

Hard rules, restated verbatim (binding):
- THE CWD TRAP (above); never the main checkout.
- Every cargo command goes through `scripts/memory-gate.sh <command>`;
  `scripts/run-quality-gates.sh` only in its argument form, never bare.
- No `cargo mutants` — not even a shard, not even `--list` beyond
  accept-list coordinates you do not need here; never edit
  `scripts/mutation-accepted.txt`.
- Commit hygiene: ONE green commit `test(app): ... (#2187)` with a body;
  `fix(...)` would be wrong — no production code is involved.
- No push, no PR — shipping is stage 3's.
- Tests follow AGENTS §5: no text assertions, no quality ceilings, no
  fixed sleeps, one behavior one test at the lowest layer, no pins of
  today's behavior.
- THE SONARCLOUD DUPLICATION GATE: the required check "SonarCloud Code
  Analysis" fails above 3% duplicated lines on NEW code. A new block
  COUNTS as duplicated when its twin is UNCHANGED code — another file,
  OR the same file's old lines; a block whose only twins are other NEW
  lines of the same file is invisible to the PR gate; the smallest
  flagged block is 12 lines / ~91 tokens; identifiers and literals are
  NOT normalized. Local stand-in:
  `python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10; echo "exit=$?"`
  — pass iff exit 0 AND no line containing `counted:`. Run before
  reporting. It cost two PRs a CI round this week. (This plan's shape
  keeps every new block's twins inside the same commit's new lines; the
  run proves it.)

Long-command discipline (binding): a subagent is killed after ~600s
without observable activity, so every cargo run routes through
scripts/memory-gate.sh (it exports the branch-keyed CARGO_TARGET_DIR
automatically — never set CARGO_TARGET_DIR yourself, never cargo clean),
and anything expected to exceed ~5 minutes runs backgrounded with short
interleaved polls and useful work between polls. If the gate lock is
contended and no useful work remains, commit all landed work, report
"gate deferred: lock held by <holder>", and end the stage. The coverage
trio never runs locally — CI's Code Coverage job is the oracle.

Finish with: the gates green (pre-commit hooks + the workspace suite via
run-quality-gates.sh + the §5 targeted gate + the dupscan stand-in), then
report per-gate results, the RED/GREEN/bite evidence (where in the commit
body each sits), any deviation from the plan and why, and the final pass
count. Backlog issues: open/comment on `backlog:` GitHub issues
autonomously for any out-of-scope finding (AGENTS §7 standing
authorization) — "no push" never means "no issues"; list the numbers.
#2198 is already filed from planning; comment on it only with NEW
information.
```

## 10. Stage 3 prompt

```text
You are the stage-3 REVIEW agent for the #2187 chunk ("cli_attach
wiremock echo + precedence", branch test/cli-attach-wiremock-echo-2026-12-22)
of the taskboard repo.

THE CWD TRAP: your worktree is
/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-cli-attach-wiremock-echo-2026-12-22.
The shell tool resets its working directory between commands: EVERY
command must start with
`cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-cli-attach-wiremock-echo-2026-12-22 && `
and every file path is absolute under that worktree. Never touch the
main checkout /home/viktoria/src/taskboard, another worktree, or main.

1. BEGIN by rebasing onto main: `git fetch origin --prune`, rebase the
   branch onto origin/main (AGENTS §8 rebase dance: drop already-merged
   duplicates; resolve only real conflicts), push --force-with-lease if
   history moved (never plain --force). Then review the full branch diff
   versus the post-rebase base (`git diff origin/main...HEAD` — three
   dots, always).
2. Read AGENTS.md, the stage-1 plan
   .artifacts/plans/2026-12-22-cli-attach-wiremock-echo-plan.md (its §3
   allowed diff and §4 proof protocol are the acceptance criteria), and
   docs/agent_dispatch.org.
3. Functional focus — the invariants that could silently break:
   (a) `git diff origin/main...HEAD --stat` names EXACTLY ONE code file:
       crates/taskboard-app/tests/cli/cli_attach.rs, plus the plan file
       under .artifacts/plans/. Any production diff is a BLOCKER.
   (b) All six echo sites (v15 :174-187-area, v16 :254-267-area, v18-v21)
       answer single OBJECT bodies now; titles match each seed's run tag
       ("v15-local-col", "v16-local-col", "v18-local-col" x4); order is 0
       (the seeded rows' order and the wire truth); boardId matches each
       path's board (3 for v15/v16, 31 for v18, 30 for v19-v21).
   (c) The v22 mount block (mount_v22_writes and its three create
       mounts) and the v22 test are byte-untouched; v17 is untouched.
   (d) The v16 pin reads the SEEDED row by its derived id
       (StackId::from_u128(0x00DA_000E + 1)) and asserts
       remote == deck(9) — it must fail while the echo is array-shaped
       (bite B1) — and reads the persisted state via the
       taskboard_storage_sqlite::open + load idiom, not through any new
       public API.
   (e) The two pull helpers carry the created stack in their listing
       bodies (push-before-pull: an echo-bound stack absent from the
       listing R3-tombstones in-cycle — pipeline.rs:1277-1286).
   (f) The v21 comment states first-registered-wins (wiremock mock_set.rs
       first-match-in-registration-order), the 500-once mock carries
       .expect(1), and the test ends with server.verify() — bite B3
       (mount reorder) must redden it.
   (g) NO test was weakened: v15/v16 keep every original assertion
       (union contains, len == 2, receipt ids); v18-v21 keep
       receipt/verify; no assertion was deleted or loosened anywhere.
   (h) No text assertions, no sleeps, no wall-clock reads in the changed
       code; no `..._currently_pins_...` debt name is needed here (the
       corrected shapes are the DESIRED semantics, not tolerated debt).
   (i) The commit body carries the RED, GREEN, and bite outputs verbatim;
       the GREEN count is exactly 104 run / 104 passed / 1 skipped.
4. Code-quality mandate: beyond functional review, evaluate (a) code
   quality: naming, comment discipline (comments state constraints, not
   narration — the new echo-helper and v21 comments must state the
   wiremock/client rules, not narrate the edit), idiomatic use of the
   approved stack, no dead code or speculative generality, test quality
   per AGENTS §5; (b) the Single Responsibility Principle: crate-role
   boundaries of AGENTS §2 are the SRP line (nothing here may leak into
   production crates); (c) a single level of abstraction per function
   body. Findings are fixed on the branch like any other finding.
5. Re-run every gate yourself, independently, even where stage 2 pasted
   evidence: the plan's §5 targeted gate (expect 104/104/1 skipped),
   scripts/run-quality-gates.sh cargo nextest run --workspace
   (backgrounded per the discipline), the duplication-gate stand-in
   `python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10; echo "exit=$?"`
   (pass iff exit 0 AND no line containing `counted:`), and the
   pre-commit hooks on any commit you touch. Any failure is a finding.
6. Long-command discipline (binding): every cargo run routes through
   scripts/memory-gate.sh or scripts/run-quality-gates.sh; anything
   over ~5 minutes runs backgrounded with short polls and useful work
   between; commit all landed work BEFORE any wait; if the gate lock is
   held and no useful work remains, report "gate deferred: lock held by
   <holder>" and stop there (the dispatcher runs the gate).
7. Fix every issue directly on the branch (amend/reword into the single
   `test(app): ... (#2187)` commit — no duplicate-subject fixups, the
   commit must stand alone).
8. Ship — your scope ends at PR-open: push the branch, open the PR to
   main with gh (title: `test(app): cli_attach create echoes answer
   single objects (#2187)`; body: one-paragraph mechanism summary from
   plan §1, the RED/GREEN/bite evidence, and `Closes #2187`), and report
   the URL. PR BODY LAW: `Closes #2187` only — GitHub links ANY
   close/closes/closed/fix/fixes/fixed/resolve(s/d) before a number, so
   related issues are named "related, untouched by this PR" (#2198 is
   related, untouched by this PR). Do NOT watch CI, do NOT merge (main
   is protected; the user merges on GitHub), do NOT run the teardown
   (the dispatcher owns the watch, the merge-state check, and the
   worktree removal).
9. Backlog issues: open/comment on `backlog:` GitHub issues autonomously
   for any out-of-scope finding (AGENTS §7 standing authorization);
   list the numbers.

Report: verdict, findings (functional + mandate), what you fixed, PR
URL, and the rebase/push state.
```

## 11. PR title + merge class + closes

- **PR title**: `test(app): cli_attach create echoes answer single objects (#2187)`
- **Merge class**: **ON GREEN** — fixtures only, zero production diff,
  zero surface delta, zero golden bytes; nothing to confirm or watch
  beyond the required checks.
- **Closes line (exact)**: `Closes #2187`
- Related, NOT closed, named "related, untouched by this PR" in the body:
  #2198 (the R3 cycle-order comment drift, filed from this chunk's
  planning measurement).

## 12. Needs a ruling

**Nothing needs a ruling.** Every decision settled from evidence:

- *v21 bite (.expect(1) + server.verify())*: the dispatcher asked whether
  the fixture is only mis-commented or also fragile — measured fragile
  (§1(b)); the two-line bite is the minimal honest repair, same file,
  same theme. No surface, no workflow cost.
- *Pull bodies gain the created stack*: not an option — required for
  GREEN (an echo-bound stack absent from the post-push listing is
  R3-tombstoned in-cycle, §1(e)3; the cycle is push-before-pull,
  §1(e)1). The alternative "fix only the echo bodies" provably turns
  v15/v16 red via the tombstone.
- *Pin home = v16, one pin, read via repo reopen*: `tasks::list` exposes
  only the local uuid (§1(e)5) — no public view carries the binding; the
  reopen+`load` idiom already exists in this crate's tests
  (`it_docker.rs:172-180`). One behavior (create echo binds the row) is
  pinned once at the lowest observable layer (AGENTS §5); v15 gets an
  indirect bite through its unchanged union count.
- *Echo `order` 0 (not the old literals' 1)*: the client sends
  `row.order` (`push_exec/execute.rs:103-105`) and R9 copies the echo's
  order into the row (`merge.rs:2565-2566`) — a truthful echo matches the
  seeded row.

Filed during planning (standing authorization): **#2198** — the stale
cycle-order gloss at the R3 block (`pipeline.rs:1166-1170` says the
listing is read before the cycle's pushes; `actor.rs:587`, the a1 fixture
doc, and the v22 fixture doc all pin push-before-pull; the echo
augmentation's real trigger is presumably the 304-cache path — for the
operator to rule on, with a stacks-lane question attached).
