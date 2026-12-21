# The Habit Quota Popover's Keyboard Walk Stays Inside — Implementation Plan (#2102)

> **Stage-2 correction (2026-12-21, commit `c529daa12`):** §3.8/§4's
> mount-grab spelling (`changed height`, the labels' cure) is dead on
> THIS panel and was replaced by the plain `init` grab, same target
> (the minus stepper's `grab()`), nothing else added. Measured in the
> worktree: the `HabitQuotaEditor` root (a `VerticalLayout`) is born
> at its final height in one layout pass — no height transition ever
> fires post-mount, so neither a direct `changed height` nor the
> derived-property wrap delivers anything; the fresh instantiation's
> init grab DOES take here. The labels' wrinkle ("an init grab does
> not take") is a LabelsPanel-context record, not a slint-universal
> law. Init runs once per instantiation, so the §3.8 re-grab analysis
> is moot (no route moves focus out of the walk-contained panel). The
> bite proofs pin the replacement: dropping the init grab re-creates
> the defect's own RED (focus stays on the view switcher behind).

- **Date:** 2026-12-21
- **Branch:** `fix/ui-habit-quota-popover-walk`
- **Worktree:**
  `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-ui-habit-quota-popover-walk`
- **Issues:** `#2102` (closes it at merge). Takes exactly ONE row of
  `#2065` (the `disarm_habit_quota` disarm-reset row — necessity,
  §3.7); `#2065` keeps its other rows. Comments on `#2109` (the census
  latch's copy count does not grow — §3.4) and files the walk-idiom
  copies finding as a new `backlog:` issue (§10).
- **Verdict:** `PLANNED`. Truth (1) — a real defect — holds (§2, every
  cause measured or code-cited on THIS tree, HEAD
  `6e7e7cb757d220bad14aa14bf541277c4b4d8f22` = `origin/main` tip). No
  operator ruling is needed: the recorded laws decide the whole shape
  (§3.1), and the fix adds no user-visible verb, badge, view, or
  setting — it repairs the keyboard route of the accepted quota
  surface (US-4/S1–S2 of the habit-family UX plan).
- **UX Journey Plans (normative baselines; this chunk edits none of
  them and adds no UX surface):**
  - The quota popover's own plan:
    `.artifacts/plans/2026-11-21-habit-family-ux-plan.md` (US-4
    S1–S3, W-5; the popover is US-4/S1's `AnchoredOverlayHost` mount).
  - The overlay/keyboard law the walk legs extend:
    `.artifacts/plans/2026-12-04-m3b-overlay-stacking-contract-ux-plan.md`
    (the walk containment + keyboard-survives baselines).
  - Gate baselines on the UNCHANGED tree (run 2026-12-21, this
    worktree, HEAD `6e7e7cb757d220bad14aa14bf541277c4b4d8f22`):
    - `scripts/ux-coverage.sh .artifacts/plans/2026-11-21-habit-family-ux-plan.md --gate --root .`
      → `checks: 103, FOUND: 92, MISSING: 8, AMBIGUOUS: 0, BOUND: 3,
      INVENTORY-MISS: 0, WAIVED: 0, UNNOMINATED: 0` (`--gate` exit 1;
      the informational mode exits 0 with byte-identical counts — the
      8 MISSING rows (US-3/S1, US-3/S3, US-4/S3, the
      `habit.undo_completion` pair, the `habit.quota_edit` pair, the
      W-5 callback row) are pre-existing baseline debt this chunk does
      not touch; US-4/S1 and US-4/S2 are FOUND).
    - `scripts/ux-coverage.sh .artifacts/plans/2026-12-04-m3b-overlay-stacking-contract-ux-plan.md --gate --root .`
      → `checks: 40, FOUND: 35, MISSING: 0, AMBIGUOUS: 0, BOUND: 5,
      INVENTORY-MISS: 0, WAIVED: 0, UNNOMINATED: 0` (exit 0).
    **Stage 2 leaves every line unchanged** (no census surface change,
    no UX-plan amendment): the new legs are cited in THIS plan (§5),
    not in the UX plans; both gates' lines are recorded byte-identical
    in the stage-2 report.
- **Sequencing constraint (binding — §8):** the fix twins PR #2110's
  mechanism, which is MERGE-HELD and not on `main`. The implementation
  chunk is cut from `origin/main` ONLY AFTER #2110 has landed (the
  helpers `keyscope::mask_walk_next`, `Adapter::dispatch_mask_focus`
  and the arm pattern exist on `main` then). If #2110 has not landed
  when the implementer is dispatched, the chunk STACKS on that branch
  instead and rebases with the rebase dance after it lands. Full
  procedure: §8.

---

## 1. Scope

The habit quota popover's keyboard walk works inside the panel: the
popover opens with the keyboard ON its first stop (the minus stepper),
bare Tab/Shift+Tab steps the panel's declared order (minus → plus →
the kind phrase → Save quota) and wraps at BOTH ends inside the
popover — never leaking into the window behind — and the walked-to
`Save quota` stop commits on bare Return and bare Space through the
existing seam. Every close path (the mask head's Escape, Ctrl+g,
outside click, a sibling take-over, the commit itself) re-baselines
the activation census and hands the keyboard back. Refused commits
(the zero draft) keep the panel open (untouched). The pointer paths,
the keymap table, the pause editor and the setter (its own twin, PR
#2110) are out of scope (§10).

## 2. Verified premises — the mechanism audit

### 2.1 Why the walk leaks (every cause, `file:line` on HEAD `6e7e7cb75`)

| # | Cause | Evidence |
|---|---|---|
| 1 | The popover's host declares the DEGENERATE extent | `ui/app-window.slint:1478` — `walk-stops: 1` on the `habits-quota-open` `AnchoredOverlayHost`; the host arms `MaskWalkFacts.extent = walk-stops, cursor = 0` at init/open (`ui/widgets/anchored-overlay.slint:226-236`) |
| 2 | The masking head binds no walk stroke | `src/keymap/presets.rs:480` (`MenuDismiss` ← Escape) and `:513` (`MenuDismiss` ← Ctrl+g, the Emacs alternates) are the ONLY `ContextId::HabitQuota` rows — no `NavNextControl`/Tab row. `ContextId::HabitQuota` is a MASKING context (`presets.rs:132`), so the visible chain truncates to `[HabitQuota, ViInsert, Global]` (`src/keyscope.rs:266-274`; pinned by `keyscope.rs:1443-1458`'s `habit_quota_arms_its_masking_scope_head`) |
| 3 | Bare Tab/Shift+Tab resolve NOTHING → the native traversal | No Tab row at `HabitQuota`/`ViInsert`/`Global` (Global binds chords only, `presets.rs:550-576`); the resolver answers `Unhandled` and the doorway returns `false` (`src/adapter/sync.rs:601-611`, the Unhandled tail) → slint's native focus-next walks the WHOLE window (the view behind the popover) and only wraps back onto `Save quota` after a full cycle |
| 4 | The popover is not in the walk clamp's site table | `mask_armed`'s matches! set (`src/adapter/sync.rs:1917-1937`) has no quota arm; `FocusSeam` has no `HabitQuota` variant (`src/adapter/mod.rs:265-283`); `open_focus_site` (`sync.rs:1806-1906`) has none either. Consequence: `MaskWalkFacts.armed` is pushed from `mask_armed` every pass (`sync.rs:2139-2142`) and reads FALSE while the popover holds — even a wired consumption edge could never grab (every edge gates on `armed`) |
| 5 | The panel mounts no focus grab and no walk wiring | `HabitQuotaEditor` (`ui/compositions/habits.slint:755-805`) declares no grab, no extent push, no consumption edge, no cursor pushes; the commit button is keyboard-reachable only through the native chain (cause 3) |
| 6 | The commit's activation census — NOT NEEDED (the setter's divergence) | Bare Return/Space are unbound under the mask head (cause 2), so the resolver answers `Unhandled` → `false` → the focused `TextButton`'s own raw-key half activates (`ui/widgets/text-button.slint:171-184` — bare Return/Space, modifier-guarded, `accept`). Unlike the SETTER (whose chain keeps `Today`, where Return resolves `HabitEdit`, `presets.rs:287` — the twin needed the census yield), the quota's commit fires WITHOUT any census publish. The stepper `IconButton`s publish the widget-internal census (`ui/widgets/icon-button.slint:97-118`) but nothing defers against it here |

### 2.2 The measured facts (the throwaway probe, §11 — verbatim)

The measurement probe (a real `AppWindow` + adapter,
`fixture::journey_state()` + one daily habit quota 2, the popover
opened by the opener seam, typed focus/mask facts only) walked the
defect on the unchanged tree — its output, verbatim:

```
PROBE open: armed=false extent=1 cursor=0
PROBE focused after open: Some("Today")
PROBE tab 1: Some("Set a timer")
PROBE tab 2: Some("Add break rule")
PROBE tab 3: None
PROBE tab 4: None
PROBE tab 5: Some("Normal")
PROBE tab 6: Some("Alarm")
PROBE reached Save quota after 18 tabs
PROBE after Return: open=false drained=[UpdateHabit { habit: HabitId(..), changes: HabitChanges { .. target: Some(PerDay(NonZeroCount(2))) .. } }]
PROBE-FACTS-END open_after_return=false drained_len=1
```

Read against §2.1: `armed=false` is cause 4 (no site row — the
`mask_armed` push), `extent=1` is cause 1 (the degenerate host
declaration); the focus after the open sits on `"Today"` — the VIEW
SWITCHER segment behind the popover (cause 5, no mount grab); the
bare Tab hops roam the window BEHIND the popover (`Set a timer` is
the toolbar button, `Normal`/`Alarm` the pause-editor-ish section
chrome — every landing is outside the panel); the commit stop is
reachable only after **18 tabs** (the full window cycle, the issue's
headline); and bare Return on the natively-walked-to `Save quota`
DISPATCHES the `UpdateHabit` and closes — cause 6's proof that the
commit stroke itself needs no census yield, only reachability.

### 2.3 The stop ladder — what the popover's walk IS

The panel's four focusable stops, in declaration order (= the native
order the walk replaces):

| Stop | Control | Address (accessible label) | Notes |
|---|---|---|---|
| 0 | minus stepper `IconButton` | `One quota step fewer` | `habits.slint:768-773`; publishes the icon-button census |
| 1 | plus stepper `IconButton` | `One quota step more` | `habits.slint:781-786`; publishes the census |
| 2 | kind-phrase `TextButton` | the pushed `kind-phrase` text | `habits.slint:787-791` — `enabled: false, click-through: true`: STILL a tab stop (`text-button.slint:163`, no enabled gate on the FocusScope) and still ACCEPTS bare Return/Space without clicking (`text-button.slint:177-180`) — the walk must visit it or a pointer click on it desyncs the cursor |
| 3 | `Save quota` `TextButton` | `Save quota` | `habits.slint:798-803`, `enabled: root.valid`; commits via `committed()` |

**Declared extent: 4** (`watch-extent` on the panel, the #854 letter).
The count display `RoleText` (`habits.slint:774-780`) and the invalid
`StatusNotice` (`habits.slint:793-795`, `accessible-role: text`) are
not stops. There is no panel-scope stop: the setter's stop 0 is its
pre-existing open-grab scope, and ADDING a bare `FocusScope` to this
composition would trip the widget-policy inventory (§6) — the mount
grab lands on stop 0 (the minus stepper) instead (§3.8). Note the
disable-face: at an invalid draft `Save quota` stays focusable and
swallows the commit strokes (gate false → no click, still `accept`) —
the walk keeps it a stop in both faces, and the extent never changes.

### 2.4 The close funnels' settle gap (the second half of the defect)

- Escape/Ctrl+g route: the head rows (`presets.rs:480`, `:513`) →
  `ActionId::MenuDismiss` → `UiEffect::MenuBack` (`src/router.rs:1717`)
  → the quota arm of the dismissal ladder (`src/adapter/effects.rs:252-256`)
  → `disarm_habit_quota`.
- Outside click: the host's light-dismiss `dismissed()` →
  `habits-quota-dismissed()` (`app-window.slint:1479`) →
  `on_habits_quota_dismissed` (`src/adapter/seams/habit.rs:435-438`) →
  `disarm_habit_quota`.
- Take-over: `settle_sibling_popovers` (`sync.rs:1101-1150`) calls
  `disarm_habit_quota` and its own tail hand-back (`sync.rs:1146-1150`).
- `disarm_habit_quota` (`sync.rs:1177-1181`) drops the flag, clears the
  draft and the shell bit — and NOTHING ELSE. No
  `settle_popover_disarm_facts` (the `disarm_habit_pause` verbatim
  shape, `sync.rs:943-949`; the composite at `sync.rs:964-971`), no
  focus hand-back. A panel that closes while a census member holds
  focus (the minus/plus `IconButton`s publish,
  `icon-button.slint:97-118`) unmounts firing no loss event — the
  count sticks and defers every later bare Return/Space app-wide until
  some other surface resets the facts (the #2044/#2065 class; the
  probe measures the stick, §2.2).
- The commit close (`seams/habit.rs:391-433`) drops the flag
  (`window.set_habits_quota_open(false)`) and routes
  `HabitQuotaCommit` — no settle either (the setter's commit close
  settles since #2044, `seams/timer.rs:345-363`).

## 3. Decisions

1. **No new ruling.** The walk-containment law decides the shape
   (`docs/widget_interactions.org` §Per-type interaction contract,
   law 4): *"Focus — mounting through a host arms the walk mask
   (`MaskWalkFacts.extent = walk-stops`, cursor 0); the walk stays
   inside the dialog; on unmount the adapter restores focus to the
   opener through the existing FocusFacts seam (PR #872 machinery).
   The host has no key handlers — Escape resolves through the root
   capture + action layer."* The keyboard-first law
   (`docs/ux_planning.org` §2.7) and the #854 letter (the extent law
   lives on the panel and nowhere else) fill the rest. The fix applies
   the recorded laws to the quota popover; nothing new is invented.
   The mechanism choices below are recorded-idiom selections from PR
   #2110's landed twin, not design rulings. The fix adds no
   user-visible verb, badge, view, or setting — a containment fix
   under an existing law.
2. **The walk-from-popover route is the keyscope special-case arm,
   NOT a keymap row.** `ContextId::HabitQuota` is already the masking
   head; ADDING a Tab row there would work through the existing
   interpret tail, but it would amend the keymap registry snapshots
   and the preset tables for a one-surface need — the arm shape (the
   twin's §3.3 letter) consumes ONLY the bare Tab pair ahead of the
   resolver and keeps the keymap untouched. A `ContextId::HabitQuota`
   Tab row is REJECTED for that reason (the snapshots and
   `modal_dismiss_reachability`'s table are structural pins of the
   head's rows; §6).
3. **The mask site table row is REQUIRED, not decorative.** The walk
   only grabs when `MaskWalkFacts.armed` holds (§2.1 cause 4), and
   `armed` IS `mask_armed` (`sync.rs:2139-2142`). The chunk adds
   `FocusSeam::HabitQuota` (variant, `id()` → 19,
   `subject_affine()` → false — the habit rows are not task anchors;
   `adapter/mod.rs:265-345`), an `open_focus_site` arm reading
   `window.get_habits_quota_open()` (the setter arm's shape,
   `sync.rs:1900-1902`), and the `mask_armed` matches! row. Joining
   the census site gives the quota the standard open-record/close-restore
   machinery (`sync_focus_origin`, `sync.rs:2124-2157`) — the same
   semantics the setter lives with.
4. **The activation census is NOT ported.** The twin's census piece
   exists because the setter's view chain binds Return (`presets.rs:287`);
   the quota's mask head leaves Return/Space unbound, so the walked-to
   commit activates through the resolver's `Unhandled` tail and the
   `TextButton` raw-key half (§2.1 cause 6, probe-proven). Adding the
   composition-owned census would grow #2109's hand-replicated latch
   pattern for zero behavior. The #2109 comment (§10) records this
   bound. The plan still PINS the behavior the census would have
   pinned: the two commit legs commit on bare Return/Space from the
   walked stop.
5. **Rust sharing is by call, never by copy (the SonarCloud 3%
   new-code gate).** The quota's walk arm would otherwise be a
   verbatim 8-line copy of the setter's arm body (and the interpret
   tail's clamp a third) — over the duplication gate. The chunk:
   - GENERALIZES the twin's predicate: `timer_setter_walks` →
     `popover_walks(open, stroke)` (one body — bare Tab pair while a
     masked popover holds; the shift bit stays at the call site), with
     the doc naming both popovers; the setter's arm call site passes
     `window.get_timer_setter_open()`, the new quota arm passes
     `window.get_habits_quota_open()`.
   - EXTRACTS the clamp+push pair the interpret tail and the setter
     arm both run into `Adapter::step_mask_walk(window: &AppWindow,
     backwards: bool)` — `mask_walk_next` verdict through the one
     `dispatch_mask_focus` site; the tail, the setter arm and the
     quota arm all consume it. `keyscope::mask_walk_next` and
     `Adapter::dispatch_mask_focus` themselves are reused AS THEY ARE.
   - The settle rows call the EXISTING `settle_popover_disarm_facts`.
   Net new-code duplicated lines: zero.
6. **Slint sharing — the walk idiom's third copy, recorded not
   unified.** The panel-side pieces (the extent push, the consumption
   edge, the per-stop grab map, the per-stop cursor pushes) are the
   labels idiom's THIRD copy (labels overlay → timer setter → quota).
   - **SonarCloud does not analyze `.slint`.** `sonar-project.properties`
     sets `sonar.sources=crates` for the Rust analysis; `.slint` is not
     a scanner-recognized language suffix, the `sonar.cpd.exclusions`
     list carries no `.slint` entry, and the operational proof is that
     TWO walk-idiom copies and THREE census-latch copies already sit in
     tree with the CI SonarCloud job green — #2109 was filed as
     `dx`/`refactoring` debt by the #2090 review, not as a Sonar
     finding. The Slint copies therefore cost nothing at the gate.
   - **#2109** covers the census latch's three copies; this chunk adds
     NO census latch (§3.4) — the copy count stays at three. Commented
     (§10).
   - **#1813** (the one-ring-language pass) is permanent-focus-blue
     CHROME debt on action-menu/palette/modal panels — this chunk
     touches no chrome; no action.
   - **A shared walk-idiom component is NOT expressible in slint
     1.18** for this chunk: the consumption edge is a `changed` edge
     over a site-local property (`MaskWalkFacts.nonce` consults
     per-site `armed`/`focus-index` and grabs scope-local ids), and
     slint has no seam to host that edge in a shared component — the
     same language limit #2109 records for the census latch. Out of
     scope for THIS chunk; the finding is filed as a `backlog:` issue
     (§10), never a widening of this chunk.
7. **The settle rows (the #2065 `disarm_habit_quota` row, by
   necessity).** After the walk fix, focus can sit INSIDE the panel at
   every close (the walked stops, the pointer-clicked steppers), the
   unmount fires no loss event, and the sticky `IconButton` census
   would defer every later bare Return/Space. Exactly the setter's
   §3.6 necessity. The chunk:
   - `disarm_habit_quota` runs `self.settle_popover_disarm_facts(window)`
     as its last line (the `disarm_habit_pause` verbatim shape; NO
     `refresh_forced` — unlike the setter/pause, the quota's draft is
     adapter-side and its flag write unmounts directly; the callers'
     passes cover the push).
   - The commit close (`seams/habit.rs`, after
     `a.route(&window, ActionId::HabitQuotaCommit);`) runs the settle
     as its last line — the route's own pass performs the funnel's
     close-restore (`sync_focus_origin`, since §3.3 joined the census),
     and the settle's hand-back half is then the re-anchor no-op the
     take-over tail already accepts (`sync.rs:1160-1166`'s recorded
     shape); the load-bearing half is `reset_editing_facts`.
8. **The mount grab is the labels' height-transition spelling, not the
   setter's nonce.** The setter's open grab rides a window-property
   nonce bumped by its open SEAM after `refresh_forced`
   (`seams/timer.rs:219-220`) — the bump-after-the-mount-pass ordering
   is what makes the `changed` edge fire on the live panel. The
   quota's open route is the interpret arm (`interpret.rs:841-885`)
   with no seam and no post-mount pass to bump in: a nonce bumped
   inside the arm lands BEFORE the panel mounts, so the fresh
   instantiation would be born already holding the bumped value and
   the `changed` edge would never fire (the recorded fresh-mount
   wrinkle, `labels-overlay.slint:138-141`). The labels' spelling is
   the recorded cure for exactly this: the panel grabs its stop-0
   control on its own post-mount `changed height` transition.
   Re-grab safety: the panel's height changes post-mount only when the
   invalid `StatusNotice` mounts — reachable ONLY through the minus
   stepper (the count reaches 0 only via `stepped(-1)`), i.e. while
   focus is already on minus — so every post-mount re-grab is a no-op
   refocus of stop 0. The grab target is the EXISTING minus
   `IconButton` (its `grab()` seam, `icon-button.slint:50-52`); NO new
   `FocusScope` (the widget-policy inventory, §6), NO new window
   property, NO new seam.
9. **Test layer (the twin's §3.8 letter).** The journey harness is the
   lowest layer that can observe the defect (a key-path + Slint-focus
   phenomenon). The legs live in the quota's own family
   (`tests/journeys/habit_family_journeys.rs`), reusing
   `fixture::journey_state()`, the file-local `state_habit`,
   `click_field_centre`, and journeys_support's `tab_to` — and by CALL
   the twin's harness helper `harness.activation_focus_count()` (PR
   #2110's addition to `tests/support/harness.rs`), never a copied
   loop. Typed outcomes only: focused labels (the walk's established
   address contract), `MaskWalkFacts` armed/extent/cursor reads,
   `activation_focus_count()`, window flags, the drained command
   variants — never status/error text; no sleeps; `advance_time(0)`
   ticks only.

## 4. Tasks — commits in order

1. **`docs(plan): the habit quota popover's walk stays inside (#2102)`**
   — this file, before any code.
2. **`fix(ui): the habit quota popover's keyboard walk stays inside
   (#2102)`** — ONE atomic commit (each RED leg compiles only with its
   arms; the legs and the arms land together):
   - `src/adapter/mod.rs`: `FocusSeam::HabitQuota` (variant, `id()` →
     19, `subject_affine()` stays false) — §3.3.
   - `src/adapter/sync.rs`: the `open_focus_site` quota arm (reads
     `window.get_habits_quota_open()`); the `mask_armed` matches! row;
     `disarm_habit_quota`'s settle tail — §3.3/§3.7.
   - `src/keyscope.rs`: `timer_setter_walks` → `popover_walks` (the
     generalization, doc names both popovers) — §3.5.
   - `src/adapter/interpret.rs`: `step_mask_walk` extraction consumed
     by the interpret walk tail; the quota walk arm's body rides it —
     §3.5.
   - `src/adapter/sync.rs` (`special_scope_arms`): the quota walk arm
     — immediately after the pause editor's dismissal arm (the quota
     family's dismissal neighbour), before the due editor's Down arm;
     the body is the setter arm's shape calling `popover_walks(window.get_habits_quota_open(),
     stroke)` and `Self::step_mask_walk(window, stroke.shift)` — §3.5.
   - `src/adapter/seams/habit.rs`: the commit close's settle tail —
     §3.7.
   - `ui/compositions/habits.slint`: `HabitQuotaEditor` gains the
     labels idiom verbatim — the ids on the four stops (`step-fewer`,
     `step-more`, `kind-phrase`, `save-quota`), the extent push
     (`out property <int> watch-extent: 4;` with the stop-ladder
     comment naming the four, init seeds
     `MaskWalkFacts.extent/cursor`, `changed watch-extent`
     re-pushes), the consumption edge (`changed watch-mask-nonce` →
     `grab-mask-control(MaskWalkFacts.focus-index)` when armed), the
     four-index grab map (0 → `step-fewer.grab()`, 1 →
     `step-more.grab()`, 2 → `kind-phrase.request-focus()`, 3 →
     `save-quota.request-focus()`), the four cursor pushes (each
     stop's `changed focused` writes its index), and the mount grab
     (`changed height =>` on the panel root →
     `step-fewer.grab()`, the labels' spelling with the §3.8
     re-grab-safety comment) — §3.8.
   - `ui/app-window.slint:1478`: `walk-stops: quota-editor.watch-extent`
     (the #854 binding; the mount names the editor
     `quota-editor :=`).
   - Journeys (§5): the six legs into
     `tests/journeys/habit_family_journeys.rs`.
   - TDD red/green: write the legs FIRST, demonstrate them RED on the
     unchanged tree with targeted uncommitted runs through the gate —
     `scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint
     --test journey_suites <leg filter>` (the branch target dir is
     warm after stage 0's pre-warm) — then add the arms and re-run the
     same filters GREEN. The reds are demonstrated uncommitted; the
     commit carries the green final state only. Expected reds per leg:
     §5's table. If any leg is unexpectedly GREEN on the unchanged
     tree, STOP that leg — a green leg is a pin, not a red; record
     which leg and why in the commit body and the stage-2 report.
   - Long-command discipline (restated verbatim, binds all stages):
     every `cargo` invocation routes through
     `scripts/memory-gate.sh <command…>`; the full suite ONLY as
     `scripts/run-quality-gates.sh cargo nextest run --workspace`
     (the argument form — never bare); never the coverage trio
     locally (CI's Code Coverage job is the oracle); never
     `cargo mutants` in stage 2/3 (AGENTS §10, 2026-12-16 ruling);
     never `--no-verify`; never push in stage 2; never touch `main`.
     Commands expected over ~5 minutes run backgrounded with short
     interleaved polls, and all landed work commits BEFORE any wait.
3. No census edit: `docs/ux-surface-census.org` gains nothing (no
   capability row changes — the verbs and surfaces are identical; the
   fix repairs the keyboard route inside the accepted quota surface).

## 5. Named tests (exact) and the contrast sweep

### 5.1 The new legs (all in `tests/journeys/habit_family_journeys.rs`)

The walk legs' shape: a file-local one-hop helper (`step_tab` /
`step_shift_tab` — one `stroke(parse("Tab"))`/`Shift+Tab` +
`advance_time(0)`, the twin `us2_s2`'s shape, defined once) and a
per-hop EXACT landing assert (`focused_label()` + the
`MaskWalkFacts` cursor read) — never a copied loop, never an
unbounded `tab_to` (the quota ladder is short and its order is the
contract). The setup triple (`journey_state` + the file-local
`state_habit` + `invoke_habits_quota_edit_asked(0)`) is the family's
existing shape; the census legs reuse `click_field_centre` and, by
CALL, PR #2110's `harness.activation_focus_count()`.

| Leg | RED reason on the unchanged tree (measured — the verbatim REDs: §5.2) | Typed outcomes |
|---|---|---|
| `us4_s1_the_quota_walk_stays_inside_the_popover_and_wraps` | the popover mounts NO grab — after the open, focus stays on the view switcher's `Today` segment behind the popover (measured, §2.2), and `MaskWalkFacts` reads `armed=false extent=1` (the degenerate host push, no site row) | open → assert `focused_label() == "One quota step fewer"` (the mount grab) and `armed && extent == 4 && cursor == 0`; then one-hop asserts: Tab → `"One quota step more"` (cursor 1), Tab → the pushed `kind-phrase` (cursor 2), Tab → `"Save quota"` (cursor 3), Tab → wrap onto `"One quota step fewer"` (cursor 0) |
| `us4_s1_shift_tab_wraps_the_quota_walk_backwards` | the same leak backwards (the probe's Shift+Tab table) | open → mount-grab assert; Shift+Tab → wraps onto `"Save quota"` (cursor 3); Shift+Tab → the `kind-phrase` (cursor 2); Shift+Tab → `"One quota step more"` (cursor 1); Shift+Tab → `"One quota step fewer"` (cursor 0) |
| `us4_s2_the_walked_to_save_quota_commits_on_bare_return` | the walk cannot reach `Save quota` through the panel (the mount-grab assert fails first) — although the commit-by-Return route itself WORKS once the native cycle delivers focus there (probe-proven: one `UpdateHabit`, popover closed); the leg's RED is the walk, stated here so the implementer is not surprised | open → mount-grab assert → three hops (each landing asserted) → `stroke(parse("Return"))` + `advance_time(0)`: exactly one drained command, `matches!(.., StateCommand::UpdateHabit { .. })`; `get_habits_quota_open() == false` |
| `us4_s2_the_walked_to_save_quota_commits_on_bare_space` | same walk RED; the Space route is the same `Unhandled` → raw-key half (`text-button.slint:171-184` handles Return AND Space — the law treats the two identically, so the law's letter pins both) | open → mount-grab assert → three hops → `stroke(parse("Space"))`: exactly one drained `UpdateHabit`; closed |
| `us4_s1_escape_from_a_walked_stop_rebaselines_the_census` | the probe's census stick: the plus stepper holds focus (census 1), Escape closes the popover, and the count STICKS (the unmount fires no loss event; nothing resets it) | setup → open → `click_field_centre(&mut *harness, "One quota step more")` → assert `activation_focus_count() == 1` → Escape → `get_habits_quota_open() == false`; assert `activation_focus_count() == 0` and `text_focus_count() == 0` (the settle re-baselined both); the keyboard survived: `Ctrl+Shift+m` opens the menu — the inline `KeyboardState.get_menu_open()` read (the #1821 face, the m3b twin's assert) |
| `us4_s2_commit_close_rebaselines_the_census` | the same stick across the commit funnel: the commit close drops the flag with the census member focused and resets nothing | setup → open → `click_field_centre(.., "One quota step more")` → `invoke_habits_quota_committed()` → `get_habits_quota_open() == false`; assert `activation_focus_count() == 0` |

The legs use keyboard strokes for the walk (raw Tab/Shift+Tab hops,
Return/Space via `stroke`) and ONE pointer click where the census
needs a focused stepper (the established census-arm helper,
`click_field_centre`). The commit legs walk first and never
seam-invoke the commit — `invoke_habits_quota_committed` appears ONLY
in the commit-close settle leg, whose behavior under test is the
close's settle, not the commit route (already covered by
`us4_s2_quota_commit_routes_update_habit`).

### 5.2 The verbatim RED demonstration (the six legs, unchanged tree)

Demonstrated 2026-12-21 on this tree (HEAD `6e7e7cb75`), the legs
uncommitted throwaways run through the memory gate —
`Summary: 6 tests run: 0 passed, 6 failed` — each failure line
verbatim:

- `us4_s1_the_quota_walk_stays_inside_the_popover_and_wraps` —
  `assertion `left == right` failed: the mount grab / left:
  Some("Today") / right: Some("One quota step fewer")`.
- `us4_s1_shift_tab_wraps_the_quota_walk_backwards` — the same mount
  grab failure (`left: Some("Today")`).
- `us4_s2_the_walked_to_save_quota_commits_on_bare_return` — the same
  mount grab failure (`left: Some("Today")`).
- `us4_s2_the_walked_to_save_quota_commits_on_bare_space` — the same
  mount grab failure (`left: Some("Today")`).
- `us4_s1_escape_from_a_walked_stop_rebaselines_the_census` —
  `assertion `left == right` failed: the disarm settle re-baselined
  the activation count / left: 1 / right: 0` (the census STICKS at 1
  across the Escape funnel — §2.4's gap, measured).
- `us4_s2_commit_close_rebaselines_the_census` — `assertion `left ==
  right` failed: the commit close's settle re-baselined the activation
  count / left: 1 / right: 0` (the same stick across the commit
  close).

The four walk legs fail at the mount-grab assert because today the
open leaves the view switcher's `Today` segment focused (§2.2) — the
walk never starts inside the panel. The two settle legs reach their
census asserts (the pointer click arms the stepper census regardless
of the walk) and fail on the stuck count — the settle rows' own reds,
independent of the walk fix.

### 5.3 The contrast sweep — every existing test that touches the quota
popover, the `HabitQuota` head, or Tab near it, with verdicts

| Test / pin | Verdict |
|---|---|
| `habit_family_journeys.rs::us4_s1_quota_popover_mounts_from_the_row_phrase` (:400) | GREEN unchanged — asserts mount/count/valid, no focus facts; the mount grab changes focus only |
| `habit_family_journeys.rs::us4_s2_quota_commit_routes_update_habit` (:426) | GREEN — seam commit still dispatches the one `UpdateHabit` and closes; the new commit-close settle adds no command |
| `habit_family_journeys.rs::us4_s3_zero_draft_blocks_commit` (:460) | GREEN — the zero draft still refuses; the popover stays open |
| `habit_family_journeys.rs` the `HabitQuotaEdit` key route (~:498) | GREEN — the key still routes the same opener; no focus assert |
| `modal_dismiss_reachability.rs` `ModalSurface::HabitQuota` rows (:188, :213, :254, :291, :380, :1231) | GREEN — Escape/Ctrl+g still close through the head rows (untouched); `Global AppExit stays masked under HabitQuota` (:1408-1427) holds — no keymap change |
| `m3b_overlay_stacking_journeys.rs::us4_s2_the_quota_mask_blocks_the_chords` (:1313) | GREEN — chords still masked; the trailing Escape still closes (now through the settling funnel — the test asserts only the closed flag) |
| `keymap_consistency_wave1_journeys.rs:698-718` (the `HabitQuotaEdit` rebind + raw Escape) | GREEN — no keymap row added |
| `tests/inventory/snapshots/structural__keymap_snapshots__registry.snap` + `resolved_preset_keymaps.snap` | BYTE-IDENTICAL — the arm is not a keymap row; these flips would mean the implementer wrongly added a head row (a STOP) |
| PR #2110's setter legs (`focus_restore_…::us2_s2_the_setter_walk_stays_inside_the_panel`, `us2_s2_shift_tab_wraps_backwards_onto_the_commit_stop`; `m3b_…::us4_s1_escape_from_a_walked_stop_rebaselines_the_census`) | GREEN — the `popover_walks` generalization and the `step_mask_walk` extraction are behavior-preserving for the setter (its journeys are the proof); their extent-16 pins untouched |
| The toolbar activation family + the M2c `us91_s2` canary | GREEN — no census/publisher change |
| The pause journeys, #2044's `us4_s1_setter_commit_dispatch_returns_the_keyboard` | GREEN — untouched files |
| `labels_palette_journeys.rs` (the labels walk, :302's walk-stops binding) | GREEN — the labels overlay untouched |
| `focus_coverage.rs` / `focus_law_journeys.rs` | GREEN — no quota references (grepped) |
| A pin of the quota defect's own shape | **NONE EXISTS** — the sweep found no test pinning the quota's `walk-stops: 1`, the leak, or the census stick (the setter HAD one — `us2_s2_single_control_context_degenerates_to_stay` — which #2110 restated stronger; the quota has no such pin, so legs 1–2 land fresh with nothing to restate). Named here so the implementer does not go hunting |

No existing test is weakened, deleted, or re-pinned.

## 6. Structural inventories, atlas sidecars, and the pixel account

**The inventory list this chunk's shape can trip, and the spelling
that avoids each:**

| Inventory / law | Trip risk | The safe spelling (prescribed) |
|---|---|---|
| `tests/inventory/widget_policy_inventory.rs` (no hand-rolled `key-pressed` / `TouchArea {` / bare `FocusScope {` in `ui/compositions/`) | a panel-scope FocusScope stop (the setter's stop-0 shape) would trip the bare-FocusScope rule | the mount grab targets the EXISTING minus `IconButton.grab()`; the ladder has no scope stop; only `changed` observers are added |
| `tests/inventory/seam_inventory.rs` (every `window.on_` install exactly once, no unlisted installs) | a new open/dismissal seam for the grab would trip both sides | NO new seam: the mount grab is slint-side (`changed height`); the settle rides the EXISTING funnels |
| `tests/inventory/view_mount_inventory.rs` (every covered component's callbacks forwarded) | a new `HabitQuotaEditor` callback would need forwarding at the mount | NO new callback: the focus-nonce idea is dropped with the nonce (§3.8); the editor's callback set is unchanged |
| `tests/inventory/keymap_snapshots.rs` (+ its two `.snap` sidecars) | a `ContextId::HabitQuota` Tab row would flip both snapshots | the arm shape — the keymap tables untouched |
| `tests/inventory/modal_dismiss_reachability.rs` (the quota's Escape/Ctrl+g reachability rows) | binding changes would flip the matrix | untouched |
| `tests/inventory/overlay_host_stacking_inventory.rs` (SWEPT_ORDER + PAIR_TABLE) | mount re-ordering or new hosts | the quota host stays at swept position 3; no mount grammar change; the PAIR_TABLE's `ExclusiveByMask` quota rows unchanged |
| `tests/inventory/menu_key_scope_inventory.rs` | key-root containment | no mount change |
| `tests/inventory/severing_census.rs` | views/ files only | `habits.slint` is a composition — not censused |
| `tests/inventory/ui_purity_inventory.rs` | IO/async/locks in the UI crate | none added |
| The atlas element inventory (`tests/atlas/`, the `harness_selftest` pair law; named elements appear in the committed sidecars) | new named elements surfacing in a captured cell | NO quota cell exists (§6's pixel account) → zero sidecar bytes; the legs assert by accessible label (the stops stay address-anonymous; the panel's new ids are private to the composition) |

**Pixel account: expected ZERO golden bytes — proven.** No committed
golden cell mounts the quota popover:
`crates/taskboard-ui-slint/tests/goldens/manifest.toml`'s quota hits
(:303, :327, :669-670) are fixture/state PROSE ("one habit at quota" —
the row's phrase, the history overlay), never
`habits-quota-open = true`; the held PR #2103's new cells are
`habit-edit-1.0-1000`, `habit-edit-readonly-1.0-1000`,
`labels-form-open-light-1.0-1000` (checked via `gh pr diff 2103`) —
not the quota popover. The fix is keyboard routing, focus grabs, mask
facts and an adapter arm — nothing renders differently. **Baseline
recorded:** `scripts/memory-gate.sh cargo nextest run -p
taskboard-ui-slint --test journey_suites --test atlas_suites` on the
RESTORED tree (the probe deleted, `git status` plan-only), 2026-12-21:
`Summary [ 58.8s] 1263 tests run: 1263 passed, 8 skipped`
(pipe exit 0) — including `golden_visuals::
the_committed_corpus_reencodes_byte_identical` PASS, the empty-ledger
proof (the committed corpus re-encodes byte-identical: zero golden
diffs). A golden diff is a STOP (report it, do not re-baseline).

## 7. Gates

Every cargo invocation through `scripts/memory-gate.sh`; the FULL
suite only as `scripts/run-quality-gates.sh cargo nextest run
--workspace` (background + short polls). Before the commit the hooks
run automatically (fmt + clippy + slint lint; never `--no-verify`).
Handoff block: `cargo fmt --all -- --check`, `cargo clippy --workspace
--all-targets -- -D warnings`, `scripts/run-quality-gates.sh cargo
nextest run --workspace`, `cargo test --doc --workspace`, `cargo deny
check`, and the two UX gates of the header (the m3b gate runs `--gate`
and exits 0 with MISSING exactly 0; the habit-family baseline is the
informational mode's line — under `--gate` it exits 1 on any tree, its
8 pre-existing MISSING rows being baseline debt this chunk does not
touch; stage 2 records both lines byte-identical). No coverage trio
locally; no `cargo mutants`; the known flake
`it_restore_cli::us6_s2_nondelete_target_refuses_typed` (#1888) is
commented on #1888 and re-run, never changed.

## 8. Sequencing, sibling overlap, and the cut order

**The binding constraint (the dispatcher's):** the mechanism twins PR
#2110 (`fix/ui-timer-setter-commit-walk`, head `0476553bc`,
MERGE-HELD). Its `keyscope::mask_walk_next`, `Adapter::dispatch_mask_focus`,
`timer_setter_walks` (→ `popover_walks` here), the arm pattern in
`special_scope_arms`, and the harness `activation_focus_count()` are
prerequisites.

- **If #2110 has LANDED when the implementer is dispatched:** work
  from the fetched `origin/main` — fetch, rebase this branch onto
  `origin/main` (it carries only the plan commit), and implement. (If
  the worktree is missing, recreate it explicitly:
  `git worktree add -b fix/ui-habit-quota-popover-walk
  ../taskboard-WT-fix-ui-habit-quota-popover-walk origin/main` —
  explicit fetched start point, AGENTS §8 #1185; never
  `git worktree add <path> main`.)
- **If #2110 has NOT landed (the expected case — it is MERGE-HELD):**
  this branch was cut at `origin/main` = `6e7e7cb75`, which PREDATES
  the twin, so the twin's helpers do not exist on the base. STACK the
  chunk: rebase this branch onto the twin's branch first —
  ```sh
  git fetch origin fix/ui-timer-setter-commit-walk
  git rebase origin/fix/ui-timer-setter-commit-walk
  # (recreates the branch on the twin's tip; the plan commit replays clean)
  ```
  implement on that base, and after #2110 lands, run the rebase dance,
  dropping the twin's now-duplicate commits:
  ```sh
  git fetch origin --prune
  git rebase --onto origin/main <2110's old tip> fix/ui-habit-quota-popover-walk
  # resolve nothing unless real conflicts appear; then:
  git push --force-with-lease origin fix/ui-habit-quota-popover-walk
  ```
  (`--force-with-lease` is mandatory; AGENTS §8. The dance replays
  BOTH the plan commit and the fix commit onto `main`.)
- The shared-file overlap is exactly: `src/keyscope.rs` (the predicate
  generalization), `src/adapter/sync.rs` (the arm placement after the
  twin's setter arm + the disarm settle), `src/adapter/interpret.rs`
  (the `step_mask_walk` extraction of the twin's tail),
  `tests/support/harness.rs` (the census getter — reuse, do not
  re-add). `git` appends cleanly at worst; the rebase dance is
  expected.
- Disjoint files (no ordering constraint): `habits.slint`,
  `app-window.slint` (quota host only), `seams/habit.rs`,
  `habit_family_journeys.rs`, `adapter/mod.rs`.
- **#2065 (open):** this chunk resolves exactly its
  `disarm_habit_quota` row (§3.7, necessity) and leaves every other
  row (the recur pause accept, `disarm_habit_create`, the pass-side
  absorbs). Commented on #2065.
- **PR #2103 (held):** adds habit-edit/labels goldens — no cell, no
  file overlap with this chunk's diff (the goldens are untouched
  here). No ordering constraint.

## 9. Mutation hand-off note

`scripts/mutation-accepted.txt` carries NO pin under any file this
plan touches (verified by grep 2026-12-21: the ONLY quota hit is
`crates/taskboard-ui-slint/src/presentation.rs:9190`
`habit_quota_error_hint` — a phrase function this chunk does not
touch; zero hits for `habits.slint`, `keyscope.rs`,
`adapter/sync.rs`/`interpret.rs`/`mod.rs`, `seams/habit.rs`,
`app-window.slint`, `habit_family_journeys.rs`, `harness.rs`).
Nobody edits the file in a chunk; the dispatcher carries nothing; a
future mutation chunk owes this diff no accept-list work. Mutations
stay out of stages 2/3 regardless (AGENTS §10).

## 10. Explicit non-goals and filed findings

- NOT this chunk: the pause editor's walk (its host keeps
  `walk-stops: 1` at `app-window.slint:1466`; its ladder is
  field-native and its commit is the THROUGH field's `accepted` —
  no reported defect); the quick-list flyouts' ladders (their
  declared contracts keep the rows non-tab-reached); the pointer
  paths; the keymap table (no new row — the arm is the recorded
  special-case shape); the kiosk surface (the quota affordance
  renders disabled there, R-3 — the opener effect is structurally
  inert, `interpret.rs:840`).
- NOT changed here: the commit seam's shape; the commit's refusal
  semantics (US-4/AC-3); the masked head's Escape/Ctrl+g rows; the
  other two popovers (the setter is #2110's; the pause has no
  reported walk defect).
- **Filed/commented during planning (standing authorization):**
  - #2109 — COMMENT: this chunk's quota fix adds NO census latch
    (the mask head's unbound Return/Space letter makes the yield
    machinery unnecessary, §3.4) — the hand-replicated latch stays at
    three copies; the walk-idiom copies are a DIFFERENT pattern, filed
    separately below.
  - NEW `backlog:` issue — the panel-owned walk idiom (extent push +
    consumption edge + per-stop grab map + cursor pushes) is a
    hand-replicated Slint pattern landing its THIRD copy with this
    chunk (labels overlay → timer setter → quota); not
    SonarCloud-visible (`.slint` is unanalyzed, §3.6) and not
    expressible as a shared component on slint 1.18 (the `changed`
    edge over site-local properties + scope-local grab ids — the
    #2109 language limit); a future pass could shrink the cost the
    #2109 way (a documented pattern note in
    `docs/coding_guidelines.org` + a shared probe/oracle so a fourth
    copy cannot drift the consumption-edge semantics).

## 11. Premise-check probe disclosure

The §2.2 facts and the §5.2 reds were measured by a throwaway journey
file in this worktree (`tests/journeys/probe_2102_quota_walk.rs` + one
`#[path]` mod line in `tests/journey_suites.rs`), run through the
memory gate against this tree, and DELETED before this plan's commit —
the branch holds this plan only (`git status` clean; no stash). The
verbatim lines are transcribed in §2.2 and §5.2.

## 12. Stage prompts (paste-ready)

### 12.0 The shared preamble (restated at the top of both prompts,
binding every stage)

**Long-command discipline (binding, from
`.artifacts/templates/dispatch-plan.md` §1 + `docs/agent_dispatch.org`
§2):** every `cargo` invocation routes through
`scripts/memory-gate.sh <command…>` (absolute path from any cwd);
the full suite ONLY as `scripts/run-quality-gates.sh cargo nextest
run --workspace` (the argument form — never bare, #2086); never the
coverage trio locally (CI's Code Coverage job is the oracle); never
`cargo mutants` (AGENTS §10, 2026-12-16 ruling — mutations only in
dedicated mutation work); never `--no-verify`; never a golden regen
(`TASKBOARD_REGEN_GOLDENS=1` writes files); commands expected over
~5 minutes run backgrounded with short interleaved polls and all
landed work commits BEFORE any wait; flock deferral (#879): when the
gate lock is contended and no other useful work remains, commit all
landed work, report "gate deferred: lock held by <holder>", and end
the stage. Out-of-scope findings become `backlog:` GitHub issues the
moment they are discovered (AGENTS §7 standing authorization — "no
push" governs git refs only, never issues). Watch pipe exit codes
(`set -o pipefail`; read nextest's own summary line). The known flake
`it_restore_cli::us6_s2_nondelete_target_refuses_typed` (#1888) is
commented on #1888 and re-run, never changed.

### 12.1 Stage 2 — implementation

You are the stage-2 IMPLEMENTER for #2102 in worktree
`/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-ui-habit-quota-popover-walk`
(branch `fix/ui-habit-quota-popover-walk`). Read, in order:
`.artifacts/templates/stage-digests/implementer.md`, the plan
`.artifacts/plans/2026-12-21-habit-quota-popover-walk-plan.md` (every
section normative), `AGENTS.md`. The plan's §12.0 preamble binds you.

0. **Sequencing (the plan's §8, binding):** verify PR #2110's state
   first (`gh pr view 2110 --json state,mergeCommit`). If MERGED,
   rebase this branch onto the fetched `origin/main` per §8. If still
   OPEN (held), rebase this branch onto
   `origin/fix/ui-timer-setter-commit-walk` per §8 (the base predates
   the twin — the helpers do not exist yet) and expect the rebase
   dance at stage 3. The shared files and the exact overlap are listed
   in §8.

Work the plan's §4 task 2 exactly: the six §5.1 legs FIRST, RED on the
unchanged tree with targeted uncommitted runs through the gate (the
per-leg filters are the leg names — the plan's §5.2 reds are the
expected shape), then the arms of §3.3–§3.8, then GREEN. The §5.2 reds
are measured fact, not expectation — if a leg is green on the
unchanged tree, STOP that leg and record why. The structural
inventories of §6 are hard constraints: no bare `FocusScope` in the
composition, no new seam, no new callback, no keymap row (the
snapshot flips are a STOP). The contrast sweep of §5.3 must stay
green verbatim; no existing test is weakened. ONE commit `fix(ui):
the habit quota popover's keyboard walk stays inside (#2102)` — the
legs and the arms together; never `--no-verify` (the pre-commit
clippy runs cold through the gate — minutes, expected). Then
`scripts/run-quality-gates.sh cargo nextest run --workspace`
(background + short polls; commit first) and record the two UX gate
lines of the header byte-identical. Do not edit
`scripts/mutation-accepted.txt`. Do not weaken any test in §5.3.
Report: the RED lines verbatim, the GREEN summary, the files touched,
any deviation from the plan with its reason.

### 12.2 Stage 3 — review

You are the stage-3 REVIEWER for #2102 in worktree
`/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-ui-habit-quota-popover-walk`
(branch `fix/ui-habit-quota-popover-walk`). Read, in order:
`.artifacts/templates/stage-digests/reviewer.md`, the plan
`.artifacts/plans/2026-12-21-habit-quota-popover-walk-plan.md`, the
stage-2 report. The plan's §12.0 preamble binds you; your scope ENDS
at PR-open (the dispatcher owns the CI watch, teardown, and at-merge
issue closures); never push in stage 3 except the single PR-open push
of the chunk's branch; sequencing (§8): if PR #2110 has LANDED, run
the rebase dance FIRST (`git fetch origin --prune; git rebase --onto
origin/main <2110's old tip> fix/ui-habit-quota-popover-walk`;
`--force-with-lease` for the later push) — if it is STILL HELD, keep
the stack and say so in the PR body ("based on #2110").

Begin by rebasing onto `main` (per §8/AGENTS §8 — drop the twin's
already-merged duplicate commits; resolve only real conflicts), then
review the entire branch diff versus the post-rebase base. Functional
focus — this chunk's specific traps, named from the plan's facts:
(a) the diff matches §3/§4 EXACTLY — the four-stop extent (never a
scope stop), the `FocusSeam::HabitQuota` triple (variant + site arm +
`mask_armed` row), the arm AFTER the pause dismissal arm, the
`popover_walks` generalization (NOT a sibling copy — the SonarCloud
3% new-code gate), the `step_mask_walk` extraction (the interpret
tail, the setter arm and the quota arm all consume it),
`disarm_habit_quota`'s settle tail, the commit close's settle tail;
(b) NO keymap row (the keymap snapshots are byte-identical or it is a
STOP), no new seam, no new callback, no bare `FocusScope` in the
composition (the §6 inventory table); (c) the six §5 legs exist with
typed assertions only, each RED reason honest, and no §5.3 test was
weakened or re-pinned; (d) the goldens are untouched (§6 — a golden
diff is a STOP); (e) the two UX gate lines are byte-identical to the
header baselines; (f) the commit shape is one `fix(ui)` commit on the
plan commit, rebase-clean.

**Merge class (binding):** a keyboard-interaction PR → HELD for the
operator's review — open the PR but do not ask for merge; the PR body
MUST carry the stop ladder (§2.3's table: stop, control, address,
per-stop key semantics — Tab/Shift+Tab walk, Return/Space commit at
the walked-to Save quota, the kind phrase's swallow semantics) and
each claim backed by a named test from §5, and ends
`Closes #2102`.

Then run the §7 handoff block, push the branch, open the PR with
`gh`, and report. Do not watch CI.
