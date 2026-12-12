# M3b Vi Editor Ladder UX Journey Plan — Normal mode inside the description editor (#691)

- **Date**: 2026-12-04
- **Kind**: UX journey plan — user stories, journeys, flows, wiring
  contract for making the vi preset's editor command table reachable
  (editor-Normal inside the description editor). No implementation
  decisions beyond the command contract.
- **Origin**: backlog issue #691 (origin plan
  `.artifacts/plans/2026-11-07-ui-r5-keybind-scopes-plan.md` §5 D-KS3,
  deviation 4); the M3b design round (round map in the sibling
  implementation plan).
- **Status**: RULED (operator, 2026-12-04) — R-1(a), R-2(a), R-3
  decided below; the sibling implementation plan is dispatchable.
- **Surfaces touched**: the description editor (task AND habit
  subjects — `Flow::EditDescription { subject: EditSubject }`), the
  keymap presets (vi only), the key doorway's scope arms
  (`src/adapter/sync.rs`), `src/keyscope.rs` (the editor table's
  arming), the mode pill echo.
- **Platform scope**: desktop (the description editor and the vi
  preset are desktop surfaces; kiosk has no editor).

## 1. Scope & goals

What the vi user can do that they couldn't: inside the description
editor, press Escape to enter an editor-Normal mode where the shipped
ladder — `h l j k` (caret/line motions), `0 $` (line ends), `x`
(delete forward), `i` (back to insert) — actually drives the buffer,
instead of the ladder being dead units-tested data
(`crates/taskboard-ui-slint/src/keyscope.rs:493–525`).

Scope discipline:

- **The description editor only** (R-3): the title/create-row/capture
  fields keep today's contract (Escape settles the flow). The editor
  table arms on `Flow::EditDescription` + editor focus today
  (`src/adapter/sync.rs:590–619`); this plan does not widen the arming.
- **The emacs and standard presets are unchanged.** The emacs editor
  table's bindings are chords (`Ctrl+…`, `Alt+…`,
  `Ctrl+c …` sequences) which pass the printable monopoly today and
  are already reachable in Insert mode; the monopoly
  (`crates/taskboard-ui-slint/src/keyscope.rs`, `monopoly_declines`)
  claims only bare monopolizable printables. Only the vi strip's bare
  letters are dead.
- **No new engine verbs.** The ladder is presentation-local arithmetic
  (`keyscope::apply_editor_command`); the commit path stays the
  description funnel (`commit_description` → the existing
  `UpdateTask`/`UpdateHabit` masks). §7 has no `StateCommand` rows.

## 2. Capability × surface matrix

| Capability | Board | TaskDetail | Today | Review | Settings | Capture | CLI |
|---|---|---|---|---|---|---|---|
| description.edit-ladder-motion | — | E (US-1, desktop, vi preset) | — | — | — | — | — |
| description.edit-ladder-delete | — | E (US-2, desktop, vi preset) | — | — | — | — | — |
| description.editor-normal-enter | — | E (US-1/S2, desktop, vi preset) | — | — | — | — | — |
| description.discard | — | E (US-3, desktop) | — | — | — | — | — |
| description.commit | — | E (US-4, desktop) | — | — | — | — | — |

**Rulings** (every deliberate absence):

| ID | Ruling | Reason | Home |
|---|---|---|---|
| R-1 | **DECIDED (a)** — preset-aware: Escape inside the armed vi description editor arms editor-Normal, 2026-12-04 | Option (a) was recommended: vi's Escape steps Insert→editor-Normal; the vim-true reading; the D-KS2 monopoly doc already anticipates it ("keeping the vi preset's Normal-mode editor ladder reachable"). Option (b) editor-local sub-state with an invented chord; option (c) conscious deferral — neither taken. Operator wording: "R-1 = (a) Escape inside the armed description editor arms editor-Normal" | this plan §3 US-1/S2; consequence rows in the sibling implementation plan |
| R-2 | **DECIDED (a)** — a second Escape discards the pending insert, 2026-12-04 | Option (a) was recommended: the existing `ModeNormal` funnel resolves again from the masked editor-Normal chain and `interpret_description`'s `SetMode(Normal)` arm discards — no new verb, muscle memory preserved (two-step instead of one). Options (b) emacs twin chord / (c) no explicit discard — not taken. Operator wording: "R-2 = (a) a second Escape discards the pending insert" | this plan US-3 |
| R-3 | **DECIDED** — ladder scope: description editor only, 2026-12-04 | The recommendation kept: the editor table arms on `Flow::EditDescription` only today; widening to title/create/capture flows re-opens their Escape contracts for no filed need. Operator wording: "R-3 scope = description editor only (the recommendation)". Generalization stays a fresh plan if ever wanted | this plan §1 |

Consequences of R-1(a) recorded here (they bind the implementation
plan):

- The pinned journey
  `the_vi_editor_keeps_its_printables_and_the_escape_funnel`
  (`tests/journeys/review_walk_journeys.rs:1811`) is REWRITTEN for vi:
  printables still type in Insert (the monopoly untouched); Escape now
  arms editor-Normal; the second Escape discards; Return still commits.
  The pin's law survives in strengthened form — it is not weakened.
- The keymap pin `Escape still resolves ModeNormal from ViInsert`
  (`src/keymap/mod.rs:1003–1036`, the picker-context test) is UNTOUCHED:
  the carve lives in the key doorway's arming (a `D-KS4`-shaped
  adapter arm ahead of the resolver), not in the preset rows. The vi
  `(ModeNormal, ViInsert, Escape)` row (`presets.rs:970`) keeps its
  spelling; the doorway intercepts only in the armed-editor state.
- The D20 pull (`text_focus > 0 && mode != Insert → SetMode(Insert)`,
  `src/adapter/sync.rs:376–380`) gains one carve: while the armed
  editor holds editor-Normal, the pull does not fire (otherwise the
  mode would snap back to Insert and the ladder would starve again).
- The vi-Normal app grammar (`Z Q` quit, `:` menu, `u` undo —
  `presets.rs:1960–1975`) must NOT leak into editor-Normal: the new
  masking `EditorNormal` scope head owns the chain there (see §6
  W-1); the editor table consumes the ladder letters before the
  resolver ever sees them, and the mask starves everything else except
  its own Escape/Return rows.

## 3. User stories

### US-1 — Move the caret and lines with the vi motions

- **Story**: As a vi-preset desktop user I want `h l j k 0 $` to move
  the caret in the description editor after I press Escape so that
  editing long descriptions works like every other vi surface I use.
- **Platforms**: desktop
- **Entry points**: the description editor armed
  (`Flow::EditDescription`; the detail view's edit affordance or the
  `detail.edit-description` keybinding); then Escape (the
  editor-Normal arm).
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given the editor armed in Insert with a multi-line buffer,
    When Escape then `h`/`l` fire, Then the caret moves one character
    and the buffer is untouched — verified by journey test (typed
    outcome: the editor scope's command seam generation/mirror, never
    label text).
  - AC-2: Given editor-Normal, When `j`/`k`/`0`/`$` fire, Then the
    logical-line motion lands (the documented `keyscope` leniencies:
    logical lines, no newline join) — verified by journey test.

### US-2 — Delete forward with `x` and return to Insert with `i`

- **Story**: As a vi-preset desktop user I want `x` to delete the
  character under the caret and `i` to put me back into typing so that
  the Normal round-trip is complete.
- **Platforms**: desktop
- **Entry points**: editor-Normal (as US-1).
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given editor-Normal with a non-empty buffer, When `x` fires,
    Then the buffer shrinks by the character at the caret (the command
    seam's replacement text) — verified by journey test.
  - AC-2: Given editor-Normal, When `i` fires, Then the mode returns
    to Insert and bare printables type again — verified by journey
    test (mode + a printable landing in the buffer).

### US-3 — Discard from editor-Normal

- **Story**: As a vi-preset desktop user I want a second Escape to
  discard the edit so that leaving the editor without committing stays
  one familiar key away.
- **Platforms**: desktop
- **Entry points**: editor-Normal; Escape again.
- **Priority**: P1 (the escape path of the whole feature — the P1
  slice rule).
- **Acceptance**:
  - AC-1: Given editor-Normal with a half-edited buffer, When Escape
    fires again, Then the flow settles through the existing
    `SetMode(Normal)` arm (`interpret_description` → `discard_edit`)
    with zero commands dispatched and the editor unmounts — verified
    by journey test.
  - AC-2: Given editor-Normal, When focus is stolen (an outside
    click), Then the settle rule applies as today (commit non-empty /
    discard empty — the round-3 D15 law is unchanged) — verified by
    the existing settle journey re-run.

### US-4 — Commit from editor-Normal

- **Story**: As a vi-preset desktop user I want Return to commit from
  editor-Normal so that I do not have to step back through `i` to
  finish.
- **Platforms**: desktop
- **Entry points**: editor-Normal; Return (the field's `accepted`
  funnel — the resolver must yield it).
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given editor-Normal with a non-empty buffer, When Return
    fires, Then the description commits through the existing funnel
    (the exact `UpdateTask`/`UpdateHabit` mask with the buffer
    verbatim) and the editor unmounts — verified by journey test.

### US-5 — The other presets and flows keep their contracts

- **Story**: As a standard/emacs-preset user (or a vi user in any
  OTHER text flow) I want Escape to settle the editor exactly as
  today so that nothing about my muscle memory moves.
- **Platforms**: desktop
- **Entry points**: every text flow EXCEPT the armed vi description
  editor; the emacs editor table's chords inside the description
  editor (unchanged and reachable today).
- **Priority**: P1 (the no-regression half of the slice).
- **Acceptance**:
  - AC-1: Given the description editor armed under Standard or Emacs,
    When Escape fires, Then the flow discards today-style (one
    Escape) — verified by journey test (per preset).
  - AC-2: Given the emacs preset in the description editor, When
    `Ctrl+b` fires in Insert, Then the caret moves (the emacs table's
    reachability pin — today's behavior, kept) — verified by journey
    test.

## 4. Journey specs

### US-1 — vi motions in editor-Normal

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-1/S1 | Task detail, description editor armed (Insert) | type text | — (the field's own input; the printable monopoly) | buffer grows; mode pill shows Insert | Escape arms editor-Normal (US-1/S2); outside click settles (US-3/AC-2) |
| US-1/S2 | Editor armed, vi preset | press Escape | the doorway's editor-Normal arm (new, W-1) — NOT the `ModeNormal` resolver row | mode pill shows Normal; editor stays mounted and focused; the ladder arms | A second Escape discards (US-3/S1) |
| US-1/S3 | Editor in Normal | press `h` / `l` | `editor_scope_arm` → `EditorCommand::CursorBackward/Forward` → the command seam (`command-code`/`command-cursor` generation) | caret moves one char; buffer byte-identical | An un-ladder key is starved by the `EditorNormal` mask (no misfire) |
| US-1/S4 | Editor in Normal | press `j` / `k` / `0` / `$` | `EditorCommand::LineDown/Up/LineStart/LineEnd` | caret lands per the logical-line law | same mask |

### US-2 — x and i

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-2/S1 | Editor in Normal | press `x` | `EditorCommand::DeleteForward` → command seam replacement | the character at the caret leaves the buffer | `x` on an empty buffer is a no-op (the arithmetic's documented shape) |
| US-2/S2 | Editor in Normal | press `i` | the `EnterInsert` arm (new adapter half, W-2) → `UiEffect::SetMode(Mode::Insert)` | mode pill shows Insert; printables type again | Escape re-arms Normal |

### US-3 — discard from Normal

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-3/S1 | Editor in Normal | press Escape | `ActionId::ModeNormal` (the existing funnel, resolved from the masked chain) → `UiEffect::SetMode(Mode::Normal)` → `discard_edit()` | zero commands; flow ends; editor unmounts; focus restores (the focus-restoration law) | This step IS the escape path |

### US-4 — commit from Normal

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-4/S1 | Editor in Normal | press Return | the field's `accepted` funnel (resolver yields — the mask binds no Return row) → `commit_description()` | the exact `UpdateTask`/`UpdateHabit` description mask; editor unmounts | An empty buffer commits the clear (`Some("")`) exactly as today's Return does — the documented funnel shape |

### US-5 — other presets and flows unchanged

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-5/S1 | Description editor, Standard/Emacs | press Escape | `ActionId::ModeNormal` (today's row) → `discard_edit()` | one-Escape discard as today | today's paths |
| US-5/S2 | Description editor, Emacs, Insert | press `Ctrl+b` | `editor_scope_arm` → `EditorCommand::CursorBackward` | caret moves (today's reachability, pinned) | Escape settles as US-5/S1 |
| US-5/S3 | Title / create-row / capture flows, vi | press Escape | `ActionId::ModeNormal` (today's rows) | today's settle — the editor-Normal arm does NOT fire outside `Flow::EditDescription` | today's paths |

## 5. Interaction flows

```mermaid
flowchart TD
    Open[Edit description] --> Insert[Flow::EditDescription / Mode::Insert]
    Insert -->|printables| Insert
    Insert -->|Escape, vi| Normal[Editor-Normal: mode Normal, editor mounted]
    Normal -->|h l j k 0 dollar x| Normal
    Normal -->|i| Insert
    Normal -->|Return| Commit[commit_description / exact Update mask]
    Normal -->|Escape again| Discard[discard_edit / zero commands]
    Insert -->|Escape, standard/emacs| Discard
    Insert -->|outside click| Settle[settle rule: commit non-empty / discard empty]
    Normal -->|outside click| Settle
```

State machine (the editor's mode machine under R-1(a)/R-2(a); the
`EditorNormal` mask is armed exactly while `Flow::EditDescription` +
editor focus + `Mode::Normal` + vi preset):

```mermaid
stateDiagram-v2
    [*] --> Insert : begin_edit_description
    Insert --> Insert : printable (monopoly)
    Insert --> EditorNormal : Escape (vi doorway arm)
    EditorNormal --> EditorNormal : ladder letters (editor table)
    EditorNormal --> Insert : i (EnterInsert arm)
    EditorNormal --> [*] : Escape again (ModeNormal funnel)
    Insert --> [*] : Escape (standard/emacs: today's discard)
    EditorNormal --> [*] : Return (accepted funnel)
    Insert --> [*] : focus loss (settle rule)
    EditorNormal --> [*] : focus loss (settle rule)
```

## 6. Wiring inventory

| ID | Surface file | Widget | Callback | Adapter seam | ActionId | Commands | Row addressing | Journey steps | Test |
|---|---|---|---|---|---|---|---|---|---|
| W-1 | src/adapter/sync.rs (key doorway) + src/keyscope.rs | — (adapter arm + pure scope helper; no .slint surface) | — | `editor_normal_arm(window, stroke)` (new `D-KS4`-shaped arm ahead of the resolver) + `keyscope::editor_normal_arms(...)` pure predicate + the masking `ContextId::EditorNormal` head in `scope_stack` | ActionId::ModeNormal | — no command (the discard dispatches nothing) | the armed subject rides `Flow::EditDescription { subject }` (the second Escape re-resolves the existing `ModeNormal` — no new id) | US-1/S1, US-1/S2, US-3/S1 | crates/taskboard-ui-slint/tests/journeys/m3b_vi_editor_ladder_journeys.rs::us1_s1_printables_type_in_insert; crates/taskboard-ui-slint/tests/journeys/m3b_vi_editor_ladder_journeys.rs::us1_s2_escape_arms_editor_normal_in_vi; crates/taskboard-ui-slint/tests/journeys/m3b_vi_editor_ladder_journeys.rs::us3_s1_second_escape_discards_with_zero_commands |
| W-2 | src/adapter/sync.rs | — (adapter) | — | the `EditorCommand::EnterInsert` half of `editor_scope_arm` (today a no-op in the funnels) → `UiEffect::SetMode(Mode::Insert)` | — | — | n/a | US-2/S2 | crates/taskboard-ui-slint/tests/journeys/m3b_vi_editor_ladder_journeys.rs::us2_s2_i_returns_to_insert_and_printables_type |
| W-3 | src/adapter/interpret.rs | — (adapter) | — | the `(Flow::EditDescription, SetMode(Normal))` arm keeps its `discard_edit()` reading — the second Escape rides it unchanged | ActionId::ModeNormal | — | n/a | US-3/S1 | crates/taskboard-ui-slint/tests/journeys/m3b_vi_editor_ladder_journeys.rs::us3_s1_second_escape_discards_with_zero_commands |
| W-4 | ui editor-scope (the mounted field) | `MultiLineEditor`/the description field | task-description-committed | the existing `commit_description` funnel; the resolver yields Return under the mask | — | StateCommand::UpdateTask | the armed subject rides `Flow::EditDescription { subject }`; the habit subject's twin dispatches `StateCommand::UpdateHabit` (the funnel's existing split) | US-4/S1 | crates/taskboard-ui-slint/tests/journeys/m3b_vi_editor_ladder_journeys.rs::us4_s1_shift_return_from_normal_commits_the_description |
| W-5 | src/keymap/presets.rs + tests | — | — | the `EditorNormal` context's rows: Escape → `ModeNormal` (the mask's own dismiss rung, every preset for symmetry); NO Return row (the field owns it) | ActionId::ModeNormal | — | n/a | US-5/S1, US-5/S2, US-5/S3 | crates/taskboard-ui-slint/tests/journeys/m3b_vi_editor_ladder_journeys.rs::us5_s1_standard_and_emacs_escape_discard_today_style; crates/taskboard-ui-slint/tests/journeys/m3b_vi_editor_ladder_journeys.rs::us5_s2_emacs_chords_stay_reachable_in_insert; crates/taskboard-ui-slint/tests/journeys/m3b_vi_editor_ladder_journeys.rs::us5_s3_other_flows_keep_their_escape_contract |
| W-6 | src/keyscope.rs (the vi editor table) | — (pure data, unchanged — the row pins its REACHABILITY) | — | `editor_scope_arm` (existing, `sync.rs:590–619`) feeding `apply_editor_command` | — | — presentation-local arithmetic (no command) | the armed subject rides the flow | US-1/S3, US-1/S4, US-2/S1 | crates/taskboard-ui-slint/tests/journeys/m3b_vi_editor_ladder_journeys.rs::us1_s3_ladder_motions_move_the_caret; crates/taskboard-ui-slint/tests/journeys/m3b_vi_editor_ladder_journeys.rs::us1_s4_line_motions_land_logical; crates/taskboard-ui-slint/tests/journeys/m3b_vi_editor_ladder_journeys.rs::us2_s1_x_deletes_forward_in_normal |

Stage-2 mechanical corrections (2026-12-07, recorded in the dispatch
report; no semantic change): the Test-column nominations spell their
repo-relative `crates/taskboard-ui-slint/tests/journeys/` paths (the
sibling plans' convention — the gate resolves repo-relative), and
W-4's callback cell names the window seam `task-description-committed`
(the widget-internal emit is `accepted`, `multi-line-editor.slint:65`;
the window declares and forwards `task-description-committed` at
`app-window.slint:2705`/`:1063`, the adapter seam is
`on_task_description_committed`, listed in `seam_inventory.rs` as
`task_description_committed`).

Stage-2 mechanical correction (2026-12-12, the #1858 ruling's
dispatch; recorded per the 2026-12-07 convention): US-4/S1's test
renamed to `us4_s1_shift_return_from_normal_commits_the_description`
— the journey asserts Shift+Return (per the recorded Q1 deviation
above: plain Return is the field's native newline), and the old name
hid that. W-4's nomination above and §8's list carry the corrected
spelling; the assertion body is untouched.

W-1…W-3/W-5/W-6 carry no `.slint` surface: the feature is a key-path
feature — the UI's only perceivable delta is the mode pill's echo and
the caret behaving. Rows with `—` in Commands: the ladder is
presentation-local arithmetic; the flow's commit funnel (W-4) is the
only command path and it exists today.

## 7. Command-contract delta

| Kind | Name | Payload sketch | Journeys |
|---|---|---|---|
| ActionId (context-scoped) | `ModeNormal` — context row ADDED for `ContextId::EditorNormal` (new context id, keymap-only) | no payload; the mask's dismiss rung; the doorway's editor-Normal arm intercepts BEFORE this resolves from the editor-Insert chain (vi only) | US-1/S2, US-3/S1, US-5/S1 |
| — | No new or changed `StateCommand` / `UiRequest`. The commit/discard paths are the existing description funnel and `discard_edit`. | | US-4/S1 |

## 8. Verification plan

- **Journey tests** (step-ID-named, per-plan file
  `tests/journeys/m3b_vi_editor_ladder_journeys.rs`, decade band 25 —
  sampled unused per the #1250 convention):
  `us1_s1_printables_type_in_insert`,
  `us1_s2_escape_arms_editor_normal_in_vi`,
  `us1_s3_ladder_motions_move_the_caret`,
  `us1_s4_line_motions_land_logical`,
  `us2_s1_x_deletes_forward_in_normal`,
  `us2_s2_i_returns_to_insert_and_printables_type`,
  `us3_s1_second_escape_discards_with_zero_commands`,
  `us4_s1_shift_return_from_normal_commits_the_description`,
  `us5_s1_standard_and_emacs_escape_discard_today_style`,
  `us5_s2_emacs_chords_stay_reachable_in_insert`,
  `us5_s3_other_flows_keep_their_escape_contract`.
  Post-plan additions (dated, mechanical — the operator rulings that
  landed after acceptance added their journey evidence as new step
  ids in the plan file's US-6 section; nominated here per the #920
  law, the §4/§6 tables untouched):
  `us6_s1_non_ladder_printables_stay_inert_in_normal` (the #1858
  printable ruling, 2026-12-12, option (a)) and
  `us6_s2_backspace_and_delete_stay_inert_in_normal` (the #1862
  deletion-keys ruling, 2026-12-12, option (a)).
- **Seam tests**: the keymap snapshots gain the `EditorNormal` rows
  (`tests/inventory/keymap_snapshots.rs`); the modal-dismiss
  reachability gate gains the editor surface's dismiss binding
  (`tests/inventory/modal_dismiss_reachability.rs` — the editor is
  flow-mounted, so its ledger entry follows the flow-mounted
  pattern); `keyscope` unit tests T-E1/T-E3/T-E4 stay green (the
  arithmetic is untouched).
- **Fold/presentation tests**: the D20-pull carve's unit tests (mode
  rests at Normal while the armed editor holds it — a `view_state`/
  doorway-level test, typed outcomes); the monopoly gate's unchanged
  Insert behavior.
- **Pinned-journey rewrites** (R-1 consequence):
  `the_vi_editor_keeps_its_printables_and_the_escape_funnel`
  (`tests/journeys/review_walk_journeys.rs:1811`) is rewritten to the
  strengthened law (printables insert; Escape arms Normal; Esc-Esc
  discards). The rewritten test keeps a descriptive name honest to
  its new contract — the old name's "escape funnel" claim would be
  false under R-1(a), so the rewrite renames it (recorded deviation,
  not a weakened pin).
- **Kiosk gates**: n/a — no kiosk editor surface.
- **Manual**: whether Esc-Esc reads as "discard" to a vim user — the
  walkthrough's recognition question at stage 3.

## 9. Definition of done

- [ ] `scripts/ux-coverage.sh <this file> --gate` exits 0
- [ ] Every P1 story's journey completes end-to-end including escapes
  (US-1…US-5; US-5 is the no-regression half)
- [ ] Walkthrough protocol executed at stage 3; findings resolved or
  homed
- [ ] All matrix absences carry rulings; census slice updated (the
  description editor's keyboard grammar row)
- [ ] Non-goals filed as backlog issues (title/create/capture
  generalization only if stage 2 evidence demands it)
