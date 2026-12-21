# Plan — The Timer Setter Takes the Keyboard Over While It Is Open (#2111)

- **Date:** 2026-12-21
- **Branch:** `fix/timer-setter-keyboard-takeover-2026-12-21`
- **Worktree:**
  `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-timer-setter-keyboard-takeover-2026-12-21`
- **Issue:** `#2111` (closes it at merge). Operator ruling 2026-12-21,
  option **B** — "no key reaches the list underneath while the timer
  popover is open. The popover takes the keyboard over completely, as
  the other popovers do; this also covers the keys that were not
  measured yet." Filed this chunk: `#2150` (the pause-editor /
  create-form siblings of the same class, `needs-design`).
- **Verdict:** `PLANNED`. The ruling decides the whole shape; the fix
  adds no user-visible verb, badge, view, or setting — it repairs the
  keyboard scope of the accepted timer surface to the ruled posture.
- **Merge class: keyboard-interaction PR → merge-HELD for the
  operator's keyboard review.** Stage 3's prompt carries the
  paste-ready "what to try" list; every claim names its test.
- **UX Journey Plans (governing baselines; this chunk amends ONE row of
  one of them):**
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
- **Worktree HEAD at planning:** `9fd15b466` = `origin/main` tip
  (verified 2026-12-21: `git rev-list --count 9fd15b466..origin/main`
  = 0).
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
ruled consequence of B. No pointer path changes. The pause editor and
the create form keep today's posture (filed as `#2150`, out of scope).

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
     UNCHANGED (the pause editor arms no mask).
   - `us4_s3_habit_history_takeover_closes_armed_popovers`
     (*2117-tree* `:1577`): the SETTER leg (Ctrl+Shift+i
     `:1584-1609`) — same re-pin. The PAUSE leg (`:1611-1644`)
     UNCHANGED.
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
     "refusal" mechanism comment gets a one-line touch). Legs 3/5/6
     (pause editor, switcher flyout, pointer) UNCHANGED.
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
     pause rows (`:625-648+`) unchanged.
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
   - Long-command discipline: restated verbatim in §12's prompts and
     binding on stage 2 and stage 3.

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
`cargo deny check`, and the two UX gate lines of the header
(byte-identical counts; the timers-alarms gate exits 1 under
`--gate` on any tree — its informational-mode line is the baseline).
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

- NOT this chunk: the habit pause editor and the habit create form
  (the same beneath-popover class once their walks leave the
  autofocus field) — **filed as `#2150`** (`backlog`, `bug`, `ui`,
  `p3`, `effort:low`, `scope:existing`, `needs-design`) with this
  plan cited; they need their own one-line ruling before the idiom
  is copied.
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

**No.** The scope question is DECIDED (operator ruling 2026-12-21,
option B, quoted at the header). The one follow-on a reader might
raise — "a Global chord that today works while the setter is open
(the menu, undo-picker, history, row-menu, view-flip chords) stops
working under B" — is not a second decision: the ruling's own text
("takes the keyboard over completely, as the other popovers do")
answers it, the quota already behaves exactly that way
(`us4_s2_the_quota_mask_blocks_the_chords` pins it), and the
dispatcher's brief directs "match them, not exceed them". The flips
are enumerated with their re-pins in §3.4/§5d and surface again in
the merge-hold note for the operator's keyboard review.

## 12. Stage prompts (paste-ready)

### 12.1 Stage 2 — implementation

```text
You are the stage-2 IMPLEMENTER for #2111 in worktree
/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-timer-setter-keyboard-takeover-2026-12-21
(branch fix/timer-setter-keyboard-takeover-2026-12-21). Read, in order:
.artifacts/templates/stage-digests/implementer.md, the plan
.artifacts/plans/2026-12-21-timer-setter-keyboard-takeover-plan.md
(every section normative), AGENTS.md.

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
   fetched origin/main (the plan's §8). Re-verify every plan file:line
   on the rebased tree before editing — the plan's 2117-tree numbers
   shift with the rebase; the SHAPES it cites do not.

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

3. Implement exactly the plan's §4 task 2, TDD: the two §5a journeys
   + the §5b unit pin FIRST, RED on the un-edited tree with targeted
   uncommitted gated runs — journeys:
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

4. NO keymap row anywhere (§3.2/§6: both keymap snapshots stay
   byte-identical — a snapshot diff is a STOP). NO golden bytes
   expected (§6 — a golden diff is a STOP). NO walk-cursor change
   (§3.5). NO pause-editor/create-form change (§10, #2150). The
   production diff is exactly five files (§4); anything else in the
   production diff is a finding against the plan.

5. If the known flake it_restore_cli::us6_s2_nondelete_target_refuses_typed
   (#1888) fails, comment on #1888 and re-run it — never change the
   test. Watch pipe exit codes (set -o pipefail); read nextest's own
   summary line.

6. No push, no PR — shipping is stage 3's last task. Backlog issues:
   open/comment on `backlog:` GitHub issues autonomously for any
   out-of-scope finding (AGENTS §7 standing authorization) — "no
   push" never means "no issues"; list the numbers in your report.

Report: the RED lines verbatim (per leg), the GREEN summary, the bite
REDs, the files touched, the gate summary lines, any deviation from
the plan with its reason.
```

### 12.2 Stage 3 — review

```text
You are the stage-3 REVIEWER for #2111 in worktree
/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-timer-setter-keyboard-takeover-2026-12-21
(branch fix/timer-setter-keyboard-takeover-2026-12-21). Read, in
order: .artifacts/templates/stage-digests/reviewer.md, the plan
.artifacts/plans/2026-12-21-timer-setter-keyboard-takeover-plan.md,
the stage-2 report.

0. THE CWD LAW: every command starts
   `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-timer-setter-keyboard-takeover-2026-12-21 && …`.
   Do NOT run scripts/worktree-doctor.sh; do not recreate the
   worktree.

1. Begin by rebasing onto main: git fetch origin --prune; rebase the
   branch onto origin/main (drop already-merged duplicates — after
   PR #2117 lands its commits are rewritten onto main and this branch
   may show phantom duplicates; resolve only real conflicts; push
   --force-with-lease ONLY at the final PR-open push, never plain
   --force). Re-verify the plan's §3 shapes on the rebased tree.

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
   (a) the production diff is EXACTLY five files (§4): actions.rs
       (variant + name), shell.rs (the boolean), keyscope.rs (the
       scope_stack arm + the unit pin), keymap/presets.rs (the
       masks() entry), adapter/sync.rs (the mirror pull) — NO keymap
       row anywhere (a MODAL_DISMISS_ROWS row is a finding), NO
       .slint change, NO interpret/effects change, NO walk-cursor
       change;
   (b) the keymap snapshots are byte-identical (git status must show
       no .snap change) and the goldens are untouched — either is a
       STOP;
   (c) the two §5a journeys exist with typed assertions only
       (drained lane, view identity, mount bit, preset_index — no
       text assertions), no sleeps, keyboard-open setup exactly as
       §5a spells;
   (d) NO test was weakened: the §5d amendments re-pin to the ruled
       STRONGER outcome, each citing the 2026-12-21 #2111 option-B
       ruling; us4_s5 leg 7's assertions are verbatim; the pause
       legs and every unchanged journey are untouched;
   (e) the §5c amendments are in (masks list, chain oracle entry,
       stacking inventory rows, m3b UX plan US-4/S2 row) and both UX
       gate count lines are byte-identical to the plan header;
   (f) the commit shape: the planner's docs(plan) commit + ONE
       fix(ui) commit whose body carries the RED/GREEN/bite evidence.

4. Re-run the gate yourself per the long-command discipline (restate
   it verbatim from §12.1 item 2): pre-commit hooks + the full suite
   from the worktree; any failure is a finding. Fix every issue
   directly on the branch (amend/reword — no duplicate-subject
   fixups).

5. Ship: push the branch
   (git push --force-with-lease origin fix/timer-setter-keyboard-takeover-2026-12-21
   — the rebase in step 1 rewrote history, so --force-with-lease is
   mandatory; never plain --force), open the PR to main with gh,
   body: the issue, the mechanism (§3), the flip inventory (§3.4),
   the named-test table for every key claim (§5), the
   snapshot/golden account (§6), the merge class MERGE-HELD for the
   operator's keyboard review, ending `Closes #2111`. Then append the
   hold comment on the PR (paste-ready, modelled on PR #2117's):

   **Held for the operator's keyboard-interaction review. What to
   try** (each claim names its test):
   1. Open the timer setter (click "Set a timer" or Tab to it and
      press Return) with the list cursor on a row. Press bare Return:
      NOTHING happens — the habit editor does not open beneath; press
      bare Space: NOTHING dispatches — the habit is not logged.
      (Tests: us4_s2_bare_return_over_the_armed_setter_never_opens_the_beneath_editor,
      us4_s2_bare_space_over_the_armed_setter_never_logs_the_beneath_habit —
      both were RED on the unfixed tree with exactly those leaks.)
   2. Unmeasured keys are covered by construction: Delete, vi j/k,
      PageUp, any chord while the setter is open — all inert.
      (Structural pin: timer_setter_arms_its_masking_scope_head —
      the scope chain is [TimerSetter] alone; breaking it in a
      throwaway edit reddens the pins and reproduces the leaks.)
   3. The panel's own keys still work: Tab walks the ladder to the
      commit stop and Return commits
      (the_setter_walk_reaches_the_commit_stop_and_return_commits);
      Return picks a preset segment
      (the_setter_presets_pick_on_bare_return_from_the_walk); Escape
      dismisses and the keyboard returns
      (us4_s1_own_escape_dismissal_returns_the_keyboard); typing the
      label works
      (the_setter_composes_the_custom_row_grammar).
   4. THE CHANGED CONTRACT to judge: while the setter is open, the
      Global chords no longer resolve — Ctrl+Shift+m (menu),
      Ctrl+Shift+e (undo picker), Ctrl+Shift+i (history), Shift+F10
      (row menu) and the vi view-flip g t are inert until you Escape
      the setter first. This is ruling B ("the popover takes the
      keyboard over completely, as the other popovers do") — it is
      exactly how the habit-quota popover already behaves
      (us4_s2_the_quota_mask_blocks_the_chords). The re-pins:
      us4_s2_chord_takeover_closes_armed_vm_modal (setter legs),
      us4_s3_habit_history_takeover_closes_armed_popovers (setter
      leg), us4_s5_row_menu_chord_takeover_closes_armed_popovers
      (legs 1/2/4).

   Then REPORT — your scope ENDS at PR-open. Do not watch CI; never
   merge; never touch main.

6. Backlog issues: open/comment on `backlog:` GitHub issues
   autonomously for any out-of-scope finding (AGENTS §7 standing
   authorization); list the numbers in your report.

Report: verdict, findings (functional + mandate), what you fixed, the
PR URL.
```

## 13. Completion bookkeeping

- The fix commit closes exactly `#2111` (`Closes #2111`); the
  dispatcher performs the at-merge closure.
- **Merge class: merge-HELD** for the operator's keyboard review; the
  hold note is §12.2's step 5 block. The dispatcher owns the CI
  watch and teardown; stage 3 ends at PR-open.
- Deliberately not dispatched here: `#2150` (the pause-editor /
  create-form sibling masks — `needs-design`, the operator's ruling
  precedes any chunk).
