# Board-verb undo follow-up plan — consent target pinning & CLI `--confirm` rejection (2026-12-01, issues #1659, #1660)

Branch `fix/undo-redo-consent-target`, one PR, one commit per issue (plus this
plan commit). Follow-up to wave 1 chunk 3 (PR #1661) on top of the accepted
design report `.artifacts/reports/2026-11-28-board-verb-undo-wave1-design-report.md`
(§2.2, OD-3) and UX journey plan
`.artifacts/plans/2026-11-28-board-verb-undo-wave1-ux-journey-plan.md` (US-2/S5).
Merge is held for operator go-ahead because the chunk changes what the CLI
accepts (`tasks undo to <id> --confirm` rejected), replaces the unreleased
`UndoView.redo_delete_board` read-surface field with `UndoView.redo_delete`, and
tightens the engine's redo-consent contract.

Out of scope: #1657 (branch-picker redo rows bypass re-arm — needs design),
#1718 (archive caption helper test-only wiring).

## #1659 — Pin and name the redo-armed consent strip's target

### Root cause

1. **Consent-identity race (cross-lane):** `UndoView.redo_delete_board: Option<BoardId>`
   published only the board id, and `StateCommand::Redo { consent: bool }` carried
   an entry-unpinned boolean. If another lane (e.g. CLI `tasks redo` or an edit +
   undo) moved the redo head between arming `Flow::ConfirmBoardDeleteRedo` and
   clicking Confirm, `Redo { consent: true }` replanned whatever entry then sat at
   the redo head — potentially re-deleting a different board or applying an
   unrelated entry the user never consented to.
2. **Stale-strip reconcile gap:** `ViewState::reconcile` disarmed
   `Flow::ConfirmBoardDeleteRedo` only on board death, even though its doc comment
   claimed the flow lives only while the redo target remains the head's greatest
   child.
3. **Recognition wrinkle:** `board_delete_caption` always said "Deletes this
   board …", even when the redo strip remained mounted while the user viewed a
   different board.

### Design

1. **Domain published fact (`crates/taskboard-domain/src/journal.rs`):**
   - Introduce `pub struct RedoDeleteTarget { pub entry: JournalId, pub board: BoardId }`
     (`Debug, Clone, Copy, PartialEq, Eq, Serialize`, re-exported from `lib.rs`).
   - Replace `UndoView.redo_delete_board: Option<BoardId>` with
     `UndoView.redo_delete: Option<RedoDeleteTarget>` — a single atomic `Option`
     so `(Some(board), None)` / `(None, Some(entry))` are unrepresentable
     (AGENTS §2 A1 policy). Derived identically in `UndoView::derive` (global) and
     `UndoView::derive_for_board` (board-scoped). Memory-only, `Serialize`-only,
     never persisted, never on the sync wire.
   - Read-surface impact: changes the unreleased `UndoView` JSON field on
     `tasks history --json` from `redo_delete_board` to `redo_delete`
     (`null | { "entry": "<uuid>", "board": "<uuid>" }`) and updates the 51
     published-tail `insta` snapshots by 1 line each (`-redo_delete_board: ~` →
     `+redo_delete: ~`). Documented under "Wire-visible additions" in the PR.
2. **Domain consent carrier & refusal (`messages.rs`, `command.rs`, `undo.rs`):**
   - Introduce `pub enum RedoConsent { #[default] None, Confirmed, ForEntry(JournalId) }`
     (`Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize`,
     re-exported from `lib.rs`) with `pub fn permits(self, entry: JournalId) -> bool`.
     Replaces `consent: bool` on `StateCommand::Redo`, `StateCommand::RedoOnBoard`,
     and `StateCommand::RedoTo` (with `#[serde(default)]`; these commands are
     engine-routed, never persisted, and never on the sync wire).
   - Introduce `CommandError::RedoTargetMismatch { expected: JournalId, actual: Option<JournalId> }`.
     In `crates/taskboard-app/src/commands/mod.rs` `domain_error_kind`, map
     `D::TargetNotInLine | D::RedoTargetMismatch { .. } => "target-not-in-line"` —
     zero new ADR-0019 CLI error kinds (and the CLI never emits `ForEntry`).
   - In `plan_redo` (`undo.rs`): resolve the greatest in-scope child `target: Option<&JournalEntry>`.
     When `consent` is `RedoConsent::ForEntry(expected)`, if
     `target.map(|e| e.id) != Some(expected)`, return
     `Err(CommandError::RedoTargetMismatch { expected, actual: target.map(|e| e.id) })`
     before replanning anything (covers a different `DeleteBoard`, a non-delete
     entry, or an exhausted/empty redo line). When `consent` is `None` or
     `Confirmed`, keep the exact `nothing_to_redo(scope)` behavior.
   - In `plan_redo_of_entry`: keep the OD-3 gate using `!consent.permits(target.id)`.
3. **UI flow, reconcile & caption (`crates/taskboard-ui-slint`):**
   - `Flow::ConfirmBoardDeleteRedo { entry: JournalId, board: BoardId }`.
   - `adapter/sync.rs` reads `self.state.load().undo.redo_delete` and arms via
     `begin_board_delete_redo(&state, target)`.
   - `view_state.rs`:
     - `begin_board_delete_redo` commits on repeat only when the armed
       `(entry, board)` matches `target`; otherwise re-arms over the new `target`.
     - `commit_board_delete_redo` dispatches
       `StateCommand::Redo { consent: RedoConsent::ForEntry(entry) }`.
     - `reconcile` disarms `Flow::ConfirmBoardDeleteRedo { entry, board }` when
       `!Self::board_live(state, board) || state.undo.redo_delete != Some(RedoDeleteTarget { entry, board })`
       (selection change still does not disarm).
   - `presentation.rs` + `models.rs`: add `board_delete_redo_caption(facts, board_title)`
     after `board_archive_caption` (preserving line numbers 601/613 in
     `scripts/mutation-accepted.txt`), and render it in `models.rs` whenever
     `Flow::ConfirmBoardDeleteRedo { board, .. }` is armed over a board with a
     non-empty title.
4. **Tests (TDD red→green, lowest layer + one journey test):**
   - `journal/tests.rs`: `UndoView::derive` & `derive_for_board` populate
     `redo_delete` with exact `(entry, board)`.
   - `undo/tests.rs`: `RedoConsent::ForEntry` succeeds on matching delete entry;
     refuses `RedoTargetMismatch` when head moved to another `DeleteBoard`, to a
     non-delete entry, or to no redo candidate; `RedoOnBoard` enforces scoped
     target pinning; `RedoTo` with `ForEntry` permits the named delete entry and
     refuses another delete entry with `RedoConfirmationRequired`.
   - `view_state.rs`: reconcile disarms `ConfirmBoardDeleteRedo` when
     `undo.redo_delete` changes and keeps it armed across a board selection change.
   - `actions_tests.rs`: presence check for `board_delete_redo_caption` (no text
     assertions).
   - `board_verb_undo_journeys.rs`: update `us2_s5_redo_of_delete_re_arms_confirm`
     to assert `RedoConsent::ForEntry(pinned.entry)`, and add
     `us2_s5_redo_consent_pins_target_and_refuses_stale_head` proving the strip
     passes the pinned target and refuses typed (`CommandError::RedoTargetMismatch`)
     without deleting either board when the redo head moved out-of-band.
   - Update `.artifacts/plans/2026-11-28-board-verb-undo-wave1-ux-journey-plan.md`
     (US-2/S5, W-7, §8) and verify `scripts/ux-coverage.sh <plan> --gate` exits 0.

## #1660 — Reject `--confirm` on `tasks undo to <id>` (and fix sibling silent-ignore)

### Root cause

1. `JournalJump::To { id: String, confirm: bool }` was shared between
   `TasksCmd::Undo` and `TasksCmd::Redo`, so `tasks undo to <id> --confirm`
   parsed and its dispatch arms (`JournalJump::To { id, .. }`) silently ignored
   `--confirm`.
2. Sibling defect found during inspection: `TasksCmd::Redo` also carried an
   outer `confirm: bool`, and its `mode: Some(JournalJump::To { id, confirm }), ..`
   dispatch arms (both CLI one-shot and REPL in `crates/taskboard-app/src/commands/mod.rs`)
   silently ignored the outer `confirm` when invoked as
   `tasks redo --confirm to <id>`.

### Design

1. Remove `confirm: bool` from `JournalJump::To` so `JournalJump::To { id: String }`
   carries only the target selector.
2. Mark `TasksCmd::Redo`'s `confirm: bool` with `#[arg(long, global = true)]`
   (propagates downward to `Redo`'s `to <id>` subcommand, never upward to `tasks`
   or sideways to `undo`).
   - `tasks undo to <id> --confirm`, `tasks undo --confirm`,
     `tasks undo --confirm to <id>`, and `tasks --confirm redo` are all rejected
     at the clap boundary with `ClapErrorKind::UnknownArgument`.
   - `tasks redo --confirm`, `tasks redo to <id> --confirm`, and
     `tasks redo --confirm to <id>` all parse cleanly with `confirm: true`.
3. Update both dispatch sites in `crates/taskboard-app/src/commands/mod.rs`
   (one-shot and REPL) to drop the `..` wildcard and pass `confirm` through
   uniformly to `redo_to` / `redo_to_on`.
4. Tests (`crates/taskboard-app/tests/cli/cli_undo.rs`, typed exit / clap
   `ErrorKind`, no text assertions): verify clap rejection of `--confirm` on all
   `undo` forms (and `tasks --confirm redo`), verify both `--confirm` placements
   on `redo to <id>`, and verify end-to-end REPL `tasks redo --confirm to <id>`
   re-deletes an undone board delete instead of silently ignoring `--confirm`.

## Verification & gates

- Targeted builds/tests routed through `scripts/memory-gate.sh`.
- Snapshot census over the 51 `crates/taskboard-state/tests/snapshots/` files.
- `scripts/ux-coverage.sh .artifacts/plans/2026-11-28-board-verb-undo-wave1-ux-journey-plan.md --gate`
  → exit 0, 0 UNNOMINATED.
- Fast gate: `scripts/run-quality-gates.sh cargo nextest run --workspace`
  (background + poll; flock deferral if contended).
- Pre-commit hooks run unbypassed on every commit; no `--no-verify`, no `--force`.
