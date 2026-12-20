# The palette habit commit settles the armed popovers (chunk plan, #2006)

Date: 2026-12-20. Owner: compressed dispatch chunk (issue #2006,
effort:low). Worktree:
`taskboard-WT-fix-ui-palette-habit-history-settle`, branch
`fix/ui-palette-habit-history-settle` (at `origin/main` `e5cfc7338`).
Inputs: the stacking law `docs/widget_interactions.org` ("Law clause 4
— the modality rule", + the pair annex); Decision 28's record
`.artifacts/plans/2026-12-18-habit-history-settles-popovers-plan.md`
(the law this chunk extends to the palette route); #1916's plan §10
(`.artifacts/plans/2026-12-20-context-menu-takeover-settle-plan.md`,
commit `14c6fc5b1` — the one-landing diagnosis this chunk applies);
`docs/agent_dispatch.org` §5 (record reality); AGENTS §5 (test law).

## The decision — the funnel (code matches the law)

The law's letter decides this; no operator question is needed.

- Clause 4 (`docs/widget_interactions.org:640-651`): "Every surface
  that is NOT a nested child … runs ONE INDEPENDENT OVERLAY AT A
  TIME, and the rule is CLOSES-THE-OTHER everywhere — never refuse
  (B3; extended by the operator's B3b ruling Q28(a): **NO
  exceptions**). One funnel implements it: … every independent
  opener runs it before arming itself, keeping only itself." The
  habit-history dialog is named in clause 4's own per-surface table
  (`docs/widget_interactions.org:670`) as a family member. The
  palette habit commit opens that dialog — it IS an independent
  opener, and the law's universal sentence plus the operator's
  "NO exceptions" ruling give it the settle. The table's evidence
  cell names only `open_habit_history_from_subject`'s two arms: the
  table row is INCOMPLETE, not excepted.
- The pair annex's implementing sentence
  (`docs/widget_interactions.org:796-798`) allows "one funnel … or a
  named takeover arm" — but every landed named takeover arm (the
  setter/pause seams, #1916's row-menu prelude) carries the settle
  INSIDE it. The law's letter has no settle-less exception anywhere
  to extend; a "documented exception" would have to REWRITE the
  universal sentence and the operator's "NO exceptions" ruling —
  amending a ruled law, which is not a planning-stage call.
- Decision 28's ruling (#1990) is scoped to the DIALOG's open
  ("Opening the habit-history dialog closes any open … popover"),
  not to a route; the palette route opens the same dialog and owes
  the same behavior.
- Smaller-change check: the doc-exception shape touches more law
  text (the universal sentence, the annex sentence, the row) and
  leaves code and law disagreeing; the funnel leaves the law
  untouched and true. The funnel is the smaller change that leaves
  law and code saying the same thing.

**Observable behaviour delta: NONE.** The settle on this route is a
structural no-op in every reachable state (the reachability evidence
below), and the funnel is inserted at the adapter sites without
changing any resolution. It is pure future-proofing: if a route ever
arms the family under a held palette, clause 4 holds with no new
work.

**Why id-parameterized (not a reroute):** the one opener
`open_habit_history_from_subject` (`adapter/effects.rs:942-968`)
resolves the subject from the ADAPTER's chain —
`habit_edit_subject()` else `view_state.subject_habit()`
(`effects.rs:943-945`) — and arms the typed no-target notice when
subjectless (`effects.rs:964-967`). The palette row carries its own
id, resolved id-exact by construction (the tombstone matches by
construction; `view_state.rs:4341-4347`). A verbatim reroute would
be a behaviour change: a palette commit could open the WRONG habit's
history (whatever the walk/menu/focus chain last held) or spuriously
arm the no-target notice. The funnel takes the row's `SearchTarget`
and settles only the `Habit` arm; `palette_jump` stays pure and
id-exact (`view_state.rs` is NOT touched by this chunk).

## Verified reality (read + probed at `e5cfc7338`)

(a) **The route exists as filed — confirmed.** `palette_jump` has
exactly three production call sites, none settling:

- `apply_palette_invoke` (`adapter/effects.rs:572-594`, the match at
  580-586) — the Return/`menu.invoke` → `InvokeSelected` route;
- the `(Flow::Palette, UiEffect::ShowTask)` arm
  (`adapter/interpret.rs:1327-1338`) — the `NavShowTask`
  palette-only posture (`actions.rs:1416`, no preset binding);
- the `on_palette_row_activated` seam
  (`adapter/seams/board.rs:668-683`) — the row click.

The `SearchTarget::Habit` arm
(`view_state.rs:4347`) calls `self.open_habit_history(habit_id,
today)` directly — the PURE view-state mount
(`view_state.rs:1537-1545`, sets `habit_history_target` +
`habit_history_month`; a settle cannot live there: `view_state` has
no `window`). The settle exists only in the subject-resolved opener
(`effects.rs:960`), which this route never calls.

(b) **The co-open is unreachable today — confirmed by journey
probes** (throwaway `palette_settle_probe.rs`, 9 tests + a bisect
run, typed facts only, never committed):

- Timer setter (pointer-armed, real click route): armed setter →
  palette open → the settle at `OpenPalette`
  (`interpret.rs:713`, `keep: None`) already closed it; commit via
  the seam route and via the Return route mounts the dialog with
  every family fact false.
- Habit pause (`invoke_habits_pause_asked`, the seam that seeds the
  subject): same settle-at-open result — the commit mounts the
  dialog with every family fact false.
- Habit quota (the card's quota-phrase click, the `us4_s2` idiom):
  ExclusiveByMask on
  BOTH faces — the quota's total mask (`ContextId::HabitQuota` in
  every preset's masks list; the chain truncates below it) blocks
  the palette chord itself (armed quota + PaletteSearch → no
  palette), and the pointer face is underlay-exclusive. The settle's
  quota arm on this route is defensive, exactly as the law row
  says.
- Switcher flyout (the #1911 dropdown half): armed flyout → palette
  open closes it (`sync.rs:1139-1146`); commit mounts the dialog
  with `DropdownFacts.open` / `BoardBarFacts.switcher_request` /
  `BoardBarFacts.open` all false.
- Chords while the palette holds: `Ctrl+Shift+y`, `Ctrl+Alt+q`,
  `Ctrl+Shift+g`, `Ctrl+Shift+h` (the create form's Today-bound
  chord — nothing mounts), `Ctrl+Shift+i` all starve — the palette's mask
  chain `[Palette, ViInsert, Global]` (`surfaces.rs:510`) carries no
  Today/Board binding, and the Global rows (e.g. `presets.rs:550-669`)
  arm no popover — the overlay-opening Global actions (AppMenu,
  CaptureQuick, ReviewOpen) are the takeovers that settle themselves;
  the palette survives and the commit still lands.
- Pointer while the palette holds: the palette mounts in a
  `ModalDialogHost` (`app-window.slint:2517`) whose window-filling
  scrim carries the absorbing dismissal `TouchArea`
  (`widgets/modal-dialog-host.slint:213-218`) — a click at the
  captured setter-button point dismisses the palette; the setter
  never arms.
- The manufactured co-open attempt (probe 9 + bisect): writing the
  setter's window fact directly
  (`window.set_timer_setter_open(true)`) WHILE the palette holds
  CLOSES THE PALETTE FLOW ITSELF (bisect assert a: "the palette
  survives the direct setter write" failed — `get_palette_open()`
  reads false after the write's tick). The mechanism consistent with
  the observation (recorded as such, not asserted): the setter
  panel's through-field autofocus grabs focus on mount, the palette
  search field fires its focus-lost settle
  (`ui/compositions/search-palette.slint:73` →
  `text-flow-focus-lost` → the `settle_flow` seam,
  `adapter/seams/task.rs:32`), and the held flow ends. The
  manufactured state is therefore SELF-DEFEATING: there is no
  harness carrier that arms a family member under a held palette —
  an even stronger unreachability fact than the issue claimed. The
  setter is the only window-fact-backed member (the settle's quota
  and pause arms read adapter fields, `sync.rs:1113-1119`, not
  writable from a journey), so no manufactured observation of the
  funnel exists at any carrier.

Run counts: 9 throwaway probes + the bisect run, all typed facts,
never committed — seam-route commit (armed setter) PASS; Return-route
commit (armed setter) PASS; `NavShowTask`-arm commit PASS;
chords-starve (y/q/g/h/i) PASS; quota-mask-blocks-the-palette-chord
PASS (real chord, fixed from a `dispatch_action` probe bug — direct
dispatch bypasses chord resolution and would have passed the mask
falsely); switcher-flyout settle PASS; scrim-eats-pointer PASS;
pause-route commit PASS; manufactured co-open FAILED AS EXPECTED FOR
A DIFFERENT REASON — the manufacture itself is impossible (above).
The funnel's behaviour on this route is therefore NOT testable:
a behavioural test would have to manufacture an impossible state,
and the manufacture does not survive. The pin is STRUCTURAL (Change
3's inventory scan); the journeys pin the route's LIVE exclusivity
end-to-end.

(c) **Nothing landed has already fixed it.** #1911 (`232d8c54d`)
grew the settle's dropdown half INSIDE `settle_sibling_popovers`
(`sync.rs:1121-1154`) — this route never calls the funnel. #1801's
`settle_popover_disarm_facts` (`sync.rs:964`) serves the recur
seam's close; #1916 (in flight, `14c6fc5b1`) lands the row-menu
prelude in `open_row_menu_keyboard` (`effects.rs:1270` on this
tree) — a different fn. No settle exists on any of the three palette
sites at `e5cfc7338`. NOT RESOLVED.

## Change 1 — the id-parameterized settle funnel (production)

`adapter/effects.rs`, next to `apply_palette_invoke`:

```rust
/// The palette jump's habit-target settle (#2006, clause 4): the
/// palette's `SearchTarget::Habit` commit mounts the habit-history
/// dialog — an independent opener, so it disarms the family before
/// mounting, the subject-resolved opener's shape. Id-parameterized:
/// the row's own id is the subject (the id-exact resolution, W-10
/// #1218); the opener's subject chain (`focused_habit`/menu/walk)
/// must not see the palette row. The co-open is unreachable today
/// (the palette's open settles, its total-mask chain starves the
/// Today/Board-bound popover chords, the modal scrim blocks pointer
/// arming, the quota's total mask blocks the palette chord itself)
/// — the funnel keeps clause 4 true if a route ever arms the
/// family under a held palette. `keep: None`: the dialog is not an
/// `IndependentPopover`.
pub(in crate::adapter) fn settle_palette_target(
    &mut self,
    window: &AppWindow,
    target: taskboard_domain::find::SearchTarget,
) {
    if matches!(
        target,
        taskboard_domain::find::SearchTarget::Habit(_)
    ) {
        self.settle_sibling_popovers(window, None);
    }
}
```

The three call sites gain one line each (each keeps its own
plumbing; the interpret arm returns outcomes unapplied per the arm
convention, the effects fn applies + scroll-hints, the seam applies
+ finishes — no convergence refactor in this chunk):

1. `apply_palette_invoke` (`effects.rs:580-586`):
   ```rust
   Some(target) => {
       self.settle_palette_target(window, target);
       self.view_state
           .palette_jump(&state, target, self.today_date())
   }
   ```
2. the `(Flow::Palette, UiEffect::ShowTask)` arm
   (`interpret.rs:1332-1337`): same two-line shape (`window` is in
   scope in the interpret match — the `OpenPalette` arm at 705-715
   uses it).
3. the `on_palette_row_activated` seam (`board.rs:676-679`):
   ```rust
   Some(target) => {
       a.settle_palette_target(&window, target);
       a.view_state.palette_jump(&state, target, today)
   }
   ```

The settle-before-jump ordering is load-bearing (the settle must
disarm BEFORE the dialog mounts — the family scan pins the order at
the sibling opener, inventory `overlay_host_stacking_inventory.rs:2005-2008`).

## Change 2 — the journeys (the route's live exclusivity, green today and after)

**The funnel's own RED is structural, not behavioral.** Probing
settled the question honestly: a behavioural test of the funnel would
have to manufacture an impossible state (a family member armed under
a held palette), and the manufacture does not survive — the only
window-fact-backed carrier (the setter) closes the palette flow
itself when armed under it (the reachability section's manufactured
attempt). Per the planning law, no fake test is prescribed: the
funnel is pinned by Change 3's inventory scan (written FIRST — the
scan is RED because the helper does not exist, GREEN with Change 1;
that is the TDD red state, recorded in the chunk report), and the
journeys below pin the route's LIVE exclusivity — genuine regression
guards that pass today and stay green (a removed `OpenPalette`
settle, a new arming route, or a scrim change turns them red).

In `tests/journeys/m3b_overlay_stacking_journeys.rs` (the us4
family's file), two tests — names take the next free `us4_sN`
suffixes on the POST-REBASE tree (`us4_s4` is the highest on
`e5cfc7338`; #1916's `us4_s5` lands first — expect `us4_s6`/`us4_s7`,
re-check before writing):

1. `us4_sN_palette_habit_commit_mounts_the_dialog_alone` — the three
   sites' live-route pin, three legs (the fixture idioms verified by
   the probes):
   - Leg a (the seam route, armed setter): real-setter arm
     (`invoke_habits_log_clicked(0)` + `open_setter`), palette open
     (`dispatch_action(PaletteSearch)` + `invoke_palette_query_edited`),
     assert the setter CLOSED at palette open (the `OpenPalette`
     settle, `interpret.rs:713` — pins the route's real exclusivity
     end-to-end), seam commit (`invoke_palette_row_activated`), assert
     the dialog mounted AND every family fact false; Escape closes
     the dialog.
   - Leg b (the Return route via `apply_palette_invoke`): armed
     setter, palette open, query, `Return` stroke → dialog mounted,
     family facts false.
   - Leg c (the `NavShowTask` interpret arm): palette open + query,
     `dispatch_action(ActionId::NavShowTask)` → dialog mounted, the
     palette flow ended (`get_palette_open()` false), family facts
     false.
2. `us4_sN_palette_holds_block_the_family_arming_routes` — the
   reachability pins that keep the doc row true, three legs:
   - Chords starve: palette open + query; `Ctrl+Shift+y`,
     `Ctrl+Alt+q`, `Ctrl+Shift+g`, `Ctrl+Shift+h` (the create form's
     Today-bound chord — nothing mounts), `Ctrl+Shift+i` all starve —
     the palette's mask chain `[Palette, ViInsert, Global]`
     (`surfaces.rs:510`) carries no Today/Board binding; the palette
     survives, the family facts stay false, and the commit still
     lands.
   - Quota mask blocks the palette chord: quota armed (the card's
     quota-phrase click, the `us4_s2` idiom), the REAL
     `PaletteSearch` chord stroked raw (the default preset's
     `Ctrl+Shift+f`, `presets.rs:574-578`) → no palette, quota still
     open; Escape closes the quota. (Trap learned from the probe:
     dispatch the action NEVER for this leg — `dispatch_action`
     bypasses chord resolution and would sail through the mask,
     testing nothing.)
   - Scrim eats the pointer: capture the setter button's point
     BEFORE any overlay (`find_all_by_label` + `centre`, the #1023
     discipline), palette open, `click_at` the point → the palette
     DISMISSED (the host's scrim `TouchArea`), the setter never
     armed.

All assertions typed/structural window-property reads; `advance_time(0)`
ticks only; no sleeps; no text asserts. Both tests are green in the
green commit (they pin today's semantics — no `currently_pins` debt:
the semantics they pin are the DESIRED ones). Commit hygiene (AGENTS
§8: every commit stands alone) — the green commit carries Change 1 +
both journeys + the inventory scan + the doc row together (the scan
asserts the new structural fact and would be red without it; the
journeys land with the change they document, the Decision 28 shape).

## Change 3 — the inventory scan (the funnel's PRIMARY pin) + the "ONE opener" cleanup

`tests/inventory/overlay_host_stacking_inventory.rs`:

1. `the_independent_popover_openers_cross_close_their_siblings`
   gains a #2006 block (the file's `blanked_rust`/`block_after`
   idioms) — THIS scan is the funnel's pin, the only honest
   observation of an unreachable route, and it is written FIRST
   (TDD red: the helper does not exist, the scan fails; the green
   commit carries the fix):
   `fn settle_palette_target`'s block (effects.rs)
   contains `settle_sibling_popovers`; `fn apply_palette_invoke`'s
   block contains `settle_palette_target` before `.palette_jump(`;
   the `(Flow::Palette { .. }, UiEffect::ShowTask) =>` block
   (interpret.rs) and the `on_palette_row_activated` block
   (seams/board.rs) each contain `settle_palette_target`. The scan's
   doc comment (lines 1862-1875) and the Decision 28 block comment
   (lines 1990-1993) drop the "ONE opener" phrasing for the
   subject-resolved opener and name the palette id-exact route.
   The same phrasing cleanup applies to the chord-route basis
   test's comments (`the_history_chord_route_is_chain_live_and_
   settled_by_the_opener`, lines 2113-2123 + 2156-2159): its
   ASSERTIONS stay untouched and true (keymap is not touched by
   this chunk; the interpret arm still routes through the
   subject-resolved opener) — only the comments learn the second,
   id-exact route.
2. No `PAIR_TABLE` row changes: the annex rows already name
   `palette` in the timer-setter/habits-pause newer-surface lists
   (`docs/widget_interactions.org:784-785` mirrors), and palette ×
   habit-history is modal × modal (the flow XOR + the jump ending
   the flow) — no class flip, no basis-cell rewrite.

`adapter/effects.rs:936-941` (the opener's doc comment): "The habit
history dialog's ONE opener" → "The habit history dialog's
subject-resolved opener", with one added sentence: the palette's
id-exact habit commit settles through `settle_palette_target`
(#2006) and mounts by id, not through this subject chain.

The #1990 PLAN file (`.artifacts/plans/2026-12-18-habit-history-settles-popovers-plan.md`
line 28, "The ONE opener:") is NOT edited, and the #1990 landed
commit message is not reworded: landed plans and commit messages are
records — the plan's claim is already time-scoped ("Verified reality
(read at `fe2aaa0c6`)") and main's commits are immutable. The live
carriers (code comment + inventory comments) are the cleanup. The
#2006 issue body stays as filed (the issue is closed at merge by the
dispatcher, whose closure note records the decision).

## Change 4 — the law doc row stays the law's home

`docs/widget_interactions.org` clause 4's habit-history row
(line 670): the opener cell gains the palette route — after
"…the `on_habit_editor_history_clicked` seam; Decision 28, #1990)"
add "; the palette's id-exact habit commit (`settle_palette_target`
at the `apply_palette_invoke` funnel, the `(Flow::Palette,
UiEffect::ShowTask)` arm, and the `on_palette_row_activated` seam;
#2006)". The settle cell is unchanged (still "the three popovers …
the quota arm is defensive" — the quota stays defensive on the
palette route: its mask blocks the palette chord itself). The annex
sentence (`:796-798`) is unchanged and becomes MORE true (the
ExclusiveByAdapter rows are one funnel with one more route).

## Goldens

NONE expected — zero golden changes. The settle only closes an ARMED
popover; no golden arms one under a palette commit; no surface's
visuals change (the funnel is invisible in every reachable state).
Any golden diff = STOP and report as an operator question.

## UX coverage

No user-visible verb, badge, view, or setting is added or changed by
either shape: the funnel's settle is invisible when nothing is armed,
and nothing can be armed on this route (verified above); the doc row
and comment edits are text. No NEW UX journey plan is required.

Applicable existing UX journey plans (the palette / habit-history
capability), gates run 2026-12-20 on this tree:

- `.artifacts/plans/2026-11-14-capture-search-ux-plan.md` (the
  search palette surface, retrofit): `checks: 69, FOUND: 24,
  MISSING: 32, AMBIGUOUS: 13, BOUND: 0, INVENTORY-MISS: 0, WAIVED:
  0, UNNOMINATED: 0` — exit 1 under `--gate` (the retrofit plan's
  pre-existing MISSING/AMBIGUOUS baseline; mode: AMBIGUOUS on 13
  journey rows, MISSING on 32 wiring-citation rows, FOUND on 24).
  Unchanged by this chunk.
- `.artifacts/plans/2026-11-21-habit-family-ux-plan.md` (US-7, the
  history dialog; the palette search row is W-10): `checks: 103,
  FOUND: 92, MISSING: 8, AMBIGUOUS: 0, BOUND: 3, INVENTORY-MISS: 0,
  WAIVED: 0, UNNOMINATED: 0` — exit 1 (8 pre-existing MISSING rows:
  US-3/S1, US-3/S3, US-4/S3 journey tests; `habit.undo_completion`
  ×2, `habit.quota_edit` ×2 citations; `W-5 callback
  quota-edit-asked(int row)`). Unchanged by this chunk.

Stage 2 re-runs both gates before reporting done; the honest steady
state is "gate unchanged" (the byte-identical-baseline reading,
`docs/agent_dispatch.org` §5) — this chunk claims none of the
MISSING rows.

## Gates

Pre-commit hooks + `scripts/memory-gate.sh cargo fmt --all -- --check`
before each commit; then all green: `scripts/memory-gate.sh cargo
clippy --workspace --all-targets -- -D warnings`,
`scripts/run-quality-gates.sh cargo nextest run --workspace`,
`scripts/memory-gate.sh cargo test --doc --workspace`,
`scripts/memory-gate.sh cargo deny check`. Every cargo invocation
via `scripts/memory-gate.sh`; the full suite only via
`scripts/run-quality-gates.sh` (the argument form — NEVER the
wrapper bare: its default block still runs the coverage trio, which
is #2086's defect); never the coverage trio locally, never
`cargo mutants`, never `--no-verify`, never push, never `main`.
The known flake `it_restore_cli::us6_s2_nondelete_target_refuses_typed`
(#1888): if it fails in any run, comment the observation on #1888
and re-run; never change the test.

## Mutation hand-off note

`scripts/mutation-accepted.txt` (290 lines, grepped 2026-12-20 on
this tree): the files this chunk touches — `adapter/effects.rs`,
`adapter/interpret.rs`, `adapter/seams/board.rs`,
`docs/widget_interactions.org`,
`tests/journeys/m3b_overlay_stacking_journeys.rs`,
`tests/inventory/overlay_host_stacking_inventory.rs` — carry ZERO
pins. The accept-list's only ui-crate src pin is
`view_state.rs:1952` (the `switch_plan_pane` toggle, class c,
#1602) — `view_state.rs` is not touched by this chunk and
`palette_jump` (`:4302`) is nowhere near it. This plan prescribes no
mutation run (stage 2/3 never run `cargo mutants` — the operator
ruling 2026-12-16); a future mutation chunk re-derives the pins on
its own tree.

## Sibling overlap and cut order

In flight at planning time:

- **#1916 implementer** (`adapter/effects.rs` at
  `open_row_menu_keyboard:1270`, the m3b journeys file, the
  inventory file): TEXTUAL OVERLAP on all three files, different
  regions (`apply_palette_invoke`/new helper at ~572-610 vs their
  ~1270; append-only test additions). Cut AFTER #1916 lands: their
  plan §10 already queues #2006 behind itself, and stage 2 must
  rebase onto the post-merge `origin/main`, re-check the m3b file's
  tail (`us4_s5` will be taken) and the inventory's scan blocks
  before writing.
- **PR #2094 (#2044, about to merge)** (`adapter/seams/timer.rs`,
  `adapter/seams/habit.rs`, two m3b journeys): no overlap with this
  chunk's production files (this chunk touches neither seam file);
  m3b journeys-file overlap only (append-only). Cut AFTER it lands.
- **Test-pins batch** (probe and unit test files): disjoint from
  every file this chunk touches. No constraint.
- **Held PRs #2081 (board layout) / #2087 (`track-entries.slint`)**:
  disjoint files (goldens + slint views). No overlap; gate-lock
  contention only.

**Cut order: last** — after #1916 and #2094 land, rebase onto the
fetched `origin/main`, then execute. The chunk is effort:low; cutting
last costs minutes and avoids three rebases. No backlog issue needed
for the overlaps: they are already tracked by the sibling chunks'
own plans (#1916 §10 records this queueing explicitly).

## Out of scope / traps

- Do NOT reroute through `open_habit_history_from_subject` (the
  subject chain would observe palette rows — a behaviour change; see
  the decision section).
- Do NOT touch `settle_sibling_popovers` (`adapter/sync.rs:1103-1163`)
  — Decision 28's own trap; the funnel calls it.
- Do NOT touch `view_state.rs` — `palette_jump` stays pure and
  id-exact; the `SearchTarget::Habit` arm keeps its direct
  `open_habit_history` call (the settle is adapter-side; a settle
  cannot live in the pure mount).
- No keymap/mask additions (Decision 28's NOT-chosen option); no
  kiosk arms (the palette is desktop-only posture); no #2065
  fielded-popover sweep; none of the stacking law's other rows.
- The interpret arm must keep returning outcomes unapplied (the arm
  convention): the funnel call + the `palette_jump` call only — no
  `apply_outcomes`/`finish_mutation` inside the arm.
- The funnel is NOT behaviourally testable (the manufactured state
  is impossible and self-defeating — the reachability section) —
  no fake test is prescribed; the structural scan is the pin and
  the journeys pin the live exclusivity. Do not invent a
  "manufactured arm" journey later without re-deriving this
  evidence first (the setter carrier provably self-settles the
  palette).
- The journeys + inventory/doc flips ride in the SAME green commit
  as Change 1 (the scan asserts the new structural fact and would
  be red without it).

## Commit shape

1. This plan: `docs(plan): the palette habit commit settles the
   armed popovers (#2006)` (already landed by stage 1).
2. ONE green commit carrying Changes 1-4:
   `fix(ui): the palette habit commit settles the armed popovers
   (#2006)` — every commit stands alone (a correct build, hooks
   green).

## Stage prompts (paste-ready)

Long-command discipline (binding, restated verbatim from
`docs/agent_dispatch.org` §2): a subagent is killed after ~600s
without observable activity. The coverage trio never runs inside a
subagent — the gate is the pre-commit hooks plus
`scripts/run-quality-gates.sh cargo nextest run --workspace` (the
argument form; never the wrapper bare). Any command expected over ~5
minutes runs backgrounded with short interleaved polls, and all
landed work is committed BEFORE any wait. Flock deferral: when the
gate lock is contended and no other useful work remains, commit all
landed work, report "gate deferred: lock held by <holder>", and end
the stage. Every cargo invocation routes through
`scripts/memory-gate.sh`; never the coverage trio, never
`cargo mutants`, never `--no-verify`, never push, never `main`.
Stage 3's scope ends at PR-open (the dispatcher owns the CI watch,
teardown, and at-merge issue closures). Out-of-scope findings become
`backlog:` issues the moment they are discovered (AGENTS §7 standing
authorization).

### Stage 2 (implementation)

```text
You are the stage-2 IMPLEMENTATION agent for issue #2006 of
D4id4los/taskboard ("the palette habit commit settles the armed
popovers", branch fix/ui-palette-habit-history-settle). Worktree:
/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-ui-palette-habit-history-settle
(recreate on the branch if missing; if the branch's PR already
landed, work fix/ui-palette-habit-history-settle-v2 off the fetched
origin/main — never reuse a landed branch, AGENTS §8 #415).

1. Read AGENTS.md, the stage-1 plan
   .artifacts/plans/2026-12-20-palette-habit-history-settle-plan.md
   (it is normative; deviations need a recorded reason), the
   stacking law docs/widget_interactions.org ("Law clause 4" + the
   pair annex), and the tests you must not break:
   tests/journeys/m3b_overlay_stacking_journeys.rs (the us4 family),
   tests/inventory/overlay_host_stacking_inventory.rs.
2. REBASE FIRST: git fetch origin --prune; rebase the branch onto
   origin/main (the rebase dance for stacked work, AGENTS §8). #1916
   and #2094 must already be landed — verify with git log before
   writing (their plan §10 queues this chunk behind them). Re-check
   the m3b file's us4_s* names and take the next free suffixes.
3. TDD: write Change 3's inventory scan FIRST and run it to
   structural RED via scripts/memory-gate.sh cargo nextest run -p
   taskboard-ui-slint --test journey_suites
   the_independent_popover_openers_cross_close_their_siblings
   (the #2006 block fails: the helper does not exist — record the
   failure output in the chunk report), then write the two
   journeys (Change 2) and land Changes 1 + 2 + 3 + 4 as ONE green
   commit "fix(ui): the palette habit commit settles the armed
   popovers (#2006)" (fmt before commit; the red state is never
   committed — AGENTS §8 every commit stands alone). The funnel has
   NO behavioural test — the manufacture is impossible
   (plan §Verified reality); do not invent one.
4. Gates green per the long-command discipline above (restated at
   the top of this prompt's plan, §Gates). Run both ux-coverage
   gates (plan §UX coverage) and confirm unchanged baselines.
5. No push, no PR. Report: per-gate results, the RED evidence, any
   deviation. Backlog issues per the standing authorization for any
   out-of-scope finding.
```

### Stage 3 (review)

```text
You are the stage-3 REVIEW agent for issue #2006 of
D4id4los/taskboard (branch fix/ui-palette-habit-history-settle).

1. Read AGENTS.md, the stage-1 plan
   .artifacts/plans/2026-12-20-palette-habit-history-settle-plan.md,
   the law docs/widget_interactions.org clause 4; then rebase onto
   origin/main (the rebase dance) and review the full branch diff.
2. Functional traps: the settle must run BEFORE palette_jump at all
   three sites (ordering is load-bearing); the funnel must be
   id-parameterized — no reroute through
   open_habit_history_from_subject (the subject chain must never
   observe palette rows); view_state.rs and adapter/sync.rs must be
   untouched; no test weakened; the RED evidence in the
   implementer's report is the STRUCTURAL scan's failure (the
   #2006 block against the helper-absent tree) — there is NO
   behavioural funnel test, and a manufactured-arm journey must NOT
   appear (the manufacture is self-defeating: the direct setter
   fact-write closes the palette flow, plan §Verified reality).
3. Code-quality mandate (AGENTS §5 + the dispatch protocol): typed
   assertions only, no sleeps, one behavior per leg, comments state
   constraints. Zero clippy/fmt drift is a hard bar.
4. Re-run the gates yourself per the long-command discipline (the
   plan's §Gates spelling); any failure is a finding. Re-run both
   ux-coverage gates; unchanged baselines expected.
5. Fix every finding on the branch (amend/reword — no
   duplicate-subject fixups).
6. Ship: push (never --force without lease), open the PR to main
   with gh, report the URL. Your scope ENDS at PR-open: do NOT
   watch CI (the dispatcher owns the watch, teardown, and the
   at-merge closure of #2006). Never merge; never touch main.
```

## Review-stage corrections (stage 3, 2026-12-20)

The text above stands as written (a landed plan is a record, not
rewritten); two statements in the stage prompts are superseded by the
dispatcher's sequencing and by the review's binary check:

1. Stage-2 step 3's RED command names the wrong test binary: the
   `the_independent_popover_openers_cross_close_their_siblings` scan
   lives in the `structural` binary (`tests/structural.rs` mods
   `overlay_host_stacking_inventory`), not `journey_suites`. The
   working command:
   `scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint
   --test structural
   the_independent_popover_openers_cross_close_their_siblings`.
2. Stage-2 step 2 (and "Cut order: last" above) said to cut after
   BOTH #1916 and #2094 land. The dispatcher overrode the
   sequencing: this chunk was cut after #2094 (`84d0a47b7`) only,
   with #1916 still in flight; the branch takes `us4_s6`/`us4_s7`
   (reserving #1916's `us4_s5`), and if #1916 lands first its merge
   sequences the append-only rebase (keep both sides' additions).
