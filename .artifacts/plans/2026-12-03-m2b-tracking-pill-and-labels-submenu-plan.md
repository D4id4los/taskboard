# [Plan] Implementation Plan — Batch M2b: Toolbar Tracking Pill + In-menu Labels Submenu (`#1707`, `#1104`, `#938`)

- **Date**: 2026-12-03
- **Origin**: `.artifacts/plans/2026-12-03-m2b-tracking-pill-and-labels-submenu-ux-plan.md`
  (operator rulings 41b and 43a)
- **Branch**: `feat/ui-m2b-tracking-pill-and-labels-submenu`
- **Schema / Wire / `StateCommand` Impact**: **NONE.** The toggles
  dispatch the existing `StateCommand::AssignLabel`/`UnassignLabel`
  (`crates/taskboard-domain/src/messages.rs:165-176`); the pill stop
  re-uses the existing `StateCommand::StopTracking` route; the jump is
  view-state only (`show_task` exists, one new `show_habit` intent).
  Zero SQLite migration, zero files-sync wire change, zero new engine
  commands, zero domain change.

---

## 0. Design decisions (binding for stage 2)

| ID | Decision | Rationale |
|---|---|---|
| D-1 | Pill placement: toolbar row between the inbox chip and the menu button (`toolbar.slint`); visible while an entry is open on desktop at regular/expansive; **relocate, not duplicate** — the status-bar chip and its stop hide while the pill shows; compact and kiosk keep the chip byte-identically | Ruling 41b's placement + the duplicate-vs-relocate question; one indicator per screen, no capability lost (the pill carries the stop) |
| D-2 | Pill body click = jump: task subject → `show_task` (board mount + focus + scroll hint); habit subject → Today mount + habit-row landing. Pill stop = the status bar's stop grammar verbatim (bare `TouchArea`, `IconKind.stop`, a11y button "Stop tracking"), routed through the EXISTING `tracking-chip-stop-clicked` callback — one `StopTracking` path, no parallel seam | Ruling 41b's click-to-jump; the D-T16 bare-TouchArea hazard note (a focused chrome IconButton would swallow keys) |
| D-3 | The jump routes a NEW `ActionId::NavShowTracked` (slug `nav.show-tracked`, `contexts: &[ContextId::Palette]`, `menu_group: None`, no preset rows — the `NavShowTask` palette-only posture) → NEW `UiEffect::ShowTracked`; §7.1 click ≡ key holds; the adapter resolves the subject via `presentation::tracking_chip` (chip, pill, badge, and jump share ONE derivation and can never disagree); kiosk refuses typed | The inbox chip's action-equivalent law; zero keymap-snapshot and menu-structure impact |
| D-4 | Tracked-card highlight: a left-edge accent bar, `Semantic.sync-active`, inset by `Theme.radius-medium` vertically (no `clip`), width `Theme.focus-ring-width * 2` — distinct from the focus/selection ring (full-perimeter border, `Semantic.focus-ring`), from hover (background lift), and from anchor (double-width ring). No new token minted → no `token_tests` pair owed. Task cards + today task rows only (the same widget); habit rows carry none (R-4: their elapsed chip is the running display) | `#1707`'s distinctness requirement; the Tone.info-family candidate the issue named (`sync-active` is the vocabulary's info-blue) |
| D-5 | `Labels ▸` = a new `TaskMenuGroup::Labels` family (declared LAST in `TaskMenuGroup::ALL`), rendered by the family loop after `Entries`, before the pinned delete row (BF-W-N2). It mounts on BOTH the single-subject `task_context_page` and the multi-selection menu; the empty-page cascade withholds the parent when the subject's board has no live labels; habit menus untouched (habits have no labels) | The submenu-machinery reuse law (one level, `activate_submenu`); the ruling's "in-menu `Labels ▸` submenu" |
| D-6 | Roster = the subject task's board's live labels (`Label.board == task's board`, `!deleted`), canonical `BTreeMap` id order. Under a multi-selection the roster derives from the ANCHOR member's board (board-surface selection is single-board by scoping; a hypothetical cross-board member reads `false` on foreign rows — recorded leniency) | Deck labels are board-scoped (`entities.rs:865`); deterministic order matches the card chips (`task_card_label_chips`) |
| D-7 | Tri-state: `Unchecked` (no subject has it) / `Checked` (every subject has it) / `Mixed` (some). Single-subject pages structurally never render `Mixed` | Ruling 43a's "tri-state multi-select"; `#1104` open question 1 answered (toggles apply to the selection) |
| D-8 | **Live per-toggle dispatch**: each toggle sends `AssignLabel`/`UnassignLabel` immediately (one command per member), the menu stays open, and the page re-derives on the engine round-trip. NO batched whole-set commit (no `TaskChanges` labels field); undo granularity = per toggle | The labels overlay's landed contract (`labels_overlay_row_toggled`, engine idempotence owns the rest); `#1104` open question 4 answered |
| D-9 | Mixed-row toggle direction = **fill**: a mixed/unchecked row assigns to all members; a second toggle (now checked) unassigns from all. The additive direction is the safe default from mixed | The R-3 multi-sensibility precedent (aggregate verbs apply to every member); unassign-all from mixed would be the destructive surprise |
| D-10 | Row anatomy: `MenuRow` gains a leading swatch slot (`has-swatch`/`swatch`, the `ActionChip` swatch geometry; lenient colours render transparent via the `swatch_hex` mapping) and a `mixed` dash glyph beside the existing `selected` check (`Semantic.success`); keyboard grammar unchanged — Up/Down walk, Return toggles in place (label rows are the menu's first NON-closing leaves), Escape steps back. Left/Right arrow navigation is a non-goal (needs keymap preset rows — filed as backlog) | `#1104`'s product design (checkbox + swatch + name); the menu grammar's zero-new-key-path law |
| D-11 | **DROPPED 2026-12-04 (operator ruling)** — the trailing `Manage labels…` row is REMOVED from this batch. Original decision: the row routes the EXISTING `ActionId::LabelManage` (single-subject → the assignment-toggles overlay mount; multi-selection → the roster-only board mount; kiosk greys the row). Dropped because: the operator finds a "manage labels" entry on a task's context menu unnecessary — that interface exists on boards — and what they wanted from ruling 43a is the toggleable tag checklist as a submenu, which D-5..D-10 already deliver. The labels manager keeps its existing board-surface and detail-view entry points; `#938` is closed by the dispatcher as superseded by `#1104`'s submenu without a submenu row | The 2026-12-04 operator ruling (quote-level reason recorded here and in the UX plan's header amendment, the census M2b R-7) |
| D-12 | menu.rs stays slint-free: `MenuEntry` gains `check: Option<LabelCheck>` + `swatch: Option<taskboard_domain::Color>`; presentation mints the row data (`label_menu_rows`); `adapter/sync.rs::menu_model` maps to the slint `MenuEntryModel` (new `check-state: int` 0/1/2, `has-swatch: bool`, `swatch: color` via `swatch_hex`) | The `quick_bar_model` precedent (the Rust icon vocabulary maps at the seam, "menu.rs stays slint-free") |

> **Stage-3 erratum (2026-12-04) on D-11**: the single-subject half of
> the original decision did not hold on the landed tree (the
> assignment-toggles overlay mount is structurally gated to the
> task-detail view; a card menu landed the roster-only BOARD mount,
> pinned by `us7_s1_manage_row_currently_pins_the_roster_mount`) —
> and the whole decision was then DROPPED by the 2026-12-04 operator
> ruling: no manage row ships in the submenu at all (the pins test
> and its kiosk twin were removed with the row; census M2b R-7
> records the ruling).
>
## 1. Detailed Design by Work Item

All line anchors are on `origin/main` at `75a0b114`.

### 1.1 `#1707` (Ruling 41b) — Presentation helpers (`crates/taskboard-ui-slint/src/presentation.rs`)

Append at the END of the non-test section — immediately **before line
9067** (`#[cfg(test)]`, after `label_surface_contrast_low`), keeping
every one of the 74 pinned entries (highest pinned line: 8899,
`habit_month_flipped`) unshifted:

- `pub fn tracking_pill_visible(kiosk: bool) -> bool` — `!kiosk`
  (the entry-presence fact rides the `tracking_chip(state)` `Option`
  the models pass already computes; the breakpoint gate is slint-side
  per D-1, mirroring the inbox chip's `compact` gate).
- `pub fn tracked_card(state: &AppState, task: TaskId) -> bool` —
  `tracking_open_task(state) == Some(task)` (the existing
  `tracking_badge_visible`'s exact predicate family; the card model
  already receives this fact as `tracked_here`).
- `pub struct LabelRowInput` + `pub fn label_menu_rows(state:
  &AppState, subjects: &[TaskId]) -> Vec<crate::menu::LabelRowInput>`
  (D-6/D-7; `commandable` is adapter-filled): roster = the anchor
  subject's board's live labels in id order; check = all/none/some
  over `task.live_labels()`; title/color verbatim from `Label`.
- (`pub const MANAGE_LABELS_ROW_DESCRIPTION: &str` — DROPPED with
  D-11, 2026-12-04 operator ruling; never minted on the landed tree.)

Unit tests in the existing `presentation.rs` test modules: the
tri-state fold (all/none/some over a two-member subject list),
single-subject-never-mixed, tombstoned-label dropped, foreign-board
label dropped, empty subject list → empty page.

### 1.2 `#1707` — Jump machinery (`actions.rs`, `router.rs`, `view_state.rs`, `adapter/`)

- **`crates/taskboard-ui-slint/src/actions.rs`**:
  - `ActionId::NavShowTracked` variant (beside `NavShowTask`, line 300);
  - the exhaustive matches the enum extension demands: `id()` →
    `"nav.show-tracked"` (~line 843 area), the human-label match, and
    any Category/ContextId totality the compiler names;
  - a REGISTRY entry beside `NavShowTask` (line 1357-1372):
    `contexts: &[ContextId::Palette]`, `category: Category::Navigation`,
    `menu_rank: 91`, `menu_group: None`, no preset rows (D-3 — zero
    keymap-snapshot impact).
- **`crates/taskboard-ui-slint/src/router.rs`**:
  - `UiEffect::ShowTracked` variant (beside `ShowTask`, line 244);
  - `ShowTracked` joins `ShowTask`'s effect class (~line 538) — the
    Nav settle class;
  - the dispatch arm beside `NavShowTask` (line 2115):
    `ActionId::NavShowTracked => DispatchOutcome::UiEffect(UiEffect::ShowTracked)`.
- **`crates/taskboard-ui-slint/src/view_state.rs`** — `show_habit`
  immediately after `show_task` (ends line 2111; the insertion is
  BELOW the pinned `switch_plan_pane` line 1912 — **zero shift** of
  the single pinned `view_state.rs` entry, `scripts/mutation-accepted.txt:212`):
  ```rust
  pub fn show_habit(&mut self, habit: taskboard_domain::HabitId) -> Vec<FlowOutcome> {
      self.replace_root(ViewId::Today);
      self.focused_habit = Some(habit);
      self.focused_task = None;
      vec![FlowOutcome::RefreshNow]
  }
  ```
  (the `focus_today` + `activate_habit_row` composition — the walk
  landing's exclusivity law in one intent).
- **`crates/taskboard-ui-slint/src/adapter/interpret.rs`** — two arms
  beside the `ShowTask` arms (lines 1259-1271):
  - `(_, UiEffect::ShowTracked) if self.kiosk => Vec::new()` (typed
    refusal; the affordance is absent on kiosk anyway — defense in
    depth);
  - `(_, UiEffect::ShowTracked) =>` capture
    `let before = self.view_state.walk_focus();`, load state, match
    `presentation::tracking_chip(&state)`:
    `RowSubject::Task(t)` → `self.view_state.show_task(&state, t)`;
    `RowSubject::Habit(h)` → `self.view_state.show_habit(h)`;
    `None` → `Vec::new()`; then `apply_outcomes`,
    `self.push_focus_scroll_hint(window, before)` (the focus-into-view
    seam — the hint resolves the board column/row or the Today habit
    slot), `finish_mutation`.
  - `UiEffect::ShowTracked` joins the `leaving` settle list
    (interpret.rs ~line 46-56) beside `FocusBoard`: a held edit/move
    flow settles before the jump (settle-on-None is a no-op).
  - Stale-subject inertness is `show_task`'s own rule (empty outcomes)
    and reconcile's cursor re-validation for habits — no new guard.
- **`crates/taskboard-ui-slint/src/adapter/seams/toolbar.rs`** — new
  seam `install_seam!(window: window.on_tracking_pill_clicked, ...)
  // slint: tracking-pill-clicked` routing
  `a.route(&window, ActionId::NavShowTracked)` (the
  `on_toolbar_inbox_clicked` shape). The pill STOP needs NO new seam:
  the toolbar forwards to the existing `tracking-chip-stop-clicked`
  callback (`adapter/seams/tracking.rs:49` unchanged).

Flow-table/matrix tests (`flow_table_tests.rs`,
`inventory/modal_dismiss_reachability.rs`) re-verified for the new
Nav-class effect.

### 1.3 `#1707` — Toolbar pill + status-bar relocation (Slint)

- **`crates/taskboard-ui-slint/ui/compositions/toolbar.slint`**:
  - new `in property <bool> tracking-pill-visible: false;` and
    `callback tracking-pill-clicked();` / `callback
    tracking-pill-stop-clicked();` (beside lines 31-34);
  - new `ActionChip` mount between the inbox chip (ends line 98) and
    the menu-button comment block (line 100):
    ```slint
    if (root.compact == false && root.tracking-pill-visible): tracking-pill := ActionChip {
        interactive: true;
        keyboard-activatable: false;   // the inbox chip's no-tab-stop grammar
        text: <pushed pill text>;
        tone: Tone.info;
        fit-height: true;
        chip-background: Theme.surface-raised;
        a11y-label: "Tracked subject, click to jump";
        description: "Shows what is being tracked; click jumps to it, the square beside it stops";
        invoked => { root.tracking-pill-clicked(); }
    }
    ```
    immediately followed by the stop `TouchArea` — a verbatim port of
    the status bar's stop block (`status-bar.slint:404-435`: bare
    `TouchArea`, `accessible-role: button`, `accessible-label: "Stop
    tracking"`, `IconKind.stop`, hover lift), emitting
    `root.tracking-pill-stop-clicked()`;
  - the pill's text binds the SAME pushed string the status chip
    reads (the "title · elapsed" phrase re-pushed on the wall-minute
    repaint) — forwarded from app-window; no new string derivation.
- **`crates/taskboard-ui-slint/ui/app-window.slint`**:
  - `in-out property <bool> tracking-pill-visible: false;` beside the
    chip properties (lines 429-431);
  - a derived property
    `in-out property <bool> tracking-pill-shown: root.tracking-pill-visible && Responsive.current-breakpoint != Breakpoint.compact;`
    (the D-1 breakpoint gate; the kiosk gate already rode the model
    push);
  - the Toolbar mount (lines 689-699) forwards
    `tracking-pill-visible: root.tracking-pill-visible;`,
    the pill text (the existing `tracking-chip` string property),
    and the two callbacks — `tracking-pill-stop-clicked() =>
    root.tracking-chip-stop-clicked();` (the D-2 reuse);
  - the StatusBar mount (lines 1071-1073) forwards the relocated
    halves:
    `tracking-chip-visible: root.tracking-chip-visible && !root.tracking-pill-shown;`
    and
    `tracking-chip-action-visible: root.tracking-chip-action-visible && !root.tracking-pill-shown;`
    — the status-bar composition itself is untouched.
- **`crates/taskboard-ui-slint/src/models.rs`** (beside the chip push,
  lines 3565-3580):
  `window.set_tracking_pill_visible(tracking.is_some() && presentation::tracking_pill_visible(kiosk));`
  — models.rs and menu.rs carry zero `scripts/mutation-accepted.txt`
  entries, so the insert shifts nothing.

### 1.4 `#1707` — Tracked-card highlight (`task-card.slint`, `models.rs`)

- **`crates/taskboard-ui-slint/src/models.rs`**: `TaskCardModel` gains
  `tracked: bool` — populated in `task_card_model` (line 3764+) from
  the existing `tracked_here` parameter (one fact, two render halves:
  the play/stop control's shown state and the accent). models.rs has
  zero pinned entries.
- **`crates/taskboard-ui-slint/ui/widgets/task-card.slint`**:
  - `TaskCardModel` struct gains `tracked: bool,` (beside
    `track-state`, line 106);
  - the card `Rectangle` (the ring block, lines 176-190) gains the
    accent as a FIRST child (painted under the content layout):
    ```slint
    if (root.model.tracked && !root.model.done): Rectangle {
        x: 0;
        y: Theme.radius-medium;
        height: parent.height - 2 * Theme.radius-medium;
        width: Theme.focus-ring-width * 2;
        border-radius: self.width / 2;
        background: Semantic.sync-active;
    }
    ```
    (D-4: the vertical inset avoids `clip: true`; the accent coexists
    with the selection ring, hover lift, and anchor doubling —
    distinct token, distinct geometry.)

### 1.5 `#1104` + `#938` (Ruling 43a) — Menu vocabulary (`menu.rs`, `presentation.rs`)

- **`crates/taskboard-ui-slint/src/menu.rs`**:
  - `pub enum LabelCheck { Unchecked, Checked, Mixed }` (D-7) and
    `pub struct LabelRowInput { pub id: LabelId, pub title: String,
    pub color: taskboard_domain::Color, pub check: LabelCheck, pub
    commandable: bool }` — the projection's input vocabulary;
  - `MenuEntry` (lines 23-43) gains `pub check: Option<LabelCheck>`
    and `pub swatch: Option<taskboard_domain::Color>` — every literal
    constructor updated to `None`/`None`: `row()` (line 152-165), the
    group-page parents (192-199), the task family parents (412-419),
    the habit Convert parent (534-541);
  - `TaskMenuGroup::Labels` variant: `ALL` (line 71-76) gains `Labels`
    LAST; `label()` (line 80-87) → `"Labels"`;
  - `pub fn labels_submenu_page(rows: &[LabelRowInput], kiosk: bool)
    -> Vec<MenuEntry>` — one row per input in order:
    `MenuEntry { action: None, label: Cow::Owned(title),
    description: "Toggles this label on the subject", enabled:
    commandable && !kiosk, hint: Vec::new(), submenu: None, check:
    Some(check), swatch: Some(color) }` — and NOTHING after the
    leaves (the original text's trailing Manage row is DROPPED with
    D-11, 2026-12-04 operator ruling; the landed signature has no
    `keymap`/`chain` parameters — no hint resolution is owed);
  - `task_context_page` (lines 351-425) gains a final parameter
    `labels: &[LabelRowInput]`: the family loop (line 408-420) renders
    the `Labels ▸` parent iff `!labels.is_empty()` (the empty-page
    cascade, D-5), after the other families, before the delete pin —
    all existing callers pass `&[]` (the habit path untouched);
  - `pub fn multi_context_page(keymap, chain, ids, states, labels:
    &[LabelRowInput]) -> Vec<MenuEntry>` — `object_entries` over the
    ids, the `Labels ▸` parent inserted before the pinned
    `TaskDelete` row (`TASK_CONTEXT_MULTI`, lines 450-454, stays the
    named source of truth; the delete pin is BF-W-N2);
  - `task_submenu_page` (lines 258-282) returns `Vec::new()` for
    `TaskMenuGroup::Labels` (the family is engine-derived, never a
    registry walk — `activate_submenu` composes the page itself).
- **`crates/taskboard-ui-slint/src/presentation.rs`**: `label_menu_rows`
  (§1.1) maps the fold into `menu::LabelRowInput`s. menu.rs carries
  zero `scripts/mutation-accepted.txt` entries — free to edit.

Menu.rs tests: the Labels parent's family-order position (last, before
delete), the empty-roster cascade, the page's leaf-only shape (the
Manage-row test DROPPED with D-11, 2026-12-04 operator ruling), the
single-subject page's never-
mixed invariant, kiosk grey verdicts, and the existing T-3/T-5 family
contracts extended to the new family.

### 1.6 `#1104` — Row anatomy (Slint)

- **`crates/taskboard-ui-slint/ui/widgets/menu-row.slint`**:
  - `in property <bool> has-swatch: false;` `in property <color>
    swatch;` — a leading swatch square in the layout (before the
    label), the `ActionChip` swatch geometry (`Theme.space-2` square,
    `Theme.radius-small`, conditional slot like the leading-glyph
    slot at lines 140-162);
  - `in property <bool> mixed: false;` — beside the check glyph block
    (lines 176-185): `if (root.mixed): Path { commands: "M 3 6 L 9 6";
    stroke: Theme.text-secondary; ... }` (the same 12×12 viewbox
    grammar as the check); `selected` and `mixed` are never both true
    (the builder guarantees);
  - a11y posture unchanged (the button role + registry label — the
    dropdown `selected` glyph's existing precedent carries no a11y
    state either; recorded).
- **`crates/taskboard-ui-slint/ui/compositions/action-menu.slint`**:
  - `MenuEntryModel` (lines 35-47) gains `check-state: int`,
    `has-swatch: bool`, `swatch: color`;
  - the row loop (lines 238-303) forwards the three to `MenuRow`
    (`has-swatch: entry.has-swatch; swatch: entry.swatch; selected:
    entry.check-state == 1; mixed: entry.check-state == 2;`).
- **`crates/taskboard-ui-slint/src/adapter/sync.rs`**: `menu_model`
  maps `entry.check` → 0/1/2, `entry.swatch` →
  `models::swatch_hex(...)` (the `pub(crate)` helper, models.rs
  ~3494) — the D-12 seam law.

### 1.7 `#1104` — Adapter composition, toggle arm, re-projection

- **`crates/taskboard-ui-slint/src/adapter/seams/context.rs`**:
  - the single-subject branch (lines 159-185): before
    `task_context_page`, compute
    `let labels = subjects-of(menu_row_subject) → presentation::label_menu_rows(&state, &subjects)`
    (empty for `RowSubject::Habit`/`None`), pass to the builder;
  - the multi branch (lines 111-148): build the page with
    `menu::multi_context_page(...)` over
    `label_menu_rows(&state, &selection members)` (the anchor's board
    roster, D-6).
- **`crates/taskboard-ui-slint/src/adapter/effects.rs`**:
  - `activate_submenu` (lines 597-648) gains the
    `Submenu::Task(TaskMenuGroup::Labels)` arm: derive the subject vec
    (`MenuSubject::Single(t)` → `[t]`; `MenuSubject::Selection(m)` →
    m), call `presentation::label_menu_rows`, mount the side table
    `self.menu_label_ids = rows.iter().map(|r| r.id).collect()`,
    `self.menu_entries = menu::labels_submenu_page(&rows, self.kiosk)`,
    then the common tail (`len`, `sync_menu_models`,
    `finish_mutation`);
  - `apply_close_menu` (~lines 560-585) clears `menu_label_ids` (the
    reset-at-every-close law);
  - `invoke_entry` (lines 651-672) gains the labels arm BEFORE the
    parent/leaf logic:
    ```rust
    if self.shell.menu.task_group == Some(crate::menu::TaskMenuGroup::Labels)
        && let Some(&label) = self.menu_label_ids.get(index) {
        self.toggle_menu_label(window, label);
        return;   // the menu stays open (D-8) — no apply_close_menu
    }
    ```
  - new `fn toggle_menu_label(&mut self, window, label: LabelId)`:
    resolve the subjects (`MenuSubject::Single`/`Selection`; `None` →
    inert), re-read the row's CURRENT check over fresh state
    (`checked_by_all = subjects.iter().all(|t| live_labels.contains)`) —
    D-8/D-9: `checked_by_all` → `UnassignLabel { task, label }` per
    member; otherwise `AssignLabel { task, label }` per member; each
    via `self.commands.try_send(...)` (the chip-unassign logging
    convention); `finish_mutation(window)`. Kiosk guard first:
    `if self.kiosk { return; }` (defense in depth — the rows already
    render greyed).
- **`crates/taskboard-ui-slint/src/adapter/` (refresh pass)**: the
  labels-page adoption — widen `reproject_open_menu` (lines 859-886):
  after the existing habit-subject early-return, a new arm fires when
  `self.shell.menu.task_group == Some(TaskMenuGroup::Labels)`:
  re-derive the ACTIVE page exactly as `activate_submenu`'s Labels arm
  (fresh `label_menu_rows`, rebuild `menu_label_ids`, clamp
  `menu.selected` to the new length, `sync_menu_models`) — the #1008
  seam's second adoption (the check state is engine state and must not
  go stale; the D-1 built-once pin is waived ONLY for this page). The
  refresh pass calls it once per pass while the labels page is open
  (a roster scan is cheap; the page is small).
- **`crates/taskboard-ui-slint/src/adapter/mod.rs`**: the
  `menu_label_ids: Vec<taskboard_domain::LabelId>` field on
  `Adapter` (beside the menu fields the cursor indexes,
  `adapter/mod.rs:450` region), initialized empty.
- **`crates/taskboard-ui-slint/tests/inventory/seam_inventory.rs`**:
  +1 row for `// slint: tracking-pill-clicked`.

## 2. Structural Inventory & Mutation-Accepted Audit

1. **`widget_policy_inventory.rs`**: no new raw `TouchArea` outside
   the sanctioned grammar — the pill stop is the status-bar stop's
   verbatim port (the D-T16 bare-TouchArea precedent); the MenuRow
   swatch is a plain `Rectangle` + `Path` glyphs (no interaction
   surface).
2. **`ui_purity_inventory.rs`**: zero business logic in Slint —
   `tracking-pill-visible`, the pill text, `tracked`, `check-state`,
   and `swatch` are all pushed from Rust; the app-window
   `tracking-pill-shown` derivation is breakpoint chrome (the
   toolbar's `compact` binding precedent).
3. **`view_mount_inventory.rs` & `seam_inventory.rs`**: new callback
   `tracking-pill-clicked` paired with `install_seam!(...
   on_tracking_pill_clicked, ... // slint: tracking-pill-clicked)`;
   the stop re-uses `tracking-chip-stop-clicked` (no new seam);
   `menu_label_ids` is adapter-side state, not a seam.
4. **`keymap_snapshots.rs` inventory**: unchanged — `NavShowTracked`
   carries no preset rows (`ContextId::Palette`, `menu_group: None`,
   D-3).
5. **`scripts/mutation-accepted.txt` line-shift audit**:
   - **`presentation.rs`** (74 pinned entries, highest pinned line
     8899): all new helpers appended **below line 9066**, immediately
     before `#[cfg(test)]` at line 9067 → **zero shifts**. The
     `TrackingChip` struct (line 1611) and `tracking_chip` (1624) are
     NOT touched (the pill wraps the existing derivation).
   - **`view_state.rs`** (1 pinned entry:
     `scripts/mutation-accepted.txt:212` pins `view_state.rs:1912:72`):
     `show_habit` inserted after `show_task` (line 2111) → **below the
     pinned line, zero shifts**. Nothing above line 1912 may be
     edited; stage 2 MUST NOT touch `WalkFocus`/`walk_focus`
     (lines ~1440-1453).
   - **`menu.rs`, `models.rs`, `actions.rs`, `router.rs`,
     `adapter/*`**: zero pinned entries → free to edit in place.
   - Net expected diff to `scripts/mutation-accepted.txt`: **none**.
     Stage 2 verifies with the sweep's line-report (`cargo mutants`
     not required for the audit; the pins are checked by the sweep
     lanes at their own cadence).

## 3. Golden PNG Impact Analysis

Pill-visible rule: desktop, design-logical width ≥ 720
(`responsive.rs:21-22` — Compact < 720 ≤ Regular < 1440 ≤ Expansive),
fixture carries an open tracking entry, toolbar band visible in the
capture. Accent rule: any breakpoint where the tracked card/row
renders, kiosk included (display-only).

- **Expected to update (pill; the fixture's open task-1 entry, 12m,
  feeds every enriched golden)** — 37 rows:
  `action-menu-1.0-1000`, `action-menu-1.0-1500`,
  `board-drag-indicator-1.0-1000`, `board-light-1.0-1000`,
  `board-light-0.5-600`, `board-0.5-600` (logical 1200),
  `board-0.5-1000` (logical 2000), `board-0.5-1500` (logical 3000),
  `capture-overlay-1.0-1000`, `capture-overlay-1.0-1500`,
  `confirm-strip-danger-1.0-1000`, `confirm-strip-success-1.0-1000`,
  `due-editor-datepicker-1.0-1000`, `focus-overlay-1.0-1000`,
  `focus-overlay-light-1.0-1000`, `labels-form-open-1.0-1000`,
  `labels-overlay-1.0-1000`, `plan-next-day-1.0-1000`,
  `plan-next-day-1.0-1500`, `recur-editor-detach-armed-1.0-1000`,
  `recur-editor-modal-1.0-1000`, `review-ledger-1.0-1000`,
  `search-palette-1.0-1000`, `search-palette-empty-1.0-1000`,
  `search-palette-1.0-1500`, `settings-1.0-1000`,
  `settings-light-1.0-1000`, `settings-1.0-1500`,
  `task-view-focus-cell-1.0-900`, `task-view-light-1.0-1000`,
  `task-view-overdue-banner-1.0-1000`, `task-view-0.5-500`,
  `task-view-0.5-900`, `today-habits-1.0-1000`,
  `today-light-1.0-1000`, `track-entries-1.0-1000`,
  `today-0.5-600`, `today-0.5-1000`, `today-0.5-1500`,
  `today-two-column-1.0-1600`, `today-two-column-light-1.0-1600`.
- **Expected to update (accent only; pill absent — compact or
  kiosk)**: every remaining `board-*` row at logical < 720
  (`board-3.0-600`, `board-3.0-1000`, `board-3.0-1500`,
  `board-1.5-1000`, `board-2.0-1000` — task-1's card in stack a),
  `today-1.5-1000`, `today-2.0-1000`, `today-3.0-600`,
  `today-3.0-1000`, `today-3.0-1500` (the tracked row in the today
  matrix), `kiosk-board-0.5-1000`, `kiosk-today-0.5-1000`,
  `today-habits-kiosk-0.5-1000` (the accent is display-only and
  renders on kiosk; the pill does not).
- **Verify at stage 2** (the capture may cover the chrome band):
  `review-walk-1.0-1000/1500/600` (full-window walk takeover; the
  fixture DOES carry an open entry — regen-pass diff decides).
- **Expected NOT to change**: `board-empty-1.0-1000` and
  `today-empty-1.0-1000` (`empty_board_state` — no entries),
  `review-empty-1.0-1000`, `review-empty-light-1.0-1000` (tracking
  cleared in the fixture), `alarm-window-*` (separate window, no
  toolbar), `icon-probe-*` (probe composition), `notification-3.0-1000`
  (compact logical width, notification surface), all `labels-*`
  overlay PIXELS beyond the toolbar band (the overlay itself is
  untouched), the existing `action-menu-*` submenu CONTENT (the
  golden opens the app menu, not the task context menu — D-5's parent
  never renders there).
- **Recommended NEW golden** (P2): `labels-submenu-1.0-1000.png` —
  the task card context menu with the Labels page invoked (swatch rows
  + tri-state checks; the trailing Manage row the original text named
  is DROPPED with D-11, 2026-12-04 operator ruling). Capture recipe: the
  enriched fixture at 1.0/1000, the driver's right-button press on a
  board card (the `menu_shell_probe` idiom — the context seam acts on
  the press), then the two-tier walk idiom (`capture_action_menu`,
  `golden_visuals.rs:1902-1930`) advanced to the Labels parent;
  manifest upsert via the `TASKBOARD_REGEN_GOLDENS=1` pass.
- The re-baseline lands as its own commit (the `75a0b114` precedent)
  with a `docs/ux-surface-census.org` diff note.

## 4. TDD Implementation Order (Stage 2)

1. **Presentation folds** (`presentation.rs`, appended below 9066):
   unit tests then `tracking_pill_visible`, `tracked_card`,
   `label_menu_rows` (the `MANAGE_LABELS_ROW_DESCRIPTION` item is
   DROPPED with D-11, 2026-12-04 operator ruling).
2. **Menu vocabulary** (`menu.rs`): `LabelCheck`, `LabelRowInput`,
   `MenuEntry.check/swatch` (all constructors), `TaskMenuGroup::Labels`,
   `labels_submenu_page`, `task_context_page`'s `labels` parameter,
   `multi_context_page`, the `task_submenu_page` Labels guard — with
   the menu tests (family order, cascade, leaf-only page (the trailing
   Manage assertions DROPPED with D-11), never-mixed,
   kiosk greys) updated first (the failing-test law: a new failing test
   is as likely a production bug as a test bug).
3. **Jump machinery**: `view_state::show_habit` + test; then
   `actions.rs`/`router.rs`/`interpret.rs` (NavShowTracked,
   ShowTracked, the interpret arm, the leaving-settle join) +
   `adapter/seams/toolbar.rs` seam; `flow_table_tests` /
   `modal_dismiss_reachability` re-verified.
4. **Slint chrome**: `toolbar.slint` pill + stop port;
   `app-window.slint` forwards + relocation binding; `models.rs`
   pill push; `task-card.slint` accent + `TaskCardModel.tracked`.
5. **Labels submenu UI**: `menu-row.slint` (swatch + mixed),
   `action-menu.slint` (`MenuEntryModel` + forwards),
   `sync.rs::menu_model` mapping.
6. **Adapter composition**: `menu_label_ids` field; the multi and
   single branches pass label rows; `activate_submenu` Labels arm;
   `invoke_entry` toggle arm + `toggle_menu_label`; `apply_close_menu`
   clear; `reproject_open_menu` labels adoption + the refresh-pass
   call; kiosk greys.
7. **`seam_inventory.rs`** +1 row; the 12 journey tests in
   `crates/taskboard-ui-slint/tests/journeys/m2b_tracking_pill_and_labels_journeys.rs`
   (the UX plan §8 list, step-ID-named).
8. **`scripts/mutation-accepted.txt`**: verify zero shifts (§2's
   audit); no edit expected.
9. **Goldens**: `TASKBOARD_REGEN_GOLDENS=1` pass over the §3 set +
   census update (`docs/ux-surface-census.org`).
10. **Verification gates** (every cargo command through
    `scripts/memory-gate.sh`):
    - `scripts/ux-coverage.sh .artifacts/plans/2026-12-03-m2b-tracking-pill-and-labels-submenu-ux-plan.md --gate`
      (must exit 0 once the journey tests land)
    - `scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint -p taskboard-domain`
    - `scripts/memory-gate.sh cargo clippy --workspace --all-targets -- -D warnings`
    - pre-commit hooks clean on every commit (never `--no-verify`).

## 5. Work Items × Issues

| Work item | Issue | Ruling |
|---|---|---|
| §1.1-1.4 (pill, jump, stop, relocation, accent) | `#1707` | 41b |
| §1.5-1.7 (Labels submenu, tri-state; the Manage row DROPPED 2026-12-04) | `#1104` + `#938` | 43a (the submenu supersedes `#938`'s standalone-row idea; the Manage entry is DROPPED by the 2026-12-04 operator ruling — `#938` closes as superseded) |
