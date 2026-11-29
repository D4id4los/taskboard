# [Plan] Chunk 3 — board-verb undo surfaces, captions, journey tests (`feat/board-verb-undo-surfaces`)

- **Date**: 2026-11-29
- **Kind**: TDD-first implementation plan — chunk 3 of the board-verb
  undo wave 1 (surfaces + captions + journey tests), issues #357/#980.
- **Origin**: dispatch plan
  `.artifacts/plans/2026-11-28-board-verb-undo-wave1-dispatch-plan.md`
  §1/§4 (prompts 3.1/3.2 binding); UX journey plan
  `.artifacts/plans/2026-11-28-board-verb-undo-wave1-ux-journey-plan.md`
  (ACCEPTED 2026-11-29; US-1…US-3, W-1…W-7, R-1…R-3 binding); design
  report `.artifacts/reports/2026-11-28-board-verb-undo-wave1-design-report.md`
  §2 (surfaces) + §4 OD-4; landed engine from chunks 1 (#1623) and 2
  (#1646, `a53d8040`); chunk plans
  `.artifacts/plans/2026-11-28-board-edit-verb-undo-plan.md` and
  `.artifacts/plans/2026-11-29-board-delete-undo-recovery-plan.md`
  (§Consent-carrier: "chunk 3 wires the strip's confirm exit to
  `consent: true`").
- **Status**: READY — written against `origin/main` @ `a53d8040`.
- **Branch/worktree**: `feat/board-verb-undo-surfaces` in
  `../taskboard-WT-feat-board-verb-undo-surfaces` (created per AGENTS §8;
  doctor run 2026-11-29, exit 0).

## 0. Verification anchors (all read in this worktree @ `a53d8040`)

- Caption surfaces: `crates/taskboard-ui-slint/ui/views/board-view.slint`
  164–190 (armed board-delete strip; caption text is the slint literal
  `"Deletes this board and all its stacks and tasks."` at line 173);
  `crates/taskboard-ui-slint/ui/compositions/board-ceremony-letter.slint`
  (archive caption text at line 92: `…this verb has no undo.`;
  `CeremonyLetterModel` typed fold at lines 51–61 with the
  `undo-offered: bool` R-3 flag); the fold arm in
  `crates/taskboard-ui-slint/src/models.rs` 2325–2394; the armed-strip
  mount bit `window.set_board_delete_armed(...)` (models.rs ~2342).
- Redo dispatch sites (all currently `consent: false`):
  `crates/taskboard-ui-slint/src/router.rs` 1550
  (`ActionId::AppRedo => Redo { consent: false }`); the branch-picker
  rows route through `Adapter::route(ActionId::AppRedo)` /
  `RedoTo { consent: false }` (`src/adapter/seams/undo.rs` 32–49,
  `src/adapter/seams/due.rs` ~706). The UI's command lane is
  fire-and-forget (`mpsc::Sender<StateCommand>`,
  `src/adapter/sync.rs:835`) — **no engine refusal ever reaches the
  UI** (decision D2 below is built on this fact).
- Engine seams (landed): `StateCommand::Redo/RedoOnBoard/RedoTo`
  consent flags (`messages.rs` 737–782); the OD-3 gate in
  `plan_redo_of_entry` (`undo.rs` 1593–1633) refusing typed
  `RedoConfirmationRequired { entry, stacks, tasks, labels, pending_ops, bound }`;
  `CommandOutcome::UndoneBoardRestored { entry, board, bound }`;
  CLI kebab kind `"redo-confirmation-required"`
  (`taskboard-app/src/commands/mod.rs:906`).
- CLI: `TasksCmd::Redo { mode }` (`cli.rs` ~2374, "Zero flags" doc),
  dispatch at `commands/mod.rs` 2717–2732; `redo_on`/`redo_to_on`
  (`commands/tasks.rs` 969–979, 1129–1147, both `consent: false`,
  both already passthrough `UndoneBoardRestored` after `a53d8040`);
  `JournalReceipt` (`commands/output.rs`, via `output` module);
  receipt-test house style `crates/taskboard-app/tests/cli/cli_undo.rs`
  (u01–u09; `matches!`/`error_kind()`, never text).
- Journey harness: `tests/support/fake_engine.rs` (ledger-of-faces
  continuity fake; board verbs and the board undo faces are NOT
  modelled yet — D4 adds them), `tests/support/fixture.rs`
  (`two_board_state()` at line 801 — the delete journeys' fixture),
  `tests/journeys/board_ceremonies_journeys.rs` (the strip-journey
  house style: `letter()` typed oracle, `confirm()`/`cancel()` seams,
  `engine.drain()`/`settle()`).
- Existing journey registration: `crates/taskboard-ui-slint/tests/journeys.rs`
  (mod list) and `tests/journey_suites.rs`.
- The ux-coverage gate baseline (run 2026-11-29): 27 checks,
  17 FOUND, 10 MISSING — the ten MISSING rows are exactly the ten
  journey-step tokens; the plan's §6 Test column nominates
  `crates/taskboard-ui-slint/tests/journeys/board_verb_undo_journeys.rs`
  (9 fn names) and `crates/taskboard-ui-slint/src/actions_tests.rs`
  (2 fn names). **`src/actions_tests.rs` does not exist yet** — this
  chunk creates it (the `src/token_tests.rs` / `src/flow_table_tests.rs`
  precedent: a `#[cfg(test)]`-included unit-test module file, wired in
  `lib.rs`).

## 1. Decisions

### D1 — Caption facts: typed, presentation-owned, slint renders (OD-4)

Both captions move to the house "typed fact + phrase table" shape;
tests assert the typed facts, never the text (the round law).

- **Phrase table**: `crates/taskboard-ui-slint/src/presentation.rs`
  (the existing caption home — `files_sync_chip_caption`,
  `sidecar_caption` precedent) gains:
  - `pub struct RecoveryFacts { pub undoable: bool,
    pub remote_restored: bool }` — the OD-4 typed facts.
  - `pub fn board_delete_recovery_facts() -> RecoveryFacts` —
    `{ undoable: true, remote_restored: false }` (the remote board is
    never restored; OD-1/OD-4).
  - `pub fn board_archive_recovery_facts() -> RecoveryFacts` —
    `{ undoable: true, remote_restored: false }` (archive has no
    remote-destruction leg; the field is structurally present so one
    shape serves both strips).
  - `pub fn board_delete_caption(facts: &RecoveryFacts) -> String` and
    `pub fn board_archive_caption(facts: &RecoveryFacts) -> String` —
    the phrase tables. The delete caption names: the cascade, the
    undoability-within-retention fact, and the remote-non-restoration
    fact. The archive caption drops the false "no undo" claim and
    names the undoability fact (the roster-restore escape stays).
- **Delete strip** (`board-view.slint`): the strip's `RoleText` binds
  a pushed caption string instead of the slint literal. The window
  gains three properties pushed by the models pass:
  `board-delete-caption: string`, `board-delete-undoable: bool`,
  `board-delete-remote-restored: bool` (the typed facts ride the
  window for the journeys' typed oracle — the caption string is
  unasserted render text). The models pass pushes them from
  `presentation::board_delete_recovery_facts()` /
  `presentation::board_delete_caption(...)` whenever the strip is
  armed (the facts are constant today — the properties exist so the
  facts stay typed and the phrase table stays the single text home,
  not so the UI can branch).
- **Archive letter** (`board-ceremony-letter.slint` +
  `models.rs` fold): `CeremonyLetterModel` gains `undoable: bool` and
  `remote-restored: bool` (slint struct fields, defaulted false in the
  `disarmed` arm), set from
  `presentation::board_archive_recovery_facts()` in the
  `ArchiveCaption` fold arm. The slint caption text derives from
  `letter.undoable` (the old "this verb has no undo." tail is now
  false copy and dies). The R-3 `undo-offered` flag keeps its meaning
  (no undo affordance inside the strip) and stays `false` — the
  existing `us1_s2_archive_caption_carries_rearchive_escape_fact`
  journey passes unchanged.
- **Caption tests** (the §6-nominated two, new file
  `crates/taskboard-ui-slint/src/actions_tests.rs`, wired in
  `lib.rs` under `#[cfg(test)]`):
  - `us3_s1_board_delete_caption_facts`: asserts the delete facts are
    `{ undoable: true, remote_restored: false }` and that the caption
    phrase-table output for the armed strip is the recovery-fact
    selection (equality of the fn's own output for the same facts is
    a tautology, so the assertion is the typed facts plus a
    structural fact: the caption is non-empty and differs from the
    no-undo shape — implemented as: the facts fold's typed fields).
  - `us3_s2_board_archive_caption_fact`: asserts the archive facts'
    `undoable == true` (the "not undoable" claim is gone) via the
    same typed fold.
- **Journey-side caption oracle**: `us2_s1_delete_arm_renders_consent_with_facts`
  asserts `get_board_delete_undoable()` / `!get_board_delete_remote_restored()`
  (typed properties, never the caption string).
- **Remaining fenced verbs over-broad copy check** (stage-3 focus c):
  BoardReset/BoardReconcile captions keep their "not undoable" copy
  verbatim (they are still `BoardCeremony`-fenced); BoardDelete's
  action-registry `description` and BoardArchive's description gain
  the corrected undoability wording (the r1-erratum caption law —
  descriptions are the registry's typed-fact carriers).

### D2 — The redo re-arm (US-2/S5, W-7): presentation-side arming off a
new typed `UndoView` fact

**The problem**: the UI's command lane is fire-and-forget; the engine's
`RedoConfirmationRequired` refusal never reaches the UI, and
`AppState` publishes no fact identifying the redo target. The UI
therefore cannot learn that a redo needs consent by dispatching and
observing. The UX plan's W-7 seam column names `UndoView rows
(AppState)` as the seam — the fact must ride the published projection.

**The fix (the one domain delta, recorded here on purpose)**:
`UndoView` gains one typed field:

```rust
/// The OD-3 re-arm fact (wave-1 chunk 3): the redo target — the head's
/// greatest child, the same selection a bare `Redo` replans — is a
/// `DeleteBoard` entry over this board, so the consent ceremony must
/// re-arm before the redo dispatches. `None` = the redo target is not
/// a delete (the redo dispatches plainly). Memory-only, derived at
/// every publish like the rest of the view; never persisted.
pub redo_delete_board: Option<BoardId>,
```

derived in `UndoView::derive` (and the per-board `derive_scoped`) from
the journal: the same greatest-`(created_at, id)` child selection
`Redo`/`RedoOnBoard` use, mapped `Some(board)` iff that entry's stored
command is `DeleteBoard { board }`. `UndoView` is memory-only,
`Serialize`-only, never persisted — additive, no serde-compat surface.
This is squarely "the engine change the surfaces need to route"
(dispatch non-goal wording): without it the journey step is
unimplementable at the UI layer; everything else (the gate itself, the
both-exits semantics) landed in chunk 2. Pinned by a domain test
(`the_undo_view_names_the_delete_redo_target` +
`the_undo_view_scoped_redo_delete_fact_follows_the_scope` in the
journal tests: exact `Some(board)`/`None` over a hand-built line).

**The arming path** (UI):

- New view-state flow variant
  `Flow::ConfirmBoardDeleteRedo { board: BoardId }` (UI-internal
  interaction state — not a new `StateCommand`, not a new `ActionId`:
  the non-goals hold). Grammar = the armed-delete shape it twins:
  - `begin_board_delete_redo(&AppState, board)`: armed-swap semantics
    — if the flow is already `ConfirmBoardDeleteRedo { board }` the
    second stroke COMMITS (click ≡ key, the shared grammar's repeat
    rule); otherwise it arms and dispatches nothing.
  - `commit_board_delete_redo()`: clears the flow, returns
    `[FlowOutcome::Command(StateCommand::Redo { consent: true }),
    FlowOutcome::RefreshNow]` — the strip's confirm exit dispatches
    the consented redo of the *stored* delete (chunk-2 plan's confirm
    exit verbatim; the pointer advances only when it commits).
  - `cancel_board_delete_redo()`: clears the flow, `RefreshNow`
    only — nothing dispatched, the redo entry stays on the stack.
  - Escape/foreign-settle path: the `cancel_board_archive` twin at
    view_state 4470 gains the variant; reconcile disarms when the
    armed board dies (the `ConfirmDelete(Board)` reconcile twin).
- **The intercept**: `Adapter::route` (`src/adapter/sync.rs`), after
  the selection intercept and before the ctx build — `id ==
  ActionId::AppRedo && let Some(board) = self.state.load().undo
  .redo_delete_board` → `begin_board_delete_redo(&state, board)` +
  `apply_outcomes` + `finish_mutation`, return. Both AppRedo entries
  (keyboard reflex and both branch-picker redo rows, which route
  through `Adapter::route`) are covered by construction. A dead
  armed-board fall-through: if the fact's board is no longer live at
  arm time (an aged/foreign race), the begin returns no outcomes and
  the dispatch falls through to the plain `Redo { consent: false }`
  (the engine refuses typed — the same inert posture as today).
  Recorded residual: between arm and confirm a foreign publish can
  change the greatest child — the confirm dispatches `Redo` (the
  head's *current* greatest child), the same selection race a bare
  AppRedo always had; the engine's own gate re-arms again if the
  (new) target is a delete. Accepted, noted on the flow variant.
- **The strip mount**: the models pass's
  `set_board_delete_armed` widens to
  `matches!(flow, ConfirmDelete(DeleteTarget::Board(_)) |
  ConfirmBoardDeleteRedo { .. })` — the SAME strip (OD-3: the same
  ceremony, same caption facts, same Confirm/Cancel pair). The
  confirm seam (`on_board_delete_strip_confirmed` →
  `route(ActionId::BoardDelete)` → the `UiEffect::BoardDelete` arm →
  `view_state.delete_board`) gains the flow-kind split:
  `delete_board` sees `ConfirmBoardDeleteRedo` armed → commits the
  redo (dispatch `Redo { consent: true }`), never the forward
  `DeleteBoard`. The cancel seam's `cancel_confirm_delete` matcher
  widens to disarm both variants.
- **Kiosk**: no delta (R-1) — the intercept and strip behave exactly
  where the forward-delete strip behaves today; no new affordance.
- **Branch-picker `RedoTo` rows** keep `consent: false` dispatches:
  the engine refuses typed, nothing happens, the entry stays (the
  safe posture landed in chunk 2). Wiring the picker rows to a
  consent surface is picker-wave work (see backlog B1).

### D3 — CLI: the redo consent flag + the typed unbound-restore receipt

- **Flag**: `TasksCmd::Redo` gains `#[arg(long)] confirm: bool`
  (the forward `boards delete --confirm` ceremony's twin; the "zero
  flags" doc line is amended: the line has no *selectors*; the
  consent flag is the ceremony's carrier, never a selector).
  `JournalJump::To` gains the same flag so both spellings work
  (`tasks redo --confirm`, `tasks redo to <id> --confirm`). The
  dispatch arms at `commands/mod.rs` 2717–2732 thread the merged
  flag into `redo_on(app, consent)` / `redo_to_on(app, &id, consent)`,
  which dispatch `Redo { consent }` / `RedoTo { target, consent }`.
  The grammar-pinning tests that construct `TasksCmd::Redo` take the
  mechanical field update (a re-pin, not a weakening — the parse
  shapes they pin gain one defaulted flag).
- **Receipt**: `JournalReceipt` gains two serde-defaulted,
  skip-if-none fields — `restored_board: Option<uuid::Uuid>` and
  `restored_bound: Option<bool>` — set by
  `journal_receipt` from the `UndoneBoardRestored { board, bound }`
  outcome (OD-1: the receipt names the typed unbound-restore fact;
  `a53d8040`'s passthrough arms feed them). Old `--json` consumers
  see an unchanged shape when the fields are `None`.
- **CLI tests** (`cli_undo.rs`, house style — typed receipts,
  `matches!`/`error_kind()`, no text):
  - `u10_rename_undo_receipt_names_the_entry` (the wave-1 edit verbs'
    receipt: rename → undo → `JournalReceipt` entry-addressed, board
    title restored — terminal state, not text).
  - `u11_delete_undo_receipt_carries_the_restore_facts` (delete with
    confirm → undo → receipt carries `restored_board == Some(id)` and
    `restored_bound == Some(true)` pre-push; a pushed variant asserts
    `Some(false)` — the unbound posture, seeded by a
    `--confirm` delete + a standalone-core push lane… implemented per
    the u09 seeding idiom; if the standalone core cannot reach the
    pushed state hermetically, the pre-push facts + the engine-side
    typed outcome test (chunk 2) carry the pin and the pushed-leg
    receipt test is asserted from the outcome's `bound: false` at the
    `undo_on` unit seam — decision left to the red/green loop, the
    typed facts themselves are the contract).
  - `u12_redo_of_an_undone_delete_refuses_the_consent_gate`
    (`redo` without `--confirm` →
    `matches!(err, CommandError::RedoConfirmationRequired { .. })`;
    board still live; entry still on the stack — the cancel exit).
  - `u13_redo_confirm_redeletes_and_advances` (`redo --confirm` →
    `Redone` receipt; board tombstoned again — terminal state).

### D4 — Journey fixtures: the fake engine grows board-verb continuity

`tests/support/fake_engine.rs` (fixture continuity, never oracle —
its own contract line):

- New ledger faces: `RenamedBoard { id, before }`,
  `RecoloredBoard { id, before }`, `ArchivedBoard { id, before }`,
  `DeletedBoard(subtree)` (board row + live stacks + tasks + labels,
  cloned verbatim at tombstone time) + a `pushed: bool` flag on the
  delete face and a `pub fn mark_last_delete_pushed(&mut self)` test
  seam (simulates the push boundary: the delete ops went out, the R9c
  binding-clear law ran — so the undo restores unbound, OD-1).
- `settle` applies: `RenameBoard`/`SetBoardColor`/`SetBoardArchived`
  (stamp the field, push the face), `DeleteBoard { board }`
  (tombstone the subtree verbatim, push the face, mirror the real
  cascade's tombstone shape — no wire intents in the fake),
  `Undo` (pop the newest face, apply its inverse), `Redo { consent }`
  (replay the stored forward verb — the fake replays the last popped
  face's forward command; the consent gate itself is the engine's, the
  fake just applies).
- Undo-view continuity: after each board-verb mutation/undo/redo the
  fake maintains the `state.undo` view fields the journeys read
  (`can_undo`/`can_redo`/`redo_delete_board`, and — for the delete
  undo/redo legs — the view rows stay as the fixture seeded them;
  labels are never oracles). This is the fake ≡ engine shape for the
  new derived field, exactly as the ledger comment scopes it.
- The delete journeys run on `fixture::two_board_state()` (deleting
  the fixture's only board would leave the UI board-less — the second
  board keeps the board view mounted).

### D5 — Journey catalogue (the ten gated rows; file
`crates/taskboard-ui-slint/tests/journeys/board_verb_undo_journeys.rs`,
registered in `tests/journeys.rs` + `tests/journey_suites.rs`)

| Test | W row | Asserts (typed only) |
|---|---|---|
| `us1_s1_board_verb_commit_offers_undo` | W-3 | rename via the real dispatch path; `snapshot().undo.can_undo` true; the routed command is the exact `RenameBoard` |
| `us1_s2_board_rename_undo_restores_field` | W-3 | rename → `AppUndo` → the board row's title equals its pre-verb value in the presented model |
| `us1_s3_board_verb_redo_replays` | W-4 | rename → undo → `AppRedo` → the title equals the renamed value; the drained log holds `Undo` then `Redo { consent: false }` |
| `us2_s1_delete_arm_renders_consent_with_facts` | W-1 | `BoardDelete` arms: `get_board_delete_armed()` true, `get_board_delete_undoable()` true, `!get_board_delete_remote_restored()`; nothing dispatched |
| `us2_s2_board_delete_commit_queues_intent` | W-5 | the strip's Confirm routes exactly one `DeleteBoard { board }`; the fake tombstones (terminal: board not live) |
| `us2_s3_board_delete_undo_restores_subtree` | W-5 | delete → `AppUndo` → board live again with its stacks/tasks counts back (fixture equality on counts, not identity snapshots) |
| `us2_s4_pushed_delete_undo_restores_unbound` | W-6 | delete → `mark_last_delete_pushed` → undo → board live AND `board.remote.is_none()` (the unbound posture, OD-1) |
| `us2_s5_redo_of_delete_re_arms_confirm` | W-7 | delete → undo → `AppRedo`: NO command drains, the strip is armed (typed), Confirm routes exactly `Redo { consent: true }`, settle re-tombstones the board (the pointer advanced — `can_redo` false after) |
| `us2_s5_redo_cancelled_delete_stays_on_stack` | W-7 | delete → undo → `AppRedo` (armed) → Cancel: nothing drained, `snapshot().undo.can_redo` still true, board still live |

Plus the two caption unit tests (D1) in `src/actions_tests.rs` — the
gate's ten MISSING tokens resolve against the journey file's nine fn
names (US-2/S5 rows share a token; both fns credit it) and the two
`actions_tests.rs` names (US-3/S1, US-3/S2).

### D6 — Docs

- `CHANGELOG.md` `## [Unreleased]` → `### Added`: one entry — the four
  board verbs are undoable (rename/color/archive mechanical inverses;
  delete as a full local subtree restore with the pre-push retraction /
  post-push unbound-restore postures), the redo of an undone delete
  re-arms the `BoardDelete` consent (CLI `--confirm`), captions state
  the recovery facts (#357, #980).
- `docs/architecture.org`: the undo/ADR-0019 line the design names —
  one sentence in the existing undo/ADRs prose recording that wave-1
  board verbs (`RenameBoard`/`SetBoardColor`/`SetBoardArchived`/
  `DeleteBoard`) classify `journaled_pre_images` with the OD-3
  consent re-arm on delete-redo and the OD-4 caption facts; the six
  remaining board ceremonies stay `NotUndoable(BoardCeremony)`.

### D7 — Non-goals held

No new `ActionId`, no new `StateCommand` (the `Redo` consent flag is
chunk 2's landed amendment), no kiosk affordance (R-1), no per-board
undo row (R-2), no consent-strip undo affordance (R-3 — the
`undo-offered` flag stays `false` on every letter), no remote
resurrection (#1618), no retention knob, no caption copy for the six
still-fenced verbs beyond keeping their existing copy verbatim, no
touching `labels-overlay.slint`/`colour-pickers.slint`.

## 2. TDD order (red → green per named test; every commit standalone)

1. **Domain leg** (the only domain diff, D2): red
   `the_undo_view_names_the_delete_redo_target` (+ scoped twin) →
   green `UndoView::derive`/`derive_scoped` + field. Commit
   `feat(undo): the published undo view names the delete redo target (#357)`.
2. **Captions** (D1): red `us3_s1_board_delete_caption_facts` /
   `us3_s2_board_archive_caption_fact` (new `actions_tests.rs`) →
   green presentation fns + fold arms + slint text + registry
   descriptions. Regen affected goldens (`TASKBOARD_REGEN_GOLDENS=1`,
   second `--no-fail-fast` pass, LOOK at each changed image) — the
   armed-strip goldens change because the caption text changed (OD-4).
   Commit `feat(ui): the board consent captions state the recovery facts (OD-4) (#357)`.
3. **Journey tests US-1** (D4 fake faces + D5 rows 1–3) → green.
   Commit `test(ui): the board-edit verb undo journeys (US-1) (#357)`.
4. **Journey tests US-2 S1–S4** (delete strip typed facts + delete/
   undo/undo-pushed legs) → green. Commit
   `test(ui): the board delete undo journeys (US-2/S1–S4) (#357)`.
5. **Redo re-arm** (D2 UI: flow variant, intercept, strip split) with
   `us2_s5_redo_of_delete_re_arms_confirm` +
   `us2_s5_redo_cancelled_delete_stays_on_stack` red → green. Commit
   `feat(ui): the delete redo re-arms the consent strip (OD-3) (#357)`.
6. **CLI** (D3): red u10–u13 → green flag + receipt fields. Commit
   `feat(cli): the redo consent flag and the restore-fact receipt (#357)`.
7. **Docs** (D6). Commit `docs: board-verb undo wave 1 in the changelog and architecture (#357)`.

(Commits may merge when a step is too thin to stand alone, but each
landed commit builds and passes its own tests — rebase-merge hygiene.)

## 3. Gates & self-checks

- `scripts/ux-coverage.sh
  .artifacts/plans/2026-11-28-board-verb-undo-wave1-ux-journey-plan.md
  --gate` — must exit 0 (all ten step rows FOUND).
- Fast gate: `scripts/run-quality-gates.sh cargo nextest run
  --workspace`, background + poll; flock deferral on contention
  (commit first, report the holder). Targeted runs and builds through
  `scripts/memory-gate.sh`.
- Walkthrough protocol self-check (docs/ux_planning.org) over US-1 and
  US-2 (the P1 stories) — four questions per step, evidence recorded
  in the final report; MINOR findings become backlog issues.
- Not run (dispatcher owns): the full §10 suite, `cargo llvm-cov`,
  `cargo mutants`.

## 4. Backlog candidates (file only if they materialize)

- B1: the branch-picker `RedoTo` rows dispatch `consent: false` and
  rely on the engine's typed refusal — wiring the picker's delete rows
  to the re-arm strip is picker-wave work (#353 family).
- B2 (if the red/green loop confirms): a hermetic pushed-state CLI
  seeding seam for receipt tests.

## 5. Risks

- The strip's confirm seam routes through `route(ActionId::
  BoardDelete)` — the flow-kind split must live in `delete_board`
  (the view-state arm), not the seam, so the invoking verb's repeat
  stroke and the strip's Confirm stay one grammar (click ≡ key).
- Goldens: only armed-strip renders may change; any other golden
  delta is a bug to diagnose, never a regen.
- The `TasksCmd::Redo` grammar tests at `commands/mod.rs` 1722/1732/
  3236 pin parse shapes — mechanical field additions only.
