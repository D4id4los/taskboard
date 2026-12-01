# Keymap Wave 1 — Chunk 3 "the guard rail" Implementation Plan

- **Date**: 2026-12-01. **Kind**: stage-1 chunk plan (TDD-first) for
  dispatch chunk 3 of the keymap-consistency wave 1, branch
  `feat/keymap-wave1-chain-oracle`.
- **Origin (normative)**: the ACCEPTED design report
  `.artifacts/reports/2026-11-30-keymap-consistency-wave1-design-report.md`
  (D-10 `#1637`, D-5 `#1627`, §Acceptance 2026-11-30), the 2026-11-29
  keybinding-consistency audit report
  `.artifacts/reports/2026-11-29-keybinding-consistency-audit-report.md`
  (§1 method, §4 F3/F13, §5 14 endorsed divergences, §7 `Ctrl+Shift+<letter>`
  census), the ACCEPTED UX journey plan
  `.artifacts/plans/2026-11-30-keymap-consistency-wave1-ux-journey-plan.md`
  (US-36/S1–S3, W-6), the dispatch plan
  `.artifacts/plans/2026-11-30-keymap-consistency-wave1-dispatch-plan.md`
  §1/§4, and the landed chunks 1–2 precedents (PR #1685, PR #1714).
- **Preconditions verified**:
  - Chunk 1 (#1685) and Chunk 2 (#1714) are merged on `origin/main`
    (`4c371dcd`, including `#1684` `ux-coverage.sh` UNNOMINATED support
    and `#1713` census rows).
  - Operator acceptance is recorded in both the design report and UX
    journey plan ("Yes, I accept all the proposed bindings.", 2026-11-30;
    D-1…D-10 accepted as recommended; `Ctrl+Alt` secondary-opener family
    ratified).
- **Scope**:
  - **FIRST implementation commit — D-10 (`#1637`, test-only)**: the
    chain-composition oracle over every `(preset × chain)` derived from
    production `keyscope::scope_stack` + `Preset::masks()`, the
    bidirectional endorsed-shadows static side-table ledger, the
    informational sibling-context lint, the `Ctrl+Shift+<letter>`
    saturation gate, and unit self-tests proving every failure mode
    (including stroke-identity folding and saturation red paths) fails on
    throwaway fixtures. Green against the post-chunk-2 key table before
    any re-key.
  - **Then D-5 (`#1627`)**: the three re-keys — `HabitQuotaEdit` →
    `Ctrl+Alt+q`, `TaskEffortClear` → `Ctrl+Shift+x`, `SeriesEdit`
    (standard `TaskDetail`) → `Ctrl+Alt+r` — one standalone oracle-green
    commit per re-key, each rewriting its false-premise row comment(s),
    removing its pending shadow entry, regenerating the keymap snapshot
    (and any affected rendered golden PNG in the same commit), and
    landing its nominated `US-36` journey test.
  - **Non-goals**: no re-keys outside D-5 `#1627`; no new keymap
    grammar or `ActionId`/`StateCommand`/`UiRequest`; no ledger entries
    papering over real defects at branch tip.

---

## 1. Recorded Decisions

### Decision P-1 — Oracle module layout
Place the oracle, ledger, sibling lint, saturation gate, and self-tests
in `crates/taskboard-ui-slint/src/keymap/chain_oracle.rs`
(`// SPDX-License-Identifier: AGPL-3.0-only`), included from
`crates/taskboard-ui-slint/src/keymap/mod.rs` as
`#[cfg(test)] mod chain_oracle;`. This keeps the 2,290-line `keymap/mod.rs`
readable while extending the D21 contract suite directly with full crate
access to `keymap`, `keyscope`, `shell`, `surfaces`, and `view_state`.

### Decision P-2 — Production chain enumeration (no hand-copied chains)
`all_reachable_chains()` generates every reachable raw context stack by
calling `crate::keyscope::scope_stack(&ScopeInputs { ... })` across:
1. `shell.menu.open = true` (`[Menu]`);
2. Every masking `FlowTag` with a non-empty `FlowTag::scope_head()`
   (`Palette`, `FocusMode`, `TrackEntries`, `ReviewWalk`, `Labels`,
   `EditRecur` — yielding `[Modal, ViInsert, Global]`);
3. `shell.notification_surface = true` (`[NotificationSurface]`);
4. `shell.export_dialog = true` (`[ExportDialog, ViInsert, Global]`);
5. `Mode::Insert` × `date_picker_grid ∈ {false, true}` ×
   `editor_focus ∈ {false, true}` (`at_key_doorway = true`, covering
   `[ViInsert, Global]`, `[DatePicker, ViInsert, Global]`, and `Editor`-headed
   variants);
6. `Mode::Normal` × `view ∈ [None, Today, Board, StackDetail, TaskDetail,
   Review, Settings, StatusPanel, PlanNextDay]` ×
   `date_picker_grid ∈ {false, true}`;
7. Plus `[ContextId::AlarmWindow]`, the standalone top-level alarm window
   (outside main-window `scope_stack`; verified in `Preset::masks()`).

Each raw chain is truncated through `keymap.visible_chain(&raw)` so
`Preset::masks()` governs visibility identically to runtime. A totality
test asserts that every `ContextId` carrying at least one binding in any
preset appears in at least one enumerated visible chain — ensuring no new
context can silently escape the oracle.

### Decision P-3 — Oracle data flow & failure predicates
Pure analysis entry `audit_preset_chains(preset, keymap, chains)` replays
every `(preset × chain)` against `keymap.visible_chain(&chain)` and
`keymap.resolve(&chain, &seq)`:
1. **Fail condition (i) — Exact same-chain shadow (`ShadowKind::Exact`)**:
   for every sequence `seq` bound in any context of `visible`, walk
   `visible` in precedence order collecting `(ctx, action)`. Cross-check
   `keymap.resolve(&chain, &seq) == Some(winning_action)`. Whenever a
   lower visible context binds the same `seq` to `losing_action !=
   winning_action`, record `(Exact, preset, winning_action,
   losing_action, seq)`.
2. **Fail condition (ii) — Strict-prefix trap (`ShadowKind::StrictPrefix`)**:
   for every visible binding `(seq, losing_action)` with `seq.len() >= 2`
   and every strict prefix `pref = &seq[..k]` (`1 <= k < seq.len()`),
   call `keymap.resolve(&chain, pref)`. Whenever it returns
   `Some(winning_action)` with `winning_action != losing_action`, record
   `(StrictPrefix, preset, winning_action, losing_action, pref)` (same-action
   prefixes such as emacs Board `Ctrl+g` vs Global `Ctrl+g Ctrl+g` both
   fire `TaskMoveCancel` and are not different-action traps).
3. **Stroke identity**: sequences are parsed via `stroke::parse_sequence`
   and resolved via `Keymap::resolve`, inheriting `stroke.rs` normalization
   exactness (bare printable shift-fold, chorded letter case-fold,
   named-key shift preservation, directional `chord_shift_partners`). A
   dedicated unit test pins all four identity cases against the oracle.
4. **Bidirectional ledger enforcement**:
   - Observed shadow absent from ledger → FAIL (unendorsed shadow).
   - Ledger entry absent from all chains of its preset → FAIL (stale
     entry — removing a shadow requires removing its ledger row).
   - Duplicate key in ledger → FAIL.

### Decision P-4 — Endorsed-shadows ledger, Audit §5 14-item accounting, and `PENDING_D5_SHADOWS` staging
Ledger entry schema (D-10 accepted option (a), static test-side table):
```rust
struct EndorsedShadow {
    kind: ShadowKind,              // Exact | StrictPrefix
    preset: Preset,
    winning_action: ActionId,
    losing_action: ActionId,
    sequence: &'static [&'static str],
    authority: &'static str,
    date: &'static str,
}
```

#### Audit §5 14-item accounting (every item accounted for)
| Audit §5 | Description | Table-level status |
|---|---|---|
| §5.1 | Escape universal dismiss/disarm (`Settings`, `StatusPanel`, `PlanNextDay`, `ViInsert` shadowing `TaskMoveCancel`; modals mask) | **9 Exact ledger rows**: Standard (`AppSettings`, `StatusPanelOpen`, `ViewPlanNextDay`, `ModeNormal` > `TaskMoveCancel`), Emacs (`AppSettings`, `StatusPanelOpen`, `ModeNormal` > `TaskMoveCancel`), Vi (`AppSettings`, `StatusPanelOpen` > `TaskMoveCancel`). Modal heads (`Menu`..`AlarmWindow`, `NotificationSurface`) truncate `visible_chain` and never co-occur with `Global`/`ViNormal`. |
| §5.2 | Emacs `TaskScheduledEdit` `C-c Ctrl+s` > Global `ReminderSnooze` in `TaskDetail` | **1 Exact ledger row** (`presets.rs:1279-1289`, pinned by `scheduled_edit_chord_wins_in_the_detail_chain_snooze_everywhere_else`). |
| §5.3 | Standard `TaskToggleTracker` `Ctrl+Shift+k` > Global `CaptureQuick` in `TaskDetail` | **1 Exact ledger row** (`presets.rs:776-780`; muddled identity aside rewritten in this chunk per §5.3). |
| §5.4 | Vi `TaskDetail` single-letter shadows (`d`/`s`/`e`/`a` over `ViNormal`) | **2 Exact + 1 StrictPrefix ledger rows**: `TaskScheduledEdit` > `ReminderSnooze` (`s`), `ReminderRuleAdd` > `ModeInsert` (`a`), `TaskDueEdit` > `TaskDelete` (`d` strict-prefix trap over `d d`; recorded D-5 cost, mitigated by `D` per D-7 #1631; false comment at `presets.rs:1954` rewritten). (`e` is unbound in `ViNormal`, so no same-chain shadow.) |
| §5.5 | Shared `HabitEdit`/`TaskEdit` `Return` row at `Today` | **1 Exact ledger row** in Vi (`Today::HabitEdit` > `ViNormal::TaskEdit` on `Return`, `presets.rs:225-237`; in Standard/Emacs `TaskEdit` is at `Board`, sibling-only). |
| §5.6 | Vi Menu `j`/`k` vs Palette/FocusMode arrows | **Not detectable at table level** (mutually-exclusive masking modals; never share a visible chain). |
| §5.7 | Emacs bare/chord second-stroke pairs (`C-c e`/`C-c C-e`, `C-c t`/`C-c C-t`, `C-c v`/`C-c C-v`) | **Not detectable at table level** (distinct `Stroke` identities: `ctrl=false` vs `ctrl=true`). |
| §5.8 | Standard F-key ladders (`F2`–`F8`, `F11` trio, `F12`) | **Not detectable at table level** (distinct strokes, or sibling contexts such as `F2` Board vs TaskDetail). |
| §5.9 | AlarmWindow / NotificationSurface letter grammars | **Not detectable at table level** (standalone exclusive/masking heads; never co-occur with view/mode/Global). |
| §5.10 | Emacs `StackNext`/`StackPrev` unbound (served by `nav.focus-right/left`) | **Not detectable at table level** (absence of rows; no shadow or trap). |
| §5.11 | Emacs `TaskTitleEdit` `Return` at `TaskDetail` | **Not detectable as view shadow** (sibling to `Board::TaskEdit`/`Today::HabitEdit`; `DatePicker` head priority covered under D25 below). |
| §5.12 | `HabitMoveUp/Down` `Shift+Up/Down` with `TaskMoveUp/Down` internal dispatch ids | **Not detectable at table level** (internal ids carry zero preset rows; Today vs Board vs PlanNextDay are sibling contexts). |
| §5.13 | `RowMenu` `Shift+F10` at Board + Today | **Not detectable at table level** (same action across sibling contexts; named-key shift distinct). |
| §5.14 | Cross-preset grammar divergence & O-8 shared habit blocks | **Not detectable at table level** (oracle checks within each preset's chains). |

#### Additional documented non-§5 intentional shadows in `ENDORSED_SHADOWS`
- **#1257 Departure axis (`ALT_AXIS_ROWS` + `INSERT_AXIS_ROWS`, landed 2026-11-30 post-audit, `presets.rs:1023-1027`) — 2 Exact rows**:
  `(Standard, NavFocusLeft, NavFocusBoard, ["Alt+Left"])` and
  `(Emacs, NavFocusLeft, NavFocusBoard, ["Alt+Left"])`. Recorded C-5/D-5
  cost ("the primaries `Alt+1` / `C-x C-b` / `g g` stand"). Out-of-scope
  hint/comment drift filed as **#1724**.
- **Round-2 D16 / Round-3 D28 Emacs Board `Ctrl+g` — 1 StrictPrefix row**:
  `(Emacs, TaskMoveCancel, AppRedo, ["Ctrl+g"])` (`presets.rs:548-551,1132-1141`,
  pinned by `emacs_c_g_cancels_on_the_board_chain_and_stays_redos_prefix_elsewhere`).
- **Round-3 D25 / Round-5 D-δ1 non-masking `DatePicker` head-over-view priority (`presets.rs:1676,2041`, pinned by `picker_context_chains_and_never_masks`) — 29 Exact rows**
  (Standard 8, Emacs 11, Vi 10: picker nav/month/commit over view
  nav/scroll/edit). Explicitly enumerated (rather than a blanket
  `DatePicker` skip) so an accidental `DatePicker` binding shadowing
  `AppExit` or `AppUndo` fails RED.

Total permanent ledger rows at branch tip: **47** (45 Exact + 2 StrictPrefix),
0 defects.

#### Commit-1 staging (`PENDING_D5_SHADOWS`)
To keep Commit 1 (D-10 oracle, test-only) standalone GREEN on the
post-chunk-2 table before any D-5 re-key, Commit 1 holds a clearly
separated `PENDING_D5_SHADOWS` slice containing the 3 `#1627` Standard
shadows (`HabitQuotaEdit > AppExit` on `Ctrl+Shift+q`, `TaskEffortClear >
AppUndoBranches` on `Ctrl+Shift+e`, `SeriesEdit > ReviewOpen` on
`Ctrl+Shift+r`). Each D-5 re-key commit deletes its own row (proving via
the stale-entry check that the shadow is truly eliminated); Commit 4
deletes `PENDING_D5_SHADOWS` completely.

### Decision P-5 — `HabitQuotaEdit` stays in shared `HABIT_TODAY_ROWS` (recorded deviation)
- **Fact in code**: `HabitQuotaEdit` lives in `const HABIT_TODAY_ROWS`
  (`presets.rs:167`), the single O-8 all-presets block shared by
  `Standard`, `Emacs`, and `Vi` alongside `HabitLog` (`Ctrl+Alt+l`),
  `HabitScheduleEdit` (`Ctrl+Alt+d`), and `HabitReminderEdit`
  (`Ctrl+Alt+e`).
- **Decision**: Edit that single shared row to `Ctrl+Alt+q` rather than
  splitting `HabitQuotaEdit` out of `HABIT_TODAY_ROWS` for Standard only.
- **Recorded deviation & rationale**: The design report's before/after
  tables listed `HabitQuotaEdit` only under `standard` (and dispatch plan
  Prompt 3.3 estimated "three snapshot row changes"), mirroring the exact
  shared-block oversight the design report itself caught and corrected on
  `HabitTrackToggle` (`#1626`, design report lines 284-288). Keeping
  `HabitQuotaEdit` in `HABIT_TODAY_ROWS`:
  1. Preserves the O-8 all-presets habit parity law (audit §5.14;
     `presets.rs:134-138`);
  2. Keeps all four `Ctrl+Alt+*` habit openers (`l`/`q`/`d`/`e`,
     explicitly ratified in §Acceptance) uniform across all three presets;
  3. Matches design report §#1627 ("Fresh replay: FREE everywhere, all
     presets");
  4. Produces **3 `presets.rs` row edits = 5 snapshot row changes**
     (`HabitQuotaEdit` ×3 presets + `TaskEffortClear` standard +
     `SeriesEdit` standard), presented transparently in the before/after
     table for the operator hold point.

### Decision P-6 — `Ctrl+Shift+<letter>` saturation gate
- Counts single-stroke `Ctrl+Shift+<ascii-lowercase-letter>` chords
  (`seq.len() == 1 && s.ctrl && s.shift && !s.alt && !s.meta &&
  s.key.is_ascii_lowercase()`) per preset (2-stroke sequences like Emacs
  `Ctrl+c Ctrl+Shift+r` do not occupy the top-level `Ctrl+Shift+<letter>`
  space).
- Pins per preset BOTH `recorded_free: &[char]` AND
  `recorded_allocations: usize` (number of `(ContextId, ActionId)` rows
  binding a single-stroke `Ctrl+Shift+<letter>`). This closes the
  post-saturation loophole: even once Standard hits `free = []` (26/26
  letters bound), adding an extra `Ctrl+Shift+<letter>` row in a sibling
  context still trips `SaturatedAllocationGrowth` with the full 26-letter
  census in the failure message.
- Trajectory across commits:
  - Commit 1 (pre-D5): Standard `free = ['x']` (25/26, 35 rows); Emacs
    `free = ['b','e','f','g','k','m','r','s','v','x','z']` (15/26, 22
    rows); Vi `free = ['b','e','f','g','j','k','m','n','r','s','x','z']`
    (14/26, 18 rows).
  - Commit 2 (`HabitQuotaEdit` → `Ctrl+Alt+q`): Standard `free = ['x']`
    (25/26, 34 rows); Emacs gains `'q'` (14/26, 21 rows); Vi gains `'q'`
    (13/26, 17 rows).
  - Commit 3 (`TaskEffortClear` → `Ctrl+Shift+x`): Standard **`free = []`
    SATURATED** (26/26, 34 rows).
  - Commit 4 (`SeriesEdit` → `Ctrl+Alt+r`): Standard **`free = []`
    SATURATED** (26/26, 33 rows).

### Decision P-7 — Sibling-context lint
Pure function `sibling_context_pairs(keymap, chains)` collects every
`(seq, c1, a1, c2, a2)` where `c1 < c2`, `a1 != a2`, `(c1, c2)` are
non-modal view contexts (`Today`, `Board`, `StackDetail`, `TaskDetail`,
`Review`, `Settings`, `StatusPanel`, `PlanNextDay`) that never co-occur
in any visible chain. Informational test `sibling_context_same_sequence_lint`
prints them cleanly without failing; a unit self-test verifies a planted
F6-class contradiction (`Today::HabitLog` vs `Board::LabelManage` on
`Ctrl+Shift+l`) is reported.

---

## 2. Row Edits & Five Comment Rewrites (`presets.rs`)

| Commit | Row / Comment site | Old → New | Comment rewrite (chain reasoning, `HabitHistory` model) |
|---|---|---|---|
| Commit 1 (`#1637`, comment-only cleanup paired with oracle) | `TaskToggleTracker` (`presets.rs:776-780`) | no key change | Fix muddled `"Ctrl+Shift+k ≠ Ctrl+k"` aside (audit §5.3): `Ctrl+Shift+k` is identity-identical to Global `CaptureQuick` and intentionally shadows it inside the detail chain (recorded D-5 cost, ledgered in `chain_oracle.rs`). |
| Commit 1 (`#1637`) | vi `TaskDueEdit` (`presets.rs:1950-1958`) | no key change | Fix false premise `"vi's own d d rows live in the Board contexts"` (audit F7/F13): `d d` (`TaskDelete`) lives in `ViNormal`, chain-visible at `TaskDetail`, so bare `d` is a recorded strict-prefix trap (ledgered in `chain_oracle.rs`; detail delete rides `D` per D-7 #1631). |
| Commit 2 (`#1627`, D-5 #1) | `HABIT_TODAY_ROWS::HabitQuotaEdit` (`presets.rs:161-170`) | `Ctrl+Shift+q` → `Ctrl+Alt+q` (all 3 presets via shared block) | Fix false premise `"to the free q"` (audit F3/F13): `Ctrl+Shift+q` shadowed Global `AppExit` in Standard's `[Today, ViNormal, Global]` chain; `Ctrl+Alt+q` joins the ratified `Ctrl+Alt` secondary-opener family (`l`/`q`/`d`/`e`), chain-verified free in every chain of every preset. |
| Commit 3 (`#1627`, D-5 #2) | `STANDARD_S0B::TaskEffortClear` (`presets.rs:724-725, 761-765`) | `Ctrl+Shift+e` → `Ctrl+Shift+x` (standard `TaskDetail`) | Fix false premise `"takes the free Ctrl+e / Ctrl+Shift+E"` (audit F3/F13): `Ctrl+Shift+e` shadowed Global `AppUndoBranches` in `[TaskDetail, ViNormal, Global]`; `Ctrl+Shift+x` takes the family clear mnemonic (emacs `C-c X`, vi `X`), claiming the last free `Ctrl+Shift+<letter>` identity in Standard (chain-verified free). |
| Commit 4 (`#1627`, D-5 #3) | `STANDARD_S0B::SeriesEdit` (`presets.rs:673-681`) + `STANDARD_S0::ReviewOpen` (`presets.rs:487-491`) | `Ctrl+Shift+r` → `Ctrl+Alt+r` (standard `TaskDetail`) | Fix false premise `"different context, no contract contact"` at `ReviewOpen` (audit F3/F13): Global terminates every view chain, so `TaskDetail` shadowed `Global`; D-5 moves `SeriesEdit` to `Ctrl+Alt+r` (ratified `Ctrl+Alt` secondary-opener family, chain-verified free), making `ReviewOpen`'s `Ctrl+Shift+r` unambiguous in every chain. |

*(Audit F13's remaining comment — emacs `ReminderMute` `"distinct — no prefix relation"` — was already rewritten in Chunk 1 PR #1685 at `presets.rs:1147-1150`.)*

---

## 3. TDD & Standalone Commit Sequence

1. **Commit 0 — `docs(plan): keymap wave1 chain-oracle chunk plan`**
   This plan file.
2. **Commit 1 — `test(ui): add chain-composition oracle, endorsed-shadows ledger, sibling lint, and Ctrl+Shift saturation gate (#1637)`**
   - Add `crates/taskboard-ui-slint/src/keymap/chain_oracle.rs` and wire
     `#[cfg(test)] mod chain_oracle;` in `keymap/mod.rs`.
   - Unit self-tests on throwaway `Keymap` fixtures proving RED paths:
     - `oracle_rejects_unendorsed_exact_shadow`
     - `oracle_rejects_unendorsed_strict_prefix_trap`
     - `oracle_rejects_stale_ledger_entry`
     - `oracle_respects_stroke_identity_folding` (chorded case-fold,
       bare-printable shift-fold, distinct unshifted/named-key shift)
     - `saturation_gate_rejects_unrecorded_ctrl_shift_allocation` (both
       claiming a free letter and overflowing a saturated preset)
     - `sibling_lint_reports_view_contradiction`
     - `chain_enumeration_covers_every_bound_context`
   - Real-preset tests (green on post-chunk-2 table with `PENDING_D5_SHADOWS`):
     - `presets_satisfy_the_chain_composition_oracle`
     - `presets_satisfy_the_ctrl_shift_letter_saturation_gate`
     - `sibling_context_same_sequence_lint` (informational print)
   - Rewrite the two oracle-related audit comments (`TaskToggleTracker`
     §5.3 and vi `TaskDueEdit` §5.4/F13) in `presets.rs`.
   - Scratch verification (never committed): temporarily plant a real
     double-booking and prefix trap against `presets.rs` (or the oracle
     driver), verify `cargo nextest` fails RED, then revert before commit.
3. **Commit 2 — `feat(ui): re-key HabitQuotaEdit to Ctrl+Alt+q so AppExit is reachable from Today (#1627)`**
   - TDD red-first: add `us36_s1_quit_chord_reachable_from_today` in
     `tests/journeys/keymap_consistency_wave1_journeys.rs` (asserts
     `Ctrl+Alt+q` opens habit quota popover + Escape dismisses, and
     `Ctrl+Shift+q` increments `quit_requests()` without opening quota
     popover — fails RED before re-key).
   - Re-key `HabitQuotaEdit` in `HABIT_TODAY_ROWS` → `Ctrl+Alt+q`,
     rewrite comment, remove `HabitQuotaEdit > AppExit` from
     `PENDING_D5_SHADOWS`, update Emacs/Vi saturation free sets (`+'q'`),
     add standard+emacs+vi contract assertions in `keymap/mod.rs`.
   - Regenerate `resolved_preset_keymaps.snap` AND verify `golden_visuals`
     (`action-menu` PNGs regenerated IN THIS COMMIT if `HabitQuotaEdit`
     renders in the captured menu page!).
4. **Commit 3 — `feat(ui): re-key TaskEffortClear to Ctrl+Shift+x so AppUndoBranches is reachable from TaskDetail (#1627)`**
   - TDD red-first: add `us36_s2_undo_branches_chord_reachable_from_task_detail`
     (mounts `TaskDetail` over a task with an effort estimate; asserts
     `Ctrl+Shift+e` opens `KeyboardState.undo_picker_open` with 0
     `UpdateTask` commands + Escape dismisses, and `Ctrl+Shift+x` drains
     `StateCommand::UpdateTask { effort: Some(None), .. }` — fails RED
     before re-key).
   - Re-key `TaskEffortClear` in `STANDARD_S0B` → `Ctrl+Shift+x`,
     rewrite comment, remove `TaskEffortClear > AppUndoBranches` from
     `PENDING_D5_SHADOWS`, shrink Standard saturation free set `['x'] → []`
     (SATURATED), extend D-5 contract pin, regenerate snapshot (and check
     goldens).
5. **Commit 4 — `feat(ui): re-key SeriesEdit to Ctrl+Alt+r so ReviewOpen is reachable from TaskDetail (#1627)`**
   - TDD red-first: add `us36_s3_review_open_chord_reachable_from_task_detail`
     (mounts `TaskDetail`; asserts `Ctrl+Shift+r` opens `walk_model.open`
     without opening recur editor + Escape backs out, and `Ctrl+Alt+r`
     opens `recur_editor_open` + Escape dismisses — fails RED before
     re-key).
   - Re-key `SeriesEdit` in `STANDARD_S0B` → `Ctrl+Alt+r`, rewrite both
     `SeriesEdit` and `ReviewOpen` comments, remove `PENDING_D5_SHADOWS`
     entirely (0 defect rows in ledger!), update Standard saturation
     binding count (`34 → 33`, `free = []` SATURATED), extend D-5 contract
     pin, regenerate snapshot (and check goldens).
6. **Commit 5 — `docs(ui): chunk-3 census KEYMAP NOTEs, CHANGELOG migration note, and UX plan status (#1627, #1637)`**
   - Clean up the `(AMENDMENT 2026-11-30 chunk 2, lands with chunk 3)`
     parentheticals in `.artifacts/plans/2026-11-30-keymap-consistency-wave1-ux-journey-plan.md`
     §6 W-6, record post-chunk-3 gate status (`MISSING 0`, exit 0).
   - Add `KEYMAP NOTE (2026-12-01, keymap wave 1 D-5, #1627)` to
     `docs/ux-surface-census.org` rows `habit.quota_edit`,
     `task.effort_edit`, `task.recur_set`, `journal.branch_pick`, and
     `review.open`.
   - Extend `CHANGELOG.md` under `[Unreleased]` with the chunk-3
     migration note (old → new per preset, freed/regained Global chords
     `Ctrl+Shift+q` / `Ctrl+Shift+e` / `Ctrl+Shift+r`, `#1637` oracle).
   - Verify `scripts/ux-coverage.sh .artifacts/plans/2026-11-30-keymap-consistency-wave1-ux-journey-plan.md --gate`
     exits **0** (`0 MISSING, 0 AMBIGUOUS, 0 INVENTORY-MISS, 0 UNNOMINATED`).

---

## 4. Risks, Mitigations & Out-of-Scope Issues

- **Risk — `action-menu` golden PNG drift**: `HabitQuotaEdit` may appear
  in the captured `action-menu-1.0-1000.png` / `action-menu-1.0-1500.png`
  submenu page (as `HabitLog` did in Chunk 1). Mitigation: run the
  `golden_visuals` `action_menu` test inside Commit 2 and inspect pixel
  diffs if regenerated.
- **Risk — SonarCloud new-code duplication**: `keymap_consistency_wave1_journeys.rs`
  already holds shared helpers (`today_habit_journey`, `mount_task_detail`,
  `parse`). Reuse them; factor any shared `TaskDetail` mount-and-stroke
  helper rather than copy-pasting boilerplate.
- **Risk — `HabitQuotaEdit` shared-block deviation**: clearly documented
  in Decision P-5, commit message, CHANGELOG, and the operator hold-point
  before/after table.
- **Out-of-scope backlog filed**: `#1724` (`emacs`/`standard` `Alt+Left`
  `NavFocusBoard` hint advertises a chord shadowed by `#1257`
  `ALT_AXIS_ROWS`; `presets.rs:1121-1126` comment stale).
