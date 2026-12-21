# Plan — The Timer Setter, the Pause Editor, the Create Form and the Series Pause Take the Keyboard Over While Open (#2111, #2150, #2154)

- **Date:** 2026-12-21 (chunk 1); 2026-12-21 (chunk 2 addendum, §12);
  2026-12-21 (chunk 3 addendum, §15, with the type rule §16)
- **Branch:** `fix/timer-setter-keyboard-takeover-2026-12-21`
- **Worktree:**
  `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-timer-setter-keyboard-takeover-2026-12-21`
- **Issues:** THREE chunks, ONE pull request.
  - **Chunk 1** — `#2111` (closes it at merge). Operator ruling
    2026-12-21, option **B** — "no key reaches the list underneath
    while the timer popover is open. The popover takes the keyboard
    over completely, as the other popovers do; this also covers the
    keys that were not measured yet." The confirmation ruling (same
    day): the global chords (menu, undo-picker, history, row-menu,
    vi view flips) are inert while the popover holds.
  - **Chunk 2 (§12)** — `#2150` (closes it at merge). Operator ruling
    2026-12-21, option **1** — "the pause editor and the create form
    get the same keyboard takeover as the timer setter. While either
    is open, no key reaches the list underneath; only the popover's
    own keys work (one rule for all fielded popovers, as confirmed
    for the timer setter on #2111)."
  - **Chunk 3 (§15)** — `#2154` (closes it at merge). Operator ruling
    2026-12-21 on #2154: "my rule covers the series pause editor also,
    and it also covers any other popovers you find or create in the
    future. That this is to be a general rule, so there is consistent
    behaviour for all UI elements of a specific type." **The type
    rule (§16):** every fielded popover takes the keyboard over while
    open — a popover found or added later inherits the posture with
    no new ruling. The same planning pass enumerated the whole class
    (§16.1) and filed the two further unmasked members:
    `#2157` (the capture dialog) and `#2158` (the due/scheduled date
    editors) — ruled posture, unscheduled work, NOT chunks here.
- **Verdict:** `PLANNED`. The rulings decide the whole shape; the fix
  adds no user-visible verb, badge, view, or setting — it repairs the
  keyboard scope of accepted surfaces to the ruled posture.
- **Merge class: keyboard-interaction PR → merge-HELD for the
  operator's keyboard review.** One PR covers all three popovers;
  stage 3's prompt carries the paste-ready "what to try" list
  covering all of them; every claim names its test.
- **Commit shape: four commits** — the planner's `docs(plan)` commit,
  chunk 1's ONE atomic `fix(ui)` commit (`Closes #2111`), chunk 2's
  ONE atomic `fix(ui)` commit (`Closes #2150`; §12 — the two popovers
  are one ruled deliverable and the §12.5 contract amendments
  reference both new contexts, so a per-popover split cannot
  compile), and chunk 3's ONE atomic `fix(ui)` commit (`Closes
  #2154`; §15 — the mask, the walk, the new dismissal arm, the §16.2
  census and the §16.3 docs law land together: the census classifies
  chunk 3's own flag, so it cannot precede it). The PR body ends
  with all three closes.
- **UX Journey Plans (governing baselines; chunk 1 amends ONE row of
  the m3b plan, chunk 2 extends that row and its AC-2 note, chunk 3
  extends the same row to the series-pause face and cites the
  recurrence-family plan):**
  - `.artifacts/plans/2026-12-04-m3b-overlay-stacking-contract-ux-plan.md`
    — the popover keyboard/modality law. **Amended:** US-4/S2's
    setter row (the chord route over the armed setter) re-pins to the
    mask face — §5d.
  - `.artifacts/plans/2026-11-14-timers-alarms-ux-plan.md` — the
    setter surface's own flow (US-1/S1–S3). Cited, **no row change**
    (its rows describe the setter's own open/edit/commit/dismiss flow,
    none of which changes; the beneath-list posture is the m3b plan's
    US-4 subject).
  - `.artifacts/plans/2026-11-24-timer-overlay-echo-plan.md` — cited
    (the two-way echo mirrors; untouched).
  - Gate baselines recorded on THIS tree (`main@9fd15b466`, planner
    run 2026-12-21):
    - `bash scripts/ux-coverage.sh .artifacts/plans/2026-11-14-timers-alarms-ux-plan.md --gate --root .`
      → `checks: 54, FOUND: 23, MISSING: 14, AMBIGUOUS: 17, BOUND: 0,
      INVENTORY-MISS: 0, WAIVED: 0, UNNOMINATED: 0` (the informational
      baseline; under `--gate` it exits 1 on any tree — the
      MISSING/AMBIGUOUS rows are the pre-existing debt the #2090 plan
      recorded).
    - `bash scripts/ux-coverage.sh .artifacts/plans/2026-12-04-m3b-overlay-stacking-contract-ux-plan.md --gate --root .`
      → `checks: 40, FOUND: 35, MISSING: 0, AMBIGUOUS: 0, BOUND: 5,
      INVENTORY-MISS: 0, WAIVED: 0, UNNOMINATED: 0` (exit 0).
    **Stage 2 leaves both count lines byte-identical** (the US-4/S2 row
    amendment changes the row's outcome text, not its check structure).
  - `.artifacts/plans/2026-11-21-habit-family-ux-plan.md` — the pause
    editor's flow (US-2) and the quota's (US-4). Cited by chunk 2,
    **no row change** (its Escape/cancel rows stay true — the
    dismissal arms still deliver Escape; the keyboard-scope posture is
    the m3b plan's US-4 subject). Gate baseline recorded on THIS tree
    (`main@9fd15b466` + the plan commit, planner run 2026-12-21):
    `bash scripts/ux-coverage.sh .artifacts/plans/2026-11-21-habit-family-ux-plan.md --gate --root .`
    → `checks: 103, FOUND: 92, MISSING: 8, AMBIGUOUS: 0, BOUND: 3,
    INVENTORY-MISS: 0, WAIVED: 0, UNNOMINATED: 0` (exit 1 — the
    informational baseline; the MISSING rows are pre-existing debt,
    the same posture as the timers-alarms gate).
  - `.artifacts/plans/2026-11-13-r7-habit-create-ux-plan.md` — the
    create form's flow (US-1). Cited by chunk 2, **no row change**;
    its US-1/S1 row ("the inline create form mounts below the header,
    armed, title field focused") is the recorded intent chunk 2's
    stop-0 mount grab finally delivers (the code's `autofocus: false`
    never did). Gate baseline: `bash scripts/ux-coverage.sh
    .artifacts/plans/2026-11-13-r7-habit-create-ux-plan.md --gate
    --root .` → `checks: 14, FOUND: 6, MISSING: 2, AMBIGUOUS: 3,
    BOUND: 2, INVENTORY-MISS: 1, WAIVED: 0, UNNOMINATED: 0` (exit 1 —
    informational).
  - `.artifacts/plans/2026-11-14-recurrence-family-ux-plan.md` — the
    series pause's flow (US-1; cited by chunk 3, **no row change** —
    its rows describe the editor's own open/type/commit/cancel flow,
    and the US-1/S1 Escape column's "cancel disarms" names the cancel
    route the funnel keeps). Gate baseline recorded on THIS tree
    (planner run 2026-12-21): `bash scripts/ux-coverage.sh
    .artifacts/plans/2026-11-14-recurrence-family-ux-plan.md --gate
    --root .` → `checks: 31, FOUND: 13, MISSING: 9, AMBIGUOUS: 9,
    BOUND: 0, INVENTORY-MISS: 0, WAIVED: 0, UNNOMINATED: 0` (exit 1 —
    informational).
    **Stage 2 leaves all five count lines byte-identical.** This
    dispatch plan itself is NOT a ux-coverage input: the gate exits 2
    on it (`PARSE-ERROR: plan: missing anchored section(s):
    §2-capability-matrix §2-rulings §4-journey-specs
    §6-wiring-inventory §7-command-delta`) — the governing plans'
    baselines above are the gate record.
- **Worktree HEAD at planning:** `9fd15b466` (chunk 1's base, then
  the `origin/main` tip) + this plan's own commits on the branch.
  Chunk 2's addendum was planned on the branch at the chunk-1 plan
  commit; `origin/main` has since moved 8 commits ahead (verified
  2026-12-21: `git rev-list --count 9fd15b466..origin/main` = 8,
  none of them PR #2117 — still OPEN) — the §8/§12.7 rebase-first
  rule absorbs the drift.
- **Line-number provenance (binding convention for this file):** PR
  #2117 (`fix/ui-habit-quota-popover-walk`, head `4f8bc631e`) is in the
  dispatcher's landing queue and **stage 2 starts only after it has
  landed**. Every `file:line` in a file PR #2117 touches
  (`keyscope.rs`, `adapter/sync.rs`, the m3b journey file) is cited on
  the **PR #2117 tree (`4f8bc631e`, marked *2117-tree*)** — the newest
  tree the shared files' shape is known on. Files #2117 does not touch
  are cited on **`main@9fd15b466` (marked *main-tree*)**. Stage 2
  re-verifies every coordinate on the rebased tree before editing —
  #2117's rebase-merge onto a newer `main` will shift the 2117-tree
  numbers.

---

## 1. Scope

While the timer-setter popover holds, NO key resolves against the view
beneath it: the popover takes the keyboard over completely, exactly as
the habit-quota popover already does (#1744's `HabitQuota` mask, the
house's newest precedent, PR #2117). The panel's own keys keep working
(Escape dismisses; bare Tab/Shift+Tab walk the panel's mask ladder;
bare Return/Space pick/commit through the focused stop's raw-key half;
typed label text rides the monopoly). The chord routes that today
resolve OVER the armed setter (menu, undo-picker, history, row menu,
view flips) become ExclusiveByMask — the quota's existing posture, the
ruled consequence of B. No pointer path changes. **Chunk 2 (§12)
extends the same ruled posture to the habit pause editor and the
create form** (#2150's option-1 ruling), **chunk 3 (§15) to the
series pause editor** (#2154's ruling), and §16 records the type
rule those rulings establish: every fielded popover takes the
keyboard over while open.

## 2. Verified premises

### 2.1 The defect (measured, the batch plan §7b record, tree `af8a49b39`)

Setup: `fixture::journey_state()` + one habit; `NavLastItem` seats the
view-state walk cursor on the habit row; `tab_to("Set a timer")`
reaches the header IconButton; bare Return opens the setter (the
#1205 census activation; the panel grabs Slint focus via the nonce
hand-off, *main-tree* `adapter/seams/timer.rs:212-220` +
`timer-setter.slint:249-252`). On the open panel:

```text
DIAG2111R after bare Return only: drained=0 view=TaskDetail setter_open=true
DIAG2111S after bare Space only: drained=[LogHabit { habit: HabitId(01a2…) }] view=Today setter_open=true preset_index=0
```

- Bare Return opens the habit editor UNDERNEATH the open popover
  (`get_current_view() == TaskDetail`, drained 0, the setter stays
  open).
- Bare Space dispatches `StateCommand::LogHabit` — a real engine
  write completing the habit beneath the popover.

### 2.2 The mechanism (read; *2117-tree* unless marked)

- The key path (`intercept_inner`, `adapter/sync.rs:383`): monopoly
  (`:440`) → editor-Normal arm → editor-scope arm (`:694`) →
  **special-scope arms** (`special_scope_arms`, `:730`) →
  `sync_view_context` (`:491`) + `chain_with` (`:492`) → the
  reservation consult (`:505`) → `resolver.feed` (`:514`, which
  resolves through `Keymap::resolve` → `visible_chain`,
  *main-tree* `keymap/mod.rs:118-140`: contexts up to and including
  the FIRST MASKING context).
- The setter's special-scope arms claim ONLY: bare Escape
  (`timer_setter_dismisses`, *2117-tree* `keyscope.rs:454`, consumed
  at `sync.rs:778` → `disarm_timer_setter` `:1117`) and bare
  Tab/Shift+Tab (`popover_walks` — #2117 generalized
  `timer_setter_walks` into the one predicate for both popovers —
  *2117-tree* `keyscope.rs:526`, consumed at `sync.rs:792` via the
  shared `step_mask_walk` clamp). The quota's walk arm is the twin at
  `sync.rs:839`.
- The setter arms **no mask head**: with the setter open and mode
  Normal (no field focused — the open grab focuses the panel scope),
  `scope_stack` (*2117-tree* `keyscope.rs:198`) falls through its
  boolean arms to the view chain `[Today, ViNormal, Global]` (the
  `chain` arms at `:317-340`).
- The resolver therefore still sees the host view's bare rows over the
  walk cursor. The Return verb's subject chain reads exactly that
  cursor (`adapter/interpret.rs:768-776` → `habit_edit_subject`,
  *main-tree* `adapter/effects.rs:999-1023` →
  `view_state.walk_subject()`, *main-tree* `view_state.rs:1489`;
  the task twin `interpret.rs:814-833`). Nothing in the open path
  clears the cursor.
- The Today/ViNormal bare rows that reach the list beneath (the
  inventory, *main-tree* `keymap/presets.rs`): `HabitEdit` Return
  `:287`, `TaskComplete` Space `:707`, `TaskDelete` Delete `:714`,
  `TaskMove` M `:713`, `TaskDueToday` T `:721`, the NavFocus arrows
  `:701-704`, Tab/Shift+Tab `:305-306`, PageUp/PageDown `:1061-1062`,
  and the whole vi alphabet (`ViNormal`: j/k/h/l `:1906-1909` (these
  MOVE the walk cursor beneath the popover), `o`/`O` create `:1936-1937`,
  Return `:1938`, dd `:1939`, Space `:1934`, s/m `:1968-1969`, c
  `:1973`, y/Y/X `:1963-1967+`; Global: bare `TaskMoveCancel` Escape
  `:669` — masked heads also starve the notification fallback,
  `sync.rs:583`). The unmeasured Delete face the ruling anticipated is
  real: `(TaskDelete, Today, ["Delete"])`.

### 2.3 The idiom this fix matches (PR #2117, read on its tree)

The quota popover's keyboard takeover (#1744's mask + #2102's walk)
arms `ContextId::HabitQuota` in `scope_stack`
(*2117-tree* `keyscope.rs:265-273`: `vec![HabitQuota, ViInsert,
Global]`), declares it in every preset's `masks()` (*main-tree*
`keymap/presets.rs:130`), and mirrors the flag in
`sync_view_context` (*2117-tree* `sync.rs:2320`, the self-healing
pull). Because `HabitQuota` masks, `visible_chain` truncates
resolution to `[HabitQuota]` alone — Global chords do NOT resolve over
the armed quota (pinned: *2117-tree* m3b
`us4_s2_the_quota_mask_blocks_the_chords` :1411, and the stacking
inventory's `ExclusiveByMask` rows,
*main-tree* `tests/inventory/overlay_host_stacking_inventory.rs:489-511`).
The quota's own keys ride: its head's dismiss rows, the walk arm
(`:839`), and the resolver's Unhandled tail yielding to the focused
widget's raw-key half (the reservation consult at `sync.rs:505-513`
yields the Action face; the Unhandled tail returns false and the
widget handles it — the quota's Save-quota commit and the disabled
phrase's swallow both pin it, *2117-tree* `habit_family_journeys.rs:821-863`).

### 2.4 The census/seam posture is already in place (no seam work)

The setter is ALREADY a census site: `FocusSeam::TimerSetter` in
`open_focus_site` (*2117-tree* `sync.rs:1947`), `mask_armed`'s host
set (`:1968`), the extent/consumption/census wiring in
`timer-setter.slint` (`:92-99` the extent push, `:107-111` the
consumption edge, `:135-197` the cursor pushes and the census
publishers), `walk-stops` bound in `app-window.slint`, and the disarm
settle (`disarm_timer_setter` `:1117` runs
`settle_popover_disarm_facts`). #2117 had to ADD the quota's census
membership; this chunk adds NOTHING on that side.

## 3. Decisions (binding)

1. **The mechanism is the #1744/#2102 idiom — a structural,
   scope-level truncation, not a list of swallowed keys.** Add
   `ContextId::TimerSetter` and arm it exactly as `HabitQuota` is
   armed:
   - `src/actions.rs` (*main-tree*): the variant after `HabitQuota`
     (doc: the timer setter popover, a total mask like `HabitQuota` —
     the #2111 option-B ruling; the panel is presentation state, the
     dismissal stays the doorway arm) + the `name()` arm
     `"timer-setter"` (`:161-194`).
   - `src/shell.rs` (*main-tree* `:43+`): `pub timer_setter: bool` on
     `KeymapShell` beside `habit_quota` (the doc names the mirror and
     the chain flip). All construction sites use
     `..KeymapShell::default()` (verified: the four files that build
     literals all struct-update), so the field is additive.
   - `src/keyscope.rs`, `scope_stack` (*2117-tree*): the boolean arm
     immediately after the `habit_quota` arm (`:265-273`, before
     `habit_editor` `:274`) —
     `if shell.timer_setter { return vec![ContextId::TimerSetter,
     ContextId::ViInsert, ContextId::Global]; }` with the
     quota-twin comment naming #2111 option B. The ViInsert/Global
     tail keeps the chain shape byte-equal to the quota's; `masks()`
     membership makes the VISIBLE chain `[TimerSetter]` alone.
   - `src/keymap/presets.rs`, `masks()` (*main-tree* `:115-154`):
     `ContextId::TimerSetter` after `ContextId::HabitQuota` (`:130`),
     with the ruling comment.
   - `src/adapter/sync.rs`, `sync_view_context` (*2117-tree*): the
     mirror pull beside the quota's (`:2320`):
     `self.shell.timer_setter = window.get_timer_setter_open();` —
     the same self-healing pull at every intercept and mutation
     (the mirror is fresh at `chain_with` time: the intercept calls
     `sync_view_context` at `:491` before `chain_with` at `:492`).
     No explicit `false` in `disarm_timer_setter` (the quota's
     explicit drop at `:1222` predates its pull; the pull alone is
     the self-healing truth — the next chain build after any close
     path reads the dropped flag).
   - The dismissal and walk ARMS are untouched (they consume ahead of
     the resolver and never consult the chain). NO keymap row, NO new
     seam, NO `.slint` change, NO interpret/effects change.
2. **The TimerSetter context carries ZERO keymap rows.** The quota's
   head binds Escape/Ctrl+g because it has NO dismissal arm — the row
   is its only Escape route (#1744). The setter HAS the doorway arm
   (`timer_setter_dismisses`), so a dismiss row would be unreachable
   data (the arm consumes bare Escape before the resolver on the same
   fact that arms the head). The `modal_dismiss_reachability` gate
   already classifies the setter as the doorway-arm surface
   (*main-tree* `tests/inventory/modal_dismiss_reachability.rs:273`,
   `:300-304`, `:451-452` — "Presentation-only doorway-arm / host
   overlays (no ActionId)") — its classification is unchanged.
   **Consequence: both keymap snapshots stay byte-identical**
   (§6). The emacs Ctrl+g dismiss parity point is deliberately NOT
   added: the setter never had a Ctrl+g dismiss (only the quota
   gained one with its mask); adding one now would exceed the quota's
   own shape-by-arm and change a dismissal contract this chunk does
   not own.
3. **What remains reachable while the setter holds (the post-fix
   inventory — "as the other popovers do", verified against the
   quota, not exceeded):**
   - The panel's own keys: Escape (the dismissal arm), bare
     Tab/Shift+Tab (the walk arm → the shared clamp), bare Return /
     Space on a focused census stop (commit, presets, day, insistence
     — the resolver's Unhandled tail yields to the stop's raw-key
     half; the census publishers keep the reservation consult alive
     for the Action face), bare Return/Space on a NON-census stop
     (the panel scope, the label field's Return) — inert, steppers /
     chevron keep their IconButton raw-key halves, typed label text
     keeps the monopoly.
   - NOTHING else: no view verb, no vi alphabet letter, no Global
     chord. `visible_chain` truncates to `[TimerSetter]`, which binds
     nothing → every other stroke resolves `Unhandled` → the
     notification fallback starves (`mask_headed`, `sync.rs:583`) →
     inert consume. This is EXACTLY the quota's reachable set (its
     mask blocks the menu and undo-picker chords,
     *2117-tree* m3b `:1411`; its head's own rows are the quota's
     Escape/Ctrl+g — the setter's Escape is arm-delivered instead).
   - The pointer routes: unchanged (the setter's underlay/strips
     already absorb — *main-tree* m3b `us4_s5` leg 6 stays green).
4. **The chord-route flips are the ruled consequence, enumerated
   here so stage 3 and the operator see every one.** Today's pins
   that the chords resolve OVER the armed setter flip to the mask
   face (each amended on the branch, never deleted):
   - `us4_s2_chord_takeover_closes_armed_vm_modal`
     (*2117-tree* m3b `:1460`): the TWO SETTER legs (Ctrl+Shift+m
     `:1468-1489`, Ctrl+Shift+e `:1491-1513`) — re-pin: the chord is
     inert, the setter stays armed, nothing drained, then Escape
     dismisses the setter. The PAUSE legs (`:1516-1565`) are
     UNCHANGED BY CHUNK 1 (the pause editor arms no mask) — chunk 2
     flips them (§12.2.5).
   - `us4_s3_habit_history_takeover_closes_armed_popovers`
     (*2117-tree* `:1577`): the SETTER leg (Ctrl+Shift+i
     `:1584-1609`) — same re-pin. The PAUSE leg (`:1611-1644`)
     UNCHANGED BY CHUNK 1 — chunk 2 flips it (§12.2.5).
   - `us4_s5_row_menu_chord_takeover_closes_armed_popovers`
     (*2117-tree* `:3674`): legs 1 (`:3681-3699`), 2
     (`:3701-3726`) — the Shift+F10 stroke is inert over the armed
     setter; leg 4 (`:3760-3784`) is a DOUBLE flip: its
     `harness.press(ActionId::NavNextView)` half now PANICS at the
     hint lookup (`harness.press` resolves the binding over the
     visible chain — `tests/support/harness.rs:257-269`, *main-tree*)
     because the ViNormal `g t` binding is masked away, so the leg
     re-pins with RAW strokes: `g` then `t` leave the view unchanged
     (the view flip is masked too) and Shift+F10 stays inert; leg 7
     (`:3832-3852`) stays green VERBATIM (its assertions — no menu,
     the setter armed — already match the masked outcome; only its
     "refusal" mechanism comment gets a one-line touch). Legs 5/6
     (switcher flyout, pointer) UNCHANGED; leg 3 (pause editor)
     UNCHANGED BY CHUNK 1 — chunk 2 flips it (§12.2.5).
   - `us4_s2_the_remaining_global_openers_close_the_armed_vm_modal`
     (*2117-tree* `:3229`) is UNCHANGED end to end: every opener in
     it fires through `dispatch_action` (the direct route, which
     bypasses the key path — the mask never sees it), as do the
     `us4_s1` exclusive-pair journeys and every pointer/seam route.
   - The stacking inventory's two truth-table rows
     (*main-tree* `tests/inventory/overlay_host_stacking_inventory.rs:585-603`):
     `("timer-setter","menu-host")` and `("timer-setter","undo-picker")`
     convert `ExclusiveByAdapter` → `ExclusiveByMask` with the quota's
     wording (`:489-511` is the template) + the comment block
     `:577-584` rewritten (the setter's masklessness is retired); the
     `("habits-quota","timer-setter")` row's verdict STAYS
     `ExclusiveByAdapter` (the direct opener arms are unchanged) —
     only its cross-reference sentence updates (the interposed route
     retired by the setter's MASK now, not by the row above). The
     pause rows (`:625-648+`) unchanged BY CHUNK 1 — chunk 2
     re-verdicts the five chord-route rows (§12.2.5).
   - The m3b overlay contract UX plan's US-4/S2 row (§5d below).
   - Ruled-contract re-pins, NOT weakenings: every amended assertion
     pins MORE exclusivity than the one it replaces, each citing the
     2026-12-21 #2111 option-B ruling in its comment or doc block.
     The tests' names keep their journey-family prefixes; no test is
     deleted.
5. **The view-state walk cursor: unchanged, matched to the other
   popovers.** Under the mask nothing can read it while the popover
   holds (the truncated chain resolves no Action; the walk cursor's
   only readers are the verb interpretation chains —
   *main-tree* `effects.rs:999-1023` — which no masked stroke
   reaches), and the walk verbs that would move it are masked too.
   On close: the other popovers (the quota, the pause editor) leave
   the cursor where it is — their closes restore SLINT focus (the
   census close-restore + the #1821 refocus), never the view-state
   cursor; bare Return after the close lands on the walked row
   exactly as `us3_s2_enter_activates_habit_editor` pins for the
   popover-free case. The fix adds NO cursor clear/restore — do not
   invent one.
6. **Why the fix is structural (the ruling's "keys not yet
   measured" clause).** The truncation is a scope-level property:
   ANY stroke not claimed by the panel's own arms/stops resolves
   `Unhandled` over a zero-binding head, so unmeasured keys (Delete
   on Today, the vi alphabet, PageUp/PageDown, future rows) are
   covered by construction, never by enumeration. The pins that
   would fail if a host-view scope became visible again while the
   setter holds:
   - the new unit pin `timer_setter_arms_its_masking_scope_head`
     (§5, the `habit_quota_arms_its_masking_scope_head` twin,
     *2117-tree* `keyscope.rs:1470`) — the exact `scope_stack`
     contract;
   - `presets_mask_only_the_modal_contexts` (amended, §5c) — the
     mask declaration contract;
   - the two new journeys — the behavior face (Return/Space);
   - the amended chord legs — the Global-truncation face.
7. **This supersedes ONE recorded decision.** The #2090 plan §3
   decision 3 rejected a `TimerSetter` masking head ("would retire
   every ViNormal verb over the open setter — a keyboard-interaction
   change beyond the walk"). The operator's 2026-12-21 #2111 ruling
   option B now mandates exactly that change. The commit body says
   so; nothing else from #2090 moves (its walk, census, extent and
   settle machinery is untouched).
8. **Test layer:** the journey harness is the lowest layer that can
   observe the defect (a key-path + view-state phenomenon; the
   measurement drove it with typed facts, §2.1). The new legs live
   in `tests/journeys/m3b_overlay_stacking_journeys.rs` beside the
   setter-family mask leg (`us4_s2_the_quota_mask_blocks_the_chords`,
   *2117-tree* `:1411` — placed immediately BEFORE it, never at the
   file's end). This deviates from the batch plan §8's placement
   letter ("next to the existing `us4_s1_*` setter legs `:1119`")
   which was written before #2117 landed and created the better
   neighbour; the rationale (beside the setter-family legs, never at
   file end) is honored. Typed outcomes only: the drained command
   lane (`assert_commands`), the view identity
   (`get_current_view() == View::Today`), the mount bit
   (`get_timer_setter_open()`), the echoed `preset_index` — never
   status/error text; no sleeps; `advance_time(0)` ticks only.

## 4. Tasks — commits in order

1. **`docs(plan): the timer setter takes the keyboard over while it is
   open (#2111)`** — this file, before any code (the planner's commit).
2. **`fix(ui): the timer setter takes the keyboard over while it is
   open (#2111)`** — ONE atomic commit (each RED leg compiles only
   with its arms; the legs and the arms land together):
   - TDD order: FIRST the two new journey legs + the unit pin
     (uncommitted), RED on the un-edited tree with targeted gated
     runs (the filters below); THEN the §3.1 arms; re-run GREEN;
     then the §3.4 flip amendments (each already RED on the un-edited
     tree for its flipped assertions — their RED lines go into the
     commit body too); then the inventory/UX-plan row amendments;
     then the full gate.
   - RED protocol: throwaway demonstrations run UNCOMMITTED through
     `scripts/memory-gate.sh`; the commit carries the GREEN final
     state only. The structural pin's bite (proof it can fail):
     comment out the `scope_stack` arm in a throwaway edit →
     `timer_setter_arms_its_masking_scope_head` RED; remove the
     `masks()` entry in a throwaway edit →
     `presets_mask_only_the_modal_contexts` RED (and the journeys'
     inertness asserts RED via the un-masked resolution); restore
     byte-identical after each bite. If any leg is unexpectedly GREEN
     on the un-edited tree, STOP that leg — a green leg is a pin, not
     a red; record which leg and why in the commit body and the
     stage-2 report.
   - Measurement protocol (what the implementer pastes VERBATIM into
     the commit body): the RED output of each new leg on the un-edited
     tree (nextest's failure lines, including the drained slice the
     Space leg prints and the view flip the Return leg prints), the
     GREEN summary after the arms, each structural pin's bite RED
     line with the throwaway edit named, and the gate summaries
     (§7). The rule: every key claim the PR body makes is backed by
     a named test — PR #2110's inertness claim had none and was wrong
     (the #2111 record).
   - Files (production — five):
     `crates/taskboard-ui-slint/src/actions.rs` (variant + name),
     `crates/taskboard-ui-slint/src/shell.rs` (the boolean),
     `crates/taskboard-ui-slint/src/keyscope.rs` (the scope_stack
     arm + the unit pin), `crates/taskboard-ui-slint/src/keymap/presets.rs`
     (the masks() entry), `crates/taskboard-ui-slint/src/adapter/sync.rs`
     (the mirror pull). Files (tests):
     `tests/journeys/m3b_overlay_stacking_journeys.rs` (two new legs +
     the §3.4 amendments),
     `tests/inventory/overlay_host_stacking_inventory.rs` (two row
     re-verdicts + comment),
     `src/keymap/mod.rs` (`presets_mask_only_the_modal_contexts`
     amendment),
     `src/keymap/chain_oracle.rs` (`shell_modal_chains` gains
     `("timer-setter", KeymapShell { timer_setter: true,
     ..KeymapShell::default() })` — the array 7→8 — so the
     chain-composition oracle audits the new reachable chain; with
     zero rows it adds no shadows or prefix traps, and the
     bound-context coverage test does not require it, but the oracle
     must SEE the chain the production key path can reach).
   - No census edit: `docs/ux-surface-census.org` gains nothing (no
     capability row changes — the verbs and surfaces are identical;
     the fix repairs the keyboard scope of the accepted timer
     surface, the #2090 §4 task-3 precedent).
   - Long-command discipline: restated verbatim in §17's prompts and
     binding on stage 2 and stage 3.
3. **`fix(ui): the pause editor and the create form take the
   keyboard over too (#2150)`** — chunk 2, ONE atomic commit (§12:
   the two popovers are one ruled deliverable and the §12.5 contract
   amendments reference BOTH new contexts, so a per-popover split
   cannot compile). Body ends `Closes #2150`. TDD order, evidence
   protocol and file inventory: §12.2/§12.4/§12.5, restated in the
   §17.1 prompt's item 4.
4. **`fix(ui): the series pause editor takes the keyboard over too —
   the fielded-popover rule is mechanical (#2154)`** — chunk 3, ONE
   atomic commit: the §15.2 mask/walk/arm/census idiom, the §15.3
   legs + pin, the §15.4 contract amendments, the §16.2 census (it
   classifies chunk 3's own flag — it cannot precede it), and the
   §16.3 docs law row. Body ends `Closes #2154` and carries the same
   measurement protocol. Restated in the §17.1 prompt's item 5.

## 5. Named tests (exact)

### 5a. New — the ruled-outcome pins (RED on the un-edited tree, GREEN after)

Both live in `tests/journeys/m3b_overlay_stacking_journeys.rs`,
immediately before `us4_s2_the_quota_mask_blocks_the_chords`
(*2117-tree* `:1411`). Shared setup (the measurement's exact recipe,
§2.1): `fixture::journey_state()` + `state_habit` +
`run_journey_no_escape`; `harness.press(ActionId::NavLastItem)` +
`advance_time(0)` (the walk cursor lands on the habit row — the
`us3_s2_enter_activates_habit_editor` idiom);
`tab_to(harness, "Set a timer")` + bare Return stroke + `advance_time(0)`
(the #1205 census activation opens the setter; assert
`get_timer_setter_open()`). All imports exist in the file
(`open_setter` is NOT used here — the keyboard open is the issue's
prescribed setup; `state_habit`, `tab_to` are already imported,
*main-tree* m3b `:25-28`).

| Test | Strokes + typed assertions | RED reason on the un-edited tree |
|---|---|---|
| `us4_s2_bare_return_over_the_armed_setter_never_opens_the_beneath_editor` | one bare `Return` + tick; `harness.assert_commands(&[])`; `get_current_view() == taskboard_ui_slint::View::Today` (the view identity is UNCHANGED); `get_timer_setter_open()` stays true (the mount bit) | the view flips to `TaskDetail` — the habit editor mounts beneath the open popover (§2.1's DIAG2111R: `view=TaskDetail`) |
| `us4_s2_bare_space_over_the_armed_setter_never_logs_the_beneath_habit` | one bare `Space` + tick; `harness.assert_commands(&[])` (drained EMPTY — the typed witness); view stays `Today`; `get_timer_setter_open()` stays true; `get_timer_setter_preset_index() == 0` (the stroke never touched the panel) | the Today Space row resolves over the walk-focused habit: drained = `[StateCommand::LogHabit { .. }]` (§2.1's DIAG2111S) |

### 5b. New — the structural pin (green on the fixed tree; bites RED)

| Test | Home | Contract | Bite (throwaway edit that reddens it) |
|---|---|---|---|
| `timer_setter_arms_its_masking_scope_head` | `src/keyscope.rs` `#[cfg(test)]`, beside `habit_quota_arms_its_masking_scope_head` (*2117-tree* `:1470`) | `KeymapShell { timer_setter: true, view: Some(ContextId::Today), ..KeymapShell::default() }` → `scope_stack(&inputs(...)) == vec![ContextId::TimerSetter, ContextId::ViInsert, ContextId::Global]` | remove the `scope_stack` arm → the chain falls through to `[Today, ViNormal, Global]` → RED |

### 5c. Amended — the mask/mask-list contracts

| Test | Home | Amendment |
|---|---|---|
| `presets_mask_only_the_modal_contexts` | `src/keymap/mod.rs:1746` (*main-tree*) | the expected vec gains `ContextId::TimerSetter` after `HabitQuota`, with the ruling comment; nothing else moves |
| `shell_modal_chains()` | `src/keymap/chain_oracle.rs:62` (*main-tree*; array `[…; 7]` → `[…; 8]`) | the `("timer-setter", …)` entry joins the quota's — the oracle then audits the new reachable chain (expected clean: the visible chain `[TimerSetter]` binds nothing). NO bite test exists for this entry (it is oracle-coverage honesty, not a pinned contract) — stated here so stage 3 does not demand one |

### 5d. Amended — the ruled-contract re-pins (each flips RED on the un-edited tree)

| Test | Legs amended | New pinned outcome |
|---|---|---|
| `us4_s2_chord_takeover_closes_armed_vm_modal` (*2117-tree* m3b `:1460`) | the two setter legs (menu chord, undo-picker chord) | the chord is inert: no host mounts, the setter stays armed, `assert_commands(&[])`, then Escape dismisses the setter (the quota-twin shape of `us4_s2_the_quota_mask_blocks_the_chords`) |
| `us4_s3_habit_history_takeover_closes_armed_popovers` (*2117-tree* `:1577`) | the setter leg (history chord) | same inertness shape |
| `us4_s5_row_menu_chord_takeover_closes_armed_popovers` (*2117-tree* `:3674`) | legs 1, 2 (Shift+F10 inert), leg 4 (raw `g`,`t` leave the view; Shift+F10 inert — the `harness.press(NavNextView)` half is REPLACED: `press` panics at the masked hint lookup, `harness.rs:257-269`) | same inertness shape; the doc block re-anchors to the ruling |
| `us4_s2_the_disabled_phrase…` class comment | `us4_s5` leg 7 keeps its assertions VERBATIM (green on both sides); only its mechanism comment gains the mask clause | — |
| stacking inventory rows (*main-tree* `overlay_host_stacking_inventory.rs:585-603`) | `("timer-setter","menu-host")`, `("timer-setter","undo-picker")` → `ExclusiveByMask`, the quota wording (`:489-511` template); comment `:577-584` rewritten; the `("habits-quota","timer-setter")` reason sentence touched (verdict unchanged) | the truth table states the ruled mask posture |
| m3b overlay contract UX plan US-4/S2 (`.artifacts/plans/2026-12-04-m3b-overlay-stacking-contract-ux-plan.md:402`) | the setter row's outcome cell | "the TimerSetter total mask (#2111 option B) truncates the visible chain to the head — the chords are inert, the popover keeps the keyboard, Escape dismisses it first; journey `us4_s2_bare_return_over_the_armed_setter_…` + the amended chord legs" (the quota's mask note is the wording precedent) |

### 5e. The panel's own keys keep working — one existing journey per key

| Panel key | Existing journey that catches a regression |
|---|---|
| Escape (dismiss) | `us4_s1_own_escape_dismissal_returns_the_keyboard` (*2117-tree* m3b `:1051`) + the walked-stop variant `us4_s1_escape_from_a_walked_stop_rebaselines_the_census` (`:1099`) |
| bare Tab (the walk forwards) | `the_setter_walk_reaches_the_commit_stop_and_return_commits` (`board_drag_and_timers_journeys.rs:2017`, *main-tree*) — `tab_to` through the panel's full ladder |
| bare Shift+Tab (the walk backwards) | no setter-specific journey (the #2090 plan §10 recorded non-goal; the SHARED `popover_walks` predicate and `mask_walk_next` backwards math are pinned on the quota twin, *2117-tree* `habit_family_journeys.rs` `us4_s1_shift_tab_wraps_the_quota_walk_backwards`) — unchanged by this chunk, not re-tested here |
| bare Return on a walked-to commit stop | `the_setter_walk_reaches_the_commit_stop_and_return_commits` (`:2017`) + the seam route `us4_s1_setter_commit_dispatch_returns_the_keyboard` (*2117-tree* m3b `:1333`) |
| bare Return on a preset segment (pick) | `the_setter_presets_pick_on_bare_return_from_the_walk` (`board_drag_and_timers_journeys.rs:2054`, *main-tree*) |
| typed label text (the monopoly) | `the_setter_and_the_text_form_hit_the_same_commit_seam` + `the_setter_composes_the_custom_row_grammar` (*main-tree* `board_drag_and_timers_journeys.rs:1698`, `:1759`) |
| pointer routes (segments, wipe, echo, quick list, dead space) | `the_setter_segments_echo_their_picked_selection`, `the_setter_wipe_reseeds_the_echoed_indices`, `the_setter_dismissal_layers_close_without_committing`, `the_setter_quick_list_takes_the_flip_leg_and_dismisses`, `the_setter_deadspace_click_closes_only_the_quick_list`, `us2_s1_the_setter_opens_below_the_anchor_never_covering_it` — all pointer/seam routes, all UNCHANGED |
| census settle on close | `us4_s1_escape_from_a_walked_stop_rebaselines_the_census` + `us4_s1_setter_commit_dispatch_returns_the_keyboard` |

## 6. Goldens and keymap snapshots

- **Goldens: NONE — zero golden bytes expected, verified by
  construction.** The change is keyboard routing only (a scope-chain
  arm, a shell boolean, a mask-list entry, a mirror line): nothing
  renders differently, no layout constant, no paint. No committed
  golden, sidecar, manifest or atlas frame captures the setter open
  (verified: no `setter`/popover entry in
  `crates/taskboard-ui-slint/tests/goldens/manifest.toml`; the timer
  hits are the board's running-timer chip). A golden diff is a STOP
  (report it; never re-baseline).
- **Keymap snapshots: byte-identical — verified by construction.**
  The `TimerSetter` context carries ZERO rows (§3.2):
  `registry.snap` dumps the action registry (action → contexts; no
  new binding), `resolved_preset_keymaps.snap` dumps
  `keymap.contexts()` = the BOUND contexts only
  (*main-tree* `keymap/mod.rs:62-64`) — an unbound context appears
  nowhere. The `masks()` list is not snapshotted. `projected_hint_bindings_per_preset`
  (*main-tree* `tests/inventory/keymap_snapshots.rs:136`) asserts the
  BOARD chain is unmasked — untouched (no Board-context change).
  The snapshot-moving alternative (dismiss rows in
  `MODAL_DISMISS_ROWS` / `EMACS_MODAL_DISMISS_ROWS`, the quota's
  :471-525 shape) is REJECTED — unreachable data behind the
  dismissal arm (§3.2).

## 7. Gates

Every cargo invocation routes through `scripts/memory-gate.sh
<command…>`; the FULL suite ONLY as `scripts/run-quality-gates.sh
cargo nextest run --workspace` (the argument form — never bare);
never the coverage trio locally (CI's Code Coverage job is the
oracle); never `cargo mutants` in stage 2/3 (AGENTS §10, the
2026-12-16 ruling); never `--no-verify`; never push in stage 2.
Targeted runs name the binary: `--test journey_suites` for the
journeys, `--lib`-side unit pins run via
`scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint
--lib` with the test-name filter. The nextest filter spelling:
binary selectors separate (`-p taskboard-ui-slint --test
journey_suites`), test-name filters together in ONE
`-E 'test(a) | test(b)'`. Handoff block: `cargo fmt --all --
--check`, `cargo clippy --workspace --all-targets -- -D warnings`
(the pre-commit hook runs it gated), `scripts/run-quality-gates.sh
cargo nextest run --workspace`, `cargo test --doc --workspace`,
`cargo deny check`, and the FIVE UX gate lines of the header
(byte-identical counts; the timers-alarms, habit-family and
r7-create gates exit 1 under `--gate` on any tree — their
informational-mode lines are the baselines).
Known flake `it_restore_cli::us6_s2_nondelete_target_refuses_typed`
(#1888): comment on the issue and re-run; never change the test.

## 8. Sibling overlap and cut order

- **PR #2117 (`fix/ui-habit-quota-popover-walk`, head `4f8bc631e`)**
  — OPEN, operator-approved, in the dispatcher's landing queue.
  **Stage 2 of this chunk starts ONLY after it has landed**: fetch,
  verify `popover_walks` exists in the worktree's `keyscope.rs` and
  the quota walk arm in `special_scope_arms`, then rebase this
  branch onto the fetched `origin/main` before any edit (the
  §-header provenance note explains the number shifts). The overlap
  is exactly three files — `keyscope.rs`, `adapter/sync.rs`,
  `tests/journeys/m3b_overlay_stacking_journeys.rs` — all cited on
  the 2117 tree; this chunk's edits append beside #2117's shapes and
  expect clean appends at worst.
- The batch plan (`2026-12-21-low-tier-testing-batch-plan.md`) never
  dispatched #2111 (its §7 STOP record); its §7d stencil is honored
  (§5a). Its placement letter is superseded by §3.8's neighbour
  note.
- No other in-flight branch touches this chunk's files (verified from
  the fetched #2117 diff; the staging golden PRs the dispatcher
  queues behind #2117 touch goldens, not these files).

## 9. Mutation hand-off note (accept-list inventory)

`scripts/mutation-accepted.txt` (290 lines, read-only — nobody edits
it in a chunk): `grep -n
'taskboard-ui-slint/src/keyscope.rs\|adapter/sync.rs\|interpret.rs\|seams/timer.rs\|keymap/presets.rs\|actions.rs\|shell.rs\|keymap/mod.rs\|chain_oracle'`
returns ZERO rows — the crate's only entries are `presentation.rs`
and `view_state.rs` coordinates, none in any file this chunk
touches. This chunk's line shifts in `keyscope.rs`/`sync.rs` move no
accept-list row (both files carry none). The dispatcher carries
nothing; a future mutation chunk owes this diff no accept-list work.
Mutations stay out of stages 2/3 regardless (AGENTS §10).

## 10. Explicit non-goals and filed findings

- Chunk 1's then-out-of-scope siblings became chunk 2: the habit
  pause editor and the habit create form were filed as `#2150`
  (`backlog`, `bug`, `ui`, `p3`, `effort:low`, `scope:existing`,
  `needs-design`) with this plan cited; the operator's 2026-12-21
  option-1 ruling lifted `needs-design` and §12 is that ruling's
  chunk. The series pause editor (`#2154`) is the remaining member
  of the class — its own ruling precedes any chunk.
- NOT changed here: the pointer paths; the commit seam's shape; the
  keymap tables (no row anywhere — snapshots byte-identical, §6);
  the kiosk surface (the setter is desktop-gated); the walk-cursor
  lifecycle (§3.5 — matched to the other popovers, no clear);
  Ctrl+g dismissal parity for the setter (§3.2 — deliberately not
  added); the setter's own Shift+Tab journey gap (#2090 §10's
  recorded non-goal, not re-opened here).
- The quota's #2117 residual ("the opening focus grab is verified in
  the headless test build only") is that PR's recorded posture, not
  this chunk's.

## 11. Needs a ruling

**No** — for any chunk. Chunk 1's scope question is DECIDED
(operator ruling 2026-12-21, option B, quoted at the header); the one
follow-on a reader might raise — "a Global chord that today works
while the setter is open stops working under B" — is answered by the
ruling's own text and the confirmation ruling, with the flips
enumerated in §3.4/§5d. Chunk 2's scope question is DECIDED (#2150,
option 1, quoted at §12); the one follow-on IT raised — whether the
mask five-pack alone delivers the ruled sentence — is settled from
the tree, not by a new ruling: §12.2's containment law shows the
un-walked mask still lets a key reach the list underneath, and the
ruling's own key list (Tab/Shift+Tab among the popover's own keys)
names the setter's mechanism as the answer. Chunk 3's scope question
is DECIDED (#2154's ruling, quoted at §15 — the series pause is
covered and the rule is general). The two further unmasked members
the §16.1 enumeration found (#2157 the capture dialog, #2158 the
due/scheduled date editors) need NO ruling either — the type rule
covers them; their issues schedule the work, they change no posture.

## 12. Chunk 2 addendum — the pause editor and the create form take the keyboard over too (#2150)

- **Issue:** `#2150` (chunk 2's commit closes it). Operator ruling
  2026-12-21, option **1** — "the pause editor and the create form get
  the same keyboard takeover as the timer setter. While either is
  open, no key reaches the list underneath; only the popover's own
  keys work (one rule for all fielded popovers, as confirmed for the
  timer setter on #2111)."
- Filed from this addendum: `#2154` (the **series pause editor** — the
  recur-pause inline editor in the task detail, `task-view.slint:1862`,
  through-field `autofocus: true` at `:1914-1921`, flag
  `recur_pause_open` fed by no `scope_stack` boolean, no `masks()`
  entry, no census site — a THIRD mask-less twin of the same class).
  **Ruled 2026-12-21 while this chunk was in planning:** the operator
  answered #2154 — "my rule covers the series pause editor also, and
  it also covers any other popovers you find or create in the future.
  That this is to be a general rule, so there is consistent behaviour
  for all UI elements of a specific type." The series pause became
  chunk 3 (§15) and the rule became the type rule (§16).
  (The recurrence-rule editor itself is NOT part of this class: it is
  the `Flow::EditRecur` flow, already masked as `ContextId::RecurEditor`
  and a census site — `masks()` and `open_focus_site`'s
  `FocusSeam::RecurEditor` arm.)
- **Scope ruling status: GIVEN.** The one follow-on this addendum HAD
  to settle from the tree — whether the mask five-pack alone delivers
  "no key reaches the list underneath" — is settled by §12.2's
  containment law, not by a new ruling: the ruling's own key list
  (Tab/Shift+Tab among the popover's own keys, the #2111 confirmation's
  wording) and the timer-setter mechanism already answer it.

### 12.1 Verified premises — the reachability traces (all read on the *2117-tree* unless marked)

**The habit pause editor** (`habits-pause-open`; the section-level
inline editor, `habits.slint:387-478`):

- Mount: the seam `on_habits_pause_asked` (the row affordance; the
  keyboard twin is `ActionId::HabitPause`) seeds the subject and flips
  the flag (`seams/habit.rs:167-185`); the through-field's RULED
  autofocus (`autofocus: true`, ruling 45b — "the Pause click arms
  immediate date typing", `habits.slint:451-455`) takes Slint focus;
  the D20 engage pull holds Insert (`sync.rs:415-421`).
- **The chords leak IMMEDIATELY, even field-focused.** The insert
  chain is `[ViInsert, Global]` (`keyscope.rs:329-333`) and
  `ViInsert` deliberately shadows WITHOUT masking (*main-tree*
  `keymap/presets.rs:117` — "Ctrl-chords keep working while typing");
  `visible_chain` truncates only at masking contexts (*main-tree*
  `keymap/mod.rs:74-86`). So every Global chord resolves over the
  armed editor. PINNED today as the desired takeovers: `us4_s2`'s two
  pause legs (*2117-tree* m3b `:1516-1565`), `us4_s3`'s pause leg
  (`:1611-1644`), `us4_s5` leg 3 (`:3727-3759`). Under the mask these
  become inert — the flip amendments of §12.5.
- **The beneath-write faces leak after ONE raw Tab.** Tab binds
  nothing in the insert chain, the monopoly claims only printables
  (`keyscope.rs` `monopoly_declines` — "every bare printable — and
  Space"), so the intercept REJECTS Tab and Slint's native traversal
  moves focus (the entry-point law: "Unhandled rejects so delivery
  continues (Tab traversal)", `sync.rs:357-360`; the driver-side proof
  is the journeys' `tab_to`, `journeys_support.rs:493-503`, which raw-
  Tabs until a named stop holds focus). Focus lands on the editor's
  plain IconButtons (commit `habits.slint:466`, cancel `:472` — NOT
  activation publishers: `EditingFacts.activation-focus-count` is
  pushed only by ActivationStop/census/dropdown widgets), the D20
  disengage pull flips mode Normal (`sync.rs:423-429`), and the
  unmasked `[Today, ViNormal, Global]` chain resolves: bare Space
  routes `LogHabit` over the walk cursor (the reservation consult
  yields Return/Space only to activation publishers — `sync.rs:503-527`),
  bare Return routes `HabitEdit`, the vi alphabet and Delete resolve.
  The m3b legs' own comments state the recipe: "one raw Tab walks
  focus off the fields (the row's IconButtons are tab stops) before
  the chord resolves" (`us4_s3`, `:1613-1616`); `us4_s5` leg 3 pins
  the after-Tab resolution (`:3750-3759`).
- **The Escape face is already safe** — the doorway dismissal arm
  `habit_pause_dismisses` (`keyscope.rs:472-478`, consumed at
  `sync.rs:813-825` → `disarm_habit_pause` `:964-973` + the settle
  tail `:975-983`).

**The create form** (`habits-create-open`; the inline form,
`habits.slint:290-356`):

- Mount: the seam / `ActionId::HabitCreate` toggles the flag
  (`interpret.rs:570-573`); the form mounts with BOTH fields
  `autofocus: false` (`habits.slint:298`, `:316`) — **nothing
  focuses at open and mode stays Normal**.
- **The beneath-write faces leak IMMEDIATELY, from the first stroke,
  with no Tab step at all**: the unmasked `[Today, ViNormal, Global]`
  chain is visible at arm time — bare Space routes `LogHabit` over the
  walk cursor, bare Return routes `HabitEdit` (the #2111 DIAG faces,
  one popover earlier). No existing journey pins any of this: the
  create legs (`us1_s2`/`us1_s3`, habit_family `:1146`/`:1207`;
  batch3a1 `:219-330`) click the fields first and stroke only the
  form's own keys — the create form's chord/beneath posture is
  UNPINNED today, so its inertness gets first-time pins, no flip
  companions.
- **The Escape face is already safe** — `habit_create_dismisses`
  (`keyscope.rs:463-469`, consumed at `sync.rs:805-811` →
  `disarm_habit_create` `:951-963`).

**Why the mask alone is NOT enough (the containment law).** Under a
bare zero-row mask head with no walk arm, bare Tab still resolves
`Unhandled`, the intercept rejects, and the native traversal walks
Slint focus OUT of the popover into the beneath rows' controls; Return
or Space then resolve `Unhandled` too, the intercept rejects again,
and the FOCUSED beneath-row button receives the stroke through Slint
delivery — focused buttons receive Return/Space that way in this app
(the setter's walk lands the commit stop and Return commits through
the stop's raw-key half, `board_drag_and_timers_journeys.rs:2017`).
A key would still reach the list underneath — the ruled sentence
violated. The setter and the quota close exactly this face with the
WALK ARM ("the native traversal would move, then leak out of the
popover the moment a non-field stop flipped the mode — the clamp is
the containment mechanism", `keyscope.rs:526-545`'s `popover_walks`
doc). "The same takeover as the timer setter" therefore includes the
contained walk; the ruling's own key list names Tab/Shift+Tab among
the popover's own keys. Chunk 1 needed no walk work because the
setter already had its arm (#2090); chunk 2 adds one per popover.

### 12.2 Decisions (binding)

1. **The mechanism is the quota/setter idiom applied twice** — per
   popover:
   - `src/actions.rs` (*main-tree*): `ContextId::HabitPause` /
     `ContextId::HabitCreate` variants after chunk 1's `TimerSetter`
     (docs: the total-mask twins of `HabitQuota` — the #2150 option-1
     ruling; note the same-named `ActionId::HabitPause`/`HabitCreate`
     variants are a DIFFERENT enum) + the `name()` arms
     `"habit-pause"` / `"habit-create"` (`:161-194`).
   - `src/shell.rs` (*main-tree* `:43+`): `pub habit_pause: bool` /
     `pub habit_create: bool` beside `habit_quota` (chunk 1 verified
     every `KeymapShell` literal construction site struct-updates;
     stage 2 re-verifies).
   - `src/keyscope.rs`, `scope_stack` (*2117-tree*): the two boolean
     arms immediately after chunk 1's `timer_setter` arm (itself after
     `habit_quota` `:265-273`, before `habit_editor` `:274`) —
     `vec![ContextId::HabitPause, ContextId::ViInsert, ContextId::Global]`
     / the create twin, the quota-twin comments naming #2150 option 1.
   - `src/keymap/presets.rs`, `masks()` (*main-tree*): the two entries
     after chunk 1's `TimerSetter` (the popover family order:
     `HabitQuota`, `TimerSetter`, `HabitPause`, `HabitCreate`,
     `HabitEditor`, …), with the ruling comments.
   - `src/adapter/sync.rs`, `sync_view_context` (*2117-tree*, beside
     the quota pull `:2320`): `self.shell.habit_pause =
     window.get_habits_pause_open();` / the create twin — the getters
     the dismissal arms already read (`sync.rs:805`/`:813`). No
     explicit `false` in the disarms (the §3.1 self-healing precedent).
   - `src/adapter/sync.rs`, `special_scope_arms`: the two walk arms
     beside the quota's (`:839-843`) —
     `if crate::keyscope::popover_walks(window.get_habits_pause_open(),
     stroke) { Self::step_mask_walk(window, stroke.shift); return
     Some(true); }` / the create twin.
   - **Census membership** (`adapter/mod.rs` + `sync.rs`):
     `FocusSeam::HabitPause => 20` / `FocusSeam::HabitCreate => 21`
     (the quota is 19; neither is subject-affine — the quota's doc
     carries), the `open_focus_site` arms beside the quota's
     (`sync.rs:1944-1946`), and both variants in `mask_armed`'s host
     set (`:1970-1989`). Census membership is not optional plumbing:
     `MaskWalkFacts.armed` is pushed from `mask_armed(window)`
     (`sync.rs:2189-2191`) and the panels' consumption edges gate on
     it; the generic census pass then mints the focus origin while
     open and restores on close (`sync.rs:2192-2204`) — the quota's
     #2117 shape. **Close-face consequence, enumerated for the
     operator's review:** both popovers' closes join the census
     restore (the origin lands on the recorded anchor — the walked
     row, else the view), the quota's close shape, instead of today's
     plain view-scope refocus; no pinned journey asserts the pause/
     create close focus posture, so nothing flips.
2. **The panel halves — the #2102 `HabitQuotaEditor` shape
   (`habits.slint:748-800`) — live beside the editors.**
   - **Pause editor**: stop ladder 0 the STARTS field, 1 the THROUGH
     field, 2 the commit button, 3 the cancel button —
     `watch-extent: 4`; the consumption edge (`changed
     watch-mask-nonce` → `grab-mask-control(index)`); the cursor
     pushes on the stops; and NO init grab — the through-field's
     ruled autofocus IS the mount posture, its focus gain pushes
     cursor 1 (the stops' own `changed focused` pushes, the quota
     idiom). The host (`app-window.slint:1457-1468`) binds
     `walk-stops` to the editor's declared extent — today `1`, a
     DEGENERATE arm that would re-pin the walk at row 0 (the #2074
     bug class — the panel must own the extent; the binding rides the
     section's published facts like the geometry already does, the
     `HabitPauseFacts` conduit).
   - **Create form** (no overlay host — the extent law rides the
     form's own panel half, the quota-editor's init spelling): stop
     ladder 0 the title field, 1 the quota field, 2 the target
     SegmentedControl, 3 the Create button, 4 the Cancel button, plus
     the board-picker stop joining while `create-board-picker-mounted`
     (the extent is the mounted-stop expression, re-armed by
     `changed` — the quota's "changed watch-extent" spelling);
     `init =>` arms extent/cursor 0 AND grabs stop 0 — **the title
     field takes the mount focus** (the quota's law-4 cursor-0
     arming; also the r7 UX plan's own US-1/S1 outcome "the inline
     create form mounts below the header, armed, title field
     focused" — the code's `autofocus: false` never delivered that
     accepted row; the grab aligns the code with it). If the plain
     init grab does not take on the inline mount, the labels
     overlay's post-mount grab is the recorded fallback (#2102's
     measured note).
   - **Duplication posture** (coding_guidelines §1): the walk arms
     REUSE the shared `popover_walks(open, stroke)` helper — the open
     flag is the per-arm distinguishing token, the #2117
     generalization chunk 1 already rides. The two `scope_stack` arms
     are the house's established short vec-arm shape (six existing
     siblings). The two panel halves are per-surface stop ladders —
     the `HabitQuotaEditor`/`TimerSetter` precedent: a shared
     component would need per-stop grab targets slint cannot
     parameterize, so each editor declares its own ladder (the
     per-arm distinguishing token is the grab mapping).
3. **ZERO keymap rows for both popovers** — §3.2's reasoning carries
   verbatim: both have doorway dismissal arms; dismiss rows would be
   unreachable data; the `modal_dismiss_reachability` classification
   is unchanged. **Both keymap snapshots stay byte-identical** (§12.6).
4. **What remains reachable while each popover holds** — §3.3's set,
   twice: typed text (the monopoly; the pause date fields, the create
   title/quota fields), Return in a field (the field's accepted = the
   form's own commit), Escape (the dismissal arm), bare
   Tab/Shift+Tab (the panel's own clamp walk), Return/Space on a
   focused button stop (the resolver's Unhandled tail yields; commit/
   cancel activate — the pause CANCEL writes nothing, the
   destructive-role law; the create CANCEL discards the draft).
   NOTHING else resolves: the visible chain is the zero-binding head
   alone → every other stroke starves → inert consume. The pointer
   routes: unchanged (the pause strips, `us4_s5` leg 6; the create
   form is pointer-native inline).
5. **The chord-route flips are the ruled consequence** — every
   amended pin asserts MORE exclusivity, each citing the 2026-12-21
   #2150 option-1 ruling:
   - `us4_s2_chord_takeover_closes_armed_vm_modal`'s TWO PAUSE legs
     (*2117-tree* m3b `:1516-1565`): the chord is inert (nothing
     mounts), the editor stays armed, `assert_commands(&[])`, then
     Escape dismisses the editor (the quota-twin shape of chunk 1's
     setter re-pins).
   - `us4_s3_habit_history_takeover_closes_armed_popovers`' pause leg
     (`:1611-1644`): same re-pin; the leg's raw Tab stroke STAYS (the
     walked-off-fields posture is the stronger pin — the chord is
     inert in both phases under the mask).
   - `us4_s5_row_menu_chord_takeover_closes_armed_popovers` leg 3
     (`:3727-3759`): BOTH halves re-pin inert (the insert-phase
     declination already reads inert; the after-Tab resolution
     flips), then Escape dismisses the editor.
   - The CREATE form: no existing chord legs anywhere — nothing to
     amend; its inertness is pinned by §12.4's new legs.
   - The stacking inventory (*main-tree*
     `overlay_host_stacking_inventory.rs:646-708`): the FIVE
     `("habits-pause", …)` chord-route rows — `menu-host`,
     `undo-picker`, `other Global-bound openers…`, `export-dialog`,
     `habit-history` — re-verdict `ExclusiveByMask` with the quota's
     wording (`:489-511` template: the arming head is a total mask;
     the pointer route is underlay-exclusive the same way); the block
     comments above the B3/B3b rows (`:578-584`, `:606-612`,
     `:620-625`, `:682-686`) retire their "arms no key mask"/
     "mask-less" clauses. The `("timer-setter","habits-pause")` and
     `("habits-quota","habits-pause")` rows KEEP `ExclusiveByAdapter`
     (the direct opener settles are unchanged). The create form has
     NO inventory rows — it mounts no overlay host and is not in the
     truth table's universe.
   - The m3b overlay contract UX plan: US-4/S2's row (chunk 1's §5d
     amendment) gains the pause face — the outcome cell names the
     `HabitPause` total mask + the new journey names; AC-2's
     "mask-less independent popover armed (timer-setter)" note
     extends with the pause rows' conversion. The habit-family and
     r7-create UX plans: cited, NO row change (§ header).
6. **The view-state walk cursor: unchanged** (§3.5 carries — the
   truncated chain resolves no Action; on close the census restore
   lands the recorded origin, the quota's close shape; no cursor
   clear/restore invented).
7. **Test layer** — the journey harness, beside chunk 1's legs: the
   six new legs live in
   `tests/journeys/m3b_overlay_stacking_journeys.rs` in chunk 1's
   block (immediately before
   `us4_s2_the_quota_mask_blocks_the_chords`). Typed outcomes only:
   the drained lane, the view identity, the mount bits
   (`get_habits_pause_open()` / `get_habits_create_open()`),
   `focused_label` landings, the `mask_facts` triple — never status/
   error text; no sleeps; `advance_time(0)` ticks only.

### 12.3 The pause editor's own keys — one journey per key

| Panel key | Existing journey that catches a regression |
|---|---|
| Escape (dismiss, writes nothing) | `us4_s1_escape_cancels_pause_editor` (habit_surface `:508`) |
| typed date text (the monopoly) | `us2_s2_pause_past_date_refuses_and_stays_open` (habit_family `:250`) + `us5_s3_future_start_stages_without_dispatch` (pause_span `:172`) |
| Return in the through-field (commit) | `us2_s2_pause_commit_routes_the_exact_command` (habit_family `:223`) + `us5_s4_commit_plans_the_scheduled_span` (pause_span `:203`) |
| the commit button | `us2_s2_pause_commit_routes_the_exact_command` (pointer route, unchanged) |
| the cancel button | `us2_s1_pause_editor_mounts_and_cancels_clean` (habit_family `:197`) |
| Tab/Shift+Tab (the NEW walk) | NEW `us4_s2_the_pause_walk_stays_inside_the_editor` (§12.4) |
| outside click (the strips) | `us4_s2_outside_click_cancels_clean` + `habit_pause_on_anchor_host_preserves_inside_clicks_and_dismisses_on_all_four_outside_bands` (habit_surface `:601`) |
| census close-restore | joins via §12.2.1's generic pass; `us4_s1_escape_cancels_pause_editor`'s flag+drain asserts stay green |

**The create form's own keys — one journey per key:**

| Panel key | Existing journey that catches a regression |
|---|---|
| Escape (disarm, draft discarded) | `us1_s3_create_target_pick_shows_via_selected_index`'s tail (habit_family `:1207`) + `habit_create_toggles_and_escape_disarms_without_shadowing` (view_component_tests `:1155`) |
| typed title (the monopoly) | `us1_s2_create_title_draft_echoes_and_commits_on_return` (habit_family `:1146`) |
| Return in the title field (commit) | `us1_s2_create_title_draft_echoes_and_commits_on_return` (habit_family `:1146`) |
| the quota field | the batch3a1 create legs (`:219-330`) |
| the target segments | `us1_s3_create_target_pick_shows_via_selected_index` (habit_family `:1207`) |
| the board picker | the batch3a1 picker legs (`:255-320`) |
| Tab/Shift+Tab (the NEW walk) | NEW `us4_s2_the_create_walk_stays_inside_the_form` (§12.4) |

### 12.4 Named tests (exact) — chunk 2

New legs (the m3b file, chunk 1's block, RED on the un-edited tree,
GREEN after):

| Test | Strokes + typed assertions | RED reason on the un-edited tree |
|---|---|---|
| `us4_s2_bare_space_over_the_armed_pause_editor_never_logs_the_beneath_habit` | seat the cursor (`NavLastItem` + tick); `invoke_habits_pause_asked(0)` + tick (assert `get_habits_pause_open()`); `tab_to(harness, "Cancel pause")` (the native hops off the fields); bare `Space` + tick | `LogHabit` drains — the Today Space row resolves over the walk cursor in the unmasked Normal chain (the focused cancel button is no activation publisher, so the reservation never yields). GREEN: `assert_commands(&[])` (the focused cancel button takes the Space through the Unhandled tail — cancel writes nothing), `get_habits_pause_open()` false (its own key closed it), view stays `Today` |
| `us4_s2_bare_return_over_the_armed_pause_editor_never_opens_the_beneath_editor` | same setup; bare `Return` + tick | the view flips `TaskDetail` — HabitEdit mounts the editor beneath the open popover. GREEN: `assert_commands(&[])`, view stays `Today`, the editor closed by its own Return |
| `us4_s2_bare_space_over_the_armed_create_form_never_logs_the_beneath_habit` | seat the cursor; `invoke_habits_create_asked()` + tick (assert `get_habits_create_open()`); bare `Space` + tick — NO Tab (the form arms fieldless, mode Normal at once) | `LogHabit` drains from the first stroke. GREEN: `assert_commands(&[])`, `get_habits_create_open()` stays true (nothing focused to take the stroke — plain inert), view stays `Today` |
| `us4_s2_bare_return_over_the_armed_create_form_never_opens_the_beneath_editor` | same setup; bare `Return` + tick | the view flips `TaskDetail`. GREEN: `assert_commands(&[])`, the form stays armed, view stays `Today` |
| `us4_s2_the_pause_walk_stays_inside_the_editor` | arm the editor; five raw Tab hops + ticks; every landing's `focused_label` ∈ the editor's four stop labels; `mask_facts` reads `(true, 4, k, …)` stepping; one Shift+Tab walks backwards | today the walk IS the native traversal: a hop lands on a habit row's control beneath (focus escapes the editor; the mask facts read the degenerate host arm) |
| `us4_s2_the_create_walk_stays_inside_the_form` | arm the form; the FIRST Tab lands stop 0 (the title field — the mount grab's face); hops stay within the form's stops; Shift+Tab backwards | today no stop-0 mount grab and no ladder: the first Tab lands wherever the native traversal starts |

Structural pins (green on the fixed tree; bites RED — the §4
throwaway-edit protocol):

| Test | Home | Contract | Bite |
|---|---|---|---|
| `habit_pause_arms_its_masking_scope_head` | `keyscope.rs` `#[cfg(test)]`, beside the quota twin (*2117-tree* `:1470`) | `KeymapShell { habit_pause: true, view: Some(ContextId::Today), ..KeymapShell::default() }` → `scope_stack == [HabitPause, ViInsert, Global]` | remove the arm → `[Today, ViNormal, Global]` → RED |
| `habit_create_arms_its_masking_scope_head` | twin | `habit_create: true` → `[HabitCreate, ViInsert, Global]` | twin |

### 12.5 Amended contracts

| Test | Home | Amendment |
|---|---|---|
| `presets_mask_only_the_modal_contexts` | `keymap/mod.rs:1746` (*main-tree*) | the expected vec gains `HabitPause`, `HabitCreate` after chunk 1's `TimerSetter`, with the ruling comments; nothing else moves |
| `shell_modal_chains()` | `chain_oracle.rs:62` (*main-tree*; chunk 1 makes it 8) | `("habit-pause", …)` and `("habit-create", …)` join — array 8→10; NO bite test (oracle-coverage honesty, §5c's note) |
| the five pause stacking-inventory rows + the block comments | *main-tree* `overlay_host_stacking_inventory.rs:646-708` | see §12.2.5 |
| m3b overlay contract UX plan US-4/S2 + AC-2 | `.artifacts/plans/2026-12-04-m3b-overlay-stacking-contract-ux-plan.md` | the pause face joins the mask note (§12.2.5) |

### 12.6 Goldens and keymap snapshots (chunk 2)

- **Goldens: NONE — zero golden bytes expected.** No committed
  golden, sidecar, manifest or atlas frame captures either popover
  open or any popover keyboard posture (verified: the `today-habits-*`
  fixtures render the section CLOSED, manifest `:302`/`:326`; no
  pause/create-form-open entry exists). The one render-adjacent delta
  — the create form's stop-0 mount grab gives the title field a
  focus ring while the form is armed — touches no committed golden
  because none captures the armed form. A golden diff is a STOP.
- **Keymap snapshots: byte-identical** (§12.2.3 — zero rows; unbound
  contexts appear nowhere). A snapshot diff is a STOP.

### 12.7 Sibling overlap and shared files (chunk 2)

- **#2065** (the fielded-popover close paths never run the D20 reset
  seam — it names `disarm_habit_create` and the habit-pause COMMIT
  path among its sites): chunk 2 adds NO reset-seam calls and NO
  explicit mirror drops — the mirror pull is the self-healing truth
  (§3.1's precedent) and chunk 2 does not touch either disarm funnel
  (the pause funnel already settles; the create funnel's missing
  settle is #2065's own finding, not a mask requirement). Shared
  file: `adapter/sync.rs` — different functions.
- **#2074/#2075** (the entries overlay's masked-walk extent/landing
  bugs): chunk 2 adds two NEW walk sites in the same machinery class.
  The #2074 lesson is binding on §12.2.2: the panel half must arm the
  extent (the host's degenerate `walk-stops: 1` must never win the
  init race). Shared surface: the `MaskWalkFacts` global (no shared
  line — the entries sites live in `track-entries.slint`/
  `date-picker.slint`, untouched).
- The §8 sequencing carries for the WHOLE plan: stage 2 starts only
  after PR #2117 (`fix/ui-habit-quota-popover-walk`) has landed
  (verified 2026-12-21: still OPEN), then rebase first; the 2117-tree
  citations shift with the rebase; the SHAPES do not.

### 12.8 Mutation hand-off note (chunk 2)

`scripts/mutation-accepted.txt` (290 lines, read-only): the grep for
every chunk-2 production file (`actions.rs`, `shell.rs`, `keyscope.rs`,
`keymap/presets.rs`, `keymap/mod.rs`, `chain_oracle.rs`,
`adapter/sync.rs`, `adapter/mod.rs`) returns **0 rows** (verified
2026-12-21; the crate's only accept-list files are `presentation.rs`
and `view_state.rs`). The `habits.slint` panel halves are slint — not
mutant targets. Chunk 2's line shifts move no accept-list row.
Mutations stay out of stages 2/3 regardless (AGENTS §10).

## 15. Chunk 3 addendum — the series pause editor takes the keyboard over too (#2154)

- **Issue:** `#2154` (chunk 3's commit closes it). Operator ruling
  2026-12-21: "my rule covers the series pause editor also, and it
  also covers any other popovers you find or create in the future.
  That this is to be a general rule, so there is consistent behaviour
  for all UI elements of a specific type." `needs-design` is off the
  issue; its label set is the complete
  `backlog`/`bug`/`ui`/`p3`/`effort:low`/`scope:existing`.

### 15.1 Verified premises — the reachability trace (all read on the *2117-tree* unless marked)

**The series pause editor** (`recur_pause_open`, an ADAPTER-OWNED
field — not a window property; the detail's recur-row inline editor,
`task-view.slint:1862-1950`):

- Mount: the recur row's `task-recur-pause-asked` seam routes
  `ActionId::SeriesPause` (`seams/recur.rs:156-160`; the keyboard twin
  is TaskDetail's `Ctrl+Shift+y`, *main-tree* `presets.rs:909-913`)
  → `UiEffect::SeriesPauseOpen` clears the rule cursor, seeds the
  fields, flips the flag and forces the refresh (`interpret.rs:372-392`
  — NOT a sibling settle: `IndependentPopover` is
  `{TimerSetter, HabitQuota, HabitPause}` only, `adapter/mod.rs:91-95`,
  so the series pause never settles nor is settled by the other
  popovers' openers). The through-field's explicit autofocus opt-in
  (ruling 45b, `task-view.slint:1914-1921`) takes Slint focus; the
  D20 engage pull holds Insert.
- **The chords leak IMMEDIATELY, even field-focused** — the same
  `[ViInsert, Global]` visible-tail mechanics as §12.1 (`ViInsert`
  shadows without masking, *main-tree* `presets.rs:117`), with one
  WORSE wrinkle: the series pause is not an `IndependentPopover`, so
  the chord's takeover does NOT settle it — the menu/undo-picker/
  history/row-menu chords STACK the new modal over the open editor
  (no existing journey pins this; the m3b sweep never enumerated the
  series pause — it is not an overlay host).
- **The beneath-write faces leak after ONE raw Tab** (the §12.1
  mechanics verbatim: Tab unbound in insert → the intercept rejects →
  native traversal → the plain commit/cancel IconButtons
  (`task-view.slint:1933-1947`) publish no activation focus → the D20
  disengage pull flips Normal → the unmasked `[TaskDetail, ViNormal,
  Global]` chain resolves), and the detail's own rows make the faces
  the #2111 faces exactly: bare **Space** = `(TaskComplete, TaskDetail,
  ["Space"])` (*main-tree* `presets.rs`) — a real engine write on the
  subject task beneath the open editor; bare **Return** =
  `(TaskTitleEdit, TaskDetail, ["Return"])` — the title editor mounts
  beneath; the F-key editors (F2/F5/F6/F7), the detail walk
  (Tab/arrows) and the vi alphabet resolve too.
- **The Escape face is NOT safe — and there is no dismissal arm.**
  `special_scope_arms` has no series-pause arm (the setter, create and
  habit-pause arms exist; the recur-pause has none), so bare Escape
  today resolves the chain: with the field focused, Global's
  `(TaskMoveCancel, Global, ["Escape"])` (*main-tree* `presets.rs:669`)
  cancels the walk BENEATH the open editor and the editor stays open.
  The cancel seam exists (`on_task_recur_pause_cancelled`,
  `seams/recur.rs:208-216`: flag + drafts cleared, refresh, the #1801
  `settle_popover_disarm_facts` tail) but nothing routes Escape to it.
  Chunk 3 therefore adds the doorway arm (the twins' shape) and
  extracts the funnel — ZERO keymap rows still holds (the arm is the
  route; a dismiss row would be unreachable data behind it, §3.2's
  law).

### 15.2 Decisions (binding)

1. **The mechanism is the chunk-2 idiom applied once more**, with the
   adapter-owned-flag deltas:
   - `ContextId::SeriesPause` variant after chunk 2's `HabitCreate`
     + `name()` `"series-pause"`; `KeymapShell.series_pause: bool`;
     the `scope_stack` arm after chunk 2's `habit_create` arm;
     the `masks()` entry after `HabitCreate`.
   - The mirror pull reads the adapter's OWN field —
     `self.shell.series_pause = self.recur_pause_open;` (the
     `export_dialog` precedent, `sync_view_context`'s adapter-truth
     pulls) — beside chunk 2's pulls; no window getter exists and
     none is added.
   - `series_pause_dismisses` (`keyscope.rs`, the
     `habit_pause_dismisses` twin) consumed in `special_scope_arms`
     → **`disarm_series_pause`** — the cancel seam's body extracted
     into the funnel (`seams/recur.rs:208-216`'s four statements +
     the settle tail; the seam then calls the funnel — byte-equal
     cancel behavior), and the arm's tail keeps the twins' focus
     handback (`exit_focus_handoff` else `invoke_refocus_view`).
   - The walk arm (`popover_walks(self.recur_pause_open, stroke)`)
     beside chunk 2's — the open-bit argument is the per-arm
     distinguishing token, and chunk 3 passes the adapter's own field
     (`self.recur_pause_open`, in scope in the method) where chunk 2
     passed the window getters.
   - Census membership: `FocusSeam::SeriesPause => 22` (not
     subject-affine), the `open_focus_site` arm
     (`if self.recur_pause_open`), the `mask_armed` membership — the
     generic census pass then mints/restores (§12.2.1's consequence
     note applies).
2. **The panel half** — the series pause editor's stop ladder 0 the
   STARTS field, 1 the THROUGH field (the ruled autofocus is the
   mount posture; its focus gain pushes cursor 1 — NO init grab, the
   pause-editor twin), 2 the commit button, 3 the cancel button —
   `watch-extent: 4`, the consumption edge and cursor pushes living
   in `task-view.slint`'s recur-pause block (no overlay host — the
   extent law rides the panel half directly, the create form's
   spelling), the #2074 lesson binding (the panel arms the extent;
   nothing else writes it while the editor holds).
3. **ZERO keymap rows** (§12.2.3's law; the new dismissal arm carries
   Escape; `modal_dismiss_reachability`'s classification gains the
   series pause in the doorway-arm surface class — stage 2 checks
   that inventory's table and adds the row if the table enumerates
   per-surface entries). **Snapshots byte-identical** (§15.5).
4. **What remains reachable while the editor holds** — the §12.2.4
   set: typed date text, Return in the through-field (the commit seam
   — the trust boundary, `seams/recur.rs:169-205`), Escape (the NEW
   arm → cancel writes nothing), Tab/Shift+Tab (the panel's own
   walk), Return/Space on a focused button stop. NOTHING else.
5. **The flip inventory: EMPTY for existing pins** — no journey pins
   any chord/beneath key over the armed series pause (the
   series-pause families — `pause_span_journeys.rs` US-5/US-6,
   `m3a_confirm_strip_and_autofocus_journeys.rs:473-489`,
   `keymap_consistency_wave1_journeys.rs:115` — pin the editor's OWN
   open/type/commit/cancel/focus grammar, all unchanged; the stacking
   inventory has no series-pause rows — not an overlay host). The
   m3b UX plan's US-4/S2 row gains the series-pause face (chunk 2's
   §12.2.5 amendment extends once more, naming the type rule); the
   recurrence-family plan: cited, NO row change (§ header).
6. **The view-state walk cursor: unchanged** (§12.2.6 carries; the
   opener's own `clear_rule_cursor` is the recurrence editor's
   cursor, not the walk cursor — untouched).

### 15.3 Named tests (exact) — chunk 3

New legs (the m3b file, the shared block; setup per the
`pause_span_journeys` idiom: a recur-bearing task seeded
(`state_recur_task`-style fixture — the `pause_span_journeys.rs:620-637`
recipe: `journey_state` + the recur rule inserted, the pinned clock,
`NavFocusBoard` + `NavFirstItem` + `TaskEdit` to seat the detail on
the task) then `invoke_task_recur_pause_asked()` + tick; the walk
cursor's seat is the DETAIL's subject — the leak's beneath row is the
subject task itself):

| Test | Strokes + typed assertions | RED reason on the un-edited tree |
|---|---|---|
| `us4_s2_bare_space_over_the_armed_series_pause_never_completes_the_beneath_task` | arm the editor; `tab_to(harness, "Cancel pause")` (the native hops off the fields — the detail's cancel button label); bare `Space` + tick | `TaskComplete` drains — the detail's Space row completes the SUBJECT task beneath the open editor. GREEN: `assert_commands(&[])` (the focused cancel takes the Space — cancel writes nothing), `get_task_model().recur_pause_open` false, the detail view unchanged |
| `us4_s2_bare_return_over_the_armed_series_pause_never_edits_the_beneath_title` | same setup; bare `Return` + tick | `TaskTitleEdit` fires — the title editor mounts beneath the open editor. GREEN: `assert_commands(&[])`, the pause editor closed by its own Return, no title editor mounted |
| `us4_s2_bare_escape_dismisses_the_armed_series_pause` | arm the editor (field focused); bare `Escape` + tick | Global's `TaskMoveCancel` resolves beneath (the walk cancel runs) and the editor STAYS open. GREEN: `get_task_model().recur_pause_open` false, `assert_commands(&[])` (cancel writes nothing) |
| `us4_s2_the_menu_chord_over_the_armed_series_pause_is_inert` | arm the editor; `Ctrl+Shift+m` + tick | the menu OPENS and STACKS over the still-open editor (no settle — the series pause is not an `IndependentPopover`). GREEN: nothing mounts, `assert_commands(&[])`, the editor stays armed, then Escape dismisses it |
| `us4_s2_the_series_pause_walk_stays_inside_the_editor` | arm the editor; five raw Tab hops + ticks; every landing's `focused_label` ∈ the editor's four stop labels; `mask_facts` reads `(true, 4, k, …)`; one Shift+Tab backwards | today the walk is the native traversal: focus escapes into the detail's controls |

Structural pin: `series_pause_arms_its_masking_scope_head` (the
keyscope twin; `series_pause: true` → `[SeriesPause, ViInsert,
Global]`; bite: remove the arm).

### 15.4 Amended contracts — chunk 3

| Test | Home | Amendment |
|---|---|---|
| `presets_mask_only_the_modal_contexts` | `keymap/mod.rs:1746` (*main-tree*) | the expected vec gains `SeriesPause` after chunk 2's `HabitCreate` |
| `shell_modal_chains()` | `chain_oracle.rs:62` (*main-tree*; chunk 2 makes it 10) | `("series-pause", …)` joins — array 10→11; NO bite test (§5c's note) |
| `scope_head_declares_the_masking_modals_and_nothing_else` | `surfaces.rs:1093` (*2117-tree*) | UNCHANGED (the series pause arms via the `KeymapShell` boolean, not a flow head — the test's population is untouched) |
| m3b UX plan US-4/S2 | the m3b plan | the series-pause face joins the mask note (the type rule cited) |

### 15.5 Goldens and keymap snapshots — chunk 3

**Goldens: NONE** (no committed golden captures the series pause open
or any keyboard posture; the recur-pause block renders inside the
task detail the goldens already frame CLOSED — verified: no
recur-pause entry in the goldens manifest). **Keymap snapshots:
byte-identical** (zero rows; the zero-row context appears nowhere).
A diff in either is a STOP.

### 15.6 Sibling overlap — chunk 3

- **#2065** names `on_task_recur_pause_accepted` (the COMMIT path's
  missing D20 reset) among its sites — chunk 3 does NOT touch the
  commit path (the funnel extraction moves only the CANCEL seam's
  body, which already settles). Shared file: `seams/recur.rs`,
  different functions; `adapter/sync.rs` per §12.7.
- The §8/§12.7 sequencing carries (PR #2117 lands first; rebase;
  re-verify the coordinates).

## 16. The fielded-popover type rule — the enumeration and its census

- **The rule (operator ruling 2026-12-21, #2154):** every fielded
  popover takes the keyboard over while it is open — no key reaches
  the surface underneath; only the popover's own keys work. It is a
  TYPE rule: a fielded popover found or added later inherits the
  posture with no new ruling.
- **The docs home (§16.3):** `docs/widget_interactions.org`'s
  "The single key scope (§5.1) — the key-scope containment law
  (#870)" section — where the key-scope/mask laws and their Decision
  numbering live. Chunk 3 adds the rule there as a law paragraph
  beside the capture-law yield exception, citing the ruling and
  naming the §16.2 census as its guard.

### 16.1 The enumeration (two independent scans, the #2082 lesson)

Scan A walked the adapter facts that feed `scope_stack` — every
`KeymapShell` boolean (*2117-tree* `shell.rs:43-140`) plus every
`FlowTag::scope_head` head (`surfaces.rs:508-537`). Scan B walked the
overlay/overlay-host population independently — every
`AnchoredOverlayHost`/`ModalDialogHost`/`ChildOverlayPanel` mount in
the window and view sources (`app-window.slint`: hosts at `:1281`,
`:1457`, `:1469`, `:1625`, `:1781`, `:2079`, `:2200`, `:2310`,
`:2363`, `:2455`, `:2488`, `:2522`, `:2550`, `:2581`, `:2656`,
`:2702`, `:2736`, `:2765`, plus the timer unit's host and the view-
level mounts), then classified each by whether it hosts a text or
date/time field. The scans agree on every member — the union is the
class. The table (fielded popovers only; row-list flyouts, menus,
grids and read-only surfaces are outside the type's universe and
unlisted):

| Surface | file:line (*2117-tree* unless marked) | Hosts fields? | Arms a mask? (evidence) | Leak faces on today's tree | Disposition |
|---|---|---|---|---|---|
| Timer setter | `app-window.slint` timer unit (§1 of chunk 1) | yes (label field, quick list) | **YES after chunk 1** (`ContextId::TimerSetter`; none before) | chords + beneath keys (the #2111 measurement) | chunk 1 |
| Habit pause editor | `habits.slint:387-478` + host `app-window.slint:1457` | yes (two date fields) | **YES after chunk 2** (`ContextId::HabitPause`; none before) | chords immediate; Space/Return after one raw Tab (the m3b legs pin the takeovers) | chunk 2 |
| Habit create form | `habits.slint:290-356` (no host — inline) | yes (title, quota) | **YES after chunk 2** (`ContextId::HabitCreate`; none before) | leaks from the FIRST stroke (fieldless mount) | chunk 2 |
| Series pause editor | `task-view.slint:1862-1950` (no host — inline) | yes (two date fields) | **YES after chunk 3** (`ContextId::SeriesPause`; none before — no boolean, no head, no masks() entry) | chords immediate (and STACKING — not an `IndependentPopover`); Space=TaskComplete/Return=TaskTitleEdit after one raw Tab; Escape cancels the walk beneath | **chunk 3** |
| Capture dialog | `app-window.slint:2363-2426` | yes (title field + target rows) | **NO** — `Flow::Capture`'s empty head (`surfaces.rs:537`), no boolean, no masks() entry | the class's two faces (chords over `[ViInsert, Global]`; beneath keys after Tab) | filed `#2157` (its own Escape discard + `walk-stops: 2` exist; needs the mask + the raw-Tab arm) |
| Due / scheduled date editors (one host) | `app-window.slint:1265-1281+` (`editor-overlay`) | yes (the date text field) | **NO** — `Flow::EditDate`'s empty head, no boolean, no masks() entry | the class's two faces over `[TaskDetail, ViNormal, Global]` | filed `#2158` (has the census, the clamp and the Tab/Down arms already; needs the mask + the dismissal-contract work — the vi clean-close law is the sensitive part) |
| Habit quota popover | host `app-window.slint:1469` | no (steppers, phrase, save) | YES (`ContextId::HabitQuota`, #1744) | none (masked) | masked; outside the type (not fielded) — listed for completeness |
| Track entries overlay (+ modal twin) | hosts `app-window.slint:1625`/`:1781` | yes (the entry form) | YES (`ContextId::TrackEntries`) | none | masked ✓ |
| Recurrence-rule editor | host `app-window.slint:2455` | yes | YES (`ContextId::RecurEditor`, the `Flow::EditRecur` head) | none | masked ✓ |
| Export dialog | host `app-window.slint:2488` | yes | YES (`ContextId::ExportDialog`) | none | masked ✓ |
| Search palette | host `app-window.slint:2522` | yes (the search field) | YES (`ContextId::Palette`) | none | masked ✓ |
| Labels overlay | the labels mounts (masked head) | yes (create-label) | YES (`ContextId::Labels`) | none | masked ✓ |
| Full habit editor | the TaskDetail root (the variant mount) | yes | YES (`ContextId::HabitEditor`, #1780) | none | masked ✓ |
| Habit history / undo picker / cascade confirm / board color / focus overlay / review walk / menu / alarm window | their hosts (`:2550`, `:2310`, `:2736`, `:2079`, `:2702`, `:2581`, `:2200`; the alarm window is a separate window) | no | YES (their heads) | none | masked ✓ (not fielded — completeness) |
| Dropdown flyouts, switcher flyout, quick lists, row menu, board-bar segments | `:2765` and the flyout family | no (rows/segments) | ladder arms + declines; n/a | none | outside the type (no fields) |
| Title / description editors, planner placement form, settings form, capture-hint | inline in their views (not popovers) | yes | view contexts / `EditorNormal` / `ViInsert`-masking per their docs | outside the type (views/inline editors, not popovers) | out of §16's universe |

Verdict: exactly THREE unmasked fielded popovers existed on the base
tree — the series pause (chunk 3), the capture dialog (`#2157`) and
the due/scheduled pair (`#2158`). Every other fielded popover already
masks. `#2157`/`#2158` carry the complete label set (`backlog`,
`bug`, `ui`, `p2`, `effort:medium`, `scope:existing`) and NO
`needs-design` — the posture is ruled; only the work is unscheduled.

### 16.2 The mechanical guard: `fielded_popover_mask_census` (a census row, NOT a new harness capability)

The house already owns the source-scan census style —
`seam_inventory.rs`'s "structural manifest assertion over sources"
(two-sided: totality + no-unlisted, `include_str!` over the sources).
The census is a new inventory test in that exact style — no new
harness capability:

- **Side A — the arming flags.** `include_str!("../src/shell.rs")`,
  scan the `pub <name>: bool` fields; assert the found set EQUALS the
  census's classification table (each row: flag → surface →
  `MaskedPopover(ContextId)` / `MaskedModal(ContextId)` /
  `NotAPopover`). Every `MaskedPopover`/`MaskedModal` row asserts its
  context is in `masks()` AND that `scope_stack` with the flag set
  heads the chain with it (the compiled-truth half). An ADDED flag
  → unclassified → RED → the author classifies it; a fielded
  popover classified anything but `MaskedPopover` → RED.
- **Side B — the overlay-host mounts.** `include_str!` over
  `app-window.slint` (and the view/composition sources that mount
  hosts), scan the `:= AnchoredOverlayHost` / `ModalDialogHost` /
  `ChildOverlayPanel` mount names; assert the found set EQUALS the
  classification table (host → fielded? → its arming fact). A fielded
  host whose arming fact is not a Side-A `MaskedPopover`/`MaskedModal`
  flag or a declared flow head → RED (the leak net — this is the row
  that would have caught `#2157`/`#2158`).
- **Bites** (the §4 throwaway protocol): (1) append
  `pub fake_popover: bool` to `KeymapShell` → Side A REDs
  (unclassified flag); (2) reclassify the setter's row
  `MaskedPopover` → `NotAPopover` → Side A's mask assertion REDs;
  (3) delete the capture-host row from Side B's table → Side B REDs
  (unclassified mount). All three reddens go into the commit body.
- The census lands IN chunk 3's commit (it classifies chunk 3's own
  `series_pause` flag; it cannot precede it).

### 16.3 The docs law row

`docs/widget_interactions.org`, the key-scope containment law section
(§870), gains one law paragraph beside the capture-law yield
exception, in that section's voice and Decision numbering:

> *The fielded-popover takeover (Decision <next>, operator ruling
> 2026-12-21, #2154):* every fielded popover — a popover hosting an
> input field — takes the keyboard over while it is open: no key
> reaches the surface underneath; only the popover's own keys work
> (Escape dismissal, the panel's own walk, Return/Space on its
> focused controls, typed text). It is a type rule — a fielded
> popover found or added later inherits the posture without a new
> ruling. The guards: `fielded_popover_mask_census` (the two-sided
> source-scan census) fails on an unclassified arming flag or an
> unclassified fielded host; `presets_mask_only_the_modal_contexts`
> pins the mask list. (Stage 2 reads the section's current last
> Decision number and takes the next one — the plan does not pin a
> number that the tree may already have consumed.)

## 17. Stage prompts (paste-ready)

### 17.1 Stage 2 — implementation (all three chunks)

```text
You are the stage-2 IMPLEMENTER for #2111 + #2150 + #2154 in worktree
/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-timer-setter-keyboard-takeover-2026-12-21
(branch fix/timer-setter-keyboard-takeover-2026-12-21). Read, in order:
.artifacts/templates/stage-digests/implementer.md, the plan
.artifacts/plans/2026-12-21-timer-setter-keyboard-takeover-plan.md
(every section normative — §12 is chunk 2's addendum, §15 chunk 3's,
§16 the type rule and its census), AGENTS.md.

0. THE CWD LAW: the shell's cwd RESETS between commands. EVERY command
   starts `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-timer-setter-keyboard-takeover-2026-12-21 && …`
   — no exceptions. Read files by absolute path under the worktree.
   This chunk does NOT run scripts/worktree-doctor.sh and does NOT
   recreate the worktree (the dispatcher owns it); if the worktree is
   missing or anomalous, STOP and report.

1. SEQUENCING: stage 2 starts only after PR #2117
   (fix/ui-habit-quota-popover-walk) has landed. First
   `git fetch origin --prune`, verify origin/main contains the quota
   walk (grep popover_walks in crates/taskboard-ui-slint/src/keyscope.rs
   after checking out/rebasing), then rebase this branch onto
   fetched origin/main (the plan's §8/§12.7/§15.6). Re-verify every plan
   file:line on the rebased tree before editing — the plan's
   2117-tree numbers shift with the rebase; the SHAPES it cites do
   not.

2. DISCIPLINE (binding — docs/agent_dispatch.org §2 is the law): every
   cargo invocation routes through scripts/memory-gate.sh <command…>;
   the full suite ONLY as scripts/run-quality-gates.sh cargo nextest
   run --workspace (the argument form — never bare); never the
   coverage trio locally (CI's Code Coverage job is the oracle); never
   cargo mutants (AGENTS §10, 2026-12-16 ruling — a plan's mutation
   section is a hand-off note, never a stage-2 deliverable); never
   --no-verify; never push; never touch main; never edit
   scripts/mutation-accepted.txt; never set CARGO_TARGET_DIR by hand
   and never cargo clean (the gates export the scheme-D branch dir).
   Commands expected over ~5 minutes run backgrounded with short
   interleaved polls, and all landed work commits BEFORE any wait.
   Snapshot (save a copy of) any file before a throwaway edit and
   restore it byte-identically after.

3. CHUNK 1 — implement exactly the plan's §4 task 2, TDD: the two §5a
   journeys + the §5b unit pin FIRST, RED on the un-edited tree with
   targeted uncommitted gated runs — journeys:
   scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint
   --test journey_suites -E 'test(us4_s2_bare_return_over_the_armed_setter_never_opens_the_beneath_editor) | test(us4_s2_bare_space_over_the_armed_setter_never_logs_the_beneath_habit)'
   unit pin: scripts/memory-gate.sh cargo nextest run -p
   taskboard-ui-slint --lib -E 'test(timer_setter_arms_its_masking_scope_head)'
   — then the §3.1 arms, then GREEN, then the §5d amendments (each
   already RED on the un-edited tree), then the §5c contract
   amendments, then the bite proofs (§4's throwaway-edit protocol,
   restored byte-identical after each). ONE commit
   `fix(ui): the timer setter takes the keyboard over while it is
   open (#2111)` — the legs and the arms together; the commit body
   carries the plan §4 measurement protocol verbatim (RED lines,
   GREEN summary, bite REDs, gate summaries) and the §3.7
   supersession note.

4. CHUNK 2 — implement exactly the plan's §12, TDD, same protocol:
   the six §12.4 journeys + the two structural pins FIRST, RED on the
   un-edited tree (the pause legs use tab_to("Cancel pause") — §12.4;
   the create legs stroke bare Space/Return with NO Tab) with targeted
   gated runs, e.g.
   scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint
   --test journey_suites -E 'test(us4_s2_bare_space_over_the_armed_pause_editor_never_logs_the_beneath_habit) | test(us4_s2_bare_space_over_the_armed_create_form_never_logs_the_beneath_habit) | test(us4_s2_the_pause_walk_stays_inside_the_editor) | test(us4_s2_the_create_walk_stays_inside_the_form)'
   unit pins: scripts/memory-gate.sh cargo nextest run -p
   taskboard-ui-slint --lib -E 'test(habit_pause_arms_its_masking_scope_head) | test(habit_create_arms_its_masking_scope_head)'
   — then the §12.2 arms (variants, booleans, scope_stack arms,
   masks() entries, mirror pulls, walk arms, census membership,
   panel halves in habits.slint + the host walk-stops binding), then
   GREEN, then the §12.2.5 flip amendments (the pause chord legs,
   inventory rows, UX plan row — each already RED on the un-edited
   tree for its flipped assertions), then the §12.5 contract
   amendments, then the bite proofs. ONE commit
   `fix(ui): the pause editor and the create form take the keyboard
   over too (#2150)` — its legs, arms and panel halves together; the
   commit body carries the same measurement protocol (RED lines per
   leg, GREEN summary, bite REDs, gate summaries) and cites the
   #2150 option-1 ruling.

5. CHUNK 3 — implement exactly the plan's §15 + §16, TDD, same
   protocol: the five §15.3 journeys + the structural pin FIRST, RED
   on the un-edited tree (the setup rides the pause_span_journeys
   recur-task recipe §15.3 spells; the chord leg proves the STACKING
   face) with targeted gated runs, then the §15.2 arms (the
   SeriesPause variant/boolean/arm/masks()/mirror, the
   series_pause_dismisses arm + the disarm_series_pause funnel
   extracted from the cancel seam, the walk arm, the census
   membership, the panel half in task-view.slint), then GREEN, then
   the §15.4 contract amendments, then the §16.2 census + its three
   bite proofs, then the §16.3 docs law row. ONE commit
   `fix(ui): the series pause editor takes the keyboard over too —
   the fielded-popover rule is mechanical (#2154)`; the body ends
   `Closes #2154` and carries the measurement protocol.

6. NO keymap row anywhere in ANY chunk (§3.2/§12.2.3/§15.2.3: all
   keymap snapshots stay byte-identical — a snapshot diff is a STOP).
   NO golden bytes expected (§6/§12.6/§15.5 — a golden diff is a
   STOP). NO walk-cursor change (§3.5/§12.2.6/§15.2.6). NO
   capture-dialog or date-editor change (§16.1 — those are #2157/
   #2158's work, not this PR's). Chunk 1's production diff is exactly
   five files (§4); chunk 2's are exactly: actions.rs, shell.rs,
   keyscope.rs, keymap/presets.rs, adapter/sync.rs, adapter/mod.rs,
   ui/compositions/habits.slint, ui/app-window.slint; chunk 3's are
   exactly: actions.rs, shell.rs, keyscope.rs, keymap/presets.rs,
   adapter/sync.rs, adapter/mod.rs, adapter/seams/recur.rs,
   ui/views/task-view.slint, tests/inventory/<the census file>,
   docs/widget_interactions.org — anything else in a production diff
   is a finding against the plan.

7. If the known flake it_restore_cli::us6_s2_nondelete_target_refuses_typed
   (#1888) fails, comment on #1888 and re-run it — never change the
   test. Watch pipe exit codes (set -o pipefail); read nextest's own
   summary line.

8. No push, no PR — shipping is stage 3's last task. Backlog issues:
   open/comment on `backlog:` GitHub issues autonomously for any
   out-of-scope finding (AGENTS §7 standing authorization) — "no
   push" never means "no issues"; list the numbers in your report.

Report: the RED lines verbatim (per leg, all three chunks), the GREEN
summaries, the bite REDs, the files touched, the gate summary lines,
any deviation from the plan with its reason.
```

### 17.2 Stage 3 — review (all three chunks, one PR)

```text
You are the stage-3 REVIEWER for #2111 + #2150 + #2154 in worktree
/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-timer-setter-keyboard-takeover-2026-12-21
(branch fix/timer-setter-keyboard-takeover-2026-12-21). Read, in
order: .artifacts/templates/stage-digests/reviewer.md, the plan
.artifacts/plans/2026-12-21-timer-setter-keyboard-takeover-plan.md
(§12 is chunk 2's addendum, §15 chunk 3's, §16 the type rule and its
census), the stage-2 report.

0. THE CWD LAW: every command starts
   `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-timer-setter-keyboard-takeover-2026-12-21 && …`.
   Do NOT run scripts/worktree-doctor.sh; do not recreate the
   worktree.

1. Begin by rebasing onto main: git fetch origin --prune; rebase the
   branch onto origin/main (drop already-merged duplicates — after
   PR #2117 lands its commits are rewritten onto main and this branch
   may show phantom duplicates; resolve only real conflicts; push
   --force-with-lease ONLY at the final PR-open push, never plain
   --force). Re-verify the plan's §3/§12/§15/§16 shapes on the
   rebased tree.

2. DISCIPLINE (binding — docs/agent_dispatch.org §2 is the law): every
   cargo invocation routes through scripts/memory-gate.sh <command…>;
   the full suite ONLY as scripts/run-quality-gates.sh cargo nextest
   run --workspace (the argument form — never bare); never the
   coverage trio locally; never cargo mutants; never --no-verify;
   never edit scripts/mutation-accepted.txt; your scope ENDS at
   PR-open (the dispatcher owns the CI watch, teardown, and at-merge
   issue closures; the merge is merge-HELD for the operator's keyboard
   review — you never merge).

3. Functional focus — the invariants that could silently break:
   (a) chunk 1's production diff is EXACTLY five files (§4):
       actions.rs (variant + name), shell.rs (the boolean),
       keyscope.rs (the scope_stack arm + the unit pin),
       keymap/presets.rs (the masks() entry), adapter/sync.rs (the
       mirror pull); chunk 2's production files are EXACTLY:
       actions.rs, shell.rs, keyscope.rs, keymap/presets.rs,
       adapter/sync.rs, adapter/mod.rs (the FocusSeam variants),
       ui/compositions/habits.slint (the two panel halves),
       ui/app-window.slint (the host walk-stops binding); chunk 3's
       are EXACTLY: actions.rs, shell.rs, keyscope.rs,
       keymap/presets.rs, adapter/sync.rs, adapter/mod.rs,
       adapter/seams/recur.rs (the funnel extraction),
       ui/views/task-view.slint (the panel half),
       tests/inventory/<the census file>, docs/widget_interactions.org
       (the law row) — NO keymap row anywhere in ANY chunk (a
       MODAL_DISMISS_ROWS row is a finding), NO interpret/effects
       change, NO walk-cursor change, NO capture-dialog or
       date-editor change (#2157/#2158 are NOT this PR's);
   (b) the keymap snapshots are byte-identical across ALL commits
       (git status must show no .snap change) and the goldens are
       untouched — either is a STOP;
   (c) the §5a + §12.4 + §15.3 journeys exist with typed assertions
       only (drained lane, view identity, mount bits, focused_label,
       mask_facts — no text assertions), no sleeps, the open setups
       exactly as §5a/§12.4/§15.3 spell (the pause legs
       tab_to("Cancel pause"); the create legs need NO Tab; the
       series-pause legs ride the recur-task fixture recipe);
   (d) NO test was weakened: the §5d + §12.2.5 + §15.4 amendments
       re-pin to the ruled STRONGER outcome, each citing the
       2026-12-21 ruling it implements; us4_s5 leg 7's assertions
       are verbatim; the switcher-flyout and pointer legs are
       untouched; the create form's and series pause's own-key
       journeys (us1_s2/us1_s3, batch3a1, the pause_span and m3a
       families) are untouched;
   (e) the §5c + §12.5 + §15.4 amendments are in (masks list, chain
       oracle entries, stacking inventory rows, m3b UX plan US-4/S2 +
       AC-2) and all FIVE UX gate count lines are byte-identical to
       the plan header;
   (f) the §16.2 census exists with its classification tables and the
       three bite REDs in chunk 3's commit body; the §16.3 docs law
       row is in widget_interactions.org beside the key-scope law
       with the census named as its guard;
   (g) the commit shape: the planner's docs(plan) commit + chunk 1's
       ONE fix(ui) commit (#2111) + chunk 2's ONE fix(ui) commit
       (#2150) + chunk 3's ONE fix(ui) commit (#2154), each body
       carrying its RED/GREEN/bite evidence.

4. Re-run the gate yourself per the long-command discipline (restate
   it verbatim from §17.1 item 2): pre-commit hooks + the full suite
   from the worktree; any failure is a finding. Fix every issue
   directly on the branch (amend/reword — no duplicate-subject
   fixups).

5. Ship: push the branch
   (git push --force-with-lease origin fix/timer-setter-keyboard-takeover-2026-12-21
   — the rebase in step 1 rewrote history, so --force-with-lease is
   mandatory; never plain --force), open the PR to main with gh,
   body: the three issues, the mechanism (§3 + §12.1/§12.2 +
   §15.1/§15.2), the type rule and its enumeration (§16.1), the flip
   inventory (§3.4 + §12.2.5 + §15.2.5), the named-test tables (§5 +
   §12.4 + §15.3), the census (§16.2), the snapshot/golden account
   (§6 + §12.6 + §15.5), the merge class MERGE-HELD for the
   operator's keyboard review, ending `Closes #2111`, `Closes #2150`
   and `Closes #2154`. Then append the hold comment on the PR
   (paste-ready, modelled on PR #2117's):

   **Held for the operator's keyboard-interaction review. What to
   try** (each claim names its test):
   1. THE TIMER SETTER (ruling B): open it (click "Set a timer" or
      Tab to it and press Return) with the list cursor on a row.
      Press bare Return: NOTHING happens — the habit editor does not
      open beneath; press bare Space: NOTHING dispatches — the habit
      is not logged. (Tests:
      us4_s2_bare_return_over_the_armed_setter_never_opens_the_beneath_editor,
      us4_s2_bare_space_over_the_armed_setter_never_logs_the_beneath_habit —
      both were RED on the unfixed tree with exactly those leaks.)
   2. THE HABIT PAUSE EDITOR (ruling option 1): arm it (a row's
      Pause affordance) with the list cursor on a row. Tab off the
      date field (focus lands on the editor's buttons), then bare
      Space: the beneath habit is NOT logged — the editor's own
      cancel takes the stroke and writes nothing; bare Return: the
      beneath editor does not open. Without the Tab the strokes are
      the fields' own (typing, Return commits the pause).
      (Tests: us4_s2_bare_space_over_the_armed_pause_editor_never_logs_the_beneath_habit,
      us4_s2_bare_return_over_the_armed_pause_editor_never_opens_the_beneath_editor —
      RED on the unfixed tree with the LogHabit/view-flip leaks.)
   3. THE CREATE FORM (ruling option 1): arm it (the header +) with
      the list cursor on a row. Bare Space: the beneath habit is NOT
      logged — nothing happens at all (the form arms fieldless, so
      this leaks from the FIRST stroke without the fix); bare Return:
      the beneath editor does not open. (Tests:
      us4_s2_bare_space_over_the_armed_create_form_never_logs_the_beneath_habit,
      us4_s2_bare_return_over_the_armed_create_form_never_opens_the_beneath_editor.)
      NOTE the one visible delta to judge: the form now focuses its
      title field at open (the walk's stop 0) — the r7 create plan's
      own recorded open posture ("armed, title field focused"),
      never delivered until now.
   4. THE SERIES PAUSE EDITOR (ruling #2154): open a recurring
      task's detail, fire "Pause series" (the row affordance or
      Ctrl+Shift+y) with the keyboard live. Tab off the date field,
      then bare Space: the SUBJECT TASK is NOT completed beneath —
      nothing dispatches; bare Return: the title editor does not
      open; and NEW: bare Escape now DISMISSES the pause editor
      (cancel writes nothing) — today Escape cancels the walk
      beneath and the editor stays open. The chord face is worse
      without the fix: the menu chord STACKS the menu over the
      still-open editor (the series pause is not a settled sibling).
      (Tests:
      us4_s2_bare_space_over_the_armed_series_pause_never_completes_the_beneath_task,
      us4_s2_bare_return_over_the_armed_series_pause_never_edits_the_beneath_title,
      us4_s2_bare_escape_dismisses_the_armed_series_pause,
      us4_s2_the_menu_chord_over_the_armed_series_pause_is_inert.)
      NOTE the second visible delta to judge: Escape over the open
      series pause now dismisses it (cancel semantics) instead of
      cancelling the walk beneath.
   5. THE NEW WALKS (all three new editors): Tab/Shift+Tab walk the
      editor's own controls and stay inside — the pause editor's four
      stops (Starts, Through, commit, cancel), the create form's
      ladder (title, quota, target, create, cancel, board picker),
      the series pause's four stops (Starts, Through, commit,
      cancel). (Tests: us4_s2_the_pause_walk_stays_inside_the_editor,
      us4_s2_the_create_walk_stays_inside_the_form,
      us4_s2_the_series_pause_walk_stays_inside_the_editor.)
   6. Unmeasured keys are covered by construction: Delete, vi j/k,
      PageUp, any chord while ANY of the four popovers is open —
      all inert. (Structural pins: timer_setter_arms_its_masking_scope_head,
      habit_pause_arms_its_masking_scope_head,
      habit_create_arms_its_masking_scope_head,
      series_pause_arms_its_masking_scope_head — the scope chain is
      the zero-binding head alone; breaking one in a throwaway edit
      reddens the pins and reproduces the leaks.)
   7. THE GUARD (the type rule made mechanical): the
      fielded_popover_mask_census enumerates every arming flag and
      every overlay host and fails on an unclassified one — a future
      fielded popover cannot ship unmasked without reddening it.
      (Bites in chunk 3's commit body: the fake flag, the flipped
      classification, the deleted host row.)
   8. The panels' own keys still work — the setter (leg: the setter
      walk reaches the commit stop and Return commits; Escape
      dismisses: us4_s1_own_escape_dismissal_returns_the_keyboard),
      the pause editor (Escape cancels writing nothing:
      us4_s1_escape_cancels_pause_editor; Return in the through-field
      commits: us2_s2_pause_commit_routes_the_exact_command), the
      create form (Escape disarms discarding the draft:
      us1_s3's tail; the title Return commits:
      us1_s2_create_title_draft_echoes_and_commits_on_return), the
      series pause (the commit seam's strict parse and the cancel's
      writes-nothing tail: the pause_span journeys).
   9. THE CHANGED CONTRACT to judge: while ANY of the four popovers
      is open, the Global chords no longer resolve — Ctrl+Shift+m
      (menu), Ctrl+Shift+e (undo picker), Ctrl+Shift+i (history),
      Shift+F10 (row menu) and the vi view-flip g t are inert until
      you Escape the popover first. This is the ruled posture ("the
      popover takes the keyboard over completely, as the other
      popovers do" — the #2154 ruling makes it a general type rule
      for every fielded popover) — exactly how the habit-quota
      popover already behaves (us4_s2_the_quota_mask_blocks_the_chords).
      The re-pins:
      us4_s2_chord_takeover_closes_armed_vm_modal (setter legs from
      ruling B; pause legs from #2150),
      us4_s3_habit_history_takeover_closes_armed_popovers,
      us4_s5_row_menu_chord_takeover_closes_armed_popovers.

   Then REPORT — your scope ENDS at PR-open. Do not watch CI; never
   merge; never touch main.

6. Backlog issues: open/comment on `backlog:` GitHub issues
   autonomously for any out-of-scope finding (AGENTS §7 standing
   authorization); list the numbers in your report.

Report: verdict, findings (functional + mandate), what you fixed, the
PR URL.
```

## 18. Completion bookkeeping

- Chunk 1's fix commit closes exactly `#2111` (`Closes #2111`);
  chunk 2's closes exactly `#2150` (`Closes #2150`); chunk 3's closes
  exactly `#2154` (`Closes #2154`); the dispatcher performs the
  at-merge closures.
- **Merge class: merge-HELD** for the operator's keyboard review
  (one PR, four popovers — the setter, the habit pause editor, the
  create form, the series pause); the hold note is §17.2's step 5
  block. The dispatcher owns the CI watch and teardown; stage 3 ends
  at PR-open.
- Deliberately not dispatched here: `#2157` (the capture dialog) and
  `#2158` (the due/scheduled date editors) — the §16.1 enumeration's
  other two unmasked members; the type rule covers their posture
  (no ruling needed), their issues schedule the work.
