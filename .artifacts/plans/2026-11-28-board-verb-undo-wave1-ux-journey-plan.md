# Board-verb undo wave 1 UX Journey Plan — undo for board rename/color/archive/delete

<!--
Copied from .artifacts/templates/ux-journey-plan.md; the guidance
comment stays per the template law.
-->

# Board-verb undo wave 1 UX Journey Plan — undo for board rename/color/archive/delete

- **Date**: 2026-11-28
- **Kind**: UX journey plan — user stories, journeys, flows, wiring
  contract for undo of the wave-1 board verbs (`RenameBoard`,
  `SetBoardColor`, `SetBoardArchived`, `DeleteBoard`). No
  implementation decisions beyond the command contract.
- **Origin**: design report
  `.artifacts/reports/2026-11-28-board-verb-undo-wave1-design-report.md`
  (§2 scope, §4 operator decisions OD-1…OD-4); issues #357 + #980;
  operator ruling 2026-11-28 (option (a) — schedule).
- **Status**: ACCEPTED by the operator, 2026-11-28 — rulings OD-1
  (a), OD-2 (a), OD-3 (redo of an undone delete RE-ARMS the confirm;
  overrules the report's original no-re-arm recommendation), OD-4
  (yes), OD-5 (confirmed). Dispatch may chunk from it.
- **Surfaces touched**: global undo toast rows (UndoView-driven),
  board ceremony consent strips' captions (BoardDelete, BoardArchive),
  CLI/REPL `undo`/`redo` receipts (typed, already generic).
- **Platform scope**: desktop / kiosk — the v1 undo posture is global
  (`AppUndo`/`AppRedo` + toast); wave 1 adds no kiosk-specific
  affordance (R-1) and changes no platform split.

## 1. Scope & goals

The user can now undo — with the existing global undo reflex, toast
and CLI verbs — four board verbs that previously refused with
`board-ceremony`:

- rename / recolor / archive a board (mechanical inverses), and
- delete a board (full local subtree restore: board, stacks, tasks,
  labels, reminder rules).

For a delete whose push already ran, undo restores the board **as a
local, unbound board**; the remote Deck board is never resurrected by
the undo (design OD-1) and the receipt names that fact.

Non-goals (each homed): undo of `CreateBoard`/`Bind`/`Rebind`/
`Reset`/`Unbind`/`Reconcile` (stay `board-ceremony`-fenced — design
§2.3, home #357); remote-side trash integration (no API — design §7);
recreating a server-side Deck board and pushing the restored content
into it after a pushed delete (design §7, tracked as #1618); retention
configuration (design §3).

## 2. Capability × surface matrix

| Capability | Board | TaskDetail | Today | Review | Settings | Capture | CLI |
|---|---|---|---|---|---|---|---|
| board.rename + undo | D (toast) | — | — | — | — | — | E (`undo`) |
| board.set-color + undo | D (toast) | — | — | — | — | — | E (`undo`) |
| board.archive + undo | D (toast) | — | — | — | — | — | E (`undo`) |
| board.delete + undo | D (toast) | — | — | — | — | — | E (`undo`) |
| board.delete-remote-fact (receipt names unbound restore) | D (toast) | — | — | — | — | — | E (`undo --json`) |

**Rulings** (every deliberate absence):

| ID | Ruling | Reason | Home |
|---|---|---|---|
| R-1 | No kiosk-specific undo affordance; kiosk inherits the existing global undo reflex and toast unchanged | Wave 1 widens which verbs are undoable, not where undo lives; the v1 undo posture is already global on both platforms | this plan (design §1) |
| R-2 | No per-board undo row in the board strip; undo stays a global reflex | Per-board line scoping (#355) is a separate scheduled wave; board entries already carry the `board` tag for it | #355 |
| R-3 | No undo affordance inside the consent strip; the toast after commit is the affordance | The confirmations stay the first line of defense (design §1.5); arming undo inside the ceremony would blur the two defenses | this plan |

## 3. User stories

### US-1 — Undo a board rename, recolor or archive

- **Story**: As a desktop user I want to undo a board rename, color
  change or archive toggle with the usual undo reflex so that a
  mis-click on a board verb is as cheap to retract as a task edit.
- **Platforms**: both (same global posture; R-1)
- **Entry points**: global undo keyboard reflex / menu row
  (`ActionId::AppUndo`), command palette, CLI `taskboard undo` /
  REPL `undo`
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given a rename/recolor/archive commit When undo Then the
    board row's affected field equals its pre-verb value and a toast
    row names the undone board verb — verified by journey test.
  - AC-2: Given a third-party edit newer than the verb on the same
    field When undo Then the engine refuses with the typed watermark
    refusal and the toast names it — verified by seam test.

### US-2 — Undo a board delete

- **Story**: As a desktop user I want to undo a confirmed board
  delete so that an accidental catastrophe (including one already
  pushed while offline) does not lose the board's whole subtree.
- **Platforms**: both (R-1)
- **Entry points**: `ActionId::AppUndo` toast row after the delete
  confirm, branch picker (#353 surface), CLI `taskboard undo` /
  REPL `undo`
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given a committed delete (pre-push) When undo Then the
    board and its stacks/tasks/labels are live again with their
    pre-delete values, its reminder rules exist again, and the
    queued remote delete op is retracted — verified by fold test.
  - AC-2: Given a committed delete whose push already ran When undo
    Then the subtree restores locally, the board is present and
    unbound, and the receipt carries the typed unbound-restore fact —
    verified by fold test.
  - AC-3: Given the delete entry aged out of the journal When undo
    Then the typed `nothing-to-undo` refusal surfaces — verified by
    seam test.
  - AC-4: Given an undone delete When redo Then the delete confirm
    ceremony re-arms (OD-3, as ruled); confirming re-runs the delete
    cascade and the redo pointer advances, while cancelling dispatches
    nothing and leaves the redo entry on the stack — verified by
    journey + seam tests.

### US-3 — Consent copy states the new recovery facts

- **Story**: When I arm the delete or archive confirm I want the
  caption to state the typed recovery facts so that consent is
  informed about what undo can and cannot restore (design OD-4).
- **Platforms**: desktop (ceremony strips are desktop posture)
- **Entry points**: `ActionId::BoardDelete` arm, `ActionId::BoardArchive` arm
- **Priority**: P2
- **Acceptance**:
  - AC-1: Given the armed delete strip When rendered Then the
    caption carries the undoability fact and the remote
    non-restoration fact as typed fields — verified by presentation
    test (enum/flag, never label text).

## 4. Journey specs

### US-1 — undo a board rename/recolor/archive

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-1/S1 | Board strip context-menu / CLI | commits a rename (or recolor / archive) | `StateCommand::RenameBoard` (etc.) | commit + toast row; undo line head is the board verb | typed command refusal (absent board) names itself |
| US-1/S2 | Global undo reflex / CLI `undo` | invokes undo | `StateCommand::Undo` | same-verb inverse planned from the entry's `PreImages`; board field restored; `Undone` outcome + toast | watermark refusal → typed outcome in toast/CLI, state unchanged |
| US-1/S3 | Global redo reflex | invokes redo | `StateCommand::Redo` | replays the verb (fresh clocks) | watermark refusal → typed outcome |

### US-2 — undo a board delete

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-2/S1 | Board strip → `ActionId::BoardDelete` | arms the confirm | — display only | consent strip with pre-counts and recovery-fact caption (US-3/S1) | disarm escapes; nothing dispatched |
| US-2/S2 | Consent strip Confirm | commits the delete | `StateCommand::DeleteBoard` | cascade tombstones locally, one wire intent queued; toast row offers undo | typed refusals (absent board) |
| US-2/S3 | Toast undo row / CLI `undo` (entry not pushed) | invokes undo | `StateCommand::Undo` | composite restore: board+stacks+tasks+labels live with pre-delete values, rules resurrected; queued delete op retracted; flush re-queued | watermark refusal → typed, state unchanged |
| US-2/S4 | Toast undo row / CLI `undo` (entry pushed) | invokes undo | `StateCommand::Undo` | subtree restores locally; board present and **unbound**; receipt carries the unbound-restore fact | same typed watermark refusal |
| US-2/S5 | Global redo reflex → re-armed delete consent strip | invokes redo | `StateCommand::Redo` | the `BoardDelete` confirm strip **re-arms** (OD-3, as ruled — the redo never re-deletes on its own) and names the armed board; confirm routes `RedoConsent::ForEntry(entry)` pinned to the published redo target → cascade re-runs, redo branch adopted; cancel → nothing dispatched, redo entry stays on the stack | cancel exit = escape, state unchanged; stale head (moved before confirm) → typed `RedoTargetMismatch` refusal, neither board deleted; stale publish → reconcile disarms |

### US-3 — consent copy facts

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-3/S1 | Armed delete strip caption | reads recovery facts | — display only | caption renders typed undoability + remote-non-restoration fields | — display only |
| US-3/S2 | Armed archive strip caption | reads recovery fact | — display only | caption no longer claims not-undoable | — display only |

## 5. Interaction flows

```mermaid
flowchart LR
  US2_S1[arm delete] --> US2_S2[confirm commit]
  US2_S2 --> US2_S3[undo pre-push]
  US2_S2 --> US2_S4[undo post-push]
  US2_S3 --> US2_S5[redo re-arms confirm]
  US2_S5 -->|confirm| US2_S5a[re-delete, redo adopted]
  US2_S5 -->|cancel| US2_S5b[nothing dispatched, entry stays on stack]
  US2_S4 --> R[board live, unbound]
  US2_S1 -->|disarm| X[escape, nothing dispatched]
```

US-1 is a linear reflex: commit → undo → (redo); no overlay.

## 6. Wiring inventory

| ID | Surface file | Widget | Callback | Adapter seam | ActionId | Commands | Row addressing | Journey steps | Test |
|---|---|---|---|---|---|---|---|---|---|
| W-1 | crates/taskboard-ui-slint/src/actions.rs | BoardDelete action entry | — (caption only) | ActionEntry::description | ActionId::BoardDelete | StateCommand::DeleteBoard | n/a — display-only caption delta | US-2/S1, US-3/S1 | crates/taskboard-ui-slint/src/actions_tests.rs::us3_s1_board_delete_caption_facts; crates/taskboard-ui-slint/tests/journeys/board_verb_undo_journeys.rs::us2_s1_delete_arm_renders_consent_with_facts |
| W-2 | crates/taskboard-ui-slint/src/actions.rs | BoardArchive action entry | — (caption only) | ActionEntry::description | ActionId::BoardArchive | StateCommand::SetBoardArchived | n/a — display-only caption delta | US-3/S2 | crates/taskboard-ui-slint/src/actions_tests.rs::us3_s2_board_archive_caption_fact |
| W-3 | crates/taskboard-ui-slint/src/level_state.rs | undo toast row source | — | UndoView rows (AppState) | ActionId::AppUndo | StateCommand::Undo | n/a — rows already generic | US-1/S1, US-1/S2 | crates/taskboard-ui-slint/tests/journeys/board_verb_undo_journeys.rs::us1_s1_board_verb_commit_offers_undo; crates/taskboard-ui-slint/tests/journeys/board_verb_undo_journeys.rs::us1_s2_board_rename_undo_restores_field |
| W-4 | crates/taskboard-ui-slint/src/level_state.rs | undo toast row (redo leg) | — | UndoView rows (AppState) | ActionId::AppRedo | StateCommand::Redo | n/a — rows already generic | US-1/S3 | crates/taskboard-ui-slint/tests/journeys/board_verb_undo_journeys.rs::us1_s3_board_verb_redo_replays |
| W-5 | crates/taskboard-ui-slint/src/level_state.rs | delete-undo toast row | — | UndoView rows (AppState) | ActionId::AppUndo | StateCommand::Undo | n/a — rows already generic | US-2/S2, US-2/S3 | crates/taskboard-ui-slint/tests/journeys/board_verb_undo_journeys.rs::us2_s2_board_delete_commit_queues_intent; crates/taskboard-ui-slint/tests/journeys/board_verb_undo_journeys.rs::us2_s3_board_delete_undo_restores_subtree |
| W-6 | crates/taskboard-ui-slint/src/level_state.rs | pushed-delete undo receipt | — | UndoView rows (AppState) | ActionId::AppUndo | StateCommand::Undo | n/a — rows already generic | US-2/S4 | crates/taskboard-ui-slint/tests/journeys/board_verb_undo_journeys.rs::us2_s4_pushed_delete_undo_restores_unbound |
| W-7 | crates/taskboard-ui-slint/src/level_state.rs | redo-of-delete toast row → re-armed consent strip | — | UndoView rows (AppState) | ActionId::AppRedo | StateCommand::Redo | n/a — rows already generic | US-2/S5 | crates/taskboard-ui-slint/tests/journeys/board_verb_undo_journeys.rs::us2_s5_redo_of_delete_re_arms_confirm; crates/taskboard-ui-slint/tests/journeys/board_verb_undo_journeys.rs::us2_s5_redo_cancelled_delete_stays_on_stack; crates/taskboard-ui-slint/tests/journeys/board_verb_undo_journeys.rs::us2_s5_redo_consent_pins_target_and_refuses_stale_head |

W-3…W-7 change nothing structurally: the toast already renders
UndoView-driven rows; the delta is that board-verb heads now classify
as undoable, so the rows appear. They are inventoried because they
are the affordances the journeys depend on.

## 7. Command-contract delta

| Kind | Name | Payload sketch | Journeys |
|---|---|---|---|
| StateCommand | (none new) | the inverses synthesize existing verbs: `RenameBoard`/`SetBoardColor`/`SetBoardArchived` verbatim, `DeleteBoard`'s restore is an engine-side composite batch, never a new command | US-1/S2-S3, US-2/S3-S5 |
| (changed classification) | `UndoFacts` for the four verbs | `NotUndoable(BoardCeremony)` → `PreImages` (engine-internal; no UI contract change) | US-1, US-2 |

## 8. Verification plan

- **Journey tests** (step-ID-named, per-plan evidence file
  `crates/taskboard-ui-slint/tests/journeys/board_verb_undo_journeys.rs`):
  `us1_s1_board_verb_commit_offers_undo`,
  `us1_s2_board_rename_undo_restores_field`,
  `us1_s3_board_verb_redo_replays`,
  `us2_s1_delete_arm_renders_consent_with_facts`,
  `us2_s2_board_delete_commit_queues_intent`,
  `us2_s3_board_delete_undo_restores_subtree`,
  `us2_s4_pushed_delete_undo_restores_unbound`,
  `us2_s5_redo_of_delete_re_arms_confirm`,
  `us2_s5_redo_cancelled_delete_stays_on_stack`,
  `us2_s5_redo_consent_pins_target_and_refuses_stale_head` — W-3…W-7.
- **Seam tests**: `us2_s4_unbound_restore_receipt` (typed receipt
  fact), `us2_s5_redo_re_arms_the_ceremony` (confirm exit re-deletes
  and advances the redo pointer; cancel exit dispatches nothing and
  leaves the entry on the stack),
  `us1_s2_watermark_refusal` — domain/state level, exact-command
  assertions.
- **Fold/presentation tests**: `us3_s1_board_delete_caption_facts`,
  `us3_s2_board_archive_caption_fact` — typed fields/flags, never
  label text.
- **Kiosk gates**: none new (R-1); kiosk renders the same global undo
  rows as today.
- **Manual**: the post-push delete-undo on a real bound board (the
  unbound-restore posture is a remote-interaction judgement a human
  reviews at stage 3 walkthrough).

## 9. Definition of done

- [ ] `scripts/ux-coverage.sh <this file> --gate` exits 0
- [ ] Every P1 story's journey completes end-to-end including escapes
- [ ] Walkthrough protocol executed at stage 3; findings resolved or homed
- [ ] All matrix absences carry rulings; census updated
- [ ] Non-goals filed as backlog issues
