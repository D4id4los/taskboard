# Series Pause Disarm Runs the D20 Reset Seam — Implementation Plan (#1801)

- **Date:** 2026-12-20
- **Branch:** `fix/ui-recur-pause-disarm-reset-seam`
- **Worktree:**
  `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-ui-recur-pause-disarm-reset-seam`
- **Issues:** `#1801` (closes it at merge); sibling-family finding filed this
  stage as `#2065` (explicitly NOT fixed here — see §1 scope).
- **UX Journey Plans (normative, cited not edited):** this is a bug fix on
  steps three accepted plans already own; it adds NO verb, badge, view, or
  setting, so no plan gains a row and no gate number moves.
  - `.artifacts/plans/2026-12-14-time-storage-unification-ux-plan.md` — owns
    both pause editors' composition + seams (W-7, plan `:372`: "the pause
    editor composition + src/adapter seams", steps US-5/S1–S4, US-6/S1–S3)
    and is the journey home this chunk's tests land in
    (`pause_span_journeys.rs`, the file its W-7 row nominates). **Gate
    baseline on the UNCHANGED tree** (run 2026-12-20, this worktree):
    `scripts/ux-coverage.sh .artifacts/plans/2026-12-14-time-storage-unification-ux-plan.md --gate`
    → `checks: 66, FOUND: 62, MISSING: 0, AMBIGUOUS: 0, BOUND: 4,
    INVENTORY-MISS: 0, WAIVED: 0, UNNOMINATED: 0`, exit 0. Stage 3 re-runs
    it and requires the identical line.
  - `.artifacts/plans/2026-12-03-m3a-confirm-strip-and-autofocus-ux-plan.md`
    — owns the pause fields' focus posture (US-84/S2, plan `:137`: the
    `Ctrl+Shift+y` series-pause leg with the count as oracle) — the posture
    this fix restores at the disarm. Gate baseline (unchanged tree,
    2026-12-20): `checks: 60, FOUND: 59, MISSING: 0, AMBIGUOUS: 0, BOUND: 1,
    INVENTORY-MISS: 0, WAIVED: 0, UNNOMINATED: 0`, exit 0.
  - `.artifacts/plans/2026-11-03-habit-ux-trio-plan.md` — owns the habit
    pause editor's own mount/cancel journeys (`us2_s1` lives in
    `habit_family_journeys.rs` under its US-2/S1 (W-3, AC-1)); it predates
    the gate-shaped template (the gate reports `PARSE-ERROR: missing
    anchored sections` on it — not a gated plan, cited as journey home
    only).
- **Origin:** issue `#1801` (M3a origin: the `us84_s2` diagnostic recorded
  at the cancel leg,
  `.artifacts/plans/2026-12-03-m3a-confirm-strip-and-autofocus-ux-plan.md`
  US-84).
- **Worktree HEAD at planning:** `f7eaecce5` = `origin/main` tip (branch
  created off it; every `file:line` below was opened and read on this HEAD).
- **Verdict:** `PLANNED` — the D20 law decides the fix shape (§2). The
  issue's two candidate spellings are both rejected as written; the shape
  the house law prescribes is their composite minus candidate (a)'s
  contract breach.

---

## 1. Scope

Exactly the issue's defect plus its habit twin (V3's verdict: the twin is
in scope — §4): the two pause-editor DISARM paths close a field-bearing
editor whose through-date field holds slint focus (the explicit opt-in,
ruling 45b: `ui/views/task-view.slint:1880-1884` and
`ui/compositions/habits.slint:450-454`, both `autofocus: true`), and the
field's unmount fires no loss event — so `EditingFacts.text-focus-count`
sticks at 1 and nothing restores the window's focus. The fix adds the D20
reset seam + the focus handback to both disarm paths. Nothing else: no
`.slint` file, no view_state contract, no accept path, no kiosk surface.

**Explicit non-goals** (so the boundary is not re-derived; `#2065` carries
the family inventory):

- The two pause ACCEPT (commit) paths
  (`seams/recur.rs:169-195`, `seams/habit.rs:211-249`) — same unmount
  shape, separate edits + tests; `#2065`.
- The habit-create / quota / timer-setter disarms and the pass-side
  subject-death absorbs (`refresh.rs:715-718`, `:764-773`) — `#2065`.
- The `pending_flow_ended` funnel itself — untouched (§2, decision 1).
- The M3a journey's assertions — untouched (only its stale scoping
  comment is updated, §7 task 4; no test weakened).

## 2. The fix shape — DECIDED: the reset+handback composite (`settle_popover_disarm_facts`)

One new adapter helper next to the habit disarm funnel
(`sync.rs`, inserted after `disarm_habit_pause` at `:931`):

```rust
/// The fielded popover's disarm tail (the D20 reset seam's popover
/// spelling, #1801): the editor's date field holds slint focus while
/// mounted (the explicit opt-in, ruling 45b) and its unmount fires no
/// loss event (the settle law's known shape — `settle_sibling_popovers`'s
/// tail comment), so the counts would stick and mask the view context
/// (the insert chain) while the window's focus strands (the D15
/// dead-end). The reset is the modal-takeover arms' direct call
/// (`effects.rs` OpenMenu/UndoBranchesOpen); the handback is
/// `settle_sibling_popovers`'s exact tail. Order-free against the
/// unmounting push: the count latch re-baselines on the generation
/// bump instead of paying a stale decrement (the D20 publish's latch
/// law, `ui/widgets/text-field.slint:90-109`).
pub(in crate::adapter) fn settle_popover_disarm_facts(&mut self, window: &AppWindow) {
    Self::reset_editing_facts(window);
    if !self.exit_focus_handoff(window) {
        window.invoke_refocus_view();
    }
}
```

Two call sites, in each case as the LAST statement after the existing
`refresh_forced` (the `settle_sibling_popovers` order: the disarm's
flags+push first, the handback last — `sync.rs:1069-1088`):

1. `on_task_recur_pause_cancelled` (`seams/recur.rs:196-202`) — append
   `a.settle_popover_disarm_facts(&window);` after `a.refresh_forced(&window)`
   (`:200`), with a two-line comment naming #1801 and the law.
2. `disarm_habit_pause` (`sync.rs:926-931`) — append
   `self.settle_popover_disarm_facts(window);` after `self.refresh_forced(window)`
   (`:930`). This ONE home covers all three of the habit twin's disarm
   entries: the cancel seam (`seams/habit.rs:250-253`), the bare-Escape
   funnel arm (`sync.rs:787-800`, `special_scope_arms` — "The editor's
   date field holds the keyboard's insert phase while mounted (the D20
   pull)", `:789-791`), and the takeover settle (`sync.rs:1077-1079`).

### Why the law decides this shape (the citations)

The D20 law is written at `adapter/refresh.rs:241-244`:
*"The D20 reset seams (see the flow-end call): both counts to 0 wherever
the tree changes without delivering loss events. A field that mounts
focused re-publishes on its init focus grab, so a reset never strands an
engaged field."* — it prescribes THAT a reset runs at this shape of site,
and the mechanism that makes any order safe (the generation latch,
`ui/widgets/text-field.slint:90-109`: a publisher whose next focus event
follows a reset re-baselines against the fresh counts, "never a stale
decrement into them").

Every existing reset site pairs the reset WITH the focus handback:

| Site | Reset | Handback |
|---|---|---|
| Flow end (in-batch) | `refresh.rs:219-223` | `:224-231` (`exit_focus_handoff` else `invoke_refocus_view`) |
| Flow end (deferred) | `refresh.rs:81-90` (via `pending_flow_ended`) | same block |
| View swap | `effects.rs:535-537` | `:538-555` (same pair) |
| Modal open (`OpenMenu`) | `effects.rs:123-126` | `:130` → `settle_sibling_popovers` tail `sync.rs:1086-1088` |
| Modal open (`UndoBranchesOpen`) | `effects.rs:88-95` | `:100` + `:1086-1088` |
| Palette leg | `effects.rs:557-561` | none — "the modal surface refocuses its own field (which re-publishes)" `:558-559` |

The pause disarm is exactly the shape the popover-settle law already
names: `sync.rs:1081-1085` — *"The taken-over popover's panel unmounted
with the keyboard focus inside it (the runtime fires no loss event — the
flow funnels' known shape): the focus-origin restore lands on the opener's
element, else the active view scope takes the focus back."* The handback
half is not optional: without it the window's focus item strands on the
unmounted field's position and the single key path (capture tunneling on
`key-root`, `ui/app-window.slint:754-770`, "capture tunneling only visits
the focused item's ancestors") has no focused item to tunnel through —
the D15 dead-end the funnels exist to prevent
(`ui/app-window.slint:2876-2882`: *"the active view scope takes focus
back so the keyboard never dead-ends"*).

### Why not candidate (a) — route through `pending_flow_ended`

1. **The flag's written contract excludes it.** `adapter/mod.rs:852-855`:
   *"Set when `apply_outcomes` observes a flow end while batched"* — the
   pause editors are adapter-owned popovers, NOT view_state flows
   (`open_focus_site`, `sync.rs:1732-1769`, enumerates flows only; the B3
   family comment classifies them as the "mask-less independent
   popovers", `effects.rs:96-98`). Setting the flag from a popover disarm
   asserts a flow end that never happened.
2. **It drags the flow-end funnel's extra legs along** — the
   `applying_outcomes` ordering arm (`refresh.rs:73-75`) and the
   `sync_focus_origin` leg (`:102-104`) exist so `FocusFacts` restores
   land for view_state flow ends; a popover close has no focus origin to
   restore (the editor is not a focus site, `sync.rs:1732+`), so the legs
   are dead weight at best.
3. **Stranding risk on non-seam callers.** `disarm_habit_pause` has
   callers outside seam batches (`special_scope_arms`' Escape arm,
   `sync.rs:797-799`; `settle_sibling_popovers`, `:1078`) — a flag set
   there is consumed only at some LATER unrelated `end_refresh_batch`
   (`refresh.rs:62` is its only consumer), producing a spurious late
   reset+refocus at an arbitrary future turn boundary. The direct call is
   batch-state agnostic.

### Why not candidate (b) alone — a bare `reset_editing_facts` in the seam body

It is the law's first half, correctly spelled (the modal-takeover arms'
direct call), but incomplete: it leaves the handback undone, and the
disarm is the one popover close no other machinery restores (§4: nothing
on this path runs `exit_focus_handoff`/`refocus_view` today). Candidate
(b)'s behaviour differs from candidate (a)'s exactly in the handback —
and the house law pairs the handback at every unmount site that lacks a
self-refocusing surface (the table above). The composite delivers (a)'s
user-visible behaviour without (a)'s contract breach.

### Accepted redundancy (recorded, do not "fix")

On the takeover path, `settle_sibling_popovers` → `disarm_habit_pause` →
the helper runs a second reset+handback after the modal arm's own
(`effects.rs:95`/`:126` ran reset before the settle) and before settle's
own tail (`sync.rs:1086-1088`). Idempotent: the counts are already 0, the
generation bump re-baselines any latch, `invoke_refocus_view` targets the
ever-mounted `key-root`, and it precedes the modal surface's own focus
grab. Keeping the funnel the ONE path is worth the redundant tail
(#2060's lesson: shared helpers over by-design-parallel copies — the
helper exists so the recur seam and the habit funnel stay one behaviour).

## 3. Verified premises — re-located on this worktree's HEAD (`f7eaecce5`)

| Claim | Anchor (read this session) |
|---|---|
| The recur disarm seam: flag flips + drafts cleared + `refresh_forced`, NO reset | `crates/taskboard-ui-slint/src/adapter/seams/recur.rs:196-202` (`refresh_forced` at `:200`) |
| The habit disarm funnel (all three entries) | `sync.rs:926-931` (`disarm_habit_pause`); cancel seam `seams/habit.rs:250-253`; Escape funnel `sync.rs:787-800` (`habit_pause_dismisses` gate `:797`, call `:798`); takeover settle `sync.rs:1077-1079` |
| The habit twin's field grabs focus on mount | `ui/compositions/habits.slint:450-454` (`pause-field := TippedField`, `autofocus: true`, "the single-field inline prompt's explicit opt-in (#1464, ruling 45b)") |
| The recur twin's field grabs focus on mount | `ui/views/task-view.slint:1880-1884` (same opt-in); the Cancel affordance `:1904-1908` |
| The D20 law + the full-reset spelling | `adapter/refresh.rs:241-254` (`reset_editing_facts`: all three counts + the generation bump) |
| The flow-end reset+handback pair | `refresh.rs:215-231` (in-pass), `refresh.rs:81-90` (batch-deferred via `pending_flow_ended`) |
| The view-swap pair | `effects.rs:525-556` (reset `:537`, handback `:550-555`) |
| The modal-takeover trio (the direct-call precedent) | `effects.rs:113-146` (OpenMenu, reset `:126`), `effects.rs:81-112` (UndoBranchesOpen, reset `:95`), palette leg `:557-561` |
| The popover-settle law (the handback spelling + the no-loss-event finding) | `sync.rs:1063-1089` (tail `:1081-1088`) |
| `pending_flow_ended`'s contract | `adapter/mod.rs:852-855`; sole consumer `refresh.rs:62` |
| The seam macro batches every body | `adapter/mod.rs:1102-1128` (`begin_refresh_batch` `:1122`, `end_refresh_batch` `:1125`) — so the disarm's `refresh_forced` defers and the unmount lands in the batch's single pass |
| The batch funnel skips the reset on this path | `refresh.rs:61-90` — `flow_ended = mem::take(pending_flow_ended)` `:62` is false (nothing sets it for popovers) |
| The count's publisher latch (why any order is safe) | `ui/widgets/text-field.slint:90-109` (the `counted-generation` re-baseline arm `:93-101`), init publish `:180-187` |
| The mode jam (the mask, part 1) | `sync.rs:408-427` — `text_focus > 0` forces `SetMode(Insert)` at the key doorway `:417-419`; the `KeyboardState.vi_insert` mirror `sync.rs:142` |
| The printable swallow (the mask, part 2) | `sync.rs:429-446` — the monopoly declines (`:438-446`) while the count reads > 0 |
| The key path needs a focused item (the dead-end) | `ui/app-window.slint:754-770` (capture tunneling on `key-root`, "the single key path must wrap the whole tree" `:772-774`); `refocus-view` `:2880-2882` |
| Nothing restores focus on the disarm path today | the tail funnel `sync_focus_origin` only restores recorded origins (`sync.rs:2055-2083`); the pause editors are not focus sites (`open_focus_site`, `sync.rs:1732-1769` — flows only) |
| The issue's counter-claim "unmount fires a synthetic echo" is a DIFFERENT path | `refresh.rs:571-579` (the clip-focus law's push-rebuild echo, #1419) and its absorb `seams/task.rs:49-73` — an echo window concern of flow fields, not this unmount; the settle law states this path plainly ("the runtime fires no loss event", `sync.rs:1082-1083`) |
| The journey home + the series mount recipe | `tests/journeys/pause_span_journeys.rs` — module doc `:1-18` (frozen clock discipline), `the_series_picker_routes_the_staged_start` `:602-678` (recur seed `:609-622`, detail mount `:630-639`, editor open `:641-646`), `pause_journey` habit mount `:77-96` |
| The M3a journey documents the gap and omits the count read | `tests/journeys/m3a_confirm_strip_and_autofocus_journeys.rs:481-489` ("the D20 reset seams don't run here, so the focused field's unmount leaves the count at its mount value") |
| The count oracle's house blessing | same file `:466-469` ("the P5 record: a conditional mount's focus state is not reliably label-readable, the count is the oracle") and the private helper `:540-548` |
| No existing test drives the recur cancel | `git grep task_recur_pause_cancelled -- tests/` → only the inventory list `tests/inventory/seam_inventory.rs:561` |
| Kiosk safety | the habit editor never mounts on kiosk (`refresh.rs:1195-1196`, `set_habits_pause_mountable(!self.kiosk)`); the task view never mounts on kiosk (`refresh.rs:449-451`) — the helper is unreachable there, no gate needed |
| Goldens | no `.slint` file, no model push content, and no rendered pixel changes (a global counter write + a `key-root.focus()`); **no golden changes — a golden diff is a STOP (§8)** |
| Mutation accept-list | `scripts/mutation-accepted.txt` (290 lines) has NO pin under `src/adapter/` (nearest: `presentation.rs` recur label pins `:72-73,:150`) — the new helper gets no accept-list work; mutations stay out of stage 2/3 anyway (AGENTS §10, 2026-12-16 ruling) |
| Journeys are one test target | `crates/taskboard-ui-slint/tests/journey_suites.rs` (the `tests/journeys/*` mod tree; `use crate::support` wiring, `pause_span_journeys.rs:9`) |

## 4. V3 verdict + the symptom mechanics (V4)

**V3 — the habit twin is IN SCOPE.** `on_habits_pause_cancelled`
(`seams/habit.rs:250-253`) funnels into `disarm_habit_pause`
(`sync.rs:926-931`) — flag flips + push, no reset — and the habit pause
field grabs focus on mount (`habits.slint:450-454`, `autofocus: true`).
The twin has a THIRD disarm entry the issue does not know: the bare-Escape
funnel (`sync.rs:787-800`), whose own comment states the field "holds the
keyboard's insert phase while mounted (the D20 pull)" — Escape is a
keyboard disarm of a focused field. One fix in the shared funnel covers
cancel + Escape + takeover-settle; the recur seam gets the same tail
inline (its body is its own funnel — recur.rs has no `disarm_series_pause`
helper, and minting one for a single caller would be speculative
generality).

**V4 — what exactly misbehaves while the count is stuck** (the test
oracle stays the typed count; the mask below is why the count is the
right oracle — the strokes that would demonstrate it cannot even be
delivered until focus returns):

1. **Focus strands.** The unmount fires no loss event and nothing on this
   path restores (`sync.rs:1081-1085` names the shape; `open_focus_site`
   has no pause site). The single key path's capture handler only tunnels
   through the focused item's ancestors (`app-window.slint:772-774`) —
   with no focused item, chords do not resolve (the D15 dead-end).
2. **On focus's return** (any click on an activation stop, any modal),
   the sticky count jams the mode machine to Insert at the first key
   doorway pass (`sync.rs:417-419`) and the printable monopoly swallows
   every bare printable ahead of the resolver (`sync.rs:429-446`) —
   typing goes nowhere until the next reset seam (flow end, modal open,
   view swap).

## 5. Named tests — one behaviour, one test, lowest layer, RED first

**Layer:** the journey harness (`run_journey_with_settings`, the real
AppWindow + adapter) — the lowest layer that can drive the seam with the
field actually focused and read the published global. The adapter has no
narrower harness for this (the `keymap_adapter_tests` shape drives the
same window; the journeys already own the pause editors' mount recipes and
the `EditingFacts` oracle vocabulary). Oracles are typed only: the
`EditingFacts.text-focus-count` int and the `recur_pause_open` /
`habits_pause_open` bools + the drained command list — never text.

**New shared helper** (used by both tests; the three older private
`text_focus` helpers in other journey files predate this chunk and are
NOT consolidated here):

```rust
// tests/support/harness.rs, in `impl Harness` (beside the read helpers, ~:340)
/// The `EditingFacts` text-focus count (the pause editors' disarm
/// seam's oracle — the mount/disarm posture's observable; the M3a P5
/// record: a conditional mount's focus state is not reliably
/// label-readable, the count is the oracle).
pub fn text_focus_count(&self) -> i32 {
    self.handle
        .window()
        .global::<taskboard_ui_slint::EditingFacts>()
        .get_text_focus_count()
}
```

**NEW test 1 (the recur RED):** `the_series_pause_disarm_resets_the_editing_facts`
in `tests/journeys/pause_span_journeys.rs`, immediately after
`the_series_picker_routes_the_staged_start` (insert at `:679`).

- **Recipe:** that twin test's verbatim mount —
  `fixture::journey_state_at(fixture::PINNED_NOW)`, `fx.task0`, the
  `RecurRule` seed (`:609-622`), the frozen clock
  (`UiSettings { clock: Some(fixture::PINNED_NOW), ..default() }`,
  `:623-626`), `run_journey_with_settings`, the detail mount via
  `dispatch_action(NavFocusBoard, NavFirstItem, TaskEdit)` (`:630-639`).
- **Legs:** `invoke_task_recur_pause_asked()` + `advance_time(0)` →
  assert `recur_pause_open` and `text_focus_count() == 1` (the opt-in's
  init publish — the posture M3a already pins at its `:476-480`);
  `invoke_task_recur_pause_cancelled()` + `advance_time(0)` → assert
  `!recur_pause_open`, `text_focus_count() == 0` (THE reset — the RED
  assertion), `engine.drain().is_empty()` (the destructive-role
  dismissal law, unchanged).
- **RED on the unchanged tree:** the post-cancel count assertion fails —
  `assert_eq!` left `1`, right `0`. Record the failure block before
  touching production code.

**NEW test 2 (the habit RED):** `the_habit_pause_disarm_resets_the_editing_facts`
in the same file, directly after test 1.

- **Recipe:** `pause_journey`'s mount (`:77-96` — the Today default view,
  one live habit, the frozen clock).
- **Legs:** `invoke_habits_pause_asked(0)` + `advance_time(0)` → assert
  `get_habits_pause_open()` and `text_focus_count() == 1`;
  `invoke_habits_pause_cancelled()` + `advance_time(0)` → assert
  `!get_habits_pause_open()`, `text_focus_count() == 0` (RED),
  `drain().is_empty()`.
- **RED on the unchanged tree:** same shape — the post-cancel count reads
  1. Record it.

**Deliberately NOT tested here:** the Escape funnel arm and the takeover
settle (they share the one funnel the two tests already cover — higher
layers test routing only, AGENTS §5); the accept paths and the sibling
family (`#2065` owns them); no golden, no snapshot, no text.

## 6. Goldens

None change. The fix writes a `Global` counter, bumps a generation int,
and calls `key-root.focus()` — no `.slint` file, no model row, no layout
input moves. **STOP rule: if any golden diffs in stage 2/3, the premise
"the fix is render-silent" is false — stop and report; never re-baseline
a golden to fit.**

## 7. Tasks — commits in order

1. **RED** — the two tests + the `Harness::text_focus_count` helper;
   run them and RECORD the two failure blocks (the count reads 1 after
   each cancel) in the report. Command:
   `scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test journey_suites pause_disarm_resets`
   (both names share the substring). Commit:
   `test(ui): the pause disarms leave the focus count stuck (#1801)`.
2. **GREEN** — the helper `settle_popover_disarm_facts` (sync.rs, after
   `:931`) + the two call-site tails (recur.rs `:196-202`; sync.rs
   `disarm_habit_pause` `:926-931`), comments per §2. Re-run the filter
   (green) + the full journey target once:
   `scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test journey_suites`.
   Commit:
   `fix(ui): the series pause disarm runs the reset seam (#1801)`.
3. **Comment truthing** — update the M3a journey's stale scoping comment
   (`m3a_confirm_strip_and_autofocus_journeys.rs:481-487`): the
   parenthetical "(The pause editor's disarm is not a flow end — the D20
   reset seams don't run here…)" is false after task 2; reword to state
   the disarm NOW runs the reset seam (#1801) and the journey's legs
   predate it. Assertions untouched. Commit:
   `docs(ui): the m3a journey's disarm comment names the landed reset (#1801)`.
4. **Gates** (§10) and the report.

Commits are standalone (rebase-merge hygiene): each builds and passes the
pre-commit hooks on its own.

## 8. Diff-shape rules + parallel-PR interplay

**Allowed diff, whole:** `crates/taskboard-ui-slint/src/adapter/seams/recur.rs`
(one comment + one call inside the cancelled seam body),
`crates/taskboard-ui-slint/src/adapter/sync.rs` (the helper + one call in
`disarm_habit_pause`),
`crates/taskboard-ui-slint/tests/support/harness.rs` (one method),
`crates/taskboard-ui-slint/tests/journeys/pause_span_journeys.rs` (two
tests),
`crates/taskboard-ui-slint/tests/journeys/m3a_confirm_strip_and_autofocus_journeys.rs`
(one comment block, zero assertion changes). NOTHING else — in
particular no `.slint` file, no `Cargo.toml`, no accept-list.

**Held PR #2059** (`fix/ui-recur-pause-through-date-gate`, same base
`f7eaecce5`) — hunks kept disjoint:

| #2059 hunk | This chunk's nearest hunk | Distance |
|---|---|---|
| `seams/recur.rs`: inserts the through-draft gate AFTER `:189` (`stage_pause_start` result) / BEFORE `:190` (`pause_draft = Some`), ~12 lines, all inside the ACCEPTED seam | the cancelled seam body `:196-202` (tail appended after `:200`) | 6 lines apart on this base (`:190-195` between); disjoint context — #2059's insertion leaves `:193-195` verbatim, this chunk leaves `:187-195` verbatim; rebases cleanly in BOTH orders |
| `seams/habit.rs:230-243` (the draft gate → `arm_pause_draft_notice`) | NOT TOUCHED (the habit fix lives in sync.rs's funnel) | n/a |
| `sync.rs:1029-1035` (`arm_pause_draft_notice` → `pub(in crate::adapter)`) | the helper + `disarm_habit_pause` tail at `:926-933` | ~100 lines apart |
| `ui/views/task-view.slint:1892,1901` (two dead clears deleted) | no `.slint` file touched | n/a |

**Siblings in flight:** #2048/#2047/#2050/#2051 (timer setter, date editor
latch, dropdown, action menu — none in `seams/recur.rs` or the two test
files), lane L (`fix/ui-board-columns-left-gutter` — board layout + one
board golden), lane M (`fix/ui-focus-overlay-caption-wrap` — focus
overlay). No file and no golden overlap with this chunk.

## 9. Invariants that could silently break (stage 3's functional focus)

1. **The funnel stays out.** `pending_flow_ended` must gain NO new writer
   (`mod.rs:852-855`'s contract; sole consumer `refresh.rs:62`). A diff
   that routes the disarm through it re-introduces §2's stranding risk.
2. **The takeover double-fire stays benign.** `settle_sibling_popovers`
   → `disarm_habit_pause` now runs reset+handback twice per takeover
   (modal arm + funnel + settle tail). Any ordering change in
   `effects.rs`'s OpenMenu/UndoBranchesOpen arms or settle's tail that
   puts a focus-grabbing surface BETWEEN the helper's handback and the
   settle tail must re-verify the B3 journeys
   (`m3b_overlay_stacking_journeys.rs`) stay green.
3. **The latch law carries the order-freedom.** The helper's reset runs
   BEFORE the batch's deferred push (the field still mounted, possibly
   focused); correctness rests on the generation re-baseline
   (`text-field.slint:93-101`). A change to the latch (or the init
   publish `:180-187`) invalidates §2's order-freedom argument.
4. **The M3a journey's assertions stay byte-identical** (only its comment
   moves). `us84_s2` must stay green untouched — its cancel leg gains the
   reset underneath it and asserts nothing about the count.
5. **The destructive-role dismissal law holds:** both disarms still
   dispatch zero commands (`engine.drain().is_empty()` in both new tests;
   the existing `us2_s1` habit journey stays green).
6. **No golden moves** (§6's STOP rule).

## 10. Gates (stage 2 handoff; stage 3 re-verifies)

- Pre-commit hooks (fmt, clippy via the memory gate) run on every commit
  automatically.
- Stage 2's suite:
  `scripts/run-quality-gates.sh cargo nextest run --workspace`
  (flock-safe; background + report when done; NEVER the bare command).
  Plus `scripts/memory-gate.sh cargo test --doc -p taskboard-ui-slint`
  only if a doc test could plausibly be affected (none expected — no
  public API changes).
- The coverage trio NEVER runs locally (CI's Code Coverage job is the
  oracle — operator ruling 2026-12-04). No `cargo mutants` in stage 2/3
  (AGENTS §10, 2026-12-16 ruling); `--list` stays allowed.
- UX gates: stage 3 re-runs BOTH baseline commands from the header and
  requires the identical lines (time-storage `checks: 66 … BOUND: 4`;
  M3a `checks: 60 … BOUND: 1`).

## 11. Acceptance checklist (stage 3)

- [ ] The branch diff is exactly §8's file set; no `.slint`, no golden.
- [ ] §2's helper + two call sites present with the cited comments; no
      other production edit.
- [ ] Both new tests exist with the §5 recipes and names; RED evidence
      recorded in stage 2's report (the 1-vs-0 failure blocks).
- [ ] The M3a journey's assertions are byte-identical to `origin/main`
      (`git diff origin/main...HEAD -- crates/taskboard-ui-slint/tests/journeys/m3a_confirm_strip_and_autofocus_journeys.rs`
      shows only the comment block).
- [ ] `pending_flow_ended` untouched (`git grep -n "pending_flow_ended"`
      matches only the pre-existing sites).
- [ ] Full nextest green via `scripts/run-quality-gates.sh`; pre-commit
      hooks green on every commit.
- [ ] Both UX gate baselines reproduce identically.
- [ ] `#2065` left open (the family is NOT fixed here); `#1801` closes at
      merge.

## 12. Stage-2 prompt (paste-ready)

```text
You are the stage-2 IMPLEMENTATION agent for the chunk "the series pause
disarm runs the reset seam" (issue #1801), branch
fix/ui-recur-pause-disarm-reset-seam, worktree
/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-ui-recur-pause-disarm-reset-seam
(repo D4id4los/taskboard). Recreate the worktree on that branch if
missing (git worktree add -b <branch> ../taskboard-WT-<branch> off the
fetched origin/main — never on main; if the branch's PR already landed,
use <branch>-v2 per AGENTS §8). Run scripts/worktree-doctor.sh from the
main checkout /home/viktoria/src/taskboard first — nonzero exit means a
resource floor is breached: STOP and report.

DISCIPLINE (binding): You are never to act on repositories other than
D4id4los/taskboard. Work only in this worktree, on its branch. Never
touch main. Never push. Every cargo invocation goes through
scripts/memory-gate.sh <command> (run from inside the worktree); the
full workspace suite goes through scripts/run-quality-gates.sh. The
coverage trio NEVER runs locally (CI's Code Coverage job is the oracle).
Never run cargo mutants (AGENTS §10, operator ruling 2026-12-16).
Any command you expect to exceed ~3 minutes runs in the background with
useful work between checks; no foreground sleeps, no sleep-loop pollers.
Flock deferral: when the gate lock is contended and no other useful work
remains, commit all landed work, report "gate deferred: lock held by
<holder>" (scripts/run-quality-gates.sh --status shows the holder), and
end your stage — the dispatcher runs the gate. Shell exit codes: capture
`cmd > log 2>&1; echo exit=$?` without a trailing pipe. Out-of-scope
findings become `backlog:` issues on D4id4los/taskboard the moment they
are discovered (search first with `gh issue list --search`); already
tracked: #2044, #2045, #2052, #2056, #2060, #2063, #2064, #2065.

1. Read AGENTS.md, the stage-1 plan
   .artifacts/plans/2026-12-20-recur-pause-disarm-reset-seam-plan.md
   (normative: §2 the decided shape, §5 the tests, §7 the commit order,
   §8 the diff-shape rules, §9 the invariants), and the cited UX plans'
   header lines (the plans are NOT edited by this chunk).
2. TDD, RED first: land task 1's tests + the Harness::text_focus_count
   helper exactly per §5; run
   scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test journey_suites pause_disarm_resets
   and RECORD both failure blocks (the count reads 1 after each cancel)
   in your report. Do not touch production code before the RED is
   recorded.
3. Land task 2 per §2 (the settle_popover_disarm_facts helper in
   adapter/sync.rs after disarm_habit_pause; the two call-site tails in
   seams/recur.rs:196-202 and sync.rs:926-931) and task 3 (the M3a
   journey's comment only — its assertions stay byte-identical).
   Re-run the filter (green), then the full journeys target once.
4. Run scripts/run-quality-gates.sh cargo nextest run --workspace
   (background it; commit landed work BEFORE any wait; on flock
   contention defer per the discipline). cargo fmt/clippy ride the
   pre-commit hooks — never offer a result with warnings or drift.
5. No push, no PR — shipping is stage 3's job. Never merge, never touch
   main.
6. Backlog issues per the discipline; report numbers.

Report: the RED blocks verbatim, per-gate results, the exact diff vs
§8's file set, any deviation from the plan and why.
```

## 13. Stage-3 prompt (paste-ready)

```text
You are the stage-3 REVIEW agent for the chunk "the series pause disarm
runs the reset seam" (issue #1801), branch
fix/ui-recur-pause-disarm-reset-seam, worktree
/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-ui-recur-pause-disarm-reset-seam
(repo D4id4los/taskboard). The code-quality mandate applies to you.

DISCIPLINE (binding): You are never to act on repositories other than
D4id4los/taskboard. Work only in this worktree, on its branch. Never
touch main. The coverage trio NEVER runs locally (CI's Code Coverage job
is the oracle). Never run cargo mutants. Every cargo invocation goes
through scripts/memory-gate.sh <command>; the workspace suite through
scripts/run-quality-gates.sh; anything over ~3 minutes runs in the
background; no foreground sleeps, no sleep-loop pollers; flock deferral
= commit landed work, report "gate deferred: lock held by <holder>",
end the stage. Out-of-scope findings become `backlog:` issues (search
first); already tracked: #2044, #2045, #2052, #2056, #2060, #2063,
#2064, #2065. Your scope ends at PR-open: you do NOT watch CI.

1. BEGIN by rebasing onto main: git fetch origin --prune; rebase the
   branch onto origin/main (AGENTS §8's rebase dance — drop
   already-merged duplicates, resolve only real conflicts); push
   --force-with-lease if history moved.
2. Read AGENTS.md and the stage-1 plan
   .artifacts/plans/2026-12-20-recur-pause-disarm-reset-seam-plan.md
   (§9's invariants are YOUR functional focus), then review the full
   post-rebase branch diff (git diff origin/main...HEAD).
3. Functional focus (the chunk-specific traps): the funnel stays out
   (pending_flow_ended gains no writer); the M3a journey's assertions
   are byte-identical (comment-only diff); the takeover double-fire
   stays benign (the B3 journeys green); the latch law carries the
   order-freedom (text-field.slint:93-101); zero commands on both
   disarms; NO golden moves — any golden diff is a STOP and a report,
   never a re-baseline. Diff-shape: exactly §8's file set; #2059's
   hunks (recur.rs ~:190 insertion, habit.rs:230-243, sync.rs:1029-1035,
   task-view.slint:1892/1901) untouched and disjoint.
4. Code-quality mandate: (a) code quality — naming, comment discipline
   (comments state constraints, not narration), idiomatic approved
   stack, no dead code or speculative generality, test quality per
   AGENTS §5 (typed oracles only, RED evidence present, one behaviour
   per test); (b) SRP — the crate-role boundaries of AGENTS §2 are the
   line (this chunk touches only taskboard-ui-slint's presentation
   adapter + its tests); (c) a single level of abstraction per function
   body. Fix every finding on the branch (amend/reword — no
   duplicate-subject fixups).
5. Re-run the gates: scripts/run-quality-gates.sh cargo nextest run
   --workspace (background; defer per the discipline); both UX gates
   from the plan header and require the identical baseline lines.
6. Ship: push the branch, open the PR to main with gh (body: closes
   #1801; note #2065 stays open as the sibling family), and report the
   URL. The DISPATCHER owns gh pr checks --watch, merge-state
   verification, teardown, and at-merge issue closures.
7. Backlog issues per the discipline; report numbers.

Report: verdict, findings (functional + mandate), what you fixed, PR
URL, worktree-left state. Never merge; never touch main.
```
