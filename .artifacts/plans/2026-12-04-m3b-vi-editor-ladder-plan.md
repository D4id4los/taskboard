# M3b Vi Editor Ladder — Stage 1 Plan (#691, chunk M3b-3c)

- **Date**: 2026-12-04
- **Kind**: Stage 1 implementation plan (planning only; Stage 2
  implements under the three-stage dispatch protocol)
- **Issue**: `#691` (make the vi editor command ladder reachable —
  Normal mode inside the description editor). **RULED — DISPATCHABLE**
  (operator, 2026-12-04).
- **Branch**: `feat/ui-m3b-vi-editor-ladder`
- **Worktree**: `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-feat-ui-m3b-vi-editor-ladder`
- **Base**: `origin/main` @ `d4ef403c`
- **UX journey plan**: `.artifacts/plans/2026-12-04-m3b-vi-editor-ladder-ux-plan.md`
  (**RULED 2026-12-04** — R-1(a)/R-2(a)/R-3 decided; the dispatch gate
  is satisfied by the recorded rulings)
- **Round map**: M3b design round, chunk **M3b-3** (user-visible
  verbs), slice 3c. Siblings: M3b-1 (#1254/#870), M3b-2 (#1674),
  M3b-3a/3b (#1446). This slice is independent of 3a/3b (disjoint
  files) and may run in parallel once both UX plans are accepted.
- **Operator standing direction honored**: the editor-Normal state is
  a `D-KS4`-shaped declarative scope arm + a keymap context — no new
  bespoke key machinery; the existing `Mode`/funnel/mask machinery is
  reused end to end.

## 0. Verified facts (exact `file:line` anchors, `origin/main` @ `d4ef403c`)

1. **The ladder exists and is pure.**
   `crates/taskboard-ui-slint/src/keyscope.rs:493–525`
   (`editor_table(preset)`: the vi strip `h l j k 0 $ x i` at
   `:513–522`; emacs chords at `:497–512`; Standard empty), the
   arithmetic at `:559+` (`apply_editor_command`, documented
   leniencies: logical-line motions, no newline join, C-d deletes one
   character). Unit-tested: T-E1/T-E3/T-E4 (`keyscope.rs:1496+`).
2. **The arming is flow+focus.**
   `crates/taskboard-ui-slint/src/adapter/sync.rs:590–619`
   (`editor_scope_arm`: `Flow::EditDescription` AND
   `EditingFacts.editor_focus_count > 0`; consulted BEFORE the
   resolver at `:410–412`, AFTER the monopoly at `:390–402`).
3. **Why vi is dead while emacs is alive.**
   `crates/taskboard-ui-slint/src/keyscope.rs:262–272`
   (`monopoly_declines`): `mode == Insert && text_focus
   > 0 && !prefix_pending && !ctrl && !alt && !meta &&
   stroke.is_monopolizable()` — bare vi letters die at the monopoly
   (`sync.rs:390–402` runs first); emacs chords pass and reach the editor
   table (already reachable today). Its doc sentence explicitly
   anticipates this plan: "…so the gate reproduces today's
   insert-mask protection verbatim … while keeping the vi preset's
   Normal-mode editor ladder reachable."
4. **The pull that starves Normal.**
   `crates/taskboard-ui-slint/src/adapter/sync.rs:376–380` (the D20
   pull: `text_focus > 0 && mode != Insert → SetMode(Insert)`) — the
   mode can never REST at Normal while the editor holds focus, so
   even if a stroke reached the table, the ladder's Insert/Normal
   distinction collapses.
5. **Escape settles the flow today (vi included).**
   vi's `(ModeNormal, ViInsert, Escape)` row:
   `crates/taskboard-ui-slint/src/keymap/presets.rs:970` (the D5
   comment); the interpret arm
   `crates/taskboard-ui-slint/src/adapter/interpret.rs:217–221` +
   `interpret_description` `:1913–1920` (`SetMode(Normal)` →
   `discard_edit()`; `Activate` → `commit_description()`).
   `src/keymap/mod.rs:1003–1036` pins "Escape still resolves
   ModeNormal from ViInsert" (the picker-context test — untouched by
   this plan).
6. **The funnel commit path exists.**
   `crates/taskboard-ui-slint/src/view_state.rs:3035–3083`
   (`begin_edit_description` at `:3035` → `SetMode(Mode::Insert)`;
   `commit_description` at `:3053` → the exact `UpdateTask`/`UpdateHabit`
   description mask); the settle rule at `:4628–4637` (text flows:
   commit non-empty / discard empty — focus-loss only).
7. **Normal→Insert exists app-wide.**
   vi's `(ModeInsert, ViNormal, i/a)` rows:
   `crates/taskboard-ui-slint/src/keymap/presets.rs:1968–1969` — but
   in the editor the table's `EditorCommand::EnterInsert` rides the
   adapter funnels as a no-op (`keyscope.rs:556–558` doc: "Commit/
   Discard/EnterInsert are no-ops here (they ride the adapter's
   funnels)").
8. **The vi-Normal app grammar would leak without a mask.**
   `presets.rs:1960–1975`: `Z Q` → `AppExit`, `:` → `AppMenu`,
   `u` → `AppUndo` … — an un-masked editor-Normal chain
   (`[TaskDetail, Editor, ViNormal, Global]`, vi's Global empty per
   `keymap/mod.rs:1592–1600`) would quit the app from the editor.
   The masking head is therefore load-bearing, not cosmetic.
9. **The pinned journey to rewrite.**
   `crates/taskboard-ui-slint/tests/journeys/review_walk_journeys.rs:1811`
   (`the_vi_editor_keeps_its_printables_and_the_escape_funnel`).
10. **Band 25 is unused** in the journeys tree (decade-band sampling
    per the #1250 convention) — the UX plan claims it for
    `tests/journeys/m3b_vi_editor_ladder_journeys.rs`.

**UNVERIFIED (Stage 2 pins first, TDD step 1):**

- U-1: whether the doorway-intercept shape (below) starves the
  resolver's pending-prefix machinery in the armed state (a pending
  keymap prefix must still own the next stroke — the monopoly's
  `!prefix_pending` clause is the precedent; the arm must read the
  same oracle).
- U-2: the mode pill's echo under editor-Normal (which surface
  renders `Mode::Normal` today and whether it needs an
  editor-Normal variant — likely NOT: the mode IS Normal; the
  recording is the raw mode, not a per-flow variant).
- U-3: the null-platform behavior of the editor's focus-count mirror
  during the mode flip (the pull carve must not fight the
  focus-count refresh order — a `keymap_adapter_tests` harness test
  settles it).

## 1. Disposition

**RULED — DISPATCHABLE** (operator, 2026-12-04):

| Decision | Ruling | Authority |
|---|---|---|
| R-1 Escape contract | **DECIDED (a)** — "Escape inside the armed description editor arms editor-Normal" | operator, 2026-12-04 |
| R-2 discard spelling | **DECIDED (a)** — "a second Escape discards the pending insert" | operator, 2026-12-04 |
| R-3 scope | **DECIDED** — "description editor only (the recommendation)" | operator, 2026-12-04 |

The design in §2 IS the decided shape; no re-planning branch remains.
The pinned escape-funnel journey rewrite (§3 step 4) and the D20-pull
carve proceed as written.

## 2. Design (the DECIDED R-1(a)/R-2(a) shape, operator 2026-12-04)

1. **The doorway arm** (`D-KS4` shape, ahead of the resolver, beside
   `editor_scope_arm` at `sync.rs:410`): a pure predicate
   `keyscope::editor_normal_arms(flow, mode, preset, editor_focus,
   stroke, prefix_pending)` — arms exactly when
   `flow == Flow::EditDescription` + editor focus + `mode == Insert`
   + vi preset + the stroke is Escape + no pending prefix. When it
   fires: `mode` stays/becomes `Normal`, the editor stays mounted and
   focused, the resolver is not fed, the flow is untouched. The
   existing `(ModeNormal, ViInsert, Escape)` row keeps its spelling
   and its keymap pins (`keymap/mod.rs:1003–1036`) — the interception
   is doorway-side, state-conditional, and recorded at the arm.
2. **The mask head**: `ContextId::EditorNormal` — a masking context
   inserted by `scope_stack` when
   `flow == Flow::EditDescription` + editor focus + `mode == Normal`
   (+ vi; harmless for all presets — Standard's table is empty, so
   Standard never RESTS at Normal with editor focus… except by the
   ruled carve being vi-only, the mask arms on the same predicate as
   the pull carve below, keeping the two machines honest). Rows:
   `Escape → ModeNormal` (the dismiss rung — vi's Global is empty, so
   the mask must carry its own rung). NO Return row (the field's
   `accepted` funnel owns commit; the resolver yields unhandled
   strokes to the focused field — fact §0.7's funnel). Everything
   else: unhandled → starved (the `Z Q` leak dies at the mask,
   fact §0.8).
3. **The pull carve**: `sync.rs:376–380` gains the exempt state — do
   not pull to Insert while the armed editor rests at Normal (the
   same predicate family as (2); the exact spelling — flow/mode/
   preset/focus — is the pure predicate's second half). The monopoly
   needs no change: it declines when `mode != Insert` (fact §0.3's
   doc sentence becomes true).
4. **The ladder letters** then reach `editor_scope_arm` in Normal:
   the table consumes `h l j k 0 $ x` through the existing command
   seam (`sync.rs:531–581`); `i` (`EditorCommand::EnterInsert`)
   gains its adapter half — `UiEffect::SetMode(Mode::Insert)` (the
   no-op retires; the `keyscope.rs:556–558` doc updates).
5. **The second Escape**: from `[TaskDetail, EditorNormal, Global]`,
   Escape resolves the mask's `ModeNormal` row → the router's
   `UiEffect::SetMode(Normal)` → `interpret_description`'s
   `discard_edit()` (fact §0.5's arm, unchanged). One funnel, zero
   new verbs.
6. **Focus-loss settle**: unchanged (fact §0.6's rule applies from
   BOTH modes — the settle arm is mode-blind today and stays so).

## 3. Stages (three-stage dispatch, TDD at the lowest layer)

1. **TDD step 1 (pin U-1…U-3)**: the pure-predicate unit tests
   (`keyscope` — arm/no-arm truth tables per preset, mode, flow,
   prefix state); the harness test pinning the pull carve's
   coexistence with the focus-count refresh
   (`keymap_adapter_tests`); the mode-pill echo read (U-2).
2. **The keymap layer**: `ContextId::EditorNormal` + the mask's rows
   + the keymap snapshot inventory
   (`tests/inventory/keymap_snapshots.rs`) + the
   `modal_dismiss_reachability.rs` ledger entry (the editor surface's
   dismiss binding — the flow-mounted pattern; the gate's enforced
   set grows, no exemption).
3. **The doorway layer**: the arm + the pull carve + the `EnterInsert`
   half (sync.rs/interpret.rs), each with its journey test per the
   UX plan §8 (band 25).
4. **The pinned-journey rewrite** (fact §0.9): the new-law journey
   (printables insert; Esc arms Normal; Esc-Esc discards; Return
   commits) — the renamed strengthened pin per the UX plan's R-1
   consequence. The old pin is NOT weakened: every old assertion's
   law survives (printables still type; the funnel still discards —
   one step further away for vi).
5. **Inventories** (each with its recorded cause):
   `keymap_snapshots.rs` (+1 context, +1 row), 
   `modal_dismiss_reachability.rs` (the editor's enforced entry),
   `focus_coverage.rs` (no delta expected — no new focusable widget;
   assert unchanged), `widget_policy_inventory.rs` (no delta — no
   new widgets; assert unchanged), `view_mount_inventory.rs` (no
   delta — no mount changes; assert unchanged), `seam_inventory.rs`
   (the parser's cross-check flagged W-4's resolved `accepted`
   callback as INVENTORY-MISS on the planning tree — stage 2
   verifies the field's accepted seam's listing and lands the row
   W-4 claims, or records why the existing listing spells it
   differently),
   `severing_census.rs` (no layout delta; assert unchanged),
   `ui_purity_inventory.rs` (no UI-side logic — the predicate is
   adapter/keyscope Rust; assert unchanged).
6. **Golden impact**: zero expected — the feature is key-path only
   (no `.slint` surface change; the mode pill already renders
   `Mode::Normal` for the flow's settle state, U-2 pins the echo).
   The byte-identical golden baseline asserts no PNG drift; any
   drift names its per-golden cause (none is conceivable without a
   surface change — a drift is a defect, not a re-baseline).
7. **mutation-accepted.txt impact**: the new pure predicate and the
   arm are test-covered (the truth tables kill mutants); no accepted
   survivors expected. A new survivor → backlog issue per the lane
   law, never a silent accept.
8. **Schema/wire/`StateCommand` impact: NONE** (the UX plan §7 —
   `ModeNormal` reuse, no command delta) — no merge hold.
9. **Verification gates**: pre-commit hooks + flock-wrapped
   `scripts/run-quality-gates.sh cargo nextest run --workspace` (the
   coverage trio never runs in-subagent — the dispatcher owns the
   full §10 suite); `scripts/ux-coverage.sh
   .artifacts/plans/2026-12-04-m3b-vi-editor-ladder-ux-plan.md
   --gate` exiting 0; stage 3's walkthrough mandate (US-1…US-5).

## 4. Risks

- ~~**R-1(c) outcome** (conscious deferral)~~ — DEAD: R-1(a) decided
  2026-12-04; no deferral branch exists.
- **The two-Escape muscle memory**: vi users may read the first
  Escape as broken ("nothing happened"). Mitigations already in the
  plan: the mode pill echoes Normal (U-2 pins the echo); the kbd-hint
  layer MAY surface the editor grammar (NOT in scope — a follow-up
  if the walkthrough flags recognition as MAJOR).
- **The pull carve's blast radius**: the D20 pull is load-bearing for
  every text flow; the carve must be exactly the armed-editor state
  (the truth tables' negative rows are the guard — every non-vi,
  non-editor, non-armed state must still pull).
- **Prefix starvation (U-1)**: a pending keymap prefix (e.g., vi's
  `Z` half-pressed app-wide) must not collide with the editor arm —
  the arm's `prefix_pending` oracle handles it; the truth table has
  the row.
