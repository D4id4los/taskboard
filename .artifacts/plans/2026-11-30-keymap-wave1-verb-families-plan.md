# Keymap Wave 1 — Chunk 2 "verb families" Implementation Plan

- **Date**: 2026-11-30. **Kind**: stage-1 chunk plan (TDD-first) for
  dispatch chunk 2 of the keymap-consistency wave 1, branch
  `feat/keymap-wave1-verb-families`.
- **Origin (normative)**: the ACCEPTED design report
  `.artifacts/reports/2026-11-30-keymap-consistency-wave1-design-report.md`
  (D-1, D-2, D-7, D-8, D-9; the Wave-2 before/after tables), the
  ACCEPTED UX journey plan
  `.artifacts/plans/2026-11-30-keymap-consistency-wave1-ux-journey-plan.md`
  (US-33/34/37/38/39; W-1…W-4, W-7…W-9), the dispatch plan
  `2026-11-30-keymap-consistency-wave1-dispatch-plan.md` §1/§3, and
  chunk 1's landed precedent (PR #1685 + the review-findings commit
  `12b8556b`: strengthened journey fixtures, canonical spellings,
  SonarCloud dedup via shared `pub(crate)` journey helpers,
  golden-green per-commit structure).
- **Scope (operator-accepted 2026-11-30, "all the proposed
  bindings")**: D-1 toggle retirement + unification (#1625, #1626),
  D-2 history unification (#1638), D-7 detail delete rows (#1631),
  D-8 inbox chord (#1636), D-9 habit openers + subject-aware Today
  delete (#1632). Non-goals: D-5/D-10 (chunk 3), no unified history
  surface, no notification-surface changes, no new
  StateCommand/UiRequest/ActionId.
- **Precondition verified**: chunk 1 merged (origin/main `12b8556b`
  carries the D-3/D-4/D-6/#1635 rows); both artefacts carry ACCEPTED
  status.

## 1. Row-kind resolution design (the subject-aware spine)

The house precedents bind the shape: the shared `HabitEdit`/`TaskEdit`
Return row (presets.rs `HABIT_TODAY_ROWS`, the adapter resolves the
subject) and the R-8 `TaskMoveUp/Down` kind flip
(`adapter/sync.rs::route`, the Today-scoped block that flips the
shared stroke's id on `view_state.walk_subject()`). Chunk 2 is the
mirror direction: the card verbs bound to the TASK ids flip to their
HABIT twins under a habit walk landing at Today.

**One flip site** in `Adapter::route` (`sync.rs`), immediately before
the R-8 move-pair flip and the one-shot minting block:

```text
Today view, not kiosk, walk_subject() == Habit(habit):
    TaskTrackToggle   -> HabitTrackToggle   (the mint at the
        `HabitLog | HabitSkip | HabitTrackToggle` arm then arms
        habit_target; the dispatch-time state half answers about it)
    TaskTrackEntries  -> HabitHistory       (the HabitHistoryOpen
        arm resolves the subject via habit_edit_subject(), which
        already unions focused_habit / menu subject / walk cursor)
    TaskDelete        -> HabitRemove        (the HabitRemoveArm arm
        resolves via habit_edit_subject() — see 1.1)
```

- **D-KS1 self-healing**: the flip reads `walk_subject()` per
  keystroke — nothing is stored between keystrokes.
- **Task path byte-identical**: a task walk landing (or no landing)
  never enters the flip arms; `TaskTrackToggle`/`TaskDelete`/
  `TaskTrackEntries` keep their existing routes verbatim.
- **Kiosk**: the flip is gated `!self.kiosk` — on kiosk a habit
  landing under a task id today resolves `NoTarget` (habit landing ⇒
  `focused_task == None`) and keeps doing so; the visible-disabled
  habit-menu posture (HAB-14) is untouched.
- **1.1 `HabitRemoveArm` subject fix** (`interpret.rs`): the arm reads
  `self.focused_habit` today (the menu opener's click fact). The
  keyboard walk landing does not write that field, so the flip would
  take the typed refusal. The arm's subject read widens to
  `self.habit_edit_subject()` — the resolution order
  (focused_habit → menu_row_subject → walk cursor, liveness-filtered)
  is exactly `HabitEdit`'s landed chain; the menu path is
  byte-identical (focused_habit is set by the opener and stays first)
  and the keyboard path gains the walk cursor as its subject source.
  One semantics, one home — no per-path duplicate.
- **1.2 History at Today over a TASK row — recorded decision**: the
  accepted journeys cover habit-at-Today (US-34/S1) and task-at-detail
  (US-34/S2–S3); at Today the chord stays `HabitHistory`-bound and a
  task landing keeps today's behavior (the habit-subject resolution
  finds no subject → the typed no-target notice). Re-routing the
  Today-over-task press to the entries overlay would need the
  `TrackEntriesOpen` arm to learn a walk-task subject — an unjournaled
  surface change outside W-4's "routes unchanged". Filed as backlog;
  the flowchart's task→entries direction is served at the detail,
  where task subjects live.
- **No verb lost (C-5)**: the start/stop twins retire because the
  toggle covers both halves (`TaskTrackToggle`/`HabitTrackToggle`
  dispatch semantics; the card seams are already re-rooted). The
  per-row accounting is in §3's retirement table.

## 2. TDD order (red test first per verb, then the rows)

Each commit below lands red-first: the journey/contract test is
written against the new stroke or flip, run red (wrong binding / no
flip), then the rows + adapter change land in the SAME commit green
(no trailing regen commit — the snapshot regenerates inside the
commit that changes the keys).

## 3. Row edits (presets.rs), exact

### 3.1 Retirements (25 rows: 24 start/stop + 1 shared habit toggle)

| Block | Rows removed |
|---|---|
| `STANDARD_S0B` | `(TaskTrackStart/Stop, TaskDetail, F9/F10)`, `(…, Today, F9/F10)`, `(…, Board, F9/F10)`, `(…, StackDetail, F9/F10)` — 8 rows (the clock-pair comment block shrinks accordingly) |
| `EMACS_S0B` | `(TaskTrackStart/Stop, TaskDetail/Today/Board/StackDetail, ["Ctrl+c","Ctrl+i"] / ["Ctrl+c","Ctrl+o"])` — 8 rows |
| `VI_S1` | `(TaskTrackStart/Stop, TaskDetail/Today/Board/StackDetail, I / O)` — 8 rows |
| `HABIT_TODAY_ROWS` (shared, all presets) | `(HabitTrackToggle, Today, ["Ctrl+F10"])` — 1 row, 3 presets; the comment moves to the flip's story (the chord is `Ctrl+F9` / `C-c i` / `c`, dispatch subject-aware) |

Freed: `F9`, `F10` (card contexts), `Ctrl+F10` (everywhere),
`C-c C-i`, `C-c C-o`, vi `I`/`O` at the card contexts — vi `O`
reverts to `StackCreate` at Board/StackDetail (replay §5). The
`TaskTrackStart`/`TaskTrackStop` ActionIds STAY in `actions.rs` (still
registry/menu/dispatch vocabulary — the notification row, the CLI
twins, the card stop chip; only preset rows retire).

### 3.2 Additions (15 rows over 7 edits)

| Preset(s) | Row | Where | Comment states (true reason) |
|---|---|---|---|
| shared `HABIT_TODAY_ROWS` | `(HabitScheduleEdit, Today, ["Ctrl+Alt+d"])`, `(HabitReminderEdit, Today, ["Ctrl+Alt+e"])` | D-9: the ratified `Ctrl+Alt` secondary-opener family (the `Ctrl+Shift+<letter>` space is saturated — census §7 — and its two free identities are D-5/D-8's); replay: free in every chain of every preset; the openers route the `HabitEdit` effect (the click ≡ key law) |
| standard `STANDARD_S0B` | `(TaskTrackEntries, TaskDetail, ["Ctrl+Shift+i"])`, `(TaskDelete, TaskDetail, ["Delete"])` | D-2/D-7; `Delete` joins this preset's Board/Today delete spelling; `Ctrl+Shift+i` is the history verb's unified chord (occupied at Today by HabitHistory — the same verb post-unification) |
| emacs `EMACS_S0B` | `(TaskTrackEntries, TaskDetail, ["Ctrl+Shift+i"])`, `(TaskDelete, TaskDetail, ["Ctrl+d"])` | D-7 uses the preset's own delete spelling (`Ctrl+d`, matching Board/Today) per the accepted refinement of the audit's `Delete` |
| vi `VI_S1` | `(TaskTrackEntries, TaskDetail, ["Ctrl+Shift+i"])`, `(TaskDelete, TaskDetail, ["D"])` | D-7: vim's delete-to-end; the recorded `d` shadow stays: bare `d` exact-matches `TaskDueEdit` first, so the Today delete spelling `d d` is (and stays) unreachable at the detail — `D` is the detail delete, normal mode only (the editor tables bind no `D`; ViInsert binds only Escape) |
| standard `STANDARD_S0` | `(ViewInbox, Global, ["Ctrl+Shift+v"])` | D-8; replay free in every standard chain |
| emacs `EMACS_S0` | `(ViewInbox, Global, ["Ctrl+c","v"])` | D-8; `Ctrl+Shift+v` folds onto `Ctrl+v` = `ViewScrollDown` in every emacs view chain (dead on arrival — the design's audit correction), so the bare `C-c v` beside review's `C-c Ctrl+v` |
| vi `VI_S0` | `(ViewInbox, Global, ["Ctrl+Shift+v"])` | D-8; replay free in every vi chain |

Canonical spelling law: `Ctrl+Shift+i` / `Ctrl+Shift+v` are already
canonical (`preset_chorded_letter_rows_spell_canonically`); no
uppercase-chorded letters introduced. `D`/`I`/`O`-class bare-shift
printables are exempt (the `C-c N` precedent).

Row comments follow the HabitHistory model (chain reasoning, no
narration); the retired rows' false-premise fragments (e.g. vi I/O
"free in both contexts", the clock-pair "today-context rows for the
tracking ids") go with their rows.

### 3.3 actions.rs doc-comment corrections

- `HabitScheduleEdit`/`HabitReminderEdit` (actions.rs:566-576): the
  comments assert Today-context anchors that existed only as
  registry claims — now they state the landed chords (`Ctrl+Alt+d` /
  `Ctrl+Alt+e`, D-9, the `Ctrl+Alt` secondary-opener family).
- `HabitTrackToggle` registry description: keep (still the flip's
  target id); no stroke claimed there today — verified.

## 4. Contract-test re-pins (keymap/mod.rs; re-pin, never weaken)

| Test | Re-pin |
|---|---|
| `every_preset_binds_the_detail_shortcut_ids` (:1225) | drops the `TaskTrackStart`/`TaskTrackStop` detail+today pins (retired); adds `TaskTrackEntries` + `TaskDelete` in the detail chain (existence pins) |
| `the_emacs_toggle_and_start_strokes_stay_distinct` (:1619) | retirement shape: bare `C-c i` = `TaskTrackToggle`; chorded `C-c C-i` resolves `None` (the bare/chord rule keeps the toggle unambiguous with the start gone) |
| `the_tracker_pair_resolves_on_board_and_stack_detail_in_every_preset` (:1652) | toggle-only shape: `TaskTrackToggle` resolves at Board/StackDetail in every preset (`Ctrl+F9` / `C-c i` / `c`); start/stop resolve `None` |
| `every_preset_resolves_the_habit_keyboard_rows_in_the_today_chain` (:455) | the verb list gains `HabitHistory`, `HabitScheduleEdit`, `HabitReminderEdit` (the D-2/D-9 Today rows ride the same parity law) |
| `the_today_context_holds_no_duplicate_strokes_after_the_habit_rows` (:486) | stays green as-is (the new Today rows are collision-free — replay §5) |
| `the_detail_verb_table_folds_to_a_binding_in_every_preset` (:1588) | stays green (the toggle remains bound) |
| stack/board verb tests (:670/:806/:837) | stay green; verify the vi `StackCreate` `O` pin passes after the retirement (it does — replay §5) |

New contract test (one, D21 style): `the_wave2_verb_family_rows_resolve_per_preset`
— the inbox rows resolve per preset at their exact spellings
(emacs as the two-stroke `C-c v`; standard/vi `Ctrl+Shift+v`), vi `O`
resolves `StackCreate` at Board/StackDetail, `TaskTrackStart`/
`TaskTrackStop`/`HabitTrackToggle` have zero preset rows, and
`habit.remove`'s Today delete strokes stay bound (`Delete` /
`Ctrl+d` / `d d`).

## 5. Chain-replay record (planning-time, over the resolved snapshot
`structural__keymap_snapshots__resolved_preset_keymaps.snap`, the
identity rules of `stroke.rs` applied to the canonical rows, chains
composed exactly as `keyscope.rs::scope_stack` + `Preset::masks()`)

Simulated post-edit table (retirements + additions applied), full
sweep over standard/emacs/vi × {6 view chains, insert, 6 picker+view,
picker+insert, export, menu, palette, focus-mode, track-entries,
review-walk, recur-editor (each `[head, ViInsert, Global]`),
notification, alarm, labels}:

- **Every added row resolves to its action in every chain where its
  context is visible**: `Ctrl+Shift+i` → `task.track-entries @
  task-detail` (×3); `Delete`/`Ctrl+d`/`D` → `task.delete @
  task-detail`; `Ctrl+Alt+d` → `habit.schedule-edit @ today` (×3);
  `Ctrl+Alt+e` → `habit.reminder-edit @ today` (×3); `Ctrl+Shift+v`
  → `view.inbox @ global` in every standard/vi chain (unreachable
  only inside the total masks where Global is not a chain member —
  menu, notification, alarm, labels); emacs `C-c v` →
  `view.inbox @ global` likewise.
- **emacs `Ctrl+Shift+v` sanity**: resolves NOWHERE in emacs — the
  design's audit correction confirmed mechanically (the row would be
  dead; hence `C-c v`).
- **Retirement**: `F9`/`F10`/`Ctrl+F10` rows NONE in all presets;
  vi `O` @ board/stack-detail → `stack.create @ vi-normal` (the
  #1625 fix); `habit.track-toggle` rows NONE in all presets.
- **Collision/trap census involving chunk-2 actions**: 0 new. The
  only flagged pair is the pre-existing recorded vi `d`
  (`task.due-edit`) shadowing `d d` (`task.delete`) at the detail —
  exactly the F7/D-7 recorded shadow the new `D` row routes around;
  unchanged by this chunk.

## 6. Commits (each standalone, golden-green; red test first inside)

1. `feat(ui): retire the tracking start/stop rows and unify the toggle (#1625,#1626)` —
   D-1: the 25-row retirement, the flip (toggle arm), contract
   re-pins 2–3, the toggle journeys (US-33/S1–S3), snapshot regen.
2. `feat(ui): unify history on Ctrl+Shift+i across the card contexts (#1638)` —
   D-2: the three `Ctrl+Shift+i` detail rows, contract re-pin 4
   (HabitHistory) + detail-ids additions, US-34 journeys, snapshot regen.
3. `feat(ui): bind the task detail's delete rows (#1631)` — D-7 rows,
   US-37/S1 journey, detail-ids re-pin (TaskDelete), snapshot regen.
4. `feat(ui): open the habit editor from the keyboard and arm the habit remove at Today (#1632)` —
   D-9: the `Ctrl+Alt` opener rows, the delete/remove flip +
   `HabitRemoveArm` subject widening, actions.rs doc corrections,
   US-37/S2 + US-38 journeys, snapshot regen.
5. `feat(ui): bind the inbox view jump per preset (#1636)` — D-8 rows,
   the wave2 contract test, US-39 journeys, snapshot regen.
6. `docs(plan): nominate every chunk-2 journey step in the wave-1 UX plan` —
   the §6 `Test` column amendment (US-34/S1–S3, US-36/S2–S3,
   US-37/S1–S2, US-38/S1–S2, US-39/S1–S2 — semicolon-separated,
   no `bound-test:`), the census rows, the CHANGELOG migration-note
   extension.

Snapshot regen command: `INSTA_UPDATE=always scripts/memory-gate.sh
cargo nextest run -p taskboard-ui-slint --test structural keymap_snapshots`
(recorded in each commit message; the snap diff IS the binding record).
Journey tests reuse chunk 1's shared helpers
(`state_habit`, `mount_task_detail`, `past_due`, `seed_daily_recur`,
`today_habit_journey`-style local fixtures already in the wave-1
journeys file) — no repeated fixture blocks (SonarCloud dedup).

## 7. Journey tests (tests/journeys/keymap_consistency_wave1_journeys.rs)

Every fixture is shaped so an unbound/wrong key fails the test (a
command drained, a flag flipped, or a view mounted — never a vacuous
assertion; the chunk-1 review law).

| Test | Proves | Typed outcome asserted |
|---|---|---|
| `us33_s1_habit_toggle_chord_routes_the_subject_toggle` | W-1, US-33/S1 | focused habit row + `Ctrl+F9` → `StartHabitTracking`; press again → `StopHabitTracking` |
| `us33_s2_task_toggle_chord_routes_both_halves` | W-2, US-33/S2 | focused task row (Today) + `Ctrl+F9` → `StartTracking { task }`; again → `StopTracking` |
| `us33_s3_vi_O_returns_to_stack_create` | W-3, US-33/S3 | vi Board: `O` arms the stack-create flow (`stack_create_open`) and drains no tracking command |
| `us34_s1_habit_history_chord_mounts_the_heatmap` | US-34/S1 | habit row + `Ctrl+Shift+i` → `habit_history_open`, zero commands |
| `us34_s2_history_chord_opens_the_entries_overlay` | W-4, US-34/S2 | detail + `Ctrl+Shift+i` → `track_entries_open` |
| `us34_s3_emacs_history_chord_and_alternate` | US-34/S3 | emacs detail: `Ctrl+Shift+i` opens the overlay; `C-c e` (the kept alternate) opens it again after dismissal |
| `us37_s1_detail_delete_rows_resolve` | W-7, US-37/S1 | per preset: `Delete` / `Ctrl+d` / `D` at the detail → `DeleteTask { id }` |
| `us37_s2_today_delete_is_subject_aware` | W-8, US-37/S2 | habit row at Today + `Delete` → no `DeleteTask`, the remove arm armed (typed observable, see 7.1); a task row + `Delete` still → `DeleteTask` (byte-identical task path) |
| `us38_s1_schedule_opener_chord_resolves` | W-9, US-38/S1 | habit row + `Ctrl+Alt+d` → the habit editor variant mounts (`View::TaskDetail`, subject habit), zero commands |
| `us38_s2_reminder_opener_chord_resolves` | US-38/S2 | habit row + `Ctrl+Alt+e` → same mount |
| `us39_s1_inbox_chord_opens_inbox` | W-10, US-39/S1 | standard: `Ctrl+Shift+v` → the inbox view mounts; vi leg: same stroke |
| `us39_s2_emacs_inbox_chord_opens_inbox` | US-39/S2 | emacs: `C-c v` → the inbox view mounts |

7.1 **US-37/S2 observable**: the arm writes `habit_remove_armed` in
the adapter and re-projects; the typed outcome asserted is (a) no
`DeleteTask` in the drained commands and (b) the armed state read
through the adapter's projected fact (implementation: if no window
global exposes the arm, assert through the habit menu projection the
arm drives, or the armed-flag's visible effect — decided at impl with
the same non-vacuous law; the fallback is the menu re-projection's
enabled flip over an open menu).

## 8. Bookkeeping

- **Census** (`docs/ux-surface-census.org`): rows for
  `habit.track_toggle` (chord text → the unified toggle, subject-aware
  dispatch), `task.track_toggle` (Today cell + the retirement of the
  dedicated twins), `task.track_start`/`task.track_stop` (preset-row
  clauses retire — the registry/menu/CLI cells stand),
  `task.track_entries_open` (detail chord + `Ctrl+Shift+i`),
  `task.delete` (detail rows), `habit.remove` (Today delete arm),
  `habit.schedule_edit`/`habit.reminder_edit` (the openers' chords),
  `view.inbox` (the chord) — dated KEYMAP NOTEs, chunk-1 style.
- **CHANGELOG**: the migration note gains a chunk-2 section per
  preset (the retirement is the largest move — the fullest note per
  the dispatch mandate: what moved, what retired, the new way).
- **UX journey plan §6 amendment** (commit 6): every chunk-2 step
  nominated in the `Test` column (§7's file), semicolon-separated;
  US-36/S2–S3 nominated for chunk 3 (MISSING until then is the
  gate's expected shape). Run `scripts/ux-coverage.sh
  .artifacts/plans/2026-11-30-keymap-consistency-wave1-ux-journey-plan.md
  --gate` and record numbers: only chunk-3 rows may stay MISSING;
  nothing AMBIGUOUS, nothing INVENTORY-MISS.
- **In-app key hints**: derived from the keymap at runtime
  (`menu.rs`/`models.rs` `first_binding_display`) — no golden carries
  the changed hint text (verified: only the keymap snapshot matches);
  the snapshot regen is the reference regen.

## 9. Gates & discipline

- Every `cargo` invocation via `scripts/memory-gate.sh`; the fast
  gate (`scripts/run-quality-gates.sh cargo nextest run --workspace`)
  backgrounded + polled, flock deferral per the long-command
  discipline. No full §10 suite, no llvm-cov, no mutants (dispatcher
  owns them). No `--no-verify`; commit bodies via `-F` heredoc.
- No push, no PR (stage 3 ships). Never touch `main`. Isolated dirs
  under /var/tmp only; never the user's real taskboard data.
- Out-of-scope findings → `backlog:` issues (search first), reported.

## 10. Open questions → recorded decisions

- **D-1 flip direction**: the task id keeps the row; the habit twin
  is the flip target (the design's "bind the toggle once per preset —
  standard `Ctrl+F9`… with row-kind-aware dispatch: habit subject →
  `HabitTrackToggle`"). Decision: flip task→habit at Today; the four
  existing per-context `TaskTrackToggle` rows stand untouched.
- **History at Today over a task row** — decision 1.2 (no
  re-route; backlog).
- **`HabitRemoveArm` subject widening** — decision 1.1 (the
  `habit_edit_subject()` chain; menu path byte-identical).
- **US-38 "anchored at the named row"**: both opener ids route the
  same `UiEffect::HabitEdit` today (the anchor is the editor
  surface's internal kind-gated rows, not a dispatch distinction);
  the journeys assert the mount + zero commands (the chord's
  contract). The anchor-distinction gap is pre-existing
  (the menu rows collapse identically) — backlog.
- **`TaskTrackEntries` flip arm (habit→history) at Today**: included
  in the spine for grammar symmetry (an override could route it
  there); unobservable through shipped rows — zero-cost arm, tested
  with the spine.

## 11. Estimated diff

presets.rs ≈ −95/+75; mod.rs ≈ +90/−40; journeys ≈ +330;
sync.rs ≈ +22; interpret.rs ≈ +4/−3; actions.rs ≈ +8;
census ≈ 10 rows; CHANGELOG ≈ +45; UX plan §6 ≈ +12.
